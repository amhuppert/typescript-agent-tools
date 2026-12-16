//! On Linux with glibc every `tsparse` process allows transparent huge
//! pages for itself, clearing an inherited `PR_SET_THP_DISABLE`
//! (`typescript_parser::allocator::start`), and a client that starts the
//! project service gives it `GLIBC_TUNABLES=glibc.malloc.hugetlb=1` unless
//! the caller set `GLIBC_TUNABLES`, which then passes on unchanged
//! (`allocator::service_tunables`). glibc reads the variable only at
//! start, so a process started without it, a direct request or a
//! supervisor's `--references-serve`, stays on small pages. Each test
//! observes real processes through `/proc`, then checks that they answer.
#![cfg(all(target_os = "linux", target_env = "gnu"))]

use std::ffi::{c_int, c_ulong};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

unsafe extern "C" {
    fn prctl(option: c_int, ...) -> c_int;
    fn posix_spawn(
        pid: *mut c_int,
        path: *const std::ffi::c_char,
        file_actions: *const std::ffi::c_void,
        attributes: *const std::ffi::c_void,
        argv: *const *const std::ffi::c_char,
        envp: *const *const std::ffi::c_char,
    ) -> c_int;
    fn waitpid(pid: c_int, status: *mut c_int, options: c_int) -> c_int;
}
const PR_SET_THP_DISABLE: c_int = 41;
const HUGETLB: &str = "glibc.malloc.hugetlb=1";

/// The kernel's THP mode, the bracketed word of its mode file, or `None`
/// without THP support.
fn kernel_mode() -> Option<String> {
    let text = std::fs::read_to_string("/sys/kernel/mm/transparent_hugepage/enabled").ok()?;
    let start = text.find('[')? + 1;
    Some(text[start..start + text[start..].find(']')?].to_string())
}

/// Tunables for a predictable first heap extension and whether to expect
/// advice. glibc's sysmalloc rounds the *end* of the heap up to a huge-page
/// boundary. Depending on the randomized starting address, the extension
/// can be too small for madvise_thp. Reserve one huge page of padding in
/// these test processes so the extension always reaches that threshold.
fn padded_heap() -> (String, bool) {
    unsafe extern "C" {
        fn gnu_get_libc_version() -> *const std::ffi::c_char;
    }
    // SAFETY: glibc returns a static NUL-terminated string.
    let version = unsafe { std::ffi::CStr::from_ptr(gnu_get_libc_version()) }
        .to_str()
        .unwrap_or_default();
    let mut parts = version
        .split('.')
        .map(|part| part.parse::<u32>().unwrap_or(0));
    let (major, minor) = (parts.next().unwrap_or(0), parts.next().unwrap_or(0));
    // glibc added the tunable in 2.35 and uses it in madvise mode.
    if (major, minor) < (2, 35) || kernel_mode().as_deref() != Some("madvise") {
        return (HUGETLB.into(), false);
    }
    let size = std::fs::read_to_string("/sys/kernel/mm/transparent_hugepage/hpage_pmd_size")
        .unwrap()
        .trim()
        .parse::<usize>()
        .unwrap();
    (format!("{HUGETLB}:glibc.malloc.top_pad={size}"), true)
}

/// A project of one file and a private service directory, removed on drop.
struct Project {
    directory: PathBuf,
}

impl Project {
    fn new(name: &str) -> Self {
        let directory =
            std::env::temp_dir().join(format!("tsparse-hp-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(directory.join("svc")).unwrap();
        std::fs::set_permissions(
            directory.join("svc"),
            std::fs::Permissions::from_mode(0o700),
        )
        .unwrap();
        std::fs::write(
            directory.join("tsconfig.json"),
            r#"{"compilerOptions":{"strict":true},"files":["value.ts"]}"#,
        )
        .unwrap();
        std::fs::write(directory.join("value.ts"), "export const value = 1;\n").unwrap();
        Self { directory }
    }

    /// `tsparse` with `args` in the project, on its service directory.
    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_tsparse"));
        command
            .args(args)
            .current_dir(&self.directory)
            .env("TSPARSE_SERVICE_DIR", self.directory.join("svc"))
            .env("TSPARSE_HUGE_PAGES_TEST", "kept");
        command
    }

    fn run(&self, args: &[&str], tunables: Option<&str>) -> Output {
        let mut command = self.command(args);
        tunable(&mut command, tunables);
        command.stdin(Stdio::null()).output().unwrap()
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

fn tunable(command: &mut Command, tunables: Option<&str>) {
    match tunables {
        Some(value) => command.env("GLIBC_TUNABLES", value),
        None => command.env_remove("GLIBC_TUNABLES"),
    };
}

/// Start `command` with THP disabled (`disabled`) or allowed for it, as a
/// parent such as Command Center leaves it, and `GLIBC_TUNABLES` set to
/// `tunables` or unset.
fn start(mut command: Command, disabled: bool, tunables: Option<&str>) -> Child {
    tunable(&mut command, tunables);
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // SAFETY: prctl is async-signal-safe and changes only the child's flag,
    // which `execve` keeps.
    unsafe {
        command.pre_exec(move || {
            if prctl(
                PR_SET_THP_DISABLE,
                c_ulong::from(disabled),
                0 as c_ulong,
                0 as c_ulong,
                0 as c_ulong,
            ) != 0
            {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    command.spawn().unwrap()
}

/// What `/proc` shows of a process: its THP flag, its `GLIBC_TUNABLES`,
/// whether it kept this test's variable, and whether its heap is advised
/// onto huge pages (`hg` in the `[heap]` mapping's `VmFlags`).
#[derive(Debug, PartialEq)]
struct Observed {
    thp_enabled: bool,
    tunables: Option<String>,
    kept: bool,
    heap_advised: bool,
}

fn observe(pid: u32) -> Option<Observed> {
    let status = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    let thp_enabled = status
        .lines()
        .find_map(|line| line.strip_prefix("THP_enabled:"))?
        .trim()
        == "1";
    let environ = std::fs::read(format!("/proc/{pid}/environ")).ok()?;
    let entries: Vec<String> = environ
        .split(|&byte| byte == 0)
        .map(|entry| String::from_utf8_lossy(entry).into_owned())
        .collect();
    let tunables = entries
        .iter()
        .find_map(|entry| entry.strip_prefix("GLIBC_TUNABLES="))
        .map(str::to_string);
    let kept = entries
        .iter()
        .any(|entry| entry == "TSPARSE_HUGE_PAGES_TEST=kept");
    let smaps = std::fs::read_to_string(format!("/proc/{pid}/smaps")).ok()?;
    let heap_advised = smaps
        .split_once("[heap]")
        .and_then(|(_, rest)| rest.lines().find_map(|line| line.strip_prefix("VmFlags:")))
        .is_some_and(|flags| flags.split_whitespace().any(|flag| flag == "hg"));
    Some(Observed {
        thp_enabled,
        tunables,
        kept,
        heap_advised,
    })
}

/// Observe `child` until it shows `expected` or ten seconds pass, and
/// return what it last showed.
fn seen(child: &Child, expected: &Observed) -> Option<Observed> {
    let started = Instant::now();
    let mut seen = None;
    while started.elapsed() < Duration::from_secs(10) {
        seen = observe(child.id());
        if seen.as_ref() == Some(expected) {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    seen
}

/// `tsparse --check -` waiting for its input, started with or without an
/// inherited THP-disable flag and with `GLIBC_TUNABLES` unset: THP is
/// allowed for it, and nothing gives it the tunable or advises its heap.
/// Then it parses its input.
#[test]
fn a_request_allows_huge_pages_and_adds_no_tunable() {
    let project = Project::new("small");
    for disabled in [true, false] {
        let mut child = start(project.command(&["--check", "-"]), disabled, None);
        let expected = Observed {
            thp_enabled: true,
            tunables: None,
            kept: true,
            heap_advised: false,
        };
        let observed = seen(&child, &expected);
        child
            .stdin
            .take()
            .unwrap()
            .write_all(b"export const value = 1;\n")
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert_eq!(
            observed,
            Some(expected),
            "inherited THP disabled: {disabled}"
        );
        assert!(output.status.success(), "{output:?}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "ok: - parses as TypeScript 7 (jsx: off)\n"
        );
        assert!(output.stderr.is_empty(), "{output:?}");
    }
}

/// Stop `project`'s service and wait for `service`, if this test started
/// it, to exit successfully.
fn stop(project: &Project, tunables: Option<&str>, service: Option<Child>) {
    let stop = project.run(
        &["--references-stop", "--project", "tsconfig.json"],
        tunables,
    );
    assert!(stop.status.success(), "{stop:?}");
    if let Some(mut service) = service {
        let stopped = Instant::now();
        while service.try_wait().unwrap().is_none() && stopped.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(20));
        }
        if service.try_wait().unwrap().is_none() {
            service.kill().unwrap();
        }
        let served = service.wait_with_output().unwrap();
        assert!(served.status.success(), "{served:?}");
    }
}

/// An outline of `project` through its service, retried while a service
/// starts.
fn outline(project: &Project, tunables: Option<&str>) -> Output {
    let started = Instant::now();
    loop {
        let outline = project.run(
            &["--outline", "value.ts", "--project", "tsconfig.json"],
            tunables,
        );
        if outline.status.success() || started.elapsed() > Duration::from_secs(10) {
            assert!(outline.status.success(), "{outline:?}");
            assert!(
                String::from_utf8_lossy(&outline.stdout).contains("value"),
                "{outline:?}"
            );
            return outline;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// A client started as Command Center starts processes (THP disabled,
/// `GLIBC_TUNABLES` as `tunables` says) asks for an outline, which starts
/// the project's service. Observe the service after it answers, then stop it.
fn client_service(project: &Project, tunables: Option<&str>) -> Observed {
    let client = start(
        project.command(&["--outline", "value.ts", "--project", "tsconfig.json"]),
        true,
        tunables,
    );
    let answered = client.wait_with_output().unwrap();
    assert!(answered.status.success(), "{answered:?}");
    let observed = observe(service_pid(project, tunables));
    outline(project, tunables);
    stop(project, tunables, None);
    observed.expect("read the running service's /proc state")
}

fn service_pid(project: &Project, tunables: Option<&str>) -> u32 {
    let status = project.run(
        &[
            "--references-status",
            "--project",
            "tsconfig.json",
            "--json",
        ],
        tunables,
    );
    assert!(status.status.success(), "{status:?}");
    let document: serde_json::Value = serde_json::from_slice(&status.stdout).unwrap();
    let pid = document["pid"]
        .as_u64()
        .unwrap_or_else(|| panic!("{document}"));
    u32::try_from(pid).unwrap()
}

/// The default promises a tunable and THP permission. Whether the small
/// project's main heap gets advice depends on its layout. Check advice
/// separately with a known minimum allocation and with the tunable absent.
#[test]
fn a_service_a_client_starts_gets_the_tunable_unless_the_caller_set_one() {
    let project = Project::new("client");
    let default = client_service(&project, None);
    assert!(default.thp_enabled && default.kept, "{default:?}");
    assert_eq!(default.tunables.as_deref(), Some(HUGETLB));

    let (padded, advised) = padded_heap();
    for (set, heap_advised) in [
        ("glibc.malloc.arena_max=4", false),
        ("", false),
        (padded.as_str(), advised),
    ] {
        assert_eq!(
            client_service(&project, Some(set)),
            Observed {
                thp_enabled: true,
                tunables: Some(set.into()),
                kept: true,
                heap_advised,
            },
        );
    }
}

/// `--references-serve` started by a supervisor with THP disabled: THP is
/// allowed, and its heap is advised only if the supervisor set the
/// tunable; nothing re-executes or adds it.
#[test]
fn a_supervised_service_follows_its_own_environment() {
    let (padded, madvise) = padded_heap();
    let project = Project::new("supervised");
    for (tunables, advised) in [(None, false), (Some(padded.as_str()), madvise)] {
        let expected = Observed {
            thp_enabled: true,
            tunables: tunables.map(str::to_string),
            kept: true,
            heap_advised: advised,
        };
        let service = start(
            project.command(&["--references-serve", "--project", "tsconfig.json"]),
            true,
            tunables,
        );
        let observed = seen(&service, &expected);
        outline(&project, tunables);
        stop(&project, tunables, Some(service));
        assert_eq!(observed, Some(expected), "tunables: {tunables:?}");
    }
}

/// The doctor reports what `/proc` shows, never what a setting asked for:
/// its own heap is advised only when glibc took the tunable it started
/// with, and a running service's state is its own check. It also names
/// what a service it starts is given.
#[test]
fn the_doctor_reports_observed_huge_pages() {
    let (padded, madvise) = padded_heap();
    let project = Project::new("doctor");
    let line = |args: &[&str], tunables, check: &str| {
        let doctor = project.run(args, tunables);
        String::from_utf8_lossy(&doctor.stdout)
            .lines()
            .find(|line| line.starts_with(check))
            .unwrap_or_default()
            .to_string()
    };
    let unset = line(&["--doctor"], None, "build: ");
    assert!(
        unset.ends_with(&format!(
            ", huge pages: THP allowed, heap not advised, 0 kB on huge pages; a service this starts is given {HUGETLB}"
        )),
        "{unset}"
    );
    let set = line(&["--doctor"], Some("glibc.malloc.arena_max=4"), "build: ");
    assert!(
        set.ends_with(
            ", huge pages: THP allowed, heap not advised, 0 kB on huge pages; a service this starts keeps GLIBC_TUNABLES as this environment sets it"
        ),
        "{set}"
    );
    let advised = line(&["--doctor"], Some(&padded), "build: ");
    assert!(
        advised.contains(&format!(
            ", huge pages: THP allowed, heap {}, ",
            if madvise { "advised" } else { "not advised" }
        )),
        "{advised}"
    );
    for tunables in [None, Some(padded.as_str())] {
        outline(&project, tunables);
        let observed = observe(service_pid(&project, tunables));
        let service = line(
            &["--doctor", "--project", "tsconfig.json"],
            None,
            "service huge pages: ",
        );
        stop(&project, tunables, None);
        let advised = observed.unwrap().heap_advised;
        assert!(
            service.starts_with(&format!(
                "service huge pages: THP allowed, heap {}, ",
                if advised { "advised" } else { "not advised" }
            )),
            "{service}"
        );
    }
}

/// Run `tsparse` with `args` and exactly the environment `entries`, in
/// order and duplicates included, which `std::process::Command` cannot
/// express; return its wait status.
fn spawn_with_environment(args: &[&str], entries: &[String]) -> c_int {
    use std::ffi::CString;
    let program = CString::new(env!("CARGO_BIN_EXE_tsparse")).unwrap();
    let argv: Vec<CString> = std::iter::once(env!("CARGO_BIN_EXE_tsparse"))
        .chain(args.iter().copied())
        .map(|arg| CString::new(arg).unwrap())
        .collect();
    let envp: Vec<CString> = entries
        .iter()
        .map(|entry| CString::new(entry.as_str()).unwrap())
        .collect();
    let mut argv_pointers: Vec<*const std::ffi::c_char> = argv.iter().map(|a| a.as_ptr()).collect();
    argv_pointers.push(std::ptr::null());
    let mut envp_pointers: Vec<*const std::ffi::c_char> = envp.iter().map(|e| e.as_ptr()).collect();
    envp_pointers.push(std::ptr::null());
    let mut pid = 0;
    let mut status = 0;
    // SAFETY: every pointer is to a NUL-terminated string alive until the
    // child has started, both arrays end in NULL, and the child is waited
    // for.
    unsafe {
        assert_eq!(
            posix_spawn(
                &mut pid,
                program.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                argv_pointers.as_ptr(),
                envp_pointers.as_ptr(),
            ),
            0
        );
        assert_eq!(waitpid(pid, &mut status, 0), pid);
    }
    status
}

/// A caller's environment with a name twice reaches the service a client
/// starts unchanged, every entry in order, and the client adds no tunable
/// to it (owner's ruling `40e01c3f`): adding a variable would make the
/// standard library keep one entry per name. Two `GLIBC_TUNABLES` entries
/// both reach the service, so glibc applies each, as it would have.
#[test]
fn a_caller_environment_with_duplicates_reaches_the_service_unchanged() {
    let project = Project::new("duplicates");
    let directory = project.directory.to_str().unwrap().to_string();
    let config = format!("{directory}/tsconfig.json");
    let common = [
        format!("PATH={}", std::env::var("PATH").unwrap_or_default()),
        format!("TSPARSE_SERVICE_DIR={directory}/svc"),
        "TSPARSE_HUGE_PAGES_TEST=kept".to_string(),
    ];
    for extra in [
        ["T30_DUPLICATE=1", "T30_DUPLICATE=2"],
        [
            "GLIBC_TUNABLES=glibc.malloc.hugetlb=1",
            "GLIBC_TUNABLES=glibc.malloc.arena_max=2",
        ],
    ] {
        let mut entries = common.to_vec();
        entries.push(extra[0].to_string());
        entries.push("T30_BETWEEN=x".to_string());
        entries.push(extra[1].to_string());
        let status = spawn_with_environment(
            &[
                "--outline",
                &format!("{directory}/value.ts"),
                "--project",
                &config,
            ],
            &entries,
        );
        assert_eq!(status, 0, "{extra:?}");
        let pid = service_pid(&project, None);
        let environ = std::fs::read(format!("/proc/{pid}/environ")).unwrap();
        let received: Vec<String> = environ
            .split(|&byte| byte == 0)
            .filter(|entry| !entry.is_empty())
            .map(|entry| String::from_utf8_lossy(entry).into_owned())
            .collect();
        stop(&project, None, None);
        assert_eq!(received, entries, "{extra:?}");
    }
}

// validation: run alone: its queries race a three-second deadline, which other test executables' load can break.
//! A failed read-only query may discard its process and warm project cache.
#![cfg(unix)]
mod support;

use serde_json::Value;
use std::process::Output;
use support::service::Service;

fn fixture() -> Service {
    // Ordinary loading work outlasts the one-millisecond deadline tests.
    fixture_with_padding(1000)
}

/// A project whose loading keeps the process above a one-megabyte memory
/// threshold for several of the watchdog's 25-millisecond samples, even in
/// an optimized build, where the ordinary fixture loads within one.
fn memory_fixture() -> Service {
    fixture_with_padding(100_000)
}

fn fixture_with_padding(count: usize) -> Service {
    let mut source = String::from("export const value = 1;\n");
    for i in 0..count {
        source.push_str(&format!("const padding{i} = {i};\n"));
    }
    Service::new(&[("value.ts", &source)])
}

fn query(service: &Service, direct: bool, limit: Option<(&str, &str)>) -> Output {
    query_as(service, direct, limit, true)
}

/// `query`, in text unless `json`.
fn query_as(service: &Service, direct: bool, limit: Option<(&str, &str)>, json: bool) -> Output {
    let mut command = service.command();
    command.args(["--type", "--project", "tsconfig.json", "--name", "value"]);
    if json {
        command.arg("--json");
    }
    command
        .env_remove("TSPARSE_MAX_MEMORY_MB")
        .env_remove("TSPARSE_QUERY_TIMEOUT_MS");
    if direct {
        command.arg("--direct");
    }
    if let Some((name, value)) = limit {
        command.env(name, value);
    }
    command.output().unwrap()
}

/// A variable that is not valid, as the `--json` query reports it: one
/// usage document on stdout naming `option`, nothing on stderr, exit 2.
fn invalid(output: &Output, option: &str) {
    assert_eq!(output.status.code(), Some(2), "{option}: {output:?}");
    assert!(output.stderr.is_empty(), "{option}: {output:?}");
    let answer: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(answer["operation"], "type", "{answer}");
    assert_eq!(answer["outcome"], "error", "{answer}");
    assert_eq!(answer["error"]["category"], "usage", "{answer}");
    assert_eq!(answer["error"]["code"], "usage.environment", "{answer}");
    assert!(
        answer["error"]["message"]
            .as_str()
            .unwrap()
            .starts_with(&format!("{option} must be a positive integer")),
        "{answer}"
    );
}

/// A query a limit stopped, as its document reports it: exit 1, the
/// limit's reason and failure kind, and its message, which the caller
/// checks, and its
/// remedy, which says what to change and never to stop or restart a
/// service. The message is returned.
fn limited(output: Output, reason: &str) -> String {
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let answer: Value = serde_json::from_slice(&output.stdout).expect("structured query failure");
    assert_eq!(answer["outcome"], "error");
    assert_eq!(answer["error"]["reason"], reason, "{answer}");
    // The failure kind the caller sees, serialized apart from the reason.
    let kind = match reason {
        "semantic_deadline" => "SemanticDeadline",
        _ => "SemanticMemoryLimit",
    };
    assert_eq!(answer["error"]["kind"], kind, "{answer}");
    assert!(answer.get("type").is_none(), "{answer}");
    let variable = match reason {
        "semantic_deadline" => "TSPARSE_QUERY_TIMEOUT_MS",
        _ => "TSPARSE_MAX_MEMORY_MB",
    };
    assert_eq!(
        answer["error"]["remedy"],
        format!("set a higher {variable} before retrying"),
        "{answer}"
    );
    assert!(answer["error"].get("next").is_none(), "{answer}");
    let message = answer["error"]["message"].as_str().unwrap().to_string();
    for restart in ["stop", "restart", "--references"] {
        assert!(!message.contains(restart), "{message}");
    }
    message
}

/// What a limit's failure says it cost in each context.
const DIRECT: &str = "this query process exited";
const SERVICE: &str = " in the project service; that service and its cache exited, and the next request starts a replacement";

/// The memory message: the footprint observed, above the configured
/// threshold of one MiB, then `context`'s cost.
fn memory_message(message: &str, cost: &str) {
    let observed = message
        .strip_prefix("query memory footprint ")
        .and_then(|rest| {
            rest.split_once(" bytes exceeded TSPARSE_MAX_MEMORY_MB (1 MiB, 1048576 bytes)")
        })
        .unwrap_or_else(|| panic!("{message}"));
    assert!(observed.0.parse::<u64>().unwrap() > 1 << 20, "{message}");
    assert_eq!(observed.1, cost, "{message}");
}

/// The text form of a limit's failure: its message, then its remedy on a
/// `next` line, on stderr, exit 1.
fn limited_text(output: Output, message: &str, variable: &str) {
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        format!("{message}\n  next: set a higher {variable} before retrying\n")
    );
}

fn healthy(output: Output) -> Value {
    assert!(output.status.success(), "{output:?}");
    let answer: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(answer["outcome"], "found");
    assert_eq!(answer["type"]["summary"], "1");
    answer
}

#[test]
fn direct_memory_threshold_fails_the_query_and_a_new_process_succeeds() {
    let service = memory_fixture();
    let limit = Some(("TSPARSE_MAX_MEMORY_MB", "1"));
    let message = limited(query(&service, true, limit), "semantic_memory_limit");
    memory_message(&message, &format!("; {DIRECT}"));
    // Text: the message and its remedy, on stderr.
    let output = query_as(&service, true, limit, false);
    let stderr = String::from_utf8(output.stderr.clone()).unwrap();
    let (message, _) = stderr.split_once('\n').unwrap();
    memory_message(message, &format!("; {DIRECT}"));
    limited_text(output, message, "TSPARSE_MAX_MEMORY_MB");
    healthy(query(&service, true, None));
}

#[test]
fn direct_timeout_fails_the_query_and_a_new_process_succeeds() {
    let service = fixture();
    let limit = Some(("TSPARSE_QUERY_TIMEOUT_MS", "1"));
    let message = format!("query exceeded TSPARSE_QUERY_TIMEOUT_MS (1 ms); {DIRECT}");
    assert_eq!(
        limited(query(&service, true, limit), "semantic_deadline"),
        message
    );
    limited_text(
        query_as(&service, true, limit, false),
        &message,
        "TSPARSE_QUERY_TIMEOUT_MS",
    );
    // With `-o`, the document goes there and nothing to stdout or stderr;
    // the text diagnostic never creates the file.
    let written = service.fixture.path("limited.json");
    let mut command = service.command();
    command
        .args([
            "--type",
            "--project",
            "tsconfig.json",
            "--name",
            "value",
            "--direct",
            "--json",
            "-o",
            "limited.json",
        ])
        .env_remove("TSPARSE_MAX_MEMORY_MB")
        .env("TSPARSE_QUERY_TIMEOUT_MS", "1");
    let output = command.output().unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        output.stdout.is_empty() && output.stderr.is_empty(),
        "{output:?}"
    );
    let document: Value =
        serde_json::from_str(&std::fs::read_to_string(&written).unwrap()).unwrap();
    assert_eq!(document["error"]["message"], message.as_str());
    assert_eq!(
        document["error"]["remedy"],
        "set a higher TSPARSE_QUERY_TIMEOUT_MS before retrying"
    );
    let mut command = service.command();
    command
        .args([
            "--type",
            "--project",
            "tsconfig.json",
            "--name",
            "value",
            "--direct",
            "-o",
            "limited.txt",
        ])
        .env_remove("TSPARSE_MAX_MEMORY_MB")
        .env("TSPARSE_QUERY_TIMEOUT_MS", "1");
    limited_text(
        command.output().unwrap(),
        &message,
        "TSPARSE_QUERY_TIMEOUT_MS",
    );
    assert!(!service.fixture.path("limited.txt").exists());
    healthy(query(&service, true, None));
}

/// A limit stops the whole call, whatever it selects: its failure is the one
/// a single selection has, with that exit code, from the service as from
/// this process, and does not mention a selection refused beforehand, which
/// alone exits 2.
#[test]
fn a_limit_is_the_one_failure_of_a_call_with_several_selections() {
    let service = memory_fixture();
    let run = |direct: bool, limit: (&str, &str), json: bool| {
        let mut command = service.command();
        command
            .args(["--definition", "--project", "tsconfig.json"])
            .arg("value.ts:value.of,value,3")
            .env_remove("TSPARSE_MAX_MEMORY_MB")
            .env_remove("TSPARSE_QUERY_TIMEOUT_MS")
            .env(limit.0, limit.1);
        if direct {
            command.arg("--direct");
        }
        if json {
            command.arg("--json");
        }
        command.output().unwrap()
    };
    for (direct, cost) in [(true, format!("; {DIRECT}")), (false, SERVICE.to_owned())] {
        let memory = ("TSPARSE_MAX_MEMORY_MB", "1");
        let message = limited(run(direct, memory, true), "semantic_memory_limit");
        memory_message(&message, &cost);
        let output = run(direct, memory, false);
        let stderr = String::from_utf8(output.stderr.clone()).unwrap();
        let (message, _) = stderr.split_once('\n').unwrap();
        memory_message(message, &cost);
        limited_text(output, message, "TSPARSE_MAX_MEMORY_MB");
        let timeout = ("TSPARSE_QUERY_TIMEOUT_MS", "1");
        let message = format!("query exceeded TSPARSE_QUERY_TIMEOUT_MS (1 ms){cost}");
        assert_eq!(
            limited(run(direct, timeout, true), "semantic_deadline"),
            message
        );
        limited_text(
            run(direct, timeout, false),
            &message,
            "TSPARSE_QUERY_TIMEOUT_MS",
        );
        // Without the limit the refused selection is one of three.
        let output = run(direct, ("TSPARSE_QUERY_TIMEOUT_MS", "120000"), false);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(
            String::from_utf8(output.stdout)
                .unwrap()
                .starts_with("2 of 3 selections found; failed: value.ts:value.of\n")
        );
    }
}

/// File navigation runs in this process under the same limits, so its
/// limit failures read as a direct query's, with the same remedy, in text
/// and as a document.
#[test]
fn file_navigation_reports_its_limits_as_this_process() {
    let service = memory_fixture();
    let outline = |limit: (&str, &str), json: bool| {
        let mut command = service.command();
        command
            .args(["--outline", "value.ts"])
            .env_remove("TSPARSE_MAX_MEMORY_MB")
            .env_remove("TSPARSE_QUERY_TIMEOUT_MS")
            .env(limit.0, limit.1);
        if json {
            command.arg("--json");
        }
        command.output().unwrap()
    };
    let memory = ("TSPARSE_MAX_MEMORY_MB", "1");
    let message = limited(outline(memory, true), "semantic_memory_limit");
    memory_message(&message, &format!("; {DIRECT}"));
    let output = outline(memory, false);
    let stderr = String::from_utf8(output.stderr.clone()).unwrap();
    let (message, _) = stderr.split_once('\n').unwrap();
    memory_message(message, &format!("; {DIRECT}"));
    limited_text(output, message, "TSPARSE_MAX_MEMORY_MB");
    let timeout = ("TSPARSE_QUERY_TIMEOUT_MS", "1");
    let message = format!("query exceeded TSPARSE_QUERY_TIMEOUT_MS (1 ms); {DIRECT}");
    assert_eq!(
        limited(outline(timeout, true), "semantic_deadline"),
        message
    );
    limited_text(
        outline(timeout, false),
        &message,
        "TSPARSE_QUERY_TIMEOUT_MS",
    );
    // No service was involved.
    assert!(!service.runtime.exists());
}

#[test]
fn service_memory_failure_discards_cache_and_next_request_restarts() {
    let service = memory_fixture();
    let limit = Some(("TSPARSE_MAX_MEMORY_MB", "1"));
    let message = limited(query(&service, false, limit), "semantic_memory_limit");
    memory_message(&message, SERVICE);
    assert_eq!(service.status()["running"], false);
    let served = healthy(query(&service, false, None));
    assert_eq!(service.status()["running"], true);
    assert_eq!(served, healthy(query(&service, true, None)));
    assert!(service.run(&["--references-stop"]).status.success());
    let output = query_as(&service, false, limit, false);
    let stderr = String::from_utf8(output.stderr.clone()).unwrap();
    let (message, _) = stderr.split_once('\n').unwrap();
    memory_message(message, SERVICE);
    limited_text(output, message, "TSPARSE_MAX_MEMORY_MB");
}

#[test]
fn service_timeout_discards_cache_and_next_request_restarts() {
    let service = fixture();
    let limit = Some(("TSPARSE_QUERY_TIMEOUT_MS", "1"));
    let message = format!("query exceeded TSPARSE_QUERY_TIMEOUT_MS (1 ms){SERVICE}");
    assert_eq!(
        limited(query(&service, false, limit), "semantic_deadline"),
        message
    );
    assert_eq!(service.status()["running"], false);
    healthy(query(&service, false, None));
    assert_eq!(service.status()["running"], true);
    assert!(service.run(&["--references-stop"]).status.success());
    limited_text(
        query_as(&service, false, limit, false),
        &message,
        "TSPARSE_QUERY_TIMEOUT_MS",
    );
    // A replacement starts with the environment of the request that starts it.
    healthy(query(&service, false, None));
}

/// A service run in the foreground for a supervisor, which a query's limit
/// stops, exits with the code of that query's failure, and its help's exit
/// table says what that code means.
#[test]
fn a_foreground_service_a_limit_stops_exits_as_its_help_says() {
    let service = fixture();
    let serving = service
        .command()
        .args(["--references-serve", "--project", "tsconfig.json"])
        .env("TSPARSE_QUERY_TIMEOUT_MS", "1")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let started = std::time::Instant::now();
    while service.status()["running"] != true {
        assert!(
            started.elapsed() < std::time::Duration::from_secs(10),
            "the foreground service did not start"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let message = format!("query exceeded TSPARSE_QUERY_TIMEOUT_MS (1 ms){SERVICE}");
    assert_eq!(
        limited(query(&service, false, None), "semantic_deadline"),
        message
    );
    let exited = serving.wait_with_output().unwrap();
    assert_eq!(exited.status.code(), Some(1), "{exited:?}");
    assert!(exited.stderr.is_empty(), "{exited:?}");
    let help = service
        .command()
        .args(["--references-serve", "--help", "--json"])
        .output()
        .unwrap();
    assert!(help.status.success(), "{help:?}");
    let help: Value = serde_json::from_slice(&help.stdout).unwrap();
    let exits = help["exits"].as_array().unwrap();
    let meaning = exits
        .iter()
        .find(|exit| exit["code"] == 1)
        .unwrap_or_else(|| panic!("no exit 1 in {exits:?}"))["meaning"]
        .as_str()
        .unwrap();
    assert!(meaning.contains("TSPARSE_QUERY_TIMEOUT_MS"), "{meaning}");
    assert!(meaning.contains("TSPARSE_MAX_MEMORY_MB"), "{meaning}");
}

#[test]
fn invalid_process_limits_are_reported_before_query_execution() {
    let service = fixture();
    for option in ["TSPARSE_MAX_MEMORY_MB", "TSPARSE_QUERY_TIMEOUT_MS"] {
        for value in ["0", "-1", "invalid", "18446744073709551616"] {
            invalid(&query(&service, true, Some((option, value))), option);
        }
    }
}

#[test]
fn invalid_service_limits_preserve_the_configuration_error() {
    for option in ["TSPARSE_MAX_MEMORY_MB", "TSPARSE_QUERY_TIMEOUT_MS"] {
        let service = fixture();
        invalid(&query(&service, false, Some((option, "0"))), option);
    }
}

#[test]
fn a_completed_request_cancels_its_watchdog_while_the_service_is_idle() {
    let service = fixture();
    let first = healthy(query(
        &service,
        false,
        Some(("TSPARSE_QUERY_TIMEOUT_MS", "3000")),
    ));
    let before = service.status();
    std::thread::sleep(std::time::Duration::from_millis(3100));
    let after = service.status();
    assert_eq!(after["running"], true);
    assert_eq!(after["pid"], before["pid"]);
    assert_eq!(after["generation"], before["generation"]);
    assert_eq!(healthy(query(&service, false, None)), first);
}

#[test]
fn memory_threshold_stops_growth_after_a_small_query_succeeds_under_the_same_limit() {
    let small = fixture_with_padding(10);
    healthy(query(&small, true, Some(("TSPARSE_MAX_MEMORY_MB", "32"))));
    let large = fixture_with_padding(50_000);
    let message = limited(
        query(&large, true, Some(("TSPARSE_MAX_MEMORY_MB", "32"))),
        "semantic_memory_limit",
    );
    assert!(
        message.contains(" bytes exceeded TSPARSE_MAX_MEMORY_MB (32 MiB, 33554432 bytes); "),
        "{message}"
    );
    // The large, flat, valid project succeeds under the production defaults.
    healthy(query(&large, true, None));
}

/// A project whose value-flow fact collection parses many files again,
/// ahead of the collecting thread on parse-ahead workers, and takes most
/// of the request: each file passes the previous file's object on and
/// declares `constants` more.
fn value_flow_fixture(files: usize, constants: usize) -> Service {
    let sources: Vec<(String, String)> = (0..files)
        .map(|index| {
            let mut text = if index == 0 {
                "export const seed0 = { id: 0 };\n".to_owned()
            } else {
                let previous = index - 1;
                format!(
                    "import {{ seed{previous} }} from \"./f{previous:02}\";\n\
                     export const seed{index} = {{ next: seed{previous} }};\n"
                )
            };
            for constant in 0..constants {
                text.push_str(&format!("const c{constant} = {{ k: {constant} }};\n"));
            }
            (format!("f{index:02}.ts"), text)
        })
        .collect();
    let borrowed: Vec<(&str, &str)> = sources
        .iter()
        .map(|(name, text)| (name.as_str(), text.as_str()))
        .collect();
    Service::modules(&borrowed)
}

/// The names of `pid`'s threads, or `None` once it has gone.
#[cfg(target_os = "macos")]
fn thread_names(pid: u32) -> Option<Vec<String>> {
    unsafe extern "C" {
        fn proc_pidinfo(pid: i32, flavor: i32, arg: u64, buffer: *mut u8, size: i32) -> i32;
    }
    const LIST_THREADS: i32 = 6;
    const THREAD_INFO: i32 = 5;
    // `struct proc_threadinfo`: ten fields in 48 bytes, then the name.
    const INFO: usize = 48 + 64;
    let mut ids = [0u64; 512];
    let listed = unsafe {
        proc_pidinfo(
            pid as i32,
            LIST_THREADS,
            0,
            ids.as_mut_ptr().cast(),
            (ids.len() * 8) as i32,
        )
    };
    if listed <= 0 {
        return None;
    }
    let mut names = Vec::new();
    for &id in &ids[..listed as usize / 8] {
        let mut info = [0u8; INFO];
        let read =
            unsafe { proc_pidinfo(pid as i32, THREAD_INFO, id, info.as_mut_ptr(), INFO as i32) };
        if read as usize == INFO {
            let name = &info[48..];
            let end = name
                .iter()
                .position(|&byte| byte == 0)
                .unwrap_or(name.len());
            names.push(String::from_utf8_lossy(&name[..end]).into_owned());
        }
    }
    Some(names)
}

/// The names of `pid`'s threads, or `None` once it has gone.
#[cfg(target_os = "linux")]
fn thread_names(pid: u32) -> Option<Vec<String>> {
    let tasks = std::fs::read_dir(format!("/proc/{pid}/task")).ok()?;
    Some(
        tasks
            .flatten()
            .filter_map(|task| std::fs::read_to_string(task.path().join("comm")).ok())
            .map(|name| name.trim_end().to_owned())
            .collect(),
    )
}

/// One direct value-flow query from `name`'s sinks under `timeout`
/// milliseconds, watched from outside: its output, when it ended, and each
/// snapshot (time since the spawn, whether a parse-ahead worker thread is
/// alive) that found the process's threads.
struct Watched {
    output: Output,
    ended: std::time::Duration,
    snapshots: Vec<(std::time::Duration, bool)>,
}

impl Watched {
    fn workers_seen(&self) -> impl Iterator<Item = std::time::Duration> + '_ {
        self.snapshots
            .iter()
            .filter(|&&(_, worker)| worker)
            .map(|&(seen, _)| seen)
    }
}

fn value_flow_watched(service: &Service, name: &str, timeout: u64) -> Watched {
    let mut command = service.command();
    command
        .args(["--value-flow", "--project", "tsconfig.json", "--name", name])
        .args(["--sinks", "--json", "--direct"])
        .env_remove("TSPARSE_MAX_MEMORY_MB")
        .env("TSPARSE_QUERY_TIMEOUT_MS", timeout.to_string())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let started = std::time::Instant::now();
    let mut child = command.spawn().unwrap();
    let mut snapshots = Vec::new();
    let ended = loop {
        if child.try_wait().unwrap().is_some() {
            break started.elapsed();
        }
        let seen = started.elapsed();
        if let Some(names) = thread_names(child.id())
            && !names.is_empty()
        {
            snapshots.push((seen, names.iter().any(|name| name == "tsparse-ahead")));
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    };
    Watched {
        output: child.wait_with_output().unwrap(),
        ended,
        snapshots,
    }
}

/// A deadline that expires while value flow collects facts, on a project
/// whose files are being parsed ahead by then, fails the query exactly as a
/// deadline fails any query, with or without workers: the
/// `semantic_deadline` document with the deadline's message, its remedy,
/// exit 1 and nothing on stderr, as
/// `direct_timeout_fails_the_query_and_a_new_process_succeeds` pins for a
/// request with no fact collection. The process exits within 1.5 s of the
/// deadline.
///
/// Loading and selection, timed with a name nothing declares, and the whole
/// request, timed without a deadline, place three deadlines inside fact
/// collection, which takes most of this request. Whether a parse-ahead
/// worker is alive when the watchdog exits the process is not asserted: the
/// process's threads all end with it, liveness at that instant cannot be
/// observed reliably from outside, and it does not change what the caller
/// gets (owner ruling 3). The test prints the last snapshot of the
/// process's threads as a note.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn a_deadline_while_files_are_parsed_ahead_fails_the_query_as_any_deadline_does() {
    let service = value_flow_fixture(60, 1500);
    let unselected = value_flow_watched(&service, "nothing_declares_this", 120_000);
    let answer: Value = serde_json::from_slice(&unselected.output.stdout).unwrap();
    assert_ne!(answer["outcome"], "error", "{answer}");
    let whole = value_flow_watched(&service, "seed0", 120_000);
    assert_eq!(whole.output.status.code(), Some(0), "{:?}", whole.output);
    let (load, request) = (unselected.ended, whole.ended);
    let collecting = request.saturating_sub(load);
    assert!(
        collecting > std::time::Duration::from_millis(300),
        "fact collection leaves room for deadlines: {load:?} of {request:?}"
    );
    eprintln!(
        "loading and selection {load:?}, the whole request {request:?}; workers seen from {:?} to {:?}",
        whole.workers_seen().next(),
        whole.workers_seen().last()
    );
    for share in [20, 40, 60] {
        let deadline = (load + collecting * share / 100).as_millis() as u64;
        let run = value_flow_watched(&service, "seed0", deadline);
        eprintln!(
            "{share}%: deadline {deadline} ms; ended at {:?}; note: last snapshot at {:?}, {}",
            run.ended,
            run.snapshots.last().map(|&(seen, _)| seen),
            match run.snapshots.last() {
                Some((_, true)) => "a parse-ahead worker alive",
                Some((_, false)) => "no parse-ahead worker",
                None => "no snapshot",
            }
        );
        assert_eq!(
            limited(run.output, "semantic_deadline"),
            format!("query exceeded TSPARSE_QUERY_TIMEOUT_MS ({deadline} ms); {DIRECT}")
        );
        assert!(
            run.ended < std::time::Duration::from_millis(deadline + 1500),
            "{share}%: exited after {:?} for {deadline} ms",
            run.ended
        );
    }
}

const MIB: u64 = 1 << 20;

/// The footprint the watchdog samples (`process_limits::memory_bytes`), read
/// from outside for process `pid`: resident plus swapped memory, or `None`
/// once it has gone.
#[cfg(target_os = "linux")]
fn footprint(pid: u32) -> Option<u64> {
    let status = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    let read = |key: &str| -> Option<u64> {
        status
            .lines()
            .find_map(|line| line.strip_prefix(key))?
            .split_whitespace()
            .next()?
            .parse()
            .ok()
    };
    Some((read("VmRSS:")? + read("VmSwap:")?) * 1024)
}

/// The footprint the watchdog samples (`process_limits::memory_bytes`), read
/// from outside for process `pid`: its physical footprint, or `None` once it
/// has gone.
#[cfg(target_os = "macos")]
fn footprint(pid: u32) -> Option<u64> {
    #[repr(C)]
    #[derive(Default)]
    struct Usage {
        uuid: [u8; 16],
        counters: [u64; 10],
    }
    unsafe extern "C" {
        fn proc_pid_rusage(pid: i32, flavor: i32, buffer: *mut std::ffi::c_void) -> i32;
    }
    let mut usage = Usage::default();
    // SAFETY: as in `process_limits::memory_bytes`, for another process.
    let status = unsafe { proc_pid_rusage(pid as i32, 0, (&mut usage as *mut Usage).cast()) };
    (status == 0).then_some(usage.counters[7])
}

/// A value-flow query from `name`'s sinks, in `--json` unless `json` is
/// false, with no deadline variable and `memory` MiB as the memory
/// threshold, or its default when `None`.
fn value_flow_command(
    service: &Service,
    name: &str,
    direct: bool,
    memory: Option<u64>,
    json: bool,
) -> std::process::Command {
    let mut command = service.command();
    command
        .args(["--value-flow", "--project", "tsconfig.json", "--name", name])
        .arg("--sinks")
        .env_remove("TSPARSE_MAX_MEMORY_MB")
        .env_remove("TSPARSE_QUERY_TIMEOUT_MS");
    if json {
        command.arg("--json");
    }
    if direct {
        command.arg("--direct");
    }
    if let Some(memory) = memory {
        command.env("TSPARSE_MAX_MEMORY_MB", memory.to_string());
    }
    command
}

/// One direct value-flow query from `name`'s sinks under the default
/// limits, and the largest footprint seen while it ran.
fn value_flow_peak(service: &Service, name: &str) -> (Output, u64) {
    let mut child = value_flow_command(service, name, true, None, true)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    // The pipes are read after the exit; the document is small enough for
    // their buffers.
    let mut peak = 0;
    while child.try_wait().unwrap().is_none() {
        if let Some(bytes) = footprint(child.id()) {
            peak = peak.max(bytes);
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    (child.wait_with_output().unwrap(), peak)
}

/// A memory failure's message: a footprint above `limit` MiB, then the cost
/// in its context.
fn memory_over(message: &str, limit: u64, cost: &str) {
    let threshold = limit * MIB;
    let (observed, rest) = message
        .strip_prefix("query memory footprint ")
        .and_then(|rest| rest.split_once(" bytes exceeded "))
        .unwrap_or_else(|| panic!("{message}"));
    assert!(observed.parse::<u64>().unwrap() > threshold, "{message}");
    assert_eq!(
        rest,
        format!("TSPARSE_MAX_MEMORY_MB ({limit} MiB, {threshold} bytes){cost}"),
        "{message}"
    );
}

/// The answer of `value_flow_fixture`'s `seed0 --sinks` request: exit 0,
/// `complete`, and one destination, the field `next` of the object literal
/// in `f01.ts` that stores it.
fn seed0_sinks(output: &Output) {
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let answer = answered(output);
    assert_eq!(answer["outcome"], "complete", "{answer}");
    let sinks: Vec<_> = answer["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|result| {
            (
                result["kind"].as_str().unwrap(),
                result["key"].as_str(),
                result["owner"]["kind"].as_str(),
                result["location"]["file"].as_str().unwrap(),
                result["location"]["start"]["line"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        sinks,
        [("field", Some("next"), Some("object_literal"), "f01.ts", 2)],
        "{answer}"
    );
}

/// A value-flow answer that is not a failure: the selection was examined.
fn answered(output: &Output) -> Value {
    assert!(output.stderr.is_empty(), "{output:?}");
    let answer: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_ne!(answer["outcome"], "error", "{answer}");
    answer
}

/// The memory twin of
/// `a_deadline_while_files_are_parsed_ahead_fails_the_query_as_any_deadline_does`:
/// a value-flow request whose growth crosses `TSPARSE_MAX_MEMORY_MB` after
/// loading fails with the memory threshold's failure (its reason and kind,
/// exit 1, its message and remedy, in a document and as text), directly
/// and through the service, and the service's next request answers. The
/// watchdog is value flow's only budget: no count stops it first.
///
/// The threshold is placed halfway between the footprint of loading and
/// selection, measured with a name nothing declares, and the footprint of
/// the whole request. That loading fits under it is shown each time: the
/// unselected request answers under it, and through the service the same
/// process then takes the request that fails.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn a_value_flow_request_over_the_memory_threshold_fails_as_any_query_does() {
    let service = value_flow_fixture(60, 1500);
    let (unselected, load) = value_flow_peak(&service, "nothing_declares_this");
    answered(&unselected);
    let (whole, request) = value_flow_peak(&service, "seed0");
    seed0_sinks(&whole);
    eprintln!(
        "peak footprint: loading and selection {} MiB, the whole request {} MiB",
        load / MIB,
        request / MIB
    );
    assert!(
        request > load + 64 * MIB,
        "value flow grows the request well past loading: {load} then {request} bytes"
    );
    let limit = (load + request) / 2 / MIB;
    // Directly.
    answered(
        &value_flow_command(&service, "nothing_declares_this", true, Some(limit), true)
            .output()
            .unwrap(),
    );
    let output = value_flow_command(&service, "seed0", true, Some(limit), true)
        .output()
        .unwrap();
    memory_over(
        &limited(output, "semantic_memory_limit"),
        limit,
        &format!("; {DIRECT}"),
    );
    let output = value_flow_command(&service, "seed0", true, Some(limit), false)
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr.clone()).unwrap();
    let (message, _) = stderr.split_once('\n').unwrap();
    memory_over(message, limit, &format!("; {DIRECT}"));
    limited_text(output, message, "TSPARSE_MAX_MEMORY_MB");
    // Through the service, which answers the unselected request under the
    // threshold, then exits on the request.
    for json in [true, false] {
        answered(
            &value_flow_command(&service, "nothing_declares_this", false, Some(limit), true)
                .output()
                .unwrap(),
        );
        let status = service.status();
        assert_eq!(status["running"], true, "{status}");
        assert_eq!(status["limits"]["max_memory_mb"], limit, "{status}");
        let output = value_flow_command(&service, "seed0", false, Some(limit), json)
            .output()
            .unwrap();
        if json {
            memory_over(&limited(output, "semantic_memory_limit"), limit, SERVICE);
        } else {
            let stderr = String::from_utf8(output.stderr.clone()).unwrap();
            let (message, _) = stderr.split_once('\n').unwrap();
            memory_over(message, limit, SERVICE);
            limited_text(output, message, "TSPARSE_MAX_MEMORY_MB");
        }
        assert_eq!(service.status()["running"], false);
    }
    // The next request starts a replacement under the defaults, which
    // answers as the direct request did.
    let next = value_flow_command(&service, "seed0", false, None, true)
        .output()
        .unwrap();
    seed0_sinks(&next);
    assert_eq!(next.stdout, whole.stdout);
    assert_eq!(service.status()["running"], true);
}

/// A direct value-flow query with neither limit variable set, so the
/// defaults apply: the document, after checking that it answers
/// `complete` with exit 0.
fn complete_under_the_defaults(service: &Service, name: &str, direction: &str) -> Value {
    let output = service
        .command()
        .args(["--value-flow", "--project", "tsconfig.json", "--name", name])
        .args([direction, "--json", "--direct"])
        // The whole answer: a path through every link, past the display cap.
        .args(["--limit", "all"])
        .env_remove("TSPARSE_MAX_MEMORY_MB")
        .env_remove("TSPARSE_QUERY_TIMEOUT_MS")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let answer = answered(&output);
    assert_eq!(answer["outcome"], "complete", "{answer}");
    answer
}

/// Valid input whose tree is shallow stays under the default limits: a flat
/// array literal of 40,000 elements, which the parser and fact collection
/// meet as siblings, answers `complete` from both ends.
#[test]
fn a_flat_array_of_40000_elements_answers_complete_under_the_default_limits() {
    let mut source = String::from("export const items = [");
    for index in 0..40_000 {
        source.push_str(&format!("{{ id: {index} }}, "));
    }
    source.push_str("];\nexport const alias = items;\n");
    let service = Service::modules(&[("items.ts", &source)]);
    let sources = complete_under_the_defaults(&service, "alias", "--sources");
    let results = sources["results"].as_array().unwrap();
    assert_eq!(results.len(), 1, "{sources}");
    assert_eq!(results[0]["kind"], "array_literal", "{sources}");
    let sinks = complete_under_the_defaults(&service, "items", "--sinks");
    assert!(
        sinks["results"]
            .as_array()
            .unwrap()
            .iter()
            .any(|result| result["kind"] == "variable"),
        "{sinks}"
    );
}

/// How many assignments the chain below makes: long enough that a cost per
/// step above linear, or a depth charged per step, would show, and short
/// enough for a debug build to answer in a few seconds.
const CHAIN: usize = 50_000;

/// Valid input whose tree is shallow stays under the default limits: a chain
/// of `CHAIN` assignments, each a statement of its own, passes one object
/// from the first binding to the last, and the answer's one result carries
/// a path through every link.
#[test]
fn a_long_assignment_chain_answers_complete_under_the_default_limits() {
    let mut source = String::new();
    for index in 0..=CHAIN {
        source.push_str(&format!("let v{index};\n"));
    }
    source.push_str("v0 = { id: 0 };\n");
    for index in 1..=CHAIN {
        source.push_str(&format!("v{index} = v{};\n", index - 1));
    }
    source.push_str(&format!("export const last = v{CHAIN};\n"));
    let service = Service::modules(&[("chain.ts", &source)]);
    let answer = complete_under_the_defaults(&service, "last", "--sources");
    let results = answer["results"].as_array().unwrap();
    assert_eq!(results.len(), 1, "{answer}");
    assert_eq!(results[0]["kind"], "object_literal", "{answer}");
    let path = results[0]["path"].as_array().unwrap();
    assert!(path.len() > CHAIN, "{} steps", path.len());
}

/// Members of `P` whose searches take longer and longer: each use of `slow`
/// narrows by all those before it in the loop.
fn list_fixture() -> Service {
    let mut source = String::from(
        "\
export interface P { quick: number; slow: number; next: P | undefined }
declare let p: P | undefined;
declare const more: boolean;
export function first() {}
while (more) {
",
    );
    source.push_str(&"  if (p) { p.slow; p = p.next; }\n".repeat(8000));
    source.push_str("}\ndeclare const other: P;\nother.quick;\n");
    Service::new(&[("p.ts", &source)])
}

/// `command` with `input` on its stdin.
fn piped(mut command: std::process::Command, input: &str) -> Output {
    let stream = std::process::Stdio::piped;
    command.stdin(stream()).stdout(stream()).stderr(stream());
    let mut child = command.spawn().unwrap();
    let mut stdin = child.stdin.take().unwrap();
    std::io::Write::write_all(&mut stdin, input.as_bytes()).unwrap();
    drop(stdin);
    child.wait_with_output().unwrap()
}

/// A limit that ends a list of searches leaves it the answers that it has. The
/// cheapest search comes first, whatever the order of the list, and what no
/// search was left for is named with the limit and the command that asks for it.
#[test]
fn a_list_that_reaches_a_limit_keeps_its_answers() {
    let service = list_fixture();
    let input = "p.ts:P.slow\np.ts:P.next\np.ts:P.quick\np.ts:first\np.ts:4\np.ts:gone\n";
    let run = |direct: bool, args: &[&str]| {
        let mut command = service.command();
        command
            .args(["--references", "--project", "tsconfig.json"])
            .args(args)
            .arg("-")
            .env_remove("TSPARSE_MAX_MEMORY_MB")
            .env("TSPARSE_QUERY_TIMEOUT_MS", "3000");
        if direct {
            command.arg("--direct");
        }
        piped(command, input)
    };
    for (direct, cost) in [(true, format!("; {DIRECT}")), (false, SERVICE.to_owned())] {
        let output = run(direct, &[]);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let stdout = String::from_utf8(output.stdout).unwrap();
        let headings: Vec<&str> = stdout
            .lines()
            .filter(|line| line.starts_with('['))
            .collect();
        assert_eq!(
            (stdout.lines().next().unwrap(), &headings[..]),
            (
                "2 of 5 selections found; no match: p.ts:gone; not searched: p.ts:P.slow, p.ts:P.next",
                &[
                    "[p.ts:P.quick] found",
                    "[p.ts:first and 1 more] found",
                    "[p.ts:gone] no match",
                ][..]
            )
        );
        assert!(
            stdout.contains("\np.ts:8008:7 use quick\n"),
            "an answer is whole: {stdout}"
        );
        let limit = format!("query exceeded TSPARSE_QUERY_TIMEOUT_MS (3000 ms){cost}");
        let notice = String::from_utf8(output.stderr).unwrap();
        assert_eq!(
            notice,
            format!(
                "2 selections were not searched, since a limit ended the request first: {limit}; \
                 search them with: tsparse --references --project tsconfig.json p.ts:P.slow p.ts:P.next\n"
            )
        );
        // A search that was cut short is an answer to read back.
        let mut show = service.command();
        show.args(["--show", "-"]);
        let shown = piped(show, &format!("{notice}{stdout}"));
        assert_eq!(shown.status.code(), Some(0), "{shown:?}");
        let output = run(direct, &["--json"]);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(output.stderr.is_empty(), "{output:?}");
        let answer: Value = serde_json::from_slice(&output.stdout).unwrap();
        let results = answer["results"].as_array().unwrap();
        assert_eq!((&answer["found"], results.len()), (&2.into(), 5));
        for (result, selector) in results.iter().zip(["p.ts:P.slow", "p.ts:P.next"]) {
            assert_eq!(result["selector"], selector);
            assert_eq!(result["error"]["reason"], "semantic_deadline");
            assert_eq!(
                result["error"]["message"],
                format!("not searched, since a limit ended the request first: {limit}")
            );
        }
        assert_eq!(results[3]["others"], serde_json::json!(["p.ts:4"]));
        // Counted, each has a row, and one that was not searched is no symbol
        // without uses.
        let output = run(direct, &["--summary"]);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert_eq!(
            String::from_utf8(output.stdout).unwrap(),
            "\
tsconfig.json: 5 symbols: 1 without uses, 1 not found, 2 not searched; coverage lexical and member, complete
p.ts:P.slow  not searched: a limit ended the request first
p.ts:P.next  not searched: a limit ended the request first
p.ts:1:22 P.quick  1 use: 1 own
p.ts:4:17 first  no uses
p.ts:gone  not found: no declaration, import, or export matches `gone`; candidates narrowed to p.ts, and no name in the searched files is spelled so
"
        );
        assert_eq!(
            String::from_utf8(output.stderr).unwrap(),
            format!(
                "tsconfig.json: 1 selection names the symbol of another row: p.ts:4\n{}",
                notice.replace(
                    "--project tsconfig.json",
                    "--project tsconfig.json --summary"
                )
            )
        );
    }
    // The first search had all of the limit, so it fails with it.
    let mut command = service.command();
    command
        .args(["--references", "--project", "tsconfig.json", "--direct"])
        .args(["p.ts:P.slow", "p.ts:P.next"])
        .env_remove("TSPARSE_MAX_MEMORY_MB")
        .env("TSPARSE_QUERY_TIMEOUT_MS", "3000");
    let output = piped(command, "");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        stdout.lines().next(),
        Some("0 of 2 selections found; failed: p.ts:P.slow; not searched: p.ts:P.next")
    );
    let limit = format!("query exceeded TSPARSE_QUERY_TIMEOUT_MS (3000 ms); {DIRECT}");
    assert!(
        stdout.contains(&format!("[p.ts:P.slow] failed\n{limit}\n")),
        "{stdout}"
    );
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        format!(
            "1 selection was not searched, since a limit ended the request first: {limit}; \
             search it with: tsparse --references --project tsconfig.json p.ts:P.next\n"
        )
    );
    // One search alone is what the limit ends, as for any request.
    let output = service
        .command()
        .args([
            "--references",
            "--project",
            "tsconfig.json",
            "--json",
            "p.ts:P.slow",
        ])
        .env_remove("TSPARSE_MAX_MEMORY_MB")
        .env("TSPARSE_QUERY_TIMEOUT_MS", "3000")
        .output()
        .unwrap();
    assert_eq!(
        limited(output, "semantic_deadline"),
        format!("query exceeded TSPARSE_QUERY_TIMEOUT_MS (3000 ms){SERVICE}")
    );
}

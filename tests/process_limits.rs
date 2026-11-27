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

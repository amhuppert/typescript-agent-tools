//! A temporary project and its CLI service in a private runtime directory,
//! which drop stops and removes.

use super::Fixture;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// The idle time of a test's service. Drop stops the service, so this only
/// has to outlast the test, and a loaded machine must never stop a service
/// between two requests a test expects one generation to answer: a test that
/// sends its service nothing for minutes, such as one checking that help
/// never reaches it, still finds it running.
pub const IDLE_SECS: &str = "3600";

pub struct Service {
    pub fixture: Fixture,
    pub runtime: PathBuf,
}

impl Service {
    /// A temporary `CONFIG` project with `files`.
    pub fn new(files: &[(&str, &str)]) -> Self {
        Self::of(super::project(files))
    }

    /// The same, with `files` made modules (`super::modules`).
    pub fn modules(files: &[(&str, &str)]) -> Self {
        Self::of(super::module_project(files))
    }

    /// A service for `fixture`, not yet started.
    pub fn of(fixture: Fixture) -> Self {
        // Unix socket paths are short, so not under the temporary directory.
        let runtime = Path::new("/tmp").join(format!(
            "tsps-{}-{}",
            std::process::id(),
            fixture.root.file_name().unwrap().to_str().unwrap()
        ));
        Self { fixture, runtime }
    }

    /// `tsparse` in the project directory, using this service's runtime
    /// directory, with the service idle time `IDLE_SECS`.
    pub fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_tsparse"));
        command
            .current_dir(&self.fixture.root)
            .env("TSPARSE_SERVICE_DIR", &self.runtime)
            .env("TSPARSE_SERVICE_IDLE_SECS", IDLE_SECS)
            .stdin(Stdio::null());
        command
    }

    /// `args` for this project's `tsconfig.json`, from its directory.
    pub fn run(&self, args: &[&str]) -> Output {
        self.command()
            .args(args)
            .args(["--project", "tsconfig.json"])
            .output()
            .unwrap()
    }

    /// `args` answered through the service and loaded in the process with
    /// `--direct`, which must agree byte for byte: the direct output.
    pub fn both(&self, args: &[&str]) -> Output {
        let served = self.run(args);
        let direct = self
            .command()
            .args(args)
            .args(["--project", "tsconfig.json", "--direct"])
            .output()
            .unwrap();
        assert_eq!(served.status.code(), direct.status.code(), "{args:?}");
        // Bytes, which a lossy reading could make look alike.
        for (served, direct) in [
            (&served.stdout, &direct.stdout),
            (&served.stderr, &direct.stderr),
        ] {
            assert!(
                served == direct,
                "{args:?}: {} != {}",
                String::from_utf8_lossy(served),
                String::from_utf8_lossy(direct)
            );
        }
        direct
    }

    /// The groups of a reference name query, through the service, with
    /// every occurrence, which a display cap would otherwise bound.
    pub fn query(&self, name: &str) -> Value {
        json(self.run(&["--references", "--name", name, "--json", "--limit", "all"]))
    }

    /// The status document. Between two calls only `idle_remaining_secs`
    /// changes while one service runs; compare the others (`stable_status`).
    pub fn status(&self) -> Value {
        json(self.run(&["--references-status", "--json"]))
    }

    /// The status fields that stay the same while one service runs: all
    /// but the idle seconds it has left.
    pub fn stable_status(&self) -> Value {
        let mut status = self.status();
        status
            .as_object_mut()
            .unwrap()
            .remove("idle_remaining_secs");
        status
    }

    /// The number of generations the running service has published, or 0.
    pub fn generation(&self) -> u64 {
        self.status()["generation"].as_u64().unwrap()
    }

    /// Stops the services of this runtime directory. Each spelling of a
    /// configuration has its own, and only that spelling stops it, so those a
    /// test asked for other than as `tsconfig.json` in the project directory
    /// are found among the processes, whose arguments name a configuration
    /// below the project's directory.
    fn stop(&self) {
        let _ = self.run(&["--references-stop"]);
        // A stopped service has removed its socket.
        let runs = std::fs::read_dir(&self.runtime).is_ok_and(|entries| {
            let mut paths = entries.flatten().map(|entry| entry.path());
            paths.any(|path| path.extension().is_some_and(|kind| kind == "sock"))
        });
        if !runs {
            return;
        }
        let Ok(processes) = Command::new("ps").args(["-Aww", "-o", "args="]).output() else {
            return;
        };
        let project = self.fixture.root.file_name().unwrap().to_str().unwrap();
        let below = format!("/{project}/");
        for process in String::from_utf8_lossy(&processes.stdout).lines() {
            if let Some((_, config)) = process.split_once(" --references-serve --project ")
                && config.contains(&below)
            {
                let mut stop = self.command();
                let _ = stop
                    .args(["--references-stop", "--project", config])
                    .output();
            }
        }
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        self.stop();
        let _ = std::fs::remove_dir_all(&self.runtime);
    }
}

/// The JSON document of a successful command that wrote nothing to stderr.
pub fn json(output: Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

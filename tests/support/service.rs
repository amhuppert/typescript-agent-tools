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

    /// A guard that stops, when dropped, the service of `config` as spelled
    /// from `directory` in this service's runtime directory: one a test's
    /// requests start for another spelling, which this fixture's drop, for
    /// `tsconfig.json` in the project directory, does not reach. Create it
    /// before the first such request, so that a failed assertion stops that
    /// service too.
    pub fn stops(&self, directory: impl Into<PathBuf>, config: &str) -> Stops<'_> {
        Stops {
            service: self,
            directory: directory.into(),
            config: config.to_owned(),
        }
    }

    /// The number of generations the running service has published, or 0.
    pub fn generation(&self) -> u64 {
        self.status()["generation"].as_u64().unwrap()
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        let _ = self.run(&["--references-stop"]);
        let _ = std::fs::remove_dir_all(&self.runtime);
    }
}

/// See `Service::stops`. Declared after its `Service`, it drops first,
/// while the runtime directory still exists.
pub struct Stops<'s> {
    service: &'s Service,
    directory: PathBuf,
    config: String,
}

impl Stops<'_> {
    /// `args` for this configuration, from its directory.
    pub fn run(&self, args: &[&str]) -> Output {
        self.service
            .command()
            .current_dir(&self.directory)
            .args(args)
            .args(["--project", &self.config])
            .output()
            .unwrap()
    }
}

impl Drop for Stops<'_> {
    fn drop(&mut self) {
        let _ = self.run(&["--references-stop"]);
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

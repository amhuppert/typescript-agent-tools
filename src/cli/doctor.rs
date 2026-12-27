//! The doctor (`--doctor`): a report of what project queries
//! depend on, one line per check, in the design's order (design, step 5):
//! the build, the environment, and the runtime directory, and with
//! `--project` the configuration, its service, and the limits that service
//! inherited. It decides nothing itself: each check asks the owner of its
//! answer (`super::version`, `process_limits::Environment`, and the
//! service's endpoint, identity, and status) and reports a failure that
//! owner gives as a finding, with its remedy. Only an explicit `--load`
//! can start the service and ask it to load the project.

use super::Failure;
use super::command_line;
use super::delivery::{self, Delivered, Delivery, FINDINGS, Route};
use super::paths;
use super::registry::{FlagId, OperationId};
use super::request::Doctor;
use crate::process_limits::{self, Environment, Limits, Setting};
use crate::service::{self, Status};
use serde_json::{Value, json};
use std::io;
use std::path::{Path, PathBuf};
use typescript_parser::allocator::{HugePages, Observed};
use typescript_parser::analysis::{AnalysisError, InputError, InputErrorKind};
use typescript_parser::project::{
    self, ProjectRequest, ProjectResponse, TypesProvider, UnresolvedImports,
};

/// The command that stops the project's service, whose replacement reads
/// the environment of the request that starts it.
fn stop_command(config: &str) -> Vec<String> {
    vec![
        "tsparse".into(),
        FlagId::ReferencesStop.to_string(),
        FlagId::Project.to_string(),
        config.into(),
    ]
}

/// One check: what it found, or what it confirmed.
struct Check {
    name: &'static str,
    outcome: Result<String, Finding>,
}

/// What a check found: its detail, and where one exists, why the
/// constraint holds and the remedy, a command or a sentence.
struct Finding {
    detail: String,
    why: Option<&'static str>,
    next: Option<Vec<String>>,
    remedy: Option<String>,
    load: Option<LoadFinding>,
}

enum LoadFinding {
    Unavailable(&'static str),
    Partial(Box<UnresolvedImports>),
}

impl Finding {
    fn new(detail: String) -> Self {
        Self {
            detail,
            why: None,
            next: None,
            remedy: None,
            load: None,
        }
    }
}

/// A failure an owner reports, with its remedy, as a finding.
impl From<&Failure> for Finding {
    fn from(failure: &Failure) -> Self {
        Self {
            detail: failure.message().to_string(),
            why: failure.why(),
            next: failure.next().map(<[String]>::to_vec),
            remedy: failure.remedy().map(str::to_string),
            load: None,
        }
    }
}

/// Print the report `request` asks for: text, or with `--json` one
/// document, on stdout, exiting with `FINDINGS` when a check found
/// something.
pub(crate) fn run(request: &Doctor) -> Result<(), Delivered> {
    let checks = checks(request.project.as_deref(), request.load);
    let found: Vec<&str> = checks
        .iter()
        .filter(|check| check.outcome.is_err())
        .map(|check| check.name)
        .collect();
    let route = Route {
        format: request.format,
        pretty: request.pretty,
        output: None,
        new_file: false,
        operation: Some(OperationId::Doctor.operation().name),
        fields: &[],
    };
    let code = if found.is_empty() { 0 } else { FINDINGS };
    delivery::deliver(
        route,
        Ok(Delivery {
            code,
            document: Box::new(|writer, pretty| {
                delivery::write_document(
                    writer,
                    &document(&checks, request.project.as_deref(), &found),
                    pretty,
                )
            }),
            text: delivery::text(|| text(&checks, request.project.as_deref(), &found)),
            text_is_result: true,
        }),
    )
}

/// Every check, in order.
fn checks(project: Option<&str>, load: bool) -> Vec<Check> {
    // A real query can create the runtime directory and start the service.
    // Report both as they stand after that request, even if loading failed.
    let loaded = project.filter(|_| load).map(project_load);
    let status = project.map(|config| (config, service::observe(config)));
    let running = matches!(&status, Some((_, Ok(Status::Running(_)))));
    let mut checks = vec![build(), environment(), runtime_directory(project, running)];
    if let Some((config, status)) = status {
        checks.push(configuration(config));
        checks.push(compatibility(config));
        checks.push(service_check(config, &status));
        checks.push(service_limits(config, &status));
        if let Ok(Status::Running(running)) = &status
            && let Some(observed) = typescript_parser::allocator::observe(Some(running.pid))
        {
            checks.push(service_huge_pages(config, observed));
        }
        if let Some(outcome) = loaded {
            checks.push(Check {
                name: "project load",
                outcome,
            });
        }
    }
    checks
}

fn unavailable(stage: &'static str, mut finding: Finding) -> Finding {
    finding.detail = format!(
        "{stage} failed, project coverage unavailable. {}",
        finding.detail
    );
    finding.load = Some(LoadFinding::Unavailable(stage));
    finding
}

/// Use the same service, snapshot and missing-import policy as navigation.
/// A bound project can still have paths on which navigation is incomplete.
fn project_load(config: &str) -> Result<String, Finding> {
    match super::query::project(config, ProjectRequest::CheckLoad, false) {
        Err(failure) => {
            let stage = if failure.code() == super::failure::Code::Environment {
                "environment"
            } else {
                "service"
            };
            Err(unavailable(stage, (&failure).into()))
        }
        Ok(Err(error)) => {
            let stage = match &error {
                AnalysisError::Input(input) => match input.kind {
                    InputErrorKind::Io => "I/O",
                    InputErrorKind::Config => "configuration",
                    InputErrorKind::Syntax => "syntax",
                    InputErrorKind::ResourceLimit => "resource limit",
                    InputErrorKind::Unsupported => "unsupported input",
                    InputErrorKind::Binding => "binding",
                    InputErrorKind::UnresolvedImport => "resolution",
                },
                AnalysisError::Query(_) => "query",
                AnalysisError::Semantic(_) => "semantic analysis",
            };
            let remedy = match &error {
                AnalysisError::Input(input) => missing_types(config, input),
                AnalysisError::Query(_) | AnalysisError::Semantic(_) => None,
            };
            let detail = error.to_string();
            Err(unavailable(
                stage,
                Finding {
                    remedy,
                    ..Finding::new(detail)
                },
            ))
        }
        Ok(Ok(ProjectResponse::CheckLoad(None))) => Ok("project loaded and bound".into()),
        Ok(Ok(ProjectResponse::CheckLoad(Some(issue)))) => {
            let detail = unresolved(&issue, str::to_owned);
            Err(Finding {
                load: Some(LoadFinding::Partial(issue)),
                remedy: Some("repair the import or supply the missing module, then retry".into()),
                ..Finding::new(detail)
            })
        }
        Ok(Ok(_)) => unreachable!("a load check returns a load report"),
    }
}

/// What to do about a load that fails for want of a type definition file: get
/// the package that has it, or correct what names it, at the place that the
/// failure gives.
fn missing_types(config: &str, failure: &InputError) -> Option<String> {
    let missing = match project::missing_types(Path::new(config), failure) {
        Ok(missing) => missing?,
        // The project has changed since, or the disk fails.
        Err(error) => return Some(format!("what would have the file is not known: {error}")),
    };
    let remedy = match &missing.provider {
        TypesProvider::Absent(packages) => {
            let absent = match &packages[..] {
                [package] => format!("{package} is not installed, which should have the file"),
                packages => format!(
                    "neither {} is installed, one of which should have the file",
                    packages.join(" nor ")
                ),
            };
            format!("install the project's packages: {absent}")
        }
        // The type roots have it, and the configuration names none.
        TypesProvider::Installed(package) if failure.position.is_none() => format!(
            "reinstall {package}, or list the packages that the project needs in compilerOptions.types, which leaves out the others"
        ),
        TypesProvider::Installed(package) => format!(
            "correct the name there, or install a version of {package} that has the file: the one installed has none for it"
        ),
        TypesProvider::OutsideTypeRoots(package) => format!(
            "{package} has the file, but compilerOptions.typeRoots keeps compilerOptions.types to its own directories: remove typeRoots, or name the file with /// <reference types=\"{}\" /> in a source file instead",
            missing.name
        ),
        TypesProvider::Project => {
            "correct the name there, or supply the file that it stands for".to_owned()
        }
    };
    Some(format!("{remedy}; then retry"))
}

/// The first request a load left unresolved, naming its files by `name`.
fn unresolved(issue: &UnresolvedImports, name: impl Fn(&str) -> String) -> String {
    let site = &issue.location;
    let path: Vec<String> = issue.path.iter().map(|file| name(file)).collect();
    format!(
        "resolution failed at {}:{}:{} ({} unresolved). {} -> {:?}. Known definitions remain available. Reference coverage may be partial.",
        name(&site.file),
        site.start.line,
        site.start.column,
        issue.count,
        path.join(" -> "),
        issue.specifier,
    )
}

/// What `/proc` shows of a running service's huge pages, on Linux with
/// glibc (`allocator::observe`): whether THP is allowed for it, whether
/// glibc advised its heap, and how much is on huge pages. A heap on small
/// pages passes, since the caller may have chosen it; a state that cannot
/// be read is a finding.
fn service_huge_pages(config: &str, observed: io::Result<Observed>) -> Check {
    Check {
        name: "service huge pages",
        outcome: match observed {
            // Every process of this build clears the flag at start
            // (`allocator::start`), so a service of this build that still
            // has it set failed to: the error stayed in that process, and
            // a run in the foreground prints it.
            Ok(observed) if !observed.allowed => Err(Finding {
                why: Some(SMALL_PAGES),
                remedy: Some(format!(
                    "stop the service and run {} in the foreground, as it would be started: it prints why it could not clear its THP-disable flag",
                    command_line::render(&[
                        "tsparse".to_string(),
                        FlagId::ReferencesServe.to_string(),
                        FlagId::Project.to_string(),
                        config.to_string(),
                    ])
                )),
                ..Finding::new(format!(
                    "{observed}: the service could not clear its THP-disable flag at start"
                ))
            }),
            Ok(observed) => Ok(observed.to_string()),
            Err(error) => Err(Finding::new(format!(
                "the service's huge pages cannot be observed: {error}"
            ))),
        },
    }
}

/// What a service this process starts is given (`allocator::service_tunables`),
/// for the `build:` line: the tunable, or why the environment passes on
/// unchanged without it. Only Linux with glibc observes huge pages.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
fn service_given() -> String {
    service_clause(typescript_parser::allocator::service_tunables())
}
#[cfg(not(all(target_os = "linux", target_env = "gnu")))]
fn service_given() -> String {
    String::new()
}

/// `service_given`, for one decision.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
fn service_clause(tunables: typescript_parser::allocator::ServiceTunables) -> String {
    use typescript_parser::allocator::ServiceTunables;
    match tunables {
        ServiceTunables::Add(tunables) => format!("a service this starts is given {tunables}"),
        ServiceTunables::CallerSet => {
            "a service this starts keeps GLIBC_TUNABLES as this environment sets it".to_string()
        }
        ServiceTunables::EnvironmentKept => "a service this starts is not given glibc.malloc.hugetlb=1 and stays on small pages: this environment has a name twice or an entry without '=', which passes on unchanged only if nothing is added".to_string(),
    }
}

/// Why a heap on small pages matters.
const SMALL_PAGES: &str = "a large value-flow request runs about 10% slower with its heap on small pages; answers are unchanged";

/// The build stamp and what this build can do on its platform: the
/// project service and applying a plan, which every build has, as the
/// crate builds only on macOS and Linux (ENVELOPE.md); memory
/// monitoring, which every query's watchdog needs, asked of
/// `process_limits` by sampling this process; and on Linux with glibc,
/// what `/proc` shows of this process's huge pages (`allocator::observe`:
/// the THP flag the allocator's owner cleared at start, whether glibc
/// advised the heap, the memory on huge pages), with a failure to clear
/// the flag (`allocator::huge_pages`) as a finding, and what a service
/// this starts is given (`allocator::service_tunables`).
fn build() -> Check {
    build_with(
        process_limits::memory_footprint(),
        typescript_parser::allocator::huge_pages(),
        typescript_parser::allocator::observe(None),
    )
}

/// The build check, given what sampling this process's memory gave, what
/// the allocator's owner did about huge pages, and what `/proc` shows.
fn build_with(
    memory: io::Result<u64>,
    huge_pages: Option<&HugePages>,
    observed: Option<io::Result<Observed>>,
) -> Check {
    let mut detail = format!(
        "{} on {} {}: project service yes, {} yes",
        super::version(),
        std::env::consts::OS,
        std::env::consts::ARCH,
        FlagId::Apply,
    );
    let mut why = None;
    match memory {
        Ok(_) => detail.push_str(", memory monitoring yes"),
        Err(error) => {
            detail.push_str(&format!(", memory monitoring no: {error}"));
            why = Some("every read-only query samples its memory and fails without it");
        }
    }
    if let Some(HugePages::Failed { step, error }) = huge_pages {
        detail.push_str(&format!(", huge pages no: cannot {step}: {error}"));
        why = why.or(Some(SMALL_PAGES));
    } else if let Some(observed) = observed {
        match observed {
            Ok(observed) => {
                detail.push_str(&format!(", huge pages: {observed}; {}", service_given()));
            }
            Err(error) => {
                detail.push_str(&format!(", huge pages cannot be observed: {error}"));
                why = why.or(Some(SMALL_PAGES));
            }
        }
    }
    Check {
        name: "build",
        outcome: match why {
            None => Ok(detail),
            Some(why) => Err(Finding {
                why: Some(why),
                ..Finding::new(detail)
            }),
        },
    }
}

/// Each variable as the environment's owner reads it: every invalid
/// value, then the value or default of each valid one.
fn environment() -> Check {
    let mut invalid = Vec::new();
    let mut valid = Vec::new();
    for setting in Environment::settings() {
        match setting {
            Setting::Valid {
                name,
                value,
                default: true,
            } => valid.push(format!("{name}={value} (default)")),
            Setting::Valid {
                name,
                value,
                default: false,
            } => valid.push(format!("{name}={value}")),
            Setting::Invalid(message) => invalid.push(message),
        }
    }
    let valid = valid.join(", ");
    Check {
        name: "environment",
        outcome: if invalid.is_empty() {
            Ok(valid)
        } else {
            invalid.push(valid);
            Err(Finding::new(invalid.join("; ")))
        },
    }
}

/// The runtime directory a project query would use, as the service's
/// endpoint chooses and observes it: the directory and the rule that chose
/// it, then what it found, or the failure a query would report there with
/// its remedy, so a finding still says why that directory was chosen. The
/// project's service may be `running`.
fn runtime_directory(project: Option<&str>, running: bool) -> Check {
    let outcome = match service::inspect_directory(project, running) {
        Err(failure) => Err((&failure).into()),
        Ok(inspection) => match inspection.found {
            Ok(found) => Ok(format!("{} {found}", inspection.chosen)),
            Err(failure) => Err(Finding {
                detail: format!("{}: {}", inspection.chosen, failure.message()),
                ..(&failure).into()
            }),
        },
    };
    Check {
        name: RUNTIME_DIRECTORY,
        outcome,
    }
}

const RUNTIME_DIRECTORY: &str = "runtime directory";
const CONFIGURATION: &str = "configuration";

/// The configuration as given, its absolute form, which keys its service,
/// and whether it can be read, which reading it without waiting answers;
/// nothing parses it.
fn configuration(config: &str) -> Check {
    let absolute = match absolute(config) {
        Ok(absolute) => absolute,
        Err(failure) => {
            return Check {
                name: CONFIGURATION,
                outcome: Err((&failure).into()),
            };
        }
    };
    Check {
        name: CONFIGURATION,
        outcome: match readable(Path::new(config)) {
            Ok(()) => Ok(format!(
                "{config} is {}, a readable file; another spelling of the same file would own a separate service",
                absolute.display()
            )),
            Err(error) => Err(Finding::new(format!(
                "{config} ({}) cannot be read: {error}",
                absolute.display()
            ))),
        },
    }
}

/// The compiler the configuration's project is read for, as loading
/// selects it (`project::compatibility`), without reading the
/// configuration's contents: a selection loading would refuse is a finding.
fn compatibility(config: &str) -> Check {
    Check {
        name: "compatibility",
        outcome: typescript_parser::project::compatibility(Path::new(config)).map_err(|error| {
            Finding {
                remedy: Some(
                    "repair or reinstall the TypeScript package that manifest belongs to, or remove it"
                        .into(),
                ),
                ..Finding::new(error.to_string())
            }
        }),
    }
}

/// The configuration's absolute spelling, as its service is keyed.
fn absolute(config: &str) -> Result<PathBuf, Failure> {
    service::absolute(config)
}

/// Read `path` to its end when it names a regular file, following symbolic
/// links as loading does. Another kind of file, such as a pipe an open would
/// wait on, is refused before it is opened (ENVELOPE.md, "Accepted inputs");
/// a path replaced by a pipe between the check and the open can block, which
/// ENVELOPE.md accepts.
fn readable(path: &Path) -> io::Result<()> {
    if !std::fs::metadata(path)?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "not a regular file",
        ));
    }
    io::copy(&mut std::fs::File::open(path)?, &mut io::sink())?;
    Ok(())
}

/// Whether the project's service runs, and if so what it reports of
/// itself, whose build must be this one; and if not, what an earlier start
/// left that the next start removes (`service::leftovers`).
fn service_check(config: &str, status: &Result<Status, Failure>) -> Check {
    let outcome = match status {
        Err(failure) => Err(failure.into()),
        Ok(Status::Absent) => match service::leftovers(config) {
            Ok(left) => Ok(std::iter::once(format!(
                "no service is running for {config}; the next project query starts one"
            ))
            .chain(left)
            .collect::<Vec<_>>()
            .join("; ")),
            Err(failure) => Err((&failure).into()),
        },
        Ok(Status::Running(running)) => {
            let now = service::unix_seconds(std::time::SystemTime::now());
            // A clock set back since the service started reads as no time.
            let started = (now - running.started_unix).max(0) as u64;
            let detail = format!(
                "running: {}; started {} ago",
                running.summary(),
                service::seconds(started)
            );
            let build = env!("TSPARSE_SERVICE_BUILD");
            if running.build == build {
                Ok(detail)
            } else {
                Err(Finding {
                    next: Some(stop_command(config)),
                    ..Finding::new(format!("{detail}; this build is {build}"))
                })
            }
        }
    };
    Check {
        name: "service",
        outcome,
    }
}

/// `limits` as a report names them: each variable and its value.
fn named(limits: &Limits) -> String {
    let [(memory, megabytes), (timeout, milliseconds)] = limits.named();
    format!("{memory} {megabytes} and {timeout} {milliseconds}")
}

/// The limits the running service inherited beside this environment's: a
/// service keeps the environment it started with, so a difference is a
/// finding whose remedy is to stop it.
fn service_limits(config: &str, status: &Result<Status, Failure>) -> Check {
    let finding = |detail: String| Check {
        name: "service limits",
        outcome: Err(Finding::new(detail)),
    };
    let current = match Environment::read() {
        Ok(environment) => environment.limits(),
        Err(failure) => {
            return finding(format!(
                "this environment's limits cannot be read: {}",
                failure.message()
            ));
        }
    };
    let running = match status {
        Err(_) => {
            return finding("the service's limits cannot be read without its status".into());
        }
        Ok(Status::Absent) => {
            return Check {
                name: "service limits",
                outcome: Ok(format!(
                    "no service is running; one started from this environment takes {}",
                    named(&current)
                )),
            };
        }
        Ok(Status::Running(running)) => running,
    };
    let differences: Vec<String> = running
        .limits
        .named()
        .into_iter()
        .zip(current.named())
        .filter(|((_, inherited), (_, now))| inherited != now)
        .map(|((name, inherited), (_, now))| {
            format!("{name} {inherited} inherited at start, {now} in this environment")
        })
        .collect();
    Check {
        name: "service limits",
        outcome: if differences.is_empty() {
            Ok(format!("{}, as in this environment", named(&current)))
        } else {
            Err(Finding {
                why: Some("a service keeps the environment it started with"),
                next: Some(stop_command(config)),
                ..Finding::new(differences.join("; "))
            })
        },
    }
}

/// The report as text, without the final newline delivery adds: one line
/// per check, `CHECK: detail`, a finding's `why` and `next` lines in a
/// failure's order, and the verdict.
fn text(checks: &[Check], project: Option<&str>, found: &[&str]) -> String {
    let mut lines = Vec::new();
    // Two checks are about an absolute name itself: the one that keys the
    // configuration's service, and the directory whose socket paths have a
    // length limit. Every other line names files as text does.
    let named = |check: &Check, detail: &str| match check.name {
        CONFIGURATION | RUNTIME_DIRECTORY => detail.to_owned(),
        _ => paths::message(detail),
    };
    for check in checks {
        match &check.outcome {
            Ok(detail) => lines.push(format!("{}: {}", check.name, named(check, detail))),
            Err(finding) => {
                let detail = match (&finding.load, project) {
                    (Some(LoadFinding::Partial(issue)), Some(config)) => {
                        let project = paths::project(config);
                        unresolved(issue, |file| paths::place(Some(&project), file))
                    }
                    _ => named(check, &finding.detail),
                };
                lines.push(format!("{}: {detail}", check.name));
                if let Some(why) = finding.why {
                    lines.push(format!("  why: {why}"));
                }
                if let Some(next) = &finding.next {
                    lines.push(format!("  next: {}", command_line::render(next)));
                }
                if let Some(remedy) = &finding.remedy {
                    lines.push(format!("  next: {remedy}"));
                }
            }
        }
    }
    lines.push(if found.is_empty() {
        format!("ok: {} checks pass", checks.len())
    } else {
        format!("findings: {}", found.join(", "))
    });
    lines.join("\n")
}

/// The report as one document, with an entry per check: its name, status,
/// detail, and a finding's `why`, `next.argv`, and `remedy`.
fn document(checks: &[Check], project: Option<&str>, found: &[&str]) -> Value {
    let entries: Vec<Value> = checks
        .iter()
        .map(|check| match &check.outcome {
            Ok(detail) => json!({"name": check.name, "status": "pass", "detail": detail}),
            Err(finding) => {
                let mut entry =
                    json!({"name": check.name, "status": "finding", "detail": finding.detail});
                if let Some(why) = finding.why {
                    entry["why"] = json!(why);
                }
                if let Some(next) = &finding.next {
                    entry["next"] = json!({ "argv": next });
                }
                if let Some(remedy) = &finding.remedy {
                    entry["remedy"] = json!(remedy);
                }
                match &finding.load {
                    Some(LoadFinding::Partial(issue)) => {
                        entry["stage"] = json!("resolution");
                        entry["coverage"] = json!("partial");
                        entry["unresolved"] = json!(issue.count);
                        entry["importer"] = json!(issue.location.file);
                        entry["position"] = json!(issue.location.start);
                        entry["specifier"] = json!(issue.specifier);
                        entry["path"] = json!(issue.path);
                    }
                    Some(LoadFinding::Unavailable(stage)) => {
                        entry["stage"] = json!(stage);
                        entry["coverage"] = json!("unavailable");
                    }
                    None => {}
                }
                entry
            }
        })
        .collect();
    let mut document = json!({
        "operation": OperationId::Doctor.operation().name,
        "outcome": if found.is_empty() { "pass" } else { "findings" },
        "checks": entries,
    });
    if let Some(config) = project {
        document["project"] = json!(config);
    }
    document
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::service::Running;

    fn running(build: &str) -> Status {
        Status::Running(Running {
            pid: 7,
            generation: 2,
            build: build.into(),
            limits: Environment::read().unwrap().limits(),
            idle_secs: 600,
            idle_remaining_secs: 432,
            started_unix: service::unix_seconds(std::time::SystemTime::now()),
        })
    }

    /// A service reached through its endpoint is this build's, since its
    /// key and its identity check include the build; a report of another
    /// is a finding whose remedy stops it.
    #[test]
    fn a_service_of_another_build_is_a_finding() {
        let build = env!("TSPARSE_SERVICE_BUILD");
        let same = service_check("tsconfig.json", &Ok(running(build)));
        assert_eq!(
            same.outcome.ok(),
            Some(format!(
                "running: pid 7, generation 2, build {build}, idle 10m, 7m12s remaining; started 0s ago"
            ))
        );
        let Err(other) = service_check("tsconfig.json", &Ok(running("other"))).outcome else {
            panic!("another build passes");
        };
        assert_eq!(
            other.detail,
            format!(
                "running: pid 7, generation 2, build other, idle 10m, 7m12s remaining; started 0s ago; this build is {build}"
            )
        );
        assert_eq!(
            other.next.as_deref().map(command_line::render),
            Some("tsparse --references-stop --project tsconfig.json".into())
        );
    }

    /// Every query samples its memory, so a sampler that fails is a finding.
    #[test]
    fn memory_monitoring_that_fails_is_a_finding() {
        assert!(build_with(Ok(1), None, None).outcome.is_ok());
        let Err(finding) = build_with(Err(io::Error::other("no sampler")), None, None).outcome
        else {
            panic!("a failed sampler passes");
        };
        assert!(
            finding
                .detail
                .ends_with(", memory monitoring no: no sampler"),
            "{}",
            finding.detail
        );
        assert_eq!(
            finding.why,
            Some("every read-only query samples its memory and fails without it")
        );
    }

    /// The observed state passes, whatever it is, naming what a started
    /// service is given; a flag that could not be cleared, or a state that
    /// cannot be read, is a finding after the build's other capabilities.
    #[test]
    fn huge_pages_that_failed_are_a_finding() {
        let observed = Observed {
            allowed: true,
            heap_advised: false,
            huge_kb: 0,
        };
        let allowed = build_with(Ok(1), Some(&HugePages::Allowed), Some(Ok(observed)));
        let detail = allowed
            .outcome
            .unwrap_or_else(|finding| panic!("{}", finding.detail));
        assert!(
            detail.contains(
                ", memory monitoring yes, huge pages: THP allowed, heap not advised, 0 kB on huge pages"
            ),
            "{detail}"
        );
        #[cfg(all(target_os = "linux", target_env = "gnu"))]
        assert!(detail.contains("; a service this starts "), "{detail}");
        let failed = HugePages::Failed {
            step: "clear the inherited THP-disable flag (prctl PR_SET_THP_DISABLE)",
            error: io::Error::other("denied"),
        };
        let Err(finding) = build_with(Ok(1), Some(&failed), Some(Ok(observed))).outcome else {
            panic!("a failed step passes");
        };
        assert!(
            finding.detail.ends_with(
                ", huge pages no: cannot clear the inherited THP-disable flag (prctl PR_SET_THP_DISABLE): denied"
            ),
            "{}",
            finding.detail
        );
        assert!(finding.why.is_some_and(|why| why.contains("slower")));
        let Err(unread) = build_with(
            Ok(1),
            Some(&HugePages::Allowed),
            Some(Err(io::Error::other("no proc"))),
        )
        .outcome
        else {
            panic!("an unread state passes");
        };
        assert!(
            unread
                .detail
                .ends_with(", huge pages cannot be observed: no proc"),
            "{}",
            unread.detail
        );
        assert!(
            service_huge_pages("tsconfig.json", Ok(observed))
                .outcome
                .is_ok()
        );
        assert!(
            service_huge_pages("tsconfig.json", Err(io::Error::other("gone")))
                .outcome
                .is_err()
        );
        // A service of this build with THP still disabled failed to clear
        // its flag; the finding names the run that prints why.
        let Err(disabled) = service_huge_pages(
            "tsconfig.json",
            Ok(Observed {
                allowed: false,
                ..observed
            }),
        )
        .outcome
        else {
            panic!("a service with THP disabled passes");
        };
        assert_eq!(
            disabled.detail,
            "THP disabled, heap not advised, 0 kB on huge pages: the service could not clear its THP-disable flag at start"
        );
        assert!(disabled.remedy.is_some_and(|remedy| {
            remedy.contains("--references-serve --project tsconfig.json in the foreground")
        }));
        // A configuration path that needs quoting round-trips through a
        // shell (`command_line::render`).
        let Err(spaced) = service_huge_pages(
            "my project/tsconfig.json",
            Ok(Observed {
                allowed: false,
                ..observed
            }),
        )
        .outcome
        else {
            panic!("a service with THP disabled passes");
        };
        assert!(
            spaced.remedy.as_deref().is_some_and(|remedy| {
                remedy.contains(
                "tsparse --references-serve --project 'my project/tsconfig.json' in the foreground"
            )
            }),
            "{:?}",
            spaced.remedy
        );
    }

    /// The `build:` line names each reason a started service gets no
    /// tunable.
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    #[test]
    fn the_build_line_names_why_a_service_gets_no_tunable() {
        use typescript_parser::allocator::ServiceTunables;
        assert_eq!(
            service_clause(ServiceTunables::Add("glibc.malloc.hugetlb=1")),
            "a service this starts is given glibc.malloc.hugetlb=1"
        );
        assert_eq!(
            service_clause(ServiceTunables::CallerSet),
            "a service this starts keeps GLIBC_TUNABLES as this environment sets it"
        );
        assert!(
            service_clause(ServiceTunables::EnvironmentKept)
                .contains("has a name twice or an entry without '='")
        );
    }
}

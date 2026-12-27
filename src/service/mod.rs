//! Local process reuse for CLI project queries: every operation a
//! `ProjectRequest` names, which are references (`--references`, by name,
//! position or search), outline (`--outline`), show (`--show`), edit
//! selection (the editing operations, whose files the CLI writes), types
//! (`--type`), value flow (`--value-flow`) and constructs (`--constructs`).
//! One service per configuration keeps a `ProjectSession`, whose one request
//! boundary refreshes the generation before every operation. The wire
//! format, rendezvous, startup races, the client's wait (`Wait`), giving
//! memory back after the requests that free much of it and after a load
//! (`Answered`), and shutdown belong here; callers supply complete
//! operations.
//!
//! Each transport failure is a `Failure` with its own `transport.*` code,
//! made where its cause is known and kept until `cli::delivery` delivers
//! it: the runtime directory, its socket, its lock files, a service's
//! startup, a wait that ran out, an exchange the other side cannot use, and
//! a service of another identity. Each leaves this module's entry points
//! naming the doctor (`diagnosed`), which observes the same owners without
//! that suffix: the status (`observe`), the runtime directory
//! (`inspect_directory`), and the configuration's identity (`absolute`).

mod lease;
pub(crate) mod runtime;

pub(crate) use lease::user_id;

use crate::cli::Failure;
use crate::cli::command_line;
use crate::cli::delivery;
use crate::cli::failure::{Category, Code};
use crate::cli::registry::FlagId;
use crate::process_limits::{Context, Environment, Limits};
use runtime::{Rule, RuntimeDirectory};
use serde::{Deserialize, Serialize};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io::{self, BufRead, BufReader, BufWriter, Read, Write};
use std::os::unix::fs::{DirBuilderExt, FileTypeExt, MetadataExt, OpenOptionsExt};
use std::os::unix::net::{SocketAddr, UnixListener, UnixStream};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime};
use typescript_parser::analysis::AnalysisError;
use typescript_parser::project::{
    LoadsFreeing, Progress, ProjectRequest, ProjectResponse, ProjectSession,
};
use typescript_parser::selections::{Question, SelectionsRequest};

const STARTUP_WAIT: Duration = Duration::from_secs(10);
const SOCKET_WAIT: Duration = Duration::from_secs(5);
/// How long a client about to start a service waits for the writer of a
/// staged startup diagnostic (`Endpoint::discard_start_errors`).
const STAGED_WRITER_WAIT: Duration = Duration::from_secs(5);
const POLL: Duration = Duration::from_millis(20);
const REQUEST_LIMIT: u64 = 1 << 20;
/// The permissions of the runtime directory: everything for its owner, and
/// nothing for anyone else.
const PRIVATE_DIRECTORY: u32 = 0o700;
/// The hexadecimal digits of an endpoint's key, which names its files.
const KEY_DIGITS: usize = 16;

/// How long a client waits for its service's answer: the one owner of that
/// decision (`docs/flow-design.md`, "The client's wait"). A query waits
/// `floor` or, when longer, its own environment's `TSPARSE_QUERY_TIMEOUT_MS`
/// (`Limits::deadline`) and `margin`, so a raised deadline lengthens the
/// wait. The deadline is the client's: a service started with other limits
/// runs the query under its own, and the time a request waits behind others
/// on the same service counts against this wait.
#[derive(Clone, Copy)]
struct Wait {
    floor: Duration,
    margin: Duration,
    /// The longest single socket timeout a read sets (`Patient`).
    piece: Duration,
}

impl Wait {
    /// 300 s, as before deadlines governed the wait, and a 15 s margin in
    /// which a service whose deadline fired writes that failure: its
    /// watchdog notices within its poll and writes within `SOCKET_WAIT`.
    const SERVICE: Wait = Wait {
        floor: Duration::from_secs(300),
        margin: Duration::from_secs(15),
        piece: Self::LONGEST,
    };

    /// The longest socket timeout every platform holds: XNU converts it to
    /// nanoseconds in 64 bits (about 584 years), where a larger timeout
    /// wraps to a short one. About 136 years; a longer wait is waited in
    /// pieces of it (`Patient`).
    const LONGEST: Duration = Duration::from_secs(u32::MAX as u64);

    /// The wait for the answer to a request under `deadline`; status and
    /// stop, which run no query, pass zero and wait the floor.
    fn answer(&self, deadline: Duration) -> Duration {
        self.floor.max(deadline.saturating_add(self.margin))
    }
}

/// A client's reads of its answer, all within one wait, which ends at
/// `until` (`None`: past what the clock can name, so it has no end). Each
/// blocks in socket timeouts of at most `piece` (`Wait::LONGEST`), so that
/// no wait is cut short by what a platform's socket timeout can hold. Once
/// the wait has run out, what has already arrived is still read without
/// blocking; a read that would block is `TimedOut`, so an answer that is
/// still incomplete then is a timeout.
struct Patient<'a> {
    stream: &'a UnixStream,
    until: &'a std::cell::Cell<Option<Instant>>,
    piece: Duration,
}

/// The one answer `stream` carries, read as `Patient` reads, within a wait
/// that ends at `until`. Once the answer is decoded, the check that nothing
/// follows it waits, within the same wait, for the service to close the
/// connection, as at b5804cd, so the service has let go of it when this
/// returns. If the wait runs out first, the decoded answer stands: a
/// service that has written its whole answer, such as its watchdog's
/// failure, but has not yet closed the connection has answered. Bytes that
/// follow the answer are still refused.
fn decoded(
    stream: &UnixStream,
    until: Option<Instant>,
    piece: Duration,
) -> Result<Response, serde_json::Error> {
    let until = std::cell::Cell::new(until);
    let mut answer = serde_json::Deserializer::from_reader(BufReader::new(Patient {
        stream,
        until: &until,
        piece,
    }));
    let response = Response::deserialize(&mut answer)?;
    match answer.end() {
        // The wait ran out with nothing more arrived.
        Err(error) if error.io_error_kind() == Some(io::ErrorKind::TimedOut) => Ok(response),
        ended => ended.map(|()| response),
    }
}

impl Patient<'_> {
    /// Read only what has arrived, keeping the reason we cannot wait when
    /// the socket would block.
    fn read_available(&self, buffer: &mut [u8], blocked: io::Error) -> io::Result<usize> {
        let mut stream = self.stream;
        stream.set_nonblocking(true)?;
        let read = stream.read(buffer);
        stream.set_nonblocking(false)?;
        match read {
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => Err(blocked),
            read => read,
        }
    }
}

impl Read for Patient<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        loop {
            let left = match self.until.get() {
                Some(until) => until.saturating_duration_since(Instant::now()),
                None => self.piece,
            };
            let mut stream = self.stream;
            if left.is_zero() {
                // The wait has run out, but what has already arrived, such
                // as a failure the service wrote while this process was not
                // running, is still read.
                return self.read_available(buffer, io::ErrorKind::TimedOut.into());
            }
            if let Err(error) = stream.set_read_timeout(Some(left.min(self.piece))) {
                // Once the peer closes, macOS rejects SO_RCVTIMEO with
                // EINVAL. The queued bytes and EOF are still readable.
                if cfg!(target_os = "macos") && error.kind() == io::ErrorKind::InvalidInput {
                    return self.read_available(buffer, error);
                }
                return Err(error);
            }
            match stream.read(buffer) {
                // A piece of the wait, or a signal: the whole wait decides.
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::WouldBlock
                            | io::ErrorKind::TimedOut
                            | io::ErrorKind::Interrupted
                    ) => {}
                read => return read,
            }
        }
    }
}

#[derive(Debug)]
pub(crate) enum Error {
    Analysis(AnalysisError),
    /// The failure that left no answer: a variable the service would refuse,
    /// found before starting one, or a transport failure.
    Unanswered(Failure),
}

impl From<Failure> for Error {
    fn from(failure: Failure) -> Self {
        Self::Unanswered(failure)
    }
}

#[derive(Serialize, Deserialize, PartialEq, Eq)]
struct Identity {
    config: PathBuf,
    build: String,
}

#[derive(Serialize, Deserialize)]
struct Request {
    identity: Identity,
    action: Action,
}

#[derive(Serialize, Deserialize)]
enum Action {
    Query(ProjectRequest),
    Status,
    Stop,
}

#[derive(Serialize, Deserialize)]
enum Response {
    Query(Result<ProjectResponse, AnalysisError>),
    Status(Running),
    /// The service exits; its process id.
    Stopped(u32),
    /// The service answered no request, and why.
    Refused(Refusal),
}

/// Why a service answered no request. A client and the service it reaches
/// are one build, so each reason keeps its own code across the socket.
#[derive(Serialize, Deserialize)]
enum Refusal {
    /// The request was incomplete, too large, or not a request.
    Unreadable(String),
    /// The request names another configuration or build.
    Identity,
    /// The query's time and memory watchdog could not run.
    Watchdog(String),
}

impl Refusal {
    fn failure(self) -> Failure {
        match self {
            Refusal::Unreadable(message) => Failure::new(Code::Protocol, message),
            Refusal::Identity => Failure::new(Code::Identity, "Project service identity mismatch"),
            // As a project loaded in this process reports it.
            Refusal::Watchdog(message) => Failure::new(Code::Watchdog, message),
        }
    }
}

/// What `--references-stop` did, which it prints as its verdict (design,
/// step 5, "Clean verdicts").
pub(crate) enum Stopped {
    /// No service was running for the configuration.
    Absent,
    /// The service with this process id stopped.
    Service(u32),
}

impl Stopped {
    /// The verdict: `stopped: pid N`, or `no service: CONFIG`.
    pub(crate) fn text(&self, config: &str) -> String {
        match self {
            Stopped::Absent => no_service(config),
            Stopped::Service(pid) => format!("stopped: pid {pid}"),
        }
    }
}

/// How status and stop say that no service runs for `config`, naming it as
/// the request spelled it.
fn no_service(config: &str) -> String {
    format!("no service: {config}")
}

/// What `--references-status` reports: administrative observation only.
/// Status neither loads a project, validates its freshness, nor extends
/// the service's idle time.
pub(crate) enum Status {
    /// No service is running for the configuration.
    Absent,
    Running(Running),
}

/// A running service as it reports itself.
#[derive(Serialize, Deserialize)]
pub(crate) struct Running {
    pub(crate) pid: u32,
    /// The number of snapshots it has published.
    pub(crate) generation: u64,
    /// Its build stamp, which is its client's: a service refuses a request
    /// of another build.
    pub(crate) build: String,
    /// The limits it read when it started, which its queries run under.
    pub(crate) limits: Limits,
    pub(crate) idle_secs: u64,
    /// Seconds until it exits unless a query arrives first.
    pub(crate) idle_remaining_secs: u64,
    /// When it started listening, in seconds since the Unix epoch.
    pub(crate) started_unix: i64,
}

/// The status document: `running`, `pid`, and `generation`, then what a
/// running service reports of itself, each `null` without one.
#[derive(Serialize)]
struct Document<'a> {
    running: bool,
    pid: Option<u32>,
    generation: u64,
    build: Option<&'a str>,
    limits: Option<Limits>,
    idle_secs: Option<u64>,
    idle_remaining_secs: Option<u64>,
    started_unix: Option<i64>,
}

impl Status {
    /// The status document.
    pub(crate) fn document(&self) -> impl Serialize + '_ {
        match self {
            Status::Absent => Document {
                running: false,
                pid: None,
                generation: 0,
                build: None,
                limits: None,
                idle_secs: None,
                idle_remaining_secs: None,
                started_unix: None,
            },
            Status::Running(running) => Document {
                running: true,
                pid: Some(running.pid),
                generation: running.generation,
                build: Some(&running.build),
                limits: Some(running.limits),
                idle_secs: Some(running.idle_secs),
                idle_remaining_secs: Some(running.idle_remaining_secs),
                started_unix: Some(running.started_unix),
            },
        }
    }

    /// Status as text: `no service: CONFIG`, or a running service's line
    /// and its limits, `limits: MEMORY MiB, TIMEOUT ms`.
    pub(crate) fn text(&self, config: &str) -> String {
        match self {
            Status::Absent => no_service(config),
            Status::Running(running) => format!(
                "running: {}\nlimits: {} MiB, {} ms",
                running.summary(),
                running.limits.max_memory_mb,
                running.limits.query_timeout_ms
            ),
        }
    }
}

impl Running {
    /// The service in one line: its pid, generation, build, idle timeout,
    /// and the idle time it has left, as status prints them.
    pub(crate) fn summary(&self) -> String {
        format!(
            "pid {}, generation {}, build {}, idle {}, {} remaining",
            self.pid,
            self.generation,
            self.build,
            seconds(self.idle_secs),
            seconds(self.idle_remaining_secs)
        )
    }
}

/// A number of seconds as hours, minutes, and seconds, each only when it is
/// not zero: `1h`, `7m12s`, and `0s` for none.
pub(crate) fn seconds(total: u64) -> String {
    if total == 0 {
        return "0s".into();
    }
    let mut text = String::new();
    for (unit, size) in [("h", 3600), ("m", 60), ("s", 1)] {
        let count = total / size % if size == 3600 { u64::MAX } else { 60 };
        if count > 0 {
            text.push_str(&format!("{count}{unit}"));
        }
    }
    text
}

/// `time` in seconds since the Unix epoch, negative before it.
pub(crate) fn unix_seconds(time: SystemTime) -> i64 {
    match time.duration_since(SystemTime::UNIX_EPOCH) {
        Ok(after) => after.as_secs() as i64,
        Err(before) => -(before.duration().as_secs() as i64),
    }
}

/// What a service that took its endpoint's lease starts with: the lease, how
/// to ask its release thread, its session, and its bound socket.
type Listening = (lease::Lease, Releaser, ProjectSession, UnixListener);

struct Endpoint {
    directory: PathBuf,
    socket: PathBuf,
    lock: PathBuf,
    /// Held by the one client that is starting a service for this endpoint,
    /// until that service listens or exits, so the startup diagnostic it reads
    /// is its own service's. Like `lock`, it is never removed.
    start_lock: PathBuf,
    /// The startup diagnostic: the code and message of a failure before a
    /// service bound its socket, published once by that service, since a
    /// client starts it with null standard streams, and read and removed by
    /// the client that started it. A client removes an earlier one before
    /// starting another.
    start_error: PathBuf,
    /// The one copy of a startup diagnostic being written, renamed to
    /// `start_error` once complete. Its writer creates it new and holds its
    /// lock until then, so a copy whose lock no process holds was abandoned
    /// by a writer that died, and is reclaimed.
    staged_start_error: PathBuf,
    identity: Identity,
    /// How long its client waits for it.
    wait: Wait,
    /// The rule that chose `directory`, whose remedy directory and lock
    /// failures name.
    rule: Rule,
}

impl Identity {
    /// The identity of the service for `config`: its absolute spelling,
    /// never resolved through links, and this build.
    fn of(config: &Path) -> Result<Self, Failure> {
        Ok(Self {
            config: std::path::absolute(config).map_err(|error| {
                Failure::new(
                    Code::Identity,
                    format!(
                        "Project service for {} cannot be named: its absolute path cannot be established: {error}",
                        config.display()
                    ),
                )
            })?,
            build: env!("TSPARSE_SERVICE_BUILD").into(),
        })
    }
}

/// The socket of the endpoint whose key is `key`, in `directory`.
fn socket_path(directory: &Path, key: &str) -> PathBuf {
    directory.join(format!("{key}.sock"))
}

/// The socket paths in a directory: their length, which every endpoint's
/// there shares, since every key has `KEY_DIGITS` digits, and the longest
/// path a socket address holds on this platform (`socket_path_limit`).
#[derive(Clone, Copy)]
struct SocketBudget {
    length: usize,
    limit: usize,
}

impl SocketBudget {
    fn of(directory: &Path) -> Self {
        Self {
            length: socket_path(directory, &"0".repeat(KEY_DIGITS))
                .as_os_str()
                .len(),
            limit: socket_path_limit(),
        }
    }

    /// Whether a socket address holds them. `socket_path_limit` is the
    /// longest path `SocketAddr::from_pathname`, which binding and
    /// connecting use, accepts; the only other path it refuses holds a NUL,
    /// which no runtime directory does, as each is an environment
    /// variable's value or a literal.
    fn fits(&self) -> bool {
        self.length <= self.limit
    }
}

impl Endpoint {
    fn new(config: &Path) -> Result<Self, Failure> {
        let identity = Identity::of(config)?;
        Ok(Self::named(identity, runtime::chosen()?))
    }

    #[cfg(test)]
    fn in_directory(config: &Path, directory: PathBuf) -> Result<Self, Failure> {
        Ok(Self::named(
            Identity::of(config)?,
            RuntimeDirectory {
                path: directory,
                rule: Rule::Variable,
            },
        ))
    }

    /// The endpoint of the service `identity` names, in `directory`: its
    /// files are named by a key hashed from the identity.
    fn named(identity: Identity, directory: RuntimeDirectory) -> Self {
        let RuntimeDirectory {
            path: directory,
            rule,
        } = directory;
        let mut hash = DefaultHasher::new();
        identity.build.hash(&mut hash);
        identity.config.hash(&mut hash);
        let key = format!("{:0KEY_DIGITS$x}", hash.finish());
        Self {
            socket: socket_path(&directory, &key),
            lock: directory.join(format!("{key}.lock")),
            start_lock: directory.join(format!("{key}.start.lock")),
            start_error: directory.join(format!("{key}.start-error")),
            staged_start_error: directory.join(format!("{key}.start-error.staged")),
            directory,
            identity,
            wait: Wait::SERVICE,
            rule,
        }
    }

    fn prepare(&self) -> Result<(), Failure> {
        match std::fs::DirBuilder::new()
            .mode(PRIVATE_DIRECTORY)
            .create(&self.directory)
        {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(uncreatable(&self.directory, &self.rule, error)),
        }
        let metadata = std::fs::symlink_metadata(&self.directory)
            .map_err(|error| uninspected(&self.directory, &self.rule, error))?;
        require_private(&self.directory, &metadata)
    }

    /// A connection to a running service, or `None` when none listens. A
    /// runtime directory that is `absent` holds no service.
    fn connect(&self) -> Result<Option<UnixStream>, Failure> {
        let metadata = match std::fs::symlink_metadata(&self.directory) {
            Ok(metadata) => metadata,
            Err(error) if absent(&error) => return Ok(None),
            Err(error) => return Err(uninspected(&self.directory, &self.rule, error)),
        };
        require_private(&self.directory, &metadata)?;
        match UnixStream::connect(&self.socket) {
            Ok(stream) => Ok(Some(stream)),
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused
                ) =>
            {
                Ok(None)
            }
            Err(error) => Err(self.socket_error(error)),
        }
    }

    /// A failure to bind or connect the socket, naming it. A socket address
    /// holds a path of about a hundred bytes, so a long runtime directory
    /// makes every request fail with `InvalidInput`, whose remedy is a
    /// shorter one.
    fn socket_error(&self, error: io::Error) -> Failure {
        let failure = Failure::new(
            Code::Socket,
            format!("Project service socket {}: {error}", self.socket.display()),
        );
        if error.kind() == io::ErrorKind::InvalidInput {
            failure.with_remedy(SHORTER_DIRECTORY)
        } else {
            failure
        }
    }

    /// A failure of an exchange over a connected socket: a wait that ran
    /// out, `waited`, or a connection that failed.
    fn connection_error(&self, error: io::Error, waited: &str) -> Failure {
        match error.kind() {
            io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut => {
                Failure::new(Code::Timeout, format!("Project service {waited}"))
            }
            _ => self.connection_failed(error),
        }
    }

    fn connection_failed(&self, error: io::Error) -> Failure {
        Failure::new(
            Code::Socket,
            format!(
                "Project service connection {}: {error}",
                self.socket.display()
            ),
        )
    }

    /// Why no answer could be read: the wait for it, `wait`, ran out, the
    /// connection failed or closed first, or what arrived is not an answer.
    fn unanswered(&self, error: serde_json::Error, wait: Duration) -> Failure {
        let waited = format!("did not answer within {} ms", wait.as_millis());
        match error.classify() {
            serde_json::error::Category::Io => self.connection_error(error.into(), &waited),
            serde_json::error::Category::Eof => Failure::new(
                Code::Socket,
                format!(
                    "Project service connection {} closed before an answer",
                    self.socket.display()
                ),
            ),
            serde_json::error::Category::Syntax | serde_json::error::Category::Data => {
                Failure::new(
                    Code::Protocol,
                    format!("Project service answer cannot be decoded: {error}"),
                )
            }
        }
    }

    /// Remove the staged diagnostic if its writer abandoned it, and say
    /// whether the staged path is free; a copy whose writer holds its lock is
    /// left to that writer.
    fn reclaim_staged_start_error(&self) -> io::Result<bool> {
        let Some(copy) = open_regular(&self.staged_start_error)? else {
            return Ok(true);
        };
        // Only the holder of a copy's lock removes or renames it, so a path
        // that still names the copy whose lock this process took keeps
        // naming it. Another name there is a later writer's copy.
        if !lease::try_lock(&copy)? || !names(&self.staged_start_error, &copy)? {
            return Ok(false);
        }
        std::fs::remove_file(&self.staged_start_error)?;
        Ok(true)
    }

    /// Remove the diagnostics an earlier start left, before this client
    /// starts a service whose diagnostic it will read: the published one and
    /// an abandoned partial copy. A staged copy's writer holds its lock while
    /// it writes, and also while it dies mid-write: a process killed by a
    /// signal that dumps core keeps its locks until the dump completes, about
    /// a second where a helper such as apport receives it. So a held copy is
    /// waited on, up to `STAGED_WRITER_WAIT`, until its writer publishes it,
    /// which is then removed too, removes it, or dies, and it is reclaimed; a
    /// copy still held then is left to its writer.
    fn discard_start_errors(&self) -> Result<(), Failure> {
        let cannot_remove = |path: &Path, error: io::Error| {
            Failure::new(
                Code::Startup,
                format!(
                    "Project service startup diagnostic {} cannot be removed: {error}",
                    path.display()
                ),
            )
        };
        let waiting = Instant::now();
        loop {
            // The staged copy first: once it is gone, a writer that had
            // created it has already published, and that is removed next.
            let free = self
                .reclaim_staged_start_error()
                .map_err(|error| cannot_remove(&self.staged_start_error, error))?;
            match std::fs::remove_file(&self.start_error) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(cannot_remove(&self.start_error, error)),
            }
            if free || waiting.elapsed() >= STAGED_WRITER_WAIT {
                return Ok(());
            }
            std::thread::sleep(POLL);
        }
    }

    /// A connection to the service, started when none is running. Every
    /// cause the client can see is reported before a service is started: a
    /// runtime directory it could not use, and a socket path the platform
    /// cannot hold; its caller has read the environment, which the service
    /// would refuse when invalid.
    fn start(&self) -> Result<UnixStream, Failure> {
        self.prepare()?;
        // Clients that find no service start one at a time; the others wait
        // for the start lock or for the service its holder started.
        let waiting = Instant::now();
        let _starting = loop {
            if let Some(stream) = self.connect()? {
                return Ok(stream);
            }
            if let Some(starting) = lease::Lease::acquire(&self.start_lock)
                .map_err(|error| self.lock_error(&self.start_lock, error))?
            {
                break starting;
            }
            if waiting.elapsed() >= STARTUP_WAIT {
                return Err(Failure::new(
                    Code::Timeout,
                    "Project service did not become ready within 10 seconds while another client was starting it",
                ));
            }
            std::thread::sleep(POLL);
        };
        // The lock's last holder may have started a service since.
        if let Some(stream) = self.connect()? {
            return Ok(stream);
        }
        // An earlier start's diagnostic must not be taken for this one's.
        self.discard_start_errors()?;
        let unstarted = |error: io::Error| {
            Failure::new(
                Code::Startup,
                format!("Project service cannot be started: {error}"),
            )
        };
        let mut command = Command::new(std::env::current_exe().map_err(unstarted)?);
        command
            .arg(FlagId::ReferencesServe.flag().name)
            .arg(FlagId::Project.flag().name)
            .arg(&self.identity.config);
        // On Linux with glibc the service's heap goes on huge pages from
        // its start, unless the caller set glibc's tunables or the
        // environment must pass unchanged (`allocator::service_tunables`).
        // Any variable set here makes `Command` rebuild the service's
        // environment from a map of names, so the directory is set only for
        // an endpoint made for another one: the service inherits this
        // environment and working directory and finds this directory
        // itself (`runtime::chosen`). A lookup that fails is that
        // failure, never a reason to set the variable.
        #[cfg(all(target_os = "linux", target_env = "gnu"))]
        {
            if runtime::chosen()?.path != self.directory {
                command.env(crate::process_limits::SERVICE_DIR, &self.directory);
            }
            if let typescript_parser::allocator::ServiceTunables::Add(tunables) =
                typescript_parser::allocator::service_tunables()
            {
                command.env("GLIBC_TUNABLES", tunables);
            }
        }
        #[cfg(not(all(target_os = "linux", target_env = "gnu")))]
        command.env(crate::process_limits::SERVICE_DIR, &self.directory);
        let mut child = command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()
            .map_err(unstarted)?;
        let started = Instant::now();
        loop {
            if let Some(stream) = self.connect()? {
                return Ok(stream);
            }
            let exited = child.try_wait().map_err(|error| {
                Failure::new(
                    Code::Startup,
                    format!("Project service process cannot be observed: {error}"),
                )
            })?;
            if let Some(status) = exited {
                if !status.success() {
                    return Err(self.start_failure());
                }
                // A foreground service may hold the lease before bind.
            }
            if started.elapsed() >= STARTUP_WAIT {
                return Err(Failure::new(
                    Code::Timeout,
                    "Project service did not become ready within 10 seconds",
                ));
            }
            std::thread::sleep(POLL);
        }
    }

    /// Why the service this client started exited unsuccessfully: the
    /// failure it published, with its own code, which is removed, or, when
    /// it published none, the instruction to run it in the foreground, where
    /// its standard error shows the cause. A diagnostic that exists but
    /// cannot be read or removed is reported as such, and so is a partial
    /// copy the service abandoned, for example when it was killed while
    /// writing it, that cannot be removed.
    fn start_failure(&self) -> Failure {
        let failure = self.published_failure();
        match self.reclaim_staged_start_error() {
            Ok(_) => failure,
            Err(error) => failure.reworded(|message| {
                format!(
                    "{message}; the startup diagnostic {} cannot be removed: {error}",
                    self.staged_start_error.display()
                )
            }),
        }
    }

    fn published_failure(&self) -> Failure {
        let read = open_regular(&self.start_error)
            .and_then(|published| published.map(io::read_to_string).transpose());
        let recorded = match read {
            Ok(Some(recorded)) => recorded,
            Ok(None) => return self.unrecorded(),
            Err(error) => return self.unreadable_start_error(error),
        };
        let failure = match recorded_failure(&recorded) {
            Ok(failure) if failure.code() == Code::Lock => failure.with_remedy(self.rule.remedy()),
            Ok(failure) => failure,
            Err(error) => self.unreadable_start_error(error),
        };
        match std::fs::remove_file(&self.start_error) {
            Ok(()) => failure,
            Err(error) => failure.reworded(|message| {
                format!(
                    "{message}; the startup diagnostic {} cannot be removed: {error}",
                    self.start_error.display()
                )
            }),
        }
    }

    /// A start whose service exited without recording why: the command
    /// that runs that service in the foreground, as this client started
    /// it, for the configuration's absolute spelling, where its standard
    /// error shows the cause. A path that is not Unicode is never rendered
    /// into a command, so the remedy is said instead.
    fn unrecorded(&self) -> Failure {
        let failure = Failure::new(
            Code::Startup,
            "Project service startup failed without recording why; in the foreground it prints the cause",
        );
        match self.identity.config.to_str() {
            Some(config) => failure.with_next(vec![
                "tsparse".into(),
                FlagId::ReferencesServe.to_string(),
                FlagId::Project.to_string(),
                config.into(),
            ]),
            None => failure.with_remedy(format!(
                "run {} with {} naming this configuration",
                FlagId::ReferencesServe,
                FlagId::Project
            )),
        }
    }

    fn unreadable_start_error(&self, error: io::Error) -> Failure {
        Failure::new(
            Code::Startup,
            format!(
                "Project service startup failed, and its diagnostic {} cannot be read: {error}",
                self.start_error.display()
            ),
        )
    }

    /// Record `failure`, a failure before this service bound its socket, for
    /// the client that started it, and return it. A diagnostic that cannot be
    /// written is added to the failure, which the foreground still prints;
    /// the client then reports the instruction to run in the foreground.
    fn record_start_error(&self, failure: Failure) -> Failure {
        match self.publish_start_error(&failure) {
            Ok(()) => failure,
            Err(error) => failure.reworded(|message| {
                format!(
                    "{message}; the startup diagnostic cannot be written to {}: {error}",
                    self.start_error.display()
                )
            }),
        }
    }

    /// Write `failure`'s code, a line break, and its message to a new
    /// owner-only staged copy, locked while it is written, and rename it into
    /// place, so a client reads a complete diagnostic or none. A copy that
    /// cannot be completed is removed; while another writer holds the staged
    /// copy, this one fails rather than wait. No failure before binding has a
    /// remedy the client could not give itself: the client finds a socket
    /// path that is too long before it starts a service, and restores a
    /// lock failure's runtime remedy from its own selection rule.
    fn publish_start_error(&self, failure: &Failure) -> io::Result<()> {
        let mut copy = self.stage_start_error()?;
        let text = format!("{}\n{}", failure.code().entry().name, failure.message());
        let published = copy
            .write_all(text.as_bytes())
            .and_then(|()| std::fs::rename(&self.staged_start_error, &self.start_error));
        let Err(error) = published else {
            return Ok(());
        };
        // This process holds the copy's lock, so the path still names it.
        match std::fs::remove_file(&self.staged_start_error) {
            Ok(()) => Err(error),
            Err(removal) => Err(io::Error::new(
                error.kind(),
                format!(
                    "{error}; its partial copy {} cannot be removed: {removal}",
                    self.staged_start_error.display()
                ),
            )),
        }
    }

    /// A new staged copy of the diagnostic, locked by this process, once an
    /// abandoned one is reclaimed. A reclaimer can take a new copy's lock in
    /// the moment before its creator does, and remove it; creating it once
    /// more is enough unless another process keeps doing so.
    fn stage_start_error(&self) -> io::Result<std::fs::File> {
        let staged = self.staged_start_error.display();
        for _ in 0..2 {
            let reclaimed = self
                .reclaim_staged_start_error()
                .map_err(|error| io::Error::new(error.kind(), format!("{staged}: {error}")))?;
            if !reclaimed {
                return Err(io::Error::new(
                    io::ErrorKind::WouldBlock,
                    format!("another service is writing {staged}"),
                ));
            }
            let copy = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&self.staged_start_error)?;
            if lease::try_lock(&copy)? && names(&self.staged_start_error, &copy)? {
                return Ok(copy);
            }
        }
        Err(io::Error::new(
            io::ErrorKind::WouldBlock,
            format!("{staged} was taken by another process each time it was created"),
        ))
    }

    /// Take the lease, then start the release thread with `releasing`, then
    /// create the session and bind the socket, or `None` when another
    /// process holds the lease, which starts nothing. The release thread
    /// starts before the socket is bound, so that its failure is recorded
    /// for the client that started this service.
    fn listen(
        &self,
        config: &Path,
        releasing: impl FnOnce() -> io::Result<Releaser>,
    ) -> Result<Option<Listening>, Failure> {
        let Some(lease) =
            lease::Lease::acquire(&self.lock).map_err(|e| self.lock_error(&self.lock, e))?
        else {
            return Ok(None);
        };
        let asked = releasing().map_err(|error| {
            Failure::new(
                Code::Startup,
                format!("Project service cannot start releasing memory: {error}"),
            )
        })?;
        let session = ProjectSession::new(config)
            .map_err(|error| Failure::new(Code::Startup, error.to_string()))?;
        remove_socket(&self.socket)?;
        let listener =
            UnixListener::bind(&self.socket).map_err(|error| self.socket_error(error))?;
        Ok(Some((lease, asked, session, listener)))
    }

    /// Send `action` and read the answer, waiting `wait` for it (`Wait`).
    fn exchange(
        &self,
        mut stream: UnixStream,
        action: Action,
        wait: Duration,
    ) -> Result<Response, Failure> {
        let unusable = |error| self.connection_failed(error);
        stream
            .set_write_timeout(Some(SOCKET_WAIT))
            .map_err(unusable)?;
        let request = Request {
            identity: Identity {
                config: self.identity.config.clone(),
                build: self.identity.build.clone(),
            },
            action,
        };
        let bytes = serde_json::to_vec(&request).map_err(|error| {
            Failure::new(
                Code::Protocol,
                format!("Project service request cannot be encoded: {error}"),
            )
        })?;
        if bytes.len() as u64 + 1 > REQUEST_LIMIT {
            return Err(Failure::new(
                Code::Protocol,
                "Project service request exceeds 1 MiB",
            ));
        }
        stream
            .write_all(&bytes)
            .and_then(|()| stream.write_all(b"\n"))
            .map_err(|error| {
                self.connection_error(
                    error,
                    &format!(
                        "did not take the request within {} seconds",
                        SOCKET_WAIT.as_secs()
                    ),
                )
            })?;
        // The wait for the whole answer starts once the request is sent.
        decoded(&stream, Instant::now().checked_add(wait), self.wait.piece)
            .map_err(|error| self.unanswered(error, wait))
    }

    fn wait_stopped(&self) -> Result<(), Failure> {
        let started = Instant::now();
        loop {
            if lease::Lease::acquire(&self.lock)
                .map_err(|error| self.lock_error(&self.lock, error))?
                .is_some()
            {
                return Ok(());
            }
            if started.elapsed() >= SOCKET_WAIT {
                return Err(Failure::new(
                    Code::Timeout,
                    "Project service did not release process ownership",
                ));
            }
            std::thread::sleep(POLL);
        }
    }

    /// A lock failure keeps its path and I/O cause, with the selected
    /// runtime directory's remedy. Directory metadata alone cannot prove
    /// that sandbox policy permits creating or opening its locks.
    fn lock_error(&self, path: &Path, error: io::Error) -> Failure {
        Failure::new(
            Code::Lock,
            format!("Project service lock {}: {error}", path.display()),
        )
        .with_remedy(self.rule.remedy())
    }
}

/// A runtime `directory` that cannot be created, with the cause, and
/// another directory, by the variables that choose one, as the remedy.
fn uncreatable(directory: &Path, rule: &Rule, error: io::Error) -> Failure {
    Failure::new(
        Code::Directory,
        format!(
            "Project service directory {} cannot be created: {error}",
            directory.display()
        ),
    )
    .with_remedy(rule.remedy())
}

/// Whether `Endpoint::prepare` could create `directory`, asked without
/// creating it: it creates only the directory itself, so its parent must be
/// a directory this user can write and search (`writable`).
fn creatable(directory: &Path) -> io::Result<()> {
    let Some(parent) = directory.parent() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "it has no parent directory",
        ));
    };
    writable(parent)
}

/// Whether this user could create a file in `directory`, asked without
/// creating one. The system answers with `access(2)` on its `.`, which fails
/// as creating would: on a missing directory, one that is no directory, one
/// this user cannot write or search, or a read-only file system.
fn writable(directory: &Path) -> io::Result<()> {
    use std::os::unix::ffi::OsStrExt;
    /// `W_OK | X_OK`, the same on Linux, macOS, and the BSDs.
    const WRITE_AND_SEARCH: std::ffi::c_int = 2 | 1;
    unsafe extern "C" {
        fn access(path: *const std::ffi::c_char, mode: std::ffi::c_int) -> std::ffi::c_int;
    }
    let path = std::ffi::CString::new(directory.join(".").as_os_str().as_bytes())
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
    // SAFETY: a NUL-terminated path that lives across the call.
    if unsafe { access(path.as_ptr(), WRITE_AND_SEARCH) } == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

/// A runtime `directory` that cannot be inspected, with the cause, and
/// the remedy of one that cannot be created.
fn uninspected(directory: &Path, rule: &Rule, error: io::Error) -> Failure {
    Failure::new(
        Code::Directory,
        format!(
            "Project service directory {} cannot be inspected: {error}",
            directory.display()
        ),
    )
    .with_remedy(rule.remedy())
}

/// The runtime `directory` must be a directory owned by this user that
/// only its owner can use, and the owner must be able to list it, create
/// files in it, and open them: a service could not record why it failed
/// in a directory it cannot write, so the client must find that first.
/// The failure gives the remedy: `chmod 700` for this user's directory,
/// and for anything else another directory.
fn require_private(directory: &Path, metadata: &std::fs::Metadata) -> Result<(), Failure> {
    let mode = metadata.mode() & 0o777;
    let owned = metadata.is_dir() && metadata.uid() == lease::user_id();
    if owned && mode == PRIVATE_DIRECTORY {
        return Ok(());
    }
    let failure = Failure::new(
        Code::Directory,
        format!(
            "Project service directory must be a private directory owned by this user with mode 0700: {}",
            directory.display()
        ),
    );
    if !owned {
        return Err(failure.with_remedy(
            "set TSPARSE_SERVICE_DIR to a new path or to a private directory this user owns",
        ));
    }
    let failure = failure.with_why(if mode & 0o077 != 0 {
        "any process that can open the socket can run queries as you"
    } else {
        "a service could not create its socket or record why it failed"
    });
    // A path that is not Unicode is never rendered into a command, so
    // the remedy is said instead.
    Err(match directory.to_str() {
        Some(directory) => failure.with_next(vec![
            "chmod".into(),
            format!("{PRIVATE_DIRECTORY:o}"),
            directory.into(),
        ]),
        None => failure.with_remedy("give the runtime directory mode 0700"),
    })
}

/// Whether `error`, from inspecting or opening a path, says nothing is
/// there: the path is missing, or runs through a file. Only these are
/// absence; every other error is the failure it reports (AGENTS.md,
/// "Failures stay failures").
fn absent(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
    )
}

/// `path` opened for reading when it names a regular file, or `None` when
/// nothing is there (`absent`). Another kind of file, such as a pipe an open
/// would wait on, is refused before it is opened (ENVELOPE.md, "Accepted
/// inputs"). A path replaced by a pipe between the check and the open can
/// block the open; ENVELOPE.md accepts this, since a hostile filesystem
/// layout is outside the envelope.
fn open_regular(path: &Path) -> io::Result<Option<std::fs::File>> {
    match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() => {}
        // Refused whatever it names, so a link to a regular file says why.
        Ok(metadata) if metadata.is_symlink() => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "a symbolic link, not a regular file",
            ));
        }
        Ok(_) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "not a regular file",
            ));
        }
        Err(error) if absent(&error) => return Ok(None),
        Err(error) => return Err(error),
    }
    match std::fs::File::open(path) {
        Ok(file) => Ok(Some(file)),
        Err(error) if absent(&error) => Ok(None),
        Err(error) => Err(error),
    }
}

/// The failure a complete startup diagnostic records: its code, a line
/// break, and its message (`Endpoint::publish_start_error`).
fn recorded_failure(recorded: &str) -> io::Result<Failure> {
    recorded
        .split_once('\n')
        .and_then(|(name, message)| Some(Failure::new(Code::named(name)?, message)))
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "it does not begin with a failure code",
            )
        })
}

/// Whether `path` names the file `copy` is open on.
fn names(path: &Path, copy: &std::fs::File) -> io::Result<bool> {
    let open = copy.metadata()?;
    match std::fs::symlink_metadata(path) {
        Ok(named) => Ok(named.dev() == open.dev() && named.ino() == open.ino()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

/// The failure an answer of another kind than the request expects
/// reports: the service's refusal, or a protocol failure.
fn unexpected(response: Response) -> Failure {
    match response {
        Response::Refused(refusal) => refusal.failure(),
        Response::Query(_) | Response::Status(_) | Response::Stopped(_) => {
            Failure::new(Code::Protocol, "Unexpected project service response")
        }
    }
}

/// `failure` as it leaves this module for a request about `config`: a
/// transport failure ends with the command that diagnoses it,
/// `run: tsparse --doctor --project CONFIG` (design, step 3). It is added
/// only here, where a failure leaves for its caller, so a startup
/// diagnostic a service records never carries it, and the doctor, which
/// reports these failures, observes them without it.
fn diagnosed(config: &str, failure: Failure) -> Failure {
    let doctor = [
        "tsparse",
        FlagId::Doctor.flag().name,
        FlagId::Project.flag().name,
        config,
    ];
    match failure.category() {
        Category::Transport => {
            failure.reworded(|message| format!("{message}; run: {}", command_line::render(&doctor)))
        }
        Category::Usage | Category::Input | Category::Write | Category::Internal => failure,
    }
}

/// Answer `request` from the service of the project `config` selects,
/// starting it when none is running. The service's working directory is
/// not the caller's, so a request's file operand must already be absolute
/// (`ProjectRequest::make_absolute`).
pub(crate) fn execute(config: &str, request: ProjectRequest) -> Result<ProjectResponse, Error> {
    let answer = || {
        let endpoint = Endpoint::new(Path::new(config))?;
        // Before starting a service, which would refuse an invalid value.
        let environment = Environment::read()?;
        query(&endpoint, &environment, request)
    };
    answer().map_err(|error| match error {
        Error::Analysis(error) => Error::Analysis(error),
        Error::Unanswered(failure) => Error::Unanswered(diagnosed(config, failure)),
    })
}

/// Answer `request` from `endpoint`'s service, started when none runs,
/// waiting as long as `environment`'s deadline asks (`Wait`).
fn query(
    endpoint: &Endpoint,
    environment: &Environment,
    request: ProjectRequest,
) -> Result<ProjectResponse, Error> {
    let wait = endpoint.wait.answer(environment.limits().deadline());
    match endpoint.exchange(endpoint.start()?, Action::Query(request), wait)? {
        Response::Query(Ok(response)) => Ok(response),
        Response::Query(Err(error)) => Err(Error::Analysis(error)),
        other => Err(unexpected(other).into()),
    }
}

/// The status of the project's service, which starts nothing.
pub(crate) fn status(config: &str) -> Result<Status, Failure> {
    observe(config).map_err(|failure| diagnosed(config, failure))
}

/// `status` as the doctor observes it, whose transport failures it reports
/// itself.
pub(crate) fn observe(config: &str) -> Result<Status, Failure> {
    let endpoint = Endpoint::new(Path::new(config))?;
    let Some(stream) = endpoint.connect()? else {
        return Ok(Status::Absent);
    };
    match endpoint.exchange(stream, Action::Status, endpoint.wait.answer(Duration::ZERO))? {
        Response::Status(running) => Ok(Status::Running(running)),
        other => Err(unexpected(other)),
    }
}

/// Stop the project's service, once it has released process ownership,
/// and say which one stopped, or that none was running.
pub(crate) fn stop(config: &str) -> Result<Stopped, Failure> {
    let stop = || {
        let endpoint = Endpoint::new(Path::new(config))?;
        let Some(stream) = endpoint.connect()? else {
            return Ok(Stopped::Absent);
        };
        match endpoint.exchange(stream, Action::Stop, endpoint.wait.answer(Duration::ZERO))? {
            Response::Stopped(pid) => endpoint.wait_stopped().map(|()| Stopped::Service(pid)),
            other => Err(unexpected(other)),
        }
    };
    stop().map_err(|failure| diagnosed(config, failure))
}

/// The configuration's absolute spelling, by which its service is keyed:
/// another spelling of the same file names another service.
pub(crate) fn absolute(config: &str) -> Result<PathBuf, Failure> {
    Ok(Identity::of(Path::new(config))?.config)
}

/// The runtime directory a project query would use, for the doctor: the
/// directory and the rule that chose it, and what observing it without
/// creating it found.
pub(crate) struct DirectoryInspection {
    /// The directory and the rule that chose it (`runtime::choose`), as
    /// `PATH (RULE)`.
    pub(crate) chosen: String,
    /// What `examine` found, or the failure a query would report there.
    pub(crate) found: Result<String, Failure>,
}

/// The runtime directory a project query would use, observed without
/// creating it, for the doctor (`DirectoryInspection`). A configuration
/// whose service cannot be named, or a directory that cannot be made
/// absolute, is the failure, as no directory is chosen. A query writes there
/// only to start a service, which it does not when one is `running`.
pub(crate) fn inspect_directory(
    config: Option<&str>,
    running: bool,
) -> Result<DirectoryInspection, Failure> {
    let (directory, rule) = match config {
        Some(config) => {
            let endpoint = Endpoint::new(Path::new(config))?;
            (endpoint.directory, endpoint.rule)
        }
        None => {
            let RuntimeDirectory { path, rule } = runtime::chosen()?;
            (path, rule)
        }
    };
    Ok(DirectoryInspection {
        chosen: format!("{} ({rule})", directory.display()),
        found: examine(&directory, &rule, running),
    })
}

/// Whether `directory`, which `rule` chose, exists as a private directory of
/// this user's (`require_private`) or could be created (`creatable`), and the
/// length of its socket paths beside the longest a socket address holds
/// (`SocketBudget`). A directory that does not exist passes when the first
/// query could create it; one that it could not, one that fails the check,
/// one that cannot be written although a service has to be started, and
/// socket paths that are too long are the failures a query would report, each
/// with its remedy.
fn examine(directory: &Path, rule: &Rule, running: bool) -> Result<String, Failure> {
    let state = match std::fs::symlink_metadata(directory) {
        Ok(metadata) => {
            require_private(directory, &metadata)?;
            // The mode is right then, and says nothing of a read-only mount.
            if !running {
                writable(directory).map_err(|error| {
                    Failure::new(
                        Code::Directory,
                        format!(
                            "Project service directory {} cannot be written: {error}",
                            directory.display()
                        ),
                    )
                    .with_remedy(rule.remedy())
                })?;
            }
            "is a private directory owned by this user with mode 0700"
        }
        Err(error) if absent(&error) => {
            creatable(directory).map_err(|error| uncreatable(directory, rule, error))?;
            "does not exist yet; a project query creates it with mode 0700"
        }
        Err(error) => return Err(uninspected(directory, rule, error)),
    };
    let budget = SocketBudget::of(directory);
    let SocketBudget { length, limit } = budget;
    if !budget.fits() {
        return Err(Failure::new(
            Code::Socket,
            format!(
                "socket paths in {} take {length} bytes, more than the {limit} a socket address holds",
                directory.display()
            ),
        )
        .with_remedy(SHORTER_DIRECTORY));
    }
    Ok(format!(
        "{state}; its socket paths take {length} of at most {limit} bytes"
    ))
}

/// What an earlier start left in the runtime directory for `config`'s
/// service, which the next start removes, for the doctor: the failure a
/// service recorded that no client read, such as a foreground service's,
/// and a partial copy of a diagnostic, whose writer may still hold it.
/// Neither is removed, and the copy is not read; a diagnostic that cannot
/// be read is the failure.
pub(crate) fn leftovers(config: &str) -> Result<Vec<String>, Failure> {
    let endpoint = Endpoint::new(Path::new(config))?;
    let unreadable = |path: &Path, error: io::Error| {
        Failure::new(
            Code::Startup,
            format!(
                "the startup diagnostic {} cannot be read: {error}",
                path.display()
            ),
        )
    };
    let mut left = Vec::new();
    let recorded = open_regular(&endpoint.start_error)
        .and_then(|published| published.map(io::read_to_string).transpose())
        .map_err(|error| unreadable(&endpoint.start_error, error))?;
    if let Some(recorded) = recorded {
        let failure = recorded_failure(&recorded)
            .map_err(|error| unreadable(&endpoint.start_error, error))?;
        left.push(format!(
            "the last start that failed recorded {}",
            failure.text()
        ));
    }
    match std::fs::symlink_metadata(&endpoint.staged_start_error) {
        Ok(_) => left.push(format!(
            "a partial startup diagnostic remains at {}, which the next start removes",
            endpoint.staged_start_error.display()
        )),
        Err(error) if absent(&error) => {}
        Err(error) => return Err(unreadable(&endpoint.staged_start_error, error)),
    }
    Ok(left)
}

/// The remedy for a runtime directory whose socket paths are too long.
const SHORTER_DIRECTORY: &str = "set a shorter TSPARSE_SERVICE_DIR";

/// The longest path a socket address holds on this platform, as
/// `SocketAddr::from_pathname`, which binding and connecting use, decides
/// it: one byte less than the address's path field, which ends with a NUL.
fn socket_path_limit() -> usize {
    let fits =
        |length: usize| SocketAddr::from_pathname(format!("/{}", "x".repeat(length - 1))).is_ok();
    // `/` fits every address; no platform's address holds a page.
    let (mut fitting, mut over) = (1, 4096);
    while over - fitting > 1 {
        let middle = (fitting + over) / 2;
        if fits(middle) {
            fitting = middle;
        } else {
            over = middle;
        }
    }
    fitting
}

fn remove_socket(path: &Path) -> Result<(), Failure> {
    let failure = |reason: String| {
        Failure::new(
            Code::Socket,
            format!("Project service socket {}{reason}", path.display()),
        )
    };
    match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_socket() => std::fs::remove_file(path)
            .map_err(|error| failure(format!(" cannot be removed: {error}"))),
        Ok(_) => Err(Failure::new(
            Code::Socket,
            format!(
                "Service socket path names another kind of file: {}",
                path.display()
            ),
        )),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(failure(format!(" cannot be inspected: {error}"))),
    }
}

/// Serve the project `config` selects until it is idle for `environment`'s
/// idle time, answering queries under its limits. A failure before the
/// socket is bound is also recorded in the runtime directory, for a client
/// that started this service with null standard streams.
pub(crate) fn serve(config: &str, environment: &Environment) -> Result<(), Failure> {
    serve_until_idle(Path::new(config), environment).map_err(|failure| diagnosed(config, failure))
}

fn serve_until_idle(config: &Path, environment: &Environment) -> Result<(), Failure> {
    close_inherited_descriptors().map_err(|error| {
        Failure::new(
            Code::Startup,
            format!("Project service cannot close the descriptors it inherited: {error}"),
        )
    })?;
    let endpoint = Endpoint::new(config)?;
    // A directory that fails the check is not trusted with a diagnostic.
    endpoint.prepare()?;
    let (_lease, releaser, mut session, listener) = match endpoint.listen(config, Releaser::start) {
        Ok(Some(listening)) => listening,
        Ok(None) => return Ok(()),
        Err(failure) => return Err(endpoint.record_start_error(failure)),
    };
    let release = |after| settle_reporting(&releaser, after);
    let idle = environment.idle();
    // A connection is handled as soon as it arrives, and the idle limit
    // passes without polling: one thread blocks in `accept` and hands each
    // connection over a rendezvous channel. While a request is handled it
    // holds at most one more accepted connection; other clients wait in the
    // listen backlog. It stays blocked until the process, which `serve`
    // ends, exits.
    let (connections, accepted) = std::sync::mpsc::sync_channel(0);
    std::thread::Builder::new()
        .name("tsparse-accept".into())
        .spawn(move || {
            for connection in listener.incoming() {
                if connections.send(connection).is_err() {
                    return;
                }
            }
        })
        .map_err(|error| {
            Failure::new(
                Code::Startup,
                format!("Project service cannot start accepting connections: {error}"),
            )
        })?;
    let started = unix_seconds(SystemTime::now());
    let mut last_request = Instant::now();
    let result = loop {
        match accepted.recv_timeout(idle.saturating_sub(last_request.elapsed())) {
            Ok(Ok(stream)) => {
                let service = Serving {
                    identity: &endpoint.identity,
                    environment,
                    started,
                    last_request,
                };
                // A malformed, stalled, or disconnected client must not kill the
                // project's service. The client receives the transport failure.
                // Status is administrative, so it leaves the idle time running.
                match serve_connection(stream, &service, &mut session, &release) {
                    Ok(Handled::Stop) => break Ok(()),
                    Ok(Handled::Observed) => {}
                    Ok(Handled::Served) | Err(_) => last_request = Instant::now(),
                }
            }
            Ok(Err(error)) if error.kind() == io::ErrorKind::Interrupted => {}
            Ok(Err(error)) => {
                break Err(Failure::new(
                    Code::Socket,
                    format!(
                        "Project service socket {} cannot accept connections: {error}",
                        endpoint.socket.display()
                    ),
                ));
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                if last_request.elapsed() >= idle {
                    break Ok(());
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                unreachable!("the accept thread only ends when the service stops receiving")
            }
        }
    };
    let cleanup = remove_socket(&endpoint.socket);
    result.and(cleanup)
}

/// Close every descriptor this process inherited beyond the standard
/// streams, before the service opens its own. A service outlives the client
/// that started it, and a descriptor that client inherited by accident, such
/// as a pipe its parent was still marking close-on-exec when another thread
/// spawned it (std on macOS creates a pipe and marks it in two steps), would
/// keep that pipe, and whoever waits for its end of file, open until the
/// service exits.
fn close_inherited_descriptors() -> io::Result<()> {
    /// `EBADF`, the same on Linux, macOS, and the BSDs.
    const NOT_OPEN: i32 = 9;
    unsafe extern "C" {
        fn close(descriptor: std::ffi::c_int) -> std::ffi::c_int;
    }
    let mut inherited = Vec::new();
    for entry in std::fs::read_dir("/dev/fd")? {
        let name = entry?.file_name();
        if let Some(descriptor) = name.to_str().and_then(|name| name.parse::<i32>().ok()) {
            if descriptor > 2 {
                inherited.push(descriptor);
            }
        }
    }
    // The listing's own descriptor is among them, closed with the listing.
    for descriptor in inherited {
        // SAFETY: nothing in this process owns a descriptor above the
        // standard streams yet; `serve` runs before the service opens any.
        if unsafe { close(descriptor) } != 0 {
            let error = io::Error::last_os_error();
            if error.raw_os_error() != Some(NOT_OPEN) {
                return Err(error);
            }
        }
    }
    Ok(())
}

/// What a service does after a query: give the C allocator's free memory
/// back (`allocator::release_free_memory`) after a request that freed much
/// of it. That is a value-flow answer, a construction search, a reference
/// search, and any request that loaded a new project generation, the first
/// or a refresh, once the state only loading used has been freed
/// (`Releaser`). On the corpus a construction search leaves 1.5 to 2.1 GB
/// free, a member search 0.4 to 0.6 GB and a load about 0.3 GB; a search
/// by name leaves little, and its release takes as little. `--type` and
/// outline requests left about 100 MB at most, which the next request
/// reuses; show and edit requests were not measured and do not release
/// (design, "Memory after a served request"). It asks the release thread at
/// once after delivery and the request's own cleanup. The client sees
/// EOF before that cleanup. The next query starts only after it. A request that runs during
/// the release, about 0.1 s after value flow, a member search or a
/// construction search on the corpus, can wait for an arena lock the
/// release holds (owner ruling `01735c32`). A query whose answer could not
/// be delivered still asks for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answered {
    /// Nothing.
    Rest,
    /// Give free memory back.
    Release,
}

impl Answered {
    /// What to do after answering `request`, given whether its answer
    /// loaded a new generation of the project.
    fn after(request: &ProjectRequest) -> impl FnOnce(bool) -> Self + use<> {
        let freed_much = matches!(
            request,
            ProjectRequest::CallPaths(_)
                | ProjectRequest::ValueFlow(_)
                | ProjectRequest::Constructs(_)
                | ProjectRequest::References(_)
                | ProjectRequest::ReferenceSearch(_)
                | ProjectRequest::Selections(SelectionsRequest {
                    question: Question::References(_) | Question::Uses(_),
                    ..
                })
                | ProjectRequest::Uses(_)
        );
        move |loaded| {
            if freed_much || loaded {
                Answered::Release
            } else {
                Answered::Rest
            }
        }
    }
}

/// The release thread (`tsparse-trim`), which gives free memory back each
/// time it is asked (`Answered`), and never on the thread that asks: one
/// that has ended is started again when next asked. Each ask carries the
/// background frees of load-only state that had begun when it was made
/// (`project::LoadsFreeing`), taken on the serving thread without waiting;
/// the release thread waits for those frees, and no later one, before it
/// releases, so a load's release gives back what the load freed and a
/// later refresh cannot put it off.
struct Releaser {
    asked: std::sync::Mutex<std::sync::mpsc::Sender<LoadsFreeing>>,
    release: fn(),
    /// How a release thread starts (`Releaser::thread`).
    start: fn(fn()) -> io::Result<std::sync::mpsc::Sender<LoadsFreeing>>,
    /// The asks no release thread could take, each with the mark it was
    /// made with, in order, which the next served connection delivers
    /// (`settle`).
    pending: std::sync::Mutex<Vec<LoadsFreeing>>,
}

impl Releaser {
    /// The service's: it gives memory back through the allocator owner.
    fn start() -> io::Result<Self> {
        Self::with(typescript_parser::allocator::release_free_memory)
    }

    /// A release thread that calls `release`.
    fn with(release: fn()) -> io::Result<Self> {
        Ok(Self {
            asked: std::sync::Mutex::new(Self::thread(release)?),
            release,
            start: Self::thread,
            pending: std::sync::Mutex::new(Vec::new()),
        })
    }

    /// Start a release thread. It answers the asks it holds in the order
    /// of their marks, one release for each distinct mark: it waits for
    /// that mark's frees, then releases, and so answers every ask whose
    /// mark the wait covered. An ask whose mark is later waits for its own
    /// release, so a release never waits for a free that began after it
    /// was asked for, and every load's free is given back once it ends.
    fn thread(release: fn()) -> io::Result<std::sync::mpsc::Sender<LoadsFreeing>> {
        let (asked, asks) = std::sync::mpsc::channel::<LoadsFreeing>();
        std::thread::Builder::new()
            .name("tsparse-trim".into())
            .spawn(move || {
                let mut held = std::collections::BTreeSet::new();
                while let Ok(freeing) = asks.recv() {
                    held.insert(freeing);
                    while let Some(&first) = held.first() {
                        first.wait();
                        // Asks that arrived meanwhile wait their turn; those
                        // this wait covers are answered by this release.
                        while let Ok(freeing) = asks.try_recv() {
                            held.insert(freeing);
                        }
                        held.retain(|freeing| *freeing > first);
                        release();
                    }
                }
            })?;
        Ok(asked)
    }

    /// Ask for a release now (`settle`), as a test does.
    #[cfg(test)]
    fn ask(&self) -> io::Result<()> {
        self.settle(Answered::Release)
    }

    /// After a served connection: ask for the release `after` calls for,
    /// marked with the loads' frees begun so far (`LoadsFreeing`), and
    /// deliver any asks still pending from earlier connections with their
    /// own marks. A thread that has ended is started again; the serving
    /// thread never makes the release itself. If no thread can start, or
    /// the one started ends before it has taken every ask, every ask stays
    /// pending, and that failure is returned.
    fn settle(&self, after: Answered) -> io::Result<()> {
        let mut pending = self
            .pending
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if after == Answered::Release {
            let freeing = LoadsFreeing::now();
            if pending.last() != Some(&freeing) {
                pending.push(freeing);
            }
        }
        if pending.is_empty() {
            return Ok(());
        }
        let mut asked = self
            .asked
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if pending.iter().any(|&freeing| asked.send(freeing).is_err()) {
            *asked = (self.start)(self.release)?;
            // An ask the ended thread took is asked again.
            if pending.iter().any(|&freeing| asked.send(freeing).is_err()) {
                return Err(io::Error::new(
                    io::ErrorKind::BrokenPipe,
                    "the release thread ended as it started",
                ));
            }
        }
        pending.clear();
        Ok(())
    }
}

/// After a served connection, settle what its query asks for, or a pending
/// release (`Releaser::settle`). A release thread that cannot start is
/// reported on standard error, where `serve` delivers the service's own
/// failures (`main.rs`, `delivery::fail(Route::TEXT, ..)`), and retried
/// after the next request.
fn settle_reporting(releaser: &Releaser, after: Answered) {
    if let Err(error) = releaser.settle(after) {
        let _reported = delivery::fail(
            delivery::Route::TEXT,
            Failure::new(
                Code::Startup,
                format!(
                    "Project service cannot start releasing memory: {error}; it retries after the next request"
                ),
            ),
        );
    }
}

/// Answer one connection (`handle`), which closes it, then call `release`
/// with what its query asks for (`Answered`), which hands any release to
/// the release thread: the caller already has its whole answer.
fn serve_connection(
    stream: UnixStream,
    service: &Serving,
    session: &mut ProjectSession,
    release: &dyn Fn(Answered),
) -> io::Result<Handled> {
    let mut after = Answered::Rest;
    let handled = handle(stream, service, session, &mut after);
    release(after);
    handled
}

/// What a service answers a connection with besides its session.
struct Serving<'a> {
    identity: &'a Identity,
    environment: &'a Environment,
    /// When it started listening, in seconds since the Unix epoch.
    started: i64,
    /// When it last answered a request other than status.
    last_request: Instant,
}

/// What a service does after answering a connection.
enum Handled {
    /// It answered a request, which restarts its idle time.
    Served,
    /// It reported its status, which leaves its idle time running.
    Observed,
    /// It exits.
    Stop,
}

/// Answer one connection and close it. A query that ran sets `after` to
/// what its kind, and whether it loaded a new generation, ask for
/// (`Answered`), whether or not its answer could be delivered.
fn handle(
    mut stream: UnixStream,
    service: &Serving,
    session: &mut ProjectSession,
    after: &mut Answered,
) -> io::Result<Handled> {
    let Serving {
        identity,
        environment,
        ..
    } = *service;
    // On BSD/macOS accepted sockets can inherit the listener's O_NONBLOCK.
    // A client may connect before writing; that gap is not a broken request.
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(SOCKET_WAIT))?;
    stream.set_write_timeout(Some(SOCKET_WAIT))?;
    let mut line = Vec::new();
    BufReader::new((&mut stream).take(REQUEST_LIMIT)).read_until(b'\n', &mut line)?;
    let request = if line.last() != Some(&b'\n') {
        Err("Incomplete or oversized project service request".to_owned())
    } else {
        serde_json::from_slice::<Request>(&line).map_err(|e| e.to_string())
    };
    let (response, handled) = match request {
        Err(message) => (
            Response::Refused(Refusal::Unreadable(message)),
            Handled::Served,
        ),
        Ok(request) if request.identity != *identity => {
            (Response::Refused(Refusal::Identity), Handled::Served)
        }
        Ok(Request { action, .. }) => match action {
            Action::Query(request) => {
                let answered = Answered::after(&request);
                let progress = Progress::default();
                let generation = session.generation();
                let result = crate::process_limits::run(
                    environment,
                    |failure| {
                        // The query thread has not begun response delivery. A
                        // limit response is the process's final socket write.
                        let mut writer = BufWriter::new(&stream);
                        let error = failure.into_error(&environment.limits(), Context::Service);
                        // The process exits as the query it answers does.
                        let code = delivery::failure_code(&error);
                        // A list keeps what it has answered.
                        let response = Response::Query(match progress.stopped(&error) {
                            Some(answers) => Ok(ProjectResponse::Selections(answers)),
                            None => Err(error),
                        });
                        if serde_json::to_writer(&mut writer, &response).is_ok() {
                            let _ = writer.flush();
                        }
                        code.into()
                    },
                    |finish| {
                        // End the response (including EOF) while execute_then
                        // still holds this attempt's storage. The serving
                        // loop cannot run the next watchdog until it returns.
                        let mut sent = None;
                        let cleanup =
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                session.execute_with(request, &progress, |answer| {
                                    sent = Some(finish().map(|()| {
                                        let result =
                                            write_response(&stream, Response::Query(answer));
                                        let end = stream.shutdown(std::net::Shutdown::Write);
                                        result.and(end)
                                    }));
                                });
                            }));
                        if let Err(panic) = cleanup {
                            if sent.is_none() {
                                std::panic::resume_unwind(panic);
                            }
                            let _reported = delivery::fail(
                                delivery::Route::TEXT,
                                Failure::new(
                                    Code::Startup,
                                    "Project service panicked freeing request state",
                                ),
                            );
                        }
                        sent.expect("execute_then delivers once")
                    },
                );
                match result {
                    Ok(written) => {
                        *after = answered(session.generation() != generation);
                        return written.map(|()| Handled::Served);
                    }
                    // Preserve a watchdog that could not run instead of
                    // closing the socket with no response. Such a process is
                    // disposable.
                    Err(error) => (
                        Response::Refused(Refusal::Watchdog(error.to_string())),
                        Handled::Stop,
                    ),
                }
            }
            Action::Status => {
                let idle = environment.idle();
                (
                    Response::Status(Running {
                        pid: std::process::id(),
                        generation: session.generation(),
                        build: identity.build.clone(),
                        limits: environment.limits(),
                        idle_secs: idle.as_secs(),
                        idle_remaining_secs: idle
                            .saturating_sub(service.last_request.elapsed())
                            .as_secs(),
                        started_unix: service.started,
                    }),
                    Handled::Observed,
                )
            }
            Action::Stop => (Response::Stopped(std::process::id()), Handled::Stop),
        },
    };
    write_response(&stream, response)?;
    Ok(handled)
}

fn write_response(stream: &UnixStream, response: Response) -> io::Result<()> {
    let mut writer = BufWriter::new(stream);
    serde_json::to_writer(&mut writer, &response)?;
    writer.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    /// An endpoint in a new private directory named for `test`, and the
    /// directory, for the diagnostic files' states the real binary reaches
    /// only by chance; tests/service_startup.rs follows the rest through it.
    fn endpoint(test: &str) -> (Endpoint, PathBuf) {
        let directory =
            std::env::temp_dir().join(format!("tsparse-service-{}-{test}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir(&directory).unwrap();
        let endpoint =
            Endpoint::in_directory(Path::new("/project/tsconfig.json"), directory.clone()).unwrap();
        (endpoint, directory)
    }

    /// A start that recorded nothing, for the endpoint `endpoint` names.
    const UNRECORDED: &str = "transport.startup: Project service startup failed without recording why; in the foreground it prints the cause\n  next: tsparse --references-serve --project /project/tsconfig.json";

    fn entries(directory: &Path) -> Vec<PathBuf> {
        std::fs::read_dir(directory)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect()
    }

    /// An endpoint's files are keyed by its whole identity: the same
    /// configuration spelling and build name the same socket, and another
    /// spelling of the same file, or another build, names another.
    #[test]
    fn each_spelling_and_build_names_its_own_endpoint() {
        let socket = |config: &str, build: &str| {
            Endpoint::named(
                Identity {
                    config: PathBuf::from(config),
                    build: build.into(),
                },
                RuntimeDirectory {
                    path: PathBuf::from("/runtime"),
                    rule: Rule::Variable,
                },
            )
            .socket
        };
        let this = socket("/project/tsconfig.json", "one");
        assert_eq!(this, socket("/project/tsconfig.json", "one"));
        assert_ne!(this, socket("/project/link.json", "one"));
        assert_ne!(this, socket("/project/./sub/../tsconfig.json", "one"));
        assert_ne!(this, socket("/project/tsconfig.json", "two"));
    }

    /// Its next command runs the service the client started, as it
    /// started it: for the configuration's absolute spelling.
    #[test]
    fn a_start_that_recorded_nothing_names_the_foreground_service() {
        let (endpoint, directory) = endpoint("unrecorded");
        let failure = endpoint.start_failure();
        std::fs::remove_dir_all(&directory).unwrap();
        assert_eq!(failure.text(), UNRECORDED);
        assert_eq!(
            failure.error()["next"],
            serde_json::json!({"argv": [
                "tsparse", "--references-serve", "--project", "/project/tsconfig.json"
            ]})
        );
    }

    /// A configuration whose path is not Unicode is never rendered into a
    /// command, so the remedy is said instead.
    #[test]
    fn a_start_that_recorded_nothing_for_a_path_that_is_not_unicode_says_the_remedy() {
        use std::os::unix::ffi::OsStrExt;
        let directory = std::env::temp_dir().join(format!(
            "tsparse-service-{}-unrecorded-bytes",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir(&directory).unwrap();
        let config = std::ffi::OsStr::from_bytes(b"/project/\xff.json");
        let endpoint = Endpoint::in_directory(Path::new(config), directory.clone()).unwrap();
        let failure = endpoint.start_failure();
        std::fs::remove_dir_all(&directory).unwrap();
        assert_eq!(failure.next(), None);
        assert_eq!(
            failure.text(),
            "transport.startup: Project service startup failed without recording why; in the foreground it prints the cause\n  next: run --references-serve with --project naming this configuration"
        );
    }

    #[test]
    fn a_recorded_diagnostic_is_the_failure_with_its_code_and_is_removed() {
        let (endpoint, directory) = endpoint("recorded");
        let recorded = endpoint.record_start_error(Failure::new(Code::Lock, "the first cause"));
        assert_eq!(recorded.text(), "transport.lock: the first cause");
        assert_eq!(
            std::fs::read_to_string(&endpoint.start_error).unwrap(),
            "transport.lock\nthe first cause"
        );
        // A later one replaces it with a new owner-only file.
        std::fs::set_permissions(
            &endpoint.start_error,
            std::fs::Permissions::from_mode(0o644),
        )
        .unwrap();
        endpoint.record_start_error(Failure::new(Code::Socket, "a cause\nover two lines"));
        let mode = std::fs::metadata(&endpoint.start_error)
            .unwrap()
            .permissions()
            .mode();
        let failure = endpoint.start_failure();
        let left = entries(&directory);
        std::fs::remove_dir_all(&directory).unwrap();
        assert_eq!(mode & 0o777, 0o600);
        assert_eq!(failure.text(), "transport.socket: a cause\nover two lines");
        assert!(left.is_empty(), "{left:?}");
    }

    #[test]
    fn a_diagnostic_that_names_no_code_is_reported_as_unreadable_and_removed() {
        let (endpoint, directory) = endpoint("uncoded");
        let mut failures = Vec::new();
        for recorded in ["a cause", "transport.nothing\na cause", ""] {
            std::fs::write(&endpoint.start_error, recorded).unwrap();
            failures.push(endpoint.start_failure());
        }
        let left = entries(&directory);
        std::fs::remove_dir_all(&directory).unwrap();
        for failure in failures {
            assert_eq!(
                failure.text(),
                format!(
                    "transport.startup: Project service startup failed, and its diagnostic {} cannot be read: it does not begin with a failure code",
                    endpoint.start_error.display()
                )
            );
        }
        assert!(left.is_empty(), "{left:?}");
    }

    #[test]
    fn an_abandoned_partial_copy_is_reclaimed_and_never_reported() {
        let (endpoint, directory) = endpoint("abandoned");
        // As a service killed while writing its diagnostic leaves it.
        std::fs::write(&endpoint.staged_start_error, "transport.lo").unwrap();
        let failure = endpoint.start_failure();
        let left = entries(&directory);
        // A writer reclaims one too.
        std::fs::write(&endpoint.staged_start_error, "transport.lo").unwrap();
        let recorded = endpoint.record_start_error(Failure::new(Code::Lock, "cause"));
        let published = std::fs::read_to_string(&endpoint.start_error).unwrap();
        let staged = endpoint.staged_start_error.exists();
        std::fs::remove_dir_all(&directory).unwrap();
        assert_eq!(failure.text(), UNRECORDED);
        assert!(left.is_empty(), "{left:?}");
        assert_eq!(
            (recorded.text(), published),
            (
                "transport.lock: cause".into(),
                "transport.lock\ncause".into()
            )
        );
        assert!(!staged);
    }

    #[test]
    fn a_partial_copy_its_writer_holds_is_left_to_it() {
        let (endpoint, directory) = endpoint("held");
        let writer = std::fs::File::create(&endpoint.staged_start_error).unwrap();
        assert!(lease::try_lock(&writer).unwrap());
        let failure = endpoint.start_failure();
        let recorded = endpoint.record_start_error(Failure::new(Code::Lock, "the cause"));
        let held = (
            endpoint.staged_start_error.exists(),
            endpoint.start_error.exists(),
        );
        drop(writer);
        // A process another test spawns at this moment can hold a copy of the
        // writer's descriptor, and so its lock, until it executes.
        let waiting = std::time::Instant::now();
        let reclaimed = loop {
            let reclaimed = endpoint.start_failure();
            if !endpoint.staged_start_error.exists()
                || waiting.elapsed() > std::time::Duration::from_secs(10)
            {
                break reclaimed;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        };
        let left = entries(&directory);
        std::fs::remove_dir_all(&directory).unwrap();
        assert_eq!(failure.text(), UNRECORDED);
        assert_eq!(
            recorded.text(),
            format!(
                "transport.lock: the cause; the startup diagnostic cannot be written to {}: another service is writing {}",
                endpoint.start_error.display(),
                endpoint.staged_start_error.display()
            )
        );
        assert_eq!(held, (true, false));
        assert_eq!(reclaimed.text(), UNRECORDED);
        assert!(left.is_empty(), "{left:?}");
    }

    #[test]
    fn a_diagnostic_that_is_not_a_regular_file_is_reported_without_waiting() {
        let (endpoint, directory) = endpoint("unreadable");
        let expected = format!(
            "transport.startup: Project service startup failed, and its diagnostic {} cannot be read: not a regular file",
            endpoint.start_error.display()
        );
        std::fs::create_dir(&endpoint.start_error).unwrap();
        let directory_failure = endpoint.start_failure();
        std::fs::remove_dir(&endpoint.start_error).unwrap();
        // A pipe with no writer, which a blocking open would wait on.
        let made = std::process::Command::new("mkfifo")
            .arg(&endpoint.start_error)
            .status()
            .unwrap();
        let pipe_failure = endpoint.start_failure();
        let kept = std::fs::symlink_metadata(&endpoint.start_error).map(|m| m.file_type());
        std::fs::remove_dir_all(&directory).unwrap();
        assert!(made.success());
        assert_eq!(directory_failure.text(), expected);
        assert_eq!(pipe_failure.text(), expected);
        assert!(kept.unwrap().is_fifo());
    }

    #[test]
    fn a_diagnostic_that_cannot_be_published_is_added_to_the_failure_and_removed() {
        let (endpoint, directory) = endpoint("unpublished");
        std::fs::create_dir(&endpoint.start_error).unwrap();
        let file = directory.join("file");
        std::fs::write(&file, "").unwrap();
        let cause = std::fs::rename(&file, &endpoint.start_error).unwrap_err();
        std::fs::remove_file(&file).unwrap();
        let failure = endpoint.record_start_error(Failure::new(Code::Lock, "the cause"));
        let staged = endpoint.staged_start_error.exists();
        std::fs::remove_dir_all(&directory).unwrap();
        assert_eq!(
            failure.text(),
            format!(
                "transport.lock: the cause; the startup diagnostic cannot be written to {}: {cause}",
                endpoint.start_error.display()
            )
        );
        assert!(!staged);
    }

    /// What a service answers `request`, the whole of what a connection
    /// sends it.
    fn answered(endpoint: &Endpoint, request: &[u8]) -> Failure {
        let (client, server) = UnixStream::pair().unwrap();
        (&client).write_all(request).unwrap();
        client.shutdown(std::net::Shutdown::Write).unwrap();
        let mut session = ProjectSession::new(&endpoint.identity.config).unwrap();
        let environment = Environment::read().unwrap();
        let service = Serving {
            identity: &endpoint.identity,
            environment: &environment,
            started: 0,
            last_request: Instant::now(),
        };
        let mut after = Answered::Rest;
        let handled = handle(server, &service, &mut session, &mut after).unwrap();
        assert!(matches!(handled, Handled::Served));
        assert_eq!(after, Answered::Rest);
        let response: Response = serde_json::from_reader(&client).unwrap();
        unexpected(response)
    }

    #[test]
    fn a_service_refuses_a_request_of_another_identity_or_none_with_its_own_code() {
        let (endpoint, directory) = endpoint("refused");
        std::fs::remove_dir_all(&directory).unwrap();
        // A client of another configuration whose endpoint key collides.
        let mut request = serde_json::to_vec(&Request {
            identity: Identity {
                config: "/another/tsconfig.json".into(),
                build: endpoint.identity.build.clone(),
            },
            action: Action::Status,
        })
        .unwrap();
        request.push(b'\n');
        assert_eq!(
            answered(&endpoint, &request).text(),
            "transport.identity: Project service identity mismatch"
        );
        assert_eq!(
            answered(&endpoint, b"{\"identity\"").text(),
            "transport.protocol: Incomplete or oversized project service request"
        );
        let Err(unread) = serde_json::from_slice::<Request>(b"7\n") else {
            panic!("a number is not a request");
        };
        assert_eq!(
            answered(&endpoint, b"7\n").text(),
            format!("transport.protocol: {unread}")
        );
    }

    /// The client sends a request whose line, with its line break, is at
    /// most the protocol's limit, the size a service reads, and refuses a
    /// larger one as `transport.protocol` before sending anything.
    #[test]
    fn a_request_is_sent_up_to_the_protocol_limit_and_refused_over_it() {
        let (endpoint, directory) = endpoint("limit");
        std::fs::remove_dir_all(&directory).unwrap();
        let outline = |length: usize| {
            Action::Query(ProjectRequest::Outline {
                file: PathBuf::from("x".repeat(length)),
            })
        };
        let line = |length| {
            let request = Request {
                identity: Identity {
                    config: endpoint.identity.config.clone(),
                    build: endpoint.identity.build.clone(),
                },
                action: outline(length),
            };
            serde_json::to_vec(&request).unwrap().len() as u64 + 1
        };
        // The file name's length whose request line is exactly the limit.
        let at = (REQUEST_LIMIT - line(0)) as usize;
        assert_eq!(line(at), REQUEST_LIMIT);
        for length in [at - 1, at, at + 1] {
            let (client, server) = UnixStream::pair().unwrap();
            // The service's side reads one line, as `handle` does, answers
            // one it received, and closes.
            let service = std::thread::spawn(move || {
                let mut received = Vec::new();
                BufReader::new((&server).take(REQUEST_LIMIT))
                    .read_until(b'\n', &mut received)
                    .unwrap();
                if !received.is_empty() {
                    serde_json::to_writer(&server, &Response::Stopped(1)).unwrap();
                }
                received.len() as u64
            });
            let answer = endpoint.exchange(
                client,
                outline(length),
                Wait::SERVICE.answer(Duration::ZERO),
            );
            let received = service.join().unwrap();
            match answer {
                Ok(Response::Stopped(_)) if length <= at => {
                    assert_eq!(received, line(length), "{length}");
                }
                Err(failure) if length > at => {
                    assert_eq!(
                        failure.text(),
                        "transport.protocol: Project service request exceeds 1 MiB"
                    );
                    assert_eq!(received, 0, "{length}");
                }
                Ok(_) => panic!("{length}: an answer"),
                Err(failure) => panic!("{length}: {}", failure.text()),
            }
        }
    }

    /// A reader whose wait for an answer runs out.
    struct Stalled;

    impl Read for Stalled {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::ErrorKind::WouldBlock.into())
        }
    }

    #[test]
    fn an_answer_that_never_arrives_or_cannot_be_decoded_keeps_its_cause() {
        let (endpoint, directory) = endpoint("unanswered");
        std::fs::remove_dir_all(&directory).unwrap();
        let socket = endpoint.socket.display();
        let failure = |error| endpoint.unanswered(error, Duration::from_secs(300)).text();
        assert_eq!(
            failure(serde_json::from_reader::<_, serde_json::Value>(Stalled).unwrap_err()),
            "transport.timeout: Project service did not answer within 300000 ms"
        );
        assert_eq!(
            failure(serde_json::from_slice::<serde_json::Value>(b"").unwrap_err()),
            format!(
                "transport.socket: Project service connection {socket} closed before an answer"
            )
        );
        assert_eq!(
            failure(serde_json::from_slice::<serde_json::Value>(b"x").unwrap_err()),
            "transport.protocol: Project service answer cannot be decoded: expected value at line 1 column 1"
        );
        let reset = io::Error::from(io::ErrorKind::ConnectionReset);
        assert_eq!(
            endpoint
                .connection_error(reset, "did not take the request within 5 seconds")
                .text(),
            format!(
                "transport.socket: Project service connection {socket}: {}",
                io::Error::from(io::ErrorKind::ConnectionReset)
            )
        );
    }

    /// The service can close before the client starts reading or between
    /// reads. On macOS a closed peer makes setting SO_RCVTIMEO fail even
    /// when the entire answer is still in the receive buffer.
    #[test]
    fn a_closed_service_leaves_its_answer_and_eof_for_the_client() {
        let read = |bytes: &[u8]| {
            let (client, mut server) = UnixStream::pair().unwrap();
            server.write_all(bytes).unwrap();
            drop(server);
            let wait = Wait::SERVICE;
            decoded(&client, Instant::now().checked_add(wait.floor), wait.piece)
        };
        let mut bytes = serde_json::to_vec(&Response::Stopped(42)).unwrap();
        assert!(matches!(read(&bytes).unwrap(), Response::Stopped(42)));
        for end in [0, bytes.len() - 1] {
            assert!(matches!(read(&bytes[..end]), Err(error) if error.is_eof()));
        }
        bytes.push(b'x');
        assert!(matches!(read(&bytes), Err(error) if error.is_syntax()));
    }

    /// A client waits 300 s or, when longer, its own deadline and 15 s:
    /// just under, at and over the deadline where the two meet (285 s), the
    /// default deadline, a raised one, and status and stop, which run no
    /// query. No wait is cut short: deadlines past what one socket timeout
    /// holds (`Wait::LONGEST`) get their whole deadline and margin, which
    /// `Patient` waits in pieces.
    #[test]
    fn a_client_waits_the_floor_or_its_deadline_and_margin() {
        let wait = Wait::SERVICE;
        let ms = Duration::from_millis;
        for (deadline, waited) in [
            (ms(284_999), ms(300_000)),
            (ms(285_000), ms(300_000)),
            (ms(285_001), ms(300_001)),
            (ms(120_000), ms(300_000)),
            (ms(600_000), ms(615_000)),
            (Duration::ZERO, ms(300_000)),
            // Past one socket timeout's longest, and the largest variable.
            (ms(4_294_967_300_000), ms(4_294_967_315_000)),
            (ms(u64::MAX), ms(u64::MAX) + ms(15_000)),
            (Duration::MAX, Duration::MAX),
        ] {
            assert_eq!(wait.answer(deadline), waited, "{deadline:?}");
        }
        // Each piece is a timeout XNU holds in 64-bit nanoseconds.
        assert_eq!(wait.piece, Wait::LONGEST);
        assert!(u64::try_from(Wait::LONGEST.as_nanos()).is_ok());
    }

    /// A service on `server`, one end of a pair, that reads one request line
    /// and answers `response` `after` ms later, then closes.
    fn answering(
        server: UnixStream,
        after: u64,
        response: Response,
    ) -> std::thread::JoinHandle<()> {
        std::thread::spawn(move || {
            let mut line = Vec::new();
            BufReader::new(&server)
                .read_until(b'\n', &mut line)
                .unwrap();
            std::thread::sleep(Duration::from_millis(after));
            // A client that stopped waiting has closed its end.
            drop(serde_json::to_writer(&server, &response));
        })
    }

    /// Through the seam of a smaller floor (1 s) and margin (200 ms), the
    /// client reads an answer that arrives within its wait and reports
    /// `transport.timeout` for one that does not, on each side of the
    /// floor: under a 500 ms deadline it waits the floor, and under a
    /// 1500 ms deadline its deadline and margin, so the service's own
    /// deadline failure arriving past the floor still reaches it.
    #[test]
    fn a_client_reads_an_answer_within_its_wait_and_not_after_it() {
        let (mut endpoint, directory) = endpoint("wait");
        std::fs::remove_dir_all(&directory).unwrap();
        endpoint.wait = Wait {
            floor: Duration::from_secs(1),
            margin: Duration::from_millis(200),
            // Each wait is made of several socket timeouts.
            piece: Duration::from_millis(150),
        };
        let failure = || {
            crate::process_limits::Failure::Deadline.into_error(
                &Limits {
                    max_memory_mb: 1,
                    query_timeout_ms: 1500,
                },
                Context::Service,
            )
        };
        for (deadline, after, answered) in [
            (500, 700, true),
            (500, 1300, false),
            (1500, 1400, true),
            (1500, 2100, false),
        ] {
            let wait = endpoint.wait.answer(Duration::from_millis(deadline));
            let (client, server) = UnixStream::pair().unwrap();
            let service = answering(server, after, Response::Query(Err(failure())));
            let answer = endpoint.exchange(client, Action::Status, wait);
            service.join().unwrap();
            match answer {
                Ok(Response::Query(Err(error))) if answered => assert_eq!(error, failure()),
                Err(timeout) if !answered => assert_eq!(
                    timeout.text(),
                    format!(
                        "transport.timeout: Project service did not answer within {} ms",
                        wait.as_millis()
                    )
                ),
                Ok(_) => panic!("{deadline} ms, {after} ms: an answer"),
                Err(failure) => panic!("{deadline} ms, {after} ms: {}", failure.text()),
            }
        }
    }

    /// A read waits its whole wait, made of socket timeouts no longer than
    /// its piece: with a 1 s wait in 200 ms pieces, data arriving at 700 ms,
    /// after three pieces have run out, is read, and none by 1300 ms is
    /// `TimedOut`, after the wait, not a piece. The timeout the socket last
    /// held is at most a piece: one timeout of the whole wait would, on
    /// macOS, wrap the largest deadline (XNU holds it in 64-bit
    /// nanoseconds), so the reader must never install one.
    #[test]
    fn a_read_waits_its_whole_wait_in_pieces() {
        for (after, read) in [(700, true), (1300, false)] {
            let (client, server) = UnixStream::pair().unwrap();
            let writer = std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(after));
                drop((&server).write_all(b"x"));
            });
            let started = Instant::now();
            let until = std::cell::Cell::new(started.checked_add(Duration::from_secs(1)));
            let mut patient = Patient {
                stream: &client,
                until: &until,
                piece: Duration::from_millis(200),
            };
            let result = patient.read(&mut [0; 1]);
            let waited = started.elapsed();
            let installed = client.read_timeout().unwrap().unwrap();
            assert!(
                installed <= Duration::from_millis(200),
                "{after} ms: a socket timeout of {installed:?}"
            );
            match result {
                Ok(1) if read => assert!(waited >= Duration::from_millis(650), "{waited:?}"),
                Err(error) if !read => {
                    assert_eq!(error.kind(), io::ErrorKind::TimedOut);
                    assert!(waited >= Duration::from_secs(1), "{waited:?}");
                }
                other => panic!("{after} ms: {other:?} after {waited:?}"),
            }
            writer.join().unwrap();
        }
    }

    /// The threads that made `record`'s releases.
    static RELEASED_ON: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

    fn record() {
        let name = std::thread::current().name().unwrap_or("").to_owned();
        RELEASED_ON
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .push(name);
    }

    /// Wait until `record` has made `count` releases, or 30 s.
    fn recorded(count: usize) -> Vec<String> {
        let waited = Instant::now();
        loop {
            let released = RELEASED_ON
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .clone();
            if released.len() >= count || waited.elapsed() > Duration::from_secs(30) {
                return released;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// One wait covers the whole answer: once it has run out, an answer
    /// whose first part had arrived and whose rest had not is a timeout,
    /// though its rest arrives later; one that had arrived whole is read,
    /// though the service has not closed the connection. Deterministic: what
    /// had arrived is in the socket before the client reads, its wait
    /// already run out, and the rest is sent only once that read returned.
    /// No wait begins after the deadline: the read returns well within a
    /// fraction of the 1 s wait, and installs no blocking timeout on the
    /// socket, which a reader that started another wait would do.
    #[test]
    fn an_answer_incomplete_when_the_wait_runs_out_is_a_timeout() {
        let (endpoint, directory) = endpoint("partial");
        std::fs::remove_dir_all(&directory).unwrap();
        let failure = crate::process_limits::Failure::Deadline.into_error(
            &Limits {
                max_memory_mb: 1,
                query_timeout_ms: 1,
            },
            Context::Service,
        );
        let answer = serde_json::to_vec(&Response::Query(Err(failure.clone()))).unwrap();
        let wait = Duration::from_secs(1);
        for whole in [false, true] {
            let (client, server) = UnixStream::pair().unwrap();
            let arrived = if whole {
                answer.len()
            } else {
                answer.len() / 2
            };
            (&server).write_all(&answer[..arrived]).unwrap();
            assert_eq!(client.read_timeout().unwrap(), None);
            // The wait has run out when the client reads.
            let reading = Instant::now();
            let read = decoded(&client, Some(reading), Duration::from_millis(150));
            let took = reading.elapsed();
            assert!(took < wait / 4, "{whole}: the expired read took {took:?}");
            assert_eq!(
                client.read_timeout().unwrap(),
                None,
                "{whole}: a blocking wait began after the deadline"
            );
            (&server).write_all(&answer[arrived..]).unwrap();
            match read {
                Ok(Response::Query(Err(error))) if whole => assert_eq!(error, failure),
                Err(error) if !whole => assert_eq!(
                    endpoint.unanswered(error, wait).text(),
                    "transport.timeout: Project service did not answer within 1000 ms"
                ),
                Ok(_) => panic!("{whole}: an answer"),
                Err(error) => panic!("{whole}: {error}"),
            }
            drop(server);
        }
    }

    /// A service that has written its whole answer, its deadline failure,
    /// but keeps the connection open past the client's wait has answered:
    /// the client waits for the connection to close until its wait runs
    /// out, then takes the decoded failure, not a timeout. Bytes that follow
    /// the answer are still refused. With the seam of a 1 s wait, the
    /// service answers at 300 ms and closes only at 2 s.
    #[test]
    fn a_whole_answer_on_an_open_connection_is_the_answer() {
        let (mut endpoint, directory) = endpoint("open");
        std::fs::remove_dir_all(&directory).unwrap();
        endpoint.wait = Wait {
            floor: Duration::from_secs(1),
            margin: Duration::from_millis(200),
            piece: Duration::from_millis(150),
        };
        let failure = crate::process_limits::Failure::Deadline.into_error(
            &Limits {
                max_memory_mb: 1,
                query_timeout_ms: 1,
            },
            Context::Service,
        );
        for trailing in [false, true] {
            let (client, server) = UnixStream::pair().unwrap();
            let mut sent = serde_json::to_vec(&Response::Query(Err(failure.clone()))).unwrap();
            if trailing {
                sent.extend(b" x");
            }
            let service = std::thread::spawn(move || {
                let mut line = Vec::new();
                BufReader::new(&server)
                    .read_until(b'\n', &mut line)
                    .unwrap();
                std::thread::sleep(Duration::from_millis(300));
                (&server).write_all(&sent).unwrap();
                std::thread::sleep(Duration::from_secs(2));
                drop(server);
            });
            let started = Instant::now();
            let answer =
                endpoint.exchange(client, Action::Status, endpoint.wait.answer(Duration::ZERO));
            let waited = started.elapsed();
            match answer {
                Ok(Response::Query(Err(error))) if !trailing => {
                    assert_eq!(error, failure);
                    // The wait ran out before the service closed.
                    assert!(waited < Duration::from_millis(1900), "{waited:?}");
                }
                Err(refused) if trailing => assert!(
                    refused
                        .text()
                        .starts_with("transport.protocol: Project service answer cannot be decoded: trailing characters"),
                    "{}",
                    refused.text()
                ),
                Ok(_) => panic!("{trailing}: an answer"),
                Err(failure) => panic!("{trailing}: {}", failure.text()),
            }
            service.join().unwrap();
        }
    }

    /// Once a client's wait has run out, what has already arrived is still
    /// read: through the seam of a zero wait, an answer the service wrote
    /// before the client read, such as its deadline failure, is the
    /// client's answer; with nothing there, the client reports
    /// `transport.timeout`.
    #[test]
    fn an_answer_that_arrived_is_read_after_the_wait_has_run_out() {
        let (mut endpoint, directory) = endpoint("expired");
        std::fs::remove_dir_all(&directory).unwrap();
        endpoint.wait = Wait {
            floor: Duration::ZERO,
            margin: Duration::ZERO,
            piece: Duration::from_millis(150),
        };
        let failure = crate::process_limits::Failure::Deadline.into_error(
            &Limits {
                max_memory_mb: 1,
                query_timeout_ms: 1,
            },
            Context::Service,
        );
        let wait = endpoint.wait.answer(Duration::ZERO);
        assert_eq!(wait, Duration::ZERO);
        for arrived in [true, false] {
            let (client, server) = UnixStream::pair().unwrap();
            if arrived {
                serde_json::to_writer(&server, &Response::Query(Err(failure.clone()))).unwrap();
                // The answer is whole: the service writes nothing more, and
                // still receives the request.
                server.shutdown(std::net::Shutdown::Write).unwrap();
            }
            let answer = endpoint.exchange(client, Action::Status, wait);
            drop(server);
            match answer {
                Ok(Response::Query(Err(error))) if arrived => assert_eq!(error, failure),
                Err(timeout) if !arrived => assert_eq!(
                    timeout.text(),
                    "transport.timeout: Project service did not answer within 0 ms"
                ),
                Ok(_) => panic!("{arrived}: an answer"),
                Err(failure) => panic!("{arrived}: {}", failure.text()),
            }
        }
    }

    /// Whether the next release thread `starts_or_not` tries to start fails.
    static CANNOT_START: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

    fn starts_or_not(release: fn()) -> io::Result<std::sync::mpsc::Sender<LoadsFreeing>> {
        if CANNOT_START.swap(false, std::sync::atomic::Ordering::SeqCst) {
            return Err(io::Error::from(io::ErrorKind::WouldBlock));
        }
        Releaser::thread(release)
    }

    /// A release is made on the release thread, never on the thread that
    /// asks, also after that thread has ended: the next ask starts another.
    /// When none can start, the failure is returned, not lost, and the
    /// release is made after the next connection the service serves
    /// (`serve_connection` with the service's `settle_reporting`), here an
    /// outline on a session already loaded, which asks for none itself.
    #[test]
    fn a_release_is_made_on_the_release_thread_even_after_it_ended() {
        let mut releaser = Releaser::with(record).unwrap();
        releaser.start = starts_or_not;
        let directory = std::env::temp_dir().join(format!("tsp-{}-retry", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir(&directory).unwrap();
        std::fs::write(
            directory.join("tsconfig.json"),
            r#"{ "compilerOptions": { "noLib": true } }"#,
        )
        .unwrap();
        std::fs::write(directory.join("a.ts"), "const small = {};\nexport {};\n").unwrap();
        let config = directory.join("tsconfig.json");
        let endpoint = Endpoint::in_directory(&config, directory.clone()).unwrap();
        let mut session = ProjectSession::new(&config).unwrap();
        let environment = Environment::read().unwrap();
        let service = Serving {
            identity: &endpoint.identity,
            environment: &environment,
            started: 0,
            last_request: Instant::now(),
        };
        let serve_outline = |session: &mut ProjectSession| {
            let (client, server) = UnixStream::pair().unwrap();
            let mut request = serde_json::to_vec(&Request {
                identity: Identity {
                    config: endpoint.identity.config.clone(),
                    build: endpoint.identity.build.clone(),
                },
                action: Action::Query(ProjectRequest::Outline {
                    file: directory.join("a.ts"),
                }),
            })
            .unwrap();
            request.push(b'\n');
            (&client).write_all(&request).unwrap();
            let release = |after| settle_reporting(&releaser, after);
            assert!(matches!(
                serve_connection(server, &service, session, &release),
                Ok(Handled::Served)
            ));
        };
        // The first outline loads the project, which asks for a release.
        serve_outline(&mut session);
        assert_eq!(recorded(1), ["tsparse-trim"]);
        // The thread has ended: its receiver is gone.
        *releaser.asked.lock().unwrap() = std::sync::mpsc::channel().0;
        releaser.settle(Answered::Release).unwrap();
        assert_eq!(recorded(2), ["tsparse-trim", "tsparse-trim"]);
        // It ends again, and no thread can start.
        *releaser.asked.lock().unwrap() = std::sync::mpsc::channel().0;
        CANNOT_START.store(true, std::sync::atomic::Ordering::SeqCst);
        let error = releaser.settle(Answered::Release).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::WouldBlock);
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(recorded(2).len(), 2, "a release with no thread to make it");
        // The next connection the service serves loads nothing and asks for
        // nothing, and the pending release is made.
        serve_outline(&mut session);
        assert_eq!(recorded(3), ["tsparse-trim"; 3]);
        // Nothing pending: a connection that asks for nothing releases nothing.
        serve_outline(&mut session);
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(recorded(3).len(), 3);
        assert_eq!(
            session.generation(),
            1,
            "the outlines after the first loaded"
        );
        std::fs::remove_dir_all(&directory).unwrap();
    }

    /// Tests that count `allocator::released`, which every call in this
    /// process counts, run one at a time.
    static RELEASES: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// The release thread gives memory back through the allocator owner,
    /// whose calls `allocator::released` counts, each time it is asked.
    #[test]
    fn the_release_thread_gives_memory_back_when_asked() {
        let _counting = RELEASES.lock().unwrap_or_else(|p| p.into_inner());
        let releaser = Releaser::start().unwrap();
        let before = typescript_parser::allocator::released();
        releaser.ask().unwrap();
        let waited = Instant::now();
        while typescript_parser::allocator::released() == before
            && waited.elapsed() < Duration::from_secs(30)
        {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(typescript_parser::allocator::released() > before);
    }

    /// Tests that start slow background frees run one at a time: a mark
    /// (`LoadsFreeing`) covers every free in the process, so another test's
    /// free would hold up their releases. Each begins once earlier frees
    /// have ended and ends only once its own have (`Alone`).
    static FREES_ALONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

    struct Alone(#[allow(dead_code)] std::sync::MutexGuard<'static, ()>);

    impl Drop for Alone {
        fn drop(&mut self) {
            LoadsFreeing::now().wait();
        }
    }

    fn alone_with_frees() -> Alone {
        let guard = FREES_ALONE.lock().unwrap_or_else(|p| p.into_inner());
        LoadsFreeing::now().wait();
        Alone(guard)
    }

    /// The service's release thread gives memory back only once the state a
    /// load frees on a thread of its own has been freed, and the serving
    /// thread does not wait for that free: asked while such a free runs,
    /// `ask` returns while it still runs, and the release is made after it
    /// ends.
    #[test]
    fn the_release_thread_waits_for_a_loads_background_free() {
        let _frees = alone_with_frees();
        static FREED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        /// State whose drop takes as long as a corpus load's.
        struct Slow;
        impl Drop for Slow {
            fn drop(&mut self) {
                std::thread::sleep(Duration::from_millis(500));
                FREED.store(true, std::sync::atomic::Ordering::SeqCst);
            }
        }
        let _counting = RELEASES.lock().unwrap_or_else(|p| p.into_inner());
        let releaser = Releaser::start().unwrap();
        let before = typescript_parser::allocator::released();
        typescript_parser::project::free_in_background(Slow);
        releaser.ask().unwrap();
        assert!(
            !FREED.load(std::sync::atomic::Ordering::SeqCst),
            "the serving thread waited for the load's state to be freed"
        );
        let waited = Instant::now();
        while typescript_parser::allocator::released() == before
            && waited.elapsed() < Duration::from_secs(30)
        {
            std::thread::sleep(Duration::from_millis(1));
        }
        assert!(typescript_parser::allocator::released() > before);
        assert!(
            FREED.load(std::sync::atomic::Ordering::SeqCst),
            "the release was made while the load's state was being freed"
        );
    }

    /// Whether the later free of `a_later_refresh_does_not_put_off_an_earlier_release`
    /// had ended at each release `record_slowly` made.
    static LATER_FREED_AT_RELEASE: std::sync::Mutex<Vec<bool>> = std::sync::Mutex::new(Vec::new());
    static LATER_FREED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

    /// A release that takes 300 ms, recording whether the later free had
    /// ended when it was made.
    fn record_slowly() {
        LATER_FREED_AT_RELEASE
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .push(LATER_FREED.load(std::sync::atomic::Ordering::SeqCst));
        std::thread::sleep(Duration::from_millis(300));
    }

    /// A load's release waits for the frees that had begun when it was
    /// asked for, not for one a later refresh begins before the release
    /// thread takes the ask: here the thread is busy with an earlier
    /// release when a load's release is asked for and a refresh's free
    /// (5 s) begins, and the load's release is made while that free still
    /// runs.
    #[test]
    fn a_later_refresh_does_not_put_off_an_earlier_release() {
        let _frees = alone_with_frees();
        static LOAD_FREED: std::sync::atomic::AtomicBool =
            std::sync::atomic::AtomicBool::new(false);
        struct Slow(Duration, &'static std::sync::atomic::AtomicBool);
        impl Drop for Slow {
            fn drop(&mut self) {
                std::thread::sleep(self.0);
                self.1.store(true, std::sync::atomic::Ordering::SeqCst);
            }
        }
        let releaser = Releaser::with(record_slowly).unwrap();
        // The release thread is busy for 300 ms.
        releaser.ask().unwrap();
        // A load frees its state (100 ms) and asks for its release.
        typescript_parser::project::free_in_background(Slow(
            Duration::from_millis(100),
            &LOAD_FREED,
        ));
        releaser.ask().unwrap();
        // A refresh begins freeing before the thread takes that ask.
        typescript_parser::project::free_in_background(Slow(Duration::from_secs(5), &LATER_FREED));
        let waited = Instant::now();
        let released = loop {
            let released = LATER_FREED_AT_RELEASE
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .clone();
            if released.len() >= 2 || waited.elapsed() > Duration::from_secs(30) {
                break released;
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        assert!(LOAD_FREED.load(std::sync::atomic::Ordering::SeqCst));
        assert_eq!(
            released,
            [false, false],
            "the load's release waited for the refresh's free"
        );
    }

    /// Whether the frees of `each_queued_load_has_its_own_release` had
    /// ended at each release `record_frees` made: (second load's, third
    /// load's).
    static FREES_AT_RELEASE: std::sync::Mutex<Vec<(bool, bool)>> =
        std::sync::Mutex::new(Vec::new());
    static SECOND_FREED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    static THIRD_FREED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

    /// A release that takes 300 ms, recording which frees had ended.
    fn record_frees() {
        FREES_AT_RELEASE
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .push((
                SECOND_FREED.load(std::sync::atomic::Ordering::SeqCst),
                THIRD_FREED.load(std::sync::atomic::Ordering::SeqCst),
            ));
        std::thread::sleep(Duration::from_millis(300));
    }

    /// Asks queued behind a busy release thread are each answered once the
    /// frees their own mark covers have ended, not when the last queued
    /// one's have, and none is dropped: a load and two refreshes ask while
    /// the thread is busy; the second load's release is made after its free
    /// (600 ms) ends while the third's (2 s) still runs, and the third's
    /// after that free ends.
    #[test]
    fn each_queued_load_has_its_own_release() {
        let _frees = alone_with_frees();
        static FIRST_FREED: std::sync::atomic::AtomicBool =
            std::sync::atomic::AtomicBool::new(false);
        struct Slow(Duration, &'static std::sync::atomic::AtomicBool);
        impl Drop for Slow {
            fn drop(&mut self) {
                std::thread::sleep(self.0);
                self.1.store(true, std::sync::atomic::Ordering::SeqCst);
            }
        }
        let releaser = Releaser::with(record_frees).unwrap();
        // The release thread is busy for 300 ms.
        releaser.ask().unwrap();
        for (taking, freed) in [
            (Duration::from_millis(100), &FIRST_FREED),
            (Duration::from_millis(600), &SECOND_FREED),
            (Duration::from_secs(2), &THIRD_FREED),
        ] {
            typescript_parser::project::free_in_background(Slow(taking, freed));
            releaser.ask().unwrap();
        }
        let waited = Instant::now();
        let released = loop {
            let released = FREES_AT_RELEASE
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .clone();
            if released.contains(&(true, true)) || waited.elapsed() > Duration::from_secs(30) {
                break released;
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        assert!(
            released.contains(&(true, false)),
            "no release once the second load's free ended and before the third's: {released:?}"
        );
        assert_eq!(
            released.last(),
            Some(&(true, true)),
            "no release once the third load's free ended: {released:?}"
        );
    }

    /// Whether the refresh's free of `a_pending_release_keeps_its_mark` had
    /// ended at each release `record_refresh` made.
    static REFRESH_FREED_AT_RELEASE: std::sync::Mutex<Vec<bool>> =
        std::sync::Mutex::new(Vec::new());
    static REFRESH_FREED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

    fn record_refresh() {
        REFRESH_FREED_AT_RELEASE
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .push(REFRESH_FREED.load(std::sync::atomic::Ordering::SeqCst));
    }

    /// Whether the next release thread `starts_or_not_once` tries to start
    /// fails.
    static CANNOT_START_ONCE: std::sync::atomic::AtomicBool =
        std::sync::atomic::AtomicBool::new(false);

    fn starts_or_not_once(release: fn()) -> io::Result<std::sync::mpsc::Sender<LoadsFreeing>> {
        if CANNOT_START_ONCE.swap(false, std::sync::atomic::Ordering::SeqCst) {
            return Err(io::Error::from(io::ErrorKind::WouldBlock));
        }
        Releaser::thread(release)
    }

    /// A release that could not be asked for, after a construction search,
    /// keeps the mark it was asked with: when the next connection, which
    /// refreshed the project and so asks for a release of its own, delivers
    /// it, the pending release is made without waiting for the refresh's
    /// free (1 s), and the refresh's own release after that free ends.
    #[test]
    fn a_pending_release_keeps_its_mark() {
        let _frees = alone_with_frees();
        struct Slow;
        impl Drop for Slow {
            fn drop(&mut self) {
                std::thread::sleep(Duration::from_secs(1));
                REFRESH_FREED.store(true, std::sync::atomic::Ordering::SeqCst);
            }
        }
        let mut releaser = Releaser::with(record_refresh).unwrap();
        releaser.start = starts_or_not_once;
        // The thread has ended, and no thread can start: the release asked
        // for after the construction search is pending.
        *releaser.asked.lock().unwrap() = std::sync::mpsc::channel().0;
        CANNOT_START_ONCE.store(true, std::sync::atomic::Ordering::SeqCst);
        assert!(releaser.settle(Answered::Release).is_err());
        // The next connection refreshed the project, whose free runs, and
        // asks for its own release; the pending release is delivered too.
        typescript_parser::project::free_in_background(Slow);
        releaser.settle(Answered::Release).unwrap();
        let waited = Instant::now();
        let released = loop {
            let released = REFRESH_FREED_AT_RELEASE
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .clone();
            if released.len() >= 2 || waited.elapsed() > Duration::from_secs(30) {
                break released;
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        assert_eq!(
            released,
            [false, true],
            "the pending release, made before the refresh's free ended, and the refresh's, made after"
        );
    }

    /// Whether the next release thread `starts_ended_once` starts ends at
    /// once, before it takes any ask.
    static ENDS_AT_START_ONCE: std::sync::atomic::AtomicBool =
        std::sync::atomic::AtomicBool::new(false);

    fn starts_ended_once(release: fn()) -> io::Result<std::sync::mpsc::Sender<LoadsFreeing>> {
        if ENDS_AT_START_ONCE.swap(false, std::sync::atomic::Ordering::SeqCst) {
            return Ok(std::sync::mpsc::channel().0);
        }
        Releaser::thread(release)
    }

    static RELEASED_AFTER_RETRY: std::sync::atomic::AtomicUsize =
        std::sync::atomic::AtomicUsize::new(0);

    fn count_release() {
        RELEASED_AFTER_RETRY.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }

    /// A release thread that ends before it takes the asks sent to it
    /// leaves them pending, and the failure is returned: the next served
    /// connection, which asks for nothing itself, delivers them.
    #[test]
    fn asks_a_restarted_thread_did_not_take_stay_pending() {
        let mut releaser = Releaser::with(count_release).unwrap();
        releaser.start = starts_ended_once;
        *releaser.asked.lock().unwrap() = std::sync::mpsc::channel().0;
        ENDS_AT_START_ONCE.store(true, std::sync::atomic::Ordering::SeqCst);
        let error = releaser.settle(Answered::Release).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::BrokenPipe);
        assert_eq!(releaser.pending.lock().unwrap().len(), 1);
        releaser.settle(Answered::Rest).unwrap();
        let waited = Instant::now();
        while RELEASED_AFTER_RETRY.load(std::sync::atomic::Ordering::SeqCst) == 0
            && waited.elapsed() < Duration::from_secs(30)
        {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(
            RELEASED_AFTER_RETRY.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "the ask the ended thread never took was lost"
        );
        assert!(releaser.pending.lock().unwrap().is_empty());
    }

    /// Block the destructor itself. A client needs the end of the stream
    /// as well as the complete JSON. Neither can depend on freeing the graph.
    #[cfg(debug_assertions)]
    #[test]
    fn reply_precedes_value_flow_drop() {
        delayed_value_flow_drop(false, false);
    }

    #[cfg(debug_assertions)]
    #[test]
    fn request_queued_during_value_flow_drop_sees_the_new_generation() {
        delayed_value_flow_drop(true, false);
    }

    #[cfg(debug_assertions)]
    #[test]
    fn a_panicking_value_flow_drop_is_reported_and_still_releases() {
        let name = "service::tests::a_panicking_value_flow_drop_is_reported_and_still_releases";
        if std::env::var_os("TSPARSE_TEST_DROP_PANIC").is_some() {
            delayed_value_flow_drop(true, true);
            return;
        }
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", name, "--nocapture"])
            .env("TSPARSE_TEST_DROP_PANIC", "1")
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(
            String::from_utf8(output.stderr)
                .unwrap()
                .contains("transport.startup: Project service panicked freeing request state")
        );
    }

    #[cfg(debug_assertions)]
    fn delayed_value_flow_drop(follow: bool, panic_on_drop: bool) {
        use std::sync::mpsc;
        use typescript_parser::value_flow::{Direction, ValueFlowAnswer, ValueFlowRequest};

        // Fact collection increments the process-wide allocator release counter.
        let _counting = RELEASES.lock().unwrap_or_else(|p| p.into_inner());
        let directory =
            std::env::temp_dir().join(format!("tsp-{}-drop-{follow}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let config = directory.join("tsconfig.json");
        let file = directory.join("a.ts");
        std::fs::write(&config, r#"{"compilerOptions":{"noLib":true}}"#).unwrap();
        std::fs::write(&file, "const first = {}; export {};").unwrap();
        let endpoint = Endpoint::in_directory(&config, directory.clone()).unwrap();
        let send = |mut stream: &UnixStream, name: &str| {
            let request = Request {
                identity: Identity::of(&config).unwrap(),
                action: Action::Query(ProjectRequest::ValueFlow(ValueFlowRequest {
                    query: typescript_parser::types::TypeQuery::Name {
                        name: name.into(),
                        file: None,
                    },
                    direction: Direction::Sinks,
                    returns: false,
                })),
            };
            serde_json::to_writer(stream, &request).unwrap();
            stream.write_all(b"\n").unwrap();
        };
        let receive = |client: UnixStream, name: &str| {
            client
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let Response::Query(Ok(ProjectResponse::ValueFlow(answer))) =
                serde_json::from_reader(client)
                    .expect("complete reply and EOF while drop is blocked")
            else {
                panic!("no value-flow answer")
            };
            let ValueFlowAnswer::Selected(result) = *answer else {
                panic!("no selection")
            };
            assert_eq!(result.root.name.as_deref(), Some(name));
        };
        let (first, server) = UnixStream::pair().unwrap();
        let (next, queued) = UnixStream::pair().unwrap();
        let (dropping, paused) = mpsc::channel();
        let (resume, wait) = mpsc::channel();
        let (released, releases) = mpsc::channel();
        std::thread::scope(|scope| {
            let serving = scope.spawn(|| {
                let mut session = ProjectSession::new(&config).unwrap();
                let environment = Environment::read().unwrap();
                let service = Serving {
                    identity: &endpoint.identity,
                    environment: &environment,
                    started: 0,
                    last_request: Instant::now(),
                };
                typescript_parser::project::before_flow_drop(move || {
                    dropping.send(()).unwrap();
                    wait.recv_timeout(Duration::from_secs(30)).unwrap();
                    assert!(!panic_on_drop, "injected cleanup failure");
                });
                let release = |after| released.send(after).unwrap();
                serve_connection(server, &service, &mut session, &release).unwrap();
                if follow {
                    serve_connection(queued, &service, &mut session, &release).unwrap();
                }
                session.generation()
            });
            send(&first, "first");
            paused.recv_timeout(Duration::from_secs(30)).unwrap();
            if follow {
                std::fs::write(&file, "const second = {}; export {};").unwrap();
                send(&next, "second");
                next.set_nonblocking(true).unwrap();
                assert_eq!(
                    (&next).read(&mut [0]).unwrap_err().kind(),
                    io::ErrorKind::WouldBlock
                );
                next.set_nonblocking(false).unwrap();
            }
            receive(first, "first");
            assert!(matches!(
                releases.try_recv(),
                Err(mpsc::TryRecvError::Empty)
            ));
            resume.send(()).unwrap();
            if follow {
                receive(next, "second");
            }
            assert_eq!(serving.join().unwrap(), if follow { 2 } else { 1 });
            assert_eq!(releases.recv().unwrap(), Answered::Release);
        });
        std::fs::remove_dir_all(directory).unwrap();
    }

    /// The service asks for the release only once the value-flow caller has
    /// its whole answer: when `release` is called, on the serving thread,
    /// the caller's connection already holds the answer and its end, which
    /// it reads without waiting. Also after an answer its caller left before
    /// it was written. Not after an outline that loaded nothing.
    #[test]
    fn the_release_is_asked_for_only_once_the_caller_has_its_answer() {
        let _counting = RELEASES.lock().unwrap_or_else(|p| p.into_inner());
        let directory = std::env::temp_dir().join(format!("tsp-{}-ordered", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir(&directory).unwrap();
        std::fs::write(
            directory.join("tsconfig.json"),
            r#"{ "compilerOptions": { "noLib": true } }"#,
        )
        .unwrap();
        std::fs::write(directory.join("a.ts"), "const small = {};\nexport {};\n").unwrap();
        let config = directory.join("tsconfig.json");
        let endpoint = Endpoint::in_directory(&config, directory.clone()).unwrap();
        let mut session = ProjectSession::new(&config).unwrap();
        let environment = Environment::read().unwrap();
        let service = Serving {
            identity: &endpoint.identity,
            environment: &environment,
            started: 0,
            last_request: Instant::now(),
        };
        let value_flow = || {
            Action::Query(ProjectRequest::ValueFlow(
                typescript_parser::value_flow::ValueFlowRequest {
                    query: typescript_parser::types::TypeQuery::Name {
                        name: "small".into(),
                        file: None,
                    },
                    direction: typescript_parser::value_flow::Direction::Sinks,
                    returns: false,
                },
            ))
        };
        let outline = Action::Query(ProjectRequest::Outline {
            file: directory.join("a.ts"),
        });
        for (action, leaves, released) in [
            (value_flow(), false, true),
            (outline, false, false),
            (value_flow(), true, true),
        ] {
            let (client, server) = UnixStream::pair().unwrap();
            let mut request = serde_json::to_vec(&Request {
                identity: Identity {
                    config: endpoint.identity.config.clone(),
                    build: endpoint.identity.build.clone(),
                },
                action,
            })
            .unwrap();
            request.push(b'\n');
            (&client).write_all(&request).unwrap();
            if leaves {
                client.shutdown(std::net::Shutdown::Both).unwrap();
            }
            let found = std::cell::RefCell::new(None);
            let release = |after: Answered| {
                if after != Answered::Release {
                    return;
                }
                client.set_nonblocking(true).unwrap();
                let mut received = Vec::new();
                let read = (&client).read_to_end(&mut received);
                *found.borrow_mut() = Some(read.map(|_| received).map_err(|e| e.kind()));
            };
            serve_connection(server, &service, &mut session, &release).ok();
            match found.into_inner() {
                None => assert!(!released, "no release asked for"),
                Some(_) if !released => panic!("a release after an outline"),
                Some(Ok(received)) if !leaves => {
                    let answer: Response = serde_json::from_slice(&received).unwrap();
                    assert!(matches!(answer, Response::Query(Ok(_))));
                }
                Some(Ok(_)) => {}
                Some(Err(kind)) => panic!("the answer was not whole: {kind:?}"),
            }
        }
        std::fs::remove_dir_all(&directory).unwrap();
    }

    /// After a construction search, a reference search (a member's, as the
    /// command line and the library ask for it), and any request that
    /// loaded a new generation, the first or a refresh
    /// after an input changed, the service asks for a release; after a
    /// `--type` or outline request that answered from the generation it
    /// had, it does not. Observed where the service hands the ask to the
    /// release thread (`serve_connection`).
    #[test]
    fn constructs_references_and_loads_ask_for_a_release_and_others_do_not() {
        let directory = std::env::temp_dir().join(format!("tsp-{}-kinds", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir(&directory).unwrap();
        std::fs::write(
            directory.join("tsconfig.json"),
            r#"{ "compilerOptions": { "noLib": true } }"#,
        )
        .unwrap();
        // The global types a checker needs, which `noLib` leaves out.
        std::fs::write(
            directory.join("globals.d.ts"),
            "interface Array<T> {}\ninterface Boolean {}\ninterface CallableFunction {}\ninterface Function {}\ninterface IArguments {}\ninterface NewableFunction {}\ninterface Number {}\ninterface Object {}\ninterface RegExp {}\ninterface String {}\n",
        )
        .unwrap();
        let source = directory.join("a.ts");
        std::fs::write(
            &source,
            "interface Shape { a: number }\nconst small: Shape = { a: 1 };\nexport {};\n",
        )
        .unwrap();
        let config = directory.join("tsconfig.json");
        let endpoint = Endpoint::in_directory(&config, directory.clone()).unwrap();
        let mut session = ProjectSession::new(&config).unwrap();
        let environment = Environment::read().unwrap();
        let service = Serving {
            identity: &endpoint.identity,
            environment: &environment,
            started: 0,
            last_request: Instant::now(),
        };
        let at = || typescript_parser::types::TypeQuery::Name {
            name: "Shape".into(),
            file: None,
        };
        let outline = || ProjectRequest::Outline {
            file: source.clone(),
        };
        let constructs = || {
            ProjectRequest::Constructs(typescript_parser::constructs::ConstructsRequest::new(at()))
        };
        let type_query = || ProjectRequest::Type(typescript_parser::types::TypeRequest::new(at()));
        let library_references = || {
            ProjectRequest::References(typescript_parser::references::ReferenceQuery::Name {
                name: "Shape.a".into(),
                file: None,
            })
        };
        let references = || {
            ProjectRequest::ReferenceSearch(typescript_parser::references::ReferenceRequest {
                query: typescript_parser::references::ReferenceQuery::Name {
                    name: "Shape.a".into(),
                    file: None,
                },
                filters: Default::default(),
            })
        };
        let several = |question| {
            let shape = typescript_parser::selections::Choice::Site(
                typescript_parser::selections::Site::Name {
                    name: "Shape".into(),
                    file: None,
                },
            );
            ProjectRequest::Selections(SelectionsRequest {
                question,
                selections: vec![shape.clone(), shape],
                once: false,
            })
        };
        let mut asked = Vec::new();
        for (name, request, edit) in [
            ("first load", outline(), false),
            ("outline", outline(), false),
            ("type", type_query(), false),
            ("constructs", constructs(), false),
            ("outline after constructs", outline(), false),
            ("references", references(), false),
            ("type after references", type_query(), false),
            ("library references", library_references(), false),
            (
                "references of several",
                several(Question::References(Default::default())),
                false,
            ),
            (
                "several shown",
                several(Question::Show(Default::default())),
                false,
            ),
            ("refresh", type_query(), true),
            ("type after refresh", type_query(), false),
        ] {
            if edit {
                std::fs::write(&source, "interface Shape { a: number; b?: string }\nconst small: Shape = { a: 1 };\nexport {};\n").unwrap();
            }
            let (client, server) = UnixStream::pair().unwrap();
            let mut line = serde_json::to_vec(&Request {
                identity: Identity {
                    config: endpoint.identity.config.clone(),
                    build: endpoint.identity.build.clone(),
                },
                action: Action::Query(request),
            })
            .unwrap();
            line.push(b'\n');
            (&client).write_all(&line).unwrap();
            let after = std::cell::Cell::new(None);
            let release = |answered: Answered| after.set(Some(answered));
            assert!(matches!(
                serve_connection(server, &service, &mut session, &release),
                Ok(Handled::Served)
            ));
            let mut received = Vec::new();
            (&client).read_to_end(&mut received).unwrap();
            let answer: Response = serde_json::from_slice(&received).unwrap();
            assert!(
                matches!(answer, Response::Query(Ok(_))),
                "{name}: {}",
                String::from_utf8_lossy(&received)
            );
            asked.push((name, after.get().unwrap()));
        }
        std::fs::remove_dir_all(&directory).unwrap();
        assert_eq!(session.generation(), 2);
        assert_eq!(
            asked,
            [
                ("first load", Answered::Release),
                ("outline", Answered::Rest),
                ("type", Answered::Rest),
                ("constructs", Answered::Release),
                ("outline after constructs", Answered::Rest),
                ("references", Answered::Release),
                ("type after references", Answered::Rest),
                ("library references", Answered::Release),
                ("references of several", Answered::Release),
                ("several shown", Answered::Rest),
                ("refresh", Answered::Release),
                ("type after refresh", Answered::Rest),
            ]
        );
    }

    /// A query waits as its client's environment asks, through the same
    /// path `execute` takes (`query`): with the seam of a 1 s floor and a
    /// 200 ms margin, a service on the endpoint's socket that answers
    /// 1400 ms after the request, past the floor, is read under a 1500 ms
    /// deadline, and is a `transport.timeout` under a 500 ms one.
    #[test]
    fn a_query_waits_as_its_environment_asks() {
        use std::os::unix::fs::PermissionsExt as _;
        let failure = || {
            crate::process_limits::Failure::Deadline.into_error(
                &Limits {
                    max_memory_mb: 1,
                    query_timeout_ms: 1500,
                },
                Context::Service,
            )
        };
        for (deadline, answered) in [(1500, true), (500, false)] {
            let (mut endpoint, directory) = endpoint(&format!("query-{deadline}"));
            std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(0o700)).unwrap();
            endpoint.wait = Wait {
                floor: Duration::from_secs(1),
                margin: Duration::from_millis(200),
                // Each wait is made of several socket timeouts.
                piece: Duration::from_millis(150),
            };
            let listener = UnixListener::bind(&endpoint.socket).unwrap();
            let response = Response::Query(Err(failure()));
            let service = std::thread::spawn(move || {
                let (server, _) = listener.accept().unwrap();
                let mut line = Vec::new();
                BufReader::new(&server)
                    .read_until(b'\n', &mut line)
                    .unwrap();
                std::thread::sleep(Duration::from_millis(1400));
                drop(serde_json::to_writer(&server, &response));
            });
            let environment = Environment::with_limits(Limits {
                max_memory_mb: 1,
                query_timeout_ms: deadline,
            });
            let answer = query(
                &endpoint,
                &environment,
                ProjectRequest::Outline {
                    file: PathBuf::from("/project/a.ts"),
                },
            );
            service.join().unwrap();
            std::fs::remove_dir_all(&directory).unwrap();
            match answer {
                Err(Error::Analysis(error)) if answered => assert_eq!(error, failure()),
                Err(Error::Unanswered(timeout)) if !answered => assert_eq!(
                    timeout.text(),
                    "transport.timeout: Project service did not answer within 1000 ms"
                ),
                Ok(_) => panic!("{deadline} ms: an answer"),
                Err(Error::Analysis(error)) => panic!("{deadline} ms: {error:?}"),
                Err(Error::Unanswered(failure)) => panic!("{deadline} ms: {}", failure.text()),
            }
        }
    }

    /// A second service of a project already served starts nothing: it
    /// finds the lease held before it starts its release thread, so it
    /// cannot fail there. With the lease free, a release thread that cannot
    /// start is a startup failure.
    #[test]
    fn a_service_whose_project_is_served_starts_nothing() {
        let (endpoint, directory) = endpoint("lease");
        let cannot = || -> io::Result<Releaser> { Err(io::Error::other("no thread")) };
        let held = lease::Lease::acquire(&endpoint.lock).unwrap().unwrap();
        assert!(matches!(
            endpoint.listen(Path::new("/project/tsconfig.json"), cannot),
            Ok(None)
        ));
        drop(held);
        match endpoint.listen(Path::new("/project/tsconfig.json"), cannot) {
            Err(failure) => assert_eq!(
                failure.text(),
                "transport.startup: Project service cannot start releasing memory: no thread"
            ),
            Ok(_) => panic!("started without a release thread"),
        }
        std::fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn seconds_name_each_unit_that_is_not_zero() {
        for (total, text) in [
            (0, "0s"),
            (1, "1s"),
            (59, "59s"),
            (60, "1m"),
            (432, "7m12s"),
            (600, "10m"),
            (3600, "1h"),
            (3601, "1h1s"),
            (3661, "1h1m1s"),
            (90_000, "25h"),
        ] {
            assert_eq!(seconds(total), text, "{total}");
        }
        assert_eq!(unix_seconds(SystemTime::UNIX_EPOCH), 0);
        assert_eq!(
            unix_seconds(SystemTime::UNIX_EPOCH - Duration::from_secs(5)),
            -5
        );
    }

    /// A runtime directory that is not Unicode cannot be named in a command:
    /// its failure says the remedy instead of giving it as `next`.
    #[test]
    fn a_directory_that_is_not_unicode_is_never_rendered_into_a_command() {
        use std::os::unix::ffi::OsStrExt;
        let (endpoint, directory) = endpoint("open");
        std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(0o755)).unwrap();
        let metadata = std::fs::symlink_metadata(&directory).unwrap();
        std::fs::remove_dir_all(&directory).unwrap();
        let unnamed = Endpoint::in_directory(
            &endpoint.identity.config,
            PathBuf::from(std::ffi::OsStr::from_bytes(b"/tmp/tsparse-\xff")),
        )
        .unwrap();
        let failure = require_private(&unnamed.directory, &metadata).unwrap_err();
        assert_eq!(
            failure.text(),
            "transport.directory: Project service directory must be a private directory owned by this user with mode 0700: /tmp/tsparse-\u{FFFD}\n  why: any process that can open the socket can run queries as you\n  next: give the runtime directory mode 0700"
        );
        assert_eq!(
            require_private(&endpoint.directory, &metadata)
                .unwrap_err()
                .error()["next"],
            serde_json::json!({"argv": ["chmod", "700", endpoint.directory.to_str().unwrap()]})
        );
    }
}

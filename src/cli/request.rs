//! The one parsed-request boundary: command-line arguments become one
//! executable request or a usage error. Handlers never re-decide which
//! flag combinations make sense. The vocabulary (which flags exist, how
//! they are spelled, which take a value, and which operations accept them)
//! is `super::registry`'s; this module decides which combinations of
//! accepted flags form a valid request.

use super::Failure;
use super::delivery::{Display, ExcerptOptions, Format, Limit, Read, Route};
use super::editing;
use super::failure::Code;
use super::navigation::{Depth, Layout};
use super::outlines;
use super::registry::{
    self, FlagId, Kind, Operation, OperationId, Pretty, Repeat, RepeatedValue, TYPE_CHARS,
};
use super::search_line;
use super::selector::{self, Refused, Selection, Unlocated};
use std::collections::HashSet;
use std::ffi::OsString;
use std::path::PathBuf;
use typescript_parser::call_paths::CallPathsRequest;
use typescript_parser::constructs::{ConstructsFilters, ConstructsRequest};
use typescript_parser::editing::Operation as EditOperation;
use typescript_parser::file_class::FileClass;
use typescript_parser::navigation::{
    self, LineFilter, NameFilter, NameSelector, Needle, Selector, ShowQuery, ShowRequest,
};
use typescript_parser::project::ProjectRequest;
use typescript_parser::references::ReferenceFilters;
use typescript_parser::selections::{Choice, Question, Site};
use typescript_parser::source::SourcePosition;
use typescript_parser::types::{TypeQuery, TypeRequest};

pub(crate) enum Request {
    Help(Help),
    Version,
    Parse(Parse),
    Service(Service),
    Doctor(Doctor),
    Query(Query),
    Edit(EditCommand),
}

/// A request that is not valid: its usage failure, and how that failure is
/// delivered, which is read from the arguments before anything is
/// validated (design, step 3: "Knowing that JSON was wanted").
pub(crate) struct Invalid {
    pub(crate) failure: Failure,
    pub(crate) route: Route<'static>,
}

/// A request for help, which reads nothing but the registry.
pub(crate) struct Help {
    /// The one operation the other flags name, whose entry is printed;
    /// `None`, for the index, when they name none or several.
    pub(crate) operation: Option<&'static Operation>,
    pub(crate) format: Format,
    /// Indent the document of `--json`.
    pub(crate) pretty: bool,
}

/// An editing command and how its outcomes are delivered.
pub(crate) struct EditCommand {
    pub(crate) action: EditAction,
    pub(crate) format: Format,
    /// Indent the document of `--json`.
    pub(crate) pretty: bool,
    pub(crate) output: Option<String>,
    /// What a preview and an unselected edit display of their lists.
    pub(crate) display: Display,
}

pub(crate) enum EditAction {
    /// Prepare and preview a batch, in named files or a project (its
    /// configuration as spelled, and whether to answer directly), and
    /// optionally save it as a plan.
    Prepare {
        source: EditSource,
        project: Option<(String, bool)>,
        plan: Option<PathBuf>,
    },
    Patch {
        project: Option<String>,
        input: PathBuf,
        plan: Option<PathBuf>,
    },
    /// Apply a saved plan.
    Apply { plan: PathBuf },
}

/// Where a prepare command's edits come from.
pub(crate) enum EditSource {
    /// One edit on the command line, its fragment read from a file or `-`.
    One {
        operation: EditOperation,
        target: ShowQuery,
        from: PathBuf,
    },
    /// A batch file.
    Batch(PathBuf),
}

/// The syntax of one file, or of stdin when `file` is `None` or `-`: its AST,
/// or with `check` whether it parses.
pub(crate) struct Parse {
    pub(crate) file: Option<String>,
    pub(crate) pretty: bool,
    pub(crate) jsx: bool,
    pub(crate) check: bool,
    pub(crate) output: Option<String>,
}

pub(crate) struct Service {
    pub(crate) action: ServiceAction,
    pub(crate) project: String,
    /// Status's form: text, or its document with `--json`.
    pub(crate) format: Format,
    pub(crate) pretty: bool,
    pub(crate) output: Option<String>,
}

/// A request for the doctor's report, of one project's configuration and
/// service when `project` names it.
pub(crate) struct Doctor {
    pub(crate) project: Option<String>,
    pub(crate) load: bool,
    pub(crate) format: Format,
    /// Indent the document of `--json`.
    pub(crate) pretty: bool,
}

pub(crate) enum ServiceAction {
    Status,
    Stop,
    Serve,
}

/// No signs, whitespace or values beyond the platform's integer range.
fn decimal(text: &str) -> Result<usize, ()> {
    if !text.bytes().all(|c| c.is_ascii_digit()) {
        return Err(());
    }
    text.parse().map_err(|_| ())
}

/// An analysis query and how its outcomes are delivered.
pub(crate) struct Query {
    pub(crate) target: Target,
    pub(crate) format: Format,
    /// Indent documents: with `--json`, and a reference answer's, which
    /// `--pretty` alone selects in place of its text.
    pub(crate) pretty: bool,
    pub(crate) output: Option<String>,
    /// What the answer displays of the lists it bounds.
    pub(crate) display: Display,
}

/// What answers a query.
pub(crate) enum Target {
    /// Navigation of one named file alone, always in this process.
    File {
        file: PathBuf,
        operation: FileOperation,
    },
    /// A request on a configured project, answered by the project's
    /// service, or in this process when `direct` or where there is no
    /// service. The configuration keeps the request's spelling.
    Project {
        config: String,
        request: ProjectRequest,
        direct: bool,
    },
    /// The selections of operands that no one request above asks for:
    /// several, or a whole file or a line.
    Selections(Selections),
    /// The outlines of files and directories, whose rows are one list.
    Outlines(Outlines),
    /// What the lines of a search on stdin name.
    Search(Search),
    /// Whether the names in changed files still resolve.
    Names(Names),
}

/// A check of names.
pub(crate) struct Names {
    /// The configuration as spelled.
    pub(crate) config: String,
    pub(crate) direct: bool,
    /// The changed files as spelled; without any, git says which they are.
    pub(crate) files: Vec<String>,
}

/// A search on stdin, and what its reader wants of it.
pub(crate) struct Search {
    /// The configuration as spelled, and whether it is answered directly;
    /// `None` in file mode.
    pub(crate) project: Option<(String, bool)>,
    pub(crate) wanted: Wanted,
}

pub(crate) enum Wanted {
    /// The declarations around the hits: these of their lines, which `by`
    /// asks for unless all are wanted.
    Source {
        lines: LineFilter,
        by: Option<FlagId>,
    },
    /// The outline of each file that a line names, without tests and stories
    /// where `no_tests` says so.
    Outlines { no_tests: bool },
    /// Who uses the name at each hit, or the declaration around it: where, or
    /// with `Question::Uses` how often.
    References(Question),
}

impl Wanted {
    pub(crate) fn operation(&self) -> &'static Operation {
        self.id().operation()
    }

    pub(crate) fn id(&self) -> OperationId {
        match self {
            Self::Source { .. } => OperationId::Show,
            Self::Outlines { .. } => OperationId::Outline,
            Self::References(_) => OperationId::References,
        }
    }
}

/// The files and directories whose rows a request asks for.
pub(crate) struct Outlines {
    /// The configuration as spelled, and whether it is answered directly;
    /// `None` in file mode.
    pub(crate) project: Option<(String, bool)>,
    /// Each as spelled. Which of them is a directory only the file system
    /// tells.
    pub(crate) operands: Vec<String>,
    /// A search named them, and the reader who sent it cannot know how many
    /// it named: one is shown as several are.
    pub(crate) searched: bool,
    /// Leave tests and stories out of the directories (`outlines::LeftOut`).
    pub(crate) no_tests: bool,
}

/// One question asked of each of several selections.
pub(crate) struct Selections {
    pub(crate) question: Question,
    /// The configuration as spelled, and whether it is answered directly;
    /// `None` in file mode.
    pub(crate) project: Option<(String, bool)>,
    pub(crate) asked: Vec<Asked>,
    /// The lines on stdin that name them; `None` for operands.
    pub(crate) lines: Option<Lines>,
}

/// What the lines of a search say beside what they select, as
/// `search_line::Search` does.
pub(crate) struct Lines {
    pub(crate) count: usize,
    pub(crate) skipped: usize,
    pub(crate) said: HashSet<usize>,
    pub(crate) unnamable: Vec<Vec<u8>>,
}

/// One selection of a request, and what the operation asks of it or why it
/// cannot.
pub(crate) struct Asked {
    pub(crate) label: String,
    pub(crate) choice: Result<Choice, Failure>,
}

pub(crate) enum FileOperation {
    Outline,
    /// The declaration a selector chooses, of which these lines are asked
    /// for.
    Show(Selector, LineFilter),
    /// The file operand holds selections, or is stdin for `-`.
    ShowBatch,
    /// The test view, which only file navigation answers.
    TestOutline,
}

impl Target {
    /// The configuration a project request names, as the request spelled
    /// it, for the commands an answer prints; `None` in file mode.
    pub(crate) fn project(&self) -> Option<&str> {
        match self {
            Self::File { .. } => None,
            Self::Project { config, .. } | Self::Names(Names { config, .. }) => Some(config),
            Self::Selections(Selections { project, .. })
            | Self::Outlines(Outlines { project, .. })
            | Self::Search(Search { project, .. }) => project.as_ref().map(|(config, _)| &**config),
        }
    }

    /// The operation's name in documents.
    pub(crate) fn operation(&self) -> &'static str {
        match self {
            Self::Search(search) => search.wanted.operation().name,
            Self::Names(_)
            | Self::Project {
                request: ProjectRequest::CheckNames(_),
                ..
            } => "check",
            Self::File {
                operation: FileOperation::Outline,
                ..
            }
            | Self::Project {
                request: ProjectRequest::Outline { .. },
                ..
            }
            | Self::Outlines(_) => "outline",
            Self::File {
                operation: FileOperation::TestOutline,
                ..
            } => "test-outline",
            Self::File {
                operation: FileOperation::ShowBatch,
                ..
            } => "show-batch",
            Self::File {
                operation: FileOperation::Show(..),
                ..
            }
            | Self::Project {
                request: ProjectRequest::Show(_),
                ..
            } => "show",
            Self::Project {
                request: ProjectRequest::References(_),
                ..
            }
            | Self::Project {
                request: ProjectRequest::ReferenceSearch(_),
                ..
            } => "references",
            Self::Project {
                request:
                    ProjectRequest::Edit(_)
                    | ProjectRequest::NamesBefore(_)
                    | ProjectRequest::NewNames(_),
                ..
            } => "edit",
            Self::Project {
                request: ProjectRequest::Type(_) | ProjectRequest::TypeTable(_),
                ..
            } => "type",
            Self::Project {
                request: ProjectRequest::Definition(_),
                ..
            } => "definition",
            Self::Project {
                request: ProjectRequest::Constructs(_),
                ..
            } => "constructs",
            Self::Project {
                request: ProjectRequest::CheckLoad,
                ..
            } => "doctor",
            Self::Project {
                request: ProjectRequest::CallPaths(_),
                ..
            } => "call-paths",
            Self::Selections(Selections {
                question: Question::Show(_),
                ..
            }) => "show",
            Self::Selections(Selections {
                question: Question::References(_) | Question::Uses(_),
                ..
            }) => "references",
            Self::Selections(Selections {
                question: Question::Definition,
                ..
            }) => "definition",
            Self::Selections(Selections {
                question: Question::Type { .. } | Question::TypeTable { .. },
                ..
            }) => "type",
            Self::Project {
                request: ProjectRequest::Selections(_) | ProjectRequest::Uses(_),
                ..
            } => unreachable!("cli::selections asks for several selections"),
            Self::Project {
                request: ProjectRequest::Files(_),
                ..
            } => unreachable!("cli::outlines asks for files"),
            Self::Project {
                request: ProjectRequest::ValueFlow(_),
                ..
            } => "value-flow",
        }
    }
}

/// Every registered flag given, before validation.
#[derive(Default)]
struct Flags {
    /// Each flag in argument order, with its value when it takes one; a
    /// value is absent only beside the usage error that refuses the request.
    given: Vec<(FlagId, Option<String>)>,
    files: Vec<String>,
    /// Every argument as given, in order, with what it was read as, for the
    /// command that repeats the request (`Flags::display`).
    args: Vec<(String, Read)>,
}

impl Flags {
    fn has(&self, flag: FlagId) -> bool {
        self.given.iter().any(|&(given, _)| given == flag)
    }

    /// Whether the request leaves out the files of `class`.
    fn leaves_out(&self, class: FileClass) -> bool {
        self.has(FlagId::NoTests) && FileClass::NO_TESTS.contains(&class)
    }

    /// The last value given for `flag`: the only one wherever the operation
    /// rejects a repeat.
    fn value(&self, flag: FlagId) -> Option<String> {
        self.given
            .iter()
            .rev()
            .find(|&&(given, _)| given == flag)
            .and_then(|(_, value)| value.clone())
    }

    fn format(&self) -> Format {
        if self.has(FlagId::Json) {
            Format::Json
        } else {
            Format::Text
        }
    }

    /// The operations the flags given name, each once, with the first flag
    /// that selects it, in argument order.
    fn named(&self) -> Vec<(FlagId, &'static Operation)> {
        let mut named: Vec<(FlagId, &Operation)> = Vec::new();
        for &(flag, _) in &self.given {
            if let Some(operation) = registry::selected_by(flag) {
                if named.iter().all(|(_, earlier)| earlier.id != operation.id) {
                    named.push((flag, operation));
                }
            }
        }
        named
    }

    /// The one operation the flags run: the one they name, however
    /// repeated. No operation takes another's flag (`super::registry`), so
    /// flags that name several form no request. No operation flag runs
    /// parse mode.
    fn operation(&self) -> Result<&'static Operation, Failure> {
        match self.named()[..] {
            [] => Ok(OperationId::Parse.operation()),
            [(_, operation)] => Ok(operation),
            ref named @ [_, _, ..] => Err(Failure::new(
                Code::Operation,
                format!(
                    "Choose one operation: {}",
                    list(named.iter().map(|&(flag, _)| flag))
                ),
            )),
        }
    }

    /// The operation whose help a request for help prints: the one its
    /// flags name, however repeated; with none or several the index
    /// answers (decisions.md, step 2).
    fn help(&self) -> Option<&'static Operation> {
        match self.named()[..] {
            [(_, operation)] => Some(operation),
            [] | [_, _, ..] => None,
        }
    }

    /// How a usage failure of the request these flags were meant to form
    /// is delivered, read before anything is validated: with `--json` in a
    /// flag position, as a document naming the one operation the flags
    /// name. A failure that is about `--json` itself is text whatever this
    /// says ([`Refusal::Text`]).
    fn refusal(&self) -> Route<'static> {
        if !self.has(FlagId::Json) {
            return Route::TEXT;
        }
        let (operation, fields) = match self.help() {
            None => (None, &[][..]),
            Some(operation) => match editing::documents(operation.id) {
                Some(documents) => (Some(documents.operation), documents.fields),
                None => (Some(operation.name), &[][..]),
            },
        };
        Route {
            format: Format::Json,
            pretty: self.has(FlagId::Pretty),
            output: None,
            new_file: false,
            operation,
            fields,
        }
    }

    /// A flag the operation does not accept is out of its scope, and the
    /// error lists every operation that accepts it. When that flag is
    /// `--json`, the operation has no document, so the error is text.
    fn check_scope(&self, operation: &Operation) -> Result<(), Refusal> {
        let is_of_project = self.has(FlagId::Project);
        let is_of_other_form = |flag| {
            let only = operation.only_with_project(flag);
            only.is_some_and(|with_project| with_project != is_of_project)
        };
        match self
            .given
            .iter()
            .find(|&&(flag, _)| !operation.accepts(flag) || is_of_other_form(flag))
        {
            Some(&(flag, _)) => {
                let message = match operation.only_with_project(flag) {
                    Some(true) if operation.accepts(flag) => {
                        format!(
                            "{flag} applies to {operation} only with {}",
                            FlagId::Project
                        )
                    }
                    Some(false) if operation.accepts(flag) => {
                        format!(
                            "{flag} applies to {operation} only without {}",
                            FlagId::Project
                        )
                    }
                    Some(_) | None => {
                        format!("{flag} applies to: {}", list(registry::accepting(flag)))
                    }
                };
                let failure = Failure::new(Code::FlagScope, message);
                Err(match flag {
                    FlagId::Json => Refusal::Text(failure),
                    _ => Refusal::Routed(failure),
                })
            }
            None => Ok(()),
        }
    }

    /// What `flag`, one of those that bound a list, asks for. `--all` lifts
    /// each bound that the request does not give.
    fn limit(&self, flag: FlagId) -> Result<Limit, Failure> {
        match self.value(flag).as_deref() {
            None if self.has(FlagId::All) => Ok(Limit::All),
            None => Ok(Limit::Default),
            Some("all") => Ok(Limit::All),
            Some(text) => match decimal(text) {
                Ok(bound) if bound > 0 => Ok(Limit::At(bound)),
                Ok(_) | Err(()) => Err(Failure::new(
                    Code::InvalidValue,
                    format!("{flag} expects a positive number or all, got {text}"),
                )),
            },
        }
    }

    /// What `--match` asks for, in the rows or the lines that it reads.
    fn needle(&self) -> Result<Option<Needle>, Failure> {
        self.value(FlagId::Match)
            .map(|text| {
                Needle::parse(&text).ok_or_else(|| {
                    Failure::new(
                        Code::InvalidValue,
                        "--match expects one or more nonempty single-line literals, separated by |; write \\| for a literal bar",
                    )
                })
            })
            .transpose()
    }

    /// What the rows of an outline show. A search for text reads every
    /// level unless the request names some.
    fn layout(&self) -> Result<Layout, Failure> {
        let needle = self.needle()?;
        let every_name = self.has(FlagId::All);
        let depth = match self.value(FlagId::Depth).as_deref() {
            None if every_name || needle.is_some() => Depth::All,
            None => Depth::default(),
            Some("all") => Depth::All,
            Some(text) => match text.parse::<usize>() {
                // No level inside the file's own declarations is the first
                // level, where an outline starts.
                Ok(levels) => Depth::Levels(levels.max(1)),
                Err(_) => {
                    return Err(Failure::new(
                        Code::InvalidValue,
                        format!("--depth expects a number of levels or all, got {text}"),
                    ));
                }
            },
        };
        Ok(Layout {
            depth,
            needle,
            every_name,
            // A row says its commit before the name of its file.
            with_file: self.has(FlagId::WithFilename)
                || self.files.len() > 1
                || self.has(FlagId::Rev),
            jsonl: self.has(FlagId::Jsonl),
        })
    }

    fn excerpt(&self) -> Result<Option<Box<ExcerptOptions>>, Failure> {
        let compact = self.has(FlagId::Compact);
        let needle = self.needle()?;
        let lines = self.value(FlagId::Lines);
        let context = self.value(FlagId::Context);
        if context.is_some() && needle.is_none() {
            return Err(Failure::new(Code::FlagScope, "--context requires --match"));
        }
        if !compact && needle.is_none() && lines.is_none() {
            return Ok(None);
        }
        let context = match context {
            None => 0,
            Some(text) => decimal(&text).map_err(|()| {
                Failure::new(
                    Code::InvalidValue,
                    "--context expects a nonnegative integer",
                )
            })?,
        };
        let mut ranges = Vec::new();
        if let Some(lines) = lines {
            for part in lines.split(',') {
                let (start, end) = part.split_once('-').unwrap_or((part, part));
                match (decimal(start), decimal(end)) {
                    (Ok(a), Ok(b)) if a > 0 && a <= b => ranges.push((a, b)),
                    _ => {
                        return Err(Failure::new(
                            Code::InvalidValue,
                            "--lines expects positive file lines or ascending ranges, e.g. 1-3,8,20-25",
                        ));
                    }
                }
            }
            ranges.sort_unstable();
        }
        Ok(Some(Box::new(ExcerptOptions {
            lines: LineFilter {
                ranges,
                needle,
                context,
                uses: self.has(FlagId::Uses),
            },
            compact,
        })))
    }

    /// The lines a show asks for, which the library needs to know what its
    /// reader would be shown (`Display::excerpt` lays them out), and whether
    /// it asks what they use.
    fn lines(&self) -> Result<LineFilter, Failure> {
        let every = LineFilter {
            uses: self.has(FlagId::Uses),
            ..LineFilter::default()
        };
        Ok(self.excerpt()?.map_or(every, |excerpt| excerpt.lines))
    }

    /// Keep the original arguments and their parsed roles so a cut can
    /// expand just the affected limits. Omit the transport for direct/service
    /// parity, and never ask an edit to recreate its plan or output file.
    fn display(&self, operation: &'static Operation, edits: bool) -> Result<Display, Failure> {
        let limit = self.limit(FlagId::Limit)?;
        let dropped: &[FlagId] = if edits {
            &[FlagId::Direct, FlagId::Plan, FlagId::Output]
        } else {
            &[FlagId::Direct]
        };
        let mut display = Display::new(
            operation,
            limit,
            self.has(FlagId::Output),
            vec!["tsparse".into()],
        );
        for (arg, read) in &self.args {
            match *read {
                Read::Flag(flag) | Read::Value(flag) if dropped.contains(&flag) => {}
                read => display.argument(arg, read),
            }
        }
        match operation.id {
            OperationId::Outline => {
                display.literal_limit = self.limit(FlagId::LiteralLimit)?;
                display.layout = self.layout()?;
            }
            OperationId::Show => {
                display.excerpt = self.excerpt()?;
                // For the rows of a whole file among its selections.
                display.literal_limit = self.limit(FlagId::LiteralLimit)?;
                display.layout.every_name = self.has(FlagId::All);
            }
            OperationId::References | OperationId::Check => {
                display.layout.jsonl = self.has(FlagId::Jsonl);
            }
            _ => {}
        }
        Ok(display)
    }

    /// A flag given again: a switch stays on, a value follows the
    /// operation's policy, and a flag given once is refused. The message
    /// names the operation unless the flag is the operation's own.
    fn check_repeats(&self, operation: &Operation) -> Result<(), Failure> {
        for (index, &(flag, _)) in self.given.iter().enumerate() {
            let refused = match flag.flag().repeat {
                Repeat::Redundant => false,
                Repeat::PerOperation => operation.repeat == RepeatedValue::Reject,
                Repeat::Reject => true,
            };
            if refused
                && self.given[..index]
                    .iter()
                    .any(|&(earlier, _)| earlier == flag)
            {
                return Err(Failure::new(
                    Code::RepeatedFlag,
                    if operation.flag == Some(flag) {
                        format!("{flag} may be given at most once")
                    } else {
                        format!("{operation} takes {flag} at most once")
                    },
                ));
            }
        }
        Ok(())
    }
}

/// `items` as a message lists them.
fn list(items: impl IntoIterator<Item = impl std::fmt::Display>) -> String {
    items
        .into_iter()
        .map(|item| item.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

/// The request `args` (without the program name) describe, or a usage error.
///
/// Help in a flag position or in place of an operation's own operand
/// wins over every usage error. The operation the other flags
/// name selects its help, so the whole list is read before any error is
/// reported. An argument that is not Unicode refuses every other request,
/// always as text. `--version` wins over every other error after it.
pub(crate) fn parse(mut args: impl Iterator<Item = OsString>) -> Result<Request, Invalid> {
    // For ordinary requests, even a flag spelling can name the plan or
    // batch. For help, operations take no input, so keep any flag that
    // would occupy that position. Ordinary option values stay values.
    let mut help_flags = Vec::new();
    let mut flags = Flags::default();
    // Requests name files exactly, so the first argument that is not
    // Unicode is a usage error wherever it stands; only the message shows
    // its lossy form.
    let mut unicode = None;
    // The first other usage error in reading the arguments.
    let mut error = None;
    let mut help = false;
    let mut version = false;
    while let Some(arg) = args.next() {
        // As an operand, an argument that is not Unicode takes no flag
        // position.
        let arg = match arg.into_string() {
            Ok(arg) => arg,
            Err(arg) => {
                unicode.get_or_insert_with(|| not_unicode(&arg));
                continue;
            }
        };
        // `-` alone is stdin; any other argument beginning with `-` where a
        // flag may stand (not a flag's value) must be a registered flag.
        if arg == "-" || !arg.starts_with('-') {
            flags.args.push((arg.clone(), Read::Operand));
            flags.files.push(arg);
            continue;
        }
        let Some(flag) = registry::flag(&arg) else {
            error.get_or_insert_with(|| unknown_option(&arg));
            continue;
        };
        match flag.id {
            FlagId::Help => help = true,
            FlagId::Version => version |= error.is_none(),
            _ => {
                flags.args.push((arg.clone(), Read::Flag(flag.id)));
                // A value that is missing or not Unicode is recorded as
                // absent; the error it raised refuses the request unless
                // it asks for help, which reads no value.
                let value = match flag.kind {
                    Kind::Boolean => None,
                    Kind::Value(_) => match args.next().map(OsString::into_string) {
                        Some(Ok(value)) => {
                            if registry::selected_by(flag.id).is_some()
                                && let Some(option) = registry::flag(&value)
                            {
                                help |= option.id == FlagId::Help;
                                help_flags.push((option.id, None));
                            }
                            flags.args.push((value.clone(), Read::Value(flag.id)));
                            Some(value)
                        }
                        Some(Err(value)) => {
                            unicode.get_or_insert_with(|| not_unicode(&value));
                            None
                        }
                        None => {
                            error.get_or_insert_with(|| {
                                Failure::new(Code::MissingValue, format!("Missing value for {arg}"))
                            });
                            None
                        }
                    },
                };
                flags.given.push((flag.id, value));
            }
        }
    }
    if help {
        flags.given.extend(help_flags);
        return Ok(Request::Help(Help {
            operation: flags.help(),
            format: flags.format(),
            pretty: flags.has(FlagId::Pretty),
        }));
    }
    if let Some(unicode) = unicode {
        return Err(Invalid {
            failure: unicode,
            route: Route::TEXT,
        });
    }
    if version {
        return Ok(Request::Version);
    }
    let route = flags.refusal();
    let invalid = |refusal| match refusal {
        Refusal::Routed(failure) => Invalid { failure, route },
        Refusal::Text(failure) => Invalid {
            failure,
            route: Route::TEXT,
        },
    };
    if let Some(error) = error {
        return Err(invalid(Refusal::Routed(error)));
    }
    validate(flags).map_err(invalid)
}

/// A usage failure found in validating the flags, by how it is delivered.
enum Refusal {
    /// As the arguments ask, which `Flags::refusal` reads.
    Routed(Failure),
    /// As text, being about `--json` itself: the operation that refuses it
    /// has no document (design, step 3).
    Text(Failure),
}

impl From<Failure> for Refusal {
    fn from(failure: Failure) -> Self {
        Self::Routed(failure)
    }
}

/// The request the flags read from the arguments form, or its usage
/// failure.
fn validate(flags: Flags) -> Result<Request, Refusal> {
    let operation = flags.operation()?;
    if flags.files.len() > 1 && !operation.takes_selectors() && !operation.takes_files() {
        if operation.names_a_file() {
            no_selector(operation, &flags)?;
        }
        return Err(one_input().into());
    }
    refuse_selection(operation, &flags)?;
    flags.check_scope(operation)?;
    flags.check_repeats(operation)?;
    let is_syntax = matches!(operation.id, OperationId::Parse | OperationId::Check)
        && !flags.has(FlagId::Project);
    if operation.pretty == Some(Pretty::WithJson)
        && !is_syntax
        && flags.has(FlagId::Pretty)
        && !flags.has(FlagId::Json)
    {
        return Err(Failure::new(
            Code::FlagScope,
            format!(
                "{} applies to {operation} only with {}",
                FlagId::Pretty,
                FlagId::Json
            ),
        )
        .into());
    }
    let request = match operation.id {
        OperationId::Parse => Ok(syntax(flags)),
        OperationId::Check => check(operation, flags),
        OperationId::Outline => outline(operation, flags),
        OperationId::TestOutline | OperationId::ShowBatch => file_query(operation, flags),
        OperationId::Show => show(operation, flags),
        OperationId::Type => type_query(operation, flags),
        OperationId::References => references(operation, flags),
        OperationId::Definition => definition(operation, flags),
        OperationId::Constructs => constructs(operation, flags),
        OperationId::CallPaths => call_paths(operation, flags),
        OperationId::ValueFlow => value_flow(operation, flags),
        OperationId::ReplaceBody => edit(operation, EditOperation::ReplaceBody, flags),
        OperationId::InsertAfter => edit(operation, EditOperation::InsertAfter, flags),
        OperationId::EditBatch => batch(operation, flags),
        OperationId::ApplyPatch => edit_command(
            operation,
            &flags,
            EditAction::Patch {
                project: flags.value(FlagId::Project),
                input: flags.value(FlagId::ApplyPatch).expect("patch input").into(),
                plan: flags.value(FlagId::Plan).map(PathBuf::from),
            },
        ),
        OperationId::Apply => apply(operation, flags),
        OperationId::ReferencesStatus => service(operation, ServiceAction::Status, flags),
        OperationId::ReferencesStop => service(operation, ServiceAction::Stop, flags),
        OperationId::ReferencesServe => service(operation, ServiceAction::Serve, flags),
        OperationId::Doctor => doctor(operation, flags),
    };
    request.map_err(Refusal::from)
}

/// An argument that is not Unicode, shown in its lossy form.
fn not_unicode(arg: &OsString) -> Failure {
    Failure::new(
        Code::NotUnicode,
        format!("Arguments must be Unicode: {}", arg.to_string_lossy()),
    )
}

/// An argument written as an option that names no registered flag, with
/// the nearest registered name when one is close, pointing back into help.
fn unknown_option(arg: &str) -> Failure {
    let message = match registry::nearest(arg) {
        Some(flag) => format!(
            "Unknown option: {arg}; did you mean {}? See tsparse {}",
            flag.id,
            FlagId::Help
        ),
        None => format!("Unknown option: {arg}. See tsparse {}", FlagId::Help),
    };
    Failure::new(Code::UnknownOption, message)
}

/// A plan and a batch file name their own targets, so `--apply` and
/// `--edit-batch` refuse a selection on the command line with that reason
/// before any flag is reported out of scope.
fn refuse_selection(operation: &Operation, flags: &Flags) -> Result<(), Failure> {
    let selection = flags.has(FlagId::At) || flags.has(FlagId::Name) || !flags.files.is_empty();
    if operation.id == OperationId::Apply && (selection || flags.has(FlagId::Project)) {
        return Err(Failure::new(
            Code::Selection,
            format!(
                "{operation} takes only the plan: it applies the recorded files and edits without selecting them again"
            ),
        ));
    }
    if operation.id == OperationId::ApplyPatch && selection {
        return Err(Failure::new(
            Code::Selection,
            format!("{operation} takes its targets from the patch"),
        ));
    }
    if operation.id == OperationId::EditBatch && (selection || flags.has(FlagId::From)) {
        return Err(Failure::new(
            Code::Selection,
            format!("{operation} names every edit's target and fragment in the batch file"),
        ));
    }
    Ok(())
}

/// The names of a project, or without `--project` the syntax of one file.
fn check(operation: &'static Operation, flags: Flags) -> Result<Request, Failure> {
    let Some((config, direct)) = navigated_project(&flags)? else {
        return match flags.files[..] {
            [] | [_] => Ok(syntax(flags)),
            [_, _, ..] => Err(one_input()),
        };
    };
    if flags.files.iter().any(|file| file == "-") {
        return Err(not_stdin(operation, &flags));
    }
    no_selector(operation, &flags)?;
    if flags.has(FlagId::Json) && flags.has(FlagId::Jsonl) {
        return Err(Failure::new(
            Code::FlagScope,
            format!(
                "{} prints one row of JSON for each problem, and {} one document: give one of them",
                FlagId::Jsonl,
                FlagId::Json
            ),
        ));
    }
    let files = flags.files.clone();
    let names = Names {
        config,
        direct,
        files,
    };
    query(operation, &flags, Target::Names(names))
}

fn one_input() -> Failure {
    Failure::new(Code::Operands, "Expected one input file")
}

fn syntax(flags: Flags) -> Request {
    Request::Parse(Parse {
        pretty: flags.has(FlagId::Pretty),
        jsx: flags.has(FlagId::Tsx),
        check: flags.has(FlagId::Check),
        output: flags.value(FlagId::Output),
        file: flags.files.into_iter().next(),
    })
}

/// Type selection and bounded display options belong to this request boundary.
/// The evaluator receives one validated project request, in either transport.
fn type_query(operation: &'static Operation, flags: Flags) -> Result<Request, Failure> {
    let expand = flags.has(FlagId::Expand);
    let depth = match flags.value(FlagId::Depth) {
        Some(_) if !expand => {
            return Err(Failure::new(
                Code::FlagScope,
                format!(
                    "{} applies to {operation} only with {}",
                    FlagId::Depth,
                    FlagId::Expand
                ),
            ));
        }
        None => 1,
        Some(text) => match text.parse::<usize>() {
            Ok(depth) if !text.is_empty() && text.bytes().all(|c| c.is_ascii_digit()) => depth,
            _ => {
                return Err(Failure::new(
                    Code::InvalidValue,
                    format!("--depth expects an integer from 0 through 32, got {text}"),
                ));
            }
        },
    };
    // The depth is the request's, whatever each selection selects.
    TypeRequest {
        query: TypeQuery::Name {
            name: String::new(),
            file: None,
        },
        expand,
        depth,
    }
    .validate()
    .map_err(|error| Failure::new(Code::InvalidValue, error.message))?;
    // Without a depth, text is a table of the members, and a document the graph
    // of one edge, which has the same members.
    let table = expand && flags.value(FlagId::Depth).is_none() && !flags.has(FlagId::Json);
    // Whoever asks for every character of a type asks for all of it.
    let whole = flags
        .display(operation, false)?
        .cap(&TYPE_CHARS)
        .unbounded();
    let question = match table {
        true => Question::TypeTable { whole },
        false => Question::Type { expand, depth },
    };
    project_question(operation, question, flags)
}

/// `question` of each declaration a project request selects, by `--at` or
/// `--name` with at most one FILE, or by operands.
fn project_question(
    operation: &'static Operation,
    question: Question,
    flags: Flags,
) -> Result<Request, Failure> {
    let config = required_project(operation, &flags)?;
    let asked = match selecting(&flags) {
        [] => selected(operation, &flags)?
            .into_iter()
            .map(|selection| match &selection.choice {
                Choice::File(file) if !matches!(question, Question::Uses(_)) => {
                    Err(no_symbol(&question, &file.to_string_lossy()))
                }
                Choice::File(_) | Choice::Line { .. } | Choice::Row { .. } | Choice::Site(_) => {
                    Ok(asked(&question, &config, selection))
                }
            })
            .collect::<Result<Vec<_>, _>>()?,
        [_] => {
            let site = flagged(operation, &flags)?;
            let selection = Selection {
                label: selector::selecting(&site),
                choice: Choice::Site(site),
            };
            vec![asked(&question, &config, selection)]
        }
        _ => return Err(one_selection(operation)),
    };
    let direct = flags.has(FlagId::Direct);
    let several = |asked| {
        Target::Selections(Selections {
            question: question.clone(),
            project: Some((config.clone(), direct)),
            asked,
            lines: None,
        })
    };
    // One row is delivered as several are.
    if matches!(question, Question::Uses(_)) {
        return query(operation, &flags, several(asked));
    }
    let target = match one(asked)? {
        One::Site(site) => Target::Project {
            request: question.request(site),
            config,
            direct,
        },
        One::Several(asked) => several(asked),
    };
    query(operation, &flags, target)
}

/// What a list of selections asks for: one declaration, which is the same
/// request however it is selected, or more than one request can.
enum One {
    Site(Site),
    Several(Vec<Asked>),
}

/// `asked` as one request where it can be. The one selection an operation
/// cannot answer refuses the request; among several it is one failure.
fn one(mut asked: Vec<Asked>) -> Result<One, Failure> {
    if asked.len() == 1 {
        let Asked { label, choice } = asked.pop().expect("one selection");
        return Ok(match choice? {
            Choice::Site(site) => One::Site(site),
            choice @ (Choice::File(_) | Choice::Line { .. } | Choice::Row { .. }) => {
                One::Several(vec![Asked {
                    label,
                    choice: Ok(choice),
                }])
            }
        });
    }
    Ok(One::Several(asked))
}

/// `selection` as `question` asks it, or why it cannot: a definition
/// follows one identifier, however it is selected.
fn asked(question: &Question, config: &str, selection: Selection) -> Asked {
    let Selection { label, choice } = selection;
    let choice = match (question, choice) {
        (Question::Definition, Choice::Site(Site::Name { name, .. })) if name.contains('.') => {
            Err(dotted_definition(&name, config))
        }
        (_, choice) => Ok(choice),
    };
    Asked { label, choice }
}

/// A definition of a dotted name, which selects a member by containment and
/// which a definition does not follow. The refusal names the `--show` that
/// finds that member, in the whole project: the FILE of a definition is
/// where its name is used, and the member may be declared in another.
fn dotted_definition(name: &str, config: &str) -> Failure {
    let next = [
        "tsparse".into(),
        FlagId::Show.to_string(),
        FlagId::Project.to_string(),
        config.to_owned(),
        FlagId::Name.to_string(),
        name.to_owned(),
    ];
    Failure::new(
        Code::InvalidValue,
        format!(
            "{} {} takes one identifier, not {name}: a dotted name selects a member by containment, which {0} does not follow",
            FlagId::Definition,
            FlagId::Name,
        ),
    )
    .with_next(next.into())
}

/// The flags given that select in the FILE operand.
fn selecting(flags: &Flags) -> &'static [FlagId] {
    match (
        flags.has(FlagId::At),
        flags.has(FlagId::Name),
        flags.has(FlagId::TestPath),
    ) {
        (false, false, false) => &[],
        (true, false, false) => &[FlagId::At],
        (false, true, false) => &[FlagId::Name],
        (false, false, true) => &[FlagId::TestPath],
        _ => &[FlagId::At, FlagId::Name, FlagId::TestPath],
    }
}

/// The declaration `--at` or `--name` selects, with at most one FILE beside
/// it, in a project.
fn flagged(operation: &Operation, flags: &Flags) -> Result<Site, Failure> {
    let file = named_file(operation, flags)?;
    match (flags.value(FlagId::At), flags.value(FlagId::Name)) {
        (Some(at), None) => {
            let (file, position) = location(&at, file, &format!("{operation} {}", FlagId::At))?;
            // `-` is stdin, whether the operand or `--at` names it, and the
            // project's files are the only ones read.
            if file.as_os_str() == "-" {
                return Err(not_stdin(operation, flags));
            }
            Ok(Site::At { file, position })
        }
        (None, Some(name)) => Ok(Site::Name {
            name,
            file: file.map(PathBuf::from),
        }),
        _ => Err(one_selection(operation)),
    }
}

/// The selections of the operands, which an operation that takes selectors
/// reads when no flag selects.
fn selected(operation: &Operation, flags: &Flags) -> Result<Vec<Selection>, Failure> {
    if flags.files.is_empty() {
        return Err(one_selection(operation));
    }
    let mut selections = Vec::new();
    for operand in &flags.files {
        selections.extend(read_selector(operation, flags, operand)?);
    }
    Ok(selections)
}

/// The selections one operand, or `--to`'s value, asks for, or its usage
/// failure.
fn read_selector(
    operation: &Operation,
    flags: &Flags,
    operand: &str,
) -> Result<Vec<Selection>, Failure> {
    selector::selections(operand).map_err(|refused| match refused {
        Refused::Empty => Failure::new(
            Code::InvalidValue,
            format!("{operation} was given an empty selector; write FILE:NAME, FILE:LINE, FILE:LINE:COLUMN or NAME"),
        ),
        Refused::Stdin => not_stdin(operation, flags),
        Refused::Items { file } => Failure::new(
            Code::InvalidValue,
            format!(
                "{operand} selects nothing in {file}: write NAME, LINE or LINE:COLUMN after FILE:, several joined by ,"
            ),
        ),
        Refused::NoFile => Failure::new(
            Code::InvalidValue,
            format!(
                "{operand} names no file: write FILE:NAME, FILE:LINE or FILE:LINE:COLUMN, where FILE ends in .ts, .tsx, .mts, .cts, .js, .jsx, .mjs or .cjs"
            ),
        ),
    })
}

/// A whole file given to an operation that asks about declarations.
fn names_a_file(file: &str) -> Failure {
    Failure::new(
        Code::Operands,
        format!("{file} names a file; write {file}:NAME, {file}:LINE or {file}:LINE:COLUMN"),
    )
}

/// `names_a_file` of a selection that `question` asks about, which a search for
/// references may ask otherwise.
pub(super) fn no_symbol(question: &Question, file: &str) -> Failure {
    let failure = names_a_file(file);
    match question {
        Question::References(_) => Failure::new(
            Code::Operands,
            format!(
                "{}, or add {} to count the uses of each name that it exports",
                failure.message(),
                FlagId::Summary
            ),
        ),
        _ => failure,
    }
}

/// `-` where an operation reads only files it is given by name.
fn not_stdin(operation: &Operation, flags: &Flags) -> Failure {
    let reads = if flags.has(FlagId::Project) {
        "files from the project"
    } else {
        "a named FILE"
    };
    Failure::new(
        Code::Operands,
        format!("{operation} reads {reads}, not stdin{}", reads_a_search()),
    )
}

/// What a refusal of `-` adds: the operations that read it as a search.
fn reads_a_search() -> String {
    format!(
        "; {} - and {} - read the lines of a search",
        FlagId::Show,
        FlagId::Outline
    )
}

/// Whether the operands of an operation that reads a search are one, `-`.
fn is_search(operation: &Operation, flags: &Flags) -> Result<bool, Failure> {
    match (&flags.files[..], flags.files.iter().any(|file| file == "-")) {
        ([_], stdin) => Ok(stdin),
        (_, false) => Ok(false),
        (_, true) => Err(Failure::new(
            Code::Operands,
            format!(
                "- is the only operand of its call: {operation} - reads the lines of a search from stdin; add the other operands as lines of their own"
            ),
        )),
    }
}

/// Refuse an operand that is itself a selector, where operands do not
/// select: beside a flag that does, or in an operation that takes a FILE
/// alone. The refusal says what to write instead.
fn no_selector(operation: &Operation, flags: &Flags) -> Result<(), Failure> {
    let Some((operand, file)) = flags
        .files
        .iter()
        .find_map(|operand| Some((operand, selector::selects_in(operand)?)))
    else {
        return Ok(());
    };
    let instead = match selecting(flags).first() {
        Some(flag) if operation.takes_selectors() => {
            format!("give it without {flag}, or give {flag} only the FILE {file}")
        }
        Some(flag) => format!("give {flag} only the FILE {file}"),
        None if operation.id == OperationId::ShowBatch => {
            format!("give it to {}", FlagId::Show)
        }
        None => format!(
            "give it to {}, or give {operation} only the FILE {file}",
            FlagId::Show
        ),
    };
    Err(Failure::new(
        Code::Operands,
        format!("{operand} is itself a selector; {instead}"),
    ))
}

/// The one FILE operand of a request whose operands do not select.
fn one_file(operation: &Operation, flags: &Flags) -> Result<Option<String>, Failure> {
    no_selector(operation, flags)?;
    let flag = selecting(flags).first();
    match (&flags.files[..], flag) {
        ([], _) => Ok(None),
        ([file], _) => Ok(Some(file.clone())),
        ([_, _, ..], Some(&flag)) => Err(Failure::new(
            Code::Operands,
            match flag {
                FlagId::At => format!(
                    "{flag} takes one FILE; to select in several, write FILE:LINE:COLUMN for each"
                ),
                FlagId::Name => {
                    format!("{flag} takes one FILE; to select in several, write FILE:NAME for each")
                }
                _ => format!("{flag} takes one FILE"),
            },
        )),
        ([_, _, ..], None) => Err(Failure::new(Code::Operands, "Expected one input file")),
    }
}

/// A query for `target`, delivered as the flags ask.
fn query(operation: &'static Operation, flags: &Flags, target: Target) -> Result<Request, Failure> {
    Ok(Request::Query(Query {
        target,
        format: flags.format(),
        pretty: flags.has(FlagId::Pretty),
        output: flags.value(FlagId::Output),
        display: flags.display(operation, false)?,
    }))
}

/// The configuration an operation that requires `--project` names.
fn required_project(operation: &Operation, flags: &Flags) -> Result<String, Failure> {
    flags.value(FlagId::Project).ok_or_else(|| {
        Failure::new(
            Code::MissingFlag,
            format!("{operation} requires --project TSCONFIG"),
        )
    })
}

/// A request that selects in no way, or in more than one.
fn one_selection(operation: &Operation) -> Failure {
    let mut message = format!("{operation} requires exactly one of --at or --name");
    if operation.takes_selectors() {
        message.push_str(", or selector operands, such as FILE:NAME, FILE:LINE or NAME");
    }
    Failure::new(Code::Selection, message)
}

fn service(operation: &Operation, action: ServiceAction, flags: Flags) -> Result<Request, Failure> {
    let project = required_project(operation, &flags)?;
    if !flags.files.is_empty() {
        return Err(Failure::new(
            Code::Operands,
            "Service actions do not take a reference query",
        ));
    }
    Ok(Request::Service(Service {
        action,
        project,
        format: flags.format(),
        pretty: flags.has(FlagId::Pretty),
        output: flags.value(FlagId::Output),
    }))
}

fn doctor(operation: &Operation, flags: Flags) -> Result<Request, Failure> {
    if !flags.files.is_empty() {
        return Err(Failure::new(
            Code::Operands,
            format!("{operation} takes no FILE; name a project with --project TSCONFIG"),
        ));
    }
    let project = flags.value(FlagId::Project);
    let load = flags.has(FlagId::Load);
    if load && project.is_none() {
        return Err(Failure::new(
            Code::MissingFlag,
            format!("{operation} --load requires --project TSCONFIG"),
        ));
    }
    Ok(Request::Doctor(Doctor {
        project,
        load,
        format: flags.format(),
        pretty: flags.has(FlagId::Pretty),
    }))
}

/// Answers are text unless `--json`, which also delivers analysis failures
/// as documents, or `--pretty`, which keeps the indented document with
/// failures as diagnostics (`super::references`).
fn references(operation: &'static Operation, flags: Flags) -> Result<Request, Failure> {
    // `--file` names a file as the FILE operand does, so neither is stdin.
    let file = flags.value(FlagId::File);
    if file.as_deref() == Some("-") {
        return Err(not_stdin(operation, &flags));
    }
    let filters = ReferenceFilters {
        calls: flags.has(FlagId::Calls),
        writes: flags.has(FlagId::Writes),
        exclude_tests: flags.leaves_out(FileClass::Tests),
        exclude_stories: flags.leaves_out(FileClass::Stories),
        file: file.map(PathBuf::from),
    };
    if filters.calls && filters.writes {
        return Err(Failure::new(
            Code::FlagScope,
            "give only one of --calls and --writes",
        ));
    }
    let question = match summary(&flags)? {
        true => Question::Uses(filters),
        false => Question::References(filters),
    };
    if selecting(&flags).is_empty() && is_search(operation, &flags)? {
        let project = required_project(operation, &flags)?;
        let search = Search {
            project: Some((project, flags.has(FlagId::Direct))),
            wanted: Wanted::References(question),
        };
        return query(operation, &flags, Target::Search(search));
    }
    project_question(operation, question, flags)
}

/// Whether a request for references asks for a row for each symbol, which is
/// text or `--jsonl` and no document.
fn summary(flags: &Flags) -> Result<bool, Failure> {
    let (summary, jsonl) = (FlagId::Summary, FlagId::Jsonl);
    if !flags.has(summary) {
        return match flags.has(jsonl) {
            true => Err(Failure::new(
                Code::FlagScope,
                format!(
                    "{jsonl} prints the rows of {summary}, which this request lacks; {} prints the search as one document",
                    FlagId::Json
                ),
            )),
            false => Ok(false),
        };
    }
    match [FlagId::Json, FlagId::Pretty]
        .into_iter()
        .find(|&flag| flags.has(flag))
    {
        Some(flag) => Err(Failure::new(
            Code::FlagScope,
            format!(
                "{summary} prints one row for each symbol; for JSON give {jsonl} instead of {flag}"
            ),
        )),
        None => Ok(true),
    }
}

/// Every operand is an entry point, or a list of them, and `--to` the
/// target.
fn call_paths(operation: &'static Operation, flags: Flags) -> Result<Request, Failure> {
    let config = required_project(operation, &flags)?;
    let choices = |operand: &str| {
        read_selector(operation, &flags, operand)?
            .into_iter()
            .map(|selection| match selection.choice {
                Choice::File(file) => Err(names_a_file(&file.to_string_lossy())),
                choice @ (Choice::Line { .. } | Choice::Row { .. } | Choice::Site(_)) => Ok(choice),
            })
            .collect::<Result<Vec<_>, _>>()
    };
    let to = flags
        .value(FlagId::To)
        .ok_or_else(|| Failure::new(Code::Selection, "--call-paths requires --to TARGET"))?;
    if flags.files.is_empty() {
        return Err(Failure::new(
            Code::Operands,
            "--call-paths requires at least one entry point",
        ));
    }
    let mut targets = choices(&to)?;
    let target = targets.pop().expect("a selector has a selection");
    if !targets.is_empty() {
        return Err(Failure::new(
            Code::InvalidValue,
            format!("--to takes one selector, got {to}"),
        ));
    }
    let mut entries = Vec::new();
    for operand in &flags.files {
        entries.extend(choices(operand)?);
    }
    let target = Target::Project {
        config,
        request: ProjectRequest::CallPaths(CallPathsRequest { entries, target }),
        direct: flags.has(FlagId::Direct),
    };
    query(operation, &flags, target)
}

fn value_flow(operation: &'static Operation, flags: Flags) -> Result<Request, Failure> {
    use typescript_parser::value_flow::{Direction, ValueFlowRequest};
    let project = required_project(operation, &flags)?;
    let direction = match (flags.has(FlagId::Sources), flags.has(FlagId::Sinks)) {
        (true, false) => Direction::Sources,
        (false, true) => Direction::Sinks,
        _ => {
            return Err(Failure::new(
                Code::Selection,
                "--value-flow requires exactly one of --sources and --sinks",
            ));
        }
    };
    let request = ValueFlowRequest {
        query: flagged(operation, &flags)?.into(),
        direction,
        returns: flags.has(FlagId::Returns),
    };
    let target = Target::Project {
        config: project,
        request: ProjectRequest::ValueFlow(request),
        direct: flags.has(FlagId::Direct),
    };
    query(operation, &flags, target)
}

/// Definition: `--references`'s selection, without its filters, of one
/// identifier.
fn definition(operation: &'static Operation, flags: Flags) -> Result<Request, Failure> {
    project_question(operation, Question::Definition, flags)
}

fn constructs(operation: &'static Operation, flags: Flags) -> Result<Request, Failure> {
    let project = required_project(operation, &flags)?;
    // `--file` names a file as the FILE operand does, so neither is stdin.
    let filter = flags.value(FlagId::File);
    if filter.as_deref() == Some("-") {
        return Err(not_stdin(operation, &flags));
    }
    let request = ConstructsRequest {
        query: flagged(operation, &flags)?.into(),
        filters: ConstructsFilters {
            exclude_tests: flags.leaves_out(FileClass::Tests),
            exclude_stories: flags.leaves_out(FileClass::Stories),
            file: filter.map(PathBuf::from),
            missing: flags.value(FlagId::Missing),
            all_literals: flags.has(FlagId::AllLiterals),
        },
    };
    let target = Target::Project {
        config: project,
        request: ProjectRequest::Constructs(request),
        direct: flags.has(FlagId::Direct),
    };
    query(operation, &flags, target)
}

/// Use the same kind vocabulary the outline serializes.
pub(super) fn name_kind(text: &str) -> Result<navigation::Kind, String> {
    match serde_json::from_value(serde_json::Value::String(text.to_owned())) {
        Ok(navigation::Kind::Statement) | Err(_) => {
            Err(format!("expects an outline kind, got {text}"))
        }
        Ok(kind) => Ok(kind),
    }
}

/// The project that a navigation request names, as spelled, and whether it
/// is answered directly; without one, the files that it names are read.
fn navigated_project(flags: &Flags) -> Result<Option<(String, bool)>, Failure> {
    let direct = flags.has(FlagId::Direct);
    if flags.has(FlagId::Rev) && flags.has(FlagId::Project) {
        return Err(Failure::new(
            Code::FlagScope,
            format!(
                "{} reads files at a commit, and a project is read from disk: leave out {}, or check the commit out with git worktree add DIR REV and ask there",
                FlagId::Rev,
                FlagId::Project
            ),
        ));
    }
    match flags.value(FlagId::Project) {
        Some(config) => Ok(Some((config, direct))),
        None if direct => Err(Failure::new(
            Code::FlagScope,
            "--direct applies to project queries; file navigation always runs directly",
        )),
        None => Ok(None),
    }
}

/// The outline of each FILE or DIR. A document is of one file, and holds
/// every entry.
fn outline(operation: &'static Operation, flags: Flags) -> Result<Request, Failure> {
    let project = navigated_project(&flags)?;
    let search = is_search(operation, &flags)?;
    no_selector(operation, &flags)?;
    let scope = |message: String| Err(Failure::new(Code::FlagScope, message));
    if flags.has(FlagId::Jsonl) {
        if flags.has(FlagId::Json) {
            return scope(format!(
                "{} prints one row of JSON for each declaration, and {} one document of a FILE: give one of them",
                FlagId::Jsonl,
                FlagId::Json
            ));
        }
        let mut given = flags.given.iter().map(|&(flag, _)| flag);
        if let Some(flag) = given.find(|&flag| !operation.accepts_with_jsonl(flag)) {
            return scope(format!(
                "{flag} applies to {operation} only without {}, whose rows are never shortened",
                FlagId::Jsonl
            ));
        }
    }
    if flags.files.is_empty() {
        return Err(Failure::new(
            Code::Operands,
            format!("{operation} requires a FILE or DIR"),
        ));
    }
    let no_tests = flags.has(FlagId::NoTests);
    let target = match (flags.has(FlagId::Json), &flags.files[..], project) {
        (true, ..) if search => {
            return Err(outlines::one_document(", not the lines of a search"));
        }
        (false, _, project) if search => Target::Search(Search {
            project,
            wanted: Wanted::Outlines { no_tests },
        }),
        (true, [_, _, ..], _) => return Err(outlines::one_document("")),
        (true, ..) if flags.has(FlagId::Match) => {
            return scope(format!(
                "{} applies to {operation} only without {}; {} takes it",
                FlagId::Match,
                FlagId::Json,
                FlagId::Jsonl
            ));
        }
        (true, [file], Some((config, direct))) => Target::Project {
            config,
            request: ProjectRequest::Outline { file: file.into() },
            direct,
        },
        (true, [file], None) => Target::File {
            file: file.into(),
            operation: FileOperation::Outline,
        },
        (_, files, project) => Target::Outlines(Outlines {
            project,
            operands: files.to_vec(),
            searched: false,
            no_tests,
        }),
    };
    query(operation, &flags, target)
}

/// Show: file navigation, or a project request with `--project`, whose
/// files then narrow or locate the selection.
fn show(operation: &'static Operation, flags: Flags) -> Result<Request, Failure> {
    let project = navigated_project(&flags)?;
    let selecting = selecting(&flags);
    if selecting.len() > 1 || (selecting.is_empty() && flags.files.is_empty()) {
        return Err(Failure::new(
            Code::Selection,
            "--show requires exactly one of --at, --name or --test-path, or selector operands, such as FILE:NAME or FILE:LINE",
        ));
    }
    let name = flags.value(FlagId::Name);
    if name.is_none() && (flags.has(FlagId::Kind) || flags.has(FlagId::TopLevel)) {
        return Err(Failure::new(
            Code::FlagScope,
            "--kind and --top-level require --show --name",
        ));
    }
    let kind = flags
        .value(FlagId::Kind)
        .map(|value| {
            name_kind(&value)
                .map_err(|message| Failure::new(Code::InvalidValue, format!("--kind {message}")))
        })
        .transpose()?;
    let filter = NameFilter {
        kind,
        top_level: flags.has(FlagId::TopLevel),
    };
    if selecting.is_empty() {
        return show_selected(operation, project, flags);
    }
    if let Some(test) = flags.value(FlagId::TestPath) {
        if project.is_some() {
            return Err(Failure::new(
                Code::FlagScope,
                "--test-path reads one file without --project",
            ));
        }
        let path = serde_json::from_str(&test).map_err(|error| {
            Failure::new(
                Code::InvalidValue,
                format!("--test-path expects a JSON array of test path segments: {error}"),
            )
        })?;
        let file = named_file(operation, &flags)?
            .ok_or_else(|| Failure::new(Code::Operands, "--test-path requires a FILE"))?;
        let target = Target::File {
            file: file.into(),
            operation: FileOperation::Show(Selector::TestPath(path), flags.lines()?),
        };
        return query(operation, &flags, target);
    }
    let site = flagged(operation, &flags)?;
    if let (None, Site::Name { file: None, .. }) = (&project, &site) {
        return Err(Failure::new(
            Code::Operands,
            format!("{operation} requires a FILE without --project"),
        ));
    }
    let target = show_target(site, filter, flags.lines()?, project)?;
    query(operation, &flags, target)
}

/// Show of one declaration, in a project or in the file it names. `filter`
/// restricts a name's matches, and `lines` are those asked for.
fn show_target(
    site: Site,
    filter: NameFilter,
    lines: LineFilter,
    project: Option<(String, bool)>,
) -> Result<Target, Failure> {
    if let Some((config, direct)) = project {
        let query = match site {
            Site::At { file, position } => ShowQuery::At { file, position },
            Site::Name { name, file } => ShowQuery::Name {
                name: NameSelector { name, filter },
                file,
            },
        };
        return Ok(Target::Project {
            config,
            request: ProjectRequest::Show(ShowRequest { query, lines }),
            direct,
        });
    }
    let (file, selector) = match site {
        Site::At { file, position } => (file, Selector::At(position)),
        Site::Name {
            name,
            file: Some(file),
        } => (file, Selector::Name(NameSelector { name, filter })),
        Site::Name { name, file: None } => return Err(name_alone(&name)),
    };
    Ok(Target::File {
        file,
        operation: FileOperation::Show(selector, lines),
    })
}

/// A name without the file or the project it is searched for in.
fn name_alone(name: &str) -> Failure {
    Failure::new(
        Code::Operands,
        format!(
            "{name} names no file: write FILE:{name}, or search a project for it with --project TSCONFIG"
        ),
    )
}

/// Show of the selections the operands ask for, of which a whole file is
/// one, and a line that a search printed another; or of those that the lines
/// on stdin do.
fn show_selected(
    operation: &'static Operation,
    project: Option<(String, bool)>,
    flags: Flags,
) -> Result<Request, Failure> {
    let excerpt = [FlagId::Lines, FlagId::Match, FlagId::Compact, FlagId::Uses]
        .into_iter()
        .find(|&flag| flags.has(flag));
    if is_search(operation, &flags)? {
        if project.is_some() && flags.has(FlagId::Uses) {
            return Err(Failure::new(
                Code::FlagScope,
                format!(
                    "{operation} {} - takes no {}: it reads the files of the hits alone, where an import is its own row; to follow imports, give the selections as operands",
                    FlagId::Uses,
                    FlagId::Project
                ),
            ));
        }
        let wanted = Wanted::Source {
            lines: flags.lines()?,
            by: excerpt,
        };
        return query(
            operation,
            &flags,
            Target::Search(Search { project, wanted }),
        );
    }
    let mut selections = Vec::new();
    for operand in &flags.files {
        match search_line::pasted(operand) {
            Some(selection) => selections.push(selection),
            None => selections.extend(read_selector(operation, &flags, operand)?),
        }
    }
    for selection in &selections {
        if let (Choice::Site(Site::Name { name, file: None }), None) = (&selection.choice, &project)
        {
            return Err(name_alone(name));
        }
        has_lines(selection, excerpt)?;
    }
    let config = project.as_ref().map_or("", |(config, _)| config);
    let lines = flags.lines()?;
    let question = Question::Show(lines.clone());
    let asked = selections
        .into_iter()
        .map(|selection| asked(&question, config, selection))
        .collect();
    let target = match one(asked)? {
        One::Site(site) => show_target(site, NameFilter::default(), lines, project)?,
        One::Several(asked) => Target::Selections(Selections {
            question,
            project,
            asked,
            lines: None,
        }),
    };
    query(operation, &flags, target)
}

/// Refuse a whole file where the flag `by` asks for lines of a declaration, or
/// for what they use.
pub(super) fn has_lines(selection: &Selection, by: Option<FlagId>) -> Result<(), Failure> {
    let (Choice::File(file), Some(flag)) = (&selection.choice, by) else {
        return Ok(());
    };
    let file = file.to_string_lossy();
    let what = match flag {
        FlagId::Uses => "lists what the source of a declaration uses",
        _ => "reads the lines of a declaration",
    };
    Err(Failure::new(
        Code::FlagScope,
        format!(
            "{flag} {what}, and {file} names a file; write {file}:NAME, {file}:LINE or {file}:LINE:COLUMN"
        ),
    ))
}

/// The FILE operand of an operation that reads files it is given by name,
/// never stdin.
fn named_file(operation: &Operation, flags: &Flags) -> Result<Option<String>, Failure> {
    match one_file(operation, flags)? {
        Some(file) if file == "-" => Err(not_stdin(operation, flags)),
        file => Ok(file),
    }
}

/// File-only queries with one input and no command-line selector. Only
/// the batch can read stdin, which holds the request, never a source.
fn file_query(operation: &'static Operation, flags: Flags) -> Result<Request, Failure> {
    let (file, action) = if operation.id == OperationId::ShowBatch {
        let file = one_file(operation, &flags)?.ok_or_else(|| {
            Failure::new(
                Code::Operands,
                format!("{operation} requires a JSON file or - for stdin"),
            )
        })?;
        (file, FileOperation::ShowBatch)
    } else {
        let file = named_file(operation, &flags)?
            .ok_or_else(|| Failure::new(Code::Operands, format!("{operation} requires a FILE")))?;
        (file, FileOperation::TestOutline)
    };
    let target = Target::File {
        file: PathBuf::from(file),
        operation: action,
    };
    query(operation, &flags, target)
}

/// An editing command delivering `action` as the flags ask.
fn edit_command(
    operation: &'static Operation,
    flags: &Flags,
    action: EditAction,
) -> Result<Request, Failure> {
    Ok(Request::Edit(EditCommand {
        action,
        format: flags.format(),
        pretty: flags.has(FlagId::Pretty),
        output: flags.value(FlagId::Output),
        display: flags.display(operation, true)?,
    }))
}

/// The project a prepared edit selects in, as spelled, and whether it is
/// answered directly; file edits always run directly.
fn edit_project(flags: &Flags) -> Result<Option<(String, bool)>, Failure> {
    let direct = flags.has(FlagId::Direct);
    match flags.value(FlagId::Project) {
        Some(config) => Ok(Some((config, direct))),
        None if direct => Err(Failure::new(
            Code::FlagScope,
            "--direct applies to project edits; file edits always run directly",
        )),
        None => Ok(None),
    }
}

/// Applying a saved plan, which `refuse_selection` keeps to the plan alone.
fn apply(operation: &'static Operation, flags: Flags) -> Result<Request, Failure> {
    let plan = flags
        .value(FlagId::Apply)
        .expect("the flag that selects apply takes the plan");
    edit_command(
        operation,
        &flags,
        EditAction::Apply {
            plan: PathBuf::from(plan),
        },
    )
}

/// A batch file's edits, whose targets and fragments `refuse_selection`
/// keeps in the file.
fn batch(operation: &'static Operation, flags: Flags) -> Result<Request, Failure> {
    let project = edit_project(&flags)?;
    let batch = flags
        .value(FlagId::EditBatch)
        .expect("the flag that selects a batch takes its file");
    edit_command(
        operation,
        &flags,
        EditAction::Prepare {
            source: EditSource::Batch(PathBuf::from(batch)),
            project,
            plan: flags.value(FlagId::Plan).map(PathBuf::from),
        },
    )
}

/// Body replacement or statement insertion at one selection.
fn edit(
    operation: &'static Operation,
    kind: EditOperation,
    flags: Flags,
) -> Result<Request, Failure> {
    let project = edit_project(&flags)?;
    let from = PathBuf::from(flags.value(FlagId::From).ok_or_else(|| {
        Failure::new(
            Code::MissingFlag,
            format!("{operation} requires --from FRAGMENT (or --from - for stdin)"),
        )
    })?);
    let file = match one_file(operation, &flags)? {
        Some(file) if file == "-" => {
            return Err(Failure::new(
                Code::Operands,
                format!(
                    "{operation} edits a named FILE, not stdin{}",
                    reads_a_search()
                ),
            ));
        }
        file => file,
    };
    let target = match (flags.value(FlagId::At), flags.value(FlagId::Name)) {
        (Some(at), None) => {
            let (file, position) = location(&at, file, &format!("{operation} {}", FlagId::At))?;
            ShowQuery::At { file, position }
        }
        (None, Some(name)) => {
            if project.is_none() && file.is_none() {
                return Err(Failure::new(
                    Code::Operands,
                    format!(
                        "{operation} {} requires a FILE without --project",
                        FlagId::Name
                    ),
                ));
            }
            ShowQuery::Name {
                name,
                file: file.map(PathBuf::from),
            }
        }
        _ => return Err(one_selection(operation)),
    };
    edit_command(
        operation,
        &flags,
        EditAction::Prepare {
            source: EditSource::One {
                operation: kind,
                target,
                from,
            },
            project,
            plan: flags.value(FlagId::Plan).map(PathBuf::from),
        },
    )
}

/// The location an `--at` value and the FILE operand of `flag` name
/// (`selector::locate`), or the usage failure that each refusal is.
fn location(
    at: &str,
    operand: Option<String>,
    flag: &str,
) -> Result<(PathBuf, SourcePosition), Failure> {
    selector::locate(at, operand.map(PathBuf::from)).map_err(|unlocated| match unlocated {
        Unlocated::Malformed => Failure::new(
            Code::InvalidValue,
            format!("--at expects LINE:COLUMN or FILE:LINE:COLUMN, got {at}"),
        ),
        Unlocated::FileTwice => Failure::new(
            Code::Operands,
            "--at FILE:LINE:COLUMN names the file; omit the FILE operand",
        ),
        Unlocated::NoFile => Failure::new(
            Code::Operands,
            format!("{flag} needs a FILE operand or FILE:LINE:COLUMN"),
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::{EditAction, EditOperation, EditSource, Request, ServiceAction, parse};
    use crate::cli::registry::{self, FLAGS, FlagId, Kind, OPERATIONS, OperationId};
    use std::ffi::OsString;
    use std::iter::once;

    /// The request, or its usage failure's message.
    fn parsed(args: &[&str]) -> Result<Request, String> {
        parse(args.iter().map(OsString::from))
            .map_err(|invalid| invalid.failure.message().to_string())
    }

    /// The registered operation a request carries out.
    fn operation(request: &Request) -> Option<OperationId> {
        Some(match request {
            Request::Help(_) | Request::Version => return None,
            Request::Parse(request) if request.check => OperationId::Check,
            Request::Parse(_) => OperationId::Parse,
            Request::Doctor(_) => OperationId::Doctor,
            Request::Service(service) => match service.action {
                ServiceAction::Status => OperationId::ReferencesStatus,
                ServiceAction::Stop => OperationId::ReferencesStop,
                ServiceAction::Serve => OperationId::ReferencesServe,
            },
            Request::Query(query) => match query.target.operation() {
                "outline" => OperationId::Outline,
                "test-outline" => OperationId::TestOutline,
                "show" => OperationId::Show,
                "show-batch" => OperationId::ShowBatch,
                "type" => OperationId::Type,
                "references" => OperationId::References,
                "definition" => OperationId::Definition,
                "constructs" => OperationId::Constructs,
                "call-paths" => OperationId::CallPaths,
                "value-flow" => OperationId::ValueFlow,
                "check" => OperationId::Check,
                other => panic!("a query for {other}"),
            },
            Request::Edit(command) => match &command.action {
                EditAction::Patch { .. } => OperationId::ApplyPatch,
                EditAction::Apply { .. } => OperationId::Apply,
                EditAction::Prepare {
                    source: EditSource::Batch(_),
                    ..
                } => OperationId::EditBatch,
                EditAction::Prepare {
                    source: EditSource::One { operation, .. },
                    ..
                } => match operation {
                    EditOperation::ReplaceBody => OperationId::ReplaceBody,
                    EditOperation::InsertAfter => OperationId::InsertAfter,
                    _ => unreachable!("batch operation in single edit"),
                },
            },
        })
    }

    /// The spellings `args` give where a flag may stand, not as a value.
    fn flag_positions<'a>(args: &[&'a str]) -> Vec<&'a str> {
        let mut flags = Vec::new();
        let mut args = args.iter();
        while let Some(&arg) = args.next() {
            if let Some(flag) = registry::flag(arg) {
                flags.push(arg);
                if let Kind::Value(_) = flag.kind {
                    args.next();
                }
            }
        }
        flags
    }

    /// Contract assertion 1: every operation the parser dispatches has an
    /// entry (`operation` maps every request to one), and every entry's
    /// examples are dispatched to it.
    #[test]
    fn every_example_is_a_request_for_its_operation() {
        for entry in &OPERATIONS {
            for example in entry.examples {
                let request = parsed(example.args)
                    .unwrap_or_else(|message| panic!("{:?}: {message}", example.args));
                assert_eq!(operation(&request), Some(entry.id), "{:?}", example.args);
            }
        }
    }

    /// Contract assertion 2, with `only_registered_spellings_are_options`:
    /// every registered name and alias forms a valid request: an example
    /// gives it where a flag stands, or it asks for help or the version.
    #[test]
    fn every_registered_spelling_is_accepted_by_some_operation() {
        for flag in &FLAGS {
            for spelling in once(flag.name).chain(flag.aliases.iter().copied()) {
                let accepted = match flag.id {
                    FlagId::Help => matches!(parsed(&[spelling, "x"]), Ok(Request::Help(_))),
                    FlagId::Version => matches!(parsed(&[spelling, "x"]), Ok(Request::Version)),
                    _ => OPERATIONS.iter().any(|entry| {
                        entry
                            .examples
                            .iter()
                            .any(|example| flag_positions(example.args).contains(&spelling))
                    }),
                };
                assert!(accepted, "{spelling}");
            }
        }
    }

    /// An argument written as an option is a flag only when the registry
    /// spells it exactly; a lone `-` is stdin.
    #[test]
    fn only_registered_spellings_are_options() {
        let mut unregistered = vec![
            "--".to_string(),
            "-x".into(),
            "-5".into(),
            "--apply=plan.json".into(),
        ];
        for flag in &FLAGS {
            for spelling in once(flag.name).chain(flag.aliases.iter().copied()) {
                if let Err(message) = parsed(&[spelling, "value"]) {
                    assert!(
                        !message.starts_with("Unknown option"),
                        "{spelling}: {message}"
                    );
                }
                unregistered.extend([
                    spelling.to_uppercase(),
                    format!("{spelling}s"),
                    format!("{spelling}="),
                    format!("-{spelling}"),
                    spelling[1..].to_string(),
                ]);
            }
        }
        for arg in unregistered {
            // What remains of a short alias without its dash is an operand.
            if !arg.starts_with('-') || arg == "-" || registry::flag(&arg).is_some() {
                continue;
            }
            let Err(message) = parsed(&[&arg]) else {
                panic!("{arg} is accepted");
            };
            assert!(
                message.starts_with(&format!("Unknown option: {arg}"))
                    && message.ends_with("See tsparse --help"),
                "{arg}: {message}"
            );
        }
        assert_eq!(
            parsed(&["-", "-"]).err(),
            Some("Expected one input file".into())
        );
    }

    /// The string literals of this module's code (its tests excluded).
    fn literals(code: &str) -> Vec<String> {
        let mut literals = Vec::new();
        let mut chars = code.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '/' if chars.peek() == Some(&'/') => {
                    chars.by_ref().find(|&c| c == '\n');
                }
                '"' => {
                    let mut literal = String::new();
                    while let Some(c) = chars.next() {
                        match c {
                            '\\' => literal.extend(chars.next()),
                            '"' => break,
                            c => literal.push(c),
                        }
                    }
                    literals.push(literal);
                }
                _ => {}
            }
        }
        literals
    }

    /// Contract assertion 5: arguments become flags only through the
    /// registry: no literal of this module, or of the failure codes' table,
    /// whose meanings name flags, is a flag's spelling, and every flag a
    /// message or meaning names is registered.
    #[test]
    fn messages_name_registered_flags_and_no_literal_is_a_spelling() {
        for (module, source, sample) in [
            (
                "request.rs",
                include_str!("request.rs"),
                "--direct applies to project",
            ),
            (
                "failure.rs",
                include_str!("failure.rs"),
                "such as --at or --depth",
            ),
        ] {
            let code = &source[..source.find("#[cfg(test)]").unwrap()];
            let literals = literals(code);
            assert!(
                literals.iter().any(|literal| literal.contains(sample)),
                "{module}"
            );
            for literal in literals {
                assert!(
                    registry::flag(&literal).is_none(),
                    "{module}: {literal:?} is a spelling"
                );
                for word in literal.split(|c: char| c.is_whitespace() || ",;()?".contains(c)) {
                    let word = word.trim_end_matches(['.', ':']);
                    if word.len() > 1
                        && word.starts_with('-')
                        && word[1..].starts_with(|c: char| c.is_ascii_alphabetic() || c == '-')
                    {
                        assert!(
                            registry::flag(word).is_some(),
                            "{module}: {literal:?} names {word}"
                        );
                    }
                }
            }
        }
    }
}

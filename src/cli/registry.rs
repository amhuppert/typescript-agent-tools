//! The CLI vocabulary: every flag `tsparse` accepts, with its aliases,
//! kind, summary, and repeat policy; every operation, with its flag,
//! summary, details, usage, accepted flags, examples, exit codes, related
//! operations, document, repeated-value policy, `--pretty` rule, and the
//! lists it bounds with their default caps; and what each exit code means. The one owner of that vocabulary: the
//! parser's flag match and flag scopes (`super::request`), the flags
//! printed commands leave unquoted (`super::command_line`), and help and
//! the generated reference (`super::help`) derive from these tables.

use crate::process_limits::{default_idle_secs, default_memory_mb, default_timeout_ms};
use crate::service::runtime::default_service_dir_prefix;
use FlagId as F;
use std::borrow::Cow;
use std::fmt;

/// A registered flag. The parser matches these, never a spelling.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum FlagId {
    Help,
    Version,
    Outline,
    TestOutline,
    Show,
    ShowBatch,
    Type,
    References,
    Definition,
    Constructs,
    CallPaths,
    To,
    ValueFlow,
    Sources,
    Sinks,
    Returns,
    ReplaceBody,
    InsertAfter,
    EditBatch,
    ApplyPatch,
    Apply,
    ReferencesStatus,
    ReferencesStop,
    ReferencesServe,
    Doctor,
    Project,
    Load,
    Direct,
    Rev,
    At,
    Name,
    Kind,
    TopLevel,
    TestPath,
    WithFilename,
    Depth,
    Lines,
    Match,
    Context,
    Compact,
    Uses,
    LiteralLimit,
    Limit,
    All,
    Expand,
    Calls,
    Writes,
    Summary,
    NoTests,
    File,
    Missing,
    AllLiterals,
    From,
    Plan,
    Tsx,
    Check,
    Json,
    Jsonl,
    Pretty,
    Output,
}

impl FlagId {
    const COUNT: usize = Self::Output as usize + 1;

    /// This flag's entry.
    pub(crate) fn flag(self) -> &'static Flag {
        &FLAGS[self as usize]
    }

    /// How a printed command spells it: its alias, where it has one.
    pub(crate) fn short(self) -> &'static str {
        let flag = self.flag();
        flag.aliases.first().unwrap_or(&flag.name)
    }
}

/// A flag's registered name.
impl fmt::Display for FlagId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.flag().name)
    }
}

/// Whether a flag takes the next argument as its value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    Boolean,
    /// The value's placeholder in usage.
    Value(&'static str),
}

/// What a flag given more than once does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Repeat {
    /// Nothing: a switch that is on stays on.
    Redundant,
    /// What the operation's [`RepeatedValue`] says: every value-taking flag.
    PerOperation,
    /// A usage error in every operation.
    Reject,
}

pub(crate) struct Flag {
    pub(crate) id: FlagId,
    pub(crate) name: &'static str,
    pub(crate) aliases: &'static [&'static str],
    pub(crate) kind: Kind,
    pub(crate) summary: &'static str,
    pub(crate) repeat: Repeat,
}

/// A switch, which a repeat leaves on.
const fn switch(id: FlagId, name: &'static str, summary: &'static str) -> Flag {
    Flag {
        id,
        name,
        aliases: &[],
        kind: Kind::Boolean,
        summary,
        repeat: Repeat::Redundant,
    }
}

/// A flag whose value is the next argument, whatever it begins with.
const fn value(
    id: FlagId,
    name: &'static str,
    placeholder: &'static str,
    summary: &'static str,
) -> Flag {
    Flag {
        id,
        name,
        aliases: &[],
        kind: Kind::Value(placeholder),
        summary,
        repeat: Repeat::PerOperation,
    }
}

/// A service action, which is given once.
const fn action(id: FlagId, name: &'static str, summary: &'static str) -> Flag {
    Flag {
        repeat: Repeat::Reject,
        ..switch(id, name, summary)
    }
}

/// Every flag, in [`FlagId`] order.
pub(crate) static FLAGS: [Flag; FlagId::COUNT] = [
    Flag {
        aliases: &["-h"],
        ..switch(
            FlagId::Help,
            "--help",
            "Print help without reading inputs. Use ./--help or ./-h for files with those names.",
        )
    },
    Flag {
        aliases: &["-V"],
        ..switch(FlagId::Version, "--version", "Print the version and exit.")
    },
    switch(
        FlagId::Outline,
        "--outline",
        "List the declarations of files and directories, one complete row each.",
    ),
    switch(
        FlagId::TestOutline,
        "--test-outline",
        "List one test file's describe, it, and test calls and hooks, indented by containment.",
    ),
    switch(
        FlagId::Show,
        "--show",
        "Read one declaration or selected spans of its source.",
    ),
    switch(
        FlagId::ShowBatch,
        "--show-batch",
        "Read several declarations from a JSON file or stdin.",
    ),
    switch(
        FlagId::Type,
        "--type",
        "Inspect the type of a declaration or token in one project.",
    ),
    switch(
        FlagId::References,
        "--references",
        "Group a symbol's declarations and occurrences in one project.",
    ),
    switch(
        FlagId::Definition,
        "--definition",
        "Find the declarations a name denotes, following import and export aliases, in one project.",
    ),
    switch(
        FlagId::Constructs,
        "--constructs",
        "List the object literals that construct a type in one project, and the properties each lacks.",
    ),
    switch(
        FlagId::CallPaths,
        "--call-paths",
        "Compare entry points and list other calls to a target.",
    ),
    value(
        FlagId::To,
        "--to",
        "TARGET",
        "The target callable, as one selector: NAME, FILE:NAME, FILE:LINE or FILE:LINE:COLUMN.",
    ),
    switch(
        FlagId::ValueFlow,
        "--value-flow",
        "Trace possible runtime value sources or destinations.",
    ),
    switch(
        FlagId::Sources,
        "--sources",
        "Find origins whose values may reach the selected slot.",
    ),
    switch(
        FlagId::Sinks,
        "--sinks",
        "Find destinations the selected slot's values may reach.",
    ),
    switch(
        FlagId::Returns,
        "--returns",
        "Address the return slot of the selected function declaration or ordinary object method; deferred callables are located unknowns.",
    ),
    switch(
        FlagId::ReplaceBody,
        "--replace-body",
        "Preview replacing the complete body of the selected declaration.",
    ),
    switch(
        FlagId::InsertAfter,
        "--insert-after",
        "Preview inserting statements after the selected declaration's statement.",
    ),
    value(
        FlagId::EditBatch,
        "--edit-batch",
        "EDITS",
        "Preview the edits in a JSON batch from a file or stdin (-).",
    ),
    value(
        FlagId::ApplyPatch,
        "--apply-patch",
        "PATCH",
        "Check a Codex patch from PATCH or stdin (-) and write it as one batch.",
    ),
    value(
        FlagId::Apply,
        "--apply",
        "PLAN",
        "Write a saved plan's exact bytes after checking every file it names.",
    ),
    action(
        FlagId::ReferencesStatus,
        "--references-status",
        "Report whether the project's service is running.",
    ),
    action(
        FlagId::ReferencesStop,
        "--references-stop",
        "Stop the project's service.",
    ),
    action(
        FlagId::ReferencesServe,
        "--references-serve",
        "Run the project's service in the foreground.",
    ),
    action(
        FlagId::Doctor,
        "--doctor",
        "Check what project queries depend on, one line per check.",
    ),
    value(
        FlagId::Project,
        "--project",
        "TSCONFIG",
        "The project's configuration file, as spelled; no ancestor directory is searched.",
    ),
    switch(
        FlagId::Load,
        "--load",
        "Check the actual project load through its service, starting it if needed. Requires --project.",
    ),
    switch(
        FlagId::Direct,
        "--direct",
        "Load a fresh project in this process instead of asking the project's service.",
    ),
    value(
        FlagId::Rev,
        "--rev",
        "REV",
        "Read the files as git show REV:FILE prints them: at a commit, tag or branch, as main or HEAD~3, in place of the disk.",
    ),
    value(
        FlagId::At,
        "--at",
        "[FILE:]LINE:COLUMN",
        "Select by position: a one-based line and UTF-16 column, in FILE or the FILE operand.",
    ),
    value(
        FlagId::Name,
        "--name",
        "NAME",
        "Select by exact declared name. A dotted name such as RunHost.run selects by containment, in --references and --type also through a type; --definition takes none.",
    ),
    value(
        FlagId::Kind,
        "--kind",
        "KIND",
        "Narrow --name to an exact outline kind, such as function, method, property or variable.",
    ),
    switch(
        FlagId::TopLevel,
        "--top-level",
        "Narrow --name to declarations without a catalog parent, excluding children of anonymous callbacks too.",
    ),
    value(
        FlagId::TestPath,
        "--test-path",
        "JSON",
        "Select a test statement in FILE by the test_path array from --test-outline --json. File only.",
    ),
    Flag {
        aliases: &["-H"],
        ..switch(
            FlagId::WithFilename,
            "--with-filename",
            "Begin each row with FILE: for one FILE too, as for several or a directory.",
        )
    },
    value(
        FlagId::Depth,
        "--depth",
        "DEPTH",
        "How deep to go: the levels of an outline (N or all), or the edges of an expanded type (0 through 32).",
    ),
    value(
        FlagId::Lines,
        "--lines",
        "RANGES",
        "Include absolute one-based file lines, e.g. 1-3,8,20-25. Use positive numbers and inclusive ascending ranges without spaces.",
    ),
    value(
        FlagId::Match,
        "--match",
        "TEXT",
        "Keep the rows, or the lines, that contain TEXT in any case. A | separates literals, any of which matches, and \\| is a bar.",
    ),
    value(
        FlagId::Context,
        "--context",
        "N",
        "Include N lines before and after each --match hit (nonnegative, default 0).",
    ),
    switch(
        FlagId::Compact,
        "--compact",
        "Print FILE:START-END once per span instead of numbering each line.",
    ),
    switch(
        FlagId::Uses,
        "--uses",
        "After the source, print a row for each declaration outside it that the source uses.",
    ),
    value(
        FlagId::LiteralLimit,
        "--literal-limit",
        "N|all",
        "Keep a positive number of Unicode characters per literal, including delimiters, or all. Independent of --limit.",
    ),
    value(
        FlagId::Limit,
        "--limit",
        "N|all",
        "Show at most N items of each list the operation bounds, or all of them; without it each list has a default, which -o removes.",
    ),
    switch(
        FlagId::All,
        "--all",
        "Leave nothing out: every level, row, line, literal and name. A narrower flag beside it wins.",
    ),
    switch(
        FlagId::Expand,
        "--expand",
        "Print a row for each member of the type: FILE:LINE:COLUMN KIND NAME: TYPE.",
    ),
    switch(
        FlagId::Calls,
        "--calls",
        "Keep only direct call, new, and tagged-template targets.",
    ),
    switch(
        FlagId::Writes,
        "--writes",
        "Keep assignments, updates, delete, literal keys that give a member its value, and declarations that supply a value. A JSX attribute is a gap, as without the filter. With --summary, count writes by file class, excluding the symbol's own declarations. Give only one of --calls and --writes.",
    ),
    switch(
        FlagId::Summary,
        "--summary",
        "Print one row for each symbol, with its uses counted by the class of their file, instead of the uses; a bare FILE then selects each name that it exports.",
    ),
    switch(
        FlagId::NoTests,
        "--no-tests",
        "Leave out tests and stories: files in a test, tests, __tests__ or .storybook directory, and those whose name ends in .test, .spec, .stories or .story before the extension. --references keeps the selected declarations there, --constructs skips the literals there, and --outline leaves such files out of a DIR and of the files that - names.",
    ),
    value(
        FlagId::File,
        "--file",
        "FILE",
        "Keep only results in FILE, one of the searched files: occurrences, or construction sites; unlike the FILE operand, it does not narrow the candidates.",
    ),
    value(
        FlagId::Missing,
        "--missing",
        "KEY",
        "Keep only the construction sites whose constructed type declares the string key KEY, compared exactly, and that do not certainly provide it.",
    ),
    switch(
        FlagId::AllLiterals,
        "--all-literals",
        "Examine every object literal, also those whose named members name only keys the target does not declare; several times slower on a large project.",
    ),
    value(
        FlagId::From,
        "--from",
        "FRAGMENT",
        "The file holding the new body or statements; - reads stdin.",
    ),
    value(
        FlagId::Plan,
        "--plan",
        "PLAN",
        "Save the prepared edits to PLAN, a new file, for --apply.",
    ),
    switch(
        FlagId::Tsx,
        "--tsx",
        "Parse JSX, as a .tsx or JavaScript file name already does.",
    ),
    switch(
        FlagId::Check,
        "--check",
        "Check the syntax of FILE or stdin, or with --project whether the names in the changed files still resolve.",
    ),
    switch(
        FlagId::Json,
        "--json",
        "Write one result document, also for a failure the analysis reports.",
    ),
    switch(
        FlagId::Jsonl,
        "--jsonl",
        "Write each row as one line of JSON, for jq.",
    ),
    switch(
        FlagId::Pretty,
        "--pretty",
        "Indent JSON output: alone where the output is JSON, and with --json elsewhere.",
    ),
    Flag {
        aliases: &["-o"],
        ..value(
            FlagId::Output,
            "--output",
            "OUTPUT",
            "Write the result to OUTPUT instead of stdout; editing writes it only as a new file.",
        )
    },
];

/// The flags every operation accepts, which its own list leaves out.
pub(crate) static GLOBAL_FLAGS: &[FlagId] = &[FlagId::Help, FlagId::Version];

/// The output flags the help index describes once; each operation lists
/// those it accepts.
pub(crate) static OUTPUT_FLAGS: &[FlagId] = &[FlagId::Json, FlagId::Pretty, FlagId::Output];

/// What an exit code reports, for every operation or for one.
pub(crate) struct ExitMeaning {
    pub(crate) code: u8,
    pub(crate) meaning: &'static str,
}

/// What each exit code means for every operation. `super::delivery`
/// decides the code of each outcome; this states those decisions, and each
/// operation's [`Operation::exits`] names its own outcomes.
pub(crate) static EXIT_CODES: [ExitMeaning; 3] = [
    ExitMeaning {
        code: 0,
        meaning: "Success: a complete result, a preview, or a plan applied or changing nothing.",
    },
    ExitMeaning {
        code: 1,
        meaning: "No complete answer: a syntax error, an analysis failure, an ambiguous or missing selection, a partial result, a rejected edit, or a plan that no longer applies to the files.",
    },
    ExitMeaning {
        code: 2,
        meaning: "A usage error, an input that cannot be read, an invalid position or a file outside the project, a service that cannot be started or reached, a failed write, or a rollback or recovery while applying.",
    },
];

/// The registered flag spelled exactly `spelling`, by name or alias.
pub(crate) fn flag(spelling: &str) -> Option<&'static Flag> {
    FLAGS
        .iter()
        .find(|flag| flag.name == spelling || flag.aliases.contains(&spelling))
}

/// Help may stand in place of an operation's operand. Both the argument
/// reader and commands that supply filenames must recognize its aliases.
pub(crate) fn is_help(value: &str) -> bool {
    flag(value).is_some_and(|f| f.id == FlagId::Help)
}

/// The registered flag nearest `spelling`, an unknown option, when one is
/// close. TypeScript asks this of an unknown command-line option with
/// `getSpellingSuggestion` over its option names (`createUnknownOptionError`),
/// so it is asked of the library's owner of that rule, over names only, as
/// TypeScript offers no short alias. Names are compared as written, dashes
/// included, because here the prefix is part of the name: `-output` is not
/// `--output`.
pub(crate) fn nearest(spelling: &str) -> Option<&'static Flag> {
    let name =
        typescript_parser::spelling_suggestion(spelling, FLAGS.iter().map(|flag| flag.name))?;
    self::flag(name)
}

/// A registered operation, which the parser dispatches on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum OperationId {
    Show,
    Outline,
    TestOutline,
    ShowBatch,
    References,
    Definition,
    Type,
    Constructs,
    CallPaths,
    ValueFlow,
    Check,
    ReplaceBody,
    InsertAfter,
    EditBatch,
    ApplyPatch,
    Apply,
    Parse,
    ReferencesStatus,
    ReferencesStop,
    ReferencesServe,
    Doctor,
}

impl OperationId {
    const COUNT: usize = Self::Doctor as usize + 1;

    /// This operation's entry.
    pub(crate) fn operation(self) -> &'static Operation {
        &OPERATIONS[self as usize]
    }
}

/// What an operation does with a value-taking flag given more than once.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum RepeatedValue {
    /// The last value is used.
    LastValue,
    /// A usage error.
    Reject,
}

/// Where `--pretty` is valid, for an operation that takes it. It indents
/// JSON output, so it stands alone only where the output is JSON and needs
/// `--json` elsewhere.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Pretty {
    /// The output, if any, is JSON: the AST, or a reference answer or a
    /// service's status, whose text form `--pretty` alone replaces with its
    /// indented document (decisions.md, step 4).
    Alone,
    /// The output is text unless `--json` is given.
    WithJson,
}

/// A list bounded by `--limit` (or `--literal-limit` for literal characters), and
/// without it the list's default applies unless `-o` is given (design,
/// step 4: "Rules shared by every renderer").
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum List {
    Occurrences,
    Symbols,
    Entries,
    LiteralChars,
    Candidates,
    Lines,
    DiffLines,
    EditFiles,
    Sites,
    Lacks,
    Gaps,
    Places,
    Results,
    Unknowns,
    Steps,
    Declarations,
    Members,
    TypeChars,
    Uses,
    Problems,
}

impl List {
    /// Its name in help and in a document's `display`.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Occurrences => "occurrences",
            Self::Symbols => "symbols",
            Self::Entries => "entries",
            Self::LiteralChars => "literal_chars",
            Self::Candidates => "candidates",
            Self::Lines => "lines",
            Self::DiffLines => "diff_lines",
            Self::EditFiles => "files",
            Self::Sites => "sites",
            Self::Lacks => "lacks",
            Self::Gaps => "gap_lines",
            Self::Places => "gap_places",
            Self::Results => "results",
            Self::Unknowns => "unknowns",
            Self::Steps => "steps",
            Self::Declarations => "declarations",
            Self::Members => "members",
            Self::Uses => "uses",
            Self::Problems => "problems",
            Self::TypeChars => "type_chars",
        }
    }
}

/// A bounded list, with the bound it has when `--limit` is not given.
pub(crate) struct Bounded {
    pub(crate) list: List,
    pub(crate) default: usize,
    /// What it bounds, as help states it.
    pub(crate) summary: &'static str,
}

/// The default caps, the one place they are named: the design's starting
/// values, which calibrating against real projects may change
/// (decisions.md, step 4). Every operation that bounds a list names one of
/// these, and so does every renderer that cuts it (`super::delivery::Cap`).
pub(crate) const OCCURRENCES: Bounded = Bounded {
    list: List::Occurrences,
    default: 200,
    summary: "occurrences counted across groups",
};
/// The rows of `super::summary`.
pub(crate) const SYMBOLS: Bounded = Bounded {
    list: List::Symbols,
    default: 200,
    summary: "rows of --summary",
};
pub(crate) const ENTRIES: Bounded = Bounded {
    list: List::Entries,
    default: 200,
    summary: "rows of each FILE or DIR in the levels --depth shows (entries with --json)",
};
pub(crate) const LITERAL_CHARS: Bounded = Bounded {
    list: List::LiteralChars,
    default: 120,
    summary: "characters per literal in signatures and callback arguments (--literal-limit)",
};
/// The test view's entries, which it shows at every level, so the summary
/// names no `--depth`.
pub(crate) const TEST_ENTRIES: Bounded = Bounded {
    list: List::Entries,
    default: 200,
    summary: "entries, in source order",
};
pub(crate) const CANDIDATES: Bounded = Bounded {
    list: List::Candidates,
    default: 50,
    summary: "candidates of an ambiguous selection",
};
/// The candidates of a selection that `--show` reads. Those whose source it
/// prints are all shown, and `LINES` bounds each.
pub(crate) const UNPRINTED_CANDIDATES: Bounded = Bounded {
    summary: "candidates of an ambiguous selection whose source is not printed",
    ..CANDIDATES
};
pub(crate) const LINES: Bounded = Bounded {
    list: List::Lines,
    default: 400,
    summary: "source lines in file order after selection",
};
/// Lines of a declaration selected by a line, which stand around it.
pub(crate) const LINES_AROUND: Bounded = Bounded {
    list: List::Lines,
    default: 100,
    summary: "source lines around the line of FILE:LINE",
};
/// The declarations that a selected one uses.
pub(crate) const USES: Bounded = Bounded {
    list: List::Uses,
    default: 50,
    summary: "rows of --uses for each selection, whose cut is announced on stderr",
};
/// The rows of `super::check`.
pub(crate) const PROBLEMS: Bounded = Bounded {
    list: List::Problems,
    default: 200,
    summary: "rows of --check --project",
};
/// The same rows, for what an edit with `--project` leaves unresolved.
pub(crate) const NEW_PROBLEMS: Bounded = Bounded {
    default: 50,
    summary: "rows of new name problems with --project, whose cut is announced on stderr",
    ..PROBLEMS
};
/// The rows of a search whose declarations are too long to print, for each
/// of which a reader takes a command.
pub(crate) const HITS: Bounded = Bounded {
    list: List::Declarations,
    default: 50,
    summary: "rows of --show -, whose cut is announced on stderr",
};
pub(crate) const SITES: Bounded = Bounded {
    list: List::Sites,
    default: 200,
    summary: "construction sites",
};
pub(crate) const LACKS: Bounded = Bounded {
    list: List::Lacks,
    default: 20,
    summary: "properties each construction lacks",
};
pub(crate) const GAPS: Bounded = Bounded {
    list: List::Gaps,
    default: 10,
    summary: "lines of the gaps of a partial answer, one for each cause",
};
/// The places that a line of `super::gaps` names.
pub(crate) const PLACES: Bounded = Bounded {
    list: List::Places,
    default: 3,
    summary: "places of each of those lines",
};
pub(crate) const CALL_EDGES: Bounded = Bounded {
    list: List::Results,
    default: 200,
    summary: "call edges across paths, other callers and branches",
};
/// A value-flow answer's origins or destinations, its unknowns, and the
/// steps of each witness path it shows (design, Part V "Interface").
pub(crate) const RESULTS: Bounded = Bounded {
    list: List::Results,
    default: 200,
    summary: "results (origins or destinations)",
};
pub(crate) const UNKNOWNS: Bounded = Bounded {
    list: List::Unknowns,
    default: 50,
    summary: "unknowns of a partial answer",
};
pub(crate) const STEPS: Bounded = Bounded {
    list: List::Steps,
    default: 16,
    summary: "steps of each path shown",
};
/// The rows of a member table (`super::member_table`).
pub(crate) const MEMBERS: Bounded = Bounded {
    list: List::Members,
    default: 200,
    summary: "rows of the members of a type (--expand without --depth)",
};
/// `--limit N` leaves it as it is.
pub(crate) const TYPE_CHARS: Bounded = Bounded {
    list: List::TypeChars,
    default: 200,
    summary: "characters of the type in each of them (whole only with --limit all)",
};
pub(crate) const EDIT_FILES: Bounded = Bounded {
    list: List::EditFiles,
    default: 50,
    summary: "changed files for project refactorings, with move sources and destinations first",
};
pub(crate) const EDIT_USERS: Bounded = Bounded {
    summary: "remaining declarations or statements on a refused deletion",
    ..USES
};
pub(crate) const DIFF_LINES: Bounded = Bounded {
    list: List::DiffLines,
    default: 400,
    summary: "diff lines per changed file",
};

/// A command line that teaches one shape of an operation.
pub(crate) struct Example {
    /// The arguments after the program name.
    pub(crate) args: &'static [&'static str],
    pub(crate) summary: &'static str,
}

pub(crate) struct Operation {
    pub(crate) id: OperationId,
    pub(crate) name: &'static str,
    /// The flag that selects it; parse mode is the absence of every
    /// operation's flag.
    pub(crate) flag: Option<FlagId>,
    /// One line, for the help index.
    pub(crate) summary: &'static str,
    /// What a caller needs beyond the summary: selection, inputs, and
    /// effects. Its document has the rest.
    pub(crate) details: &'static str,
    pub(crate) usage: &'static [&'static str],
    /// The flags it accepts besides its own flag and [`GLOBAL_FLAGS`].
    pub(crate) flags: &'static [FlagId],
    /// Each a request for this operation whose arguments a shell reads as
    /// written.
    pub(crate) examples: &'static [Example],
    /// What each exit code reports for this operation.
    pub(crate) exits: &'static [ExitMeaning],
    pub(crate) related: &'static [OperationId],
    /// Its document, relative to the repository.
    pub(crate) doc: &'static str,
    pub(crate) repeat: RepeatedValue,
    /// Where `--pretty` is valid; `None` where the operation does not take
    /// it.
    pub(crate) pretty: Option<Pretty>,
    /// The lists it bounds, which `--limit` sets: an operation accepts
    /// `--limit` exactly when it has one.
    pub(crate) limits: &'static [Bounded],
}

/// What a flag that several operations accept does in one of them, where its
/// own summary cannot say it. `--limit` is not here: its lists say what it
/// does (`Operation::meaning`), unless there is more to say.
static MEANINGS: &[(OperationId, FlagId, &str)] = &[
    (
        OperationId::Outline,
        F::Depth,
        "Print the rows of N levels, or all (default 2, and all with --match); 1, or 0, is the top level alone.",
    ),
    (
        OperationId::Outline,
        F::Match,
        "Print only the rows that contain TEXT in any case, at every level unless --depth is given. Each row is read as --all prints it, without its FILE:, and shows what matched. A | separates literals, any of which matches, and \\| is a bar.",
    ),
    (
        OperationId::Outline,
        F::Limit,
        "Print at most N rows of each FILE or DIR, or all; a cut is announced on stderr, with the count of all rows. With --json, N entries.",
    ),
    (
        OperationId::Outline,
        F::Jsonl,
        "Write each row as one line of JSON, for jq: file, line, column, end, kind, name, exported, signature, module and selector.",
    ),
    (
        OperationId::Outline,
        F::All,
        "Print everything: --depth all --limit all --literal-limit all, and every name of an import. A narrower flag beside it wins.",
    ),
    (
        OperationId::Show,
        F::Match,
        "Print only the lines of the declaration that contain TEXT in any case. A | separates literals, any of which matches, and \\| is a bar.",
    ),
    (
        OperationId::Show,
        F::Limit,
        "Print at most N lines of each declaration, or N rows of a whole FILE or of -, or N candidates; or all.",
    ),
    (
        OperationId::Show,
        F::All,
        "Print every line, as --limit all does, of a whole FILE every top-level row, literal and name, and for - the source however long it is. A narrower --limit beside it wins.",
    ),
    (
        OperationId::References,
        F::Jsonl,
        "With --summary, write each row as one line of JSON, for jq, with every field: file, line, column, name, selector, outcome, coverage, own, production, tests, stories, scripts, imports, reExports, literals and reExportOf.",
    ),
    (
        OperationId::Check,
        F::Limit,
        "With --project, print at most N rows, or all; the last line counts them all.",
    ),
    (
        OperationId::Check,
        F::Jsonl,
        "With --project, write each row as one line of JSON, for jq: file, line, column, kind, name, module, code, exportedBy and suggestion.",
    ),
    (
        OperationId::Type,
        F::Depth,
        "With --expand, print the type as a graph of N type edges (0 through 32) instead of a row for each member. --json always has the graph, with 1 edge unless this says otherwise.",
    ),
];

impl Operation {
    /// What `flag` does in this operation, as its help says it.
    pub(crate) fn meaning(&self, flag: FlagId) -> Cow<'static, str> {
        let here = |(id, of, _): &&(OperationId, FlagId, _)| *id == self.id && *of == flag;
        match (MEANINGS.iter().find(here), flag) {
            (Some((.., meaning)), _) => Cow::Borrowed(meaning),
            (None, FlagId::Limit) => {
                let lists: Vec<&str> = self.limits.iter().map(|list| list.summary).collect();
                Cow::Owned(format!(
                    "Show at most N of each, or all: {}.",
                    lists.join("; ")
                ))
            }
            (None, _) => Cow::Borrowed(flag.flag().summary),
        }
    }

    /// Every flag a request for this operation may give, in the order help
    /// lists them: its own flag, its list, and [`GLOBAL_FLAGS`].
    pub(crate) fn accepted(&self) -> impl Iterator<Item = FlagId> {
        self.flag
            .into_iter()
            .chain(self.flags.iter().copied())
            .chain(GLOBAL_FLAGS.iter().copied())
    }

    /// Whether its operands select declarations (`super::selector`), each
    /// one or several, rather than name one FILE.
    pub(crate) fn takes_selectors(&self) -> bool {
        matches!(
            self.id,
            OperationId::Show
                | OperationId::References
                | OperationId::Definition
                | OperationId::Type
                | OperationId::CallPaths
        )
    }

    /// Whether its operands are files that it reads, one or several.
    pub(crate) fn takes_files(&self) -> bool {
        matches!(self.id, OperationId::Outline | OperationId::Check)
    }

    /// Whether `flag`, one that it accepts, is for the form of its request with
    /// `--project` alone, or for the one without it alone, or for both (`None`).
    /// `--check` is two questions, of syntax and of names.
    pub(crate) fn only_with_project(&self, flag: FlagId) -> Option<bool> {
        if self.id != OperationId::Check {
            return None;
        }
        match flag {
            FlagId::Direct | FlagId::Limit | FlagId::Json | FlagId::Jsonl => Some(true),
            FlagId::Tsx => Some(false),
            _ => None,
        }
    }

    /// Whether an operand is a FILE that it reads or selects in, for which a
    /// selector (`super::selector`) may be written by mistake.
    pub(crate) fn names_a_file(&self) -> bool {
        matches!(
            self.id,
            OperationId::Outline
                | OperationId::TestOutline
                | OperationId::ShowBatch
                | OperationId::Constructs
                | OperationId::ValueFlow
                | OperationId::ReplaceBody
                | OperationId::InsertAfter
        )
    }

    /// Whether a request for this operation may give `flag`.
    pub(crate) fn accepts(&self, flag: FlagId) -> bool {
        self.accepted().any(|accepted| accepted == flag)
    }

    /// Whether a request with `--jsonl` may give `flag`. No limit shortens a
    /// row of JSON, so there is none of literals.
    pub(crate) fn accepts_with_jsonl(&self, flag: FlagId) -> bool {
        self.accepts(flag) && flag != FlagId::LiteralLimit
    }
}

/// How messages name an operation: by its flag, and parse mode by the
/// absence of one.
impl fmt::Display for Operation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.flag {
            Some(flag) => flag.fmt(f),
            None => f.write_str("parse mode (no operation flag)"),
        }
    }
}

/// The operation `flag` selects: the one whose flag it is.
pub(crate) fn selected_by(flag: FlagId) -> Option<&'static Operation> {
    OPERATIONS
        .iter()
        .find(|operation| operation.flag == Some(flag))
}

/// The operations that accept `flag`, in registry order.
pub(crate) fn accepting(flag: FlagId) -> impl Iterator<Item = &'static Operation> {
    OPERATIONS
        .iter()
        .filter(move |operation| operation.accepts(flag))
}

const EDIT_FLAGS: &[FlagId] = &[
    F::Project,
    F::Direct,
    F::At,
    F::Name,
    F::From,
    F::Plan,
    F::Limit,
    F::Json,
    F::Pretty,
    F::Output,
];

/// Stop prints only its verdict line on stdout and serve only a failure,
/// neither a document, so neither takes an output flag.
const SERVICE_FLAGS: &[FlagId] = &[F::Project];

/// Status prints text, or with `--json` its document (decisions.md,
/// step 5).
const STATUS_FLAGS: &[FlagId] = &[F::Project, F::Json, F::Pretty, F::Output];

/// An edit's selection, as show's, the names it leaves unresolved, and each
/// changed file's diff.
const EDIT_LIMITS: &[Bounded] = &[CANDIDATES, NEW_PROBLEMS, DIFF_LINES];

/// The exit codes of outline and show differ only in what they select.
const NAVIGATION_FAILURES: ExitMeaning = ExitMeaning {
    code: 2,
    meaning: "A usage error, a file that cannot be read, an invalid position, a file outside the project, a service that cannot be started or reached, or a result that cannot be written.",
};

/// Exit 2 of the operations that select in a project's semantic worker,
/// type and definition.
const SEMANTIC_FAILURES: ExitMeaning = ExitMeaning {
    code: 2,
    meaning: "A usage error, a file that cannot be read or another I/O failure, an invalid position, a file outside the project, an internal failure, a service that cannot be started or reached, or a result that cannot be written.",
};

/// The exit codes of a previewed edit, wherever its edits come from.
const PREVIEW: ExitMeaning = ExitMeaning {
    code: 0,
    meaning: "A preview, also one with new name problems, or no_change when the edits change nothing; with --plan, the plan is saved.",
};
const UNPREPARED: ExitMeaning = ExitMeaning {
    code: 1,
    meaning: "An ambiguous or missing selection, a rejected edit, or an analysis failure such as a syntax error.",
};
const EDIT_EXITS: &[ExitMeaning] = &[
    PREVIEW,
    UNPREPARED,
    ExitMeaning {
        code: 2,
        meaning: "A usage error, a fragment or file that cannot be read, an invalid position, a file outside the project, a service that cannot be started or reached, or a result or plan that cannot be written.",
    },
];

/// The selectors of an operation on a whole project, as `selector` reads them.
macro_rules! project_selectors {
    () => {
        "A selector is NAME, FILE:NAME, FILE:LINE, the innermost declaration around that line, or FILE:LINE:COLUMN, or a comma-separated list after one FILE:. "
    };
}

/// What several selections in one request print, as `selections` does.
macro_rules! several_selections {
    () => {
        "Several selections print one section each, in order, after a line that counts them and names those that failed, match nothing, are partial or were cut; one that fails does not stop the others, and JSON is one document of outcome, found and results. A project answers them all from one state of its files."
    };
}

/// How text names files, as `paths` does.
macro_rules! relative_text {
    () => {
        "Text names files under the working directory relative to it, and others absolutely."
    };
}

/// What `--rev` does, as a literal `concat!` takes.
macro_rules! of_commits {
    () => {
        "--rev REV reads each FILE as git show REV:FILE prints it, at any name of a commit, and nothing from the disk. FILE is a path as on disk, relative to the working directory or absolute, and need not exist there. Each row and heading then begins with COMMIT:FILE:, the abbreviated commit before the file, as git grep REV prints one; git show itself takes a path from the top of the repository. Every printed command repeats --rev with that commit, and JSON has it whole as rev. Such rows, and those of git grep REV, are input for - with --rev of the same commit, and are refused with that of another or without it. It takes no --project, and no DIR: git ls-tree -r --name-only REV DIR lists files for -. "
    };
}

/// What every editing preview shares, as a literal `concat!` takes.
macro_rules! preview_details {
    () => {
        "The preview prints each selected site and a unified diff of the exact result, validated for syntax and edit boundaries (preserved syntax, comment directives, and JSDoc keep their meaning), not type-checked. With --project it also lists new name problems: the rows that --check --project has for the proposed text and not for the original, in the changed files and in those that import from them, at their places in the proposed text. new names not judged counts those that a missing module would declare. Moves, re-export removals, declaration deletions and renames refuse new name problems. For other edits the report leaves the exit code unchanged. Plans omit it. --json has them as nameProblems and notJudged, or namesError where the proposed project does not load. The check loads the project again with the proposed text, which takes as long as a first request; without --project nothing is said of names. Nothing is written unless --plan saves the edits to PLAN for --apply; --plan and --output are written only as new files, never as a file the command names. A fragment read from stdin cannot be read again by a command that shows what a cut withholds, so such a preview is never cut and refuses --limit N."
    };
}

/// What the three service actions administer, whatever their names say: the
/// one service that answers every project query (design, step 5, "Refusal
/// wording"). The help index states it, and so does each action's entry.
macro_rules! service_administration {
    () => {
        "--references-status, --references-stop, and --references-serve administer the project service, which answers every project query: --references, --definition, --type, --constructs, --call-paths, --value-flow, and --outline, --show, and edits with --project."
    };
}

/// The rule that chooses the service's runtime directory
/// (`service::runtime::choose`), as help states it.
macro_rules! runtime_directory {
    () => {
        concat!(
            "TSPARSE_SERVICE_DIR when it is set; otherwise TMPDIR/tsparse-UID when TMPDIR is a non-empty absolute path short enough for socket paths; otherwise ",
            default_service_dir_prefix!(),
            "UID"
        )
    };
}

/// [`service_administration`] as the help index states it.
pub(crate) const SERVICE_ADMINISTRATION: &str = service_administration!();

/// Every operation, in [`OperationId`] order.
pub(crate) static OPERATIONS: [Operation; OperationId::COUNT] = [
    Operation {
        id: OperationId::Show,
        name: "show",
        flag: Some(F::Show),
        summary: "Read a declaration or selected lines with their original coordinates.",
        details: concat!(
            "A selector is FILE:NAME, where NAME may be dotted; FILE:LINE, the smallest declaration, test or hook of several lines around that line, or without one what the line itself declares or imports; FILE:LINE:COLUMN; a comma-separated list of these after one FILE:; FILE alone for its top-level rows, as --outline --depth 1 prints them, beginning with FILE: among several selections; or, with --project, NAME. ",
            several_selections!(),
            " The operand - reads the lines of a search from stdin, and one such line is an operand too: FILE:LINE:TEXT, as rg -n and grep -Hn print it, also with a column; FILE(LINE,COLUMN): error TS, as tsc prints it; a frame of a stack trace, as at NAME (FILE:LINE:COLUMN), unless its FILE is in node_modules; a line that is a selector with a FILE; or a row of --outline, --references, --definition or --constructs that begins with FILE:. A row of --outline selects its declaration, and one of the others the code around its line. A line that prints text selects as FILE:LINE does, once that text is on the line; where it is not, because the file changed, it fails. Hits in one declaration select it once. Up to 100 lines of source are printed as several selections are. When there are more, each declaration has one row, as --outline prints it, which ends with the lines of its hits, and stderr says how to print all source. Lines that name nothing in a TypeScript or JavaScript file are counted on stderr, and input that selects nothing exits 1. Combine --lines and --match to take their union. Touching windows merge and stop at declaration boundaries. An empty selection of lines still succeeds when the declaration was found. With any excerpt flag, JSON limits declaration metadata to kind, anchor and range and returns spans (start, end, source) and omitted ranges instead of source. --uses prints below the source, under uses:, one row of --outline for each declaration outside it whose name it uses, as a value or a type, in the order of first use: one of the top level of the file, or of what surrounds a nested declaration. Its own parameters, locals and members are not listed, and neither is a member of a value, such as this.x, which needs types; with nothing to list it says uses: nothing outside itself. Without --project an imported name is the row of its import, and names that the file does not declare are on a last line, as in not declared in this file: fetch. With --project the import is followed to its declaration, through re-exports; that of a package, or one that names a whole module, stays the row of its import, and names of the language's library, such as Array, are left out. There a name that resolves to nothing is on a last line, unresolved: NAME, and the import of a missing module or export ends with unresolved. The exit code is that of the source, but a file fails that names cannot be resolved in, as one with a with statement, and a declaration of JavaScript whose JSDoc names what is not read. With --lines or --match the rows are those of the lines selected. JSON has uses, rows with the fields of --outline --jsonl, and undeclared, the names of the last line. --uses is refused for FILE alone, and for - with --project. --name selects an exact declared name, and a.b.c selects c inside declarations named b and then a; an import or export specifier has a name only where it renames, and a default import never does. So --name NAME FILE misses a name FILE imports or re-exports without renaming: the miss names each such specifier, its module when present and the --definition --at command that finds its declaration; --json lists them in specifiers, with the command as next only when it is complete. --at selects the declaration whose name or anchor is at the position; where there is none, --at on a statement's first token selects that statement, such as an it(...) test or an expect(...) line. Use --kind and --top-level together or separately with --name. An ambiguous selection and a missed position or line exit 1. They still print the source that a retry would, when that is 1 to 100 lines for all declarations of the selection together, after --lines and --match: every candidate in file and source order, or the declaration that contains the missed position. Of several names in one statement, each contains its own part. That answer is a result on stdout or in the -o file, and its first line says why the selection failed and whether --limit cut the source. Otherwise, as for more than 100 candidates or a filter that matches no line, stderr lists the candidates, or the containing statement and the enclosing or nearest declaration, with exact --show retries. --limit does not change which of the two is given: it cuts the lines of each declaration printed, or bounds the list. JSON gives next.argv for each of the candidates or suggestions, and range and source where they are printed. A missed name lists on stderr up to three names of FILE that are close to it, with commands that read them, then its import hint, then the command that searches a project: the one given, or the nearest tsconfig.json above FILE, which is found by name and not loaded, or else the placeholder TSCONFIG. For --test-path copy the test_path array from --test-outline --json, including all enclosing calls. It reads one file and repeated paths stay ambiguous. With --project, FILE must be one of the files --references searches, --name without FILE searches all of them, and a printed FILE:LINE:COLUMN selects its declaration. It reads syntax, so an import that leads nowhere changes nothing. ",
            of_commits!(),
            relative_text!(),
            " Project JSON names them relative to the configuration's directory."
        ),
        usage: &[
            "tsparse --show (SELECTOR [SELECTOR ...] | -) [--project TSCONFIG [--direct] | --rev REV] [--lines RANGES] [--match TEXT [--context N]] [--compact] [--uses] [--limit N|all] [--all] [--json [--pretty]] [--output OUTPUT]",
            "tsparse --show (--name NAME [--kind KIND] [--top-level] FILE | --at LINE:COLUMN FILE | --at FILE:LINE:COLUMN | --test-path JSON FILE) [--rev REV] [--lines RANGES] [--match TEXT [--context N]] [--compact] [--uses] [--limit N|all] [--all] [--json [--pretty]] [--output OUTPUT]",
            "tsparse --show --project TSCONFIG (--name NAME [--kind KIND] [--top-level] [FILE] | --at LINE:COLUMN FILE | --at FILE:LINE:COLUMN) [--direct] [--lines RANGES] [--match TEXT [--context N]] [--compact] [--uses] [--limit N|all] [--all] [--json [--pretty]] [--output OUTPUT]",
        ],
        flags: &[
            F::Project,
            F::Direct,
            F::Rev,
            F::At,
            F::Name,
            F::Kind,
            F::TopLevel,
            F::TestPath,
            F::Lines,
            F::Match,
            F::Context,
            F::Compact,
            F::Uses,
            F::Limit,
            F::All,
            F::Json,
            F::Pretty,
            F::Output,
        ],
        examples: &[
            Example {
                args: &[
                    "--show",
                    "src/host.ts:createRunHost,RunHost.run",
                    "src/app.ts:12",
                ],
                summary: "Two declarations of one file, and whatever is on line 12 of another.",
            },
            Example {
                args: &["--show", "-"],
                summary: "The declarations around the hits of a search, as in rg -n 'createRunHost' src | tsparse --show -.",
            },
            Example {
                args: &[
                    "--show",
                    "--name",
                    "createRunHost",
                    "src/host.ts",
                    "--lines",
                    "1-3,8,20-25",
                    "--match",
                    "deadline|timeout",
                    "--context",
                    "2",
                    "--compact",
                ],
                summary: "Read selected lines and the code around each deadline or timeout.",
            },
            Example {
                args: &[
                    "--show",
                    "--name",
                    "launch",
                    "--kind",
                    "function",
                    "--top-level",
                    "src/host.ts",
                ],
                summary: "Exclude mocks and nested functions when looking for launch.",
            },
            Example {
                args: &[
                    "--show",
                    "--test-path",
                    r#"["describe Widget.name","beforeEach"]"#,
                    "src/app.test.ts",
                ],
                summary: "Read a hook after a line shift. Pass the test_path array from --test-outline --json as one argument.",
            },
            Example {
                args: &[
                    "--show",
                    "--uses",
                    "--project",
                    "tsconfig.json",
                    "src/host.ts:createRunHost",
                ],
                summary: "A declaration and what it uses, a row each, which --show - reads next.",
            },
            Example {
                args: &["--show", "--rev", "HEAD~3", "src/host.ts:createRunHost"],
                summary: "The declaration as it was three commits ago, in place of git show HEAD~3:src/host.ts.",
            },
            Example {
                args: &["--show", "src/host.ts:createRunHost", "--all"],
                summary: "Every line of a declaration, however long; the default shows 400.",
            },
            Example {
                args: &["--show", "--name", "run", "src/host.ts"],
                summary: "A bare name: an ambiguous one prints each match, or lists them when they are long.",
            },
            Example {
                args: &[
                    "--show",
                    "--project",
                    "tsconfig.json",
                    "--name",
                    "RunHost.run",
                ],
                summary: "A dotted name: run inside RunHost, in any searched file.",
            },
            Example {
                args: &[
                    "--show",
                    "--project",
                    "tsconfig.json",
                    "--at",
                    "src/host.ts:12:3",
                ],
                summary: "The FILE:LINE:COLUMN form results print.",
            },
            Example {
                args: &["--show", "--at", "12:3", "src/host.ts"],
                summary: "The same position, with the file as the operand.",
            },
        ],
        exits: &[
            ExitMeaning {
                code: 0,
                meaning: "Every selection found.",
            },
            ExitMeaning {
                code: 1,
                meaning: "An ambiguous or missing selection, also when its source is printed, a hit of a search whose text is not on its line, a search that selects nothing, a syntax error, unsupported input, or a project analysis failure. Several selections exit with the highest code of any.",
            },
            NAVIGATION_FAILURES,
        ],
        related: &[
            OperationId::Outline,
            OperationId::ShowBatch,
            OperationId::TestOutline,
            OperationId::Definition,
            OperationId::Type,
            OperationId::ReplaceBody,
        ],
        doc: "docs/navigation.md",
        repeat: RepeatedValue::Reject,
        pretty: Some(Pretty::WithJson),
        limits: &[LINES, LINES_AROUND, UNPRINTED_CANDIDATES, HITS],
    },
    Operation {
        id: OperationId::Outline,
        name: "outline",
        flag: Some(F::Outline),
        summary: "List the declarations of files and directories in source order, one complete row each.",
        details: concat!(
            "A row is LINE:COLUMN KIND SIGNATURE, and FILE:LINE:COLUMN of it selects the declaration in every operation. The signature is the written header on one line, in which the declared name stands as its qualified name, such as Store.read; after about 160 characters it ends with …, and --match reads no further. Two spaces and N lines follow when the declaration spans several lines, and N more inside when --depth hides rows in it. A declaration without a name, such as a callback or a constructor, ends with in PARENT. An import declaration is one row, at its first name, of the names it declares, the first eight and a count without --all; it ends with from \"MODULE\", as the row of each re-exported name does. export * and imports for side effects have no row. With several operands, a directory, or -H, each row begins with FILE:. Operands are answered in the order given; a file that fails is reported on stderr and stops no other. stdout holds only rows: what they leave out is said on stderr, with the command that prints them whole. Literals longer than --literal-limit end with …. ",
            "DIR lists the TypeScript and JavaScript files, .d.ts among them, that git tracks or would track in it, in path order. Outside a repository, without git, or for a directory that git ignores, it lists all but node_modules and names that start with a dot. It follows no symbolic link to a directory. With --project it lists the project's searched files in it. Without a limit (--all, --limit all or -o) the rows of each file are written as it is read, and a notice of shortened literals follows them. Otherwise the notice comes first, since it counts them all. A repository inside DIR lists its own files. What cannot be read in DIR is named on stderr, with exit 1. With --no-tests one line on stderr counts the files of DIR that are left out; a FILE that is named itself is an answer in any case. A path counts from the configuration, or without --project from the working directory. ",
            "The operand - reads the lines of a search from stdin, as in --show, and outlines each FILE that they name, once, in the order of its first line, as several operands. With --match, one line on stderr counts all of them that have no matching row. ",
            "--jsonl prints each row as one JSON object with these fields, null where one does not apply: file, rev (the commit of --rev), line, column, end (the last line), kind, name (qualified), exported, signature, module (what an import or re-export names) and selector, which --show takes back: FILE:NAME where that is unique in the file, and FILE:LINE:COLUMN otherwise. An import has one row for each name, and no limit shortens a row. ",
            "Without --project only each file is read. With --project, each FILE must be one of the files --references searches, all are answered from one state of the project, the project's service answers (this process with --direct), and a project that fails to load answers nothing, never falling back to FILE alone. An import that leads nowhere is no such failure, since an outline reads syntax. --json takes one FILE and no --match. ",
            of_commits!(),
            relative_text!(),
            " Project JSON names them relative to the configuration's directory."
        ),
        usage: &[
            "tsparse --outline ((FILE | DIR) ... | -) [--project TSCONFIG [--direct] | --rev REV] [--match TEXT] [--no-tests] [--depth N|all] [--literal-limit N|all] [--limit N|all] [--all] [-H] [--output OUTPUT]",
            "tsparse --outline ((FILE | DIR) ... | -) --jsonl [--project TSCONFIG [--direct] | --rev REV] [--match TEXT] [--no-tests] [--depth N|all] [--limit N|all] [--all] [--output OUTPUT]",
            "tsparse --outline FILE --json [--pretty] [--project TSCONFIG [--direct] | --rev REV] [--depth N|all] [--literal-limit N|all] [--limit N|all] [--all] [--output OUTPUT]",
        ],
        flags: &[
            F::Project,
            F::Direct,
            F::Rev,
            F::Match,
            F::NoTests,
            F::Depth,
            F::LiteralLimit,
            F::Limit,
            F::All,
            F::WithFilename,
            F::Json,
            F::Jsonl,
            F::Pretty,
            F::Output,
        ],
        examples: &[
            Example {
                args: &["--outline", "src/app.ts"],
                summary: "Two levels of declarations, each row counting what is hidden in it.",
            },
            Example {
                args: &[
                    "--outline",
                    "src/app.ts",
                    "src/host.ts",
                    "--match",
                    "lease|expir",
                ],
                summary: "Every row of two files that contains either word, at any level.",
            },
            Example {
                args: &["--outline", "src/app.ts", "--all"],
                summary: "Every level, row, literal and imported name, for a filter to search.",
            },
            Example {
                args: &["--outline", "--all", "src"],
                summary: "The same of every file in src that git tracks or would track, for rg.",
            },
            Example {
                args: &["--outline", "-", "--depth", "1"],
                summary: "The top level of each file that a search names, as in rg -l 'z\\.lazy' src | tsparse --outline - --depth 1.",
            },
            Example {
                args: &["--outline", "--all", "--jsonl", "src"],
                summary: "The same as JSON, for jq: select(.module == \"zod\") | .file, for example.",
            },
            Example {
                args: &["--outline", "--rev", "main", "src/app.ts"],
                summary: "The file as main has it, whatever is on disk.",
            },
            Example {
                args: &["--outline", "src/app.ts", "--depth", "1", "-H"],
                summary: "The top level, each row beginning with src/app.ts:.",
            },
            Example {
                args: &[
                    "--outline",
                    "src/app.ts",
                    "--literal-limit",
                    "all",
                    "--with-filename",
                ],
                summary: "Expand literals while keeping the limit of rows.",
            },
            Example {
                args: &[
                    "--outline",
                    "--project",
                    "tsconfig.json",
                    "src/app.ts",
                    "--depth",
                    "all",
                    "--json",
                    "--output",
                    "outline.json",
                ],
                summary: "Every level of a project file, as one document in a file.",
            },
            Example {
                args: &["--outline", "src/app.ts", "--limit", "all"],
                summary: "Every row of the two levels, however many; the default shows 200.",
            },
        ],
        exits: &[
            ExitMeaning {
                code: 0,
                meaning: "The rows, of which a file without declarations has none, also when --limit cut them.",
            },
            ExitMeaning {
                code: 1,
                meaning: "No row contains what --match asks for, a search that names no file, a syntax error, unsupported input, or a project analysis failure. With several operands, the highest code of any; DIR gives 1 when it has no such file or when one in it fails.",
            },
            NAVIGATION_FAILURES,
        ],
        related: &[OperationId::Show, OperationId::References],
        doc: "docs/navigation.md",
        repeat: RepeatedValue::Reject,
        pretty: Some(Pretty::WithJson),
        limits: &[ENTRIES, LITERAL_CHARS],
    },
    Operation {
        id: OperationId::TestOutline,
        name: "test-outline",
        flag: Some(F::TestOutline),
        summary: "List the test calls of one test file in source order, one per line, indented by containment, with each test's name.",
        details: concat!(
            "A test call is an expression statement that calls a hook (beforeAll, beforeEach, afterAll, or afterEach) or describe, it, or test with Vitest's modifiers: only, skip, todo, concurrent, sequential, shuffle, and fails, and each(...), for(...), skipIf(...), and runIf(...) called before the test. Syntax alone decides it, with no import check and no project, so Vitest globals count; a call wrapped in await, parentheses, or another operator is not one, and nothing inside a computed property name is listed. Each line is LINE:COLUMN, the call, such as it.each(), and the test's name, its first argument as written without line breaks; every level is shown. With --test-outline --json, each entry has a test_path array. It runs from the outermost test to this statement. Each segment contains the call and, if named, a space and the exact first argument including quotes and line breaks. Dynamic names use source without evaluation. Hooks and argumentless calls use the call alone. After lines move, pass test_path to --show --test-path or --show-batch. Repeated paths remain ambiguous. Each position is the test statement's first token, so --show --at prints the whole test and --insert-after --at inserts after it. Only FILE is read; JSON names it absolutely. ",
            relative_text!(),
            " TypeScript and JavaScript files are accepted as by --outline; JavaScript statements can be shown and patched as unchecked text. Structural edits refuse JavaScript. File-only navigation reads no configuration and does not apply project diagnostics such as TS1540."
        ),
        usage: &[
            "tsparse --test-outline FILE [--limit N|all] [--json [--pretty]] [--output OUTPUT]",
        ],
        flags: &[F::Limit, F::Json, F::Pretty, F::Output],
        examples: &[
            Example {
                args: &["--test-outline", "src/app.test.ts"],
                summary: "Every suite, test, and hook with its position; the default shows 200 entries.",
            },
            Example {
                args: &[
                    "--test-outline",
                    "src/app.test.ts",
                    "--json",
                    "-o",
                    "tests.json",
                ],
                summary: "Every entry, nested by containment, as one document in a file.",
            },
        ],
        exits: &[
            ExitMeaning {
                code: 0,
                meaning: "The test view, which is empty for a file without test calls.",
            },
            ExitMeaning {
                code: 1,
                meaning: "A syntax error, a file past the parser's grammar budget, or unsupported input.",
            },
            ExitMeaning {
                code: 2,
                meaning: "A usage error, a file that cannot be read, or a result that cannot be written.",
            },
        ],
        related: &[
            OperationId::Outline,
            OperationId::Show,
            OperationId::InsertAfter,
        ],
        doc: "docs/navigation.md",
        repeat: RepeatedValue::Reject,
        pretty: Some(Pretty::WithJson),
        limits: &[TEST_ENTRIES],
    },
    Operation {
        id: OperationId::ShowBatch,
        name: "show-batch",
        flag: Some(F::ShowBatch),
        summary: "Read several declarations across files and report every selection in order.",
        details: concat!(
            r#"Give a JSON file or - for stdin. For example, {"selections":[{"file":"host.ts","name":"Host.run"},{"at":"app.ts:4:8"}]}. "#,
            "Each selection uses --show rules. Give a file with an exact or dotted name (optional kind string and top_level boolean), a test_path array copied from --test-outline --json, or at LINE:COLUMN. Use at FILE:LINE:COLUMN by itself. Lines and UTF-16 columns start at one. Paths start at the working directory. ",
            "The nonempty list is validated before reading any source. Each file is parsed once without a project. The result includes numbered excerpts, candidates, misses and errors in request order, even on a nonzero exit. With --json, the results array holds one --show document per selection with its query. The outcome is ok when every selection succeeds and partial otherwise. Limits apply to each selection independently, and so does the bound of 100 lines under which an ambiguous selection or a missed position prints source."
        ),
        usage: &[
            "tsparse --show-batch (FILE | -) [--limit N|all] [--json [--pretty]] [--output OUTPUT]",
        ],
        flags: &[F::Limit, F::Json, F::Pretty, F::Output],
        examples: &[
            Example {
                args: &["--show-batch", "reads.json"],
                summary: "Read the selections in reads.json with original line numbers.",
            },
            Example {
                args: &["--show-batch", "reads.json", "--json", "-o", "results.json"],
                summary: "Save all selections and diagnostics in one JSON document.",
            },
        ],
        exits: &[
            ExitMeaning {
                code: 0,
                meaning: "Every selection found one declaration.",
            },
            ExitMeaning {
                code: 1,
                meaning: "A missing or ambiguous selection, a syntax error or unsupported input, unless an error requires exit 2.",
            },
            ExitMeaning {
                code: 2,
                meaning: "A usage error, invalid batch, unreadable file, invalid position or failure to write the result.",
            },
        ],
        related: &[
            OperationId::Show,
            OperationId::Outline,
            OperationId::TestOutline,
        ],
        doc: "docs/navigation.md",
        repeat: RepeatedValue::Reject,
        pretty: Some(Pretty::WithJson),
        limits: &[LINES, UNPRINTED_CANDIDATES],
    },
    Operation {
        id: OperationId::References,
        name: "references",
        flag: Some(F::References),
        summary: "Group the declarations and occurrences of the selected symbol in one explicit project.",
        details: concat!(
            project_selectors!(),
            several_selections!(),
            " The operand - reads selections from stdin, one a line, in the forms that --show - reads: rg -n hits, tsc messages, stack traces, selectors with a FILE and rows of this tool. A line with a column on a name selects that name, whose FILE:LINE:COLUMN is its label; any other line selects the innermost declaration around it, as FILE:LINE does. A symbol that several lines name is answered once, under the first of them with the number of the others, which JSON lists in others. A hit whose text is not on its line fails, lines that name nothing in a TypeScript or JavaScript file are counted on stderr, and input that selects nothing exits 1. The filters and --limit apply to each selection. When a memory or time limit ends a request for several selections, the answers that are finished are printed, and stderr names the limit and the command that searches the others; the search with the fewest places to judge comes first. --at selects the identifier at the position (one-based line, UTF-16 column). A bare NAME selects every lexical declaration, local import, or exported alias spelled exactly NAME, and the first line counts the members of that name, which it does not search. Where only members have the name, it selects by them: one symbol is searched, and the first line names it, while several, such as a static and an instance method, are listed by the --at that searches each. A dotted NAME such as RunHost.observe selects a member, whose identity follows resolved receiver types, not spelling: by containment, or else through the type of the longest part that a declaration has, or in FILE an import, as Conversation.promptCount where Conversation is inferred from a schema. Where that part's type lacks the member, the next shorter part that a declaration has is asked. A member of only some alternatives of a union is found, and the first line says of how many. A property that an assignment gives a function, as f.label = \"x\" does, is a located failure. Null and undefined are removed between segments, and arrays, promises and return types are not entered. Its miss names the declaration whose type lacks the member, the command that lists the members, and up to three declarations with the last name; a type that cannot be established is a located failure instead. A name that nothing declares and a position in no name exit 1 with not_found, which is no search without uses: where the searched files have the name all the same, such as a member of a library's type, the miss counts the places and gives the command that searches the symbol at the first, and where another file than FILE declares it, the command without FILE. FILE narrows the candidates; --file FILE then keeps only their occurrences in FILE. A missing module behind export * or export type * in a dependency declaration contributes no names. Other exports remain searchable. Import and export aliases join their underlying symbol. Shadowed bindings form separate groups. A missing module can leave a lexical or member search partial (exit 1). Keep the confirmed hits and inspect the gaps before ruling out callers. --no-tests can isolate a broken test. Both --no-tests and --file keep dependencies of files still in scope. Demanded JSX dependencies, including contextual JSX, use jsx_typing_required. Gaps name excluded locations, not proven matches; other unsupported dependencies keep their distinct reasons, and resource/internal failures end the whole query. Text prints a header with the selection, its counts, and the filters that bound them, the command that searches one of the members it counts or the place of a shorthand property, which no position on it selects, the gaps, and each group with its declarations and its occurrences by file. A gap is a place that has the name and could not be judged, or an import that leads nowhere. Those of one cause are one line, a missing module being one however its importers spell it, with the number of its places and the first of them to check by hand; --limit all prints every line and place, and JSON has every gap with its dependency path. An occurrence is one row, FILE:LINE:COLUMN ROLES NAME, with a renamed alias's spelling in parentheses before the name of its group. That --limit cut the rows or the gaps is said on stderr, before the text, for each selection by itself; an ambiguous or missing selection is a diagnostic on stderr. --summary prints one row for each symbol in place of its occurrences, FILE:LINE:COLUMN NAME  N uses: N own, N production, N tests, N stories, N scripts; N imports, N re-exports, N literals, without the counts that are zero. own is the file that declares the symbol, and the others are the classes of the other files. A name in an import or in an export { … } is no use, and a literal is an object literal that gives a member its value. no uses means that every file was searched; no uses found, partial, that a gap may hide one; and tests, stories not searched, that --no-tests left them out. A bare FILE stands for each name that it exports; export * has no row, and stderr counts them. The row of a re-export ends with re-exports and the position of the declaration, and its counts are those of the symbol in the whole project, not of the ways through that file. A symbol that a package or a library declares has the position of its import or first use in a searched file, or - without one, and its row ends with declared at and the position of the declaration. A row says how many members of the same name are not counted, with a selector of one, and no file searched where --no-tests leaves out the file of --file. A symbol that several selections name has one row. A selection that fails has a row that says why, or with --jsonl a line on stderr. The first line counts the rows, those without uses and those that failed, and states the coverage that the most rows have; a row with another says so. The rows are input for --show - and --references -. ",
            relative_text!(),
            " --json writes the result document instead, which also delivers analysis failures as documents and names files relative to the configuration's directory; --pretty without --json writes that document indented. Supported: one configuration and its inherited settings; .ts, .tsx, .mts, and .cts sources and declarations; under allowJs, .js, .jsx, .mjs, and .cjs sources as plain ES modules or with one top-level module.exports = name, where other CommonJS, require, and JSDoc beyond a variable's @type fail loading at the construct; node16, nodenext, and bundler resolution; installed packages with declarations; and JSON modules where resolveJsonModule allows them, in which only the name of a property is selectable. Standard libraries follow target, lib, noLib, and lib references, from the TypeScript 7.0.2 declarations vendored with this build, or for a project whose installed compiler is TypeScript 5 from that compiler's own lib directory by TypeScript 5.6.3's rules: their declarations join groups, but their files are never searched. Project references are not followed, so a configuration that needs them is rejected rather than searched partially."
        ),
        usage: &[
            "tsparse --references --project TSCONFIG (SELECTOR [SELECTOR ...] | -) [--direct] [--calls | --writes] [--no-tests] [--file FILE] [--limit N|all] [--json] [--pretty] [--output OUTPUT]",
            "tsparse --references --project TSCONFIG (--at LINE:COLUMN FILE | --at FILE:LINE:COLUMN | --name NAME [FILE]) [--direct] [--calls | --writes] [--no-tests] [--file FILE] [--limit N|all] [--json] [--pretty] [--output OUTPUT]",
            "tsparse --references --summary --project TSCONFIG ((SELECTOR | FILE) ... | - | --at LINE:COLUMN FILE | --at FILE:LINE:COLUMN | --name NAME [FILE]) [--direct] [--calls | --writes] [--no-tests] [--file FILE] [--limit N|all] [--jsonl] [--output OUTPUT]",
        ],
        flags: &[
            F::Project,
            F::Direct,
            F::At,
            F::Name,
            F::Calls,
            F::Writes,
            F::Summary,
            F::NoTests,
            F::File,
            F::Limit,
            F::Json,
            F::Jsonl,
            F::Pretty,
            F::Output,
        ],
        examples: &[
            Example {
                args: &[
                    "--references",
                    "--project",
                    "tsconfig.json",
                    "src/host.ts:createRunHost",
                    "src/app.ts:12",
                    "--no-tests",
                ],
                summary: "Two symbols in one project load: a name of one file, and the declaration on a line of another.",
            },
            Example {
                args: &[
                    "--references",
                    "--project",
                    "tsconfig.json",
                    "--no-tests",
                    "-",
                ],
                summary: "The symbols that a search or a list on stdin names, such as the output of rg -n, each answered once.",
            },
            Example {
                args: &[
                    "--references",
                    "--summary",
                    "--project",
                    "tsconfig.json",
                    "src/app.ts",
                    "src/host.ts:createRunHost",
                ],
                summary: "Who uses each name that src/app.ts exports, and one symbol more: a row each, with the uses in its own file, production, tests, stories and scripts.",
            },
            Example {
                args: &[
                    "--references",
                    "--project",
                    "tsconfig.json",
                    "--name",
                    "run",
                ],
                summary: "Every lexical declaration, local import, or exported alias spelled run.",
            },
            Example {
                args: &[
                    "--references",
                    "--project",
                    "tsconfig.json",
                    "--name",
                    "run",
                    "src/app.ts",
                    "--file",
                    "src/api.ts",
                ],
                summary: "Only the candidates declared in src/app.ts (the FILE operand), and only their occurrences in src/api.ts (--file).",
            },
            Example {
                args: &[
                    "--references",
                    "--project",
                    "tsconfig.json",
                    "--name",
                    "RunHost.observe",
                    "--calls",
                    "--no-tests",
                ],
                summary: "A member, by containment or through a type: its calls outside tests and stories.",
            },
            Example {
                args: &[
                    "--references",
                    "--project",
                    "tsconfig.json",
                    "Job.state",
                    "--writes",
                ],
                summary: "Who sets Job.state, including keys in object literals and targets of destructuring assignments.",
            },
            Example {
                args: &[
                    "--references",
                    "--project",
                    "tsconfig.json",
                    "--at",
                    "12:8",
                    "src/app.ts",
                    "--pretty",
                ],
                summary: "The symbol at a position, as the indented document --pretty writes without --json.",
            },
            Example {
                args: &[
                    "--references",
                    "--direct",
                    "--project",
                    "tsconfig.json",
                    "--at",
                    "src/app.ts:12:8",
                ],
                summary: "Answered in this process instead of by the project's service.",
            },
        ],
        exits: &[
            ExitMeaning {
                code: 0,
                meaning: "A complete result, also one without occurrences, such as of a function that --calls finds no call of, and with --summary a complete row for each selection, also of symbols without uses.",
            },
            ExitMeaning {
                code: 1,
                meaning: "A partial lexical or member search, a name or position that selects no symbol, a name that several members have, an unsupported or unresolved selected target, invalid configuration content or inheritance, a syntax error, unsupported required input, invalid binding, a memory or time limit, a hit whose text is not on its line, input of - that selects nothing, a FILE of --summary that exports nothing by name, or a name resolution looks up and does not find (an import, a types entry, or a /// <reference> target). Several selections exit with the highest code of any.",
            },
            ExitMeaning {
                code: 2,
                meaning: "A usage error or invalid position; a file the request or configuration names (the --project file, an extends target, a files entry) that does not exist, or a file or directory that cannot be read; a query file that is not one of the project's searched files; a service that cannot be started or reached; or a result that cannot be written.",
            },
        ],
        related: &[
            OperationId::Show,
            OperationId::Type,
            OperationId::ReferencesStatus,
        ],
        doc: "docs/references.md",
        repeat: RepeatedValue::LastValue,
        pretty: Some(Pretty::Alone),
        limits: &[OCCURRENCES, SYMBOLS, GAPS, PLACES, CANDIDATES],
    },
    Operation {
        id: OperationId::Definition,
        name: "definition",
        flag: Some(F::Definition),
        summary: "Find the declarations the selected name denotes, following import and export aliases, in one explicit project.",
        details: concat!(
            project_selectors!(),
            several_selections!(),
            " --at selects the identifier at the position (one-based line, UTF-16 column); --name selects every declaration, local import, or exported alias spelled exactly NAME, and FILE narrows the candidates to those in FILE, such as a name FILE only imports or re-exports. Each selected symbol is one group listing its declarations: the original declarations behind every import and export alias, in location order. A call or new lists every declaration of the callee, never one signature. Unrelated missing imports do not block a known definition. If a selected alias needs a missing module, the diagnostic names its path (exit 1). Use --at to isolate a single import. Text prints a header with the selection and its counts, then each group and one row FILE:LINE:COLUMN declaration NAME per declaration, as --references prints it and --show - reads it. ",
            relative_text!(),
            " --json writes the document instead, naming files relative to the configuration's directory. A position on a member (a property access, a member's name, a literal member name or key, or a parameter property's modifier) is not followed: it exits 1 naming the --references --at search that finds the member's declarations. A position in no identifier, such as a keyword, whitespace, or a module specifier, and a name with no candidate select nothing and exit 1, never an empty result. NAME is one identifier: --show takes a dotted one."
        ),
        usage: &[
            "tsparse --definition --project TSCONFIG SELECTOR [SELECTOR ...] [--direct] [--json [--pretty]] [--output OUTPUT]",
            "tsparse --definition --project TSCONFIG (--at LINE:COLUMN FILE | --at FILE:LINE:COLUMN | --name NAME [FILE]) [--direct] [--json [--pretty]] [--output OUTPUT]",
        ],
        flags: &[
            F::Project,
            F::Direct,
            F::At,
            F::Name,
            F::Json,
            F::Pretty,
            F::Output,
        ],
        examples: &[
            Example {
                args: &[
                    "--definition",
                    "--project",
                    "tsconfig.json",
                    "src/app.ts:formatTitle",
                    "src/app.ts:12:8",
                ],
                summary: "A name a file uses and the name at a position, in one project load.",
            },
            Example {
                args: &[
                    "--definition",
                    "--project",
                    "tsconfig.json",
                    "--at",
                    "src/app.ts:1:10",
                ],
                summary: "The declaration an import resolves to, through re-exports.",
            },
            Example {
                args: &[
                    "--definition",
                    "--project",
                    "tsconfig.json",
                    "--name",
                    "formatTitle",
                    "src/app.ts",
                ],
                summary: "The declarations of a name src/app.ts declares, imports, or exports.",
            },
        ],
        exits: &[
            ExitMeaning {
                code: 0,
                meaning: "One or more groups, each with its declarations.",
            },
            ExitMeaning {
                code: 1,
                meaning: "A missing selection, a member position (naming the --references search that finds its declarations), an unsupported or unresolved target, a semantic failure or limit while selecting, or a project analysis failure. Several selections exit with the highest code of any.",
            },
            SEMANTIC_FAILURES,
        ],
        related: &[OperationId::References, OperationId::Show],
        doc: "docs/references.md",
        repeat: RepeatedValue::Reject,
        pretty: Some(Pretty::WithJson),
        limits: &[],
    },
    Operation {
        id: OperationId::Type,
        name: "type",
        flag: Some(F::Type),
        summary: "Inspect the type of the selected declaration or token in one explicit project.",
        details: concat!(
            project_selectors!(),
            several_selections!(),
            " --name takes --show's declaration containment selectors, and FILE narrows the seeds. A dotted NAME that no declaration contains is a member of the type of the longest part that one has, or where that lacks it of the next shorter one, as --references finds it, and has the type that it has there. Where only some alternatives of a union have it, that is said beside the type. --at at a use site follows the compiler's control-flow narrowing; declaration selection asks the declaration's type. --expand prints one row for each member of the type, as TypeScript gives them, inherited and computed ones among them: FILE:LINE:COLUMN KIND NAME: TYPE, below a first row for the selection itself. KIND is property, method, getter, setter or what else --outline names it; private, protected and readonly stand before NAME, and ? after the name of an optional member. call, construct and index are signatures. The position is that of the member's declaration, for a computed name its bracket, which --references --at and --show take; a member that the searched files do not declare has -. A union has a row for each alternative with its members below, an enum lists its members, a function with properties lists those, and a primitive, an array, a tuple or another function has the first row alone. A member whose type cannot be established keeps its row, which says why, and the answer is partial; where members may have no row, as those of a missing base class, the first row says so. --expand --depth N prints a bounded graph of the type instead, with N type edges (0 through 32), and --json has that graph always, with the position of each member as anchor and a default of 1. Semantic dependencies that cannot be established are located failures and partial expansion is explicit; this is not full TypeScript checking. An import that leads nowhere matters only where the type needs it: one that needs nothing of the missing module is complete, exit 0, without a word about it; else the failure, or the row of the member, names the module, and any never stands for it. A query runs under TSPARSE_MAX_MEMORY_MB (default ",
            default_memory_mb!(),
            " MiB) and TSPARSE_QUERY_TIMEOUT_MS (default ",
            default_timeout_ms!(),
            "), positive integers checked before any service starts; a service keeps the values it started with, and a limit failure exits the process that hit it."
        ),
        usage: &[
            "tsparse --type --project TSCONFIG SELECTOR [SELECTOR ...] [--direct] [--expand [--depth 0..32]] [--limit N|all] [--json [--pretty]] [--output OUTPUT]",
            "tsparse --type --project TSCONFIG (--at LINE:COLUMN FILE | --at FILE:LINE:COLUMN | --name NAME [FILE]) [--direct] [--expand [--depth 0..32]] [--limit N|all] [--json [--pretty]] [--output OUTPUT]",
        ],
        flags: &[
            F::Project,
            F::Direct,
            F::At,
            F::Name,
            F::Expand,
            F::Depth,
            F::Limit,
            F::Json,
            F::Pretty,
            F::Output,
        ],
        examples: &[
            Example {
                args: &[
                    "--type",
                    "--project",
                    "tsconfig.json",
                    "src/host.ts:createRunHost",
                    "src/app.ts:12:8",
                ],
                summary: "A declaration's type and a use's, in one project load.",
            },
            Example {
                args: &[
                    "--type",
                    "--expand",
                    "--project",
                    "tsconfig.json",
                    "src/schema.ts:Conversation",
                ],
                summary: "A row for each member of a type, also of one that is inferred from a schema.",
            },
            Example {
                args: &[
                    "--type",
                    "--project",
                    "tsconfig.json",
                    "--at",
                    "src/host.ts:42:10",
                ],
                summary: "The type at a position the results print.",
            },
            Example {
                args: &[
                    "--type",
                    "--project",
                    "tsconfig.json",
                    "--name",
                    "createRunHost",
                    "--expand",
                    "--depth",
                    "2",
                    "--json",
                    "--direct",
                ],
                summary: "Two type edges of structure, as a document, loaded in this process.",
            },
        ],
        exits: &[
            ExitMeaning {
                code: 0,
                meaning: "A complete answer.",
            },
            ExitMeaning {
                code: 1,
                meaning: "A partial answer, an ambiguous or missing selection, an unsupported or unresolved target, an analysis failure, or a memory, time, depth, or output limit. Several selections exit with the highest code of any.",
            },
            SEMANTIC_FAILURES,
        ],
        related: &[OperationId::Show, OperationId::References],
        doc: "docs/types.md",
        repeat: RepeatedValue::Reject,
        pretty: Some(Pretty::WithJson),
        limits: &[MEMBERS, TYPE_CHARS, CANDIDATES],
    },
    Operation {
        id: OperationId::Constructs,
        name: "constructs",
        flag: Some(F::Constructs),
        summary: "List the object literals that construct the selected interface, class, or type alias in one explicit project, and the properties each does not certainly provide.",
        details: concat!(
            "--name takes --show's declaration containment selectors and FILE narrows the seeds; --at selects the declaration's name. By default the object literals of the searched files examined are those with a member naming a key the target declares, or with no named member ({}, or only spreads and computed names that are not literals). --all-literals examines every literal, as a target always does when an alternative has an index signature or is an empty object type or the global Object type: also those whose named members name only other keys, which construct the target, for example, under a type assertion such as {other: 1} as Options, beside a union member those keys choose, in a union context with a member accepting any key such as View | {}, or with an excess-property error. A site is one whose contextual type, as declared and as TypeScript discriminates it, is the target or one of its union alternatives, generic instantiations and aliases of intersections included; bases, intersection parts, and mapped forms such as Partial<T> are other types. Each site lists, per constructed alternative, its properties the literal lacks, quoted, marked ? when optional, absent or of unknown presence in the compiler's type of the literal (a spread of an optional property, an index signature, or any); this is not the runtime object. A literal spread into another literal belongs to that literal's site. --missing KEY keeps the sites that lack the string key KEY, compared exactly. Literals whose context cannot be established are gaps, and the coverage is partial. An import that leads nowhere is a gap too, wherever it is, since what it hides may be a site. Text prints the gaps of one cause as one line, as --references does, and JSON every one. A query runs under TSPARSE_MAX_MEMORY_MB (default ",
            default_memory_mb!(),
            " MiB) and TSPARSE_QUERY_TIMEOUT_MS (default ",
            default_timeout_ms!(),
            "), positive integers checked before any service starts; a service keeps the values it started with, and a limit failure exits the process that hit it."
        ),
        usage: &[
            "tsparse --constructs --project TSCONFIG (--at LINE:COLUMN FILE | --at FILE:LINE:COLUMN | --name NAME [FILE]) [--direct] [--missing KEY] [--all-literals] [--no-tests] [--file FILE] [--limit N|all] [--json [--pretty]] [--output OUTPUT]",
        ],
        flags: &[
            F::Project,
            F::Direct,
            F::At,
            F::Name,
            F::Missing,
            F::AllLiterals,
            F::NoTests,
            F::File,
            F::Limit,
            F::Json,
            F::Pretty,
            F::Output,
        ],
        examples: &[
            Example {
                args: &[
                    "--constructs",
                    "--project",
                    "tsconfig.json",
                    "--name",
                    "RunView",
                ],
                summary: "Every literal that builds a RunView, and the properties each lacks.",
            },
            Example {
                args: &[
                    "--constructs",
                    "--project",
                    "tsconfig.json",
                    "--name",
                    "RunView",
                    "--missing",
                    "lane",
                    "--no-tests",
                ],
                summary: "Only the sites outside tests and stories that do not certainly provide lane.",
            },
            Example {
                args: &[
                    "--constructs",
                    "--project",
                    "tsconfig.json",
                    "--at",
                    "src/views.ts:12:18",
                    "--file",
                    "src/fixtures.ts",
                    "--json",
                ],
                summary: "The type declared at a position, its sites in one file, as a document.",
            },
            Example {
                args: &[
                    "--constructs",
                    "--project",
                    "tsconfig.json",
                    "--name",
                    "Options",
                    "--all-literals",
                    "--json",
                    "-o",
                    "sites.json",
                ],
                summary: "Every literal examined, also those naming only keys Options does not declare; the whole document goes to a file.",
            },
        ],
        exits: &[
            ExitMeaning {
                code: 0,
                meaning: "A complete answer, including one with no site.",
            },
            ExitMeaning {
                code: 1,
                meaning: "A partial answer, an ambiguous or missing selection, an unsupported target, a --missing KEY the target does not declare, an analysis failure, or a memory, time, depth, or output limit.",
            },
            ExitMeaning {
                code: 2,
                meaning: "A usage error, a file that cannot be read or another I/O failure, an invalid position, a file outside the project, an internal failure, a service that cannot be started or reached, or a result that cannot be written.",
            },
        ],
        related: &[OperationId::Type, OperationId::References],
        doc: "docs/constructs.md",
        repeat: RepeatedValue::Reject,
        pretty: Some(Pretty::WithJson),
        limits: &[SITES, LACKS, GAPS, PLACES, CANDIDATES],
    },
    Operation {
        id: OperationId::CallPaths,
        name: "call-paths",
        flag: Some(F::CallPaths),
        summary: "Compare possible calls from entry points to one target and list its other callers.",
        details: "ENTRY and TARGET are selectors: NAME, exact or dotted, FILE:NAME, FILE:LINE, the innermost declaration around that line, or FILE:LINE:COLUMN. ENTRY may be a comma-separated list after one FILE:. Shared edges appear once. Branches show other calls made in functions along the paths. Evidence comes from authored calls in one value-flow solve over the searched project. Dispatch can combine callers and does not prove execution. Uncertain sites and missing modules make the answer partial, even when no path was found. Text prints the gaps of one cause as one line, as --references does, and JSON every one.",
        usage: &[
            "tsparse --call-paths --project TSCONFIG ENTRY [ENTRY ...] --to TARGET [--direct] [--limit N|all] [--json [--pretty]] [--output OUTPUT]",
        ],
        flags: &[
            F::Project,
            F::Direct,
            F::To,
            F::Limit,
            F::Json,
            F::Pretty,
            F::Output,
        ],
        examples: &[Example {
            args: &[
                "--call-paths",
                "--project",
                "tsconfig.json",
                "checkWorkflow",
                "launchWorkflow",
                "--to",
                "compileBind2",
            ],
            summary: "Trace two workflow routes to their compiler and find other callers.",
        }],
        exits: &[
            ExitMeaning {
                code: 0,
                meaning: "Complete comparison, possibly with no paths.",
            },
            ExitMeaning {
                code: 1,
                meaning: "Partial coverage, missing or ambiguous selection, refused target, or analysis failure.",
            },
            ExitMeaning {
                code: 2,
                meaning: "Usage, transport, internal, unreadable input, invalid position, or output failure.",
            },
        ],
        related: &[OperationId::References, OperationId::ValueFlow],
        doc: "docs/call-paths.md",
        repeat: RepeatedValue::Reject,
        pretty: Some(Pretty::WithJson),
        limits: &[CALL_EDGES, UNKNOWNS, GAPS, PLACES, CANDIDATES],
    },
    Operation {
        id: OperationId::ValueFlow,
        name: "value-flow",
        flag: Some(F::ValueFlow),
        summary: "Trace possible runtime identities through bindings, ordinary calls, function/class construction, object/function/class/instance fields, prototype lookup and array elements in one project.",
        details: "A path through a project function's locals returns to the call it entered by. Shared storage and dispatch through a parameter or field can combine callers. Witnesses show possible flows and do not prove execution. Authored private fields, methods, getters/setters and auto-accessors use lexical declaring-class identity and actual initialized receivers, including base state and replacement receivers. Private access does not use public prototype or unknown-key lookup. Private brand tests evaluate their receiver and produce computed boolean origins. Private field sites and witnesses carry key_kind=private and key_class declaring-location metadata; public strings and symbols retain their existing shape. Declaration roots project solved values without construction or accessor execution. Invalid brands retain located unsupported uncertainty. Follows lexical bindings, live imports, assignments, ordinary functions, object-literal methods and own accessors, receivers and lexical arrow this, identity-preserving expressions, the data fields of object literals and the elements of array literals. A field is one allocation and one exact key, shared by every alias: literal members, shorthand, =, ||=, &&= and ??= write it, and dot, literal-key or value-resolved element access reads it. Selecting a property access answers its value: what a read yields, or what a = target is assigned. Selecting an object literal's data member or shorthand answers its own field: every value stored under that key through any alias, and the reads of it. A field sink names its key and owning allocation. Object.prototype keys read external code even beside an own field; other absent keys add no origin. Each array literal owns one elements slot that every numeric key (one that round-trips through Number, such as 0, \"0\" or 1.5) addresses, so indices merge: arr[0] reports every value stored at any index of that array. Other keys, \"01\" and \"1.0\" included, are its named fields. Array.prototype and Object.prototype keys read external code, so calling one is an external call, except that push, map, filter, find, forEach, some, every, flatMap, slice, flat(), includes, indexOf, join, sort, reverse, at, shift, pop, findLast, findIndex, findLastIndex, unshift, splice, reduce and entries called on an array the project created (an array literal, a rest array, an entry_pair, or an array one of these returns) carry values as their ECMA-262 definitions do: push, unshift and splice add their arguments (splice its items) to the elements, a callback receives each element, its index and the array, and thisArg as this, sort's comparator two elements and reduce's callback the accumulator, which holds the initial value and every return and is the call's value, map, flatMap, filter, slice, splice and flat return a new array_method_result array, sort and reverse the array, find, findLast, at, shift and pop an element, entries an array_iterator of entry_pair index-element pairs, and the others a computed value or nothing (removal is not modeled); Array.from of a project array, Map, Set or iterator returns a new array_method_result of what iterating it yields, or of what its mapFn returns, and of any other value is an external call; arr.length stays computed. A direct new Map or new Set of the library global creates one map or set origin per site. Map.set and Set.add store arguments and return the receiver. Map.get reads stored values. Map.keys, values and entries return a map_iterator. Iteration yields keys, values or an index-insensitive entry_pair array. A Map itself yields pairs and a Set yields elements. On both collections has and delete produce computed booleans, clear has no value, and size is computed. The map_keys, map_values and set_elements sinks name their owning collection. Other built-in calls keep their external boundary. Admitted array length writes invoke shared implicit conversion hooks on the RHS, including dynamic keys, super stores and replacement receivers. Ordinary object length fields do not convert. Hook calls are conservative: no repetition/order simulation, numeric evaluation or element removal. An elements sink names its owning allocation and has no key; no selector addresses it directly. A trailing rest parameter holds one rest array per function, however many arguments a call passes: fixed arguments bind their parameters, and every extra argument of every call is an element of that array, its argument step carrying the argument's position; an external caller's arguments are unknown elements, never the array itself. Rest parameters TypeScript rejects (not last, followed by a comma, optional or with an initializer) stay deferred. A spread argument of an ordinary call, such as f(head, ...xs, tail), passes the elements of each array literal, rest array, template_strings array or template_raw array its operand holds, never the array: arguments before the first spread keep their exact position, while the spread's elements and every later argument may reach each parameter from the count of ordinary arguments before them on, plus the rest elements, through an argument step without a position; a spread's own values first pass a spread step. Map, Set and map_iterator spread arguments use the same iteration as a loop. Spreading an unmodeled value, a string included, may run iterator code: a located deferral at the spread, into which the operand escapes and whose unknown the parameters receive. An array whose Symbol.iterator lookup finds an own, inherited or accessor candidate, an unknown on its chain, an escape, or an unknown-key store whose possible keys include that symbol is a located deferral at the spread: the array escapes there and the yields take its unknown, beside its elements. An operand with no examined value, such as an external call's result (arr.slice()) or an unexamined global, carries its uncertainty at that call or identifier instead. A tagged template, such as tag`a${x}b`, is an ordinary call: the tag receives the site's template_strings array as argument 1 and each substitution unchanged, never converted to a string, as arguments 2 onward, and the call's value is what the tag returns (--at on the closing backtick selects it). Each site has one template_strings and one template_raw array, both located at the template's backticks and shared by every execution; the strings array's raw field holds the raw array, and both arrays' elements are the site's literal pieces as computed values, except that an invalid escape's cooked element is undefined. A tagged template in an optional chain, which TypeScript rejects, is deferred. A property read, write or delete whose base may be nullish throws a runtime TypeError and adds no unknown. A property read on an unmodeled or external receiver retains a located unknown; admitted primitive reads use wrapper termini and computed string own values. A write to one, such as a.__proto__[0] = f (which writes Array.prototype), may call a setter or change a shared prototype whatever it stores, so it retains located uncertainty and the stored value escapes there; it reaches no read of another object, because built-in objects are assumed unmodified, and a write to an unmodeled receiver escapes the stored value at the store and changes no read. The standard __proto__ getter reads the receiver's prototype links (a plain object's built-in prototype is an external value at the read), as does a dynamic read whose possible keys include __proto__. A dynamic store reaches the __proto__ setter only when its key may spell __proto__. Computations create new origins. Implicit undefined is excluded. Untagged substitutions use conversion hooks; primitive-only substitutions add no conversion calls. Object-literal methods and accessors support super properties through their lexical Object.prototype terminus and actual invocation this, including lexical arrows and moved methods. Home and receiver own fields are excluded from base lookup; absent known base keys are implicit undefined and built-ins remain external. A home's __proto__ literal or store changes its super lookup base, and super.__proto__ stores set the actual receiver's prototype links; escaped homes retain uncertainty. Deferred runtime forms, including the iteration of an unmodeled iterable, and objects or arrays escaping to external code, retain located uncertainty. External code is located where values cross, and an unknown is reported only where the selected flow reaches it: an external call's value is an entry at the call and its arguments and receiver exit there; a value retained by external code is reported at the call it was passed to; an escaped function is entered with unknown inputs at its escape sites and reaches its captures only through its body; an escaped object's storage, prototype link and keys are exchanged at its escape sites; each read of a binding with no examined definition has its own unknown and a write escapes at the write; each script-global binding has one unknown at its declaration, so in a script a call of a top-level function may be external, new of a top-level class may be an external construction and objects held by top-level bindings have escaped. A lookup whose chain visits an escaped or external origin other than the receiver sends the receiver and a stored value to one unknown at that read or store, and a get, set or in that visits one hands its key's string and symbol values there. Iteration, in tests and property reads of objects that never reached external code stay complete. A JSX element or fragment is the call the compiler's JSX transform emits for its file (the classic factory, from jsxFactory, reactNamespace or an @jsx pragma, or the automatic runtime's jsx, jsxs, jsxDEV or createElement, from jsxImportSource or an @jsxImportSource or @jsxRuntime pragma): a project factory receives the tag, one props object per element, the key and the children, an intrinsic tag is a string, and a factory outside the project makes the element an external call whose operands escape and whose value is unknown at the element; with jsx unset, preserve or react-native the element is an external construct located at it. A decorated class is modeled with its body; its decorators are one located deferral at its first decorator, where every decorator's value, the class, its prototype, each instance it constructs and each decorated member's initial value escape (with experimentalDecorators and emitDecoratorMetadata, so does every class the metadata of a decorated declaration names), and whose unknown the class binding receives. A direct eval (a call spelled eval) is a located deferral at the call whose domain is the environment of the call: every binding visible there, which it may read and, unless const or imported, write, and its function's this, arguments, new.target and home object; a sibling scope's bindings are not in it. A namespace import, export * as and import = require denote the module's namespace object, whose fields are its exports, and export default and export = expressions reach their importers. A literal import() of a module in the universe is an async_result at the call that resolves, wherever it is used, to the module's namespace (for a JSON module its value, for a module with export = its namespace and its value); for a module exporting then it is a deferral at the import where the namespace escapes. A class index signature emits nothing. A non-literal import() resolves to one summary namespace whose field k holds export k of every module exporting no then (--sources lists each module namespace), beside its own external unknown at the call; a promise not directly awaited lets the summary escape there, and a module exporting then escapes at that export. A JSX element whose factory is a bare eval, import or return is that construct at the element. A namespace holding only types adds nothing; an enum, const or not, or an instantiated namespace is one object for all its declarations, or the function or class it merges with, whose fields are its members and exports, each export's binding stored into its field and read back from it (an exported variable's or alias's references inside it are that field, and an alias of an exported function or class reads it); an enum's numeric keys hold its reverse mappings, computed; import x = N.y reads N.y as the emit's var x = N.y does, an enum member or external value included, and an exported one in a namespace is that namespace's field holding N.y's value. A name reads what TypeScript resolves it to: a namespace's exports are looked up as module members, so an exported alias of an enum member or a JSON value is invisible inside the namespace and its references read an outer name (or an undeclared one); a member of an enclosing enum read from a nested enum is that enum's field. An import x = A.b alias reads what its emit var x = A.b reads, the field A.b including a value a store put there, also through any import, export or namespace import of the alias; a call or tag of a name the emit qualifies (N.f() inside N) passes that object as this. Selecting a member declaration's name (an enum member under any name form, a namespace's exported declaration or export import alias) answers its field on the enum or namespace object, as an object-literal member does; selecting a binding's name (an import, an import = alias, a named JSON import, a namespace's own name) answers as a read of it, in both directions; a property-access name, an element access's ] and a call's ) answer that expression, never what its leading alias denotes; a name nothing reads is refused, never answered complete with nothing; two re-exports of one alias joined by export * are one binding. Where an import's value is one the binder cannot identify (a library member, a property of another value, a member an enum lacks), the read is a deferral at the name. A JSON module's value is one json_module origin, which its default and namespace imports and import = require give; every read of it yields that value and its unknown-key field, which every store into it reaches; a named import or re-export of one of its properties is an ordinary read of that property, and __proto__ stores and the lookup through its prototype are as on any object. Module answers are the same under every module format and esModuleInterop setting. No construct relates every runtime value to one unknown. Every runtime form has a row, a model or a located deferral; syntax without one fails the request as Internal, naming its kind and location. A private name where TypeScript rejects it is a deferral: as an expression its value is the unknown, as an element access's key it defers the access and its receiver escapes, on an object-literal member the member's value escapes and the object may hold the unknown under any key, as an object pattern's key the element is a deferral at the name, into which the matched value escapes, in a for…in, for await or catch head's pattern that pattern's deferral covers it, and as an enum member's name it defers the member at the name. A method or accessor in a destructuring target, which TypeScript rejects, is a deferral at the member: its function, a computed name's value and the object pattern's matched value escape there, and it binds and defines nothing. An array pattern, an array-literal spread and a for…of iterate their operand as a spread argument does: an array literal or rest array yields its elements, which every element of an array pattern receives (index-insensitive, so a tuple's positions mix), a rest element is a new rest array of them, and a default applies unless every iterated array literal defines its position (a leading element before any hole or spread) with a value written there directly, and an undefined element takes its default instead; iterating an unmodeled iterable is the located deferral at the pattern, spread or statement. The patterns of for…in, for await and catch heads, for await itself and using are located deferrals at their site: their operands escape there and the values they produce are its unknown. An object pattern element in a declaration, parameter or assignment is a read of its key on the matched value, getters invoked; its default applies only where that read may be undefined. Object rest is a new rest object holding the matched value's other own properties, and an object spread, a JSX spread attribute included, copies its operand's own properties as own data, getters invoked, so an own \"__proto__\" key stays a field. Both answer alike at every target. The pattern of a for…in, for await or catch head keeps the interim deferral. await is PromiseResolve: a promise whose constructor can only be the built-in gives its resolution without reading then, and any other value is resolved as an async return resolves it. An async return is thenable resolution: it reads then, getters included, and a returned promise gives its resolution only when its then and constructor can only be the built-ins. A then or constructor that may be project or external code, also one external code may define on an escaped object, makes the await or return a deferral there: the value escapes and its resolution is that unknown. Thrown values reach catch bindings across calls and through await. A catch binding always includes an external_code unknown for runtime and external exceptions. An escaped function or uncalled export can throw to external code at its entry site. Uncaught top-level values escape at the file, and unhandled rejections at the async function. A for…in key is computed. A generator call's value is a deferral at the call and its yields and returns escape at their sites; arguments escapes every argument at its site; new.target holds the constructed class or function, forwarded by super(…); import.meta, an identifier with no examined binding (undefined, globalThis, an undeclared name; a write to one escapes the stored value there) and a literal import() of a module outside the universe are external at their site; invalid forms and names without an exact spelling are located at their operation. Stores into unknown receivers, __proto__ stores and literals, external construction (located at the new or super call, or the class declaration for an implicit constructor), descriptor collisions, field initializers on external receivers, private-element failures and invalid heritage are located unknowns at their operation instead; __proto__ stores and literals set prototype links, and a null prototype leaves the chain empty, is what the standard getter yields and escapes with its owner. With-statements remain a binder refusal. Eager whole-universe collection remains; no performance improvement or completion of V5 is claimed. Every answer states the assumptions closed_project, unmodified_builtins (built-in objects keep their standard properties and prototypes, and external code does not change project objects that never reached it) and source_semantics (down-leveling, emit helpers and module-format interop are not modeled); an exported function, including one held in an exported object's field or array's elements, that the project never calls has external parameters and, for non-arrows, external this. The whole searched universe is examined on each request; use for exploratory questions, not in loops. Either bracket of a computed member name projects solved readable storage under the syntax-known or runtime key rules; a position inside the brackets selects the key expression, and --name lists no computed name. Ordinary object methods create distinct function origins in their literal's exact keyed field. Selecting a method declaration addresses that field, including its other stores; --returns addresses only that method's return slot. Property-reference calls and tags pass the actual object, function or modeled array to a non-arrow function's this destination through a receiver witness at the call, separate from argument numbering. Arrows retain their nearest enclosing non-arrow this slot, including returned and nested arrows; nested ordinary functions own another slot. Parentheses and erased wrappers preserve a call reference; comma, assignment, logical and conditional callee values do not. Free/global/boxed and top-level this stay located unknowns; an unused unknown receiver binding alone is not an effect. Async functions and generators are modeled functions that are not constructors: an async call's value is the function's async_result, located at the function, whose resolution its returns reach (--returns selects that slot), and a generator call's value is a deferral at the call. Own object-literal getters and setters at admitted public keys execute through ordinary calls. Reads invoke getters with the actual receiver and return through a getter witness; writes pass the assigned value to setters through setter and argument witnesses. Definitions keep descriptor callables out of property data, and setter returns never replace assignment values. Getter-only writes create no field; setter-only reads have implicit undefined and no origin. A getter has no parameters; a setter has one non-rest, non-optional parameter, an identifier or a destructuring pattern (its default and annotation use the existing rules; an object pattern reads the stored value's keys, and an array pattern iterates it), and an explicit this parameter is erased. An accessor TypeScript rejects (a getter with parameters, a setter without exactly one, or with an optional or rest one) is a deferral at its member that its field exchanges with. A getter/setter pair is supported. Select an access's name or closing ] for its result, or an admitted getter declaration with --returns for its own return slot. Setter --returns is refused. Accessor declaration names select the owning property’s readable value: --sources follows getter returns and --sinks their existing read destinations. Both names of a pair project the owning property's readable storage. Setter input stays separate; inspect its parameter or assignment. Setter-only roots are empty implicit undefined, with existing uncertainty preserved. Selection creates no call or receiver. Computed brackets select the field, interiors the key expression; computed names have no catalog entry. Descriptor collisions and replacement keep every candidate and exchange one unknown with the colliding field, which a store onto the key also writes, for the lookups that run after them: a replacement made later, such as a data definition over an accessor, is not seen by a lookup that already ran; noncomputed object-literal prototype initializers set the literal's prototype links; existing duplicate-member load failures remain whole failures. Built-in terminus uncertainty still applies, including an own getter named toString. Exported accessor functions use existing external entry; escaped objects retain located uncertainty at their escape sites.  Examined ordinary functions retain callable and receiver identity with exact own fields; numeric keys stay separate. Ordinary declarations/expressions own a distinct prototype origin, located at the whole function with function owner metadata and a constructor back-reference. Arrows and object methods/accessors acquire prototype data only through an explicit store. Prototype fields never become function fields; replacement includes old and new values. Function name/length reads are computed. Function.prototype and Object.prototype keys remain external even under shadows; call/apply/bind remain external calls. Writes to name/length and legacy caller/arguments are unsupported effects. Export/escape traversal preserves callable entry and owned-field uncertainty through prototype cycles. Use property-expression anchors; function/returns declaration roots stay unchanged and runtime stores add no catalog names. Ordinary new of an examined non-async, non-generator function declaration or expression shares fixed/rest/default/spread argument entry and passes its allocated instance as this. Each new site owns one instance origin and a constructed destination for admitted constructor values. Arrows and methods stay nonconstructible after prototype stores. The result keeps its instance plus object-valued explicit returns (functions, arrays and regexp objects included), excluding primitive returns; --returns still selects ordinary explicit returns. Internal prototype links follow object-valued constructor.prototype candidates, including replacement and late arrivals, without copying prototype identity into the instance. Primitive prototypes use Object.prototype fallback; unknown or unmodeled prototypes stay explicit. Exact lookup retains candidate fields and built-in uncertainty; inherited methods/getters/setters keep the original receiver and data writes target its own storage. Candidate branches accumulate without shadow pruning, so an automatic data branch can coexist with replacement accessors. Select new at its keyword or terminal closing parenthesis. Bound/native construction, non-well-known symbol identities and general descriptors remain deferred. Classes, decorated ones included, have distinct class/prototype identities and explicit or implicit constructor entry; class values reject ordinary calls and tags. Exact instance/static methods and accessors use prototype/class fields and actual receivers. Class/constructor --returns selects existing new-expression results without creating execution; select constructors with --at at their catalog anchor or constructor token, not --name. Callable-member roots retain ordinary field/return rules. Own static name/length definitions retain data/accessor values; class prototype stores are deferred. Ordinary public-key class fields and identifier parameter properties initialize actual instances through the shared construction receiver; static fields and blocks use the class, including lexical arrows. Effective TypeScript options decide own definitions versus assignments: definitions bypass setters, erased fields do not execute, and implicit undefined has no origin. Native parameter properties define an empty field then assign the lexical parameter; downlevel emit uses one value-bearing definition or assignment. Field declaration names and computed-name brackets select existing owning storage and later stores, including base replacements that receive derived initialization, excluding unrelated final returns and without constructing instances. Parameter uses stay lexical; field --returns is refused even for arrow values. Class inheritance resolves runtime constructor values and separate class/prototype chains, including late candidates. Implicit derived constructors forward arguments; super construction shares argument and receiver entry. Derived fields initialize base replacement receivers, without including unrelated final return objects. Exact class super reads, stores, methods and accessors use the lexical base and actual this, including static contexts and arrows. Field roots include actual subclass owners; selection invokes nothing. External bases retain external_code entry/escape; invalid heritage and null heritage/prototype chains are explicit unsupported boundaries. Exact public auto-accessors use distinct per-declaration backing storage on initialized receivers, through initialization, later assignments, inheritance and class super. Initialization bypasses inherited setters. Transformed static redirectors use the declaring class; ESNext native accessors use dynamic receivers, and false field semantics can force transformation when ordinary instance initializers hoist (anonymous ESNext classes retain this). Missing backing/brand cases are located unsupported boundaries after initializer propagation settles; earlier reads and writes replay when backing arrives. Runtime-key descriptor collisions and data definitions replacing existing accessors are located unsupported unknowns exchanged with the colliding field; existing whole duplicate-member loader failures remain unchanged. Declaration roots project existing readable storage without execution, report public keys and real owners, and keep field --returns refusal. Implicit undefined and erasure stay unchanged. Non-well-known symbol keys remain deferred. Element-access identifier/property keys with one string/number literal origin use its exact name; another origin widens permanently to dynamic. Other expressions are dynamic without constant evaluation. Dynamic reads include public fields/elements, getter results and built-in uncertainty; writes feed distinct unknown-key storage and array elements with setter/special-store effects. Exact reads and declaration projections include relevant unknown stores. Unknown-key field destinations have role unknown_key, an actual owner and no key; witnesses use unknown_key_store/unknown_key_load. Internal links, descriptor callables and generated backing are never public data. Computed public object/class data, methods, getters/setters, fields and auto-accessors use these same key rules. Definitions retain their own storage and initialization semantics; they do not become assignments. Dynamic data uses unknown-key storage, while descriptor callables and generated backing stay separate. Brackets project solved readable storage (including later alias writes), and the interior selects the key expression. Selection creates no calls or construction; method/getter returns and setter/field refusal rules remain unchanged. Computed __proto__ definitions are ordinary keys; the noncomputed object prototype-initializer form sets the literal's prototype links. Descriptor collisions and static definitions that may target the nonconfigurable class prototype property retain explicit uncertainty. Well-known symbol reads require the configured library global Symbol binding. Singleton symbol keys use distinct named storage; symbol fields and witness steps add key_kind symbol and display bracketed canonical names. Implicit instanceof looks up Symbol.hasInstance by RHS value and calls authored hooks with RHS as this and LHS as argument zero. Its result stays computed; hook transfers and effects remain. Reads retain inherited alternatives beside own definitions; stores stop only at own definitions that are guaranteed present (an object literal's own member or a class method or accessor, never deleted or escaped), so fields, stores and possibly deleted members also let inherited setters receive the store. Only the implicit Function.prototype hasInstance branch transfers and escapes nothing. Explicit built-in reads/calls, external RHS, opaque bases and escaped receiver state retain external uncertainty. Primitive RHS and noncallable hooks retain conservative uncertainty. Implicit conversions for untagged substitutions, non-mutating numeric/bitwise/shift/relational operators, unary plus/minus/tilde, admitted property keys and the in left operand call toPrimitive (one computed hint), valueOf and toString (zero arguments) with the candidate receiver. All three are called conservatively. Loose equality converts only when the opposite may be a non-null/undefined primitive or unknown, including late values. Primitive origins invoke nothing; RegExp literals use ordinary object conversion hooks. Operator results stay computed and hook returns do not refine key identity. Known void results cannot enable loose equality. Logical assignments share one key conversion and hint between their separate load and store. Tagged substitutions and strict/boolean/logical controls add no conversions. Built-in and external effects remain. Compound arithmetic (including exponentiation), bitwise and shift assignments and prefix/postfix increment/decrement read admitted references, convert and store computed values through ordinary assignment. Erased wrappers retain references. Compound/prefix results are the stored value; postfix returns a distinct computed old numeric origin, with role write_back marking the stored new origin at the same site. Real hook returns and operands do not replace computed results; located unknown dependencies remain. Flow-insensitive reads may retain original and stored candidates. One evaluated key shares its conversion/hint across load/store. Primitive reads admit known string, number, boolean, bigint and well-known symbol wrappers plus their union for computed origins. Exact built-in members are external; absent exact names contribute nothing. String length and valid UTF-16 indices are computed at the read, never input origins. Dynamic reads retain external uncertainty and possible string own values. Nullish receivers including void aliases throw and add no unknown; primitive writes keep explicit boundaries. RegExp literals retain literal identity with ordinary named/numeric/symbol fields and writable own lastIndex initialized to a stable computed origin. Prototype reads/calls stay external under shadows; getter-only prototype writes and nonconfigurable lastIndex definitions retain explicit boundaries. Class own overrides, actual receivers, private stamping and conversion hooks share object operations. Delete remains monotone without predicting success. No matcher, method summary or intrinsic RegExp constructor. Automatic iteration and disposal remain staged. Other symbol identities remain deferred; array destructuring is modeled. Unrepresentable names retain located boundaries and conservative storage. A slot that more than 256 distinct values reach keeps 256 and reports one too_many_values unknown at its own location. A later value stops there: its trace ends at the slot, an object's fields take the unknown and a function is entered with it. Flows onward carry it, an answer through the slot is partial and names it, and a call, store, spread or await that meets it names the slot too; select a value nearer the point of interest or read the helper.",
        usage: &[
            "tsparse --value-flow --project TSCONFIG (--at LINE:COLUMN FILE | --at FILE:LINE:COLUMN | --name NAME [FILE]) (--sources | --sinks) [--returns] [--direct] [--limit N|all] [--json [--pretty]] [--output OUTPUT]",
        ],
        flags: &[
            F::Project,
            F::Direct,
            F::At,
            F::Name,
            F::Sources,
            F::Sinks,
            F::Returns,
            F::Limit,
            F::Json,
            F::Pretty,
            F::Output,
        ],
        examples: &[
            Example {
                args: &[
                    "--value-flow",
                    "--project",
                    "tsconfig.json",
                    "--name",
                    "value",
                    "--sources",
                ],
                summary: "Origins of a named binding.",
            },
            Example {
                args: &[
                    "--value-flow",
                    "--project",
                    "tsconfig.json",
                    "--name",
                    "host.value",
                    "--sinks",
                ],
                summary: "Destinations of a nested binding.",
            },
            Example {
                args: &[
                    "--value-flow",
                    "--project",
                    "tsconfig.json",
                    "--at",
                    "src/app.ts:2:7",
                    "--sources",
                ],
                summary: "Select a runtime token by file and position.",
            },
            Example {
                args: &[
                    "--value-flow",
                    "--project",
                    "tsconfig.json",
                    "--at",
                    "2:7",
                    "src/app.ts",
                    "--sinks",
                ],
                summary: "Select a runtime token with a separate file operand.",
            },
            Example {
                args: &[
                    "--value-flow",
                    "--project",
                    "tsconfig.json",
                    "--at",
                    "src/app.ts:7:20",
                    "--sources",
                ],
                summary: "Origins a property read may yield, selected at its name.",
            },
            Example {
                args: &[
                    "--value-flow",
                    "--project",
                    "tsconfig.json",
                    "--name",
                    "identity",
                    "--returns",
                    "--sources",
                ],
                summary: "Origins returned by an ordinary function.",
            },
        ],
        exits: &[
            ExitMeaning {
                code: 0,
                meaning: "A complete runtime relationship answer, possibly empty.",
            },
            ExitMeaning {
                code: 1,
                meaning: "Partial coverage, missing or ambiguous selection, refused target, or an analysis failure.",
            },
            ExitMeaning {
                code: 2,
                meaning: "Usage, transport, internal, unreadable input, invalid position, or output failure.",
            },
        ],
        related: &[OperationId::Type, OperationId::References],
        doc: "docs/value-flow.md",
        repeat: RepeatedValue::Reject,
        pretty: Some(Pretty::WithJson),
        limits: &[RESULTS, UNKNOWNS, STEPS, CANDIDATES],
    },
    Operation {
        id: OperationId::Check,
        name: "check",
        flag: Some(F::Check),
        summary: "Check the syntax of one file, or with --project, after an edit, that the names in the changed files and in the files that import from them still resolve.",
        details: "With --project it reports the names that lead to no declaration, the imports that their module does not export, the modules that are missing and the imports that nothing uses: what TypeScript 7 reports of names and imports, under the project's options, and no type error, such as a missing property. Without FILE the changed files are those that git status reports in the repository of TSCONFIG, staged, unstaged and untracked; outside a repository FILE is required. Checked are these files and those that import a name from them, also through re-exports. After a deletion or a renaming every file with an import that leads nowhere is checked, and after a change of a global declaration every file. One row for each problem, the changed files first: FILE:LINE:COLUMN KIND NAME. KIND is unresolved_name; not_exported, with from and the module; missing_module, which names the module alone; or unused_import. After a ; stands why, where the name has a declaration of another meaning or in types that are not installed, then did you mean NAME where TypeScript suggests one, and exported by with up to 3 places of the project that export it, the nearest first. Places of one file with the same kind, name and module are one row, at the first of them, which ends in ; 5 places and counts as one. The last line, checked 3 changed files and 12 importers: 2 problems, counts all of them, also those that --limit cuts; then, where there are some, the names not judged, which a missing module would declare, with those modules; the problems elsewhere, in files that the change does not reach; and the changed TypeScript and JavaScript files that are not in the project. Without noUnusedLocals in the project unused imports are counted by themselves and are no problem. With --jsonl the last line is on stderr. code is TypeScript's, and suggestion the name after did you mean. --json prints one document with the rows and the counts. It and --jsonl have every place as a row of its own, and count places. The rows are input for --show -. A file that does not parse is reported on stderr as without --project, and then no name is checked. Without --project it checks the syntax of FILE, or of stdin where FILE is omitted or is -, and prints one line, ok: FILE parses as TypeScript 7 (jsx: off), or jsx: on, with - for stdin. JSX is on as when the file is parsed without an operation flag. It also fails, as TypeScript 7 does, on a namespace declared with module (TS1540); --pretty and --output change nothing then.",
        usage: &[
            "tsparse --check --project TSCONFIG [--direct] [--limit N|all] [--json [--pretty] | --jsonl] [--output OUTPUT] [FILE ...]",
            "tsparse --check [--tsx] [--pretty] [--output OUTPUT] [FILE|-]",
        ],
        flags: &[
            F::Project,
            F::Direct,
            F::Limit,
            F::Tsx,
            F::Json,
            F::Jsonl,
            F::Pretty,
            F::Output,
        ],
        examples: &[
            Example {
                args: &["--check", "--project", "tsconfig.json"],
                summary: "Whether the names in the files that git reports as changed, and in the files that import from them, still resolve.",
            },
            Example {
                args: &[
                    "--check",
                    "--project",
                    "tsconfig.json",
                    "src/app.ts",
                    "src/host.ts",
                ],
                summary: "The same for two files, whatever git reports.",
            },
            Example {
                args: &["--check", "src/app.ts"],
                summary: "Validate the syntax of one file, printing ok: src/app.ts parses as TypeScript 7 (jsx: off).",
            },
            Example {
                args: &["--check", "--tsx"],
                summary: "Validate stdin as TSX, printing ok: - parses as TypeScript 7 (jsx: on).",
            },
        ],
        exits: &[
            ExitMeaning {
                code: 0,
                meaning: "The file parses, or with --project there is no problem and every name was judged.",
            },
            ExitMeaning {
                code: 1,
                meaning: "A syntax error, as FILE:LINE:COLUMN: message on stderr (- for stdin). With --project also a problem, which an unused import is only where the project sets noUnusedLocals, a name that could not be judged, a FILE that is not in the project, or a project that is invalid, unsupported or over a limit.",
            },
            ExitMeaning {
                code: 2,
                meaning: "A usage error, also without FILE outside a git repository; an input that cannot be read; a service that cannot be started or reached; or a result that cannot be written.",
            },
        ],
        related: &[
            OperationId::Parse,
            OperationId::Definition,
            OperationId::References,
        ],
        doc: "docs/navigation.md",
        repeat: RepeatedValue::LastValue,
        pretty: Some(Pretty::WithJson),
        limits: &[PROBLEMS],
    },
    Operation {
        id: OperationId::ReplaceBody,
        name: "replace-body",
        flag: Some(F::ReplaceBody),
        summary: "Preview replacing the complete body of the selected function, method, constructor, accessor, or arrow function.",
        details: concat!(
            "FRAGMENT is the complete new body: a block { ... }, or an expression for an arrow function; a variable or property whose initializer is directly a function or arrow function has that function's body replaced. Selection is --show's, in FILE or, with --project, in the project's searched files; an ambiguous or missing selection changes nothing. ",
            preview_details!()
        ),
        usage: &[
            "tsparse --replace-body (--name NAME [FILE] | --at LINE:COLUMN FILE | --at FILE:LINE:COLUMN) --from FRAGMENT [--project TSCONFIG [--direct]] [--plan PLAN] [--limit N|all] [--json [--pretty]] [--output OUTPUT]",
        ],
        flags: EDIT_FLAGS,
        examples: &[
            Example {
                args: &[
                    "--replace-body",
                    "--name",
                    "start",
                    "src/host.ts",
                    "--from",
                    "body.ts",
                ],
                summary: "body.ts holds the complete new body, { ... }; prints the diff.",
            },
            Example {
                args: &[
                    "--replace-body",
                    "--project",
                    "tsconfig.json",
                    "--name",
                    "RunHost.start",
                    "--from",
                    "body.ts",
                    "--plan",
                    "start.plan.json",
                ],
                summary: "Save the previewed edit as a plan for --apply.",
            },
        ],
        exits: EDIT_EXITS,
        related: &[
            OperationId::InsertAfter,
            OperationId::EditBatch,
            OperationId::Apply,
        ],
        doc: "docs/editing.md",
        repeat: RepeatedValue::Reject,
        pretty: Some(Pretty::WithJson),
        limits: EDIT_LIMITS,
    },
    Operation {
        id: OperationId::InsertAfter,
        name: "insert-after",
        flag: Some(F::InsertAfter),
        summary: "Preview inserting complete statements after the statement the selected declaration designates.",
        details: concat!(
            "FRAGMENT holds complete statements, inserted after the statement the selected declaration designates (a binding's variable statement, a specifier's import or export) in its file, block, module block, or case clause. Where no declaration is named or anchored at the position, --at on a statement's first token selects that statement, so statements can be inserted after a statement in a statement list, such as an it(...) test or an expect(...) line. A selected callback is refused; when its innermost enclosing statement is in a statement list and --at on that statement's first token selects only that statement, the refusal names that position. Selection is --show's, in FILE or, with --project, in the project's searched files; an ambiguous or missing selection changes nothing. ",
            preview_details!()
        ),
        usage: &[
            "tsparse --insert-after (--name NAME [FILE] | --at LINE:COLUMN FILE | --at FILE:LINE:COLUMN) --from FRAGMENT [--project TSCONFIG [--direct]] [--plan PLAN] [--limit N|all] [--json [--pretty]] [--output OUTPUT]",
        ],
        flags: EDIT_FLAGS,
        examples: &[
            Example {
                args: &[
                    "--insert-after",
                    "--at",
                    "src/host.ts:3:7",
                    "--from",
                    "statements.ts",
                    "--json",
                ],
                summary: "Insert the statements in statements.ts after the statement declaring the name at 3:7, previewed as a document.",
            },
            Example {
                args: &[
                    "--insert-after",
                    "--at",
                    "src/host.test.ts:10:3",
                    "--from",
                    "new-test.ts",
                ],
                summary: "Insert after the statement whose first token is at 10:3, such as an it(...) test.",
            },
        ],
        exits: EDIT_EXITS,
        related: &[
            OperationId::ReplaceBody,
            OperationId::EditBatch,
            OperationId::Apply,
        ],
        doc: "docs/editing.md",
        repeat: RepeatedValue::Reject,
        pretty: Some(Pretty::WithJson),
        limits: EDIT_LIMITS,
    },
    Operation {
        id: OperationId::EditBatch,
        name: "edit-batch",
        flag: Some(F::EditBatch),
        summary: "Preview a JSON batch from a file or stdin (-), selecting in the original files.",
        details: concat!(
            "EDITS is {\"edits\": [...]} in a file or on stdin (-). Each entry has an operation and the fields on its line. For target give file and either name or at (LINE:COLUMN). A project name or FILE:LINE:COLUMN can omit file. A source is fragment (text) or from (path, or - if the batch is in a file).\n",
            "replace_body          target, source    Replace a callable's body, including its braces. An arrow can take an expression.\n",
            "insert_after          target, source    Insert statements after a declaration or statement.\n",
            "replace_text          target, old, new  Replace one exact match inside the declaration. Copy old from --show. Use an empty new to delete.\n",
            "replace_declaration   target, source    Replace the declaration, keeping its kind and name.\n",
            "insert_member         target, source    Add one property to an object or type.\n",
            "replace_member        target, source    Replace one property by key.\n",
            "delete_member         target, source    Remove the property whose exact key is the source.\n",
            "add_import            file, source      Add one named import. Supply the import statement.\n",
            "remove_import         file, source      Remove one named import matching module, alias and type markers.\n",
            "Project refactorings need --project. Use one kind per batch unless deleting declarations. Moves and renames take to instead of fragment or from.\n",
            "move_declaration      target, to        Move top-level declarations from one file to one new or existing file. Private helpers move, shared helpers gain export. Set \"reexport\":true to keep callers importing from the old file.\n",
            "remove_reexport       file, name        Remove a public name and redirect its importers to the declaring module.\n",
            "rename_symbol         target, to        Rename one lexical binding and its references to a strict-mode identifier.\n",
            "delete_declaration    target            Delete a symbol or use at on a statement's first token. Change remaining uses before or in this batch. Rows include optional deletion entries and work with --show -.\n",
            "All entries select in the original files. Paths are relative to the working directory. A refusal writes nothing. Review the diff and warnings. Save with --plan PLAN and write with tsparse --apply PLAN. Repeat with --limit all and the same input for the full preview."
        ),
        usage: &[
            "tsparse --edit-batch EDITS [--project TSCONFIG [--direct]] [--plan PLAN] [--limit N|all] [--json [--pretty]] [--output OUTPUT]",
        ],
        flags: &[
            F::Project,
            F::Direct,
            F::Plan,
            F::Limit,
            F::Json,
            F::Pretty,
            F::Output,
        ],
        examples: &[Example {
            args: &[
                "--edit-batch",
                "edits.json",
                "--project",
                "tsconfig.json",
                "--plan",
                "edits.plan.json",
            ],
            summary: "Prepare every edit in edits.json together and save the plan.",
        }],
        exits: &[
            PREVIEW,
            UNPREPARED,
            ExitMeaning {
                code: 2,
                meaning: "A usage error, a batch file that cannot be read or is not an edit batch, a fragment or file that cannot be read, an invalid position, a file outside the project, a service that cannot be started or reached, or a result or plan that cannot be written.",
            },
        ],
        related: &[
            OperationId::ReplaceBody,
            OperationId::InsertAfter,
            OperationId::Apply,
        ],
        doc: "docs/editing.md",
        repeat: RepeatedValue::Reject,
        pretty: Some(Pretty::WithJson),
        limits: &[
            CANDIDATES,
            NEW_PROBLEMS,
            EDIT_FILES,
            EDIT_USERS,
            Bounded {
                summary: "diff lines in total for project refactorings, per file for other edits",
                ..DIFF_LINES
            },
        ],
    },
    Operation {
        id: OperationId::ApplyPatch,
        name: "apply-patch",
        flag: Some(F::ApplyPatch),
        summary: "Apply a whole Codex patch from a file or stdin (-), or save it with --plan.",
        details: "Use *** Begin Patch and *** End Patch around *** Add File:, *** Delete File: or *** Update File: sections. An update may start with *** Move to:. After @@, prefix context with a space, removals with - and additions with +. *** End of File anchors the match at the end. Changes match original lines exactly or with trailing whitespace differences. Indentation matters. A space before @@ marks context. Unique matches may come in any order. Source order can resolve repeated matches. Changes may not overlap. Bare additions append. Narrow a change with @@ NAME, LINE, LINE:COLUMN, an exact test title or a source line. A declaration bounds the change, including adding, editing or removing comments directly above it. A second header searches inside the first. Give context for insertions under a header. Missing or ambiguous changes, syntax errors and occupied destinations refuse the batch. A miss finds the closest source ignoring indentation, marks differences including indentation with ! and shows up to 100 source lines in total. It gives the line of the new text if already present exactly once. TypeScript must parse after editing. Other UTF-8 files including JavaScript are marked not checked. With --project CONFIG, compare names before and after the write, including importers before or after the patch. Changing the selected configuration or one it extends checks the whole project. The last line counts changed TypeScript files outside the project separately. New name problems or a failed name check leave a successful write at exit 0. The last line gives their count or why names were not checked. No type check. --plan saves a new plan instead of applying and checks the proposal in memory. --output must also be new. Rows of changed declarations feed --show -. Name problems follow them before the outcome line. --json includes changes, diffs and with --project, nameProblems and notJudged or namesError. Keep other writers away during application.",
        usage: &[
            "tsparse --apply-patch PATCH [--project CONFIG] [--plan PLAN] [--limit N|all] [--json [--pretty]] [--output OUTPUT]",
        ],
        flags: &[F::Project, F::Plan, F::Limit, F::Json, F::Pretty, F::Output],
        examples: &[
            Example {
                args: &["--apply-patch", "-", "--project", "tsconfig.json"],
                summary: "Apply a patch from stdin and report any new name problems.",
            },
            Example {
                args: &[
                    "--apply-patch",
                    "changes.patch",
                    "--plan",
                    "edit.plan.json",
                    "--json",
                ],
                summary: "Save a plan and inspect the proposed diffs without editing files.",
            },
        ],
        exits: &[
            ExitMeaning {
                code: 0,
                meaning: "Applied, no change, or plan saved.",
            },
            ExitMeaning {
                code: 1,
                meaning: "A change does not apply or a target changed (unchanged).",
            },
            ExitMeaning {
                code: 2,
                meaning: "Usage, malformed patch, input or write failure. A failed write reports unchanged, rolled_back or recovery_required.",
            },
        ],
        related: &[
            OperationId::Apply,
            OperationId::EditBatch,
            OperationId::Show,
        ],
        doc: "docs/editing.md",
        repeat: RepeatedValue::Reject,
        pretty: Some(Pretty::WithJson),
        limits: &[NEW_PROBLEMS],
    },
    Operation {
        id: OperationId::Apply,
        name: "apply",
        flag: Some(F::Apply),
        summary: "Write a saved plan's exact bytes, after checking original files and absent destinations.",
        details: "Writes exactly the bytes --plan saved. Installs replacements, creations, deletions and moves, restoring earlier changes if a later one fails, and reports the effect on the files. Keep other writers away from the files while applying. A plan records absolute paths so it applies from any directory. For moves, re-export removals, declaration deletions and renames it prepares the original request again in the current project. A different result stops the write and prints a command for a fresh plan. Patches and other edits need no project at apply time. --output is written only as a new file, never as a file the plan names.",
        usage: &["tsparse --apply PLAN [--json [--pretty]] [--output OUTPUT]"],
        flags: &[F::Json, F::Pretty, F::Output],
        examples: &[
            Example {
                args: &["--apply", "start.plan.json"],
                summary: "Apply a reviewed plan.",
            },
            Example {
                args: &["--apply", "start.plan.json", "--json", "-o", "applied.json"],
                summary: "Report the outcome and the effect on the files as a document in a new file.",
            },
        ],
        exits: &[
            ExitMeaning {
                code: 0,
                meaning: "Every change installed (effect applied), or a plan that changes nothing (no_change).",
            },
            ExitMeaning {
                code: 1,
                meaning: "A plan another build wrote or whose edits no longer give its text, or the files or the project edit changed since preparing (effect unchanged), which preparing again resolves; or a structural plan that records a file it refuses, such as a JavaScript file (Unsupported, naming the file).",
            },
            ExitMeaning {
                code: 2,
                meaning: "A usage error; a plan that cannot be read or is not a plan; a file that cannot be read, a staging failure, or a failed first replacement (unchanged); a later failure after which every file was restored (rolled_back); a file that could not be restored (recovery_required); or a result that cannot be written.",
            },
        ],
        related: &[
            OperationId::ReplaceBody,
            OperationId::InsertAfter,
            OperationId::EditBatch,
            OperationId::ApplyPatch,
        ],
        doc: "docs/editing.md",
        repeat: RepeatedValue::Reject,
        pretty: Some(Pretty::WithJson),
        limits: &[],
    },
    Operation {
        id: OperationId::Parse,
        name: "parse",
        flag: None,
        summary: "With no operation flag: parse one TypeScript file, or stdin, into a compiler-style JSON AST.",
        details: "Reads stdin when FILE is omitted or is -. A .tsx, .jsx, .js, .mjs, or .cjs file name, in any case, enables JSX, as --tsx does for stdin, and a JavaScript file name also rejects TypeScript-only syntax, such as a type annotation, as TypeScript does in a JavaScript file. The AST has TypeScript's node kinds and positions; a syntax error is FILE:LINE:COLUMN: message on stderr, with a one-based line and UTF-16 column. --check validates the syntax without an AST.",
        usage: &["tsparse [--tsx] [--pretty] [--output OUTPUT] [FILE|-]"],
        flags: &[F::Tsx, F::Pretty, F::Output],
        examples: &[
            Example {
                args: &["--pretty", "example.ts"],
                summary: "Print the indented AST of example.ts.",
            },
            Example {
                args: &["-o", "view.ast.json", "view.tsx"],
                summary: "Write the AST to a file; the .tsx name enables JSX.",
            },
        ],
        exits: &[
            ExitMeaning {
                code: 0,
                meaning: "The AST was written.",
            },
            ExitMeaning {
                code: 1,
                meaning: "A syntax error, as FILE:LINE:COLUMN: message on stderr (- for stdin).",
            },
            ExitMeaning {
                code: 2,
                meaning: "A usage error, an input that cannot be read as UTF-8, or a result that cannot be written.",
            },
        ],
        related: &[OperationId::Outline, OperationId::Show, OperationId::Check],
        doc: "docs/ast-json.md",
        repeat: RepeatedValue::LastValue,
        pretty: Some(Pretty::Alone),
        limits: &[],
    },
    Operation {
        id: OperationId::ReferencesStatus,
        name: "references-status",
        flag: Some(F::ReferencesStatus),
        summary: "Report the state of the project's service; it loads nothing, does not check freshness, and does not extend the service's idle time.",
        details: concat!(
            service_administration!(),
            " On macOS and Linux, project queries reuse one service per configuration spelling and build, started automatically, which reloads the project when its inputs change. Status prints running: with the service's pid, generation (the number of snapshots it has published), build, idle timeout, and the idle time it has left, then limits: with the TSPARSE_MAX_MEMORY_MB and TSPARSE_QUERY_TIMEOUT_MS it started with; or no service: TSCONFIG. --json prints the document instead: running, pid, generation, build, limits (max_memory_mb, query_timeout_ms), idle_secs, idle_remaining_secs, and started_unix; without a service running is false, generation 0, and every other field null; --pretty, with or without --json, prints it indented. It reads only the private runtime directory, owned by this user with mode 0700: ",
            runtime_directory!(),
            ". Environments that choose different runtime directories, such as a shell and a sandbox with another TMPDIR, have separate services; the same TSPARSE_SERVICE_DIR in both shares one."
        ),
        usage: &[
            "tsparse --references-status --project TSCONFIG [--json] [--pretty] [--output OUTPUT]",
        ],
        flags: STATUS_FLAGS,
        examples: &[
            Example {
                args: &["--references-status", "--project", "tsconfig.json"],
                summary: "Whether the service runs, and its pid, generation, build, idle time, and limits.",
            },
            Example {
                args: &[
                    "--references-status",
                    "--project",
                    "tsconfig.json",
                    "--pretty",
                ],
                summary: "The status document, indented.",
            },
        ],
        exits: &[
            ExitMeaning {
                code: 0,
                meaning: "The status, also when no service is running.",
            },
            ExitMeaning {
                code: 2,
                meaning: "A usage error, a runtime directory that is not private, a service that cannot be reached, or a result that cannot be written.",
            },
        ],
        related: &[OperationId::ReferencesStop, OperationId::ReferencesServe],
        doc: "docs/references.md",
        repeat: RepeatedValue::LastValue,
        pretty: Some(Pretty::Alone),
        limits: &[],
    },
    Operation {
        id: OperationId::ReferencesStop,
        name: "references-stop",
        flag: Some(F::ReferencesStop),
        summary: "Stop the project's service and release its cache.",
        details: concat!(
            service_administration!(),
            " It prints stopped: pid N when it stopped a service, or no service: TSCONFIG when none was running, on stdout. The next project query starts a new service. A service keeps the TSPARSE_MAX_MEMORY_MB and TSPARSE_QUERY_TIMEOUT_MS it started with, so stop it after changing them; --doctor --project TSCONFIG reports a service whose limits differ from this environment's. It reads only the runtime directory, which TSPARSE_SERVICE_DIR and TMPDIR choose."
        ),
        usage: &["tsparse --references-stop --project TSCONFIG"],
        flags: SERVICE_FLAGS,
        examples: &[Example {
            args: &["--references-stop", "--project", "tsconfig.json"],
            summary: "Release the service and its cache, printing stopped: pid N or no service: tsconfig.json.",
        }],
        exits: &[
            ExitMeaning {
                code: 0,
                meaning: "The service stopped, or none was running.",
            },
            ExitMeaning {
                code: 2,
                meaning: "A usage error, a runtime directory that is not private, or a service that cannot be reached or stopped.",
            },
        ],
        related: &[OperationId::ReferencesStatus, OperationId::ReferencesServe],
        doc: "docs/references.md",
        repeat: RepeatedValue::LastValue,
        pretty: None,
        limits: &[],
    },
    Operation {
        id: OperationId::ReferencesServe,
        name: "references-serve",
        flag: Some(F::ReferencesServe),
        summary: "Run the project's service in the foreground, for a supervisor, until it is idle.",
        details: concat!(
            service_administration!(),
            " A service exits after TSPARSE_SERVICE_IDLE_SECS idle seconds (default ",
            default_idle_secs!(),
            "). Its runtime directory is ",
            runtime_directory!(),
            ": owned by this user with mode 0700, and short enough for a socket path of about 100 bytes; a project query passes the directory it chose to the service it starts. Its queries run under TSPARSE_MAX_MEMORY_MB (default ",
            default_memory_mb!(),
            " MiB) and TSPARSE_QUERY_TIMEOUT_MS (default ",
            default_timeout_ms!(),
            "); a limit failure exits the service and the next request starts a replacement, and memory sampling can overshoot. After a load or refresh, a --references search, a --constructs search, or a --value-flow request, the service returns free memory to the system on a separate thread. It sends the --value-flow reply before freeing the solver and graph. The next request waits for that cleanup, which can take several seconds on a large project. This queue time counts toward the client wait and falls outside the next query’s watchdog. TSPARSE_SERVICE_IDLE_SECS, TSPARSE_MAX_MEMORY_MB, and TSPARSE_QUERY_TIMEOUT_MS must each be a positive integer. It prints nothing but a failure."
        ),
        usage: &["tsparse --references-serve --project TSCONFIG"],
        flags: SERVICE_FLAGS,
        examples: &[Example {
            args: &["--references-serve", "--project", "tsconfig.json"],
            summary: "Serve in this terminal, printing any startup failure.",
        }],
        exits: &[
            ExitMeaning {
                code: 0,
                meaning: "The service exited when idle or stopped, or another process already serves the project.",
            },
            ExitMeaning {
                code: 1,
                meaning: "A query exceeded TSPARSE_MAX_MEMORY_MB or TSPARSE_QUERY_TIMEOUT_MS: the service answered it with that failure and exited, and the next request starts a replacement.",
            },
            ExitMeaning {
                code: 2,
                meaning: "A usage error, an invalid TSPARSE_* variable, a runtime directory that cannot be created or is not private, or a failure before the service listens, such as a project that fails to load.",
            },
        ],
        related: &[OperationId::ReferencesStatus, OperationId::ReferencesStop],
        doc: "docs/references.md",
        repeat: RepeatedValue::LastValue,
        pretty: None,
        limits: &[],
    },
    Operation {
        id: OperationId::Doctor,
        name: "doctor",
        flag: Some(F::Doctor),
        summary: "Check project prerequisites without starting a service. Add --load to test project loading.",
        details: "Checks, in order: build (the version, build stamp, platform, and whether the project service, --apply, and memory monitoring work here, and on Linux with glibc what /proc shows of this process's transparent huge pages (THP allowed, heap advised, kB on huge pages), where a THP-disable flag that could not be cleared or a state that cannot be read is a finding, and what a service it starts is given: GLIBC_TUNABLES=glibc.malloc.hugetlb=1 unless the environment sets GLIBC_TUNABLES); environment (each TSPARSE_* variable, its value or default, and each invalid value); runtime directory (its path and the rule that chose it, which a finding also names before its failure unless no directory could be chosen, as for a configuration whose service cannot be named or a TSPARSE_SERVICE_DIR that cannot be made absolute: TSPARSE_SERVICE_DIR, TMPDIR/tsparse-UID, or /tmp/tsparse-UID with why TMPDIR was not used; that it is a private directory of this user's with mode 0700, which can be written unless the service runs already, or does not exist yet; and the length of its socket paths beside the longest a socket address holds). With --project: configuration (the spelling as given, its absolute form, and that it can be read; another spelling of the same file has its own service); compatibility (the TypeScript package installed nearest the configuration, by its manifest and version, or none; the dialect it selects, TypeScript 5.6 for any 5.x and TypeScript 7 otherwise, with validated for 5.6.3 only for a 5.x other than 5.6.3; TypeScript 7.0.2 as the semantic authority; and the standard library's source; a manifest that is unreadable or names no version is a finding, as loading would fail); service (no service, with any startup diagnostic an earlier start left, which the next start removes; or its pid, generation, build, idle timeout and the time it has left, and when it started); and service limits (the TSPARSE_MAX_MEMORY_MB and TSPARSE_QUERY_TIMEOUT_MS it started with beside this environment's, since a service keeps the environment it started with; and on Linux with glibc, for a running service, service huge pages (what /proc shows of it: THP allowed, heap advised, kB on huge pages; THP still disabled means the service could not clear its flag, a finding whose remedy is a foreground --references-serve, which prints why). Use --load with --project to load and bind through the service, starting it if needed. The project load check reports the failing stage and whether coverage is partial or unavailable. A partial finding gives the unresolved count and one dependency path with its importer, position and specifier. For a missing type definition file the finding says whether to install the project's packages, to change typeRoots, which can keep an installed file from being found, or to correct what names it. The service checks for changed inputs, including newly created modules, before reusing a failure. Each check is one line, CHECK: detail; a finding adds its why and next lines, and a last line says ok: N checks pass or findings: and the checks with one. A check that cannot be performed is a finding. --json prints one document with an entry per check: name, status (pass or finding), detail, and a finding's why, next.argv, or remedy. A project load finding adds stage and coverage, plus unresolved, importer, position, specifier and path for partial coverage. Every transport failure of a project query ends with the doctor's command for its configuration. Directory creation/inspection and lock failures also name writable TMPDIR/TSPARSE_SERVICE_DIR remedies, including why TMPDIR was skipped; privacy failures instead name a permission or ownership remedy such as chmod 700. The runtime directory check writes nothing: it finds a read-only mount, and not a sandbox that refuses writes by another rule.",
        usage: &["tsparse --doctor [--project TSCONFIG [--load]] [--json [--pretty]]"],
        flags: &[F::Project, F::Load, F::Json, F::Pretty],
        examples: &[
            Example {
                args: &["--doctor"],
                summary: "The build, the environment, and the runtime directory.",
            },
            Example {
                args: &["--doctor", "--project", "tsconfig.json", "--json"],
                summary: "Check prerequisites and service status without loading the project.",
            },
            Example {
                args: &["--doctor", "--project", "tsconfig.json", "--load"],
                summary: "Load the project and diagnose a blocked dependency path and its effect on coverage.",
            },
        ],
        exits: &[
            ExitMeaning {
                code: 0,
                meaning: "Every check passes.",
            },
            ExitMeaning {
                code: 1,
                meaning: "A check found something, or could not be performed.",
            },
            ExitMeaning {
                code: 2,
                meaning: "A usage error, or a report that cannot be written.",
            },
        ],
        related: &[OperationId::ReferencesStatus, OperationId::ReferencesStop],
        doc: "docs/references.md",
        repeat: RepeatedValue::Reject,
        pretty: Some(Pretty::WithJson),
        limits: &[],
    },
];

#[cfg(test)]
mod tests {
    use super::{
        EXIT_CODES, FLAGS, FlagId, GLOBAL_FLAGS, Kind, OPERATIONS, OUTPUT_FLAGS, OperationId,
        Pretty, Repeat, accepting, flag, nearest, selected_by,
    };
    use crate::cli::command_line;
    use std::iter::once;
    use std::path::Path;

    #[test]
    fn each_entry_stands_at_its_id() {
        for (index, flag) in FLAGS.iter().enumerate() {
            assert_eq!(flag.id as usize, index, "{}", flag.name);
        }
        for (index, operation) in OPERATIONS.iter().enumerate() {
            assert_eq!(operation.id as usize, index, "{}", operation.name);
        }
    }

    /// One spelling names one flag, so no flag is a switch in one entry and
    /// takes a value in another.
    #[test]
    fn every_spelling_names_one_flag() {
        let spellings: Vec<&str> = FLAGS
            .iter()
            .flat_map(|flag| once(flag.name).chain(flag.aliases.iter().copied()))
            .collect();
        for spelling in &spellings {
            assert_eq!(
                spellings.iter().filter(|other| other == &spelling).count(),
                1,
                "{spelling}"
            );
            assert!(flag(spelling).is_some(), "{spelling}");
        }
        for entry in &FLAGS {
            assert!(entry.name.starts_with("--"), "{}", entry.name);
            for alias in entry.aliases {
                assert!(alias.len() == 2 && alias.starts_with('-'), "{alias}");
            }
            assert!(!entry.summary.is_empty(), "{}", entry.name);
            // A value's repeat is its operation's question; a switch's never is.
            assert_eq!(
                matches!(entry.kind, Kind::Value(_)),
                entry.repeat == Repeat::PerOperation,
                "{}",
                entry.name
            );
        }
        for operation in &OPERATIONS {
            assert_eq!(
                OPERATIONS
                    .iter()
                    .filter(|other| other.name == operation.name)
                    .count(),
                1,
                "{}",
                operation.name
            );
        }
    }

    #[test]
    fn every_flag_is_accepted_and_each_operation_flag_selects_its_operation() {
        for entry in &FLAGS {
            assert!(accepting(entry.id).next().is_some(), "{}", entry.name);
        }
        assert_eq!(
            OPERATIONS
                .iter()
                .filter(|operation| operation.flag.is_none())
                .map(|operation| operation.id)
                .collect::<Vec<_>>(),
            [OperationId::Parse]
        );
        for operation in &OPERATIONS {
            if let Some(own) = operation.flag {
                assert_eq!(selected_by(own).map(|o| o.id), Some(operation.id));
                assert!(!operation.flags.contains(&own), "{}", operation.name);
            }
            for &accepted in operation.flags {
                assert!(!GLOBAL_FLAGS.contains(&accepted), "{}", operation.name);
                // An accepted flag selects no other operation, so the
                // operations the flags name are the ones a request runs.
                assert!(
                    selected_by(accepted).is_none_or(|selected| selected.id == operation.id),
                    "{}: {accepted}",
                    operation.name
                );
            }
            // Selection is unambiguous: no other operation takes this one's
            // flag while this one takes the other's.
            for other in OPERATIONS.iter().filter(|other| other.id != operation.id) {
                if let (Some(own), Some(theirs)) = (operation.flag, other.flag) {
                    assert!(
                        !(operation.accepts(theirs) && other.accepts(own)),
                        "{} and {}",
                        operation.name,
                        other.name
                    );
                }
            }
        }
        for &global in GLOBAL_FLAGS {
            assert!(OPERATIONS.iter().all(|operation| operation.accepts(global)));
        }
    }

    /// Contract assertion 3, and what help prints of each operation.
    #[test]
    fn every_operation_has_a_summary_usage_examples_related_operations_and_a_document() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        for operation in &OPERATIONS {
            let name = operation.name;
            assert!(!operation.summary.is_empty(), "{name}");
            assert!(!operation.summary.contains('\n'), "{name}");
            assert!(!operation.details.is_empty(), "{name}");
            // Codes in order, each once, each one the program uses; every
            // operation can succeed and can fail to be asked.
            let codes: Vec<u8> = operation.exits.iter().map(|exit| exit.code).collect();
            assert!(codes.is_sorted_by(|a, b| a < b), "{name}: {codes:?}");
            assert!(
                codes.first() == Some(&0) && codes.last() == Some(&2),
                "{name}"
            );
            for exit in operation.exits {
                assert!(!exit.meaning.is_empty(), "{name}: {}", exit.code);
            }
            assert!(!operation.usage.is_empty(), "{name}");
            for line in operation.usage {
                assert!(line.starts_with("tsparse "), "{name}: {line}");
                if let Some(own) = operation.flag {
                    assert!(line.contains(&format!("{own} ")), "{name}: {line}");
                }
            }
            assert!(!operation.examples.is_empty(), "{name}");
            for example in operation.examples {
                assert!(!example.summary.is_empty(), "{name}: {:?}", example.args);
            }
            assert!(!operation.related.is_empty(), "{name}");
            assert!(!operation.related.contains(&operation.id), "{name}");
            assert!(
                root.join(operation.doc).is_file(),
                "{name}: {}",
                operation.doc
            );
        }
    }

    #[test]
    fn usage_names_only_flags_its_operation_accepts() {
        for operation in &OPERATIONS {
            for line in operation.usage {
                for word in line.split(|c: char| c.is_whitespace() || "[]()|".contains(c)) {
                    if word.len() > 1 && word.starts_with('-') {
                        let named = flag(word).unwrap_or_else(|| panic!("{line}: {word}"));
                        assert!(operation.accepts(named.id), "{line}: {word}");
                    }
                }
            }
        }
    }

    #[test]
    fn exit_codes_are_each_code_once_in_order() {
        let codes: Vec<u8> = EXIT_CODES.iter().map(|exit| exit.code).collect();
        assert_eq!(codes, [0, 1, 2]);
    }

    /// The output flags the help index names once are shared by several
    /// operations, each of which lists them; only `--help` and `--version`
    /// are global (decisions.md, step 2).
    #[test]
    fn output_flags_are_shared_and_not_global() {
        for &output in OUTPUT_FLAGS {
            assert!(!GLOBAL_FLAGS.contains(&output), "{output}");
            assert!(selected_by(output).is_none(), "{output}");
            assert!(accepting(output).count() > 1, "{output}");
        }
    }

    /// The printed shell command must preserve every example argument,
    /// including JSON values containing quotes and spaces.
    #[test]
    fn every_example_reads_as_written() {
        for operation in &OPERATIONS {
            for example in operation.examples {
                let command = command_line::render(example.args);
                let output = std::process::Command::new("sh")
                    .args(["-c", &format!("printf '%s\\0' {command}")])
                    .output()
                    .unwrap();
                assert!(output.status.success(), "{command}");
                let text = String::from_utf8(output.stdout).unwrap();
                assert_eq!(
                    text.split_terminator('\0').collect::<Vec<_>>(),
                    example.args,
                    "{command}"
                );
            }
        }
    }

    /// The examples teach the shapes callers get wrong: `--at
    /// FILE:LINE:COLUMN` beside `--at LINE:COLUMN FILE`, a bare name beside
    /// a dotted one, a `--from` file holding a complete body, and `--pretty`
    /// alone wherever it stands alone on output.
    #[test]
    fn examples_teach_the_failure_prone_shapes() {
        let value = |args: &[&'static str], flag: FlagId| {
            args.iter()
                .position(|arg| *arg == flag.flag().name)
                .map(|index| args[index + 1])
        };
        for id in [OperationId::Show, OperationId::References] {
            let examples = id.operation().examples;
            let at: Vec<(&str, bool)> = examples
                .iter()
                .filter_map(|example| {
                    let at = value(example.args, FlagId::At)?;
                    let operand = example
                        .args
                        .iter()
                        .zip(example.args.iter().skip(1))
                        .any(|(before, arg)| *before == at && !arg.starts_with('-'));
                    Some((at, operand))
                })
                .collect();
            assert!(
                at.iter()
                    .any(|&(at, operand)| at.matches(':').count() == 2 && !operand),
                "{id:?} FILE:LINE:COLUMN"
            );
            assert!(
                at.iter()
                    .any(|&(at, operand)| at.matches(':').count() == 1 && operand),
                "{id:?} LINE:COLUMN FILE"
            );
            let names: Vec<&str> = examples
                .iter()
                .filter_map(|example| value(example.args, FlagId::Name))
                .collect();
            assert!(names.iter().any(|name| !name.contains('.')), "{id:?}");
            assert!(names.iter().any(|name| name.contains('.')), "{id:?}");
        }
        assert!(
            OperationId::ReplaceBody
                .operation()
                .examples
                .iter()
                .any(|example| value(example.args, FlagId::From).is_some()
                    && example.summary.contains("{ ... }"))
        );
        // An operation states where --pretty is valid exactly when it takes
        // it; stop and serve print no document for it to indent.
        for operation in &OPERATIONS {
            assert_eq!(
                operation.pretty.is_some(),
                operation.accepts(FlagId::Pretty),
                "{}",
                operation.name
            );
        }
        for operation in OPERATIONS
            .iter()
            .filter(|operation| operation.pretty == Some(Pretty::Alone))
        {
            assert!(
                operation.examples.iter().any(|example| {
                    example.args.contains(&FlagId::Pretty.flag().name)
                        && !example.args.contains(&FlagId::Json.flag().name)
                }),
                "{}",
                operation.name
            );
        }
    }

    /// An operation takes `--limit` exactly when it bounds a list, each list
    /// once for each thing it bounds, with a positive default.
    #[test]
    fn every_operation_that_bounds_a_list_takes_limit() {
        for operation in &OPERATIONS {
            assert_eq!(
                operation.accepts(FlagId::Limit),
                !operation.limits.is_empty(),
                "{}",
                operation.name
            );
            for (index, bounded) in operation.limits.iter().enumerate() {
                assert!(bounded.default > 0, "{}", operation.name);
                assert!(!bounded.summary.is_empty(), "{}", operation.name);
                assert!(
                    operation.limits[..index]
                        .iter()
                        .all(|earlier| (earlier.list, earlier.summary)
                            != (bounded.list, bounded.summary)),
                    "{}",
                    operation.name
                );
            }
        }
    }

    /// The suggestion offers registered names, never an alias.
    #[test]
    fn the_nearest_flag_is_a_close_name() {
        for (spelling, name) in [
            ("--ouput", "--output"),
            ("--Apply", "--apply"),
            ("-help", "--help"),
        ] {
            assert_eq!(
                nearest(spelling).map(|flag| flag.name),
                Some(name),
                "{spelling}"
            );
        }
        for spelling in ["-O", "-H", "-v", "--frobnicate", "--"] {
            assert!(nearest(spelling).is_none(), "{spelling}");
        }
    }
}

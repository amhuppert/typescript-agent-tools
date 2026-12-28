//! The one delivery policy: how every outcome of a query reaches stdout,
//! stderr, the `-o` file, and the exit status, whether file navigation, a
//! project loaded in this process, or the project's service answered it.
//!
//! | Format | Result (complete exit 0, partial exit 1) | Selection or analysis failure (exit 1 or 2) |
//! | --- | --- | --- |
//! | text (the default) | text to stdout or `-o` | diagnostic to stderr |
//! | JSON (`--json`) | document to stdout or `-o` | document to stdout or `-o` |
//!
//! A read that selects no one declaration and prints the source its retry
//! would is a result that exits 1; without source it is a diagnostic
//! (`super::navigation::show`).
//!
//! A reference answer with `--pretty` and no `--json` keeps its indented
//! document in place of its text, for a selection as for a result, while
//! an analysis failure stays a diagnostic (decisions.md, step 4).
//!
//! Ambiguous and missing selections (`UNSELECTED`), partial results
//! (`PARTIAL`), and syntax errors (`SYNTAX_ERROR`) exit 1; an analysis
//! failure exits with the code of its kind (`failure_code`), which a
//! process a query's limit stops also exits with. Editing adds rejected edits
//! (`REJECTED`), plans that cannot be loaded (`load_failure_code`), and the
//! effects of applying (`applied_code`); its text results and diagnostics
//! and its documents follow the same table. A document is never accompanied by
//! stderr output, and a diagnostic never creates or replaces the `-o` file.
//!
//! An outline's text is rows and nothing else, so that a pipe gets only rows.
//! What they leave out is a notice (`Text::notice`), which goes to stderr
//! and changes no exit code; those of cut reference searches do too. The
//! outlines of a request are one list (`Stream`): the rows of those that
//! succeeded, with the notices and diagnostics of all on stderr, and the
//! highest exit code.
//!
//! A reader that closes stdout early, as `head` does, had what it wanted: a
//! query ends quietly, with the exit code of what it did until then. An edit
//! reports it (`try_deliver`), since what it did must be known, and so do
//! help, the parser and the service commands (`write_output`).
//!
//! A failure that leaves no outcome to deliver is a [`Failure`], whose
//! category decides its exit code (`category_code`) and its channel
//! (`fail`): in text, `CODE: message` and its detail lines on stderr; with
//! `--json`, one document, a usage failure's on stdout and never `-o`, and
//! any other's where the request's outcome would go. A result that cannot
//! be written is one stderr diagnostic, never followed by a second document.
//!
//! What an outcome displays of the lists it bounds is decided here too, by
//! [`Display`] and the [`Cap`] each renderer asks it for: a cut is a
//! rendering decision, never a change to a library result, so it leaves
//! the outcome, its coverage, gaps, and issues, and its exit code as they
//! are (design, step 4: "Rules shared by every renderer").

use super::Failure;
use super::command_line;
use super::failure::{Category, Code};
use super::navigation::{Depth, Layout};
use super::paths;
use super::registry::{Bounded, FlagId, LINES, LINES_AROUND, List, Operation, OperationId};
use super::revisions;
use crate::process_limits;
use serde_json::{Value, json};
use std::fs;
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use typescript_parser::analysis::{
    AnalysisError, InputErrorKind, QueryErrorKind, SemanticErrorKind,
};
use typescript_parser::editing::{Applied, ApplyFailureKind, Effect, LoadErrorKind};
use typescript_parser::navigation::LineFilter;
use typescript_parser::types::at_commit;

/// How a request asks for its outcomes, chosen at the request boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
    /// Results in their own form; failures as stderr diagnostics.
    Text,
    /// Every outcome of the request as one JSON document.
    Json,
}

/// Where a request's outcomes go, and what its failure documents name,
/// chosen at the request boundary.
#[derive(Clone, Copy)]
pub(crate) struct Route<'a> {
    pub(crate) format: Format,
    /// Indent documents.
    pub(crate) pretty: bool,
    /// The `-o` file, or stdout without one.
    pub(crate) output: Option<&'a str>,
    /// Create `-o` only as a new file, never replacing one, as an editing
    /// command requires.
    pub(crate) new_file: bool,
    /// The operation a failure document names.
    pub(crate) operation: Option<&'static str>,
    /// Fields every document of the operation carries, such as editing's
    /// `effect`.
    pub(crate) fields: &'static [(&'static str, &'static str)],
}

impl Route<'_> {
    /// A request whose outcomes are text and whose failures go to stderr:
    /// one that has no `--json`.
    pub(crate) const TEXT: Route<'static> = Route {
        format: Format::Text,
        pretty: false,
        output: None,
        new_file: false,
        operation: None,
        fields: &[],
    };
}

/// What `--limit` asks of the lists a request's outcome bounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Limit {
    /// Not given: each list's default, unless the request names `-o`.
    Default,
    /// At most this many, a positive number, wherever the outcome goes.
    At(usize),
    /// Every item.
    All,
}

/// A requested span view of a declaration's lines.
#[derive(Clone)]
pub(crate) struct ExcerptOptions {
    pub(crate) lines: LineFilter,
    pub(crate) compact: bool,
}

/// What the parser read an argument as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Read {
    Operand,
    Flag(FlagId),
    /// The value of the flag before it.
    Value(FlagId),
}

/// How a request displays the lists its outcome bounds: the one owner of
/// display caps and of the `display` key, which every renderer applies
/// through the [`Cap`] of each list it lays out.
///
/// `-o` is the spillover channel: it removes default caps. An explicit
/// limit applies wherever the outcome goes, `-o` included (decisions.md,
/// step 4). A cut withholds the end of a list and says so: in text as the
/// last line, or for rows as a notice on stderr (`Text::notice`), naming what
/// it withheld and the command that shows it; in a document as `display`,
/// present only when something was withheld, so an outcome that shows every
/// item is written exactly as it always was. A replay expands only limits that withheld
/// content, leaving independent budgets and unrelated values untouched
/// (`Display::reveal`).
#[derive(Clone)]
pub(crate) struct Display {
    operation: &'static Operation,
    limit: Limit,
    pub(crate) literal_limit: Limit,
    pub(crate) excerpt: Option<Box<ExcerptOptions>>,
    /// What an outline's rows show.
    pub(crate) layout: Layout,
    /// The line a declaration was selected by, around which its cap of
    /// lines lies when it has more; its first lines otherwise.
    pub(crate) focus: Option<usize>,
    /// The operand this displays, as given, when the request has others too.
    selection: Option<String>,
    spill: bool,
    /// The words of the command that repeats the request, and what each was
    /// read as; `None` for one the request did not give.
    args: Vec<(String, Option<Read>)>,
    withheld: Withheld,
}

/// Whether what a display laid out left out part of its answer, which only
/// laying it out tells. Atomic because a watchdog thread may lay out the
/// request's failure (`process_limits`); nothing else is ordered by it.
#[derive(Default)]
struct Withheld(AtomicBool);

impl Clone for Withheld {
    /// A display made from another has laid out nothing.
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl Display {
    pub(crate) fn new(
        operation: &'static Operation,
        limit: Limit,
        spill: bool,
        argv: Vec<String>,
    ) -> Self {
        Self {
            operation,
            limit,
            literal_limit: Limit::Default,
            excerpt: None,
            layout: Layout::default(),
            focus: None,
            selection: None,
            spill,
            args: argv.into_iter().map(|word| (word, None)).collect(),
            withheld: Withheld::default(),
        }
    }

    /// Record that what was laid out leaves out part of its answer: the end
    /// of a list (`Cap::end`), or what the answer's own limits left out.
    pub(crate) fn mark_cut(&self) {
        self.withheld.0.store(true, Ordering::Relaxed);
    }

    /// The operand this displays, when the request has others too.
    pub(crate) fn selected(&self) -> Option<&str> {
        self.selection.as_deref()
    }

    /// Whether an outcome already laid out with this display was cut.
    pub(crate) fn was_cut(&self) -> bool {
        self.withheld.0.load(Ordering::Relaxed)
    }

    pub(crate) fn argument(&mut self, word: &str, read: Read) {
        self.args.push((word.into(), Some(read)));
    }

    /// The display of one of the selections this request's operands ask
    /// for: as the request with `selector` as its only operand would, so
    /// that its command reads that selection alone and leaves the
    /// request's `-o` file as it is.
    pub(crate) fn of(&self, selector: &str) -> Display {
        Display {
            selection: Some(selector.to_owned()),
            ..self.of_each(&[selector])
        }
    }

    /// `of` for several of them in one request.
    pub(crate) fn of_each(&self, selectors: &[&str]) -> Display {
        let mut args = Vec::with_capacity(self.args.len() + selectors.len());
        let mut selected = false;
        for (word, read) in &self.args {
            match read {
                Some(Read::Flag(FlagId::Output) | Read::Value(FlagId::Output)) => {}
                Some(Read::Operand) if selected => {}
                Some(Read::Operand) => {
                    selected = true;
                    args.extend(
                        selectors
                            .iter()
                            .map(|&selector| (selector.to_owned(), *read)),
                    );
                }
                Some(Read::Flag(_) | Read::Value(_)) | None => args.push((word.clone(), *read)),
            }
        }
        Display {
            args,
            ..self.clone()
        }
    }

    /// This display with rows that name their file, which its command asks
    /// for too, so that it prints the same rows for the file alone. Those of a
    /// file at a commit do without being asked to.
    pub(crate) fn naming_file(mut self) -> Display {
        let flag = FlagId::WithFilename;
        if !self.gives(Read::Flag(flag)) && !self.gives(Read::Flag(FlagId::Rev)) {
            self.argument(flag.short(), Read::Flag(flag));
        }
        self.layout.with_file = true;
        self
    }

    /// The value that the request gives `flag`.
    pub(crate) fn given(&self, flag: FlagId) -> Option<&str> {
        let mut args = self.args.iter();
        let (value, _) = args.find(|(_, read)| *read == Some(Read::Value(flag)))?;
        Some(value)
    }

    /// Leave out of the names of files in the request each of `parts` that one
    /// begins with, what it says of its commit (`revisions::Names`).
    pub(crate) fn leave_out(&mut self, parts: &[String]) {
        for (word, read) in &mut self.args {
            if matches!(read, Some(Read::Operand | Read::Value(FlagId::At)))
                && let Some(part) = parts.iter().find(|part| word.starts_with(&***part))
            {
                word.drain(..part.len());
            }
        }
    }

    /// The command that reads at `commit` what the request names there, unless
    /// one of its operands is of another commit or on disk.
    pub(crate) fn at_commit(&self, commit: &str) -> Option<Vec<String>> {
        let part = at_commit(commit, "");
        let mut operands = self
            .args
            .iter()
            .filter(|(_, read)| *read == Some(Read::Operand));
        if !operands.all(|(word, _)| word == "-" || word.starts_with(&part)) {
            return None;
        }
        let mut display = self.clone();
        display.leave_out(&[part]);
        let operation = display
            .args
            .iter()
            .position(|(_, read)| matches!(read, Some(Read::Flag(flag)) if self.operation.flag == Some(*flag)));
        let after = operation.map_or(0, |at| at + 1);
        let flag = FlagId::Rev;
        display.args.splice(
            after..after,
            [
                (flag.to_string(), Some(Read::Flag(flag))),
                (commit.to_owned(), Some(Read::Value(flag))),
            ],
        );
        Some(display.words(|_| true))
    }

    /// The words of the request that `keep` keeps. The commit of `--rev` has the
    /// name that moves with no branch.
    fn words(&self, keep: impl Fn(Option<Read>) -> bool) -> Vec<String> {
        let kept = self.args.iter().filter(|(_, read)| keep(*read));
        kept.map(|(word, read)| match (read, revisions::current()) {
            (Some(Read::Value(FlagId::Rev)), Some(revision)) => revision.short().to_owned(),
            _ => word.clone(),
        })
        .collect()
    }

    /// Whether the request may give `flag`, in its form.
    fn accepts(&self, flag: FlagId) -> bool {
        match self.layout.jsonl {
            true => self.operation.accepts_with_jsonl(flag),
            false => self.operation.accepts(flag),
        }
    }

    /// Whether the command that repeats the request has an argument read so.
    fn gives(&self, read: Read) -> bool {
        self.args.iter().any(|(_, given)| *given == Some(read))
    }

    /// Whether the request names the levels it shows.
    pub(crate) fn gives_depth(&self) -> bool {
        self.gives(Read::Flag(FlagId::Depth))
    }

    /// The command that shows what this answer shows, without the limits
    /// that `expand` names. `--all` among them stands for the names of an
    /// import, which no other flag prints, and `--depth` for the levels
    /// that the default hides.
    ///
    /// The command may lack what set a limit of this answer: `-o`, which
    /// removes the defaults and which `of` drops, or a flag of the `--show`
    /// whose whole file an outline repeats. So it states each limit that
    /// its other words do not already set, and no answer to it has less.
    pub(crate) fn reveal(&self, expand: &[FlagId]) -> Vec<String> {
        let mut argv = self.words(|_| true);
        let every_name = expand.contains(&FlagId::All) || self.layout.every_name;
        let everything = self.gives(Read::Flag(FlagId::All));
        let removed = self.spill && !self.gives(Read::Flag(FlagId::Output));
        for (flag, limit) in [
            (FlagId::Limit, self.limit),
            (FlagId::LiteralLimit, self.literal_limit),
        ] {
            if !self.accepts(flag) {
                continue;
            }
            let expanded = expand.contains(&flag);
            if self.gives(Read::Value(flag)) {
                let words = argv.iter_mut().zip(&self.args);
                for (word, _) in words.filter(|(_, (_, read))| *read == Some(Read::Value(flag))) {
                    if expanded {
                        *word = "all".into();
                    }
                }
                continue;
            }
            let bound = match limit {
                Limit::At(bound) if !expanded => bound.to_string(),
                Limit::Default if !expanded && !removed => continue,
                // `--all` says so of every limit that has no flag.
                _ if everything || every_name => continue,
                Limit::At(_) | Limit::Default | Limit::All => "all".into(),
            };
            argv.extend([flag.to_string(), bound]);
        }
        let every_level = expand.contains(&FlagId::Depth);
        if every_level && !every_name {
            argv.extend([FlagId::Depth.to_string(), "all".into()]);
        }
        if every_name && !everything {
            // The levels are no limit that withheld anything.
            if !every_level
                && let Depth::Levels(levels) = self.layout.depth
                && !self.gives(Read::Flag(FlagId::Depth))
            {
                argv.extend([FlagId::Depth.to_string(), levels.to_string()]);
            }
            argv.push(FlagId::All.to_string());
        }
        argv
    }

    /// The display of this request once it is known to read stdin, as an
    /// edit whose fragment is `-` does: no command can repeat it to show
    /// what a cut withholds, so nothing is cut, and a `--limit N` that
    /// would cut is refused before stdin is read.
    pub(crate) fn reading_stdin(&self, batch: bool) -> Result<Display, Failure> {
        match self.limit {
            Limit::At(bound) => Err(Failure::new(
                Code::FlagScope,
                format!(
                    "{} {bound} needs {} in a file: a command repeating this edit to show what the limit withholds cannot read stdin again",
                    FlagId::Limit,
                    if batch { "the batch" } else { "every fragment" }
                ),
            )),
            Limit::Default | Limit::All => Ok(Display {
                limit: Limit::All,
                ..self.clone()
            }),
        }
    }

    /// Whether every line of what a search finds is asked for, however long
    /// it is: `--all`, or a file that takes each list whole.
    pub(crate) fn prints_all(&self) -> bool {
        self.gives(Read::Flag(FlagId::All)) || self.spill && self.limit == Limit::Default
    }

    /// The command that prints them, where this request has none.
    pub(crate) fn print_all(&self) -> Vec<String> {
        let limits = [Read::Flag(FlagId::Limit), Read::Value(FlagId::Limit)];
        let mut argv = self.words(|read| read.is_none_or(|read| !limits.contains(&read)));
        argv.push(FlagId::All.to_string());
        argv
    }

    pub(crate) fn is_show(&self) -> bool {
        self.operation.id == OperationId::Show
    }

    /// The name documents give the operation.
    pub(crate) fn operation(&self) -> &'static str {
        self.operation.name
    }

    /// Carry the batch's limits over to one selection. Revealing that
    /// selection works even when the original request consumed stdin.
    pub(crate) fn selection(&self, reveal: Vec<String>) -> Display {
        Display::new(
            OperationId::Show.operation(),
            self.limit,
            self.spill,
            reveal,
        )
    }

    /// Carry the request's limits over to the outline of one whole file,
    /// which has rows as `layout` says. Its caller gives it the arguments
    /// that ask for it alone.
    pub(crate) fn outline(&self, layout: Layout) -> Display {
        Display {
            literal_limit: self.literal_limit,
            layout,
            ..Display::new(
                OperationId::Outline.operation(),
                self.limit,
                self.spill,
                vec!["tsparse".into()],
            )
        }
    }

    /// The bound on the lines of the declaration that is selected.
    pub(crate) fn lines(&self) -> &'static Bounded {
        match self.focus {
            Some(_) => &LINES_AROUND,
            None => &LINES,
        }
    }

    /// A write cannot be repeated to see more rows. Offer a read of
    /// current names in those files, including their importers.
    pub(crate) fn patch_names(&self, config: &str, files: &[PathBuf]) -> Display {
        let mut args = vec![
            "tsparse".into(),
            FlagId::Check.to_string(),
            FlagId::Project.to_string(),
            config.into(),
        ];
        if self.gives(Read::Flag(FlagId::Json)) {
            args.push(FlagId::Json.to_string());
        }
        args.extend(files.iter().map(|path| paths::shown(path)));
        Display::new(self.operation, self.limit, self.spill, args)
    }

    /// The cap of `bounded`, one of the registry's bounded lists. A request
    /// that cannot give the flag that would show the rest withholds nothing.
    pub(crate) fn cap(&self, bounded: &Bounded) -> Cap<'_> {
        let (limit, flag) = match bounded.list {
            List::LiteralChars => (self.literal_limit, FlagId::LiteralLimit),
            _ => (self.limit, FlagId::Limit),
        };
        let bound = match limit {
            // A number is one of rows.
            Limit::At(_) if bounded.list == List::TypeChars => Some(bounded.default),
            Limit::At(bound) => Some(bound),
            Limit::All => None,
            Limit::Default if self.spill || !self.accepts(flag) => None,
            Limit::Default => Some(bounded.default),
        };
        Cap {
            list: bounded.list,
            entries: None,
            bound,
            display: self,
        }
    }
}

/// What a renderer shows of one bounded list, and how it says what it
/// withheld. A renderer asks only these questions of a cap, so no renderer
/// truncates on its own.
#[derive(Clone, Copy)]
pub(crate) struct Cap<'a> {
    list: List,
    /// Entry counts when an outline cuts both rows and literal previews.
    entries: Option<(usize, usize)>,
    /// At most this many items; `None` for every one.
    bound: Option<usize>,
    display: &'a Display,
}

/// What a notice calls types around one another, of which a spelling has only
/// so many.
pub(crate) const NESTED: &str = "nested types";

impl Cap<'_> {
    /// Whether every item is shown, however many there are.
    pub(crate) fn unbounded(&self) -> bool {
        self.bound.is_none()
    }

    /// How many of `total` items are shown: the first ones, up to the
    /// bound. Lists cut per part, such as each file's diff, ask it of each.
    pub(crate) fn shown(&self, total: usize) -> usize {
        self.bound.map_or(total, |bound| bound.min(total))
    }

    /// A literal preview and the row list can both be cut. Report both
    /// together so text and JSON always give the same expansion command.
    pub(crate) fn with_entries(mut self, total: usize, returned: usize) -> Self {
        debug_assert_eq!(self.list, List::LiteralChars);
        self.entries = (returned < total).then_some((total, returned));
        self
    }

    /// The command that shows every item.
    pub(crate) fn command(&self) -> String {
        command_line::render(&self.reveal())
    }

    fn reveal(&self) -> Vec<String> {
        self.display.reveal(match self.list {
            List::LiteralChars if self.entries.is_some() => &[FlagId::Limit, FlagId::LiteralLimit],
            List::LiteralChars => &[FlagId::LiteralLimit],
            _ => &[FlagId::Limit],
        })
    }

    /// The `display` member of a document that shows `returned` of
    /// `total` items: `None` when it shows every one.
    pub(crate) fn display(&self, total: usize, returned: usize) -> Option<Value> {
        (returned < total).then(|| {
            let mut display = json!({
                "truncated": true,
                "next": { "argv": self.reveal() },
            });
            if let Some((total, returned)) = self.entries {
                display[List::Entries.name()] = json!({ "total": total, "returned": returned });
            }
            display[self.list.name()] = json!({ "total": total, "returned": returned });
            display
        })
    }

    /// The notice of rows on stdout that show the first `returned` of
    /// `total` items, and the command that shows every one, unless they show
    /// them all (`Text::notice`). It begins with `name`, or among several
    /// selections with theirs, as it was given.
    pub(crate) fn notice(&self, name: &str, total: usize, returned: usize) -> String {
        self.notice_of_each(name, total, returned, None)
    }

    /// `notice`, where `parts` of each item, such as `3 places` or
    /// `200 characters and 32 nested types`, are shown and
    /// some have more: one command shows both.
    pub(crate) fn notice_of_each(
        &self,
        name: &str,
        total: usize,
        returned: usize,
        parts: Option<String>,
    ) -> String {
        let first = match (returned < total, parts) {
            (false, None) => return String::new(),
            (true, None) => returned.to_string(),
            (false, Some(parts)) if total == 1 => parts,
            (false, Some(parts)) => format!("{parts} of each"),
            (true, Some(parts)) => format!("{returned} and {parts} of each"),
        };
        self.display.mark_cut();
        let name = self.display.selection.as_deref().unwrap_or(name);
        let follow = if self.display.operation.id == OperationId::ApplyPatch {
            "check current names after applying"
        } else {
            "see all"
        };
        format!(
            "{name}: {total} {}, the first {first} shown; {follow} with: {}",
            self.items(total),
            self.command()
        )
    }

    /// What a `notice` of `line` is about, or `None` for another line.
    pub(crate) fn noticed(line: &str) -> Option<&str> {
        let is_count = |text: &str| text.parse::<usize>().is_ok();
        let is_first = |text: &str| {
            let mut counts = text.strip_suffix(" of each").unwrap_or(text).split(" and ");
            counts.all(|count| {
                let (count, parts) = count.split_once(' ').unwrap_or((count, "places"));
                let is_part = matches!(
                    parts,
                    "place" | "places" | "character" | "characters" | NESTED
                );
                is_count(count) && is_part
            })
        };
        let (line, _) = line.split_once(" shown; see all with: ")?;
        let (line, first) = line.rsplit_once(", the first ")?;
        let (name, total) = line.rsplit_once(": ")?;
        let (total, _) = total.split_once(' ')?;
        (is_first(first) && is_count(total)).then_some(name)
    }

    /// Whether `line` is the one that ends a cut list (`end`).
    pub(crate) fn ended(line: &str) -> bool {
        let withheld = || line.strip_prefix("… ")?.split_once(" more ");
        withheld().is_some_and(|(count, items)| {
            count.parse::<usize>().is_ok() && items.contains("see all with: ")
        })
    }

    /// What `count` items of the list are called.
    fn items(&self, count: usize) -> &'static str {
        let (one, many) = match self.list {
            List::Occurrences => ("occurrence", "occurrences"),
            List::Symbols => ("symbol", "symbols"),
            List::Entries => ("entry", "entries"),
            List::LiteralChars => ("literal character", "literal characters"),
            List::Candidates => ("candidate", "candidates"),
            List::Lines => ("line", "lines"),
            List::DiffLines => ("diff line", "diff lines"),
            List::EditFiles => ("file", "files"),
            List::Sites => ("site", "sites"),
            List::Lacks => ("lacking property", "lacking properties"),
            List::Gaps => ("gap line", "gap lines"),
            List::Places => ("place", "places"),
            List::Results => ("result", "results"),
            List::Unknowns => ("unknown", "unknowns"),
            List::Steps => ("step", "steps"),
            List::Declarations => ("declaration", "declarations"),
            List::Members => ("member", "members"),
            List::Uses => ("used declaration", "used declarations"),
            List::Problems => ("row", "rows"),
            List::TypeChars => ("type", "types"),
        };
        if count == 1 { one } else { many }
    }

    /// End `text`, which shows `returned` of `total` items, with the line
    /// of its cut, unless it shows every one: `… N more ITEMS[ SCOPE];
    /// [NOTE; ]` and the command that shows every one. Candidates, a
    /// diagnostic's list, which never reaches `-o`, are narrowed rather than
    /// written to a file: with `--name` and `--at` where the operation takes
    /// them, and otherwise, for a batch, with the edit's `name` and `at` in
    /// its file. Any other list names `-o` as the alternative when the
    /// request does not.
    pub(crate) fn end(
        &self,
        text: &mut String,
        total: usize,
        returned: usize,
        scope: Option<&str>,
        note: Option<&str>,
    ) {
        if returned >= total {
            return;
        }
        self.display.mark_cut();
        let withheld = total - returned;
        let mut line = format!("\n… {withheld} more {}", self.items(withheld));
        if let Some(scope) = scope {
            line.push(' ');
            line.push_str(scope);
        }
        if self
            .display
            .args
            .iter()
            .any(|(arg, read)| *read == Some(Read::Value(FlagId::EditBatch)) && arg == "-")
        {
            line.push_str("; supply the same batch on stdin");
        }
        if let Some(note) = note {
            line.push_str("; ");
            line.push_str(note);
        }
        let command = self.command();
        let operation = self.display.operation;
        match self.list {
            List::Candidates if operation.accepts(FlagId::Name) && operation.accepts(FlagId::At) => {
                line.push_str(&format!(
                    "; narrow with {} a.b or {} FILE:LINE:COLUMN, or see all with: {command}",
                    FlagId::Name,
                    FlagId::At
                ))
            }
            List::Candidates if operation.accepts(FlagId::To) => line.push_str(&format!(
                "; use a.b or FILE:LINE:COLUMN for that callable, or see all with: {command}"
            )),
            List::Candidates => line.push_str(&format!(
                "; narrow the edit's name to a.b or give its at as FILE:LINE:COLUMN, or see all with: {command}"
            )),
            List::Occurrences
            | List::Symbols
            | List::Entries
            | List::LiteralChars
            | List::Lines
            | List::DiffLines
            | List::EditFiles
            | List::Sites
            | List::Lacks
            | List::Gaps
            | List::Places
            | List::Results
            | List::Unknowns
            | List::Steps
            | List::Declarations
            | List::Members
            | List::TypeChars
            | List::Uses
            | List::Problems => {
                line.push_str(&format!("; see all with: {command}"));
                if !self.display.spill {
                    line.push_str(&format!(
                        ", or write them to a file with {} FILE",
                        FlagId::Output.short()
                    ));
                }
            }
        }
        text.push_str(&line);
    }
}

/// A request that did not succeed, once its outcome, or the failure that
/// left none, was delivered: the code it exits with. Only this module
/// decides it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Delivered(u8);

impl Delivered {
    pub(crate) fn code(&self) -> u8 {
        self.0
    }
}

/// Write an outcome as one JSON document, indented when `pretty`.
pub(crate) type WriteDocument<'a> = Box<dyn FnOnce(&mut dyn Write, bool) -> io::Result<()> + 'a>;

/// An outcome as text.
#[derive(Default)]
pub(crate) struct Text {
    /// What a list on stdout does not say itself, such as that it was cut,
    /// for stderr, where no filter of the list removes it. It is written
    /// before the list.
    pub(crate) notice: String,
    /// The outcome itself. A result without a line writes none.
    pub(crate) body: String,
}

impl From<String> for Text {
    fn from(body: String) -> Self {
        Self {
            notice: String::new(),
            body,
        }
    }
}

/// Lay an outcome out as text, when that is the form written.
pub(crate) type WriteText<'a> = Box<dyn FnOnce() -> Text + 'a>;

/// The text of an outcome that has no notice.
pub(crate) fn text<'a>(lay_out: impl FnOnce() -> String + 'a) -> Option<WriteText<'a>> {
    Some(Box::new(move || lay_out().into()))
}

/// One outcome of a valid request, in each form the policy may write. Only
/// the form the policy selects is rendered, so a form that cannot exist for
/// this outcome, such as JSON naming a path that is not Unicode, is never
/// attempted.
pub(crate) struct Delivery<'a> {
    /// The outcome's exit code, including 1 for a partial type result.
    pub(crate) code: u8,
    pub(crate) document: WriteDocument<'a>,
    /// The outcome as text: a result, or a diagnostic. `None` where a text
    /// request is answered by the document: a reference answer with
    /// `--pretty` (`super::references`).
    pub(crate) text: Option<WriteText<'a>>,
    /// A result belongs to stdout/output even when partial (exit 1). A
    /// diagnostic belongs to stderr. Exit status alone cannot decide this.
    pub(crate) text_is_result: bool,
}

impl Delivery<'_> {
    /// This outcome with its text for stderr alone, where the others stay a
    /// result without it.
    pub(crate) fn aside(mut self) -> Self {
        self.text = self.text.map(|text| -> WriteText {
            Box::new(move || {
                let Text { notice, body } = text();
                Text {
                    notice: lines([notice, body]),
                    body: String::new(),
                }
            })
        });
        self
    }
}

/// One selection's outcome in the result of several, under the selector
/// that asked for it.
pub(crate) struct Section<'a> {
    pub(crate) label: &'a str,
    /// The labels of the other selections that this is the answer to.
    pub(crate) others: &'a [String],
    /// Whether `label` is what the request says; it shows a name that is not
    /// Unicode in another form, which no document names it by.
    pub(crate) exact: bool,
    /// The lines on which a search has hits in it, ascending.
    pub(crate) hits: &'a [usize],
    /// A search of the whole project selected no symbol.
    pub(crate) empty: bool,
    /// It selects no one declaration, so it failed, even where the source
    /// of what it lists makes its answer a result (`Delivery::text_is_result`).
    pub(crate) unselected: bool,
    /// A limit ended the request before this was searched for.
    pub(crate) unreached: bool,
    pub(crate) delivery: Delivery<'a>,
    /// What `delivery` lays its outcome out with.
    pub(crate) display: &'a Display,
}

/// What became of one of several selections, in a word.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Found,
    Partial,
    NoMatch,
    Failed,
    Unsearched,
}

impl State {
    const ALL: [Self; 5] = [
        Self::Found,
        Self::Partial,
        Self::NoMatch,
        Self::Failed,
        Self::Unsearched,
    ];

    fn word(self) -> &'static str {
        match self {
            Self::Found => "found",
            Self::Partial => "partial",
            Self::NoMatch => "no match",
            Self::Failed => "failed",
            Self::Unsearched => "not searched",
        }
    }
}

/// The lines of a search that name nothing: how many, and the notice that
/// says so, which is empty for none.
#[derive(Default)]
pub(crate) struct Skipped {
    pub(crate) count: usize,
    pub(crate) notice: String,
}

/// The most selections without an answer, of one kind, that the first line
/// of several names.
const NAMED: usize = 5;

/// The outcomes of several selections as one result, whatever became of
/// each, so that a failure hides no other outcome. Its first line counts
/// those found and names those that need a look, before any of their text:
/// up to `NAMED` that failed and that match nothing, and each whose answer
/// is not all there is, partial or cut. Each selection follows, in request
/// order, as it would be alone, and their notices are the result's; one that
/// failed and has only a notice is not repeated there, nor is one that a limit
/// left without a search, which `unsearched` says of all of them, last. It exits
/// with the highest code of any, and none is a selection of nothing.
pub(crate) fn several<'a>(
    operation: &'static str,
    sections: Vec<Section<'a>>,
    skipped: Skipped,
    unsearched: String,
) -> Delivery<'a> {
    let Skipped {
        count: skipped,
        notice: skipped_notice,
    } = skipped;
    let mut code = match sections.is_empty() {
        true => UNSELECTED,
        false => 0,
    };
    let mut found = 0;
    let mut selections = Vec::with_capacity(sections.len());
    let mut documents = Vec::with_capacity(sections.len());
    let mut texts = Some(Vec::with_capacity(sections.len()));
    for Section {
        label,
        others,
        exact,
        hits,
        empty,
        unselected,
        unreached,
        delivery,
        display,
    } in sections
    {
        code = code.max(delivery.code);
        let answered = delivery.text_is_result && !unselected;
        let state = match (answered, delivery.code) {
            _ if unreached => State::Unsearched,
            _ if empty => State::NoMatch,
            (false, _) => State::Failed,
            (true, 0) => State::Found,
            (true, _) => State::Partial,
        };
        found += usize::from(answered);
        selections.push((label, others.len(), state, display));
        documents.push(Selected {
            selector: exact.then_some(label),
            others,
            hits,
            document: delivery.document,
        });
        // Any one that a text request answers by its document makes the
        // result one document.
        texts = texts.zip(delivery.text).map(|(mut texts, text)| {
            texts.push(text);
            texts
        });
    }
    let count = selections.len();
    Delivery {
        code,
        text_is_result: true,
        document: Box::new(move |writer, pretty| {
            let counts = Counts {
                complete: code == 0 && found == count,
                found,
                skipped,
            };
            write_several(writer, pretty, operation, counts, documents)
        }),
        text: texts.map(|texts| -> WriteText {
            Box::new(move || {
                let (notices, bodies): (Vec<String>, Vec<String>) = texts
                    .into_iter()
                    .map(|text| {
                        let Text { notice, body } = text();
                        (notice, body)
                    })
                    .unzip();
                let in_state = |wanted: State| -> Vec<String> {
                    let there = |(label, _, state, _): &(&'a str, usize, State, &Display)| {
                        (*state == wanted).then(|| paths::named(label))
                    };
                    selections.iter().filter_map(there).collect()
                };
                let cut: Vec<String> = selections
                    .iter()
                    .filter(|(.., display)| display.was_cut())
                    .map(|(label, ..)| paths::named(label))
                    .collect();
                let mut text = format!("{found} of {} selections found", selections.len());
                for (word, named, most) in [
                    (State::Failed.word(), in_state(State::Failed), NAMED),
                    (State::NoMatch.word(), in_state(State::NoMatch), NAMED),
                    (State::Unsearched.word(), in_state(State::Unsearched), NAMED),
                    (State::Partial.word(), in_state(State::Partial), usize::MAX),
                    ("cut", cut, usize::MAX),
                ] {
                    if named.is_empty() {
                        continue;
                    }
                    let shown = &named[..named.len().min(most)];
                    text.push_str(&format!("; {word}: {}", shown.join(", ")));
                    if named.len() > shown.len() {
                        text.push_str(&format!(" and {} more", named.len() - shown.len()));
                    }
                }
                for ((label, others, state, _), body) in selections.iter().zip(bodies) {
                    if *state == State::Failed && body.is_empty() || *state == State::Unsearched {
                        continue;
                    }
                    let others = match others {
                        0 => String::new(),
                        others => format!(" and {others} more"),
                    };
                    let label = paths::named(label);
                    text.push_str(&format!("\n\n[{label}{others}] {}\n{body}", state.word()));
                }
                let notices = notices.into_iter().zip(&selections);
                let notices = notices
                    .filter(|(_, (_, _, state, _))| *state != State::Unsearched)
                    .map(|(notice, _)| notice);
                Text {
                    notice: lines([skipped_notice, lines(notices), unsearched]),
                    body: text,
                }
            })
        }),
    }
}

/// Whether `line` is one that `several` writes around the outcomes, the count
/// or a `[SELECTOR] STATE`.
pub(crate) fn is_around_several(line: &str) -> bool {
    let count = || {
        let (found, rest) = line.split_once(" of ")?;
        let (all, rest) = rest.split_once(" selections found")?;
        let numbers = [found, all].map(|number| number.parse::<usize>().is_ok());
        Some(numbers == [true; 2] && (rest.is_empty() || rest.starts_with("; ")))
    };
    count() == Some(true) || headed(line).is_some()
}

/// Whether `line` is the one that `several` writes above why a selection
/// failed.
pub(crate) fn is_failed(line: &str) -> bool {
    headed(line) == Some(State::Failed)
}

/// The state in `line`, if it is a `[SELECTOR] STATE`. A name may hold
/// brackets, `src/[id]/page.ts`, so the one that ends the selector is the one
/// that closes the first.
fn headed(line: &str) -> Option<State> {
    let mut open = 0_usize;
    let (end, _) = line.char_indices().find(|(_, character)| {
        match character {
            '[' => open += 1,
            ']' => open = open.saturating_sub(1),
            _ => {}
        }
        open == 0
    })?;
    let word = line[end..].strip_prefix("] ")?;
    State::ALL.into_iter().find(|state| state.word() == word)
}

/// `parts` below each other, without those that are empty.
pub(crate) fn lines(parts: impl IntoIterator<Item = String>) -> String {
    let parts: Vec<String> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    parts.join("\n")
}

/// What the document of `several` says before its results.
struct Counts {
    complete: bool,
    found: usize,
    skipped: usize,
}

/// One result of that document.
struct Selected<'a> {
    selector: Option<&'a str>,
    others: &'a [String],
    hits: &'a [usize],
    document: WriteDocument<'a>,
}

/// The document of `several`: each result is the document of its selection
/// alone, with its `selector` first, those of the `others` that it answers, and
/// its `hits` where they are more than the line that a selector says.
fn write_several(
    writer: &mut dyn Write,
    pretty: bool,
    operation: &'static str,
    counts: Counts,
    documents: Vec<Selected>,
) -> io::Result<()> {
    // Written around the results rather than from a JSON value, which would
    // hold each of them a second time and order its fields by name.
    let (line, item, field, space) = if pretty {
        ("\n  ", "\n    ", "\n      ", " ")
    } else {
        ("", "", "", "")
    };
    let Counts {
        complete,
        found,
        skipped,
    } = counts;
    write!(
        writer,
        "{{{line}\"operation\":{space}{},{line}\"outcome\":{space}{},{line}\"found\":{space}{found}",
        json!(operation),
        json!(if complete { "ok" } else { "partial" }),
    )?;
    if skipped > 0 {
        write!(writer, ",{line}\"skipped\":{space}{skipped}")?;
    }
    write!(writer, ",{line}\"results\":{space}[")?;
    let none = documents.is_empty();
    for (index, selected) in documents.into_iter().enumerate() {
        let Selected {
            selector,
            others,
            hits,
            document,
        } = selected;
        let mut bytes = Vec::new();
        document(&mut bytes, pretty)?;
        // Every document is an object with a field, and a line break in its
        // text is one of its indentation: strings escape theirs.
        let text = String::from_utf8(bytes).map_err(io::Error::other)?;
        let fields = text
            .strip_prefix('{')
            .ok_or_else(|| io::Error::other("a document is not an object"))?;
        if index > 0 {
            writer.write_all(b",")?;
        }
        write!(
            writer,
            "{item}{{{field}\"selector\":{space}{},",
            json!(selector),
        )?;
        if !others.is_empty() {
            write!(writer, "{field}\"others\":{space}{},", json!(others))?;
        }
        if hits.len() > 1 {
            write!(writer, "{field}\"hits\":{space}{},", json!(hits))?;
        }
        write!(writer, "{}", fields.replace('\n', item))?;
    }
    if pretty && !none {
        writer.write_all(b"\n  ]\n}")
    } else {
        write!(writer, "]{}}}", if pretty { "\n" } else { "" })
    }
}

/// Deliver `outcome`, the outcome of a valid request, or the failure that
/// left none, as `route` asks. A reader that left had what it wanted, so the
/// outcome's own exit code stands.
pub(crate) fn deliver(route: Route, outcome: Result<Delivery, Failure>) -> Result<(), Delivered> {
    let delivery = match outcome {
        Ok(delivery) => delivery,
        Err(failure) => return Err(fail(route, failure)),
    };
    let code = delivery.code;
    match send(route, delivery) {
        Ok(()) | Err(Unwritten::Left(_)) => exited(code),
        Err(Unwritten::Failed(failure)) => Err(fail(route, failure)),
    }
}

/// Why delivery did not end with exit 0.
pub(crate) enum Undelivered {
    /// The outcome, or the failure that left none, was delivered and exits
    /// non-zero.
    Outcome(Delivered),
    /// The outcome's form could not be written to stdout or `-o`: a write
    /// failure, not yet delivered, beside which the caller may still have
    /// an effect to report.
    Write(Failure),
}

/// `deliver`, telling a delivered non-zero outcome from a failed write, for
/// an outcome whose effect the caller must still report when its form
/// cannot be written, also to a reader that left.
pub(crate) fn try_deliver(
    route: Route,
    outcome: Result<Delivery, Failure>,
) -> Result<(), Undelivered> {
    let delivery = match outcome {
        Ok(delivery) => delivery,
        Err(failure) => return Err(Undelivered::Outcome(fail(route, failure))),
    };
    let code = delivery.code;
    match send(route, delivery) {
        Ok(()) => exited(code).map_err(Undelivered::Outcome),
        Err(Unwritten::Left(failure) | Unwritten::Failed(failure)) => {
            Err(Undelivered::Write(failure))
        }
    }
}

/// Write an outcome where its form goes: a diagnostic to stderr, and a
/// result or a document to stdout or `-o`.
fn send(route: Route, delivery: Delivery) -> Result<(), Unwritten> {
    let text = match route.format {
        Format::Text => delivery.text,
        Format::Json => None,
    };
    match (text, delivery.text_is_result) {
        (Some(text), true) => {
            let Text { notice, body } = text();
            if !notice.is_empty() {
                to_stderr(&notice);
            }
            write_to(route.output, route.new_file, |writer| match body.as_str() {
                "" => Ok(()),
                body => writeln!(writer, "{body}"),
            })
        }
        (Some(text), false) => {
            let Text { notice, body } = text();
            to_stderr(&lines([notice, body]));
            Ok(())
        }
        (None, _) => write_to(route.output, route.new_file, |writer| {
            (delivery.document)(writer, route.pretty)?;
            writeln!(writer)
        }),
    }
}

/// The end of a delivered outcome that exits with `code`.
fn exited(code: u8) -> Result<(), Delivered> {
    match code {
        0 => Ok(()),
        code => Err(Delivered(code)),
    }
}

/// Deliver an outcome whose one form here is a diagnostic, such as a syntax
/// error, on stderr, exiting with `code`.
pub(crate) fn diagnostic(code: u8, text: &str) -> Delivered {
    to_stderr(text);
    Delivered(code)
}

/// Write `text` and a newline to stderr, the one channel of a text
/// diagnostic. The exit code the caller returns already carries the
/// outcome, so a stderr that cannot be written (full, closed, read-only)
/// loses only the text: never a panic, as `eprintln!` would be, and never
/// a second outcome.
fn to_stderr(text: &str) {
    match writeln!(io::stderr().lock(), "{text}") {
        Ok(()) => {}
        Err(_lost) => {}
    }
}

/// The exit code of a failure of each category, the one owner of that
/// decision: 2 for every category, as for a usage error, so that a numeric
/// migration is one change here (design, step 3).
pub(crate) fn category_code(category: Category) -> u8 {
    match category {
        Category::Usage
        | Category::Input
        | Category::Transport
        | Category::Write
        | Category::Internal => 2,
    }
}

/// Deliver `failure`, of a request `route` describes, and return its exit
/// code. In text it is stderr's. With `--json` it is one document: a usage
/// failure's on stdout, never `-o`, because the request, its environment,
/// or the path it named for `-o` is what is wrong; any other's where the
/// request's outcome would go (decisions.md, step 3). A result that cannot
/// be written (`write.output`), like a failure document that cannot be, is
/// one stderr diagnostic, never followed by a second document.
pub(crate) fn fail(route: Route, failure: Failure) -> Delivered {
    let code = category_code(failure.category());
    if route.format == Format::Text || failure.code() == Code::WriteOutput {
        to_stderr(&failure.text());
        return Delivered(code);
    }
    let output = match failure.category() {
        Category::Usage => None,
        Category::Input | Category::Transport | Category::Write | Category::Internal => {
            route.output
        }
    };
    let document = failure_document(route.operation, route.fields, &failure);
    match write_to(output, route.new_file, |writer| {
        write_document(writer, &document, route.pretty)?;
        writeln!(writer)
    }) {
        Ok(()) | Err(Unwritten::Left(_)) => Delivered(code),
        Err(Unwritten::Failed(unwritten)) => fail(route, unwritten),
    }
}

/// The document of a failure that left no outcome.
fn failure_document(
    operation: Option<&'static str>,
    fields: &[(&'static str, &'static str)],
    failure: &Failure,
) -> Value {
    let mut document = json!({ "outcome": "error" });
    if let Some(operation) = operation {
        document["operation"] = json!(operation);
    }
    for (field, value) in fields {
        document[*field] = json!(value);
    }
    document["error"] = failure.error();
    document
}

/// A failure that left one selection of `operation` without an outcome, in
/// the forms and with the exit code that `fail` gives it alone.
pub(crate) fn unanswered<'a>(operation: &'static str, failure: &'a Failure) -> Delivery<'a> {
    Delivery {
        code: category_code(failure.category()),
        text_is_result: false,
        document: Box::new(move |writer, pretty| {
            write_document(
                writer,
                &failure_document(Some(operation), &[], failure),
                pretty,
            )
        }),
        text: text(move || failure.text()),
    }
}

/// The exit code of each analysis failure kind, the one owner of that
/// decision for every operation (references, outline, show) and entry
/// point (file, direct, and service): 1 when analysis found an input or
/// target invalid or unsupported, and 2, as for usage errors, when an input
/// could not be read or the request names a file or position the analysis
/// does not cover.
pub(crate) fn failure_code(error: &AnalysisError) -> u8 {
    match error {
        AnalysisError::Input(error) => input_failure_code(error.kind),
        AnalysisError::Query(error) => match error.kind {
            QueryErrorKind::OutsideProject
            | QueryErrorKind::InvalidPosition
            | QueryErrorKind::InvalidRequest => 2,
            QueryErrorKind::UnsupportedTarget
            | QueryErrorKind::UnresolvedTarget
            | QueryErrorKind::UnknownProperty
            | QueryErrorKind::LineMismatch => 1,
        },
        AnalysisError::Semantic(error) => match error.kind {
            SemanticErrorKind::Internal => 2,
            SemanticErrorKind::UnsupportedSemantic
            | SemanticErrorKind::InvalidSemantic
            | SemanticErrorKind::SemanticMemoryLimit
            | SemanticErrorKind::SemanticDepthLimit
            | SemanticErrorKind::SemanticDeadline
            | SemanticErrorKind::OutputLimit => 1,
        },
    }
}

/// The exit code of a doctor report with a finding; one whose every check
/// passes exits 0 (decisions.md, cross-cutting).
pub(crate) const FINDINGS: u8 = 1;

/// The exit code of a selection that matched no declaration or several,
/// in navigation, types, references, and editing alike.
pub(crate) const UNSELECTED: u8 = 1;

/// The exit code of a result that is not complete, a partial reference
/// search or type description, which is still delivered as a result.
pub(crate) const PARTIAL: u8 = 1;

/// The exit code of a source that does not parse, in parse mode as in an
/// analysis (`failure_code`).
pub(crate) const SYNTAX_ERROR: u8 = 1;

/// The exit code of edits that cannot be made as requested: a conflict,
/// an unsupported site, an invalid fragment, a boundary or attachment
/// violation, a stale file, or recorded edits that no longer prepare.
pub(crate) const REJECTED: u8 = 1;

pub(crate) fn patch_failure_code(refusal: &typescript_parser::editing::patch::Refusal) -> u8 {
    if refusal.problems.iter().any(|p| p.io) {
        2
    } else {
        REJECTED
    }
}

/// The exit code of a plan that cannot be loaded: 2 when it could not be
/// read or is not a plan, as for other unreadable input; 1 when another
/// build wrote it or its edits no longer give its text, which preparing
/// again resolves, and, as for any unsupported input, when it records a
/// file editing refuses.
pub(crate) fn load_failure_code(kind: LoadErrorKind) -> u8 {
    match kind {
        LoadErrorKind::Io | LoadErrorKind::Malformed => 2,
        LoadErrorKind::Incompatible | LoadErrorKind::Replay => REJECTED,
        LoadErrorKind::Unsupported => input_failure_code(InputErrorKind::Unsupported),
    }
}

/// The exit code of an input failure, by its kind: 2 for one that could
/// not be read, 1 otherwise.
fn input_failure_code(kind: InputErrorKind) -> u8 {
    match kind {
        InputErrorKind::Io => 2,
        InputErrorKind::Syntax => SYNTAX_ERROR,
        InputErrorKind::Config
        | InputErrorKind::ResourceLimit
        | InputErrorKind::Unsupported
        | InputErrorKind::Binding
        | InputErrorKind::UnresolvedImport => 1,
    }
}

/// The exit code of applying a plan: 0 when the files hold the batch or it
/// changes nothing; 1 when a file changed since preparing and nothing was
/// written; 2 for an I/O failure, a rollback after one, or recovery.
pub(crate) fn applied_code(applied: &Applied) -> u8 {
    match (
        applied.effect,
        applied.failure.as_ref().map(|failure| failure.kind),
    ) {
        (Effect::Applied | Effect::NoChange, _) => 0,
        (Effect::Unchanged, Some(ApplyFailureKind::Stale)) => REJECTED,
        _ => 2,
    }
}

/// What a request's documents are relative to: the absolute file of file
/// navigation, or a project's configuration.
#[derive(Clone, Copy)]
pub(crate) enum Base<'a> {
    /// The navigated file as the request named it; navigation makes it
    /// absolute, and its failures name the absolute file.
    File(&'a Path),
    /// The configuration as the request spelled it. A result names the
    /// loaded configuration's canonical path instead, which a failure may
    /// not have.
    Project(&'a str),
    /// Several files, none of which the outcome is about alone.
    Files,
}

/// The forms of an analysis failure of `operation`, with the exit code of
/// its kind: the diagnostic `path:line:column: message`, and an `error`
/// document. Identity fields (`file`, `error.path`) hold exact paths only:
/// a path that is not Unicode is `null` there, and the message names it in
/// a lossy form. A limit's failure carries its remedy, a sentence, as
/// `error.remedy` and as the diagnostic's `  next:` line
/// (`process_limits::remedy`). A file outside the project names, in both
/// forms' message, the configuration that decides membership
/// (`membership`).
pub(crate) fn failure<'a>(
    operation: &'static str,
    base: Base<'a>,
    error: &'a AnalysisError,
) -> Delivery<'a> {
    failure_with(operation, base, error, &[])
}

/// `failure`, with fields an operation adds to its documents, such as
/// editing's `effect`.
pub(crate) fn failure_with<'a>(
    operation: &'static str,
    base: Base<'a>,
    error: &'a AnalysisError,
    fields: &'a [(&'static str, &'static str)],
) -> Delivery<'a> {
    Delivery {
        code: failure_code(error),
        text_is_result: false,
        document: Box::new(move |writer, pretty| {
            let document = failure_json(operation, base, error, fields);
            write_document(writer, &document, pretty)
        }),
        text: text(move || failure_text(base, error)),
    }
}

pub(crate) fn failure_json(
    operation: &'static str,
    base: Base,
    error: &AnalysisError,
    fields: &[(&'static str, &'static str)],
) -> Value {
    let (kind, message, error_path, position) = match error {
        AnalysisError::Input(error) => (
            json!(error.kind),
            &error.message,
            &error.path,
            error.position,
        ),
        AnalysisError::Query(error) => (
            json!(error.kind),
            &error.message,
            &error.path,
            error.position,
        ),
        AnalysisError::Semantic(error) => (
            json!(error.kind),
            &error.message,
            &error.path,
            error.position,
        ),
    };
    // The file the failure concerns: its own path, or else the
    // navigated file.
    let named = match base {
        Base::File(file) => Some(error_path.as_deref().unwrap_or(file)),
        Base::Project(_) | Base::Files => error_path.as_deref(),
    };
    let message = format!("{message}{}", membership(error, base));
    let message = match named.filter(|path| path.to_str().is_none()) {
        Some(path) => format!("{}: {message}", path.display()),
        None => message,
    };
    let mut document = json!({ "operation": operation, "outcome": "error" });
    for (field, value) in fields {
        document[*field] = json!(value);
    }
    match base {
        Base::File(_) => document["file"] = json!(named.and_then(Path::to_str)),
        Base::Project(config) => document["project"] = json!(config),
        Base::Files => {}
    }
    revisions::name_in(&mut document);
    document["error"] = json!({
        "kind": kind,
        "message": message,
        "path": error_path.as_deref().and_then(Path::to_str),
        "position": position,
    });
    if let AnalysisError::Semantic(error) = error {
        document["error"]["reason"] = json!(error.reason);
        if !error.causes.is_empty() {
            document["error"]["causes"] = json!(error.causes);
        }
        if let Some(omitted) = error.omitted_causes {
            document["error"]["omittedCauses"] = json!(omitted);
        }
    }
    if let Some(remedy) = process_limits::remedy(error) {
        document["error"]["remedy"] = json!(remedy);
    }
    document
}

/// The diagnostic names its file as every text does (`paths::shown`).
pub(crate) fn failure_text(base: Base, error: &AnalysisError) -> String {
    let membership = membership(error, base);
    let error = &shown(error);
    match process_limits::remedy(error) {
        Some(remedy) => format!("{error}{membership}\n  next: {remedy}"),
        None => format!("{error}{membership}"),
    }
}

/// `error` with its files as text names them.
fn shown(error: &AnalysisError) -> AnalysisError {
    let mut error = error.clone();
    let (path, message) = match &mut error {
        AnalysisError::Input(error) => (&mut error.path, &mut error.message),
        AnalysisError::Query(error) => (&mut error.path, &mut error.message),
        AnalysisError::Semantic(error) => (&mut error.path, &mut error.message),
    };
    if let Some(path) = path {
        *path = paths::shown(path).into();
    }
    *message = paths::message(message);
    error
}

/// What a failure for a file outside the project adds to its message: the
/// configuration, as the request spelled it, whose `files`, `include`, and
/// `exclude`, or those of a configuration it extends, decide which files
/// are searched (design, step 5, "Refusal wording"). Nothing for any other
/// failure, or without a project.
fn membership(error: &AnalysisError, base: Base) -> String {
    match (error, base) {
        (AnalysisError::Query(error), Base::Project(config))
            if error.kind == QueryErrorKind::OutsideProject =>
        {
            searched_by(config)
        }
        (AnalysisError::Input(_) | AnalysisError::Query(_) | AnalysisError::Semantic(_), _) => {
            String::new()
        }
    }
}

/// What decides that a file or directory is not among the searched files.
pub(crate) fn searched_by(config: &str) -> String {
    format!("{DECIDED_BY}{config}{DECIDES}")
}

const DECIDED_BY: &str = "; the files, include, and exclude of ";
const DECIDES: &str = ", or of a configuration it extends, decide which files are searched";

/// The file or directory of which `line` says that (`searched_by`), or `None`
/// for another line.
pub(crate) fn not_searched(line: &str) -> Option<&str> {
    let (said, _) = line.strip_suffix(DECIDES)?.rsplit_once(DECIDED_BY)?;
    Some(said.rsplit_once(": ")?.0)
}

/// The file that the system could not read by `line`, `FILE: REASON (os error
/// N)`, whose reason `io::Error` writes; `None` for another line.
pub(crate) fn unread(line: &str) -> Option<&str> {
    let (failure, code) = line.strip_suffix(')')?.rsplit_once(" (os error ")?;
    code.parse::<u32>().ok()?;
    Some(failure.rsplit_once(": ")?.0)
}

/// Write `document`, a library result serialized from its struct, with the
/// `display` its cap gives it after its own fields, or exactly as it is
/// without one. A document built as a JSON value takes `display` as one of
/// its keys instead, which sorts it among them.
pub(crate) fn write_displayed(
    writer: &mut dyn Write,
    document: &impl serde::Serialize,
    display: Option<Value>,
    pretty: bool,
) -> io::Result<()> {
    #[derive(serde::Serialize)]
    struct Displayed<'a, T> {
        #[serde(flatten)]
        document: &'a T,
        display: Value,
    }
    match display {
        Some(display) => write_document(writer, &Displayed { document, display }, pretty),
        None => write_document(writer, document, pretty),
    }
}

/// Write a document, indented when `pretty`.
pub(crate) fn write_document(
    writer: &mut dyn Write,
    document: &impl serde::Serialize,
    pretty: bool,
) -> io::Result<()> {
    if pretty {
        serde_json::to_writer_pretty(writer, document)
    } else {
        serde_json::to_writer(writer, document)
    }
    .map_err(io::Error::other)
}

/// A list written while it is made, so that its first lines wait for none of
/// the others and no more of it is held than its maker holds: the rows of
/// `--outline`. Its notices and the diagnostics of what failed go to stderr
/// as they are found. The `-o` file is created with its first result, so
/// that a request without any leaves the file as it was.
pub(crate) struct Stream<'a> {
    route: Route<'a>,
    writer: Option<BufWriter<Box<dyn Write>>>,
    code: u8,
}

/// The end of a stream that takes no more, as `Stream::end` gives it.
pub(crate) struct Ended(pub(crate) Result<(), Delivered>);

impl From<Delivered> for Ended {
    fn from(delivered: Delivered) -> Self {
        Self(Err(delivered))
    }
}

impl<'a> Stream<'a> {
    pub(crate) fn new(route: Route<'a>) -> Self {
        Self {
            route,
            writer: None,
            code: 0,
        }
    }

    /// Write a notice to stderr, which changes no exit code.
    pub(crate) fn notice(&mut self, text: &str) {
        to_stderr(text);
    }

    /// Write a diagnostic of a part of the request to stderr. The highest
    /// code of any part is the exit code.
    pub(crate) fn failed(&mut self, code: u8, text: &str) {
        self.exits(code);
        to_stderr(text);
    }

    /// Exit with `code` at least.
    pub(crate) fn exits(&mut self, code: u8) {
        self.code = self.code.max(code);
    }

    /// Write a result's `lines`, which may be none, at once: whoever reads
    /// them waits for nothing else.
    pub(crate) fn lines(&mut self, lines: &[String]) -> Result<(), Ended> {
        let writer = match &mut self.writer {
            Some(writer) => writer,
            none => match open(self.route.output, self.route.new_file) {
                Ok(writer) => none.insert(BufWriter::new(writer)),
                Err(failure) => return Err(Ended(Err(fail(self.route, failure)))),
            },
        };
        let written = lines
            .iter()
            .try_for_each(|line| writeln!(writer, "{line}"))
            .and_then(|()| writer.flush());
        written.map_err(|error| {
            Ended(match Unwritten::of(error, self.route.output) {
                Unwritten::Left(_) => exited(self.code),
                Unwritten::Failed(failure) => Err(fail(self.route, failure)),
            })
        })
    }

    /// The end of a list that is written whole.
    pub(crate) fn end(self) -> Result<(), Delivered> {
        exited(self.code)
    }
}

/// Why an outcome was not written.
enum Unwritten {
    /// The reader of stdout closed it, as `head` does once it has enough.
    /// The answer of a query has not failed then. What a reader must know
    /// has: what an edit did, and what `write_output` writes.
    Left(Failure),
    Failed(Failure),
}

impl Unwritten {
    fn of(error: io::Error, output: Option<&str>) -> Self {
        let failure = Failure::new(Code::WriteOutput, error.to_string());
        if error.kind() == io::ErrorKind::BrokenPipe && output.is_none() {
            Self::Left(failure)
        } else {
            Self::Failed(failure)
        }
    }
}

/// Write one result that is no query's answer to `output`, or stdout without
/// one, ending with a newline. The output file is created only here, after the result exists.
pub(crate) fn write_output(
    output: Option<&str>,
    write: impl FnOnce(&mut dyn Write) -> io::Result<()>,
) -> Result<(), Delivered> {
    let written = write_to(output, false, |writer| {
        write(writer)?;
        writeln!(writer)
    });
    match written {
        Ok(()) => Ok(()),
        Err(Unwritten::Left(failure) | Unwritten::Failed(failure)) => {
            Err(fail(Route::TEXT, failure))
        }
    }
}

/// The `output` file, created only as a new one when `new_file`, or stdout
/// without one.
fn open(output: Option<&str>, new_file: bool) -> Result<Box<dyn Write>, Failure> {
    let Some(path) = output else {
        return Ok(Box::new(io::stdout().lock()));
    };
    let file = if new_file {
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
    } else {
        fs::File::create(path)
    };
    match file {
        Ok(file) => Ok(Box::new(file)),
        Err(error) => Err(Failure::new(Code::WriteOutput, format!("{path}: {error}"))),
    }
}

/// `write_output`, creating `output` only as a new file when `new_file`,
/// or why it was left unwritten.
fn write_to(
    output: Option<&str>,
    new_file: bool,
    write: impl FnOnce(&mut dyn Write) -> io::Result<()>,
) -> Result<(), Unwritten> {
    let mut writer = BufWriter::new(open(output, new_file).map_err(Unwritten::Failed)?);
    write(&mut writer)
        .and_then(|()| writer.flush())
        .map_err(|error| Unwritten::of(error, output))
}

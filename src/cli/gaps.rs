//! The gaps of an answer in text, the one owner of their lines for every
//! operation that has them (`docs/agent-reading-design.md`, "Misses and
//! gaps"). A gap is a place that has the name asked for and could not be
//! judged, or an import that leads nowhere. Those of one cause are one line,
//! which names the first of its places, so that a reader sees every cause and
//! can check a few places by hand. A document keeps each gap, whatever its
//! limits are.

use super::delivery::{Cap, Display};
use super::navigation::on_one_line;
use super::paths::{self, place};
use super::references::{count, location_text, spelled};
use super::registry::{GAPS, PLACES};
use serde::Deserialize;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;
use typescript_parser::references::{
    Location, MissingModule, ReferenceCause, ReferenceGap, ReferenceGapReason,
};

/// What a line starts with, one of a missing module before its name, and
/// before that of a package.
const GAP: &str = "gap: ";
const CANNOT_RESOLVE: &str = "gap: cannot resolve ";
const PACKAGE: &str = "package ";

/// The lines of an answer's gaps, each on a line of its own that starts with
/// a line break, and the notice of what its limit leaves out: of the lines,
/// and of the places on those that are shown.
pub(super) fn text(project: &Path, gaps: &[ReferenceGap], display: &Display) -> (String, String) {
    let causes = causes(project, gaps);
    let lines = display.cap(&GAPS);
    let returned = lines.shown(causes.len());
    let places = display.cap(&PLACES);
    let mut text = String::new();
    let mut is_cut = false;
    for cause in &causes[..returned] {
        cause.write(&mut text, project, places);
        is_cut |= cause.most_items() > places.shown(usize::MAX);
    }
    let of_each = is_cut.then(|| count(places.shown(usize::MAX), "place", "places"));
    let notice = lines.notice_of_each(&paths::shown(project), causes.len(), returned, of_each);
    (text, notice)
}

/// Whether `line` is one of a gap (`Cause::write`): whole, up to the places in
/// parentheses, since the name of a file may begin with its words. What it
/// depends on stands indented below, as nothing that names a place does.
pub(super) fn is_line(line: &str) -> bool {
    let names_a_cause = || {
        if let Some(name) = line.strip_prefix(CANNOT_RESOLVE) {
            let name = name.strip_prefix(PACKAGE).unwrap_or(name);
            let mut names = serde_json::Deserializer::from_str(name).into_iter::<String>();
            let is_name = names.next()?.is_ok();
            return Some(is_name && name[names.byte_offset()..].starts_with(" ("));
        }
        let (reason, message) = line.strip_prefix(GAP)?.split_once(": ")?;
        let reason = ReferenceGapReason::deserialize(&serde_json::Value::from(reason));
        Some(reason.is_ok() && message.contains(" ("))
    };
    let ends_in_places = || {
        let places = line.strip_suffix(')')?;
        let mut numbers = places.rsplit(':').take(2);
        let is_place = numbers.all(|number| number.parse::<usize>().is_ok());
        Some(is_place || places.ends_with(", …"))
    };
    names_a_cause() == Some(true) && ends_in_places() == Some(true)
}

/// What makes gaps one line. Two that a line would name alike, as a package
/// and a file may be, stay two.
#[derive(PartialEq, Eq, Hash)]
enum Key<'a> {
    Module(&'a MissingModule),
    /// `REASON: MESSAGE`, as the line has them.
    Other(String),
}

/// The gaps that one line stands for.
struct Cause<'a> {
    /// The missing module that it names, or `REASON: MESSAGE`.
    name: String,
    is_module: bool,
    places: Vec<&'a Location>,
    /// What the gaps depend on, where it says more than they do, each once.
    dependencies: Vec<(String, Vec<&'a Location>)>,
    /// How many more the library left out.
    omitted: usize,
}

/// The causes of `gaps`: the missing modules and then the others, each by the
/// number of their places, the most first.
fn causes<'a>(project: &Path, gaps: &'a [ReferenceGap]) -> Vec<Cause<'a>> {
    let mut causes: Vec<Cause> = Vec::new();
    let mut known: HashMap<Key, usize> = HashMap::new();
    for gap in gaps {
        let key = match &gap.module {
            Some(module) => Key::Module(module),
            None => Key::Other(format!(
                "{}: {}",
                spelled(gap.reason),
                on_one_line(&gap.message)
            )),
        };
        let index = *known.entry(key).or_insert_with_key(|key| {
            causes.push(Cause {
                name: match key {
                    Key::Module(module) => module.named(|path| place(Some(project), path)),
                    Key::Other(name) => name.clone(),
                },
                is_module: gap.module.is_some(),
                places: Vec::new(),
                dependencies: Vec::new(),
                omitted: 0,
            });
            causes.len() - 1
        });
        causes[index].add(gap);
    }
    causes.sort_by(|a, b| {
        let order = |cause: &Cause| (!cause.is_module, std::cmp::Reverse(cause.places.len()));
        order(a).cmp(&order(b)).then_with(|| a.name.cmp(&b.name))
    });
    causes
}

fn add_place<'a>(places: &mut Vec<&'a Location>, place: &'a Location) {
    // The gaps of an answer are in the order of their places.
    if places.last().is_none_or(|last| *last != place) {
        places.push(place);
    }
}

impl<'a> Cause<'a> {
    fn add(&mut self, gap: &'a ReferenceGap) {
        add_place(&mut self.places, &gap.location);
        self.omitted += gap.omitted_causes.unwrap_or(0);
        for dependency in &gap.causes {
            let ReferenceCause {
                reason,
                location,
                message,
            } = dependency;
            if (*reason, message) == (gap.reason, &gap.message) {
                continue;
            }
            let name = format!("{}: {}", spelled(reason), on_one_line(message));
            let known = self
                .dependencies
                .iter()
                .position(|(known, _)| *known == name);
            let index = known.unwrap_or_else(|| {
                self.dependencies.push((name, Vec::new()));
                self.dependencies.len() - 1
            });
            if let Some(location) = location {
                add_place(&mut self.dependencies[index].1, location);
            }
        }
    }

    /// The most items that a line of it has: places, or lines of what the gaps
    /// depend on.
    fn most_items(&self) -> usize {
        let dependencies = self.dependencies.iter().map(|(_, places)| places.len());
        let items = [self.places.len(), self.dependencies.len()];
        dependencies.chain(items).max().unwrap_or(0)
    }

    /// `gap: cannot resolve MODULE (PLACES)` or
    /// `gap: REASON: MESSAGE (PLACES)`, then what the gaps depend on, and how
    /// many more of those there are.
    fn write(&self, text: &mut String, project: &Path, cap: Cap) {
        let (start, one, many) = match self.is_module {
            true => (CANNOT_RESOLVE, "import", "imports"),
            false => (GAP, "place", "places"),
        };
        let _ = write!(text, "\n{start}{}", self.name);
        places_text(text, project, &self.places, (one, many), cap);
        let shown = cap.shown(self.dependencies.len());
        for (name, places) in &self.dependencies[..shown] {
            let _ = write!(text, "\n  cause: {name}");
            places_text(text, project, places, ("place", "places"), cap);
        }
        let omitted = self.dependencies.len() - shown + self.omitted;
        if omitted > 0 {
            let _ = write!(
                text,
                "\n  … {}",
                count(omitted, "more cause", "more causes")
            );
        }
    }
}

/// ` (FILE:LINE:COLUMN)`, or for more places ` (N places: A, B, C, …)`, with
/// the first that the limit shows.
fn places_text(
    text: &mut String,
    project: &Path,
    places: &[&Location],
    (one, many): (&str, &str),
    cap: Cap,
) {
    let shown = cap.shown(places.len());
    let mut names: Vec<String> = places[..shown]
        .iter()
        .map(|place| location_text(project, place))
        .collect();
    if shown < places.len() {
        names.push("…".into());
    }
    let names = names.join(", ");
    let _ = match places.len() {
        0 => Ok(()),
        1 => write!(text, " ({names})"),
        total => write!(text, " ({}: {names})", count(total, one, many)),
    };
}

#[cfg(test)]
mod tests {
    use super::text;
    use crate::cli::delivery::{Display, Limit};
    use crate::cli::registry::OperationId;
    use std::path::Path;
    use typescript_parser::references::{
        Location, ReferenceCause, ReferenceGap, ReferenceGapReason,
    };
    use typescript_parser::source::SourcePosition;

    fn location(line: usize, column: usize) -> Location {
        let position = SourcePosition { line, column };
        Location {
            file: "src/use.ts".into(),
            start: position,
            end: position,
        }
    }

    /// What a gap depends on is said once, unless the gap says it itself. One
    /// without a declaration site, such as a compiler global, has no place to
    /// print, and those the library left out are counted, never dropped
    /// silently.
    #[test]
    fn a_line_has_every_other_cause_and_counts_those_omitted() {
        let reason = ReferenceGapReason::JsxTypingRequired;
        let message = "Receiver typing requires JSX typing";
        let cause = |reason, location, message: &str| ReferenceCause {
            reason,
            location,
            message: message.into(),
        };
        let gap = |line, omitted_causes| ReferenceGap {
            reason,
            location: location(line, 6),
            message: message.into(),
            module: None,
            causes: vec![
                cause(reason, Some(location(line, 6)), message),
                cause(
                    ReferenceGapReason::ErrorType,
                    Some(location(2, 1)),
                    "located",
                ),
                cause(ReferenceGapReason::UnresolvedSymbol, None, "global"),
            ],
            omitted_causes,
        };
        let lines = "
gap: jsx_typing_required: Receiver typing requires JSX typing (2 places: /work/src/use.ts:8:6, /work/src/use.ts:9:6)
  cause: error_type: located (/work/src/use.ts:2:1)
  cause: unresolved_symbol: global";
        for (omitted, last) in [
            (None, ""),
            (Some(1), "\n  … 1 more cause"),
            (Some(3), "\n  … 3 more causes"),
        ] {
            let operation = OperationId::References.operation();
            let display = Display::new(operation, Limit::Default, false, Vec::new());
            let gaps = [gap(8, omitted), gap(9, None)];
            let (text, notice) = text(Path::new("/work/tsconfig.json"), &gaps, &display);
            assert_eq!((text, notice), (format!("{lines}{last}"), String::new()));
        }
    }
}

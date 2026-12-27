//! What a miss of a dotted name says, for every operation that looks through
//! the type of the part that a declaration has: what was found, what lacks the
//! rest, and the commands that go on from there. The library says all of it
//! (`typescript_parser::references::MissedMember`); each command here selects
//! what the text before it names.

use super::command_line;
use super::navigation::on_one_line;
use super::paths::{self, place};
use super::references::{Selecting, count, file_text, named, on_a_use, search};
use super::registry::FlagId;
use super::selector;
use std::fmt::Write as _;
use std::path::Path;
use typescript_parser::references::{
    MissedHead, MissedMember, ReferenceAnchor, ReferenceFilters, ReferenceQuery, SomeAlternatives,
};

/// The request whose name was missed, as its commands repeat it.
pub(super) struct Following<'a> {
    pub(super) operation: FlagId,
    pub(super) project: &'a Path,
    /// `--project` as the request spells it.
    pub(super) config: &'a str,
    pub(super) name: &'a str,
    pub(super) file: Option<&'a Path>,
    pub(super) filters: &'a ReferenceFilters,
}

/// The commands that go on from a miss, each with what it is for: what the head
/// has, and the name in the files that the request leaves out.
pub(super) fn commands(
    member: &MissedMember,
    of: &Following,
    shown: impl Fn(&str) -> String + Copy,
) -> Vec<(String, Vec<String>)> {
    let mut commands = Vec::new();
    if let Some(head) = &member.head
        && head.no_members.is_none()
        && let Some((what, argv)) = listing(head, of, shown)
    {
        commands.push((what.to_owned(), argv));
    }
    if let (Some(declared), Some(file), false) =
        (&member.elsewhere, of.file, member.elsewhere_lacks)
    {
        let mut argv = search(of.config, Selecting::Name(of.name), of.filters, shown);
        argv[1] = of.operation.to_string();
        let what = match declared == of.name {
            true => "it".to_owned(),
            false => on_one_line(declared),
        };
        let without = file_text(of.project, file);
        let what = format!("another file declares {what}; search without {without}");
        commands.push((what, argv));
    }
    commands
}

/// The command that lists the members of what was found: those of its type, or
/// what a namespace, which has none, declares.
fn listing(
    head: &MissedHead,
    of: &Following,
    shown: impl Fn(&str) -> String,
) -> Option<(&'static str, Vec<String>)> {
    let mut argv = vec!["tsparse".to_owned()];
    let at = |anchor: &ReferenceAnchor| {
        let place = selector::at(&shown(&anchor.file), anchor.position);
        [FlagId::At.to_string(), place]
    };
    let project = [FlagId::Project.to_string(), of.config.to_owned()];
    let Some(members) = &head.members else {
        let declaration = head.declaration.as_ref()?;
        argv.push(FlagId::Show.to_string());
        argv.extend(project);
        argv.extend(at(declaration));
        return Some(("see its declaration", argv));
    };
    argv.extend([FlagId::Type.to_string(), FlagId::Expand.to_string()]);
    argv.extend(project);
    match members {
        ReferenceQuery::At { file, position } => argv.extend(at(&ReferenceAnchor {
            file: file.to_str()?.to_owned(),
            position: *position,
        })),
        ReferenceQuery::Name { name, file } => {
            let file = shown(file.as_ref()?.to_str()?);
            argv.extend(selector::naming(&file, name));
        }
    }
    Some(("see its members", argv))
}

/// The diagnostic after `CONFIG: `.
pub(super) fn text(member: &MissedMember, of: &Following) -> String {
    let mut text = format!("no declaration matches {}", named(of.name));
    if let Some(file) = of.file {
        let file = file_text(of.project, file);
        let _ = write!(text, "; candidates narrowed to {file}");
    }
    let last = on_one_line(of.name.rsplit('.').next().unwrap_or(of.name));
    match &member.head {
        Some(head) => lacks(&mut text, head, of.project),
        None if of.name.split('.').any(str::is_empty) => {
            text.push_str("; one of its parts is empty");
        }
        None => {
            let first = of.name.split('.').next().unwrap_or(of.name);
            let nothing = match of.file {
                Some(_) => "nothing there declares or imports",
                None => "nothing declares",
            };
            let _ = write!(text, "; {nothing} {}", named(first));
        }
    }
    let shown = |file: &str| place(Some(of.project), file);
    for (what, argv) in commands(member, of, shown) {
        let _ = write!(text, "\n  {what} with: {}", command_line::render(&argv));
    }
    if let (Some(declared), Some(file), true) = (&member.elsewhere, of.file, member.elsewhere_lacks)
    {
        let _ = write!(
            text,
            "\n  another file declares {}; a search without {} finds no {} either",
            on_one_line(declared),
            file_text(of.project, file),
            on_one_line(of.name)
        );
    }
    // One that has all of the name is the answer, and not one like it.
    if !member.declared.is_empty() && member.elsewhere.as_deref() != Some(of.name) {
        let listed = member.declared.len();
        let all = count(member.declared_count, "declaration", "declarations");
        let _ = match member.declared_count {
            1 => write!(text, "\n  {all} has the name {last}:"),
            count if count == listed => write!(text, "\n  {all} have the name {last}:"),
            _ => write!(text, "\n  {all} have the name {last}, among them:"),
        };
        for member in &member.declared {
            let at = member.search.as_ref().unwrap_or(&member.anchor);
            let called = match (&member.search, &member.selector) {
                (None, _) => {
                    let named = member.named.as_deref().map(|name| (&*member.file, name));
                    format!("(no position on it: {})", selects(of.project, named, &last))
                }
                (Some(_), Some(selector)) => on_one_line(selector),
                (Some(_), None) => "(position only)".to_owned(),
            };
            let at = selector::at(&shown(&at.file), at.position);
            let _ = write!(text, "\n  {at} {called}");
        }
    }
    text
}

/// `; the type of HEAD, at FILE:LINE:COLUMN, has no member NAME`.
fn lacks(text: &mut String, head: &MissedHead, project: &Path) {
    let first = &head.anchor;
    let at = selector::at(&paths::place(Some(project), &first.file), first.position);
    let name = on_one_line(&head.name);
    let missing = on_one_line(&head.missing);
    let found = match head.found == head.name {
        true => format!("{name}, at {at}"),
        false => format!("{}, by {name} at {at}", on_one_line(&head.found)),
    };
    // A namespace has members itself.
    let of = if head.namespace { "" } else { "the type of " };
    let found = format!("{of}{found}");
    let _ = match head.count {
        1 => write!(text, "; {found},"),
        count => write!(
            text,
            "; none of the {count} declarations of {name} has it: {found},"
        ),
    };
    let _ = match &head.no_members {
        Some(special) => write!(text, " is {special}, which has no members to find"),
        None => write!(text, " has no member {missing}"),
    };
    if head.indexed {
        let _ = write!(
            text,
            ", but an index signature that a use of {missing} reads"
        );
    }
}

/// How to select one of `candidates` symbols, of which a position on a
/// declaration selects `placed`. The row of any other says what does.
pub(super) fn select_one(placed: usize, candidates: usize) -> String {
    let at = format!("select one with {} FILE:LINE:COLUMN", FlagId::At);
    match placed {
        0 => "each row says what selects it".to_owned(),
        _ if placed == candidates => at,
        _ => format!("{at}, or as its row says"),
    }
}

/// The name in a file that `query` is, if it is one.
pub(super) fn in_file(query: Option<&ReferenceQuery>) -> Option<(&str, &str)> {
    match query? {
        ReferenceQuery::Name {
            name,
            file: Some(file),
        } => Some((file.to_str()?, name)),
        ReferenceQuery::Name { file: None, .. } | ReferenceQuery::At { .. } => None,
    }
}

/// What selects a member that no position on a declaration does: its name in
/// a file, `named`, or a use of it. `last` is the name of the member itself.
pub(super) fn selects(project: &Path, named: Option<(&str, &str)>, last: &str) -> String {
    match named {
        Some((file, name)) => {
            let selector = selector::naming(&place(Some(project), file), name);
            format!("{} selects it", command_line::render(&selector))
        }
        None => format!("{}, selects it", on_a_use(&on_one_line(last), "it")),
    }
}

/// How many alternatives of a union have what `name` selects, as it follows the
/// name: ` in 1 of 2 alternatives`, and then of each part before its end
/// ``, `Shape.r` in 1 of 2 alternatives``. So each count follows its own name.
pub(super) fn some(name: &str, alternatives: &[SomeAlternatives]) -> Option<String> {
    let mut text = String::new();
    let (whole, parts): (Vec<_>, Vec<_>) = alternatives.iter().partition(|some| some.name == name);
    for some in whole.into_iter().chain(parts) {
        if some.name != name {
            let _ = write!(text, ", `{}`", some.name);
        }
        let _ = write!(text, " in {} of {} alternatives", some.count, some.total);
    }
    (!text.is_empty()).then_some(text)
}

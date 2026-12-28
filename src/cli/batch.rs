//! Read and edit batches share a strict JSON decoder and selector syntax.
//! Keep duplicate members and collect every structural issue in input
//! order before opening any target. Only edits can search a project or
//! name a fragment.

use crate::cli::failure::Code;
use crate::cli::help;
use crate::cli::registry::OperationId;
use crate::cli::request;
use crate::cli::selector::{self, Unlocated};
use crate::cli::{Failure, Issue};
use serde::Deserialize;
use serde::de::{self, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::Value;
use std::fmt;
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};
use typescript_parser::editing::{Operation, TextReplacement};
use typescript_parser::navigation::{NameFilter, NameSelector, Selector, ShowQuery, TestPath};

/// Read a selection list or fragment from a file, or stdin for `-`, exactly.
pub(super) fn read_input(path: &Path) -> Result<String, Failure> {
    if path == Path::new("-") {
        let mut text = String::new();
        io::stdin()
            .read_to_string(&mut text)
            .map_err(|error| Failure::new(Code::Read, format!("-: {error}")))?;
        return Ok(text);
    }
    std::fs::read_to_string(path)
        .map_err(|error| Failure::new(Code::Read, format!("{}: {error}", path.display())))
}

/// An edit whose target is known and whose fragment may still have to be
/// read.
pub(super) struct Pending {
    pub(super) operation: Operation,
    pub(super) target: ShowQuery,
    pub(super) fragment: Fragment,
}

pub(super) enum Fragment {
    Inline(String),
    /// A file, or stdin for `-`.
    From(PathBuf),
}

pub(super) fn edits(path: &Path) -> Result<Vec<Pending>, Failure> {
    let edits = decode(
        path,
        &read_input(path)?,
        Schema {
            operation: OperationId::EditBatch,
            key: "edits",
            item: "edit",
            invalid: "not an edit batch",
            parse: edit,
        },
    )?;
    if path == Path::new("-")
        && let Some(index) = edits.iter().position(
            |edit| matches!(&edit.fragment, Fragment::From(from) if from == Path::new("-")),
        )
    {
        return Err(Failure::new(
            Code::Operands,
            format!(
                "edits[{index}].from cannot read stdin because --edit-batch - reads the batch from stdin. Give a fragment or a file."
            ),
        ));
    }
    Ok(edits)
}

pub(super) fn selections(path: &Path) -> Result<Vec<(PathBuf, Selector)>, Failure> {
    decode(
        path,
        &read_input(path)?,
        Schema {
            operation: OperationId::ShowBatch,
            key: "selections",
            item: "selection",
            invalid: "not a selection batch",
            parse: selection,
        },
    )
}

struct Schema<T> {
    operation: OperationId,
    key: &'static str,
    item: &'static str,
    invalid: &'static str,
    parse: fn(usize, &str, &Node, &mut Found) -> Option<T>,
}

fn decode<T>(path: &Path, text: &str, schema: Schema<T>) -> Result<Vec<T>, Failure> {
    let invalid = |summary: &str, issues| {
        Failure::new(Code::Batch, format!("{}: {summary}", path.display()))
            .with_issues(issues)
            .with_next(help::help_argv(schema.operation.operation()))
    };
    let document: Node = serde_json::from_str(text).map_err(|error| {
        invalid(
            "not JSON",
            vec![Issue {
                path: "$".into(),
                message: error.to_string(),
            }],
        )
    })?;
    let mut found = Found::default();
    let items = batch(&document, &mut found, &schema);
    if found.issues.is_empty() {
        return Ok(items);
    }
    let summary = match (found.document, found.items.len()) {
        (true, _) => schema.invalid.into(),
        (false, 1) => format!("1 {} is invalid", schema.item),
        (false, count) => format!("{count} {} are invalid", schema.key),
    };
    Err(invalid(&summary, found.issues))
}

/// A JSON value as written. An object keeps every member in order, one
/// given twice included, which `serde_json::Value` would keep only once, so
/// the validator can refuse it as decoding into a struct did.
enum Node {
    Null,
    Bool(bool),
    Scalar,
    String(String),
    Array(Vec<Node>),
    Object(Vec<(String, Node)>),
}

impl<'de> Deserialize<'de> for Node {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(NodeVisitor)
    }
}

struct NodeVisitor;

impl<'de> Visitor<'de> for NodeVisitor {
    type Value = Node;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a JSON value")
    }

    fn visit_unit<E: de::Error>(self) -> Result<Node, E> {
        Ok(Node::Null)
    }

    fn visit_bool<E: de::Error>(self, value: bool) -> Result<Node, E> {
        Ok(Node::Bool(value))
    }

    fn visit_i64<E: de::Error>(self, _: i64) -> Result<Node, E> {
        Ok(Node::Scalar)
    }

    fn visit_u64<E: de::Error>(self, _: u64) -> Result<Node, E> {
        Ok(Node::Scalar)
    }

    fn visit_f64<E: de::Error>(self, _: f64) -> Result<Node, E> {
        Ok(Node::Scalar)
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<Node, E> {
        Ok(Node::String(text.to_owned()))
    }

    fn visit_string<E: de::Error>(self, text: String) -> Result<Node, E> {
        Ok(Node::String(text))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Node, A::Error> {
        let mut nodes = Vec::new();
        while let Some(node) = items.next_element()? {
            nodes.push(node);
        }
        Ok(Node::Array(nodes))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut entries: A) -> Result<Node, A::Error> {
        let mut members = Vec::new();
        while let Some(member) = entries.next_entry()? {
            members.push(member);
        }
        Ok(Node::Object(members))
    }
}

/// The items with issues and whether any issue concerns the document.
#[derive(Default)]
struct Found {
    issues: Vec<Issue>,
    /// The index of each item with an issue, once each.
    items: Vec<usize>,
    /// An issue concerns the document rather than one item.
    document: bool,
}

impl Found {
    fn document(&mut self, path: impl Into<String>, message: impl Into<String>) {
        self.document = true;
        self.push(path.into(), message.into());
    }

    fn item(&mut self, index: usize, path: impl Into<String>, message: impl Into<String>) {
        if self.items.last() != Some(&index) {
            self.items.push(index);
        }
        self.push(path.into(), message.into());
    }

    fn push(&mut self, path: String, message: String) {
        self.issues.push(Issue { path, message });
    }
}

/// `key` as a member of the JSON path `parent`: `parent.key` when it is an
/// identifier, and otherwise `parent["key"]`, quoted as JSON quotes it.
fn member(parent: &str, key: &str) -> String {
    let identifier = key
        .chars()
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    match (identifier, parent.is_empty()) {
        (true, true) => key.to_owned(),
        (true, false) => format!("{parent}.{key}"),
        (false, _) => format!("{parent}[{}]", Value::String(key.to_owned())),
    }
}

fn batch<T>(document: &Node, found: &mut Found, schema: &Schema<T>) -> Vec<T> {
    let key = schema.key;
    let Node::Object(members) = document else {
        found.document("$", format!(r#"expected {{"{key}": [...]}}"#));
        return Vec::new();
    };
    let mut seen = false;
    let mut results = Vec::new();
    for (name, value) in members {
        if name != key {
            found.document(member("", name), "unknown field");
        } else if seen {
            found.document(key, "given more than once");
        } else {
            seen = true;
            match value {
                Node::Array(items) if items.is_empty() => {
                    found.document(key, format!("the batch has no {key}"));
                }
                Node::Array(items) => {
                    for (index, node) in items.iter().enumerate() {
                        if let Some(item) =
                            (schema.parse)(index, &format!("{key}[{index}]"), node, found)
                        {
                            results.push(item);
                        }
                    }
                }
                _ => found.document(key, format!("expected an array of {key}")),
            }
        }
    }
    if !seen {
        found.document(key, "missing field");
    }
    results
}

/// A string member of an item as given.
#[derive(Clone, Copy)]
enum Given<'a> {
    /// Not written, or `null`.
    Absent,
    Text(&'a str),
    /// Written as another type, an issue already found.
    Invalid,
}

impl<'a> Given<'a> {
    /// A field of the item at `index`, at `path`, as `value` gives it,
    /// adding an issue to `found` when it is not a string.
    fn of(found: &mut Found, index: usize, path: String, value: &'a Node) -> Self {
        match value {
            Node::Null => Given::Absent,
            Node::String(text) => Given::Text(text),
            Node::Bool(_) | Node::Scalar | Node::Array(_) | Node::Object(_) => {
                found.item(index, path, "expected a string");
                Given::Invalid
            }
        }
    }

    fn is_given(self) -> bool {
        !matches!(self, Given::Absent)
    }
}

/// Decode known fields in source order, including non-string fields
/// specific to a read or edit. A duplicate never overwrites a value.
fn fields<'a, const N: usize>(
    index: usize,
    path: &str,
    node: &'a Node,
    found: &mut Found,
    keys: [&str; N],
    mut visit: impl FnMut(&mut Found, &str, String, &'a Node),
) -> Option<[bool; N]> {
    let Node::Object(members) = node else {
        found.item(index, path, "expected an object");
        return None;
    };
    let mut seen = [false; N];
    for (key, value) in members {
        let field = member(path, key);
        match keys.iter().position(|name| name == key) {
            None => found.item(index, field, "unknown field"),
            Some(i) if seen[i] => found.item(index, field, "given more than once"),
            Some(i) => {
                seen[i] = true;
                visit(found, key, field, value);
            }
        }
    }
    Some(seen)
}

fn located(
    index: usize,
    path: &str,
    found: &mut Found,
    at: Given,
    file: Given,
) -> Option<(PathBuf, typescript_parser::source::SourcePosition)> {
    let field = |key| member(path, key);
    // An at is checked whatever else is wrong, beside the file given for
    // it: one of another type is given too, though it names no path.
    match at {
        Given::Text(at) => {
            let file = match file {
                Given::Absent => None,
                Given::Text(file) => Some(PathBuf::from(file)),
                Given::Invalid => Some(PathBuf::new()),
            };
            match selector::locate(at, file) {
                Ok(location) => Some(location),
                Err(Unlocated::Malformed) => {
                    found.item(
                        index,
                        field("at"),
                        format!("expects LINE:COLUMN or FILE:LINE:COLUMN, got {at}"),
                    );
                    None
                }
                Err(Unlocated::FileTwice) => {
                    found.item(
                        index,
                        field("file"),
                        "at FILE:LINE:COLUMN names the file; omit file",
                    );
                    None
                }
                Err(Unlocated::NoFile) => {
                    found.item(
                        index,
                        field("at"),
                        "LINE:COLUMN needs file, or give FILE:LINE:COLUMN",
                    );
                    None
                }
            }
        }
        Given::Absent | Given::Invalid => None,
    }
}

fn target(
    index: usize,
    path: &str,
    found: &mut Found,
    name: Given,
    at: Given,
    file: Given,
) -> Option<ShowQuery> {
    if name.is_given() == at.is_given() {
        found.item(index, path, "give exactly one of name and at");
    }
    match (name, located(index, path, found, at, file), file) {
        (Given::Text(name), None, Given::Absent) => Some(ShowQuery::Name {
            name: name.to_owned(),
            file: None,
        }),
        (Given::Text(name), None, Given::Text(file)) => Some(ShowQuery::Name {
            name: name.to_owned(),
            file: Some(PathBuf::from(file)),
        }),
        (_, Some((file, position)), _) => Some(ShowQuery::At { file, position }),
        _ => None, // Invalid field or selector, already reported.
    }
}

fn selection(
    index: usize,
    path: &str,
    node: &Node,
    found: &mut Found,
) -> Option<(PathBuf, Selector)> {
    let (mut name, mut at, mut file) = (Given::Absent, Given::Absent, Given::Absent);
    let mut filter = NameFilter::default();
    let mut test = None;
    let seen = fields(
        index,
        path,
        node,
        found,
        ["name", "at", "file", "kind", "top_level", "test_path"],
        |found, key, field, value| match key {
            "name" => name = Given::of(found, index, field, value),
            "at" => at = Given::of(found, index, field, value),
            "file" => file = Given::of(found, index, field, value),
            "kind" => match value {
                Node::String(kind) => match request::name_kind(kind) {
                    Ok(kind) => filter.kind = Some(kind),
                    Err(message) => found.item(index, field, message),
                },
                _ => found.item(index, field, "expected an outline kind"),
            },
            "top_level" => match value {
                Node::Bool(flag) => filter.top_level = *flag,
                _ => found.item(index, field, "expected a boolean"),
            },
            "test_path" => match test_path(value) {
                Ok(path) => test = Some(path),
                Err(message) => found.item(index, field, message),
            },
            _ => unreachable!(),
        },
    )?;
    let [_, _, _, kind, top_level, test_given] = seen;
    if usize::from(name.is_given()) + usize::from(at.is_given()) + usize::from(test_given) != 1 {
        found.item(index, path, "give exactly one of name, at and test_path");
    }
    if (kind || top_level) && !name.is_given() {
        found.item(index, path, "kind and top_level require name");
    }
    let (file, selector) = if at.is_given() {
        let (file, position) = located(index, path, found, at, file)?;
        (file, Selector::At(position))
    } else {
        let selector = match (name, test) {
            (Given::Text(name), _) => Selector::Name(NameSelector {
                name: name.into(),
                filter,
            }),
            (_, Some(path)) => Selector::TestPath(path),
            _ => return None,
        };
        let Given::Text(file) = file else {
            if !file.is_given() {
                found.item(
                    index,
                    member(path, "file"),
                    "give a file for name or test_path",
                );
            }
            return None;
        };
        (PathBuf::from(file), selector)
    };
    if file.as_os_str().is_empty() || file == Path::new("-") {
        found.item(index, path, "give a named source file");
        return None;
    }
    Some((file, selector))
}

fn test_path(value: &Node) -> Result<TestPath, &'static str> {
    let Node::Array(items) = value else {
        return Err("expected an array of strings");
    };
    let segments = items
        .iter()
        .map(|value| match value {
            Node::String(segment) => Ok(segment.clone()),
            _ => Err("expected an array of strings"),
        })
        .collect::<Result<Vec<_>, _>>()?;
    TestPath::try_from(segments)
}

fn edit(index: usize, path: &str, node: &Node, found: &mut Found) -> Option<Pending> {
    let issues = found.issues.len();
    let mut action = None;
    let mut reexport = None;
    let [mut to, mut old, mut new] = [Given::Absent; 3];
    let [mut name, mut at, mut file, mut fragment, mut from] = [Given::Absent; 5];
    let seen = fields(
        index,
        path,
        node,
        found,
        [
            "operation",
            "name",
            "at",
            "file",
            "fragment",
            "from",
            "to",
            "old",
            "new",
            "reexport",
        ],
        |found, key, field, value| match key {
            "reexport" => match value {
                Node::Null => {}
                Node::Bool(flag) => reexport = Some(*flag),
                _ => found.item(index, field, "expected a boolean"),
            },
            "old" => old = Given::of(found, index, field, value),
            "new" => new = Given::of(found, index, field, value),
            "to" => to = Given::of(found, index, field, value),
            "operation" => action = operation(found, index, field, value),
            "name" => name = Given::of(found, index, field, value),
            "at" => at = Given::of(found, index, field, value),
            "file" => file = Given::of(found, index, field, value),
            "fragment" => fragment = Given::of(found, index, field, value),
            "from" => from = Given::of(found, index, field, value),
            _ => unreachable!(),
        },
    )?;
    if !seen[0] {
        found.item(index, member(path, "operation"), "missing field");
    }
    let target = if matches!(action, Some(Operation::AddImport | Operation::RemoveImport)) {
        if name.is_given() || at.is_given() {
            found.item(
                index,
                path,
                "an import selects its binding from the fragment, give only file",
            );
        }
        match file {
            Given::Text(file) if !file.is_empty() && file != "-" => Some(ShowQuery::At {
                file: file.into(),
                position: typescript_parser::source::SourcePosition { line: 1, column: 1 },
            }),
            Given::Invalid => None,
            Given::Text(_) | Given::Absent => {
                found.item(
                    index,
                    member(path, "file"),
                    "an import needs a named source file",
                );
                None
            }
        }
    } else {
        target(index, path, found, name, at, file)
    };
    if reexport.is_some() && action != Some(Operation::MoveDeclaration) {
        found.item(
            index,
            member(path, "reexport"),
            "reexport requires move_declaration",
        );
    }
    if action != Some(Operation::ReplaceText) && (old.is_given() || new.is_given()) {
        found.item(index, path, "old and new require replace_text");
    }
    if action == Some(Operation::DeleteDeclaration) {
        if fragment.is_given() || from.is_given() || to.is_given() {
            found.item(
                index,
                path,
                "delete_declaration takes only a selector and file",
            );
        }
        fragment = Given::Text("");
    } else if action == Some(Operation::RemoveReexport) {
        if !matches!(target, Some(ShowQuery::Name { file: Some(_), .. }))
            || fragment.is_given()
            || from.is_given()
            || to.is_given()
        {
            found.item(
                index,
                path,
                "remove_reexport takes only file and the exported name",
            );
        }
        fragment = Given::Text("");
    } else if action == Some(Operation::ReplaceText) {
        if fragment.is_given() || from.is_given() || to.is_given() {
            found.item(
                index,
                path,
                "replace_text takes old and new instead of fragment, from or to",
            );
        }
        if matches!(old, Given::Absent | Given::Text("")) {
            found.item(index, member(path, "old"), "give nonempty text to find");
        }
        if matches!(new, Given::Absent) {
            found.item(index, member(path, "new"), "give the replacement text");
        }
    } else if matches!(
        action,
        Some(Operation::MoveDeclaration | Operation::RenameSymbol)
    ) {
        if fragment.is_given() || from.is_given() {
            found.item(index, path, "give to instead of fragment or from");
        }
        match to {
            Given::Invalid => {}
            Given::Absent | Given::Text("") => {
                found.item(index, member(path, "to"), "give a nonempty destination")
            }
            Given::Text("-") if action == Some(Operation::MoveDeclaration) => {
                found.item(index, member(path, "to"), "give a named destination file")
            }
            Given::Text(_) => {}
        }
        fragment = to;
        if reexport == Some(true) {
            action = Some(Operation::MoveForward);
        }
    } else {
        if to.is_given() && action.is_some() {
            found.item(index, path, "to requires a project refactoring");
        }
        if fragment.is_given() == from.is_given() && (action.is_some() || fragment.is_given()) {
            found.item(index, path, "give exactly one of fragment and from");
        }
    }
    if found.issues.len() > issues {
        return None;
    }
    let target = target.expect("an edit with no issue names its target");
    let fragment = if let (Given::Text(old), Given::Text(new)) = (old, new) {
        Fragment::Inline(
            TextReplacement {
                old: old.into(),
                new: new.into(),
            }
            .fragment(),
        )
    } else {
        match (fragment, from) {
            (Given::Text(fragment), _) => Fragment::Inline(fragment.to_owned()),
            (_, Given::Text(from)) => Fragment::From(PathBuf::from(from)),
            (Given::Absent | Given::Invalid, Given::Absent | Given::Invalid) => {
                unreachable!("an edit with no issue names its fragment")
            }
        }
    };
    Some(Pending {
        operation: action.expect("an edit with no issue has an operation"),
        target,
        fragment,
    })
}

/// The operation `value`, at `path`, names, or `None` when it names none,
/// which is an issue added to `found`. It is a string, whose names the
/// library's deserializer for its operations decides.
fn operation(found: &mut Found, index: usize, path: String, value: &Node) -> Option<Operation> {
    let name = match value {
        Node::String(name) => name,
        Node::Null | Node::Bool(_) | Node::Scalar | Node::Array(_) | Node::Object(_) => {
            found.item(index, path, "expected a string");
            return None;
        }
    };
    match serde_json::from_value(Value::String(name.clone())) {
        Ok(
            Operation::RenameBinding
            | Operation::Repoint
            | Operation::InsertImports
            | Operation::MoveForward,
        ) => {
            found.item(index, path, "internal project edit");
            None
        }
        Ok(Operation::ReceiveDeclaration) => {
            found.item(index, path, "use move_declaration to move an export");
            None
        }
        Ok(operation) => Some(operation),
        Err(_) => {
            // The persisted plan also knows the receiving half of a move.
            // It is never an operation a user can request in a batch.
            found.item(index, path, format!("unknown edit operation {name:?}"));
            None
        }
    }
}

/// Inverse of the batch decoder for a recorded public request. Targets
/// and fragments have already been made independent of the caller's cwd.
pub(super) fn recorded(request: &typescript_parser::editing::EditRequest) -> Option<String> {
    use serde_json::json;
    let mut edits = Vec::new();
    for e in &request.edits {
        let mut item = json!({"operation":e.operation.as_str()});
        let import = matches!(e.operation, Operation::AddImport | Operation::RemoveImport);
        match &e.target {
            ShowQuery::Name { file, name } => {
                item["name"] = json!(name);
                if let Some(file) = file {
                    item["file"] = json!(file.to_str()?);
                }
            }
            ShowQuery::At { file, position } => {
                item["file"] = json!(file.to_str()?);
                if !import {
                    item["at"] = json!(format!("{}:{}", position.line, position.column));
                }
            }
        }
        match e.operation {
            Operation::MoveDeclaration | Operation::MoveForward | Operation::RenameSymbol => {
                item["to"] = json!(e.fragment);
                if e.operation == Operation::MoveForward {
                    item["reexport"] = json!(true);
                }
            }
            Operation::ReplaceText => {
                let pair: TextReplacement = match serde_json::from_str(&e.fragment) {
                    Ok(pair) => pair,
                    Err(_) => return None,
                };
                item["old"] = json!(pair.old);
                item["new"] = json!(pair.new);
            }
            Operation::RemoveReexport | Operation::DeleteDeclaration => {}
            Operation::RenameBinding
            | Operation::InsertImports
            | Operation::ReceiveDeclaration
            | Operation::Repoint => return None,
            _ => item["fragment"] = json!(e.fragment),
        }
        edits.push(item);
    }
    Some(json!({"edits":edits}).to_string())
}

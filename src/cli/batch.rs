//! Read and edit batches share a strict JSON decoder and selector syntax.
//! Keep duplicate members and collect every structural issue in input
//! order before opening any target. Only edits can search a project or
//! name a fragment.

use crate::cli::failure::Code;
use crate::cli::help;
use crate::cli::registry::OperationId;
use crate::cli::request::{self, Unlocated};
use crate::cli::{Failure, Issue};
use serde::Deserialize;
use serde::de::{self, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::Value;
use std::fmt;
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};
use typescript_parser::editing::Operation;
use typescript_parser::navigation::{Selector, ShowQuery};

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
    let text = std::fs::read_to_string(path)
        .map_err(|error| Failure::new(Code::Read, format!("{}: {error}", path.display())))?;
    decode(
        path,
        &text,
        Schema {
            operation: OperationId::EditBatch,
            key: "edits",
            item: "edit",
            invalid: "not an edit batch",
            parse: edit,
        },
    )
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
    /// A boolean or a number, which no member of a batch takes.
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

    fn visit_bool<E: de::Error>(self, _: bool) -> Result<Node, E> {
        Ok(Node::Scalar)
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
            Node::Scalar | Node::Array(_) | Node::Object(_) => {
                found.item(index, path, "expected a string");
                Given::Invalid
            }
        }
    }

    fn is_given(self) -> bool {
        !matches!(self, Given::Absent)
    }
}

/// Read the known string fields in source order. Only an edit has
/// an operation, validated where it appears to keep issue order.
fn fields<'a, const N: usize>(
    index: usize,
    path: &str,
    node: &'a Node,
    found: &mut Found,
    keys: [&str; N],
    mut operation: Option<&mut Option<Operation>>,
) -> Option<[Given<'a>; N]> {
    let Node::Object(members) = node else {
        found.item(index, path, "expected an object");
        return None;
    };
    let mut seen_operation = false;
    let mut strings = [None; N];
    for (key, value) in members {
        let field = member(path, key);
        if key == "operation"
            && let Some(slot) = operation.as_deref_mut()
        {
            if seen_operation {
                found.item(index, field, "given more than once");
            } else {
                seen_operation = true;
                *slot = self::operation(found, index, field, value);
            }
        } else {
            match keys.iter().position(|name| name == key) {
                None => found.item(index, field, "unknown field"),
                Some(i) if strings[i].is_some() => found.item(index, field, "given more than once"),
                Some(i) => strings[i] = Some(Given::of(found, index, field, value)),
            }
        }
    }
    if operation.is_some() && !seen_operation {
        found.item(index, member(path, "operation"), "missing field");
    }
    Some(strings.map(|given| given.unwrap_or(Given::Absent)))
}

fn target(
    index: usize,
    path: &str,
    found: &mut Found,
    name: Given,
    at: Given,
    file: Given,
) -> Option<ShowQuery> {
    let field = |key| member(path, key);
    if name.is_given() == at.is_given() {
        found.item(index, path, "give exactly one of name and at");
    }
    // An at is checked whatever else is wrong, beside the file given for
    // it: one of another type is given too, though it names no path.
    let located = match at {
        Given::Text(at) => {
            let file = match file {
                Given::Absent => None,
                Given::Text(file) => Some(PathBuf::from(file)),
                Given::Invalid => Some(PathBuf::new()),
            };
            match request::locate(at, file) {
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
    };
    match (name, located, file) {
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
    let [name, at, file] = fields(index, path, node, found, ["name", "at", "file"], None)?;
    let (file, selector) = match target(index, path, found, name, at, file)? {
        ShowQuery::Name {
            name,
            file: Some(file),
        } => (file, Selector::Name(name)),
        ShowQuery::Name { file: None, .. } => {
            found.item(index, member(path, "file"), "name needs file");
            return None;
        }
        ShowQuery::At { file, position } => (file, Selector::At(position)),
    };
    if file.as_os_str().is_empty() || file == Path::new("-") {
        found.item(index, path, "give a named source file");
        return None;
    }
    Some((file, selector))
}

fn edit(index: usize, path: &str, node: &Node, found: &mut Found) -> Option<Pending> {
    let issues = found.issues.len();
    let mut operation = None;
    let [name, at, file, fragment, from] = fields(
        index,
        path,
        node,
        found,
        ["name", "at", "file", "fragment", "from"],
        Some(&mut operation),
    )?;
    let target = target(index, path, found, name, at, file);
    if fragment.is_given() == from.is_given() {
        found.item(index, path, "give exactly one of fragment and from");
    }
    if found.issues.len() > issues {
        return None;
    }
    let target = target.expect("an edit with no issue names its target");
    let fragment = match (fragment, from) {
        (Given::Text(fragment), _) => Fragment::Inline(fragment.to_owned()),
        (_, Given::Text(from)) => Fragment::From(PathBuf::from(from)),
        (Given::Absent | Given::Invalid, Given::Absent | Given::Invalid) => {
            unreachable!("an edit with no issue names its fragment")
        }
    };
    Some(Pending {
        operation: operation.expect("an edit with no issue has an operation"),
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
        Node::Null | Node::Scalar | Node::Array(_) | Node::Object(_) => {
            found.item(index, path, "expected a string");
            return None;
        }
    };
    match serde_json::from_value(Value::String(name.clone())) {
        Ok(operation) => Some(operation),
        Err(error) => {
            found.item(index, path, error.to_string());
            None
        }
    }
}

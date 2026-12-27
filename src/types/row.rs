//! The text of a member table's rows: the one place that says what stands in
//! a row after its position, for whoever writes a row and whoever reads one,
//! and in any row before the name of its file (`at_commit`).
//!
//! `KIND [ACCESSIBILITY] [readonly] NAME[?]: TYPE` is the selection or a
//! member with a name, `call TYPE`, `construct TYPE` and `index [readonly]
//! TYPE` are signatures, and `alternative TYPE` stands above the members of
//! one. Where TYPE could not be established, `NOT_ESTABLISHED` and the reason
//! stand for it. No other tool prints these rows; TypeScript prints a type.

use super::TypeAccessibility;
use crate::navigation::Kind;
use serde::{Deserialize, Serialize};
use std::fmt;

/// What a row says is at its position: what stands before the type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TypeRowLabel {
    /// The selection, or a member by its name.
    Named {
        /// The kind that `--outline` gives the declaration, one of `UNLISTED`,
        /// or one of `USES`.
        word: String,
        accessibility: TypeAccessibility,
        readonly: bool,
        /// As TypeScript prints it in a type.
        name: String,
        optional: bool,
    },
    Call,
    Construct,
    Index {
        readonly: bool,
    },
    Alternative,
}

/// The words of declarations for which `--outline` has another or none.
const UNLISTED: [&str; 4] = ["getter", "setter", "parameter", "type_parameter"];

/// The words of rows at whose position nothing is declared.
const USES: [&str; 2] = ["expression", "reference"];

/// What a row says before why the type could not be established.
pub const NOT_ESTABLISHED: &str = "not established: ";

/// What stands for the rest of a type that was cut, and for a whole one.
pub const CUT: char = '…';

/// `COMMIT:FILE`, how a row names a file that is read at a commit: as `git grep`
/// prints one, relative to the working directory too.
pub fn at_commit(commit: &str, file: &str) -> String {
    format!("{commit}:{file}")
}

/// The commit and the file in `name`, if it may be such a name. No name of a
/// branch or a tag has a `:` in it, but that of a file may: only git tells
/// whether the first part is a commit.
pub fn of_commit(name: &str) -> Option<(&str, &str)> {
    name.split_once(':')
        .filter(|(commit, file)| !commit.is_empty() && !file.is_empty())
}

impl TypeRowLabel {
    /// `word NAME`, without a modifier.
    pub(crate) fn named(word: &str, name: String) -> Self {
        Self::Named {
            word: word.to_owned(),
            accessibility: TypeAccessibility::Public,
            readonly: false,
            name,
            optional: false,
        }
    }

    /// What the `words` after the position of a row say is there, or `None`
    /// for the words of no such row.
    pub fn read(words: &str) -> Option<Self> {
        let (word, mut rest) = words.split_once(' ')?;
        let is_type = |rest: &str, first: &[char]| {
            rest.starts_with(first) || rest.starts_with(CUT) || rest.starts_with(NOT_ESTABLISHED)
        };
        match word {
            "call" => return is_type(rest, &['(', '<']).then_some(Self::Call),
            "construct" => return is_type(rest, &['(', '<']).then_some(Self::Construct),
            "index" => {
                let readonly = strip(&mut rest, "readonly ");
                return is_type(rest, &['[']).then_some(Self::Index { readonly });
            }
            "alternative" => return Some(Self::Alternative),
            _ => {}
        }
        let is_kind = UNLISTED.contains(&word)
            || USES.contains(&word)
            || serde_json::from_value::<Kind>(word.into()).is_ok();
        if !is_kind {
            return None;
        }
        // A name that is one of these words stands before `:` or `?`.
        let accessibility = if strip(&mut rest, "protected ") {
            TypeAccessibility::Protected
        } else if strip(&mut rest, "private ") {
            TypeAccessibility::Private
        } else {
            TypeAccessibility::Public
        };
        let readonly = strip(&mut rest, "readonly ");
        // A quoted name may have `: ` in it.
        let end = quoted_end(rest).filter(|&end| {
            let after = &rest[end..];
            after.starts_with(": ") || after.starts_with("?: ")
        });
        let (name, optional) = match end {
            Some(end) => (&rest[..end], rest[end..].starts_with('?')),
            None => {
                let (name, _) = rest.split_once(": ")?;
                let without = name.strip_suffix('?');
                (without.unwrap_or(name), without.is_some())
            }
        };
        Some(Self::Named {
            word: word.to_owned(),
            accessibility,
            readonly,
            name: name.to_owned(),
            optional,
        })
    }

    /// The name of a declaration that is no member of a type, such as a variable
    /// or an import, which the first line of an answer is about, or a row of what
    /// a module exports.
    pub fn other_name(&self) -> Option<&str> {
        let is_member = |word: &str| {
            let members = [Kind::Property, Kind::Method, Kind::EnumMember];
            matches!(word, "getter" | "setter") || members.iter().any(|kind| kind.as_str() == word)
        };
        match self {
            Self::Named { word, name, .. } if !is_member(word) => Some(name),
            _ => None,
        }
    }

    /// Whether the position of a row with this is that of a declaration.
    pub fn is_declared(&self) -> bool {
        match self {
            Self::Named { word, .. } => !USES.contains(&&**word),
            Self::Call | Self::Construct | Self::Index { .. } | Self::Alternative => true,
        }
    }
}

/// Whether `rest` began with `word`, which it no longer does.
fn strip(rest: &mut &str, word: &str) -> bool {
    match rest.strip_prefix(word) {
        Some(after) => {
            *rest = after;
            true
        }
        None => false,
    }
}

/// Where the string literal ends that `text` begins with.
fn quoted_end(text: &str) -> Option<usize> {
    let quote = text.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let mut chars = text.char_indices().skip(1);
    while let Some((at, c)) = chars.next() {
        if c == '\\' {
            chars.next();
        } else if c == quote {
            return Some(at + 1);
        }
    }
    None
}

impl fmt::Display for TypeRowLabel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Call => f.write_str("call"),
            Self::Construct => f.write_str("construct"),
            Self::Index { readonly: false } => f.write_str("index"),
            Self::Index { readonly: true } => f.write_str("index readonly"),
            Self::Alternative => f.write_str("alternative"),
            Self::Named {
                word,
                accessibility,
                readonly,
                name,
                optional,
            } => {
                f.write_str(word)?;
                f.write_str(match accessibility {
                    TypeAccessibility::Public => "",
                    TypeAccessibility::Protected => " protected",
                    TypeAccessibility::Private => " private",
                })?;
                f.write_str(if *readonly { " readonly" } else { "" })?;
                write!(f, " {name}{}:", if *optional { "?" } else { "" })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is written is read back, whatever the name is.
    #[test]
    fn a_label_is_read_as_it_was_written() {
        let mut labels = vec![
            (TypeRowLabel::Call, "(x: a): b"),
            (TypeRowLabel::Call, "<T>(x: T): b"),
            (TypeRowLabel::Construct, "(): b"),
            (TypeRowLabel::Index { readonly: false }, "[x: string]: b"),
            (TypeRowLabel::Index { readonly: true }, "[x: string]: b"),
            (TypeRowLabel::Alternative, "{ a: b; }"),
        ];
        for word in ["property", "getter", "setter", "enum_member", "expression"] {
            for name in [
                "a",
                "readonly",
                "private",
                "protected",
                "#a",
                "1",
                "\"a: b\"",
                "'a?: b'",
                "\"\\\"?: \"",
                "[Symbol.iterator]",
                "a.b",
                "…",
            ] {
                for (accessibility, readonly, optional) in [
                    (TypeAccessibility::Public, false, false),
                    (TypeAccessibility::Public, true, true),
                    (TypeAccessibility::Private, false, true),
                    (TypeAccessibility::Protected, true, false),
                ] {
                    let label = TypeRowLabel::Named {
                        word: word.to_owned(),
                        accessibility,
                        readonly,
                        name: name.to_owned(),
                        optional,
                    };
                    labels.push((label, "{ c: d; }"));
                }
            }
        }
        for (label, spelled) in labels {
            for spelled in [
                spelled,
                "…",
                "not established: cannot find `x: y` (a.ts:1:2)",
            ] {
                let row = format!("{label} {spelled}");
                assert_eq!(TypeRowLabel::read(&row), Some(label.clone()), "{row}");
            }
        }
        for words in [
            "call me",
            "construct x: y",
            "index x: y",
            "call",
            "thing x: y",
            "property x",
        ] {
            assert_eq!(TypeRowLabel::read(words), None, "{words}");
        }
    }
}

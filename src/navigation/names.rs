//! Declared names: the exact optional lookup key and the display label of a
//! name node, and the labels TypeScript gives unnamed sites. Labels are
//! presentation; only `Name::key` is an identity.

use super::signature::Rendered;
use crate::syntax_kind::SyntaxKind;
use crate::{Ast, NodeId, Value};
use crate::{printer::quoted, syntax};

/// A declared name's label and its key, if the name has an exact one.
pub(super) struct Name {
    pub(super) label: String,
    pub(super) key: Option<String>,
}

/// TypeScript's `getTextOfName` (internal/ls/symbols.go) for the label, plus
/// the lookup key: identifiers and private names decode their escapes; a
/// string name is double-quoted and escaped, keyed by its exact value unless
/// that value has an unpaired surrogate; a numeric name is its normalized text.
/// Computed names are keyed by nothing, since the selection language has no
/// syntax for them; they keep TypeScript's label: a literal expression's
/// rendering, or else the source text.
pub(super) fn declared(ast: &Ast<'_>, name: NodeId) -> Name {
    let node = ast.node(name);
    match node.syntax_kind {
        SyntaxKind::Identifier | SyntaxKind::PrivateIdentifier => {
            let text = ast.identifier_name(name).unwrap_or_default().to_owned();
            Name {
                label: text.clone(),
                key: Some(text),
            }
        }
        SyntaxKind::StringLiteral => match node.field("text") {
            Some(Value::Text(text)) => Name {
                label: quoted(&cooked(node), '"'),
                key: Some(text.to_string()),
            },
            Some(Value::Utf16(_)) => Name {
                label: quoted(&cooked(node), '"'),
                key: None,
            },
            _ => source_label(ast, name),
        },
        SyntaxKind::NumericLiteral => match node.field("text") {
            Some(Value::Text(text)) => Name {
                label: text.to_string(),
                key: Some(text.to_string()),
            },
            _ => source_label(ast, name),
        },
        SyntaxKind::ComputedPropertyName => {
            let label = syntax::id(node, "expression")
                .and_then(|expression| literal_label(ast, expression))
                .unwrap_or_else(|| source_text(ast, name).to_owned());
            Name { label, key: None }
        }
        _ => source_label(ast, name),
    }
}

/// `getTextOfName` for a literal inside a computed name: TypeScript's
/// `IsStringOrNumericLiteralLike`.
fn literal_label(ast: &Ast<'_>, literal: NodeId) -> Option<String> {
    let node = ast.node(literal);
    let quote = match node.syntax_kind {
        SyntaxKind::NumericLiteral => {
            return match node.field("text") {
                Some(Value::Text(text)) => Some(text.to_string()),
                _ => None,
            };
        }
        SyntaxKind::StringLiteral => '"',
        SyntaxKind::NoSubstitutionTemplateLiteral => '`',
        _ => return None,
    };
    Some(quoted(&cooked(node), quote))
}

/// A string or template literal's value, keeping unpaired surrogates as
/// `Err(unit)`.
fn cooked(node: &crate::Node<'_>) -> Vec<Result<char, u16>> {
    match node.field("text") {
        Some(Value::Text(text)) => text.chars().map(Ok).collect(),
        Some(Value::Utf16(units)) => char::decode_utf16(units.iter().copied())
            .map(|unit| unit.map_err(|error| error.unpaired_surrogate()))
            .collect(),
        _ => Vec::new(),
    }
}

fn source_label(ast: &Ast<'_>, name: NodeId) -> Name {
    Name {
        label: source_text(ast, name).to_owned(),
        key: None,
    }
}

/// A node's source text without leading trivia (`scanner.GetTextOfNode`).
pub(super) fn source_text<'s>(ast: &Ast<'s>, id: NodeId) -> &'s str {
    let span = ast.token_span(id);
    &ast.source()[span.start..span.end]
}

/// A node's source text as a label writes it: `source_text` with every line
/// break (`lexer::line_break`) removed, as TypeScript's `cleanCallbackText`
/// removes them from a callback's arguments. Nothing else changes, and
/// nothing is truncated, a product rule shared by every label.
pub(crate) fn written(ast: &Ast<'_>, id: NodeId) -> String {
    source_text(ast, id).replace(crate::lexer::line_break, "")
}

/// TypeScript's `getUnnamedNodeLabel` label for an anonymous function: the
/// callee of a call it is passed to, with the call's string and template
/// arguments as written (`written`), as `name(args) callback`. The callee
/// must be a name or property-access chain (`getCallExpressionName`), whose
/// decoded names hold no line break; other callees give `None`.
pub(super) fn callback(ast: &Ast<'_>, call: NodeId) -> Option<Rendered> {
    let node = ast.node(call);
    let name = call_expression_name(ast, syntax::id(node, "expression")?);
    if name.is_empty() {
        return None;
    }
    let mut text = format!("{name}(");
    let mut literals = Vec::new();
    for &argument in syntax::ids(node, "arguments") {
        if matches!(
            ast.node(argument).syntax_kind,
            SyntaxKind::StringLiteral
                | SyntaxKind::NoSubstitutionTemplateLiteral
                | SyntaxKind::TemplateExpression
        ) {
            if !literals.is_empty() {
                text.push_str(", ");
            }
            let start = text.len();
            text.push_str(&written(ast, argument));
            literals.push(start..text.len());
        }
    }
    text.push_str(") callback");
    Some(Rendered {
        text,
        literals,
        name: None,
    })
}

/// TypeScript's `getCallExpressionName`: an identifier or private name, or
/// a property access whose left part has such a name, joined with `.`, and
/// whose name part is one; any other left part, such as `this` or a call,
/// is dropped, leaving the names after it. TypeScript recurses down the
/// left parts and joins at each level; a member chain parses in a loop, so
/// its length is bounded only by the file, and this walks it in a loop and
/// assembles the name once.
fn call_expression_name(ast: &Ast<'_>, callee: NodeId) -> String {
    // The name part of each property access, outermost first.
    let mut parts: Vec<&str> = Vec::new();
    let mut current = callee;
    let innermost = loop {
        let node = ast.node(current);
        if node.syntax_kind != SyntaxKind::PropertyAccessExpression {
            break name_text(ast, current);
        }
        parts.push(syntax::id(node, "name").map_or("", |name| name_text(ast, name)));
        match syntax::id(node, "expression") {
            Some(left) => current = left,
            None => break "",
        }
    };
    let length = innermost.len() + parts.iter().map(|part| part.len() + 1).sum::<usize>();
    let mut name = String::with_capacity(length);
    name.push_str(innermost);
    for part in parts.into_iter().rev() {
        // `left + "." + right`, or `right` alone when `left` is empty.
        if !name.is_empty() {
            name.push('.');
        }
        name.push_str(part);
    }
    name
}

/// The text of an identifier or private name; empty for other syntax.
fn name_text<'a>(ast: &'a Ast<'_>, id: NodeId) -> &'a str {
    match ast.node(id).syntax_kind {
        SyntaxKind::Identifier | SyntaxKind::PrivateIdentifier => {
            ast.identifier_name(id).unwrap_or_default()
        }
        _ => "",
    }
}

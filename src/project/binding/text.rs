//! The binder's exact name text. Binding requires every name it records to
//! be exact; navigation's optional lookup keys have their own owner and
//! never use this conversion.

use crate::ast::NodeText;
use crate::{Ast, Node};

/// The exact name of an identifier or text of a literal (`Node::text`), or
/// empty for a node with neither. A string literal with an unpaired UTF-16
/// surrogate has no exact Rust form, and replacing the surrogate would make
/// distinct names equal, so it is an error holding display text for messages,
/// with each unpaired surrogate written as a `\uXXXX` escape.
pub(super) fn exact_text<'n>(ast: &Ast<'_>, node: &'n Node<'_>) -> Result<&'n str, String> {
    if let Some(bytes) = ast.cooked_literal(node) {
        return std::str::from_utf8(bytes).map_err(|_| crate::printer::quoted_bytes(bytes, '"'));
    }
    match node.text() {
        Some(NodeText::Text(text)) => Ok(text),
        Some(NodeText::Utf16(units)) => Err(char::decode_utf16(units.iter().copied())
            .map(|unit| match unit {
                Ok(c) => c.to_string(),
                Err(error) => format!("\\u{:04X}", error.unpaired_surrogate()),
            })
            .collect()),
        None => Ok(""),
    }
}

/// Whether a node's exact text is `expected`.
pub(super) fn is_text(ast: &Ast<'_>, node: &Node<'_>, expected: &str) -> bool {
    exact_text(ast, node).is_ok_and(|text| text == expected)
}

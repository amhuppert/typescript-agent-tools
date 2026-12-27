//! How a row writes a text that may hold a line break: the one owner of it,
//! for whoever prints a row and for `hit`, which compares a row that comes
//! back with what is in the file. Only this tool's rows are written so; a
//! literal in a type has TypeScript's escapes (`crate::printer`).

use std::fmt::Write as _;

/// Add `text` to the row `line`, with its control characters and line
/// separators, which a literal or a name may hold as they are, written as
/// escapes, so that a row is one line for every reader of lines. A tab stays
/// a tab. Returns whether it holds any.
pub fn push_on_one_line(line: &mut String, text: &str) -> bool {
    let mut escaped = false;
    for c in text.chars() {
        match c {
            '\u{2028}' | '\u{2029}' => escaped = true,
            c if c.is_control() && c != '\t' => escaped = true,
            c => {
                line.push(c);
                continue;
            }
        }
        let _ = write!(line, "\\u{:04X}", c as u32);
    }
    escaped
}

/// `text` as a row writes it, on one line.
pub fn on_one_line(text: &str) -> String {
    let mut line = String::with_capacity(text.len());
    push_on_one_line(&mut line, text);
    line
}

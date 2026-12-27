//! The syntax of one file or of stdin: its AST, or for `--check` one verdict
//! line on stdout, which names the input as its diagnostics do and says whether
//! JSX was parsed; it says what was checked, syntax, and never implies type
//! checking (design, step 5, "Clean verdicts"). Neither has a document, so
//! their failures are stderr's. A check writes no AST, so `--output` and
//! `--pretty` change nothing then.

use super::Failure;
use super::delivery::{self, Delivered, Route, write_output};
use super::failure::Code;
use super::request::Parse;
use std::fs;
use std::io::{self, Read};
use typescript_parser::{Diagnostic, ParseOptions, parse_with_options, source_errors};

pub(crate) fn run(request: &Parse) -> Result<(), Delivered> {
    let name = request.file.as_deref().unwrap_or("-");
    let (source, options) = match read(name) {
        Ok(read) => read,
        Err(failure) => return Err(delivery::fail(Route::TEXT, failure)),
    };
    let jsx = request.jsx || options.jsx;
    let options = ParseOptions { jsx, ..options };
    if request.check {
        if let Some(problem) = problem_in(name, &source, options) {
            return Err(delivery::diagnostic(delivery::SYNTAX_ERROR, &problem));
        }
        let jsx = if jsx { "on" } else { "off" };
        return write_output(None, |writer| {
            write!(writer, "ok: {name} parses as TypeScript 7 (jsx: {jsx})")
        });
    }
    let ast = parse_with_options(&source, options).map_err(|error| {
        delivery::diagnostic(delivery::SYNTAX_ERROR, &placed(name, &source, &error))
    })?;
    write_output(request.output.as_deref(), |writer| {
        ast.write_json(writer, request.pretty)
    })
}

/// What a check of the file `name` alone says is wrong with it.
pub(super) fn problem(name: &str) -> Result<Option<String>, Failure> {
    let (source, options) = read(name)?;
    Ok(problem_in(name, &source, options))
}

/// The first error of `source`: also of those that TypeScript 7's checker
/// reports from syntax alone (`source_errors`), which leave the AST whole.
fn problem_in(name: &str, source: &str, options: ParseOptions) -> Option<String> {
    let error = match parse_with_options(source, options) {
        Ok(ast) => source_errors(&ast).into_iter().next()?,
        Err(error) => error,
    };
    Some(placed(name, source, &error))
}

fn placed(name: &str, source: &str, error: &Diagnostic) -> String {
    let (line, column) = error.line_column(source);
    format!("{name}:{line}:{column}: {}", error.message)
}

/// The text of the file `name`, or of stdin for `-`, and how its name says that
/// it is parsed.
fn read(name: &str) -> Result<(String, ParseOptions), Failure> {
    let unread = |message: String| Failure::new(Code::Read, message);
    if name == "-" {
        let mut source = String::new();
        io::stdin()
            .read_to_string(&mut source)
            .map_err(|error| unread(error.to_string()))?;
        return Ok((source, ParseOptions::for_file("source.ts")));
    }
    let source = fs::read_to_string(name).map_err(|error| unread(format!("{name}: {error}")))?;
    Ok((source, ParseOptions::for_file(name)))
}

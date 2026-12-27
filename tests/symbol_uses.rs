//! Each kind of declaration, with its uses, asked about in every way that
//! names it (`fixtures/symbol-uses.json`). In the texts of the table a `^`
//! stands before each name that the pinned 7.0.2 language server finds from
//! the positions `at` (`tools/symbol-uses-oracle.test.mjs` checks that), so
//! what is a use is TypeScript's answer and not this tool's.
//!
//! For each row:
//! - `--summary` counts what `--references` lists, group by group;
//! - every marked name is among it, unless the answer is partial;
//! - the position of each use leads to the same rows and the same answer as
//!   the name, alone and in a list, whichever comes first. One use may name a
//!   type and a value, which are two rows, and one of two is enough for it. A
//!   property that an object literal declares is a symbol of its own there,
//!   and is left out. So are the `shorthands` of a row, `{ x }` in an
//!   assignment pattern, whose position selects the variable that is written;
//! - each printed row and its `selector` give the same row again, and
//!   `--show -` reads the declaration of either row. One whose every name is
//!   also another symbol's has `-` for its place, and no selector;
//! - a complete `no uses` survives a deletion. `«…»` stands around what that
//!   removes, and the same oracle checks that the pinned compiler then has an
//!   error in the files that `breaks` lists. Where there is one, `unseen` is
//!   the documented reason why the uses are not found. What a package declares
//!   is not the project's to delete.
#![cfg(unix)]
mod support;

use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Write as _;
use std::process::Stdio;
use support::Fixture;
use support::service::Service;

const TABLE: &str = include_str!("../fixtures/symbol-uses.json");

/// Every field of a row of `--jsonl` that counts something.
const COUNTS: [&str; 8] = [
    "own",
    "production",
    "tests",
    "stories",
    "scripts",
    "imports",
    "reExports",
    "literals",
];

struct Case {
    service: Service,
    select: String,
    /// `FILE:LINE:COLUMN` of each marked name.
    marked: BTreeSet<String>,
    /// The files, without the marks.
    texts: BTreeMap<String, String>,
}

impl Case {
    fn of(config: &Value, row: &Value) -> Self {
        let mut config = config.clone();
        for (option, value) in row["options"].as_object().into_iter().flatten() {
            config["compilerOptions"][option] = value.clone();
        }
        let mut texts = BTreeMap::from([("tsconfig.json".to_owned(), config.to_string())]);
        let mut marked = BTreeSet::new();
        for (file, text) in row["files"].as_object().unwrap() {
            let mut plain = String::new();
            let text = text.as_str().unwrap().replace(['«', '»'], "");
            for (at, line) in text.split('\n').enumerate() {
                let parts: Vec<&str> = line.split('^').collect();
                let mut column = 1;
                for part in &parts[..parts.len() - 1] {
                    column += part.encode_utf16().count();
                    marked.insert(format!("{file}:{}:{column}", at + 1));
                }
                plain.push_str(&parts.concat());
                plain.push('\n');
            }
            texts.insert(file.clone(), plain);
        }
        let files: Vec<(&str, &str)> = texts
            .iter()
            .map(|(file, text)| (&**file, &**text))
            .collect();
        Self {
            service: Service::of(Fixture::new(&files)),
            select: row["select"].as_str().unwrap().to_owned(),
            marked,
            texts,
        }
    }

    /// Where an occurrence of the declaration at `place` is: inside the quotes
    /// and the brackets that the declaration begins with.
    fn name_of(&self, place: String) -> String {
        let mut parts = place.rsplitn(3, ':');
        let mut number = || parts.next().unwrap().parse::<usize>().unwrap();
        let (column, line) = (number(), number());
        let file = parts.next().unwrap();
        let text = self.texts.get(file).map_or("", |text| text);
        let at = text.lines().nth(line - 1).unwrap_or_default().chars();
        let before = at.skip(column - 1).take_while(|at| "[\"'`".contains(*at));
        format!("{file}:{line}:{}", column + before.count())
    }

    /// What is wrong with a complete `no uses`, whose symbol is needed.
    fn not_deletable(&self, row: &Value) -> Option<String> {
        let documents = self.ask(&["--summary", "--jsonl", &self.select], "");
        let is_unused = documents.lines().any(|line| {
            let row: Value = serde_json::from_str(line).unwrap_or_default();
            let elsewhere = row["reExportOf"].as_str().or(row["declaredAt"].as_str());
            let is_ours = elsewhere.is_none_or(|place| !place.starts_with("node_modules/"));
            row["outcome"] == "no_uses" && row["coverage"] == "complete" && is_ours
        });
        let breaks = row["breaks"].as_array();
        let is_needed = breaks.is_some_and(|breaks| !breaks.is_empty());
        let reason = row["unseen"].as_str();
        match (is_unused, breaks, reason) {
            (true, None, _) => Some("no uses, and the table deletes nothing".to_owned()),
            (true, Some(breaks), None) if is_needed => {
                Some(format!("no uses, and a deletion breaks {breaks:?}"))
            }
            (false, _, Some(reason)) => Some(format!("it has uses or a gap despite {reason}")),
            _ => None,
        }
    }

    /// What `--references ARGS` prints with `input`, on stderr if it fails.
    fn ask(&self, args: &[&str], input: &str) -> String {
        let references = ["--references", "--project", "tsconfig.json"];
        self.run(&[&references, args].concat(), input)
    }

    /// What the command prints with `input`, on stderr if that is all.
    fn run(&self, args: &[&str], input: &str) -> String {
        let mut child = self
            .service
            .command()
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
        let output = child.wait_with_output().unwrap();
        let printed = match output.stdout.is_empty() {
            true => output.stderr,
            false => output.stdout,
        };
        String::from_utf8(printed).unwrap()
    }

    /// The rows of `--summary` for the lines of `input`: each symbol by its
    /// declaration, and its counts.
    fn rows(&self, input: &str) -> Vec<(String, Value)> {
        let printed = self.ask(&["--summary", "--jsonl", "-"], input);
        let rows = printed.lines().map(|line| {
            let Ok(row) = serde_json::from_str::<Value>(line) else {
                return (line.to_owned(), Value::Null);
            };
            let counts: Vec<&Value> = COUNTS.iter().map(|field| &row[field]).collect();
            let elsewhere = row["reExportOf"].as_str().or(row["declaredAt"].as_str());
            let declared = match elsewhere {
                Some(declared) => declared.to_owned(),
                None => place(&row["file"], &row),
            };
            (declared, json!([row["coverage"], counts]))
        });
        rows.collect()
    }

    /// The lines of `--summary ARGS` that are rows.
    fn printed(&self, args: &[&str], input: &str) -> Vec<String> {
        let printed = self.ask(&[&["--summary"], args].concat(), input);
        let rows = printed.lines().filter(|line| line.contains("  "));
        rows.map(str::to_owned).collect()
    }

    /// What is wrong with reading back the rows of `select`.
    fn not_read_back(&self) -> String {
        let mut wrong = String::new();
        let rows = self.printed(&[&self.select], "");
        let documents = self.ask(&["--summary", "--jsonl", &self.select], "");
        let documents: Vec<Value> = documents
            .lines()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect();
        if rows.is_empty() || rows.len() != documents.len() {
            return format!("  {rows:?} beside {documents:?}\n");
        }
        for (row, document) in rows.iter().zip(&documents) {
            let again = self.printed(&["-"], &format!("{row}\n"));
            // One that no position tells from another has none, and says so.
            if document["selector"].is_null() && document["line"].is_null() {
                let is_told = row.starts_with("- ")
                    && row.contains("; no position selects it alone; declared at ")
                    && again.is_empty();
                if !is_told {
                    writeln!(wrong, "  {row}\n    has no place, and gives {again:?}").unwrap();
                }
                continue;
            }
            if again != [row.clone()] {
                writeln!(wrong, "  {row}\n    is read as {again:?}").unwrap();
            }
            let Some(selector) = document["selector"].as_str() else {
                writeln!(wrong, "  {row}\n    has no selector").unwrap();
                continue;
            };
            let again = self.ask(&["--summary", "--jsonl", "-"], &format!("{selector}\n"));
            let again: Vec<Value> = again
                .lines()
                .filter_map(|line| serde_json::from_str(line).ok())
                .collect();
            if again != [document.clone()] {
                writeln!(wrong, "  {document}\n    is read as {again:?}").unwrap();
            }
            // The declaration, wherever that is, or why the project has none.
            let elsewhere = document["reExportOf"].as_str();
            let declared = match elsewhere.or(document["declaredAt"].as_str()) {
                Some(declared) => declared.to_owned(),
                None => place(&document["file"], document),
            };
            let mut parts = declared.rsplitn(3, ':');
            let number: usize = parts.nth(1).unwrap().parse().unwrap();
            let file = parts.next().unwrap();
            let source = std::fs::read_to_string(self.service.fixture.root.join(file)).unwrap();
            let line = source.lines().nth(number - 1).unwrap();
            let is_shown = |shown: &str| {
                let text = format!("{number} | ");
                let mut lines = shown.lines().filter_map(|shown| shown.strip_prefix(&text));
                shown.contains(&format!("{file}:")) && lines.any(|text| line.contains(text.trim()))
            };
            let input = format!("{row}\n");
            let shown = self.run(&["--show", "-"], &input);
            if !is_shown(&shown) || !shown.starts_with("1 of 1 selections found") {
                writeln!(wrong, "  {row}\n    shows {shown}").unwrap();
            }
            let shown = self.run(&["--show", "--project", "tsconfig.json", "-"], &input);
            let is_told = file.starts_with("node_modules/")
                && shown.contains(file)
                && shown.contains("not one of the project's searched files");
            if !is_shown(&shown) && !is_told {
                writeln!(wrong, "  {row}\n    shows of the project {shown}").unwrap();
            }
        }
        wrong
    }

    /// The groups of each answer of the list `input`.
    fn answers(&self, input: &str) -> Vec<Vec<Value>> {
        let printed = self.ask(&["--json", "-"], input);
        let printed: Value = serde_json::from_str(&printed).unwrap();
        let results = printed["results"].as_array().unwrap().iter();
        results
            .map(|result| result["groups"].as_array().cloned().unwrap_or_default())
            .collect()
    }
}

fn place(file: &Value, position: &Value) -> String {
    format!(
        "{}:{}:{}",
        file.as_str().unwrap(),
        position["line"],
        position["column"]
    )
}

fn at(named: &Value) -> String {
    place(&named["location"]["file"], &named["location"]["start"])
}

fn array<'a>(value: &'a Value, field: &str) -> &'a Vec<Value> {
    value[field].as_array().unwrap()
}

/// What is wrong with one row of the table, a line each.
fn wrong(config: &Value, row: &Value) -> String {
    let case = Case::of(config, row);
    let mut wrong = String::new();
    let printed = case.ask(&["--json", &case.select], "");
    let answer: Value = serde_json::from_str(&printed).unwrap();
    let is_partial = answer["coverage"]["status"] == "partial";
    let groups = array(&answer, "groups");
    let list = |field: &str| -> BTreeSet<String> {
        let of = |group: &Value| array(group, field).iter().map(at).collect::<Vec<_>>();
        groups.iter().flat_map(of).collect()
    };
    let declared: BTreeSet<String> = list("declarations")
        .into_iter()
        .map(|place| case.name_of(place))
        .collect();
    let found = list("occurrences");
    let missed: Vec<&String> = case
        .marked
        .iter()
        .filter(|place| !found.contains(*place) && !declared.contains(*place))
        .collect();
    if !missed.is_empty() && !is_partial {
        writeln!(wrong, "  complete without {missed:?}").unwrap();
    }
    let mut uses: BTreeSet<String> = BTreeSet::new();
    let mut listed = 0;
    for group in groups {
        let declared = array(group, "declarations").iter();
        let declared: Vec<String> = declared.map(|of| case.name_of(at(of))).collect();
        for occurrence in array(group, "occurrences") {
            let place = at(occurrence);
            if declared.contains(&place) {
                continue;
            }
            listed += 1;
            let is_shorthand = row["shorthands"].as_array().is_some_and(|of| {
                let mut of = of.iter();
                of.any(|shorthand| *shorthand == json!(place))
            });
            if !array(occurrence, "roles").contains(&json!("declaration")) && !is_shorthand {
                uses.insert(place);
            }
        }
    }
    let rows = case.rows(&format!("{}\n", case.select));
    let counted: u64 = rows
        .iter()
        .flat_map(|(_, row)| row[1].as_array().unwrap())
        .filter_map(Value::as_u64)
        .sum();
    if counted != listed || rows.len() != groups.len() {
        writeln!(wrong, "  {counted} counted of {listed}: {rows:?}").unwrap();
    }
    // Alone.
    for place in &uses {
        let alone = case.rows(&format!("{place}\n"));
        if alone.is_empty() || !alone.iter().all(|row| rows.contains(row)) {
            writeln!(wrong, "  {place} alone: {alone:?}, not {rows:?}").unwrap();
        }
        let answers = case.answers(&format!("{place}\n"));
        if answers.len() != 1 || !answers[0].iter().all(|group| groups.contains(group)) {
            writeln!(wrong, "  {place} alone has another answer").unwrap();
        }
    }
    // In a list with the name, which comes first or last.
    let places: String = uses.iter().map(|place| format!("{place}\n")).collect();
    let sorted = |mut rows: Vec<(String, Value)>| {
        rows.sort_by_key(|(declared, _)| declared.clone());
        rows
    };
    for input in [
        format!("{}\n{places}", case.select),
        format!("{places}{}\n", case.select),
    ] {
        let listed = case.rows(&input);
        if sorted(listed.clone()) != sorted(rows.clone()) {
            writeln!(wrong, "  a list has {listed:?}, not {rows:?}").unwrap();
        }
        let answers = case.answers(&input);
        let answered: Vec<&Value> = answers.iter().flatten().collect();
        if answered.len() != groups.len() || !groups.iter().all(|group| answered.contains(&group)) {
            writeln!(wrong, "  a list has {} answers", answers.len()).unwrap();
        }
    }
    wrong.push_str(&case.not_read_back());
    if let Some(unsound) = case.not_deletable(row) {
        writeln!(wrong, "  {unsound}").unwrap();
    }
    if wrong.is_empty() {
        return wrong;
    }
    format!("{} ({})\n{wrong}", row["kind"], case.select)
}

#[test]
fn every_kind_of_declaration_has_one_row_with_all_of_its_uses() {
    let table: Value = serde_json::from_str(TABLE).unwrap();
    let rows = table["rows"].as_array().unwrap();
    let config = &table["config"];
    let wrong: Vec<String> = std::thread::scope(|scope| {
        let parts: Vec<_> = rows
            .chunks(rows.len().div_ceil(8))
            .map(|part| {
                scope.spawn(move || {
                    let of_part = part.iter().map(|row| wrong(config, row));
                    of_part.collect::<Vec<String>>()
                })
            })
            .collect();
        let of_part = parts.into_iter().map(|part| part.join().unwrap());
        of_part
            .flatten()
            .filter(|wrong| !wrong.is_empty())
            .collect()
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

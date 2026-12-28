//! The CLI registry as the binary publishes it in `tsparse --help --json`:
//! the generated reference `docs/cli-reference.md` and its drift check, the
//! registry's contract, and help resolution. The parser-side assertions
//! (every registered spelling is accepted and only those are, every
//! dispatched operation has an entry, and every message names registered
//! flags) are unit tests in `src/cli/request.rs` and `src/cli/registry.rs`.
//!
//! The display-cap table of `COMMANDS.md` is generated from the same
//! document, between its markers, and checked the same way; the rest of
//! that file is written by hand and states no cap default.
//!
//! Regenerate both with
//! `cargo test --test cli_registry -- --ignored write_reference`.
mod support;

use serde_json::Value;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use support::Fixture;
use support::service::Service;

const REFERENCE: &str = "docs/cli-reference.md";
const COMMANDS: &str = "COMMANDS.md";
const CAPS_BEGIN: &str = "<!-- BEGIN generated display caps: cargo test --test cli_registry -- --ignored write_reference -->\n";
const CAPS_END: &str = "<!-- END generated display caps -->\n";

/// Run the binary in `fixture` with a runtime directory inside it that
/// nothing creates unless a service is started or contacted.
fn tsparse(fixture: &Fixture, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_tsparse"))
        .args(args)
        .current_dir(&fixture.root)
        .env("TSPARSE_SERVICE_DIR", fixture.path("services"))
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// The help `output` printed: exit 0 and nothing on stderr.
fn printed(output: &Output, args: &[&str]) -> String {
    assert_eq!(output.status.code(), Some(0), "{args:?}: {output:?}");
    assert!(output.stderr.is_empty(), "{args:?}: {output:?}");
    text(&output.stdout)
}

fn help(fixture: &Fixture, args: &[&str]) -> String {
    printed(&tsparse(fixture, args), args)
}

/// The complete registry document.
fn registry() -> Value {
    let fixture = Fixture::new(&[]);
    serde_json::from_str(&help(&fixture, &["--help", "--json"])).unwrap()
}

fn operations(registry: &Value) -> &Vec<Value> {
    registry["operations"].as_array().unwrap()
}

fn strings(value: &Value) -> Vec<&str> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item.as_str().unwrap())
        .collect()
}

/// Every operation advertises the same operand-free help form.
fn help_args(operation: &Value) -> Vec<&str> {
    operation["flag"]
        .as_str()
        .into_iter()
        .chain(["--help"])
        .collect()
}

/// The entry of `name` among `operation`'s flags.
fn flag_entry<'a>(operation: &'a Value, name: &str) -> &'a Value {
    operation["flags"]
        .as_array()
        .unwrap()
        .iter()
        .find(|flag| flag["name"] == name)
        .unwrap_or_else(|| panic!("{} lists no {name}", operation["name"]))
}

/// A flag as help lists it: its aliases and name, then its value.
fn label(flag: &Value) -> String {
    let mut spellings = strings(&flag["aliases"]);
    spellings.push(flag["name"].as_str().unwrap());
    let mut label = spellings.join(", ");
    if let Some(value) = flag["value"].as_str() {
        label.push(' ');
        label.push_str(value);
    }
    label
}

/// `text` as Markdown prose: `<` escaped, so `/// <reference>` is not
/// read as a tag.
fn prose(text: &str) -> String {
    text.replace('<', "&lt;")
}

/// `text` as a Markdown table cell: prose with `|` escaped.
fn cell(text: &str) -> String {
    prose(text).replace('|', "\\|")
}

/// `path`, relative to the repository, as a link from `docs/`.
fn link(path: &str) -> String {
    match path.strip_prefix("docs/") {
        Some(inside) => inside.to_string(),
        None => format!("../{path}"),
    }
}

fn example_line(example: &Value) -> String {
    match example["command"].as_str() {
        Some(command) => command.to_owned(),
        None => strings(&example["argv"]).join(" "),
    }
}

/// `docs/cli-reference.md`, rendered from the registry document.
fn reference(registry: &Value) -> String {
    let mut out = String::new();
    let operations = operations(registry);
    out.push_str(
        "# tsparse command-line reference\n\n\
         Generated from `tsparse --help --json` by\n\
         `cargo test --test cli_registry -- --ignored write_reference`; change the\n\
         registry in `src/cli/registry.rs`, not this file. `tsparse --help` prints\n\
         the index of these operations and `tsparse --OP --help` one operation's\n\
         section.\n\n## Exit codes\n\n| Code | Meaning |\n| --- | --- |\n",
    );
    for exit in registry["exit_codes"].as_array().unwrap() {
        writeln!(
            out,
            "| {} | {} |",
            exit["code"],
            cell(exit["meaning"].as_str().unwrap())
        )
        .unwrap();
    }
    out.push_str(
        "\nEach operation's section says what its codes report.\n\n## Failure codes\n\n\
         A failure that leaves no result begins its stderr diagnostic with its code,\n\
         `CODE: message`, followed by `  path: message` for each issue, `  why: …`,\n\
         and `  next: …`, a command to run or a remedy to apply. With `--json` it is\n\
         one document,\n\
         `{\"outcome\": \"error\", \"error\": {\"category\", \"code\", \"message\", …}}`, whose\n\
         `error` has the same parts: `issues`, each `{\"path\", \"message\"}` with a JSON\n\
         path whose indexes are zero-based (`edits[1].extra`), `why`, and either\n\
         `next`, a command as `{\"argv\": […]}`, or `remedy`, a sentence. It has\n\
         `operation` when the request names one and `effect` for editing: a usage\n\
         failure's on stdout, never `-o`, and any other's where the result would go.\n\
         Three are always text: a result that cannot be written (`write.output`),\n\
         which is one diagnostic and never a second document; a usage failure about\n\
         `--json` itself, given to an operation that does not take it; and an\n\
         argument that is not Unicode. Every failure exits 2. Analysis\n\
         failures, ambiguous selections, and rejected edits are results with their\n\
         own documents, described in each operation's document.\n\n\
         | Code | Category | Meaning |\n| --- | --- | --- |\n",
    );
    for code in registry["failure_codes"].as_array().unwrap() {
        writeln!(
            out,
            "| `{}` | {} | {} |",
            code["code"].as_str().unwrap(),
            code["category"].as_str().unwrap(),
            cell(code["meaning"].as_str().unwrap())
        )
        .unwrap();
    }
    out.push_str("\n## Operations\n\n");
    out.push_str("| Operation | Flag | Summary |\n| --- | --- | --- |\n");
    for operation in operations {
        let name = operation["name"].as_str().unwrap();
        let flag = match operation["flag"].as_str() {
            Some(flag) => format!("`{flag}`"),
            None => "none".into(),
        };
        writeln!(
            out,
            "| [{name}](#{name}) | {flag} | {} |",
            cell(operation["summary"].as_str().unwrap())
        )
        .unwrap();
    }
    let output = registry["output_flags"]
        .as_array()
        .unwrap()
        .iter()
        .map(|name| format!("`{}`", name.as_str().unwrap()))
        .collect::<Vec<_>>()
        .join(", ");
    let global = strings(&registry["global_flags"])
        .iter()
        .map(|name| format!("`{name}`"))
        .collect::<Vec<_>>()
        .join(" and ");
    writeln!(
        out,
        "\nThe output flags {output} apply where an operation lists them; {global} apply to every operation."
    )
    .unwrap();
    for operation in operations {
        let name = operation["name"].as_str().unwrap();
        writeln!(
            out,
            "\n## {name}\n\n{}\n",
            prose(operation["summary"].as_str().unwrap())
        )
        .unwrap();
        out.push_str("```text\n");
        for usage in strings(&operation["usage"]) {
            writeln!(out, "{usage}").unwrap();
        }
        out.push_str("```\n\n");
        writeln!(out, "{}\n", prose(operation["details"].as_str().unwrap())).unwrap();
        out.push_str("| Flag | Summary |\n| --- | --- |\n");
        for flag in operation["flags"].as_array().unwrap() {
            writeln!(
                out,
                "| `{}` | {} |",
                label(flag),
                cell(flag["summary"].as_str().unwrap())
            )
            .unwrap();
        }
        writeln!(
            out,
            "\n{}\n\nExamples:\n",
            prose(operation["rules"].as_str().unwrap())
        )
        .unwrap();
        for example in operation["examples"].as_array().unwrap() {
            writeln!(
                out,
                "- `{}`: {}",
                example_line(example),
                prose(example["summary"].as_str().unwrap())
            )
            .unwrap();
        }
        out.push_str("\n| Exit | Reports |\n| --- | --- |\n");
        for exit in operation["exits"].as_array().unwrap() {
            writeln!(
                out,
                "| {} | {} |",
                exit["code"],
                cell(exit["meaning"].as_str().unwrap())
            )
            .unwrap();
        }
        let related = strings(&operation["related"])
            .iter()
            .map(|related| format!("[{related}](#{related})"))
            .collect::<Vec<_>>()
            .join(", ");
        let doc = operation["doc"].as_str().unwrap();
        writeln!(
            out,
            "\nRelated: {related}. Document: [{doc}]({}).",
            link(doc)
        )
        .unwrap();
    }
    out.push_str("\n## Flags\n\n| Flag | Repeated | Summary |\n| --- | --- | --- |\n");
    for flag in registry["flags"].as_array().unwrap() {
        writeln!(
            out,
            "| `{}` | {} | {} |",
            label(flag),
            flag["repeat_rule"].as_str().unwrap(),
            cell(flag["summary"].as_str().unwrap())
        )
        .unwrap();
    }
    out
}

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The display-cap table of `COMMANDS.md`: each list an operation bounds,
/// with its default, in registry order.
fn display_caps(registry: &Value) -> String {
    let mut out = String::from(
        "| Operation | List | Default | What it bounds |\n| --- | --- | --- | --- |\n",
    );
    for operation in operations(registry) {
        let name = operation["flag"]
            .as_str()
            .unwrap_or_else(|| operation["name"].as_str().unwrap());
        for limit in operation["limits"].as_array().unwrap() {
            writeln!(
                out,
                "| `{name}` | `{}` | `{}` | {} |",
                limit["list"].as_str().unwrap(),
                limit["default"],
                cell(limit["summary"].as_str().unwrap())
            )
            .unwrap();
        }
    }
    out
}

/// `commands`, the text of `COMMANDS.md`, with its generated block
/// rendered from `registry`.
fn commands(commands: &str, registry: &Value) -> String {
    let (before, rest) = commands
        .split_once(CAPS_BEGIN)
        .unwrap_or_else(|| panic!("{COMMANDS} has no line {CAPS_BEGIN:?}"));
    let (_, after) = rest
        .split_once(CAPS_END)
        .unwrap_or_else(|| panic!("{COMMANDS} has no line {CAPS_END:?}"));
    format!(
        "{before}{CAPS_BEGIN}{}{CAPS_END}{after}",
        display_caps(registry)
    )
}

#[test]
#[ignore = "writes docs/cli-reference.md and the generated block of COMMANDS.md"]
fn write_reference() {
    let registry = registry();
    std::fs::write(root().join(REFERENCE), reference(&registry)).unwrap();
    let path = root().join(COMMANDS);
    let checked_in = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, commands(&checked_in, &registry)).unwrap();
}

/// An operation that bounds lists never calls its caps deferred or absent
/// in its own help, which prints them beside its `Display limits` rule.
#[test]
fn an_operation_with_display_caps_does_not_deny_them() {
    for operation in operations(&registry()) {
        if operation["limits"].as_array().unwrap().is_empty() {
            continue;
        }
        let folded = operation["details"].as_str().unwrap().to_lowercase();
        for denial in [
            "display caps remain deferred",
            "has no `--limit`",
            "has no --limit",
        ] {
            assert!(!folded.contains(denial), "{}: {denial}", operation["name"]);
        }
    }
}

/// Help says where the command of a cut is: on stderr for the two operations
/// that print rows, and at the end of the text for the others.
#[test]
fn help_says_where_a_cut_is_announced() {
    let fixture = Fixture::new(&[]);
    for operation in operations(&registry()) {
        if operation["limits"].as_array().unwrap().is_empty() {
            continue;
        }
        let name = operation["name"].as_str().unwrap();
        let help = help(&fixture, &help_args(operation));
        let help = help.split_whitespace().collect::<Vec<_>>().join(" ");
        let on_stderr = help.contains("a cut is announced on stderr, before the rows, with the");
        let at_the_end = help.contains("a cut's last line names the command");
        let rows = matches!(
            name,
            "outline" | "references" | "type" | "check" | "apply-patch"
        );
        assert_eq!((on_stderr, at_the_end), (rows, !rows), "{name}: {help}");
    }
}

/// `COMMANDS.md`'s cap table is the registry's, and no hand-written line
/// outside it states a cap default that could drift from the registry.
#[test]
fn the_commands_caps_are_generated_from_the_registry() {
    let checked_in = std::fs::read_to_string(root().join(COMMANDS)).unwrap();
    assert!(
        checked_in == commands(&checked_in, &registry()),
        "{COMMANDS}'s display caps differ from the registry; regenerate them with \
         `cargo test --test cli_registry -- --ignored write_reference`"
    );
    let (before, rest) = checked_in.split_once(CAPS_BEGIN).unwrap();
    let (_, after) = rest.split_once(CAPS_END).unwrap();
    for line in before.lines().chain(after.lines()) {
        let mentions_caps = line.contains("--limit") || line.contains("display cap");
        let states_a_number = line
            .split('`')
            .skip(1)
            .step_by(2)
            .any(|code| !code.is_empty() && code.bytes().all(|b| b.is_ascii_digit()));
        assert!(
            !(mentions_caps && states_a_number),
            "{COMMANDS} states a cap default outside its generated table: {line}"
        );
    }
}

#[test]
fn the_reference_is_generated_from_the_registry() {
    let checked_in = match std::fs::read_to_string(root().join(REFERENCE)) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => panic!("{REFERENCE}: {error}"),
    };
    assert!(
        checked_in == reference(&registry()),
        "{REFERENCE} differs from the registry; regenerate it with \
         `cargo test --test cli_registry -- --ignored write_reference`"
    );
}

/// Assertions 3, 4, and 7: every operation has a summary, usage, an
/// example, and a document that exists; every related edge names an
/// operation; and every entry of one flag agrees with the flag's own but
/// for its summary, so no flag is a switch in one entry and takes a value in
/// another.
#[test]
fn every_entry_is_complete_and_names_registered_operations_and_flags() {
    let registry = registry();
    let operations = operations(&registry);
    let names: Vec<&str> = operations
        .iter()
        .map(|operation| operation["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names.iter().collect::<BTreeSet<_>>().len(),
        names.len(),
        "{names:?}"
    );
    let flags = registry["flags"].as_array().unwrap();
    let flag = |name: &str| {
        flags
            .iter()
            .find(|flag| flag["name"] == name)
            .unwrap_or_else(|| panic!("no flag {name}"))
    };
    let global = strings(&registry["global_flags"]);
    for name in global.iter().chain(&strings(&registry["output_flags"])) {
        flag(name);
    }
    for operation in operations {
        let name = operation["name"].as_str().unwrap();
        for field in ["summary", "details", "rules", "doc"] {
            assert!(
                !operation[field].as_str().unwrap().is_empty(),
                "{name}: {field}"
            );
        }
        assert!(!strings(&operation["usage"]).is_empty(), "{name}");
        let examples = operation["examples"].as_array().unwrap();
        assert!(!examples.is_empty(), "{name}");
        for example in examples {
            assert_eq!(strings(&example["argv"])[0], "tsparse", "{name}");
            assert!(!example["summary"].as_str().unwrap().is_empty(), "{name}");
        }
        let doc = operation["doc"].as_str().unwrap();
        assert!(root().join(doc).is_file(), "{name}: {doc}");
        for related in strings(&operation["related"]) {
            assert!(
                names.contains(&related) && related != name,
                "{name}: {related}"
            );
        }
        let codes: Vec<u64> = operation["exits"]
            .as_array()
            .unwrap()
            .iter()
            .map(|exit| exit["code"].as_u64().unwrap())
            .collect();
        assert!(
            codes.contains(&0) && codes.contains(&2),
            "{name}: {codes:?}"
        );
        for listed in operation["flags"].as_array().unwrap() {
            let mut own = flag(listed["name"].as_str().unwrap()).clone();
            assert!(!listed["summary"].as_str().unwrap().is_empty(), "{name}");
            own["summary"] = listed["summary"].clone();
            assert_eq!(*listed, own, "{name}");
        }
        for global in &global {
            flag_entry(operation, global);
        }
        if let Some(own) = operation["flag"].as_str() {
            assert_eq!(flag_entry(operation, own)["selects"], name);
        }
    }
    for listed in flags {
        if let Some(selects) = listed["selects"].as_str() {
            assert!(names.contains(&selects), "{listed}");
        }
    }
    let codes: Vec<u64> = registry["exit_codes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|exit| exit["code"].as_u64().unwrap())
        .collect();
    assert_eq!(codes, [0, 1, 2]);
    // Every failure code is `category.snake_case`, named once, in a
    // category delivery knows.
    let mut failure_codes = BTreeSet::new();
    for entry in registry["failure_codes"].as_array().unwrap() {
        let code = entry["code"].as_str().unwrap();
        let category = entry["category"].as_str().unwrap();
        assert!(
            ["usage", "input", "transport", "write", "internal"].contains(&category),
            "{entry}"
        );
        assert_eq!(
            code.split_once('.').map(|(prefix, _)| prefix),
            Some(category)
        );
        assert!(!entry["meaning"].as_str().unwrap().is_empty(), "{entry}");
        assert!(failure_codes.insert(code), "{code}");
    }
}

/// A flag that does something else in each operation says in each one's help
/// what it does there; any other has the one summary everywhere.
#[test]
fn a_flag_with_a_meaning_of_its_own_in_an_operation_states_it_there() {
    let registry = registry();
    let general = |name: &str| {
        let flags = registry["flags"].as_array().unwrap();
        let flag = flags.iter().find(|flag| flag["name"] == name).unwrap();
        flag["summary"].as_str().unwrap()
    };
    let varying = ["--match", "--limit", "--all", "--depth", "--jsonl"];
    for operation in operations(&registry) {
        let name = operation["name"].as_str().unwrap();
        for flag in operation["flags"].as_array().unwrap() {
            let own = flag["name"].as_str().unwrap();
            assert_eq!(
                flag["summary"] != general(own),
                varying.contains(&own),
                "{name} {own}: {}",
                flag["summary"]
            );
        }
    }
    // What the flags count or keep where agents use them most.
    let all = operations(&registry);
    for (operation, flag, stated) in [
        ("outline", "--match", "every level unless --depth"),
        ("outline", "--limit", "N rows of each FILE"),
        (
            "outline",
            "--all",
            "--depth all --limit all --literal-limit all",
        ),
        ("show", "--match", "lines of the declaration"),
        ("show", "--limit", "N lines of each declaration"),
        ("show", "--all", "every line"),
        ("references", "--limit", "occurrences"),
    ] {
        let operation = all.iter().find(|entry| entry["name"] == operation);
        let entry = flag_entry(operation.unwrap(), flag);
        let summary = entry["summary"].as_str().unwrap();
        assert!(summary.contains(stated), "{flag}: {summary}");
    }
}

/// Assertion 6: the index lists every operation, and each operation's help
/// is its registry entry, listing exactly the flags the entry does.
#[test]
fn the_index_lists_every_operation_and_each_leaf_exactly_its_flags() {
    let fixture = Fixture::new(&[]);
    let registry = registry();
    let index = help(&fixture, &["--help"]);
    for operation in operations(&registry) {
        let summary = operation["summary"].as_str().unwrap();
        let lines: Vec<&str> = index
            .lines()
            .filter(|line| line.ends_with(summary))
            .collect();
        assert_eq!(lines.len(), 1, "{summary}:\n{index}");
        if let Some(flag) = operation["flag"].as_str() {
            assert!(
                lines[0].trim_start().starts_with(&format!("{flag} ")),
                "{index}"
            );
        }
    }
    for exit in registry["exit_codes"].as_array().unwrap() {
        let line = format!("  {}  {}", exit["code"], exit["meaning"].as_str().unwrap());
        assert!(index.lines().any(|l| l == line), "{line}:\n{index}");
    }
    assert!(index.contains("tsparse --OP --help"), "{index}");
    for operation in operations(&registry) {
        let Some(flag) = operation["flag"].as_str() else {
            continue;
        };
        let args = help_args(operation);
        let leaf = help(&fixture, &args);
        assert!(
            leaf.starts_with(&format!(
                "tsparse {flag}: {}\n",
                operation["summary"].as_str().unwrap()
            )),
            "{leaf}"
        );
        for usage in strings(&operation["usage"]) {
            assert!(
                leaf.lines().any(|line| line == format!("  {usage}")),
                "{leaf}"
            );
        }
        let listed: Vec<(String, String)> = leaf
            .lines()
            .skip_while(|line| *line != "Flags:")
            .skip(1)
            .take_while(|line| line.starts_with("  "))
            .map(|line| {
                let (label, summary) = line.trim().split_once("  ").unwrap();
                (label.to_string(), summary.trim().to_string())
            })
            .collect();
        let expected: Vec<(String, String)> = operation["flags"]
            .as_array()
            .unwrap()
            .iter()
            .map(|flag| (label(flag), flag["summary"].as_str().unwrap().to_string()))
            .collect();
        assert_eq!(listed, expected, "{flag}");
        let rules = operation["rules"].as_str().unwrap();
        assert!(leaf.lines().any(|line| line == rules), "{rules}:\n{leaf}");
        for example in operation["examples"].as_array().unwrap() {
            let line = format!("  {}", example_line(example));
            assert!(leaf.lines().any(|l| l == line), "{line}:\n{leaf}");
        }
        for exit in operation["exits"].as_array().unwrap() {
            let line = format!("  {}  {}", exit["code"], exit["meaning"].as_str().unwrap());
            assert!(leaf.lines().any(|l| l == line), "{line}:\n{leaf}");
        }
        assert!(
            leaf.ends_with(&format!(
                "Document: {}\n",
                operation["doc"].as_str().unwrap()
            )),
            "{leaf}"
        );
        // Each related operation's pointer, followed as printed, prints
        // that operation's help.
        let related = leaf
            .lines()
            .find_map(|line| line.strip_prefix("Related: "))
            .unwrap_or_else(|| panic!("{leaf}"));
        let pointers: Vec<&str> = related.split(", ").collect();
        let names = strings(&operation["related"]);
        assert_eq!(pointers.len(), names.len(), "{related}");
        for (pointer, name) in pointers.iter().zip(names) {
            let target = operations(&registry)
                .iter()
                .find(|operation| operation["name"] == name)
                .unwrap();
            let words: Vec<&str> = pointer.split(' ').collect();
            assert_eq!(words[0], "tsparse", "{pointer}");
            assert_eq!(words[1..], help_args(target)[..], "{pointer}");
            let followed = help(&fixture, &words[1..]);
            assert_eq!(followed, help(&fixture, &help_args(target)), "{pointer}");
        }
        // The structured form is the registry's entry.
        let document: Value =
            serde_json::from_str(&help(&fixture, &[&args[..], &["--json"]].concat())).unwrap();
        assert_eq!(&document, operation, "{flag}");
    }
}

/// Agents read far more than they do anything else, and take what a list shows
/// first. So the index, and the reference that follows the same order, begin
/// with the reads: a declaration, a file, a test file. Questions about a project,
/// edits, parsing, and the service follow.
#[test]
fn the_index_lists_the_reads_first() {
    let fixture = Fixture::new(&[]);
    let registry = registry();
    let names: Vec<&str> = operations(&registry)
        .iter()
        .map(|operation| operation["name"].as_str().unwrap())
        .collect();
    let groups: [&[&str]; 5] = [
        &["show", "outline", "test-outline", "show-batch"],
        &[
            "references",
            "definition",
            "type",
            "constructs",
            "call-paths",
            "value-flow",
            "check",
        ],
        &[
            "replace-body",
            "insert-after",
            "edit-batch",
            "apply-patch",
            "apply",
        ],
        &["parse"],
        &[
            "references-status",
            "references-stop",
            "references-serve",
            "doctor",
        ],
    ];
    assert_eq!(names[..3], groups[0][..3]);
    let mut rest = names.as_slice();
    for group in groups {
        let (listed, after) = rest.split_at(group.len());
        assert_eq!(
            listed.iter().collect::<BTreeSet<_>>(),
            group.iter().collect::<BTreeSet<_>>()
        );
        rest = after;
    }
    assert!(rest.is_empty(), "{rest:?}");
    let index = help(&fixture, &["--help"]);
    let mut last = 0;
    for operation in operations(&registry) {
        let summary = operation["summary"].as_str().unwrap();
        let at = index.find(summary).unwrap();
        assert!(at > last, "{summary}:\n{index}");
        last = at;
    }
}

/// Help is the same text however it is asked for and whatever else the
/// request names: it reads no file, no environment variable, and no
/// service, and writes nothing but stdout.
#[cfg(unix)]
#[test]
fn help_reads_nothing_and_starts_nothing() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::new(&[]);
    let registry = registry();
    let service = Service::new(&[("app.ts", "export function run() {}\nrun();\n")]);
    support::service::json(service.run(&["--references", "--name", "run", "--json"]));
    let generation = service.generation();
    assert!(generation > 0);
    // A project with no service, whose private runtime directory, short
    // enough for a socket, stays empty.
    let idle = Service::new(&[("app.ts", "export function run() {}\n")]);
    std::fs::create_dir(&idle.runtime).unwrap();
    std::fs::set_permissions(&idle.runtime, std::fs::Permissions::from_mode(0o700)).unwrap();
    let empty = || std::fs::read_dir(&idle.runtime).unwrap().count() == 0;
    let mut requests: Vec<Vec<&str>> = vec![vec!["--help"], vec!["--help", "--json"]];
    for operation in operations(&registry) {
        if operation["flag"].is_string() {
            requests.push(help_args(operation));
            requests.push([&help_args(operation)[..], &["--json"]].concat());
        }
    }
    for request in &requests {
        let expected = tsparse(&fixture, request);
        let expected = printed(&expected, request);
        let short: Vec<&str> = request
            .iter()
            .map(|&arg| if arg == "--help" { "-h" } else { arg })
            .collect();
        assert_eq!(help(&fixture, &short), expected, "{short:?}");
        // Inputs that do not exist, the project with no service, and an
        // output path.
        for named in [
            &["--project", "missing.json", "missing.ts", "-o", "out.txt"][..],
            &["--project", "tsconfig.json", "app.ts", "-o", "out.txt"],
        ] {
            let args = [&request[..], named].concat();
            let output = idle.command().args(&args).output().unwrap();
            assert_eq!(printed(&output, &args), expected, "{args:?}");
            assert!(!idle.fixture.path("out.txt").exists(), "{args:?}");
            assert!(empty(), "{args:?}");
            // An environment every query refuses.
            let output = idle
                .command()
                .args(&args)
                .env("TSPARSE_SERVICE_IDLE_SECS", "0")
                .env("TSPARSE_QUERY_TIMEOUT_MS", "x")
                .output()
                .unwrap();
            assert_eq!(printed(&output, &args), expected, "{args:?}");
        }
        // A running service for the project the request names.
        let output = service
            .command()
            .args(request)
            .args(["--project", "tsconfig.json"])
            .output()
            .unwrap();
        assert_eq!(printed(&output, request), expected, "{request:?}");
    }
    assert_eq!(service.generation(), generation);
    // The runtime directory shows a query that does start a service.
    support::service::json(idle.run(&["--references", "--name", "run", "--json"]));
    assert!(!empty());
}

#[test]
fn operation_help_needs_no_plan_or_batch_and_never_executes_one() {
    let fixture = Fixture::new(&[("--help", "invalid"), ("-h", "invalid")]);
    for flag in ["--apply", "--apply-patch", "--edit-batch", "--show-batch"] {
        for alias in ["--help", "-h"] {
            for format in [
                &[][..],
                &["--json"],
                &["--json", "--pretty"],
                &["--pretty", "--json"],
            ] {
                let request = |args: &[&str]| help(&fixture, &[args, format].concat());
                let expected = request(&[flag, "input.json", "--help"]);
                assert_eq!(request(&[flag, alias]), expected);
                assert_eq!(request(&[alias, flag]), expected);
                assert_eq!(
                    help(&fixture, &[&[flag][..], format, &[alias]].concat()),
                    expected
                );
                assert_eq!(help(&fixture, &[format, &[flag, alias]].concat()), expected);
            }
            for other in ["--show", "--apply", "--edit-batch"] {
                if other != flag {
                    assert_eq!(
                        help(&fixture, &[flag, other, alias]),
                        help(&fixture, &["--help"])
                    );
                }
            }
            let path = format!("./{alias}");
            let explicit = tsparse(&fixture, &[flag, &path, "--json"]);
            assert_eq!(explicit.status.code(), Some(2), "{explicit:?}");
            assert!(explicit.stderr.is_empty());
            let error: Value = serde_json::from_slice(&explicit.stdout).unwrap();
            assert_eq!(
                error["error"]["next"]["argv"],
                serde_json::json!(["tsparse", flag, "--help"])
            );
        }
    }
    assert!(!fixture.path("services").exists());
}

/// Help in a flag position wins over every usage error.
#[test]
fn help_wins_over_every_usage_error() {
    let fixture = Fixture::new(&[]);
    let index = help(&fixture, &["--help"]);
    let leaf = |args: &[&str]| help(&fixture, args);
    let show = leaf(&["--show", "--help"]);
    let outline = leaf(&["--outline", "--help"]);
    let apply = leaf(&["--apply", "PLAN", "--help"]);
    let batch = leaf(&["--edit-batch", "EDITS", "--help"]);
    let references = leaf(&["--references", "--help"]);
    for (args, expected) in [
        // Unknown options, before and after.
        (&["--ouput", "--help"][..], &index),
        (&["--help", "--frobnicate"], &index),
        (&["--frobnicate", "--show", "-h", "--ouput"], &show),
        // Missing values: the flag is last, and its operation is chosen.
        (&["--help", "--outline", "--depth"], &outline),
        (&["--help", "--apply"], &apply),
        (&["-h", "--edit-batch"], &batch),
        // Several operations; and flags that name one, however repeated.
        (&["--type", "--references", "--help"], &index),
        (&["--outline", "--show", "--help", "app.ts"], &index),
        (&["--references", "--direct", "--help"], &references),
        (&["--references", "--references", "-h"], &references),
        (
            &["--apply", "a.json", "--apply", "b.json", "--help"],
            &apply,
        ),
        // Combination, scope, and repeat errors, and two input files.
        (
            &["--apply", "plan.json", "--project", "x", "--help"],
            &apply,
        ),
        (&["--show", "--depth", "2", "--help"], &show),
        (&["--show", "--name", "a", "--name", "b", "--help"], &show),
        (&["--outline", "a.ts", "b.ts", "--help"], &outline),
        (&["--pretty", "--outline", "--help"], &outline),
        // The version.
        (&["--version", "--help"], &index),
        (&["-h", "-V"], &index),
    ] {
        assert_eq!(&leaf(args), expected, "{args:?}");
    }
    assert!(index != show && show != outline && apply != batch);
    // `--json` and `--pretty` select the document and its indentation.
    let document = leaf(&["--help", "--json"]);
    let pretty = leaf(&["--pretty", "--json", "--frobnicate", "-h"]);
    assert!(!document.contains('\n') || document.trim_end().lines().count() == 1);
    assert!(pretty.lines().count() > 1, "{pretty}");
    assert_eq!(
        serde_json::from_str::<Value>(&pretty).unwrap(),
        serde_json::from_str::<Value>(&document).unwrap()
    );
    assert_eq!(
        leaf(&["--json", "--type", "--references", "--help"]),
        document
    );
    assert_eq!(leaf(&["--help", "--pretty"]), index);
    // A service action and `--references` name two operations, so help is
    // the index.
    for action in [
        "--references-status",
        "--references-stop",
        "--references-serve",
    ] {
        for pair in [["--references", action], [action, "--references"]] {
            assert_eq!(leaf(&[&pair[..], &["--help"]].concat()), index, "{pair:?}");
            assert_eq!(
                leaf(&[&pair[..], &["--help", "--json"]].concat()),
                document,
                "{pair:?}"
            );
        }
    }
    // An argument consumed as a value is not a flag position.
    let output = tsparse(&fixture, &["--outline", "app.ts", "--depth", "--help"]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(output.stdout.is_empty());
    assert_eq!(
        text(&output.stderr),
        "usage.invalid_value: --depth expects a number of levels or all, got --help\n"
    );
    let output = tsparse(&fixture, &["--outline", "app.ts", "-o", "--json", "-h"]);
    assert_eq!(text(&output.stdout), outline);
    assert!(!fixture.path("--json").exists());
}

/// An argument that is not Unicode is a usage error help alone wins over:
/// it refuses every other request, `--version` and an unknown option
/// included, wherever it stands.
#[cfg(unix)]
#[test]
fn help_alone_wins_over_an_argument_that_is_not_unicode() {
    use std::os::unix::ffi::OsStrExt;
    let fixture = Fixture::new(&[]);
    let show = help(&fixture, &["--show", "--help"]);
    let invalid = std::ffi::OsStr::from_bytes(b"\xff.ts");
    let run = |before: &[&str], after: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_tsparse"))
            .args(before)
            .arg(invalid)
            .args(after)
            .current_dir(&fixture.root)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    };
    for (before, after) in [
        (&["--show", "--help"][..], &[][..]),
        (&["--show"], &["--help"]),
        (&["--show", "--name"], &["-h"]),
    ] {
        assert_eq!(
            printed(&run(before, after), before),
            show,
            "{before:?} {after:?}"
        );
    }
    let mut refused: Vec<(Vec<&str>, Vec<&str>)> = vec![
        (vec!["--show", "--name", "run"], vec![]),
        (vec!["--ouput"], vec![]),
        (vec![], vec!["--frobnicate"]),
    ];
    for version in ["--version", "-V"] {
        // An operand, then a value, before and after the version.
        refused.extend([
            (vec![version], vec![]),
            (vec![], vec![version]),
            (vec![version, "--show", "--name"], vec![]),
            (vec!["--show", "--name"], vec![version]),
        ]);
    }
    for (before, after) in refused {
        let output = run(&before, &after);
        assert_eq!(output.status.code(), Some(2), "{before:?} {after:?}");
        assert!(output.stdout.is_empty(), "{before:?} {after:?}");
        assert_eq!(
            text(&output.stderr),
            "usage.not_unicode: Arguments must be Unicode: \u{FFFD}.ts\n",
            "{before:?} {after:?}"
        );
    }
}

#[test]
fn value_flow_help_supports_object_super_without_obsolete_deferrals() {
    let fixture = Fixture::new(&[]);
    let published = help(&fixture, &["--value-flow", "--help"]);
    assert!(published.contains("Object-literal methods and accessors support super properties"));
    let folded = published.to_lowercase();
    assert!(folded.contains("returns to the call it entered by"));
    assert!(folded.contains("dispatch through a parameter or field can combine callers"));
    assert!(folded.contains("witnesses show possible flows and do not prove execution"));
    for sentence in folded.split('.') {
        assert!(
            !(sentence.contains("object-literal super") && sentence.contains("remain deferred")),
            "obsolete object-super deferral in published help: {sentence}"
        );
    }
    // V4b-2 (rows 3 and 16): async functions and generators are modeled.
    assert!(!folded.contains("async/generators remain deferred"));
    assert!(folded.contains("async functions and generators are modeled functions"));
    assert!(folded.contains("thrown values reach catch bindings across calls and through await"));
    assert!(folded.contains("a catch binding always includes an external_code unknown"));
    // V4c (rows 2 and 3): `await` and async calls are no longer deferred
    // forms; an async call's value is its `async_result`, `await` is
    // PromiseResolve and an async return thenable resolution.
    assert!(!folded.contains("await, async calls"));
    assert!(!folded.contains("an async call's value is one deferral"));
    assert!(folded.contains("an async call's value is the function's async_result"));
    assert!(folded.contains("await is promiseresolve"));
    assert!(folded.contains("an async return is thenable resolution"));
    // V4b-4 (row 17): a decorated class is modeled with its body, and its
    // decorators are one located deferral; non-well-known symbol keys stay
    // deferred.
    assert!(folded.contains("non-well-known symbol keys remain deferred"));
    assert!(!folded.contains("decorators and non-well-known symbol keys remain deferred"));
    assert!(folded.contains("a decorated class is modeled with its body"));
    // V4b-5: the effect envelope is deleted, and runtime syntax without a
    // row fails the request (owner ruling 4); no generic deferral exists.
    assert!(!folded.contains("effect envelope"));
    assert!(!folded.contains("is a deferral at its own node"));
    assert!(folded.contains("syntax without one fails the request as internal"));
    // V4e-2 (rows 4, 6 and 8): array patterns, array-literal spreads and
    // for…of iterate arrays; other operands keep the iteration's deferral.
    assert!(!folded.contains("array patterns, array spreads, for…of"));
    assert!(!folded.contains("array-literal spreads, other iteration and array destructuring"));
    assert!(
        folded.contains(
            "an array pattern, an array-literal spread and a for…of iterate their operand"
        )
    );
    assert!(folded.contains("iterating an unmodeled iterable is the located deferral"));
    // V4h-1: the summarized array methods on project arrays carry values;
    // every other built-in call stays external.
    assert!(!folded.contains("calling arr.push or arr.map is an external call"));
    assert!(folded.contains(
        "called on an array the project created (an array literal, a rest array, an entry_pair, or an array one of these returns) carry values as their ecma-262 definitions do"
    ));
    // V4h-3: the remaining corpus methods and Array.from of a project
    // iterable.
    for term in [
        "sort, reverse, at, shift, pop, findlast, findindex, findlastindex, unshift, splice, reduce and entries",
        "sort and reverse the array",
        "entries an array_iterator of entry_pair index-element pairs",
        "removal is not modeled",
        "array.from of a project array, map, set or iterator returns a new array_method_result",
    ] {
        assert!(folded.contains(term), "missing V4h-3 guidance: {term}");
    }
    for term in [
        "map_keys",
        "map_values",
        "set_elements",
        "map_iterator",
        "entry_pair",
        "other built-in calls keep their external boundary",
    ] {
        assert!(folded.contains(term), "missing collection guidance: {term}");
    }
}

#[test]
fn show_teaches_the_exact_test_selector_as_a_shell_command() {
    let fixture = Fixture::new(&[]);
    let leaf = help(&fixture, &["--show", "--help"]);
    let published: Value =
        serde_json::from_str(&help(&fixture, &["--show", "--help", "--json"])).unwrap();
    let sample = published["examples"]
        .as_array()
        .unwrap()
        .iter()
        .find(|example| strings(&example["argv"]).contains(&"--test-path"))
        .unwrap();
    let command = sample["command"]
        .as_str()
        .expect("JSON array argument needs shell quoting");
    assert!(leaf.contains(command));
    assert!(leaf.contains("kind, anchor and range"));
    let parsed = Command::new("sh")
        .args(["-c", &format!("printf '%s\\0' {command}")])
        .output()
        .unwrap();
    assert!(parsed.status.success());
    assert_eq!(
        text(&parsed.stdout)
            .split_terminator('\0')
            .collect::<Vec<_>>(),
        strings(&sample["argv"])
    );
}

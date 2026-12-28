//! The pages that an agent in another repository loads: the skill's page, its
//! references, and the block for that repository's `AGENTS.md`. Nothing else
//! notices when one is too long to read, links to nothing, names a flag that is
//! gone, or shows a command that fails, so these tests do.
//!
//! A command in a `sh` block runs as written in a small project that has the
//! files the pages name ([`FILES`]). It exits 0 and prints its answer on stdout,
//! or exits 1 where its own comment says `exit 1`.
mod support;

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use support::Fixture;
use support::service::Service;

const SKILL: &str = "plugins/tsparse/skills/tsparse";
const PACKAGE: &str = "plugins/codex/tsparse";
const BLOCK: &str = "SHARED_AGENTS_BLOCK.md";

/// What one tool result holds whole in the harnesses that agents run in, with
/// room for the line numbers and the headings that they add.
const REFERENCE_CHARS: usize = 30_000;
const PAGE_BYTES: usize = 8_192;
const BLOCK_BYTES: usize = 3_072;
/// The longest description that a harness lists.
const DESCRIPTION_CHARS: usize = 1_024;

/// Programs that a command may pipe to or from, and that a machine may lack.
const OPTIONAL_PROGRAMS: [&str; 2] = ["rg", "jq"];
/// Those that every machine has.
const COMMON_PROGRAMS: [&str; 6] = ["cat", "cut", "diff", "set", "sort", "tee"];
/// Others whose flags the text may show, which are not `tsparse`'s.
const OTHER_PROGRAMS: [&str; 5] = ["cctl", "git", "grep", "knip", "tsc"];

/// Whether `program` has flags of its own.
fn is_other(program: &str) -> bool {
    [&OPTIONAL_PROGRAMS[..], &COMMON_PROGRAMS, &OTHER_PROGRAMS]
        .concat()
        .contains(&program)
}

/// The files that the commands of the pages name.
const FILES: &[(&str, &str)] = &[
    (
        "change.patch",
        r#"*** Begin Patch
*** Update File: src/host.ts
@@ RunHost.launch
-    return job;
+    return { ...job, state: "done" };
*** End Patch
"#,
    ),
    (
        "knip.json",
        r#"{ "issues": [{ "file": "src/store.ts", "exports": [{ "name": "Cache", "line": 18, "col": 14 }], "types": [] }] }"#,
    ),
    (
        "tsconfig.json",
        r#"{ "compilerOptions": { "strict": true, "lib": ["es2022"], "types": [] }, "include": ["src"] }"#,
    ),
    (
        "src/store.ts",
        r#"import type { Job, StoreOptions } from "./types";

export const DEFAULTS: StoreOptions = { limit: 10 };

export function createStore(options: StoreOptions) {
  const jobs: Job[] = [];
  function claim(id: string): Job {
    const job: Job = { id, state: "claimed" };
    jobs.push(job);
    return job;
  }
  function read(id: string): Job {
    return jobs[options.limit] ?? claim(id);
  }
  return { claim, read };
}

export class Cache {
  constructor(private readonly size: number) {}

  read(id: string): string {
    return id + this.size;
  }
}
"#,
    ),
    (
        "src/types.ts",
        r#"export interface StoreOptions {
  limit: number;
  lane?: string;
}

export interface Job {
  id: string;
  state: "claimed" | "done";
}
"#,
    ),
    (
        "src/host.ts",
        r#"import { createStore, DEFAULTS } from "./store";
import type { Job } from "./types";

export class RunHost {
  private readonly store = createStore(DEFAULTS);

  start(id: string): Job {
    const job = this.store.claim(id);
    return this.launch(job);
  }

  launch(job: Job): Job {
    return job;
  }
}

export function checkRun(id: string): Job {
  return new RunHost().start(id);
}

export function launchRun(id: string): Job {
  const host = new RunHost();
  return host.launch(host.start(id));
}
"#,
    ),
    (
        "src/index.ts",
        "export { checkRun, launchRun } from \"./host\";\nexport { createStore } from \"./store\";\n",
    ),
    (
        "src/app.ts",
        r#"import { checkRun, createStore } from "./index";

export const store = createStore({ limit: 5 });

export function main(id: string) {
  const job = checkRun(id);
  store.claim(job.id);
  return job;
}

main("first");
"#,
    ),
    (
        "src/store.test.ts",
        r#"import { createStore } from "./store";
declare function describe(name: string, body: () => void): void;
declare function it(name: string, body: () => void): void;
declare function beforeEach(body: () => void): void;

describe("createStore", () => {
  beforeEach(() => {});
  it("claims a job", () => {
    const store = createStore({ limit: 1 });
    store.claim("a");
  });
});
"#,
    ),
];

/// What `src/store.ts` of `FILES` has in place of one line in the commit before.
const EDITED: (&str, &str) = (
    "    return jobs[options.limit] ?? claim(id);\n",
    "    return claim(id);\n",
);

/// Make `directory` the repository of a project that somebody is changing: its
/// `main` has an older `src/store.ts` than the disk.
fn commit_before_the_edit(directory: &Path) {
    let git = |args: &[&str]| {
        let output = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@localhost"])
            .args(args)
            .current_dir(directory)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .output()
            .unwrap();
        assert!(output.status.success(), "git {args:?}: {output:?}");
    };
    let store = directory.join("src/store.ts");
    let now = std::fs::read_to_string(&store).unwrap();
    let before = now.replace(EDITED.0, EDITED.1);
    assert_ne!(before, now);
    std::fs::write(&store, before).unwrap();
    git(&["init", "-q", "-b", "main"]);
    git(&["add", "."]);
    git(&["commit", "-qm", "before"]);
    std::fs::write(&store, now).unwrap();
}

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

struct Page {
    /// Its path in the repository.
    path: String,
    text: String,
}

impl Page {
    fn read(path: String) -> Self {
        let text = std::fs::read_to_string(root().join(&path))
            .unwrap_or_else(|error| panic!("{path}: {error}"));
        Self { path, text }
    }
}

fn skill_page() -> Page {
    Page::read(format!("{SKILL}/SKILL.md"))
}

fn block() -> Page {
    Page::read(BLOCK.into())
}

/// The names of the files in `directory`, a path in the repository, or none
/// where there is no such directory.
fn names_in(directory: &str) -> BTreeSet<String> {
    match std::fs::read_dir(root().join(directory)) {
        Ok(entries) => entries
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => BTreeSet::new(),
        Err(error) => panic!("{directory}: {error}"),
    }
}

fn references() -> Vec<Page> {
    names_in(&format!("{SKILL}/references"))
        .into_iter()
        .map(|name| Page::read(format!("{SKILL}/references/{name}")))
        .collect()
}

fn every_page() -> Vec<Page> {
    [skill_page(), block()]
        .into_iter()
        .chain(references())
        .collect()
}

/// The frontmatter of a skill's page and the text after it.
fn frontmatter(page: &str) -> (&str, &str) {
    page.strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
        .expect("the page begins with frontmatter")
}

/// The value of `key`, whose lines are joined with a space, without its quotes.
fn field(frontmatter: &str, key: &str) -> String {
    let mut lines = frontmatter
        .lines()
        .skip_while(|line| !line.starts_with(&format!("{key}:")));
    let first = lines
        .next()
        .unwrap_or_else(|| panic!("the frontmatter has no {key}"));
    let start = first.split_once(':').unwrap().1.trim();
    let folded = lines.take_while(|line| line.starts_with(' '));
    let value = std::iter::once(start)
        .filter(|start| !start.starts_with('>'))
        .chain(folded.map(str::trim))
        .collect::<Vec<_>>()
        .join(" ");
    value.trim_matches('"').to_owned()
}

#[test]
fn every_page_fits_the_tool_result_that_carries_it() {
    let page = skill_page();
    let block = block();
    let references = references();
    let mut over = Vec::new();
    let mut check = |what: &str, size: usize, limit: usize, unit: &str| {
        if size > limit {
            over.push(format!("{what} has {size} {unit}, over its {limit}"));
        }
    };
    check(&page.path, page.text.len(), PAGE_BYTES, "bytes");
    check(&block.path, block.text.len(), BLOCK_BYTES, "bytes");
    let description = field(frontmatter(&page.text).0, "description");
    check(
        "the description",
        description.chars().count(),
        DESCRIPTION_CHARS,
        "characters",
    );
    for reference in &references {
        let size = reference.text.chars().count();
        check(&reference.path, size, REFERENCE_CHARS, "characters");
    }
    assert!(over.is_empty(), "{}", over.join("\n"));
    assert!(!description.is_empty());
}

/// The targets of `text`'s Markdown links, which stand outside its code.
fn links(text: &str) -> Vec<String> {
    let prose = pieces(text).step_by(2).collect::<Vec<_>>().join("`");
    prose
        .split("](")
        .skip(1)
        .map(|rest| rest.split_once(')').expect("a link ends").0.to_owned())
        .collect()
}

/// The page links every reference and nothing that is not there, by the plain
/// path that `cctl skill read --resource` takes. A reference leads nowhere
/// else, since it is read alone, and no page sends its reader to a file of this
/// repository, which the reader does not have.
#[test]
fn every_link_opens_a_file_of_the_skill_and_every_reference_is_linked() {
    let page = skill_page();
    let linked: BTreeSet<String> = links(&page.text).into_iter().collect();
    let present: BTreeSet<String> = names_in(&format!("{SKILL}/references"))
        .into_iter()
        .map(|name| format!("references/{name}"))
        .collect();
    assert_eq!(linked, present, "links of the page, and references");
    assert!(!present.is_empty(), "the skill has no references");
    for page in references().iter().chain([&block()]) {
        assert!(links(&page.text).is_empty(), "{} links", page.path);
    }
    for page in every_page() {
        for absent in ["docs/", "COMMANDS.md", "src/cli"] {
            assert!(
                !page.text.contains(absent),
                "{} names {absent}, which its reader does not have",
                page.path
            );
        }
    }
}

/// The fenced blocks of `text` as their language and their lines, without the
/// indentation of the fence.
fn fences(text: &str) -> Vec<(&str, Vec<&str>)> {
    let mut found = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let Some(language) = line.trim_start().strip_prefix("```") else {
            continue;
        };
        let indent = line.len() - line.trim_start().len();
        let body = lines
            .by_ref()
            .take_while(|line| line.trim_start() != "```")
            .map(|line| line.get(indent..).unwrap_or(""))
            .collect();
        found.push((language.trim(), body));
    }
    found
}

/// `text` outside its fenced blocks, cut at each backtick: prose, inline code,
/// prose, and so on.
fn pieces(text: &str) -> std::vec::IntoIter<String> {
    let mut fenced = false;
    let open: Vec<&str> = text
        .lines()
        .filter(|line| {
            let fence = line.trim_start().starts_with("```");
            fenced ^= fence;
            !fence && !fenced
        })
        .collect();
    let pieces: Vec<String> = open.join("\n").split('`').map(String::from).collect();
    pieces.into_iter()
}

/// The inline code of `text`, outside its fenced blocks.
fn spans(text: &str) -> Vec<String> {
    pieces(text)
        .skip(1)
        .step_by(2)
        .map(|span| span.replace('\n', " "))
        .collect()
}

/// What a shell reads in a command of a page, as far as the pages use one.
#[derive(Default)]
struct Shell {
    /// The words of each program that the line runs, without their quotes.
    programs: Vec<Vec<String>>,
    /// Whether the command goes on in the next line.
    open: bool,
    /// Whether it joins programs so that the exit code of one is lost.
    chained: bool,
    /// What its comments say.
    comments: String,
    /// The line that ends the text which follows as stdin.
    here: Option<String>,
}

fn shell(text: &str) -> Shell {
    let mut read = Shell::default();
    let mut words: Vec<String> = Vec::new();
    let mut word: Option<String> = None;
    let mut quote = None;
    let mut last = ' ';
    let mut characters = text.chars().peekable();
    while let Some(character) = characters.next() {
        match (quote, character) {
            (Some(open), _) if open == character => quote = None,
            (Some(_), _) => word.get_or_insert_default().push(character),
            (None, '\'' | '"') => {
                quote = Some(character);
                word.get_or_insert_default();
            }
            (None, '#') if word.is_none() => {
                for said in characters.by_ref() {
                    read.comments.push(said);
                    if said == '\n' {
                        break;
                    }
                }
            }
            (None, '|' | ';' | '&') => {
                read.chained |= character != '|' || characters.peek() == Some(&'|');
                words.extend(word.take());
                if !words.is_empty() {
                    read.programs.push(std::mem::take(&mut words));
                }
            }
            (None, '\\') => {
                if let Some(escaped) = characters.next().filter(|next| *next != '\n') {
                    word.get_or_insert_default().push(escaped);
                }
            }
            (None, _) if character.is_whitespace() => {
                words.extend(word.take());
                let here = words.iter().find_map(|word| word.strip_prefix("<<"));
                if character == '\n' && here.is_some() {
                    break;
                }
            }
            (None, _) => word.get_or_insert_default().push(character),
        }
        if quote.is_some() || !character.is_whitespace() {
            last = character;
        }
    }
    words.extend(word);
    read.here = words
        .iter()
        .find_map(|word| word.strip_prefix("<<"))
        .map(String::from);
    if !words.is_empty() {
        read.programs.push(words);
    }
    read.open = quote.is_some() || matches!(last, '|' | '&' | '\\');
    read
}

/// The commands of a `sh` block, each with its comment, its continued lines and
/// the text that it reads from stdin.
fn commands(lines: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    let mut lines = lines.iter();
    while let Some(first) = lines.next() {
        let mut command = (*first).to_owned();
        while shell(&command).open {
            command.push('\n');
            command.push_str(lines.next().expect("a command ends in its block"));
        }
        let read = shell(&command);
        if let Some(end) = read.here {
            for line in lines.by_ref() {
                command.push('\n');
                command.push_str(line);
                if *line == end {
                    break;
                }
            }
        }
        if !read.programs.is_empty() {
            found.push(command);
        }
    }
    found
}

fn sh_blocks(page: &Page) -> Vec<Vec<String>> {
    fences(&page.text)
        .into_iter()
        .filter(|(language, _)| *language == "sh")
        .map(|(_, lines)| commands(&lines))
        .collect()
}

/// The registry's vocabulary: the flags that each operation takes, by the
/// spelling that selects the operation, and every flag.
struct Vocabulary {
    operations: BTreeMap<String, BTreeSet<String>>,
    /// The flags of parsing, which no flag selects.
    parsing: BTreeSet<String>,
    flags: BTreeSet<String>,
    codes: BTreeSet<String>,
    /// All of help, which names every variable that is read.
    text: String,
}

impl Vocabulary {
    fn read() -> Self {
        let fixture = Fixture::new(&[]);
        let output = Command::new(env!("CARGO_BIN_EXE_tsparse"))
            .args(["--help", "--json"])
            .current_dir(&fixture.root)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let text = String::from_utf8(output.stdout).unwrap();
        let registry: Value = serde_json::from_str(&text).unwrap();
        let spellings = |flags: &Value| -> BTreeSet<String> {
            let flags = flags.as_array().unwrap().iter();
            flags
                .flat_map(|flag| {
                    let aliases = flag["aliases"].as_array().unwrap().iter();
                    aliases.chain([&flag["name"]]).cloned().collect::<Vec<_>>()
                })
                .map(|spelling| spelling.as_str().unwrap().to_owned())
                .collect()
        };
        let mut operations = BTreeMap::new();
        let mut parsing = BTreeSet::new();
        for operation in registry["operations"].as_array().unwrap() {
            let flags = spellings(&operation["flags"]);
            match operation["flag"].as_str() {
                Some(own) => {
                    operations.insert(own.to_owned(), flags);
                }
                None => parsing = flags,
            }
        }
        Self {
            operations,
            parsing,
            flags: spellings(&registry["flags"]),
            codes: registry["failure_codes"]
                .as_array()
                .unwrap()
                .iter()
                .map(|entry| entry["code"].as_str().unwrap().to_owned())
                .collect(),
            text,
        }
    }

    /// The flags that the operation which `flag` selects takes, or `None` where
    /// it selects none.
    fn takes(&self, flag: &str) -> Option<&BTreeSet<String>> {
        self.operations.get(flag)
    }

    /// What is wrong with the flags of one program's `words`: one that no
    /// operation has, or that the operation named beside it does not take.
    fn wrong(&self, words: &[String]) -> Vec<String> {
        let is_command = words[0] == "tsparse";
        let flags = flags(words);
        let mut named = flags
            .iter()
            .filter(|flag| self.operations.contains_key(**flag));
        let operation = named.next();
        if let Some(second) = named.next() {
            return vec![format!("{} beside {second}", operation.unwrap())];
        }
        let taken = match operation {
            Some(operation) => &self.operations[*operation],
            None if is_command => &self.parsing,
            None => &self.flags,
        };
        flags
            .iter()
            .filter(|flag| !taken.contains(**flag))
            .map(|flag| match operation {
                Some(operation) => format!("{flag} with {operation}"),
                None => (*flag).to_owned(),
            })
            .collect()
    }
}

/// The flags of `tsparse` among the `words` of one program or of one piece of
/// inline code. A page writes the flag of another program after its name, `rg
/// -n`, so a flag that stands first is `tsparse`'s, also a short one.
fn flags(words: &[String]) -> Vec<&str> {
    if is_other(&words[0]) {
        return Vec::new();
    }
    let own = words[0] == "tsparse" || words[0].starts_with('-');
    words
        .iter()
        .map(|word| word.trim_matches(['[', ']', '(', ')', ',', '.', ':', '…']))
        .filter(|word| {
            let long = word.strip_prefix("--").is_some_and(|name| !name.is_empty());
            long || (own && is_flag(word))
        })
        .filter(|word| *word != "--OP")
        .collect()
}

/// Whether `word` is written as a flag, long or short, and is not a dash.
fn is_flag(word: &str) -> bool {
    let name = word.strip_prefix("--").or_else(|| word.strip_prefix('-'));
    name.is_some_and(|name| name.starts_with(|c: char| c.is_ascii_alphabetic()))
}

/// A page in the pieces that are read as one: a paragraph, an item of a list, a
/// row of a table or a heading, and the commands of a `sh` block with what its
/// comments say.
enum Passage {
    Prose(String),
    Commands(Vec<String>, String),
}

fn passages(text: &str) -> Vec<Passage> {
    let mut found = Vec::new();
    let mut prose = String::new();
    let mut fence: Option<(bool, Vec<&str>)> = None;
    for line in text.lines() {
        let start = line.trim_start();
        if let Some(language) = start.strip_prefix("```") {
            match fence.take() {
                Some((true, lines)) => {
                    let said = lines.iter().map(|line| shell(line).comments + "\n");
                    found.push(Passage::Commands(commands(&lines), said.collect()));
                }
                Some((false, _)) => {}
                None => {
                    found.push(Passage::Prose(std::mem::take(&mut prose)));
                    fence = Some((language == "sh", Vec::new()));
                }
            }
            continue;
        }
        if let Some((_, lines)) = &mut fence {
            lines.push(start);
            continue;
        }
        let numbered = start.trim_start_matches(|c: char| c.is_ascii_digit());
        if start.is_empty()
            || ["- ", "| ", "#"].iter().any(|mark| start.starts_with(mark))
            || numbered.len() < start.len() && numbered.starts_with(". ")
        {
            found.push(Passage::Prose(std::mem::take(&mut prose)));
        }
        prose.push_str(start);
        prose.push('\n');
    }
    found.push(Passage::Prose(prose));
    found
}

impl Passage {
    /// The words of each program that it shows.
    fn programs(&self) -> Vec<Vec<String>> {
        let codes = match self {
            Self::Prose(prose) => spans(prose),
            Self::Commands(commands, _) => commands.clone(),
        };
        codes.iter().flat_map(|code| shell(code).programs).collect()
    }
}

/// The flags of `text` that no operation in view takes. Prose shows a flag by
/// itself. An item that begins with operations and has a colon, as in a list of
/// them, means it for those, and names no other one, which would read as a flag of them. Any
/// other passage, and a comment in a block, means it for the operations that its
/// section names, or the last section that names one. A flag in prose outside
/// code is one that nothing else here reads.
fn misplaced(vocabulary: &Vocabulary, text: &str) -> Vec<String> {
    let mut sections: Vec<Vec<Passage>> = vec![Vec::new()];
    for passage in passages(text) {
        if matches!(&passage, Passage::Prose(prose) if prose.starts_with('#')) {
            sections.push(Vec::new());
        }
        sections.last_mut().unwrap().push(passage);
    }
    let mut wrong = Vec::new();
    let mut in_view: Vec<String> = Vec::new();
    for section in sections {
        let shown: Vec<Vec<String>> = section.iter().flat_map(Passage::programs).collect();
        let named: BTreeSet<String> = shown
            .iter()
            .flat_map(|words| flags(words))
            .filter(|flag| vocabulary.takes(flag).is_some())
            .map(String::from)
            .collect();
        if !named.is_empty() {
            in_view = named.into_iter().collect();
        }
        for passage in &section {
            let takes = |about: &[String], flag: &str| {
                about.is_empty()
                    || about
                        .iter()
                        .any(|operation| vocabulary.takes(operation).unwrap().contains(flag))
            };
            let prose = match passage {
                Passage::Prose(prose) => prose,
                Passage::Commands(_, said) => {
                    for word in said.split_whitespace() {
                        let word = word.trim_matches(|c: char| !c.is_alphanumeric() && c != '-');
                        if is_flag(word) && !takes(&in_view, word) {
                            wrong.push(format!("{word} in a comment"));
                        }
                    }
                    continue;
                }
            };
            for outside in prose.split('`').step_by(2) {
                for word in outside.split_whitespace() {
                    let word = word.trim_start_matches(['(', '"']);
                    if is_flag(word) {
                        wrong.push(format!("{word} stands outside code"));
                    }
                }
            }
            let is_operation = |flag: &str| vocabulary.takes(flag).is_some();
            // An item with a colon is about the operations of the list that it
            // begins with.
            let mut leading: Vec<String> = Vec::new();
            let mut item = match prose.contains("`:") {
                true => prose.trim_start_matches(['-', '|', ' ']),
                false => "",
            };
            while let Some((code, after)) =
                item.strip_prefix('`').and_then(|rest| rest.split_once('`'))
            {
                for words in shell(code).programs {
                    let operations = flags(&words).into_iter().filter(|flag| is_operation(flag));
                    leading.extend(operations.map(String::from));
                }
                let between = after.find('`').map_or("", |at| &after[..at]);
                let mut joining = between.split([',', ' ', '\n']);
                if between.is_empty() || !joining.all(|word| matches!(word, "" | "and" | "or")) {
                    break;
                }
                item = &after[between.len()..];
            }
            let about = match leading.is_empty() {
                true => &in_view,
                false => &leading,
            };
            let programs = passage.programs();
            for flag in programs.iter().flat_map(|words| flags(words)) {
                let named = match leading.is_empty() {
                    true => is_operation(flag),
                    false => leading.iter().any(|operation| operation == flag),
                };
                if !named && !takes(about, flag) {
                    wrong.push(format!("{flag} with none of {}", about.join(", ")));
                }
            }
        }
    }
    wrong
}

/// The words of `text` that begin with `prefix` and go on in characters that
/// `inside` accepts.
fn words_with<'a>(text: &'a str, prefix: &'a str, inside: fn(char) -> bool) -> Vec<&'a str> {
    text.match_indices(prefix)
        .map(|(at, _)| {
            let rest = &text[at..];
            let end = rest[prefix.len()..]
                .find(|character| !inside(character))
                .map_or(rest.len(), |end| end + prefix.len());
            &rest[..end]
        })
        .filter(|word| word.len() > prefix.len())
        .collect()
}

/// Agents learn multi-selection `--show` instead of `--show-batch`.
#[test]
fn the_page_names_every_released_operation_but_the_batch_read() {
    let page = skill_page().text;
    let unnamed: Vec<String> = Vocabulary::read()
        .operations
        .into_keys()
        .filter(|operation| !page.contains(&format!("`{operation}")))
        .collect();
    assert_eq!(unnamed, ["--show-batch"]);
    assert!(!page.contains("--show-batch"));
}

/// Every flag that a page names exists, and the operation shown with it in the
/// same command or the same inline code takes it. So do the failure codes and
/// the variables that it names.
#[test]
fn every_name_on_the_pages_is_in_the_registry() {
    let vocabulary = Vocabulary::read();
    let mut wrong = Vec::new();
    for page in every_page() {
        let commands = sh_blocks(&page).into_iter().flatten();
        for code in commands.chain(spans(&page.text)) {
            for program in shell(&code).programs {
                for flag in vocabulary.wrong(&program) {
                    wrong.push(format!("{}: {flag}, in `{code}`", page.path));
                }
            }
            for category in ["usage.", "input.", "transport.", "write.", "internal."] {
                for name in words_with(&code, category, |c| c.is_ascii_lowercase() || c == '_') {
                    if code.starts_with(name) && !vocabulary.codes.contains(name) {
                        wrong.push(format!("{}: failure code {name}", page.path));
                    }
                }
            }
        }
        for flag in misplaced(&vocabulary, &page.text) {
            wrong.push(format!("{}: {flag}", page.path));
        }
        for name in words_with(&page.text, "TSPARSE_", |c| {
            c.is_ascii_uppercase() || c == '_'
        }) {
            if !vocabulary.text.contains(name) {
                wrong.push(format!("{}: variable {name}", page.path));
            }
        }
        for (language, lines) in fences(&page.text) {
            for line in lines {
                if language != "sh" && line.starts_with("tsparse ") {
                    wrong.push(format!("{}: untested command {line}", page.path));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A reader copies one block, so each keeps the exit code of what fails inside
/// a pipe, and no command goes on after one that failed.
#[test]
fn no_command_on_the_pages_hides_a_failure() {
    let mut wrong = Vec::new();
    for page in every_page() {
        for block in sh_blocks(&page) {
            let mut kept = false;
            for command in block {
                let read = shell(&command);
                kept |= read.programs == [["set", "-o", "pipefail"].map(String::from)];
                if read.chained || (read.programs.len() > 1 && !kept) {
                    wrong.push(format!("{}: {command}", page.path));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Where `program` is on `PATH`.
fn installed(program: &str) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|directory| directory.join(program))
        .find(|path| path.is_file())
}

/// `command` in the project of `service`, whose shell finds this build.
fn run(service: &Service, setup: &[String], command: &str) -> Output {
    let binary = Path::new(env!("CARGO_BIN_EXE_tsparse"));
    let path = std::env::var_os("PATH").unwrap_or_default();
    let path = std::env::join_paths(
        std::iter::once(binary.parent().unwrap().to_owned()).chain(std::env::split_paths(&path)),
    )
    .unwrap();
    let mut script = setup.join("\n");
    script.push('\n');
    script.push_str(command);
    Command::new("bash")
        .args(["-c", &script])
        .current_dir(&service.fixture.root)
        .env("PATH", path)
        .env("TSPARSE_SERVICE_DIR", &service.runtime)
        .env("TSPARSE_SERVICE_IDLE_SECS", support::service::IDLE_SECS)
        .env_remove("RIPGREP_CONFIG_PATH")
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

/// Runs the commands of `page` in the order it shows them, in a project of its
/// own, so that one which applies a plan finds the plan. Returns what went
/// wrong, and how many ran.
fn run_page(page: &Page) -> (Vec<String>, usize) {
    let service = Service::of(Fixture::new(FILES));
    commit_before_the_edit(&service.fixture.root);
    let mut wrong = Vec::new();
    let mut ran = 0;
    for block in sh_blocks(page) {
        let mut setup = Vec::new();
        for command in block {
            let programs = shell(&command).programs;
            if programs.iter().all(|program| program[0] == "set") {
                setup.push(command);
                continue;
            }
            let names: Vec<&str> = programs.iter().map(|words| words[0].as_str()).collect();
            let asks = names.contains(&"tsparse");
            let missing = names
                .iter()
                .find(|name| OPTIONAL_PROGRAMS.contains(name) && installed(name).is_none());
            if let Some(missing) = missing {
                eprintln!(
                    "SKIP every_command_on_the_pages_runs_as_written ({command}): {missing} is not installed"
                );
                continue;
            }
            let expected = i32::from(command.contains("exit 1"));
            let output = run(&service, &setup, &command);
            ran += usize::from(asks);
            // An answer that a file receives is read from there.
            let silent = asks
                && expected == 0
                && output.stdout.is_empty()
                && !programs
                    .iter()
                    .any(|words| words.contains(&"-o".to_owned()));
            if output.status.code() != Some(expected) || silent {
                wrong.push(format!(
                    "{}: {command}\nexits {:?} and not {expected}\nstdout: {}\nstderr: {}",
                    page.path,
                    output.status.code(),
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr),
                ));
            }
        }
    }
    (wrong, ran)
}

#[test]
fn every_command_on_the_pages_runs_as_written() {
    let mut wrong = Vec::new();
    for page in every_page() {
        let (failures, ran) = run_page(&page);
        wrong.extend(failures);
        assert!(ran > 0, "{} shows no command that ran", page.path);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// The Codex package is what the pre-commit hook generates from the plugin. The
/// generator wraps the lines of the frontmatter and writes a manifest of its
/// own, so those are compared by what they say.
#[test]
fn the_codex_package_holds_the_same_pages() {
    let package = format!("{PACKAGE}/skills/tsparse");
    assert_eq!(names_in(&package), names_in(SKILL), "files of the skill");
    assert_eq!(
        names_in(&format!("{package}/references")),
        names_in(&format!("{SKILL}/references"))
    );
    for reference in references() {
        let name = reference.path.rsplit('/').next().unwrap();
        let copy = Page::read(format!("{package}/references/{name}"));
        assert!(copy.text == reference.text, "{} differs", copy.path);
    }
    let page = skill_page();
    let copy = Page::read(format!("{package}/SKILL.md"));
    let (own, body) = frontmatter(&page.text);
    let (theirs, copied) = frontmatter(&copy.text);
    assert!(copied == body, "{} differs", copy.path);
    for key in ["name", "description"] {
        assert_eq!(field(theirs, key), field(own, key));
    }
    let manifest =
        |path: &str| -> Value { serde_json::from_str(&Page::read(path.into()).text).unwrap() };
    let plugin = manifest("plugins/tsparse/.claude-plugin/plugin.json");
    let generated = manifest(&format!("{PACKAGE}/plugin.json"));
    for key in ["name", "description", "version"] {
        assert_eq!(generated[key], plugin[key], "{key}");
    }
}

/// The reader of pages tells a comment, a quoted bar, a continued line and
/// stdin apart, or the tests above would pass over what they do not see.
#[test]
fn a_block_is_read_as_a_shell_reads_it() {
    let block = [
        "set -o pipefail",
        "rg -n 'a|b' src | tsparse --show -  # two | programs",
        "tsparse --outline src |",
        "  jq -r 'select(.kind == \"class\")'",
        "",
        "tsparse --edit-batch - <<'JSON'  # stdin",
        "{\"edits\": []}",
        "JSON",
        "tsparse --show \\",
        "  src/a.ts",
        "# a comment alone",
    ];
    let commands = commands(&block);
    assert_eq!(commands.len(), 5, "{commands:#?}");
    let programs: Vec<Vec<String>> = commands
        .iter()
        .flat_map(|command| shell(command).programs)
        .map(|words| words.into_iter().take(4).collect())
        .collect();
    assert_eq!(programs[1], ["rg", "-n", "a|b", "src"]);
    assert_eq!(programs[2], ["tsparse", "--show", "-"]);
    assert_eq!(programs[4], ["jq", "-r", "select(.kind == \"class\")"]);
    assert_eq!(programs[6], ["tsparse", "--show", "src/a.ts"]);
    assert!(commands[3].ends_with("\nJSON"));

    let vocabulary = Vocabulary::read();
    let wrong = |code: &str| -> Vec<String> {
        let programs = shell(code).programs;
        programs
            .iter()
            .flat_map(|words| vocabulary.wrong(words))
            .collect()
    };
    assert_eq!(wrong("rg --glob x | tsparse --show - --all"), [""; 0]);
    assert_eq!(wrong("--limit N|all"), [""; 0]);
    assert_eq!(
        wrong("tsparse --show a.ts:b --calls"),
        ["--calls with --show"]
    );
    assert_eq!(wrong("--nope"), ["--nope"]);
    assert_eq!(wrong("-o"), [""; 0]);
    assert_eq!(wrong("-Z"), ["-Z"]);
    assert_eq!(wrong("rg -Z"), [""; 0]);

    let misplaced = |text: &str| misplaced(&vocabulary, text);
    let uses = "- `--references`: every use. Add `--calls`\n  for callers.\n";
    assert_eq!(misplaced(uses), [""; 0]);
    assert_eq!(
        misplaced(&uses.replace("--calls", "--compact")),
        ["--compact with none of --references"]
    );
    // Any other passage is about the operations of its section.
    let after = "```sh\ntsparse --show a.ts\n```\n\nAdd `--compact`.\n";
    assert_eq!(misplaced(after), [""; 0]);
    assert_eq!(
        misplaced(&after.replace("--compact", "--calls")),
        ["--calls with none of --show"]
    );
    assert_eq!(
        misplaced("Add --calls.\n"),
        ["--calls. stands outside code"]
    );
    assert_eq!(misplaced("Add -Z.\n"), ["-Z. stands outside code"]);
    assert_eq!(misplaced(&uses.replace("`--calls`", "`-oo`")).len(), 1);
    // Another operation in an item reads as a flag of the one it is about.
    assert_eq!(
        misplaced(&uses.replace("--calls", "--type")),
        ["--type with none of --references"]
    );
    let head = uses.replace("`--references`", "`--references` with `--type`");
    assert_eq!(misplaced(&head), ["--type with none of --references"]);
    let both = "- `--replace-body`, `--insert-after`: change one. Add `--plan`.\n";
    assert_eq!(misplaced(both), [""; 0]);
    let block = "```sh\n# add --match to filter\ntsparse --show a.ts  # or --limit 5\n```\n";
    assert_eq!(misplaced(block), [""; 0]);
    assert_eq!(
        misplaced(&block.replace("--limit", "--callers")),
        ["--callers in a comment"]
    );
    assert_eq!(
        misplaced(&block.replace("--match", "--sinks")),
        ["--sinks in a comment"]
    );
    assert!(shell("rg -n a src | tsparse --show - || echo none").chained);
    assert!(shell("tsparse a.ts; jq . a.json").chained);
    assert!(!shell("rg -n 'a;b' | tsparse --show -").chained);
}

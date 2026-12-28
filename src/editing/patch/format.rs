//! Read the line-oriented apply_patch language. Keep context separate
//! from edits: a match that tolerated spaces never rewrites those spaces.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Patch {
    pub(super) sections: Vec<Section>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Section {
    pub path: PathBuf,
    pub action: Action,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Action {
    Add {
        number: usize,
        text: String,
    },
    Delete {
        number: usize,
    },
    Update {
        to: Option<PathBuf>,
        changes: Vec<Change>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Change {
    pub number: usize,
    pub headers: Vec<String>,
    pub lines: Vec<Line>,
    pub end: bool,
    pub place: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Line {
    Context(String),
    Remove(String),
    Add(String),
}

impl Section {
    pub fn destination(&self) -> Option<&Path> {
        match &self.action {
            Action::Update { to, .. } => to.as_deref(),
            _ => None,
        }
    }

    pub fn numbers(&self) -> Vec<usize> {
        match &self.action {
            Action::Update { changes, .. } => changes.iter().map(|c| c.number).collect(),
            Action::Add { number, .. } | Action::Delete { number } => vec![*number],
        }
    }
}

impl Patch {
    pub fn paths(&self) -> impl Iterator<Item = &Path> {
        self.sections
            .iter()
            .flat_map(|s| std::iter::once(s.path.as_path()).chain(s.destination()))
    }

    pub fn parse(input: &str) -> Result<Self, String> {
        let lines: Vec<_> = input
            .strip_prefix('\u{feff}')
            .unwrap_or(input)
            .lines()
            .collect();
        let mut reader = Reader {
            lines: &lines,
            at: 0,
            number: 0,
        };
        reader.blanks();
        if matches!(reader.marker(), Some("<<EOF" | "<<'EOF'" | "<<\"EOF\"")) {
            reader.at += 1;
            let Some(end) = lines.iter().rposition(|line| !line.trim().is_empty()) else {
                unreachable!()
            };
            if lines[end].trim() != "EOF" {
                return Err(reader.expected("EOF"));
            }
            reader.lines = &lines[..end];
        }
        if reader.marker() != Some("*** Begin Patch") {
            return Err(reader.expected("*** Begin Patch"));
        }
        reader.at += 1;
        let mut sections = Vec::new();
        loop {
            reader.blanks();
            if reader.marker() == Some("*** End Patch") {
                break;
            }
            if reader.marker().is_none() {
                return Err(reader.expected("*** End Patch"));
            }
            sections.push(reader.section()?);
        }
        if sections.is_empty() {
            return Err(reader.expected("a file section"));
        }
        reader.at += 1;
        reader.blanks();
        if reader.marker().is_some() {
            return Err(reader.expected("end of input after *** End Patch"));
        }
        Ok(Self { sections })
    }
}

struct Reader<'a> {
    lines: &'a [&'a str],
    at: usize,
    number: usize,
}

impl<'a> Reader<'a> {
    fn marker(&self) -> Option<&'a str> {
        self.lines.get(self.at).map(|line| line.trim())
    }

    fn blanks(&mut self) {
        while self.marker() == Some("") {
            self.at += 1;
        }
    }

    fn expected(&self, wanted: &str) -> String {
        format!("patch line {}: expected {wanted}", self.at + 1)
    }

    fn path(&mut self, marker: &str) -> Option<PathBuf> {
        let file = self
            .marker()?
            .strip_prefix(marker)?
            .strip_prefix(char::is_whitespace)?
            .trim();
        if file.is_empty() {
            return None;
        }
        self.at += 1;
        Some(file.into())
    }

    fn next_number(&mut self) -> usize {
        self.number += 1;
        self.number
    }

    fn section(&mut self) -> Result<Section, String> {
        if let Some(path) = self.path("*** Add File:") {
            let mut text = String::new();
            while let Some(line) = self.lines.get(self.at).and_then(|s| s.strip_prefix('+')) {
                text.push_str(line);
                text.push('\n');
                self.at += 1;
            }
            return Ok(Section {
                path,
                action: Action::Add {
                    number: self.next_number(),
                    text,
                },
            });
        }
        if let Some(path) = self.path("*** Delete File:") {
            return Ok(Section {
                path,
                action: Action::Delete {
                    number: self.next_number(),
                },
            });
        }
        let path = self.path("*** Update File:").ok_or_else(|| {
            self.expected("*** Add File:, *** Delete File:, *** Update File: or *** End Patch")
        })?;
        let to = self.path("*** Move to:");
        let mut changes = Vec::new();
        while self.marker().is_some_and(|line| !line.starts_with("***")) {
            let mut headers = Vec::new();
            let mut explicit = false;
            while let Some(header) = self.lines.get(self.at).and_then(|s| s.strip_prefix("@@")) {
                if !header.is_empty() && !header.starts_with(char::is_whitespace) {
                    return Err(self.expected("@@ or @@ TEXT"));
                }
                explicit = true;
                if !header.trim().is_empty() {
                    headers.push(header.trim().to_owned());
                }
                self.at += 1;
            }
            if !explicit && !changes.is_empty() {
                return Err(self.expected("@@ or a file marker"));
            }
            let mut lines = Vec::new();
            while let Some(&line) = self.lines.get(self.at) {
                if line.trim_start().starts_with("*** ") || line.starts_with("@@") {
                    break;
                }
                lines.push(match line.as_bytes().first() {
                    Some(b'+') => Line::Add(line[1..].to_owned()),
                    Some(b'-') => Line::Remove(line[1..].to_owned()),
                    Some(b' ') => Line::Context(line[1..].to_owned()),
                    None => Line::Context(String::new()),
                    _ => {
                        return Err(
                            self.expected("a context line starting with a space, +, - or @@")
                        );
                    }
                });
                self.at += 1;
            }
            if lines.is_empty() {
                return Err(self.expected("a line of context, removal or addition"));
            }
            let end = self.marker() == Some("*** End of File");
            if end {
                self.at += 1;
                self.blanks();
            }
            changes.push(Change {
                number: self.next_number(),
                headers,
                lines,
                end,
                place: None,
            });
        }
        if changes.is_empty() {
            if to.is_none() {
                return Err(self.expected("a change after *** Update File"));
            }
            changes.push(Change {
                number: self.next_number(),
                headers: vec![],
                lines: vec![],
                end: false,
                place: None,
            });
        }
        Ok(Section {
            path,
            action: Action::Update { to, changes },
        })
    }
}

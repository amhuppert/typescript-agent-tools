//! The declared names of a file that are close to one it does not declare:
//! the one owner of that choice. A deliberate addition beside TypeScript,
//! whose own suggestion (`crate::spelling`) is one of its rules.

use super::Index;
use crate::navigation::{CloseName, NameFilter, NameSelector};
use crate::spelling;

/// The most close names one miss lists.
const CLOSE_NAMES: usize = 3;

impl Index {
    /// At most `CLOSE_NAMES` names of the sites that pass the filter of
    /// `missed`, which selects none of them, by the first of these rules
    /// that relates their last segment to its last:
    ///
    /// 1. the same, under another parent;
    /// 2. the same but for case;
    /// 3. the one TypeScript suggests for a misspelled name;
    /// 4. one contains the other at a word boundary (`words`).
    ///
    /// The third gives one name at most. After the fourth it would often be
    /// left out, because in a large file many names are one word of `missed`.
    ///
    /// Within a rule, names under the parent that `missed` names come
    /// first, and then source order decides, which is that of the anchors:
    /// the sites follow the outline, where a constructor's parameters stand
    /// after its body. The sites of one qualified name, such as overloads,
    /// are one name, listed at the first of them.
    pub(crate) fn close_names(&self, missed: &NameSelector, file: &str) -> Vec<CloseName> {
        let segments: Vec<&str> = missed.name.split('.').collect();
        let Some((&last, parents)) = segments.split_last().filter(|(last, _)| !last.is_empty())
        else {
            return Vec::new();
        };
        let sites: Vec<(usize, &str)> = (0..self.sites.len())
            .filter(|&site| self.passes(site, missed.filter))
            .filter_map(|site| Some((site, self.segments(site).last().copied()?)))
            .collect();
        let order = |site: usize| {
            let path = self.path(site);
            let elsewhere = !path[..path.len() - 1].ends_with(parents);
            (elsewhere, self.sites[site].anchor, site)
        };
        let words = words(last);
        let related = |rule: &dyn Fn(&str) -> bool| {
            let mut related: Vec<usize> = sites
                .iter()
                .filter(|(_, own)| rule(own))
                .map(|&(site, _)| site)
                .collect();
            related.sort_by_cached_key(|&site| order(site));
            related
        };

        let mut close: Vec<usize> = Vec::new();
        self.add_names(&mut close, related(&|own| own == last));
        self.add_names(&mut close, related(&|own| spelling::equal_fold(own, last)));
        let suggested = spelling::suggestion(
            last,
            sites.iter().map(|&(site, own)| (site, own.to_owned())),
            |left, right| order(left).cmp(&order(right)),
        );
        self.add_names(&mut close, suggested);
        let contained = related(&|own| {
            let own = self::words(own);
            holds(&own, &words) || holds(&words, &own)
        });
        self.add_names(&mut close, contained);

        close
            .into_iter()
            .map(|site| {
                let candidate = self.candidate(site, file);
                CloseName {
                    unique: candidate.selector.as_ref().is_some_and(|selector| {
                        self.select_name(selector, NameFilter::default()) == [site]
                    }),
                    candidate,
                }
            })
            .collect()
    }

    /// Add to `close` each of `sites` whose name it does not have, while it
    /// has room.
    fn add_names(&self, close: &mut Vec<usize>, sites: impl IntoIterator<Item = usize>) {
        for site in sites {
            if close.len() == CLOSE_NAMES {
                return;
            }
            let path = self.path(site);
            if close.iter().all(|&listed| self.path(listed) != path) {
                close.push(site);
            }
        }
    }
}

/// The words of a declared name, in lower case, split where TypeScript's
/// `breakIntoWordSpans` (services/patternMatcher.ts) splits one: at
/// punctuation, which is in no word, between digits and other characters,
/// before a capital that follows a lower-case letter, and before the last of
/// several capitals when a lower-case letter follows it (`HTTPServer`).
fn words(name: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut previous: Option<char> = None;
    let mut characters = name.chars().peekable();
    while let Some(c) = characters.next() {
        if matches!(c, '$' | '_') || !crate::identifier_character(c, false) {
            words.extend((!word.is_empty()).then(|| std::mem::take(&mut word)));
            previous = None;
            continue;
        }
        let begins = previous.is_some_and(|previous| {
            previous.is_numeric() != c.is_numeric()
                || c.is_uppercase()
                    && (previous.is_lowercase()
                        || previous.is_uppercase()
                            && characters.peek().is_some_and(|next| next.is_lowercase()))
        });
        if begins {
            words.push(std::mem::take(&mut word));
        }
        word.push(crate::input::simple_lowercase(c));
        previous = Some(c);
    }
    words.extend((!word.is_empty()).then_some(word));
    words
}

/// How many different words of `name` are words of `other` too, for the
/// choice among declarations that are in other containers than `name`.
pub(crate) fn shared_words(name: &str, other: &str) -> usize {
    let other = words(other);
    let mut shared = words(name);
    shared.sort_unstable();
    shared.dedup();
    shared.retain(|word| other.contains(word));
    shared.len()
}

/// Whether `part`, which has a word, is a run of the words of `whole`.
fn holds(whole: &[String], part: &[String]) -> bool {
    !part.is_empty() && whole.windows(part.len()).any(|run| run == part)
}

#[cfg(test)]
mod tests {
    use super::{Index, words};
    use crate::navigation::NameSelector;
    use crate::source::SourceText;
    use crate::{ParseOptions, parse_with_options};
    use std::sync::Arc;

    #[test]
    fn a_name_splits_into_words() {
        for (name, expected) in [
            ("parseRow", &["parse", "row"][..]),
            ("ParseRow", &["parse", "row"]),
            ("parse_row", &["parse", "row"]),
            ("PARSE_ROW", &["parse", "row"]),
            ("display-name", &["display", "name"]),
            ("HTTPServer", &["http", "server"]),
            ("toJSON", &["to", "json"]),
            ("utf8Decode", &["utf", "8", "decode"]),
            ("#secret", &["secret"]),
            ("$", &[]),
            ("_a", &["a"]),
            ("étéÉté", &["été", "été"]),
        ] {
            assert_eq!(words(name), expected, "{name}");
        }
    }

    /// The qualified names, or the labels of those without one, close to
    /// `name` in `source`.
    fn close(source: &str, name: &str) -> Vec<String> {
        let source = Arc::new(SourceText::new(source.into()));
        let ast = parse_with_options(source.as_str(), ParseOptions::default()).unwrap();
        let index = Index::new(&ast, Arc::clone(&source));
        index
            .close_names(&NameSelector::from(name), "a.ts")
            .into_iter()
            .map(|close| close.candidate.selector.unwrap_or(close.candidate.label))
            .collect()
    }

    #[test]
    fn names_are_close_by_the_first_rule_that_relates_them() {
        let source = "\
const parseRowsLater = 1, parserow = 1, parse = 1, parseRows = 1, parseRowNow = 1;
class A { parseRow() {} } class B { parseRow() {} rows() {} }
class C { parseRow() {} }";
        // Each rule fills the list before the next one adds to it.
        assert_eq!(
            close(source, "Z.parseRow"),
            ["A.parseRow", "B.parseRow", "C.parseRow"]
        );
        assert_eq!(
            close(
                "const parse = 1, parseRowNow = 1, parserow = 1, parseRowX = 1;",
                "parseRow"
            ),
            ["parserow", "parse", "parseRowNow"]
        );
        // A misspelling comes before a containment, and once, so that names
        // of one common word cannot take its place.
        assert_eq!(
            close("const parseRowNow = 1, parseRows = 1;", "parseRow"),
            ["parseRows", "parseRowNow"]
        );
        assert_eq!(
            close(
                "class A { run = 1 } class B { run = 1 } class C { run = 1 } const runStatus = 1;",
                "runStatuss"
            )[0],
            "runStatus"
        );
        assert_eq!(close("const parserow = 1;", "parseRow"), ["parserow"]);
        // A word is whole.
        assert_eq!(
            close("const reviewers = 1, List = 1;", "reviewList"),
            ["List"]
        );
        assert_eq!(
            close("const viewer = 1;", "ReviewerList"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_dotted_name_prefers_its_parent_and_then_source_order() {
        let source = "\
class A { readRows() {} reads() {} } class B { reads() {} readRows() {} }
class C { class = { reads() {} } }";
        assert_eq!(
            close(source, "B.read"),
            ["B.reads", "B.readRows", "A.readRows"]
        );
        assert_eq!(
            close(source, "read"),
            ["A.reads", "A.readRows", "B.readRows"]
        );
        assert_eq!(
            close(source, "B.class.reads"),
            ["A.reads", "B.reads", "C.class.reads"]
        );
        for name in ["", ".", "A."] {
            assert_eq!(close(source, name), Vec::<String>::new(), "{name:?}");
        }
    }

    #[test]
    fn sites_of_one_name_are_one_close_name() {
        let source = "\
function load(a: string): void;
function load(a: number): void;
function load(a: unknown) {}
class S { static load() {} load() {} }";
        assert_eq!(close(source, "loads"), ["load"]);
        assert_eq!(close(source, "T.load"), ["load", "S.load"]);
    }
}

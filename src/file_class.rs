//! What a file is for, as its path tells: the one owner of that decision for
//! every operation that leaves files out or counts their uses apart. It is
//! policy of this product, and TypeScript asks no such question.

/// What a file is for. Each path has one class, the first that it matches in
/// the order given here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FileClass {
    Tests,
    Stories,
    Scripts,
    Production,
}

impl FileClass {
    /// What `--no-tests` leaves out.
    pub const NO_TESTS: [Self; 2] = [Self::Tests, Self::Stories];

    /// The class of the file at `path`, whose segments `/` separates and which
    /// is relative to the project or to the working directory, since a
    /// directory around either says nothing of the file. Names are exact:
    /// their case matters on every file system.
    pub fn of(path: &str) -> Self {
        let (directories, name) = path.rsplit_once('/').unwrap_or(("", path));
        let is_in = |names: &[&str]| directories.split('/').any(|name| names.contains(&name));
        let ends = |stems: &[&str]| {
            stem(name).is_some_and(|stem| stems.iter().any(|end| stem.ends_with(end)))
        };
        if is_in(&["test", "tests", "__tests__"]) || ends(&[".test", ".spec"]) {
            Self::Tests
        } else if is_in(&[".storybook"]) || ends(&[".stories", ".story"]) {
            Self::Stories
        } else if is_in(&["scripts"]) {
            Self::Scripts
        } else {
            Self::Production
        }
    }
}

/// `name` without the extension of a source file. That of a declaration file
/// is `.d.ts`, so what stands before `.ts` there ends in `.d`.
fn stem(name: &str) -> Option<&str> {
    [".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs"]
        .iter()
        .find_map(|extension| name.strip_suffix(extension))
}

#[cfg(test)]
mod tests {
    use super::FileClass::{self, Production, Scripts, Stories, Tests};

    /// Each rule by the path nearest to it on both sides: the class of the
    /// first rule that a path matches, in any directory, exact in case.
    #[test]
    fn a_path_has_the_first_class_that_it_matches() {
        for (path, class) in [
            ("test/a.ts", Tests),
            ("src/tests/deep/a.ts", Tests),
            ("src/__tests__/a.ts", Tests),
            ("a.test.ts", Tests),
            ("a.spec.tsx", Tests),
            ("a.test.mts", Tests),
            ("a.spec.cts", Tests),
            ("a.test.js", Tests),
            ("a.spec.jsx", Tests),
            ("a.test.mjs", Tests),
            ("a.spec.cjs", Tests),
            // No directory, no suffix of a stem, and another case.
            ("tests.ts", Production),
            ("test.ts", Production),
            ("contest/a.ts", Production),
            ("spec/a.ts", Production),
            ("Tests/a.ts", Production),
            ("a.TEST.ts", Production),
            ("a.test-d.ts", Production),
            ("a.tests.ts", Production),
            ("Button.stories.tsx", Stories),
            ("src/Button.stories.ts", Stories),
            ("Button.story.ts", Stories),
            ("Button.stories.mjs", Stories),
            (".storybook/main.ts", Stories),
            ("packages/ui/.storybook/preview.tsx", Stories),
            ("stories.ts", Production),
            ("story.tsx", Production),
            ("src/stories/x.ts", Production),
            ("storybook/main.ts", Production),
            ("Button.Stories.tsx", Production),
            ("Button.stories.helpers.ts", Production),
            // `.d.ts` is the extension of a declaration file, whose stem is
            // no test or story of it.
            ("Button.stories.d.ts", Production),
            ("a.test.d.ts", Production),
            ("tests/a.d.ts", Tests),
            ("scripts/build.ts", Scripts),
            ("packages/ui/scripts/lib/build.mjs", Scripts),
            ("scripts.ts", Production),
            ("my.scripts/x.ts", Production),
            ("Scripts/x.ts", Production),
            ("script/x.ts", Production),
            // The first of several.
            ("scripts/x.test.ts", Tests),
            ("scripts/x.stories.ts", Stories),
            ("scripts/.storybook/x.ts", Stories),
            (".storybook/x.test.ts", Tests),
            ("tests/x.stories.ts", Tests),
            ("tests/scripts/x.ts", Tests),
            // Outside the directory that the path is relative to.
            ("../other/tests/x.ts", Tests),
            ("../other/src/x.ts", Production),
        ] {
            assert_eq!(FileClass::of(path), class, "{path}");
        }
    }
}

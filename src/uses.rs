//! Who uses a symbol, counted: what a reference search finds, by what each
//! place is and by the file it is in (`Question::Uses`).

use crate::file_class::FileClass;
use crate::references::{
    Location, ReferenceAnchor, ReferenceCoverage, ReferenceFilters, ReferenceSelection,
};
use crate::selections::Site;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// The answer to one selection of `Question::Uses`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum UsesAnswer {
    Counted(CountedUses),
    /// It selects no symbol, as a search for its references says.
    Unselected(ReferenceSelection),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CountedUses {
    pub project: PathBuf,
    pub filters: ReferenceFilters,
    pub coverage: ReferenceCoverage,
    /// The symbols that the selection has: one, or for a name that several
    /// have, as a type and a value may, each.
    pub symbols: Vec<SymbolUses>,
}

/// What a file exports, of which each symbol has an answer of its own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileExports {
    /// Named as [`Location::file`] names files.
    pub file: String,
    /// How many of the answers after this one are its exports.
    pub count: usize,
    /// How many `export *` it has, whose names are none of its own.
    pub stars: usize,
}

/// One symbol and its uses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolUses {
    /// Where its row is, in a searched file: its declaration, where the
    /// selected file exports it again, or for one whose declaration no
    /// position selects an import or a use of it. `None` for one that no
    /// searched file names.
    pub location: Option<Location>,
    /// Its name there: that of its selector, `Table.read`.
    pub name: String,
    /// What selects it, and nothing else where anything does: `name` in the
    /// file, a position, or both.
    pub selectors: Vec<Site>,
    /// Where it is declared, if `location` exports it again.
    pub re_export_of: Option<Location>,
    /// Where it is declared, if `location` is neither that nor an export of it.
    pub declared_at: Option<Location>,
    /// The members with its name, which the search did not look for.
    pub unsearched: Option<UnsearchedMember>,
    pub uses: Uses,
}

/// The members that have the name of a symbol and are none of its uses, as
/// `ReferenceResult::unsearched_members` has them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnsearchedMember {
    pub name: String,
    /// How many there are.
    pub count: usize,
    /// What selects the first that anything does, as `SymbolUses::selectors`.
    pub selectors: Vec<Site>,
    /// Where that is declared, or the first of all.
    pub declared_at: ReferenceAnchor,
}

/// How many places a search finds, each counted once. A count is `None` where
/// the search does not look for what it counts.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Uses {
    /// The uses in a file that declares the symbol, whatever its class is.
    pub own: Option<usize>,
    /// Those in the other files of each class.
    pub production: Option<usize>,
    pub tests: Option<usize>,
    pub stories: Option<usize>,
    pub scripts: Option<usize>,
    /// The names of imports.
    pub imports: Option<usize>,
    /// The names of exports that declare nothing.
    pub re_exports: Option<usize>,
    /// The object literals that give a member its value.
    pub literals: Option<usize>,
    /// The declarations, which no other count has.
    pub declarations: usize,
}

impl Uses {
    /// The uses in each kind of file: the declaring file, and the classes.
    pub fn by_file(&self) -> [(Option<FileClass>, Option<usize>); 5] {
        [
            (None, self.own),
            (Some(FileClass::Production), self.production),
            (Some(FileClass::Tests), self.tests),
            (Some(FileClass::Stories), self.stories),
            (Some(FileClass::Scripts), self.scripts),
        ]
    }

    /// Whether any file was searched: two filters may leave none.
    pub fn is_searched(&self) -> bool {
        self.by_file().iter().any(|(_, count)| count.is_some())
    }

    /// How many uses were found, wherever they are.
    pub fn count(&self) -> usize {
        let counts = self.by_file().into_iter();
        counts.filter_map(|(_, count)| count).sum()
    }

    /// The count of `class`, or without one of the declaring file.
    pub(crate) fn of(&mut self, class: Option<FileClass>) -> &mut Option<usize> {
        match class {
            None => &mut self.own,
            Some(FileClass::Production) => &mut self.production,
            Some(FileClass::Tests) => &mut self.tests,
            Some(FileClass::Stories) => &mut self.stories,
            Some(FileClass::Scripts) => &mut self.scripts,
        }
    }
}

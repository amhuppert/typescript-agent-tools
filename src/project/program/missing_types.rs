//! What a project that lacks a type definition file needs. TypeScript reports
//! one of `types`, of a type root, or of `/// <reference types>` as TS2688
//! (`Cannot find type definition file for '{0}'.`), which names no package.

use super::config;
use super::resolve::{Resolver, TypeReferenceOrigin};
use super::{Origin, disk, io_error, paths};
use crate::analysis::{InputError, InputErrorKind, Parser};
use crate::input::Case;
use std::path::Path;

/// A type definition file that a project names and does not have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingTypes {
    pub name: String,
    pub provider: TypesProvider,
}

/// Which package would have a type definition file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypesProvider {
    /// Any of these, and none is installed.
    Absent(Vec<String>),
    /// This one, which is installed without it.
    Installed(String),
    /// This one, which is installed and has it, outside the `typeRoots` of the
    /// configuration, which are all that its `types` are looked for in.
    OutsideTypeRoots(String),
    /// None: only files of the project are looked for.
    Project,
}

const BEFORE: &str = "Cannot find type definition file for '";

/// The failure of a load whose `origin` names the definitions `name`.
pub(super) fn error(origin: &Origin, name: &str) -> InputError {
    origin.error(InputErrorKind::UnresolvedImport, format!("{BEFORE}{name}'"))
}

/// What the load of `config` that failed with `failure` lacks, if that is a
/// type definition file. Its lookup is that of the load, and reads only the
/// configuration and the directories of packages.
pub(in crate::project) fn of(
    config: &Path,
    failure: &InputError,
    disk: &disk::Disk,
    parser: &Parser,
) -> Result<Option<MissingTypes>, InputError> {
    let name = || failure.message.strip_prefix(BEFORE)?.strip_suffix('\'');
    let (InputErrorKind::UnresolvedImport, Some(name), Some(path)) =
        (failure.kind, name(), &failure.path)
    else {
        return Ok(None);
    };
    let config = std::path::absolute(config).map_err(|error| io_error(config, &error))?;
    let config = config::load(&config, disk, parser)?;
    let path = paths::from_path(path)?;
    // A directive stands in a source file, and a name that the configuration
    // gives in one that it is made of, which are JSON.
    let (directory, origin) = match paths::has_extension(&path, &[".json"]) {
        true => (config.dir.as_str(), TypeReferenceOrigin::Inferred),
        false => (paths::parent(&path), TypeReferenceOrigin::Source),
    };
    let mut resolver = Resolver::new(&config, Case::detect(), disk);
    let provider = resolver.types_provider(name, directory, origin);
    resolver.check_reads()?;
    Ok(Some(MissingTypes {
        name: name.to_owned(),
        provider,
    }))
}

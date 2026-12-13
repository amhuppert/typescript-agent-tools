//! The solution digest: one hash of everything value-flow search can read
//! from a solved graph, with a hash per component, so that a change meant
//! to leave the solution identical, such as a speed increment toward the
//! 30 s gate, can show that it did (T30-0, `docs/value-flow-t30-study.md`
//! section 5; T30-1).
//!
//! It is compiled for tests and, under the cargo feature
//! `solution-digest`, for a diagnostic build; a release build without the
//! feature has none of it. In such a build `TSPARSE_VALUE_FLOW_DIGEST` set
//! to any value makes each value-flow request answered in that process
//! (`--direct`) print its digest on stderr, twice: after solving and at the
//! request end (`report`). The project service ignores the variable in its
//! own environment (`crate::value_flow::honor_digest_switch`). Two binaries
//! prove a solution identical when every root's two lines are equal up to
//! the elapsed seconds that end each line (`; T s`).
#![allow(
    clippy::disallowed_methods,
    clippy::iter_over_hash_type,
    reason = "every hash-ordered table is collected and sorted by its key before it is hashed"
)]

use super::{Filter, Graph, Id, StepId};
use crate::references::Location;
use crate::value_flow::{Owner, Site, Step, Unknown};
use std::hash::{DefaultHasher, Hash, Hasher};

/// A solved graph's digest (`Graph::digest`). Each hash is SipHash-1-3
/// with the fixed zero keys of `DefaultHasher::new()`, so it is stable for
/// one toolchain and comparable between two binaries built by it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::project::semantic::value_flow) struct Digest {
    /// The four components below, hashed together.
    pub all: u64,
    /// Per node in id order: its whole public site as serialized (kind,
    /// role, name, property key, key kind, key class, owner kind and
    /// location, location), report, role, its unknown record (reason,
    /// location, message as made) and, for an unknown, the message an
    /// answer reports (`Graph::message`).
    pub nodes: u64,
    /// Per edge in creation order: its endpoints, filter and the full
    /// serialized content of its step.
    pub edges: u64,
    /// Per slot in id order: its values in stored order.
    pub values: u64,
    /// Every other table search can read: full and standing slots with
    /// their unknowns and steps, relays, report edges and sources, the
    /// thrown exit and thrown sites, functions, calls, dispatched pairs,
    /// super calls, captured slots, callback calls, the authored-call
    /// count, hubs and escape reasons, callables, constructors, nullish
    /// origins, allocation kinds, primitive kinds, every step's content,
    /// key classes, exception handlers, markers and the per-place messages.
    /// Not covered: a primitive kind's payload, which search cannot reach,
    /// and tables search does not read (operation records, solver tables),
    /// which act only through the edges and values above.
    pub search: u64,
    /// Sizes, for reading a report.
    pub counts: Counts,
}

/// A digest's sizes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::project::semantic::value_flow) struct Counts {
    pub nodes: usize,
    pub edges: usize,
    pub entries: usize,
    pub full: usize,
    pub steps: usize,
}

impl std::fmt::Display for Digest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Counts {
            nodes,
            edges,
            entries,
            full,
            steps,
        } = self.counts;
        write!(
            f,
            "all {:016x} nodes {:016x} edges {:016x} values {:016x} search {:016x} (nodes {nodes} edges {edges} entries {entries} full {full} steps {steps})",
            self.all, self.nodes, self.edges, self.values, self.search
        )
    }
}

/// In a `solution-digest` build whose request honors
/// `TSPARSE_VALUE_FLOW_DIGEST` (`crate::value_flow::digests_requested`),
/// print `graph`'s digest on stderr as `value-flow digest WHEN: ...`, with
/// the seconds it took. The value-flow request calls it after solving and
/// at its end.
///
/// A line that cannot be written fails the request with that I/O failure,
/// named (`Io`, "cannot write the value-flow digest to stderr: ..."), never
/// a panic: the caller asked for the digest, and an answer without it
/// would hide that it is missing.
#[cfg(feature = "solution-digest")]
pub(in crate::project::semantic::value_flow) fn report(
    graph: &Graph,
    project: &crate::project::Project,
    when: &str,
) -> Result<(), crate::analysis::AnalysisError> {
    if !crate::value_flow::digests_requested() {
        return Ok(());
    }
    let started = std::time::Instant::now();
    let digest = graph.digest(&Lib::of(project));
    let line = format!(
        "value-flow digest {when}: {digest}; {:.3} s\n",
        started.elapsed().as_secs_f64()
    );
    write_stderr(line.as_bytes()).map_err(|error| {
        crate::analysis::AnalysisError::Input(crate::analysis::InputError {
            kind: crate::analysis::InputErrorKind::Io,
            message: format!("cannot write the value-flow digest to stderr: {error}"),
            path: None,
            position: None,
        })
    })
}

/// Write all of `bytes` to file descriptor 2 with `write(2)`, each error
/// as the system returns it. The standard library's `Stderr` treats
/// `EBADF` as success, so a closed or read-only descriptor 2 would lose a
/// requested digest silently; here it fails the request (`report`).
#[cfg(feature = "solution-digest")]
fn write_stderr(mut bytes: &[u8]) -> std::io::Result<()> {
    unsafe extern "C" {
        fn write(fd: std::ffi::c_int, buf: *const std::ffi::c_void, count: usize) -> isize;
    }
    while !bytes.is_empty() {
        // SAFETY: `write` reads at most `bytes.len()` bytes from a live
        // slice, and any descriptor number is valid to pass.
        let written = unsafe { write(2, bytes.as_ptr().cast(), bytes.len()) };
        if written < 0 {
            let error = std::io::Error::last_os_error();
            if error.kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            return Err(error);
        }
        if written == 0 {
            return Err(std::io::Error::from(std::io::ErrorKind::WriteZero));
        }
        bytes = &bytes[written as usize..];
    }
    Ok(())
}

/// The project's bundled library files, by display name. A file's display
/// name is relative to the configuration's directory
/// (`program::Program::display`), and the bundled library directory is the
/// build's checkout (`program::libraries::directory`, from
/// `CARGO_MANIFEST_DIR`), so two builds in two checkouts name the same lib
/// declaration differently. The digest hashes a bundled library file's name
/// as `Lib::TOKEN` and its file name, so that the binaries before and after a change compare.
/// A bundled file is a default library (the binder's
/// `is_source_file_default_library`, TypeScript's
/// `isSourceFileDefaultLibrary`) read from that directory; a `libReplacement`
/// package's file is a default library too, but lives in the project's
/// `node_modules`, so its name does not depend on the build and is hashed
/// exactly, as is every other name. A checkout reached through a symbolic
/// link reads its libraries by another path: their names then stay exact,
/// and two checkouts' digests differ visibly rather than merge names.
/// Answers are not affected: this is the digest's view.
pub(in crate::project::semantic::value_flow) struct Lib(std::collections::HashMap<String, String>);

impl Lib {
    pub(in crate::project::semantic::value_flow) fn of(project: &crate::project::Project) -> Self {
        let files = crate::project::binding::inputs::BindingFiles::Retained(&project.bindings);
        let directory = crate::project::program::library_directory();
        Self::named(project.sources.ids().filter_map(|file| {
            let source = project.sources.get(file);
            let bundled = files.is_source_file_default_library(file)
                && source.path.parent() == Some(std::path::Path::new(&directory));
            bundled.then(|| source.display.clone())
        }))
    }

    /// Each display name, mapped to `TOKEN` and its last component: the
    /// bundled directory is flat, so the file name alone tells its files
    /// apart.
    fn named(names: impl Iterator<Item = String>) -> Self {
        Self(
            names
                .map(|name| {
                    let file = name.rsplit('/').next().unwrap_or_default();
                    let token = format!("{}{file}", Self::TOKEN);
                    (name, token)
                })
                .collect(),
        )
    }

    /// What replaces a bundled file's directory. It begins with a NUL
    /// byte, which no path contains, so no file of a project, whatever its
    /// name, can hash as a bundled one.
    const TOKEN: &'static str = "\0lib/";

    /// The name the digest hashes for `file`.
    fn file<'a>(&'a self, file: &'a str) -> &'a str {
        self.0.get(file).map_or(file, String::as_str)
    }

    fn location(&self, location: &Location) -> Location {
        Location {
            file: self.file(&location.file).to_string(),
            ..location.clone()
        }
    }

    /// `site` with every location given its digest name: its own, its
    /// owner's and its key's declaring class.
    fn site(&self, site: Site) -> Site {
        Site {
            location: self.location(&site.location),
            key_class: site.key_class.as_ref().map(|class| self.location(class)),
            owner: site.owner.map(|owner| Owner {
                location: self.location(&owner.location),
                ..owner
            }),
            ..site
        }
    }

    /// `step` with its locations given their digest names.
    fn step(&self, step: Step) -> Step {
        Step {
            location: self.location(&step.location),
            key_class: step.key_class.as_ref().map(|class| self.location(class)),
            ..step
        }
    }

    /// `unknown` with its location and its path's given their digest
    /// names.
    fn unknown(&self, unknown: Unknown) -> Unknown {
        Unknown {
            location: self.location(&unknown.location),
            path: unknown
                .path
                .into_iter()
                .map(|step| self.step(step))
                .collect(),
            ..unknown
        }
    }
}

/// Hash `value` as serialized, then a terminator, so that two values
/// cannot run together.
fn json<T: serde::Serialize>(h: &mut DefaultHasher, value: &T) {
    serde_json::to_writer(Writer(h), value).expect("a public value-flow value serializes");
    h.write_u8(0xff);
}

/// Feeds what it is written to a hasher.
struct Writer<'a>(&'a mut DefaultHasher);
impl std::io::Write for Writer<'_> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.write(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn filter_hash<H: Hasher>(f: Filter, h: &mut H) {
    std::mem::discriminant(&f).hash(h);
    match f {
        Filter::Origin(id) => id.hash(h),
        Filter::Reason(r) => std::mem::discriminant(&r).hash(h),
        _ => {}
    }
}

fn sorted<K: Ord + Copy, V: Copy>(it: impl Iterator<Item = (K, V)>) -> Vec<(K, V)> {
    let mut v: Vec<(K, V)> = it.collect();
    v.sort_unstable_by_key(|entry| entry.0);
    v
}

impl Graph {
    /// The digest of this graph as it stands. Every table and every
    /// variable-length list is written with a tag naming it and its
    /// length, and every optional part with a presence byte, so no two
    /// different tables give the same input.
    pub(in crate::project::semantic::value_flow) fn digest(&self, lib: &Lib) -> Digest {
        let step_h: Vec<u64> = (0..self.steps.parts.len())
            .map(|i| {
                let id = StepId(std::num::NonZeroU32::new(i as u32 + 1).expect("step id"));
                let mut h = DefaultHasher::new();
                json(&mut h, &lib.step(self.public_step(id)));
                h.finish()
            })
            .collect();
        let sh = |s: Option<StepId>| s.map(|s| step_h[s.0.get() as usize - 1]);
        // Every table and every variable-length list below is written with
        // a tag and its length; every optional part with a presence byte.
        let tag = |h: &mut DefaultHasher, name: &str, len: usize| {
            name.hash(h);
            len.hash(h);
        };
        let n = self.nodes.len();
        let mut hn = DefaultHasher::new();
        tag(&mut hn, "nodes", n);
        for node in 0..n {
            json(&mut hn, &lib.site(self.nodes.site(node)));
            std::mem::discriminant(&self.nodes.report(node)).hash(&mut hn);
            std::mem::discriminant(&self.nodes.role(node)).hash(&mut hn);
            let unknown = self.nodes.unknown(node);
            unknown.is_some().hash(&mut hn);
            if let Some(u) = unknown {
                json(&mut hn, &lib.unknown(u));
            }
            self.is_unknown(node).hash(&mut hn);
            if self.is_unknown(node) {
                self.message(node).hash(&mut hn);
            }
        }
        let mut he = DefaultHasher::new();
        tag(&mut he, "edges", self.edges.len());
        for i in 0..self.edges.len() {
            let e = &self.edges[i];
            (e.from(), e.to()).hash(&mut he);
            sh(e.step()).hash(&mut he);
            filter_hash(e.filter(), &mut he);
        }
        let mut hv = DefaultHasher::new();
        tag(&mut hv, "values", self.values.len());
        let mut entries = 0usize;
        for set in &self.values {
            set.len().hash(&mut hv);
            for v in set.iter() {
                v.hash(&mut hv);
            }
            entries += set.len();
        }
        let mut hs = DefaultHasher::new();
        let full = sorted(self.full.iter().map(|(&k, &v)| (k, v)));
        tag(&mut hs, "full", full.len());
        for (slot, (u, st)) in full {
            (slot, u, sh(Some(st))).hash(&mut hs);
        }
        let mut standing: Vec<_> = self.standing.iter().collect();
        standing.sort_unstable_by_key(|e| *e.0);
        tag(&mut hs, "standing", standing.len());
        for (node, list) in standing {
            (node, list.len()).hash(&mut hs);
            for &(u, st) in list {
                (u, sh(Some(st))).hash(&mut hs);
            }
        }
        let mut relays: Vec<_> = self.relays.iter().collect();
        relays.sort_unstable_by_key(|e| *e.0);
        tag(&mut hs, "relays", relays.len());
        relays.hash(&mut hs);
        tag(&mut hs, "report_edges", self.report_edges.len());
        for (node, list) in &self.report_edges {
            (node, list.len()).hash(&mut hs);
            for &(o, tgt, st) in list {
                (o, tgt, sh(Some(st))).hash(&mut hs);
            }
        }
        tag(&mut hs, "report_sources", self.report_sources.len());
        for (node, list) in &self.report_sources {
            (node, list.len()).hash(&mut hs);
            for &(o, st) in list {
                (o, sh(Some(st))).hash(&mut hs);
            }
        }
        tag(&mut hs, "thrown_exit", 1);
        self.thrown_exit.hash(&mut hs);
        let mut thrown: Vec<(u64, Id)> = self
            .thrown_sites
            .iter()
            .map(|(&st, &u)| (step_h[st.0.get() as usize - 1], u))
            .collect();
        thrown.sort_unstable();
        tag(&mut hs, "thrown_sites", thrown.len());
        thrown.hash(&mut hs);
        tag(&mut hs, "functions", self.functions.len());
        for f in &self.functions {
            (
                f.origin,
                &f.fixed,
                f.rest,
                f.receiver,
                f.returns,
                f.thrown,
                f.result,
                f.generator,
            )
                .hash(&mut hs);
            (&f.return_exits, f.arguments, f.new_target).hash(&mut hs);
        }
        tag(&mut hs, "calls", self.calls.len());
        for c in &self.calls {
            (
                c.callee,
                c.instance,
                c.receiver,
                c.value,
                c.invoked,
                lib.location(&c.location),
            )
                .hash(&mut hs);
            c.arguments.len().hash(&mut hs);
            for a in &c.arguments {
                (a.value, a.spread).hash(&mut hs);
            }
        }
        let mut dispatched: Vec<_> = self.dispatched.iter().copied().collect();
        dispatched.sort_unstable();
        tag(&mut hs, "dispatched", dispatched.len());
        dispatched.hash(&mut hs);
        tag(&mut hs, "super_calls", self.super_calls.len());
        sorted(self.super_calls.iter().map(|(&k, &v)| (k, v))).hash(&mut hs);
        let mut captured: Vec<_> = self.captured.iter().copied().collect();
        captured.sort_unstable();
        tag(&mut hs, "captured", captured.len());
        captured.hash(&mut hs);
        let mut callbacks: Vec<_> = self.callback_calls.iter().copied().collect();
        callbacks.sort_unstable();
        tag(&mut hs, "callback_calls", callbacks.len());
        callbacks.hash(&mut hs);
        tag(&mut hs, "authored_calls", 1);
        self.authored_calls.hash(&mut hs);
        tag(&mut hs, "hubs", self.hubs.len());
        for (key, hub) in sorted(
            self.hubs
                .iter()
                .map(|(&k, h)| (k, (h.inbound, h.outbound, h.storage))),
        ) {
            (key, hub).hash(&mut hs);
        }
        tag(&mut hs, "escape_reasons", self.escape_reasons.len());
        sorted(self.escape_reasons.iter().map(|(&k, &v)| (k, v))).hash(&mut hs);
        tag(&mut hs, "callables", self.callables.len());
        self.callables.hash(&mut hs);
        tag(&mut hs, "constructors", self.constructors.len());
        self.constructors.hash(&mut hs);
        tag(&mut hs, "nullish_origins", self.nullish_origins.len());
        self.nullish_origins.hash(&mut hs);
        tag(&mut hs, "allocations", self.allocations.len());
        for (id, a) in sorted(self.allocations.iter().map(|(&k, &v)| (k, v))) {
            id.hash(&mut hs);
            std::mem::discriminant(&a).hash(&mut hs);
        }
        tag(&mut hs, "primitive_kinds", self.primitive_kinds.len());
        for (id, p) in sorted(self.primitive_kinds.iter().map(|(&k, &v)| (k, v))) {
            id.hash(&mut hs);
            std::mem::discriminant(&p).hash(&mut hs);
        }
        // Round 3: every other table that search's graph calls can reach.
        tag(&mut hs, "steps", step_h.len());
        step_h.hash(&mut hs);
        tag(&mut hs, "key_classes", self.key_classes.len());
        for (id, k) in sorted(self.key_classes.iter().map(|(&k, &v)| (k, v))) {
            id.hash(&mut hs);
            std::mem::discriminant(&k).hash(&mut hs);
        }
        let mut files: Vec<_> = self
            .handlers
            .files
            .iter()
            .map(|(file, list)| (lib.file(file).to_string(), list))
            .collect();
        files.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        tag(&mut hs, "handlers", files.len());
        for (file, list) in files {
            (file, list.len()).hash(&mut hs);
            for (position, handler) in list {
                (
                    position.line,
                    position.column,
                    handler.target,
                    handler.function,
                )
                    .hash(&mut hs);
            }
        }
        tag(&mut hs, "markers", self.markers.len());
        self.markers.hash(&mut hs);
        let mut messages: Vec<(Location, Vec<Option<&str>>)> = self
            .messages
            .iter()
            .map(|(place, texts)| {
                (
                    lib.location(&self.nodes.location_of(place)),
                    texts
                        .iter()
                        .map(|t| t.map(|t| self.nodes.text_of(t)))
                        .collect(),
                )
            })
            .collect();
        messages.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        tag(&mut hs, "messages", messages.len());
        messages.hash(&mut hs);
        let (nodes, edges, values, search) = (hn.finish(), he.finish(), hv.finish(), hs.finish());
        let mut ha = DefaultHasher::new();
        (nodes, edges, values, search).hash(&mut ha);
        Digest {
            all: ha.finish(),
            nodes,
            edges,
            values,
            search,
            counts: Counts {
                nodes: n,
                edges: self.edges.len(),
                entries,
                full: self.full.len(),
                steps: step_h.len(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Digest, Lib};
    use crate::project::semantic::value_flow::{facts::Facts, graph::Graph, solve};

    /// Solve the one-file project `text` as a value-flow request solves it,
    /// then return `change`'s digest of the solved graph.
    fn solved(text: &str, change: impl FnOnce(&mut Graph, &Lib) -> Digest + Send) -> Digest {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let directory = std::env::temp_dir().join(format!(
            "tsparse-solution-digest-{}-{nonce}",
            std::process::id()
        ));
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(
            directory.join("tsconfig.json"),
            r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022","module":"ESNext","strict":false},"files":["main.ts"]}"#,
        )
        .unwrap();
        std::fs::write(directory.join("main.ts"), text).unwrap();
        let project = crate::project::Project::load(&directory.join("tsconfig.json")).unwrap();
        let digest = crate::project::semantic::worker(&project, None, |parser, control| {
            let file = project
                .sources
                .ids()
                .find(|&file| project.bindings.reference_file_is_searched(file))
                .unwrap();
            let mut source = crate::project::semantic::Source::new(
                crate::project::semantic::CheckerInputs::from_project(&project, Some(&control)),
                parser,
            );
            let mut facts = Facts::collect(
                &project,
                &mut source,
                &control,
                (file, crate::Span { start: 0, end: 0 }),
                false,
            )?;
            solve::solve(&mut facts.graph, &control, &mut None)?;
            let lib = Lib::of(&project);
            // The project's `lib: ["esnext"]` loads ES5 among its default
            // libraries, by a display name that leaves the directory.
            assert!(
                lib.0
                    .iter()
                    .any(|(name, token)| name.starts_with("../") && token == "\0lib/lib.es5.d.ts"),
                "{:?}",
                lib.0
            );
            Ok(change(&mut facts.graph, &lib))
        })
        .unwrap();
        std::fs::remove_dir_all(&directory).unwrap();
        digest
    }

    /// A default library file's name hashes the same whichever checkout
    /// the build's library directory is in; another file's name is hashed
    /// exactly, and two library files still differ.
    #[test]
    fn library_files_hash_apart_from_their_checkout() {
        use super::{Lib, json};
        use std::hash::Hasher;
        let location = |file: &str| crate::references::Location {
            file: file.into(),
            start: crate::source::SourcePosition { line: 3, column: 4 },
            end: crate::source::SourcePosition { line: 3, column: 9 },
        };
        let hash = |lib: &Lib, file: &str| {
            let mut h = std::hash::DefaultHasher::new();
            json(
                &mut h,
                &(lib.location(&location(file)), location("src/main.ts")),
            );
            h.finish()
        };
        let libraries = |directory: &str| {
            Lib::named(
                ["lib.es5.d.ts", "lib.dom.d.ts"]
                    .into_iter()
                    .map(|file| format!("{directory}/{file}")),
            )
        };
        let (one, two) = (
            libraries("../../vendor/lib"),
            libraries("../a/b/vendor/lib"),
        );
        // A checkout path with a quote, which JSON escapes.
        let quoted = libraries(r#"../q"x\y/vendor/lib"#);
        assert_eq!(
            hash(&one, "../../vendor/lib/lib.es5.d.ts"),
            hash(&two, "../a/b/vendor/lib/lib.es5.d.ts")
        );
        assert_eq!(
            hash(&one, "../../vendor/lib/lib.es5.d.ts"),
            hash(&quoted, r#"../q"x\y/vendor/lib/lib.es5.d.ts"#)
        );
        assert_ne!(
            hash(&one, "../../vendor/lib/lib.es5.d.ts"),
            hash(&one, "../../vendor/lib/lib.dom.d.ts")
        );
        // Not a library file: hashed as written.
        assert_ne!(
            hash(&one, "../a/b/vendor/lib/lib.es5.d.ts"),
            hash(&two, "../a/b/vendor/lib/lib.es5.d.ts")
        );
        // A project file whose name looks like the token, or is the bare
        // file name, never hashes as the bundled file.
        for real in ["<lib>/lib.es5.d.ts", "lib/lib.es5.d.ts", "lib.es5.d.ts"] {
            assert_ne!(
                hash(&one, real),
                hash(&one, "../../vendor/lib/lib.es5.d.ts"),
                "{real}"
            );
        }
        assert_eq!(
            two.file("../a/b/vendor/lib/lib.es5.d.ts"),
            "\0lib/lib.es5.d.ts"
        );
        assert_eq!(two.file("src/main.ts"), "src/main.ts");
        assert_eq!(
            two.location(&location("../a/b/vendor/lib/lib.dom.d.ts")),
            location("\0lib/lib.dom.d.ts")
        );
        // A site's own, owner and key-class locations all take the name.
        let site = |file: &str| crate::value_flow::Site {
            kind: "field".into(),
            role: None,
            name: Some("x".into()),
            key: Some("x".into()),
            key_kind: None,
            key_class: Some(location(file)),
            owner: Some(crate::value_flow::Owner {
                kind: "object".into(),
                location: location(file),
            }),
            location: location(file),
        };
        let mapped = two.site(site("../a/b/vendor/lib/lib.dom.d.ts"));
        assert_eq!(mapped, site("\0lib/lib.dom.d.ts"));
    }

    /// With `libReplacement`, installed `@typescript/lib-*` packages are
    /// default libraries too, and two of them can each supply `index.d.ts`.
    /// Their names do not depend on the build, so they stay exact and
    /// apart; only the bundled files read from the build's library
    /// directory take `Lib::TOKEN` and their file name.
    #[test]
    fn replacement_libraries_keep_their_names() {
        let directory =
            std::env::temp_dir().join(format!("tsparse-digest-replacement-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        for package in ["lib-dom", "lib-scripthost"] {
            let root = directory.join("node_modules/@typescript").join(package);
            std::fs::create_dir_all(&root).unwrap();
            std::fs::write(
                root.join("package.json"),
                format!(r#"{{"name":"@typescript/{package}","types":"index.d.ts"}}"#),
            )
            .unwrap();
            std::fs::write(root.join("index.d.ts"), "interface Replaced {}\n").unwrap();
        }
        std::fs::write(
            directory.join("tsconfig.json"),
            r#"{"compilerOptions":{"lib":["es5","dom","scripthost"],"libReplacement":true},"files":["main.ts"]}"#,
        )
        .unwrap();
        std::fs::write(directory.join("main.ts"), "export const value = 1;\n").unwrap();
        let project = crate::project::Project::load(&directory.join("tsconfig.json")).unwrap();
        let lib = Lib::of(&project);
        std::fs::remove_dir_all(&directory).unwrap();
        let names: Vec<(&str, &str)> = project
            .sources
            .ids()
            .map(|file| {
                let display = project.sources.get(file).display.as_str();
                (display, lib.file(display))
            })
            .collect();
        for package in ["lib-dom", "lib-scripthost"] {
            let name = format!("node_modules/@typescript/{package}/index.d.ts");
            assert!(names.contains(&(name.as_str(), name.as_str())), "{names:?}");
        }
        assert!(
            names
                .iter()
                .any(|&(name, token)| name.ends_with("/lib.es5.d.ts")
                    && token == "\0lib/lib.es5.d.ts"),
            "{names:?}"
        );
        assert!(
            !names.iter().any(|&(_, token)| token == "\0lib/index.d.ts"),
            "{names:?}"
        );
    }

    const PROGRAM: &str = "export {};
function id(x) { return x; }
const a = { tag: 1 };
const c = { tag: 2 };
const b = id(a);
";

    /// The same program solved twice gives the same digest; the program
    /// with one value changed, `b` receiving `c` instead of `a`, gives
    /// another; and one value added to one slot of a solved graph changes
    /// the values component, and so the whole digest, and nothing else.
    #[test]
    fn the_digest_tells_solutions_apart() {
        let digest = |graph: &mut Graph, lib: &Lib| graph.digest(lib);
        let first = solved(PROGRAM, digest);
        assert_eq!(first, solved(PROGRAM, digest));
        assert!(first.counts.entries > 0, "{first}");
        let other = solved(&PROGRAM.replace("id(a)", "id(c)"), digest);
        assert_ne!(first.all, other.all, "{first}\n{other}");
        assert_ne!(first.values, other.values, "{first}\n{other}");
        let added = solved(PROGRAM, |graph, lib| {
            let (slot, origin) = (0..graph.values.len())
                .find_map(|slot| {
                    (0..graph.nodes.len())
                        .find(|&origin| !graph.values[slot].iter().any(|value| value == origin))
                        .map(|origin| (slot, origin))
                })
                .unwrap();
            assert!(graph.values[slot].insert(origin));
            graph.digest(lib)
        });
        assert_ne!(first.all, added.all, "{first}\n{added}");
        assert_ne!(first.values, added.values);
        assert_eq!(
            (first.nodes, first.edges, first.search),
            (added.nodes, added.edges, added.search)
        );
        assert_eq!(added.counts.entries, first.counts.entries + 1);
    }
}

//! Value-flow requests whose files are parsed ahead (`Source::parse_ahead`)
//! give the answer, or the failure, of requests that parse every file
//! themselves, however the workers are scheduled, and the worker threads
//! have ended when the request returns.

use crate::analysis::ahead::tests::{Observer, lookahead};
use crate::analysis::{AnalysisError, InputError, InputErrorKind, SemanticErrorKind};
use crate::project::Project;
use crate::project::sources::{FileId, SourceFile, Sources};
use crate::source::SourcePosition;
use crate::types::TypeQuery;
use crate::value_flow::{Direction, ValueFlowAnswer, ValueFlowRequest};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// What a test does to the requests on its project, whose files all lie in
/// `directory`, and what it sees of them.
struct Hooks {
    directory: PathBuf,
    observer: Arc<Observer>,
    /// Files whose syntax cannot be built, wherever it is built.
    failing: Vec<PathBuf>,
    /// Files whose syntax the request built itself during a pass, in order.
    built: Arc<Mutex<Vec<PathBuf>>>,
    /// Files whose build panics on a parse-ahead worker only.
    worker_panics: Vec<PathBuf>,
    /// Files the request built after a worker panicked on them.
    recovered: Arc<Mutex<Vec<PathBuf>>>,
}

static HOOKS: Mutex<Vec<Hooks>> = Mutex::new(Vec::new());

fn hooks() -> std::sync::MutexGuard<'static, Vec<Hooks>> {
    HOOKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The observer of a pass over `files`, when a test installed one for them.
pub(super) fn observer(sources: &Sources, files: &[FileId]) -> Option<Arc<Observer>> {
    let first = &sources.get(*files.first()?).path;
    hooks()
        .iter()
        .find(|hooks| first.starts_with(&hooks.directory))
        .map(|hooks| Arc::clone(&hooks.observer))
}

/// A test's stand-in for a file that cannot be parsed again in a request,
/// as `Syntax` names it: loading parsed it, so its own text cannot fail.
pub(super) fn injected_failure(input: &SourceFile) -> Result<(), AnalysisError> {
    if hooks()
        .iter()
        .any(|hooks| hooks.failing.contains(&input.path))
    {
        return Err(InputError {
            kind: InputErrorKind::Syntax,
            message: "injected parse failure".into(),
            path: Some(input.path.clone()),
            position: Some(SourcePosition { line: 1, column: 1 }),
        }
        .into());
    }
    Ok(())
}

/// A test's stand-in for a fault in code only workers run: building one of
/// the chosen files panics on a parse-ahead worker, and only there.
pub(super) fn injected_worker_panic(input: &SourceFile) {
    let on_worker = std::thread::current().name() == Some("tsparse-ahead");
    if on_worker
        && hooks()
            .iter()
            .any(|hooks| hooks.worker_panics.contains(&input.path))
    {
        panic!("injected worker panic");
    }
}

/// Record that the request built `input` after a worker panicked on it.
pub(super) fn recovered_from_worker_panic(input: &SourceFile) {
    for hooks in hooks().iter() {
        if input.path.starts_with(&hooks.directory) {
            hooks.recovered.lock().unwrap().push(input.path.clone());
        }
    }
}

/// Record that the request builds `input`'s syntax itself during a pass
/// parsing ahead.
pub(super) fn built_by_request(input: &SourceFile) {
    for hooks in hooks().iter() {
        if input.path.starts_with(&hooks.directory) {
            hooks.built.lock().unwrap().push(input.path.clone());
        }
    }
}

const FILES: usize = 24;

/// Extra content for some of a fixture's files.
#[derive(Default, Clone, Copy)]
struct Shape {
    /// A file that also nests this many parentheses.
    deep: Option<(usize, usize)>,
    /// A file that also declares this many constants.
    large: Option<(usize, usize)>,
    /// A JSON module that file 10 imports, which sorts just before it.
    json: bool,
    /// Each file passes the selected value on (`carry`), and its lines end
    /// with one of `BREAKS`, by file index; every
    /// sixth file starts with a byte order mark, every file holds a
    /// non-ASCII and a two-unit character, and odd files end without a
    /// final break.
    breaks: bool,
}

/// The line breaks a `breaks` fixture uses, one per file in turn.
const BREAKS: [&str; 5] = ["\n", "\r\n", "\r", "\u{2028}", "\u{2029}"];

/// A project of `FILES` files, each passing the previous file's value on.
struct Fixture {
    directory: PathBuf,
    project: Project,
    /// Pass indices whose build panics on a parse-ahead worker only.
    worker_panics: Vec<usize>,
    /// Files the last request built after a worker panicked on them.
    recovered: Mutex<Vec<PathBuf>>,
}

/// One request's outcome and what its test saw.
struct Run {
    result: Result<ValueFlowAnswer, AnalysisError>,
    observer: Arc<Observer>,
    built: Vec<PathBuf>,
}

impl Fixture {
    fn new(name: &str, shape: Shape) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let directory = std::env::temp_dir().join(format!(
            "tsparse-parse-ahead-{name}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&directory).unwrap();
        let mut names = Vec::new();
        for index in 0..FILES {
            let mut text = if index == 0 {
                "export const seed0 = { id: 1 };\n".to_owned()
            } else {
                let previous = index - 1;
                format!(
                    "import {{ seed{previous} }} from \"./f{previous:02}\";\n\
                     export const seed{index} = {{ next: seed{previous} }};\n\
                     export function use{index}(x: unknown) {{ return x; }}\n\
                     use{index}(seed{index}.next);\n"
                )
            };
            if let Some((file, depth)) = shape.deep
                && file == index
            {
                text.push_str(&format!(
                    "export const deep = {}1{};\n",
                    "(".repeat(depth),
                    ")".repeat(depth)
                ));
            }
            if let Some((file, count)) = shape.large
                && file == index
            {
                for constant in 0..count {
                    text.push_str(&format!("const large{constant} = {constant};\n"));
                }
            }
            if shape.json && index == 10 {
                text.push_str("import * as data from \"./f10.json\";\nuse10(data);\n");
            }
            if shape.breaks {
                // The selected value passes through every file.
                text.push_str(&if index == 0 {
                    "export const carry0 = seed0;\n".to_owned()
                } else {
                    let previous = index - 1;
                    format!(
                        "import {{ carry{previous} }} from \"./f{previous:02}\";\n\
                         export const carry{index} = carry{previous};\n"
                    )
                });
                text.push_str(&format!(
                    "export const wide{index} = {{ text: \"\u{e9}\u{1d4b3}\", value: seed{index} }};\n"
                ));
                if index % 2 == 1 {
                    text.pop();
                }
                text = text.replace('\n', BREAKS[index % BREAKS.len()]);
                if index % 6 == 5 {
                    text.insert(0, '\u{feff}');
                }
            }
            let name = format!("f{index:02}.ts");
            std::fs::write(directory.join(&name), text).unwrap();
            names.push(format!("\"{name}\""));
        }
        let mut options = String::from(
            "\"noLib\":true,\"target\":\"ESNext\",\"module\":\"ESNext\",\"strict\":true",
        );
        if shape.json {
            std::fs::write(directory.join("f10.json"), "{\"value\": 1}\n").unwrap();
            names.push("\"f10.json\"".into());
            options.push_str(",\"resolveJsonModule\":true");
        }
        std::fs::write(
            directory.join("tsconfig.json"),
            format!(
                "{{\"compilerOptions\":{{{options}}},\"files\":[{}]}}",
                names.join(",")
            ),
        )
        .unwrap();
        let project = Project::load(&directory.join("tsconfig.json")).unwrap();
        let directory = project
            .sources
            .get(project.sources.ids().next().unwrap())
            .path
            .parent()
            .unwrap()
            .to_path_buf();
        Self {
            directory,
            project,
            worker_panics: Vec::new(),
            recovered: Mutex::new(Vec::new()),
        }
    }

    fn path(&self, index: usize) -> PathBuf {
        self.directory.join(format!("f{index:02}.ts"))
    }

    fn request(&self) -> ValueFlowRequest {
        ValueFlowRequest {
            query: TypeQuery::At {
                file: self.path(0),
                position: SourcePosition {
                    line: 1,
                    column: 14,
                },
            },
            direction: Direction::Sinks,
            returns: false,
        }
    }

    /// Run `work` on the semantic worker, with this test's hooks installed:
    /// `workers` workers, `before` running on a worker before it parses the
    /// pass's file at that index, and the files `failing` unparsable.
    fn with_hooks<T: Send>(
        &self,
        workers: usize,
        before: impl Fn(usize, &Observer) + Send + Sync + 'static,
        failing: &[usize],
        limits: crate::resources::Limits,
        superseded: Option<Arc<AtomicBool>>,
        work: impl FnOnce(
            &crate::analysis::Parser,
            crate::resources::Control,
        ) -> Result<T, AnalysisError>
        + Send,
    ) -> (Result<T, AnalysisError>, Arc<Observer>, Vec<PathBuf>) {
        // With workers, the request waits for them to start each file, so
        // every file is a worker's and the tests' delays always apply.
        let observer = Arc::new(if workers > 0 {
            Observer::patient(workers, before)
        } else {
            Observer::new(workers, before)
        });
        let built = Arc::new(Mutex::new(Vec::new()));
        let recovered = Arc::new(Mutex::new(Vec::new()));
        let installed = Installed(self.directory.clone());
        hooks().push(Hooks {
            directory: self.directory.clone(),
            observer: Arc::clone(&observer),
            failing: failing.iter().map(|&index| self.path(index)).collect(),
            built: Arc::clone(&built),
            worker_panics: self
                .worker_panics
                .iter()
                .map(|&index| self.path(index))
                .collect(),
            recovered: Arc::clone(&recovered),
        });
        let result = super::super::worker_until(&self.project, limits, superseded, work);
        drop(installed);
        *self.recovered.lock().unwrap() = recovered.lock().unwrap().clone();
        let built = built.lock().unwrap().clone();
        (result, observer, built)
    }

    /// The value-flow request on `workers` workers (`with_hooks`).
    fn run(
        &self,
        workers: usize,
        before: impl Fn(usize, &Observer) + Send + Sync + 'static,
        failing: &[usize],
        limits: crate::resources::Limits,
        superseded: Option<Arc<AtomicBool>>,
    ) -> Run {
        let request = self.request();
        let (result, observer, built) = self.with_hooks(
            workers,
            before,
            failing,
            limits,
            superseded,
            |parser, control| {
                let mut source = super::Source::new(
                    super::super::CheckerInputs::from_project(&self.project, Some(&control)),
                    parser,
                );
                super::super::value_flow::search(
                    &self.project,
                    request,
                    &mut source,
                    &control,
                    &mut None,
                )
            },
        );
        Run {
            result,
            observer,
            built,
        }
    }

    fn plain(&self) -> Result<ValueFlowAnswer, AnalysisError> {
        self.run(0, |_, _| {}, &[], Default::default(), None).result
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

struct Installed(PathBuf);

impl Drop for Installed {
    fn drop(&mut self) {
        hooks().retain(|hooks| hooks.directory != self.0);
    }
}

/// The answer's exact bytes, or the failure.
fn bytes(result: &Result<ValueFlowAnswer, AnalysisError>) -> String {
    match result {
        Ok(answer) => serde_json::to_string(answer).unwrap(),
        Err(error) => format!("{error:?}"),
    }
}

fn slow_first(index: usize, _: &Observer) {
    if index == 0 {
        std::thread::sleep(Duration::from_millis(300));
    }
}

fn running(observer: &Observer) -> usize {
    observer.running.load(Ordering::SeqCst)
}

/// A slow first file finishes after the files behind it; the request still
/// takes each file's own syntax in its order, so the answer is the one a
/// request that parses every file itself gives, and every tree is a
/// worker's.
#[test]
fn files_parsed_ahead_give_the_same_answer_whatever_the_workers_timing() {
    let fixture = Fixture::new("order", Shape::default());
    let plain = fixture.plain();
    assert!(
        matches!(&plain, Ok(ValueFlowAnswer::Selected(_))),
        "{plain:?}"
    );
    for workers in [1, 3] {
        let run = fixture.run(workers, slow_first, &[], Default::default(), None);
        assert_eq!(bytes(&run.result), bytes(&plain), "{workers} workers");
        assert_eq!(run.observer.spawned.load(Ordering::SeqCst), workers);
        let order = run.observer.order.lock().unwrap().clone();
        assert_eq!(order.len(), FILES);
        assert_eq!(order[0], 0);
        assert!(run.built.is_empty(), "the request built {:?}", run.built);
        assert_eq!(running(&run.observer), 0, "worker threads ended");
    }
}

/// A JSON module, whose syntax the pass never captures, between two files
/// leaves every later file's tree to the workers.
#[test]
fn a_json_module_in_the_pass_leaves_later_files_to_the_workers() {
    let fixture = Fixture::new(
        "json",
        Shape {
            json: true,
            ..Shape::default()
        },
    );
    let plain = fixture.plain();
    assert!(
        matches!(&plain, Ok(ValueFlowAnswer::Selected(_))),
        "{plain:?}"
    );
    let run = fixture.run(2, |_, _| {}, &[], Default::default(), None);
    assert_eq!(bytes(&run.result), bytes(&plain));
    assert_eq!(run.observer.order.lock().unwrap().len(), FILES);
    assert!(run.built.is_empty(), "the request built {:?}", run.built);
}

/// Workers never start more than `LOOKAHEAD` files past the request's,
/// also while the request waits for a slow file.
#[test]
fn workers_parse_at_most_the_lookahead_past_the_request() {
    let fixture = Fixture::new("lookahead", Shape::default());
    let run = fixture.run(3, slow_first, &[], Default::default(), None);
    assert!(FILES > lookahead() + 1);
    assert_eq!(run.observer.most_ahead(), lookahead());
}

/// A file whose syntax cannot be built fails the request with that file's
/// failure, as when the request parses every file itself, also when a
/// later unparsable file was finished first. The request takes the
/// worker's failure as it is rather than parsing the file again, and the
/// worker threads have ended when it returns.
#[test]
fn a_parse_failure_names_its_own_file_however_the_workers_finish() {
    let fixture = Fixture::new("failure", Shape::default());
    let plain = fixture.run(0, |_, _| {}, &[3, 5], Default::default(), None);
    match &plain.result {
        Err(AnalysisError::Input(error)) => {
            assert_eq!(error.kind, InputErrorKind::Syntax);
            assert_eq!(error.path.as_deref(), Some(fixture.path(3).as_path()));
        }
        other => panic!("{other:?}"),
    }
    assert!(plain.built.contains(&fixture.path(3)));
    // The pass's index of file 3 is 3: the selected file, f00, is in it.
    // File 3's work starts only once a worker has finished file 5.
    let after_five = |index, observer: &Observer| {
        if index == 3 {
            observer.wait_finished(5);
        }
    };
    let Run {
        result,
        observer,
        built,
    } = fixture.run(3, after_five, &[3, 5], Default::default(), None);
    assert_eq!(bytes(&result), bytes(&plain.result));
    let finished = observer.finished.lock().unwrap().clone();
    let position = |item| finished.iter().position(|&(index, _)| index == item);
    assert!(
        position(5) < position(3),
        "file 5 finished first: {finished:?}"
    );
    assert!(
        !built.contains(&fixture.path(3)),
        "the request parsed file 3 again: {built:?}"
    );
    assert_eq!(running(&observer), 0, "worker threads ended");
}

/// How long a worker took to build the pass's file at `index`.
fn worker_time(run: &Run, index: usize) -> Duration {
    run.observer
        .finished
        .lock()
        .unwrap()
        .iter()
        .find(|&&(item, _)| item == index)
        .map(|&(_, took)| took)
        .expect("a worker built the file")
}

/// The checks a worker made building the file at `index`.
fn worker_checks(run: &Run, index: usize) -> crate::resources::watch::Counted {
    run.observer.checks(index).expect("a worker built the file")
}

/// A fixture whose file `large` holds enough constants that a worker takes
/// at least `floor` to build it, doubled until it does, whatever the
/// machine's speed; with that time.
fn large_fixture(name: &str, large: usize, floor: Duration) -> (Fixture, Duration) {
    let mut constants = 50_000;
    loop {
        let fixture = Fixture::new(
            name,
            Shape {
                large: Some((large, constants)),
                ..Shape::default()
            },
        );
        let whole = fixture.run(2, |_, _| {}, &[], Default::default(), None);
        assert!(whole.result.is_ok(), "{:?}", whole.result);
        let full = worker_time(&whole, large);
        if full >= floor {
            return (fixture, full);
        }
        assert!(constants < 3_200_000, "{constants} constants took {full:?}");
        constants *= 2;
    }
}

/// A request superseded while it waits for a worker parsing a large file
/// stops that parse at its next poll, as the request's own parse would,
/// and fails as a superseded request does; its worker threads have ended.
#[test]
fn a_superseded_request_stops_its_workers_mid_parse() {
    let large = 3;
    let (fixture, full) = large_fixture("superseded", large, Duration::from_millis(400));
    let stopped = Arc::new(AtomicBool::new(true));
    let plain = fixture
        .run(
            0,
            |_, _| {},
            &[],
            Default::default(),
            Some(Arc::clone(&stopped)),
        )
        .result;
    assert!(
        matches!(&plain, Err(AnalysisError::Semantic(error)) if error.kind == SemanticErrorKind::Internal),
        "{plain:?}"
    );
    let superseded = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&superseded);
    let run = fixture.run(
        2,
        move |index, _: &Observer| {
            if index == large {
                // Superseded once the parse is under way, while the request
                // waits for this file.
                let flag = Arc::clone(&flag);
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(20));
                    flag.store(true, Ordering::SeqCst);
                });
            }
        },
        &[],
        Default::default(),
        Some(superseded),
    );
    assert_eq!(bytes(&run.result), bytes(&plain));
    let stopped = worker_time(&run, large);
    assert!(
        stopped * 4 < full,
        "the stopped parse took {stopped:?} of {full:?}"
    );
    assert_eq!(running(&run.observer), 0, "worker threads ended");
}

/// An earlier file's failure, met while a worker is anywhere in building a
/// large later file (parsing it or building its tables), is the request's
/// failure, as without workers: the worker stops at its next check rather
/// than finishing the file, so the threads end, untaken results are
/// dropped within a tenth of that file's build, and nothing the later file
/// does is delivered. Progress is counted in checks (`resources::watch`),
/// not time, so neither the processor's speed nor scheduling moves the
/// point the failure arrives at: the worker holds at a share of a whole
/// build's checks until the request has returned its failure
/// (`Observer::consumed`, set before any of the shutdown), and the failure
/// is delivered only once the worker holds there. From then on, however
/// long the shutdown takes to tell it, the worker makes only the check that
/// stops it and the few that see the stop again on the way out (the lexer's
/// `scan_work`, then `next_controlled`), under a thousandth of a whole
/// build's. That count alone can still rise with scheduling: a consumer
/// preempted between `consumed` and `done` for about a millisecond would
/// let the waking worker pass the bound.
#[test]
fn an_earlier_failure_stops_a_worker_building_a_large_later_file() {
    let (failing, large) = (2, 3);
    let (fixture, full) = large_fixture("shutdown", large, Duration::from_millis(400));
    let whole = fixture.run(2, |_, _| {}, &[], Default::default(), None);
    assert!(whole.result.is_ok(), "{:?}", whole.result);
    let build = worker_checks(&whole, large);
    assert_eq!(build.late, 0, "the consumer returned after the whole build");
    assert!(
        build.all >= 1_000_000,
        "a full build makes {build:?} checks"
    );
    let plain = fixture
        .run(0, |_, _| {}, &[failing], Default::default(), None)
        .result;
    match &plain {
        Err(AnalysisError::Input(error)) => {
            assert_eq!(error.path.as_deref(), Some(fixture.path(failing).as_path()));
        }
        other => panic!("{other:?}"),
    }
    for share in [10, 40, 70, 90] {
        let reached = build.all * share / 100;
        let run = fixture.run(
            2,
            move |index, observer: &Observer| {
                if index == large {
                    // The worker on file 3 holds at its `reached`th check
                    // until the request has returned file 2's failure.
                    crate::resources::watch::pause(reached);
                }
                if index == failing {
                    observer.wait_checks(large, reached);
                }
            },
            &[failing],
            Default::default(),
            None,
        );
        assert_eq!(bytes(&run.result), bytes(&plain), "{share}%");
        let stopped = worker_checks(&run, large);
        assert!(
            stopped.all >= reached && stopped.all < build.all,
            "{share}%: the worker made {stopped:?} checks on the large file, \
             against {build:?} for a whole build"
        );
        assert!(
            stopped.late >= 1 && stopped.late * 1_000 < build.all,
            "{share}%: the worker made {stopped:?} checks on the large file, \
             against {build:?} for a whole build"
        );
        let released = run.observer.released.lock().unwrap().expect("released");
        assert!(
            released * 10 < full,
            "{share}%: untaken results took {released:?} to drop"
        );
        assert_eq!(running(&run.observer), 0, "worker threads ended");
        eprintln!("{share}%: checks {stopped:?} of {build:?}, released {released:?}");
    }
}

/// Under a recursion limit just under, at and over what a deeply nested
/// file needs, a request whose files are parsed ahead succeeds or fails as
/// one that parses them itself: workers parse under the request's limits
/// from the request's depth, and the request takes a worker's depth stop
/// as its own rather than parsing the file again.
#[test]
fn the_depth_limit_holds_for_files_parsed_ahead() {
    let limits = |depth| crate::resources::Limits { depth: Some(depth) };
    // The least limit under which a request without workers succeeds.
    let needed = |fixture: &Fixture| {
        let (mut fails, mut fits) = (0, 4096);
        assert!(
            fixture
                .run(0, |_, _| {}, &[], limits(fits), None)
                .result
                .is_ok()
        );
        while fits - fails > 1 {
            let middle = (fails + fits) / 2;
            if fixture
                .run(0, |_, _| {}, &[], limits(middle), None)
                .result
                .is_ok()
            {
                fits = middle;
            } else {
                fails = middle;
            }
        }
        fits
    };
    let shallow = needed(&Fixture::new("shallow", Shape::default()));
    let fixture = Fixture::new(
        "depth",
        Shape {
            deep: Some((5, 40)),
            ..Shape::default()
        },
    );
    let plain = |depth| fixture.run(0, |_, _| {}, &[], limits(depth), None).result;
    let needed = needed(&fixture);
    assert!(
        needed > shallow + 40,
        "the nested file decides the limit: {needed} against {shallow}"
    );
    assert!(
        matches!(plain(needed - 1), Err(AnalysisError::Semantic(error)) if error.kind == SemanticErrorKind::SemanticDepthLimit)
    );
    for depth in [needed - 1, needed, needed + 1] {
        let run = fixture.run(3, slow_first, &[], limits(depth), None);
        assert_eq!(bytes(&run.result), bytes(&plain(depth)), "limit {depth}");
        assert!(run.observer.order.lock().unwrap().contains(&5));
        assert!(
            run.built.is_empty(),
            "limit {depth}: the request built {:?}",
            run.built
        );
    }
}

/// A tree built ahead at the request's depth is the request's only at that
/// depth: the pass's next file captured from deeper in the request is
/// built again there, and the next one, at the pass's depth, is the
/// worker's.
#[test]
fn a_tree_built_at_another_depth_is_built_again() {
    let fixture = Fixture::new("fits", Shape::default());
    let project = &fixture.project;
    let (result, _, built) = fixture.with_hooks(
        2,
        |_, _| {},
        &[],
        Default::default(),
        None,
        |parser, control| {
            let mut source = super::Source::new(
                super::super::CheckerInputs::from_project(project, Some(&control)),
                parser,
            );
            let files: Vec<FileId> = project.sources.ids().take(3).collect();
            source.parse_ahead(files.clone(), |source| {
                {
                    let _deeper = control.enter().unwrap();
                    source.captured_syntax(files[0])?;
                }
                source.captured_syntax(files[1])?;
                source.captured_syntax(files[2])?;
                Ok(files)
            })
        },
    );
    let files = result.unwrap();
    assert_eq!(built, vec![project.sources.get(files[0]).path.clone()]);
}

/// V7i: a tree a worker built ahead of the pass carries its final nodes'
/// token positions, and they are the positions the request computes for
/// the same file built on its own thread, which has no table, for every
/// final node: in files whose lines end with LF, CRLF, CR, U+2028 or
/// U+2029, that start with a byte order mark, that hold non-ASCII and
/// two-unit characters, and at each file's last position, with and
/// without a final break.
#[test]
fn a_tree_built_ahead_carries_the_token_positions_the_request_computes() {
    let fixture = Fixture::new(
        "positions",
        Shape {
            breaks: true,
            ..Shape::default()
        },
    );
    // The files hold what the test names, as written on disk.
    let written: Vec<Vec<u8>> = (0..FILES)
        .map(|index| std::fs::read(fixture.path(index)).unwrap())
        .collect();
    let holds = |needle: &str| {
        written
            .iter()
            .filter(|text| text.windows(needle.len()).any(|w| w == needle.as_bytes()))
            .count()
    };
    assert!(holds("\r\n") > 0 && holds("\u{2028}") > 0 && holds("\u{2029}") > 0);
    assert!(
        written
            .iter()
            .any(|text| text.contains(&b'\r') && !text.windows(2).any(|w| w == b"\r\n"))
    );
    assert!(
        written
            .iter()
            .filter(|text| text.starts_with("\u{feff}".as_bytes()))
            .count()
            >= 3
    );
    assert_eq!(holds("\u{1d4b3}"), FILES);
    let project = &fixture.project;
    type Read = Vec<(bool, Vec<(SourcePosition, SourcePosition)>)>;
    let (result, _, built) = fixture.with_hooks(
        2,
        |_, _| {},
        &[],
        Default::default(),
        None,
        |parser, control| {
            let mut source = super::Source::new(
                super::super::CheckerInputs::from_project(project, Some(&control)),
                parser,
            );
            let files: Vec<FileId> = project.sources.ids().collect();
            let read = |source: &mut super::Source<'_, '_>, file| {
                let text = &*project.sources.get(file).text;
                let (ast, _, positions) = source.positioned_syntax(file)?;
                let all: Vec<_> = ast.walk().map(|id| positions.of(id)).collect();
                // Each read equals the owner's positions of the token span,
                // and the file's last position is some node's end.
                for id in ast.walk() {
                    let span = ast.token_span(id);
                    assert_eq!(
                        positions.of(id),
                        (text.position(span.start), text.position(span.end))
                    );
                }
                let last = text.position(text.as_str().len());
                assert!(
                    all.iter().any(|&(_, end)| end == last),
                    "the last position {last:?}"
                );
                Ok::<_, AnalysisError>((positions.has_table(), all))
            };
            let ahead = source.parse_ahead(files.clone(), |source| {
                let mut ahead: Read = Vec::new();
                for &file in &files {
                    ahead.push(read(source, file)?);
                    source.release_syntax(file);
                }
                Ok::<_, AnalysisError>(ahead)
            })?;
            let mut own: Read = Vec::new();
            for &file in &files {
                own.push(read(&mut source, file)?);
            }
            Ok((ahead, own))
        },
    );
    let (ahead, own) = result.unwrap();
    assert!(built.is_empty(), "every file of the pass was a worker's");
    assert_eq!(ahead.len(), FILES);
    for ((ahead_table, ahead), (own_table, own)) in ahead.into_iter().zip(own) {
        assert!(ahead_table && !own_table);
        assert!(!ahead.is_empty());
        assert_eq!(ahead, own);
    }
}

/// V7i: on files with every kind of line break, a byte order mark and
/// two-unit characters, the answer from trees built ahead with their token
/// positions is the answer a request that builds every tree itself gives.
#[test]
fn files_with_every_line_break_give_the_same_answer_built_ahead() {
    let fixture = Fixture::new(
        "breaks",
        Shape {
            breaks: true,
            ..Shape::default()
        },
    );
    let plain = fixture.plain();
    assert!(
        matches!(&plain, Ok(ValueFlowAnswer::Selected(_))),
        "{plain:?}"
    );
    for workers in [1, 2] {
        let run = fixture.run(workers, |_, _| {}, &[], Default::default(), None);
        assert_eq!(bytes(&run.result), bytes(&plain), "{workers} workers");
        assert!(run.built.is_empty(), "the request built {:?}", run.built);
    }
    // The answer reaches every file, and so files of each break.
    let text = bytes(&plain);
    for index in 0..FILES {
        assert!(
            text.contains(&format!("f{index:02}.ts")),
            "f{index:02}.ts in {text}"
        );
    }
}

/// A fault in code only workers run, a panic while a worker builds file 4,
/// changes nothing: the request builds the file itself and gives the answer
/// a request without workers gives, and the test records the recovery. The
/// panic hook does not report the worker's panic.
#[test]
fn a_panic_only_a_worker_meets_leaves_the_answer_unchanged() {
    let mut fixture = Fixture::new("worker-panic", Shape::default());
    let plain = fixture.plain();
    assert!(
        matches!(&plain, Ok(ValueFlowAnswer::Selected(_))),
        "{plain:?}"
    );
    fixture.worker_panics = vec![4];
    let quieted = crate::analysis::ahead::tests::quieted();
    let run = fixture.run(2, |_, _| {}, &[], Default::default(), None);
    assert_eq!(bytes(&run.result), bytes(&plain));
    assert_eq!(
        run.built,
        vec![fixture.path(4)],
        "the request built file 4 itself"
    );
    assert_eq!(*fixture.recovered.lock().unwrap(), vec![fixture.path(4)]);
    assert!(crate::analysis::ahead::tests::quieted() > quieted);
}

/// A request gives back its allocator's free memory once, after fact
/// collection and before it starts solving, and not when it fails before
/// then
/// (`crate::allocator`). The answer is the one a request on no workers
/// gives.
#[test]
fn a_request_gives_back_free_memory_between_collecting_facts_and_solving() {
    use crate::allocator::tests::{releases, releases_at_solving};
    let fixture = Fixture::new("release", Shape::default());
    // The request's outcome, its releases, and its releases when it started
    // solving, if it did.
    let released = |failing: &[usize]| {
        let request = fixture.request();
        let (result, observer, _) = fixture.with_hooks(
            2,
            |_, _| {},
            failing,
            Default::default(),
            None,
            |parser, control| {
                let mut source = super::Source::new(
                    super::super::CheckerInputs::from_project(&fixture.project, Some(&control)),
                    parser,
                );
                let before = releases();
                let _ = releases_at_solving();
                let result = super::super::value_flow::search(
                    &fixture.project,
                    request,
                    &mut source,
                    &control,
                    &mut None,
                );
                let at_solving = releases_at_solving().map(|count| count - before);
                Ok((result, releases() - before, at_solving))
            },
        );
        assert_eq!(running(&observer), 0, "worker threads ended");
        result.unwrap()
    };
    let (answer, count, at_solving) = released(&[]);
    assert_eq!(bytes(&answer), bytes(&fixture.plain()));
    assert!(
        matches!(&answer, Ok(ValueFlowAnswer::Selected(_))),
        "{answer:?}"
    );
    assert_eq!(count, 1, "released once");
    assert_eq!(at_solving, Some(1), "released before solving started");
    let (failed, count, at_solving) = released(&[3]);
    assert!(
        matches!(&failed, Err(AnalysisError::Input(error)) if error.kind == InputErrorKind::Syntax),
        "{failed:?}"
    );
    assert_eq!(
        at_solving, None,
        "a request failing in fact collection never solves"
    );
    assert_eq!(
        count, 0,
        "a request failing in fact collection releases nothing"
    );
}

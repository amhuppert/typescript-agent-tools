//! Work on a known sequence of items on parsing threads ahead of the one
//! thread that consumes the results, in the sequence's order. The consumer
//! alone decides what a result means: it takes each item's result when it
//! reaches the item, exactly where it would have done the work itself, and
//! does the work itself for an item no worker has started or whose work
//! panicked. A worker's panic prints nothing (`quiet_worker_panics`): the
//! consumer meets it, and prints it, only if it reaches that item. So the
//! outcome never depends on how many workers there are or on how they are
//! scheduled; only the time to reach it does.
//!
//! This module is the one owner of how many workers a request runs beside
//! its consumer (`WORKERS`, through `super::parsing_workers`) and how far
//! ahead of the consumer they work (`LOOKAHEAD`). Loading has its own
//! maximum for its captures (`project::program::capture`), whose inputs are
//! found as it goes.

use super::Parser;
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};

/// Worker threads beside the consumer. Value flow parses a file again in
/// about a quarter of the time it takes to collect the file's facts
/// (`docs/value-flow-fact-time-evidence.md`), so two workers keep ahead of
/// it with room for a slow file.
const WORKERS: usize = 2;

/// How many items past the one the consumer is on workers may have started
/// and not handed over. It bounds the results held at once, whatever the
/// size of the sequence: a result is a parsed file, and a file's syntax is
/// what the consumer would hold for it anyway.
const LOOKAHEAD: usize = 8;

/// Results of `items`, worked on ahead of their consumer.
pub(crate) struct Ahead<I, T> {
    items: Vec<I>,
    workers: usize,
    state: Mutex<State<T>>,
    /// Workers wait for an item they may start.
    startable: Condvar,
    /// The consumer waits for a worker to finish the item it needs.
    finished: Condvar,
    /// Set once the consumer is done, also by a failure or a panic: work in
    /// progress may stop at its next check (`Ahead::run`'s `work`).
    done: Arc<AtomicBool>,
    #[cfg(test)]
    observer: Option<Arc<tests::Observer>>,
}

struct State<T> {
    /// The index of the next item the consumer takes.
    next: usize,
    /// The index of the next item to start: every item before it has been
    /// started by a worker or claimed by the consumer.
    started: usize,
    /// Results the consumer has not taken, by index; `None` for work that
    /// panicked, which the consumer then does itself.
    finished: HashMap<usize, Option<T>>,
    closed: bool,
}

impl<I: PartialEq + Send + Sync, T: Send> Ahead<I, T> {
    pub(crate) fn new(items: Vec<I>) -> Self {
        Self {
            items,
            workers: super::parsing_workers(WORKERS),
            state: Mutex::new(State {
                next: 0,
                started: 0,
                finished: HashMap::new(),
                closed: false,
            }),
            startable: Condvar::new(),
            finished: Condvar::new(),
            done: Arc::new(AtomicBool::new(false)),
            #[cfg(test)]
            observer: None,
        }
    }

    /// Run `consume` with these items worked on by `work` on up to
    /// `WORKERS` parsing threads beside it. `work` receives the flag that is
    /// set once `consume` returns or unwinds. When this returns, every worker
    /// thread has ended, its thread-local destructors included: each is
    /// joined, since the scope's own join waits only for the worker's
    /// function. A worker that cannot start leaves its share to the others
    /// and to the consumer, which works on any item no worker has started
    /// when it takes it.
    pub(crate) fn run<R>(
        self,
        work: impl Fn(&Parser, &I, &Arc<AtomicBool>) -> T + Sync,
        consume: impl FnOnce(&Arc<Self>) -> R,
    ) -> R {
        quiet_worker_panics();
        let ahead = Arc::new(self);
        #[cfg(test)]
        let observer = ahead.observer.clone();
        let value = std::thread::scope(|scope| {
            let work = &work;
            let mut workers = Vec::new();
            for _ in 0..ahead.workers.min(ahead.items.len()) {
                let worker = Arc::clone(&ahead);
                // A worker that cannot start changes no result (above).
                if let Ok(handle) =
                    super::spawn_parsing_thread(scope, "tsparse-ahead", move |parser| {
                        worker.work(parser, work);
                    })
                {
                    workers.push(handle);
                }
            }
            let consumed =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| consume(&ahead)));
            // The consumer's end, before any of the shutdown: a worker's
            // later checks are work done after it (`Observer::checks`),
            // however long the shutdown takes to tell the workers.
            #[cfg(test)]
            if let Some(observer) = &ahead.observer {
                observer.consumed.store(true, Ordering::Release);
            }
            #[cfg(test)]
            let closing = std::time::Instant::now();
            ahead.close();
            // A worker's own code never panics (`work` catches the work's
            // panics); one that did is resumed after the consumer's.
            let mut stopped = Ok(());
            for worker in workers {
                if let Err(panic) = worker.join()
                    && stopped.is_ok()
                {
                    stopped = Err(panic);
                }
            }
            #[cfg(test)]
            if let Some(observer) = &ahead.observer {
                *observer.closing.lock().unwrap() = Some(closing.elapsed());
            }
            let value = consumed.unwrap_or_else(|panic| std::panic::resume_unwind(panic));
            if let Err(panic) = stopped {
                std::panic::resume_unwind(panic);
            }
            value
        });
        // Results the consumer did not take, at most `LOOKAHEAD`, go here.
        #[cfg(test)]
        let released = std::time::Instant::now();
        drop(ahead);
        #[cfg(test)]
        if let Some(observer) = observer {
            *observer.released.lock().unwrap() = Some(released.elapsed());
        }
        value
    }

    /// What a worker did for `item` when it is the next item in the
    /// sequence, which it then passes, waiting if a worker is on it. Any
    /// other item is not taken and is the consumer's (`Taken::Yours`).
    pub(crate) fn take(&self, item: &I) -> Taken<T> {
        let mut state = self.lock();
        if self.items.get(state.next) != Some(item) {
            return Taken::Yours;
        }
        let index = state.next;
        state.next += 1;
        // The window moved: a worker may start one more item.
        self.startable.notify_one();
        loop {
            if let Some(result) = state.finished.remove(&index) {
                return result.map_or(Taken::Panicked, Taken::Worker);
            }
            #[cfg(test)]
            let patient = self
                .observer
                .as_ref()
                .is_some_and(|observer| observer.patient)
                && self.workers > 0;
            #[cfg(not(test))]
            let patient = false;
            if state.started == index && !patient {
                // No worker started it: the consumer claims it.
                state.started += 1;
                return Taken::Yours;
            }
            // A worker is on it, or (a test's schedule) will be.
            state = self
                .finished
                .wait(state)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    }

    fn work(&self, parser: &Parser, work: &(impl Fn(&Parser, &I, &Arc<AtomicBool>) -> T + Sync)) {
        #[cfg(test)]
        if let Some(observer) = &self.observer {
            tests::Observer::live(observer);
        }
        let mut state = self.lock();
        loop {
            if state.closed || state.started >= self.items.len() {
                return;
            }
            let index = state.started;
            if index >= state.next + LOOKAHEAD {
                state = self
                    .startable
                    .wait(state)
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                continue;
            }
            state.started += 1;
            #[cfg(test)]
            if let Some(observer) = &self.observer {
                observer.started(index, index + 1 - state.next);
            }
            drop(state);
            #[cfg(test)]
            let began = std::time::Instant::now();
            #[cfg(test)]
            if let Some(observer) = &self.observer {
                observer.watch(index);
            }
            // A panic belongs to the consumer, which does the work itself
            // when it takes the item, as if no worker had started it.
            let result = {
                let _quiet = Quiet::enter();
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    #[cfg(test)]
                    if let Some(observer) = &self.observer {
                        (observer.before)(index, observer);
                    }
                    work(parser, &self.items[index], &self.done)
                }))
                .ok()
            };
            #[cfg(test)]
            if let Some(observer) = &self.observer {
                observer
                    .finished
                    .lock()
                    .unwrap()
                    .push((index, began.elapsed()));
                crate::resources::watch::unwatch();
            }
            state = self.lock();
            state.finished.insert(index, result);
            self.finished.notify_all();
        }
    }

    /// Stop the workers once their current work finishes. Results the
    /// consumer did not take are dropped unobserved.
    fn close(&self) {
        self.done.store(true, Ordering::Relaxed);
        self.lock().closed = true;
        self.startable.notify_all();
    }

    /// The state, also after a panic: no code panics holding it.
    fn lock(&self) -> std::sync::MutexGuard<'_, State<T>> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// What `Ahead::take` hands the consumer for an item.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Taken<T> {
    /// A worker's result.
    Worker(T),
    /// A worker's work on it panicked; the consumer does the work itself.
    Panicked,
    /// No worker did it, or it is not the next item: the consumer does it.
    Yours,
}

impl<T> Taken<T> {
    /// The worker's result, if there is one.
    pub(crate) fn worker(self) -> Option<T> {
        match self {
            Self::Worker(result) => Some(result),
            Self::Panicked | Self::Yours => None,
        }
    }
}

thread_local! {
    /// Whether this thread is a worker doing an item's work, whose panic the
    /// process's panic hook does not report (`quiet_worker_panics`).
    static QUIET: Cell<bool> = const { Cell::new(false) };
}

/// Marks this thread's work as a worker's while it lives.
struct Quiet;

impl Quiet {
    fn enter() -> Self {
        QUIET.with(|quiet| quiet.set(true));
        Self
    }
}

impl Drop for Quiet {
    fn drop(&mut self) {
        QUIET.with(|quiet| quiet.set(false));
    }
}

/// Wrap the process's panic hook, once, so that it skips panics in a
/// worker's work and reports every other panic as before. The hook runs
/// before `catch_unwind` returns, so without this a worker's panic would
/// print for an item the consumer may never reach. The consumer redoes a
/// panicked item itself, and its panic is then reported on its own thread,
/// where a request without workers would have reported it. tsparse sets no
/// other panic hook.
fn quiet_worker_panics() {
    static WRAPPED: std::sync::Once = std::sync::Once::new();
    WRAPPED.call_once(|| {
        let report = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if QUIET.with(Cell::get) {
                #[cfg(test)]
                tests::QUIETED.fetch_add(1, Ordering::SeqCst);
                return;
            }
            report(info);
        }));
    });
}

#[cfg(test)]
pub(crate) mod tests {
    use super::Ahead;
    use std::cell::RefCell;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Condvar, Mutex};
    use std::time::Duration;

    /// Worker panics the process's panic hook skipped, in every test.
    pub(super) static QUIETED: AtomicUsize = AtomicUsize::new(0);

    /// A test's hook on a worker, before an item's work.
    type Before = Box<dyn Fn(usize, &Observer) + Send + Sync>;

    /// What a test observes of one `Ahead`'s workers, and how it delays them.
    pub(crate) struct Observer {
        pub(crate) workers: usize,
        /// The consumer waits for a worker to start each item rather than
        /// claim it: a schedule real workers may also give.
        pub(crate) patient: bool,
        /// Runs on the worker before it works on the item at this index.
        pub(crate) before: Before,
        /// How long a worker thread's last thread-local destructor takes,
        /// which is the end of its `running` count.
        pub(crate) exit: Duration,
        /// Worker threads that have not ended, thread-local destructors
        /// included.
        pub(crate) running: AtomicUsize,
        /// Workers that ever ran.
        pub(crate) spawned: AtomicUsize,
        /// The most items past the consumer's that were started and not
        /// handed over, counting the one just started.
        pub(crate) most_ahead: AtomicUsize,
        /// Items workers started, in the order they started them.
        pub(crate) order: Mutex<Vec<usize>>,
        /// Items workers finished, in the order they finished them, with
        /// how long each item's work took (its `before` hook included).
        pub(crate) finished: Mutex<Vec<(usize, Duration)>>,
        /// The checks each item's work made, by the index of each item a
        /// worker started, counted as it goes (`resources::watch`): late
        /// ones were made once `consumed` was set.
        pub(crate) checked: Mutex<Vec<(usize, Arc<crate::resources::watch::Checks>)>>,
        /// Set once the consumer has returned, before `Ahead::run` closes
        /// the workers.
        pub(crate) consumed: Arc<AtomicBool>,
        /// From the consumer's end to every worker thread's end.
        pub(crate) closing: Mutex<Option<Duration>>,
        /// Dropping the results the consumer did not take.
        pub(crate) released: Mutex<Option<Duration>>,
    }

    thread_local! {
        /// A worker thread's observer, released by the thread's end.
        static RUNNING: RefCell<Option<Running>> = const { RefCell::new(None) };
    }

    struct Running(Arc<Observer>);

    impl Drop for Running {
        fn drop(&mut self) {
            std::thread::sleep(self.0.exit);
            self.0.running.fetch_sub(1, Ordering::SeqCst);
        }
    }

    impl Observer {
        pub(crate) fn new(
            workers: usize,
            before: impl Fn(usize, &Observer) + Send + Sync + 'static,
        ) -> Self {
            Self {
                workers,
                patient: false,
                before: Box::new(before),
                exit: Duration::ZERO,
                running: AtomicUsize::new(0),
                spawned: AtomicUsize::new(0),
                most_ahead: AtomicUsize::new(0),
                order: Mutex::new(Vec::new()),
                finished: Mutex::new(Vec::new()),
                checked: Mutex::new(Vec::new()),
                consumed: Arc::new(AtomicBool::new(false)),
                closing: Mutex::new(None),
                released: Mutex::new(None),
            }
        }

        /// `new`, with a consumer that waits for the workers (`patient`)
        /// and worker threads whose end takes `exit`.
        pub(crate) fn patient(
            workers: usize,
            before: impl Fn(usize, &Observer) + Send + Sync + 'static,
        ) -> Self {
            Self {
                patient: true,
                exit: Duration::from_millis(100),
                ..Self::new(workers, before)
            }
        }

        /// Count this worker thread as running until its thread-local
        /// destructors have run.
        pub(super) fn live(observer: &Arc<Self>) {
            observer.spawned.fetch_add(1, Ordering::SeqCst);
            observer.running.fetch_add(1, Ordering::SeqCst);
            RUNNING.with(|running| *running.borrow_mut() = Some(Running(Arc::clone(observer))));
        }

        pub(super) fn started(&self, index: usize, ahead: usize) {
            self.most_ahead.fetch_max(ahead, Ordering::SeqCst);
            self.order.lock().unwrap().push(index);
        }

        pub(crate) fn most_ahead(&self) -> usize {
            self.most_ahead.load(Ordering::SeqCst)
        }

        /// Count the checks this worker thread makes for the item at
        /// `index`, which it starts.
        pub(super) fn watch(&self, index: usize) {
            let checks = Arc::new(crate::resources::watch::Checks::default());
            self.checked
                .lock()
                .unwrap()
                .push((index, Arc::clone(&checks)));
            crate::resources::watch::watch(Arc::clone(&self.consumed), checks);
        }

        /// The checks a worker's work on the item at `index` has made so
        /// far, if a worker started it.
        pub(crate) fn checks(&self, index: usize) -> Option<crate::resources::watch::Counted> {
            self.checked
                .lock()
                .unwrap()
                .iter()
                .find(|(item, _)| *item == index)
                .map(|(_, checks)| checks.counted())
        }

        /// Wait until a worker's work on the item at `index` has made at
        /// least `count` checks; fail the test after 20 s.
        pub(crate) fn wait_checks(&self, index: usize, count: usize) {
            let started = std::time::Instant::now();
            while self.checks(index).is_none_or(|checks| checks.all < count) {
                assert!(
                    started.elapsed() < Duration::from_secs(20),
                    "item {index} never made {count} checks"
                );
                std::thread::sleep(Duration::from_micros(200));
            }
        }

        /// Wait until a worker has finished the item at `index`; fail the
        /// test after 20 s.
        pub(crate) fn wait_finished(&self, index: usize) {
            let started = std::time::Instant::now();
            while !self
                .finished
                .lock()
                .unwrap()
                .iter()
                .any(|&(item, _)| item == index)
            {
                assert!(
                    started.elapsed() < Duration::from_secs(20),
                    "item {index} never finished"
                );
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }

    impl<I: PartialEq + Send + Sync, T: Send> Ahead<I, T> {
        /// Run on the observer's worker count, with its hooks.
        pub(crate) fn observed(mut self, observer: Option<Arc<Observer>>) -> Self {
            if let Some(observer) = &observer {
                self.workers = observer.workers;
            }
            self.observer = observer;
            self
        }
    }

    pub(crate) fn lookahead() -> usize {
        super::LOOKAHEAD
    }

    /// Worker panics the panic hook has skipped so far, in every test.
    pub(crate) fn quieted() -> usize {
        QUIETED.load(Ordering::SeqCst)
    }

    fn on_parsing_thread<R: Send>(work: impl FnOnce() -> R + Send) -> R {
        crate::analysis::on_parsing_thread("tsparse-test", |_| work()).unwrap()
    }

    /// The first item finishes after the two behind it, and after the
    /// consumer has begun waiting for it; the consumer takes every item's
    /// own result, in order.
    #[test]
    fn results_are_taken_in_order_however_workers_finish() {
        let count = 12;
        let later = Arc::new((Mutex::new(0), Condvar::new()));
        let waiting = Arc::clone(&later);
        let observer = Arc::new(Observer::patient(3, move |index, _| {
            if index == 0 {
                let mut finished = waiting.0.lock().unwrap();
                while *finished < 2 {
                    finished = waiting.1.wait(finished).unwrap();
                }
                drop(finished);
                std::thread::sleep(Duration::from_millis(100));
            }
        }));
        let items: Vec<usize> = (0..count).collect();
        let taken = on_parsing_thread(|| {
            Ahead::new(items.clone())
                .observed(Some(Arc::clone(&observer)))
                .run(
                    |_, &item, _| {
                        if item != 0 {
                            *later.0.lock().unwrap() += 1;
                            later.1.notify_all();
                        }
                        item * 10
                    },
                    |ahead| {
                        items
                            .iter()
                            .map(|item| ahead.take(item).worker().unwrap_or(item * 10))
                            .collect::<Vec<_>>()
                    },
                )
        });
        assert_eq!(taken, (0..count).map(|item| item * 10).collect::<Vec<_>>());
        let order = observer.order.lock().unwrap().clone();
        assert_eq!(order.len(), count, "workers did every item");
        assert_eq!(order[0], 0, "the first item started first");
        let finished = observer.finished.lock().unwrap().clone();
        assert_ne!(finished[0].0, 0, "the first item finished later");
        assert_eq!(observer.running.load(Ordering::SeqCst), 0);
    }

    /// Only the next item is taken, with its own result; any other gives
    /// nothing and does not move the consumer.
    #[test]
    fn only_the_next_item_is_taken() {
        let observer = Arc::new(Observer::patient(2, |_, _| {}));
        let watched = Arc::clone(&observer);
        let taken = on_parsing_thread(|| {
            Ahead::new(vec![1, 2, 3]).observed(Some(observer)).run(
                |_, &item, _| item * 10,
                |ahead| {
                    for index in 0..3 {
                        watched.wait_finished(index);
                    }
                    (
                        ahead.take(&2).worker(),
                        ahead.take(&1).worker(),
                        ahead.take(&1).worker(),
                        ahead.take(&3).worker(),
                        ahead.take(&2).worker(),
                        ahead.take(&3).worker(),
                    )
                },
            )
        });
        assert_eq!(taken, (None, Some(10), None, None, Some(20), Some(30)));
    }

    /// However slow the consumer, workers never start more than
    /// `LOOKAHEAD` items past the one it is on, and results it takes are
    /// the workers'.
    #[test]
    fn workers_stay_within_the_lookahead() {
        let observer = Arc::new(Observer::new(3, |_, _| {}));
        let items: Vec<usize> = (0..4 * lookahead() + 3).collect();
        let from_workers = on_parsing_thread(|| {
            Ahead::new(items.clone())
                .observed(Some(Arc::clone(&observer)))
                .run(
                    |_, &item, _| item,
                    |ahead| {
                        let mut from_workers = 0;
                        for item in &items {
                            // Let the workers fill the window before each take.
                            std::thread::sleep(Duration::from_millis(5));
                            from_workers +=
                                usize::from(ahead.take(item) == super::Taken::Worker(*item));
                        }
                        from_workers
                    },
                )
        });
        assert!(from_workers > 0, "workers produced results");
        assert_eq!(observer.most_ahead(), lookahead());
    }

    /// Work that panics is the consumer's to redo, and the panic hook does
    /// not report it; the panic stops nothing. A consumer that never gets
    /// the item fails the test after a while instead of hanging it.
    #[test]
    fn a_panic_in_work_leaves_the_item_to_the_consumer_and_prints_nothing() {
        let quieted = QUIETED.load(Ordering::SeqCst);
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let observer = Arc::new(Observer::patient(2, |_, _| {}));
            let taken = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                on_parsing_thread(|| {
                    Ahead::new(vec![0, 1, 2, 3]).observed(Some(observer)).run(
                        |_, &item, _| {
                            if item == 1 {
                                panic!("item 1");
                            }
                            item
                        },
                        |ahead| (0..4).map(|item| ahead.take(&item)).collect::<Vec<_>>(),
                    )
                })
            }));
            let _ = sender.send(taken.ok());
        });
        let taken = receiver
            .recv_timeout(Duration::from_secs(30))
            .expect("consuming returned");
        use super::Taken::{Panicked, Worker};
        assert_eq!(taken, Some(vec![Worker(0), Panicked, Worker(2), Worker(3)]));
        // Other tests' workers may also panic quietly; this one did.
        assert!(QUIETED.load(Ordering::SeqCst) > quieted);
    }

    /// The consumer's panic or early return stops the workers, which are
    /// waiting for the window or working; `run` returns only after their
    /// threads have ended, and work in progress sees the done flag. Workers
    /// that never stop fail the test after a while instead of hanging it.
    #[test]
    fn workers_stop_when_consuming_ends() {
        for panics in [false, true] {
            let saw_done = Arc::new(AtomicUsize::new(0));
            let seen = Arc::clone(&saw_done);
            let observer = Arc::new(Observer::patient(2, |_, _| {}));
            let watched = Arc::clone(&observer);
            let (sender, receiver) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let items: Vec<usize> = (0..100).collect();
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    on_parsing_thread(|| {
                        Ahead::new(items).observed(Some(Arc::clone(&watched))).run(
                            |_, &item, done| {
                                if item == 1 {
                                    // Work in progress when consuming ends.
                                    while !done.load(Ordering::Relaxed) {
                                        std::thread::yield_now();
                                    }
                                    seen.fetch_add(1, Ordering::SeqCst);
                                }
                                item
                            },
                            |ahead| {
                                assert_eq!(ahead.take(&0), super::Taken::Worker(0));
                                while watched.most_ahead() < lookahead() {
                                    std::thread::yield_now();
                                }
                                if panics {
                                    panic!("consumer");
                                }
                            },
                        )
                    })
                }));
                let _ = sender.send((result.is_err(), watched.running.load(Ordering::SeqCst)));
            });
            let (panicked, running) = receiver
                .recv_timeout(Duration::from_secs(30))
                .expect("the workers stopped and consuming returned");
            assert_eq!(panicked, panics);
            assert_eq!(running, 0, "worker threads ended before run returned");
            assert_eq!(observer.spawned.load(Ordering::SeqCst), 2);
            assert_eq!(saw_done.load(Ordering::SeqCst), 1, "work saw the done flag");
        }
    }
}

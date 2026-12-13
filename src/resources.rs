//! Request-local recursion protection. Process memory and elapsed-time limits
//! belong to the CLI watchdog; native checker cycles retain their own owners.
use std::cell::Cell;
use std::hash::Hash;
use std::rc::Rc;

mod checked_map;
pub(crate) use checked_map::{CheckedKey, CheckedMap};

struct RequestAbort(Stop);
pub(crate) fn complete_or_abort<T>(result: Result<T, Stop>) -> T {
    match result {
        Ok(value) => value,
        Err(stop) => std::panic::resume_unwind(Box::new(RequestAbort(stop))),
    }
}
pub(crate) fn request_interruption(payload: &(dyn std::any::Any + Send)) -> Option<Stop> {
    payload.downcast_ref::<RequestAbort>().map(|abort| abort.0)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stop {
    Depth,
    /// Another thread no longer wants the request's answer (`Control::new`).
    Superseded,
}
#[derive(Clone, Copy)]
pub(crate) struct Limits {
    pub(crate) depth: Option<usize>,
}
impl Default for Limits {
    fn default() -> Self {
        Self { depth: Some(1024) }
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Usage {
    pub(crate) depth: usize,
    pub(crate) peak_depth: usize,
}
type Flag = std::sync::Arc<std::sync::atomic::AtomicBool>;
struct State {
    limits: Limits,
    usage: Cell<Usage>,
    stopped: Cell<Option<Stop>>,
    /// The request's own flag, and for work done on its behalf on another
    /// thread, also that work's (`Detached::control`).
    superseded: [Option<Flag>; 2],
    /// How many times `check` ran (tests only).
    #[cfg(test)]
    checks: Cell<usize>,
}
#[derive(Clone)]
pub(crate) struct Control(Rc<State>);
impl Control {
    /// A request within `limits`, which stops at its next check once
    /// `superseded` is set.
    pub(crate) fn new(
        limits: Limits,
        superseded: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    ) -> Self {
        Self(Rc::new(State {
            limits,
            usage: Cell::new(Usage::default()),
            stopped: Cell::new(None),
            superseded: [superseded, None],
            #[cfg(test)]
            checks: Cell::new(0),
        }))
    }
    pub(crate) fn check(&self) -> Result<(), Stop> {
        #[cfg(test)]
        self.0.checks.set(self.0.checks.get() + 1);
        #[cfg(test)]
        watch::checked();
        if let Some(reason) = self.0.stopped.get() {
            return Err(reason);
        }
        if self
            .0
            .superseded
            .iter()
            .flatten()
            .any(|superseded| superseded.load(std::sync::atomic::Ordering::Relaxed))
        {
            self.0.stopped.set(Some(Stop::Superseded));
            return Err(Stop::Superseded);
        }
        Ok(())
    }
    pub(crate) fn poll(&self) -> Result<(), Stop> {
        self.check()
    }
    pub(crate) fn enter(&self) -> Result<DepthGuard, Stop> {
        self.check()?;
        let mut usage = self.0.usage.get();
        let depth = usage
            .depth
            .checked_add(1)
            .filter(|depth| self.0.limits.depth.is_none_or(|limit| *depth <= limit));
        let Some(depth) = depth else {
            self.0.stopped.set(Some(Stop::Depth));
            return Err(Stop::Depth);
        };
        usage.depth = depth;
        usage.peak_depth = usage.peak_depth.max(depth);
        self.0.usage.set(usage);
        Ok(DepthGuard(self.clone()))
    }
    #[cfg(test)]
    pub(crate) fn usage(&self) -> Usage {
        self.0.usage.get()
    }
    /// How many times `check` ran.
    #[cfg(test)]
    pub(crate) fn checks(&self) -> usize {
        self.0.checks.get()
    }
    /// The recursion depth this request has entered.
    pub(crate) fn depth(&self) -> usize {
        self.0.usage.get().depth
    }
    /// This request's limits, depth and supersession, for work done on its
    /// behalf on another thread (`Detached::control`).
    pub(crate) fn detached(&self) -> Detached {
        Detached {
            limits: self.0.limits,
            depth: self.depth(),
            superseded: self.0.superseded[0].clone(),
        }
    }
    /// Stop this request with `stop`, met on its behalf on another thread
    /// (`Detached::control`), as if it had met it itself: its next check
    /// fails with it.
    pub(crate) fn meet(&self, stop: Stop) {
        if self.0.stopped.get().is_none() {
            self.0.stopped.set(Some(stop));
        }
    }
}

/// A request's limits, depth and supersession flag, which can cross threads.
#[derive(Clone)]
pub(crate) struct Detached {
    limits: Limits,
    depth: usize,
    superseded: Option<Flag>,
}

impl Detached {
    /// A control of its own for another thread, with the request's limits,
    /// starting at the request's depth, so work under it stops at the depth
    /// the request's own would. It stops once the request is superseded, as
    /// the request's own parse would at its next poll, and once `done` is
    /// set.
    pub(crate) fn control(&self, done: Flag) -> Control {
        Control(Rc::new(State {
            limits: self.limits,
            usage: Cell::new(Usage {
                depth: self.depth,
                peak_depth: self.depth,
            }),
            stopped: Cell::new(None),
            superseded: [self.superseded.clone(), Some(done)],
            #[cfg(test)]
            checks: Cell::new(0),
        }))
    }
}
pub(crate) struct DepthGuard(Control);
impl Drop for DepthGuard {
    fn drop(&mut self) {
        let mut usage = self.0.0.usage.get();
        usage.depth -= 1;
        self.0.0.usage.set(usage);
    }
}

/// Exact bytes with a length prefix separating adjacent identity fields.
pub(crate) fn hash_bytes<H: std::hash::Hasher>(bytes: &[u8], state: &mut H) {
    bytes.len().hash(state);
    state.write(bytes);
}

/// A test's count of the checks a thread makes for one piece of work, by any
/// control, and of those made once a flag is set: work that goes on after it
/// is told to stop is counted in checks, whatever the machine's speed. Other
/// threads read the counts as the work goes on.
#[cfg(test)]
pub(crate) mod watch {
    use super::Flag;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Checks counted so far: all of them, and those made once the watched
    /// flag was set.
    #[derive(Debug, Default)]
    pub(crate) struct Checks {
        all: AtomicUsize,
        late: AtomicUsize,
    }

    /// What `Checks` holds at one moment.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) struct Counted {
        pub(crate) all: usize,
        pub(crate) late: usize,
    }

    impl Checks {
        pub(crate) fn counted(&self) -> Counted {
            Counted {
                all: self.all.load(Ordering::SeqCst),
                late: self.late.load(Ordering::SeqCst),
            }
        }
    }

    /// What this thread counts into, and the check, by its count, that
    /// waits for the flag.
    struct Watched {
        flag: Flag,
        checks: Arc<Checks>,
        pause: Option<usize>,
    }

    thread_local! {
        static WATCHED: std::cell::RefCell<Option<Watched>> =
            const { std::cell::RefCell::new(None) };
    }

    /// Count this thread's checks into `checks` until `unwatch`, as late
    /// those made once `flag` is set, whether or not the checking control
    /// watches it. Whatever its setter stored before setting it with
    /// `Ordering::Release` is visible to a late check.
    pub(crate) fn watch(flag: Flag, checks: Arc<Checks>) {
        WATCHED.with(|watched| {
            *watched.borrow_mut() = Some(Watched {
                flag,
                checks,
                pause: None,
            });
        });
    }

    /// Hold this thread's check number `count` (counted as `watch` counts)
    /// until the watched flag is set, polling every 50 µs, then let it go
    /// on as a late check: a rendezvous at a known point of the work, which
    /// no scheduling moves (what the thread does after it goes on still
    /// races with the flag's setter). After 20 s it goes on anyway, and the
    /// test fails on what it counts.
    pub(crate) fn pause(count: usize) {
        WATCHED.with(|watched| {
            if let Some(watched) = watched.borrow_mut().as_mut() {
                watched.pause = Some(count);
            }
        });
    }

    pub(crate) fn unwatch() {
        WATCHED.with(|watched| *watched.borrow_mut() = None);
    }

    pub(super) fn checked() {
        WATCHED.with(|watched| {
            if let Some(Watched {
                flag,
                checks,
                pause,
            }) = watched.borrow().as_ref()
            {
                let count = checks.all.fetch_add(1, Ordering::SeqCst) + 1;
                if *pause == Some(count) {
                    let started = std::time::Instant::now();
                    while !flag.load(Ordering::Acquire)
                        && started.elapsed() < std::time::Duration::from_secs(20)
                    {
                        std::thread::sleep(std::time::Duration::from_micros(50));
                    }
                }
                if flag.load(Ordering::Acquire) {
                    checks.late.fetch_add(1, Ordering::Relaxed);
                }
            }
        });
    }
}

#[cfg(test)]
mod detached_tests {
    use super::{Control, Limits, Stop};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    /// A control made for another thread stops when the request is
    /// superseded, as the request's own does, and when its work is done;
    /// it starts at the request's depth, under the request's limit.
    #[test]
    fn a_detached_control_stops_with_the_request_and_at_its_depth() {
        let superseded = Arc::new(AtomicBool::new(false));
        let request = Control::new(Limits { depth: Some(3) }, Some(Arc::clone(&superseded)));
        let _entered = request.enter().unwrap();
        let detached = request.detached();
        let done = Arc::new(AtomicBool::new(false));
        let worker = detached.control(Arc::clone(&done));
        assert_eq!(worker.depth(), 1);
        let _second = worker.enter().unwrap();
        let _third = worker.enter().unwrap();
        assert_eq!(
            worker.enter().err(),
            Some(Stop::Depth),
            "the request's limit, from its depth"
        );

        let worker = detached.control(Arc::clone(&done));
        assert_eq!(worker.check(), Ok(()));
        superseded.store(true, Ordering::Relaxed);
        assert_eq!(
            worker.check(),
            Err(Stop::Superseded),
            "the request's supersession"
        );
        assert_eq!(request.check(), Err(Stop::Superseded));

        let request = Control::new(Limits::default(), None);
        let worker = request.detached().control(Arc::clone(&done));
        done.store(true, Ordering::Relaxed);
        assert_eq!(worker.check(), Err(Stop::Superseded), "the work is done");
        assert_eq!(request.check(), Ok(()), "the request goes on");
        request.meet(Stop::Depth);
        assert_eq!(
            request.check(),
            Err(Stop::Depth),
            "a stop met on its behalf"
        );
    }
}

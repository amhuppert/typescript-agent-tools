//! The one owner of what this program asks of the C allocator beneath
//! Rust's `System` allocator, beyond allocating and freeing.
//!
//! On Linux with glibc, `free` returns a block to the arena of the thread
//! that allocated it, and glibc gives free memory in the middle of an arena
//! back to the system only when asked (`malloc_trim`). A value-flow request
//! allocates from its own thread's arena while the state only loading used,
//! which the loading thread and the capture workers allocated, is dropped
//! on a background thread as the request starts (`crate::project`'s
//! `Release::Background`). Its pages stay resident and unused in those
//! threads' arenas through solving unless given back; on the corpus root
//! `module-const` that is about 785 MB, against under 70 MB left by the
//! trees parse-ahead workers build (`docs/value-flow-arena-evidence.md`).
//! The graph can still be live when the client exits. Once freed, its
//! pages can stay resident in the allocating thread's arena. The service
//! uses `release_free_memory` and `released` for its background trim and
//! tests. See `Answered` in the binary's `service` module and
//! `docs/flow-design.md#memory-after-a-served-request` for the timing.
//!
//! It also owns where the heap's pages come from (`start`, `huge_pages`,
//! `service_tunables`): on Linux with glibc every process allows
//! transparent huge pages for itself, and a project service started by a
//! client gets glibc's huge-page tunable in its environment, which value
//! flow's large graph needs (T30-1, `docs/value-flow-t30-1-evidence.md`).
//!
//! Other platforms' allocators decide this themselves, and nothing here
//! changes them.

/// What `start` did about transparent huge pages (THP) for this process,
/// which `huge_pages` reports.
#[derive(Debug)]
pub enum HugePages {
    /// THP is allowed for this process: the kernel's
    /// `PR_SET_THP_DISABLE` flag, which a process inherits from whatever
    /// started it, is clear. Its heap is on huge pages when the kernel's
    /// mode is `always`, or under `madvise` when glibc advises it
    /// (`GLIBC_TUNABLES=glibc.malloc.hugetlb=1`, read at program start).
    Allowed,
    /// The flag could not be cleared, so this process's heap stays on
    /// small pages; answers are unchanged, only slower.
    Failed {
        /// What `start` was doing.
        step: &'static str,
        /// The error that step returned.
        error: std::io::Error,
    },
}

/// What `/proc` shows of a process's transparent huge pages: what the
/// kernel and glibc actually did, never what a setting asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Observed {
    /// `THP_enabled` in its status: its `PR_SET_THP_DISABLE` flag is clear.
    pub allowed: bool,
    /// Its `[heap]` mapping carries `hg` in `VmFlags`: glibc advised the
    /// main heap onto huge pages (`MADV_HUGEPAGE`).
    pub heap_advised: bool,
    /// `AnonHugePages` in its `smaps_rollup`: anonymous memory on huge
    /// pages now, in kB.
    pub huge_kb: u64,
}

impl std::fmt::Display for Observed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "THP {}, heap {}, {} kB on huge pages",
            if self.allowed { "allowed" } else { "disabled" },
            if self.heap_advised {
                "advised"
            } else {
                "not advised"
            },
            self.huge_kb
        )
    }
}

/// What `/proc` shows of the huge pages of process `pid`, or of this one:
/// `None` on platforms other than Linux with glibc, where nothing here
/// applies. A file that cannot be read, or lacks the line the kernel
/// writes, is that failure.
pub fn observe(pid: Option<u32>) -> Option<std::io::Result<Observed>> {
    if !cfg!(all(target_os = "linux", target_env = "gnu")) {
        return None;
    }
    let base = match pid {
        Some(pid) => format!("/proc/{pid}"),
        None => "/proc/self".to_string(),
    };
    Some(observe_in(&base))
}

fn observe_in(base: &str) -> std::io::Result<Observed> {
    use std::io::{Error, ErrorKind};
    let missing = |file: &str, field: &str| {
        Error::new(
            ErrorKind::InvalidData,
            format!("{base}/{file} has no {field} line"),
        )
    };
    let status = std::fs::read_to_string(format!("{base}/status"))?;
    let allowed = status
        .lines()
        .find_map(|line| line.strip_prefix("THP_enabled:"))
        .ok_or_else(|| missing("status", "THP_enabled"))?
        .trim()
        == "1";
    let rollup = std::fs::read_to_string(format!("{base}/smaps_rollup"))?;
    let huge = rollup
        .lines()
        .find_map(|line| line.strip_prefix("AnonHugePages:"))
        .ok_or_else(|| missing("smaps_rollup", "AnonHugePages"))?;
    let huge_kb = huge
        .split_whitespace()
        .next()
        .and_then(|kb| kb.parse().ok())
        .ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidData,
                format!("{base}/smaps_rollup: AnonHugePages reads {:?}", huge.trim()),
            )
        })?;
    let smaps = std::fs::read_to_string(format!("{base}/smaps"))?;
    // A process with no `[heap]` mapping (no `brk` growth yet) has no main
    // heap to advise.
    let heap_advised = match heap_flags(&smaps) {
        None => false,
        Some(flags) => flags
            .ok_or_else(|| missing("smaps", "[heap] VmFlags"))?
            .split_whitespace()
            .any(|flag| flag == "hg"),
    };
    Ok(Observed {
        allowed,
        heap_advised,
        huge_kb,
    })
}

/// The variable glibc reads its tunables from, once, at program start.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
const TUNABLES: &str = "GLIBC_TUNABLES";

/// The tunable that makes glibc's malloc advise its heap onto transparent
/// huge pages under the kernel's `madvise` mode (glibc 2.35 and later;
/// earlier glibc ignores an unknown tunable, so the heap stays on small
/// pages, and under the modes `always` and `never` it changes nothing).
#[cfg(all(target_os = "linux", target_env = "gnu"))]
const HUGETLB: &str = "glibc.malloc.hugetlb=1";

/// What a client gives the project service it starts, on Linux with glibc
/// (`service_tunables`).
#[cfg(all(target_os = "linux", target_env = "gnu"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServiceTunables {
    /// `GLIBC_TUNABLES` with this value, added to this environment.
    Add(&'static str),
    /// Nothing: the caller set `GLIBC_TUNABLES` (to any value, empty
    /// included), and it passes on as set.
    CallerSet,
    /// Nothing: this environment holds an entry the standard library cannot
    /// carry once a variable is added (a name twice, or an entry without
    /// `=` after its first byte), so it passes on unchanged and the service
    /// stays on small pages.
    EnvironmentKept,
}

/// What `start` did, once it has run.
static HUGE_PAGES: std::sync::OnceLock<HugePages> = std::sync::OnceLock::new();

/// What `start` did about huge pages in this process: `None` where it has
/// not run (a library caller, a test binary) and on platforms other than
/// Linux with glibc, where it does nothing.
pub fn huge_pages() -> Option<&'static HugePages> {
    HUGE_PAGES.get()
}

/// What a client gives the project service it starts, on Linux with
/// glibc: `GLIBC_TUNABLES=glibc.malloc.hugetlb=1`, so the service's heap,
/// gigabytes on a large project, is on huge pages from its start (T30-0:
/// 2.70-4.29 s of 44 s on the corpus), unless the service must inherit
/// this process's environment exactly as it is (owner's ruling
/// `40e01c3f`):
/// - `CallerSet`: the environment sets `GLIBC_TUNABLES`;
/// - `EnvironmentKept`: it holds an entry the standard library cannot carry
///   unchanged once a variable is added. Adding a variable makes
///   `std::process::Command` rebuild the child's environment from a map of
///   names, which keeps one entry per name and drops the malformed ones;
///   without an addition it passes this process's environment through
///   untouched.
///
/// glibc reads the variable only at program start and offers no `mallopt`
/// for the setting, so a process cannot give it to itself: a direct
/// request, and a `--references-serve` a supervisor starts, run on small
/// pages unless their caller sets `GLIBC_TUNABLES=glibc.malloc.hugetlb=1`.
/// Other platforms have none of this: their allocators decide themselves.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
pub fn service_tunables() -> ServiceTunables {
    unsafe extern "C" {
        static environ: *const *const std::ffi::c_char;
    }
    let mut entries = Vec::new();
    // SAFETY: `environ` is the NULL-terminated array of NUL-terminated
    // entries glibc keeps; nothing in this program changes it.
    unsafe {
        let mut entry = environ;
        while !entry.is_null() && !(*entry).is_null() {
            entries.push(std::ffi::CStr::from_ptr(*entry).to_bytes());
            entry = entry.add(1);
        }
    }
    tunables_for(&entries)
}

/// `service_tunables`, given this environment's entries as `environ`
/// holds them. A `GLIBC_TUNABLES` entry anywhere is the caller's choice,
/// whatever else the environment holds.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
fn tunables_for(entries: &[&[u8]]) -> ServiceTunables {
    let mut names = std::collections::BTreeSet::new();
    let mut kept = false;
    for entry in entries {
        // The standard library's own split: the first `=` after the first
        // byte; an entry without one is skipped when it rebuilds.
        match entry
            .get(1..)
            .and_then(|rest| rest.iter().position(|&byte| byte == b'='))
        {
            Some(at) => {
                let name = &entry[..at + 1];
                if name == TUNABLES.as_bytes() {
                    return ServiceTunables::CallerSet;
                }
                kept |= !names.insert(name);
            }
            None => kept = true,
        }
    }
    if kept {
        ServiceTunables::EnvironmentKept
    } else {
        ServiceTunables::Add(HUGETLB)
    }
}

/// The `[heap]` mapping's `VmFlags` in `smaps` text, if the process has
/// one: the main heap is the mapping whose pathname field is exactly
/// `[heap]` (`proc(5)`: a header line is address range, permissions,
/// offset, device, inode and pathname), never one whose path merely
/// contains it.
fn heap_flags(smaps: &str) -> Option<Option<&str>> {
    let mut lines = smaps
        .lines()
        .skip_while(|line| pathname(line) != Some("[heap]"));
    lines.next()?;
    Some(
        lines
            .take_while(|line| pathname(line).is_none())
            .find_map(|line| line.strip_prefix("VmFlags:"))
            .map(str::trim),
    )
}

/// The pathname field of an `smaps` mapping header line, empty for an
/// anonymous mapping, or `None` for any other line. A header starts with
/// its address range, `START-END` in hexadecimal; the pathname is
/// everything after the five fields before it.
fn pathname(line: &str) -> Option<&str> {
    let mut rest = line;
    for field in 0..5 {
        let start = rest.find(|c: char| !c.is_whitespace())?;
        rest = &rest[start..];
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        if field == 0 {
            let (low, high) = rest[..end].split_once('-')?;
            let hex = |half: &str| !half.is_empty() && half.bytes().all(|b| b.is_ascii_hexdigit());
            if !hex(low) || !hex(high) {
                return None;
            }
        }
        rest = &rest[end..];
    }
    Some(rest.trim())
}

/// Allow transparent huge pages for this process. The binary calls it
/// first thing in `main`, single-threaded.
///
/// On Linux with glibc: `prctl(PR_SET_THP_DISABLE, 0)` clears the flag
/// that forbids THP for this process. The kernel keeps that flag across
/// `fork` and `execve`, so a process inherits it from whatever started it;
/// Command Center sets it on everything it starts. With the flag set the
/// kernel ignores `MADV_HUGEPAGE`, and T30-0 measured 0 kB of
/// `AnonHugePages` under glibc's tunable. Clearing it costs one system
/// call and changes nothing else: whether glibc advises the heap is
/// `GLIBC_TUNABLES`'s, read before `main` (`service_tunables`).
///
/// A failing call leaves the heap on small pages and is kept as
/// `HugePages::Failed`, which `--doctor` reports as a finding: the program
/// still answers, identically, only slower. Elsewhere this does nothing.
pub fn start() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        unsafe extern "C" {
            fn prctl(option: std::ffi::c_int, ...) -> std::ffi::c_int;
        }
        /// `<linux/prctl.h>`.
        const PR_SET_THP_DISABLE: std::ffi::c_int = 41;
        // SAFETY: PR_SET_THP_DISABLE with every further argument 0 only
        // clears a flag of this process.
        let cleared = unsafe {
            prctl(
                PR_SET_THP_DISABLE,
                0 as std::ffi::c_ulong,
                0 as std::ffi::c_ulong,
                0 as std::ffi::c_ulong,
                0 as std::ffi::c_ulong,
            )
        };
        let state = if cleared == 0 {
            HugePages::Allowed
        } else {
            HugePages::Failed {
                step: "clear the inherited THP-disable flag (prctl PR_SET_THP_DISABLE)",
                error: std::io::Error::last_os_error(),
            }
        };
        let _first = HUGE_PAGES.set(state);
    }
}

/// Calls of `release_free_memory` in this process.
static RELEASED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// How many times this process has called `release_free_memory`, on any
/// thread: what a caller observes to show that it asked, such as the
/// project service's tests.
pub fn released() -> usize {
    RELEASED.load(std::sync::atomic::Ordering::SeqCst)
}

/// Give back to the system the free memory the C allocator holds in whole
/// pages, in every arena of the process: glibc's `malloc_trim(0)` (since
/// glibc 2.8 it releases free pages inside every arena, not only the main
/// heap's top), and nothing on other platforms. A caller asks where it has
/// just freed much memory that later allocations on its thread cannot
/// reuse; a call costs time in proportion to the memory the arenas hold
/// (110 to 150 ms after fact collection on the corpus root `module-const`,
/// about 0.1 s in the service after answering it). It holds each arena's
/// lock while it trims that arena, so a thread that allocates there
/// meanwhile waits.
///
/// `malloc_trim` has no failure to report: its result says only whether it
/// released memory (1) or found none to release (0), and either leaves
/// every allocation as it was.
pub fn release_free_memory() {
    RELEASED.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    #[cfg(test)]
    tests::RELEASES.with(|count| count.set(count.get() + 1));
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        unsafe extern "C" {
            fn malloc_trim(pad: usize) -> std::ffi::c_int;
        }
        // SAFETY: glibc's `malloc_trim` takes the arena locks itself, may be
        // called from any thread at any time, and changes no allocation.
        // Its result is not a failure (above).
        let _released = unsafe { malloc_trim(0) };
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::cell::Cell;

    thread_local! {
        /// Calls of `release_free_memory` on this thread.
        pub(super) static RELEASES: Cell<usize> = const { Cell::new(0) };
    }

    thread_local! {
        /// `releases()` when this thread last started solving a value-flow
        /// graph (`solving`).
        static AT_SOLVING: Cell<Option<usize>> = const { Cell::new(None) };
    }

    /// How many times this thread has called `release_free_memory`.
    pub(crate) fn releases() -> usize {
        RELEASES.with(Cell::get)
    }

    /// Record that this thread starts solving a value-flow graph now: the
    /// solver's entry (`value_flow::solve::solve`) calls it.
    pub(crate) fn solving() {
        AT_SOLVING.with(|at| at.set(Some(releases())));
    }

    /// `releases()` when this thread last started solving since the last
    /// call, if it did.
    pub(crate) fn releases_at_solving() -> Option<usize> {
        AT_SOLVING.with(Cell::take)
    }

    /// A service gets the huge-page tunable only where its caller's
    /// environment leaves `GLIBC_TUNABLES` unset and the standard library
    /// can carry every other entry unchanged. Any `GLIBC_TUNABLES` entry,
    /// empty or not, is the caller's choice; otherwise a name that appears
    /// twice, or an entry without `=` after its first byte, keeps the
    /// environment as it is.
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    #[test]
    fn a_service_gets_the_tunable_only_where_the_environment_passes_unchanged() {
        use super::ServiceTunables::{Add, CallerSet, EnvironmentKept};
        let tunables = |entries: &[&str]| {
            super::tunables_for(&entries.iter().map(|e| e.as_bytes()).collect::<Vec<_>>())
        };
        assert_eq!(tunables(&[]), Add("glibc.malloc.hugetlb=1"));
        assert_eq!(
            tunables(&["PATH=/bin", "HOME=/h", "=x=1"]),
            Add("glibc.malloc.hugetlb=1")
        );
        for set in [
            "GLIBC_TUNABLES=",
            "GLIBC_TUNABLES=glibc.malloc.hugetlb=0",
            "GLIBC_TUNABLES=glibc.malloc.arena_max=2",
        ] {
            assert_eq!(tunables(&["PATH=/bin", set]), CallerSet, "{set:?}");
            assert_eq!(tunables(&["A=1", "A=2", set]), CallerSet, "{set:?}");
        }
        assert_eq!(tunables(&["A=1", "PATH=/bin", "A=2"]), EnvironmentKept);
        assert_eq!(tunables(&["PATH=/bin", "NOEQUALS"]), EnvironmentKept);
        assert_eq!(tunables(&["PATH=/bin", ""]), EnvironmentKept);
        assert_eq!(tunables(&["PATH=/bin", "="]), EnvironmentKept);
    }

    /// The main heap is the mapping whose pathname is exactly `[heap]`; an
    /// executable whose path contains `[heap]` is not it.
    #[test]
    fn the_heap_is_the_mapping_named_heap() {
        let smaps = "\
55d0c0000000-55d0c0100000 r-xp 00000000 08:02 1234                       /tmp/[heap]/tsparse
Size:               1024 kB
VmFlags: rd ex mr mw me
55d0c1000000-55d0c1400000 rw-p 00000000 00:00 0                          [heap]
Size:               4096 kB
VmFlags: rd wr mr mw me ac hg
7f0000000000-7f0000001000 rw-p 00000000 00:00 0 
VmFlags: rd wr
";
        assert_eq!(super::heap_flags(smaps), Some(Some("rd wr mr mw me ac hg")));
        assert_eq!(
            super::heap_flags(
                "55d0c0000000-55d0c0100000 r-xp 00000000 08:02 1234 /tmp/[heap]/x\nVmFlags: rd\n"
            ),
            None
        );
        assert_eq!(
            super::heap_flags(
                "55d0c1000000-55d0c1400000 rw-p 00000000 00:00 0 [heap]\nSize: 4 kB\n"
            ),
            Some(None)
        );
    }

    /// Set in the process `memory_freed_in_another_threads_arena_is_given_back`
    /// starts for itself, which measures its own resident memory alone.
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    const CHILD: &str = "TSPARSE_TEST_ALLOCATOR_CHILD";

    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    fn resident_bytes() -> u64 {
        let status = std::fs::read_to_string("/proc/self/status").unwrap();
        let kb: u64 = status
            .lines()
            .find_map(|line| line.strip_prefix("VmRSS:"))
            .and_then(|text| text.split_whitespace().next())
            .and_then(|text| text.parse().ok())
            .unwrap();
        kb * 1024
    }

    /// Blocks a thread allocates and another frees stay resident in the
    /// allocating thread's arena until `release_free_memory`, which gives
    /// their pages back: the shape of a value-flow request freeing trees
    /// that loading and parse-ahead threads built. Every 64th block stays
    /// allocated, so no free run reaches the top of an arena heap, which
    /// glibc would give back on its own. The measurement runs in a process
    /// of its own, since other tests allocate concurrently.
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    #[test]
    fn memory_freed_in_another_threads_arena_is_given_back() {
        const BLOCK: usize = 1000;
        const BLOCKS: usize = 256 * 1024;
        if std::env::var_os(CHILD).is_none() {
            let name = format!(
                "{}::memory_freed_in_another_threads_arena_is_given_back",
                module_path!().split_once("::").unwrap().1
            );
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args([name.as_str(), "--exact", "--test-threads=1", "--nocapture"])
                .env(CHILD, "1")
                .output()
                .unwrap();
            let text = String::from_utf8_lossy(&output.stdout).into_owned()
                + &String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "{text}");
            assert!(text.contains("1 passed"), "the measurement ran: {text}");
            return;
        }
        let blocks = std::thread::spawn(|| {
            (0..BLOCKS)
                .map(|index| vec![index as u8; BLOCK].into_boxed_slice())
                .collect::<Vec<_>>()
        })
        .join()
        .unwrap();
        let mut kept = Vec::with_capacity(BLOCKS / 64);
        for (index, block) in blocks.into_iter().enumerate() {
            if index % 64 == 0 {
                kept.push(block);
            }
        }
        let freed = (BLOCKS - kept.len()) as u64 * BLOCK as u64;
        let before = resident_bytes();
        super::release_free_memory();
        let after = resident_bytes();
        let released = before.saturating_sub(after);
        eprintln!("freed {freed} B; resident {before} -> {after} B");
        assert!(
            released > freed / 2,
            "released {released} of {freed} freed bytes (resident {before} -> {after})"
        );
        assert_eq!(kept.len(), BLOCKS / 64);
    }
}

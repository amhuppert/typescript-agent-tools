//! Per-query or per-parse allocation accounting on the calling thread: the
//! number of allocations, and separately the bytes they request.
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct Allocator;
thread_local! {
    static ALLOCATIONS: Cell<Option<usize>> = const { Cell::new(None) };
    static BYTES: Cell<Option<usize>> = const { Cell::new(None) };
}

fn allocated(size: usize) {
    let _ = ALLOCATIONS.try_with(|count| {
        if let Some(value) = count.get() {
            count.set(Some(value + 1));
        }
    });
    let _ = BYTES.try_with(|bytes| {
        if let Some(value) = bytes.get() {
            bytes.set(Some(value + size));
        }
    });
}

unsafe impl GlobalAlloc for Allocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let result = unsafe { System.alloc(layout) };
        if !result.is_null() {
            allocated(layout.size());
        }
        result
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let result = unsafe { System.alloc_zeroed(layout) };
        if !result.is_null() {
            allocated(layout.size());
        }
        result
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let result = unsafe { System.realloc(ptr, layout, size) };
        if !result.is_null() {
            allocated(size);
        }
        result
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) };
    }
}

#[global_allocator]
static ALLOCATOR: Allocator = Allocator;

pub fn counted<T>(operation: impl FnOnce() -> T) -> (T, usize) {
    struct Stop;
    impl Drop for Stop {
        fn drop(&mut self) {
            ALLOCATIONS.with(|count| count.set(None));
        }
    }
    ALLOCATIONS.with(|count| count.set(Some(0)));
    let stop = Stop;
    let result = operation();
    let count = ALLOCATIONS.with(|count| count.get().unwrap());
    drop(stop);
    (result, count)
}

/// The bytes `operation` requests on the calling thread (a reallocation
/// counts its new size).
#[allow(
    dead_code,
    reason = "used by the library's tests, not every test binary"
)]
pub fn counted_bytes<T>(operation: impl FnOnce() -> T) -> (T, usize) {
    struct Stop;
    impl Drop for Stop {
        fn drop(&mut self) {
            BYTES.with(|bytes| bytes.set(None));
        }
    }
    BYTES.with(|bytes| bytes.set(Some(0)));
    let stop = Stop;
    let result = operation();
    let bytes = BYTES.with(|bytes| bytes.get().unwrap());
    drop(stop);
    (result, bytes)
}

//! A record held whole is held once, per `weaver-analysis-Spec` section 2 as
//! of 2026-12-21: the bare record's bytes become its text, and are not kept
//! beside it. Its own binary, since it counts the allocator's bytes.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Counting;

static HELD: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let held = HELD.fetch_add(layout.size(), Ordering::SeqCst) + layout.size();
        PEAK.fetch_max(held, Ordering::SeqCst);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        HELD.fetch_sub(layout.size(), Ordering::SeqCst);
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

const SERVING: &str = include_str!("fixtures/serving-source.ndjson");

#[test]
fn a_bare_record_held_whole_is_held_once() {
    let mut record = String::new();
    while record.len() < 8 << 20 {
        record.push_str(SERVING);
    }
    let bytes = record.into_bytes();
    let size = bytes.len();
    let before = HELD.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    let whole = weaver_analysis::input::unwrap("record.ndjson", bytes).expect("a bare record");
    let grown = PEAK.load(Ordering::SeqCst) - before;
    assert_eq!(whole.text.len(), size);
    assert_eq!(whole.record.bytes, size as u64);
    assert!(
        grown < size / 4,
        "unwrapping {size} bytes held {grown} more at its peak: the bytes are copied"
    );
}

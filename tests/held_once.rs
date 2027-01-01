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

/// One count of bytes is one test's at a time.
static ALONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// **Inputs past the bound are refused before they are held**: files by their
/// sizes, several of them by the sum, and a pipe as it passes it.
///
/// Perturbation: hold each input to the bound by itself, read the files before
/// the sizes are asked, or read a pipe to its end, and this fails.
#[test]
fn inputs_past_the_bound_are_refused_by_name() {
    use weaver_analysis::input::{read_all_uncounted, within};
    let _alone = ALONE.lock().unwrap();
    let dir = std::env::temp_dir().join(format!("weaver-bound-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = |name: &str| dir.join(name).to_str().unwrap().to_owned();
    let (one, two, pipe) = (path("one"), path("two"), path("pipe"));
    std::fs::write(&one, SERVING).unwrap();
    std::fs::write(&two, SERVING).unwrap();
    let size = SERVING.len() as u64;
    assert_eq!(read_all_uncounted(&[&one], size).unwrap().len(), 1);
    assert_eq!(
        read_all_uncounted(&[&one, &two], 2 * size).unwrap().len(),
        2
    );
    // What a verb holds already is judged by the same sum.
    let both = read_all_uncounted(&[&one, &two], 2 * size).unwrap();
    assert!(within(both.iter(), 2 * size).is_ok());
    let past = within(both.iter(), 2 * size - 1).unwrap_err();
    assert_eq!(past.reason, "record_past_bound");
    assert!(past.why.contains("the 2 inputs together hold"));
    drop(both);
    let refused = |paths: &[&str], bound| {
        let before = HELD.load(Ordering::SeqCst);
        PEAK.store(before, Ordering::SeqCst);
        let refusal = read_all_uncounted(paths, bound)
            .err()
            .expect("past the bound");
        assert_eq!(refusal.reason, "record_past_bound");
        (refusal.why, PEAK.load(Ordering::SeqCst) - before)
    };
    let (why, held) = refused(&[&one], size - 1);
    assert!(
        why.contains(&format!("the input {one} holds {size} bytes")),
        "{why}"
    );
    assert!(held < SERVING.len() / 2, "{held}");
    let (why, held) = refused(&[&one, &two], 2 * size - 1);
    assert!(why.contains("the 2 inputs together hold"), "{why}");
    assert!(held < SERVING.len() / 2, "{held}");

    // A pipe whose writer would go on for ever.
    let made = std::process::Command::new("mkfifo").arg(&pipe).status();
    assert!(made.unwrap().success());
    let to = pipe.clone();
    let writer = std::thread::spawn(move || {
        use std::io::Write;
        let mut to = std::fs::OpenOptions::new().write(true).open(to).unwrap();
        while to.write_all(SERVING.as_bytes()).is_ok() {}
    });
    let (why, held) = refused(&[&pipe], 3 * size);
    assert!(why.contains("holds more, and at most"), "{why}");
    assert!(held < 16 * SERVING.len(), "{held}");
    writer.join().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}

const SERVING: &str = include_str!("fixtures/serving-source.ndjson");

#[test]
fn a_bare_record_held_whole_is_held_once() {
    let _alone = ALONE.lock().unwrap();
    let mut record = String::new();
    while record.len() < 8 << 20 {
        record.push_str(SERVING);
    }
    let bytes = record.into_bytes();
    let size = bytes.len();
    let before = HELD.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    let whole =
        weaver_analysis::input::unwrap_uncounted("record.ndjson", bytes).expect("a bare record");
    let grown = PEAK.load(Ordering::SeqCst) - before;
    assert_eq!(whole.text.len(), size);
    assert_eq!(whole.record.bytes, size as u64);
    assert!(
        grown < size / 4,
        "unwrapping {size} bytes held {grown} more at its peak: the bytes are copied"
    );
}

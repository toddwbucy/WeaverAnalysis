//! conforms: analysis-the-layout-names-each-file
//!
//! The listing of `weaver-analysis-Spec` section 1 names each source file
//! once, and no other. An act that adds a file writes its row, since nobody
//! reads the listing for what it lacks.

use std::collections::BTreeSet;
use std::path::Path;

/// Every `.rs` file under a folder, by its path from the root.
fn sources(root: &Path, dir: &Path, found: &mut BTreeSet<String>) {
    for entry in std::fs::read_dir(dir).expect("a source folder reads") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            sources(root, &path, found);
        } else if path.extension().is_some_and(|kind| kind == "rs") {
            let path = path.strip_prefix(root).expect("a path under the root");
            found.insert(path.to_str().expect("utf8").to_owned());
        }
    }
}

/// **The listing and the tree are the same files.**
///
/// Perturbation: take a row out, write one twice, name a file that is not
/// there, take `build.rs` away and leave its row, or add a file to `src/` or a folder in it with no row, and this fails
/// by the file's name.
#[test]
fn the_layout_names_each_source_file_once() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let spec = std::fs::read_to_string(root.join("docs/weaver-analysis-Spec.md")).unwrap();
    // The first block of indented lines after the heading.
    let (_, listing) = spec.split_once("\n**Layout.**").expect("the listing");
    let rows = listing.lines().skip_while(|line| !line.starts_with("    "));
    let rows = rows.take_while(|line| line.starts_with("    "));

    let mut named = BTreeSet::new();
    for row in rows {
        let file = row.split_whitespace().next().expect("a row names a file");
        assert!(named.insert(file.to_owned()), "{file} has two rows");
    }
    let mut held = BTreeSet::new();
    if root.join("build.rs").is_file() {
        held.insert("build.rs".to_owned());
    }
    sources(root, &root.join("src"), &mut held);
    let no_row: Vec<_> = held.difference(&named).collect();
    let no_file: Vec<_> = named.difference(&held).collect();
    assert!(
        no_row.is_empty() && no_file.is_empty(),
        "files with no row: {no_row:?}, rows with no file: {no_file:?}"
    );
}

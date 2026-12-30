//! The version that a reading's header names, per `weaver-analysis-Spec`
//! section 5 as of 2026-12-30: the crate's own, and behind a `+` the commit it
//! was built from. **It says only what it knows**: outside a checkout of this
//! repository it names no commit, and a build of sources that are not the
//! commit's says `.changed`.

use std::path::Path;
use std::process::Command;

/// What the program is built from. A change elsewhere, as in a document or a
/// test, leaves the program as it was.
const BUILT_FROM: [&str; 5] = [
    "src",
    "build.rs",
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
];

fn main() {
    let at = std::env::var("CARGO_MANIFEST_DIR").expect("cargo names the crate's folder");
    let version = std::env::var("CARGO_PKG_VERSION").expect("cargo names the version");
    for path in BUILT_FROM {
        println!("cargo:rerun-if-changed={path}");
    }
    let commit = commit(Path::new(&at));
    let commit = commit.map_or(String::new(), |commit| format!("+{commit}"));
    println!("cargo:rustc-env=WEAVER_ANALYSIS_VERSION={version}{commit}");
}

fn commit(at: &Path) -> Option<String> {
    // Another repository's folder may hold a copy of these sources, and its
    // commit is not theirs.
    let top = git(at, &["rev-parse", "--show-toplevel"])?;
    if Path::new(&top).canonicalize().ok()? != at.canonicalize().ok()? {
        return None;
    }
    // `HEAD` names a branch, and its log grows with each commit.
    for name in ["HEAD", "logs/HEAD"] {
        let path = git(at, &["rev-parse", "--git-path", name])?;
        println!("cargo:rerun-if-changed={path}");
    }
    let mut commit = git(at, &["rev-parse", "--verify", "--short=12", "HEAD"])?;
    let mut status = vec!["status", "--porcelain", "--untracked-files=all", "--"];
    status.extend(BUILT_FROM);
    if !git(at, &status)?.is_empty() {
        commit.push_str(".changed");
    }
    Some(commit)
}

fn git(at: &Path, arguments: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .arg("--no-optional-locks")
        .args(arguments)
        .current_dir(at)
        // A hook that builds would name its own repository by these.
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    out.status.success().then(|| text.trim_end().to_owned())
}

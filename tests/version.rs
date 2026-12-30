//! conforms: analysis-a-build-names-its-commit
//!
//! The version in a reading's header, per `weaver-analysis-Spec` section 5 as
//! of 2026-12-30: what `build.rs` gives in a checkout, and outside one. The
//! build script is compiled here by itself and run on made-up folders, so no
//! second build of the crate is needed.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A folder that this test made, and so may remove.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        for number in 0.. {
            let name = format!("weaver-version-{}-{number}", std::process::id());
            let path = std::env::temp_dir().join(name);
            match std::fs::create_dir(&path) {
                Ok(()) => return Self(path),
                // One that was left behind is not this test's.
                Err(why) if why.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(why) => panic!("{}: {why}", path.display()),
            }
        }
        unreachable!("some number is free")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run_git(at: &Path, arguments: &[&str]) -> std::io::Result<Output> {
    Command::new("git")
        .args(["-c", "user.name=Robin", "-c", "user.email=robin@invalid"])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
            "-c",
            "core.logAllRefUpdates=true",
        ])
        .args(arguments)
        .current_dir(at)
        // A hook that runs the tests would name its own repository by these.
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()
}

fn git(at: &Path, arguments: &[&str]) -> String {
    let out = run_git(at, arguments).expect("git runs");
    assert!(out.status.success(), "{arguments:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

/// **A build says the commit it was made from, and only what it knows.** In a
/// checkout the version is the crate's with `+` and the commit, `.changed`
/// behind it where the sources are not the commit's. Outside one it is the
/// crate's version alone, and so it is in a folder of another repository.
///
/// Perturbations: leave out the `.changed`, look for changes in every file, or
/// take the commit of whatever repository the folder is in, and this fails.
#[test]
fn a_build_names_the_commit_it_was_made_from() {
    let scratch = Folder::new();
    let script = scratch.0.join("script");
    let at = scratch.0.join("crate");
    std::fs::create_dir_all(at.join("src")).unwrap();
    std::fs::create_dir_all(at.join("docs")).unwrap();
    let compiled = Command::new(Path::new(env!("CARGO")).with_file_name("rustc"))
        .args(["--edition", "2024", "-o"])
        .arg(&script)
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/build.rs"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("rustc runs");
    assert!(compiled.status.success(), "{compiled:?}");
    let given = |at: &Path| -> (String, Vec<String>) {
        let out = Command::new(&script)
            .current_dir(at)
            .env("CARGO_MANIFEST_DIR", at)
            .env("CARGO_PKG_VERSION", "1.2.3")
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let text = String::from_utf8(out.stdout).unwrap();
        let of = |start: &str| -> Vec<String> {
            let lines = text.lines().filter_map(|line| line.strip_prefix(start));
            lines.map(str::to_owned).collect()
        };
        let version = of("cargo:rustc-env=WEAVER_ANALYSIS_VERSION=");
        assert_eq!(version.len(), 1, "{text}");
        (version[0].clone(), of("cargo:rerun-if-changed="))
    };

    std::fs::write(at.join("src/main.rs"), "fn main() {}\n").unwrap();
    std::fs::write(at.join("docs/a.md"), "words\n").unwrap();
    assert_eq!(given(&at).0, "1.2.3");

    git(&at, &["init"]);
    assert_eq!(given(&at).0, "1.2.3", "no commit stands yet");
    git(&at, &["add", "."]);
    git(&at, &["commit", "-m", "one"]);
    let commit = git(&at, &["rev-parse", "HEAD"]);
    let named = format!("1.2.3+{}", &commit[..12]);
    let (version, watched) = given(&at);
    assert_eq!(version, named);
    // The next commit is seen, though it changes no source.
    for name in ["HEAD", "logs/HEAD"] {
        let held = watched.iter().find(|path| path.ends_with(name));
        let held = held.unwrap_or_else(|| panic!("{name} is not in {watched:?}"));
        assert!(at.join(held).exists(), "{held} is not there");
    }

    std::fs::write(at.join("docs/a.md"), "other words\n").unwrap();
    assert_eq!(given(&at).0, named, "a document is not built from");
    std::fs::write(at.join("src/more.rs"), "").unwrap();
    assert_eq!(given(&at).0, format!("{named}.changed"));

    let inner = at.join("vendor/copy");
    std::fs::create_dir_all(&inner).unwrap();
    assert_eq!(
        given(&inner).0,
        "1.2.3",
        "the commit is another repository's"
    );
}

/// **The header gives that version as the emitter's**, in the form a reader
/// may rely on.
///
/// Perturbation: name the crate's version alone in the header, or a commit that
/// is not the checkout's, and this fails in a checkout.
#[test]
fn the_header_names_it() {
    let out = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .arg("mark-kinds")
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    let line: serde_json::Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
    let emitter = line["header"]["emitter"].as_str().unwrap();
    assert_eq!(emitter, weaver_analysis::header::emitter());
    let of = concat!("weaver-analysis/", env!("CARGO_PKG_VERSION"));
    let rest = emitter.strip_prefix(of).unwrap();
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    // A checkout with no commit yet has none to name.
    let head = run_git(here, &["rev-parse", "--verify", "HEAD"]);
    let head = head.ok().filter(|out| out.status.success());
    let Some(head) = head.filter(|_| here.join(".git").exists()) else {
        assert_eq!(rest, "");
        return;
    };
    let head = String::from_utf8(head.stdout).unwrap();
    let commit = rest.strip_prefix('+').unwrap();
    let commit = commit.strip_suffix(".changed").unwrap_or(commit);
    assert!(commit.len() >= 12 && head.starts_with(commit), "{emitter}");
}

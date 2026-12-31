//! conforms: analysis-member-not-read-refuses
//! conforms: analysis-numbers-compare-exactly
//! conforms: analysis-control-gates-the-reading
//! conforms: analysis-captures-compare-exactly
//! conforms: analysis-threaded-head-is-bit-identical
//! conforms: analysis-lens-refuses-other-weights
//! conforms: analysis-compare-refuses-across-loops-and-members
//! conforms: analysis-loop-file-matches-by-its-sha256
//! conforms: analysis-laid-loops-match-by-their-sha256
//!
//! The reading's watches, per `weaver-analysis-Spec` sections 5 and 6. The
//! fixtures are the real records of 2026-09-01: the certified column
//! replay and its repeat, whose differencing measured the vector bar.

use weaver_analysis::{
    Capture, Comparison, LensRefusal, Provenance, WeightsDigest, compare, manifest_path_for,
    parse_record,
};

const CERTIFIED: &str = include_str!("fixtures/columns-a.ndjson");
const REPEAT: &str = include_str!("fixtures/columns-b.ndjson");

fn json(text: &str) -> weaver_analysis::exact::Json {
    weaver_analysis::exact::Json::read(text).expect("the test's JSON")
}

/// The two fixtures predate the `load` event naming its composer and its
/// member, which the harness has done since 2026-09-03, so a comparison of
/// them refuses as mute by `weaver-analysis-Spec` section 5. The tests of
/// the value comparison seat the one provenance both records would have
/// carried, the worker binary with no loop file and the member not standing.
fn named(record: &str) -> Capture<'static> {
    let mut capture = Capture::of(&parse_record(record));
    capture.provenance = Provenance::of(&json(r#"{"binary":"worker"}"#));
    capture.state_member = Some(false);
    capture
}

/// **Two captures compare only under one loop and one member**, per
/// `weaver-analysis-Spec` section 5 as of 2026-09-07 and issue #381: the
/// load is read before any value, a record naming neither refuses as one
/// whose loop cannot be known, and two records naming different loops, or
/// differing in whether the member stood, refuse with the fact named,
/// ahead of the token-path check that would have called them two runs.
///
/// Perturbation: drop the composer check and the second case compares,
/// drop the member check and the third compares, drop the mute rule and
/// the first compares as though both named the same. Watched under each.
#[test]
fn two_captures_compare_only_under_one_loop_and_one_member() {
    let mute = Capture::of(&parse_record(CERTIFIED));
    assert!(
        mute.provenance.is_none(),
        "the 2026-09-01 record names no loop"
    );
    match compare(&mute, &named(REPEAT)) {
        Comparison::Incomparable { detail } => {
            assert!(detail.contains("names no loop"), "{detail}");
            assert!(detail.contains("left"), "the mute side is named: {detail}");
        }
        other => panic!("a mute record refuses: {other:?}"),
    }

    let mut other_loop = named(REPEAT);
    other_loop.provenance = Provenance::of(&json(
        r#"{"binary":"pyworker","file":"/usr/local/libexec/weaver/loops/alpha_loop.py","sha256":"5d34b9df996815d9f228a70f0d38f5dbbb17a878ed5ded578c5e87ec3071cc00"}"#,
    ));
    match compare(&named(CERTIFIED), &other_loop) {
        Comparison::Incomparable { detail } => {
            assert!(detail.contains("the loops differ"), "{detail}");
            assert!(
                detail.contains("alpha_loop.py"),
                "the other loop is named: {detail}"
            );
            assert!(detail.contains("5d34b9df9968"), "by its digest: {detail}");
        }
        other => panic!("two loops refuse: {other:?}"),
    }

    let mut with_member = named(REPEAT);
    with_member.state_member = Some(true);
    match compare(&named(CERTIFIED), &with_member) {
        Comparison::Incomparable { detail } => {
            assert!(
                detail.contains("the state member stood for the right"),
                "{detail}"
            );
        }
        other => panic!("a standing member on one side refuses: {other:?}"),
    }

    assert!(
        matches!(
            compare(&named(CERTIFIED), &named(REPEAT)),
            Comparison::Identical { .. }
        ),
        "under one loop and one member the value comparison proceeds"
    );
}

/// Two invented sums and two invented folders: no test here reads a real
/// loop file, and none of these names one.
const SUM_ONE: &str = "c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3";
const SUM_TWO: &str = "d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4";
const PATH_ONE: &str = "/srv/one/loop/main.py";
const PATH_TWO: &str = "/srv/two/loop/main.py";

/// A composer naming a loop file by its path and its sum.
fn file_loop(file: &str, sum: &str) -> String {
    format!(r#"{{"binary":"worker","file":"{file}","sha256":"{sum}"}}"#)
}

/// The `compare` verb over the two column fixtures, each behind a `load`
/// naming the composer given and the member standing.
fn compare_under(name: &str, left: &str, right: &str) -> std::process::Output {
    let scratch = Scratch::new(name);
    let write = |file: &str, composer: &str, columns: &str| {
        let load = format!(
            r#"{{"session":"s-karl-1","run":"r","sequence":"0","kind":"load","payload":{{"composer":{composer},"state_member":true}}}}"#
        );
        let path = scratch.0.join(file);
        std::fs::write(&path, load + "\n" + columns).expect("a capture written");
        path
    };
    std::process::Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .arg("compare")
        .arg(write("left.ndjson", left, CERTIFIED))
        .arg(write("right.ndjson", right, REPEAT))
        .output()
        .expect("the binary runs")
}

/// A refusal of the `compare` verb: status 1, nothing on standard output,
/// and the `incomparable` line on standard error.
fn incomparable(out: &std::process::Output) -> String {
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty(), "no verdict on a refusal");
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(stderr.contains("incomparable"), "{stderr}");
    stderr
}

/// **Two captures under one loop file kept at two paths compare, and the
/// verdict says the two paths**, per `weaver-analysis-Spec` section 5 as of
/// 2026-12-24: the loads name one sha256 under two folders, the columns are
/// identical, and the line carries `loop_file` with the sum and each side's
/// path. Two captures naming one path carry no `loop_file`.
///
/// Perturbations: hold the `file` to agree too in `capture::parted` and the
/// first case refuses; write `loop_file` on every verdict and the one-path case
/// carries it. Watched under each.
#[test]
fn two_captures_under_one_loop_file_at_two_paths_compare() {
    let out = compare_under(
        "two-paths",
        &file_loop(PATH_ONE, SUM_ONE),
        &file_loop(PATH_TWO, SUM_ONE),
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("a verdict");
    assert_eq!(v["verdict"], "identical");
    assert!(v["values"].as_u64().is_some_and(|values| values > 0));
    assert_eq!(
        v["loop_file"],
        serde_json::json!({"sha256": SUM_ONE, "left": PATH_ONE, "right": PATH_TWO})
    );

    let out = compare_under(
        "one-path",
        &file_loop(PATH_ONE, SUM_ONE),
        &file_loop(PATH_ONE, SUM_ONE),
    );
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("a verdict");
    assert_eq!(v["verdict"], "identical");
    assert!(v.get("loop_file").is_none(), "one path, no member: {v}");
}

/// **Captures under loop files of other bytes refuse, and the refusal names
/// both sums**, whole, ahead of the token-path check. **Each path is spelled
/// as JSON, quoted**, as `compare-runs` spells it.
///
/// Perturbations: leave the sums out of `capture::parted` and this pair is
/// identical; name one sum in the sentence, or each by its
/// first twelve characters as `Provenance::composer` does, and an assertion
/// below fails; write a path bare and both fail. Watched under each.
#[test]
fn captures_under_loop_files_of_other_bytes_refuse_naming_both_sums() {
    let stderr = incomparable(&compare_under(
        "other-bytes",
        &file_loop(PATH_ONE, SUM_ONE),
        &file_loop(PATH_TWO, SUM_TWO),
    ));
    assert!(
        stderr.contains(&format!(
            r#"the loops differ: sha256 {SUM_ONE} names the left record's loop file at \"{PATH_ONE}\""#
        )),
        "{stderr}"
    );
    assert!(
        stderr.contains(&format!(
            r#"sha256 {SUM_TWO} the right's at \"{PATH_TWO}\","#
        )),
        "{stderr}"
    );
}

/// **A path does not vouch for the bytes under it**: two captures whose
/// loads name one path and two sha256s refuse as two loops, both sums named.
///
/// Perturbation: leave the sums out of `capture::parted` and this pair is
/// identical. Watched.
#[test]
fn one_path_does_not_vouch_for_a_capture_s_loop() {
    let stderr = incomparable(&compare_under(
        "one-path-two-sums",
        &file_loop(PATH_ONE, SUM_ONE),
        &file_loop(PATH_ONE, SUM_TWO),
    ));
    assert!(
        stderr.contains(&format!("the loops differ: sha256 {SUM_ONE} names")),
        "{stderr}"
    );
    assert!(stderr.contains(SUM_TWO), "{stderr}");
}

/// A refusal that names `side`'s file and that no sha256 stands beside it,
/// in the words `compare-runs` says it in.
fn names_the_file_and_no_sum(stderr: &str, side: &str, file: &str) {
    assert!(
        stderr.contains(&format!(
            r#"the {side} record's composer names the file \"{file}\" and no sha256"#
        )),
        "{stderr}"
    );
    assert!(
        stderr.contains("a path does not stand for them"),
        "{stderr}"
    );
    assert!(
        !stderr.contains("older than the fact"),
        "a current composer is no older record: {stderr}"
    );
}

/// **A capture whose loop file has no sum refuses, and its path never stands
/// in**: two captures naming one path and no sum refuse, and so does one
/// beside a capture that names its sum. **The refusal says what the record
/// holds**, the side, the file and that no sha256 stands beside it, as
/// `compare-runs` says it: until 2026-12-24 it called such a record one
/// older than the fact, which was false of a current composer. **A composer
/// that names nothing is said to name nothing**, as of 2026-12-26, beside a
/// composer in which nothing is wrong.
///
/// Perturbations: read a file without its digest as no composer in
/// `Provenance::of` again and the first two cases refuse in the old
/// sentence; drop the check in `compare` and the first pair, equal by binary
/// with no sum to part them, is identical. Each watched.
#[test]
fn a_capture_whose_loop_file_has_no_sum_refuses() {
    let no_sum = format!(r#"{{"binary":"worker","file":"{PATH_ONE}"}}"#);
    let stderr = incomparable(&compare_under("no-sum-both", &no_sum, &no_sum));
    names_the_file_and_no_sum(&stderr, "left", PATH_ONE);
    let stderr = incomparable(&compare_under(
        "no-sum-right",
        &file_loop(PATH_ONE, SUM_ONE),
        &no_sum,
    ));
    names_the_file_and_no_sum(&stderr, "right", PATH_ONE);

    let whole = file_loop(PATH_ONE, SUM_ONE);
    for (name, left, right, side) in [
        ("no-composer-left", "{}", whole.as_str(), "left"),
        (
            "no-binary-right",
            whole.as_str(),
            r#"{"binary":""}"#,
            "right",
        ),
    ] {
        let stderr = incomparable(&compare_under(name, left, right));
        assert!(
            stderr.contains(&format!(
                "the {side} record's composer names no binary, no file and no sha256, so the loop"
            )),
            "{stderr}"
        );
    }
}

/// **An empty `sha256` is no sum**, per `weaver-analysis-Spec` section 5 as
/// of 2026-12-24: two captures whose loads name two paths, each beside an
/// empty `sha256`, refuse as a loop file with no sum does, naming the file,
/// and so do two naming one path. Neither is matched on the empty string,
/// and no verdict carries a `loop_file` whose sum is empty. An empty `file`
/// beside a sum is a path as spelled, which decides nothing: the pair is
/// matched by the sum.
///
/// Perturbation: take the empty string for a sum in `Sum::of` and the first
/// pair is identical with `loop_file` naming an empty sum. Watched under
/// exactly that change.
#[test]
fn an_empty_sum_is_no_sum_for_a_capture() {
    let stderr = incomparable(&compare_under(
        "empty-sum-two-paths",
        &file_loop(PATH_ONE, ""),
        &file_loop("/srv/two/loop/other.py", ""),
    ));
    names_the_file_and_no_sum(&stderr, "left", PATH_ONE);
    let stderr = incomparable(&compare_under(
        "empty-sum-one-path",
        &file_loop(PATH_ONE, ""),
        &file_loop(PATH_ONE, ""),
    ));
    names_the_file_and_no_sum(&stderr, "left", PATH_ONE);
    let stderr = incomparable(&compare_under(
        "empty-sum-right",
        &file_loop(PATH_ONE, SUM_ONE),
        &file_loop(PATH_ONE, ""),
    ));
    names_the_file_and_no_sum(&stderr, "right", PATH_ONE);

    let out = compare_under(
        "empty-path",
        &file_loop("", SUM_ONE),
        &file_loop(PATH_TWO, SUM_ONE),
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("a verdict");
    assert_eq!(
        v["loop_file"],
        serde_json::json!({"sha256": SUM_ONE, "left": "", "right": PATH_TWO})
    );
}

/// **A sum with no `file` beside it is matched by the sum**, per
/// `weaver-analysis-Spec` section 5 as of 2026-12-24, as `compare-runs`
/// matches it: the operator approved matching by the sum alone. Two captures
/// naming one sum and no path compare, with no `loop_file`, there being no
/// two paths to say. One naming a path beside one naming none compares, and
/// the verdict carries the sum and the one path. Two sums with no path
/// refuse as two loops', each `with no path named`, and one beside a
/// compiled loop refuses in the sentence of 2026-09-07, its sum named by its
/// first characters.
///
/// Perturbations: read a sum without its file as no composer in
/// `Provenance::of` again and each of the first two refuses as a record
/// older than the fact; leave `loop_file` off where one side names no path
/// and the second fails. Each watched.
#[test]
fn a_sum_with_no_file_is_matched_by_the_sum_for_a_capture() {
    let sum_alone = |sum: &str| format!(r#"{{"binary":"worker","sha256":"{sum}"}}"#);
    let out = compare_under("sum-alone", &sum_alone(SUM_ONE), &sum_alone(SUM_ONE));
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("a verdict");
    assert_eq!(v["verdict"], "identical");
    assert!(v.get("loop_file").is_none(), "no path, no member: {v}");

    let out = compare_under(
        "sum-alone-right",
        &file_loop(PATH_ONE, SUM_ONE),
        &sum_alone(SUM_ONE),
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("a verdict");
    assert_eq!(v["verdict"], "identical");
    assert_eq!(
        v["loop_file"],
        serde_json::json!({"sha256": SUM_ONE, "left": PATH_ONE})
    );

    let stderr = incomparable(&compare_under(
        "two-sums-alone",
        &sum_alone(SUM_ONE),
        &sum_alone(SUM_TWO),
    ));
    assert!(
        stderr.contains(&format!(
            "the loops differ: sha256 {SUM_ONE} names the left record's loop file with no path named and sha256 {SUM_TWO} the right's with no path named"
        )),
        "{stderr}"
    );

    let stderr = incomparable(&compare_under(
        "sum-alone-beside-compiled",
        &sum_alone(SUM_ONE),
        r#"{"binary":"worker"}"#,
    ));
    assert!(
        stderr.contains(
            "the loops differ: worker reading a loop file with no path named (c3c3c3c3c3c3) composed the left record and worker the right"
        ),
        "{stderr}"
    );
}

/// **A `sha256` that is not 64 lower-case hexadecimal characters is no sum,
/// and the pair refuses naming it**, per `weaver-analysis-Spec` section 5 as
/// of 2026-12-24: a short one, one a character long or short of 64, an
/// upper-case one and one that is no string, each on both sides in one
/// spelling, with a `file` beside it and with none. Two of one spelling are
/// not matched on it. **The case is not folded**: an upper-case spelling
/// beside its lower-case twin refuses as no sum, and is never called
/// another loop's. Each is spelled whole but the one a character long,
/// which is longer than a sum and is spelled by its first 64 (the bound's
/// own test is below).
///
/// Perturbations: take any string that is not empty for a sum, as until
/// that date, and every string here compares; fold the case and the
/// upper-case pair compares; read a `sha256` of another shape as none named
/// and the pairs with no `file` compare. Each watched.
#[test]
fn a_sha256_of_another_shape_is_no_sum_for_a_capture() {
    let upper = SUM_ONE.to_uppercase();
    let whole = |other: String| (other.clone(), other);
    for (at, (other, said)) in [
        whole(r#""c3c3""#.to_string()),
        whole(format!(r#""{}""#, &SUM_ONE[1..])),
        (
            format!(r#""{SUM_ONE}c""#),
            format!(r#"(the first 64 of its 65 characters) "{SUM_ONE}""#),
        ),
        whole(format!(r#""{upper}""#)),
        whole(format!(r#""{}g""#, &SUM_ONE[1..])),
        whole("7".to_string()),
    ]
    .iter()
    .enumerate()
    {
        let escaped = said.replace('"', r#"\""#);
        for (name, composer) in [
            (
                "file",
                format!(r#"{{"binary":"worker","file":"{PATH_ONE}","sha256":{other}}}"#),
            ),
            (
                "alone",
                format!(r#"{{"binary":"worker","sha256":{other}}}"#),
            ),
        ] {
            let stderr = incomparable(&compare_under(
                &format!("other-shape-{name}-{at}"),
                &composer,
                &composer,
            ));
            assert!(
                stderr.contains(&format!(
                    "the left record's composer names the sha256 {escaped}, which is not 64 lowercase hexadecimal characters"
                )),
                "{composer}: {stderr}"
            );
        }
    }
    let stderr = incomparable(&compare_under(
        "upper-beside-lower",
        &file_loop(PATH_ONE, SUM_ONE),
        &file_loop(PATH_ONE, &upper),
    ));
    assert!(
        stderr.contains(&format!(
            r#"the right record's composer names the sha256 \"{upper}\""#
        )),
        "{stderr}"
    );
    assert!(!stderr.contains("two loops'"), "{stderr}");
}

/// The detail of a refusal's `incomparable` line, decoded.
fn detail_of(out: &std::process::Output) -> String {
    let stderr = incomparable(out);
    let line: serde_json::Value = serde_json::from_str(stderr.trim_end()).expect("one JSON line");
    line["incomparable"]
        .as_str()
        .expect("an incomparable line")
        .to_string()
}

/// `compare-runs` over two invented serving runs, `a` under the left
/// composer and `b` under the right, equal in everything else: what that
/// verb answers for a pair of composers, to hold `compare` against.
fn compare_runs_under(name: &str, left: &str, right: &str) -> std::process::Output {
    let scratch = Scratch::new(name);
    let run = |run: &str, composer: &str| {
        let line = |sequence: u8, kind: &str, turn: &str, payload: &str| {
            format!(
                r#"{{"session":"s","run":"{run}",{turn}"sequence":"{sequence}","kind":"{kind}","payload":{payload}}}"#
            ) + "\n"
        };
        let turn = r#""turn":"t-1","#;
        [
            line(0, "load", "", &format!(r#"{{"composer":{composer}}}"#)),
            line(
                1,
                "model.request",
                turn,
                r#"{"rendered":"prompt","sampling":{"seed":7,"generation_seed":11}}"#,
            ),
            line(
                2,
                "model.measurement",
                turn,
                r#"{"weights_hash":"w","output_tokens":[5,6],"entropies":[1.5,2.5]}"#,
            ),
        ]
        .concat()
    };
    let path = scratch.0.join("pair.ndjson");
    std::fs::write(&path, run("a", left) + &run("b", right)).expect("a record written");
    std::process::Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .arg("compare-runs")
        .arg(path)
        .output()
        .expect("the binary runs")
}

/// **A composer's `file` and `sha256` are read whether or not a `binary`
/// stands, and a member that is wrong is named in the words `compare-runs`
/// names it in**, per `weaver-analysis-Spec` section 5 as of 2026-12-24 and
/// this repository's issue #54. A composer with no `binary`, one whose
/// `binary` is empty and one whose `binary` is no string are each read: a
/// `sha256` that is no sum, a `file` that is no string and a `file` with no
/// sum refuse, the member named, where until that date each was called a
/// record older than the fact. **The sentence is `compare-runs`'s own after
/// the words that name the side**, held here by running that verb over the
/// same pair of composers. **What is wrong on either side is said before a
/// composer that names nothing is refused**, as that verb, which asks no
/// `binary`, says it. **Only a composer that names nothing at all, no
/// binary, no file and no sum, is refused for that**, on the Planner's
/// ruling of 2026-12-24, and only where neither side holds a member that is
/// wrong. A member this verb does not read names nothing. These loads say
/// whether the state member stood, so none is older than the fact, on the
/// ruling of 2026-12-26.
///
/// Perturbations: return from `Provenance::of` where no `binary` stands,
/// before the `file` and the `sha256` are read, and every case of the first
/// loop refuses as a record older than the fact; refuse a composer that
/// names nothing ahead of every member and they refuse so again; refuse it
/// after its own side's members and ahead of the other side's and the pairs
/// of the second loop do; drop that refusal and the last pairs, equal in
/// naming nothing, are identical. Each watched.
#[test]
fn a_composer_with_no_binary_is_read_for_its_file_and_its_sum() {
    let good = file_loop(PATH_ONE, SUM_ONE);
    let wrong = [
        (r#""sha256":"zz""#, "sum"),
        (r#""file":7"#, "shape"),
        (r#""file":"/srv/one/loop/main.py""#, "path"),
        (r#""file":7,"sha256":"zz""#, "both"),
    ];
    // The words after those that name the side, which the two verbs share.
    let after = |detail: &str, side: &str| {
        detail
            .strip_prefix(side)
            .unwrap_or_else(|| panic!("{detail} opens with {side}"))
            .to_string()
    };
    for (binary, named) in [
        ("", "absent"),
        (r#""binary":"","#, "empty"),
        (r#""binary":7,"#, "number"),
        (r#""binary":"worker","#, "worker"),
    ] {
        for (members, shape) in &wrong {
            let composer = format!("{{{binary}{members}}}");
            let name = |pair: &str| format!("no-binary-{named}-{shape}-{pair}");
            let runs = after(
                &detail_of(&compare_runs_under(&name("runs"), &composer, &composer)),
                "run a's ",
            );
            assert!(runs.starts_with("composer names the "), "{runs}");
            let both = detail_of(&compare_under(&name("both"), &composer, &composer));
            assert_eq!(after(&both, "the left record's "), runs, "{composer}");
            let right = detail_of(&compare_under(&name("right"), &good, &composer));
            assert_eq!(after(&right, "the right record's "), runs, "{composer}");
        }
    }

    // Beside a composer that names no binary and holds nothing wrong, the
    // other side's member is said, on either side, as `compare-runs` says it.
    for (none, named) in [
        ("{}", "absent"),
        (r#"{"binary":""}"#, "empty"),
        (r#"{"binary":7}"#, "number"),
    ] {
        for (members, shape) in &wrong {
            let composer = format!(r#"{{"binary":"worker",{members}}}"#);
            let name = |pair: &str| format!("beside-{named}-{shape}-{pair}");
            let runs = detail_of(&compare_runs_under(&name("runs-l"), none, &composer));
            let said = detail_of(&compare_under(&name("left"), none, &composer));
            assert_eq!(
                after(&said, "the right record's "),
                after(&runs, "run b's "),
                "{none} beside {composer}"
            );
            let runs = detail_of(&compare_runs_under(&name("runs-r"), &composer, none));
            let said = detail_of(&compare_under(&name("right"), &composer, none));
            assert_eq!(
                after(&said, "the left record's "),
                after(&runs, "run a's "),
                "{composer} beside {none}"
            );
        }
    }

    // Nothing wrong on either side, and nothing named: a composer that names
    // no binary, no file and no sum names no composer, the left first.
    let unnamed = |side: &str| {
        format!(
            "the {side} record's composer names no binary, no file and no sha256, so the loop that composed it cannot be known"
        )
    };
    let summed = format!(r#"{{"sha256":"{SUM_ONE}"}}"#);
    for (at, (left, right, side)) in [
        ("{}", "{}", "left"),
        (r#"{"binary":""}"#, r#"{"binary":""}"#, "left"),
        (r#"{"binary":7}"#, good.as_str(), "left"),
        (
            r#"{"binary":null,"file":null,"sha256":""}"#,
            summed.as_str(),
            "left",
        ),
        (r#"{"runtime":"3.12"}"#, good.as_str(), "left"),
        (good.as_str(), "{}", "right"),
        (summed.as_str(), r#"{"binary":""}"#, "right"),
    ]
    .iter()
    .enumerate()
    {
        let out = compare_under(&format!("no-binary-clean-{at}"), left, right);
        assert_eq!(detail_of(&out), unnamed(side), "{left} beside {right}");
    }
}

/// **A composer that names a sum and no `binary` is compared by the sum, as
/// `compare-runs` compares it**, per `weaver-analysis-Spec` section 5 on the
/// Planner's ruling of 2026-12-24. Only a composer naming nothing at all is
/// refused for that (above). Two such composers over one sum are
/// identical, with `loop_file` as that verb writes it, where until that date
/// `compare` refused them as records older than the fact. **The `binary`
/// member still has to agree, as it does there**: a binary on one side
/// alone refuses, and so do two spellings of what is no name, an absent one
/// beside an empty one among them, in that verb's sentence with its own
/// close, each side spelled as that verb spells it. Two sums refuse as two
/// loops', and a sum with no binary beside a compiled loop refuses in the
/// sentence of 2026-09-07, the composer with no binary said in words.
///
/// Perturbations: refuse every composer with no binary as older than the
/// fact, as until that date, and the first loop fails; leave the `binary`
/// out of the members `capture::parted` holds to agree and the second
/// loop's pairs are identical; spell a member that is a string bare and
/// the sentence parts from that verb's; say a composer with no binary by
/// its empty name and the sentence beside a compiled loop opens on no
/// composer. Each watched.
#[test]
fn a_composer_that_names_a_sum_and_no_binary_compares_by_the_sum() {
    let good = file_loop(PATH_ONE, SUM_ONE);
    let with = |binary: &str, rest: &str| format!("{{{binary}{rest}}}");
    let sum = format!(r#""sha256":"{SUM_ONE}""#);
    let at = |path: &str| format!(r#""file":"{path}","sha256":"{SUM_ONE}""#);
    let verdict_of = |out: &std::process::Output| -> serde_json::Value {
        assert_eq!(
            out.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice(&out.stdout).expect("a verdict")
    };

    for (pair, (left, right)) in [
        (with("", &sum), with("", &sum)),
        (with(r#""binary":"","#, &sum), with(r#""binary":"","#, &sum)),
        (
            with(r#""binary":7,"#, &at(PATH_ONE)),
            with(r#""binary":7,"#, &at(PATH_TWO)),
        ),
        (with("", &at(PATH_ONE)), with("", &sum)),
    ]
    .iter()
    .enumerate()
    {
        let ours = verdict_of(&compare_under(&format!("by-sum-{pair}"), left, right));
        let runs = verdict_of(&compare_runs_under(
            &format!("by-sum-runs-{pair}"),
            left,
            right,
        ));
        assert_eq!(ours["verdict"], "identical", "{left} beside {right}");
        assert_eq!(runs["verdict"], "identical", "{left} beside {right}");
        assert_eq!(
            ours.get("loop_file"),
            runs.get("loop_file"),
            "{left} beside {right}"
        );
    }
    let two_paths = verdict_of(&compare_under(
        "by-sum-two-paths",
        &with(r#""binary":7,"#, &at(PATH_ONE)),
        &with(r#""binary":7,"#, &at(PATH_TWO)),
    ));
    assert_eq!(
        two_paths["loop_file"],
        serde_json::json!({"sha256": SUM_ONE, "left": PATH_ONE, "right": PATH_TWO})
    );

    // One sum, and a `binary` member that differs: `compare-runs`'s sentence,
    // with this verb's side words and its close.
    for (pair, (left, right, said)) in [
        (
            with("", &sum),
            good.clone(),
            r#"absent on the left record and "worker" on the right"#,
        ),
        (
            good.clone(),
            with(r#""binary":"","#, &at(PATH_TWO)),
            r#""worker" on the left record and "" on the right"#,
        ),
        (
            with(r#""binary":"","#, &sum),
            with(r#""binary":7,"#, &sum),
            r#""" on the left record and 7 on the right"#,
        ),
        (
            with("", &sum),
            with(r#""binary":"","#, &sum),
            r#"absent on the left record and "" on the right"#,
        ),
        (
            with(r#""binary":null,"#, &sum),
            with("", &sum),
            "null on the left record and absent on the right",
        ),
        (
            with(r#""binary":"absent","#, &sum),
            with("", &sum),
            r#""absent" on the left record and absent on the right"#,
        ),
    ]
    .iter()
    .enumerate()
    {
        let ours = detail_of(&compare_under(&format!("binary-{pair}"), left, right));
        assert_eq!(
            ours,
            format!(
                "the composers differ at binary: {said}, over one loop file by its sha256, so the prompts are two composers' and no disagreement below is the engine's"
            ),
            "{left} beside {right}"
        );
        let runs = detail_of(&compare_runs_under(
            &format!("binary-runs-{pair}"),
            left,
            right,
        ));
        assert_eq!(
            ours,
            runs.replace(" on the left run and ", " on the left record and ")
                + " and no disagreement below is the engine's",
            "{left} beside {right}"
        );
    }

    let other_sum = format!(r#"{{"sha256":"{SUM_TWO}"}}"#);
    let ours = detail_of(&compare_under(
        "no-binary-two-sums",
        &with("", &sum),
        &other_sum,
    ));
    assert!(
        ours.starts_with(&format!(
            "the loops differ: sha256 {SUM_ONE} names the left record's loop file with no path named and sha256 {SUM_TWO} the right's with no path named"
        )),
        "{ours}"
    );
    for (pair, (left, said)) in [
        (
            with("", &sum),
            "a composer with no binary reading a loop file with no path named (c3c3c3c3c3c3)",
        ),
        (
            with(r#""binary":7,"#, &at(PATH_ONE)),
            r#"a composer with the binary 7 reading "/srv/one/loop/main.py" (c3c3c3c3c3c3)"#,
        ),
        (
            with(r#""binary":"","#, &sum),
            r#"a composer with the binary "" reading a loop file with no path named (c3c3c3c3c3c3)"#,
        ),
    ]
    .iter()
    .enumerate()
    {
        let ours = detail_of(&compare_under(
            &format!("no-binary-beside-compiled-{pair}"),
            left,
            r#"{"binary":"worker"}"#,
        ));
        assert_eq!(
            ours,
            format!(
                "the loops differ: {said} composed the left record and worker the right, so the prompts are two loops' and no disagreement below is the engine's"
            )
        );
        let runs = detail_of(&compare_runs_under(
            &format!("no-binary-beside-compiled-runs-{pair}"),
            left,
            r#"{"binary":"worker"}"#,
        ));
        assert!(runs.starts_with("the composers differ: "), "{runs}");
    }
}

/// **A composer that is no object refuses in both verbs, named**, per
/// `weaver-analysis-Spec` section 5 on the Planner's ruling of 2026-12-24:
/// a number, a boolean, a string and a list each refuse, on either side, in
/// one sentence after the words that name the side, spelled by no more than
/// 64 characters. Until that date `compare` called such a record older than
/// the fact and `compare-runs` matched two of them whole, so two alike
/// compared. **It is said ahead of any member**, the left side's first, a
/// member that is wrong on the other side among them. **A `null` is no
/// composer**, as an absent one is, and both verbs say so.
///
/// Perturbations: read a composer that is no object as an object that holds
/// nothing and `compare` calls each older than the fact; drop the check in
/// `compare` and it does the same; say a member that is wrong first and the
/// pair with one on the left names it; keep a `null` as a composer and it
/// is refused as no object. Each watched. `compare-runs`'s half is watched
/// in `tests/runs.rs`.
#[test]
fn a_composer_that_is_no_object_refuses_for_a_capture() {
    let good = file_loop(PATH_ONE, SUM_ONE);
    let wrong = r#"{"binary":"worker","sha256":"zz"}"#;
    let long = format!(r#""{}""#, "w".repeat(5000));
    for (at, (other, said)) in [
        ("7", "7".to_string()),
        ("true", "true".to_string()),
        (r#""worker""#, r#""worker""#.to_string()),
        (r#"["worker"]"#, r#"["worker"]"#.to_string()),
        (
            long.as_str(),
            format!(
                r#"(the first 64 of its 5000 characters) "{}""#,
                "w".repeat(64)
            ),
        ),
    ]
    .iter()
    .enumerate()
    {
        let close = format!(
            "composer is {said}, which is not an object, so it names no loop and is not one this crate reads"
        );
        for (name, left, right, side, run) in [
            ("both", *other, *other, "left", "a"),
            ("left", *other, good.as_str(), "left", "a"),
            ("right", good.as_str(), *other, "right", "b"),
            ("beside-wrong", *other, wrong, "left", "a"),
            ("after-wrong", wrong, *other, "right", "b"),
        ] {
            let ours = detail_of(&compare_under(
                &format!("no-object-{name}-{at}"),
                left,
                right,
            ));
            assert_eq!(
                ours,
                format!("the {side} record's {close}"),
                "{left} | {right}"
            );
            let runs = detail_of(&compare_runs_under(
                &format!("no-object-runs-{name}-{at}"),
                left,
                right,
            ));
            assert_eq!(runs, format!("run {run}'s {close}"), "{left} | {right}");
        }
    }
    let ours = detail_of(&compare_under("no-object-null", "null", "7"));
    assert_eq!(
        ours,
        "the left record's load names no composer, so the loop that composed it cannot be known"
    );
    let runs = detail_of(&compare_runs_under("no-object-null-runs", "null", "7"));
    assert_eq!(
        runs,
        "run a's load names no composer, so the loop that composed it cannot be known"
    );
}

/// **`compare` bounds what it spells of a member that is wrong as
/// `compare-runs` does**, per `weaver-analysis-Spec` section 5 as of
/// 2026-12-24: a `sha256` of 5,000 characters is spelled by its first 64
/// with its length, and so is a `file` that is a long list, in that verb's
/// words after those that name the side. The cut itself is watched in
/// `tests/runs.rs` and in `src/capture.rs`.
///
/// Perturbation: spell the member whole and both cases fail. Watched under
/// exactly that change.
#[test]
fn a_refusal_spells_a_bounded_part_of_a_member_for_a_capture() {
    let long = format!(r#"{{"binary":"worker","sha256":"{}"}}"#, "c".repeat(5000));
    let out = compare_under("bounded-sum", &long, &long);
    assert_eq!(
        detail_of(&out),
        format!(
            r#"the left record's composer names the sha256 (the first 64 of its 5000 characters) "{}", which is not 64 lowercase hexadecimal characters, so the bytes of its loop are not named"#,
            "c".repeat(64)
        )
    );
    assert!(out.stderr.len() < 300, "{} bytes", out.stderr.len());
    let runs = detail_of(&compare_runs_under("bounded-sum-runs", &long, &long));
    assert_eq!(
        detail_of(&out).strip_prefix("the left record's "),
        runs.strip_prefix("run a's "),
        "both verbs say it alike"
    );

    let numbers = serde_json::json!((0..300).collect::<Vec<u32>>()).to_string();
    let listed = format!(r#"{{"binary":"worker","file":{numbers},"sha256":"{SUM_ONE}"}}"#);
    assert_eq!(
        detail_of(&compare_under("bounded-file", &listed, &listed)),
        format!(
            "the left record's composer names the file (the first 64 of its {} characters) {}, which is not a string, so it is not a path and the composer is not one this crate reads",
            numbers.len(),
            &numbers[..64]
        )
    );
}

/// **A `file` is a path only where it is a string, for a capture too**, per
/// `weaver-analysis-Spec` section 5 as of 2026-12-24: a number, a boolean, a
/// list and an object each refuse, named as spelled, on either side, with a
/// sum beside it and with none, in the words `compare-runs` says it in.
/// Until that date this verb read such a `file` as none named, so two such
/// captures compared, with a sum and with none. **A `null` names none**, as
/// an absent `file` does: beside a sum the pair is matched by the sum.
///
/// Perturbations: read a `file` that is no string as none named again, in
/// `Provenance::of`, and this fails at the first pair, which compares; drop
/// the check in `compare` and it fails the same way; refuse a `null` as
/// another shape and the last pair refuses. Each watched.
#[test]
fn a_file_that_is_no_string_refuses_for_a_capture() {
    for (at, other) in [
        "7",
        "true",
        r#"["/srv/one/loop/main.py"]"#,
        r#"{"path":"p"}"#,
    ]
    .iter()
    .enumerate()
    {
        let escaped = other.replace('"', r#"\""#);
        let named = |side: &str| {
            format!(
                "the {side} record's composer names the file {escaped}, which is not a string, so it is not a path and the composer is not one this crate reads"
            )
        };
        let alone = format!(r#"{{"binary":"worker","file":{other}}}"#);
        let summed = format!(r#"{{"binary":"worker","file":{other},"sha256":"{SUM_ONE}"}}"#);
        for (name, composer) in [("alone", &alone), ("summed", &summed)] {
            let name = format!("file-shape-{name}-{at}");
            let stderr = incomparable(&compare_under(&name, composer, composer));
            assert!(stderr.contains(&named("left")), "{composer}: {stderr}");
        }
        let stderr = incomparable(&compare_under(
            &format!("file-shape-right-{at}"),
            &file_loop(PATH_ONE, SUM_ONE),
            &summed,
        ));
        assert!(stderr.contains(&named("right")), "{summed}: {stderr}");
    }
    let null = format!(r#"{{"binary":"worker","file":null,"sha256":"{SUM_ONE}"}}"#);
    let out = compare_under("file-null", &null, &file_loop(PATH_ONE, SUM_ONE));
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let line = String::from_utf8_lossy(&out.stdout);
    assert!(
        line.contains(&format!(
            r#""loop_file":{{"right":"{PATH_ONE}","sha256":"{SUM_ONE}"}}"#
        )),
        "{line}"
    );
}

/// **The binary still has to agree**: two captures under one loop file's
/// sum and two binaries refuse, named as two composers and never as two
/// loops, since the bytes are one file's. **Each binary is spelled as JSON,
/// quoted**, as `compare-runs` spells a member, from 2026-12-24: it was
/// spelled bare, and a binary named `absent` read as none.
///
/// Perturbations: leave the `binary` out of the members `capture::parted`
/// holds to agree and this pair is identical; spell the two bare again and
/// the sentence is not this one. Watched under each.
#[test]
fn one_loop_file_under_two_binaries_refuses() {
    let other = file_loop(PATH_TWO, SUM_ONE).replace(r#""worker""#, r#""another""#);
    let detail = detail_of(&compare_under(
        "two-binaries",
        &file_loop(PATH_ONE, SUM_ONE),
        &other,
    ));
    assert_eq!(
        detail,
        r#"the composers differ at binary: "worker" on the left record and "another" on the right, over one loop file by its sha256, so the prompts are two composers' and no disagreement below is the engine's"#
    );
    assert!(!detail.contains("two loops'"), "one loop file: {detail}");
}

/// **`compare` and `compare-runs` part two composers by one rule**, per
/// `weaver-analysis-Spec` section 5 on the Planner's rulings of 2026-12-24:
/// every member of a composer but the `file` has to agree, with a `binary`
/// and without one, a member this crate does not know among them, and a
/// member is matched by its value. Until that date `compare` read the
/// `binary` and the `sha256` alone, so two composers that differed at a
/// `runtime` compared there and refused in `compare-runs`: a match that was
/// false.
///
/// **Held over a grid.** Every ordered pair of 243 composers is asked of
/// both, in process: nine `binary` members, none, two that are no name and
/// alike by value, a list, and three names, one of them `absent`; no
/// `file` or one of two paths; no `runtime` or one of two; no sum or one of
/// two. **Where `compare-runs` refuses, `compare` refuses**, and no pair
/// compares in `compare` that does not compare in `compare-runs`. **The one
/// place the two part is a composer that names nothing**, no name, no file
/// and no sum, which `compare` refuses for that: two such
/// composers that are equal compare in `compare-runs`. **Where both refuse
/// and neither names nothing, the sentence is one** after the words that
/// name the side, with `compare`'s own close. A pair that names no sum on
/// both sides keeps `compare`'s sentence of 2026-09-07 where that tells the
/// two apart, and is spelled whole as `compare-runs` spells it where it
/// does not.
///
/// Perturbations: read the `binary` and the `sha256` alone in
/// `capture::parted`, as `compare` did, and the pairs that differ at a
/// `runtime` are a false match; match a member by its text and `0.0`
/// parts from `-0.0`; hold the `file` to agree and one loop file at two
/// paths refuses; pass every pair that names no sum on both sides and two
/// compiled loops that differ at a `runtime` compare; say the sentence of
/// 2026-09-07 of every such pair and one binary is said to differ from
/// itself; spell a member that is a string bare and a binary named `absent`
/// is not told from none. Each watched.
#[test]
fn the_two_verbs_part_two_composers_by_one_rule() {
    use weaver_analysis::stream::Reader;
    use weaver_analysis::{RunComparison, compare_runs};

    const CLOSE: &str = " and no disagreement below is the engine's";
    let capture = |composer: &str| {
        Capture::of(&parse_record(&format!(
            concat!(
                r#"{{"session":"s","run":"r","sequence":"0","kind":"load","payload":{{"composer":{composer},"state_member":true}}}}"#,
                "\n",
                r#"{{"session":"s","run":"r","turn":"t-1","sequence":"1","kind":"residual.column","payload":{{"position":4,"values":[[1.0,2.0],[3.0,4.0]]}}}}"#,
                "\n",
                r#"{{"session":"s","run":"r","turn":"t-1","sequence":"2","kind":"model.measurement","payload":{{"output_tokens":[5]}}}}"#,
                "\n"
            ),
            composer = composer
        )))
    };
    let held = |run: &str, composer: &str| {
        let mut collector = weaver_analysis::runs::Collector::default();
        for line in [
            format!(
                r#"{{"session":"s","run":"{run}","sequence":"0","kind":"load","payload":{{"composer":{composer}}}}}"#
            ),
            format!(
                r#"{{"session":"s","run":"{run}","turn":"t-1","sequence":"1","kind":"model.request","payload":{{"rendered":"prompt","sampling":{{"seed":7,"generation_seed":11}}}}}}"#
            ),
            format!(
                r#"{{"session":"s","run":"{run}","turn":"t-1","sequence":"2","kind":"model.measurement","payload":{{"weights_hash":"w","output_tokens":[5,6],"entropies":[1.5,2.5]}}}}"#
            ),
        ] {
            collector.line(&line);
        }
        collector.runs.pop().expect("one run")
    };
    let ours = |left: &Capture, right: &Capture| match compare(left, right) {
        Comparison::Incomparable { detail } => Some(detail),
        Comparison::Identical { .. } => None,
        other => panic!("two captures of one column: {other:?}"),
    };
    let theirs = |left: &weaver_analysis::runs::Held, right: &weaver_analysis::runs::Held| {
        match compare_runs(left, right) {
            RunComparison::Incomparable { detail } => Some(detail),
            RunComparison::Identical { .. } => None,
            other => panic!("two runs of one generation: {other:?}"),
        }
    };
    // `compare-runs`'s sentence in `compare`'s words: the side, and the
    // close of a sentence that says two loops or two composers.
    let in_our_words = |theirs: &str| {
        let said = theirs
            .replace("run a's", "the left record's")
            .replace("run b's", "the right record's")
            .replace("left run", "left record");
        if said.starts_with("the loops differ: ") || said.starts_with("the composers differ") {
            said + CLOSE
        } else {
            said
        }
    };
    let unnamed = |side: &str| {
        format!(
            "the {side} record's composer names no binary, no file and no sha256, so the loop that composed it cannot be known"
        )
    };

    // Each composer with its members in the order of their names, as
    // `compare` spells a composer whole, and whether it names nothing.
    let mut composers = Vec::new();
    for binary in [
        None,
        Some(r#""""#),
        Some("0.0"),
        Some("-0.0"),
        Some(r#"["w"]"#),
        Some(r#""one""#),
        Some(r#""two""#),
        Some(r#""absent""#),
        Some("7"),
    ] {
        for file in [None, Some(PATH_ONE), Some(PATH_TWO)] {
            for runtime in [None, Some("x"), Some("y")] {
                for sum in [None, Some(SUM_ONE), Some(SUM_TWO)] {
                    let members: Vec<String> = [
                        binary.map(|binary| format!(r#""binary":{binary}"#)),
                        file.map(|file| format!(r#""file":"{file}""#)),
                        runtime.map(|runtime| format!(r#""runtime":"{runtime}""#)),
                        sum.map(|sum| format!(r#""sha256":"{sum}""#)),
                    ]
                    .into_iter()
                    .flatten()
                    .collect();
                    let named = binary.is_some_and(|b| b.starts_with('"') && b.len() > 2);
                    let wrong = file.is_some() && sum.is_none();
                    composers.push((
                        format!("{{{}}}", members.join(",")),
                        !named && file.is_none() && sum.is_none(),
                        wrong,
                    ));
                }
            }
        }
    }
    assert_eq!(composers.len(), 243);
    let captures: Vec<Capture> = composers.iter().map(|(c, _, _)| capture(c)).collect();
    let [lefts, rights] = ["a", "b"].map(|run| {
        composers
            .iter()
            .map(|(composer, _, _)| held(run, composer))
            .collect::<Vec<_>>()
    });

    let (mut compared, mut at_runtime, mut whole, mut nothing) = (0, 0, 0, 0);
    for (l, (left, left_nothing, left_wrong)) in composers.iter().enumerate() {
        for (r, (right, right_nothing, right_wrong)) in composers.iter().enumerate() {
            let ours = ours(&captures[l], &captures[r]);
            let theirs = theirs(&lefts[l], &rights[r]);
            let pair = format!("{left} beside {right}");
            // A composer that names nothing, where no member is wrong on
            // either side: refused for that, the left side's first.
            if (*left_nothing || *right_nothing) && !(*left_wrong || *right_wrong) {
                let side = if *left_nothing { "left" } else { "right" };
                assert_eq!(ours, Some(unnamed(side)), "{pair}");
                if theirs.is_none() {
                    let value = |composer: &str| {
                        serde_json::from_str::<serde_json::Value>(composer).expect("a composer")
                    };
                    assert_eq!(
                        value(left),
                        value(right),
                        "two that name nothing, and equal"
                    );
                    nothing += 1;
                }
                continue;
            }
            match (ours, theirs) {
                (None, None) => compared += 1,
                (None, Some(theirs)) => panic!("a false match: {pair}: {theirs}"),
                (Some(ours), None) => panic!("{pair} compares in compare-runs: {ours}"),
                (Some(ours), Some(theirs)) => {
                    let said = in_our_words(&theirs);
                    if ours == said {
                        at_runtime += usize::from(ours.contains("differ at runtime: "));
                        whole += usize::from(ours.starts_with("the composers differ: "));
                        continue;
                    }
                    // No sum on both sides, and the binary or the loop file
                    // tells the two apart: the sentence of 2026-09-07.
                    assert!(
                        theirs.starts_with("the composers differ: ")
                            && ours.starts_with("the loops differ: ")
                            && !ours.starts_with("the loops differ: sha256 ")
                            && ours.ends_with(&format!("two loops'{CLOSE}")),
                        "{pair}: {ours} | {theirs}"
                    );
                    let (left, right) = ours["the loops differ: ".len()..]
                        .split_once(" composed the left record and ")
                        .expect("two composers said");
                    let right = right.split_once(" the right, ").expect("the right's").0;
                    assert_ne!(left, right, "{pair}: one thing said of both");
                }
            }
        }
    }
    // The grid met each kind: pairs that compare, pairs one sum holds that
    // part at the member this crate does not know, pairs spelled whole, and
    // the equal pairs that name nothing.
    // Six binaries are no name, and two of them are one value: eight equal
    // pairs with no file and no sum, under each of three runtimes.
    assert_eq!(nothing, 8 * 3);
    // What compares: over one sum, eleven pairs of binaries equal by value,
    // under one runtime of three and one sum of two, each side at any of
    // three files; and with no sum, three names under three runtimes.
    assert_eq!(compared, 11 * 3 * 2 * 9 + 3 * 3);
    assert!(
        compared > 0 && at_runtime > 0 && whole > 0,
        "{compared} {at_runtime} {whole}"
    );

    // The same through the binary, for the pairs that were a false match.
    let sum = format!(r#""sha256":"{SUM_ONE}""#);
    for (name, left, right, said) in [
        (
            "no-binary",
            format!(r#"{{"runtime":"3.11",{sum}}}"#),
            format!(r#"{{"runtime":"3.12",{sum}}}"#),
            r#"the composers differ at runtime: "3.11" on the left record and "3.12" on the right, over one loop file by its sha256, so the prompts are two composers'"#,
        ),
        (
            "one-binary",
            format!(r#"{{"binary":"worker","runtime":"3.11",{sum}}}"#),
            format!(r#"{{"binary":"worker",{sum}}}"#),
            r#"the composers differ at runtime: "3.11" on the left record and absent on the right, over one loop file by its sha256, so the prompts are two composers'"#,
        ),
        (
            "compiled",
            r#"{"binary":"worker","runtime":"3.11"}"#.to_string(),
            r#"{"binary":"worker","runtime":"3.12"}"#.to_string(),
            r#"the composers differ: {"binary":"worker","runtime":"3.11"} composed the left record and {"binary":"worker","runtime":"3.12"} the right, so the prompts are two loops'"#,
        ),
        (
            "named-absent",
            format!(r#"{{"binary":"absent",{sum}}}"#),
            format!(r#"{{{sum}}}"#),
            r#"the composers differ at binary: "absent" on the left record and absent on the right, over one loop file by its sha256, so the prompts are two composers'"#,
        ),
    ] {
        let ours = detail_of(&compare_under(&format!("one-rule-{name}"), &left, &right));
        assert_eq!(ours, format!("{said}{CLOSE}"), "{left} beside {right}");
        let runs = detail_of(&compare_runs_under(
            &format!("one-rule-runs-{name}"),
            &left,
            &right,
        ));
        assert_eq!(ours, in_our_words(&runs), "{left} beside {right}");
    }
    for (name, left, right) in [
        (
            "zero",
            format!(r#"{{"binary":0.0,{sum}}}"#),
            format!(r#"{{"binary":-0.0,{sum}}}"#),
        ),
        (
            "keys",
            format!(r#"{{"binary":{{"a":1,"b":2}},{sum}}}"#),
            format!(r#"{{{sum},"binary":{{"b":2,"a":1}}}}"#),
        ),
    ] {
        for out in [
            compare_under(&format!("one-rule-{name}"), &left, &right),
            compare_runs_under(&format!("one-rule-runs-{name}"), &left, &right),
        ] {
            assert_eq!(out.status.code(), Some(0), "{left} beside {right}");
            let verdict: serde_json::Value =
                serde_json::from_slice(&out.stdout).expect("a verdict");
            assert_eq!(verdict["verdict"], "identical", "{left} beside {right}");
        }
    }
}

/// A third invented sum, and the invented folders of two agents' laid loops.
const SUM_THREE: &str = "e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5";
const LAID_ONE: &str = "/srv/one/loop";
const LAID_TWO: &str = "/srv/two/loop";

/// One entry of a load's `loops`, as the agent writes one: the loop `name`
/// at `<folder>/<name>.py`.
fn laid(name: &str, folder: &str, sum: &str, cap: u8) -> String {
    format!(
        r#"{{"name":"{name}","file":"{folder}/{name}.py","sha256":"{sum}","max_decodes":{cap}}}"#
    )
}

/// A load's `loops` of the entries given.
fn list(entries: &[&str]) -> String {
    format!("[{}]", entries.join(","))
}

/// The `compare` verb over the two column fixtures, each behind a `load`
/// naming the composer given, the member standing, and the `loops` given,
/// spliced as spelled, and no `loops` where none is given. `change` is made
/// to the right capture's columns.
fn laid_changed(
    left: (&str, Option<&str>),
    right: (&str, Option<&str>),
    change: impl Fn(&str) -> String,
) -> std::process::Output {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let scratch = Scratch::new(&format!("laid-{}", NEXT.fetch_add(1, Ordering::Relaxed)));
    let write = |file: &str, (composer, loops): (&str, Option<&str>), columns: &str| {
        let loops = loops.map_or(String::new(), |loops| format!(r#","loops":{loops}"#));
        let load = format!(
            r#"{{"session":"s-karl-1","run":"r","sequence":"0","kind":"load","payload":{{"composer":{composer}{loops},"state_member":true}}}}"#
        );
        let path = scratch.0.join(file);
        std::fs::write(&path, load + "\n" + columns).expect("a capture written");
        path
    };
    std::process::Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .arg("compare")
        .arg(write("left.ndjson", left, CERTIFIED))
        .arg(write("right.ndjson", right, &change(REPEAT)))
        .output()
        .expect("the binary runs")
}

fn laid_under(left: (&str, Option<&str>), right: (&str, Option<&str>)) -> std::process::Output {
    laid_changed(left, right, str::to_string)
}

/// The same pair under two compiled loops, so only the `loops` can part it.
fn laid_pair(left: Option<&str>, right: Option<&str>) -> std::process::Output {
    let compiled = r#"{"binary":"worker"}"#;
    laid_under((compiled, left), (compiled, right))
}

/// The sentence of a refusal: status 1, nothing on standard output, and one
/// `incomparable` line on standard error, whose text this is.
fn detail(out: &std::process::Output) -> String {
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty(), "no verdict on a refusal");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let line: serde_json::Value =
        serde_json::from_str(stderr.trim_end()).unwrap_or_else(|_| panic!("one line: {stderr}"));
    line["incomparable"]
        .as_str()
        .unwrap_or_else(|| panic!("an incomparable line: {stderr}"))
        .to_string()
}

/// The verdict line of a pair that was not refused.
fn laid_verdict(out: &std::process::Output) -> serde_json::Value {
    serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|_| panic!("a verdict: {}", String::from_utf8_lossy(&out.stderr)))
}

/// **Two captures whose loads laid one set of loops compare**, per
/// `weaver-analysis-Spec` section 5 as of 2026-12-24 on the planning seat's
/// ruling of that date: every laid loop agrees by its name, its sha256 and
/// its cap, at one path, so the verdict is the one the pair had with no
/// `loops` and carries no `laid_loop_files`. **The member is known**: no
/// line on standard error names it as dropped. **Two loads that name no
/// laid loop compare as before**, an absent `loops`, a `null` and an empty
/// list each naming none.
///
/// Perturbations: refuse every pair that names a laid loop and the first
/// case refuses; take `loops` from the known members of a `load` and the
/// line names it; write `laid_loop_files` on every verdict and the first
/// case carries one; refuse an empty list, or a `null`, as another shape and
/// a case of the loop refuses. Each watched.
#[test]
fn captures_that_laid_one_set_of_loops_compare() {
    let both = list(&[
        &laid("default", LAID_ONE, SUM_ONE, 8),
        &laid("triage", LAID_ONE, SUM_TWO, 3),
    ]);
    let out = laid_pair(Some(&both), Some(&both));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{stderr}");
    assert!(!stderr.contains("loops"), "the member is known: {stderr}");
    let v = laid_verdict(&out);
    assert_eq!(v["verdict"], "identical");
    assert!(v.get("laid_loop_files").is_none(), "one path each: {v}");
    assert!(v.get("loop_file").is_none(), "{v}");

    for (left, right) in [
        (None, None),
        (Some("[]"), None),
        (Some("null"), Some("[]")),
        (Some("[]"), Some("[]")),
    ] {
        let out = laid_pair(left, right);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(0), "{left:?} {right:?}: {stderr}");
        let v = laid_verdict(&out);
        assert_eq!(v["verdict"], "identical", "{left:?} {right:?}");
        assert!(v.get("laid_loop_files").is_none(), "{v}");
    }
}

/// **A laid loop of other bytes refuses, naming the loop and both sums**,
/// whole, though the composers agree: until 2026-12-24 such a pair was
/// compared, since neither verb read `loops`. Each side's path is said, or
/// that it names none, and **one path does not vouch for other bytes**.
///
/// Perturbations: compare the composer alone again and each pair here is
/// identical; match the laid loops by their paths and the last is; leave a
/// sum or the name out of the sentence and the assertion fails. Each
/// watched.
#[test]
fn a_laid_loop_of_other_bytes_refuses_naming_it_and_both_sums_for_a_capture() {
    let default = laid("default", LAID_ONE, SUM_ONE, 8);
    let left = list(&[&default, &laid("triage", LAID_ONE, SUM_TWO, 3)]);
    let right = list(&[&default, &laid("triage", LAID_TWO, SUM_THREE, 3)]);
    assert_eq!(
        detail(&laid_pair(Some(&left), Some(&right))),
        format!(
            r#"the laid loops differ at "triage": sha256 {SUM_TWO} names the left record's loop file at "{LAID_ONE}/triage.py" and sha256 {SUM_THREE} the right's at "{LAID_TWO}/triage.py", so the turns it composes are two loops'"#
        )
    );
    let unplaced = |sum: &str| format!(r#"[{{"name":"default","sha256":"{sum}"}}]"#);
    assert_eq!(
        detail(&laid_pair(
            Some(&unplaced(SUM_ONE)),
            Some(&unplaced(SUM_TWO))
        )),
        format!(
            r#"the laid loops differ at "default": sha256 {SUM_ONE} names the left record's loop file with no path named and sha256 {SUM_TWO} the right's with no path named, so the turns it composes are two loops'"#
        )
    );
    let one_path = list(&[&default, &laid("triage", LAID_ONE, SUM_THREE, 3)]);
    assert!(
        detail(&laid_pair(Some(&left), Some(&one_path)))
            .starts_with(r#"the laid loops differ at "triage": sha256 "#)
    );
}

/// **A loop laid on one side alone refuses, naming it and the side**: the
/// loops are matched by name, so a load that lays a loop the other does not
/// parts the two. **A name decides beside the sum**: one file's bytes laid
/// under two names are two loops laid, since a route names a loop by its
/// name.
///
/// Perturbations: compare only the loops both sides name and every pair
/// here is identical; turn the sides in the sentence and each assertion
/// fails. Each watched.
#[test]
fn a_loop_laid_on_one_side_alone_refuses_for_a_capture() {
    let only = |lays: &str, none: &str, name: &str| {
        format!(
            r#"the laid loops differ: the {lays} record's load lays the loop "{name}" and the {none} record's lays none of that name, so the two laid two sets of loops"#
        )
    };
    let default = laid("default", LAID_ONE, SUM_ONE, 8);
    let two = list(&[&default, &laid("triage", LAID_ONE, SUM_TWO, 3)]);
    let one = list(&[&default]);
    assert_eq!(
        detail(&laid_pair(Some(&two), Some(&one))),
        only("left", "right", "triage")
    );
    assert_eq!(
        detail(&laid_pair(Some(&one), Some(&two))),
        only("right", "left", "triage")
    );
    let alpha = list(&[&laid("alpha", LAID_ONE, SUM_ONE, 8)]);
    let beta = list(&[&laid("beta", LAID_ONE, SUM_ONE, 8)]);
    assert_eq!(
        detail(&laid_pair(Some(&alpha), Some(&beta))),
        only("left", "right", "alpha")
    );
}

/// **A load that names laid loops beside one that names none refuses,
/// naming the side that names none**: the agent writes the member wherever
/// a loop is laid, so that side laid none or is a record older than the
/// member, and neither is known to have laid the other's loops. An empty
/// list and a `null` name none, as an absent member does.
///
/// Perturbations: compare the laid loops only where both sides name them
/// and every pair here is identical; refuse an empty list, or a `null`, as
/// another shape and its pair refuses in that shape's words. Each watched.
#[test]
fn a_load_that_names_laid_loops_beside_one_that_names_none_refuses_for_a_capture() {
    let none = |names: &str, none: &str| {
        format!(
            "the laid loops differ: the {names} record's load names the loops laid for it and the {none} record's names none: that record laid none, or is older than the member and does not say which, so the two are not known to have laid one set of loops"
        )
    };
    let one = list(&[&laid("default", LAID_ONE, SUM_ONE, 8)]);
    for (left, right, names, other) in [
        (Some(one.as_str()), None, "left", "right"),
        (None, Some(one.as_str()), "right", "left"),
        (Some("[]"), Some(one.as_str()), "right", "left"),
        (Some(one.as_str()), Some("null"), "left", "right"),
    ] {
        assert_eq!(
            detail(&laid_pair(left, right)),
            none(names, other),
            "{left:?} {right:?}"
        );
    }
}

/// **A `loops` that is not the list the agent writes refuses, said as the
/// record spelled it**, in the words `compare-runs` says it in: one that is no
/// list, an entry that is no object, a loop with no name or one that is no
/// string, a name given twice, and a list out of name order. Two loads of
/// one such spelling are not matched on it, and the left is named first.
/// Beside a load whose list is read, the side that holds it is named.
///
/// Perturbations: read a `loops` that is no list as none named and its
/// pairs compare, or refuse as one side naming none; pass over an entry that
/// is no object, or one with no name, and its pairs compare; take a name
/// that is no string as spelled and its pairs compare; drop the check of a
/// name given twice, or of the order, and its pair of one spelling
/// compares; read the right side first and the last assertion names it.
/// Each watched.
#[test]
fn a_list_of_laid_loops_the_agent_does_not_write_refuses_for_a_capture() {
    let default = laid("default", LAID_ONE, SUM_ONE, 8);
    let triage = laid("triage", LAID_ONE, SUM_TWO, 3);
    let good = list(&[&default]);
    let unread = "is not one this crate reads";
    let no_list = |spelled: &str| {
        format!("names its loops as {spelled}, which is not a list, so the list {unread}")
    };
    let no_object = |spelled: &str| {
        format!("lays a loop spelled {spelled}, which is not an object, so the loop {unread}")
    };
    let no_name = format!("lays a loop with no name, so the loop {unread}");
    for (loops, close) in [
        (
            r#"{"default":{}}"#.to_string(),
            no_list(r#"{"default":{}}"#),
        ),
        (r#""default""#.to_string(), no_list(r#""default""#)),
        ("7".to_string(), no_list("7")),
        ("false".to_string(), no_list("false")),
        (r#"["default"]"#.to_string(), no_object(r#""default""#)),
        ("[7]".to_string(), no_object("7")),
        ("[[]]".to_string(), no_object("[]")),
        (list(&[&default, "null"]), no_object("null")),
        (format!(r#"[{{"sha256":"{SUM_ONE}"}}]"#), no_name.clone()),
        (
            format!(r#"[{{"name":null,"sha256":"{SUM_ONE}"}}]"#),
            no_name.clone(),
        ),
        (
            format!(r#"[{{"name":7,"sha256":"{SUM_ONE}"}}]"#),
            format!("lays a loop whose name is 7, which is not a string, so the loop {unread}"),
        ),
        (
            list(&[&default, &default]),
            format!(r#"names the loop "default" twice, so the list {unread}"#),
        ),
        (
            list(&[&triage, &default]),
            format!(
                r#"names the loop "triage" before the loop "default", which is not name order, so the list {unread}"#
            ),
        ),
    ] {
        assert_eq!(
            detail(&laid_pair(Some(&loops), Some(&loops))),
            format!("the left record's load {close}"),
            "{loops}"
        );
        assert_eq!(
            detail(&laid_pair(Some(&good), Some(&loops))),
            format!("the right record's load {close}"),
            "{loops}"
        );
    }
    assert_eq!(
        detail(&laid_pair(Some("7"), Some("true"))),
        format!("the left record's load {}", no_list("7")),
        "the left is named first"
    );
}

/// **A laid loop whose bytes are not named refuses, naming the loop**, read
/// by the one reading of a sum and of a path the composer's are read by: a
/// `sha256` that is not 64 lower-case hexadecimal characters, named as
/// spelled; a `file` that is no string, named as spelled; and a loop with
/// no sum, with a `file` beside it or none, since a laid loop is a wire file
/// and a path does not stand for its bytes. They are said in that order of
/// one entry. Two loads of one such spelling are not matched on it.
///
/// Perturbations: take any string for a sum, or fold its case, and its
/// pairs compare; read a `sha256` of another shape as none named and they
/// refuse in the words of no sum; read a `file` that is no string as none
/// named and its pairs compare or refuse in the words of no sum; compare a
/// loop with no sum by its path, or pass it over, and its pairs compare.
/// Each watched.
#[test]
fn a_laid_loop_whose_bytes_are_not_named_refuses_for_a_capture() {
    let good = list(&[&laid("default", LAID_ONE, SUM_ONE, 8)]);
    let entry = |members: &str| format!(r#"[{{"name":"default"{members}}}]"#);
    let path = format!("{LAID_ONE}/default.py");
    let no_sum = |spelled: &str| {
        format!(
            r#"lays the loop "default" under the sha256 {spelled}, which is not 64 lowercase hexadecimal characters, so the bytes of that loop are not named"#
        )
    };
    let no_path = |spelled: &str| {
        format!(
            r#"lays the loop "default" at the file {spelled}, which is not a string, so it is not a path and the loop is not one this crate reads"#
        )
    };
    let file_alone = format!(
        r#"lays the loop "default" at the file "{path}" and names no sha256, so the bytes of that loop are not named and a path does not stand for them"#
    );
    let nothing =
        r#"lays the loop "default" and names no sha256, so the bytes of that loop are not named"#
            .to_string();
    let upper = SUM_ONE.to_uppercase();
    let mut cases: Vec<(String, String)> = Vec::new();
    // Each `sha256` as its record spells it, and as the refusal does: one
    // of more than 64 characters is said by its first 64.
    for (spelled, said) in [
        (r#""abc""#.to_string(), None),
        (format!(r#""{upper}""#), None),
        (format!(r#""{}""#, &SUM_ONE[1..]), None),
        (
            format!(r#""{SUM_ONE}0""#),
            Some(format!(
                r#"(the first 64 of its 65 characters) "{SUM_ONE}""#
            )),
        ),
        ("7".to_string(), None),
        (
            format!(r#"["{SUM_ONE}"]"#),
            Some(format!(
                r#"(the first 64 of its 68 characters) ["{}"#,
                &SUM_ONE[..62]
            )),
        ),
    ] {
        cases.push((
            entry(&format!(r#","file":"{path}","sha256":{spelled}"#)),
            no_sum(said.as_deref().unwrap_or(&spelled)),
        ));
    }
    for spelled in [
        "7",
        "true",
        r#"["/srv/one/loop/default.py"]"#,
        r#"{"path":"p"}"#,
    ] {
        cases.push((
            entry(&format!(r#","file":{spelled},"sha256":"{SUM_ONE}""#)),
            no_path(spelled),
        ));
    }
    cases.push((entry(r#","file":7"#), no_path("7")));
    cases.push((entry(r#","file":7,"sha256":"abc""#), no_sum(r#""abc""#)));
    for sum in ["", r#","sha256":null"#, r#","sha256":"""#] {
        cases.push((
            entry(&format!(r#","file":"{path}"{sum}"#)),
            file_alone.clone(),
        ));
    }
    cases.push((entry(""), nothing.clone()));
    cases.push((entry(r#","file":null,"sha256":"""#), nothing.clone()));
    for (loops, close) in cases {
        assert_eq!(
            detail(&laid_pair(Some(&loops), Some(&loops))),
            format!("the left record's load {close}"),
            "{loops}"
        );
        assert_eq!(
            detail(&laid_pair(Some(&good), Some(&loops))),
            format!("the right record's load {close}"),
            "{loops}"
        );
    }
}

/// **A `loops` this crate cannot read as a value refuses, and is not passed
/// over as no member**: a number past a float's range, lists nested past
/// the depth a value is read to, and a string holding half of a surrogate
/// pair, as a name and as another member. Each is JSON a record can spell.
/// It is said in the one sentence of a member that is there and does not
/// read, with the parser's own ground. Two loads of one such spelling are
/// not matched on it.
///
/// Perturbations: read a member that does not read as a value as none and
/// each pair of one spelling compares. Watched.
#[test]
fn a_list_of_laid_loops_that_does_not_read_as_a_value_refuses_for_a_capture() {
    let good = list(&[&laid("default", LAID_ONE, SUM_ONE, 8)]);
    let entry =
        |name: &str, more: &str| format!(r#"[{{"name":"{name}","sha256":"{SUM_ONE}"{more}}}]"#);
    let deep = format!(r#","deep":{}{}"#, "[".repeat(200), "]".repeat(200));
    for (loops, ground) in [
        (
            entry("default", r#","max_decodes":1e999"#),
            "number out of range",
        ),
        (entry("default", &deep), "recursion limit exceeded"),
        (entry(r#"\ud800"#, ""), "hex escape"),
        (entry("default", r#","novel":"\ud800""#), "hex escape"),
    ] {
        for (left, side) in [(&loops, "the left record's"), (&good, "the right record's")] {
            let said = detail(&laid_pair(Some(left), Some(&loops)));
            let opens = format!("{side} load names the loops (the first 64 of its ");
            assert!(said.starts_with(&opens), "{loops}: {said}");
            let why = said.split_once("which this crate could not read (");
            assert!(
                why.is_some_and(|(_, why)| why.contains(ground)),
                "{loops}: {said}"
            );
            assert!(!said.contains(&"[".repeat(65)), "{said}");
        }
    }
}

/// **A wrong member of a `loops` is spelled by no more than 64 characters**,
/// on the planning seat's ruling of 2026-12-24, in each sentence that spells
/// one: a `loops` that is no list, an entry that is no object, a name that
/// is no string, a `sha256` that is no sum and a `file` that is no string.
/// A string is cut by its characters and quoted, a member that is no string
/// by the characters of its JSON text, and each says how many of how many
/// it gives. **A member that is well formed is said whole**: a long name
/// laid on one side alone, and a long path beside no sum.
///
/// Perturbations: spell any of the five whole and its assertion fails; cut
/// a name, or a path, that is well formed and one of the last two fails.
/// Each watched. The edges of the cut are watched in `src/capture.rs`.
#[test]
fn a_wrong_member_of_a_laid_loop_is_spelled_by_no_more_than_64_characters_for_a_capture() {
    let unread = "is not one this crate reads";
    let long = "x".repeat(200);
    let cut = format!(
        r#"(the first 64 of its 200 characters) "{}""#,
        "x".repeat(64)
    );
    // A list of 100 sevens: 201 characters of JSON text, `[7,7,` and on.
    let sevens = format!("[{}]", vec!["7"; 100].join(","));
    let cut_sevens = format!("(the first 64 of its 201 characters) {}", &sevens[..64]);
    for (loops, close) in [
        (
            format!(r#""{long}""#),
            format!("names its loops as {cut}, which is not a list, so the list {unread}"),
        ),
        (
            format!(r#"["{long}"]"#),
            format!("lays a loop spelled {cut}, which is not an object, so the loop {unread}"),
        ),
        (
            format!(r#"[{{"name":{sevens},"sha256":"{SUM_ONE}"}}]"#),
            format!(
                "lays a loop whose name is {cut_sevens}, which is not a string, so the loop {unread}"
            ),
        ),
        (
            format!(r#"[{{"name":"default","sha256":"{long}"}}]"#),
            format!(
                r#"lays the loop "default" under the sha256 {cut}, which is not 64 lowercase hexadecimal characters, so the bytes of that loop are not named"#
            ),
        ),
        (
            format!(r#"[{{"name":"default","file":{sevens},"sha256":"{SUM_ONE}"}}]"#),
            format!(
                r#"lays the loop "default" at the file {cut_sevens}, which is not a string, so it is not a path and the loop {unread}"#
            ),
        ),
        (
            format!(r#"[{{"name":"default","file":"/{long}"}}]"#),
            format!(
                r#"lays the loop "default" at the file "/{long}" and names no sha256, so the bytes of that loop are not named and a path does not stand for them"#
            ),
        ),
    ] {
        assert_eq!(
            detail(&laid_pair(Some(&loops), Some(&loops))),
            format!("the left record's load {close}"),
            "{loops}"
        );
    }
    let named = |name: &str| format!(r#"[{{"name":"{name}","sha256":"{SUM_ONE}"}}]"#);
    assert!(
        detail(&laid_pair(Some(&named(&long)), Some(&named("zeta"))))
            .contains(&format!(r#"lays the loop "{long}" and"#)),
        "a name is said whole"
    );
}

/// **A laid loop kept at two paths compares, and the verdict says so**: the
/// path decides nothing, so two agents of one set of loops, each under its
/// own folder, are compared, and the line carries `laid_loop_files`, one
/// entry for each laid loop whose paths differ, with its name, the sum and
/// each side's path. A loop at one path on both sides has no entry, and a
/// side that names no path has no member. A divergence carries it too.
///
/// Perturbations: compare the `file` of a laid loop and the first pair
/// refuses; list every laid loop and `triage` is listed; leave the member
/// off a verdict, identical or diverged, and its assertion fails; write a
/// side that names no path as `null` and the second fails. Each watched.
#[test]
fn a_laid_loop_kept_at_two_paths_compares_and_the_verdict_says_so_for_a_capture() {
    let triage = laid("triage", LAID_ONE, SUM_TWO, 3);
    let left = list(&[&laid("default", LAID_ONE, SUM_ONE, 8), &triage]);
    let right = list(&[&laid("default", LAID_TWO, SUM_ONE, 8), &triage]);
    let said = serde_json::json!([{
        "name": "default",
        "sha256": SUM_ONE,
        "left": format!("{LAID_ONE}/default.py"),
        "right": format!("{LAID_TWO}/default.py"),
    }]);
    let out = laid_pair(Some(&left), Some(&right));
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v = laid_verdict(&out);
    assert_eq!(v["verdict"], "identical");
    assert_eq!(v["laid_loop_files"], said);
    assert!(
        v.get("loop_file").is_none(),
        "the composer names no file: {v}"
    );

    let unplaced =
        format!(r#"[{{"name":"default","sha256":"{SUM_ONE}","max_decodes":8}},{triage}]"#);
    let v = laid_verdict(&laid_pair(Some(&unplaced), Some(&right)));
    assert_eq!(v["verdict"], "identical");
    assert_eq!(
        v["laid_loop_files"],
        serde_json::json!([{
            "name": "default",
            "sha256": SUM_ONE,
            "right": format!("{LAID_TWO}/default.py"),
        }])
    );

    // One value of the right capture's first column, spelled another way.
    let parted = |columns: &str| {
        let from = columns.find(r#""values": [["#).expect("a column") + r#""values": [["#.len();
        let to = from + columns[from..].find(',').expect("a second value");
        format!("{}0.5{}", &columns[..from], &columns[to..])
    };
    let compiled = r#"{"binary":"worker"}"#;
    let out = laid_changed((compiled, Some(&left)), (compiled, Some(&right)), parted);
    assert_eq!(out.status.code(), Some(1));
    let v = laid_verdict(&out);
    assert_eq!(v["verdict"], "diverged");
    assert_eq!(v["laid_loop_files"], said);
}

/// **The rest of a laid loop has to agree**, as the rest of a composer has:
/// two caps over one file refuse, naming the loop, the member and both
/// spellings, and so does a member this crate does not know, on one side or
/// spelled two ways. Nothing but the path is set aside.
///
/// Perturbations: compare a laid loop by its name and its sum alone and
/// every pair here is identical; compare `max_decodes` alone beside them
/// and the last two are. Each watched.
#[test]
fn the_rest_of_a_laid_loop_has_to_agree_for_a_capture() {
    let rest = |key: &str, left: &str, right: &str| {
        format!(
            r#"the laid loops differ at "default" in {key}: {left} on the left record and {right} on the right, over one loop file by its sha256, so the loop was laid two ways"#
        )
    };
    let eight = list(&[&laid("default", LAID_ONE, SUM_ONE, 8)]);
    let three = list(&[&laid("default", LAID_TWO, SUM_ONE, 3)]);
    assert_eq!(
        detail(&laid_pair(Some(&eight), Some(&three))),
        rest("max_decodes", "8", "3")
    );
    let uncapped = eight.replace(r#","max_decodes":8"#, "");
    assert_ne!(uncapped, eight);
    assert_eq!(
        detail(&laid_pair(Some(&eight), Some(&uncapped))),
        rest("max_decodes", "8", "absent")
    );
    let novel = |value: &str| eight.replace('}', &format!(r#","novel":{value}}}"#));
    assert_eq!(
        detail(&laid_pair(Some(&eight), Some(&novel("true")))),
        rest("novel", "absent", "true")
    );
    assert_eq!(
        detail(&laid_pair(
            Some(&novel(r#"["a"]"#)),
            Some(&novel(r#"["b"]"#))
        )),
        rest("novel", r#"["a"]"#, r#"["b"]"#)
    );
}

/// **The composer is read before the laid loops, and the laid loops before
/// the member and the token path**, so a pair the composer rule refused
/// before 2026-12-24 refuses in the sentence it had, and two captures whose
/// laid loops part are not called two runs by the tokens they drew.
///
/// Perturbations: read the laid loops first and the first refusal is
/// theirs; read them after the member, or after the token path, and the
/// second is the member's or the token path's. Each watched.
#[test]
fn the_composer_is_read_before_the_laid_loops_and_they_before_the_member() {
    let left = list(&[&laid("default", LAID_ONE, SUM_ONE, 8)]);
    let right = list(&[&laid("default", LAID_TWO, SUM_TWO, 8)]);
    let said = detail(&laid_under(
        (&file_loop(PATH_ONE, SUM_ONE), Some(&left)),
        (&file_loop(PATH_TWO, SUM_TWO), Some(&right)),
    ));
    assert!(
        said.starts_with(&format!("the loops differ: sha256 {SUM_ONE} names")),
        "{said}"
    );

    let lays = |record: &str, loops: &str| {
        let mut capture = named(record);
        capture.laid = weaver_analysis::capture::Laid::of(Some(&json(loops)));
        capture
    };
    let a = lays(CERTIFIED, &left);
    let mut b = lays(REPEAT, &right);
    b.state_member = Some(true);
    let key = b.drawn.keys().next().cloned().expect("a drawn token");
    *b.drawn.get_mut(&key).unwrap() += 1;
    match compare(&a, &b) {
        Comparison::Incomparable { detail } => assert!(
            detail.starts_with(r#"the laid loops differ at "default": sha256 "#),
            "{detail}"
        ),
        other => panic!("two sets of laid loops refuse: {other:?}"),
    }
}

/// **Two captures of one run compare exactly**, which is certification
/// step 3's own check: within one device model the bar is exact, per
/// `weaver-diagnostic-PRD` section 4 as measured.
///
/// Perturbation: compare with `!=` relaxed to an epsilon and a
/// deliberately altered value passes. Watched under exactly that change,
/// by the divergence case below.
#[test]
fn two_captures_of_one_run_are_identical() {
    let a = named(CERTIFIED);
    let b = named(REPEAT);
    assert!(!a.columns.is_empty(), "the fixture holds columns");
    match compare(&a, &b) {
        Comparison::Identical { positions, values } => {
            assert_eq!(positions, a.columns.len());
            assert!(values > 0, "the verdict rests on values");
        }
        other => panic!("the repeat is identical: {other:?}"),
    }
}

/// **One bit of difference diverges, and the comparison names where.**
/// The value is moved by a single representable step, which is the whole
/// of the exactness claim: a tolerance wide enough to admit arithmetic
/// noise would admit this too, and the bar the measurement bought is
/// exact.
///
/// Perturbation: relax the comparison to a relative epsilon - the shape a
/// tolerance-bearing implementation takes - and this fails, the one-bit
/// difference passing as identical. Watched under exactly that change.
#[test]
fn one_bit_of_difference_diverges_naming_the_site() {
    let a = named(CERTIFIED);
    let mut b = named(REPEAT);
    let key = b.columns.keys().next().cloned().expect("a column");
    let held = b.columns[&key][0][0];
    b.columns.get_mut(&key).unwrap()[0][0] = f32::from_bits(held.to_bits() ^ 1);
    match compare(&a, &b) {
        Comparison::Diverged {
            position, layer, ..
        } => {
            assert_eq!(position, key.1);
            assert_eq!(layer, 0);
        }
        other => panic!("a changed value diverges: {other:?}"),
    }
}

/// **Cardinality is checked and never truncated**: a ragged or empty
/// comparison refuses rather than verdicting over what happens to align.
#[test]
fn ragged_and_empty_comparisons_refuse() {
    let a = named(CERTIFIED);
    let mut short = named(REPEAT);
    let key = short.columns.keys().next().cloned().expect("a column");
    short.columns.get_mut(&key).unwrap().pop();
    assert!(
        matches!(compare(&a, &short), Comparison::Incomparable { .. }),
        "a dropped layer refuses"
    );

    let mut narrow = named(REPEAT);
    narrow.columns.get_mut(&key).unwrap()[0].pop();
    assert!(
        matches!(compare(&a, &narrow), Comparison::Incomparable { .. }),
        "a narrowed layer refuses"
    );

    let mut hollow = named(REPEAT);
    for column in hollow.columns.values_mut() {
        column.clear();
    }
    assert!(
        matches!(compare(&a, &hollow), Comparison::Incomparable { .. }),
        "an empty column refuses rather than verdicting over no evidence"
    );

    let empty = Capture::default();
    assert!(
        matches!(compare(&a, &empty), Comparison::Incomparable { .. }),
        "an empty capture refuses"
    );
}

/// **Signed zeros and NaNs are bits, not values.** `0.0` and `-0.0`
/// compare equal in arithmetic and differ in bytes, and a `NaN` compares
/// unequal to its own bit pattern - so an arithmetic comparison would
/// admit one difference and invent another, over a bar the measurement
/// took across bytes.
///
/// Perturbation: compare with `!=` on the values and this fails both ways,
/// the signed zeros passing as identical and the equal NaNs diverging.
/// Watched under exactly that change.
#[test]
fn signed_zeros_differ_and_equal_nans_do_not() {
    let a = named(CERTIFIED);
    let key = a.columns.keys().next().cloned().expect("a column");

    let mut positive = named(CERTIFIED);
    let mut negative = named(CERTIFIED);
    positive.columns.get_mut(&key).unwrap()[0][0] = 0.0_f32;
    negative.columns.get_mut(&key).unwrap()[0][0] = -0.0_f32;
    assert!(
        matches!(compare(&positive, &negative), Comparison::Diverged { .. }),
        "a signed zero is a difference in the bytes"
    );

    let mut left = named(CERTIFIED);
    let mut right = named(CERTIFIED);
    let nan = f32::from_bits(0x7fc0_0001);
    left.columns.get_mut(&key).unwrap()[0][0] = nan;
    right.columns.get_mut(&key).unwrap()[0][0] = nan;
    assert!(
        matches!(compare(&left, &right), Comparison::Identical { .. }),
        "one NaN's bits equal their own"
    );
}

/// **A capture pairs by turn, not by position alone**: positions repeat
/// across brackets, so a column belongs to its own turn's measurement.
#[test]
fn columns_pair_by_turn() {
    let capture = Capture::of(&parse_record(CERTIFIED));
    let turns: std::collections::BTreeSet<_> =
        capture.columns.keys().map(|(t, _)| t.clone()).collect();
    assert!(turns.len() > 1, "the fixture spans turns");
    for key in capture.columns.keys() {
        assert!(capture.drawn.contains_key(key), "every column drew");
    }
    let doubled = format!("{CERTIFIED}{CERTIFIED}");
    let twice = Capture::of(&parse_record(&doubled));
    assert_eq!(
        twice.columns.len(),
        capture.columns.len(),
        "one bracket's positions do not multiply with a repeated record"
    );
}

/// A capture of one turn, invented: a `load`, two columns of two layers and
/// the measurement that drew at them.
fn small_capture() -> String {
    [
        r#"{"session":"s","run":"r","sequence":"0","kind":"load","payload":{"composer":{"binary":"worker"},"state_member":true}}"#,
        r#"{"session":"s","run":"r","turn":"t-1","sequence":"1","kind":"residual.column","payload":{"position":3,"values":[[0.5,0.25],[1.5,2.5]]}}"#,
        r#"{"session":"s","run":"r","turn":"t-1","sequence":"2","kind":"residual.column","payload":{"position":4,"values":[[0.75,0.125],[3.5,4.5]]}}"#,
        r#"{"session":"s","run":"r","turn":"t-1","sequence":"3","kind":"model.measurement","payload":{"output_tokens":[5,6]}}"#,
    ]
    .join("\n")
        + "\n"
}

/// The `compare` verb over two copies of `small_capture`, the one `from` of
/// each replaced by what is given, or left as written.
fn compare_changed(
    name: &str,
    from: &str,
    left: Option<&str>,
    right: Option<&str>,
) -> std::process::Output {
    let scratch = Scratch::new(name);
    let write = |file: &str, to: Option<&str>| {
        let text = small_capture();
        assert_eq!(text.matches(from).count(), 1, "{from} once");
        let path = scratch.0.join(file);
        std::fs::write(&path, to.map_or(text.clone(), |to| text.replace(from, to)))
            .expect("a capture written");
        path
    };
    std::process::Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .arg("compare")
        .arg(write("left.ndjson", left))
        .arg(write("right.ndjson", right))
        .output()
        .expect("the binary runs")
}

/// **A member of a capture that is there and does not read refuses, naming
/// the side**, per `weaver-analysis-Spec` section 5 as of 2026-12-24, in the
/// words `compare-runs` says it in: the composer, whether the member stood,
/// a column's position, its values and the drawn tokens, and a payload whose
/// own member name does not read, each on both sides, where the two differ
/// in what could not be read, and on either side alone. Until that date a
/// composer that did not read was called a record older than the fact, and
/// two captures that each passed over one column, or one measurement's
/// tokens, were called identical over the rest. **A `null` is absent, as
/// before**: two captures whose measurement holds `"output_tokens":null`
/// compare on their columns, two whose column holds a `null` position or
/// `null` values refuse as having lost it, as of 2026-12-28, and a `null` `state_member`
/// is a `load` that does not say whether the member stood. **A later `load`
/// whose `state_member` is no boolean refuses**: until that date it was
/// passed over, so a capture holding one, under another binary, kept its
/// first load's composer and was identical to a capture of the first load
/// alone. **Values that do not read refuse beside no position too**, as of
/// 2026-12-26, where the column was passed over with its values unread.
///
/// Perturbations: drop the refusal in `compare` and the composer's cases
/// are called older than the fact and the others' first are identical; read
/// any one member as before and its cases fail; read a payload that does
/// not read as one holding no member and the last fails; ask the right
/// record first and each first case names the right; read the tokens, the
/// position, the values or the `state_member` as no `Option` and its `null`
/// pair answers otherwise; read a `state_member` that is no boolean as a
/// `load` that does not say and the last pair is identical; pass a column
/// with no position over before its values are read and that pair is
/// identical. Each watched.
#[test]
fn a_capture_s_member_that_does_not_read_refuses_naming_the_side() {
    for (event, key, good, left, right, ground) in [
        (
            "load",
            "composer",
            r#"{"binary":"worker"}"#,
            r#"{"binary":"one","n":1e999}"#,
            r#"{"binary":"two","n":1e999}"#,
            "number out of range",
        ),
        (
            "load",
            "state_member",
            "true",
            r#""true""#,
            r#""false""#,
            "expected a boolean",
        ),
        (
            "residual.column in turn t-1",
            "position",
            "3",
            "3.0",
            "3.5",
            "expected u64",
        ),
        (
            "residual.column in turn t-1",
            "values",
            "[[0.5,0.25],[1.5,2.5]]",
            "[[0.5,0.25],[1.5,1e999]]",
            "[[9.5,0.25],[1.5,1e999]]",
            "number out of range",
        ),
        (
            "model.measurement in turn t-1",
            "output_tokens",
            "[5,6]",
            "[5,1e999]",
            "[9,1e999]",
            "number out of range",
        ),
        (
            "residual.column in turn t-1",
            "payload",
            r#"{"position":3,"values":[[0.5,0.25],[1.5,2.5]]}"#,
            r#"{"position":3,"values":[[0.5]],"\ud800":1}"#,
            r#"{"position":3,"values":[[9.5]],"\ud800":1}"#,
            "hex escape",
        ),
    ] {
        let member = |value: &str| format!(r#""{key}":{value}"#);
        let (from, left, right) = (member(good), member(left), member(right));
        let name = |case: &str| format!("not-read-{key}-{case}");
        let whole = compare_changed(&name("whole"), &from, None, None);
        assert_eq!(whole.status.code(), Some(0), "{key} as written");
        for (case, l, r, side, bad) in [
            ("both", Some(&left), Some(&right), "left", &left),
            ("left", Some(&left), None, "left", &left),
            ("right", None, Some(&right), "right", &right),
        ] {
            let out = compare_changed(
                &name(case),
                &from,
                l.map(String::as_str),
                r.map(String::as_str),
            );
            let stderr = incomparable(&out);
            let spelled = serde_json::json!(bad[key.len() + 3..]).to_string();
            let named = format!(
                "the {side} record's {event} names the {key} {}, which this crate could not read (",
                &spelled[1..spelled.len() - 1]
            );
            assert!(stderr.contains(&named), "{named}: {stderr}");
            assert!(stderr.contains(ground), "{ground}: {stderr}");
            assert!(
                stderr.contains("so the pair cannot be compared"),
                "{stderr}"
            );
            assert!(!stderr.contains("older than the fact"), "{stderr}");
        }
    }
    for (key, good, lost) in [
        ("output_tokens", "[5,6]", false),
        ("position", "3", true),
        ("values", "[[0.5,0.25],[1.5,2.5]]", true),
    ] {
        let null = format!(r#""{key}":null"#);
        let out = compare_changed(
            &format!("not-read-null-{key}"),
            &format!(r#""{key}":{good}"#),
            Some(&null),
            Some(&null),
        );
        if lost {
            let stderr = incomparable(&out);
            assert!(stderr.contains("1 residual columns against 2"), "{stderr}");
            continue;
        }
        assert_eq!(
            out.status.code(),
            Some(0),
            "{key}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let column = r#""position":3,"values":[[0.5,0.25],[1.5,2.5]]"#;
    for (case, place) in [("absent", ""), ("null", r#""position":null,"#)] {
        let bad = format!(r#"{place}"values":[[0.5,0.25],[1.5,1e999]]"#);
        let stderr = incomparable(&compare_changed(
            &format!("not-read-values-position-{case}"),
            column,
            Some(&bad),
            Some(&bad),
        ));
        assert!(
            stderr.contains(
                "the left record's residual.column in turn t-1 names the values [[0.5,0.25],[1.5,1e999]], which this crate could not read ("
            ),
            "{case}: {stderr}"
        );
    }
    let null = r#""state_member":null"#;
    let stderr = incomparable(&compare_changed(
        "not-read-null-state-member",
        r#""state_member":true"#,
        Some(null),
        Some(null),
    ));
    assert!(
        stderr.contains("neither record's load says whether the state member stood"),
        "{stderr}"
    );

    let end = r#""output_tokens":[5,6]}}"#;
    let later = format!(
        "{end}\n{}",
        r#"{"session":"s","run":"r","sequence":"4","kind":"load","payload":{"composer":{"binary":"another"},"state_member":1e999}}"#
    );
    let stderr = incomparable(&compare_changed(
        "not-read-later-load",
        end,
        Some(&later),
        None,
    ));
    assert!(
        stderr.contains(
            "the left record's load names the state_member 1e999, which this crate could not read (number out of range"
        ),
        "{stderr}"
    );
}

/// **A `load` that does not say whether the state member stood is read for
/// its composer all the same**, per `weaver-analysis-Spec` section 5 as of
/// 2026-12-26 and this repository's issue #56: a member that is wrong in it
/// is named, on either side, in the words `compare-runs` names it in, and
/// two composers that differ refuse as two loops'. Until that date every
/// such record was called older than the fact. **Only a `load` that names no
/// composer and does not say either is that**; one that says one of the two
/// refuses for what it does not say. **What is not said of the member
/// refuses after the composer**, and where neither load says it too, which
/// `compare-runs` compares.
///
/// Perturbations: read the composer only where the `load` says whether the
/// member stood, as until that date, and the first loop fails; call a
/// composer that names nothing older than the fact whatever the `load` says
/// of the member, or a `load` with no composer so, and the last loop does;
/// ask whether the member stood before the composer and the first loop
/// does; compare two records that both do not say and the third case of the
/// second loop is identical; pass a later `load` over whose composer names
/// nothing and the last cases are identical. Each watched.
#[test]
fn a_load_that_does_not_say_the_member_stood_is_read_for_its_composer() {
    let whole = r#""composer":{"binary":"worker"},"state_member":true"#;
    let detail = |name: &str, left: &str, right: &str| {
        detail_of(&compare_changed(name, whole, Some(left), Some(right)))
    };
    let after = |detail: &str, side: &str| {
        detail
            .strip_prefix(side)
            .unwrap_or_else(|| panic!("{detail} opens with {side}"))
            .to_string()
    };

    let good = r#""composer":{"binary":"worker"}"#;
    for (at, composer) in [
        r#"{"binary":"worker","sha256":"zz"}"#,
        r#"{"binary":"worker","file":7}"#,
        r#"{"binary":"worker","file":"/srv/one/loop/main.py"}"#,
        "7",
    ]
    .into_iter()
    .enumerate()
    {
        let runs = detail_of(&compare_runs_under(
            &format!("mute-runs-{at}"),
            composer,
            composer,
        ));
        let runs = after(&runs, "run a's ");
        assert!(runs.starts_with("composer "), "{runs}");
        let wrong = format!(r#""composer":{composer}"#);
        let left = detail(&format!("mute-left-{at}"), &wrong, whole);
        assert_eq!(after(&left, "the left record's "), runs);
        let right = detail(&format!("mute-right-{at}"), good, &wrong);
        assert_eq!(after(&right, "the right record's "), runs);
        let beside = detail(&format!("mute-beside-{at}"), r#""composer":{}"#, &wrong);
        assert_eq!(after(&beside, "the right record's "), runs);
    }
    let differ = detail("mute-two-loops", good, r#""composer":{"binary":"another"}"#);
    assert!(differ.starts_with("the loops differ: "), "{differ}");

    let unknown = "so whether one session's past reached both records' prompts cannot be known";
    for (name, left, right, said) in [
        (
            "says-left",
            whole,
            good,
            "the left record's load says whether the state member stood and the right record's does not",
        ),
        (
            "says-right",
            good,
            whole,
            "the right record's load says whether the state member stood and the left record's does not",
        ),
        (
            "says-neither",
            good,
            good,
            "neither record's load says whether the state member stood",
        ),
    ] {
        assert_eq!(detail(name, left, right), format!("{said}, {unknown}"));
    }

    let older = "load names no loop and no member: a record older than the fact cannot be compared";
    let no_composer = "load names no composer, so the loop that composed it cannot be known";
    let nothing = "composer names no binary, no file and no sha256, so the loop that composed it cannot be known";
    for (at, (load, said)) in [
        ("", older),
        (r#""composer":null"#, older),
        (r#""composer":{}"#, older),
        (r#""composer":{"binary":""},"state_member":null"#, older),
        (r#""state_member":false"#, no_composer),
        (r#""composer":null,"state_member":true"#, no_composer),
        (r#""composer":{},"state_member":true"#, nothing),
    ]
    .into_iter()
    .enumerate()
    {
        let left = detail(&format!("mute-nothing-left-{at}"), load, whole);
        assert_eq!(left, format!("the left record's {said}"), "{load}");
        let right = detail(&format!("mute-nothing-right-{at}"), whole, load);
        assert_eq!(right, format!("the right record's {said}"), "{load}");
    }

    // A record loaded again by a composer that names nothing: the earlier
    // load names both, and does not stand in for it.
    let end = r#""output_tokens":[5,6]}}"#;
    for (at, composer) in ["{}", r#"{"binary":""}"#].into_iter().enumerate() {
        let later = format!(
            "{end}\n{}",
            format_args!(
                r#"{{"session":"s","run":"r","sequence":"4","kind":"load","payload":{{"composer":{composer}}}}}"#
            )
        );
        let left = detail_of(&compare_changed(
            &format!("mute-later-left-{at}"),
            end,
            Some(&later),
            None,
        ));
        assert_eq!(left, format!("the left record's {older}"), "{composer}");
        let right = detail_of(&compare_changed(
            &format!("mute-later-right-{at}"),
            end,
            None,
            Some(&later),
        ));
        assert_eq!(right, format!("the right record's {older}"), "{composer}");
    }
}

/// **The manifest is derived from the lens it identifies**, tag and all,
/// and a manifest naming another lens refuses.
#[test]
fn the_manifest_is_the_lens_it_names() {
    use std::path::Path;
    assert_eq!(
        manifest_path_for(Path::new("/x/y/jacobian_lens_m-bf16.safetensors")),
        Path::new("/x/y/lens-manifest.json")
    );
    assert_eq!(
        manifest_path_for(Path::new("/x/y/jacobian_lens_m-bf16-1000p.safetensors")),
        Path::new("/x/y/lens-manifest-1000p.json")
    );

    // Removed when the test ends, pass or fail (#690 item C2.9).
    let guard = Scratch::new("lens");
    let dir = guard.0.clone();
    let lens = dir.join("jacobian_lens_m-bf16.safetensors");
    std::fs::write(&lens, b"").expect("lens");
    let write = |manifest: &str| std::fs::write(dir.join("lens-manifest.json"), manifest);

    write(r#"{"lens":"another.safetensors","fitted_for":{"model":"/m","model_safetensors_sha256":"0000000000000000000000000000000000000000000000000000000000000000"},"lens_shape":{"d_model":896,"source_layers":[0,1]}}"#).expect("w");
    assert!(matches!(
        weaver_analysis::read_manifest(&lens),
        Err(LensRefusal::ManifestNamesAnotherLens { .. })
    ));

    write(r#"{"lens":"jacobian_lens_m-bf16.safetensors","fitted_for":{"model":"/m","model_safetensors_sha256":"nope"},"lens_shape":{"d_model":896,"source_layers":[0,1]}}"#).expect("w");
    assert!(matches!(
        weaver_analysis::read_manifest(&lens),
        Err(LensRefusal::DigestMalformed { .. })
    ));

    write(r#"{"lens":"jacobian_lens_m-bf16.safetensors","fitted_for":{"model":"/m","model_safetensors_sha256":"0000000000000000000000000000000000000000000000000000000000000000"},"lens_shape":{"d_model":896,"source_layers":[1,0]}}"#).expect("w");
    assert!(matches!(
        weaver_analysis::read_manifest(&lens),
        Err(LensRefusal::LayerSetUnsorted { .. })
    ));

    write(r#"{"lens":"jacobian_lens_m-bf16.safetensors","fitted_for":{"model":"/m"},"lens_shape":{"d_model":896,"source_layers":[0]}}"#).expect("w");
    assert!(
        matches!(
            weaver_analysis::read_manifest(&lens),
            Err(LensRefusal::ManifestUnreadable { .. })
        ),
        "a missing member is malformed rather than read past"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// **An epsilon that parses is not yet one that norms.** Zero and the
/// negatives put a non-positive quantity under the reciprocal square root,
/// and an infinity or a NaN carries through every logit, so each refuses
/// rather than reaching the readout.
///
/// Perturbation: accept any value that parses and this fails on the first
/// case. Watched under exactly that change.
#[test]
fn the_epsilon_must_be_finite_and_positive() {
    for bad in [
        "0", "0.0", "-0.0", "-1e-6", "nan", "NaN", "inf", "-inf", "infinity", "x",
    ] {
        assert!(
            weaver_analysis::rms_epsilon(bad).is_none(),
            "{bad:?} is not an epsilon"
        );
    }
    assert_eq!(weaver_analysis::rms_epsilon("1e-6"), Some(1e-6));
    assert_eq!(weaver_analysis::rms_epsilon("0.000001"), Some(0.000001));
}

/// **The digest is the standard's**, checked against a known vector so a
/// wrong identity check cannot pass silently.
#[test]
fn the_digest_is_the_standard() {
    let scratch = Scratch::new("digest");
    let path = scratch.0.join("file");
    for (bytes, digest) in [
        (
            &b"abc"[..],
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        ),
        (
            b"",
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        ),
    ] {
        std::fs::write(&path, bytes).expect("a file written");
        let read = weaver_analysis::sha256_hex_of_file(&path).expect("the file reads");
        assert_eq!(read, digest);
    }
}

/// **The head across the cores is the head on one core, to the bit**, per
/// Spec section 5: the rows are split across scoped threads and each row's
/// sum runs in one order, so no logit moves. A vocabulary wider than the
/// box's thread count, so the split is a real one, and values the rows
/// cannot all share, so a row landing under the wrong token would show.
///
/// Perturbation: swap the first two chunks' row ranges, which are equal in
/// size and so stay in bounds, and it fails naming the rows that moved
/// under their tokens. Reversing every chunk, or offsetting each by one,
/// runs the uneven last chunk past the head and fails on the range check
/// instead of on this claim.
#[test]
fn the_threaded_head_is_the_single_thread_head_to_the_bit() {
    // Removed when the test ends, pass or fail (#690 item C2.9).
    let guard = Scratch::new("head");
    let scratch = guard.0.clone();
    let (vocabulary, width) = (301usize, 8usize);
    // A fixed generator, so the fixture is the same on every run and no
    // two rows agree.
    let mut state = 0x9E37_79B9u32;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        (state as f32 / u32::MAX as f32) * 2.0 - 1.0
    };
    let head: Vec<f32> = (0..vocabulary * width).map(|_| next()).collect();
    let norm: Vec<f32> = (0..width).map(|_| next()).collect();
    let residual: Vec<f32> = (0..width).map(|_| next()).collect();
    let bytes =
        |values: &[f32]| -> Vec<u8> { values.iter().flat_map(|v| v.to_le_bytes()).collect() };
    let (head_bytes, norm_bytes) = (bytes(&head), bytes(&norm));
    let views = vec![
        (
            "lm_head.weight",
            safetensors::tensor::TensorView::new(
                safetensors::Dtype::F32,
                vec![vocabulary, width],
                &head_bytes,
            )
            .expect("view"),
        ),
        (
            "model.norm.weight",
            safetensors::tensor::TensorView::new(safetensors::Dtype::F32, vec![width], &norm_bytes)
                .expect("view"),
        ),
    ];
    let weights = scratch.join("m.safetensors");
    std::fs::write(
        &weights,
        safetensors::serialize(views, None).expect("serialize"),
    )
    .expect("write");

    let unembedding = weaver_analysis::Unembedding::open(&weights, 1e-6).expect("weights");
    // **The split is forced, not left to the box**: eight workers over 301
    // rows is seven chunks of 38 and a last of 35, a real partition with an
    // uneven remainder whatever `available_parallelism` reports here. Seven
    // divided 301 exactly, which the review caught.
    let threaded = unembedding
        .logits_with_workers(&residual, 8)
        .expect("width");
    let normalized = unembedding.normalized(&residual).expect("width");
    let mut single = vec![0.0f32; vocabulary];
    unembedding
        .logits_rows(&normalized, 0, &mut single)
        .expect("every row fits the head");
    assert_eq!(threaded.len(), vocabulary);
    let differing = threaded
        .iter()
        .zip(&single)
        .enumerate()
        .filter(|(_, (a, b))| a.to_bits() != b.to_bits())
        .map(|(token, _)| token)
        .collect::<Vec<_>>();
    assert!(
        differing.is_empty(),
        "rows that moved under the split: {differing:?}"
    );
    // The box's own split agrees too, judged after the named assertion so
    // a perturbation fails on the claim the watch exists for.
    assert_eq!(unembedding.logits(&residual).expect("width"), threaded);
    // And a range past the head, or a residual of the wrong width, refuses
    // rather than summing a prefix.
    let mut past = vec![0.0f32; 2];
    assert!(
        unembedding
            .logits_rows(&normalized, vocabulary - 1, &mut past)
            .is_none()
    );
    assert!(
        unembedding
            .logits_rows(&normalized[..width - 1], 0, &mut single)
            .is_none()
    );
    let _ = std::fs::remove_dir_all(&scratch);
}

/// A scratch directory of the test's own, removed on drop so a failing
/// assertion does not leave the next run reading a stale model.
struct Scratch(std::path::PathBuf);
impl Scratch {
    fn new(name: &str) -> Scratch {
        let dir =
            std::env::temp_dir().join(format!("weaver-analysis-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("scratch");
        Scratch(dir)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// One safetensors file holding the named f32 tensors.
fn safetensors_file(path: &std::path::Path, tensors: &[(&str, Vec<usize>, Vec<f32>)]) {
    let bytes: Vec<Vec<u8>> = tensors
        .iter()
        .map(|(_, _, values)| values.iter().flat_map(|v| v.to_le_bytes()).collect())
        .collect();
    let views: Vec<(&str, safetensors::tensor::TensorView)> = tensors
        .iter()
        .zip(&bytes)
        .map(|((name, shape, _), data)| {
            (
                *name,
                safetensors::tensor::TensorView::new(safetensors::Dtype::F32, shape.clone(), data)
                    .expect("view"),
            )
        })
        .collect();
    std::fs::write(
        path,
        safetensors::serialize(views, None).expect("serialize"),
    )
    .expect("write");
}

/// A model kept in two shards, its index naming which holds what, and a
/// lens manifest carrying the map of both shards' digests.
fn sharded_model(dir: &std::path::Path) -> (std::path::PathBuf, std::path::PathBuf) {
    let model = dir.join("model");
    std::fs::create_dir_all(&model).expect("model dir");
    // The head in one shard, the final norm in the other, as the 8B lays
    // them out: a read that opened one file could not find both.
    safetensors_file(
        &model.join("a.safetensors"),
        &[(
            "lm_head.weight",
            vec![3, 2],
            vec![1.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        )],
    );
    safetensors_file(
        &model.join("b.safetensors"),
        &[
            ("model.norm.weight", vec![2], vec![1.0, 1.0]),
            ("model.layers.0.x", vec![1], vec![0.5]),
        ],
    );
    std::fs::write(
        model.join("model.safetensors.index.json"),
        r#"{"metadata":{},"weight_map":{"lm_head.weight":"a.safetensors","model.norm.weight":"b.safetensors","model.layers.0.x":"b.safetensors"}}"#,
    )
    .expect("index");
    let lens = dir.join("jacobian_lens_m-bf16.safetensors");
    std::fs::write(&lens, b"").expect("lens");
    let a = weaver_analysis::sha256_hex_of_file(&model.join("a.safetensors")).expect("digest a");
    let b = weaver_analysis::sha256_hex_of_file(&model.join("b.safetensors")).expect("digest b");
    std::fs::write(
        dir.join("lens-manifest.json"),
        format!(
            r#"{{"lens":"jacobian_lens_m-bf16.safetensors","fitted_for":{{"model":"/m","model_safetensors_sha256":{{"a.safetensors":"{a}","b.safetensors":"{b}"}}}},"lens_shape":{{"d_model":2,"source_layers":[0]}}}}"#
        ),
    )
    .expect("manifest");
    (model, lens)
}

/// **The digest takes the shape the model on disk takes**, per Spec section
/// 3: a string for one file, a map from shard name to digest for a sharded
/// model, and every digest in either shape is judged before the weights
/// are opened. A map naming no shard is refused as its own case, because
/// an empty identity verifies nothing and would pass every model.
///
/// Perturbation: judge only the first digest and the malformed second one
/// below is read past. Watched under exactly that change.
#[test]
fn a_sharded_digest_names_every_shard_and_each_is_judged() {
    let scratch = Scratch::new("sharded-manifest");
    let lens = scratch.0.join("jacobian_lens_m-bf16.safetensors");
    std::fs::write(&lens, b"").expect("lens");
    let write = |manifest: &str| std::fs::write(scratch.0.join("lens-manifest.json"), manifest);
    let ok = "0000000000000000000000000000000000000000000000000000000000000000";

    write(&format!(r#"{{"lens":"jacobian_lens_m-bf16.safetensors","fitted_for":{{"model":"/m","model_safetensors_sha256":{{"a.safetensors":"{ok}","b.safetensors":"{ok}"}}}},"lens_shape":{{"d_model":2,"source_layers":[0]}}}}"#)).expect("w");
    let manifest = weaver_analysis::read_manifest(&lens).expect("a sharded manifest reads");
    assert!(
        matches!(manifest.fitted_for.model_safetensors_sha256, WeightsDigest::Sharded(ref map) if map.len() == 2)
    );

    write(&format!(r#"{{"lens":"jacobian_lens_m-bf16.safetensors","fitted_for":{{"model":"/m","model_safetensors_sha256":{{"a.safetensors":"{ok}","b.safetensors":"nope"}}}},"lens_shape":{{"d_model":2,"source_layers":[0]}}}}"#)).expect("w");
    assert!(
        matches!(weaver_analysis::read_manifest(&lens), Err(LensRefusal::DigestMalformed { ref digest }) if digest == "nope"),
        "the second shard's digest is judged, not only the first"
    );

    write(r#"{"lens":"jacobian_lens_m-bf16.safetensors","fitted_for":{"model":"/m","model_safetensors_sha256":{}},"lens_shape":{"d_model":2,"source_layers":[0]}}"#).expect("w");
    assert!(matches!(
        weaver_analysis::read_manifest(&lens),
        Err(LensRefusal::ShardSetEmpty)
    ));
}

/// **The read follows the model's own index and verifies each shard it
/// opens**, under its own name and never trusted from it, per Spec section
/// 3. The head and the norm sit in different shards here, as the 8B lays
/// them out, so a read of one file could not have found both.
///
/// Perturbation: verify only the first shard the index names and the
/// altered digest for the second passes. Watched under exactly that
/// change, by the second half below.
#[test]
fn the_read_follows_the_index_and_verifies_each_shard() {
    let scratch = Scratch::new("sharded-read");
    let (model, lens) = sharded_model(&scratch.0);
    let manifest = weaver_analysis::read_manifest(&lens).expect("manifest");

    let shards = weaver_analysis::shards_for(&model).expect("the index resolves");
    assert_eq!(
        shards,
        vec![model.join("a.safetensors"), model.join("b.safetensors")]
    );
    let verified = weaver_analysis::verify_weights(&model, &manifest).expect("both shards verify");
    assert_eq!(verified.len(), 2, "each opened shard is verified");
    let unembedding =
        weaver_analysis::Unembedding::open(&model, 1e-6).expect("both tensors found across shards");
    assert_eq!((unembedding.width(), unembedding.vocabulary()), (2, 3));

    // The second shard's digest is altered and the refusal names it.
    let text = std::fs::read_to_string(scratch.0.join("lens-manifest.json")).expect("read");
    let b = weaver_analysis::sha256_hex_of_file(&model.join("b.safetensors")).expect("b");
    let altered = text.replace(&b, &format!("{}{}", &b[1..], &b[..1]));
    std::fs::write(scratch.0.join("lens-manifest.json"), altered).expect("w");
    let manifest = weaver_analysis::read_manifest(&lens).expect("manifest");
    assert!(
        matches!(weaver_analysis::verify_weights(&model, &manifest), Err(LensRefusal::WeightsDisagree { ref file, .. }) if file == "b.safetensors"),
        "the disagreeing shard is named"
    );

    // A shard the map does not name is a file the fit never saw.
    let unnamed = text.replace(r#","b.safetensors""#, r#","c.safetensors""#);
    std::fs::write(scratch.0.join("lens-manifest.json"), unnamed).expect("w");
    let manifest = weaver_analysis::read_manifest(&lens).expect("manifest");
    assert!(
        matches!(weaver_analysis::verify_weights(&model, &manifest), Err(LensRefusal::ShardUnnamed { ref shard }) if shard == "b.safetensors")
    );

    // The two shapes crossing refuse before a byte is hashed.
    let one = weaver_analysis::sha256_hex_of_file(&model.join("a.safetensors")).expect("a");
    std::fs::write(scratch.0.join("lens-manifest.json"), format!(r#"{{"lens":"jacobian_lens_m-bf16.safetensors","fitted_for":{{"model":"/m","model_safetensors_sha256":"{one}"}},"lens_shape":{{"d_model":2,"source_layers":[0]}}}}"#)).expect("w");
    let manifest = weaver_analysis::read_manifest(&lens).expect("manifest");
    assert!(matches!(
        weaver_analysis::verify_weights(&model, &manifest),
        Err(LensRefusal::WeightsShapeDisagrees { .. })
    ));
    assert_eq!(
        weaver_analysis::verify_weights(&model.join("a.safetensors"), &manifest)
            .expect("one file, one digest")
            .len(),
        1
    );
}

/// Two integers past a `u64` that differ in their last digit alone. An f64
/// holds one value for both.
const PAST: [&str; 2] = ["18446744073709551616", "18446744073709551617"];

/// **Numbers compare by their exact value in both verbs**, per
/// `weaver-analysis-Spec` section 5 as of 2026-12-26: a composer's member
/// over one sum, a composer that names none, a number inside a member, and a
/// member of a laid loop. Two that differ past a float's precision refuse,
/// each said as its record spelled it, and two spellings of one value
/// compare. `1` and `1.0` refused until that date, an integer and a float
/// having been two kinds.
///
/// Perturbation: read either member through `serde_json`'s value and the two
/// integers compare; compare by the text and the pairs of one value refuse.
/// Each watched.
#[test]
fn numbers_compare_by_their_exact_value_in_both_verbs() {
    let summed = |n: &str| format!(r#"{{"binary":"w","seed":{n},"sha256":"{SUM_ONE}"}}"#);
    let inside = |n: &str| format!(r#"{{"binary":"w","deep":[{{"n":{n}}}],"sha256":"{SUM_ONE}"}}"#);
    let compiled = |n: &str| format!(r#"{{"binary":"w","seed":{n}}}"#);
    let loops = |n: &str| {
        list(&[&laid("default", LAID_ONE, SUM_ONE, 8).replace(":8}", &format!(":{n}}}"))])
    };
    let one = file_loop(PATH_ONE, SUM_ONE);
    let both = |name: &str, left: &str, right: &str| {
        [
            compare_under(&format!("exact-{name}"), left, right),
            compare_runs_under(&format!("exact-runs-{name}"), left, right),
        ]
    };
    let [a, b] = PAST;
    for (name, left, right, said) in [
        (
            "summed",
            summed(a),
            summed(b),
            format!("the composers differ at seed: {a} on the left"),
        ),
        (
            "inside",
            inside(a),
            inside(b),
            format!(r#"the composers differ at deep: [{{"n":{a}}}] on the left"#),
        ),
        (
            "compiled",
            compiled(a),
            compiled(b),
            format!(r#"the composers differ: {{"binary":"w","seed":{a}}} composed the left"#),
        ),
    ] {
        for out in both(name, &left, &right) {
            let detail = detail_of(&out);
            assert!(detail.starts_with(&said), "{detail}");
            assert!(detail.contains(b), "the right's own digits: {detail}");
        }
    }
    let said = detail(&laid_under(
        (&one, Some(&loops(a))),
        (&one, Some(&loops(b))),
    ));
    assert!(
        said.contains(&format!(
            "in max_decodes: {a} on the left record and {b} on"
        )),
        "{said}"
    );
    for (at, (x, y)) in [
        ("1", "1.0"),
        ("1.0", "1.00"),
        ("1e2", "100"),
        (a, "1.8446744073709551616e19"),
    ]
    .into_iter()
    .enumerate()
    {
        for (kind, of) in [
            ("summed", &summed as &dyn Fn(&str) -> String),
            ("inside", &inside),
            ("compiled", &compiled),
        ] {
            for out in both(&format!("{kind}-{at}"), &of(x), &of(y)) {
                assert_eq!(out.status.code(), Some(0), "{kind}: {x} and {y}: {out:?}");
            }
        }
        let out = laid_under((&one, Some(&loops(x))), (&one, Some(&loops(y))));
        assert_eq!(out.status.code(), Some(0), "{x} and {y}: {out:?}");
    }
}

/// `small_capture` as a replay's record, its bracket closed certified, with
/// generations that drew nothing before, inside and after the turn that drew,
/// or with those alone.
fn capture_with_empties(drew: bool) -> String {
    let empty = |turn: &str| {
        format!(
            r#"{{"session":"s","run":"r","turn":"{turn}","sequence":"9","kind":"model.measurement","payload":{{"output_tokens":[]}}}}"#
        )
    };
    let bracket = |kind: &str, payload: &str| {
        format!(r#"{{"session":"s","run":"r","sequence":"9","kind":"{kind}","payload":{payload}}}"#)
    };
    let small = small_capture().replace("[5,6]", "[1,2]");
    let (load, turn) = small.split_once('\n').expect("a load and a turn");
    let mut lines = vec![
        load.to_string(),
        bracket("replay.opened", "{}"),
        empty("t-0"),
    ];
    lines.push(empty("t-1"));
    if drew {
        lines.extend(turn.lines().map(str::to_string));
    }
    lines.extend([
        empty("t-1"),
        empty("t-2"),
        bracket("replay.closed", r#"{"outcome":{"kind":"certified"}}"#),
    ]);
    lines.join("\n") + "\n"
}

/// **A generation that drew nothing lost no column**, per `weaver-analysis-Spec`
/// section 5: `compare` finds the same positions and `lens` the same ranks with
/// such generations and without them. A record that drew nothing at all is
/// refused for that and not for a missing column, and one beside a record that
/// drew is another path. A column missing beside a drawn token refuses `lens`
/// as before.
///
/// Perturbation: call either record's empty column set a missing column, count
/// no token, or skip a column's turn over an empty list, and this fails.
#[test]
fn a_generation_that_drew_nothing_lost_no_column() {
    let scratch = Scratch::new("drew-nothing");
    let (model, lens) = sharded_model(&scratch.0);
    safetensors_file(&lens, &[("0", vec![2, 2], vec![1.0, 0.0, 0.0, 1.0])]);
    let write = |name: &str, text: String| {
        let path = scratch.0.join(name);
        std::fs::write(&path, text).expect("a capture written");
        path
    };
    let verb = |args: &[&std::path::Path], more: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
            .args(args)
            .args(more)
            .output()
            .expect("the binary runs")
    };
    let said = |out: &std::process::Output| String::from_utf8_lossy(&out.stderr).into_owned();
    let compare = |left: &std::path::Path, right: &std::path::Path| {
        verb(&["compare".as_ref(), left, right], &[])
    };
    let read = |capture: &std::path::Path| {
        let more = ["--layers", "0", "--min-top5", "0"];
        let args = ["lens".as_ref(), capture, "--lens".as_ref(), &lens];
        verb(
            &[&args[..], &["--weights".as_ref(), &model]].concat(),
            &more,
        )
    };

    let some = capture_with_empties(true);
    let empties = |line: &&str| !line.contains(r#""output_tokens":[]"#);
    let plain = some.lines().filter(empties).collect::<Vec<_>>().join("\n") + "\n";
    let some = write("some", some);
    let plain = write("plain", plain);
    let none = write("none", capture_with_empties(false));

    for right in [&some, &plain] {
        let out = compare(&some, right);
        assert!(out.status.success(), "{out:?}");
        let line: serde_json::Value = serde_json::from_slice(&out.stdout).expect("one line");
        assert_eq!(
            (&line["positions"], &line["values"]),
            (&2.into(), &8.into()),
            "{line}"
        );
    }
    assert!(said(&compare(&none, &none)).contains("neither record drew a token"));
    for (left, right) in [(&none, &some), (&some, &none)] {
        let why = said(&compare(left, right));
        assert!(why.contains("the token paths differ"), "{why}");
    }

    let body = |out: std::process::Output| {
        assert!(out.status.success(), "{out:?}");
        let text = String::from_utf8(out.stdout).expect("text");
        let lines = text
            .lines()
            .map(|line| serde_json::from_str(line).expect("a line"));
        let kept = lines.filter(|line: &serde_json::Value| line.get("control").is_some());
        kept.map(|line| {
            (
                line["positions"].clone(),
                line["top5"].clone(),
                line["top1"].clone(),
            )
        })
        .collect::<Vec<_>>()
    };
    let with = body(read(&some));
    assert!(!with.is_empty());
    assert_eq!(with, body(read(&plain)));
    let why = said(&read(&none));
    assert!(why.contains("the record drew no token"), "{why}");
    let text = std::fs::read_to_string(&some).expect("read");
    let short = text
        .lines()
        .filter(|line| !line.contains(r#""position":4"#));
    let short = write("short", short.collect::<Vec<_>>().join("\n") + "\n");
    let why = said(&read(&short));
    assert!(why.contains("holds 1 columns against 2"), "{why}");
}

/// **A capture that lost a column is compared with nothing**, per
/// `weaver-analysis-Spec` section 5 as of 2026-12-28: the first column or the
/// last one, on both sides or on either alone, and a column too many, each
/// refused naming its side, its turn and both counts. Two that lost the same
/// column were called identical until that date.
///
/// Perturbation: drop the refusal, ask the right record first, or refuse only
/// where columns are fewer, and this fails.
#[test]
fn a_capture_that_lost_a_column_is_compared_with_nothing() {
    let small = small_capture();
    let column = |position: &str| {
        let holds = |line: &&str| line.contains(&format!(r#""position":{position},"#));
        small.lines().find(holds).expect("a column").to_string() + "\n"
    };
    let more = column("4") + &column("4").replace(r#""position":4"#, r#""position":5"#);
    let cases = [
        ("first", column("3"), String::new(), 1),
        ("last", column("4"), String::new(), 1),
        ("more", column("4"), more, 3),
    ];
    for (name, from, to, held) in cases {
        for (case, left, right, side) in [
            ("both", Some(&*to), Some(&*to), "left"),
            ("left", Some(&*to), None, "left"),
            ("right", None, Some(&*to), "right"),
        ] {
            let out = compare_changed(&format!("lost-{name}-{case}"), &from, left, right);
            let stderr = incomparable(&out);
            let said = format!(
                "the {side} record's model.measurement in turn t-1 has {held} residual columns against 2 drawn tokens"
            );
            assert!(stderr.contains(&said), "{name} {case}: {stderr}");
        }
    }
}

/// `lens` over one drawn token whose layer 0, which the lens reads as it is, and
/// final layer are given, in the model of [`sharded_model`], whose three tokens
/// score `x`, `y` and `x + y` of a column.
fn control_over(
    scratch: &Scratch,
    [layer, column]: [&str; 2],
    token: u32,
    more: &[&str],
) -> std::process::Output {
    let (model, lens) = sharded_model(&scratch.0);
    safetensors_file(&lens, &[("0", vec![2, 2], vec![1.0, 0.0, 0.0, 1.0])]);
    let line = |sequence: u32, turn: &str, kind: &str, payload: &str| {
        format!(
            r#"{{"session":"s","run":"r",{turn}"sequence":"{sequence}","kind":"{kind}","payload":{payload}}}"#
        ) + "\n"
    };
    let turn = r#""turn":"t-1","#;
    let record = [
        line(0, "", "replay.opened", r#"{"reader_elected":true}"#),
        line(
            1,
            turn,
            "residual.column",
            &format!(r#"{{"position":3,"values":[{layer},{column}]}}"#),
        ),
        line(
            2,
            turn,
            "model.measurement",
            &format!(r#"{{"output_tokens":[{token}]}}"#),
        ),
        line(
            3,
            "",
            "replay.closed",
            r#"{"outcome":{"kind":"certified"}}"#,
        ),
    ];
    let capture = scratch.0.join("capture");
    std::fs::write(&capture, record.concat()).expect("a capture written");
    std::process::Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .arg("lens")
        .arg(&capture)
        .arg("--lens")
        .arg(&lens)
        .arg("--weights")
        .arg(&model)
        .args(["--layers", "0"])
        .args(more)
        .output()
        .expect("the binary runs")
}

/// The control's line and what standard error held.
fn control_said(out: &std::process::Output) -> (serde_json::Value, String) {
    let said = String::from_utf8_lossy(&out.stdout);
    let first = said.lines().next().map(serde_json::from_str);
    (
        first.map_or(serde_json::Value::Null, |line| line.expect("a line")),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// **The control does not pass by a tie**, per `weaver-analysis-Spec` section 5
/// as of 2026-12-31: a token ranks behind every other that scores as it does. A
/// final column of zeros scores every token alike, and each token drawn was the
/// first by it.
///
/// Perturbation: rank by the scores above it alone, and this fails.
#[test]
fn a_tie_is_no_first_place_in_the_control() {
    // Scores 1, 2 and 3, then 1, 0 and 1, then none above another.
    for (name, column, top1) in [
        ("apart", "[1.0,2.0]", [0, 0, 1]),
        ("two", "[1.0,0.0]", [0, 0, 0]),
        ("zeros", "[0.0,0.0]", [0, 0, 0]),
    ] {
        for (token, first) in top1.into_iter().enumerate() {
            let scratch = Scratch::new(&format!("tie-{name}-{token}"));
            let out = control_over(
                &scratch,
                ["[0.5,0.25]", column],
                token as u32,
                &["--min-top5", "0"],
            );
            let (control, stderr) = control_said(&out);
            assert_eq!(control["top1"], first, "{name} {token}: {stderr}");
        }
    }
}

/// **A column whose scores are no finite numbers is not read**: the control
/// refuses over it, and a layer of it is named as skipped. Every comparison with
/// such a score is false, so each token drawn was the first by it. JSON holds
/// `1e39`, which is past an `f32`, and the square of `1e30` is.
///
/// Perturbations: leave either check out, of the column's square or of the
/// scores, or read the layer all the same, and this fails.
#[test]
fn a_score_that_is_no_number_is_not_ranked() {
    for (name, column) in [("past", "[1e39,1.0]"), ("square", "[1e30,1.0]")] {
        let scratch = Scratch::new(&format!("no-number-{name}"));
        let out = control_over(&scratch, ["[0.5,0.25]", column], 0, &["--min-top5", "0"]);
        let (control, stderr) = control_said(&out);
        assert!(!out.status.success() && control.is_null(), "{control}");
        assert!(
            stderr.contains("the final layer at position 3 gives no finite score"),
            "{stderr}"
        );
    }

    // The same column at the layer that is read: there is no reading of it.
    for (layer, reads) in [("[1.0,2.0]", true), ("[1e30,1.0]", false)] {
        let scratch = Scratch::new(&format!("no-number-layer-{reads}"));
        let out = control_over(&scratch, [layer, "[1.0,2.0]"], 2, &["--min-top5", "0"]);
        let (_, stderr) = control_said(&out);
        assert_eq!(out.status.success(), reads, "{stderr}");
        let none = stderr.contains("no requested layer reads at position 3");
        assert_eq!(none, !reads, "{stderr}");
    }

    // A head that holds no number gives none, whatever the column.
    let head = Scratch::new("no-number-head");
    let path = head.0.join("model.safetensors");
    let tensors = |bad: f32| {
        [
            ("lm_head.weight", vec![2, 2], vec![1.0, 0.0, bad, 1.0]),
            ("model.norm.weight", vec![2], vec![1.0, 1.0]),
        ]
    };
    for (bad, reads) in [(0.5, true), (f32::NAN, false), (f32::INFINITY, false)] {
        safetensors_file(&path, &tensors(bad));
        let unembedding = weaver_analysis::Unembedding::open(&path, 1e-6).expect("opens");
        assert_eq!(unembedding.logits(&[1.0, 2.0]).is_some(), reads, "{bad}");
    }
}

/// **The control's bar is a rate**, from 0 to 1. No rate is below one that is no
/// number, so the control passed whatever it found.
///
/// Perturbation: take any number that parses, and this fails.
#[test]
fn the_control_s_bar_is_a_rate() {
    for bar in ["nan", "inf", "-0.1", "1.1", "x"] {
        let scratch = Scratch::new(&format!("bar-{bar}"));
        let out = control_over(
            &scratch,
            ["[0.5,0.25]", "[1.0,2.0]"],
            2,
            &["--min-top5", bar],
        );
        let (control, stderr) = control_said(&out);
        assert!(!out.status.success() && control.is_null(), "{bar}");
        assert!(
            stderr.contains("--min-top5 is not a rate"),
            "{bar}: {stderr}"
        );
    }
    for bar in ["0", "1"] {
        let scratch = Scratch::new(&format!("bar-{bar}"));
        let out = control_over(
            &scratch,
            ["[0.5,0.25]", "[1.0,2.0]"],
            2,
            &["--min-top5", bar],
        );
        assert!(out.status.success(), "{bar}: {out:?}");
    }
}

/// **`--topk` is how many tokens of each layer are told**, and 5 where it is not
/// given.
///
/// Perturbation: read the option and keep 5, and this fails.
#[test]
fn topk_is_how_many_tokens_are_told() {
    for (more, told) in [
        (&["--topk", "1"][..], serde_json::json!([2])),
        (&["--topk", "2"], serde_json::json!([2, 0])),
        (&[], serde_json::json!([2, 0, 1])),
    ] {
        let scratch = Scratch::new(&format!("topk-{}", more.len() + told.to_string().len()));
        let out = control_over(&scratch, ["[2.0,1.0]", "[1.0,2.0]"], 2, more);
        let said = String::from_utf8_lossy(&out.stdout);
        let line = said.lines().nth(1).unwrap_or_else(|| panic!("{out:?}"));
        let line: serde_json::Value = serde_json::from_str(line).expect("a line");
        assert_eq!(line["trajectory"]["0"], told, "{more:?}");
    }
}

/// **`--rms-epsilon` stands under the norm's root.** It scales every score of a
/// column alike, so it moves no rank of an ordinary one. Under a large one the
/// scores of a small column are all 0, and none is the first.
///
/// Perturbation: read the option and keep `1e-6`, and this fails.
#[test]
fn the_epsilon_given_is_the_norm_s() {
    for (name, more, top1) in [
        ("default", &["--min-top5", "0"][..], 1),
        ("given", &["--min-top5", "0", "--rms-epsilon", "1e38"], 0),
    ] {
        let scratch = Scratch::new(&format!("epsilon-{name}"));
        let out = control_over(&scratch, ["[2.0,1.0]", "[1e-30,2e-30]"], 2, more);
        let (control, stderr) = control_said(&out);
        assert_eq!(control["top1"], top1, "{name}: {stderr}");
    }
}

//! conforms: analysis-member-not-read-refuses
//! conforms: analysis-control-gates-the-reading
//! conforms: analysis-captures-compare-exactly
//! conforms: analysis-threaded-head-is-bit-identical
//! conforms: analysis-lens-refuses-other-weights
//! conforms: analysis-compare-refuses-across-loops-and-members
//! conforms: analysis-loop-file-matches-by-its-sha256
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

/// The two fixtures predate the `load` event naming its composer and its
/// member, which the harness has done since 2026-09-03, so a comparison of
/// them refuses as mute by `weaver-analysis-Spec` section 5. The tests of
/// the value comparison seat the one provenance both records would have
/// carried, the worker binary with no loop file and the member not standing.
fn named(record: &str) -> Capture {
    let mut capture = Capture::of(&parse_record(record));
    capture.provenance = Some(Provenance {
        binary: "worker".into(),
        file: None,
        sha256: None,
        not_a_sum: None,
        not_a_path: None,
        state_member: false,
    });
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
    other_loop.provenance = Some(Provenance {
        binary: "pyworker".into(),
        file: Some("/usr/local/libexec/weaver/loops/alpha_loop.py".into()),
        sha256: Some("5d34b9df996815d9f228a70f0d38f5dbbb17a878ed5ded578c5e87ec3071cc00".into()),
        not_a_sum: None,
        not_a_path: None,
        state_member: false,
    });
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
    with_member.provenance.as_mut().unwrap().state_member = true;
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
/// Perturbations: compare the `file` in `same_composer` again and the first
/// case refuses; write `loop_file` on every verdict and the one-path case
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
/// Perturbations: drop the sha256 from `same_composer` and its check and
/// this pair is identical; name one sum in the sentence, or each by its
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
/// Perturbation: drop the sha256 from `same_composer` and its check and this
/// pair is identical. Watched.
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
/// older than the fact, which was false of a current composer. **A record
/// whose load names no composer keeps that sentence**, since it is true of
/// it.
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

    for (name, left, right, side) in [
        ("no-composer-left", "{}", no_sum.as_str(), "left"),
        (
            "no-binary-right",
            no_sum.as_str(),
            r#"{"binary":""}"#,
            "right",
        ),
    ] {
        let stderr = incomparable(&compare_under(name, left, right));
        assert!(
            stderr.contains(&format!(
                "the {side} record's load names no loop and no member: a record older than the fact"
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
/// another loop's.
///
/// Perturbations: take any string that is not empty for a sum, as until
/// that date, and every string here compares; fold the case and the
/// upper-case pair compares; read a `sha256` of another shape as none named
/// and the pairs with no `file` compare. Each watched.
#[test]
fn a_sha256_of_another_shape_is_no_sum_for_a_capture() {
    let upper = SUM_ONE.to_uppercase();
    for (at, other) in [
        r#""c3c3""#.to_string(),
        format!(r#""{}""#, &SUM_ONE[1..]),
        format!(r#""{SUM_ONE}c""#),
        format!(r#""{upper}""#),
        format!(r#""{}g""#, &SUM_ONE[1..]),
        "7".to_string(),
    ]
    .iter()
    .enumerate()
    {
        let escaped = other.replace('"', r#"\""#);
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
/// loops, since the bytes are one file's.
///
/// Perturbation: drop the binary's check where both name a sum, there and in
/// `same_composer`, and this pair is identical. Watched.
#[test]
fn one_loop_file_under_two_binaries_refuses() {
    let other = file_loop(PATH_TWO, SUM_ONE).replace(r#""worker""#, r#""another""#);
    let stderr = incomparable(&compare_under(
        "two-binaries",
        &file_loop(PATH_ONE, SUM_ONE),
        &other,
    ));
    assert!(
        stderr.contains(
            "the composers differ at binary: worker on the left record and another on the right"
        ),
        "{stderr}"
    );
    assert!(stderr.contains("two composers'"), "{stderr}");
    assert!(!stderr.contains("two loops'"), "one loop file: {stderr}");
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

    let mut positive = a.clone_shallow();
    let mut negative = a.clone_shallow();
    positive.columns.get_mut(&key).unwrap()[0][0] = 0.0_f32;
    negative.columns.get_mut(&key).unwrap()[0][0] = -0.0_f32;
    assert!(
        matches!(compare(&positive, &negative), Comparison::Diverged { .. }),
        "a signed zero is a difference in the bytes"
    );

    let mut left = a.clone_shallow();
    let mut right = a.clone_shallow();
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
    for key in capture.paired() {
        assert!(capture.drawn.contains_key(&key), "every read column drew");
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
/// `null` values compare on the other column, and a `null` `state_member`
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
    for (key, good) in [
        ("output_tokens", "[5,6]"),
        ("position", "3"),
        ("values", "[[0.5,0.25],[1.5,2.5]]"),
    ] {
        let null = format!(r#""{key}":null"#);
        let out = compare_changed(
            &format!("not-read-null-{key}"),
            &format!(r#""{key}":{good}"#),
            Some(&null),
            Some(&null),
        );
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
    assert!(stderr.contains("older than the fact"), "{stderr}");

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
    assert_eq!(
        weaver_analysis::sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        weaver_analysis::sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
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

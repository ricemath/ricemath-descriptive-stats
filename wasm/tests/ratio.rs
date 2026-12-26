//! The wasm module replays the oracle rows of tests/data/ratio.tsv (read in place) for the three forms of
//! the ratio of means; a limit that does not exist is NaN and the kind code names which limits exist.
#![cfg(test)]
use ricemath_descriptive_stats_wasm::call;

/// Public numbers of the three forms (the names after number 60 are listed in `more.rs`).
fn number(name: &str) -> u32 {
    match name {
        "ratio_of_means" => 79,
        "ratio_of_means_from_summary" => 80,
        _ => 81,
    }
}

fn list(s: &str) -> Vec<f64> {
    s.split(',').map(|v| v.parse().expect("number")).collect()
}

fn len(v: &[f64]) -> f64 {
    f64::from(u32::try_from(v.len()).expect("small"))
}

#[test]
fn oracle_rows_agree_and_absent_limits_are_nan() {
    let text = std::fs::read_to_string("../tests/data/ratio.tsv").expect("data file");
    let mut kinds = [0_usize; 5];
    for f in text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').collect::<Vec<_>>())
    {
        let vcode = if f[3] == "welch" { 1.0 } else { 0.0 };
        let conf: f64 = f[4].parse().expect("confidence");
        let (x, y) = (list(f[1]), list(f[2]));
        let args = match f[0] {
            "ratio_of_means_from_summary" => [x, y]
                .concat()
                .into_iter()
                .chain([vcode, conf])
                .collect::<Vec<_>>(),
            "ratio_of_means_paired" => {
                [vec![len(&x)], x.clone(), vec![len(&y)], y, vec![conf]].concat()
            }
            _ => [
                vec![len(&x)],
                x.clone(),
                vec![len(&y)],
                y,
                vec![vcode, conf],
            ]
            .concat(),
        };
        let mut out = Vec::new();
        call::<f64>(number(f[0]), &args, &mut out).expect("valid row");
        let want_kind = ["bounded", "outside", "at_most", "at_least", "unlimited"]
            .iter()
            .position(|k| *k == f[5])
            .expect("kind");
        assert_eq!(
            out[3].to_bits(),
            f64::from(u8::try_from(want_kind).expect("kind")).to_bits(),
            "{f:?}"
        );
        kinds[want_kind] += 1;
        if want_kind == 4 {
            assert!(out[4].is_nan() && out[5].is_nan(), "{f:?}");
            continue;
        }
        let (lo, hi): (f64, f64) = (f[9].parse().expect("lower"), f[10].parse().expect("upper"));
        let scale = lo.abs().max(hi.abs()).max(out[0].abs());
        assert!(
            (out[4] - lo).abs() <= 1e-9 * scale && (out[5] - hi).abs() <= 1e-9 * scale,
            "{f:?}: {out:?}"
        );
    }
    assert!(kinds[0] > 10 && kinds[1] > 10 && kinds[4] > 10, "{kinds:?}");
}

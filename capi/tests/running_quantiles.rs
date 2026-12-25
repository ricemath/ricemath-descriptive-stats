//! The C exports of the running histogram and quantile sketch agree with the Rust library.
#![cfg(test)]
use core::ptr::{null, null_mut};
use ricemath_descriptive_stats::streaming::{QuantileSketch, RunningHistogram};
use ricemath_descriptive_stats_capi as c;

const ALPHA: f64 = 0.01;
const MIN_ABS: f64 = 1e-3;
const BINS: usize = 2048;
const PROBS: [f64; 4] = [0.01, 0.5, 0.95, 0.99];

/// Linear congruential values in (0, 1); the same data for every form.
fn data(n: usize) -> Vec<f64> {
    let mut s: u64 = 12345;
    (0..n)
        .map(|_| {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let hi = u32::try_from(s >> 32).expect("high word fits");
            let u = (f64::from(hi) + 0.5) / 4_294_967_296.0;
            1.0 + 999.0 * u - 400.0
        })
        .collect()
}
fn edges() -> Vec<f64> {
    (0..=100).map(|i| -400.0 + 10.0 * f64::from(i)).collect()
}
fn exact(sorted: &[f64], q: f64) -> f64 {
    let n = sorted.len();
    let nf = f64::from(u32::try_from(n).expect("small length"));
    let rank = (1..=n)
        .find(|&r| f64::from(u32::try_from(r).expect("small rank")) >= q * nf)
        .unwrap_or(n);
    sorted[rank - 1]
}

struct Hist {
    state: c::RmStatsHistogram,
    counts: Vec<u64>,
}
fn hist(edges: &[f64]) -> Hist {
    let mut h = Hist {
        state: c::RmStatsHistogram::default(),
        counts: vec![7; edges.len() - 1],
    };
    // SAFETY: valid state, buffers that outlive the state, null detail.
    let code = unsafe {
        c::rm_stats_running_histogram_init(
            &raw mut h.state,
            edges.as_ptr(),
            edges.len(),
            h.counts.as_mut_ptr(),
            h.counts.len(),
            null_mut(),
        )
    };
    assert_eq!(code, 0);
    h
}
struct Sketch {
    state: c::RmStatsSketch,
    pos: Vec<u64>,
    neg: Vec<u64>,
}
fn sketch() -> Box<Sketch> {
    let mut s = Box::new(Sketch {
        state: c::RmStatsSketch::default(),
        pos: vec![0; BINS],
        neg: vec![0; BINS],
    });
    // SAFETY: valid state, buffers that outlive the state, null detail.
    let code = unsafe {
        c::rm_stats_running_sketch_init(
            &raw mut s.state,
            ALPHA,
            MIN_ABS,
            s.pos.as_mut_ptr(),
            s.pos.len(),
            s.neg.as_mut_ptr(),
            s.neg.len(),
            null_mut(),
        )
    };
    assert_eq!(code, 0);
    s
}
fn quantile(s: &Sketch, q: f64) -> c::RmStatsSketchQuantile {
    let mut out = c::RmStatsSketchQuantile::default();
    // SAFETY: valid state and output, null detail.
    assert_eq!(
        // SAFETY: valid state and output, null detail.
        unsafe {
            c::rm_stats_running_sketch_quantile(&raw const s.state, q, &raw mut out, null_mut())
        },
        0
    );
    out
}
fn add_hist(h: &mut Hist, d: &[f64]) -> i32 {
    // SAFETY: valid state and input, null detail.
    unsafe {
        c::rm_stats_running_histogram_push_array(&raw mut h.state, d.as_ptr(), d.len(), null_mut())
    }
}
fn add_sketch(s: &mut Sketch, d: &[f64]) -> i32 {
    // SAFETY: valid state and input, null detail.
    unsafe {
        c::rm_stats_running_sketch_push_array(&raw mut s.state, d.as_ptr(), d.len(), null_mut())
    }
}

#[test]
fn c_replays_the_oracle_rows() {
    let d = data(20_000);
    let e = edges();
    let mut h = hist(&e);
    assert_eq!(add_hist(&mut h, &d), 0);
    // The oracle: the Rust library on the same data and edges.
    let mut want = vec![0u64; e.len() - 1];
    let mut rust = RunningHistogram::new(&e, &mut want).unwrap();
    rust.push_slice(&d).unwrap();
    let (below, above) = (rust.below(), rust.above());
    assert_eq!(h.counts, rust.counts());
    assert_eq!((below, above), (0, 0));
    let mut s = sketch();
    assert_eq!(add_sketch(&mut s, &d), 0);
    let mut sorted = d.clone();
    sorted.sort_by(f64::total_cmp);
    for q in PROBS {
        let got = quantile(&s, q);
        let want = exact(&sorted, q);
        assert_eq!(got.bound_holds, 1);
        assert!(
            (got.value - want).abs() <= ALPHA * want.abs(),
            "{q}: {} {want}",
            got.value
        );
        let (mut lo_hi, want_bin) = (c::RmStatsInterval::<f64>::default(), {
            let mut tmp = vec![0u64; e.len() - 1];
            let mut r = RunningHistogram::new(&e, &mut tmp).unwrap();
            r.push_slice(&d).unwrap();
            r.quantile_bins(q).unwrap()
        });
        // SAFETY: valid state and output, null detail.
        let code = unsafe {
            c::rm_stats_running_histogram_quantile_bins(
                &raw const h.state,
                q,
                &raw mut lo_hi,
                null_mut(),
            )
        };
        assert_eq!(code, 0);
        assert_eq!((lo_hi.lower, lo_hi.upper), want_bin);
    }
}

#[test]
fn merge_is_equal_to_one_pass() {
    let d = data(10_000);
    let (a, b) = d.split_at(3_333);
    let e = edges();
    let (mut whole, mut left, mut right) = (hist(&e), hist(&e), hist(&e));
    add_hist(&mut whole, &d);
    add_hist(&mut left, a);
    add_hist(&mut right, b);
    // SAFETY: two valid distinct states, null detail.
    assert_eq!(
        // SAFETY: two valid distinct states, null detail.
        unsafe {
            c::rm_stats_running_histogram_merge(
                &raw mut left.state,
                &raw const right.state,
                null_mut(),
            )
        },
        0
    );
    assert_eq!(left.counts, whole.counts);
    let (mut sw, mut sl, mut sr) = (sketch(), sketch(), sketch());
    add_sketch(&mut sw, &d);
    add_sketch(&mut sl, a);
    add_sketch(&mut sr, b);
    // SAFETY: two valid distinct states, null detail.
    assert_eq!(
        // SAFETY: two valid distinct states, null detail.
        unsafe {
            c::rm_stats_running_sketch_merge(&raw mut sl.state, &raw const sr.state, null_mut())
        },
        0
    );
    assert_eq!(
        (sl.pos.clone(), sl.neg.clone()),
        (sw.pos.clone(), sw.neg.clone())
    );
    for q in PROBS {
        assert_eq!(quantile(&sl, q), quantile(&sw, q));
    }
}

#[test]
fn skip_forms_ignore_missing_values() {
    let clean = data(5_000);
    let mut dirty = Vec::new();
    for (i, v) in clean.iter().enumerate() {
        dirty.push(*v);
        if i % 7 == 0 {
            dirty.push(f64::NAN);
        }
        if i % 11 == 0 {
            dirty.push(f64::INFINITY);
        }
    }
    let skipped_want = dirty.len() - clean.len();
    let e = edges();
    let (mut usual, mut skipping) = (hist(&e), hist(&e));
    add_hist(&mut usual, &clean);
    // The usual form refuses a missing value.
    assert_eq!(
        add_hist(&mut skipping, &dirty) & 255,
        c::RM_STATS_INVALID_INPUT
    );
    let mut skipped = 0usize;
    // SAFETY: valid state, input and output, null detail.
    let code = unsafe {
        c::rm_stats_running_histogram_push_array_skipping(
            &raw mut skipping.state,
            dirty.as_ptr(),
            dirty.len(),
            &raw mut skipped,
            null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(skipped, skipped_want);
    assert_eq!(skipping.counts, usual.counts);
    let (mut su, mut ss) = (sketch(), sketch());
    add_sketch(&mut su, &clean);
    skipped = 0;
    // SAFETY: valid state, input and output, null detail.
    let code = unsafe {
        c::rm_stats_running_sketch_push_array_skipping(
            &raw mut ss.state,
            dirty.as_ptr(),
            dirty.len(),
            &raw mut skipped,
            null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(skipped, skipped_want);
    assert_eq!(
        (ss.pos.clone(), ss.neg.clone()),
        (su.pos.clone(), su.neg.clone())
    );
}

#[test]
fn empty_and_invalid_input_give_the_rust_result() {
    let e = edges();
    let mut h = hist(&e);
    let mut s = sketch();
    // An empty array adds nothing and succeeds, as in Rust.
    assert_eq!(add_hist(&mut h, &[]), 0);
    assert_eq!(add_sketch(&mut s, &[]), 0);
    // A quantile of no values is the Rust error.
    let mut out = c::RmStatsSketchQuantile::default();
    let rust_kind = {
        let (mut p, mut n) = (vec![0u64; BINS], vec![0u64; BINS]);
        let r = QuantileSketch::new(ALPHA, MIN_ABS, &mut p, &mut n).unwrap();
        assert!(matches!(
            r.quantile(0.5),
            Err(ricemath_descriptive_stats::Error::InvalidInput { .. })
        ));
        c::RM_STATS_INVALID_INPUT
    };
    // SAFETY: valid state and output, null detail.
    let code = unsafe {
        c::rm_stats_running_sketch_quantile(&raw const s.state, 0.5, &raw mut out, null_mut())
    };
    assert_eq!(c::rm_stats_error_kind(code), rust_kind);
    assert_ne!(code, 0);
    // A bad probability.
    // SAFETY: valid state and output, null detail.
    let code = unsafe {
        c::rm_stats_running_sketch_quantile(&raw const s.state, 2.0, &raw mut out, null_mut())
    };
    assert_eq!(c::rm_stats_error_kind(code), c::RM_STATS_INVALID_INPUT);
    // A non-finite value.
    assert_eq!(
        add_sketch(&mut s, &[f64::NAN]) & 255,
        c::RM_STATS_INVALID_INPUT
    );
    assert_eq!(
        add_hist(&mut h, &[f64::NAN]) & 255,
        c::RM_STATS_INVALID_INPUT
    );
    // Bad edges and a bad error bound.
    let (mut state, mut counts) = (c::RmStatsHistogram::default(), vec![0u64; 2]);
    let bad = [1.0, 1.0, 2.0];
    // SAFETY: valid state and buffers, null detail.
    let code = unsafe {
        c::rm_stats_running_histogram_init(
            &raw mut state,
            bad.as_ptr(),
            3,
            counts.as_mut_ptr(),
            2,
            null_mut(),
        )
    };
    assert_eq!(c::rm_stats_error_kind(code), c::RM_STATS_INVALID_INPUT);
    let (mut st, mut p, mut n) = (c::RmStatsSketch::default(), vec![0u64; 4], vec![0u64; 4]);
    // SAFETY: valid state and buffers, null detail.
    let code = unsafe {
        c::rm_stats_running_sketch_init(
            &raw mut st,
            1.5,
            MIN_ABS,
            p.as_mut_ptr(),
            4,
            n.as_mut_ptr(),
            4,
            null_mut(),
        )
    };
    assert_eq!(c::rm_stats_error_kind(code), c::RM_STATS_INVALID_INPUT);
    // A state that was not started is refused, and a null pointer is refused.
    let blank = c::RmStatsSketch::default();
    // SAFETY: valid state and output, null detail.
    let code = unsafe {
        c::rm_stats_running_sketch_quantile(&raw const blank, 0.5, &raw mut out, null_mut())
    };
    assert_eq!(c::rm_stats_error_kind(code), c::RM_STATS_INVALID_INPUT);
    // SAFETY: a null state is checked by the export.
    let code = unsafe {
        c::rm_stats_running_histogram_push_array(null_mut(), [1.0].as_ptr(), 1, null_mut())
    };
    assert_eq!(c::rm_stats_error_kind(code), c::RM_STATS_NULL_POINTER);
    // SAFETY: a null input is checked by the export.
    let code = unsafe {
        c::rm_stats_running_histogram_push_array(&raw mut h.state, null(), 0, null_mut())
    };
    assert_eq!(c::rm_stats_error_kind(code), c::RM_STATS_NULL_POINTER);
}

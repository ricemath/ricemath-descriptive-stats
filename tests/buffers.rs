//! The replay of `tests/fixtures/buffers.tsv`: each caller buffer (`scratch`, `order`,
//! `out`) at its needed length gives a value, one element less or zero elements gives
//! `InvalidInput` with the buffer name (finding F5 of `docs/sverif/report.md`).

mod common;

use std::cell::Cell;

use ricemath_stats::correlation::{kendall_tau_b_merge, spearman};
use ricemath_stats::location::{hodges_lehmann, hodges_lehmann_shift};
use ricemath_stats::mann_whitney::mann_whitney;
use ricemath_stats::order::rank;
use ricemath_stats::scale::{mad, mad_normal, qn, sn};
use ricemath_stats::wilcoxon::wilcoxon;
use ricemath_stats::{Alternative, Error, Float, Method, TieMethod, ZeroMethod};

/// A zero buffer of `length` elements.
fn buf<T: Float>(length: usize) -> Vec<T> {
    vec![T::ZERO; length]
}

/// The calls of the scratch rows: `f(x, y, scratch)`.
fn scratch_call<T: Float>(function: &str, x: &[T], y: &[T], s: &mut [T]) -> Result<(), Error> {
    let (two, asym) = (Alternative::TwoSided, Method::Asymptotic);
    match function {
        "mad" => mad(&mut x.to_vec(), s).map(drop),
        "mad_normal" => mad_normal(&mut x.to_vec(), s).map(drop),
        "sn" => sn(x, s).map(drop),
        "qn" => qn(x, s).map(drop),
        "hodges_lehmann" => hodges_lehmann(x, s).map(drop),
        "spearman" => spearman(x, y, s).map(drop),
        "kendall_tau_b_merge" => kendall_tau_b_merge(x, y, s).map(drop),
        "hodges_lehmann_shift" => hodges_lehmann_shift(x, y, s).map(drop),
        "mann_whitney" => mann_whitney(x, y, two, asym, false, s).map(drop),
        "wilcoxon" => wilcoxon(x, ZeroMethod::Wilcox, two, asym, false, s).map(drop),
        other => panic!("buffers.tsv: no call for {other}"),
    }
}

const SCRATCH: [&str; 10] = [
    "mad",
    "mad_normal",
    "sn",
    "qn",
    "hodges_lehmann",
    "spearman",
    "kendall_tau_b_merge",
    "hodges_lehmann_shift",
    "mann_whitney",
    "wilcoxon",
];

/// Replays every function of the file in `T`; returns the error rows per buffer name.
fn replay<T: Float>() -> [usize; 3] {
    let mut scratch_errors = 0;
    for function in SCRATCH {
        let (rows, errors) = common::replay_buffers::<T, _>(function, |x, y, buffer, length| {
            assert_eq!(buffer, "scratch", "{function}");
            scratch_call(function, x, y, &mut buf::<T>(length))
        });
        assert_eq!((rows, errors), (3, 2), "{function}");
        scratch_errors += errors;
    }
    let by_buffer = [Cell::new(0_usize), Cell::new(0_usize)];
    let (rows, _) = common::replay_buffers::<T, _>("rank", |x, _, buffer, length| {
        let n = x.len();
        let (order_len, out_len, slot) = match buffer {
            "order" => (length, n, 0),
            "out" => (n, length, 1),
            other => panic!("rank: unknown buffer {other}"),
        };
        let got = rank(
            x,
            TieMethod::Average,
            &mut vec![0; order_len],
            &mut buf::<T>(out_len),
        );
        if let (Some(c), true) = (by_buffer.get(slot), got.is_err()) {
            c.set(c.get() + 1);
        }
        got
    });
    assert_eq!(rows, 6, "rank");
    let [order_errors, out_errors] = by_buffer.map(Cell::into_inner);
    [scratch_errors, order_errors, out_errors]
}

#[test]
fn buffer_rows_f64() {
    assert_eq!(replay::<f64>(), [20, 2, 2]);
}

#[test]
fn buffer_rows_f32() {
    assert_eq!(replay::<f32>(), [20, 2, 2]);
}

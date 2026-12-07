//! The replay of `tests/fixtures/buffers.tsv`: each caller buffer (`scratch`, `order`,
//! `out`) at its needed length gives a value, one element less or zero elements gives
//! `InvalidInput` with the buffer name (finding F5 of `docs/sverif/report.md`).

mod common;

use core::cell::Cell;

use common::Out;
use ricemath_descriptive_stats::correlation::{kendall_tau_b_merge, spearman};
use ricemath_descriptive_stats::location::{hodges_lehmann, hodges_lehmann_shift};
use ricemath_descriptive_stats::mann_whitney::mann_whitney;
use ricemath_descriptive_stats::order::rank;
use ricemath_descriptive_stats::scale::{mad, mad_normal, qn, sn};
use ricemath_descriptive_stats::wilcoxon::wilcoxon;
use ricemath_descriptive_stats::{Alternative, Error, Float, Method, TieMethod, ZeroMethod};

/// A zero buffer of `length` elements.
fn buf<T: Float>(length: usize) -> Vec<T> {
    vec![T::ZERO; length]
}

/// Replays every row of `function` in `tests/fixtures/buffers.tsv` (the buffer length rows of
/// `tools/oracle/gen_buffers.py`) through `f(x, y, buffer, length)` and returns
/// `(rows, error rows)`.
///
/// `x` and `y` are the samples of the row as `T` (`y` empty for one slice); `buffer` names
/// the buffer (`scratch`, `order` or `out`) that has `length` elements; the closure gives
/// every other buffer of the call its needed length. Column `error`: `-` must give `Ok`,
/// `InvalidInput:<name>` must give `Error::InvalidInput` with that name.
fn replay_buffers<T, F>(function: &str, f: F) -> (usize, usize)
where
    T: Float,
    F: Fn(&[T], &[T], &str, usize) -> Result<(), Error>,
{
    let samples = common::samples();
    let slice = |name: &str| -> Vec<T> {
        assert!(
            name == "empty" || samples.contains_key(name),
            "{function}: unknown sample {name}"
        );
        samples
            .get(name)
            .map(|d| d.iter().map(|&v| T::from_f64(v)).collect())
            .unwrap_or_default()
    };
    let text = common::read("buffers.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns = lines.next().unwrap_or_default();
    assert_eq!(
        columns, "function\tx\ty\tbuffer\tlength\terror",
        "buffers.tsv: columns"
    );
    let (mut rows, mut error_rows, mut failures) = (0, 0, Vec::new());
    for line in lines {
        let cells: Vec<&str> = line.split('\t').collect();
        assert_eq!(cells.len(), 6, "buffers.tsv: bad row {line:?}");
        let at = |i: usize| cells.get(i).copied().unwrap_or_default();
        if at(0) != function {
            continue;
        }
        rows += 1;
        let length: usize = at(4).parse().unwrap_or(usize::MAX);
        assert!(length < 1 << 20, "buffers.tsv: bad length {line:?}");
        let got = f(&slice(at(1)), &slice(at(2)), at(3), length);
        let (want, ok) = if at(5) == "-" {
            ("Ok", got.is_ok())
        } else {
            error_rows += 1;
            (
                at(5),
                at(5).starts_with("InvalidInput:") && common::error_ok(at(5), &got),
            )
        };
        if !ok {
            failures.push(format!("{line}: expected {want}, got {got:?}"));
        }
    }
    assert!(rows > 0, "no buffer rows of {function}");
    assert!(
        failures.is_empty(),
        "{function}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    (rows, error_rows)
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
        let (rows, errors) = replay_buffers::<T, _>(function, |x, y, buffer, length| {
            assert_eq!(buffer, "scratch", "{function}");
            scratch_call(function, x, y, &mut buf::<T>(length))
        });
        assert_eq!((rows, errors), (3, 2), "{function}");
        scratch_errors += errors;
    }
    let by_buffer = [Cell::new(0_usize), Cell::new(0_usize)];
    let (rows, _) = replay_buffers::<T, _>("rank", |x, _, buffer, length| {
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

/// The needed length of `rank` (`order` and `out` of `n` elements) gives the fixture values
/// of every `rank` row of `values.tsv` and `values_f32.tsv`.
#[test]
fn rank_needed_length_gives_the_fixture_values() {
    fn run<T: Float>() -> (usize, usize) {
        common::replay::<T, _>("rank", |x, _, a| {
            let mut out = buf::<T>(x.len());
            rank(x, common::tie(a[0]), &mut vec![0; x.len()], &mut out).map(|()| Out::from(out))
        })
    }
    assert!(run::<f64>().0 > 0);
    assert!(run::<f32>().0 > 0);
}

//! Order statistics of the seed: the checked sort, the median and the ranks with ties.
//!
//! Row: seed. Spec: `spec/order.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), functions `sort_values`, `median` and `rank`.
//!
//! The NaN policy of the crate (design point C4 of `PLAN.md`): a NaN or an infinite value in
//! the data is `Error::InvalidInput` `"data"`, never a silent sort order. The functions do
//! not allocate: a function that sorts sorts the caller's slice in place and says so, and a
//! function that needs room takes a caller slice for it.

use core::cmp::Ordering;

use crate::error::{Error, check_data, check_len};
use crate::float::Float;
use crate::support::{count_of, midpoint};
use crate::types::TieMethod;

/// Orders values from smallest to largest. Use it before repeated sorted quantile calls.
/// Sorts `data` ascending in place, in the IEEE total order (`-0` before `+0`).
///
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"data"` when a value is NaN or infinite (the slice is then not
/// changed) or when the length is not exact in the type (`2^24` values for `f32`).
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::order::sort_values;
/// let mut v = [3.0_f64, -1.0, 2.0];
/// sort_values(&mut v).unwrap();
/// assert_eq!(v, [-1.0, 2.0, 3.0]);
/// assert!(sort_values(&mut [1.0_f64, f64::NAN]).is_err());
/// ```
///
/// # See also
/// [`crate::quantile_sorted()`]; reading: [Sorting algorithm](https://en.wikipedia.org/wiki/Sorting_algorithm).
///
/// # References
///
/// Method: `docs/methods/order.md#sort_values`.
pub fn sort_values<T: Float>(data: &mut [T]) -> Result<(), Error> {
    check_data("data", data, 0)?;
    data.sort_unstable_by(Float::total_cmp);
    Ok(())
}

/// Finds the middle of the ordered values. Use it for a typical value that resists extreme observations.
/// The median of `data`: the middle value of the sorted data, or the midpoint of the two
/// middle values when the length is even (quantile type 2 and type 7 at `p = 1/2`).
///
/// The function sorts `data` ascending in place (see [`sort_values`]). The midpoint has one
/// rounding (`a / 2 + b / 2` when `a + b` would overflow).
///
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"data"` for an empty slice or a value that is NaN or infinite.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::order::median;
/// assert_eq!(median(&mut [5.0_f64, 1.0, 3.0]).unwrap(), 3.0);
/// assert_eq!(median(&mut [4.0_f32, 1.0, 3.0, 2.0]).unwrap(), 2.5);
/// ```
///
/// # See also
/// [`crate::quantile()`]; reading: [Median](https://en.wikipedia.org/wiki/Median).
///
/// # References
///
/// Method: `docs/methods/order.md#median`.
pub fn median<T: Float>(data: &mut [T]) -> Result<T, Error> {
    check_data("data", data, 1)?;
    data.sort_unstable_by(Float::total_cmp);
    let n = data.len();
    let upper = data.get(n / 2).copied().unwrap_or(T::NAN);
    if n % 2 == 1 {
        return Ok(upper);
    }
    let lower = data.get(n / 2 - 1).copied().unwrap_or(T::NAN);
    Ok(midpoint(lower, upper))
}

/// Assigns positions to values and handles equal values by a chosen rule. Use it to compare relative order.
/// The ranks (from 1) of `data` with the tie rule `method`, written to `out[..n]`.
///
/// Values that compare equal (`-0` and `+0` too) form a tie group. `order[..n]` is room for
/// the sort: on return it holds the positions of the data in ascending order (ties in the
/// order of their positions). `data` is not changed. Ranks are exact: every rank is an
/// integer or (method `Average`) a half integer below the length.
///
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"data"` for an empty slice, a value that is NaN or infinite, or
/// a length that is not exact in the type; `"order"` or `"out"` when that slice is shorter
/// than `data`.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::{TieMethod, order::rank};
/// let data = [20.0_f64, 10.0, 20.0, 30.0];
/// let (mut order, mut out) = ([0_usize; 4], [0.0_f64; 4]);
/// rank(&data, TieMethod::Average, &mut order, &mut out).unwrap();
/// assert_eq!(out, [2.5, 1.0, 2.5, 4.0]);
/// rank(&data, TieMethod::Dense, &mut order, &mut out).unwrap();
/// assert_eq!(out, [2.0, 1.0, 2.0, 3.0]);
/// ```
///
/// # See also
/// [`crate::spearman()`]; reading: [Ranking](https://en.wikipedia.org/wiki/Ranking).
///
/// # References
///
/// Method: `docs/methods/order.md#rank`.
pub fn rank<T: Float>(
    data: &[T],
    method: TieMethod,
    order: &mut [usize],
    out: &mut [T],
) -> Result<(), Error> {
    check_data("data", data, 1)?;
    let n = data.len();
    check_len("order", order.len(), n)?;
    check_len("out", out.len(), n)?;
    let order = order.get_mut(..n).unwrap_or_default();
    for (i, slot) in order.iter_mut().enumerate() {
        *slot = i;
    }
    let at = |i: usize| data.get(i).copied().unwrap_or(T::NAN);
    order.sort_unstable_by(|&i, &j| {
        at(i)
            .partial_cmp(&at(j))
            .unwrap_or(Ordering::Equal)
            .then(i.cmp(&j))
    });
    let mut start = 0;
    let mut dense = T::ZERO;
    while start < n {
        let v = order.get(start).map_or(T::NAN, |&i| at(i));
        let len = order
            .get(start..)
            .unwrap_or_default()
            .iter()
            .take_while(|&&i| at(i) <= v)
            .count();
        let end = start + len;
        dense = dense + T::ONE;
        let first = count_of::<T>(start).unwrap_or(T::NAN) + T::ONE;
        let last = count_of::<T>(end).unwrap_or(T::NAN);
        let group = order.get(start..end).unwrap_or_default();
        let mut ordinal = first;
        for &i in group {
            let r = match method {
                TieMethod::Average => (first + last) * T::HALF,
                TieMethod::Min => first,
                TieMethod::Max => last,
                TieMethod::Dense => dense,
                TieMethod::Ordinal => ordinal,
            };
            if let Some(slot) = out.get_mut(i) {
                *slot = r;
            }
            ordinal = ordinal + T::ONE;
        }
        start = end;
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/order.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{median, rank, sort_values};
    use crate::error::Error;
    use crate::types::TieMethod;

    #[test]
    fn sort_and_median_follow_the_nan_policy() {
        let mut v = [2.0_f64, f64::NAN, 1.0];
        assert!(matches!(
            sort_values(&mut v),
            Err(Error::InvalidInput { name: "data", .. })
        ));
        assert_eq!(v[0].to_bits(), 2.0_f64.to_bits());
        let mut z = [0.0_f64, -0.0];
        sort_values(&mut z).unwrap();
        assert!(z[0].is_sign_negative() && z[1].is_sign_positive());
        assert!(median::<f32>(&mut []).is_err());
        assert!(median(&mut [1.0_f32, f32::INFINITY]).is_err());
        assert_eq!(median(&mut [7.0_f32]).unwrap().to_bits(), 7.0_f32.to_bits());
        let m = median(&mut [f64::MAX, f64::MAX * 0.5]).unwrap();
        assert_eq!(m.to_bits(), (f64::MAX * 0.75).to_bits());
    }

    #[test]
    fn ranks_of_every_method() {
        let data = [3.0_f32, 1.0, 3.0, 2.0, 3.0];
        let mut order = [0_usize; 5];
        let mut out = [0.0_f32; 5];
        let want = [
            (TieMethod::Average, [4.0, 1.0, 4.0, 2.0, 4.0]),
            (TieMethod::Min, [3.0, 1.0, 3.0, 2.0, 3.0]),
            (TieMethod::Max, [5.0, 1.0, 5.0, 2.0, 5.0]),
            (TieMethod::Dense, [3.0, 1.0, 3.0, 2.0, 3.0]),
            (TieMethod::Ordinal, [3.0, 1.0, 4.0, 2.0, 5.0]),
        ];
        for (method, w) in want {
            rank(&data, method, &mut order, &mut out).unwrap();
            assert_eq!(out, w, "{method:?}");
        }
        assert_eq!(order, [1, 3, 0, 2, 4]);
        assert!(matches!(
            rank(&data, TieMethod::Min, &mut [0; 4], &mut out),
            Err(Error::InvalidInput { name: "order", .. })
        ));
        assert!(matches!(
            rank(&data, TieMethod::Min, &mut order, &mut [0.0; 2]),
            Err(Error::InvalidInput { name: "out", .. })
        ));
        let mut out2 = [0.0_f64; 2];
        rank(&[0.0_f64, -0.0], TieMethod::Average, &mut [0; 2], &mut out2).unwrap();
        assert_eq!(out2, [1.5, 1.5]);
    }
}

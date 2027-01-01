//! Chi-square and G tests for counts, association measures and the `McNemar` test.
//!
//! Tables are row-major slices of `u64` counts. No function allocates: the caller gives the
//! work memory. Every function is generic over [`Float`], so `f32` calls stay in `f32`.
//! The Pearson statistic, the Yates correction, G, Cramer's V, phi and `McNemar` are
//! definitions in common use; no source text was read for them. The degrees of freedom rule
//! of the goodness-of-fit test follows the NIST/SEMATECH e-Handbook, section 1.3.5.15
//! (read: via this task text, locator as named there).
//!
//! There is no `_u` form: the p-value of a test has no first-order rule that the data can
//! feed. The `f32` form is the same function with `T = f32`.

use crate::error::{invalid, no_value};
use crate::regression::inc_beta;
use crate::support::{Sum, count_of, count_u64};
use crate::{Error, Float, TestResult};

/// The result of a chi-square or G test.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CategoricalTest<T> {
    /// The test statistic (chi-square or G).
    pub statistic: T,
    /// The degrees of freedom.
    pub df: T,
    /// The upper-tail p-value, in `[0, 1]`.
    pub p_value: T,
    /// The smallest expected count; a value under 5 warns that the approximation is weak.
    pub min_expected: T,
}

fn ratio_ok(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-8 * a.abs().max(b.abs())
}

/// Upper tail of the chi-square distribution with `df` degrees of freedom.
fn chi_square_sf<T: Float>(x: T, df: T) -> T {
    if x.is_nan() || x <= T::ZERO {
        return T::ONE;
    }
    if !x.is_finite() {
        return T::ZERO;
    }
    let a = df * T::HALF;
    let x = x * T::HALF;
    if df == T::ONE {
        return (x.sqrt()).erfc();
    }
    let front = (a * x.ln() - x - a.ln_gamma()).exp();
    if x < a + T::ONE {
        let mut term = T::ONE / a;
        let mut sum = term;
        let mut n = a;
        for _ in 0..200_000 {
            n = n + T::ONE;
            term = term * x / n;
            sum = sum + term;
            if term <= sum * T::EPSILON * T::HALF {
                break;
            }
        }
        (T::ONE - front * sum).max(T::ZERO)
    } else {
        let mut terms = 32_u32;
        let mut prev = T::NAN;
        loop {
            let mut t = x + T::from_f64(f64::from(2 * terms + 1)) - a;
            for n in (1..=terms).rev() {
                let nf = T::from_f64(f64::from(n));
                let b = x + T::from_f64(f64::from(2 * n - 1)) - a;
                t = b - nf * (nf - a) / t;
            }
            let cur = front / t;
            let settled = (cur - prev).abs() <= T::from_f64(4.0) * T::EPSILON * cur.abs();
            prev = cur;
            if settled || terms >= 1 << 20 {
                break;
            }
            terms *= 2;
        }
        prev.min(T::ONE)
    }
}

/// `ln(1 + x)` that keeps its digits for a small `x`.
fn ln_1p<T: Float>(x: T) -> T {
    let u = T::ONE + x;
    if u == T::ONE {
        x
    } else if u <= T::ZERO {
        T::NAN
    } else {
        u.ln() * x / (u - T::ONE)
    }
}

/// `ln(1 + x) - x`, by its series for a small `x` (no cancellation).
fn ln_1p_minus_x<T: Float>(x: T) -> T {
    if x.abs() >= T::from_f64(0.25) {
        return ln_1p(x) - x;
    }
    let mut power = x * x;
    let mut sum = Sum::new();
    let mut sign = -T::ONE;
    for k in 2..200_u32 {
        let term = sign * power / T::from_f64(f64::from(k));
        sum.add(term);
        if term.abs() <= T::EPSILON * T::from_f64(0.01) * x.abs() * x.abs() {
            break;
        }
        power = power * x;
        sign = -sign;
    }
    sum.value()
}

/// `O ln(O / E) - (O - E)` from `dd = O - E`: `O (ln(1 + x) - x) + dd^2 / E`, `x = dd / E`.
fn g_term<T: Float>(o: T, e: T, dd: T) -> T {
    if o == T::ZERO {
        return e;
    }
    o * ln_1p_minus_x(dd / e) + dd * dd / e
}

fn float_of<T: Float>(n: u64) -> Result<T, Error> {
    count_u64::<T>(n).ok_or_else(|| invalid("table", "count is too large for this type"))
}

/// Checks the table; returns the total `N` and the row and column sums through the closures.
fn check_table<T: Float>(table: &[u64], rows: usize, cols: usize) -> Result<u64, Error> {
    if rows == 0 || cols == 0 || rows.checked_mul(cols) != Some(table.len()) {
        return Err(invalid("table", "length must be rows * cols, both above 0"));
    }
    let mut n = 0_u64;
    for &v in table {
        n = n
            .checked_add(v)
            .ok_or_else(|| invalid("table", "total overflows"))?;
    }
    float_of::<T>(n)?;
    if n == 0 {
        return Err(invalid("table", "total is 0"));
    }
    if table.chunks(cols).any(|row| row.iter().all(|&v| v == 0)) {
        return Err(invalid("table", "a row sum is 0"));
    }
    if (0..cols).any(|j| table.iter().skip(j).step_by(cols).all(|&v| v == 0)) {
        return Err(invalid("table", "a column sum is 0"));
    }
    Ok(n)
}

fn col_sum(table: &[u64], cols: usize, j: usize) -> u128 {
    table
        .iter()
        .skip(j)
        .step_by(cols)
        .map(|&v| u128::from(v))
        .sum()
}

/// A `u64` as `f64`, rounded once like an `as` cast (two exact 32-bit halves, one rounding).
fn u64_f64(v: u64) -> f64 {
    let hi = u32::try_from(v >> 32).unwrap_or(u32::MAX);
    let lo = u32::try_from(v & 0xFFFF_FFFF).unwrap_or(u32::MAX);
    f64::from(hi) * 4_294_967_296.0 + f64::from(lo)
}

/// A `u128` as `f64`, rounded once to nearest even like an `as` cast: the dropped low bits fold into a sticky bit.
fn u128_f64(v: u128) -> f64 {
    let bits = 128 - v.leading_zeros();
    if bits <= 64 {
        return u64_f64(u64::try_from(v).unwrap_or(u64::MAX));
    }
    let shift = bits - 64;
    let sticky = u64::from(v & ((1_u128 << shift) - 1) != 0);
    let top = u64::try_from(v >> shift).unwrap_or(u64::MAX) | sticky;
    libm::ldexp(u64_f64(top), i32::try_from(shift).unwrap_or(0))
}

fn to_t<T: Float>(v: u128) -> T {
    T::from_f64(u128_f64(v))
}

fn signed_to_t<T: Float>(v: i128) -> T {
    let m = u128_f64(v.unsigned_abs());
    T::from_f64(if v < 0 { -m } else { m })
}

/// Per cell: `(O, E, d, rc)` with `d = O N - r c` exact, so `O - E = d / N`.
struct Cells<'a> {
    table: &'a [u64],
    rows: usize,
    cols: usize,
    n: u128,
}

impl Cells<'_> {
    fn each<T: Float>(&self, mut f: impl FnMut(T, T, T, T, T)) {
        let nt = to_t::<T>(self.n);
        for (row, _) in self.table.chunks(self.cols).zip(0..self.rows) {
            let r: u128 = row.iter().map(|&v| u128::from(v)).sum();
            for (j, &cell) in row.iter().enumerate() {
                let c = col_sum(self.table, self.cols, j);
                let o = u128::from(cell);
                let rc = r * c;
                let d = i128::try_from(o * self.n).unwrap_or(i128::MAX)
                    - i128::try_from(rc).unwrap_or(i128::MAX);
                let rct = to_t::<T>(rc);
                f(to_t(o), rct / nt, signed_to_t(d), rct, nt);
            }
        }
    }
}

fn independence_df<T: Float>(rows: usize, cols: usize) -> Result<T, Error> {
    if rows < 2 {
        return Err(invalid("rows", "must be at least 2"));
    }
    if cols < 2 {
        return Err(invalid("cols", "must be at least 2"));
    }
    count_of((rows - 1) * (cols - 1)).ok_or_else(|| invalid("table", "too many cells"))
}

fn min_expected<T: Float>(cells: &Cells<'_>) -> T {
    let mut m = T::INFINITY;
    cells.each::<T>(|_, e, _, _, _| m = m.min(e));
    m
}

/// Tests whether the rows and columns of a table of counts are independent. Use it for counts in groups.
///
/// `E_ij = (row i)(column j) / N`, `chi2 = sum (O - E)^2 / E`, `df = (r - 1)(c - 1)`.
/// With `yates` (2 x 2 only) each term is `max(0, |O - E| - 1/2)^2 / E`.
/// `O - E` is formed from exact integers, so an independent table gives `chi2 = 0`, `p = 1`.
///
/// # Errors
///
/// `InvalidInput` for a table of the wrong length, a total of 0 or one that the type cannot
/// count, a zero row or column sum, fewer than 2 rows or columns, or `yates` on a table that
/// is not 2 x 2.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::categorical::chi_square_independence;
/// let r = chi_square_independence::<f64>(&[10, 20, 30, 40], 2, 2, false).unwrap();
/// assert!((r.statistic - 50.0 / 63.0).abs() < 1e-15);
/// assert_eq!(r.df, 1.0);
/// ```
///
/// # See also
/// [`cramers_v`] and [`crate::fisher_exact()`]; reading: [chi-squared test](https://en.wikipedia.org/wiki/Chi-squared_test).
///
/// # References
///
/// Method: `docs/methods/categorical.md#chi_square_independence`.
pub fn chi_square_independence<T: Float>(
    table: &[u64],
    rows: usize,
    cols: usize,
    yates: bool,
) -> Result<CategoricalTest<T>, Error> {
    let n = check_table::<T>(table, rows, cols)?;
    let df = independence_df::<T>(rows, cols)?;
    if yates && (rows != 2 || cols != 2) {
        return Err(invalid("yates", "needs a 2 x 2 table"));
    }
    let cells = Cells {
        table,
        rows,
        cols,
        n: u128::from(n),
    };
    let mut sum = Sum::new();
    cells.each::<T>(|_, e, d, rct, nt| {
        let mut q = (d / nt).abs();
        if yates {
            q = (q - T::HALF).max(T::ZERO);
        }
        let _ = rct;
        sum.add(q * q / e);
    });
    let statistic = sum.value();
    if !statistic.is_finite() {
        return Err(no_value("the statistic is not a finite value of the type"));
    }
    Ok(CategoricalTest {
        statistic,
        df,
        p_value: chi_square_sf(statistic, df),
        min_expected: min_expected::<T>(&cells),
    })
}

/// Writes the counts that a table would hold under independence. Use it to see which cells differ most.
///
/// # Errors
///
/// The errors of [`chi_square_independence`] for the table, and `InvalidInput "out"` when
/// `out` is shorter than `rows * cols`.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::categorical::expected_counts;
/// let mut out = [0.0_f64; 4];
/// expected_counts(&[10, 20, 30, 40], 2, 2, &mut out).unwrap();
/// assert_eq!(out, [12.0, 18.0, 28.0, 42.0]);
/// ```
///
/// # See also
/// [`chi_square_independence`]; reading: [chi-squared test](https://en.wikipedia.org/wiki/Chi-squared_test).
///
/// # References
///
/// Method: `docs/methods/categorical.md#expected_counts`.
pub fn expected_counts<T: Float>(
    table: &[u64],
    rows: usize,
    cols: usize,
    out: &mut [T],
) -> Result<(), Error> {
    let n = check_table::<T>(table, rows, cols)?;
    if out.len() < table.len() {
        return Err(invalid("out", "must hold rows * cols values"));
    }
    let cells = Cells {
        table,
        rows,
        cols,
        n: u128::from(n),
    };
    let mut slots = out.iter_mut();
    cells.each::<T>(|_, e, _, _, _| {
        if let Some(slot) = slots.next() {
            *slot = e;
        }
    });
    Ok(())
}

fn check_gof<T: Float>(observed: &[u64], expected: &[T], params: usize) -> Result<(T, T), Error> {
    if observed.is_empty() || observed.len() != expected.len() {
        return Err(invalid(
            "expected",
            "must have the length of observed, above 0",
        ));
    }
    let k = observed.len();
    if params >= k || k - 1 - params < 1 {
        return Err(invalid(
            "estimated_parameters",
            "leaves fewer than 1 degree of freedom",
        ));
    }
    let df = count_of::<T>(k - 1 - params).ok_or_else(|| invalid("observed", "too long"))?;
    let (mut so, mut se, mut m) = (0.0_f64, 0.0_f64, T::INFINITY);
    for (&o, &e) in observed.iter().zip(expected) {
        if e.is_nan() || e <= T::ZERO || !e.is_finite() {
            return Err(invalid(
                "expected",
                "every value must be finite and above 0",
            ));
        }
        float_of::<T>(o)?;
        so += u64_f64(o);
        se += e.to_f64();
        m = m.min(e);
    }
    if !ratio_ok(so, se) {
        return Err(invalid(
            "expected",
            "must have the sum of observed within 1e-8",
        ));
    }
    Ok((df, m))
}

/// Tests whether counts in classes match expected counts. Use it to test a model for class shares.
/// `df = k - 1 - estimated_parameters`.
///
/// # Errors
///
/// `InvalidInput` for an expected value that is not above 0 or not finite, different
/// lengths, sums of observed and expected that differ by more than 1e-8 relative, or
/// `df < 1`.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::categorical::chi_square_gof;
/// let r = chi_square_gof::<f64>(&[6, 4], &[5.0, 5.0], 0).unwrap();
/// assert!((r.statistic - 0.4).abs() < 1e-12);
/// ```
///
/// # See also
/// [`chi_square_gof_uniform`] and [`g_test_gof`]; reading: [chi-squared test](https://en.wikipedia.org/wiki/Chi-squared_test).
///
/// # References
///
/// Method: `docs/methods/categorical.md#chi_square_gof`.
pub fn chi_square_gof<T: Float>(
    observed: &[u64],
    expected: &[T],
    estimated_parameters: usize,
) -> Result<CategoricalTest<T>, Error> {
    let (df, min_expected) = check_gof(observed, expected, estimated_parameters)?;
    let mut sum = Sum::new();
    for (&o, &e) in observed.iter().zip(expected) {
        let d = float_of::<T>(o)? - e;
        sum.add(d * d / e);
    }
    let statistic = sum.value();
    if !statistic.is_finite() {
        return Err(no_value("the statistic is not a finite value of the type"));
    }
    Ok(CategoricalTest {
        statistic,
        df,
        p_value: chi_square_sf(statistic, df),
        min_expected,
    })
}

/// Tests whether counts in classes are equal. Use it for equal shares, for example the faces of a die.
///
/// # Errors
///
/// `InvalidInput` for fewer than 2 classes or a total of 0.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::categorical::chi_square_gof_uniform;
/// let r = chi_square_gof_uniform::<f64>(&[6, 4]).unwrap();
/// assert_eq!(r.min_expected, 5.0);
/// ```
///
/// # See also
/// [`chi_square_gof`]; reading: [chi-squared test](https://en.wikipedia.org/wiki/Chi-squared_test).
///
/// # References
///
/// Method: `docs/methods/categorical.md#chi_square_gof_uniform`.
pub fn chi_square_gof_uniform<T: Float>(observed: &[u64]) -> Result<CategoricalTest<T>, Error> {
    let (n, e) = uniform_expected::<T>(observed)?;
    let _ = n;
    let mut sum = Sum::new();
    for &o in observed {
        let d = float_of::<T>(o)? - e;
        sum.add(d * d / e);
    }
    let df = count_of::<T>(observed.len() - 1).ok_or_else(|| invalid("observed", "too long"))?;
    let statistic = sum.value();
    if !statistic.is_finite() {
        return Err(no_value("the statistic is not a finite value of the type"));
    }
    Ok(CategoricalTest {
        statistic,
        df,
        p_value: chi_square_sf(statistic, df),
        min_expected: e,
    })
}

fn uniform_expected<T: Float>(observed: &[u64]) -> Result<(T, T), Error> {
    if observed.len() < 2 {
        return Err(invalid("observed", "needs at least 2 classes"));
    }
    let mut n = 0_u64;
    for &o in observed {
        n = n
            .checked_add(o)
            .ok_or_else(|| invalid("observed", "total overflows"))?;
    }
    let nt = float_of::<T>(n)?;
    if n == 0 {
        return Err(invalid("observed", "total is 0"));
    }
    let k = count_of::<T>(observed.len()).ok_or_else(|| invalid("observed", "too long"))?;
    Ok((nt, nt / k))
}

/// Tests whether counts in classes match expected counts, with the likelihood-ratio statistic. Use it when you prefer G to chi-square.
/// `O = 0` is 0; `df = k - 1 - estimated_parameters`.
///
/// # Errors
///
/// The errors of [`chi_square_gof`].
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::categorical::g_test_gof;
/// let r = g_test_gof::<f64>(&[5, 5], &[5.0, 5.0], 0).unwrap();
/// assert_eq!(r.statistic, 0.0);
/// ```
///
/// # See also
/// [`chi_square_gof`]; reading: [G-test](https://en.wikipedia.org/wiki/G-test).
///
/// # References
///
/// Method: `docs/methods/categorical.md#g_test_gof`.
pub fn g_test_gof<T: Float>(
    observed: &[u64],
    expected: &[T],
    estimated_parameters: usize,
) -> Result<CategoricalTest<T>, Error> {
    let (df, min_expected) = check_gof(observed, expected, estimated_parameters)?;
    let mut sum = Sum::new();
    for (&o, &e) in observed.iter().zip(expected) {
        let ot = float_of::<T>(o)?;
        // The sum of (O - E) is added back: it is 0 when the sums agree exactly.
        sum.add(g_term(ot, e, ot - e) + (ot - e));
    }
    let statistic = T::TWO * sum.value();
    if !statistic.is_finite() {
        return Err(no_value("the statistic is not a finite value of the type"));
    }
    Ok(CategoricalTest {
        statistic,
        df,
        p_value: chi_square_sf(statistic, df),
        min_expected,
    })
}

/// Tests independence in a table of counts, with the likelihood-ratio statistic. Use it when you prefer G to chi-square.
/// [`chi_square_independence`]. Each term is `O ln(O / E) - (O - E)`: the total is the same
/// because the sums of `O` and `E` agree, and the terms do not cancel for a near-independent
/// table. A cell with `O = 0` gives `E`.
///
/// # Errors
///
/// The errors of [`chi_square_independence`] (without `yates`).
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::categorical::g_test_independence;
/// let r = g_test_independence::<f64>(&[10, 20, 30, 40], 2, 2).unwrap();
/// assert!(r.statistic > 0.0 && r.p_value < 1.0);
/// ```
///
/// # See also
/// [`chi_square_independence`]; reading: [G-test](https://en.wikipedia.org/wiki/G-test).
///
/// # References
///
/// Method: `docs/methods/categorical.md#g_test_independence`.
pub fn g_test_independence<T: Float>(
    table: &[u64],
    rows: usize,
    cols: usize,
) -> Result<CategoricalTest<T>, Error> {
    let n = check_table::<T>(table, rows, cols)?;
    let df = independence_df::<T>(rows, cols)?;
    let cells = Cells {
        table,
        rows,
        cols,
        n: u128::from(n),
    };
    let mut sum = Sum::new();
    cells.each::<T>(|o, e, d, _, nt| sum.add(g_term(o, e, d / nt)));
    let statistic = T::TWO * sum.value();
    Ok(CategoricalTest {
        statistic,
        df,
        p_value: chi_square_sf(statistic, df),
        min_expected: min_expected::<T>(&cells),
    })
}

/// Measures the strength of association in a table of counts, from 0 to 1. Use it to compare tables of different sizes.
///
/// # Errors
///
/// The errors of [`chi_square_independence`] (without `yates`).
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::categorical::cramers_v;
/// assert!((cramers_v::<f64>(&[10, 0, 0, 10], 2, 2).unwrap() - 1.0).abs() < 1e-15);
/// ```
///
/// # See also
/// [`chi_square_independence`] and [`phi_coefficient`]; reading: [Cramer's V](https://en.wikipedia.org/wiki/Cram%C3%A9r%27s_V).
///
/// # References
///
/// Method: `docs/methods/categorical.md#cramers_v`.
pub fn cramers_v<T: Float>(table: &[u64], rows: usize, cols: usize) -> Result<T, Error> {
    let r = chi_square_independence::<T>(table, rows, cols, false)?;
    let n = float_of::<T>(table.iter().sum())?;
    let m = count_of::<T>(rows.min(cols) - 1).ok_or_else(|| invalid("table", "too large"))?;
    Ok((r.statistic / (n * m)).sqrt().min(T::ONE))
}

/// Measures the association of two yes/no variables, from -1 to 1. Use it for a 2 x 2 table of counts.
/// `(a d - b c) / sqrt((a + b)(c + d)(a + c)(b + d))`, in `[-1, 1]`.
///
/// # Errors
///
/// `NoValue` when a margin is 0; `InvalidInput "table"` when a count is too large.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::categorical::phi_coefficient;
/// assert_eq!(phi_coefficient::<f64>(5, 0, 0, 5).unwrap(), 1.0);
/// ```
///
/// # See also
/// [`cramers_v`]; reading: [phi coefficient](https://en.wikipedia.org/wiki/Phi_coefficient).
///
/// # References
///
/// Method: `docs/methods/categorical.md#phi_coefficient`.
pub fn phi_coefficient<T: Float>(a: u64, b: u64, c: u64, d: u64) -> Result<T, Error> {
    let (a, b, c, d) = (u128::from(a), u128::from(b), u128::from(c), u128::from(d));
    let margins = [(a + b), (c + d), (a + c), (b + d)];
    if margins.contains(&0) {
        return Err(no_value("a margin of the table is 0"));
    }
    let top = i128::try_from(a * d).map_err(|_| invalid("table", "too large"))?
        - i128::try_from(b * c).map_err(|_| invalid("table", "too large"))?;
    let den = match (
        margins[0].checked_mul(margins[1]),
        margins[2].checked_mul(margins[3]),
    ) {
        (Some(p), Some(q)) => to_t::<T>(p).sqrt() * to_t::<T>(q).sqrt(),
        _ => margins
            .iter()
            .fold(T::ONE, |acc, &m| acc * to_t::<T>(m).sqrt()),
    };
    Ok((signed_to_t::<T>(top) / den).max(-T::ONE).min(T::ONE))
}

const LIMBS: usize = 17;

fn big_one() -> [u64; LIMBS] {
    let mut x = [0_u64; LIMBS];
    if let Some(l) = x.first_mut() {
        *l = 1;
    }
    x
}

fn big_mul_small(x: &mut [u64; LIMBS], m: u64) {
    let mut carry = 0_u128;
    for l in x.iter_mut() {
        let v = u128::from(*l) * u128::from(m) + carry;
        *l = u64::try_from(v & u128::from(u64::MAX)).unwrap_or(0);
        carry = v >> 64;
    }
}

fn big_div_small(x: &mut [u64; LIMBS], m: u64) {
    let mut rem = 0_u128;
    for l in x.iter_mut().rev() {
        let v = (rem << 64) | u128::from(*l);
        *l = u64::try_from(v / u128::from(m)).unwrap_or(0);
        rem = v % u128::from(m);
    }
}

fn big_add(x: &mut [u64; LIMBS], y: &[u64; LIMBS]) {
    let mut carry = false;
    for (a, &b) in x.iter_mut().zip(y) {
        let (s1, c1) = a.overflowing_add(b);
        let (s2, c2) = s1.overflowing_add(u64::from(carry));
        *a = s2;
        carry = c1 || c2;
    }
}

/// `sum_{k <= m} C(n, k) / 2^n` for `n <= 1000`, with exact integers; the one conversion to
/// a float is the last step.
fn binomial_half_cdf_exact<T: Float>(n: u64, m: u64) -> T {
    let mut term = big_one();
    let mut total = term;
    for k in 0..m {
        big_mul_small(&mut term, n - k);
        big_div_small(&mut term, k + 1);
        big_add(&mut total, &term);
    }
    let mut top = total.iter().enumerate().rev().skip_while(|&(_, &l)| l == 0);
    let (h, hi) = top.next().map_or((0, 0), |(h, &l)| (h, l));
    let lo = top.next().map_or(0, |(_, &l)| l);
    let (mant, shift) = if h == 0 {
        (u128::from(hi), 0_i32)
    } else {
        (
            (u128::from(hi) << 64) | u128::from(lo),
            64 * (i32::try_from(h).unwrap_or(0) - 1),
        )
    };
    let v = u128_f64(mant);
    T::from_f64(libm::ldexp(v, shift - i32::try_from(n).unwrap_or(0)))
}

/// Tests paired yes/no data for a change in one direction. Use it for before-and-after counts on the same subjects.
///
/// Not exact: statistic `(b - c)^2 / (b + c)`, 1 df, p from the chi-square tail.
/// Exact: statistic `min(b, c)`, two-sided binomial `p = min(1, 2 P(X <= min(b, c)))` with
/// `X ~ Binomial(b + c, 1/2)`; summed in exact integers for `b + c <= 1000`, and by the
/// regularised incomplete beta function `I_(1/2)(n - m, m + 1)` beyond.
///
/// # Errors
///
/// `InvalidInput "b"` when `b + c = 0`, or when the total is too large for the type.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::categorical::mcnemar;
/// let r = mcnemar::<f64>(0, 3, true).unwrap();
/// assert_eq!(r.p_value, 0.25);
/// ```
///
/// # See also
/// [`crate::fisher_exact()`]; reading: [McNemar's test](https://en.wikipedia.org/wiki/McNemar%27s_test).
///
/// # References
///
/// Method: `docs/methods/categorical.md#mcnemar`.
pub fn mcnemar<T: Float>(b: u64, c: u64, exact: bool) -> Result<TestResult<T>, Error> {
    let n = b
        .checked_add(c)
        .ok_or_else(|| invalid("b", "b + c overflows"))?;
    if n == 0 {
        return Err(invalid("b", "b + c must be above 0"));
    }
    let nt = float_of::<T>(n)?;
    let m = b.min(c);
    if !exact {
        let d = float_of::<T>(b.max(c))? - float_of::<T>(m)?;
        let statistic = d * d / nt;
        return Ok(TestResult {
            statistic,
            p_value: chi_square_sf(statistic, T::ONE),
        });
    }
    let tail: T = if n <= 1000 {
        binomial_half_cdf_exact::<T>(n, m)
    } else if 2 * m >= n {
        T::ONE
    } else {
        let (a, bb) = (nt - float_of::<T>(m)?, float_of::<T>(m)? + T::ONE);
        inc_beta(a, bb, T::HALF, T::HALF)
    };
    Ok(TestResult {
        statistic: float_of::<T>(m)?,
        p_value: (T::TWO * tail).min(T::ONE),
    })
}

#[rustfmt::skip]
#[path = "generated/categorical.rs"]
mod forms;
pub use forms::*;

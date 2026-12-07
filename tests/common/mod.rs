//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/values.tsv` (f64) or
//! `values_f32.tsv` (f32). The rules of the routes O and X are written in the header of each
//! fixture file and in the doc of [`replay`]. The helper collects every failed check and
//! panics at the end with the text `failed rows` and the list. `tests/replay_guard.rs` proves
//! that the helper rejects wrong results.
//!
//! A function under test is given as a closure `|x, y, a|`: `x` and `y` are the first and
//! the second slice of the row (samples of `tests/fixtures/samples.tsv`; empty when the row
//! has fewer slices; a function that sorts in place copies `x` first, for example
//! `&mut x.to_vec()`), and `a` is an array `[T; 5]` with the numeric arguments `a1` .. `a5`
//! of the row in the order of the signature after the slices (an argument that is `-` in the
//! row is NaN; a constant index into the array needs no slice check). An option argument is
//! a code: convert it with [`quantile_type`], [`bias`], [`tie`], [`alternative`],
//! [`method`], [`zero`], [`flag`] or [`count`]. The closure returns an [`Out`]:
//! `Out::Value` for a number, `Out::Values` for the slice that `sort_values` or `rank`
//! writes, `Out::from` of a `TestResult`; [`replay`] takes the field that the column
//! `variant` names. Examples:
//! `|x, _, a| quantile(&mut x.to_vec(), a[0], common::quantile_type(a[1])).map(Out::Value)`,
//! `|x, y, _| pearson(x, y).map(Out::Value)`.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use ricemath_stats::{
    Alternative, Bias, Error, Float, Method, QuantileType, TestResult, TieMethod, ZeroMethod,
};

/// What a function under test returns: a number, a slice of numbers or a test result.
#[derive(Clone, Debug)]
pub(crate) enum Out<T> {
    /// A number; the row field is `-`.
    Value(T),
    /// A slice of numbers; the row field is the index from 0.
    Values(Vec<T>),
    /// A test result; the row field is `statistic` or `p_value`.
    Test(TestResult<T>),
}

impl<T> From<TestResult<T>> for Out<T> {
    fn from(r: TestResult<T>) -> Self {
        Self::Test(r)
    }
}

impl<T> From<Vec<T>> for Out<T> {
    fn from(v: Vec<T>) -> Self {
        Self::Values(v)
    }
}

impl<T: Float> Out<T> {
    /// The value of the field `field`, or `None` when it does not fit.
    fn field(&self, field: &str) -> Option<f64> {
        let v = match (self, field) {
            (Self::Value(v), "-") => *v,
            (Self::Test(r), "statistic") => r.statistic,
            (Self::Test(r), "p_value") => r.p_value,
            (Self::Values(v), f) => v.get(f.parse::<usize>().ok()?).copied()?,
            _ => return None,
        };
        Some(v.to_f64())
    }
}

/// One fixture row.
#[derive(Clone, Debug)]
pub(crate) struct Row {
    /// The function name.
    pub(crate) function: String,
    /// The column `variant`.
    pub(crate) variant: String,
    /// The sample names of the slices (`empty` is the empty slice).
    pub(crate) samples: Vec<String>,
    /// The field of the result (`-` for a number).
    pub(crate) field: String,
    /// The numeric arguments (`a1` .. `a5` that are not `-`).
    pub(crate) args: Vec<f64>,
    /// The column `error` (`-` for a value row).
    pub(crate) error: String,
    /// The oracle value (NaN for an error row).
    pub(crate) o: f64,
    /// The scale of the bound.
    pub(crate) scale: f64,
    /// The factor `k` of the bound.
    pub(crate) k: f64,
    /// The route X value, if there is one.
    pub(crate) x: Option<f64>,
}

/// A number field (`nan`, `inf`, `-inf` and shortest round-trip decimal text); NaN when the
/// text is not a number (every check with NaN fails).
fn num(field: &str) -> f64 {
    field.parse().unwrap_or(f64::NAN)
}

fn read(name: &str) -> String {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    let text = fs::read_to_string(&path).unwrap_or_default();
    assert!(!text.is_empty(), "{}: missing or empty", path.display());
    text
}

/// The samples of `tests/fixtures/samples.tsv`, by name, in the order of their index.
pub(crate) fn samples() -> HashMap<String, Vec<f64>> {
    let mut out: HashMap<String, Vec<f64>> = HashMap::new();
    for line in read("samples.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 3, "samples.tsv: bad row {line:?}");
        let (name, value) = (f.first().copied(), f.get(2).copied());
        out.entry(name.unwrap_or_default().to_string())
            .or_default()
            .push(num(value.unwrap_or_default()));
    }
    out
}

/// Every row of `values.tsv` (f64) or `values_f32.tsv` (f32).
pub(crate) fn load<T: Float>() -> Vec<Row> {
    let name = if T::MANTISSA_DIGITS == 53 {
        "values.tsv"
    } else {
        "values_f32.tsv"
    };
    let text = read(name);
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<&str> = lines.next().unwrap_or_default().split('\t').collect();
    assert_eq!(columns.len(), 13, "{name}: column line");
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 13, "{name}: bad row {l:?}");
            let at = |i: usize| f.get(i).copied().unwrap_or("-");
            let variant = at(1).to_string();
            let (names, field) = variant.split_once('/').unwrap_or(("-", "-"));
            Row {
                function: at(0).to_string(),
                samples: names
                    .split('+')
                    .filter(|s| *s != "-")
                    .map(str::to_string)
                    .collect(),
                field: field.to_string(),
                variant: variant.clone(),
                args: (2..7)
                    .filter(|&i| at(i) != "-")
                    .map(|i| num(at(i)))
                    .collect(),
                error: at(7).to_string(),
                o: num(at(8)),
                scale: num(at(10)),
                k: num(at(11)),
                x: (at(12) != "-").then(|| num(at(12))),
            }
        })
        .collect()
}

/// The code of an option argument (a small whole number).
fn code<T: Float>(a: T) -> u32 {
    let c = format!("{}", a.to_f64()).parse().unwrap_or(u32::MAX);
    assert!(c < 100, "not an option code: {a}");
    c
}

/// Code 1 .. 9: the quantile type of Hyndman and Fan.
pub(crate) fn quantile_type<T: Float>(a: T) -> QuantileType {
    let t = QuantileType::from_number(code(a));
    assert!(t.is_some(), "quantile type code {a}");
    t.unwrap_or(QuantileType::Type7)
}

/// Code 0: `Bias::Biased`, 1: `Bias::Corrected`.
pub(crate) fn bias<T: Float>(a: T) -> Bias {
    match code(a) {
        0 => Bias::Biased,
        _ => Bias::Corrected,
    }
}

/// Code 0 .. 4: `Average`, `Min`, `Max`, `Dense`, `Ordinal`.
pub(crate) fn tie<T: Float>(a: T) -> TieMethod {
    match code(a) {
        0 => TieMethod::Average,
        1 => TieMethod::Min,
        2 => TieMethod::Max,
        3 => TieMethod::Dense,
        _ => TieMethod::Ordinal,
    }
}

/// Code 0: `TwoSided`, 1: `Less`, 2: `Greater`.
pub(crate) fn alternative<T: Float>(a: T) -> Alternative {
    match code(a) {
        0 => Alternative::TwoSided,
        1 => Alternative::Less,
        _ => Alternative::Greater,
    }
}

/// Code 0: `Method::Exact`, 1: `Method::Asymptotic`.
pub(crate) fn method<T: Float>(a: T) -> Method {
    match code(a) {
        0 => Method::Exact,
        _ => Method::Asymptotic,
    }
}

/// Code 0: `Wilcox`, 1: `Pratt`, 2: `Zsplit`.
pub(crate) fn zero<T: Float>(a: T) -> ZeroMethod {
    match code(a) {
        0 => ZeroMethod::Wilcox,
        1 => ZeroMethod::Pratt,
        _ => ZeroMethod::Zsplit,
    }
}

/// Code 0: `false`, 1: `true` (the continuity correction).
pub(crate) fn flag<T: Float>(a: T) -> bool {
    code(a) == 1
}

/// A count of a contingency table (a whole number written in the row).
pub(crate) fn count<T: Float>(a: T) -> u64 {
    let c = format!("{}", a.to_f64()).parse().unwrap_or(u64::MAX);
    assert!(c != u64::MAX, "not a count: {a}");
    c
}

/// The code helpers on their codes (each test file uses only some of them).
fn codes_check<T: Float>() {
    let c = |v: f64| T::from_f64(v);
    assert_eq!(quantile_type(c(9.0)), QuantileType::Type9);
    assert_eq!(bias(c(1.0)), Bias::Corrected);
    assert_eq!(tie(c(3.0)), TieMethod::Dense);
    assert_eq!(alternative(c(2.0)), Alternative::Greater);
    assert_eq!(method(c(0.0)), Method::Exact);
    assert_eq!(zero(c(1.0)), ZeroMethod::Pratt);
    assert!(flag(c(1.0)) && !flag(c(0.0)));
    assert_eq!(count(c(16_777_215.0)), 16_777_215);
}

/// `err <= bound` (false for NaN): the form of every bound check of the helper.
fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

fn error_ok<V>(want: &str, got: &Result<V, Error>) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(name) => matches!(got, Err(Error::InvalidInput { name: n, .. }) if *n == name),
        None => matches!(got, Err(Error::NoValue { .. })),
    }
}

/// Checks one value row: returns the failure text, if any. `worst` gets the error in units
/// of `eps * scale`; `x_rows` counts the route X checks.
fn check_value<T: Float>(
    r: &Row,
    got: &Result<Out<T>, Error>,
    worst: &mut f64,
    x_rows: &mut usize,
) -> Option<String> {
    let y = match got.as_ref().map(|out| out.field(&r.field)) {
        Ok(Some(y)) => y,
        Ok(None) => return Some(format!("the result has no field {:?}", r.field)),
        Err(e) => return Some(format!("expected {:e}, got the error {e:?}", r.o)),
    };
    let unit = T::EPSILON.to_f64() * r.scale;
    let bound = r.k * unit;
    let err = (y - r.o).abs();
    if unit > 0.0 {
        *worst = worst.max(err / unit);
    }
    if !within(err, bound) {
        return Some(format!(
            "route O: got {y:e}, oracle {:e}, error {err:e}, bound {bound:e}",
            r.o
        ));
    }
    if let Some(x) = r.x {
        *x_rows += 1;
        if !within((y - x).abs(), bound + (x - r.o).abs()) {
            return Some(format!("route X: got {y:e}, reference {x:e}"));
        }
    }
    None
}

/// Replays every row of `function` through `f(x, y, args)` and returns
/// `(rows, error rows)`.
///
/// - Column `error`: `NoValue` must give `Error::NoValue`; `InvalidInput:<name>` must give
///   `Error::InvalidInput` with that name.
/// - Route O, other rows: `|y - o| <= k * eps * scale` (a row with scale 0 must give
///   exactly `o`); `y` is the field of the column `variant`.
/// - Route X: `|y - x| <= k * eps * scale + |x - o|` where the row has an `x`.
pub(crate) fn replay<T: Float, F: Fn(&[T], &[T], [T; 5]) -> Result<Out<T>, Error>>(
    function: &str,
    f: F,
) -> (usize, usize) {
    // The field rule of a plain number and the codes (the self-check of the helper).
    assert_eq!(Out::Value(T::HALF).field("-"), Some(0.5));
    assert_eq!(Out::Value(T::HALF).field("p_value"), None);
    codes_check::<T>();
    let samples = samples();
    let slice = |name: Option<&String>| -> Vec<T> {
        name.and_then(|n| samples.get(n))
            .map(|d| d.iter().map(|&v| T::from_f64(v)).collect())
            .unwrap_or_default()
    };
    let (mut rows, mut error_rows, mut x_rows, mut worst) = (0, 0, 0, 0.0_f64);
    let mut failures = Vec::new();
    for r in load::<T>().iter().filter(|r| r.function == function) {
        rows += 1;
        for name in &r.samples {
            assert!(
                name == "empty" || samples.contains_key(name),
                "{function}: unknown sample {name}"
            );
        }
        let (x, y) = (slice(r.samples.first()), slice(r.samples.get(1)));
        let mut args = [T::NAN; 5];
        for (slot, &v) in args.iter_mut().zip(&r.args) {
            *slot = T::from_f64(v);
        }
        let got = f(&x, &y, args);
        let at = format!("{function} variant={} args={:?}", r.variant, r.args);
        if r.error == "-" {
            if let Some(why) = check_value(r, &got, &mut worst, &mut x_rows) {
                failures.push(format!("{at}: {why}"));
            }
        } else {
            error_rows += 1;
            if !error_ok(&r.error, &got) {
                failures.push(format!(
                    "{at}: expected {}, got {:?}",
                    r.error,
                    got.map(|_| ())
                ));
            }
        }
    }
    assert!(rows > 0, "no rows of {function}");
    assert!(x_rows <= rows && !worst.is_nan());
    assert!(
        failures.is_empty(),
        "{function}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    (rows, error_rows)
}

/// Replays every row of `function` in `tests/fixtures/buffers.tsv` (the buffer length rows of
/// `tools/oracle/gen_buffers.py`) through `f(x, y, buffer, length)` and returns
/// `(rows, error rows)`.
///
/// `x` and `y` are the samples of the row as `T` (`y` empty for one slice); `buffer` names
/// the buffer (`scratch`, `order` or `out`) that has `length` elements; the closure gives
/// every other buffer of the call its needed length. Column `error`: `-` must give `Ok`,
/// `InvalidInput:<name>` must give `Error::InvalidInput` with that name.
pub(crate) fn replay_buffers<T, F>(function: &str, f: F) -> (usize, usize)
where
    T: Float,
    F: Fn(&[T], &[T], &str, usize) -> Result<(), Error>,
{
    let samples = samples();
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
    let text = read("buffers.tsv");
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
                at(5).starts_with("InvalidInput:") && error_ok(at(5), &got),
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

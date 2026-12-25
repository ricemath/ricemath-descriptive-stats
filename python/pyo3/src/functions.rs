//! Every public function of the ctypes package, grouped by the source module of the crate, with
//! the same names and parameter names and an f64 form and an `_f32` form. Slice inputs come
//! through the buffer protocol (one-dimensional buffers of the item type) or else element by
//! element, as the ctypes layer copies them. The math runs with the GIL released.

use pyo3::buffer::{Element, PyBuffer};
use pyo3::conversion::FromPyObjectOwned;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyInt, PyList};
use ricemath_descriptive_stats::{
    Alternative, Bias, Error, Float, Method, QuantileType, TestResult, TieMethod, Variances,
    ZeroMethod, correlation as co, fisher as fi, location as lo, mann_whitney as mw, moments as mo,
    order as od, quantile as qu, ratio as ra, scale as sc, wilcoxon as wi,
};

use crate::raise;

/// The result of a Python function.
type Out = PyResult<Py<PyAny>>;
/// A module reference.
type Module<'a, 'py> = &'a Bound<'py, PyModule>;
/// An argument reference.
type Arg<'a, 'py> = &'a Bound<'py, PyAny>;
/// The C parameter names of a function, in order.
type Params = &'static [&'static str];

/// A two-sample function with scratch.
type PairScratchFn<T> = fn(&[T], &[T], &mut [T]) -> Result<T, Error>;

/// The float types of the two forms.
trait Num: Float + Element + Copy + Send + Into<f64> + for<'py> FromPyObjectOwned<'py> {}
impl Num for f64 {}
impl Num for f32 {}

/// The alternatives in code order.
const ALTERNATIVES: [Alternative; 3] = [
    Alternative::TwoSided,
    Alternative::Less,
    Alternative::Greater,
];
/// The methods in code order.
const METHODS: [Method; 2] = [Method::Exact, Method::Asymptotic];
/// The quantile kinds in code order.
const KINDS: [QuantileType; 9] = [
    QuantileType::Type1,
    QuantileType::Type2,
    QuantileType::Type3,
    QuantileType::Type4,
    QuantileType::Type5,
    QuantileType::Type6,
    QuantileType::Type7,
    QuantileType::Type8,
    QuantileType::Type9,
];
/// The reason of an invalid option code.
const NOT_A_CODE: &str = "is not a valid code";

/// Copies a slice input: a one-dimensional buffer of the item type directly, else each element.
fn vals<T: Num>(obj: Arg<'_, '_>) -> PyResult<Vec<T>> {
    if let Ok(buffer) = PyBuffer::<T>::get(obj) {
        if buffer.dimensions() == 1 {
            return buffer.to_vec(obj.py());
        }
    }
    let mut out = Vec::with_capacity(obj.len()?);
    for item in obj.try_iter()? {
        out.push(item?.extract::<T>().map_err(Into::<PyErr>::into)?);
    }
    Ok(out)
}

/// Copies an index buffer (the `order` of `rank`).
fn indices(obj: Arg<'_, '_>) -> PyResult<Vec<usize>> {
    let mut out = Vec::with_capacity(obj.len()?);
    for item in obj.try_iter()? {
        out.push(item?.extract::<usize>()?);
    }
    Ok(out)
}

/// Copies a 2 by 2 table of `uint64` counts, with the check of the ctypes layer.
fn table(obj: Arg<'_, '_>) -> PyResult<[[u64; 2]; 2]> {
    let mut cells = Vec::with_capacity(4);
    for row in obj.try_iter()? {
        for cell in row?.try_iter()? {
            cells.push(cell?);
        }
    }
    let counts: Option<Vec<u64>> = cells
        .iter()
        .map(|c| {
            c.is_instance_of::<PyInt>()
                .then(|| c.extract::<u64>().ok())
                .flatten()
        })
        .collect();
    match counts.as_deref() {
        Some(&[a, b, c, d]) => Ok([[a, b], [c, d]]),
        _ => Err(pyo3::exceptions::PyValueError::new_err(
            "table must contain four uint64 counts in two rows",
        )),
    }
}

/// A scalar input of the float type.
fn scalar<T: Num>(obj: Arg<'_, '_>) -> PyResult<T> {
    obj.extract::<T>().map_err(Into::into)
}

/// The option of a zero-based code.
fn code<E: Copy>(
    m: Module<'_, '_>,
    obj: Arg<'_, '_>,
    all: &[E],
    (name, reason): (&'static str, &'static str),
    params: Params,
) -> PyResult<E> {
    let v: i64 = obj.extract()?;
    usize::try_from(v)
        .ok()
        .and_then(|i| all.get(i))
        .copied()
        .ok_or_else(|| raise(m, &Error::InvalidInput { name, reason }, params))
}

/// The alternative of a code.
fn alternative(m: Module<'_, '_>, obj: Arg<'_, '_>, params: Params) -> PyResult<Alternative> {
    code(m, obj, &ALTERNATIVES, ("alternative", NOT_A_CODE), params)
}

/// Maps a core result to a value or the exception of the ctypes layer.
fn done<V>(m: Module<'_, '_>, result: Result<V, Error>, params: Params) -> PyResult<V> {
    result.map_err(|e| raise(m, &e, params))
}

/// A Python float.
fn float<T: Num>(m: Module<'_, '_>, result: Result<T, Error>, params: Params) -> Out {
    let v: f64 = done(m, result, params)?.into();
    Ok(v.into_pyobject(m.py())?.into_any().unbind())
}

/// A `TestResult` of the module.
fn test<T: Num>(m: Module<'_, '_>, result: Result<TestResult<T>, Error>, params: Params) -> Out {
    let r = done(m, result, params)?;
    let (s, p): (f64, f64) = (r.statistic.into(), r.p_value.into());
    Ok(m.getattr("TestResult")?.call1((s, p))?.unbind())
}

/// A Python list of floats.
fn list<T: Num>(m: Module<'_, '_>, values: Vec<T>) -> Out {
    let values = values.into_iter().map(Into::<f64>::into);
    Ok(PyList::new(m.py(), values)?.into_any().unbind())
}

/// One sample.
fn one<T: Num>(
    m: Module<'_, '_>,
    d: Arg<'_, '_>,
    f: fn(&[T]) -> Result<T, Error>,
    params: Params,
) -> Out {
    let d = vals::<T>(d)?;
    let r = m.py().detach(move || f(&d));
    float(m, r, params)
}

/// Two samples.
fn pair<T: Num>(
    m: Module<'_, '_>,
    (x, y): (Arg<'_, '_>, Arg<'_, '_>),
    f: fn(&[T], &[T]) -> Result<T, Error>,
    params: Params,
) -> Out {
    let (x, y) = (vals::<T>(x)?, vals::<T>(y)?);
    let r = m.py().detach(move || f(&x, &y));
    float(m, r, params)
}

/// Two samples and a scratch buffer.
fn pair_scratch<T: Num>(
    m: Module<'_, '_>,
    (x, y, s): (Arg<'_, '_>, Arg<'_, '_>, Arg<'_, '_>),
    f: PairScratchFn<T>,
    params: Params,
) -> Out {
    let (x, y, mut s) = (vals::<T>(x)?, vals::<T>(y)?, vals::<T>(s)?);
    let r = m.py().detach(move || f(&x, &y, &mut s));
    float(m, r, params)
}

/// One sample and a bias code.
fn biased<T: Num>(
    m: Module<'_, '_>,
    (d, bias): (Arg<'_, '_>, Arg<'_, '_>),
    f: fn(&[T], Bias) -> Result<T, Error>,
    params: Params,
) -> Out {
    let d = vals::<T>(d)?;
    let bias = code(
        m,
        bias,
        &[Bias::Biased, Bias::Corrected],
        ("bias", NOT_A_CODE),
        params,
    )?;
    let r = m.py().detach(move || f(&d, bias));
    float(m, r, params)
}

/// One sample and a scratch buffer; the function may reorder the sample copy.
fn edit_scratch<T: Num>(
    m: Module<'_, '_>,
    (d, s): (Arg<'_, '_>, Arg<'_, '_>),
    f: fn(&mut [T], &mut [T]) -> Result<T, Error>,
    params: Params,
) -> Out {
    let (mut d, mut s) = (vals::<T>(d)?, vals::<T>(s)?);
    let r = m.py().detach(move || f(&mut d, &mut s));
    float(m, r, params)
}

/// One sample and a scratch buffer; the sample is not changed.
fn keep_scratch<T: Num>(
    m: Module<'_, '_>,
    (d, s): (Arg<'_, '_>, Arg<'_, '_>),
    f: fn(&[T], &mut [T]) -> Result<T, Error>,
    params: Params,
) -> Out {
    let (d, mut s) = (vals::<T>(d)?, vals::<T>(s)?);
    let r = m.py().detach(move || f(&d, &mut s));
    float(m, r, params)
}

/// One sample (reordered copy) and a proportion.
fn proportion_g<T: Num>(
    m: Module<'_, '_>,
    (d, p): (Arg<'_, '_>, Arg<'_, '_>),
    f: fn(&mut [T], T) -> Result<T, Error>,
    params: Params,
) -> Out {
    let (mut d, p) = (vals::<T>(d)?, scalar::<T>(p)?);
    let r = m.py().detach(move || f(&mut d, p));
    float(m, r, params)
}

// --- correlation ---

/// `pearson_test`: Pearson correlation and p-value.
fn pearson_test_g<T: Num>(
    m: Module<'_, '_>,
    x: Arg<'_, '_>,
    y: Arg<'_, '_>,
    a: Arg<'_, '_>,
) -> Out {
    const P: Params = &["x", "x_len", "y", "y_len", "alternative", "out"];
    let (x, y) = (vals::<T>(x)?, vals::<T>(y)?);
    let a = code(m, a, &ALTERNATIVES, ("alternative", "must be 0, 1 or 2"), P)?;
    let r = m.py().detach(move || co::pearson_test(&x, &y, a));
    test(m, r, P)
}

/// `spearman_test`: Spearman correlation and p-value.
fn spearman_test_g<T: Num>(
    m: Module<'_, '_>,
    (x, y): (Arg<'_, '_>, Arg<'_, '_>),
    a: Arg<'_, '_>,
    s: Arg<'_, '_>,
) -> Out {
    const P: Params = &[
        "x",
        "x_len",
        "y",
        "y_len",
        "alternative",
        "scratch",
        "scratch_len",
        "out",
    ];
    let (x, y, mut s) = (vals::<T>(x)?, vals::<T>(y)?, vals::<T>(s)?);
    let a = alternative(m, a, P)?;
    let r = m.py().detach(move || co::spearman_test(&x, &y, a, &mut s));
    test(m, r, P)
}

/// The parameters of a two-sample function.
const XY: Params = &["x", "x_len", "y", "y_len", "out"];
/// The parameters of a two-sample function with scratch.
const XYS: Params = &["x", "x_len", "y", "y_len", "scratch", "scratch_len", "out"];
/// The parameters of a weighted function.
const DW: Params = &["data", "data_len", "weights", "weights_len", "out"];
/// The parameters of a one-sample function with scratch.
const DS: Params = &["data", "data_len", "scratch", "scratch_len", "out"];

// --- fisher ---

/// `fisher_exact`: odds ratio and p-value of a 2 by 2 table.
fn fisher_exact_g<T: Num>(m: Module<'_, '_>, t: Arg<'_, '_>, a: Arg<'_, '_>) -> Out {
    const P: Params = &["table", "alternative", "out"];
    let t = table(t)?;
    let a = alternative(m, a, P)?;
    let r = m.py().detach(move || fi::fisher_exact::<T>(t, a));
    test(m, r, P)
}

/// `fisher_conditional_odds_ratio`: conditional odds ratio of a 2 by 2 table.
fn fisher_odds<T: Num>(m: Module<'_, '_>, t: Arg<'_, '_>) -> Out {
    const P: Params = &["table", "out"];
    let t = table(t)?;
    let r = m
        .py()
        .detach(move || fi::fisher_conditional_odds_ratio::<T>(t));
    float(m, r, P)
}

/// `fisher_odds_ratio_interval`: an `Interval` of the module.
fn fisher_interval<T: Num>(
    m: Module<'_, '_>,
    t: Arg<'_, '_>,
    c: Arg<'_, '_>,
    a: Arg<'_, '_>,
) -> Out {
    const P: Params = &["table", "confidence", "alternative", "out"];
    let (t, c) = (table(t)?, scalar::<T>(c)?);
    let a = alternative(m, a, P)?;
    let r = m
        .py()
        .detach(move || fi::fisher_odds_ratio_interval(t, c, a));
    let (lower, upper) = done(m, r, P)?;
    let (lower, upper): (f64, f64) = (lower.into(), upper.into());
    Ok(m.getattr("Interval")?.call1((lower, upper))?.unbind())
}

// --- ratio of means ---

/// The variance models in code order.
const VARIANCES: [Variances; 2] = [Variances::Pooled, Variances::Welch];

/// A `RatioResult` of the module: a limit that does not exist is `None`.
fn ratio_result<T: Num>(
    m: Module<'_, '_>,
    result: Result<ra::RatioResult<T>, Error>,
    params: Params,
) -> Out {
    let r = done(m, result, params)?;
    let g = |v: T| -> f64 { v.into() };
    let none: Option<f64> = None;
    let (kind, lower, upper, up_to, from) = match r.kind {
        ra::RatioKind::Bounded { lower, upper } => {
            ("bounded", Some(g(lower)), Some(g(upper)), none, none)
        }
        ra::RatioKind::Outside { up_to, from } => {
            ("outside", none, none, Some(g(up_to)), Some(g(from)))
        }
        ra::RatioKind::AtMost(v) => ("at_most", none, Some(g(v)), none, none),
        ra::RatioKind::AtLeast(v) => ("at_least", Some(g(v)), none, none, none),
        _ => ("unlimited", none, none, none, none),
    };
    let args = (
        g(r.ratio),
        g(r.df),
        g(r.t_quantile),
        kind,
        lower,
        upper,
        up_to,
        from,
    );
    Ok(m.getattr("RatioResult")?.call1(args)?.unbind())
}

/// `ratio_of_means`: Fieller limits of the ratio of two sample means.
fn ratio_raw<T: Num>(
    m: Module<'_, '_>,
    (x, y): (Arg<'_, '_>, Arg<'_, '_>),
    (v, c): (Arg<'_, '_>, Arg<'_, '_>),
) -> Out {
    const P: Params = &["x", "x_len", "y", "y_len", "variances", "confidence", "out"];
    let (x, y, c) = (vals::<T>(x)?, vals::<T>(y)?, scalar::<T>(c)?);
    let v = code(m, v, &VARIANCES, ("variances", NOT_A_CODE), P)?;
    let r = m.py().detach(move || ra::ratio_of_means(&x, &y, v, c));
    ratio_result(m, r, P)
}

/// The names of the arguments of `ratio_of_means_from_summary`, in order.
const SUMMARY: [&str; 8] = [
    "mean1",
    "sd1",
    "n1",
    "mean2",
    "sd2",
    "n2",
    "variances",
    "confidence",
];

/// Binds positional and keyword arguments to `SUMMARY` (the function has eight parameters).
fn bind<'py>(
    args: &Bound<'py, pyo3::types::PyTuple>,
    kwargs: Option<&Bound<'py, PyDict>>,
) -> PyResult<[Bound<'py, PyAny>; 8]> {
    use pyo3::exceptions::PyTypeError;
    let mut slots: Vec<Option<Bound<'py, PyAny>>> = vec![None; SUMMARY.len()];
    if args.len() > SUMMARY.len() {
        return Err(PyTypeError::new_err("too many positional arguments"));
    }
    for (slot, item) in slots.iter_mut().zip(args.iter()) {
        *slot = Some(item);
    }
    for (key, value) in kwargs
        .into_iter()
        .flat_map(pyo3::types::PyDictMethods::iter)
    {
        let key: String = key.extract()?;
        let at = SUMMARY.iter().position(|n| *n == key);
        match at.and_then(|i| slots.get_mut(i)) {
            Some(slot @ None) => *slot = Some(value),
            _ => return Err(PyTypeError::new_err(format!("bad argument '{key}'"))),
        }
    }
    slots
        .into_iter()
        .zip(SUMMARY)
        .map(|(v, n)| v.ok_or_else(|| PyTypeError::new_err(format!("missing argument '{n}'"))))
        .collect::<PyResult<Vec<_>>>()?
        .try_into()
        .map_err(|_| PyTypeError::new_err("wrong number of arguments"))
}

/// `ratio_of_means_from_summary`: the same from means, standard deviations and counts.
fn ratio_summary<T: Num>(
    m: Module<'_, '_>,
    args: &Bound<'_, pyo3::types::PyTuple>,
    kwargs: Option<&Bound<'_, PyDict>>,
) -> Out {
    const P: Params = &[
        "mean1",
        "sd1",
        "n1",
        "mean2",
        "sd2",
        "n2",
        "variances",
        "confidence",
        "out",
    ];
    let [m1, s1, n1, m2, s2, n2, v, c] = bind(args, kwargs)?;
    let (m1, s1, n1, m2, s2, n2, v, c) = (&m1, &s1, &n1, &m2, &s2, &n2, &v, &c);
    let (m1, s1, m2, s2) = (
        scalar::<T>(m1)?,
        scalar::<T>(s1)?,
        scalar::<T>(m2)?,
        scalar::<T>(s2)?,
    );
    let (n1, n2, c) = (
        n1.extract::<usize>()?,
        n2.extract::<usize>()?,
        scalar::<T>(c)?,
    );
    let v = code(m, v, &VARIANCES, ("variances", NOT_A_CODE), P)?;
    let r = m
        .py()
        .detach(move || ra::ratio_of_means_from_summary(m1, s1, n1, m2, s2, n2, v, c));
    ratio_result(m, r, P)
}

/// `ratio_of_means_paired`: the same for paired samples.
fn ratio_pair<T: Num>(
    m: Module<'_, '_>,
    (x, y): (Arg<'_, '_>, Arg<'_, '_>),
    c: Arg<'_, '_>,
) -> Out {
    const P: Params = &["x", "x_len", "y", "y_len", "confidence", "out"];
    let (x, y, c) = (vals::<T>(x)?, vals::<T>(y)?, scalar::<T>(c)?);
    let r = m.py().detach(move || ra::ratio_of_means_paired(&x, &y, c));
    ratio_result(m, r, P)
}

// --- mann_whitney ---

/// `mann_whitney`: U statistic and p-value.
fn mann_whitney_g<T: Num>(
    m: Module<'_, '_>,
    (x, y): (Arg<'_, '_>, Arg<'_, '_>),
    (a, me, c): (Arg<'_, '_>, Arg<'_, '_>, Arg<'_, '_>),
    s: Arg<'_, '_>,
) -> Out {
    const P: Params = &[
        "x",
        "x_len",
        "y",
        "y_len",
        "alternative",
        "method",
        "continuity",
        "scratch",
        "scratch_len",
        "out",
    ];
    let (x, y, mut s) = (vals::<T>(x)?, vals::<T>(y)?, vals::<T>(s)?);
    let a = alternative(m, a, P)?;
    let me = code(m, me, &METHODS, ("method", NOT_A_CODE), P)?;
    let c = code(m, c, &[false, true], ("continuity", NOT_A_CODE), P)?;
    let r = m
        .py()
        .detach(move || mw::mann_whitney(&x, &y, a, me, c, &mut s));
    test(m, r, P)
}

// --- order ---

/// `sort_values`: a new sorted list.
fn sort_values_g<T: Num>(m: Module<'_, '_>, d: Arg<'_, '_>) -> Out {
    const P: Params = &["data", "data_len"];
    let mut d = vals::<T>(d)?;
    let (r, d) = m.py().detach(move || (od::sort_values(&mut d), d));
    done(m, r, P)?;
    list(m, d)
}

/// `median`: the median of a copy.
fn median_g<T: Num>(m: Module<'_, '_>, d: Arg<'_, '_>) -> Out {
    const P: Params = &["data", "data_len", "out"];
    let mut d = vals::<T>(d)?;
    let r = m.py().detach(move || od::median(&mut d));
    float(m, r, P)
}

/// `rank`: the ranks, a new list of the length of `out`.
fn rank_g<T: Num>(
    m: Module<'_, '_>,
    d: Arg<'_, '_>,
    me: Arg<'_, '_>,
    o: Arg<'_, '_>,
    out: Arg<'_, '_>,
) -> Out {
    const P: Params = &[
        "data",
        "data_len",
        "method",
        "order",
        "order_len",
        "out_len",
        "out",
    ];
    let (d, mut o, mut out) = (vals::<T>(d)?, indices(o)?, vals::<T>(out)?);
    let ties = [
        TieMethod::Average,
        TieMethod::Min,
        TieMethod::Max,
        TieMethod::Dense,
        TieMethod::Ordinal,
    ];
    let me = code(m, me, &ties, ("method", NOT_A_CODE), P)?;
    let (r, out) = m
        .py()
        .detach(move || (od::rank(&d, me, &mut o, &mut out), out));
    done(m, r, P)?;
    list(m, out)
}

// --- quantile ---

/// `quantile` and `quantile_sorted`: the quantile of `p` of a kind code.
fn quantile_g<T: Num>(
    m: Module<'_, '_>,
    (d, p, k): (Arg<'_, '_>, Arg<'_, '_>, Arg<'_, '_>),
    sorted: bool,
) -> Out {
    const P: Params = &["data", "data_len", "p", "kind", "out"];
    const PS: Params = &["sorted", "sorted_len", "p", "kind", "out"];
    let params = if sorted { PS } else { P };
    let (mut d, p) = (vals::<T>(d)?, scalar::<T>(p)?);
    let k = code(m, k, &KINDS, ("kind", NOT_A_CODE), params)?;
    let r = m.py().detach(move || {
        if sorted {
            qu::quantile_sorted(&d, p, k)
        } else {
            qu::quantile(&mut d, p, k)
        }
    });
    float(m, r, params)
}

/// `iqr`: the interquartile range of a kind code.
fn iqr_g<T: Num>(m: Module<'_, '_>, d: Arg<'_, '_>, k: Arg<'_, '_>) -> Out {
    const P: Params = &["data", "data_len", "kind", "out"];
    let mut d = vals::<T>(d)?;
    let k = code(m, k, &KINDS, ("kind", NOT_A_CODE), P)?;
    let r = m.py().detach(move || qu::iqr(&mut d, k));
    float(m, r, P)
}

/// `weighted_quantile` and `weighted_quantile_sorted`.
fn weighted_quantile_g<T: Num>(
    m: Module<'_, '_>,
    (d, w, p): (Arg<'_, '_>, Arg<'_, '_>, Arg<'_, '_>),
    sorted: bool,
) -> Out {
    const P: Params = &["data", "data_len", "weights", "weights_len", "p", "out"];
    const PS: Params = &["sorted", "sorted_len", "weights", "weights_len", "p", "out"];
    let params = if sorted { PS } else { P };
    let (mut d, mut w, p) = (vals::<T>(d)?, vals::<T>(w)?, scalar::<T>(p)?);
    let r = m.py().detach(move || {
        if sorted {
            qu::weighted_quantile_sorted(&d, &w, p)
        } else {
            qu::weighted_quantile(&mut d, &mut w, p)
        }
    });
    float(m, r, params)
}

/// `weighted_median`.
fn weighted_median_g<T: Num>(m: Module<'_, '_>, d: Arg<'_, '_>, w: Arg<'_, '_>) -> Out {
    let (mut d, mut w) = (vals::<T>(d)?, vals::<T>(w)?);
    let r = m.py().detach(move || qu::weighted_median(&mut d, &mut w));
    float(m, r, DW)
}

// --- wilcoxon ---

/// `wilcoxon`: signed-rank statistic and p-value.
fn wilcoxon_g<T: Num>(
    m: Module<'_, '_>,
    d: Arg<'_, '_>,
    (z, a, me, c): (Arg<'_, '_>, Arg<'_, '_>, Arg<'_, '_>, Arg<'_, '_>),
    s: Arg<'_, '_>,
) -> Out {
    const P: Params = &[
        "data",
        "data_len",
        "zero",
        "alternative",
        "method",
        "continuity",
        "scratch",
        "scratch_len",
        "out",
    ];
    let (d, mut s) = (vals::<T>(d)?, vals::<T>(s)?);
    let zeros = [ZeroMethod::Wilcox, ZeroMethod::Pratt, ZeroMethod::Zsplit];
    let z = code(m, z, &zeros, ("zero", NOT_A_CODE), P)?;
    let a = alternative(m, a, P)?;
    let me = code(m, me, &METHODS, ("method", NOT_A_CODE), P)?;
    let c = code(m, c, &[false, true], ("continuity", NOT_A_CODE), P)?;
    let r = m.py().detach(move || wi::wilcoxon(&d, z, a, me, c, &mut s));
    test(m, r, P)
}

/// Defines the f64 and `_f32` Python functions of one ctypes function; `T` is the float type in
/// the body.
macro_rules! twins {
    ($name:ident, $name32:ident, $m:ident, ($($p:ident),*), $body:expr) => {
        #[doc = concat!("`", stringify!($name), "` in f64, as the ctypes package has it.")]
        #[pyfunction]
        #[pyo3(pass_module, signature = ($($p),*))]
        fn $name($m: &Bound<'_, PyModule>, $($p: &Bound<'_, PyAny>),*) -> Out {
            type T = f64;
            $body
        }
        #[doc = concat!("`", stringify!($name32), "` in f32, as the ctypes package has it.")]
        #[pyfunction]
        #[pyo3(pass_module, signature = ($($p),*))]
        fn $name32($m: &Bound<'_, PyModule>, $($p: &Bound<'_, PyAny>),*) -> Out {
            type T = f32;
            $body
        }
    };
}

/// The Python functions, one module of the crate after the other.
mod py {
    use super::{
        DS, DW, Out, XY, XYS, biased, co, edit_scratch, fisher_exact_g, fisher_interval,
        fisher_odds, iqr_g, keep_scratch, lo, mann_whitney_g, median_g, mo, one, pair,
        pair_scratch, pearson_test_g, proportion_g, quantile_g, rank_g, ratio_pair, ratio_raw,
        ratio_summary, sc, sort_values_g, spearman_test_g, weighted_median_g, weighted_quantile_g,
        wilcoxon_g,
    };
    use pyo3::prelude::*;
    use pyo3::types::{PyDict, PyTuple};

    // correlation
    twins!(
        pearson_test,
        pearson_test_f32,
        m,
        (x, y, alternative),
        pearson_test_g::<T>(m, x, y, alternative)
    );
    twins!(
        spearman_test,
        spearman_test_f32,
        m,
        (x, y, alternative, scratch),
        spearman_test_g::<T>(m, (x, y), alternative, scratch)
    );
    twins!(
        pearson,
        pearson_f32,
        m,
        (x, y),
        pair::<T>(m, (x, y), co::pearson, XY)
    );
    twins!(
        spearman,
        spearman_f32,
        m,
        (x, y, scratch),
        pair_scratch::<T>(m, (x, y, scratch), co::spearman, XYS)
    );
    twins!(
        kendall_tau_b,
        kendall_tau_b_f32,
        m,
        (x, y),
        pair::<T>(m, (x, y), co::kendall_tau_b, XY)
    );
    twins!(
        kendall_tau_b_merge,
        kendall_tau_b_merge_f32,
        m,
        (x, y, scratch),
        pair_scratch::<T>(m, (x, y, scratch), co::kendall_tau_b_merge, XYS)
    );
    // fisher
    twins!(
        fisher_exact,
        fisher_exact_f32,
        m,
        (table, alternative),
        fisher_exact_g::<T>(m, table, alternative)
    );
    twins!(
        fisher_conditional_odds_ratio,
        fisher_conditional_odds_ratio_f32,
        m,
        (table),
        fisher_odds::<T>(m, table)
    );
    twins!(
        fisher_odds_ratio_interval,
        fisher_odds_ratio_interval_f32,
        m,
        (table, confidence, alternative),
        fisher_interval::<T>(m, table, confidence, alternative)
    );
    // mann_whitney
    twins!(
        mann_whitney,
        mann_whitney_f32,
        m,
        (x, y, alternative, method, continuity, scratch),
        mann_whitney_g::<T>(m, (x, y), (alternative, method, continuity), scratch)
    );
    // moments
    twins!(
        mean,
        mean_f32,
        m,
        (data),
        one::<T>(m, data, mo::mean, &["data", "data_len", "out"])
    );
    twins!(
        variance,
        variance_f32,
        m,
        (data, bias),
        biased::<T>(
            m,
            (data, bias),
            mo::variance,
            &["data", "data_len", "bias", "out"]
        )
    );
    twins!(
        skewness,
        skewness_f32,
        m,
        (data, bias),
        biased::<T>(
            m,
            (data, bias),
            mo::skewness,
            &["data", "data_len", "bias", "out"]
        )
    );
    twins!(
        kurtosis,
        kurtosis_f32,
        m,
        (data, bias),
        biased::<T>(
            m,
            (data, bias),
            mo::kurtosis,
            &["data", "data_len", "bias", "out"]
        )
    );
    twins!(
        weighted_mean,
        weighted_mean_f32,
        m,
        (data, weights),
        pair::<T>(m, (data, weights), mo::weighted_mean, DW)
    );
    twins!(
        weighted_variance,
        weighted_variance_f32,
        m,
        (data, weights),
        pair::<T>(m, (data, weights), mo::weighted_variance, DW)
    );
    twins!(
        weighted_variance_frequency,
        weighted_variance_frequency_f32,
        m,
        (data, weights),
        pair::<T>(m, (data, weights), mo::weighted_variance_frequency, DW)
    );
    twins!(
        weighted_variance_reliability,
        weighted_variance_reliability_f32,
        m,
        (data, weights),
        pair::<T>(m, (data, weights), mo::weighted_variance_reliability, DW)
    );
    // order
    twins!(
        sort_values,
        sort_values_f32,
        m,
        (data),
        sort_values_g::<T>(m, data)
    );
    twins!(median, median_f32, m, (data), median_g::<T>(m, data));
    twins!(
        rank,
        rank_f32,
        m,
        (data, method, order, out),
        rank_g::<T>(m, data, method, order, out)
    );
    // location
    twins!(
        trimmed_mean,
        trimmed_mean_f32,
        m,
        (data, proportion),
        proportion_g::<T>(
            m,
            (data, proportion),
            lo::trimmed_mean,
            &["data", "data_len", "proportion", "out"]
        )
    );
    twins!(
        winsorized_mean,
        winsorized_mean_f32,
        m,
        (data, proportion),
        proportion_g::<T>(
            m,
            (data, proportion),
            lo::winsorized_mean,
            &["data", "data_len", "proportion", "out"]
        )
    );
    twins!(
        hodges_lehmann,
        hodges_lehmann_f32,
        m,
        (data, scratch),
        keep_scratch::<T>(m, (data, scratch), lo::hodges_lehmann, DS)
    );
    twins!(
        hodges_lehmann_shift,
        hodges_lehmann_shift_f32,
        m,
        (x, y, scratch),
        pair_scratch::<T>(m, (x, y, scratch), lo::hodges_lehmann_shift, XYS)
    );
    // quantile
    twins!(
        quantile,
        quantile_f32,
        m,
        (data, p, kind),
        quantile_g::<T>(m, (data, p, kind), false)
    );
    twins!(
        quantile_sorted,
        quantile_sorted_f32,
        m,
        (sorted, p, kind),
        quantile_g::<T>(m, (sorted, p, kind), true)
    );
    twins!(iqr, iqr_f32, m, (data, kind), iqr_g::<T>(m, data, kind));
    twins!(
        weighted_quantile,
        weighted_quantile_f32,
        m,
        (data, weights, p),
        weighted_quantile_g::<T>(m, (data, weights, p), false)
    );
    twins!(
        weighted_quantile_sorted,
        weighted_quantile_sorted_f32,
        m,
        (sorted, weights, p),
        weighted_quantile_g::<T>(m, (sorted, weights, p), true)
    );
    twins!(
        weighted_median,
        weighted_median_f32,
        m,
        (data, weights),
        weighted_median_g::<T>(m, data, weights)
    );
    // scale
    twins!(
        mad,
        mad_f32,
        m,
        (data, scratch),
        edit_scratch::<T>(m, (data, scratch), sc::mad, DS)
    );
    twins!(
        mad_normal,
        mad_normal_f32,
        m,
        (data, scratch),
        edit_scratch::<T>(m, (data, scratch), sc::mad_normal, DS)
    );
    twins!(
        sn,
        sn_f32,
        m,
        (data, scratch),
        keep_scratch::<T>(m, (data, scratch), sc::sn, DS)
    );
    twins!(
        qn,
        qn_f32,
        m,
        (data, scratch),
        keep_scratch::<T>(m, (data, scratch), sc::qn, DS)
    );
    // ratio of means
    twins!(
        ratio_of_means,
        ratio_of_means_f32,
        m,
        (x, y, variances, confidence),
        ratio_raw::<T>(m, (x, y), (variances, confidence))
    );
    /// `ratio_of_means_from_summary` in f64; eight parameters, bound by `bind`.
    #[pyfunction]
    #[pyo3(pass_module, signature = (*args, **kwargs))]
    #[pyo3(text_signature = "(mean1, sd1, n1, mean2, sd2, n2, variances, confidence)")]
    fn ratio_of_means_from_summary(
        m: &Bound<'_, PyModule>,
        args: &Bound<'_, PyTuple>,
        kwargs: Option<&Bound<'_, PyDict>>,
    ) -> Out {
        ratio_summary::<f64>(m, args, kwargs)
    }
    /// `ratio_of_means_from_summary_f32` in f32; eight parameters, bound by `bind`.
    #[pyfunction]
    #[pyo3(pass_module, signature = (*args, **kwargs))]
    #[pyo3(text_signature = "(mean1, sd1, n1, mean2, sd2, n2, variances, confidence)")]
    fn ratio_of_means_from_summary_f32(
        m: &Bound<'_, PyModule>,
        args: &Bound<'_, PyTuple>,
        kwargs: Option<&Bound<'_, PyDict>>,
    ) -> Out {
        ratio_summary::<f32>(m, args, kwargs)
    }
    twins!(
        ratio_of_means_paired,
        ratio_of_means_paired_f32,
        m,
        (x, y, confidence),
        ratio_pair::<T>(m, (x, y), confidence)
    );
    // wilcoxon
    twins!(
        wilcoxon,
        wilcoxon_f32,
        m,
        (data, zero, alternative, method, continuity, scratch),
        wilcoxon_g::<T>(m, data, (zero, alternative, method, continuity), scratch)
    );

    /// Adds every Python function to the module.
    pub(crate) fn add(module: &Bound<'_, PyModule>) -> PyResult<()> {
        macro_rules! add {
            ($($f:ident),* $(,)?) => { $(module.add_function(wrap_pyfunction!($f, module)?)?;)* };
        }
        add!(
            pearson_test,
            pearson_test_f32,
            spearman_test,
            spearman_test_f32,
            pearson,
            pearson_f32,
            spearman,
            spearman_f32,
            kendall_tau_b,
            kendall_tau_b_f32,
            kendall_tau_b_merge,
            kendall_tau_b_merge_f32,
            fisher_exact,
            fisher_exact_f32,
            fisher_conditional_odds_ratio,
            fisher_conditional_odds_ratio_f32,
            fisher_odds_ratio_interval,
            fisher_odds_ratio_interval_f32,
            mann_whitney,
            mann_whitney_f32,
            mean,
            mean_f32,
            variance,
            variance_f32,
            skewness,
            skewness_f32,
            kurtosis,
            kurtosis_f32,
            weighted_mean,
            weighted_mean_f32,
            weighted_variance,
            weighted_variance_f32,
            weighted_variance_frequency,
            weighted_variance_frequency_f32,
            weighted_variance_reliability,
            weighted_variance_reliability_f32,
            sort_values,
            sort_values_f32,
            median,
            median_f32,
            rank,
            rank_f32,
            trimmed_mean,
            trimmed_mean_f32,
            winsorized_mean,
            winsorized_mean_f32,
            hodges_lehmann,
            hodges_lehmann_f32,
            hodges_lehmann_shift,
            hodges_lehmann_shift_f32,
            quantile,
            quantile_f32,
            quantile_sorted,
            quantile_sorted_f32,
            iqr,
            iqr_f32,
            weighted_quantile,
            weighted_quantile_f32,
            weighted_quantile_sorted,
            weighted_quantile_sorted_f32,
            weighted_median,
            weighted_median_f32,
            mad,
            mad_f32,
            mad_normal,
            mad_normal_f32,
            sn,
            sn_f32,
            qn,
            qn_f32,
            wilcoxon,
            wilcoxon_f32,
        );
        add_ratio(module)
    }

    /// Adds the ratio of means functions to the module.
    fn add_ratio(module: &Bound<'_, PyModule>) -> PyResult<()> {
        macro_rules! add {
            ($($f:ident),* $(,)?) => { $(module.add_function(wrap_pyfunction!($f, module)?)?;)* };
        }
        add!(
            ratio_of_means,
            ratio_of_means_f32,
            ratio_of_means_from_summary,
            ratio_of_means_from_summary_f32,
            ratio_of_means_paired,
            ratio_of_means_paired_f32,
        );
        Ok(())
    }
}

pub(crate) use py::add;

/// Adds the result types and the option enums of the ctypes package (`TestResult`, `Interval`,
/// `Alternative`, `Bias`, `Method`).
pub(crate) fn add_types(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let make = py.import("dataclasses")?.getattr("make_dataclass")?;
    let float = py.import("builtins")?.getattr("float")?;
    let frozen = PyDict::new(py);
    frozen.set_item("frozen", true)?;
    for (name, fields) in [
        ("TestResult", ["statistic", "p_value"]),
        ("Interval", ["lower", "upper"]),
    ] {
        let fields: Vec<(&str, Bound<'_, PyAny>)> =
            fields.iter().map(|f| (*f, float.clone())).collect();
        let class = make.call((name, fields), Some(&frozen))?;
        class.setattr("__module__", "pyrmathstats._native_pyo3")?;
        module.add(name, class)?;
    }
    let optional = py
        .import("typing")?
        .getattr("Optional")?
        .get_item(float.clone())?;
    let str_type = py.import("builtins")?.getattr("str")?;
    let ratio_fields: Vec<(&str, Bound<'_, PyAny>)> = vec![
        ("ratio", float.clone()),
        ("df", float.clone()),
        ("t_quantile", float.clone()),
        ("kind", str_type),
        ("lower", optional.clone()),
        ("upper", optional.clone()),
        ("up_to", optional.clone()),
        ("from_", optional),
    ];
    let class = make.call(("RatioResult", ratio_fields), Some(&frozen))?;
    class.setattr("__module__", "pyrmathstats._native_pyo3")?;
    module.add("RatioResult", class)?;
    let enum_type = py.import("enum")?.getattr("IntEnum")?;
    let enums: [(&str, &[&str]); 3] = [
        ("Alternative", &["TWO_SIDED", "LESS", "GREATER"]),
        ("Bias", &["BIASED", "CORRECTED"]),
        ("Method", &["EXACT", "ASYMPTOTIC"]),
    ];
    for (name, members) in enums {
        let values = PyDict::new(py);
        for (i, member) in members.iter().enumerate() {
            values.set_item(member, i)?;
        }
        let class = enum_type.call1((name, values))?;
        class.setattr("__module__", "pyrmathstats._native_pyo3")?;
        module.add(name, class)?;
    }
    Ok(())
}

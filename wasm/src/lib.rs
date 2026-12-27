//! Numbered, allocation-owning WebAssembly boundary; statistical formulas live in the core.
use core::{cell::RefCell, ffi::CStr};
use ricemath_descriptive_stats::{
    Alternative, Bias, Float, Method, QuantileType, TieMethod, ZeroMethod,
};
use ricemath_descriptive_stats_capi as capi;
mod counts;
mod inference;
mod more;
mod whole;
/// Invalid packed call.
pub const RM_STATS_WASM_BAD_CALL: i32 = 100;
const LIMIT: usize = 16_777_216;
/// Numbers 0 to 47 follow the C export declaration order; numbers 48 to 60 are appended in C export order.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 61] = [
    c"pearson_test", c"spearman_test", c"pearson", c"spearman", c"kendall_tau_b", c"kendall_tau_b_merge", c"fisher_exact", c"fisher_conditional_odds_ratio", c"fisher_odds_ratio_interval", c"mann_whitney", c"mean", c"variance",
    c"skewness", c"kurtosis", c"weighted_mean", c"weighted_variance", c"weighted_variance_frequency", c"weighted_variance_reliability", c"sort_values", c"median", c"rank", c"trimmed_mean", c"winsorized_mean", c"hodges_lehmann",
    c"hodges_lehmann_shift", c"quantile", c"quantile_sorted", c"iqr", c"weighted_quantile", c"weighted_quantile_sorted", c"weighted_median", c"mad", c"mad_normal", c"sn", c"qn", c"wilcoxon",
    c"bin_width_sturges", c"bin_width_scott", c"bin_width_freedman_diaconis", c"bandwidth_scott", c"bandwidth_silverman", c"kde_gaussian", c"kde_gaussian_cdf", c"autocovariance_biased", c"autocovariance_unbiased", c"autocorrelation_biased", c"autocorrelation_unbiased", c"ljung_box",
    c"linear_fit", c"linear_fit_weighted", c"linear_fit_origin", c"linear_band", c"poly_fit", c"multi_fit", c"theil_sen", c"histogram_counts", c"histogram_density", c"histogram_equal_counts", c"histogram_equal_density", c"histogram_weighted", c"histogram_weighted_density",
];
/// A transport failure or an error mapped by the C library.
#[derive(Debug)]
#[rustfmt::skip]
pub enum Fault {
    #[doc = "Malformed argument list."] BadCall(&'static str),
    #[doc = "Core error with the corresponding C parameter position."] Core(capi::Fault),
}
#[rustfmt::skip]
fn choice<E: Copy>(v: f64, values: &[E], name: &'static str, params: &[&[&str]]) -> Result<E, Fault> {
    values.iter().enumerate().find_map(|(i, e)| (u32::try_from(i).map(f64::from).ok() == Some(v)).then_some(*e))
        .ok_or_else(|| Fault::Core(capi::fault_of(&ricemath_descriptive_stats::Error::InvalidInput { name, reason: "is not a valid code" }, params)))
}
#[rustfmt::skip]
fn count(v: f64) -> Result<usize, Fault> {
    if !(0.0..=16_777_216.0).contains(&v) { return Err(Fault::BadCall("invalid length")); }
    if v == 0.0 { return Ok(0); } v.to_string().parse().map_err(|_| Fault::BadCall("length must be an integer"))
}
#[rustfmt::skip]
struct Input<T> { x: Vec<T>, y: Vec<T>, options: Vec<f64>, table: [[u64; 2]; 2] }
#[rustfmt::skip]
fn decode<T: Float>(args: &[f64], scalars: usize, paired: bool, fisher: bool) -> Result<Input<T>, Fault> {
    let split = args.len().checked_sub(scalars).ok_or(Fault::BadCall("missing arguments"))?; let (data, options) = args.split_at(split);
    let mut table = [[0; 2]; 2];
    let (x, y) = if fisher {
        let [a, b, c, d] = data else { return Err(Fault::BadCall("table needs four counts")); };
        table = [[a.to_bits(), b.to_bits()], [c.to_bits(), d.to_bits()]];
        (&[][..], &[][..])
    } else if paired {
        let (n, tail) = data.split_first().ok_or(Fault::BadCall("missing length"))?;
        let n = count(*n)?; if n > tail.len() { return Err(Fault::BadCall("short slice")); }
        tail.split_at(n)
    } else { (data, &[][..]) };
    Ok(Input { x: x.iter().map(|v| T::from_f64(*v)).collect(), y: y.iter().map(|v| T::from_f64(*v)).collect(), options: options.to_vec(), table })
}
#[rustfmt::skip]
fn workspace<T: Float>(function: u32, n: usize, m: usize, options: &[f64]) -> Result<Vec<T>, Fault> {
    let exact = options.get(1) == Some(&0.0);
    let need = match function {
        1 | 3 | 5 => n.checked_mul(3),
        9 if exact => n.checked_mul(m).map(|v| (v / 2 + 1).max(n + m)),
        9 => n.checked_add(m),
        23 => n.checked_mul(n + 1).map(|v| v / 2),
        24 => n.checked_mul(m),
        33 => n.checked_mul(2),
        34 => n.checked_mul(n.saturating_sub(1)).map(|v| v / 2),
        35 if options.get(2) == Some(&0.0) => n.checked_mul(n + 1).map(|v| (v / 4 + 1).max(n)),
        31 | 32 | 35 => Some(n),
        _ => Some(0),
    }.ok_or(Fault::BadCall("workspace size overflows"))?;
    let mut scratch = Vec::new(); scratch.try_reserve_exact(need).map_err(|_| Fault::BadCall("workspace allocation failed"))?;
    scratch.resize(need, T::ZERO); Ok(scratch)
}
type Params = &'static [&'static [&'static str]];
#[rustfmt::skip]
fn metadata(function: u32) -> Result<(usize, bool, Params), Fault> {
    Ok(match function {
        0 => (1, true, &[&["x"], &["x_len"], &["y"], &["y_len"], &["alternative"], &["out"]]),
        1 => (1, true, &[&["x"], &["x_len"], &["y"], &["y_len"], &["alternative"], &["scratch"], &["scratch_len"], &["out"]]),
        2 | 4 => (0, true, &[&["x"], &["x_len"], &["y"], &["y_len"], &["out"]]),
        3 | 5 | 24 => (0, true, &[&["x"], &["x_len"], &["y"], &["y_len"], &["scratch"], &["scratch_len"], &["out"]]),
        6 => (1, false, &[&["table"], &["alternative"], &["out"]]),
        7 => (0, false, &[&["table"], &["out"]]),
        8 => (2, false, &[&["table"], &["confidence"], &["alternative"], &["out"]]),
        9 => (3, true, &[&["x"], &["x_len"], &["y"], &["y_len"], &["alternative"], &["method"], &["continuity"], &["scratch"], &["scratch_len"], &["out"]]),
        10 | 19 | 36..=40 => (0, false, &[&["data"], &["data_len"], &["out"]]),
        11..=13 => (1, false, &[&["data"], &["data_len"], &["bias"], &["out"]]),
        14 | 15 | 16 | 17 | 30 => (0, true, &[&["data"], &["data_len"], &["weights"], &["weights_len"], &["out"]]),
        18 => (0, false, &[&["data"], &["data_len"]]),
        20 => (1, false, &[&["data"], &["data_len"], &["method"], &["order"], &["order_len"], &["out_len"], &["out"]]),
        21 | 22 => (1, false, &[&["data"], &["data_len"], &["proportion"], &["out"]]),
        23 | 31 | 32 | 33 | 34 => (0, false, &[&["data"], &["data_len"], &["scratch"], &["scratch_len"], &["out"]]),
        25 => (2, false, &[&["data"], &["data_len"], &["p"], &["kind"], &["out"]]),
        26 => (2, false, &[&["sorted", "data"], &["sorted_len"], &["p"], &["kind"], &["out"]]),
        27 => (1, false, &[&["data"], &["data_len"], &["kind"], &["out"]]),
        28 => (1, true, &[&["data"], &["data_len"], &["weights"], &["weights_len"], &["p"], &["out"]]),
        29 => (1, true, &[&["sorted", "data"], &["sorted_len"], &["weights"], &["weights_len"], &["p"], &["out"]]),
        35 => (4, false, &[&["data"], &["data_len"], &["zero"], &["alternative"], &["method"], &["continuity"], &["scratch"], &["scratch_len"], &["out"]]),
        41 | 42 => (2, false, &[&["data"], &["data_len"], &["bandwidth"], &["at"], &["out"]]),
        43..=46 => (1, false, &[&["data"], &["data_len"], &["max_lag"], &["out"], &["out_len"]]),
        47 => (1, false, &[&["data"], &["data_len"], &["max_lag"], &["out"]]),
        _ => return Err(Fault::BadCall("unknown function")),
    })
}
/// Split `args` into `slices` lists (each but the last led by its length) and the trailing scalars.
#[rustfmt::skip]
fn split_slices<T: Float>(args: &[f64], slices: usize, scalars: usize) -> Result<(Vec<Vec<T>>, Vec<f64>), Fault> {
    let split = args.len().checked_sub(scalars).ok_or(Fault::BadCall("missing arguments"))?; let (mut rest, options) = args.split_at(split);
    let mut lists = Vec::new();
    for _ in 1..slices {
        let (n, tail) = rest.split_first().ok_or(Fault::BadCall("missing length"))?;
        let n = count(*n)?; if n > tail.len() { return Err(Fault::BadCall("short slice")); }
        let (head, tail) = tail.split_at(n); lists.push(head.iter().map(|v| T::from_f64(*v)).collect()); rest = tail;
    }
    lists.push(rest.iter().map(|v| T::from_f64(*v)).collect());
    Ok((lists, options.to_vec()))
}
/// A bin count as a real; a count above 2^32 cannot occur because the input limit is lower.
#[rustfmt::skip]
fn to_real(v: usize) -> f64 { f64::from(u32::try_from(v).unwrap_or(u32::MAX)) }
/// Largest workspace, in values, that the module allocates for one fit.
const WORK_LIMIT: usize = 1 << 26;
#[rustfmt::skip]
/// A least-squares fit run: workspace, coefficients and standard errors in.
type FitRun<'a, T> = &'a dyn Fn(&mut [T], &mut [T], &mut [T]) -> Result<ricemath_descriptive_stats::regression::FitSummary<T>, ricemath_descriptive_stats::Error>;
/// The numbered functions 48 to 60: histograms, line fits, polynomial and multiple fits, Theil-Sen.
/// Slices come first (each but the last led by its length), then the scalars; the result is flat.
#[rustfmt::skip]
fn extra<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    use ricemath_descriptive_stats::{histogram as h, regression as r};
    let (slices, scalars, params): (usize, usize, Params) = match function {
        55 | 56 => (2, 0, &[&["data"], &["data_len"], &["edges"], &["edges_len"], &["counts"], &["counts_len"], &["inside", "density"]]),
        57 | 58 => (1, 3, &[&["data"], &["data_len"], &["lo"], &["hi"], &["bins"], &["counts"], &["counts_len"], &["inside", "density"]]),
        59 | 60 => (3, 0, &[&["data"], &["data_len"], &["weights"], &["weights_len"], &["edges"], &["edges_len"], &["sums", "density"]]),
        48 | 50 => (2, 0, &[&["x"], &["x_len"], &["y"], &["y_len"], &["out"]]),
        49 => (3, 0, &[&["x"], &["x_len"], &["y"], &["y_len"], &["weights"], &["weights_len"], &["out"]]),
        51 => (2, 2, &[&["x"], &["x_len"], &["y"], &["y_len"], &["at"], &["level"], &["out"]]),
        52 => (2, 2, &[&["x"], &["x_len"], &["y"], &["y_len"], &["degree"], &["center"], &["work"], &["work_len"], &["coef"], &["coef_len"], &["se"], &["se_len"], &["out"]]),
        53 => (2, 1, &[&["design"], &["design_len"], &["columns"], &["y"], &["y_len"], &["work"], &["work_len"], &["coef"], &["coef_len"], &["se"], &["se_len"], &["out"]]),
        54 => (2, 1, &[&["x"], &["x_len"], &["y"], &["y_len"], &["level"], &["work"], &["work_len"], &["out"]]),
        _ => return Err(Fault::BadCall("unknown function")),
    };
    let core = |e: ricemath_descriptive_stats::Error| Fault::Core(capi::fault_of(&e, params));
    let (lists, o) = split_slices::<T>(args, slices, scalars)?;
    let (a, b, c) = (lists.first().map_or(&[][..], Vec::as_slice), lists.get(1).map_or(&[][..], Vec::as_slice), lists.get(2).map_or(&[][..], Vec::as_slice));
    let opt = |i: usize| o.get(i).copied().ok_or(Fault::BadCall("missing option"));
    let real = |i: usize| opt(i).map(T::from_f64);
    let push = |out: &mut Vec<f64>, v: &[T]| out.extend(v.iter().map(|x| x.to_f64()));
    let fit = |out: &mut Vec<f64>, n: usize, p: usize, work: usize, run: FitRun<'_, T>| -> Result<(), Fault> {
        if work > WORK_LIMIT || n > LIMIT { return Err(Fault::BadCall("workspace exceeds limit")); }
        let (mut w, mut coef, mut se) = (vec![T::ZERO; work], vec![T::ZERO; p], vec![T::ZERO; p]);
        let s = run(&mut w, &mut coef, &mut se).map_err(core)?;
        push(out, &coef); push(out, &se); out.extend([s.r_squared.to_f64(), s.residual_sd.to_f64(), s.df.to_f64()]); Ok(())
    };
    match function {
        55 => { let mut n = vec![0_usize; b.len().saturating_sub(1)]; let inside = h::histogram_counts::<T>(a, b, &mut n).map_err(core)?; out.extend(n.iter().map(|v| to_real(*v))); out.push(to_real(inside)); }
        56 => { let k = b.len().saturating_sub(1); let (mut n, mut d) = (vec![0_usize; k], vec![T::ZERO; k]); h::histogram_density::<T>(a, b, &mut n, &mut d).map_err(core)?; push(out, &d); }
        57 => { let bins = count(opt(2)?)?; let mut n = vec![0_usize; bins]; let inside = h::histogram_equal_counts::<T>(a, real(0)?, real(1)?, bins, &mut n).map_err(core)?; out.extend(n.iter().map(|v| to_real(*v))); out.push(to_real(inside)); }
        58 => { let bins = count(opt(2)?)?; let (mut n, mut d) = (vec![0_usize; bins], vec![T::ZERO; bins]); h::histogram_equal_density::<T>(a, real(0)?, real(1)?, bins, &mut n, &mut d).map_err(core)?; push(out, &d); }
        59 => { let mut sums = vec![T::ZERO; c.len().saturating_sub(1)]; let total = h::histogram_weighted::<T>(a, b, c, &mut sums).map_err(core)?; push(out, &sums); out.push(total.to_f64()); }
        60 => { let mut d = vec![T::ZERO; c.len().saturating_sub(1)]; h::histogram_weighted_density::<T>(a, b, c, &mut d).map_err(core)?; push(out, &d); }
        48 => { let f = r::linear_fit::<T>(a, b).map_err(core)?; out.extend([f.slope, f.intercept, f.slope_se, f.intercept_se, f.covariance, f.r_squared, f.residual_sd, f.t_slope, f.p_slope, f.df].map(Float::to_f64)); }
        49 => { let f = r::linear_fit_weighted::<T>(a, b, c).map_err(core)?; out.extend([f.slope, f.intercept, f.slope_se, f.intercept_se, f.covariance, f.r_squared, f.residual_sd, f.t_slope, f.p_slope, f.df].map(Float::to_f64)); }
        50 => { let f = r::linear_fit_origin::<T>(a, b).map_err(core)?; out.extend([f.slope, f.slope_se, f.r_squared, f.residual_sd, f.t_slope, f.p_slope, f.df].map(Float::to_f64)); }
        51 => { let f = r::linear_band::<T>(a, b, real(0)?, real(1)?).map_err(core)?; out.extend([f.estimate, f.conf_lower, f.conf_upper, f.pred_lower, f.pred_upper].map(Float::to_f64)); }
        52 => { let p = count(opt(0)?)?.checked_add(1).ok_or(Fault::BadCall("degree overflows"))?; let (degree, center) = (p - 1, real(1)?);
            fit(out, a.len(), p, r::fit_work_len(a.len(), p), &|w, c, s| r::poly_fit::<T>(a, b, degree, center, w, c, s))?; }
        53 => { let p = count(opt(0)?)?; fit(out, b.len(), p, r::fit_work_len(b.len(), p), &|w, c, s| r::multi_fit::<T>(a, p, b, w, c, s))?; }
        54 => { let work = r::theil_sen_work_len(a.len()); if work > WORK_LIMIT { return Err(Fault::BadCall("workspace exceeds limit")); }
            let mut w = vec![T::ZERO; work]; let f = r::theil_sen::<T>(a, b, real(0)?, &mut w).map_err(core)?; out.extend([f.slope, f.intercept, f.slope_lower, f.slope_upper].map(Float::to_f64)); }
        _ => return Err(Fault::BadCall("unknown function")),
    }
    Ok(())
}
/// Call a numbered core function, rounding float inputs to T; clear outputs before validation.
///
/// # Errors
/// Returns `Fault::BadCall` for malformed packing or oversized lists, and `Fault::Core` for a core error.
#[rustfmt::skip]
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear(); if args.len() > LIMIT { return Err(Fault::BadCall("argument list exceeds limit")); }
    if function >= whole::FIRST { return whole::call::<T>(function - whole::FIRST, args, out); }
    if function >= inference::FIRST { return inference::call::<T>(function - inference::FIRST, args, out); }
    if function >= counts::PUBLIC { return counts::call::<T>(function - counts::SHIFT, args, out); }
    if function >= more::FIRST { return more::call::<T>(function - more::SHIFT, args, out); }
    if function >= 48 { extra::<T>(function, args, out)?; for value in out { if value.is_nan() { *value = f64::NAN; } } return Ok(()); }
    let (scalars, paired, params) = metadata(function)?;
    let Input { mut x, mut y, options, table } = decode::<T>(args, scalars, paired, (6..=8).contains(&function))?;
    let mut scratch = workspace::<T>(function, x.len(), y.len(), &options)?;
    let mut ranks = vec![T::ZERO; if function == 20 { x.len() } else { 0 }];
    match function {
        0 => { let r = ricemath_descriptive_stats::correlation::pearson_test::<T>(&x, &y, choice(*options.first().ok_or(Fault::BadCall("missing option"))?, &[Alternative::TwoSided, Alternative::Less, Alternative::Greater], "alternative", params)?).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?; out.extend([r.statistic.to_f64(), r.p_value.to_f64()]); }
        1 => { let r = ricemath_descriptive_stats::correlation::spearman_test::<T>(&x, &y, choice(*options.first().ok_or(Fault::BadCall("missing option"))?, &[Alternative::TwoSided, Alternative::Less, Alternative::Greater], "alternative", params)?, &mut scratch).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?; out.extend([r.statistic.to_f64(), r.p_value.to_f64()]); }
        2 => { out.push(ricemath_descriptive_stats::correlation::pearson::<T>(&x, &y).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        3 => { out.push(ricemath_descriptive_stats::correlation::spearman::<T>(&x, &y, &mut scratch).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        4 => { out.push(ricemath_descriptive_stats::correlation::kendall_tau_b::<T>(&x, &y).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        5 => { out.push(ricemath_descriptive_stats::correlation::kendall_tau_b_merge::<T>(&x, &y, &mut scratch).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        6 => { let r = ricemath_descriptive_stats::fisher::fisher_exact::<T>(table, choice(*options.first().ok_or(Fault::BadCall("missing option"))?, &[Alternative::TwoSided, Alternative::Less, Alternative::Greater], "alternative", params)?).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?; out.extend([r.statistic.to_f64(), r.p_value.to_f64()]); }
        7 => { out.push(ricemath_descriptive_stats::fisher::fisher_conditional_odds_ratio::<T>(table).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        8 => { let (a, b) = ricemath_descriptive_stats::fisher::fisher_odds_ratio_interval::<T>(table, T::from_f64(*options.first().ok_or(Fault::BadCall("missing option"))?), choice(*options.get(1).ok_or(Fault::BadCall("missing option"))?, &[Alternative::TwoSided, Alternative::Less, Alternative::Greater], "alternative", params)?).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?; out.extend([a.to_f64(), b.to_f64()]); }
        9 => { let r = ricemath_descriptive_stats::mann_whitney::mann_whitney::<T>(&x, &y, choice(*options.first().ok_or(Fault::BadCall("missing option"))?, &[Alternative::TwoSided, Alternative::Less, Alternative::Greater], "alternative", params)?, choice(*options.get(1).ok_or(Fault::BadCall("missing option"))?, &[Method::Exact, Method::Asymptotic], "method", params)?, choice(*options.get(2).ok_or(Fault::BadCall("missing option"))?, &[false, true], "continuity", params)?, &mut scratch).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?; out.extend([r.statistic.to_f64(), r.p_value.to_f64()]); }
        10 => { out.push(ricemath_descriptive_stats::moments::mean::<T>(&x).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        11 => { out.push(ricemath_descriptive_stats::moments::variance::<T>(&x, choice(*options.first().ok_or(Fault::BadCall("missing option"))?, &[Bias::Biased, Bias::Corrected], "bias", params)?).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        12 => { out.push(ricemath_descriptive_stats::moments::skewness::<T>(&x, choice(*options.first().ok_or(Fault::BadCall("missing option"))?, &[Bias::Biased, Bias::Corrected], "bias", params)?).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        13 => { out.push(ricemath_descriptive_stats::moments::kurtosis::<T>(&x, choice(*options.first().ok_or(Fault::BadCall("missing option"))?, &[Bias::Biased, Bias::Corrected], "bias", params)?).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        14 => { out.push(ricemath_descriptive_stats::moments::weighted_mean::<T>(&x, &y).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        15 => { out.push(ricemath_descriptive_stats::moments::weighted_variance::<T>(&x, &y).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        16 => { out.push(ricemath_descriptive_stats::moments::weighted_variance_frequency::<T>(&x, &y).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        17 => { out.push(ricemath_descriptive_stats::moments::weighted_variance_reliability::<T>(&x, &y).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        18 => { ricemath_descriptive_stats::order::sort_values::<T>(&mut x).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?; out.extend(x.iter().map(|v| v.to_f64())); }
        19 => { out.push(ricemath_descriptive_stats::order::median::<T>(&mut x).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        20 => { ricemath_descriptive_stats::order::rank::<T>(&x, choice(*options.first().ok_or(Fault::BadCall("missing option"))?, &[TieMethod::Average, TieMethod::Min, TieMethod::Max, TieMethod::Dense, TieMethod::Ordinal], "method", params)?, &mut vec![0; x.len()], &mut ranks).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?; out.extend(ranks.iter().map(|v| v.to_f64())); }
        21 => { out.push(ricemath_descriptive_stats::location::trimmed_mean::<T>(&mut x, T::from_f64(*options.first().ok_or(Fault::BadCall("missing option"))?)).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        22 => { out.push(ricemath_descriptive_stats::location::winsorized_mean::<T>(&mut x, T::from_f64(*options.first().ok_or(Fault::BadCall("missing option"))?)).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        23 => { out.push(ricemath_descriptive_stats::location::hodges_lehmann::<T>(&x, &mut scratch).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        24 => { out.push(ricemath_descriptive_stats::location::hodges_lehmann_shift::<T>(&x, &y, &mut scratch).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        25 => { out.push(ricemath_descriptive_stats::quantile::quantile::<T>(&mut x, T::from_f64(*options.first().ok_or(Fault::BadCall("missing option"))?), choice(*options.get(1).ok_or(Fault::BadCall("missing option"))?, &[QuantileType::Type1, QuantileType::Type2, QuantileType::Type3, QuantileType::Type4, QuantileType::Type5, QuantileType::Type6, QuantileType::Type7, QuantileType::Type8, QuantileType::Type9], "kind", params)?).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        26 => { out.push(ricemath_descriptive_stats::quantile::quantile_sorted::<T>(&x, T::from_f64(*options.first().ok_or(Fault::BadCall("missing option"))?), choice(*options.get(1).ok_or(Fault::BadCall("missing option"))?, &[QuantileType::Type1, QuantileType::Type2, QuantileType::Type3, QuantileType::Type4, QuantileType::Type5, QuantileType::Type6, QuantileType::Type7, QuantileType::Type8, QuantileType::Type9], "kind", params)?).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        27 => { out.push(ricemath_descriptive_stats::quantile::iqr::<T>(&mut x, choice(*options.first().ok_or(Fault::BadCall("missing option"))?, &[QuantileType::Type1, QuantileType::Type2, QuantileType::Type3, QuantileType::Type4, QuantileType::Type5, QuantileType::Type6, QuantileType::Type7, QuantileType::Type8, QuantileType::Type9], "kind", params)?).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        28 => { out.push(ricemath_descriptive_stats::quantile::weighted_quantile::<T>(&mut x, &mut y, T::from_f64(*options.first().ok_or(Fault::BadCall("missing option"))?)).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        29 => { out.push(ricemath_descriptive_stats::quantile::weighted_quantile_sorted::<T>(&x, &y, T::from_f64(*options.first().ok_or(Fault::BadCall("missing option"))?)).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        30 => { out.push(ricemath_descriptive_stats::quantile::weighted_median::<T>(&mut x, &mut y).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        31 => { out.push(ricemath_descriptive_stats::scale::mad::<T>(&mut x, &mut scratch).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        32 => { out.push(ricemath_descriptive_stats::scale::mad_normal::<T>(&mut x, &mut scratch).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        33 => { out.push(ricemath_descriptive_stats::scale::sn::<T>(&x, &mut scratch).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        34 => { out.push(ricemath_descriptive_stats::scale::qn::<T>(&x, &mut scratch).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        35 => { let r = ricemath_descriptive_stats::wilcoxon::wilcoxon::<T>(&x, choice(*options.first().ok_or(Fault::BadCall("missing option"))?, &[ZeroMethod::Wilcox, ZeroMethod::Pratt, ZeroMethod::Zsplit], "zero", params)?, choice(*options.get(1).ok_or(Fault::BadCall("missing option"))?, &[Alternative::TwoSided, Alternative::Less, Alternative::Greater], "alternative", params)?, choice(*options.get(2).ok_or(Fault::BadCall("missing option"))?, &[Method::Exact, Method::Asymptotic], "method", params)?, choice(*options.get(3).ok_or(Fault::BadCall("missing option"))?, &[false, true], "continuity", params)?, &mut scratch).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?; out.extend([r.statistic.to_f64(), r.p_value.to_f64()]); }
        36 => { out.push(ricemath_descriptive_stats::histogram::bin_width_sturges::<T>(&x).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        37 => { out.push(ricemath_descriptive_stats::histogram::bin_width_scott::<T>(&x).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        38 => { out.push(ricemath_descriptive_stats::histogram::bin_width_freedman_diaconis::<T>(&mut x).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        39 => { out.push(ricemath_descriptive_stats::histogram::bandwidth_scott::<T>(&x).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        40 => { out.push(ricemath_descriptive_stats::histogram::bandwidth_silverman::<T>(&x).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        41 => { out.push(ricemath_descriptive_stats::histogram::kde_gaussian::<T>(&x, T::from_f64(*options.first().ok_or(Fault::BadCall("missing option"))?), T::from_f64(*options.get(1).ok_or(Fault::BadCall("missing option"))?)).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        42 => { out.push(ricemath_descriptive_stats::histogram::kde_gaussian_cdf::<T>(&x, T::from_f64(*options.first().ok_or(Fault::BadCall("missing option"))?), T::from_f64(*options.get(1).ok_or(Fault::BadCall("missing option"))?)).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        43 => { let lag = count(*options.first().ok_or(Fault::BadCall("missing option"))?)?; let mut buf = vec![T::ZERO; lag.checked_add(1).ok_or(Fault::BadCall("lag overflows"))?]; ricemath_descriptive_stats::autocorr::autocovariance_biased::<T>(&x, lag, &mut buf).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?; out.extend(buf.iter().map(|v| v.to_f64())); }
        44 => { let lag = count(*options.first().ok_or(Fault::BadCall("missing option"))?)?; let mut buf = vec![T::ZERO; lag.checked_add(1).ok_or(Fault::BadCall("lag overflows"))?]; ricemath_descriptive_stats::autocorr::autocovariance_unbiased::<T>(&x, lag, &mut buf).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?; out.extend(buf.iter().map(|v| v.to_f64())); }
        45 => { let lag = count(*options.first().ok_or(Fault::BadCall("missing option"))?)?; let mut buf = vec![T::ZERO; lag.checked_add(1).ok_or(Fault::BadCall("lag overflows"))?]; ricemath_descriptive_stats::autocorr::autocorrelation_biased::<T>(&x, lag, &mut buf).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?; out.extend(buf.iter().map(|v| v.to_f64())); }
        46 => { let lag = count(*options.first().ok_or(Fault::BadCall("missing option"))?)?; let mut buf = vec![T::ZERO; lag.checked_add(1).ok_or(Fault::BadCall("lag overflows"))?]; ricemath_descriptive_stats::autocorr::autocorrelation_unbiased::<T>(&x, lag, &mut buf).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?; out.extend(buf.iter().map(|v| v.to_f64())); }
        47 => { out.push(ricemath_descriptive_stats::autocorr::ljung_box::<T>(&x, count(*options.first().ok_or(Fault::BadCall("missing option"))?)?).map_err(|e| Fault::Core(capi::fault_of(&e, params)))?.to_f64()); }
        _ => return Err(Fault::BadCall("unknown function")),
    }
    // Arithmetic NaN signs and payloads vary by target; define the transport bits here.
    for value in out { if value.is_nan() { *value = f64::NAN; } }
    Ok(())
}
#[derive(Default)]
#[rustfmt::skip]
struct State { args: Vec<f64>, result: Vec<f64>, detail: capi::RmStatsErrorDetail, bad_args: bool }
std::thread_local! { static STATE: RefCell<State> = RefCell::new(State::default()); }
#[rustfmt::skip]
fn address<T>(p: *const T) -> u32 {
    let mut bytes = [0; 4];
    for (out, byte) in bytes.iter_mut().zip((p as usize).to_le_bytes()) { *out = byte; }
    u32::from_le_bytes(bytes)
}
#[rustfmt::skip]
fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|cell| {
        let mut s = cell.borrow_mut();
        let State { args, result, detail, bad_args } = &mut *s;
        result.clear();
        let outcome = if *bad_args { Err(Fault::BadCall("argument list exceeds limit")) } else { call::<T>(function, args, result) };
        *detail = match outcome {
            Ok(()) => capi::RmStatsErrorDetail::default(),
            Err(Fault::Core(f)) => f.detail(),
            Err(Fault::BadCall(reason)) => {
                let mut d = capi::RmStatsErrorDetail { code: RM_STATS_WASM_BAD_CALL, ..Default::default() };
                for (slot, byte) in d.reason.iter_mut().zip(reason.bytes()) { *slot = core::ffi::c_char::from_ne_bytes([byte]); }
                d
            }
        };
        detail.code
    })
}
/// Resize the argument buffer; return its address, or zero for an excessive count.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_stats_wasm_args(count: u32) -> u32 {
    STATE.with(|cell| {
        let mut s = cell.borrow_mut();
        s.result.clear();
        s.bad_args = usize::try_from(count).map_or(true, |n| n > LIMIT);
        if s.bad_args { s.args.clear(); return 0; }
        s.args.resize(usize::try_from(count).unwrap_or(0), 0.0);
        address(s.args.as_ptr())
    })
}
macro_rules! export {
    ($name:ident($($arg:ident: $ty:ty),*) -> $ret:ty, $doc:literal, $body:expr) => {
        #[doc = $doc]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret { $body }
    };
}
#[rustfmt::skip]
mod exports {
    use super::{run, STATE, address, FUNCTION_NAMES, RM_STATS_WASM_BAD_CALL, capi};
    export!(rm_stats_wasm_call(function: u32) -> i32, "Call using f64.", run::<f64>(function));
    export!(rm_stats_wasm_call_f32(function: u32) -> i32, "Call using f32.", run::<f32>(function));
    export!(rm_stats_wasm_result_ptr() -> u32, "Result buffer address.", STATE.with(|s| address(s.borrow().result.as_ptr())));
    export!(rm_stats_wasm_result_len() -> u32, "Result count.", STATE.with(|s| u32::try_from(s.borrow().result.len()).unwrap_or(0)));
    export!(rm_stats_wasm_error_ptr() -> u32, "Error record address.", STATE.with(|s| address(core::ptr::from_ref(&s.borrow().detail))));
    export!(rm_stats_wasm_function_count() -> u32, "Number of functions.", 111);
    export!(rm_stats_wasm_function_name(function: u32) -> u32, "Static name address, zero for unknown.", usize::try_from(function).ok().and_then(|n| FUNCTION_NAMES.get(n).or_else(|| n.checked_sub(super::inference::FIRST as usize).and_then(|m| super::inference::NAMES.get(m))).or_else(|| n.checked_sub(super::counts::PUBLIC as usize).and_then(|m| super::counts::NAMES.get(m))).or_else(|| n.checked_sub(super::more::FIRST as usize).and_then(|m| super::more::NAMES.get(m))).or_else(|| n.checked_sub(super::whole::FIRST as usize).and_then(|m| super::whole::NAMES.get(m)))).map_or(0, |s| address(s.as_ptr())));
    export!(rm_stats_wasm_status_name(status: i32) -> u32, "Static status name address.", if status == RM_STATS_WASM_BAD_CALL { address(c"bad_call".as_ptr()) } else { address(capi::rm_stats_error_kind_name(status)) });
    export!(rm_stats_wasm_version() -> u32, "Static version address.", address(capi::rm_stats_version()));
}
pub use exports::*;
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    type Direct<T> = fn(&mut [T], &mut [T], &mut [T], &mut [usize], &mut [T], [[u64; 2]; 2]) -> Vec<f64>;
        macro_rules! check { ($id:expr, $args:expr, $direct:expr) => {{
            let mut x = [1.250_000_000_1, 2.5, 4.75, 8.125].map(T::from_f64); let mut y = [1.0, 3.0, 6.0, 7.0].map(T::from_f64);
            let direct: Direct<T> = $direct;
            let expected = direct(&mut x, &mut y, &mut [T::ZERO; 64], &mut [0; 4], &mut [T::ZERO; 4], [[1, 2], [3, 4]]);
            let mut actual = vec![99.0]; call::<T>($id, &$args, &mut actual).unwrap();
            assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), "function {}", $id);
        }}; }
    fn parity_first<T: Float>() {
        check!(0, [4.0, 1.250_000_000_1, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0, 2.0], |x, y, _scratch, _order, _ranks, _table| { let r = ricemath_descriptive_stats::correlation::pearson_test::<T>(x, y, Alternative::Greater).unwrap(); vec![r.statistic.to_f64(), r.p_value.to_f64()] });
        check!(1, [4.0, 1.250_000_000_1, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0, 2.0], |x, y, scratch, _order, _ranks, _table| { let r = ricemath_descriptive_stats::correlation::spearman_test::<T>(x, y, Alternative::Greater, scratch).unwrap(); vec![r.statistic.to_f64(), r.p_value.to_f64()] });
        check!(2, [4.0, 1.250_000_000_1, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0], |x, y, _scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::correlation::pearson::<T>(x, y).unwrap().to_f64()]);
        check!(3, [4.0, 1.250_000_000_1, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0], |x, y, scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::correlation::spearman::<T>(x, y, scratch).unwrap().to_f64()]);
        check!(4, [4.0, 1.250_000_000_1, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0], |x, y, _scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::correlation::kendall_tau_b::<T>(x, y).unwrap().to_f64()]);
        check!(5, [4.0, 1.250_000_000_1, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0], |x, y, scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::correlation::kendall_tau_b_merge::<T>(x, y, scratch).unwrap().to_f64()]);
        check!(6, [1, 2, 3, 4].map(f64::from_bits).to_vec() .into_iter().chain([2.0]).collect::<Vec<_>>(), |_x, _y, _scratch, _order, _ranks, table| { let r = ricemath_descriptive_stats::fisher::fisher_exact::<T>(table, Alternative::Greater).unwrap(); vec![r.statistic.to_f64(), r.p_value.to_f64()] });
        check!(7, [1, 2, 3, 4].map(f64::from_bits), |_x, _y, _scratch, _order, _ranks, table| vec![ricemath_descriptive_stats::fisher::fisher_conditional_odds_ratio::<T>(table).unwrap().to_f64()]);
        check!(8, [1, 2, 3, 4].map(f64::from_bits).to_vec() .into_iter().chain([0.9, 0.0]).collect::<Vec<_>>(), |_x, _y, _scratch, _order, _ranks, table| { let (a, b) = ricemath_descriptive_stats::fisher::fisher_odds_ratio_interval::<T>(table, T::from_f64(0.9), Alternative::TwoSided).unwrap(); vec![a.to_f64(), b.to_f64()] });
        check!(9, [4.0, 1.250_000_000_1, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0, 2.0, 1.0, 1.0], |x, y, scratch, _order, _ranks, _table| { let r = ricemath_descriptive_stats::mann_whitney::mann_whitney::<T>(x, y, Alternative::Greater, Method::Asymptotic, true, scratch).unwrap(); vec![r.statistic.to_f64(), r.p_value.to_f64()] });
        check!(10, [1.250_000_000_1, 2.5, 4.75, 8.125], |x, _y, _scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::moments::mean::<T>(x).unwrap().to_f64()]);
        check!(11, [1.250_000_000_1, 2.5, 4.75, 8.125, 1.0], |x, _y, _scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::moments::variance::<T>(x, Bias::Corrected).unwrap().to_f64()]);
        check!(12, [1.250_000_000_1, 2.5, 4.75, 8.125, 1.0], |x, _y, _scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::moments::skewness::<T>(x, Bias::Corrected).unwrap().to_f64()]);
        check!(13, [1.250_000_000_1, 2.5, 4.75, 8.125, 1.0], |x, _y, _scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::moments::kurtosis::<T>(x, Bias::Corrected).unwrap().to_f64()]);
        check!(14, [4.0, 1.250_000_000_1, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0], |x, y, _scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::moments::weighted_mean::<T>(x, y).unwrap().to_f64()]);
        check!(15, [4.0, 1.250_000_000_1, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0], |x, y, _scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::moments::weighted_variance::<T>(x, y).unwrap().to_f64()]);
        check!(16, [4.0, 1.250_000_000_1, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0], |x, y, _scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::moments::weighted_variance_frequency::<T>(x, y).unwrap().to_f64()]);
        check!(17, [4.0, 1.250_000_000_1, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0], |x, y, _scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::moments::weighted_variance_reliability::<T>(x, y).unwrap().to_f64()]);
    }
    fn parity_second<T: Float>() {
        check!(18, [8.125, 4.75, 2.5, 1.250_000_000_1], |x, _y, _scratch, _order, _ranks, _table| { x.reverse(); ricemath_descriptive_stats::order::sort_values::<T>(&mut *x).unwrap(); x.iter().map(|v| v.to_f64()).collect() });
        check!(19, [1.250_000_000_1, 2.5, 4.75, 8.125], |x, _y, _scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::order::median::<T>(x).unwrap().to_f64()]);
        check!(20, [4.0, 2.0, 4.0, 1.0, 3.0], |_x, _y, _scratch, order, ranks, _table| { ricemath_descriptive_stats::order::rank::<T>(&[4.0, 2.0, 4.0, 1.0].map(T::from_f64), TieMethod::Dense, order, &mut *ranks).unwrap(); ranks.iter().map(|v| v.to_f64()).collect() });
        check!(21, [1.250_000_000_1, 2.5, 4.75, 8.125, 0.2], |x, _y, _scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::location::trimmed_mean::<T>(x, T::from_f64(0.2)).unwrap().to_f64()]);
        check!(22, [1.250_000_000_1, 2.5, 4.75, 8.125, 0.2], |x, _y, _scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::location::winsorized_mean::<T>(x, T::from_f64(0.2)).unwrap().to_f64()]);
        check!(23, [1.250_000_000_1, 2.5, 4.75, 8.125], |x, _y, scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::location::hodges_lehmann::<T>(x, scratch).unwrap().to_f64()]);
        check!(24, [4.0, 1.250_000_000_1, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0], |x, y, scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::location::hodges_lehmann_shift::<T>(x, y, scratch).unwrap().to_f64()]);
        check!(25, [1.250_000_000_1, 2.5, 4.75, 8.125, 0.4, 6.0], |x, _y, _scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::quantile::quantile::<T>(x, T::from_f64(0.4), QuantileType::Type7).unwrap().to_f64()]);
        check!(26, [1.250_000_000_1, 2.5, 4.75, 8.125, 0.4, 6.0], |x, _y, _scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::quantile::quantile_sorted::<T>(x, T::from_f64(0.4), QuantileType::Type7).unwrap().to_f64()]);
        check!(27, [1.250_000_000_1, 2.5, 4.75, 8.125, 6.0], |x, _y, _scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::quantile::iqr::<T>(x, QuantileType::Type7).unwrap().to_f64()]);
        check!(28, [4.0, 1.250_000_000_1, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0, 0.4], |x, y, _scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::quantile::weighted_quantile::<T>(x, y, T::from_f64(0.4)).unwrap().to_f64()]);
        check!(29, [4.0, 1.250_000_000_1, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0, 0.4], |x, y, _scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::quantile::weighted_quantile_sorted::<T>(x, y, T::from_f64(0.4)).unwrap().to_f64()]);
        check!(30, [4.0, 1.250_000_000_1, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0], |x, y, _scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::quantile::weighted_median::<T>(x, y).unwrap().to_f64()]);
        check!(31, [1.250_000_000_1, 2.5, 4.75, 8.125], |x, _y, scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::scale::mad::<T>(x, scratch).unwrap().to_f64()]);
        check!(32, [1.250_000_000_1, 2.5, 4.75, 8.125], |x, _y, scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::scale::mad_normal::<T>(x, scratch).unwrap().to_f64()]);
        check!(33, [1.250_000_000_1, 2.5, 4.75, 8.125], |x, _y, scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::scale::sn::<T>(x, scratch).unwrap().to_f64()]);
        check!(34, [1.250_000_000_1, 2.5, 4.75, 8.125], |x, _y, scratch, _order, _ranks, _table| vec![ricemath_descriptive_stats::scale::qn::<T>(x, scratch).unwrap().to_f64()]);
        check!(35, [1.250_000_000_1, 2.5, 4.75, 8.125, 1.0, 2.0, 1.0, 1.0], |x, _y, scratch, _order, _ranks, _table| { let r = ricemath_descriptive_stats::wilcoxon::wilcoxon::<T>(x, ZeroMethod::Pratt, Alternative::Greater, Method::Asymptotic, true, scratch).unwrap(); vec![r.statistic.to_f64(), r.p_value.to_f64()] });
    }
    #[test] fn core_bits_f64() { parity_first::<f64>(); parity_second::<f64>(); }
    #[test] fn core_bits_f32() { parity_first::<f32>(); parity_second::<f32>(); }
    #[test] fn malformed_calls_clear_results() {
        for (id, args) in [(99, vec![]), (6, vec![]), (7, vec![0.0; 5]), (8, vec![0.0; 4]), (11, vec![]), (2, vec![-1.0]), (2, vec![0.5]), (2, vec![3.0, 1.0])] {
            STATE.with(|s| { let mut s = s.borrow_mut(); s.args = args; s.result = vec![99.0]; });
            assert_eq!(run::<f64>(id), RM_STATS_WASM_BAD_CALL); assert_eq!(rm_stats_wasm_result_len(), 0);
            assert_eq!(run::<f32>(id), RM_STATS_WASM_BAD_CALL); assert_eq!(rm_stats_wasm_result_len(), 0); }
        assert_eq!(rm_stats_wasm_args(16_777_217), 0); assert_eq!(run::<f64>(10), RM_STATS_WASM_BAD_CALL); rm_stats_wasm_args(1);
        STATE.with(|s| s.borrow_mut().args = vec![2.0]); assert_eq!(run::<f64>(10), 0);
        STATE.with(|s| assert_eq!(s.borrow().detail, capi::RmStatsErrorDetail::default())); }
    #[test] fn core_errors_match_c_details() {
        for (id, args, field) in [ (2, vec![1.0, f64::NAN, 1.0], "x"), (7, vec![f64::from_bits(u64::MAX); 4], "table"),
            (9, vec![1.0, f64::NAN, 1.0, 0.0, 1.0, 0.0], "x"), (10, vec![f64::NAN], "data"),
            (18, vec![f64::NAN], "data"), (21, vec![f64::NAN, 0.1], "data"),
            (25, vec![f64::NAN, 0.5, 6.0], "data"), (31, vec![f64::NAN], "data"), (35, vec![f64::NAN, 0.0, 0.0, 1.0, 0.0], "data")] {
            STATE.with(|s| s.borrow_mut().args = args); for single in [false, true] {
                let code = if single { run::<f32>(id) } else { run::<f64>(id) }; assert_eq!(code, 257);
                STATE.with(|s| { let s = s.borrow(); assert_eq!(s.detail.code, code); assert_eq!(s.detail.set, 0);
                    let bytes: Vec<_> = s.detail.field.iter().take_while(|v| **v != 0).map(|v| v.to_ne_bytes()[0]).collect();
                    assert_eq!(bytes, field.as_bytes()); assert_ne!(s.detail.reason[0], 0); }); } } }
    #[test] fn names_follow_c_exports() {
        let names: Vec<_> = include_str!("../../capi/src/lib.rs").lines().filter(|l| l.starts_with("export!("))
            .filter_map(|l| l.split(", rm_stats_").nth(1)).filter_map(|s| s.split(',').next())
            .filter(|s| FUNCTION_NAMES.iter().any(|n| n.to_str() == Ok(*s))).collect(); assert_eq!(names.len(), FUNCTION_NAMES.len());
        let all = FUNCTION_NAMES.map(|n| n.to_str().unwrap());
        let order = |part: &[&str]| names.iter().copied().filter(|n| part.contains(n)).collect::<Vec<_>>();
        assert_eq!(order(&all[..48]), all[..48]); assert_eq!(order(&all[48..]), all[48..]);
        assert_eq!(rm_stats_wasm_function_count(), 111); assert_ne!(rm_stats_wasm_function_name(61), 0); assert_ne!(rm_stats_wasm_function_name(81), 0); assert_ne!(rm_stats_wasm_function_name(92), 0); assert_ne!(rm_stats_wasm_function_name(93), 0); assert_ne!(rm_stats_wasm_function_name(107), 0); assert_ne!(rm_stats_wasm_function_name(108), 0); assert_ne!(rm_stats_wasm_function_name(110), 0); assert_eq!(rm_stats_wasm_function_name(111), 0);
        assert_eq!(size_of::<capi::RmStatsErrorDetail>(), 208); assert_eq!(core::mem::offset_of!(capi::RmStatsErrorDetail, field), 48); } }

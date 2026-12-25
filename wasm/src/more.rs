//! Numbered calls 36 to 53: two-sample tests and statistics for data with upper limits.
//! Every argument is an f64; counts, flags and codes are whole numbers stored as f64.
use super::{Fault, Params, choice, count};
use ricemath_descriptive_stats::censored::{self, CensoredWeight, Censoring};
use ricemath_descriptive_stats::ecdf_tests as ecdf;
use ricemath_descriptive_stats::{Alternative, Error, Float, Method};
use ricemath_descriptive_stats_capi as capi;

/// First number handled here.
pub(crate) const FIRST: u32 = 36;
/// Names of the numbers 36 to 53 in order.
#[rustfmt::skip]
pub(crate) const NAMES: [&core::ffi::CStr; 18] = [
    c"kolmogorov_sf", c"kuiper_sf", c"kolmogorov_exact_sf", c"ks_one_sample", c"ks_two_sample", c"kuiper_one_sample",
    c"kuiper_two_sample", c"anderson_darling_sf", c"anderson_darling_sf_at", c"anderson_darling_one_sample",
    c"anderson_darling_k_sample", c"kaplan_meier", c"kaplan_meier_at", c"kaplan_meier_quantile", c"kaplan_meier_mean",
    c"kaplan_meier_interval", c"logrank_test", c"generalized_kendall",
];
const METHODS: [Method; 2] = [Method::Exact, Method::Asymptotic];
const ALTS: [Alternative; 3] = [Alternative::TwoSided, Alternative::Less, Alternative::Greater];
const CENS: [Censoring; 2] = [Censoring::Right, Censoring::Left];
const WEIGHTS: [CensoredWeight; 2] = [CensoredWeight::Logrank, CensoredWeight::Gehan];
const PARAMS: Params = &[
    &["x", "cdf_values", "data", "values", "t"], &["y", "sizes", "detected", "steps_values"], &["method", "copies", "d", "n", "c"],
    &["alternative", "censoring", "weight", "level"], &["scratch", "order", "steps_cdf", "below_first", "cdf", "variance"],
    &["x_detected", "y_detected", "x_censoring", "y_censoring", "p"],
];

#[rustfmt::skip]
fn core<R>(r: Result<R, Error>) -> Result<R, Fault> { r.map_err(|e| Fault::Core(capi::fault_of(&e, PARAMS))) }
#[rustfmt::skip]
fn bad<R>(reason: &'static str) -> Result<R, Fault> { Err(Fault::BadCall(reason)) }
/// Cursor over the packed arguments.
struct Args<'a> { rest: &'a [f64] }
#[rustfmt::skip]
impl<'a> Args<'a> {
    fn one(&mut self) -> Result<f64, Fault> { let (v, r) = self.rest.split_first().ok_or(Fault::BadCall("missing arguments"))?; self.rest = r; Ok(*v) }
    fn slice(&mut self, n: usize) -> Result<&'a [f64], Fault> { if n > self.rest.len() { return bad("short slice"); } let (a, b) = self.rest.split_at(n); self.rest = b; Ok(a) }
    fn len(&mut self) -> Result<usize, Fault> { count(self.one()?) }
    fn done(&self) -> Result<(), Fault> { if self.rest.is_empty() { Ok(()) } else { bad("too many arguments") } }
}
#[rustfmt::skip]
fn conv<T: Float>(v: &[f64]) -> Vec<T> { v.iter().map(|x| T::from_f64(*x)).collect() }
#[rustfmt::skip]
fn flags(v: &[f64]) -> Result<Vec<bool>, Fault> {
    v.iter().map(|x| if *x == 0.0 { Ok(false) } else if *x == 1.0 { Ok(true) } else { bad("a detected flag is 0 or 1") }).collect()
}
#[rustfmt::skip]
fn zeros<T: Float>(n: usize) -> Result<Vec<T>, Fault> {
    let mut v = Vec::new(); v.try_reserve_exact(n).map_err(|_| Fault::BadCall("workspace allocation failed"))?; v.resize(n, T::ZERO); Ok(v)
}
#[rustfmt::skip]
fn push_test<T: Float>(out: &mut Vec<f64>, r: ricemath_descriptive_stats::TestResult<T>) { out.extend([r.statistic.to_f64(), r.p_value.to_f64()]); }

/// Run number `function` (36 to 53) on the packed arguments.
///
/// # Errors
/// Returns `Fault::BadCall` for a malformed argument list and `Fault::Core` for a core error.
#[rustfmt::skip]
pub(crate) fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let mut a = Args { rest: args };
    match function {
        36 => { let x = T::from_f64(a.one()?); a.done()?; out.push(core(ecdf::kolmogorov_sf::<T>(x))?.to_f64()); }
        37 => { let x = T::from_f64(a.one()?); a.done()?; out.push(core(ecdf::kuiper_sf::<T>(x))?.to_f64()); }
        38 => { let n = a.len()?; let d = T::from_f64(a.one()?); a.done()?; let mut s = zeros::<T>(ecdf::ks_one_sample_work_len(n))?; out.push(core(ecdf::kolmogorov_exact_sf::<T>(n, d, &mut s))?.to_f64()); }
        39 => { let n = a.len()?; let mut c = conv::<T>(a.slice(n)?); let m = choice(a.one()?, &METHODS, "method", PARAMS)?; a.done()?;
            let mut s = zeros::<T>(if m == Method::Exact { ecdf::ks_one_sample_work_len(n) } else { 0 })?; push_test(out, core(ecdf::ks_one_sample::<T>(&mut c, m, &mut s))?); }
        40 | 42 => { let n = a.len()?; let x = conv::<T>(a.slice(n)?); let k = a.len()?; let y = conv::<T>(a.slice(k)?);
            let m = if function == 40 { choice(a.one()?, &METHODS, "method", PARAMS)? } else { Method::Asymptotic }; a.done()?;
            let mut s = zeros::<T>(n.saturating_add(k).saturating_add(if m == Method::Exact { k + 1 } else { 0 }))?;
            let r = if function == 40 { ecdf::ks_two_sample::<T>(&x, &y, m, &mut s) } else { ecdf::kuiper_two_sample::<T>(&x, &y, &mut s) }; push_test(out, core(r)?); }
        41 | 45 => { let n = a.len()?; let mut c = conv::<T>(a.slice(n)?); a.done()?;
            push_test(out, core(if function == 41 { ecdf::kuiper_one_sample::<T>(&mut c) } else { ecdf::anderson_darling_one_sample::<T>(&mut c) })?); }
        43 | 44 => { let x = T::from_f64(a.one()?); let copies = a.len()?; let r = if function == 44 { let c = T::from_f64(a.one()?); a.done()?; ecdf::anderson_darling_sf_at::<T>(x, copies, c) } else { a.done()?; ecdf::anderson_darling_sf::<T>(x, copies) }; out.push(core(r)?.to_f64()); }
        46 => { let k = a.len()?; let mut sizes = Vec::new(); for v in a.slice(k)? { sizes.push(count(*v)?); }
            let total = sizes.iter().try_fold(0_usize, |s, v| s.checked_add(*v)).ok_or(Fault::BadCall("sizes overflow"))?; let data = conv::<T>(a.slice(total)?); a.done()?;
            let mut s = zeros::<T>(total.saturating_mul(2))?; let r = core(ecdf::anderson_darling_k_sample::<T>(&data, &sizes, &mut s))?;
            out.extend([r.statistic.to_f64(), r.mean.to_f64(), r.variance.to_f64(), r.p_value.to_f64()]); }
        47 | 50 => { let n = a.len()?; let v = conv::<T>(a.slice(n)?); let d = flags(a.slice(n)?)?; let c = choice(a.one()?, &CENS, "censoring", PARAMS)?; a.done()?;
            let mut order = vec![0_usize; n];
            if function == 47 { let (mut ov, mut oc, mut ovar) = (zeros::<T>(n)?, zeros::<T>(n)?, zeros::<T>(n)?);
                let r = core(censored::kaplan_meier::<T>(&v, &d, c, &mut order, &mut ov, &mut oc, &mut ovar))?;
                out.extend([f64::from(u32::try_from(r.steps).unwrap_or(u32::MAX)), r.below_first.to_f64(), r.below_first_variance.to_f64()]);
                for o in [&ov, &oc, &ovar] { out.extend(o.iter().take(r.steps).map(|x| x.to_f64())); }
            } else { let r = core(censored::kaplan_meier_mean::<T>(&v, &d, c, &mut order))?; out.extend([r.mean.to_f64(), r.variance.to_f64(), f64::from(u8::from(r.restricted))]); } }
        48 | 49 => { let t = T::from_f64(a.one()?); let below = T::from_f64(a.one()?); let k = a.len()?; let sv = conv::<T>(a.slice(k)?); let sc = conv::<T>(a.slice(k)?); a.done()?;
            out.push(core(if function == 48 { censored::kaplan_meier_at::<T>(t, &sv, &sc, below) } else { censored::kaplan_meier_quantile::<T>(t, &sv, &sc, below) })?.to_f64()); }
        51 => { let cdf = T::from_f64(a.one()?); let var = T::from_f64(a.one()?); let c = choice(a.one()?, &CENS, "censoring", PARAMS)?; let level = T::from_f64(a.one()?); a.done()?;
            let r = core(censored::kaplan_meier_interval::<T>(cdf, var, c, level))?; out.extend([r.low.to_f64(), r.high.to_f64()]); }
        52 => { let n = a.len()?; let x = conv::<T>(a.slice(n)?); let xd = flags(a.slice(n)?)?; let m = a.len()?; let y = conv::<T>(a.slice(m)?); let yd = flags(a.slice(m)?)?;
            let c = choice(a.one()?, &CENS, "censoring", PARAMS)?; let w = choice(a.one()?, &WEIGHTS, "weight", PARAMS)?; let alt = choice(a.one()?, &ALTS, "alternative", PARAMS)?; a.done()?;
            let mut order = vec![0_usize; n.saturating_add(m)]; let r = core(censored::logrank_test::<T>(&x, &xd, &y, &yd, c, w, alt, &mut order))?;
            out.extend([r.score.to_f64(), r.variance.to_f64(), r.statistic.to_f64(), r.p_value.to_f64()]); }
        53 => { let n = a.len()?; let x = conv::<T>(a.slice(n)?); let xd = flags(a.slice(n)?)?; let m = a.len()?; let y = conv::<T>(a.slice(m)?); let yd = flags(a.slice(m)?)?;
            let xc = choice(a.one()?, &CENS, "x_censoring", PARAMS)?; let yc = choice(a.one()?, &CENS, "y_censoring", PARAMS)?; let alt = choice(a.one()?, &ALTS, "alternative", PARAMS)?; a.done()?;
            let r = core(censored::generalized_kendall::<T>(&x, &xd, xc, &y, &yd, yc, alt))?;
            out.extend([r.tau.to_f64(), r.score.to_f64(), r.variance.to_f64(), r.statistic.to_f64(), r.p_value.to_f64()]); }
        _ => return bad("unknown function"),
    }
    Ok(())
}

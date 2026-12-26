//! Numbered calls 36 to 56: two-sample tests and statistics for data with upper limits.
//! Every argument is an f64; counts, flags and codes are whole numbers stored as f64.
use super::{Fault, Params, choice, count};
use ricemath_descriptive_stats::censored::{self, CensoredWeight, Censoring};
use ricemath_descriptive_stats::ecdf_tests as ecdf;
use ricemath_descriptive_stats::{
    Alternative, Error, Float, Method, RatioKind, RatioResult, Variances,
};
use ricemath_descriptive_stats_capi as capi;

/// First public number handled here (the numbers 36 to 60 belong to the histogram, fit and series members).
pub(crate) const FIRST: u32 = 61;
/// Difference between a public number (61 to 81) and the local number (36 to 53) used inside this module.
pub(crate) const SHIFT: u32 = FIRST - 36;
/// Names of the public numbers 61 to 81 in order (local numbers 36 to 56).
#[rustfmt::skip]
pub(crate) const NAMES: [&core::ffi::CStr; 21] = [
    c"kolmogorov_sf", c"kuiper_sf", c"kolmogorov_exact_sf", c"ks_one_sample", c"ks_two_sample", c"kuiper_one_sample",
    c"kuiper_two_sample", c"anderson_darling_sf", c"anderson_darling_sf_at", c"anderson_darling_one_sample",
    c"anderson_darling_k_sample", c"kaplan_meier", c"kaplan_meier_at", c"kaplan_meier_quantile", c"kaplan_meier_mean",
    c"kaplan_meier_interval", c"logrank_test", c"generalized_kendall", c"ratio_of_means", c"ratio_of_means_from_summary",
    c"ratio_of_means_paired",
];
const METHODS: [Method; 2] = [Method::Exact, Method::Asymptotic];
const ALTS: [Alternative; 3] = [
    Alternative::TwoSided,
    Alternative::Less,
    Alternative::Greater,
];
const VARS: [Variances; 2] = [Variances::Pooled, Variances::Welch];
const CENS: [Censoring; 2] = [Censoring::Right, Censoring::Left];
const WEIGHTS: [CensoredWeight; 2] = [CensoredWeight::Logrank, CensoredWeight::Gehan];
const PARAMS: Params = &[
    &["x", "cdf_values", "data", "values", "t", "variances"],
    &["y", "sizes", "detected", "steps_values"],
    &["method", "copies", "d", "n", "c"],
    &["alternative", "censoring", "weight", "level"],
    &[
        "scratch",
        "order",
        "steps_cdf",
        "below_first",
        "cdf",
        "variance",
    ],
    &[
        "x_detected",
        "y_detected",
        "x_censoring",
        "y_censoring",
        "p",
    ],
];

#[rustfmt::skip]
fn core<R>(r: Result<R, Error>) -> Result<R, Fault> { r.map_err(|e| Fault::Core(capi::fault_of(&e, PARAMS))) }
#[rustfmt::skip]
pub(crate) fn bad<R>(reason: &'static str) -> Result<R, Fault> { Err(Fault::BadCall(reason)) }
/// Cursor over the packed arguments.
pub(crate) struct Args<'a> {
    pub(crate) rest: &'a [f64],
}
#[rustfmt::skip]
impl<'a> Args<'a> {
    pub(crate) fn one(&mut self) -> Result<f64, Fault> { let (v, r) = self.rest.split_first().ok_or(Fault::BadCall("missing arguments"))?; self.rest = r; Ok(*v) }
    pub(crate) fn slice(&mut self, n: usize) -> Result<&'a [f64], Fault> { if n > self.rest.len() { return bad("short slice"); } let (a, b) = self.rest.split_at(n); self.rest = b; Ok(a) }
    pub(crate) fn len(&mut self) -> Result<usize, Fault> { count(self.one()?) }
    pub(crate) fn done(&self) -> Result<(), Fault> { if self.rest.is_empty() { Ok(()) } else { bad("too many arguments") } }
}
#[rustfmt::skip]
pub(crate) fn conv<T: Float>(v: &[f64]) -> Vec<T> { v.iter().map(|x| T::from_f64(*x)).collect() }
#[rustfmt::skip]
fn flags(v: &[f64]) -> Result<Vec<bool>, Fault> {
    v.iter().map(|x| if x.to_bits() == 0 { Ok(false) } else if x.to_bits() == 1.0_f64.to_bits() { Ok(true) } else { bad("a detected flag is 0 or 1") }).collect()
}
#[rustfmt::skip]
pub(crate) fn zeros<T: Float>(n: usize) -> Result<Vec<T>, Fault> {
    let mut v = Vec::new(); v.try_reserve_exact(n).map_err(|_| Fault::BadCall("workspace allocation failed"))?; v.resize(n, T::ZERO); Ok(v)
}
#[rustfmt::skip]
fn push_test<T: Float>(out: &mut Vec<f64>, r: ricemath_descriptive_stats::TestResult<T>) { out.extend([r.statistic.to_f64(), r.p_value.to_f64()]); }

#[rustfmt::skip]
/// Six numbers: ratio, df, t quantile, kind code (0 bounded, 1 outside, 2 at most, 3 at least, 4 unlimited), then two
/// numbers that depend on the kind; a limit that does not exist is NaN (never a finite number).
fn push_ratio<T: Float>(out: &mut Vec<f64>, r: RatioResult<T>) {
    let (code, a, b) = match r.kind {
        RatioKind::Bounded { lower, upper } => (0.0, lower.to_f64(), upper.to_f64()),
        RatioKind::Outside { up_to, from } => (1.0, up_to.to_f64(), from.to_f64()),
        RatioKind::AtMost(v) => (2.0, f64::NAN, v.to_f64()),
        RatioKind::AtLeast(v) => (3.0, v.to_f64(), f64::NAN),
        _ => (4.0, f64::NAN, f64::NAN),
    };
    out.extend([r.ratio.to_f64(), r.df.to_f64(), r.t_quantile.to_f64(), code, a, b]);
}

/// Run number `function` (36 to 56) on the packed arguments.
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
        54 => { let n = a.len()?; let x = conv::<T>(a.slice(n)?); let k = a.len()?; let y = conv::<T>(a.slice(k)?);
            let v = choice(a.one()?, &VARS, "variances", PARAMS)?; let c = T::from_f64(a.one()?); a.done()?; push_ratio(out, core(ricemath_descriptive_stats::ratio_of_means::<T>(&x, &y, v, c))?); }
        55 => { let m1 = T::from_f64(a.one()?); let s1 = T::from_f64(a.one()?); let n1 = a.len()?; let m2 = T::from_f64(a.one()?); let s2 = T::from_f64(a.one()?); let n2 = a.len()?;
            let v = choice(a.one()?, &VARS, "variances", PARAMS)?; let c = T::from_f64(a.one()?); a.done()?;
            push_ratio(out, core(ricemath_descriptive_stats::ratio_of_means_from_summary::<T>(m1, s1, n1, m2, s2, n2, v, c))?); }
        56 => { let n = a.len()?; let x = conv::<T>(a.slice(n)?); let k = a.len()?; let y = conv::<T>(a.slice(k)?); let c = T::from_f64(a.one()?); a.done()?;
            push_ratio(out, core(ricemath_descriptive_stats::ratio_of_means_paired::<T>(&x, &y, c))?); }
        _ => return bad("unknown function"),
    }
    Ok(())
}

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    const ECDF: &str = include_str!("../../tests/fixtures/ecdf_tests.tsv");
    const CENS_TSV: &str = include_str!("../../tests/fixtures/censored.tsv");
    fn rows(text: &str, kind: &str) -> Vec<Vec<String>> {
        text.lines().filter(|l| !l.starts_with('#')).map(|l| l.split('\t').map(str::to_owned).collect::<Vec<_>>()).filter(|r| r[0] == kind).collect()
    }
    fn frac(s: &str) -> f64 { let (a, b) = s.split_once('/').unwrap(); a.parse::<f64>().unwrap() / b.parse::<f64>().unwrap() }
    fn data(s: &str) -> (Vec<f64>, Vec<f64>) { s.split(',').map(|p| { let (v, f) = p.split_once(':').unwrap(); (v.parse::<f64>().unwrap(), f.parse::<f64>().unwrap()) }).unzip() }
    fn run(id: u32, args: &[f64]) -> Result<Vec<f64>, Fault> { let mut out = Vec::new(); call::<f64>(id, args, &mut out).map(|()| out) }
    fn n(v: usize) -> f64 { f64::from(u32::try_from(v).unwrap()) }
    #[test] fn exact_law_matches_the_reference_rows() {
        let rs = rows(ECDF, "ks_volume"); assert!(rs.len() >= 10);
        for r in rs { let got = run(38, &[r[1].parse().unwrap(), frac(&r[2])]).unwrap()[0]; let want: f64 = r[3].parse().unwrap(); assert!((1.0 - got - want).abs() < 1e-12, "{r:?}"); }
    }
    #[test] fn anderson_darling_sf_matches_the_reference_rows() {
        let rs = rows(ECDF, "ad_sf"); assert!(rs.len() >= 8);
        for r in rs { let got = run(43, &[r[2].parse().unwrap(), r[1].parse().unwrap()]).unwrap()[0]; let want: f64 = r[3].parse().unwrap(); assert!((got - want).abs() < 1e-8, "{r:?}"); }
    }
    #[test] fn kaplan_meier_matches_the_reference_rows() {
        let rs = rows(CENS_TSV, "km"); let mut seen = 0;
        for r in rs.iter().filter(|r| r[5] == "value[0]") {
            let (v, d) = data(&r[3]); let c = if r[2].starts_with("left") { 1.0 } else { 0.0 };
            let mut args = vec![n(v.len())]; args.extend(&v); args.extend(&d); args.push(c);
            let out = run(47, &args).unwrap(); let steps: usize = format!("{}", out[0]).parse().unwrap();
            for (j, field) in ["value", "cdf", "var"].iter().enumerate() { for i in 0..steps {
                let want: f64 = rs.iter().find(|q| q[1] == r[1] && q[5] == format!("{field}[{i}]")).unwrap()[6].parse().unwrap();
                let got = out[3 + j * steps + i]; assert!((got - want).abs() <= 1e-13 * (1.0 + want.abs()), "{} {field}[{i}]", r[1]); } }
            seen += 1;
        }
        assert!(seen > 0);
    }
    #[test] fn logrank_matches_the_reference_rows() {
        let rs = rows(CENS_TSV, "lr");
        for r in rs.iter().filter(|r| r[5] == "score") {
            let (x, xd) = data(&r[3]); let (y, yd) = data(&r[4]);
            let c = if r[2].starts_with("left") { 1.0 } else { 0.0 }; let w = if r[2].ends_with("gehan") { 1.0 } else { 0.0 };
            let mut args = vec![n(x.len())]; args.extend(&x); args.extend(&xd); args.push(n(y.len())); args.extend(&y); args.extend(&yd); args.extend([c, w, 0.0]);
            let out = run(52, &args).unwrap();
            for (i, f) in ["score", "variance", "statistic", "p_two"].iter().enumerate() {
                let want: f64 = rs.iter().find(|q| q[1] == r[1] && q[2] == r[2] && q[5] == *f).unwrap()[6].parse().unwrap();
                assert!((out[i] - want).abs() <= 1e-12 * (1.0 + want.abs()), "{} {f}", r[1]); }
        }
    }
    #[test] fn other_numbers_equal_the_core_bits() {
        let x = [1.25, 2.5, 4.75, 8.125, 0.5]; let y = [1.0, 3.0, 6.0, 7.0, 9.5, 2.25];
        let bits = |v: &[f64]| v.iter().map(|b| b.to_bits()).collect::<Vec<_>>();
        let two = |id: u32, extra: &[f64]| { let mut a = vec![n(x.len())]; a.extend(x); a.push(n(y.len())); a.extend(y); a.extend(extra); run(id, &a).unwrap() };
        let r = ecdf::ks_two_sample::<f64>(&x, &y, Method::Exact, &mut [0.0; 32]).unwrap(); assert_eq!(bits(&two(40, &[0.0])), bits(&[r.statistic, r.p_value]));
        let r = ecdf::ks_two_sample::<f64>(&x, &y, Method::Asymptotic, &mut [0.0; 32]).unwrap(); assert_eq!(bits(&two(40, &[1.0])), bits(&[r.statistic, r.p_value]));
        let r = ecdf::kuiper_two_sample::<f64>(&x, &y, &mut [0.0; 32]).unwrap(); assert_eq!(bits(&two(42, &[])), bits(&[r.statistic, r.p_value]));
        let u = [0.9, 0.1, 0.5, 0.3, 0.7]; let one = |id: u32, extra: &[f64]| { let mut a = vec![n(u.len())]; a.extend(u); a.extend(extra); run(id, &a).unwrap() };
        let r = ecdf::ks_one_sample::<f64>(&mut u.clone(), Method::Exact, &mut [0.0; 256]).unwrap(); assert_eq!(bits(&one(39, &[0.0])), bits(&[r.statistic, r.p_value]));
        let r = ecdf::kuiper_one_sample::<f64>(&mut u.clone()).unwrap(); assert_eq!(bits(&one(41, &[])), bits(&[r.statistic, r.p_value]));
        let r = ecdf::anderson_darling_one_sample::<f64>(&mut u.clone()).unwrap(); assert_eq!(bits(&one(45, &[])), bits(&[r.statistic, r.p_value]));
        assert_eq!(run(36, &[1.2]).unwrap()[0].to_bits(), ecdf::kolmogorov_sf::<f64>(1.2).unwrap().to_bits());
        assert_eq!(run(37, &[1.2]).unwrap()[0].to_bits(), ecdf::kuiper_sf::<f64>(1.2).unwrap().to_bits());
        assert_eq!(run(44, &[2.0, 3.0, 0.7]).unwrap()[0].to_bits(), ecdf::anderson_darling_sf_at::<f64>(2.0, 3_usize, 0.7).unwrap().to_bits());
        let all = [x.as_slice(), y.as_slice()].concat(); let r = ecdf::anderson_darling_k_sample::<f64>(&all, &[5, 6], &mut [0.0; 32]).unwrap();
        let mut a = vec![2.0, 5.0, 6.0]; a.extend(&all); assert_eq!(bits(&run(46, &a).unwrap()), bits(&[r.statistic, r.mean, r.variance, r.p_value]));
        let km = |extra: &[f64]| { let mut a = vec![5.0]; a.extend(x); a.extend([1.0, 1.0, 0.0, 1.0, 0.0]); a.extend(extra); a };
        let r = censored::kaplan_meier_mean::<f64>(&x, &[true, true, false, true, false], Censoring::Right, &mut [0; 5]).unwrap(); assert_eq!(bits(&run(50, &km(&[0.0])).unwrap()), bits(&[r.mean, r.variance, f64::from(u8::from(r.restricted))]));
        let r = censored::kaplan_meier_interval::<f64>(0.4, 0.02, Censoring::Right, 0.9).unwrap(); assert_eq!(bits(&run(51, &[0.4, 0.02, 0.0, 0.9]).unwrap()), bits(&[r.low, r.high]));
        let (sv, sc) = ([1.0, 2.0, 3.0], [0.2, 0.5, 0.9]); let st = |t: f64| vec![t, 0.0, 3.0, 1.0, 2.0, 3.0, 0.2, 0.5, 0.9];
        assert_eq!(run(48, &st(2.5)).unwrap()[0].to_bits(), censored::kaplan_meier_at::<f64>(2.5, &sv, &sc, 0.0).unwrap().to_bits());
        assert_eq!(run(49, &st(0.4)).unwrap()[0].to_bits(), censored::kaplan_meier_quantile::<f64>(0.4, &sv, &sc, 0.0).unwrap().to_bits());
        let (xd, yd) = ([true, true, false, true, false], [true, false, true, true, true]);
        let r = censored::generalized_kendall::<f64>(&x, &xd, Censoring::Right, &y[..5], &yd, Censoring::Right, Alternative::TwoSided).unwrap();
        assert_eq!(bits(&run(53, &[vec![5.0], x.to_vec(), vec![1.0, 1.0, 0.0, 1.0, 0.0], vec![5.0], y[..5].to_vec(), vec![1.0, 0.0, 1.0, 1.0, 1.0], vec![0.0, 0.0, 0.0]].concat()).unwrap()), bits(&[r.tau, r.score, r.variance, r.statistic, r.p_value]));
    }
    #[test] fn invalid_input_gives_an_error_and_clears_the_result() {
        for (id, args) in [(36, vec![f64::NAN]), (39, vec![2.0, 0.5, f64::NAN, 0.0]), (47, vec![2.0, 1.0, 2.0, 1.0, 2.0, 0.0]), (52, vec![1.0, 1.0, 1.0, 1.0, 1.0]), (53, vec![]), (40, vec![1.0, 1.0, 1.0, 1.0, 7.0])] {
            let mut out = vec![99.0]; assert!(call::<f64>(id, &args, &mut out).is_err(), "number {id}"); }
        let e = run(39, &[2.0, 0.5, f64::NAN, 0.0]); assert!(matches!(e, Err(Fault::Core(_))));
    }
}

//! Numbered calls 108 to 110: describe a sample, compare two groups and compare pairs, each in one record.
//! Every argument is an f64; a list is its length, then its values. A value that is absent is NaN.
use super::more::{Args, conv, zeros};
use super::{Fault, Params};
use ricemath_descriptive_stats::whole_task as w;
use ricemath_descriptive_stats::{Error, Float};
use ricemath_descriptive_stats_capi as capi;

/// First public number handled here.
pub(crate) const FIRST: u32 = 108;
/// Names of the public numbers 108 to 110 in order.
pub(crate) const NAMES: [&core::ffi::CStr; 3] =
    [c"describe_sample", c"compare_two_groups", c"compare_paired"];
const PARAMS: Params = &[
    &["data", "x", "before"],
    &["confidence", "y", "after"],
    &["work"],
];

#[rustfmt::skip]
fn core<R>(r: Result<R, Error>) -> Result<R, Fault> { r.map_err(|e| Fault::Core(capi::fault_of(&e, PARAMS))) }
#[rustfmt::skip]
fn to_real(n: usize) -> f64 { u32::try_from(n).map_or(f64::INFINITY, f64::from) }
#[rustfmt::skip]
fn absent<T: Float>(v: Option<T>) -> f64 { v.map_or(f64::NAN, Float::to_f64) }

/// Run number `function` (0 to 2 here) on the packed arguments.
///
/// # Errors
/// Returns `Fault::BadCall` for a malformed argument list and `Fault::Core` for a core error.
#[rustfmt::skip]
pub(crate) fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let mut a = Args { rest: args };
    let n = a.len()?; let x = conv::<T>(a.slice(n)?);
    match function {
        0 => { let c = T::from_f64(a.one()?); a.done()?; let mut work = zeros::<T>(n)?;
            let s = core(w::describe_sample(&x, c, &mut work))?;
            out.extend([to_real(s.count)]);
            out.extend([s.mean, s.variance, s.std_dev, s.std_error, s.mean_low, s.mean_high, s.smallest, s.q1, s.median, s.q3, s.largest, s.iqr].map(Float::to_f64));
            out.extend([absent(s.skewness), absent(s.kurtosis)]); }
        1 => { let k = a.len()?; let y = conv::<T>(a.slice(k)?); let c = T::from_f64(a.one()?); a.done()?;
            let s = core(w::compare_two_groups(&x, &y, c))?;
            out.extend([to_real(s.count_x), to_real(s.count_y)]);
            out.extend([s.mean_x, s.mean_y, s.difference, s.t, s.df, s.p_two_sided, s.difference_low, s.difference_high, s.cohen_d, s.hedges_g, s.g_low, s.g_high].map(Float::to_f64)); }
        2 => { let k = a.len()?; let y = conv::<T>(a.slice(k)?); let c = T::from_f64(a.one()?); a.done()?;
            let s = core(w::compare_paired(&x, &y, c))?;
            out.push(to_real(s.count));
            out.extend([s.mean_difference, s.sd_difference, s.t, s.df, s.p_two_sided, s.difference_low, s.difference_high, s.effect_dz, s.dz_low, s.dz_high].map(Float::to_f64)); }
        _ => return Err(Fault::BadCall("unknown function")),
    }
    for value in out { if value.is_nan() { *value = f64::NAN; } }
    Ok(())
}

//! Stateless C boundary for ricemath statistics.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
use ricemath_descriptive_stats::{Alternative, Error, Float};
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
/// Success.
pub const RM_STATS_OK: i32 = 0;
/// Invalid core input.
pub const RM_STATS_INVALID_INPUT: i32 = 1;
/// Valid inputs without a value.
pub const RM_STATS_NO_VALUE: i32 = 2;
/// Null required pointer.
pub const RM_STATS_NULL_POINTER: i32 = 3;
/// Caught internal panic.
pub const RM_STATS_PANIC: i32 = 4;
/// Unrecognized core error.
pub const RM_STATS_UNKNOWN_ERROR: i32 = 5;
/// Expected count is present.
pub const RM_STATS_DETAIL_EXPECTED: u32 = 1;
/// Found count is present.
pub const RM_STATS_DETAIL_FOUND: u32 = 2;
/// Index is present.
pub const RM_STATS_DETAIL_INDEX: u32 = 4;
/// Expected value is present.
pub const RM_STATS_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Found value is present.
pub const RM_STATS_DETAIL_FOUND_VALUE: u32 = 16;
/// Caller-owned error information; unset fields are zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[rustfmt::skip]
pub struct RmStatsErrorDetail {
    #[doc = "Encoded error."] pub code: i32,
    #[doc = "Presence bits of numeric fields."] pub set: u32,
    #[doc = "Expected count."] pub expected: u64,
    #[doc = "Found count."] pub found: u64,
    #[doc = "Failing index."] pub index: u64,
    #[doc = "Expected numeric value."] pub expected_value: f64,
    #[doc = "Found numeric value."] pub found_value: f64,
    #[doc = "Null-terminated argument name."] pub field: [c_char; 32],
    #[doc = "Null-terminated explanation."] pub reason: [c_char; 128],
}
impl Default for RmStatsErrorDetail {
    #[rustfmt::skip]
    fn default() -> Self {
        Self { code: 0, set: 0, expected: 0, found: 0, index: 0,
            expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128] }
    }
}
/// A mapped core or boundary failure, without stored state.
#[derive(Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}
impl Fault {
    fn new(code: i32, field: &'static str, reason: &'static str) -> Self {
        Self {
            code,
            field,
            reason,
        }
    }
    /// Construct the complete caller-owned detail.
    #[must_use]
    pub fn detail(&self) -> RmStatsErrorDetail {
        RmStatsErrorDetail {
            code: self.code,
            field: text(self.field),
            reason: text(self.reason),
            ..RmStatsErrorDetail::default()
        }
    }
}
fn text<const N: usize>(s: &str) -> [c_char; N] {
    let mut out = [0; N];
    let mut end = s.len().min(N.saturating_sub(1));
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    for (slot, byte) in out.iter_mut().zip(s.bytes()).take(end) {
        *slot = c_char::from_ne_bytes([byte]);
    }
    out
}
fn positioned(kind: i32, position: Option<usize>) -> i32 {
    position
        .and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_add(1))
        .and_then(|p| p.checked_mul(256))
        .and_then(|p| p.checked_add(kind))
        .unwrap_or(kind)
}
/// Encode the kind and the C parameter associated with a core error.
#[must_use]
pub fn error_code(e: &Error, params: &[&[&str]]) -> i32 {
    fault_of(e, params).code
}
/// Map a core error to a stateless fault; aliases associate names with parameters.
#[must_use]
#[rustfmt::skip]
pub fn fault_of(e: &Error, params: &[&[&str]]) -> Fault {
    let (kind, field, reason) = match e {
        Error::InvalidInput { name, reason } => (RM_STATS_INVALID_INPUT, *name, *reason),
        Error::NoValue { reason } => return Fault::new(RM_STATS_NO_VALUE, "", reason),
        _ => return Fault::new(RM_STATS_UNKNOWN_ERROR, "", "unknown core error"),
    };
    Fault::new(positioned(kind, params.iter().position(|names| names.contains(&field))), field, reason)
}
#[rustfmt::skip]
fn run<T>(pointers: &[(bool, &'static str)], call: impl FnOnce() -> Result<T, Fault>) -> Result<T, Fault> {
    if let Some((i, (_, name))) = pointers.iter().enumerate().find(|(_, (null, _))| *null) {
        return Err(Fault::new(positioned(RM_STATS_NULL_POINTER, Some(i)), name, "the pointer is null"));
    }
    #[cfg(feature = "std")]
    { std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)).unwrap_or_else(|_| Err(Fault::new(RM_STATS_PANIC, "", "the library had an internal error"))) }
    #[cfg(not(feature = "std"))]
    call()
}
unsafe fn put<T>(out: *mut T, value: T) {
    // SAFETY: the export contract guarantees a valid writable output, checked nonnull.
    unsafe {
        out.write(value);
    }
}
unsafe fn finish(result: Result<(), Fault>, detail: *mut RmStatsErrorDetail) -> i32 {
    let value = result
        .err()
        .map_or_else(RmStatsErrorDetail::default, |f| f.detail());
    if !detail.is_null() {
        // SAFETY: the export contract guarantees a valid writable detail or null.
        unsafe {
            detail.write(value);
        }
    }
    value.code
}
/// Double-precision statistic and unitless p-value.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsTestResult<T = f64> {
    /// Unitless correlation coefficient.
    pub statistic: T,
    /// Unitless p-value.
    pub p_value: T,
}
/// Single-precision statistic and unitless p-value.
pub type RmStatsTestResultF32 = RmStatsTestResult<f32>;
impl<T> From<ricemath_descriptive_stats::TestResult<T>> for RmStatsTestResult<T> {
    fn from(r: ricemath_descriptive_stats::TestResult<T>) -> Self {
        Self {
            statistic: r.statistic,
            p_value: r.p_value,
        }
    }
}
/// Result of a chi-square or G test: statistic, degrees of freedom, p-value, smallest expected count.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsCategorical<T = f64> {
    /// Unitless test statistic.
    pub statistic: T,
    /// Unitless degrees of freedom.
    pub df: T,
    /// Unitless p-value.
    pub p_value: T,
    /// Smallest expected count, in counts.
    pub min_expected: T,
}
/// Single-precision categorical test result.
pub type RmStatsCategoricalF32 = RmStatsCategorical<f32>;
/// Lower and upper bound of a confidence interval.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsInterval<T = f64> {
    /// Lower bound.
    pub lower: T,
    /// Upper bound.
    pub upper: T,
}
/// Single-precision interval.
pub type RmStatsIntervalF32 = RmStatsInterval<f32>;
/// The limits are the interval `lower <= r <= upper`.
pub const RM_STATS_RATIO_BOUNDED: i32 = 0;
/// The limits are two half-lines: `r <= up_to` and `r >= from`.
pub const RM_STATS_RATIO_OUTSIDE: i32 = 1;
/// The limit is one half-line `r <= upper`; the lower limit is absent.
pub const RM_STATS_RATIO_AT_MOST: i32 = 2;
/// The limit is one half-line `r >= lower`; the upper limit is absent.
pub const RM_STATS_RATIO_AT_LEAST: i32 = 3;
/// Every ratio is accepted; no limit exists.
pub const RM_STATS_RATIO_UNLIMITED: i32 = 4;
/// Ratio of two means with Fieller limits. A limit that does not exist is NaN and `kind` says which.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmStatsRatio<T = f64> {
    /// Estimate: mean of x over mean of y, unitless.
    pub ratio: T,
    /// Degrees of freedom, unitless.
    pub df: T,
    /// Student quantile used, unitless.
    pub t_quantile: T,
    /// Lower limit, or NaN when the kind has none.
    pub lower: T,
    /// Upper limit, or NaN when the kind has none.
    pub upper: T,
    /// End of the first half-line (kind outside), else NaN.
    pub up_to: T,
    /// Start of the second half-line (kind outside), else NaN.
    pub from: T,
    /// One of the `RM_STATS_RATIO_*` kinds.
    pub kind: i32,
}
/// Single-precision ratio result.
pub type RmStatsRatioF32 = RmStatsRatio<f32>;
/// Argument rules of every C function (the kinds of the `export!` lines):
/// `f64` is `double`; the float type `T` gives an f64 function and an `_f32` twin with `float`;
/// integers keep their width (`u64` is `uint64_t`, `usize` is `size_t`); a `bool` is `int32_t`, 0 or 1;
/// a slice is a pointer and a `size_t` length (empty: a non-null pointer and length 0);
/// a result struct is a `#[repr(C)]` mirror with a `From` of the core struct;
/// an `Option` result is the value and an `int32_t` flag; a `Vec` result is a caller buffer,
/// its capacity and a written count; a callback is a C function pointer with a `void *ctx`;
/// an enum without data is an `int32_t` code. A 2 by 2 table is 4 `uint64_t` values in row order.
/// Outputs come last, then `detail`.
#[rustfmt::skip]
macro_rules! abi {
    ($t:ty, input) => { *const $t }; ($t:ty, len) => { usize }; ($t:ty, option) => { i32 };
    ($t:ty, scalar) => { $t }; ($t:ty, out) => { *mut $t }; ($t:ty, scratch) => { *mut $t };
    ($t:ty, index) => { *mut usize };
    ($t:ty, ocount) => { *mut u64 };
    ($t:ty, line) => { *mut RmStatsLineFit<$t> }; ($t:ty, origin) => { *mut RmStatsOriginFit<$t> };
    ($t:ty, band) => { *mut RmStatsBand<$t> }; ($t:ty, summary) => { *mut RmStatsFitSummary<$t> };
    ($t:ty, sen) => { *mut RmStatsTheilSen<$t> };
    ($t:ty, sizes) => { *const usize };
    ($t:ty, ttest) => { *mut RmStatsTTestResult<$t> }; ($t:ty, anova) => { *mut RmStatsAnovaResult<$t> };
    ($t:ty, kruskal) => { *mut RmStatsKruskalWallisResult<$t> }; ($t:ty, ftest) => { *mut RmStatsFTestResult<$t> };
    ($t:ty, levene) => { *mut RmStatsLeveneResult<$t> }; ($t:ty, bartlett) => { *mut RmStatsBartlettResult<$t> };
    ($t:ty, flags) => { *const u8 };
    ($t:ty, adk) => { *mut RmStatsAdK<$t> }; ($t:ty, km) => { *mut RmStatsKaplanMeier<$t> };
    ($t:ty, kmmean) => { *mut RmStatsKaplanMeierMean<$t> }; ($t:ty, lr) => { *mut RmStatsLogrank<$t> };
    ($t:ty, ck) => { *mut RmStatsCensoredKendall<$t> };
    ($t:ty, table) => { *const u64 }; ($t:ty, pair) => { *mut RmStatsInterval<$t> };
    (f64, mom) => { *mut RmStatsMoments }; (f32, mom) => { *mut RmStatsMomentsF32 };
    (f64, momc) => { *const RmStatsMoments }; (f32, momc) => { *const RmStatsMomentsF32 };
    (f64, wgt) => { *mut RmStatsWeighted }; (f32, wgt) => { *mut RmStatsWeightedF32 };
    (f64, wgtc) => { *const RmStatsWeighted }; (f32, wgtc) => { *const RmStatsWeightedF32 };
    (f64, cov) => { *mut RmStatsCovariance }; (f32, cov) => { *mut RmStatsCovarianceF32 };
    (f64, covc) => { *const RmStatsCovariance }; (f32, covc) => { *const RmStatsCovarianceF32 };
    (f64, exp) => { *mut RmStatsExponential }; (f32, exp) => { *mut RmStatsExponentialF32 };
    (f64, expc) => { *const RmStatsExponential }; (f32, expc) => { *const RmStatsExponentialF32 };
    ($t:ty, ratio) => { *mut RmStatsRatio<$t> };
    ($t:ty, sample) => { *mut RmStatsSampleSummary<$t> }; ($t:ty, groups) => { *mut RmStatsGroupComparison<$t> };
    ($t:ty, paired) => { *mut RmStatsPairedComparison<$t> };
    (f64, hist) => { *mut RmStatsHistogram }; (f32, hist) => { *mut RmStatsHistogramF32 };
    (f64, histc) => { *const RmStatsHistogram }; (f32, histc) => { *const RmStatsHistogramF32 };
    (f64, sketch) => { *mut RmStatsSketch }; (f32, sketch) => { *mut RmStatsSketchF32 };
    (f64, sketchc) => { *const RmStatsSketch }; (f32, sketchc) => { *const RmStatsSketchF32 };
    ($t:ty, skq) => { *mut RmStatsSketchQuantile<$t> };
    ($t:ty, count) => { u64 }; ($t:ty, flagsout) => { *mut u8 }; ($t:ty, cat) => { *mut RmStatsCategorical<$t> };
    (f64, output) => { *mut RmStatsTestResult }; (f32, output) => { *mut RmStatsTestResultF32 };
}
#[rustfmt::skip]
macro_rules! null {
    ($p:ident, len) => { false };
    ($p:ident, count) => { false };
    ($p:ident, option) => { false };
    ($p:ident, scalar) => { false };
    ($p:ident, $kind:ident) => { $p.is_null() };
}
#[rustfmt::skip]
macro_rules! names {
    (sorted, $kind:ident) => { &["sorted", "data"] };
    (values, $kind:ident) => { &["values", "groups"] };
    (sizes, $kind:ident) => { &["sizes", "groups", "n"] };
    ($p:ident, $kind:ident) => { &[stringify!($p)] };
}
/// Calls an export body with the C arguments and the parameter names.
/// The bodies of more than eight C arguments take them as one tuple (see `packed!`);
/// the other bodies take them one by one.
macro_rules! call {
    (reject_x; $($rest:tt)*) => { call!(@tuple reject_x; $($rest)*) };
    (p_adjust_x; $($rest:tt)*) => { call!(@tuple p_adjust_x; $($rest)*) };
    (hist_weighted_density; $($rest:tt)*) => { call!(@tuple hist_weighted_density; $($rest)*) };
    (hist_equal_counts; $($rest:tt)*) => { call!(@tuple hist_equal_counts; $($rest)*) };
    (hist_density; $($rest:tt)*) => { call!(@tuple hist_density; $($rest)*) };
    (theil_sen_h; $($rest:tt)*) => { call!(@tuple theil_sen_h; $($rest)*) };
    (spearman_p; $($rest:tt)*) => { call!(@tuple spearman_p; $($rest)*) };
    (ks_two; $($rest:tt)*) => { call!(@tuple ks_two; $($rest)*) };
    (kuiper_two; $($rest:tt)*) => { call!(@tuple kuiper_two; $($rest)*) };
    (ad_k; $($rest:tt)*) => { call!(@tuple ad_k; $($rest)*) };
    (km; $($rest:tt)*) => { call!(@tuple km; $($rest)*) };
    (logrank; $($rest:tt)*) => { call!(@tuple logrank; $($rest)*) };
    (ratio_summary; $($rest:tt)*) => { call!(@tuple ratio_summary; $($rest)*) };
    (gkendall; $($rest:tt)*) => { call!(@tuple gkendall; $($rest)*) };
    (rank_sum; $($rest:tt)*) => { call!(@tuple rank_sum; $($rest)*) };
    (signed_rank; $($rest:tt)*) => { call!(@tuple signed_rank; $($rest)*) };
    (poly_fit_h; $($rest:tt)*) => { call!(@tuple poly_fit_h; $($rest)*) };
    (multi_fit_h; $($rest:tt)*) => { call!(@tuple multi_fit_h; $($rest)*) };
    (hist_equal_density; $($rest:tt)*) => { call!(@tuple hist_equal_density; $($rest)*) };
    (hist_weighted; $($rest:tt)*) => { call!(@tuple hist_weighted; $($rest)*) };
    (t_one; $($rest:tt)*) => { call!(@tuple t_one; $($rest)*) };
    (t_two; $($rest:tt)*) => { call!(@tuple t_two; $($rest)*) };
    (t_paired; $($rest:tt)*) => { call!(@tuple t_paired; $($rest)*) };
    (describe_x; $($rest:tt)*) => { call!(@tuple describe_x; $($rest)*) };
    (groups_x; $($rest:tt)*) => { call!(@tuple groups_x; $($rest)*) };
    (paired_x; $($rest:tt)*) => { call!(@tuple paired_x; $($rest)*) };
    (t_one_summary; $($rest:tt)*) => { call!(@tuple t_one_summary; $($rest)*) };
    (t_two_summary; $($rest:tt)*) => { call!(@tuple t_two_summary; $($rest)*) };
    (anova_run; $($rest:tt)*) => { call!(@tuple anova_run; $($rest)*) };
    (anova_summary; $($rest:tt)*) => { call!(@tuple anova_summary; $($rest)*) };
    (kruskal_run; $($rest:tt)*) => { call!(@tuple kruskal_run; $($rest)*) };
    (f_test; $($rest:tt)*) => { call!(@tuple f_test; $($rest)*) };
    (levene_run; $($rest:tt)*) => { call!(@tuple levene_run; $($rest)*) };
    (brown_run; $($rest:tt)*) => { call!(@tuple brown_run; $($rest)*) };
    (bartlett_run; $($rest:tt)*) => { call!(@tuple bartlett_run; $($rest)*) };
    (bartlett_summary; $($rest:tt)*) => { call!(@tuple bartlett_summary; $($rest)*) };
    (sketch_init; $($rest:tt)*) => { call!(@tuple sketch_init; $($rest)*) };
    (@tuple $body:ident; $($a:ident),*; $names:expr) => { $body(($($a,)*), $names) };
    ($body:ident; $($a:ident),*; $names:expr) => { $body($($a,)* $names) };
}
macro_rules! export {
    ($doc:literal, $name:ident, $name32:ident, ($($p:ident: $kind:ident),*), $body:ident) => {
        #[doc = $doc]
        /// # Safety
        /// Nonnull pointers must be aligned and valid for their stated lengths or output type.
        /// Writable outputs and detail must not overlap each other or the inputs. Detail may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($p: abi!(f64, $kind),)* detail: *mut RmStatsErrorDetail) -> i32 {
            let result = run(&[$((null!($p, $kind), stringify!($p))),*], || {
                // SAFETY: nulls were checked; caller guarantees valid, distinct buffers.
                unsafe { call!($body; $($p),*; &[ $(names!($p, $kind)),* ]) }
            });
            // SAFETY: caller guarantees writable detail or null.
            unsafe { finish(result, detail) }
        }
        #[doc = $doc]
        /// # Safety
        /// Nonnull pointers must be aligned and valid for their stated lengths or output type.
        /// Writable outputs and detail must not overlap each other or the inputs. Detail may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name32($($p: abi!(f32, $kind),)* detail: *mut RmStatsErrorDetail) -> i32 {
            let result = run(&[$((null!($p, $kind), stringify!($p))),*], || {
                // SAFETY: nulls were checked and the caller guarantees valid input slices.
                unsafe { call!($body; $($p),*; &[ $(names!($p, $kind)),* ]) }
            });
            // SAFETY: caller guarantees writable detail or null.
            unsafe { finish(result, detail) }
        }
    };
}
#[rustfmt::skip]
unsafe fn pearson<T: Float>(x: *const T, x_len: usize, y: *const T, y_len: usize, alternative: i32, out: *mut RmStatsTestResult<T>, params: &[&[&str]]) -> Result<(), Fault> {
    // SAFETY: checked nonnull; caller guarantees valid input memory and byte length.
    let x = unsafe { core::slice::from_raw_parts(x, x_len) };
    // SAFETY: checked nonnull; caller guarantees valid input memory and byte length.
    let y = unsafe { core::slice::from_raw_parts(y, y_len) };
    let alternative = match alternative {
        0 => Alternative::TwoSided, 1 => Alternative::Less, 2 => Alternative::Greater,
        _ => return Err(Fault::new(positioned(RM_STATS_INVALID_INPUT, Some(4)), "alternative", "must be 0, 1 or 2")),
    };
    let value = ricemath_descriptive_stats::correlation::pearson_test(x, y, alternative).map_err(|e| fault_of(&e, params))?;
    // SAFETY: caller guarantees a distinct writable output, checked nonnull.
    unsafe { put(out, RmStatsTestResult { statistic: value.statistic, p_value: value.p_value }); }
    Ok(())
}
export!("Pearson correlation and p-value, both unitless.", rm_stats_pearson_test, rm_stats_pearson_test_f32, (x: input, x_len: len, y: input, y_len: len, alternative: option, out: output), pearson);
type Params = &'static [&'static [&'static str]];
type ScratchFn<T> = fn(&[T], &[T], &mut [T]) -> Result<T, Error>;
unsafe fn view<'a, T>(p: *const T, n: usize) -> &'a [T] {
    // SAFETY: the export contract: nonnull, valid for n values.
    unsafe { core::slice::from_raw_parts(p, n) }
}
unsafe fn view_mut<'a, T>(p: *mut T, n: usize) -> &'a mut [T] {
    // SAFETY: the export contract: nonnull, valid for n values, not aliased.
    unsafe { core::slice::from_raw_parts_mut(p, n) }
}
/// A C input slice: a pointer and its length in values.
#[derive(Clone, Copy)]
struct In<T> {
    /// First value; nonnull by the export contract.
    p: *const T,
    /// Number of values.
    n: usize,
}
impl<T> In<T> {
    /// The slice of the pointer and length.
    unsafe fn get<'a>(self) -> &'a [T] {
        // SAFETY: the export contract: nonnull, valid for n values.
        unsafe { view(self.p, self.n) }
    }
}
/// A C scratch slice: a writable pointer and its length in values.
#[derive(Clone, Copy)]
struct Scratch<T> {
    /// First value; nonnull by the export contract.
    p: *mut T,
    /// Number of values.
    n: usize,
}
impl<T> Scratch<T> {
    /// The writable slice of the pointer and length.
    unsafe fn get<'a>(self) -> &'a mut [T] {
        // SAFETY: the export contract: nonnull, valid for n values, not aliased.
        unsafe { view_mut(self.p, self.n) }
    }
}
fn choice<E: Copy>(v: i32, all: &[E], name: &'static str, params: Params) -> Result<E, Fault> {
    let at = params.iter().position(|n| n.contains(&name));
    usize::try_from(v)
        .ok()
        .and_then(|i| all.get(i))
        .copied()
        .ok_or_else(|| {
            Fault::new(
                positioned(RM_STATS_INVALID_INPUT, at),
                name,
                "is not a valid code",
            )
        })
}
fn alt(v: i32, params: Params) -> Result<Alternative, Fault> {
    choice(
        v,
        &[
            Alternative::TwoSided,
            Alternative::Less,
            Alternative::Greater,
        ],
        "alternative",
        params,
    )
}
#[rustfmt::skip]
unsafe fn pair<T: Float>(x: *const T, xn: usize, y: *const T, yn: usize, out: *mut T, f: fn(&[T], &[T]) -> Result<T, Error>, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let (x, y) = (unsafe { view(x, xn) }, unsafe { view(y, yn) });
    let v = f(x, y).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn pair_scratch<T: Float>(x: In<T>, y: In<T>, s: Scratch<T>, out: *mut T, f: ScratchFn<T>, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let (x, y) = (unsafe { x.get() }, unsafe { y.get() });
    // SAFETY: the export contract.
    let s = unsafe { s.get() };
    let v = f(x, y, s).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn one<T: Float>(d: *const T, n: usize, out: *mut T, f: fn(&[T]) -> Result<T, Error>, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let d = unsafe { view(d, n) };
    let v = f(d).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn biased<T: Float>(d: *const T, n: usize, bias: i32, out: *mut T, f: fn(&[T], Bias) -> Result<T, Error>, params: Params) -> Result<(), Fault> {
    let bias = choice(bias, &[Bias::Biased, Bias::Corrected], "bias", params)?;
    // SAFETY: the export contract.
    let d = unsafe { view(d, n) };
    let v = f(d, bias).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v) };
    Ok(())
}
macro_rules! via {
    ($name:ident, $helper:ident, $f:path, ($($p:ident: $t:ty),*)) => {
        unsafe fn $name<T: Float>($($p: $t,)* params: Params) -> Result<(), Fault> {
            // SAFETY: forwards the export contract unchanged.
            unsafe { $helper($($p,)* $f, params) }
        }
    };
}
/// Packs the positional C arguments into slices and codes for a helper that takes them grouped.
macro_rules! packed {
    ($name:ident, $helper:ident, ($($p:ident: $t:ty),*), ($($arg:expr),*)) => {
        unsafe fn $name<T: Float>($($p: $t,)* params: Params) -> Result<(), Fault> {
            // SAFETY: forwards the export contract unchanged.
            unsafe { $helper($($arg,)* params) }
        }
    };
    // The C arguments come as one tuple, from `export!` with `tuple`.
    (tuple $name:ident, $helper:ident, ($($p:ident: $t:ty),*), ($($arg:expr),*)) => {
        unsafe fn $name<T: Float>(($($p,)*): ($($t,)*), params: Params) -> Result<(), Fault> {
            // SAFETY: forwards the export contract unchanged.
            unsafe { $helper($($arg,)* params) }
        }
    };
}
#[rustfmt::skip]
mod counts {
    use super::{Fault, Float, In, Params, RM_STATS_INVALID_INPUT, RmStatsCategorical, RmStatsTestResult, Scratch, choice, fault_of, positioned, put, view, view_mut};
    use ricemath_descriptive_stats::{AdjustMethod, CategoricalTest, categorical as ca, p_adjust as pa};
    impl<T> From<CategoricalTest<T>> for RmStatsCategorical<T> {
        fn from(r: CategoricalTest<T>) -> Self {
            Self { statistic: r.statistic, df: r.df, p_value: r.p_value, min_expected: r.min_expected }
        }
    }
    const METHODS: [AdjustMethod; 7] = [
        AdjustMethod::Bonferroni, AdjustMethod::Sidak, AdjustMethod::Holm, AdjustMethod::HolmSidak,
        AdjustMethod::Hochberg, AdjustMethod::BenjaminiHochberg, AdjustMethod::BenjaminiYekutieli,
    ];
    fn flag(v: i32, name: &'static str, params: Params) -> Result<bool, Fault> {
        match v {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(Fault::new(positioned(RM_STATS_INVALID_INPUT, params.iter().position(|n| n.contains(&name))), name, "must be 0 or 1")),
        }
    }
    unsafe fn grid<'a>(table: *const u64, rows: usize, cols: usize, params: Params) -> Result<&'a [u64], Fault> {
        let n = rows.checked_mul(cols).filter(|n| isize::try_from(n.saturating_mul(8)).is_ok())
            .ok_or_else(|| Fault::new(positioned(RM_STATS_INVALID_INPUT, params.iter().position(|n| n.contains(&"rows"))), "rows", "the table is too large"))?;
        // SAFETY: the export contract: nonnull, rows * cols values.
        Ok(unsafe { view(table, n) })
    }
    pub(super) unsafe fn gof<T: Float>(o: *const u64, on: usize, e: *const T, en: usize, k: usize, out: *mut RmStatsCategorical<T>, params: Params) -> Result<(), Fault> {
        // SAFETY: the export contract.
        let (o, e) = (unsafe { view(o, on) }, unsafe { view(e, en) });
        let v = ca::chi_square_gof(o, e, k).map_err(|x| fault_of(&x, params))?;
        // SAFETY: the export contract.
        unsafe { put(out, v.into()) };
        Ok(())
    }
    pub(super) unsafe fn g_gof<T: Float>(o: *const u64, on: usize, e: *const T, en: usize, k: usize, out: *mut RmStatsCategorical<T>, params: Params) -> Result<(), Fault> {
        // SAFETY: the export contract.
        let (o, e) = (unsafe { view(o, on) }, unsafe { view(e, en) });
        let v = ca::g_test_gof(o, e, k).map_err(|x| fault_of(&x, params))?;
        // SAFETY: the export contract.
        unsafe { put(out, v.into()) };
        Ok(())
    }
    pub(super) unsafe fn gof_uniform<T: Float>(o: *const u64, on: usize, out: *mut RmStatsCategorical<T>, params: Params) -> Result<(), Fault> {
        // SAFETY: the export contract.
        let o = unsafe { view(o, on) };
        let v = ca::chi_square_gof_uniform(o).map_err(|x| fault_of(&x, params))?;
        // SAFETY: the export contract.
        unsafe { put(out, v.into()) };
        Ok(())
    }
    pub(super) unsafe fn independence<T: Float>(t: *const u64, r: usize, c: usize, yates: i32, out: *mut RmStatsCategorical<T>, params: Params) -> Result<(), Fault> {
        let y = flag(yates, "yates", params)?;
        // SAFETY: the export contract.
        let t = unsafe { grid(t, r, c, params) }?;
        let v = ca::chi_square_independence(t, r, c, y).map_err(|x| fault_of(&x, params))?;
        // SAFETY: the export contract.
        unsafe { put(out, v.into()) };
        Ok(())
    }
    pub(super) unsafe fn g_independence<T: Float>(t: *const u64, r: usize, c: usize, out: *mut RmStatsCategorical<T>, params: Params) -> Result<(), Fault> {
        // SAFETY: the export contract.
        let t = unsafe { grid(t, r, c, params) }?;
        let v = ca::g_test_independence(t, r, c).map_err(|x| fault_of(&x, params))?;
        // SAFETY: the export contract.
        unsafe { put(out, v.into()) };
        Ok(())
    }
    pub(super) unsafe fn cramers<T: Float>(t: *const u64, r: usize, c: usize, out: *mut T, params: Params) -> Result<(), Fault> {
        // SAFETY: the export contract.
        let t = unsafe { grid(t, r, c, params) }?;
        let v = ca::cramers_v(t, r, c).map_err(|x| fault_of(&x, params))?;
        // SAFETY: the export contract.
        unsafe { put(out, v) };
        Ok(())
    }
    pub(super) unsafe fn expected<T: Float>(t: *const u64, r: usize, c: usize, o: *mut T, on: usize, params: Params) -> Result<(), Fault> {
        // SAFETY: the export contract.
        let t = unsafe { grid(t, r, c, params) }?;
        // SAFETY: the export contract.
        let o = unsafe { view_mut(o, on) };
        ca::expected_counts(t, r, c, o).map_err(|x| fault_of(&x, params))
    }
    pub(super) unsafe fn phi<T: Float>(a: u64, b: u64, c: u64, d: u64, out: *mut T, params: Params) -> Result<(), Fault> {
        let v = ca::phi_coefficient(a, b, c, d).map_err(|x| fault_of(&x, params))?;
        // SAFETY: the export contract.
        unsafe { put(out, v) };
        Ok(())
    }
    pub(super) unsafe fn mcnemar<T: Float>(b: u64, c: u64, exact: i32, out: *mut RmStatsTestResult<T>, params: Params) -> Result<(), Fault> {
        let x = flag(exact, "exact", params)?;
        let v = ca::mcnemar(b, c, x).map_err(|e| fault_of(&e, params))?;
        // SAFETY: the export contract.
        unsafe { put(out, v.into()) };
        Ok(())
    }
    pub(super) unsafe fn p_adjust_c<T: Float>(p: In<T>, m: i32, o: Scratch<T>, w: Scratch<usize>, params: Params) -> Result<(), Fault> {
        let m = choice(m, &METHODS, "method", params)?;
        // SAFETY: the export contract.
        let (p, o, w) = (unsafe { p.get() }, unsafe { o.get() }, unsafe { w.get() });
        pa::p_adjust(p, m, o, w).map_err(|x| fault_of(&x, params))
    }
    pub(super) unsafe fn reject_c<T: Float>(p: In<T>, alpha: T, m: i32, f: Scratch<u8>, w: Scratch<usize>, count: *mut usize, params: Params) -> Result<(), Fault> {
        let m = choice(m, &METHODS, "method", params)?;
        // SAFETY: the export contract.
        let (p, f, w) = (unsafe { p.get() }, unsafe { f.get() }, unsafe { w.get() });
        f.fill(0);
        // SAFETY: every byte is 0 now, a valid bool; u8 and bool have the same size and alignment.
        let flags = unsafe { view_mut(f.as_mut_ptr().cast::<bool>(), f.len()) };
        let n = pa::reject(p, alpha, m, flags, w).map_err(|x| fault_of(&x, params))?;
        // SAFETY: the export contract.
        unsafe { put(count, n) };
        Ok(())
    }
}
use counts::{
    cramers, expected, g_gof, g_independence, gof, gof_uniform, independence, mcnemar, p_adjust_c,
    phi, reject_c,
};
packed!(tuple p_adjust_x, p_adjust_c, (p: *const T, pn: usize, m: i32, o: *mut T, on: usize, w: *mut usize, wn: usize), (In { p, n: pn }, m, Scratch { p: o, n: on }, Scratch { p: w, n: wn }));
packed!(tuple reject_x, reject_c, (p: *const T, pn: usize, alpha: T, m: i32, f: *mut u8, fnn: usize, w: *mut usize, wn: usize, count: *mut usize), (In { p, n: pn }, alpha, m, Scratch { p: f, n: fnn }, Scratch { p: w, n: wn }, count));
export!("Chi-square goodness of fit of counts to expected counts.", rm_stats_chi_square_gof, rm_stats_chi_square_gof_f32, (observed: table, observed_len: len, expected: input, expected_len: len, estimated_parameters: len, out: cat), gof);
export!("Chi-square goodness of fit of counts to equal expected counts.", rm_stats_chi_square_gof_uniform, rm_stats_chi_square_gof_uniform_f32, (observed: table, observed_len: len, out: cat), gof_uniform);
export!("Chi-square test of independence of a row-major table, with an optional Yates correction (0 or 1).", rm_stats_chi_square_independence, rm_stats_chi_square_independence_f32, (table: table, rows: len, cols: len, yates: option, out: cat), independence);
export!("Expected counts of a row-major table; out holds rows times cols values.", rm_stats_expected_counts, rm_stats_expected_counts_f32, (table: table, rows: len, cols: len, out: scratch, out_len: len), expected);
export!("G test of goodness of fit of counts to expected counts.", rm_stats_g_test_gof, rm_stats_g_test_gof_f32, (observed: table, observed_len: len, expected: input, expected_len: len, estimated_parameters: len, out: cat), g_gof);
export!("G test of independence of a row-major table.", rm_stats_g_test_independence, rm_stats_g_test_independence_f32, (table: table, rows: len, cols: len, out: cat), g_independence);
export!("Cramer's V of a row-major table, unitless.", rm_stats_cramers_v, rm_stats_cramers_v_f32, (table: table, rows: len, cols: len, out: out), cramers);
export!("Phi coefficient of a 2 by 2 table given as a, b, c, d counts, unitless.", rm_stats_phi_coefficient, rm_stats_phi_coefficient_f32, (a: count, b: count, c: count, d: count, out: out), phi);
export!("Paired-count test of the discordant counts b and c; exact is 0 or 1.", rm_stats_mcnemar, rm_stats_mcnemar_f32, (b: count, c: count, exact: option, out: output), mcnemar);
export!("Adjusted p-values; method is a code 0 to 6: bonferroni, sidak, holm, holm-sidak, hochberg, bh, by.", rm_stats_p_adjust, rm_stats_p_adjust_f32, (p: input, p_len: len, method: option, out: scratch, out_len: len, work: index, work_len: len), p_adjust_x);
export!("Rejection flags (0 or 1 bytes) at level alpha; count is the number rejected.", rm_stats_reject, rm_stats_reject_f32, (p: input, p_len: len, alpha: scalar, method: option, flags: flagsout, flags_len: len, work: index, work_len: len, count: index), reject_x);
use ricemath_descriptive_stats::{Bias, Method, correlation as co, moments as mo};
via!(pearson_r, pair, co::pearson, (x: *const T, xn: usize, y: *const T, yn: usize, out: *mut T));
via!(kendall, pair, co::kendall_tau_b, (x: *const T, xn: usize, y: *const T, yn: usize, out: *mut T));
packed!(spearman_r, pair_scratch, (x: *const T, xn: usize, y: *const T, yn: usize, s: *mut T, sn: usize, out: *mut T), (In { p: x, n: xn }, In { p: y, n: yn }, Scratch { p: s, n: sn }, out, co::spearman));
packed!(kendall_merge, pair_scratch, (x: *const T, xn: usize, y: *const T, yn: usize, s: *mut T, sn: usize, out: *mut T), (In { p: x, n: xn }, In { p: y, n: yn }, Scratch { p: s, n: sn }, out, co::kendall_tau_b_merge));
via!(mean, one, mo::mean, (d: *const T, n: usize, out: *mut T));
via!(variance, biased, mo::variance, (d: *const T, n: usize, bias: i32, out: *mut T));
via!(skewness, biased, mo::skewness, (d: *const T, n: usize, bias: i32, out: *mut T));
via!(kurtosis, biased, mo::kurtosis, (d: *const T, n: usize, bias: i32, out: *mut T));
via!(weighted_mean, pair, mo::weighted_mean, (x: *const T, xn: usize, y: *const T, yn: usize, out: *mut T));
via!(weighted_variance, pair, mo::weighted_variance, (x: *const T, xn: usize, y: *const T, yn: usize, out: *mut T));
via!(weighted_frequency, pair, mo::weighted_variance_frequency, (x: *const T, xn: usize, y: *const T, yn: usize, out: *mut T));
via!(weighted_reliability, pair, mo::weighted_variance_reliability, (x: *const T, xn: usize, y: *const T, yn: usize, out: *mut T));
#[rustfmt::skip]
unsafe fn spearman_p_in<T: Float>(x: In<T>, y: In<T>, a: i32, s: Scratch<T>, out: *mut RmStatsTestResult<T>, params: Params) -> Result<(), Fault> {
    let a = alt(a, params)?;
    // SAFETY: the export contract.
    let (x, y) = (unsafe { x.get() }, unsafe { y.get() });
    // SAFETY: the export contract.
    let s = unsafe { s.get() };
    let v = co::spearman_test(x, y, a, s).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v.into()) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn rank_sum_in<T: Float>(x: In<T>, y: In<T>, [a, m, c]: [i32; 3], s: Scratch<T>, out: *mut RmStatsTestResult<T>, params: Params) -> Result<(), Fault> {
    let a = alt(a, params)?;
    let m = choice(m, &[Method::Exact, Method::Asymptotic], "method", params)?;
    let c = choice(c, &[false, true], "continuity", params)?;
    // SAFETY: the export contract.
    let (x, y) = (unsafe { x.get() }, unsafe { y.get() });
    // SAFETY: the export contract.
    let s = unsafe { s.get() };
    let v = ricemath_descriptive_stats::mann_whitney::mann_whitney(x, y, a, m, c, s).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v.into()) };
    Ok(())
}
unsafe fn cells(table: *const u64) -> [[u64; 2]; 2] {
    // SAFETY: the export contract: nonnull, 4 values.
    let t = unsafe { view(table, 4) };
    let &[a, b, c, d] = t else { return [[0; 2]; 2] };
    [[a, b], [c, d]]
}
#[rustfmt::skip]
unsafe fn fisher<T: Float>(table: *const u64, a: i32, out: *mut RmStatsTestResult<T>, params: Params) -> Result<(), Fault> {
    let a = alt(a, params)?;
    // SAFETY: the export contract.
    let table = unsafe { cells(table) };
    let v = ricemath_descriptive_stats::fisher::fisher_exact(table, a).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v.into()) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn odds_ratio<T: Float>(table: *const u64, out: *mut T, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let table = unsafe { cells(table) };
    let v = ricemath_descriptive_stats::fisher::fisher_conditional_odds_ratio(table).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn odds_interval<T: Float>(table: *const u64, confidence: T, a: i32, out: *mut RmStatsInterval<T>, params: Params) -> Result<(), Fault> {
    let a = alt(a, params)?;
    // SAFETY: the export contract.
    let table = unsafe { cells(table) };
    let (lower, upper) = ricemath_descriptive_stats::fisher::fisher_odds_ratio_interval(table, confidence, a).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, RmStatsInterval { lower, upper }) };
    Ok(())
}
packed!(tuple spearman_p, spearman_p_in, (x: *const T, xn: usize, y: *const T, yn: usize, a: i32, s: *mut T, sn: usize, out: *mut RmStatsTestResult<T>), (In { p: x, n: xn }, In { p: y, n: yn }, a, Scratch { p: s, n: sn }, out));
export!("Spearman correlation and p-value, both unitless.", rm_stats_spearman_test, rm_stats_spearman_test_f32, (x: input, x_len: len, y: input, y_len: len, alternative: option, scratch: scratch, scratch_len: len, out: output), spearman_p);
export!("Pearson correlation, unitless.", rm_stats_pearson, rm_stats_pearson_f32, (x: input, x_len: len, y: input, y_len: len, out: out), pearson_r);
export!("Spearman rank correlation, unitless.", rm_stats_spearman, rm_stats_spearman_f32, (x: input, x_len: len, y: input, y_len: len, scratch: scratch, scratch_len: len, out: out), spearman_r);
export!("Kendall tau-b, unitless.", rm_stats_kendall_tau_b, rm_stats_kendall_tau_b_f32, (x: input, x_len: len, y: input, y_len: len, out: out), kendall);
export!("Kendall tau-b by merge counting, unitless.", rm_stats_kendall_tau_b_merge, rm_stats_kendall_tau_b_merge_f32, (x: input, x_len: len, y: input, y_len: len, scratch: scratch, scratch_len: len, out: out), kendall_merge);
export!("Fisher exact test of a 2 by 2 table: odds ratio and p-value.", rm_stats_fisher_exact, rm_stats_fisher_exact_f32, (table: table, alternative: option, out: output), fisher);
export!("Conditional odds ratio of a 2 by 2 table, unitless.", rm_stats_fisher_conditional_odds_ratio, rm_stats_fisher_conditional_odds_ratio_f32, (table: table, out: out), odds_ratio);
export!("Odds ratio interval of a 2 by 2 table, unitless.", rm_stats_fisher_odds_ratio_interval, rm_stats_fisher_odds_ratio_interval_f32, (table: table, confidence: scalar, alternative: option, out: pair), odds_interval);
packed!(tuple rank_sum, rank_sum_in, (x: *const T, xn: usize, y: *const T, yn: usize, a: i32, m: i32, c: i32, s: *mut T, sn: usize, out: *mut RmStatsTestResult<T>), (In { p: x, n: xn }, In { p: y, n: yn }, [a, m, c], Scratch { p: s, n: sn }, out));
export!("Mann-Whitney U statistic and p-value.", rm_stats_mann_whitney, rm_stats_mann_whitney_f32, (x: input, x_len: len, y: input, y_len: len, alternative: option, method: option, continuity: option, scratch: scratch, scratch_len: len, out: output), rank_sum);
export!("Arithmetic mean, in the unit of the data.", rm_stats_mean, rm_stats_mean_f32, (data: input, data_len: len, out: out), mean);
export!("Variance, in the squared unit of the data.", rm_stats_variance, rm_stats_variance_f32, (data: input, data_len: len, bias: option, out: out), variance);
export!("Skewness, unitless.", rm_stats_skewness, rm_stats_skewness_f32, (data: input, data_len: len, bias: option, out: out), skewness);
export!("Excess kurtosis, unitless.", rm_stats_kurtosis, rm_stats_kurtosis_f32, (data: input, data_len: len, bias: option, out: out), kurtosis);
export!("Weighted mean, in the unit of the data.", rm_stats_weighted_mean, rm_stats_weighted_mean_f32, (data: input, data_len: len, weights: input, weights_len: len, out: out), weighted_mean);
export!("Weighted variance, in the squared unit of the data.", rm_stats_weighted_variance, rm_stats_weighted_variance_f32, (data: input, data_len: len, weights: input, weights_len: len, out: out), weighted_variance);
export!("Frequency-weighted variance, in the squared unit of the data.", rm_stats_weighted_variance_frequency, rm_stats_weighted_variance_frequency_f32, (data: input, data_len: len, weights: input, weights_len: len, out: out), weighted_frequency);
export!("Reliability-weighted variance, in the squared unit of the data.", rm_stats_weighted_variance_reliability, rm_stats_weighted_variance_reliability_f32, (data: input, data_len: len, weights: input, weights_len: len, out: out), weighted_reliability);
use ricemath_descriptive_stats::{
    QuantileType, TieMethod, ZeroMethod, location as lo, order as od, quantile as qu, scale as sc,
};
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
/// Ends one helper: map the core result, then write the value.
#[rustfmt::skip]
unsafe fn emit<T>(r: Result<T, Error>, out: *mut T, params: Params) -> Result<(), Fault> {
    let v = r.map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn sort_h<T: Float>(d: *mut T, n: usize, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let d = unsafe { view_mut(d, n) };
    od::sort_values(d).map_err(|e| fault_of(&e, params))
}
#[rustfmt::skip]
unsafe fn median_h<T: Float>(d: *mut T, n: usize, out: *mut T, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let d = unsafe { view_mut(d, n) };
    // SAFETY: the export contract.
    unsafe { emit(od::median(d), out, params) }
}
#[rustfmt::skip]
unsafe fn rank_h<T: Float>(d: *const T, n: usize, m: i32, o: *mut usize, on: usize, rn: usize, out: *mut T, params: Params) -> Result<(), Fault> {
    let m = choice(m, &[TieMethod::Average, TieMethod::Min, TieMethod::Max, TieMethod::Dense, TieMethod::Ordinal], "method", params)?;
    // SAFETY: the export contract.
    let d = unsafe { view(d, n) };
    // SAFETY: the export contract.
    let o = unsafe { view_mut(o, on) };
    // SAFETY: the export contract.
    let r = unsafe { view_mut(out, rn) };
    od::rank(d, m, o, r).map_err(|e| fault_of(&e, params))
}
#[rustfmt::skip]
unsafe fn trimmed<T: Float>(d: *mut T, n: usize, p: T, out: *mut T, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let d = unsafe { view_mut(d, n) };
    // SAFETY: the export contract.
    unsafe { emit(lo::trimmed_mean(d, p), out, params) }
}
#[rustfmt::skip]
unsafe fn winsorized<T: Float>(d: *mut T, n: usize, p: T, out: *mut T, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let d = unsafe { view_mut(d, n) };
    // SAFETY: the export contract.
    unsafe { emit(lo::winsorized_mean(d, p), out, params) }
}
#[rustfmt::skip]
unsafe fn keep_scratch<T: Float>(d: *const T, n: usize, s: *mut T, sn: usize, out: *mut T, f: fn(&[T], &mut [T]) -> Result<T, Error>, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let d = unsafe { view(d, n) };
    // SAFETY: the export contract.
    let s = unsafe { view_mut(s, sn) };
    // SAFETY: the export contract.
    unsafe { emit(f(d, s), out, params) }
}
#[rustfmt::skip]
unsafe fn edit_scratch<T: Float>(d: *mut T, n: usize, s: *mut T, sn: usize, out: *mut T, f: fn(&mut [T], &mut [T]) -> Result<T, Error>, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let d = unsafe { view_mut(d, n) };
    // SAFETY: the export contract.
    let s = unsafe { view_mut(s, sn) };
    // SAFETY: the export contract.
    unsafe { emit(f(d, s), out, params) }
}
via!(hl, keep_scratch, lo::hodges_lehmann, (d: *const T, n: usize, s: *mut T, sn: usize, out: *mut T));
via!(sn_h, keep_scratch, sc::sn, (d: *const T, n: usize, s: *mut T, sn: usize, out: *mut T));
via!(qn_h, keep_scratch, sc::qn, (d: *const T, n: usize, s: *mut T, sn: usize, out: *mut T));
packed!(hl_shift, pair_scratch, (x: *const T, xn: usize, y: *const T, yn: usize, s: *mut T, sn: usize, out: *mut T), (In { p: x, n: xn }, In { p: y, n: yn }, Scratch { p: s, n: sn }, out, lo::hodges_lehmann_shift));
via!(mad_h, edit_scratch, sc::mad, (d: *mut T, n: usize, s: *mut T, sn: usize, out: *mut T));
via!(mad_normal_h, edit_scratch, sc::mad_normal, (d: *mut T, n: usize, s: *mut T, sn: usize, out: *mut T));
#[rustfmt::skip]
unsafe fn quantile_h<T: Float>(d: *mut T, n: usize, p: T, k: i32, out: *mut T, params: Params) -> Result<(), Fault> {
    let k = choice(k, &KINDS, "kind", params)?;
    // SAFETY: the export contract.
    let d = unsafe { view_mut(d, n) };
    // SAFETY: the export contract.
    unsafe { emit(qu::quantile(d, p, k), out, params) }
}
#[rustfmt::skip]
unsafe fn quantile_sorted_h<T: Float>(d: *const T, n: usize, p: T, k: i32, out: *mut T, params: Params) -> Result<(), Fault> {
    let k = choice(k, &KINDS, "kind", params)?;
    // SAFETY: the export contract.
    let d = unsafe { view(d, n) };
    // SAFETY: the export contract.
    unsafe { emit(qu::quantile_sorted(d, p, k), out, params) }
}
#[rustfmt::skip]
unsafe fn iqr_h<T: Float>(d: *mut T, n: usize, k: i32, out: *mut T, params: Params) -> Result<(), Fault> {
    let k = choice(k, &KINDS, "kind", params)?;
    // SAFETY: the export contract.
    let d = unsafe { view_mut(d, n) };
    // SAFETY: the export contract.
    unsafe { emit(qu::iqr(d, k), out, params) }
}
#[rustfmt::skip]
unsafe fn wquantile<T: Float>(d: *mut T, n: usize, w: *mut T, wn: usize, p: T, out: *mut T, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let d = unsafe { view_mut(d, n) };
    // SAFETY: the export contract.
    let w = unsafe { view_mut(w, wn) };
    // SAFETY: the export contract.
    unsafe { emit(qu::weighted_quantile(d, w, p), out, params) }
}
#[rustfmt::skip]
unsafe fn wquantile_sorted<T: Float>(d: *const T, n: usize, w: *const T, wn: usize, p: T, out: *mut T, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let (d, w) = (unsafe { view(d, n) }, unsafe { view(w, wn) });
    // SAFETY: the export contract.
    unsafe { emit(qu::weighted_quantile_sorted(d, w, p), out, params) }
}
#[rustfmt::skip]
unsafe fn wmedian<T: Float>(d: *mut T, n: usize, w: *mut T, wn: usize, out: *mut T, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let d = unsafe { view_mut(d, n) };
    // SAFETY: the export contract.
    let w = unsafe { view_mut(w, wn) };
    // SAFETY: the export contract.
    unsafe { emit(qu::weighted_median(d, w), out, params) }
}
#[rustfmt::skip]
unsafe fn signed_rank_in<T: Float>(d: In<T>, [z, a, m, c]: [i32; 4], s: Scratch<T>, out: *mut RmStatsTestResult<T>, params: Params) -> Result<(), Fault> {
    let z = choice(z, &[ZeroMethod::Wilcox, ZeroMethod::Pratt, ZeroMethod::Zsplit], "zero", params)?;
    let a = alt(a, params)?;
    let m = choice(m, &[Method::Exact, Method::Asymptotic], "method", params)?;
    let c = choice(c, &[false, true], "continuity", params)?;
    // SAFETY: the export contract.
    let d = unsafe { d.get() };
    // SAFETY: the export contract.
    let s = unsafe { s.get() };
    let v = ricemath_descriptive_stats::wilcoxon::wilcoxon(d, z, a, m, c, s).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v.into()) };
    Ok(())
}
export!("Sort the values in place, ascending.", rm_stats_sort_values, rm_stats_sort_values_f32, (data: scratch, data_len: len), sort_h);
export!("Median, in the unit of the data; sorts the data in place.", rm_stats_median, rm_stats_median_f32, (data: scratch, data_len: len, out: out), median_h);
export!("Ranks of the data; the order buffer and the output both hold one value per datum.", rm_stats_rank, rm_stats_rank_f32, (data: input, data_len: len, method: option, order: index, order_len: len, out_len: len, out: out), rank_h);
export!("Trimmed mean, in the unit of the data; sorts the data in place.", rm_stats_trimmed_mean, rm_stats_trimmed_mean_f32, (data: scratch, data_len: len, proportion: scalar, out: out), trimmed);
export!("Winsorized mean, in the unit of the data; sorts the data in place.", rm_stats_winsorized_mean, rm_stats_winsorized_mean_f32, (data: scratch, data_len: len, proportion: scalar, out: out), winsorized);
export!("Hodges-Lehmann location, in the unit of the data.", rm_stats_hodges_lehmann, rm_stats_hodges_lehmann_f32, (data: input, data_len: len, scratch: scratch, scratch_len: len, out: out), hl);
export!("Hodges-Lehmann shift of two samples, in the unit of the data.", rm_stats_hodges_lehmann_shift, rm_stats_hodges_lehmann_shift_f32, (x: input, x_len: len, y: input, y_len: len, scratch: scratch, scratch_len: len, out: out), hl_shift);
export!("Quantile, in the unit of the data; sorts the data in place.", rm_stats_quantile, rm_stats_quantile_f32, (data: scratch, data_len: len, p: scalar, kind: option, out: out), quantile_h);
export!("Quantile of sorted data, in the unit of the data.", rm_stats_quantile_sorted, rm_stats_quantile_sorted_f32, (sorted: input, sorted_len: len, p: scalar, kind: option, out: out), quantile_sorted_h);
export!("Interquartile range, in the unit of the data; sorts the data in place.", rm_stats_iqr, rm_stats_iqr_f32, (data: scratch, data_len: len, kind: option, out: out), iqr_h);
export!("Weighted quantile, in the unit of the data; reorders both inputs.", rm_stats_weighted_quantile, rm_stats_weighted_quantile_f32, (data: scratch, data_len: len, weights: scratch, weights_len: len, p: scalar, out: out), wquantile);
export!("Weighted quantile of sorted data, in the unit of the data.", rm_stats_weighted_quantile_sorted, rm_stats_weighted_quantile_sorted_f32, (sorted: input, sorted_len: len, weights: input, weights_len: len, p: scalar, out: out), wquantile_sorted);
export!("Weighted median, in the unit of the data; reorders both inputs.", rm_stats_weighted_median, rm_stats_weighted_median_f32, (data: scratch, data_len: len, weights: scratch, weights_len: len, out: out), wmedian);
export!("Median absolute deviation, in the unit of the data; sorts the data in place.", rm_stats_mad, rm_stats_mad_f32, (data: scratch, data_len: len, scratch: scratch, scratch_len: len, out: out), mad_h);
export!("Normal-consistent median absolute deviation, in the unit of the data; sorts the data in place.", rm_stats_mad_normal, rm_stats_mad_normal_f32, (data: scratch, data_len: len, scratch: scratch, scratch_len: len, out: out), mad_normal_h);
export!("Sn scale, in the unit of the data.", rm_stats_sn, rm_stats_sn_f32, (data: input, data_len: len, scratch: scratch, scratch_len: len, out: out), sn_h);
export!("Qn scale, in the unit of the data.", rm_stats_qn, rm_stats_qn_f32, (data: input, data_len: len, scratch: scratch, scratch_len: len, out: out), qn_h);
packed!(tuple signed_rank, signed_rank_in, (d: *const T, n: usize, z: i32, a: i32, m: i32, c: i32, s: *mut T, sn: usize, out: *mut RmStatsTestResult<T>), (In { p: d, n }, [z, a, m, c], Scratch { p: s, n: sn }, out));
export!("Wilcoxon signed-rank statistic and p-value.", rm_stats_wilcoxon, rm_stats_wilcoxon_f32, (data: input, data_len: len, zero: option, alternative: option, method: option, continuity: option, scratch: scratch, scratch_len: len, out: output), signed_rank);
use ricemath_descriptive_stats::{autocorr as ac, histogram as hg, regression as rg};
/// Straight-line fit: slope, intercept, their standard errors, covariance, fit quality and slope test.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsLineFit<T = f64> {
    /// Slope, in y per x.
    pub slope: T,
    /// Intercept, in the unit of y.
    pub intercept: T,
    /// Standard error of the slope, in y per x.
    pub slope_se: T,
    /// Standard error of the intercept, in the unit of y.
    pub intercept_se: T,
    /// Covariance of slope and intercept.
    pub covariance: T,
    /// Coefficient of determination, unitless.
    pub r_squared: T,
    /// Residual standard deviation, in the unit of y.
    pub residual_sd: T,
    /// Slope divided by its standard error, unitless.
    pub t_slope: T,
    /// Two-sided p-value of the slope, unitless.
    pub p_slope: T,
    /// Residual degrees of freedom.
    pub df: T,
}
/// Single-precision line fit.
pub type RmStatsLineFitF32 = RmStatsLineFit<f32>;
/// Fit of a line through the origin: slope, its error, fit quality and slope test.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsOriginFit<T = f64> {
    /// Slope, in y per x.
    pub slope: T,
    /// Standard error of the slope, in y per x.
    pub slope_se: T,
    /// Coefficient of determination, unitless.
    pub r_squared: T,
    /// Residual standard deviation, in the unit of y.
    pub residual_sd: T,
    /// Slope divided by its standard error, unitless.
    pub t_slope: T,
    /// Two-sided p-value of the slope, unitless.
    pub p_slope: T,
    /// Residual degrees of freedom.
    pub df: T,
}
/// Single-precision origin fit.
pub type RmStatsOriginFitF32 = RmStatsOriginFit<f32>;
/// Fitted value with confidence and prediction limits, in the unit of y.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsBand<T = f64> {
    /// Fitted value.
    pub estimate: T,
    /// Lower confidence limit of the line.
    pub conf_lower: T,
    /// Upper confidence limit of the line.
    pub conf_upper: T,
    /// Lower prediction limit of a new value.
    pub pred_lower: T,
    /// Upper prediction limit of a new value.
    pub pred_upper: T,
}
/// Single-precision band.
pub type RmStatsBandF32 = RmStatsBand<f32>;
/// Quality of a polynomial or multiple fit.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsFitSummary<T = f64> {
    /// Coefficient of determination, unitless.
    pub r_squared: T,
    /// Residual standard deviation, in the unit of y.
    pub residual_sd: T,
    /// Residual degrees of freedom.
    pub df: T,
}
/// Single-precision fit summary.
pub type RmStatsFitSummaryF32 = RmStatsFitSummary<f32>;
/// Theil-Sen line: slope, intercept and a slope range.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsTheilSen<T = f64> {
    /// Median pair slope, in y per x.
    pub slope: T,
    /// Intercept, in the unit of y.
    pub intercept: T,
    /// Lower limit of the slope.
    pub slope_lower: T,
    /// Upper limit of the slope.
    pub slope_upper: T,
}
/// Single-precision Theil-Sen result.
pub type RmStatsTheilSenF32 = RmStatsTheilSen<f32>;
impl<T> From<rg::LineFit<T>> for RmStatsLineFit<T> {
    #[rustfmt::skip]
    fn from(r: rg::LineFit<T>) -> Self {
        Self { slope: r.slope, intercept: r.intercept, slope_se: r.slope_se, intercept_se: r.intercept_se,
            covariance: r.covariance, r_squared: r.r_squared, residual_sd: r.residual_sd,
            t_slope: r.t_slope, p_slope: r.p_slope, df: r.df }
    }
}
impl<T> From<rg::OriginFit<T>> for RmStatsOriginFit<T> {
    #[rustfmt::skip]
    fn from(r: rg::OriginFit<T>) -> Self {
        Self { slope: r.slope, slope_se: r.slope_se, r_squared: r.r_squared, residual_sd: r.residual_sd,
            t_slope: r.t_slope, p_slope: r.p_slope, df: r.df }
    }
}
impl<T> From<rg::Band<T>> for RmStatsBand<T> {
    #[rustfmt::skip]
    fn from(r: rg::Band<T>) -> Self {
        Self { estimate: r.estimate, conf_lower: r.conf_lower, conf_upper: r.conf_upper,
            pred_lower: r.pred_lower, pred_upper: r.pred_upper }
    }
}
impl<T> From<rg::FitSummary<T>> for RmStatsFitSummary<T> {
    #[rustfmt::skip]
    fn from(r: rg::FitSummary<T>) -> Self {
        Self { r_squared: r.r_squared, residual_sd: r.residual_sd, df: r.df }
    }
}
impl<T> From<rg::TheilSen<T>> for RmStatsTheilSen<T> {
    #[rustfmt::skip]
    fn from(r: rg::TheilSen<T>) -> Self {
        Self { slope: r.slope, intercept: r.intercept, slope_lower: r.slope_lower, slope_upper: r.slope_upper }
    }
}
/// Writes a converted result value to a C output.
#[rustfmt::skip]
unsafe fn emit_as<R, S: From<R>>(r: Result<R, Error>, out: *mut S, params: Params) -> Result<(), Fault> {
    let v = r.map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v.into()) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn xy_to<T: Float, R, S: From<R>>(x: In<T>, y: In<T>, out: *mut S, f: fn(&[T], &[T]) -> Result<R, Error>, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let (x, y) = (unsafe { x.get() }, unsafe { y.get() });
    // SAFETY: the export contract.
    unsafe { emit_as(f(x, y), out, params) }
}
#[rustfmt::skip]
unsafe fn xyw_to<T: Float>(x: In<T>, y: In<T>, w: In<T>, out: *mut RmStatsLineFit<T>, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let (x, y) = (unsafe { x.get() }, unsafe { y.get() });
    // SAFETY: the export contract.
    let w = unsafe { w.get() };
    // SAFETY: the export contract.
    unsafe { emit_as(rg::linear_fit_weighted(x, y, w), out, params) }
}
#[rustfmt::skip]
unsafe fn band_in<T: Float>(x: In<T>, y: In<T>, at: T, level: T, out: *mut RmStatsBand<T>, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let (x, y) = (unsafe { x.get() }, unsafe { y.get() });
    // SAFETY: the export contract.
    unsafe { emit_as(rg::linear_band(x, y, at, level), out, params) }
}
#[rustfmt::skip]
unsafe fn poly_in<T: Float>(x: In<T>, y: In<T>, degree: usize, center: T, [work, coef, se]: [Scratch<T>; 3], out: *mut RmStatsFitSummary<T>, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let (x, y) = (unsafe { x.get() }, unsafe { y.get() });
    // SAFETY: the export contract.
    let (work, coef) = (unsafe { work.get() }, unsafe { coef.get() });
    // SAFETY: the export contract.
    let se = unsafe { se.get() };
    // SAFETY: the export contract.
    unsafe { emit_as(rg::poly_fit(x, y, degree, center, work, coef, se), out, params) }
}
#[rustfmt::skip]
unsafe fn multi_in<T: Float>(design: In<T>, columns: usize, y: In<T>, [work, coef, se]: [Scratch<T>; 3], out: *mut RmStatsFitSummary<T>, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let (design, y) = (unsafe { design.get() }, unsafe { y.get() });
    // SAFETY: the export contract.
    let (work, coef) = (unsafe { work.get() }, unsafe { coef.get() });
    // SAFETY: the export contract.
    let se = unsafe { se.get() };
    // SAFETY: the export contract.
    unsafe { emit_as(rg::multi_fit(design, columns, y, work, coef, se), out, params) }
}
#[rustfmt::skip]
unsafe fn sen_in<T: Float>(x: In<T>, y: In<T>, level: T, work: Scratch<T>, out: *mut RmStatsTheilSen<T>, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let (x, y) = (unsafe { x.get() }, unsafe { y.get() });
    // SAFETY: the export contract.
    let work = unsafe { work.get() };
    // SAFETY: the export contract.
    unsafe { emit_as(rg::theil_sen(x, y, level, work), out, params) }
}
#[rustfmt::skip]
unsafe fn counts_in<T: Float>(data: In<T>, edges: In<T>, counts: Scratch<usize>, inside: *mut usize, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let (d, e) = (unsafe { data.get() }, unsafe { edges.get() });
    // SAFETY: the export contract.
    let c = unsafe { counts.get() };
    // SAFETY: the export contract.
    unsafe { emit(hg::histogram_counts(d, e, c), inside, params) }
}
#[rustfmt::skip]
unsafe fn density_in<T: Float>(data: In<T>, edges: In<T>, counts: Scratch<usize>, density: Scratch<T>, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let (d, e) = (unsafe { data.get() }, unsafe { edges.get() });
    // SAFETY: the export contract.
    let (c, p) = (unsafe { counts.get() }, unsafe { density.get() });
    hg::histogram_density(d, e, c, p).map_err(|e| fault_of(&e, params))
}
#[rustfmt::skip]
unsafe fn equal_counts_in<T: Float>(data: In<T>, lo: T, hi: T, bins: usize, counts: Scratch<usize>, inside: *mut usize, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let d = unsafe { data.get() };
    // SAFETY: the export contract.
    let c = unsafe { counts.get() };
    // SAFETY: the export contract.
    unsafe { emit(hg::histogram_equal_counts(d, lo, hi, bins, c), inside, params) }
}
#[rustfmt::skip]
unsafe fn equal_density_in<T: Float>(data: In<T>, [lo, hi]: [T; 2], bins: usize, counts: Scratch<usize>, density: Scratch<T>, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let d = unsafe { data.get() };
    // SAFETY: the export contract.
    let (c, p) = (unsafe { counts.get() }, unsafe { density.get() });
    hg::histogram_equal_density(d, lo, hi, bins, c, p).map_err(|e| fault_of(&e, params))
}
#[rustfmt::skip]
unsafe fn weighted_in<T: Float>(data: In<T>, weights: In<T>, edges: In<T>, sums: Scratch<T>, out: *mut T, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let (d, w) = (unsafe { data.get() }, unsafe { weights.get() });
    // SAFETY: the export contract.
    let (e, s) = (unsafe { edges.get() }, unsafe { sums.get() });
    // SAFETY: the export contract.
    unsafe { emit(hg::histogram_weighted(d, w, e, s), out, params) }
}
#[rustfmt::skip]
unsafe fn weighted_density_in<T: Float>(data: In<T>, weights: In<T>, edges: In<T>, density: Scratch<T>, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let (d, w) = (unsafe { data.get() }, unsafe { weights.get() });
    // SAFETY: the export contract.
    let (e, p) = (unsafe { edges.get() }, unsafe { density.get() });
    hg::histogram_weighted_density(d, w, e, p).map_err(|e| fault_of(&e, params))
}
#[rustfmt::skip]
unsafe fn fd_h<T: Float>(d: *mut T, n: usize, out: *mut T, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let d = unsafe { view_mut(d, n) };
    // SAFETY: the export contract.
    unsafe { emit(hg::bin_width_freedman_diaconis(d), out, params) }
}
#[rustfmt::skip]
unsafe fn kde_in<T: Float>(data: In<T>, bandwidth: T, at: T, out: *mut T, f: fn(&[T], T, T) -> Result<T, Error>, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let d = unsafe { data.get() };
    // SAFETY: the export contract.
    unsafe { emit(f(d, bandwidth, at), out, params) }
}
type LagFn<T> = fn(&[T], usize, &mut [T]) -> Result<(), Error>;
#[rustfmt::skip]
unsafe fn lags_in<T: Float>(data: In<T>, max_lag: usize, out: Scratch<T>, f: LagFn<T>, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let d = unsafe { data.get() };
    // SAFETY: the export contract.
    let o = unsafe { out.get() };
    f(d, max_lag, o).map_err(|e| fault_of(&e, params))
}
#[rustfmt::skip]
unsafe fn ljung_in<T: Float>(data: In<T>, max_lag: usize, out: *mut T, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let d = unsafe { data.get() };
    // SAFETY: the export contract.
    unsafe { emit(ac::ljung_box(d, max_lag), out, params) }
}
packed!(line_fit, xy_to, (x: *const T, xn: usize, y: *const T, yn: usize, out: *mut RmStatsLineFit<T>), (In { p: x, n: xn }, In { p: y, n: yn }, out, rg::linear_fit));
packed!(origin_fit, xy_to, (x: *const T, xn: usize, y: *const T, yn: usize, out: *mut RmStatsOriginFit<T>), (In { p: x, n: xn }, In { p: y, n: yn }, out, rg::linear_fit_origin));
packed!(line_weighted, xyw_to, (x: *const T, xn: usize, y: *const T, yn: usize, w: *const T, wn: usize, out: *mut RmStatsLineFit<T>), (In { p: x, n: xn }, In { p: y, n: yn }, In { p: w, n: wn }, out));
packed!(line_band, band_in, (x: *const T, xn: usize, y: *const T, yn: usize, at: T, level: T, out: *mut RmStatsBand<T>), (In { p: x, n: xn }, In { p: y, n: yn }, at, level, out));
packed!(tuple poly_fit_h, poly_in, (x: *const T, xn: usize, y: *const T, yn: usize, degree: usize, center: T, w: *mut T, wn: usize, c: *mut T, cn: usize, s: *mut T, sn: usize, out: *mut RmStatsFitSummary<T>), (In { p: x, n: xn }, In { p: y, n: yn }, degree, center, [Scratch { p: w, n: wn }, Scratch { p: c, n: cn }, Scratch { p: s, n: sn }], out));
packed!(tuple multi_fit_h, multi_in, (d: *const T, dn: usize, columns: usize, y: *const T, yn: usize, w: *mut T, wn: usize, c: *mut T, cn: usize, s: *mut T, sn: usize, out: *mut RmStatsFitSummary<T>), (In { p: d, n: dn }, columns, In { p: y, n: yn }, [Scratch { p: w, n: wn }, Scratch { p: c, n: cn }, Scratch { p: s, n: sn }], out));
packed!(tuple theil_sen_h, sen_in, (x: *const T, xn: usize, y: *const T, yn: usize, level: T, w: *mut T, wn: usize, out: *mut RmStatsTheilSen<T>), (In { p: x, n: xn }, In { p: y, n: yn }, level, Scratch { p: w, n: wn }, out));
packed!(hist_counts, counts_in, (d: *const T, dn: usize, e: *const T, en: usize, c: *mut usize, cn: usize, inside: *mut usize), (In { p: d, n: dn }, In { p: e, n: en }, Scratch { p: c, n: cn }, inside));
packed!(tuple hist_density, density_in, (d: *const T, dn: usize, e: *const T, en: usize, c: *mut usize, cn: usize, p: *mut T, pn: usize), (In { p: d, n: dn }, In { p: e, n: en }, Scratch { p: c, n: cn }, Scratch { p, n: pn }));
packed!(tuple hist_equal_counts, equal_counts_in, (d: *const T, dn: usize, lo: T, hi: T, bins: usize, c: *mut usize, cn: usize, inside: *mut usize), (In { p: d, n: dn }, lo, hi, bins, Scratch { p: c, n: cn }, inside));
packed!(tuple hist_equal_density, equal_density_in, (d: *const T, dn: usize, lo: T, hi: T, bins: usize, c: *mut usize, cn: usize, p: *mut T, pn: usize), (In { p: d, n: dn }, [lo, hi], bins, Scratch { p: c, n: cn }, Scratch { p, n: pn }));
packed!(tuple hist_weighted, weighted_in, (d: *const T, dn: usize, w: *const T, wn: usize, e: *const T, en: usize, s: *mut T, sn: usize, out: *mut T), (In { p: d, n: dn }, In { p: w, n: wn }, In { p: e, n: en }, Scratch { p: s, n: sn }, out));
packed!(tuple hist_weighted_density, weighted_density_in, (d: *const T, dn: usize, w: *const T, wn: usize, e: *const T, en: usize, p: *mut T, pn: usize), (In { p: d, n: dn }, In { p: w, n: wn }, In { p: e, n: en }, Scratch { p, n: pn }));
via!(sturges_h, one, hg::bin_width_sturges, (d: *const T, n: usize, out: *mut T));
via!(scott_width_h, one, hg::bin_width_scott, (d: *const T, n: usize, out: *mut T));
via!(scott_bw_h, one, hg::bandwidth_scott, (d: *const T, n: usize, out: *mut T));
via!(silverman_bw_h, one, hg::bandwidth_silverman, (d: *const T, n: usize, out: *mut T));
packed!(kde_h, kde_in, (d: *const T, dn: usize, bandwidth: T, at: T, out: *mut T), (In { p: d, n: dn }, bandwidth, at, out, hg::kde_gaussian));
packed!(kde_cdf_h, kde_in, (d: *const T, dn: usize, bandwidth: T, at: T, out: *mut T), (In { p: d, n: dn }, bandwidth, at, out, hg::kde_gaussian_cdf));
packed!(acov_b_h, lags_in, (d: *const T, dn: usize, max_lag: usize, o: *mut T, on: usize), (In { p: d, n: dn }, max_lag, Scratch { p: o, n: on }, ac::autocovariance_biased));
packed!(acov_u_h, lags_in, (d: *const T, dn: usize, max_lag: usize, o: *mut T, on: usize), (In { p: d, n: dn }, max_lag, Scratch { p: o, n: on }, ac::autocovariance_unbiased));
packed!(acor_b_h, lags_in, (d: *const T, dn: usize, max_lag: usize, o: *mut T, on: usize), (In { p: d, n: dn }, max_lag, Scratch { p: o, n: on }, ac::autocorrelation_biased));
packed!(acor_u_h, lags_in, (d: *const T, dn: usize, max_lag: usize, o: *mut T, on: usize), (In { p: d, n: dn }, max_lag, Scratch { p: o, n: on }, ac::autocorrelation_unbiased));
packed!(ljung_h, ljung_in, (d: *const T, dn: usize, max_lag: usize, out: *mut T), (In { p: d, n: dn }, max_lag, out));
export!("Straight-line fit of y on x: slope, intercept, errors, r squared and slope test.", rm_stats_linear_fit, rm_stats_linear_fit_f32, (x: input, x_len: len, y: input, y_len: len, out: line), line_fit);
export!("Weighted straight-line fit of y on x; the weights are not negative.", rm_stats_linear_fit_weighted, rm_stats_linear_fit_weighted_f32, (x: input, x_len: len, y: input, y_len: len, weights: input, weights_len: len, out: line), line_weighted);
export!("Fit of a line through the origin: slope, error, r squared and slope test.", rm_stats_linear_fit_origin, rm_stats_linear_fit_origin_f32, (x: input, x_len: len, y: input, y_len: len, out: origin), origin_fit);
export!("Fitted value at one x with confidence and prediction limits, in the unit of y.", rm_stats_linear_band, rm_stats_linear_band_f32, (x: input, x_len: len, y: input, y_len: len, at: scalar, level: scalar, out: band), line_band);
export!("Polynomial fit in powers of x minus the center; the caller gives the work, coefficient and error buffers.", rm_stats_poly_fit, rm_stats_poly_fit_f32, (x: input, x_len: len, y: input, y_len: len, degree: len, center: scalar, work: scratch, work_len: len, coef: scratch, coef_len: len, se: scratch, se_len: len, out: summary), poly_fit_h);
export!("Multiple linear fit of a row-major design matrix; the caller gives the work, coefficient and error buffers.", rm_stats_multi_fit, rm_stats_multi_fit_f32, (design: input, design_len: len, columns: len, y: input, y_len: len, work: scratch, work_len: len, coef: scratch, coef_len: len, se: scratch, se_len: len, out: summary), multi_fit_h);
export!("Theil-Sen line with a slope range at a confidence level; the work buffer is overwritten.", rm_stats_theil_sen, rm_stats_theil_sen_f32, (x: input, x_len: len, y: input, y_len: len, level: scalar, work: scratch, work_len: len, out: sen), theil_sen_h);
export!("Histogram counts for the bin edges; inside is the number of values inside the edges.", rm_stats_histogram_counts, rm_stats_histogram_counts_f32, (data: input, data_len: len, edges: input, edges_len: len, counts: index, counts_len: len, inside: index), hist_counts);
export!("Histogram density for the bin edges, in 1 per unit of the data.", rm_stats_histogram_density, rm_stats_histogram_density_f32, (data: input, data_len: len, edges: input, edges_len: len, counts: index, counts_len: len, density: scratch, density_len: len), hist_density);
export!("Histogram counts for equal bins from lo to hi; inside is the number of values inside.", rm_stats_histogram_equal_counts, rm_stats_histogram_equal_counts_f32, (data: input, data_len: len, lo: scalar, hi: scalar, bins: len, counts: index, counts_len: len, inside: index), hist_equal_counts);
export!("Histogram density for equal bins from lo to hi, in 1 per unit of the data.", rm_stats_histogram_equal_density, rm_stats_histogram_equal_density_f32, (data: input, data_len: len, lo: scalar, hi: scalar, bins: len, counts: index, counts_len: len, density: scratch, density_len: len), hist_equal_density);
export!("Weighted histogram sums; the result is the total weight inside the edges.", rm_stats_histogram_weighted, rm_stats_histogram_weighted_f32, (data: input, data_len: len, weights: input, weights_len: len, edges: input, edges_len: len, sums: scratch, sums_len: len, out: out), hist_weighted);
export!("Weighted histogram density for the bin edges, in 1 per unit of the data.", rm_stats_histogram_weighted_density, rm_stats_histogram_weighted_density_f32, (data: input, data_len: len, weights: input, weights_len: len, edges: input, edges_len: len, density: scratch, density_len: len), hist_weighted_density);
export!("Sturges bin width, in the unit of the data.", rm_stats_bin_width_sturges, rm_stats_bin_width_sturges_f32, (data: input, data_len: len, out: out), sturges_h);
export!("Scott bin width, in the unit of the data.", rm_stats_bin_width_scott, rm_stats_bin_width_scott_f32, (data: input, data_len: len, out: out), scott_width_h);
export!("Freedman-Diaconis bin width, in the unit of the data; sorts the data in place.", rm_stats_bin_width_freedman_diaconis, rm_stats_bin_width_freedman_diaconis_f32, (data: scratch, data_len: len, out: out), fd_h);
export!("Scott kernel bandwidth, in the unit of the data.", rm_stats_bandwidth_scott, rm_stats_bandwidth_scott_f32, (data: input, data_len: len, out: out), scott_bw_h);
export!("Silverman kernel bandwidth, in the unit of the data.", rm_stats_bandwidth_silverman, rm_stats_bandwidth_silverman_f32, (data: input, data_len: len, out: out), silverman_bw_h);
export!("Gaussian kernel density at one point, in 1 per unit of the data.", rm_stats_kde_gaussian, rm_stats_kde_gaussian_f32, (data: input, data_len: len, bandwidth: scalar, at: scalar, out: out), kde_h);
export!("Gaussian kernel cumulative distribution at one point, unitless.", rm_stats_kde_gaussian_cdf, rm_stats_kde_gaussian_cdf_f32, (data: input, data_len: len, bandwidth: scalar, at: scalar, out: out), kde_cdf_h);
export!("Biased autocovariance for lags 0 to `max_lag`, in the squared unit of the data.", rm_stats_autocovariance_biased, rm_stats_autocovariance_biased_f32, (data: input, data_len: len, max_lag: len, out: scratch, out_len: len), acov_b_h);
export!("Unbiased autocovariance for lags 0 to `max_lag`, in the squared unit of the data.", rm_stats_autocovariance_unbiased, rm_stats_autocovariance_unbiased_f32, (data: input, data_len: len, max_lag: len, out: scratch, out_len: len), acov_u_h);
export!("Biased autocorrelation for lags 0 to `max_lag`, unitless.", rm_stats_autocorrelation_biased, rm_stats_autocorrelation_biased_f32, (data: input, data_len: len, max_lag: len, out: scratch, out_len: len), acor_b_h);
export!("Unbiased autocorrelation for lags 0 to `max_lag`, unitless.", rm_stats_autocorrelation_unbiased, rm_stats_autocorrelation_unbiased_f32, (data: input, data_len: len, max_lag: len, out: scratch, out_len: len), acor_u_h);
export!("Ljung-Box statistic for lags 1 to `max_lag`, unitless.", rm_stats_ljung_box, rm_stats_ljung_box_f32, (data: input, data_len: len, max_lag: len, out: out), ljung_h);
/// Caller-owned state of a running mean, variance, skewness and kurtosis of `double` values (64 bytes, plain data).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsMoments {
    /// Opaque state words; set by `rm_stats_moments_init`.
    pub words: [u64; 8],
}
/// Caller-owned state of a running mean, variance, skewness and kurtosis of `float` values (64 bytes, plain data).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsMomentsF32 {
    /// Opaque state words; set by `rm_stats_moments_init_f32`.
    pub words: [u64; 8],
}
/// Caller-owned state of a running weighted mean and variance of `double` values (plain data).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsWeighted {
    /// Opaque state words; set by `rm_stats_weighted_init`.
    pub words: [u64; 8],
}
/// Caller-owned state of a running weighted mean and variance of `float` values (plain data).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsWeightedF32 {
    /// Opaque state words; set by `rm_stats_weighted_init_f32`.
    pub words: [u64; 8],
}
/// Caller-owned state of a running covariance and correlation of `double` pairs (plain data).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsCovariance {
    /// Opaque state words; set by `rm_stats_covariance_init`.
    pub words: [u64; 8],
}
/// Caller-owned state of a running covariance and correlation of `float` pairs (plain data).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsCovarianceF32 {
    /// Opaque state words; set by `rm_stats_covariance_init_f32`.
    pub words: [u64; 8],
}
/// Caller-owned state of an exponentially weighted mean and variance of `double` values (plain data).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsExponential {
    /// Opaque state words; set by `rm_stats_exponential_init`.
    pub words: [u64; 8],
}
/// Caller-owned state of an exponentially weighted mean and variance of `float` values (plain data).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsExponentialF32 {
    /// Opaque state words; set by `rm_stats_exponential_init_f32`.
    pub words: [u64; 8],
}
/// Links a C state struct to the core state that lives in its words.
trait Slot {
    type Core: Copy;
}
macro_rules! slot {
    ($s:ty, $core:ty) => {
        impl Slot for $s {
            type Core = $core;
        }
    };
}
use ricemath_descriptive_stats::streaming as sm;
slot!(RmStatsMoments, sm::RunningMoments<f64>);
slot!(RmStatsMomentsF32, sm::RunningMoments<f32>);
slot!(RmStatsWeighted, sm::RunningWeighted<f64>);
slot!(RmStatsWeightedF32, sm::RunningWeighted<f32>);
slot!(RmStatsCovariance, sm::RunningCovariance<f64>);
slot!(RmStatsCovarianceF32, sm::RunningCovariance<f32>);
slot!(RmStatsExponential, sm::ExponentialMoments<f64>);
slot!(RmStatsExponentialF32, sm::ExponentialMoments<f32>);
unsafe fn core_ref<'a, S: Slot>(p: *const S) -> &'a S::Core {
    const { assert!(size_of::<S::Core>() <= size_of::<S>() && align_of::<S::Core>() <= align_of::<S>()) };
    // SAFETY: nonnull, the state is plain data of at least the size and alignment of the core state, and every bit pattern is valid.
    unsafe { &*p.cast::<S::Core>() }
}
unsafe fn core_mut<'a, S: Slot>(p: *mut S) -> &'a mut S::Core {
    const { assert!(size_of::<S::Core>() <= size_of::<S>() && align_of::<S::Core>() <= align_of::<S>()) };
    // SAFETY: as `core_ref`, and the caller owns the state exclusively.
    unsafe { &mut *p.cast::<S::Core>() }
}
fn mismatch(params: Params, name: &'static str) -> Fault {
    Fault::new(
        positioned(
            RM_STATS_INVALID_INPUT,
            params.iter().position(|n| n.contains(&name)),
        ),
        name,
        "must have the same length as the other array",
    )
}
macro_rules! stream_bodies {
    ($core:ident, $init:ident, $push:ident, $arr:ident, $merge:ident) => {
        unsafe fn $init<S: Slot<Core = sm::$core<N>>, N: Float>(
            s: *mut S,
            _p: Params,
        ) -> Result<(), Fault> {
            // SAFETY: nonnull, writable state; every bit pattern of the old content is ignored.
            unsafe { put(s.cast::<sm::$core<N>>(), sm::$core::<N>::new()) };
            Ok(())
        }
        unsafe fn $merge<S: Slot<Core = sm::$core<N>>, N: Float>(
            s: *mut S,
            other: *const S,
            p: Params,
        ) -> Result<(), Fault> {
            // SAFETY: nonnull state.
            let a = unsafe { core_mut(s) };
            // SAFETY: nonnull state.
            let r = unsafe { core_ref(other) };
            let b = *r;
            a.merge(&b).map_err(|e| fault_of(&e, p))
        }
    };
}
stream_bodies!(
    RunningMoments,
    moments_init,
    moments_push,
    moments_array,
    moments_merge
);
stream_bodies!(
    RunningWeighted,
    weighted_init,
    weighted_push,
    weighted_array,
    weighted_merge
);
stream_bodies!(
    RunningCovariance,
    covariance_init,
    covariance_push,
    covariance_array,
    covariance_merge
);
#[rustfmt::skip]
unsafe fn moments_push<S: Slot<Core = sm::RunningMoments<N>>, N: Float>(s: *mut S, x: N, p: Params) -> Result<(), Fault> {
    // SAFETY: nonnull state.
    unsafe { core_mut(s) }.push(x).map_err(|e| fault_of(&e, p))
}
#[rustfmt::skip]
unsafe fn moments_array<S: Slot<Core = sm::RunningMoments<N>>, N: Float>(s: *mut S, d: *const N, n: usize, p: Params) -> Result<(), Fault> {
    // SAFETY: nonnull state and input.
    let c = unsafe { core_mut(s) };
    // SAFETY: caller passes valid pointers.
    let d = unsafe { view(d, n) };
    c.push_slice(d).map_err(|e| fault_of(&e, p))
}
#[rustfmt::skip]
unsafe fn weighted_push<S: Slot<Core = sm::RunningWeighted<N>>, N: Float>(s: *mut S, x: N, w: N, p: Params) -> Result<(), Fault> {
    // SAFETY: nonnull state.
    unsafe { core_mut(s) }.push(x, w).map_err(|e| fault_of(&e, p))
}
#[rustfmt::skip]
unsafe fn weighted_array<S: Slot<Core = sm::RunningWeighted<N>>, N: Float>(s: *mut S, x: *const N, xn: usize, w: *const N, wn: usize, p: Params) -> Result<(), Fault> {
    if xn != wn { return Err(mismatch(p, "w")); }
    // SAFETY: nonnull state and inputs.
    let c = unsafe { core_mut(s) };
    // SAFETY: caller passes valid pointers.
    let x = unsafe { view(x, xn) };
    // SAFETY: caller passes valid pointers.
    let w = unsafe { view(w, wn) };
    x.iter().zip(w).try_for_each(|(a, b)| c.push(*a, *b)).map_err(|e| fault_of(&e, p))
}
#[rustfmt::skip]
unsafe fn covariance_push<S: Slot<Core = sm::RunningCovariance<N>>, N: Float>(s: *mut S, x: N, y: N, p: Params) -> Result<(), Fault> {
    // SAFETY: nonnull state.
    unsafe { core_mut(s) }.push(x, y).map_err(|e| fault_of(&e, p))
}
#[rustfmt::skip]
unsafe fn covariance_array<S: Slot<Core = sm::RunningCovariance<N>>, N: Float>(s: *mut S, x: *const N, xn: usize, y: *const N, yn: usize, p: Params) -> Result<(), Fault> {
    if xn != yn { return Err(mismatch(p, "y")); }
    // SAFETY: nonnull state and inputs.
    let c = unsafe { core_mut(s) };
    // SAFETY: caller passes valid pointers.
    let x = unsafe { view(x, xn) };
    // SAFETY: caller passes valid pointers.
    let y = unsafe { view(y, yn) };
    x.iter().zip(y).try_for_each(|(a, b)| c.push(*a, *b)).map_err(|e| fault_of(&e, p))
}
#[rustfmt::skip]
unsafe fn exponential_init<S: Slot<Core = sm::ExponentialMoments<N>>, N: Float>(s: *mut S, alpha: N, p: Params) -> Result<(), Fault> {
    let c = sm::ExponentialMoments::<N>::new(alpha).map_err(|e| fault_of(&e, p))?;
    // SAFETY: nonnull, writable state.
    unsafe { put(s.cast::<sm::ExponentialMoments<N>>(), c) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn exponential_push<S: Slot<Core = sm::ExponentialMoments<N>>, N: Float>(s: *mut S, x: N, p: Params) -> Result<(), Fault> {
    // SAFETY: nonnull state.
    unsafe { core_mut(s) }.push(x).map_err(|e| fault_of(&e, p))
}
#[rustfmt::skip]
unsafe fn exponential_array<S: Slot<Core = sm::ExponentialMoments<N>>, N: Float>(s: *mut S, d: *const N, n: usize, p: Params) -> Result<(), Fault> {
    // SAFETY: nonnull state and input.
    let c = unsafe { core_mut(s) };
    // SAFETY: caller passes valid pointers.
    let d = unsafe { view(d, n) };
    d.iter().try_for_each(|v| c.push(*v)).map_err(|e| fault_of(&e, p))
}
macro_rules! getter {
    ($name:ident, $core:ident, $m:ident) => {
        unsafe fn $name<S: Slot<Core = sm::$core<N>>, N: Float>(
            s: *const S,
            out: *mut N,
            p: Params,
        ) -> Result<(), Fault> {
            // SAFETY: nonnull state and output.
            unsafe { put(out, core_ref(s).$m().map_err(|e| fault_of(&e, p))?) };
            Ok(())
        }
    };
    (plain $name:ident, $core:ident, $m:ident) => {
        unsafe fn $name<S: Slot<Core = sm::$core<N>>, N: Float>(
            s: *const S,
            out: *mut N,
            _p: Params,
        ) -> Result<(), Fault> {
            // SAFETY: nonnull state and output.
            unsafe { put(out, core_ref(s).$m()) };
            Ok(())
        }
    };
    (count $name:ident, $core:ident) => {
        unsafe fn $name<S: Slot<Core = sm::$core<N>>, N: Float>(
            s: *const S,
            out: *mut u64,
            _p: Params,
        ) -> Result<(), Fault> {
            // SAFETY: nonnull state and output.
            unsafe { put(out, core_ref(s).count()) };
            Ok(())
        }
    };
    (bias $name:ident, $core:ident, $m:ident) => {
        unsafe fn $name<S: Slot<Core = sm::$core<N>>, N: Float>(
            s: *const S,
            bias: i32,
            out: *mut N,
            p: Params,
        ) -> Result<(), Fault> {
            let bias = choice(bias, &[Bias::Biased, Bias::Corrected], "bias", p)?;
            // SAFETY: nonnull state and output.
            unsafe { put(out, core_ref(s).$m(bias).map_err(|e| fault_of(&e, p))?) };
            Ok(())
        }
    };
}
getter!(count m_count, RunningMoments);
getter!(m_mean, RunningMoments, mean);
getter!(m_var, RunningMoments, variance);
getter!(m_varp, RunningMoments, variance_population);
getter!(m_sd, RunningMoments, standard_deviation);
getter!(m_se, RunningMoments, standard_error);
getter!(m_min, RunningMoments, min);
getter!(m_max, RunningMoments, max);
getter!(bias m_skew, RunningMoments, skewness);
getter!(bias m_kurt, RunningMoments, kurtosis);
getter!(count w_count, RunningWeighted);
getter!(plain w_sum, RunningWeighted, sum_of_weights);
getter!(w_mean, RunningWeighted, mean);
getter!(w_var, RunningWeighted, variance);
getter!(count c_count, RunningCovariance);
getter!(c_cov, RunningCovariance, covariance);
getter!(c_cor, RunningCovariance, correlation);
getter!(c_slope, RunningCovariance, slope);
getter!(c_icpt, RunningCovariance, intercept);
getter!(count e_count, ExponentialMoments);
getter!(e_mean, ExponentialMoments, mean);
getter!(e_var, ExponentialMoments, variance);
getter!(e_sd, ExponentialMoments, standard_deviation);
export!("Start a running mean, variance, skewness and kurtosis. Call it before the first push.", rm_stats_running_moments_init, rm_stats_running_moments_init_f32, (state: mom), moments_init);
export!("Add one finite value, in the unit of the data.", rm_stats_running_moments_push, rm_stats_running_moments_push_f32, (state: mom, x: scalar), moments_push);
export!("Add `data_len` finite values in order. A failing value stops the call; earlier values stay in the state.", rm_stats_running_moments_push_array, rm_stats_running_moments_push_array_f32, (state: mom, data: input, data_len: len), moments_array);
export!("Merge the state `other` into `state`, as if its values had been pushed.", rm_stats_running_moments_merge, rm_stats_running_moments_merge_f32, (state: mom, other: momc), moments_merge);
export!("Number of values pushed.", rm_stats_running_moments_count, rm_stats_running_moments_count_f32, (state: momc, out: ocount), m_count);
export!("Mean, in the unit of the data.", rm_stats_running_moments_mean, rm_stats_running_moments_mean_f32, (state: momc, out: out), m_mean);
export!("Sample variance (divisor n - 1), in the squared unit.", rm_stats_running_moments_variance, rm_stats_running_moments_variance_f32, (state: momc, out: out), m_var);
export!("Population variance (divisor n), in the squared unit.", rm_stats_running_moments_variance_population, rm_stats_running_moments_variance_population_f32, (state: momc, out: out), m_varp);
export!("Sample standard deviation, in the unit of the data.", rm_stats_running_moments_standard_deviation, rm_stats_running_moments_standard_deviation_f32, (state: momc, out: out), m_sd);
export!("Standard error of the mean, in the unit of the data.", rm_stats_running_moments_standard_error, rm_stats_running_moments_standard_error_f32, (state: momc, out: out), m_se);
export!("Smallest value, in the unit of the data.", rm_stats_running_moments_min, rm_stats_running_moments_min_f32, (state: momc, out: out), m_min);
export!("Largest value, in the unit of the data.", rm_stats_running_moments_max, rm_stats_running_moments_max_f32, (state: momc, out: out), m_max);
export!("Skewness of the stream, unitless; `bias` 0 is biased, 1 is corrected.", rm_stats_running_moments_skewness, rm_stats_running_moments_skewness_f32, (state: momc, bias: option, out: out), m_skew);
export!("Excess kurtosis of the stream, unitless; `bias` 0 is biased, 1 is corrected.", rm_stats_running_moments_kurtosis, rm_stats_running_moments_kurtosis_f32, (state: momc, bias: option, out: out), m_kurt);
export!("Start a running weighted mean and variance. Call it before the first push.", rm_stats_running_weighted_init, rm_stats_running_weighted_init_f32, (state: wgt), weighted_init);
export!("Add one finite value with a finite weight above or equal to zero.", rm_stats_running_weighted_push, rm_stats_running_weighted_push_f32, (state: wgt, x: scalar, w: scalar), weighted_push);
export!("Add `x_len` values with their weights; the two lengths must be equal.", rm_stats_running_weighted_push_array, rm_stats_running_weighted_push_array_f32, (state: wgt, x: input, x_len: len, w: input, w_len: len), weighted_array);
export!("Merge the state `other` into `state`.", rm_stats_running_weighted_merge, rm_stats_running_weighted_merge_f32, (state: wgt, other: wgtc), weighted_merge);
export!("Number of values pushed.", rm_stats_running_weighted_count, rm_stats_running_weighted_count_f32, (state: wgtc, out: ocount), w_count);
export!("Sum of the weights.", rm_stats_running_weighted_sum_of_weights, rm_stats_running_weighted_sum_of_weights_f32, (state: wgtc, out: out), w_sum);
export!("Weighted mean, in the unit of the data.", rm_stats_running_weighted_mean, rm_stats_running_weighted_mean_f32, (state: wgtc, out: out), w_mean);
export!("Weighted variance (weighted sum divided by the sum of weights), in the squared unit.", rm_stats_running_weighted_variance, rm_stats_running_weighted_variance_f32, (state: wgtc, out: out), w_var);
export!("Start a running covariance and correlation of pairs. Call it before the first push.", rm_stats_running_covariance_init, rm_stats_running_covariance_init_f32, (state: cov), covariance_init);
export!("Add one pair of finite values.", rm_stats_running_covariance_push, rm_stats_running_covariance_push_f32, (state: cov, x: scalar, y: scalar), covariance_push);
export!("Add `x_len` pairs; the two lengths must be equal.", rm_stats_running_covariance_push_array, rm_stats_running_covariance_push_array_f32, (state: cov, x: input, x_len: len, y: input, y_len: len), covariance_array);
export!("Merge the state `other` into `state`.", rm_stats_running_covariance_merge, rm_stats_running_covariance_merge_f32, (state: cov, other: covc), covariance_merge);
export!("Number of pairs pushed.", rm_stats_running_covariance_count, rm_stats_running_covariance_count_f32, (state: covc, out: ocount), c_count);
export!("Sample covariance, in the product of the units of x and y.", rm_stats_running_covariance_covariance, rm_stats_running_covariance_covariance_f32, (state: covc, out: out), c_cov);
export!("Pearson correlation of the pairs, unitless.", rm_stats_running_covariance_correlation, rm_stats_running_covariance_correlation_f32, (state: covc, out: out), c_cor);
export!("Least squares slope of y on x, in the unit of y per unit of x.", rm_stats_running_covariance_slope, rm_stats_running_covariance_slope_f32, (state: covc, out: out), c_slope);
export!("Least squares intercept of y on x, in the unit of y.", rm_stats_running_covariance_intercept, rm_stats_running_covariance_intercept_f32, (state: covc, out: out), c_icpt);
export!("Start an exponentially weighted mean and variance with the smoothing factor `alpha`, above 0 and at most 1.", rm_stats_exponential_moments_init, rm_stats_exponential_moments_init_f32, (state: exp, alpha: scalar), exponential_init);
export!("Add one finite value.", rm_stats_exponential_moments_push, rm_stats_exponential_moments_push_f32, (state: exp, x: scalar), exponential_push);
export!("Add `data_len` finite values in order.", rm_stats_exponential_moments_push_array, rm_stats_exponential_moments_push_array_f32, (state: exp, data: input, data_len: len), exponential_array);
export!("Number of values pushed.", rm_stats_exponential_moments_count, rm_stats_exponential_moments_count_f32, (state: expc, out: ocount), e_count);
export!("Exponentially weighted mean, in the unit of the data.", rm_stats_exponential_moments_mean, rm_stats_exponential_moments_mean_f32, (state: expc, out: out), e_mean);
export!("Exponentially weighted variance, in the squared unit.", rm_stats_exponential_moments_variance, rm_stats_exponential_moments_variance_f32, (state: expc, out: out), e_var);
export!("Exponentially weighted standard deviation, in the unit of the data.", rm_stats_exponential_moments_standard_deviation, rm_stats_exponential_moments_standard_deviation_f32, (state: expc, out: out), e_sd);
/// Caller-owned state of a running histogram of `double` values (plain data). It keeps pointers to the edge and count buffers: those stay valid and unchanged until the last call that uses the state.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsHistogram {
    /// Opaque state words; set by `rm_stats_running_histogram_init`.
    pub words: [u64; 8],
}
/// Caller-owned state of a running histogram of `float` values (plain data). It keeps pointers to the edge and count buffers: those stay valid and unchanged until the last call that uses the state.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsHistogramF32 {
    /// Opaque state words; set by `rm_stats_running_histogram_init_f32`.
    pub words: [u64; 8],
}
/// Caller-owned state of a running quantile sketch of `double` values (plain data). It keeps pointers to the two count buffers: those stay valid and unchanged until the last call that uses the state.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsSketch {
    /// Opaque state words; set by `rm_stats_running_sketch_init`.
    pub words: [u64; 16],
}
/// Caller-owned state of a running quantile sketch of `float` values (plain data). It keeps pointers to the two count buffers: those stay valid and unchanged until the last call that uses the state.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsSketchF32 {
    /// Opaque state words; set by `rm_stats_running_sketch_init_f32`.
    pub words: [u64; 16],
}
/// A sketch quantile: the value, and 1 when the stated relative error holds for it, else 0.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsSketchQuantile<T = f64> {
    /// Quantile value, in the unit of the data.
    pub value: T,
    /// 1 when the relative error bound holds, else 0.
    pub bound_holds: i32,
}
/// Single-precision sketch quantile.
pub type RmStatsSketchQuantileF32 = RmStatsSketchQuantile<f32>;
/// Marks a state that an init call wrote into its last word.
const HELD_TAG: u64 = 0x524d_5354_4154_5331;
/// Links a C state struct to the core state that lives in its first words; the last word holds `HELD_TAG`.
trait Held {
    type Core;
    const WORDS: usize;
}
macro_rules! held {
    ($s:ty, $core:ty, $words:expr) => {
        impl Held for $s {
            type Core = $core;
            const WORDS: usize = $words;
        }
    };
}
held!(RmStatsHistogram, sm::RunningHistogram<'static, f64>, 8);
held!(RmStatsHistogramF32, sm::RunningHistogram<'static, f32>, 8);
held!(RmStatsSketch, sm::QuantileSketch<'static, f64>, 16);
held!(RmStatsSketchF32, sm::QuantileSketch<'static, f32>, 16);
fn not_started(params: Params) -> Fault {
    Fault::new(
        positioned(
            RM_STATS_INVALID_INPUT,
            params.iter().position(|n| n.contains(&"state")),
        ),
        "state",
        "was not started with its init function",
    )
}
unsafe fn held_ready<S: Held>(p: *const S) -> bool {
    const {
        assert!(
            size_of::<S::Core>() <= (S::WORDS - 1) * 8
                && align_of::<S::Core>() <= align_of::<u64>()
                && size_of::<S>() == S::WORDS * 8
        );
    };
    // SAFETY: nonnull, aligned state of `WORDS` plain words; every bit pattern of a word is valid.
    let last = p.cast::<u64>().wrapping_add(S::WORDS - 1);
    // SAFETY: `last` is the final word of the state.
    let tag = unsafe { last.read() };
    tag == HELD_TAG
}
unsafe fn held_ref<'a, S: Held>(p: *const S, params: Params) -> Result<&'a S::Core, Fault> {
    // SAFETY: nonnull state.
    if !unsafe { held_ready(p) } {
        return Err(not_started(params));
    }
    // SAFETY: the tag says that init wrote a core state into the words; the caller keeps the buffers it gave.
    Ok(unsafe { &*p.cast::<S::Core>() })
}
unsafe fn held_mut<'a, S: Held>(p: *mut S, params: Params) -> Result<&'a mut S::Core, Fault> {
    // SAFETY: nonnull state.
    if !unsafe { held_ready(p) } {
        return Err(not_started(params));
    }
    // SAFETY: as `held_ref`, and the caller owns the state exclusively.
    Ok(unsafe { &mut *p.cast::<S::Core>() })
}
unsafe fn held_put<S: Held>(p: *mut S, core: S::Core) {
    // SAFETY: nonnull, writable, aligned state; the core fits in the words (see `held_ready`).
    unsafe { p.cast::<S::Core>().write(core) };
    // SAFETY: the last word is inside the state and aligned for a word.
    let last = p.cast::<u64>().wrapping_add(S::WORDS - 1);
    // SAFETY: `last` is the final word of the writable state.
    unsafe { last.write(HELD_TAG) };
}
#[rustfmt::skip]
unsafe fn histogram_init<S: Held<Core = sm::RunningHistogram<'static, N>>, N: Float + 'static>(s: *mut S, e: *const N, en: usize, c: *mut u64, cn: usize, p: Params) -> Result<(), Fault> {
    // SAFETY: nonnull buffers valid for their lengths; the caller keeps them while the state is in use.
    let edges = unsafe { view(e, en) };
    // SAFETY: nonnull buffer valid for its length.
    let counts = unsafe { view_mut(c, cn) };
    let core = sm::RunningHistogram::new(edges, counts).map_err(|e| fault_of(&e, p))?;
    // SAFETY: nonnull, writable state.
    unsafe { held_put(s, core) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn histogram_array<S: Held<Core = sm::RunningHistogram<'static, N>>, N: Float + 'static>(s: *mut S, d: *const N, n: usize, p: Params) -> Result<(), Fault> {
    // SAFETY: nonnull state and input.
    let c = unsafe { held_mut(s, p)? };
    // SAFETY: nonnull input valid for its length.
    let d = unsafe { view(d, n) };
    c.push_slice(d).map_err(|e| fault_of(&e, p))
}
#[rustfmt::skip]
unsafe fn histogram_skip<S: Held<Core = sm::RunningHistogram<'static, N>>, N: Float + 'static>(s: *mut S, d: *const N, n: usize, skipped: *mut usize, p: Params) -> Result<(), Fault> {
    // SAFETY: nonnull state and input.
    let c = unsafe { held_mut(s, p)? };
    // SAFETY: nonnull input valid for its length.
    let d = unsafe { view(d, n) };
    let k = c.push_slice_skipping(d).map_err(|e| fault_of(&e, p))?;
    // SAFETY: nonnull writable output.
    unsafe { put(skipped, k) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn histogram_merge<S: Held<Core = sm::RunningHistogram<'static, N>>, N: Float + 'static>(s: *mut S, other: *const S, p: Params) -> Result<(), Fault> {
    // SAFETY: nonnull, distinct states.
    let a = unsafe { held_mut(s, p)? };
    // SAFETY: nonnull state.
    let b = unsafe { held_ref(other, p)? };
    a.merge(b).map_err(|e| fault_of(&e, p))
}
#[rustfmt::skip]
unsafe fn histogram_quantile<S: Held<Core = sm::RunningHistogram<'static, N>>, N: Float + 'static>(s: *const S, q: N, out: *mut RmStatsInterval<N>, p: Params) -> Result<(), Fault> {
    // SAFETY: nonnull state.
    let c = unsafe { held_ref(s, p)? };
    let (lower, upper) = c.quantile_bins(q).map_err(|e| fault_of(&e, p))?;
    // SAFETY: nonnull writable output.
    unsafe { put(out, RmStatsInterval { lower, upper }) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn sketch_init<S: Held<Core = sm::QuantileSketch<'static, N>>, N: Float + 'static>(a: (*mut S, N, N, *mut u64, usize, *mut u64, usize), p: Params) -> Result<(), Fault> {
    let (s, relative_error, min_abs, pos, pn, neg, nn) = a;
    // SAFETY: nonnull buffers valid for their lengths, not overlapping; the caller keeps them while the state is in use.
    let pos = unsafe { view_mut(pos, pn) };
    // SAFETY: as above.
    let neg = unsafe { view_mut(neg, nn) };
    let core = sm::QuantileSketch::new(relative_error, min_abs, pos, neg).map_err(|e| fault_of(&e, p))?;
    // SAFETY: nonnull, writable state.
    unsafe { held_put(s, core) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn sketch_array<S: Held<Core = sm::QuantileSketch<'static, N>>, N: Float + 'static>(s: *mut S, d: *const N, n: usize, p: Params) -> Result<(), Fault> {
    // SAFETY: nonnull state and input.
    let c = unsafe { held_mut(s, p)? };
    // SAFETY: nonnull input valid for its length.
    let d = unsafe { view(d, n) };
    c.push_slice(d).map_err(|e| fault_of(&e, p))
}
#[rustfmt::skip]
unsafe fn sketch_skip<S: Held<Core = sm::QuantileSketch<'static, N>>, N: Float + 'static>(s: *mut S, d: *const N, n: usize, skipped: *mut usize, p: Params) -> Result<(), Fault> {
    // SAFETY: nonnull state and input.
    let c = unsafe { held_mut(s, p)? };
    // SAFETY: nonnull input valid for its length.
    let d = unsafe { view(d, n) };
    let k = c.push_slice_skipping(d).map_err(|e| fault_of(&e, p))?;
    // SAFETY: nonnull writable output.
    unsafe { put(skipped, k) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn sketch_merge<S: Held<Core = sm::QuantileSketch<'static, N>>, N: Float + 'static>(s: *mut S, other: *const S, p: Params) -> Result<(), Fault> {
    // SAFETY: nonnull, distinct states.
    let a = unsafe { held_mut(s, p)? };
    // SAFETY: nonnull state.
    let b = unsafe { held_ref(other, p)? };
    a.merge(b).map_err(|e| fault_of(&e, p))
}
#[rustfmt::skip]
unsafe fn sketch_quantile<S: Held<Core = sm::QuantileSketch<'static, N>>, N: Float + 'static>(s: *const S, q: N, out: *mut RmStatsSketchQuantile<N>, p: Params) -> Result<(), Fault> {
    // SAFETY: nonnull state.
    let c = unsafe { held_ref(s, p)? };
    let r = c.quantile(q).map_err(|e| fault_of(&e, p))?;
    // SAFETY: nonnull writable output.
    unsafe { put(out, RmStatsSketchQuantile { value: r.value, bound_holds: i32::from(r.bound_holds) }) };
    Ok(())
}
export!("Start a running histogram with bin `edges` (strictly increasing, `edges_len` = `counts_len` + 1). The state keeps both pointers: do not free or change the buffers until the last call. `counts` receives the count of each bin.", rm_stats_running_histogram_init, rm_stats_running_histogram_init_f32, (state: hist, edges: input, edges_len: len, counts: ocount, counts_len: len), histogram_init);
export!("Add `data_len` finite values to the histogram. A failing value stops the call before any change.", rm_stats_running_histogram_push_array, rm_stats_running_histogram_push_array_f32, (state: hist, data: input, data_len: len), histogram_array);
export!("Add the finite values of `data_len` values to the histogram; `skipped` is the number of values that were not finite.", rm_stats_running_histogram_push_array_skipping, rm_stats_running_histogram_push_array_skipping_f32, (state: hist, data: input, data_len: len, skipped: index), histogram_skip);
export!("Merge the histogram `other` into `state`; the edges must be equal.", rm_stats_running_histogram_merge, rm_stats_running_histogram_merge_f32, (state: hist, other: histc), histogram_merge);
export!("Bin that holds the quantile `q` in [0, 1]: its lower and upper edge, in the unit of the data.", rm_stats_running_histogram_quantile_bins, rm_stats_running_histogram_quantile_bins_f32, (state: histc, q: scalar, out: pair), histogram_quantile);
export!("Start a running quantile sketch with a relative error in (0, 1) and the smallest absolute value `min_abs` above 0; `pos` and `neg` are count buffers of the same length. The state keeps both pointers: do not free or change the buffers until the last call.", rm_stats_running_sketch_init, rm_stats_running_sketch_init_f32, (state: sketch, relative_error: scalar, min_abs: scalar, pos: ocount, pos_len: len, neg: ocount, neg_len: len), sketch_init);
export!("Add `data_len` finite values to the sketch. A failing value stops the call before any change.", rm_stats_running_sketch_push_array, rm_stats_running_sketch_push_array_f32, (state: sketch, data: input, data_len: len), sketch_array);
export!("Add the finite values of `data_len` values to the sketch; `skipped` is the number of values that were not finite.", rm_stats_running_sketch_push_array_skipping, rm_stats_running_sketch_push_array_skipping_f32, (state: sketch, data: input, data_len: len, skipped: index), sketch_skip);
export!("Merge the sketch `other` into `state`; the error, range and length must be equal.", rm_stats_running_sketch_merge, rm_stats_running_sketch_merge_f32, (state: sketch, other: sketchc), sketch_merge);
export!("Quantile `q` in [0, 1] of the values: the value, and whether the relative error bound holds for it.", rm_stats_running_sketch_quantile, rm_stats_running_sketch_quantile_f32, (state: sketchc, q: scalar, out: skq), sketch_quantile);
/// Length in values of the work buffer of a polynomial or multiple fit of n points and p columns.
#[unsafe(no_mangle)]
pub extern "C" fn rm_stats_fit_work_len(n: usize, p: usize) -> usize {
    rg::fit_work_len(n, p)
}
/// Length in values of the work buffer of a Theil-Sen fit of n points.
#[unsafe(no_mangle)]
pub extern "C" fn rm_stats_theil_sen_work_len(n: usize) -> usize {
    rg::theil_sen_work_len(n)
}
/// Extract the error kind from an encoded code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_stats_error_kind(code: i32) -> i32 {
    code & 255
}
/// Static null-terminated name of an error kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_stats_error_kind_name(code: i32) -> *const c_char {
    match rm_stats_error_kind(code) {
        RM_STATS_OK => c"ok",
        RM_STATS_INVALID_INPUT => c"invalid_input",
        RM_STATS_NO_VALUE => c"no_value",
        RM_STATS_NULL_POINTER => c"null_pointer",
        RM_STATS_PANIC => c"panic",
        RM_STATS_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// A t test result: statistic, degrees of freedom, three p-values, estimate, error and interval.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsTTestResult<T = f64> {
    /// The t statistic.
    pub statistic: T,
    /// Degrees of freedom.
    pub df: T,
    /// Two-sided p-value.
    pub p_two_sided: T,
    /// P(T <= t).
    pub p_less: T,
    /// P(T >= t).
    pub p_greater: T,
    /// Mean or difference of means, in the unit of the data.
    pub estimate: T,
    /// Standard error of the estimate, in the unit of the data.
    pub standard_error: T,
    /// Lower end of the confidence interval of the estimate.
    pub ci_low: T,
    /// Upper end of the confidence interval of the estimate.
    pub ci_high: T,
}
/// Single-precision t test result.
pub type RmStatsTTestResultF32 = RmStatsTTestResult<f32>;
/// One-way analysis of variance table and effect sizes.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsAnovaResult<T = f64> {
    /// Sum of squares between groups.
    pub ss_between: T,
    /// Sum of squares within groups.
    pub ss_within: T,
    /// Total sum of squares.
    pub ss_total: T,
    /// Degrees of freedom between groups.
    pub df_between: T,
    /// Degrees of freedom within groups.
    pub df_within: T,
    /// Mean square between groups.
    pub ms_between: T,
    /// Mean square within groups.
    pub ms_within: T,
    /// F statistic.
    pub f: T,
    /// Upper tail p-value of F.
    pub p_value: T,
    /// Eta squared, unitless.
    pub eta_squared: T,
    /// Omega squared, unitless.
    pub omega_squared: T,
}
/// Single-precision analysis of variance result.
pub type RmStatsAnovaResultF32 = RmStatsAnovaResult<f32>;
/// Kruskal-Wallis statistic, degrees of freedom, p-value and tie correction.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsKruskalWallisResult<T = f64> {
    /// The H statistic.
    pub h: T,
    /// Degrees of freedom.
    pub df: T,
    /// Chi-square p-value.
    pub p_value: T,
    /// Tie correction divisor.
    pub tie_correction: T,
}
/// Single-precision Kruskal-Wallis result.
pub type RmStatsKruskalWallisResultF32 = RmStatsKruskalWallisResult<f32>;
/// F test of two variances.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsFTestResult<T = f64> {
    /// The F statistic, unitless.
    pub statistic: T,
    /// Numerator degrees of freedom.
    pub df1: T,
    /// Denominator degrees of freedom.
    pub df2: T,
    /// P(F <= f).
    pub p_less: T,
    /// P(F >= f).
    pub p_greater: T,
    /// Two-sided p-value.
    pub p_two_sided: T,
}
/// Single-precision F test result.
pub type RmStatsFTestResultF32 = RmStatsFTestResult<f32>;
/// Levene or Brown-Forsythe test.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsLeveneResult<T = f64> {
    /// The W statistic, unitless.
    pub statistic: T,
    /// Numerator degrees of freedom.
    pub df1: T,
    /// Denominator degrees of freedom.
    pub df2: T,
    /// The p-value.
    pub p: T,
}
/// Single-precision Levene result.
pub type RmStatsLeveneResultF32 = RmStatsLeveneResult<f32>;
/// Bartlett test.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsBartlettResult<T = f64> {
    /// The chi-square statistic, unitless.
    pub statistic: T,
    /// Degrees of freedom.
    pub df: T,
    /// The p-value.
    pub p: T,
}
/// Single-precision Bartlett result.
pub type RmStatsBartlettResultF32 = RmStatsBartlettResult<f32>;
use ricemath_descriptive_stats as rm;
impl<T> From<rm::TTestResult<T>> for RmStatsTTestResult<T> {
    #[rustfmt::skip]
    fn from(r: rm::TTestResult<T>) -> Self {
        Self { statistic: r.statistic, df: r.df, p_two_sided: r.p_two_sided, p_less: r.p_less, p_greater: r.p_greater,
            estimate: r.estimate, standard_error: r.standard_error, ci_low: r.ci_low, ci_high: r.ci_high }
    }
}
impl<T> From<rm::anova::AnovaResult<T>> for RmStatsAnovaResult<T> {
    #[rustfmt::skip]
    fn from(r: rm::anova::AnovaResult<T>) -> Self {
        Self { ss_between: r.ss_between, ss_within: r.ss_within, ss_total: r.ss_total, df_between: r.df_between,
            df_within: r.df_within, ms_between: r.ms_between, ms_within: r.ms_within, f: r.f, p_value: r.p_value,
            eta_squared: r.eta_squared, omega_squared: r.omega_squared }
    }
}
impl<T> From<rm::anova::KruskalWallisResult<T>> for RmStatsKruskalWallisResult<T> {
    fn from(r: rm::anova::KruskalWallisResult<T>) -> Self {
        Self {
            h: r.h,
            df: r.df,
            p_value: r.p_value,
            tie_correction: r.tie_correction,
        }
    }
}
impl<T> From<rm::variance_tests::FTestResult<T>> for RmStatsFTestResult<T> {
    fn from(r: rm::variance_tests::FTestResult<T>) -> Self {
        Self {
            statistic: r.statistic,
            df1: r.df1,
            df2: r.df2,
            p_less: r.p_less,
            p_greater: r.p_greater,
            p_two_sided: r.p_two_sided,
        }
    }
}
impl<T> From<rm::variance_tests::LeveneResult<T>> for RmStatsLeveneResult<T> {
    fn from(r: rm::variance_tests::LeveneResult<T>) -> Self {
        Self {
            statistic: r.statistic,
            df1: r.df1,
            df2: r.df2,
            p: r.p,
        }
    }
}
impl<T> From<rm::variance_tests::BartlettResult<T>> for RmStatsBartlettResult<T> {
    fn from(r: rm::variance_tests::BartlettResult<T>) -> Self {
        Self {
            statistic: r.statistic,
            df: r.df,
            p: r.p,
        }
    }
}
/// The most groups that one C call takes (the boundary allocates nothing).
const MAX_GROUPS: usize = 256;
fn bad(params: Params, name: &'static str, reason: &'static str) -> Fault {
    let at = params.iter().position(|n| n.contains(&name));
    Fault::new(positioned(RM_STATS_INVALID_INPUT, at), name, reason)
}
/// Cuts the flat values into groups by the sizes; the sizes must add up to the number of values.
#[rustfmt::skip]
unsafe fn cut<'a, 'b, T>(values: In<T>, sizes: In<usize>, buf: &'b mut [&'a [T]; MAX_GROUPS], params: Params) -> Result<&'b [&'a [T]], Fault> {
    if sizes.n > MAX_GROUPS {
        return Err(bad(params, "sizes", "has more than 256 groups"));
    }
    // SAFETY: the export contract.
    let (all, sizes) = (unsafe { values.get() }, unsafe { sizes.get() });
    let mut rest = all;
    for (slot, &size) in buf.iter_mut().zip(sizes) {
        if size > rest.len() {
            return Err(bad(params, "sizes", "do not add up to the number of values"));
        }
        let (head, tail) = rest.split_at(size);
        *slot = head;
        rest = tail;
    }
    if !rest.is_empty() {
        return Err(bad(params, "sizes", "do not add up to the number of values"));
    }
    buf.get(..sizes.len()).ok_or_else(|| bad(params, "sizes", "has more than 256 groups"))
}
type TOut<T> = *mut RmStatsTTestResult<T>;
#[rustfmt::skip]
unsafe fn t_one<T: Float>((x, xn, mu0, confidence, out): (*const T, usize, T, T, TOut<T>), params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let v = rm::t_test_one_sample(unsafe { view(x, xn) }, mu0, confidence).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v.into()) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn t_two<T: Float>((x, xn, y, yn, variances, confidence, out): (*const T, usize, *const T, usize, i32, T, TOut<T>), params: Params) -> Result<(), Fault> {
    let variances = choice(variances, &[rm::Variances::Pooled, rm::Variances::Welch], "variances", params)?;
    // SAFETY: the export contract.
    let (x, y) = (unsafe { view(x, xn) }, unsafe { view(y, yn) });
    let v = rm::t_test_two_sample(x, y, variances, confidence).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v.into()) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn t_paired<T: Float>((x, xn, y, yn, confidence, out): (*const T, usize, *const T, usize, T, TOut<T>), params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let (x, y) = (unsafe { view(x, xn) }, unsafe { view(y, yn) });
    let v = rm::t_test_paired(x, y, confidence).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v.into()) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn t_one_summary<T: Float>((mean, sd, n, mu0, confidence, out): (T, T, usize, T, T, TOut<T>), params: Params) -> Result<(), Fault> {
    let v = rm::t_test_one_sample_from_summary(mean, sd, n, mu0, confidence).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v.into()) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn t_two_summary<T: Float>((mean1, sd1, n1, mean2, sd2, n2, variances, confidence, out): (T, T, usize, T, T, usize, i32, T, TOut<T>), params: Params) -> Result<(), Fault> {
    let variances = choice(variances, &[rm::Variances::Pooled, rm::Variances::Welch], "variances", params)?;
    let v = rm::t_test_two_sample_from_summary(mean1, sd1, n1, mean2, sd2, n2, variances, confidence).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v.into()) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn anova_run<T: Float>((values, vn, sizes, k, out): (*const T, usize, *const usize, usize, *mut RmStatsAnovaResult<T>), params: Params) -> Result<(), Fault> {
    let mut buf: [&[T]; MAX_GROUPS] = [&[]; MAX_GROUPS];
    // SAFETY: the export contract.
    let g = unsafe { cut(In { p: values, n: vn }, In { p: sizes, n: k }, &mut buf, params) }?;
    let v = rm::anova_one_way(g).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v.into()) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn anova_summary<T: Float>((n, mean, sd, k, out): (*const usize, *const T, *const T, usize, *mut RmStatsAnovaResult<T>), params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let (n, mean, sd) = (unsafe { view(n, k) }, unsafe { view(mean, k) }, unsafe { view(sd, k) });
    let v = rm::anova_one_way_from_summary(n, mean, sd).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v.into()) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn kruskal_run<T: Float>((values, vn, sizes, k, scratch, sn, order, on, out): (*const T, usize, *const usize, usize, *mut T, usize, *mut usize, usize, *mut RmStatsKruskalWallisResult<T>), params: Params) -> Result<(), Fault> {
    let mut buf: [&[T]; MAX_GROUPS] = [&[]; MAX_GROUPS];
    // SAFETY: the export contract.
    let g = unsafe { cut(In { p: values, n: vn }, In { p: sizes, n: k }, &mut buf, params) }?;
    // SAFETY: the export contract.
    let (s, o) = (unsafe { view_mut(scratch, sn) }, unsafe { view_mut(order, on) });
    let v = rm::kruskal_wallis(g, s, o).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v.into()) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn f_test<T: Float>((x, xn, y, yn, out): (*const T, usize, *const T, usize, *mut RmStatsFTestResult<T>), params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let (x, y) = (unsafe { view(x, xn) }, unsafe { view(y, yn) });
    let v = rm::f_test_variances(x, y).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v.into()) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn levene_run<T: Float>((values, vn, sizes, k, centre, trim, work, wn, out): (*const T, usize, *const usize, usize, i32, T, *mut T, usize, *mut RmStatsLeveneResult<T>), params: Params) -> Result<(), Fault> {
    let centre = match centre {
        0 => rm::variance_tests::Centre::Mean,
        1 => rm::variance_tests::Centre::Median,
        2 => rm::variance_tests::Centre::Trimmed(trim),
        _ => return Err(bad(params, "centre", "is not a valid code")),
    };
    let mut buf: [&[T]; MAX_GROUPS] = [&[]; MAX_GROUPS];
    // SAFETY: the export contract.
    let g = unsafe { cut(In { p: values, n: vn }, In { p: sizes, n: k }, &mut buf, params) }?;
    // SAFETY: the export contract.
    let w = unsafe { view_mut(work, wn) };
    let v = rm::levene(g, centre, w).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v.into()) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn brown_run<T: Float>((values, vn, sizes, k, work, wn, out): (*const T, usize, *const usize, usize, *mut T, usize, *mut RmStatsLeveneResult<T>), params: Params) -> Result<(), Fault> {
    let mut buf: [&[T]; MAX_GROUPS] = [&[]; MAX_GROUPS];
    // SAFETY: the export contract.
    let g = unsafe { cut(In { p: values, n: vn }, In { p: sizes, n: k }, &mut buf, params) }?;
    // SAFETY: the export contract.
    let w = unsafe { view_mut(work, wn) };
    let v = rm::brown_forsythe(g, w).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v.into()) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn bartlett_run<T: Float>((values, vn, sizes, k, out): (*const T, usize, *const usize, usize, *mut RmStatsBartlettResult<T>), params: Params) -> Result<(), Fault> {
    let mut buf: [&[T]; MAX_GROUPS] = [&[]; MAX_GROUPS];
    // SAFETY: the export contract.
    let g = unsafe { cut(In { p: values, n: vn }, In { p: sizes, n: k }, &mut buf, params) }?;
    let v = rm::bartlett(g).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v.into()) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn bartlett_summary<T: Float>((n, variance, k, out): (*const usize, *const T, usize, *mut RmStatsBartlettResult<T>), params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let (n, variance) = (unsafe { view(n, k) }, unsafe { view(variance, k) });
    let v = rm::bartlett_from_summary(n, variance).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v.into()) };
    Ok(())
}
via!(cohen, pair, rm::cohen_d, (x: *const T, xn: usize, y: *const T, yn: usize, out: *mut T));
via!(hedges, pair, rm::hedges_g, (x: *const T, xn: usize, y: *const T, yn: usize, out: *mut T));
export!("One-sample t test of a mean against mu0; confidence is a fraction.", rm_stats_t_test_one_sample, rm_stats_t_test_one_sample_f32, (x: input, x_len: len, mu0: scalar, confidence: scalar, out: ttest), t_one);
export!("Two-sample t test; variances 0 pooled, 1 Welch; confidence is a fraction.", rm_stats_t_test_two_sample, rm_stats_t_test_two_sample_f32, (x: input, x_len: len, y: input, y_len: len, variances: option, confidence: scalar, out: ttest), t_two);
export!("Paired t test of x minus y; confidence is a fraction.", rm_stats_t_test_paired, rm_stats_t_test_paired_f32, (x: input, x_len: len, y: input, y_len: len, confidence: scalar, out: ttest), t_paired);
export!("One-sample t test from the mean, standard deviation and count.", rm_stats_t_test_one_sample_from_summary, rm_stats_t_test_one_sample_from_summary_f32, (mean: scalar, sd: scalar, n: len, mu0: scalar, confidence: scalar, out: ttest), t_one_summary);
export!("Two-sample t test from the means, standard deviations and counts.", rm_stats_t_test_two_sample_from_summary, rm_stats_t_test_two_sample_from_summary_f32, (mean1: scalar, sd1: scalar, n1: len, mean2: scalar, sd2: scalar, n2: len, variances: option, confidence: scalar, out: ttest), t_two_summary);
export!("Cohen d effect size of two samples, unitless.", rm_stats_cohen_d, rm_stats_cohen_d_f32, (x: input, x_len: len, y: input, y_len: len, out: out), cohen);
export!("Hedges g effect size of two samples, unitless.", rm_stats_hedges_g, rm_stats_hedges_g_f32, (x: input, x_len: len, y: input, y_len: len, out: out), hedges);
export!("One-way analysis of variance; values are the groups end to end, sizes their lengths.", rm_stats_anova_one_way, rm_stats_anova_one_way_f32, (values: input, values_len: len, sizes: sizes, group_count: len, out: anova), anova_run);
export!("One-way analysis of variance from counts, means and standard deviations.", rm_stats_anova_one_way_from_summary, rm_stats_anova_one_way_from_summary_f32, (n: sizes, mean: input, sd: input, group_count: len, out: anova), anova_summary);
export!("Kruskal-Wallis test; scratch holds 2 N values and order holds N indexes.", rm_stats_kruskal_wallis, rm_stats_kruskal_wallis_f32, (values: input, values_len: len, sizes: sizes, group_count: len, scratch: scratch, scratch_len: len, order: index, order_len: len, out: kruskal), kruskal_run);
export!("F test of two variances.", rm_stats_f_test_variances, rm_stats_f_test_variances_f32, (x: input, x_len: len, y: input, y_len: len, out: ftest), f_test);
export!("Levene test; centre 0 mean, 1 median, 2 trimmed by trim; work holds N values.", rm_stats_levene, rm_stats_levene_f32, (values: input, values_len: len, sizes: sizes, group_count: len, centre: option, trim: scalar, work: scratch, work_len: len, out: levene), levene_run);
export!("Brown-Forsythe test (Levene about the median); work holds N values.", rm_stats_brown_forsythe, rm_stats_brown_forsythe_f32, (values: input, values_len: len, sizes: sizes, group_count: len, work: scratch, work_len: len, out: levene), brown_run);
export!("Bartlett test of equal variances.", rm_stats_bartlett, rm_stats_bartlett_f32, (values: input, values_len: len, sizes: sizes, group_count: len, out: bartlett), bartlett_run);
export!("Bartlett test from counts and variances.", rm_stats_bartlett_from_summary, rm_stats_bartlett_from_summary_f32, (n: sizes, variance: input, group_count: len, out: bartlett), bartlett_summary);
static VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), "\0");
/// Static null-terminated crate version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_stats_version() -> *const c_char {
    VERSION.as_ptr().cast()
}
/// Statistic, mean, variance and approximate p-value of the Anderson-Darling k-sample test.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsAdK<T = f64> {
    /// Unitless statistic.
    pub statistic: T,
    /// Unitless mean of the statistic.
    pub mean: T,
    /// Unitless variance of the statistic.
    pub variance: T,
    /// Unitless approximate p-value.
    pub p_value: T,
}
/// Single-precision Anderson-Darling k-sample result.
pub type RmStatsAdKF32 = RmStatsAdK<f32>;
/// Step count and mass below the first step of a product-limit estimate.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsKaplanMeier<T = f64> {
    /// Number of distinct detected values written to the output buffers.
    pub steps: usize,
    /// Estimated probability below the first step.
    pub below_first: T,
    /// Greenwood variance of that probability.
    pub below_first_variance: T,
}
/// Single-precision product-limit summary.
pub type RmStatsKaplanMeierF32 = RmStatsKaplanMeier<f32>;
/// Mean of a product-limit estimate and its variance.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsKaplanMeierMean<T = f64> {
    /// Mean, in the unit of the data.
    pub mean: T,
    /// Variance of the mean, in the squared unit of the data.
    pub variance: T,
    /// 1 when the mean is a bound, else 0.
    pub restricted: i32,
}
/// Single-precision product-limit mean.
pub type RmStatsKaplanMeierMeanF32 = RmStatsKaplanMeierMean<f32>;
/// Score, variance, statistic and p-value of a two-sample test with limits.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsLogrank<T = f64> {
    /// Weighted score.
    pub score: T,
    /// Variance of the score.
    pub variance: T,
    /// Unitless standardized statistic.
    pub statistic: T,
    /// Unitless p-value.
    pub p_value: T,
}
/// Single-precision two-sample result with limits.
pub type RmStatsLogrankF32 = RmStatsLogrank<f32>;
/// Coefficient, score, variance, statistic and p-value of the Kendall test with limits.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsCensoredKendall<T = f64> {
    /// Unitless coefficient.
    pub tau: T,
    /// Score.
    pub score: T,
    /// Variance of the score.
    pub variance: T,
    /// Unitless standardized statistic.
    pub statistic: T,
    /// Unitless p-value.
    pub p_value: T,
}
/// Single-precision Kendall result with limits.
pub type RmStatsCensoredKendallF32 = RmStatsCensoredKendall<f32>;
use ricemath_descriptive_stats::censored as ce;
use ricemath_descriptive_stats::ecdf_tests as ec;
fn index_of(params: Params, name: &str) -> Option<usize> {
    params.iter().position(|names| names.contains(&name))
}
/// The 0 or 1 bytes of a C flag array as booleans; any other byte is an invalid input.
unsafe fn flags_of<'a>(
    p: *const u8,
    n: usize,
    name: &'static str,
    params: Params,
) -> Result<&'a [bool], Fault> {
    // SAFETY: the export contract: nonnull, valid for n bytes.
    let bytes = unsafe { view(p, n) };
    if bytes.iter().any(|&b| b > 1) {
        return Err(Fault::new(
            positioned(RM_STATS_INVALID_INPUT, index_of(params, name)),
            name,
            "must hold only 0 or 1",
        ));
    }
    // SAFETY: every byte is 0 or 1, the two valid values of bool, which has the size and alignment of u8.
    Ok(unsafe { core::slice::from_raw_parts(p.cast::<bool>(), n) })
}
fn censoring(v: i32, params: Params) -> Result<ce::Censoring, Fault> {
    choice(
        v,
        &[ce::Censoring::Right, ce::Censoring::Left],
        "censoring",
        params,
    )
}
#[rustfmt::skip]
unsafe fn sf1<T: Float>(x: T, out: *mut T, f: fn(T) -> Result<T, Error>, params: Params) -> Result<(), Fault> {
    let v = f(x).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v) };
    Ok(())
}
via!(kolmogorov_sf, sf1, ec::kolmogorov_sf, (x: T, out: *mut T));
via!(kuiper_sf, sf1, ec::kuiper_sf, (x: T, out: *mut T));
export!("Kolmogorov limit-law tail probability, unitless.", rm_stats_kolmogorov_sf, rm_stats_kolmogorov_sf_f32, (x: scalar, out: out), kolmogorov_sf);
export!("Kuiper limit-law tail probability, unitless.", rm_stats_kuiper_sf, rm_stats_kuiper_sf_f32, (x: scalar, out: out), kuiper_sf);
/// Scratch length that `rm_stats_ks_one_sample` needs for n values with the exact method.
#[unsafe(no_mangle)]
pub extern "C" fn rm_stats_ks_one_sample_work_len(n: usize) -> usize {
    ec::ks_one_sample_work_len(n)
}
#[rustfmt::skip]
unsafe fn exact_sf<T: Float>(n: usize, d: T, s: *mut T, sn: usize, out: *mut T, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let s = unsafe { view_mut(s, sn) };
    let v = ec::kolmogorov_exact_sf(n, d, s).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v) };
    Ok(())
}
export!("Exact Kolmogorov tail probability of n values at distance d, unitless.", rm_stats_kolmogorov_exact_sf, rm_stats_kolmogorov_exact_sf_f32, (n: len, d: scalar, scratch: scratch, scratch_len: len, out: out), exact_sf);
#[rustfmt::skip]
unsafe fn ad_sf<T: Float>(x: T, copies: usize, out: *mut T, params: Params) -> Result<(), Fault> {
    let v = ec::anderson_darling_sf(x, copies).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v) };
    Ok(())
}
export!("Anderson-Darling limit-law tail probability, unitless.", rm_stats_anderson_darling_sf, rm_stats_anderson_darling_sf_f32, (x: scalar, copies: len, out: out), ad_sf);
#[rustfmt::skip]
unsafe fn ad_sf_at<T: Float>(x: T, copies: usize, c: T, out: *mut T, params: Params) -> Result<(), Fault> {
    let v = ec::anderson_darling_sf_at(x, copies, c).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v) };
    Ok(())
}
export!("Anderson-Darling limit-law tail probability on a chosen contour position, unitless.", rm_stats_anderson_darling_sf_at, rm_stats_anderson_darling_sf_at_f32, (x: scalar, copies: len, c: scalar, out: out), ad_sf_at);
type CdfTest<T> = fn(&mut [T]) -> Result<ricemath_descriptive_stats::TestResult<T>, Error>;
#[rustfmt::skip]
unsafe fn cdf_test<T: Float>(v: *mut T, n: usize, out: *mut RmStatsTestResult<T>, f: CdfTest<T>, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract: nonnull, valid for n values, not aliased.
    let v = unsafe { view_mut(v, n) };
    let r = f(v).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, r.into()) };
    Ok(())
}
via!(kuiper_one, cdf_test, ec::kuiper_one_sample, (v: *mut T, n: usize, out: *mut RmStatsTestResult<T>));
via!(ad_one, cdf_test, ec::anderson_darling_one_sample, (v: *mut T, n: usize, out: *mut RmStatsTestResult<T>));
export!("Kuiper one-sample test of CDF values (the input is reordered): statistic and p-value.", rm_stats_kuiper_one_sample, rm_stats_kuiper_one_sample_f32, (cdf_values: scratch, cdf_values_len: len, out: output), kuiper_one);
export!("Anderson-Darling one-sample test of CDF values (the input is reordered): statistic and p-value.", rm_stats_anderson_darling_one_sample, rm_stats_anderson_darling_one_sample_f32, (cdf_values: scratch, cdf_values_len: len, out: output), ad_one);
#[rustfmt::skip]
unsafe fn ks_one<T: Float>(v: *mut T, n: usize, m: i32, s: *mut T, sn: usize, out: *mut RmStatsTestResult<T>, params: Params) -> Result<(), Fault> {
    let m = choice(m, &[Method::Exact, Method::Asymptotic], "method", params)?;
    // SAFETY: the export contract.
    let (v, s) = (unsafe { view_mut(v, n) }, unsafe { view_mut(s, sn) });
    let r = ec::ks_one_sample(v, m, s).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, r.into()) };
    Ok(())
}
export!("Kolmogorov-Smirnov one-sample test of CDF values (the input is reordered): statistic and p-value.", rm_stats_ks_one_sample, rm_stats_ks_one_sample_f32, (cdf_values: scratch, cdf_values_len: len, method: option, scratch: scratch, scratch_len: len, out: output), ks_one);
#[rustfmt::skip]
unsafe fn ks_two<T: Float>((x, xn, y, yn, m, s, sn, out): (*const T, usize, *const T, usize, i32, *mut T, usize, *mut RmStatsTestResult<T>), params: Params) -> Result<(), Fault> {
    let m = choice(m, &[Method::Exact, Method::Asymptotic], "method", params)?;
    // SAFETY: the export contract.
    let (x, y, s) = (unsafe { view(x, xn) }, unsafe { view(y, yn) }, unsafe { view_mut(s, sn) });
    let r = ec::ks_two_sample(x, y, m, s).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, r.into()) };
    Ok(())
}
export!("Kolmogorov-Smirnov two-sample test: statistic and p-value.", rm_stats_ks_two_sample, rm_stats_ks_two_sample_f32, (x: input, x_len: len, y: input, y_len: len, method: option, scratch: scratch, scratch_len: len, out: output), ks_two);
#[rustfmt::skip]
unsafe fn kuiper_two<T: Float>((x, xn, y, yn, s, sn, out): (*const T, usize, *const T, usize, *mut T, usize, *mut RmStatsTestResult<T>), params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let (x, y, s) = (unsafe { view(x, xn) }, unsafe { view(y, yn) }, unsafe { view_mut(s, sn) });
    let r = ec::kuiper_two_sample(x, y, s).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, r.into()) };
    Ok(())
}
export!("Kuiper two-sample test: statistic and p-value.", rm_stats_kuiper_two_sample, rm_stats_kuiper_two_sample_f32, (x: input, x_len: len, y: input, y_len: len, scratch: scratch, scratch_len: len, out: output), kuiper_two);
#[rustfmt::skip]
unsafe fn ad_k<T: Float>((d, n, sizes, k, s, sn, out): (*const T, usize, *const usize, usize, *mut T, usize, *mut RmStatsAdK<T>), params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let (d, z, s) = (unsafe { view(d, n) }, unsafe { view(sizes, k) }, unsafe { view_mut(s, sn) });
    let r = ec::anderson_darling_k_sample(d, z, s).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, RmStatsAdK { statistic: r.statistic, mean: r.mean, variance: r.variance, p_value: r.p_value }) };
    Ok(())
}
export!("Anderson-Darling k-sample test of pooled data cut into samples by sizes.", rm_stats_anderson_darling_k_sample, rm_stats_anderson_darling_k_sample_f32, (data: input, data_len: len, sizes: sizes, sizes_len: len, scratch: scratch, scratch_len: len, out: adk), ad_k);
/// C arguments of the product-limit export.
type KmArgs<T> = (
    *const T,
    usize,
    *const u8,
    i32,
    *mut usize,
    usize,
    *mut T,
    *mut T,
    *mut T,
    usize,
    *mut RmStatsKaplanMeier<T>,
);
/// C arguments of the log-rank export.
type LogrankArgs<T> = (
    *const T,
    usize,
    *const u8,
    *const T,
    usize,
    *const u8,
    i32,
    i32,
    i32,
    *mut usize,
    usize,
    *mut RmStatsLogrank<T>,
);
#[rustfmt::skip]
unsafe fn km<T: Float>((v, n, det, c, order, on, ov, oc, oe, outn, out): KmArgs<T>, params: Params) -> Result<(), Fault> {
    let c = censoring(c, params)?;
    // SAFETY: the export contract.
    let (v, order) = (unsafe { view(v, n) }, unsafe { view_mut(order, on) });
    // SAFETY: the export contract.
    let det = unsafe { flags_of(det, n, "detected", params) }?;
    // SAFETY: the export contract.
    let (ov, oc, oe) = (unsafe { view_mut(ov, outn) }, unsafe { view_mut(oc, outn) }, unsafe { view_mut(oe, outn) });
    let r = ce::kaplan_meier(v, det, c, order, ov, oc, oe).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, RmStatsKaplanMeier { steps: r.steps, below_first: r.below_first, below_first_variance: r.below_first_variance }) };
    Ok(())
}
export!("Product-limit estimate: steps written to the three output buffers and a summary.", rm_stats_kaplan_meier, rm_stats_kaplan_meier_f32, (values: input, values_len: len, detected: flags, censoring: option, order: index, order_len: len, out_values: scratch, out_cdf: scratch, out_variance: scratch, out_len: len, out: km), km);
#[rustfmt::skip]
unsafe fn km_at<T: Float>((t, sv, sc, n, below, out, quantile): (T, *const T, *const T, usize, T, *mut T, bool), params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let (sv, sc) = (unsafe { view(sv, n) }, unsafe { view(sc, n) });
    let r = if quantile { ce::kaplan_meier_quantile(t, sv, sc, below) } else { ce::kaplan_meier_at(t, sv, sc, below) };
    let v = r.map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn km_value<T: Float>(t: T, sv: *const T, sc: *const T, n: usize, below: T, out: *mut T, params: Params) -> Result<(), Fault> {
    // SAFETY: forwards the export contract unchanged.
    unsafe { km_at((t, sv, sc, n, below, out, false), params) }
}
#[rustfmt::skip]
unsafe fn km_quantile<T: Float>(p: T, sv: *const T, sc: *const T, n: usize, below: T, out: *mut T, params: Params) -> Result<(), Fault> {
    // SAFETY: forwards the export contract unchanged.
    unsafe { km_at((p, sv, sc, n, below, out, true), params) }
}
export!("Product-limit estimate of P(X < t), unitless.", rm_stats_kaplan_meier_at, rm_stats_kaplan_meier_at_f32, (t: scalar, steps_values: input, steps_cdf: input, steps_len: len, below_first: scalar, out: out), km_value);
export!("Quantile of the product-limit estimate, in the unit of the data.", rm_stats_kaplan_meier_quantile, rm_stats_kaplan_meier_quantile_f32, (p: scalar, steps_values: input, steps_cdf: input, steps_len: len, below_first: scalar, out: out), km_quantile);
#[rustfmt::skip]
unsafe fn km_mean<T: Float>(v: *const T, n: usize, det: *const u8, c: i32, order: *mut usize, on: usize, out: *mut RmStatsKaplanMeierMean<T>, params: Params) -> Result<(), Fault> {
    let c = censoring(c, params)?;
    // SAFETY: the export contract.
    let (v, order) = (unsafe { view(v, n) }, unsafe { view_mut(order, on) });
    // SAFETY: the export contract.
    let det = unsafe { flags_of(det, n, "detected", params) }?;
    let r = ce::kaplan_meier_mean(v, det, c, order).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, RmStatsKaplanMeierMean { mean: r.mean, variance: r.variance, restricted: i32::from(r.restricted) }) };
    Ok(())
}
export!("Mean of the product-limit estimate and the variance of the mean.", rm_stats_kaplan_meier_mean, rm_stats_kaplan_meier_mean_f32, (values: input, values_len: len, detected: flags, censoring: option, order: index, order_len: len, out: kmmean), km_mean);
#[rustfmt::skip]
unsafe fn km_interval<T: Float>(cdf: T, variance: T, c: i32, level: T, out: *mut RmStatsInterval<T>, params: Params) -> Result<(), Fault> {
    let c = censoring(c, params)?;
    let r = ce::kaplan_meier_interval(cdf, variance, c, level).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, RmStatsInterval { lower: r.low, upper: r.high }) };
    Ok(())
}
export!("Confidence interval of a product-limit value, unitless.", rm_stats_kaplan_meier_interval, rm_stats_kaplan_meier_interval_f32, (cdf: scalar, variance: scalar, censoring: option, level: scalar, out: pair), km_interval);
#[rustfmt::skip]
unsafe fn logrank<T: Float>((x, xn, xd, y, yn, yd, c, w, a, order, on, out): LogrankArgs<T>, params: Params) -> Result<(), Fault> {
    let c = censoring(c, params)?;
    let w = choice(w, &[ce::CensoredWeight::Logrank, ce::CensoredWeight::Gehan], "weight", params)?;
    let a = alt(a, params)?;
    // SAFETY: the export contract.
    let (x, y, order) = (unsafe { view(x, xn) }, unsafe { view(y, yn) }, unsafe { view_mut(order, on) });
    // SAFETY: the export contract.
    let xd = unsafe { flags_of(xd, xn, "x_detected", params) }?;
    // SAFETY: the export contract.
    let yd = unsafe { flags_of(yd, yn, "y_detected", params) }?;
    let r = ce::logrank_test(x, xd, y, yd, c, w, a, order).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, RmStatsLogrank { score: r.score, variance: r.variance, statistic: r.statistic, p_value: r.p_value }) };
    Ok(())
}
export!("Two-sample test with limits (weight 0 log-rank, 1 Gehan): score, variance, statistic and p-value.", rm_stats_logrank_test, rm_stats_logrank_test_f32, (x: input, x_len: len, x_detected: flags, y: input, y_len: len, y_detected: flags, censoring: option, weight: option, alternative: option, order: index, order_len: len, out: lr), logrank);
#[rustfmt::skip]
unsafe fn gkendall<T: Float>((x, xn, xd, xc, y, yn, yd, yc, a, out): (*const T, usize, *const u8, i32, *const T, usize, *const u8, i32, i32, *mut RmStatsCensoredKendall<T>), params: Params) -> Result<(), Fault> {
    let xc = choice(xc, &[ce::Censoring::Right, ce::Censoring::Left], "x_censoring", params)?;
    let yc = choice(yc, &[ce::Censoring::Right, ce::Censoring::Left], "y_censoring", params)?;
    let a = alt(a, params)?;
    // SAFETY: the export contract.
    let (x, y) = (unsafe { view(x, xn) }, unsafe { view(y, yn) });
    // SAFETY: the export contract.
    let xd = unsafe { flags_of(xd, xn, "x_detected", params) }?;
    // SAFETY: the export contract.
    let yd = unsafe { flags_of(yd, yn, "y_detected", params) }?;
    let r = ce::generalized_kendall(x, xd, xc, y, yd, yc, a).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, RmStatsCensoredKendall { tau: r.tau, score: r.score, variance: r.variance, statistic: r.statistic, p_value: r.p_value }) };
    Ok(())
}
export!("Generalized Kendall test with limits in both variables: coefficient, score, variance, statistic and p-value.", rm_stats_generalized_kendall, rm_stats_generalized_kendall_f32, (x: input, x_len: len, x_detected: flags, x_censoring: option, y: input, y_len: len, y_detected: flags, y_censoring: option, alternative: option, out: ck), gkendall);
mod ratio_of_means {
    use super::{
        Fault, Float, Params, RM_STATS_RATIO_AT_LEAST, RM_STATS_RATIO_AT_MOST,
        RM_STATS_RATIO_BOUNDED, RM_STATS_RATIO_OUTSIDE, RM_STATS_RATIO_UNLIMITED, RmStatsRatio,
        choice, fault_of, put, view,
    };
    use ricemath_descriptive_stats::ratio::{RatioKind, RatioResult};
    use ricemath_descriptive_stats::{Error, Variances};
    pub(super) fn shape<T: Float>(r: RatioResult<T>) -> RmStatsRatio<T> {
        let n = T::NAN;
        let (kind, lower, upper, up_to, from) = match r.kind {
            RatioKind::Bounded { lower, upper } => (RM_STATS_RATIO_BOUNDED, lower, upper, n, n),
            RatioKind::Outside { up_to, from } => (RM_STATS_RATIO_OUTSIDE, n, n, up_to, from),
            RatioKind::AtMost(v) => (RM_STATS_RATIO_AT_MOST, n, v, n, n),
            RatioKind::AtLeast(v) => (RM_STATS_RATIO_AT_LEAST, v, n, n, n),
            _ => (RM_STATS_RATIO_UNLIMITED, n, n, n, n),
        };
        RmStatsRatio {
            ratio: r.ratio,
            df: r.df,
            t_quantile: r.t_quantile,
            lower,
            upper,
            up_to,
            from,
            kind,
        }
    }
    pub(super) fn variances(v: i32, params: Params) -> Result<Variances, Fault> {
        choice(
            v,
            &[Variances::Pooled, Variances::Welch],
            "variances",
            params,
        )
    }
    pub(super) fn finish<T: Float>(
        r: Result<RatioResult<T>, Error>,
        out: *mut RmStatsRatio<T>,
        params: Params,
    ) -> Result<(), Fault> {
        let r = r.map_err(|e| fault_of(&e, params))?;
        // SAFETY: the export contract: nonnull, distinct, writable output.
        unsafe { put(out, shape(r)) };
        Ok(())
    }
    pub(super) unsafe fn slices<'a, T>(
        x: *const T,
        xn: usize,
        y: *const T,
        yn: usize,
    ) -> (&'a [T], &'a [T]) {
        // SAFETY: the export contract: nonnull input valid for its length.
        let first = unsafe { view(x, xn) };
        // SAFETY: the export contract: nonnull input valid for its length.
        let second = unsafe { view(y, yn) };
        (first, second)
    }
}
#[rustfmt::skip]
unsafe fn ratio_h<T: Float>(x: *const T, xn: usize, y: *const T, yn: usize, v: i32, confidence: T, out: *mut RmStatsRatio<T>, params: Params) -> Result<(), Fault> {
    let v = ratio_of_means::variances(v, params)?;
    // SAFETY: the export contract.
    let (x, y) = unsafe { ratio_of_means::slices(x, xn, y, yn) };
    ratio_of_means::finish(ricemath_descriptive_stats::ratio::ratio_of_means(x, y, v, confidence), out, params)
}
#[rustfmt::skip]
unsafe fn ratio_paired<T: Float>(x: *const T, xn: usize, y: *const T, yn: usize, confidence: T, out: *mut RmStatsRatio<T>, params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let (x, y) = unsafe { ratio_of_means::slices(x, xn, y, yn) };
    ratio_of_means::finish(ricemath_descriptive_stats::ratio::ratio_of_means_paired(x, y, confidence), out, params)
}
type RatioSummaryArgs<T> = (T, T, usize, T, T, usize, i32, T, *mut RmStatsRatio<T>);
#[rustfmt::skip]
unsafe fn ratio_summary<T: Float>((m1, s1, n1, m2, s2, n2, v, confidence, out): RatioSummaryArgs<T>, params: Params) -> Result<(), Fault> {
    let v = ratio_of_means::variances(v, params)?;
    ratio_of_means::finish(ricemath_descriptive_stats::ratio::ratio_of_means_from_summary(m1, s1, n1, m2, s2, n2, v, confidence), out, params)
}
export!("Ratio of two sample means with Fieller limits (variances 0 pooled, 1 Welch); a missing limit is NaN and kind says which.", rm_stats_ratio_of_means, rm_stats_ratio_of_means_f32, (x: input, x_len: len, y: input, y_len: len, variances: option, confidence: scalar, out: ratio), ratio_h);
export!("Ratio of two sample means from means, standard deviations and counts; a missing limit is NaN and kind says which.", rm_stats_ratio_of_means_from_summary, rm_stats_ratio_of_means_from_summary_f32, (mean1: scalar, sd1: scalar, n1: len, mean2: scalar, sd2: scalar, n2: len, variances: option, confidence: scalar, out: ratio), ratio_summary);
export!("Ratio of the means of paired samples with Fieller limits; a missing limit is NaN and kind says which.", rm_stats_ratio_of_means_paired, rm_stats_ratio_of_means_paired_f32, (x: input, x_len: len, y: input, y_len: len, confidence: scalar, out: ratio), ratio_paired);
/// A description of one sample: moments, t interval of the mean, quartiles and shape. An absent
/// field is NaN with its `has_` flag 0. The units of the data apply, except the shape fields (none).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsSampleSummary<T = f64> {
    /// Number of values.
    pub count: u64,
    /// Mean, in the unit of the data.
    pub mean: T,
    /// Sample variance, in the square of the unit of the data.
    pub variance: T,
    /// Sample standard deviation, in the unit of the data.
    pub std_dev: T,
    /// Standard error of the mean, in the unit of the data.
    pub std_error: T,
    /// Lower end of the interval of the mean.
    pub mean_low: T,
    /// Upper end of the interval of the mean.
    pub mean_high: T,
    /// Smallest value.
    pub smallest: T,
    /// First quartile.
    pub q1: T,
    /// Median.
    pub median: T,
    /// Third quartile.
    pub q3: T,
    /// Largest value.
    pub largest: T,
    /// Interquartile range.
    pub iqr: T,
    /// Skewness, unitless; NaN when absent.
    pub skewness: T,
    /// 1 when skewness holds a value, else 0.
    pub has_skewness: i32,
    /// Excess kurtosis, unitless; NaN when absent.
    pub kurtosis: T,
    /// 1 when kurtosis holds a value, else 0.
    pub has_kurtosis: i32,
}
/// Comparison of two independent groups: Welch t test, interval and effect sizes.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsGroupComparison<T = f64> {
    /// Number of values of x.
    pub count_x: u64,
    /// Number of values of y.
    pub count_y: u64,
    /// Mean of x.
    pub mean_x: T,
    /// Mean of y.
    pub mean_y: T,
    /// Mean of x minus mean of y, in the unit of the data.
    pub difference: T,
    /// The t statistic.
    pub t: T,
    /// Degrees of freedom.
    pub df: T,
    /// Two-sided p-value.
    pub p_two_sided: T,
    /// Lower end of the interval of the difference.
    pub difference_low: T,
    /// Upper end of the interval of the difference.
    pub difference_high: T,
    /// Cohen d, unitless.
    pub cohen_d: T,
    /// Hedges g, unitless.
    pub hedges_g: T,
    /// Lower end of the interval of g.
    pub g_low: T,
    /// Upper end of the interval of g.
    pub g_high: T,
}
/// Comparison of paired values: t test of the differences, interval and effect size dz.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsPairedComparison<T = f64> {
    /// Number of pairs.
    pub count: u64,
    /// Mean of the differences, in the unit of the data.
    pub mean_difference: T,
    /// Standard deviation of the differences, in the unit of the data.
    pub sd_difference: T,
    /// The t statistic.
    pub t: T,
    /// Degrees of freedom.
    pub df: T,
    /// Two-sided p-value.
    pub p_two_sided: T,
    /// Lower end of the interval of the mean difference.
    pub difference_low: T,
    /// Upper end of the interval of the mean difference.
    pub difference_high: T,
    /// Effect size dz, unitless.
    pub effect_dz: T,
    /// Lower end of the interval of dz.
    pub dz_low: T,
    /// Upper end of the interval of dz.
    pub dz_high: T,
}
/// Single-precision sample summary.
pub type RmStatsSampleSummaryF32 = RmStatsSampleSummary<f32>;
/// Single-precision group comparison.
pub type RmStatsGroupComparisonF32 = RmStatsGroupComparison<f32>;
/// Single-precision paired comparison.
pub type RmStatsPairedComparisonF32 = RmStatsPairedComparison<f32>;
fn wide(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}
#[rustfmt::skip]
impl<T: Float> From<rm::whole_task::SampleSummary<T>> for RmStatsSampleSummary<T> {
    fn from(r: rm::whole_task::SampleSummary<T>) -> Self {
        Self { count: wide(r.count), mean: r.mean, variance: r.variance, std_dev: r.std_dev, std_error: r.std_error,
            mean_low: r.mean_low, mean_high: r.mean_high, smallest: r.smallest, q1: r.q1, median: r.median, q3: r.q3,
            largest: r.largest, iqr: r.iqr,
            skewness: r.skewness.unwrap_or(T::NAN), has_skewness: i32::from(r.skewness.is_some()),
            kurtosis: r.kurtosis.unwrap_or(T::NAN), has_kurtosis: i32::from(r.kurtosis.is_some()) }
    }
}
#[rustfmt::skip]
impl<T> From<rm::whole_task::GroupComparison<T>> for RmStatsGroupComparison<T> {
    fn from(r: rm::whole_task::GroupComparison<T>) -> Self {
        Self { count_x: wide(r.count_x), count_y: wide(r.count_y), mean_x: r.mean_x, mean_y: r.mean_y,
            difference: r.difference, t: r.t, df: r.df, p_two_sided: r.p_two_sided, difference_low: r.difference_low,
            difference_high: r.difference_high, cohen_d: r.cohen_d, hedges_g: r.hedges_g, g_low: r.g_low, g_high: r.g_high }
    }
}
#[rustfmt::skip]
impl<T> From<rm::whole_task::PairedComparison<T>> for RmStatsPairedComparison<T> {
    fn from(r: rm::whole_task::PairedComparison<T>) -> Self {
        Self { count: wide(r.count), mean_difference: r.mean_difference, sd_difference: r.sd_difference, t: r.t, df: r.df,
            p_two_sided: r.p_two_sided, difference_low: r.difference_low, difference_high: r.difference_high,
            effect_dz: r.effect_dz, dz_low: r.dz_low, dz_high: r.dz_high }
    }
}
#[rustfmt::skip]
unsafe fn describe_x<T: Float>((x, xn, confidence, work, wn, out): (*const T, usize, T, *mut T, usize, *mut RmStatsSampleSummary<T>), params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let (x, work) = (unsafe { view(x, xn) }, unsafe { view_mut(work, wn) });
    let v = rm::whole_task::describe_sample(x, confidence, work).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v.into()) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn groups_x<T: Float>((x, xn, y, yn, confidence, out): (*const T, usize, *const T, usize, T, *mut RmStatsGroupComparison<T>), params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let (x, y) = (unsafe { view(x, xn) }, unsafe { view(y, yn) });
    let v = rm::whole_task::compare_two_groups(x, y, confidence).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v.into()) };
    Ok(())
}
#[rustfmt::skip]
unsafe fn paired_x<T: Float>((x, xn, y, yn, confidence, out): (*const T, usize, *const T, usize, T, *mut RmStatsPairedComparison<T>), params: Params) -> Result<(), Fault> {
    // SAFETY: the export contract.
    let (x, y) = (unsafe { view(x, xn) }, unsafe { view(y, yn) });
    let v = rm::whole_task::compare_paired(x, y, confidence).map_err(|e| fault_of(&e, params))?;
    // SAFETY: the export contract.
    unsafe { put(out, v.into()) };
    Ok(())
}
export!("Describe one sample in one record; work has the length of data or more; confidence is a fraction.", rm_stats_describe_sample, rm_stats_describe_sample_f32, (data: input, data_len: len, confidence: scalar, work: scratch, work_len: len, out: sample), describe_x);
export!("Compare two independent groups in one record (Welch); confidence is a fraction.", rm_stats_compare_two_groups, rm_stats_compare_two_groups_f32, (x: input, x_len: len, y: input, y_len: len, confidence: scalar, out: groups), groups_x);
export!("Compare paired values (before, after) in one record; confidence is a fraction.", rm_stats_compare_paired, rm_stats_compare_paired_f32, (before: input, before_len: len, after: input, after_len: len, confidence: scalar, out: paired), paired_x);
#[rustfmt::skip]
mod forms;
pub use forms::*;
#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use core::ptr;
    #[rustfmt::skip]
    macro_rules! check {
        ($test:ident, $t:ty, $result:ty, $call:ident, $fixture:literal) => {
            #[test]
            fn $test() -> Result<(), Box<dyn core::error::Error>> {
                let row = include_str!($fixture).lines().find(|s| s.starts_with("pearson_test\tgreater\t1.0,1.0")).ok_or("fixture")?;
                let mut columns = row.split('\t').skip(2);
                let parse = |s: &str| s.split(',').map(str::parse::<$t>).collect::<Result<std::vec::Vec<_>, _>>();
                let x = parse(columns.next().ok_or("x")?)?;
                let y = parse(columns.next().ok_or("y")?)?;
                let expected = ricemath_descriptive_stats::correlation::pearson_test(&x, &y, Alternative::Greater)?;
                // SAFETY: all nonnull pointers used below refer to distinct valid buffers.
                let call = |n, alt, out, detail| unsafe { $call(x.as_ptr(), n, y.as_ptr(), y.len(), alt, out, detail) };
                let mut out = <$result>::default();
                let mut detail = Fault::new(99, "stale", "stale").detail();
                assert_eq!(call(x.len(), 2, &raw mut out, &raw mut detail), 0);
                assert_eq!(out.statistic.to_bits(), expected.statistic.to_bits());
                assert_eq!(out.p_value.to_bits(), expected.p_value.to_bits());
                assert_eq!(detail, RmStatsErrorDetail::default());
                let saved = out;
                let code = call(1, 0, &raw mut out, &raw mut detail);
                assert_eq!(code, RM_STATS_INVALID_INPUT + 256);
                assert_eq!(out, saved);
                assert_eq!(detail.code, code);
                assert_eq!(detail.field, text("x"));
                assert_eq!(detail.reason, text("has too few values"));
                assert_eq!(call(1, 0, &raw mut out, ptr::null_mut()), code);
                assert_eq!(call(1, 99, ptr::null_mut(), &raw mut detail), RM_STATS_NULL_POINTER + 256 * 6);
                assert_eq!(detail.field, text("out"));
                assert_eq!(detail.reason, text("the pointer is null"));
                assert_eq!(call(x.len(), 99, &raw mut out, &raw mut detail), RM_STATS_INVALID_INPUT + 256 * 5);
                assert_eq!(out, saved);
                // SAFETY: null inputs are detected before slice construction.
                let code = unsafe { $call(ptr::null(), 0, ptr::null(), 0, 99, ptr::null_mut(), &raw mut detail) };
                assert_eq!(code, RM_STATS_NULL_POINTER + 256);
                assert_eq!(detail.field, text("x"));
                assert_eq!(size_of::<$result>(), 2 * size_of::<$t>());
                assert_eq!(offset_of!($result, statistic), 0);
                assert_eq!(offset_of!($result, p_value), size_of::<$t>());
                Ok(())
            }
        };
    }
    check!(
        pearson_f64,
        f64,
        RmStatsTestResult,
        rm_stats_pearson_test,
        "../../tests/data/correlation_tests.tsv"
    );
    check!(
        pearson_f32,
        f32,
        RmStatsTestResultF32,
        rm_stats_pearson_test_f32,
        "../../tests/data/correlation_tests_f32.tsv"
    );
    macro_rules! go {
        ($f:ident($($a:expr),*)) => {
            // SAFETY: each pointer is a live distinct buffer, or null where the null path is tested.
            unsafe { $f($($a),*) }
        };
    }
    #[rustfmt::skip]
    macro_rules! run {
        ($f:ident($($a:expr),*), $o:ty, $pos:expr, $expect:expr) => {{
            let mut out = <$o>::default();
            let mut d = Fault::new(99, "stale", "stale").detail();
            assert_eq!(go!($f($($a,)* &raw mut out, &raw mut d)), 0);
            assert_eq!(d, RmStatsErrorDetail::default());
            $expect(out);
            let code = go!($f($($a,)* ptr::null_mut(), &raw mut d));
            assert_eq!(code, RM_STATS_NULL_POINTER + 256 * $pos);
            assert_eq!((d.code, d.field), (code, text("out")));
            assert_eq!(go!($f($($a,)* ptr::null_mut(), ptr::null_mut())), code);
        }};
    }
    #[rustfmt::skip]
    macro_rules! bad {
        ($f:ident($($a:expr),*), $o:ty, $code:expr, $field:literal, $reason:literal) => {{
            let mut out = <$o>::default();
            let mut d = RmStatsErrorDetail::default();
            let code = go!($f($($a,)* &raw mut out, &raw mut d));
            assert_eq!(code, $code);
            assert_eq!(out, <$o>::default());
            assert_eq!((d.code, d.field, d.reason), (code, text($field), text($reason)));
            assert_eq!(go!($f($($a,)* &raw mut out, ptr::null_mut())), code);
        }};
    }
    #[rustfmt::skip]
    macro_rules! suite {
        ($test:ident, $t:ty, $corr:literal, $odds:literal, [$sp:ident, $pe:ident, $sr:ident, $kt:ident, $km:ident, $fe:ident, $fc:ident, $fi:ident, $mw:ident, $mean:ident, $var:ident, $skew:ident, $kurt:ident, $wm:ident, $wv:ident, $wf:ident, $wr:ident]) => {
            #[test]
            fn $test() -> Result<(), Box<dyn core::error::Error>> {
                type R = RmStatsTestResult<$t>;
                type B = (unsafe extern "C" fn(*const $t, usize, i32, *mut $t, *mut RmStatsErrorDetail) -> i32, fn(&[$t], Bias) -> Result<$t, Error>);
                type W = (unsafe extern "C" fn(*const $t, usize, *const $t, usize, *mut $t, *mut RmStatsErrorDetail) -> i32, fn(&[$t], &[$t]) -> Result<$t, Error>);
                let row = include_str!($corr).lines().find(|s| s.starts_with("pearson_test\tgreater\t1.0,1.0")).ok_or("fixture")?;
                let mut c = row.split('\t').skip(2);
                let parse = |s: &str| s.split(',').map(str::parse::<$t>).collect::<Result<std::vec::Vec<_>, _>>();
                let x = parse(c.next().ok_or("x")?)?;
                let y = parse(c.next().ok_or("y")?)?;
                let row = include_str!($odds).lines().find(|s| s.starts_with("fisher_odds_ratio_interval\t")).ok_or("fixture")?;
                let mut c = row.split('\t').skip(1);
                let mut next = || c.next().ok_or("cell");
                let t = [next()?.parse::<u64>()?, next()?.parse::<u64>()?, next()?.parse::<u64>()?, next()?.parse::<u64>()?];
                let conf = next()?.parse::<$t>()?;
                let table = [[t[0], t[1]], [t[2], t[3]]];
                let (px, py, n, pt) = (x.as_ptr(), y.as_ptr(), x.len(), t.as_ptr());
                let mut s = std::vec![<$t>::default(); 64];
                let ps = s.as_mut_ptr();
                let two = |o: R, e: ricemath_descriptive_stats::TestResult<$t>| { assert_eq!(o.statistic.to_bits(), e.statistic.to_bits()); assert_eq!(o.p_value.to_bits(), e.p_value.to_bits()); };
                let mut s2 = s.clone();
                let e = co::spearman_test(&x, &y, Alternative::Greater, &mut s2)?;
                run!($sp(px, n, py, n, 2, ps, 64), R, 8, |o| two(o, e));
                let e = co::pearson(&x, &y)?;
                run!($pe(px, n, py, n), $t, 5, |o: $t| assert_eq!(o.to_bits(), e.to_bits()));
                let e = co::spearman(&x, &y, &mut s2)?;
                run!($sr(px, n, py, n, ps, 64), $t, 7, |o: $t| assert_eq!(o.to_bits(), e.to_bits()));
                let e = co::kendall_tau_b(&x, &y)?;
                run!($kt(px, n, py, n), $t, 5, |o: $t| assert_eq!(o.to_bits(), e.to_bits()));
                let e = co::kendall_tau_b_merge(&x, &y, &mut s2)?;
                run!($km(px, n, py, n, ps, 64), $t, 7, |o: $t| assert_eq!(o.to_bits(), e.to_bits()));
                let e = ricemath_descriptive_stats::fisher::fisher_exact::<$t>(table, Alternative::TwoSided)?;
                run!($fe(pt, 0), R, 3, |o| two(o, e));
                let e = ricemath_descriptive_stats::fisher::fisher_conditional_odds_ratio::<$t>(table)?;
                run!($fc(pt), $t, 2, |o: $t| assert_eq!(o.to_bits(), e.to_bits()));
                let e = ricemath_descriptive_stats::fisher::fisher_odds_ratio_interval(table, conf, Alternative::TwoSided)?;
                run!($fi(pt, conf, 0), RmStatsInterval<$t>, 4, |o: RmStatsInterval<$t>| assert_eq!((o.lower.to_bits(), o.upper.to_bits()), (e.0.to_bits(), e.1.to_bits())));
                let e = ricemath_descriptive_stats::mann_whitney::mann_whitney(&x, &y, Alternative::TwoSided, Method::Asymptotic, true, &mut s2)?;
                run!($mw(px, n, py, n, 0, 1, 1, ps, 64), R, 10, |o| two(o, e));
                let e = mo::mean(&x)?;
                run!($mean(px, n), $t, 3, |o: $t| assert_eq!(o.to_bits(), e.to_bits()));
                let biased: [B; 3] = [($var, mo::variance), ($skew, mo::skewness), ($kurt, mo::kurtosis)];
                for (f, g) in biased {
                    let e = g(&x, Bias::Corrected)?;
                    run!(f(px, n, 1), $t, 4, |o: $t| assert_eq!(o.to_bits(), e.to_bits()));
                }
                let weighted: [W; 4] = [($wm, mo::weighted_mean), ($wv, mo::weighted_variance), ($wf, mo::weighted_variance_frequency), ($wr, mo::weighted_variance_reliability)];
                for (f, g) in weighted {
                    let e = g(&x, &y)?;
                    run!(f(px, n, py, n), $t, 5, |o: $t| assert_eq!(o.to_bits(), e.to_bits()));
                }
                bad!($pe(px, 1, py, 1), $t, RM_STATS_INVALID_INPUT + 256, "x", "has too few values");
                bad!($fi(pt, 2.0, 0), RmStatsInterval<$t>, RM_STATS_INVALID_INPUT + 256 * 2, "confidence", "must be finite and in (0, 1)");
                bad!($mw(px, 0, py, n, 0, 1, 1, ps, 64), R, RM_STATS_INVALID_INPUT + 256, "x", "has too few values");
                bad!($mean(px, 0), $t, RM_STATS_INVALID_INPUT + 256, "data", "has too few values");
                assert_eq!(size_of::<RmStatsInterval<$t>>(), 2 * size_of::<$t>());
                assert_eq!((offset_of!(RmStatsInterval<$t>, lower), offset_of!(RmStatsInterval<$t>, upper)), (0, size_of::<$t>()));
                Ok(())
            }
        };
    }
    use ricemath_descriptive_stats::{Bias, Method, correlation as co, moments as mo};
    suite!(
        c_f64,
        f64,
        "../../tests/data/correlation_tests.tsv",
        "../../tests/data/odds_ratio.tsv",
        [
            rm_stats_spearman_test,
            rm_stats_pearson,
            rm_stats_spearman,
            rm_stats_kendall_tau_b,
            rm_stats_kendall_tau_b_merge,
            rm_stats_fisher_exact,
            rm_stats_fisher_conditional_odds_ratio,
            rm_stats_fisher_odds_ratio_interval,
            rm_stats_mann_whitney,
            rm_stats_mean,
            rm_stats_variance,
            rm_stats_skewness,
            rm_stats_kurtosis,
            rm_stats_weighted_mean,
            rm_stats_weighted_variance,
            rm_stats_weighted_variance_frequency,
            rm_stats_weighted_variance_reliability
        ]
    );
    suite!(
        c_f32,
        f32,
        "../../tests/data/correlation_tests_f32.tsv",
        "../../tests/data/odds_ratio_f32.tsv",
        [
            rm_stats_spearman_test_f32,
            rm_stats_pearson_f32,
            rm_stats_spearman_f32,
            rm_stats_kendall_tau_b_f32,
            rm_stats_kendall_tau_b_merge_f32,
            rm_stats_fisher_exact_f32,
            rm_stats_fisher_conditional_odds_ratio_f32,
            rm_stats_fisher_odds_ratio_interval_f32,
            rm_stats_mann_whitney_f32,
            rm_stats_mean_f32,
            rm_stats_variance_f32,
            rm_stats_skewness_f32,
            rm_stats_kurtosis_f32,
            rm_stats_weighted_mean_f32,
            rm_stats_weighted_variance_f32,
            rm_stats_weighted_variance_frequency_f32,
            rm_stats_weighted_variance_reliability_f32
        ]
    );
    #[rustfmt::skip]
    macro_rules! suite2 {
        ($test:ident, $t:ty, [$sort:ident, $med:ident, $rank:ident, $trim:ident, $wins:ident, $hl:ident, $hls:ident, $q:ident, $qs:ident, $iqr:ident, $wq:ident, $wqs:ident, $wmed:ident, $mad:ident, $madn:ident, $sn:ident, $qn:ident, $wx:ident]) => {
            #[test]
            fn $test() -> Result<(), Box<dyn core::error::Error>> {
                type R = RmStatsTestResult<$t>;
                let load = |name: &str| -> Result<std::vec::Vec<$t>, Box<dyn core::error::Error>> {
                    let rows = include_str!("../../tests/fixtures/samples.tsv").lines().filter(|s| s.starts_with(name)).filter_map(|s| s.split('\t').nth(2));
                    Ok(rows.map(str::parse::<$t>).collect::<Result<std::vec::Vec<_>, _>>()?)
                };
                let x = load("five\t")?;
                let y = load("three\t")?;
                let (n, k) = (x.len(), y.len());
                let (px, py) = (x.as_ptr(), y.as_ptr());
                let (mut m, mut w) = (x.clone(), x.clone());
                let (pm, pw) = (m.as_mut_ptr(), w.as_mut_ptr());
                let (mut s, mut s2) = (std::vec![<$t>::default(); 64], std::vec![<$t>::default(); 64]);
                let ps = s.as_mut_ptr();
                let sc = |o: $t, e: $t| assert_eq!(o.to_bits(), e.to_bits());
                let e = od::median(&mut x.clone())?;
                run!($med(pm, n), $t, 3, |o| sc(o, e));
                let e = lo::trimmed_mean(&mut x.clone(), 0.2)?;
                run!($trim(pm, n, 0.2), $t, 4, |o| sc(o, e));
                let e = lo::winsorized_mean(&mut x.clone(), 0.2)?;
                run!($wins(pm, n, 0.2), $t, 4, |o| sc(o, e));
                let e = lo::hodges_lehmann(&x, &mut s2)?;
                run!($hl(px, n, ps, 64), $t, 5, |o| sc(o, e));
                let e = lo::hodges_lehmann_shift(&x, &y, &mut s2)?;
                run!($hls(px, n, py, k, ps, 64), $t, 7, |o| sc(o, e));
                let e = qu::quantile(&mut x.clone(), 0.3, QuantileType::Type7)?;
                run!($q(pm, n, 0.3, 6), $t, 5, |o| sc(o, e));
                let mut sorted = x.clone();
                od::sort_values(&mut sorted)?;
                let ps2 = sorted.as_ptr();
                let e = qu::quantile_sorted(&sorted, 0.3, QuantileType::Type7)?;
                run!($qs(ps2, n, 0.3, 6), $t, 5, |o| sc(o, e));
                let e = qu::iqr(&mut x.clone(), QuantileType::Type7)?;
                run!($iqr(pm, n, 6), $t, 4, |o| sc(o, e));
                let e = qu::weighted_quantile(&mut x.clone(), &mut x.clone(), 0.4)?;
                m.clone_from(&x);
                run!($wq(pm, n, pw, n, 0.4), $t, 6, |o| sc(o, e));
                let e = qu::weighted_quantile_sorted(&sorted, &sorted, 0.4)?;
                run!($wqs(ps2, n, ps2, n, 0.4), $t, 6, |o| sc(o, e));
                let e = qu::weighted_median(&mut x.clone(), &mut x.clone())?;
                m.clone_from(&x);
                w.clone_from(&x);
                run!($wmed(pm, n, pw, n), $t, 5, |o| sc(o, e));
                let e = sc::mad(&mut x.clone(), &mut s2)?;
                run!($mad(pm, n, ps, 64), $t, 5, |o| sc(o, e));
                let e = sc::mad_normal(&mut x.clone(), &mut s2)?;
                run!($madn(pm, n, ps, 64), $t, 5, |o| sc(o, e));
                let e = sc::sn(&x, &mut s2)?;
                run!($sn(px, n, ps, 64), $t, 5, |o| sc(o, e));
                let e = sc::qn(&x, &mut s2)?;
                run!($qn(px, n, ps, 64), $t, 5, |o| sc(o, e));
                let e = ricemath_descriptive_stats::wilcoxon::wilcoxon(&x, ZeroMethod::Wilcox, Alternative::TwoSided, Method::Exact, false, &mut s2)?;
                run!($wx(px, n, 0, 0, 0, 0, ps, 64), R, 9, |o: R| { sc(o.statistic, e.statistic); sc(o.p_value, e.p_value); });
                // rank and sort_values have no single output: written out here.
                let (mut ord, mut ranks, mut want) = (std::vec![0usize; n], std::vec![<$t>::default(); n], std::vec![<$t>::default(); n]);
                od::rank(&x, TieMethod::Average, &mut ord.clone(), &mut want)?;
                let (po, pr) = (ord.as_mut_ptr(), ranks.as_mut_ptr());
                let mut d = Fault::new(99, "stale", "stale").detail();
                assert_eq!(go!($rank(px, n, 0, po, n, n, pr, &raw mut d)), 0);
                assert_eq!(d, RmStatsErrorDetail::default());
                assert_eq!(ranks.iter().map(|v| v.to_bits()).collect::<std::vec::Vec<_>>(), want.iter().map(|v| v.to_bits()).collect::<std::vec::Vec<_>>());
                let code = go!($rank(px, n, 0, po, n, n, ptr::null_mut(), &raw mut d));
                assert_eq!((code, d.field), (RM_STATS_NULL_POINTER + 256 * 7, text("out")));
                assert_eq!(go!($rank(px, n, 0, po, n, n, ptr::null_mut(), ptr::null_mut())), code);
                let code = go!($rank(px, 0, 0, po, n, n, pr, &raw mut d));
                assert_eq!((code, d.field, d.reason), (RM_STATS_INVALID_INPUT + 256, text("data"), text("has too few values")));
                let (mut sorted_c, mut want) = (x.clone(), x.clone());
                od::sort_values(&mut want)?;
                assert_eq!(go!($sort(sorted_c.as_mut_ptr(), n, &raw mut d)), 0);
                assert_eq!(sorted_c.iter().map(|v| v.to_bits()).collect::<std::vec::Vec<_>>(), want.iter().map(|v| v.to_bits()).collect::<std::vec::Vec<_>>());
                let code = go!($sort(ptr::null_mut(), n, &raw mut d));
                assert_eq!((code, d.field), (RM_STATS_NULL_POINTER + 256, text("data")));
                assert_eq!(go!($sort(ptr::null_mut(), n, ptr::null_mut())), code);
                // one error case per module
                bad!($med(pm, 0), $t, RM_STATS_INVALID_INPUT + 256, "data", "has too few values");
                bad!($trim(pm, 0, 0.2), $t, RM_STATS_INVALID_INPUT + 256, "data", "has too few values");
                bad!($q(pm, 0, 0.3, 6), $t, RM_STATS_INVALID_INPUT + 256, "data", "has too few values");
                bad!($mad(pm, 0, ps, 64), $t, RM_STATS_INVALID_INPUT + 256, "data", "has too few values");
                bad!($wx(px, 0, 0, 0, 0, 0, ps, 64), R, RM_STATS_INVALID_INPUT + 256, "data", "has too few values");
                bad!($q(pm, n, 0.3, 99), $t, RM_STATS_INVALID_INPUT + 256 * 4, "kind", "is not a valid code");
                Ok(())
            }
        };
    }
    use ricemath_descriptive_stats::{
        QuantileType, TieMethod, ZeroMethod, location as lo, order as od, quantile as qu,
        scale as sc,
    };
    suite2!(
        order_f64,
        f64,
        [
            rm_stats_sort_values,
            rm_stats_median,
            rm_stats_rank,
            rm_stats_trimmed_mean,
            rm_stats_winsorized_mean,
            rm_stats_hodges_lehmann,
            rm_stats_hodges_lehmann_shift,
            rm_stats_quantile,
            rm_stats_quantile_sorted,
            rm_stats_iqr,
            rm_stats_weighted_quantile,
            rm_stats_weighted_quantile_sorted,
            rm_stats_weighted_median,
            rm_stats_mad,
            rm_stats_mad_normal,
            rm_stats_sn,
            rm_stats_qn,
            rm_stats_wilcoxon
        ]
    );
    suite2!(
        order_f32,
        f32,
        [
            rm_stats_sort_values_f32,
            rm_stats_median_f32,
            rm_stats_rank_f32,
            rm_stats_trimmed_mean_f32,
            rm_stats_winsorized_mean_f32,
            rm_stats_hodges_lehmann_f32,
            rm_stats_hodges_lehmann_shift_f32,
            rm_stats_quantile_f32,
            rm_stats_quantile_sorted_f32,
            rm_stats_iqr_f32,
            rm_stats_weighted_quantile_f32,
            rm_stats_weighted_quantile_sorted_f32,
            rm_stats_weighted_median_f32,
            rm_stats_mad_f32,
            rm_stats_mad_normal_f32,
            rm_stats_sn_f32,
            rm_stats_qn_f32,
            rm_stats_wilcoxon_f32
        ]
    );
    #[test]
    #[rustfmt::skip]
    fn boundary_metadata() {
        assert_eq!(text::<4>("aéé"), [97, c_char::from_ne_bytes([0xc3]), c_char::from_ne_bytes([0xa9]), 0]);
        assert_eq!(error_code(&Error::InvalidInput { name: "alias", reason: "bad" }, &[&[], &["x", "alias"]]), 513);
        assert_eq!(fault_of(&Error::NoValue { reason: "zero variance" }, &[]).detail().code, RM_STATS_NO_VALUE);
        for (code, name) in [(0, c"ok"), (257, c"invalid_input"), (2, c"no_value"), (3, c"null_pointer"), (4, c"panic"), (5, c"unknown_error"), (255, c"unknown")] {
            assert_eq!(rm_stats_error_kind(code), code & 255);
            // SAFETY: the fixed function returns a static null-terminated string.
            assert_eq!(unsafe { core::ffi::CStr::from_ptr(rm_stats_error_kind_name(code)) }, name);
        }
        // SAFETY: the fixed function returns a static null-terminated string.
        assert_eq!(unsafe { core::ffi::CStr::from_ptr(rm_stats_version()) }.to_bytes(), ricemath_descriptive_stats::VERSION.as_bytes());
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_mapping() {
        let result: Result<(), Fault> = run(&[], || std::panic::resume_unwind(Box::new(())));
        let fault = result.err().map(|f| f.detail());
        assert_eq!(
            fault,
            Some(Fault::new(4, "", "the library had an internal error").detail())
        );
    }
    #[test]
    fn detail_layout() {
        assert_eq!(size_of::<RmStatsErrorDetail>(), 208);
        assert_eq!(
            [
                offset_of!(RmStatsErrorDetail, code),
                offset_of!(RmStatsErrorDetail, set),
                offset_of!(RmStatsErrorDetail, expected),
                offset_of!(RmStatsErrorDetail, found),
                offset_of!(RmStatsErrorDetail, index),
                offset_of!(RmStatsErrorDetail, expected_value),
                offset_of!(RmStatsErrorDetail, found_value),
                offset_of!(RmStatsErrorDetail, field),
                offset_of!(RmStatsErrorDetail, reason)
            ],
            [0, 4, 8, 16, 24, 32, 40, 48, 80]
        );
    }
}

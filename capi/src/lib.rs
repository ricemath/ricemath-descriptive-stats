//! Stateless C boundary for ricemath statistics.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use core::mem::size_of;
use ricemath_stats::{Alternative, Error, Float};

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
pub struct RmStatsErrorDetail {
    /// Encoded error.
    pub code: i32,
    /// Presence bits of numeric fields.
    pub set: u32,
    /// Expected count.
    pub expected: u64,
    /// Found count.
    pub found: u64,
    /// Failing index.
    pub index: u64,
    /// Expected numeric value.
    pub expected_value: f64,
    /// Found numeric value.
    pub found_value: f64,
    /// Null-terminated argument name.
    pub field: [c_char; 32],
    /// Null-terminated explanation.
    pub reason: [c_char; 128],
}
impl Default for RmStatsErrorDetail {
    fn default() -> Self {
        Self {
            code: 0,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        }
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
pub fn fault_of(e: &Error, params: &[&[&str]]) -> Fault {
    match e {
        Error::InvalidInput { name, reason } => Fault {
            code: positioned(
                RM_STATS_INVALID_INPUT,
                params.iter().position(|names| names.contains(name)),
            ),
            field: name,
            reason,
        },
        Error::NoValue { reason } => Fault {
            code: RM_STATS_NO_VALUE,
            field: "",
            reason,
        },
        _ => Fault {
            code: RM_STATS_UNKNOWN_ERROR,
            field: "",
            reason: "unknown core error",
        },
    }
}
fn run<T>(
    pointers: &[(bool, &'static str)],
    call: impl FnOnce() -> Result<T, Fault>,
) -> Result<T, Fault> {
    if let Some((i, (_, name))) = pointers.iter().enumerate().find(|(_, (null, _))| *null) {
        return Err(Fault {
            code: positioned(RM_STATS_NULL_POINTER, Some(i)),
            field: name,
            reason: "the pointer is null",
        });
    }
    #[cfg(feature = "std")]
    {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(call)).unwrap_or_else(|_| {
            Err(Fault {
                code: RM_STATS_PANIC,
                field: "",
                reason: "the library had an internal error",
            })
        })
    }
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
pub struct RmStatsTestResult {
    /// Unitless correlation coefficient.
    pub statistic: f64,
    /// Unitless p-value.
    pub p_value: f64,
}
/// Single-precision statistic and unitless p-value.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmStatsTestResultF32 {
    /// Unitless correlation coefficient.
    pub statistic: f32,
    /// Unitless p-value.
    pub p_value: f32,
}
macro_rules! abi {
    ($t:ty, input) => { *const $t }; ($t:ty, len) => { usize }; ($t:ty, option) => { i32 }; (f64, output) => { *mut RmStatsTestResult }; (f32, output) => { *mut RmStatsTestResultF32 };
}
macro_rules! null {
    ($p:ident, input) => {
        $p.is_null()
    };
    ($p:ident, output) => {
        $p.is_null()
    };
    ($p:ident, $kind:ident) => {
        false
    };
}
macro_rules! names {
    ($p:ident, len) => {
        &[]
    };
    ($p:ident, $kind:ident) => {
        &[stringify!($p)]
    };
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
                // SAFETY: nulls were checked and the caller guarantees valid input slices.
                let (out, value) = unsafe { $body($($p,)* &[ $(names!($p, $kind)),* ]) }?;
                // SAFETY: caller guarantees a distinct writable output, checked nonnull.
                unsafe { put(out, RmStatsTestResult { statistic: value.statistic, p_value: value.p_value }); }
                Ok(())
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
                let (out, value) = unsafe { $body($($p,)* &[ $(names!($p, $kind)),* ]) }?;
                // SAFETY: caller guarantees a distinct writable output, checked nonnull.
                unsafe { put(out, RmStatsTestResultF32 { statistic: value.statistic, p_value: value.p_value }); }
                Ok(())
            });
            // SAFETY: caller guarantees writable detail or null.
            unsafe { finish(result, detail) }
        }
    };
}
unsafe fn pearson<T: Float, R>(
    x: *const T,
    x_len: usize,
    y: *const T,
    y_len: usize,
    alternative: i32,
    out: *mut R,
    params: &[&[&str]],
) -> Result<(*mut R, ricemath_stats::TestResult<T>), Fault> {
    for (name, len) in [("x_len", x_len), ("y_len", y_len)] {
        if len > usize::try_from(isize::MAX).unwrap_or(0) / size_of::<T>() {
            return Err(fault_of(
                &Error::InvalidInput {
                    name,
                    reason: "slice byte length exceeds isize::MAX",
                },
                params,
            ));
        }
    }
    // SAFETY: checked nonnull and byte length; caller guarantees valid input memory.
    let x = unsafe { core::slice::from_raw_parts(x, x_len) };
    // SAFETY: checked nonnull and byte length; caller guarantees valid input memory.
    let y = unsafe { core::slice::from_raw_parts(y, y_len) };
    let alternative = match alternative {
        0 => Alternative::TwoSided,
        1 => Alternative::Less,
        2 => Alternative::Greater,
        _ => {
            return Err(fault_of(
                &Error::InvalidInput {
                    name: "alternative",
                    reason: "must be 0, 1 or 2",
                },
                params,
            ));
        }
    };
    ricemath_stats::correlation::pearson_test(x, y, alternative)
        .map(|v| (out, v))
        .map_err(|e| fault_of(&e, params))
}
export!("Pearson correlation and p-value, both unitless.", rm_stats_pearson_test, rm_stats_pearson_test_f32, (x: input, x_len: len, y: input, y_len: len, alternative: option, out: output), pearson);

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
static VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), "\0");
/// Static null-terminated crate version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_stats_version() -> *const c_char {
    VERSION.as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use core::ptr;

    macro_rules! check {
        ($test:ident, $t:ty, $result:ty, $call:ident, $fixture:literal) => {
            #[test]
            fn $test() -> Result<(), Box<dyn core::error::Error>> {
                let row = include_str!($fixture)
                    .lines()
                    .find(|s| s.starts_with("pearson_test\tgreater\t1.0,1.0"))
                    .ok_or("fixture")?;
                let mut columns = row.split('\t').skip(2);
                let parse = |s: &str| {
                    s.split(',')
                        .map(str::parse::<$t>)
                        .collect::<Result<std::vec::Vec<_>, _>>()
                };
                let x = parse(columns.next().ok_or("x")?)?;
                let y = parse(columns.next().ok_or("y")?)?;
                let expected =
                    ricemath_stats::correlation::pearson_test(&x, &y, Alternative::Greater)?;
                let mut out = <$result>::default();
                let mut detail = RmStatsErrorDetail::default();
                // SAFETY: slices and distinct writable outputs are valid for this call.
                let code = unsafe {
                    $call(
                        x.as_ptr(),
                        x.len(),
                        y.as_ptr(),
                        y.len(),
                        2,
                        &raw mut out,
                        &raw mut detail,
                    )
                };
                assert_eq!(code, 0);
                assert_eq!(out.statistic.to_bits(), expected.statistic.to_bits());
                assert_eq!(out.p_value.to_bits(), expected.p_value.to_bits());
                assert_eq!(detail, RmStatsErrorDetail::default());
                let saved = out;
                // SAFETY: the buffers remain valid; the short length triggers a core error.
                let code = unsafe {
                    $call(
                        x.as_ptr(),
                        1,
                        y.as_ptr(),
                        y.len(),
                        0,
                        &raw mut out,
                        &raw mut detail,
                    )
                };
                assert_eq!(code, RM_STATS_INVALID_INPUT + 256);
                assert_eq!(out, saved);
                assert_eq!(detail.code, code);
                assert_eq!(detail.field, text("x"));
                assert_eq!(detail.reason, text("has too few values"));
                // SAFETY: null detail is permitted; other buffers are valid.
                assert_eq!(
                    unsafe {
                        $call(
                            x.as_ptr(),
                            1,
                            y.as_ptr(),
                            y.len(),
                            0,
                            &raw mut out,
                            ptr::null_mut(),
                        )
                    },
                    code
                );
                // SAFETY: null output is detected before any output access.
                let code = unsafe {
                    $call(
                        x.as_ptr(),
                        1,
                        y.as_ptr(),
                        y.len(),
                        99,
                        ptr::null_mut(),
                        &raw mut detail,
                    )
                };
                assert_eq!(code, RM_STATS_NULL_POINTER + 256 * 6);
                assert_eq!(detail.field, text("out"));
                assert_eq!(detail.reason, text("the pointer is null"));
                // SAFETY: null inputs are detected before slice construction.
                let code = unsafe {
                    $call(
                        ptr::null(),
                        0,
                        ptr::null(),
                        0,
                        99,
                        ptr::null_mut(),
                        &raw mut detail,
                    )
                };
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

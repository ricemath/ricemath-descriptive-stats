//! SIMD kernels of the batch functions. The scalar function is the definition: a lane has
//! its bits. A lane that is not plain runs the scalar function, which gives the error.

use core::mem::size_of;
use core::sync::atomic::{AtomicBool, Ordering};

use crate::error::Error;
use crate::float::Float;

#[cfg(target_arch = "x86_64")]
mod x86_64;

#[cfg(target_arch = "aarch64")]
mod aarch64;

static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// Forces the scalar kernel (a test hook).
pub(crate) fn force_scalar(on: bool) {
    FORCE_SCALAR.store(on, Ordering::Relaxed);
}

/// True when the AVX2 kernel runs: x86-64, `std`, AVX2, and no force.
pub(crate) fn avx2_active() -> bool {
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    {
        !FORCE_SCALAR.load(Ordering::Relaxed) && std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(all(target_arch = "x86_64", feature = "std")))]
    {
        false
    }
}

/// True when the NEON kernel runs: ARM64 and no force. NEON is always present there.
pub(crate) fn neon_active() -> bool {
    cfg!(target_arch = "aarch64") && !FORCE_SCALAR.load(Ordering::Relaxed)
}

/// Views a slice of `f32` or `f64` as the slice of the same type under another name.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
fn cast<T: Float, U>(s: &[T]) -> &[U] {
    debug_assert_eq!(size_of::<T>(), size_of::<U>());
    // SAFETY: `Float` is sealed to `f32` and `f64`; the caller picks `U` from `size_of::<T>()`,
    // so `U` is the same type as `T`, with the same layout, length and lifetime.
    unsafe { core::slice::from_raw_parts(s.as_ptr().cast::<U>(), s.len()) }
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
fn cast_mut<T, U>(s: &mut [T]) -> &mut [U] {
    debug_assert_eq!(size_of::<T>(), size_of::<U>());
    // SAFETY: as for `cast`; `Result<T, Error>` and `Result<U, Error>` are one type.
    unsafe { core::slice::from_raw_parts_mut(s.as_mut_ptr().cast::<U>(), s.len()) }
}

macro_rules! run {
    ($f:ident, [$($s:expr),*], $row:expr, $out:expr) => {{
        #[cfg(target_arch = "x86_64")]
        if avx2_active() {
            // SAFETY: `avx2_active` checked that the processor has AVX2.
            unsafe {
                match size_of::<T>() {
                    8 => x86_64::f64k::$f($(cast($s),)* $row, cast_mut($out)),
                    _ => x86_64::f32k::$f($(cast($s),)* $row, cast_mut($out)),
                }
            }
            return true;
        }
        #[cfg(target_arch = "aarch64")]
        if neon_active() {
            // SAFETY: NEON is part of ARM64; the casts keep the type, see `cast`.
            unsafe {
                match size_of::<T>() {
                    8 => aarch64::f64k::$f($(cast($s),)* $row, cast_mut($out)),
                    _ => aarch64::f32k::$f($(cast($s),)* $row, cast_mut($out)),
                }
            }
            return true;
        }
        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
        let _ = ($($s,)* $row, $out);
        false
    }};
}

pub(crate) fn mean<T: Float>(data: &[T], row_len: usize, out: &mut [Result<T, Error>]) -> bool {
    run!(mean, [data], row_len, out)
}

pub(crate) fn weighted_mean<T: Float>(
    data: &[T],
    weights: &[T],
    row_len: usize,
    out: &mut [Result<T, Error>],
) -> bool {
    run!(weighted_mean, [data, weights], row_len, out)
}

pub(crate) fn pearson<T: Float>(
    x: &[T],
    y: &[T],
    row_len: usize,
    out: &mut [Result<T, Error>],
) -> bool {
    run!(pearson, [x, y], row_len, out)
}

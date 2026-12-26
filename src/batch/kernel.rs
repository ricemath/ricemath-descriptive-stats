//! The lane kernel. The scalar kernel runs the scalar function once for each lane, so each
//! lane has the bits of the scalar function by construction.

use crate::error::Error;
use crate::float::Float;

/// The most lanes held on the stack at one time.
const LANES: usize = 64;

/// Reports the calculation kernel currently selected. Use it to identify whether batch calls can use vector instructions.
/// The name of the kernel in use: `"avx2"` or `"neon"` (feature `simd`) or `"scalar"`.
///
/// # See also
/// [`crate::batch::mean_batch()`]; reading: [Single instruction, multiple data](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).
///
/// # References
///
/// Method: `docs/methods/batch_kernel.md#batch_kernel`.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    if crate::simd::avx2_active() {
        return "avx2";
    }
    #[cfg(feature = "simd")]
    if crate::simd::neon_active() {
        return "neon";
    }
    "scalar"
}

/// Controls the scalar calculation test hook. Use it to compare batch results with the scalar path in tests.
/// A test hook: `true` forces the scalar kernel. Without the feature `simd` it does nothing.
///
/// # See also
/// [`crate::batch::batch_kernel()`]; reading: [Single instruction, multiple data](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).
///
/// # References
///
/// Method: `docs/methods/batch_kernel.md#force_scalar_kernel`.
#[doc(hidden)]
pub fn force_scalar_kernel(on: bool) {
    #[cfg(feature = "simd")]
    crate::simd::force_scalar(on);
    #[cfg(not(feature = "simd"))]
    let _ = on;
}

/// Runs `lane` on each row and writes the results to `out`, 64 lanes at a time.
pub(super) fn run<T: Float, R>(
    rows: impl Iterator<Item = R>,
    out: &mut [Result<T, Error>],
    lane: impl Fn(R) -> Result<T, Error>,
) {
    let mut rows = rows;
    for chunk in out.chunks_mut(LANES) {
        let mut buf = [Ok(T::ZERO); LANES];
        for (slot, row) in buf.iter_mut().zip(rows.by_ref()) {
            *slot = lane(row);
        }
        for (o, b) in chunk.iter_mut().zip(buf) {
            *o = b;
        }
    }
}

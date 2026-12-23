//! The float trait of the crate: the operations that the functions need, for `f32` and `f64`.
//!
//! Design point C1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a function gives the same bits on every platform.

use core::cmp::Ordering;
use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// A quiet NaN.
    const NAN: Self;
    /// Positive infinity.
    const INFINITY: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// Converts a stored number to the chosen floating-point type. Use it to bring a constant into a generic calculation.
    /// The value nearest to `v`.
    ///
    /// # See also
    /// [`Self::to_f64()`]; reading: [Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    ///
    fn from_f64(v: f64) -> Self;
    /// Converts a number to the wider floating-point type. Use it to report a generic calculation as a concrete value.
    /// The value as `f64` (exact).
    ///
    /// # See also
    /// [`Self::from_f64()`]; reading: [Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    ///
    fn to_f64(self) -> f64;
    /// Returns a number's distance from zero. Use it when only magnitude matters.
    /// The absolute value.
    ///
    /// # See also
    /// [`Self::max()`]; reading: [Absolute value](https://en.wikipedia.org/wiki/Absolute_value).
    ///
    #[must_use]
    fn abs(self) -> Self;
    /// Chooses the smaller of two values. Use it to apply an upper bound.
    /// The smaller of two values (`other` when `self` is NaN).
    ///
    /// # See also
    /// [`Self::max()`]; reading: [Maximum and minimum](https://en.wikipedia.org/wiki/Maximum_and_minimum).
    ///
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// Chooses the larger of two values. Use it to apply a lower bound.
    /// The larger of two values (`other` when `self` is NaN).
    ///
    /// # See also
    /// [`Self::min()`]; reading: [Maximum and minimum](https://en.wikipedia.org/wiki/Maximum_and_minimum).
    ///
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// Rounds down to an integer-valued number. Use it to count complete units.
    /// The largest integer value not above `self` (libm).
    ///
    /// # See also
    /// [`Self::from_f64()`]; reading: [Floor and ceiling functions](https://en.wikipedia.org/wiki/Floor_and_ceiling_functions).
    ///
    #[must_use]
    fn floor(self) -> Self;
    /// Multiplies and adds with a single rounding. Use it when rounding the intermediate product would lose useful precision.
    /// `self * a + b` with one rounding (libm `fma`).
    ///
    /// # See also
    /// [`Self::abs()`]; reading: [Multiply–accumulate operation](https://en.wikipedia.org/wiki/Multiply%E2%80%93accumulate_operation).
    ///
    #[must_use]
    fn mul_add(self, a: Self, b: Self) -> Self;
    /// Finds the nonnegative number whose square is the input. Use it to convert variance to standard deviation.
    /// The square root (libm).
    ///
    /// # See also
    /// [`crate::variance()`]; reading: [Square root](https://en.wikipedia.org/wiki/Square_root).
    ///
    #[must_use]
    fn sqrt(self) -> Self;
    /// Raises the natural exponential base to a power. Use it to return from logarithms to the original scale.
    /// `e` raised to the power `self` (libm).
    ///
    /// # See also
    /// [`Self::ln()`]; reading: [Exponential function](https://en.wikipedia.org/wiki/Exponential_function).
    ///
    #[must_use]
    fn exp(self) -> Self;
    /// Finds the natural logarithm. Use it to work with products on an additive scale.
    /// The natural logarithm (libm).
    ///
    /// # See also
    /// [`Self::exp()`]; reading: [Natural logarithm](https://en.wikipedia.org/wiki/Natural_logarithm).
    ///
    #[must_use]
    fn ln(self) -> Self;
    /// Finds the logarithm of the magnitude of the gamma function. Use it for factorial-related calculations without forming large products.
    /// `ln |Gamma(self)|` (libm `lgamma_r`).
    ///
    /// # See also
    /// [`Self::exp()`]; reading: [Gamma function](https://en.wikipedia.org/wiki/Gamma_function).
    ///
    #[must_use]
    fn ln_gamma(self) -> Self;
    /// Evaluates the complementary error function. Use it to calculate normal tail probabilities.
    /// The complementary error function `erfc(self)` (libm).
    ///
    /// # See also
    /// [`Self::sqrt()`]; reading: [Error function](https://en.wikipedia.org/wiki/Error_function).
    ///
    #[must_use]
    fn erfc(self) -> Self;
    /// Compares floating-point values with a consistent total order. Use it when sorting must distinguish signed zeros.
    /// The IEEE 754 total order (`-0` before `+0`, NaN at the ends).
    ///
    /// # See also
    /// [`crate::sort_values()`]; reading: [IEEE 754](https://en.wikipedia.org/wiki/IEEE_754).
    ///
    fn total_cmp(&self, other: &Self) -> Ordering;
    /// Checks whether a value marks an undefined number. Use it to detect NaN results.
    /// True for NaN.
    ///
    /// # See also
    /// [`Self::is_finite()`]; reading: [NaN](https://en.wikipedia.org/wiki/NaN).
    ///
    fn is_nan(self) -> bool;
    /// Checks whether a value is an ordinary finite number. Use it to reject infinities and undefined results.
    /// True when the value is neither infinite nor NaN.
    ///
    /// # See also
    /// [`Self::is_nan()`]; reading: [Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    ///
    fn is_finite(self) -> bool;
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $floor:path, $fma:path, $sqrt:path, $exp:path, $ln:path, $lgamma:path, $erfc:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const NAN: Self = <$t>::NAN;
            const INFINITY: Self = <$t>::INFINITY;
            const EPSILON: Self = <$t>::EPSILON;
            const MAX: Self = <$t>::MAX;
            const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                <$t as Convert>::from_f64(v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                <$t as Convert>::to_f64(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn min(self, other: Self) -> Self {
                if self < other { self } else { other }
            }
            #[inline]
            fn max(self, other: Self) -> Self {
                if self > other { self } else { other }
            }
            #[inline]
            fn floor(self) -> Self {
                $floor(self)
            }
            #[inline]
            fn mul_add(self, a: Self, b: Self) -> Self {
                $fma(self, a, b)
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn ln(self) -> Self {
                $ln(self)
            }
            #[inline]
            fn ln_gamma(self) -> Self {
                $lgamma(self).0
            }
            #[inline]
            fn erfc(self) -> Self {
                $erfc(self)
            }
            #[inline]
            fn total_cmp(&self, other: &Self) -> Ordering {
                <$t>::total_cmp(self, other)
            }
            #[inline]
            fn is_nan(self) -> bool {
                <$t>::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}

/// The conversions to and from `f64`, one impl per type (no cast of a type to itself).
trait Convert {
    fn from_f64(v: f64) -> Self;
    fn to_f64(self) -> f64;
}

impl Convert for f64 {
    #[inline]
    fn from_f64(v: f64) -> Self {
        v
    }
    #[inline]
    fn to_f64(self) -> f64 {
        self
    }
}

impl Convert for f32 {
    #[inline]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "rounding f64 to the nearest f32 is the purpose of this conversion"
    )]
    fn from_f64(v: f64) -> Self {
        v as f32
    }
    #[inline]
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
}

impl_float!(
    f32,
    u32,
    libm::floorf,
    libm::fmaf,
    libm::sqrtf,
    libm::expf,
    libm::logf,
    libm::lgammaf_r,
    libm::erfcf
);
impl_float!(
    f64,
    u64,
    libm::floor,
    libm::fma,
    libm::sqrt,
    libm::exp,
    libm::log,
    libm::lgamma_r,
    libm::erfc
);

#[cfg(test)]
mod tests {
    use super::Float;
    use core::cmp::Ordering;

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64).to_bits(), 2.0_f64.to_bits());
        assert_eq!(Float::sqrt(9.0_f32).to_bits(), 3.0_f32.to_bits());
        assert_eq!(Float::ln(1.0_f64).to_bits(), 0);
        assert_eq!(Float::exp(0.0_f32).to_bits(), 1.0_f32.to_bits());
        assert_eq!(Float::ln_gamma(1.0_f64).to_bits(), 0);
        assert_eq!(
            Float::ln_gamma(3.0_f32).to_bits(),
            Float::ln(2.0_f32).to_bits()
        );
        assert_eq!(Float::erfc(0.0_f64).to_bits(), 1.0_f64.to_bits());
        assert_eq!(Float::floor(-0.5_f64).to_bits(), (-1.0_f64).to_bits());
        assert_eq!(Float::floor(2.75_f32).to_bits(), 2.0_f32.to_bits());
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32).to_bits(), 2.5_f32.to_bits());
    }

    #[test]
    fn fused_multiply_add_has_one_rounding() {
        // 0.1 * 10 rounds to 1, but the exact product is above 1 by about 5.55e-17.
        let lo = Float::mul_add(0.1_f64, 10.0, -1.0);
        assert!(lo > 0.0 && lo < 1e-16);
        let lo32 = Float::mul_add(0.1_f32, 10.0, -1.0);
        assert!(lo32 > 0.0 && lo32 < 1e-7);
    }

    #[test]
    fn conversions_constants_order_and_flags() {
        assert_eq!(<f32 as Float>::from_f64(0.1).to_bits(), 0.1_f32.to_bits());
        assert_eq!(Float::to_f64(0.5_f32).to_bits(), 0.5_f64.to_bits());
        assert!(Float::is_nan(f64::NAN));
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(<f32 as Float>::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert_eq!(
            (<f64 as Float>::TWO * <f64 as Float>::HALF).to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(<f32 as Float>::MAX.to_bits(), f32::MAX.to_bits());
        assert_eq!(
            <f64 as Float>::MIN_POSITIVE.to_bits(),
            f64::MIN_POSITIVE.to_bits()
        );
        assert_eq!(<f64 as Float>::EPSILON.to_bits(), f64::EPSILON.to_bits());
        assert_eq!(Float::min(1.0_f64, 2.0).to_bits(), 1.0_f64.to_bits());
        assert_eq!(Float::max(1.0_f32, 2.0).to_bits(), 2.0_f32.to_bits());
        assert_eq!(<f64 as Float>::ZERO.to_bits(), 0);
        assert_eq!(<f64 as Float>::ONE.to_bits(), 1.0_f64.to_bits());
        assert_eq!(Float::total_cmp(&-0.0_f64, &0.0), Ordering::Less);
        assert_eq!(Float::total_cmp(&1.0_f32, &1.0), Ordering::Equal);
    }
}

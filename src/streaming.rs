//! Running statistics for values that arrive one at a time, in fixed memory.
//!
//! The types hold a few numbers and never allocate. Each one has `push` for one value (or one
//! pair) and `merge` to join two parts that were collected apart, for example by two threads
//! or two sensors. A part that is empty is the identity of `merge`.
//!
//! Update rules (derived in `spec/streaming.yaml`, not copied from a source): the central sums
//! `M_k = sum (x_i - mean)^k` are updated with the count `n` after the push and
//! `d = x - mean_old`, `s = d / n`:
//! `M2 += n (n-1) s^2`, `M3 += n (n-1) (n-2) s^3 - 3 s M2_old`,
//! `M4 += n (n-1) (n^2 - 3n + 3) s^4 - 4 s M3_old + 6 s^2 M2_old`; the highest moment is
//! updated first, so each update reads the old lower moments.
//!
//! Units: a mean, minimum, maximum and standard deviation are in the unit of the data; a
//! variance and a covariance are in the unit squared (`x` times `y` for a covariance); a
//! skewness, a kurtosis and a correlation have no unit. A slope is in the unit of `y` per unit
//! of `x`. Every value that is pushed must be finite; `f32` and `f64` are supported through
//! [`Float`]. A count must stay below `2^24` for `f32` and `2^53` for `f64`.
//!
//! Size: `RunningMoments<f64>` is 64 bytes (one count and seven numbers of 8 bytes; one of them keeps the low part of the mean).

use crate::error::{Error, invalid, no_value, value};
use crate::float::Float;
use crate::support::count_of;
use crate::types::Bias;

fn too_few() -> Error {
    invalid("data", "has too few values")
}

fn finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(
            name,
            "every value must be finite (no NaN, no infinity)",
        ))
    }
}

/// The count as a float, or an error when the type cannot count it exactly.
fn count_float<T: Float>(n: u64) -> Result<T, Error> {
    usize::try_from(n)
        .ok()
        .and_then(count_of::<T>)
        .ok_or_else(|| invalid("data", "has too many values for this type"))
}

fn need(n: u64, min: u64) -> Result<(), Error> {
    if n < min { Err(too_few()) } else { Ok(()) }
}

/// Exact sum of two floats as `(rounded sum, error)` (Knuth). Keeps the mean of a stream with a
/// large offset to about twice the precision of the type.
fn two_sum<T: Float>(a: T, b: T) -> (T, T) {
    let s = a + b;
    let bb = s - a;
    (s, (a - (s - bb)) + (b - bb))
}

/// Adds `step` to the pair `(mean, lo)` and renormalises so that `lo` stays below one ulp.
fn add_to_mean<T: Float>(mean: T, lo: T, step: T) -> (T, T) {
    let (s, e) = two_sum(mean, step);
    two_sum(s, lo + e)
}

/// Running count, mean, minimum, maximum and central sums `M2`, `M3`, `M4` of one stream.
/// Use it when values arrive one at a time and the full sample cannot be kept.
/// The results match the batch functions `mean`, `variance`, `skewness` and `kurtosis`
/// of this crate within the tolerance of `docs/expansion/streaming-moments-rs.md`.
/// Number type: computes in the caller's type `T`; an `f32` state stays in `f32`.
/// # Example
/// ```
/// use ricemath_descriptive_stats::streaming::RunningMoments;
/// let mut m = RunningMoments::<f64>::new();
/// m.push_slice(&[1.0, 2.0, 4.0]).unwrap();
/// assert_eq!(m.count(), 3);
/// assert_eq!(m.mean(), Ok(7.0 / 3.0));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RunningMoments<T: Float> {
    n: u64,
    mean: T,
    lo: T,
    m2: T,
    m3: T,
    m4: T,
    min: T,
    max: T,
}

impl<T: Float> Default for RunningMoments<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Float> RunningMoments<T> {
    /// Makes an empty state. Use it to start a new stream.
    ///
    /// # See also
    /// [`RunningMoments::push`]; reading: [Algorithms for calculating variance](https://en.wikipedia.org/wiki/Algorithms_for_calculating_variance).
    #[must_use]
    pub fn new() -> Self {
        Self {
            n: 0,
            mean: T::ZERO,
            lo: T::ZERO,
            m2: T::ZERO,
            m3: T::ZERO,
            m4: T::ZERO,
            min: T::ZERO,
            max: T::ZERO,
        }
    }

    /// Adds one value. Use it for each value as it arrives.
    /// # Errors
    /// `InvalidInput` (argument `x`) when `x` is NaN or infinite; `InvalidInput` (argument
    /// `data`) when the count would pass the exact limit of the type. The state stays unchanged.
    ///
    /// # See also
    /// [`RunningMoments::merge`]; reading: [Algorithms for calculating variance](https://en.wikipedia.org/wiki/Algorithms_for_calculating_variance).
    pub fn push(&mut self, x: T) -> Result<(), Error> {
        finite("x", x)?;
        let n = self.n + 1;
        let nf = count_float::<T>(n)?;
        if self.n == 0 {
            *self = Self::new();
            self.n = 1;
            self.mean = x;
            self.min = x;
            self.max = x;
            return Ok(());
        }
        let three = T::TWO + T::ONE;
        let d = (x - self.mean) - self.lo;
        let s = d / nf;
        let s2 = s * s;
        let term = d * s * (nf - T::ONE);
        let m3_old = self.m3;
        let m2_old = self.m2;
        self.m4 = self.m4 - T::TWO * T::TWO * s * m3_old
            + T::TWO * three * s2 * m2_old
            + term * s2 * (nf * nf - three * nf + three);
        self.m3 = self.m3 - three * s * m2_old + term * s * (nf - T::TWO);
        self.m2 = m2_old + term;
        (self.mean, self.lo) = add_to_mean(self.mean, self.lo, s);
        self.min = self.min.min(x);
        self.max = self.max.max(x);
        self.n = n;
        Ok(())
    }

    /// Adds every value of `xs` in order. All values are checked first: on an error the Use it to add a block of values at once.
    /// state is unchanged.
    /// # Errors
    /// As [`RunningMoments::push`].
    ///
    /// # See also
    /// [`RunningMoments::new`]; reading: [Algorithms for calculating variance](https://en.wikipedia.org/wiki/Algorithms_for_calculating_variance).
    pub fn push_slice(&mut self, xs: &[T]) -> Result<(), Error> {
        for &x in xs {
            finite("x", x)?;
        }
        let total = u64::try_from(xs.len())
            .ok()
            .and_then(|k| self.n.checked_add(k))
            .ok_or_else(|| invalid("data", "has too many values for this type"))?;
        count_float::<T>(total)?;
        for &x in xs {
            self.push(x)?;
        }
        Ok(())
    }

    /// Joins another state into this one, as if its values had been pushed here. Use it to join two parts that were collected apart.
    /// The rule shifts the deviations of each part by its distance to the joint mean.
    /// # Errors
    /// `InvalidInput` when the joint count passes the exact limit of the type.
    ///
    /// # See also
    /// [`RunningMoments::new`]; reading: [Algorithms for calculating variance](https://en.wikipedia.org/wiki/Algorithms_for_calculating_variance).
    pub fn merge(&mut self, other: &Self) -> Result<(), Error> {
        if other.n == 0 {
            return Ok(());
        }
        if self.n == 0 {
            *self = *other;
            return Ok(());
        }
        let total = self
            .n
            .checked_add(other.n)
            .ok_or_else(|| invalid("data", "has too many values for this type"))?;
        let n = count_float::<T>(total)?;
        let (na, nb) = (count_float::<T>(self.n)?, count_float::<T>(other.n)?);
        let delta = (other.mean - self.mean) + (other.lo - self.lo);
        let (p, q) = (delta * (nb / n), delta * (na / n));
        let (p2, q2) = (p * p, q * q);
        let (four, six) = (T::TWO * T::TWO, T::TWO * (T::TWO + T::ONE));
        let three = T::TWO + T::ONE;
        let (a2, a3) = (self.m2, self.m3);
        let (b2, b3) = (other.m2, other.m3);
        self.m4 = self.m4
            + other.m4
            + four * (q * b3 - p * a3)
            + six * (p2 * a2 + q2 * b2)
            + (na * p2 * p2 + nb * q2 * q2);
        self.m3 = a3 + b3 + three * (q * b2 - p * a2) + (nb * q2 * q - na * p2 * p);
        self.m2 = a2 + b2 + na * p2 + nb * q2;
        (self.mean, self.lo) = add_to_mean(self.mean, self.lo, p);
        self.min = self.min.min(other.min);
        self.max = self.max.max(other.max);
        self.n = total;
        Ok(())
    }

    /// The number of values pushed. Use it to read how many values the state holds.
    ///
    /// # See also
    /// [`RunningMoments::new`]; reading: [Algorithms for calculating variance](https://en.wikipedia.org/wiki/Algorithms_for_calculating_variance).
    #[must_use]
    pub fn count(&self) -> u64 {
        self.n
    }

    /// The mean, in the unit of the data. Use it to read the centre of the values.
    /// # Errors
    /// `InvalidInput` for an empty state; `NoValue` for a nonfinite result.
    ///
    /// # See also
    /// [`RunningMoments::new`]; reading: [Algorithms for calculating variance](https://en.wikipedia.org/wiki/Algorithms_for_calculating_variance).
    pub fn mean(&self) -> Result<T, Error> {
        need(self.n, 1)?;
        value(self.mean)
    }

    /// The sample variance (divisor `n - 1`), in the unit squared. Use it to read the spread of a sample.
    /// # Errors
    /// `InvalidInput` for fewer than two values; `NoValue` for a nonfinite result.
    ///
    /// # See also
    /// [`RunningMoments::new`]; reading: [Algorithms for calculating variance](https://en.wikipedia.org/wiki/Algorithms_for_calculating_variance).
    pub fn variance(&self) -> Result<T, Error> {
        need(self.n, 2)?;
        value(self.m2 / (count_float::<T>(self.n)? - T::ONE))
    }

    /// The population variance (divisor `n`), in the unit squared. Use it when the values are the whole population.
    /// # Errors
    /// `InvalidInput` for an empty state; `NoValue` for a nonfinite result.
    ///
    /// # See also
    /// [`RunningMoments::new`]; reading: [Algorithms for calculating variance](https://en.wikipedia.org/wiki/Algorithms_for_calculating_variance).
    pub fn variance_population(&self) -> Result<T, Error> {
        need(self.n, 1)?;
        value(self.m2 / count_float::<T>(self.n)?)
    }

    /// The sample standard deviation, the square root of [`RunningMoments::variance`]. Use it to read the spread in the unit of the data.
    /// # Errors
    /// As [`RunningMoments::variance`].
    ///
    /// # See also
    /// [`RunningMoments::new`]; reading: [Algorithms for calculating variance](https://en.wikipedia.org/wiki/Algorithms_for_calculating_variance).
    pub fn standard_deviation(&self) -> Result<T, Error> {
        Ok(self.variance()?.sqrt())
    }

    /// The Type A standard uncertainty of the mean, `sqrt(variance / n)`. Use it to state the uncertainty of the mean.
    /// # Errors
    /// As [`RunningMoments::variance`].
    ///
    /// # See also
    /// [`RunningMoments::new`]; reading: [Algorithms for calculating variance](https://en.wikipedia.org/wiki/Algorithms_for_calculating_variance).
    pub fn standard_error(&self) -> Result<T, Error> {
        let v = self.variance()?;
        value((v / count_float::<T>(self.n)?).sqrt())
    }

    /// The skewness `g1 = m3 / m2^(3/2)`; `Bias::Corrected` multiplies by Use it to describe the asymmetry of the values.
    /// `sqrt(n (n - 1)) / (n - 2)`, as the batch function `skewness` does.
    /// # Errors
    /// `InvalidInput` for fewer than one value (corrected: three); `NoValue` for zero spread
    /// or a nonfinite result.
    ///
    /// # See also
    /// [`RunningMoments::new`]; reading: [Algorithms for calculating variance](https://en.wikipedia.org/wiki/Algorithms_for_calculating_variance).
    pub fn skewness(&self, bias: Bias) -> Result<T, Error> {
        need(self.n, if bias == Bias::Corrected { 3 } else { 1 })?;
        if self.m2 <= T::ZERO {
            return Err(no_value("zero variance"));
        }
        let n = count_float::<T>(self.n)?;
        let (m2, m3) = (self.m2 / n, self.m3 / n);
        let g1 = m3 / (m2 * m2.sqrt());
        value(if bias == Bias::Corrected {
            g1 * (n * (n - T::ONE)).sqrt() / (n - T::TWO)
        } else {
            g1
        })
    }

    /// The excess kurtosis `g2 = m4 / m2^2 - 3`; `Bias::Corrected` applies Use it to describe the weight of the tails.
    /// `((n + 1) g2 + 6) (n - 1) / ((n - 2) (n - 3))`, as the batch function `kurtosis` does.
    /// # Errors
    /// `InvalidInput` for fewer than one value (corrected: four); `NoValue` for zero spread
    /// or a nonfinite result.
    ///
    /// # See also
    /// [`RunningMoments::new`]; reading: [Algorithms for calculating variance](https://en.wikipedia.org/wiki/Algorithms_for_calculating_variance).
    pub fn kurtosis(&self, bias: Bias) -> Result<T, Error> {
        need(self.n, if bias == Bias::Corrected { 4 } else { 1 })?;
        if self.m2 <= T::ZERO {
            return Err(no_value("zero variance"));
        }
        let n = count_float::<T>(self.n)?;
        let three = T::TWO + T::ONE;
        let (m2, m4) = (self.m2 / n, self.m4 / n);
        let g2 = (m4 / m2) / m2 - three;
        value(if bias == Bias::Corrected {
            ((n + T::ONE) * g2 + three * T::TWO) * (n - T::ONE) / ((n - T::TWO) * (n - three))
        } else {
            g2
        })
    }

    /// The smallest value pushed. Use it to read the smallest value.
    /// # Errors
    /// `InvalidInput` for an empty state.
    ///
    /// # See also
    /// [`RunningMoments::new`]; reading: [Algorithms for calculating variance](https://en.wikipedia.org/wiki/Algorithms_for_calculating_variance).
    pub fn min(&self) -> Result<T, Error> {
        need(self.n, 1)?;
        Ok(self.min)
    }

    /// The largest value pushed. Use it to read the largest value.
    /// # Errors
    /// `InvalidInput` for an empty state.
    ///
    /// # See also
    /// [`RunningMoments::new`]; reading: [Algorithms for calculating variance](https://en.wikipedia.org/wiki/Algorithms_for_calculating_variance).
    pub fn max(&self) -> Result<T, Error> {
        need(self.n, 1)?;
        Ok(self.max)
    }

    /// Makes the state empty. Use it to start again with an empty state.
    ///
    /// # See also
    /// [`RunningMoments::new`]; reading: [Algorithms for calculating variance](https://en.wikipedia.org/wiki/Algorithms_for_calculating_variance).
    pub fn reset(&mut self) {
        *self = Self::new();
    }
}

/// Running weighted mean and weighted variance for weights `w > 0`.
/// The variance has the meaning of the batch function `weighted_variance`: the weighted
/// central sum divided by the sum of weights.
/// # Example
/// ```
/// use ricemath_descriptive_stats::streaming::RunningWeighted;
/// let mut r = RunningWeighted::<f64>::new();
/// r.push(1.0, 1.0).unwrap();
/// r.push(3.0, 1.0).unwrap();
/// assert_eq!(r.variance(), Ok(1.0));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RunningWeighted<T: Float> {
    n: u64,
    sw: T,
    sw2: T,
    mean: T,
    m2: T,
}

impl<T: Float> Default for RunningWeighted<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Float> RunningWeighted<T> {
    /// Makes an empty state. Use it to start a new stream.
    ///
    /// # See also
    /// [`RunningWeighted::push`]; reading: [Weighted arithmetic mean](https://en.wikipedia.org/wiki/Weighted_arithmetic_mean).
    #[must_use]
    pub fn new() -> Self {
        Self {
            n: 0,
            sw: T::ZERO,
            sw2: T::ZERO,
            mean: T::ZERO,
            m2: T::ZERO,
        }
    }

    /// Adds the value `x` with the weight `w`. Use it for each value as it arrives.
    /// # Errors
    /// `InvalidInput` (argument `x`) for a nonfinite `x`; `InvalidInput` (argument `w`) unless
    /// `w` is finite and above zero; `NoValue` when the sum of weights is not finite.
    ///
    /// # See also
    /// [`RunningWeighted::merge`]; reading: [Weighted arithmetic mean](https://en.wikipedia.org/wiki/Weighted_arithmetic_mean).
    pub fn push(&mut self, x: T, w: T) -> Result<(), Error> {
        finite("x", x)?;
        if !w.is_finite() || w <= T::ZERO {
            return Err(invalid("w", "must be finite and above 0"));
        }
        let n = self.n + 1;
        count_float::<T>(n)?;
        let sw = self.sw + w;
        let sw2 = self.sw2 + w * w;
        if !sw.is_finite() || !sw2.is_finite() {
            return Err(no_value("the sum of weights is not a finite value"));
        }
        let d = x - self.mean;
        let mean = self.mean + d * (w / sw);
        self.m2 = self.m2 + w * d * (x - mean);
        self.mean = mean;
        self.sw = sw;
        self.sw2 = sw2;
        self.n = n;
        Ok(())
    }

    /// Joins another state into this one. Use it to join two parts that were collected apart.
    /// # Errors
    /// `InvalidInput` when the joint count passes the exact limit of the type; `NoValue` when
    /// the sum of weights is not finite.
    ///
    /// # See also
    /// [`RunningWeighted::new`]; reading: [Weighted arithmetic mean](https://en.wikipedia.org/wiki/Weighted_arithmetic_mean).
    pub fn merge(&mut self, other: &Self) -> Result<(), Error> {
        if other.n == 0 {
            return Ok(());
        }
        if self.n == 0 {
            *self = *other;
            return Ok(());
        }
        let total = self
            .n
            .checked_add(other.n)
            .ok_or_else(|| invalid("data", "has too many values for this type"))?;
        count_float::<T>(total)?;
        let sw = self.sw + other.sw;
        if !sw.is_finite() {
            return Err(no_value("the sum of weights is not a finite value"));
        }
        let delta = other.mean - self.mean;
        self.m2 = self.m2 + other.m2 + delta * delta * (self.sw * (other.sw / sw));
        self.mean = self.mean + delta * (other.sw / sw);
        self.sw2 = self.sw2 + other.sw2;
        self.sw = sw;
        self.n = total;
        Ok(())
    }

    /// The number of values pushed. Use it to read how many values the state holds.
    ///
    /// # See also
    /// [`RunningWeighted::new`]; reading: [Weighted arithmetic mean](https://en.wikipedia.org/wiki/Weighted_arithmetic_mean).
    #[must_use]
    pub fn count(&self) -> u64 {
        self.n
    }

    /// The sum of the weights (no unit). Use it to read the total weight.
    ///
    /// # See also
    /// [`RunningWeighted::new`]; reading: [Weighted arithmetic mean](https://en.wikipedia.org/wiki/Weighted_arithmetic_mean).
    #[must_use]
    pub fn sum_of_weights(&self) -> T {
        self.sw
    }

    /// The weighted mean, in the unit of the data. Use it to read the centre of the values.
    /// # Errors
    /// `InvalidInput` for an empty state; `NoValue` for a nonfinite result.
    ///
    /// # See also
    /// [`RunningWeighted::new`]; reading: [Weighted arithmetic mean](https://en.wikipedia.org/wiki/Weighted_arithmetic_mean).
    pub fn mean(&self) -> Result<T, Error> {
        need(self.n, 1)?;
        value(self.mean)
    }

    /// The weighted variance `sum w (x - mean)^2 / sum w`, in the unit squared. Use it to read the spread of a sample.
    /// # Errors
    /// `InvalidInput` for an empty state; `NoValue` for a nonfinite result.
    ///
    /// # See also
    /// [`RunningWeighted::new`]; reading: [Weighted arithmetic mean](https://en.wikipedia.org/wiki/Weighted_arithmetic_mean).
    pub fn variance(&self) -> Result<T, Error> {
        need(self.n, 1)?;
        value(self.m2 / self.sw)
    }

    /// The variance for reliability weights, `sum w (x - mean)^2 / (W - sum w^2 / W)`. Use it when the weights show how much to trust each value.
    /// # Errors
    /// `InvalidInput` for an empty state; `NoValue` when the denominator is not above zero
    /// or the result is not finite.
    ///
    /// # See also
    /// [`RunningWeighted::new`]; reading: [Weighted arithmetic mean](https://en.wikipedia.org/wiki/Weighted_arithmetic_mean).
    pub fn variance_reliability(&self) -> Result<T, Error> {
        need(self.n, 1)?;
        let den = self.sw - self.sw2 / self.sw;
        if den <= T::ZERO || !den.is_finite() {
            return Err(no_value(
                "the corrected weight denominator must be positive and finite",
            ));
        }
        value(self.m2 / den)
    }

    /// Makes the state empty. Use it to start again with an empty state.
    ///
    /// # See also
    /// [`RunningWeighted::new`]; reading: [Weighted arithmetic mean](https://en.wikipedia.org/wiki/Weighted_arithmetic_mean).
    pub fn reset(&mut self) {
        *self = Self::new();
    }
}

/// Running covariance, correlation and least-squares line of `y` on `x` for pairs.
/// # Example
/// ```
/// use ricemath_descriptive_stats::streaming::RunningCovariance;
/// let mut c = RunningCovariance::<f64>::new();
/// for (x, y) in [(1.0, 2.0), (2.0, 4.0), (3.0, 6.0)] {
///     c.push(x, y).unwrap();
/// }
/// assert_eq!(c.slope(), Ok(2.0));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RunningCovariance<T: Float> {
    n: u64,
    mx: T,
    my: T,
    sxx: T,
    syy: T,
    sxy: T,
}

impl<T: Float> Default for RunningCovariance<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Float> RunningCovariance<T> {
    /// Makes an empty state. Use it to start a new stream.
    ///
    /// # See also
    /// [`RunningCovariance::push`]; reading: [Covariance](https://en.wikipedia.org/wiki/Covariance).
    #[must_use]
    pub fn new() -> Self {
        Self {
            n: 0,
            mx: T::ZERO,
            my: T::ZERO,
            sxx: T::ZERO,
            syy: T::ZERO,
            sxy: T::ZERO,
        }
    }

    /// Adds the pair `(x, y)`. Use it for each value as it arrives.
    /// # Errors
    /// `InvalidInput` (argument `x` or `y`) for a nonfinite value, or when the count passes
    /// the exact limit of the type.
    ///
    /// # See also
    /// [`RunningCovariance::merge`]; reading: [Covariance](https://en.wikipedia.org/wiki/Covariance).
    pub fn push(&mut self, x: T, y: T) -> Result<(), Error> {
        finite("x", x)?;
        finite("y", y)?;
        let n = self.n + 1;
        let nf = count_float::<T>(n)?;
        let dx = x - self.mx;
        let dy = y - self.my;
        self.mx = self.mx + dx / nf;
        self.my = self.my + dy / nf;
        self.sxx = self.sxx + dx * (x - self.mx);
        self.syy = self.syy + dy * (y - self.my);
        self.sxy = self.sxy + dx * (y - self.my);
        self.n = n;
        Ok(())
    }

    /// Joins another state into this one. Use it to join two parts that were collected apart.
    /// # Errors
    /// `InvalidInput` when the joint count passes the exact limit of the type.
    ///
    /// # See also
    /// [`RunningCovariance::new`]; reading: [Covariance](https://en.wikipedia.org/wiki/Covariance).
    pub fn merge(&mut self, other: &Self) -> Result<(), Error> {
        if other.n == 0 {
            return Ok(());
        }
        if self.n == 0 {
            *self = *other;
            return Ok(());
        }
        let total = self
            .n
            .checked_add(other.n)
            .ok_or_else(|| invalid("data", "has too many values for this type"))?;
        let n = count_float::<T>(total)?;
        let (na, nb) = (count_float::<T>(self.n)?, count_float::<T>(other.n)?);
        let (dx, dy) = (other.mx - self.mx, other.my - self.my);
        let f = na * (nb / n);
        self.sxx = self.sxx + other.sxx + dx * dx * f;
        self.syy = self.syy + other.syy + dy * dy * f;
        self.sxy = self.sxy + other.sxy + dx * dy * f;
        self.mx = self.mx + dx * (nb / n);
        self.my = self.my + dy * (nb / n);
        self.n = total;
        Ok(())
    }

    /// The number of pairs pushed. Use it to read how many values the state holds.
    ///
    /// # See also
    /// [`RunningCovariance::new`]; reading: [Covariance](https://en.wikipedia.org/wiki/Covariance).
    #[must_use]
    pub fn count(&self) -> u64 {
        self.n
    }

    /// The sample covariance (divisor `n - 1`), in the unit of `x` times the unit of `y`. Use it to read how x and y vary together.
    /// # Errors
    /// `InvalidInput` for fewer than two pairs; `NoValue` for a nonfinite result.
    ///
    /// # See also
    /// [`RunningCovariance::new`]; reading: [Covariance](https://en.wikipedia.org/wiki/Covariance).
    pub fn covariance(&self) -> Result<T, Error> {
        need(self.n, 2)?;
        value(self.sxy / (count_float::<T>(self.n)? - T::ONE))
    }

    /// The Pearson correlation (no unit), in `[-1, 1]`. Use it to read the strength of the linear link.
    /// # Errors
    /// `InvalidInput` for fewer than two pairs; `NoValue` when `x` or `y` is constant.
    ///
    /// # See also
    /// [`RunningCovariance::new`]; reading: [Covariance](https://en.wikipedia.org/wiki/Covariance).
    pub fn correlation(&self) -> Result<T, Error> {
        need(self.n, 2)?;
        if self.sxx <= T::ZERO || self.syy <= T::ZERO {
            return Err(no_value("a correlation needs two inputs that vary"));
        }
        let r = self.sxy / (self.sxx.sqrt() * self.syy.sqrt());
        value(r.min(T::ONE).max(T::ZERO - T::ONE))
    }

    /// The slope of the least-squares line of `y` on `x`, in the unit of `y` per unit of `x`. Use it to read the rate of change of y with x.
    /// # Errors
    /// `InvalidInput` for fewer than two pairs; `NoValue` when `x` is constant.
    ///
    /// # See also
    /// [`RunningCovariance::new`]; reading: [Covariance](https://en.wikipedia.org/wiki/Covariance).
    pub fn slope(&self) -> Result<T, Error> {
        need(self.n, 2)?;
        if self.sxx <= T::ZERO {
            return Err(no_value("a slope needs x values that vary"));
        }
        value(self.sxy / self.sxx)
    }

    /// The intercept of the least-squares line of `y` on `x`, in the unit of `y`. Use it to read the value of y at x = 0.
    /// # Errors
    /// As [`RunningCovariance::slope`].
    ///
    /// # See also
    /// [`RunningCovariance::new`]; reading: [Covariance](https://en.wikipedia.org/wiki/Covariance).
    pub fn intercept(&self) -> Result<T, Error> {
        let slope = self.slope()?;
        value(self.my - slope * self.mx)
    }

    /// Makes the state empty. Use it to start again with an empty state.
    ///
    /// # See also
    /// [`RunningCovariance::new`]; reading: [Covariance](https://en.wikipedia.org/wiki/Covariance).
    pub fn reset(&mut self) {
        *self = Self::new();
    }
}

/// Exponentially weighted mean and variance with smoothing `alpha`.
/// The first value sets `mean = x` and `variance = 0`. Then, with `d = x - mean`:
/// `mean += alpha d`, `variance = (1 - alpha) (variance + alpha d^2)`.
/// # Example
/// ```
/// use ricemath_descriptive_stats::streaming::ExponentialMoments;
/// let mut e = ExponentialMoments::<f64>::new(0.5).unwrap();
/// e.push(1.0).unwrap();
/// e.push(3.0).unwrap();
/// assert_eq!(e.mean(), Ok(2.0));
/// assert_eq!(e.variance(), Ok(1.0));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExponentialMoments<T: Float> {
    alpha: T,
    n: u64,
    mean: T,
    var: T,
}

impl<T: Float> ExponentialMoments<T> {
    /// Makes an empty state with the smoothing factor `alpha` (no unit). Use it to start a new stream.
    /// # Errors
    /// `InvalidInput` (argument `alpha`) unless `0 < alpha <= 1` and `alpha` is finite.
    ///
    /// # See also
    /// [`ExponentialMoments::push`]; reading: [Moving average](https://en.wikipedia.org/wiki/Moving_average).
    pub fn new(alpha: T) -> Result<Self, Error> {
        if !alpha.is_finite() || alpha <= T::ZERO || alpha > T::ONE {
            return Err(invalid("alpha", "must be finite, above 0 and at most 1"));
        }
        Ok(Self {
            alpha,
            n: 0,
            mean: T::ZERO,
            var: T::ZERO,
        })
    }

    /// Adds one value. Use it for each value as it arrives.
    /// # Errors
    /// `InvalidInput` for a nonfinite `x` or a count past the exact limit of the type.
    ///
    /// # See also
    /// [`ExponentialMoments::merge`]; reading: [Moving average](https://en.wikipedia.org/wiki/Moving_average).
    pub fn push(&mut self, x: T) -> Result<(), Error> {
        finite("x", x)?;
        let n = self.n + 1;
        count_float::<T>(n)?;
        if self.n == 0 {
            self.mean = x;
            self.var = T::ZERO;
        } else {
            let d = x - self.mean;
            self.mean = self.mean + self.alpha * d;
            self.var = (T::ONE - self.alpha) * (self.var + self.alpha * d * d);
        }
        self.n = n;
        Ok(())
    }

    /// The number of values pushed. Use it to read how many values the state holds.
    ///
    /// # See also
    /// [`ExponentialMoments::new`]; reading: [Moving average](https://en.wikipedia.org/wiki/Moving_average).
    #[must_use]
    pub fn count(&self) -> u64 {
        self.n
    }

    /// The smoothing factor. Use it to read the smoothing factor.
    ///
    /// # See also
    /// [`ExponentialMoments::new`]; reading: [Moving average](https://en.wikipedia.org/wiki/Moving_average).
    #[must_use]
    pub fn alpha(&self) -> T {
        self.alpha
    }

    /// The exponentially weighted mean, in the unit of the data. Use it to read the centre of the values.
    /// # Errors
    /// `InvalidInput` for an empty state; `NoValue` for a nonfinite result.
    ///
    /// # See also
    /// [`ExponentialMoments::new`]; reading: [Moving average](https://en.wikipedia.org/wiki/Moving_average).
    pub fn mean(&self) -> Result<T, Error> {
        need(self.n, 1)?;
        value(self.mean)
    }

    /// The exponentially weighted variance, in the unit squared. Use it to read the spread of a sample.
    /// # Errors
    /// `InvalidInput` for an empty state; `NoValue` for a nonfinite result.
    ///
    /// # See also
    /// [`ExponentialMoments::new`]; reading: [Moving average](https://en.wikipedia.org/wiki/Moving_average).
    pub fn variance(&self) -> Result<T, Error> {
        need(self.n, 1)?;
        value(self.var)
    }

    /// The square root of [`ExponentialMoments::variance`]. Use it to read the spread in the unit of the data.
    /// # Errors
    /// As [`ExponentialMoments::variance`].
    ///
    /// # See also
    /// [`ExponentialMoments::new`]; reading: [Moving average](https://en.wikipedia.org/wiki/Moving_average).
    pub fn standard_deviation(&self) -> Result<T, Error> {
        Ok(self.variance()?.sqrt())
    }

    /// Makes the state empty; `alpha` stays. Use it to start again with an empty state.
    ///
    /// # See also
    /// [`ExponentialMoments::new`]; reading: [Moving average](https://en.wikipedia.org/wiki/Moving_average).
    pub fn reset(&mut self) {
        self.n = 0;
        self.mean = T::ZERO;
        self.var = T::ZERO;
    }
}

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
use crate::support::{count_of, count_u64};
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
    count_u64::<T>(n).ok_or_else(|| invalid("data", "has too many values for this type"))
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
    ///
    /// # References
    ///
    /// Method: `docs/methods/moments.md#mean`.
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
    ///
    /// # References
    ///
    /// Method: `docs/methods/moments.md#variance`.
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
    ///
    /// # References
    ///
    /// Method: `docs/methods/moments.md#skewness`.
    /// - NIST/SEMATECH (n.d.), e-Handbook of Statistical Methods; locator: Section 1.3.5.11; taken from another text; the work itself was not read.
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
    ///
    /// # References
    ///
    /// Method: `docs/methods/moments.md#kurtosis`.
    /// - NIST/SEMATECH (n.d.), e-Handbook of Statistical Methods; locator: Section 1.3.5.11; taken from another text; the work itself was not read.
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
    /// [`ExponentialMoments::mean`]; reading: [Moving average](https://en.wikipedia.org/wiki/Moving_average).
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

// ---------------------------------------------------------------------------------------------
// Skip forms: `push_slice_skipping` adds the finite values and counts the others.
// ---------------------------------------------------------------------------------------------

/// The number of finite values in `xs`.
fn finite_count<T: Float>(xs: &[T]) -> usize {
    xs.iter().filter(|x| x.is_finite()).count()
}

impl<T: Float> RunningMoments<T> {
    /// Adds the finite values of `xs` in order and skips the others. Use it for data that can hold NaN or infinite values.
    /// Returns how many values were skipped. The strict [`RunningMoments::push_slice`] is not changed.
    /// # Errors
    /// `InvalidInput` (argument `data`) when the count would pass the exact limit of the type.
    /// The state stays unchanged on an error.
    ///
    /// # References
    /// Welford (1962), doi:10.1080/00401706.1962.10490022; Chan, Golub and `LeVeque` (1983), doi:10.1080/00031305.1983.10483115 (update and merge rules; see `spec/derivations/streaming_quantiles.md`).
    ///
    /// # See also
    /// [`RunningMoments::push_slice`]; reading: [Algorithms for calculating variance](https://en.wikipedia.org/wiki/Algorithms_for_calculating_variance).
    pub fn push_slice_skipping(&mut self, xs: &[T]) -> Result<usize, Error> {
        let good = finite_count(xs);
        let total = u64::try_from(good)
            .ok()
            .and_then(|k| self.n.checked_add(k))
            .ok_or_else(|| invalid("data", "has too many values for this type"))?;
        count_float::<T>(total)?;
        for &x in xs.iter().filter(|x| x.is_finite()) {
            self.push(x)?;
        }
        Ok(xs.len() - good)
    }
}

impl<T: Float> RunningWeighted<T> {
    /// Adds each pair `(x, w)` of two slices and skips a pair when `x` or `w` is not finite. Use it for data that can hold NaN or infinite values.
    /// Returns how many pairs were skipped.
    /// # Errors
    /// `InvalidInput` (argument `w`) when the slices differ in length or a finite `w` is not above 0; `NoValue` when the sum of weights is not finite; `InvalidInput` for a count past the limit. The pairs before the fault are added.
    ///
    /// # References
    /// West (weighted update) is not cited: no source was read. The update rule is derived in `spec/derivations/streaming.md`.
    ///
    /// # See also
    /// [`RunningWeighted::push`]; reading: [Weighted arithmetic mean](https://en.wikipedia.org/wiki/Weighted_arithmetic_mean).
    pub fn push_slice_skipping(&mut self, xs: &[T], ws: &[T]) -> Result<usize, Error> {
        if xs.len() != ws.len() {
            return Err(invalid("w", "must have the length of x"));
        }
        let mut skipped = 0;
        for (&x, &w) in xs.iter().zip(ws) {
            if x.is_finite() && w.is_finite() {
                self.push(x, w)?;
            } else {
                skipped += 1;
            }
        }
        Ok(skipped)
    }
}

impl<T: Float> RunningCovariance<T> {
    /// Adds each pair `(x, y)` of two slices and skips a pair when `x` or `y` is not finite. Use it for paired data that can hold NaN or infinite values.
    /// Returns how many pairs were skipped.
    /// # Errors
    /// `InvalidInput` when the slices differ in length or the count would pass the exact limit of the type. The state stays unchanged on an error.
    ///
    /// # References
    /// Chan, Golub and `LeVeque` (1983), doi:10.1080/00031305.1983.10483115 (the pairwise update idea; locator missing, text not read).
    ///
    /// # See also
    /// [`RunningCovariance::push`]; reading: [Covariance](https://en.wikipedia.org/wiki/Covariance).
    pub fn push_slice_skipping(&mut self, xs: &[T], ys: &[T]) -> Result<usize, Error> {
        if xs.len() != ys.len() {
            return Err(invalid("y", "must have the length of x"));
        }
        let good = xs
            .iter()
            .zip(ys)
            .filter(|(x, y)| x.is_finite() && y.is_finite())
            .count();
        let total = u64::try_from(good)
            .ok()
            .and_then(|k| self.n.checked_add(k))
            .ok_or_else(|| invalid("data", "has too many values for this type"))?;
        count_float::<T>(total)?;
        for (&x, &y) in xs.iter().zip(ys) {
            if x.is_finite() && y.is_finite() {
                self.push(x, y)?;
            }
        }
        Ok(xs.len() - good)
    }
}

impl<T: Float> ExponentialMoments<T> {
    /// Adds the finite values of `xs` in order and skips the others. Use it for data that can hold NaN or infinite values.
    /// Returns how many values were skipped.
    /// # Errors
    /// `InvalidInput` for a count past the exact limit of the type. The values before the fault are added.
    ///
    /// # References
    /// No source was read; the update rule is the definition of the exponential average.
    ///
    /// # See also
    /// [`ExponentialMoments::push`]; reading: [Moving average](https://en.wikipedia.org/wiki/Moving_average).
    pub fn push_slice_skipping(&mut self, xs: &[T]) -> Result<usize, Error> {
        let mut skipped = 0;
        for &x in xs {
            if x.is_finite() {
                self.push(x)?;
            } else {
                skipped += 1;
            }
        }
        Ok(skipped)
    }
}

// ---------------------------------------------------------------------------------------------
// RunningHistogram: counts in fixed bins, memory from the caller.
// ---------------------------------------------------------------------------------------------

/// A histogram with fixed edges that counts values one at a time. Use it for data that is too large for memory.
///
/// The caller owns the memory: `edges` (strictly increasing, `bins + 1` values) and `counts`
/// (`bins` values). A value `x` is in bin `i` when `edges[i] <= x < edges[i+1]`; the last bin
/// also holds `x == edges[bins]`. Values under the first edge are counted in `below`, values
/// over the last edge in `above`. Counts are exact integers, so a merge of parts equals one pass.
///
/// # References
/// No source was read; the counting rule is the definition of a histogram. See `spec/derivations/streaming_quantiles.md`.
#[derive(Debug)]
pub struct RunningHistogram<'a, T: Float> {
    edges: &'a [T],
    counts: &'a mut [u64],
    below: u64,
    above: u64,
}

impl<'a, T: Float> RunningHistogram<'a, T> {
    /// Makes a histogram over the edges and clears the counts. Use it before the first value.
    /// # Errors
    /// `InvalidInput` (argument `edges`) unless the edges are finite, strictly increasing and one more than `counts`; `InvalidInput` (argument `counts`) when `counts` is empty.
    ///
    /// # See also
    /// [`RunningHistogram::push`]; reading: [Histogram](https://en.wikipedia.org/wiki/Histogram).
    pub fn new(edges: &'a [T], counts: &'a mut [u64]) -> Result<Self, Error> {
        if counts.is_empty() {
            return Err(invalid("counts", "must hold at least one bin"));
        }
        if edges.len() != counts.len() + 1 {
            return Err(invalid("edges", "must have one more value than counts"));
        }
        if edges.iter().any(|e| !e.is_finite())
            || edges.windows(2).any(|w| !matches!(w, [a, b] if a < b))
        {
            return Err(invalid("edges", "must be finite and strictly increasing"));
        }
        counts.fill(0);
        Ok(Self {
            edges,
            counts,
            below: 0,
            above: 0,
        })
    }

    /// Adds one value. Use it for each value as it arrives.
    /// # Errors
    /// `InvalidInput` (argument `x`) for a NaN or infinite `x`.
    ///
    /// # See also
    /// [`RunningHistogram::merge`]; reading: [Histogram](https://en.wikipedia.org/wiki/Histogram).
    pub fn push(&mut self, x: T) -> Result<(), Error> {
        finite("x", x)?;
        let (Some(&first), Some(&last)) = (self.edges.first(), self.edges.last()) else {
            return Ok(());
        };
        if x < first {
            self.below += 1;
        } else if x > last {
            self.above += 1;
        } else {
            let after = self.edges.partition_point(|&e| e <= x);
            let bin = after.saturating_sub(1).min(self.counts.len() - 1);
            if let Some(c) = self.counts.get_mut(bin) {
                *c += 1;
            }
        }
        Ok(())
    }

    /// Adds every value of `xs`. Use it to add a block of values at once.
    /// # Errors
    /// `InvalidInput` when a value is not finite. All values are checked first, so the state is unchanged on an error.
    ///
    /// # See also
    /// [`RunningHistogram::push_slice_skipping`]; reading: [Histogram](https://en.wikipedia.org/wiki/Histogram).
    pub fn push_slice(&mut self, xs: &[T]) -> Result<(), Error> {
        for &x in xs {
            finite("x", x)?;
        }
        for &x in xs {
            self.push(x)?;
        }
        Ok(())
    }

    /// Adds the finite values of `xs` and skips the others. Use it for data that can hold NaN or infinite values.
    /// Returns how many values were skipped.
    /// # Errors
    /// None in practice; the result type matches the other skip forms.
    ///
    /// # See also
    /// [`RunningHistogram::push_slice`]; reading: [Histogram](https://en.wikipedia.org/wiki/Histogram).
    pub fn push_slice_skipping(&mut self, xs: &[T]) -> Result<usize, Error> {
        let good = finite_count(xs);
        for &x in xs.iter().filter(|x| x.is_finite()) {
            self.push(x)?;
        }
        Ok(xs.len() - good)
    }

    /// Joins another histogram into this one. Use it to join two parts that were collected apart.
    /// # Errors
    /// `InvalidInput` (argument `other`) unless the edges are equal; `InvalidInput` (argument `data`) when a count overflows.
    ///
    /// # See also
    /// [`RunningHistogram::new`]; reading: [Histogram](https://en.wikipedia.org/wiki/Histogram).
    pub fn merge(&mut self, other: &RunningHistogram<'_, T>) -> Result<(), Error> {
        if self.edges != other.edges {
            return Err(invalid("other", "must have equal edges"));
        }
        let over = || invalid("data", "has too many values for this type");
        let below = self.below.checked_add(other.below).ok_or_else(over)?;
        let above = self.above.checked_add(other.above).ok_or_else(over)?;
        let mut sum = below.checked_add(above).ok_or_else(over)?;
        for (a, b) in self.counts.iter().zip(other.counts.iter()) {
            let c = a.checked_add(*b).ok_or_else(over)?;
            sum = sum.checked_add(c).ok_or_else(over)?;
        }
        for (a, b) in self.counts.iter_mut().zip(other.counts.iter()) {
            *a += *b;
        }
        self.below = below;
        self.above = above;
        Ok(())
    }

    /// The number of values pushed, the ones under and over the edges included. Use it to read the total.
    ///
    /// # See also
    /// [`RunningHistogram::below`]; reading: [Histogram](https://en.wikipedia.org/wiki/Histogram).
    #[must_use]
    pub fn count(&self) -> u64 {
        self.below + self.above + self.counts.iter().sum::<u64>()
    }

    /// The number of values under the first edge. Use it to see how much data the bins miss.
    ///
    /// # See also
    /// [`RunningHistogram::above`]; reading: [Histogram](https://en.wikipedia.org/wiki/Histogram).
    #[must_use]
    pub fn below(&self) -> u64 {
        self.below
    }

    /// The number of values over the last edge. Use it to see how much data the bins miss.
    ///
    /// # See also
    /// [`RunningHistogram::below`]; reading: [Histogram](https://en.wikipedia.org/wiki/Histogram).
    #[must_use]
    pub fn above(&self) -> u64 {
        self.above
    }

    /// The counts of the bins. Use it to read the histogram.
    ///
    /// # See also
    /// [`RunningHistogram::density`]; reading: [Histogram](https://en.wikipedia.org/wiki/Histogram).
    #[must_use]
    pub fn counts(&self) -> &[u64] {
        self.counts
    }

    /// Writes the density of each bin: `count / (total * width)`, where the total includes the values under and over the edges. Use it to compare with a probability density.
    /// The unit is the inverse of the unit of the data.
    /// # Errors
    /// `InvalidInput` (argument `data`) when no value was pushed or the count is not exact in the type; `InvalidInput` (argument `out`) when `out` is shorter than the bins.
    ///
    /// # See also
    /// [`RunningHistogram::counts`]; reading: [Histogram](https://en.wikipedia.org/wiki/Histogram).
    pub fn density(&self, out: &mut [T]) -> Result<(), Error> {
        if out.len() < self.counts.len() {
            return Err(invalid("out", "is shorter than the number of bins"));
        }
        let n = self.count();
        need(n, 1)?;
        let nf = count_float::<T>(n)?;
        for ((o, w), &c) in out
            .iter_mut()
            .zip(self.edges.windows(2))
            .zip(self.counts.iter())
        {
            if let [a, b] = w {
                *o = count_float::<T>(c)? / (nf * (*b - *a));
            }
        }
        Ok(())
    }

    /// The two edges of the bin that holds the quantile `q` (the smallest value whose cumulative count reaches `q * count`). Use it to bound a percentile to one bin.
    /// # Errors
    /// `InvalidInput` (argument `q`) outside `[0, 1]`; `InvalidInput` (argument `data`) when no value was pushed; `NoValue` when the quantile is under the first edge or over the last edge (the bins cannot bound it).
    ///
    /// # See also
    /// [`RunningHistogram::density`]; reading: [Histogram](https://en.wikipedia.org/wiki/Histogram).
    pub fn quantile_bins(&self, q: T) -> Result<(T, T), Error> {
        if !(q >= T::ZERO && q <= T::ONE) {
            return Err(invalid("q", "must be in [0, 1]"));
        }
        let n = self.count();
        need(n, 1)?;
        let target = q * count_float::<T>(n)?;
        let reached =
            |cum: u64| -> Result<bool, Error> { Ok(cum > 0 && count_float::<T>(cum)? >= target) };
        let mut cum = self.below;
        if reached(cum)? {
            return Err(no_value("the quantile is under the first edge"));
        }
        for (w, &c) in self.edges.windows(2).zip(self.counts.iter()) {
            cum += c;
            if reached(cum)? {
                if let [a, b] = w {
                    return Ok((*a, *b));
                }
            }
        }
        Err(no_value("the quantile is over the last edge"))
    }

    /// Sets all counts to zero. Use it to start a new stream with the same edges.
    ///
    /// # See also
    /// [`RunningHistogram::new`]; reading: [Histogram](https://en.wikipedia.org/wiki/Histogram).
    pub fn reset(&mut self) {
        self.counts.fill(0);
        self.below = 0;
        self.above = 0;
    }
}

// ---------------------------------------------------------------------------------------------
// QuantileSketch: bins of constant relative width, memory from the caller.
// ---------------------------------------------------------------------------------------------

/// A quantile read from a [`QuantileSketch`], with the mark for the error bound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchQuantile<T> {
    /// The estimate. When `bound_holds` is false it is the nearest edge of the covered range (or 0 for no range).
    pub value: T,
    /// True when the value is within the relative error of the sketch of the exact quantile. False when the quantile lies in a value that the memory does not cover.
    pub bound_holds: bool,
}

/// A quantile sketch with bins of constant relative width, for positive, negative and zero values. Use it for percentiles of data that is too large for memory.
///
/// With relative error `a`, let `g = (1 + a) / (1 - a)` and `m` be the smallest absolute value
/// that the memory covers. Bin `k` holds absolute values in `(m g^(k-1), m g^k]` (bin 0 holds
/// `m`). The estimate of bin `k` is `2 m g^k / (g + 1)`, so for each value `x` of the bin
/// `|estimate - x| <= a |x|` (derivation: `docs/expansion/quantile-sketch-rs.md`). The caller
/// gives one slice of counts for the positive values and one for the negative values; both have
/// the same length. Absolute values under `m` or over `m g^(len-1)` are counted apart (four
/// counters) and a quantile that falls there is marked `bound_holds = false`. Zero has its own
/// counter. No random number is used and the counts are integers, so equal data in any order
/// gives equal states, and a merge of parts equals one pass.
///
/// # References
/// Masson, Rim and Lee (2019), `DDSketch`, PVLDB 12(12), 2195-2205, doi:10.14778/3352063.3352135.
/// The text was not read; the method here is derived in `docs/expansion/quantile-sketch-rs.md` and the paper is named only as the family of methods with bins of constant relative width.
#[derive(Debug)]
pub struct QuantileSketch<'a, T: Float> {
    alpha: T,
    gamma: T,
    log_gamma: T,
    min_abs: T,
    pos: &'a mut [u64],
    neg: &'a mut [u64],
    zeros: u64,
    pos_low: u64,
    pos_high: u64,
    neg_low: u64,
    neg_high: u64,
}

enum Place {
    Low,
    Bin(usize),
    High,
}

impl<'a, T: Float> QuantileSketch<'a, T> {
    /// Makes a sketch and clears the counts. Use it before the first value.
    /// `relative_error` is the largest relative error of a quantile (for example 0.01), `min_abs` the smallest absolute value that is covered, `pos` and `neg` the memory (equal length, at least 1).
    /// # Errors
    /// `InvalidInput` for a `relative_error` outside `(0, 1)`, a `min_abs` that is not finite and above 0, slices of different or zero length, or a covered range that is not finite.
    ///
    /// # See also
    /// [`QuantileSketch::push`]; reading: [Quantile](https://en.wikipedia.org/wiki/Quantile).
    pub fn new(
        relative_error: T,
        min_abs: T,
        pos: &'a mut [u64],
        neg: &'a mut [u64],
    ) -> Result<Self, Error> {
        if !(relative_error > T::ZERO && relative_error < T::ONE) {
            return Err(invalid("relative_error", "must be in (0, 1)"));
        }
        if !min_abs.is_finite() || min_abs <= T::ZERO {
            return Err(invalid("min_abs", "must be finite and above 0"));
        }
        if pos.is_empty() || pos.len() != neg.len() {
            return Err(invalid(
                "pos",
                "and neg must have the same length, at least 1",
            ));
        }
        let gamma = (T::ONE + relative_error) / (T::ONE - relative_error);
        let log_gamma = gamma.ln();
        if !gamma.is_finite() || !log_gamma.is_finite() || log_gamma <= T::ZERO {
            return Err(invalid(
                "relative_error",
                "is too small or too large for the type",
            ));
        }
        pos.fill(0);
        neg.fill(0);
        let sketch = Self {
            alpha: relative_error,
            gamma,
            log_gamma,
            min_abs,
            pos,
            neg,
            zeros: 0,
            pos_low: 0,
            pos_high: 0,
            neg_low: 0,
            neg_high: 0,
        };
        let top = sketch.bound(sketch.pos.len() - 1)?;
        if !top.is_finite() || top <= T::ZERO {
            return Err(invalid("pos", "covers a range that the type cannot hold"));
        }
        Ok(sketch)
    }

    /// Upper end of bin `k`: `m g^k`.
    fn bound(&self, k: usize) -> Result<T, Error> {
        let kf = count_of::<T>(k).ok_or_else(|| invalid("pos", "is too long for this type"))?;
        Ok(self.min_abs * (kf * self.log_gamma).exp())
    }

    fn locate(&self, a: T) -> Result<Place, Error> {
        if a < self.min_abs {
            return Ok(Place::Low);
        }
        let last = self.pos.len() - 1;
        if a > self.bound(last)? {
            return Ok(Place::High);
        }
        let (mut lo, mut hi) = (0, last);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if a <= self.bound(mid)? {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        Ok(Place::Bin(lo))
    }

    /// Adds one value. Use it for each value as it arrives.
    /// # Errors
    /// `InvalidInput` (argument `x`) for a NaN or infinite `x`.
    ///
    /// # See also
    /// [`QuantileSketch::quantile`]; reading: [Quantile](https://en.wikipedia.org/wiki/Quantile).
    pub fn push(&mut self, x: T) -> Result<(), Error> {
        finite("x", x)?;
        if x > T::ZERO {
            match self.locate(x)? {
                Place::Low => self.pos_low += 1,
                Place::High => self.pos_high += 1,
                Place::Bin(k) => {
                    if let Some(c) = self.pos.get_mut(k) {
                        *c += 1;
                    }
                }
            }
        } else if x < T::ZERO {
            match self.locate(-x)? {
                Place::Low => self.neg_low += 1,
                Place::High => self.neg_high += 1,
                Place::Bin(k) => {
                    if let Some(c) = self.neg.get_mut(k) {
                        *c += 1;
                    }
                }
            }
        } else {
            self.zeros += 1;
        }
        Ok(())
    }

    /// Adds every value of `xs`. Use it to add a block of values at once.
    /// # Errors
    /// `InvalidInput` when a value is not finite. All values are checked first, so the state is unchanged on an error.
    ///
    /// # See also
    /// [`QuantileSketch::push_slice_skipping`]; reading: [Quantile](https://en.wikipedia.org/wiki/Quantile).
    pub fn push_slice(&mut self, xs: &[T]) -> Result<(), Error> {
        for &x in xs {
            finite("x", x)?;
        }
        for &x in xs {
            self.push(x)?;
        }
        Ok(())
    }

    /// Adds the finite values of `xs` and skips the others. Use it for data that can hold NaN or infinite values.
    /// Returns how many values were skipped.
    /// # Errors
    /// None in practice; the result type matches the other skip forms.
    ///
    /// # See also
    /// [`QuantileSketch::push_slice`]; reading: [Quantile](https://en.wikipedia.org/wiki/Quantile).
    pub fn push_slice_skipping(&mut self, xs: &[T]) -> Result<usize, Error> {
        let good = finite_count(xs);
        for &x in xs.iter().filter(|x| x.is_finite()) {
            self.push(x)?;
        }
        Ok(xs.len() - good)
    }

    /// Joins another sketch into this one. Use it to join two parts that were collected apart. The result equals one pass over all data.
    /// # Errors
    /// `InvalidInput` (argument `other`) unless the relative error, the smallest absolute value and the length are equal; `InvalidInput` (argument `data`) when a count overflows.
    ///
    /// # See also
    /// [`QuantileSketch::new`]; reading: [Quantile](https://en.wikipedia.org/wiki/Quantile).
    pub fn merge(&mut self, other: &QuantileSketch<'_, T>) -> Result<(), Error> {
        let same = self.alpha.total_cmp(&other.alpha).is_eq()
            && self.min_abs.total_cmp(&other.min_abs).is_eq()
            && self.pos.len() == other.pos.len();
        if !same {
            return Err(invalid(
                "other",
                "must have the same error, range and length",
            ));
        }
        let over = || invalid("data", "has too many values for this type");
        self.count().checked_add(other.count()).ok_or_else(over)?;
        for (a, b) in self.pos.iter_mut().zip(other.pos.iter()) {
            *a = a.checked_add(*b).ok_or_else(over)?;
        }
        for (a, b) in self.neg.iter_mut().zip(other.neg.iter()) {
            *a = a.checked_add(*b).ok_or_else(over)?;
        }
        self.zeros += other.zeros;
        self.pos_low += other.pos_low;
        self.pos_high += other.pos_high;
        self.neg_low += other.neg_low;
        self.neg_high += other.neg_high;
        Ok(())
    }

    /// The number of values pushed. Use it to read the total.
    ///
    /// # See also
    /// [`QuantileSketch::quantile`]; reading: [Quantile](https://en.wikipedia.org/wiki/Quantile).
    #[must_use]
    pub fn count(&self) -> u64 {
        self.zeros
            + self.pos_low
            + self.pos_high
            + self.neg_low
            + self.neg_high
            + self.pos.iter().sum::<u64>()
            + self.neg.iter().sum::<u64>()
    }

    /// The stated largest relative error of a quantile whose `bound_holds` is true. Use it to read the bound.
    ///
    /// # See also
    /// [`QuantileSketch::quantile`]; reading: [Quantile](https://en.wikipedia.org/wiki/Quantile).
    #[must_use]
    pub fn relative_error(&self) -> T {
        self.alpha
    }

    /// The range of absolute values that the memory covers, as `(smallest, largest)`. Use it to choose the memory.
    /// # Errors
    /// `InvalidInput` when the length of the memory is not exact in the type.
    ///
    /// # See also
    /// [`QuantileSketch::new`]; reading: [Quantile](https://en.wikipedia.org/wiki/Quantile).
    pub fn covered_range(&self) -> Result<(T, T), Error> {
        Ok((self.min_abs, self.bound(self.pos.len() - 1)?))
    }

    /// The number of nonzero values whose absolute value is outside the covered range. Use it to see whether the bound can fail.
    ///
    /// # See also
    /// [`QuantileSketch::covered_range`]; reading: [Quantile](https://en.wikipedia.org/wiki/Quantile).
    #[must_use]
    pub fn outside_count(&self) -> u64 {
        self.pos_low + self.pos_high + self.neg_low + self.neg_high
    }

    /// The quantile `q`: the smallest value whose cumulative count reaches `q * count` (the first order statistic for `q = 0`). Use it for a percentile of data that was never stored.
    /// When the quantile lies in a value outside the covered range the result has `bound_holds = false`; otherwise the value is within the relative error of the exact quantile.
    /// # Errors
    /// `InvalidInput` (argument `q`) outside `[0, 1]`; `InvalidInput` (argument `data`) when no value was pushed or the count is not exact in the type.
    ///
    /// # See also
    /// [`QuantileSketch::relative_error`]; reading: [Quantile](https://en.wikipedia.org/wiki/Quantile).
    ///
    /// # References
    ///
    /// Method: `docs/methods/quantile.md#quantile`.
    /// - Hyndman, R. J. (1996), Sample Quantiles in Statistical Packages; locator: missing; not read.
    pub fn quantile(&self, q: T) -> Result<SketchQuantile<T>, Error> {
        if !(q >= T::ZERO && q <= T::ONE) {
            return Err(invalid("q", "must be in [0, 1]"));
        }
        let n = self.count();
        need(n, 1)?;
        let target = q * count_float::<T>(n)?;
        let (lo, hi) = self.covered_range()?;
        let mut cum = 0u64;
        let mut reached = |c: u64| -> Result<bool, Error> {
            cum += c;
            Ok(cum > 0 && count_float::<T>(cum)? >= target)
        };
        let out = |value: T, bound_holds: bool| Ok(SketchQuantile { value, bound_holds });
        if reached(self.neg_high)? {
            return out(-hi, false);
        }
        for (k, &c) in self.neg.iter().enumerate().rev() {
            if reached(c)? {
                return out(-self.estimate(k)?, true);
            }
        }
        if reached(self.neg_low)? {
            return out(-lo, false);
        }
        if reached(self.zeros)? {
            return out(T::ZERO, true);
        }
        if reached(self.pos_low)? {
            return out(lo, false);
        }
        for (k, &c) in self.pos.iter().enumerate() {
            if reached(c)? {
                return out(self.estimate(k)?, true);
            }
        }
        out(hi, false)
    }

    fn estimate(&self, k: usize) -> Result<T, Error> {
        Ok(T::TWO * self.bound(k)? / (self.gamma + T::ONE))
    }

    /// Sets all counts to zero. Use it to start a new stream with the same memory.
    ///
    /// # See also
    /// [`QuantileSketch::new`]; reading: [Quantile](https://en.wikipedia.org/wiki/Quantile).
    pub fn reset(&mut self) {
        self.pos.fill(0);
        self.neg.fill(0);
        self.zeros = 0;
        self.pos_low = 0;
        self.pos_high = 0;
        self.neg_low = 0;
        self.neg_high = 0;
    }
}

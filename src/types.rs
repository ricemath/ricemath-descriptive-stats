//! The shared option types and the result type of the tests.
//!
//! Design point C5 (`PLAN.md`). Each option is an enum, so a call states its choice by name.

/// The sample quantile definitions 1 to 9 of Hyndman and Fan (1996).
///
/// With `n` sorted values `x(1) <= ... <= x(n)`, `h = n p + m`, `j = floor(h)`, `g = h - j`,
/// the quantile is `(1 - gamma) x(j) + gamma x(j + 1)`, with `x(0) = x(1)` and
/// `x(n + 1) = x(n)`. The numpy name of each type is in brackets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum QuantileType {
    /// Type 1, the inverse of the empirical distribution function: `m = 0`, `gamma = 0` when
    /// `g = 0`, else 1 (`inverted_cdf`).
    Type1,
    /// Type 2, as type 1 with the average at a jump: `m = 0`, `gamma = 1/2` when `g = 0`,
    /// else 1 (`averaged_inverted_cdf`).
    Type2,
    /// Type 3, the nearest order statistic with ties to the even one: `m = -1/2`,
    /// `gamma = 0` when `g = 0` and `j` is even, else 1 (`closest_observation`).
    Type3,
    /// Type 4, linear interpolation of the empirical distribution function: `m = 0`,
    /// `gamma = g` (`interpolated_inverted_cdf`).
    Type4,
    /// Type 5, `m = 1/2`, `gamma = g` (`hazen`).
    Type5,
    /// Type 6, `m = p`, `gamma = g` (`weibull`).
    Type6,
    /// Type 7, `m = 1 - p`, `gamma = g`; the default of numpy and of many spreadsheets
    /// (`linear`).
    Type7,
    /// Type 8, `m = (p + 1) / 3`, `gamma = g`; approximately median-unbiased
    /// (`median_unbiased`).
    Type8,
    /// Type 9, `m = p / 4 + 3/8`, `gamma = g`; approximately unbiased for normal data
    /// (`normal_unbiased`).
    Type9,
}

impl QuantileType {
    /// Converts a quantile rule number to its named option. Use it when a rule comes from numerical input.
    /// The type with the number `n` of Hyndman and Fan (1 to 9), or `None`.
    ///
    /// ```
    /// use ricemath_descriptive_stats::QuantileType;
    /// assert_eq!(QuantileType::from_number(7), Some(QuantileType::Type7));
    /// assert_eq!(QuantileType::from_number(10), None);
    /// ```
    ///
    /// # See also
    /// [`Self::number()`]; reading: [Quantile](https://en.wikipedia.org/wiki/Quantile).
    ///
    #[must_use]
    pub const fn from_number(n: u32) -> Option<Self> {
        match n {
            1 => Some(Self::Type1),
            2 => Some(Self::Type2),
            3 => Some(Self::Type3),
            4 => Some(Self::Type4),
            5 => Some(Self::Type5),
            6 => Some(Self::Type6),
            7 => Some(Self::Type7),
            8 => Some(Self::Type8),
            9 => Some(Self::Type9),
            _ => None,
        }
    }

    /// Returns the number identifying a quantile rule. Use it to report the chosen rule.
    /// The number of the type (1 to 9).
    ///
    /// # See also
    /// [`Self::from_number()`]; reading: [Quantile](https://en.wikipedia.org/wiki/Quantile).
    ///
    #[must_use]
    pub const fn number(self) -> u32 {
        match self {
            Self::Type1 => 1,
            Self::Type2 => 2,
            Self::Type3 => 3,
            Self::Type4 => 4,
            Self::Type5 => 5,
            Self::Type6 => 6,
            Self::Type7 => 7,
            Self::Type8 => 8,
            Self::Type9 => 9,
        }
    }
}

/// The estimator of a moment: biased (divide by `n`) or bias-corrected.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bias {
    /// The plug-in estimator: central moments divided by `n` (scipy `bias=True`).
    Biased,
    /// The bias-corrected estimator: the variance divided by `n - 1`, the adjusted skewness
    /// `G1` and excess kurtosis `G2` (scipy `bias=False`).
    Corrected,
}

/// The rank that tied values get.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TieMethod {
    /// The average of the ranks of the tie group.
    Average,
    /// The lowest rank of the tie group.
    Min,
    /// The highest rank of the tie group.
    Max,
    /// Consecutive ranks for the distinct values (1, 2, 3, ...).
    Dense,
    /// Distinct ranks in the order of the input positions.
    Ordinal,
}

/// The alternative hypothesis of a test.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Alternative {
    /// The two sides: a shift (or odds ratio) different from the null value.
    TwoSided,
    /// The first sample is stochastically smaller (the differences have a negative location;
    /// the odds ratio is below 1): small statistics give small p-values.
    Less,
    /// The first sample is stochastically larger (positive location; odds ratio above 1):
    /// large statistics give small p-values.
    Greater,
}

/// How a rank test computes its p-value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Method {
    /// The exact null distribution (no ties permitted; the counts must be exact in the type).
    Exact,
    /// The normal approximation with the tie correction of the variance.
    Asymptotic,
}

/// How the Wilcoxon signed-rank test treats zero differences.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ZeroMethod {
    /// Drop the zeros before the ranking.
    Wilcox,
    /// Rank with the zeros, then drop the ranks of the zeros.
    Pratt,
    /// Rank with the zeros and give half of the rank of each zero to each sign.
    Zsplit,
}

/// The result of a test: the statistic and the p-value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TestResult<T> {
    /// The test statistic (the spec of each test names it).
    pub statistic: T,
    /// The p-value, in `[0, 1]`.
    pub p_value: T,
}

#[cfg(test)]
mod tests {
    use super::QuantileType;

    #[test]
    fn quantile_type_numbers_round_trip() {
        for n in 1..=9 {
            let t = QuantileType::from_number(n);
            assert_eq!(t.map(QuantileType::number), Some(n));
        }
        assert_eq!(QuantileType::from_number(0), None);
    }
}

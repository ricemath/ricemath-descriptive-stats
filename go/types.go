package stats

import "strconv"

// TestResult contains a statistic (units depend on the test) and a unitless
// probability in [0,1]. It is a value container and performs no error checks.
type TestResult[T Float] struct {
	Statistic T // Statistic is the test's statistic, as defined by that test.
	PValue    T // PValue is the unitless p-value in [0,1].
}

// QuantileType selects h=n*p+m, j=floor(h), g=h-j and
// Q=(1-gamma)*x(j)+gamma*x(j+1), clamping indices to [1,n].
// Q has the data unit. The option itself raises no errors.
type QuantileType int

const (
	// QuantileTypeType1 uses m=0; gamma=0 at g=0, otherwise 1.
	QuantileTypeType1 QuantileType = iota + 1
	// QuantileTypeType2 uses m=0; gamma=1/2 at g=0, otherwise 1.
	QuantileTypeType2
	// QuantileTypeType3 uses m=-1/2; gamma=0 at g=0 and even j, otherwise 1.
	QuantileTypeType3
	// QuantileTypeType4 uses m=0 and gamma=g.
	QuantileTypeType4
	// QuantileTypeType5 uses m=1/2 and gamma=g.
	QuantileTypeType5
	// QuantileTypeType6 uses m=p and gamma=g.
	QuantileTypeType6
	// QuantileTypeType7 uses m=1-p and gamma=g.
	QuantileTypeType7
	// QuantileTypeType8 uses m=(p+1)/3 and gamma=g.
	QuantileTypeType8
	// QuantileTypeType9 uses m=p/4+3/8 and gamma=g.
	QuantileTypeType9
)

// QuantileTypeFromNumber returns the unitless type number 1..9, or false.
func QuantileTypeFromNumber(n uint32) (QuantileType, bool) {
	if n < 1 || n > 9 {
		return 0, false
	}
	return QuantileType(n), true
}

// Number returns the unitless type number; invalid Go enum values return 0.
func (q QuantileType) Number() uint32 {
	if q < QuantileTypeType1 || q > QuantileTypeType9 {
		return 0
	}
	return uint32(q)
}

// String returns the option name, or its integer for an invalid value; no errors.
func (q QuantileType) String() string {
	if q.Number() == 0 {
		return strconv.Itoa(int(q))
	}
	return "Type" + strconv.Itoa(int(q))
}

// Bias selects moment normalization; units follow the moment. No errors here.
type Bias int

const (
	// BiasBiased divides central moment sums by n.
	BiasBiased Bias = iota
	// BiasCorrected uses variance divisor n-1 and adjusted skewness G1/kurtosis G2.
	BiasCorrected
)

// String returns the option name or invalid integer, without errors.
func (b Bias) String() string { return optionName(int(b), []string{"Biased", "Corrected"}) }

// TieMethod selects unitless tied ranks; the option performs no validation.
type TieMethod int

const (
	// TieMethodAverage uses the mean of the tie group's ranks.
	TieMethodAverage TieMethod = iota
	// TieMethodMin uses the tie group's lowest rank.
	TieMethodMin
	// TieMethodMax uses the tie group's highest rank.
	TieMethodMax
	// TieMethodDense uses consecutive ranks for distinct values.
	TieMethodDense
	// TieMethodOrdinal uses distinct ranks in input order.
	TieMethodOrdinal
)

// String returns the option name or invalid integer, without errors.
func (m TieMethod) String() string {
	return optionName(int(m), []string{"Average", "Min", "Max", "Dense", "Ordinal"})
}

// Alternative selects the unitless alternative hypothesis; no errors here.
type Alternative int

const (
	// AlternativeTwoSided tests a shift or odds ratio different from the null.
	AlternativeTwoSided Alternative = iota
	// AlternativeLess tests a negative shift or odds ratio below 1.
	AlternativeLess
	// AlternativeGreater tests a positive shift or odds ratio above 1.
	AlternativeGreater
)

// String returns the option name or invalid integer, without errors.
func (a Alternative) String() string {
	return optionName(int(a), []string{"TwoSided", "Less", "Greater"})
}

// Method selects computation of unitless p-values; no validation occurs here.
type Method int

const (
	// MethodExact uses the exact null distribution; tests reject ties/inexact counts.
	MethodExact Method = iota
	// MethodAsymptotic uses a normal approximation with tie-corrected variance.
	MethodAsymptotic
)

// String returns the option name or invalid integer, without errors.
func (m Method) String() string { return optionName(int(m), []string{"Exact", "Asymptotic"}) }

// ZeroMethod selects zero handling for unitless Wilcoxon ranks; no errors here.
type ZeroMethod int

const (
	// ZeroMethodWilcox drops zeros before ranking.
	ZeroMethodWilcox ZeroMethod = iota
	// ZeroMethodPratt ranks with zeros, then drops their ranks.
	ZeroMethodPratt
	// ZeroMethodZsplit gives half of each zero's rank to each sign.
	ZeroMethodZsplit
)

// String returns the option name or invalid integer, without errors.
func (m ZeroMethod) String() string { return optionName(int(m), []string{"Wilcox", "Pratt", "Zsplit"}) }

func optionName(n int, names []string) string {
	if n < 0 || n >= len(names) {
		return strconv.Itoa(n)
	}
	return names[n]
}

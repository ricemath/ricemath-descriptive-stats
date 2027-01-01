package stats

import "errors"

// SampleSummary describes a sample. Variance has squared data units; count and
// shape have no unit. Nil Skewness or Kurtosis means the shape is undefined.
type SampleSummary[T Float] struct {
	Count                                               int
	Mean, Variance, StdDev, StdError, MeanLow, MeanHigh T
	Smallest, Q1, Median, Q3, Largest, IQR              T
	Skewness, Kurtosis                                  *T
}

// GroupComparison compares independent groups with Welch's test. Effect sizes
// and their approximate normal intervals have no unit; differences use data units.
type GroupComparison[T Float] struct {
	CountX, CountY                                              int
	MeanX, MeanY, Difference, T, DF, PTwoSided                  T
	DifferenceLow, DifferenceHigh, CohenD, HedgesG, GLow, GHigh T
}

// PairedComparison describes after minus before. EffectDz and its approximate
// normal interval have no unit; differences and SD use data units.
type PairedComparison[T Float] struct {
	Count                                                  int
	MeanDifference, SDDifference, T, DF, PTwoSided         T
	DifferenceLow, DifferenceHigh, EffectDz, DzLow, DzHigh T
}

// DescribeSample returns moments, type-7 quartiles and a t interval of the mean.
// It needs two finite values, 0 < confidence < 1 and work of at least len(data).
// Only work is sorted. Undefined shape fields are nil; constant data has a point interval.
func DescribeSample[T Float](data []T, confidence T, work []T) (SampleSummary[T], error) {
	var s SampleSummary[T]
	if _, err := checkData("data", data, 2); err != nil {
		return s, err
	}
	if err := tCheckConfidence(confidence); err != nil {
		return s, err
	}
	if len(work) < len(data) {
		return s, invalid("work", "is too short")
	}
	work = work[:len(data)]
	copy(work, data)
	if err := SortValues(work); err != nil {
		return s, err
	}
	v, err := Variance(data, BiasCorrected)
	if err != nil {
		return s, err
	}
	m, err := Mean(data)
	if err != nil {
		return s, err
	}
	s.Count, s.Mean, s.Variance, s.StdDev = len(data), m, v, sqrt(v)
	s.MeanLow, s.MeanHigh = m, m
	if v > 0 {
		r, err := TTestOneSample(data, 0, confidence)
		if err != nil {
			return SampleSummary[T]{}, err
		}
		s.Mean, s.StdError, s.MeanLow, s.MeanHigh = r.Estimate, r.StandardError, r.CILow, r.CIHigh
	}
	for _, q := range []struct {
		p   T
		out *T
	}{
		{0, &s.Smallest}, {0.25, &s.Q1}, {0.5, &s.Median}, {0.75, &s.Q3}, {1, &s.Largest},
	} {
		value, err := QuantileSorted(work, q.p, QuantileTypeType7)
		if err != nil {
			return SampleSummary[T]{}, err
		}
		*q.out = value
	}
	s.IQR = s.Q3 - s.Q1
	if len(data) >= 3 {
		s.Skewness, err = summaryShape(Skewness(data, BiasCorrected))
		if err != nil {
			return SampleSummary[T]{}, err
		}
	}
	if len(data) >= 4 {
		s.Kurtosis, err = summaryShape(Kurtosis(data, BiasCorrected))
		if err != nil {
			return SampleSummary[T]{}, err
		}
	}
	return s, nil
}

// summaryShape represents undefined shape by a nil field, preserving other errors.
func summaryShape[T Float](value T, err error) (*T, error) {
	if errors.Is(err, ErrNoValue) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	return &value, nil
}

// CompareTwoGroups returns Welch's test, the difference interval, d and g.
// Each group needs two finite values and 0 < confidence < 1. Both constant
// groups give NoValue. The g interval is approximate, especially below 20 values.
func CompareTwoGroups[T Float](x, y []T, confidence T) (GroupComparison[T], error) {
	var c GroupComparison[T]
	n1, err := checkData("x", x, 2)
	if err != nil {
		return c, err
	}
	n2, err := checkData("y", y, 2)
	if err != nil {
		return c, err
	}
	if err := tCheckConfidence(confidence); err != nil {
		return c, err
	}
	r, err := TTestTwoSample(x, y, VariancesWelch, confidence)
	if err != nil {
		return c, err
	}
	d, err := CohenD(x, y)
	if err != nil {
		return c, err
	}
	g, err := HedgesG(x, y)
	if err != nil {
		return c, err
	}
	mx, err := Mean(x)
	if err != nil {
		return c, err
	}
	my, err := Mean(y)
	if err != nil {
		return c, err
	}
	total := n1 + n2
	s2 := T(total/T(n1*n2)) + T(T(g*g)/T(2*total))
	hw := normalQuantile(confidence) * sqrt(s2)
	return GroupComparison[T]{
		CountX: len(x), CountY: len(y), MeanX: mx, MeanY: my,
		Difference: r.Estimate, T: r.Statistic, DF: r.DF, PTwoSided: r.PTwoSided,
		DifferenceLow: r.CILow, DifferenceHigh: r.CIHigh, CohenD: d, HedgesG: g,
		GLow: g - hw, GHigh: g + hw,
	}, nil
}

// ComparePaired returns the t test of after minus before, its interval and dz.
// Slices need equal lengths and two finite values, with 0 < confidence < 1.
// Constant differences give NoValue. The dz interval is a large-sample approximation.
func ComparePaired[T Float](before, after []T, confidence T) (PairedComparison[T], error) {
	var c PairedComparison[T]
	n, err := checkData("before", before, 2)
	if err != nil {
		return c, err
	}
	if _, err := checkData("after", after, 2); err != nil {
		return c, err
	}
	if len(before) != len(after) {
		return c, invalid("after", "must have the length of before")
	}
	if err := tCheckConfidence(confidence); err != nil {
		return c, err
	}
	r, err := TTestPaired(after, before, confidence)
	if err != nil {
		return c, err
	}
	sd := r.StandardError * sqrt(n)
	if isNaN(sd) || sd <= 0 {
		return c, noValue("the standard deviation of the differences is zero")
	}
	dz := r.Estimate / sd
	s2 := T(1/n) + T(T(dz*dz)/T(2*n))
	hw := normalQuantile(confidence) * sqrt(s2)
	return PairedComparison[T]{
		Count: len(before), MeanDifference: r.Estimate, SDDifference: sd,
		T: r.Statistic, DF: r.DF, PTwoSided: r.PTwoSided,
		DifferenceLow: r.CILow, DifferenceHigh: r.CIHigh,
		EffectDz: dz, DzLow: dz - hw, DzHigh: dz + hw,
	}, nil
}

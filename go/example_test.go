package stats_test

import (
	"errors"
	"fmt"
	"math"

	stats "ricemath.com/descriptive-stats"
)

// ExamplePearsonTest uses the first Pearson pair in values.tsv;
// that fixture file has no pearson_test row. The alternative is two-sided.
func ExamplePearsonTest() {
	// docs:start
	x := []float64{
		-0.39530128240585327, 0.26391488313674927, 0.6071282625198364, -0.9721598029136658, 0.7676642537117004, 0.2550581097602844,
		0.7829798460006714, 0.27241823077201843, 1.1620081663131714, -0.937756359577179, 1.776099681854248, 1.2023898363113403,
		-0.5999578237533569, 0.660166323184967, 0.44476738572120667, -1.7457635402679443, 0.5952162742614746, -0.5853990912437439,
		-0.250013530254364, -0.6023864150047302, -0.42808401584625244, 0.0717347040772438, 0.09671912342309952, -1.5591518878936768,
		-0.2687060236930847, -1.344811201095581, -1.2707778215408325, -0.3469536006450653, 0.85530024766922, 0.6308565139770508,
	}
	y := []float64{
		0.49013540148735046, 0.7594662308692932, 0.34384626150131226, -0.06129136681556702, -0.06016438826918602, -1.3105590343475342,
		1.812596321105957, 0.5447421073913574, -0.9558735489845276, -1.4098023176193237, 0.5700021386146545, 0.9946807622909546,
		0.7015629410743713, 0.6422221064567566, -0.07952376455068588, -0.6735675930976868, 0.17939326167106628, -0.2049458771944046,
		-0.6829856634140015, -1.3268793821334839, 0.7696764469146729, -0.21291859447956085, 0.15266327559947968, -1.4161341190338135,
		-0.5971211194992065, -1.089847207069397, -0.2360946536064148, 0.7666617035865784, 0.9473245143890381, -0.06459420919418335,
	}
	result, err := stats.PearsonTest(x, y, stats.AlternativeTwoSided)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("r=%.10g p=%.10g\n", result.Statistic, result.PValue)
	// docs:end

	// Output:
	// r=0.5002030369 p=0.004879784849
}

func ExampleFisherExact() {
	table := [2][2]uint64{{1, 9}, {11, 3}}
	result, err := stats.FisherExact[float64](table, stats.AlternativeTwoSided)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("odds=%.10g p=%.10g\n", result.Statistic, result.PValue)
	// Output:
	// odds=0.0303030303 p=0.002759456185
}

func ExampleMean() {
	value, err := stats.Mean([]float64{3.5})
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("mean=%.10g\n", value)
	// Output:
	// mean=3.5
}

func ExampleTrimmedMean() {
	value, err := stats.TrimmedMean([]float64{3.5}, 0.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("trimmed mean=%.10g\n", value)
	// Output:
	// trimmed mean=3.5
}

// ExampleLinearFit fits a line to eight points. The docs2 markers are the text of docs/go.md.
func ExampleLinearFit() {
	// docs2:start
	x := []float64{1, 2, 3, 4, 5, 6, 7, 8}
	y := []float64{1.4375, 4.6875, 6.5625, 9.6875, 12.625, 16.125, 16.5, 20.1875}
	fit, err := stats.LinearFit(x, y)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("slope=%.8g intercept=%.8g p=%.4g\n", fit.Slope, fit.Intercept, fit.PSlope)
	_, err = stats.LinearFit(x[:2], y[:2])
	fmt.Printf("two points: %v\n", err)
	// docs2:end

	// Output:
	// slope=2.6421131 intercept=-0.91294643 p=3.502e-07
	// two points: invalid input x: has too few values
}

func Example_errors() {
	// docs:start
	err := stats.SortValues([]float64{1.0, math.NaN(), 2.0})
	fmt.Printf("invalid input: %t\n", errors.Is(err, stats.ErrInvalidInput))
	var invalid *stats.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("argument: %s\nreason: %s\n", invalid.Name, invalid.Reason)
	}
	fmt.Printf("error: %v\n", err)
	// docs:end

	// Output:
	// invalid input: true
	// argument: data
	// reason: every value must be finite (no NaN, no infinity)
	// error: invalid input data: every value must be finite (no NaN, no infinity)
}

func ExampleKaplanMeier() {
	values := []float64{1, 2, 2, 3, 4}
	detected := []bool{true, true, false, true, false}
	ys, cdf, variance := make([]float64, 5), make([]float64, 5), make([]float64, 5)
	r, err := stats.KaplanMeier(values, detected, stats.CensoringRight, make([]int, 5), ys, cdf, variance)
	fmt.Printf("%d %.3f %v\n", r.Steps, cdf[1], err)
	// Output: 3 0.400 <nil>
}

func ExampleLogrankTest() {
	x, y := []float64{1, 2, 3}, []float64{4, 5, 6}
	d := []bool{true, true, true}
	r, err := stats.LogrankTest(x, d, y, d, stats.CensoringRight, stats.CensoredWeightLogrank, stats.AlternativeTwoSided, make([]int, 6))
	fmt.Printf("%.4f %.4f %v\n", r.Statistic, r.PValue, err)
	// Output: -2.2476 0.0246 <nil>
}

func ExampleGeneralizedKendall() {
	d := []bool{true, true, true, true}
	r, err := stats.GeneralizedKendall([]float64{1, 2, 3, 4}, d, stats.CensoringRight, []float64{1, 3, 2, 4}, d, stats.CensoringRight, stats.AlternativeTwoSided)
	fmt.Printf("%.4f %v\n", r.Tau, err)
	// Output: 0.6667 <nil>
}

func ExampleKSTwoSample() {
	r, err := stats.KSTwoSample([]float64{1, 2}, []float64{3, 4}, stats.MethodAsymptotic, make([]float64, 4))
	fmt.Printf("%.4f %.4f %v\n", r.Statistic, r.PValue, err)
	// Output: 1.0000 0.2700 <nil>
}

func ExampleAndersonDarlingKSample() {
	data := []float64{1, 2, 3, 4, 5, 6, 7, 8, 2.5, 6.5}
	r, err := stats.AndersonDarlingKSample(data, []int{5, 5}, make([]float64, 20))
	fmt.Printf("%.4f %.4f %v\n", r.Statistic, r.PValue, err)
	// Output: 2.3917 0.0408 <nil>
}

func ExampleRunningMoments() {
	m := stats.NewRunningMoments[float64]()
	for _, x := range []float64{1, 2, 4} {
		if err := m.Push(x); err != nil {
			panic(err)
		}
	}
	mean, err1 := m.Mean()
	if err1 != nil {
		panic(err1)
	}
	v, err := m.Variance()
	fmt.Printf("%d %.4f %.4f %v\n", m.Count(), mean, v, err)
	// Output: 3 2.3333 2.3333 <nil>
}

func ExampleQuantileSketch() {
	data := make([]float64, 100)
	for i := range data {
		data[i] = float64(i + 1)
	}
	whole, err1 := stats.NewQuantileSketch[float64](0.01, 1, 512)
	if err1 != nil {
		panic(err1)
	}
	left, err2 := stats.NewQuantileSketch[float64](0.01, 1, 512)
	if err2 != nil {
		panic(err2)
	}
	right, err3 := stats.NewQuantileSketch[float64](0.01, 1, 512)
	if err3 != nil {
		panic(err3)
	}
	if err := whole.PushSlice(data); err != nil {
		panic(err)
	}
	if err := left.PushSlice(data[:40]); err != nil {
		panic(err)
	}
	if err := right.PushSlice(data[40:]); err != nil {
		panic(err)
	}
	if err := left.Merge(right); err != nil {
		panic(err)
	}
	a, err4 := whole.Quantile(0.5)
	if err4 != nil {
		panic(err4)
	}
	b, err5 := left.Quantile(0.5)
	if err5 != nil {
		panic(err5)
	}
	fmt.Println(left.Count(), a.BoundHolds, a == b)
	// Output: 100 true true
}

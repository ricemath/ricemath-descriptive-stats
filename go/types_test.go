package stats

import (
	"errors"
	"fmt"
	"math"
	"testing"

	"github.com/ricemath/ricemath-stats-rust/go/internal/fixture"
)

func TestQuantileTypeNumbersRoundTrip(t *testing.T) {
	for n := uint32(1); n <= 9; n++ {
		q, ok := QuantileTypeFromNumber(n)
		if !ok || q.Number() != n || q.String() != fmt.Sprintf("Type%d", n) {
			t.Fatalf("round trip %d: %v %v", n, q, ok)
		}
	}
	for _, n := range []uint32{0, 10, math.MaxUint32} {
		if _, ok := QuantileTypeFromNumber(n); ok {
			t.Fatalf("accepted %d", n)
		}
	}
}

func TestAlternativeBiasMethodTieMethodZeroMethod(t *testing.T) {
	for _, group := range [][]fmt.Stringer{
		{BiasBiased, BiasCorrected},
		{TieMethodAverage, TieMethodMin, TieMethodMax, TieMethodDense, TieMethodOrdinal},
		{AlternativeTwoSided, AlternativeLess, AlternativeGreater},
		{MethodExact, MethodAsymptotic},
		{ZeroMethodWilcox, ZeroMethodPratt, ZeroMethodZsplit},
	} {
		for _, option := range group {
			if option.String() == "" {
				t.Fatalf("empty option: %T", option)
			}
		}
	}
	if BiasCorrected.String() != "Corrected" || TieMethodAverage.String() != "Average" || AlternativeTwoSided.String() != "TwoSided" || MethodExact.String() != "Exact" || ZeroMethodZsplit.String() != "Zsplit" {
		t.Fatal("incorrect option names")
	}
}

func TestTestResultFloatHelpers(t *testing.T) {
	testFloatHelpers[float32](t)
	testFloatHelpers[float64](t)
	type named32 float32
	if !is32[named32]() || is32[float64]() {
		t.Fatal("precision detection")
	}
	if totalCmp(math.Float32frombits(0x7f800002), math.Float32frombits(0x7fc00001)) >= 0 || toF64(float32(0.5)) != 0.5 {
		t.Fatal("NaN payload order or widening")
	}
}

func testFloatHelpers[T Float](t *testing.T) {
	t.Helper()
	r := TestResult[T]{Statistic: sqrt(T(4)), PValue: erfc(T(0))}
	if r.Statistic != 2 || r.PValue != 1 || exp(T(0)) != 1 || ln(T(1)) != 0 || lnGamma(T(1)) != 0 || floor(T(-0.5)) != -1 || abs(T(-2.5)) != 2.5 {
		t.Fatal("float wrappers")
	}
	if lnGamma(T(3)) != ln(T(2)) {
		t.Fatal("log gamma")
	}
	if lo := mul_add(T(0.1), T(10), T(-1)); lo <= 0 || lo >= epsilon[T]() {
		t.Fatal("FMA rounded product early")
	}
	negzero, nan := T(math.Copysign(0, -1)), T(math.NaN())
	if math.Signbit(float64(abs(negzero))) || !math.Signbit(float64(fmin(T(0), negzero))) || math.Signbit(float64(fmax(negzero, T(0)))) {
		t.Fatal("signed zero")
	}
	if fmin(nan, T(2)) != 2 || fmax(nan, T(2)) != 2 || !isNaN(fmin(T(2), nan)) || !isNaN(fmax(T(2), nan)) || isFinite(nan) || isFinite(T(math.Inf(-1))) {
		t.Fatal("NaN or infinity rule")
	}
	if totalCmp(negzero, T(0)) >= 0 || totalCmp(T(1), T(1)) != 0 || totalCmp(T(2), T(1)) <= 0 {
		t.Fatal("total order")
	}
}

func TestTestResultInputChecks(t *testing.T) {
	assertInvalid := func(err error, name, reason string) {
		t.Helper()
		var got *InvalidInputError
		if !errors.Is(err, ErrInvalidInput) || !errors.As(err, &got) || got.Name != name || got.Reason != reason {
			t.Fatalf("wrong error: %v", err)
		}
	}
	nan := math.NaN()
	_, err := checkData("x", []float64{nan}, 2)
	assertInvalid(err, "x", "has too few values")
	_, err = checkData("weights", []float64{nan}, 1)
	assertInvalid(err, "weights", "every value must be finite (no NaN, no infinity)")
	if n, err := checkData("data", []float32{1, 2, 3}, 3); err != nil || n != 3 {
		t.Fatal(n, err)
	}
	assertInvalid(checkLen("scratch", 3, 4), "scratch", "is too short")
	assertInvalid(checkSorted("data", []float64{1, 3, 2}), "data", "must be sorted ascending")
	if checkLen("out", 4, 4) != nil || checkSorted("data", []float64{1, 1, 3}) != nil || checkSorted[float64]("data", nil) != nil {
		t.Fatal("valid buffer or sorted data")
	}
	for _, p := range []float64{-0.1, 1.5, nan, math.Inf(1)} {
		assertInvalid(checkProbability("p", p), "p", "must be finite, at least 0 and at most 1")
	}
	for _, p := range []float64{-0.0001, 0.5, nan, math.Inf(-1)} {
		assertInvalid(checkProportion("proportion", p), "proportion", "must be finite, at least 0 and below 1/2")
	}
	if checkProbability("p", float32(1)) != nil || checkProbability("p", 0.0) != nil || checkProportion("proportion", float32(0.499)) != nil || checkProportion("proportion", 0.0) != nil {
		t.Fatal("valid scalar")
	}
}

func TestTestResultFixtureConversions(t *testing.T) {
	for _, name := range []string{"values.tsv", "values_f32.tsv"} {
		table, err := fixture.Read("../tests/fixtures/" + name)
		if err != nil {
			t.Fatal(err)
		}
		checked := 0
		for _, row := range table.Rows {
			v, ok, err := fixture.Float(row[table.Col("o")])
			if err != nil {
				t.Fatal(err)
			}
			if !ok || !isFinite(v) {
				continue
			}
			got, eps := fromF64[float64](v), epsilon[float64]()
			if name == "values_f32.tsv" {
				got, eps = float64(fromF64[float32](v)), float64(epsilon[float32]())
			}
			if math.Abs(got-v) > eps*math.Abs(v) {
				t.Fatalf("%s %s: conversion %g of %g", name, row[1], got, v)
			}
			checked++
		}
		if checked == 0 {
			t.Fatal("empty replay")
		}
		t.Logf("%s: %d finite oracle conversions replayed", name, checked)
	}
}

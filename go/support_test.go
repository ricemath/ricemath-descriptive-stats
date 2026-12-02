package stats

import (
	"math"
	"testing"
)

func TestCountsAreExactOrNone(t *testing.T) {
	if v, ok := countOf[float64](123456789); !ok || v != 123456789 {
		t.Fatal("float64 count")
	}
	if v, ok := countOf[float32](1<<24 - 1); !ok || v != 16777215 {
		t.Fatal("float32 limit")
	}
	if _, ok := countOf[float32](1 << 24); ok {
		t.Fatal("float32 count above the limit")
	}
}

func TestCompensatedSumKeepsSmallTerms(t *testing.T) {
	var s sum[float64]
	for _, v := range []float64{1e16, 1, -1e16, 1} {
		s.add(v)
	}
	if math.Float64bits(s.value()) != math.Float64bits(2) {
		t.Fatalf("sum %v", s.value())
	}
}

func TestFloorOfAProductIsExact(t *testing.T) {
	if j, hi, lo := floorProduct(10.0, 0.1); j != 1 || hi != 0 || lo <= 0 {
		t.Fatal("10*0.1", j, hi, lo)
	}
	if j, hi, lo := floorProduct(10.0, 0.3); j != 2 || hi != 1 || lo >= 0 {
		t.Fatal("10*0.3", j, hi, lo)
	}
	if j, hi, lo := floorProduct(float32(4), 0.25); j != 1 || hi != 0 || lo != 0 {
		t.Fatal("4*0.25", j, hi, lo)
	}
	if j, hi, lo := floorProduct(7.0, 0.5); j != 3 || hi != 0.5 || lo != 0 {
		t.Fatal("7*0.5", j, hi, lo)
	}
}

func TestMidpointRanksTiesAndTail(t *testing.T) {
	if midpoint(1.0, 2.0) != 1.5 || midpoint(math.MaxFloat64, math.MaxFloat64) != math.MaxFloat64 {
		t.Fatal("midpoint")
	}
	sorted := []float64{1, 2, 2, 2, 5}
	if sortedRank(sorted, 2) != 3 || sortedRank(sorted, 5) != 5 || tieSum(sorted) != 24 {
		t.Fatal("ranks or tie sum")
	}
	if tieSum([]float32{1, 2}) != 0 || normalSF(0.0) != 0.5 {
		t.Fatal("tie sum or tail at 0")
	}
	for _, z := range []float64{0.25, 1, 2.5} {
		if math.Abs(normalSF(z)+normalSF(-z)-1) > 2*0x1p-52 {
			t.Fatal("tail symmetry", z)
		}
	}
	if !(normalSF(float32(5)) > 0 && normalSF(float32(5)) < normalSF(float32(4))) {
		t.Fatal("float32 tail")
	}
}

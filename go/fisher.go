package stats

import "math"

type hypergeometric[T Float] struct{ r1, r2, c1 T }

func (h hypergeometric[T]) ratio(t T, up bool) T {
	if up {
		return T((h.r1-t)*(h.c1-t)) / T((t+1)*(T(h.r2-(h.c1-t))+1))
	}
	return T(t*(h.r2-(h.c1-t))) / T((T(h.r1-t)+1)*(T(h.c1-t)+1))
}

func tableTotal[T Float](table [2][2]uint64) (uint64, error) {
	var total uint64
	for _, row := range table {
		for _, cell := range row {
			if cell > math.MaxUint64-total {
				return 0, invalid("table", "the total overflows u64")
			}
			total += cell
		}
	}
	digits := 53
	if is32[T]() {
		digits = 24
	}
	if total >= uint64(1)<<digits {
		return 0, invalid("table", "the total must be below 2^MANTISSA_DIGITS")
	}
	return total, nil
}

func minNormal[T Float]() T {
	if is32[T]() {
		return T(0x1p-126)
	}
	return fromF64[T](0x1p-1022)
}

// FisherExact returns the unitless sample odds ratio ad/(bc) and p-value.
// Fixed-margin probabilities are C(a+b,t) C(c+d,a+c-t)/C(N,a+c).
// Inclusive one-sided tails and the two-sided P(t)<=P(a)*(1+1e-7) rule
// are capped at one. Zero margins give p=1; odds may be NaN or infinite.
// InvalidInputError names table for uint64 overflow or total >= 2^mantissa bits.
func FisherExact[T Float](table [2][2]uint64, alternative Alternative) (TestResult[T], error) {
	total, err := tableTotal[T](table)
	if err != nil {
		return TestResult[T]{}, err
	}
	a, b, c, d := T(table[0][0]), T(table[0][1]), T(table[1][0]), T(table[1][1])
	h := hypergeometric[T]{a + b, c + d, a + c}
	low, high := max(h.c1-h.r2, 0), min(h.r1, h.c1)
	mode := min(max(floor(T((h.r1+1)*(h.c1+1))/(T(total)+2)), low), high)
	observed := T(1)
	for t := mode; t != a; {
		up := t < a
		observed = T(observed * h.ratio(t, up))
		if up {
			t++
		} else {
			t--
		}
		if observed < minNormal[T]() {
			break
		}
	}
	cutoff := T(observed * fromF64[T](1+1e-7))
	var weights, selected sum[T]
	add := func(t, w T) {
		weights.add(w)
		if (alternative == AlternativeLess && t <= a) || (alternative == AlternativeGreater && t >= a) || (alternative == AlternativeTwoSided && w <= cutoff) {
			selected.add(w)
		}
	}
	h.walk(mode, low, high, 0, false, add)
	return TestResult[T]{Statistic: T(a*d) / T(b*c), PValue: min(selected.value()/weights.value(), 1)}, nil
}

func conditionalTable[T Float](table [2][2]uint64) (hypergeometric[float64], float64, float64, float64, error) {
	if _, err := tableTotal[T](table); err != nil {
		return hypergeometric[float64]{}, 0, 0, 0, err
	}
	a, b, c, d := table[0][0], table[0][1], table[1][0], table[1][1]
	h := hypergeometric[float64]{float64(a + b), float64(c + d), float64(a + c)}
	return h, float64(a), max(h.c1-h.r2, 0), min(h.r1, h.c1), nil
}

// FisherConditionalOddsRatio returns unitless psi solving E_psi[A]=a with
// weights C(a+b,t) C(c+d,a+c-t) psi^t. Endpoints give zero or infinity;
// a zero margin gives NaN. InvalidInputError names table for overflow or
// a total not strictly below 2^mantissa bits.
func FisherConditionalOddsRatio[T Float](table [2][2]uint64) (T, error) {
	h, a, low, high, err := conditionalTable[T](table)
	if err != nil {
		return 0, err
	}
	switch {
	case low >= high:
		return T(math.NaN()), nil
	case a <= low:
		return 0, nil
	case a >= high:
		return T(math.Inf(1)), nil
	default:
		return T(solveOdds(h, a, low, high, 0, 0)), nil
	}
}

// FisherOddsRatioInterval returns unitless exact conditional odds-ratio bounds.
// It inverts inclusive tails at (1-confidence)/2 (two-sided) or 1-confidence.
// Less starts at zero; Greater ends at infinity; zero margins give (0,infinity).
// InvalidInputError names table for overflow or total >= 2^mantissa bits,
// then confidence unless it is finite and strictly between zero and one.
func FisherOddsRatioInterval[T Float](table [2][2]uint64, confidence T, alternative Alternative) (T, T, error) {
	h, a, low, high, err := conditionalTable[T](table)
	if err != nil {
		return 0, 0, err
	}
	if !isFinite(confidence) || confidence <= 0 || confidence >= 1 {
		return 0, 0, invalid("confidence", "must be finite and in (0, 1)")
	}
	alpha := 1 - float64(confidence)
	if alternative == AlternativeTwoSided {
		alpha *= 0.5
	}
	lower, upper := 0.0, math.Inf(1)
	if a > low && alternative != AlternativeLess {
		lower = solveOdds(h, a, low, high, 1, alpha)
	}
	if a < high && alternative != AlternativeGreater {
		upper = solveOdds(h, a, low, high, -1, alpha)
	}
	return T(lower), T(upper), nil
}

// oddsEquation evaluates the mean residual (tail=0), upper tail (+1), or lower tail (-1).
func oddsEquation(h hypergeometric[float64], theta, a, low, high float64, tail int) float64 {
	left, right := low, high
	for left < right {
		middle := left + math.Floor((right-left)*0.5)
		if math.Log(h.ratio(middle, true))+theta > 0 {
			left = middle + 1
		} else {
			right = middle
		}
	}
	mode := left
	var total, selected sum[float64]
	add := func(t, w float64) {
		total.add(w)
		v := t - a
		if tail != 0 {
			v = 0
			if (tail == 1 && t >= a) || (tail == -1 && t <= a) {
				v = 1
			}
		}
		selected.add(w * v)
	}
	h.walk(mode, low, high, theta, true, add)
	return selected.value() / total.value()
}

func solveOdds(h hypergeometric[float64], a, low, high float64, tail int, target float64) float64 {
	left, right := -1024.0, 1024.0
	for {
		middle := float64(left*0.5) + float64(right*0.5)
		if middle <= left || middle >= right {
			return math.Exp(middle)
		}
		residual := oddsEquation(h, middle, a, low, high, tail) - target
		if (residual < 0) == (tail == -1) {
			right = middle
		} else {
			left = middle
		}
	}
}

// walk visits the mode, then each tail, stopping below the smallest normal weight.
func (h hypergeometric[T]) walk(mode, low, high, theta T, tilted bool, add func(T, T)) {
	add(mode, 1)
	for _, direction := range []struct{ bound, step T }{{low, -1}, {high, 1}} {
		t, w := mode, T(1)
		for t != direction.bound {
			ratio := h.ratio(t, direction.step > 0)
			if tilted {
				ratio = exp(log(ratio) + T(theta*direction.step))
			}
			w = T(w * ratio)
			t += direction.step
			if w < minNormal[T]() {
				break
			}
			add(t, w)
		}
	}
}

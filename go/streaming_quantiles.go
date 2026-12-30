package stats

// Running histogram and running quantile sketch for data that is too large for
// memory, and the skip forms of every running type. The names, arguments and
// error cases follow the Rust types RunningHistogram and QuantileSketch.
// Counts are exact integers, so a merge of parts equals one pass over all data.

// finiteSplit returns how many values of xs are finite.
func finiteSplit[T Float](xs []T) int {
	good := 0
	for _, x := range xs {
		if isFinite(x) {
			good++
		}
	}
	return good
}

// PushSliceSkipping adds the finite values of xs in order and skips the others. It returns how many it skipped.
// InvalidInput (data) when the count would pass the exact limit of the type; the state is then unchanged.
func (r *RunningMoments[T]) PushSliceSkipping(xs []T) (int, error) {
	good := finiteSplit(xs)
	if _, err := countFloat[T](r.n + uint64(max(good, 0))); err != nil {
		return 0, err
	}
	for _, x := range xs {
		if isFinite(x) {
			if err := r.Push(x); err != nil {
				return 0, err
			}
		}
	}
	return len(xs) - good, nil
}

// PushSliceSkipping adds each pair (xs[i], ws[i]) and skips a pair when a value is not finite. It returns how many pairs it skipped.
// InvalidInput (w) when the slices differ in length or a finite weight is not above 0; the pairs before the fault are added.
func (r *RunningWeighted[T]) PushSliceSkipping(xs, ws []T) (int, error) {
	if len(xs) != len(ws) {
		return 0, invalid("w", "must have the length of x")
	}
	skipped := 0
	for i, x := range xs {
		if isFinite(x) && isFinite(ws[i]) {
			if err := r.Push(x, ws[i]); err != nil {
				return 0, err
			}
		} else {
			skipped++
		}
	}
	return skipped, nil
}

// PushSliceSkipping adds each pair (xs[i], ys[i]) and skips a pair when a value is not finite. It returns how many pairs it skipped.
// InvalidInput when the slices differ in length or the count would pass the exact limit of the type; the state is then unchanged.
func (r *RunningCovariance[T]) PushSliceSkipping(xs, ys []T) (int, error) {
	if len(xs) != len(ys) {
		return 0, invalid("y", "must have the length of x")
	}
	good := 0
	for i, x := range xs {
		if isFinite(x) && isFinite(ys[i]) {
			good++
		}
	}
	if _, err := countFloat[T](r.n + uint64(max(good, 0))); err != nil {
		return 0, err
	}
	for i, x := range xs {
		if isFinite(x) && isFinite(ys[i]) {
			if err := r.Push(x, ys[i]); err != nil {
				return 0, err
			}
		}
	}
	return len(xs) - good, nil
}

// PushSliceSkipping adds the finite values of xs in order and skips the others. It returns how many it skipped.
func (e *ExponentialMoments[T]) PushSliceSkipping(xs []T) (int, error) {
	skipped := 0
	for _, x := range xs {
		if !isFinite(x) {
			skipped++
			continue
		}
		if err := e.Push(x); err != nil {
			return 0, err
		}
	}
	return skipped, nil
}

// RunningHistogram counts values in fixed bins. A value x is in bin i when
// edges[i] <= x < edges[i+1]; the last bin also holds x == edges[bins]. Values under the
// first edge are counted in Below, values over the last edge in Above.
type RunningHistogram[T Float] struct {
	edges        []T
	counts       []uint64
	below, above uint64
}

// NewRunningHistogram makes a histogram over edges (a copy is kept).
// InvalidInput (edges) unless there are at least two edges that are finite and strictly increasing.
func NewRunningHistogram[T Float](edges []T) (*RunningHistogram[T], error) {
	if len(edges) < 2 {
		return nil, invalid("edges", "must have at least two values")
	}
	for i, e := range edges {
		if !isFinite(e) || (i > 0 && (isNaN(edges[i-1]) || edges[i-1] >= e)) {
			return nil, invalid("edges", "must be finite and strictly increasing")
		}
	}
	return &RunningHistogram[T]{edges: append([]T(nil), edges...), counts: make([]uint64, len(edges)-1)}, nil
}

// Push adds one value. InvalidInput (x) for a NaN or infinite value.
func (h *RunningHistogram[T]) Push(x T) error {
	if err := finiteArg("x", x); err != nil {
		return err
	}
	h.add(x)
	return nil
}

// add counts a finite value.
func (h *RunningHistogram[T]) add(x T) {
	last := len(h.edges) - 1
	switch {
	case x < h.edges[0]:
		h.below++
	case x > h.edges[last]:
		h.above++
	default:
		lo, hi := 0, last
		for lo < hi { // first edge above x
			mid := lo + (hi-lo)/2
			if h.edges[mid] <= x {
				lo = mid + 1
			} else {
				hi = mid
			}
		}
		h.counts[min(max(lo-1, 0), last-1)]++
	}
}

// PushSlice adds every value of xs. All values are checked first; on an error the state is unchanged.
func (h *RunningHistogram[T]) PushSlice(xs []T) error {
	for _, x := range xs {
		if err := finiteArg("x", x); err != nil {
			return err
		}
	}
	for _, x := range xs {
		h.add(x)
	}
	return nil
}

// PushSliceSkipping adds the finite values of xs and skips the others. It returns how many it skipped.
func (h *RunningHistogram[T]) PushSliceSkipping(xs []T) (int, error) {
	skipped := 0
	for _, x := range xs {
		if isFinite(x) {
			h.add(x)
		} else {
			skipped++
		}
	}
	return skipped, nil
}

// Merge joins other into h. InvalidInput (other) unless the edges are equal; InvalidInput (data) when a count overflows. The state is unchanged on an error.
func (h *RunningHistogram[T]) Merge(other *RunningHistogram[T]) error {
	if len(h.edges) != len(other.edges) {
		return invalid("other", "must have equal edges")
	}
	for i, e := range h.edges {
		if e != other.edges[i] {
			return invalid("other", "must have equal edges")
		}
	}
	over := invalid("data", "has too many values for this type")
	below, ok := addU64(h.below, other.below)
	if !ok {
		return over
	}
	above, ok := addU64(h.above, other.above)
	if !ok {
		return over
	}
	sum, ok := addU64(below, above)
	if !ok {
		return over
	}
	for i, c := range h.counts {
		s, ok := addU64(c, other.counts[i])
		if !ok {
			return over
		}
		if sum, ok = addU64(sum, s); !ok {
			return over
		}
	}
	for i := range h.counts {
		h.counts[i] += other.counts[i]
	}
	h.below, h.above = below, above
	return nil
}

// addU64 returns a+b and false when the sum does not fit.
func addU64(a, b uint64) (uint64, bool) {
	s := a + b
	return s, s >= a
}

// Count returns the number of values pushed, those under and over the edges included.
func (h *RunningHistogram[T]) Count() uint64 {
	n := h.below + h.above
	for _, c := range h.counts {
		n += c
	}
	return n
}

// Below returns the number of values under the first edge.
func (h *RunningHistogram[T]) Below() uint64 { return h.below }

// Above returns the number of values over the last edge.
func (h *RunningHistogram[T]) Above() uint64 { return h.above }

// Counts returns a copy of the counts of the bins.
func (h *RunningHistogram[T]) Counts() []uint64 { return append([]uint64(nil), h.counts...) }

// Density returns count/(total*width) for each bin; the total includes the values under and over the edges.
// InvalidInput (data) when no value was pushed or the count is not exact in the type.
func (h *RunningHistogram[T]) Density() ([]T, error) {
	n := h.Count()
	if err := need(n, 1); err != nil {
		return nil, err
	}
	nf, err := countFloat[T](n)
	if err != nil {
		return nil, err
	}
	out := make([]T, len(h.counts))
	for i, c := range h.counts {
		cf, countErr := countFloat[T](c)
		if countErr != nil {
			return nil, countErr
		}
		out[i] = T(cf / T(nf*T(h.edges[i+1]-h.edges[i])))
	}
	return out, nil
}

// QuantileBins returns the two edges of the bin that holds the quantile q (the smallest value whose cumulative count reaches q*count).
// InvalidInput (q) outside [0, 1]; InvalidInput (data) when no value was pushed; NoValue when the quantile is under the first edge or over the last edge.
func (h *RunningHistogram[T]) QuantileBins(q T) (lo, hi T, err error) {
	if !inUnit(q) {
		return 0, 0, invalid("q", "must be in [0, 1]")
	}
	n := h.Count()
	if needErr := need(n, 1); needErr != nil {
		return 0, 0, needErr
	}
	nf, err := countFloat[T](n)
	if err != nil {
		return 0, 0, err
	}
	target := T(q * nf)
	reached := func(cum uint64) (bool, error) {
		cf, err := countFloat[T](cum)
		return cum > 0 && cf >= target, err
	}
	cum := h.below
	if ok, err := reached(cum); err != nil || ok {
		if err != nil {
			return 0, 0, err
		}
		return 0, 0, noValue("the quantile is under the first edge")
	}
	for i, c := range h.counts {
		cum += c
		ok, err := reached(cum)
		if err != nil {
			return 0, 0, err
		}
		if ok {
			return h.edges[i], h.edges[i+1], nil
		}
	}
	return 0, 0, noValue("the quantile is over the last edge")
}

// Reset sets all counts to zero and keeps the edges.
func (h *RunningHistogram[T]) Reset() {
	clear(h.counts)
	h.below, h.above = 0, 0
}

// SketchQuantile is a quantile read from a QuantileSketch. BoundHolds is true when
// Value is within the relative error of the exact quantile; otherwise Value is the
// nearest edge of the covered range (or 0 for no range).
type SketchQuantile[T Float] struct {
	Value      T
	BoundHolds bool
}

// QuantileSketch has bins of constant relative width, for positive, negative and zero values.
// With relative error a, g = (1+a)/(1-a) and m the smallest covered absolute value, bin k holds
// absolute values in (m g^(k-1), m g^k] and its estimate is 2 m g^k/(g+1).
type QuantileSketch[T Float] struct {
	alpha, gamma, logGamma, minAbs T
	pos, neg                       []uint64
	zeros                          uint64
	posLow, posHigh                uint64
	negLow, negHigh                uint64
}

// NewQuantileSketch makes a sketch with the given largest relative error, smallest covered absolute value and number of bins per sign.
// InvalidInput for a relativeError outside (0, 1), a minAbs that is not finite and above 0, bins under 1, or a covered range that is not finite.
func NewQuantileSketch[T Float](relativeError, minAbs T, bins int) (*QuantileSketch[T], error) {
	if isNaN(relativeError) || relativeError <= 0 || relativeError >= 1 {
		return nil, invalid("relative_error", "must be in (0, 1)")
	}
	if !isFinite(minAbs) || minAbs <= 0 {
		return nil, invalid("min_abs", "must be finite and above 0")
	}
	if bins < 1 {
		return nil, invalid("pos", "and neg must have the same length, at least 1")
	}
	gamma := T(T(1+relativeError) / T(1-relativeError))
	lg := ln(gamma)
	if !isFinite(gamma) || !isFinite(lg) || lg <= 0 {
		return nil, invalid("relative_error", "is too small or too large for the type")
	}
	s := &QuantileSketch[T]{
		alpha: relativeError, gamma: gamma, logGamma: lg, minAbs: minAbs,
		pos: make([]uint64, bins), neg: make([]uint64, bins),
	}
	top, err := s.bound(bins - 1)
	if err != nil {
		return nil, err
	}
	if !isFinite(top) || top <= 0 {
		return nil, invalid("pos", "covers a range that the type cannot hold")
	}
	return s, nil
}

// bound returns the upper end of bin k: m g^k.
func (s *QuantileSketch[T]) bound(k int) (T, error) {
	kf, ok := countOf[T](k)
	if !ok {
		return 0, invalid("pos", "is too long for this type")
	}
	return T(s.minAbs * exp(T(kf*s.logGamma))), nil
}

// count adds one finite value.
func (s *QuantileSketch[T]) add(x T) error {
	if x == 0 {
		s.zeros++
		return nil
	}
	a, bins, low, high := x, s.pos, &s.posLow, &s.posHigh
	if x < 0 {
		a, bins, low, high = -x, s.neg, &s.negLow, &s.negHigh
	}
	if a < s.minAbs {
		*low++
		return nil
	}
	last := len(bins) - 1
	top, err := s.bound(last)
	if err != nil {
		return err
	}
	if a > top {
		*high++
		return nil
	}
	lo, hi := 0, last
	for lo < hi {
		mid := lo + (hi-lo)/2
		b, err := s.bound(mid)
		if err != nil {
			return err
		}
		if a <= b {
			hi = mid
		} else {
			lo = mid + 1
		}
	}
	bins[lo]++
	return nil
}

// Push adds one value. InvalidInput (x) for a NaN or infinite value.
func (s *QuantileSketch[T]) Push(x T) error {
	if err := finiteArg("x", x); err != nil {
		return err
	}
	return s.add(x)
}

// PushSlice adds every value of xs. All values are checked first; on an error the state is unchanged.
func (s *QuantileSketch[T]) PushSlice(xs []T) error {
	for _, x := range xs {
		if err := finiteArg("x", x); err != nil {
			return err
		}
	}
	for _, x := range xs {
		if err := s.add(x); err != nil {
			return err
		}
	}
	return nil
}

// PushSliceSkipping adds the finite values of xs and skips the others. It returns how many it skipped.
func (s *QuantileSketch[T]) PushSliceSkipping(xs []T) (int, error) {
	skipped := 0
	for _, x := range xs {
		if !isFinite(x) {
			skipped++
			continue
		}
		if err := s.add(x); err != nil {
			return 0, err
		}
	}
	return skipped, nil
}

// Merge joins other into s. The result equals one pass over all data.
// InvalidInput (other) unless the relative error, the smallest absolute value and the length are equal; InvalidInput (data) when a count overflows. The state is unchanged on an error.
func (s *QuantileSketch[T]) Merge(other *QuantileSketch[T]) error {
	if s.alpha != other.alpha || s.minAbs != other.minAbs || len(s.pos) != len(other.pos) {
		return invalid("other", "must have the same error, range and length")
	}
	over := invalid("data", "has too many values for this type")
	sum := s.Count()
	if _, ok := addU64(sum, other.Count()); !ok {
		return over
	}
	for i := range s.pos {
		if _, ok := addU64(s.pos[i], other.pos[i]); !ok {
			return over
		}
		if _, ok := addU64(s.neg[i], other.neg[i]); !ok {
			return over
		}
	}
	for i := range s.pos {
		s.pos[i] += other.pos[i]
		s.neg[i] += other.neg[i]
	}
	s.zeros += other.zeros
	s.posLow += other.posLow
	s.posHigh += other.posHigh
	s.negLow += other.negLow
	s.negHigh += other.negHigh
	return nil
}

// Count returns the number of values pushed.
func (s *QuantileSketch[T]) Count() uint64 {
	n := s.zeros + s.posLow + s.posHigh + s.negLow + s.negHigh
	for i := range s.pos {
		n += s.pos[i] + s.neg[i]
	}
	return n
}

// RelativeError returns the stated largest relative error of a quantile whose BoundHolds is true.
func (s *QuantileSketch[T]) RelativeError() T { return s.alpha }

// CoveredRange returns the smallest and largest absolute value that the bins cover.
func (s *QuantileSketch[T]) CoveredRange() (lo, hi T, failure error) {
	hi, err := s.bound(len(s.pos) - 1)
	return s.minAbs, hi, err
}

// OutsideCount returns the number of nonzero values whose absolute value is outside the covered range.
func (s *QuantileSketch[T]) OutsideCount() uint64 {
	return s.posLow + s.posHigh + s.negLow + s.negHigh
}

// Quantile returns the smallest value whose cumulative count reaches q*count (the first order statistic for q = 0).
// InvalidInput (q) outside [0, 1]; InvalidInput (data) when no value was pushed or the count is not exact in the type.
func (s *QuantileSketch[T]) Quantile(q T) (SketchQuantile[T], error) {
	none := SketchQuantile[T]{}
	if !inUnit(q) {
		return none, invalid("q", "must be in [0, 1]")
	}
	n := s.Count()
	if err := need(n, 1); err != nil {
		return none, err
	}
	nf, err := countFloat[T](n)
	if err != nil {
		return none, err
	}
	target := T(q * nf)
	lo, hi, err := s.CoveredRange()
	if err != nil {
		return none, err
	}
	var cum uint64
	reached := func(c uint64) (bool, error) {
		cum += c
		cf, err := countFloat[T](cum)
		return cum > 0 && cf >= target, err
	}
	step := func(c uint64, value T, holds bool) (SketchQuantile[T], bool, error) {
		ok, err := reached(c)
		return SketchQuantile[T]{Value: value, BoundHolds: holds}, ok, err
	}
	if r, ok, err := step(s.negHigh, -hi, false); err != nil || ok {
		return r, err
	}
	if r, ok, err := s.scanNeg(reached); err != nil || ok {
		return r, err
	}
	if r, ok, err := step(s.negLow, -lo, false); err != nil || ok {
		return r, err
	}
	if r, ok, err := step(s.zeros, 0, true); err != nil || ok {
		return r, err
	}
	if r, ok, err := step(s.posLow, lo, false); err != nil || ok {
		return r, err
	}
	if r, ok, err := s.scanPos(reached); err != nil || ok {
		return r, err
	}
	return SketchQuantile[T]{Value: hi}, nil
}

func inUnit[T Float](q T) bool { return !isNaN(q) && q >= 0 && q <= 1 }

// scanNeg walks the negative bins from the largest magnitude down.
func (s *QuantileSketch[T]) scanNeg(reached func(uint64) (bool, error)) (SketchQuantile[T], bool, error) {
	for k := len(s.neg) - 1; k >= 0; k-- {
		ok, err := reached(s.neg[k])
		if err != nil || ok {
			e, eerr := s.estimate(k)
			if err == nil {
				err = eerr
			}
			return SketchQuantile[T]{Value: -e, BoundHolds: true}, ok, err
		}
	}
	return SketchQuantile[T]{}, false, nil
}

// scanPos walks the positive bins from the smallest magnitude up.
func (s *QuantileSketch[T]) scanPos(reached func(uint64) (bool, error)) (SketchQuantile[T], bool, error) {
	for k, c := range s.pos {
		ok, err := reached(c)
		if err != nil || ok {
			e, eerr := s.estimate(k)
			if err == nil {
				err = eerr
			}
			return SketchQuantile[T]{Value: e, BoundHolds: true}, ok, err
		}
	}
	return SketchQuantile[T]{}, false, nil
}

// estimate returns 2 m g^k/(g+1), the estimate of bin k.
func (s *QuantileSketch[T]) estimate(k int) (T, error) {
	b, err := s.bound(k)
	return T(T(2*b) / T(s.gamma+1)), err
}

// Reset sets all counts to zero and keeps the parameters.
func (s *QuantileSketch[T]) Reset() {
	clear(s.pos)
	clear(s.neg)
	s.zeros, s.posLow, s.posHigh, s.negLow, s.negHigh = 0, 0, 0, 0, 0
}

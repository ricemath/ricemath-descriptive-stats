package stats

import "slices"

// SortValues sorts data ascending in place in IEEE total order (-0 before +0),
// preserving data units. InvalidInputError names data for nonfinite values or
// an inexact length; invalid data is unchanged. Empty data is valid.
func SortValues[T Float](data []T) error {
	if _, err := checkData("data", data, 0); err != nil {
		return err
	}
	slices.SortFunc(data, totalCmp[T])
	return nil
}

// Median sorts data in place and returns the middle value, or the midpoint of
// the two middle values, in data units. InvalidInputError names data for empty,
// nonfinite, or inexact-length data; invalid data is unchanged.
func Median[T Float](data []T) (T, error) {
	if _, err := checkData("data", data, 1); err != nil {
		return 0, err
	}
	slices.SortFunc(data, totalCmp[T])
	mid := len(data) / 2
	if len(data)%2 == 1 {
		return data[mid], nil
	}
	return midpoint(data[mid-1], data[mid]), nil
}

// Rank writes unitless ranks starting at one into out, using method for ties:
// average=(first+last)/2, min=first, max=last, dense=group number, ordinal=position.
// Equal values (including signed zeros) tie, with ordinal ties in input order.
// It writes sorted input indices into order, leaving data and excess storage
// unchanged. InvalidInputError checks data first (finite, nonempty, exact length),
// then order, then out (each at least len(data)).
func Rank[T Float](data []T, method TieMethod, order []int, out []T) error {
	if _, err := checkData("data", data, 1); err != nil {
		return err
	}
	n := len(data)
	if err := checkLen("order", len(order), n); err != nil {
		return err
	}
	if err := checkLen("out", len(out), n); err != nil {
		return err
	}
	order = order[:n]
	for i := range order {
		order[i] = i
	}
	slices.SortFunc(order, func(i, j int) int {
		if data[i] < data[j] {
			return -1
		}
		if data[i] > data[j] {
			return 1
		}
		if i < j {
			return -1
		}
		if i > j {
			return 1
		}
		return 0
	})
	var dense T
	for start := 0; start < n; {
		end := start + 1
		for end < n && data[order[end]] <= data[order[start]] {
			end++
		}
		dense++
		first, last := T(start)+1, T(end)
		ordinal := first
		for _, i := range order[start:end] {
			var r T
			switch method {
			case TieMethodAverage:
				r = (first + last) * 0.5
			case TieMethodMin:
				r = first
			case TieMethodMax:
				r = last
			case TieMethodDense:
				r = dense
			case TieMethodOrdinal:
				r = ordinal
			}
			out[i] = r
			ordinal++
		}
		start = end
	}
	return nil
}

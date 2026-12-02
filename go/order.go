package stats

import (
	"cmp"
	"slices"
)

// SortValues sorts in place in IEEE total order (-0 before +0), keeping data units.
// InvalidInputError names nonfinite or inexact-length data; empty data is valid.
func SortValues[T Float](data []T) error {
	if _, err := checkData("data", data, 0); err != nil {
		return err
	}
	slices.SortFunc(data, totalCmp[T])
	return nil
}

// Median sorts in place and returns the middle value or midpoint in data units.
// InvalidInputError names empty, nonfinite, or inexact-length data.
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
// Equal values tie; ordinal ties keep input order. Data and excess storage stay unchanged.
// InvalidInputError checks data first, then order, then out (each at least len(data)).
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
	slices.SortStableFunc(order, func(i, j int) int { return cmp.Compare(data[i], data[j]) })
	var dense T
	for start := 0; start < n; {
		end := start + 1
		for end < n && data[order[end]] <= data[order[start]] {
			end++
		}
		dense++
		first, last := T(start)+1, T(end)
		for j, i := range order[start:end] {
			ranks := [...]T{(first + last) * 0.5, first, last, dense, first + T(j)}
			out[i] = 0
			if method >= TieMethodAverage && method <= TieMethodOrdinal {
				out[i] = ranks[method]
			}
		}
		start = end
	}
	return nil
}

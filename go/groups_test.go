package chemprops

import (
	"errors"
	"math"
	"testing"
)

// Given both fixture types, when GroupSum runs, then all values and named errors match.
func TestGroupSumReplay(t *testing.T) { groupReplay[float64](t); groupReplay[float32](t) }

func groupReplay[T Float](t *testing.T) {
	n := 7
	if is32[T]() {
		n++
	}
	checkReplays(t, []portReplay[T]{{"group_sum", 15, n, func(c replayCase, _ T, _ []T) ([]T, error) {
		return scalar(GroupSum(conv[T](c.get(t, "counts")), conv[T](c.get(t, "values"))))
	}}})
}

func TestGroupSumPermutationScaleAndEmpty(t *testing.T) {
	for i, c := range [][]float64{{2, 1, 3}, {3, 2, 1}, {4, 2, 6}, {}} {
		v := [][]float64{{0.25, -0.125, 0.5}, {0.5, 0.25, -0.125}, {0.25, -0.125, 0.5}, {}}[i]
		y, e := GroupSum(c, v)
		require(t, e == nil && y == []float64{1.875, 1.875, 3.75, 0}[i], y, e)
	}
	y, e := GroupSum[float32](nil, nil)
	require(t, e == nil && y == 0, y, e)
}

func requireInput(t *testing.T, e error, name string) {
	t.Helper()
	var invalid *InvalidInputError
	require(t, errors.As(e, &invalid) && invalid.Name == name, e, name)
}

func TestGroupSumInputChecks(t *testing.T) {
	for _, c := range []struct {
		counts, values []float64
		name           string
	}{
		{[]float64{1, -1}, []float64{1}, "counts"},
		{[]float64{1, 1}, []float64{1}, "values"},
		{[]float64{1}, []float64{math.NaN()}, "values"},
		{[]float64{math.Inf(1)}, nil, "counts"},
		{[]float64{math.NaN()}, nil, "counts"},
	} {
		_, e := GroupSum(c.counts, c.values)
		requireInput(t, e, c.name)
	}
	_, e := GroupSum([]float32{1, 1}, []float32{3e38, 3e38})
	var noValue *NoValueError
	require(t, errors.As(e, &noValue), e)
}

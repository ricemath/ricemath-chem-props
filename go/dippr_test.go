package chemprops

import "testing"

// Given all seven DIPPR fixture sets, when replayed, then values and named errors match.
func TestDippr100Through107(t *testing.T) { dipprTests[float64](t); dipprTests[float32](t) }
func dipprTests[T Float](t *testing.T)    { dipprReplay[T](t); dipprProperties[T](t) }

func dipprCall[T Float](i int, c [5]T, tc, at T) (T, error) {
	return []func() (T, error){func() (T, error) { return Dippr100(c, at) }, func() (T, error) { return Dippr101(c, at) }, func() (T, error) { return Dippr102([4]T(c[:4]), at) }, func() (T, error) { return Dippr104(c, at) }, func() (T, error) { return Dippr105([4]T(c[:4]), at) }, func() (T, error) { return Dippr106(c, tc, at) }, func() (T, error) { return Dippr107(c, at) }}[i]()
}

func dipprReplay[T Float](t *testing.T) {
	for i, key := range []string{"dippr_100", "dippr_101", "dippr_102", "dippr_104", "dippr_105", "dippr_106", "dippr_107"} {
		checkReplays(t, []portReplay[T]{{key, []int{16, 16, 15, 11, 18, 19, 17}[i], []int{6, 6, 6, 6, 10, 11, 8}[i], func(c replayCase, at T, _ []T) ([]T, error) {
			var coef [5]T
			copy(coef[:], conv[T](c.get(t, "c")))
			var tc T
			if i == 5 {
				tc = T(c.get(t, "tc")[0])
			}
			y, e := dipprCall(i, coef, tc, at)
			return []T{y}, e
		}}})
	}
}

// Given constant forms and critical endpoints, when evaluated, then exact limits hold.
func dipprProperties[T Float](t *testing.T) {
	for _, at := range []T{1, 300, 640} {
		a, e := Dippr100([5]T{-3, 0, 0, 0, 0}, at)
		b, d := Dippr107([5]T{7, 0, 20, 0, 40}, at)
		require(t, a == -3 && b == 7 && e == nil && d == nil, a, b, e, d)
	}
	a, e := Dippr106([5]T{12, 0.5, 0.2, 0.1, 0.3}, T(640), T(640))
	b, d := Dippr105([4]T{9, 1.5, 640, 0.4}, T(640))
	require(t, a == 0 && b == 6 && e == nil && d == nil, a, b, e, d)
}

// Given exact float32 inputs, when every form runs, then it rounds the float64 result once.
func TestDipprRoundedFloat64(t *testing.T) {
	for _, at := range []float32{10.5, 300.25, 639.5} {
		for i := range 7 {
			c := [5]float32{1.2, 0.4, 0.8, 0.2, 0.3}
			if i == 2 || i == 4 {
				c = [5]float32{1.2, 0.4, 640, 0.2, 0}
			}
			var d [5]float64
			for j, v := range c {
				d[j] = float64(v)
			}
			a, e := dipprCall(i, c, float32(640), at)
			b, f := dipprCall(i, d, 640., float64(at))
			rounded(t, a, e, b, f)
		}
	}
}

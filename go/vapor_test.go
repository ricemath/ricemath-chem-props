package chemprops

import (
	"math"
	"testing"
)

// Given generated rows, when all six APIs run, then both types match oracle bounds and named errors.
func TestAntoinePressureAntoineTemperatureWagnerPressureWagner36PressureParseRecordRecordEvalReplay(t *testing.T) {
	vaporLoaderReplay[float64](t)
	vaporLoaderReplay[float32](t)
}

func vaporLoaderReplay[T Float](t *testing.T) {
	lines := recordLines(t)
	field := func(c replayCase, n string) T { return T(c.get(t, n)[0]) }
	for i, key := range []string{"antoine_pressure", "antoine_temperature", "wagner_pressure", "wagner36_pressure", "parse_record", "record_eval"} {
		errors := []int{12, 14, 16, 16, 16, 24}[i]
		if is32[T]() {
			errors = []int{14, 14, 17, 17, 16, 24}[i]
		}
		checkReplays(t, []portReplay[T]{{key, []int{29, 28, 34, 34, 104, 60}[i], errors, func(c replayCase, at T, x []T) ([]T, error) {
			switch i {
			case 0:
				return scalar(AntoinePressure(field(c, "a"), field(c, "b"), field(c, "c"), at))
			case 1:
				return scalar(AntoineTemperature(field(c, "a"), field(c, "b"), field(c, "c"), x[0]))
			case 2:
				return scalar(WagnerPressure([4]T(conv[T](c.get(t, "coef"))), field(c, "tc"), field(c, "pc"), at))
			case 3:
				return scalar(Wagner36Pressure([4]T(conv[T](c.get(t, "coef"))), field(c, "tc"), field(c, "pc"), at))
			}
			r, e := ParseRecord[T](lines[int(c.get(t, "record")[0])])
			if e != nil {
				return nil, e
			}
			if i == 5 {
				return scalar(RecordEval(r, at))
			}
			return conv[T](append([]float64{r.Tmin, r.Tmax}, r.Coefficients[:r.Count]...)), nil
		}}})
	}
}

// Given positive b, when temperature rises, then pressure rises and its inverse returns temperature.
func TestAntoinePressureRoundTripAndOrder(t *testing.T) {
	last := 0.0
	for _, at := range []float64{250, 300, 350, 400, 600} {
		p, e := AntoinePressure(4.5, 1500., -60., at)
		back, d := AntoineTemperature(4.5, 1500., -60., p)
		require(t, e == nil && d == nil && p > last && math.Abs(back-at) <= 1e-12*at, p, back, e, d)
		last = p
	}
}

// Given both Wagner forms, when approaching tc, then pressure rises to pc and forms agree to first order.
func TestWagnerPressureWagner36PressureCriticalPointAndOrder(t *testing.T) {
	c := [4]float64{-7.8, 1.6, -2.1, -2.9}
	for _, f := range []func([4]float64, float64, float64, float64) (float64, error){WagnerPressure[float64], Wagner36Pressure[float64]} {
		p, e := f(c, 560, 4.5e6, 560)
		require(t, e == nil && p == 4.5e6, p, e)
		last := 0.0
		for _, at := range []float64{100, 200, 300, 400, 500, 559} {
			p, e = f(c, 560, 4.5e6, at)
			require(t, e == nil && p > last, p, e)
			last = p
		}
	}
	a, e := WagnerPressure(c, 560, 4.5e6, 559.999)
	b, d := Wagner36Pressure(c, 560, 4.5e6, 559.999)
	require(t, e == nil && d == nil && math.Abs(a-b) <= 1e-9*a, a, b, e, d)
}

// Given multiple invalid inputs, when checked, then the first argument error wins.
func TestAntoinePressureAntoineTemperatureInputChecks(t *testing.T) {
	nan := math.NaN()
	for i, args := range [][4]float64{{nan, nan, 0, 0}, {4.5, nan, nan, 0}, {4.5, 1, math.Inf(1), nan}, {4.5, 1, 0, nan}, {4.5, 1, -60, 60}} {
		_, e := AntoinePressure(args[0], args[1], args[2], args[3])
		requireInput(t, e, []string{"a", "b", "c", "t", "t"}[i])
	}
	_, e := AntoineTemperature(4.5, 1., 0., -1.)
	requireInput(t, e, "p")
	_, e = AntoineTemperature(4.5, 1500., 0., 1e6)
	require(t, errorMatches("NoValue", e), e)
	c := [4]float64{-7.8, 1.6, -2.1, -2.9}
	for _, f := range []func([4]float64, float64, float64, float64) (float64, error){WagnerPressure[float64], Wagner36Pressure[float64]} {
		_, e = f([4]float64{nan, 1.6, -2.1, -2.9}, 0, 0, 0)
		requireInput(t, e, "coef")
		for i, args := range [][3]float64{{0, 0, 0}, {560, -1, 0}, {560, 4.5e6, 0}, {560, 4.5e6, 560.5}} {
			_, e = f(c, args[0], args[1], args[2])
			requireInput(t, e, []string{"tc", "pc", "t", "t"}[i])
		}
	}
}

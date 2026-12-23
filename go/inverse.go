package chemprops

const (
	inverseGrid  = 64
	inverseSteps = 200
)

// inverseSolve finds t in [lo,hi] with f(t)=y for a strictly monotone f, using a grid of 64 intervals and then bisection.
// NoValueError reports a function that is not strictly monotone on the range or a target outside its range.
func inverseSolve(f func(float64) (float64, error), y, lo, hi float64) (float64, error) {
	h := (hi - lo) / inverseGrid
	prevT := lo
	prev, err := f(lo)
	if err != nil {
		return 0, err
	}
	dir := 0
	found := false
	var a, fa, b float64
	for k := 1; k <= inverseGrid; k++ {
		t := hi
		if k != inverseGrid {
			t = lo + h*float64(k)
		}
		v, err := f(t)
		if err != nil {
			return 0, err
		}
		d := 0
		if v > prev {
			d = 1
		} else if v < prev {
			d = -1
		}
		if d == 0 || (dir != 0 && d != dir) {
			return 0, &NoValueError{Reason: "the function is not strictly monotone on the temperature range"}
		}
		dir = d
		if !found && (prev-y)*(v-y) <= 0 {
			found, a, fa, b = true, prevT, prev, t
		}
		prevT, prev = t, v
	}
	if !found {
		return 0, &NoValueError{Reason: "the value is outside the range of the function on the temperature range"}
	}
	return inverseBisect(f, y, a, fa, b)
}

// inverseBisect halves the bracket [a,b] until f64 no longer splits it.
func inverseBisect(f func(float64) (float64, error), y, a, fa, b float64) (float64, error) {
	ga := fa - y
	if ga == 0 {
		return a, nil
	}
	for n := 0; n < inverseSteps; n++ {
		m := a + (b-a)/2
		if m <= a || m >= b {
			break
		}
		fm, err := f(m)
		if err != nil {
			return 0, err
		}
		g := fm - y
		if g == 0 {
			return m, nil
		}
		if g*ga > 0 {
			a = m
		} else {
			b = m
		}
	}
	return a + (b-a)/2, nil
}

func inverseRange[T Float](y, tLo, tHi T) (yv, lo, hi float64, err error) {
	if cerr := checkArgument("y", float64(y), false); cerr != nil {
		return 0, 0, 0, cerr
	}
	if cerr := checkArgument("t_lo", float64(tLo), true); cerr != nil {
		return 0, 0, 0, cerr
	}
	if cerr := checkArgument("t_hi", float64(tHi), true); cerr != nil {
		return 0, 0, 0, cerr
	}
	if !(float64(tLo) < float64(tHi)) {
		return 0, 0, 0, &InvalidInputError{Name: "t_hi", Reason: "must be greater than t_lo"}
	}
	return float64(y), float64(tLo), float64(tHi), nil
}

func inverseFinite[T Float](name string, c []T) ([]float64, error) {
	k := make([]float64, len(c))
	for i, v := range c {
		if err := checkArgument(name, float64(v), false); err != nil {
			return nil, err
		}
		k[i] = float64(v)
	}
	return k, nil
}

func inverseResult[T Float](t float64, err error) (T, error) {
	if err != nil {
		return 0, err
	}
	return checkedValue[T](t, false)
}

func wagnerInverse[T Float](coef [4]T, tc, pc, p, tLo, tHi T, e3, e4 float64) (T, error) {
	kc, err := inverseFinite("coef", coef[:])
	if err != nil {
		return 0, err
	}
	for i, v := range []T{tc, pc, p} {
		if cerr := checkArgument([]string{"tc", "pc", "p"}[i], float64(v), true); cerr != nil {
			return 0, cerr
		}
	}
	_, lo, hi, err := inverseRange(p, tLo, tHi)
	if err != nil {
		return 0, err
	}
	if hi > float64(tc) {
		return 0, &InvalidInputError{Name: "t_hi", Reason: "must not exceed the critical temperature"}
	}
	k := [4]float64{kc[0], kc[1], kc[2], kc[3]}
	return inverseResult[T](inverseSolve(func(t float64) (float64, error) {
		return wagnerPressure(k, float64(tc), float64(pc), t, e3, e4)
	}, float64(p), lo, hi))
}

// WagnerTemperature finds t in [tLo,tHi] K with WagnerPressure(coef,tc,pc,t)=p, p in pc units.
// InvalidInputError checks finite coef, positive finite tc,pc,p, tLo, tHi, tLo<tHi and tHi<=tc; NoValueError reports a non-monotone form on the range (64-interval grid), p outside the end values or an unrepresentable result.
func WagnerTemperature[T Float](coef [4]T, tc, pc, p, tLo, tHi T) (T, error) {
	return wagnerInverse(coef, tc, pc, p, tLo, tHi, 2.5, 5)
}

// Wagner36Temperature is the inverse of Wagner36Pressure; rules and errors as for WagnerTemperature.
func Wagner36Temperature[T Float](coef [4]T, tc, pc, p, tLo, tHi T) (T, error) {
	return wagnerInverse(coef, tc, pc, p, tLo, tHi, 3, 6)
}

func dipprInverse[T Float](c []T, tc T, form int, y, tLo, tHi T) (T, error) {
	k, err := inverseFinite("c", c)
	if err != nil {
		return 0, err
	}
	if form == 106 {
		if cerr := checkArgument("tc", float64(tc), true); cerr != nil {
			return 0, cerr
		}
	}
	yv, lo, hi, err := inverseRange(y, tLo, tHi)
	if err != nil {
		return 0, err
	}
	if form == 106 && hi > float64(tc) {
		return 0, &InvalidInputError{Name: "t_hi", Reason: "must not exceed the critical temperature"}
	}
	return inverseResult[T](inverseSolve(func(t float64) (float64, error) {
		return dipprEval(k, float64(tc), t, form)
	}, yv, lo, hi))
}

// Dippr100Temperature finds t in [tLo,tHi] K with Dippr100(c,t)=y. InvalidInputError checks finite c and y, positive tLo,tHi and tLo<tHi; NoValueError reports a non-monotone form on the range (64-interval grid), y outside the end values or an unrepresentable result.
func Dippr100Temperature[T Float](c [5]T, y, tLo, tHi T) (T, error) {
	return dipprInverse(c[:], 0, 100, y, tLo, tHi)
}

// Dippr101Temperature is the inverse of Dippr101; rules and errors as for Dippr100Temperature.
func Dippr101Temperature[T Float](c [5]T, y, tLo, tHi T) (T, error) {
	return dipprInverse(c[:], 0, 101, y, tLo, tHi)
}

// Dippr102Temperature is the inverse of Dippr102; rules and errors as for Dippr100Temperature.
func Dippr102Temperature[T Float](c [4]T, y, tLo, tHi T) (T, error) {
	return dipprInverse(c[:], 0, 102, y, tLo, tHi)
}

// Dippr104Temperature is the inverse of Dippr104; rules and errors as for Dippr100Temperature.
func Dippr104Temperature[T Float](c [5]T, y, tLo, tHi T) (T, error) {
	return dipprInverse(c[:], 0, 104, y, tLo, tHi)
}

// Dippr105Temperature is the inverse of Dippr105; rules and errors as for Dippr100Temperature.
func Dippr105Temperature[T Float](c [4]T, y, tLo, tHi T) (T, error) {
	return dipprInverse(c[:], 0, 105, y, tLo, tHi)
}

// Dippr106Temperature is the inverse of Dippr106; rules as for Dippr100Temperature, with positive finite tc checked after c and tHi<=tc.
func Dippr106Temperature[T Float](c [5]T, tc, y, tLo, tHi T) (T, error) {
	return dipprInverse(c[:], tc, 106, y, tLo, tHi)
}

// Dippr107Temperature is the inverse of Dippr107; rules and errors as for Dippr100Temperature.
func Dippr107Temperature[T Float](c [5]T, y, tLo, tHi T) (T, error) {
	return dipprInverse(c[:], 0, 107, y, tLo, tHi)
}

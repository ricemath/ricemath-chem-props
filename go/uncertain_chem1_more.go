package chemprops

import "math"

// The density functions and the record evaluation of the first group.

const (
	rackettExponent    = 2.0 / 7.0
	rackettGasConstant = 8.31446261815324
)

// powE returns w^(2/7) and its slope in w; the slope is infinite at w = 0.
func powE(w float64) (float64, float64) {
	if w > 0 {
		return math.Pow(w, rackettExponent), rackettExponent * math.Pow(w, rackettExponent-1)
	}
	return 0, math.Inf(1)
}

// mul0 is a*b, with 0 when a is 0.
func mul0(a, b float64) float64 {
	if a == 0 {
		return 0
	}
	return a * b
}

func warnFirst(checks ...[2]any) string {
	for _, c := range checks {
		if c[0].(bool) {
			return c[1].(string)
		}
	}
	return ""
}

var rackettSpec = chemSpec{
	names: []string{"tc", "pc", "zra", "t"},
	plain: func(x []float64) (float64, error) { return RackettVolume(x[0], x[1], x[2], x[3]) },
	grad: func(x []float64) []float64 {
		tc, pc, zra, t := x[0], x[1], x[2], x[3]
		w := (tc - t) / tc
		we, dwe := powE(w)
		p := 1 + we
		v := ((rackettGasConstant * tc) / pc) * math.Pow(zra, p)
		dvdp := v * math.Log(zra)
		dtc := v/tc + mul0(dvdp, dwe*(t/(tc*tc)))
		dt := mul0(dvdp, dwe*(-1/tc))
		return []float64{dtc, -v / pc, v * p / zra, dt}
	},
	limits: func(x, u []float64, corr [][]float64) (string, string) {
		inf := math.Inf(1)
		wsd := combinedSD([]float64{1, 0, 0, -1}, u, corr)
		return warnFirst(
			[2]any{nearEdge(x[0], u[0], 0, inf), "tc"},
			[2]any{nearEdge(x[1], u[1], 0, inf), "pc"},
			[2]any{nearEdge(x[2], u[2], 0, inf), "zra"},
			[2]any{nearEdge(x[3], u[3], 0, inf) || x[0]-x[3]-2*wsd < 0, "t"},
		), ""
	},
}

var rackettRefSpec = chemSpec{
	names: []string{"tc", "zra", "t_ref", "v_ref", "t"},
	plain: func(x []float64) (float64, error) { return RackettVolumeRef(x[0], x[1], x[2], x[3], x[4]) },
	grad: func(x []float64) []float64 {
		tc, zra, tRef, vRef, t := x[0], x[1], x[2], x[3], x[4]
		w := (tc - t) / tc
		wr := (tc - tRef) / tc
		we, dwe := powE(w)
		wrPow, dwrPow := powE(wr)
		z := math.Pow(zra, we-wrPow)
		v := vRef * z
		dvde := v * math.Log(zra)
		dedt := dwe * (-1 / tc)
		dedtref := -(dwrPow * (-1 / tc))
		dedtc := dwe*(t/(tc*tc)) - dwrPow*(tRef/(tc*tc))
		return []float64{
			mul0(dvde, dedtc),
			vRef * (we - wrPow) * math.Pow(zra, we-wrPow-1),
			mul0(dvde, dedtref),
			z,
			mul0(dvde, dedt),
		}
	},
	limits: func(x, u []float64, corr [][]float64) (string, string) {
		inf := math.Inf(1)
		wsd := combinedSD([]float64{1, 0, 0, 0, -1}, u, corr)
		sdRef := combinedSD([]float64{1, 0, -1, 0, 0}, u, corr)
		return warnFirst(
			[2]any{nearEdge(x[0], u[0], 0, inf), "tc"},
			[2]any{nearEdge(x[1], u[1], 0, inf), "zra"},
			[2]any{nearEdge(x[2], u[2], 0, inf) || x[0]-x[2]-2*sdRef < 0, "t_ref"},
			[2]any{nearEdge(x[3], u[3], 0, inf), "v_ref"},
			[2]any{nearEdge(x[4], u[4], 0, inf) || x[0]-x[4]-2*wsd < 0, "t"},
		), ""
	},
}

// costaldV0 returns the COSTALD reference volume v0 and its derivative in w = 1-tr.
func costaldV0(w float64) (float64, float64) {
	w13 := math.Cbrt(w)
	v0 := (((1 + -1.52816*w13) + 1.43907*(w13*w13)) + -0.81446*w) + 0.190454*(w13*w)
	dv0 := -1.52816/(3*w13*w13) + 1.43907*2/(3*w13) + -0.81446 + 0.190454*4/3*w13
	return v0, dv0
}

// costaldVd returns vd and its derivative in tr.
func costaldVd(tr float64) (float64, float64) {
	tr2 := tr * tr
	n := ((-0.296123 + 0.386914*tr) + -0.0427258*tr2) + -0.0480645*(tr2*tr)
	dn := 0.386914 - 2*0.0427258*tr - 3*0.0480645*tr2
	den := tr - 1.00001
	return n / den, (dn*den - n) / (den * den)
}

var costaldSpec = chemSpec{
	names: []string{"tc", "v_star", "omega", "t"},
	plain: func(x []float64) (float64, error) { return CostaldVolume(x[0], x[1], x[2], x[3]) },
	grad: func(x []float64) []float64 {
		tc, vStar, omega, t := x[0], x[1], x[2], x[3]
		tr := t / tc
		v0, dv0 := costaldV0((tc - t) / tc)
		vd, dvd := costaldVd(tr)
		f := 1 - omega*vd
		dvdtr := vStar * (-dv0*f - v0*omega*dvd)
		return []float64{dvdtr * (-t / (tc * tc)), v0 * f, -vStar * v0 * vd, dvdtr / tc}
	},
	limits: func(x, u []float64, corr [][]float64) (string, string) {
		inf := math.Inf(1)
		tc, t := x[0], x[3]
		sd := combinedSD([]float64{-t / (tc * tc), 0, 0, 1 / tc}, u, corr)
		return warnFirst(
			[2]any{nearEdge(tc, u[0], 0, inf), "tc"},
			[2]any{nearEdge(x[1], u[1], 0, inf), "v_star"},
			[2]any{nearEdge(t/tc, sd, 0.25, 0.95) || nearEdge(t, u[3], 0, inf), "t"},
		), ""
	},
}

// RackettVolumeU is the uncertain form of RackettVolume.
func RackettVolumeU(tc, pc, zra, t Measured) (Result, error) { return rackettSpec.u(tc, pc, zra, t) }

// RackettVolumePropagate is the slice form of RackettVolumeU.
func RackettVolumePropagate(x, u []float64, corr [][]float64) (Result, error) {
	return rackettSpec.propagate(x, u, corr)
}

// RackettVolumeRefU is the uncertain form of RackettVolumeRef.
func RackettVolumeRefU(tc, zra, tRef, vRef, t Measured) (Result, error) {
	return rackettRefSpec.u(tc, zra, tRef, vRef, t)
}

// RackettVolumeRefPropagate is the slice form of RackettVolumeRefU.
func RackettVolumeRefPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return rackettRefSpec.propagate(x, u, corr)
}

// CostaldVolumeU is the uncertain form of CostaldVolume.
func CostaldVolumeU(tc, vStar, omega, t Measured) (Result, error) {
	return costaldSpec.u(tc, vStar, omega, t)
}

// CostaldVolumePropagate is the slice form of CostaldVolumeU.
func CostaldVolumePropagate(x, u []float64, corr [][]float64) (Result, error) {
	return costaldSpec.propagate(x, u, corr)
}

// dippr107Slope is the derivative of the DIPPR 107 form in t.
func dippr107Slope(b, c, d, e, t float64) float64 {
	u := c / t
	v := e / t
	sh := math.Sinh(u)
	ch := math.Cosh(v)
	ru, dru := 0.0, 0.0
	if !math.IsInf(sh, 0) {
		ru, dru = u/sh, (sh-u*math.Cosh(u))/(sh*sh)
	}
	rv, drv := 0.0, 0.0
	if !math.IsInf(ch, 0) {
		rv, drv = v/ch, (ch-v*math.Sinh(v))/(ch*ch)
	}
	return b*(2*ru*dru)*(-c/(t*t)) + d*(2*rv*drv)*(-e/(t*t))
}

// recordSlope returns the derivative of the record value in t and the lowest and highest
// t that the form adds to [Tmin, Tmax].
func recordSlope[T Float](r *Record[T], t float64) (slope, lo, hi float64) {
	a, b, c, d, e, f := r.Coefficients[0], r.Coefficients[1], r.Coefficients[2], r.Coefficients[3], r.Coefficients[4], r.Coefficients[5]
	lo, hi = r.Tmin, r.Tmax
	switch r.Form {
	case FormAntoine:
		dd := t + c
		p := math.Pow(10, a-b/dd)
		return p * math.Ln10 * b / (dd * dd), math.Max(lo, -c), hi
	case FormWagner25, FormWagner36:
		e3, e4 := 2.5, 5.0
		if r.Form == FormWagner36 {
			e3, e4 = 3.0, 6.0
		}
		tau := (e - t) / e
		s := ((a*tau + b*math.Pow(tau, 1.5)) + c*math.Pow(tau, e3)) + d*math.Pow(tau, e4)
		ds := ((a + 1.5*b*math.Sqrt(tau)) + (e3*c)*math.Pow(tau, e3-1)) + (e4*d)*math.Pow(tau, e4-1)
		p := f * math.Exp((e/t)*s)
		return p * (-(e/(t*t))*s - ds/t), lo, math.Min(hi, e)
	case FormDippr100, FormNasa7:
		return ((4*e*t+3*d)*t+2*c)*t + b, lo, hi
	case FormDippr101:
		y := math.Exp(((a + b/t) + c*math.Log(t)) + d*math.Pow(t, e))
		return y * ((-b/(t*t) + c/t) + (d*e)*math.Pow(t, e-1)), lo, hi
	case FormDippr102:
		q := (1 + c/t) + d/(t*t)
		dq := -c/(t*t) - (2*d)/(t*t*t)
		y := (a * math.Pow(t, b)) / q
		return y*b/t - y*dq/q, lo, hi
	case FormDippr104:
		t2 := t * t
		t4 := t2 * t2
		t9 := t4 * t4 * t
		return ((-b/t2 - (3*c)/t4) - (8*d)/t9) - (9*e)/(t9*t), lo, hi
	case FormDippr105:
		w := (c - t) / c
		y := a / math.Pow(b, 1+math.Pow(w, d))
		return y * math.Log(b) * d * math.Pow(w, d-1) / c, lo, math.Min(hi, c)
	case FormDippr106:
		w := (f - t) / f
		tr := t / f
		ex := ((b + c*tr) + d*(tr*tr)) + e*(tr*tr*tr)
		dex := ((c + 2*d*tr) + 3*e*(tr*tr)) / f
		y := a * math.Pow(w, ex)
		return y * (dex*math.Log(w) - ex/(f*w)), lo, math.Min(hi, f)
	case FormDippr107:
		return dippr107Slope(b, c, d, e, t), lo, hi
	default: // FormShomate
		s := t / 1000
		return (b + s*(2*c+3*s*d) - (2*e)/(s*s*s)) / 1000, lo, hi
	}
}

func recordSpec[T Float](r *Record[T]) chemSpec {
	var lo, hi float64
	return chemSpec{
		names: []string{"t"},
		plain: func(x []float64) (float64, error) {
			v, err := RecordEval(r, T(x[0]))
			return float64(v), err
		},
		grad: func(x []float64) []float64 {
			var s float64
			s, lo, hi = recordSlope(r, x[0])
			return []float64{s}
		},
		limits: func(x, u []float64, _ [][]float64) (string, string) {
			if nearEdge(x[0], u[0], math.Max(lo, 0), hi) {
				return "t", ""
			}
			return "", ""
		},
	}
}

// RecordEvalU is the uncertain form of RecordEval for the temperature t.
func RecordEvalU[T Float](record *Record[T], t Measured) (Result, error) {
	return recordSpec(record).u(t)
}

// RecordEvalPropagate is the slice form of RecordEvalU; x and u hold the temperature.
func RecordEvalPropagate[T Float](record *Record[T], x, u []float64, corr [][]float64) (Result, error) {
	return recordSpec(record).propagate(x, u, corr)
}

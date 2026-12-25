package chemprops

import "math"

// The density functions and the record evaluation of the first group.

const (
	rackettExponent    = 2.0 / 7.0
	rackettGasConstant = 8.31446261815324
)

// powE returns w^(2/7) and its slope in w; the slope is infinite at w = 0.
func powE(w float64) (pw, slope float64) {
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
		hit, okHit := c[0].(bool)
		name, okName := c[1].(string)
		if okHit && okName && hit {
			return name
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
func costaldV0(w float64) (v0, dv0 float64) {
	w13 := math.Cbrt(w)
	v0 = (((1 + -1.52816*w13) + 1.43907*(w13*w13)) + -0.81446*w) + 0.190454*(w13*w)
	dv0 = -1.52816/(3*w13*w13) + 1.43907*2/(3*w13) + -0.81446 + 0.190454*4/3*w13
	return v0, dv0
}

// costaldVd returns vd and its derivative in tr.
func costaldVd(tr float64) (vd, dvd float64) {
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

// slopeFunc returns the slope of one form in t, from the coefficients c, and the highest t
// that the form adds to the range of the record (+Inf for none). The lowest is lowFunc.
type slopeFunc func(c [8]float64, t float64) (slope, hi float64)

func wagnerSlope(e3, e4 float64) slopeFunc {
	return func(c [8]float64, t float64) (float64, float64) {
		a, b, cc, d, e, f := c[0], c[1], c[2], c[3], c[4], c[5]
		tau := (e - t) / e
		s := ((a*tau + b*math.Pow(tau, 1.5)) + cc*math.Pow(tau, e3)) + d*math.Pow(tau, e4)
		ds := ((a + 1.5*b*math.Sqrt(tau)) + (e3*cc)*math.Pow(tau, e3-1)) + (e4*d)*math.Pow(tau, e4-1)
		p := f * math.Exp((e/t)*s)
		return p * (-(e/(t*t))*s - ds/t), e
	}
}

func noEdge(f func(c [8]float64, t float64) float64) slopeFunc {
	return func(c [8]float64, t float64) (float64, float64) { return f(c, t), math.Inf(1) }
}

var recordSlopes = [...]slopeFunc{
	FormAntoine: func(c [8]float64, t float64) (float64, float64) {
		dd := t + c[2]
		p := math.Pow(10, c[0]-c[1]/dd)
		return p * math.Ln10 * c[1] / (dd * dd), math.Inf(1)
	},
	FormWagner25: wagnerSlope(2.5, 5),
	FormWagner36: wagnerSlope(3, 6),
	FormDippr100: noEdge(func(c [8]float64, t float64) float64 { return ((4*c[4]*t+3*c[3])*t+2*c[2])*t + c[1] }),
	FormDippr101: noEdge(func(c [8]float64, t float64) float64 {
		a, b, cc, d, e := c[0], c[1], c[2], c[3], c[4]
		y := math.Exp(((a + b/t) + cc*math.Log(t)) + d*math.Pow(t, e))
		return y * ((-b/(t*t) + cc/t) + (d*e)*math.Pow(t, e-1))
	}),
	FormDippr102: noEdge(func(c [8]float64, t float64) float64 {
		a, b, cc, d := c[0], c[1], c[2], c[3]
		q := (1 + cc/t) + d/(t*t)
		dq := -cc/(t*t) - (2*d)/(t*t*t)
		y := (a * math.Pow(t, b)) / q
		return y*b/t - y*dq/q
	}),
	FormDippr104: noEdge(func(c [8]float64, t float64) float64 {
		b, cc, d, e := c[1], c[2], c[3], c[4]
		t2 := t * t
		t4 := t2 * t2
		t9 := t4 * t4 * t
		return ((-b/t2 - (3*cc)/t4) - (8*d)/t9) - (9*e)/(t9*t)
	}),
	FormDippr105: func(c [8]float64, t float64) (float64, float64) {
		a, b, cc, d := c[0], c[1], c[2], c[3]
		w := (cc - t) / cc
		y := a / math.Pow(b, 1+math.Pow(w, d))
		return y * math.Log(b) * d * math.Pow(w, d-1) / cc, cc
	},
	FormDippr106: func(c [8]float64, t float64) (float64, float64) {
		a, b, cc, d, e, f := c[0], c[1], c[2], c[3], c[4], c[5]
		w := (f - t) / f
		tr := t / f
		ex := ((b + cc*tr) + d*(tr*tr)) + e*(tr*tr*tr)
		dex := ((cc + 2*d*tr) + 3*e*(tr*tr)) / f
		y := a * math.Pow(w, ex)
		return y * (dex*math.Log(w) - ex/(f*w)), f
	},
	FormDippr107: noEdge(func(c [8]float64, t float64) float64 { return dippr107Slope(c[1], c[2], c[3], c[4], t) }),
	FormNasa7:    noEdge(func(c [8]float64, t float64) float64 { return ((4*c[4]*t+3*c[3])*t+2*c[2])*t + c[1] }),
	FormShomate: noEdge(func(c [8]float64, t float64) float64 {
		s := t / 1000
		return (c[1] + s*(2*c[2]+3*s*c[3]) - (2*c[4])/(s*s*s)) / 1000
	}),
}

// recordSlope returns the derivative of the record value in t and the lowest and highest
// t that the form adds to [Tmin, Tmax].
func recordSlope[T Float](r *Record[T], t float64) (slope, lo, hi float64) {
	slope, edge := recordSlopes[r.Form](r.Coefficients, t)
	lo, hi = r.Tmin, math.Min(r.Tmax, edge)
	if r.Form == FormAntoine {
		lo = math.Max(lo, -r.Coefficients[2])
	}
	return slope, lo, hi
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

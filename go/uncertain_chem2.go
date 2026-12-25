package chemprops

import "math"

// The second group of uncertain functions: the 19 functions that follow the first
// group in the document order of docs/uncertainty-scope.md. The slopes and the
// limits mirror src/uncertain.rs and the Rust modules.

const (
	gasConstantR = 8.31446261815324
	atmPa        = 101325.0
)

var inf = math.Inf(1)

// pos warns for the first input with a lower range edge of 0 that is within 2 std_dev.
func pos(x, u []float64, names ...string) string {
	for i, n := range names {
		if n != "" && nearEdge(x[i], u[i], 0, inf) {
			return n
		}
	}
	return ""
}

var (
	lydersenPcSpec = chemSpec{
		names: []string{"mw", "sum"},
		plain: twoInputs(LydersenPc[float64]),
		grad: func(x []float64) []float64 {
			d := 0.34 + x[1]
			return []float64{atmPa / (d * d), -2.0 * atmPa * x[0] / (d * d * d)}
		},
		limits: func(x, u []float64, _ [][]float64) (string, string) {
			if math.Abs(0.34+x[1]) <= 2*u[1] {
				return "", "d = 0.34 + sum is within 2 std_dev of 0"
			}
			return pos(x, u, "mw", ""), ""
		},
	}
	lydersenVcSpec = sumSpec(LydersenVc[float64], constGrad(1e-6), sumLimit(-40))

	lorentzSpec = chemSpec{
		names: []string{"sigma_i", "sigma_j"},
		plain: twoInputs(LorentzSigma[float64]),
		grad:  func([]float64) []float64 { return []float64{0.5, 0.5} },
		limits: func(x, u []float64, _ [][]float64) (string, string) {
			return pos(x, u, "sigma_i", "sigma_j"), ""
		},
	}
	berthelotSpec = chemSpec{
		names: []string{"eps_i", "eps_j", "k_ij"},
		plain: func(x []float64) (float64, error) { return BerthelotEpsilon(x[0], x[1], x[2]) },
		grad: func(x []float64) []float64 {
			a, b, c := x[0], x[1], 1-x[2]
			return []float64{c * 0.5 * math.Sqrt(b/a), c * 0.5 * math.Sqrt(a/b), -math.Sqrt(a * b)}
		},
		limits: func(x, u []float64, _ [][]float64) (string, string) {
			if w := pos(x, u, "eps_i", "eps_j", ""); w != "" {
				return w, ""
			}
			if nearEdge(x[2], u[2], math.Inf(-1), 1) {
				return "k_ij", ""
			}
			return "", ""
		},
	}

	letsouSpec = chemSpec{
		names: []string{"tc", "pc", "omega", "mw", "t"},
		plain: func(x []float64) (float64, error) { return LetsouStielViscosity(x[0], x[1], x[2], x[3], x[4]) },
		grad: func(x []float64) []float64 {
			tc, pc, omega, mw, t := x[0], x[1], x[2], x[3], x[4]
			tr := t / tc
			tr2 := tr * tr
			e0 := ((1.5174 - 2.135*tr) + 0.75*tr2) * 1e-5
			e1 := ((4.2552 - 7.674*tr) + 3.4*tr2) * 1e-5
			d0 := (-2.135 + 1.5*tr) * 1e-5
			d1 := (-7.674 + 6.8*tr) * 1e-5
			xi := ((2173.424 * math.Pow(tc, 1.0/6.0)) / math.Sqrt(mw)) / math.Pow(pc, 2.0/3.0)
			eta := (e0 + omega*e1) / xi
			dn := (d0 + omega*d1) / xi
			return []float64{dn*(-t/(tc*tc)) - eta/(6.0*tc), eta * (2.0 / 3.0) / pc, e1 / xi, eta / (2.0 * mw), dn / tc}
		},
		limits: func(x, u []float64, _ [][]float64) (string, string) {
			return pos(x, u, "tc", "pc", "", "mw", "t"), ""
		},
	}
	chapmanSpec = chemSpec{
		names: []string{"mw", "sigma", "eps_k", "t"},
		plain: func(x []float64) (float64, error) { return ChapmanEnskogViscosity(x[0], x[1], x[2], x[3]) },
		grad: func(x []float64) []float64 {
			mw, sigma, epsK, t := x[0], x[1], x[2], x[3]
			ts := t / epsK
			om := (1.16145*math.Pow(ts, -0.14874) + 0.52487*math.Exp(-0.77320*ts)) + 2.16178*math.Exp(-2.43787*ts)
			dom := ((-0.14874*1.16145)*math.Pow(ts, -1.14874) +
				(-0.77320*0.52487)*math.Exp(-0.77320*ts)) +
				(-2.43787*2.16178)*math.Exp(-2.43787*ts)
			eta := (2.669e-6 * math.Sqrt(mw*t)) / ((sigma * sigma) * om)
			r := dom / om
			return []float64{eta / (2.0 * mw), -2.0 * eta / sigma, eta * r * t / (epsK * epsK), eta * (1.0/(2.0*t) - r/epsK)}
		},
		limits: func(x, u []float64, _ [][]float64) (string, string) {
			return pos(x, u, "mw", "sigma", "eps_k", "t"), ""
		},
	}
	satoSpec = chemSpec{
		names: []string{"tc", "tb", "mw", "t"},
		plain: func(x []float64) (float64, error) { return SatoRiedelConductivity(x[0], x[1], x[2], x[3]) },
		grad: func(x []float64) []float64 {
			tc, tb, mw, t := x[0], x[1], x[2], x[3]
			e := 2.0 / 3.0
			w := (tc - t) / tc
			wb := (tc - tb) / tc
			a := 3.0 + 20.0*math.Pow(w, e)
			b := 3.0 + 20.0*math.Pow(wb, e)
			k := ((1.11 / math.Sqrt(mw)) * a) / b
			da := 20.0 * e * math.Pow(w, e-1.0)
			db := 20.0 * e * math.Pow(wb, e-1.0)
			ka := k / a * da
			kb := k / b * db
			return []float64{(ka*t - kb*tb) / (tc * tc), kb / tc, -k / (2.0 * mw), -ka / tc}
		},
		limits: func(x, u []float64, r [][]float64) (string, string) {
			if w := pos(x, u, "tc", "tb", "mw", "t"); w != "" {
				return w, ""
			}
			if x[0]-x[3] <= 2*combinedSD([]float64{1, 0, 0, -1}, u, r) {
				return "t", ""
			}
			if x[0]-x[1] <= 2*combinedSD([]float64{1, -1, 0, 0}, u, r) {
				return "tb", ""
			}
			return "", ""
		},
	}
	euckenSpec = euckenSpecOf(EuckenConductivity[float64], func(mw, cv, eta float64) []float64 {
		k := (eta * (cv + 2.25*gasConstantR)) / (mw * 1e-3)
		return []float64{-k / mw, eta / (mw * 1e-3), k / eta}
	})
	euckenModSpec = euckenSpecOf(EuckenModifiedConductivity[float64], func(mw, cv, eta float64) []float64 {
		k := (eta * (1.32*cv + 1.77*gasConstantR)) / (mw * 1e-3)
		return []float64{-k / mw, (eta * 1.32) / (mw * 1e-3), k / eta}
	})

	antoinePSpec = chemSpec{
		names: []string{"a", "b", "c", "t"},
		plain: func(x []float64) (float64, error) { return AntoinePressure(x[0], x[1], x[2], x[3]) },
		grad: func(x []float64) []float64 {
			a, b, c, t := x[0], x[1], x[2], x[3]
			d := t + c
			k := math.Pow(10, a-b/d) * math.Ln10
			return []float64{k, -k / d, (k * b) / (d * d), (k * b) / (d * d)}
		},
		limits: func(x, u []float64, r [][]float64) (string, string) {
			sdD := combinedSD([]float64{0, 0, 1, 1}, u, r)
			if nearEdge(x[3], u[3], 0, inf) || nearEdge(x[3]+x[2], sdD, 0, inf) {
				return "t", ""
			}
			return "", ""
		},
	}
	antoineTSpec = chemSpec{
		names: []string{"a", "b", "c", "p"},
		plain: func(x []float64) (float64, error) { return AntoineTemperature(x[0], x[1], x[2], x[3]) },
		grad: func(x []float64) []float64 {
			a, b, p := x[0], x[1], x[3]
			s := a - math.Log10(p)
			q := b / s
			return []float64{-q / s, 1.0 / s, -1.0, q / (s * p * math.Ln10)}
		},
		limits: func(x, u []float64, r [][]float64) (string, string) {
			s := x[0] - math.Log10(x[3])
			sdS := combinedSD([]float64{1, 0, 0, -1.0 / (x[3] * math.Ln10)}, u, r)
			if math.Abs(s) <= 2*sdS {
				return "", "a - log10(p) is within 2 standard deviations of 0: the slope is not finite"
			}
			if nearEdge(x[3], u[3], 0, inf) {
				return "p", ""
			}
			if math.Abs(x[1]) <= 2*u[1] {
				return "b", ""
			}
			return "", ""
		},
	}
)

func euckenSpecOf(plain func(mw, cv, eta float64) (float64, error), grad func(mw, cv, eta float64) []float64) chemSpec {
	return chemSpec{
		names: []string{"mw", "cv", "eta"},
		plain: func(x []float64) (float64, error) { return plain(x[0], x[1], x[2]) },
		grad:  func(x []float64) []float64 { return grad(x[0], x[1], x[2]) },
		limits: func(x, u []float64, _ [][]float64) (string, string) {
			return pos(x, u, "mw", "cv", "eta"), ""
		},
	}
}

func leeKeslerTermsD(tr float64) (f0, f1, d0, d1 float64) {
	lnTr := math.Log(tr)
	tr6 := math.Pow(tr, 6.0)
	f0 = ((5.92714 - 6.09648/tr) - 1.28862*lnTr) + 0.169_347*tr6
	f1 = ((15.2518 - 15.6875/tr) - 13.4721*lnTr) + 0.43577*tr6
	tr5 := math.Pow(tr, 5.0)
	d0 = ((6.09648 / (tr * tr)) - 1.28862/tr) + (6.0*0.169_347)*tr5
	d1 = ((15.6875 / (tr * tr)) - 13.4721/tr) + (6.0*0.43577)*tr5
	return
}

func pressureGrad(x []float64, dlnpDtr, dlnpDomega, p float64) []float64 {
	tc, t := x[0], x[3]
	return []float64{p * dlnpDtr * (-t / (tc * tc)), p / x[1], p * dlnpDomega, p * dlnpDtr / tc}
}

// pressureLimits is the limit function of the two pressure correlations.
func pressureLimits(x, u []float64, r [][]float64) (bad, edge string) {
	if w := pos(x, u, "tc", "pc", "", ""); w != "" {
		return w, ""
	}
	sdGap := combinedSD([]float64{-1, 0, 0, 1}, u, r)
	if nearEdge(x[3], u[3], 0, inf) || nearEdge(x[3]-x[0], sdGap, math.Inf(-1), 0) {
		return "t", ""
	}
	return "", ""
}

var (
	leeKeslerPSpec = chemSpec{
		names: []string{"tc", "pc", "omega", "t"},
		plain: func(x []float64) (float64, error) { return LeeKeslerPressure(x[0], x[1], x[2], x[3]) },
		grad: func(x []float64) []float64 {
			f0, f1, d0, d1 := leeKeslerTermsD(x[3] / x[0])
			p := x[1] * math.Exp(f0+x[2]*f1)
			return pressureGrad(x, d0+x[2]*d1, f1, p)
		},
		limits: pressureLimits,
	}
	ambroseSpec = chemSpec{
		names: []string{"tc", "pc", "omega", "t"},
		plain: func(x []float64) (float64, error) { return AmbroseWaltonPressure(x[0], x[1], x[2], x[3]) },
		grad: func(x []float64) []float64 {
			tc, pc, omega, t := x[0], x[1], x[2], x[3]
			tr := t / tc
			tau := (tc - t) / tc
			p15 := math.Pow(tau, 1.5)
			p25 := math.Pow(tau, 2.5)
			p5 := math.Pow(tau, 5.0)
			rows := [3][4]float64{
				{-5.97616, 1.29874, -0.60394, -1.06841},
				{-5.03365, 1.11505, -5.41217, -7.46628},
				{-0.64771, 2.41539, -4.26979, 3.25259},
			}
			var g, dg [3]float64
			for i, q := range rows {
				num := ((q[0]*tau + q[1]*p15) + q[2]*p25) + q[3]*p5
				dnum := ((q[0] + 1.5*q[1]*math.Sqrt(tau)) + 2.5*q[2]*p15) + 5.0*q[3]*math.Pow(tau, 4.0)
				g[i] = num / tr
				dg[i] = -dnum/tr - num/(tr*tr)
			}
			p := pc * math.Exp((g[0]+omega*g[1])+(omega*omega)*g[2])
			return pressureGrad(x, (dg[0]+omega*dg[1])+(omega*omega)*dg[2], g[1]+2.0*omega*g[2], p)
		},
		limits: pressureLimits,
	}
	acentricSpec = chemSpec{
		names: []string{"pc", "psat"},
		plain: twoInputs(AcentricFactor[float64]),
		grad: func(x []float64) []float64 {
			return []float64{1.0 / (x[0] * math.Ln10), -1.0 / (x[1] * math.Ln10)}
		},
		limits: func(x, u []float64, _ [][]float64) (string, string) {
			return pos(x, u, "pc", "psat"), ""
		},
	}
	leeKeslerAcSpec = chemSpec{
		names: []string{"tc", "pc", "tb"},
		plain: func(x []float64) (float64, error) { return LeeKeslerAcentric(x[0], x[1], x[2]) },
		grad: func(x []float64) []float64 {
			tc, pc, tb := x[0], x[1], x[2]
			f0, f1, d0, d1 := leeKeslerTermsD(tb / tc)
			omega := (math.Log(atmPa/pc) - f0) / f1
			dth := -(d0 + omega*d1) / f1
			return []float64{dth * (-tb / (tc * tc)), -1.0 / (pc * f1), dth / tc}
		},
		limits: func(x, u []float64, r [][]float64) (string, string) {
			_, f1, _, d1 := leeKeslerTermsD(x[2] / x[0])
			sdF1 := combinedSD([]float64{d1 * (-x[2] / (x[0] * x[0])), 0, d1 / x[0]}, u, r)
			if math.Abs(f1) <= 2*sdF1 {
				return "", "f1(tb / tc) is within 2 standard deviations of 0: the slope is not finite"
			}
			return boilingWarning(x, u, r), ""
		},
	}
)

// boilingWarning is the warning of the functions of tc, pc and tb.
func boilingWarning(x, u []float64, r [][]float64) string {
	if w := pos(x, u, "tc", "pc", ""); w != "" {
		return w
	}
	gap := combinedSD([]float64{-1, 0, 1}, u, r)
	if nearEdge(x[2], u[2], 0, inf) || nearEdge(x[2]-x[0], gap, math.Inf(-1), 0) {
		return "tb"
	}
	return ""
}

var (
	watsonSpec = chemSpec{
		names: []string{"tc", "t_ref", "h_ref", "n", "t"},
		plain: func(x []float64) (float64, error) { return WatsonEnthalpy(x[0], x[1], x[2], x[3], x[4]) },
		grad: func(x []float64) []float64 {
			tc, tRef, hRef, n, t := x[0], x[1], x[2], x[3], x[4]
			w := (tc - t) / (tc - tRef)
			h := hRef * math.Pow(w, n)
			return []float64{h * n * (1.0/(tc-t) - 1.0/(tc-tRef)), (h * n) / (tc - tRef), h / hRef, h * math.Log(w), -(h * n) / (tc - t)}
		},
		limits: func(x, u []float64, r [][]float64) (string, string) {
			gapRef := combinedSD([]float64{-1, 1, 0, 0, 0}, u, r)
			gapT := combinedSD([]float64{-1, 0, 0, 0, 1}, u, r)
			if pos(x, u, "tc", "", "", "", "") != "" {
				return "tc", ""
			}
			if nearEdge(x[1], u[1], 0, inf) || nearEdge(x[1]-x[0], gapRef, math.Inf(-1), 0) {
				return "t_ref", ""
			}
			if w := pos(x, u, "", "", "h_ref", "n", ""); w != "" {
				return w, ""
			}
			if nearEdge(x[4], u[4], 0, inf) || nearEdge(x[4]-x[0], gapT, math.Inf(-1), 0) {
				return "t", ""
			}
			return "", ""
		},
	}
	pitzerSpec = chemSpec{
		names: []string{"tc", "omega", "t"},
		plain: func(x []float64) (float64, error) { return PitzerEnthalpy(x[0], x[1], x[2]) },
		grad: func(x []float64) []float64 {
			tc, omega, t := x[0], x[1], x[2]
			w := (tc - t) / tc
			s := 7.08*math.Pow(w, 0.354) + (10.95*omega)*math.Pow(w, 0.456)
			ds := (7.08*0.354)*math.Pow(w, 0.354-1.0) + ((10.95*omega)*0.456)*math.Pow(w, 0.456-1.0)
			return []float64{
				gasConstantR*s + (gasConstantR*tc)*ds*(t/(tc*tc)),
				(gasConstantR * tc) * 10.95 * math.Pow(w, 0.456),
				-gasConstantR * ds,
			}
		},
		limits: func(x, u []float64, r [][]float64) (string, string) {
			if pos(x, u, "tc", "", "") != "" {
				return "tc", ""
			}
			gap := combinedSD([]float64{-1, 0, 1}, u, r)
			if nearEdge(x[2], u[2], 0, inf) || nearEdge(x[2]-x[0], gap, math.Inf(-1), 0) {
				return "t", ""
			}
			return "", ""
		},
	}
	riedelSpec = chemSpec{
		names: []string{"tc", "pc", "tb"},
		plain: func(x []float64) (float64, error) { return RiedelEnthalpy(x[0], x[1], x[2]) },
		grad: func(x []float64) []float64 {
			tc, pc, tb := x[0], x[1], x[2]
			d := 0.930 - tb/tc
			a := math.Log(pc/1e5) - 1.013
			h := ((1.093 * gasConstantR) * tb * a) / d
			return []float64{-(h / d) * (tb / (tc * tc)), ((1.093 * gasConstantR) * tb) / (d * pc), h/tb + h/(d*tc)}
		},
		limits: func(x, u []float64, r [][]float64) (string, string) {
			d := 0.930 - x[2]/x[0]
			sdD := combinedSD([]float64{x[2] / (x[0] * x[0]), 0, -1 / x[0]}, u, r)
			if math.Abs(d) <= 2*sdD {
				return "", "0.930 - tb / tc is within 2 standard deviations of 0: the slope is not finite"
			}
			return boilingWarning(x, u, r), ""
		},
	}
	chenSpec = chemSpec{
		names: []string{"tc", "pc", "tb"},
		plain: func(x []float64) (float64, error) { return ChenEnthalpy(x[0], x[1], x[2]) },
		grad: func(x []float64) []float64 {
			tc, pc, tb := x[0], x[1], x[2]
			tbr := tb / tc
			d := 1.07 - tbr
			num := (3.978*tbr - 3.958) + 1.555*math.Log(pc/1e5)
			h := (gasConstantR * tb * num) / d
			return []float64{
				(gasConstantR * tb) * (-(3.978*tb)/(tc*tc*d) - (num*tb)/(tc*tc*d*d)),
				((gasConstantR * tb) * 1.555) / (pc * d),
				h/tb + (gasConstantR*tb)*(3.978/(tc*d)) + h/(d*tc),
			}
		},
		limits: func(x, u []float64, r [][]float64) (string, string) { return boilingWarning(x, u, r), "" },
	}
)

// LydersenPcU is the uncertain form of LydersenPc.
func LydersenPcU(mw, sum Measured) (Result, error) { return lydersenPcSpec.u(mw, sum) }

// LydersenPcPropagate is the lower-level form of LydersenPcU.
func LydersenPcPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return lydersenPcSpec.propagate(x, u, corr)
}

// LydersenVcU is the uncertain form of LydersenVc.
func LydersenVcU(sum Measured) (Result, error) { return lydersenVcSpec.u(sum) }

// LydersenVcPropagate is the lower-level form of LydersenVcU.
func LydersenVcPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return lydersenVcSpec.propagate(x, u, corr)
}

// LorentzSigmaU is the uncertain form of LorentzSigma.
func LorentzSigmaU(sigmaI, sigmaJ Measured) (Result, error) { return lorentzSpec.u(sigmaI, sigmaJ) }

// LorentzSigmaPropagate is the lower-level form of LorentzSigmaU.
func LorentzSigmaPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return lorentzSpec.propagate(x, u, corr)
}

// BerthelotEpsilonU is the uncertain form of BerthelotEpsilon.
func BerthelotEpsilonU(epsI, epsJ, kIJ Measured) (Result, error) {
	return berthelotSpec.u(epsI, epsJ, kIJ)
}

// BerthelotEpsilonPropagate is the lower-level form of BerthelotEpsilonU.
func BerthelotEpsilonPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return berthelotSpec.propagate(x, u, corr)
}

// LetsouStielViscosityU is the uncertain form of LetsouStielViscosity.
func LetsouStielViscosityU(tc, pc, omega, mw, t Measured) (Result, error) {
	return letsouSpec.u(tc, pc, omega, mw, t)
}

// LetsouStielViscosityPropagate is the lower-level form of LetsouStielViscosityU.
func LetsouStielViscosityPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return letsouSpec.propagate(x, u, corr)
}

// ChapmanEnskogViscosityU is the uncertain form of ChapmanEnskogViscosity.
func ChapmanEnskogViscosityU(mw, sigma, epsK, t Measured) (Result, error) {
	return chapmanSpec.u(mw, sigma, epsK, t)
}

// ChapmanEnskogViscosityPropagate is the lower-level form of ChapmanEnskogViscosityU.
func ChapmanEnskogViscosityPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return chapmanSpec.propagate(x, u, corr)
}

// SatoRiedelConductivityU is the uncertain form of SatoRiedelConductivity.
func SatoRiedelConductivityU(tc, tb, mw, t Measured) (Result, error) {
	return satoSpec.u(tc, tb, mw, t)
}

// SatoRiedelConductivityPropagate is the lower-level form of SatoRiedelConductivityU.
func SatoRiedelConductivityPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return satoSpec.propagate(x, u, corr)
}

// EuckenConductivityU is the uncertain form of EuckenConductivity.
func EuckenConductivityU(mw, cv, eta Measured) (Result, error) { return euckenSpec.u(mw, cv, eta) }

// EuckenConductivityPropagate is the lower-level form of EuckenConductivityU.
func EuckenConductivityPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return euckenSpec.propagate(x, u, corr)
}

// EuckenModifiedConductivityU is the uncertain form of EuckenModifiedConductivity.
func EuckenModifiedConductivityU(mw, cv, eta Measured) (Result, error) {
	return euckenModSpec.u(mw, cv, eta)
}

// EuckenModifiedConductivityPropagate is the lower-level form of EuckenModifiedConductivityU.
func EuckenModifiedConductivityPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return euckenModSpec.propagate(x, u, corr)
}

// AntoinePressureU is the uncertain form of AntoinePressure.
func AntoinePressureU(a, b, c, t Measured) (Result, error) { return antoinePSpec.u(a, b, c, t) }

// AntoinePressurePropagate is the lower-level form of AntoinePressureU.
func AntoinePressurePropagate(x, u []float64, corr [][]float64) (Result, error) {
	return antoinePSpec.propagate(x, u, corr)
}

// AntoineTemperatureU is the uncertain form of AntoineTemperature.
func AntoineTemperatureU(a, b, c, p Measured) (Result, error) { return antoineTSpec.u(a, b, c, p) }

// AntoineTemperaturePropagate is the lower-level form of AntoineTemperatureU.
func AntoineTemperaturePropagate(x, u []float64, corr [][]float64) (Result, error) {
	return antoineTSpec.propagate(x, u, corr)
}

// LeeKeslerPressureU is the uncertain form of LeeKeslerPressure.
func LeeKeslerPressureU(tc, pc, omega, t Measured) (Result, error) {
	return leeKeslerPSpec.u(tc, pc, omega, t)
}

// LeeKeslerPressurePropagate is the lower-level form of LeeKeslerPressureU.
func LeeKeslerPressurePropagate(x, u []float64, corr [][]float64) (Result, error) {
	return leeKeslerPSpec.propagate(x, u, corr)
}

// AmbroseWaltonPressureU is the uncertain form of AmbroseWaltonPressure.
func AmbroseWaltonPressureU(tc, pc, omega, t Measured) (Result, error) {
	return ambroseSpec.u(tc, pc, omega, t)
}

// AmbroseWaltonPressurePropagate is the lower-level form of AmbroseWaltonPressureU.
func AmbroseWaltonPressurePropagate(x, u []float64, corr [][]float64) (Result, error) {
	return ambroseSpec.propagate(x, u, corr)
}

// AcentricFactorU is the uncertain form of AcentricFactor.
func AcentricFactorU(pc, psat Measured) (Result, error) { return acentricSpec.u(pc, psat) }

// AcentricFactorPropagate is the lower-level form of AcentricFactorU.
func AcentricFactorPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return acentricSpec.propagate(x, u, corr)
}

// LeeKeslerAcentricU is the uncertain form of LeeKeslerAcentric.
func LeeKeslerAcentricU(tc, pc, tb Measured) (Result, error) { return leeKeslerAcSpec.u(tc, pc, tb) }

// LeeKeslerAcentricPropagate is the lower-level form of LeeKeslerAcentricU.
func LeeKeslerAcentricPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return leeKeslerAcSpec.propagate(x, u, corr)
}

// WatsonEnthalpyU is the uncertain form of WatsonEnthalpy.
func WatsonEnthalpyU(tc, tRef, hRef, n, t Measured) (Result, error) {
	return watsonSpec.u(tc, tRef, hRef, n, t)
}

// WatsonEnthalpyPropagate is the lower-level form of WatsonEnthalpyU.
func WatsonEnthalpyPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return watsonSpec.propagate(x, u, corr)
}

// PitzerEnthalpyU is the uncertain form of PitzerEnthalpy.
func PitzerEnthalpyU(tc, omega, t Measured) (Result, error) { return pitzerSpec.u(tc, omega, t) }

// PitzerEnthalpyPropagate is the lower-level form of PitzerEnthalpyU.
func PitzerEnthalpyPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return pitzerSpec.propagate(x, u, corr)
}

// RiedelEnthalpyU is the uncertain form of RiedelEnthalpy.
func RiedelEnthalpyU(tc, pc, tb Measured) (Result, error) { return riedelSpec.u(tc, pc, tb) }

// RiedelEnthalpyPropagate is the lower-level form of RiedelEnthalpyU.
func RiedelEnthalpyPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return riedelSpec.propagate(x, u, corr)
}

// ChenEnthalpyU is the uncertain form of ChenEnthalpy.
func ChenEnthalpyU(tc, pc, tb Measured) (Result, error) { return chenSpec.u(tc, pc, tb) }

// ChenEnthalpyPropagate is the lower-level form of ChenEnthalpyU.
func ChenEnthalpyPropagate(x, u []float64, corr [][]float64) (Result, error) {
	return chenSpec.propagate(x, u, corr)
}

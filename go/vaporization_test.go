package chemprops

import (
	"io/fs"
	"math"
	"regexp"
	"strings"
	"testing"
)

// Given both fixture types, when vaporization methods run, then every oracle value and named error matches.
func TestWatsonEnthalpyPitzerEnthalpyRiedelEnthalpyChenEnthalpyReplay(t *testing.T) {
	vaporizationReplay[float64](t)
	vaporizationReplay[float32](t)
}

func vaporizationReplay[T Float](t *testing.T) {
	field := func(c replayCase, n string) T { return T(c.get(t, n)[0]) }
	checkReplays(t, []portReplay[T]{
		{"watson_enthalpy", 30, 22, func(c replayCase, at T, _ []T) ([]T, error) {
			return scalar(WatsonEnthalpy(field(c, "tc"), field(c, "t_ref"), field(c, "h_ref"), field(c, "n"), at))
		}},
		{"pitzer_enthalpy", 20, 12, func(c replayCase, at T, _ []T) ([]T, error) {
			return scalar(PitzerEnthalpy(field(c, "tc"), field(c, "omega"), at))
		}},
		{"riedel_enthalpy", 22, 16, func(c replayCase, _ T, x []T) ([]T, error) {
			return scalar(RiedelEnthalpy(field(c, "tc"), field(c, "pc"), x[0]))
		}},
		{"chen_enthalpy", 22, 13, func(c replayCase, _ T, x []T) ([]T, error) {
			return scalar(ChenEnthalpy(field(c, "tc"), field(c, "pc"), x[0]))
		}},
	})
}

// Given invented inputs, when temperature reaches reference or critical points, then endpoint identities hold.
func TestWatsonEnthalpyPitzerEnthalpyEndpointsAndOrder(t *testing.T) {
	vaporizationProperties[float64](t)
	vaporizationProperties[float32](t)
}

func vaporizationProperties[T Float](t *testing.T) {
	for _, point := range [][2]T{{300, 3e4}, {560, 0}} {
		h, e := WatsonEnthalpy(T(560), T(300), T(3e4), T(0.38), point[0])
		require(t, e == nil && h == point[1], h, e)
	}
	h, e := PitzerEnthalpy(T(560), T(0.3), T(560))
	require(t, e == nil && h == 0, h, e)
	last := math.Inf(1)
	for _, at := range []T{200, 300, 400, 500, 559} {
		h, e2 := PitzerEnthalpy(T(560), T(0.3), at)
		require(t, e2 == nil && float64(h) < last, h, e2)
		last = float64(h)
	}
	r, e := RiedelEnthalpy(T(500), T(4.5e6), T(300))
	c, d := ChenEnthalpy(T(500), T(4.5e6), T(300))
	require(t, e == nil && d == nil && math.Abs(float64(r-c)) <= 0.05*math.Min(float64(r), float64(c)), r, c, e, d)
}

// Given float32 inputs, when widened before computation, then all four methods return rounded float64 values.
func TestWatsonEnthalpyPitzerEnthalpyRiedelEnthalpyChenEnthalpyRounding(t *testing.T) {
	for _, at := range []float32{300, 400, 555.5} {
		n, w := float32(0.38), float32(0.3)
		a, e := WatsonEnthalpy(float32(560), 300, 3e4, n, at)
		b, d := WatsonEnthalpy(560., 300, 3e4, float64(n), float64(at))
		rounded(t, a, e, b, d)
		a, e = PitzerEnthalpy(float32(560), w, at)
		b, d = PitzerEnthalpy(560., float64(w), float64(at))
		rounded(t, a, e, b, d)
		for i, f := range []func(float32, float32, float32) (float32, error){RiedelEnthalpy[float32], ChenEnthalpy[float32]} {
			a, e = f(560, 4.5e6, 300)
			b, d = []func(float64, float64, float64) (float64, error){RiedelEnthalpy[float64], ChenEnthalpy[float64]}[i](560, 4.5e6, 300)
			rounded(t, a, e, b, d)
		}
	}
}

// Given competing invalid inputs, when evaluated, then validation stops in signature order.
func TestWatsonEnthalpyPitzerEnthalpyRiedelEnthalpyChenEnthalpyInputChecks(t *testing.T) {
	nan := math.NaN()
	for i, a := range [][5]float64{{0, nan, nan, nan, nan}, {560, 0, nan, nan, nan}, {560, 560, nan, nan, nan}, {560, 300, 0, nan, nan}, {560, 300, 3e4, 0, nan}, {560, 300, 3e4, 0.38, 0}, {560, 300, 3e4, 0.38, 561}} {
		_, e := WatsonEnthalpy(a[0], a[1], a[2], a[3], a[4])
		requireInput(t, e, []string{"tc", "t_ref", "t_ref", "h_ref", "n", "t", "t"}[i])
	}
	for i, a := range [][3]float64{{0, nan, 0}, {560, nan, 0}, {560, 0.3, 0}, {560, 0.3, 561}} {
		_, e := PitzerEnthalpy(a[0], a[1], a[2])
		requireInput(t, e, []string{"tc", "omega", "t", "t"}[i])
	}
	for _, f := range []func(float64, float64, float64) (float64, error){RiedelEnthalpy[float64], ChenEnthalpy[float64]} {
		for i, a := range [][3]float64{{0, nan, nan}, {560, 0, nan}, {560, 4.5e6, 0}, {560, 4.5e6, 560}} {
			_, e := f(a[0], a[1], a[2])
			requireInput(t, e, []string{"tc", "pc", "tb", "tb"}[i])
		}
	}
}

// rustOnlyBatch reports the batch names, which exist in the Rust crate only.
func rustOnlyBatch(name string) bool {
	return name == "BatchError" || name == "batch_kernel" || strings.HasSuffix(name, "_batch")
}

// pendingGo lists, by exact name, the Rust functions for uncertain numbers (_u, _propagate) that Go does not have yet.
// The Go row for uncertain numbers empties it.
var pendingGo = []string{
	"acentric_factor_propagate",
	"acentric_factor_u",
	"ambrose_walton_pressure_propagate",
	"ambrose_walton_pressure_u",
	"antoine_pressure_propagate",
	"antoine_pressure_u",
	"antoine_temperature_propagate",
	"antoine_temperature_u",
	"chen_enthalpy_propagate",
	"chen_enthalpy_u",
	"eucken_conductivity_propagate",
	"eucken_conductivity_u",
	"eucken_modified_conductivity_propagate",
	"eucken_modified_conductivity_u",
	"lee_kesler_acentric_propagate",
	"lee_kesler_acentric_u",
	"lee_kesler_pressure_propagate",
	"lee_kesler_pressure_u",
	"pitzer_enthalpy_propagate",
	"pitzer_enthalpy_u",
	"record_eval_propagate",
	"record_eval_u",
	"riedel_enthalpy_propagate",
	"riedel_enthalpy_u",
	"watson_enthalpy_propagate",
	"watson_enthalpy_u",
	"cg_omega_propagate",
	"cg_omega_u",
	"cg_pc_propagate",
	"cg_pc_u",
	"cg_tb_propagate",
	"cg_tb_u",
	"cg_tc_propagate",
	"cg_tc_u",
	"cg_tm_propagate",
	"cg_tm_u",
	"cg_vc_propagate",
	"cg_vc_u",
	"chapman_enskog_viscosity_propagate",
	"chapman_enskog_viscosity_u",
	"costald_volume_propagate",
	"costald_volume_u",
	"joback_gf_propagate",
	"joback_gf_u",
	"joback_hf_propagate",
	"joback_hf_u",
	"joback_hfus_propagate",
	"joback_hfus_u",
	"joback_hvap_propagate",
	"joback_hvap_u",
	"joback_pc_propagate",
	"joback_pc_u",
	"joback_tb_propagate",
	"joback_tb_u",
	"joback_tc_propagate",
	"joback_tc_u",
	"joback_tm_propagate",
	"joback_tm_u",
	"joback_vc_propagate",
	"joback_vc_u",
	"letsou_stiel_viscosity_propagate",
	"letsou_stiel_viscosity_u",
	"lydersen_pc_propagate",
	"lydersen_pc_u",
	"lydersen_tc_propagate",
	"lydersen_tc_u",
	"lydersen_vc_propagate",
	"lydersen_vc_u",
	"rackett_volume_propagate",
	"rackett_volume_ref_propagate",
	"rackett_volume_ref_u",
	"rackett_volume_u",
	"sato_riedel_conductivity_propagate",
	"sato_riedel_conductivity_u",
}

// pendingGoHas reports whether name is in pendingGo.
func pendingGoHas(name string) bool {
	for _, p := range pendingGo {
		if p == name {
			return true
		}
	}
	return false
}

// isNotFunctionExport reports whether a Rust root export is a type, a constant or a batch name.
func isNotFunctionExport(name string) bool {
	return name == "Error" || name == "Float" || name == "ExactNumber" || name == "Fraction" || name == "Compound" || name == "Form" || name == "Record" || name == "INCHIKEY_LEN" || rustOnlyBatch(name)
}

// checkPendingSeen fails for a pendingGo name that is no longer a Rust export.
func checkPendingSeen(t *testing.T, pendingSeen map[string]bool) {
	t.Helper()
	for _, name := range pendingGo {
		if !pendingSeen[name] {
			t.Errorf("pendingGo name %s is not a Rust export", name)
		}
	}
}

// Given Rust root exports, when compared with callable Go ports, then the function sets are equal.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	data := repoFile(t, "src/lib.rs")
	ports := map[string]any{
		"is_inchikey": IsInchikey,
		"cg_tc":       CgTc[float64], "cg_pc": CgPc[float64], "cg_vc": CgVc[float64], "cg_tb": CgTb[float64], "cg_tm": CgTm[float64], "cg_omega": CgOmega[float64],
		"rackett_volume": RackettVolume[float64], "rackett_volume_ref": RackettVolumeRef[float64], "costald_volume": CostaldVolume[float64],
		"dippr_100": Dippr100[float64], "dippr_101": Dippr101[float64], "dippr_102": Dippr102[float64], "dippr_104": Dippr104[float64], "dippr_105": Dippr105[float64], "dippr_106": Dippr106[float64], "dippr_107": Dippr107[float64],
		"group_sum": GroupSum[float64],
		"joback_tb": JobackTb[float64], "joback_tm": JobackTm[float64], "joback_tc": JobackTc[float64], "joback_pc": JobackPc[float64], "joback_vc": JobackVc[float64], "joback_hf": JobackHf[float64], "joback_gf": JobackGf[float64], "joback_hvap": JobackHvap[float64], "joback_hfus": JobackHfus[float64], "joback_cp": JobackCp[float64], "joback_viscosity": JobackViscosity[float64],
		"lydersen_tc": LydersenTc[float64], "lydersen_pc": LydersenPc[float64], "lydersen_vc": LydersenVc[float64],
		"nasa7_cp_r": Nasa7CpR[float64], "nasa7_h_rt": Nasa7HRt[float64], "nasa7_s_r": Nasa7SR[float64], "nasa9_cp_r": Nasa9CpR[float64], "nasa9_h_rt": Nasa9HRt[float64], "nasa9_s_r": Nasa9SR[float64],
		"shomate_cp": ShomateCp[float64], "shomate_enthalpy": ShomateEnthalpy[float64], "shomate_entropy": ShomateEntropy[float64],
		"letsou_stiel_viscosity": LetsouStielViscosity[float64], "chapman_enskog_viscosity": ChapmanEnskogViscosity[float64], "sato_riedel_conductivity": SatoRiedelConductivity[float64], "eucken_conductivity": EuckenConductivity[float64], "eucken_modified_conductivity": EuckenModifiedConductivity[float64],
		"antoine_pressure": AntoinePressure[float64], "antoine_temperature": AntoineTemperature[float64], "wagner_pressure": WagnerPressure[float64], "wagner36_pressure": Wagner36Pressure[float64],
		"parse_record": ParseRecord[float64], "record_eval": RecordEval[float64],
		"lee_kesler_pressure": LeeKeslerPressure[float64], "ambrose_walton_pressure": AmbroseWaltonPressure[float64], "acentric_factor": AcentricFactor[float64], "lee_kesler_acentric": LeeKeslerAcentric[float64],
		"watson_enthalpy": WatsonEnthalpy[float64], "pitzer_enthalpy": PitzerEnthalpy[float64], "riedel_enthalpy": RiedelEnthalpy[float64], "chen_enthalpy": ChenEnthalpy[float64],
	}
	exports := regexp.MustCompile(`(?ms)^pub use [^;]+;`).FindAllString(string(data), -1)
	// Generated forms follow their plain functions; language ports have separate tasks.
	generated := make(map[string]bool)
	folder := repoDir(t, "src/generated")
	files, err := fs.ReadDir(folder, ".")
	require(t, err == nil, "read generated forms")
	for _, file := range files {
		data, err := fs.ReadFile(folder, file.Name())
		require(t, err == nil, file.Name())
		for _, match := range regexp.MustCompile(`(?m)^pub fn (\w+)`).FindAllSubmatch(data, -1) {
			generated[string(match[1])] = true
		}
	}
	seen := make(map[string]bool)
	pendingSeen := make(map[string]bool)
	for _, export := range exports {
		_, names, ok := strings.Cut(export, "::")
		require(t, ok, export)
		for _, name := range strings.FieldsFunc(names, func(r rune) bool { return r == '{' || r == '}' || r == ',' || r == ';' || r == ' ' || r == '\n' }) {
			// Public types and constants are not function exports.
			if isNotFunctionExport(name) || generated[name] {
				continue
			}
			if pendingGoHas(name) {
				if ports[name] != nil {
					t.Errorf("Go port %s is in pendingGo", name)
				}
				pendingSeen[name] = true
				continue
			}
			seen[name] = true
			if ports[name] == nil {
				t.Errorf("Rust function %s has no Go port", name)
			}
		}
	}
	checkPendingSeen(t, pendingSeen)
	for name := range ports {
		if !seen[name] {
			t.Errorf("Go port %s has no Rust export", name)
		}
	}
	require(t, len(seen) == 60 && len(ports) == 60, len(seen), len(ports))
}

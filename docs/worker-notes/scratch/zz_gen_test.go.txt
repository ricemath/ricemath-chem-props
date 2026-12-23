package chemprops

import (
	"fmt"
	"os"
	"strings"
	"testing"
)

type genInput struct{ name, unit, meaning, limit string }

type genFn struct {
	name, plain, what string
	inputs            []genInput
	x, u              []float64
	call              func(x, u []float64) (Result, error)
	callU             func(x, u []float64) (Result, error)
	record            string
}

func TestZZGenerate(t *testing.T) {
	sum := genInput{"sum", "none", "the sum of the group contributions.", "finite"}
	var fns []genFn
	add := func(name, what string, in []genInput, x, u []float64, u2 func(m []Measured) (Result, error), p func(x, u []float64, c [][]float64) (Result, error)) {
		fns = append(fns, genFn{name: name, plain: name, what: what, inputs: in, x: x, u: u,
			callU: func(x, u []float64) (Result, error) { return u2(measuredPairs(x, u)) },
			call:  func(x, u []float64) (Result, error) { return p(x, u, nil) }})
	}
	_, table := firstGroup()
	g := func(name string) chemEntry { return table[name] }
	s1 := func(i genInput, lim string) []genInput { i.limit = lim; return []genInput{i} }
	pos := "above 0"
	add("CgTc", "critical temperature from the Constantinou-Gani group sum", s1(sum, "above 0"), []float64{2}, []float64{0.1}, g("cg_tc").u, g("cg_tc").prop)
	add("CgPc", "critical pressure from the Constantinou-Gani group sum", s1(sum, "finite, not -0.10022"), []float64{2}, []float64{0.1}, g("cg_pc").u, g("cg_pc").prop)
	add("CgVc", "critical volume from the Constantinou-Gani group sum", s1(sum, "finite"), []float64{2}, []float64{0.1}, g("cg_vc").u, g("cg_vc").prop)
	add("CgTb", "normal boiling point from the Constantinou-Gani group sum", s1(sum, "above 0"), []float64{2}, []float64{0.1}, g("cg_tb").u, g("cg_tb").prop)
	add("CgTm", "melting point from the Constantinou-Gani group sum", s1(sum, "above 0"), []float64{2}, []float64{0.1}, g("cg_tm").u, g("cg_tm").prop)
	add("CgOmega", "acentric factor from the Constantinou-Gani group sum", s1(sum, "above 0"), []float64{2}, []float64{0.1}, g("cg_omega").u, g("cg_omega").prop)
	rv := []genInput{{"tc", "K", "critical temperature in K.", pos}, {"pc", "Pa", "critical pressure in Pa.", pos}, {"zra", "none", "the Rackett factor.", pos}, {"t", "K", "temperature in K.", "above 0, not above `tc`"}}
	add("RackettVolume", "liquid molar volume from the critical point and the Rackett factor", rv, []float64{500, 4e6, 0.27, 300}, []float64{2, 4e4, 0.002, 2}, g("rackett_volume").u, g("rackett_volume").prop)
	rr := []genInput{{"tc", "K", "critical temperature in K.", pos}, {"zra", "none", "the Rackett factor.", pos}, {"tRef", "K", "reference temperature in K.", "above 0, not above `tc`"}, {"vRef", "m³/mol", "reference molar volume.", pos}, {"t", "K", "temperature in K.", "above 0, not above `tc`"}}
	add("RackettVolumeRef", "liquid molar volume at a new temperature from one known volume", rr, []float64{500, 0.27, 290, 1e-4, 300}, []float64{1, 0.002, 0.5, 1e-6, 1}, g("rackett_volume_ref").u, g("rackett_volume_ref").prop)
	cv := []genInput{{"tc", "K", "critical temperature in K.", pos}, {"vStar", "m³/mol", "the characteristic volume.", pos}, {"omega", "none", "the acentric factor.", "finite"}, {"t", "K", "temperature in K.", "above 0, with t/tc from 0.25 to 0.95"}}
	add("CostaldVolume", "liquid molar volume from the COSTALD method", cv, []float64{500, 1e-4, 0.3, 300}, []float64{1, 1e-6, 0.01, 1}, g("costald_volume").u, g("costald_volume").prop)
	jl := map[string]string{"JobackTb": "joback_tb", "JobackTm": "joback_tm", "JobackVc": "joback_vc", "JobackHf": "joback_hf", "JobackGf": "joback_gf", "JobackHvap": "joback_hvap", "JobackHfus": "joback_hfus"}
	jw := map[string]string{"JobackTb": "normal boiling point", "JobackTm": "melting point", "JobackVc": "critical volume", "JobackHf": "enthalpy of formation", "JobackGf": "Gibbs energy of formation", "JobackHvap": "enthalpy of vaporization", "JobackHfus": "enthalpy of fusion"}
	for _, n := range []string{"JobackTb", "JobackTm"} {
		add(n, jw[n]+" from the Joback group sum", s1(sum, "finite, at least the lower limit of the method"), []float64{3}, []float64{0.5}, g(jl[n]).u, g(jl[n]).prop)
	}
	tc := genInput{"tb", "K", "normal boiling point in K.", pos}
	add("JobackTc", "critical temperature from the boiling point and the Joback group sum", []genInput{tc, sum}, []float64{400, 0.3}, []float64{2, 0.01}, g("joback_tc").u, g("joback_tc").prop)
	add("JobackPc", "critical pressure from the atom count and the Joback group sum", []genInput{{"atoms", "none", "the number of atoms.", pos}, sum}, []float64{30, 0.1}, []float64{0.1, 0.005}, g("joback_pc").u, g("joback_pc").prop)
	for _, n := range []string{"JobackVc", "JobackHf", "JobackGf", "JobackHvap", "JobackHfus"} {
		add(n, jw[n]+" from the Joback group sum", s1(sum, "finite, at least the lower limit of the method"), []float64{3}, []float64{0.5}, g(jl[n]).u, g(jl[n]).prop)
	}
	add("LydersenTc", "critical temperature from the boiling point and the Lydersen group sum", []genInput{tc, sum}, []float64{300, 0.25}, []float64{2, 0.01}, g("lydersen_tc").u, g("lydersen_tc").prop)

	// Order of the README: the plain order of the group, with record_eval before lydersen_tc.
	order := []string{"CgTc", "CgPc", "CgVc", "CgTb", "CgTm", "CgOmega", "RackettVolume", "RackettVolumeRef", "CostaldVolume", "JobackTb", "JobackTm", "JobackTc", "JobackPc", "JobackVc", "JobackHf", "JobackGf", "JobackHvap", "JobackHfus", "RecordEval", "LydersenTc"}
	by := map[string]genFn{}
	for _, f := range fns {
		by[f.name] = f
	}
	rec := chemRecord(t, "dippr100")
	recLine := "example;;;p;dippr100;" + chemRecords["dippr100"]
	by["RecordEval"] = genFn{name: "RecordEval", what: "a record value at a temperature", inputs: []genInput{{"t", "K", "temperature in K.", "inside the range of the record"}},
		x: []float64{300}, u: []float64{3}, record: recLine,
		callU:  func(x, u []float64) (Result, error) { return RecordEvalU(rec, ms(x[0], u[0])) },
		call: func(x, u []float64) (Result, error) { return RecordEvalPropagate(rec, x, u, nil) }}

	var sections, rows strings.Builder
	num := func(v float64) string { return fmt.Sprintf("%g", v) }
	for _, n := range order {
		f := by[n]
		for _, form := range []string{"U", "Propagate"} {
			name := n + form
			var res Result
			var err error
			var sig, args, inputsTable, resultText, how, callText string
			var typed []string
			for _, in := range f.inputs {
				typed = append(typed, in.name)
			}
			vals := func(v []float64) string {
				var p []string
				for _, a := range v {
					p = append(p, num(a))
				}
				return strings.Join(p, ", ")
			}
			recArg, recParam := "", ""
			if f.record != "" {
				recArg = "record, "
				recParam = "record *Record[T], "
			}
			var in strings.Builder
			in.WriteString("| Name | Type | Unit | Meaning | Limits |\n|---|---|---|---|---|\n")
			if form == "U" {
				res, err = f.callU(f.x, f.u)
				var ps []string
				for _, i := range f.inputs {
					ps = append(ps, i.name)
				}
				if f.record != "" {
					sig = "func RecordEvalU[T Float](record *Record[T], t Measured) (Result, error)"
				} else {
					sig = "func " + name + "(" + strings.Join(ps, ", ") + " Measured) (Result, error)"
				}
				var ms []string
				for k := range f.x {
					ms = append(ms, fmt.Sprintf("chemprops.Measured{Value: %s, StdDev: %s}", num(f.x[k]), num(f.u[k])))
				}
				callText = "chemprops." + name + "(" + recArg + strings.Join(ms, ", ") + ")"
				for _, i := range f.inputs {
					fmt.Fprintf(&in, "| `%s` | `Measured` | %s | %s | %s |\n", i.name, i.unit, i.meaning+" Its `StdDev` is the standard deviation, 0 or more; 0 means exact.", i.limit)
				}
				how = "One `Measured` for each input of `" + n + "`, in the same order."
			} else {
				res, err = f.call(f.x, f.u)
				if f.record != "" {
					sig = "func RecordEvalPropagate[T Float](record *Record[T], x, u []float64, corr [][]float64) (Result, error)"
				} else {
					sig = "func " + name + "(x, u []float64, corr [][]float64) (Result, error)"
				}
				callText = "chemprops." + name + "(" + recArg + "[]float64{" + vals(f.x) + "}, []float64{" + vals(f.u) + "}, nil)"
				fmt.Fprintf(&in, "| `x` | `[]float64` | see below | the input values, in the order of `%s`: %s. | one value for each input |\n", n, strings.Join(typed, ", "))
				fmt.Fprintf(&in, "| `u` | `[]float64` | as `x` | the standard deviation of each input. | 0 or more, finite, same length as `x` |\n")
				fmt.Fprintf(&in, "| `corr` | `[][]float64` | none | the correlation matrix, or `nil` for independent inputs. | symmetric, 1 on the diagonal, positive semidefinite |\n")
				how = "Slices of values and standard deviations, and an optional correlation matrix."
			}
			_ = recParam
			if err != nil {
				t.Fatalf("%s: %v", name, err)
			}
			inputsTable = in.String()
			_ = args
			unit := ""
			resultText = "`Result`. `Value` is the plain result of `" + n + "` with the same bits. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs. `Warning` is `nil` or a `near_limit` warning that names an input within 2 standard deviations of a limit." + unit
			errText := "The function returns `*StdDevError` for a standard deviation that is negative or not finite, `*CorrelationError` for a bad matrix, the errors of `" + n + "` for a bad value, and `*UnavailableError` (`errors.Is(err, chemprops.ErrNoValue)`) when a slope is not finite or a pole lies within 2 standard deviations. Cause and correction: change the input, or give a smaller standard deviation."
			if form == "Propagate" {
				errText += " It also returns `*InvalidInputError` when `x` or `u` has the wrong length."
			}
			var code strings.Builder
			if f.record != "" {
				fmt.Fprintf(&code, "record, err := chemprops.ParseRecord[float64](%q)\nif err != nil {\n\tpanic(err)\n}\n", f.record)
			}
			fmt.Fprintf(&code, "result, err := %s\nif err != nil {\n\tpanic(err)\n}\nfmt.Printf(\"value: %%.10g\\n\", result.Value)\nfmt.Printf(\"std dev: %%.4g\\n\", result.StdDev)\n", callText)
			out := fmt.Sprintf("value: %.10g\nstd dev: %.4g", res.Value, res.StdDev)
			plainDoc := "Plain function: `" + n + "`."
			fmt.Fprintf(&sections, "### `%s`\n\n- **In plain words:** Tells you the %s and how far it can be wrong, from the standard deviations of the inputs. %s\n- **Call:** `%s`. The function computes in `float64`.\n- **Inputs:** %s\n\n%s\n- **Result:** %s\n- **Errors:** %s\n- **Example:**\n\n```go\n%s```\n\n```text\n%s\n```\n\n- **Method:** First-order propagation: the standard deviation is the square root of g C g, with the gradient g, the standard deviations and the correlation matrix C. %s\n\n", name, f.what, plainDoc, sig, how, inputsTable, resultText, errText, code.String(), out, "A pole or an infinite slope near the input gives `*UnavailableError`.")
			fmt.Fprintf(&rows, "| [`%s`](#%s) | Gives the %s with its standard deviation (%s form). |\n", name, strings.ToLower(name), f.what, map[string]string{"U": "measured numbers", "Propagate": "slices and correlation"}[form])
			_ = sig
		}
	}
	if err := os.WriteFile("/tmp/readme_sections.md", []byte(sections.String()), 0o600); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile("/tmp/readme_rows.md", []byte(rows.String()), 0o600); err != nil {
		t.Fatal(err)
	}
}

func measuredPairs(x, u []float64) []Measured {
	m := make([]Measured, len(x))
	for i := range x {
		m[i] = ms(x[i], u[i])
	}
	return m
}

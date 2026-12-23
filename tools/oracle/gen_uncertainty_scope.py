"""Generate the uncertainty inventory from Rust declarations and source-read decisions.

Run: python3 tools/oracle/gen_uncertainty_scope.py
Only the optional report generation needs mpmath; Rust tests need no Python packages.
"""

import re
from pathlib import Path

import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]

# Input rules transcribed from the named modules' docs and argument checks.
RULES = {
    "antoine_pressure": "a,b,c finite; t>0; t+c>0",
    "antoine_temperature": "a,b,c finite; p>0; q=b/(a-log10(p))>0; result finite",
    "lee_kesler_pressure": "tc,pc,t>0; omega finite; t<=tc",
    "ambrose_walton_pressure": "tc,pc,t>0; omega finite; t<=tc",
    "acentric_factor": "pc,psat>0",
    "lee_kesler_acentric": "tc,pc,tb>0; tb<tc; f1(tb/tc) nonzero",
    "rackett_volume": "tc,pc,zra,t>0; t<=tc",
    "rackett_volume_ref": "tc,zra,t_ref,v_ref,t>0; t_ref<=tc; t<=tc",
    "costald_volume": "tc,v_star,t>0; omega finite; 0.25<=t/tc<=0.95",
    "letsou_stiel_viscosity": "tc,pc,mw,t>0; omega finite; output>=0",
    "chapman_enskog_viscosity": "mw,sigma,eps_k,t>0",
    "sato_riedel_conductivity": "tc,tb,mw,t>0; tb<tc; t<=tc",
    "eucken_conductivity": "mw,cv,eta>0",
    "eucken_modified_conductivity": "mw,cv,eta>0",
    "watson_enthalpy": "tc,t_ref,h_ref,n,t>0; t_ref<tc; t<=tc",
    "pitzer_enthalpy": "tc,t>0; omega finite; t<=tc; output>=0",
    "riedel_enthalpy": "tc,pc,tb>0; tb<tc; tb/tc!=0.930; output>=0",
    "chen_enthalpy": "tc,pc,tb>0; tb<tc; output>=0",
    "joback_tb": "sum finite; sum>=-198",
    "joback_tm": "sum finite; sum>=-122.5",
    "joback_tc": "tb>0; sum finite; 0.584+0.965 sum-sum^2>0",
    "joback_pc": "atoms>0; sum finite; d=0.113+0.0032 atoms-sum nonzero",
    "joback_vc": "sum finite; sum>=-17.5",
    "joback_hf": "sum finite",
    "joback_gf": "sum finite",
    "joback_hvap": "sum finite; sum>=-15.30",
    "joback_hfus": "sum finite (signed output allowed)",
    "lydersen_tc": "tb>0; sum finite; 0.567+sum-sum^2>0",
    "lydersen_pc": "mw>0; sum finite; sum!=-0.34",
    "lydersen_vc": "sum finite; sum>=-40",
    "cg_tc": "sum>0; sum>=1 for nonnegative result",
    "cg_tb": "sum>0; sum>=1 for nonnegative result",
    "cg_tm": "sum>0; sum>=1 for nonnegative result",
    "cg_pc": "sum finite; sum!=-0.10022",
    "cg_vc": "sum finite; sum>=0.00435",
    "cg_omega": "sum>0",
    "lorentz_sigma": "sigma_i,sigma_j>0",
    "berthelot_epsilon": "eps_i,eps_j>=0; k_ij finite and <1",
    "record_eval": "fixed Record; t>0; tmin<=t<=tmax; selected form's limits also apply",
}

# These are domain boundaries, not switches between two successful formulas.
BOUNDARIES = {
    "antoine_pressure": "t+c=0: singular domain edge; no valid other side",
    "antoine_temperature": "a-log10(p)=0: pole; q<=0 rejected",
    "lee_kesler_pressure": "t=tc: domain edge, not clamped",
    "ambrose_walton_pressure": "t=tc: domain edge, not clamped",
    "lee_kesler_acentric": "zeros of f1: pole; tb=tc is excluded",
    "rackett_volume": "t=tc: critical edge; t_ref edge absent",
    "rackett_volume_ref": "t=tc and t_ref=tc: critical edges",
    "costald_volume": "t/tc=0.25,0.95: validity edges, no formula switch",
    "sato_riedel_conductivity": "t=tc: critical edge",
    "watson_enthalpy": "t=tc: critical edge; derivative depends on n",
    "pitzer_enthalpy": "t=tc: critical edge",
    "riedel_enthalpy": "tb/tc=0.930: pole",
    "joback_tc": "zeros of denominator: poles; negative result rejected",
    "joback_pc": "d=0: pole",
    "lydersen_tc": "zeros of denominator: poles; negative result rejected",
    "lydersen_pc": "sum=-0.34: pole",
    "cg_pc": "sum=-0.10022: pole",
    "berthelot_epsilon": "eps_i=0 or eps_j=0: square-root boundary",
    "record_eval": "tmin,tmax validity edges; Dippr107 inherits hyperbolic-overflow clamps (below)",
}


def inventory() -> list[str]:
    """Read actual public function definitions, excluding doc examples and private helpers."""
    rows = []
    for path in sorted((ROOT / "src").glob("*.rs")):
        text = path.read_text(encoding="utf-8")
        for match in re.finditer(r"^\s*pub fn (\w+)([^{}]*?)\{", text, re.MULTILINE):
            name, signature = match.groups()
            if "&[" in signature:
                decision = "Out: array or slice input"
                limits, seams = (
                    "See source argument checks",
                    "Excluded from scalar uncertainty pilot",
                )
            elif name in RULES:
                decision = "In scope"
                limits = RULES[name]
                seams = (
                    "Inherited numerical clamps. "
                    if name == "record_eval"
                    else "No interior seam. "
                ) + BOUNDARIES.get(name, "Smooth on each successful domain component")
            else:
                decision = "Out: helper, metadata or exact text/integer operation"
                limits, seams = "Not a real-valued correlation", "Not applicable"
            source = f"[{path.stem}.rs](../src/{path.name})"
            rows.append(f"| `{path.stem}::{name}` | {decision} | {limits} | {seams} | {source} |")
    rows.extend(
        f"| `float::{name}` | Out: representation helper | Float conversion | "
        "Rounding, not a physical model | [float.rs](../src/float.rs) |"
        for name in ("from_f64", "to_f64")
    )
    return rows


def edge_rows() -> list[str]:
    """Compute one-sided critical-edge diagnostics at 50 decimal digits."""
    with mp.workdps(50):
        tc = mp.mpf(560)
        h = mp.mpf("1e-30")
        r = mp.mpf("8.31446261815324")
        z = mp.mpf("0.27")
        e = mp.mpf(2) / 7
        funcs = {
            "rackett_volume": lambda t: r * tc / mp.mpf("4.5e6") * z ** (1 + ((tc - t) / tc) ** e),
            "rackett_volume_ref": lambda t: (
                mp.mpf("0.0001") * z ** (((tc - t) / tc) ** e - (mp.mpf(260) / tc) ** e)
            ),
            "sato_riedel_conductivity": lambda t: (
                mp.mpf("1.11")
                / mp.sqrt(44)
                * (3 + 20 * ((tc - t) / tc) ** (mp.mpf(2) / 3))
                / (3 + 20 * (mp.mpf(260) / tc) ** (mp.mpf(2) / 3))
            ),
            "watson_enthalpy": lambda t: 30000 * ((tc - t) / 260) ** mp.mpf("0.38"),
            "pitzer_enthalpy": lambda t: (
                r
                * tc
                * (
                    mp.mpf("7.08") * ((tc - t) / tc) ** mp.mpf("0.354")
                    + mp.mpf("2.19") * ((tc - t) / tc) ** mp.mpf("0.456")
                )
            ),
            "lee_kesler_pressure": lambda t: (
                mp.mpf("4.5e6")
                * mp.exp(
                    mp.mpf("5.92714")
                    - mp.mpf("6.09648") / (t / tc)
                    - mp.mpf("1.28862") * mp.log(t / tc)
                    + mp.mpf("0.169347") * (t / tc) ** 6
                    + mp.mpf("0.2")
                    * (
                        mp.mpf("15.2518")
                        - mp.mpf("15.6875") / (t / tc)
                        - mp.mpf("13.4721") * mp.log(t / tc)
                        + mp.mpf("0.43577") * (t / tc) ** 6
                    )
                )
            ),
            "ambrose_walton_pressure": lambda t: (
                mp.mpf("4.5e6")
                * mp.exp(
                    sum(
                        weight
                        * (
                            a * ((tc - t) / tc)
                            + b * ((tc - t) / tc) ** mp.mpf("1.5")
                            + c * ((tc - t) / tc) ** mp.mpf("2.5")
                            + d * ((tc - t) / tc) ** 5
                        )
                        / (t / tc)
                        for weight, (a, b, c, d) in (
                            (
                                mp.mpf(1),
                                tuple(
                                    map(
                                        mp.mpf,
                                        ("-5.97616", "1.29874", "-0.60394", "-1.06841"),
                                    )
                                ),
                            ),
                            (
                                mp.mpf("0.2"),
                                tuple(
                                    map(
                                        mp.mpf,
                                        ("-5.03365", "1.11505", "-5.41217", "-7.46628"),
                                    )
                                ),
                            ),
                            (
                                mp.mpf("0.04"),
                                tuple(
                                    map(
                                        mp.mpf,
                                        ("-0.64771", "2.41539", "-4.26979", "3.25259"),
                                    )
                                ),
                            ),
                        )
                    )
                )
            ),
        }
        rows = []
        for name, f in funcs.items():
            value = f(tc)
            step = value - f(tc - h)
            slope = mp.diff(f, tc - h)
            rows.append(
                f"| `{name}` at t=560 | {mp.nstr(value, 12)} | {mp.nstr(step, 12)} | "
                f"{mp.nstr(slope, 12)} | undefined (InvalidInput) | "
                "boundary; neither corner nor jump |"
            )
        return rows


def clamp_rows() -> str:
    """Calculate the two inherited hyperbolic clamp diagnostics at 50 digits."""
    with mp.workdps(50):
        largest = (2 - mp.mpf(2) ** -52) * mp.mpf(2) ** 1023
        rows = []
        for name, coefficient, hyperbolic, inverse in (
            ("sinh", 300, mp.sinh, mp.asinh),
            ("cosh", 200, mp.cosh, mp.acosh),
        ):
            limit = inverse(largest)
            temperature = coefficient / limit

            ratio = coefficient / temperature
            gap = (ratio / hyperbolic(ratio)) ** 2
            slope = mp.diff(
                lambda t, c=coefficient, f=hyperbolic: (c / t / f(c / t)) ** 2, temperature
            )
            rows.append(
                f"| {name} | {mp.nstr(limit, 15)} | {mp.nstr(temperature, 15)} | "
                f"{mp.nstr(gap, 12)} | 0 | {mp.nstr(slope, 12)} | corner |"
            )
        return "\n".join(rows)


def main() -> None:
    """Write a reproducible source inventory and high-precision boundary report."""
    text = """# Uncertainty scope of the plain Rust API

Generated by `python3 tools/oracle/gen_uncertainty_scope.py` from the public
function definitions in `src/` and the input checks and equations in their module
docs. No external property data was used. The plain API remains unchanged.

A scalar real input returning a real number is in scope. Arrays (including fixed
coefficient arrays), callbacks, batches, SIMD, exact operations and helpers are
out of this pilot. Root re-exports denote the same functions as their module paths.
`compound` methods belong to `Compound`; `float` methods belong to `Float`.
The `lib::force_scalar_kernel` hook is available only with feature `simd`.

All real arguments must be finite. A `>` or `>=` below is an additional limit.
Every numerical result must be finite in its output type and either zero or
normal; negative results are refused where the source uses `value_positive`.
The f32 route converts inputs exactly to f64, computes there, then rounds once.
The output rounding lattice is not a physical seam. The shared error checks are
in [error.rs](../src/error.rs). No table of physical parameters is embedded.

| Public function | Decision | Input limits | Seams and boundaries | Source |
|---|---|---|---|---|
"""
    text += "\n".join(inventory())
    text += """

## Seam rule and the two sides

A seam is a switch between successful real-valued formulas, table rows, clamps,
or regimes. The in-scope analytic correlations have no interior model seams.
One numerical clamp is inherited by `record_eval` with `Form::Dippr107`:
its hyperbolic overflow branches replace the corresponding ratio with zero.
In particular, COSTALD does not clamp outside its range,
Letsou-Stiel does not switch viscosity models, and record_eval does not choose a
record by temperature. The caller chooses a fixed record and its form.

At a genuine seam compare the two limiting values: classify a corner if
`abs(step) <= 0.01 * typical output std_dev`; otherwise classify a jump.
A useful illustrative standard deviation is 1% of the local output magnitude
(or 0.01 in its output unit when the value is zero). This is an example caller
assumption, not a claim about a fluid or the accuracy of a correlation.
Away from the inherited numerical clamps, the limiting step is zero and both
slopes equal the ordinary derivative wherever finite. The inherited clamps are
classified below. No artificial continuation or clamp is assumed at a validity edge.

A pole has no finite step or finite slopes. A rejected side has no numerical
value, step, or slope, so a boundary is neither a corner nor a jump under this
rule. This applies also to positivity edges, zero-output checks, and the shared
normal-range checks. It would be incorrect to substitute zero for an Error.
For Berthelot, eps_i=0 with eps_j>0 has infinite right derivative and no valid
left side (and symmetrically for eps_j); with the other energy zero the valid
side is identically zero. k_ij=1 is excluded. Rational denominator roots in the
inventory are poles, including the Riedel pole inside the temperature interval.

## Critical-edge calculations

The following diagnostic uses mpmath with `mp.dps=50`, evaluating the value at
tc=560 and its difference from tc-h, h=1e-30 K. The left slope is the derivative
at tc-h, not a claim that a divergent endpoint slope is finite. Constants and
equations are taken from the source module docs. Other invented inputs are
pc=4.5e6 Pa, zra=0.27, t_ref=300 K, v_ref=0.0001 m^3/mol, mw=44 g/mol,
tb=300 K, h_ref=30000 J/mol, n=0.38 and omega=0.2 as applicable.
The exact left limiting step is zero in each row; the displayed small difference
shows the finite offset used for calculation. At these edges the right side is
rejected. Critical Rackett, Sato-Riedel, Watson (n<1) and Pitzer slopes diverge.
Watson has zero endpoint slope for n>1 and -h_ref/(tc-t_ref) for n=1.
Lee-Kesler and Ambrose-Walton have finite one-sided slopes.

| Function and edge | Value | Difference over h | Left slope at tc-h | Right slope | Class |
|---|---:|---:|---:|---|---|
"""
    text += "\n".join(edge_rows()) + "\n"
    text += """

## Inherited numerical clamp in record_eval

For a fixed Dippr107 record, [dippr.rs](../src/dippr.rs) sets u/sinh(u) or
v/cosh(v) to zero if the hyperbolic function is infinite. Here u=C/t and v=E/t.
The table uses 50-digit mpmath and the analytic overflow estimate
asinh(M) or acosh(M), M=(2-2^-52)*2^1023 (largest finite f64). The exact libm
transition is rounded on the binary64 input lattice near this estimate.
Invented records isolate one term: A=2, B=1, C=300, D=0, E=200 for sinh;
A=2, B=0, C=300, D=1, E=200 for cosh, with a valid record range around the edge.
As t increases the left side is clamped and the right side is analytic.

The high-precision gap column is the isolated analytic ratio squared; it is
computed separately to avoid subtracting it from A at insufficient precision.
The slope is its right temperature derivative; the clamped left slope is zero.
With a typical output std_dev=0.02 (1% of A), the corner threshold is 0.0002.
Both gaps are below that threshold. In actual f64 arithmetic the ratio squared
has already underflowed to zero before the hyperbolic overflow branch, so the
actual result step and both actual local slopes are zero on either side.
The f32 route shares that computation. This is a numerical corner by the stated
threshold rule, with no observable jump in either plain output type.

| Branch | Argument | Temperature K | Analytic gap | Left slope | Right slope | Class |
|---|---:|---:|---:|---:|---:|---|
"""
    text += clamp_rows() + "\n"
    (ROOT / "docs/uncertainty-scope.md").write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()

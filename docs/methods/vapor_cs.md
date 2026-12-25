# Methods of src/vapor_cs.rs

The `_u` and `_propagate` forms are same-as entries of the plain functions. Temperatures in K, pressures in Pa; `lee_kesler_acentric` uses 1 atm = 101325 Pa. The numbers in `f0`, `f1`, `g0`, `g1`, `g2` are fitted numbers of the published forms, in the code as recalled by the seed author. `tr = t/tc`. Every sum adds the terms from left to right, in `f64` with `libm`.

## lee_kesler_pressure

**What it calculates.** The saturation pressure (Pa) from the Lee-Kesler corresponding-states form.

**Equation.** `p = pc exp(f0(tr) + omega f1(tr))`, `f0 = 5.92714 - 6.09648/tr - 1.28862 ln(tr) + 0.169347 tr^6`, `f1 = 15.2518 - 15.6875/tr - 13.4721 ln(tr) + 0.43577 tr^6`.

**Steps.** (1) `tc`, `pc` positive, `omega` finite, `t` positive and `t <= tc` (shared helper `pressure_args`). (2) `ln_tr = log(tr)`, `tr6 = pow(tr, 6)`, then `f0` and `f1` in the order shown. (3) `pc exp(f0 + omega f1)` goes through `value_positive`.

**Range and errors.** 0 < t <= tc.

**Source.** The form is published in Lee and Kesler (1975), work `lee1975`; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`.

## ambrose_walton_pressure

**What it calculates.** The saturation pressure (Pa) from the Ambrose-Walton corresponding-states form.

**Equation.** `p = pc exp(g0 + omega g1 + omega^2 g2)`, `tau = 1 - tr`, `g_k = (q0 tau + q1 tau^1.5 + q2 tau^2.5 + q3 tau^5) / tr` with the rows `g0: -5.97616 1.29874 -0.60394 -1.06841`, `g1: -5.03365 1.11505 -5.41217 -7.46628`, `g2: -0.64771 2.41539 -4.26979 3.25259`.

**Steps.** (1) Checks as `lee_kesler_pressure`. (2) `tau = (tc - t)/tc`; `pow(tau, 1.5)`, `pow(tau, 2.5)`, `pow(tau, 5)` once each. (3) Each `g_k` by the sum above; then `pc exp((g0 + omega g1) + (omega omega) g2)` through `value_positive`.

**Range and errors.** 0 < t <= tc.

**Source.** The form is published in Ambrose and Walton (1989), work `ambrose1989`; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`.

## acentric_factor

**What it calculates.** The acentric factor `omega` from the saturation pressure at `0.7 tc`.

**Equation.** `omega = -log10(psat/pc) - 1`, with `psat` the saturation pressure at `t = 0.7 tc`.

**Definition.** The acentric factor is defined by this equation: `omega = -log10(psat_r) - 1`, `psat_r = psat/pc` at `tr = 0.7`. The function evaluates the definition; the caller passes the pressure measured or calculated at `0.7 tc`. The crate does not check that the pressure belongs to `0.7 tc`.

**Steps.** (1) `pc`, `psat` positive. (2) `-log10(psat/pc) - 1` goes through `value`.

**Range and errors.** `pc > 0`, `psat > 0`.

**Source.** Definition of Pitzer et al. (1955), work `pitzer1955` (see-also; the paper was not read, `read: none`). The equation is the definition and is complete in this section.

## lee_kesler_acentric

**What it calculates.** The acentric factor from the normal boiling point with the Lee-Kesler form.

**Equation.** `omega = (ln(101325/pc) - f0(th)) / f1(th)`, `th = tb/tc`; `f0`, `f1` as in `lee_kesler_pressure`.

**Derivation.** Start from the equation of `lee_kesler_pressure`: `ln(p/pc) = f0(tr) + omega f1(tr)`. At the normal boiling point `p` is 1 atm = 101325 Pa and `tr = th = tb/tc`: `ln(101325/pc) = f0(th) + omega f1(th)`. Solve for `omega`: subtract `f0(th)` and divide by `f1(th)`. The starting equation is the one of `lee_kesler_pressure`; its source is not read, and the entry says so in `note`.

**Steps.** (1) `tc`, `pc`, `tb` positive; `tb >= tc` is `invalid("tb", ...)`. (2) `f0`, `f1` from the shared helper at `tb/tc`. (3) `(log(101325/pc) - f0) / f1` goes through `value`.

**Range and errors.** 0 < tb < tc. `f1(th) = 0` gives a non-finite value, which is `NoValue` through `value`.

**Source.** Derived here from `lee_kesler_pressure`; work `lee1975` is see-also.

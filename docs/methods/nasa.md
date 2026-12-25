# Methods of src/nasa.rs

`a` holds the coefficients of one temperature range of one species; the caller picks the range and the crate holds no coefficient table. NASA 7: `a0..a6`; NASA 9: `a0..a8` (`a7`, `a8` are the integration constants of the enthalpy and the entropy). Shomate: `c = [A, B, C, D, E, F, G, H]`, `s = t / 1000`. Results of NASA forms have no unit (`cp/R`, `h/(R t)`, `s/R`); Shomate gives `cp` in J/(mol K), `H - H(298.15 K)` in kJ/mol and `S` in J/(mol K), the units of the form. The `_batch` forms are same-as entries of the plain functions. All sums are in `f64` and add the terms in the order of the code.

Every function: (1) `finite_array` checks the coefficient array first (name `"a"` or `"c"`), (2) `t` is checked with `positive`, (3) the value goes through `value`, so a result outside the normal range of the output type is `NoValue`, except zero.

## nasa7_cp_r

**What it calculates.** The ideal-gas heat capacity over `R`, `cp/R`, with the 7-number form.

**Equation.** `cp/R = a0 + a1 t + a2 t^2 + a3 t^3 + a4 t^4` (t in K).

**Steps.** Horner form: `(((a4 t + a3) t + a2) t + a1) t + a0`. `a5` and `a6` are not used.

**Range and errors.** `t > 0` and finite; the range of validity is the range of the coefficient set that the caller chose.

**Source.** The form is published in McBride, Zehe and Gordon (2002), work `mcbride2002`; the report was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`.

## nasa7_h_rt

**What it calculates.** The ideal-gas enthalpy over `R t`, `h/(R t)`.

**Equation.** `h/(R t) = a0 + a1 t/2 + a2 t^2/3 + a3 t^3/4 + a4 t^4/5 + a5/t`.

**Derivation.** Start from the equation of `nasa7_cp_r`. For an ideal gas `dh = cp dT`, so `h/R = ∫ (cp/R) dT + a5`, where the integration constant is `a5` (the definition of the constant of this form). Integrate each term: `a0 t + a1 t^2/2 + a2 t^3/3 + a3 t^4/4 + a4 t^5/5 + a5`. Divide by `t`. The starting equation is the one of `nasa7_cp_r`; its source is not read, and the entry says so in `note`.

**Steps.** Horner form with the quotients as one `f64` division by the literal: `((((a4/5) t + a3/4) t + a2/3) t + a1/2) t + a0`, then `+ a5 / t`.

**Range and errors.** As `nasa7_cp_r`.

**Source.** Derived here from `nasa7_cp_r`; work `mcbride2002` is see-also.

## nasa7_s_r

**What it calculates.** The ideal-gas entropy over `R`, `s/R`, at the standard pressure of the coefficient set.

**Equation.** `s/R = a0 ln t + a1 t + a2 t^2/2 + a3 t^3/3 + a4 t^4/4 + a6`.

**Derivation.** Start from the equation of `nasa7_cp_r`. For an ideal gas at constant pressure `ds = (cp/T) dT`, so `s/R = ∫ (cp/R)/t dt + a6`, where the integration constant is `a6`. The integrand is `a0/t + a1 + a2 t + a3 t^2 + a4 t^3`; integrate each term. The starting equation is the one of `nasa7_cp_r`; its source is not read.

**Steps.** `a0 ln(t) + ((((a4/4) t + a3/3) t + a2/2) t + a1) t`, then `+ a6`. `ln` is `libm::log`.

**Range and errors.** As `nasa7_cp_r`.

**Source.** Derived here from `nasa7_cp_r`; work `mcbride2002` is see-also.

## nasa9_cp_r

**What it calculates.** `cp/R` with the 9-number form.

**Equation.** `cp/R = a0/t^2 + a1/t + a2 + a3 t + a4 t^2 + a5 t^3 + a6 t^4`.

**Steps.** `((a0/t + a1)/t + a2) + t (a3 + t (a4 + t (a5 + t a6)))`. `a7` and `a8` are not used.

**Range and errors.** `t > 0` and finite; the range is that of the coefficient set.

**Source.** The form is published in McBride, Zehe and Gordon (2002), work `mcbride2002`; the report was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`.

## nasa9_h_rt

**What it calculates.** `h/(R t)` with the 9-number form.

**Equation.** `h/(R t) = -a0/t^2 + a1 ln(t)/t + a2 + a3 t/2 + a4 t^2/3 + a5 t^3/4 + a6 t^4/5 + a7/t`.

**Derivation.** Start from the equation of `nasa9_cp_r`. With `dh = cp dT`, `h/R = ∫ (cp/R) dT + a7`. The integral of `a0/t^2` is `-a0/t`, of `a1/t` is `a1 ln t`, and the others are powers. Divide by `t`. The integration constant is `a7`. The starting equation is the one of `nasa9_cp_r`; its source is not read.

**Steps.** `(((-a0/t + a1 ln t)/t + a2) + t (a3/2 + t (a4/3 + t (a5/4 + t (a6/5))))) + a7/t`.

**Range and errors.** As `nasa9_cp_r`.

**Source.** Derived here from `nasa9_cp_r`; work `mcbride2002` is see-also.

## nasa9_s_r

**What it calculates.** `s/R` with the 9-number form.

**Equation.** `s/R = -a0/(2 t^2) - a1/t + a2 ln(t) + a3 t + a4 t^2/2 + a5 t^3/3 + a6 t^4/4 + a8`.

**Derivation.** Start from the equation of `nasa9_cp_r`. With `ds = (cp/T) dT`, `s/R = ∫ (cp/R)/t dt + a8`. The integrand is `a0/t^3 + a1/t^2 + a2/t + a3 + a4 t + a5 t^2 + a6 t^3`; integrate each term. The integration constant is `a8`. The starting equation is the one of `nasa9_cp_r`; its source is not read.

**Steps.** `(((-a0/(2 t) - a1)/t + a2 ln t) + t (a3 + t (a4/2 + t (a5/3 + t (a6/4))))) + a8`.

**Range and errors.** As `nasa9_cp_r`.

**Source.** Derived here from `nasa9_cp_r`; work `mcbride2002` is see-also.

## shomate_cp

**What it calculates.** The ideal-gas heat capacity in J/(mol K) with the Shomate form.

**Equation.** `cp = A + B s + C s^2 + D s^3 + E / s^2`, `s = t / 1000`.

**Steps.** `s = t / 1000`; `(A + s (B + s (C + s D))) + E / (s s)`. `F`, `G`, `H` are not used.

**Range and errors.** `t > 0` and finite; the range is that of the coefficient set.

**Source.** The form is published in Shomate (1954), work `shomate1954`; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`.

## shomate_enthalpy

**What it calculates.** `H - H(298.15 K)` in kJ/mol with the Shomate form.

**Equation.** `H - H298 = A s + B s^2/2 + C s^3/3 + D s^4/4 - E/s + F - H`.

**Derivation.** Start from the equation of `shomate_cp`. In `s`, `dH = cp dT` with `dT = 1000 ds`; the factor 1000 turns J into kJ, so `H = ∫ cp ds` in kJ/mol. Integrate each term: `A s + B s^2/2 + C s^3/3 + D s^4/4 - E/s`. The constants `F` and `-H` are the integration constant and the reference value of the form. The starting equation is the one of `shomate_cp`; its source is not read.

**Steps.** `((s (A + s (B/2 + s (C/3 + s (D/4)))) - E/s) + F) - H`.

**Range and errors.** As `shomate_cp`.

**Source.** Derived here from `shomate_cp`; work `shomate1954` is see-also.

## shomate_entropy

**What it calculates.** The entropy `S` in J/(mol K) with the Shomate form.

**Equation.** `S = A ln(s) + B s + C s^2/2 + D s^3/3 - E/(2 s^2) + G`.

**Derivation.** Start from the equation of `shomate_cp`. `dS = (cp/T) dT = (cp/s) ds`, since `dT/T = ds/s`. The integrand is `A/s + B + C s + D s^2 + E/s^3`; integrate each term. The constant `G` is the integration constant of the form. The starting equation is the one of `shomate_cp`; its source is not read.

**Steps.** `((A ln s + s (B + s (C/2 + s (D/3)))) - E/(2 (s s))) + G`.

**Range and errors.** As `shomate_cp`.

**Source.** Derived here from `shomate_cp`; work `shomate1954` is see-also.

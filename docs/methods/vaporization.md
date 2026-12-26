# Methods of src/vaporization.rs

The `_u` and `_propagate` forms are same-as entries of the plain functions. Units: K, Pa, J/mol (`watson_enthalpy`: the unit of `h_ref`). `R` is the gas constant of the crate. The numbers in the equations are fitted numbers of the published forms, in the code as recalled by the seed author. Every result goes through `value_positive`, so a result that is not positive is `NoValue`. Sums add the terms in the order of the code, in `f64` with `libm`.

## watson_enthalpy

**What it calculates.** The enthalpy of vaporization at `t` from a value at a reference temperature (unit of `h_ref`).

**Equation.** `h = h_ref ((tc - t)/(tc - t_ref))^n`. The exponent `n` is a caller input (0.38 is the common value).

**Steps.** (1) `tc`, `t_ref` positive; `t_ref >= tc` is `invalid("t_ref", ...)`; `h_ref`, `n` positive; `t` positive and `t <= tc`. (2) `pow((tc - t)/(tc - t_ref), n)` times `h_ref`.

**Range and errors.** 0 < t <= tc, 0 < t_ref < tc.

**Source.** The scaling is published in Watson (1943), work `watson1943`; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`.

## pitzer_enthalpy

**What it calculates.** The enthalpy of vaporization (J/mol) by Pitzer corresponding states.

**Equation.** `h = R tc (7.08 w^0.354 + 10.95 omega w^0.456)`, `w = (tc - t)/tc`.

**Steps.** (1) `tc` positive, `omega` finite, `t` positive and `t <= tc`. (2) `w`; `s = 7.08 pow(w, 0.354) + (10.95 omega) pow(w, 0.456)`. (3) `(R tc) s`.

**Range and errors.** 0 < t <= tc.

**Source.** The form is published in Pitzer et al. (1955), work `pitzer1955`; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`.

## riedel_enthalpy

**What it calculates.** The enthalpy of vaporization at the normal boiling point (J/mol), Riedel form.

**Equation.** `h = 1.093 R tc tbr (ln(pc/1e5) - 1.013) / (0.930 - tbr)`, `tbr = tb/tc`; `pc/1e5` is the critical pressure in bar.

**Steps.** (1) `tc`, `pc`, `tb` positive; `tb >= tc` is `invalid("tb", ...)` (helper `boiling_inputs`, shared with `chen_enthalpy`). (2) `tbr`; `k = ((1.093 R) tc) tbr`. (3) `k ((ln(pc/1e5) - 1.013) / (0.930 - tbr))`.

**Range and errors.** `tb < tc`; `tbr = 0.930` is a pole (non-finite, `NoValue`); a negative result is `NoValue`.

**Source.** The form is published in Riedel (1954), work `riedel1954`; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`.

## chen_enthalpy

**What it calculates.** The enthalpy of vaporization at the normal boiling point (J/mol), Chen form.

**Equation.** `h = R tc tbr (3.978 tbr - 3.958 + 1.555 ln(pc/1e5)) / (1.07 - tbr)`, `tbr = tb/tc`.

**Steps.** (1) Checks as `riedel_enthalpy` (helper `boiling_inputs`). (2) `tbr`; `k = (R tc) tbr`; `num = (3.978 tbr - 3.958) + 1.555 ln(pc/1e5)`. (3) `k (num / (1.07 - tbr))`.

**Range and errors.** `tb < tc`; a negative result is `NoValue`.

**Source.** The form is published in Chen (1965), work `chen1965`; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`.

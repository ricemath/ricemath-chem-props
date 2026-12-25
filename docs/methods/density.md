# Methods of src/density.rs

The `_u` and `_propagate` forms are same-as entries of the plain functions. Units: K, Pa, m^3/mol; `R` is the gas constant of the crate.

## rackett_volume

**What it calculates.** The molar volume of a saturated liquid (m^3/mol).

**Equation.** `V = (R Tc / Pc) * Z_RA^(1 + w^e)`, `w = (Tc - T) / Tc`, `e = 2/7`.

**Steps.** (1) `tc`, `pc`, `zra`, `t` are checked positive in the order of the signature; `t <= tc` is checked. (2) `w` is computed, then `pow(w, e)`, then `pow(zra, 1 + pow(w, e))`. (3) The product with `R Tc / Pc` goes through `value_positive`.

**Range and errors.** 0 < T <= Tc.

**Source.** Rackett (1970), work `rackett1970`, and Spencer and Danner (1972), work `spencer1972` (the `Z_RA` form); the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`.

## rackett_volume_ref

**What it calculates.** The molar volume with a reference point (T_ref, V_ref) instead of `Pc`.

**Equation.** `V = V_ref * Z_RA^(w^e - w_ref^e)`, `w_ref = (Tc - T_ref) / Tc`.

**Derivation.** Start from the equation of `rackett_volume`, written for T and for T_ref: `V = (R Tc/Pc) Z^(1 + w^e)` and `V_ref = (R Tc/Pc) Z^(1 + w_ref^e)`. Divide the first by the second: the factor `R Tc/Pc` and the exponent 1 cancel, so `V / V_ref = Z^(w^e - w_ref^e)`. Solve for V. The starting equation is the one of `rackett_volume`; its source is not read, and the entry says so in `note`.

**Steps.** (1) All arguments positive, `t_ref <= tc` and `t <= tc`. (2) Both `w` values, both powers, then the product. (3) `value_positive`.

**Range and errors.** 0 < T_ref <= Tc and 0 < T <= Tc.

**Source.** Derived here from `rackett_volume`; work `rackett1970` is see-also.

## costald_volume

**What it calculates.** The molar volume of a saturated liquid by COSTALD (m^3/mol).

**Equation.** `V = V* V0 (1 - omega Vd)`; `V0 = 1 + a w^(1/3) + b w^(2/3) + c w + d w^(4/3)`, `Vd = (e0 + e1 tr + e2 tr^2 + e3 tr^3) / (tr - c_0)`, `tr = T/Tc`, `w = (Tc - T)/Tc` (fitted numbers a, b, c, d, e0..e3, c_0).

**Steps.** (1) Arguments positive (`omega` finite); `T/Tc` must be in [0.25, 0.95], else `invalid("t")`. (2) `w13 = cbrt(w)`; `V0` by the sum in the order shown; `Vd` with `tr^2`, `tr^3` by products. (3) `value_positive`.

**Range and errors.** 0.25 <= T/Tc <= 0.95.

**Source.** Hankinson and Thomson (1979), work `hankinson1979`; the numbers are as recalled; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`.


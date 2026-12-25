# Methods of src/constantinou_gani.rs

The `_u` and `_propagate` forms are same-as entries of the plain functions. `sum` is the first-order sum plus the weighted second-order sum, made by the caller with `group_sum`.

## cg_tc

**What it calculates.** The estimate of the critical temperature (K) from the caller sum `S`.

**Equation.** `Tc = a_Tc ln(S)`, with a fitted number a for the property.

**Steps.** (1) `sum` is checked: finite and greater than 0, else an error with the name `sum`. (2) The equation is computed in `f64` with `libm`, each term in the order of the code. (3) The result goes through `value_positive`; a result that is not finite (or not positive for `value_positive`) is an error.

**Range and errors.** S > 0.

**Source.** Published correlation: Constantinou and Gani (1994), work `constantinou1994`. The equation and its numbers (symbols `a, b`) are in the code as recalled by the seed author; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`. The crate holds no group table.

## cg_tb

**What it calculates.** The estimate of the normal boiling point (K) from the caller sum `S`.

**Equation.** `Tb = a_Tb ln(S)`, with a fitted number a for the property.

**Steps.** (1) `sum` is checked: finite and greater than 0, else an error with the name `sum`. (2) The equation is computed in `f64` with `libm`, each term in the order of the code. (3) The result goes through `value_positive`; a result that is not finite (or not positive for `value_positive`) is an error.

**Range and errors.** S > 0.

**Source.** Published correlation: Constantinou and Gani (1994), work `constantinou1994`. The equation and its numbers (symbols `a, b`) are in the code as recalled by the seed author; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`. The crate holds no group table.

## cg_tm

**What it calculates.** The estimate of the melting point (K) from the caller sum `S`.

**Equation.** `Tm = a_Tm ln(S)`, with a fitted number a for the property.

**Steps.** (1) `sum` is checked: finite and greater than 0, else an error with the name `sum`. (2) The equation is computed in `f64` with `libm`, each term in the order of the code. (3) The result goes through `value_positive`; a result that is not finite (or not positive for `value_positive`) is an error.

**Range and errors.** S > 0.

**Source.** Published correlation: Constantinou and Gani (1994), work `constantinou1994`. The equation and its numbers (symbols `a, b`) are in the code as recalled by the seed author; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`. The crate holds no group table.

## cg_pc

**What it calculates.** The estimate of the critical pressure (Pa) from `S`.

**Equation.** `Pc = (1 / d^2 + c_1) * 1e5`, `d = S + c_2` (fitted numbers c_1, c_2; the factor 1e5 turns bar into Pa).

**Steps.** (1) `sum` is checked: finite. (2) The equation is computed in `f64` with `libm`, each term in the order of the code. (3) The result goes through `value_positive`; a result that is not finite (or not positive for `value_positive`) is an error.

**Range and errors.** S finite;.

**Source.** Published correlation: Constantinou and Gani (1994), work `constantinou1994`. The equation and its numbers (symbols `a, b`) are in the code as recalled by the seed author; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`. The crate holds no group table.

## cg_vc

**What it calculates.** The estimate of the critical volume (m^3/mol) from `S`.

**Equation.** `Vc = (S - c_1) * 1e-3` (fitted number c_1; the factor 1e-3 turns L/mol into m^3/mol).

**Steps.** (1) `sum` is checked: finite. (2) The equation is computed in `f64` with `libm`, each term in the order of the code. (3) The result goes through `value_positive`; a result that is not finite (or not positive for `value_positive`) is an error.

**Range and errors.** S finite.

**Source.** Published correlation: Constantinou and Gani (1994), work `constantinou1994`. The equation and its numbers (symbols `a, b`) are in the code as recalled by the seed author; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`. The crate holds no group table.

## cg_omega

**What it calculates.** The estimate of the acentric factor (no unit) from `S`.

**Equation.** `omega = a * (ln(S + c_1))^(1/b)` (fitted numbers a, b, c_1).

**Steps.** (1) `sum` is checked: finite and greater than 0. (2) The equation is computed in `f64` with `libm`, each term in the order of the code. (3) The result goes through `value_positive`; a result that is not finite (or not positive for `value_positive`) is an error.

**Range and errors.** S > 0.

**Source.** Published correlation: Constantinou, Gani and O'Connell (1995), work `constantinou1995`. The equation and its numbers (symbols `a, b, c_1`) are in the code as recalled by the seed author; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`. The crate holds no group table.

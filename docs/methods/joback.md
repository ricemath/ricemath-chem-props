# Methods of src/joback.rs

The `_u` and `_propagate` forms are same-as entries. `sum` is made by the caller with `group_sum`; the crate holds no Joback table. Results in SI units. Fitted numbers are written `c_k`.

## joback_tb

**What it calculates.** The estimate of the normal boiling point (K).

**Equation.** `Tb = c_1 + S`.

**Steps.** (1) `sum` is checked: `sum` finite. (2) The equation is computed in `f64` with `libm`, each term in the order of the code. (3) The result goes through `value_positive`; a result that is not finite (or not positive for `value_positive`) is an error.

**Range and errors.** See the checks of step 1.

**Source.** Published correlation: Joback and Reid (1987), work `joback1987`. The equation and its numbers (symbols `c_k`) are in the code as recalled by the seed author; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`. The crate holds no group table.

## joback_tm

**What it calculates.** The estimate of the melting point (K).

**Equation.** `Tm = c_1 + S`.

**Steps.** (1) `sum` is checked: `sum` finite. (2) The equation is computed in `f64` with `libm`, each term in the order of the code. (3) The result goes through `value_positive`; a result that is not finite (or not positive for `value_positive`) is an error.

**Range and errors.** See the checks of step 1.

**Source.** Published correlation: Joback and Reid (1987), work `joback1987`. The equation and its numbers (symbols `c_k`) are in the code as recalled by the seed author; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`. The crate holds no group table.

## joback_tc

**What it calculates.** The estimate of the critical temperature (K).

**Equation.** `Tc = Tb / (c_1 + c_2 S - S^2)`.

**Steps.** (1) `sum` is checked: `tb` positive, `sum` finite. (2) The equation is computed in `f64` with `libm`, each term in the order of the code. (3) The result goes through `value_positive`; a result that is not finite (or not positive for `value_positive`) is an error.

**Range and errors.** See the checks of step 1.

**Source.** Published correlation: Joback and Reid (1987), work `joback1987`. The equation and its numbers (symbols `c_k`) are in the code as recalled by the seed author; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`. The crate holds no group table.

## joback_pc

**What it calculates.** The estimate of the critical pressure (Pa).

**Equation.** `Pc = 1e5 / d^2`, `d = c_1 + c_2 N - S`, N = number of atoms.

**Steps.** (1) `sum` is checked: `atoms` positive, `sum` finite. (2) The equation is computed in `f64` with `libm`, each term in the order of the code. (3) The result goes through `value_positive`; a result that is not finite (or not positive for `value_positive`) is an error.

**Range and errors.** See the checks of step 1.

**Source.** Published correlation: Joback and Reid (1987), work `joback1987`. The equation and its numbers (symbols `c_k`) are in the code as recalled by the seed author; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`. The crate holds no group table.

## joback_vc

**What it calculates.** The estimate of the critical volume (m^3/mol).

**Equation.** `Vc = (c_1 + S) * 1e-6`.

**Steps.** (1) `sum` is checked: `sum` finite. (2) The equation is computed in `f64` with `libm`, each term in the order of the code. (3) The result goes through `value_positive`; a result that is not finite (or not positive for `value_positive`) is an error.

**Range and errors.** See the checks of step 1.

**Source.** Published correlation: Joback and Reid (1987), work `joback1987`. The equation and its numbers (symbols `c_k`) are in the code as recalled by the seed author; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`. The crate holds no group table.

## joback_hf

**What it calculates.** The estimate of the ideal-gas enthalpy of formation (J/mol).

**Equation.** `Hf = (c_1 + S) * 1e3`.

**Steps.** (1) `sum` is checked: `sum` finite. (2) The equation is computed in `f64` with `libm`, each term in the order of the code. (3) The result goes through `value`; a result that is not finite (or not positive for `value_positive`) is an error.

**Range and errors.** See the checks of step 1.

**Source.** Published correlation: Joback and Reid (1987), work `joback1987`. The equation and its numbers (symbols `c_k`) are in the code as recalled by the seed author; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`. The crate holds no group table.

## joback_gf

**What it calculates.** The estimate of the ideal-gas Gibbs energy of formation (J/mol).

**Equation.** `Gf = (c_1 + S) * 1e3`.

**Steps.** (1) `sum` is checked: `sum` finite. (2) The equation is computed in `f64` with `libm`, each term in the order of the code. (3) The result goes through `value`; a result that is not finite (or not positive for `value_positive`) is an error.

**Range and errors.** See the checks of step 1.

**Source.** Published correlation: Joback and Reid (1987), work `joback1987`. The equation and its numbers (symbols `c_k`) are in the code as recalled by the seed author; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`. The crate holds no group table.

## joback_hvap

**What it calculates.** The estimate of the enthalpy of vaporization at Tb (J/mol).

**Equation.** `Hvap = (c_1 + S) * 1e3`.

**Steps.** (1) `sum` is checked: `sum` finite. (2) The equation is computed in `f64` with `libm`, each term in the order of the code. (3) The result goes through `value_positive`; a result that is not finite (or not positive for `value_positive`) is an error.

**Range and errors.** See the checks of step 1.

**Source.** Published correlation: Joback and Reid (1987), work `joback1987`. The equation and its numbers (symbols `c_k`) are in the code as recalled by the seed author; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`. The crate holds no group table.

## joback_hfus

**What it calculates.** The estimate of the enthalpy of fusion (J/mol).

**Equation.** `Hfus = (c_1 + S) * 1e3`.

**Steps.** (1) `sum` is checked: `sum` finite. (2) The equation is computed in `f64` with `libm`, each term in the order of the code. (3) The result goes through `value`; a result that is not finite (or not positive for `value_positive`) is an error.

**Range and errors.** See the checks of step 1.

**Source.** Published correlation: Joback and Reid (1987), work `joback1987`. The equation and its numbers (symbols `c_k`) are in the code as recalled by the seed author; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`. The crate holds no group table.

## joback_cp

**What it calculates.** The estimate of the ideal-gas heat capacity (J/(mol K)).

**Equation.** `Cp = a0 + T (a1 + T (a2 + T a3))`, `a_k = S_k + c_k`.

**Steps.** (1) `sum` is checked: `sums` finite, `t` positive. (2) The equation is computed in `f64` with `libm`, each term in the order of the code. (3) The result goes through `value`; a result that is not finite (or not positive for `value_positive`) is an error.

**Range and errors.** See the checks of step 1.

**Source.** Published correlation: Joback and Reid (1987), work `joback1987`. The equation and its numbers (symbols `c_k`) are in the code as recalled by the seed author; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`. The crate holds no group table.

## joback_viscosity

**What it calculates.** The estimate of the liquid viscosity (Pa s).

**Equation.** `eta = M exp((S_0 + c_1)/T + S_1 + c_2)`, M = molar mass in g/mol.

**Steps.** (1) `sum` is checked: `mw` positive, `sums` finite, `t` positive. (2) The equation is computed in `f64` with `libm`, each term in the order of the code. (3) The result goes through `value_positive`; a result that is not finite (or not positive for `value_positive`) is an error.

**Range and errors.** See the checks of step 1.

**Source.** Published correlation: Joback and Reid (1987), work `joback1987`. The equation and its numbers (symbols `c_k`) are in the code as recalled by the seed author; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`. The crate holds no group table.


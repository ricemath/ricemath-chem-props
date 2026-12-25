# Methods of src/lydersen.rs

The `_u` and `_propagate` forms are same-as entries. The crate holds no Lydersen table.

## lydersen_tc

**What it calculates.** The critical temperature (K).

**Equation.** `Tc = Tb / (c_1 + S - S^2)`.

**Steps.** (1) `sum` is checked: `tb` positive, `sum` finite. (2) The equation is computed in `f64` with `libm`, each term in the order of the code. (3) The result goes through `value_positive`; a result that is not finite (or not positive for `value_positive`) is an error.

**Range and errors.** Tb > 0.

**Source.** Published correlation: Lydersen (1955), work `lydersen1955` (a report). The equation and its numbers (symbols `c_k`) are in the code as recalled by the seed author; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`. The crate holds no group table.

## lydersen_pc

**What it calculates.** The critical pressure (Pa).

**Equation.** `Pc = (c_1 M) / d^2`, `d = c_2 + S`, M = molar mass in g/mol.

**Steps.** (1) `sum` is checked: `mw` positive, `sum` finite. (2) The equation is computed in `f64` with `libm`, each term in the order of the code. (3) The result goes through `value_positive`; a result that is not finite (or not positive for `value_positive`) is an error.

**Range and errors.** M > 0.

**Source.** Published correlation: Lydersen (1955), work `lydersen1955` (a report). The equation and its numbers (symbols `c_k`) are in the code as recalled by the seed author; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`. The crate holds no group table.

## lydersen_vc

**What it calculates.** The critical volume (m^3/mol).

**Equation.** `Vc = (c_1 + S) * 1e-6`.

**Steps.** (1) `sum` is checked: `sum` finite. (2) The equation is computed in `f64` with `libm`, each term in the order of the code. (3) The result goes through `value_positive`; a result that is not finite (or not positive for `value_positive`) is an error.

**Range and errors.** S finite.

**Source.** Published correlation: Lydersen (1955), work `lydersen1955` (a report). The equation and its numbers (symbols `c_k`) are in the code as recalled by the seed author; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`. The crate holds no group table.

# Methods of src/transport.rs

The `_u` and `_propagate` forms are same-as entries of the plain functions. Units: K, Pa, molar mass `mw` in g/mol, `sigma` in angstrom, `eps_k` (epsilon / k) in K, `cv` in J/(mol K), viscosity in Pa s, conductivity in W/(m K). `R` is the gas constant of the crate. The numbers written like `c_k` below are fitted numbers of the published form; they are in the code as recalled by the seed author. Every sum adds the terms in the order of the code, in `f64` with `libm`.

## letsou_stiel_viscosity

**What it calculates.** The viscosity of a saturated nonpolar liquid (Pa s).

**Equation.** `eta = (e0 + omega e1) / xi`, `tr = t/tc`, `e0 = (1.5174 - 2.135 tr + 0.75 tr^2) 1e-5`, `e1 = (4.2552 - 7.674 tr + 3.4 tr^2) 1e-5`, `xi = 2173.424 tc^(1/6) / (sqrt(mw) pc^(2/3))` (fitted numbers).

**Steps.** (1) The arguments are checked in the order of the signature: `tc`, `pc` positive, `omega` finite, `mw`, `t` positive. (2) `tr`, `tr^2`, then `e0`, `e1`, then `xi` with `pow(tc, 1/6)`, `sqrt(mw)`, `pow(pc, 2/3)`. (3) `(e0 + omega e1) / xi` goes through `value_positive`.

**Range and errors.** The check does not limit `t` to `tc`. A result that is not positive (`e0 + omega e1 < 0`, above the range of the method) is `NoValue`.

**Source.** Published correlation: Letsou and Stiel (1973), work `letsou1973`; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`.

## chapman_enskog_viscosity

**What it calculates.** The viscosity of a dilute gas (Pa s) from the Lennard-Jones (12-6) parameters.

**Equation.** `eta = 2.669e-6 sqrt(mw t) / (sigma^2 om)`, `ts = t/eps_k`, `om = 1.16145 ts^(-0.14874) + 0.52487 exp(-0.77320 ts) + 2.16178 exp(-2.43787 ts)` (`om` is the collision integral; fitted numbers).

**Steps.** (1) `mw`, `sigma`, `eps_k`, `t` checked positive in this order. (2) `ts`, then `om` with one `pow` and two `exp`. (3) `2.669e-6 sqrt(mw t) / ((sigma sigma) om)` goes through `value_positive`.

**Range and errors.** `t > 0`; no upper limit is checked.

**Source.** The collision integral is the fit published in Neufeld, Janzen and Aziz (1972), work `neufeld1972`; the paper was not read (`read: none`, locator missing). The prefactor `2.669e-6` is the Chapman-Enskog form; no source of it is named, and the entry says so in `note`. The function stays in `docs/missing-citations.txt`.

## sato_riedel_conductivity

**What it calculates.** The thermal conductivity of a liquid (W/(m K)).

**Equation.** `k = (1.11 / sqrt(mw)) (3 + 20 w^(2/3)) / (3 + 20 wb^(2/3))`, `w = (tc - t)/tc`, `wb = (tc - tb)/tc` (fitted numbers).

**Steps.** (1) `tc`, `tb` positive; `tb >= tc` is `invalid("tb", ...)`; `mw` positive; `t` positive and `t <= tc` (`at_most`). (2) `e = 2/3`, `w`, `wb`, two `pow`. (3) The quotient goes through `value_positive`.

**Range and errors.** 0 < t <= tc, tb < tc.

**Source.** Textbook correlation (Sato and Riedel, as given in Reid, Prausnitz and Poling), work `reid_prausnitz_poling`; the book was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`.

## eucken_conductivity

**What it calculates.** The thermal conductivity of a dilute gas (W/(m K)) from its viscosity.

**Equation.** `k = eta (cv + 2.25 R) / (mw 1e-3)`; `mw 1e-3` is the molar mass in kg/mol.

**Steps.** (1) `mw`, `cv`, `eta` positive in this order. (2) `(eta (cv + 2.25 R)) / (mw 1e-3)` goes through `value_positive`.

**Range and errors.** All arguments positive.

**Source.** Textbook relation (Eucken, as given in Reid, Prausnitz and Poling), work `reid_prausnitz_poling`; the book was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`.

## eucken_modified_conductivity

**What it calculates.** The thermal conductivity of a dilute gas (W/(m K)) with the modified Eucken relation.

**Equation.** `k = eta (1.32 cv + 1.77 R) / (mw 1e-3)`.

**Steps.** (1) `mw`, `cv`, `eta` positive in this order. (2) `(eta (1.32 cv + 1.77 R)) / (mw 1e-3)` goes through `value_positive`.

**Range and errors.** All arguments positive.

**Source.** Textbook relation (modified Eucken, as given in Reid, Prausnitz and Poling), work `reid_prausnitz_poling`; the book was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`.

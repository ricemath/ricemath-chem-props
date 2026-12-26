# Methods of src/vapor.rs

The `_u` and `_propagate` forms are same-as entries of the plain functions. The coefficients are caller inputs; the crate holds no table. Antoine works in the units of the caller's coefficients (for the natural-log form, divide `a` and `b` by `ln 10` first). Wagner works with the temperature and pressure units of `tc` and `pc`. Every power is one call of `libm::pow`; sums add the terms from left to right, in `f64`.

## antoine_pressure

**What it calculates.** The saturation pressure from the Antoine equation, in the pressure unit of the coefficients.

**Equation.** `log10(p) = a - b / (t + c)`, so `p = 10^(a - b/(t + c))`.

**Steps.** (1) `a`, `b`, `c`, `t` are checked finite in this order. (2) `d = t + c`; `d <= 0` is `invalid("t", ...)`. (3) `libm::exp10(a - b / d)` goes through `value_positive`.

**Range and errors.** `t + c > 0`. The crate does not check the range of validity of a coefficient set.

**Source.** Published equation: Antoine (1888), work `antoine1888`; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`.

## antoine_temperature

**What it calculates.** The temperature at which the Antoine equation gives the pressure `p`.

**Equation.** `t = b / (a - log10(p)) - c`.

**Derivation.** Start from the equation of `antoine_pressure`: `log10(p) = a - b/(t + c)`. Move `b/(t + c)` to the left and `log10(p)` to the right: `b/(t + c) = a - log10(p)`. Invert both sides: `t + c = b / (a - log10(p))`. Subtract `c`. The starting equation is the one of `antoine_pressure`; its source is not read, and the entry says so in `note`.

**Steps.** (1) `a`, `b`, `c` finite, `p` positive. (2) `q = b / (a - log10(p))`; `q` NaN or `q <= 0` is `NoValue` ("no temperature of the Antoine equation gives this pressure"). (3) `q - c` goes through `value`.

**Range and errors.** `p > 0`; `q > 0` (this is `t + c > 0` of the forward form).

**Source.** Derived here from `antoine_pressure`; work `antoine1888` is see-also.

## wagner_pressure

**What it calculates.** The saturation pressure from the Wagner equation in the 2.5-5 form.

**Equation.** `ln(p/pc) = (tc/t) (A tau + B tau^1.5 + C tau^2.5 + D tau^5)`, `tau = (tc - t)/tc` (A, B, C, D are the caller coefficients `coef`).

**Steps.** (1) `coef` finite (name `"coef"`), `tc`, `pc` positive, `t` positive and `t <= tc` (`at_most`). (2) `tau = (tc - t)/tc` (this keeps the accuracy of `tau` near `tc`). (3) `s = ((A tau + B pow(tau, 1.5)) + C pow(tau, 2.5)) + D pow(tau, 5)`. (4) `pc exp((tc/t) s)` goes through `value_positive`. The function calls the private helper `wagner` with the exponents 2.5 and 5.

**Range and errors.** 0 < t <= tc.

**Source.** The form is published in Wagner (1973), work `wagner1973`; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`.

## wagner36_pressure

**What it calculates.** The saturation pressure from the Wagner equation in the 3-6 form.

**Equation.** `ln(p/pc) = (tc/t) (A tau + B tau^1.5 + C tau^3 + D tau^6)`, `tau = (tc - t)/tc`.

**Steps.** As `wagner_pressure`, with the exponents 3 and 6 for the third and fourth term (same helper `wagner`).

**Range and errors.** 0 < t <= tc.

**Source.** The form is published in Wagner (1973), work `wagner1973`; the paper was not read (`read: none`, locator missing), so the function stays in `docs/missing-citations.txt`.

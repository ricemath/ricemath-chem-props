# Methods of src/inverse.rs

All nine functions invert a forward function f(T) on a range [t_lo, t_hi]: the temperature at which f(T) = y. The forward functions are `wagner_pressure`, `wagner36_pressure` and `dippr_100` to `dippr_107` (no 103). The method is the same for each and is derived below.

## Derivation (shared)

Start from these statements: f is continuous on [t_lo, t_hi]; and f is strictly monotone there. By the intermediate value theorem f takes each value between f(t_lo) and f(t_hi) exactly once, so the root of `f(T) - y` exists and is unique when y lies between the two end values. Bisection keeps an interval [a, b] with `(f(a) - y)(f(b) - y) <= 0` and replaces it by the half that still has a sign change; the interval halves at each step, so the root is bracketed at every step.

**Steps the code does.** (1) Check the coefficients (and `tc`, `pc`, `p` for Wagner), `y` finite, `t_lo` and `t_hi` positive with `t_lo < t_hi`; the Wagner forms and form 106 need `t_hi <= tc`. (2) Evaluate f at 65 equally spaced points (64 intervals). An error of f at a point is returned as it is. (3) The differences of consecutive values must all have one strict sign, else `NoValue` (not strictly monotone, as far as the grid shows). (4) The first interval with a sign change of `f - y` is the bracket; no such interval gives `NoValue` (y is outside the range). A value that equals y exactly at a grid point is returned. (5) Bisect at most 200 steps; stop when the midpoint is no longer strictly between the ends in `f64`. (6) Return the midpoint through `value`.

**Range and errors.** `InvalidInput` with the argument name for the checks of step 1; `NoValue` for a non-monotone form or a target outside the range. The result is the root only if f is monotone between grid points too; the grid check cannot prove that.

**Source.** Derived here (intermediate value theorem, bisection); no paper is needed and none is cited.

## wagner_temperature

The temperature at which the Wagner 25 vapor pressure form (`wagner_pressure`) equals the given value, by the derivation and the steps above, with that forward function as f.

## wagner36_temperature

The temperature at which the Wagner 36 vapor pressure form (`wagner36_pressure`) equals the given value, by the derivation and the steps above, with that forward function as f.

## dippr_100_temperature

The temperature at which the DIPPR form 100 (`dippr_100`) equals the given value, by the derivation and the steps above, with that forward function as f.

## dippr_101_temperature

The temperature at which the DIPPR form 101 (`dippr_101`) equals the given value, by the derivation and the steps above, with that forward function as f.

## dippr_102_temperature

The temperature at which the DIPPR form 102 (`dippr_102`) equals the given value, by the derivation and the steps above, with that forward function as f.

## dippr_104_temperature

The temperature at which the DIPPR form 104 (`dippr_104`) equals the given value, by the derivation and the steps above, with that forward function as f.

## dippr_105_temperature

The temperature at which the DIPPR form 105 (`dippr_105`) equals the given value, by the derivation and the steps above, with that forward function as f.

## dippr_106_temperature

The temperature at which the DIPPR form 106 (`dippr_106`) equals the given value, by the derivation and the steps above, with that forward function as f.

## dippr_107_temperature

The temperature at which the DIPPR form 107 (`dippr_107`) equals the given value, by the derivation and the steps above, with that forward function as f.


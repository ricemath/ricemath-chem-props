# Methods of src/dippr.rs

The coefficients `c = [A, B, C, D, E]` and `t` (K) are caller inputs; the crate holds none. `c` must be finite and `t` positive for every form. The batch functions are same-as entries.

## dippr_100

**What it calculates.** The DIPPR form 100 with caller coefficients.

**Equation.** `Y = A + B T + C T^2 + D T^3 + E T^4`.

**Steps.** (1) `c` finite, then the extra rules of the form, then `t` positive. (2) Horner's scheme: `(((E t + D) t + C) t + B) t + A`. (3) The result through `value`.

**Range and errors.** See the steps; errors name the argument.

**Source.** Only a paid standard; closed by the owner's decision of 2026-12-25. The forms are named by DIPPR project 801 (work `dippr801`), a paid database; no document was read and the function is not extended in this row.

<!-- dippr_100: only a paid standard; closed by the owner's decision of 2026-12-25 -->

## dippr_101

**What it calculates.** The DIPPR form 101 with caller coefficients.

**Equation.** `Y = exp(A + B/T + C ln T + D T^E)`.

**Steps.** (1) `c` finite, then the extra rules of the form, then `t` positive. (2) `exp` of the sum in the order shown, with `ln` and `pow` of `libm`. (3) The result through `value_positive`.

**Range and errors.** See the steps; errors name the argument.

**Source.** Only a paid standard; closed by the owner's decision of 2026-12-25. The forms are named by DIPPR project 801 (work `dippr801`), a paid database; no document was read and the function is not extended in this row.

<!-- dippr_101: only a paid standard; closed by the owner's decision of 2026-12-25 -->

## dippr_102

**What it calculates.** The DIPPR form 102 with caller coefficients.

**Equation.** `Y = A T^B / (1 + C/T + D/T^2)`.

**Steps.** (1) `c` finite, then the extra rules of the form, then `t` positive. (2) `A pow(t, B)` divided by `(1 + C/t) + D/(t t)`. (3) The result through `value`.

**Range and errors.** See the steps; errors name the argument.

**Source.** Only a paid standard; closed by the owner's decision of 2026-12-25. The forms are named by DIPPR project 801 (work `dippr801`), a paid database; no document was read and the function is not extended in this row.

<!-- dippr_102: only a paid standard; closed by the owner's decision of 2026-12-25 -->

## dippr_104

**What it calculates.** The DIPPR form 104 with caller coefficients.

**Equation.** `Y = A + B/T + C/T^3 + D/T^8 + E/T^9`.

**Steps.** (1) `c` finite, then the extra rules of the form, then `t` positive. (2) powers by products: `t3 = (t t) t`, `t8 = (t3 t3)(t t)`, `t9 = t8 t`. (3) The result through `value`.

**Range and errors.** See the steps; errors name the argument.

**Source.** Only a paid standard; closed by the owner's decision of 2026-12-25. The forms are named by DIPPR project 801 (work `dippr801`), a paid database; no document was read and the function is not extended in this row.

<!-- dippr_104: only a paid standard; closed by the owner's decision of 2026-12-25 -->

## dippr_105

**What it calculates.** The DIPPR form 105 with caller coefficients.

**Equation.** `Y = A / B^(1 + (1 - T/C)^D)`.

**Steps.** (1) `c` finite, then the extra rules of the form, then `t` positive. (2) `w = (C - t)/C`; needs B > 0, C > 0 and `t <= C`. (3) The result through `value`.

**Range and errors.** See the steps; errors name the argument.

**Source.** Only a paid standard; closed by the owner's decision of 2026-12-25. The forms are named by DIPPR project 801 (work `dippr801`), a paid database; no document was read and the function is not extended in this row.

<!-- dippr_105: only a paid standard; closed by the owner's decision of 2026-12-25 -->

## dippr_106

**What it calculates.** The DIPPR form 106 with caller coefficients.

**Equation.** `Y = A w^e, w = 1 - T/Tc, e = B + C Tr + D Tr^2 + E Tr^3, Tr = T/Tc`.

**Steps.** (1) `c` finite, then the extra rules of the form, then `t` positive. (2) `tc` positive, `t <= tc`; `tr2 = tr tr`. (3) The result through `value`.

**Range and errors.** See the steps; errors name the argument.

**Source.** Only a paid standard; closed by the owner's decision of 2026-12-25. The forms are named by DIPPR project 801 (work `dippr801`), a paid database; no document was read and the function is not extended in this row.

<!-- dippr_106: only a paid standard; closed by the owner's decision of 2026-12-25 -->

## dippr_107

**What it calculates.** The DIPPR form 107 with caller coefficients.

**Equation.** `Y = A + B (C/T / sinh(C/T))^2 + D (E/T / cosh(E/T))^2`.

**Steps.** (1) `c` finite, then the extra rules of the form, then `t` positive. (2) needs C > 0 and E > 0; with `u = C/t`, `v = E/t`; an overflow of `sinh` or `cosh` gives the limit 0 of the ratio. (3) The result through `value`.

**Range and errors.** See the steps; errors name the argument.

**Source.** Only a paid standard; closed by the owner's decision of 2026-12-25. The forms are named by DIPPR project 801 (work `dippr801`), a paid database; no document was read and the function is not extended in this row.

<!-- dippr_107: only a paid standard; closed by the owner's decision of 2026-12-25 -->


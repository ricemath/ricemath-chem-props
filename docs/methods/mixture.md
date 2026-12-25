# Methods of src/mixture.rs

The `_u` and `_propagate` forms are same-as entries of the plain functions.

## kay_tc

**What it calculates.** The mole-fraction average of the critical temperatures of the components: `y = sum_i x_i v_i` with `v_i = tc_i` in K.

**Steps.** (1) `x` must be non-empty and as long as the property slice, else `invalid("x")`. (2) Each `x_i` must be finite and at least 0 (`non_negative`); they are summed in order; the sum must be within 1e-9 of 1, else `invalid("x")`. (3) The code adds `x_i v_i` in index order, where each `v_i` must be positive for `tc`. (4) The result goes through `value`.

**Source.** Definition: the average weighted by mole fraction is the rule itself. The name of the rule is only a label; no paper is cited for a formula.

## kay_pc

The same as `kay_tc` with `v_i = pc_i` (Pa), each positive.

## kay_omega

The same as `kay_tc` with `v_i = omega_i` (acentric factors); each `omega_i` only has to be finite, because an acentric factor can be negative.

## lorentz_sigma

**What it calculates.** The collision diameter of an unlike pair, `sigma_ij = (sigma_i + sigma_j) / 2`.

**Steps.** Both diameters must be positive; the code takes their midpoint (`f64::midpoint`) and checks the result with `value`.

**Source.** Definition: the arithmetic mean of two diameters. No paper cited.

## berthelot_epsilon

**What it calculates.** The energy parameter of an unlike pair, `eps_ij = (1 - k_ij) sqrt(eps_i eps_j)`, with the interaction parameter `k_ij`.

**Steps.** `eps_i` and `eps_j` must be finite and at least 0; `k_ij` finite and less than 1, else `invalid("k_ij")`. The code returns `(1 - k_ij) * sqrt(eps_i * eps_j)` with `libm::sqrt`, through `value`.

**Source.** Definition: the geometric mean with a factor; no paper cited.

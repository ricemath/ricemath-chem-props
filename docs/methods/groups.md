# Methods of src/groups.rs

## group_sum

**What it calculates.** The sum of the group contributions of a molecule, `S = sum_k n_k v_k`, where `n_k` is the count of group k and `v_k` its contribution (units of the caller). The group-contribution methods of the crate take `S` as input.

**Definition and derivation.** The group-contribution principle says that a property is a function of the sum of contributions of the groups of the molecule. This function is only the sum: starting from `S_0 = 0` and the rule `S_k = S_(k-1) + n_k v_k` for k = 1 ... K, the result is `S_K`, which is the sum above. There is no fitted number in it.

**Steps the code does.** (1) Each count must be finite and not negative (`non_negative`). (2) `values` must have the length of `counts`, else `invalid("values")`. (3) The accumulator starts at 0 in the number type T. For each pair in index order the code checks that `v` is finite, then adds `n * v`; each product and each addition rounds to T. (4) The result goes through `value` (a non-finite sum is an error).

**Range and errors.** Counts at least 0; values finite; equal lengths; empty slices give 0.

**Source.** Definition; the name of the principle is given for orientation only and no paper is cited as the source of a formula.

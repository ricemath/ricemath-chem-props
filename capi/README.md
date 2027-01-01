# C library

See `docs/c-api.md` for the whole page. The same section on number types:

## Number types

Each function with real inputs takes `double`. Three more forms are there, with a name ending:

- `_f32`: takes and gives `float`. Every function has it, also the functions with a list.
- `_ratio`: takes the struct `rm_ratio { int64_t num; int64_t den; }` for each real input. A ratio is
  rounded one time to `double`. A denominator of 0 is an error. A function with an exact formula (for
  example `lorentz_sigma`) gives its result as an `rm_ratio`; a result that does not fit in 64 bits is
  an error (kind `RM_CHEMPROPS_NO_VALUE`). All other functions give a `double`.
- `_i64`: takes `int64_t` for each real input and gives what `_ratio` gives. It is necessary because C
  changes an `int64_t` to `double` with no message, also above 2^53 (9007199254740992). `_i64` gives an
  error for an integer that `double` cannot hold. An `int32_t` goes into `_i64` with no loss.

A function with a list, a structure or a measured number as input (for example the DIPPR, NASA and
Shomate functions, `group_sum`, the `_u` and `_propagate` functions) has no `_ratio` and no `_i64`
form: its binding cannot carry the numbers with no allocation by the library. The list
`docs/number-forms.tsv` has each form of each function.

```c
    double out = 0.0;
    float single = 0.0f;
    rm_ratio exact = {0, 1};
    rm_ratio half = {5, 2};
    int32_t code;

    code = rm_chemprops_cg_tc_f32(2.0f, &single, NULL);
    printf("f32: code %d, %.4f\n", (int)code, (double)single);
    code = rm_chemprops_cg_tc_ratio(half, &out, NULL);
    printf("ratio: code %d, %.4f\n", (int)code, out);
    code = rm_chemprops_cg_tc_i64(2, &out, NULL);
    printf("i64: code %d, %.4f\n", (int)code, out);
    code = rm_chemprops_lorentz_sigma_ratio(half, half, &exact, NULL);
    printf("exact: code %d, %" PRId64 "/%" PRId64 "\n", (int)code, exact.num, exact.den);
    code = rm_chemprops_cg_tc_i64(INT64_C(9007199254740993), &out, NULL);
    printf("2^53 + 1: kind %d\n", (int)rm_chemprops_error_kind(code));
```
```text
f32: code 0, 125.5484
ratio: code 0, 165.9659
i64: code 0, 125.5484
exact: code 0, 5/2
2^53 + 1: kind 1
```


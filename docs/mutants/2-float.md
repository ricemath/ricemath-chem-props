Previously uncaught: 5; killed by this row: 1; equivalent: 4.

The locations below refer to `<impl Float for f32>::from_f64` in
`src/float.rs`. Production code is unchanged.

| Location | Mutation | Classification and checkable reason |
| --- | --- | --- |
| Line 50, NaN payload | `fraction >> 29` to `fraction << 29` | Killed by `narrowing_preserves_nan_payload_bits_and_sign` in `tests/mutants_2_float.rs`, which requires every non-quiet binary32 payload bit to survive narrowing for both signs and both signaling and quiet inputs. |
| Line 59, shift selection | `exponent < 897` to `exponent <= 897` | Equivalent because at exponent 897 the two branches both select shift 29 (`926 - 897 = 29`). |
| Line 60, implicit leading bit | `fraction \| (1_u64 << 52)` to XOR | Equivalent because the fraction mask clears bit 52, so the operands have no set bit in common. |
| Line 66, result selection | `exponent < 897` to `exponent <= 897` | Equivalent because at exponent 897 the normal branch adds zero to `rounded`, returning exactly the subnormal branch value. |
| Line 74, sign assembly | `sign \| magnitude` to XOR | Equivalent because `sign` can set only bit 31 and every magnitude branch produces bits below bit 31, including rounding overflow to positive infinity. |

The tests use binary floating-point encodings and exact widening of binary32
NaNs, rather than property data or a duplicate narrowing implementation.
`narrowing_quiets_nan_with_only_discarded_payload` additionally checks that a
signaling NaN remains a signed quiet NaN when its entire payload is discarded.

Validation with cargo-mutants 27.1.0 tested 65 mutants: 61 caught, four missed
(the four equivalents above), zero timeouts and zero unviable builds. The NaN
payload shift mutation was confirmed caught. The sweep used two jobs to respect
the repository CPU limit, with temporary files on the checkout filesystem.
The initial sweep could not complete because `/tmp` ran out of space.

Both new tests pass in default and no-default-features builds in 0.00 seconds;
workspace tests, formatting and clippy also pass. The full gate passed every
step before the XLL Wine harness, which could not start because Wine tried to
create its server directory under read-only `/run/user/1000/wine`. Setting a
writable `XDG_RUNTIME_DIR` and retrying the harness directly did not resolve
that environment restriction, so the gate did not reach `GATE GREEN`.

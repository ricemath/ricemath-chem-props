# Batch benchmarks

Processor family: Intel Core i7-11850H (11th generation), x86-64, AVX2.
Compiler: rustc 1.100.0 (0ef1bc386 2026-11-09).
Measured on 2026-12-14 in the Cargo bench profile. Selected SIMD kernel: `avx2`.
No target CPU flags were set. NEON timings were not measured.

Repeat from the repository root:

```sh
nice -n 10 cargo bench --offline --locked -j 2 --features simd --bench batch -- --test --ignored --nocapture
```

The program uses the stable Rust test harness. `--test` runs its ignored timing test.
It needs a processor on which `batch_kernel()` selects AVX2 or NEON.
It adds no dependency. The explicit timing test takes less than one minute.

Each number is nanoseconds per call over the full input slice. Lower is faster.
The scalar loop calls the scalar function for each element. The scalar batch
uses `force_scalar_kernel(true)`. The SIMD batch lets the dispatcher select AVX2.
Each route writes the same result slice type. Inputs and outputs pass through
`black_box`. All routes are checked for equal result bits outside the timed loop.

Inputs are invented coefficients and temperatures from 250 K to 1249 K.
Both float types compute in `f64`, as the scalar API requires.
Allocation and warm-up are outside the timed intervals.
Each cell is the median of seven samples. Each sample runs
`max(2000000 / elements, 5)` calls. The three routes run in column order.
Results include input checks, output checks, dispatch, and output writes.
The numbers can vary with processor load and clock speed.

| Function | Type | Elements | Scalar loop (ns) | Scalar batch (ns) | SIMD batch (ns) |
|---|---|---:|---:|---:|---:|
| `dippr_100_batch` | f32 | 64 | 2630.0 | 1360.0 | 1056.0 |
| `dippr_100_batch` | f32 | 1000 | 22978.0 | 21314.0 | 14691.0 |
| `dippr_100_batch` | f32 | 100000 | 2608550.0 | 2792380.0 | 2003814.0 |
| `nasa7_cp_r_batch` | f32 | 64 | 1366.0 | 1519.0 | 3956.0 |
| `nasa7_cp_r_batch` | f32 | 1000 | 23044.0 | 23259.0 | 15441.0 |
| `nasa7_cp_r_batch` | f32 | 100000 | 2265882.0 | 1988940.0 | 1395336.0 |
| `shomate_cp_batch` | f32 | 64 | 1618.0 | 1814.0 | 962.0 |
| `shomate_cp_batch` | f32 | 1000 | 23618.0 | 22580.0 | 16888.0 |
| `shomate_cp_batch` | f32 | 100000 | 2653432.0 | 2536265.0 | 1889285.0 |
| `dippr_100_batch` | f64 | 64 | 661.0 | 763.0 | 874.0 |
| `dippr_100_batch` | f64 | 1000 | 11511.0 | 6653.0 | 13770.0 |
| `dippr_100_batch` | f64 | 100000 | 1228952.0 | 974540.0 | 1074802.0 |
| `nasa7_cp_r_batch` | f64 | 64 | 798.0 | 937.0 | 2856.0 |
| `nasa7_cp_r_batch` | f64 | 1000 | 10580.0 | 7838.0 | 11280.0 |
| `nasa7_cp_r_batch` | f64 | 100000 | 1093744.0 | 819496.0 | 1892648.0 |
| `shomate_cp_batch` | f64 | 64 | 1174.0 | 909.0 | 745.0 |
| `shomate_cp_batch` | f64 | 1000 | 24885.0 | 8717.0 | 12364.0 |
| `shomate_cp_batch` | f64 | 100000 | 1797215.0 | 947021.0 | 1793818.0 |

SIMD gives a smaller gain than the lane count might suggest.
At 1000 and 100000 elements, the `f32` SIMD batch is faster than the scalar batch.
The `f64` SIMD batch is usually slower than the scalar batch in this run.
Small batches show mixed results. SIMD does not guarantee a speed increase.
These measurements overlapped with the repository gate, so load adds noise.
Use the repeat command under your application load before you choose a route.

The test `batch_benchmark_table_and_repeat_command` in `tests/fn_docs.rs`
checks the table format. The test `simd_feature_instructions_and_result_bits`
in `tests/readme_for_users.rs` checks the README instructions. Existing batch tests check
scalar and SIMD result bits, including invalid inputs and slice tails.

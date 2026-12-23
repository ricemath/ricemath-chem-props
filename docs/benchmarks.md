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
| `dippr_100_batch` | f32 | 64 | 1319.0 | 1299.0 | 1032.0 |
| `dippr_100_batch` | f32 | 1000 | 25162.0 | 20442.0 | 30434.0 |
| `dippr_100_batch` | f32 | 100000 | 2399436.0 | 2191563.0 | 1705951.0 |
| `nasa7_cp_r_batch` | f32 | 64 | 1349.0 | 1497.0 | 1200.0 |
| `nasa7_cp_r_batch` | f32 | 1000 | 19750.0 | 20865.0 | 17389.0 |
| `nasa7_cp_r_batch` | f32 | 100000 | 2110477.0 | 2254335.0 | 1615898.0 |
| `shomate_cp_batch` | f32 | 64 | 1421.0 | 1534.0 | 1179.0 |
| `shomate_cp_batch` | f32 | 1000 | 24898.0 | 22618.0 | 16726.0 |
| `shomate_cp_batch` | f32 | 100000 | 2347586.0 | 2769437.0 | 3046416.0 |
| `dippr_100_batch` | f64 | 64 | 609.0 | 351.0 | 579.0 |
| `dippr_100_batch` | f64 | 1000 | 7727.0 | 6473.0 | 10761.0 |
| `dippr_100_batch` | f64 | 100000 | 2235824.0 | 734835.0 | 1005711.0 |
| `nasa7_cp_r_batch` | f64 | 64 | 838.0 | 557.0 | 663.0 |
| `nasa7_cp_r_batch` | f64 | 1000 | 9893.0 | 7238.0 | 9782.0 |
| `nasa7_cp_r_batch` | f64 | 100000 | 964066.0 | 1234418.0 | 1238678.0 |
| `shomate_cp_batch` | f64 | 64 | 915.0 | 565.0 | 747.0 |
| `shomate_cp_batch` | f64 | 1000 | 14568.0 | 8948.0 | 10910.0 |
| `shomate_cp_batch` | f64 | 100000 | 1572129.0 | 1206909.0 | 1200236.0 |

SIMD gives a smaller gain than the lane count might suggest.
Compare all three columns. A batch call can be slower than a scalar loop.
The gain depends on the function, float type, and slice size. SIMD does not guarantee a speed increase.
Use the repeat command under your application load before you choose a route.

The test `batch_benchmark_table_and_repeat_command` in `tests/fn_docs.rs`
checks the table format. The test `simd_feature_instructions_and_result_bits`
in `tests/readme_for_users.rs` checks the README instructions. Existing batch tests check
scalar and SIMD result bits, including invalid inputs and slice tails.

## Plain scalar calls before uncertainty support

Measured on 2026-12-23 against source head
`a306af38fbd1a73e0f48988ad6f19b82c11a69bc` (library sources unchanged).
Compiler: rustc 1.100.0 (0ef1bc386 2026-11-09), Cargo bench profile,
default features, no target CPU flags. No extra dependency is needed.
These three common scalar entry points cover vapor pressure, general property
polynomials and ideal-gas heat capacity. The repository has no caller telemetry
to establish a usage ranking.

Repeat from the repository root:

```sh
nice -n 10 cargo bench --offline --locked -j 2 --bench plain_calls -- --test --ignored --nocapture
```

The stable Rust harness runs one explicit ignored timing test. Each row reports
the median of seven samples of 200000 calls, in nanoseconds per call. Warm-up
runs before timing. Inputs and results pass through `black_box`; the timings
include scalar input and output checks and exclude allocation and output text.
Invented inputs use t=350 K, Antoine coefficients (4.5,1500,-60), DIPPR100
coefficients (2,0.5,0.001,0,0), and NASA7 coefficients
(3,0.001,0.000001,0,0,100,2). Both f32 and f64 use f64 internally.
The complete timing test took 0.13 s. Clock speed and system load affect results;
these are observations, not performance thresholds.

| Function | Type | Plain call (ns) |
|---|---|---:|
| `antoine_pressure` | f64 | 15.20 |
| `dippr_100` | f64 | 5.24 |
| `nasa7_cp_r` | f64 | 9.65 |
| `antoine_pressure` | f32 | 30.07 |
| `dippr_100` | f32 | 16.35 |
| `nasa7_cp_r` | f32 | 10.42 |

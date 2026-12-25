# Methods of src/lib.rs

## force_scalar_kernel

**What it calculates.** Nothing numeric. It is a test hook of the feature `simd`: `force_scalar_kernel(true)` makes the batch functions use the scalar kernel, `false` lets the run-time check of the CPU choose again.

**Steps the code does.** It passes the flag to the internal SIMD module, which stores it for the next batch call. `batch_kernel` reports the result.

**Range and errors.** Any flag; no error.

**Source.** A definition of a switch; no external source.

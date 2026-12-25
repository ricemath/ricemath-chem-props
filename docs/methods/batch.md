# Methods of src/batch.rs

The three batch functions (`dippr_100_batch`, `nasa7_cp_r_batch`, `shomate_cp_batch`) are same-as entries: each applies the plain function to every temperature of a slice and has no method of its own. Only `batch_kernel` has a section.

## batch_kernel

**What it calculates.** The name of the kernel that the batch functions use now, as a `&'static str`.

**Steps the code does.** With the feature `simd` it returns the name that the SIMD module reports (the kernel that the run-time check chose, or "scalar" when `force_scalar_kernel` pinned it). Without the feature it returns "scalar".

**Range and errors.** No input, no error.

**Source.** A definition: a read of a state of this crate. No external source.

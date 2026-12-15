//! Dependency-free batch timings. Run the ignored test with `cargo bench`.

#[cfg(all(test, feature = "simd"))]
mod timings {
    use core::hint::black_box;
    use core::time::Duration;
    use ricemath_chem_props::{
        BatchError, Error, Float, batch_kernel, dippr_100, dippr_100_batch, nasa7_cp_r,
        nasa7_cp_r_batch, shomate_cp, shomate_cp_batch, simd_hook::force_scalar_kernel,
    };
    use std::io::{self, Write};
    use std::time::Instant;

    // Allocation, warm-up and bit checks are outside the timed intervals.
    fn measure(mut run: impl FnMut(), iterations: u32) -> f64 {
        run();
        let mut samples = [Duration::ZERO; 7];
        for sample in &mut samples {
            let start = Instant::now();
            for _ in 0..iterations {
                run();
            }
            *sample = start.elapsed() / iterations;
        }
        samples.sort_unstable();
        samples[3].as_secs_f64() * 1e9
    }

    fn check_bits<T: Float>(actual: &[Result<T, Error>], reference: &[Result<T, Error>]) {
        for (actual, reference) in actual.iter().zip(reference) {
            assert!(reference.is_ok());
            assert_eq!(
                actual.as_ref().map(|v| v.to_f64().to_bits()),
                reference.as_ref().map(|v| v.to_f64().to_bits())
            );
        }
    }

    fn function<T: Float, const N: usize>(
        name: &str,
        kind: &str,
        coefficients: [f64; N],
        scalar: impl Fn(&[T; N], T) -> Result<T, Error>,
        batch: impl Fn(&[T; N], &[T], &mut [Result<T, Error>]) -> Result<(), BatchError>,
    ) -> io::Result<()> {
        let c = coefficients.map(T::from_f64);
        for size in [64_u32, 1000, 100_000] {
            let t: Vec<T> = (0..size)
                .map(|i| T::from_f64(250.0 + f64::from(i % 1000)))
                .collect();
            let reference: Vec<_> = t.iter().map(|&ti| scalar(&c, ti)).collect();
            let mut out = vec![Ok(T::from_f64(0.0)); t.len()];
            let iterations = (2_000_000 / size).max(5);
            let scalar_ns = measure(
                || {
                    let coefficients = black_box(&c);
                    for (&ti, result) in black_box(&t).iter().zip(out.iter_mut()) {
                        *result = scalar(coefficients, ti);
                    }
                    black_box(&out);
                },
                iterations,
            );
            check_bits(&out, &reference);
            force_scalar_kernel(true);
            assert_eq!(batch_kernel(), "scalar");
            let batch_ns = measure(
                || {
                    assert!(batch(black_box(&c), black_box(&t), black_box(&mut out)).is_ok());
                    black_box(&out);
                },
                iterations,
            );
            check_bits(&out, &reference);
            force_scalar_kernel(false);
            let simd_ns = measure(
                || {
                    assert!(batch(black_box(&c), black_box(&t), black_box(&mut out)).is_ok());
                    black_box(&out);
                },
                iterations,
            );
            check_bits(&out, &reference);
            writeln!(
                io::stdout().lock(),
                "| `{name}` | {kind} | {size} | {scalar_ns:.1} | {batch_ns:.1} | {simd_ns:.1} |"
            )?;
        }
        Ok(())
    }

    fn functions<T: Float>(kind: &str) -> io::Result<()> {
        // Invented coefficients exercise every term; these are not property data.
        function::<T, 5>(
            "dippr_100_batch",
            kind,
            [2.0, 0.5, 0.001, -1e-7, 1e-11],
            dippr_100,
            dippr_100_batch,
        )?;
        function::<T, 7>(
            "nasa7_cp_r_batch",
            kind,
            [3.0, 0.001, -1e-7, 1e-11, -1e-15, 0.2, 0.4],
            nasa7_cp_r,
            nasa7_cp_r_batch,
        )?;
        function::<T, 8>(
            "shomate_cp_batch",
            kind,
            [3.0, 0.5, 0.01, -0.001, 0.02, 0.3, 0.4, 0.5],
            shomate_cp,
            shomate_cp_batch,
        )
    }

    // Given valid invented inputs, when timed, then all three routes have identical bits.
    #[test]
    #[ignore = "explicit performance measurement; not a regression timing threshold"]
    fn batch_timings() -> io::Result<()> {
        force_scalar_kernel(false);
        let kernel = batch_kernel();
        assert_ne!(kernel, "scalar", "this measurement requires AVX2 or NEON");
        writeln!(io::stdout().lock(), "Selected SIMD kernel: {kernel}")?;
        writeln!(
            io::stdout().lock(),
            "| Function | Type | Elements | Scalar loop (ns) | Scalar batch (ns) | SIMD batch (ns) |"
        )?;
        writeln!(io::stdout().lock(), "|---|---|---:|---:|---:|---:|")?;
        functions::<f32>("f32")?;
        functions::<f64>("f64")
    }
}

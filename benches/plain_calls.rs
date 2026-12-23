//! Dependency-free plain call timings. Use the repeat command in docs/benchmarks.md.
#[cfg(test)]
mod timings {
    use core::hint::black_box;
    use ricemath_chem_props::{Float, antoine_pressure, dippr_100, nasa7_cp_r};
    use std::{
        io::{self, Write},
        time::Instant,
    };

    fn measure(mut call: impl FnMut(), count: u32) -> f64 {
        call();
        let mut samples = [0.0; 7];
        for sample in &mut samples {
            let start = Instant::now();
            for _ in 0..count {
                call();
            }
            *sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(count);
        }
        samples.sort_by(f64::total_cmp);
        samples[3]
    }

    fn report<T: Float>(kind: &str) -> io::Result<()> {
        let v = T::from_f64;
        let polynomial = [2.0, 0.5, 0.001, 0.0, 0.0].map(v);
        let nasa = [3.0, 0.001, 0.000_001, 0.0, 0.0, 100.0, 2.0].map(v);
        let p = measure(
            || {
                let _ = black_box(antoine_pressure(
                    black_box(v(4.5)),
                    black_box(v(1500.0)),
                    black_box(v(-60.0)),
                    black_box(v(350.0)),
                ));
            },
            200_000,
        );
        let d = measure(
            || {
                let _ = black_box(dippr_100(black_box(&polynomial), black_box(v(350.0))));
            },
            200_000,
        );
        let n = measure(
            || {
                let _ = black_box(nasa7_cp_r(black_box(&nasa), black_box(v(350.0))));
            },
            200_000,
        );
        let mut output = io::stdout().lock();
        writeln!(output, "| `antoine_pressure` | {kind} | {p:.2} |")?;
        writeln!(output, "| `dippr_100` | {kind} | {d:.2} |")?;
        writeln!(output, "| `nasa7_cp_r` | {kind} | {n:.2} |")
    }

    #[test]
    #[ignore = "explicit benchmark; timing is not a correctness assertion"]
    fn plain_calls() -> io::Result<()> {
        report::<f64>("f64")?;
        report::<f32>("f32")
    }
}

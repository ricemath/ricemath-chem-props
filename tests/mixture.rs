//! Replays `tests/data/mixture.tsv` (generator `tools/oracle/gen_mixture.py`) through the mixture
//! rules and checks the error rows.
use ricemath_chem_props::Error;
use ricemath_chem_props::mixture::{berthelot_epsilon, kay_omega, kay_pc, kay_tc, lorentz_sigma};

const DATA: &str = include_str!("data/mixture.tsv");

fn nums(s: &str) -> Vec<f64> {
    s.split(' ').map(|v| v.parse().unwrap()).collect()
}

#[test]
fn reference_rows_agree_with_the_generator() {
    // Given exact and 60-digit references, when each rule runs, then it agrees within 4 eps.
    let mut rows = 0;
    for line in DATA.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let want: f64 = f[4].parse().unwrap();
        let got = match f[0] {
            "kay_tc" => kay_tc(&nums(f[1]), &nums(f[2])),
            "kay_pc" => kay_pc(&nums(f[1]), &nums(f[2])),
            "kay_omega" => kay_omega(&nums(f[1]), &nums(f[2])),
            "lorentz_sigma" => lorentz_sigma(f[1].parse().unwrap(), f[2].parse().unwrap()),
            "berthelot_epsilon" => berthelot_epsilon(
                f[1].parse().unwrap(),
                f[2].parse().unwrap(),
                f[3].parse().unwrap(),
            ),
            other => panic!("unknown {other}"),
        }
        .unwrap();
        assert!(
            (got - want).abs() <= 4.0 * f64::EPSILON * want.abs().max(1e-300),
            "{line}: {got}"
        );
        rows += 1;
    }
    assert_eq!(rows, 19);
}

fn invalid(r: Result<f64, Error>, arg: &str) {
    assert!(
        matches!(r, Err(Error::InvalidInput { name, .. }) if name == arg),
        "{arg}: {r:?}"
    );
}

#[test]
fn invalid_inputs_name_the_argument() {
    // Given one bad argument at a time, when called, then InvalidInput names that argument.
    invalid(kay_tc(&[], &[]), "x");
    invalid(kay_tc(&[0.5, 0.5], &[300.0]), "x");
    invalid(kay_tc(&[0.5, 0.6], &[300.0, 400.0]), "x");
    invalid(kay_tc(&[-0.5, 1.5], &[300.0, 400.0]), "x");
    invalid(kay_tc(&[0.5, 0.5], &[300.0, 0.0]), "tc");
    invalid(kay_pc(&[0.5, 0.5], &[f64::NAN, 1.0]), "pc");
    invalid(kay_omega(&[0.5, 0.5], &[0.1, f64::INFINITY]), "omega");
    invalid(lorentz_sigma(0.0, 1.0), "sigma_i");
    invalid(lorentz_sigma(1.0, f64::NAN), "sigma_j");
    invalid(berthelot_epsilon(-1.0, 1.0, 0.0), "eps_i");
    invalid(berthelot_epsilon(1.0, -1.0, 0.0), "eps_j");
    invalid(berthelot_epsilon(1.0, 1.0, 1.0), "k_ij");
    invalid(berthelot_epsilon(1.0, 1.0, f64::NAN), "k_ij");
}

#[test]
fn f32_is_the_rounded_result() {
    let t = kay_tc(&[0.25_f32, 0.75], &[400.0, 600.0]).unwrap();
    assert_eq!(t, 550.0_f32);
}

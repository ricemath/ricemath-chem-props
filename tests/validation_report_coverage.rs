//! Checks that every function documented in `docs/pages/functions.md` is either
//! in `docs/validation-report.json` or listed in `NOT_IN_REPORT` with a reason,
//! and never in both.

use std::collections::{HashMap, HashSet};

const UNCERTAIN_REASON: &str =
    "uncertainty wrapper; value matches plain function bit-for-bit, derivatives checked in tests/uncertain_chem.rs";

/// Documented functions that intentionally have no entry in `docs/validation-report.json`,
/// paired with the reason.
const NOT_IN_REPORT: &[(&str, &str)] = &[
    (
        "is_inchikey",
        "string syntax predicate with no numerical reference rows",
    ),
    (
        "Compound::new",
        "key constructor with no numerical reference rows",
    ),
    (
        "batch_kernel",
        "returns active batch kernel name; no numerical reference rows",
    ),
    (
        "dippr_100_batch",
        "batch wrapper checked bit-for-bit against dippr_100 in tests/batch.rs",
    ),
    (
        "nasa7_cp_r_batch",
        "batch wrapper checked bit-for-bit against nasa7_cp_r in tests/batch.rs",
    ),
    (
        "shomate_cp_batch",
        "batch wrapper checked bit-for-bit against shomate_cp in tests/batch.rs",
    ),
    ("cg_tc_u", UNCERTAIN_REASON),
    ("cg_tc_propagate", UNCERTAIN_REASON),
    ("cg_pc_u", UNCERTAIN_REASON),
    ("cg_pc_propagate", UNCERTAIN_REASON),
    ("cg_vc_u", UNCERTAIN_REASON),
    ("cg_vc_propagate", UNCERTAIN_REASON),
    ("cg_tb_u", UNCERTAIN_REASON),
    ("cg_tb_propagate", UNCERTAIN_REASON),
    ("cg_tm_u", UNCERTAIN_REASON),
    ("cg_tm_propagate", UNCERTAIN_REASON),
    ("cg_omega_u", UNCERTAIN_REASON),
    ("cg_omega_propagate", UNCERTAIN_REASON),
    ("rackett_volume_u", UNCERTAIN_REASON),
    ("rackett_volume_propagate", UNCERTAIN_REASON),
    ("rackett_volume_ref_u", UNCERTAIN_REASON),
    ("rackett_volume_ref_propagate", UNCERTAIN_REASON),
    ("costald_volume_u", UNCERTAIN_REASON),
    ("costald_volume_propagate", UNCERTAIN_REASON),
    ("joback_tb_u", UNCERTAIN_REASON),
    ("joback_tb_propagate", UNCERTAIN_REASON),
    ("joback_tm_u", UNCERTAIN_REASON),
    ("joback_tm_propagate", UNCERTAIN_REASON),
    ("joback_tc_u", UNCERTAIN_REASON),
    ("joback_tc_propagate", UNCERTAIN_REASON),
    ("joback_pc_u", UNCERTAIN_REASON),
    ("joback_pc_propagate", UNCERTAIN_REASON),
    ("joback_vc_u", UNCERTAIN_REASON),
    ("joback_vc_propagate", UNCERTAIN_REASON),
    ("joback_hf_u", UNCERTAIN_REASON),
    ("joback_hf_propagate", UNCERTAIN_REASON),
    ("joback_gf_u", UNCERTAIN_REASON),
    ("joback_gf_propagate", UNCERTAIN_REASON),
    ("joback_hvap_u", UNCERTAIN_REASON),
    ("joback_hvap_propagate", UNCERTAIN_REASON),
    ("joback_hfus_u", UNCERTAIN_REASON),
    ("joback_hfus_propagate", UNCERTAIN_REASON),
    ("lydersen_tc_u", UNCERTAIN_REASON),
    ("lydersen_tc_propagate", UNCERTAIN_REASON),
    ("lydersen_pc_u", UNCERTAIN_REASON),
    ("lydersen_pc_propagate", UNCERTAIN_REASON),
    ("lydersen_vc_u", UNCERTAIN_REASON),
    ("lydersen_vc_propagate", UNCERTAIN_REASON),
    ("lorentz_sigma_u", UNCERTAIN_REASON),
    ("lorentz_sigma_propagate", UNCERTAIN_REASON),
    ("berthelot_epsilon_u", UNCERTAIN_REASON),
    ("berthelot_epsilon_propagate", UNCERTAIN_REASON),
    ("letsou_stiel_viscosity_u", UNCERTAIN_REASON),
    ("letsou_stiel_viscosity_propagate", UNCERTAIN_REASON),
    ("chapman_enskog_viscosity_u", UNCERTAIN_REASON),
    ("chapman_enskog_viscosity_propagate", UNCERTAIN_REASON),
    ("sato_riedel_conductivity_u", UNCERTAIN_REASON),
    ("sato_riedel_conductivity_propagate", UNCERTAIN_REASON),
    ("eucken_conductivity_u", UNCERTAIN_REASON),
    ("eucken_conductivity_propagate", UNCERTAIN_REASON),
    ("eucken_modified_conductivity_u", UNCERTAIN_REASON),
    ("eucken_modified_conductivity_propagate", UNCERTAIN_REASON),
    ("antoine_pressure_u", UNCERTAIN_REASON),
    ("antoine_pressure_propagate", UNCERTAIN_REASON),
    ("antoine_temperature_u", UNCERTAIN_REASON),
    ("antoine_temperature_propagate", UNCERTAIN_REASON),
    ("record_eval_u", UNCERTAIN_REASON),
    ("record_eval_propagate", UNCERTAIN_REASON),
    ("lee_kesler_pressure_u", UNCERTAIN_REASON),
    ("lee_kesler_pressure_propagate", UNCERTAIN_REASON),
    ("ambrose_walton_pressure_u", UNCERTAIN_REASON),
    ("ambrose_walton_pressure_propagate", UNCERTAIN_REASON),
    ("acentric_factor_u", UNCERTAIN_REASON),
    ("acentric_factor_propagate", UNCERTAIN_REASON),
    ("lee_kesler_acentric_u", UNCERTAIN_REASON),
    ("lee_kesler_acentric_propagate", UNCERTAIN_REASON),
    ("watson_enthalpy_u", UNCERTAIN_REASON),
    ("watson_enthalpy_propagate", UNCERTAIN_REASON),
    ("pitzer_enthalpy_u", UNCERTAIN_REASON),
    ("pitzer_enthalpy_propagate", UNCERTAIN_REASON),
    ("riedel_enthalpy_u", UNCERTAIN_REASON),
    ("riedel_enthalpy_propagate", UNCERTAIN_REASON),
    ("chen_enthalpy_u", UNCERTAIN_REASON),
    ("chen_enthalpy_propagate", UNCERTAIN_REASON),
];

fn documented_functions(markdown: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in markdown.lines() {
        let Some(heading) = line.strip_prefix("### ") else {
            continue;
        };
        for part in heading.split(',') {
            let name = part.trim().trim_matches('`');
            if !name.is_empty() {
                names.push(name.to_owned());
            }
        }
    }
    names
}

fn report_functions(json: &str) -> HashSet<String> {
    let mut names = HashSet::new();
    for line in json.lines() {
        if let Some(rest) = line.split("\"name\":\"").nth(1) {
            if let Some(name) = rest.split('"').next() {
                names.insert(name.to_owned());
            }
        }
    }
    names
}

fn check_coverage(
    documented: &[String],
    in_report: &HashSet<String>,
    not_in_report: &[(&str, &str)],
) -> Result<(), String> {
    let mut excluded = HashMap::new();
    for &(name, reason) in not_in_report {
        if reason.trim().is_empty() {
            return Err(format!("NOT_IN_REPORT entry `{name}` has an empty reason"));
        }
        if excluded.insert(name, reason).is_some() {
            return Err(format!("duplicate NOT_IN_REPORT entry `{name}`"));
        }
        if in_report.contains(name) {
            return Err(format!(
                "`{name}` is in both docs/validation-report.json and NOT_IN_REPORT"
            ));
        }
    }
    let doc_set: HashSet<&str> = documented.iter().map(String::as_str).collect();
    for &name in excluded.keys() {
        if !doc_set.contains(name) {
            return Err(format!(
                "NOT_IN_REPORT entry `{name}` is not documented in docs/pages/functions.md"
            ));
        }
    }
    let mut missing = Vec::new();
    for name in documented {
        if !in_report.contains(name) && !excluded.contains_key(name.as_str()) {
            missing.push(name.as_str());
        }
    }
    if !missing.is_empty() {
        return Err(format!(
            "documented functions neither in report nor in NOT_IN_REPORT: {}",
            missing.join(", ")
        ));
    }
    Ok(())
}

#[test]
fn every_documented_function_is_in_report_or_not_in_report() {
    // Given docs/pages/functions.md and docs/validation-report.json,
    // when coverage is checked, then every documented function is in one list and never both.
    let documented = documented_functions(include_str!("../docs/pages/functions.md"));
    let in_report = report_functions(include_str!("../docs/validation-report.json"));
    assert!(documented.len() >= 70);
    assert!(in_report.len() >= 70);
    if let Err(err) = check_coverage(&documented, &in_report, NOT_IN_REPORT) {
        panic!("{err}");
    }
}

#[test]
fn coverage_check_rejects_missing_overlap_and_empty_reason() {
    // Given synthetic inputs, when a function is uncovered, duplicated, or lacks a reason,
    // then check_coverage returns an error.
    let docs = vec!["foo".to_owned(), "bar".to_owned()];
    let report = HashSet::from(["foo".to_owned()]);
    assert!(check_coverage(&docs, &report, &[]).is_err());
    assert!(check_coverage(&docs, &report, &[("bar", "   ")]).is_err());
    assert!(check_coverage(&docs, &report, &[("foo", "reason"), ("bar", "reason")]).is_err());
    assert!(check_coverage(&docs, &report, &[("bar", "no reference rows")]).is_ok());
}

#[test]
fn readmes_do_not_state_stale_validation_report_counts() {
    // Given python/README.md and wasm/js/README.md,
    // when read, then neither states the outdated 118/59 validation report count.
    for (name, text) in [
        ("python/README.md", include_str!("../python/README.md")),
        ("wasm/js/README.md", include_str!("../wasm/js/README.md")),
    ] {
        assert!(
            !text.contains("118 function and type entries for 59 functions"),
            "{name} still contains stale validation report count"
        );
    }
}

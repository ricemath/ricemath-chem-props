//! Pure-component property correlations and estimation methods for `f32` and `f64`.
//!
//! Release 0.1 holds the equations, not the data: vapor pressure (Antoine, Wagner, Lee-Kesler,
//! Ambrose-Walton), the DIPPR equation forms 100 to 107, ideal-gas heat capacity, enthalpy and
//! entropy polynomials (NASA 7-term and 9-term, Shomate), saturated liquid volume (Rackett,
//! COSTALD), viscosity and thermal conductivity estimates (Letsou-Stiel, Chapman-Enskog,
//! Sato-Riedel, Eucken), the enthalpy of vaporization (Watson, Pitzer, Riedel, Chen), the
//! group-contribution estimates of Joback, Lydersen and Constantinou-Gani, and a loader for
//! caller coefficient records. Every function is generic over the sealed trait [`Float`] and
//! returns a value or an [`Error`].
//!
//! All correlation functions and loader types are available at the crate root and through
//! their module paths. [`Compound`] provides the compound key.
//!
//! All coefficients and group contributions are caller inputs: the crate embeds no property
//! data (the licence rules of the plan). Compounds are keyed by name, `InChIKey` and `PubChem`
//! CID, never by CAS number. The functions compute in `f64` also for `f32` arguments and round
//! the result.
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_chem_props::{antoine_pressure, antoine_temperature};
//! // test coefficients, not property data: log10(p) = 4.5 - 1500 / (t - 60)
//! let p = antoine_pressure(4.5_f64, 1500.0, -60.0, 400.0).unwrap();
//! let t = antoine_temperature(4.5_f64, 1500.0, -60.0, p).unwrap();
//! assert!((t - 400.0).abs() < 1e-9);
//! ```
//! Given the crate, when all correlation functions and loader types are imported at the
//! root, then this example compiles.
//!
//! ```
//! use ricemath_chem_props::{
//!     cg_tc, cg_pc, cg_vc, cg_tb, cg_tm, cg_omega, rackett_volume, rackett_volume_ref, costald_volume,
//!     dippr_100, dippr_101, dippr_102, dippr_104, dippr_105, dippr_106, dippr_107, group_sum,
//!     joback_tb, joback_tm, joback_tc, joback_pc, joback_vc, joback_hf, joback_gf, joback_hvap,
//!     joback_hfus, joback_cp, joback_viscosity, parse_record, record_eval, lydersen_tc, lydersen_pc,
//!     lydersen_vc, nasa7_cp_r, nasa7_h_rt, nasa7_s_r, nasa9_cp_r, nasa9_h_rt, nasa9_s_r, shomate_cp,
//!     shomate_enthalpy, shomate_entropy, letsou_stiel_viscosity, chapman_enskog_viscosity,
//!     sato_riedel_conductivity, eucken_conductivity, eucken_modified_conductivity, antoine_pressure,
//!     antoine_temperature, wagner_pressure, wagner36_pressure, lee_kesler_pressure,
//!     ambrose_walton_pressure, acentric_factor, lee_kesler_acentric, watson_enthalpy, pitzer_enthalpy,
//!     riedel_enthalpy, chen_enthalpy, Form, Record,
//! };
//! ```
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]
#![cfg_attr(not(feature = "std"), no_std)]

mod batch;
mod compound;
mod error;
mod float;
mod number;
#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

/// Test hook of the feature `simd`: forces the scalar batch kernel.
#[cfg(feature = "simd")]
#[doc(hidden)]
pub mod simd_hook {
    /// Forces the scalar kernel (`true`) or lets the run-time check choose (`false`).
    ///
    /// # Usage
    /// Compare the scalar kernel with the SIMD kernel in a test.
    ///
    /// # Examples
    /// ```
    /// use ricemath_chem_props::simd_hook::force_scalar_kernel;
    /// force_scalar_kernel(true);
    /// assert_eq!(ricemath_chem_props::batch_kernel(), "scalar");
    /// force_scalar_kernel(false);
    /// ```
    ///
    /// # How it fits
    ///
    /// Call this function before a batch call to pin the scalar kernel, for example in a test. Call [`batch_kernel`](crate::batch_kernel) after it to read the kernel name. The batch functions, such as [`dippr_100_batch`](crate::dippr_100_batch), then use that kernel. Read about [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).
    ///
    /// # See also
    /// [`batch_kernel`](crate::batch_kernel) for the name of the kernel in use.
    pub fn force_scalar_kernel(on: bool) {
        crate::simd::force_scalar_kernel(on);
    }
}

pub mod constantinou_gani;
pub mod density;
pub mod dippr;
pub mod groups;
pub mod inverse;
pub mod joback;
pub mod loader;
pub mod lydersen;
pub mod mixture;
pub mod nasa;
pub mod transport;
pub mod uncertain;
pub mod vapor;
pub mod vapor_cs;
pub mod vaporization;

// Correlation functions and loader types are also available at the crate root.
/// Numerical accuracy: batch lanes match the scalar results bit for bit on invented inputs.
/// Predictive accuracy: agreement with physical measurements is not guaranteed;
/// it depends on the caller's inputs and the scalar correlation's applicability and range.
#[doc(inline)]
pub use batch::{BatchError, batch_kernel, dippr_100_batch, nasa7_cp_r_batch, shomate_cp_batch};

pub use compound::{Compound, INCHIKEY_LEN, is_inchikey};

/// Numerical accuracy: fixture bounds check equation evaluation on invented inputs.
/// Predictive accuracy: agreement with physical measurements is not guaranteed;
/// it depends on the caller's inputs and the correlation's applicability and range.
#[doc(inline)]
pub use constantinou_gani::{
    cg_omega, cg_omega_propagate, cg_omega_u, cg_pc, cg_pc_propagate, cg_pc_u, cg_tb,
    cg_tb_propagate, cg_tb_u, cg_tc, cg_tc_propagate, cg_tc_u, cg_tm, cg_tm_propagate, cg_tm_u,
    cg_vc, cg_vc_propagate, cg_vc_u,
};
pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};

/// Numerical accuracy: fixture bounds check equation evaluation on invented inputs.
/// Predictive accuracy: agreement with physical measurements is not guaranteed;
/// it depends on the caller's inputs and the correlation's applicability and range.
#[doc(inline)]
pub use density::{
    costald_volume, costald_volume_propagate, costald_volume_u, rackett_volume,
    rackett_volume_propagate, rackett_volume_ref, rackett_volume_ref_propagate,
    rackett_volume_ref_u, rackett_volume_u,
};

/// Numerical accuracy: fixture bounds check equation evaluation on invented inputs.
/// Predictive accuracy: agreement with physical measurements is not guaranteed;
/// it depends on the caller's inputs and the correlation's applicability and range.
#[doc(inline)]
pub use dippr::{dippr_100, dippr_101, dippr_102, dippr_104, dippr_105, dippr_106, dippr_107};

/// Numerical accuracy: fixture bounds check equation evaluation on invented inputs.
/// Predictive accuracy: agreement with physical measurements is not guaranteed;
/// it depends on the caller's inputs and the correlation's applicability and range.
#[doc(inline)]
pub use groups::group_sum;

/// Numerical accuracy: fixture bounds check equation evaluation on invented inputs.
/// Predictive accuracy: agreement with physical measurements is not guaranteed;
/// it depends on the caller's inputs and the correlation's applicability and range.
#[doc(inline)]
pub use joback::{
    joback_cp, joback_gf, joback_gf_propagate, joback_gf_u, joback_hf, joback_hf_propagate,
    joback_hf_u, joback_hfus, joback_hfus_propagate, joback_hfus_u, joback_hvap,
    joback_hvap_propagate, joback_hvap_u, joback_pc, joback_pc_propagate, joback_pc_u, joback_tb,
    joback_tb_propagate, joback_tb_u, joback_tc, joback_tc_propagate, joback_tc_u, joback_tm,
    joback_tm_propagate, joback_tm_u, joback_vc, joback_vc_propagate, joback_vc_u,
    joback_viscosity,
};
pub use loader::{Form, Record, parse_record, record_eval, record_eval_propagate, record_eval_u};

/// Numerical accuracy: fixture bounds check equation evaluation on invented inputs.
/// Predictive accuracy: agreement with physical measurements is not guaranteed;
/// it depends on the caller's inputs and the correlation's applicability and range.
#[doc(inline)]
pub use lydersen::{
    lydersen_pc, lydersen_pc_propagate, lydersen_pc_u, lydersen_tc, lydersen_tc_propagate,
    lydersen_tc_u, lydersen_vc, lydersen_vc_propagate, lydersen_vc_u,
};

/// Numerical accuracy: fixture bounds check equation evaluation on invented inputs.
/// Predictive accuracy: agreement with physical measurements is not guaranteed;
/// it depends on the caller's inputs and the correlation's applicability and range.
#[doc(inline)]
pub use nasa::{
    nasa7_cp_r, nasa7_h_rt, nasa7_s_r, nasa9_cp_r, nasa9_h_rt, nasa9_s_r, shomate_cp,
    shomate_enthalpy, shomate_entropy,
};

/// Numerical accuracy: fixture bounds check equation evaluation on invented inputs.
/// Predictive accuracy: agreement with physical measurements is not guaranteed;
/// it depends on the caller's inputs and the correlation's applicability and range.
#[doc(inline)]
pub use transport::{
    chapman_enskog_viscosity, chapman_enskog_viscosity_propagate, chapman_enskog_viscosity_u,
    eucken_conductivity, eucken_conductivity_propagate, eucken_conductivity_u,
    eucken_modified_conductivity, eucken_modified_conductivity_propagate,
    eucken_modified_conductivity_u, letsou_stiel_viscosity, letsou_stiel_viscosity_propagate,
    letsou_stiel_viscosity_u, sato_riedel_conductivity, sato_riedel_conductivity_propagate,
    sato_riedel_conductivity_u,
};

/// Numerical accuracy: fixture bounds check equation evaluation on invented inputs.
/// Predictive accuracy: agreement with physical measurements is not guaranteed;
/// it depends on the caller's inputs and the correlation's applicability and range.
#[doc(inline)]
pub use vapor::{
    antoine_pressure, antoine_pressure_propagate, antoine_pressure_u, antoine_temperature,
    antoine_temperature_propagate, antoine_temperature_u, wagner_pressure, wagner36_pressure,
};

/// Numerical accuracy: fixture bounds check equation evaluation on invented inputs.
/// Predictive accuracy: agreement with physical measurements is not guaranteed;
/// it depends on the caller's inputs and the correlation's applicability and range.
#[doc(inline)]
pub use vapor_cs::{
    acentric_factor, acentric_factor_propagate, acentric_factor_u, ambrose_walton_pressure,
    ambrose_walton_pressure_propagate, ambrose_walton_pressure_u, lee_kesler_acentric,
    lee_kesler_acentric_propagate, lee_kesler_acentric_u, lee_kesler_pressure,
    lee_kesler_pressure_propagate, lee_kesler_pressure_u,
};

/// Numerical accuracy: fixture bounds check equation evaluation on invented inputs.
/// Predictive accuracy: agreement with physical measurements is not guaranteed;
/// it depends on the caller's inputs and the correlation's applicability and range.
#[doc(inline)]
pub use vaporization::{
    chen_enthalpy, chen_enthalpy_propagate, chen_enthalpy_u, pitzer_enthalpy,
    pitzer_enthalpy_propagate, pitzer_enthalpy_u, riedel_enthalpy, riedel_enthalpy_propagate,
    riedel_enthalpy_u, watson_enthalpy, watson_enthalpy_propagate, watson_enthalpy_u,
};

/// The molar gas constant `R` in J/(mol K): the product of the exact SI values of the
/// Avogadro and Boltzmann constants.
///
/// Source-read status: derived from exact SI definitions; no data table was read. It is an
/// `f64` only; for `f32` results the functions round after computing in `f64`.
///
/// ```
/// assert!((ricemath_chem_props::GAS_CONSTANT - 8.314_462_618).abs() < 1e-9);
/// ```
pub const GAS_CONSTANT: f64 = 8.314_462_618_153_24;

/// The crate version, from `Cargo.toml`. Unitless text; no source was read.
///
/// ```
/// assert!(!ricemath_chem_props::VERSION.is_empty());
/// ```
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}

// Generated number forms follow the public paths of their plain functions.
pub use constantinou_gani::{cg_tc_ratio, cg_pc_ratio, cg_vc_ratio, cg_tb_ratio, cg_tm_ratio, cg_omega_ratio};

// Generated number forms follow the public paths of their plain functions.
pub use density::{rackett_volume_ratio, rackett_volume_ref_ratio, costald_volume_ratio};

// Generated number forms follow the public paths of their plain functions.
pub use dippr::{dippr_100_ratio, dippr_101_ratio, dippr_102_ratio, dippr_104_ratio, dippr_105_ratio, dippr_106_ratio, dippr_107_ratio};

// Generated number forms follow the public paths of their plain functions.
pub use groups::{group_sum_ratio};

// Generated number forms follow the public paths of their plain functions.
pub use inverse::{wagner_temperature_ratio, wagner36_temperature_ratio, dippr_100_temperature_ratio, dippr_101_temperature_ratio, dippr_102_temperature_ratio, dippr_104_temperature_ratio, dippr_105_temperature_ratio, dippr_107_temperature_ratio, dippr_106_temperature_ratio};

// Generated number forms follow the public paths of their plain functions.
pub use joback::{joback_tb_ratio, joback_tm_ratio, joback_tc_ratio, joback_pc_ratio, joback_vc_ratio, joback_hf_ratio, joback_gf_ratio, joback_hvap_ratio, joback_hfus_ratio, joback_cp_ratio, joback_viscosity_ratio};

// Generated number forms follow the public paths of their plain functions.
pub use loader::{record_eval_ratio};

// Generated number forms follow the public paths of their plain functions.
pub use lydersen::{lydersen_tc_ratio, lydersen_pc_ratio, lydersen_vc_ratio};

// Generated number forms follow the public paths of their plain functions.
pub use mixture::{kay_tc_ratio, kay_pc_ratio, kay_omega_ratio, lorentz_sigma_ratio, berthelot_epsilon_ratio};

// Generated number forms follow the public paths of their plain functions.
pub use nasa::{nasa7_cp_r_ratio, nasa7_h_rt_ratio, nasa7_s_r_ratio, nasa9_cp_r_ratio, nasa9_h_rt_ratio, nasa9_s_r_ratio, shomate_cp_ratio, shomate_enthalpy_ratio, shomate_entropy_ratio};

// Generated number forms follow the public paths of their plain functions.
pub use transport::{letsou_stiel_viscosity_ratio, chapman_enskog_viscosity_ratio, sato_riedel_conductivity_ratio, eucken_conductivity_ratio, eucken_modified_conductivity_ratio};

// Generated number forms follow the public paths of their plain functions.
pub use vapor::{antoine_pressure_ratio, antoine_temperature_ratio, wagner_pressure_ratio, wagner36_pressure_ratio};

// Generated number forms follow the public paths of their plain functions.
pub use vapor_cs::{lee_kesler_pressure_ratio, ambrose_walton_pressure_ratio, acentric_factor_ratio, lee_kesler_acentric_ratio};

// Generated number forms follow the public paths of their plain functions.
pub use vaporization::{watson_enthalpy_ratio, pitzer_enthalpy_ratio, riedel_enthalpy_ratio, chen_enthalpy_ratio};

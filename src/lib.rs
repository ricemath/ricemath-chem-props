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
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the modules [`vapor`] and [`groups`] are written, with the compound key
//! [`Compound`]. Each other function module holds the description of the functions that a row
//! writes; functions are called by their module path, for example
//! `ricemath_chem_props::dippr::dippr_101`.
//!
//! All coefficients and group contributions are caller inputs: the crate embeds no property
//! data (the licence rules of the plan). Compounds are keyed by name, `InChIKey` and `PubChem`
//! CID, never by CAS number. The functions compute in `f64` also for `f32` arguments and round
//! the result.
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
#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]

mod compound;
mod error;
mod float;

pub mod constantinou_gani;
pub mod density;
pub mod dippr;
pub mod groups;
pub mod joback;
pub mod loader;
pub mod lydersen;
pub mod nasa;
pub mod transport;
pub mod vapor;
pub mod vapor_cs;
pub mod vaporization;

pub use compound::{Compound, INCHIKEY_LEN, is_inchikey};
pub use error::Error;
pub use float::Float;

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use groups::group_sum;
pub use vapor::{antoine_pressure, antoine_temperature, wagner_pressure, wagner36_pressure};

/// The molar gas constant `R` in J/(mol K): the product of the exact SI values of the
/// Avogadro and Boltzmann constants.
pub const GAS_CONSTANT: f64 = 8.314_462_618_153_24;

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}

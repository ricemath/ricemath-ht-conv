//! Convection heat-transfer correlations for `f32` and `f64`.
//!
//! The Nusselt number (or a related group) of forced convection in tubes (turbulent and
//! laminar), over a flat plate, a cylinder, a sphere and a tube bank, and of natural
//! convection on plates, cylinders and spheres and in enclosures and annuli. Every function
//! takes dimensionless groups (Reynolds, Prandtl, Rayleigh numbers and ratios of lengths) and
//! returns an [`Estimate`]: the value and the name of the first input outside the validity
//! range of the correlation, or an [`Error`]. The functions are generic over the sealed
//! trait [`Float`].
//!
//! The crate is unit-neutral: every input and output is dimensionless. Form the groups in one
//! consistent set of units; the characteristic length of each group is named in the doc of
//! its function.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the module [`internal_turbulent`] is written. Each other function module holds the
//! description of the functions that a row writes; functions are called by their module
//! path, for example `ricemath_ht_conv::internal_turbulent::gnielinski_nusselt`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_ht_conv::{gnielinski_nusselt, petukhov_friction_factor};
//! // Water in a smooth tube: Re = 5e4, Pr = 3.
//! let fd = petukhov_friction_factor(5e4_f64).unwrap();
//! let nu = gnielinski_nusselt(5e4_f64, 3.0, fd.value).unwrap();
//! assert!(nu.in_range());
//! assert!((nu.value - 226.25).abs() < 0.01);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod error;
mod estimate;
mod float;
mod kinds;

pub mod annulus;
pub mod cylinder_sphere;
pub mod enclosure;
pub mod flat_plate;
pub mod horizontal_plate;
pub mod internal_classic;
pub mod internal_laminar;
pub mod internal_turbulent;
pub mod natural_external;
pub mod tube_bank;

pub use error::Error;
pub use estimate::Estimate;
pub use float::Float;
pub use kinds::{HeatFlow, TubeLayout};

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use internal_turbulent::{
    dittus_boelter_nusselt, gnielinski_nusselt, petukhov_friction_factor,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}

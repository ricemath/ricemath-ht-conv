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
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! The crate is unit-neutral: every input and output is dimensionless. Form the groups in one
//! consistent set of units. The fin corrected-length helper accepts and returns a length
//! in the caller's chosen unit. The characteristic length of each group is named in the doc of
//! its function.
//!
//! All function modules are written. Each function is available at the crate root, for
//! example `ricemath_ht_conv::gnielinski_nusselt`, and by its module path, for example
//! `ricemath_ht_conv::internal_turbulent::gnielinski_nusselt`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//! The crate has two dependencies: `libm`, for the elementary functions, and `ricemath-core`,
//! which supplies the measured-value and fraction types of the `uncertain` module.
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
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

pub mod batch;
mod bessel_mod;
mod error;
mod estimate;
mod float;
mod kinds;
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

pub mod uncertain;

pub mod annulus;
pub mod cylinder_sphere;
pub mod enclosure;
pub mod fin;
pub mod flat_plate;
pub mod horizontal_plate;
pub mod internal_classic;
pub mod internal_laminar;
pub mod internal_turbulent;
pub mod natural_external;
mod numeric_slope;
pub mod phase_change;
pub mod tube_bank;

pub use batch::{
    BatchError, batch_kernel, flat_plate_laminar_local_nusselt_batch, petukhov_nusselt_batch,
    richardson_number_batch,
};
pub use error::Error;
pub use estimate::Estimate;
pub use float::Float;
pub use kinds::{HeatFlow, TubeLayout};
pub use number::ExactNumber;
pub use uncertain::{
    Field, Fraction, Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning,
    WarningKind,
};

// Root-level re-exports of all functions of all function modules. Every function name is
// unique in the crate, so the names do not conflict.
pub use annulus::{concentric_cylinders_conductivity_ratio, concentric_spheres_conductivity_ratio};
pub use cylinder_sphere::{
    churchill_bernstein_cylinder_nusselt, whitaker_sphere_nusselt, zukauskas_cylinder_nusselt,
};
pub use enclosure::{
    catton_vertical_enclosure_nusselt, globe_dropkin_horizontal_enclosure_nusselt,
    hollands_horizontal_enclosure_nusselt, macgregor_emery_vertical_enclosure_nusselt,
};
pub use fin::{
    annular_fin_efficiency_adiabatic_tip, annular_fin_efficiency_convective_tip,
    corrected_fin_length, overall_surface_efficiency, pin_fin_efficiency_adiabatic_tip,
    pin_fin_efficiency_convective_tip, straight_fin_efficiency_adiabatic_tip,
    straight_fin_efficiency_convective_tip,
};
pub use flat_plate::{
    churchill_ozoe_flat_plate_local_nusselt, flat_plate_laminar_average_nusselt,
    flat_plate_laminar_local_nusselt, flat_plate_mixed_average_nusselt,
    flat_plate_turbulent_local_nusselt,
};
pub use horizontal_plate::{
    horizontal_plate_lower_hot_nusselt, horizontal_plate_upper_hot_nusselt,
};
pub use internal_classic::{colburn_nusselt, petukhov_nusselt, sieder_tate_turbulent_nusselt};
pub use internal_laminar::{hausen_nusselt, sieder_tate_laminar_nusselt};
pub use internal_turbulent::{
    dittus_boelter_nusselt, gnielinski_nusselt, petukhov_friction_factor,
};
pub use natural_external::{
    churchill_chu_horizontal_cylinder_nusselt, churchill_chu_vertical_plate_laminar_nusselt,
    churchill_chu_vertical_plate_nusselt, churchill_sphere_natural_nusselt,
};
pub use tube_bank::{
    tube_bank_max_velocity_ratio, zukauskas_row_correction, zukauskas_tube_bank_nusselt,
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

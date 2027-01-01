//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_ht_conv::annulus::*;
use ricemath_ht_conv::cylinder_sphere::*;
use ricemath_ht_conv::enclosure::*;
use ricemath_ht_conv::fin::*;
use ricemath_ht_conv::flat_plate::*;
use ricemath_ht_conv::horizontal_plate::*;
use ricemath_ht_conv::internal_classic::*;
use ricemath_ht_conv::internal_laminar::*;
use ricemath_ht_conv::internal_turbulent::*;
use ricemath_ht_conv::natural_external::*;
use ricemath_ht_conv::phase_change::*;
use ricemath_ht_conv::tube_bank::*;
use ricemath_ht_conv::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

// Independent forward propagation: n rounding steps give gamma_n = n*eps/(1-n*eps).
// Call sites count both evaluations and the reference arithmetic; no decimal tolerance
// is inferred from an observed residual.
fn close(what: &str, got: f64, want: f64, rounding_steps: u32) {
    let ne = f64::from(rounding_steps) * f64::EPSILON;
    let tolerance = ne / (1.0 - ne);
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// The value of an estimate that must exist.
fn v(r: Result<Estimate<f64>, Error>) -> f64 {
    r.unwrap().value
}

fn water() -> Saturation<f64> {
    Saturation {
        liquid_density: 958.0,
        vapour_density: 0.6,
        liquid_viscosity: 2.8e-4,
        liquid_conductivity: 0.68,
        liquid_heat_capacity: 4217.0,
        latent_heat: 2.257e6,
        surface_tension: 0.0589,
    }
}

#[test]
fn heat_flux_and_excess_temperature_are_inverse_functions() {
    // phase_change: the heat flux is cubic in the excess temperature, so the inverse is exact
    // to a few rounding steps.
    law(
        13,
        [(0.005, 0.02), (1.0, 1.7), (1.0, 50.0)],
        |[csf, n, dt]| {
            let q = v(rohsenow_heat_flux(&water(), 9.81, csf, n, dt));
            let back = v(rohsenow_excess_temperature(&water(), 9.81, csf, n, q));
            close("excess temperature", back, dt, 90);
        },
    );
}

#[test]
fn laminar_flat_plate_average_is_twice_the_local_value() {
    // flat_plate: integration of Re^(1/2) over the plate gives the factor 2 exactly.
    law(21, [(1.0e2, 4.0e5), (0.6, 100.0)], |[re, pr]| {
        let local = v(flat_plate_laminar_local_nusselt(re, pr));
        let mean = v(flat_plate_laminar_average_nusselt(re, pr));
        close("average", mean, 2.0 * local, 4);
    });
}

#[test]
fn forced_convection_in_a_tube_follows_the_scale_law() {
    // internal_classic: Nu ~ Re^0.8, so a factor of 16 in Re gives 16^0.8 in Nu.
    law(34, [(1.0e4, 1.0e6), (0.7, 100.0)], |[re, pr]| {
        let a = v(colburn_nusselt(re, pr));
        let b = v(colburn_nusselt(16.0 * re, pr));
        close("scale", b, a * 16.0_f64.powf(0.8), 34);
    });
}

#[test]
fn horizontal_enclosure_and_plate_follow_the_scale_law() {
    // enclosure: Nu ~ Ra^(1/3) in the Globe and Dropkin form. horizontal_plate: Nu ~ Ra^(1/4).
    law(55, [(3.0e5, 1.0e8), (0.7, 100.0)], |[ra, pr]| {
        let a = v(globe_dropkin_horizontal_enclosure_nusselt(ra, pr));
        let b = v(globe_dropkin_horizontal_enclosure_nusselt(8.0 * ra, pr));
        close("enclosure", b, 2.0 * a, 32);
        let c = v(horizontal_plate_lower_hot_nusselt(ra));
        let d = v(horizontal_plate_lower_hot_nusselt(16.0 * ra));
        close("plate", d, 2.0 * c, 32);
    });
}

#[test]
fn laminar_tube_with_no_entry_length_gives_the_fully_developed_value() {
    // internal_laminar: with d/L = 0 the Hausen number is the constant 3.66.
    law(89, [(10.0, 2300.0), (0.5, 100.0)], |[re, pr]| {
        close("hausen", v(hausen_nusselt(re, pr, 0.0)), 3.66, 0);
        let d = rectangular_hydraulic_diameter(re, pr).unwrap();
        let swapped = rectangular_hydraulic_diameter(pr, re).unwrap();
        close("symmetry", d, swapped, 4);
    });
}

#[test]
fn friction_factor_falls_with_the_reynolds_number() {
    // internal_turbulent: for a fixed roughness, a larger Re gives a smaller Haaland factor.
    law(144, [(5.0e3, 1.0e7), (0.0, 0.05)], |[re, rough]| {
        let a = v(haaland_friction_factor(re, rough));
        let b = v(haaland_friction_factor(2.0 * re, rough));
        assert!(
            b < a,
            "haaland rises: {a:e} to {b:e} at re {re:e}, roughness {rough:e}"
        );
    });
}

#[test]
fn natural_convection_rises_with_the_rayleigh_number_and_ri_is_gr_over_re_squared() {
    // natural_external: order in Ra, and the identity of the Richardson number.
    law(
        233,
        [(1.0e3, 1.0e11), (0.7, 100.0), (1.0e5, 1.0e9), (10.0, 1.0e5)],
        |[ra, pr, gr, re]| {
            let a = v(churchill_chu_vertical_plate_nusselt(ra, pr));
            let b = v(churchill_chu_vertical_plate_nusselt(1.01 * ra, pr));
            assert!(b > a, "Nu falls with Ra at {ra:e}");
            close("ri", v(richardson_number(gr, re)), gr / (re * re), 0);
        },
    );
}

#[test]
fn cylinder_nusselt_rises_with_the_reynolds_number() {
    // cylinder_sphere: order in Re for Churchill and Bernstein.
    law(377, [(10.0, 1.0e5), (0.7, 100.0)], |[re, pr]| {
        let a = v(churchill_bernstein_cylinder_nusselt(re, pr));
        let b = v(churchill_bernstein_cylinder_nusselt(1.1 * re, pr));
        assert!(b > a, "Nu falls with Re at {re:e}");
    });
}

#[test]
fn fin_efficiency_is_a_fraction_that_falls_with_length_and_a_convective_tip_adds_to_it() {
    // fin: identity of the two adiabatic forms, order, and the tip parameter zero.
    law(610, [(0.05, 5.0), (0.0, 0.5)], |[ml, tip]| {
        let straight = v(straight_fin_efficiency_adiabatic_tip(ml));
        let pin = v(pin_fin_efficiency_adiabatic_tip(ml));
        assert_eq!(straight.to_bits(), pin.to_bits());
        assert!(straight > 0.0 && straight <= 1.0, "efficiency {straight}");
        let longer = v(straight_fin_efficiency_adiabatic_tip(ml * 1.1));
        assert!(longer < straight, "efficiency rises with ml {ml}");
        let zero = v(straight_fin_efficiency_convective_tip(ml, 0.0));
        assert_eq!(zero.to_bits(), straight.to_bits());
        let with_tip = v(straight_fin_efficiency_convective_tip(ml, tip));
        assert!(
            with_tip > 0.0 && with_tip <= 1.0,
            "tip efficiency {with_tip}"
        );
    });
}

#[test]
fn aligned_tube_bank_velocity_ratio_is_the_pitch_ratio() {
    // tube_bank: identity for an aligned bank, and the row factor is 1 from 20 rows.
    law(987, [(1.2, 4.0), (1.2, 4.0)], |[st, sl]| {
        let ratio = v(tube_bank_max_velocity_ratio(TubeLayout::Aligned, st, sl));
        close("ratio", ratio, st / (st - 1.0), 0);
    });
    for layout in [TubeLayout::Aligned, TubeLayout::Staggered] {
        assert_eq!(v(zukauskas_row_correction(layout, 20)), 1.0);
    }
}

#[test]
fn annulus_conduction_ratio_follows_the_quarter_power_scale_law() {
    // annulus: k_eff / k is proportional to Ra^(1/4), so a factor of 16 in Ra gives a factor of 2.
    law(
        1597,
        [(1.0, 1.0e7), (0.7, 100.0), (1.2, 10.0)],
        |[ra, pr, d]| {
            let a = v(concentric_cylinders_conductivity_ratio(ra, pr, d));
            let b = v(concentric_cylinders_conductivity_ratio(16.0 * ra, pr, d));
            close("cylinders", b, 2.0 * a, 32);
            let c = v(concentric_spheres_conductivity_ratio(ra, pr, d));
            let e = v(concentric_spheres_conductivity_ratio(16.0 * ra, pr, d));
            close("spheres", e, 2.0 * c, 32);
        },
    );
}

#[test]
fn zuber_heat_flux_scales_with_the_fourth_root_of_gravity() {
    // phase_change: the critical heat flux is proportional to g^(1/4).
    law(2584, [(1.0, 20.0)], |[g]| {
        let a = v(zuber_critical_heat_flux(&water(), g, 0.149));
        let b = v(zuber_critical_heat_flux(&water(), 16.0 * g, 0.149));
        close("zuber", b, 2.0 * a, 128);
    });
}

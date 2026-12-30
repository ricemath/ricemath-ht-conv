//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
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
use std::panic::catch_unwind;

// not here: error_kind: whole number code in, whole number out: no float argument.
// not here: error_kind_name: whole number code in, static text out: no float argument.
// not here: version: no argument, gives a static text.
// not here: force_scalar_kernel: takes a bool, gives no value.
// not here: batch_kernel: no argument, gives a static text.

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

/// The saturated water used as the good input.
fn water(v: [f64; 7]) -> Saturation<f64> {
    Saturation {
        liquid_density: v[0],
        vapour_density: v[1],
        liquid_viscosity: v[2],
        liquid_conductivity: v[3],
        liquid_heat_capacity: v[4],
        latent_heat: v[5],
        surface_tension: v[6],
    }
}

#[test]
fn internal_flow() {
    sweeps! {
        dittus_boelter_nusselt(re = 1.0e4, pr = 0.7) => dittus_boelter_nusselt(re, pr, HeatFlow::ToFluid);
        dittus_boelter_nusselt_from_fluid(re = 1.0e4, pr = 0.7) => dittus_boelter_nusselt(re, pr, HeatFlow::FromFluid);
        gnielinski_nusselt(re = 1.0e4, pr = 0.7, fd = 0.03) => gnielinski_nusselt(re, pr, fd);
        petukhov_friction_factor(re = 1.0e5) => petukhov_friction_factor(re);
        haaland_friction_factor(re = 1.0e5, e = 1.0e-3) => haaland_friction_factor(re, e);
        swamee_jain_friction_factor(re = 1.0e5, e = 1.0e-3) => swamee_jain_friction_factor(re, e);
        colebrook_friction_factor(re = 1.0e5, e = 1.0e-3) => colebrook_friction_factor(re, e);
        colburn_nusselt(re = 2.0e4, pr = 0.7) => colburn_nusselt(re, pr);
        petukhov_nusselt(re = 1.0e4, pr = 0.7, fd = 0.03) => petukhov_nusselt(re, pr, fd);
        sieder_tate_turbulent_nusselt(re = 1.0e4, pr = 0.7, mu = 1.1) => sieder_tate_turbulent_nusselt(re, pr, mu);
        seban_shimazaki_nusselt(pe = 500.0) => seban_shimazaki_nusselt(pe);
        skupinski_nusselt(pe = 500.0) => skupinski_nusselt(pe);
        lyon_nusselt(pe = 500.0) => lyon_nusselt(pe);
        hausen_nusselt(re = 1000.0, pr = 5.0, dl = 0.01) => hausen_nusselt(re, pr, dl);
        sieder_tate_laminar_nusselt(re = 1000.0, pr = 5.0, dl = 0.01, mu = 1.1) => sieder_tate_laminar_nusselt(re, pr, dl, mu);
        vdi_laminar_mean_nusselt_t(re = 1000.0, pr = 5.0, dl = 0.01) => vdi_laminar_mean_nusselt_t(re, pr, dl);
        shah_entry_mean_nusselt_t(re = 1000.0, pr = 5.0, dl = 0.01) => shah_entry_mean_nusselt_t(re, pr, dl);
        shah_london_rectangular_nusselt_t(aspect = 0.5) => shah_london_rectangular_nusselt_t(aspect);
        shah_london_rectangular_nusselt_h1(aspect = 0.5) => shah_london_rectangular_nusselt_h1(aspect);
        rectangular_hydraulic_diameter(w = 0.02, h = 0.01) => rectangular_hydraulic_diameter(w, h);
    }
}

#[test]
fn external_flow() {
    sweeps! {
        churchill_bernstein_cylinder_nusselt(re = 1.0e3, pr = 0.7) => churchill_bernstein_cylinder_nusselt(re, pr);
        zukauskas_cylinder_nusselt(re = 1.0e3, pr = 0.7, pw = 0.8) => zukauskas_cylinder_nusselt(re, pr, pw);
        whitaker_sphere_nusselt(re = 1.0e3, pr = 0.7, mu = 1.1) => whitaker_sphere_nusselt(re, pr, mu);
        fand_cylinder_nusselt(re = 1.0e3, pr = 0.7) => fand_cylinder_nusselt(re, pr);
        perkins_leppert_cylinder_nusselt(re = 1.0e3, pr = 0.7, mu = 1.1) => perkins_leppert_cylinder_nusselt(re, pr, mu);
        sanitjai_goldstein_cylinder_nusselt(re = 5.0e3, pr = 0.7) => sanitjai_goldstein_cylinder_nusselt(re, pr);
        flat_plate_laminar_local_nusselt(re = 1.0e4, pr = 0.7) => flat_plate_laminar_local_nusselt(re, pr);
        flat_plate_laminar_average_nusselt(re = 1.0e4, pr = 0.7) => flat_plate_laminar_average_nusselt(re, pr);
        flat_plate_turbulent_local_nusselt(re = 1.0e6, pr = 0.7) => flat_plate_turbulent_local_nusselt(re, pr);
        flat_plate_mixed_average_nusselt(re = 1.0e6, pr = 0.7, rc = 5.0e5) => flat_plate_mixed_average_nusselt(re, pr, rc);
        churchill_ozoe_flat_plate_local_nusselt(re = 1.0e4, pr = 0.7) => churchill_ozoe_flat_plate_local_nusselt(re, pr);
        flat_plate_laminar_heat_flux_local_nusselt(re = 1.0e4, pr = 0.7) => flat_plate_laminar_heat_flux_local_nusselt(re, pr);
        flat_plate_turbulent_heat_flux_local_nusselt(re = 1.0e6, pr = 0.7) => flat_plate_turbulent_heat_flux_local_nusselt(re, pr);
        churchill_ozoe_heat_flux_local_nusselt(re = 1.0e4, pr = 0.7) => churchill_ozoe_heat_flux_local_nusselt(re, pr);
        unheated_start_laminar_factor(r = 0.5) => unheated_start_laminar_factor(r);
        unheated_start_turbulent_factor(r = 0.5) => unheated_start_turbulent_factor(r);
        zukauskas_tube_bank_nusselt_aligned(re = 1.0e4, pr = 0.7, pw = 0.8, s = 1.5) => zukauskas_tube_bank_nusselt(TubeLayout::Aligned, re, pr, pw, s);
        zukauskas_tube_bank_nusselt_staggered(re = 1.0e4, pr = 0.7, pw = 0.8, s = 1.5) => zukauskas_tube_bank_nusselt(TubeLayout::Staggered, re, pr, pw, s);
        tube_bank_max_velocity_ratio_aligned(s = 2.0, l = 1.5) => tube_bank_max_velocity_ratio(TubeLayout::Aligned, s, l);
        tube_bank_max_velocity_ratio_staggered(s = 2.0, l = 1.5) => tube_bank_max_velocity_ratio(TubeLayout::Staggered, s, l);
    }
}

#[test]
fn natural_convection() {
    sweeps! {
        concentric_cylinders_conductivity_ratio(ra = 1.0e4, pr = 0.7, d = 2.0) => concentric_cylinders_conductivity_ratio(ra, pr, d);
        concentric_spheres_conductivity_ratio(ra = 1.0e4, pr = 0.7, d = 2.0) => concentric_spheres_conductivity_ratio(ra, pr, d);
        hollands_horizontal_enclosure_nusselt(ra = 1.0e5) => hollands_horizontal_enclosure_nusselt(ra);
        globe_dropkin_horizontal_enclosure_nusselt(ra = 1.0e6, pr = 0.7) => globe_dropkin_horizontal_enclosure_nusselt(ra, pr);
        catton_vertical_enclosure_nusselt(ra = 1.0e5, pr = 0.7, hl = 10.0) => catton_vertical_enclosure_nusselt(ra, pr, hl);
        macgregor_emery_vertical_enclosure_nusselt(ra = 1.0e5, pr = 0.7, hl = 10.0) => macgregor_emery_vertical_enclosure_nusselt(ra, pr, hl);
        horizontal_plate_upper_hot_nusselt(ra = 1.0e6) => horizontal_plate_upper_hot_nusselt(ra);
        horizontal_plate_lower_hot_nusselt(ra = 1.0e6) => horizontal_plate_lower_hot_nusselt(ra);
        churchill_chu_vertical_plate_nusselt(ra = 1.0e8, pr = 0.7) => churchill_chu_vertical_plate_nusselt(ra, pr);
        churchill_chu_vertical_plate_laminar_nusselt(ra = 1.0e8, pr = 0.7) => churchill_chu_vertical_plate_laminar_nusselt(ra, pr);
        churchill_chu_horizontal_cylinder_nusselt(ra = 1.0e8, pr = 0.7) => churchill_chu_horizontal_cylinder_nusselt(ra, pr);
        churchill_sphere_natural_nusselt(ra = 1.0e8, pr = 0.7) => churchill_sphere_natural_nusselt(ra, pr);
        popiel_churchill_vertical_cylinder_nusselt(ra = 1.0e8, pr = 0.7, ld = 5.0) => popiel_churchill_vertical_cylinder_nusselt(ra, pr, ld);
        kuehn_goldstein_horizontal_cylinder_nusselt(ra = 1.0e8, pr = 0.7) => kuehn_goldstein_horizontal_cylinder_nusselt(ra, pr);
        mixed_convection_nusselt_assisting(f = 10.0, n = 5.0, e = 3.0) => mixed_convection_nusselt(f, n, e, true);
        mixed_convection_nusselt_opposing(f = 10.0, n = 5.0, e = 3.0) => mixed_convection_nusselt(f, n, e, false);
        richardson_number(gr = 1.0e6, re = 1.0e3) => richardson_number(gr, re);
    }
}

#[test]
fn fins() {
    sweeps! {
        straight_fin_efficiency_adiabatic_tip(ml = 1.0) => straight_fin_efficiency_adiabatic_tip(ml);
        straight_fin_efficiency_convective_tip(ml = 1.0, tip = 0.1) => straight_fin_efficiency_convective_tip(ml, tip);
        pin_fin_efficiency_adiabatic_tip(ml = 1.0) => pin_fin_efficiency_adiabatic_tip(ml);
        pin_fin_efficiency_convective_tip(ml = 1.0, tip = 0.1) => pin_fin_efficiency_convective_tip(ml, tip);
        corrected_fin_length(l = 0.02, ap = 0.001) => corrected_fin_length(l, ap);
        overall_surface_efficiency(e = 0.8, fin = 1.0, total = 2.0) => overall_surface_efficiency(e, fin, total);
        annular_fin_efficiency_adiabatic_tip(inner = 0.5, outer = 1.0) => annular_fin_efficiency_adiabatic_tip(inner, outer);
        annular_fin_efficiency_convective_tip(inner = 0.5, outer = 1.0, tip = 0.1) => annular_fin_efficiency_convective_tip(inner, outer, tip);
    }
}

#[test]
fn phase_change() {
    let fluid = [958.0, 0.6, 2.8e-4, 0.68, 4217.0, 2.257e6, 0.0589];
    sweeps! {
        rohsenow_heat_flux(a = fluid[0], b = fluid[1], c = fluid[2], d = fluid[3], e = fluid[4], f = fluid[5], s = fluid[6], g = 9.81, csf = 0.013, n = 1.0, dt = 10.0)
            => rohsenow_heat_flux(&water([a, b, c, d, e, f, s]), g, csf, n, dt);
        rohsenow_excess_temperature(a = fluid[0], b = fluid[1], c = fluid[2], d = fluid[3], e = fluid[4], f = fluid[5], s = fluid[6], g = 9.81, csf = 0.013, n = 1.0, q = 1.0e5)
            => rohsenow_excess_temperature(&water([a, b, c, d, e, f, s]), g, csf, n, q);
        zuber_critical_heat_flux(a = fluid[0], b = fluid[1], c = fluid[2], d = fluid[3], e = fluid[4], f = fluid[5], s = fluid[6], g = 9.81, k = 0.149)
            => zuber_critical_heat_flux(&water([a, b, c, d, e, f, s]), g, k);
        inclined_plate_gravity(g = 9.81, angle = 0.5) => inclined_plate_gravity(g, angle);
        nusselt_film_thickness(a = fluid[0], b = fluid[1], c = fluid[2], d = fluid[3], e = fluid[4], f = fluid[5], s = fluid[6], g = 9.81, x = 1.0, dt = 10.0)
            => nusselt_film_thickness(&water([a, b, c, d, e, f, s]), g, x, dt);
        nusselt_film_local_coefficient(a = fluid[0], b = fluid[1], c = fluid[2], d = fluid[3], e = fluid[4], f = fluid[5], s = fluid[6], g = 9.81, x = 1.0, dt = 10.0)
            => nusselt_film_local_coefficient(&water([a, b, c, d, e, f, s]), g, x, dt);
        nusselt_film_condensation_plate(a = fluid[0], b = fluid[1], c = fluid[2], d = fluid[3], e = fluid[4], f = fluid[5], s = fluid[6], g = 9.81, l = 1.0, dt = 10.0)
            => nusselt_film_condensation_plate(&water([a, b, c, d, e, f, s]), g, l, dt);
        condensate_flow_per_width(h = 5000.0, dt = 10.0, l = 1.0, hfg = 2.257e6) => condensate_flow_per_width(h, dt, l, hfg);
        film_reynolds_number(flow = 0.01, mu = 2.8e-4) => film_reynolds_number(flow, mu);
    }
    let constant: f64 = zuber_large_plate_constant();
    assert!(
        constant.is_finite() && constant > 0.0,
        "zuber_large_plate_constant gave {constant}"
    );
}

#[test]
fn whole_numbers_and_kinds() {
    for layout in [TubeLayout::Aligned, TubeLayout::Staggered] {
        for rows in [0, 1, 2, 19, 20, u32::MAX] {
            run("zukauskas_row_correction", &[], || {
                zukauskas_row_correction::<f64>(layout, rows)
            });
        }
    }
    assert!(zukauskas_row_correction::<f64>(TubeLayout::Aligned, 5).is_ok());
    assert!(zukauskas_row_correction::<f64>(TubeLayout::Aligned, 0).is_err());
}

#[test]
fn empty_and_wrong_length_lists() {
    let gr = [1.0e6, 2.0e6];
    let re = [1.0e3];
    let mut out = [Err(Error::NoValue { reason: "x" }); 2];
    let empty: [f64; 0] = [];
    let mut none: [Result<Estimate<f64>, Error>; 0] = [];
    assert!(richardson_number_batch(&empty, &empty, &mut none).is_ok());
    for (a, b) in [
        (&gr[..], &re[..]),
        (&re[..], &gr[..]),
        (&gr[..], &empty[..]),
    ] {
        let r = catch_unwind(AssertUnwindSafe(|| richardson_number_batch(a, b, &mut out)));
        assert!(r.expect("richardson_number_batch panicked").is_err());
        let r = catch_unwind(AssertUnwindSafe(|| {
            petukhov_nusselt_batch(a, b, a, &mut out)
        }));
        assert!(r.expect("petukhov_nusselt_batch panicked").is_err());
        let r = catch_unwind(AssertUnwindSafe(|| {
            flat_plate_laminar_local_nusselt_batch(a, b, &mut out)
        }));
        assert!(
            r.expect("flat_plate_laminar_local_nusselt_batch panicked")
                .is_err()
        );
    }
}

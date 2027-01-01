//! Table-driven jump, corner and nonfinite-slope outcomes.
use ricemath_ht_conv::{
    Float, TubeLayout,
    uncertain::{Measured, MeasuredFloat, Uncertain, UncertainError, WarningKind},
};
use ricemath_ht_conv::{
    cylinder_sphere::*, enclosure::*, fin::*, flat_plate::*, horizontal_plate::*,
    internal_classic::*, internal_laminar::*, natural_external::*, tube_bank::*,
};

type Out<T> = Result<Uncertain<T>, UncertainError>;

fn call<T: Float + MeasuredFloat>(name: &str, variant: &str, a: &[Measured<T>]) -> Out<T> {
    let layout = if variant == "aligned" {
        TubeLayout::Aligned
    } else {
        TubeLayout::Staggered
    };
    match name {
        "inclined_plate_gravity" => {
            ricemath_ht_conv::phase_change::inclined_plate_gravity_u(a[0], a[1])
        }
        "horizontal_plate_upper_hot_nusselt" => horizontal_plate_upper_hot_nusselt_u(a[0]),
        "catton_vertical_enclosure_nusselt" => {
            catton_vertical_enclosure_nusselt_u(a[0], a[1], a[2])
        }
        "vdi_laminar_mean_nusselt_t" => vdi_laminar_mean_nusselt_t_u(a[0], a[1], a[2]),
        "shah_entry_mean_nusselt_t" => shah_entry_mean_nusselt_t_u(a[0], a[1], a[2]),
        "zukauskas_cylinder_nusselt" => zukauskas_cylinder_nusselt_u(a[0], a[1], a[2]),
        "zukauskas_tube_bank_nusselt" => {
            zukauskas_tube_bank_nusselt_u(layout, a[0], a[1], a[2], a[3])
        }
        "tube_bank_max_velocity_ratio" => tube_bank_max_velocity_ratio_u(layout, a[0], a[1]),
        "hollands_horizontal_enclosure_nusselt" => hollands_horizontal_enclosure_nusselt_u(a[0]),
        "mixed_convection_nusselt" => {
            mixed_convection_nusselt_u(a[0], a[1], a[2], variant == "assisting")
        }
        "straight_fin_efficiency_convective_tip" => {
            straight_fin_efficiency_convective_tip_u(a[0], a[1])
        }
        "pin_fin_efficiency_convective_tip" => pin_fin_efficiency_convective_tip_u(a[0], a[1]),
        "annular_fin_efficiency_adiabatic_tip" => {
            annular_fin_efficiency_adiabatic_tip_u(a[0], a[1])
        }
        "annular_fin_efficiency_convective_tip" => {
            annular_fin_efficiency_convective_tip_u(a[0], a[1], a[2])
        }
        "churchill_chu_vertical_plate_nusselt" => {
            churchill_chu_vertical_plate_nusselt_u(a[0], a[1])
        }
        "churchill_chu_vertical_plate_laminar_nusselt" => {
            churchill_chu_vertical_plate_laminar_nusselt_u(a[0], a[1])
        }
        "churchill_chu_horizontal_cylinder_nusselt" => {
            churchill_chu_horizontal_cylinder_nusselt_u(a[0], a[1])
        }
        "churchill_sphere_natural_nusselt" => churchill_sphere_natural_nusselt_u(a[0], a[1]),
        "unheated_start_laminar_factor" => unheated_start_laminar_factor_u(a[0]),
        "unheated_start_turbulent_factor" => unheated_start_turbulent_factor_u(a[0]),
        "seban_shimazaki_nusselt" => seban_shimazaki_nusselt_u(a[0]),
        "skupinski_nusselt" => skupinski_nusselt_u(a[0]),
        "lyon_nusselt" => lyon_nusselt_u(a[0]),
        _ => panic!("no uncertainty dispatch for {name}"),
    }
}

pub(super) fn replay<T: Float + MeasuredFloat>(r: &[&str]) {
    let values: Vec<T> = r[6]
        .split(';')
        .map(|s| T::from_f64(s.parse().unwrap()))
        .collect();
    let sd: Vec<T> = r[8]
        .split(';')
        .map(|s| T::from_f64(s.parse().unwrap()))
        .collect();
    let measured: Vec<_> = values
        .iter()
        .zip(&sd)
        .map(|(&v, &s)| Measured::new(v, s).unwrap())
        .collect();
    let got = call(r[1], r[5], &measured);
    if r[7] == "Unavailable" {
        assert!(
            matches!(got, Err(UncertainError::Unavailable(_))),
            "{r:?}: {got:?}"
        );
    } else {
        let out = got.unwrap_or_else(|e| panic!("{r:?}: {e:?}"));
        if r[7] == "in" {
            assert_eq!(out.warning, None, "{r:?}");
            assert_eq!(out.std_dev, T::ZERO, "{r:?}");
        } else {
            assert_eq!(r[7], "NearLimit", "{r:?}");
            let warning = out
                .warning
                .unwrap_or_else(|| panic!("missing corner warning {r:?}"));
            assert_eq!(warning.kind, WarningKind::NearLimit, "{r:?}");
            assert_eq!(warning.input, r[9], "{r:?}");
        }
        assert!(out.std_dev.is_finite() && out.std_dev >= T::ZERO);
    }
    let exact: Vec<_> = values.iter().copied().map(Measured::exact).collect();
    let out = call(r[1], r[5], &exact).unwrap_or_else(|e| panic!("exact {r:?}: {e:?}"));
    let plain = super::super::call(r[1], r[5], &values).unwrap().unwrap();
    assert_eq!(
        out.value.to_f64().to_bits(),
        plain.value.to_f64().to_bits(),
        "{r:?}"
    );
    assert_eq!(out.std_dev, T::ZERO, "{r:?}");
}

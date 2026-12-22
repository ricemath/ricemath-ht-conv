//! Fin C ABI references, invalid inputs and caller buffer preservation.
use ricemath_ht_conv_capi::*;

macro_rules! fin_test {
    ($test:ident, $t:ty, $name:literal, $call:ident, $($index:literal),+) => {
        #[test]
        fn $test() {
            let mut count = 0;
            for line in include_str!("../../tests/data/fin/fin.tsv").lines().filter(|l| l.starts_with(concat!($name, "\t"))) {
                let f: Vec<_> = line.split('\t').collect();
                let a: Vec<$t> = f[1..4].iter().map(|v| v.parse().unwrap()).collect();
                let expected: $t = f[4].parse().unwrap();
                let k: $t = f[5].parse().unwrap();
                let mut out = RmHtconvEstimate { value: -7.0, out_of_range: -7 };
                // SAFETY: out is a live exclusive buffer and detail is null.
                let code = unsafe { $call($(a[$index]),+, &raw mut out, core::ptr::null_mut()) };
                assert_eq!(code, 0);
                assert_eq!(out.out_of_range, 0);
                assert!((out.value - expected).abs() <= k * <$t>::EPSILON * expected.abs(), "{line}");
                count += 1;
            }
            assert!(count > 0);
            let a = [-1.0, 1.0, 1.0];
            let mut out = RmHtconvEstimate { value: -7.0, out_of_range: -7 };
            // SAFETY: out is a live exclusive buffer and detail is null.
            let code = unsafe { $call($(a[$index]),+, &raw mut out, core::ptr::null_mut()) };
            assert_eq!(code, 257);
            assert_eq!(out.value, -7.0);
            // SAFETY: the ABI accepts null and checks it before other inputs.
            let code = unsafe { $call($(a[$index]),+, core::ptr::null_mut(), core::ptr::null_mut()) };
            assert_eq!(code & 255, RM_HTCONV_NULL_POINTER);
        }
    };
}
fin_test!(
    straight_fin_efficiency_adiabatic_tip_f64,
    f64,
    "straight_fin_efficiency_adiabatic_tip",
    rm_htconv_straight_fin_efficiency_adiabatic_tip,
    0
);
fin_test!(
    straight_fin_efficiency_adiabatic_tip_f32,
    f32,
    "straight_fin_efficiency_adiabatic_tip",
    rm_htconv_straight_fin_efficiency_adiabatic_tip_f32,
    0
);
fin_test!(
    straight_fin_efficiency_convective_tip_f64,
    f64,
    "straight_fin_efficiency_convective_tip",
    rm_htconv_straight_fin_efficiency_convective_tip,
    0,
    1
);
fin_test!(
    straight_fin_efficiency_convective_tip_f32,
    f32,
    "straight_fin_efficiency_convective_tip",
    rm_htconv_straight_fin_efficiency_convective_tip_f32,
    0,
    1
);
fin_test!(
    pin_fin_efficiency_adiabatic_tip_f64,
    f64,
    "pin_fin_efficiency_adiabatic_tip",
    rm_htconv_pin_fin_efficiency_adiabatic_tip,
    0
);
fin_test!(
    pin_fin_efficiency_adiabatic_tip_f32,
    f32,
    "pin_fin_efficiency_adiabatic_tip",
    rm_htconv_pin_fin_efficiency_adiabatic_tip_f32,
    0
);
fin_test!(
    pin_fin_efficiency_convective_tip_f64,
    f64,
    "pin_fin_efficiency_convective_tip",
    rm_htconv_pin_fin_efficiency_convective_tip,
    0,
    1
);
fin_test!(
    pin_fin_efficiency_convective_tip_f32,
    f32,
    "pin_fin_efficiency_convective_tip",
    rm_htconv_pin_fin_efficiency_convective_tip_f32,
    0,
    1
);
fin_test!(
    corrected_fin_length_f64,
    f64,
    "corrected_fin_length",
    rm_htconv_corrected_fin_length,
    0,
    1
);
fin_test!(
    corrected_fin_length_f32,
    f32,
    "corrected_fin_length",
    rm_htconv_corrected_fin_length_f32,
    0,
    1
);
fin_test!(
    overall_surface_efficiency_f64,
    f64,
    "overall_surface_efficiency",
    rm_htconv_overall_surface_efficiency,
    0,
    1,
    2
);
fin_test!(
    overall_surface_efficiency_f32,
    f32,
    "overall_surface_efficiency",
    rm_htconv_overall_surface_efficiency_f32,
    0,
    1,
    2
);
fin_test!(
    annular_fin_efficiency_adiabatic_tip_f64,
    f64,
    "annular_fin_efficiency_adiabatic_tip",
    rm_htconv_annular_fin_efficiency_adiabatic_tip,
    0,
    1
);
fin_test!(
    annular_fin_efficiency_adiabatic_tip_f32,
    f32,
    "annular_fin_efficiency_adiabatic_tip",
    rm_htconv_annular_fin_efficiency_adiabatic_tip_f32,
    0,
    1
);
fin_test!(
    annular_fin_efficiency_convective_tip_f64,
    f64,
    "annular_fin_efficiency_convective_tip",
    rm_htconv_annular_fin_efficiency_convective_tip,
    0,
    1,
    2
);
fin_test!(
    annular_fin_efficiency_convective_tip_f32,
    f32,
    "annular_fin_efficiency_convective_tip",
    rm_htconv_annular_fin_efficiency_convective_tip_f32,
    0,
    1,
    2
);

macro_rules! example {
    ($test:ident, $t:ty, $call:ident, [$($arg:expr),+], $expected:expr) => {
        #[test]
        fn $test() {
            let mut out = RmHtconvEstimate { value: -7.0, out_of_range: -7 };
            // SAFETY: out is an exclusive live buffer and detail is null.
            let code = unsafe { $call($($arg),+, &raw mut out, core::ptr::null_mut()) };
            let expected: $t = $expected;
            assert_eq!(code, 0);
            assert_eq!(out.value.to_bits(), expected.to_bits());
            assert_eq!(out.out_of_range, 0);
        }
    };
}
example!(
    documented_straight_fin_efficiency_adiabatic_tip_f64,
    f64,
    rm_htconv_straight_fin_efficiency_adiabatic_tip,
    [0.0],
    1.0
);
example!(
    documented_straight_fin_efficiency_adiabatic_tip_f32,
    f32,
    rm_htconv_straight_fin_efficiency_adiabatic_tip_f32,
    [0.0],
    1.0
);
example!(
    documented_straight_fin_efficiency_convective_tip_f64,
    f64,
    rm_htconv_straight_fin_efficiency_convective_tip,
    [0.0, 0.0],
    1.0
);
example!(
    documented_straight_fin_efficiency_convective_tip_f32,
    f32,
    rm_htconv_straight_fin_efficiency_convective_tip_f32,
    [0.0, 0.0],
    1.0
);
example!(
    documented_pin_fin_efficiency_adiabatic_tip_f64,
    f64,
    rm_htconv_pin_fin_efficiency_adiabatic_tip,
    [0.0],
    1.0
);
example!(
    documented_pin_fin_efficiency_adiabatic_tip_f32,
    f32,
    rm_htconv_pin_fin_efficiency_adiabatic_tip_f32,
    [0.0],
    1.0
);
example!(
    documented_pin_fin_efficiency_convective_tip_f64,
    f64,
    rm_htconv_pin_fin_efficiency_convective_tip,
    [0.0, 0.0],
    1.0
);
example!(
    documented_pin_fin_efficiency_convective_tip_f32,
    f32,
    rm_htconv_pin_fin_efficiency_convective_tip_f32,
    [0.0, 0.0],
    1.0
);
example!(
    documented_corrected_fin_length_f64,
    f64,
    rm_htconv_corrected_fin_length,
    [1.0, 1.0],
    2.0
);
example!(
    documented_corrected_fin_length_f32,
    f32,
    rm_htconv_corrected_fin_length_f32,
    [1.0, 1.0],
    2.0
);
example!(
    documented_overall_surface_efficiency_f64,
    f64,
    rm_htconv_overall_surface_efficiency,
    [0.5, 1.0, 2.0],
    0.75
);
example!(
    documented_overall_surface_efficiency_f32,
    f32,
    rm_htconv_overall_surface_efficiency_f32,
    [0.5, 1.0, 2.0],
    0.75
);
example!(
    documented_annular_fin_efficiency_adiabatic_tip_f64,
    f64,
    rm_htconv_annular_fin_efficiency_adiabatic_tip,
    [1.0, 1.0],
    1.0
);
example!(
    documented_annular_fin_efficiency_adiabatic_tip_f32,
    f32,
    rm_htconv_annular_fin_efficiency_adiabatic_tip_f32,
    [1.0, 1.0],
    1.0
);
example!(
    documented_annular_fin_efficiency_convective_tip_f64,
    f64,
    rm_htconv_annular_fin_efficiency_convective_tip,
    [1.0, 1.0, 1.0],
    1.0
);
example!(
    documented_annular_fin_efficiency_convective_tip_f32,
    f32,
    rm_htconv_annular_fin_efficiency_convective_tip_f32,
    [1.0, 1.0, 1.0],
    1.0
);

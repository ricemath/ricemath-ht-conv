//! The Rust blocks of README.md, one test per block.

use ricemath_ht_conv::{
    Error, HeatFlow, colburn_nusselt, dittus_boelter_nusselt, gnielinski_nusselt,
    petukhov_friction_factor,
};

#[test]
fn readme_block_1_quick_start() {
    let fd = petukhov_friction_factor(5e4_f64).unwrap();
    let nu = gnielinski_nusselt(5e4_f64, 3.0, fd.value).unwrap();
    assert!(nu.in_range());
    assert!((nu.value - 226.25).abs() < 0.01);
}

#[test]
fn readme_block_2_errors() {
    let low = dittus_boelter_nusselt(5e3_f64, 3.0, HeatFlow::ToFluid).unwrap();
    assert_eq!(low.out_of_range, Some("re"));
    assert_eq!(low.checked(), Err(Error::OutOfRange { name: "re" }));
    let bad = dittus_boelter_nusselt(-1.0_f64, 3.0, HeatFlow::ToFluid);
    assert!(matches!(bad, Err(Error::InvalidInput { name: "re", .. })));
}

#[test]
fn readme_block_3_f32_and_f64() {
    let nu32 = colburn_nusselt(5e4_f32, 3.0).unwrap();
    let nu64 = colburn_nusselt(5e4_f64, 3.0).unwrap();
    assert!((f64::from(nu32.value) / nu64.value - 1.0).abs() < 1e-4);
}

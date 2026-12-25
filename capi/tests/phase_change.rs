//! Boiling and film condensation C ABI: reference rows, one invalid input, null pointer.
#![expect(
    clippy::indexing_slicing,
    reason = "test rows have a fixed column count checked by the reader"
)]
#![expect(
    clippy::too_many_lines,
    reason = "one macro body is instantiated for f64 and f32"
)]
use ricemath_ht_conv_capi::*;

macro_rules! suite {
    ($m:ident, $t:ty, $est:ident, $sfx:literal, $tol:expr,
     $rhf:ident, $rex:ident, $zcf:ident, $zc:ident, $thk:ident, $loc:ident, $pla:ident,
     $flw:ident, $rey:ident, $inc:ident) => {
        mod $m {
            use super::*;
            fn call(name: &str, v: &[$t]) -> (i32, $est<$t>) {
                let mut out = $est {
                    value: -7.0,
                    out_of_range: -7,
                };
                let f = &v[..8];
                let (a, b, c) = (v[8], v[9], v[10]);
                // SAFETY: out is a live exclusive buffer and detail is null.
                let code = unsafe {
                    match name {
                        "rohsenow_heat_flux" => $rhf(
                            f[0],
                            f[1],
                            f[2],
                            f[3],
                            f[4],
                            f[5],
                            f[6],
                            f[7],
                            a,
                            b,
                            c,
                            &raw mut out,
                            core::ptr::null_mut(),
                        ),
                        "rohsenow_excess_temperature" => $rex(
                            f[0],
                            f[1],
                            f[2],
                            f[3],
                            f[4],
                            f[5],
                            f[6],
                            f[7],
                            a,
                            b,
                            c,
                            &raw mut out,
                            core::ptr::null_mut(),
                        ),
                        "zuber_critical_heat_flux" => $zcf(
                            f[0],
                            f[1],
                            f[2],
                            f[3],
                            f[4],
                            f[5],
                            f[6],
                            f[7],
                            a,
                            &raw mut out,
                            core::ptr::null_mut(),
                        ),
                        "zuber_large_plate_constant" => {
                            out.value = $zc();
                            0
                        }
                        "nusselt_film_thickness" => $thk(
                            f[0],
                            f[1],
                            f[2],
                            f[3],
                            f[4],
                            f[5],
                            f[6],
                            f[7],
                            a,
                            b,
                            &raw mut out,
                            core::ptr::null_mut(),
                        ),
                        "nusselt_film_local_coefficient" => $loc(
                            f[0],
                            f[1],
                            f[2],
                            f[3],
                            f[4],
                            f[5],
                            f[6],
                            f[7],
                            a,
                            b,
                            &raw mut out,
                            core::ptr::null_mut(),
                        ),
                        "nusselt_film_condensation_plate" => $pla(
                            f[0],
                            f[1],
                            f[2],
                            f[3],
                            f[4],
                            f[5],
                            f[6],
                            f[7],
                            a,
                            b,
                            &raw mut out,
                            core::ptr::null_mut(),
                        ),
                        "condensate_flow_per_width" => {
                            $flw(a, b, c, f[5], &raw mut out, core::ptr::null_mut())
                        }
                        "film_reynolds_number" => {
                            $rey(a, f[2], &raw mut out, core::ptr::null_mut())
                        }
                        "inclined_plate_gravity" => {
                            $inc(f[7], a, &raw mut out, core::ptr::null_mut())
                        }
                        _ => panic!("unknown function: {name}"),
                    }
                };
                (code, out)
            }
            #[test]
            fn references() {
                let mut rows = 0;
                for line in include_str!("../../tests/data/phase_change/phase_change.tsv")
                    .lines()
                    .filter(|l| !l.starts_with('#'))
                    .skip(1)
                {
                    let mut it = line.split('\t');
                    let name = it.next().unwrap();
                    let v: Vec<$t> = it
                        .by_ref()
                        .take(11)
                        .map(|s| s.parse::<$t>().unwrap())
                        .collect();
                    let expected = it.next().unwrap().parse::<$t>().unwrap();
                    let k = it.next().unwrap().parse::<$t>().unwrap();
                    let (code, out) = call(name, &v);
                    assert_eq!(code, 0, "{line}");
                    assert!(
                        (out.value - expected).abs() <= k * <$t>::EPSILON * expected.abs() * $tol,
                        "{line}: {}",
                        out.value
                    );
                    rows += 1;
                }
                assert!(rows >= 90);
            }
            #[test]
            fn invalid_input_and_null() {
                let water: [$t; 8] = [
                    960.0,
                    0.5,
                    1.0 / 4096.0,
                    0.625,
                    4224.0,
                    2257000.0,
                    0.0625,
                    9.75,
                ];
                let mut out = $est {
                    value: -7.0,
                    out_of_range: -7,
                };
                // SAFETY: the detail struct is plain data; all-zero is valid.
                let mut d: RmHtconvErrorDetail = unsafe { core::mem::zeroed() };
                let f = water;
                // SAFETY: out and d are live exclusive buffers.
                let code = unsafe {
                    $rhf(
                        f[0],
                        f[1],
                        f[2],
                        f[3],
                        f[4],
                        f[5],
                        f[6],
                        f[7],
                        0.015625,
                        1.0,
                        -1.0,
                        &raw mut out,
                        &raw mut d,
                    )
                };
                assert_eq!(code & 255, RM_HTCONV_INVALID_INPUT);
                assert_eq!(code, d.code);
                assert_eq!(out.value, -7.0);
                // SAFETY: null out is checked by the ABI.
                let code = unsafe {
                    $rhf(
                        f[0],
                        f[1],
                        f[2],
                        f[3],
                        f[4],
                        f[5],
                        f[6],
                        f[7],
                        0.015625,
                        1.0,
                        1.0,
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                    )
                };
                assert_eq!(code & 255, RM_HTCONV_NULL_POINTER);
                // SAFETY: as above.
                let code = unsafe { $inc(9.75, 2.0, &raw mut out, core::ptr::null_mut()) };
                assert_eq!(code & 255, RM_HTCONV_INVALID_INPUT);
            }
            #[test]
            fn wave_flag_is_set() {
                let mut out = $est {
                    value: 0.0,
                    out_of_range: 0,
                };
                // SAFETY: out is a live exclusive buffer.
                let code = unsafe { $rey(100.0, 1.0, &raw mut out, core::ptr::null_mut()) };
                assert_eq!(code, 0);
                assert_ne!(out.out_of_range, 0);
            }
        }
    };
}

suite!(
    double,
    f64,
    RmHtconvEstimate,
    "",
    1.0,
    rm_htconv_rohsenow_heat_flux,
    rm_htconv_rohsenow_excess_temperature,
    rm_htconv_zuber_critical_heat_flux,
    rm_htconv_zuber_large_plate_constant,
    rm_htconv_nusselt_film_thickness,
    rm_htconv_nusselt_film_local_coefficient,
    rm_htconv_nusselt_film_condensation_plate,
    rm_htconv_condensate_flow_per_width,
    rm_htconv_film_reynolds_number,
    rm_htconv_inclined_plate_gravity
);
suite!(
    single,
    f32,
    RmHtconvEstimate,
    "_f32",
    1.0,
    rm_htconv_rohsenow_heat_flux_f32,
    rm_htconv_rohsenow_excess_temperature_f32,
    rm_htconv_zuber_critical_heat_flux_f32,
    rm_htconv_zuber_large_plate_constant_f32,
    rm_htconv_nusselt_film_thickness_f32,
    rm_htconv_nusselt_film_local_coefficient_f32,
    rm_htconv_nusselt_film_condensation_plate_f32,
    rm_htconv_condensate_flow_per_width_f32,
    rm_htconv_film_reynolds_number_f32,
    rm_htconv_inclined_plate_gravity_f32
);

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    fn text(buf: &[core::ffi::c_char]) -> String {
        buf.iter().take_while(|b| **b != 0).map(|b| char::from(b.to_ne_bytes()[0])).collect()
    }
    macro_rules! compare {
        ($number:expr, $f64:ident, $f32:ident, $cases:expr, $wide:expr, $single:expr) => {
            for a in $cases {
                let mut detail = zero_detail();
                let mut out = capi::RmHtconvEstimate { value: 0.0, out_of_range: 0 };
                let wide = $wide;
                let single = $single;
                assert_eq!(wide(a, &mut out, &mut detail), 0);
                assert_eq!(call_f64($number, &a, &mut detail).unwrap().map(f64::to_bits), [out.value, f64::from(out.out_of_range)].map(f64::to_bits));
                let mut out = capi::RmHtconvEstimate { value: 0.0_f32, out_of_range: 0 };
                assert_eq!(single(a, &mut out, &mut detail), 0);
                assert_eq!(call_f32($number, &a, &mut detail).unwrap().map(f64::to_bits), [f64::from(out.value), f64::from(out.out_of_range)].map(f64::to_bits));
            }
        };
    }
    #[test]
    fn all_dispatch_bits() {
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(0, rm_htconv_dittus_boelter_nusselt, rm_htconv_dittus_boelter_nusselt_f32, [[10000.0, 0.7, 0.0], [20000.0, 2.0, 1.0]], |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_dittus_boelter_nusselt(<f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <i32 as Argument>::get(a[2]).unwrap(), out, detail) }, |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_dittus_boelter_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <i32 as Argument>::get(a[2]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(1, rm_htconv_gnielinski_nusselt, rm_htconv_gnielinski_nusselt_f32, [[10000.0, 0.7, 0.03], [20000.0, 2.0, 0.04]], |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_gnielinski_nusselt(<f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail) }, |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_gnielinski_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(2, rm_htconv_petukhov_friction_factor, rm_htconv_petukhov_friction_factor_f32, [[10000.0], [20000.0]], |a: [f64; 1], out, detail| unsafe { capi::rm_htconv_petukhov_friction_factor(<f64 as Argument>::get(a[0]).unwrap(), out, detail) }, |a: [f64; 1], out, detail| unsafe { capi::rm_htconv_petukhov_friction_factor_f32(<f32 as Argument>::get(a[0]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(3, rm_htconv_sieder_tate_turbulent_nusselt, rm_htconv_sieder_tate_turbulent_nusselt_f32, [[10000.0, 0.7, 1.0], [20000.0, 2.0, 1.5]], |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_sieder_tate_turbulent_nusselt(<f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail) }, |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_sieder_tate_turbulent_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(4, rm_htconv_colburn_nusselt, rm_htconv_colburn_nusselt_f32, [[10000.0, 0.7], [20000.0, 2.0]], |a: [f64; 2], out, detail| unsafe { capi::rm_htconv_colburn_nusselt(<f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail) }, |a: [f64; 2], out, detail| unsafe { capi::rm_htconv_colburn_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(5, rm_htconv_petukhov_nusselt, rm_htconv_petukhov_nusselt_f32, [[10000.0, 0.7, 0.03], [20000.0, 2.0, 0.04]], |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_petukhov_nusselt(<f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail) }, |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_petukhov_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(6, rm_htconv_hausen_nusselt, rm_htconv_hausen_nusselt_f32, [[10000.0, 0.7, 0.1], [20000.0, 2.0, 0.2]], |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_hausen_nusselt(<f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail) }, |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_hausen_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(7, rm_htconv_sieder_tate_laminar_nusselt, rm_htconv_sieder_tate_laminar_nusselt_f32, [[10000.0, 0.7, 0.1, 1.0], [20000.0, 2.0, 0.2, 1.5]], |a: [f64; 4], out, detail| unsafe { capi::rm_htconv_sieder_tate_laminar_nusselt(<f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), <f64 as Argument>::get(a[3]).unwrap(), out, detail) }, |a: [f64; 4], out, detail| unsafe { capi::rm_htconv_sieder_tate_laminar_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), <f32 as Argument>::get(a[3]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(8, rm_htconv_flat_plate_laminar_local_nusselt, rm_htconv_flat_plate_laminar_local_nusselt_f32, [[10000.0, 0.7], [20000.0, 2.0]], |a: [f64; 2], out, detail| unsafe { capi::rm_htconv_flat_plate_laminar_local_nusselt(<f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail) }, |a: [f64; 2], out, detail| unsafe { capi::rm_htconv_flat_plate_laminar_local_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(9, rm_htconv_flat_plate_laminar_average_nusselt, rm_htconv_flat_plate_laminar_average_nusselt_f32, [[10000.0, 0.7], [20000.0, 2.0]], |a: [f64; 2], out, detail| unsafe { capi::rm_htconv_flat_plate_laminar_average_nusselt(<f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail) }, |a: [f64; 2], out, detail| unsafe { capi::rm_htconv_flat_plate_laminar_average_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(10, rm_htconv_flat_plate_turbulent_local_nusselt, rm_htconv_flat_plate_turbulent_local_nusselt_f32, [[10000.0, 0.7], [20000.0, 2.0]], |a: [f64; 2], out, detail| unsafe { capi::rm_htconv_flat_plate_turbulent_local_nusselt(<f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail) }, |a: [f64; 2], out, detail| unsafe { capi::rm_htconv_flat_plate_turbulent_local_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(11, rm_htconv_flat_plate_mixed_average_nusselt, rm_htconv_flat_plate_mixed_average_nusselt_f32, [[1000000.0, 0.7, 100000.0], [2000000.0, 2.0, 200000.0]], |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_flat_plate_mixed_average_nusselt(<f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail) }, |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_flat_plate_mixed_average_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(12, rm_htconv_churchill_ozoe_flat_plate_local_nusselt, rm_htconv_churchill_ozoe_flat_plate_local_nusselt_f32, [[10000.0, 0.7], [20000.0, 2.0]], |a: [f64; 2], out, detail| unsafe { capi::rm_htconv_churchill_ozoe_flat_plate_local_nusselt(<f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail) }, |a: [f64; 2], out, detail| unsafe { capi::rm_htconv_churchill_ozoe_flat_plate_local_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(13, rm_htconv_churchill_bernstein_cylinder_nusselt, rm_htconv_churchill_bernstein_cylinder_nusselt_f32, [[10000.0, 0.7], [20000.0, 2.0]], |a: [f64; 2], out, detail| unsafe { capi::rm_htconv_churchill_bernstein_cylinder_nusselt(<f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail) }, |a: [f64; 2], out, detail| unsafe { capi::rm_htconv_churchill_bernstein_cylinder_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(14, rm_htconv_zukauskas_cylinder_nusselt, rm_htconv_zukauskas_cylinder_nusselt_f32, [[10000.0, 0.7, 0.7], [20000.0, 2.0, 1.0]], |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_zukauskas_cylinder_nusselt(<f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail) }, |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_zukauskas_cylinder_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(15, rm_htconv_whitaker_sphere_nusselt, rm_htconv_whitaker_sphere_nusselt_f32, [[10000.0, 0.7, 1.0], [20000.0, 2.0, 1.5]], |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_whitaker_sphere_nusselt(<f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail) }, |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_whitaker_sphere_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(16, rm_htconv_churchill_chu_vertical_plate_nusselt, rm_htconv_churchill_chu_vertical_plate_nusselt_f32, [[10000.0, 0.7], [20000.0, 2.0]], |a: [f64; 2], out, detail| unsafe { capi::rm_htconv_churchill_chu_vertical_plate_nusselt(<f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail) }, |a: [f64; 2], out, detail| unsafe { capi::rm_htconv_churchill_chu_vertical_plate_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(17, rm_htconv_churchill_chu_vertical_plate_laminar_nusselt, rm_htconv_churchill_chu_vertical_plate_laminar_nusselt_f32, [[10000.0, 0.7], [20000.0, 2.0]], |a: [f64; 2], out, detail| unsafe { capi::rm_htconv_churchill_chu_vertical_plate_laminar_nusselt(<f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail) }, |a: [f64; 2], out, detail| unsafe { capi::rm_htconv_churchill_chu_vertical_plate_laminar_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(18, rm_htconv_churchill_chu_horizontal_cylinder_nusselt, rm_htconv_churchill_chu_horizontal_cylinder_nusselt_f32, [[10000.0, 0.7], [20000.0, 2.0]], |a: [f64; 2], out, detail| unsafe { capi::rm_htconv_churchill_chu_horizontal_cylinder_nusselt(<f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail) }, |a: [f64; 2], out, detail| unsafe { capi::rm_htconv_churchill_chu_horizontal_cylinder_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(19, rm_htconv_churchill_sphere_natural_nusselt, rm_htconv_churchill_sphere_natural_nusselt_f32, [[10000.0, 0.7], [20000.0, 2.0]], |a: [f64; 2], out, detail| unsafe { capi::rm_htconv_churchill_sphere_natural_nusselt(<f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail) }, |a: [f64; 2], out, detail| unsafe { capi::rm_htconv_churchill_sphere_natural_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(20, rm_htconv_horizontal_plate_upper_hot_nusselt, rm_htconv_horizontal_plate_upper_hot_nusselt_f32, [[10000.0], [20000.0]], |a: [f64; 1], out, detail| unsafe { capi::rm_htconv_horizontal_plate_upper_hot_nusselt(<f64 as Argument>::get(a[0]).unwrap(), out, detail) }, |a: [f64; 1], out, detail| unsafe { capi::rm_htconv_horizontal_plate_upper_hot_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(21, rm_htconv_horizontal_plate_lower_hot_nusselt, rm_htconv_horizontal_plate_lower_hot_nusselt_f32, [[10000.0], [20000.0]], |a: [f64; 1], out, detail| unsafe { capi::rm_htconv_horizontal_plate_lower_hot_nusselt(<f64 as Argument>::get(a[0]).unwrap(), out, detail) }, |a: [f64; 1], out, detail| unsafe { capi::rm_htconv_horizontal_plate_lower_hot_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(22, rm_htconv_hollands_horizontal_enclosure_nusselt, rm_htconv_hollands_horizontal_enclosure_nusselt_f32, [[10000.0], [20000.0]], |a: [f64; 1], out, detail| unsafe { capi::rm_htconv_hollands_horizontal_enclosure_nusselt(<f64 as Argument>::get(a[0]).unwrap(), out, detail) }, |a: [f64; 1], out, detail| unsafe { capi::rm_htconv_hollands_horizontal_enclosure_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(23, rm_htconv_globe_dropkin_horizontal_enclosure_nusselt, rm_htconv_globe_dropkin_horizontal_enclosure_nusselt_f32, [[10000.0, 0.7], [20000.0, 2.0]], |a: [f64; 2], out, detail| unsafe { capi::rm_htconv_globe_dropkin_horizontal_enclosure_nusselt(<f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), out, detail) }, |a: [f64; 2], out, detail| unsafe { capi::rm_htconv_globe_dropkin_horizontal_enclosure_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(24, rm_htconv_catton_vertical_enclosure_nusselt, rm_htconv_catton_vertical_enclosure_nusselt_f32, [[10000.0, 0.7, 10.0], [20000.0, 2.0, 12.0]], |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_catton_vertical_enclosure_nusselt(<f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail) }, |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_catton_vertical_enclosure_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(25, rm_htconv_macgregor_emery_vertical_enclosure_nusselt, rm_htconv_macgregor_emery_vertical_enclosure_nusselt_f32, [[10000.0, 0.7, 10.0], [20000.0, 2.0, 12.0]], |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_macgregor_emery_vertical_enclosure_nusselt(<f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail) }, |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_macgregor_emery_vertical_enclosure_nusselt_f32(<f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(26, rm_htconv_concentric_cylinders_conductivity_ratio, rm_htconv_concentric_cylinders_conductivity_ratio_f32, [[10000.0, 0.7, 2.0], [20000.0, 2.0, 3.0]], |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_concentric_cylinders_conductivity_ratio(<f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail) }, |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_concentric_cylinders_conductivity_ratio_f32(<f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(27, rm_htconv_concentric_spheres_conductivity_ratio, rm_htconv_concentric_spheres_conductivity_ratio_f32, [[10000.0, 0.7, 2.0], [20000.0, 2.0, 3.0]], |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_concentric_spheres_conductivity_ratio(<f64 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail) }, |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_concentric_spheres_conductivity_ratio_f32(<f32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(28, rm_htconv_zukauskas_tube_bank_nusselt, rm_htconv_zukauskas_tube_bank_nusselt_f32, [[0.0, 10000.0, 0.7, 0.7, 1.0], [1.0, 20000.0, 2.0, 1.0, 1.5]], |a: [f64; 5], out, detail| unsafe { capi::rm_htconv_zukauskas_tube_bank_nusselt(<i32 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), <f64 as Argument>::get(a[3]).unwrap(), <f64 as Argument>::get(a[4]).unwrap(), out, detail) }, |a: [f64; 5], out, detail| unsafe { capi::rm_htconv_zukauskas_tube_bank_nusselt_f32(<i32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), <f32 as Argument>::get(a[3]).unwrap(), <f32 as Argument>::get(a[4]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(29, rm_htconv_zukauskas_row_correction, rm_htconv_zukauskas_row_correction_f32, [[0.0, 5.0], [1.0, 20.0]], |a: [f64; 2], out, detail| unsafe { capi::rm_htconv_zukauskas_row_correction(<i32 as Argument>::get(a[0]).unwrap(), <u32 as Argument>::get(a[1]).unwrap(), out, detail) }, |a: [f64; 2], out, detail| unsafe { capi::rm_htconv_zukauskas_row_correction_f32(<i32 as Argument>::get(a[0]).unwrap(), <u32 as Argument>::get(a[1]).unwrap(), out, detail) });
        // SAFETY: each direct call receives independent, aligned local outputs.
        compare!(30, rm_htconv_tube_bank_max_velocity_ratio, rm_htconv_tube_bank_max_velocity_ratio_f32, [[0.0, 2.0, 2.0], [1.0, 3.0, 3.0]], |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_tube_bank_max_velocity_ratio(<i32 as Argument>::get(a[0]).unwrap(), <f64 as Argument>::get(a[1]).unwrap(), <f64 as Argument>::get(a[2]).unwrap(), out, detail) }, |a: [f64; 3], out, detail| unsafe { capi::rm_htconv_tube_bank_max_velocity_ratio_f32(<i32 as Argument>::get(a[0]).unwrap(), <f32 as Argument>::get(a[1]).unwrap(), <f32 as Argument>::get(a[2]).unwrap(), out, detail) });
    }
    #[test]
    fn errors_and_state() {
        args_ptr(2);
        STATE.with_borrow_mut(|s| s.args = vec![-1.0, 0.7]);
        assert_eq!(run(4, false), 257);
        let mut expected = zero_detail();
        let mut out = capi::RmHtconvEstimate { value: 0.0, out_of_range: 0 };
        // SAFETY: independent, aligned local outputs are valid for writes.
        unsafe { capi::rm_htconv_colburn_nusselt(-1.0, 0.7, &mut out, &mut expected); }
        STATE.with_borrow(|s| { assert!(s.results.is_empty()); assert_eq!(s.detail, expected); assert_eq!(text(&s.detail.field), "re"); });
        for single in [false, true] {
            for (function, args, code, field) in [
                (0, vec![1e4, 0.7, 2.0], 769, "heat_flow"),
                (28, vec![2.0, 1e4, 0.7, 0.7, 1.0], 257, "layout"),
                (31, vec![], 100, ""), (4, vec![1.0], 100, ""),
                (28, vec![0.5, 1e4, 0.7, 0.7, 1.0], 100, ""),
                (29, vec![0.0, -1.0], 100, ""),
                (29, vec![0.0, 4294967296.0], 100, ""),
                (0, vec![1e4, 0.7, 2147483648.0], 100, ""),
                (29, vec![f64::NAN, 1.0], 100, ""),
                (29, vec![0.0, f64::INFINITY], 100, ""),
            ] {
                STATE.with_borrow_mut(|s| s.args = args);
                assert_eq!(run(function, single), code);
                STATE.with_borrow(|s| { assert!(s.results.is_empty()); assert_eq!(s.detail.code, code); assert_eq!(text(&s.detail.field), field); assert!(!text(&s.detail.reason).is_empty()); });
            }
            STATE.with_borrow_mut(|s| s.args = vec![1e4, 0.7]);
            assert_eq!(run(4, single), 0);
            STATE.with_borrow(|s| { assert_eq!(s.results.len(), 2); assert_eq!(s.detail, zero_detail()); });
        }
    }
    #[test]
    fn names_and_metadata() {
        let source = include_str!("../../capi/src/lib.rs");
        let exports: Vec<_> = source.lines().filter(|l| l.starts_with("export! {")).collect();
        assert_eq!(exports.len(), FUNCTION_NAMES.len());
        for (line, name) in exports.iter().zip(FUNCTION_NAMES) {
            assert!(line.contains(&format!(", rm_htconv_{},", name.to_str().unwrap())));
        }
        assert_eq!(kind_name(100), c"bad_call".as_ptr());
        assert_eq!(range_name(1), Some(c"re"));
        // SAFETY: the C API returns a static NUL-terminated version string.
        assert_eq!(unsafe { CStr::from_ptr(capi::rm_htconv_version()) }.to_str().unwrap(), ricemath_ht_conv::VERSION);
        assert_eq!(rm_htconv_wasm_function_count(), 31);
        assert_eq!(rm_htconv_wasm_function_name(31), 0);
        assert_eq!(rm_htconv_wasm_range_name(10), 0);
    }
}

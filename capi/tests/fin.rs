//! Fin C ABI reference replay and caller buffer checks.
use ricemath_ht_conv_capi::*;

#[test]
fn fin_references_f64() {
    let mut count = 0;
    for line in include_str!("../../tests/data/fin/fin.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let f: Vec<_> = line.split('\t').collect();
        let a: Vec<f64> = f[1..4].iter().map(|v| v.parse().unwrap()).collect();
        let expected: f64 = f[4].parse().unwrap();
        let k: f64 = f[5].parse().unwrap();
        let mut out = RmHtconvEstimate {
            value: -7.0,
            out_of_range: -7,
        };
        let call = match f[0] {
            "straight_fin_efficiency_adiabatic_tip" => {
                /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
                unsafe {
                    rm_htconv_straight_fin_efficiency_adiabatic_tip(
                        a[0],
                        &raw mut out,
                        core::ptr::null_mut(),
                    )
                }
            }
            "straight_fin_efficiency_convective_tip" => {
                /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
                unsafe {
                    rm_htconv_straight_fin_efficiency_convective_tip(
                        a[0],
                        a[1],
                        &raw mut out,
                        core::ptr::null_mut(),
                    )
                }
            }
            "pin_fin_efficiency_adiabatic_tip" =>
            /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
            unsafe {
                rm_htconv_pin_fin_efficiency_adiabatic_tip(
                    a[0],
                    &raw mut out,
                    core::ptr::null_mut(),
                )
            },
            "pin_fin_efficiency_convective_tip" =>
            /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
            unsafe {
                rm_htconv_pin_fin_efficiency_convective_tip(
                    a[0],
                    a[1],
                    &raw mut out,
                    core::ptr::null_mut(),
                )
            },
            "corrected_fin_length" => {
                /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
                unsafe {
                    rm_htconv_corrected_fin_length(a[0], a[1], &raw mut out, core::ptr::null_mut())
                }
            }
            "overall_surface_efficiency" =>
            /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
            unsafe {
                rm_htconv_overall_surface_efficiency(
                    a[0],
                    a[1],
                    a[2],
                    &raw mut out,
                    core::ptr::null_mut(),
                )
            },
            "annular_fin_efficiency_adiabatic_tip" => {
                /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
                unsafe {
                    rm_htconv_annular_fin_efficiency_adiabatic_tip(
                        a[0],
                        a[1],
                        &raw mut out,
                        core::ptr::null_mut(),
                    )
                }
            }
            "annular_fin_efficiency_convective_tip" => {
                /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
                unsafe {
                    rm_htconv_annular_fin_efficiency_convective_tip(
                        a[0],
                        a[1],
                        a[2],
                        &raw mut out,
                        core::ptr::null_mut(),
                    )
                }
            }
            _ => panic!("unknown fin reference"),
        };
        assert_eq!(call, 0);
        assert_eq!(out.out_of_range, 0);
        assert!(
            (out.value - expected).abs() <= k * f64::EPSILON * expected.abs(),
            "{line}"
        );
        count += 1;
    }
    assert!(count >= 80);
    let mut out = RmHtconvEstimate {
        value: -7.0_f64,
        out_of_range: -7,
    };
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_straight_fin_efficiency_adiabatic_tip(
                -1.0,
                &raw mut out,
                core::ptr::null_mut(),
            )
        },
        257
    );
    assert_eq!(out.value, -7.0);
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_straight_fin_efficiency_adiabatic_tip(
                -1.0,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        },
        516
    );
    let mut out = RmHtconvEstimate {
        value: -7.0_f64,
        out_of_range: -7,
    };
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_straight_fin_efficiency_convective_tip(
                -1.0,
                1.0,
                &raw mut out,
                core::ptr::null_mut(),
            )
        },
        257
    );
    assert_eq!(out.value, -7.0);
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_straight_fin_efficiency_convective_tip(
                -1.0,
                1.0,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        },
        772
    );
    let mut out = RmHtconvEstimate {
        value: -7.0_f64,
        out_of_range: -7,
    };
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_pin_fin_efficiency_adiabatic_tip(-1.0, &raw mut out, core::ptr::null_mut())
        },
        257
    );
    assert_eq!(out.value, -7.0);
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_pin_fin_efficiency_adiabatic_tip(
                -1.0,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        },
        516
    );
    let mut out = RmHtconvEstimate {
        value: -7.0_f64,
        out_of_range: -7,
    };
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_pin_fin_efficiency_convective_tip(
                -1.0,
                1.0,
                &raw mut out,
                core::ptr::null_mut(),
            )
        },
        257
    );
    assert_eq!(out.value, -7.0);
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_pin_fin_efficiency_convective_tip(
                -1.0,
                1.0,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        },
        772
    );
    let mut out = RmHtconvEstimate {
        value: -7.0_f64,
        out_of_range: -7,
    };
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe { rm_htconv_corrected_fin_length(-1.0, 1.0, &raw mut out, core::ptr::null_mut()) },
        257
    );
    assert_eq!(out.value, -7.0);
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_corrected_fin_length(-1.0, 1.0, core::ptr::null_mut(), core::ptr::null_mut())
        },
        772
    );
    let mut out = RmHtconvEstimate {
        value: -7.0_f64,
        out_of_range: -7,
    };
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_overall_surface_efficiency(
                -1.0,
                1.0,
                1.0,
                &raw mut out,
                core::ptr::null_mut(),
            )
        },
        257
    );
    assert_eq!(out.value, -7.0);
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_overall_surface_efficiency(
                -1.0,
                1.0,
                1.0,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        },
        1028
    );
    let mut out = RmHtconvEstimate {
        value: -7.0_f64,
        out_of_range: -7,
    };
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_annular_fin_efficiency_adiabatic_tip(
                -1.0,
                1.0,
                &raw mut out,
                core::ptr::null_mut(),
            )
        },
        257
    );
    assert_eq!(out.value, -7.0);
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_annular_fin_efficiency_adiabatic_tip(
                -1.0,
                1.0,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        },
        772
    );
    let mut out = RmHtconvEstimate {
        value: -7.0_f64,
        out_of_range: -7,
    };
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_annular_fin_efficiency_convective_tip(
                -1.0,
                1.0,
                1.0,
                &raw mut out,
                core::ptr::null_mut(),
            )
        },
        257
    );
    assert_eq!(out.value, -7.0);
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_annular_fin_efficiency_convective_tip(
                -1.0,
                1.0,
                1.0,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        },
        1028
    );
}

#[test]
fn fin_references_f32() {
    let mut count = 0;
    for line in include_str!("../../tests/data/fin/fin.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let f: Vec<_> = line.split('\t').collect();
        let a: Vec<f32> = f[1..4].iter().map(|v| v.parse().unwrap()).collect();
        let expected: f32 = f[4].parse().unwrap();
        let k: f32 = f[5].parse().unwrap();
        let mut out = RmHtconvEstimate {
            value: -7.0,
            out_of_range: -7,
        };
        let call = match f[0] {
            "straight_fin_efficiency_adiabatic_tip" => {
                /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
                unsafe {
                    rm_htconv_straight_fin_efficiency_adiabatic_tip_f32(
                        a[0],
                        &raw mut out,
                        core::ptr::null_mut(),
                    )
                }
            }
            "straight_fin_efficiency_convective_tip" => {
                /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
                unsafe {
                    rm_htconv_straight_fin_efficiency_convective_tip_f32(
                        a[0],
                        a[1],
                        &raw mut out,
                        core::ptr::null_mut(),
                    )
                }
            }
            "pin_fin_efficiency_adiabatic_tip" =>
            /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
            unsafe {
                rm_htconv_pin_fin_efficiency_adiabatic_tip_f32(
                    a[0],
                    &raw mut out,
                    core::ptr::null_mut(),
                )
            },
            "pin_fin_efficiency_convective_tip" =>
            /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
            unsafe {
                rm_htconv_pin_fin_efficiency_convective_tip_f32(
                    a[0],
                    a[1],
                    &raw mut out,
                    core::ptr::null_mut(),
                )
            },
            "corrected_fin_length" => {
                /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
                unsafe {
                    rm_htconv_corrected_fin_length_f32(
                        a[0],
                        a[1],
                        &raw mut out,
                        core::ptr::null_mut(),
                    )
                }
            }
            "overall_surface_efficiency" =>
            /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
            unsafe {
                rm_htconv_overall_surface_efficiency_f32(
                    a[0],
                    a[1],
                    a[2],
                    &raw mut out,
                    core::ptr::null_mut(),
                )
            },
            "annular_fin_efficiency_adiabatic_tip" => {
                /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
                unsafe {
                    rm_htconv_annular_fin_efficiency_adiabatic_tip_f32(
                        a[0],
                        a[1],
                        &raw mut out,
                        core::ptr::null_mut(),
                    )
                }
            }
            "annular_fin_efficiency_convective_tip" => {
                /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
                unsafe {
                    rm_htconv_annular_fin_efficiency_convective_tip_f32(
                        a[0],
                        a[1],
                        a[2],
                        &raw mut out,
                        core::ptr::null_mut(),
                    )
                }
            }
            _ => panic!("unknown fin reference"),
        };
        assert_eq!(call, 0);
        assert_eq!(out.out_of_range, 0);
        assert!(
            (out.value - expected).abs() <= k * f32::EPSILON * expected.abs(),
            "{line}"
        );
        count += 1;
    }
    assert!(count >= 80);
    let mut out = RmHtconvEstimate {
        value: -7.0_f32,
        out_of_range: -7,
    };
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_straight_fin_efficiency_adiabatic_tip_f32(
                -1.0,
                &raw mut out,
                core::ptr::null_mut(),
            )
        },
        257
    );
    assert_eq!(out.value, -7.0);
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_straight_fin_efficiency_adiabatic_tip_f32(
                -1.0,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        },
        516
    );
    let mut out = RmHtconvEstimate {
        value: -7.0_f32,
        out_of_range: -7,
    };
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_straight_fin_efficiency_convective_tip_f32(
                -1.0,
                1.0,
                &raw mut out,
                core::ptr::null_mut(),
            )
        },
        257
    );
    assert_eq!(out.value, -7.0);
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_straight_fin_efficiency_convective_tip_f32(
                -1.0,
                1.0,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        },
        772
    );
    let mut out = RmHtconvEstimate {
        value: -7.0_f32,
        out_of_range: -7,
    };
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_pin_fin_efficiency_adiabatic_tip_f32(
                -1.0,
                &raw mut out,
                core::ptr::null_mut(),
            )
        },
        257
    );
    assert_eq!(out.value, -7.0);
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_pin_fin_efficiency_adiabatic_tip_f32(
                -1.0,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        },
        516
    );
    let mut out = RmHtconvEstimate {
        value: -7.0_f32,
        out_of_range: -7,
    };
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_pin_fin_efficiency_convective_tip_f32(
                -1.0,
                1.0,
                &raw mut out,
                core::ptr::null_mut(),
            )
        },
        257
    );
    assert_eq!(out.value, -7.0);
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_pin_fin_efficiency_convective_tip_f32(
                -1.0,
                1.0,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        },
        772
    );
    let mut out = RmHtconvEstimate {
        value: -7.0_f32,
        out_of_range: -7,
    };
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_corrected_fin_length_f32(-1.0, 1.0, &raw mut out, core::ptr::null_mut())
        },
        257
    );
    assert_eq!(out.value, -7.0);
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_corrected_fin_length_f32(
                -1.0,
                1.0,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        },
        772
    );
    let mut out = RmHtconvEstimate {
        value: -7.0_f32,
        out_of_range: -7,
    };
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_overall_surface_efficiency_f32(
                -1.0,
                1.0,
                1.0,
                &raw mut out,
                core::ptr::null_mut(),
            )
        },
        257
    );
    assert_eq!(out.value, -7.0);
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_overall_surface_efficiency_f32(
                -1.0,
                1.0,
                1.0,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        },
        1028
    );
    let mut out = RmHtconvEstimate {
        value: -7.0_f32,
        out_of_range: -7,
    };
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_annular_fin_efficiency_adiabatic_tip_f32(
                -1.0,
                1.0,
                &raw mut out,
                core::ptr::null_mut(),
            )
        },
        257
    );
    assert_eq!(out.value, -7.0);
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_annular_fin_efficiency_adiabatic_tip_f32(
                -1.0,
                1.0,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        },
        772
    );
    let mut out = RmHtconvEstimate {
        value: -7.0_f32,
        out_of_range: -7,
    };
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_annular_fin_efficiency_convective_tip_f32(
                -1.0,
                1.0,
                1.0,
                &raw mut out,
                core::ptr::null_mut(),
            )
        },
        257
    );
    assert_eq!(out.value, -7.0);
    assert_eq!(
        /* SAFETY: output is null or a live exclusive caller buffer; detail is null. */
        unsafe {
            rm_htconv_annular_fin_efficiency_convective_tip_f32(
                -1.0,
                1.0,
                1.0,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        },
        1028
    );
}

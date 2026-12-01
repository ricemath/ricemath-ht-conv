//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helper the fixture values themselves (no function of the crate), so
//! they prove that the bounds, the range column and the properties of the fixtures hold for
//! exact data, for every function of the plan. The last tests check the fixture files
//! themselves: both files hold every function of the plan, the tolerance factors have their
//! floor, the range column is set on value rows only, and the hard cases of `PLAN.md` have
//! rows. (All tests that read the fixtures are in this file and in the function test files,
//! because each test file that uses `tests/common` must use `replay`.)

mod common;

use std::collections::HashMap;

use common::{Table, num, opt};
use ricemath_ht_conv::internal_turbulent::{
    dittus_boelter_nusselt, gnielinski_nusselt, petukhov_friction_factor,
};
use ricemath_ht_conv::{Error, Estimate, Float, HeatFlow};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("gnielinski_nusselt", |_, a| {
        gnielinski_nusselt(a[0], a[1], a[2]).map(|e| Estimate {
            value: e.value * (1.0 + 1e-12),
            ..e
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("petukhov_friction_factor", |_, a| {
        petukhov_friction_factor(a[0]).map(|e| Estimate {
            value: e.value * (1.0 + 1e-5),
            ..e
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay::<f64, _>("petukhov_friction_factor", |_, a| {
        petukhov_friction_factor(a[0].abs().max(1.0))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("gnielinski_nusselt", |_, a| {
        gnielinski_nusselt(a[0], a[1], a[2]).map_err(|_| Error::InvalidInput {
            name: "x",
            reason: "test",
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_range_flag() {
    common::replay::<f64, _>("gnielinski_nusselt", |_, a| {
        gnielinski_nusselt(a[0], a[1], a[2]).map(|e| Estimate {
            out_of_range: None,
            ..e
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_falling_value() {
    common::replay::<f64, _>("dittus_boelter_nusselt", |_, a| {
        dittus_boelter_nusselt(a[0], a[1], HeatFlow::ToFluid).map(|e| Estimate {
            value: if a[0] > 1e6 { e.value * 0.999 } else { e.value },
            ..e
        })
    });
}

/// The wrong exponent of the other heat flow: the variant column selects it, and the rows of
/// `from_fluid` reject `n = 0.4`.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_heat_flow() {
    common::replay::<f64, _>("dittus_boelter_nusselt", |_, a| {
        dittus_boelter_nusselt(a[0], a[1], HeatFlow::ToFluid)
    });
}

/// The constant 1.07 of the Petukhov form in place of the 1 of the Gnielinski denominator.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_petukhov_constant_in_gnielinski() {
    common::replay::<f64, _>("gnielinski_nusselt", |_, a| {
        let (re, pr, fd) = (a[0], a[1], a[2]);
        gnielinski_nusselt(re, pr, fd).map(|e| {
            let den = 1.0 + 12.7 * (fd / 8.0).sqrt() * (pr.powf(2.0 / 3.0) - 1.0);
            Estimate {
                value: e.value * den / (den + 0.07),
                ..e
            }
        })
    });
}

/// The key of a fixture row: function, variant, bits of the arguments.
type RowKey = (String, String, Vec<u64>);

/// The fixture result of each row: the value or the error text, and the range text.
struct Oracle {
    map: HashMap<RowKey, (Result<f64, String>, String)>,
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let t = Table::read::<T>();
        let (f, v, e, o, g) = (
            t.col("function"),
            t.col("variant"),
            t.col("error"),
            t.col("o"),
            t.col("range"),
        );
        let mut map = HashMap::new();
        for r in &t.rows {
            let key: Vec<u64> = common::args::<T>(&t, r)
                .iter()
                .map(|x| x.to_f64().to_bits())
                .collect();
            let want = match opt(&r[o]) {
                Some(x) => Ok(x),
                None => Err(r[e].clone()),
            };
            map.insert((r[f].clone(), r[v].clone(), key), (want, r[g].clone()));
        }
        Self { map }
    }

    fn get<T: Float>(
        &self,
        function: &str,
        variant: &str,
        args: &[T],
    ) -> Result<Estimate<T>, Error> {
        let key = (
            function.to_string(),
            variant.to_string(),
            args.iter().map(|x| x.to_f64().to_bits()).collect(),
        );
        match self.map.get(&key) {
            Some((Ok(x), range)) => Ok(Estimate {
                value: T::from_f64(*x),
                out_of_range: (range != "in").then(|| &*Box::leak(range.clone().into_boxed_str())),
            }),
            Some((Err(e), _)) => match e.strip_prefix("InvalidInput:") {
                Some(name) => Err(Error::InvalidInput {
                    name: Box::leak(name.to_string().into_boxed_str()),
                    reason: "fixture",
                }),
                None => Err(Error::NoValue { reason: "fixture" }),
            },
            None => panic!("no fixture row {key:?}"),
        }
    }
}

fn helpers_accept_the_oracle<T: Float>() -> (usize, usize) {
    let oracle = Oracle::new::<T>();
    let t = Table::read::<T>();
    let fcol = t.col("function");
    let mut names: Vec<String> = t.rows.iter().map(|r| r[fcol].clone()).collect();
    names.sort();
    names.dedup();
    let mut rows = 0;
    for function in &names {
        let r = common::replay::<T, _>(function, |v, a| oracle.get(function, v, a));
        rows += r.rows;
        // The f64 file holds the oracle as f64 values; the rounding to f32 is half a unit.
        assert!(r.worst <= 0.5, "{function}: {}", r.worst);
    }
    (names.len(), rows)
}

#[test]
fn helpers_accept_the_f64_oracle() {
    let (functions, rows) = helpers_accept_the_oracle::<f64>();
    assert_eq!(functions, 31);
    assert_eq!(rows, Table::read::<f64>().rows.len());
}

#[test]
fn helpers_accept_the_f32_oracle() {
    let (functions, rows) = helpers_accept_the_oracle::<f32>();
    assert_eq!(functions, 31);
    assert_eq!(rows, Table::read::<f32>().rows.len());
}

/// A row of the f32 file holds f32 values: the arguments round-trip through f32.
#[test]
fn f32_arguments_are_f32_values() {
    let t = Table::read::<f32>();
    for c in ["a1", "a2", "a3", "a4", "a5"] {
        let i = t.col(c);
        for r in &t.rows {
            if let Some(v) = opt(&r[i]) {
                let back = f64::from(<f32 as Float>::from_f64(v));
                assert!(v.is_nan() || back.to_bits() == v.to_bits(), "{c} {v}");
            }
        }
    }
}

/// The variant texts of the fixture name valid heat flows, layouts and row counts.
#[test]
fn variants_parse() {
    let t = Table::read::<f64>();
    let (f, v) = (t.col("function"), t.col("variant"));
    for r in &t.rows {
        let variant = r[v].as_str();
        match r[f].as_str() {
            "dittus_boelter_nusselt" => {
                assert!(variant == "to_fluid" || variant == "from_fluid");
            }
            "zukauskas_tube_bank_nusselt" | "tube_bank_max_velocity_ratio" => {
                assert!(variant == "aligned" || variant == "staggered");
            }
            "zukauskas_row_correction" => {
                let (layout, rows) = variant.split_once('/').unwrap();
                assert!(layout == "aligned" || layout == "staggered");
                assert!(rows.parse::<u32>().is_ok());
            }
            _ => assert_eq!(variant, "-"),
        }
    }
}

const PLAN: [&str; 31] = [
    "catton_vertical_enclosure_nusselt",
    "churchill_bernstein_cylinder_nusselt",
    "churchill_chu_horizontal_cylinder_nusselt",
    "churchill_chu_vertical_plate_laminar_nusselt",
    "churchill_chu_vertical_plate_nusselt",
    "churchill_ozoe_flat_plate_local_nusselt",
    "churchill_sphere_natural_nusselt",
    "colburn_nusselt",
    "concentric_cylinders_conductivity_ratio",
    "concentric_spheres_conductivity_ratio",
    "dittus_boelter_nusselt",
    "flat_plate_laminar_average_nusselt",
    "flat_plate_laminar_local_nusselt",
    "flat_plate_mixed_average_nusselt",
    "flat_plate_turbulent_local_nusselt",
    "globe_dropkin_horizontal_enclosure_nusselt",
    "gnielinski_nusselt",
    "hausen_nusselt",
    "hollands_horizontal_enclosure_nusselt",
    "horizontal_plate_lower_hot_nusselt",
    "horizontal_plate_upper_hot_nusselt",
    "macgregor_emery_vertical_enclosure_nusselt",
    "petukhov_friction_factor",
    "petukhov_nusselt",
    "sieder_tate_laminar_nusselt",
    "sieder_tate_turbulent_nusselt",
    "tube_bank_max_velocity_ratio",
    "whitaker_sphere_nusselt",
    "zukauskas_cylinder_nusselt",
    "zukauskas_row_correction",
    "zukauskas_tube_bank_nusselt",
];

fn names<T: Float>() -> Vec<String> {
    let t = Table::read::<T>();
    let c = t.col("function");
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_hold_the_plan() {
    assert_eq!(names::<f64>(), PLAN, "values.tsv");
    assert_eq!(names::<f32>(), PLAN, "values_f32.tsv");
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let (e, o, s, k, g) = (
            t.col("error"),
            t.col("o"),
            t.col("scale"),
            t.col("k"),
            t.col("range"),
        );
        for r in &t.rows {
            if r[e] == "-" {
                assert!(num(&r[k]) >= 16.0, "{}: {r:?}", t.name);
                assert!(num(&r[s]) >= num(&r[o]).abs(), "{}: {r:?}", t.name);
                assert!(num(&r[o]) > 0.0, "{}: {r:?}", t.name);
                assert!(r[g] != "-", "{}: {r:?}", t.name);
            } else {
                assert!(
                    r[o] == "-" && r[k] == "-" && r[g] == "-",
                    "{}: {r:?}",
                    t.name
                );
                assert!(
                    r[e] == "NoValue" || r[e].starts_with("InvalidInput:"),
                    "{}: {r:?}",
                    t.name
                );
            }
        }
    }
}

/// A hard case of `PLAN.md`: the function, the error or range text, and a test of `a1 .. a3`.
type Case = (&'static str, &'static str, fn(f64, f64, f64) -> bool);

const HARD_CASES: [Case; 12] = [
    // Gnielinski: no value at Re = 1000; a value just above it; a negative denominator.
    ("gnielinski_nusselt", "NoValue", |re, _, _| {
        (re - 1000.0).abs() < 1e-9
    }),
    ("gnielinski_nusselt", "re", |re, _, _| {
        re > 1000.0 && re < 1000.001
    }),
    ("gnielinski_nusselt", "NoValue", |re, pr, fd| {
        re > 3000.0 && pr < 0.02 && fd > 1.0
    }),
    // Petukhov friction factor at its pole (Re near 7.97) on both sides.
    ("petukhov_friction_factor", "NoValue", |re, _, _| {
        (re - 7.97).abs() < 1e-6
    }),
    ("petukhov_friction_factor", "re", |re, _, _| {
        (re - 8.0).abs() < 1e-6
    }),
    // The range bounds: the bound itself is inside, the next value outside.
    ("dittus_boelter_nusselt", "in", |re, pr, _| {
        (re - 1e4).abs() < 1e-9 && (pr - 160.0).abs() < 1e-9
    }),
    ("dittus_boelter_nusselt", "re", |re, _, _| {
        re < 1e4 && re > 9999.99
    }),
    // The mixed boundary layer just above the transition, and far below it (no value).
    ("flat_plate_mixed_average_nusselt", "in", |re, _, rc| {
        re > rc && re - rc <= 0.5
    }),
    (
        "flat_plate_mixed_average_nusselt",
        "NoValue",
        |re, _, rc| re < rc / 10.0,
    ),
    // The bounds of the Zukauskas table.
    ("zukauskas_cylinder_nusselt", "in", |re, _, _| {
        (re - 40.0).abs() < 1e-9
    }),
    ("zukauskas_cylinder_nusselt", "in", |re, _, _| {
        re < 40.0 && re > 39.99
    }),
    // The effective Rayleigh number of the annuli flags the range.
    (
        "concentric_cylinders_conductivity_ratio",
        "ra",
        |_, _, r| r < 1.001,
    ),
];

/// The hard cases of `PLAN.md` have rows in both files.
#[test]
fn the_hard_cases_have_rows() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let (f, e, g) = (t.col("function"), t.col("error"), t.col("range"));
        let a: Vec<usize> = ["a1", "a2", "a3"].iter().map(|c| t.col(c)).collect();
        for (function, what, test) in HARD_CASES {
            let found = t.rows.iter().any(|r| {
                let v: Vec<f64> = a.iter().map(|&i| opt(&r[i]).unwrap_or(0.0)).collect();
                r[f] == function && (r[e] == what || r[g] == what) && test(v[0], v[1], v[2])
            });
            assert!(found, "{}: no row of the case {function} {what}", t.name);
        }
        // The tube overlap of a staggered bank.
        assert!(
            t.rows
                .iter()
                .any(|r| r[f] == "tube_bank_max_velocity_ratio" && r[e] == "InvalidInput:sl_over_d")
        );
    }
}

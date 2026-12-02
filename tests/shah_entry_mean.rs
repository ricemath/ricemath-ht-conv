//! Shah thermal entry mean: independent oracle, Graetz series and properties.

use ricemath_ht_conv::internal_laminar::shah_entry_mean_nusselt_t as shah;
use ricemath_ht_conv::{Error, Float};

fn replay<T: Float>(data: &str) -> Result<(), Box<dyn core::error::Error>> {
    let mut count = 0;
    for line in data
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let [_, re, pr, dl, o, _, x, k, error, range]: [&str; 10] = line
            .split('\t')
            .collect::<Vec<_>>()
            .try_into()
            .map_err(|_| "columns")?;
        let inputs = [re, pr, dl].map(|s| s.parse::<f64>().map(T::from_f64));
        let [re, pr, dl] = inputs;
        let got = shah(re?, pr?, dl?);
        if error != "-" {
            match got {
                Err(Error::InvalidInput { name, .. }) => assert_eq!(name, error),
                Err(Error::NoValue { .. }) => assert_eq!(error, "NoValue"),
                other => return Err(format!("{line}: {other:?}").into()),
            }
            continue;
        }
        let got = got?;
        let oracle = T::from_f64(o.parse()?);
        let bound = T::from_f64(k.parse()?) * T::EPSILON * oracle.abs();
        assert!((got.value - oracle).abs() <= bound, "{line}: {got:?}");
        assert_eq!(
            got.out_of_range,
            if range == "-" { None } else { Some(range) }
        );
        if x != "-" {
            let exact = T::from_f64(x.parse()?);
            assert!(
                (got.value - exact).abs() <= T::from_f64(0.05) * exact,
                "{line}"
            );
        }
        count += 1;
    }
    assert!(count >= 20);
    Ok(())
}

#[test]
fn generated_rows_meet_oracle_and_graetz_bounds() -> Result<(), Box<dyn core::error::Error>> {
    replay::<f64>(include_str!("data/shah_entry_mean.tsv"))?;
    replay::<f32>(include_str!("data/shah_entry_mean_f32.tsv"))
}

#[test]
fn zero_length_ratio_and_reynolds_flag() -> Result<(), Error> {
    for re in [1.0, 2299.0, 2300.0, 2301.0] {
        for pr in [0.7, 7.0] {
            let got = shah(re, pr, 0.0_f64)?;
            assert!((got.value - 3.657).abs() < f64::EPSILON);
            assert_eq!(
                got.out_of_range,
                if re > 2300.0 { Some("re") } else { None }
            );
            let got32 = shah(f32::from_f64(re), f32::from_f64(pr), 0.0_f32)?;
            assert!((got32.value - 3.657).abs() < f32::EPSILON);
            assert_eq!(got32.out_of_range, got.out_of_range);
        }
    }
    Ok(())
}

#[test]
fn rises_inside_each_piece_and_agrees_across_precisions() -> Result<(), Error> {
    for grid in [
        [0.5, 1.0, 10.0, 30.0],
        [34.0, 50.0, 100.0, 199.0],
        [200.0, 500.0, 1000.0, 2000.0],
    ] {
        let mut previous = 0.0;
        for gz in grid {
            let y = shah(1.0_f64, 1.0, gz)?.value;
            let y32 = f64::from(shah(1.0_f32, 1.0, f32::from_f64(gz))?.value);
            assert!(y > previous);
            assert!((y32 - y).abs() <= 1e-5 * y);
            previous = y;
        }
    }
    Ok(())
}

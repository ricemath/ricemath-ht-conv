//! Concurrent C calls reproduce single-thread values, ranges, errors and caller-owned details.

#[cfg(test)]
mod tests {
    use ricemath_ht_conv::Float;
    use ricemath_ht_conv_capi::*;

    type Row<'a> = (&'a str, &'a str, Vec<f64>);
    type Snapshot = (i32, u64, i32, RmHtconvErrorDetail);

    fn dirty_detail() -> RmHtconvErrorDetail {
        RmHtconvErrorDetail {
            code: -7,
            set: 31,
            expected: 7,
            found: 7,
            index: 7,
            expected_value: 7.0,
            found_value: 7.0,
            field: [7; 32],
            reason: [7; 128],
        }
    }

    macro_rules! calls {
        ($name:ident, $t:ty, $bits:expr, [$gn:ident, $db:ident, $bank:ident, $rows:ident, $cat:ident]) => {
            fn $name(row: &Row<'_>) -> Snapshot {
                let mut out = RmHtconvEstimate {
                    value: <$t>::from_f64(-7.0),
                    out_of_range: -7,
                };
                let mut detail = dirty_detail();
                let a: Vec<_> = row.2.iter().map(|v| <$t>::from_f64(*v)).collect();
                let layout = match row.1.split('/').next().unwrap() {
                    "aligned" => 0,
                    "staggered" => 1,
                    _ => -1,
                };
                // SAFETY: every call receives two distinct writable local structs.
                let code = unsafe {
                    match row.0 {
                        "gnielinski_nusselt" => {
                            $gn(a[0], a[1], a[2], &raw mut out, &raw mut detail)
                        }
                        "dittus_boelter_nusselt" => {
                            let flow = match row.1 {
                                "to_fluid" => 0,
                                "from_fluid" => 1,
                                _ => -1,
                            };
                            $db(a[0], a[1], flow, &raw mut out, &raw mut detail)
                        }
                        "zukauskas_tube_bank_nusselt" => $bank(
                            layout,
                            a[0],
                            a[1],
                            a[2],
                            a[3],
                            &raw mut out,
                            &raw mut detail,
                        ),
                        "zukauskas_row_correction" => $rows(
                            layout,
                            row.1.split_once('/').unwrap().1.parse().unwrap(),
                            &raw mut out,
                            &raw mut detail,
                        ),
                        "catton_vertical_enclosure_nusselt" => {
                            $cat(a[0], a[1], a[2], &raw mut out, &raw mut detail)
                        }
                        _ => panic!("unknown function {}", row.0),
                    }
                };
                (code, $bits(out.value), out.out_of_range, detail)
            }
        };
    }

    calls!(
        call64,
        f64,
        f64::to_bits,
        [
            rm_htconv_gnielinski_nusselt,
            rm_htconv_dittus_boelter_nusselt,
            rm_htconv_zukauskas_tube_bank_nusselt,
            rm_htconv_zukauskas_row_correction,
            rm_htconv_catton_vertical_enclosure_nusselt
        ]
    );
    calls!(
        call32,
        f32,
        |v: f32| u64::from(v.to_bits()),
        [
            rm_htconv_gnielinski_nusselt_f32,
            rm_htconv_dittus_boelter_nusselt_f32,
            rm_htconv_zukauskas_tube_bank_nusselt_f32,
            rm_htconv_zukauskas_row_correction_f32,
            rm_htconv_catton_vertical_enclosure_nusselt_f32
        ]
    );

    fn rows(text: &str) -> Vec<Row<'_>> {
        let mut lines = text.lines().filter(|line| !line.starts_with('#'));
        let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
        let column = |name| columns.iter().position(|c| *c == name).unwrap();
        let mut rows: Vec<Row<'_>> = Vec::new();
        for line in lines {
            let cells: Vec<_> = line.split('\t').collect();
            let get = |name| cells[column(name)];
            if !matches!(
                get("function"),
                "gnielinski_nusselt"
                    | "dittus_boelter_nusselt"
                    | "zukauskas_tube_bank_nusselt"
                    | "zukauskas_row_correction"
                    | "catton_vertical_enclosure_nusselt"
            ) {
                continue;
            }
            rows.push((
                get("function"),
                get("variant"),
                ["a1", "a2", "a3", "a4", "a5"]
                    .into_iter()
                    .map(get)
                    .filter(|s| *s != "-")
                    .map(|s| s.parse().unwrap())
                    .collect(),
            ));
        }
        let base = rows
            .iter()
            .find(|r| r.0 == "dittus_boelter_nusselt")
            .unwrap();
        rows.push((base.0, "bad_heat_flow", base.2.clone()));
        rows
    }

    #[test]
    fn concurrent_calls_match_single_thread() {
        let run64: fn(&Row<'_>) -> Snapshot = call64;
        for (text, call) in [
            (include_str!("../../tests/fixtures/values.tsv"), run64),
            (include_str!("../../tests/fixtures/values_f32.tsv"), call32),
        ] {
            let rows = rows(text);
            assert_eq!(rows.len(), 1632);
            let expected: Vec<_> = rows.iter().map(call).collect();
            assert!(expected.iter().any(|s| s.0 == RM_HTCONV_NO_VALUE));
            assert!(
                expected
                    .iter()
                    .any(|s| s.0 & 255 == RM_HTCONV_INVALID_INPUT)
            );
            assert_eq!(expected.last().unwrap().0, 769);
            std::thread::scope(|scope| {
                for thread in 0..4 {
                    let (rows, expected) = (&rows, &expected);
                    scope.spawn(move || {
                        for round in 0..3 {
                            for offset in 0..rows.len() {
                                let i = (thread * rows.len() / 4 + offset) % rows.len();
                                let got = call(&rows[i]);
                                assert_eq!(
                                    got, expected[i],
                                    "thread {thread}, round {round}, row {i}: {:?}",
                                    rows[i]
                                );
                                assert_eq!(
                                    got.3.expected_value.to_bits(),
                                    expected[i].3.expected_value.to_bits()
                                );
                                assert_eq!(
                                    got.3.found_value.to_bits(),
                                    expected[i].3.found_value.to_bits()
                                );
                            }
                        }
                    });
                }
            });
            println!(
                "{} baseline rows, {} concurrent calls",
                rows.len(),
                rows.len() * 12
            );
        }
    }
}

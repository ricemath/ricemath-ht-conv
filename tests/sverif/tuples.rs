//! Package-safe replay of the fixture/data collision table, using spec argument metadata.

use ricemath_ht_conv::Float;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

type Key = (String, String, String, Vec<u64>);

fn bits(value: f64, kind: &str) -> u64 {
    let value = if kind == "f32" {
        <f32 as ricemath_ht_conv::Float>::from_f64(value).to_f64()
    } else {
        assert_eq!(kind, "f64");
        value
    };
    if value == 0.0 { 0 } else { value.to_bits() }
}

fn key(name: &str, kind: &str, variant: &str, args: &[f64]) -> Key {
    let variant = if matches!(
        name,
        "dittus_boelter_nusselt"
            | "mixed_convection_nusselt"
            | "zukauskas_tube_bank_nusselt"
            | "zukauskas_row_correction"
            | "tube_bank_max_velocity_ratio"
    ) || name.ends_with("_u")
    {
        variant.to_owned()
    } else if name.starts_with("rohsenow_")
        || name.starts_with("zuber_critical")
        || name.starts_with("nusselt_film_")
    {
        variant
            .split(';')
            .map(|v| format!("{:016x}", bits(super::common::num(v), kind)))
            .collect::<Vec<_>>()
            .join(";")
    } else {
        "-".to_owned()
    };
    (
        name.to_owned(),
        kind.to_owned(),
        variant,
        args.iter().map(|v| bits(*v, kind)).collect(),
    )
}

pub(super) struct Fixtures(BTreeSet<Key>);

impl Fixtures {
    pub(super) fn read() -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let schema: BTreeMap<_, _> = include_str!("generated/tuple_schema.tsv")
            .lines()
            .skip(1)
            .map(|line| {
                let (name, args) = line.split_once('\t').unwrap();
                (
                    name,
                    args.split(',')
                        .filter(|s| !s.is_empty())
                        .collect::<Vec<_>>(),
                )
            })
            .collect();
        let mut stack = vec![root.join("tests/fixtures"), root.join("tests/data")];
        let mut keys = BTreeSet::new();
        while let Some(path) = stack.pop() {
            if path.is_dir() {
                stack.extend(std::fs::read_dir(path).unwrap().map(|e| e.unwrap().path()));
            } else {
                read_file(&path, &schema, &mut keys);
            }
        }
        assert!(!keys.is_empty());
        Self(keys)
    }

    pub(super) fn require_unused(
        &self,
        name: &str,
        variant: &str,
        args: &[f64],
    ) -> Result<(), String> {
        for kind in ["f64", "f32"] {
            if self.0.contains(&key(name, kind, variant, args)) {
                return Err(format!(
                    "fresh tuple repeats fixture/data: {name} {kind} {variant} {args:?}"
                ));
            }
        }
        Ok(())
    }
}

fn read_file(path: &Path, schema: &BTreeMap<&str, Vec<&str>>, keys: &mut BTreeSet<Key>) {
    let text = std::fs::read_to_string(path).unwrap();
    let mut lines = text
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    let Some(first) = lines.next() else { return };
    let header: Vec<_> = if matches!(first.split('\t').next(), Some("function" | "inner_mr")) {
        first.split('\t').collect()
    } else {
        Vec::new()
    };
    let kinds = if path
        .file_stem()
        .unwrap()
        .to_str()
        .unwrap()
        .ends_with("_f32")
    {
        vec!["f32"]
    } else {
        let sibling: PathBuf = path.with_file_name(format!(
            "{}_f32.tsv",
            path.file_stem().unwrap().to_str().unwrap()
        ));
        if sibling.exists() {
            vec!["f64"]
        } else {
            vec!["f64", "f32"]
        }
    };
    let rows: Vec<_> = if header.is_empty() {
        std::iter::once(first).chain(lines).collect()
    } else {
        lines.collect()
    };
    for line in rows {
        let cells: Vec<_> = line.split('\t').collect();
        if header.first() == Some(&"inner_mr") {
            for (name, count) in [
                ("annular_fin_efficiency_adiabatic_tip", 2),
                ("annular_fin_efficiency_convective_tip", 3),
            ] {
                let args: Vec<_> = cells[..count]
                    .iter()
                    .map(|v| super::common::num(v))
                    .collect();
                for kind in &kinds {
                    keys.insert(key(name, kind, "-", &args));
                }
            }
            continue;
        }
        let name = cells[0];
        let Some(arguments) = schema.get(name) else {
            continue;
        };
        let (mut variant, raw) = decode(path, &header, &cells, arguments);
        let mut args: Vec<_> = raw
            .iter()
            .filter(|v| **v != "-")
            .map(|v| super::common::num(v))
            .collect();
        if name == "zukauskas_row_correction" {
            if let Some((v, n)) = variant.split_once('/') {
                args = vec![super::common::num(n)];
                variant = v.to_owned();
            }
        }
        for kind in &kinds {
            keys.insert(key(name, kind, &variant, &args));
        }
    }
}

fn decode<'a>(
    path: &Path,
    header: &[&str],
    cells: &[&'a str],
    arguments: &[&str],
) -> (String, Vec<&'a str>) {
    let name = cells[0];
    if header.is_empty() {
        let stem = path.file_stem().unwrap().to_str().unwrap();
        if stem.starts_with("cylinder_more") {
            return ("-".to_owned(), cells[1..=arguments.len()].to_vec());
        }
        assert!(
            stem.starts_with("liquid_metal"),
            "unknown data layout: {}",
            path.display()
        );
        return (cells[1].to_owned(), cells[2..3].to_vec());
    }
    assert_eq!(header.len(), cells.len(), "{}", path.display());
    let row: BTreeMap<_, _> = header.iter().copied().zip(cells.iter().copied()).collect();
    let mut variant = row.get("variant").copied().unwrap_or("-").to_owned();
    let raw = if let Some(inputs) = row.get("inputs") {
        inputs.split(',').collect()
    } else if row.contains_key("rl") {
        if name.starts_with("rohsenow_")
            || name.starts_with("zuber_critical")
            || name.starts_with("nusselt_film_")
        {
            variant = ["rl", "rv", "ml", "kl", "cpl", "hfg", "st"]
                .iter()
                .map(|k| row[k])
                .collect::<Vec<_>>()
                .join(";");
        }
        phase_fields(name).iter().map(|k| row[k]).collect()
    } else if row.contains_key("a1") {
        (1..=arguments.len())
            .map(|i| row[format!("a{i}").as_str()])
            .collect()
    } else {
        arguments.iter().map(|k| row[k]).collect()
    };
    (variant, raw)
}

fn phase_fields(name: &str) -> &[&str] {
    match name {
        "rohsenow_heat_flux" | "rohsenow_excess_temperature" => &["g", "p1", "p2", "p3"],
        "zuber_critical_heat_flux" | "inclined_plate_gravity" => &["g", "p1"],
        "zuber_large_plate_constant" => &[],
        "nusselt_film_thickness"
        | "nusselt_film_local_coefficient"
        | "nusselt_film_condensation_plate" => &["g", "p1", "p2"],
        "condensate_flow_per_width" => &["p1", "p2", "p3", "hfg"],
        "film_reynolds_number" => &["p1", "ml"],
        other => panic!("unknown phase data function: {other}"),
    }
}

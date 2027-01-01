//! Read extension bounds directly from packaged data, without an external interpreter.
use super::Float;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub(super) struct Row {
    pub id: String,
    pub name: String,
    pub variant: String,
    pub args: Vec<f64>,
    pub oracle: f64,
    pub bound: f64,
}

fn files(path: &Path, result: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(path).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, result);
        } else if path.extension().is_some_and(|ext| ext == "tsv") {
            result.push(path);
        }
    }
}

fn columns<'a>(path: &Path, lines: &mut impl Iterator<Item = (usize, &'a str)>) -> Vec<&'a str> {
    let stem = path.file_stem().unwrap().to_str().unwrap();
    if stem.starts_with("cylinder_more") {
        vec![
            "function",
            "re",
            "pr",
            "viscosity_ratio",
            "o",
            "x",
            "k",
            "error",
            "range",
        ]
    } else if stem.starts_with("liquid_metal") {
        vec!["function", "variant", "a1", "o", "range", "error"]
    } else {
        lines.next().unwrap().1.split('\t').collect()
    }
}

fn arguments(row: &BTreeMap<&str, &str>) -> (String, Vec<f64>) {
    let parse = |keys: &[&str]| {
        keys.iter()
            .filter_map(|key| row.get(key))
            .filter(|s| **s != "-")
            .map(|s| s.parse().unwrap())
            .collect()
    };
    if row.contains_key("rl") {
        let variant = ["rl", "rv", "ml", "kl", "cpl", "hfg", "st"]
            .map(|key| row[key])
            .join(";");
        let keys: &[&str] = match row["function"] {
            "condensate_flow_per_width" => &["p1", "p2", "p3", "hfg"],
            "film_reynolds_number" => &["p1", "ml"],
            _ => &["g", "p1", "p2", "p3"],
        };
        (variant, parse(keys))
    } else {
        let keys: &[&str] = if row.contains_key("inner_mr") {
            &["inner_mr", "outer_mr", "tip_parameter"]
        } else if row.contains_key("a1") {
            &["a1", "a2", "a3", "a4", "a5"]
        } else {
            &["re", "pr", "d_over_l", "viscosity_ratio"]
        };
        (row.get("variant").unwrap_or(&"-").to_string(), parse(keys))
    }
}

fn bound<T: Float>(path: &Path, text: &str, row: &BTreeMap<&str, &str>, oracle: f64) -> f64 {
    if let Some(k) = row.get("k") {
        let k: f64 = k.parse().unwrap();
        assert!(k.is_finite() && k > 0.0);
        let scale = row
            .get("scale")
            .map_or(oracle.abs(), |s| s.parse().unwrap());
        k * T::EPSILON.to_f64() * scale
    } else if let Some(bound) = row.get("bound") {
        bound.parse().unwrap()
    } else if path
        .file_stem()
        .unwrap()
        .to_str()
        .unwrap()
        .starts_with("liquid_metal")
    {
        assert!(text.contains("16 * eps * |o|"));
        16.0 * T::EPSILON.to_f64() * oracle.abs()
    } else {
        assert_eq!(path.file_stem().unwrap(), "annular_fin");
        assert!(text.contains("Relative bound: 2e-11 f64, 4e-6 f32"));
        let relative = if T::MANTISSA_DIGITS == 24 {
            4e-6
        } else {
            2e-11
        };
        relative * oracle.abs()
    }
}

pub(super) fn rows<T: Float>() -> Vec<Row> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut paths = Vec::new();
    files(&root.join("tests/data"), &mut paths);
    paths.sort();
    let mut result = Vec::new();
    for path in paths {
        let stem = path.file_stem().unwrap().to_str().unwrap();
        let is_f32 = T::MANTISSA_DIGITS == 24;
        if stem.ends_with("_f32") != is_f32
            && (!is_f32 || path.with_file_name(format!("{stem}_f32.tsv")).exists())
        {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let mut lines = text
            .lines()
            .enumerate()
            .filter(|(_, s)| !s.is_empty() && !s.starts_with('#'));
        let columns = columns(&path, &mut lines);
        for (line, value) in lines {
            let values: Vec<_> = value.split('\t').collect();
            assert_eq!(columns.len(), values.len());
            let row: BTreeMap<_, _> = columns.iter().copied().zip(values).collect();
            let Some(oracle) = row.get("o").filter(|s| **s != "-") else {
                continue;
            };
            if row.get("error").is_some_and(|s| *s != "-") {
                continue;
            }
            let oracle = oracle.parse().unwrap();
            let bound = bound::<T>(&path, &text, &row, oracle);
            assert!(bound.is_finite() && bound >= 0.0);
            let (variant, args) = arguments(&row);
            result.push(Row {
                id: format!(
                    "{}:{}",
                    path.strip_prefix(root).unwrap().display(),
                    line + 1
                ),
                name: row
                    .get("function")
                    .unwrap_or(&"annular_fin_efficiency_convective_tip")
                    .to_string(),
                variant,
                args,
                oracle,
                bound,
            });
        }
    }
    result
}

#[test]
fn row_bounds_preserve_k_scale_and_typed_epsilon() {
    let mut row = BTreeMap::from([("k", "5"), ("scale", "7")]);
    let path = Path::new("synthetic.tsv");
    assert_eq!(bound::<f64>(path, "", &row, 3.0), 5.0 * f64::EPSILON * 7.0);
    assert_eq!(
        bound::<f32>(path, "", &row, 3.0),
        5.0 * f64::from(f32::EPSILON) * 7.0
    );
    row.insert("k", "9");
    assert_eq!(bound::<f64>(path, "", &row, 3.0), 9.0 * f64::EPSILON * 7.0);
    row.insert("k", "128");
    assert_eq!(
        bound::<f64>(path, "", &row, 3.0),
        128.0 * f64::EPSILON * 7.0
    );
    row.remove("k");
    row.insert("bound", "0.125");
    assert_eq!(bound::<f32>(path, "", &row, 3.0), 0.125);
    assert_eq!(bound::<f64>(path, "", &row, 3.0), 0.125);
}

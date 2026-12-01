//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/values.tsv` (f64) or
//! `values_f32.tsv` (f32). The rules of the routes O, X and P and of the range column are
//! written in the header of each fixture file and in the doc of [`replay`]. The helper
//! collects every failed check and panics at the end with the text `failed rows` and the
//! list. `tests/replay_guard.rs` proves that the helper rejects wrong results.
//!
//! A function under test is given as a closure `|variant, args|`: `variant` is the text of
//! the column `variant` (`-`, a heat flow `to_fluid` / `from_fluid`, a tube layout `aligned` /
//! `staggered`, or `layout/rows`; the test file turns it into the argument) and `args` holds
//! the numeric arguments `a1` .. `a5` of the row (those that are not `-`) in the order of the
//! signature. Examples: `|_, a| gnielinski_nusselt(a[0], a[1], a[2])`,
//! `|v, a| dittus_boelter_nusselt(a[0], a[1], heat_flow(v))`.
//!
//! Every item here is used by [`replay`], so no test file that uses [`replay`] has dead code
//! of this module (lint standard v1 has no `allow`).

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use ricemath_ht_conv::{Error, Estimate, Float};

/// One fixture file: the column names and the data rows (the header lines `#` are skipped).
pub(crate) struct Table {
    pub(crate) name: String,
    pub(crate) columns: Vec<String>,
    pub(crate) rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads `tests/fixtures/values.tsv` (f64) or `values_f32.tsv` (f32).
    pub(crate) fn read<T: Float>() -> Self {
        let name = if T::MANTISSA_DIGITS == 53 {
            "values.tsv"
        } else {
            "values_f32.tsv"
        };
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect();
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .unwrap_or_else(|| panic!("{name}: no column line"))
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|l| {
                let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                assert_eq!(f.len(), columns.len(), "{name}: bad row {l:?}");
                f
            })
            .collect();
        Self {
            name: name.to_string(),
            columns,
            rows,
        }
    }

    /// The index of a column.
    pub(crate) fn col(&self, column: &str) -> usize {
        self.columns
            .iter()
            .position(|c| c == column)
            .unwrap_or_else(|| panic!("{}: no column {column}", self.name))
    }
}

/// A number field (`nan`, `inf`, `-inf` and shortest round-trip decimal text).
pub(crate) fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

/// An optional number field (`-` is none).
pub(crate) fn opt(field: &str) -> Option<f64> {
    (field != "-").then(|| num(field))
}

/// The numeric arguments of a row, in the order of the signature: `a1` .. `a5` (each one
/// only when its field is not `-`), rounded to `T` (exact: the f32 file holds f32 values).
pub(crate) fn args<T: Float>(t: &Table, r: &[String]) -> Vec<T> {
    ["a1", "a2", "a3", "a4", "a5"]
        .iter()
        .filter_map(|c| opt(&r[t.col(c)]).map(T::from_f64))
        .collect()
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error (`NoValue` or `InvalidInput`).
    pub(crate) error_rows: usize,
    /// The value rows whose range column names an input outside the validity range.
    pub(crate) flagged_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The steps of the monotonic check.
    pub(crate) mono_steps: usize,
    /// The largest error of route O, in units of `eps * scale` of its row (the bound is `k`).
    pub(crate) worst: f64,
}

/// The column indices of a table.
struct Cols {
    function: usize,
    variant: usize,
    error: usize,
    o: usize,
    scale: usize,
    k: usize,
    range: usize,
    x: usize,
    mono: usize,
    rest: Vec<usize>,
}

impl Cols {
    fn of(t: &Table) -> Self {
        Self {
            function: t.col("function"),
            variant: t.col("variant"),
            error: t.col("error"),
            o: t.col("o"),
            scale: t.col("scale"),
            k: t.col("k"),
            range: t.col("range"),
            x: t.col("x"),
            mono: t.col("mono"),
            rest: ["a2", "a3", "a4", "a5"].iter().map(|c| t.col(c)).collect(),
        }
    }
}

/// The checks of one error row; a failure is pushed to `failures`.
fn check_error_row<T: Float>(
    at: &str,
    error: &str,
    got: &Result<Estimate<T>, Error>,
    failures: &mut Vec<String>,
) {
    let ok = match error.strip_prefix("InvalidInput:") {
        Some(want) => matches!(got, Err(Error::InvalidInput { name, .. }) if *name == want),
        None => matches!(got, Err(Error::NoValue { .. })),
    };
    if !ok {
        failures.push(format!("{at}: expected {error}, got {got:?}"));
    }
}

/// The checks of one value row (routes O and X, the range column); returns the value and its
/// bound.
fn check_value_row<T: Float>(
    at: &str,
    c: &Cols,
    r: &[String],
    est: Estimate<T>,
    report: &mut Report,
    failures: &mut Vec<String>,
) -> (f64, f64) {
    let o = num(&r[c.o]);
    let y = est.value.to_f64();
    let want_range = (r[c.range] != "in").then_some(r[c.range].as_str());
    if want_range.is_some() {
        report.flagged_rows += 1;
    }
    if est.out_of_range != want_range {
        failures.push(format!(
            "{at}: range: got {:?}, expected {want_range:?}",
            est.out_of_range
        ));
    }
    let unit = T::EPSILON.to_f64() * num(&r[c.scale]);
    let bound = num(&r[c.k]) * unit;
    if unit > 0.0 {
        report.worst = report.worst.max((y - o).abs() / unit);
    }
    if (y - o).abs() > bound || y.is_nan() {
        failures.push(format!(
            "{at}: route O: got {y:e}, oracle {o:e}, error {:e}, bound {bound:e}",
            (y - o).abs()
        ));
    }
    if let Some(x) = opt(&r[c.x]) {
        report.x_rows += 1;
        if (y - x).abs() > bound + (x - o).abs() || y.is_nan() {
            failures.push(format!("{at}: route X: got {y:e}, ht {x:e}"));
        }
    }
    (y, bound)
}

/// Replays every row of `function` through `f(variant, args)`.
///
/// - Column `error`: `NoValue` must give `Error::NoValue`; `InvalidInput:<name>` must give
///   `Error::InvalidInput` with that name.
/// - Route O, other rows: `|y - o| <= k * eps * scale` for `y = Estimate::value`.
/// - Column `range`: `in` must give `Estimate::out_of_range == None`; a name must give
///   `Some(name)`.
/// - Route X: `|y - x| <= k * eps * scale + |x - o|` where the row has an `x`.
/// - Route P, column `mono` (`up`): over the rows of one variant and one set of the
///   arguments `a2` .. `a5`, in the order of the file (rising `a1`), no step down larger than
///   `2 * k * eps * scale` (the larger bound of the two rows).
pub(crate) fn replay<T: Float, F: Fn(&str, &[T]) -> Result<Estimate<T>, Error>>(
    function: &str,
    f: F,
) -> Report {
    let t = Table::read::<T>();
    let c = Cols::of(&t);
    let mut report = Report::default();
    let mut failures = Vec::new();
    let mut last: HashMap<Vec<String>, (f64, f64)> = HashMap::new();
    for r in t.rows.iter().filter(|r| r[c.function] == function) {
        report.rows += 1;
        let a = args::<T>(&t, r);
        let at = format!(
            "{} {function} variant={} args={:?}",
            t.name,
            r[c.variant],
            a.iter().map(|v| v.to_f64()).collect::<Vec<_>>()
        );
        let got = f(&r[c.variant], &a);
        if r[c.error] != "-" {
            report.error_rows += 1;
            check_error_row(&at, &r[c.error], &got, &mut failures);
            continue;
        }
        let est = match got {
            Ok(est) => est,
            Err(err) => {
                failures.push(format!("{at}: expected a value, got the error {err:?}"));
                continue;
            }
        };
        let (y, bound) = check_value_row(&at, &c, r, est, &mut report, &mut failures);
        if r[c.mono] == "up" {
            let mut key = vec![r[c.variant].clone()];
            key.extend(c.rest.iter().map(|&i| r[i].clone()));
            if let Some(&(py, pb)) = last.get(&key) {
                report.mono_steps += 1;
                if py - y > 2.0 * bound.max(pb) || y.is_nan() {
                    failures.push(format!("{at}: route P: not rising: {py:e} then {y:e}"));
                }
            }
            last.insert(key, (y, bound));
        }
    }
    assert!(report.rows > 0, "{}: no rows of {function}", t.name);
    assert!(
        report.error_rows + report.flagged_rows <= report.rows
            && report.x_rows + report.mono_steps <= 2 * report.rows
            && report.worst.is_finite(),
        "{}: inconsistent report {report:?}",
        t.name
    );
    assert!(
        failures.is_empty(),
        "{}: {} failed rows:\n{}",
        t.name,
        failures.len(),
        failures.join("\n")
    );
    report
}

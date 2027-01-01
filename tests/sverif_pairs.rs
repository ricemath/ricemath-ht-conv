//! D1.31, D4.32 and D4.31: the `_u`/`_propagate` pairs, the matrix cases of one function of each
//! module, and the bit and order checks of the batch functions.
#![cfg(test)]

use ricemath_ht_conv::uncertain::{Measured, Propagated, Uncertain, UncertainError};
use ricemath_ht_conv::*;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            collect(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// D1.31: every `_u` name in `src/` has a `_propagate` name and the reverse.
#[test]
fn u_and_propagate_names_pair() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let src = root.join("src");
    if !src.is_dir() {
        eprintln!("src/ absent in the unpacked package: check passes with this message");
        return;
    }
    let mut files = Vec::new();
    collect(&src, &mut files);
    let (mut us, mut ps) = (BTreeSet::new(), BTreeSet::new());
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        for line in text.lines() {
            let t = line.trim();
            if t.starts_with("//") {
                continue;
            }
            for word in t.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
                if let Some(b) = word.strip_suffix("_propagate") {
                    if !b.is_empty() && !b.starts_with('$') {
                        ps.insert(b.to_string());
                    }
                } else if let Some(b) = word.strip_suffix("_u") {
                    if !b.is_empty() && !b.starts_with('$') {
                        us.insert(b.to_string());
                    }
                }
            }
        }
    }
    assert!(us.len() >= 30, "too few _u names: {}", us.len());
    let only_u: Vec<_> = us.difference(&ps).collect();
    let only_p: Vec<_> = ps.difference(&us).collect();
    assert!(only_u.is_empty(), "_u without _propagate: {only_u:?}");
    assert!(only_p.is_empty(), "_propagate without _u: {only_p:?}");
}

type U<T> = Result<Uncertain<T>, UncertainError>;
type P<T, const N: usize> = Result<Propagated<T, N>, UncertainError>;

fn matrix_cases<const N: usize>(
    name: &str,
    x: [f64; N],
    sd: [f64; N],
    u: impl Fn(&[Measured<f64>; N]) -> U<f64>,
    p: impl Fn(&[f64; N], &[f64; N], Option<&[[f64; N]; N]>) -> P<f64, N>,
) {
    let m: [Measured<f64>; N] = core::array::from_fn(|i| Measured::new(x[i], sd[i]).unwrap());
    let a = u(&m).unwrap();
    let b = p(&x, &sd, None).unwrap();
    assert_eq!(a.value.to_bits(), b.output.value.to_bits(), "{name}");
    assert_eq!(a.std_dev.to_bits(), b.output.std_dev.to_bits(), "{name}");
    assert!(a.std_dev > 0.0, "{name}: std_dev must be positive");
    let mut id = [[0.0; N]; N];
    for (i, row) in id.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    let c = p(&x, &sd, Some(&id)).unwrap();
    assert_eq!(a.value.to_bits(), c.output.value.to_bits(), "{name}");
    assert!(
        (c.output.std_dev - a.std_dev).abs() <= 1e-12 * a.std_dev,
        "{name}: identity matrix"
    );
    let mut bad = Vec::new();
    let mut diag = id;
    diag[0][0] = 2.0;
    bad.push(diag);
    if N >= 2 {
        let mut asym = id;
        asym[0][1] = 0.5;
        asym[1][0] = 0.25;
        bad.push(asym);
        let mut psd = id;
        psd[0][1] = 2.0;
        psd[1][0] = 2.0;
        bad.push(psd);
    }
    for (k, mat) in bad.iter().enumerate() {
        let r = p(&x, &sd, Some(mat));
        assert!(
            matches!(r, Err(UncertainError::BadCorrelation { .. })),
            "{name}: case {k}"
        );
    }
}

/// D4.32: one function of each module that has uncertain functions.
#[test]
fn matrix_cases_each_module() {
    use ricemath_ht_conv::*;
    matrix_cases(
        "annulus",
        [1e5, 0.7, 2.0],
        [1e3, 0.01, 0.02],
        |m| annulus::concentric_cylinders_conductivity_ratio_u(m[0], m[1], m[2]),
        annulus::concentric_cylinders_conductivity_ratio_propagate,
    );
    matrix_cases(
        "cylinder_sphere",
        [1e4, 0.7],
        [100.0, 0.01],
        |m| cylinder_sphere::churchill_bernstein_cylinder_nusselt_u(m[0], m[1]),
        cylinder_sphere::churchill_bernstein_cylinder_nusselt_propagate,
    );
    matrix_cases(
        "enclosure",
        [1e5, 1.0],
        [1e3, 0.01],
        |m| enclosure::globe_dropkin_horizontal_enclosure_nusselt_u(m[0], m[1]),
        enclosure::globe_dropkin_horizontal_enclosure_nusselt_propagate,
    );
    matrix_cases(
        "fin",
        [1.5, 0.25],
        [0.03125, 0.015_625],
        |m| fin::straight_fin_efficiency_convective_tip_u(m[0], m[1]),
        fin::straight_fin_efficiency_convective_tip_propagate,
    );
    matrix_cases(
        "flat_plate",
        [1e4, 0.7],
        [100.0, 0.01],
        |m| flat_plate::flat_plate_laminar_local_nusselt_u(m[0], m[1]),
        flat_plate::flat_plate_laminar_local_nusselt_propagate,
    );
    matrix_cases(
        "horizontal_plate",
        [1e6],
        [1e4],
        |m| horizontal_plate::horizontal_plate_upper_hot_nusselt_u(m[0]),
        horizontal_plate::horizontal_plate_upper_hot_nusselt_propagate,
    );
    matrix_cases(
        "internal_classic",
        [1e4, 0.7],
        [100.0, 0.01],
        |m| internal_classic::colburn_nusselt_u(m[0], m[1]),
        internal_classic::colburn_nusselt_propagate,
    );
    matrix_cases(
        "internal_laminar",
        [1e3, 0.7, 0.1],
        [10.0, 0.01, 0.001],
        |m| internal_laminar::hausen_nusselt_u(m[0], m[1], m[2]),
        internal_laminar::hausen_nusselt_propagate,
    );
    matrix_cases(
        "internal_turbulent",
        [1e4, 0.7, 0.03],
        [100.0, 0.01, 0.0003],
        |m| internal_turbulent::gnielinski_nusselt_u(m[0], m[1], m[2]),
        internal_turbulent::gnielinski_nusselt_propagate,
    );
    matrix_cases(
        "natural_external",
        [1e7, 0.7],
        [1e5, 0.01],
        |m| natural_external::churchill_chu_vertical_plate_nusselt_u(m[0], m[1]),
        natural_external::churchill_chu_vertical_plate_nusselt_propagate,
    );
    matrix_cases(
        "tube_bank",
        [1e4, 0.7, 0.7, 1.5],
        [100.0, 0.01, 0.01, 0.01],
        |m| tube_bank::zukauskas_tube_bank_nusselt_u(TubeLayout::Aligned, m[0], m[1], m[2], m[3]),
        |v, s, c| tube_bank::zukauskas_tube_bank_nusselt_propagate(TubeLayout::Aligned, v, s, c),
    );
}

fn lanes<T: Float>(len: usize, rev: bool) -> (Vec<T>, Vec<T>, Vec<T>) {
    let c = T::from_f64;
    let mut re: Vec<T> = (0..len)
        .map(|i| c(1.0e3 * (1.0 + 3.0 * f64::from(u32::try_from(i).unwrap()))))
        .collect();
    let mut pr: Vec<T> = (0..len)
        .map(|i| c(0.5 + 0.25 * f64::from(u32::try_from(i).unwrap())))
        .collect();
    let mut fd: Vec<T> = (0..len)
        .map(|i| c(0.01 + 0.0025 * f64::from(u32::try_from(i).unwrap())))
        .collect();
    if rev {
        re.reverse();
        pr.reverse();
        fd.reverse();
    }
    (re, pr, fd)
}

fn bits_eq<T: Float>(a: &Result<Estimate<T>, Error>, b: &Result<Estimate<T>, Error>) -> bool {
    match (a, b) {
        (Ok(x), Ok(y)) => x == y && x.value.to_f64().to_bits() == y.value.to_f64().to_bits(),
        (Err(x), Err(y)) => x == y,
        _ => false,
    }
}

fn batch_bits_and_order<T: Float>() {
    for len in [1_usize, 3, 4, 7, 8, 9] {
        let mut fwd: [Vec<Result<Estimate<T>, Error>>; 3] = Default::default();
        let mut rev: [Vec<Result<Estimate<T>, Error>>; 3] = Default::default();
        for (rev_in, res) in [(false, &mut fwd), (true, &mut rev)] {
            let (re, pr, fd) = lanes::<T>(len, rev_in);
            let unset = Err(Error::NoValue { reason: "unset" });
            let mut out = vec![unset; len];
            flat_plate_laminar_local_nusselt_batch(&re, &pr, &mut out).unwrap();
            for i in 0..len {
                let s = flat_plate_laminar_local_nusselt(re[i], pr[i]);
                assert!(bits_eq(&out[i], &s), "plate {len} {i}");
            }
            res[0] = out.clone();
            richardson_number_batch(&re, &pr, &mut out).unwrap();
            for i in 0..len {
                assert!(
                    bits_eq(&out[i], &natural_external::richardson_number(re[i], pr[i])),
                    "ri {len} {i}"
                );
            }
            res[1] = out.clone();
            petukhov_nusselt_batch(&re, &pr, &fd, &mut out).unwrap();
            for i in 0..len {
                let s = petukhov_nusselt(re[i], pr[i], fd[i]);
                assert!(bits_eq(&out[i], &s), "pet {len} {i}");
            }
            res[2] = out.clone();
        }
        for k in 0..3 {
            for i in 0..len {
                assert!(
                    bits_eq(&fwd[k][i], &rev[k][len - 1 - i]),
                    "reverse {k} {len} {i}"
                );
            }
        }
    }
}

/// D4.31: each lane has the bits of the scalar call; the reversed input gives the reversed output.
#[test]
fn batch_bits_and_reverse_order() {
    batch_bits_and_order::<f64>();
    batch_bits_and_order::<f32>();
}

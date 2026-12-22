//! Replay independently generated scaled modified Bessel values.
#[path = "../src/bessel_mod.rs"]
mod bessel_mod;

#[test]
fn generated_scaled_bessel_values() {
    let mut rows = 0;
    for line in include_str!("data/fin/bessel_mod.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let mut fields = line.split('\t');
        assert_eq!(fields.next(), Some("scaled"));
        let x: f64 = fields.next().unwrap().parse().unwrap();
        let actual = bessel_mod::scaled(x);
        for value in [actual.0, actual.1, actual.2, actual.3] {
            let expected: f64 = fields.next().unwrap().parse().unwrap();
            assert!(
                (value / expected - 1.0).abs() < 2e-12,
                "x={x}: {value} != {expected}"
            );
        }
        rows += 1;
    }
    assert!(rows >= 20);
}

#[test]
fn wronskian_including_large_arguments() {
    for x in [
        1e-8_f64, 0.01, 0.5, 2.0, 10.0, 31.99, 32.0, 32.01, 100.0, 1e6,
    ] {
        let (i0, i1, k0, k1) = bessel_mod::scaled(x);
        assert!(((i0 * k1 + i1 * k0) * x - 1.0).abs() < 2e-12, "{x}");
    }
}

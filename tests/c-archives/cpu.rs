//! Says if this processor has an x86-64 level. Exit 0: yes. Exit 3: v4 is missing. Exit 1: v3 is missing.
//! Exit 2: unknown level. Other targets and the baseline level always pass.

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has_v3() -> bool {
    use std::arch::is_x86_feature_detected as d;
    d!("avx")
        && d!("avx2")
        && d!("bmi1")
        && d!("bmi2")
        && d!("f16c")
        && d!("fma")
        && d!("lzcnt")
        && d!("movbe")
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has_v4() -> bool {
    use std::arch::is_x86_feature_detected as d;
    has_v3() && d!("avx512f") && d!("avx512bw") && d!("avx512cd") && d!("avx512dq") && d!("avx512vl")
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has_v3() -> bool {
    false
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has_v4() -> bool {
    false
}

fn main() {
    let level = std::env::args().nth(1).unwrap_or_default();
    let code = match level.as_str() {
        "baseline" => 0,
        "x86-64-v3" if has_v3() => 0,
        "x86-64-v3" => 1,
        "x86-64-v4" if has_v4() => 0,
        // A runner with v3 and without v4 builds the archive and does not run it.
        "x86-64-v4" if has_v3() => 3,
        "x86-64-v4" => 1,
        _ => 2,
    };
    std::process::exit(code);
}

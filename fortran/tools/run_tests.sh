#!/usr/bin/env bash
# Build the C library, write the replay results, then build and test the Fortran package.
# Run from anywhere: fortran/tools/run_tests.sh  (needs gfortran and fpm on PATH)
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH:$HOME/.local/rlang/bin"
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
cargo build --offline --locked -j 2 --release -p ricemath-ht-conv-capi
mkdir -p target/fortran
cargo run --offline --locked -j 2 --quiet -p ricemath-ht-conv-wasm --example fixture_results \
  > target/fortran/fixture_results.tsv
cd fortran
export RICEMATH_HT_CONV_RESULTS="$root/target/fortran/fixture_results.tsv"
fpm test --compiler gfortran \
  --link-flag "$root/target/release/libricemath_ht_conv_capi.a -ldl -lpthread -lm"

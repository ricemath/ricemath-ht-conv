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
export RICEMATH_HT_CONV_UNCERTAIN_REF="$root/tests/data/uncertain_reference.tsv"
for program in errors replay fin uncertain nusselt; do
  gfortran -std=f2008 -Wall -J "$root/target/fortran" -I "$root/target/fortran" \
    src/ricemath_htconv.f90 test/replay_dispatch.f90 "test/$program.f90" \
    "$root/target/release/libricemath_ht_conv_capi.a" -ldl -lpthread -lm \
    -o "$root/target/fortran/$program"
  "$root/target/fortran/$program" > "$root/target/fortran/$program.log"
  if [ "$program" = nusselt ]; then diff "$root/target/fortran/$program.log" test/nusselt.out; else cat "$root/target/fortran/$program.log"; fi
done

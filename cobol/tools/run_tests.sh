#!/usr/bin/env bash
# Build the C library, write the replay results, then build and run the COBOL tests.
# Run from anywhere: cobol/tools/run_tests.sh  (needs cobc, GnuCOBOL 3 or later)
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
export COB_CC="${COB_CC:-$(command -p -v cc)}"
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
command -v cobc >/dev/null 2>&1 || { echo "cobol: required tool cobc is not installed" >&2; exit 1; }
cobc --version | head -n 1 | grep -Eq '\) ([3-9]|[1-9][0-9])\.' \
  || { echo "cobol: cobc must be GnuCOBOL 3 or later" >&2; exit 1; }
python3 -I cobol/tools/gen_binding.py --check
cargo build --offline --locked -j 2 --release -p ricemath-ht-conv-capi
mkdir -p target/cobol
cargo run --offline --locked -j 2 --quiet -p ricemath-ht-conv-wasm --example fixture_results \
  > target/cobol/fixture_results.tsv
lib="$root/target/release/libricemath_ht_conv_capi.a"
for program in replay errors fin; do
  cobc -x -free -fstatic-call -fno-gen-c-decl-static-call -A "-include $root/cobol/copy/htconv_abi.h" -I cobol/copy -o "target/cobol/$program" "cobol/test/$program.cob" \
    "$lib" -ldl -lpthread -lm
done
cobc -x -free -fstatic-call -fno-gen-c-decl-static-call -A "-include $root/cobol/copy/htconv_abi.h" -I cobol/copy -o target/cobol/nusselt cobol/examples/nusselt.cob \
  "$lib" -ldl -lpthread -lm
cobc -x -free -fstatic-call -fno-gen-c-decl-static-call -A "-include $root/cobol/copy/htconv_abi.h -include $root/cobol/copy/htconv_u_abi.h" -I cobol/copy -o target/cobol/uncertain cobol/examples/uncertain.cob \
  "$lib" -ldl -lpthread -lm
RICEMATH_HT_CONV_RESULTS="$root/target/cobol/fixture_results.tsv" target/cobol/replay
target/cobol/errors
target/cobol/fin
target/cobol/nusselt | diff - cobol/examples/nusselt.out
target/cobol/uncertain | diff - cobol/examples/uncertain.out
echo "cobol tests ok"

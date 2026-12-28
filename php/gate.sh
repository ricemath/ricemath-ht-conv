#!/usr/bin/env bash
# Gate of the PHP package: generated files, build of the C library, tests and the example.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || {
  echo "PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')" >&2
  exit 1
}
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || {
  echo "the PHP extension ffi is not loaded" >&2
  exit 1
}

python3 -I tools/gen_php.py --check

cargo build --release --offline --locked -p ricemath-ht-conv-capi
lib="$PWD/target/release/libricemath_ht_conv_capi.so"
[ -f "$lib" ] || { echo "the C library was not built: $lib" >&2; exit 1; }
mkdir -p target/php

# The replay data is in tests/data/ and tests/fixtures/ (the files that the Java step reads).
# No command of the Java step writes data, so there is nothing to write into target/php/.

while IFS= read -r file; do
  php -l "$file" >/dev/null
done < <(find php -name '*.php' -not -path 'php/vendor/*' | sort)

for test in coverage replay errors loader page; do
  echo "php test: $test"
  RICEMATH_HT_CONV_LIB="$lib" php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=1 \
    "php/tests/$test.php" 2>&1 | tee "target/php/$test.out"
  if [ "${PIPESTATUS[0]}" -ne 0 ]; then
    echo "PHP test failed: $test" >&2
    exit 1
  fi
  if grep -Eq 'Deprecated|Warning|Notice|Fatal error' "target/php/$test.out"; then
    echo "PHP printed a message in the test $test" >&2
    exit 1
  fi
done
echo "PHP: gate passed"

#!/usr/bin/env bash
# Kotlin package gate: generator check, build, tests and the example of the page.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }

fail() { echo "Kotlin gate: $*" >&2; exit 1; }

command -v javac >/dev/null 2>&1 || fail "javac is not installed"
command -v java >/dev/null 2>&1 || fail "java is not installed"
kotlin_home="$(dirname "$(dirname "$(readlink -f "$(command -v kotlinc)")")")"
stdlib="$kotlin_home/lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || fail "kotlin-stdlib.jar is not in $kotlin_home/lib"

echo "Kotlin: generated files are current"
python3 -I tools/gen_kotlin.py --check

echo "Kotlin: build the C library"
cargo build --release --offline --locked -p ricemath-ht-conv-capi
lib="$PWD/target/release/libricemath_ht_conv_capi.so"
[ -f "$lib" ] || fail "$lib was not built"

# The replay data is the committed data of the Java step: tests/fixtures and tests/data.
out=target/kotlin
rm -rf "$out"
mkdir -p "$out/java" "$out/classes" "$out/example"

echo "Kotlin: compile the Java sources and the Kotlin sources"
javac --release 22 -d "$out/java" java/src/main/java/com/ricemath/htconv/*.java
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/classes" \
  kotlin/src/main/kotlin/com/ricemath/htconv/kotlin/*.kt kotlin/src/test/kotlin/*.kt

cp_run="$out/java:$out/classes:$stdlib"
run_java() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.ht-conv.lib="$lib" "$@"
}

for name in coverage replay errors page; do
  echo "Kotlin: test $name"
  run_java -cp "$cp_run" TestMainKt "$name"
done

echo "Kotlin: the example of the page"
python3 -I - "$out/example" <<'PY'
import pathlib
import re
import sys

page = pathlib.Path("kotlin/README.md").read_text(encoding="utf-8")
code = re.search(r"```kotlin\n(.*?)\n```", page, re.DOTALL)
output = re.search(r"Output:\n\n```text\n(.*?)\n```", page, re.DOTALL)
if not code or not output:
    sys.exit("the page has no complete example with its output")
target = pathlib.Path(sys.argv[1])
(target / "Example.kt").write_text(code[1] + "\n", encoding="utf-8")
(target / "expected.txt").write_text(output[1].strip() + "\n", encoding="utf-8")
PY
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/classes" -d "$out/example" "$out/example/Example.kt"
run_java -cp "$cp_run:$out/example" ExampleKt > "$out/example/actual.txt"
diff -u "$out/example/expected.txt" "$out/example/actual.txt" || fail "the output of the page example differs"
echo "Kotlin gate: PASS"

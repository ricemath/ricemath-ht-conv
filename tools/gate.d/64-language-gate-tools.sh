#!/usr/bin/env bash
set -euo pipefail

bin="$PWD/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done

red=0
for spec in "kotlin kotlinc" "php php" "swift swift" "vb dotnet"; do
  read -r folder tool <<<"$spec"
  output="$PWD/target/language-gate-tools/$folder.out"
  status=0
  PATH="$bin" bash "$PWD/$folder/gate.sh" >"$output" 2>&1 || status=$?
  if [ "$status" -ne 1 ] || ! grep -Fxq "MISSING TOOL: $tool" "$output"; then
    echo "language gate missing-tool check failed: $folder (status $status)" >&2
    cat "$output" >&2
    red=1
  fi
done

if grep -nE 'S[K]IPPED' kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh; then
  echo "language gate still has a skipped-tool check" >&2
  red=1
fi
[ "$red" -eq 0 ] || exit 1
echo "Language gate missing-tool checks: PASS"

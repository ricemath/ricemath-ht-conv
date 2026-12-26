import assert from "node:assert/strict";
import * as fs from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import test from "node:test";
const repo = resolve(import.meta.dirname, "../..");
const home = "${HOME:-}"; // shell text, not a JS template
const block = String.raw`export RICEMATH_ADA_BUILD="$PWD/target/ada"
if [ -d "${home}/.local/opt/gnatcheck/gate-bin" ]; then PATH="${home}/.local/opt/gnatcheck/gate-bin:$PATH"; export PATH; fi
ada_step() {
  local tool="$1"
  shift
  if command -v gprbuild >/dev/null 2>&1 && command -v "$tool" >/dev/null 2>&1; then
    nice -n 10 "$tool" "$@"
  else
    printf 'SKIPPED: %s\n' "$tool"
  fi
}
step "Ada: build with warnings as errors"
ada_step gprbuild -j2 -p -Pada/ricemath_ht_conv.gpr
step "Ada: gnatformat --check"
ada_step gnatformat --check ada/src/*.ads ada/src/*.adb ada/tests/*.adb
step "Ada: gnatcheck"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatcheck >/dev/null 2>&1; then
mkdir -p "$RICEMATH_ADA_BUILD"
gc_rc=0
ada_step gnatcheck -Pada/ricemath_ht_conv.gpr -U -o "$RICEMATH_ADA_BUILD/gnatcheck.out" \
  -rules -from="$PWD/ada/gnatcheck.rules" >"$RICEMATH_ADA_BUILD/gnatcheck.msg" 2>&1 || gc_rc=$?
if [ "$gc_rc" -ne 0 ]; then
  if grep -E '^[^ ]+:[0-9]+:[0-9]+: ' "$RICEMATH_ADA_BUILD/gnatcheck.out" 2>/dev/null; then :
  else cat "$RICEMATH_ADA_BUILD/gnatcheck.msg"; fi
  exit "$gc_rc"
fi
cat "$RICEMATH_ADA_BUILD/gnatcheck.msg"
else
  printf 'SKIPPED: gnatcheck\n'
fi
step "Ada: gnatprove level 2 silver on SPARK units"
ada_step gnatprove -Pada/ricemath_ht_conv.gpr -j2 --level=2 --mode=silver \
  --warnings=error --checks-as-errors=on -u ricemath_ht_conv.adb
step "Ada: AUnit tests for Float and Long_Float"
if command -v gprbuild >/dev/null 2>&1 && command -v gprls >/dev/null 2>&1 &&
  gprls -aP/usr/share/gpr -Paunit -s >/dev/null 2>&1; then
  nice -n 10 gprbuild -j2 -p -aP/usr/share/gpr -Pada/tests/tests.gpr
  nice -n 10 "$RICEMATH_ADA_BUILD/bin/run_tests"
else
  printf 'SKIPPED: AUnit\n'
fi
`;
const tools = ["gprbuild", "gnatformat", "gnatcheck", "gnatprove", "gprls"];
function execute(cwd, env, limit = 55000) {
  return spawnSync("/bin/bash", ["-c", `set -euo pipefail\nstep() { :; }\n${block}${process.argv.includes("--run") ? "" : "\nprintf 'GATE GREEN\\n'"}`],
    { cwd, env, encoding: "utf8", timeout: limit });
}
if (process.argv.includes("--run")) {
  const result = execute(repo, process.env, 540000);
  process.stdout.write(result.stdout);
  process.stderr.write(result.stderr);
  process.exit(result.status ?? 1);
}
function realUtil(name) {
  return spawnSync("/bin/sh", ["-c", `command -v ${name}`], { encoding: "utf8" }).stdout.trim();
}
function run(missing, failing) {
  const root = fs.mkdtempSync(join(tmpdir(), "htconv-ada-"));
  const bin = join(root, "bin");
  fs.mkdirSync(bin);
  for (const util of ["mkdir", "grep", "cat"]) fs.symlinkSync(realUtil(util), join(bin, util));
  for (const tool of [...tools, "nice"]) {
    if (tool === missing) continue;
    const body = tool === "nice" ? 'shift 2; exec "$@"' : tool === failing ? "exit 17" : "exit 0";
    const file = join(bin, tool);
    fs.writeFileSync(file, `#!/bin/bash\n${body}\n`, { mode: 0o755 });
  }
  fs.mkdirSync(join(root, "target/ada/bin"), { recursive: true });
  const runner = join(root, "target/ada/bin/run_tests");
  fs.writeFileSync(runner, "#!/bin/bash\nexit 0\n", { mode: 0o755 });
  return execute(root, { PATH: bin });
}
test("without gprbuild every Ada step skips and the gate continues green", () => {
  const result = run("gprbuild", "gnatformat");
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(result.stdout.trim().split("\n"),
    [...tools.slice(0, 4), "AUnit"].map((tool) => `SKIPPED: ${tool}`).concat("GATE GREEN"));
});
for (const [tool, fails] of [...tools.slice(1).map((t) => [t, false]), ...tools.slice(0, 4).map((t) => [t, true])]) {
  test(`${tool} ${fails ? "failure stops" : "absence skips"} the step`, () => {
    const result = fails ? run(undefined, tool) : run(tool);
    assert.equal(result.status, fails ? 17 : 0, result.stderr);
    if (fails) assert.doesNotMatch(result.stdout, /GATE GREEN/);
    else assert.ok(result.stdout.includes(`SKIPPED: ${tool === "gprls" ? "AUnit" : tool}\n`));
  });
}
test("gnatcheck exit 1 with a report file stops the step and prints the finding", () => {
  const root = fs.mkdtempSync(join(tmpdir(), "htconv-ada-"));
  const bin = join(root, "bin");
  fs.mkdirSync(bin);
  for (const util of ["mkdir", "grep", "cat"]) fs.symlinkSync(realUtil(util), join(bin, util));
  for (const tool of [...tools, "nice"]) {
    const body = tool === "nice" ? 'shift 2; exec "$@"'
      : tool === "gnatcheck" ? 'echo "a.adb:3:4: avoid goto statement" > "$RICEMATH_ADA_BUILD/gnatcheck.out"; exit 1' : "exit 0";
    fs.writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
  }
  const result = execute(root, { PATH: bin });
  assert.equal(result.status, 1, result.stderr);
  assert.ok(result.stdout.includes("a.adb:3:4: avoid goto statement\n"));
  assert.doesNotMatch(result.stdout, /GATE GREEN/);
});
function snapshot(dir) {
  return fs.readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    return entry.isDirectory() ? snapshot(path) : [[path, fs.readFileSync(path, "utf8")]];
  });
}
test("the Ada build leaves the source tree unchanged", () => {
  const before = snapshot(join(repo, "ada"));
  const result = execute(repo, process.env, 540000);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.deepEqual(snapshot(join(repo, "ada")), before);
});

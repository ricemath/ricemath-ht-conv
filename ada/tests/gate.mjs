import assert from "node:assert/strict";
import * as fs from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import test from "node:test";
const repo = resolve(import.meta.dirname, "../..");
const block = "export RICEMATH_ADA_BUILD=\"$PWD/target/ada\"\nada_step() {\n  local tool=\"$1\"\n  shift\n  if command -v gprbuild >/dev/null 2>&1 && command -v \"$tool\" >/dev/null 2>&1; then\n    nice -n 10 \"$tool\" \"$@\"\n  else\n    printf 'SKIPPED: %s\\n' \"$tool\"\n  fi\n}\nstep \"Ada: build with warnings as errors\"\nada_step gprbuild -j2 -p -Pada/ricemath_ht_conv.gpr\nstep \"Ada: gnatformat --check\"\nada_step gnatformat --check ada/src/*.ads ada/src/*.adb ada/tests/*.ads ada/tests/*.adb\nstep \"Ada: gnatcheck\"\nada_step gnatcheck -Pada/ricemath_ht_conv.gpr -U -rules -from=ada/gnatcheck.rules\nstep \"Ada: gnatprove level 2 silver on SPARK units\"\nada_step gnatprove -Pada/ricemath_ht_conv.gpr -j2 --level=2 --mode=silver \\\n  --warnings=error --checks-as-errors=on -u ricemath_ht_conv.adb\nstep \"Ada: AUnit tests for Float and Long_Float\"\nif command -v gprbuild >/dev/null 2>&1 && command -v gprls >/dev/null 2>&1 &&\n  gprls -aP/usr/share/gpr -Paunit -s >/dev/null 2>&1; then\n  nice -n 10 gprbuild -j2 -p -aP/usr/share/gpr -Pada/tests/tests.gpr\n  nice -n 10 \"$RICEMATH_ADA_BUILD/bin/run_tests\"\nelse\n  printf 'SKIPPED: AUnit\\n'\nfi\n";
const tools = ["gprbuild", "gnatformat", "gnatcheck", "gnatprove", "gprls"];
function execute(cwd, env) {
  return spawnSync("/bin/bash", ["-c", `set -euo pipefail\nstep() { :; }\n${block}${process.argv.includes("--run") ? "" : "\nprintf 'GATE GREEN\\n'"}`],
    { cwd, env, encoding: "utf8", timeout: 55000 });
}
if (process.argv.includes("--run")) {
  const result = execute(repo, process.env);
  process.stdout.write(result.stdout);
  process.stderr.write(result.stderr);
  process.exit(result.status ?? 1);
}
function run(missing, failing) {
  const root = fs.mkdtempSync(join(tmpdir(), "htconv-ada-"));
  const bin = join(root, "bin");
  fs.mkdirSync(bin);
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
function snapshot(dir) {
  return fs.readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    return entry.isDirectory() ? snapshot(path) : [[path, fs.readFileSync(path, "utf8")]];
  });
}
test("the Ada build leaves the source tree unchanged", () => {
  const before = snapshot(join(repo, "ada"));
  const result = execute(repo, process.env);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.deepEqual(snapshot(join(repo, "ada")), before);
});

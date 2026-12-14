import assert from "node:assert/strict";
import * as fs from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import test from "node:test";
const repo = resolve(import.meta.dirname, "../..");
const gate = fs.readFileSync(join(repo, "tools/gate.sh"), "utf8");
const start = gate.indexOf('step "Ada: build with warnings as errors"');
const end = gate.indexOf('step "Python: package name prefix', start);
assert.ok(start > 0 && end > start);
const block = gate.slice(start, end);
const tools = ["gprbuild", "gnatformat", "gnatcheck", "gnatprove", "gprls"];
function execute(cwd, env) {
  return spawnSync("/bin/bash", ["-c", `set -euo pipefail\nstep() { :; }\n${block}\nprintf 'GATE GREEN\\n'`],
    { cwd, env, encoding: "utf8", timeout: 55000 });
}
function run(missing, failing) {
  const root = fs.mkdtempSync(join(tmpdir(), "htconv-ada-"));
  const bin = join(root, "bin");
  fs.mkdirSync(bin);
  for (const tool of [...tools, "nice"]) {
    if (tool === missing) continue;
    const body = tool === "nice" ? 'shift 2; exec "$@"' : tool === failing ? "exit 17" : "exit 0";
    const file = join(bin, tool);
    fs.writeFileSync(file, `#!/bin/bash\n${body}\n`);
    fs.chmodSync(file, 0o755);
  }
  fs.mkdirSync(join(root, "target/ada/bin"), { recursive: true });
  const runner = join(root, "target/ada/bin/run_tests");
  fs.writeFileSync(runner, "#!/bin/bash\nexit 0\n");
  fs.chmodSync(runner, 0o755);
  return execute(root, { PATH: bin });
}
test("without gprbuild every Ada step skips and the gate continues green", () => {
  const result = run("gprbuild", "gnatformat");
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(result.stdout.trim().split("\n"),
    [...tools.slice(0, 4), "AUnit"].map((tool) => `SKIPPED: ${tool}`).concat("GATE GREEN"));
});
for (const tool of tools.slice(1)) {
  test(`missing optional tool ${tool} skips its step`, () => {
    const result = run(tool);
    assert.equal(result.status, 0, result.stderr);
    assert.ok(result.stdout.includes(`SKIPPED: ${tool === "gprls" ? "AUnit" : tool}\n`));
  });
}
for (const tool of tools.slice(0, 4)) {
  test(`${tool} failure stops the gate`, () => {
    const result = run(undefined, tool);
    assert.equal(result.status, 17, result.stderr);
    assert.doesNotMatch(result.stdout, /GATE GREEN/);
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

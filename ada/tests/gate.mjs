import assert from "node:assert/strict";
import {
  mkdtempSync,
  mkdirSync,
  readFileSync,
  writeFileSync,
  chmodSync,
  readdirSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import test from "node:test";

const repo = resolve(import.meta.dirname, "../..");
const gate = readFileSync(join(repo, "tools/gate.sh"), "utf8");
const start = gate.indexOf('step "Ada: build with warnings as errors"');
const end = gate.indexOf('step "Python: package name prefix', start);
assert.ok(start > 0 && end > start);
const block = gate.slice(start, end);
const tools = ["gprbuild", "gnatformat", "gnatcheck", "gnatprove", "gprls"];

function run({ missing = [], failing } = {}) {
  const root = mkdtempSync(join(tmpdir(), "htconv-ada-"));
  const bin = join(root, "bin");
  mkdirSync(bin);
  for (const tool of [...tools, "nice"]) {
    if (missing.includes(tool)) continue;
    const body =
      tool === "nice"
        ? 'shift 2; exec "$@"'
        : tool === failing
          ? "exit 17"
          : "exit 0";
    const file = join(bin, tool);
    writeFileSync(file, `#!/bin/bash\n${body}\n`);
    chmodSync(file, 0o755);
  }
  // A stub executable supplies the AUnit result without creating build state.
  mkdirSync(join(root, "target/ada/bin"), { recursive: true });
  const runner = join(root, "target/ada/bin/run_tests");
  writeFileSync(runner, "#!/bin/bash\nexit 0\n");
  chmodSync(runner, 0o755);
  return spawnSync(
    "/bin/bash",
    [
      "-c",
      `set -euo pipefail\nstep() { :; }\n${block}\nprintf 'GATE GREEN\\n'`,
    ],
    {
      cwd: root,
      env: { PATH: bin },
      encoding: "utf8",
      timeout: 5000,
    },
  );
}

test("without gprbuild every Ada step skips and the gate continues green", () => {
  const result = run({ missing: ["gprbuild"], failing: "gnatformat" });
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(result.stdout.trim().split("\n"), [
    "SKIPPED: gprbuild",
    "SKIPPED: gnatformat",
    "SKIPPED: gnatcheck",
    "SKIPPED: gnatprove",
    "SKIPPED: AUnit",
    "GATE GREEN",
  ]);
});

for (const tool of tools.slice(1)) {
  test(`missing optional tool ${tool} skips its step`, () => {
    const result = run({ missing: [tool] });
    assert.equal(result.status, 0, result.stderr);
    assert.match(
      result.stdout,
      new RegExp(`SKIPPED: ${tool === "gprls" ? "AUnit" : tool}\\n`),
    );
  });
}
for (const tool of tools.slice(0, 4)) {
  test(`${tool} failure stops the gate`, () => {
    const result = run({ failing: tool });
    assert.equal(result.status, 17, result.stderr);
    assert.doesNotMatch(result.stdout, /GATE GREEN/);
  });
}

test("the Ada build leaves the source tree unchanged", () => {
  function snapshot(dir) {
    return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
      const path = join(dir, entry.name);
      return entry.isDirectory()
        ? snapshot(path)
        : [[path, readFileSync(path, "utf8")]];
    });
  }
  const before = snapshot(join(repo, "ada"));
  const result = spawnSync(
    "/bin/bash",
    ["-c", `set -euo pipefail\nstep() { :; }\n${block}`],
    {
      cwd: repo,
      env: process.env,
      encoding: "utf8",
      timeout: 55000,
    },
  );
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.deepEqual(snapshot(join(repo, "ada")), before);
});

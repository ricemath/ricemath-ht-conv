import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cp, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { customFunctions } from "../src/register.ts";

const repo = fileURLToPath(new URL("../../", import.meta.url));
const script = fileURLToPath(new URL("../tools/addin.mjs", import.meta.url));
function run(cwd: string, args: readonly string[]): { status: number | null; output: string } {
  const result = spawnSync(process.execPath, [script, ...args], { cwd, encoding: "utf8" });
  return { status: result.status, output: `${result.stdout}${result.stderr}` };
}
await test("functions.json matches JSDoc, lists 54 functions and exactly the registration map", async (): Promise<void> => {
  const result = run(repo, ["functions-json", "--check"]);
  assert.equal(result.status, 0, result.output);
  const metadata = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  assert.equal(metadata.functions.length, 54);
  assert.deepEqual(
    Object.keys(customFunctions).sort(),
    metadata.functions.map((f): string => f.id).sort(),
  );
  assert.equal(run(repo, ["check-manifest"]).status, 0);
});

const cases = [
  [
    "changed @param",
    "src/functions.ts",
    "@param longitudinal_pitch Dimensionless",
    "@param longitudinal_pitch Changed",
    ["functions-json", "--check"],
    /TUBE_BANK_MAX_VELOCITY_RATIO/,
  ],
  [
    "missing description",
    "src/functions.ts",
    "Lyon liquid-metal tube Nusselt number.",
    "",
    ["functions-json"],
    /LYON_NUSSELT: missing description/,
  ],
  [
    "empty @param",
    "src/functions.ts",
    "@param re Dimensionless Reynolds number on the diameter, finite and > 0; re*pr >= 0.2.",
    "@param re",
    ["functions-json"],
    /CHURCHILL_BERNSTEIN_CYLINDER_NUSSELT.*no text/,
  ],
  [
    "wrong namespace",
    "manifest.xml",
    'DefaultValue="HTCONV"',
    'DefaultValue="OTHER"',
    ["check-manifest"],
    /namespace/,
  ],
  [
    "missing resource",
    "manifest.xml",
    "excel/generated/functions.json",
    "excel/missing.js",
    ["check-manifest"],
    /excel\/missing.js/,
  ],
  [
    "missing build resource",
    "manifest.xml",
    "excel/generated/functions.json",
    "excel/missing.js",
    ["build", "dist"],
    /excel\/missing.js/,
  ],
  [
    "malformed XML",
    "manifest.xml",
    "</Resources>",
    "</Other>",
    ["check-manifest"],
    /not well formed/,
  ],
] as const;
for (const [name, file, before, after, args, pattern] of cases) {
  await test(name, async (): Promise<void> => {
    const dir = await mkdtemp(join(tmpdir(), "htconv-addin-"));
    try {
      await mkdir(join(dir, "excel"));
      for (const entry of ["src", "generated", "manifest.xml", "package.json"]) {
        await cp(join(repo, "excel", entry), join(dir, "excel", entry), { recursive: true });
      }
      const path = join(dir, "excel", file);
      const source = await readFile(path, "utf8");
      const changed = source.replace(before, after);
      assert.ok(changed !== source, "test mutation must match");
      await writeFile(path, changed);
      const result = run(dir, args);
      assert.notEqual(result.status, 0, result.output);
      assert.match(result.output, pattern);
    } finally {
      await rm(dir, { recursive: true, force: true });
    }
  });
}

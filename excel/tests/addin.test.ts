import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cp, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { customFunctions } from "../src/register.ts";

const repo = fileURLToPath(new URL("../../", import.meta.url));
const script = fileURLToPath(new URL("../tools/addin.mjs", import.meta.url));
const files = [
  "src/engine.ts",
  "src/functions.ts",
  "src/register.ts",
  "src/functions.html",
  "generated/functions.json",
  "manifest.xml",
  "package.json",
];

function run(cwd: string, args: readonly string[]): { status: number | null; output: string } {
  const result = spawnSync(process.execPath, [script, ...args], { cwd, encoding: "utf8" });
  return { status: result.status, output: `${result.stdout}${result.stderr}` };
}

async function withCopy(
  edit: (dir: string) => Promise<void>,
  args: readonly string[],
  pattern: RegExp,
): Promise<void> {
  const dir = await mkdtemp(join(tmpdir(), "htconv-addin-"));
  await Promise.all(
    files.map(async (file: string): Promise<void> => {
      await mkdir(join(dir, "excel", dirname(file)), { recursive: true });
      await cp(join(repo, "excel", file), join(dir, "excel", file));
    }),
  );
  try {
    await edit(dir);
    const result = run(dir, args);
    assert.notEqual(result.status, 0, result.output);
    assert.match(result.output, pattern);
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
}

await test("functions.json matches the JSDoc and lists 54 functions", async (): Promise<void> => {
  const result = run(repo, ["functions-json", "--check"]);
  assert.equal(result.status, 0, result.output);
  const metadata = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  assert.equal(metadata.functions.length, 54);
  assert.deepEqual(
    Object.keys(customFunctions).sort(),
    metadata.functions.map((item: { id: string }): string => item.id).sort(),
  );
});

await test("a changed @param makes --check fail and names the function", (): Promise<void> =>
  withCopy(
    async (dir: string): Promise<void> => {
      const path = join(dir, "excel/src/functions.ts");
      const source = await readFile(path, "utf8");
      const needle =
        "@param longitudinal_pitch Dimensionless longitudinal pitch/diameter; finite > 0; staggered diagonal/D > 1.";
      const changed = source.replace(needle, "@param longitudinal_pitch Changed pitch text.");
      assert.notEqual(changed, source);
      await writeFile(path, changed);
    },
    ["functions-json", "--check"],
    /TUBE_BANK_MAX_VELOCITY_RATIO/,
  ),
);

await test("a wrong namespace fails check-manifest", (): Promise<void> =>
  withCopy(
    async (dir: string): Promise<void> => {
      const path = join(dir, "excel/manifest.xml");
      const source = await readFile(path, "utf8");
      const changed = source.replace('DefaultValue="HTCONV"', 'DefaultValue="OTHER"');
      assert.notEqual(changed, source);
      await writeFile(path, changed);
    },
    ["check-manifest"],
    /namespace/,
  ),
);

await test("a missing resource fails check-manifest", (): Promise<void> =>
  withCopy(
    async (dir: string): Promise<void> => {
      const path = join(dir, "excel/manifest.xml");
      const source = await readFile(path, "utf8");
      const extra =
        '<bt:Url id="Missing.Url" DefaultValue="https://localhost:3000/excel/missing-resource.js"/>';
      const changed = source.replace("</bt:Urls>", `${extra}</bt:Urls>`);
      assert.notEqual(changed, source);
      await writeFile(path, changed);
    },
    ["check-manifest"],
    /excel\/missing-resource\.js/,
  ),
);

await test("a custom function block without a description names the function", (): Promise<void> =>
  withCopy(
    async (dir: string): Promise<void> => {
      const path = join(dir, "excel/src/functions.ts");
      const source = await readFile(path, "utf8");
      const changed = source.replace(
        "/** Lyon liquid-metal tube Nusselt number.\n * @customfunction LYON_NUSSELT",
        "/**\n * @customfunction LYON_NUSSELT",
      );
      assert.notEqual(changed, source);
      await writeFile(path, changed);
    },
    ["functions-json", "--check"],
    /LYON_NUSSELT/,
  ),
);

await test("a @param without text names the function", (): Promise<void> =>
  withCopy(
    async (dir: string): Promise<void> => {
      const path = join(dir, "excel/src/functions.ts");
      const source = await readFile(path, "utf8");
      const changed = source.replace(
        "@param pe Dimensionless bulk Peclet number; finite >= 0; 100 to 1e4.\n * @returns Dimensionless Nusselt number. */\nexport function lyon_nusselt",
        "@param pe\n * @returns Dimensionless Nusselt number. */\nexport function lyon_nusselt",
      );
      assert.notEqual(changed, source);
      await writeFile(path, changed);
    },
    ["functions-json"],
    /LYON_NUSSELT/,
  ),
);

await test("build fails when a manifest resource is not a build output", (): Promise<void> =>
  withCopy(
    async (dir: string): Promise<void> => {
      const path = join(dir, "excel/manifest.xml");
      const source = await readFile(path, "utf8");
      const changed = source.replace(
        "https://localhost:3000/excel/generated/functions.json",
        "https://localhost:3000/excel/not-written.js",
      );
      assert.notEqual(changed, source);
      await writeFile(path, changed);
    },
    ["build", "dist"],
    /excel\/not-written\.js/,
  ),
);

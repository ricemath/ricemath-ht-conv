import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { HtconvError, KIND, load } from "../../wasm/js/htconv.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

await test("engine requires initialization", (): void => {
  assert.throws((): unknown => engine(), /initialized/);
});

const source = process.env.RICEMATH_HT_CONV_WASM;
assert.ok(source, "RICEMATH_HT_CONV_WASM must name the wasm module");
const wrapper = await load(await readFile(source));
setEngine(wrapper);

await test("custom functions return the exact f64 wrapper value", (): void => {
  for (const ra of [1, 1e5, 1e12]) {
    assert.equal(
      functions.concentric_cylinders_conductivity_ratio(ra, 0.7, 2),
      wrapper.f64.concentricCylindersConductivityRatio(ra, 0.7, 2).value,
    );
    assert.equal(
      functions.concentric_spheres_conductivity_ratio(ra, 0.7, 2),
      wrapper.f64.concentricSpheresConductivityRatio(ra, 0.7, 2).value,
    );
  }
  for (const re of [1, 40, 1000, 2e5, 1e7]) {
    assert.equal(
      functions.churchill_bernstein_cylinder_nusselt(re, 0.7),
      wrapper.f64.churchillBernsteinCylinderNusselt(re, 0.7).value,
    );
    assert.equal(
      functions.zukauskas_cylinder_nusselt(re, 0.7, 0.8),
      wrapper.f64.zukauskasCylinderNusselt(re, 0.7, 0.8).value,
    );
  }
});

await test("invalid inputs map to NUM and name the input", (): void => {
  for (const invalid of [-1, 0, NaN, Infinity]) {
    assert.throws(
      (): number => functions.churchill_bernstein_cylinder_nusselt(invalid, 0.7),
      /#NUM!.*re/,
    );
  }
  assert.throws(
    (): number => functions.concentric_cylinders_conductivity_ratio(0, 0.7, 2),
    /#NUM!/,
  );
  assert.throws(
    (): number => functions.concentric_spheres_conductivity_ratio(1e5, 0.7, 1),
    /#NUM!.*diameter_ratio/,
  );
});

await test("error kinds use the configured Excel factory; other errors pass through", (): void => {
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
  for (const [kind, code] of [
    [KIND.NO_VALUE, "#NUM!"],
    [KIND.OUT_OF_RANGE, "#VALUE!"],
    [KIND.BAD_CALL, "#VALUE!"],
  ] as const) {
    assert.throws(
      (): never =>
        call((): never => {
          throw new HtconvError(kind, "test error", "pr", "test reason");
        }),
      new RegExp(`${code}.*pr.*test reason`),
    );
  }
  const original = new Error("unrelated");
  assert.throws(
    (): never =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
  assert.equal(
    call((): number => 42),
    42,
  );
});

const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const excelGate = `${gate.slice(
  gate.indexOf('JS_TOOLS="${RICEMATH_JS_TOOLS'),
  gate.indexOf("XLL_CC=x86_64-w64-mingw32-gcc"),
)}\nprintf '\\nGATE GREEN\\n'\n`;

await test("Excel gate skips unavailable tools and does not change package files", async (): Promise<void> => {
  const files = [
    "package.json",
    "tsconfig.json",
    "eslint.config.mjs",
    "src/engine.ts",
    "src/functions.ts",
    "tests/dispatch.test.ts",
  ];
  const before = await Promise.all(
    files.map((file: string): Promise<string> =>
      readFile(new URL(`../${file}`, import.meta.url), "utf8"),
    ),
  );
  const result = spawnSync(
    "bash",
    [
      "-c",
      `
  set -euo pipefail
  step() { :; }
  command() {
    case "$*" in
      "-v node"|"-v tsc"|"-v eslint"|"-v prettier") return 1 ;;
      *) builtin command "$@" ;;
    esac
  }
  have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }
  ${excelGate}`,
    ],
    { encoding: "utf8", env: { ...process.env, RICEMATH_JS_TOOLS: "/unavailable-js-tools" } },
  );
  assert.equal(result.status, 0, result.stderr);
  for (const tool of ["tsc", "typescript-eslint", "prettier", "node"]) {
    assert.match(result.stdout, new RegExp(`SKIPPED: ${tool}`));
  }
  assert.ok(result.stdout.trimEnd().endsWith("GATE GREEN"));
  const after = await Promise.all(
    files.map((file: string): Promise<string> =>
      readFile(new URL(`../${file}`, import.meta.url), "utf8"),
    ),
  );
  assert.deepEqual(after, before);
});

await test("gate rejects lint exceptions without a named rule and reason", (): void => {
  const validator = gate.split("<<'EXCEL_LINT'\n")[1]?.split("\nEXCEL_LINT")[0];
  assert.ok(validator);
  for (const comment of [
    "// eslint-disable",
    "const n = 1; // eslint-disable",
    "/* eslint-disable */",
    "// eslint-disable-next-line -- reason",
    "// eslint-disable-next-line no-console",
    "// eslint-disable-next-line no-console -- ",
  ]) {
    const script: string = validator.replace(
      "bad = False",
      `pathlib.Path.read_text = lambda self: ${JSON.stringify(comment)}\nbad = False`,
    );
    const result = spawnSync("python3", ["-I", "-"], { input: script, encoding: "utf8" });
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stdout, /excel\/.*:1: lint exception requires a named rule and -- reason/);
  }
});

await test("gate accepts lint examples as string data and valid exceptions", (): void => {
  const validator = gate.split("<<'EXCEL_LINT'\n")[1]?.split("\nEXCEL_LINT")[0];
  assert.ok(validator);
  for (const line of [
    'const example = "// eslint-disable";',
    "// eslint-disable-next-line no-console -- required diagnostic",
  ]) {
    const script: string = validator.replace(
      "bad = False",
      `pathlib.Path.read_text = lambda self: ${JSON.stringify(line)}\nbad = False`,
    );
    const result = spawnSync("python3", ["-I", "-"], { input: script, encoding: "utf8" });
    assert.equal(result.status, 0, result.stdout + result.stderr);
  }
});

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/htconv.js";
import { setEngine } from "../src/engine.ts";
import { customFunctions, uncertainFunctions } from "../src/register.ts";

const path = process.env.RICEMATH_HT_CONV_WASM;
assert.ok(path);
setEngine(await load(await readFile(path)));

const choices: Record<string, number> = {
  to_fluid: 0,
  from_fluid: 1,
  aligned: 0,
  staggered: 1,
  opposing: 0,
  assisting: 1,
};
const lines = (
  await readFile(new URL("../../tests/data/uncertain_reference.tsv", import.meta.url), "utf8")
)
  .trim()
  .split("\n")
  .slice(1);

interface Row {
  name: string;
  args: number[];
  real: number[];
  value: number;
  gradient: number[];
}
const rows = lines.map((line): Row => {
  const [head = "", inputs = "", value = "", gradient = ""] = line.split("\t");
  const [name = "", label] = head.split(":");
  const real = inputs.split(",").map(Number);
  const args = [...real];
  if (label !== undefined) {
    const choice = choices[label] ?? NaN;
    if (name === "mixed_convection_nusselt" || name === "dittus_boelter_nusselt") args.push(choice);
    else args.unshift(choice);
  }
  return { name, args, real, value: Number(value), gradient: gradient.split(",").map(Number) };
});
const close = (a: number, b: number): boolean => Math.abs(a - b) <= 1e-9 * Math.abs(b) + 1e-300;
function runU(row: Row, sds: readonly number[]): [number, number, string] {
  const fn = uncertainFunctions[`${row.name.toUpperCase()}_U`];
  assert.ok(fn, `${row.name}_U is registered`);
  const out = fn(...row.args, ...sds) as unknown[][];
  assert.equal(out.length, 1);
  assert.equal(out[0]?.length, 3);
  return out[0] as [number, number, string];
}

await test("Given the reference table, when the _U functions run, then value and std_dev agree with it", (): void => {
  for (const row of rows) {
    const sds = row.real.map((v): number => Math.abs(v) * 1e-4);
    const [value, stdDev, note] = runU(row, sds);
    const plain = customFunctions[row.name.toUpperCase()];
    assert.ok(plain, row.name);
    assert.equal(value, plain(...row.args), `${row.name}: same bits as the plain call`);
    assert.ok(close(value, row.value), row.name);
    const variance = row.gradient.reduce((sum, g, k): number => sum + (g * (sds[k] ?? 0)) ** 2, 0);
    assert.ok(close(stdDev, Math.sqrt(variance)), `${row.name} std_dev`);
    assert.equal(typeof note, "string");
  }
});

await test("Given exact inputs or empty cells, when a _U function runs, then std_dev is 0", (): void => {
  const row = rows[0];
  assert.ok(row);
  assert.equal(
    runU(
      row,
      row.real.map((): number => 0),
    )[1],
    0,
  );
  const empty = uncertainFunctions[`${row.name.toUpperCase()}_U`];
  assert.ok(empty);
  const blanks = row.real.map((): unknown => "");
  const out = (empty as (...a: unknown[]) => unknown[][])(...row.args, ...blanks);
  assert.equal(out[0]?.[1], 0);
});

await test("Given a bad std_dev, when a _U function runs, then the error is #NUM! and names std_dev", (): void => {
  const row = rows[0];
  assert.ok(row);
  for (const bad of [-1, Infinity, NaN]) {
    const sds = row.real.map((): number => 0);
    sds[0] = bad;
    assert.throws((): unknown => runU(row, sds), /#NUM!.*std_dev/);
  }
});

await test("Given an interval that leaves the range, when a _U function runs, then the note has near_limit", (): void => {
  const fn = uncertainFunctions.COLBURN_NUSSELT_U;
  assert.ok(fn);
  const out = fn(10000, 0.7, 5, 0) as unknown[][];
  assert.match(String(out[0]?.[2]), /^near_limit: re$/);
  assert.equal((fn(100000, 0.7, 5, 0) as unknown[][])[0]?.[2], "");
});

await test("Given the guide, when its _U example is replayed, then the printed row is the one the function gives", async (): Promise<void> => {
  const guide = await readFile(new URL("../../docs/excel.md", import.meta.url), "utf8");
  const xll = await readFile(new URL("../../docs/excel-xll.md", import.meta.url), "utf8");
  const fn = uncertainFunctions.COLBURN_NUSSELT_U;
  assert.ok(fn);
  const [[value, stdDev, note]] = fn(20000, 1, 200, 0.02) as [[number, number, string]];
  const plain = customFunctions.COLBURN_NUSSELT?.(20000, 1);
  const printed = `=HTCONV.COLBURN_NUSSELT(20000,1)  ->  ${(plain ?? 0).toPrecision(12)}\n=HTCONV.COLBURN_NUSSELT_U(20000,1,200,0.02)  ->  ${value.toPrecision(12)} | ${stdDev.toPrecision(12)} | (empty)`;
  assert.equal(note, "");
  assert.ok(guide.includes(printed), "docs/excel.md: _U example");
  assert.ok(xll.includes(printed), "docs/excel-xll.md: _U example");
  assert.ok(guide.includes("Existing formulas do not change"));
  assert.ok(xll.includes("Existing formulas do not change"));
});

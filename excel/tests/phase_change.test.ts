import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/htconv.js";
import { setEngine } from "../src/engine.ts";
import { customFunctions } from "../src/register.ts";
const path = process.env.RICEMATH_HT_CONV_WASM;
assert.ok(path);
setEngine(await load(await readFile(path)));
const data = await readFile(
  new URL("../../tests/data/phase_change/phase_change.tsv", import.meta.url),
  "utf8",
);
// Columns: rl rv ml kl cpl hfg st g p1 p2 p3. The cell function takes the ones it uses.
const pick: Record<string, (v: number[]) => number[]> = {
  rohsenow_heat_flux: (v) => v.slice(0, 11),
  rohsenow_excess_temperature: (v) => v.slice(0, 11),
  zuber_critical_heat_flux: (v) => v.slice(0, 9),
  nusselt_film_thickness: (v) => v.slice(0, 10),
  nusselt_film_local_coefficient: (v) => v.slice(0, 10),
  nusselt_film_condensation_plate: (v) => v.slice(0, 10),
  condensate_flow_per_width: (v) => [v[8] ?? 0, v[9] ?? 0, v[10] ?? 0, v[5] ?? 0],
  film_reynolds_number: (v) => [v[8] ?? 0, v[2] ?? 0],
  inclined_plate_gravity: (v) => [v[7] ?? 0, v[8] ?? 0],
};
await test("Given phase change references, when Excel calls each function, then results meet Rust bounds and invalid inputs report NUM", (): void => {
  const seen = new Set<string>();
  for (const line of data
    .trim()
    .split("\n")
    .filter((l): boolean => !l.startsWith("#"))
    .slice(1)) {
    const [name, ...fields] = line.split("\t");
    const choose = name === undefined ? undefined : pick[name];
    if (name === undefined || choose === undefined) continue; // zuber_large_plate_constant: not offered
    const n = fields.map(Number);
    const expected = n[11] ?? Number.NaN;
    const k = n[12] ?? Number.NaN;
    const fn = customFunctions[name.toUpperCase()];
    assert.ok(fn, name);
    const actual = fn(...choose(n));
    assert.ok(Math.abs(actual - expected) <= k * 2 ** -52 * Math.abs(expected), line);
    assert.throws(() => fn(...choose(n).map(() => -1)), /#NUM!/);
    seen.add(name);
  }
  assert.equal(seen.size, 9);
});

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/htconv.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, number, supplement } from "./lib/fixtures.ts";

const source = process.env.RICEMATH_HT_CONV_WASM;
assert.ok(source);
const wrapper = await load(await readFile(source));
setEngine(wrapper);
const bound: Partial<Record<string, (...args: number[]) => number>> = functions;
const cases: [string, number[], number[]][] = [
  ["lyon_nusselt", [100], [10000]],
  ["hausen_nusselt", [1000, 7, 0], [2000, 1, 0.1]],
  ["sieder_tate_laminar_nusselt", [1000, 7, 0.01, 1], [2000, 1, 0.1, 2]],
  ["vdi_laminar_mean_nusselt_t", [1000, 7, 0], [2000, 1, 0.1]],
  ["shah_entry_mean_nusselt_t", [1000, 7, 0], [2000, 1, 0.1]],
  ["shah_london_rectangular_nusselt_t", [0], [1]],
  ["shah_london_rectangular_nusselt_h1", [0], [1]],
  ["rectangular_hydraulic_diameter", [2, 2], [1, 3]],
  ["dittus_boelter_nusselt", [100000, 0.7, 0], [200000, 7, 1]],
  ["gnielinski_nusselt", [100000, 0.7, 0.02], [200000, 7, 0.03]],
  ["petukhov_friction_factor", [3000], [5000000]],
  ["haaland_friction_factor", [100000, 0], [200000, 0.01]],
  ["swamee_jain_friction_factor", [100000, 0.000001], [200000, 0.01]],
  ["colebrook_friction_factor", [100000, 0], [200000, 0.01]],
  ["churchill_chu_vertical_plate_nusselt", [0, 0.7], [1000000, 7]],
  ["churchill_chu_vertical_plate_laminar_nusselt", [0, 0.7], [1000000, 7]],
  ["churchill_chu_horizontal_cylinder_nusselt", [0, 0.7], [1000000, 7]],
  ["churchill_sphere_natural_nusselt", [0, 0.7], [1000000, 7]],
  ["mixed_convection_nusselt", [10, 5, 3, 1], [10, 5, 4, 0]],
  ["richardson_number", [1000000, 1000], [2000000, 1000]],
  ["popiel_churchill_vertical_cylinder_nusselt", [1000000, 0.7, 10], [10000000, 7, 2]],
  ["kuehn_goldstein_horizontal_cylinder_nusselt", [1000000, 0.7], [10000000, 7]],
  ["zukauskas_tube_bank_nusselt", [0, 10000, 0.7, 0.8, 1], [1, 200000, 7, 8, 2]],
  ["zukauskas_row_correction", [0, 1], [1, 20]],
  ["tube_bank_max_velocity_ratio", [0, 2, 2], [1, 2, 1.5]],
];

await test("Given two inputs per new function, when called, then Excel and wasm equal direct Rust bits", (): void => {
  const requests = cases.flatMap(([name, ...inputs]): string[] =>
    inputs.map((args, index): string => `${name}\t${name}:${String(index)}\t${args.join(",")}`),
  );
  for (const [, , name, id, args, status, output] of supplement(requests)) {
    assert.ok(name && id && args && output);
    assert.equal(status, "0", id);
    const fn = bound[name];
    assert.ok(fn, `missing ${name}`);
    const member = name.replace(/_([a-z0-9])/g, (_: string, c: string): string => c.toUpperCase());
    const inputs = args.split(",").map(number);
    assert.equal(
      bits(
        (
          wrapper.f64[member as Exclude<keyof typeof wrapper.f64, "call">] as (
            ...args: number[]
          ) => { value: number }
        )(...inputs).value,
      ),
      output.split(",")[0],
      id,
    );
    assert.equal(bits(fn(...inputs)), output.split(",")[0], id);
  }
});

await test("Given invalid inputs in each module, when called, then Excel reports NUM or VALUE", (): void => {
  for (const [name, args] of cases.filter(([name]): boolean =>
    ["lyon_nusselt", "hausen_nusselt", "petukhov_friction_factor", "richardson_number"].includes(
      name,
    ),
  )) {
    const fn = bound[name];
    assert.ok(fn, `missing ${name}`);
    assert.throws((): number => fn(-1, ...args.slice(1)), /#NUM!/, name);
  }
  assert.throws((): number => functions.zukauskas_row_correction(0, 0), /#NUM!/);
  for (const rows of [-1, 1.5, Infinity, NaN, 4294967296])
    assert.throws((): number => functions.zukauskas_row_correction(0, rows), /#VALUE!/);
  for (const value of [-1, 0.5, 2, Infinity, NaN]) {
    assert.throws(
      (): number => functions.dittus_boelter_nusselt(100000, 7, value),
      /#VALUE!|#NUM!/,
    );
    assert.throws(
      (): number => functions.mixed_convection_nusselt(10, 5, 3, value),
      /#VALUE!|#NUM!/,
    );
    assert.throws((): number => functions.zukauskas_row_correction(value, 1), /#VALUE!|#NUM!/);
  }
});

await test("Given domain limits, when called, then integer bounds and no-value errors are preserved", (): void => {
  assert.equal(
    bits(functions.zukauskas_row_correction(1, 4294967295)),
    bits(wrapper.f64.zukauskasRowCorrection(1, 4294967295).value),
  );
  assert.throws((): number => functions.sieder_tate_laminar_nusselt(1000, 7, 0, 1), /#NUM!/);
  assert.throws((): number => functions.mixed_convection_nusselt(5, 10, 3, 0), /#NUM!/);
  assert.throws((): number => functions.shah_london_rectangular_nusselt_t(1.01), /#NUM!/);
  assert.throws((): number => functions.rectangular_hydraulic_diameter(0, 1), /#NUM!/);
});

await test("Given extrapolated inputs, when called, then Excel returns the wrapper value", (): void => {
  for (const [name, args] of [
    ["lyon_nusselt", [1]],
    ["hausen_nusselt", [3000, 7, 0.1]],
    ["gnielinski_nusselt", [2000, 7, 0.02]],
    ["churchill_sphere_natural_nusselt", [1e12, 0.5]],
    ["zukauskas_tube_bank_nusselt", [0, 5, 0.5, 0.8, 0.6]],
  ] satisfies [string, number[]][]) {
    const fn = bound[name];
    assert.ok(fn, `missing ${name}`);
    const expected = wrapper.f64.call(name, args);
    assert.notEqual(expected.outOfRange, null, name);
    assert.equal(bits(fn(...args)), bits(expected.value), name);
  }
});

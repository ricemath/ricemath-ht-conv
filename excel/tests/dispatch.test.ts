import assert from "node:assert/strict";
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

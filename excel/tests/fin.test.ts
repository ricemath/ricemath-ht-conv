import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/htconv.js";
import { setEngine } from "../src/engine.ts";
import { customFunctions } from "../src/register.ts";
const path = process.env.RICEMATH_HT_CONV_WASM;
assert.ok(path);
setEngine(await load(await readFile(path)));
const data = await readFile(new URL("../../tests/data/fin/fin.tsv", import.meta.url), "utf8");
await test("Given fin references, when Excel calls each function, then results meet Rust bounds and invalid inputs report NUM", (): void => {
  const seen = new Set<string>();
  for (const line of data
    .trim()
    .split("\n")
    .filter((l): boolean => !l.startsWith("#"))
    .slice(1)) {
    const [name, ...fields] = line.split("\t");
    assert.ok(name);
    const [a, b, c, expected, k] = fields.map(Number);
    assert.ok(
      a !== undefined &&
        b !== undefined &&
        c !== undefined &&
        expected !== undefined &&
        k !== undefined,
    );
    const count = name.includes("adiabatic")
      ? name.startsWith("annular")
        ? 2
        : 1
      : /overall|annular/.test(name)
        ? 3
        : 2;
    const fn = customFunctions[name.toUpperCase()];
    assert.ok(fn, name);
    const actual = fn(...[a, b, c].slice(0, count));
    assert.ok(Math.abs(actual - expected) <= k * Number.EPSILON * Math.abs(expected), line);
    assert.throws((): number => fn(...[-1, 2, 0].slice(0, count)), /#NUM!/);
    seen.add(name);
  }
  assert.equal(seen.size, 8);
});

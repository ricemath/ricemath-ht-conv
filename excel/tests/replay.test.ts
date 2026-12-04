import assert from "node:assert/strict";
import { readFile, readdir } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/htconv.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixtures, number, results } from "./lib/fixtures.ts";

assert.equal(Object.keys(functions).length, 29, "all 29 custom functions must exist");
const source = process.env.RICEMATH_HT_CONV_RESULTS;
assert.ok(source, "RICEMATH_HT_CONV_RESULTS must name native fixture results");
const wasm = process.env.RICEMATH_HT_CONV_WASM;
assert.ok(wasm, "RICEMATH_HT_CONV_WASM must name the wasm module");
setEngine(await load(await readFile(wasm)));
const bound: Partial<Record<string, (...args: number[]) => number>> = functions;

await test("Given all fixtures, when Excel replays native R rows, then bits and errors match", async (): Promise<void> => {
  const rows = await results(source);
  const seen = new Set<string>();
  let replayed = 0;
  let unbound = 0;
  for (const row of rows) {
    const [, , name, id, args, status, output] = row;
    assert.ok(name && id && args && status && output);
    const fn = bound[name];
    if (!fn) { unbound++; continue; }
    seen.add(id);
    const inputs = args === "-" ? [] : args.split(",").map(number);
    if (status === "0") {
      assert.notEqual(output, "-");
      assert.equal(bits(fn(...inputs)), output.split(",")[0], id);
    } else {
      assert.equal(output, "-");
      const kind = Number(status) & 255;
      assert.throws((): number => fn(...inputs), kind === 1 || kind === 2 ? /#NUM!/ : /#VALUE!/, id);
    }
    replayed++;
  }
  for (const folder of ["fixtures", "data"]) {
    const base = new URL(`../../tests/${folder}/`, import.meta.url);
    for (const file of (await readdir(base)).filter((name: string): boolean => name.endsWith(".tsv") && !name.includes("f32"))) {
      const [header, ...data] = await fixtures(new URL(file, base));
      assert.ok(header);
      for (const [index, row] of data.entries()) {
        const name = row[header.indexOf("function")];
        assert.ok(name);
        if (bound[name]) {
          // Locate by fixture identity rather than floating decimal formatting.
          assert.ok(rows.some((r: string[]): boolean => r[2] === name && r[3]?.startsWith(`${file}:`) === true), `${file}:${String(index)} missing ${name}`);
        }
      }
    }
  }
  for (const name of Object.keys(functions)) assert.ok(rows.some((r: string[]): boolean => r[2] === name), `missing ${name}`);
  assert.ok(replayed > 0 && seen.size === replayed);
  console.log(`Excel replay: ${String(replayed)} f64 rows with equal bits/errors; ${String(unbound)} unbound R rows`);
});

import assert from "node:assert/strict";
import { readFile, readdir } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/htconv.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixtures, number, results, supplement } from "./lib/fixtures.ts";

assert.equal(Object.keys(functions).length, 29, "all 29 custom functions must exist");
const source = process.env.RICEMATH_HT_CONV_RESULTS;
assert.ok(source, "RICEMATH_HT_CONV_RESULTS must name native fixture results");
const wasm = process.env.RICEMATH_HT_CONV_WASM;
assert.ok(wasm, "RICEMATH_HT_CONV_WASM must name the wasm module");
setEngine(await load(await readFile(wasm)));
const bound: Partial<Record<string, (...args: number[]) => number>> = functions;

await test("Given all fixtures, when Excel replays native R rows, then bits and errors match", async (): Promise<void> => {
  const rows = await results(source);
  const ids = new Set(rows.map((r: string[]): string | undefined => r[3]));
  const requests: string[] = [];
  let unbound = 0;
  for (const folder of ["fixtures", "data"]) {
    const base = new URL(`../../../tests/${folder}/`, import.meta.url);
    for (const file of (await readdir(base)).filter((name: string): boolean =>
      name.endsWith(".tsv"),
    )) {
      for (const [name, id, ...args] of await fixtures(new URL(file, base))) {
        assert.ok(name && id);
        if (file.includes("f32")) continue;
        const fn = bound[name];
        if (!fn) {
          unbound++;
          continue;
        }
        if (!ids.has(id)) requests.push(`${name}\t${id}\t${args.slice(0, fn.length).join(",")}`);
      }
    }
  }
  if (requests.length) rows.push(...supplement(requests));
  let replayed = 0;
  for (const [, , name, id, args, status, output] of rows) {
    assert.ok(name && id && args && status && output);
    const fn = bound[name];
    if (!fn) continue;
    const inputs = args === "-" ? [] : args.split(",").map(number);
    if (status === "0") assert.equal(bits(fn(...inputs)), output.split(",")[0], id);
    else {
      assert.equal(output, "-");
      const kind = Number(status) & 255;
      assert.throws(
        (): number => fn(...inputs),
        kind === 1 || kind === 2 ? /#NUM!/ : /#VALUE!/,
        id,
      );
    }
    replayed++;
  }
  for (const name of Object.keys(functions))
    assert.ok(
      rows.some((r: string[]): boolean => r[2] === name),
      `missing ${name}`,
    );
  assert.ok(replayed > 0);
  console.log(
    `Excel replay: ${String(replayed)} f64 rows with equal bits/errors; ${String(unbound)} unbound fixture rows`,
  );
});

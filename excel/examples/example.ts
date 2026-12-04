import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/htconv.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import { customFunctions } from "../src/register.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("usage: example.ts <wasm module>");
setEngine(await load(await readFile(modulePath)));
// Model the cell code and hover message without an Excel host.
setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));

const formulas: readonly [string, readonly number[]][] = [
  ["DITTUS_BOELTER_NUSSELT", [100000, 0.7, 0]],
  ["HAUSEN_NUSSELT", [1000, 7, 0.01]],
  ["CHURCHILL_BERNSTEIN_CYLINDER_NUSSELT", [10000, 0.7]],
  ["HORIZONTAL_PLATE_UPPER_HOT_NUSSELT", [1000000]],
  ["ZUKAUSKAS_ROW_CORRECTION", [0, 5]],
  ["CHURCHILL_BERNSTEIN_CYLINDER_NUSSELT", [-1, 0.7]],
  ["DITTUS_BOELTER_NUSSELT", [100000, 0.7, 0.5]],
];

console.log("Formula | Cell value / hover message");
for (const [id, args] of formulas) {
  const fn = customFunctions[id];
  if (!fn) throw new Error(`unknown custom function ${id}`);
  const formula = `=HTCONV.${id}(${args.join(",")})`;
  let cell: string;
  try {
    cell = fn(...args).toPrecision(12);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM!|VALUE!):/.test(error.message)) throw error;
    cell = error.message;
  }
  console.log(`${formula} | ${cell}`);
}

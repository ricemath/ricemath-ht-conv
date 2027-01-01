import assert from "node:assert/strict";
import { readFile, readdir } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/htconv.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixtures, number, results, supplement } from "./lib/fixtures.ts";

const source = process.env.RICEMATH_HT_CONV_RESULTS;
assert.ok(source, "RICEMATH_HT_CONV_RESULTS must name native fixture results");
const wasm = process.env.RICEMATH_HT_CONV_WASM;
assert.ok(wasm, "RICEMATH_HT_CONV_WASM must name the wasm module");
const wrapper = await load(await readFile(wasm));
setEngine(wrapper);
const allMembers = Object.keys(wrapper.f64).filter((name: string): boolean => name !== "call");
// The `F32` and `Ratio` forms come from a generated table of the wasm package. The add-in calls the
// plain function with numbers of a sheet: a cell has no `bigint` and no single precision number, so
// a form has no custom function. A form is a member whose plain name is also a member.
const isForm = (name: string): boolean =>
  /(F32|Ratio)$/.test(name) && allMembers.includes(name.replace(/(F32|Ratio)$/, ""));
const members = allMembers.filter((name: string): boolean => !isForm(name));
const forms = allMembers.filter(isForm);
const functionSource = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
const customIds = [...functionSource.matchAll(/@customfunction (\w+)/g)].map(
  (match): string => match[1] ?? "",
);
function checkCoverage(exports: object): void {
  for (const member of members) {
    const name = member.replace(/[A-Z]/g, (c: string): string => `_${c.toLowerCase()}`);
    assert.ok(
      Object.hasOwn(exports, name) && typeof Reflect.get(exports, name) === "function",
      `missing custom function for ${member}`,
    );
    assert.equal(
      customIds.filter((id: string): boolean => id === name.toUpperCase()).length,
      1,
      `expected one custom function ID for ${member}`,
    );
  }
  assert.equal(Object.keys(exports).length, members.length);
  assert.equal(customIds.length, members.length);
}
checkCoverage(functions);
assert.ok(forms.length > 0);
assert.equal(allMembers.length, members.length + forms.length);

await test("Given a missing custom function, when coverage runs, then it names the wrapper member", (): void => {
  for (const member of members) {
    const name = member.replace(/[A-Z]/g, (c: string): string => `_${c.toLowerCase()}`);
    const incomplete = Object.fromEntries(
      Object.entries(functions).filter(([key]): boolean => key !== name),
    );
    assert.throws(
      (): void => {
        checkCoverage(incomplete);
      },
      {
        message: `missing custom function for ${member}`,
      },
    );
  }
});
await test("Given a noncallable export, when coverage runs, then it names the wrapper member", (): void => {
  const member = members[0];
  assert.ok(member);
  const name = member.replace(/[A-Z]/g, (c: string): string => `_${c.toLowerCase()}`);
  assert.throws(
    (): void => {
      checkCoverage({ ...functions, [name]: undefined });
    },
    { message: `missing custom function for ${member}` },
  );
});
const bound: Partial<Record<string, (...args: number[]) => number>> = functions;

async function replayFixtures(file: URL): Promise<string[][]> {
  const rows = await fixtures(file);
  const lines = (await readFile(file, "utf8")).split("\n");
  const header = lines.find((line: string): boolean => line.startsWith("function\t"))?.split("\t");
  for (const row of rows) {
    const [name, id] = row;
    assert.ok(name && id);
    const fields = lines[Number(id.split(":")[1]) - 1]?.split("\t");
    assert.ok(fields);
    if (header?.includes("d_over_l"))
      row.splice(
        2,
        3,
        ...["re", "pr", "d_over_l"].map(
          (key: string): string => fields[header.indexOf(key)] ?? "-",
        ),
      );
    if (name === "mixed_convection_nusselt")
      row.push(fields[header?.indexOf("variant") ?? -1] === "assisting" ? "1" : "0");
  }
  return rows;
}

await test("Given fixture files, when parsed, then rows stay inside the checkout and retain arguments", async (): Promise<void> => {
  const base = new URL("../../tests/data/", import.meta.url);
  const cylinder = await fixtures(new URL("cylinder_more.tsv", base));
  assert.equal(cylinder.length, 140);
  assert.ok(cylinder.every((row: string[]): boolean => row[2] !== "-" && row[3] !== "-"));
  const metal = await fixtures(new URL("liquid_metal.tsv", base));
  assert.ok(metal.length > 0);
  assert.ok(metal.every((row: string[]): boolean => row[2] !== "-"));
});

// Phase-change columns: rl rv ml kl cpl hfg st g p1 p2 p3. Each cell function takes a subset.
const phasePick: Record<string, (v: string[]) => string[]> = {
  rohsenow_heat_flux: (v) => v.slice(0, 11),
  rohsenow_excess_temperature: (v) => v.slice(0, 11),
  zuber_critical_heat_flux: (v) => v.slice(0, 9),
  nusselt_film_thickness: (v) => v.slice(0, 10),
  nusselt_film_local_coefficient: (v) => v.slice(0, 10),
  nusselt_film_condensation_plate: (v) => v.slice(0, 10),
  condensate_flow_per_width: (v) => [v[8] ?? "0", v[9] ?? "0", v[10] ?? "0", v[5] ?? "0"],
  film_reynolds_number: (v) => [v[8] ?? "0", v[2] ?? "0"],
  inclined_plate_gravity: (v) => [v[7] ?? "0", v[8] ?? "0"],
};
async function phaseRequests(): Promise<string[]> {
  const file = new URL("../../tests/data/phase_change/phase_change.tsv", import.meta.url);
  const out: string[] = [];
  (await readFile(file, "utf8")).split("\n").forEach((line: string, index: number): void => {
    if (line.startsWith("#") || line.startsWith("function\t") || line === "") return;
    const [name, ...fields] = line.split("\t");
    const choose = name === undefined ? undefined : phasePick[name];
    if (name === undefined || choose === undefined) return;
    out.push(`${name}\tphase_change.tsv:${String(index + 1)}\t${choose(fields).join(",")}`);
  });
  return out;
}

await test("Given all fixtures, when Excel replays native R rows, then bits and errors match", async (): Promise<void> => {
  const rows = await results(source);
  const ids = new Set(rows.map((r: string[]): string | undefined => r[3]));
  const requests: string[] = [];
  let unbound = 0;
  for (const folder of ["fixtures", "data"]) {
    const base = new URL(`../../tests/${folder}/`, import.meta.url);
    for (const file of (await readdir(base)).filter(
      (name: string): boolean => name.endsWith(".tsv") && name !== "uncertain_reference.tsv",
    )) {
      for (const [name, id, ...args] of await replayFixtures(new URL(file, base))) {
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
  const finRows = await replayFixtures(new URL("../../tests/data/fin/fin.tsv", import.meta.url));
  requests.push(
    ...finRows.map(([name, id, ...args]): string => {
      assert.ok(name && id);
      const fn = bound[name];
      assert.ok(fn, `missing fin function ${name}`);
      return `${name}\t${id}\t${args.slice(0, fn.length).join(",")}`;
    }),
  );
  requests.push(...(await phaseRequests()));
  if (requests.length) rows.push(...supplement(requests));
  let replayed = 0;
  for (const [, , name, id, args, status, output] of rows) {
    assert.ok(name && id && args && status && output);
    const fn = bound[name];
    assert.ok(fn, `missing custom function for ${name}`);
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

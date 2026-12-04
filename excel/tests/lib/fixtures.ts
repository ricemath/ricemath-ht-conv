import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";

const view = new DataView(new ArrayBuffer(8));
export function number(hex: string): number {
  assert.match(hex, /^[0-9a-f]{16}$/);
  view.setBigUint64(0, BigInt(`0x${hex}`), true);
  return view.getFloat64(0, true);
}
export function bits(value: number): string {
  view.setFloat64(0, value, true);
  return view.getBigUint64(0, true).toString(16).padStart(16, "0");
}
export async function fixtures(file: URL): Promise<string[][]> {
  let header: string[] = [];
  const rows: string[][] = [];
  for (const [index, line] of (await readFile(file, "utf8")).trimEnd().split("\n").entries()) {
    if (line.startsWith("#") || !line) continue;
    const fields = line.split("\t");
    if (fields[0] === "function") {
      header = fields;
      continue;
    }
    if (!header.length)
      header = file.pathname.includes("cylinder_more")
        ? ["function", "a1", "a2", "a3"]
        : ["function", "variant", "a1"];
    rows.push([
      fields[0] ?? "",
      `${file.pathname.split("/").pop() ?? ""}:${String(index + 1)}`,
      ...["a1", "a2", "a3"].map((key: string): string => fields[header.indexOf(key)] ?? "-"),
    ]);
  }
  return rows;
}
function parse(text: string): string[][] {
  const lines = text.trimEnd().split("\n");
  assert.equal(lines.pop(), `END ${String(lines.length)}`);
  return lines
    .map((line: string): string[] => {
      const row = line.split("\t");
      assert.equal(row[0], "R");
      assert.equal(row.length, 8);
      return row;
    })
    .filter((row: string[]): boolean => row[1] === "f64");
}
export async function results(file: string): Promise<string[][]> {
  return parse(await readFile(file, "utf8"));
}
export function supplement(requests: string[]): string[][] {
  // The explicit mode preserves the original results stream for other language bindings.
  const result = spawnSync(
    "cargo",
    [
      "run",
      "--offline",
      "--locked",
      "-j",
      "2",
      "--quiet",
      "-p",
      "ricemath-ht-conv-wasm",
      "--example",
      "fixture_results",
      "--",
      "--excel",
    ],
    { input: requests.join("\n") + "\n", encoding: "utf8" },
  );
  assert.equal(result.status, 0, result.stderr);
  return parse(result.stdout);
}

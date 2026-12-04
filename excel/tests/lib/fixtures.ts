import assert from "node:assert/strict";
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
  return (await readFile(file, "utf8"))
    .trimEnd().split("\n").filter((line: string): boolean => !line.startsWith("#"))
    .map((line: string): string[] => line.split("\t"));
}
export async function results(file: string): Promise<string[][]> {
  const lines = (await readFile(file, "utf8")).trimEnd().split("\n");
  const end = lines.pop();
  assert.equal(end, `END ${String(lines.length)}`);
  return lines.map((line: string): string[] => {
    const row = line.split("\t");
    assert.equal(row[0], "R");
    assert.equal(row.length, 8);
    return row;
  }).filter((row: string[]): boolean => row[1] === "f64");
}

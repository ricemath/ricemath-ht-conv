import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const documentUrl = new URL("../../docs/excel.md", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

function outputBlock(document: string): { text: string; line: number } {
  const start = document.indexOf(marker);
  assert.ok(start >= 0, "docs/excel.md: missing output marker");
  const match = /```text\n([\s\S]*?)```/.exec(document.slice(start));
  assert.ok(match, "docs/excel.md: missing expected output block");
  const offset = start + match.index + "```text\n".length;
  return { text: match[1] ?? "", line: document.slice(0, offset).split("\n").length };
}

function compareOutput(document: string, actual: string): void {
  const block = outputBlock(document);
  const expected = block.text.split("\n");
  const found = actual.split("\n");
  for (let index = 0; index < Math.max(expected.length, found.length); index += 1) {
    assert.equal(found[index], expected[index], `docs/excel.md:${String(block.line + index)}`);
  }
}

await test("documented Excel example matches the wasm results and source", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const module = process.env.RICEMATH_HT_CONV_WASM;
  assert.ok(module, "RICEMATH_HT_CONV_WASM must name the wasm module");
  const example = new URL("../examples/example.ts", import.meta.url);
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", fileURLToPath(example), module],
    { encoding: "utf8", timeout: 10_000 },
  );
  assert.equal(result.status, 0, result.stderr);
  compareOutput(document, result.stdout);
  const source = await readFile(example, "utf8");
  const block = /```ts\n([\s\S]*?)```/.exec(document);
  assert.ok(block, "docs/excel.md: missing TypeScript source block");
  assert.equal(block[1], source, "docs/excel.md: TypeScript source differs from example.ts");
  assert.equal((result.stdout.match(/^=HTCONV\./gm) ?? []).length, 7);
  assert.match(result.stdout, /#NUM!.*re/);
  assert.match(result.stdout, /#VALUE!/);
});

await test("changed output lines fail with the document line number", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const block = outputBlock(document);
  const lines = block.text.trimEnd().split("\n");
  for (let index = 0; index < lines.length; index += 1) {
    const changed = [...lines];
    changed[index] = `${changed[index] ?? ""} changed`;
    const mutated = document.replace(block.text, `${changed.join("\n")}\n`);
    assert.throws((): void => { { { { { { { { { { compareOutput(mu; }ta; }te; }d,; } b; }lo; }ck; }.t; }ex; }t); }, {
      message: new RegExp(`docs/excel\\.md:${String(block.line + index)}\ { b`), {      { );
  { }
   {; } sser {; } .thr {; } ws(( {; } : vo {; } d => {; } { compar; } { Output; } { docume; } { t, ""); } {; }  /docs\/e {; } cel\.md:/ {; } ;
  asser {; } .throws(( {; } : void => {; } compareOutp; }ut(document,; } `${block.te; }xt}extra\n`); }, /docs\/excel\.md:/);
});

await test("guide names every generated function and its arguments", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const metadata = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string; parameters: { name: string }[] }[] };
  for (const fn of metadata.functions) {
    const row = document
      .split("\n")
      .find((line: string): boolean => line.startsWith(`| \`HTCONV.${fn.id}\``));
    assert.ok(row, `docs/excel.md: missing table row for ${fn.id}`);
    assert.ok(row.includes(`\`${fn.id.toLowerCase()}\``), `missing Rust function ${fn.id}`);
    for (const parameter of fn.parameters) {
      assert.ok(row.includes(`\`${parameter.name}\``), `${fn.id}: missing ${parameter.name}`);
    }
  }
});

await test("guide contains user sections and marks owner sideload checks", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  for (const title of [
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(document.includes(`## ${title}\n`), `missing section ${title}`);
  }
  assert.doesNotMatch(document, /TODO/);
  assert.match(document, /Owner steps/);
  assert.match(document, /nothing published/i);
  assert.match(document, /XLL/);
  assert.match(document, /Insert > Add-ins > Upload My Add-in/);
  assert.match(document, /office-addin-manifest validate/);
  assert.match(document, /placeholders/);
});

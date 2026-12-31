import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/htconv.js";
import { setEngine } from "../src/engine.ts";
import { customFunctions } from "../src/register.ts";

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
    assert.throws(
      (): void => {
        compareOutput(mutated, block.text);
      },
      { message: new RegExp(`docs/excel\\.md:${String(block.line + index)}\\b`) },
    );
  }
  assert.throws((): void => {
    compareOutput(document, "");
  }, /docs\/excel\.md:/);
  assert.throws((): void => {
    compareOutput(document, `${block.text}extra\n`);
  }, /docs\/excel\.md:/);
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
    assert.ok(
      row.includes(`\`${fn.id.toLowerCase().replace(/_u$/, "")}\``),
      `missing Rust function ${fn.id}`,
    );
    for (const parameter of fn.parameters) {
      assert.ok(row.includes(`\`${parameter.name}\``), `${fn.id}: missing ${parameter.name}`);
    }
  }
});

await test("guide contains user sections and marks owner sideload checks", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  for (const title of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(document.includes(`## ${title}\n`), `missing section ${title}`);
  }
  for (const title of ["Build and sideload the Office add-in", "How it works", "Lint and tests"]) {
    assert.ok(document.includes(`### ${title}\n`), `missing subsection ${title}`);
  }
  assert.doesNotMatch(document, /TODO/);
  assert.match(document, /Owner steps|These instructions require/);
  assert.match(document, /Build the Excel functions from a checkout/);
  assert.doesNotMatch(document, /not published|not on (?:npm|NuGet|PyPI|CPAN|Maven Central)/i);
  assert.match(document, /XLL/);
  assert.match(document, /Insert > Add-ins > Upload My Add-in/);
  assert.match(document, /office-addin-manifest validate/);
  assert.match(document, /placeholders/);
});

await test("each function example replays to the printed cell value", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const module = process.env.RICEMATH_HT_CONV_WASM;
  assert.ok(module, "RICEMATH_HT_CONV_WASM must name the wasm module");
  setEngine(await load(await readFile(module)));
  const pattern =
    /^### `(\w+)`\n[\s\S]*?\*\*Example:\*\*\n\n {2}```excel\n {2}=HTCONV\.(\w+)\(([^)]*)\)\n {2}```\n\n {2}Result in the cell:\n\n {2}```text\n {2}(.*)\n {2}```/gm;
  let count = 0;
  for (const [, id = "", named = "", list = "", printed = ""] of document.matchAll(pattern)) {
    assert.equal(named, id, `${id}: the example calls another function`);
    const fn = customFunctions[id];
    assert.ok(fn, `docs/excel.md: unknown function ${id}`);
    const args = list
      .split(",")
      .filter((text: string): boolean => text !== "")
      .map(Number);
    assert.equal(fn(...args).toPrecision(12), printed, `docs/excel.md: example of ${id}`);
    count += 1;
  }
  const metadata = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  assert.equal(
    count,
    metadata.functions.filter((f): boolean => !f.id.endsWith("_U")).length,
    "every plain function has one example",
  );
});

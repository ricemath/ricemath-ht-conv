#!/usr/bin/env node
import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";

const assets = [
  "excel/src/functions.html",
  "excel/generated/functions.json",
  "excel/manifest.xml",
  "wasm/js/htconv.js",
];
const planned = new Set([
  ...assets,
  ...["engine", "functions", "register"].map((n) => `excel/src/${n}.js`),
]);
const read = (path) => readFileSync(path, "utf8");
function fail(message) {
  console.error(message);
  process.exit(1);
}
function classify(raw) {
  const text = raw.replace(/\s+/g, "");
  const base = text.replace(/\[\]/g, "");
  return {
    type: ["number", "string", "boolean"].includes(base) ? base : "any",
    dimensionality: text.includes("[]") ? "matrix" : "scalar",
  };
}
function readFunctions() {
  const functions = [];
  for (const file of readdirSync("excel/src")
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(join("excel/src", file));
    for (const block of source.matchAll(/\/\*\*([\s\S]*?)\*\//g)) {
      if (!block[1].includes("@customfunction")) continue;
      const doc = block[1]
        .split("\n")
        .map((line) => line.replace(/^\s*\*\s?/, "").trim())
        .join("\n");
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1];
      const signature = /^\s*export function (\w+)\s*\(([\s\S]*?)\)\s*:\s*([^{]+)\{/.exec(
        source.slice(block.index + block[0].length),
      );
      const label = id || signature?.[1] || file;
      if (!id) fail(`${label}: missing @customfunction id`);
      if (!signature) fail(`${label}: missing signature`);
      const description = doc.split("@")[0].replace(/\s+/g, " ").trim();
      if (!description) fail(`${label}: missing description`);
      if (functions.some((f) => f.id === id)) fail(`${label}: duplicate id`);
      const types = new Map(
        signature[2]
          .split(",")
          .filter((p) => p.trim())
          .map((p) => {
            const [name, type] = p.split(":");
            return [name.trim(), classify(type)];
          }),
      );
      const parameters = [...doc.matchAll(/@param\s+(\w+)([^@]*)/g)].map((p) => {
        const description = p[2].replace(/\s+/g, " ").trim();
        if (!description) fail(`${label}: @param ${p[1]} has no text`);
        if (!types.has(p[1])) fail(`${label}: @param ${p[1]} is not in the signature`);
        return { name: p[1], description, ...types.get(p[1]) };
      });
      functions.push({ id, name: id, description, parameters, result: classify(signature[3]) });
    }
  }
  if (!functions.length) fail("no custom functions");
  return functions;
}
function functionsJson(check) {
  const generated = `${JSON.stringify({ functions: readFunctions() }, null, 2)}\n`;
  const path = "excel/generated/functions.json";
  if (!check) {
    mkdirSync(dirname(path), { recursive: true });
    return writeFileSync(path, generated);
  }
  const actual = existsSync(path) ? read(path) : "";
  const left = generated.split("\n"),
    right = actual.split("\n");
  for (let i = 0; i < Math.max(left.length, right.length); i += 1) {
    if (left[i] === right[i]) continue;
    const id =
      [
        ...left
          .slice(0, i + 1)
          .join("\n")
          .matchAll(/"id": "([^"]+)"/g),
      ].at(-1)?.[1] ?? "functions.json";
    fail(`${id}: line ${i + 1}\n- ${right[i] ?? ""}\n+ ${left[i] ?? ""}`);
  }
}
// Validate the manifest's XML subset without a dependency or an external executable.
function assertWellFormed(xml) {
  const stack = [];
  let roots = 0,
    end = 0;
  const bad = () => fail("manifest.xml: not well formed");
  const tokens =
    /<\?xml[^?]*\?>|<!--[\s\S]*?-->|<\/?[A-Za-z_][\w:.-]*(?:\s+[A-Za-z_][\w:.-]*\s*=\s*(?:"[^"<]*"|'[^'<]*'))*\s*\/?>/g;
  for (const token of xml.matchAll(tokens)) {
    const text = xml.slice(end, token.index);
    if (text.includes("<") || (!stack.length && text.trim())) bad();
    const tag = token[0];
    end = token.index + tag.length;
    if (tag.startsWith("<?")) {
      if (token.index !== 0) bad();
    } else if (tag.startsWith("<!--")) {
      if (tag.slice(4, -3).includes("--")) bad();
    } else if (tag.startsWith("</")) {
      if (stack.pop() !== tag.slice(2, -1).trim()) bad();
    } else {
      if (!stack.length) roots += 1;
      const names = [...tag.matchAll(/\s+([\w:.-]+)\s*=/g)].map((m) => m[1]);
      if (new Set(names).size !== names.length) bad();
      if (!tag.endsWith("/>")) stack.push(/^<([\w:.-]+)/.exec(tag)[1]);
    }
  }
  if (roots !== 1 || stack.length || xml.slice(end).trim()) bad();
  if (/&(?!(?:amp|lt|gt|quot|apos);|#\d+;|#x[\da-fA-F]+;)/.test(xml)) bad();
}
function resourcePaths(xml) {
  return [...xml.matchAll(/(?:DefaultValue|SourceLocation)="(https:[^"]+)"/g)].map((m) => {
    const url = new URL(m[1]);
    const path = url.pathname.slice(1);
    if (url.origin !== "https://localhost:3000" || !planned.has(path))
      fail(`missing resource ${m[1]}`);
    return path;
  });
}
function checkManifest() {
  if (!existsSync("excel/manifest.xml")) fail("manifest.xml: missing file");
  const xml = read("excel/manifest.xml");
  assertWellFormed(xml);
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(xml)) fail("Id is not a GUID");
  const namespace = /<Namespace resid="([^"]+)"/.exec(xml)?.[1];
  if (!namespace || !xml.includes(`id="${namespace}" DefaultValue="HTCONV"`))
    fail("namespace must be HTCONV");
  const version = JSON.parse(read("excel/package.json")).version;
  if (!xml.includes(`<Version>${version}.0</Version>`)) fail(`Version must be ${version}.0`);
  return resourcePaths(xml);
}
function copyTo(out, rel, src = rel) {
  mkdirSync(dirname(join(out, rel)), { recursive: true });
  copyFileSync(src, join(out, rel));
}
function build(out) {
  const resources = checkManifest();
  functionsJson(false);
  const result = spawnSync(
    "tsc",
    ["-p", "excel/tsconfig.json", "--outDir", out, "--rootDir", process.cwd(), "--pretty", "false"],
    { stdio: "inherit" },
  );
  if (result.error) fail(result.error.message);
  if (result.status !== 0) process.exit(result.status ?? 1);
  for (const asset of assets) copyTo(out, asset);
  const wasm = "target/wasm/ricemath_ht_conv_wasm.wasm";
  if (existsSync(wasm)) copyTo(out, "excel/src/ricemath_ht_conv_wasm.wasm", wasm);
  else console.log("SKIPPED: ricemath_ht_conv_wasm.wasm is not built");
  for (const path of resources) if (!existsSync(join(out, path))) fail(`missing resource ${path}`);
}
const [command, ...args] = process.argv.slice(2);
if (command === "functions-json" && args.every((arg) => arg === "--check"))
  functionsJson(args.includes("--check"));
else if (command === "check-manifest" && !args.length) checkManifest();
else if (command === "build" && args.length === 1) build(args[0]);
else fail("usage: addin.mjs functions-json [--check] | check-manifest | build <out>");

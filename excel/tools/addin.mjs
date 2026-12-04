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

const planned = new Set([
  "excel/src/engine.js",
  "excel/src/functions.js",
  "excel/src/register.js",
  "excel/src/functions.html",
  "excel/generated/functions.json",
  "excel/manifest.xml",
  "wasm/js/htconv.js",
]);

function fail(message) {
  console.error(message);
  process.exit(1);
}

function classify(raw) {
  const text = raw.replace(/\s+/g, "");
  const dimensionality = text.includes("[]") ? "matrix" : "scalar";
  const base = text.replace(/\[\]/g, "");
  const type = base === "number" || base === "string" || base === "boolean" ? base : "any";
  return { type, dimensionality };
}

function commentLines(inner) {
  return inner.split("\n").map((line) => line.replace(/^\s*\*\s?/, "").trim());
}

function parseBlock(lines) {
  const description = [];
  const params = [];
  let id = "";
  let mode = "desc";
  for (const line of lines) {
    if (line.startsWith("@customfunction")) {
      id = line.slice("@customfunction".length).trim().split(/\s+/)[0] ?? "";
      mode = "tag";
    } else if (line.startsWith("@param")) {
      const rest = line.slice("@param".length).trim();
      const space = rest.indexOf(" ");
      const name = space < 0 ? rest : rest.slice(0, space);
      const text = space < 0 ? "" : rest.slice(space + 1).trim();
      params.push({ name, description: text });
      mode = "param";
    } else if (line.startsWith("@returns")) {
      mode = "tag";
    } else if (line && mode === "desc") {
      description.push(line);
    } else if (line && mode === "param" && params.length > 0) {
      const last = params[params.length - 1];
      last.description = `${last.description} ${line}`.trim();
    }
  }
  return { id, description: description.join(" ").replace(/\s+/g, " ").trim(), params };
}

function signatureAfter(source) {
  const match = /export function (\w+)\s*\(([\s\S]*?)\)\s*:\s*([^{]+?)\{/.exec(source);
  if (!match) return undefined;
  const params = [];
  for (const part of match[2].split(",")) {
    const trimmed = part.trim();
    if (!trimmed) continue;
    const piece = /^(\w+)\??\s*:\s*(.+)$/.exec(trimmed);
    if (!piece) return undefined;
    params.push({ name: piece[1], ...classify(piece[2]) });
  }
  return { name: match[1], params, result: classify(match[3]) };
}

function readFunctions() {
  const functions = [];
  const seen = new Set();
  const files = readdirSync("excel/src")
    .filter((name) => name.endsWith(".ts"))
    .sort();
  for (const file of files) {
    const source = readFileSync(join("excel/src", file), "utf8");
    const blocks = source.matchAll(/\/\*\*([\s\S]*?)\*\//g);
    for (const block of blocks) {
      if (!block[1].includes("@customfunction")) continue;
      const doc = parseBlock(commentLines(block[1]));
      const signature = signatureAfter(source.slice((block.index ?? 0) + block[0].length));
      const label = doc.id || signature?.name || file;
      if (!doc.id) fail(`${label}: missing @customfunction id`);
      if (!doc.description) fail(`${label}: missing description`);
      if (!signature) fail(`${label}: missing signature`);
      if (seen.has(doc.id)) fail(`${label}: duplicate id`);
      seen.add(doc.id);
      const byName = new Map(signature.params.map((param) => [param.name, param]));
      const parameters = [];
      for (const param of doc.params) {
        if (!param.name) fail(`${label}: @param has no name`);
        if (!param.description) fail(`${label}: @param ${param.name} has no text`);
        const typed = byName.get(param.name);
        if (!typed) fail(`${label}: @param ${param.name} is not in the signature`);
        parameters.push({
          name: param.name,
          description: param.description,
          type: typed.type,
          dimensionality: typed.dimensionality,
        });
      }
      functions.push({
        id: doc.id,
        name: doc.id,
        description: doc.description,
        parameters,
        result: { type: signature.result.type, dimensionality: signature.result.dimensionality },
      });
    }
  }
  if (functions.length === 0) fail("no custom functions");
  return functions;
}

function metadataText() {
  return `${JSON.stringify({ functions: readFunctions() }, null, 2)}\n`;
}

function idNear(lines, index) {
  for (let i = index; i >= 0; i -= 1) {
    const match = /"id": "([A-Za-z0-9_]+)"/.exec(lines[i] ?? "");
    if (match) return match[1];
  }
  return "";
}

function functionsJson(check) {
  const generated = metadataText();
  const path = "excel/generated/functions.json";
  if (!check) {
    mkdirSync("excel/generated", { recursive: true });
    writeFileSync(path, generated);
    return;
  }
  const actual = existsSync(path) ? readFileSync(path, "utf8") : "";
  const left = generated.split("\n");
  const right = actual.split("\n");
  const count = Math.max(left.length, right.length);
  for (let i = 0; i < count; i += 1) {
    if (left[i] === right[i]) continue;
    const id = idNear(left, i) || idNear(right, i);
    const who = id ? `${id}: ` : "";
    fail(`${who}line ${i + 1}\n- ${right[i] ?? ""}\n+ ${left[i] ?? ""}`);
  }
}

function failXml(source, index, detail) {
  fail(`manifest.xml:${source.slice(0, index).split("\n").length}: not well formed: ${detail}`);
}

function findTagEnd(source, start) {
  let quote = "";
  for (let i = start; i < source.length; i += 1) {
    const ch = source[i];
    if (quote) {
      if (ch === quote) quote = "";
    } else if (ch === '"' || ch === "'") quote = ch;
    else if (ch === ">") return i;
  }
  return -1;
}

function attributesOk(attrs) {
  if (!attrs) return true;
  const re = /([A-Za-z_][\w:.-]*)\s*=\s*"([^"]*)"\s*/gy;
  let end = 0;
  for (const match of attrs.matchAll(re)) {
    if (match.index !== end) return false;
    end = match.index + match[0].length;
  }
  return end === attrs.length;
}

function assertWellFormed(source) {
  const stack = [];
  let i = 0;
  if (source.startsWith("<?xml")) {
    const end = source.indexOf("?>");
    if (end < 0) failXml(source, 0, "unclosed prolog");
    i = end + 2;
  }
  while (i < source.length) {
    if (source[i] !== "<") {
      const next = source.indexOf("<", i);
      const text = source.slice(i, next < 0 ? source.length : next);
      if (/&(?!(?:amp|lt|gt|quot|apos);|#\d+;|#x[0-9A-Fa-f]+;)/.test(text))
        failXml(source, i, "bad text");
      i = next < 0 ? source.length : next;
      continue;
    }
    if (source.startsWith("<!--", i)) {
      const end = source.indexOf("-->", i + 4);
      if (end < 0) failXml(source, i, "unclosed comment");
      if (source.slice(i + 4, end).includes("--")) failXml(source, i, "comment contains --");
      i = end + 3;
      continue;
    }
    const end = findTagEnd(source, i + 1);
    if (end < 0) failXml(source, i, "unclosed tag");
    const raw = source.slice(i + 1, end).trim();
    i = end + 1;
    if (raw.startsWith("/")) {
      const name = raw.slice(1).trim();
      if (!/^[A-Za-z_][\w:.-]*$/.test(name) || stack.pop() !== name)
        failXml(source, i, `mismatched end tag ${name}`);
      continue;
    }
    const self = raw.endsWith("/");
    const body = (self ? raw.slice(0, -1) : raw).trim();
    const name = /^[A-Za-z_][\w:.-]*/.exec(body)?.[0];
    if (!name || !attributesOk(body.slice(name.length).trim())) failXml(source, i, "bad tag");
    if (!self) stack.push(name);
  }
  if (stack.length > 0) failXml(source, i, `unclosed ${stack[stack.length - 1]}`);
}

function elementText(xml, tag) {
  const match = new RegExp(`<${tag}>([^<]*)</${tag}>`).exec(xml);
  if (!match?.[1]?.trim()) fail(`manifest.xml: missing ${tag}`);
  return match[1].trim();
}

function resourcePaths(xml) {
  const paths = [];
  for (const match of xml.matchAll(/https:\/\/localhost:3000\/([^"'\s<]+)/g)) {
    const path = match[1].replace(/\/+$/, "");
    if (!path || path.includes("..")) fail(`manifest.xml: bad resource ${path}`);
    paths.push(path);
  }
  return paths;
}

function namespaceValue(xml) {
  let found = "";
  for (const match of xml.matchAll(/<[A-Za-z_][\w:.-]*([^>]*)>/g)) {
    const id = /(?:^|\s)id\s*=\s*"([^"]*)"/.exec(match[1])?.[1] ?? "";
    if (!id.includes("Namespace")) continue;
    found = /(?:^|\s)DefaultValue\s*=\s*"([^"]*)"/.exec(match[1])?.[1] ?? "";
  }
  return found;
}

function checkManifest() {
  if (!existsSync("excel/manifest.xml")) fail("manifest.xml: missing file");
  const xml = readFileSync("excel/manifest.xml", "utf8");
  assertWellFormed(xml);
  const id = elementText(xml, "Id");
  if (!/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(id)) {
    fail("manifest.xml: Id is not a GUID");
  }
  const namespace = namespaceValue(xml);
  if (namespace !== "HTCONV") fail(`namespace is "${namespace}", expected HTCONV`);
  const pkg = JSON.parse(readFileSync("excel/package.json", "utf8"));
  if (typeof pkg.version !== "string") fail("package.json: missing version");
  const version = elementText(xml, "Version");
  const expected = `${pkg.version}.0`;
  if (version !== expected) fail(`Version is "${version}", expected ${expected}`);
  for (const path of resourcePaths(xml)) {
    if (!planned.has(path)) fail(`missing resource ${path}`);
  }
}

function copyTo(out, rel, src) {
  const dest = join(out, rel);
  mkdirSync(dirname(dest), { recursive: true });
  copyFileSync(src, dest);
}

function build(out) {
  if (!out) fail("usage: addin.mjs build <out>");
  checkManifest();
  functionsJson(false);
  const tsc = spawnSync(
    "tsc",
    ["-p", "excel/tsconfig.json", "--outDir", out, "--rootDir", process.cwd(), "--pretty", "false"],
    { stdio: "inherit" },
  );
  if (tsc.error) fail(tsc.error.message);
  if ((tsc.status ?? 1) !== 0) process.exit(tsc.status ?? 1);
  copyTo(out, "excel/src/functions.html", "excel/src/functions.html");
  copyTo(out, "excel/generated/functions.json", "excel/generated/functions.json");
  copyTo(out, "excel/manifest.xml", "excel/manifest.xml");
  copyTo(out, "wasm/js/htconv.js", "wasm/js/htconv.js");
  const wasm = "target/wasm/ricemath_ht_conv_wasm.wasm";
  if (existsSync(wasm)) copyTo(out, "excel/src/ricemath_ht_conv_wasm.wasm", wasm);
  else console.log("SKIPPED: ricemath_ht_conv_wasm.wasm is not built");
  const xml = readFileSync("excel/manifest.xml", "utf8");
  for (const path of resourcePaths(xml)) {
    if (!existsSync(join(out, path))) fail(`missing resource ${path}`);
  }
}

const [command, ...rest] = process.argv.slice(2);
if (command === "functions-json" && rest.every((arg) => arg === "--check"))
  functionsJson(rest.includes("--check"));
else if (command === "check-manifest" && rest.length === 0) checkManifest();
else if (command === "build" && rest.length === 1) build(rest[0]);
else fail("usage: addin.mjs functions-json [--check] | check-manifest | build <out>");

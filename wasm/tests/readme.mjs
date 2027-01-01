// README test: run the first "## Example (Node)" block of wasm/js/README.md on the built package and
// compare its output with the "// ..." comments; check the section order and the links.
// Run: node --test wasm/tests/readme.mjs (needs target/wasm/ricemath_ht_conv_wasm.wasm or wasm/js/htconv.wasm)
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { after, test } from 'node:test';

const repo = fileURLToPath(new URL('../../', import.meta.url));
const js = join(repo, 'wasm/js');
const lines = readFileSync(join(js, 'README.md'), 'utf8').split('\n');
const work = mkdtempSync(join(tmpdir(), 'htconv-readme-'));
after(() => rmSync(work, { recursive: true, force: true }));

const SECTIONS = ['# @ricemath/ht-conv, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions',
    '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];

test('the sections are in the order of the task', () => {
    const found = lines.filter(l => /^#{1,2} /.test(l));
    assert.deepEqual(found, SECTIONS);
});

test('every link starts with https:// and no line names the old repository', () => {
    lines.forEach((line, i) => {
        assert.equal(line.includes('ricemath-ht-conv-rust'), false, `README.md line ${i + 1} names ricemath-ht-conv-rust: ${line}`);
        for (const m of line.matchAll(/\]\(([^)]*)\)|(?<![\w/])(\w+:\/\/[^\s)>]*)/g)) {
            const url = m[1] ?? m[2];
            assert.ok(url.startsWith('https://') || url.startsWith('#'), `README.md line ${i + 1}: link "${url}" is not absolute or a # link`);
        }
    });
});

// Each js block that a text block follows is an example: the text block holds its printed output.
function exampleBlocks() {
    const found = [];
    for (let i = 0; i < lines.length; i++) {
        const open = lines[i].match(/^(\s*)```js$/);
        if (!open) continue;
        const end = lines.findIndex((l, k) => k > i && l.trim() === '```');
        let next = end + 1;
        while (next < lines.length && (lines[next].trim() === '' || lines[next].trim() === 'Output:')) next++;
        if (!/^\s*```text$/.test(lines[next] ?? '')) continue;
        const close = lines.findIndex((l, k) => k > next && l.trim() === '```');
        const dedent = l => l.slice(open[1].length);
        found.push({ line: i + 1, code: lines.slice(i + 1, end).map(dedent).join('\n'), output: lines.slice(next + 1, close).map(dedent) });
    }
    return found;
}

test('every function has a section with its own example', () => {
    const types = readFileSync(join(js, 'htconv.d.ts'), 'utf8').replace(/ {4}\/\/ BEGIN number forms[\s\S]*?\/\/ END number forms/, '');
    const names = [...types.matchAll(/^ {4}(\w+)\(.*\): Estimate;/gm)].map(m => m[1]).filter(n => n !== 'call');
    const blocks = exampleBlocks();
    for (const name of names) {
        const at = lines.indexOf(`### \`${name}\``);
        assert.ok(at > 0, `no section for ${name}`);
        const section = lines.slice(at, lines.findIndex((l, k) => k > at && /^#{1,3} /.test(l)));
        for (const label of ['**In plain words:**', '**Call:**', '**Inputs:**', '**Result:**', '**Errors:**', '**Example:**', '**Method:**']) {
            assert.ok(section.some(l => l.includes(label)), `${name} has no ${label}`);
        }
        assert.ok(blocks.some(b => b.code.includes(`.${name}(`)), `${name} has no example`);
    }
});

test('every example prints the text block after it', () => {
    const blocks = exampleBlocks();
    assert.ok(blocks.length >= 57, `only ${blocks.length} examples`);
    if (!existsSync(join(js, 'htconv.wasm'))) {
        const built = join(repo, 'target/wasm/ricemath_ht_conv_wasm.wasm');
        if (existsSync(built)) copyFileSync(built, join(js, 'htconv.wasm'));
        else assert.equal(spawnSync('bash', [join(repo, 'wasm/build-npm.sh')], { cwd: repo }).status, 0, 'build-npm.sh failed');
    }
    const url = JSON.stringify(pathToFileURL(join(js, 'htconv.js')).href);
    const setImport = code => code.replace("'@ricemath/ht-conv'", url);
    // Blocks with their own import line run alone; the others share one module with the Quick start names.
    const alone = blocks.filter(b => /^import /m.test(b.code));
    const shared = blocks.filter(b => !alone.includes(b));
    alone.forEach((b, i) => {
        const file = join(work, `alone${i}.mjs`);
        writeFileSync(file, setImport(b.code));
        const result = spawnSync('node', [file], { encoding: 'utf8' });
        assert.equal(result.status, 0, `line ${b.line}: ${result.stderr}`);
        assert.deepEqual(result.stdout.trimEnd().split('\n'), b.output, `example at README.md line ${b.line}`);
    });
    const script = [`import { format } from 'node:util';`,
        setImport(`import { load, HEAT_FLOW, TUBE_LAYOUT } from '@ricemath/ht-conv';`),
        'const htconv = await load();', 'const results = []; let current;',
        'console.log = (...a) => { current.push(format(...a)); };',
        ...shared.map(b => `{ current = []; results.push(current);\n${b.code}\n}`),
        'process.stdout.write(JSON.stringify(results));'].join('\n');
    const file = join(work, 'shared.mjs');
    writeFileSync(file, script);
    const result = spawnSync('node', [file], { encoding: 'utf8' });
    assert.equal(result.status, 0, result.stderr);
    const printed = JSON.parse(result.stdout);
    shared.forEach((b, i) => assert.deepEqual(printed[i], b.output, `example at README.md line ${b.line}`));
});

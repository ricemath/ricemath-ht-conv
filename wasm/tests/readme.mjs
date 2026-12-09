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

const SECTIONS = ['# @ricemath/ht-conv', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
    '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];

test('the sections are in the order of the task', () => {
    const found = lines.filter(l => /^#{1,2} /.test(l));
    assert.deepEqual(found, SECTIONS);
});

test('every link starts with https:// and no line names the old repository', () => {
    lines.forEach((line, i) => {
        assert.equal(line.includes('ricemath-ht-conv-rust'), false, `README.md line ${i + 1} names ricemath-ht-conv-rust: ${line}`);
        for (const m of line.matchAll(/\]\(([^)]*)\)|(?<![\w/])(\w+:\/\/[^\s)>]*)/g)) {
            const url = m[1] ?? m[2];
            assert.ok(url.startsWith('https://'), `README.md line ${i + 1}: link "${url}" does not start with https://`);
        }
    });
});

test('the first Node example prints the output of its comments', () => {
    const at = lines.indexOf('## Example (Node)');
    const start = lines.indexOf('```js', at);
    const end = lines.indexOf('```', start + 1);
    assert.ok(start > at && end > start, 'no js block in "## Example (Node)"');
    const code = lines.slice(start + 1, end);
    const expected = code.filter(l => l.startsWith('// ')).map(l => l.slice(3));
    assert.ok(expected.length > 0, 'the example has no expected output comments');
    if (!existsSync(join(js, 'htconv.wasm'))) {
        const built = join(repo, 'target/wasm/ricemath_ht_conv_wasm.wasm');
        if (existsSync(built)) copyFileSync(built, join(js, 'htconv.wasm'));
        else assert.equal(spawnSync('bash', [join(repo, 'wasm/build-npm.sh')], { cwd: repo }).status, 0, 'build-npm.sh failed');
    }
    const source = code.join('\n').replace("'@ricemath/ht-conv'", JSON.stringify(pathToFileURL(join(js, 'htconv.js')).href));
    const file = join(work, 'example.mjs');
    writeFileSync(file, source);
    const result = spawnSync('node', [file], { encoding: 'utf8' });
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(result.stdout.trimEnd().split('\n'), expected);
});

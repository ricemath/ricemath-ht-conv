import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { load, HtconvError } from '../js/htconv.js';
const path = process.env.RICEMATH_HT_CONV_WASM ?? 'target/wasm32-unknown-unknown/release/ricemath_ht_conv_wasm.wasm';
const api = await load(await readFile(path));
const data = await readFile(new URL('../../tests/data/fin/fin.tsv', import.meta.url), 'utf8');
for (const precision of ['f64', 'f32']) {
    test(`Given fin references, when ${precision} runs, then all eight functions meet the Rust bounds`, () => {
        const seen = new Set();
        const round = precision === 'f32' ? Math.fround : x => x;
        const eps = precision === 'f32' ? 2 ** -23 : 2 ** -52;
        for (const line of data.trim().split('\n').filter(l => !l.startsWith('#')).slice(1)) {
            const [name, ...fields] = line.split('\t');
            const [a, b, c, expected, k] = fields.map(Number).map(round);
            const member = name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
            const count = /adiabatic/.test(name) ? (name.startsWith('annular') ? 2 : 1) : (/overall|annular/.test(name) ? 3 : 2);
            const args = [a, b, c].slice(0, count);
            const actual = api[precision][member](...args);
            assert.equal(actual.outOfRange, null);
            assert.ok(Math.abs(actual.value - expected) <= k * eps * Math.abs(expected), `${line}: ${actual.value}`);
            assert.equal(actual.value, api[precision].call(name, args).value);
            seen.add(member);
        }
        assert.equal(seen.size, 8);
        for (const member of seen) {
            const count = /Adiabatic/.test(member) ? (member.startsWith('annular') ? 2 : 1) : (/overall|annular/.test(member) ? 3 : 2);
            assert.throws(() => api[precision][member](...[-1, 2, 0].slice(0, count)), e => e instanceof HtconvError && e.kind === 1);
        }
    });
}

test('Given the wasm guide fin examples, when their plain calls run, then the printed outputs agree', async () => {
    const document = await readFile(new URL('../../docs/wasm.md', import.meta.url), 'utf8');
    const pattern = /```js\nconst value = htconv\.f64\.(\w+)\(([^)]*)\);\nconsole.log\(value.value.toPrecision\(12\)\);\n```\n\n```text\n([^\n]+)\n```/g;
    let count = 0;
    for (const [, member, argumentsText, expected] of document.matchAll(pattern)) {
        assert.equal(api.f64[member](...argumentsText.split(',').map(Number)).value.toPrecision(12), expected);
        count++;
    }
    assert.equal(count, 8);
});

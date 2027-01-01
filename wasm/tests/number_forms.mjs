import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { load, HtconvError } from '../js/htconv.js';
const path = process.env.RICEMATH_HT_CONV_WASM ?? 'target/wasm32-unknown-unknown/release/ricemath_ht_conv_wasm.wasm';
const api = await load(await readFile(path));
const list = (await readFile(new URL('../../docs/number-forms.tsv', import.meta.url), 'utf8')).trim().split('\n').slice(1).map(l => l.split('\t'));
const text = await readFile(new URL('../js/README.md', import.meta.url), 'utf8');
// The section `Number types` only: the function sections name every function.
const page = text.slice(text.indexOf('## Number types'), text.indexOf('## Accuracy'));
const camel = name => name.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const rows = list.filter(r => api.functionNames.includes(r[1]));
/** The exact ratio of a decimal text such as `1e5` or `0.7`. */
function ratioOf(text) {
    const m = /^([0-9]*)\.?([0-9]*)(?:e([-+]?[0-9]+))?$/.exec(text);
    assert.ok(m, text);
    const exp = Number(m[3] ?? 0) - m[2].length;
    const num = BigInt(m[1] + m[2]) * (exp > 0 ? 10n ** BigInt(exp) : 1n);
    return { num, den: exp < 0 ? 10n ** BigInt(-exp) : 1n };
}
/** The numbers of an example, or null when the example has a choice code or a list. */
function numbers(example) {
    const items = example.split(',').map(s => s.trim().replace(/_f64$/, ''));
    return items.every(s => /^[0-9.]+(e[-+]?[0-9]+)?$/.test(s)) ? items : null;
}
/** The functions whose C function has the ratio form: all arguments are real numbers. */
const withRatio = rows.filter(r => r[5] !== '-' && typeof api.f64[`${camel(r[1])}Ratio`] === 'function');
test('Given docs/number-forms.tsv, when the coverage runs, then each form exists or the page names the function', () => {
    assert.ok(rows.length >= 70);
    for (const row of rows) {
        const member = camel(row[1]);
        const f32 = typeof api.f64[`${member}F32`] === 'function';
        const ratio = typeof api.f64[`${member}Ratio`] === 'function';
        assert.equal(f32, row[3] !== '-', `${member}F32`);
        if (row[5] === '-') assert.equal(ratio, false, `${member}Ratio`);
        else assert.ok(ratio || page.includes(`\`${member}\``), `${member}: no ratio form and not on the page`);
    }
    assert.ok(withRatio.length >= 55);
});
test('Given the example of each function, when the F32 form runs, then it equals the f32 function', () => {
    let seen = 0;
    for (const row of rows.filter(r => r[3] !== '-')) {
        const items = numbers(row[8]);
        if (!items) continue;
        const member = camel(row[1]);
        const args = items.map(Number);
        const result = api.f64[`${member}F32`](...args);
        const plain = api.f32[member](...args);
        assert.equal(result.value, plain.value, member);
        assert.equal(result.value, Math.fround(result.value), `${member} is single precision`);
        seen++;
    }
    assert.ok(seen >= 55);
});
test('Given the example of each function, when the Ratio form runs, then it equals the plain function', () => {
    let seen = 0;
    for (const row of withRatio) {
        const items = numbers(row[8]);
        if (!items) continue;
        const member = camel(row[1]);
        const plain = api.f64[member](...items.map(Number));
        const exact = items.map(ratioOf);
        assert.deepEqual(api.f64[`${member}Ratio`](...exact), plain, member);
        const mixed = exact.map((r, i) => (i % 2 === 0 && r.den === 1n ? r.num : r));
        assert.deepEqual(api.f64[`${member}Ratio`](...mixed), plain, `${member} mixed`);
        seen++;
    }
    assert.ok(seen >= 55);
});
test('Given the integer 2^53 + 1, when a Ratio form gets it, then the result is an error', () => {
    assert.throws(() => api.f64.colburnNusseltRatio(2n ** 53n + 1n, 1n), e => e instanceof HtconvError);
    // A { num, den } ratio is rounded one time, as in the C library: 2^53 + 1 over 1 gives the nearest f64.
    assert.equal(api.f64.colburnNusseltRatio({ num: 2n ** 53n + 1n, den: 1n }, 1n).value, api.f64.colburnNusselt(2 ** 53, 1).value);
    assert.equal(api.f64.colburnNusseltRatio(2n ** 53n, 1n).value, api.f64.colburnNusselt(2 ** 53, 1).value);
});
test('Given a denominator of 0 or a bigint beyond 64 bits or a wrong type, when a Ratio form runs, then it throws', () => {
    assert.throws(() => api.f64.colburnNusseltRatio({ num: 1n, den: 0n }, 1n), e => e instanceof HtconvError);
    assert.throws(() => api.f64.colburnNusseltRatio(2n ** 63n, 1n), e => e instanceof HtconvError && e.kind === 100);
    assert.throws(() => api.f64.colburnNusseltRatio(-(2n ** 63n) - 1n, 1n), e => e instanceof HtconvError && e.kind === 100);
    assert.throws(() => api.f64.colburnNusseltRatio(1, 1n), e => e instanceof HtconvError && e.kind === 100);
    assert.throws(() => api.f64.colburnNusseltRatio({ num: 1, den: 2 }, 1n), e => e instanceof HtconvError && e.kind === 100);
    assert.throws(() => api.f64.colburnNusseltRatio(1n), e => e instanceof HtconvError && e.kind === 100);
    assert.equal(api.f64.colburnNusseltRatio(10000n, { num: 7n, den: 10n }).value, api.f64.colburnNusselt(10000, 0.7).value);
});
test('Given a value above the range of f32, when an F32 form runs, then it throws', () => {
    assert.throws(() => api.f64.colburnNusseltF32(1e39, 0.7), e => e instanceof HtconvError);
    assert.throws(() => api.f64.colburnNusseltF32(10000n, 0.7), e => e instanceof HtconvError && e.kind === 100);
    assert.equal(api.f64.colburnNusseltF32(10000.1, 0.7).value, api.f32.colburnNusselt(Math.fround(10000.1), Math.fround(0.7)).value);
});

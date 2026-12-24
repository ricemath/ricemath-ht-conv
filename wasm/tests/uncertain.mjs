// Tests of the measured-input calls of the JavaScript wrapper. Each test name is a Given / When / Then
// sentence; the scenario names are those of the task. Run: node --test wasm/tests/uncertain.mjs
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { load, HtconvError } from '../js/htconv.js';
const path = process.env.RICEMATH_HT_CONV_WASM ?? 'target/wasm32-unknown-unknown/release/ricemath_ht_conv_wasm.wasm';
const api = (await load(await readFile(path))).f64;
const declarations = await readFile(new URL('../js/htconv.d.ts', import.meta.url), 'utf8');
const reference = (await readFile(new URL('../../tests/data/uncertain_reference.tsv', import.meta.url), 'utf8')).trim().split('\n').slice(1);
const camel = name => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
const choiceValue = { to_fluid: 0, from_fluid: 1, aligned: 0, staggered: 1, opposing: 0, assisting: 1 };
/** One reference row as { member, args (plain order, choice inserted), reals (indexes of real inputs), value, gradient }. */
const rows = reference.map(line => {
    const [head, inputs, value, gradient] = line.split('\t');
    const [name, label] = head.split(':');
    const reals = inputs.split(',').map(Number);
    const args = [...reals];
    const reality = reals.map((_, i) => i);
    if (label !== undefined) {
        const choice = choiceValue[label];
        if (name === 'mixed_convection_nusselt') args.push(choice);
        else if (name === 'dittus_boelter_nusselt') args.push(choice);
        else args.unshift(choice);
        if (name !== 'mixed_convection_nusselt' && name !== 'dittus_boelter_nusselt') reality.forEach((_, i) => { reality[i] = i + 1; });
    }
    return { name, member: camel(name), args, reality, value: Number(value), gradient: gradient.split(',').map(Number) };
});
const close = (a, b) => Math.abs(a - b) <= 1e-9 * Math.max(Math.abs(b), 1e-12) + 1e-300;

test('Given plain numbers, when every function runs, then results and the d.ts plain overload first are unchanged', async () => {
    // Feature: Plain JavaScript calls remain unchanged
    for (const r of rows) {
        const plain = api[r.member](...r.args);
        assert.equal(Object.keys(plain).join(), 'value,outOfRange');
        assert.equal(plain.value, api.call(r.name, r.args).value);
    }
    const pkg = JSON.parse(await readFile(new URL('../js/package.json', import.meta.url), 'utf8'));
    assert.equal(pkg.dependencies, undefined);
    const lines = declarations.split('\n').filter(l => /^ {4}\w+\(/.test(l) && !l.startsWith('    call('));
    for (let i = 0; i < lines.length; i++) {
        if (lines[i].endsWith('MeasuredEstimate;')) assert.ok(lines[i - 1].endsWith(': Estimate;') && lines[i - 1].split('(')[0] === lines[i].split('(')[0], lines[i]);
    }
});

test('Given the reference table, when records and mixed numbers run, then value, stdDev and gradient agree', () => {
    // Feature: JavaScript measured calls match the reference
    for (const r of rows) {
        const sdOf = v => Math.abs(v) * 1e-4;
        const plain = api[r.member](...r.args);
        const records = r.args.map((v, i) => (r.reality.includes(i) ? { value: v, stdDev: sdOf(v) } : v));
        const mixed = records.map((v, i) => (typeof v === 'object' && i % 2 === 1 ? v.value : v));
        for (const args of [records, mixed]) {
            const out = api[r.member](...args);
            assert.equal(out.value, plain.value, r.name);
            assert.equal(out.gradient.length, r.gradient.length, r.name);
            out.gradient.forEach((g, k) => assert.ok(close(g, r.gradient[k]) || Math.abs(g - r.gradient[k]) < 1e-12, `${r.name} ${g} ${r.gradient[k]}`));
            assert.ok(close(out.value, r.value), r.name);
        }
    }
});

test('Given independent inputs, when records run, then the variance is the sum of squared weighted deviations', () => {
    // Feature: JavaScript propagates independent inputs
    const out = api.whitakerSphereNusselt({ value: 5000, stdDev: 50 }, { value: 0.9, stdDev: 0.02 }, { value: 1.5, stdDev: 0.1 });
    const sds = [50, 0.02, 0.1];
    const variance = out.gradient.reduce((s, g, k) => s + (g * sds[k]) ** 2, 0);
    assert.ok(close(out.stdDev ** 2, variance));
    const exact = api.whitakerSphereNusselt({ value: 5000, stdDev: 0 }, 0.9, 1.5);
    assert.equal(exact.stdDev, 0);
    const one = api.whitakerSphereNusselt({ value: 5000, stdDev: 50 }, 0.9, 1.5);
    assert.ok(close(one.stdDev, Math.abs(one.gradient[0]) * 50));
});

test('Given bad measurements, when a function runs, then it rejects with the reason', () => {
    // Feature: JavaScript rejects invalid measurements
    for (const stdDev of [-1, Infinity, NaN]) {
        assert.throws(() => api.colburnNusselt(5000, { value: 0.9, stdDev }), e => e instanceof HtconvError && e.kindName === 'bad_std_dev' && e.input === 'pr.stdDev');
    }
    assert.throws(() => api.colburnNusselt(5000, { value: 0.9, stdDev: 0.1, std_dev: 0.1 }), e => e instanceof HtconvError && /correlations/.test(e.reason));
    assert.throws(() => api.colburnNusselt({ value: -1, stdDev: 0.1 }, 0.9), e => e instanceof HtconvError && e.kind === 1);
    assert.throws(() => api.colburnNusselt({ value: 1, stdDev: 0.1 }, 'x'), e => e instanceof HtconvError && e.kind === 100);
    assert.throws(() => api.dittusBoelterNusselt(5000, 0.9, { value: 0, stdDev: 0 }), e => e instanceof HtconvError && e.kind === 100);
});

test('Given an interval that leaves the range, when a function runs, then near_limit is in warnings and console.warn', () => {
    // Feature: JavaScript reports input limits
    const seen = [];
    const original = console.warn;
    console.warn = (...a) => seen.push(a.join(' '));
    try {
        const out = api.colburnNusselt({ value: 10500, stdDev: 400 }, 0.9);
        assert.ok(out.value > 0);
        assert.deepEqual(out.warnings, [{ kind: 'near_limit', input: 're' }]);
        assert.equal(seen.length, 1);
        assert.match(seen[0], /re/);
    } finally { console.warn = original; }
});

test('Given a corner seam, when the function runs, then the full gradient and a finite deviation return', () => {
    // Feature: JavaScript preserves complete corner gradients
    const out = api.annularFinEfficiencyAdiabaticTip({ value: 1, stdDev: 1e-3 }, { value: 1.01, stdDev: 1e-3 });
    assert.equal(out.gradient.length, 2);
    assert.ok(Number.isFinite(out.stdDev) && out.stdDev > 0);
    assert.equal(out.warnings[0]?.kind, 'near_limit');
    const exact = api.annularFinEfficiencyAdiabaticTip({ value: 1, stdDev: 0 }, { value: 2, stdDev: 0 });
    assert.equal(exact.stdDev, 0);
});

test('Given a jump seam, when the only output is unavailable, then the call raises an error naming the reason', () => {
    // Feature: JavaScript isolates jumps
    assert.throws(() => api.horizontalPlateUpperHotNusselt({ value: 1e7, stdDev: 1e5 }), e => e instanceof HtconvError && e.kind === 2 && e.reason.length > 0);
    assert.ok(api.horizontalPlateUpperHotNusselt({ value: 5e6, stdDev: 1e4 }).stdDev > 0);
});

test('Given the user pages, when checked, then the plain call comes first and the guidance comes later', async () => {
    // Feature: JavaScript pages explain measured calls
    for (const [file, heading] of [['../js/README.md', '### Measured inputs'], ['../../docs/wasm.md', '## Measured inputs']]) {
        const page = await readFile(new URL(file, import.meta.url), 'utf8');
        const at = page.indexOf(heading);
        assert.ok(at > 0, `${file} has no section`);
        const intro = page.slice(0, at);
        assert.doesNotMatch(intro.split('## ')[0], /uncertain|stdDev|standard deviation/i, 'plain introduction');
        const section = page.slice(at);
        assert.match(section, /Plain calls do not change|unchanged/);
        assert.match(section, /whitakerSphereNusselt\(5000, 0\.9, 1\.5\)[\s\S]*stdDev: 50/);
        assert.match(section, /independent/);
        assert.match(section, /gradient\[i\] \* gradient\[j\] \* rho\[i\]\[j\]/);
    }
});

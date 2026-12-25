import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { load, HtconvError } from '../js/htconv.js';
const path = process.env.RICEMATH_HT_CONV_WASM ?? 'target/wasm32-unknown-unknown/release/ricemath_ht_conv_wasm.wasm';
const api = await load(await readFile(path));
const data = await readFile(new URL('../../tests/data/phase_change/phase_change.tsv', import.meta.url), 'utf8');
const member = name => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
// Columns of the table: rl rv ml kl cpl hfg st g p1 p2 p3. The plain call takes the used ones.
const pick = {
    rohsenow_heat_flux: v => v.slice(0, 11),
    rohsenow_excess_temperature: v => v.slice(0, 11),
    zuber_critical_heat_flux: v => v.slice(0, 9),
    nusselt_film_thickness: v => v.slice(0, 10),
    nusselt_film_local_coefficient: v => v.slice(0, 10),
    nusselt_film_condensation_plate: v => v.slice(0, 10),
    condensate_flow_per_width: v => [v[8], v[9], v[10], v[5]],
    film_reynolds_number: v => [v[8], v[2]],
    inclined_plate_gravity: v => [v[7], v[8]],
};
for (const precision of ['f64', 'f32']) {
    test(`Given the phase change references, when ${precision} runs, then nine functions meet the Rust bounds`, () => {
        const round = precision === 'f32' ? Math.fround : x => x;
        const eps = precision === 'f32' ? 2 ** -23 : 2 ** -52;
        const seen = new Set();
        for (const line of data.trim().split('\n').filter(l => !l.startsWith('#')).slice(1)) {
            const [name, ...fields] = line.split('\t');
            if (name === 'zuber_large_plate_constant') continue; // not offered: the module has no call without arguments
            const n = fields.map(Number).map(round);
            const [expected, k] = [n[11], n[12]];
            const args = pick[name](n.slice(0, 11));
            const actual = api[precision][member(name)](...args);
            assert.ok(Math.abs(actual.value - expected) <= k * eps * Math.abs(expected), `${line}: ${actual.value}`);
            assert.equal(actual.value, api[precision].call(name, args).value);
            seen.add(name);
        }
        assert.equal(seen.size, 9);
    });
    test(`Given a bad input, when ${precision} runs, then the error is invalid input and the wave flag is set`, () => {
        const w = [960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75];
        assert.throws(() => api[precision].rohsenowHeatFlux(...w, 0.015625, 1, 0), e => e instanceof HtconvError && e.kind === 1);
        assert.throws(() => api[precision].inclinedPlateGravity(9.75, Math.PI / 2), e => e instanceof HtconvError && e.kind === 1);
        // The C library names a range input that is not in its table 'other'; the wave flag is that case.
        assert.equal(api[precision].filmReynoldsNumber(20, 0.25).outOfRange, 'other');
    });
}

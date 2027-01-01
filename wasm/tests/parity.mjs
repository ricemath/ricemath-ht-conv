// Same bits, errors and flags as Rust for the wasm package. Reads the shared Rust corpus
// tests/sverif/generated/rust_parity.tsv (written by tools/sverif/parity.py). No tolerance.
// Run: node wasm/tests/parity.mjs <module.wasm>
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load } from '../js/htconv.js';

const exclusionDoc = await readFile(new URL('../../docs/sverif/parity-wasm-python.md', import.meta.url), 'utf8');
const module = await WebAssembly.compile(await readFile(process.argv[2]));
const m = await load(module), e = m.exports;
const view = new DataView(new ArrayBuffer(8));
const number = hex => { view.setBigUint64(0, BigInt(`0x${hex}`), true); return view.getFloat64(0, true); };
const bits64 = v => { view.setFloat64(0, v, true); return view.getBigUint64(0, true).toString(16); };
const bits32 = v => { view.setFloat32(0, v, true); return view.getUint32(0, true).toString(16); };
const text = (address, at = 0) => {
    const bytes = new Uint8Array(e.memory.buffer, address + at);
    return new TextDecoder().decode(bytes.subarray(0, bytes.indexOf(0)));
};
const corpus = (await readFile(new URL('../../tests/sverif/generated/rust_parity.tsv', import.meta.url), 'utf8')).trim().split('\n').slice(1);
const signatures = await readFile(new URL('../src/lib.rs', import.meta.url), 'utf8');
const inputs = new Map([...signatures.matchAll(/\((\d+), c"\w+", \w+, \w+, \[([^\]]*)\]\)/g)]
    .map(r => [Number(r[1]), r[2].split(', ').filter(a => a.endsWith(': float')).map(a => a.split(':')[0])]));
const table = await readFile(new URL('../src/uncertain_table.inc', import.meta.url), 'utf8');
/** function number -> count of real inputs, from the generated numbered table of the uncertain calls. */
const reals = new Map([...table.matchAll(/\((\d+), \w+, (\d+), \d+, \d+\)/g)].map(r => [Number(r[1]), Number(r[2])]));

// The address is taken first: a call may grow the memory and replace its buffer.
const put = (address, values) => new Float64Array(e.memory.buffer, address, values.length).set(values);
const kindOf = { invalid: 'invalid_input' }; // corpus name -> C kind name
// The C ABI codes nine input names and one 'other' code; a Rust name outside the nine is 'other'.
const coded = new Set(['re', 'pr', 'ra', 're_c', 'viscosity_ratio', 'h_over_l', 'st_over_sl', 'pe', 'gz']);
const flagOf = n => (n === '' || coded.has(n) ? n : 'other');
const seen = new Set(), differences = [];
let compared = 0, excluded = 0;
const detail = () => { const d = e.rm_htconv_wasm_detail_ptr(); const field = text(d, 48); return field === '' ? text(d, 80) : `${field}: ${text(d, 80)}`; };
for (const line of corpus) {
    const [key, ...cases] = line.split('\t');
    const [name, width] = key.split('/');
    // Excluded surfaces (docs/sverif/parity-wasm-python.md): no wasm entry for the constant, the batch
    // calls and the measured `_u` form; the wasm uncertainty call is f64 only and takes no correlation.
    if (name === 'zuber_large_plate_constant' || name.endsWith('_batch') || name.endsWith('_u') ||
        (name.endsWith('_propagate') && width === '32')) { assert.ok(exclusionDoc.includes(`\`${name}\``), `undocumented exclusion: ${name}`); excluded += cases.length; continue; }
    const propagate = name.endsWith('_propagate');
    const plain = propagate ? name.slice(0, -'_propagate'.length) : name;
    const index = m.functionNames.indexOf(plain);
    if (index < 0) { differences.push(`${key}: function missing in wasm and not excluded`); continue; }
    seen.add(key);
    cases.forEach((one, row) => {
        const [args, value, kind, reason, note] = one.split('|');
        const [valueBits, secondBits] = value.split(',');
        let list = args === '' ? [] : args.split(',').map(number);
        try {
            let code, got;
            if (propagate) {
                const mode = list.pop();
                if (mode === 2) { excluded++; return; } // correlation matrix: not offered by wasm
                const n = reals.get(index);
                assert.ok(n !== undefined, 'no uncertain entry');
                const sds = Array.from({ length: n }, (_, i) => (i === 0 && mode === 1 ? -1 : 0.000001));
                put(e.rm_htconv_wasm_args(list.length), list);
                put(e.rm_htconv_wasm_sds(n), sds);
                code = e.rm_htconv_wasm_call_u(index);
                if (code === 0) {
                    const out = new Float64Array(e.memory.buffer, e.rm_htconv_wasm_result_ptr(), e.rm_htconv_wasm_result_len());
                    got = { v: bits64(out[0]), s: bits64(out[1]), flag: (out[2] & 255) === 1 ? 'near_limit' : '', input: inputs.get(index)?.[(out[2] >> 8) - 1] };
                }
            } else {
                put(e.rm_htconv_wasm_args(list.length), list);
                code = width === '32' ? e.rm_htconv_wasm_call_f32(index) : e.rm_htconv_wasm_call(index);
                if (code === 0) {
                    const out = new Float64Array(e.memory.buffer, e.rm_htconv_wasm_result_ptr(), 2);
                    got = { v: (width === '32' ? bits32 : bits64)(out[0]), s: '0',
                        flag: out[1] === 0 ? '' : text(e.rm_htconv_wasm_range_name(out[1])) };
                }
            }
            // The wrapper names statuses 7 and 8 itself (htconv.js); the C kind-name table stops before them.
            const kindName = code === 0 ? 'ok' : ({ 7: 'bad_std_dev', 8: 'bad_correlation' })[code & 255] ?? text(e.rm_htconv_wasm_kind_name(code & 255));
            assert.equal(kindName, kindOf[kind] ?? kind, 'error kind');
            if (code === 0) {
                assert.equal(got.v, valueBits, 'value bits');
                assert.equal(got.s, propagate ? secondBits : '0', 'deviation bits');
                const expectedFlag = propagate ? (note.startsWith('near_limit') ? 'near_limit' : '') : flagOf(note);
                if (propagate && got.input !== undefined) assert.equal(`near_limit:${got.input}`, note, 'warning input');
                assert.equal(got.flag, expectedFlag, 'flag');
            } else {
                assert.equal(detail(), reason, 'error detail');
                if (propagate && note.startsWith('arg:')) assert.equal(`arg:${inputs.get(index)?.[(code >> 8) - 1]}`, note, 'error input');
            }
            compared++;
        } catch (error) { differences.push(`${key} case ${row}: ${error.message}`); }
    });
}
// Every function of the package has rows in both widths, and every propagate entry has f64 rows.
for (const [index, name] of m.functionNames.entries()) {
    for (const width of ['64', '32']) if (!seen.has(`${name}/${width}`)) differences.push(`no rows for ${name}/${width}`);
    if (reals.has(index) && !seen.has(`${name}_propagate/64`)) differences.push(`no uncertain rows for ${name}`);
}
for (const difference of differences.slice(0, 30)) console.error(difference);
assert.equal(differences.length, 0, `${differences.length} differences from the Rust results`);
assert.ok(compared > 10000, `only ${compared} comparisons`);
console.log(`wasm parity: ${compared} results equal Rust, ${excluded} excluded by surface`);

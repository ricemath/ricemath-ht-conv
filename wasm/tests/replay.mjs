import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createInterface } from 'node:readline';
import { load, HtconvError } from '../js/htconv.js';

try {
    const module = await WebAssembly.compile(await readFile(process.argv[2]));
    assert.deepEqual(WebAssembly.Module.imports(module), [], 'module must have no imports');
    const m = await load(module), e = m.exports;
    const buffer = new ArrayBuffer(8), view = new DataView(buffer);
    const number = hex => { view.setBigUint64(0, BigInt(`0x${hex}`), true); return view.getFloat64(0, true); };
    const bits = value => { view.setFloat64(0, value, true); return view.getBigUint64(0, true).toString(16).padStart(16, '0'); };
    const text = address => {
        const bytes = new Uint8Array(e.memory.buffer, address);
        return new TextDecoder().decode(bytes.subarray(0, bytes.indexOf(0)));
    };
    const call = (type, name, args) => {
        const index = m.functionNames.indexOf(name);
        assert.ok(index >= 0, `unknown function ${name}`);
        const address = e.rm_htconv_wasm_args(args.length);
        new Float64Array(e.memory.buffer, address, args.length).set(args);
        const code = type === 'f64' ? e.rm_htconv_wasm_call(index) : e.rm_htconv_wasm_call_f32(index);
        const count = e.rm_htconv_wasm_result_len();
        const values = Array.from(new Float64Array(e.memory.buffer, e.rm_htconv_wasm_result_ptr(), count));
        return { code, values, field: text(e.rm_htconv_wasm_detail_ptr() + 48) };
    };
    let count = 0, end = null;
    const counts = { f64: 0, f32: 0 }, seen = new Set(), differences = [];
    for await (const line of createInterface({ input: process.stdin, crlfDelay: Infinity })) {
        if (line.startsWith('END ')) {
            assert.equal(end, null, 'duplicate END');
            end = Number(line.slice(4));
            continue;
        }
        assert.equal(end, null, 'row after END');
        const [tag, type, name, row, args, status, result, field] = line.split('\t');
        assert.equal(tag, 'R', 'expected R line');
        assert.ok(type === 'f64' || type === 'f32', `unknown type ${type}`);
        count++; counts[type]++; seen.add(name);
        try {
            const actual = call(type, name, args.split(',').map(number));
            assert.equal(actual.code, Number(status), 'status');
            assert.notEqual(actual.code, 100, 'bad dispatch');
            if (actual.code === 0) {
                assert.equal(actual.values.length, 2, 'result count');
                assert.equal(actual.values.map(bits).join(','), result, 'result bits');
            } else {
                assert.equal(actual.values.length, 0, 'error result count');
                assert.equal(actual.field, field === '-' ? '' : field, 'error field');
            }
        } catch (error) { differences.push(`${type} ${name} ${row}: ${error.message}`); }
    }
    for (const difference of differences.slice(0, 20)) console.error(difference);
    assert.equal(differences.length, 0, `${differences.length} fixture differences`);
    assert.equal(count, end, 'END count');
    assert.equal(count, 8052, 'fixture count');
    assert.deepEqual(counts, { f64: 4026, f32: 4026 }, 'precision counts');
    assert.equal(m.functionNames.length, 71, 'function count');
    // This stream contains the original 31 functions; Excel replay covers appended bindings.
    for (const name of m.functionNames.slice(0, 31)) assert.ok(seen.has(name), `no rows for ${name}`);
    for (const type of ["f64", "f32"]) {
        // The forms `NameF32` and `NameRatio` of the f64 object are checked by number_forms.mjs.
        const all = Object.keys(m[type]).filter(member => member !== "call");
        const members = all.filter(member => !(/(F32|Ratio)$/.test(member) && all.includes(member.replace(/(F32|Ratio)$/, ""))));
        assert.equal(members.length, m.functionNames.length);
        for (const member of members) assert.ok(m.functionNames.includes(member.replace(/[A-Z]/g, c => `_${c.toLowerCase()}`)), `missing export ${member}`);
    }
    let checks = 0;
    const cases = [
        ['dittusBoelterNusselt', 'dittus_boelter_nusselt', [1e5, 0.7, 0]],
        ['dittusBoelterNusselt', 'dittus_boelter_nusselt', [1e5, 0.7, 1]],
        ['gnielinskiNusselt', 'gnielinski_nusselt', [1e5, 0.7, 0.02]],
        ['churchillBernsteinCylinderNusselt', 'churchill_bernstein_cylinder_nusselt', [1e4, 0.7]],
        ['zukauskasTubeBankNusselt', 'zukauskas_tube_bank_nusselt', [0, 1e4, 0.7, 0.7, 1]],
        ['zukauskasRowCorrection', 'zukauskas_row_correction', [1, 5]],
        ['cattonVerticalEnclosureNusselt', 'catton_vertical_enclosure_nusselt', [1e6, 0.7, 10]],
    ];
    for (const type of ['f64', 'f32']) for (const [member, name, args] of cases) {
        const named = m[type][member](...args), raw = call(type, name, args);
        assert.deepEqual(named, m[type].call(name, args), `${type} ${member} call`);
        assert.equal(raw.code, 0, `${type} ${member} status`);
        assert.equal(bits(named.value), bits(raw.values[0]), `${type} ${member} bits`);
        assert.equal(named.outOfRange, raw.values[1] === 0 ? null : text(e.rm_htconv_wasm_range_name(raw.values[1])));
        checks++;
    }
    assert.equal(m.f64.colburnNusselt(1e3, 0.7).outOfRange, 're'); checks++;
    const throws = (fn, status, input) => {
        assert.throws(fn, error => error instanceof HtconvError && error.status === status && error.input === input);
        checks++;
    };
    throws(() => m.f64.colburnNusselt(-1, 0.7), 257, 're');
    throws(() => m.f64.dittusBoelterNusselt(1e5, 0.7, 2), 769, 'heat_flow');
    // D5.2, D5.8, D5.11: support items, error fields and malformed calls.
    const support = await import('../js/htconv.js');
    assert.deepEqual(Object.entries(support.KIND), Object.entries({ OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, OUT_OF_RANGE: 3, NULL_POINTER: 4, PANIC: 5, UNKNOWN_ERROR: 6, BAD_CALL: 100 }));
    assert.deepEqual(Object.entries(support.HEAT_FLOW), [['TO_FLUID', 0], ['FROM_FLUID', 1]]);
    assert.deepEqual(Object.entries(support.TUBE_LAYOUT), [['ALIGNED', 0], ['STAGGERED', 1]]);
    for (const type of ['f64', 'f32']) {
        assert.throws(() => m[type].colburnNusselt(-1, 0.7), error => error.kind === 1 && error.kindName === 'invalid_input' && error.position === 0 && error.input === 're' && error.reason.length > 0);
        assert.throws(() => m[type].call('no_such_function', []), error => error.kind === 100 && error.status === 100 && error.position === -1);
        assert.throws(() => m[type].call('colburn_nusselt', [1]), error => error.kind === 100);
        checks += 3;
    }
    const cargo = await readFile(new URL('../../Cargo.toml', import.meta.url), 'utf8');
    assert.equal(m.version, cargo.match(/^version\s*=\s*"([^"]+)"/m)[1]); checks++;
    console.log(`wasm replay: ${count} fixture rows with equal bits (f64 ${counts.f64}, f32 ${counts.f32}), ${checks} wrapper checks`);
} catch (error) {
    console.error(`wasm replay failed: ${error.stack}`);
    process.exitCode = 1;
}

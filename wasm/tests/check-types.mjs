import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import * as api from '../js/htconv.js';

try {
    const source = await readFile(new URL('../js/htconv.js', import.meta.url), 'utf8');
    const declarations = await readFile(new URL('../js/htconv.d.ts', import.meta.url), 'utf8');
    const sorted = values => [...values].sort();
    assert.doesNotMatch(source, /^export\s*(?:\{|default\b)/m, 'unsupported export syntax');
    const exports = [...source.matchAll(/^export\s+(?:async\s+)?(?:function|const|let|class)\s+([A-Za-z_$][\w$]*)/gm)].map(x => x[1]);
    assert.deepEqual(sorted(exports), sorted(Object.keys(api)), 'JavaScript exports');
    const declared = [...declarations.matchAll(/^export\s+(?:declare\s+)?(function|const|let|class|interface|type)\s+([A-Za-z_$][\w$]*)/gm)];
    const values = declared.filter(x => !['interface', 'type'].includes(x[1])).map(x => x[2]);
    assert.deepEqual(sorted(values), sorted(exports), 'declaration value exports');
    const m = await api.load(await readFile(process.argv[2]));
    const members = name => {
        const body = declarations.match(new RegExp(`^export interface ${name}(?: extends \\w+)? \\{([\\s\\S]*?)^\\}`, 'm'));
        assert.ok(body, `missing interface ${name}`);
        return [...new Set([...body[1].matchAll(/^\s+([A-Za-z_$][\w$]*)\s*[:(]/gm)].map(x => x[1]))];
    };
    for (const type of ['f64', 'f32']) {
        const wanted = type === 'f64' ? [...members('Functions'), ...members('WideFunctions')] : members('Functions');
        assert.deepEqual(sorted(wanted), sorted(Object.keys(m[type])), `Functions ${type} members`);
    }
    assert.deepEqual(sorted(members('Htconv')), sorted(Object.keys(m)), 'Htconv members');
    const pkg = JSON.parse(await readFile(new URL('../js/package.json', import.meta.url), 'utf8'));
    assert.equal(pkg.private, undefined, 'package not private');
    assert.equal(pkg.name, '@ricemath/ht-conv', 'package name');
    assert.equal(pkg.type, 'module', 'package type');
    assert.equal(pkg.dependencies, undefined, 'package dependencies');
    console.log(`types check: ${exports.length} exports, ${declared.length} declarations, ${members('Functions').length + members('Htconv').length} members match`);
} catch (error) {
    console.error(`types check failed: ${error.stack}`);
    process.exitCode = 1;
}

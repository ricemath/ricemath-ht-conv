// npm package test: build with wasm/build-npm.sh, `npm pack` wasm/js, install the tarball offline in a
// temporary folder, import @ricemath/ht-conv from there and check load() against the recorded
// fixture results. Run: node --test wasm/tests/package.mjs
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { after, before, test } from 'node:test';

const repo = fileURLToPath(new URL('../../', import.meta.url));
const js = join(repo, 'wasm/js');
const work = mkdtempSync(join(tmpdir(), 'htconv-npm-'));
after(() => rmSync(work, { recursive: true, force: true }));

/** @param {string} command @param {string[]} args @param {string} cwd */
function run(command, args, cwd) {
    const result = spawnSync(command, args, { cwd, encoding: 'utf8', maxBuffer: 64 << 20 });
    assert.equal(result.status, 0, `${command} ${args.join(' ')} failed:\n${result.stderr}`);
    return result.stdout;
}

const bits = value => {
    const view = new DataView(new ArrayBuffer(8));
    view.setFloat64(0, value, true);
    return view.getBigUint64(0, true).toString(16).padStart(16, '0');
};
const number = hex => {
    const view = new DataView(new ArrayBuffer(8));
    view.setBigUint64(0, BigInt(`0x${hex}`), true);
    return view.getFloat64(0, true);
};

let pack, installed, row;
before(() => {
    run('bash', [join(repo, 'wasm/build-npm.sh')], repo);
    // Recorded results: the file the gate writes, else the generator example of the wasm crate.
    const recorded = join(repo, 'target/wasm/fixture_results.tsv');
    const text = existsSync(recorded) ? readFileSync(recorded, 'utf8')
        : run('cargo', ['run', '--locked', '--quiet', '-p', 'ricemath-ht-conv-wasm', '--example', 'fixture_results'], repo);
    const line = text.split('\n').find(l => l.startsWith('R\tf64\t') && l.split('\t')[5] === '0');
    assert.ok(line, 'no f64 fixture row with status 0');
    const [, , name, , args, , result] = line.split('\t');
    row = { name, args: args.split(',').map(number), value: result.split(',')[0] };
    [pack] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', work], js));
    const app = join(work, 'app');
    mkdirSync(app);
    writeFileSync(join(app, 'package.json'), '{"name":"htconv-npm-test","private":true}\n');
    run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', join(work, pack.filename)], app);
    installed = createRequire(join(app, 'package.json')).resolve('@ricemath/ht-conv');
});

test('the build output and the tarball file list follow the "files" list', () => {
    for (const file of ['htconv.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) assert.ok(existsSync(join(js, file)), file);
    const pkg = JSON.parse(readFileSync(join(js, 'package.json'), 'utf8'));
    const paths = pack.files.map(f => f.path).sort();
    assert.ok(paths.includes('htconv.wasm'), 'tarball lists htconv.wasm');
    assert.deepEqual(paths, [...pkg.files, 'package.json'].sort());
});

test('package.json repository, homepage, bugs and version follow the root Cargo.toml', () => {
    const cargo = readFileSync(join(repo, 'Cargo.toml'), 'utf8');
    const crate = cargo.match(/^repository\s*=\s*"([^"]+)"/m);
    assert.ok(crate, 'Cargo.toml: field "repository" is missing');
    const repository = crate[1];
    const crateVersion = cargo.match(/^version\s*=\s*"([^"]+)"/m);
    assert.ok(crateVersion, 'Cargo.toml: field "version" is missing');
    const pkg = JSON.parse(readFileSync(join(js, 'package.json'), 'utf8'));
    assert.equal(pkg.repository?.url, `git+${repository}.git`, 'package.json field "repository.url" must be "git+" + Cargo.toml repository + ".git"');
    assert.equal(pkg.repository?.directory, 'wasm/js', 'package.json field "repository.directory" must be "wasm/js"');
    assert.ok(pkg.homepage?.startsWith(repository), 'package.json field "homepage" must start with the Cargo.toml repository');
    assert.ok(pkg.bugs?.url?.startsWith(repository), 'package.json field "bugs.url" must start with the Cargo.toml repository');
    assert.equal(pkg.version, crateVersion[1], 'package.json field "version" must equal the Cargo.toml version');
});

test('no file of the packed tarball names the old repository ricemath-ht-conv-rust', () => {
    const root = dirname(installed);
    const old = Buffer.from('ricemath-ht-conv-rust');
    for (const entry of pack.files) {
        const file = join(root, entry.path);
        if (!existsSync(file)) continue;
        assert.equal(readFileSync(file).includes(old), false, `tarball file "${entry.path}" names ricemath-ht-conv-rust`);
    }
});

test('load() with no argument loads the packaged .wasm and matches the recorded result', async () => {
    assert.ok(installed.includes(join('node_modules', '@ricemath', 'ht-conv')), installed);
    const { load } = await import(pathToFileURL(installed).href);
    const m = await load();
    assert.equal(bits(m.f64.call(row.name, row.args).value), row.value, `${row.name} bits`);
});

test('load(bytes) still works from the installed package', async () => {
    const { load } = await import(pathToFileURL(installed).href);
    const m = await load(readFileSync(new URL('htconv.wasm', pathToFileURL(installed))));
    assert.equal(bits(m.f64.call(row.name, row.args).value), row.value, `${row.name} bits`);
});

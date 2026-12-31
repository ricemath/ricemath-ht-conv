import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

const base = '48010c87e55d8a7eec11026495d8112d4bb52460';
function gaps(text) {
  return new Set(text.split('\n').filter(line => !line.startsWith('#') && line.includes(':'))
    .flatMap(line => {
      const [name, languages] = line.split(':');
      return languages.trim().split(/\s+/).map(language => `${language}:${name}`);
    }));
}

test('Given the four base gaps, when coverage is checked, then each has an implementation or technical exception', () => {
  const result = spawnSync('python3', ['-I', 'tools/check_language_functions.py'], { encoding: 'utf8', timeout: 10000 });
  assert.equal(result.status, 0, result.stdout + result.stderr);
  const current = gaps(readFileSync('tools/language_gaps.txt', 'utf8'));
  for (const pair of ['excel:zuber_large_plate_constant', 'excel-xll:zuber_large_plate_constant', 'excel-xll:version', 'r:zuber_large_plate_constant']) {
    assert.ok(!current.has(pair), pair);
  }
});

test('Given base gaps, when the regenerated list is compared, then only the four assigned gaps disappear', () => {
  const result = spawnSync('git', ['diff', '--unified=0', base, '--', 'tools/language_gaps.txt'], { encoding: 'utf8', timeout: 10000 });
  assert.equal(result.status, 0, result.stderr);
  const lines = result.stdout.split('\n').filter(line => !line.startsWith('---') && !line.startsWith('+++'));
  const before = gaps(lines.filter(line => line.startsWith('-')).map(line => line.slice(1)).join('\n'));
  const after = gaps(lines.filter(line => line.startsWith('+')).map(line => line.slice(1)).join('\n'));
  assert.deepEqual([...after].filter(pair => !before.has(pair)), []);
  assert.deepEqual([...before].filter(pair => !after.has(pair)).sort(), [
    'excel:zuber_large_plate_constant', 'excel-xll:version',
    'excel-xll:zuber_large_plate_constant', 'r:zuber_large_plate_constant',
  ].sort());
});

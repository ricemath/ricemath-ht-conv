import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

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

test('Given a missing language function, when the checker self-test runs, then the omission is detected', () => {
  const result = spawnSync('python3', ['-I', 'tools/check_language_functions.py', '--self-test'], { encoding: 'utf8', timeout: 10000 });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

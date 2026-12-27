<?php

declare(strict_types=1);

// Each function of the C headers needs a call in the wrapper or a line in not-in-this-package.tsv.
require __DIR__ . '/bootstrap.php';

$names = [];
foreach (glob(repoRoot() . '/capi/include/*.h') ?: [] as $header) {
    $text = preg_replace('~/\*.*?\*/~s', '', (string) file_get_contents($header));
    preg_match_all('/\b(rm_(?:htconv|ht_conv)_\w+)\s*\(/', (string) $text, $found);
    foreach ($found[1] as $name) {
        $names[$name] = true;
    }
}
if ($names === []) {
    fail('no function name found in the C headers');
}

$wrapper = (string) file_get_contents(dirname(__DIR__) . '/src/HtConv.php');
preg_match_all("/'(rm_(?:htconv|ht_conv)_\w+)'/", $wrapper, $wrapped);
$wrapped = array_flip($wrapped[1]);

$excluded = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    if ($line === '' || $line[0] === '#') {
        continue;
    }
    $parts = explode("\t", $line);
    if (count($parts) < 2 || trim($parts[1]) === '') {
        fail("a line of not-in-this-package.tsv has no reason: $line");
    }
    $excluded[$parts[0]] = $parts[1];
}

$missing = [];
foreach (array_keys($names) as $name) {
    if (!isset($wrapped[$name]) && !isset($excluded[$name])) {
        $missing[] = $name;
    }
}
foreach (array_keys($excluded) as $name) {
    if (!isset($names[$name])) {
        $missing[] = "$name (in not-in-this-package.tsv, but not in the headers)";
    }
}
if ($missing !== []) {
    fail('no PHP call and no reason for: ' . implode(', ', $missing));
}
printf("coverage ok: %d functions, %d with a reason to be left out\n", count($names), count($excluded));

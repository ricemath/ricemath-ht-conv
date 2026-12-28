<?php

declare(strict_types=1);

// Run the example of php/README.md and compare its output; check that each call is on the page.
require __DIR__ . '/bootstrap.php';

use RiceMath\HtConv\HtConv;

$page = (string) file_get_contents(repoRoot() . '/php/README.md');
if (!str_contains($page, '<!-- user-page -->') || str_contains($page, 'in preparation')) {
    fail('the page is not a finished user page');
}
if (!preg_match('/```php\n(.*?)\n```/s', $page, $example)) {
    fail('no complete PHP example on the page');
}
if (!preg_match('/Output:\n\n```text\n(.*?)\n```/s', $page, $expected)) {
    fail('no output of the example on the page');
}
$source = str_replace(
    "require_once 'vendor/autoload.php';",
    "require_once '" . dirname(__DIR__) . "/src/autoload.php';",
    $example[1],
);
if ($source === $example[1]) {
    fail('the example does not load the package with vendor/autoload.php');
}
$folder = repoRoot() . '/target/php';
if (!is_dir($folder) && !mkdir($folder, 0777, true)) {
    fail('cannot make target/php');
}
$file = $folder . '/example.php';
file_put_contents($file, $source);
$output = (string) shell_exec(escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=-1 '
    . '-d display_errors=1 ' . escapeshellarg($file) . ' 2>&1');
if (trim($output) !== trim($expected[1])) {
    fail("the output of the example differs:\n$output");
}

$missing = [];
foreach ((new ReflectionClass(HtConv::class))->getMethods(ReflectionMethod::IS_PUBLIC) as $method) {
    $base = preg_replace('/(F32U|F32Propagate|F32|U|Propagate)$/', '', $method->getName());
    if (!str_contains($page, 'HtConv::' . $base . '`')) {
        $missing[$base] = true;
    }
}
if ($missing !== []) {
    fail('not on the page: ' . implode(', ', array_keys($missing)));
}
echo "page ok\n";

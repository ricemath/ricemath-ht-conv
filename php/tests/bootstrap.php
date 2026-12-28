<?php

declare(strict_types=1);

// Shared start of the tests: report every PHP message as a failure.
error_reporting(E_ALL);
set_error_handler(static function (int $level, string $message, string $file, int $line): never {
    fwrite(STDERR, "FAIL: PHP message: $message ($file:$line)\n");
    exit(1);
});

require_once dirname(__DIR__) . '/src/autoload.php';

/** Stop the test with exit code 1. */
function fail(string $message): never
{
    fwrite(STDERR, "FAIL: $message\n");
    exit(1);
}

/** Give the root of the repository. */
function repoRoot(): string
{
    return dirname(__DIR__, 2);
}

/** Read the lines of a data file without comments and header lines. */
function dataRows(string $relative, string $header): array
{
    $lines = file(repoRoot() . '/' . $relative, FILE_IGNORE_NEW_LINES);
    if ($lines === false) {
        fail("cannot read $relative");
    }
    $rows = [];
    foreach ($lines as $line) {
        if ($line === '' || str_starts_with($line, '#') || str_starts_with($line, $header)) {
            continue;
        }
        $rows[] = explode("\t", $line);
    }
    return $rows;
}

/** Make the name of a PHP method from a C name and a precision. */
function methodName(string $snake, bool $f32): string
{
    $name = lcfirst(str_replace('_', '', ucwords($snake, '_')));
    return $f32 ? $name . 'F32' : $name;
}

/** Read a number of a data file. */
function number(string $text): float
{
    return match (strtolower($text)) {
        'inf', '+inf', 'infinity' => INF,
        '-inf', '-infinity' => -INF,
        'nan', '-nan' => NAN,
        default => (float) $text,
    };
}

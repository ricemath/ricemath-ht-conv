<?php

declare(strict_types=1);

// The loader tries RICEMATH_HT_CONV_LIB, then php/lib/, then the system search, and names each place.
require __DIR__ . '/bootstrap.php';

use RiceMath\HtConv\ErrorKind;
use RiceMath\HtConv\HtConv;
use RiceMath\HtConv\HtConvException;
use RiceMath\HtConv\Native;

$library = getenv('RICEMATH_HT_CONV_LIB');
if ($library === false || !is_file($library)) {
    fail('the test needs RICEMATH_HT_CONV_LIB to name the built library');
}
$order = Native::candidates();
if ($order[0] !== $library || $order[1] !== dirname(__DIR__) . '/lib/' . Native::fileName()
    || $order[2] !== Native::fileName()) {
    fail('the order of the places is wrong: ' . implode(', ', $order));
}
$version = HtConv::version();
if ($version === '') {
    fail('no version');
}

// A fresh process with a wrong variable: the exception names every place that it tried.
$php = PHP_BINARY;
$script = 'require ' . var_export(__DIR__ . '/bootstrap.php', true) . ';'
    . 'try { RiceMath\HtConv\HtConv::version(); echo "LOADED"; }'
    . 'catch (RiceMath\HtConv\HtConvException $e) { echo $e->kind->name, "|", $e->getMessage(); }';
$command = escapeshellarg($php) . ' -d ffi.enable=1 -r ' . escapeshellarg($script);
$output = (string) shell_exec('RICEMATH_HT_CONV_LIB=/missing/library.so ' . $command . ' 2>&1');
if ($output === 'LOADED') {
    fail('a missing variable file must not stop the later places only when they exist; the system search found it');
}
if (!str_starts_with($output, ErrorKind::Library->name) || !str_contains($output, '/missing/library.so')
    || !str_contains($output, '/lib/' . Native::fileName())) {
    fail("the error does not name what was tried: $output");
}
echo "loader ok: $version\n";

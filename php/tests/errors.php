<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\HtConv\ErrorKind;
use RiceMath\HtConv\HtConv;
use RiceMath\HtConv\HtConvException;
use RiceMath\HtConv\Measured;

try {
    HtConv::colburnNusselt(-1.0, 0.7);
    fail('no error for a negative re');
} catch (HtConvException $e) {
    if ($e->kind !== ErrorKind::InvalidInput || $e->getCode() !== 257 || $e->field !== 're'
        || $e->reason !== 'must be finite and greater than 0' || $e->set !== 0
        || !str_contains($e->getMessage(), 'InvalidInput')) {
        fail('wrong error fields: ' . $e->getMessage());
    }
}
try {
    HtConv::colburnNusseltF32(NAN, 0.7);
    fail('no error for NaN');
} catch (HtConvException $e) {
    if ($e->kind !== ErrorKind::InvalidInput) {
        fail('NaN: wrong kind');
    }
}
try {
    HtConv::dittusBoelterNusseltPropagate([10000.0, 0.7], [-1.0, 0.01], 0);
    fail('no error for a negative standard deviation');
} catch (HtConvException $e) {
    if ($e->kind !== ErrorKind::BadStdDev) {
        fail('negative standard deviation: wrong kind ' . $e->kind->name);
    }
}
try {
    HtConv::dittusBoelterNusseltPropagate([10000.0, 0.7], [1.0, 0.01], 0, [1.0, 0.0, 0.0]);
    fail('no error for a short matrix');
} catch (HtConvException $e) {
    if ($e->kind !== ErrorKind::BadArgument) {
        fail('short matrix: wrong kind');
    }
}
try {
    HtConv::dittusBoelterNusseltPropagate([10000.0], [1.0], 0);
    fail('no error for a short list');
} catch (HtConvException $e) {
    if ($e->kind !== ErrorKind::BadArgument) {
        fail('short list: wrong kind');
    }
}
try {
    HtConv::colburnNusseltU(new Measured(-1.0, 0.1), new Measured(0.7, 0.01));
    fail('no error for a measured negative re');
} catch (HtConvException $e) {
    if ($e->kind !== ErrorKind::InvalidInput) {
        fail('measured: wrong kind');
    }
}
$bad = HtConv::colburnNusseltPropagate([10000.0, 0.7], [100.0, 0.01], [1.0, 0.0, 0.0, 1.0]);
if (!is_finite($bad->value) || count($bad->gradient) !== 2) {
    fail('propagation with a matrix');
}
$text = HtConv::noteText(257);
if ($text === '' || HtConv::errorKindName(257) !== 'invalid_input' && HtConv::errorKindName(257) === '') {
    fail('note or kind text');
}
if (HtConv::errorKind(257) !== 1) {
    fail('error kind of 257');
}
echo "errors ok\n";

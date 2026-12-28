<?php

declare(strict_types=1);

// Replay the data that the Java tests replay, at the tolerances of the Java tests.
require __DIR__ . '/bootstrap.php';

use RiceMath\HtConv\Estimate;
use RiceMath\HtConv\HtConv;
use RiceMath\HtConv\HtConvException;

const RANGES = ['in', 're', 'pr', 'ra', 're_c', 'viscosity_ratio', 'h_over_l', 'st_over_sl', 'pe', 'gz'];

/** Give the unit of rounding of a precision. */
function eps(bool $f32): float
{
    return $f32 ? 2.0 ** -23 : 2.0 ** -52;
}

/** Call a method of HtConv with arguments; the arguments follow the types of the method. */
function call(string $method, array $args): Estimate|float
{
    return HtConv::$method(...$args);
}

/** Replay tests/fixtures/values.tsv or values_f32.tsv. */
function replayValues(bool $f32): int
{
    $count = 0;
    $file = 'tests/fixtures/values' . ($f32 ? '_f32' : '') . '.tsv';
    foreach (dataRows($file, 'function') as $row) {
        $method = methodName($row[0], $f32);
        $types = (new ReflectionMethod(HtConv::class, $method))->getParameters();
        $args = [];
        $numeric = 2;
        foreach ($types as $i => $param) {
            if ((string) $param->getType() === 'int') {
                if ($row[0] === 'zukauskas_row_correction' && $i === 1) {
                    $args[] = (int) explode('/', $row[1])[1];
                } else {
                    $args[] = str_starts_with($row[1], 'staggered') || $row[1] === 'from_fluid' ? 1 : 0;
                }
            } else {
                $args[] = number($row[$numeric++]);
            }
        }
        try {
            $result = call($method, $args);
            if ($row[7] !== '-') {
                fail("{$row[0]}: expected {$row[7]}");
            }
            $oracle = number($row[8]);
            $tolerance = number($row[11]) * eps($f32) * number($row[10]);
            if (!(abs($result->value - $oracle) <= $tolerance)) {
                fail("{$row[0]} value {$result->value} oracle $oracle");
            }
            $range = $result->outOfRange < count(RANGES) ? RANGES[$result->outOfRange] : 'other';
            if ($row[12] !== $range) {
                fail("{$row[0]} range $range, expected {$row[12]}");
            }
            if ($row[13] !== '-' && !(abs($result->value - number($row[13])) <= $tolerance + abs(number($row[13]) - $oracle))) {
                fail("{$row[0]}: second route differs");
            }
        } catch (HtConvException $e) {
            if ($row[7] === 'NoValue') {
                if ($e->kind->name !== 'NoValue') {
                    fail("{$row[0]}: wrong kind " . $e->kind->name);
                }
            } elseif (!str_starts_with($row[7], 'InvalidInput:') || $e->kind->name !== 'InvalidInput'
                || $e->field !== substr($row[7], strlen('InvalidInput:'))) {
                fail("{$row[0]}: wrong error " . $e->getMessage() . " expected {$row[7]}");
            }
        }
        $count++;
    }
    return $count;
}

/** Replay the fin tables. */
function replayFin(bool $f32): int
{
    $count = 0;
    foreach (['fin.tsv', 'annular_fin.tsv'] as $file) {
        $annular = str_starts_with($file, 'annular');
        foreach (dataRows('tests/data/fin/' . $file, $annular ? 'inner_mr' : 'function') as $row) {
            $name = $annular ? 'annular_fin_efficiency_convective_tip' : $row[0];
            $method = methodName($name, $f32);
            $n = (new ReflectionMethod(HtConv::class, $method))->getNumberOfParameters();
            $args = [];
            for ($i = 0; $i < $n; $i++) {
                $args[] = number($row[$i + ($annular ? 0 : 1)]);
            }
            $actual = call($method, $args)->value;
            $oracle = number($row[$annular ? 3 : 4]);
            $tolerance = $annular ? ($f32 ? 4e-6 : 2e-11) : number($row[5]) * eps($f32);
            if (!(abs($actual - $oracle) <= $tolerance * abs($oracle))) {
                fail("fin: $name " . implode(' ', $row));
            }
            $args[0] = -1.0;
            try {
                call($method, $args);
                fail("fin: no error for $name");
            } catch (HtConvException $e) {
                if ($e->getCode() !== 257) {
                    fail("fin: wrong code for $name");
                }
            }
            $count++;
        }
    }
    return $count;
}

/** Replay the phase change table. */
function replayPhaseChange(bool $f32): int
{
    $eleven = range(0, 10);
    $picks = [
        'rohsenow_heat_flux' => $eleven,
        'rohsenow_excess_temperature' => $eleven,
        'zuber_critical_heat_flux' => array_slice($eleven, 0, 9),
        'nusselt_film_thickness' => array_slice($eleven, 0, 10),
        'nusselt_film_local_coefficient' => array_slice($eleven, 0, 10),
        'nusselt_film_condensation_plate' => array_slice($eleven, 0, 10),
        'condensate_flow_per_width' => [8, 9, 10, 5],
        'film_reynolds_number' => [8, 2],
        'inclined_plate_gravity' => [7, 8],
        'zuber_large_plate_constant' => [],
    ];
    $count = 0;
    foreach (dataRows('tests/data/phase_change/phase_change.tsv', 'function') as $row) {
        $method = methodName($row[0], $f32);
        $args = array_map(static fn (int $p): float => number($row[1 + $p]), $picks[$row[0]]);
        $result = call($method, $args);
        $actual = $result instanceof Estimate ? $result->value : $result;
        $oracle = number($row[12]);
        $tolerance = number($row[13]) * eps($f32);
        if (!(abs($actual - $oracle) <= $tolerance * abs($oracle))) {
            fail('phase change: ' . implode(' ', $row));
        }
        $count++;
    }
    return $count;
}

$total = 0;
foreach ([false, true] as $f32) {
    $label = $f32 ? 'float' : 'double';
    foreach (['values' => 'replayValues', 'fin' => 'replayFin', 'phase change' => 'replayPhaseChange'] as $name => $function) {
        $n = $function($f32);
        if ($n === 0) {
            fail("$name ($label): no row was replayed");
        }
        printf("replay %s (%s): %d rows\n", $name, $label, $n);
        $total += $n;
    }
}
echo "replay ok: $total rows\n";

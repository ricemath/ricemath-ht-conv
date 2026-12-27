<?php

declare(strict_types=1);

namespace RiceMath\HtConv;

/** An input value with its standard deviation. */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev)
    {
    }
}

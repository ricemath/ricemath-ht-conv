<?php

declare(strict_types=1);

namespace RiceMath\HtConv;

/** A result: the value and the code of the first input outside the validity range (0: none). */
final readonly class Estimate
{
    public function __construct(public float $value, public int $outOfRange)
    {
    }
}

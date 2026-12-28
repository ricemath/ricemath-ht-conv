<?php

declare(strict_types=1);

namespace RiceMath\HtConv;

/** A result with a standard deviation and a note (0: nothing to report). */
final readonly class MeasuredOut
{
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public string $noteText,
    ) {
    }
}

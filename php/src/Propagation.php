<?php

declare(strict_types=1);

namespace RiceMath\HtConv;

/** A result of a propagation call: the value, the standard deviation, the note and the gradient. */
final readonly class Propagation
{
    /** @param list<float> $gradient one entry for each input */
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public string $noteText,
        public array $gradient,
    ) {
    }
}

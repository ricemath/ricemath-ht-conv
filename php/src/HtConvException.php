<?php

declare(strict_types=1);

namespace RiceMath\HtConv;

/** The one exception of the package; it holds the fields of the C error detail. */
final class HtConvException extends \RuntimeException
{
    public const DETAIL_EXPECTED = 1;
    public const DETAIL_FOUND = 2;
    public const DETAIL_INDEX = 4;
    public const DETAIL_EXPECTED_VALUE = 8;
    public const DETAIL_FOUND_VALUE = 16;

    /**
     * @param int $set mask of the optional fields that are valid
     * @param int $expected unsigned 64 bit pattern as a PHP integer
     * @param int $found unsigned 64 bit pattern as a PHP integer
     * @param int $index unsigned 64 bit pattern as a PHP integer
     */
    public function __construct(
        public readonly ErrorKind $kind,
        int $code = 0,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
    ) {
        $text = $kind->name;
        if ($field !== '') {
            $text .= ': ' . $field;
        }
        if ($reason !== '') {
            $text .= ': ' . $reason;
        }
        parent::__construct($text, $code);
    }
}

<?php

declare(strict_types=1);

namespace RiceMath\HtConv;

/** The kind of an error. The numbers 1 to 8 are the kinds of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NoValue = 2;
    case OutOfRange = 3;
    case NullPointer = 4;
    case Panic = 5;
    case UnknownError = 6;
    case BadStdDev = 7;
    case BadCorrelation = 8;
    /** An argument of the PHP call is wrong (for example, a list of the wrong length). */
    case BadArgument = 100;
    /** The C library cannot be loaded. */
    case Library = 101;

    /** Give the kind of a C error code (the low 8 bits). */
    public static function fromCode(int $code): self
    {
        return self::tryFrom($code & 255) ?? self::UnknownError;
    }
}

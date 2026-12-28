<?php

declare(strict_types=1);

namespace RiceMath\HtConv;

/** Load the C library and make the calls for the generated class HtConv. */
final class Native
{
    private const LIBRARY = 'libricemath_ht_conv_capi';

    private static ?\FFI $ffi = null;

    private function __construct()
    {
    }

    /** The file name of the library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => self::LIBRARY . '.dylib',
            'Windows' => 'ricemath_ht_conv_capi.dll',
            default => self::LIBRARY . '.so',
        };
    }

    /** The places to try, in order. */
    public static function candidates(): array
    {
        $list = [];
        $env = getenv('RICEMATH_HT_CONV_LIB');
        if ($env !== false && $env !== '') {
            $list[] = $env;
        }
        $list[] = dirname(__DIR__) . '/lib/' . self::fileName();
        $list[] = self::fileName();
        return $list;
    }

    /** Give the FFI object; load the library on the first call. */
    public static function ffi(): \FFI
    {
        if (self::$ffi === null) {
            self::$ffi = self::load();
        }
        return self::$ffi;
    }

    private static function load(): \FFI
    {
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach (self::candidates() as $path) {
            if (str_contains($path, '/') && !is_file($path)) {
                $tried[] = $path . ' (no such file)';
                continue;
            }
            try {
                return \FFI::cdef($declarations, $path);
            } catch (\Throwable $e) {
                $tried[] = $path . ' (' . $e->getMessage() . ')';
            }
        }
        throw new HtConvException(
            ErrorKind::Library,
            0,
            'library',
            'not loaded; tried: ' . implode('; ', $tried)
                . '. Set RICEMATH_HT_CONV_LIB or put the library in php/lib/. '
                . 'Check that ffi.enable is 1 or preload.',
        );
    }

    /** Read a C text that FFI gives as a PHP string or as a character array. */
    private static function string(mixed $text): string
    {
        return is_string($text) ? $text : \FFI::string($text);
    }

    /** Throw the exception that belongs to a status code and an error detail. */
    private static function fail(int $status, \FFI\CData $detail): never
    {
        throw new HtConvException(
            ErrorKind::fromCode($status),
            $status,
            self::string($detail->field),
            self::string($detail->reason),
            $detail->set,
            $detail->expected,
            $detail->found,
            $detail->index,
            $detail->expected_value,
            $detail->found_value,
        );
    }

    /** Call a function that returns a number and cannot fail. */
    public static function plain(string $function, array $args): int|float
    {
        return self::ffi()->{$function}(...$args);
    }

    /** Call a function that returns a static text. */
    public static function text(string $function, array $args): string
    {
        return self::string(self::ffi()->{$function}(...$args));
    }

    /** Call a function with an estimate result. */
    public static function estimate(string $function, string $type, array $args): Estimate
    {
        $ffi = self::ffi();
        $out = $ffi->new($type);
        $detail = $ffi->new('rm_htconv_error_detail');
        $status = $ffi->{$function}(...$args, ...[\FFI::addr($out), \FFI::addr($detail)]);
        if ($status !== 0) {
            self::fail($status, $detail);
        }
        return new Estimate($out->value, $out->out_of_range);
    }

    /** Call a function with measured inputs and a measured result. */
    public static function measured(string $function, bool $f32, array $args): MeasuredOut
    {
        $ffi = self::ffi();
        $suffix = $f32 ? '_f32' : '';
        $keep = [];
        foreach ($args as $i => $arg) {
            if ($arg instanceof Measured) {
                $cell = $ffi->new('rm_measured' . $suffix);
                $cell->value = $arg->value;
                $cell->std_dev = $arg->stdDev;
                $keep[] = $cell;
                $args[$i] = \FFI::addr($cell);
            }
        }
        $out = $ffi->new('rm_measured_out' . $suffix);
        $detail = $ffi->new('rm_htconv_error_detail');
        $status = $ffi->{$function}(...$args, ...[\FFI::addr($out), \FFI::addr($detail)]);
        if ($status !== 0) {
            self::fail($status, $detail);
        }
        return new MeasuredOut($out->value, $out->std_dev, $out->note, self::noteText($out->note));
    }

    /** Give the text of a note. */
    public static function noteText(int $note): string
    {
        return self::string(self::ffi()->rm_ht_conv_note_text($note));
    }

    private static function array(string $type, array $items): \FFI\CData
    {
        $cell = self::ffi()->new($type . '[' . max(1, count($items)) . ']');
        foreach (array_values($items) as $i => $item) {
            $cell[$i] = $item;
        }
        return $cell;
    }

    /**
     * Call a propagation function.
     *
     * @param array $call fixed choices before, fixed choices after, values, standard
     *                    deviations, correlation matrix (row-major list, or null)
     */
    public static function propagate(string $function, bool $f32, int $count, array $call): Propagation
    {
        [$before, $after, $value, $stdDev, $corr] = $call;
        if (count($value) !== $count || count($stdDev) !== $count) {
            throw new HtConvException(
                ErrorKind::BadArgument,
                0,
                'value',
                "needs $count values and $count standard deviations",
            );
        }
        if ($corr !== null && count($corr) !== $count * $count) {
            throw new HtConvException(ErrorKind::BadArgument, 0, 'corr', 'needs a row-major matrix of count squared entries');
        }
        $type = $f32 ? 'float' : 'double';
        $ffi = self::ffi();
        $values = self::array($type, $value);
        $devs = self::array($type, $stdDev);
        $matrix = $corr === null ? null : self::array($type, $corr);
        $outValue = $ffi->new($type);
        $outDev = $ffi->new($type);
        $outNote = $ffi->new('int32_t');
        $grad = self::array($type, array_fill(0, $count, 0.0));
        $detail = $ffi->new('rm_htconv_error_detail');
        $status = $ffi->{$function}(
            ...$before,
            ...[$values, $devs, $matrix, \FFI::addr($outValue), \FFI::addr($outDev), \FFI::addr($outNote), $grad],
            ...$after,
            ...[\FFI::addr($detail)],
        );
        if ($status !== 0) {
            self::fail($status, $detail);
        }
        $gradient = [];
        for ($i = 0; $i < $count; $i++) {
            $gradient[] = $grad[$i];
        }
        return new Propagation($outValue->cdata, $outDev->cdata, $outNote->cdata, self::noteText($outNote->cdata), $gradient);
    }
}

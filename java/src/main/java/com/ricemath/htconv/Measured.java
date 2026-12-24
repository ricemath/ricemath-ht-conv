package com.ricemath.htconv;

/**
 * A measured input: a value with a standard deviation.
 *
 * @param value the nominal value
 * @param stdDev the standard deviation: finite and not negative
 */
public record Measured(double value, double stdDev) {
    /** Checks the standard deviation. */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw new HtConvException(HtConvException.Kind.INVALID_STD_DEV, "std_dev",
                "standard deviation must be finite and not negative", stdDev);
        }
    }

    /**
     * An input with no uncertainty.
     * @param x the value
     * @return x with a zero standard deviation
     */
    public static Measured exact(double x) {
        return new Measured(x, 0.0);
    }
}

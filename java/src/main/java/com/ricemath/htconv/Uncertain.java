package com.ricemath.htconv;

import java.util.List;

/**
 * A result with an uncertainty: available with a value, or unavailable with a reason.
 */
public final class Uncertain {
    private final String output;
    private final double value;
    private final double stdDev;
    private final double[] gradient;
    private final List<Warning> warnings;
    private final String reason;

    private Uncertain(String output, double value, double stdDev, double[] gradient,
                      List<Warning> warnings, String reason) {
        this.output = output;
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        this.warnings = warnings;
        this.reason = reason;
    }

    /**
     * An available result.
     * @param output the output name
     * @param value the value
     * @param stdDev the standard deviation of the value
     * @param gradient the slope for each input, or null
     * @param warnings the warnings
     * @return the result
     */
    public static Uncertain available(String output, double value, double stdDev, double[] gradient,
                                      List<Warning> warnings) {
        return new Uncertain(output, value, stdDev, gradient == null ? null : gradient.clone(),
            List.copyOf(warnings), null);
    }

    /**
     * An unavailable output.
     * @param output the output name
     * @param reason why there is no uncertainty
     * @return the result
     */
    public static Uncertain unavailable(String output, String reason) {
        return new Uncertain(output, Double.NaN, Double.NaN, null, List.of(), reason);
    }

    /** Tells if the output has a value.
     * @return true when available
     */
    public boolean isAvailable() {
        return reason == null;
    }

    private void need() {
        if (reason != null) {
            throw new HtConvException(HtConvException.Kind.NO_VALUE, output, reason, Double.NaN);
        }
    }

    /** Gives the value.
     * @return the value; throws when unavailable
     */
    public double value() {
        need();
        return value;
    }

    /** Gives the standard deviation.
     * @return the standard deviation; throws when unavailable
     */
    public double stdDev() {
        need();
        return stdDev;
    }

    /** Gives the gradient.
     * @return a copy of the gradient, or null when none was asked for; throws when unavailable
     */
    public double[] gradient() {
        need();
        return gradient == null ? null : gradient.clone();
    }

    /** Gives the warnings.
     * @return the warnings, empty when unavailable
     */
    public List<Warning> warnings() {
        return warnings;
    }

    @Override
    public String toString() {
        if (reason != null) {
            return "unavailable: " + output + ": " + reason;
        }
        var sb = new StringBuilder().append(value).append(" +/- ").append(stdDev);
        for (Warning w : warnings) {
            sb.append(" (warning: ").append(w).append(')');
        }
        return sb.toString();
    }
}

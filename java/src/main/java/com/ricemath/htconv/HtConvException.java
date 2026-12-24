package com.ricemath.htconv;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/** An error reported by the C library, copied before the call arena closes. */
public final class HtConvException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    /** C error categories. */
    public enum Kind {
        /** ok. */
        OK,
        /** invalid input. */
        INVALID_INPUT,
        /** no value. */
        NO_VALUE,
        /** out of range. */
        OUT_OF_RANGE,
        /** null pointer. */
        NULL_POINTER,
        /** panic. */
        PANIC,
        /** unknown error. */
        UNKNOWN_ERROR,
        /** bad standard deviation (C status kind 7). */
        INVALID_STD_DEV,
        /** bad correlation matrix (C status kind 8). */
        INVALID_CORRELATION,
        ;
        static Kind fromCode(int code) {
            int kind = code & 255;
            return kind < values().length ? values()[kind] : UNKNOWN_ERROR;
        }
    }
    /** The error category. */
    public final Kind kind;
    /** The full c error code. */
    public final int code;
    /** Valid-field bit mask. */
    public final int set;
    /** Expected unsigned integer, as a bit pattern. */
    public final long expected;
    /** Found unsigned integer, as a bit pattern. */
    public final long found;
    /** Element index, as a bit pattern. */
    public final long index;
    /** Expected numeric value. */
    public final double expectedValue;
    /** Found numeric value. */
    public final double foundValue;
    /** Input field name. */
    public final String field;
    /** Reason for the failure. */
    public final String reason;

    /** Builds an error that the Java layer raises itself.
     * @param kind the category
     * @param field the input or output name
     * @param reason the reason
     * @param foundValue the offending number, or NaN
     */
    HtConvException(Kind kind, String field, String reason, double foundValue) {
        super(kind + ": " + field + ": " + reason);
        this.kind = kind;
        this.code = kind.ordinal();
        this.set = 0;
        this.expected = 0;
        this.found = 0;
        this.index = 0;
        this.expectedValue = Double.NaN;
        this.foundValue = foundValue;
        this.field = field;
        this.reason = reason;
    }

    HtConvException(MemorySegment detail) {
        super(Kind.fromCode(detail.get(ValueLayout.JAVA_INT, 0)) + ": "
            + detail.getString(48) + ": " + detail.getString(80));
        code = detail.get(ValueLayout.JAVA_INT, 0);
        kind = Kind.fromCode(code);
        set = detail.get(ValueLayout.JAVA_INT, 4);
        expected = detail.get(ValueLayout.JAVA_LONG, 8);
        found = detail.get(ValueLayout.JAVA_LONG, 16);
        index = detail.get(ValueLayout.JAVA_LONG, 24);
        expectedValue = detail.get(ValueLayout.JAVA_DOUBLE, 32);
        foundValue = detail.get(ValueLayout.JAVA_DOUBLE, 40);
        field = detail.getString(48);
        reason = detail.getString(80);
    }
}

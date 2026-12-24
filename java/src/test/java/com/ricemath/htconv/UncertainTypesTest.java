package com.ricemath.htconv;

import java.util.List;

/** Acceptance checks of the Java uncertainty types. */
public final class UncertainTypesTest {
    private UncertainTypesTest() { }

    private static void check(boolean ok, String what) {
        if (!ok) throw new AssertionError(what);
    }

    /** Runs the checks.
     * @param args unused
     */
    public static void main(String[] args) {
        // Measured inputs preserve values.
        var m = new Measured(2.5, 0.25);
        check(m.value() == 2.5 && m.stdDev() == 0.25, "measured");
        var e = Measured.exact(7.0);
        check(e.value() == 7.0 && e.stdDev() == 0.0, "exact");
        // Invalid standard deviations are rejected.
        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            try {
                new Measured(1.0, bad);
                throw new AssertionError("accepted " + bad);
            } catch (HtConvException x) {
                check(x.kind == HtConvException.Kind.INVALID_STD_DEV && x.field.equals("std_dev"), "kind");
            }
        }
        // Available results expose warnings.
        var r = Uncertain.available("nu", 10.0, 0.5, new double[] {1.0, 2.0},
            List.of(new Warning("near_limit", "re")));
        check(r.isAvailable() && r.value() == 10.0 && r.stdDev() == 0.5, "available");
        check(r.gradient().length == 2 && r.gradient()[1] == 2.0, "gradient");
        check(r.warnings().size() == 1 && r.warnings().get(0).input().equals("re"), "warnings");
        check(r.toString().contains("near_limit: re"), "toString");
        // Unavailable outputs retain their reason.
        var u = Uncertain.unavailable("eta", "jump");
        check(!u.isAvailable(), "unavailable");
        try {
            u.value();
            throw new AssertionError("read");
        } catch (HtConvException x) {
            check(x.kind == HtConvException.Kind.NO_VALUE && x.field.equals("eta")
                && x.reason.equals("jump"), "reason");
        }
    }
}

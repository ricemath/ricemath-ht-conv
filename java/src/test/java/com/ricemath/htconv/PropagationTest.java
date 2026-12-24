package com.ricemath.htconv;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.util.HashSet;
import java.util.Set;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;

/** Acceptance checks of the Java uncertainty overloads (feature htconv_java_propagation). */
public final class PropagationTest {
    private PropagationTest() { }

    private static void check(boolean ok, String what) {
        if (!ok) throw new AssertionError(what);
    }

    /** Runs the checks.
     * @param args unused
     */
    public static void main(String[] args) {
        // Scenario: All scoped methods accept measured arguments.
        Set<String> propagate = new HashSet<>();
        Set<String> measured = new HashSet<>();
        for (Method m : HtConv.class.getDeclaredMethods()) {
            if (!Modifier.isPublic(m.getModifiers()) || m.getReturnType() != Uncertain.class) continue;
            if (m.getName().endsWith("Propagate")) propagate.add(m.getName());
            else if (m.getParameterTypes().length > 0) measured.add(m.getName());
        }
        check(propagate.size() == 61 && measured.size() == 61, "61 methods: " + propagate.size() + "/" + measured.size());
        for (String p : propagate) {
            check(measured.contains(p.substring(0, p.length() - "Propagate".length())), "overload for " + p);
        }
        var plain = HtConv.colburnNusselt(5e4, 5.0);
        var u = HtConv.colburnNusselt(new Measured(5e4, 2500.0), new Measured(5.0, 0.25));
        check(Double.doubleToRawLongBits(u.value()) == Double.doubleToRawLongBits(plain.value()), "nominal bits");
        // Scenario: Propagation respects correlations and exact inputs.
        double[][] r = {{1.0, 0.5}, {0.5, 1.0}};
        var c = HtConv.colburnNusseltPropagate(new double[] {5e4, 5.0}, new double[] {2500.0, 0.25}, r);
        double[] g = c.gradient();
        double[] s = {2500.0, 0.25};
        double var = 0.0;
        for (int i = 0; i < 2; i++) for (int j = 0; j < 2; j++) var += g[i] * g[j] * s[i] * s[j] * r[i][j];
        check(Math.abs(c.stdDev() - Math.sqrt(var)) <= 1e-12 * c.stdDev(), "correlated variance");
        var ind = HtConv.colburnNusselt(new Measured(5e4, 2500.0), new Measured(5.0, 0.25));
        var id = HtConv.colburnNusseltPropagate(new double[] {5e4, 5.0}, new double[] {2500.0, 0.25}, null);
        check(ind.stdDev() == id.stdDev(), "omitted correlation is identity");
        double[] gi = ind.gradient();
        check(Math.abs(ind.stdDev() - Math.hypot(gi[0] * 2500.0, gi[1] * 0.25)) <= 1e-12 * ind.stdDev(), "independent");
        var ex = HtConv.colburnNusselt(Measured.exact(5e4), new Measured(5.0, 0.25));
        check(Math.abs(ex.stdDev() - Math.abs(ex.gradient()[1] * 0.25)) <= 1e-12 * ex.stdDev(), "exact contributes zero");
        check(HtConv.colburnNusselt(Measured.exact(5e4), Measured.exact(5.0)).stdDev() == 0.0, "all exact");
        // Scenario: Near limits produce one visible warning.
        var count = new AtomicInteger();
        var handler = new Handler() {
            @Override public void publish(LogRecord record) { if (record.getLevel() == Level.WARNING) count.incrementAndGet(); }
            @Override public void flush() { }
            @Override public void close() { }
        };
        var logger = java.util.logging.Logger.getLogger("com.ricemath.htconv");
        logger.addHandler(handler);
        var near = HtConv.colburnNusselt(new Measured(1.05e4, 1000.0), new Measured(0.8, 0.1));
        logger.removeHandler(handler);
        check(count.get() == 1, "one warning, got " + count.get());
        check(near.warnings().size() == 1 && near.warnings().get(0).kind().equals("near_limit"), "warnings()");
        check(near.toString().contains("near_limit"), "toString");
        // Scenario: Native failures retain their context.
        try {
            HtConv.colburnNusselt(new Measured(-1.0, 0.1), new Measured(5.0, 0.1));
            throw new AssertionError("accepted a bad input");
        } catch (HtConvException x) {
            check(x.kind != HtConvException.Kind.OK && !x.field.isEmpty() && !x.reason.isEmpty(), "error context");
        }
        try {
            HtConv.colburnNusseltPropagate(new double[] {5e4, 5.0}, new double[] {1.0, 1.0}, new double[][] {{1.0, 2.0}, {2.0, 1.0}});
            throw new AssertionError("accepted a bad correlation");
        } catch (HtConvException x) {
            check(x.kind == HtConvException.Kind.INVALID_CORRELATION, "correlation kind " + x.kind);
        }
        // Scenario: Corners preserve a consistent gradient.
        var corner = HtConv.hollandsHorizontalEnclosureNusselt(new Measured(1708.0, 85.0));
        check(corner.isAvailable() && corner.stdDev() > 0.0 && corner.gradient().length == 1, "corner");
        // Scenario: Jumps preserve only valid outputs.
        try {
            HtConv.zukauskasCylinderNusselt(new Measured(1000.0, 50.0), new Measured(0.7, 0.0), new Measured(0.7, 0.0));
            throw new AssertionError("a jump gave a value");
        } catch (HtConvException x) {
            check(x.kind == HtConvException.Kind.NO_VALUE, "jump kind " + x.kind);
        }
        // Scenario: Linked inputs use complete side gradients.
        var linked = HtConv.zukauskasCylinderNusselt(new Measured(5e3, 250.0), new Measured(0.7, 0.035), new Measured(0.7, 0.035));
        check(linked.stdDev() > 0.0, "linked");
        System.out.println("PropagationTest ok");
    }
}

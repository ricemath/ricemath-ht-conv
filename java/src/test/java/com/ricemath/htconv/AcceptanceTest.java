package com.ricemath.htconv;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.TreeSet;
import java.util.regex.Pattern;
import javax.tools.ToolProvider;

/** Acceptance checks of plain compatibility, reference replay and the page (feature htconv_java_acceptance). */
public final class AcceptanceTest {
    private AcceptanceTest() { }

    private static void check(boolean ok, String what) {
        if (!ok) throw new AssertionError(what);
    }

    private static String camel(String snake) {
        var out = new StringBuilder();
        boolean up = false;
        for (char c : snake.toCharArray()) {
            if (c == '_') up = true;
            else { out.append(up ? Character.toUpperCase(c) : c); up = false; }
        }
        return out.toString();
    }

    private static boolean plainShape(Method m, Class<?> floating) {
        if (!Modifier.isPublic(m.getModifiers()) || m.getParameterCount() == 0) return false;
        boolean any = false;
        for (Class<?> t : m.getParameterTypes()) {
            if (t == floating) any = true;
            else if (t != int.class) return false;
        }
        return any;
    }

    private static List<Method> plainMethods(Class<?> floating) {
        var list = new ArrayList<Method>();
        for (Method m : HtConv.class.getDeclaredMethods()) {
            if (plainShape(m, floating) && !m.getName().endsWith("Propagate")) list.add(m);
        }
        return list;
    }

    private static int variant(String suffix) {
        return switch (suffix) {
            case "aligned", "to_fluid", "opposing" -> 0;
            case "staggered", "from_fluid", "assisting" -> 1;
            default -> 0;
        };
    }

    private static Method named(String name, boolean propagate) {
        for (Method m : HtConv.class.getDeclaredMethods()) {
            if (!m.getName().equals(name) || !Modifier.isPublic(m.getModifiers())) continue;
            boolean arrays = m.getParameterTypes().length > 0 && m.getParameterTypes()[0] != int.class
                ? m.getParameterTypes()[0] == double[].class
                : m.getParameterCount() > 1 && m.getParameterTypes()[1] == double[].class;
            if (propagate && arrays) return m;
            if (!propagate && plainShape(m, double.class)) return m;
        }
        throw new AssertionError("no method " + name);
    }

    private static Object call(Method m, Object[] args) throws Exception {
        try {
            return m.invoke(null, args);
        } catch (InvocationTargetException e) {
            if (e.getCause() instanceof Exception x) throw x;
            throw e;
        }
    }

    /** Runs the checks.
     * @param args unused
     * @throws Exception if a check fails
     */
    public static void main(String[] args) throws Exception {
        List<String> lines = Files.readAllLines(Path.of("tests/data/uncertain_reference.tsv"));
        // Scenario: Plain double and float calls remain compatible.
        var doubles = plainMethods(double.class);
        var floats = plainMethods(float.class);
        var plainNames = new TreeSet<String>();
        var source = new StringBuilder("import com.ricemath.htconv.HtConv;\npublic final class Fixture {\n"
            + "    static void run() {\n");
        int n = 0;
        for (Method m : doubles) {
            if (m.getReturnType() != HtConv.Estimate.class) continue;
            plainNames.add(m.getName());
            var d = new StringBuilder();
            var f = new StringBuilder();
            for (Class<?> t : m.getParameterTypes()) {
                String sep = d.length() == 0 ? "" : ", ";
                d.append(sep).append(t == int.class ? "0" : "0.5");
                f.append(sep).append(t == int.class ? "0" : "0.5f");
            }
            source.append("        HtConv.Estimate a").append(n).append(" = HtConv.").append(m.getName())
                .append('(').append(d).append(");\n");
            if (m.getParameterTypes().length > 0 && java.util.Arrays.asList(m.getParameterTypes()).contains(double.class)) {
                source.append("        HtConv.EstimateF32 b").append(n).append(" = HtConv.").append(m.getName())
                    .append('(').append(f).append(");\n");
            }
            n++;
        }
        source.append("    }\n}\n");
        check(!floats.isEmpty() && n >= 61, "plain methods found: " + n);
        Path dir = Path.of("target/java-acceptance");
        Files.createDirectories(dir);
        Path file = dir.resolve("Fixture.java");
        Files.writeString(file, source.toString());
        int status = ToolProvider.getSystemJavaCompiler().run(null, null, null, "--release", "22", "-Xlint:all",
            "-Werror", "-cp", Path.of("target/java").toAbsolutePath().toString(), "-d", dir.toString(), file.toString());
        check(status == 0, "plain double and float calls compile without a cast");
        // Scenario: Plain API behavior stays unchanged.
        try {
            HtConv.colburnNusselt(-1.0, 0.7);
            throw new AssertionError("accepted a bad input");
        } catch (HtConvException x) {
            check(x.getMessage().equals("INVALID_INPUT: re: must be finite and greater than 0"), x.getMessage());
        }
        var plain = HtConv.colburnNusselt(5e4, 5.0);
        check(plain.outOfRange() == 0 && Double.isFinite(plain.value()), "plain result");
        // Scenario: Java results match the uncertainty reference.
        int rows = 0;
        var covered = new TreeSet<String>();
        for (String line : lines.subList(1, lines.size())) {
            if (line.isBlank()) continue;
            String[] c = line.split("\t");
            String[] head = c[0].split(":");
            String name = camel(head[0]);
            int code = head.length > 1 ? variant(head[1]) : 0;
            double[] x = java.util.Arrays.stream(c[1].split(",")).mapToDouble(Double::parseDouble).toArray();
            double value = Double.parseDouble(c[2]);
            double[] want = java.util.Arrays.stream(c[3].split(",")).mapToDouble(Double::parseDouble).toArray();
            Method plainM = named(name, false);
            Method propM = named(name + "Propagate", true);
            var pArgs = new Object[plainM.getParameterCount()];
            int k = 0;
            for (int i = 0; i < pArgs.length; i++) {
                pArgs[i] = plainM.getParameterTypes()[i] == int.class ? (Object) code : (Object) x[k++];
            }
            check(k == x.length, name + " input count");
            double plainValue = ((HtConv.Estimate) call(plainM, pArgs)).value();
            double[] sd = new double[x.length];
            double[] zero = new double[x.length];
            for (int i = 0; i < x.length; i++) sd[i] = x[i] * 1e-4;
            var uArgs = new Object[propM.getParameterCount()];
            for (int pass = 0; pass < 2; pass++) {
                int a = 0;
                for (int i = 0; i < uArgs.length; i++) {
                    Class<?> t = propM.getParameterTypes()[i];
                    if (t == int.class) uArgs[i] = code;
                    else if (t == double[].class) uArgs[i] = a++ == 0 ? x : (pass == 0 ? zero : sd);
                    else uArgs[i] = null;
                }
                var u = (Uncertain) call(propM, uArgs);
                check(Double.doubleToRawLongBits(u.value()) == Double.doubleToRawLongBits(plainValue), name + " bits");
                if (pass == 0) {
                    check(u.stdDev() == 0.0, name + " exact");
                    check(Math.abs(u.value() / value - 1.0) < 1e-9, line);
                    double[] g = u.gradient();
                    check(g.length == want.length, name + " gradient length");
                    for (int i = 0; i < g.length; i++) {
                        check(Math.abs(g[i] - want[i]) <= 1e-9 * Math.max(Math.abs(want[i]), 1e-300), line + " g" + i);
                    }
                } else {
                    double sum = 0.0;
                    for (int i = 0; i < want.length; i++) sum += (want[i] * sd[i]) * (want[i] * sd[i]);
                    check(Math.abs(u.stdDev() - Math.sqrt(sum)) <= 1e-8 * Math.sqrt(sum), name + " stdDev " + u.stdDev());
                }
            }
            covered.add(name);
            rows++;
        }
        check(rows == lines.size() - 1 && rows >= 132, "rows replayed: " + rows);
        // Every in-scope method has a replayed row.
        var scoped = new TreeSet<String>();
        for (Method m : HtConv.class.getDeclaredMethods()) {
            if (m.getName().endsWith("Propagate") && Modifier.isPublic(m.getModifiers())) {
                scoped.add(m.getName().substring(0, m.getName().length() - "Propagate".length()));
            }
        }
        check(scoped.equals(covered), "uncovered: " + scoped.removeAll(covered) + scoped);
        // Errors name the reason and the input.
        try {
            HtConv.colburnNusselt(new Measured(-1.0, 0.1), new Measured(5.0, 0.1));
            throw new AssertionError("accepted a bad input");
        } catch (HtConvException x) {
            check(x.field.equals("re") && !x.reason.isEmpty(), "error names input and reason");
        }
        var near = HtConv.colburnNusselt(new Measured(1.05e4, 1000.0), new Measured(0.8, 0.1));
        check(near.warnings().size() == 1 && near.warnings().get(0).kind().equals("near_limit"), "near_limit");
        // Scenario: Documentation introduces plain calls first.
        String page = Files.readString(Path.of("java/README.md"));
        var blocks = Pattern.compile("```java\\n(.*?)\\n```", Pattern.DOTALL).matcher(page);
        check(blocks.find(), "plain example");
        String opening = blocks.group(1).toLowerCase(java.util.Locale.ROOT);
        for (String word : new String[] {"uncertain", "measured", "stddev", "gradient", "propagat"}) {
            check(!opening.contains(word), "opening example has " + word);
        }
        int section = page.indexOf("## Uncertainty propagation");
        check(section > page.indexOf("## Example"), "uncertainty section is later");
        check(blocks.find() && blocks.start() > section, "side-by-side block in the uncertainty section");
        String later = blocks.group(1);
        check(later.contains("HtConv.colburnNusselt(5e4, 5.0)") && later.contains("new Measured("), "side by side");
        check(page.contains("Plain calls do not change."), "plain calls statement");
        System.out.println("AcceptanceTest ok");
    }
}

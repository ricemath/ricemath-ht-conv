package com.ricemath.htconv;

import java.nio.file.Files;
import java.nio.file.Path;
import java.lang.reflect.Method;
import java.util.regex.Pattern;

/** Plain Java acceptance tests, without a test framework. */
public final class BindingTest {
    private BindingTest() { }

    /** Runs header coverage before replay tests.
     * @param args unused
     * @throws Exception if a check fails
     */
    public static void main(String[] args) throws Exception {
        numberFormsCoverage();
        var header = Files.readString(Path.of("capi/include/ricemath_htconv.h"));
        var functions = Pattern.compile("(?:int32_t|const char \\*) (rm_htconv_\\w+)\\(([^;]*)\\);").matcher(header);
        int count = 0;
        while (functions.find()) {
            String c = functions.group(1).substring("rm_htconv_".length());
            // The ratio and i64 forms of this language come with its own task.
            if (deferredNumberForm(functions.group(2))) { count++; continue; }
            boolean f32 = c.endsWith("_f32");
            String base = f32 ? c.substring(0, c.length() - 4) : c;
            String name = camel(base);
            Class<?>[] types = functions.group(2).equals("void") ? new Class<?>[0] :
                java.util.Arrays.stream(functions.group(2).split(", "))
                .filter(p -> !p.contains("*"))
                .map(p -> p.startsWith("double ") ? double.class : p.startsWith("float ") ? float.class : int.class)
                .toArray(Class<?>[]::new);
            // The integer-only f32 correction cannot be a return-type overload.
            if (f32 && base.equals("zukauskas_row_correction")) name += "F32";
            Method method = HtConv.class.getMethod(name, types);
            if (!java.lang.reflect.Modifier.isStatic(method.getModifiers())) throw new AssertionError(c);
            count++;
        }
        if (count < 3) throw new AssertionError("header parser found no API");
        if (count != header.split("int32_t rm_htconv_", -1).length - 1 + 2)
            throw new AssertionError("unparsed header function");
        System.out.println("Java header coverage: " + count + " functions");
        replay(false);
        replay(true);
        errors();
        finReplay();
        phaseChangeReplay();
        if (System.getProperty("ricemath.ht-conv.lib") != null) directC(header);
        try (var pool = java.util.concurrent.Executors.newFixedThreadPool(4)) {
            var barrier = new java.util.concurrent.CyclicBarrier(4);
            var jobs = new java.util.ArrayList<java.util.concurrent.Future<?>>();
            for (int i = 0; i < 4; i++) jobs.add(pool.submit(() -> {
                barrier.await();
                for (int j = 0; j < 100; j++) {
                    if (HtConv.colburnNusselt(10000.0, 0.7).value() != HtConv.colburnNusselt(10000.0, 0.7).value())
                        throw new AssertionError("concurrent result");
                    errors();
                }
                return null;
            }));
            for (var job : jobs) job.get(30, java.util.concurrent.TimeUnit.SECONDS);
        }
        if (HtConv.version().isBlank() || HtConv.errorKind(257) != HtConvException.Kind.INVALID_INPUT
            || !HtConv.errorKindName(257).equals("invalid_input")) throw new AssertionError("metadata");
        System.out.println("Java errors, C comparisons, metadata and four threads: PASS");
    }

    static void finReplay() throws Exception {
        if (HtConv.straightFinEfficiencyAdiabaticTip(0.0).value() != 1) throw new AssertionError("straight_fin_efficiency_adiabatic_tip");
        if (HtConv.straightFinEfficiencyAdiabaticTip(0.0f).value() != 1) throw new AssertionError("straight_fin_efficiency_adiabatic_tip");
        if (HtConv.straightFinEfficiencyConvectiveTip(0.0, 0.0).value() != 1) throw new AssertionError("straight_fin_efficiency_convective_tip");
        if (HtConv.straightFinEfficiencyConvectiveTip(0.0f, 0.0f).value() != 1) throw new AssertionError("straight_fin_efficiency_convective_tip");
        if (HtConv.pinFinEfficiencyAdiabaticTip(0.0).value() != 1) throw new AssertionError("pin_fin_efficiency_adiabatic_tip");
        if (HtConv.pinFinEfficiencyAdiabaticTip(0.0f).value() != 1) throw new AssertionError("pin_fin_efficiency_adiabatic_tip");
        if (HtConv.pinFinEfficiencyConvectiveTip(0.0, 0.0).value() != 1) throw new AssertionError("pin_fin_efficiency_convective_tip");
        if (HtConv.pinFinEfficiencyConvectiveTip(0.0f, 0.0f).value() != 1) throw new AssertionError("pin_fin_efficiency_convective_tip");
        if (HtConv.correctedFinLength(1.0, 1.0).value() != 2) throw new AssertionError("corrected_fin_length");
        if (HtConv.correctedFinLength(1.0f, 1.0f).value() != 2) throw new AssertionError("corrected_fin_length");
        if (HtConv.overallSurfaceEfficiency(0.5, 1.0, 2.0).value() != 0.75) throw new AssertionError("overall_surface_efficiency");
        if (HtConv.overallSurfaceEfficiency(0.5f, 1.0f, 2.0f).value() != 0.75) throw new AssertionError("overall_surface_efficiency");
        if (HtConv.annularFinEfficiencyAdiabaticTip(1.0, 1.0).value() != 1) throw new AssertionError("annular_fin_efficiency_adiabatic_tip");
        if (HtConv.annularFinEfficiencyAdiabaticTip(1.0f, 1.0f).value() != 1) throw new AssertionError("annular_fin_efficiency_adiabatic_tip");
        if (HtConv.annularFinEfficiencyConvectiveTip(1.0, 1.0, 1.0).value() != 1) throw new AssertionError("annular_fin_efficiency_convective_tip");
        if (HtConv.annularFinEfficiencyConvectiveTip(1.0f, 1.0f, 1.0f).value() != 1) throw new AssertionError("annular_fin_efficiency_convective_tip");

        for (boolean f32 : new boolean[]{false, true}) {
            int count = 0;
            for (String file : new String[]{"fin.tsv", "annular_fin.tsv"}) {
                for (String line : Files.readAllLines(Path.of("tests/data/fin/" + file))) {
                    if (line.startsWith("#") || line.startsWith("function") || line.startsWith("inner_mr")) continue;
                    String[] row = line.split("\t");
                    boolean annular = file.startsWith("annular");
                    String name = annular ? "annular_fin_efficiency_convective_tip" : row[0];
                    Method method = java.util.Arrays.stream(HtConv.class.getMethods())
                        .filter(m -> m.getName().equals(camel(name)))
                        .filter(m -> m.getReturnType() == (f32 ? HtConv.EstimateF32.class : HtConv.Estimate.class))
                        .findFirst().orElseThrow();
                    Object[] values = new Object[method.getParameterCount()];
                    for (int i = 0; i < values.length; i++) {
                        double v = Double.parseDouble(row[i + (annular ? 0 : 1)]);
                        if (f32) values[i] = (float) v; else values[i] = v;
                    }
                    Object result = method.invoke(null, values);
                    double actual = result instanceof HtConv.Estimate e ? e.value() : ((HtConv.EstimateF32) result).value();
                    double oracle = Double.parseDouble(row[annular ? 3 : 4]);
                    double tolerance = annular ? (f32 ? 4e-6 : 2e-11) : Double.parseDouble(row[5]) * Math.scalb(1.0, f32 ? -23 : -52);
                    if (!(Math.abs(actual - oracle) <= tolerance * Math.abs(oracle))) throw new AssertionError(line);
                    if (f32) values[0] = -1.0f; else values[0] = -1.0;
                    try { method.invoke(null, values); throw new AssertionError("missing fin error"); }
                    catch (java.lang.reflect.InvocationTargetException e) {
                        if (!(e.getCause() instanceof HtConvException error) || error.code != 257) throw e;
                    }
                    count++;
                }
            }
            if (count < 110) throw new AssertionError("incomplete fin replay");
            System.out.println("Java fin " + (f32 ? "f32" : "f64") + " references: " + count);
        }
    }

    static void phaseChangeReplay() throws Exception {
        java.util.Map<String, int[]> picks = new java.util.HashMap<>();
        int[] eleven = {0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10};
        picks.put("rohsenow_heat_flux", eleven);
        picks.put("rohsenow_excess_temperature", eleven);
        picks.put("zuber_critical_heat_flux", java.util.Arrays.copyOf(eleven, 9));
        for (String f : new String[]{"nusselt_film_thickness", "nusselt_film_local_coefficient", "nusselt_film_condensation_plate"})
            picks.put(f, java.util.Arrays.copyOf(eleven, 10));
        picks.put("condensate_flow_per_width", new int[]{8, 9, 10, 5});
        picks.put("film_reynolds_number", new int[]{8, 2});
        picks.put("inclined_plate_gravity", new int[]{7, 8});
        picks.put("zuber_large_plate_constant", new int[]{});
        for (boolean f32 : new boolean[]{false, true}) {
            int count = 0;
            for (String line : Files.readAllLines(Path.of("tests/data/phase_change/phase_change.tsv"))) {
                if (line.startsWith("#") || line.startsWith("function")) continue;
                String[] row = line.split("\t");
                int[] pick = picks.get(row[0]);
                StringBuilder camel = new StringBuilder();
                for (String part : row[0].split("_")) camel.append(camel.length() == 0 ? part : Character.toUpperCase(part.charAt(0)) + part.substring(1));
                String name = camel.toString();
                Method method = null;
                Object[] values = new Object[pick.length];
                for (int i = 0; i < pick.length; i++) {
                    double v = Double.parseDouble(row[1 + pick[i]]);
                    values[i] = f32 ? (Object) (float) v : (Object) v;
                }
                Class<?>[] types = new Class<?>[pick.length];
                java.util.Arrays.fill(types, f32 ? float.class : double.class);
                double actual;
                if (row[0].equals("zuber_large_plate_constant")) {
                    actual = f32 ? HtConv.zuberLargePlateConstantF32() : HtConv.zuberLargePlateConstant();
                } else {
                    method = HtConv.class.getMethod(name, types);
                    Object result = method.invoke(null, values);
                    actual = result instanceof HtConv.Estimate e ? e.value() : ((HtConv.EstimateF32) result).value();
                }
                double oracle = Double.parseDouble(row[12]);
                double tolerance = Double.parseDouble(row[13]) * Math.scalb(1.0, f32 ? -23 : -52);
                if (!(Math.abs(actual - oracle) <= tolerance * Math.abs(oracle))) throw new AssertionError(line);
                count++;
            }
            if (count < 90) throw new AssertionError("incomplete phase change replay");
            System.out.println("Java phase change " + (f32 ? "f32" : "f64") + " references: " + count);
        }
        try {
            HtConv.rohsenowHeatFlux(960.0, 0.5, 0.000244140625, 0.625, 4224.0, 2257000.0, 0.0625, 9.75, 0.015625, 1.0, -1.0);
            throw new AssertionError("missing phase change error");
        } catch (HtConvException e) {
            if (e.kind != HtConvException.Kind.INVALID_INPUT) throw new AssertionError(e);
        }
        try {
            HtConv.inclinedPlateGravity(9.75f, 2.0f);
            throw new AssertionError("missing inclined plate error");
        } catch (HtConvException e) {
            if (e.kind != HtConvException.Kind.INVALID_INPUT) throw new AssertionError(e);
        }
    }

    static void errors() {
        try { HtConv.colburnNusselt(-1.0, 0.7); throw new AssertionError("missing error"); }
        catch (HtConvException e) {
            if (e.kind != HtConvException.Kind.INVALID_INPUT || e.code != 257
                || !e.field.equals("re") || !e.reason.equals("must be finite and greater than 0")
                || !e.getMessage().contains("INVALID_INPUT") || e.set != 0
                || e.expected != 0 || e.found != 0 || e.index != 0
                || e.expectedValue != 0 || e.foundValue != 0) throw new AssertionError(e);
        }
    }

    static void replay(boolean f32) throws Exception {
        int count = 0;
        for (String line : Files.readAllLines(Path.of("tests/fixtures/values" + (f32 ? "_f32" : "") + ".tsv"))) {
            if (line.startsWith("#") || line.startsWith("function")) continue;
            String[] row = line.split("\\t");
            String name = camel(row[0]);
            if (f32 && row[0].equals("zukauskas_row_correction")) name += "F32";
            String target = name;
            Method method = java.util.Arrays.stream(HtConv.class.getMethods())
                .filter(m -> m.getName().equals(target))
                .filter(m -> m.getReturnType() == (f32 ? HtConv.EstimateF32.class : HtConv.Estimate.class))
                .findFirst().orElseThrow();
            Object[] args = new Object[method.getParameterCount()];
            int numeric = 2;
            for (int i = 0; i < args.length; i++) {
                Class<?> type = method.getParameterTypes()[i];
                if (type == int.class) {
                    if (row[0].equals("zukauskas_row_correction") && i == 1)
                        args[i] = Integer.parseUnsignedInt(row[1].split("/")[1]);
                    else args[i] = row[1].startsWith("staggered") || row[1].equals("from_fluid") ? 1 : 0;
                } else {
                    double value = Double.parseDouble(row[numeric++].replace("inf", "Infinity").replace("nan", "NaN"));
                    if (type == float.class) args[i] = (float) value;
                    else args[i] = value;
                }
            }
            try {
                Object estimate = method.invoke(null, args);
                if (!row[7].equals("-")) throw new AssertionError("expected " + row[7]);
                double value;
                int range;
                if (estimate instanceof HtConv.Estimate e) { value = e.value(); range = e.outOfRange(); }
                else { var e = (HtConv.EstimateF32) estimate; value = e.value(); range = e.outOfRange(); }
                double oracle = Double.parseDouble(row[8]);
                double tolerance = Double.parseDouble(row[11]) * Math.scalb(1.0, f32 ? -23 : -52)
                    * Double.parseDouble(row[10]);
                if (!(Math.abs(value - oracle) <= tolerance))
                    throw new AssertionError(row[0] + " value " + value + " oracle " + oracle);
                String[] ranges = {"in", "re", "pr", "ra", "re_c", "viscosity_ratio", "h_over_l", "st_over_sl", "pe", "gz"};
                if (!row[12].equals(range < ranges.length ? ranges[range] : "other"))
                    throw new AssertionError(row[0] + " range " + range);
                if (!row[13].equals("-") && !(Math.abs(value - Double.parseDouble(row[13]))
                    <= tolerance + Math.abs(Double.parseDouble(row[13]) - oracle)))
                    throw new AssertionError("route X");
            } catch (java.lang.reflect.InvocationTargetException wrapped) {
                if (!(wrapped.getCause() instanceof HtConvException e)) throw wrapped;
                if (row[7].equals("NoValue")) {
                    if (e.kind != HtConvException.Kind.NO_VALUE) throw new AssertionError(e);
                } else if (!row[7].startsWith("InvalidInput:") || e.kind != HtConvException.Kind.INVALID_INPUT
                    || !e.field.equals(row[7].substring("InvalidInput:".length()))) throw new AssertionError(e);
            }
            count++;
        }
        if (count != 4026) throw new AssertionError("incomplete replay " + count);
        System.out.println("Java " + (f32 ? "f32" : "f64") + " replay: " + count + " rows");
    }

    // The integer and ratio forms of this language come with its own task.
    static boolean deferredNumberForm(String parameters) {
        return parameters.contains("rm_ratio") || parameters.contains("int64_t ");
    }

    static void numberFormsCoverage() {
        if (!deferredNumberForm("rm_ratio re, rm_htconv_estimate *out")
            || !deferredNumberForm("int64_t re, rm_htconv_estimate *out")
            || deferredNumberForm("double diameter_ratio, rm_htconv_estimate *out")
            || deferredNumberForm("float re, rm_htconv_estimate_f32 *out")
            || deferredNumberForm("uint32_t rows, rm_htconv_estimate *out"))
            throw new AssertionError("number-form coverage must preserve ordinary wrappers");
    }

    // Independent FFM calls compare header signatures and full result/error data for every wrapper.
    @SuppressWarnings("restricted")
    static void directC(String header) throws Exception {
        var functions = Pattern.compile("int32_t (rm_htconv_\\w+)\\(([^;]*)\\);").matcher(header);
        long expectedComparisons = 2 * functions.results()
            .filter(f -> f.group(2).contains("estimate") && !deferredNumberForm(f.group(2)))
            .count();
        functions.reset();
        var linker = java.lang.foreign.Linker.nativeLinker();
        var lookup = java.lang.foreign.SymbolLookup.libraryLookup(
            Path.of(System.getProperty("ricemath.ht-conv.lib")), java.lang.foreign.Arena.global());
        int count = 0;
        while (functions.find()) {
            if (!functions.group(2).contains("estimate") || deferredNumberForm(functions.group(2))) continue;
            String c = functions.group(1).substring(10);
            boolean f32 = c.endsWith("_f32");
            String base = f32 ? c.substring(0, c.length() - 4) : c;
            String name = camel(base) + (f32 && base.equals("zukauskas_row_correction") ? "F32" : "");
            String[] params = functions.group(2).split(", ");
            Class<?>[] types = new Class<?>[params.length - 2];
            Object[] args = new Object[types.length];
            for (int i = 0; i < args.length; i++) {
                types[i] = params[i].startsWith("float ") ? float.class : params[i].startsWith("double ") ? double.class : int.class;
                if (types[i] == int.class) args[i] = params[i].contains("rows") ? 4 : 0;
                else if (types[i] == float.class) args[i] = 2.0f;
                else args[i] = 2.0;
            }
            Method method = HtConv.class.getMethod(name, types);
            for (boolean invalid : new boolean[]{false, true}) {
                Object[] probe = args.clone();
                if (invalid) {
                    if (types[0] == float.class) probe[0] = Float.NaN;
                    else if (types[0] == double.class) probe[0] = Double.NaN;
                    else probe[0] = -1;
                }
                try (var arena = java.lang.foreign.Arena.ofConfined()) {
                    var out = arena.allocate(16, 8);
                    var detail = arena.allocate(208, 8);
                    var layouts = new java.lang.foreign.MemoryLayout[params.length];
                    for (int i = 0; i < args.length; i++) layouts[i] = types[i] == float.class ? java.lang.foreign.ValueLayout.JAVA_FLOAT :
                        types[i] == double.class ? java.lang.foreign.ValueLayout.JAVA_DOUBLE : java.lang.foreign.ValueLayout.JAVA_INT;
                    layouts[args.length] = java.lang.foreign.ValueLayout.ADDRESS;
                    layouts[args.length + 1] = java.lang.foreign.ValueLayout.ADDRESS;
                    var raw = java.util.Arrays.copyOf(probe, params.length);
                    raw[args.length] = out; raw[args.length + 1] = detail;
                    int code;
                    try { code = (Integer) linker.downcallHandle(lookup.find(functions.group(1)).orElseThrow(),
                        java.lang.foreign.FunctionDescriptor.of(java.lang.foreign.ValueLayout.JAVA_INT, layouts)).invokeWithArguments(raw); }
                    catch (Throwable e) { throw new AssertionError(e); }
                    try {
                        Object result = method.invoke(null, probe);
                        if (code != 0) throw new AssertionError("expected C error " + code);
                        double value = result instanceof HtConv.Estimate e ? e.value() : ((HtConv.EstimateF32) result).value();
                        double expected = f32 ? out.get(java.lang.foreign.ValueLayout.JAVA_FLOAT, 0) : out.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 0);
                        int range = result instanceof HtConv.Estimate e ? e.outOfRange() : ((HtConv.EstimateF32) result).outOfRange();
                        if (Double.doubleToRawLongBits(value) != Double.doubleToRawLongBits(expected)
                            || range != out.get(java.lang.foreign.ValueLayout.JAVA_INT, f32 ? 4 : 8)) throw new AssertionError(c);
                    } catch (java.lang.reflect.InvocationTargetException e) {
                        if (!(e.getCause() instanceof HtConvException error) || error.code != code
                            || error.set != detail.get(java.lang.foreign.ValueLayout.JAVA_INT, 4)
                            || error.expected != detail.get(java.lang.foreign.ValueLayout.JAVA_LONG, 8)
                            || error.found != detail.get(java.lang.foreign.ValueLayout.JAVA_LONG, 16)
                            || error.index != detail.get(java.lang.foreign.ValueLayout.JAVA_LONG, 24)
                            || error.expectedValue != detail.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 32)
                            || error.foundValue != detail.get(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 40)
                            || !error.field.equals(detail.getString(48)) || !error.reason.equals(detail.getString(80)))
                            throw new AssertionError(c, e);
                    }
                }
                count++;
            }
        }
        if (expectedComparisons == 0 || count != expectedComparisons)
            throw new AssertionError("C comparisons: " + count + ", expected " + expectedComparisons);
        System.out.println("Java direct C comparisons: " + count);
    }

    static String camel(String name) {
        StringBuilder result = new StringBuilder();
        boolean upper = false;
        for (char c : name.toCharArray()) {
            if (c == '_') upper = true;
            else { result.append(upper ? Character.toUpperCase(c) : c); upper = false; }
        }
        return result.toString();
    }
}

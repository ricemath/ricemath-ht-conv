package com.ricemath.htconv;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Convection correlations over the C library. All groups are dimensionless unless documented otherwise.
 * Each calculation owns a confined arena and is safe for concurrent calls.
 */
public final class HtConv {
    private HtConv() { }
    private static final SymbolLookup LIBRARY = load();
    private static final Linker LINKER = Linker.nativeLinker();

    /** A double precision result.
     * @param value the computed value
     * @param outOfRange zero for in range, otherwise the C range code
     */
    public record Estimate(double value, int outOfRange) { }

    /** A single precision result.
     * @param value the computed value
     * @param outOfRange zero for in range, otherwise the C range code
     */
    public record EstimateF32(float value, int outOfRange) { }

    // Restricted FFM access is required at this native boundary; the gate enables native access.
    @SuppressWarnings("restricted")
    private static SymbolLookup load() {
        String file = System.mapLibraryName("ricemath_ht_conv_capi");
        List<Throwable> failures = new ArrayList<>();
        String[] configured = {System.getProperty("ricemath.ht-conv.lib"), System.getenv("RICEMATH_HT_CONV_LIB")};
        for (String path : configured) {
            if (path != null && !path.isBlank()) {
                try { return SymbolLookup.libraryLookup(Path.of(path).toAbsolutePath(), Arena.global()); }
                catch (IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e); }
            }
        }
        String os = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT);
        os = os.startsWith("windows") ? "windows" : os.startsWith("mac") ? "macos" : os;
        String arch = System.getProperty("os.arch").toLowerCase(java.util.Locale.ROOT);
        arch = arch.equals("amd64") ? "x86_64" : arch.equals("arm64") ? "aarch64" : arch;
        String platform = os + "-" + arch;
        try (var resource = HtConv.class.getResourceAsStream("/native/" + platform + "/" + file)) {
            if (resource != null) {
                Path directory = Files.createTempDirectory("ricemath-htconv-");
                Path extracted = directory.resolve(file);
                Arena arena = Arena.ofShared();
                try {
                    Files.copy(resource, extracted);
                    SymbolLookup lookup = SymbolLookup.libraryLookup(extracted, arena);
                    Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                        // Close first so Windows can remove the loaded DLL.
                        arena.close();
                        deleteExtracted(extracted, directory);
                    }, "ricemath-htconv-cleanup"));
                    return lookup;
                } catch (IOException | RuntimeException | UnsatisfiedLinkError e) {
                    arena.close();
                    deleteExtracted(extracted, directory);
                    throw e;
                }
            }
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e); }
        try { return SymbolLookup.libraryLookup(file, Arena.global()); }
        catch (IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e); }
        for (String directory : System.getProperty("java.library.path", "").split(java.io.File.pathSeparator)) {
            try { return SymbolLookup.libraryLookup(Path.of(directory, file).toAbsolutePath(), Arena.global()); }
            catch (IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e); }
        }
        UnsatisfiedLinkError error = new UnsatisfiedLinkError("Cannot load " + file + " for platform " + platform
            + "; set -Dricemath.ht-conv.lib=/path/" + file + " or RICEMATH_HT_CONV_LIB");
        failures.forEach(error::addSuppressed);
        throw error;
    }

    private static void deleteExtracted(Path file, Path directory) {
        try {
            Files.deleteIfExists(file);
            Files.deleteIfExists(directory);
        } catch (IOException e) {
            // Retry at VM shutdown if an external handle temporarily holds the file.
            directory.toFile().deleteOnExit();
            file.toFile().deleteOnExit();
        }
    }

    // Restricted FFM access is required at this native boundary; the gate enables native access.
    @SuppressWarnings("restricted")
    private static MethodHandle handle(String name, java.lang.foreign.MemoryLayout result,
                                       java.lang.foreign.MemoryLayout... arguments) {
        return LINKER.downcallHandle(LIBRARY.find("rm_htconv_" + name).orElseThrow(
            () -> new UnsatisfiedLinkError("Missing C function rm_htconv_" + name)),
            FunctionDescriptor.of(result, arguments));
    }

    private static Object invoke(MethodHandle handle, Object... arguments) {
        try { return handle.invokeWithArguments(arguments); }
        catch (RuntimeException | Error e) { throw e; }
        catch (Throwable e) { throw new IllegalStateException("C invocation failed", e); }
    }

    private static Object calculate(String name, boolean f32, Object... arguments) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(f32 ? 8 : 16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            var layouts = new java.lang.foreign.MemoryLayout[arguments.length + 2];
            var actual = java.util.Arrays.copyOf(arguments, arguments.length + 2);
            for (int i = 0; i < arguments.length; i++) {
                layouts[i] = arguments[i] instanceof Float ? ValueLayout.JAVA_FLOAT :
                    arguments[i] instanceof Double ? ValueLayout.JAVA_DOUBLE : ValueLayout.JAVA_INT;
            }
            layouts[arguments.length] = ValueLayout.ADDRESS;
            layouts[arguments.length + 1] = ValueLayout.ADDRESS;
            actual[arguments.length] = out;
            actual[arguments.length + 1] = detail;
            int code = (Integer) invoke(handle(name, ValueLayout.JAVA_INT, layouts), actual);
            if (code != 0) throw new HtConvException(detail);
            if (f32) return new EstimateF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_INT, 4));
            return new Estimate(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_INT, 8));
        }
    }

    /** rohsenow heat flux.
     * @param rl rl
     * @param rv rv
     * @param ml ml
     * @param kl kl
     * @param cpl cpl
     * @param hfg hfg
     * @param st st
     * @param g g
     * @param csf csf
     * @param n n
     * @param deltaT delta_t
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static Estimate rohsenowHeatFlux(double rl, double rv, double ml, double kl, double cpl, double hfg, double st, double g, double csf, double n, double deltaT) {
        return (Estimate) calculate("rohsenow_heat_flux", false, rl, rv, ml, kl, cpl, hfg, st, g, csf, n, deltaT);
    }

    /** rohsenow heat flux.
     * @param rl rl
     * @param rv rv
     * @param ml ml
     * @param kl kl
     * @param cpl cpl
     * @param hfg hfg
     * @param st st
     * @param g g
     * @param csf csf
     * @param n n
     * @param deltaT delta_t
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static EstimateF32 rohsenowHeatFlux(float rl, float rv, float ml, float kl, float cpl, float hfg, float st, float g, float csf, float n, float deltaT) {
        return (EstimateF32) calculate("rohsenow_heat_flux_f32", true, rl, rv, ml, kl, cpl, hfg, st, g, csf, n, deltaT);
    }

    /** rohsenow excess temperature.
     * @param rl rl
     * @param rv rv
     * @param ml ml
     * @param kl kl
     * @param cpl cpl
     * @param hfg hfg
     * @param st st
     * @param g g
     * @param csf csf
     * @param n n
     * @param heatFlux heat_flux
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static Estimate rohsenowExcessTemperature(double rl, double rv, double ml, double kl, double cpl, double hfg, double st, double g, double csf, double n, double heatFlux) {
        return (Estimate) calculate("rohsenow_excess_temperature", false, rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heatFlux);
    }

    /** rohsenow excess temperature.
     * @param rl rl
     * @param rv rv
     * @param ml ml
     * @param kl kl
     * @param cpl cpl
     * @param hfg hfg
     * @param st st
     * @param g g
     * @param csf csf
     * @param n n
     * @param heatFlux heat_flux
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static EstimateF32 rohsenowExcessTemperature(float rl, float rv, float ml, float kl, float cpl, float hfg, float st, float g, float csf, float n, float heatFlux) {
        return (EstimateF32) calculate("rohsenow_excess_temperature_f32", true, rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heatFlux);
    }

    /** zuber critical heat flux.
     * @param rl rl
     * @param rv rv
     * @param ml ml
     * @param kl kl
     * @param cpl cpl
     * @param hfg hfg
     * @param st st
     * @param g g
     * @param constant constant
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static Estimate zuberCriticalHeatFlux(double rl, double rv, double ml, double kl, double cpl, double hfg, double st, double g, double constant) {
        return (Estimate) calculate("zuber_critical_heat_flux", false, rl, rv, ml, kl, cpl, hfg, st, g, constant);
    }

    /** zuber critical heat flux.
     * @param rl rl
     * @param rv rv
     * @param ml ml
     * @param kl kl
     * @param cpl cpl
     * @param hfg hfg
     * @param st st
     * @param g g
     * @param constant constant
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static EstimateF32 zuberCriticalHeatFlux(float rl, float rv, float ml, float kl, float cpl, float hfg, float st, float g, float constant) {
        return (EstimateF32) calculate("zuber_critical_heat_flux_f32", true, rl, rv, ml, kl, cpl, hfg, st, g, constant);
    }

    /** nusselt film thickness.
     * @param rl rl
     * @param rv rv
     * @param ml ml
     * @param kl kl
     * @param cpl cpl
     * @param hfg hfg
     * @param st st
     * @param g g
     * @param x x
     * @param deltaT delta_t
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static Estimate nusseltFilmThickness(double rl, double rv, double ml, double kl, double cpl, double hfg, double st, double g, double x, double deltaT) {
        return (Estimate) calculate("nusselt_film_thickness", false, rl, rv, ml, kl, cpl, hfg, st, g, x, deltaT);
    }

    /** nusselt film thickness.
     * @param rl rl
     * @param rv rv
     * @param ml ml
     * @param kl kl
     * @param cpl cpl
     * @param hfg hfg
     * @param st st
     * @param g g
     * @param x x
     * @param deltaT delta_t
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static EstimateF32 nusseltFilmThickness(float rl, float rv, float ml, float kl, float cpl, float hfg, float st, float g, float x, float deltaT) {
        return (EstimateF32) calculate("nusselt_film_thickness_f32", true, rl, rv, ml, kl, cpl, hfg, st, g, x, deltaT);
    }

    /** nusselt film local coefficient.
     * @param rl rl
     * @param rv rv
     * @param ml ml
     * @param kl kl
     * @param cpl cpl
     * @param hfg hfg
     * @param st st
     * @param g g
     * @param x x
     * @param deltaT delta_t
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static Estimate nusseltFilmLocalCoefficient(double rl, double rv, double ml, double kl, double cpl, double hfg, double st, double g, double x, double deltaT) {
        return (Estimate) calculate("nusselt_film_local_coefficient", false, rl, rv, ml, kl, cpl, hfg, st, g, x, deltaT);
    }

    /** nusselt film local coefficient.
     * @param rl rl
     * @param rv rv
     * @param ml ml
     * @param kl kl
     * @param cpl cpl
     * @param hfg hfg
     * @param st st
     * @param g g
     * @param x x
     * @param deltaT delta_t
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static EstimateF32 nusseltFilmLocalCoefficient(float rl, float rv, float ml, float kl, float cpl, float hfg, float st, float g, float x, float deltaT) {
        return (EstimateF32) calculate("nusselt_film_local_coefficient_f32", true, rl, rv, ml, kl, cpl, hfg, st, g, x, deltaT);
    }

    /** nusselt film condensation plate.
     * @param rl rl
     * @param rv rv
     * @param ml ml
     * @param kl kl
     * @param cpl cpl
     * @param hfg hfg
     * @param st st
     * @param g g
     * @param length length
     * @param deltaT delta_t
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static Estimate nusseltFilmCondensationPlate(double rl, double rv, double ml, double kl, double cpl, double hfg, double st, double g, double length, double deltaT) {
        return (Estimate) calculate("nusselt_film_condensation_plate", false, rl, rv, ml, kl, cpl, hfg, st, g, length, deltaT);
    }

    /** nusselt film condensation plate.
     * @param rl rl
     * @param rv rv
     * @param ml ml
     * @param kl kl
     * @param cpl cpl
     * @param hfg hfg
     * @param st st
     * @param g g
     * @param length length
     * @param deltaT delta_t
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static EstimateF32 nusseltFilmCondensationPlate(float rl, float rv, float ml, float kl, float cpl, float hfg, float st, float g, float length, float deltaT) {
        return (EstimateF32) calculate("nusselt_film_condensation_plate_f32", true, rl, rv, ml, kl, cpl, hfg, st, g, length, deltaT);
    }

    /** condensate flow per width.
     * @param meanCoefficient mean_coefficient
     * @param deltaT delta_t
     * @param length length
     * @param latentHeat latent_heat
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static Estimate condensateFlowPerWidth(double meanCoefficient, double deltaT, double length, double latentHeat) {
        return (Estimate) calculate("condensate_flow_per_width", false, meanCoefficient, deltaT, length, latentHeat);
    }

    /** condensate flow per width.
     * @param meanCoefficient mean_coefficient
     * @param deltaT delta_t
     * @param length length
     * @param latentHeat latent_heat
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static EstimateF32 condensateFlowPerWidth(float meanCoefficient, float deltaT, float length, float latentHeat) {
        return (EstimateF32) calculate("condensate_flow_per_width_f32", true, meanCoefficient, deltaT, length, latentHeat);
    }

    /** film reynolds number.
     * @param flow flow
     * @param liquidViscosity liquid_viscosity
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static Estimate filmReynoldsNumber(double flow, double liquidViscosity) {
        return (Estimate) calculate("film_reynolds_number", false, flow, liquidViscosity);
    }

    /** film reynolds number.
     * @param flow flow
     * @param liquidViscosity liquid_viscosity
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static EstimateF32 filmReynoldsNumber(float flow, float liquidViscosity) {
        return (EstimateF32) calculate("film_reynolds_number_f32", true, flow, liquidViscosity);
    }

    /** inclined plate gravity.
     * @param g g
     * @param angle angle
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static Estimate inclinedPlateGravity(double g, double angle) {
        return (Estimate) calculate("inclined_plate_gravity", false, g, angle);
    }

    /** inclined plate gravity.
     * @param g g
     * @param angle angle
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static EstimateF32 inclinedPlateGravity(float g, float angle) {
        return (EstimateF32) calculate("inclined_plate_gravity_f32", true, g, angle);
    }

    /** The Zuber constant of a large flat plate.
     * @return the constant, about 0.131
     */
    public static double zuberLargePlateConstant() {
        return (Double) invoke(handle("zuber_large_plate_constant", ValueLayout.JAVA_DOUBLE));
    }

    /** The Zuber constant of a large flat plate, single precision.
     * @return the constant, about 0.131
     */
    public static float zuberLargePlateConstantF32() {
        return (Float) invoke(handle("zuber_large_plate_constant_f32", ValueLayout.JAVA_FLOAT));
    }

    private static final System.Logger LOG = System.getLogger("com.ricemath.htconv");

    // Restricted FFM access is required at this native boundary; the gate enables native access.
    @SuppressWarnings("restricted")
    private static Uncertain propagate(String name, String[] inputs, int fixed, int place,
                                       double[] value, double[] stdDev, double[][] correlation) {
        int n = inputs.length;
        if (value == null || stdDev == null || value.length != n || stdDev.length != n) {
            throw new HtConvException(HtConvException.Kind.INVALID_INPUT, name,
                "value and std_dev need " + n + " entries", Double.NaN);
        }
        double[] flat = null;
        if (correlation != null) {
            if (correlation.length != n) {
                throw new HtConvException(HtConvException.Kind.INVALID_CORRELATION, name,
                    "correlation needs " + n + " rows", Double.NaN);
            }
            flat = new double[n * n];
            for (int i = 0; i < n; i++) {
                if (correlation[i] == null || correlation[i].length != n) {
                    throw new HtConvException(HtConvException.Kind.INVALID_CORRELATION, name,
                        "correlation needs " + n + " columns", Double.NaN);
                }
                System.arraycopy(correlation[i], 0, flat, i * n, n);
            }
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment outValue = arena.allocate(8, 8);
            MemorySegment outStd = arena.allocate(8, 8);
            MemorySegment outNote = arena.allocate(4, 4);
            MemorySegment grad = arena.allocate(8L * n, 8);
            var args = new ArrayList<Object>();
            var layouts = new ArrayList<java.lang.foreign.MemoryLayout>();
            if (place == 1) { args.add(fixed); layouts.add(ValueLayout.JAVA_INT); }
            args.add(arena.allocateFrom(ValueLayout.JAVA_DOUBLE, value));
            args.add(arena.allocateFrom(ValueLayout.JAVA_DOUBLE, stdDev));
            args.add(flat == null ? MemorySegment.NULL : arena.allocateFrom(ValueLayout.JAVA_DOUBLE, flat));
            args.add(outValue); args.add(outStd); args.add(outNote); args.add(grad);
            for (int i = 0; i < 7; i++) { layouts.add(ValueLayout.ADDRESS); }
            if (place == 2) { args.add(fixed); layouts.add(ValueLayout.JAVA_INT); }
            args.add(detail); layouts.add(ValueLayout.ADDRESS);
            var function = LINKER.downcallHandle(LIBRARY.find("rm_ht_conv_" + name + "_propagate").orElseThrow(
                () -> new UnsatisfiedLinkError("Missing C function rm_ht_conv_" + name + "_propagate")),
                FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts.toArray(new java.lang.foreign.MemoryLayout[0])));
            int code = (Integer) invoke(function, args.toArray());
            if (code != 0) throw new HtConvException(detail);
            int note = outNote.get(ValueLayout.JAVA_INT, 0);
            if ((note & 255) == 2) {
                var text = (MemorySegment) invoke(LINKER.downcallHandle(
                    LIBRARY.find("rm_ht_conv_note_text").orElseThrow(), FunctionDescriptor.of(
                    ValueLayout.ADDRESS, ValueLayout.JAVA_INT)), note);
                throw new HtConvException(HtConvException.Kind.NO_VALUE, name,
                    text.reinterpret(256).getString(0), Double.NaN);
            }
            var warnings = new ArrayList<Warning>();
            if ((note & 255) == 1) {
                int slot = note >> 8;
                warnings.add(new Warning("near_limit", slot >= 1 && slot <= n ? inputs[slot - 1] : "no input named"));
                LOG.log(System.Logger.Level.WARNING, "{0}: near_limit: {1}", name, warnings.get(0).input());
            }
            return Uncertain.available(name, outValue.get(ValueLayout.JAVA_DOUBLE, 0),
                outStd.get(ValueLayout.JAVA_DOUBLE, 0), grad.toArray(ValueLayout.JAVA_DOUBLE), warnings);
        }
    }

    /** Returns the core library version.
     * @return version string copied into Java memory
     */
    // Restricted FFM access is required at this native boundary; the gate enables native access.
    @SuppressWarnings("restricted")
    public static String version() {
        return ((MemorySegment) invoke(handle("version", ValueLayout.ADDRESS))).reinterpret(256).getString(0);
    }

    /** Classifies a C error code. Calculation methods throw instead of returning status codes.
     * @param code C error code
     * @return error kind
     */
    public static HtConvException.Kind errorKind(int code) {
        return HtConvException.Kind.fromCode((Integer) invoke(handle("error_kind", ValueLayout.JAVA_INT,
            ValueLayout.JAVA_INT), code));
    }

    /** Returns the C name of an error kind.
     * @param code C error code
     * @return error kind name
     */
    // Restricted FFM access is required at this native boundary; the gate enables native access.
    @SuppressWarnings("restricted")
    public static String errorKindName(int code) {
        return ((MemorySegment) invoke(handle("error_kind_name", ValueLayout.ADDRESS,
            ValueLayout.JAVA_INT), code)).reinterpret(256).getString(0);
    }

    /** Dittus-Boelter Nusselt number; `heat_flow` is 0 (to fluid) or 1 (from fluid).
     * @param re re
     * @param pr pr
     * @param heatFlow heat flow
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate dittusBoelterNusselt(double re, double pr, int heatFlow) {
        return (Estimate) calculate("dittus_boelter_nusselt", false, re, pr, heatFlow);
    }

    /** Dittus-Boelter Nusselt number; `heat_flow` is 0 (to fluid) or 1 (from fluid).
     * @param re re
     * @param pr pr
     * @param heatFlow heat flow
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 dittusBoelterNusselt(float re, float pr, int heatFlow) {
        return (EstimateF32) calculate("dittus_boelter_nusselt_f32", true, re, pr, heatFlow);
    }

    /** Gnielinski Nusselt number for a Darcy friction factor `fd`.
     * @param re re
     * @param pr pr
     * @param fd fd
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate gnielinskiNusselt(double re, double pr, double fd) {
        return (Estimate) calculate("gnielinski_nusselt", false, re, pr, fd);
    }

    /** Gnielinski Nusselt number for a Darcy friction factor `fd`.
     * @param re re
     * @param pr pr
     * @param fd fd
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 gnielinskiNusselt(float re, float pr, float fd) {
        return (EstimateF32) calculate("gnielinski_nusselt_f32", true, re, pr, fd);
    }

    /** Petukhov friction factor of smooth tubes.
     * @param re re
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate petukhovFrictionFactor(double re) {
        return (Estimate) calculate("petukhov_friction_factor", false, re);
    }

    /** Petukhov friction factor of smooth tubes.
     * @param re re
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 petukhovFrictionFactor(float re) {
        return (EstimateF32) calculate("petukhov_friction_factor_f32", true, re);
    }

    /** Sieder-Tate Nusselt number for turbulent flow.
     * @param re re
     * @param pr pr
     * @param viscosityRatio viscosity ratio
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate siederTateTurbulentNusselt(double re, double pr, double viscosityRatio) {
        return (Estimate) calculate("sieder_tate_turbulent_nusselt", false, re, pr, viscosityRatio);
    }

    /** Sieder-Tate Nusselt number for turbulent flow.
     * @param re re
     * @param pr pr
     * @param viscosityRatio viscosity ratio
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 siederTateTurbulentNusselt(float re, float pr, float viscosityRatio) {
        return (EstimateF32) calculate("sieder_tate_turbulent_nusselt_f32", true, re, pr, viscosityRatio);
    }

    /** Colburn Nusselt number.
     * @param re re
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate colburnNusselt(double re, double pr) {
        return (Estimate) calculate("colburn_nusselt", false, re, pr);
    }

    /** Colburn Nusselt number.
     * @param re re
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 colburnNusselt(float re, float pr) {
        return (EstimateF32) calculate("colburn_nusselt_f32", true, re, pr);
    }

    /** Petukhov Nusselt number for a Darcy friction factor `fd`.
     * @param re re
     * @param pr pr
     * @param fd fd
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate petukhovNusselt(double re, double pr, double fd) {
        return (Estimate) calculate("petukhov_nusselt", false, re, pr, fd);
    }

    /** Petukhov Nusselt number for a Darcy friction factor `fd`.
     * @param re re
     * @param pr pr
     * @param fd fd
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 petukhovNusselt(float re, float pr, float fd) {
        return (EstimateF32) calculate("petukhov_nusselt_f32", true, re, pr, fd);
    }

    /** Hausen Nusselt number for laminar thermal entry flow.
     * @param re re
     * @param pr pr
     * @param dOverL d over l
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate hausenNusselt(double re, double pr, double dOverL) {
        return (Estimate) calculate("hausen_nusselt", false, re, pr, dOverL);
    }

    /** Hausen Nusselt number for laminar thermal entry flow.
     * @param re re
     * @param pr pr
     * @param dOverL d over l
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 hausenNusselt(float re, float pr, float dOverL) {
        return (EstimateF32) calculate("hausen_nusselt_f32", true, re, pr, dOverL);
    }

    /** Sieder-Tate Nusselt number for laminar thermal entry flow.
     * @param re re
     * @param pr pr
     * @param dOverL d over l
     * @param viscosityRatio viscosity ratio
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate siederTateLaminarNusselt(double re, double pr, double dOverL, double viscosityRatio) {
        return (Estimate) calculate("sieder_tate_laminar_nusselt", false, re, pr, dOverL, viscosityRatio);
    }

    /** Sieder-Tate Nusselt number for laminar thermal entry flow.
     * @param re re
     * @param pr pr
     * @param dOverL d over l
     * @param viscosityRatio viscosity ratio
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 siederTateLaminarNusselt(float re, float pr, float dOverL, float viscosityRatio) {
        return (EstimateF32) calculate("sieder_tate_laminar_nusselt_f32", true, re, pr, dOverL, viscosityRatio);
    }

    /** The laminar local Nusselt number, `Nu_x = 0.332 Re_x^(1/2) Pr^(1/3)`.
     * @param re re
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate flatPlateLaminarLocalNusselt(double re, double pr) {
        return (Estimate) calculate("flat_plate_laminar_local_nusselt", false, re, pr);
    }

    /** The laminar local Nusselt number, `Nu_x = 0.332 Re_x^(1/2) Pr^(1/3)`.
     * @param re re
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 flatPlateLaminarLocalNusselt(float re, float pr) {
        return (EstimateF32) calculate("flat_plate_laminar_local_nusselt_f32", true, re, pr);
    }

    /** The laminar mean Nusselt number, `Nu_L = 0.664 Re_L^(1/2) Pr^(1/3)`.
     * @param re re
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate flatPlateLaminarAverageNusselt(double re, double pr) {
        return (Estimate) calculate("flat_plate_laminar_average_nusselt", false, re, pr);
    }

    /** The laminar mean Nusselt number, `Nu_L = 0.664 Re_L^(1/2) Pr^(1/3)`.
     * @param re re
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 flatPlateLaminarAverageNusselt(float re, float pr) {
        return (EstimateF32) calculate("flat_plate_laminar_average_nusselt_f32", true, re, pr);
    }

    /** The turbulent local Nusselt number, `Nu_x = 0.0296 Re_x^0.8 Pr^(1/3)`.
     * @param re re
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate flatPlateTurbulentLocalNusselt(double re, double pr) {
        return (Estimate) calculate("flat_plate_turbulent_local_nusselt", false, re, pr);
    }

    /** The turbulent local Nusselt number, `Nu_x = 0.0296 Re_x^0.8 Pr^(1/3)`.
     * @param re re
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 flatPlateTurbulentLocalNusselt(float re, float pr) {
        return (EstimateF32) calculate("flat_plate_turbulent_local_nusselt_f32", true, re, pr);
    }

    /** The mixed mean Nusselt number, `Nu_L = (0.037 Re_L^0.8 - A) Pr^(1/3)`
     * @param re re
     * @param pr pr
     * @param reC re c
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate flatPlateMixedAverageNusselt(double re, double pr, double reC) {
        return (Estimate) calculate("flat_plate_mixed_average_nusselt", false, re, pr, reC);
    }

    /** The mixed mean Nusselt number, `Nu_L = (0.037 Re_L^0.8 - A) Pr^(1/3)`
     * @param re re
     * @param pr pr
     * @param reC re c
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 flatPlateMixedAverageNusselt(float re, float pr, float reC) {
        return (EstimateF32) calculate("flat_plate_mixed_average_nusselt_f32", true, re, pr, reC);
    }

    /** The Churchill-Ozoe laminar local Nusselt number
     * @param re re
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate churchillOzoeFlatPlateLocalNusselt(double re, double pr) {
        return (Estimate) calculate("churchill_ozoe_flat_plate_local_nusselt", false, re, pr);
    }

    /** The Churchill-Ozoe laminar local Nusselt number
     * @param re re
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 churchillOzoeFlatPlateLocalNusselt(float re, float pr) {
        return (EstimateF32) calculate("churchill_ozoe_flat_plate_local_nusselt_f32", true, re, pr);
    }

    /** The mean Churchill-Bernstein cylinder Nusselt number
     * @param re re
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate churchillBernsteinCylinderNusselt(double re, double pr) {
        return (Estimate) calculate("churchill_bernstein_cylinder_nusselt", false, re, pr);
    }

    /** The mean Churchill-Bernstein cylinder Nusselt number
     * @param re re
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 churchillBernsteinCylinderNusselt(float re, float pr) {
        return (EstimateF32) calculate("churchill_bernstein_cylinder_nusselt_f32", true, re, pr);
    }

    /** The mean Zukauskas cylinder Nusselt number, `C Re^m Pr^n (Pr/Pr_wall)^(1/4)`.
     * @param re re
     * @param pr pr
     * @param prWall pr wall
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate zukauskasCylinderNusselt(double re, double pr, double prWall) {
        return (Estimate) calculate("zukauskas_cylinder_nusselt", false, re, pr, prWall);
    }

    /** The mean Zukauskas cylinder Nusselt number, `C Re^m Pr^n (Pr/Pr_wall)^(1/4)`.
     * @param re re
     * @param pr pr
     * @param prWall pr wall
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 zukauskasCylinderNusselt(float re, float pr, float prWall) {
        return (EstimateF32) calculate("zukauskas_cylinder_nusselt_f32", true, re, pr, prWall);
    }

    /** The mean Whitaker sphere Nusselt number
     * @param re re
     * @param pr pr
     * @param viscosityRatio viscosity ratio
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate whitakerSphereNusselt(double re, double pr, double viscosityRatio) {
        return (Estimate) calculate("whitaker_sphere_nusselt", false, re, pr, viscosityRatio);
    }

    /** The mean Whitaker sphere Nusselt number
     * @param re re
     * @param pr pr
     * @param viscosityRatio viscosity ratio
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 whitakerSphereNusselt(float re, float pr, float viscosityRatio) {
        return (EstimateF32) calculate("whitaker_sphere_nusselt_f32", true, re, pr, viscosityRatio);
    }

    /** The mean Nusselt number of natural convection on an isothermal vertical plate
     * @param ra ra
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate churchillChuVerticalPlateNusselt(double ra, double pr) {
        return (Estimate) calculate("churchill_chu_vertical_plate_nusselt", false, ra, pr);
    }

    /** The mean Nusselt number of natural convection on an isothermal vertical plate
     * @param ra ra
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 churchillChuVerticalPlateNusselt(float ra, float pr) {
        return (EstimateF32) calculate("churchill_chu_vertical_plate_nusselt_f32", true, ra, pr);
    }

    /** The mean Nusselt number of laminar natural convection on an isothermal vertical plate
     * @param ra ra
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate churchillChuVerticalPlateLaminarNusselt(double ra, double pr) {
        return (Estimate) calculate("churchill_chu_vertical_plate_laminar_nusselt", false, ra, pr);
    }

    /** The mean Nusselt number of laminar natural convection on an isothermal vertical plate
     * @param ra ra
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 churchillChuVerticalPlateLaminarNusselt(float ra, float pr) {
        return (EstimateF32) calculate("churchill_chu_vertical_plate_laminar_nusselt_f32", true, ra, pr);
    }

    /** The mean Nusselt number of natural convection on an isothermal horizontal cylinder
     * @param ra ra
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate churchillChuHorizontalCylinderNusselt(double ra, double pr) {
        return (Estimate) calculate("churchill_chu_horizontal_cylinder_nusselt", false, ra, pr);
    }

    /** The mean Nusselt number of natural convection on an isothermal horizontal cylinder
     * @param ra ra
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 churchillChuHorizontalCylinderNusselt(float ra, float pr) {
        return (EstimateF32) calculate("churchill_chu_horizontal_cylinder_nusselt_f32", true, ra, pr);
    }

    /** The mean Nusselt number of natural convection on an isothermal sphere
     * @param ra ra
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate churchillSphereNaturalNusselt(double ra, double pr) {
        return (Estimate) calculate("churchill_sphere_natural_nusselt", false, ra, pr);
    }

    /** The mean Nusselt number of natural convection on an isothermal sphere
     * @param ra ra
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 churchillSphereNaturalNusselt(float ra, float pr) {
        return (EstimateF32) calculate("churchill_sphere_natural_nusselt_f32", true, ra, pr);
    }

    /** The mean Nusselt number for a hot horizontal surface facing up (or a cold surface down).
     * @param ra ra
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate horizontalPlateUpperHotNusselt(double ra) {
        return (Estimate) calculate("horizontal_plate_upper_hot_nusselt", false, ra);
    }

    /** The mean Nusselt number for a hot horizontal surface facing up (or a cold surface down).
     * @param ra ra
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 horizontalPlateUpperHotNusselt(float ra) {
        return (EstimateF32) calculate("horizontal_plate_upper_hot_nusselt_f32", true, ra);
    }

    /** The mean Nusselt number for a hot horizontal surface facing down (or a cold surface up).
     * @param ra ra
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate horizontalPlateLowerHotNusselt(double ra) {
        return (Estimate) calculate("horizontal_plate_lower_hot_nusselt", false, ra);
    }

    /** The mean Nusselt number for a hot horizontal surface facing down (or a cold surface up).
     * @param ra ra
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 horizontalPlateLowerHotNusselt(float ra) {
        return (EstimateF32) calculate("horizontal_plate_lower_hot_nusselt_f32", true, ra);
    }

    /** Hollands' horizontal air-layer Nusselt number
     * @param ra ra
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate hollandsHorizontalEnclosureNusselt(double ra) {
        return (Estimate) calculate("hollands_horizontal_enclosure_nusselt", false, ra);
    }

    /** Hollands' horizontal air-layer Nusselt number
     * @param ra ra
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 hollandsHorizontalEnclosureNusselt(float ra) {
        return (EstimateF32) calculate("hollands_horizontal_enclosure_nusselt_f32", true, ra);
    }

    /** Globe-Dropkin's horizontal enclosure Nusselt number, `0.069 Ra^(1/3) Pr^0.074`.
     * @param ra ra
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate globeDropkinHorizontalEnclosureNusselt(double ra, double pr) {
        return (Estimate) calculate("globe_dropkin_horizontal_enclosure_nusselt", false, ra, pr);
    }

    /** Globe-Dropkin's horizontal enclosure Nusselt number, `0.069 Ra^(1/3) Pr^0.074`.
     * @param ra ra
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 globeDropkinHorizontalEnclosureNusselt(float ra, float pr) {
        return (EstimateF32) calculate("globe_dropkin_horizontal_enclosure_nusselt_f32", true, ra, pr);
    }

    /** Catton's vertical cavity Nusselt number, with `g = (Pr/(0.2 + Pr)) Ra`:
     * @param ra ra
     * @param pr pr
     * @param hOverL h over l
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate cattonVerticalEnclosureNusselt(double ra, double pr, double hOverL) {
        return (Estimate) calculate("catton_vertical_enclosure_nusselt", false, ra, pr, hOverL);
    }

    /** Catton's vertical cavity Nusselt number, with `g = (Pr/(0.2 + Pr)) Ra`:
     * @param ra ra
     * @param pr pr
     * @param hOverL h over l
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 cattonVerticalEnclosureNusselt(float ra, float pr, float hOverL) {
        return (EstimateF32) calculate("catton_vertical_enclosure_nusselt_f32", true, ra, pr, hOverL);
    }

    /** MacGregor-Emery's vertical cavity Nusselt number, `0.42 Ra^(1/4) Pr^0.012 / (H/L)^0.3`.
     * @param ra ra
     * @param pr pr
     * @param hOverL h over l
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate macgregorEmeryVerticalEnclosureNusselt(double ra, double pr, double hOverL) {
        return (Estimate) calculate("macgregor_emery_vertical_enclosure_nusselt", false, ra, pr, hOverL);
    }

    /** MacGregor-Emery's vertical cavity Nusselt number, `0.42 Ra^(1/4) Pr^0.012 / (H/L)^0.3`.
     * @param ra ra
     * @param pr pr
     * @param hOverL h over l
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 macgregorEmeryVerticalEnclosureNusselt(float ra, float pr, float hOverL) {
        return (EstimateF32) calculate("macgregor_emery_vertical_enclosure_nusselt_f32", true, ra, pr, hOverL);
    }

    /** The effective conductivity ratio `k_eff / k` between concentric cylinders
     * @param ra ra
     * @param pr pr
     * @param diameterRatio diameter ratio
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate concentricCylindersConductivityRatio(double ra, double pr, double diameterRatio) {
        return (Estimate) calculate("concentric_cylinders_conductivity_ratio", false, ra, pr, diameterRatio);
    }

    /** The effective conductivity ratio `k_eff / k` between concentric cylinders
     * @param ra ra
     * @param pr pr
     * @param diameterRatio diameter ratio
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 concentricCylindersConductivityRatio(float ra, float pr, float diameterRatio) {
        return (EstimateF32) calculate("concentric_cylinders_conductivity_ratio_f32", true, ra, pr, diameterRatio);
    }

    /** The effective conductivity ratio `k_eff / k` between concentric spheres
     * @param ra ra
     * @param pr pr
     * @param diameterRatio diameter ratio
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate concentricSpheresConductivityRatio(double ra, double pr, double diameterRatio) {
        return (Estimate) calculate("concentric_spheres_conductivity_ratio", false, ra, pr, diameterRatio);
    }

    /** The effective conductivity ratio `k_eff / k` between concentric spheres
     * @param ra ra
     * @param pr pr
     * @param diameterRatio diameter ratio
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 concentricSpheresConductivityRatio(float ra, float pr, float diameterRatio) {
        return (EstimateF32) calculate("concentric_spheres_conductivity_ratio_f32", true, ra, pr, diameterRatio);
    }

    /** The mean Nusselt number of a tube bank in cross flow (Zukauskas).
     * @param layout layout
     * @param re re
     * @param pr pr
     * @param prWall pr wall
     * @param stOverSl st over sl
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate zukauskasTubeBankNusselt(int layout, double re, double pr, double prWall, double stOverSl) {
        return (Estimate) calculate("zukauskas_tube_bank_nusselt", false, layout, re, pr, prWall, stOverSl);
    }

    /** The mean Nusselt number of a tube bank in cross flow (Zukauskas).
     * @param layout layout
     * @param re re
     * @param pr pr
     * @param prWall pr wall
     * @param stOverSl st over sl
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 zukauskasTubeBankNusselt(int layout, float re, float pr, float prWall, float stOverSl) {
        return (EstimateF32) calculate("zukauskas_tube_bank_nusselt_f32", true, layout, re, pr, prWall, stOverSl);
    }

    /** The Zukauskas correction for a tube bank with fewer than 20 rows; 1 from 20 rows.
     * @param layout layout
     * @param rows rows (C unsigned 32-bit bit pattern)
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate zukauskasRowCorrection(int layout, int rows) {
        return (Estimate) calculate("zukauskas_row_correction", false, layout, rows);
    }

    /** The Zukauskas correction for a tube bank with fewer than 20 rows; 1 from 20 rows.
     * @param layout layout
     * @param rows rows (C unsigned 32-bit bit pattern)
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 zukauskasRowCorrectionF32(int layout, int rows) {
        return (EstimateF32) calculate("zukauskas_row_correction_f32", true, layout, rows);
    }

    /** The largest velocity in a tube bank over the approach velocity, `V_max / V`.
     * @param layout layout
     * @param stOverD st over d
     * @param slOverD sl over d
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate tubeBankMaxVelocityRatio(int layout, double stOverD, double slOverD) {
        return (Estimate) calculate("tube_bank_max_velocity_ratio", false, layout, stOverD, slOverD);
    }

    /** The largest velocity in a tube bank over the approach velocity, `V_max / V`.
     * @param layout layout
     * @param stOverD st over d
     * @param slOverD sl over d
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 tubeBankMaxVelocityRatio(int layout, float stOverD, float slOverD) {
        return (EstimateF32) calculate("tube_bank_max_velocity_ratio_f32", true, layout, stOverD, slOverD);
    }

    /** fand cylinder nusselt; Re from 0.1 to 1e5.
     * @param re re
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate fandCylinderNusselt(double re, double pr) {
        return (Estimate) calculate("fand_cylinder_nusselt", false, re, pr);
    }

    /** fand cylinder nusselt; Re from 0.1 to 1e5.
     * @param re re
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 fandCylinderNusselt(float re, float pr) {
        return (EstimateF32) calculate("fand_cylinder_nusselt_f32", true, re, pr);
    }

    /** perkins leppert cylinder nusselt; Re from 2e3 to 1.2e5; Pr from 1 to 7.
     * @param re re
     * @param pr pr
     * @param viscosityRatio viscosity ratio
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate perkinsLeppertCylinderNusselt(double re, double pr, double viscosityRatio) {
        return (Estimate) calculate("perkins_leppert_cylinder_nusselt", false, re, pr, viscosityRatio);
    }

    /** perkins leppert cylinder nusselt; Re from 2e3 to 1.2e5; Pr from 1 to 7.
     * @param re re
     * @param pr pr
     * @param viscosityRatio viscosity ratio
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 perkinsLeppertCylinderNusselt(float re, float pr, float viscosityRatio) {
        return (EstimateF32) calculate("perkins_leppert_cylinder_nusselt_f32", true, re, pr, viscosityRatio);
    }

    /** sanitjai goldstein cylinder nusselt; Re from 2e3 to 9e4; Pr from 0.7 to 176.
     * @param re re
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate sanitjaiGoldsteinCylinderNusselt(double re, double pr) {
        return (Estimate) calculate("sanitjai_goldstein_cylinder_nusselt", false, re, pr);
    }

    /** sanitjai goldstein cylinder nusselt; Re from 2e3 to 9e4; Pr from 0.7 to 176.
     * @param re re
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 sanitjaiGoldsteinCylinderNusselt(float re, float pr) {
        return (EstimateF32) calculate("sanitjai_goldstein_cylinder_nusselt_f32", true, re, pr);
    }

    /** flat plate laminar heat flux local nusselt; Re below 5e5; Pr at least 0.6.
     * @param re re
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate flatPlateLaminarHeatFluxLocalNusselt(double re, double pr) {
        return (Estimate) calculate("flat_plate_laminar_heat_flux_local_nusselt", false, re, pr);
    }

    /** flat plate laminar heat flux local nusselt; Re below 5e5; Pr at least 0.6.
     * @param re re
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 flatPlateLaminarHeatFluxLocalNusselt(float re, float pr) {
        return (EstimateF32) calculate("flat_plate_laminar_heat_flux_local_nusselt_f32", true, re, pr);
    }

    /** flat plate turbulent heat flux local nusselt; Re from 5e5 to 1e8; Pr from 0.6 to 60.
     * @param re re
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate flatPlateTurbulentHeatFluxLocalNusselt(double re, double pr) {
        return (Estimate) calculate("flat_plate_turbulent_heat_flux_local_nusselt", false, re, pr);
    }

    /** flat plate turbulent heat flux local nusselt; Re from 5e5 to 1e8; Pr from 0.6 to 60.
     * @param re re
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 flatPlateTurbulentHeatFluxLocalNusselt(float re, float pr) {
        return (EstimateF32) calculate("flat_plate_turbulent_heat_flux_local_nusselt_f32", true, re, pr);
    }

    /** churchill ozoe heat flux local nusselt; Re below 5e5.
     * @param re re
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate churchillOzoeHeatFluxLocalNusselt(double re, double pr) {
        return (Estimate) calculate("churchill_ozoe_heat_flux_local_nusselt", false, re, pr);
    }

    /** churchill ozoe heat flux local nusselt; Re below 5e5.
     * @param re re
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 churchillOzoeHeatFluxLocalNusselt(float re, float pr) {
        return (EstimateF32) calculate("churchill_ozoe_heat_flux_local_nusselt_f32", true, re, pr);
    }

    /** unheated start laminar factor; No range flag; returns a multiplier; 0 &lt;= `xi_over_x` &lt; 1.
     * @param xiOverX xi over x
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate unheatedStartLaminarFactor(double xiOverX) {
        return (Estimate) calculate("unheated_start_laminar_factor", false, xiOverX);
    }

    /** unheated start laminar factor; No range flag; returns a multiplier; 0 &lt;= `xi_over_x` &lt; 1.
     * @param xiOverX xi over x
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 unheatedStartLaminarFactor(float xiOverX) {
        return (EstimateF32) calculate("unheated_start_laminar_factor_f32", true, xiOverX);
    }

    /** unheated start turbulent factor; No range flag; returns a multiplier; 0 &lt;= `xi_over_x` &lt; 1.
     * @param xiOverX xi over x
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate unheatedStartTurbulentFactor(double xiOverX) {
        return (Estimate) calculate("unheated_start_turbulent_factor", false, xiOverX);
    }

    /** unheated start turbulent factor; No range flag; returns a multiplier; 0 &lt;= `xi_over_x` &lt; 1.
     * @param xiOverX xi over x
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 unheatedStartTurbulentFactor(float xiOverX) {
        return (EstimateF32) calculate("unheated_start_turbulent_factor_f32", true, xiOverX);
    }

    /** seban shimazaki nusselt; Pe from 100 to 1e4.
     * @param pe pe
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate sebanShimazakiNusselt(double pe) {
        return (Estimate) calculate("seban_shimazaki_nusselt", false, pe);
    }

    /** seban shimazaki nusselt; Pe from 100 to 1e4.
     * @param pe pe
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 sebanShimazakiNusselt(float pe) {
        return (EstimateF32) calculate("seban_shimazaki_nusselt_f32", true, pe);
    }

    /** skupinski nusselt; Pe from 100 to 1e4.
     * @param pe pe
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate skupinskiNusselt(double pe) {
        return (Estimate) calculate("skupinski_nusselt", false, pe);
    }

    /** skupinski nusselt; Pe from 100 to 1e4.
     * @param pe pe
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 skupinskiNusselt(float pe) {
        return (EstimateF32) calculate("skupinski_nusselt_f32", true, pe);
    }

    /** lyon nusselt; Pe from 100 to 1e4.
     * @param pe pe
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate lyonNusselt(double pe) {
        return (Estimate) calculate("lyon_nusselt", false, pe);
    }

    /** lyon nusselt; Pe from 100 to 1e4.
     * @param pe pe
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 lyonNusselt(float pe) {
        return (EstimateF32) calculate("lyon_nusselt_f32", true, pe);
    }

    /** VDI laminar mean Nusselt number at constant wall temperature.
     * @param re re
     * @param pr pr
     * @param dOverL d over l
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate vdiLaminarMeanNusseltT(double re, double pr, double dOverL) {
        return (Estimate) calculate("vdi_laminar_mean_nusselt_t", false, re, pr, dOverL);
    }

    /** VDI laminar mean Nusselt number at constant wall temperature.
     * @param re re
     * @param pr pr
     * @param dOverL d over l
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 vdiLaminarMeanNusseltT(float re, float pr, float dOverL) {
        return (EstimateF32) calculate("vdi_laminar_mean_nusselt_t_f32", true, re, pr, dOverL);
    }

    /** Shah entry-length mean Nusselt number at constant wall temperature.
     * @param re re
     * @param pr pr
     * @param dOverL d over l
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate shahEntryMeanNusseltT(double re, double pr, double dOverL) {
        return (Estimate) calculate("shah_entry_mean_nusselt_t", false, re, pr, dOverL);
    }

    /** Shah entry-length mean Nusselt number at constant wall temperature.
     * @param re re
     * @param pr pr
     * @param dOverL d over l
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 shahEntryMeanNusseltT(float re, float pr, float dOverL) {
        return (EstimateF32) calculate("shah_entry_mean_nusselt_t_f32", true, re, pr, dOverL);
    }

    /** Shah-London rectangular duct Nusselt number at constant wall temperature.
     * @param aspect aspect
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate shahLondonRectangularNusseltT(double aspect) {
        return (Estimate) calculate("shah_london_rectangular_nusselt_t", false, aspect);
    }

    /** Shah-London rectangular duct Nusselt number at constant wall temperature.
     * @param aspect aspect
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 shahLondonRectangularNusseltT(float aspect) {
        return (EstimateF32) calculate("shah_london_rectangular_nusselt_t_f32", true, aspect);
    }

    /** Shah-London rectangular duct Nusselt number at constant heat flux.
     * @param aspect aspect
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate shahLondonRectangularNusseltH1(double aspect) {
        return (Estimate) calculate("shah_london_rectangular_nusselt_h1", false, aspect);
    }

    /** Shah-London rectangular duct Nusselt number at constant heat flux.
     * @param aspect aspect
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 shahLondonRectangularNusseltH1(float aspect) {
        return (EstimateF32) calculate("shah_london_rectangular_nusselt_h1_f32", true, aspect);
    }

    /** Hydraulic diameter of a rectangular duct; no range flag.
     * @param width width
     * @param height height
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate rectangularHydraulicDiameter(double width, double height) {
        return (Estimate) calculate("rectangular_hydraulic_diameter", false, width, height);
    }

    /** Hydraulic diameter of a rectangular duct; no range flag.
     * @param width width
     * @param height height
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 rectangularHydraulicDiameter(float width, float height) {
        return (EstimateF32) calculate("rectangular_hydraulic_diameter_f32", true, width, height);
    }

    /** Haaland friction factor for a rough tube.
     * @param re re
     * @param relRoughness rel roughness
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate haalandFrictionFactor(double re, double relRoughness) {
        return (Estimate) calculate("haaland_friction_factor", false, re, relRoughness);
    }

    /** Haaland friction factor for a rough tube.
     * @param re re
     * @param relRoughness rel roughness
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 haalandFrictionFactor(float re, float relRoughness) {
        return (EstimateF32) calculate("haaland_friction_factor_f32", true, re, relRoughness);
    }

    /** Swamee-Jain friction factor for a rough tube.
     * @param re re
     * @param relRoughness rel roughness
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate swameeJainFrictionFactor(double re, double relRoughness) {
        return (Estimate) calculate("swamee_jain_friction_factor", false, re, relRoughness);
    }

    /** Swamee-Jain friction factor for a rough tube.
     * @param re re
     * @param relRoughness rel roughness
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 swameeJainFrictionFactor(float re, float relRoughness) {
        return (EstimateF32) calculate("swamee_jain_friction_factor_f32", true, re, relRoughness);
    }

    /** Colebrook friction factor for a rough tube.
     * @param re re
     * @param relRoughness rel roughness
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate colebrookFrictionFactor(double re, double relRoughness) {
        return (Estimate) calculate("colebrook_friction_factor", false, re, relRoughness);
    }

    /** Colebrook friction factor for a rough tube.
     * @param re re
     * @param relRoughness rel roughness
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 colebrookFrictionFactor(float re, float relRoughness) {
        return (EstimateF32) calculate("colebrook_friction_factor_f32", true, re, relRoughness);
    }

    /** Mixed convection Nusselt number; `assisting` is 0 (opposing) or 1 (assisting).
     * @param nuForced nu forced
     * @param nuNatural nu natural
     * @param exponent exponent
     * @param assisting assisting
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate mixedConvectionNusselt(double nuForced, double nuNatural, double exponent, int assisting) {
        return (Estimate) calculate("mixed_convection_nusselt", false, nuForced, nuNatural, exponent, assisting);
    }

    /** Mixed convection Nusselt number; `assisting` is 0 (opposing) or 1 (assisting).
     * @param nuForced nu forced
     * @param nuNatural nu natural
     * @param exponent exponent
     * @param assisting assisting
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 mixedConvectionNusselt(float nuForced, float nuNatural, float exponent, int assisting) {
        return (EstimateF32) calculate("mixed_convection_nusselt_f32", true, nuForced, nuNatural, exponent, assisting);
    }

    /** Richardson number `Gr / Re^2`.
     * @param gr gr
     * @param re re
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate richardsonNumber(double gr, double re) {
        return (Estimate) calculate("richardson_number", false, gr, re);
    }

    /** Richardson number `Gr / Re^2`.
     * @param gr gr
     * @param re re
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 richardsonNumber(float gr, float re) {
        return (EstimateF32) calculate("richardson_number_f32", true, gr, re);
    }

    /** Popiel-Churchill vertical cylinder natural convection Nusselt number.
     * @param ra ra
     * @param pr pr
     * @param lOverD l over d
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate popielChurchillVerticalCylinderNusselt(double ra, double pr, double lOverD) {
        return (Estimate) calculate("popiel_churchill_vertical_cylinder_nusselt", false, ra, pr, lOverD);
    }

    /** Popiel-Churchill vertical cylinder natural convection Nusselt number.
     * @param ra ra
     * @param pr pr
     * @param lOverD l over d
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 popielChurchillVerticalCylinderNusselt(float ra, float pr, float lOverD) {
        return (EstimateF32) calculate("popiel_churchill_vertical_cylinder_nusselt_f32", true, ra, pr, lOverD);
    }

    /** Kuehn-Goldstein horizontal cylinder natural convection Nusselt number.
     * @param ra ra
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static Estimate kuehnGoldsteinHorizontalCylinderNusselt(double ra, double pr) {
        return (Estimate) calculate("kuehn_goldstein_horizontal_cylinder_nusselt", false, ra, pr);
    }

    /** Kuehn-Goldstein horizontal cylinder natural convection Nusselt number.
     * @param ra ra
     * @param pr pr
     * @return computed value and range code
     * @throws HtConvException if the C library rejects the call
     */
    public static EstimateF32 kuehnGoldsteinHorizontalCylinderNusselt(float ra, float pr) {
        return (EstimateF32) calculate("kuehn_goldstein_horizontal_cylinder_nusselt_f32", true, ra, pr);
    }
    /** straight fin efficiency adiabatic tip.
     * @param ml ml
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static Estimate straightFinEfficiencyAdiabaticTip(double ml) {
        return (Estimate) calculate("straight_fin_efficiency_adiabatic_tip", false, ml);
    }

    /** straight fin efficiency adiabatic tip.
     * @param ml ml
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static EstimateF32 straightFinEfficiencyAdiabaticTip(float ml) {
        return (EstimateF32) calculate("straight_fin_efficiency_adiabatic_tip_f32", true, ml);
    }

    /** straight fin efficiency convective tip.
     * @param ml ml
     * @param tipParameter tip parameter
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static Estimate straightFinEfficiencyConvectiveTip(double ml, double tipParameter) {
        return (Estimate) calculate("straight_fin_efficiency_convective_tip", false, ml, tipParameter);
    }

    /** straight fin efficiency convective tip.
     * @param ml ml
     * @param tipParameter tip parameter
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static EstimateF32 straightFinEfficiencyConvectiveTip(float ml, float tipParameter) {
        return (EstimateF32) calculate("straight_fin_efficiency_convective_tip_f32", true, ml, tipParameter);
    }

    /** pin fin efficiency adiabatic tip.
     * @param ml ml
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static Estimate pinFinEfficiencyAdiabaticTip(double ml) {
        return (Estimate) calculate("pin_fin_efficiency_adiabatic_tip", false, ml);
    }

    /** pin fin efficiency adiabatic tip.
     * @param ml ml
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static EstimateF32 pinFinEfficiencyAdiabaticTip(float ml) {
        return (EstimateF32) calculate("pin_fin_efficiency_adiabatic_tip_f32", true, ml);
    }

    /** pin fin efficiency convective tip.
     * @param ml ml
     * @param tipParameter tip parameter
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static Estimate pinFinEfficiencyConvectiveTip(double ml, double tipParameter) {
        return (Estimate) calculate("pin_fin_efficiency_convective_tip", false, ml, tipParameter);
    }

    /** pin fin efficiency convective tip.
     * @param ml ml
     * @param tipParameter tip parameter
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static EstimateF32 pinFinEfficiencyConvectiveTip(float ml, float tipParameter) {
        return (EstimateF32) calculate("pin_fin_efficiency_convective_tip_f32", true, ml, tipParameter);
    }

    /** corrected fin length.
     * @param length length
     * @param areaOverPerimeter area over perimeter
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static Estimate correctedFinLength(double length, double areaOverPerimeter) {
        return (Estimate) calculate("corrected_fin_length", false, length, areaOverPerimeter);
    }

    /** corrected fin length.
     * @param length length
     * @param areaOverPerimeter area over perimeter
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static EstimateF32 correctedFinLength(float length, float areaOverPerimeter) {
        return (EstimateF32) calculate("corrected_fin_length_f32", true, length, areaOverPerimeter);
    }

    /** overall surface efficiency.
     * @param finEfficiency fin efficiency
     * @param finArea fin area
     * @param totalArea total area
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static Estimate overallSurfaceEfficiency(double finEfficiency, double finArea, double totalArea) {
        return (Estimate) calculate("overall_surface_efficiency", false, finEfficiency, finArea, totalArea);
    }

    /** overall surface efficiency.
     * @param finEfficiency fin efficiency
     * @param finArea fin area
     * @param totalArea total area
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static EstimateF32 overallSurfaceEfficiency(float finEfficiency, float finArea, float totalArea) {
        return (EstimateF32) calculate("overall_surface_efficiency_f32", true, finEfficiency, finArea, totalArea);
    }

    /** annular fin efficiency adiabatic tip.
     * @param innerMr inner mr
     * @param outerMr outer mr
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static Estimate annularFinEfficiencyAdiabaticTip(double innerMr, double outerMr) {
        return (Estimate) calculate("annular_fin_efficiency_adiabatic_tip", false, innerMr, outerMr);
    }

    /** annular fin efficiency adiabatic tip.
     * @param innerMr inner mr
     * @param outerMr outer mr
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static EstimateF32 annularFinEfficiencyAdiabaticTip(float innerMr, float outerMr) {
        return (EstimateF32) calculate("annular_fin_efficiency_adiabatic_tip_f32", true, innerMr, outerMr);
    }

    /** annular fin efficiency convective tip.
     * @param innerMr inner mr
     * @param outerMr outer mr
     * @param tipParameter tip parameter
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static Estimate annularFinEfficiencyConvectiveTip(double innerMr, double outerMr, double tipParameter) {
        return (Estimate) calculate("annular_fin_efficiency_convective_tip", false, innerMr, outerMr, tipParameter);
    }

    /** annular fin efficiency convective tip.
     * @param innerMr inner mr
     * @param outerMr outer mr
     * @param tipParameter tip parameter
     * @return computed value and range code
     * @throws HtConvException if an input is invalid or no finite result exists
     */
    public static EstimateF32 annularFinEfficiencyConvectiveTip(float innerMr, float outerMr, float tipParameter) {
        return (EstimateF32) calculate("annular_fin_efficiency_convective_tip_f32", true, innerMr, outerMr, tipParameter);
    }

    // BEGIN GENERATED UNCERTAINTY OVERLOADS (python3 -I tools/gen_java_uncertain.py)

    /** The dittus_boelter_nusselt with measured inputs.
     * @param re measured input
     * @param pr measured input
     * @param heatFlow the fixed choice
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain dittusBoelterNusselt(Measured re, Measured pr, int heatFlow) {
        return dittusBoelterNusseltPropagate(new double[] {re.value(), pr.value()}, new double[] {re.stdDev(), pr.stdDev()}, null, heatFlow);
    }

    /** The dittus_boelter_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @param heatFlow the fixed choice
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain dittusBoelterNusseltPropagate(double[] value, double[] stdDev, double[][] correlation, int heatFlow) {
        return propagate("dittus_boelter_nusselt", new String[] {"re", "pr"}, heatFlow, 2, value, stdDev, correlation);
    }

    /** The gnielinski_nusselt with measured inputs.
     * @param re measured input
     * @param pr measured input
     * @param fd measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain gnielinskiNusselt(Measured re, Measured pr, Measured fd) {
        return gnielinskiNusseltPropagate(new double[] {re.value(), pr.value(), fd.value()}, new double[] {re.stdDev(), pr.stdDev(), fd.stdDev()}, null);
    }

    /** The gnielinski_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain gnielinskiNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("gnielinski_nusselt", new String[] {"re", "pr", "fd"}, 0, 0, value, stdDev, correlation);
    }

    /** The petukhov_friction_factor with measured inputs.
     * @param re measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain petukhovFrictionFactor(Measured re) {
        return petukhovFrictionFactorPropagate(new double[] {re.value()}, new double[] {re.stdDev()}, null);
    }

    /** The petukhov_friction_factor with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain petukhovFrictionFactorPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("petukhov_friction_factor", new String[] {"re"}, 0, 0, value, stdDev, correlation);
    }

    /** The sieder_tate_turbulent_nusselt with measured inputs.
     * @param re measured input
     * @param pr measured input
     * @param viscosityRatio measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain siederTateTurbulentNusselt(Measured re, Measured pr, Measured viscosityRatio) {
        return siederTateTurbulentNusseltPropagate(new double[] {re.value(), pr.value(), viscosityRatio.value()}, new double[] {re.stdDev(), pr.stdDev(), viscosityRatio.stdDev()}, null);
    }

    /** The sieder_tate_turbulent_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain siederTateTurbulentNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("sieder_tate_turbulent_nusselt", new String[] {"re", "pr", "viscosity_ratio"}, 0, 0, value, stdDev, correlation);
    }

    /** The colburn_nusselt with measured inputs.
     * @param re measured input
     * @param pr measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain colburnNusselt(Measured re, Measured pr) {
        return colburnNusseltPropagate(new double[] {re.value(), pr.value()}, new double[] {re.stdDev(), pr.stdDev()}, null);
    }

    /** The colburn_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain colburnNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("colburn_nusselt", new String[] {"re", "pr"}, 0, 0, value, stdDev, correlation);
    }

    /** The petukhov_nusselt with measured inputs.
     * @param re measured input
     * @param pr measured input
     * @param fd measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain petukhovNusselt(Measured re, Measured pr, Measured fd) {
        return petukhovNusseltPropagate(new double[] {re.value(), pr.value(), fd.value()}, new double[] {re.stdDev(), pr.stdDev(), fd.stdDev()}, null);
    }

    /** The petukhov_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain petukhovNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("petukhov_nusselt", new String[] {"re", "pr", "fd"}, 0, 0, value, stdDev, correlation);
    }

    /** The hausen_nusselt with measured inputs.
     * @param re measured input
     * @param pr measured input
     * @param dOverL measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain hausenNusselt(Measured re, Measured pr, Measured dOverL) {
        return hausenNusseltPropagate(new double[] {re.value(), pr.value(), dOverL.value()}, new double[] {re.stdDev(), pr.stdDev(), dOverL.stdDev()}, null);
    }

    /** The hausen_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain hausenNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("hausen_nusselt", new String[] {"re", "pr", "d_over_l"}, 0, 0, value, stdDev, correlation);
    }

    /** The sieder_tate_laminar_nusselt with measured inputs.
     * @param re measured input
     * @param pr measured input
     * @param dOverL measured input
     * @param viscosityRatio measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain siederTateLaminarNusselt(Measured re, Measured pr, Measured dOverL, Measured viscosityRatio) {
        return siederTateLaminarNusseltPropagate(new double[] {re.value(), pr.value(), dOverL.value(), viscosityRatio.value()}, new double[] {re.stdDev(), pr.stdDev(), dOverL.stdDev(), viscosityRatio.stdDev()}, null);
    }

    /** The sieder_tate_laminar_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain siederTateLaminarNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("sieder_tate_laminar_nusselt", new String[] {"re", "pr", "d_over_l", "viscosity_ratio"}, 0, 0, value, stdDev, correlation);
    }

    /** The flat_plate_laminar_local_nusselt with measured inputs.
     * @param re measured input
     * @param pr measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain flatPlateLaminarLocalNusselt(Measured re, Measured pr) {
        return flatPlateLaminarLocalNusseltPropagate(new double[] {re.value(), pr.value()}, new double[] {re.stdDev(), pr.stdDev()}, null);
    }

    /** The flat_plate_laminar_local_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain flatPlateLaminarLocalNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("flat_plate_laminar_local_nusselt", new String[] {"re", "pr"}, 0, 0, value, stdDev, correlation);
    }

    /** The flat_plate_laminar_average_nusselt with measured inputs.
     * @param re measured input
     * @param pr measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain flatPlateLaminarAverageNusselt(Measured re, Measured pr) {
        return flatPlateLaminarAverageNusseltPropagate(new double[] {re.value(), pr.value()}, new double[] {re.stdDev(), pr.stdDev()}, null);
    }

    /** The flat_plate_laminar_average_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain flatPlateLaminarAverageNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("flat_plate_laminar_average_nusselt", new String[] {"re", "pr"}, 0, 0, value, stdDev, correlation);
    }

    /** The flat_plate_turbulent_local_nusselt with measured inputs.
     * @param re measured input
     * @param pr measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain flatPlateTurbulentLocalNusselt(Measured re, Measured pr) {
        return flatPlateTurbulentLocalNusseltPropagate(new double[] {re.value(), pr.value()}, new double[] {re.stdDev(), pr.stdDev()}, null);
    }

    /** The flat_plate_turbulent_local_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain flatPlateTurbulentLocalNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("flat_plate_turbulent_local_nusselt", new String[] {"re", "pr"}, 0, 0, value, stdDev, correlation);
    }

    /** The flat_plate_mixed_average_nusselt with measured inputs.
     * @param re measured input
     * @param pr measured input
     * @param reC measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain flatPlateMixedAverageNusselt(Measured re, Measured pr, Measured reC) {
        return flatPlateMixedAverageNusseltPropagate(new double[] {re.value(), pr.value(), reC.value()}, new double[] {re.stdDev(), pr.stdDev(), reC.stdDev()}, null);
    }

    /** The flat_plate_mixed_average_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain flatPlateMixedAverageNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("flat_plate_mixed_average_nusselt", new String[] {"re", "pr", "re_c"}, 0, 0, value, stdDev, correlation);
    }

    /** The churchill_ozoe_flat_plate_local_nusselt with measured inputs.
     * @param re measured input
     * @param pr measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain churchillOzoeFlatPlateLocalNusselt(Measured re, Measured pr) {
        return churchillOzoeFlatPlateLocalNusseltPropagate(new double[] {re.value(), pr.value()}, new double[] {re.stdDev(), pr.stdDev()}, null);
    }

    /** The churchill_ozoe_flat_plate_local_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain churchillOzoeFlatPlateLocalNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("churchill_ozoe_flat_plate_local_nusselt", new String[] {"re", "pr"}, 0, 0, value, stdDev, correlation);
    }

    /** The churchill_bernstein_cylinder_nusselt with measured inputs.
     * @param re measured input
     * @param pr measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain churchillBernsteinCylinderNusselt(Measured re, Measured pr) {
        return churchillBernsteinCylinderNusseltPropagate(new double[] {re.value(), pr.value()}, new double[] {re.stdDev(), pr.stdDev()}, null);
    }

    /** The churchill_bernstein_cylinder_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain churchillBernsteinCylinderNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("churchill_bernstein_cylinder_nusselt", new String[] {"re", "pr"}, 0, 0, value, stdDev, correlation);
    }

    /** The zukauskas_cylinder_nusselt with measured inputs.
     * @param re measured input
     * @param pr measured input
     * @param prWall measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain zukauskasCylinderNusselt(Measured re, Measured pr, Measured prWall) {
        return zukauskasCylinderNusseltPropagate(new double[] {re.value(), pr.value(), prWall.value()}, new double[] {re.stdDev(), pr.stdDev(), prWall.stdDev()}, null);
    }

    /** The zukauskas_cylinder_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain zukauskasCylinderNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("zukauskas_cylinder_nusselt", new String[] {"re", "pr", "pr_wall"}, 0, 0, value, stdDev, correlation);
    }

    /** The whitaker_sphere_nusselt with measured inputs.
     * @param re measured input
     * @param pr measured input
     * @param viscosityRatio measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain whitakerSphereNusselt(Measured re, Measured pr, Measured viscosityRatio) {
        return whitakerSphereNusseltPropagate(new double[] {re.value(), pr.value(), viscosityRatio.value()}, new double[] {re.stdDev(), pr.stdDev(), viscosityRatio.stdDev()}, null);
    }

    /** The whitaker_sphere_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain whitakerSphereNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("whitaker_sphere_nusselt", new String[] {"re", "pr", "viscosity_ratio"}, 0, 0, value, stdDev, correlation);
    }

    /** The churchill_chu_vertical_plate_nusselt with measured inputs.
     * @param ra measured input
     * @param pr measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain churchillChuVerticalPlateNusselt(Measured ra, Measured pr) {
        return churchillChuVerticalPlateNusseltPropagate(new double[] {ra.value(), pr.value()}, new double[] {ra.stdDev(), pr.stdDev()}, null);
    }

    /** The churchill_chu_vertical_plate_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain churchillChuVerticalPlateNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("churchill_chu_vertical_plate_nusselt", new String[] {"ra", "pr"}, 0, 0, value, stdDev, correlation);
    }

    /** The churchill_chu_vertical_plate_laminar_nusselt with measured inputs.
     * @param ra measured input
     * @param pr measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain churchillChuVerticalPlateLaminarNusselt(Measured ra, Measured pr) {
        return churchillChuVerticalPlateLaminarNusseltPropagate(new double[] {ra.value(), pr.value()}, new double[] {ra.stdDev(), pr.stdDev()}, null);
    }

    /** The churchill_chu_vertical_plate_laminar_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain churchillChuVerticalPlateLaminarNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("churchill_chu_vertical_plate_laminar_nusselt", new String[] {"ra", "pr"}, 0, 0, value, stdDev, correlation);
    }

    /** The churchill_chu_horizontal_cylinder_nusselt with measured inputs.
     * @param ra measured input
     * @param pr measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain churchillChuHorizontalCylinderNusselt(Measured ra, Measured pr) {
        return churchillChuHorizontalCylinderNusseltPropagate(new double[] {ra.value(), pr.value()}, new double[] {ra.stdDev(), pr.stdDev()}, null);
    }

    /** The churchill_chu_horizontal_cylinder_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain churchillChuHorizontalCylinderNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("churchill_chu_horizontal_cylinder_nusselt", new String[] {"ra", "pr"}, 0, 0, value, stdDev, correlation);
    }

    /** The churchill_sphere_natural_nusselt with measured inputs.
     * @param ra measured input
     * @param pr measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain churchillSphereNaturalNusselt(Measured ra, Measured pr) {
        return churchillSphereNaturalNusseltPropagate(new double[] {ra.value(), pr.value()}, new double[] {ra.stdDev(), pr.stdDev()}, null);
    }

    /** The churchill_sphere_natural_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain churchillSphereNaturalNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("churchill_sphere_natural_nusselt", new String[] {"ra", "pr"}, 0, 0, value, stdDev, correlation);
    }

    /** The horizontal_plate_upper_hot_nusselt with measured inputs.
     * @param ra measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain horizontalPlateUpperHotNusselt(Measured ra) {
        return horizontalPlateUpperHotNusseltPropagate(new double[] {ra.value()}, new double[] {ra.stdDev()}, null);
    }

    /** The horizontal_plate_upper_hot_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain horizontalPlateUpperHotNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("horizontal_plate_upper_hot_nusselt", new String[] {"ra"}, 0, 0, value, stdDev, correlation);
    }

    /** The horizontal_plate_lower_hot_nusselt with measured inputs.
     * @param ra measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain horizontalPlateLowerHotNusselt(Measured ra) {
        return horizontalPlateLowerHotNusseltPropagate(new double[] {ra.value()}, new double[] {ra.stdDev()}, null);
    }

    /** The horizontal_plate_lower_hot_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain horizontalPlateLowerHotNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("horizontal_plate_lower_hot_nusselt", new String[] {"ra"}, 0, 0, value, stdDev, correlation);
    }

    /** The hollands_horizontal_enclosure_nusselt with measured inputs.
     * @param ra measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain hollandsHorizontalEnclosureNusselt(Measured ra) {
        return hollandsHorizontalEnclosureNusseltPropagate(new double[] {ra.value()}, new double[] {ra.stdDev()}, null);
    }

    /** The hollands_horizontal_enclosure_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain hollandsHorizontalEnclosureNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("hollands_horizontal_enclosure_nusselt", new String[] {"ra"}, 0, 0, value, stdDev, correlation);
    }

    /** The globe_dropkin_horizontal_enclosure_nusselt with measured inputs.
     * @param ra measured input
     * @param pr measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain globeDropkinHorizontalEnclosureNusselt(Measured ra, Measured pr) {
        return globeDropkinHorizontalEnclosureNusseltPropagate(new double[] {ra.value(), pr.value()}, new double[] {ra.stdDev(), pr.stdDev()}, null);
    }

    /** The globe_dropkin_horizontal_enclosure_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain globeDropkinHorizontalEnclosureNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("globe_dropkin_horizontal_enclosure_nusselt", new String[] {"ra", "pr"}, 0, 0, value, stdDev, correlation);
    }

    /** The catton_vertical_enclosure_nusselt with measured inputs.
     * @param ra measured input
     * @param pr measured input
     * @param hOverL measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain cattonVerticalEnclosureNusselt(Measured ra, Measured pr, Measured hOverL) {
        return cattonVerticalEnclosureNusseltPropagate(new double[] {ra.value(), pr.value(), hOverL.value()}, new double[] {ra.stdDev(), pr.stdDev(), hOverL.stdDev()}, null);
    }

    /** The catton_vertical_enclosure_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain cattonVerticalEnclosureNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("catton_vertical_enclosure_nusselt", new String[] {"ra", "pr", "h_over_l"}, 0, 0, value, stdDev, correlation);
    }

    /** The macgregor_emery_vertical_enclosure_nusselt with measured inputs.
     * @param ra measured input
     * @param pr measured input
     * @param hOverL measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain macgregorEmeryVerticalEnclosureNusselt(Measured ra, Measured pr, Measured hOverL) {
        return macgregorEmeryVerticalEnclosureNusseltPropagate(new double[] {ra.value(), pr.value(), hOverL.value()}, new double[] {ra.stdDev(), pr.stdDev(), hOverL.stdDev()}, null);
    }

    /** The macgregor_emery_vertical_enclosure_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain macgregorEmeryVerticalEnclosureNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("macgregor_emery_vertical_enclosure_nusselt", new String[] {"ra", "pr", "h_over_l"}, 0, 0, value, stdDev, correlation);
    }

    /** The concentric_cylinders_conductivity_ratio with measured inputs.
     * @param ra measured input
     * @param pr measured input
     * @param diameterRatio measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain concentricCylindersConductivityRatio(Measured ra, Measured pr, Measured diameterRatio) {
        return concentricCylindersConductivityRatioPropagate(new double[] {ra.value(), pr.value(), diameterRatio.value()}, new double[] {ra.stdDev(), pr.stdDev(), diameterRatio.stdDev()}, null);
    }

    /** The concentric_cylinders_conductivity_ratio with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain concentricCylindersConductivityRatioPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("concentric_cylinders_conductivity_ratio", new String[] {"ra", "pr", "diameter_ratio"}, 0, 0, value, stdDev, correlation);
    }

    /** The concentric_spheres_conductivity_ratio with measured inputs.
     * @param ra measured input
     * @param pr measured input
     * @param diameterRatio measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain concentricSpheresConductivityRatio(Measured ra, Measured pr, Measured diameterRatio) {
        return concentricSpheresConductivityRatioPropagate(new double[] {ra.value(), pr.value(), diameterRatio.value()}, new double[] {ra.stdDev(), pr.stdDev(), diameterRatio.stdDev()}, null);
    }

    /** The concentric_spheres_conductivity_ratio with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain concentricSpheresConductivityRatioPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("concentric_spheres_conductivity_ratio", new String[] {"ra", "pr", "diameter_ratio"}, 0, 0, value, stdDev, correlation);
    }

    /** The zukauskas_tube_bank_nusselt with measured inputs.
     * @param re measured input
     * @param pr measured input
     * @param prWall measured input
     * @param stOverSl measured input
     * @param layout the fixed choice
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain zukauskasTubeBankNusselt(int layout, Measured re, Measured pr, Measured prWall, Measured stOverSl) {
        return zukauskasTubeBankNusseltPropagate(layout, new double[] {re.value(), pr.value(), prWall.value(), stOverSl.value()}, new double[] {re.stdDev(), pr.stdDev(), prWall.stdDev(), stOverSl.stdDev()}, null);
    }

    /** The zukauskas_tube_bank_nusselt with arrays and a correlation matrix.
     * @param layout the fixed choice
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain zukauskasTubeBankNusseltPropagate(int layout, double[] value, double[] stdDev, double[][] correlation) {
        return propagate("zukauskas_tube_bank_nusselt", new String[] {"re", "pr", "pr_wall", "st_over_sl"}, layout, 1, value, stdDev, correlation);
    }

    /** The tube_bank_max_velocity_ratio with measured inputs.
     * @param stOverD measured input
     * @param slOverD measured input
     * @param layout the fixed choice
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain tubeBankMaxVelocityRatio(int layout, Measured stOverD, Measured slOverD) {
        return tubeBankMaxVelocityRatioPropagate(layout, new double[] {stOverD.value(), slOverD.value()}, new double[] {stOverD.stdDev(), slOverD.stdDev()}, null);
    }

    /** The tube_bank_max_velocity_ratio with arrays and a correlation matrix.
     * @param layout the fixed choice
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain tubeBankMaxVelocityRatioPropagate(int layout, double[] value, double[] stdDev, double[][] correlation) {
        return propagate("tube_bank_max_velocity_ratio", new String[] {"st_over_d", "sl_over_d"}, layout, 1, value, stdDev, correlation);
    }

    /** The fand_cylinder_nusselt with measured inputs.
     * @param re measured input
     * @param pr measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain fandCylinderNusselt(Measured re, Measured pr) {
        return fandCylinderNusseltPropagate(new double[] {re.value(), pr.value()}, new double[] {re.stdDev(), pr.stdDev()}, null);
    }

    /** The fand_cylinder_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain fandCylinderNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("fand_cylinder_nusselt", new String[] {"re", "pr"}, 0, 0, value, stdDev, correlation);
    }

    /** The perkins_leppert_cylinder_nusselt with measured inputs.
     * @param re measured input
     * @param pr measured input
     * @param viscosityRatio measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain perkinsLeppertCylinderNusselt(Measured re, Measured pr, Measured viscosityRatio) {
        return perkinsLeppertCylinderNusseltPropagate(new double[] {re.value(), pr.value(), viscosityRatio.value()}, new double[] {re.stdDev(), pr.stdDev(), viscosityRatio.stdDev()}, null);
    }

    /** The perkins_leppert_cylinder_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain perkinsLeppertCylinderNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("perkins_leppert_cylinder_nusselt", new String[] {"re", "pr", "viscosity_ratio"}, 0, 0, value, stdDev, correlation);
    }

    /** The sanitjai_goldstein_cylinder_nusselt with measured inputs.
     * @param re measured input
     * @param pr measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain sanitjaiGoldsteinCylinderNusselt(Measured re, Measured pr) {
        return sanitjaiGoldsteinCylinderNusseltPropagate(new double[] {re.value(), pr.value()}, new double[] {re.stdDev(), pr.stdDev()}, null);
    }

    /** The sanitjai_goldstein_cylinder_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain sanitjaiGoldsteinCylinderNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("sanitjai_goldstein_cylinder_nusselt", new String[] {"re", "pr"}, 0, 0, value, stdDev, correlation);
    }

    /** The flat_plate_laminar_heat_flux_local_nusselt with measured inputs.
     * @param re measured input
     * @param pr measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain flatPlateLaminarHeatFluxLocalNusselt(Measured re, Measured pr) {
        return flatPlateLaminarHeatFluxLocalNusseltPropagate(new double[] {re.value(), pr.value()}, new double[] {re.stdDev(), pr.stdDev()}, null);
    }

    /** The flat_plate_laminar_heat_flux_local_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain flatPlateLaminarHeatFluxLocalNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("flat_plate_laminar_heat_flux_local_nusselt", new String[] {"re", "pr"}, 0, 0, value, stdDev, correlation);
    }

    /** The flat_plate_turbulent_heat_flux_local_nusselt with measured inputs.
     * @param re measured input
     * @param pr measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain flatPlateTurbulentHeatFluxLocalNusselt(Measured re, Measured pr) {
        return flatPlateTurbulentHeatFluxLocalNusseltPropagate(new double[] {re.value(), pr.value()}, new double[] {re.stdDev(), pr.stdDev()}, null);
    }

    /** The flat_plate_turbulent_heat_flux_local_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain flatPlateTurbulentHeatFluxLocalNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("flat_plate_turbulent_heat_flux_local_nusselt", new String[] {"re", "pr"}, 0, 0, value, stdDev, correlation);
    }

    /** The churchill_ozoe_heat_flux_local_nusselt with measured inputs.
     * @param re measured input
     * @param pr measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain churchillOzoeHeatFluxLocalNusselt(Measured re, Measured pr) {
        return churchillOzoeHeatFluxLocalNusseltPropagate(new double[] {re.value(), pr.value()}, new double[] {re.stdDev(), pr.stdDev()}, null);
    }

    /** The churchill_ozoe_heat_flux_local_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain churchillOzoeHeatFluxLocalNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("churchill_ozoe_heat_flux_local_nusselt", new String[] {"re", "pr"}, 0, 0, value, stdDev, correlation);
    }

    /** The unheated_start_laminar_factor with measured inputs.
     * @param xiOverX measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain unheatedStartLaminarFactor(Measured xiOverX) {
        return unheatedStartLaminarFactorPropagate(new double[] {xiOverX.value()}, new double[] {xiOverX.stdDev()}, null);
    }

    /** The unheated_start_laminar_factor with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain unheatedStartLaminarFactorPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("unheated_start_laminar_factor", new String[] {"xi_over_x"}, 0, 0, value, stdDev, correlation);
    }

    /** The unheated_start_turbulent_factor with measured inputs.
     * @param xiOverX measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain unheatedStartTurbulentFactor(Measured xiOverX) {
        return unheatedStartTurbulentFactorPropagate(new double[] {xiOverX.value()}, new double[] {xiOverX.stdDev()}, null);
    }

    /** The unheated_start_turbulent_factor with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain unheatedStartTurbulentFactorPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("unheated_start_turbulent_factor", new String[] {"xi_over_x"}, 0, 0, value, stdDev, correlation);
    }

    /** The seban_shimazaki_nusselt with measured inputs.
     * @param pe measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain sebanShimazakiNusselt(Measured pe) {
        return sebanShimazakiNusseltPropagate(new double[] {pe.value()}, new double[] {pe.stdDev()}, null);
    }

    /** The seban_shimazaki_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain sebanShimazakiNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("seban_shimazaki_nusselt", new String[] {"pe"}, 0, 0, value, stdDev, correlation);
    }

    /** The skupinski_nusselt with measured inputs.
     * @param pe measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain skupinskiNusselt(Measured pe) {
        return skupinskiNusseltPropagate(new double[] {pe.value()}, new double[] {pe.stdDev()}, null);
    }

    /** The skupinski_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain skupinskiNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("skupinski_nusselt", new String[] {"pe"}, 0, 0, value, stdDev, correlation);
    }

    /** The lyon_nusselt with measured inputs.
     * @param pe measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain lyonNusselt(Measured pe) {
        return lyonNusseltPropagate(new double[] {pe.value()}, new double[] {pe.stdDev()}, null);
    }

    /** The lyon_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain lyonNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("lyon_nusselt", new String[] {"pe"}, 0, 0, value, stdDev, correlation);
    }

    /** The vdi_laminar_mean_nusselt_t with measured inputs.
     * @param re measured input
     * @param pr measured input
     * @param dOverL measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain vdiLaminarMeanNusseltT(Measured re, Measured pr, Measured dOverL) {
        return vdiLaminarMeanNusseltTPropagate(new double[] {re.value(), pr.value(), dOverL.value()}, new double[] {re.stdDev(), pr.stdDev(), dOverL.stdDev()}, null);
    }

    /** The vdi_laminar_mean_nusselt_t with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain vdiLaminarMeanNusseltTPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("vdi_laminar_mean_nusselt_t", new String[] {"re", "pr", "d_over_l"}, 0, 0, value, stdDev, correlation);
    }

    /** The shah_entry_mean_nusselt_t with measured inputs.
     * @param re measured input
     * @param pr measured input
     * @param dOverL measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain shahEntryMeanNusseltT(Measured re, Measured pr, Measured dOverL) {
        return shahEntryMeanNusseltTPropagate(new double[] {re.value(), pr.value(), dOverL.value()}, new double[] {re.stdDev(), pr.stdDev(), dOverL.stdDev()}, null);
    }

    /** The shah_entry_mean_nusselt_t with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain shahEntryMeanNusseltTPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("shah_entry_mean_nusselt_t", new String[] {"re", "pr", "d_over_l"}, 0, 0, value, stdDev, correlation);
    }

    /** The shah_london_rectangular_nusselt_t with measured inputs.
     * @param aspect measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain shahLondonRectangularNusseltT(Measured aspect) {
        return shahLondonRectangularNusseltTPropagate(new double[] {aspect.value()}, new double[] {aspect.stdDev()}, null);
    }

    /** The shah_london_rectangular_nusselt_t with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain shahLondonRectangularNusseltTPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("shah_london_rectangular_nusselt_t", new String[] {"aspect"}, 0, 0, value, stdDev, correlation);
    }

    /** The shah_london_rectangular_nusselt_h1 with measured inputs.
     * @param aspect measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain shahLondonRectangularNusseltH1(Measured aspect) {
        return shahLondonRectangularNusseltH1Propagate(new double[] {aspect.value()}, new double[] {aspect.stdDev()}, null);
    }

    /** The shah_london_rectangular_nusselt_h1 with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain shahLondonRectangularNusseltH1Propagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("shah_london_rectangular_nusselt_h1", new String[] {"aspect"}, 0, 0, value, stdDev, correlation);
    }

    /** The rectangular_hydraulic_diameter with measured inputs.
     * @param width measured input
     * @param height measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain rectangularHydraulicDiameter(Measured width, Measured height) {
        return rectangularHydraulicDiameterPropagate(new double[] {width.value(), height.value()}, new double[] {width.stdDev(), height.stdDev()}, null);
    }

    /** The rectangular_hydraulic_diameter with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain rectangularHydraulicDiameterPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("rectangular_hydraulic_diameter", new String[] {"width", "height"}, 0, 0, value, stdDev, correlation);
    }

    /** The haaland_friction_factor with measured inputs.
     * @param re measured input
     * @param relRoughness measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain haalandFrictionFactor(Measured re, Measured relRoughness) {
        return haalandFrictionFactorPropagate(new double[] {re.value(), relRoughness.value()}, new double[] {re.stdDev(), relRoughness.stdDev()}, null);
    }

    /** The haaland_friction_factor with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain haalandFrictionFactorPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("haaland_friction_factor", new String[] {"re", "rel_roughness"}, 0, 0, value, stdDev, correlation);
    }

    /** The swamee_jain_friction_factor with measured inputs.
     * @param re measured input
     * @param relRoughness measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain swameeJainFrictionFactor(Measured re, Measured relRoughness) {
        return swameeJainFrictionFactorPropagate(new double[] {re.value(), relRoughness.value()}, new double[] {re.stdDev(), relRoughness.stdDev()}, null);
    }

    /** The swamee_jain_friction_factor with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain swameeJainFrictionFactorPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("swamee_jain_friction_factor", new String[] {"re", "rel_roughness"}, 0, 0, value, stdDev, correlation);
    }

    /** The colebrook_friction_factor with measured inputs.
     * @param re measured input
     * @param relRoughness measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain colebrookFrictionFactor(Measured re, Measured relRoughness) {
        return colebrookFrictionFactorPropagate(new double[] {re.value(), relRoughness.value()}, new double[] {re.stdDev(), relRoughness.stdDev()}, null);
    }

    /** The colebrook_friction_factor with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain colebrookFrictionFactorPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("colebrook_friction_factor", new String[] {"re", "rel_roughness"}, 0, 0, value, stdDev, correlation);
    }

    /** The mixed_convection_nusselt with measured inputs.
     * @param nuForced measured input
     * @param nuNatural measured input
     * @param exponent measured input
     * @param assisting the fixed choice
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain mixedConvectionNusselt(Measured nuForced, Measured nuNatural, Measured exponent, int assisting) {
        return mixedConvectionNusseltPropagate(new double[] {nuForced.value(), nuNatural.value(), exponent.value()}, new double[] {nuForced.stdDev(), nuNatural.stdDev(), exponent.stdDev()}, null, assisting);
    }

    /** The mixed_convection_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @param assisting the fixed choice
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain mixedConvectionNusseltPropagate(double[] value, double[] stdDev, double[][] correlation, int assisting) {
        return propagate("mixed_convection_nusselt", new String[] {"nu_forced", "nu_natural", "exponent"}, assisting, 2, value, stdDev, correlation);
    }

    /** The richardson_number with measured inputs.
     * @param gr measured input
     * @param re measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain richardsonNumber(Measured gr, Measured re) {
        return richardsonNumberPropagate(new double[] {gr.value(), re.value()}, new double[] {gr.stdDev(), re.stdDev()}, null);
    }

    /** The richardson_number with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain richardsonNumberPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("richardson_number", new String[] {"gr", "re"}, 0, 0, value, stdDev, correlation);
    }

    /** The popiel_churchill_vertical_cylinder_nusselt with measured inputs.
     * @param ra measured input
     * @param pr measured input
     * @param lOverD measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain popielChurchillVerticalCylinderNusselt(Measured ra, Measured pr, Measured lOverD) {
        return popielChurchillVerticalCylinderNusseltPropagate(new double[] {ra.value(), pr.value(), lOverD.value()}, new double[] {ra.stdDev(), pr.stdDev(), lOverD.stdDev()}, null);
    }

    /** The popiel_churchill_vertical_cylinder_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain popielChurchillVerticalCylinderNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("popiel_churchill_vertical_cylinder_nusselt", new String[] {"ra", "pr", "l_over_d"}, 0, 0, value, stdDev, correlation);
    }

    /** The kuehn_goldstein_horizontal_cylinder_nusselt with measured inputs.
     * @param ra measured input
     * @param pr measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain kuehnGoldsteinHorizontalCylinderNusselt(Measured ra, Measured pr) {
        return kuehnGoldsteinHorizontalCylinderNusseltPropagate(new double[] {ra.value(), pr.value()}, new double[] {ra.stdDev(), pr.stdDev()}, null);
    }

    /** The kuehn_goldstein_horizontal_cylinder_nusselt with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain kuehnGoldsteinHorizontalCylinderNusseltPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("kuehn_goldstein_horizontal_cylinder_nusselt", new String[] {"ra", "pr"}, 0, 0, value, stdDev, correlation);
    }

    /** The straight_fin_efficiency_adiabatic_tip with measured inputs.
     * @param ml measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain straightFinEfficiencyAdiabaticTip(Measured ml) {
        return straightFinEfficiencyAdiabaticTipPropagate(new double[] {ml.value()}, new double[] {ml.stdDev()}, null);
    }

    /** The straight_fin_efficiency_adiabatic_tip with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain straightFinEfficiencyAdiabaticTipPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("straight_fin_efficiency_adiabatic_tip", new String[] {"ml"}, 0, 0, value, stdDev, correlation);
    }

    /** The straight_fin_efficiency_convective_tip with measured inputs.
     * @param ml measured input
     * @param tipParameter measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain straightFinEfficiencyConvectiveTip(Measured ml, Measured tipParameter) {
        return straightFinEfficiencyConvectiveTipPropagate(new double[] {ml.value(), tipParameter.value()}, new double[] {ml.stdDev(), tipParameter.stdDev()}, null);
    }

    /** The straight_fin_efficiency_convective_tip with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain straightFinEfficiencyConvectiveTipPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("straight_fin_efficiency_convective_tip", new String[] {"ml", "tip_parameter"}, 0, 0, value, stdDev, correlation);
    }

    /** The pin_fin_efficiency_adiabatic_tip with measured inputs.
     * @param ml measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain pinFinEfficiencyAdiabaticTip(Measured ml) {
        return pinFinEfficiencyAdiabaticTipPropagate(new double[] {ml.value()}, new double[] {ml.stdDev()}, null);
    }

    /** The pin_fin_efficiency_adiabatic_tip with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain pinFinEfficiencyAdiabaticTipPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("pin_fin_efficiency_adiabatic_tip", new String[] {"ml"}, 0, 0, value, stdDev, correlation);
    }

    /** The pin_fin_efficiency_convective_tip with measured inputs.
     * @param ml measured input
     * @param tipParameter measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain pinFinEfficiencyConvectiveTip(Measured ml, Measured tipParameter) {
        return pinFinEfficiencyConvectiveTipPropagate(new double[] {ml.value(), tipParameter.value()}, new double[] {ml.stdDev(), tipParameter.stdDev()}, null);
    }

    /** The pin_fin_efficiency_convective_tip with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain pinFinEfficiencyConvectiveTipPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("pin_fin_efficiency_convective_tip", new String[] {"ml", "tip_parameter"}, 0, 0, value, stdDev, correlation);
    }

    /** The corrected_fin_length with measured inputs.
     * @param length measured input
     * @param areaOverPerimeter measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain correctedFinLength(Measured length, Measured areaOverPerimeter) {
        return correctedFinLengthPropagate(new double[] {length.value(), areaOverPerimeter.value()}, new double[] {length.stdDev(), areaOverPerimeter.stdDev()}, null);
    }

    /** The corrected_fin_length with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain correctedFinLengthPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("corrected_fin_length", new String[] {"length", "area_over_perimeter"}, 0, 0, value, stdDev, correlation);
    }

    /** The overall_surface_efficiency with measured inputs.
     * @param finEfficiency measured input
     * @param finArea measured input
     * @param totalArea measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain overallSurfaceEfficiency(Measured finEfficiency, Measured finArea, Measured totalArea) {
        return overallSurfaceEfficiencyPropagate(new double[] {finEfficiency.value(), finArea.value(), totalArea.value()}, new double[] {finEfficiency.stdDev(), finArea.stdDev(), totalArea.stdDev()}, null);
    }

    /** The overall_surface_efficiency with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain overallSurfaceEfficiencyPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("overall_surface_efficiency", new String[] {"fin_efficiency", "fin_area", "total_area"}, 0, 0, value, stdDev, correlation);
    }

    /** The annular_fin_efficiency_adiabatic_tip with measured inputs.
     * @param innerMr measured input
     * @param outerMr measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain annularFinEfficiencyAdiabaticTip(Measured innerMr, Measured outerMr) {
        return annularFinEfficiencyAdiabaticTipPropagate(new double[] {innerMr.value(), outerMr.value()}, new double[] {innerMr.stdDev(), outerMr.stdDev()}, null);
    }

    /** The annular_fin_efficiency_adiabatic_tip with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain annularFinEfficiencyAdiabaticTipPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("annular_fin_efficiency_adiabatic_tip", new String[] {"inner_mr", "outer_mr"}, 0, 0, value, stdDev, correlation);
    }

    /** The annular_fin_efficiency_convective_tip with measured inputs.
     * @param innerMr measured input
     * @param outerMr measured input
     * @param tipParameter measured input
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain annularFinEfficiencyConvectiveTip(Measured innerMr, Measured outerMr, Measured tipParameter) {
        return annularFinEfficiencyConvectiveTipPropagate(new double[] {innerMr.value(), outerMr.value(), tipParameter.value()}, new double[] {innerMr.stdDev(), outerMr.stdDev(), tipParameter.stdDev()}, null);
    }

    /** The annular_fin_efficiency_convective_tip with arrays and a correlation matrix.
     * @param value the input values
     * @param stdDev the standard deviations
     * @param correlation row-major correlation matrix, or null for independent inputs
     * @return the uncertain result
     * @throws HtConvException if the C library rejects the call or the output is unavailable
     */
    public static Uncertain annularFinEfficiencyConvectiveTipPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return propagate("annular_fin_efficiency_convective_tip", new String[] {"inner_mr", "outer_mr", "tip_parameter"}, 0, 0, value, stdDev, correlation);
    }
    // END GENERATED UNCERTAINTY OVERLOADS
}

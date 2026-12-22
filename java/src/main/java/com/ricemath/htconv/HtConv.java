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
    private static final Linker LINKER = Linker.nativeLinker();
    private static final SymbolLookup LIBRARY = load();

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

}

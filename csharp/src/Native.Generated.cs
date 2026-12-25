// Generated from capi/include/ricemath_htconv.h. Do not edit by hand.
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.HtConv;

internal static partial class Native
{
    internal const string Library = "ricemath_ht_conv_capi";

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_dittus_boelter_nusselt(double re, double pr, int heatFlow, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_dittus_boelter_nusselt_f32(float re, float pr, int heatFlow, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_gnielinski_nusselt(double re, double pr, double fd, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_gnielinski_nusselt_f32(float re, float pr, float fd, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_petukhov_friction_factor(double re, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_petukhov_friction_factor_f32(float re, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_sieder_tate_turbulent_nusselt(double re, double pr, double viscosityRatio, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_sieder_tate_turbulent_nusselt_f32(float re, float pr, float viscosityRatio, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_colburn_nusselt(double re, double pr, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_colburn_nusselt_f32(float re, float pr, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_petukhov_nusselt(double re, double pr, double fd, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_petukhov_nusselt_f32(float re, float pr, float fd, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_hausen_nusselt(double re, double pr, double dOverL, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_hausen_nusselt_f32(float re, float pr, float dOverL, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_sieder_tate_laminar_nusselt(double re, double pr, double dOverL, double viscosityRatio, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_sieder_tate_laminar_nusselt_f32(float re, float pr, float dOverL, float viscosityRatio, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_flat_plate_laminar_local_nusselt(double re, double pr, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_flat_plate_laminar_local_nusselt_f32(float re, float pr, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_flat_plate_laminar_average_nusselt(double re, double pr, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_flat_plate_laminar_average_nusselt_f32(float re, float pr, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_flat_plate_turbulent_local_nusselt(double re, double pr, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_flat_plate_turbulent_local_nusselt_f32(float re, float pr, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_flat_plate_mixed_average_nusselt(double re, double pr, double reC, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_flat_plate_mixed_average_nusselt_f32(float re, float pr, float reC, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_churchill_ozoe_flat_plate_local_nusselt(double re, double pr, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_churchill_ozoe_flat_plate_local_nusselt_f32(float re, float pr, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_churchill_bernstein_cylinder_nusselt(double re, double pr, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_churchill_bernstein_cylinder_nusselt_f32(float re, float pr, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_zukauskas_cylinder_nusselt(double re, double pr, double prWall, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_zukauskas_cylinder_nusselt_f32(float re, float pr, float prWall, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_whitaker_sphere_nusselt(double re, double pr, double viscosityRatio, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_whitaker_sphere_nusselt_f32(float re, float pr, float viscosityRatio, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_churchill_chu_vertical_plate_nusselt(double ra, double pr, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_churchill_chu_vertical_plate_nusselt_f32(float ra, float pr, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_churchill_chu_vertical_plate_laminar_nusselt(double ra, double pr, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_churchill_chu_vertical_plate_laminar_nusselt_f32(float ra, float pr, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_churchill_chu_horizontal_cylinder_nusselt(double ra, double pr, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_churchill_chu_horizontal_cylinder_nusselt_f32(float ra, float pr, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_churchill_sphere_natural_nusselt(double ra, double pr, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_churchill_sphere_natural_nusselt_f32(float ra, float pr, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_horizontal_plate_upper_hot_nusselt(double ra, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_horizontal_plate_upper_hot_nusselt_f32(float ra, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_horizontal_plate_lower_hot_nusselt(double ra, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_horizontal_plate_lower_hot_nusselt_f32(float ra, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_hollands_horizontal_enclosure_nusselt(double ra, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_hollands_horizontal_enclosure_nusselt_f32(float ra, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_globe_dropkin_horizontal_enclosure_nusselt(double ra, double pr, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_globe_dropkin_horizontal_enclosure_nusselt_f32(float ra, float pr, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_catton_vertical_enclosure_nusselt(double ra, double pr, double hOverL, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_catton_vertical_enclosure_nusselt_f32(float ra, float pr, float hOverL, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_macgregor_emery_vertical_enclosure_nusselt(double ra, double pr, double hOverL, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_macgregor_emery_vertical_enclosure_nusselt_f32(float ra, float pr, float hOverL, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_concentric_cylinders_conductivity_ratio(double ra, double pr, double diameterRatio, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_concentric_cylinders_conductivity_ratio_f32(float ra, float pr, float diameterRatio, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_concentric_spheres_conductivity_ratio(double ra, double pr, double diameterRatio, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_concentric_spheres_conductivity_ratio_f32(float ra, float pr, float diameterRatio, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_zukauskas_tube_bank_nusselt(int layout, double re, double pr, double prWall, double stOverSl, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_zukauskas_tube_bank_nusselt_f32(int layout, float re, float pr, float prWall, float stOverSl, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_zukauskas_row_correction(int layout, uint rows, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_zukauskas_row_correction_f32(int layout, uint rows, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_tube_bank_max_velocity_ratio(int layout, double stOverD, double slOverD, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_tube_bank_max_velocity_ratio_f32(int layout, float stOverD, float slOverD, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_fand_cylinder_nusselt(double re, double pr, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_fand_cylinder_nusselt_f32(float re, float pr, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_perkins_leppert_cylinder_nusselt(double re, double pr, double viscosityRatio, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_perkins_leppert_cylinder_nusselt_f32(float re, float pr, float viscosityRatio, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_sanitjai_goldstein_cylinder_nusselt(double re, double pr, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_sanitjai_goldstein_cylinder_nusselt_f32(float re, float pr, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_flat_plate_laminar_heat_flux_local_nusselt(double re, double pr, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_flat_plate_laminar_heat_flux_local_nusselt_f32(float re, float pr, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt(double re, double pr, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt_f32(float re, float pr, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_churchill_ozoe_heat_flux_local_nusselt(double re, double pr, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_churchill_ozoe_heat_flux_local_nusselt_f32(float re, float pr, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_unheated_start_laminar_factor(double xiOverX, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_unheated_start_laminar_factor_f32(float xiOverX, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_unheated_start_turbulent_factor(double xiOverX, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_unheated_start_turbulent_factor_f32(float xiOverX, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_seban_shimazaki_nusselt(double pe, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_seban_shimazaki_nusselt_f32(float pe, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_skupinski_nusselt(double pe, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_skupinski_nusselt_f32(float pe, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_lyon_nusselt(double pe, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_lyon_nusselt_f32(float pe, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_vdi_laminar_mean_nusselt_t(double re, double pr, double dOverL, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_vdi_laminar_mean_nusselt_t_f32(float re, float pr, float dOverL, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_shah_entry_mean_nusselt_t(double re, double pr, double dOverL, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_shah_entry_mean_nusselt_t_f32(float re, float pr, float dOverL, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_shah_london_rectangular_nusselt_t(double aspect, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_shah_london_rectangular_nusselt_t_f32(float aspect, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_shah_london_rectangular_nusselt_h1(double aspect, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_shah_london_rectangular_nusselt_h1_f32(float aspect, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_rectangular_hydraulic_diameter(double width, double height, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_rectangular_hydraulic_diameter_f32(float width, float height, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_haaland_friction_factor(double re, double relRoughness, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_haaland_friction_factor_f32(float re, float relRoughness, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_swamee_jain_friction_factor(double re, double relRoughness, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_swamee_jain_friction_factor_f32(float re, float relRoughness, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_colebrook_friction_factor(double re, double relRoughness, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_colebrook_friction_factor_f32(float re, float relRoughness, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_mixed_convection_nusselt(double nuForced, double nuNatural, double exponent, int assisting, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_mixed_convection_nusselt_f32(float nuForced, float nuNatural, float exponent, int assisting, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_richardson_number(double gr, double re, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_richardson_number_f32(float gr, float re, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_popiel_churchill_vertical_cylinder_nusselt(double ra, double pr, double lOverD, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_popiel_churchill_vertical_cylinder_nusselt_f32(float ra, float pr, float lOverD, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt(double ra, double pr, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt_f32(float ra, float pr, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_straight_fin_efficiency_adiabatic_tip(double ml, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_straight_fin_efficiency_adiabatic_tip_f32(float ml, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_straight_fin_efficiency_convective_tip(double ml, double tipParameter, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_straight_fin_efficiency_convective_tip_f32(float ml, float tipParameter, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_pin_fin_efficiency_adiabatic_tip(double ml, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_pin_fin_efficiency_adiabatic_tip_f32(float ml, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_pin_fin_efficiency_convective_tip(double ml, double tipParameter, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_pin_fin_efficiency_convective_tip_f32(float ml, float tipParameter, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_corrected_fin_length(double length, double areaOverPerimeter, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_corrected_fin_length_f32(float length, float areaOverPerimeter, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_overall_surface_efficiency(double finEfficiency, double finArea, double totalArea, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_overall_surface_efficiency_f32(float finEfficiency, float finArea, float totalArea, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_annular_fin_efficiency_adiabatic_tip(double innerMr, double outerMr, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_annular_fin_efficiency_adiabatic_tip_f32(float innerMr, float outerMr, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_annular_fin_efficiency_convective_tip(double innerMr, double outerMr, double tipParameter, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_annular_fin_efficiency_convective_tip_f32(float innerMr, float outerMr, float tipParameter, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_rohsenow_heat_flux(double rl, double rv, double ml, double kl, double cpl, double hfg, double st, double g, double csf, double n, double deltaT, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_rohsenow_heat_flux_f32(float rl, float rv, float ml, float kl, float cpl, float hfg, float st, float g, float csf, float n, float deltaT, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_rohsenow_excess_temperature(double rl, double rv, double ml, double kl, double cpl, double hfg, double st, double g, double csf, double n, double heatFlux, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_rohsenow_excess_temperature_f32(float rl, float rv, float ml, float kl, float cpl, float hfg, float st, float g, float csf, float n, float heatFlux, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_zuber_critical_heat_flux(double rl, double rv, double ml, double kl, double cpl, double hfg, double st, double g, double constant, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_zuber_critical_heat_flux_f32(float rl, float rv, float ml, float kl, float cpl, float hfg, float st, float g, float constant, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_nusselt_film_thickness(double rl, double rv, double ml, double kl, double cpl, double hfg, double st, double g, double x, double deltaT, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_nusselt_film_thickness_f32(float rl, float rv, float ml, float kl, float cpl, float hfg, float st, float g, float x, float deltaT, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_nusselt_film_local_coefficient(double rl, double rv, double ml, double kl, double cpl, double hfg, double st, double g, double x, double deltaT, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_nusselt_film_local_coefficient_f32(float rl, float rv, float ml, float kl, float cpl, float hfg, float st, float g, float x, float deltaT, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_nusselt_film_condensation_plate(double rl, double rv, double ml, double kl, double cpl, double hfg, double st, double g, double length, double deltaT, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_nusselt_film_condensation_plate_f32(float rl, float rv, float ml, float kl, float cpl, float hfg, float st, float g, float length, float deltaT, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_condensate_flow_per_width(double meanCoefficient, double deltaT, double length, double latentHeat, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_condensate_flow_per_width_f32(float meanCoefficient, float deltaT, float length, float latentHeat, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_film_reynolds_number(double flow, double liquidViscosity, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_film_reynolds_number_f32(float flow, float liquidViscosity, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_inclined_plate_gravity(double g, double angle, out NativeEstimate output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_htconv_inclined_plate_gravity_f32(float g, float angle, out NativeEstimateF32 output, ref NativeDetail detail);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial double rm_htconv_zuber_large_plate_constant();

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial float rm_htconv_zuber_large_plate_constant_f32();
}

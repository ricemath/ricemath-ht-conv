// Generated from capi/include/ricemath_htconv.h. Do not edit by hand.
namespace RiceMath.HtConv;

/// <summary>Heat-transfer correlations that call the C library.</summary>
public static partial class HtConv
{
    /// <summary>Calls <c>rm_htconv_dittus_boelter_nusselt</c>.</summary>
    public static Estimate DittusBoelterNusselt(double re, double pr, HeatFlow heatFlow)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_dittus_boelter_nusselt(re, pr, (int)heatFlow, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_dittus_boelter_nusselt_f32</c>.</summary>
    public static EstimateF32 DittusBoelterNusselt(float re, float pr, HeatFlow heatFlow)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_dittus_boelter_nusselt_f32(re, pr, (int)heatFlow, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_gnielinski_nusselt</c>.</summary>
    public static Estimate GnielinskiNusselt(double re, double pr, double fd)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_gnielinski_nusselt(re, pr, fd, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_gnielinski_nusselt_f32</c>.</summary>
    public static EstimateF32 GnielinskiNusselt(float re, float pr, float fd)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_gnielinski_nusselt_f32(re, pr, fd, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_petukhov_friction_factor</c>.</summary>
    public static Estimate PetukhovFrictionFactor(double re)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_petukhov_friction_factor(re, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_petukhov_friction_factor_f32</c>.</summary>
    public static EstimateF32 PetukhovFrictionFactor(float re)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_petukhov_friction_factor_f32(re, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_sieder_tate_turbulent_nusselt</c>.</summary>
    public static Estimate SiederTateTurbulentNusselt(double re, double pr, double viscosityRatio)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_sieder_tate_turbulent_nusselt(re, pr, viscosityRatio, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_sieder_tate_turbulent_nusselt_f32</c>.</summary>
    public static EstimateF32 SiederTateTurbulentNusselt(float re, float pr, float viscosityRatio)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_sieder_tate_turbulent_nusselt_f32(re, pr, viscosityRatio, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_colburn_nusselt</c>.</summary>
    public static Estimate ColburnNusselt(double re, double pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_colburn_nusselt(re, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_colburn_nusselt_f32</c>.</summary>
    public static EstimateF32 ColburnNusselt(float re, float pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_colburn_nusselt_f32(re, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_petukhov_nusselt</c>.</summary>
    public static Estimate PetukhovNusselt(double re, double pr, double fd)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_petukhov_nusselt(re, pr, fd, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_petukhov_nusselt_f32</c>.</summary>
    public static EstimateF32 PetukhovNusselt(float re, float pr, float fd)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_petukhov_nusselt_f32(re, pr, fd, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_hausen_nusselt</c>.</summary>
    public static Estimate HausenNusselt(double re, double pr, double dOverL)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_hausen_nusselt(re, pr, dOverL, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_hausen_nusselt_f32</c>.</summary>
    public static EstimateF32 HausenNusselt(float re, float pr, float dOverL)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_hausen_nusselt_f32(re, pr, dOverL, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_sieder_tate_laminar_nusselt</c>.</summary>
    public static Estimate SiederTateLaminarNusselt(double re, double pr, double dOverL, double viscosityRatio)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_sieder_tate_laminar_nusselt(re, pr, dOverL, viscosityRatio, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_sieder_tate_laminar_nusselt_f32</c>.</summary>
    public static EstimateF32 SiederTateLaminarNusselt(float re, float pr, float dOverL, float viscosityRatio)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_sieder_tate_laminar_nusselt_f32(re, pr, dOverL, viscosityRatio, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_flat_plate_laminar_local_nusselt</c>.</summary>
    public static Estimate FlatPlateLaminarLocalNusselt(double re, double pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_flat_plate_laminar_local_nusselt(re, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_flat_plate_laminar_local_nusselt_f32</c>.</summary>
    public static EstimateF32 FlatPlateLaminarLocalNusselt(float re, float pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_flat_plate_laminar_local_nusselt_f32(re, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_flat_plate_laminar_average_nusselt</c>.</summary>
    public static Estimate FlatPlateLaminarAverageNusselt(double re, double pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_flat_plate_laminar_average_nusselt(re, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_flat_plate_laminar_average_nusselt_f32</c>.</summary>
    public static EstimateF32 FlatPlateLaminarAverageNusselt(float re, float pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_flat_plate_laminar_average_nusselt_f32(re, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_flat_plate_turbulent_local_nusselt</c>.</summary>
    public static Estimate FlatPlateTurbulentLocalNusselt(double re, double pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_flat_plate_turbulent_local_nusselt(re, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_flat_plate_turbulent_local_nusselt_f32</c>.</summary>
    public static EstimateF32 FlatPlateTurbulentLocalNusselt(float re, float pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_flat_plate_turbulent_local_nusselt_f32(re, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_flat_plate_mixed_average_nusselt</c>.</summary>
    public static Estimate FlatPlateMixedAverageNusselt(double re, double pr, double reC)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_flat_plate_mixed_average_nusselt(re, pr, reC, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_flat_plate_mixed_average_nusselt_f32</c>.</summary>
    public static EstimateF32 FlatPlateMixedAverageNusselt(float re, float pr, float reC)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_flat_plate_mixed_average_nusselt_f32(re, pr, reC, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_churchill_ozoe_flat_plate_local_nusselt</c>.</summary>
    public static Estimate ChurchillOzoeFlatPlateLocalNusselt(double re, double pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_churchill_ozoe_flat_plate_local_nusselt(re, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_churchill_ozoe_flat_plate_local_nusselt_f32</c>.</summary>
    public static EstimateF32 ChurchillOzoeFlatPlateLocalNusselt(float re, float pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_churchill_ozoe_flat_plate_local_nusselt_f32(re, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_churchill_bernstein_cylinder_nusselt</c>.</summary>
    public static Estimate ChurchillBernsteinCylinderNusselt(double re, double pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_churchill_bernstein_cylinder_nusselt(re, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_churchill_bernstein_cylinder_nusselt_f32</c>.</summary>
    public static EstimateF32 ChurchillBernsteinCylinderNusselt(float re, float pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_churchill_bernstein_cylinder_nusselt_f32(re, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_zukauskas_cylinder_nusselt</c>.</summary>
    public static Estimate ZukauskasCylinderNusselt(double re, double pr, double prWall)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_zukauskas_cylinder_nusselt(re, pr, prWall, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_zukauskas_cylinder_nusselt_f32</c>.</summary>
    public static EstimateF32 ZukauskasCylinderNusselt(float re, float pr, float prWall)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_zukauskas_cylinder_nusselt_f32(re, pr, prWall, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_whitaker_sphere_nusselt</c>.</summary>
    public static Estimate WhitakerSphereNusselt(double re, double pr, double viscosityRatio)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_whitaker_sphere_nusselt(re, pr, viscosityRatio, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_whitaker_sphere_nusselt_f32</c>.</summary>
    public static EstimateF32 WhitakerSphereNusselt(float re, float pr, float viscosityRatio)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_whitaker_sphere_nusselt_f32(re, pr, viscosityRatio, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_churchill_chu_vertical_plate_nusselt</c>.</summary>
    public static Estimate ChurchillChuVerticalPlateNusselt(double ra, double pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_churchill_chu_vertical_plate_nusselt(ra, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_churchill_chu_vertical_plate_nusselt_f32</c>.</summary>
    public static EstimateF32 ChurchillChuVerticalPlateNusselt(float ra, float pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_churchill_chu_vertical_plate_nusselt_f32(ra, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_churchill_chu_vertical_plate_laminar_nusselt</c>.</summary>
    public static Estimate ChurchillChuVerticalPlateLaminarNusselt(double ra, double pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_churchill_chu_vertical_plate_laminar_nusselt(ra, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_churchill_chu_vertical_plate_laminar_nusselt_f32</c>.</summary>
    public static EstimateF32 ChurchillChuVerticalPlateLaminarNusselt(float ra, float pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_churchill_chu_vertical_plate_laminar_nusselt_f32(ra, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_churchill_chu_horizontal_cylinder_nusselt</c>.</summary>
    public static Estimate ChurchillChuHorizontalCylinderNusselt(double ra, double pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_churchill_chu_horizontal_cylinder_nusselt(ra, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_churchill_chu_horizontal_cylinder_nusselt_f32</c>.</summary>
    public static EstimateF32 ChurchillChuHorizontalCylinderNusselt(float ra, float pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_churchill_chu_horizontal_cylinder_nusselt_f32(ra, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_churchill_sphere_natural_nusselt</c>.</summary>
    public static Estimate ChurchillSphereNaturalNusselt(double ra, double pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_churchill_sphere_natural_nusselt(ra, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_churchill_sphere_natural_nusselt_f32</c>.</summary>
    public static EstimateF32 ChurchillSphereNaturalNusselt(float ra, float pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_churchill_sphere_natural_nusselt_f32(ra, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_horizontal_plate_upper_hot_nusselt</c>.</summary>
    public static Estimate HorizontalPlateUpperHotNusselt(double ra)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_horizontal_plate_upper_hot_nusselt(ra, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_horizontal_plate_upper_hot_nusselt_f32</c>.</summary>
    public static EstimateF32 HorizontalPlateUpperHotNusselt(float ra)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_horizontal_plate_upper_hot_nusselt_f32(ra, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_horizontal_plate_lower_hot_nusselt</c>.</summary>
    public static Estimate HorizontalPlateLowerHotNusselt(double ra)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_horizontal_plate_lower_hot_nusselt(ra, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_horizontal_plate_lower_hot_nusselt_f32</c>.</summary>
    public static EstimateF32 HorizontalPlateLowerHotNusselt(float ra)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_horizontal_plate_lower_hot_nusselt_f32(ra, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_hollands_horizontal_enclosure_nusselt</c>.</summary>
    public static Estimate HollandsHorizontalEnclosureNusselt(double ra)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_hollands_horizontal_enclosure_nusselt(ra, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_hollands_horizontal_enclosure_nusselt_f32</c>.</summary>
    public static EstimateF32 HollandsHorizontalEnclosureNusselt(float ra)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_hollands_horizontal_enclosure_nusselt_f32(ra, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_globe_dropkin_horizontal_enclosure_nusselt</c>.</summary>
    public static Estimate GlobeDropkinHorizontalEnclosureNusselt(double ra, double pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_globe_dropkin_horizontal_enclosure_nusselt(ra, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_globe_dropkin_horizontal_enclosure_nusselt_f32</c>.</summary>
    public static EstimateF32 GlobeDropkinHorizontalEnclosureNusselt(float ra, float pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_globe_dropkin_horizontal_enclosure_nusselt_f32(ra, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_catton_vertical_enclosure_nusselt</c>.</summary>
    public static Estimate CattonVerticalEnclosureNusselt(double ra, double pr, double hOverL)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_catton_vertical_enclosure_nusselt(ra, pr, hOverL, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_catton_vertical_enclosure_nusselt_f32</c>.</summary>
    public static EstimateF32 CattonVerticalEnclosureNusselt(float ra, float pr, float hOverL)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_catton_vertical_enclosure_nusselt_f32(ra, pr, hOverL, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_macgregor_emery_vertical_enclosure_nusselt</c>.</summary>
    public static Estimate MacgregorEmeryVerticalEnclosureNusselt(double ra, double pr, double hOverL)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_macgregor_emery_vertical_enclosure_nusselt(ra, pr, hOverL, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_macgregor_emery_vertical_enclosure_nusselt_f32</c>.</summary>
    public static EstimateF32 MacgregorEmeryVerticalEnclosureNusselt(float ra, float pr, float hOverL)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_macgregor_emery_vertical_enclosure_nusselt_f32(ra, pr, hOverL, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_concentric_cylinders_conductivity_ratio</c>.</summary>
    public static Estimate ConcentricCylindersConductivityRatio(double ra, double pr, double diameterRatio)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_concentric_cylinders_conductivity_ratio(ra, pr, diameterRatio, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_concentric_cylinders_conductivity_ratio_f32</c>.</summary>
    public static EstimateF32 ConcentricCylindersConductivityRatio(float ra, float pr, float diameterRatio)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_concentric_cylinders_conductivity_ratio_f32(ra, pr, diameterRatio, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_concentric_spheres_conductivity_ratio</c>.</summary>
    public static Estimate ConcentricSpheresConductivityRatio(double ra, double pr, double diameterRatio)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_concentric_spheres_conductivity_ratio(ra, pr, diameterRatio, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_concentric_spheres_conductivity_ratio_f32</c>.</summary>
    public static EstimateF32 ConcentricSpheresConductivityRatio(float ra, float pr, float diameterRatio)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_concentric_spheres_conductivity_ratio_f32(ra, pr, diameterRatio, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_zukauskas_tube_bank_nusselt</c>.</summary>
    public static Estimate ZukauskasTubeBankNusselt(TubeLayout layout, double re, double pr, double prWall, double stOverSl)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_zukauskas_tube_bank_nusselt((int)layout, re, pr, prWall, stOverSl, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_zukauskas_tube_bank_nusselt_f32</c>.</summary>
    public static EstimateF32 ZukauskasTubeBankNusselt(TubeLayout layout, float re, float pr, float prWall, float stOverSl)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_zukauskas_tube_bank_nusselt_f32((int)layout, re, pr, prWall, stOverSl, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_zukauskas_row_correction</c>.</summary>
    public static Estimate ZukauskasRowCorrection(TubeLayout layout, uint rows)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_zukauskas_row_correction((int)layout, rows, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_zukauskas_row_correction_f32</c>.</summary>
    public static EstimateF32 ZukauskasRowCorrectionF32(TubeLayout layout, uint rows)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_zukauskas_row_correction_f32((int)layout, rows, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_tube_bank_max_velocity_ratio</c>.</summary>
    public static Estimate TubeBankMaxVelocityRatio(TubeLayout layout, double stOverD, double slOverD)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_tube_bank_max_velocity_ratio((int)layout, stOverD, slOverD, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_tube_bank_max_velocity_ratio_f32</c>.</summary>
    public static EstimateF32 TubeBankMaxVelocityRatio(TubeLayout layout, float stOverD, float slOverD)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_tube_bank_max_velocity_ratio_f32((int)layout, stOverD, slOverD, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_fand_cylinder_nusselt</c>.</summary>
    public static Estimate FandCylinderNusselt(double re, double pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_fand_cylinder_nusselt(re, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_fand_cylinder_nusselt_f32</c>.</summary>
    public static EstimateF32 FandCylinderNusselt(float re, float pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_fand_cylinder_nusselt_f32(re, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_perkins_leppert_cylinder_nusselt</c>.</summary>
    public static Estimate PerkinsLeppertCylinderNusselt(double re, double pr, double viscosityRatio)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_perkins_leppert_cylinder_nusselt(re, pr, viscosityRatio, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_perkins_leppert_cylinder_nusselt_f32</c>.</summary>
    public static EstimateF32 PerkinsLeppertCylinderNusselt(float re, float pr, float viscosityRatio)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_perkins_leppert_cylinder_nusselt_f32(re, pr, viscosityRatio, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_sanitjai_goldstein_cylinder_nusselt</c>.</summary>
    public static Estimate SanitjaiGoldsteinCylinderNusselt(double re, double pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_sanitjai_goldstein_cylinder_nusselt(re, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_sanitjai_goldstein_cylinder_nusselt_f32</c>.</summary>
    public static EstimateF32 SanitjaiGoldsteinCylinderNusselt(float re, float pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_sanitjai_goldstein_cylinder_nusselt_f32(re, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_flat_plate_laminar_heat_flux_local_nusselt</c>.</summary>
    public static Estimate FlatPlateLaminarHeatFluxLocalNusselt(double re, double pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_flat_plate_laminar_heat_flux_local_nusselt(re, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_flat_plate_laminar_heat_flux_local_nusselt_f32</c>.</summary>
    public static EstimateF32 FlatPlateLaminarHeatFluxLocalNusselt(float re, float pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_flat_plate_laminar_heat_flux_local_nusselt_f32(re, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt</c>.</summary>
    public static Estimate FlatPlateTurbulentHeatFluxLocalNusselt(double re, double pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt(re, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt_f32</c>.</summary>
    public static EstimateF32 FlatPlateTurbulentHeatFluxLocalNusselt(float re, float pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt_f32(re, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_churchill_ozoe_heat_flux_local_nusselt</c>.</summary>
    public static Estimate ChurchillOzoeHeatFluxLocalNusselt(double re, double pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_churchill_ozoe_heat_flux_local_nusselt(re, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_churchill_ozoe_heat_flux_local_nusselt_f32</c>.</summary>
    public static EstimateF32 ChurchillOzoeHeatFluxLocalNusselt(float re, float pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_churchill_ozoe_heat_flux_local_nusselt_f32(re, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_unheated_start_laminar_factor</c>.</summary>
    public static Estimate UnheatedStartLaminarFactor(double xiOverX)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_unheated_start_laminar_factor(xiOverX, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_unheated_start_laminar_factor_f32</c>.</summary>
    public static EstimateF32 UnheatedStartLaminarFactor(float xiOverX)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_unheated_start_laminar_factor_f32(xiOverX, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_unheated_start_turbulent_factor</c>.</summary>
    public static Estimate UnheatedStartTurbulentFactor(double xiOverX)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_unheated_start_turbulent_factor(xiOverX, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_unheated_start_turbulent_factor_f32</c>.</summary>
    public static EstimateF32 UnheatedStartTurbulentFactor(float xiOverX)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_unheated_start_turbulent_factor_f32(xiOverX, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_seban_shimazaki_nusselt</c>.</summary>
    public static Estimate SebanShimazakiNusselt(double pe)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_seban_shimazaki_nusselt(pe, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_seban_shimazaki_nusselt_f32</c>.</summary>
    public static EstimateF32 SebanShimazakiNusselt(float pe)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_seban_shimazaki_nusselt_f32(pe, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_skupinski_nusselt</c>.</summary>
    public static Estimate SkupinskiNusselt(double pe)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_skupinski_nusselt(pe, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_skupinski_nusselt_f32</c>.</summary>
    public static EstimateF32 SkupinskiNusselt(float pe)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_skupinski_nusselt_f32(pe, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_lyon_nusselt</c>.</summary>
    public static Estimate LyonNusselt(double pe)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_lyon_nusselt(pe, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_lyon_nusselt_f32</c>.</summary>
    public static EstimateF32 LyonNusselt(float pe)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_lyon_nusselt_f32(pe, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_vdi_laminar_mean_nusselt_t</c>.</summary>
    public static Estimate VdiLaminarMeanNusseltT(double re, double pr, double dOverL)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_vdi_laminar_mean_nusselt_t(re, pr, dOverL, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_vdi_laminar_mean_nusselt_t_f32</c>.</summary>
    public static EstimateF32 VdiLaminarMeanNusseltT(float re, float pr, float dOverL)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_vdi_laminar_mean_nusselt_t_f32(re, pr, dOverL, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_shah_entry_mean_nusselt_t</c>.</summary>
    public static Estimate ShahEntryMeanNusseltT(double re, double pr, double dOverL)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_shah_entry_mean_nusselt_t(re, pr, dOverL, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_shah_entry_mean_nusselt_t_f32</c>.</summary>
    public static EstimateF32 ShahEntryMeanNusseltT(float re, float pr, float dOverL)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_shah_entry_mean_nusselt_t_f32(re, pr, dOverL, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_shah_london_rectangular_nusselt_t</c>.</summary>
    public static Estimate ShahLondonRectangularNusseltT(double aspect)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_shah_london_rectangular_nusselt_t(aspect, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_shah_london_rectangular_nusselt_t_f32</c>.</summary>
    public static EstimateF32 ShahLondonRectangularNusseltT(float aspect)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_shah_london_rectangular_nusselt_t_f32(aspect, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_shah_london_rectangular_nusselt_h1</c>.</summary>
    public static Estimate ShahLondonRectangularNusseltH1(double aspect)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_shah_london_rectangular_nusselt_h1(aspect, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_shah_london_rectangular_nusselt_h1_f32</c>.</summary>
    public static EstimateF32 ShahLondonRectangularNusseltH1(float aspect)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_shah_london_rectangular_nusselt_h1_f32(aspect, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_rectangular_hydraulic_diameter</c>.</summary>
    public static Estimate RectangularHydraulicDiameter(double width, double height)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_rectangular_hydraulic_diameter(width, height, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_rectangular_hydraulic_diameter_f32</c>.</summary>
    public static EstimateF32 RectangularHydraulicDiameter(float width, float height)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_rectangular_hydraulic_diameter_f32(width, height, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_haaland_friction_factor</c>.</summary>
    public static Estimate HaalandFrictionFactor(double re, double relRoughness)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_haaland_friction_factor(re, relRoughness, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_haaland_friction_factor_f32</c>.</summary>
    public static EstimateF32 HaalandFrictionFactor(float re, float relRoughness)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_haaland_friction_factor_f32(re, relRoughness, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_swamee_jain_friction_factor</c>.</summary>
    public static Estimate SwameeJainFrictionFactor(double re, double relRoughness)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_swamee_jain_friction_factor(re, relRoughness, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_swamee_jain_friction_factor_f32</c>.</summary>
    public static EstimateF32 SwameeJainFrictionFactor(float re, float relRoughness)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_swamee_jain_friction_factor_f32(re, relRoughness, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_colebrook_friction_factor</c>.</summary>
    public static Estimate ColebrookFrictionFactor(double re, double relRoughness)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_colebrook_friction_factor(re, relRoughness, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_colebrook_friction_factor_f32</c>.</summary>
    public static EstimateF32 ColebrookFrictionFactor(float re, float relRoughness)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_colebrook_friction_factor_f32(re, relRoughness, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_mixed_convection_nusselt</c>.</summary>
    public static Estimate MixedConvectionNusselt(double nuForced, double nuNatural, double exponent, bool assisting)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_mixed_convection_nusselt(nuForced, nuNatural, exponent, assisting ? 1 : 0, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_mixed_convection_nusselt_f32</c>.</summary>
    public static EstimateF32 MixedConvectionNusselt(float nuForced, float nuNatural, float exponent, bool assisting)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_mixed_convection_nusselt_f32(nuForced, nuNatural, exponent, assisting ? 1 : 0, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_richardson_number</c>.</summary>
    public static Estimate RichardsonNumber(double gr, double re)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_richardson_number(gr, re, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_richardson_number_f32</c>.</summary>
    public static EstimateF32 RichardsonNumber(float gr, float re)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_richardson_number_f32(gr, re, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_popiel_churchill_vertical_cylinder_nusselt</c>.</summary>
    public static Estimate PopielChurchillVerticalCylinderNusselt(double ra, double pr, double lOverD)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_popiel_churchill_vertical_cylinder_nusselt(ra, pr, lOverD, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_popiel_churchill_vertical_cylinder_nusselt_f32</c>.</summary>
    public static EstimateF32 PopielChurchillVerticalCylinderNusselt(float ra, float pr, float lOverD)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_popiel_churchill_vertical_cylinder_nusselt_f32(ra, pr, lOverD, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt</c>.</summary>
    public static Estimate KuehnGoldsteinHorizontalCylinderNusselt(double ra, double pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt(ra, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt_f32</c>.</summary>
    public static EstimateF32 KuehnGoldsteinHorizontalCylinderNusselt(float ra, float pr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt_f32(ra, pr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_straight_fin_efficiency_adiabatic_tip</c>.</summary>
    public static Estimate StraightFinEfficiencyAdiabaticTip(double ml)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_straight_fin_efficiency_adiabatic_tip(ml, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_straight_fin_efficiency_adiabatic_tip_f32</c>.</summary>
    public static EstimateF32 StraightFinEfficiencyAdiabaticTip(float ml)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_straight_fin_efficiency_adiabatic_tip_f32(ml, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_straight_fin_efficiency_convective_tip</c>.</summary>
    public static Estimate StraightFinEfficiencyConvectiveTip(double ml, double tipParameter)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_straight_fin_efficiency_convective_tip(ml, tipParameter, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_straight_fin_efficiency_convective_tip_f32</c>.</summary>
    public static EstimateF32 StraightFinEfficiencyConvectiveTip(float ml, float tipParameter)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_straight_fin_efficiency_convective_tip_f32(ml, tipParameter, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_pin_fin_efficiency_adiabatic_tip</c>.</summary>
    public static Estimate PinFinEfficiencyAdiabaticTip(double ml)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_pin_fin_efficiency_adiabatic_tip(ml, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_pin_fin_efficiency_adiabatic_tip_f32</c>.</summary>
    public static EstimateF32 PinFinEfficiencyAdiabaticTip(float ml)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_pin_fin_efficiency_adiabatic_tip_f32(ml, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_pin_fin_efficiency_convective_tip</c>.</summary>
    public static Estimate PinFinEfficiencyConvectiveTip(double ml, double tipParameter)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_pin_fin_efficiency_convective_tip(ml, tipParameter, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_pin_fin_efficiency_convective_tip_f32</c>.</summary>
    public static EstimateF32 PinFinEfficiencyConvectiveTip(float ml, float tipParameter)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_pin_fin_efficiency_convective_tip_f32(ml, tipParameter, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_corrected_fin_length</c>.</summary>
    public static Estimate CorrectedFinLength(double length, double areaOverPerimeter)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_corrected_fin_length(length, areaOverPerimeter, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_corrected_fin_length_f32</c>.</summary>
    public static EstimateF32 CorrectedFinLength(float length, float areaOverPerimeter)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_corrected_fin_length_f32(length, areaOverPerimeter, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_overall_surface_efficiency</c>.</summary>
    public static Estimate OverallSurfaceEfficiency(double finEfficiency, double finArea, double totalArea)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_overall_surface_efficiency(finEfficiency, finArea, totalArea, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_overall_surface_efficiency_f32</c>.</summary>
    public static EstimateF32 OverallSurfaceEfficiency(float finEfficiency, float finArea, float totalArea)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_overall_surface_efficiency_f32(finEfficiency, finArea, totalArea, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_annular_fin_efficiency_adiabatic_tip</c>.</summary>
    public static Estimate AnnularFinEfficiencyAdiabaticTip(double innerMr, double outerMr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_annular_fin_efficiency_adiabatic_tip(innerMr, outerMr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_annular_fin_efficiency_adiabatic_tip_f32</c>.</summary>
    public static EstimateF32 AnnularFinEfficiencyAdiabaticTip(float innerMr, float outerMr)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_annular_fin_efficiency_adiabatic_tip_f32(innerMr, outerMr, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_annular_fin_efficiency_convective_tip</c>.</summary>
    public static Estimate AnnularFinEfficiencyConvectiveTip(double innerMr, double outerMr, double tipParameter)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_annular_fin_efficiency_convective_tip(innerMr, outerMr, tipParameter, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_annular_fin_efficiency_convective_tip_f32</c>.</summary>
    public static EstimateF32 AnnularFinEfficiencyConvectiveTip(float innerMr, float outerMr, float tipParameter)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_annular_fin_efficiency_convective_tip_f32(innerMr, outerMr, tipParameter, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_rohsenow_heat_flux</c>.</summary>
    public static Estimate RohsenowHeatFlux(double rl, double rv, double ml, double kl, double cpl, double hfg, double st, double g, double csf, double n, double deltaT)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_rohsenow_heat_flux(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, deltaT, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_rohsenow_heat_flux_f32</c>.</summary>
    public static EstimateF32 RohsenowHeatFlux(float rl, float rv, float ml, float kl, float cpl, float hfg, float st, float g, float csf, float n, float deltaT)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_rohsenow_heat_flux_f32(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, deltaT, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_rohsenow_excess_temperature</c>.</summary>
    public static Estimate RohsenowExcessTemperature(double rl, double rv, double ml, double kl, double cpl, double hfg, double st, double g, double csf, double n, double heatFlux)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_rohsenow_excess_temperature(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heatFlux, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_rohsenow_excess_temperature_f32</c>.</summary>
    public static EstimateF32 RohsenowExcessTemperature(float rl, float rv, float ml, float kl, float cpl, float hfg, float st, float g, float csf, float n, float heatFlux)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_rohsenow_excess_temperature_f32(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heatFlux, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_zuber_critical_heat_flux</c>.</summary>
    public static Estimate ZuberCriticalHeatFlux(double rl, double rv, double ml, double kl, double cpl, double hfg, double st, double g, double constant)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_zuber_critical_heat_flux(rl, rv, ml, kl, cpl, hfg, st, g, constant, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_zuber_critical_heat_flux_f32</c>.</summary>
    public static EstimateF32 ZuberCriticalHeatFlux(float rl, float rv, float ml, float kl, float cpl, float hfg, float st, float g, float constant)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_zuber_critical_heat_flux_f32(rl, rv, ml, kl, cpl, hfg, st, g, constant, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_nusselt_film_thickness</c>.</summary>
    public static Estimate NusseltFilmThickness(double rl, double rv, double ml, double kl, double cpl, double hfg, double st, double g, double x, double deltaT)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_nusselt_film_thickness(rl, rv, ml, kl, cpl, hfg, st, g, x, deltaT, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_nusselt_film_thickness_f32</c>.</summary>
    public static EstimateF32 NusseltFilmThickness(float rl, float rv, float ml, float kl, float cpl, float hfg, float st, float g, float x, float deltaT)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_nusselt_film_thickness_f32(rl, rv, ml, kl, cpl, hfg, st, g, x, deltaT, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_nusselt_film_local_coefficient</c>.</summary>
    public static Estimate NusseltFilmLocalCoefficient(double rl, double rv, double ml, double kl, double cpl, double hfg, double st, double g, double x, double deltaT)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_nusselt_film_local_coefficient(rl, rv, ml, kl, cpl, hfg, st, g, x, deltaT, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_nusselt_film_local_coefficient_f32</c>.</summary>
    public static EstimateF32 NusseltFilmLocalCoefficient(float rl, float rv, float ml, float kl, float cpl, float hfg, float st, float g, float x, float deltaT)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_nusselt_film_local_coefficient_f32(rl, rv, ml, kl, cpl, hfg, st, g, x, deltaT, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_nusselt_film_condensation_plate</c>.</summary>
    public static Estimate NusseltFilmCondensationPlate(double rl, double rv, double ml, double kl, double cpl, double hfg, double st, double g, double length, double deltaT)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_nusselt_film_condensation_plate(rl, rv, ml, kl, cpl, hfg, st, g, length, deltaT, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_nusselt_film_condensation_plate_f32</c>.</summary>
    public static EstimateF32 NusseltFilmCondensationPlate(float rl, float rv, float ml, float kl, float cpl, float hfg, float st, float g, float length, float deltaT)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_nusselt_film_condensation_plate_f32(rl, rv, ml, kl, cpl, hfg, st, g, length, deltaT, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_condensate_flow_per_width</c>.</summary>
    public static Estimate CondensateFlowPerWidth(double meanCoefficient, double deltaT, double length, double latentHeat)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_condensate_flow_per_width(meanCoefficient, deltaT, length, latentHeat, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_condensate_flow_per_width_f32</c>.</summary>
    public static EstimateF32 CondensateFlowPerWidth(float meanCoefficient, float deltaT, float length, float latentHeat)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_condensate_flow_per_width_f32(meanCoefficient, deltaT, length, latentHeat, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_film_reynolds_number</c>.</summary>
    public static Estimate FilmReynoldsNumber(double flow, double liquidViscosity)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_film_reynolds_number(flow, liquidViscosity, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_film_reynolds_number_f32</c>.</summary>
    public static EstimateF32 FilmReynoldsNumber(float flow, float liquidViscosity)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_film_reynolds_number_f32(flow, liquidViscosity, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_inclined_plate_gravity</c>.</summary>
    public static Estimate InclinedPlateGravity(double g, double angle)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_inclined_plate_gravity(g, angle, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new Estimate(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_inclined_plate_gravity_f32</c>.</summary>
    public static EstimateF32 InclinedPlateGravity(float g, float angle)
    {
        NativeDetail detail = default;
        int status = Native.rm_htconv_inclined_plate_gravity_f32(g, angle, out var output, ref detail);
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        return new EstimateF32(output.Value, output.OutOfRange);
    }

    /// <summary>Calls <c>rm_htconv_zuber_large_plate_constant</c>.</summary>
    public static double ZuberLargePlateConstant() => Native.rm_htconv_zuber_large_plate_constant();

    /// <summary>Calls <c>rm_htconv_zuber_large_plate_constant_f32</c>.</summary>
    public static float ZuberLargePlateConstantF32() => Native.rm_htconv_zuber_large_plate_constant_f32();
}

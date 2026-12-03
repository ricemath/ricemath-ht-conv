#include "ricemath_htconv.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
static unsigned checks; static int failed;
static void check(int ok, const char *name) { ++checks;
    if (!ok) { printf("FAIL: %s\n", name); failed = 1; } }
#define CHECK(x) check((x), #x)
static void estimate(double value, int32_t range, const char *name) { check(isfinite(value) && value > 0, name);
    check((range >= RM_HTCONV_RANGE_IN && range <= RM_HTCONV_RANGE_GZ)
          || range == RM_HTCONV_RANGE_OTHER, name); }
#define CALL(name, ...) (check(rm_htconv_##name(__VA_ARGS__, &out, NULL) == 0, #name), \
                        estimate((double)out.value, out.out_of_range, #name))
/* Given example inputs, both ABI types return positive finite estimates and documented codes. */
#define SUITE(F, S, T, E, N, tolerance) static void F(void) { \
    E out = { (T)-7, -7 }; \
    CHECK(sizeof(E) == (N)); CHECK(offsetof(E, value) == 0); CHECK(offsetof(E, out_of_range) == sizeof(T)); CHECK(sizeof(out.out_of_range) == sizeof(int32_t)); \
    CALL(colburn_nusselt##S, (T)1e5, (T)1); CHECK(fabs((double)out.value - 230.0) <= 230.0 * (tolerance)); CHECK(out.out_of_range == 0); CALL(dittus_boelter_nusselt##S, (T)1e5, (T)1, RM_HTCONV_HEAT_FLOW_TO_FLUID); \
    CHECK(fabs((double)out.value - 230.0) <= 230.0 * (tolerance)); CHECK(out.out_of_range == 0); CALL(colburn_nusselt##S, (T)1e3, (T)1); CHECK(out.out_of_range == RM_HTCONV_RANGE_RE); \
    CALL(gnielinski_nusselt##S, (T)9000, (T)1, (T)0.04); CALL(petukhov_friction_factor##S, (T)1e5); T fd = out.value; CALL(petukhov_nusselt##S, (T)1e5, (T)1, fd); \
    CALL(sieder_tate_turbulent_nusselt##S, (T)1e5, (T)1, (T)1); CALL(hausen_nusselt##S, (T)1000, (T)1, (T)0); CALL(sieder_tate_laminar_nusselt##S, (T)1000, (T)1, (T)0.008, (T)1); \
    CALL(flat_plate_laminar_local_nusselt##S, (T)1e5, (T)0.7); CALL(flat_plate_laminar_average_nusselt##S, (T)1e5, (T)0.7); CALL(flat_plate_turbulent_local_nusselt##S, (T)1e6, (T)0.7); \
    CALL(flat_plate_mixed_average_nusselt##S, (T)1e6, (T)0.7, (T)5e5); CALL(churchill_ozoe_flat_plate_local_nusselt##S, (T)1e5, (T)0.7); CALL(churchill_bernstein_cylinder_nusselt##S, (T)1e4, (T)0.7); \
    CALL(zukauskas_cylinder_nusselt##S, (T)1e4, (T)0.7, (T)0.7); CALL(whitaker_sphere_nusselt##S, (T)1e4, (T)0.71, (T)1); CALL(churchill_chu_vertical_plate_nusselt##S, (T)1e6, (T)0.7); \
    CALL(churchill_chu_vertical_plate_laminar_nusselt##S, (T)1e6, (T)0.7); CALL(churchill_chu_horizontal_cylinder_nusselt##S, (T)1e6, (T)0.7); \
    CALL(churchill_sphere_natural_nusselt##S, (T)1e6, (T)0.7); CALL(horizontal_plate_upper_hot_nusselt##S, (T)1e8); CALL(horizontal_plate_lower_hot_nusselt##S, (T)1e8); \
    CALL(hollands_horizontal_enclosure_nusselt##S, (T)1e4); CALL(globe_dropkin_horizontal_enclosure_nusselt##S, (T)1e6, (T)7); CALL(catton_vertical_enclosure_nusselt##S, (T)1e6, (T)0.7, (T)5); \
    CALL(macgregor_emery_vertical_enclosure_nusselt##S, (T)1e6, (T)7, (T)20); CALL(concentric_cylinders_conductivity_ratio##S, (T)1e5, (T)0.7, (T)2); \
    CALL(concentric_spheres_conductivity_ratio##S, (T)1e5, (T)0.7, (T)2); CALL(zukauskas_tube_bank_nusselt##S, RM_HTCONV_TUBE_LAYOUT_ALIGNED, (T)1e4, (T)0.7, (T)0.7, (T)1); \
    CALL(zukauskas_row_correction##S, RM_HTCONV_TUBE_LAYOUT_ALIGNED, 1U); CALL(zukauskas_row_correction##S, RM_HTCONV_TUBE_LAYOUT_ALIGNED, 20U); CHECK(out.value == (T)1); \
    CALL(tube_bank_max_velocity_ratio##S, RM_HTCONV_TUBE_LAYOUT_ALIGNED, (T)2, (T)2); \
    CALL(fand_cylinder_nusselt##S, (T)1e4, (T)0.7); CALL(perkins_leppert_cylinder_nusselt##S, (T)1e4, (T)1, (T)1); CALL(sanitjai_goldstein_cylinder_nusselt##S, (T)1e4, (T)0.7); \
    CALL(flat_plate_laminar_heat_flux_local_nusselt##S, (T)1e4, (T)0.7); CALL(flat_plate_turbulent_heat_flux_local_nusselt##S, (T)1e6, (T)0.7); CALL(churchill_ozoe_heat_flux_local_nusselt##S, (T)1e4, (T)0.7); \
    CALL(unheated_start_laminar_factor##S, (T)0.5); CALL(unheated_start_turbulent_factor##S, (T)0.5); CALL(seban_shimazaki_nusselt##S, (T)1e3); \
    CALL(skupinski_nusselt##S, (T)1e3); CALL(lyon_nusselt##S, (T)1e3); \
    CALL(vdi_laminar_mean_nusselt_t##S, (T)1000, (T)1, (T)0.01); CALL(shah_entry_mean_nusselt_t##S, (T)1000, (T)1, (T)0.01); \
    CALL(shah_london_rectangular_nusselt_t##S, (T)0.5); CALL(shah_london_rectangular_nusselt_h1##S, (T)0.5); CALL(rectangular_hydraulic_diameter##S, (T)2, (T)1); \
    CALL(haaland_friction_factor##S, (T)1e5, (T)0.001); CALL(swamee_jain_friction_factor##S, (T)1e5, (T)0.001); CALL(colebrook_friction_factor##S, (T)1e5, (T)0.001); \
    CALL(mixed_convection_nusselt##S, (T)10, (T)5, (T)3, 1); CALL(richardson_number##S, (T)1e6, (T)1e3); \
    CALL(popiel_churchill_vertical_cylinder_nusselt##S, (T)1e6, (T)0.7, (T)1); CALL(kuehn_goldstein_horizontal_cylinder_nusselt##S, (T)1e6, (T)0.7); \
    CHECK(rm_htconv_mixed_convection_nusselt##S((T)10, (T)5, (T)3, 2, &out, NULL) == 1025); \
    out.value = (T)-7; out.out_of_range = -7; CHECK(rm_htconv_colburn_nusselt##S((T)-1, (T)1, &out, NULL) == 257); CHECK(out.value == (T)-7 && out.out_of_range == -7); \
    CHECK(rm_htconv_dittus_boelter_nusselt##S((T)1e5, (T)1, 5, &out, NULL) == 769); CHECK(rm_htconv_zukauskas_row_correction##S(2, 20U, &out, NULL) == 257); \
    CHECK(rm_htconv_zukauskas_row_correction##S(0, 0U, &out, NULL) == 513); CHECK(rm_htconv_colburn_nusselt##S((T)1e5, (T)1, NULL, NULL) == 772); \
    CHECK(out.value == (T)-7 && out.out_of_range == -7); \
}
SUITE(f64_checks, , double, rm_htconv_estimate, 16U, 1e-12) SUITE(f32_checks, _f32, float, rm_htconv_estimate_f32, 8U, 1e-6)
/* Given caller-owned details, errors describe inputs and success clears every byte. */
static void detail_checks(void) {
    rm_htconv_error_detail detail;
    rm_htconv_estimate out;
    CHECK(sizeof(rm_htconv_error_detail) == 208U);
    CHECK(offsetof(rm_htconv_error_detail, code) == 0U);
    CHECK(offsetof(rm_htconv_error_detail, set) == 4U);
    CHECK(offsetof(rm_htconv_error_detail, expected) == 8U);
    CHECK(offsetof(rm_htconv_error_detail, found) == 16U);
    CHECK(offsetof(rm_htconv_error_detail, index) == 24U);
    CHECK(offsetof(rm_htconv_error_detail, expected_value) == 32U);
    CHECK(offsetof(rm_htconv_error_detail, found_value) == 40U);
    CHECK(offsetof(rm_htconv_error_detail, field) == 48U);
    CHECK(offsetof(rm_htconv_error_detail, reason) == 80U);
    memset(&detail, 0xff, sizeof(detail));
    CHECK(rm_htconv_colburn_nusselt(-1.0, 1.0, &out, &detail) == 257);
    CHECK(detail.code == 257 && detail.set == 0U);
    CHECK(strcmp(detail.field, "re") == 0);
    CHECK(strcmp(detail.reason, "must be finite and greater than 0") == 0);
    CHECK(rm_htconv_colburn_nusselt(1e5, 1.0, NULL, &detail) == 772);
    CHECK(detail.code == 772 && strcmp(detail.field, "out") == 0);
    CHECK(rm_htconv_colburn_nusselt(1e5, 1.0, &out, &detail) == 0);
    for (size_t i = 0; i < sizeof(detail); ++i) {
        CHECK(((const unsigned char *)&detail)[i] == 0U);
    }
}
int main(void) {
    detail_checks();
    static const char *const names[] = { "ok", "invalid_input", "no_value", "out_of_range", "null_pointer", "panic", "unknown_error" };
    f64_checks(); f32_checks();
    CHECK(rm_htconv_error_kind(772) == 4);
    for (int32_t i = 0; i <= 6; ++i) { CHECK(strcmp(rm_htconv_error_kind_name(i), names[i]) == 0); }
    CHECK(strcmp(rm_htconv_error_kind_name(99), "unknown") == 0);
    CHECK(strlen(rm_htconv_version()) > 0U);
    printf("%u checks\n", checks); return failed; }

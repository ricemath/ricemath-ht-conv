#include "ricemath_htconv.h"
#include <stdio.h>

static void show(const char *name, rm_htconv_estimate out)
{
    printf("%s %.15g %d%s\n", name, out.value, (int)out.out_of_range,
           out.out_of_range == RM_HTCONV_RANGE_RE ? " re" : "");
}

int main(void)
{
    rm_htconv_estimate out = {0.0, 0};
    rm_htconv_estimate_f32 single = {0.0f, 0};
    rm_htconv_error_detail detail;
    int32_t code;
    if (rm_htconv_dittus_boelter_nusselt(1e5, 0.7, RM_HTCONV_HEAT_FLOW_TO_FLUID, &out, NULL) != 0) { return 1; }
    show("dittus_boelter_to_fluid", out);
    if (rm_htconv_dittus_boelter_nusselt(1e5, 0.7, RM_HTCONV_HEAT_FLOW_FROM_FLUID, &out, NULL) != 0) { return 1; }
    show("dittus_boelter_from_fluid", out);
    if (rm_htconv_petukhov_friction_factor(1e4, &out, NULL) != 0) { return 1; }
    if (rm_htconv_gnielinski_nusselt(1e4, 7.0, out.value, &out, NULL) != 0) { return 1; }
    show("gnielinski", out);
    if (rm_htconv_churchill_bernstein_cylinder_nusselt(1e4, 0.7, &out, NULL) != 0) { return 1; }
    show("churchill_bernstein", out);
    if (rm_htconv_zukauskas_tube_bank_nusselt(RM_HTCONV_TUBE_LAYOUT_STAGGERED, 1e4, 0.7, 0.7, 1.0, &out, NULL) != 0) { return 1; }
    show("zukauskas_tube_bank", out);
    if (rm_htconv_colburn_nusselt(1e3, 0.7, &out, NULL) != 0) { return 1; }
    show("colburn_extrapolation", out);
    if (rm_htconv_dittus_boelter_nusselt_f32(1e5f, 0.7f, RM_HTCONV_HEAT_FLOW_TO_FLUID, &single, NULL) != 0) { return 1; }
    printf("dittus_boelter_f32 %.6g %d\n", (double)single.value, (int)single.out_of_range);
    code = rm_htconv_colburn_nusselt(-1.0, 0.7, &out, &detail);
    printf("colburn_error %d %d %s %s\n", (int)code, (int)rm_htconv_error_kind(code),
           rm_htconv_error_kind_name(code), detail.field);
    return 0;
}

/* Plain and measured calls side by side; the measured call is checked for a note. */
#include "ricemath_htconv.h"
#include "ricemath_ht_conv_uncertain_calls.h"
#include <stdio.h>

int main(void)
{
    rm_htconv_estimate plain = {0.0, 0};
    rm_measured re = {1.05e4, 400.0};
    rm_measured pr = {0.7, 0.02};
    rm_measured_out out = {0.0, 0.0, 0};
    rm_htconv_error_detail detail;
    int32_t status;

    if (rm_htconv_dittus_boelter_nusselt(re.value, pr.value, RM_HTCONV_HEAT_FLOW_TO_FLUID, &plain, NULL) != 0) { return 1; }
    printf("plain    %.6g\n", plain.value);
    status = rm_ht_conv_dittus_boelter_nusselt_u(&re, &pr, RM_HTCONV_HEAT_FLOW_TO_FLUID, &out, &detail);
    if (status != 0) { printf("error %d\n", (int)status); return 1; }
    printf("measured %.6g +- %.3g\n", out.value, out.std_dev);
    /* Status 0 is not the whole answer: always check note. */
    if (out.note != 0) { printf("warning: %s\n", rm_ht_conv_note_text(out.note)); }
    return 0;
}

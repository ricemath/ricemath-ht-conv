#include "ricemath_htconv.h"
#include <stdio.h>

int main(void)
{
    rm_htconv_estimate out;
    rm_htconv_estimate_f32 single;
    rm_ratio re = {10000, 1};
    if (rm_htconv_petukhov_friction_factor_f32(10000.0f, &single, NULL) != 0) { return 1; }
    printf("f32: %.6g\n", (double)single.value);
    if (rm_htconv_petukhov_friction_factor_i64(10000, &out, NULL) != 0) { return 1; }
    printf("i64: %.6g\n", out.value);
    if (rm_htconv_petukhov_friction_factor_ratio(re, &out, NULL) != 0) { return 1; }
    printf("ratio: %.6g\n", out.value);
    return 0;
}

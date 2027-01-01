/* Typed check of the three C headers: each function is assigned to a pointer of its exact type
   (capi/tests/header_ptrs.inc, made by tools/sverif/header_ptrs.py), each struct has the size,
   alignment and field offsets of its Rust type, each constant has its declared value, and the
   version string equals the version of the Rust crate, given as the sole argument. */
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_htconv.h"
#include "ricemath_ht_conv_uncertain.h"
#include "ricemath_ht_conv_uncertain_calls.h"

#define PTR(fn, ret, params) { ret (*p) params = fn; (void)p; }
static void pointers(void) {
#include "header_ptrs.inc"
}

/* The leading byte exposes the padding needed to align T in a C99 consumer. */
#define LAYOUT(T, size, align) \
  struct align_##T { char prefix; T value; }; \
  _Static_assert(sizeof(T) == (size), #T " size"); \
  _Static_assert(offsetof(struct align_##T, value) == (align), #T " alignment")
#define OFF(T, f, off) _Static_assert(offsetof(T, f) == (off), #T "." #f " offset")

LAYOUT(rm_htconv_estimate, 16, 8);
OFF(rm_htconv_estimate, value, 0);
OFF(rm_htconv_estimate, out_of_range, 8);
LAYOUT(rm_htconv_estimate_f32, 8, 4);
OFF(rm_htconv_estimate_f32, value, 0);
OFF(rm_htconv_estimate_f32, out_of_range, 4);
LAYOUT(rm_htconv_error_detail, 208, 8);
OFF(rm_htconv_error_detail, code, 0);
OFF(rm_htconv_error_detail, set, 4);
OFF(rm_htconv_error_detail, expected, 8);
OFF(rm_htconv_error_detail, found, 16);
OFF(rm_htconv_error_detail, index, 24);
OFF(rm_htconv_error_detail, expected_value, 32);
OFF(rm_htconv_error_detail, found_value, 40);
OFF(rm_htconv_error_detail, field, 48);
OFF(rm_htconv_error_detail, reason, 80);
LAYOUT(rm_measured, 16, 8);
OFF(rm_measured, value, 0);
OFF(rm_measured, std_dev, 8);
LAYOUT(rm_measured_out, 24, 8);
OFF(rm_measured_out, value, 0);
OFF(rm_measured_out, std_dev, 8);
OFF(rm_measured_out, note, 16);
LAYOUT(rm_measured_f32, 8, 4);
OFF(rm_measured_f32, value, 0);
OFF(rm_measured_f32, std_dev, 4);
LAYOUT(rm_measured_out_f32, 12, 4);
OFF(rm_measured_out_f32, value, 0);
OFF(rm_measured_out_f32, std_dev, 4);
OFF(rm_measured_out_f32, note, 8);
_Static_assert(sizeof(((rm_htconv_error_detail *)0)->field) == 32, "field length");
_Static_assert(sizeof(((rm_htconv_error_detail *)0)->reason) == 128, "reason length");

#define K(name, v) _Static_assert((name) == (v), #name)
K(RM_HTCONV_OK, 0); K(RM_HTCONV_INVALID_INPUT, 1); K(RM_HTCONV_NO_VALUE, 2);
K(RM_HTCONV_OUT_OF_RANGE, 3); K(RM_HTCONV_NULL_POINTER, 4); K(RM_HTCONV_PANIC, 5);
K(RM_HTCONV_UNKNOWN_ERROR, 6);
K(RM_HTCONV_HEAT_FLOW_TO_FLUID, 0); K(RM_HTCONV_HEAT_FLOW_FROM_FLUID, 1);
K(RM_HTCONV_TUBE_LAYOUT_ALIGNED, 0); K(RM_HTCONV_TUBE_LAYOUT_STAGGERED, 1);
K(RM_HTCONV_RANGE_IN, 0); K(RM_HTCONV_RANGE_RE, 1); K(RM_HTCONV_RANGE_PR, 2);
K(RM_HTCONV_RANGE_RA, 3); K(RM_HTCONV_RANGE_RE_C, 4); K(RM_HTCONV_RANGE_VISCOSITY_RATIO, 5);
K(RM_HTCONV_RANGE_H_OVER_L, 6); K(RM_HTCONV_RANGE_ST_OVER_SL, 7); K(RM_HTCONV_RANGE_PE, 8);
K(RM_HTCONV_RANGE_GZ, 9); K(RM_HTCONV_RANGE_OTHER, 255);
K(RM_HTCONV_DETAIL_EXPECTED, 1); K(RM_HTCONV_DETAIL_FOUND, 2); K(RM_HTCONV_DETAIL_INDEX, 4);
K(RM_HTCONV_DETAIL_EXPECTED_VALUE, 8); K(RM_HTCONV_DETAIL_FOUND_VALUE, 16);
K(RM_HT_CONV_NOTE_NEAR_LIMIT, 1); K(RM_HT_CONV_NOTE_UNAVAILABLE, 2);
K(RM_HT_CONV_BAD_STD_DEV, 7); K(RM_HT_CONV_BAD_CORRELATION, 8);

int main(int argc, char **argv) {
  pointers();
  if (argc != 2) {
    fprintf(stderr, "expected the Rust crate version as the sole argument\n");
    return 1;
  }
  if (strcmp(rm_htconv_version(), argv[1]) != 0) {
    fprintf(stderr, "version %s, expected %s\n", rm_htconv_version(), argv[1]);
    return 1;
  }
  return 0;
}

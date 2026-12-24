#ifndef RICEMATH_HT_CONV_UNCERTAIN_H
#define RICEMATH_HT_CONV_UNCERTAIN_H
#include "ricemath_htconv.h"
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
/* Optional uncertainty types of ricemath-ht-conv. The plain header is included unchanged.
 * Frozen layouts, equal in every ricemath library; each type has its own guard, and the guard
 * name is defined inside the guard, so two headers can define the same type in either order.
 *   rm_measured:         double value at offset 0, double std_dev at offset 8; size 16.
 *   rm_measured_out:     double value at 0, double std_dev at 8, int32_t note at 16; size 24.
 *   rm_measured_f32:     float value at 0, float std_dev at 4; size 8.
 *   rm_measured_out_f32: float value at 0, float std_dev at 4, int32_t note at 8; size 12.
 * Note: 0 is nothing to report; else kind + 256 * (k + 1), k the zero-based input position,
 * kind 1 near_limit, kind 2 unavailable (value and std_dev are NaN); kind alone is a seam with
 * no named input. A call with a note returns status 0; an output is written only on success.
 * Callers must inspect note after status 0: the result is valid and the note is a warning.
 * New status kinds: 7 bad standard deviation, 8 bad correlation matrix. */
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
#define RM_HT_CONV_NOTE_NEAR_LIMIT 1 /* Note kind: near a limit or a corner. */
#define RM_HT_CONV_NOTE_UNAVAILABLE 2 /* Note kind: no valid uncertainty; NaN output. */
#define RM_HT_CONV_BAD_STD_DEV 7 /* Status kind: a std_dev is negative, infinite or NaN. */
#define RM_HT_CONV_BAD_CORRELATION 8 /* Status kind: the correlation matrix is not valid. */
/* Static text of a note; do not free. */
const char *rm_ht_conv_note_text(int32_t note);
#ifdef __cplusplus
}
#endif
#endif

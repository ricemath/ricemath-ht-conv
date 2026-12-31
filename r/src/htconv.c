/* Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
 * .Call wrappers for capi/include/ricemath_htconv.h. No copied code.
 */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <math.h>
#include <stdint.h>
#include <string.h>
#include "ricemath_htconv.h"
#include "ricemath_ht_conv_uncertain_calls.h"

static SEXP mk_chars(const char *text, size_t cap) {
    char buf[160];
    size_t n = 0;
    if (text == NULL) {
        buf[0] = '\0';
        return Rf_mkChar(buf);
    }
    while (n + 1 < sizeof buf && n < cap && text[n] != '\0') {
        buf[n] = text[n];
        n++;
    }
    buf[n] = '\0';
    return Rf_mkChar(buf);
}

static double read_real(SEXP args, int index) {
    SEXP item = VECTOR_ELT(args, index);
    if (TYPEOF(item) == REALSXP && XLENGTH(item) == 1) {
        return REAL(item)[0];
    }
    if (TYPEOF(item) == INTSXP && XLENGTH(item) == 1 && INTEGER(item)[0] != NA_INTEGER) {
        return (double) INTEGER(item)[0];
    }
    Rf_error("argument %d must be one number", index + 1);
    return NA_REAL;
}

static int32_t read_i32(SEXP args, int index) {
    SEXP item = VECTOR_ELT(args, index);
    if (TYPEOF(item) == INTSXP && XLENGTH(item) == 1) {
        return (int32_t) INTEGER(item)[0];
    }
    if (TYPEOF(item) == REALSXP && XLENGTH(item) == 1) {
        double value = REAL(item)[0];
        if (!R_FINITE(value) || value < -2147483648.0 || value > 2147483647.0 || value != floor(value)) {
            Rf_error("argument %d must be one integer", index + 1);
        }
        return (int32_t) value;
    }
    Rf_error("argument %d must be one integer", index + 1);
    return 0;
}

static uint32_t read_u32(SEXP args, int index) {
    double value = read_real(args, index);
    if (!R_FINITE(value) || value < 0.0 || value > 4294967295.0 || value != floor(value)) {
        Rf_error("argument %d must be a whole number from 0 to 4294967295", index + 1);
    }
    return (uint32_t) value;
}

static SEXP pack_result(int32_t status, double value, int32_t range, const rm_htconv_error_detail *detail) {
    const char *keys[] = {"status", "value", "out_of_range", "field", "reason", "kind", "kind_name"};
    const char *kind_name = rm_htconv_error_kind_name(status);
    SEXP out = PROTECT(Rf_allocVector(VECSXP, 7));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 7));
    SEXP status_v = PROTECT(Rf_allocVector(INTSXP, 1));
    SEXP value_v = PROTECT(Rf_allocVector(REALSXP, 1));
    SEXP range_v = PROTECT(Rf_allocVector(INTSXP, 1));
    SEXP field_v = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP reason_v = PROTECT(Rf_allocVector(STRSXP, 1));
    SEXP kind_v = PROTECT(Rf_allocVector(INTSXP, 1));
    SEXP kind_name_v = PROTECT(Rf_allocVector(STRSXP, 1));
    int i;
    if (kind_name == NULL) {
        kind_name = "";
    }
    for (i = 0; i < 7; i++) {
        SET_STRING_ELT(names, i, Rf_mkChar(keys[i]));
    }
    INTEGER(status_v)[0] = status;
    REAL(value_v)[0] = status == 0 ? value : NA_REAL;
    INTEGER(range_v)[0] = status == 0 ? range : NA_INTEGER;
    SET_STRING_ELT(field_v, 0, mk_chars(detail->field, sizeof detail->field));
    SET_STRING_ELT(reason_v, 0, mk_chars(detail->reason, sizeof detail->reason));
    INTEGER(kind_v)[0] = status & 255;
    SET_STRING_ELT(kind_name_v, 0, Rf_mkChar(kind_name));
    SET_VECTOR_ELT(out, 0, status_v);
    SET_VECTOR_ELT(out, 1, value_v);
    SET_VECTOR_ELT(out, 2, range_v);
    SET_VECTOR_ELT(out, 3, field_v);
    SET_VECTOR_ELT(out, 4, reason_v);
    SET_VECTOR_ELT(out, 5, kind_v);
    SET_VECTOR_ELT(out, 6, kind_name_v);
    Rf_setAttrib(out, R_NamesSymbol, names);
    UNPROTECT(9);
    return out;
}

static SEXP call_dittus_boelter_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 3) {
        Rf_error("dittus_boelter_nusselt expects 3 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_dittus_boelter_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), read_i32(args, 2), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_dittus_boelter_nusselt(read_real(args, 0), read_real(args, 1), read_i32(args, 2), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_gnielinski_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 3) {
        Rf_error("gnielinski_nusselt expects 3 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_gnielinski_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_gnielinski_nusselt(read_real(args, 0), read_real(args, 1), read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_petukhov_friction_factor(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 1) {
        Rf_error("petukhov_friction_factor expects 1 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_petukhov_friction_factor_f32((float) read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_petukhov_friction_factor(read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_sieder_tate_turbulent_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 3) {
        Rf_error("sieder_tate_turbulent_nusselt expects 3 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_sieder_tate_turbulent_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_sieder_tate_turbulent_nusselt(read_real(args, 0), read_real(args, 1), read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_colburn_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("colburn_nusselt expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_colburn_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_colburn_nusselt(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_petukhov_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 3) {
        Rf_error("petukhov_nusselt expects 3 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_petukhov_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_petukhov_nusselt(read_real(args, 0), read_real(args, 1), read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_hausen_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 3) {
        Rf_error("hausen_nusselt expects 3 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_hausen_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_hausen_nusselt(read_real(args, 0), read_real(args, 1), read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_sieder_tate_laminar_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 4) {
        Rf_error("sieder_tate_laminar_nusselt expects 4 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_sieder_tate_laminar_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), (float) read_real(args, 3), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_sieder_tate_laminar_nusselt(read_real(args, 0), read_real(args, 1), read_real(args, 2), read_real(args, 3), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_flat_plate_laminar_local_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("flat_plate_laminar_local_nusselt expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_flat_plate_laminar_local_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_flat_plate_laminar_local_nusselt(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_flat_plate_laminar_average_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("flat_plate_laminar_average_nusselt expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_flat_plate_laminar_average_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_flat_plate_laminar_average_nusselt(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_flat_plate_turbulent_local_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("flat_plate_turbulent_local_nusselt expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_flat_plate_turbulent_local_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_flat_plate_turbulent_local_nusselt(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_flat_plate_mixed_average_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 3) {
        Rf_error("flat_plate_mixed_average_nusselt expects 3 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_flat_plate_mixed_average_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_flat_plate_mixed_average_nusselt(read_real(args, 0), read_real(args, 1), read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_churchill_ozoe_flat_plate_local_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("churchill_ozoe_flat_plate_local_nusselt expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_churchill_ozoe_flat_plate_local_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_churchill_ozoe_flat_plate_local_nusselt(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_churchill_bernstein_cylinder_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("churchill_bernstein_cylinder_nusselt expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_churchill_bernstein_cylinder_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_churchill_bernstein_cylinder_nusselt(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_zukauskas_cylinder_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 3) {
        Rf_error("zukauskas_cylinder_nusselt expects 3 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_zukauskas_cylinder_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_zukauskas_cylinder_nusselt(read_real(args, 0), read_real(args, 1), read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_whitaker_sphere_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 3) {
        Rf_error("whitaker_sphere_nusselt expects 3 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_whitaker_sphere_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_whitaker_sphere_nusselt(read_real(args, 0), read_real(args, 1), read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_churchill_chu_vertical_plate_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("churchill_chu_vertical_plate_nusselt expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_churchill_chu_vertical_plate_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_churchill_chu_vertical_plate_nusselt(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_churchill_chu_vertical_plate_laminar_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("churchill_chu_vertical_plate_laminar_nusselt expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_churchill_chu_vertical_plate_laminar_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_churchill_chu_vertical_plate_laminar_nusselt(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_churchill_chu_horizontal_cylinder_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("churchill_chu_horizontal_cylinder_nusselt expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_churchill_chu_horizontal_cylinder_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_churchill_chu_horizontal_cylinder_nusselt(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_churchill_sphere_natural_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("churchill_sphere_natural_nusselt expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_churchill_sphere_natural_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_churchill_sphere_natural_nusselt(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_horizontal_plate_upper_hot_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 1) {
        Rf_error("horizontal_plate_upper_hot_nusselt expects 1 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_horizontal_plate_upper_hot_nusselt_f32((float) read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_horizontal_plate_upper_hot_nusselt(read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_horizontal_plate_lower_hot_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 1) {
        Rf_error("horizontal_plate_lower_hot_nusselt expects 1 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_horizontal_plate_lower_hot_nusselt_f32((float) read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_horizontal_plate_lower_hot_nusselt(read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_hollands_horizontal_enclosure_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 1) {
        Rf_error("hollands_horizontal_enclosure_nusselt expects 1 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_hollands_horizontal_enclosure_nusselt_f32((float) read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_hollands_horizontal_enclosure_nusselt(read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_globe_dropkin_horizontal_enclosure_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("globe_dropkin_horizontal_enclosure_nusselt expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_globe_dropkin_horizontal_enclosure_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_globe_dropkin_horizontal_enclosure_nusselt(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_catton_vertical_enclosure_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 3) {
        Rf_error("catton_vertical_enclosure_nusselt expects 3 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_catton_vertical_enclosure_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_catton_vertical_enclosure_nusselt(read_real(args, 0), read_real(args, 1), read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_macgregor_emery_vertical_enclosure_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 3) {
        Rf_error("macgregor_emery_vertical_enclosure_nusselt expects 3 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_macgregor_emery_vertical_enclosure_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_macgregor_emery_vertical_enclosure_nusselt(read_real(args, 0), read_real(args, 1), read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_concentric_cylinders_conductivity_ratio(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 3) {
        Rf_error("concentric_cylinders_conductivity_ratio expects 3 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_concentric_cylinders_conductivity_ratio_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_concentric_cylinders_conductivity_ratio(read_real(args, 0), read_real(args, 1), read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_concentric_spheres_conductivity_ratio(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 3) {
        Rf_error("concentric_spheres_conductivity_ratio expects 3 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_concentric_spheres_conductivity_ratio_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_concentric_spheres_conductivity_ratio(read_real(args, 0), read_real(args, 1), read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_zukauskas_tube_bank_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 5) {
        Rf_error("zukauskas_tube_bank_nusselt expects 5 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_zukauskas_tube_bank_nusselt_f32(read_i32(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), (float) read_real(args, 3), (float) read_real(args, 4), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_zukauskas_tube_bank_nusselt(read_i32(args, 0), read_real(args, 1), read_real(args, 2), read_real(args, 3), read_real(args, 4), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_zukauskas_row_correction(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("zukauskas_row_correction expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_zukauskas_row_correction_f32(read_i32(args, 0), read_u32(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_zukauskas_row_correction(read_i32(args, 0), read_u32(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_tube_bank_max_velocity_ratio(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 3) {
        Rf_error("tube_bank_max_velocity_ratio expects 3 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_tube_bank_max_velocity_ratio_f32(read_i32(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_tube_bank_max_velocity_ratio(read_i32(args, 0), read_real(args, 1), read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_fand_cylinder_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("fand_cylinder_nusselt expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_fand_cylinder_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_fand_cylinder_nusselt(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_perkins_leppert_cylinder_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 3) {
        Rf_error("perkins_leppert_cylinder_nusselt expects 3 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_perkins_leppert_cylinder_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_perkins_leppert_cylinder_nusselt(read_real(args, 0), read_real(args, 1), read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_sanitjai_goldstein_cylinder_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("sanitjai_goldstein_cylinder_nusselt expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_sanitjai_goldstein_cylinder_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_sanitjai_goldstein_cylinder_nusselt(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_flat_plate_laminar_heat_flux_local_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("flat_plate_laminar_heat_flux_local_nusselt expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_flat_plate_laminar_heat_flux_local_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_flat_plate_laminar_heat_flux_local_nusselt(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_flat_plate_turbulent_heat_flux_local_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("flat_plate_turbulent_heat_flux_local_nusselt expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_churchill_ozoe_heat_flux_local_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("churchill_ozoe_heat_flux_local_nusselt expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_churchill_ozoe_heat_flux_local_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_churchill_ozoe_heat_flux_local_nusselt(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_unheated_start_laminar_factor(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 1) {
        Rf_error("unheated_start_laminar_factor expects 1 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_unheated_start_laminar_factor_f32((float) read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_unheated_start_laminar_factor(read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_unheated_start_turbulent_factor(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 1) {
        Rf_error("unheated_start_turbulent_factor expects 1 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_unheated_start_turbulent_factor_f32((float) read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_unheated_start_turbulent_factor(read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_seban_shimazaki_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 1) {
        Rf_error("seban_shimazaki_nusselt expects 1 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_seban_shimazaki_nusselt_f32((float) read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_seban_shimazaki_nusselt(read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_skupinski_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 1) {
        Rf_error("skupinski_nusselt expects 1 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_skupinski_nusselt_f32((float) read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_skupinski_nusselt(read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_lyon_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 1) {
        Rf_error("lyon_nusselt expects 1 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_lyon_nusselt_f32((float) read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_lyon_nusselt(read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_vdi_laminar_mean_nusselt_t(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 3) {
        Rf_error("vdi_laminar_mean_nusselt_t expects 3 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_vdi_laminar_mean_nusselt_t_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_vdi_laminar_mean_nusselt_t(read_real(args, 0), read_real(args, 1), read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_shah_entry_mean_nusselt_t(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 3) {
        Rf_error("shah_entry_mean_nusselt_t expects 3 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_shah_entry_mean_nusselt_t_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_shah_entry_mean_nusselt_t(read_real(args, 0), read_real(args, 1), read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_shah_london_rectangular_nusselt_t(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 1) {
        Rf_error("shah_london_rectangular_nusselt_t expects 1 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_shah_london_rectangular_nusselt_t_f32((float) read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_shah_london_rectangular_nusselt_t(read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_shah_london_rectangular_nusselt_h1(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 1) {
        Rf_error("shah_london_rectangular_nusselt_h1 expects 1 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_shah_london_rectangular_nusselt_h1_f32((float) read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_shah_london_rectangular_nusselt_h1(read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_rectangular_hydraulic_diameter(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("rectangular_hydraulic_diameter expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_rectangular_hydraulic_diameter_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_rectangular_hydraulic_diameter(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_haaland_friction_factor(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("haaland_friction_factor expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_haaland_friction_factor_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_haaland_friction_factor(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_swamee_jain_friction_factor(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("swamee_jain_friction_factor expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_swamee_jain_friction_factor_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_swamee_jain_friction_factor(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_colebrook_friction_factor(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("colebrook_friction_factor expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_colebrook_friction_factor_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_colebrook_friction_factor(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_mixed_convection_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 4) {
        Rf_error("mixed_convection_nusselt expects 4 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_mixed_convection_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), read_i32(args, 3), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_mixed_convection_nusselt(read_real(args, 0), read_real(args, 1), read_real(args, 2), read_i32(args, 3), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_richardson_number(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("richardson_number expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_richardson_number_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_richardson_number(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_popiel_churchill_vertical_cylinder_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 3) {
        Rf_error("popiel_churchill_vertical_cylinder_nusselt expects 3 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_popiel_churchill_vertical_cylinder_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_popiel_churchill_vertical_cylinder_nusselt(read_real(args, 0), read_real(args, 1), read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_kuehn_goldstein_horizontal_cylinder_nusselt(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("kuehn_goldstein_horizontal_cylinder_nusselt expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_straight_fin_efficiency_adiabatic_tip(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 1) {
        Rf_error("straight_fin_efficiency_adiabatic_tip expects 1 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_straight_fin_efficiency_adiabatic_tip_f32((float) read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_straight_fin_efficiency_adiabatic_tip(read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_straight_fin_efficiency_convective_tip(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("straight_fin_efficiency_convective_tip expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_straight_fin_efficiency_convective_tip_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_straight_fin_efficiency_convective_tip(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_pin_fin_efficiency_adiabatic_tip(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 1) {
        Rf_error("pin_fin_efficiency_adiabatic_tip expects 1 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_pin_fin_efficiency_adiabatic_tip_f32((float) read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_pin_fin_efficiency_adiabatic_tip(read_real(args, 0), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_pin_fin_efficiency_convective_tip(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("pin_fin_efficiency_convective_tip expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_pin_fin_efficiency_convective_tip_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_pin_fin_efficiency_convective_tip(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_corrected_fin_length(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("corrected_fin_length expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_corrected_fin_length_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_corrected_fin_length(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_overall_surface_efficiency(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 3) {
        Rf_error("overall_surface_efficiency expects 3 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_overall_surface_efficiency_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_overall_surface_efficiency(read_real(args, 0), read_real(args, 1), read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_annular_fin_efficiency_adiabatic_tip(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("annular_fin_efficiency_adiabatic_tip expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_annular_fin_efficiency_adiabatic_tip_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_annular_fin_efficiency_adiabatic_tip(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_annular_fin_efficiency_convective_tip(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 3) {
        Rf_error("annular_fin_efficiency_convective_tip expects 3 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_annular_fin_efficiency_convective_tip_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_annular_fin_efficiency_convective_tip(read_real(args, 0), read_real(args, 1), read_real(args, 2), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_rohsenow_heat_flux(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 11) {
        Rf_error("rohsenow_heat_flux expects 11 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_rohsenow_heat_flux_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), (float) read_real(args, 3), (float) read_real(args, 4), (float) read_real(args, 5), (float) read_real(args, 6), (float) read_real(args, 7), (float) read_real(args, 8), (float) read_real(args, 9), (float) read_real(args, 10), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_rohsenow_heat_flux(read_real(args, 0), read_real(args, 1), read_real(args, 2), read_real(args, 3), read_real(args, 4), read_real(args, 5), read_real(args, 6), read_real(args, 7), read_real(args, 8), read_real(args, 9), read_real(args, 10), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_rohsenow_excess_temperature(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 11) {
        Rf_error("rohsenow_excess_temperature expects 11 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_rohsenow_excess_temperature_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), (float) read_real(args, 3), (float) read_real(args, 4), (float) read_real(args, 5), (float) read_real(args, 6), (float) read_real(args, 7), (float) read_real(args, 8), (float) read_real(args, 9), (float) read_real(args, 10), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_rohsenow_excess_temperature(read_real(args, 0), read_real(args, 1), read_real(args, 2), read_real(args, 3), read_real(args, 4), read_real(args, 5), read_real(args, 6), read_real(args, 7), read_real(args, 8), read_real(args, 9), read_real(args, 10), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_zuber_critical_heat_flux(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 9) {
        Rf_error("zuber_critical_heat_flux expects 9 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_zuber_critical_heat_flux_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), (float) read_real(args, 3), (float) read_real(args, 4), (float) read_real(args, 5), (float) read_real(args, 6), (float) read_real(args, 7), (float) read_real(args, 8), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_zuber_critical_heat_flux(read_real(args, 0), read_real(args, 1), read_real(args, 2), read_real(args, 3), read_real(args, 4), read_real(args, 5), read_real(args, 6), read_real(args, 7), read_real(args, 8), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_nusselt_film_thickness(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 10) {
        Rf_error("nusselt_film_thickness expects 10 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_nusselt_film_thickness_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), (float) read_real(args, 3), (float) read_real(args, 4), (float) read_real(args, 5), (float) read_real(args, 6), (float) read_real(args, 7), (float) read_real(args, 8), (float) read_real(args, 9), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_nusselt_film_thickness(read_real(args, 0), read_real(args, 1), read_real(args, 2), read_real(args, 3), read_real(args, 4), read_real(args, 5), read_real(args, 6), read_real(args, 7), read_real(args, 8), read_real(args, 9), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_nusselt_film_local_coefficient(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 10) {
        Rf_error("nusselt_film_local_coefficient expects 10 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_nusselt_film_local_coefficient_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), (float) read_real(args, 3), (float) read_real(args, 4), (float) read_real(args, 5), (float) read_real(args, 6), (float) read_real(args, 7), (float) read_real(args, 8), (float) read_real(args, 9), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_nusselt_film_local_coefficient(read_real(args, 0), read_real(args, 1), read_real(args, 2), read_real(args, 3), read_real(args, 4), read_real(args, 5), read_real(args, 6), read_real(args, 7), read_real(args, 8), read_real(args, 9), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_nusselt_film_condensation_plate(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 10) {
        Rf_error("nusselt_film_condensation_plate expects 10 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_nusselt_film_condensation_plate_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), (float) read_real(args, 3), (float) read_real(args, 4), (float) read_real(args, 5), (float) read_real(args, 6), (float) read_real(args, 7), (float) read_real(args, 8), (float) read_real(args, 9), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_nusselt_film_condensation_plate(read_real(args, 0), read_real(args, 1), read_real(args, 2), read_real(args, 3), read_real(args, 4), read_real(args, 5), read_real(args, 6), read_real(args, 7), read_real(args, 8), read_real(args, 9), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_condensate_flow_per_width(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 4) {
        Rf_error("condensate_flow_per_width expects 4 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_condensate_flow_per_width_f32((float) read_real(args, 0), (float) read_real(args, 1), (float) read_real(args, 2), (float) read_real(args, 3), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_condensate_flow_per_width(read_real(args, 0), read_real(args, 1), read_real(args, 2), read_real(args, 3), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_film_reynolds_number(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("film_reynolds_number expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_film_reynolds_number_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_film_reynolds_number(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static SEXP call_inclined_plate_gravity(SEXP args, int use_f32) {
    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != 2) {
        Rf_error("inclined_plate_gravity expects 2 arguments");
    }
    rm_htconv_error_detail detail;
    memset(&detail, 0, sizeof detail);
    int32_t status;
    double value = NA_REAL;
    int32_t range = NA_INTEGER;
    if (use_f32) {
        rm_htconv_estimate_f32 out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_inclined_plate_gravity_f32((float) read_real(args, 0), (float) read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = (double) out.value;
            range = out.out_of_range;
        }
    } else {
        rm_htconv_estimate out;
        memset(&out, 0, sizeof out);
        status = rm_htconv_inclined_plate_gravity(read_real(args, 0), read_real(args, 1), &out, &detail);
        if (status == 0) {
            value = out.value;
            range = out.out_of_range;
        }
    }
    return pack_result(status, value, range, &detail);
}

static const struct {
    const char *name;
    SEXP (*call)(SEXP, int);
} CALLS[] = {
    {"dittus_boelter_nusselt", call_dittus_boelter_nusselt},
    {"gnielinski_nusselt", call_gnielinski_nusselt},
    {"petukhov_friction_factor", call_petukhov_friction_factor},
    {"sieder_tate_turbulent_nusselt", call_sieder_tate_turbulent_nusselt},
    {"colburn_nusselt", call_colburn_nusselt},
    {"petukhov_nusselt", call_petukhov_nusselt},
    {"hausen_nusselt", call_hausen_nusselt},
    {"sieder_tate_laminar_nusselt", call_sieder_tate_laminar_nusselt},
    {"flat_plate_laminar_local_nusselt", call_flat_plate_laminar_local_nusselt},
    {"flat_plate_laminar_average_nusselt", call_flat_plate_laminar_average_nusselt},
    {"flat_plate_turbulent_local_nusselt", call_flat_plate_turbulent_local_nusselt},
    {"flat_plate_mixed_average_nusselt", call_flat_plate_mixed_average_nusselt},
    {"churchill_ozoe_flat_plate_local_nusselt", call_churchill_ozoe_flat_plate_local_nusselt},
    {"churchill_bernstein_cylinder_nusselt", call_churchill_bernstein_cylinder_nusselt},
    {"zukauskas_cylinder_nusselt", call_zukauskas_cylinder_nusselt},
    {"whitaker_sphere_nusselt", call_whitaker_sphere_nusselt},
    {"churchill_chu_vertical_plate_nusselt", call_churchill_chu_vertical_plate_nusselt},
    {"churchill_chu_vertical_plate_laminar_nusselt", call_churchill_chu_vertical_plate_laminar_nusselt},
    {"churchill_chu_horizontal_cylinder_nusselt", call_churchill_chu_horizontal_cylinder_nusselt},
    {"churchill_sphere_natural_nusselt", call_churchill_sphere_natural_nusselt},
    {"horizontal_plate_upper_hot_nusselt", call_horizontal_plate_upper_hot_nusselt},
    {"horizontal_plate_lower_hot_nusselt", call_horizontal_plate_lower_hot_nusselt},
    {"hollands_horizontal_enclosure_nusselt", call_hollands_horizontal_enclosure_nusselt},
    {"globe_dropkin_horizontal_enclosure_nusselt", call_globe_dropkin_horizontal_enclosure_nusselt},
    {"catton_vertical_enclosure_nusselt", call_catton_vertical_enclosure_nusselt},
    {"macgregor_emery_vertical_enclosure_nusselt", call_macgregor_emery_vertical_enclosure_nusselt},
    {"concentric_cylinders_conductivity_ratio", call_concentric_cylinders_conductivity_ratio},
    {"concentric_spheres_conductivity_ratio", call_concentric_spheres_conductivity_ratio},
    {"zukauskas_tube_bank_nusselt", call_zukauskas_tube_bank_nusselt},
    {"zukauskas_row_correction", call_zukauskas_row_correction},
    {"tube_bank_max_velocity_ratio", call_tube_bank_max_velocity_ratio},
    {"fand_cylinder_nusselt", call_fand_cylinder_nusselt},
    {"perkins_leppert_cylinder_nusselt", call_perkins_leppert_cylinder_nusselt},
    {"sanitjai_goldstein_cylinder_nusselt", call_sanitjai_goldstein_cylinder_nusselt},
    {"flat_plate_laminar_heat_flux_local_nusselt", call_flat_plate_laminar_heat_flux_local_nusselt},
    {"flat_plate_turbulent_heat_flux_local_nusselt", call_flat_plate_turbulent_heat_flux_local_nusselt},
    {"churchill_ozoe_heat_flux_local_nusselt", call_churchill_ozoe_heat_flux_local_nusselt},
    {"unheated_start_laminar_factor", call_unheated_start_laminar_factor},
    {"unheated_start_turbulent_factor", call_unheated_start_turbulent_factor},
    {"seban_shimazaki_nusselt", call_seban_shimazaki_nusselt},
    {"skupinski_nusselt", call_skupinski_nusselt},
    {"lyon_nusselt", call_lyon_nusselt},
    {"vdi_laminar_mean_nusselt_t", call_vdi_laminar_mean_nusselt_t},
    {"shah_entry_mean_nusselt_t", call_shah_entry_mean_nusselt_t},
    {"shah_london_rectangular_nusselt_t", call_shah_london_rectangular_nusselt_t},
    {"shah_london_rectangular_nusselt_h1", call_shah_london_rectangular_nusselt_h1},
    {"rectangular_hydraulic_diameter", call_rectangular_hydraulic_diameter},
    {"haaland_friction_factor", call_haaland_friction_factor},
    {"swamee_jain_friction_factor", call_swamee_jain_friction_factor},
    {"colebrook_friction_factor", call_colebrook_friction_factor},
    {"mixed_convection_nusselt", call_mixed_convection_nusselt},
    {"richardson_number", call_richardson_number},
    {"popiel_churchill_vertical_cylinder_nusselt", call_popiel_churchill_vertical_cylinder_nusselt},
    {"kuehn_goldstein_horizontal_cylinder_nusselt", call_kuehn_goldstein_horizontal_cylinder_nusselt},
    {"straight_fin_efficiency_adiabatic_tip", call_straight_fin_efficiency_adiabatic_tip},
    {"straight_fin_efficiency_convective_tip", call_straight_fin_efficiency_convective_tip},
    {"pin_fin_efficiency_adiabatic_tip", call_pin_fin_efficiency_adiabatic_tip},
    {"pin_fin_efficiency_convective_tip", call_pin_fin_efficiency_convective_tip},
    {"corrected_fin_length", call_corrected_fin_length},
    {"overall_surface_efficiency", call_overall_surface_efficiency},
    {"annular_fin_efficiency_adiabatic_tip", call_annular_fin_efficiency_adiabatic_tip},
    {"annular_fin_efficiency_convective_tip", call_annular_fin_efficiency_convective_tip},
    {"rohsenow_heat_flux", call_rohsenow_heat_flux},
    {"rohsenow_excess_temperature", call_rohsenow_excess_temperature},
    {"zuber_critical_heat_flux", call_zuber_critical_heat_flux},
    {"nusselt_film_thickness", call_nusselt_film_thickness},
    {"nusselt_film_local_coefficient", call_nusselt_film_local_coefficient},
    {"nusselt_film_condensation_plate", call_nusselt_film_condensation_plate},
    {"condensate_flow_per_width", call_condensate_flow_per_width},
    {"film_reynolds_number", call_film_reynolds_number},
    {"inclined_plate_gravity", call_inclined_plate_gravity},
};

SEXP ricemath_htconv_call(SEXP name, SEXP args, SEXP use_f32) {
    const char *wanted;
    int flag;
    size_t i;
    if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1) {
        Rf_error("function name must be one string");
    }
    wanted = Rf_translateCharUTF8(STRING_ELT(name, 0));
    flag = Rf_asLogical(use_f32);
    if (flag == NA_LOGICAL) {
        Rf_error("the binary32 flag must be TRUE or FALSE");
    }
    for (i = 0; i < sizeof CALLS / sizeof CALLS[0]; i++) {
        if (strcmp(CALLS[i].name, wanted) == 0) {
            return CALLS[i].call(args, flag);
        }
    }
    Rf_error("unknown function");
    return R_NilValue;
}

SEXP ricemath_htconv_zuber_large_plate_constant(void) {
    return Rf_ScalarReal(rm_htconv_zuber_large_plate_constant());
}

SEXP ricemath_htconv_version(void) {
    const char *text = rm_htconv_version();
    SEXP out = PROTECT(Rf_allocVector(STRSXP, 1));
    if (text == NULL) {
        text = "";
    }
    SET_STRING_ELT(out, 0, Rf_mkChar(text));
    UNPROTECT(1);
    return out;
}

SEXP ricemath_htconv_error_kind(SEXP code) {
    SEXP out = PROTECT(Rf_allocVector(INTSXP, 1));
    INTEGER(out)[0] = rm_htconv_error_kind((int32_t) Rf_asInteger(code));
    UNPROTECT(1);
    return out;
}

SEXP ricemath_htconv_error_kind_name(SEXP code) {
    const char *text;
    SEXP out = PROTECT(Rf_allocVector(STRSXP, 1));
    text = rm_htconv_error_kind_name((int32_t) Rf_asInteger(code));
    if (text == NULL) {
        text = "";
    }
    SET_STRING_ELT(out, 0, Rf_mkChar(text));
    UNPROTECT(1);
    return out;
}

#define NOFX
#define FX_LEAD fx,
#define FX_TAIL , fx
#define PROP_MAX 16

#define PROP_FN(NAME, LEAD, TAIL) \
static int32_t prop_##NAME(int n, const double *v, const double *s, const double *c, \
    int32_t fx, int use_f32, double *ov, double *os, int32_t *note, double *g, \
    rm_htconv_error_detail *d) { \
    int32_t st; \
    int i; \
    (void) fx; \
    if (use_f32) { \
        float fv[PROP_MAX], fs[PROP_MAX], fg[PROP_MAX], fc[PROP_MAX * PROP_MAX]; \
        float o1 = 0, o2 = 0; \
        for (i = 0; i < n; i++) { fv[i] = (float) v[i]; fs[i] = (float) s[i]; } \
        if (c != NULL) { for (i = 0; i < n * n; i++) fc[i] = (float) c[i]; } \
        st = rm_ht_conv_##NAME##_f32_propagate(LEAD fv, fs, c != NULL ? fc : NULL, \
            &o1, &o2, note, fg TAIL, d); \
        if (st == 0) { \
            *ov = (double) o1; *os = (double) o2; \
            for (i = 0; i < n; i++) g[i] = (double) fg[i]; \
        } \
        return st; \
    } \
    st = rm_ht_conv_##NAME##_propagate(LEAD v, s, c, ov, os, note, g TAIL, d); \
    return st; \
}

PROP_FN(dittus_boelter_nusselt, , FX_TAIL)
PROP_FN(gnielinski_nusselt, , )
PROP_FN(petukhov_friction_factor, , )
PROP_FN(sieder_tate_turbulent_nusselt, , )
PROP_FN(colburn_nusselt, , )
PROP_FN(petukhov_nusselt, , )
PROP_FN(hausen_nusselt, , )
PROP_FN(sieder_tate_laminar_nusselt, , )
PROP_FN(flat_plate_laminar_local_nusselt, , )
PROP_FN(flat_plate_laminar_average_nusselt, , )
PROP_FN(flat_plate_turbulent_local_nusselt, , )
PROP_FN(flat_plate_mixed_average_nusselt, , )
PROP_FN(churchill_ozoe_flat_plate_local_nusselt, , )
PROP_FN(churchill_bernstein_cylinder_nusselt, , )
PROP_FN(zukauskas_cylinder_nusselt, , )
PROP_FN(whitaker_sphere_nusselt, , )
PROP_FN(churchill_chu_vertical_plate_nusselt, , )
PROP_FN(churchill_chu_vertical_plate_laminar_nusselt, , )
PROP_FN(churchill_chu_horizontal_cylinder_nusselt, , )
PROP_FN(churchill_sphere_natural_nusselt, , )
PROP_FN(horizontal_plate_upper_hot_nusselt, , )
PROP_FN(horizontal_plate_lower_hot_nusselt, , )
PROP_FN(hollands_horizontal_enclosure_nusselt, , )
PROP_FN(globe_dropkin_horizontal_enclosure_nusselt, , )
PROP_FN(catton_vertical_enclosure_nusselt, , )
PROP_FN(macgregor_emery_vertical_enclosure_nusselt, , )
PROP_FN(concentric_cylinders_conductivity_ratio, , )
PROP_FN(concentric_spheres_conductivity_ratio, , )
PROP_FN(zukauskas_tube_bank_nusselt, FX_LEAD, )
PROP_FN(tube_bank_max_velocity_ratio, FX_LEAD, )
PROP_FN(fand_cylinder_nusselt, , )
PROP_FN(perkins_leppert_cylinder_nusselt, , )
PROP_FN(sanitjai_goldstein_cylinder_nusselt, , )
PROP_FN(flat_plate_laminar_heat_flux_local_nusselt, , )
PROP_FN(flat_plate_turbulent_heat_flux_local_nusselt, , )
PROP_FN(churchill_ozoe_heat_flux_local_nusselt, , )
PROP_FN(unheated_start_laminar_factor, , )
PROP_FN(unheated_start_turbulent_factor, , )
PROP_FN(seban_shimazaki_nusselt, , )
PROP_FN(skupinski_nusselt, , )
PROP_FN(lyon_nusselt, , )
PROP_FN(vdi_laminar_mean_nusselt_t, , )
PROP_FN(shah_entry_mean_nusselt_t, , )
PROP_FN(shah_london_rectangular_nusselt_t, , )
PROP_FN(shah_london_rectangular_nusselt_h1, , )
PROP_FN(rectangular_hydraulic_diameter, , )
PROP_FN(haaland_friction_factor, , )
PROP_FN(swamee_jain_friction_factor, , )
PROP_FN(colebrook_friction_factor, , )
PROP_FN(mixed_convection_nusselt, , FX_TAIL)
PROP_FN(richardson_number, , )
PROP_FN(popiel_churchill_vertical_cylinder_nusselt, , )
PROP_FN(kuehn_goldstein_horizontal_cylinder_nusselt, , )
PROP_FN(straight_fin_efficiency_adiabatic_tip, , )
PROP_FN(straight_fin_efficiency_convective_tip, , )
PROP_FN(pin_fin_efficiency_adiabatic_tip, , )
PROP_FN(pin_fin_efficiency_convective_tip, , )
PROP_FN(corrected_fin_length, , )
PROP_FN(overall_surface_efficiency, , )
PROP_FN(annular_fin_efficiency_adiabatic_tip, , )
PROP_FN(annular_fin_efficiency_convective_tip, , )

typedef int32_t (*prop_call)(int, const double *, const double *, const double *, int32_t, int,
    double *, double *, int32_t *, double *, rm_htconv_error_detail *);

static const struct {
    const char *name;
    int count;
    int has_fixed;
    prop_call call;
} PROPS[] = {
    {"dittus_boelter_nusselt", 2, 1, prop_dittus_boelter_nusselt},
    {"gnielinski_nusselt", 3, 0, prop_gnielinski_nusselt},
    {"petukhov_friction_factor", 1, 0, prop_petukhov_friction_factor},
    {"sieder_tate_turbulent_nusselt", 3, 0, prop_sieder_tate_turbulent_nusselt},
    {"colburn_nusselt", 2, 0, prop_colburn_nusselt},
    {"petukhov_nusselt", 3, 0, prop_petukhov_nusselt},
    {"hausen_nusselt", 3, 0, prop_hausen_nusselt},
    {"sieder_tate_laminar_nusselt", 4, 0, prop_sieder_tate_laminar_nusselt},
    {"flat_plate_laminar_local_nusselt", 2, 0, prop_flat_plate_laminar_local_nusselt},
    {"flat_plate_laminar_average_nusselt", 2, 0, prop_flat_plate_laminar_average_nusselt},
    {"flat_plate_turbulent_local_nusselt", 2, 0, prop_flat_plate_turbulent_local_nusselt},
    {"flat_plate_mixed_average_nusselt", 3, 0, prop_flat_plate_mixed_average_nusselt},
    {"churchill_ozoe_flat_plate_local_nusselt", 2, 0, prop_churchill_ozoe_flat_plate_local_nusselt},
    {"churchill_bernstein_cylinder_nusselt", 2, 0, prop_churchill_bernstein_cylinder_nusselt},
    {"zukauskas_cylinder_nusselt", 3, 0, prop_zukauskas_cylinder_nusselt},
    {"whitaker_sphere_nusselt", 3, 0, prop_whitaker_sphere_nusselt},
    {"churchill_chu_vertical_plate_nusselt", 2, 0, prop_churchill_chu_vertical_plate_nusselt},
    {"churchill_chu_vertical_plate_laminar_nusselt", 2, 0, prop_churchill_chu_vertical_plate_laminar_nusselt},
    {"churchill_chu_horizontal_cylinder_nusselt", 2, 0, prop_churchill_chu_horizontal_cylinder_nusselt},
    {"churchill_sphere_natural_nusselt", 2, 0, prop_churchill_sphere_natural_nusselt},
    {"horizontal_plate_upper_hot_nusselt", 1, 0, prop_horizontal_plate_upper_hot_nusselt},
    {"horizontal_plate_lower_hot_nusselt", 1, 0, prop_horizontal_plate_lower_hot_nusselt},
    {"hollands_horizontal_enclosure_nusselt", 1, 0, prop_hollands_horizontal_enclosure_nusselt},
    {"globe_dropkin_horizontal_enclosure_nusselt", 2, 0, prop_globe_dropkin_horizontal_enclosure_nusselt},
    {"catton_vertical_enclosure_nusselt", 3, 0, prop_catton_vertical_enclosure_nusselt},
    {"macgregor_emery_vertical_enclosure_nusselt", 3, 0, prop_macgregor_emery_vertical_enclosure_nusselt},
    {"concentric_cylinders_conductivity_ratio", 3, 0, prop_concentric_cylinders_conductivity_ratio},
    {"concentric_spheres_conductivity_ratio", 3, 0, prop_concentric_spheres_conductivity_ratio},
    {"zukauskas_tube_bank_nusselt", 4, 1, prop_zukauskas_tube_bank_nusselt},
    {"tube_bank_max_velocity_ratio", 2, 1, prop_tube_bank_max_velocity_ratio},
    {"fand_cylinder_nusselt", 2, 0, prop_fand_cylinder_nusselt},
    {"perkins_leppert_cylinder_nusselt", 3, 0, prop_perkins_leppert_cylinder_nusselt},
    {"sanitjai_goldstein_cylinder_nusselt", 2, 0, prop_sanitjai_goldstein_cylinder_nusselt},
    {"flat_plate_laminar_heat_flux_local_nusselt", 2, 0, prop_flat_plate_laminar_heat_flux_local_nusselt},
    {"flat_plate_turbulent_heat_flux_local_nusselt", 2, 0, prop_flat_plate_turbulent_heat_flux_local_nusselt},
    {"churchill_ozoe_heat_flux_local_nusselt", 2, 0, prop_churchill_ozoe_heat_flux_local_nusselt},
    {"unheated_start_laminar_factor", 1, 0, prop_unheated_start_laminar_factor},
    {"unheated_start_turbulent_factor", 1, 0, prop_unheated_start_turbulent_factor},
    {"seban_shimazaki_nusselt", 1, 0, prop_seban_shimazaki_nusselt},
    {"skupinski_nusselt", 1, 0, prop_skupinski_nusselt},
    {"lyon_nusselt", 1, 0, prop_lyon_nusselt},
    {"vdi_laminar_mean_nusselt_t", 3, 0, prop_vdi_laminar_mean_nusselt_t},
    {"shah_entry_mean_nusselt_t", 3, 0, prop_shah_entry_mean_nusselt_t},
    {"shah_london_rectangular_nusselt_t", 1, 0, prop_shah_london_rectangular_nusselt_t},
    {"shah_london_rectangular_nusselt_h1", 1, 0, prop_shah_london_rectangular_nusselt_h1},
    {"rectangular_hydraulic_diameter", 2, 0, prop_rectangular_hydraulic_diameter},
    {"haaland_friction_factor", 2, 0, prop_haaland_friction_factor},
    {"swamee_jain_friction_factor", 2, 0, prop_swamee_jain_friction_factor},
    {"colebrook_friction_factor", 2, 0, prop_colebrook_friction_factor},
    {"mixed_convection_nusselt", 3, 1, prop_mixed_convection_nusselt},
    {"richardson_number", 2, 0, prop_richardson_number},
    {"popiel_churchill_vertical_cylinder_nusselt", 3, 0, prop_popiel_churchill_vertical_cylinder_nusselt},
    {"kuehn_goldstein_horizontal_cylinder_nusselt", 2, 0, prop_kuehn_goldstein_horizontal_cylinder_nusselt},
    {"straight_fin_efficiency_adiabatic_tip", 1, 0, prop_straight_fin_efficiency_adiabatic_tip},
    {"straight_fin_efficiency_convective_tip", 2, 0, prop_straight_fin_efficiency_convective_tip},
    {"pin_fin_efficiency_adiabatic_tip", 1, 0, prop_pin_fin_efficiency_adiabatic_tip},
    {"pin_fin_efficiency_convective_tip", 2, 0, prop_pin_fin_efficiency_convective_tip},
    {"corrected_fin_length", 2, 0, prop_corrected_fin_length},
    {"overall_surface_efficiency", 3, 0, prop_overall_surface_efficiency},
    {"annular_fin_efficiency_adiabatic_tip", 2, 0, prop_annular_fin_efficiency_adiabatic_tip},
    {"annular_fin_efficiency_convective_tip", 3, 0, prop_annular_fin_efficiency_convective_tip},
};

static void set_item(SEXP out, SEXP names, int index, const char *key, SEXP item) {
    SET_STRING_ELT(names, index, Rf_mkChar(key));
    SET_VECTOR_ELT(out, index, item);
    UNPROTECT(1);
}

SEXP ricemath_htconv_propagate(SEXP name, SEXP nominal, SEXP std, SEXP corr, SEXP fixed,
                               SEXP use_f32) {
    const char *wanted;
    size_t k;
    int n, flag, i;
    int32_t fx = 0, status, note = 0;
    double value = NA_REAL, sd = NA_REAL, grad[PROP_MAX];
    rm_htconv_error_detail detail;
    const double *corr_ptr = NULL;
    const char *kind_name;
    const char *text;
    SEXP out, names, grad_v;
    if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1 || TYPEOF(nominal) != REALSXP
        || TYPEOF(std) != REALSXP || XLENGTH(std) != XLENGTH(nominal)
        || TYPEOF(fixed) != INTSXP) {
        Rf_error("bad arguments for propagation");
    }
    flag = Rf_asLogical(use_f32);
    n = (int) XLENGTH(nominal);
    if (flag == NA_LOGICAL || n < 1 || n > PROP_MAX) {
        Rf_error("bad arguments for propagation");
    }
    if (TYPEOF(corr) == REALSXP && XLENGTH(corr) == (R_xlen_t) n * n) {
        corr_ptr = REAL(corr);
    } else if (corr != R_NilValue) {
        Rf_error("the correlation must be a square matrix of the inputs");
    }
    wanted = Rf_translateCharUTF8(STRING_ELT(name, 0));
    for (k = 0; k < sizeof PROPS / sizeof PROPS[0]; k++) {
        if (strcmp(PROPS[k].name, wanted) == 0) break;
    }
    if (k == sizeof PROPS / sizeof PROPS[0]) {
        Rf_error("uncertain inputs are not supported for %s", wanted);
    }
    if (PROPS[k].count != n || XLENGTH(fixed) != (PROPS[k].has_fixed ? 1 : 0)) {
        Rf_error("%s expects %d numbers", wanted, PROPS[k].count);
    }
    if (PROPS[k].has_fixed) fx = INTEGER(fixed)[0];
    memset(&detail, 0, sizeof detail);
    for (i = 0; i < PROP_MAX; i++) grad[i] = NA_REAL;
    status = PROPS[k].call(n, REAL(nominal), REAL(std), corr_ptr, fx, flag, &value, &sd, &note,
                           grad, &detail);
    kind_name = rm_htconv_error_kind_name(status);
    if (kind_name == NULL) kind_name = "";
    text = rm_ht_conv_note_text(note);
    if (text == NULL) text = "";
    out = PROTECT(Rf_allocVector(VECSXP, 10));
    names = PROTECT(Rf_allocVector(STRSXP, 10));
    set_item(out, names, 0, "status", PROTECT(Rf_ScalarInteger(status)));
    set_item(out, names, 1, "value", PROTECT(Rf_ScalarReal(status == 0 ? value : NA_REAL)));
    set_item(out, names, 2, "std_dev", PROTECT(Rf_ScalarReal(status == 0 ? sd : NA_REAL)));
    set_item(out, names, 3, "note", PROTECT(Rf_ScalarInteger(status == 0 ? note : 0)));
    grad_v = PROTECT(Rf_allocVector(REALSXP, n));
    for (i = 0; i < n; i++) REAL(grad_v)[i] = status == 0 ? grad[i] : NA_REAL;
    set_item(out, names, 4, "grad", grad_v);
    set_item(out, names, 5, "field", PROTECT(Rf_ScalarString(
        mk_chars(detail.field, sizeof detail.field))));
    set_item(out, names, 6, "reason", PROTECT(Rf_ScalarString(
        mk_chars(detail.reason, sizeof detail.reason))));
    set_item(out, names, 7, "kind", PROTECT(Rf_ScalarInteger(status & 255)));
    set_item(out, names, 8, "kind_name", PROTECT(Rf_ScalarString(Rf_mkChar(kind_name))));
    set_item(out, names, 9, "note_text", PROTECT(Rf_ScalarString(mk_chars(text, 127))));
    Rf_setAttrib(out, R_NamesSymbol, names);
    UNPROTECT(2);
    return out;
}

SEXP ricemath_htconv_has_propagate(SEXP name) {
    size_t k;
    const char *wanted;
    if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1) {
        Rf_error("function name must be one string");
    }
    wanted = Rf_translateCharUTF8(STRING_ELT(name, 0));
    for (k = 0; k < sizeof PROPS / sizeof PROPS[0]; k++) {
        if (strcmp(PROPS[k].name, wanted) == 0) return Rf_ScalarLogical(1);
    }
    return Rf_ScalarLogical(0);
}

static const R_CallMethodDef CALL_METHODS[] = {
    {"ricemath_htconv_propagate", (DL_FUNC) &ricemath_htconv_propagate, 6},
    {"ricemath_htconv_has_propagate", (DL_FUNC) &ricemath_htconv_has_propagate, 1},
    {"ricemath_htconv_call", (DL_FUNC) &ricemath_htconv_call, 3},
    {"ricemath_htconv_zuber_large_plate_constant", (DL_FUNC) &ricemath_htconv_zuber_large_plate_constant, 0},
    {"ricemath_htconv_version", (DL_FUNC) &ricemath_htconv_version, 0},
    {"ricemath_htconv_error_kind", (DL_FUNC) &ricemath_htconv_error_kind, 1},
    {"ricemath_htconv_error_kind_name", (DL_FUNC) &ricemath_htconv_error_kind_name, 1},
    {NULL, NULL, 0}
};

void R_init_ricemath_htconv(DllInfo *dll) {
    R_registerRoutines(dll, NULL, CALL_METHODS, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}

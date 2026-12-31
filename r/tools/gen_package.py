"""Write the R package under r/ from capi/include/ricemath_htconv.h.

The generated C wrappers and R functions are the package. This script does not
run during the gate. Re-run it when the C header gains a function.
"""

from __future__ import annotations

import importlib.util
import re
import textwrap
from pathlib import Path
from typing import NoReturn

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi" / "include" / "ricemath_htconv.h"
PKG = ROOT / "r"
SKIP_PUBLIC = set()  # filled after the header parse; non-C names go on the user page


def die(message: str) -> NoReturn:
    """Stop the script with a message."""
    raise SystemExit(message)


DECL = re.compile(r"^int32_t (rm_htconv_[A-Za-z0-9_]+)\((.*)\);\s*$", re.MULTILINE)


def parse_header() -> list[dict]:
    """Return one record per f64 estimate function, in header order."""
    text = HEADER.read_text(encoding="utf-8")
    found = []
    for name, args in DECL.findall(text):
        if name.endswith("_f32"):
            continue
        if "rm_htconv_estimate" not in args:
            continue
        inputs = []
        for raw in args.split(","):
            part = raw.strip()
            if not part or "*" in part:
                continue
            tokens = part.split()
            ctype, arg = tokens[0], tokens[-1]
            if arg in ("heat_flow", "layout", "assisting", "rows"):
                kind = arg
            elif ctype == "uint32_t":
                kind = "rows"
            elif ctype == "int32_t":
                kind = "integer"
            else:
                kind = "number"
            code = {"double": "d", "float": "d", "int32_t": "i", "uint32_t": "u"}[ctype]
            inputs.append({"name": arg, "kind": kind, "code": code})
        found.append({"c_name": name, "name": name.removeprefix("rm_htconv_"), "inputs": inputs})
    if len(found) < 30:
        die(f"expected the header functions, found {len(found)}")
    return found


def c_read(code: str, index: int, *, f32: bool) -> str:
    """Return the C expression that reads one argument."""
    if code == "d" and f32:
        return f"(float) read_real(args, {index})"
    if code == "d":
        return f"read_real(args, {index})"
    if code == "u":
        return f"read_u32(args, {index})"
    return f"read_i32(args, {index})"


PROPAGATE = re.compile(r"^int32_t rm_ht_conv_([a-z0-9_]+)_propagate\((.*)\);\s*$", re.MULTILINE)


def parse_propagate() -> dict[str, str]:
    """Map each function with a `_propagate` form to the place of its fixed choice."""
    header = ROOT / "capi" / "include" / "ricemath_ht_conv_uncertain_calls.h"
    found = {}
    for name, args in PROPAGATE.findall(header.read_text(encoding="utf-8")):
        if name.endswith("_f32"):
            continue
        if args.startswith("int32_t "):
            found[name] = "first"
        elif re.search(r"int32_t \w+, rm_htconv_error_detail", args):
            found[name] = "last"
        else:
            found[name] = "none"
    return found


def emit_propagate_c(functions: list[dict]) -> str:
    """Return the C text of the propagate wrappers and their table."""
    forms = parse_propagate()
    defs = []
    table = []
    for fn in functions:
        place = forms.get(fn["name"])
        kinds = [item["kind"] for item in fn["inputs"]]
        if place is None or any(k in ("rows", "integer") for k in kinds):
            continue
        lead, tail = {"first": ("FX_LEAD", ""), "last": ("", "FX_TAIL"), "none": ("", "")}[place]
        defs.append(f"PROP_FN({fn['name']}, {lead}, {tail})")
        entry = f'{{"{fn["name"]}", {kinds.count("number")}, {int(place != "none")}'
        table.append(f"    {entry}, prop_{fn['name']}}},")
    return (
        (PKG / "tools" / "propagate.c.in")
        .read_text(encoding="utf-8")
        .replace("/*__DEFS__*/", "\n".join(defs))
        .replace("/*__TABLE__*/", "\n".join(table))
    )


def emit_c(functions: list[dict]) -> str:
    """Return the C source of the wrappers."""
    prop_block = emit_propagate_c(functions)
    bodies = []
    table = []
    for fn in functions:
        n_arg = len(fn["inputs"])
        args64 = ", ".join(
            c_read(item["code"], i, f32=False) for i, item in enumerate(fn["inputs"])
        )
        args32 = ", ".join(
            c_read(item["code"], i, f32=True) for i, item in enumerate(fn["inputs"])
        )
        comma64 = ", " if args64 else ""
        comma32 = ", " if args32 else ""
        bodies.append(
            textwrap.dedent(
                f"""\
                static SEXP call_{fn["name"]}(SEXP args, int use_f32) {{
                    if (TYPEOF(args) != VECSXP || (int) XLENGTH(args) != {n_arg}) {{
                        Rf_error("{fn["name"]} expects {n_arg} arguments");
                    }}
                    rm_htconv_error_detail detail;
                    memset(&detail, 0, sizeof detail);
                    int32_t status;
                    double value = NA_REAL;
                    int32_t range = NA_INTEGER;
                    if (use_f32) {{
                        rm_htconv_estimate_f32 out;
                        memset(&out, 0, sizeof out);
                        status = rm_htconv_{fn["name"]}_f32({args32}{comma32}&out, &detail);
                        if (status == 0) {{
                            value = (double) out.value;
                            range = out.out_of_range;
                        }}
                    }} else {{
                        rm_htconv_estimate out;
                        memset(&out, 0, sizeof out);
                        status = rm_htconv_{fn["name"]}({args64}{comma64}&out, &detail);
                        if (status == 0) {{
                            value = out.value;
                            range = out.out_of_range;
                        }}
                    }}
                    return pack_result(status, value, range, &detail);
                }}
                """
            )
        )
        table.append(f'    {{"{fn["name"]}", call_{fn["name"]}}},')
    table_text = "\n".join(table)
    calls = "\n".join(bodies)
    return (f"""/* Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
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

static SEXP mk_chars(const char *text, size_t cap) {{
    char buf[160];
    size_t n = 0;
    if (text == NULL) {{
        buf[0] = '\\0';
        return Rf_mkChar(buf);
    }}
    while (n + 1 < sizeof buf && n < cap && text[n] != '\\0') {{
        buf[n] = text[n];
        n++;
    }}
    buf[n] = '\\0';
    return Rf_mkChar(buf);
}}

static double read_real(SEXP args, int index) {{
    SEXP item = VECTOR_ELT(args, index);
    if (TYPEOF(item) == REALSXP && XLENGTH(item) == 1) {{
        return REAL(item)[0];
    }}
    if (TYPEOF(item) == INTSXP && XLENGTH(item) == 1 && INTEGER(item)[0] != NA_INTEGER) {{
        return (double) INTEGER(item)[0];
    }}
    Rf_error("argument %d must be one number", index + 1);
    return NA_REAL;
}}

static int32_t read_i32(SEXP args, int index) {{
    SEXP item = VECTOR_ELT(args, index);
    if (TYPEOF(item) == INTSXP && XLENGTH(item) == 1) {{
        return (int32_t) INTEGER(item)[0];
    }}
    if (TYPEOF(item) == REALSXP && XLENGTH(item) == 1) {{
        double value = REAL(item)[0];
        if (!R_FINITE(value) || value < -2147483648.0 || value > 2147483647.0 """
f"""|| value != floor(value)) {{
            Rf_error("argument %d must be one integer", index + 1);
        }}
        return (int32_t) value;
    }}
    Rf_error("argument %d must be one integer", index + 1);
    return 0;
}}

static uint32_t read_u32(SEXP args, int index) {{
    double value = read_real(args, index);
    if (!R_FINITE(value) || value < 0.0 || value > 4294967295.0 || value != floor(value)) {{
        Rf_error("argument %d must be a whole number from 0 to 4294967295", index + 1);
    }}
    return (uint32_t) value;
}}

static SEXP pack_result(int32_t status, double value, int32_t range, """
f"""const rm_htconv_error_detail *detail) {{
    const char *keys[] = {{"status", "value", "out_of_range", """
f""""field", "reason", "kind", "kind_name"}};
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
    if (kind_name == NULL) {{
        kind_name = "";
    }}
    for (i = 0; i < 7; i++) {{
        SET_STRING_ELT(names, i, Rf_mkChar(keys[i]));
    }}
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
}}

{calls}
static const struct {{
    const char *name;
    SEXP (*call)(SEXP, int);
}} CALLS[] = {{
{table_text}
}};

SEXP ricemath_htconv_call(SEXP name, SEXP args, SEXP use_f32) {{
    const char *wanted;
    int flag;
    size_t i;
    if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1) {{
        Rf_error("function name must be one string");
    }}
    wanted = Rf_translateCharUTF8(STRING_ELT(name, 0));
    flag = Rf_asLogical(use_f32);
    if (flag == NA_LOGICAL) {{
        Rf_error("the binary32 flag must be TRUE or FALSE");
    }}
    for (i = 0; i < sizeof CALLS / sizeof CALLS[0]; i++) {{
        if (strcmp(CALLS[i].name, wanted) == 0) {{
            return CALLS[i].call(args, flag);
        }}
    }}
    Rf_error("unknown function");
    return R_NilValue;
}}

SEXP ricemath_htconv_zuber_large_plate_constant(void) {{
    return Rf_ScalarReal(rm_htconv_zuber_large_plate_constant());
}}

SEXP ricemath_htconv_version(void) {{
    const char *text = rm_htconv_version();
    SEXP out = PROTECT(Rf_allocVector(STRSXP, 1));
    if (text == NULL) {{
        text = "";
    }}
    SET_STRING_ELT(out, 0, Rf_mkChar(text));
    UNPROTECT(1);
    return out;
}}

SEXP ricemath_htconv_error_kind(SEXP code) {{
    SEXP out = PROTECT(Rf_allocVector(INTSXP, 1));
    INTEGER(out)[0] = rm_htconv_error_kind((int32_t) Rf_asInteger(code));
    UNPROTECT(1);
    return out;
}}

SEXP ricemath_htconv_error_kind_name(SEXP code) {{
    const char *text;
    SEXP out = PROTECT(Rf_allocVector(STRSXP, 1));
    text = rm_htconv_error_kind_name((int32_t) Rf_asInteger(code));
    if (text == NULL) {{
        text = "";
    }}
    SET_STRING_ELT(out, 0, Rf_mkChar(text));
    UNPROTECT(1);
    return out;
}}

{prop_block}
static const R_CallMethodDef CALL_METHODS[] = {{
    {{"ricemath_htconv_propagate", (DL_FUNC) &ricemath_htconv_propagate, 6}},
    {{"ricemath_htconv_has_propagate", (DL_FUNC) &ricemath_htconv_has_propagate, 1}},
    {{"ricemath_htconv_call", (DL_FUNC) &ricemath_htconv_call, 3}},
    {{"ricemath_htconv_zuber_large_plate_constant", (DL_FUNC) &ricemath_htconv_zuber_large_plate_constant, 0}},
    {{"ricemath_htconv_version", (DL_FUNC) &ricemath_htconv_version, 0}},
    {{"ricemath_htconv_error_kind", (DL_FUNC) &ricemath_htconv_error_kind, 1}},
    {{"ricemath_htconv_error_kind_name", (DL_FUNC) &ricemath_htconv_error_kind_name, 1}},
    {{NULL, NULL, 0}}
}};

void R_init_ricemath_htconv(DllInfo *dll) {{
    R_registerRoutines(dll, NULL, CALL_METHODS, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}}
""")


def emit_r(functions: list[dict]) -> str:
    """Return the R source of the exported functions."""
    sig_rows = []
    wrappers = []
    for fn in functions:
        names = ", ".join(f'"{item["name"]}"' for item in fn["inputs"])
        kinds = ", ".join(f'"{item["kind"]}"' for item in fn["inputs"])
        sig_rows.append(
            f'  {fn["name"]} = list(names = c({names}), kinds = c({kinds}))'
        )
        formals = ", ".join(item["name"] for item in fn["inputs"])
        prepared = []
        passed = []
        for item in fn["inputs"]:
            converter = {
                "heat_flow": ".as_heat_flow",
                "layout": ".as_layout",
                "assisting": ".as_assisting",
                "rows": ".as_rows",
                "integer": ".as_rows",
            }.get(item["kind"])
            if converter:
                prepared.append(f"  {item['name']} <- {converter}({item['name']})")
            passed.append(item["name"])
        prep = "\n".join(prepared)
        if prep:
            prep += "\n"
        arg_list = ", ".join(passed)
        wrappers.append(
            textwrap.dedent(
                f"""\
                {fn["name"]} <- function({formals}) {{
                {prep}  .htconv_invoke("{fn["name"]}", list({arg_list}), FALSE)
                }}

                {fn["name"]}_f32 <- function({formals}) {{
                {prep}  .htconv_invoke("{fn["name"]}", list({arg_list}), TRUE)
                }}
                """
            )
        )
    sig = ",\n".join(sig_rows)
    body = "\n".join(wrappers)
    uncertain_r = (PKG / "tools" / "propagate.R.in").read_text(encoding="utf-8")
    return f"""# Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

.range_names <- c(
  "re", "pr", "ra", "re_c", "viscosity_ratio", "h_over_l", "st_over_sl", "pe", "gz"
)

.htconv_signature <- list(
{sig}
)

.as_heat_flow <- function(value) {{
  if (length(value) != 1L) stop("heat_flow must be one value", call. = FALSE)
  if (is.character(value)) {{
    if (value %in% c("to_fluid", "ToFluid")) return(0L)
    if (value %in% c("from_fluid", "FromFluid")) return(1L)
    stop("heat_flow must be \\"to_fluid\\" or \\"from_fluid\\"", call. = FALSE)
  }}
  if (is.na(value)) stop("heat_flow must be 0 or 1", call. = FALSE)
  as.integer(value)
}}

.as_layout <- function(value) {{
  if (length(value) != 1L) stop("layout must be one value", call. = FALSE)
  if (is.character(value)) {{
    if (value %in% c("aligned", "Aligned")) return(0L)
    if (value %in% c("staggered", "Staggered")) return(1L)
    stop("layout must be \\"aligned\\" or \\"staggered\\"", call. = FALSE)
  }}
  if (is.na(value)) stop("layout must be 0 or 1", call. = FALSE)
  as.integer(value)
}}

.as_assisting <- function(value) {{
  if (length(value) != 1L) stop("assisting must be one value", call. = FALSE)
  if (is.character(value)) {{
    if (value %in% c("assisting", "true", "TRUE")) return(1L)
    if (value %in% c("opposing", "false", "FALSE")) return(0L)
    stop("assisting must be \\"assisting\\" or \\"opposing\\"", call. = FALSE)
  }}
  if (is.logical(value)) {{
    if (is.na(value)) stop("assisting must be TRUE or FALSE", call. = FALSE)
    return(as.integer(value))
  }}
  if (is.na(value)) stop("assisting must be 0 or 1", call. = FALSE)
  as.integer(value)
}}

.as_rows <- function(value) {{
  if (length(value) != 1L || is.na(value)) {{
    stop("rows must be one whole number", call. = FALSE)
  }}
  number <- as.numeric(value)
  if (!is.finite(number) || number < 0 || number > 4294967295 || number != floor(number)) {{
    stop("rows must be a whole number from 0 to 4294967295", call. = FALSE)
  }}
  if (number > 2147483647) number else as.integer(number)
}}

.htconv_range_name <- function(code) {{
  code <- as.integer(code)
  if (is.na(code) || code == 0L) {{
    NULL
  }} else if (code >= 1L && code <= length(.range_names)) {{
    .range_names[[code]]
  }} else {{
    "other"
  }}
}}

.htconv_stop <- function(raw) {{
  kind_name <- raw$kind_name
  if (!nzchar(kind_name)) kind_name <- "unknown_error"
  label <- switch(
    kind_name,
    invalid_input = "Invalid input",
    no_value = "No value",
    out_of_range = "Out of range",
    null_pointer = "Null pointer",
    panic = "Panic",
    unknown_error = "Unknown error",
    kind_name
  )
  name <- raw$field
  if (!nzchar(name)) name <- "(none)"
  message <- sprintf("%s: status %d, name %s", label, raw$status, name)
  if (nzchar(raw$reason)) message <- paste0(message, ". ", raw$reason)
  cond <- structure(
    list(
      message = message,
      status = as.integer(raw$status),
      kind = as.integer(raw$kind),
      kind_name = kind_name,
      name = raw$field,
      reason = raw$reason,
      call = sys.call(-1)
    ),
    class = c(paste0("htconv_", kind_name), "htconv_error", "error", "condition")
  )
  stop(cond)
}}

.htconv_plain <- function(name, args, use_f32) {{
  raw <- .Call("ricemath_htconv_call", name, args, isTRUE(use_f32), PACKAGE = "ricemath.htconv")
  if (raw$status != 0L) .htconv_stop(raw)
  structure(
    list(value = raw$value, out_of_range = .htconv_range_name(raw$out_of_range)),
    class = "htconv_estimate"
  )
}}

{uncertain_r}
format.htconv_estimate <- function(x, ...) {{
  flag <- if (is.null(x$out_of_range)) "NULL" else x$out_of_range
  shown <- if (is.object(x$value)) format(x$value)[[1L]] else sprintf("%g", x$value)
  sprintf("htconv_estimate(value = %s, out_of_range = %s)", shown, flag)
}}

print.htconv_estimate <- function(x, ...) {{
  cat(format(x), "\\n", sep = "")
  invisible(x)
}}

zuber_large_plate_constant <- function() {{
  .Call("ricemath_htconv_zuber_large_plate_constant", PACKAGE = "ricemath.htconv")
}}

htconv_version <- function() {{
  .Call("ricemath_htconv_version", PACKAGE = "ricemath.htconv")
}}

error_kind <- function(status) {{
  .Call("ricemath_htconv_error_kind", as.integer(status), PACKAGE = "ricemath.htconv")
}}

error_kind_name <- function(status) {{
  .Call("ricemath_htconv_error_kind_name", as.integer(status), PACKAGE = "ricemath.htconv")
}}

{body}
"""


def rd_escape(text: str) -> str:
    """Escape the characters that Rd treats as markup."""
    return text.replace("\\", "\\\\").replace("%", "\\%").replace("{", "\\{").replace("}", "\\}")


def emit_rd(fn: dict, plain: str) -> str:
    """Return the Rd page of one function."""
    args = fn["inputs"]
    usage = ", ".join(item["name"] for item in args)
    items = "\n".join(
        f"\\item{{{item['name']}}}"
        f"{{Input of {rd_escape(fn['name'])}. See the README for its unit and limits.}}"
        for item in args
    )
    if not items:
        items = "\\item{none}{This function takes no numeric input.}"
    return f"""\\name{{{fn["name"]}}}
\\alias{{{fn["name"]}}}
\\alias{{{fn["name"]}_f32}}
\\title{{{rd_escape(fn["name"])}}}
\\description{{
{rd_escape(plain)}
}}
\\usage{{
{fn["name"]}({usage})
{fn["name"]}_f32({usage})
}}
\\arguments{{
{items}
}}
\\value{{
An object of class \\code{{htconv_estimate}} with \\code{{value}} and \\code{{out_of_range}}.
\\code{{out_of_range}} is NULL when every input is inside the validity range.
}}
"""


CALL_HINTS = {
    "heat_flow": '`heat_flow` is `"to_fluid"` or `"from_fluid"`',
    "layout": '`layout` is `"aligned"` or `"staggered"`',
    "assisting": '`assisting` is `"assisting"` or `"opposing"`',
    "rows": "`rows` is a whole number",
}


def call_hints(inputs: list[dict]) -> list[str]:
    """Return the sentence parts that explain the text inputs of a call."""
    return [CALL_HINTS[item["kind"]] for item in inputs if item["kind"] in CALL_HINTS]


def function_sections(functions: list[dict]) -> tuple[str, dict[str, str], list[str]]:
    """Return the README function sections, the plain words and the absent names."""
    text = (ROOT / "docs" / "pages" / "functions.md").read_text(encoding="utf-8")
    wrapped = {fn["name"] for fn in functions}
    by_name = {fn["name"]: fn for fn in functions}
    plain: dict[str, str] = {}
    chunks: list[str] = []
    last_h2 = None
    emitted_h2 = None
    absent: list[str] = []
    pattern = re.compile(r"(?m)^(##+ )([^\n]+)\n")
    positions = list(pattern.finditer(text))
    for index, match in enumerate(positions):
        level = match.group(1).count("#")
        title = match.group(2).strip()
        start = match.end()
        end = positions[index + 1].start() if index + 1 < len(positions) else len(text)
        if level == 2:
            last_h2 = title
            continue
        if level != 3:
            continue
        name = title.strip("`").split("(")[0]
        body = text[start:end]
        plain_match = re.search(
            r"\*\*In plain words:\*\*[ \t]*(.*?)(?=\n\s*\n|\Z)", body, re.DOTALL
        )
        words = " ".join(plain_match.group(1).split()) if plain_match else ""
        plain[name] = words
        if name not in wrapped:
            absent.append(name)
            continue
        if last_h2 and last_h2 != emitted_h2:
            chunks.append(f"## {last_h2}\n")
            emitted_h2 = last_h2
        inputs_at = body.find("**Inputs:**")
        method_at = body.find("**Method:**")
        if inputs_at >= 0:
            rest = body[inputs_at : method_at if method_at > inputs_at else None].strip()
        else:
            rest = ""
        call_bits = call_hints(by_name[name]["inputs"])
        hint = (". " + " ".join(call_bits) + ".") if call_bits else "."
        formals = ", ".join(item["name"] for item in by_name[name]["inputs"])
        chunks.append(
            f"### {name}\n\n"
            f"**In plain words:** {words}\n\n"
            f"**Call:** `{name}({formals})`{hint} "
            f"`{name}_f32` takes the same arguments and calculates in binary32.\n\n"
            f"{rest}\n"
        )
    missing = sorted(wrapped - set(plain))
    if missing:
        die("header functions with no plain words: " + ", ".join(missing))
    return "\n".join(chunks).rstrip() + "\n", plain, absent


def public_names() -> set[str]:
    """Return the public names of the Rust crate."""
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    blocks = re.findall(r"pub use [\w:]+::(\{[^}]*\}|\w+);", lib)
    names = {n for block in blocks for n in re.findall(r"\w+", block) if n.islower()}
    modules = [*re.findall(r"pub mod (\w+);", lib), "estimate", "float"]
    for module in modules:
        source = (ROOT / "src" / f"{module}.rs").read_text(encoding="utf-8")
        names.update(re.findall(r"(?m)^\s*pub fn (\w+)", source))
        if module == "float":
            names.update(re.findall(r"(?m)^    fn (\w+).*;", source))
    return names


def emit_readme(functions: list[dict], sections: str, plain: dict[str, str]) -> str:
    """Return the text of r/README.md."""
    spec = importlib.util.spec_from_file_location("check_pages", ROOT / "tools" / "check_pages.py")
    if spec is None or spec.loader is None:
        die("cannot load tools/check_pages.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    documented = {fn["name"] for fn in functions}
    documented.add("zuber_large_plate_constant")
    absent = sorted(public_names() - documented)
    # A public name with no canonical paragraph still has to be named.
    for name in absent:
        if name not in plain and name not in documented:
            continue
    banned = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
              "route O", "route X", "not yet published", "names no overlap"]
    page = (f"""# ricemath.htconv

{module.LANGS}

This library helps you estimate how well heat moves between a surface and a fluid.
A fluid is a gas or a liquid, such as air or water.
Heat moves by convection when the fluid flows past the surface.
Engineers use these estimates to choose the size of pipes, heaters, and coolers.
You supply numbers that describe the flow, the fluid, and the shape.
The library returns a value and warns you when an input is outside the range of its formula.

Use this package from R. All inputs and results are dimensionless: they have no unit, """
f"""unless a function says otherwise.
Each function also has an `_f32` form. That form rounds the inputs and the result to """
f"""binary32, a number type with about 7 decimal digits.

## Install

The package is in this repository. It is not on CRAN.
You need R and a C toolchain. Build the C library first, then install the package from """
f"""the repository root.

```sh
cargo build --release -p ricemath-ht-conv-capi
export RICEMATH_HT_CONV_ROOT="$PWD"
R CMD INSTALL r
```

In R:

```r
library(ricemath.htconv)
```

The source folder is [r](https://github.com/ricemath/ricemath-ht-conv/tree/main/r).

## Quick start

This program gets a friction factor and a Nusselt number for air in a smooth tube.

```r
library(ricemath.htconv)

fd <- petukhov_friction_factor(1e4)
nu <- gnielinski_nusselt(1e4, 0.7, fd$value)
low <- colburn_nusselt(1e3, 0.7)
cat(sprintf("fd = %.6f\\n", fd$value))
cat(sprintf("Nu = %.4f, out_of_range = %s\\n", nu$value, """
f"""ifelse(is.null(nu$out_of_range), "NULL", nu$out_of_range)))
cat(sprintf("Nu = %.4f, out_of_range = %s\\n", low$value, """
f"""ifelse(is.null(low$out_of_range), "NULL", low$out_of_range)))
```

Output:

```text
fd = 0.031480
Nu = 29.8174, out_of_range = NULL
Nu = 5.1297, out_of_range = re
```

## How to read an error

A bad input does not stop the R process. The call stops, and R returns a condition you can catch.
The message names the status code, the input that failed, and the reason.

- **status:** the C status. The low 8 bits are the kind. A known input position is `kind """
f"""+ 256 * (position + 1)`.
- **name:** the input that failed, such as `re`.
- **reason:** the sentence that says what is wrong.
- **kind:** `invalid_input` (class `htconv_invalid_input`) when an input is outside the """
f"""formula domain. `no_value` (class `htconv_no_value`) when the formula has no """
f"""positive finite value. `out_of_range` is reserved. """
f"""An input outside the validity range is not an error: """
f"""`out_of_range` on the result names that input.

```r
library(ricemath.htconv)

err <- tryCatch(colburn_nusselt(-1, 0.7), error = function(e) e)
cat(conditionMessage(err), "\\n", sep = "")
cat(sprintf("class = %s, status = %d, name = %s\\n", class(err)[1], err$status, err$name))
ok <- colburn_nusselt(1e4, 0.7)
cat(sprintf("later value = %.4f\\n", ok$value))
```

Output:

```text
Invalid input: status 257, name re. must be finite and greater than 0
class = htconv_invalid_input, status = 257, name = re
later value = 32.3664
```

The last line shows that a later call still runs.

## Functions

Each function returns an `htconv_estimate`: a number and a range flag.
A range flag names the first input outside the range for which the formula is intended.
`NULL` means every input is inside that range.
The flag names are `re`, `pr`, `ra`, `re_c`, `viscosity_ratio`, `h_over_l`, """
f"""`st_over_sl`, `pe`, `gz`, and `other`.

### zuber_large_plate_constant

**In plain words:** {plain["zuber_large_plate_constant"]}

**Call:** `zuber_large_plate_constant()`. Takes no arguments and returns a single
double-precision number from the C library: the large flat plate Zuber constant.
Give this result as the constant of `zuber_critical_heat_flux`.

{sections}
Not in this language: {", ".join(absent)}

## Release notes

- **0.1.1:** the R package `ricemath.htconv` calls the C library from R.
- **0.1.0:** first release of the Rust core, which this package calls.

{module.FOOTER}
""")
    lower = page.lower()
    hits = [word for word in banned if word.lower() in lower]
    if hits:
        die("banned words in README: " + ", ".join(hits))
    # The page check compares collapsed plain words. Confirm each one is present.
    for name, words in plain.items():
        if name not in documented:
            continue
        if words and words not in page:
            die(f"plain words missing for {name}")
    return page


def emit_tests() -> str:
    """Return the text of the R replay test."""
    return (r"""# Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

repo_root <- function() {
  env <- Sys.getenv("RICEMATH_HT_CONV_ROOT", "")
  if (nzchar(env) && dir.exists(file.path(env, "tests", "fixtures"))) {
    return(normalizePath(env, mustWork = TRUE))
  }
  for (up in 2:6) {
    cand <- normalizePath(file.path(getwd(), paste(rep("..", up), collapse = """
r""".Platform$file.sep)), mustWork = FALSE)
    if (dir.exists(file.path(cand, "tests", "fixtures"))) return(cand)
  }
  stop("Set RICEMATH_HT_CONV_ROOT to the repository root.", call. = FALSE)
}

read_table <- function(path) {
  lines <- readLines(path, warn = FALSE, encoding = "UTF-8")
  comment_header <- NULL
  for (line in lines) {
    if (!startsWith(line, "#")) next
    body <- sub("^columns:\\s*", "", sub(";.*$", "", sub("^#+\\s*", "", line)))
    parts <- strsplit(trimws(body), "[[:space:]]+")[[1]]
    if (length(parts) >= 4L && parts[[1]] == "function" && ("o" %in% parts || "error" %in% parts)) {
      comment_header <- parts
      break
    }
  }
  data_lines <- lines[!startsWith(lines, "#") & nzchar(trimws(lines))]
  rows <- strsplit(data_lines, "\t", fixed = TRUE)
  header <- NULL
  if (length(rows) && length(rows[[1]]) > 1L && rows[[1]][[1]] == "function") {
    header <- rows[[1]]
    rows <- rows[-1]
  } else if (!is.null(comment_header)) {
    header <- comment_header
  }
  list(header = header, rows = rows)
}

field_of <- function(values, name) {
  raw <- values[[name]]
  if (is.null(raw)) NA_character_ else trimws(raw)
}

row_values <- function(header, fields) {
  if (length(fields) < length(header)) {
    fields <- c(fields, rep("", length(header) - length(fields)))
  }
  stats::setNames(as.list(fields[seq_along(header)]), header)
}

build_args <- function(name, values) {
  spec <- get(".htconv_signature", envir = asNamespace("ricemath.htconv"))[[name]]
  if (is.null(spec)) stop(sprintf("no signature for %s", name), call. = FALSE)
  numeric_i <- 0L
  args <- vector("list", length(spec$names))
  names(args) <- spec$names
  for (i in seq_along(spec$names)) {
    arg <- spec$names[[i]]
    kind <- spec$kinds[[i]]
    if (kind == "heat_flow") {
      args[[i]] <- field_of(values, "variant")
    } else if (kind == "layout") {
      variant <- field_of(values, "variant")
      if (is.na(variant) || !nzchar(variant) || variant == "-") variant <- """
r"""field_of(values, "layout")
      args[[i]] <- sub("/.*$", "", variant)
    } else if (kind == "rows") {
      variant <- field_of(values, "variant")
      if (!is.na(variant) && grepl("/", variant)) {
        args[[i]] <- as.numeric(sub("^.*/", "", variant))
      } else {
        raw <- field_of(values, "rows")
        if (is.na(raw) || raw == "-") raw <- field_of(values, "a2")
        args[[i]] <- as.numeric(raw)
      }
    } else if (kind == "assisting") {
      args[[i]] <- field_of(values, "variant")
    } else {
      raw <- if (arg %in% names(values)) field_of(values, arg) else NA_character_
      if (is.na(raw) || !nzchar(raw) || raw == "-") {
        numeric_i <- numeric_i + 1L
        raw <- field_of(values, paste0("a", numeric_i))
      }
      if (is.na(raw) || !nzchar(raw) || raw == "-") {
        stop(sprintf("missing %s for %s", arg, name), call. = FALSE)
      }
      args[[i]] <- as.numeric(raw)
    }
  }
  args
}

classify_row <- function(values) {
  invalid <- field_of(values, "invalid_name")
  if (!is.na(invalid) && nzchar(invalid) && invalid != "-") {
    return(list(kind = "invalid", name = invalid))
  }
  err <- field_of(values, "error")
  if (is.na(err) || !nzchar(err) || err == "-") return(list(kind = "value", name = NA_character_))
  folded <- gsub("_", "", tolower(err), fixed = TRUE)
  if (folded == "novalue") return(list(kind = "novalue", name = NA_character_))
  if (startsWith(folded, "invalidinput:")) {
    return(list(kind = "invalid", name = sub("^[^:]*:", "", err)))
  }
  if (folded == "invalidinput") return(list(kind = "invalid", name = NA_character_))
  if (grepl("^[A-Za-z_][A-Za-z0-9_]*$", err)) return(list(kind = "invalid", name = err))
  stop(sprintf("unknown error mark %s", err), call. = FALSE)
}

limit_of <- function(values, f32) {
  o <- as.numeric(field_of(values, "o"))
  k_raw <- field_of(values, "k")
  bound <- field_of(values, "bound")
  eps <- if (f32) 2^-23 else 2^-52
  if (!is.na(k_raw) && nzchar(k_raw) && k_raw != "-") {
    scale_raw <- field_of(values, "scale")
    scale <- if (!is.na(scale_raw) && nzchar(scale_raw) && scale_raw != "-") """
r"""as.numeric(scale_raw) else abs(o)
    as.numeric(k_raw) * eps * scale
  } else if (!is.na(bound) && nzchar(bound) && bound != "-") {
    as.numeric(bound)
  } else {
    16 * eps * abs(o)
  }
}

range_ok <- function(got, want) {
  known <- c("re", "pr", "ra", "re_c", "viscosity_ratio", "h_over_l", "st_over_sl", "pe", "gz")
  if (is.na(want) || !nzchar(want) || want %in% c("-", "in")) return(is.null(got))
  if (identical(got, want)) return(TRUE)
  identical(got, "other") && !(want %in% known)
}

replay_file <- function(path, f32, box) {
  table <- read_table(path)
  if (is.null(table$header)) stop(sprintf("no columns in %s", path), call. = FALSE)
  ns <- asNamespace("ricemath.htconv")
  for (i in seq_along(table$rows)) {
    fields <- table$rows[[i]]
    if (!length(fields) || !nzchar(fields[[1]]) || fields[[1]] == "function") next
    values <- row_values(table$header, fields)
    name <- values[["function"]]
    if (is.null(name) || !nzchar(name)) name <- fields[[1]]
    where <- sprintf("%s:%d %s", path, i, name)
    result <- tryCatch({
      args <- build_args(name, values)
      fn_name <- if (f32) paste0(name, "_f32") else name
      fn <- get(fn_name, envir = ns, mode = "function")
      do.call(fn, args)
    }, error = function(e) e)
    mark <- classify_row(values)
    box$n <- box$n + 1L
    bad <- NULL
    if (mark$kind == "value" && inherits(result, "htconv_no_value") &&
        identical(as.numeric(field_of(values, "o")), 0)) {
      # An oracle value of 0 is outside the Estimate contract (value > 0): NoValue is the answer.
      bad <- NULL
    } else if (mark$kind == "value") {
      if (!inherits(result, "htconv_estimate")) {
        bad <- sprintf("%s expected a value, got %s", where, if (inherits(result, """
r""""condition")) conditionMessage(result) else "non-estimate")
      } else {
        limit <- limit_of(values, f32)
        gap <- abs(result$value - as.numeric(field_of(values, "o")))
        if (!is.finite(gap) || gap > limit) bad <- sprintf("%s value gap %g > %g", """
r"""where, gap, limit)
        else if (!range_ok(result$out_of_range, field_of(values, "range"))) {
          bad <- sprintf("%s range %s != %s", where, deparse(result$out_of_range), """
r"""field_of(values, "range"))
        }
      }
    } else if (!inherits(result, "htconv_error")) {
      bad <- sprintf("%s expected an error (%s)", where, mark$kind)
    } else if (mark$kind == "invalid" && (!inherits(result, "htconv_invalid_input") || """
r"""(!is.na(mark$name) && !identical(result$name, mark$name)))) {
      bad <- sprintf("%s invalid name %s != %s", where, result$name, mark$name)
    } else if (mark$kind == "novalue" && !inherits(result, "htconv_no_value")) {
      bad <- sprintf("%s expected no_value, got %s", where, class(result)[1])
    }
    if (!is.null(bad)) {
      box$failures <- c(box$failures, bad)
      if (length(box$failures) >= 12L) return(invisible(FALSE))
    }
  }
  invisible(TRUE)
}
""")


def crate_version() -> str:
    """Return the version of the root Cargo.toml."""
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    found = re.search(r'^version\s*=\s*"([^"]+)"', text, re.MULTILINE)
    if found is None:
        die("no version in Cargo.toml")
    return found[1]


def write(path: Path, text: str) -> None:
    """Write one file and report it."""
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")
    print(f"wrote {path.relative_to(ROOT)}")


def patch_pages() -> None:
    """Add the R page to the language lists of the Markdown pages."""
    spec = importlib.util.spec_from_file_location("check_pages", ROOT / "tools" / "check_pages.py")
    if spec is None or spec.loader is None:
        die("cannot load tools/check_pages.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    langs = module.LANGS
    for path in ROOT.rglob("*.md"):
        if "target" in path.parts or "worker-notes" in path.parts:
            continue
        text = path.read_text(encoding="utf-8")
        if "**Languages:** " not in text:
            continue
        lines = text.splitlines()
        changed = False
        for i, line in enumerate(lines):
            if line.startswith("**Languages:** ") and line != langs:
                lines[i] = langs
                changed = True
        new = "\n".join(lines) + ("\n" if text.endswith("\n") else "")
        if changed:
            path.write_text(new, encoding="utf-8")
            print(f"languages {path.relative_to(ROOT)}")
    under = ROOT / "docs" / "pages" / "under-construction.md"
    body = under.read_text(encoding="utf-8")
    old = (
        '<a id="r"></a>\n\n## R\n\n'
        "**Under construction.** R users will get a package to estimate heat transfer from R code. "
        "Until then, use the [Python page](../../python/README.md) "
        "or the [C page](../c-api.md).\n\n"
    )
    if old in body:
        under.write_text(body.replace(old, "", 1), encoding="utf-8")
        print("removed R section from under-construction.md")


def patch_gate() -> None:
    """Add the R checks to tools/gate.sh."""
    path = ROOT / "tools" / "gate.sh"
    text = path.read_text(encoding="utf-8")
    old_path = (
        'export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.cargo/bin:$HOME/.local/bin:$PATH'
        ':$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin"'
    )
    new_path = (
        'export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.cargo/bin:$HOME/.local/bin'
        ':$HOME/.local/rlang/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin"'
        "'"
    )
    if old_path in text:
        text = text.replace(old_path, new_path, 1)
    elif "$HOME/.local/rlang/bin" not in text:
        die("PATH line not found")
    old_tools = ("""for tool in c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt """
"""goimports golangci-lint \\
  mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy \\
  prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do""")
    new_tools = ("""for tool in c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt """
"""goimports golangci-lint \\
  mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy \\
  prove python3 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do""")
    if old_tools in text:
        text = text.replace(old_tools, new_tools, 1)
    elif " R Rscript " not in text and "\n  prove python3 R Rscript " not in text:
        die("tool list not found")
    testthat = (
        "Rscript -e 'if (!requireNamespace(\"testthat\", quietly = TRUE)) quit(status = 1)' "
        '>/dev/null 2>&1 || fail "required R package testthat is missing"\n'
    )
    anchor = (
        "python3 -c 'import pytest' >/dev/null 2>&1 "
        '|| fail "required Python module pytest is missing"\n'
    )
    if "required R package testthat" not in text:
        if anchor not in text:
            die("pytest check not found")
        text = text.replace(anchor, anchor + testthat, 1)
    step = ("""step "R: ricemath.htconv calls the C library (.Call)"
export RICEMATH_HT_CONV_ROOT="$PWD"
cargo build --offline --locked $J --release -p ricemath-ht-conv-capi
mkdir -p target/r-lib
R CMD INSTALL -l target/r-lib --no-multiarch --preclean r
Rscript -e 'lib <- c("target/r-lib", .libPaths()); .libPaths(lib); """
"""testthat::test_dir("r/tests/testthat", package = "ricemath.htconv", """
"""load_package = "installed", stop_on_failure = TRUE)'

""")
    marker = "printf '\\nGATE GREEN\\n'\n"
    if 'step "R: ricemath.htconv' not in text:
        if marker not in text:
            die("GATE GREEN marker not found")
        text = text.replace(marker, step + marker, 1)
    path.write_text(text, encoding="utf-8")
    print("patched tools/gate.sh")


def patch_check_pages() -> None:
    """Add the R page to tools/check_pages.py."""
    path = ROOT / "tools" / "check_pages.py"
    text = path.read_text(encoding="utf-8")
    old = '("R (under construction)", "docs/pages/under-construction.md#r")'
    new = '("R", "r/README.md")'
    if old in text:
        text = text.replace(old, new, 1)
    elif new not in text:
        die("R languages entry not found")
    old_pages = """pages = [root / p for p in ("README.md", "python/README.md", "wasm/js/README.md",
                               "go/README.md")]"""
    new_pages = """pages = [root / p for p in ("README.md", "python/README.md", "wasm/js/README.md",
                               "go/README.md", "r/README.md")]"""
    if old_pages in text:
        text = text.replace(old_pages, new_pages, 1)
    elif '"r/README.md"' not in text:
        die("pages list not found")
    path.write_text(text, encoding="utf-8")
    print("patched tools/check_pages.py")


def patch_agents() -> None:
    """Add the R section to AGENTS.md."""
    path = ROOT / "AGENTS.md"
    text = path.read_text(encoding="utf-8")
    block = (
        "\n13. The R package `r/` (`ricemath.htconv`) calls the C library through `.Call`. "
        "R rows edit only `r/` (this row also `tools/gate.sh`, `tools/check_pages.py`, `AGENTS.md` "
        "and the Languages line of the user pages). Set `RICEMATH_HT_CONV_ROOT` to the repository "
        "root before `R CMD INSTALL r`. `Rscript`, `R` and the R package testthat are required. "
        "Write no GPL code. Later R rows do not edit the gate.\n"
    )
    if "The R package `r/`" not in text:
        needle = "\n## 7. Where things are\n"
        if needle not in text:
            die("AGENTS section 7 not found")
        text = text.replace(needle, block + needle, 1)
        path.write_text(text, encoding="utf-8")
        print("patched AGENTS.md")


def write_scalar() -> None:
    """Refresh the infallible scalar binding without regenerating estimate wrappers."""
    path = PKG / "src" / "htconv.c"
    text = path.read_text(encoding="utf-8")
    if "SEXP ricemath_htconv_zuber_large_plate_constant(void)" not in text:
        text = text.replace("SEXP ricemath_htconv_version(void)",
            "SEXP ricemath_htconv_zuber_large_plate_constant(void) {\n"
            "    return Rf_ScalarReal(rm_htconv_zuber_large_plate_constant());\n}\n\n"
            "SEXP ricemath_htconv_version(void)", 1)
        text = text.replace('    {"ricemath_htconv_version",',
            '    {"ricemath_htconv_zuber_large_plate_constant", '
            '(DL_FUNC) &ricemath_htconv_zuber_large_plate_constant, 0},\n'
            '    {"ricemath_htconv_version",', 1)
        write(path, text)
    path = PKG / "R" / "htconv.R"
    text = path.read_text(encoding="utf-8")
    if "zuber_large_plate_constant <- function()" not in text:
        text += ('\nzuber_large_plate_constant <- function() {\n'
                 '  .Call("ricemath_htconv_zuber_large_plate_constant", PACKAGE = "ricemath.htconv")\n}\n')
        write(path, text)
    path = PKG / "README.md"
    text = path.read_text(encoding="utf-8")
    text = text.replace(", value, zuber_large_plate_constant\n", ", value\n")
    text = text.replace("**Example:** `zuber_large_plate_constant()` with `` gives about 0.1309.",
        "**Call:** `zuber_large_plate_constant()` takes no arguments and returns one double-precision number from the C library. Give it to `zuber_critical_heat_flux` as its constant.")
    write(path, text)
    write(PKG / "man" / "zuber_large_plate_constant.Rd", r"""\name{zuber_large_plate_constant}
\alias{zuber_large_plate_constant}
\title{Large flat plate Zuber constant}
\description{Returns the large flat plate constant from the C library for use with Zuber critical heat flux.}
\usage{zuber_large_plate_constant()}
\value{One double-precision number.}
""")


def main() -> None:
    """Write the R package and patch the files that name it."""
    functions = parse_header()
    print(f"{len(functions)} header functions")
    patch_check_pages()
    sections, plain, absent_headings = function_sections(functions)
    write(PKG / "src" / "htconv.c", emit_c(functions))
    write(PKG / "R" / "htconv.R", emit_r(functions))
    write(PKG / "src" / "Makevars", """# RICEMATH_HT_CONV_ROOT is the repository root. R """
"""CMD INSTALL copies this
# package, so a relative path would miss the C library.
ifndef RICEMATH_HT_CONV_ROOT
$(error RICEMATH_HT_CONV_ROOT must be the repository root)
endif
PKG_CPPFLAGS = -I$(RICEMATH_HT_CONV_ROOT)/capi/include
PKG_CFLAGS = -std=c99 -Wall -Wextra
PKG_LIBS = $(RICEMATH_HT_CONV_ROOT)/target/release/libricemath_ht_conv_capi.a -ldl -lpthread -lm
""")
    write(PKG / "DESCRIPTION", """Package: ricemath.htconv
Type: Package
Title: Convection Correlations for Heat Transfer
Version: """
        + crate_version()
        + """
Date: 2026-12-16
Authors@R: person("Kevin J.", "Rice", email = "ricemath@justanyone.com", role = c("aut", """
""""cre", "cph"))
Description: Estimates how well heat moves between a surface and a fluid.
    Each function calls the C library and returns a value with a range flag.
    An input the library rejects raises a condition and does not stop the process.
License: MIT + file LICENSE
Encoding: UTF-8
Depends: R (>= 3.6.0)
NeedsCompilation: yes
Suggests: testthat (>= 3.0.0)
Config/testthat/edition: 3
""")
    write(PKG / "NAMESPACE", """useDynLib(ricemath.htconv, .registration = TRUE)
exportPattern("^[^.]")
S3method(format, htconv_estimate)
S3method(print, htconv_estimate)
""")
    license_text = (
        (ROOT / "LICENSE-MIT").read_text(encoding="utf-8").rstrip()
        + "\n\nThis package is also licensed under the Apache Licence 2.0. "
        "See LICENSE-APACHE in the repository root.\n"
    )
    write(PKG / "LICENSE", license_text)
    write(PKG / ".Rbuildignore", "tools\n^\\.Rbuildignore$\n")
    write(PKG / "tests" / "testthat.R", """library(testthat)
library(ricemath.htconv)
test_check("ricemath.htconv")
""")
    write(PKG / "tests" / "testthat" / "helper-replay.R", emit_tests())
    write(PKG / "tests" / "testthat" / "test-errors.R", r"""test_that("a rejected input """
r"""returns an error and a later call still runs", {
  err <- tryCatch(colburn_nusselt(-1, 0.7), error = function(e) e)
  expect_s3_class(err, "htconv_invalid_input")
  expect_s3_class(err, "htconv_error")
  expect_identical(err$name, "re")
  expect_identical(bitwAnd(err$status, 255L), 1L)
  expect_false(inherits(err, "try-error"))
  later <- colburn_nusselt(1e4, 0.7)
  expect_s3_class(later, "htconv_estimate")
  expect_true(is.finite(later$value))
  expect_gt(later$value, 0)

  none <- tryCatch(gnielinski_nusselt(1000, 0.7, 0.03), error = function(e) e)
  expect_s3_class(none, "htconv_no_value")

  bad_flow <- tryCatch(dittus_boelter_nusselt(1e4, 0.7, 2L), error = function(e) e)
  expect_s3_class(bad_flow, "htconv_invalid_input")
  expect_identical(bad_flow$name, "heat_flow")

  expect_true(nzchar(htconv_version()))
  expect_identical(error_kind(257L), 1L)
  expect_identical(error_kind_name(1L), "invalid_input")
})

test_that("the user page example matches a live call", {
  fd <- petukhov_friction_factor(1e4)
  nu <- gnielinski_nusselt(1e4, 0.7, fd$value)
  low <- colburn_nusselt(1e3, 0.7)
  err <- tryCatch(colburn_nusselt(-1, 0.7), error = function(e) e)
  ok <- colburn_nusselt(1e4, 0.7)
  lines <- c(
    sprintf("fd = %.6f", fd$value),
    sprintf("Nu = %.4f, out_of_range = %s", nu$value, if (is.null(nu$out_of_range)) """
r""""NULL" else nu$out_of_range),
    sprintf("Nu = %.4f, out_of_range = %s", low$value, if (is.null(low$out_of_range)) """
r""""NULL" else low$out_of_range),
    conditionMessage(err),
    sprintf("class = %s, status = %d, name = %s", class(err)[1], err$status, err$name),
    sprintf("later value = %.4f", ok$value)
  )
  page <- readLines(file.path(repo_root(), "r", "README.md"), warn = FALSE)
  for (line in lines) expect_true(any(page == line), info = line)
})
""")
    write(PKG / "tests" / "testthat" / "test-replay.R", r"""test_that("every header """
r"""function is exported", {
  sig <- get(".htconv_signature", envir = asNamespace("ricemath.htconv"))
  ns <- asNamespace("ricemath.htconv")
  expect_gte(length(sig), 50)
  for (name in names(sig)) {
    expect_true(exists(name, envir = ns, mode = "function", inherits = FALSE), info = name)
    expect_true(exists(paste0(name, "_f32"), envir = ns, mode = "function", inherits = """
r"""FALSE), info = name)
  }
})

test_that("each header function agrees with the repository cases", {
  root <- repo_root()
  files <- c(
    file.path(root, "tests", "fixtures", "values.tsv"),
    file.path(root, "tests", "fixtures", "values_f32.tsv"),
    setdiff(
      list.files(file.path(root, "tests", "data"), pattern = "\\.tsv$", full.names = TRUE),
      file.path(root, "tests", "data", "uncertain_reference.tsv")
    )
  )
  box <- new.env(parent = emptyenv())
  box$failures <- character()
  box$n <- 0L
  for (path in files) {
    f32 <- grepl("_f32\\.tsv$", path)
    replay_file(path, f32, box)
    if (length(box$failures) >= 12L) break
  }
  expect_gt(box$n, 8000)
  if (length(box$failures)) {
    stop(paste(box$failures, collapse = "\n"), call. = FALSE)
  }
  expect_identical(box$failures, character())
})
""")
    write(PKG / "man" / "ricemath.htconv-package.Rd", r"""\name{ricemath.htconv-package}
\alias{ricemath.htconv-package}
\alias{ricemath.htconv}
\alias{htconv_estimate}
\alias{format.htconv_estimate}
\alias{print.htconv_estimate}
\alias{htconv_version}
\alias{error_kind}
\alias{error_kind_name}
\title{Convection correlations}
\description{
Estimates how well heat moves between a surface and a fluid.
Each function calls the C library.
}
\usage{
htconv_version()
error_kind(status)
error_kind_name(status)
}
\arguments{
\item{status}{A C status code.}
}
\value{
A correlation returns an object of class \code{htconv_estimate}.
\code{value} is the number. \code{out_of_range} is NULL or the name of the first input """
r"""outside the validity range.
\code{htconv_version} returns the core version.
\code{error_kind} returns the low 8 bits of a status.
\code{error_kind_name} returns the name of that kind.
}
\details{
An input the C library rejects raises a condition of class \code{htconv_error}.
The R process keeps running, and a later call can succeed.
The source folder is \url{https://github.com/ricemath/ricemath-ht-conv/tree/main/r}.
}
"""
    )
    write(PKG / "man" / "zuber_large_plate_constant.Rd", r"""\name{zuber_large_plate_constant}
\alias{zuber_large_plate_constant}
\title{Large flat plate Zuber constant}
\description{Returns the large flat plate constant from the C library for use with Zuber critical heat flux.}
\usage{zuber_large_plate_constant()}
\value{One double-precision number.}
""")
    for fn in functions:
        write(PKG / "man" / f"{fn['name']}.Rd", emit_rd(fn, plain[fn["name"]]))
    write(PKG / "README.md", emit_readme(functions, sections, plain))
    patch_pages()
    patch_gate()
    patch_agents()
    print("absent headings not wrapped:", ", ".join(absent_headings))


if __name__ == "__main__":
    import sys

    if sys.argv[1:] == ["--write-scalar"]:
        write_scalar()
    else:
        main()

"""Write the Fortran binding and its test dispatcher from the C header. Standard library only.

Run `python3 -I fortran/tools/gen_binding.py` to write the files, or add `--check` to compare.
"""
import itertools
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
HEADER = ROOT / "capi/include/ricemath_htconv.h"
UHEADER = ROOT / "capi/include/ricemath_ht_conv_uncertain_calls.h"
HAND = {"error_kind", "error_kind_name", "version"}
KIND = {"double": "real(c_double)", "float": "real(c_float)",
        "int32_t": "integer(c_int32_t)", "uint32_t": "integer(c_int32_t)"}


def grouped(args: list) -> list:
    """Group neighbouring arguments of one C type; short lists keep one line for each."""
    if len(args) < 9:
        return [(a[0], [a]) for a in args]
    return [(k, list(g)) for k, g in itertools.groupby(args, key=lambda a: a[0])]


CONSTS = [("HTCONV_OK", 0), ("HTCONV_INVALID_INPUT", 1), ("HTCONV_NO_VALUE", 2),
          ("HTCONV_OUT_OF_RANGE", 3), ("HTCONV_NULL_POINTER", 4), ("HTCONV_PANIC", 5),
          ("HTCONV_UNKNOWN_ERROR", 6), ("HTCONV_HEAT_FLOW_TO_FLUID", 0),
          ("HTCONV_HEAT_FLOW_FROM_FLUID", 1), ("HTCONV_TUBE_LAYOUT_ALIGNED", 0),
          ("HTCONV_TUBE_LAYOUT_STAGGERED", 1)]

FIXED_TYPES = """
  !> Result of an estimate: the value and a flag (0 inside the validity range, else the
  !> range code of the first input outside it).
  type, bind(C) :: htconv_estimate
    real(c_double) :: value = 0.0_c_double
    integer(c_int32_t) :: out_of_range = 0_c_int32_t
  end type htconv_estimate
  type, bind(C) :: htconv_estimate_f32
    real(c_float) :: value = 0.0_c_float
    integer(c_int32_t) :: out_of_range = 0_c_int32_t
  end type htconv_estimate_f32
  !> A measured number: a value and its standard deviation (0 for an exact input).
  type, bind(C) :: htconv_measured
    real(c_double) :: value = 0.0_c_double
    real(c_double) :: std_dev = 0.0_c_double
  end type htconv_measured
  type, bind(C) :: htconv_measured_f32
    real(c_float) :: value = 0.0_c_float
    real(c_float) :: std_dev = 0.0_c_float
  end type htconv_measured_f32
  !> Result of a measured call: value, standard deviation, the gradient (one entry for each
  !> measured input, in the plain order) and the note (0: nothing to report; else
  !> kind + 256 * (k + 1), kind 1 near_limit, kind 2 unavailable, k the zero-based input).
  !> Use htconv_note_text(note) for the text.
  type :: htconv_uncertain_result
    real(c_double) :: value = 0.0_c_double
    real(c_double) :: std_dev = 0.0_c_double
    integer(c_int32_t) :: note = 0_c_int32_t
    real(c_double), allocatable :: gradient(:)
  end type htconv_uncertain_result
  type :: htconv_uncertain_result_f32
    real(c_float) :: value = 0.0_c_float
    real(c_float) :: std_dev = 0.0_c_float
    integer(c_int32_t) :: note = 0_c_int32_t
    real(c_float), allocatable :: gradient(:)
  end type htconv_uncertain_result_f32
  !> Detail of an error: the code, which members are set, and the name and reason texts.
  type, bind(C) :: htconv_error_detail
    integer(c_int32_t) :: code = 0_c_int32_t
    integer(c_int32_t) :: set = 0_c_int32_t
    integer(c_int64_t) :: expected = 0_c_int64_t
    integer(c_int64_t) :: found = 0_c_int64_t
    integer(c_int64_t) :: index = 0_c_int64_t
    real(c_double) :: expected_value = 0.0_c_double
    real(c_double) :: found_value = 0.0_c_double
    character(kind=c_char) :: field(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type htconv_error_detail

  interface
    function c_error_kind(code) bind(C, name="rm_htconv_error_kind") result(kind)
      import :: c_int32_t
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: kind
    end function c_error_kind
    function c_error_kind_name(code) bind(C, name="rm_htconv_error_kind_name") &
        result(text)
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: code
      type(c_ptr) :: text
    end function c_error_kind_name
    function c_note_text(note) bind(C, name="rm_ht_conv_note_text") result(text)
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: note
      type(c_ptr) :: text
    end function c_note_text
    function c_version() bind(C, name="rm_htconv_version") result(text)
      import :: c_ptr
      type(c_ptr) :: text
    end function c_version
    function c_zuber_large_plate_constant() bind(C, name="rm_htconv_zuber_large_plate_constant") &
        result(value)
      import :: c_double
      real(c_double) :: value
    end function c_zuber_large_plate_constant
    function c_zuber_large_plate_constant_f32() &
        bind(C, name="rm_htconv_zuber_large_plate_constant_f32") result(value)
      import :: c_float
      real(c_float) :: value
    end function c_zuber_large_plate_constant_f32
"""

FIXED_PROCS = """
contains

  !> The error kind of a status code: 1 invalid input, 2 no value, 3 out of range,
  !> 4 null pointer, 5 panic, 6 unknown error.
  function htconv_error_kind(code) result(kind)
    integer(c_int32_t), intent(in) :: code
    integer(c_int32_t) :: kind
    kind = c_error_kind(code)
  end function htconv_error_kind

  !> The name of the error kind of a status code.
  function htconv_error_kind_name(code) result(text)
    integer(c_int32_t), intent(in) :: code
    character(len=:), allocatable :: text
    text = from_c(c_error_kind_name(code))
  end function htconv_error_kind_name

  !> The text of a note of a measured result ("" for note 0).
  function htconv_note_text(note) result(text)
    integer(c_int32_t), intent(in) :: note
    character(len=:), allocatable :: text
    text = from_c(c_note_text(note))
  end function htconv_note_text

  !> Fill detail with a status 8 (bad correlation matrix) text.
  subroutine set_bad_corr(detail)
    type(htconv_error_detail), intent(inout) :: detail
    character(len=*), parameter :: reason = "corr must be an n by n matrix"
    integer :: i
    detail%code = 8_c_int32_t
    detail%field = c_null_char
    detail%reason = c_null_char
    detail%field(1:4) = ["c", "o", "r", "r"]
    do i = 1, len(reason)
      detail%reason(i) = reason(i:i)
    end do
  end subroutine set_bad_corr

  !> The Zuber constant of a large flat plate, pi/24 (no input, no error).
  function zuber_large_plate_constant() result(value)
    real(c_double) :: value
    value = c_zuber_large_plate_constant()
  end function zuber_large_plate_constant

  !> The Zuber constant of a large flat plate, single precision.
  function zuber_large_plate_constant_f32() result(value)
    real(c_float) :: value
    value = c_zuber_large_plate_constant_f32()
  end function zuber_large_plate_constant_f32

  !> The version of the C library.
  function htconv_version() result(text)
    character(len=:), allocatable :: text
    text = from_c(c_version())
  end function htconv_version

  !> The name of the input that an error names, or an empty text.
  function htconv_detail_field(detail) result(text)
    type(htconv_error_detail), intent(in) :: detail
    character(len=:), allocatable :: text
    text = from_chars(detail%field)
  end function htconv_detail_field

  !> The reason text of an error, or an empty text.
  function htconv_detail_reason(detail) result(text)
    type(htconv_error_detail), intent(in) :: detail
    character(len=:), allocatable :: text
    text = from_chars(detail%reason)
  end function htconv_detail_reason

  function from_chars(chars) result(text)
    character(kind=c_char), intent(in) :: chars(:)
    character(len=:), allocatable :: text
    integer :: n, i
    n = 0
    do while (n < size(chars))
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: text)
    do i = 1, n
      text(i:i) = chars(i)
    end do
  end function from_chars

  function from_c(ptr) result(text)
    type(c_ptr), intent(in) :: ptr
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)
    integer :: n, i
    if (.not. c_associated(ptr)) then
      text = ''
      return
    end if
    call c_f_pointer(ptr, chars, [256])
    n = 0
    do while (n < 255)
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: text)
    do i = 1, n
      text(i:i) = chars(i)
    end do
  end function from_c
"""


def parse(text: str) -> list[tuple[str, list[tuple[str, str]], str]]:
    """Return (name, [(ctype, argname)], precision) for each estimate function."""
    out = []
    declarations = re.findall(r"(?m)^int32_t rm_htconv_(\w+)\((.*)\);$", text)
    names = {name for name, _params in declarations}
    for name, params in declarations:
        # The forms of this language come with its own task.
        if any(name.endswith(s) and name.removesuffix(s) in names for s in ("_ratio", "_i64")):
            continue
        if name in HAND:
            continue
        pairs = (p.rsplit(" ", 1) for p in params.split(", "))
        args = [(ctype.strip(), arg.lstrip("*")) for ctype, arg in pairs]
        out.append((name, args[:-2], "f32" if name.endswith("_f32") else "f64"))
    return out


def parse_u(text: str) -> dict:
    """Return {name: leading} for each _propagate function (leading: the fixed choice is first)."""
    out = {}
    for m in re.finditer(r"(?m)^int32_t rm_ht_conv_(\w+)_propagate\((.*)\);$", text):
        name, params = m.groups()
        out[name] = params.startswith("int32_t ")
    return out


def uncertain_parts(funcs: list, ufuncs: dict) -> tuple[list, list, list]:
    """Return (C bindings, generic interfaces, measured procedures)."""
    cint, gen, procs = [], [], []
    for name, args, prec in funcs:
        if name not in ufuncs:
            continue
        cpn = f"cp{len(cint) + 1}"
        f32 = prec == "f32"
        k, mt, rt = ("32", "htconv_measured_f32", "htconv_uncertain_result_f32") if f32 else (
            "64", "htconv_measured", "htconv_uncertain_result")
        rk = "c_float" if f32 else "c_double"
        reals = [a for ct, a in args if ct in ("double", "float")]
        fixed = [a for ct, a in args if ct not in ("double", "float")]
        iface = "prop" + k + ("_lead" if fixed and ufuncs[name] else "_tail" if fixed else "")
        sp = name + "_measured"
        cint.append(f'  procedure({iface}), bind(C, name="rm_ht_conv_{name}_propagate") :: {cpn}')
        one = f"  interface {name}; module procedure {name}, {sp}; end interface"
        if len(one) > 120:
            one = f"  interface {name}; module procedure {name}, &\n      {sp}; end interface"
        gen.append(one)
        plist = [a for _, a in args] + ["result", "status", "detail", "corr"]
        procs += ["",
                  f"  !> {name} with measured inputs and an optional n by n correlation matrix.",
                  f"  subroutine {sp}({', '.join(plist)})",
                  f"    type({mt}), intent(in) :: {', '.join(reals)}"]
        if fixed:
            procs.append(f"    integer(c_int32_t), intent(in) :: {', '.join(fixed)}")
        procs += [f"    type({rt}), intent(inout) :: result",
                  "    integer(c_int32_t), intent(out) :: status",
                  "    type(htconv_error_detail), intent(out), optional :: detail",
                  f"    real({rk}), intent(in), optional :: corr(:,:)"]
        which = "f_lead" if iface.endswith("lead") else "f_tail" if iface.endswith("tail") else "f"
        fx = f", fixed={fixed[0]}" if fixed else ""
        procs += [f"    call run{k}({which}={cpn}, v=[{', '.join(a + '%value' for a in reals)}], &",
                  f"        s=[{', '.join(a + '%std_dev' for a in reals)}]{fx}, corr=corr, &",
                  "        result=result, status=status, detail=detail)",
                  f"  end subroutine {sp}"]
    return cint, gen, procs


def helper_block() -> list:
    """Build the abstract interfaces and the run helpers of the measured procedures."""
    out = ["  abstract interface"]
    for k, rk in (("64", "c_double"), ("32", "c_float")):
        for v, pre, post in (("", "", ""), ("_lead", "fixed, ", ""), ("_tail", "", ", fixed")):
            head = (f"    function prop{k}{v}({pre}value, std_dev, corr, ov, os, note,"
                    f" grad{post}, detail) &")
            out += [head,
                    "        bind(C) result(code)",
                    f"      import :: {rk}, c_int32_t, c_ptr, htconv_error_detail",
                    f"      real({rk}), intent(in) :: value(*), std_dev(*)",
                    "      type(c_ptr), value :: corr",
                    f"      real({rk}), intent(out) :: ov, os, grad(*)",
                    "      integer(c_int32_t), intent(out) :: note"]
            if v:
                out.append("      integer(c_int32_t), value :: fixed")
            out += ["      type(htconv_error_detail), intent(inout) :: detail",
                    "      integer(c_int32_t) :: code", f"    end function prop{k}{v}"]
    return [*out, "  end interface"]


def run_procs() -> list:
    """Build the helpers that call a C _propagate function (one for each precision)."""
    out = []
    for k, rk, rt in (("64", "c_double", "htconv_uncertain_result"),
                      ("32", "c_float", "htconv_uncertain_result_f32")):
        out += ["", "  !> Call a C _propagate function (f, f_lead or f_tail) and fill result.",
                (f"  subroutine run{k}(f, f_lead, f_tail, fixed, v, s, corr, result, status,"
                " detail)"),
                f"    procedure(prop{k}), optional :: f",
                f"    procedure(prop{k}_lead), optional :: f_lead",
                f"    procedure(prop{k}_tail), optional :: f_tail",
                "    integer(c_int32_t), intent(in), optional :: fixed",
                f"    real({rk}), intent(in) :: v(:), s(:)",
                f"    real({rk}), intent(in), optional :: corr(:,:)",
                f"    type({rt}), intent(inout) :: result",
                "    integer(c_int32_t), intent(out) :: status",
                "    type(htconv_error_detail), intent(out), optional :: detail",
                f"    real({rk}), target :: c(size(v) * size(v))",
                f"    real({rk}) :: g(size(v)), ov, os",
                "    integer(c_int32_t) :: note",
                "    type(c_ptr) :: cp",
                "    type(htconv_error_detail) :: local",
                "    cp = c_null_ptr",
                "    if (present(corr)) then",
                "      if (size(corr, 1) /= size(v) .or. size(corr, 2) /= size(v)) then",
                "        call set_bad_corr(local)",
                "        status = 8_c_int32_t",
                "        if (present(detail)) detail = local",
                "        return",
                "      end if",
                "      c = reshape(transpose(corr), [size(c)])",
                "      cp = c_loc(c)",
                "    end if",
                "    if (present(f_lead)) then",
                "      status = f_lead(fixed, v, s, cp, ov, os, note, g, local)",
                "    else if (present(f_tail)) then",
                "      status = f_tail(v, s, cp, ov, os, note, g, fixed, local)",
                "    else",
                "      status = f(v, s, cp, ov, os, note, g, local)",
                "    end if",
                "    if (present(detail)) detail = local",
                "    if (status /= 0_c_int32_t) return",
                "    result%value = ov",
                "    result%std_dev = os",
                "    result%note = note",
                "    result%gradient = g",
                f"  end subroutine run{k}"]
    return out


def module(funcs: list, ufuncs: dict) -> str:
    """Build src/ricemath_htconv.f90."""
    lines = [
        "! Generated by python3 -I fortran/tools/gen_binding.py. Do not edit by hand.",
        "! Fortran binding of the C library of capi/ (header capi/include/ricemath_htconv.h).",
        "module ricemath_htconv",
        "  use, intrinsic :: iso_c_binding",
        "  implicit none",
        "  private",
        "  public :: htconv_estimate, htconv_estimate_f32, htconv_error_detail",
        "  public :: htconv_error_kind, htconv_error_kind_name, htconv_version",
        "  public :: htconv_detail_field, htconv_detail_reason, htconv_note_text",
        "  public :: htconv_measured, htconv_measured_f32",
        "  public :: zuber_large_plate_constant, zuber_large_plate_constant_f32",
        "  public :: htconv_uncertain_result, htconv_uncertain_result_f32",
    ]
    names = [f[0] for f in funcs]
    lines.extend(f"  public :: {name}" for name in names)
    for n, v in CONSTS:
        lines.append(f"  integer(c_int32_t), parameter, public :: {n} = {v}_c_int32_t")
    lines.append(FIXED_TYPES.rstrip("\n"))
    for name, args, prec in funcs:
        est = "htconv_estimate" if prec == "f64" else "htconv_estimate_f32"
        arglist = ", ".join([x for _, x in args] + ["out", "detail"])
        lines.extend((f"    function c_{name}({arglist}) &",
                      f'        bind(C, name="rm_htconv_{name}") result(code)',
                      f"      import :: c_double, c_float, c_int32_t, {est}, htconv_error_detail"))
        lines.extend(f"      {KIND[ct]}, value :: " + ", ".join(x for _, x in grp)
                     for ct, grp in grouped(args))
        lines.extend((f"      type({est}), intent(inout) :: out",
                      "      type(htconv_error_detail), intent(inout) :: detail",
                      "      integer(c_int32_t) :: code",
                      f"    end function c_{name}"))
    cint, gen, uprocs = uncertain_parts(funcs, ufuncs)
    lines += ["  end interface", *helper_block(), *cint, "",
              "  ! Same-name generics: the plain specific and the measured specific.", *gen,
              FIXED_PROCS.rstrip("\n")]
    for name, args, prec in funcs:
        est = "htconv_estimate" if prec == "f64" else "htconv_estimate_f32"
        arglist = ", ".join([x for _, x in args] + ["result", "status", "detail"])
        lines += ["", f"  !> {name}: status 0 is success; else a code (see htconv_error_kind).",
                  "  !> On an error, result is untouched.",
                  f"  subroutine {name}({arglist})"]
        lines.extend(f"    {KIND[ct]}, intent(in) :: " + ", ".join(x for _, x in grp)
                     for ct, grp in grouped(args))
        lines += [f"    type({est}), intent(inout) :: result",
                  "    integer(c_int32_t), intent(out) :: status",
                  "    type(htconv_error_detail), intent(out), optional :: detail",
                  "    type(htconv_error_detail) :: local"]
        carg = ", ".join([x for _, x in args] + ["result", "local"])
        lines += [f"    status = c_{name}({carg})",
                  "    if (present(detail)) detail = local",
                  f"  end subroutine {name}"]
    lines += uprocs + run_procs()
    lines += ["", "end module ricemath_htconv"]
    return "\n".join(lines) + "\n"


def _by_name_cases(base: list) -> list:
    """Build the case branches of call_by_name."""
    out: list[str] = []
    for name, args, _ in base:
        out.append(f"    case ('{name}')")
        for prec in ("f64", "f32"):
            fname = name if prec == "f64" else name + "_f32"
            out.append("      if (.not. single) then" if prec == "f64" else "      else")
            exprs = []
            for k, (ct, an) in enumerate(args, 1):
                if ct in ("double", "float"):
                    kind = "c_double" if prec == "f64" else "c_float"
                    exprs.append(f"real(v({k}), {kind})")
                elif an in ("heat_flow", "layout"):
                    exprs.append(
                        f"merge(0_c_int32_t, 1_c_int32_t,"
                        f" transfer(v({k}), 0_int64) == 0_int64)"
                    )
                elif an == "assisting":
                    exprs.append(f"merge(1_c_int32_t, 0_c_int32_t, v({k}) /= 0.0_c_double)")
                else:
                    exprs.append(f"to_count(v({k}))")
            est = "e64" if prec == "f64" else "e32"
            out.append(f"        call {fname}( &")
            step = 1 if len(exprs) < 9 else 3  # long calls: three arguments to a line
            out.extend(
                "            " + ", ".join(exprs[i:i + step]) + ", &"
                for i in range(0, len(exprs), step)
            )
            out.extend((f"            {est}, status, detail)",
                      f"        value = real({est}%value, c_double)",
                      f"        out_of_range = {est}%out_of_range"))
        out.append("      end if")
    return out


def _measured_cases(base: list, ufuncs: dict) -> list:
    """Build the case branches of call_measured."""
    out: list[str] = []
    for name, args, _ in base:
        if name not in ufuncs:
            continue
        out.append(f"    case ('{name}')")
        for prec in ("f64", "f32"):
            fname = name if prec == "f64" else name + "_f32"
            ex = []
            for k, (ct, _an) in enumerate(args, 1):
                if ct in ("double", "float"):
                    ex.append(f"m({k})" if prec == "f64" else f"m32({k})")
                else:
                    ex.append(f"int(v({k}), c_int32_t)")
            r, c = ("r64", "corr") if prec == "f64" else ("r32", "c32")
            out.extend(
                (
                    "      if (.not. single) then" if prec == "f64" else "      else",
                    f"        call {fname}({', '.join(ex)}, &",
                    f"            {r}, status, detail, {c})",
                )
            )
        out.append("      end if")
    return out


def dispatch(funcs: list, ufuncs: dict) -> str:
    """Build test/replay_dispatch.f90: call any function by name with real values."""
    base = [f for f in funcs if f[2] == "f64"]
    a = [
        "! Generated by python3 -I fortran/tools/gen_binding.py. Do not edit by hand.",
        "! Calls a function of ricemath_htconv by name; each argument is a real(c_double).",
        "module replay_dispatch",
        "  use, intrinsic :: iso_c_binding",
        "  use, intrinsic :: iso_fortran_env, only: int64",
        "  use ricemath_htconv",
        "  implicit none",
        "  private",
        "  public :: function_names, arity, call_by_name, call_measured",
        f"  integer, parameter, public :: n_functions = {len(base)}",
        "contains",
        "  function function_names() result(names)",
        "    character(len=64) :: names(n_functions)",
    ]
    for i, f in enumerate(base):
        a.append(f"    names({i + 1}) = '{f[0]}'")
    a += ["  end function function_names", "  function arity(name) result(n)",
          "    character(len=*), intent(in) :: name", "    integer :: n",
          "    select case (trim(name))"]
    for name, args, _ in base:
        a.append(f"    case ('{name}'); n = {len(args)}")
    a += ["    case default; n = -1", "    end select", "  end function arity",
          ("  !> Call `name` (the f32 form when single is true)."
           " found is false for an unknown name."),
          "  subroutine call_by_name(name, single, v, value, out_of_range, status, detail, found)",
          "    character(len=*), intent(in) :: name",
          "    logical, intent(in) :: single",
          "    real(c_double), intent(in) :: v(:)",
          "    real(c_double), intent(out) :: value",
          "    integer(c_int32_t), intent(out) :: out_of_range, status",
          "    type(htconv_error_detail), intent(out) :: detail",
          "    logical, intent(out) :: found",
          "    type(htconv_estimate) :: e64",
          "    type(htconv_estimate_f32) :: e32",
          "    found = .true.",
          "    value = 0.0_c_double",
          "    out_of_range = 0_c_int32_t",
          "    status = 0_c_int32_t",
          "    select case (trim(name))"]
    a += _by_name_cases(base)
    a += ["    case default", "      found = .false.", "    end select",
          "  end subroutine call_by_name"]
    a += ["  !> Call the measured form of `name` (the f32 form when single is true). v holds all",
          ("  !> arguments in the plain order (a fixed choice as 0 or 1);"
          " sd holds the std_dev of each."),
          ("  subroutine call_measured(name, single, v, sd, corr, value, std_dev, note, grad,"
          " status, &"),
          "      detail, found)",
          "    character(len=*), intent(in) :: name",
          "    logical, intent(in) :: single",
          "    real(c_double), intent(in) :: v(:), sd(:)",
          "    real(c_double), allocatable, intent(in) :: corr(:,:)",
          "    real(c_double), intent(out) :: value, std_dev, grad(:)",
          "    integer(c_int32_t), intent(out) :: note, status",
          "    type(htconv_error_detail), intent(out) :: detail",
          "    logical, intent(out) :: found",
          "    type(htconv_uncertain_result) :: r64",
          "    type(htconv_uncertain_result_f32) :: r32",
          "    type(htconv_measured) :: m(size(v))",
          "    type(htconv_measured_f32) :: m32(size(v))",
          "    real(c_float), allocatable :: c32(:,:)",
          "    integer :: k",
          "    found = .true.",
          "    value = 0.0_c_double",
          "    std_dev = 0.0_c_double",
          "    note = 0_c_int32_t",
          "    grad = 0.0_c_double",
          "    status = 0_c_int32_t",
          "    do k = 1, size(v)",
          "      m(k) = htconv_measured(v(k), sd(k))",
          "      m32(k) = htconv_measured_f32(real(v(k), c_float), real(sd(k), c_float))",
          "    end do",
          "    if (allocated(corr)) c32 = real(corr, c_float)",
          "    select case (trim(name))"]
    a += _measured_cases(base, ufuncs)
    a += ["    case default", "      found = .false.", "      return",
          "    end select",
          "    if (status /= 0_c_int32_t) return",
          "    if (.not. single) then",
          "      value = r64%value",
          "      std_dev = r64%std_dev",
          "      note = r64%note",
          "      grad(1:size(r64%gradient)) = r64%gradient",
          "    else",
          "      value = real(r32%value, c_double)",
          "      std_dev = real(r32%std_dev, c_double)",
          "      note = r32%note",
          "      grad(1:size(r32%gradient)) = real(r32%gradient, c_double)",
          "    end if",
          "  end subroutine call_measured"]
    a += ["  !> A non-negative whole number as a count; else 0.",
          "  function to_count(x) result(n)",
          "    real(c_double), intent(in) :: x",
          "    integer(c_int32_t) :: n",
          "    if (x >= 0.0_c_double .and. x < 2.0e9_c_double) then",
          "      if (x == aint(x)) then",
          "        n = int(x, c_int32_t)",
          "        return",
          "      end if",
          "    end if",
          "    n = 0_c_int32_t",
          "  end function to_count",
          "end module replay_dispatch"]
    return "\n".join(a) + "\n"


def main() -> int:
    """Write the generated files, or with --check compare them."""
    funcs = parse(HEADER.read_text(encoding="utf-8"))
    ufuncs = parse_u(UHEADER.read_text(encoding="utf-8"))
    files = {ROOT / "fortran/src/ricemath_htconv.f90": module(funcs, ufuncs),
             ROOT / "fortran/test/replay_dispatch.f90": dispatch(funcs, ufuncs)}
    bad = 0
    for path, text in files.items():
        if "--check" in sys.argv:
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                print(f"{path.relative_to(ROOT)}: not equal to the generator output")
                bad = 1
        else:
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main())

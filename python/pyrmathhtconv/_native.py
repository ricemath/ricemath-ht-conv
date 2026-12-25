"""Copyright (c) 2026 Kevin J. Rice. ctypes ABI declarations and library discovery."""

import ctypes as ct
import importlib.util
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The explicit or repository library cannot be loaded."""


NativeEstimate, NativeEstimateF32 = (
    type(name, (ct.Structure,), {"_fields_": [("value", real), ("out_of_range", ct.c_int32)]})
    for name, real in (("NativeEstimate", ct.c_double), ("NativeEstimateF32", ct.c_float))
)


class ErrorDetail(ct.Structure):
    """Caller-owned C error detail."""

    _fields_ = (
        [("code", ct.c_int32), ("set", ct.c_uint32)]
        + [(name, ct.c_uint64) for name in ("expected", "found", "index")]
        + [(name, ct.c_double) for name in ("expected_value", "found_value")]
        + [("field", ct.c_char * 32), ("reason", ct.c_char * 128)]
    )


# C export order; f is precision-dependent, integers retain their ABI widths.
PROTOTYPES = {
    entry.split(":")[0]: entry.split(":")[1]
    for entry in """
dittus_boelter_nusselt:f f i32;gnielinski_nusselt:f f f;petukhov_friction_factor:f;
sieder_tate_turbulent_nusselt:f f f;colburn_nusselt:f f;petukhov_nusselt:f f f;
hausen_nusselt:f f f;sieder_tate_laminar_nusselt:f f f f;flat_plate_laminar_local_nusselt:f f;
flat_plate_laminar_average_nusselt:f f;flat_plate_turbulent_local_nusselt:f f;
flat_plate_mixed_average_nusselt:f f f;churchill_ozoe_flat_plate_local_nusselt:f f;
churchill_bernstein_cylinder_nusselt:f f;zukauskas_cylinder_nusselt:f f f;
whitaker_sphere_nusselt:f f f;churchill_chu_vertical_plate_nusselt:f f;
churchill_chu_vertical_plate_laminar_nusselt:f f;churchill_chu_horizontal_cylinder_nusselt:f f;
churchill_sphere_natural_nusselt:f f;horizontal_plate_upper_hot_nusselt:f;
horizontal_plate_lower_hot_nusselt:f;hollands_horizontal_enclosure_nusselt:f;
globe_dropkin_horizontal_enclosure_nusselt:f f;catton_vertical_enclosure_nusselt:f f f;
macgregor_emery_vertical_enclosure_nusselt:f f f;concentric_cylinders_conductivity_ratio:f f f;
concentric_spheres_conductivity_ratio:f f f;zukauskas_tube_bank_nusselt:i32 f f f f;
zukauskas_row_correction:i32 u32;tube_bank_max_velocity_ratio:i32 f f;
straight_fin_efficiency_adiabatic_tip:f;
straight_fin_efficiency_convective_tip:f f;
pin_fin_efficiency_adiabatic_tip:f;
pin_fin_efficiency_convective_tip:f f;
corrected_fin_length:f f;
overall_surface_efficiency:f f f;
annular_fin_efficiency_adiabatic_tip:f f;
annular_fin_efficiency_convective_tip:f f f;
mixed_convection_nusselt:f f f i32;richardson_number:f f;
popiel_churchill_vertical_cylinder_nusselt:f f f;kuehn_goldstein_horizontal_cylinder_nusselt:f f;
churchill_ozoe_heat_flux_local_nusselt:f f;flat_plate_laminar_heat_flux_local_nusselt:f f;
flat_plate_turbulent_heat_flux_local_nusselt:f f;unheated_start_laminar_factor:f;
unheated_start_turbulent_factor:f;fand_cylinder_nusselt:f f;
perkins_leppert_cylinder_nusselt:f f f;sanitjai_goldstein_cylinder_nusselt:f f;
colebrook_friction_factor:f f;haaland_friction_factor:f f;swamee_jain_friction_factor:f f;
lyon_nusselt:f;seban_shimazaki_nusselt:f;skupinski_nusselt:f;
vdi_laminar_mean_nusselt_t:f f f;shah_entry_mean_nusselt_t:f f f;
shah_london_rectangular_nusselt_t:f;shah_london_rectangular_nusselt_h1:f;
rectangular_hydraulic_diameter:f f;
rohsenow_heat_flux:f f f f f f f f f f f;
rohsenow_excess_temperature:f f f f f f f f f f f;
zuber_critical_heat_flux:f f f f f f f f f;
nusselt_film_thickness:f f f f f f f f f f;
nusselt_film_local_coefficient:f f f f f f f f f f;
nusselt_film_condensation_plate:f f f f f f f f f f;
condensate_flow_per_width:f f f f;
film_reynolds_number:f f;
inclined_plate_gravity:f f;
""".replace("\n", "").split(";")
    if entry
}


def module_file() -> str | None:
    """Return the file of the pyo3 module, found without an import; it holds the C exports."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return spec.origin if spec is not None and spec.origin else None


def _open(candidates: list[str]) -> tuple[ct.CDLL | None, OSError | None]:
    """Return the first library that opens, or the last error."""
    failure = None
    for selected in candidates:
        try:
            return ct.CDLL(selected), None
        except OSError as error:
            failure = error
    return None, failure


def load() -> ct.CDLL:
    """Load RICEMATH_HT_CONV_LIB, `_lib/`, the repository artifact, then the pyo3 module file."""
    filename = {
        "darwin": "libricemath_ht_conv_capi.dylib",
        "win32": "ricemath_ht_conv_capi.dll",
    }.get(sys.platform, "libricemath_ht_conv_capi.so")
    here = Path(__file__).resolve().parent
    installed = here / "_lib" / filename
    default = here.parents[1] / "target/release" / filename
    explicit = os.environ.get("RICEMATH_HT_CONV_LIB")
    if explicit:
        candidates = [explicit]
    else:
        candidates = [str(path) for path in (installed, default) if path.exists()]
        module = module_file()
        if module:
            candidates.append(module)
        if not candidates:
            candidates = [str(default)]
    library, failure = _open(candidates)
    if library is None:
        message = (
            f"Cannot load RICEMATH_HT_CONV_LIB={explicit or '(unset)'}; "
            f"tried {', '.join(candidates)}; "
            f"installed wheel: {installed}; repository default: {default}; "
            f"pyo3 module file: {module_file() or '(not found)'}"
        )
        raise LibraryNotFoundError(message) from failure
    ptr = ct.POINTER
    for suffix, real in (("", ct.c_double), ("_f32", ct.c_float)):
        estimate = NativeEstimateF32 if suffix else NativeEstimate
        kinds = {"f": real, "i32": ct.c_int32, "u32": ct.c_uint32}
        for name, arguments in PROTOTYPES.items():
            function = getattr(library, "rm_htconv_" + name + suffix)
            args = [kinds[a] for a in arguments.split()]
            function.argtypes = [*args, ptr(estimate), ptr(ErrorDetail)]
            function.restype = ct.c_int32
    for suffix, real in (("", ct.c_double), ("_f32", ct.c_float)):
        constant = getattr(library, "rm_htconv_zuber_large_plate_constant" + suffix)
        constant.argtypes = []
        constant.restype = real
    for name in ("error_kind", "error_kind_name", "version"):
        function = getattr(library, "rm_htconv_" + name)
        function.argtypes = [] if name == "version" else [ct.c_int32]
        function.restype = ct.c_int32 if name == "error_kind" else ct.c_char_p
    return library


LIB = load()

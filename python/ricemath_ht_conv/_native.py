"""ctypes ABI declarations and library discovery."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The explicit or repository library cannot be loaded."""


class NativeEstimate(ct.Structure):
    """Double precision C estimate."""

    _fields_ = [("value", ct.c_double), ("out_of_range", ct.c_int32)]


class NativeEstimateF32(ct.Structure):
    """Single precision C estimate."""

    _fields_ = [("value", ct.c_float), ("out_of_range", ct.c_int32)]


class ErrorDetail(ct.Structure):
    """Caller-owned C error detail."""

    _fields_ = [
        ("code", ct.c_int32),
        ("set", ct.c_uint32),
        ("expected", ct.c_uint64),
        ("found", ct.c_uint64),
        ("index", ct.c_uint64),
        ("expected_value", ct.c_double),
        ("found_value", ct.c_double),
        ("field", ct.c_char * 32),
        ("reason", ct.c_char * 128),
    ]


# C export order; f is precision-dependent, integers retain their ABI widths.
PROTOTYPES = {
    "dittus_boelter_nusselt": ("f", "f", "i32"),
    "gnielinski_nusselt": ("f", "f", "f"),
    "petukhov_friction_factor": ("f",),
    "sieder_tate_turbulent_nusselt": ("f", "f", "f"),
    "colburn_nusselt": ("f", "f"),
    "petukhov_nusselt": ("f", "f", "f"),
    "hausen_nusselt": ("f", "f", "f"),
    "sieder_tate_laminar_nusselt": ("f", "f", "f", "f"),
    "flat_plate_laminar_local_nusselt": ("f", "f"),
    "flat_plate_laminar_average_nusselt": ("f", "f"),
    "flat_plate_turbulent_local_nusselt": ("f", "f"),
    "flat_plate_mixed_average_nusselt": ("f", "f", "f"),
    "churchill_ozoe_flat_plate_local_nusselt": ("f", "f"),
    "churchill_bernstein_cylinder_nusselt": ("f", "f"),
    "zukauskas_cylinder_nusselt": ("f", "f", "f"),
    "whitaker_sphere_nusselt": ("f", "f", "f"),
    "churchill_chu_vertical_plate_nusselt": ("f", "f"),
    "churchill_chu_vertical_plate_laminar_nusselt": ("f", "f"),
    "churchill_chu_horizontal_cylinder_nusselt": ("f", "f"),
    "churchill_sphere_natural_nusselt": ("f", "f"),
    "horizontal_plate_upper_hot_nusselt": ("f",),
    "horizontal_plate_lower_hot_nusselt": ("f",),
    "hollands_horizontal_enclosure_nusselt": ("f",),
    "globe_dropkin_horizontal_enclosure_nusselt": ("f", "f"),
    "catton_vertical_enclosure_nusselt": ("f", "f", "f"),
    "macgregor_emery_vertical_enclosure_nusselt": ("f", "f", "f"),
    "concentric_cylinders_conductivity_ratio": ("f", "f", "f"),
    "concentric_spheres_conductivity_ratio": ("f", "f", "f"),
    "zukauskas_tube_bank_nusselt": ("i32", "f", "f", "f", "f"),
    "zukauskas_row_correction": ("i32", "u32"),
    "tube_bank_max_velocity_ratio": ("i32", "f", "f"),
}


def load() -> ct.CDLL:
    """Load the explicit library or the repository release artifact.

    Raises:
        LibraryNotFoundError: The selected library is absent or cannot load.

    """
    filename = {
        "darwin": "libricemath_ht_conv_capi.dylib",
        "win32": "ricemath_ht_conv_capi.dll",
    }.get(sys.platform, "libricemath_ht_conv_capi.so")
    default = Path(__file__).resolve().parents[2] / "target/release" / filename
    selected = os.environ.get("RICEMATH_HT_CONV_LIB", str(default))
    try:
        library = ct.CDLL(selected)
    except OSError as error:
        message = f"Cannot load RICEMATH_HT_CONV_LIB={selected}; repository default: {default}"
        raise LibraryNotFoundError(message) from error
    for suffix, real, estimate in [
        ("", ct.c_double, NativeEstimate),
        ("_f32", ct.c_float, NativeEstimateF32),
    ]:
        kinds = {"f": real, "i32": ct.c_int32, "u32": ct.c_uint32}
        for name, arguments in PROTOTYPES.items():
            function = getattr(library, "rm_htconv_" + name + suffix)
            function.argtypes = [kinds[arg] for arg in arguments] + [
                ct.POINTER(estimate),
                ct.POINTER(ErrorDetail),
            ]
            function.restype = ct.c_int32
    library.rm_htconv_error_kind.argtypes = [ct.c_int32]
    library.rm_htconv_error_kind.restype = ct.c_int32
    library.rm_htconv_error_kind_name.argtypes = [ct.c_int32]
    library.rm_htconv_error_kind_name.restype = ct.c_char_p
    library.rm_htconv_version.argtypes = []
    library.rm_htconv_version.restype = ct.c_char_p
    return library


LIB = load()

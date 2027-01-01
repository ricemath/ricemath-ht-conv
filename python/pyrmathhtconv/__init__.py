"""Copyright (c) 2026 Kevin J. Rice. Convection correlations backed by the ricemath C library.

The pyo3 module `pyrmathhtconv._native_pyo3` gives the public names when it is importable;
else the ctypes layer over the C library gives them.
"""

import importlib
from itertools import chain
from types import ModuleType

from ._uncertain import NearLimitWarning as NearLimitWarning
from ._uncertain import UncertainEstimate as UncertainEstimate
from ._uncertain import plain_first as _plain_first

try:
    _impl = importlib.import_module(f"{__name__}._native_pyo3")
except ImportError:
    _impl = None


def _ctypes_layer() -> ModuleType:
    """Give a namespace of the ctypes layer with the same public names as the pyo3 module."""
    _errors, _functions, _native = (
        importlib.import_module(f"{__name__}.{name}")
        for name in ("_errors", "_functions", "_native")
    )
    layer = ModuleType("pyrmathhtconv._ctypes_layer")
    for module in (_errors, _functions, _native):
        vars(layer).update(vars(module))
    vars(layer)["__version__"] = _native.LIB.rm_htconv_version().decode()
    return layer


_impl = _impl or _ctypes_layer()
_CLASSES = ("HtconvError", "InvalidInputError", "NoValueError", "OutOfRangeError")
_CLASSES += ("Estimate", "HeatFlow", "TubeLayout", "LibraryNotFoundError")
FUNCTIONS = (
    "dittus_boelter_nusselt",
    "gnielinski_nusselt",
    "petukhov_friction_factor",
    "sieder_tate_turbulent_nusselt",
    "colburn_nusselt",
    "petukhov_nusselt",
    "hausen_nusselt",
    "sieder_tate_laminar_nusselt",
    "flat_plate_laminar_local_nusselt",
    "flat_plate_laminar_average_nusselt",
    "flat_plate_turbulent_local_nusselt",
    "flat_plate_mixed_average_nusselt",
    "churchill_ozoe_flat_plate_local_nusselt",
    "churchill_bernstein_cylinder_nusselt",
    "zukauskas_cylinder_nusselt",
    "whitaker_sphere_nusselt",
    "churchill_chu_vertical_plate_nusselt",
    "churchill_chu_vertical_plate_laminar_nusselt",
    "churchill_chu_horizontal_cylinder_nusselt",
    "churchill_sphere_natural_nusselt",
    "horizontal_plate_upper_hot_nusselt",
    "horizontal_plate_lower_hot_nusselt",
    "hollands_horizontal_enclosure_nusselt",
    "globe_dropkin_horizontal_enclosure_nusselt",
    "catton_vertical_enclosure_nusselt",
    "macgregor_emery_vertical_enclosure_nusselt",
    "concentric_cylinders_conductivity_ratio",
    "concentric_spheres_conductivity_ratio",
    "zukauskas_tube_bank_nusselt",
    "zukauskas_row_correction",
    "tube_bank_max_velocity_ratio",
)
FUNCTIONS += (
    "straight_fin_efficiency_adiabatic_tip",
    "straight_fin_efficiency_convective_tip",
    "pin_fin_efficiency_adiabatic_tip",
    "pin_fin_efficiency_convective_tip",
    "corrected_fin_length",
    "overall_surface_efficiency",
    "annular_fin_efficiency_adiabatic_tip",
    "annular_fin_efficiency_convective_tip",
    "mixed_convection_nusselt",
    "richardson_number",
    "popiel_churchill_vertical_cylinder_nusselt",
    "kuehn_goldstein_horizontal_cylinder_nusselt",
)
FUNCTIONS += (
    "churchill_ozoe_heat_flux_local_nusselt",
    "flat_plate_laminar_heat_flux_local_nusselt",
    "flat_plate_turbulent_heat_flux_local_nusselt",
    "unheated_start_laminar_factor",
    "unheated_start_turbulent_factor",
    "fand_cylinder_nusselt",
    "perkins_leppert_cylinder_nusselt",
    "sanitjai_goldstein_cylinder_nusselt",
    "colebrook_friction_factor",
    "haaland_friction_factor",
    "swamee_jain_friction_factor",
    "lyon_nusselt",
    "seban_shimazaki_nusselt",
    "skupinski_nusselt",
    "vdi_laminar_mean_nusselt_t",
    "shah_entry_mean_nusselt_t",
    "shah_london_rectangular_nusselt_t",
    "shah_london_rectangular_nusselt_h1",
    "rectangular_hydraulic_diameter",
    "rohsenow_heat_flux",
    "rohsenow_excess_temperature",
    "zuber_critical_heat_flux",
    "nusselt_film_thickness",
    "nusselt_film_local_coefficient",
    "nusselt_film_condensation_plate",
    "condensate_flow_per_width",
    "film_reynolds_number",
    "inclined_plate_gravity",
    "zuber_large_plate_constant",
)
__version__ = _impl.__version__
# The table exports every correlation in both native precisions.
_EXPORTS = list(chain(sorted(_CLASSES), (n + s for n in FUNCTIONS for s in ("", "_f32"))))
globals()["__all__"] = [*_EXPORTS, "NearLimitWarning", "UncertainEstimate"]
for _name in _EXPORTS:
    _member = getattr(_impl, _name)
    # A function runs the plain call first; measured inputs are tried only after it refuses.
    globals()[_name] = _member if _name in _CLASSES else _plain_first(_member, _name)

from ._number_forms import FORMS as _NUMBER_FORMS
from ._number_forms import install as _install_number_forms

_install_number_forms(globals(), _NUMBER_FORMS)

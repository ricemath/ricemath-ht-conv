"""Convection correlations backed by the ricemath C library."""

from . import _functions
from ._errors import HtconvError, InvalidInputError, NoValueError, OutOfRangeError
from ._functions import Estimate, HeatFlow, TubeLayout
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_htconv_version().decode()
__all__ = [
    "Estimate",
    "HeatFlow",
    "HtconvError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoValueError",
    "OutOfRangeError",
    "TubeLayout",
    "colburn_nusselt",
    "colburn_nusselt_f32",
    "dittus_boelter_nusselt",
    "dittus_boelter_nusselt_f32",
    "gnielinski_nusselt",
    "gnielinski_nusselt_f32",
    "hausen_nusselt",
    "hausen_nusselt_f32",
    "petukhov_friction_factor",
    "petukhov_friction_factor_f32",
    "petukhov_nusselt",
    "petukhov_nusselt_f32",
    "sieder_tate_laminar_nusselt",
    "sieder_tate_laminar_nusselt_f32",
    "sieder_tate_turbulent_nusselt",
    "sieder_tate_turbulent_nusselt_f32",
]
for _name in __all__[8:]:
    globals()[_name] = getattr(_functions, _name)

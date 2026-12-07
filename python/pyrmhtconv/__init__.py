"""Copyright (c) 2026 Kevin J. Rice. Convection correlations backed by the ricemath C library."""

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
]
# The factory table exports every correlation in both native precisions.
__all__ += [name + suffix for name in _functions.FUNCTIONS for suffix in ("", "_f32")]
for _name in _functions.FUNCTIONS:
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = getattr(_functions, _name + _suffix)

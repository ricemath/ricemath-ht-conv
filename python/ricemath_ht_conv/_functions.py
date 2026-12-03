# Copyright (c) 2026 Kevin J. Rice
"""Internal-flow correlations with native float precision."""

import ctypes as ct
from collections.abc import Callable
from dataclasses import dataclass
from enum import IntEnum
from inspect import Parameter, Signature

from ._errors import check
from ._native import LIB, ErrorDetail, NativeEstimate, NativeEstimateF32


@dataclass(frozen=True)
class Estimate:
    """Correlation value and first input outside its validity range."""

    value: float
    out_of_range: str | None


class HeatFlow(IntEnum):
    """Direction of heat flow at the wall."""

    TO_FLUID = 0
    FROM_FLUID = 1


class TubeLayout(IntEnum):
    """Tube bank arrangement."""

    ALIGNED = 0
    STAGGERED = 1


RANGES = dict(
    enumerate(
        [None, "re", "pr", "ra", "re_c", "viscosity_ratio", "h_over_l", "st_over_sl", "pe", "gz"],
    ),
)
RANGES[255] = "other"
FUNCTIONS = {
    "dittus_boelter_nusselt": ("re", "pr", "heat_flow"),
    "gnielinski_nusselt": ("re", "pr", "fd"),
    "petukhov_friction_factor": ("re",),
    "sieder_tate_turbulent_nusselt": ("re", "pr", "viscosity_ratio"),
    "colburn_nusselt": ("re", "pr"),
    "petukhov_nusselt": ("re", "pr", "fd"),
    "hausen_nusselt": ("re", "pr", "d_over_l"),
    "sieder_tate_laminar_nusselt": ("re", "pr", "d_over_l", "viscosity_ratio"),
}


def _call(name: str, arguments: tuple[float, ...]) -> Estimate:
    """Call with independent output and error storage."""
    out = NativeEstimateF32() if name.endswith("_f32") else NativeEstimate()
    detail = ErrorDetail()
    code = getattr(LIB, "rm_htconv_" + name)(*arguments, ct.byref(out), ct.byref(detail))
    check(code, detail)
    return Estimate(out.value, RANGES[out.out_of_range])


def _factory(name: str, parameters: tuple[str, ...]) -> Callable[..., Estimate]:
    """Build a wrapper with an enforced, inspectable public signature."""
    signature = Signature(
        [
            Parameter(
                p,
                Parameter.POSITIONAL_OR_KEYWORD,
                annotation=HeatFlow if p == "heat_flow" else float,
            )
            for p in parameters
        ],
        return_annotation=Estimate,
    )

    def function(*args: float, **kwargs: float) -> Estimate:
        bound = signature.bind(*args, **kwargs)
        return _call(name, tuple(bound.arguments.values()))

    function.__name__ = name
    function.__doc__ = f"Compute {name} with the native correlation and range report."
    function.__signature__ = signature
    function.__annotations__ = {p.name: p.annotation for p in signature.parameters.values()}
    function.__annotations__["return"] = Estimate
    return function


for _name, _parameters in FUNCTIONS.items():
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = _factory(_name + _suffix, _parameters)

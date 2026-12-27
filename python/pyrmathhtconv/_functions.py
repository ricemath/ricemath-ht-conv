"""Copyright (c) 2026 Kevin J. Rice. Convection correlations with native float precision."""

import ctypes as ct
from collections.abc import Callable
from dataclasses import dataclass
from enum import IntEnum
from inspect import Parameter, Signature

from ._errors import check
from ._native import LIB, PROTOTYPES, ErrorDetail, NativeEstimate, NativeEstimateF32


@dataclass(frozen=True)
class Estimate:
    """Correlation value and first input outside its validity range."""

    value: float
    out_of_range: str | None


class HeatFlow(IntEnum):
    """Direction of heat flow between the wall and the fluid."""

    TO_FLUID = 0
    FROM_FLUID = 1


class TubeLayout(IntEnum):
    """Arrangement of tubes in a tube bank."""

    ALIGNED = 0
    STAGGERED = 1


_RANGES = "re pr ra re_c viscosity_ratio h_over_l st_over_sl pe gz"
RANGES = dict(enumerate([None, *_RANGES.split()])) | {255: "other"}
_UINT32_MAX = (1 << 32) - 1
_ARGS = (
    "re pr heat_flow;re pr fd;re;re pr viscosity_ratio;re pr;re pr fd;"
    "re pr d_over_l;re pr d_over_l viscosity_ratio;"
    "re pr;re pr;re pr;re pr re_c;re pr;re pr;re pr pr_wall;re pr viscosity_ratio;"
    "ra pr;ra pr;ra pr;ra pr;ra;ra;ra;ra pr;ra pr h_over_l;ra pr h_over_l;"
    "ra pr diameter_ratio;ra pr diameter_ratio;layout re pr pr_wall st_over_sl;"
    "layout rows;layout st_over_d sl_over_d"
)
_ARGS += (
    ""
    ";ml"
    ";ml tip_parameter"
    ";ml"
    ";ml tip_parameter"
    ";length area_over_perimeter"
    ";fin_efficiency fin_area total_area"
    ";inner_mr outer_mr"
    ";inner_mr outer_mr tip_parameter"
)
_ARGS += ";nu_forced nu_natural exponent assisting;gr re;ra pr l_over_d;ra pr"
_ARGS += (
    ";re pr;re pr;re pr;xi_over_x;xi_over_x;re pr;re pr viscosity_ratio;re pr"
    ";re rel_roughness;re rel_roughness;re rel_roughness;pe;pe;pe"
    ";re pr d_over_l;re pr d_over_l;aspect;aspect;width height"
)
_ARGS += (
    ";rl rv ml kl cpl hfg st g csf n delta_t"
    ";rl rv ml kl cpl hfg st g csf n heat_flux"
    ";rl rv ml kl cpl hfg st g constant"
    ";rl rv ml kl cpl hfg st g x delta_t"
    ";rl rv ml kl cpl hfg st g x delta_t"
    ";rl rv ml kl cpl hfg st g length delta_t"
    ";mean_coefficient delta_t length latent_heat"
    ";flow liquid_viscosity"
    ";g angle"
)
FUNCTIONS = {tuple(PROTOTYPES)[i]: tuple(p.split()) for i, p in enumerate(_ARGS.split(";"))}


def _factory(name: str, parameters: tuple[str, ...]) -> Callable[..., Estimate]:
    """Build a wrapper with an enforced, inspectable public signature."""
    types = {
        "heat_flow": HeatFlow | int,
        "layout": TubeLayout | int,
        "rows": int,
        "assisting": bool | int,
    }
    annotations = {p: types.get(p, float) for p in parameters}
    kind = Parameter.POSITIONAL_OR_KEYWORD
    signature = Signature(
        [Parameter(p, kind, annotation=annotations[p]) for p in parameters],
        return_annotation=Estimate,
    )

    def function(*args: float, **kwargs: float) -> Estimate:
        bound = signature.bind(*args, **kwargs)
        out = NativeEstimateF32() if name.endswith("_f32") else NativeEstimate()
        detail = ErrorDetail()
        if "rows" in bound.arguments:
            rows = bound.arguments["rows"]
            if not isinstance(rows, int):
                message = "rows must be an int"
                raise TypeError(message)
            if not 0 <= rows <= _UINT32_MAX:
                detail.code, detail.field = 513, b"rows"
                detail.reason = b"must fit in uint32"
                check(513, detail)
        code = getattr(LIB, "rm_htconv_" + name)(
            *bound.arguments.values(),
            ct.byref(out),
            ct.byref(detail),
        )
        check(code, detail)
        return Estimate(out.value, RANGES[out.out_of_range])

    function.__name__ = name
    function.__doc__ = f"Compute {name} with the native correlation and range report."
    function.__signature__ = signature
    function.__annotations__ = annotations | {"return": Estimate}
    return function


for _name, _parameters in FUNCTIONS.items():
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = _factory(_name + _suffix, _parameters)


def _constant_factory(name: str) -> Callable[[], Estimate]:
    """Build the function with no input: the C call returns the bare value."""

    def function() -> Estimate:
        return Estimate(getattr(LIB, "rm_htconv_" + name)(), None)

    function.__name__ = name
    function.__doc__ = f"Give {name}, a constant with no input and no range flag."
    return function


for _suffix in ("", "_f32"):
    globals()["zuber_large_plate_constant" + _suffix] = _constant_factory(
        "zuber_large_plate_constant" + _suffix
    )

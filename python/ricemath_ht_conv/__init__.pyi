# Copyright (c) 2026 Kevin J. Rice

from dataclasses import dataclass
from enum import IntEnum

@dataclass(frozen=True)
class Estimate:
    value: float
    out_of_range: str | None

class HeatFlow(IntEnum):
    TO_FLUID = 0
    FROM_FLUID = 1

class TubeLayout(IntEnum):
    ALIGNED = 0
    STAGGERED = 1

class LibraryNotFoundError(OSError): ...

class HtconvError(Exception):
    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None

class InvalidInputError(HtconvError, ValueError): ...
class NoValueError(HtconvError, ArithmeticError): ...
class OutOfRangeError(HtconvError, ArithmeticError): ...

__all__ = [
    "Estimate",
    "HeatFlow",
    "HtconvError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoValueError",
    "OutOfRangeError",
    "TubeLayout",
    "dittus_boelter_nusselt",
    "dittus_boelter_nusselt_f32",
    "gnielinski_nusselt",
    "gnielinski_nusselt_f32",
    "petukhov_friction_factor",
    "petukhov_friction_factor_f32",
    "sieder_tate_turbulent_nusselt",
    "sieder_tate_turbulent_nusselt_f32",
    "colburn_nusselt",
    "colburn_nusselt_f32",
    "petukhov_nusselt",
    "petukhov_nusselt_f32",
    "hausen_nusselt",
    "hausen_nusselt_f32",
    "sieder_tate_laminar_nusselt",
    "sieder_tate_laminar_nusselt_f32",
]
__version__: str

def dittus_boelter_nusselt(re: float, pr: float, heat_flow: HeatFlow | int) -> Estimate: ...
def dittus_boelter_nusselt_f32(re: float, pr: float, heat_flow: HeatFlow | int) -> Estimate: ...
def gnielinski_nusselt(re: float, pr: float, fd: float) -> Estimate: ...
def gnielinski_nusselt_f32(re: float, pr: float, fd: float) -> Estimate: ...
def petukhov_friction_factor(re: float) -> Estimate: ...
def petukhov_friction_factor_f32(re: float) -> Estimate: ...
def sieder_tate_turbulent_nusselt(re: float, pr: float, viscosity_ratio: float) -> Estimate: ...
def sieder_tate_turbulent_nusselt_f32(re: float, pr: float, viscosity_ratio: float) -> Estimate: ...
def colburn_nusselt(re: float, pr: float) -> Estimate: ...
def colburn_nusselt_f32(re: float, pr: float) -> Estimate: ...
def petukhov_nusselt(re: float, pr: float, fd: float) -> Estimate: ...
def petukhov_nusselt_f32(re: float, pr: float, fd: float) -> Estimate: ...
def hausen_nusselt(re: float, pr: float, d_over_l: float) -> Estimate: ...
def hausen_nusselt_f32(re: float, pr: float, d_over_l: float) -> Estimate: ...
def sieder_tate_laminar_nusselt(
    re: float, pr: float, d_over_l: float, viscosity_ratio: float
) -> Estimate: ...
def sieder_tate_laminar_nusselt_f32(
    re: float, pr: float, d_over_l: float, viscosity_ratio: float
) -> Estimate: ...

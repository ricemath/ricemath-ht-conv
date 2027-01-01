# Copyright (c) 2026 Kevin J. Rice
from fractions import Fraction
from typing import Protocol, SupportsFloat, TypeAlias, overload

from ._errors import HtconvError as HtconvError
from ._errors import InvalidInputError as InvalidInputError
from ._errors import NoValueError as NoValueError
from ._errors import OutOfRangeError as OutOfRangeError
from ._functions import Estimate as Estimate
from ._functions import HeatFlow as HeatFlow
from ._functions import TubeLayout as TubeLayout
from ._native import LibraryNotFoundError as LibraryNotFoundError
from ._uncertain import NearLimitWarning as NearLimitWarning
from ._uncertain import UncertainEstimate as UncertainEstimate

__version__: str

class Measured(Protocol):
    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...

_Real: TypeAlias = float | int | Fraction | SupportsFloat
_Num: TypeAlias = _Real | Measured

@overload
def dittus_boelter_nusselt(re: _Real, pr: _Real, heat_flow: HeatFlow | int) -> Estimate: ...
@overload
def dittus_boelter_nusselt(re: _Num, pr: _Num, heat_flow: HeatFlow | int) -> UncertainEstimate: ...
@overload
def dittus_boelter_nusselt_f32(re: _Real, pr: _Real, heat_flow: HeatFlow | int) -> Estimate: ...
@overload
def dittus_boelter_nusselt_f32(
    re: _Num, pr: _Num, heat_flow: HeatFlow | int
) -> UncertainEstimate: ...
@overload
def gnielinski_nusselt(re: _Real, pr: _Real, fd: _Real) -> Estimate: ...
@overload
def gnielinski_nusselt(re: _Num, pr: _Num, fd: _Num) -> UncertainEstimate: ...
@overload
def gnielinski_nusselt_f32(re: _Real, pr: _Real, fd: _Real) -> Estimate: ...
@overload
def gnielinski_nusselt_f32(re: _Num, pr: _Num, fd: _Num) -> UncertainEstimate: ...
@overload
def petukhov_friction_factor(re: _Real) -> Estimate: ...
@overload
def petukhov_friction_factor(re: _Num) -> UncertainEstimate: ...
@overload
def petukhov_friction_factor_f32(re: _Real) -> Estimate: ...
@overload
def petukhov_friction_factor_f32(re: _Num) -> UncertainEstimate: ...
@overload
def sieder_tate_turbulent_nusselt(re: _Real, pr: _Real, viscosity_ratio: _Real) -> Estimate: ...
@overload
def sieder_tate_turbulent_nusselt(
    re: _Num, pr: _Num, viscosity_ratio: _Num
) -> UncertainEstimate: ...
@overload
def sieder_tate_turbulent_nusselt_f32(re: _Real, pr: _Real, viscosity_ratio: _Real) -> Estimate: ...
@overload
def sieder_tate_turbulent_nusselt_f32(
    re: _Num, pr: _Num, viscosity_ratio: _Num
) -> UncertainEstimate: ...
@overload
def colburn_nusselt(re: _Real, pr: _Real) -> Estimate: ...
@overload
def colburn_nusselt(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def colburn_nusselt_f32(re: _Real, pr: _Real) -> Estimate: ...
@overload
def colburn_nusselt_f32(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def petukhov_nusselt(re: _Real, pr: _Real, fd: _Real) -> Estimate: ...
@overload
def petukhov_nusselt(re: _Num, pr: _Num, fd: _Num) -> UncertainEstimate: ...
@overload
def petukhov_nusselt_f32(re: _Real, pr: _Real, fd: _Real) -> Estimate: ...
@overload
def petukhov_nusselt_f32(re: _Num, pr: _Num, fd: _Num) -> UncertainEstimate: ...
@overload
def hausen_nusselt(re: _Real, pr: _Real, d_over_l: _Real) -> Estimate: ...
@overload
def hausen_nusselt(re: _Num, pr: _Num, d_over_l: _Num) -> UncertainEstimate: ...
@overload
def hausen_nusselt_f32(re: _Real, pr: _Real, d_over_l: _Real) -> Estimate: ...
@overload
def hausen_nusselt_f32(re: _Num, pr: _Num, d_over_l: _Num) -> UncertainEstimate: ...
@overload
def sieder_tate_laminar_nusselt(
    re: _Real, pr: _Real, d_over_l: _Real, viscosity_ratio: _Real
) -> Estimate: ...
@overload
def sieder_tate_laminar_nusselt(
    re: _Num, pr: _Num, d_over_l: _Num, viscosity_ratio: _Num
) -> UncertainEstimate: ...
@overload
def sieder_tate_laminar_nusselt_f32(
    re: _Real, pr: _Real, d_over_l: _Real, viscosity_ratio: _Real
) -> Estimate: ...
@overload
def sieder_tate_laminar_nusselt_f32(
    re: _Num, pr: _Num, d_over_l: _Num, viscosity_ratio: _Num
) -> UncertainEstimate: ...
@overload
def flat_plate_laminar_local_nusselt(re: _Real, pr: _Real) -> Estimate: ...
@overload
def flat_plate_laminar_local_nusselt(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def flat_plate_laminar_local_nusselt_f32(re: _Real, pr: _Real) -> Estimate: ...
@overload
def flat_plate_laminar_local_nusselt_f32(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def flat_plate_laminar_average_nusselt(re: _Real, pr: _Real) -> Estimate: ...
@overload
def flat_plate_laminar_average_nusselt(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def flat_plate_laminar_average_nusselt_f32(re: _Real, pr: _Real) -> Estimate: ...
@overload
def flat_plate_laminar_average_nusselt_f32(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def flat_plate_turbulent_local_nusselt(re: _Real, pr: _Real) -> Estimate: ...
@overload
def flat_plate_turbulent_local_nusselt(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def flat_plate_turbulent_local_nusselt_f32(re: _Real, pr: _Real) -> Estimate: ...
@overload
def flat_plate_turbulent_local_nusselt_f32(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def flat_plate_mixed_average_nusselt(re: _Real, pr: _Real, re_c: _Real) -> Estimate: ...
@overload
def flat_plate_mixed_average_nusselt(re: _Num, pr: _Num, re_c: _Num) -> UncertainEstimate: ...
@overload
def flat_plate_mixed_average_nusselt_f32(re: _Real, pr: _Real, re_c: _Real) -> Estimate: ...
@overload
def flat_plate_mixed_average_nusselt_f32(re: _Num, pr: _Num, re_c: _Num) -> UncertainEstimate: ...
@overload
def churchill_ozoe_flat_plate_local_nusselt(re: _Real, pr: _Real) -> Estimate: ...
@overload
def churchill_ozoe_flat_plate_local_nusselt(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def churchill_ozoe_flat_plate_local_nusselt_f32(re: _Real, pr: _Real) -> Estimate: ...
@overload
def churchill_ozoe_flat_plate_local_nusselt_f32(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def churchill_bernstein_cylinder_nusselt(re: _Real, pr: _Real) -> Estimate: ...
@overload
def churchill_bernstein_cylinder_nusselt(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def churchill_bernstein_cylinder_nusselt_f32(re: _Real, pr: _Real) -> Estimate: ...
@overload
def churchill_bernstein_cylinder_nusselt_f32(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def zukauskas_cylinder_nusselt(re: _Real, pr: _Real, pr_wall: _Real) -> Estimate: ...
@overload
def zukauskas_cylinder_nusselt(re: _Num, pr: _Num, pr_wall: _Num) -> UncertainEstimate: ...
@overload
def zukauskas_cylinder_nusselt_f32(re: _Real, pr: _Real, pr_wall: _Real) -> Estimate: ...
@overload
def zukauskas_cylinder_nusselt_f32(re: _Num, pr: _Num, pr_wall: _Num) -> UncertainEstimate: ...
@overload
def whitaker_sphere_nusselt(re: _Real, pr: _Real, viscosity_ratio: _Real) -> Estimate: ...
@overload
def whitaker_sphere_nusselt(re: _Num, pr: _Num, viscosity_ratio: _Num) -> UncertainEstimate: ...
@overload
def whitaker_sphere_nusselt_f32(re: _Real, pr: _Real, viscosity_ratio: _Real) -> Estimate: ...
@overload
def whitaker_sphere_nusselt_f32(re: _Num, pr: _Num, viscosity_ratio: _Num) -> UncertainEstimate: ...
@overload
def churchill_chu_vertical_plate_nusselt(ra: _Real, pr: _Real) -> Estimate: ...
@overload
def churchill_chu_vertical_plate_nusselt(ra: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def churchill_chu_vertical_plate_nusselt_f32(ra: _Real, pr: _Real) -> Estimate: ...
@overload
def churchill_chu_vertical_plate_nusselt_f32(ra: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def churchill_chu_vertical_plate_laminar_nusselt(ra: _Real, pr: _Real) -> Estimate: ...
@overload
def churchill_chu_vertical_plate_laminar_nusselt(ra: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def churchill_chu_vertical_plate_laminar_nusselt_f32(ra: _Real, pr: _Real) -> Estimate: ...
@overload
def churchill_chu_vertical_plate_laminar_nusselt_f32(ra: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def churchill_chu_horizontal_cylinder_nusselt(ra: _Real, pr: _Real) -> Estimate: ...
@overload
def churchill_chu_horizontal_cylinder_nusselt(ra: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def churchill_chu_horizontal_cylinder_nusselt_f32(ra: _Real, pr: _Real) -> Estimate: ...
@overload
def churchill_chu_horizontal_cylinder_nusselt_f32(ra: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def churchill_sphere_natural_nusselt(ra: _Real, pr: _Real) -> Estimate: ...
@overload
def churchill_sphere_natural_nusselt(ra: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def churchill_sphere_natural_nusselt_f32(ra: _Real, pr: _Real) -> Estimate: ...
@overload
def churchill_sphere_natural_nusselt_f32(ra: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def horizontal_plate_upper_hot_nusselt(ra: _Real) -> Estimate: ...
@overload
def horizontal_plate_upper_hot_nusselt(ra: _Num) -> UncertainEstimate: ...
@overload
def horizontal_plate_upper_hot_nusselt_f32(ra: _Real) -> Estimate: ...
@overload
def horizontal_plate_upper_hot_nusselt_f32(ra: _Num) -> UncertainEstimate: ...
@overload
def horizontal_plate_lower_hot_nusselt(ra: _Real) -> Estimate: ...
@overload
def horizontal_plate_lower_hot_nusselt(ra: _Num) -> UncertainEstimate: ...
@overload
def horizontal_plate_lower_hot_nusselt_f32(ra: _Real) -> Estimate: ...
@overload
def horizontal_plate_lower_hot_nusselt_f32(ra: _Num) -> UncertainEstimate: ...
@overload
def hollands_horizontal_enclosure_nusselt(ra: _Real) -> Estimate: ...
@overload
def hollands_horizontal_enclosure_nusselt(ra: _Num) -> UncertainEstimate: ...
@overload
def hollands_horizontal_enclosure_nusselt_f32(ra: _Real) -> Estimate: ...
@overload
def hollands_horizontal_enclosure_nusselt_f32(ra: _Num) -> UncertainEstimate: ...
@overload
def globe_dropkin_horizontal_enclosure_nusselt(ra: _Real, pr: _Real) -> Estimate: ...
@overload
def globe_dropkin_horizontal_enclosure_nusselt(ra: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def globe_dropkin_horizontal_enclosure_nusselt_f32(ra: _Real, pr: _Real) -> Estimate: ...
@overload
def globe_dropkin_horizontal_enclosure_nusselt_f32(ra: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def catton_vertical_enclosure_nusselt(ra: _Real, pr: _Real, h_over_l: _Real) -> Estimate: ...
@overload
def catton_vertical_enclosure_nusselt(ra: _Num, pr: _Num, h_over_l: _Num) -> UncertainEstimate: ...
@overload
def catton_vertical_enclosure_nusselt_f32(ra: _Real, pr: _Real, h_over_l: _Real) -> Estimate: ...
@overload
def catton_vertical_enclosure_nusselt_f32(
    ra: _Num, pr: _Num, h_over_l: _Num
) -> UncertainEstimate: ...
@overload
def macgregor_emery_vertical_enclosure_nusselt(
    ra: _Real, pr: _Real, h_over_l: _Real
) -> Estimate: ...
@overload
def macgregor_emery_vertical_enclosure_nusselt(
    ra: _Num, pr: _Num, h_over_l: _Num
) -> UncertainEstimate: ...
@overload
def macgregor_emery_vertical_enclosure_nusselt_f32(
    ra: _Real, pr: _Real, h_over_l: _Real
) -> Estimate: ...
@overload
def macgregor_emery_vertical_enclosure_nusselt_f32(
    ra: _Num, pr: _Num, h_over_l: _Num
) -> UncertainEstimate: ...
@overload
def concentric_cylinders_conductivity_ratio(
    ra: _Real, pr: _Real, diameter_ratio: _Real
) -> Estimate: ...
@overload
def concentric_cylinders_conductivity_ratio(
    ra: _Num, pr: _Num, diameter_ratio: _Num
) -> UncertainEstimate: ...
@overload
def concentric_cylinders_conductivity_ratio_f32(
    ra: _Real, pr: _Real, diameter_ratio: _Real
) -> Estimate: ...
@overload
def concentric_cylinders_conductivity_ratio_f32(
    ra: _Num, pr: _Num, diameter_ratio: _Num
) -> UncertainEstimate: ...
@overload
def concentric_spheres_conductivity_ratio(
    ra: _Real, pr: _Real, diameter_ratio: _Real
) -> Estimate: ...
@overload
def concentric_spheres_conductivity_ratio(
    ra: _Num, pr: _Num, diameter_ratio: _Num
) -> UncertainEstimate: ...
@overload
def concentric_spheres_conductivity_ratio_f32(
    ra: _Real, pr: _Real, diameter_ratio: _Real
) -> Estimate: ...
@overload
def concentric_spheres_conductivity_ratio_f32(
    ra: _Num, pr: _Num, diameter_ratio: _Num
) -> UncertainEstimate: ...
@overload
def zukauskas_tube_bank_nusselt(
    layout: TubeLayout | int, re: _Real, pr: _Real, pr_wall: _Real, st_over_sl: _Real
) -> Estimate: ...
@overload
def zukauskas_tube_bank_nusselt(
    layout: TubeLayout | int, re: _Num, pr: _Num, pr_wall: _Num, st_over_sl: _Num
) -> UncertainEstimate: ...
@overload
def zukauskas_tube_bank_nusselt_f32(
    layout: TubeLayout | int, re: _Real, pr: _Real, pr_wall: _Real, st_over_sl: _Real
) -> Estimate: ...
@overload
def zukauskas_tube_bank_nusselt_f32(
    layout: TubeLayout | int, re: _Num, pr: _Num, pr_wall: _Num, st_over_sl: _Num
) -> UncertainEstimate: ...
def zukauskas_row_correction(layout: TubeLayout | int, rows: int) -> Estimate: ...
def zukauskas_row_correction_f32(layout: TubeLayout | int, rows: int) -> Estimate: ...
@overload
def tube_bank_max_velocity_ratio(
    layout: TubeLayout | int, st_over_d: _Real, sl_over_d: _Real
) -> Estimate: ...
@overload
def tube_bank_max_velocity_ratio(
    layout: TubeLayout | int, st_over_d: _Num, sl_over_d: _Num
) -> UncertainEstimate: ...
@overload
def tube_bank_max_velocity_ratio_f32(
    layout: TubeLayout | int, st_over_d: _Real, sl_over_d: _Real
) -> Estimate: ...
@overload
def tube_bank_max_velocity_ratio_f32(
    layout: TubeLayout | int, st_over_d: _Num, sl_over_d: _Num
) -> UncertainEstimate: ...
@overload
def straight_fin_efficiency_adiabatic_tip(ml: _Real) -> Estimate: ...
@overload
def straight_fin_efficiency_adiabatic_tip(ml: _Num) -> UncertainEstimate: ...
@overload
def straight_fin_efficiency_adiabatic_tip_f32(ml: _Real) -> Estimate: ...
@overload
def straight_fin_efficiency_adiabatic_tip_f32(ml: _Num) -> UncertainEstimate: ...
@overload
def straight_fin_efficiency_convective_tip(ml: _Real, tip_parameter: _Real) -> Estimate: ...
@overload
def straight_fin_efficiency_convective_tip(ml: _Num, tip_parameter: _Num) -> UncertainEstimate: ...
@overload
def straight_fin_efficiency_convective_tip_f32(ml: _Real, tip_parameter: _Real) -> Estimate: ...
@overload
def straight_fin_efficiency_convective_tip_f32(
    ml: _Num, tip_parameter: _Num
) -> UncertainEstimate: ...
@overload
def pin_fin_efficiency_adiabatic_tip(ml: _Real) -> Estimate: ...
@overload
def pin_fin_efficiency_adiabatic_tip(ml: _Num) -> UncertainEstimate: ...
@overload
def pin_fin_efficiency_adiabatic_tip_f32(ml: _Real) -> Estimate: ...
@overload
def pin_fin_efficiency_adiabatic_tip_f32(ml: _Num) -> UncertainEstimate: ...
@overload
def pin_fin_efficiency_convective_tip(ml: _Real, tip_parameter: _Real) -> Estimate: ...
@overload
def pin_fin_efficiency_convective_tip(ml: _Num, tip_parameter: _Num) -> UncertainEstimate: ...
@overload
def pin_fin_efficiency_convective_tip_f32(ml: _Real, tip_parameter: _Real) -> Estimate: ...
@overload
def pin_fin_efficiency_convective_tip_f32(ml: _Num, tip_parameter: _Num) -> UncertainEstimate: ...
@overload
def corrected_fin_length(length: _Real, area_over_perimeter: _Real) -> Estimate: ...
@overload
def corrected_fin_length(length: _Num, area_over_perimeter: _Num) -> UncertainEstimate: ...
@overload
def corrected_fin_length_f32(length: _Real, area_over_perimeter: _Real) -> Estimate: ...
@overload
def corrected_fin_length_f32(length: _Num, area_over_perimeter: _Num) -> UncertainEstimate: ...
@overload
def overall_surface_efficiency(
    fin_efficiency: _Real, fin_area: _Real, total_area: _Real
) -> Estimate: ...
@overload
def overall_surface_efficiency(
    fin_efficiency: _Num, fin_area: _Num, total_area: _Num
) -> UncertainEstimate: ...
@overload
def overall_surface_efficiency_f32(
    fin_efficiency: _Real, fin_area: _Real, total_area: _Real
) -> Estimate: ...
@overload
def overall_surface_efficiency_f32(
    fin_efficiency: _Num, fin_area: _Num, total_area: _Num
) -> UncertainEstimate: ...
@overload
def annular_fin_efficiency_adiabatic_tip(inner_mr: _Real, outer_mr: _Real) -> Estimate: ...
@overload
def annular_fin_efficiency_adiabatic_tip(inner_mr: _Num, outer_mr: _Num) -> UncertainEstimate: ...
@overload
def annular_fin_efficiency_adiabatic_tip_f32(inner_mr: _Real, outer_mr: _Real) -> Estimate: ...
@overload
def annular_fin_efficiency_adiabatic_tip_f32(
    inner_mr: _Num, outer_mr: _Num
) -> UncertainEstimate: ...
@overload
def annular_fin_efficiency_convective_tip(
    inner_mr: _Real, outer_mr: _Real, tip_parameter: _Real
) -> Estimate: ...
@overload
def annular_fin_efficiency_convective_tip(
    inner_mr: _Num, outer_mr: _Num, tip_parameter: _Num
) -> UncertainEstimate: ...
@overload
def annular_fin_efficiency_convective_tip_f32(
    inner_mr: _Real, outer_mr: _Real, tip_parameter: _Real
) -> Estimate: ...
@overload
def annular_fin_efficiency_convective_tip_f32(
    inner_mr: _Num, outer_mr: _Num, tip_parameter: _Num
) -> UncertainEstimate: ...
@overload
def mixed_convection_nusselt(
    nu_forced: _Real, nu_natural: _Real, exponent: _Real, assisting: bool | int
) -> Estimate: ...
@overload
def mixed_convection_nusselt(
    nu_forced: _Num, nu_natural: _Num, exponent: _Num, assisting: bool | int
) -> UncertainEstimate: ...
@overload
def mixed_convection_nusselt_f32(
    nu_forced: _Real, nu_natural: _Real, exponent: _Real, assisting: bool | int
) -> Estimate: ...
@overload
def mixed_convection_nusselt_f32(
    nu_forced: _Num, nu_natural: _Num, exponent: _Num, assisting: bool | int
) -> UncertainEstimate: ...
@overload
def richardson_number(gr: _Real, re: _Real) -> Estimate: ...
@overload
def richardson_number(gr: _Num, re: _Num) -> UncertainEstimate: ...
@overload
def richardson_number_f32(gr: _Real, re: _Real) -> Estimate: ...
@overload
def richardson_number_f32(gr: _Num, re: _Num) -> UncertainEstimate: ...
@overload
def popiel_churchill_vertical_cylinder_nusselt(
    ra: _Real, pr: _Real, l_over_d: _Real
) -> Estimate: ...
@overload
def popiel_churchill_vertical_cylinder_nusselt(
    ra: _Num, pr: _Num, l_over_d: _Num
) -> UncertainEstimate: ...
@overload
def popiel_churchill_vertical_cylinder_nusselt_f32(
    ra: _Real, pr: _Real, l_over_d: _Real
) -> Estimate: ...
@overload
def popiel_churchill_vertical_cylinder_nusselt_f32(
    ra: _Num, pr: _Num, l_over_d: _Num
) -> UncertainEstimate: ...
@overload
def kuehn_goldstein_horizontal_cylinder_nusselt(ra: _Real, pr: _Real) -> Estimate: ...
@overload
def kuehn_goldstein_horizontal_cylinder_nusselt(ra: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def kuehn_goldstein_horizontal_cylinder_nusselt_f32(ra: _Real, pr: _Real) -> Estimate: ...
@overload
def kuehn_goldstein_horizontal_cylinder_nusselt_f32(ra: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def churchill_ozoe_heat_flux_local_nusselt(re: _Real, pr: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def churchill_ozoe_heat_flux_local_nusselt(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def churchill_ozoe_heat_flux_local_nusselt_f32(re: _Real, pr: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def churchill_ozoe_heat_flux_local_nusselt_f32(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def flat_plate_laminar_heat_flux_local_nusselt(re: _Real, pr: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def flat_plate_laminar_heat_flux_local_nusselt(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def flat_plate_laminar_heat_flux_local_nusselt_f32(re: _Real, pr: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def flat_plate_laminar_heat_flux_local_nusselt_f32(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def flat_plate_turbulent_heat_flux_local_nusselt(re: _Real, pr: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def flat_plate_turbulent_heat_flux_local_nusselt(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def flat_plate_turbulent_heat_flux_local_nusselt_f32(re: _Real, pr: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def flat_plate_turbulent_heat_flux_local_nusselt_f32(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def unheated_start_laminar_factor(xi_over_x: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def unheated_start_laminar_factor(xi_over_x: _Num) -> UncertainEstimate: ...
@overload
def unheated_start_laminar_factor_f32(xi_over_x: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def unheated_start_laminar_factor_f32(xi_over_x: _Num) -> UncertainEstimate: ...
@overload
def unheated_start_turbulent_factor(xi_over_x: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def unheated_start_turbulent_factor(xi_over_x: _Num) -> UncertainEstimate: ...
@overload
def unheated_start_turbulent_factor_f32(xi_over_x: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def unheated_start_turbulent_factor_f32(xi_over_x: _Num) -> UncertainEstimate: ...
@overload
def fand_cylinder_nusselt(re: _Real, pr: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def fand_cylinder_nusselt(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def fand_cylinder_nusselt_f32(re: _Real, pr: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def fand_cylinder_nusselt_f32(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def perkins_leppert_cylinder_nusselt(re: _Real, pr: _Real, viscosity_ratio: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def perkins_leppert_cylinder_nusselt(
    re: _Num, pr: _Num, viscosity_ratio: _Num
) -> UncertainEstimate: ...
@overload
def perkins_leppert_cylinder_nusselt_f32(  # pyright: ignore[reportOverlappingOverload]
    re: _Real, pr: _Real, viscosity_ratio: _Real
) -> Estimate: ...
@overload
def perkins_leppert_cylinder_nusselt_f32(
    re: _Num, pr: _Num, viscosity_ratio: _Num
) -> UncertainEstimate: ...
@overload
def sanitjai_goldstein_cylinder_nusselt(re: _Real, pr: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def sanitjai_goldstein_cylinder_nusselt(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def sanitjai_goldstein_cylinder_nusselt_f32(re: _Real, pr: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def sanitjai_goldstein_cylinder_nusselt_f32(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def colebrook_friction_factor(re: _Real, rel_roughness: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def colebrook_friction_factor(re: _Num, rel_roughness: _Num) -> UncertainEstimate: ...
@overload
def colebrook_friction_factor_f32(re: _Real, rel_roughness: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def colebrook_friction_factor_f32(re: _Num, rel_roughness: _Num) -> UncertainEstimate: ...
@overload
def haaland_friction_factor(re: _Real, rel_roughness: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def haaland_friction_factor(re: _Num, rel_roughness: _Num) -> UncertainEstimate: ...
@overload
def haaland_friction_factor_f32(re: _Real, rel_roughness: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def haaland_friction_factor_f32(re: _Num, rel_roughness: _Num) -> UncertainEstimate: ...
@overload
def swamee_jain_friction_factor(re: _Real, rel_roughness: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def swamee_jain_friction_factor(re: _Num, rel_roughness: _Num) -> UncertainEstimate: ...
@overload
def swamee_jain_friction_factor_f32(re: _Real, rel_roughness: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def swamee_jain_friction_factor_f32(re: _Num, rel_roughness: _Num) -> UncertainEstimate: ...
@overload
def lyon_nusselt(pe: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def lyon_nusselt(pe: _Num) -> UncertainEstimate: ...
@overload
def lyon_nusselt_f32(pe: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def lyon_nusselt_f32(pe: _Num) -> UncertainEstimate: ...
@overload
def seban_shimazaki_nusselt(pe: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def seban_shimazaki_nusselt(pe: _Num) -> UncertainEstimate: ...
@overload
def seban_shimazaki_nusselt_f32(pe: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def seban_shimazaki_nusselt_f32(pe: _Num) -> UncertainEstimate: ...
@overload
def skupinski_nusselt(pe: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def skupinski_nusselt(pe: _Num) -> UncertainEstimate: ...
@overload
def skupinski_nusselt_f32(pe: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def skupinski_nusselt_f32(pe: _Num) -> UncertainEstimate: ...
@overload
def vdi_laminar_mean_nusselt_t(re: _Real, pr: _Real, d_over_l: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def vdi_laminar_mean_nusselt_t(re: _Num, pr: _Num, d_over_l: _Num) -> UncertainEstimate: ...
@overload
def vdi_laminar_mean_nusselt_t_f32(re: _Real, pr: _Real, d_over_l: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def vdi_laminar_mean_nusselt_t_f32(re: _Num, pr: _Num, d_over_l: _Num) -> UncertainEstimate: ...
@overload
def shah_entry_mean_nusselt_t(re: _Real, pr: _Real, d_over_l: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def shah_entry_mean_nusselt_t(re: _Num, pr: _Num, d_over_l: _Num) -> UncertainEstimate: ...
@overload
def shah_entry_mean_nusselt_t_f32(re: _Real, pr: _Real, d_over_l: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def shah_entry_mean_nusselt_t_f32(re: _Num, pr: _Num, d_over_l: _Num) -> UncertainEstimate: ...
@overload
def shah_london_rectangular_nusselt_t(aspect: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def shah_london_rectangular_nusselt_t(aspect: _Num) -> UncertainEstimate: ...
@overload
def shah_london_rectangular_nusselt_t_f32(aspect: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def shah_london_rectangular_nusselt_t_f32(aspect: _Num) -> UncertainEstimate: ...
@overload
def shah_london_rectangular_nusselt_h1(aspect: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def shah_london_rectangular_nusselt_h1(aspect: _Num) -> UncertainEstimate: ...
@overload
def shah_london_rectangular_nusselt_h1_f32(aspect: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def shah_london_rectangular_nusselt_h1_f32(aspect: _Num) -> UncertainEstimate: ...
@overload
def rectangular_hydraulic_diameter(width: _Real, height: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def rectangular_hydraulic_diameter(width: _Num, height: _Num) -> UncertainEstimate: ...
@overload
def rectangular_hydraulic_diameter_f32(width: _Real, height: _Real) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def rectangular_hydraulic_diameter_f32(width: _Num, height: _Num) -> UncertainEstimate: ...
def rohsenow_heat_flux(
    rl: _Real,
    rv: _Real,
    ml: _Real,
    kl: _Real,
    cpl: _Real,
    hfg: _Real,
    st: _Real,
    g: _Real,
    csf: _Real,
    n: _Real,
    delta_t: _Real,
) -> Estimate: ...
def rohsenow_excess_temperature(
    rl: _Real,
    rv: _Real,
    ml: _Real,
    kl: _Real,
    cpl: _Real,
    hfg: _Real,
    st: _Real,
    g: _Real,
    csf: _Real,
    n: _Real,
    heat_flux: _Real,
) -> Estimate: ...
def zuber_critical_heat_flux(
    rl: _Real,
    rv: _Real,
    ml: _Real,
    kl: _Real,
    cpl: _Real,
    hfg: _Real,
    st: _Real,
    g: _Real,
    constant: _Real,
) -> Estimate: ...
def nusselt_film_thickness(
    rl: _Real,
    rv: _Real,
    ml: _Real,
    kl: _Real,
    cpl: _Real,
    hfg: _Real,
    st: _Real,
    g: _Real,
    x: _Real,
    delta_t: _Real,
) -> Estimate: ...
def nusselt_film_local_coefficient(
    rl: _Real,
    rv: _Real,
    ml: _Real,
    kl: _Real,
    cpl: _Real,
    hfg: _Real,
    st: _Real,
    g: _Real,
    x: _Real,
    delta_t: _Real,
) -> Estimate: ...
def nusselt_film_condensation_plate(
    rl: _Real,
    rv: _Real,
    ml: _Real,
    kl: _Real,
    cpl: _Real,
    hfg: _Real,
    st: _Real,
    g: _Real,
    length: _Real,
    delta_t: _Real,
) -> Estimate: ...
def condensate_flow_per_width(
    mean_coefficient: _Real, delta_t: _Real, length: _Real, latent_heat: _Real
) -> Estimate: ...
def film_reynolds_number(flow: _Real, liquid_viscosity: _Real) -> Estimate: ...
def inclined_plate_gravity(g: _Real, angle: _Real) -> Estimate: ...
def zuber_large_plate_constant() -> Estimate: ...
def rohsenow_heat_flux_f32(
    rl: _Real,
    rv: _Real,
    ml: _Real,
    kl: _Real,
    cpl: _Real,
    hfg: _Real,
    st: _Real,
    g: _Real,
    csf: _Real,
    n: _Real,
    delta_t: _Real,
) -> Estimate: ...
def rohsenow_excess_temperature_f32(
    rl: _Real,
    rv: _Real,
    ml: _Real,
    kl: _Real,
    cpl: _Real,
    hfg: _Real,
    st: _Real,
    g: _Real,
    csf: _Real,
    n: _Real,
    heat_flux: _Real,
) -> Estimate: ...
def zuber_critical_heat_flux_f32(
    rl: _Real,
    rv: _Real,
    ml: _Real,
    kl: _Real,
    cpl: _Real,
    hfg: _Real,
    st: _Real,
    g: _Real,
    constant: _Real,
) -> Estimate: ...
def nusselt_film_thickness_f32(
    rl: _Real,
    rv: _Real,
    ml: _Real,
    kl: _Real,
    cpl: _Real,
    hfg: _Real,
    st: _Real,
    g: _Real,
    x: _Real,
    delta_t: _Real,
) -> Estimate: ...
def nusselt_film_local_coefficient_f32(
    rl: _Real,
    rv: _Real,
    ml: _Real,
    kl: _Real,
    cpl: _Real,
    hfg: _Real,
    st: _Real,
    g: _Real,
    x: _Real,
    delta_t: _Real,
) -> Estimate: ...
def nusselt_film_condensation_plate_f32(
    rl: _Real,
    rv: _Real,
    ml: _Real,
    kl: _Real,
    cpl: _Real,
    hfg: _Real,
    st: _Real,
    g: _Real,
    length: _Real,
    delta_t: _Real,
) -> Estimate: ...
def condensate_flow_per_width_f32(
    mean_coefficient: _Real, delta_t: _Real, length: _Real, latent_heat: _Real
) -> Estimate: ...
def film_reynolds_number_f32(flow: _Real, liquid_viscosity: _Real) -> Estimate: ...
def inclined_plate_gravity_f32(g: _Real, angle: _Real) -> Estimate: ...
def zuber_large_plate_constant_f32() -> Estimate: ...

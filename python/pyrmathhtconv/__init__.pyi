# Copyright (c) 2026 Kevin J. Rice
from typing import Protocol, TypeAlias, overload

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
FUNCTIONS: tuple[str, ...]

class Measured(Protocol):
    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...

_Num: TypeAlias = float | Measured

@overload
def dittus_boelter_nusselt(re: float, pr: float, heat_flow: HeatFlow | int) -> Estimate: ...
@overload
def dittus_boelter_nusselt(re: _Num, pr: _Num, heat_flow: HeatFlow | int) -> UncertainEstimate: ...
@overload
def dittus_boelter_nusselt_f32(re: float, pr: float, heat_flow: HeatFlow | int) -> Estimate: ...
@overload
def dittus_boelter_nusselt_f32(
    re: _Num, pr: _Num, heat_flow: HeatFlow | int
) -> UncertainEstimate: ...
@overload
def gnielinski_nusselt(re: float, pr: float, fd: float) -> Estimate: ...
@overload
def gnielinski_nusselt(re: _Num, pr: _Num, fd: _Num) -> UncertainEstimate: ...
@overload
def gnielinski_nusselt_f32(re: float, pr: float, fd: float) -> Estimate: ...
@overload
def gnielinski_nusselt_f32(re: _Num, pr: _Num, fd: _Num) -> UncertainEstimate: ...
@overload
def petukhov_friction_factor(re: float) -> Estimate: ...
@overload
def petukhov_friction_factor(re: _Num) -> UncertainEstimate: ...
@overload
def petukhov_friction_factor_f32(re: float) -> Estimate: ...
@overload
def petukhov_friction_factor_f32(re: _Num) -> UncertainEstimate: ...
@overload
def sieder_tate_turbulent_nusselt(re: float, pr: float, viscosity_ratio: float) -> Estimate: ...
@overload
def sieder_tate_turbulent_nusselt(
    re: _Num, pr: _Num, viscosity_ratio: _Num
) -> UncertainEstimate: ...
@overload
def sieder_tate_turbulent_nusselt_f32(re: float, pr: float, viscosity_ratio: float) -> Estimate: ...
@overload
def sieder_tate_turbulent_nusselt_f32(
    re: _Num, pr: _Num, viscosity_ratio: _Num
) -> UncertainEstimate: ...
@overload
def colburn_nusselt(re: float, pr: float) -> Estimate: ...
@overload
def colburn_nusselt(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def colburn_nusselt_f32(re: float, pr: float) -> Estimate: ...
@overload
def colburn_nusselt_f32(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def petukhov_nusselt(re: float, pr: float, fd: float) -> Estimate: ...
@overload
def petukhov_nusselt(re: _Num, pr: _Num, fd: _Num) -> UncertainEstimate: ...
@overload
def petukhov_nusselt_f32(re: float, pr: float, fd: float) -> Estimate: ...
@overload
def petukhov_nusselt_f32(re: _Num, pr: _Num, fd: _Num) -> UncertainEstimate: ...
@overload
def hausen_nusselt(re: float, pr: float, d_over_l: float) -> Estimate: ...
@overload
def hausen_nusselt(re: _Num, pr: _Num, d_over_l: _Num) -> UncertainEstimate: ...
@overload
def hausen_nusselt_f32(re: float, pr: float, d_over_l: float) -> Estimate: ...
@overload
def hausen_nusselt_f32(re: _Num, pr: _Num, d_over_l: _Num) -> UncertainEstimate: ...
@overload
def sieder_tate_laminar_nusselt(
    re: float, pr: float, d_over_l: float, viscosity_ratio: float
) -> Estimate: ...
@overload
def sieder_tate_laminar_nusselt(
    re: _Num, pr: _Num, d_over_l: _Num, viscosity_ratio: _Num
) -> UncertainEstimate: ...
@overload
def sieder_tate_laminar_nusselt_f32(
    re: float, pr: float, d_over_l: float, viscosity_ratio: float
) -> Estimate: ...
@overload
def sieder_tate_laminar_nusselt_f32(
    re: _Num, pr: _Num, d_over_l: _Num, viscosity_ratio: _Num
) -> UncertainEstimate: ...
@overload
def flat_plate_laminar_local_nusselt(re: float, pr: float) -> Estimate: ...
@overload
def flat_plate_laminar_local_nusselt(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def flat_plate_laminar_local_nusselt_f32(re: float, pr: float) -> Estimate: ...
@overload
def flat_plate_laminar_local_nusselt_f32(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def flat_plate_laminar_average_nusselt(re: float, pr: float) -> Estimate: ...
@overload
def flat_plate_laminar_average_nusselt(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def flat_plate_laminar_average_nusselt_f32(re: float, pr: float) -> Estimate: ...
@overload
def flat_plate_laminar_average_nusselt_f32(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def flat_plate_turbulent_local_nusselt(re: float, pr: float) -> Estimate: ...
@overload
def flat_plate_turbulent_local_nusselt(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def flat_plate_turbulent_local_nusselt_f32(re: float, pr: float) -> Estimate: ...
@overload
def flat_plate_turbulent_local_nusselt_f32(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def flat_plate_mixed_average_nusselt(re: float, pr: float, re_c: float) -> Estimate: ...
@overload
def flat_plate_mixed_average_nusselt(re: _Num, pr: _Num, re_c: _Num) -> UncertainEstimate: ...
@overload
def flat_plate_mixed_average_nusselt_f32(re: float, pr: float, re_c: float) -> Estimate: ...
@overload
def flat_plate_mixed_average_nusselt_f32(re: _Num, pr: _Num, re_c: _Num) -> UncertainEstimate: ...
@overload
def churchill_ozoe_flat_plate_local_nusselt(re: float, pr: float) -> Estimate: ...
@overload
def churchill_ozoe_flat_plate_local_nusselt(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def churchill_ozoe_flat_plate_local_nusselt_f32(re: float, pr: float) -> Estimate: ...
@overload
def churchill_ozoe_flat_plate_local_nusselt_f32(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def churchill_bernstein_cylinder_nusselt(re: float, pr: float) -> Estimate: ...
@overload
def churchill_bernstein_cylinder_nusselt(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def churchill_bernstein_cylinder_nusselt_f32(re: float, pr: float) -> Estimate: ...
@overload
def churchill_bernstein_cylinder_nusselt_f32(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def zukauskas_cylinder_nusselt(re: float, pr: float, pr_wall: float) -> Estimate: ...
@overload
def zukauskas_cylinder_nusselt(re: _Num, pr: _Num, pr_wall: _Num) -> UncertainEstimate: ...
@overload
def zukauskas_cylinder_nusselt_f32(re: float, pr: float, pr_wall: float) -> Estimate: ...
@overload
def zukauskas_cylinder_nusselt_f32(re: _Num, pr: _Num, pr_wall: _Num) -> UncertainEstimate: ...
@overload
def whitaker_sphere_nusselt(re: float, pr: float, viscosity_ratio: float) -> Estimate: ...
@overload
def whitaker_sphere_nusselt(re: _Num, pr: _Num, viscosity_ratio: _Num) -> UncertainEstimate: ...
@overload
def whitaker_sphere_nusselt_f32(re: float, pr: float, viscosity_ratio: float) -> Estimate: ...
@overload
def whitaker_sphere_nusselt_f32(re: _Num, pr: _Num, viscosity_ratio: _Num) -> UncertainEstimate: ...
@overload
def churchill_chu_vertical_plate_nusselt(ra: float, pr: float) -> Estimate: ...
@overload
def churchill_chu_vertical_plate_nusselt(ra: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def churchill_chu_vertical_plate_nusselt_f32(ra: float, pr: float) -> Estimate: ...
@overload
def churchill_chu_vertical_plate_nusselt_f32(ra: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def churchill_chu_vertical_plate_laminar_nusselt(ra: float, pr: float) -> Estimate: ...
@overload
def churchill_chu_vertical_plate_laminar_nusselt(ra: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def churchill_chu_vertical_plate_laminar_nusselt_f32(ra: float, pr: float) -> Estimate: ...
@overload
def churchill_chu_vertical_plate_laminar_nusselt_f32(ra: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def churchill_chu_horizontal_cylinder_nusselt(ra: float, pr: float) -> Estimate: ...
@overload
def churchill_chu_horizontal_cylinder_nusselt(ra: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def churchill_chu_horizontal_cylinder_nusselt_f32(ra: float, pr: float) -> Estimate: ...
@overload
def churchill_chu_horizontal_cylinder_nusselt_f32(ra: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def churchill_sphere_natural_nusselt(ra: float, pr: float) -> Estimate: ...
@overload
def churchill_sphere_natural_nusselt(ra: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def churchill_sphere_natural_nusselt_f32(ra: float, pr: float) -> Estimate: ...
@overload
def churchill_sphere_natural_nusselt_f32(ra: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def horizontal_plate_upper_hot_nusselt(ra: float) -> Estimate: ...
@overload
def horizontal_plate_upper_hot_nusselt(ra: _Num) -> UncertainEstimate: ...
@overload
def horizontal_plate_upper_hot_nusselt_f32(ra: float) -> Estimate: ...
@overload
def horizontal_plate_upper_hot_nusselt_f32(ra: _Num) -> UncertainEstimate: ...
@overload
def horizontal_plate_lower_hot_nusselt(ra: float) -> Estimate: ...
@overload
def horizontal_plate_lower_hot_nusselt(ra: _Num) -> UncertainEstimate: ...
@overload
def horizontal_plate_lower_hot_nusselt_f32(ra: float) -> Estimate: ...
@overload
def horizontal_plate_lower_hot_nusselt_f32(ra: _Num) -> UncertainEstimate: ...
@overload
def hollands_horizontal_enclosure_nusselt(ra: float) -> Estimate: ...
@overload
def hollands_horizontal_enclosure_nusselt(ra: _Num) -> UncertainEstimate: ...
@overload
def hollands_horizontal_enclosure_nusselt_f32(ra: float) -> Estimate: ...
@overload
def hollands_horizontal_enclosure_nusselt_f32(ra: _Num) -> UncertainEstimate: ...
@overload
def globe_dropkin_horizontal_enclosure_nusselt(ra: float, pr: float) -> Estimate: ...
@overload
def globe_dropkin_horizontal_enclosure_nusselt(ra: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def globe_dropkin_horizontal_enclosure_nusselt_f32(ra: float, pr: float) -> Estimate: ...
@overload
def globe_dropkin_horizontal_enclosure_nusselt_f32(ra: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def catton_vertical_enclosure_nusselt(ra: float, pr: float, h_over_l: float) -> Estimate: ...
@overload
def catton_vertical_enclosure_nusselt(ra: _Num, pr: _Num, h_over_l: _Num) -> UncertainEstimate: ...
@overload
def catton_vertical_enclosure_nusselt_f32(ra: float, pr: float, h_over_l: float) -> Estimate: ...
@overload
def catton_vertical_enclosure_nusselt_f32(
    ra: _Num, pr: _Num, h_over_l: _Num
) -> UncertainEstimate: ...
@overload
def macgregor_emery_vertical_enclosure_nusselt(
    ra: float, pr: float, h_over_l: float
) -> Estimate: ...
@overload
def macgregor_emery_vertical_enclosure_nusselt(
    ra: _Num, pr: _Num, h_over_l: _Num
) -> UncertainEstimate: ...
@overload
def macgregor_emery_vertical_enclosure_nusselt_f32(
    ra: float, pr: float, h_over_l: float
) -> Estimate: ...
@overload
def macgregor_emery_vertical_enclosure_nusselt_f32(
    ra: _Num, pr: _Num, h_over_l: _Num
) -> UncertainEstimate: ...
@overload
def concentric_cylinders_conductivity_ratio(
    ra: float, pr: float, diameter_ratio: float
) -> Estimate: ...
@overload
def concentric_cylinders_conductivity_ratio(
    ra: _Num, pr: _Num, diameter_ratio: _Num
) -> UncertainEstimate: ...
@overload
def concentric_cylinders_conductivity_ratio_f32(
    ra: float, pr: float, diameter_ratio: float
) -> Estimate: ...
@overload
def concentric_cylinders_conductivity_ratio_f32(
    ra: _Num, pr: _Num, diameter_ratio: _Num
) -> UncertainEstimate: ...
@overload
def concentric_spheres_conductivity_ratio(
    ra: float, pr: float, diameter_ratio: float
) -> Estimate: ...
@overload
def concentric_spheres_conductivity_ratio(
    ra: _Num, pr: _Num, diameter_ratio: _Num
) -> UncertainEstimate: ...
@overload
def concentric_spheres_conductivity_ratio_f32(
    ra: float, pr: float, diameter_ratio: float
) -> Estimate: ...
@overload
def concentric_spheres_conductivity_ratio_f32(
    ra: _Num, pr: _Num, diameter_ratio: _Num
) -> UncertainEstimate: ...
@overload
def zukauskas_tube_bank_nusselt(
    layout: TubeLayout | int, re: float, pr: float, pr_wall: float, st_over_sl: float
) -> Estimate: ...
@overload
def zukauskas_tube_bank_nusselt(
    layout: TubeLayout | int, re: _Num, pr: _Num, pr_wall: _Num, st_over_sl: _Num
) -> UncertainEstimate: ...
@overload
def zukauskas_tube_bank_nusselt_f32(
    layout: TubeLayout | int, re: float, pr: float, pr_wall: float, st_over_sl: float
) -> Estimate: ...
@overload
def zukauskas_tube_bank_nusselt_f32(
    layout: TubeLayout | int, re: _Num, pr: _Num, pr_wall: _Num, st_over_sl: _Num
) -> UncertainEstimate: ...
def zukauskas_row_correction(layout: TubeLayout | int, rows: int) -> Estimate: ...
def zukauskas_row_correction_f32(layout: TubeLayout | int, rows: int) -> Estimate: ...
@overload
def tube_bank_max_velocity_ratio(
    layout: TubeLayout | int, st_over_d: float, sl_over_d: float
) -> Estimate: ...
@overload
def tube_bank_max_velocity_ratio(
    layout: TubeLayout | int, st_over_d: _Num, sl_over_d: _Num
) -> UncertainEstimate: ...
@overload
def tube_bank_max_velocity_ratio_f32(
    layout: TubeLayout | int, st_over_d: float, sl_over_d: float
) -> Estimate: ...
@overload
def tube_bank_max_velocity_ratio_f32(
    layout: TubeLayout | int, st_over_d: _Num, sl_over_d: _Num
) -> UncertainEstimate: ...
@overload
def straight_fin_efficiency_adiabatic_tip(ml: float) -> Estimate: ...
@overload
def straight_fin_efficiency_adiabatic_tip(ml: _Num) -> UncertainEstimate: ...
@overload
def straight_fin_efficiency_adiabatic_tip_f32(ml: float) -> Estimate: ...
@overload
def straight_fin_efficiency_adiabatic_tip_f32(ml: _Num) -> UncertainEstimate: ...
@overload
def straight_fin_efficiency_convective_tip(ml: float, tip_parameter: float) -> Estimate: ...
@overload
def straight_fin_efficiency_convective_tip(ml: _Num, tip_parameter: _Num) -> UncertainEstimate: ...
@overload
def straight_fin_efficiency_convective_tip_f32(ml: float, tip_parameter: float) -> Estimate: ...
@overload
def straight_fin_efficiency_convective_tip_f32(
    ml: _Num, tip_parameter: _Num
) -> UncertainEstimate: ...
@overload
def pin_fin_efficiency_adiabatic_tip(ml: float) -> Estimate: ...
@overload
def pin_fin_efficiency_adiabatic_tip(ml: _Num) -> UncertainEstimate: ...
@overload
def pin_fin_efficiency_adiabatic_tip_f32(ml: float) -> Estimate: ...
@overload
def pin_fin_efficiency_adiabatic_tip_f32(ml: _Num) -> UncertainEstimate: ...
@overload
def pin_fin_efficiency_convective_tip(ml: float, tip_parameter: float) -> Estimate: ...
@overload
def pin_fin_efficiency_convective_tip(ml: _Num, tip_parameter: _Num) -> UncertainEstimate: ...
@overload
def pin_fin_efficiency_convective_tip_f32(ml: float, tip_parameter: float) -> Estimate: ...
@overload
def pin_fin_efficiency_convective_tip_f32(ml: _Num, tip_parameter: _Num) -> UncertainEstimate: ...
@overload
def corrected_fin_length(length: float, area_over_perimeter: float) -> Estimate: ...
@overload
def corrected_fin_length(length: _Num, area_over_perimeter: _Num) -> UncertainEstimate: ...
@overload
def corrected_fin_length_f32(length: float, area_over_perimeter: float) -> Estimate: ...
@overload
def corrected_fin_length_f32(length: _Num, area_over_perimeter: _Num) -> UncertainEstimate: ...
@overload
def overall_surface_efficiency(
    fin_efficiency: float, fin_area: float, total_area: float
) -> Estimate: ...
@overload
def overall_surface_efficiency(
    fin_efficiency: _Num, fin_area: _Num, total_area: _Num
) -> UncertainEstimate: ...
@overload
def overall_surface_efficiency_f32(
    fin_efficiency: float, fin_area: float, total_area: float
) -> Estimate: ...
@overload
def overall_surface_efficiency_f32(
    fin_efficiency: _Num, fin_area: _Num, total_area: _Num
) -> UncertainEstimate: ...
@overload
def annular_fin_efficiency_adiabatic_tip(inner_mr: float, outer_mr: float) -> Estimate: ...
@overload
def annular_fin_efficiency_adiabatic_tip(inner_mr: _Num, outer_mr: _Num) -> UncertainEstimate: ...
@overload
def annular_fin_efficiency_adiabatic_tip_f32(inner_mr: float, outer_mr: float) -> Estimate: ...
@overload
def annular_fin_efficiency_adiabatic_tip_f32(
    inner_mr: _Num, outer_mr: _Num
) -> UncertainEstimate: ...
@overload
def annular_fin_efficiency_convective_tip(
    inner_mr: float, outer_mr: float, tip_parameter: float
) -> Estimate: ...
@overload
def annular_fin_efficiency_convective_tip(
    inner_mr: _Num, outer_mr: _Num, tip_parameter: _Num
) -> UncertainEstimate: ...
@overload
def annular_fin_efficiency_convective_tip_f32(
    inner_mr: float, outer_mr: float, tip_parameter: float
) -> Estimate: ...
@overload
def annular_fin_efficiency_convective_tip_f32(
    inner_mr: _Num, outer_mr: _Num, tip_parameter: _Num
) -> UncertainEstimate: ...
@overload
def mixed_convection_nusselt(
    nu_forced: float, nu_natural: float, exponent: float, assisting: bool | int
) -> Estimate: ...
@overload
def mixed_convection_nusselt(
    nu_forced: _Num, nu_natural: _Num, exponent: _Num, assisting: bool | int
) -> UncertainEstimate: ...
@overload
def mixed_convection_nusselt_f32(
    nu_forced: float, nu_natural: float, exponent: float, assisting: bool | int
) -> Estimate: ...
@overload
def mixed_convection_nusselt_f32(
    nu_forced: _Num, nu_natural: _Num, exponent: _Num, assisting: bool | int
) -> UncertainEstimate: ...
@overload
def richardson_number(gr: float, re: float) -> Estimate: ...
@overload
def richardson_number(gr: _Num, re: _Num) -> UncertainEstimate: ...
@overload
def richardson_number_f32(gr: float, re: float) -> Estimate: ...
@overload
def richardson_number_f32(gr: _Num, re: _Num) -> UncertainEstimate: ...
@overload
def popiel_churchill_vertical_cylinder_nusselt(
    ra: float, pr: float, l_over_d: float
) -> Estimate: ...
@overload
def popiel_churchill_vertical_cylinder_nusselt(
    ra: _Num, pr: _Num, l_over_d: _Num
) -> UncertainEstimate: ...
@overload
def popiel_churchill_vertical_cylinder_nusselt_f32(
    ra: float, pr: float, l_over_d: float
) -> Estimate: ...
@overload
def popiel_churchill_vertical_cylinder_nusselt_f32(
    ra: _Num, pr: _Num, l_over_d: _Num
) -> UncertainEstimate: ...
@overload
def kuehn_goldstein_horizontal_cylinder_nusselt(ra: float, pr: float) -> Estimate: ...
@overload
def kuehn_goldstein_horizontal_cylinder_nusselt(ra: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def kuehn_goldstein_horizontal_cylinder_nusselt_f32(ra: float, pr: float) -> Estimate: ...
@overload
def kuehn_goldstein_horizontal_cylinder_nusselt_f32(ra: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def churchill_ozoe_heat_flux_local_nusselt(re: float, pr: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def churchill_ozoe_heat_flux_local_nusselt(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def churchill_ozoe_heat_flux_local_nusselt_f32(re: float, pr: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def churchill_ozoe_heat_flux_local_nusselt_f32(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def flat_plate_laminar_heat_flux_local_nusselt(re: float, pr: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def flat_plate_laminar_heat_flux_local_nusselt(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def flat_plate_laminar_heat_flux_local_nusselt_f32(re: float, pr: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def flat_plate_laminar_heat_flux_local_nusselt_f32(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def flat_plate_turbulent_heat_flux_local_nusselt(re: float, pr: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def flat_plate_turbulent_heat_flux_local_nusselt(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def flat_plate_turbulent_heat_flux_local_nusselt_f32(re: float, pr: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def flat_plate_turbulent_heat_flux_local_nusselt_f32(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def unheated_start_laminar_factor(xi_over_x: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def unheated_start_laminar_factor(xi_over_x: _Num) -> UncertainEstimate: ...
@overload
def unheated_start_laminar_factor_f32(xi_over_x: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def unheated_start_laminar_factor_f32(xi_over_x: _Num) -> UncertainEstimate: ...
@overload
def unheated_start_turbulent_factor(xi_over_x: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def unheated_start_turbulent_factor(xi_over_x: _Num) -> UncertainEstimate: ...
@overload
def unheated_start_turbulent_factor_f32(xi_over_x: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def unheated_start_turbulent_factor_f32(xi_over_x: _Num) -> UncertainEstimate: ...
@overload
def fand_cylinder_nusselt(re: float, pr: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def fand_cylinder_nusselt(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def fand_cylinder_nusselt_f32(re: float, pr: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def fand_cylinder_nusselt_f32(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def perkins_leppert_cylinder_nusselt(re: float, pr: float, viscosity_ratio: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def perkins_leppert_cylinder_nusselt(
    re: _Num, pr: _Num, viscosity_ratio: _Num
) -> UncertainEstimate: ...
@overload
def perkins_leppert_cylinder_nusselt_f32(  # pyright: ignore[reportOverlappingOverload]
    re: float, pr: float, viscosity_ratio: float
) -> Estimate: ...
@overload
def perkins_leppert_cylinder_nusselt_f32(
    re: _Num, pr: _Num, viscosity_ratio: _Num
) -> UncertainEstimate: ...
@overload
def sanitjai_goldstein_cylinder_nusselt(re: float, pr: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def sanitjai_goldstein_cylinder_nusselt(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def sanitjai_goldstein_cylinder_nusselt_f32(re: float, pr: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def sanitjai_goldstein_cylinder_nusselt_f32(re: _Num, pr: _Num) -> UncertainEstimate: ...
@overload
def colebrook_friction_factor(re: float, rel_roughness: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def colebrook_friction_factor(re: _Num, rel_roughness: _Num) -> UncertainEstimate: ...
@overload
def colebrook_friction_factor_f32(re: float, rel_roughness: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def colebrook_friction_factor_f32(re: _Num, rel_roughness: _Num) -> UncertainEstimate: ...
@overload
def haaland_friction_factor(re: float, rel_roughness: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def haaland_friction_factor(re: _Num, rel_roughness: _Num) -> UncertainEstimate: ...
@overload
def haaland_friction_factor_f32(re: float, rel_roughness: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def haaland_friction_factor_f32(re: _Num, rel_roughness: _Num) -> UncertainEstimate: ...
@overload
def swamee_jain_friction_factor(re: float, rel_roughness: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def swamee_jain_friction_factor(re: _Num, rel_roughness: _Num) -> UncertainEstimate: ...
@overload
def swamee_jain_friction_factor_f32(re: float, rel_roughness: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def swamee_jain_friction_factor_f32(re: _Num, rel_roughness: _Num) -> UncertainEstimate: ...
@overload
def lyon_nusselt(pe: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def lyon_nusselt(pe: _Num) -> UncertainEstimate: ...
@overload
def lyon_nusselt_f32(pe: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def lyon_nusselt_f32(pe: _Num) -> UncertainEstimate: ...
@overload
def seban_shimazaki_nusselt(pe: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def seban_shimazaki_nusselt(pe: _Num) -> UncertainEstimate: ...
@overload
def seban_shimazaki_nusselt_f32(pe: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def seban_shimazaki_nusselt_f32(pe: _Num) -> UncertainEstimate: ...
@overload
def skupinski_nusselt(pe: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def skupinski_nusselt(pe: _Num) -> UncertainEstimate: ...
@overload
def skupinski_nusselt_f32(pe: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def skupinski_nusselt_f32(pe: _Num) -> UncertainEstimate: ...
@overload
def vdi_laminar_mean_nusselt_t(re: float, pr: float, d_over_l: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def vdi_laminar_mean_nusselt_t(re: _Num, pr: _Num, d_over_l: _Num) -> UncertainEstimate: ...
@overload
def vdi_laminar_mean_nusselt_t_f32(re: float, pr: float, d_over_l: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def vdi_laminar_mean_nusselt_t_f32(re: _Num, pr: _Num, d_over_l: _Num) -> UncertainEstimate: ...
@overload
def shah_entry_mean_nusselt_t(re: float, pr: float, d_over_l: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def shah_entry_mean_nusselt_t(re: _Num, pr: _Num, d_over_l: _Num) -> UncertainEstimate: ...
@overload
def shah_entry_mean_nusselt_t_f32(re: float, pr: float, d_over_l: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def shah_entry_mean_nusselt_t_f32(re: _Num, pr: _Num, d_over_l: _Num) -> UncertainEstimate: ...
@overload
def shah_london_rectangular_nusselt_t(aspect: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def shah_london_rectangular_nusselt_t(aspect: _Num) -> UncertainEstimate: ...
@overload
def shah_london_rectangular_nusselt_t_f32(aspect: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def shah_london_rectangular_nusselt_t_f32(aspect: _Num) -> UncertainEstimate: ...
@overload
def shah_london_rectangular_nusselt_h1(aspect: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def shah_london_rectangular_nusselt_h1(aspect: _Num) -> UncertainEstimate: ...
@overload
def shah_london_rectangular_nusselt_h1_f32(aspect: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def shah_london_rectangular_nusselt_h1_f32(aspect: _Num) -> UncertainEstimate: ...
@overload
def rectangular_hydraulic_diameter(width: float, height: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def rectangular_hydraulic_diameter(width: _Num, height: _Num) -> UncertainEstimate: ...
@overload
def rectangular_hydraulic_diameter_f32(width: float, height: float) -> Estimate: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def rectangular_hydraulic_diameter_f32(width: _Num, height: _Num) -> UncertainEstimate: ...
def rohsenow_heat_flux(
    rl: float,
    rv: float,
    ml: float,
    kl: float,
    cpl: float,
    hfg: float,
    st: float,
    g: float,
    csf: float,
    n: float,
    delta_t: float,
) -> Estimate: ...
def rohsenow_excess_temperature(
    rl: float,
    rv: float,
    ml: float,
    kl: float,
    cpl: float,
    hfg: float,
    st: float,
    g: float,
    csf: float,
    n: float,
    heat_flux: float,
) -> Estimate: ...
def zuber_critical_heat_flux(
    rl: float,
    rv: float,
    ml: float,
    kl: float,
    cpl: float,
    hfg: float,
    st: float,
    g: float,
    constant: float,
) -> Estimate: ...
def nusselt_film_thickness(
    rl: float,
    rv: float,
    ml: float,
    kl: float,
    cpl: float,
    hfg: float,
    st: float,
    g: float,
    x: float,
    delta_t: float,
) -> Estimate: ...
def nusselt_film_local_coefficient(
    rl: float,
    rv: float,
    ml: float,
    kl: float,
    cpl: float,
    hfg: float,
    st: float,
    g: float,
    x: float,
    delta_t: float,
) -> Estimate: ...
def nusselt_film_condensation_plate(
    rl: float,
    rv: float,
    ml: float,
    kl: float,
    cpl: float,
    hfg: float,
    st: float,
    g: float,
    length: float,
    delta_t: float,
) -> Estimate: ...
def condensate_flow_per_width(
    mean_coefficient: float, delta_t: float, length: float, latent_heat: float
) -> Estimate: ...
def film_reynolds_number(flow: float, liquid_viscosity: float) -> Estimate: ...
def inclined_plate_gravity(g: float, angle: float) -> Estimate: ...
def zuber_large_plate_constant() -> Estimate: ...
def rohsenow_heat_flux_f32(
    rl: float,
    rv: float,
    ml: float,
    kl: float,
    cpl: float,
    hfg: float,
    st: float,
    g: float,
    csf: float,
    n: float,
    delta_t: float,
) -> Estimate: ...
def rohsenow_excess_temperature_f32(
    rl: float,
    rv: float,
    ml: float,
    kl: float,
    cpl: float,
    hfg: float,
    st: float,
    g: float,
    csf: float,
    n: float,
    heat_flux: float,
) -> Estimate: ...
def zuber_critical_heat_flux_f32(
    rl: float,
    rv: float,
    ml: float,
    kl: float,
    cpl: float,
    hfg: float,
    st: float,
    g: float,
    constant: float,
) -> Estimate: ...
def nusselt_film_thickness_f32(
    rl: float,
    rv: float,
    ml: float,
    kl: float,
    cpl: float,
    hfg: float,
    st: float,
    g: float,
    x: float,
    delta_t: float,
) -> Estimate: ...
def nusselt_film_local_coefficient_f32(
    rl: float,
    rv: float,
    ml: float,
    kl: float,
    cpl: float,
    hfg: float,
    st: float,
    g: float,
    x: float,
    delta_t: float,
) -> Estimate: ...
def nusselt_film_condensation_plate_f32(
    rl: float,
    rv: float,
    ml: float,
    kl: float,
    cpl: float,
    hfg: float,
    st: float,
    g: float,
    length: float,
    delta_t: float,
) -> Estimate: ...
def condensate_flow_per_width_f32(
    mean_coefficient: float, delta_t: float, length: float, latent_heat: float
) -> Estimate: ...
def film_reynolds_number_f32(flow: float, liquid_viscosity: float) -> Estimate: ...
def inclined_plate_gravity_f32(g: float, angle: float) -> Estimate: ...
def zuber_large_plate_constant_f32() -> Estimate: ...

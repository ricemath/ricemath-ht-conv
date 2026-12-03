#!/usr/bin/env python3
"""Copyright (c) 2026 Kevin J. Rice. The C library example through Python ctypes."""

import sys

import ricemath_ht_conv as ht


def show(name: str, estimate: ht.Estimate) -> None:
    """Write a value and the example's range code in the C example's format."""
    code = int(estimate.out_of_range == "re")
    suffix = " re" if estimate.out_of_range == "re" else ""
    sys.stdout.write(f"{name} {estimate.value:.15g} {code}{suffix}\n")


show("dittus_boelter_to_fluid", ht.dittus_boelter_nusselt(1e5, 0.7, ht.HeatFlow.TO_FLUID))
show("dittus_boelter_from_fluid", ht.dittus_boelter_nusselt(1e5, 0.7, ht.HeatFlow.FROM_FLUID))
fd = ht.petukhov_friction_factor(1e4).value
show("gnielinski", ht.gnielinski_nusselt(1e4, 7.0, fd))
show("churchill_bernstein", ht.churchill_bernstein_cylinder_nusselt(1e4, 0.7))
show(
    "zukauskas_tube_bank",
    ht.zukauskas_tube_bank_nusselt(ht.TubeLayout.STAGGERED, 1e4, 0.7, 0.7, 1.0),
)
show("colburn_extrapolation", ht.colburn_nusselt(1e3, 0.7))
single = ht.dittus_boelter_nusselt_f32(1e5, 0.7, ht.HeatFlow.TO_FLUID)
sys.stdout.write(f"dittus_boelter_f32 {single.value:.6g} {int(single.out_of_range is not None)}\n")
try:
    ht.colburn_nusselt(-1.0, 0.7)
except ht.InvalidInputError as error:
    sys.stdout.write(f"colburn_error {error.status} {error.kind} {error.kind_name} {error.name}\n")

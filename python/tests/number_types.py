"""Copyright (c) 2026 Kevin J. Rice. Static checks of generated number-form hints."""

from fractions import Fraction
from typing import assert_type

import pyrmathhtconv as ht

assert_type(ht.FUNCTIONS, tuple[str, ...])


class Measurement:
    """A measured input with the public nominal and standard-deviation attributes."""

    nominal: float = 10000.0
    std_dev: float = 1.0


assert_type(ht.colburn_nusselt(10000.0, 0.7), ht.Estimate)
assert_type(ht.colburn_nusselt(10000, Fraction(7, 10)), ht.Estimate)
assert_type(ht.colburn_nusselt_f32(10000, Fraction(7, 10)), ht.Estimate)
assert_type(ht.colburn_nusselt(Measurement(), 0.7), ht.Estimate | ht.UncertainEstimate)
assert_type(ht.colburn_nusselt(10000.0, Measurement()), ht.Estimate | ht.UncertainEstimate)
assert_type(ht.colburn_nusselt_f32(Measurement(), 0.7), ht.Estimate | ht.UncertainEstimate)
assert_type(ht.zukauskas_row_correction(ht.TubeLayout.ALIGNED, 4), ht.Estimate)
assert_type(ht.zukauskas_row_correction_f32(ht.TubeLayout.ALIGNED, 4), ht.Estimate)

assert_type(ht.colburn_nusselt(Measurement().nominal, Measurement().std_dev), ht.Estimate)

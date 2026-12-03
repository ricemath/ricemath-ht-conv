"""Copyright (c) 2026 Kevin J. Rice. External and natural convection binding checks."""

import ricemath_ht_conv as ht
from test_internal_flow import require


def test_c_example() -> None:
    """Given C example inputs, Python returns the documented formatted values."""
    require(
        format(ht.churchill_bernstein_cylinder_nusselt(10000, 0.7).value, ".15g")
        == "53.32778867021"
    )

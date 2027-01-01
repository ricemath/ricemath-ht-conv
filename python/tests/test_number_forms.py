"""Copyright (c) 2026 Kevin J. Rice. Number dispatch and generated coverage."""

from fractions import Fraction

import pyrmathhtconv as ht
import pytest


def test_integer_not_representable_is_refused() -> None:
    """Given 2^53+1, when a rounded function runs, then it refuses loss of the integer."""
    with pytest.raises(ValueError, match="exact"):
        ht.petukhov_friction_factor(2**53 + 1)


def test_fraction_selects_ratio() -> None:
    """Given a Fraction, when a correlation runs, then it uses its rounded ratio form."""
    got = ht.petukhov_friction_factor(Fraction(100000))
    assert got == ht.petukhov_friction_factor(100000.0)


def test_boolean_real_is_refused() -> None:
    """Given a bool in a real argument, when called, then it is refused."""
    with pytest.raises(TypeError, match="bool"):
        ht.petukhov_friction_factor(re=True)

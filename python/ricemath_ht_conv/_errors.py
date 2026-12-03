# Copyright (c) 2026 Kevin J. Rice
"""Exceptions derived from each call's C error detail."""

from ._native import LIB, ErrorDetail


class HtconvError(Exception):
    """A C status with its argument position and core reason."""

    def __init__(self, status: int, detail: ErrorDetail) -> None:
        """Copy the error detail so subsequent calls cannot change it."""
        self.status = status
        self.kind = LIB.rm_htconv_error_kind(status)
        self.kind_name = LIB.rm_htconv_error_kind_name(status).decode()
        self.name = detail.field.decode()
        self.reason = detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(HtconvError, ValueError):
    """An input is outside the formula domain."""


class NoValueError(HtconvError, ArithmeticError):
    """The formula has no positive finite value."""


class OutOfRangeError(HtconvError, ArithmeticError):
    """The core returned a range error."""


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the exception corresponding to a nonzero C status.

    Raises:
        HtconvError: The native call failed, with a subclass for kinds 1 to 3.

    """
    if code:
        error = {1: InvalidInputError, 2: NoValueError, 3: OutOfRangeError}.get(
            LIB.rm_htconv_error_kind(code),
            HtconvError,
        )
        raise error(code, detail)

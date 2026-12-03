#!/usr/bin/env python3
"""Copyright (c) 2026 Kevin J. Rice. Concurrent calls retain serial bits and errors."""

import ctypes as ct
import struct
from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import ricemath_ht_conv as ht
from ricemath_ht_conv._native import LIB, NativeEstimate
from test_replay import FUNCTIONS, ReplayRow, read_results, require


def outcome(row: ReplayRow) -> tuple[object, ...]:
    """Capture serial or concurrent value bits, range name, or error identity."""
    function, integer_positions = FUNCTIONS[row.name]
    if row.precision == "f32":
        function = getattr(ht, function.__name__ + "_f32")
    args = list(row.args)
    for position in integer_positions:
        args[position] = int(args[position])
    try:
        estimate = function(*args)
    except ht.HtconvError as error:
        return type(error), error.status, error.name
    return struct.pack("<d", estimate.value), estimate.out_of_range


def test_threads_equal_serial_bits() -> None:
    """Given fixture calls, when eight threads repeat them, then serial bits agree."""
    time_limit = 20
    started = monotonic()
    rows, _ = read_results()
    serial = [outcome(row) for row in rows]
    # docs/c-api.md, "Output, pointers, panics and threads": the C library has no
    # state. Each package call makes its own estimate and detail structs, and
    # ctypes releases the Python lock during the C call.
    with ThreadPoolExecutor(max_workers=8) as pool:
        for _ in range(4):
            require(list(pool.map(outcome, rows)) == serial, "concurrent outcome differs")
    require(monotonic() - started < time_limit, "thread replay exceeded 20 seconds")


def failing_code() -> int:
    """Return only a failing worker call's code, with no detail storage."""
    out = NativeEstimate()
    return LIB.rm_htconv_colburn_nusselt(1e4, -1.0, ct.byref(out), None)


def test_error_code_survives_other_thread_and_call() -> None:
    """Given a worker failure, when another call fails, then its code still decodes."""
    with ThreadPoolExecutor(max_workers=1) as pool:
        code = pool.submit(failing_code).result()
    out = NativeEstimate()
    other = LIB.rm_htconv_colburn_nusselt(-1.0, 0.7, ct.byref(out), None)
    require(other != code, "failures must identify different arguments")
    require((LIB.rm_htconv_error_kind(other), (other >> 8) - 1) == (1, 0), "main code")
    require((LIB.rm_htconv_error_kind(code), (code >> 8) - 1) == (1, 1), "worker code")

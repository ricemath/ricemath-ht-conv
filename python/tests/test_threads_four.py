"""Copyright (c) 2026 Kevin J. Rice. Four threads keep serial bits; the GIL state is kept."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from test_replay import read_results, require
from test_threads import outcome


def test_four_threads_equal_serial_bits() -> None:
    """Given the replay rows, when four threads run them, then each result has the serial bits."""
    rows, _ = read_results()
    serial = [outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=4) as pool:
        futures = [pool.submit(lambda: [outcome(row) for row in rows]) for _ in range(4)]
        for future in futures:
            require(future.result() == serial, "four-thread outcome differs from one thread")


def test_import_keeps_gil_state() -> None:
    """Given a GIL off before the import, when the package is imported, then it stays off."""
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys\n"
                "check = getattr(sys, '_is_gil_enabled', None)\n"
                "before = check() if check else None\n"
                "import pyrmathhtconv\n"
                "if before is False:\n"
                "    assert check() is False, 'the import turned the GIL on'\n"
            ),
        ],
        capture_output=True,
        text=True,
        check=False,
        timeout=30,
    )
    require(result.returncode == 0, result.stderr)

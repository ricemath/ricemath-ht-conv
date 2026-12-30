"""Copyright (c) 2026 Kevin J. Rice. The package import does not turn the GIL on."""

import json
import os
import subprocess
import sys
import sysconfig
from pathlib import Path

from gil_probe import compare

ROOT = Path(__file__).resolve().parents[2]
FREE_THREADED = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_import_keeps_the_lock_state() -> None:
    """Given a fresh process, when the package is imported, then the lock state does not change."""
    done = subprocess.run(
        [sys.executable, "python/tests/gil_probe.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        env=os.environ,
    )
    before, after = json.loads(done.stdout.strip().splitlines()[-1])
    assert compare(before=before, after=after, free_threaded=FREE_THREADED)
    if FREE_THREADED:
        assert before is False
        assert after is False


def test_compare_finds_a_wrong_pair() -> None:
    """Given a wrong pair, when it is compared, then it is not accepted."""
    assert compare(before=True, after=True, free_threaded=False)
    assert not compare(before=False, after=True, free_threaded=False)
    assert not compare(before=False, after=True, free_threaded=True)
    assert not compare(before=True, after=True, free_threaded=True)
    assert compare(before=False, after=False, free_threaded=True)

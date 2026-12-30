#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""The compiled module declares gil_used = false: the import keeps the lock state."""

import subprocess
import sys
import sysconfig
from pathlib import Path

from .gil_probe import compare

PROBE = Path(__file__).resolve().parent / "gil_probe.py"
FREE_THREADED = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_import_keeps_lock_state() -> None:
    """Given a fresh process, when the package is imported, then the lock state is as expected."""
    done = subprocess.run(
        [sys.executable, str(PROBE)], capture_output=True, text=True, check=True, timeout=60
    )
    before, after = (word == "True" for word in done.stdout.split())
    assert compare(before, after, free_threaded=FREE_THREADED)
    if FREE_THREADED:
        assert not before
        assert not after


def test_compare_finds_a_wrong_pair() -> None:
    """Given a pair that changes, when compared, then it is refused."""
    assert not compare(False, True, free_threaded=False)
    assert not compare(True, False, free_threaded=False)
    assert not compare(False, True, free_threaded=True)
    assert not compare(True, True, free_threaded=True)
    assert compare(True, True, free_threaded=False)
    assert compare(False, False, free_threaded=True)

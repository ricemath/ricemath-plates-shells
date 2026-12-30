# Copyright (c) 2026 Kevin J. Rice
"""The compiled module declares gil_used = false: the import keeps the lock state."""

import subprocess
import sys
import sysconfig
from pathlib import Path

from .gil_probe import compare
from .test_replay import require

PROBE = Path(__file__).resolve().parent / "gil_probe.py"
FREE_THREADED = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_import_keeps_lock_state() -> None:
    """Given a fresh process, when the package is imported, then the lock state is as expected."""
    done = subprocess.run(  # noqa: S603
        [sys.executable, str(PROBE)],
        capture_output=True,
        text=True,
        check=True,
        timeout=60,
    )
    before, after = (word == "True" for word in done.stdout.split())
    require(compare((before, after), free_threaded=FREE_THREADED), f"lock {before} then {after}")
    if FREE_THREADED:
        require(not before and not after, "a free-threaded Python has the lock on")


def test_compare_finds_a_wrong_pair() -> None:
    """Given a pair that changes, when compared, then it is refused."""
    require(not compare((False, True), free_threaded=False), "off then on passed")
    require(not compare((True, False), free_threaded=False), "on then off passed")
    require(not compare((False, True), free_threaded=True), "free-threaded off then on passed")
    require(not compare((True, True), free_threaded=True), "free-threaded with lock passed")
    require(compare((True, True), free_threaded=False), "same pair refused")
    require(compare((False, False), free_threaded=True), "free-threaded pair refused")

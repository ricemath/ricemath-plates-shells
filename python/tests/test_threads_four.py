# Copyright (c) 2026 Kevin J. Rice
"""Four threads equal one thread bit for bit; the import keeps the interpreter lock off."""

import importlib
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import pytest

_CHECK = getattr(sys, "_is_gil_enabled", None)
GIL_BEFORE_IMPORT = _CHECK() if _CHECK else None

importlib.import_module("pyrmathplatesshells")

try:
    from .test_replay import read_results, require
    from .test_threads import outcome
except ImportError:  # run with --import-mode=importlib from an installed wheel
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from test_replay import read_results, require  # type: ignore[no-redef]
    from test_threads import outcome  # type: ignore[no-redef]

WORKERS = 4


def test_four_threads_equal_one_thread() -> None:
    """Given 4 threads, when each R line runs, then every outcome equals the one-thread outcome."""
    cases, _ = read_results()
    require(bool(cases), "no replay rows")
    serial = [outcome(case) for case in cases]
    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        parallel = list(pool.map(outcome, cases))
    require(parallel == serial, "a threaded outcome differs from the serial outcome")


def test_import_keeps_the_interpreter_lock_state() -> None:
    """Given the lock is off before the import, when the package loads, then it is still off."""
    check = getattr(sys, "_is_gil_enabled", None)
    if check is None or GIL_BEFORE_IMPORT is not False:
        pytest.skip("this Python has no free-threaded build or runs with the lock on")
    require(check() is False, "the import turned the interpreter lock on")

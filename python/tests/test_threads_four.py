#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Four threads equal one thread bit for bit; the import keeps the interpreter lock off."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import pyrmathplatesshells as plates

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
    assert parallel == serial


def test_import_keeps_the_interpreter_lock_state() -> None:
    """Given the lock is off before the import, when the package loads, then it is still off."""
    program = (
        "import sys\n"
        "check = getattr(sys, '_is_gil_enabled', None)\n"
        "before = check() if check else True\n"
        "import pyrmathplatesshells\n"
        "after = check() if check else True\n"
        "raise SystemExit(1 if (not before and after) else 0)\n"
    )
    done = subprocess.run([sys.executable, "-c", program], check=False)  # noqa: S603
    assert done.returncode == 0
    assert plates.__version__

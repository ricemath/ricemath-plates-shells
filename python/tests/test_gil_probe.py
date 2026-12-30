# Copyright (c) 2026 Kevin J. Rice
"""The compiled module declares gil_used = false: the import keeps the lock state."""

import multiprocessing
import sysconfig

from .gil_probe import child, compare
from .test_replay import require

FREE_THREADED = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_import_keeps_lock_state() -> None:
    """Given a fresh process, when the package is imported, then the lock state is as expected."""
    context = multiprocessing.get_context("spawn")
    queue = context.Queue()
    worker = context.Process(target=child, args=(queue.put,))
    worker.start()
    before, after = queue.get(timeout=60)
    worker.join(timeout=60)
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

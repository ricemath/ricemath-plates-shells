# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the interpreter lock before and after the import of the package."""

import importlib
import sys
from typing import Any


def lock_state() -> bool:
    """Return True when the interpreter lock is on (older Python has no switch: always on)."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def compare(pair: tuple[bool, bool], *, free_threaded: bool) -> bool:
    """Return True when the import left the lock as it was; a free-threaded build keeps it off."""
    before, after = pair
    if free_threaded:
        return not before and not after
    return before == after


def probe() -> tuple[bool, bool]:
    """Return the lock state before and after the import of the package."""
    before = lock_state()
    importlib.import_module("pyrmathplatesshells")
    return before, lock_state()


def child(queue: Any) -> None:
    """Put the two values on a queue: run this in a fresh process."""
    queue.put(probe())


def main() -> None:
    """Print the two values in a fresh process: the import must not switch the lock back on."""
    before, after = probe()
    sys.stdout.write(f"{before} {after}\n")


if __name__ == "__main__":
    main()

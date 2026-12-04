#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Concurrent calls from eight threads equal the serial calls bit for bit."""

from concurrent.futures import ThreadPoolExecutor

import ricemath_plates_shells as plates
from test_replay import FUNCTIONS, ReplayCase, call_arguments, read_results, require

WORKERS = 8
REPEATS = 4


def outcome(case: ReplayCase) -> tuple:
    """Call one function and return its value bits, or the error class and fields."""
    name = tuple(FUNCTIONS)[case.function]
    function = getattr(plates, name + "_f32") if case.precision == "f32" else FUNCTIONS[name][0]
    try:
        result = function(*call_arguments(case))
    except plates.PlatesShellsError as error:
        return (type(error).__name__, error.status, error.name)
    return ("ok", tuple(value.hex() for value in map(float, vars(result).values())))


def test_threads_equal_serial() -> None:
    """Given 8 threads, when each R line runs 4 times, then every outcome equals serial."""
    # The C library has no state, each call makes its own detail struct, and ctypes
    # releases the interpreter lock during a foreign call, so the calls overlap.
    cases, _ = read_results()
    serial = [outcome(case) for case in cases]
    jobs = [case for _ in range(REPEATS) for case in cases]
    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        parallel = list(pool.map(outcome, jobs))
    require(len(parallel) == REPEATS * len(serial), "job count")
    for index, value in enumerate(parallel):
        require(value == serial[index % len(serial)], f"{jobs[index].label}: thread differs")

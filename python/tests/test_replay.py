#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Replay every native fixture row through Python with equal bits and error fields."""

import importlib
import importlib.util
import os
import re
import struct
import sys
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path
from types import ModuleType

import pyrmathplatesshells as plates
import pytest

# In wasm FUNCTION_NAMES order: public callable, integer scalar positions, argument widths.
# Width three constructs a Plate; widths two and four group array arguments.
FUNCTIONS: dict[str, tuple[Callable, tuple[int, ...], tuple[int, ...]]] = {
    "circular_uniform": (plates.circular_uniform, (3,), (3, 1, 1, 1, 1)),
    "annular_uniform": (plates.annular_uniform, (3,), (3, 1, 1, 1, 1, 1)),
    "annular_inner_load": (plates.annular_inner_load, (3,), (3, 1, 1, 1, 1, 1)),
    "circular_point": (plates.circular_point, (3,), (3, 1, 1, 1, 1)),
    "circular_patch": (plates.circular_patch, (3,), (3, 1, 1, 1, 1, 1)),
    "cylinder_edge": (plates.cylinder_edge, (), (3, 1, 2, 1)),
    "spherical_dome_weight": (plates.spherical_dome_weight, (), (1, 1, 1)),
    "spherical_dome_snow": (plates.spherical_dome_snow, (), (1, 1, 1)),
    "conical_roof_weight": (plates.conical_roof_weight, (), (1, 1, 1)),
    "levy_simply_supported": (plates.levy_simply_supported, (8,), (3, 2, 1, 2, 1)),
    "levy_clamped": (plates.levy_clamped, (8,), (3, 2, 1, 2, 1)),
    "sphere_pressure": (plates.sphere_pressure, (), (1, 1)),
    "cylinder_pressure": (plates.cylinder_pressure, (), (1, 1)),
    "cone_pressure": (plates.cone_pressure, (), (1, 1, 1)),
    "ellipsoid_pressure": (plates.ellipsoid_pressure, (), (1, 1, 1, 1)),
    "torus_pressure": (plates.torus_pressure, (), (1, 1, 1, 1)),
    "navier_uniform": (plates.navier_uniform, (8,), (3, 2, 1, 2, 1)),
    "navier_patch": (plates.navier_patch, (12,), (3, 2, 1, 4, 2, 1)),
    "navier_point": (plates.navier_point, (10,), (3, 2, 1, 2, 2, 1)),
}
RESULTS_ENV = "RICEMATH_PLATES_SHELLS_RESULTS"
PYO3_ENV = "RICEMATH_PLATES_SHELLS_PYO3"
REQUIRE_ENV = "RICEMATH_PLATES_SHELLS_REQUIRE_PYO3"
PYO3_NAME = "pyrmathplatesshells._native_pyo3"
COLUMNS = 8
PLATE_WIDTH = 3
MAX_DIFFERENCES = 10


def require(condition: object, message: str) -> None:
    """Fail with context even when Python assertions are disabled."""
    if not condition:
        pytest.fail(message)


@dataclass(frozen=True)
class ReplayCase:
    """One R record, retaining the native widened result bits unchanged."""

    precision: str
    function: int
    label: str
    arguments: tuple[float, ...]
    expected: tuple[str, ...]
    status: int
    field: str


def decode_bits(text: str) -> tuple[float, ...]:
    """Decode native hexadecimal f64 words, including signed zero and NaN."""
    if text == "-":
        return ()
    words = text.split(",")
    require(all(re.fullmatch("[0-9a-f]{16}", word) for word in words), "invalid hex word")
    return tuple(struct.unpack(">d", bytes.fromhex(word))[0] for word in words)


def decode_line(line: str) -> ReplayCase:
    """Decode one R line for replay and the later thread tests."""
    columns = line.split("\t")
    require(len(columns) == COLUMNS, "R column count")
    tag, precision, function, label, arguments, output, status, field = columns
    require(tag == "R", "expected R record")
    require(precision in {"f64", "f32"}, "unknown precision")
    decode_bits(output)
    return ReplayCase(
        precision,
        int(function),
        label,
        decode_bits(arguments),
        () if output == "-" else tuple(output.split(",")),
        int(status),
        field,
    )


def read_results() -> tuple[list[ReplayCase], int]:
    """Read the gate artifact, requiring exactly one terminal END record."""
    path = os.environ.get(RESULTS_ENV)
    if not path:
        pytest.fail(f"{RESULTS_ENV} must name the native fixture_results.tsv")
    cases = []
    end = None
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        require(end is None, "data after END")
        if line.startswith("END "):
            end = int(line.removeprefix("END "))
        else:
            cases.append(decode_line(line))
    if end is None:
        pytest.fail("missing END")
    return cases, end


def call_arguments(case: ReplayCase) -> list[object]:
    """Group flattened native scalars into the public Python argument layout."""
    name = tuple(FUNCTIONS)[case.function]
    _, integers, widths = FUNCTIONS[name]
    require(len(case.arguments) == sum(widths), f"{case.label}: argument count")
    scalars = iter(int(v) if i in integers else v for i, v in enumerate(case.arguments))
    arguments: list[object] = []
    for width in widths:
        values = tuple(next(scalars) for _ in range(width))
        if width == PLATE_WIDTH:
            value = plates.Plate(*values)
        elif width == 1:
            value = values[0]
        else:
            value = values
        arguments.append(value)
    return arguments


def load_pyo3(monkeypatch: pytest.MonkeyPatch) -> ModuleType:
    """Give the pyo3 module: the installed one, else the built file named by PYO3_ENV."""
    try:
        return importlib.import_module(PYO3_NAME)
    except ImportError:
        path = os.environ.get(PYO3_ENV)
        if os.environ.get(REQUIRE_ENV) or path:
            require(path, f"{PYO3_NAME} is not installed and {PYO3_ENV} is not set")
        else:
            pytest.skip(f"{PYO3_NAME} is not installed and {PYO3_ENV} is not set")
    spec = importlib.util.spec_from_file_location(PYO3_NAME, path)
    if spec is None or spec.loader is None:
        pytest.fail(f"cannot load {path}")
    module = importlib.util.module_from_spec(spec)
    # The module looks itself up by name; monkeypatch restores sys.modules after the test.
    monkeypatch.setitem(sys.modules, PYO3_NAME, module)
    spec.loader.exec_module(module)
    return module


def compare_call(case: ReplayCase, layer: ModuleType | None = None) -> str | None:
    """Return a difference for one call of the package, or of layer when given."""
    require(0 <= case.function < len(FUNCTIONS), "unknown function number")
    name = tuple(FUNCTIONS)[case.function]
    source_name = case.label.split("/", 1)[0]
    require(
        source_name == name or (source_name == "plate" and case.function == 0),
        f"{case.label}: function number/name mismatch",
    )
    function = FUNCTIONS[name][0] if layer is None else getattr(layer, name)
    if case.precision == "f32":
        function = getattr(plates if layer is None else layer, name + "_f32")
    invalid = (plates if layer is None else layer).InvalidInputError
    status, field, bits = 0, "-", ()
    try:
        result = function(*call_arguments(case))
        bits = tuple(struct.pack(">d", value).hex() for value in vars(result).values())
    except invalid as error:
        status, field = error.status, error.name
    actual = (status, field, bits)
    expected = (case.status, case.field, case.expected)
    if actual != expected:
        return f"{case.precision} {name} {case.label}: got {actual!r}, expected {expected!r}"
    return None


@pytest.fixture(scope="module")
def fixture_results() -> tuple[list[ReplayCase], int]:
    """Load the required results once for both whole-file checks."""
    return read_results()


def replay(cases: list[ReplayCase], layer: ModuleType | None) -> None:
    """Replay every case through the package or layer and require zero differences."""
    differences = 0
    samples = []
    for case in cases:
        difference = compare_call(case, layer)
        if difference is not None:
            differences += 1
            if len(samples) < MAX_DIFFERENCES:
                samples.append(difference)
    require(
        differences == 0,
        f"{differences} fixture differences (first ten):\n" + "\n".join(samples),
    )


def test_fixture_rows_replay(fixture_results: tuple[list[ReplayCase], int]) -> None:
    """Given native R rows, when Python replays each, then bits and details match."""
    replay(fixture_results[0], None)


def test_replay_through_pyo3_with_equal_bits(
    fixture_results: tuple[list[ReplayCase], int],
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Given the pyo3 module, when every R row replays through it, then f64 and f32 bits match."""
    cases, _ = fixture_results
    require({case.precision for case in cases} == {"f64", "f32"}, "both precisions needed")
    replay(cases, load_pyo3(monkeypatch))


def test_every_function_covered(fixture_results: tuple[list[ReplayCase], int]) -> None:
    """Given the file, when counted, then END and both function catalogs agree."""
    cases, end = fixture_results
    require(len(cases) == end, f"R count {len(cases)} != END {end}")
    require(bool(cases), "no R records")
    for precision in ("f64", "f32"):
        rows = [case for case in cases if case.precision == precision]
        require(
            {case.function for case in rows} == set(range(len(FUNCTIONS))),
            f"{precision}: missing or unknown function number",
        )
        names = {case.label.split("/", 1)[0] for case in rows}
        names.discard("plate")  # Plate fixtures use circular_uniform in the native runner.
        require(names == set(FUNCTIONS), f"{precision}: missing or unknown function table entry")

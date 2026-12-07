# Copyright (c) 2026 Kevin J. Rice

from collections.abc import Buffer
from typing import TypeAlias

from . import Plate, RectangularResult, Result2, Result4, Result5

_Pair: TypeAlias = tuple[float, float] | list[float] | Buffer
_Quad: TypeAlias = tuple[float, float, float, float] | list[float] | Buffer

class PlatesShellsError(Exception):
    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None
    expected: int | None
    found: int | None
    index: int | None
    expected_value: float | None
    found_value: float | None
    def __init__(self, status: int, detail: object) -> None: ...

class InvalidInputError(PlatesShellsError, ValueError): ...
class NullPointerError(PlatesShellsError, ValueError): ...
class PanicError(PlatesShellsError, ArithmeticError): ...
class UnknownError(PlatesShellsError, ArithmeticError): ...

ERRORS: dict[int, type[PlatesShellsError]]

def raise_status(status: int, field: str, reason: str) -> None: ...
def raise_invalid_input(name: str, reason: str, params: list[list[str]]) -> None: ...
def circular_uniform(plate: Plate, edge: int, a: float, q: float, r: float) -> Result5: ...
def circular_uniform_f32(plate: Plate, edge: int, a: float, q: float, r: float) -> Result5: ...
def annular_uniform(plate: Plate, edge: int, a: float, b: float, q: float, r: float) -> Result5: ...
def annular_uniform_f32(
    plate: Plate,
    edge: int,
    a: float,
    b: float,
    q: float,
    r: float,
) -> Result5: ...
def annular_inner_load(
    plate: Plate,
    edge: int,
    a: float,
    b: float,
    p: float,
    r: float,
) -> Result5: ...
def annular_inner_load_f32(
    plate: Plate,
    edge: int,
    a: float,
    b: float,
    p: float,
    r: float,
) -> Result5: ...
def circular_point(plate: Plate, edge: int, a: float, p: float, r: float) -> Result5: ...
def circular_point_f32(plate: Plate, edge: int, a: float, p: float, r: float) -> Result5: ...
def circular_patch(plate: Plate, edge: int, a: float, q: float, c: float, r: float) -> Result5: ...
def circular_patch_f32(
    plate: Plate,
    edge: int,
    a: float,
    q: float,
    c: float,
    r: float,
) -> Result5: ...
def cylinder_edge(plate: Plate, radius: float, loads: _Pair, x: float) -> Result4: ...
def cylinder_edge_f32(plate: Plate, radius: float, loads: _Pair, x: float) -> Result4: ...
def spherical_dome_weight(g: float, radius: float, phi: float) -> Result2: ...
def spherical_dome_weight_f32(g: float, radius: float, phi: float) -> Result2: ...
def spherical_dome_snow(s: float, radius: float, phi: float) -> Result2: ...
def spherical_dome_snow_f32(s: float, radius: float, phi: float) -> Result2: ...
def conical_roof_weight(g: float, alpha: float, s: float) -> Result2: ...
def conical_roof_weight_f32(g: float, alpha: float, s: float) -> Result2: ...
def levy_simply_supported(
    plate: Plate,
    size: _Pair,
    q: float,
    at: _Pair,
    terms: int,
) -> RectangularResult: ...
def levy_simply_supported_f32(
    plate: Plate,
    size: _Pair,
    q: float,
    at: _Pair,
    terms: int,
) -> RectangularResult: ...
def levy_clamped(
    plate: Plate,
    size: _Pair,
    q: float,
    at: _Pair,
    terms: int,
) -> RectangularResult: ...
def levy_clamped_f32(
    plate: Plate,
    size: _Pair,
    q: float,
    at: _Pair,
    terms: int,
) -> RectangularResult: ...
def sphere_pressure(p: float, radius: float) -> Result2: ...
def sphere_pressure_f32(p: float, radius: float) -> Result2: ...
def cylinder_pressure(p: float, radius: float) -> Result2: ...
def cylinder_pressure_f32(p: float, radius: float) -> Result2: ...
def cone_pressure(p: float, alpha: float, r0: float) -> Result2: ...
def cone_pressure_f32(p: float, alpha: float, r0: float) -> Result2: ...
def ellipsoid_pressure(p: float, a: float, b: float, phi: float) -> Result2: ...
def ellipsoid_pressure_f32(p: float, a: float, b: float, phi: float) -> Result2: ...
def torus_pressure(p: float, a: float, r0: float, phi: float) -> Result2: ...
def torus_pressure_f32(p: float, a: float, r0: float, phi: float) -> Result2: ...
def navier_uniform(
    plate: Plate,
    size: _Pair,
    q: float,
    at: _Pair,
    terms: int,
) -> RectangularResult: ...
def navier_uniform_f32(
    plate: Plate,
    size: _Pair,
    q: float,
    at: _Pair,
    terms: int,
) -> RectangularResult: ...
def navier_patch(
    plate: Plate,
    size: _Pair,
    q: float,
    patch: _Quad,
    at: _Pair,
    terms: int,
) -> RectangularResult: ...
def navier_patch_f32(
    plate: Plate,
    size: _Pair,
    q: float,
    patch: _Quad,
    at: _Pair,
    terms: int,
) -> RectangularResult: ...
def navier_point(
    plate: Plate,
    size: _Pair,
    p: float,
    load: _Pair,
    at: _Pair,
    terms: int,
) -> RectangularResult: ...
def navier_point_f32(
    plate: Plate,
    size: _Pair,
    p: float,
    load: _Pair,
    at: _Pair,
    terms: int,
) -> RectangularResult: ...

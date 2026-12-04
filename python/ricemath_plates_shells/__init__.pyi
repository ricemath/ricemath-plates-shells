# Copyright (c) 2026 Kevin J. Rice

from dataclasses import dataclass
from enum import IntEnum

__version__: str

class LibraryNotFoundError(OSError): ...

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

class InvalidInputError(PlatesShellsError, ValueError): ...
class NullPointerError(PlatesShellsError, ValueError): ...
class PanicError(PlatesShellsError, ArithmeticError): ...
class UnknownError(PlatesShellsError, ArithmeticError): ...

class Edge(IntEnum):
    SimplySupported = 0
    Clamped = 1

@dataclass(frozen=True)
class Plate:
    e: float
    h: float
    nu: float

@dataclass(frozen=True)
class Result5:
    w: float
    slope: float
    mr: float
    mt: float
    shear: float

@dataclass(frozen=True)
class Result4:
    w: float
    slope: float
    mx: float
    qx: float

@dataclass(frozen=True)
class Result2:
    n_meridian: float
    n_hoop: float

def circular_uniform(plate: Plate, edge: Edge | int, a: float, q: float, r: float) -> Result5: ...

circular_uniform_f32 = circular_uniform

def annular_uniform(
    plate: Plate,
    edge: Edge | int,
    a: float,
    b: float,
    q: float,
    r: float,
) -> Result5: ...

annular_uniform_f32 = annular_uniform

def annular_inner_load(
    plate: Plate,
    edge: Edge | int,
    a: float,
    b: float,
    p: float,
    r: float,
) -> Result5: ...

annular_inner_load_f32 = annular_inner_load

def circular_point(plate: Plate, edge: Edge | int, a: float, p: float, r: float) -> Result5: ...

circular_point_f32 = circular_point

def circular_patch(
    plate: Plate,
    edge: Edge | int,
    a: float,
    q: float,
    c: float,
    r: float,
) -> Result5: ...

circular_patch_f32 = circular_patch

def cylinder_edge(plate: Plate, radius: float, loads: tuple[float, float], x: float) -> Result4: ...

cylinder_edge_f32 = cylinder_edge

def spherical_dome_weight(g: float, radius: float, phi: float) -> Result2: ...

spherical_dome_weight_f32 = spherical_dome_weight

def spherical_dome_snow(s: float, radius: float, phi: float) -> Result2: ...

spherical_dome_snow_f32 = spherical_dome_snow

def conical_roof_weight(g: float, alpha: float, s: float) -> Result2: ...

conical_roof_weight_f32 = conical_roof_weight

# Copyright (c) 2026 Kevin J. Rice

from dataclasses import dataclass
from enum import IntEnum

_F = float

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
    expected_value: _F | None
    found_value: _F | None

class InvalidInputError(PlatesShellsError, ValueError): ...
class NullPointerError(PlatesShellsError, ValueError): ...
class PanicError(PlatesShellsError, ArithmeticError): ...
class UnknownError(PlatesShellsError, ArithmeticError): ...

class Edge(IntEnum):
    SimplySupported = 0
    Clamped = 1

_E = Edge | int

@dataclass(frozen=True)
class Plate:
    e: _F
    h: _F
    nu: _F

@dataclass(frozen=True)
class Result5:
    w: _F
    slope: _F
    mr: _F
    mt: _F
    shear: _F

@dataclass(frozen=True)
class Result4:
    w: _F
    slope: _F
    mx: _F
    qx: _F

@dataclass(frozen=True)
class Result2:
    n_meridian: _F
    n_hoop: _F

def circular_uniform(plate: Plate, edge: _E, a: _F, q: _F, r: _F) -> Result5: ...

circular_uniform_f32 = circular_uniform

def annular_uniform(plate: Plate, edge: _E, a: _F, b: _F, q: _F, r: _F) -> Result5: ...

annular_uniform_f32 = annular_uniform

def annular_inner_load(plate: Plate, edge: _E, a: _F, b: _F, p: _F, r: _F) -> Result5: ...

annular_inner_load_f32 = annular_inner_load

def circular_point(plate: Plate, edge: _E, a: _F, p: _F, r: _F) -> Result5: ...

circular_point_f32 = circular_point

def circular_patch(plate: Plate, edge: _E, a: _F, q: _F, c: _F, r: _F) -> Result5: ...

circular_patch_f32 = circular_patch

def cylinder_edge(plate: Plate, radius: _F, loads: tuple[_F, _F], x: _F) -> Result4: ...

cylinder_edge_f32 = cylinder_edge

def spherical_dome_weight(g: _F, radius: _F, phi: _F) -> Result2: ...

spherical_dome_weight_f32 = spherical_dome_weight

def spherical_dome_snow(s: _F, radius: _F, phi: _F) -> Result2: ...

spherical_dome_snow_f32 = spherical_dome_snow

def conical_roof_weight(g: _F, alpha: _F, s: _F) -> Result2: ...

conical_roof_weight_f32 = conical_roof_weight

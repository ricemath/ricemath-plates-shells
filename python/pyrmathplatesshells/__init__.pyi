# Copyright (c) 2026 Kevin J. Rice

from dataclasses import dataclass
from enum import IntEnum
from fractions import Fraction
from typing import Any, Protocol, TypeAlias, overload

from ._errors import InvalidInputError as InvalidInputError
from ._errors import NullPointerError as NullPointerError
from ._errors import PanicError as PanicError
from ._errors import PlatesShellsError as PlatesShellsError
from ._errors import UnknownError as UnknownError
from ._native import LibraryNotFoundError as LibraryNotFoundError

_F = float

class _Float32(Protocol):
    @property
    def itemsize(self) -> int: ...
    def __float__(self) -> float: ...

_Real: TypeAlias = float | int | Fraction | _Float32

class Measured(Protocol):
    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...

_M: TypeAlias = _Real | Measured

class NearLimitWarning(UserWarning): ...

class Edge(IntEnum):
    SimplySupported: Edge
    Clamped: Edge

class AnnularEdge(IntEnum):
    SimplySupported: AnnularEdge
    Clamped: AnnularEdge
    Guided: AnnularEdge
    Free: AnnularEdge

class LevyEdge(IntEnum):
    SimplySupported: LevyEdge
    Clamped: LevyEdge
    Free: LevyEdge

__version__: str

@dataclass(frozen=True)
class Plate:
    e: _Real
    h: _Real
    nu: _Real

@dataclass(frozen=True)
class Uncertain5:
    w: Any
    slope: Any
    mr: Any
    mt: Any
    shear: Any
    unavailable: dict[str, str]

@dataclass(frozen=True)
class Uncertain2:
    n_meridian: Any
    n_hoop: Any
    unavailable: dict[str, str]

@dataclass(frozen=True)
class Result5(Uncertain5):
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
class Result2(Uncertain2):
    n_meridian: _F
    n_hoop: _F

@overload
def circular_uniform(plate: Plate, edge: int, a: _Real, q: _Real, r: _Real) -> Result5: ...
@overload
def circular_uniform(plate: Plate, edge: int, a: _M, q: _M, r: _M) -> Uncertain5: ...
@overload
def annular_uniform(plate: Plate, edge: int, a: _Real, b: _Real, q: _Real, r: _Real) -> Result5: ...
@overload
def annular_uniform(plate: Plate, edge: int, a: _M, b: _M, q: _M, r: _M) -> Uncertain5: ...
@overload
def annular_inner_load(
    plate: Plate,
    edge: int,
    a: _Real,
    b: _Real,
    p: _Real,
    r: _Real,
) -> Result5: ...
@overload
def annular_inner_load(plate: Plate, edge: int, a: _M, b: _M, p: _M, r: _M) -> Uncertain5: ...
@overload
def circular_point(plate: Plate, edge: int, a: _Real, p: _Real, r: _Real) -> Result5: ...
@overload
def circular_point(plate: Plate, edge: int, a: _M, p: _M, r: _M) -> Uncertain5: ...
@overload
def circular_patch(plate: Plate, edge: int, a: _Real, q: _Real, c: _Real, r: _Real) -> Result5: ...
@overload
def circular_patch(plate: Plate, edge: int, a: _M, q: _M, c: _M, r: _M) -> Uncertain5: ...
def cylinder_edge(plate: Plate, radius: _Real, loads: tuple[_Real, _Real], x: _Real) -> Result4: ...
@overload
def spherical_dome_weight(g: _Real, radius: _Real, phi: _Real) -> Result2: ...
@overload
def spherical_dome_weight(g: _M, radius: _M, phi: _M) -> Uncertain2: ...
@overload
def spherical_dome_snow(s: _Real, radius: _Real, phi: _Real) -> Result2: ...
@overload
def spherical_dome_snow(s: _M, radius: _M, phi: _M) -> Uncertain2: ...
@overload
def conical_roof_weight(g: _Real, alpha: _Real, s: _Real) -> Result2: ...
@overload
def conical_roof_weight(g: _M, alpha: _M, s: _M) -> Uncertain2: ...

circular_uniform_f32 = circular_uniform
annular_uniform_f32 = annular_uniform
annular_inner_load_f32 = annular_inner_load
circular_point_f32 = circular_point
circular_patch_f32 = circular_patch
cylinder_edge_f32 = cylinder_edge
spherical_dome_weight_f32 = spherical_dome_weight
spherical_dome_snow_f32 = spherical_dome_snow
conical_roof_weight_f32 = conical_roof_weight

@dataclass(frozen=True)
class RectangularResult:
    w: _F
    mx: _F
    my: _F
    mxy: _F

@dataclass(frozen=True)
class OffcentreResult:
    w: _F
    mr: _F
    mt: _F
    mrt: _F

def circular_offcentre(
    plate: Plate,
    edge: Edge,
    a: _Real,
    p: _Real,
    c: _Real,
    at: tuple[_Real, _Real],
    terms: int,
) -> OffcentreResult: ...
def circular_offcentre_f32(
    plate: Plate,
    edge: Edge,
    a: _Real,
    p: _Real,
    c: _Real,
    at: tuple[_Real, _Real],
    terms: int,
) -> OffcentreResult: ...
def levy_simply_supported(
    plate: Plate,
    size: tuple[_Real, _Real],
    q: _Real,
    at: tuple[_Real, _Real],
    terms: int,
) -> RectangularResult: ...
def levy_simply_supported_f32(
    plate: Plate,
    size: tuple[_Real, _Real],
    q: _Real,
    at: tuple[_Real, _Real],
    terms: int,
) -> RectangularResult: ...
def levy_clamped(
    plate: Plate,
    size: tuple[_Real, _Real],
    q: _Real,
    at: tuple[_Real, _Real],
    terms: int,
) -> RectangularResult: ...
def levy_clamped_f32(
    plate: Plate,
    size: tuple[_Real, _Real],
    q: _Real,
    at: tuple[_Real, _Real],
    terms: int,
) -> RectangularResult: ...
@overload
def sphere_pressure(p: _Real, radius: _Real) -> Result2: ...
@overload
def sphere_pressure(p: _M, radius: _M) -> Uncertain2: ...
def sphere_pressure_f32(p: _Real, radius: _Real) -> Result2: ...
@overload
def cylinder_pressure(p: _Real, radius: _Real) -> Result2: ...
@overload
def cylinder_pressure(p: _M, radius: _M) -> Uncertain2: ...
def cylinder_pressure_f32(p: _Real, radius: _Real) -> Result2: ...
@overload
def cone_pressure(p: _Real, alpha: _Real, r0: _Real) -> Result2: ...
@overload
def cone_pressure(p: _M, alpha: _M, r0: _M) -> Uncertain2: ...
def cone_pressure_f32(p: _Real, alpha: _Real, r0: _Real) -> Result2: ...
@overload
def ellipsoid_pressure(p: _Real, a: _Real, b: _Real, phi: _Real) -> Result2: ...
@overload
def ellipsoid_pressure(p: _M, a: _M, b: _M, phi: _M) -> Uncertain2: ...
def ellipsoid_pressure_f32(p: _Real, a: _Real, b: _Real, phi: _Real) -> Result2: ...
@overload
def torus_pressure(p: _Real, a: _Real, r0: _Real, phi: _Real) -> Result2: ...
@overload
def torus_pressure(p: _M, a: _M, r0: _M, phi: _M) -> Uncertain2: ...
def torus_pressure_f32(p: _Real, a: _Real, r0: _Real, phi: _Real) -> Result2: ...
def navier_uniform(
    plate: Plate,
    size: tuple[_Real, _Real],
    q: _Real,
    at: tuple[_Real, _Real],
    terms: int,
) -> RectangularResult: ...
def navier_uniform_f32(
    plate: Plate,
    size: tuple[_Real, _Real],
    q: _Real,
    at: tuple[_Real, _Real],
    terms: int,
) -> RectangularResult: ...
def navier_patch(
    plate: Plate,
    size: tuple[_Real, _Real],
    q: _Real,
    patch: tuple[_Real, _Real, _Real, _Real],
    at: tuple[_Real, _Real],
    terms: int,
) -> RectangularResult: ...
def navier_patch_f32(
    plate: Plate,
    size: tuple[_Real, _Real],
    q: _Real,
    patch: tuple[_Real, _Real, _Real, _Real],
    at: tuple[_Real, _Real],
    terms: int,
) -> RectangularResult: ...
def navier_point(
    plate: Plate,
    size: tuple[_Real, _Real],
    p: _Real,
    load: tuple[_Real, _Real],
    at: tuple[_Real, _Real],
    terms: int,
) -> RectangularResult: ...
def navier_point_f32(
    plate: Plate,
    size: tuple[_Real, _Real],
    p: _Real,
    load: tuple[_Real, _Real],
    at: tuple[_Real, _Real],
    terms: int,
) -> RectangularResult: ...
def annular_uniform_edges(
    plate: Plate,
    edges: tuple[int, int] | list[int],
    a: _Real,
    b: _Real,
    q: _Real,
    r: _Real,
) -> Result5: ...
def annular_uniform_edges_f32(
    plate: Plate,
    edges: tuple[int, int] | list[int],
    a: _Real,
    b: _Real,
    q: _Real,
    r: _Real,
) -> Result5: ...
def annular_ring(
    plate: Plate,
    edges: tuple[int, int] | list[int],
    a: _Real,
    b: _Real,
    p: _Real,
    c: _Real,
    r: _Real,
) -> Result5: ...
def annular_ring_f32(
    plate: Plate,
    edges: tuple[int, int] | list[int],
    a: _Real,
    b: _Real,
    p: _Real,
    c: _Real,
    r: _Real,
) -> Result5: ...
def levy_edges_uniform(
    plate: Plate,
    edges: tuple[int, int] | list[int],
    size: tuple[_Real, _Real] | list[_Real],
    q: _Real,
    at: tuple[_Real, _Real] | list[_Real],
    terms: int,
) -> RectangularResult: ...
def levy_edges_uniform_f32(
    plate: Plate,
    edges: tuple[int, int] | list[int],
    size: tuple[_Real, _Real] | list[_Real],
    q: _Real,
    at: tuple[_Real, _Real] | list[_Real],
    terms: int,
) -> RectangularResult: ...
def levy_edges_hydrostatic(
    plate: Plate,
    edges: tuple[int, int] | list[int],
    size: tuple[_Real, _Real] | list[_Real],
    q: tuple[_Real, _Real] | list[_Real],
    at: tuple[_Real, _Real] | list[_Real],
    terms: int,
) -> RectangularResult: ...
def levy_edges_hydrostatic_f32(
    plate: Plate,
    edges: tuple[int, int] | list[int],
    size: tuple[_Real, _Real] | list[_Real],
    q: tuple[_Real, _Real] | list[_Real],
    at: tuple[_Real, _Real] | list[_Real],
    terms: int,
) -> RectangularResult: ...
def levy_edges_point(
    plate: Plate,
    edges: tuple[int, int] | list[int],
    size: tuple[_Real, _Real] | list[_Real],
    p: _Real,
    load_at: tuple[_Real, _Real] | list[_Real],
    at: tuple[_Real, _Real] | list[_Real],
    terms: int,
) -> RectangularResult: ...
def levy_edges_point_f32(
    plate: Plate,
    edges: tuple[int, int] | list[int],
    size: tuple[_Real, _Real] | list[_Real],
    p: _Real,
    load_at: tuple[_Real, _Real] | list[_Real],
    at: tuple[_Real, _Real] | list[_Real],
    terms: int,
) -> RectangularResult: ...

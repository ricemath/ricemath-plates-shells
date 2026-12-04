# Copyright (c) 2026 Kevin J. Rice
"""C layouts and prototypes in the export order of capi/src/lib.rs."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The explicit or repository native library could not be found."""


def load() -> ct.CDLL:
    """Load the explicit library, or the repository release artifact."""
    filename = {
        "darwin": "libricemath_plates_shells_capi.dylib",
        "win32": "ricemath_plates_shells_capi.dll",
    }.get(sys.platform, "libricemath_plates_shells_capi.so")
    default = Path(__file__).resolve().parents[2] / "target/release" / filename
    explicit = os.environ.get("RICEMATH_PLATES_SHELLS_LIB")
    path = Path(explicit) if explicit else default
    if not path.is_file():
        message = f"Library not found: RICEMATH_PLATES_SHELLS_LIB={explicit!r}; default={default}"
        raise LibraryNotFoundError(message)
    return ct.CDLL(str(path))


class ErrorDetail(ct.Structure):
    """Caller-owned C error detail, with native alignment."""

    _fields_ = [
        ("code", ct.c_int32),
        ("set", ct.c_uint32),
        *[(name, ct.c_uint64) for name in ("expected", "found", "index")],
        ("expected_value", ct.c_double),
        ("found_value", ct.c_double),
        ("field", ct.c_char * 32),
        ("reason", ct.c_char * 128),
    ]


FIELDS = {
    "plate": "e h nu",
    "out5": "w slope mr mt shear",
    "out4": "w slope mx qx",
    "out2": "n_meridian n_hoop",
    "outm": "w mx my mxy",
}
RESULTS = {
    key: tuple(
        type(
            key + suffix,
            (ct.Structure,),
            {"_fields_": [(name, scalar) for name in fields.split()]},
        )
        for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float))
    )
    for key, fields in FIELDS.items()
}
CALLS = (
    ("circular_uniform", "plate edge a q r", "out5"),
    ("annular_uniform", "plate edge a b q r", "out5"),
    ("annular_inner_load", "plate edge a b p r", "out5"),
    ("circular_point", "plate edge a p r", "out5"),
    ("circular_patch", "plate edge a q c r", "out5"),
    ("cylinder_edge", "plate radius loads x", "out4"),
    ("spherical_dome_weight", "g radius phi", "out2"),
    ("spherical_dome_snow", "s radius phi", "out2"),
    ("conical_roof_weight", "g alpha s", "out2"),
    ("levy_simply_supported", "plate size q at terms", "outm"),
    ("levy_clamped", "plate size q at terms", "outm"),
    ("sphere_pressure", "p radius", "out2"),
    ("cylinder_pressure", "p radius", "out2"),
    ("cone_pressure", "p alpha r0", "out2"),
    ("ellipsoid_pressure", "p a b phi", "out2"),
    ("torus_pressure", "p a r0 phi", "out2"),
    ("navier_uniform", "plate size q at terms", "outm"),
    ("navier_patch", "plate size q patch at terms", "outm"),
    ("navier_point", "plate size p load at terms", "outm"),
)
LIB = load()
KINDS, PROTOTYPES = {}, {}
for _name, _params, _out in CALLS:
    for _precision, _scalar in enumerate((ct.c_double, ct.c_float)):
        _full = _name + ("_f32" if _precision else "")
        _types = {
            "plate": ct.POINTER(RESULTS["plate"][_precision]),
            "edge": ct.c_int32,
            "terms": ct.c_uint32,
            **dict.fromkeys(("loads", "size", "at", "load", "patch"), ct.POINTER(_scalar)),
        }
        KINDS[_full] = [_types.get(p, _scalar) for p in _params.split()]
        _function = getattr(LIB, "rm_platesshells_" + _full)
        _function.argtypes = [
            *KINDS[_full],
            ct.POINTER(RESULTS[_out][_precision]),
            ct.POINTER(ErrorDetail),
        ]
        _function.restype = ct.c_int32
        PROTOTYPES[_full] = (_function.argtypes, _function.restype)
for _name, _args, _return in (
    ("error_kind", [ct.c_int32], ct.c_int32),
    ("error_kind_name", [ct.c_int32], ct.c_char_p),
    ("version", [], ct.c_char_p),
):
    _function = getattr(LIB, "rm_platesshells_" + _name)
    _function.argtypes, _function.restype = _args, _return
    PROTOTYPES[_name] = (_args, _return)


def arguments(name: str, values: tuple) -> list:
    """Convert Python values into owned scalar, plate and array arguments."""
    result = []
    for kind, value in zip(KINDS[name], values, strict=True):
        if hasattr(value, "e"):
            converted = ct.byref(kind._type_(value.e, value.h, value.nu))
        elif isinstance(value, (tuple, list)):
            first, second = value
            converted = (kind._type_ * 2)(first, second)
        else:
            converted = value
        result.append(converted)
    return result

# Copyright (c) 2026 Kevin J. Rice
"""C layouts and prototypes in the export order of capi/src/lib.rs."""

import ctypes as ct
import importlib.util
import os
import sys
from fractions import Fraction
from pathlib import Path

from ._forms_generated import FORMS


class LibraryNotFoundError(OSError):
    """The explicit or repository native library could not be found."""


def module_file() -> Path | None:
    """Return the file of the pyo3 module, found without an import, or None."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return Path(spec.origin) if spec is not None and spec.origin else None


def load() -> ct.CDLL:
    """Load the explicit library, the wheel library, or the repository release artifact."""
    filename = {
        "darwin": "libricemath_plates_shells_capi.dylib",
        "win32": "ricemath_plates_shells_capi.dll",
    }.get(sys.platform, "libricemath_plates_shells_capi.so")
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / filename
    default = here.parent.parent / "target/release" / filename
    module = module_file()
    explicit = os.environ.get("RICEMATH_PLATES_SHELLS_LIB")
    if explicit:
        path = Path(explicit)
    elif bundled.is_file():
        path = bundled
    elif default.is_file() or module is None:
        path = default
    else:
        # A source-package install: the module file keeps the exports of the C library.
        path = module
    if not path.is_file():
        message = (
            f"Library not found: RICEMATH_PLATES_SHELLS_LIB={explicit!r}; "
            f"wheel={bundled}; default={default}; module={module}"
        )
        raise LibraryNotFoundError(message)
    return ct.CDLL(str(path.resolve()))


class ErrorDetail(ct.Structure):
    """Caller-owned C error detail, with native alignment."""

    _fields_ = [("code", ct.c_int32), ("set", ct.c_uint32)]
    _fields_ += [(name, ct.c_uint64) for name in ("expected", "found", "index")]
    _fields_ += [(name, ct.c_double) for name in ("expected_value", "found_value")]
    _fields_ += [("field", ct.c_char * 32), ("reason", ct.c_char * 128)]


FIELDS = {
    "plate": "e h nu",
    "out5": "w slope mr mt shear",
    "out4": "w slope mx qx",
    "out2": "n_meridian n_hoop",
    "outm": "w mx my mxy",
    "outo": "w mr mt mrt",
}
RESULTS = {
    key: tuple(
        type(key + suffix, (ct.Structure,), {"_fields_": [(n, scalar) for n in fields.split()]})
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
    ("annular_uniform_edges", "plate edges a b q r", "out5"),
    ("annular_ring", "plate edges a b p c r", "out5"),
    ("circular_offcentre", "plate edge a p c at terms", "outo"),
    ("levy_edges_uniform", "plate edges size q at terms", "outm"),
    ("levy_edges_hydrostatic", "plate edges size q at terms", "outm"),
    ("levy_edges_point", "plate edges size p load_at at terms", "outm"),
)
PROTOTYPES = {}
for _name, _params, _out in CALLS:
    for _precision, _scalar in enumerate((ct.c_double, ct.c_float)):
        _types = {
            "plate": ct.POINTER(RESULTS["plate"][_precision]),
            "edge": ct.c_int32,
            "edges": ct.POINTER(ct.c_int32),
            "load_at": ct.POINTER(_scalar),
            "terms": ct.c_uint32,
            **dict.fromkeys(("loads", "size", "at", "load", "patch"), ct.POINTER(_scalar)),
        }
        if _name == "levy_edges_hydrostatic":
            _types["q"] = ct.POINTER(_scalar)
        _args = [_types.get(p, _scalar) for p in _params.split()]
        _args += [ct.POINTER(RESULTS[_out][_precision]), ct.POINTER(ErrorDetail)]
        _symbol = "rm_platesshells_" + _name + ("_f32" if _precision else "")
        PROTOTYPES[_symbol] = (_args, ct.c_int32)


class Ratio(ct.Structure):
    """The C ABI signed 64-bit numerator and denominator."""

    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]


RatioPlate = type(
    "RatioPlate",
    (ct.Structure,),
    {"_fields_": [(n, Ratio) for n in ("e", "h", "nu")]},
)
for _name, _params, _out in CALLS:
    if "ratio" not in FORMS[_name]:
        continue
    _types = {
        "plate": ct.POINTER(RatioPlate),
        "edge": ct.c_int32,
        "edges": ct.POINTER(ct.c_int32),
        "terms": ct.c_uint32,
        **dict.fromkeys(("loads", "size", "at", "load", "patch", "load_at"), ct.POINTER(Ratio)),
    }
    PROTOTYPES["rm_platesshells_" + _name + "_ratio"] = (
        [_types.get(p, Ratio) for p in _params.split()]
        + [ct.POINTER(RESULTS[_out][0]), ct.POINTER(ErrorDetail)],
        ct.c_int32,
    )
for _name, _args, _return in (
    ("error_kind", [ct.c_int32], ct.c_int32),
    ("error_kind_name", [ct.c_int32], ct.c_char_p),
    ("version", [], ct.c_char_p),
):
    PROTOTYPES["rm_platesshells_" + _name] = (_args, _return)
LIB = load()
for _name, (_args, _return) in PROTOTYPES.items():
    _function = getattr(LIB, _name)
    _function.argtypes, _function.restype = _args, _return


def arguments(name: str, values: tuple) -> list:
    """Convert Python values into owned scalar, plate and array arguments."""
    result = []
    for kind, value in zip(PROTOTYPES["rm_platesshells_" + name][0][:-2], values, strict=True):
        converted = value
        if name.endswith("_ratio"):
            if hasattr(value, "e"):
                converted = ct.byref(RatioPlate(*(ratio(v) for v in (value.e, value.h, value.nu))))
            elif isinstance(value, tuple):
                scalar = kind._type_
                converted = (scalar * len(value))(
                    *(ratio(v) if scalar is Ratio else v for v in value),
                )
            elif kind is Ratio:
                converted = ratio(value)
        elif hasattr(value, "e"):
            converted = ct.byref(kind._type_(value.e, value.h, value.nu))
        elif isinstance(value, (tuple, list)):
            converted = (kind._type_ * len(value))(*value)
        result.append(converted)
    return result


def ratio(value: Fraction) -> Ratio:
    """Check bounds before ctypes can silently wrap an exact input."""
    if not -(2**63) <= value.numerator < 2**63 or not 0 < value.denominator < 2**63:
        message = "ratio numerator or denominator exceeds the signed 64-bit ABI"
        raise OverflowError(message)
    return Ratio(value.numerator, value.denominator)

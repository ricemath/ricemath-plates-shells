# pyrmathplatesshells: notes for Python users

## Number types

A number argument accepts a `float`, an `int` or an object that converts to `float`.
A `str` raises `ctypes.ArgumentError`.
Every result value is a Python `float`.

## The `_f32` functions

Each function has a twin with the suffix `_f32`, for example `sphere_pressure_f32`.
The twin rounds each number input to 32 bits before the calculation.

```python
import pyrmathplatesshells as plates

print(plates.sphere_pressure_f32(0.1, 2.0).n_hoop)  # 0.10000000149011612
```

## The `terms` argument

Give `terms` as a positive `int`.
A `float` raises `ctypes.ArgumentError`.
Caution: the package functions do not check that `terms` fits in an unsigned 32-bit number.
A value outside that range wraps.
For example, `-1` becomes 4294967295, and the call runs for a very long time.

## Sequences and buffers

The pairs `size`, `at`, `load` and `loads` have two numbers, and `patch` has four.
Give a `tuple`, a `list` or a C-contiguous buffer such as `array.array`.
A wrong length raises `ValueError`.
A buffer that is not contiguous raises `TypeError`, and a generator also raises `TypeError`.

```python
import array

import pyrmathplatesshells as plates

plate = plates.Plate(210e9, 0.01, 0.3)
size = array.array("d", [2.0, 1.0])
print(plates.navier_uniform(plate, size, 1e3, [1.0, 0.5], 11).w)
```

## NaN, infinity and overflow

A NaN or infinite input raises `InvalidInputError`.
In an `_f32` function, a number too large for 32 bits also raises this error.
A result outside the finite range raises it with the name `result`.

## Exceptions

The Rust error `InvalidInput` and C status kind 1 become `InvalidInputError`.
C status kinds 2, 3 and 4 become `NullPointerError`, `PanicError` and `UnknownError`.
All four classes have the base class `PlatesShellsError`.
The low 8 bits of `status` give the kind.
The field `position` counts the arguments from 0.

```python
import pyrmathplatesshells as plates

try:
    plates.sphere_pressure(1e5, -2.0)
except ValueError as error:
    print(error.status, error.name, error.position)  # 513 radius 1
```

## Keyword arguments and defaults

You can give each argument by position or by name.
The names are the names of the Rust parameters.
No argument has a default value.

```python
import pyrmathplatesshells as plates

print(plates.sphere_pressure(radius=2.0, p=1e5).n_hoop)
```

## Threads and the GIL

You can call the functions from many threads.
The package functions use `ctypes`, which releases the GIL during the C call.
The functions of the pyo3 module also release the GIL during the calculation.
A test compares calls from 8 threads with serial calls.

## The pyo3 module and the ctypes layer

The package functions call the C library through `ctypes`.
In a wheel, the exception classes come from the compiled pyo3 module.
That module also has functions with the same names, in `pyrmathplatesshells._native_pyo3`.
This code shows the source of an exception class and of a function:

```python
import pyrmathplatesshells as plates

print(plates.InvalidInputError.__module__)
print(plates.sphere_pressure.__module__)
```

## Source package and free-threaded Python

The source package holds the Rust sources and no built library, and it needs Rust to install.
The module file keeps every exported C function, so the ctypes layer loads the module file when it finds no other library.
The free-threaded wheel for Python 3.14t is built with the feature `free-threaded`, which declares that the module does not need the GIL.

## Differences from the Rust API

- A Rust function returns a `Result`, but a Python function raises an exception.
- A Rust function returns an array, but a Python function returns a frozen dataclass.
- Rust selects `f32` or `f64` by type, but Python uses the `_f32` suffix.
- `Plate::new` checks its values at once, but Python `Plate` waits for a function call.
- `Edge` is an `IntEnum`, so a function also accepts the integers 0 and 1.

The units are the same: use one consistent unit system, with angles in radians.

```python
import pyrmathplatesshells as plates

plate = plates.Plate(-1.0, 0.01, 0.3)  # no error here
try:
    plates.circular_uniform(plate, 1, 0.5, 1e4, 0.0)
except plates.InvalidInputError as error:
    print(error.name)  # e
```

## Version

`plates.__version__` is the version string that the loaded C library reports.

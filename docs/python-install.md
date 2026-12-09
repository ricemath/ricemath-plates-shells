# Install pyrmathplatesshells

## Install from PyPI

```sh
pip install pyrmathplatesshells
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
The wheels have the tag `cp311-abi3`.
One wheel for a platform works with CPython 3.11 and later.
The [wheel notes](python-wheels.md) list the platforms.
The package has no runtime dependency.

## Use a virtual environment

On Linux and macOS, enter these commands:

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install pyrmathplatesshells
```

On Windows (PowerShell), enter these commands:

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
python -m pip install pyrmathplatesshells
```

## Check the installation

Run this code:

```python
import pyrmathplatesshells as plates

plate = plates.Plate(210e9, 0.01, 0.3)
result = plates.circular_uniform(plate, plates.Edge.Clamped, 0.5, 1e4, 0.0)
print(f"w={result.w:.15g} mr={result.mr:.15g}")
```

The code prints `w=0.0005078125 mr=203.125`.

## Build from source

Use this procedure when no wheel matches your platform.
The project does not build a source distribution, so get the repository.
You need Python 3.11 or later, Git, Rust and maturin 1.9 or later (below 2).
The file `rust-toolchain.toml` selects the `stable` Rust channel.
The Python module needs Rust 1.85 or later.

1. Get the repository, enter its folder and install maturin.

```sh
git clone https://github.com/ricemath/ricemath-plates-shells
cd ricemath-plates-shells
python -m pip install "maturin>=1.9,<2"
```

2. Download the Rust dependencies.

```sh
cargo fetch --locked
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
```

3. Build the C library and copy it into the package.

```sh
cargo build --release --locked -p ricemath-plates-shells-capi
mkdir -p python/pyrmathplatesshells/_lib
cp target/release/libricemath_plates_shells_capi.so python/pyrmathplatesshells/_lib/
```

The file name is `libricemath_plates_shells_capi.dylib` on macOS.
The file name is `ricemath_plates_shells_capi.dll` on Windows.

4. Build the wheel with the command of the test script `tools/gate.sh`.

```sh
(cd python && maturin build --quiet --release --offline --locked -j 2 --target-dir ../target/pyo3 --out ../target/wheels)
```

5. Install the wheel file from `target/wheels`.

```sh
python -m pip install --no-deps --no-index target/wheels/pyrmathplatesshells-*.whl
```

On Windows, type the full name of the wheel file in this command.

## Use your own C library

Set the variable `RICEMATH_PLATES_SHELLS_LIB` to the full path of the library file.
The package then loads only that file.

```sh
export RICEMATH_PLATES_SHELLS_LIB="$PWD/target/release/libricemath_plates_shells_capi.so"
```

Without the variable, the package first looks in its `_lib` folder.
Then it looks in `target/release` of the repository.

When the package finds no library, the import raises `LibraryNotFoundError` (an `OSError`).
The message has this form:

```text
Library not found: RICEMATH_PLATES_SHELLS_LIB=None; wheel=<file>; default=<file>
```

## Uninstall

```sh
pip uninstall pyrmathplatesshells
```

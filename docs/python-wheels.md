# pyrmathplatesshells wheels

## Platforms

The workflow [wheels.yml](../.github/workflows/wheels.yml) builds these wheels.

| Operating system | CPU | Wheel platform tag | Python and ABI tag |
| --- | --- | --- | --- |
| Linux | x86_64 | `manylinux` for x86_64 | `cp311-abi3` |
| Linux | aarch64 | `manylinux` for aarch64 | `cp311-abi3` |
| macOS | x86_64 | `macosx_11_0_x86_64` | `cp311-abi3` |
| macOS | arm64 | `macosx_11_0_arm64` | `cp311-abi3` |
| Windows | AMD64 | `win_amd64` | `cp311-abi3` |

The workflow builds no `musllinux` wheel.

## Minimum system versions

The workflow sets the macOS deployment target to 11.0.
The Linux build uses the `manylinux: auto` setting of maturin-action.
The project files set no minimum glibc version.

## Content of a wheel

- The compiled pyo3 module `pyrmathplatesshells._native_pyo3`.
- The C library of the project, in `pyrmathplatesshells/_lib/`.
- The Python files, which include the `ctypes` layer.
- The marker file `py.typed`.
- The type stubs `__init__.pyi` and `_native_pyo3.pyi`.

The [Python notes](python-notes.md) tell you which part does the calculation.

## Runtime dependencies

A wheel has no runtime dependency.
You do not need a compiler to install a wheel.

## Source distribution

The workflow builds no source distribution.
To build from the repository, use the [install guide](python-install.md).

## How a release is made

A tag `py-v<version>` starts the workflow.
The version in the tag must equal the version in `python/pyproject.toml`.
The workflow installs each wheel and runs the replay tests.
Then it uploads the wheels with PyPI trusted publishing.
The workflow holds no token and no secret.
The [release notes](python-release.md) give the steps.

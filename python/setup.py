#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Build the C library of capi/ with cargo and put it inside a platform wheel."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py
from setuptools.dist import Distribution

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
PACKAGE = "pyrmplatesshells"
CRATE = "ricemath-plates-shells-capi"


def library_name() -> str:
    """Return the file name of the shared C library on this platform."""
    if sys.platform == "darwin":
        return "libricemath_plates_shells_capi.dylib"
    if sys.platform == "win32":
        return "ricemath_plates_shells_capi.dll"
    return "libricemath_plates_shells_capi.so"


class BuildPyWithLibrary(build_py):
    """Run cargo in the repository root and copy the library into the build package."""

    def run(self) -> None:
        """Build the Python files, then the C library into pyrmplatesshells/_lib/."""
        super().run()
        if shutil.which("cargo") is None:
            message = "cargo is required to build the pyrmplatesshells wheel"
            raise RuntimeError(message)
        # The manifest of the repository root selects the workspace and its target/ folder.
        manifest = str(ROOT / "Cargo.toml")
        self.spawn(
            ["cargo", "build", "--release", "--locked", "--manifest-path", manifest, "-p", CRATE],
        )
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = ROOT / "target" / triple / "release" if triple else ROOT / "target" / "release"
        source = release / library_name()
        if not source.is_file():
            message = f"cargo did not write {source}"
            raise FileNotFoundError(message)
        destination = Path(self.build_lib) / PACKAGE / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / library_name())


class PlatformDistribution(Distribution):
    """A distribution with a native library, so the wheel is never -any."""

    def has_ext_modules(self) -> bool:
        """Return True: the wheel holds a platform library."""
        return True


class BdistWheelPy3(bdist_wheel):
    """Tag the wheel py3-none-<platform>: ctypes needs no Python ABI."""

    def get_tag(self) -> tuple[str, str, str]:
        """Return py3, none and the platform tag of the build."""
        platform = super().get_tag()[2]
        return "py3", "none", platform


# Build files go to target/, so a build leaves no build/ or egg-info folder in python/.
BUILD = ROOT / "target" / "python-build"
BUILD.mkdir(parents=True, exist_ok=True)
setup(
    options={"build": {"build_base": str(BUILD)}, "egg_info": {"egg_base": str(BUILD)}},
    cmdclass={"build_py": BuildPyWithLibrary, "bdist_wheel": BdistWheelPy3},
    distclass=PlatformDistribution,
)

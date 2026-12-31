# Copyright (c) 2026 Kevin J. Rice
"""Assistant metadata is available as a Python package resource."""

from importlib.resources import files
from pathlib import Path


def test_assistant_resource() -> None:
    """Given the package, when opened as a resource, then its catalog matches the docs."""
    root = Path(__file__).resolve().parents[2]
    expected = (root / "docs/assistant/functions.json").read_bytes()
    if files("pyrmathplatesshells").joinpath("assistant.json").read_bytes() != expected:
        message = "the package resource differs from the assistant catalog"
        raise AssertionError(message)

"""Make python/pyo3/src/keep.rs from the C headers, or check that it is current.

keep.rs holds one pointer to each exported C function, so that the linker keeps the exports in
the Python module file. A new C function in a header that is not in keep.rs fails --check.

Usage: python3 -I tools/gen_keep.py [--check]
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADERS = ("ricemath_platesshells.h", "ricemath_platesshells_uncertain.h")
TARGET = ROOT / "python/pyo3/src/keep.rs"
DECLARATION = re.compile(r"^[A-Za-z_][^;(]*?\b(rm_platesshells_\w+)\(", re.MULTILINE)


def names() -> list[str]:
    """Return the sorted names of the exported C functions of the headers."""
    found: set[str] = set()
    for header in HEADERS:
        text = (ROOT / "capi/include" / header).read_text(encoding="utf-8")
        found.update(
            match.group(1)
            for match in DECLARATION.finditer(text)
            if not match.group(0).startswith(("#", "typedef"))
        )
    return sorted(found)


def render(functions: list[str]) -> str:
    """Return the text of keep.rs."""
    lines = [
        ("//! Pointers to the exported C functions, "
         "so that the linker keeps them in the module file."),
        "//!",
        "//! Made by `tools/gen_keep.py` from the C headers; do not edit by hand.",
        "",
        "use core::sync::atomic::AtomicPtr;",
        "",
        "use ricemath_plates_shells_capi as capi;",
        "",
        "/// One pointer for each exported C function.",
        "#[used]",
        f"pub(crate) static KEEP: [AtomicPtr<()>; {len(functions)}] = [",
    ]
    lines += [f"    AtomicPtr::new(capi::{name} as *mut ())," for name in functions]
    lines += ["];", ""]
    return "\n".join(lines)


def main(argv: list[str]) -> int:
    """Write keep.rs, or with --check compare it."""
    text = render(names())
    if "--check" in argv:
        current = TARGET.read_text(encoding="utf-8") if TARGET.is_file() else ""
        if current != text:
            print("gen_keep: python/pyo3/src/keep.rs is not current; run tools/gen_keep.py")
            return 1
        return 0
    TARGET.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

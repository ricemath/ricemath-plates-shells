#!/usr/bin/env python3
"""Check that the Ada pages say which packages need the C library.

Reads the C imports (Import with Convention => C) of ada/src/*.ads and *.adb.
If there are any, the Ada page must name the C library, each package that
imports C, and the link flag of the C library. If there are none, the page may
say that no C library is needed. No page may say that the Ada library needs no
C library while a package imports C. Python standard library only.

Run: python3 -I tools/check_ada_c_library.py          (check the repository)
     python3 -I tools/check_ada_c_library.py --self-test
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "ada" / "src"
PAGES = ["docs/ada.md", "ada/README.md", "README.md", "docs/pages/functions.md"]
LINK_FLAG = "-lricemath_plates_shells_capi"
NO_C_CLAIMS = [
    re.compile(r"uses only the Ada standard library", re.I),
    re.compile(r"needs? no C library", re.I),
    re.compile(r"does not need (the )?C library", re.I),
    re.compile(r"no C library is (needed|required)", re.I),
]
IMPORT_C = re.compile(r"Import\s*,\s*Convention\s*=>\s*C|Convention\s*=>\s*C\s*,\s*External_Name", re.I | re.S)


def c_importing_packages(src):
    """Return the Ada package names of the files under src that import C."""
    found = []
    for path in sorted(src.glob("*.ad[sb]")):
        text = path.read_text(encoding="utf-8", errors="replace")
        if IMPORT_C.search(text):
            name = re.sub(r"-", ".", path.stem)
            name = ".".join(part.capitalize() for part in name.split("_"))
            found.append(name)
    return found


def package_names(src):
    """Map each file stem to its Ada package name, e.g. Ricemath_Plates_Shells.Uncertain."""
    names = {}
    for path in sorted(src.glob("*.ads")):
        text = path.read_text(encoding="utf-8", errors="replace")
        m = re.search(r"^\s*package\s+([A-Za-z0-9_.]+)", text, re.M)
        if m:
            names[path.stem] = m.group(1)
    return names


def problems(c_packages, page_texts):
    """Return a list of problems in the page texts, given the packages that import C."""
    out = []
    for page, text in page_texts.items():
        for claim in NO_C_CLAIMS:
            if c_packages and claim.search(text):
                out.append(f"{page}: says no C library is needed, but {', '.join(c_packages)} imports C")
    ada_page = page_texts.get("docs/ada.md", "")
    if c_packages:
        if "C library" not in ada_page:
            out.append("docs/ada.md: does not name the C library")
        for pkg in c_packages:
            if pkg not in ada_page:
                out.append(f"docs/ada.md: does not name the package {pkg}")
        if LINK_FLAG not in ada_page:
            out.append(f"docs/ada.md: no link line with {LINK_FLAG}")
    return out


def read_pages(root):
    texts = {}
    for page in PAGES:
        p = root / page
        if p.is_file():
            texts[page] = p.read_text(encoding="utf-8", errors="replace")
    return texts


def self_test():
    """A false page must fail; a true page must pass."""
    fake = {"ada/src/x-y.adb": "pragma Import (C, F);\n   Convention => C,\n"}
    # Build a fake source tree in memory via a temporary directory.
    import tempfile

    with tempfile.TemporaryDirectory() as tmp:
        src = Path(tmp)
        (src / "ricemath_plates_shells-uncertain.ads").write_text(
            "package Ricemath_Plates_Shells.Uncertain\n  with SPARK_Mode => Off\nis\nend X;\n")
        (src / "ricemath_plates_shells-uncertain.adb").write_text(
            "package body X is\n  function F return Integer\n    with Import,\n"
            "    Convention => C,\n    External_Name => \"rm_f\";\nend X;\n")
        c_pkgs = c_importing_packages(src)
        if not c_pkgs:
            print("self-test: no C import found in the fake tree", file=sys.stderr)
            return 1
        ok_page = (
            "The Ricemath_Plates_Shells.Uncertain package needs the C library.\n"
            f"gprbuild ... -L<path> {LINK_FLAG}\n"
        )
        bad_page = "The Ada package uses only the Ada standard library.\n"
        if problems(c_pkgs, {"docs/ada.md": ok_page}):
            print("self-test: a true page was rejected", file=sys.stderr)
            return 1
        if not problems(c_pkgs, {"docs/ada.md": bad_page}):
            print("self-test: a false page was accepted", file=sys.stderr)
            return 1
    _ = fake
    return 0


def main(argv):
    if "--self-test" in argv:
        rc = self_test()
        if rc == 0:
            print("check_ada_c_library: self-test passed")
        return rc
    c_pkgs = c_importing_packages(SRC)
    names = package_names(SRC)
    c_pkgs = [names.get(p.lower().replace(".", "_"), p) for p in c_pkgs]
    found = problems(c_pkgs, read_pages(ROOT))
    if found:
        for line in found:
            print(f"check_ada_c_library: {line}", file=sys.stderr)
        return 1
    print(f"check_ada_c_library: ok ({len(c_pkgs)} package(s) import C: {', '.join(c_pkgs) or 'none'})")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

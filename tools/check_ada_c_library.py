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
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "ada" / "src"
PAGES = ["docs/ada.md", "ada/README.md", "README.md", "docs/pages/functions.md"]
LINK_FLAG = "-lricemath_plates_shells_capi"
NO_C_CLAIMS = [
    re.compile(r"uses only the Ada standard library", re.IGNORECASE),
    re.compile(r"needs? no C library", re.IGNORECASE),
    re.compile(r"does not need (the )?C library", re.IGNORECASE),
    re.compile(r"no C library is (needed|required)", re.IGNORECASE),
]
IMPORT_C = re.compile(
    r"Import\s*,\s*Convention\s*=>\s*C|Convention\s*=>\s*C\s*,\s*External_Name",
    re.IGNORECASE | re.DOTALL,
)


def package_names(src: Path) -> dict[str, str]:
    """Map each file stem to its Ada package name, e.g. Ricemath_Plates_Shells.Uncertain."""
    names: dict[str, str] = {}
    for path in sorted(src.glob("*.ads")):
        text = path.read_text(encoding="utf-8", errors="replace")
        m = re.search(r"^\s*package\s+([A-Za-z0-9_.]+)", text, re.MULTILINE)
        if m:
            names[path.stem] = m.group(1)
    return names


def c_importing_packages(src: Path) -> list[str]:
    """Return the Ada package names of the spec files under src that have C imports."""
    names = package_names(src)
    found: list[str] = []
    for path in sorted(src.glob("*.ad[sb]")):
        text = path.read_text(encoding="utf-8", errors="replace")
        if IMPORT_C.search(text):
            stem = path.stem
            if stem in names and names[stem] not in found:
                found.append(names[stem])
    return found


def problems(c_packages: list[str], page_texts: dict[str, str]) -> list[str]:
    """Return a list of problems in the page texts, given the packages that import C."""
    out: list[str] = []
    for page, text in page_texts.items():
        if not c_packages:
            continue
        names = ", ".join(c_packages)
        out.extend(
            f"{page}: says no C library is needed, but {names} imports C"
            for claim in NO_C_CLAIMS
            if claim.search(text)
        )
    ada_page = page_texts.get("docs/ada.md", "")
    if c_packages:
        if "C library" not in ada_page:
            out.append("docs/ada.md: does not name the C library")
        out.extend(
            f"docs/ada.md: does not name the package {pkg}"
            for pkg in c_packages
            if pkg not in ada_page
        )
        if LINK_FLAG not in ada_page:
            out.append(f"docs/ada.md: no link line with {LINK_FLAG}")
    return out


def read_pages(root: Path) -> dict[str, str]:
    """Read the Ada-related pages that exist under root."""
    texts: dict[str, str] = {}
    for page in PAGES:
        p = root / page
        if p.is_file():
            texts[page] = p.read_text(encoding="utf-8", errors="replace")
    return texts


def self_test() -> int:
    """Return 0 when a false page fails and a true page passes; otherwise 1."""
    with tempfile.TemporaryDirectory() as tmp:
        src = Path(tmp)
        (src / "ricemath_plates_shells-uncertain.ads").write_text(
            "package Ricemath_Plates_Shells.Uncertain\n  with SPARK_Mode => Off\nis\nend X;\n",
            encoding="utf-8",
        )
        (src / "ricemath_plates_shells-uncertain.adb").write_text(
            "package body X is\n  function F return Integer\n    with Import,\n"
            '    Convention => C,\n    External_Name => "rm_f";\nend X;\n',
            encoding="utf-8",
        )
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
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test (--self-test) or check the repository pages."""
    if "--self-test" in argv:
        rc = self_test()
        if rc == 0:
            print("check_ada_c_library: self-test passed")
        return rc
    c_pkgs = c_importing_packages(SRC)
    found = problems(c_pkgs, read_pages(ROOT))
    if found:
        for line in found:
            print(f"check_ada_c_library: {line}", file=sys.stderr)
        return 1
    listed = ", ".join(c_pkgs) or "none"
    print(f"check_ada_c_library: ok ({len(c_pkgs)} package(s) import C: {listed})")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

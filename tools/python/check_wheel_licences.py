"""Checks that each wheel in a folder carries the licence files of the repository root.

Each *.whl file must hold <name>.dist-info/licenses/<file> for LICENSE-MIT, LICENSE-APACHE and
NOTICE, and each of them must equal the root file. Line ends are made the same before the
comparison, because Windows checkouts can change them. Standard library only.

Usage: python3 -I tools/python/check_wheel_licences.py FOLDER
Exit 1 when the folder has no wheel, or a wheel lacks a file or carries a different one.
"""

import pathlib
import sys
import zipfile

LICENCE_FILES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
ROOT = pathlib.Path(__file__).resolve().parent.parent.parent


def normal(data: bytes) -> bytes:
    """Return the bytes with every CRLF or CR line end made LF."""
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def problems_of(wheel: pathlib.Path) -> list[str]:
    """Return a problem for each licence file that the wheel lacks or changes."""
    problems = []
    with zipfile.ZipFile(wheel) as archive:
        names = archive.namelist()
        for name in LICENCE_FILES:
            matches = [
                n for n in names
                if n.count("/") == 2 and n.split("/")[0].endswith(".dist-info")
                and n.split("/")[1] == "licenses" and n.split("/")[2] == name
            ]
            if not matches:
                problems.append(f"{wheel.name}: no *.dist-info/licenses/{name}")
                continue
            wanted = normal((ROOT / name).read_bytes())
            if normal(archive.read(matches[0])) != wanted:
                problems.append(f"{wheel.name}: {matches[0]} differs from the root {name}")
    return problems


def main(argv: list[str]) -> int:
    """Check every wheel in the folder named by argv[1]; return the exit code."""
    if len(argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    wheels = sorted(pathlib.Path(argv[1]).glob("*.whl"))
    if not wheels:
        print(f"check_wheel_licences: ERROR: no .whl file in {argv[1]}", file=sys.stderr)
        return 1
    problems = [p for wheel in wheels for p in problems_of(wheel)]
    for problem in problems:
        print(f"check_wheel_licences: ERROR: {problem}", file=sys.stderr)
    if problems:
        return 1
    print(f"check_wheel_licences: {len(wheels)} wheel(s) carry the licence files")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

"""Check the NuGet package, its version and nuget.yml with no download."""

import pathlib
import re
import sys
import tomllib
import xml.etree.ElementTree as ET
import zipfile
from typing import NoReturn

ROOT = pathlib.Path(__file__).resolve().parent.parent
PLATFORMS = ("linux-x64", "linux-arm64", "osx-x64", "osx-arm64", "win-x64")


def _fail(message: str) -> NoReturn:
    """Raise a check failure with the message."""
    raise ValueError(message)


def cargo_version() -> str:
    """Return the version of Cargo.toml."""
    return tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]


def _field(meta: ET.Element, tag: str) -> str:
    """Return a required nonempty metadata field."""
    value = meta.findtext(f"{{*}}{tag}")
    if not value or not value.strip():
        _fail(f"missing NuGet metadata: {tag}")
    return value.strip()


def _check_meta(meta: ET.Element, version: str) -> None:
    """Reject missing or wrong metadata fields and any dependency."""
    for tag, expected in {
        "id": "RiceMath.PlatesShells", "version": version, "license": "MIT OR Apache-2.0",
        "projectUrl": "https://ricemath.com", "readme": "README.md",
    }.items():
        if _field(meta, tag).rstrip("/") != expected:
            _fail(f"NuGet {tag} must be {expected}")
    _field(meta, "description")
    repo = meta.find("{*}repository")
    if repo is None or not repo.get("url"):
        _fail("missing NuGet metadata: repository url")
    if meta.findall(".//{*}dependency"):
        _fail("the package must have no dependency")


def _check_files(names: list[str], platforms: tuple[str, ...]) -> None:
    """Reject a package with a missing library, readme or XML documentation."""
    for rid in platforms:
        prefix = f"runtimes/{rid}/native/"
        if not any(n.startswith(prefix) and not n.endswith("/") for n in names):
            _fail(f"package has no library for {rid}")
    if "README.md" not in names:
        _fail("package has no README.md")
    if not any(n.startswith("lib/") and n.endswith(".xml") for n in names):
        _fail("package has no XML documentation")


def check_package(package: pathlib.Path, platforms: tuple[str, ...]) -> None:
    """Reject a package with missing metadata, a dependency or a missing library."""
    version = cargo_version()
    with zipfile.ZipFile(package) as archive:
        names = archive.namelist()
        nuspec = next(n for n in names if n.endswith(".nuspec"))
        parser = ET.XMLPullParser(["end"])
        parser.feed(archive.read(nuspec))
        parser.close()
        elements = [ev[1] for ev in parser.read_events() if isinstance(ev[1], ET.Element)]
        if not elements:
            _fail("empty nuspec")
        meta = elements[-1].find("{*}metadata")
    if meta is None:
        _fail("no metadata in the nuspec")
    _check_meta(meta, version)
    _check_files(names, platforms)
    print(f"NuGet package: RiceMath.PlatesShells {version}: pass")


def check_workflow(text: str) -> None:
    """Reject a workflow that publishes on a manual start or uses an unpinned or foreign action."""
    uses = re.findall(r"^\s*-?\s*uses:\s*(\S+)", text, re.MULTILINE)
    if not uses:
        _fail("no uses line")
    for use in uses:
        if not re.fullmatch(r"[\w.-]+/[\w.-]+@[0-9a-f]{40}", use) or use.startswith("ricemath/"):
            _fail(f"action not pinned to a full commit id, or foreign: {use}")
    if "tags: ['v*']" not in text or "workflow_dispatch:" not in text:
        _fail("the triggers must be a v* tag and a manual start")
    if "if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')" not in text:
        _fail("publishing must need a v* tag")
    if "environment: nuget" not in text or text.count("dotnet nuget push") != 1:
        _fail("one push step in the environment nuget is needed")
    for rid in PLATFORMS:
        if f"rid: {rid}" not in text:
            _fail(f"workflow does not build {rid}")


def main(argv: list[str]) -> int:
    """Check the workflow and the version. With a package path, check the package too."""
    try:
        check_workflow((ROOT / ".github/workflows/nuget.yml").read_text(encoding="utf-8"))
        props = (ROOT / "csharp/Directory.Build.props").read_text(encoding="utf-8")
        if f"<Version>{cargo_version()}</Version>" not in props:
            _fail("Directory.Build.props version differs from Cargo.toml")
        if argv:
            rids = tuple(argv[1:]) if len(argv) > 1 else PLATFORMS
            check_package(pathlib.Path(argv[0]), rids)
        print("nuget.yml: pass")
    except (ValueError, OSError, StopIteration, zipfile.BadZipFile) as error:
        print(f"ERROR: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

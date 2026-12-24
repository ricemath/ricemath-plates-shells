"""Check Maven Central metadata and the shared release version without downloads."""

import pathlib
import sys
import tomllib
import xml.etree.ElementTree as ET
from typing import NoReturn


def _fail(message: str) -> NoReturn:
    """Raise a check failure with the message."""
    raise ValueError(message)


def _parse_root(pom: pathlib.Path) -> ET.Element:
    """Return the root element of the POM without a DTD or entity expansion."""
    parser = ET.XMLPullParser(["end"])
    parser.feed(pom.read_bytes())
    parser.close()
    elements = [ev[1] for ev in parser.read_events() if isinstance(ev[1], ET.Element)]
    if not elements:
        _fail("empty POM")
    return elements[-1]


def check(pom: pathlib.Path, cargo: pathlib.Path) -> None:
    """Reject incomplete metadata, dependencies, or a mismatched release version."""
    root = _parse_root(pom)
    ns = {"m": "http://maven.apache.org/POM/4.0.0"}

    def text(path: str) -> str:
        """Return a required, nonempty Maven metadata field."""
        value = root.findtext("/".join("m:" + part for part in path.split("/")), namespaces=ns)
        if not value or not value.strip():
            _fail(f"missing Maven metadata: {path}")
        return value.strip()

    version = tomllib.loads(cargo.read_text(encoding="utf-8"))["package"]["version"]
    for field, expected in {
        "modelVersion": "4.0.0", "groupId": "com.ricemath",
        "artifactId": "ricemath-plates-shells", "version": version,
        "url": "https://ricemath.com", "properties/maven.compiler.release": "22",
    }.items():
        if text(field) != expected:
            _fail(f"Maven {field} must be {expected}")
    for field in ("name", "description", "developers/developer/id", "developers/developer/name",
                  "scm/connection", "scm/developerConnection", "scm/url"):
        text(field)
    licenses = root.findall("m:licenses/m:license", ns)
    names = {item.findtext("m:name", namespaces=ns) for item in licenses}
    if names != {"MIT License", "Apache License, Version 2.0"}:
        _fail("Maven must declare both MIT and Apache-2.0 licenses")
    if any(not item.findtext("m:url", namespaces=ns) for item in licenses):
        _fail("Maven licenses need URLs")
    if root.findall(".//m:dependency", ns):
        _fail("Java artifact must have no dependency")
    plugins = root.findall("m:build/m:plugins/m:plugin", ns)
    goals = {goal.text for plugin in plugins for goal in plugin.findall(".//m:goal", ns)}
    if not {"jar-no-fork", "jar"} <= goals:
        _fail("Maven must attach source and javadoc jars")
    print(f"Maven metadata: com.ricemath:ricemath-plates-shells:{version}: pass")


if __name__ == "__main__":
    base = pathlib.Path(__file__).resolve().parent.parent
    try:
        check(pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else base / "java/pom.xml",
              base / "Cargo.toml")
    except (ET.ParseError, ValueError, OSError) as error:
        sys.exit(f"ERROR: {error}")

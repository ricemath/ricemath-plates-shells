"""Write the Kotlin wrapper files, the function table of the page and the reason list.

The input is the Java source of the package and the two C headers. The output is
`kotlin/src/main/kotlin/.../Records.kt`, `PlatesShells.kt`, `kotlin/not-in-this-package.tsv`
and the part of `kotlin/README.md` between two marker comments.
With `--check` nothing is written and a difference is an error.
"""

import argparse
import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/platesshells/PlatesShells.java"
HEADERS = (
    ROOT / "capi/include/ricemath_platesshells.h",
    ROOT / "capi/include/ricemath_platesshells_uncertain.h",
)
FUNCTIONS_MD = ROOT / "docs/pages/functions.md"
OUT_DIR = ROOT / "kotlin/src/main/kotlin/com/ricemath/platesshells/kotlin"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
PAGE = ROOT / "kotlin/README.md"
BEGIN = "<!-- functions:begin (written by tools/gen_kotlin.py) -->"
END = "<!-- functions:end -->"
BANNER = (
    "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
    "// Copyright (c) 2026 Kevin J. Rice\n"
)
HEAD = (
    "package com.ricemath.platesshells.kotlin\n\n"
    "import com.ricemath.platesshells.PlatesShells as JavaPlatesShells\n"
)
COMMENT = r"/\*\*((?:(?!\*/).)*)\*/\s*"
METHOD = re.compile(COMMENT + r"public static ([\w.]+) (\w+)\(([^)]*)\)", re.DOTALL)
RECORD = re.compile(COMMENT + r"public record (\w+)\(([^)]*)\)", re.DOTALL)
C_NAME = re.compile(r"rm_platesshells_(\w+)\(")
SCALARS = {"double": "Double", "float": "Float", "int": "Int", "long": "Long", "String": "String"}
ARRAYS = {
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "double[][]": "Array<DoubleArray>",
    "AnnularEdge[]": "Array<AnnularEdge>",
    "LevyEdge[]": "Array<LevyEdge>",
}
TO_JAVA = {"Plate", "PlateF32", "Measured", "MeasuredPlate"}
TO_KOTLIN = (
    "Result5",
    "Result4",
    "Result2",
    "ResultMoments",
    "ResultOffcentre",
    "Result5F32",
    "Result4F32",
    "Result2F32",
    "ResultMomentsF32",
    "ResultOffcentreF32",
    "SeriesResult",
    "Uncertain5",
    "Uncertain2",
)
FLOATS = {"float", "PlateF32", "float[]"}
UNCERTAIN = {"Measured", "MeasuredPlate"}
DEFAULTS = {"terms": "41", "corr": "null"}
NO_JAVA_CALL = "The Java package has no such call."
REASONS = {
    "_f32_u": "The Java package has no single-precision uncertain call; use the double call.",
    "note_text": "The Java package reads the note code inside Output and has no text call.",
}
UNITS = {
    "e": "modulus (pressure)",
    "h": "thickness (length)",
    "nu": "Poisson ratio (no unit)",
    "plate": "plate of e, h, nu",
    "edge": "edge code (no unit)",
    "edges": "two edge codes",
    "a": "radius or side (length)",
    "b": "inner radius or side (length)",
    "c": "load radius or width (length)",
    "r": "distance from the centre (length)",
    "q": "pressure (force per area)",
    "p": "force (force unit)",
    "radius": "radius (length)",
    "phi": "angle (radian)",
    "alpha": "angle (radian)",
    "g": "load (force per area)",
    "s": "load (force per area)",
    "r0": "distance (length)",
    "size": "sides [a, b] (length)",
    "at": "point [x, y] (length)",
    "loads": "[moment, shear] (per length of circle)",
    "x": "distance (length)",
    "load": "load point [x, y] (length)",
    "loadAt": "load point [xi, eta] (length)",
    "patch": "patch, four numbers (length)",
    "terms": "number of terms (count)",
    "maxTerms": "most terms (count)",
    "relTol": "relative tolerance (no unit)",
    "term": "term function",
    "code": "error code",
    "value": "all input values",
    "stdDev": "standard deviations (unit of each input)",
    "corr": "correlation matrix (no unit) or null",
}
OVERRIDES = {
    ("conicalRoofWeight", "s"): "distance along the roof (length)",
    ("circularOffcentre", "at"): "point [r, theta] (length, radian)",
    ("levyEdgesHydrostatic", "q"): "two pressures (force per area)",
    ("annularInnerLoad", "p"): "force on the inner edge (force unit)",
}
for _name in ("spherePressure", "cylinderPressure", "conePressure"):
    OVERRIDES[(_name, "p")] = "pressure (force per area)"
for _name in ("ellipsoidPressure", "torusPressure"):
    OVERRIDES[(_name, "p")] = "pressure (force per area)"
RESULTS = {
    "Result5": "w (length), slope (radian), mr, mt (moment per length), shear (force per length)",
    "Result4": "w (length), slope (radian), mx (moment per length), qx (force per length)",
    "Result2": "nMeridian, nHoop (force per length)",
    "ResultMoments": "w (length), mx, my, mxy (moment per length)",
    "ResultOffcentre": "w (length), mr, mt, mrt (moment per length)",
    "SeriesResult": "sum (unit of the terms), terms (count)",
    "Uncertain5": "w, slope, mr, mt, shear, each with stdDev, and warnings",
    "Uncertain2": "nMeridian, nHoop, each with stdDev, and warnings",
    "String": "text",
    "PlatesException.Kind": "error kind",
}


@dataclass(frozen=True)
class Param:
    """One Java parameter."""

    jtype: str
    name: str


@dataclass(frozen=True)
class Doc:
    """The parts of one Javadoc comment."""

    summary: str
    params: dict[str, str]
    ret: str
    throws: str


@dataclass(frozen=True)
class Method:
    """One public static Java method."""

    name: str
    ret: str
    params: tuple[Param, ...]
    doc: Doc


@dataclass(frozen=True)
class Record:
    """One Java record."""

    name: str
    params: tuple[Param, ...]
    doc: Doc


def parse_doc(body: str) -> Doc:
    """Split a Javadoc body into summary and tags."""
    lines = [re.sub(r"^\s*\*?\s?", "", ln).rstrip() for ln in body.strip().splitlines()]
    text = "\n".join(lines)
    head, *tags = re.split(r"\n?@", text)
    params: dict[str, str] = {}
    ret = throws = ""
    for tag in tags:
        word, _, rest = tag.partition(" ")
        rest = " ".join(rest.split())
        if word == "param":
            key, _, value = rest.partition(" ")
            params[key] = value
        elif word == "return":
            ret = rest
        elif word == "throws":
            throws = rest.partition(" ")[2]
    return Doc(" ".join(head.split()), params, ret, throws)


def parse_params(text: str) -> tuple[Param, ...]:
    """Parse a Java parameter list."""
    out = []
    for item in text.split(","):
        words = item.split()
        if words:
            out.append(Param(words[-2], words[-1]))
    return tuple(out)


def read_java() -> tuple[list[Method], list[Record]]:
    """Read the public static methods and the nested records of PlatesShells."""
    text = JAVA.read_text(encoding="utf-8")
    methods = [
        Method(m[3], m[2], parse_params(m[4]), parse_doc(m[1])) for m in METHOD.finditer(text)
    ]
    records = [Record(m[2], parse_params(m[3]), parse_doc(m[1])) for m in RECORD.finditer(text)]
    return methods, records


def snake(name: str) -> str:
    """Return the snake case of a camel case name."""
    return re.sub(r"(?<!^)(?=[A-Z])", "_", name).lower()


def camel(name: str) -> str:
    """Return the camel case of a snake case name."""
    first, *rest = name.split("_")
    return first + "".join(w.capitalize() for w in rest)


def c_name(method: Method) -> str:
    """Return the C function name (without the prefix) that a Java method calls."""
    types = {p.jtype for p in method.params}
    if method.name.endswith("Propagate"):
        return snake(method.name.removesuffix("Propagate")) + "_propagate"
    suffix = "_u" if types & UNCERTAIN else "_f32" if types & FLOATS else ""
    return snake(method.name) + suffix


def base_name(cname: str) -> str:
    """Return the C name without the precision and uncertain endings."""
    return re.sub(r"(_f32)?(_u|_propagate)?$", "", cname)


def ktype(jtype: str) -> str:
    """Map a Java type to its Kotlin type."""
    if jtype == "Term":
        return "(Long) -> Double"
    if jtype == "PlatesException.Kind":
        return "ErrorKind"
    return SCALARS.get(jtype) or ARRAYS.get(jtype) or jtype


def kparam(param: Param) -> str:
    """Return one Kotlin parameter with its default value."""
    kind = ktype(param.jtype)
    default = DEFAULTS.get(param.name)
    if param.name == "terms" and param.jtype != "int":
        default = None
    if default == "null":
        return f"{param.name}: {kind}? = null"
    return f"{param.name}: {kind}" + (f" = {default}" if default else "")


def jarg(param: Param) -> str:
    """Return the Java call argument for a Kotlin parameter."""
    if param.jtype in TO_JAVA:
        return f"{param.name}.toJava()"
    if param.jtype == "Term":
        return f"JavaPlatesShells.Term {{ index -> {param.name}(index) }}"
    return param.name


def kdoc(doc: Doc, params: tuple[Param, ...], extra: str, indent: str) -> list[str]:
    """Write a KDoc comment."""
    lines = [doc.summary, ""]
    lines += [extra] if extra else []
    lines += [f"@param {p.name} {doc.params.get(p.name, 'input')}" for p in params]
    lines += [f"@return {doc.ret}"] if doc.ret else []
    lines += [f"@throws PlatesException {doc.throws}"] if doc.throws else []
    return [f"{indent}/**"] + [f"{indent} * {ln}".rstrip() for ln in lines] + [f"{indent} */"]


def kfunction(method: Method) -> list[str]:
    """Write one wrapper function."""
    extra = f"C function: `rm_platesshells_{c_name(method)}`\n"
    extra = extra.strip()
    out = kdoc(method.doc, method.params, extra, "    ")
    plist = ", ".join(kparam(p) for p in method.params)
    call = f"JavaPlatesShells.{method.name}({', '.join(jarg(p) for p in method.params)})"
    if method.ret in TO_KOTLIN:
        call += ".toKotlin()"
    out.append(f"    fun {method.name}({plist}): {ktype(method.ret)} =")
    out.append(f"        {call}")
    return [*out, ""]


def render_functions(methods: list[Method]) -> str:
    """Write PlatesShells.kt."""
    lines = [BANNER.rstrip(), "", HEAD]
    lines.append("/** Plate and shell calculations over the Java package. */")
    lines.append("object PlatesShells {")
    for method in methods:
        lines += kfunction(method)
    lines[-1:] = ["}"]
    return "\n".join(lines) + "\n"


def krecord(record: Record) -> list[str]:
    """Write one data class with its conversion."""
    docs = record.doc.params
    props = [f"@property {p.name} {docs.get(p.name, 'component')}" for p in record.params]
    out = ["/**", f" * {record.doc.summary}"] + [f" * {ln}" for ln in props] + [" */"]
    fields = ", ".join(f"val {p.name}: {ktype(p.jtype)}" for p in record.params)
    out.append(f"data class {record.name}({fields})")
    out.append("")
    java = f"JavaPlatesShells.{record.name}"
    if record.name.startswith("Plate"):
        args = ", ".join(p.name for p in record.params)
        out.append(f"internal fun {record.name}.toJava(): {java} = {java}({args})")
    else:
        args = ", ".join(f"{p.name}()" for p in record.params)
        out.append(f"internal fun {java}.toKotlin(): {record.name} = {record.name}({args})")
    return [*out, ""]


def render_records(records: list[Record]) -> str:
    """Write Records.kt."""
    lines = [BANNER.rstrip(), "", HEAD]
    for record in records:
        lines += krecord(record)
    return "\n".join(lines).rstrip() + "\n"


def header_names() -> list[str]:
    """Return the C function names of the headers, without the prefix."""
    names: set[str] = set()
    for path in HEADERS:
        names |= set(C_NAME.findall(path.read_text(encoding="utf-8")))
    return sorted(names)


def render_tsv(methods: list[Method]) -> str:
    """Write the list of C functions that the Java package has not."""
    have = {c_name(m) for m in methods}
    lines = []
    for name in header_names():
        if name in have:
            continue
        reason = next((r for k, r in REASONS.items() if name.endswith(k)), NO_JAVA_CALL)
        lines.append(f"rm_platesshells_{name}\t{reason}")
    return "\n".join(lines) + "\n"


def plain_words() -> dict[str, str]:
    """Read the In plain words paragraph of each function of functions.md."""
    text = FUNCTIONS_MD.read_text(encoding="utf-8")
    out = {}
    for m in re.finditer(
        r"^### `([a-z][a-z0-9_]*)`\s*\n(.*?)(?=^#{1,3} |\Z)", text, re.MULTILINE | re.DOTALL
    ):
        para = re.search(r"\*\*In plain words:\*\*\s*(.*?)(?:\n\s*\n|\Z)", m[2], re.DOTALL)
        if para:
            out[m[1]] = " ".join(para[1].split())
    return out


def unit_of(method: Method, param: Param) -> str:
    """Return the unit text of one input."""
    if param.jtype in UNCERTAIN:
        param = Param("double", param.name)
    return OVERRIDES.get((method.name, param.name)) or UNITS.get(param.name, "input")


def forms_of(group: list[Method]) -> str:
    """Name the forms of one function."""
    names = []
    for method in group:
        types = {p.jtype for p in method.params}
        if method.name.endswith("Propagate"):
            names.append(f"propagate (`{method.name}`)")
        elif types & UNCERTAIN:
            names.append("uncertain")
        else:
            names.append("float" if types & FLOATS else "double")
    return ", ".join(dict.fromkeys(names))


def table_row(group: list[Method]) -> str:
    """Write the table line of one function."""
    first = next((m for m in group if m.params and not m.name.endswith("Propagate")), group[0])
    inputs = "; ".join(f"`{p.name}`: {unit_of(first, p)}" for p in first.params) or "none"
    result = RESULTS.get(first.ret, "")
    return f"| `{first.name}` | {forms_of(group)} | {inputs} | {result} |"


def groups(methods: list[Method]) -> dict[str, list[Method]]:
    """Group the Java methods by the C function they share."""
    out: dict[str, list[Method]] = {}
    for method in methods:
        out.setdefault(base_name(c_name(method)), []).append(method)
    return out


def render_page_block(methods: list[Method]) -> str:
    """Write the function table and the function sections of the page."""
    grouped = groups(methods)
    rows = ["| Function | Forms | Inputs with units | Result with unit |", "|---|---|---|---|"]
    rows += [table_row(g) for g in grouped.values()]
    words = plain_words()
    sections = []
    for name, text in words.items():
        group = grouped.get(name)
        if group:
            call = next(m for m in group if not m.name.endswith("Propagate"))
            plist = ", ".join(f"{p.name}: {ktype(p.jtype)}" for p in call.params)
            sections.append(
                f"### `{call.name}`\n\n**In plain words:** {text}\n\n"
                f"**Kotlin call:** `PlatesShells.{call.name}({plist})`"
            )
    return "\n".join(rows) + "\n\n" + "\n\n".join(sections) + "\n"


def splice_page(block: str) -> str:
    """Return the page with the block between the two markers replaced."""
    text = PAGE.read_text(encoding="utf-8")
    head, found, rest = text.partition(BEGIN)
    _, found_end, tail = rest.partition(END)
    if not found or not found_end:
        message = "kotlin/README.md has no function markers"
        raise SystemExit(message)
    return f"{head}{BEGIN}\n\n{block}\n{END}{tail}"


def outputs() -> dict[Path, str]:
    """Return each generated file with its text."""
    methods, records = read_java()
    return {
        OUT_DIR / "Records.kt": render_records(records),
        OUT_DIR / "PlatesShells.kt": render_functions(methods),
        TSV: render_tsv(methods),
        PAGE: splice_page(render_page_block(methods)),
    }


def main() -> int:
    """Write the files, or with --check compare them."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail when a file differs")
    args = parser.parse_args()
    bad = 0
    for path, text in outputs().items():
        current = path.read_text(encoding="utf-8") if path.exists() else None
        if current == text:
            continue
        if args.check:
            name = path.relative_to(ROOT)
            sys.stderr.write(f"gen_kotlin: {name} differs; run tools/gen_kotlin.py\n")
            bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main())

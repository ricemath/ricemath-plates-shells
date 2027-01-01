"""Write the Swift wrapper files and the function table of the page from the C headers.

The input is the two C headers and `docs/pages/functions.md`. The output is
`Types.swift` and `Functions.swift` in `swift/Sources/RiceMathPlatesShells/`,
`swift/not-in-this-package.tsv` and the part of `swift/README.md` between two marker comments.
With `--check` nothing is written and a difference is an error.
"""

import argparse
import re
import sys
from dataclasses import dataclass
from itertools import starmap
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from gen_kotlin import plain_words

ROOT = Path(__file__).resolve().parent.parent
HEADERS = (
    ROOT / "capi/include/ricemath_platesshells.h",
    ROOT / "capi/include/ricemath_platesshells_uncertain.h",
)
OUT_DIR = ROOT / "swift/Sources/RiceMathPlatesShells"
TSV = ROOT / "swift/not-in-this-package.tsv"
PAGE = ROOT / "swift/README.md"
BEGIN = "<!-- functions:begin (written by tools/gen_swift.py) -->"
END = "<!-- functions:end -->"
BANNER = (
    "// DO NOT EDIT: written by tools/gen_swift.py from the C headers.\n"
    "// Copyright (c) 2026 Kevin J. Rice\n\n"
    "import CRiceMathPlatesShells\n\n"
)
PROTO = re.compile(r"^int32_t rm_platesshells_(\w+)\((.*)\);", re.MULTILINE)
STRUCT = re.compile(
    r"^typedef struct (RmPlatesshells\w+) \{ (.*?) \} \w+;", re.MULTILINE
)
HAND = {
    "series_sum_st": "seriesSumSt(maxTerms: Int, relTol: Double, term: (Int) -> Double)",
    "series_sum_aitken": "seriesSumAitken(maxTerms: Int, relTol: Double, term: (Int) -> Double)",
    "version": "version",
    "error_kind": "errorKind(code: Int32)",
    "error_kind_name": "errorKindName(code: Int32)",
    "note_text": "noteText(note: Int32)",
}
SERIES_IN = "`maxTerms`: most terms (count); `relTol`: relative tolerance (no unit); `term`: term"
SERIES_OUT = "sum (unit of the terms), terms (count)"
HAND_ROWS = (
    ("seriesSumSt", "series sum, method ST", SERIES_IN, SERIES_OUT),
    (
        "seriesSumAitken",
        "series sum, method A2",
        SERIES_IN + " (at least 3)",
        SERIES_OUT,
    ),
    ("version", "text", "none", "version text"),
    ("errorKind", "code", "`code`: error code", "error kind"),
    ("errorKindName", "code", "`code`: error code", "text"),
    ("noteText", "code", "`note`: note code of a result", "text"),
)
SIZES = {"patch": 4}
SKIP = {"error_kind", "series_sum_st", "series_sum_aitken"}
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
    "load_at": "load point [xi, eta] (length)",
    "patch": "patch, four numbers (length)",
    "terms": "number of terms (count)",
    "value": "all input values",
    "std_dev": "standard deviations (unit of each input)",
    "corr": "correlation matrix (no unit) or nil",
}
OVERRIDES = {
    ("conical_roof_weight", "s"): "distance along the roof (length)",
    ("circular_offcentre", "at"): "point [r, theta] (length, radian)",
    ("levy_edges_hydrostatic", "q"): "two pressures (force per area)",
    ("annular_inner_load", "p"): "force on the inner edge (force unit)",
    ("annular_ring", "c"): "ring radius (length)",
    ("annular_ring", "p"): "total force on the ring (force unit)",
    ("circular_offcentre", "c"): "load radius (length)",
    ("circular_offcentre", "p"): "force (force unit)",
    ("circular_point", "p"): "force (force unit)",
    ("navier_point", "p"): "force (force unit)",
    ("levy_edges_point", "p"): "force (force unit)",
}
for _name in ("sphere", "cylinder", "cone", "ellipsoid", "torus"):
    OVERRIDES[(f"{_name}_pressure", "p")] = "pressure (force per area)"
RESULTS = {
    "Result5": "w (length), slope (radian), mr, mt (moment per length), shear (force per length)",
    "Result4": "w (length), slope (radian), mx (moment per length), qx (force per length)",
    "Result2": "nMeridian, nHoop (force per length)",
    "ResultMoments": "w (length), mx, my, mxy (moment per length)",
    "ResultOffcentre": "w (length), mr, mt, mrt (moment per length)",
    "Uncertain5": "w, slope, mr, mt, shear, each with stdDev and note",
    "Uncertain2": "nMeridian, nHoop, each with stdDev and note",
}
NUMBERS = {"double": "Double", "float": "Float"}
MEASURED = {"rm_measured": "Measured", "rm_measured_f32": "MeasuredF32"}
MEASURED_OUT = {
    "rm_measured_out": "MeasuredOut",
    "rm_measured_out_f32": "MeasuredOutF32",
}
FIXED_TYPES = """\
/// A number with a standard deviation, in double precision.
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double

    public init(value: Double, stdDev: Double) {
        self.value = value
        self.stdDev = stdDev
    }

    /// A number with no uncertainty.
    public static func exact(_ value: Double) -> Measured {
        Measured(value: value, stdDev: 0)
    }

    var c: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}

/// A number with a standard deviation, in single precision.
public struct MeasuredF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float

    public init(value: Float, stdDev: Float) {
        self.value = value
        self.stdDev = stdDev
    }

    /// A number with no uncertainty.
    public static func exact(_ value: Float) -> MeasuredF32 {
        MeasuredF32(value: value, stdDev: 0)
    }

    var c: rm_measured_f32 { rm_measured_f32(value: value, std_dev: stdDev) }
}

/// A result with its standard deviation and note, in double precision.
public struct MeasuredOut: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public var note: Int32

    init(_ c: rm_measured_out) {
        value = c.value
        stdDev = c.std_dev
        note = c.note
    }

    /// True when the value and the standard deviation can be used.
    public var isAvailable: Bool { note & 255 != 2 }
}

/// A result with its standard deviation and note, in single precision.
public struct MeasuredOutF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float
    public var note: Int32

    init(_ c: rm_measured_out_f32) {
        value = c.value
        stdDev = c.std_dev
        note = c.note
    }

    /// True when the value and the standard deviation can be used.
    public var isAvailable: Bool { note & 255 != 2 }
}

/// An edge of a solid or annular round plate.
public enum Edge: Int32, Sendable {
    case simplySupported = 0
    case clamped = 1
}

/// An edge of an annular plate, in the order of the C library.
public enum AnnularEdge: Int32, Sendable {
    case simplySupported = 0
    case clamped = 1
    case guided = 2
    case free = 3
}

/// An edge of a Levy plate, in the order of the C library.
public enum LevyEdge: Int32, Sendable {
    case simplySupported = 0
    case clamped = 1
    case free = 2
}

"""


@dataclass(frozen=True)
class Arg:
    """One argument of a wrapper: its declaration, its set-up lines and its call text."""

    name: str
    decl: str
    pre: tuple[str, ...]
    call: str


@dataclass(frozen=True)
class Proto:
    """One C function with its comment."""

    name: str
    params: tuple[tuple[str, str], ...]
    doc: str


def camel(name: str) -> str:
    """Return the camel case of a snake case name."""
    head, *tail = name.split("_")
    return head + "".join(w.capitalize() for w in tail)


def swift_type(ctype: str) -> str:
    """Return the Swift type name of a C struct type name."""
    return ctype.removeprefix("RmPlatesshells").replace("_f32", "F32")


def read_protos() -> list[Proto]:
    """Read the function prototypes and their comments from the headers."""
    out = []
    for path in HEADERS:
        text = path.read_text(encoding="utf-8")
        for m in PROTO.finditer(text):
            if m[1] in SKIP or m[1].endswith(("_ratio", "_i64")):
                continue
            before = text[: m.start()].rstrip()
            doc = ""
            if before.endswith("*/"):
                doc = " ".join(before[before.rfind("/*") + 2 : -2].split())
            params = []
            for item in m[2].split(","):
                words = item.replace("*", " * ").split()
                kind = " ".join(words[:-1]).replace(" * ", "*").replace(" *", "*")
                params.append((kind, words[-1]))
            out.append(Proto(m[1], tuple(params), doc))
    return out


def classify(proto: Proto, ctype: str, name: str) -> Arg | None:
    """Map one C parameter to a wrapper argument."""
    plain = ctype.replace("const ", "")
    lone = plain.rstrip("*")
    if name == "detail" or name.startswith("out"):
        return None
    if plain.endswith("*") and lone.startswith("RmPlatesshells"):
        kind = swift_type(lone)
        return Arg(name, f"{name}: {kind}", (f"var c_{name} = {name}.c",), f"&c_{name}")
    if name == "edge":
        return Arg(name, "edge: Edge", (), "edge.rawValue")
    if name == "edges":
        kind = "AnnularEdge" if proto.name.startswith("annular") else "LevyEdge"
        pre = (
            'try need(edges.count, 2, "edges")',
            "let c_edges = edges.map(\\.rawValue)",
        )
        return Arg(name, f"edges: [{kind}]", pre, "c_edges")
    return classify_value(proto, ctype, name)


def classify_value(proto: Proto, ctype: str, name: str) -> Arg:
    """Map one number, array or measured parameter to a wrapper argument."""
    plain = ctype.replace("const ", "")
    lone = plain.rstrip("*")
    if plain in NUMBERS:
        return Arg(camel(name), f"{camel(name)}: {NUMBERS[plain]}", (), camel(name))
    if plain == "uint32_t":
        call = f"UInt32(clamping: {camel(name)})"
        return Arg(camel(name), f"{camel(name)}: Int = 41", (), call)
    if plain.endswith("*") and lone in NUMBERS:
        pre = (f'try need({camel(name)}.count, {SIZES.get(name, 2)}, "{name}")',)
        return Arg(camel(name), f"{camel(name)}: [{NUMBERS[lone]}]", pre, camel(name))
    if plain in MEASURED:
        return Arg(
            camel(name), f"{camel(name)}: {MEASURED[plain]}", (), f"{camel(name)}.c"
        )
    message = f"gen_swift: no rule for {proto.name} {ctype} {name}"
    raise SystemExit(message)


def out_type(proto: Proto) -> str:
    """Return the C struct name of the output of a function."""
    for ctype, name in proto.params:
        if name == "out":
            return ctype.rstrip("*")
    return ""


def input_count(protos: dict[str, Proto], name: str) -> int:
    """Return the number of input values of a propagate function."""
    twin = protos[name.removesuffix("_propagate") + "_u"]
    plate = sum(1 for c, _ in twin.params if "MeasuredPlate" in c)
    return 3 * plate + sum(1 for c, _ in twin.params if c in MEASURED)


def wrapper(proto: Proto, protos: dict[str, Proto]) -> tuple[str, str, str]:
    """Return the Swift name, the signature and the text of one wrapper."""
    prop = proto.name.endswith("_propagate")
    base = re.sub(r"(_f32)?(_u|_propagate)?$", "", proto.name)
    swift = camel(base) + ("Propagate" if prop else "")
    cname = f"`rm_platesshells_{proto.name}`"
    doc = f"    /// {proto.doc or swift}\n    ///\n    /// C function: {cname}.\n"
    if prop:
        return propagate_wrapper(proto, protos, swift, doc)
    args = [a for c, n in proto.params if (a := classify(proto, c, n))]
    result = swift_type(out_type(proto))
    sig = f"{swift}({', '.join(a.decl for a in args)}) throws -> {result}"
    lines = [line for a in args for line in a.pre]
    lines += [
        f"var out = {out_type(proto)}()",
        "var detail = RmPlatesshellsErrorDetail()",
    ]
    call = ", ".join([a.call for a in args] + ["&out", "&detail"])
    lines += [
        f"let code = rm_platesshells_{proto.name}({call})",
        "try check(code, detail)",
    ]
    lines += [f"return {result}(out)"]
    body = "".join(f"        {ln}\n" for ln in lines)
    return swift, sig, f"{doc}    public static func {sig} {{\n{body}    }}\n"


def propagate_wrapper(
    proto: Proto, protos: dict[str, Proto], swift: str, doc: str
) -> tuple[str, str, str]:
    """Return the text of one propagate wrapper."""
    twin = protos[proto.name.removesuffix("_propagate") + "_u"]
    count = input_count(protos, proto.name)
    outputs = 5 if "Uncertain5" in out_type(twin) else 2
    has_edge = any(n == "edge" for _, n in proto.params)
    tail = "value: [Double], stdDev: [Double], corr: [[Double]]? = nil"
    decl = ["edge: Edge, "] * has_edge + [tail]
    sig = f"{swift}({''.join(decl)}) throws -> Propagation"
    lead = "edge.rawValue, " * has_edge
    call = f"rm_platesshells_{proto.name}({lead}v, s, c, ov, os, on, og, d)"
    body = (
        f"        try propagate(inputs: {count}, outputs: {outputs}, value: value, "
        f"stdDev: stdDev, corr: corr) {{ v, s, c, ov, os, on, og, d in\n"
        f"            {call}\n        }}\n"
    )
    return swift, sig, f"{doc}    public static func {sig} {{\n{body}    }}\n"


def swift_field(ctype: str) -> str:
    """Return the Swift type of a struct field."""
    return NUMBERS.get(ctype) or MEASURED.get(ctype) or MEASURED_OUT.get(ctype, ctype)


def render_struct(cname: str, body: str) -> str:
    """Write one Swift struct for a C struct."""
    fields = [tuple(f.split()) for f in body.split(";") if f.strip()]
    kind = swift_type(cname)
    lines = [
        f"/// The C struct `{cname}`.",
        f"public struct {kind}: Sendable, Equatable {{",
    ]
    lines += [f"    public var {camel(n)}: {swift_field(t)}" for t, n in fields]
    params = ", ".join(f"{camel(n)}: {swift_field(t)}" for t, n in fields)
    lines += ["", f"    public init({params}) {{"]
    lines += [f"        self.{camel(n)} = {camel(n)}" for _, n in fields]
    lines += ["    }", ""]
    if "Result" in kind or "Uncertain" in kind:
        lines += [f"    init(_ c: {cname}) {{"]
        for t, n in fields:
            conv = f"{swift_field(t)}(c.{n})" if t in MEASURED_OUT else f"c.{n}"
            lines += [f"        {camel(n)} = {conv}"]
        lines += ["    }"]
        if all(t in NUMBERS for t, _ in fields):
            items = ", ".join(f"Double({camel(n)})" for _, n in fields)
            lines += ["", "    /// The values in the order of the fields."]
            lines += [f"    public var components: [Double] {{ [{items}] }}"]
    else:
        args = ", ".join(
            f"{n}: {camel(n)}" + (".c" if "Measured" in t or t in MEASURED else "")
            for t, n in fields
        )
        lines += [f"    var c: {cname} {{ {cname}({args}) }}"]
    return "\n".join([*lines, "}", ""]) + "\n"


def render_types() -> str:
    """Write Types.swift."""
    text = "".join(path.read_text(encoding="utf-8") for path in HEADERS)
    out = [BANNER.rstrip(), "", FIXED_TYPES.rstrip(), ""]
    for m in STRUCT.finditer(text):
        if m[1].endswith(("_ratio", "_i64")):
            continue
        if "ErrorDetail" in m[1]:
            continue
        out.append(render_struct(m[1], m[2]))
    return "\n".join(out).rstrip() + "\n"


def render_functions(wrappers: list[tuple[str, str, str]]) -> str:
    """Write Functions.swift."""
    out = [BANNER.rstrip(), "", "extension PlatesShells {"]
    out.append("\n".join(w[2] for w in wrappers).rstrip())
    return "\n".join(out) + "\n}\n"


def render_tsv() -> str:
    """Write the list of C functions that this package does not call."""
    names = sorted(
        {
            n
            for path in HEADERS
            for n in re.findall(r"rm_platesshells_(\w+)\(", path.read_text())
            if n.endswith(("_ratio", "_i64"))
        }
    )
    return "".join(
        f"rm_platesshells_{n}\tthe forms of this language come with its own task\n"
        for n in names
    )


def forms_of(group: list[Proto]) -> str:
    """Name the forms of one function."""
    names = []
    for proto in group:
        if proto.name.endswith("_propagate"):
            names.append("propagate (`" + camel(proto.name) + "`)")
        elif proto.name.endswith("_u"):
            names.append("uncertain float" if "_f32" in proto.name else "uncertain")
        else:
            names.append("float" if proto.name.endswith("_f32") else "double")
    return ", ".join(names)


def table_row(base: str, group: list[Proto]) -> str:
    """Write the table line of one function."""
    first = next(p for p in group if not p.name.endswith(("_u", "_propagate", "_f32")))
    parts = []
    for _, name in first.params:
        if name != "detail" and not name.startswith("out"):
            unit = OVERRIDES.get((base, name)) or UNITS.get(name, "input")
            parts.append(f"`{camel(name)}`: {unit}")
    result = RESULTS.get(swift_type(out_type(first)), "")
    return f"| `{camel(base)}` | {forms_of(group)} | {'; '.join(parts)} | {result} |"


def render_page_block(protos: list[Proto], wrappers: dict[str, str]) -> str:
    """Write the function table and the function sections of the page."""
    groups: dict[str, list[Proto]] = {}
    for proto in protos:
        key = re.sub(r"(_f32)?(_u|_propagate)?$", "", proto.name)
        groups.setdefault(key, []).append(proto)
    rows = [
        "| Function | Forms | Inputs with units | Result with unit |",
        "|---|---|---|---|",
    ]
    rows += starmap(table_row, groups.items())
    rows += [f"| `{n}` | {f} | {i} | {r} |" for n, f, i, r in HAND_ROWS]
    words = plain_words()
    sections = []
    for name, text in words.items():
        sig = wrappers.get(name) or HAND.get(name)
        if sig:
            sections.append(
                f"### `{camel(name)}`\n\n**In plain words:** {text}\n\n**Swift call:** `{sig}`"
            )
    missing = sorted(set(words) - set(wrappers) - set(HAND))
    note = ""
    if missing:
        note = "Not in this language: " + ", ".join(f"`{n}`" for n in missing) + "\n\n"
    return "\n".join(rows) + "\n\n" + note + "\n\n".join(sections) + "\n"


def splice_page(block: str) -> str:
    """Return the page with the block between the two markers replaced."""
    text = PAGE.read_text(encoding="utf-8")
    if BEGIN not in text or END not in text:
        message = "swift/README.md has no function markers"
        raise SystemExit(message)
    head = text.split(BEGIN, 1)[0]
    tail = text.split(END, 1)[1]
    return head + BEGIN + "\n\n" + block + "\n" + END + tail


def outputs() -> dict[Path, str]:
    """Return each generated file with its text."""
    protos = read_protos()
    by_name = {p.name: p for p in protos}
    made = [wrapper(p, by_name) for p in protos]
    signatures = {}
    for proto, item in zip(protos, made, strict=True):
        key = re.sub(r"(_f32)?(_u|_propagate)?$", "", proto.name)
        if not proto.name.endswith(("_u", "_propagate", "_f32")):
            signatures[key] = item[1].split(" throws")[0]
    return {
        OUT_DIR / "Types.swift": render_types(),
        OUT_DIR / "Functions.swift": render_functions(made),
        TSV: render_tsv(),
        PAGE: splice_page(render_page_block(protos, signatures)),
    }


def stale_files(files: dict[Path, str]) -> list[Path]:
    """Return the files whose text differs from the generated text."""
    return [
        path
        for path, text in files.items()
        if not path.exists() or path.read_text(encoding="utf-8") != text
    ]


def main() -> int:
    """Write the files, or with --check compare them."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail when a file differs")
    args = parser.parse_args()
    files = outputs()
    stale = stale_files(files)
    if args.check:
        for path in stale:
            sys.stderr.write(
                f"gen_swift: {path.relative_to(ROOT)} differs; run tools/gen_swift.py\n"
            )
        return int(bool(stale))
    for path in stale:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(files[path], encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())

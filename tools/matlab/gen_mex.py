"""Generate the MATLAB/Octave gateway table and wrappers from the C header.

Usage: python3 -I tools/matlab/gen_mex.py [--check | --list]
Writes matlab/generated/. With --check it regenerates in memory and fails with a diff.
"""

import difflib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi" / "include" / "ricemath_platesshells.h"
UHEADER = ROOT / "capi" / "include" / "ricemath_platesshells_uncertain.h"
OUT = ROOT / "matlab" / "generated"
PKG = OUT / "+ricemath" / "+platesshells"
COPYRIGHT = next(
    ln for ln in (ROOT / "LICENSE-MIT").read_text().splitlines() if ln.startswith("Copyright")
)
VEC_LEN = {"loads": 2, "size": 2, "at": 2, "patch": 4, "load": 2, "load_at": 2}
LEN = "length (consistent units)"
UNITS = {
    "plate": "[E, h, nu]: Young modulus, thickness, Poisson ratio (1x3 real)",
    "edge": "edge code (integer scalar)",
    "edges": "two integer edge codes: inner/outer for annular; lower/upper for Levy",
    "load_at": "[x, y]: interior load point (1x2 real)",
    "terms": "number of series terms (integer scalar)",
    "term": "function handle: term(k), with k counted from zero; one real finite scalar",
    "max_terms": "integer scalar, 1..2^32-1 for ST, 3..2^32-1 for Aitken",
    "rel_tol": "finite positive relative tolerance (dimensionless scalar)",
    "a": LEN,
    "b": LEN,
    "c": LEN,
    "r": LEN,
    "r0": LEN,
    "radius": LEN,
    "x": LEN,
    "s": "length or load per area (consistent units)",
    "alpha": "angle in radian",
    "phi": "angle in radian",
    "q": "pressure (consistent units)",
    "p": "pressure or force (consistent units)",
    "g": "load per shell area (consistent units)",
    "loads": "[m0, q0]: edge moment and shear (1x2 real)",
    "size": "[lx, ly]: plate sides (1x2 real)",
    "at": "[x, y]: point (1x2 real)",
    "patch": "[xi, eta, u, v]: patch (1x4 real)",
    "load": "[x, y]: load point (1x2 real)",
}
Func = tuple[str, str, list[str], list[str], list[str], str]
PROTO = re.compile(r"/\* (.*?) \*/\nint32_t (rm_platesshells_\w+)\(([^)]*)\);")
STRUCT = re.compile(r"typedef struct (RmPlatesshellsResult\w+) \{([^}]*)\}")


def kind_of(pname: str) -> str:
    """Return the argument kind letter of one C parameter."""
    fixed = {"plate": "P", "edge": "E", "edges": "B", "terms": "T"}
    if pname in fixed:
        return fixed[pname]
    return str(VEC_LEN[pname]) if pname in VEC_LEN else "s"


def parse() -> list[Func]:
    """Return one tuple per double precision result or callback function."""
    text = HEADER.read_text()
    structs = {}
    for name, body in STRUCT.findall(text):
        structs[name] = re.findall(r"double (\w+);", body)
    funcs = []
    for doc, cname, params in PROTO.findall(text):
        name = cname[len("rm_platesshells_") :]
        if "RmPlatesshellsTermFn term" in params:
            funcs.append(
                (
                    name,
                    doc,
                    ["T", "s", "F"],
                    ["max_terms", "rel_tol", "term"],
                    ["sum", "terms"],
                    "",
                )
            )
            continue
        if name.endswith(("_f32", "_ratio", "_i64")) or not re.search(r"\bout\b", params):
            continue
        kinds, names, result = [], [], ""
        for par in [p.strip() for p in params.split(",")]:
            ptype, pname = par.rsplit(" ", 1)
            pname = pname.lstrip("*")
            if pname == "out":
                result = ptype.split()[0]
            elif pname != "detail":
                kinds.append(
                    "2" if name == "levy_edges_hydrostatic" and pname == "q" else kind_of(pname)
                )
                names.append(pname)
        funcs.append((name, doc, kinds, names, structs[result], result))
    return funcs


UPROTO = re.compile(
    r"/\* Propagation form of `(\w+)`\. (\d+) inputs, (\d+) outputs\. \*/\n"
    r"int32_t rm_platesshells_\w+_propagate\(([^)]*)\);"
)


def uncertain_forms() -> dict[str, tuple[int, bool]]:
    """Map a function name to its input count and whether it takes an edge code."""
    text = UHEADER.read_text()
    return {n: (int(i), "int32_t edge" in par) for n, i, _o, par in UPROTO.findall(text)}


def input_names(fn: Func) -> list[str]:
    """Return the names of the real inputs in the plain order; a plate gives e, h, nu."""
    out: list[str] = []
    for kind, name in zip(fn[2], fn[3], strict=True):
        if kind == "P":
            out += ["e", "h", "nu"]
        elif kind == "s":
            out.append(name)
    return out


def uadapter(fn: Func, *, edge: bool) -> str:
    """Return the C adapter of the propagation form of one function."""
    name = fn[0]
    first = "edge, " if edge else ""
    return "\n".join(
        [
            f"static int32_t rm_callu_{name}(int32_t edge, const double *v, const double *s,",
            "                                 double *ov, double *os, int32_t *note, double *g,",
            "                                 RmPlatesshellsErrorDetail *d)",
            "{",
            "    (void)edge;",
            f"    return rm_platesshells_{name}_propagate({first}v, s, NULL, ov, os, note, g, d);",
            "}",
            "",
        ]
    )


def adapter(fn: Func, suffix: str) -> str:
    """Return the C adapter text of one function and one precision."""
    name, _doc, kinds, _names, fields, result = fn
    f32 = suffix == "f32"
    ctype = "float" if f32 else "double"
    sfx = "_f32" if f32 else ""
    lines = [
        f"static int32_t rm_call_{name}_{suffix}(const RmArgs *a, double *out,",
        "                                        RmPlatesshellsErrorDetail *d)",
        "{",
    ]
    if not result:
        lines += [
            "    uint32_t terms = 0;",
            f"    const int32_t code = rm_platesshells_{name}(a->term, a->ctx, a->terms,",
            "                                                        a->sc[0], out, &terms, d);",
            "    out[1] = (double)terms;",
            "    return code;",
            "}",
            "",
        ]
        return "\n".join(lines)
    call, si, vi = [], 0, 0
    for kind in kinds:
        if kind == "P":
            lines.append(
                f"    const RmPlatesshellsPlate{sfx} plate = {{({ctype})a->plate[0], "
                f"({ctype})a->plate[1], ({ctype})a->plate[2]}};"
            )
            call.append("&plate")
        elif kind == "B":
            call.append("a->edges")
        elif kind == "E":
            call.append("a->edge")
        elif kind == "T":
            call.append("a->terms")
        elif kind == "s":
            call.append(f"({ctype})a->sc[{si}]")
            si += 1
        else:
            n = int(kind)
            items = ", ".join(f"({ctype})a->vec[{vi}][{k}]" for k in range(n))
            lines.append(f"    const {ctype} v{vi}[{n}] = {{{items}}};")
            call.append(f"v{vi}")
            vi += 1
    lines.append(f"    {result}{sfx} r = {{{', '.join(['0'] * len(fields))}}};")
    args = ", ".join([*call, "&r", "d"])
    lines.extend(
        (f"    const int32_t code = rm_platesshells_{name}{sfx}({args});", "    if (code == 0) {")
    )
    lines += [f"        out[{k}] = (double)r.{field};" for k, field in enumerate(fields)]
    lines += ["    }", "    return code;", "}", ""]
    return "\n".join(lines)


def table(funcs: list[Func]) -> str:
    """Return the text of the gateway table header."""
    out = [
        "/* Generated by python3 -I tools/matlab/gen_mex.py. Do not edit by hand. */",
        "#ifndef RICEMATH_PLATESSHELLS_MEX_TABLE_H",
        "#define RICEMATH_PLATESSHELLS_MEX_TABLE_H",
        '#include "ricemath_platesshells_uncertain.h"',
        "",
        "typedef struct RmArgs {",
        "    double plate[3];",
        "    double sc[8];",
        "    double vec[3][4];",
        "    int32_t edge;",
        "    int32_t edges[2];",
        "    uint32_t terms;",
        "    RmPlatesshellsTermFn term;",
        "    void *ctx;",
        "} RmArgs;",
        "",
        "typedef int32_t (*RmAdapter)(const RmArgs *a, double *out, RmPlatesshellsErrorDetail *d);",
        "",
        "typedef int32_t (*RmUAdapter)(int32_t edge, const double *v, const double *s, double *ov,",
        "                              double *os, int32_t *note, double *g,",
        "                              RmPlatesshellsErrorDetail *d);",
        "",
        "typedef struct RmEntry {",
        "    const char *name;",
        "    const char *kinds;",
        "    int nres;",
        "    const char *fields;",
        "    RmAdapter f64;",
        "    RmAdapter f32;",
        "    RmUAdapter uncertain;",
        "    int nin;",
        "    const char *inputs;",
        "} RmEntry;",
        "",
    ]
    forms = uncertain_forms()
    for fn in funcs:
        out.append(adapter(fn, "f64"))
        if fn[5]:
            out.append(adapter(fn, "f32"))
        if fn[0] in forms:
            out.append(uadapter(fn, edge=forms[fn[0]][1]))
    out.append("static const RmEntry rm_table[] = {")
    for name, _doc, kinds, _names, fields, result in funcs:
        single = f"rm_call_{name}_f32" if result else "NULL"
        fn = (name, _doc, kinds, _names, fields, result)
        uncertain, nin = (f"rm_callu_{name}", forms[name][0]) if name in forms else ("NULL", 0)
        out.append(
            f'    {{"{name}", "{"".join(kinds)}", {len(fields)}, "{" ".join(fields)}", '
            f'rm_call_{name}_f64, {single}, {uncertain}, {nin}, "{" ".join(input_names(fn))}"}},'
        )
    out += ["};", "", "#endif", ""]
    return "\n".join(out)


UNCERTAIN_DOC = [
    "% Uncertainty (optional): pass a scalar struct with the fields value and std_dev for an",
    "% input; the plate is one struct whose fields hold 1x3 vectors. The result then holds",
    "% one struct (value, std_dev) per output, a gradient matrix and an unavailable struct.",
    "% A call without a struct is unchanged.",
    "%",
]


def wrapper(fn: Func) -> str:
    """Return the text of one MATLAB wrapper file."""
    name, doc, _kinds, names, fields, _r = fn
    if not _r:
        doc = "Sum term(k) from k = 0 with " + (
            "the small-term stop (ST)" if name.endswith("_st") else "Aitken delta-squared (A2)"
        )
    argl = ", ".join(names)
    lines = [
        f"function result = {name}({argl})",
        f"%{name.upper()} {doc.rstrip('.')}.",
        f"%   result = ricemath.platesshells.{name}({argl})",
        "%",
        "% Inputs (real arrays; scalar inputs broadcast, the shape of an array input is kept;",
        "% single input calls the single precision export and gives single):",
    ]
    if not _r:
        lines[-2:] = ["% Inputs (numeric scalars are converted to double; no array expansion):"]
    lines += [f"%   {n}: {UNITS.get(n, 'real number')}" for n in names]
    lines += [
        "%",
        "% Outputs:",
        f"%   result: struct with the fields {', '.join(fields)} (the C field names).",
        "%",
        "% Errors:",
        "%   ricemath:platesshells:<kind> with the field and reason of the C error detail,",
        "%   where kind is invalid_input, null_pointer, panic or unknown_error.",
        "%",
        f"% {COPYRIGHT}",
        f"    result = ricemath_platesshells_call('{name}'{''.join(', ' + n for n in names)});",
        "end",
        "",
    ]
    if _r and name in uncertain_forms():
        pos = lines.index("% Errors:")
        lines[pos:pos] = UNCERTAIN_DOC
    if not _r:
        pos = lines.index("% Outputs:") + 2
        lines[pos:pos] = [
            "%   sum: dimensionless double; terms: number used (double integer).",
            "%   Only the double precision C export is available.",
            "%   A callback exception is rethrown after the C call returns.",
            "%   Invalid input, a non-finite sum, or no stop rule gives invalid_input.",
            "%   ST is not a divergence test; check convergence separately.",
        ]
    return "\n".join(lines)


VERSION_M = f"""function text = version()
%VERSION The version of the C library as text.
%   text = ricemath.platesshells.version()
%
% Inputs: none.
%
% Outputs:
%   text: version text, for example 0.1.2.
%
% Errors: none.
%
% {COPYRIGHT}
    text = ricemath_platesshells_call('version');
end
"""


def generate() -> tuple[list[Func], dict[Path, str]]:
    """Return the bound functions and the map of path to file text."""
    funcs = parse()
    files = {
        OUT / "ricemath_platesshells_mex_table.h": table(funcs),
        OUT / "miss_hit.cfg": "enable: false\n",
        PKG / "version.m": VERSION_M,
    }
    for fn in funcs:
        files[PKG / f"{fn[0]}.m"] = wrapper(fn)
    return funcs, files


def check(files: dict[Path, str]) -> int:
    """Compare the files on disk with the generated text; print a diff."""
    bad = False
    for path, want in sorted(files.items()):
        have = path.read_text() if path.exists() else ""
        if have != want:
            bad = True
            sys.stdout.writelines(
                difflib.unified_diff(
                    have.splitlines(keepends=True),
                    want.splitlines(keepends=True),
                    f"a/{path.name}",
                    f"b/{path.name}",
                )
            )
    for path in sorted(OUT.rglob("*")):
        if path.is_file() and path not in files:
            bad = True
            print(f"stale generated file: {path.relative_to(ROOT)}")
    if bad:
        print("matlab/generated is out of date: run python3 -I tools/matlab/gen_mex.py")
    return 1 if bad else 0


def main(argv: list[str]) -> int:
    """Run the generator."""
    funcs, files = generate()
    if "--list" in argv:
        print("\n".join([fn[0] for fn in funcs] + ["version"]))
        return 0
    if "--check" in argv:
        return check(files)
    for path, text in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

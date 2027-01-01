"""Make the PHP package files from the C headers (--check: compare only).

The files written are php/src/declarations.h, php/src/Results.php, php/src/PlatesShells.php
and the function table of php/README.md between two marker comments.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = ("ricemath_platesshells.h", "ricemath_platesshells_uncertain.h")
PREFIX = "rm_platesshells_"
BEGIN = "<!-- php-functions:begin -->"
END = "<!-- php-functions:end -->"
SEC_BEGIN = "<!-- php-sections:begin -->"
SEC_END = "<!-- php-sections:end -->"
NOTE = "DO NOT EDIT: made by tools/gen_php.py from the C headers."
ARRAY_LENGTH = {
    "size": 2,
    "at": 2,
    "loads": 2,
    "patch": 4,
    "load": 2,
    "load_at": 2,
    "q": 2,
    "edges": 2,
}
OTHER_ROWS = {
    "error_kind": (
        "`code`: an error code of the library, as a whole number.",
        "the kind number.",
    ),
    "error_kind_name": (
        "`code`: an error code of the library, as a whole number.",
        "the name of the kind, as text.",
    ),
    "note_text": (
        "`note`: the note of an output, as a whole number.",
        "a short text for the note, as text.",
    ),
    "version": ("none.", "the version of the C library, as text."),
}
UNCERTAIN_NOTE = (
    " The measured forms give each number as an `Output`: value, "
    "standard deviation and note."
)
PROTO = re.compile(r"^(int32_t|const char \*)\s*(rm_platesshells_\w+)\((.*)\);$")
STRUCT = re.compile(r"^typedef struct (\w+) \{ (.*) \} \w+;$")


@dataclass(frozen=True)
class Param:
    """One C parameter: its type text and its name."""

    ctype: str
    name: str


@dataclass(frozen=True)
class Func:
    """One C function of a header."""

    name: str
    params: list[Param]
    doc: str
    uncertain: bool
    outputs: int
    inputs: int


def camel(name: str, *, first_upper: bool = False) -> str:
    """Return a snake_case name in camelCase (or PascalCase)."""
    parts = name.split("_")
    head = parts[0].capitalize() if first_upper else parts[0]
    return head + "".join(p.capitalize() for p in parts[1:])


def strip_comments(text: str) -> str:
    """Remove the C comments."""
    return re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)


def declarations(texts: list[str]) -> str:
    """Return the C declarations without comments and preprocessor lines, each one once."""
    seen: set[str] = set()
    lines: list[str] = []
    for text in texts:
        for raw in strip_comments(text).splitlines():
            line = raw.strip()
            skip = not line or line.startswith(("#", "extern")) or line == "}"
            if skip or line in seen:
                continue
            seen.add(line)
            lines.append(line)
    return f"/* {NOTE} */\n" + "\n".join(lines) + "\n"


def parse_params(text: str) -> list[Param]:
    """Split the parameter list of a prototype."""
    if text.strip() in {"", "void"}:
        return []
    out = []
    for item in text.split(", "):
        match = re.match(r"^(.*?)(\w+)$", item.strip())
        if match is None:
            message = f"cannot read the parameter '{item}'"
            raise ValueError(message)
        out.append(Param(match.group(1).strip(), match.group(2)))
    return out


def parse_functions(text: str, *, uncertain: bool) -> list[Func]:
    """Return the functions of one header, with the comment before each."""
    funcs = []
    pattern = re.compile(
        r"/\*((?:(?!\*/).)*)\*/\s*\n((?:int32_t|const char \*)[^\n]*\);)", re.DOTALL
    )
    for match in pattern.finditer(text):
        proto = PROTO.match(match.group(2).strip())
        if proto is None:
            continue
        doc = " ".join(match.group(1).split("  #")[0].split()).replace("*/", "")
        counts = re.search(r"(\d+) inputs, (\d+) outputs", doc)
        inputs, outputs = (
            (int(counts.group(1)), int(counts.group(2))) if counts else (0, 0)
        )
        funcs.append(
            Func(
                proto.group(2),
                parse_params(proto.group(3)),
                doc,
                uncertain,
                outputs,
                inputs,
            )
        )
    return funcs


def parse_structs(text: str) -> dict[str, list[Param]]:
    """Return the fields of each named struct typedef."""
    out: dict[str, list[Param]] = {}
    for raw in strip_comments(text).splitlines():
        match = STRUCT.match(raw.strip())
        if match:
            fields = [f.strip() for f in match.group(2).split(";") if f.strip()]
            out[match.group(1)] = [Param(*f.rsplit(" ", 1)) for f in fields]
    return out


def php_class(cname: str) -> str:
    """Return the PHP class name of a result struct."""
    return re.sub(r"^RmPlatesshells|_f32$", "", cname)


def result_classes(structs: dict[str, list[Param]]) -> str:
    """Return the PHP file with one readonly class for each result struct."""
    out = [
        "<?php",
        f"// {NOTE}",
        "declare(strict_types=1);",
        "",
        "namespace RiceMath\\PlatesShells;",
        "",
    ]
    for cname, fields in structs.items():
        simple = cname.startswith(("RmPlatesshellsResult", "RmPlatesshellsUncertain"))
        if not simple or cname.endswith("_f32"):
            continue
        kind = "Output" if "Uncertain" in cname else "float"
        out += [f"/** The result `{php_class(cname)}` of a call. */"]
        out += [f"final readonly class {php_class(cname)}", "{"]
        out += ["    public function __construct("]
        out += [f"        public {kind} ${camel(f.name)}," for f in fields]
        out += ["    ) {", "    }", "}", ""]
    return "\n".join(out)


def split_name(name: str) -> tuple[str, str, bool, bool]:
    """Return the base name, the C suffix kind, and the f32 and uncertain flags."""
    base = name.removeprefix(PREFIX)
    kind = "plain"
    for suffix, label in (("_propagate", "propagate"), ("_u", "measured")):
        if base.endswith(suffix):
            base, kind = base.removesuffix(suffix), label
    f32 = base.endswith("_f32")
    return base.removesuffix("_f32"), kind, f32, kind != "plain"


def method_name(name: str) -> str:
    """Return the PHP method name of a C function."""
    base, kind, f32, _ = split_name(name)
    suffix = {"plain": "", "propagate": "Propagate", "measured": "Measured"}[kind]
    if kind == "measured":
        return camel(base) + ("F32" if f32 else "") + suffix
    return camel(base) + ("F32" if f32 else "") + suffix


def edge_class(func: Func, param: Param) -> str:
    """Return the PHP enum for an edge parameter."""
    if param.name == "edge":
        return "Edge"
    return "LevyEdge" if "levy" in func.name else "AnnularEdge"


def marshal_edge(func: Func, param: Param) -> tuple[str, str, str]:
    """Return the PHP parameter text, the set-up line and the call argument of an edge."""
    var = "$" + camel(param.name)
    cls = edge_class(func, param)
    if param.name == "edge":
        return f"{cls} {var}", "", f"{var}->value"
    cvar = "$c" + camel(param.name, first_upper=True)
    return f"array {var}", f"{cvar} = Native::edges($ffi, {var}, {cls}::class);", cvar


def marshal(func: Func, param: Param) -> tuple[str, str, str]:
    """Return the PHP parameter text, the set-up line and the call argument."""
    name, ctype = param.name, param.ctype
    if name in {"edge", "edges"}:
        return marshal_edge(func, param)
    var = "$" + camel(name)
    cvar = "$c" + camel(name, first_upper=True)
    elem = "float" if "float" in ctype else "double"
    if "Plate" in ctype:
        php, helper = (
            ("MeasuredPlate", "mplate") if "Measured" in ctype else ("Plate", "plate")
        )
        cname = re.sub(r"const | \*|\*", "", ctype).strip()
        line = f"{cvar} = Native::{helper}($ffi, {var}, '{cname}');"
        return f"{php} {var}", line, f"FFI::addr({cvar})"
    if ctype.startswith("rm_measured"):
        line = f"{cvar} = Native::measured($ffi, {var}, '{ctype}');"
        return f"Measured {var}", line, cvar
    if ctype.endswith("*") and name in ARRAY_LENGTH:
        line = f"{cvar} = Native::floats($ffi, '{elem}', {var}, {ARRAY_LENGTH[name]}, '{name}');"
        return f"array {var}", line, cvar
    if ctype == "uint32_t":
        return f"int {var}", "", var
    return f"float {var}", "", var


def method_doc(func: Func) -> str:
    """Return the doc comment of a method."""
    return f"    /** {func.doc} (C function `{func.name}`) */"


def plain_method(func: Func, structs: dict[str, list[Param]]) -> str:
    """Return the PHP method of a function with an `out` struct."""
    params, setup, args = [], [], []
    result = ""
    for param in func.params:
        if param.name == "out":
            result = param.ctype.replace("const ", "").replace("*", "").strip()
            setup.append(f"$out = $ffi->new('{result}');")
            args.append("FFI::addr($out)")
        elif param.name == "detail":
            setup.append("$detail = Native::detail($ffi);")
            args.append("FFI::addr($detail)")
        else:
            text, line, arg = marshal(func, param)
            params.append(text)
            setup += [line] if line else []
            args.append(arg)
    fields = structs[result]
    items = []
    for field in fields:
        value = f"$out->{field.name}"
        if field.ctype.startswith("rm_measured_out"):
            items.append(f"new Output({value}->value, {value}->std_dev, {value}->note)")
        else:
            items.append(value)
    body = [
        "$ffi = Native::ffi();",
        *setup,
        f"$code = $ffi->{func.name}({', '.join(args)});",
        "Native::check($code, $detail);",
        f"return new {php_class(result)}({', '.join(items)});",
    ]
    return render(func, method_name(func.name), params, php_class(result), body)


def propagate_method(func: Func) -> str:
    """Return the PHP method of a propagation function."""
    has_edge = func.params[0].name == "edge"
    params = (["Edge $edge"] if has_edge else []) + ["array $value", "array $stdDev"]
    params.append("?array $corr = null")
    n, m = func.inputs, func.outputs
    lead = "$edge->value, " if has_edge else ""
    body = [
        "$ffi = Native::ffi();",
        f"$cValue = Native::floats($ffi, 'double', $value, {n}, 'value');",
        f"$cStd = Native::floats($ffi, 'double', $stdDev, {n}, 'stdDev');",
        f"$cCorr = $corr === null ? null : Native::matrix($ffi, $corr, {n});",
        f"$outValue = $ffi->new('double[{m}]');",
        f"$outStd = $ffi->new('double[{m}]');",
        f"$outNote = $ffi->new('int32_t[{m}]');",
        f"$outGrad = $ffi->new('double[{m * n}]');",
        "$detail = Native::detail($ffi);",
        (
            f"$code = $ffi->{func.name}({lead}$cValue, $cStd, $cCorr, $outValue, $outStd, "
            "$outNote, $outGrad, FFI::addr($detail));"
        ),
        "Native::check($code, $detail);",
        f"return Native::propagation($outValue, $outStd, $outNote, $outGrad, {m}, {n});",
    ]
    return render(func, method_name(func.name), params, "Propagation", body)


def series_method(func: Func) -> str:
    """Return the PHP method of a series function with a callback."""
    body = [
        "$ffi = Native::ffi();",
        "$failure = null;",
        "$callback = static function (int $k, mixed $context) use ($term, &$failure): float {",
        "    if ($failure !== null) {",
        "        return NAN;",
        "    }",
        "    try {",
        "        return (float) $term($k);",
        "    } catch (\\Throwable $error) {",
        "        $failure = $error;",
        "        return NAN;",
        "    }",
        "};",
        "$sum = $ffi->new('double');",
        "$used = $ffi->new('uint32_t');",
        "$detail = Native::detail($ffi);",
        (
            f"$code = $ffi->{func.name}($callback, null, $maxTerms, $relTol, "
            "FFI::addr($sum), FFI::addr($used), FFI::addr($detail));"
        ),
        "if ($failure !== null) {",
        "    throw $failure;",
        "}",
        "Native::check($code, $detail);",
        "return new SeriesResult($sum->cdata, $used->cdata);",
    ]
    params = ["callable $term", "int $maxTerms", "float $relTol"]
    return render(func, method_name(func.name), params, "SeriesResult", body)


def simple_method(func: Func) -> str:
    """Return the PHP method of an error helper or the version function."""
    if func.name.endswith("version"):
        body = [
            "$ffi = Native::ffi();",
            f"return (string) $ffi->{func.name}();",
        ]
        return render(func, "version", [], "string", body)
    if func.name.endswith("note_text"):
        body = ["$ffi = Native::ffi();", f"return (string) $ffi->{func.name}($note);"]
        return render(func, "noteText", ["int $note"], "string", body)
    if func.name.endswith("error_kind_name"):
        body = ["$ffi = Native::ffi();", f"return (string) $ffi->{func.name}($code);"]
        return render(func, "errorKindName", ["int $code"], "string", body)
    body = ["$ffi = Native::ffi();", f"return $ffi->{func.name}($code);"]
    return render(func, "errorKind", ["int $code"], "int", body)


def render(
    func: Func, name: str, params: list[str], returns: str, body: list[str]
) -> str:
    """Return the text of one static method."""
    lines = [
        method_doc(func),
        f"    public static function {name}({', '.join(params)}): {returns}",
        "    {",
    ]
    lines += [("        " + line) if line else "" for line in body]
    lines.append("    }")
    return "\n".join(lines)


def wrapper(funcs: list[Func], structs: dict[str, list[Param]]) -> str:
    """Return the PHP file of the PlatesShells class."""
    methods = []
    for func in funcs:
        if "series_sum" in func.name:
            methods.append(series_method(func))
        elif func.name.endswith(
            ("version", "error_kind", "error_kind_name", "note_text")
        ):
            methods.append(simple_method(func))
        elif func.name.endswith("_propagate"):
            methods.append(propagate_method(func))
        else:
            methods.append(plain_method(func, structs))
    head = [
        "<?php",
        f"// {NOTE}",
        "declare(strict_types=1);",
        "",
        "namespace RiceMath\\PlatesShells;",
        "",
        "use FFI;",
        "",
        "/** Static calls of the C library, one method for each C function. */",
        "final class PlatesShells",
        "{",
    ]
    return "\n".join([*head, "\n\n".join(methods), "}", ""])


def section_rows(functions_md: str) -> dict[str, tuple[str, str]]:
    """Return the inputs and the result text of each ### section of functions.md."""
    rows: dict[str, tuple[str, str]] = {}
    flags = re.MULTILINE | re.DOTALL
    for match in re.finditer(
        r"^### `(\w+)`\n(.*?)(?=^#{1,3} |\Z)", functions_md, flags
    ):
        body = match.group(2)
        inputs = re.search(r"\*\*Inputs:\*\*\s*(.*?)\n\n", body, re.DOTALL)
        result = re.search(r"\*\*Result:\*\*\s*(.*?)\n\n", body, re.DOTALL)
        if inputs and result:
            rows[match.group(1)] = (
                cell(inputs.group(1)),
                first_sentence(result.group(1)),
            )
    return rows


def first_sentence(text: str) -> str:
    """Return the first sentence of a text on one line, safe for a table cell."""
    flat = " ".join(text.split()).replace("|", "/")
    return flat.split(". ")[0].rstrip(".") + "."


def cell(bullets: str) -> str:
    """Return the first sentence of each input bullet, joined for a table cell."""
    if not bullets.startswith("-"):
        return " ".join(bullets.split()).replace("|", "/")
    items = [first_sentence(b.lstrip("- ")) for b in bullets.splitlines() if b.strip()]
    return " ".join(items)


def table(funcs: list[Func], rows: dict[str, tuple[str, str]]) -> str:
    """Return the Markdown table with one line for each function."""
    groups: dict[str, list[str]] = {}
    for func in funcs:
        base = split_name(func.name)[0]
        groups.setdefault(base, []).append(f"`{method_name(func.name)}`")
    lines = [
        "| PHP calls | Inputs (with units) | Result (with unit) |",
        "| --- | --- | --- |",
    ]
    for base, names in groups.items():
        inputs, result = rows.get(base) or OTHER_ROWS.get(base) or missing(base)
        note = (
            UNCERTAIN_NOTE
            if any("Measured" in n or "Propagate" in n for n in names)
            else ""
        )
        lines.append(f"| {', '.join(names)} | {inputs} | {result}{note} |")
    return "\n".join(lines)


def missing(base: str) -> tuple[str, str]:
    """Stop with a clear message for a function that has no text in functions.md."""
    message = f"no text for '{base}' in docs/pages/functions.md or OTHER_ROWS"
    raise SystemExit(message)


def plain_words(functions_md: str) -> dict[str, str]:
    """Return the In plain words paragraph of each ### section of functions.md."""
    out: dict[str, str] = {}
    flags = re.MULTILINE | re.DOTALL
    for match in re.finditer(
        r"^### `(\w+)`\n(.*?)(?=^#{1,3} |\Z)", functions_md, flags
    ):
        pattern = r"\*\*In plain words:\*\*\s*(.*?)(?:\n\s*\n|\Z)"
        words = re.search(pattern, match.group(2), re.DOTALL)
        if words:
            out[match.group(1)] = " ".join(words.group(1).split())
    return out


def signatures(wrapper_text: str) -> dict[str, str]:
    """Return the signature text of each method of the generated wrapper."""
    found = re.findall(r"public static function (\w+)\((.*?)\): (\w+)", wrapper_text)
    return {name: f"PlatesShells::{name}({args}): {ret}" for name, args, ret in found}


def sections(funcs: list[Func], functions_md: str, wrapper_text: str) -> str:
    """Return one ### section for each function, and the line for Rust-only functions."""
    words = plain_words(functions_md)
    sigs = signatures(wrapper_text)
    groups: dict[str, list[str]] = {}
    for func in funcs:
        groups.setdefault(split_name(func.name)[0], []).append(method_name(func.name))
    out: list[str] = []
    for base, methods in groups.items():
        text = words.get(base) or OTHER_ROWS[base][1].capitalize()
        out += [f"### `{methods[0]}`", ""]
        out += [f"**In plain words:** {text}", ""]
        out += [f"**PHP:** `{sigs[methods[0]]}`", ""]
        if len(methods) > 1:
            out += [
                "**Other forms:** " + ", ".join(f"`{m}`" for m in methods[1:]) + ".",
                "",
            ]
    own = {split_name(f.name)[0] for f in funcs}
    rust_only = [n for n in words if n not in own and n.islower()]
    ticks = ", ".join(f"`{n}`" for n in rust_only)
    return "\n".join([*out, f"Not in this language: {ticks}"])


def between(page: str, marks: tuple[str, str], text: str) -> str:
    """Return the page with the text between the two marker comments."""
    start, stop = page.find(marks[0]), page.find(marks[1])
    if start < 0 or stop < start:
        message = f"php/README.md has no pair of markers {marks[0]}"
        raise SystemExit(message)
    return page[: start + len(marks[0])] + "\n" + text + "\n" + page[stop:]


def build(root: Path) -> dict[Path, str]:
    """Return the new text of every generated file."""
    texts = [(root / "capi/include" / h).read_text(encoding="utf-8") for h in HEADERS]
    funcs = parse_functions(texts[0], uncertain=False) + parse_functions(
        texts[1], uncertain=True
    )
    omitted = [f for f in funcs if f.name.endswith(("_ratio", "_i64"))]
    funcs = [f for f in funcs if f not in omitted]
    structs = parse_structs("\n".join(texts))
    functions_md = (root / "docs/pages/functions.md").read_text(encoding="utf-8")
    page_path = root / "php/README.md"
    wrapper_text = wrapper(funcs, structs)
    page = between(
        page_path.read_text(encoding="utf-8"),
        (BEGIN, END),
        table(funcs, section_rows(functions_md)),
    )
    page = between(
        page, (SEC_BEGIN, SEC_END), sections(funcs, functions_md, wrapper_text)
    )
    return {
        root / "php/not-in-this-package.tsv": "".join(
            f"{f.name.removeprefix(PREFIX)}\tthe forms of this language come with its own task\n"
            for f in omitted
        ),
        root / "php/src/declarations.h": declarations(texts),
        root / "php/src/Results.php": result_classes(structs),
        root / "php/src/PlatesShells.php": wrapper_text,
        page_path: page,
    }


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them; return the exit code."""
    check = "--check" in argv
    stale = []
    for path, text in build(ROOT).items():
        current = path.read_text(encoding="utf-8") if path.exists() else None
        if current == text:
            continue
        stale.append(str(path.relative_to(ROOT)))
        if not check:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    if check and stale:
        sys.stderr.write("gen_php.py --check: out of date: " + ", ".join(stale) + "\n")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

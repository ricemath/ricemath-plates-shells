import sys

p = "tools/matlab/gen_mex.py"
s = open(p).read()


def rep(old, new):
    global s
    assert old in s, old
    s = s.replace(old, new, 1)


rep(
    'HEADER = ROOT / "capi" / "include" / "ricemath_platesshells.h"\n',
    'HEADER = ROOT / "capi" / "include" / "ricemath_platesshells.h"\n'
    'UHEADER = ROOT / "capi" / "include" / "ricemath_platesshells_uncertain.h"\n',
)
rep(
    "def adapter(fn",
    r'''UPROTO = re.compile(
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
    for kind, name in zip(fn[2], fn[3]):
        if kind == "P":
            out += ["e", "h", "nu"]
        elif kind == "s":
            out.append(name)
    return out


def uadapter(fn: Func, edge: bool) -> str:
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


def adapter(fn''',
)
rep(
    '''        '#include "ricemath_platesshells.h"',
        "",
        "typedef struct RmArgs''',
    '''        '#include "ricemath_platesshells_uncertain.h"',
        "",
        "typedef struct RmArgs''',
)
rep(
    '''        "typedef struct RmEntry {",''',
    '''        "typedef int32_t (*RmUAdapter)(int32_t edge, const double *v, const double *s, double *ov,",
        "                              double *os, int32_t *note, double *g,",
        "                              RmPlatesshellsErrorDetail *d);",
        "",
        "typedef struct RmEntry {",''',
)
rep(
    '''        "    RmAdapter f32;",
''',
    '''        "    RmAdapter f32;",
        "    RmUAdapter uncertain;",
        "    int nin;",
        "    const char *inputs;",
''',
)
rep(
    '''    for fn in funcs:
        out.append(adapter(fn, "f64"))
        if fn[5]:
            out.append(adapter(fn, "f32"))
''',
    '''    forms = uncertain_forms()
    for fn in funcs:
        out.append(adapter(fn, "f64"))
        if fn[5]:
            out.append(adapter(fn, "f32"))
        if fn[0] in forms:
            out.append(uadapter(fn, forms[fn[0]][1]))
''',
)
rep(
    '''        out.append(
            f'    {{"{name}", "{"".join(kinds)}", {len(fields)}, "{" ".join(fields)}", '
            f"rm_call_{name}_f64, {single}}},"
        )''',
    '''        fn = (name, _doc, kinds, _names, fields, result)
        uncertain, nin = (f"rm_callu_{name}", forms[name][0]) if name in forms else ("NULL", 0)
        out.append(
            f'    {{"{name}", "{"".join(kinds)}", {len(fields)}, "{" ".join(fields)}", '
            f'rm_call_{name}_f64, {single}, {uncertain}, {nin}, "{" ".join(input_names(fn))}"}},'
        )''',
)
rep(
    '''        "% Errors:",
        "%   ricemath:platesshells:<kind> with the field''',
    '''        "% Uncertainty (optional): pass a scalar struct with the fields value and std_dev for an",
        "% input; the plate is one struct whose fields hold 1x3 vectors. The result then holds",
        "% one struct (value, std_dev) per output, a gradient matrix and an unavailable struct.",
        "% A call without a struct is unchanged.",
        "%",
        "% Errors:",
        "%   ricemath:platesshells:<kind> with the field''',
)
open(p, "w").write(s)

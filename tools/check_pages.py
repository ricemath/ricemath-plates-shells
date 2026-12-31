"""Check functions.md and each page with the user-page line (--self-test: test)."""

import re
import sys
import tempfile
from pathlib import Path

U = "https://github.com/ricemath/ricemath-plates-shells/blob/main/"
UC = U + "docs/pages/under-construction.md#"
_L = [
    ("Rust", "README.md"),
    ("Go", "go/README.md"),
    ("Python", "python/README.md"),
    ("JavaScript and TypeScript", "wasm/js/README.md"),
    ("C", "docs/c-api.md"),
    ("R", "r/README.md"),
]
_UC = [
    ("Perl", None),
    ("Java", None),
    ("Ada", "ada"),
    ("Kotlin", None),
    ("Fortran", "fortran"),
    ("MATLAB and Octave", "matlab"),
    ("C# and .NET", None),
    ("Excel", "excel"),
    ("PHP", None),
    ("Swift", None),
    ("Visual Basic", None),
]
PREP = {"Kotlin": "kotlin", "PHP": "php", "Swift": "swift", "Visual Basic": "vb"}
_items = [f"[{n}]({U}{p})" for n, p in _L]
_items += [
    (
        f"[{n}]({U}java/README.md)"
        if n == "Java"
        else f"[{n}]({U}csharp/README.md)"
        if n == "C# and .NET"
        else f"[{n}]({U}{PREP[n]}/README.md)"
        if n in PREP
        else f"[{n}]({U}docs/perl.md)"
    )
    if k is None
    else f"[{n} (under construction)]({UC}{k})"
    for n, k in _UC
]
_items += [f"[COBOL]({U}cobol/README.md)"]
_items = [
    i.replace(
        f"[MATLAB and Octave (under construction)]({UC}matlab)",
        f"[MATLAB and Octave]({U}docs/matlab.md)",
    ).replace(f"[Excel (under construction)]({UC}excel)", f"[Excel]({U}docs/excel.md)")
    for i in _items
]
LANGUAGES = "**Languages:** " + " | ".join(_items)
MATLAB_LINK = f"[MATLAB and Octave]({U}docs/matlab.md)"
MATLAB_OLD = f"[MATLAB and Octave (under construction)]({UC}matlab)"
ADA_LINK = f"[Ada]({U}docs/ada.md)"
ADA_OLD = f"[Ada (under construction)]({UC}ada)"
FORTRAN_LINK = f"[Fortran]({U}fortran/README.md)"
LANGUAGES = LANGUAGES.replace(
    f"[Fortran (under construction)]({UC}fortran)", FORTRAN_LINK
)
MARKER = "<!-- user-page -->"
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({U}LICENSE-MIT) or the [Apache Licence 2.0]({U}LICENSE-APACHE), "
    "at your option.\n\n" + MARKER
)
BANNED = [
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
]
PARTS = [
    "**In plain words:**",
    "**Inputs:**",
    "**Result:**",
    "**It fails when:**",
    "**Method:**",
]
PAGE_GLOBS = [
    "README.md",
    "python/README.md",
    "java/README.md",
    "kotlin/README.md",
    "php/README.md",
    "swift/README.md",
    "vb/README.md",
    "csharp/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "r/README.md",
    "cobol/README.md",
    "fortran/README.md",
    "docs/*.md",
    "docs/pages/*.md",
]
FUNCTIONS = "docs/pages/functions.md"
PREP_LINE = "<!-- package: in preparation -->"
PREP_PAGES = tuple(f"{k}/README.md" for k in PREP.values())
# Pages that must name every function of functions.md, also the ones that
# src/lib.rs does not re-export: a section, or the "Not in this language" line.
STRICT_PAGES = ("go/README.md", "docs/ada.md")
GUIDE = "docs/guide/numbers-with-an-uncertainty.md"
GUIDE_SECOND = "Without uncertainty nothing changes"
NOT_LANG_FILES = (
    "functions.md",
    "under-construction.md",
    "numbers-with-an-uncertainty.md",
)
SECTION = re.compile(r"^### ([^\n]*)\n(.*?)(?=^#{1,3} |\Z)", re.MULTILINE | re.DOTALL)


def norm(name: str) -> str:
    """Return the name in lower case with only letters and digits."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def crate_functions(root: Path) -> list[str]:
    """Return the function names that src/lib.rs re-exports at the crate root."""
    text = (root / "src/lib.rs").read_text(encoding="utf-8")
    uses = re.findall(r"^pub use ([^;]*);", text, re.MULTILINE | re.DOTALL)
    names = {
        n for u in uses for n in re.findall(r"\b([a-z][a-z0-9_]*)\b(?=\s*[,}]|\s*$)", u)
    }
    # Generated forms follow their plain function; language bindings have separate tasks.
    generated = {
        name
        for path in (root / "src/generated").glob("*.rs")
        for name in re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE)
    }
    return sorted(names - {"crate", "self"} - generated)


def reference_functions(text: str) -> list[str]:
    """Return the names of the ### `name` headings of functions.md that are plain identifiers."""
    return re.findall(r"^### `([a-z][a-z0-9_]*)`\s*$", text, re.MULTILINE)


def key_for(key: str, names: list[str]) -> str | None:
    """Match a header key to a function name; allow a New prefix."""
    return (
        key
        if key in names
        else (key[3:] if key[:3] == "new" and key[3:] in names else None)
    )


def sections(text: str, names: list[str]) -> dict[str, str]:
    """Map each function name to the body of its ### section."""
    out: dict[str, str] = {}
    for m in SECTION.finditer(text):
        words = m.group(1).replace("`", "").split("(", 1)[0].split()
        key = key_for(norm(words[0]), names) if words else None
        if key:
            out[key] = m.group(2)
    return out


def plain(body: str) -> str | None:
    """Return the In plain words paragraph of a section, or None."""
    m = re.search(r"\*\*In plain words:\*\*\s*(.*?)(?:\n\s*\n|\Z)", body, re.DOTALL)
    return " ".join(m.group(1).split()) if m else None


def check_common(text: str, rel: str) -> list[str]:
    """Check the Languages line, the footer, the release notes and the banned text."""
    languages = (LANGUAGES,)
    for old, new in ((ADA_OLD, ADA_LINK),):
        languages += tuple(s.replace(old, new) for s in languages)
    errs = [f"{rel}: the Languages line is missing or changed"] * (
        not any(line in text for line in languages)
    )
    errs += [f"{rel}: the footer text is missing or changed"] * (FOOTER not in text)
    if not rel.endswith(NOT_LANG_FILES) and "\n## Release notes" not in "\n" + text:
        errs.append(f"{rel}: the header '## Release notes' is missing")
    body = text.partition("\n## Technical notes")[0].lower()
    errs += [f"{rel}: banned text '{w}'" for w in BANNED if w.lower() in body]
    return errs


def check_reference(rel: str, secs: dict[str, str], names: list[str]) -> list[str]:
    """Check that functions.md has all parts for each function."""
    errs = [f"{rel}: function {n} has no ### header" for n in names if n not in secs]
    for n in sorted(set(names) & set(secs)):
        errs += [f"{rel}: function {n} lacks {p}" for p in PARTS if p not in secs[n]]
    return errs


def check_language(
    text: str, rel: str, secs: dict[str, str], ref: dict[str, str]
) -> list[str]:
    """Check that a language page uses the plain words of functions.md."""
    skipped: set[str] = set()
    for m in re.finditer(r"^Not in this language:(.*)$", text, re.MULTILINE):
        skipped |= {
            norm(w) for w in re.split(r"[,\s]+", m.group(1).replace("`", "")) if w
        }
    errs = []
    for n, expected in ref.items():
        if n in secs:
            if plain(secs[n]) != expected:
                errs.append(
                    f"{rel}: function {n}: the 'In plain words' paragraph differs"
                )
        elif n not in skipped:
            errs.append(
                f"{rel}: function {n} is not documented"
                " and not in 'Not in this language:'"
            )
    return errs


ANDROID = re.compile(r"\bAndroid\b")
NEGATION = re.compile(r"\b(not|no)\b", re.IGNORECASE)


def check_android(text: str, rel: str) -> list[str]:
    """Fail a sentence that names Android and does not say 'not' or 'no'."""
    sentences = re.split(r"(?<=[.!?])\s+|\n\s*\n", text)
    return [
        f"{rel}: Android is promised in a sentence without 'not' or 'no': {s.strip()[:60]}"
        for s in sentences
        if ANDROID.search(s) and not NEGATION.search(s)
    ]


def check_page(rel: str, text: str, names: list[str], ref: dict[str, str]) -> list[str]:
    """Return the faults of one page."""
    if not rel.endswith(FUNCTIONS) and MARKER not in text.splitlines():
        return []
    errs = check_common(text, rel) + check_android(text, rel)
    if rel in PREP_PAGES and PREP_LINE in text.splitlines():
        return errs
    secs = sections(text, names)
    if rel.endswith("under-construction.md"):
        return errs
    if rel.endswith(FUNCTIONS):
        return errs + check_reference(rel, secs, names)
    return errs + check_language(text, rel, secs, ref)


def run(root: Path) -> list[str]:
    """Check all pages under root; return the faults."""
    path = root / FUNCTIONS
    if not path.exists():
        return [f"{FUNCTIONS}: the file is missing"]
    listed = reference_functions(path.read_text(encoding="utf-8"))
    base = sorted({norm(n) for n in crate_functions(root)})
    names = sorted({*base, *(norm(n) for n in listed)})
    ref = {
        k: plain(v) or ""
        for k, v in sections(path.read_text(encoding="utf-8"), names).items()
    }
    files = sorted({f for pat in PAGE_GLOBS for f in root.glob(pat)})
    pages = [(str(f.relative_to(root)), f.read_text(encoding="utf-8")) for f in files]
    base_ref = {k: v for k, v in ref.items() if k in base}
    errs = [
        e
        for rel, text in pages
        for e in (
            check_page(rel, text, names, ref)
            if rel in STRICT_PAGES
            else check_page(rel, text, base, base_ref)
        )
    ]
    guide = root / GUIDE
    if (root / "docs/guide").is_dir():
        errs += check_guide(guide, GUIDE)
    return errs


def check_guide(path: Path, rel: str) -> list[str]:
    """Check the uncertainty guide: common parts, the marker, the links and the section order."""
    if not path.exists():
        return [f"{rel}: the file is missing"]
    text = path.read_text(encoding="utf-8")
    errs = check_common(text, rel)
    errs += [f"{rel}: the user-page marker is missing"] * (
        MARKER not in text.splitlines()
    )
    heads = [ln for ln in text.splitlines() if ln.startswith("## ")]
    errs += [f"{rel}: the second section must be '## {GUIDE_SECOND}'"] * (
        heads[1:2] != [f"## {GUIDE_SECOND}"]
    )
    functions = root_text(path.parents[2] / FUNCTIONS)
    errs += [f"{rel}: docs/pages/functions.md does not link the guide"] * (
        "numbers-with-an-uncertainty.md" not in functions
    )
    return errs


def root_text(path: Path) -> str:
    """Return the text of a file, or an empty string when it is missing."""
    return path.read_text(encoding="utf-8") if path.exists() else ""


def _functions_text(names: list[str]) -> str:
    out = [LANGUAGES, "", "## Group", ""]
    for n in names:
        out += [f"### `{n}`", "", "**In plain words:** Tells you a thing.", ""]
        out += [f"{p} x." for p in PARTS[1:]] + [""]
    return "\n".join([*out, FOOTER, ""])


def _page(body: str, extra: str = "", notes: str = "## Release notes\n\n") -> str:
    return f"# T\n\n{LANGUAGES}\n\n{body}\n{notes}{extra}\n{FOOTER}\n"


def both_text() -> str:
    """Return the two function sections used by the self-test pages."""
    one = "### RafterLength\n\n**In plain words:** Tells you a thing.\n\n"
    return one + "### beamLoad\n\n**In plain words:** Tells you a thing.\n\n"


def _cases() -> list[tuple[str, str, str | None]]:
    one = "### RafterLength\n\n**In plain words:** Tells you a thing.\n\n"
    both = both_text()
    return [
        ("clean page", _page(both), None),
        (
            "MATLAB under construction",
            _page(both).replace(MATLAB_LINK, MATLAB_OLD),
            "Languages",
        ),
        ("Go New prefix", _page(both.replace("RafterLength", "NewRafterLength")), None),
        (
            "Not in this language",
            _page(one + "\nNot in this language: `beam_load`\n"),
            None,
        ),
        ("missing function", _page(one), "beamload is not documented"),
        (
            "changed words",
            _page(both.replace("a thing", "a thin")),
            "paragraph differs",
        ),
        (
            "missing footer",
            _page(both).replace("justanyone.com", "example.org"),
            "footer",
        ),
        (
            "no languages",
            _page(both).replace("**Languages:**", "**Langs:**"),
            "Languages",
        ),
        ("missing release notes", _page(both, notes=""), "Release notes"),
        ("banned text", _page(both + "\nSee PLAN.md.\n"), "banned text 'PLAN.md'"),
        (
            "technical notes",
            _page(both, extra="\n## Technical notes\n\nPLAN.md\n"),
            None,
        ),
    ]


def _prep_case(root: Path) -> int:
    """Check that a page without the in-preparation line and functions is a fault."""
    (root / FUNCTIONS).write_text(_functions_text(["rafter_length"]), "utf-8")
    (root / "kotlin").mkdir(exist_ok=True)
    page = root / "kotlin/README.md"
    for line, want in ((PREP_LINE + "\n", False), ("", True)):
        page.write_text(_page(line) + "\n" + MARKER + "\n", encoding="utf-8")
        errs = [e for e in run(root) if e.startswith("kotlin/")]
        if bool(errs) != want:
            print(f"self-test FAILED: in preparation page {want}: {errs}")
            return 1
    return 0


def self_test() -> int:
    """Run the checks on made-up pages; return 0 when each case is as expected."""
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "src").mkdir()
        (root / "docs/pages").mkdir(parents=True)
        (root / "src/lib.rs").write_text(
            "pub use a::{rafter_length, beam_load};\n", "utf-8"
        )
        (root / FUNCTIONS).write_text(
            _functions_text(["rafter_length", "beam_load"]), "utf-8"
        )
        assert not run(root), run(root)
        for desc, text, want in _cases():
            (root / "README.md").write_text(
                text + "\n" + MARKER + "\n", encoding="utf-8"
            )
            errs = run(root)
            ok = (
                not errs
                if want is None
                else any(want in e and e[:9] == "README.md" for e in errs)
            )
            if not ok:
                print(f"self-test FAILED: {desc}: {errs}")
                return 1
        for desc, text in (
            ("Android promise", "Use it for Android apps.\n"),
            ("Android negated", "It will not run on Android.\n"),
        ):
            (root / FUNCTIONS).write_text(
                _functions_text(["rafter_length", "beam_load"]), "utf-8"
            )
            (root / "README.md").write_text(
                _page(both_text(), extra=text) + "\n" + MARKER + "\n", encoding="utf-8"
            )
            errs = [
                e for e in run(root) if e.startswith("README.md") and "Android" in e
            ]
            if (desc == "Android promise") != bool(errs):
                print(f"self-test FAILED: {desc}: {errs}")
                return 1
        # A function that lib.rs does not re-export: only a strict page must name it.
        (root / FUNCTIONS).write_text(
            _functions_text(["rafter_length", "beam_load", "wall_load"]), "utf-8"
        )
        (root / "README.md").write_text(
            _page(both_text()) + "\n" + MARKER + "\n", encoding="utf-8"
        )
        (root / "go").mkdir()
        for desc, extra, want in (
            ("strict page misses a function", "", True),
            ("strict page names it", "\nNot in this language: `wall_load`\n", False),
        ):
            (root / "go/README.md").write_text(
                _page(both_text() + extra) + "\n" + MARKER + "\n", encoding="utf-8"
            )
            errs = run(root)
            found = any("wallload is not documented" in e for e in errs)
            if found != want or any(e.startswith("README.md") for e in errs):
                print(f"self-test FAILED: {desc}: {errs}")
                return 1
        (root / "go/README.md").unlink()
        bad = _functions_text(["rafter_length"]).replace(LANGUAGES, "x")
        (root / FUNCTIONS).write_text(bad, encoding="utf-8")
        errs = run(root)
        if not (
            any("beamload" in e for e in errs) and any("Languages" in e for e in errs)
        ):
            print("self-test FAILED: functions.md faults", errs)
            return 1
        if _prep_case(root):
            return 1
    print("check_pages self-test: ok")
    return 0


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        sys.exit(self_test())
    problems = run(Path())
    print("\n".join([*problems, "check_pages: " + ("FAILED" if problems else "ok")]))
    sys.exit(1 if problems else 0)

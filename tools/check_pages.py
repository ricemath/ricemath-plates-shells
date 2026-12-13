#!/usr/bin/env python3
"""Check the user pages: docs/pages/functions.md and each page with the user-page line.

Usage: tools/check_pages.py [--self-test]   (run from the repository root; standard library only)
"""
import glob
import os
import re
import sys
import tempfile

U = "https://github.com/ricemath/ricemath-plates-shells/blob/main/"
UC = U + "docs/pages/under-construction.md#"
_L = [("Rust", "README.md"), ("Go", "go/README.md"), ("Python", "python/README.md"),
      ("JavaScript and TypeScript", "wasm/js/README.md"), ("C", "docs/c-api.md")]
_UC = [("R", "r"), ("Perl", None), ("Java", "java"), ("Ada", "ada"), ("Kotlin", "kotlin"),
       ("Fortran", "fortran"), ("MATLAB and Octave", "matlab"), ("C# and .NET", "csharp"),
       ("Excel", "excel"), ("PHP", "php"), ("Swift", "swift"), ("Visual Basic", "vb")]
_items = [f"[{n}]({U}{p})" for n, p in _L]
for n, k in _UC:
    _items.append(f"[{n}]({U}docs/perl.md)" if k is None else f"[{n} (under construction)]({UC}{k})")
LANGUAGES = "**Languages:** " + " | ".join(_items)
MARKER = "<!-- user-page -->"
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({U}LICENSE-MIT) or the [Apache Licence 2.0]({U}LICENSE-APACHE), at your option.\n\n"
    + MARKER
)
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture", "route O",
          "route X", "not yet published", "names no overlap"]
PARTS = ["**In plain words:**", "**Inputs:**", "**Result:**", "**It fails when:**", "**Method:**"]
PAGE_GLOBS = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "docs/*.md",
              "docs/pages/*.md"]
FUNCTIONS = "docs/pages/functions.md"
NOT_LANG_FILES = ("functions.md", "under-construction.md")

def norm(name):
    return re.sub(r"[^a-z0-9]", "", name.lower())

def crate_functions(root):
    text = open(os.path.join(root, "src/lib.rs"), encoding="utf-8").read()
    names = []
    for m in re.finditer(r"^pub use ([^;]*);", text, re.M | re.S):
        names += [n for n in re.findall(r"\b([a-z][a-z0-9_]*)\b(?=\s*[,}]|\s*$)", m.group(1))
                  if n not in ("crate", "self")]
    return sorted(set(names))

def sections(text):
    out = {}
    for m in re.finditer(r"^### ([^\n]*)\n(.*?)(?=^#{1,3} |\Z)", text, re.M | re.S):
        head = m.group(1).replace("`", "").split("(")[0].split()[0] if m.group(1).strip() else ""
        out[norm(head)] = m.group(2)
    return out

def plain(body):
    m = re.search(r"\*\*In plain words:\*\*\s*(.*?)(?:\n\s*\n|\Z)", body, re.S)
    return " ".join(m.group(1).split()) if m else None

def key_for(key, names):
    if key in names:
        return key
    if key.startswith("new") and key[3:] in names:
        return key[3:]
    return None

def check_page(rel, text, names, ref):
    errs = []

    def bad(msg):
        errs.append(f"{rel}: {msg}")
    lines = text.splitlines()
    if rel.endswith(FUNCTIONS) is False and MARKER not in lines:
        return errs
    if LANGUAGES not in lines:
        bad("the Languages line is missing or changed")
    if FOOTER not in text:
        bad("the footer text is missing or changed")
    if not rel.endswith(NOT_LANG_FILES) and "\n## Release notes" not in "\n" + text:
        bad("the header '## Release notes' is missing")
    body = text.split("\n## Technical notes")[0].lower()
    for word in BANNED:
        if word.lower() in body:
            bad(f"banned text '{word}'")
    if rel.endswith("under-construction.md"):
        return errs
    secs = {}
    for k, v in sections(text).items():
        if key_for(k, names):
            secs[key_for(k, names)] = v
    if rel.endswith(FUNCTIONS):
        for n in names:
            if n not in secs:
                bad(f"function {n} has no ### header")
            elif plain(secs[n]) is None:
                bad(f"function {n} has no 'In plain words' paragraph")
            else:
                for part in PARTS:
                    if part not in secs[n]:
                        bad(f"function {n} lacks {part}")
        return errs
    skipped = set()
    for m in re.finditer(r"^Not in this language:(.*)$", text, re.M):
        skipped |= {norm(w) for w in re.split(r"[,\s]+", m.group(1).replace("`", "")) if w}
    for n in names:
        if n in secs:
            if plain(secs[n]) != ref.get(n):
                bad(f"function {n}: the 'In plain words' paragraph differs from functions.md")
        elif n not in skipped:
            bad(f"function {n} is not documented and not in a 'Not in this language:' line")
    return errs

def run(root):
    names = [norm(n) for n in crate_functions(root)]
    path = os.path.join(root, FUNCTIONS)
    if not os.path.exists(path):
        return [f"{FUNCTIONS}: the file is missing"]
    ftext = open(path, encoding="utf-8").read()
    ref = {}
    for k, v in sections(ftext).items():
        if k in names:
            ref[k] = plain(v)
    errs = []
    seen = set()
    files = [f for pat in PAGE_GLOBS for f in sorted(glob.glob(os.path.join(root, pat)))]
    for f in files:
        rel = os.path.relpath(f, root)
        if rel not in seen:
            seen.add(rel)
            errs += check_page(rel, open(f, encoding="utf-8").read(), names, ref)
    return errs

def _functions_text(names, para="Tells you a thing."):
    out = [LANGUAGES, "", "## Group", ""]
    for n in names:
        out += [f"### `{n}`", "", f"**In plain words:** {para}", ""]
        out += [f"{p} x." for p in PARTS[1:]]
        out += [""]
    return "\n".join(out + [FOOTER, ""])

def _page(body="", release=True, extra=""):
    rn = "## Release notes\n\n" if release else ""
    return f"# T\n\n{LANGUAGES}\n\n{body}\n{rn}{extra}\n{FOOTER}\n"

def self_test():
    names = ["rafter_length", "beam_load"]
    good_sec = "### RafterLength\n\n**In plain words:** Tells you a thing.\n\n"
    good_sec += "### beamLoad\n\n**In plain words:** Tells you a thing.\n\n"
    cases = [  # (description, page text, expected fault text or None)
        ("clean page", _page(good_sec), None),
        ("Go New prefix", _page(good_sec.replace("RafterLength", "NewRafterLength")), None),
        ("Not in this language", _page(good_sec.split("### beamLoad")[0] +
                                       "\nNot in this language: `beam_load`\n"), None),
        ("missing function", _page(good_sec.split("### beamLoad")[0]), "beamload is not documented"),
        ("changed words", _page(good_sec.replace("a thing", "a thin")), "differs from functions.md"),
        ("missing footer", _page(good_sec).replace("justanyone.com", "example.org"), "footer"),
        ("missing languages", _page(good_sec).replace("**Languages:**", "**Langs:**"), "Languages"),
        ("missing release notes", _page(good_sec, release=False), "Release notes"),
        ("banned text", _page(good_sec + "\nSee PLAN.md.\n"), "banned text 'PLAN.md'"),
        ("banned text in technical notes", _page(good_sec, extra="\n## Technical notes\n\nPLAN.md\n"), None),
    ]
    with tempfile.TemporaryDirectory() as root:
        os.makedirs(os.path.join(root, "src"))
        os.makedirs(os.path.join(root, "docs/pages"))
        with open(os.path.join(root, "src/lib.rs"), "w", encoding="utf-8") as f:
            f.write("pub use error::Error;\npub use a::{rafter_length, beam_load};\n")
        with open(os.path.join(root, FUNCTIONS), "w", encoding="utf-8") as f:
            f.write(_functions_text(["rafter_length", "beam_load"]))
        assert crate_functions(root) == ["beam_load", "rafter_length"], crate_functions(root)
        assert run(root) == [], run(root)
        for desc, text, want in cases:
            with open(os.path.join(root, "README.md"), "w", encoding="utf-8") as f:
                f.write(text + "\n" + MARKER + "\n")
            errs = run(root)
            ok = (not errs) if want is None else any(want in e and e.startswith("README.md:") for e in errs)
            if not ok:
                print(f"self-test FAILED: {desc}: {errs}")
                return 1
        with open(os.path.join(root, FUNCTIONS), "w", encoding="utf-8") as f:
            f.write(_functions_text(["rafter_length"]).replace(LANGUAGES, "x"))
        errs = run(root)
        if not (any("beam_load" in e or "beamload" in e for e in errs) and any("Languages" in e for e in errs)):
            print("self-test FAILED: functions.md faults", errs)
            return 1
    print("check_pages self-test: ok")
    return 0

if __name__ == "__main__":
    if "--self-test" in sys.argv:
        sys.exit(self_test())
    problems = run(".")
    for p in problems:
        print(p)
    print("check_pages: " + ("FAILED" if problems else "ok"))
    sys.exit(1 if problems else 0)

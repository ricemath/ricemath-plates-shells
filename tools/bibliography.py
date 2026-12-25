"""Source and method register of the public functions (standard library only).

--write  makes works.bib, docs/pages/bibliography.md, the `# References` part of each
         function's rustdoc, a Sources line in docs/pages/functions.md and one README line.
--check  fails, with the name and what to write, when the register and src/ disagree or a
         written file differs from what --write gives.
--root D uses the folder D instead of the repository (the tests use a small sample).
Form of the files: docs/bibliography/README.md.
"""

import re
import sys
import tomllib
from pathlib import Path

READ_RANK = {"none": 0, "via": 1, "direct": 2}
KINDS = {
    "published",
    "textbook",
    "derived",
    "definition",
    "algorithm",
    "constants",
    "same-as",
}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
SITE = "https://github.com/ricemath/ricemath-plates-shells/blob/main/"
FN = re.compile(r"^(\s*)pub fn (\w+)")
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(?:[^{]*\s+for\s+)?(\w+)")


def slug(heading: str) -> str:
    """Return the anchor of a heading: lower case, `::` and spaces as `-`."""
    text = heading.replace("`", "").replace("::", "-").lower().replace(" ", "-")
    return re.sub(r"[^a-z0-9_-]", "", text)


def load(root: Path) -> tuple[list[str], dict, dict, dict, set]:
    """Return (modules, works, functions, gaps, first_gaps)."""
    reg = root / "docs" / "bibliography"
    mods = [m for m in (reg / "modules.txt").read_text(encoding="utf-8").split() if m]
    works = tomllib.loads((reg / "works.toml").read_text(encoding="utf-8"))
    funcs = tomllib.loads((reg / "functions.toml").read_text(encoding="utf-8"))
    gaps = {}
    for line in (
        (root / "docs" / "missing-citations.txt")
        .read_text(encoding="utf-8")
        .splitlines()
    ):
        if line.strip():
            name, _, reason = line.partition("\t")
            gaps[name] = reason
    first = set((reg / "first-gaps.txt").read_text(encoding="utf-8").split())
    return mods, works, funcs, gaps, first


def scan(root: Path, mod: str) -> list[tuple[str, int]]:
    """Return [(name, line index)] for each public function of src/<mod>.rs."""
    out, cur = [], None
    lines = (root / "src" / f"{mod}.rs").read_text(encoding="utf-8").splitlines()
    for i, line in enumerate(lines):
        if line.startswith("#[cfg(test)]"):
            break
        m = IMPL.match(line)
        if m and not line.rstrip().endswith("{}"):
            cur = m.group(1)
        elif line.rstrip() == "}":
            cur = None
        f = FN.match(line)
        if f:
            out.append(
                (f"{cur}::{f.group(2)}" if cur and f.group(1) else f.group(2), i)
            )
    return out


def lookup(funcs: dict, name: str) -> dict | None:
    """Return the entry of a name, or of its `Type::*` form."""
    if name in funcs:
        return funcs[name]
    return funcs.get(name.partition("::")[0] + "::*") if "::" in name else None


def complete(funcs: dict, name: str, root: Path, seen: tuple = ()) -> bool:
    """Return true when the function is complete by the rule of the README."""
    e = lookup(funcs, name)
    if e is None or name in seen:
        return False
    kind = e.get("kind")
    if kind == "same-as":
        return complete(funcs, e.get("of", ""), root, (*seen, name))
    if kind in ("definition", "derived"):
        return has_marker(
            root, e, "**Definition.**" if kind == "definition" else "**Derivation.**"
        )
    return any(
        r.get("read") in ("direct", "via")
        and r.get("locator", "missing") not in ("", "missing")
        for r in e.get("refs", [])
    )


def section(root: Path, method: str) -> str | None:
    """Return the text of the method section, or None."""
    path, _, anchor = method.partition("#")
    file = root / path
    if not file.is_file():
        return None
    parts = re.split(
        r"^(#{2,3} .*)$", file.read_text(encoding="utf-8"), flags=re.MULTILINE
    )
    for i in range(1, len(parts) - 1, 2):
        if slug(parts[i].lstrip("# ")) == anchor:
            return parts[i + 1]
    return None


def has_marker(root: Path, entry: dict, marker: str) -> bool:
    """Return true when the section of the entry holds the marker."""
    text = section(root, entry.get("method", ""))
    return text is not None and marker in text


def short(works: dict, key: str) -> str:
    """Return a short citation of a work."""
    w = works[key]
    a = w["authors"]
    who = (
        a[0]
        if len(a) == 1
        else " and ".join(a)
        if len(a) == 2
        else a[0] + " and others"
    )
    return f"{who}, {w['title']} ({w['year']})"


def read_words(works: dict, ref: dict) -> str:
    """Return the read state of a reference in plain words."""
    r = ref.get("read")
    if r == "direct":
        return "read directly"
    if r == "via":
        return f"known through {works[ref['via']]['title']}"
    if ref.get("role") == "see-also":
        return "not read; background only"
    return "not read; the formula is not yet traced to a text"


def work_read(funcs: dict, key: str) -> str:
    """Return the strongest read state of a work over all references."""
    best = "none"
    for e in funcs.values():
        for r in e.get("refs", []):
            if (
                r.get("work") == key
                and READ_RANK[r.get("read", "none")] > READ_RANK[best]
            ):
                best = r["read"]
    return best


def refs_block(
    works: dict, funcs: dict, gaps: dict, name: str, indent: str
) -> list[str]:
    """Return the rustdoc lines of `# References` for one function."""
    e = lookup(funcs, name)
    p = f"{indent}///"
    out = [p, f"{p} # References", p]
    if e is None:
        out.append(
            f"{p} - Status: open gap, no entry yet: {gaps.get(name, 'no reason given')}."
        )
        return out
    if e["kind"] == "same-as":
        out.append(f"{p} - Same method as [`{e['of']}`]; see its references.")
    else:
        out.append(f"{p} - Method: `{e['method']}`.")
    for r in e.get("refs", []):
        loc = r.get("locator", "missing")
        loc = "no locator yet" if loc == "missing" else loc
        out.append(
            f"{p} - {short(works, r['work'])}: {loc}; {r['role']}; {read_words(works, r)}."
        )
    if name in gaps:
        out.append(f"{p} - Status: open gap: {gaps[name]}.")
    else:
        out.append(f"{p} - Status: complete.")
    return out


def rewrite_source(root: Path, mod: str, works: dict, funcs: dict, gaps: dict) -> str:
    """Return the new text of src/<mod>.rs with the References parts."""
    lines = (root / "src" / f"{mod}.rs").read_text(encoding="utf-8").splitlines()
    for name, i in reversed(scan(root, mod)):
        found = FN.match(lines[i])
        indent = found.group(1) if found else ""
        j = i
        while j > 0 and lines[j - 1].lstrip().startswith("#["):
            j -= 1
        end = j
        while j > 0 and lines[j - 1].lstrip().startswith("///"):
            j -= 1
        block = lines[j:end]
        for k, b in enumerate(block):
            if b.lstrip() == "/// # References":
                block = (
                    block[: k - 1]
                    if k and block[k - 1].lstrip() == "///"
                    else block[:k]
                )
                break
        block = [*block, *refs_block(works, funcs, gaps, name, indent)]
        lines[j:end] = block
    return "\n".join(lines) + "\n"


def bib_text(works: dict) -> str:
    """Return works.bib."""
    kinds = {"paper": "article", "book": "book", "report": "techreport"}
    out = ["% Made by tools/bibliography.py --write from works.toml."]
    for key, w in works.items():
        out.extend(
            (
                f"@{kinds.get(w['kind'], 'misc')}{{{key},",
                "  author = {" + " and ".join(w["authors"]) + "},",
                "  title = {" + w["title"] + "},",
            )
        )
        out.append(f"  year = {{{w['year']}}},")
        for f in (
            "container",
            "volume",
            "issue",
            "pages",
            "publisher",
            "edition",
            "doi",
            "url",
        ):
            if f in w:
                out.append(f"  {f} = {{{w[f]}}},")
        out.append("}")
    return "\n".join(out) + "\n"


def counts(root: Path, mods: list[str], funcs: dict) -> tuple[list[str], int]:
    """Return (names, number complete)."""
    names = [n for m in mods for n, _ in scan(root, m)]
    return names, sum(1 for n in names if complete(funcs, n, root))


def page_text(root: Path, mods: list[str], works: dict, funcs: dict, gaps: dict) -> str:
    """Return docs/pages/bibliography.md."""
    names, done = counts(root, mods, funcs)
    out = [
        "# Sources and methods",
        "",
        (
            f"{len(names)} public functions are registered; {done} are complete and "
            f"{len(names) - done} are open gaps. A gap stays listed until a source that "
            "was read or a full derivation closes it."
        ),
        "",
        "## Works",
        "",
    ]
    for key, w in works.items():
        users = sorted(
            f"`{n}` ({r['role']})"
            for n, e in funcs.items()
            for r in e.get("refs", [])
            if r.get("work") == key
        )
        state = {
            "none": "not read",
            "via": "known through another work",
            "direct": "read directly",
        }
        out += [
            f"### {key}",
            "",
            f"{short(works, key)}. Kind: {w['kind']}. Checked: {w['checked']}.",
            "",
            f"Read state: {state[work_read(funcs, key)]}.",
            "",
            "Used by: " + (", ".join(users) if users else "no function") + ".",
            "",
        ]
    out += ["## Open gaps", ""]
    out += [f"- `{n}`: {r}" for n, r in sorted(gaps.items())]
    return "\n".join(out) + "\n"


def page_functions(root: Path, funcs: dict, gaps: dict) -> str:
    """Return docs/pages/functions.md with a Sources line in each function section."""
    res: list[str] = []
    cur = None
    for line in (
        (root / "docs/pages/functions.md").read_text(encoding="utf-8").splitlines()
    ):
        if line.startswith("**Sources:**"):
            if res and not res[-1]:
                res.pop()
            continue
        res.append(line)
        h = re.match(r"^### `(.+)`$", line)
        cur = h.group(1) if h else cur
        if line.startswith("**Method:**") and cur:
            e = lookup(funcs, cur)
            link = f"[bibliography]({SITE}docs/pages/bibliography.md)"
            if e is None:
                res += ["", f"**Sources:** open gap; {gaps.get(cur, 'no entry yet')}."]
                continue
            state = "complete" if complete(funcs, cur, root) else "open gap"
            where = e.get("method") or f"same as `{e.get('of')}`"
            res += ["", f"**Sources:** {state}; see {where} and the {link}."]
    return "\n".join(res) + "\n"


def readme_text(root: Path, names: list[str], done: int) -> str:
    """Return README.md with the one Sources line."""
    row = (
        f"**Sources:** {len(names)} public functions are registered with their sources: "
        f"{done} complete, {len(names) - done} open gaps. See the "
        f"[bibliography]({SITE}docs/pages/bibliography.md)."
    )
    lines: list[str] = []
    for x in (root / "README.md").read_text(encoding="utf-8").splitlines():
        if x.startswith("**Sources:**"):
            lines = lines[:-1] if lines and not lines[-1] else lines
        else:
            lines.append(x)
    k = lines.index("## Install") if "## Install" in lines else len(lines)
    lines[k:k] = [row, ""]
    return "\n".join(lines) + "\n"


def generate(root: Path) -> dict:
    """Return {relative path: text} of every written file."""
    mods, works, funcs, gaps, _ = load(root)
    out = {
        "docs/bibliography/works.bib": bib_text(works),
        "docs/pages/bibliography.md": page_text(root, mods, works, funcs, gaps),
    }
    for m in mods:
        out[f"src/{m}.rs"] = rewrite_source(root, m, works, funcs, gaps)
    if (root / "docs/pages/functions.md").is_file():
        out["docs/pages/functions.md"] = page_functions(root, funcs, gaps)
    if (root / "README.md").is_file():
        names, done = counts(root, mods, funcs)
        out["README.md"] = readme_text(root, names, done)
    return out


def check_specs(root: Path, works: dict, funcs: dict, mods: list[str]) -> list[str]:
    """Return faults of spec citations that name a work."""
    errs = []
    for m in mods:
        spec = root / "spec" / f"{m}.yaml"
        if not spec.is_file():
            continue
        cite = {}
        for line in spec.read_text(encoding="utf-8").splitlines():
            if line.startswith("  - source:"):
                cite = {}
            f = re.match(r"^\s+(work|read):\s*(\S+)", line)
            if f:
                cite[f.group(1)] = f.group(2)
                if "work" in cite and "read" in cite:
                    k = cite["work"]
                    if k not in works:
                        errs.append(f"spec/{m}.yaml: work {k} is not in works.toml")
                    elif READ_RANK[cite["read"]] > READ_RANK[work_read(funcs, k)]:
                        errs.append(
                            f"spec/{m}.yaml: read {cite['read']} of {k} says more than the register"
                        )
    return errs


def check_refs(root: Path, works: dict, funcs: dict, found: set) -> list[str]:
    """Return faults of the entries of functions.toml."""
    errs = []
    for key, e in funcs.items():
        if key.endswith("::*"):
            if not any(n.startswith(key[:-1]) for n in found):
                errs.append(f"{key}: no such function in src/")
        elif key not in found:
            errs.append(f"{key}: no such function in src/; remove the entry")
        if e.get("kind") not in KINDS:
            errs.append(f"{key}: kind must be one of {sorted(KINDS)}")
        if e.get("kind") == "same-as":
            if e.get("of") not in funcs and e.get("of") not in found:
                errs.append(f"{key}: of = {e.get('of')} is not a function")
            continue
        if section(root, e.get("method", "")) is None:
            errs.append(
                f"{key}: method heading missing; write the section in docs/methods/"
            )
        for r in e.get("refs", []):
            errs += check_one_ref(key, r, works)
    return errs


def check_one_ref(key: str, r: dict, works: dict) -> list[str]:
    """Return faults of one ref."""
    w = r.get("work")
    if w not in works:
        return [f"{key}: ref names work {w}, which is not in works.toml"]
    errs = []
    if r.get("read") not in READ_RANK or r.get("role") not in ROLES:
        errs.append(f"{key}: ref to {w} needs read (direct, via, none) and a role")
    if r.get("read") == "via" and r.get("via") not in works:
        errs.append(f"{key}: ref to {w} has read via but no via work key")
    if r.get("read") in ("direct", "via") and r.get("locator", "missing") in (
        "",
        "missing",
    ):
        errs.append(f"{key}: ref to {w} is read {r['read']} and needs a locator")
    return errs


def check_gaps(
    root: Path, funcs: dict, gaps: dict, first: set, found: set
) -> list[str]:
    """Return faults of the gap list."""
    errs = [
        f'{n}: no entry; add ["{n}"] to functions.toml or a line to docs/missing-citations.txt'
        for n in sorted(found)
        if lookup(funcs, n) is None and n not in gaps
    ]
    for n in sorted(gaps):
        if n not in found:
            errs.append(f"{n}: gap name does not exist in src/; remove the line")
        if n not in first:
            errs.append(
                f"{n}: not in docs/bibliography/first-gaps.txt; the list only gets shorter"
            )
        if complete(funcs, n, root):
            errs.append(f"{n}: is complete; remove it from docs/missing-citations.txt")
    errs += [
        f'{n}: is not complete; add "{n}<TAB>reason" to docs/missing-citations.txt'
        for n in sorted(found)
        if n not in gaps
        and lookup(funcs, n) is not None
        and not complete(funcs, n, root)
    ]
    return errs


def check(root: Path) -> list[str]:
    """Return the list of faults."""
    mods, works, funcs, gaps, first = load(root)
    found = {n for m in mods for n, _ in scan(root, m)}
    errs = check_gaps(root, funcs, gaps, first, found)
    errs += check_refs(root, works, funcs, found)
    errs += check_specs(root, works, funcs, mods)
    if not errs:
        for rel, text in generate(root).items():
            path = root / rel
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                errs.append(
                    f"{rel}: differs from the generated text; run tools/bibliography.py --write"
                )
    return errs


def main(argv: list[str]) -> int:
    """Run --check or --write."""
    root = Path(__file__).resolve().parent.parent
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1])
    if "--write" in argv:
        for rel, text in generate(root).items():
            (root / rel).parent.mkdir(parents=True, exist_ok=True)
            (root / rel).write_text(text, encoding="utf-8")
        return 0
    errs = check(root)
    for e in errs:
        print(f"bibliography: {e}")
    if errs:
        return 1
    print("bibliography: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

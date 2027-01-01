# Exact numbers: in the files of tools/exact_scope.txt a decimal literal must be exact.
# Passes: an integer value or a power of two as denominator (2.0, 0.125, 1e3); a mark on
# the line "// cited: <source>" (rule g), "// exact-ok: <reason>" (a tolerance or limit), or
# the line lies between "// cited-begin: <source>" and "// cited-end", or between
# "// exact-ok-begin: <reason>" and "// exact-ok-end" (a table of constants, rule e).
# Any other decimal literal stops the check with exit code 1. A fraction is 1.0 / 3.0.
# Code after a line "#[cfg(test)]" is not read. Run: python3 -I tools/check_exact_numbers.py
"""Check that new decimal literals in the scope files are exact numbers."""

import re
import sys
from decimal import Decimal
from fractions import Fraction
from pathlib import Path

SCOPE = "tools/exact_scope.txt"
NUMBER = re.compile(
    r"(?<![\w.])(?:0[xob][0-9A-Fa-f_]+|\d[\d_]*(?P<frac>\.(?![.A-Za-z_])[\d_]*)?"
    r"(?P<exp>[eE][+-]?[\d_]+)?(?P<suf>_?(?:f32|f64|[iu](?:8|16|32|64|128|size)))?)",
)
MARKS = ("cited-begin", "cited-end", "cited", "exact-ok-begin", "exact-ok-end", "exact-ok")
NEEDS_TEXT = ("cited-begin", "cited", "exact-ok-begin", "exact-ok")


class Scanner:
    """Split Rust text into code with blanks for strings and comments, plus line comments."""

    def __init__(self, text: str) -> None:
        """Store the text and start empty."""
        self.text = text
        self.out: list[str] = []
        self.comments: dict[int, str] = {}
        self.line = 1

    def emit(self, chunk: str, *, keep: bool) -> None:
        """Append a chunk; blank it (keep the newlines) unless keep is true."""
        for ch in chunk:
            if ch == "\n":
                self.line += 1
            self.out.append(ch if keep or ch == "\n" else " ")

    def line_comment(self, i: int) -> int:
        """Read a line comment from i; return the new index."""
        end = self.text.find("\n", i)
        end = len(self.text) if end < 0 else end
        self.comments[self.line] = self.text[i + 2 : end]
        self.emit(self.text[i:end], keep=False)
        return end

    def block_comment(self, i: int) -> int:
        """Skip a nested block comment from i."""
        depth, j = 0, i
        while j < len(self.text):
            pair = self.text[j : j + 2]
            if pair == "/*":
                depth, j = depth + 1, j + 2
            elif pair == "*/":
                depth, j = depth - 1, j + 2
                if depth == 0:
                    break
            else:
                j += 1
        self.emit(self.text[i:j], keep=False)
        return j

    def string(self, i: int) -> int:
        """Skip a string literal whose opening quote is at i."""
        j = i + 1
        while j < len(self.text) and self.text[j] != '"':
            j += 2 if self.text[j] == "\\" else 1
        j = min(j + 1, len(self.text))
        self.emit(self.text[i:j], keep=False)
        return j

    def raw_string(self, i: int, hashes: int) -> int:
        """Skip a raw string; i is the index of the r, hashes the number of #."""
        close = '"' + "#" * hashes
        start = self.text.find('"', i) + 1
        end = self.text.find(close, start)
        j = len(self.text) if end < 0 else end + len(close)
        self.emit(self.text[i:j], keep=False)
        return j

    def char(self, i: int) -> int:
        """Skip a character literal at i, or pass a lifetime quote."""
        m = re.compile(r"'(?:\\.[^']*|[^'\\])'").match(self.text, i)
        if not m:
            self.emit("'", keep=True)
            return i + 1
        self.emit(m.group(), keep=False)
        return m.end()

    def step(self, i: int) -> int:
        """Handle the text at i; return the next index."""
        two = self.text[i : i + 2]
        ch = self.text[i]
        raw = re.compile(r'b?r(#*)"').match(self.text, i) if ch in "rb" else None
        if two == "//":
            return self.line_comment(i)
        if two == "/*":
            return self.block_comment(i)
        if raw and (i == 0 or not re.match(r"\w", self.text[i - 1])):
            return self.raw_string(i, len(raw.group(1)))
        if ch == '"':
            return self.string(i)
        if ch == "'":
            return self.char(i)
        self.emit(ch, keep=True)
        return i + 1

    def run(self) -> tuple[list[str], dict[int, str]]:
        """Scan all text; return the code lines and the line comments."""
        i = 0
        while i < len(self.text):
            i = self.step(i)
        return "".join(self.out).split("\n"), self.comments


def literal_value(m: re.Match[str]) -> Fraction | None:
    """Return the exact value of a decimal literal, or None if it is not decimal."""
    if m.group().startswith("0") and m.group()[1:2] in ("x", "o", "b"):
        return None
    suffix = (m.group("suf") or "").lstrip("_")
    if not (m.group("frac") or m.group("exp") or suffix.startswith("f")):
        return None
    body = m.group()[: m.end() - m.start() - len(m.group("suf") or "")].replace("_", "")
    return Fraction(Decimal(body.rstrip(".") if body.endswith(".") else body))


def is_exact(value: Fraction) -> bool:
    """Return true when the denominator is a power of two."""
    d = value.denominator
    return d & (d - 1) == 0


def parse_mark(comment: str | None) -> tuple[str, str] | None:
    """Return (mark, text) when the comment starts with a mark."""
    if comment is None:
        return None
    body = comment.strip()
    for mark in MARKS:
        if body.startswith(mark) and body[len(mark) : len(mark) + 1] in (":", "", " "):
            rest = body[len(mark) :]
            if mark.endswith("end") or rest.startswith(":"):
                return mark, rest[1:].strip() if rest.startswith(":") else ""
    return None


def mark_errors(name: str, comments: dict[int, str]) -> list[str]:
    """Return an error for each mark that has no text."""
    errors = []
    for line, comment in sorted(comments.items()):
        mark = parse_mark(comment)
        if mark and mark[0] in NEEDS_TEXT and not mark[1]:
            errors.append(f"{name}:{line}: mark {mark[0]} has no text")
    return errors


def code_before_tests(code: list[str]) -> list[str]:
    """Cut the code lines at a line that is #[cfg(test)]."""
    for n, line in enumerate(code):
        if line.strip() == "#[cfg(test)]":
            return code[:n]
    return code


def check_text(name: str, text: str) -> list[str]:
    """Return the errors of one file text."""
    code, comments = Scanner(text).run()
    errors = mark_errors(name, comments)
    blocks = {"cited": False, "exact-ok": False}
    for n, line in enumerate(code_before_tests(code), start=1):
        mark = parse_mark(comments.get(n))
        if mark:
            update_blocks(blocks, mark)
        inline = bool(mark and mark[1] and mark[0] in ("cited", "exact-ok"))
        ok = blocks["cited"] or blocks["exact-ok"] or inline
        errors += line_errors(name, n, line, ok=ok)
        if mark and mark[0].endswith("-end"):
            blocks[mark[0][:-4]] = False
    return errors


def update_blocks(blocks: dict[str, bool], mark: tuple[str, str]) -> None:
    """Open a block when the mark is a begin mark with text."""
    if mark[0].endswith("-begin") and mark[1]:
        blocks[mark[0][:-6]] = True


def line_errors(name: str, n: int, line: str, *, ok: bool) -> list[str]:
    """Return the errors of the decimal literals in one code line."""
    errors = []
    for m in NUMBER.finditer(line):
        value = literal_value(m)
        if value is not None and not ok and not is_exact(value):
            errors.append(f"{name}:{n}: literal {m.group()} is not exact; use a fraction or mark")
    return errors


PASSES = [
    "let a = 1.0 / 3.0;",
    "let a = 0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1;",
    "let a = 0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\nlet a = 0.1;\nlet b = 0.2;\n// cited-end",
    "let a = 1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\nlet a = 0.3;\n// exact-ok-end",
    "let a = [7, 0xFF, 0b1, 0o7, 1_000];",
    "let a = pair.0 + pair.1.0; let r = 1..2; let m = 1.max(2); let c = 3u8;",
    'let s = "0.1"; // 0.1\n/* a /* 0.1 */ 0.2 */ let t = r#"0.3"#; let c = \'0\';',
    "let a = 3f64 + 2_f32 + 1_000.5;",
    "fn f() {}\n#[cfg(test)]\nlet a = 0.3;",
    "fn f<'a>(x: &'a f64) {}",
]
FAILS = [
    "let a = 0.3333333333333333;",
    "let a = 0.1_f64;",
    "let a = 0.1f32;",
    "let a = 1e-7;",
    "let a = 2.5e-3;",
    "let a = 3.1_41;",
    "let a = 1_000.1;",
    "let a = 1.1e0;",
    "let a = 0.1; // cited:",
    "let a = 0.1; // exact-ok:",
    "// cited-begin:\nlet a = 1;",
    "// cited-end\nlet a = 0.1;",
    "let a = 0.1; // note: cited: x",
]


def self_test() -> int:
    """Run the in-memory cases; return the exit code."""
    bad = [f"should pass: {t!r}" for t in PASSES if check_text("t.rs", t)]
    bad += [f"should fail: {t!r}" for t in FAILS if not check_text("t.rs", t)]
    first = check_text("t.rs", "\nlet a = 0.3333333333333333;")
    if first != ["t.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"]:
        bad.append(f"message form: {first}")
    for line in bad:
        print(line)
    if bad:
        return 1
    print("check_exact_numbers self-test: ok")
    return 0


def check_scope() -> int:
    """Check each file of the scope; return the exit code."""
    errors = []
    for raw in Path(SCOPE).read_text(encoding="utf-8").splitlines():
        path = Path(raw.strip())
        if not raw.strip():
            continue
        if not path.is_file():
            print(f"{SCOPE}: {raw.strip()} is not a file")
            return 1
        errors += check_text(raw.strip(), path.read_text(encoding="utf-8"))
    for error in errors:
        print(error)
    if errors:
        return 1
    print("check_exact_numbers: ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or the check."""
    return self_test() if argv == ["--self-test"] else check_scope()


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

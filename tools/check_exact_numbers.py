"""Check that the source files of tools/exact_scope.txt hold no rounded decimal text.

Standard library only. Run: python3 -I tools/check_exact_numbers.py [--self-test]
"""

import re
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCOPE = ROOT / "tools" / "exact_scope.txt"
NUMBER = re.compile(
    r"(?<![A-Za-z0-9_.])"
    r"(?:0[xob][0-9A-Za-z_]*"
    r"|[0-9][0-9_]*(?:\.(?![.A-Za-z_])[0-9_]*)?(?:[eE][+-]?[0-9_]+)?[A-Za-z0-9_]*)"
)
MARK = re.compile(r"(cited|exact-ok)(-begin|-end)?(?::\s*(.*))?$")
RAW = re.compile(r'r#*"')
CHAR = re.compile(r"'(?:\\(?:x[0-9A-Fa-f]{2}|u\{[0-9A-Fa-f_]+\}|.)|[^\\'])'")


def blank(chunk: str) -> str:
    """Return the chunk with each character but a newline replaced by a space."""
    return "".join(c if c == "\n" else " " for c in chunk)


def block_comment_end(text: str, i: int) -> int:
    """Return the index after the nested block comment that starts at i."""
    depth, j = 1, i + 2
    while j < len(text) and depth:
        if text.startswith("/*", j):
            depth, j = depth + 1, j + 2
        elif text.startswith("*/", j):
            depth, j = depth - 1, j + 2
        else:
            j += 1
    return j


def string_end(text: str, i: int) -> int:
    """Return the index after the string literal that starts at i."""
    j = i + 1
    while j < len(text) and text[j] != '"':
        j += 2 if text[j] == "\\" else 1
    return min(j + 1, len(text))


def raw_string_end(text: str, i: int) -> int:
    """Return the index after the raw string literal that starts at i."""
    opener = RAW.match(text, i)
    hashes = len(opener.group(0)) - 2 if opener else 0
    end = text.find('"' + "#" * hashes, i)
    return len(text) if end < 0 else end + 1 + hashes


def split_code(text: str) -> tuple[str, dict[int, list[str]]]:
    """Return (code, comments): code with comments, strings and chars blanked; comments by line."""
    code = []
    comments = {}
    i, n, line = 0, len(text), 1
    while i < n:
        c = text[i]
        j = None
        if text.startswith("//", i):
            j = text.find("\n", i)
            j = n if j < 0 else j
            comments.setdefault(line, []).append(text[i + 2 : j].strip())
        elif text.startswith("/*", i):
            j = block_comment_end(text, i)
        elif c == "r" and RAW.match(text, i) and not re.match(r"\w", text[i - 1 : i]):
            j = raw_string_end(text, i)
        elif c == '"':
            j = string_end(text, i)
        elif c == "'":
            m = CHAR.match(text, i)
            if m:
                j = m.end()
        if j is None:
            code.append(c)
            line += c == "\n"
            i += 1
        else:
            code.append(blank(text[i:j]))
            line += text[i:j].count("\n")
            i = j
    return "".join(code), comments


def decimal_value(token: str) -> Fraction | None:
    """Return the Fraction of a decimal literal token, or None when it is not a decimal literal."""
    t = token.replace("_", "")
    if t[:2] in ("0x", "0o", "0b"):
        return None
    suffix = re.search(r"f(32|64)$", t)
    if suffix:
        t = t[: suffix.start()]
    if not re.fullmatch(r"[0-9]+(?:\.[0-9]*)?(?:[eE][+-]?[0-9]+)?", t):
        return None
    if not suffix and not re.search(r"[.eE]", t):
        return None
    mantissa, _, exp = re.sub(r"[eE]", "e", t).partition("e")
    return Fraction(mantissa.rstrip(".")) * Fraction(10) ** int(exp or 0)


def exact_in_binary(value: Fraction) -> bool:
    """Return true when the denominator is a power of two."""
    d = value.denominator
    return d & (d - 1) == 0


def is_power_of_ten(token: str) -> bool:
    """Return true for the form 1eN with N of 0 or more."""
    return re.fullmatch(r"1[eE]\+?[0-9]+(?:f32|f64)?", token.replace("_", "")) is not None


def collect_marks(
    name: str, comments: dict[int, list[str]], last: int
) -> tuple[dict[int, str], list[str]]:
    """Return (allowed line -> kind, errors) from the mark comments."""
    allowed, errors, region = {}, [], None
    for ln in range(1, last + 1):
        for com in comments.get(ln, []):
            m = MARK.match(com)
            if not m:
                continue
            kind, part, reason = m.group(1), m.group(2), (m.group(3) or "").strip()
            if part == "-end":
                region = None
            elif not reason:
                errors.append(f"{name}:{ln}: mark '{kind}{part or ''}' has no text after the colon")
            elif part == "-begin":
                region = kind
            else:
                allowed[ln] = kind
        if region and ln not in allowed:
            allowed[ln] = region
    return allowed, errors


def check_text(name: str, text: str) -> list[str]:
    """Return a list of error messages for one source file text."""
    lines = text.split("\n")
    cut = next((k for k, s in enumerate(lines) if s.strip() == "#[cfg(test)]"), len(lines))
    text = "\n".join(lines[:cut])
    code, comments = split_code(text)
    allowed, errors = collect_marks(name, comments, cut)
    for ln, src in enumerate(code.split("\n"), 1):
        for m in NUMBER.finditer(src):
            value = decimal_value(m.group(0))
            tok = m.group(0)
            if value is None or exact_in_binary(value) or is_power_of_ten(tok) or ln in allowed:
                continue
            errors.append(f"{name}:{ln}: literal {tok} is not exact; use a fraction or mark")
    return errors


def check_scope() -> list[str]:
    """Check each file of tools/exact_scope.txt."""
    errors = []
    for line in SCOPE.read_text(encoding="utf-8").split("\n"):
        rel = line.strip()
        if not rel:
            continue
        path = ROOT / rel
        if not path.is_file():
            errors.append(f"{rel}: path of tools/exact_scope.txt does not exist")
            continue
        errors.extend(check_text(rel, path.read_text(encoding="utf-8")))
    return errors


PASS_CASES = [
    "let a = 1.0 / 3.0;",
    "let a = 0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1;",
    "let a = 0.1; // cited: Smith 1990, table 2",
    "// cited-begin: Smith 1990\nlet a = 0.1;\nlet b = 0.2;\n// cited-end",
    "let a = 1e-18; // exact-ok: stop limit of the series",
    "// exact-ok-begin: formula 4/405\nlet a = 0.3;\n// exact-ok-end",
    "let a = 7; let b = 0xFF; let c = 0b1; let d = 0o7; let e = 1_000;",
    "let a = pair.0 + pair.1.0; let r = 1..2; let m = 1.max(2); let s = 3u8;",
    "let s = \"0.1\"; let c = '0'; // 0.1",
    '/* 0.1 /* 0.2 */ */ let a = r#"0.3"#;',
    "let a = 3f64 + 2_f32 + 1_000.5;",
    "let a = 0.5;\n#[cfg(test)]\nmod t { fn f() { let a = 0.3; } }",
    "fn f<'a>(x: &'a f64) {}",
]
FAIL_CASES = [
    "let a = 0.3333333333333333;",
    "let a = 0.1_f64;",
    "let a = 0.1f32;",
    "let a = 1e-7;",
    "let a = 0.1; // cited:",
    "let a = 0.1; // exact-ok:   ",
    "// cited-begin:\nlet a = 0.1;\n// cited-end",
    "// cited-begin: x\n// cited-end\nlet a = 0.1;",
    "let a = 2.5e-3;",
    "let a = 3.1_41;",
    "let a = 0.1; // note: cited: x",
    "let a = 1_000.1;",
    "let a = 1.1e0;",
]


def self_test() -> int:
    """Run the pass and fail cases; return the exit code."""
    failures = []
    for k, text in enumerate(PASS_CASES):
        errs = check_text("ok", text)
        if errs:
            failures.append(f"pass case {k} refused: {errs}")
    for k, text in enumerate(FAIL_CASES):
        if not check_text("bad", text):
            failures.append(f"fail case {k} passed: {text!r}")
    named = check_text("f.rs", "fn f() {\n    let a = 0.3333333333333333;\n}")
    want = "f.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    if named != [want]:
        failures.append(f"message form: {named}")
    if check_text("f.rs", "fn f() {\n    let a = 1.0 / 3.0;\n}"):
        failures.append("1.0 / 3.0 refused")
    for f in failures:
        print("self-test FAIL:", f)
    if failures:
        return 1
    print("check_exact_numbers self-test: ok")
    return 0


def main() -> int:
    """Run the self-test or the check; return the exit code."""
    if "--self-test" in sys.argv[1:]:
        return self_test()
    errors = check_scope()
    for e in errors:
        print(e)
    if errors:
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())

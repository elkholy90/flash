#!/usr/bin/env python3
"""Mechanical Python 2 -> 3 port of the vendored PyModel `pymodel` package.

Three classes of change, nothing else:
  1. implicit relative imports -> explicit package-relative imports
  2. `print` statements        -> `print()` calls
  3. stdlib APIs removed in py3 -> `inspect.getargspec`, `imp.new_module`

Every rewrite is printed so the port is auditable line by line.
"""

import pathlib
import re
import sys

LOCAL = (
    "FSM|model|ActionNameCoverage|Analyzer|AnalyzerOptions|Dot|GraphicsOptions|"
    "ModelProgram|observation_queue|pma|pmg|pmt|pmv|ProductModelProgram|"
    "StateCoverage|TesterOptions|TestSuite|ViewerOptions|wsgidemo|wsgirunner"
)

log = []


def note(name, old, new):
    log.append((name, " ".join(old.split()), new))


def fix_imports(src, name):
    out = []
    for line in src.splitlines():
        m = re.match(rf"^(\s*)import\s+({LOCAL})(\s+as\s+\w+)?\s*$", line)
        if m:
            indent, mod, alias = m.group(1), m.group(2), m.group(3) or ""
            new = f"{indent}from . import {mod}{alias}"
            note(name, line, new)
            out.append(new)
            continue
        m = re.match(rf"^(\s*)from\s+({LOCAL})\s+import\s+(.+?)\s*$", line)
        if m:
            indent, mod, what = m.group(1), m.group(2), m.group(3)
            new = f"{indent}from .{mod} import {what}"
            note(name, line, new)
            out.append(new)
            continue
        out.append(line)
    return "\n".join(out) + "\n"


def depth(s):
    """Bracket depth of a code fragment, ignoring brackets in string literals."""
    d, q, esc = 0, None, False
    for ch in s:
        if esc:
            esc = False
            continue
        if ch == "\\":
            esc = True
        elif q:
            if ch == q:
                q = None
        elif ch in "'\"":
            q = ch
        elif ch == "#":
            break
        elif ch in "([{":
            d += 1
        elif ch in ")]}":
            d -= 1
    return d


def split_trailing_comment(line):
    q, esc = None, False
    for i, ch in enumerate(line):
        if esc:
            esc = False
            continue
        if ch == "\\":
            esc = True
        elif q:
            if ch == q:
                q = None
        elif ch in "'\"":
            q = ch
        elif ch == "#" and (i == 0 or line[i - 1] in " \t"):
            return line[:i].rstrip(), line[i:]
    return line, ""


def fix_print(src, name):
    lines = src.splitlines()
    out, i = [], 0
    while i < len(lines):
        bare = re.match(r"^(\s*)print\s*$", lines[i])
        m = re.match(r"^(\s*)print\s+(?!\()(.*)$", lines[i]) or bare
        if not m:
            out.append(lines[i])
            i += 1
            continue

        indent = m.group(1)
        # bare `print` -> newline
        if bare or m.group(2).strip() == "":
            note(name, lines[i], f"{indent}print()")
            out.append(f"{indent}print()")
            i += 1
            continue

        # gather the whole logical line: backslash continuations or open brackets
        body, consumed, j = "", 0, i
        while j < len(lines):
            raw = lines[j]
            code, comment = split_trailing_comment(raw if j > i else indent + m.group(2))
            body += (" " if body else "") + code.strip().rstrip("\\").strip()
            consumed += 1
            d = depth(body)
            complete = d <= 0 and not raw.rstrip().endswith("\\")
            tail_comment = comment if (complete or j == len(lines) - 1) else ""
            if complete:
                break
            j += 1
        trailing = "  " + tail_comment if tail_comment else ""

        # py2 `print x,` suppresses the newline
        end = ""
        if body.endswith(",") and depth(body[:-1]) >= 0:
            body, end = body[:-1].rstrip(), ", end=''"

        new = f"{indent}print({body}{end}){trailing}"
        note(name, "\n".join(lines[i:i + consumed]), new)
        out.append(new)
        i += consumed
    return "\n".join(out) + "\n"


def fix_stdlib(src, name):
    out = src
    for old, new in (("inspect.getargspec(", "inspect.getfullargspec("),
                     ("imp.new_module(", "types.ModuleType(")):
        n = out.count(old)
        if n:
            out = out.replace(old, new)
            note(name, old, f"{new}  (x{n})")
    new, n = re.subn(r"^import imp$", "import types", out, flags=re.M)
    if n:
        out = new
        note(name, "import imp", "import types")
    # `reduce` stopped being a builtin in py3
    if re.search(r"\breduce\(", out) and "import reduce" not in out:
        new = re.sub(r"^(from operator import concat)$",
                     "from functools import reduce\n\\1", out, count=1, flags=re.M)
        if new != out:
            out = new
            note(name, "(reduce used without import)", "from functools import reduce")
    return out


def main(pkg_dir):
    pkg = pathlib.Path(pkg_dir)
    for f in sorted(pkg.glob("*.py")):
        src = f.read_text()
        src = fix_imports(src, f.name)
        src = fix_print(src, f.name)
        src = fix_stdlib(src, f.name)
        f.write_text(src)
    for name, old, new in log:
        print(f"{name}: {old!r}\n    -> {new!r}")
    print(f"\n{len(log)} rewrites across {len({n for n, _, _ in log})} files")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))

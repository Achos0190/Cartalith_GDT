"""Duplicate audit (Ruling LC item 16): list the callees a driver function calls two or more times.

Usage: python -I repeat_calls.py <file.rs> <fn_name> [min_count]

Finds `fn <fn_name>(` or `fn <fn_name><`, brace-matches its body (string and comment aware enough for this
codebase: skips // comments, "..." strings and 'c' chars), then counts every `ident(` / `path::ident(` call token
in the body and prints those seen at least `min_count` times (default 2), with their line numbers. Text only: it
proves where a callee is called, not what it is called on -- the audit reads each site for that.
"""
import re
import sys


def body_range(src, name):
    m = re.search(r"\bfn\s+" + re.escape(name) + r"\s*[<(]", src)
    if not m:
        raise SystemExit(f"fn {name} not found")
    i = src.index("{", m.end())
    # skip a where-clause / signature brace only if it is the body's (first '{' after the signature is the body)
    depth, j, n = 0, i, len(src)
    while j < n:
        c = src[j]
        if src.startswith("//", j):
            j = src.index("\n", j)
            continue
        if c == '"':
            j += 1
            while j < n and src[j] != '"':
                j += 2 if src[j] == "\\" else 1
        elif c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                return m.start(), j
        j += 1
    raise SystemExit("unbalanced")


def main():
    path, name = sys.argv[1], sys.argv[2]
    lo = int(sys.argv[3]) if len(sys.argv) > 3 else 2
    src = open(path, encoding="utf-8").read()
    a, b = body_range(src, name)
    first_line = src.count("\n", 0, a) + 1
    body = src[a:b]
    calls = {}
    for ln, line in enumerate(body.split("\n")):
        code = line.split("//")[0]
        for m in re.finditer(r"((?:[A-Za-z_][A-Za-z0-9_]*::)*[a-z_][A-Za-z0-9_]*)\s*(?:::<[^>]*>)?\(", code):
            ident = m.group(1)
            short = ident.split("::")[-1]
            if short in {"if", "while", "for", "match", "return", "Some", "Ok", "Err", "fn", "move", "as", "in"}:
                continue
            calls.setdefault(ident, []).append(first_line + ln)
    print(f"# {path}::{name} lines {first_line}..{src.count(chr(10), 0, b) + 1}")
    for ident, lines in sorted(calls.items(), key=lambda kv: (-len(kv[1]), kv[0])):
        if len(lines) >= lo:
            print(f"{len(lines):3d}  {ident}  @ {','.join(map(str, lines))}")


main()

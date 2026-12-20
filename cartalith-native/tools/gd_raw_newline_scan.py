"""List every single-quoted or double-quoted GDScript string literal that spans a raw newline.

Why: GDScript accepts a real line break inside "..." , so `text.split("<LF>")` parses and runs.  The repository stores
LF, but a Windows checkout (autocrlf) and so every Windows and Android build here turns that into CR LF, and the
literal then holds "\\r\\n": `split` finds no delimiter, a joined report gains a second break, a comparison fails.
Write the `\\n` escape instead.  `MISTAKES.md`, "Put a raw line break inside a GDScript string literal".

Usage: python -I cartalith-native/tools/gd_raw_newline_scan.py <godot-project dir> [--probes]
Prints `path:line: <first 70 characters>` per offending literal; exit 1 when any is found.  Files whose name begins with
an underscore (probes and their helpers) are skipped unless `--probes` is given.  Triple-quoted strings and comments are
read as such.  Read-only.
"""
import os
import sys


def raw_newline_strings(s):
    """(start, end) offsets of each quoted literal in `s` that contains a line break."""
    i, n, out = 0, len(s), []
    while i < n:
        c = s[i]
        if c == "#":
            while i < n and s[i] != "\n":
                i += 1
            continue
        if c in "\"'":
            if s[i:i + 3] == c * 3:
                j = s.find(c * 3, i + 3)
                i = n if j < 0 else j + 3
                continue
            st = i
            i += 1
            while i < n and s[i] != c:
                i += 2 if s[i] == "\\" else 1
            if "\n" in s[st:i + 1]:
                out.append((st, i + 1))
        i += 1
    return out


def main():
    root = sys.argv[1]
    probes = "--probes" in sys.argv
    sys.stdout.reconfigure(encoding="utf-8")
    found = 0
    for dp, dn, fn in os.walk(root):
        dn[:] = [d for d in dn if d not in (".godot", ".git", "addons")]
        for f in sorted(fn):
            if not f.endswith(".gd") or (f.startswith("_") and not probes):
                continue
            p = os.path.join(dp, f)
            s = open(p, "rb").read().decode("utf-8")
            for a, b in raw_newline_strings(s):
                found += 1
                print("%s:%d: %r" % (p, s.count("\n", 0, a) + 1, s[a:b][:70]))
    sys.exit(1 if found else 0)


main()

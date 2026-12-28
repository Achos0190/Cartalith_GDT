"""R2 step S1-a1: is any of the 22 functions named anywhere, as a word or as a name built from parts?

WHAT   Reads one revision with git, so the answer does not depend on the working tree.
       1. every line of every tracked text file that holds one of the names as a whole word, the definition itself left out
          (documents, evidence and archive are counted, not printed: they call nothing);
       2. every string in the shell, its tools and the Rust sources that ends in `_` and begins one of the names, or begins with
          `_` and ends one: the pieces a call by name could be put together from.
WHY    GDScript finds a wrong name in a typed call when it loads a script, but not in `call`, `callv`, `has_method`, `Callable`
       or a signal connected by name. Those take a string, and a string is found here.
CONTROL `_saf_dispatch` (used only through a string) and `build_faction` (only ever built, `"build_" + key`) must be found, or the
       search is blind and the script fails.
NEVER  Reads a file outside the repository, or prints "unused" for a name it did not search.

Usage: python -I search.py [revision]      (default HEAD; the step's parent is 6b98b6683)
"""
import re
import subprocess
import sys

REV = sys.argv[1] if len(sys.argv) > 1 else "HEAD"
NAMES = """fan_lifts _entity_fields _simplify all_roots pressure_mapping_text stale_mark selected_id insert_note_link _not_built
set_selected_label get_overlay_adjust current_layer message_tier solid_extent engine_kind in_submenu tile_at device_name
peek_grab_rect note_dirty node_cap patch_triangles""".split()
# The two controls: found only by (1) through a string, and only by (2).
CONTROL_WORD, CONTROL_PART = "_saf_dispatch", "build_faction"


def grep(args, paths):
    """`git grep` over REV: (file, line number, text) of every hit; a pattern with no hit is an empty list, an error stops."""
    top = subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True, check=True).stdout.strip()
    r = subprocess.run(["git", "-C", top, "grep", "-nI", *args, REV, "--", *paths], capture_output=True, text=True, encoding="utf8", errors="replace")
    if r.returncode not in (0, 1):
        sys.exit(r.stderr)
    return [tuple(l[len(REV) + 1:].split(":", 2)) for l in r.stdout.splitlines()]


def is_text(f):
    """A document, evidence or an archived file: it describes the shell and calls nothing."""
    return f.endswith(".md") or f.startswith(("archive/", "reference/", "html/")) or "/evidence/" in f


words = grep(["-wE", "|".join(NAMES + [CONTROL_WORD])], ["."])
print(f"revision {REV}: {len(words)} lines hold one of the names")
for n in NAMES + [CONTROL_WORD]:
    at = re.compile(r"(?<!\w)" + n + r"(?!\w)")
    hits = [h for h in words if at.search(h[2])]
    code = [h for h in hits if not is_text(h[0]) and not re.match(r"\s*(static )?func " + n + r"\(", h[2])]
    if n == CONTROL_WORD:
        if not any(f'"{n}"' in h[2] for h in code):
            sys.exit("CONTROL NOT FOUND: a name used only through a string was missed")
        continue
    print(f"{n}: {len(code)} in code, {sum(is_text(h[0]) for h in hits)} in documents")
    for f, i, t in code:
        print(f"    {f}:{i}: {t.strip()[:150]}")

print("\npieces a name could be built from:")
found = set()
SRC = [f"cartalith-native/{d}/*.{e}" for d in ("godot-project", "crates", "tools") for e in ("gd", "rs", "py", "json", "tscn")]
for f, i, t in grep(["-E", r'"([A-Za-z_]+_|_[A-Za-z_]+)"'], [":(glob)" + s.replace("/*.", "/**/*.") for s in SRC]):
    if t.lstrip().startswith(("#", "//")):
        continue
    for s in re.findall(r'"([A-Za-z_]+)"', t):
        for n in NAMES + [CONTROL_PART]:
            if len(s) > 2 and s != n and (s.endswith("_") and n.startswith(s) or s.startswith("_") and n.endswith(s)):
                found.add((n, s, f"{f}:{i}: {t.strip()[:150]}"))
if not any(n == CONTROL_PART for n, _, _ in found):
    sys.exit("CONTROL NOT FOUND: a name built from parts was missed")
for n, s, where in sorted(found):
    if n != CONTROL_PART:
        print(f'  {n} from "{s}": {where}')

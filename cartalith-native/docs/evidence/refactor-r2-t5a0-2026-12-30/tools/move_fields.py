"""Moves fields of `WorldGen` into `WorldSession` (T5's safe way): the script of T5-a0's dry run, a start for T5-a1's.

    python -I move_fields.py <cartalith-native> <field>...        writes the tree; run it on a clean one, then compile

For each field: its declaration with doc and attributes goes from `struct WorldGen` to `struct WorldSession` as `pub`, its line in
`init` to `WorldSession::new`, and `self.<field>` becomes `self.s.<field>` inside every `impl .. WorldGen` block.

It reads code, not comments or strings (blanked to spaces first, so a brace or a `self.x` in one counts for nothing).

What it leaves to the compiler, which refuses each: a field read through another name (`wg.sea_level`), a `Self { field, .. }`
pattern, a type that needs a path or a crate the app crate does not have, a private type. What it leaves to the reader: the line
of the start values' test (PT-3), which it prints, and comments that name `self.<field>`.

Must never: touch `self.<field>(`, a method; or an `impl` of another type, whose `self.<field>` is another field.
"""
import glob
import re
import sys

ROOT, FIELDS = sys.argv[1], sys.argv[2:]
GODOT, SESSION = ROOT + "/crates/cartalith-godot/src/", ROOT + "/crates/cartalith-app/src/session.rs"


def read(p):
    return open(p, "rb").read().decode("utf-8")


def write(p, t):
    open(p, "wb").write(t.encode("utf-8"))


# Comments, raw strings, strings, characters: in this order, at each place the first that fits.
SKIP = re.compile(r'//[^\n]*|/\*.*?\*/|\bb?r(#*)".*?"\1|b?"(?:\\.|[^"\\])*"|b?\'(?:\\[^\n]{1,9}?|[^\\\'\n])\'', re.S)


def code(t):
    """`t` with comments, strings and characters blanked, every position kept."""
    return SKIP.sub(lambda m: re.sub(r"[^\n]", " ", m.group()), t)


def close(c, i):
    """The place after the brace that closes the one before `i`."""
    d = 1
    while d:
        d += {"{": 1, "}": -1}.get(c[i], 0)
        i += 1
    return i


def cut(t, start, end, field, what):
    """Takes `field`'s line(s) between `start` and `end` out of `t`, doc and attributes with it. Returns (t, the text)."""
    m = re.compile(r"^(?:[ \t]*(?://|#\[)[^\n]*\n)*[ \t]*" + field + r"(?=\s*[:,])", re.M).search(t, start, end)
    assert m, f"{field}: no {what}"
    c, i, d = code(t), m.end(), 0
    while d or c[i] != ",":
        d += {"(": 1, "[": 1, "{": 1, "<": 1, ")": -1, "]": -1, "}": -1, ">": -1}.get(c[i], 0)
        i += 1
    i = t.index("\n", i) + 1
    return t[: m.start()] + t[i:], t[m.start() : i]


lib, ses = read(GODOT + "lib.rs"), read(SESSION)
decls, starts = [], []
for f in FIELDS:
    a = lib.index("\nstruct WorldGen {") + len("\nstruct WorldGen {")
    lib, d = cut(lib, a, close(code(lib), a), f, "declaration")
    a = lib.index("            s: WorldSession::new(),")
    lib, s = cut(lib, a, close(code(lib), a), f, "start value")
    decls.append(re.sub(r"(?m)^(    )" + f + ":", r"\1pub " + f + ":", d))
    starts.append(re.sub(r"(?m)^    ", "", s))
    print("PT-3 needs a line for", s.strip().splitlines()[-1])
write(GODOT + "lib.rs", lib)
nl = "\r\n" if "\r\n" in ses else "\n"
ses = re.sub(r"pub struct WorldSession \{(\s*)\}", lambda m: "pub struct WorldSession {" + nl + "}", ses)
ses = re.sub(r"        Self \{\}", lambda m: "        Self {" + nl + "        }", ses)
a = ses.index("pub struct WorldSession {"); b = close(code(ses), a + len("pub struct WorldSession {")) - 1
ses = ses[:b] + "".join(decls) + ses[b:]
a = ses.index("        Self {") + len("        Self {"); b = ses.rindex("\n", 0, close(code(ses), a)) + 1
write(SESSION, ses[:b] + "".join("    " + s.lstrip(" ").join(["        ", ""]) for s in starts) + ses[b:])

READ = re.compile(r"\bself\s*\.\s*(?=(?:" + "|".join(FIELDS) + r")\b(?!\s*\())")
total = 0
for p in sorted(glob.glob(GODOT + "**/*.rs", recursive=True)):
    t = read(p); c = code(t); spots = []
    for m in re.finditer(r"\bimpl\b[^{;]*?\b(?:crate::)?WorldGen\s*\{", c):
        spots += [x.end() for x in READ.finditer(c, m.end(), close(c, m.end()))]
    for i in reversed(spots):
        t = t[:i] + "s." + t[i:]
    if spots:
        write(p, t); total += len(spots); print(f"{len(spots):5} {p[len(GODOT):]}")
print(total, "places")

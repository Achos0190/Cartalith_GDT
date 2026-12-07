#!/usr/bin/env python3
"""
Ruling BK annotation-audit census -- v2 (2026-09-28).

Reconciles census_v1.py (the script used unmodified by batches 5-11 and
originally embedded in ANNOTATION_AUDIT.md) against the fact that batches
5-11 were themselves annotating code to a convention v1 could not see, so
every one of those batches self-reported "0/0/0 unchanged" against v1 while
v1's own re-run (this file's predecessor) disagreed -- e.g. spatial
items_undoc 175, climate items_undoc 8 / tests_unprotected 50, engine
items_undoc 12. Three rule changes, decided this session against Ruling BK's
own wording in LARGE_ITEM_RULINGS.md:

1. A `#[test] fn` is documented by a `// Protects:` (or `/// Protects:`)
   line, in EITHER of the two places this tree actually uses:
     (a) as a /// doc comment directly above the #[test] attribute (batches
         5-9's convention, e.g. cartalith-climate's geoid.rs/koppen.rs), or
     (b) as the first non-blank line inside the test body (batch 11's
         convention, e.g. cartalith-spatial's contour.rs -- this is also the
         convention this session's own brief specifies going forward).
   v1 only ever scanned forward from the `#[test]` line to the closing
   brace, so it saw (b) but not (a) -- explaining why climate, which used
   convention (a) throughout, still showed 50/65 "unprotected" after batch 9
   supposedly closed it. v1 also fed every `fn` (test or not) through the
   same bare `fn`-with-no-/// check for the *items* column, so a test body
   documented only by (b) still counted as an undocumented "item" even
   though BK's test requirement was satisfied -- explaining spatial's 175.
   Rule: a test fn counts as documented (removed from both items_undoc and
   tests_unprotected) if EITHER (a) or (b) holds.
2. A bare `mod x;` (or `pub mod x;` / `pub(crate) mod x;`) declaration --
   no body on the line, just a semicolon -- is documented if the file it
   points at (`x.rs` or `x/mod.rs`, sibling to the declaring file) opens
   with a `//!` module doc. BK's own wording asks for a doc "on every
   function, module and type"; a `//!` living in the module's own file
   satisfies that for the declaration line, which is why v1's blanket "no
   preceding ///" rule over-counted every crate that (correctly) puts its
   module doc inside the module rather than at the `mod` keyword.
3. An inline `mod tests { ... }` block (not a declaration -- rule 2 does
   not apply) still needs its own doc per BK; nothing here should be read as
   exempting it. No fixture in this run needed a rule for that case; punting
   would be dishonest, so it is called out here as unresolved rather than
   silently subsumed by rule 1 or 2.

`preceded_by_doc` (item-level, non-test) and the const/GDScript checks are
UNCHANGED from v1 -- only the test-fn and mod-declaration handling differ.
Trait-impl methods: this script still does not special-case them (rule 3 of
the census reconciliation task explicitly leaves "trait-impl methods still
need a doc only where non-obvious" as a human judgement call, not a
heuristic one -- a script cannot tell "obvious" from "not"). They are
counted the same as any other fn; a human pass (not this script) decides
whether a given trait-impl fn's gap is real.

Usage: python census_v2.py <repo_root>
Prints one JSON object per crate/target to stdout (one line each), then a
final line "TOTAL_RUST <json>".
"""
import sys, os, re, json

def list_rs_files(root):
    out = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = [d for d in dirnames if d not in ("target", ".git")]
        for f in filenames:
            if f.endswith(".rs"):
                out.append(os.path.join(dirpath, f))
    return sorted(out)

def list_gd_files(root):
    out = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = [d for d in dirnames if d not in (".git",)]
        for f in filenames:
            if f.endswith(".gd"):
                out.append(os.path.join(dirpath, f))
    return sorted(out)

ITEM_RE = re.compile(
    r'^\s*(pub(\(crate\))?\s+)?(unsafe\s+)?(async\s+)?(extern\s+"[^"]*"\s+)?'
    r'(fn|struct|enum|trait|mod)\s+(\w+)'
)
MOD_DECL_RE = re.compile(
    r'^\s*(pub(\(crate\))?\s+)?mod\s+(\w+)\s*;\s*(//.*)?$'
)
TEST_ATTR_RE = re.compile(r'^\s*#\[test\]')
CONST_RE = re.compile(r'^\s*(pub(\(crate\))?\s+)?const\s+[A-Za-z_][A-Za-z0-9_]*\s*:.*=\s*(.*);?\s*$')
NUMERIC_RE = re.compile(r'(?<![A-Za-z_])-?\d[\d_]*(\.\d[\d_]*)?(e-?\d+)?(f32|f64|u8|u16|u32|u64|i8|i16|i32|i64|usize|isize)?(?![A-Za-z_])')
FUNC_RE = re.compile(r'^\s*func\s+\w+')
PROTECTS_RE = re.compile(r'protects?\s*:', re.IGNORECASE)

def is_doc_line(line):
    s = line.strip()
    return s.startswith('///') or s.startswith('//!')

def is_attr_line(line):
    s = line.strip()
    return s.startswith('#[') or s.startswith('#![')

def preceded_by_doc(lines, idx):
    i = idx - 1
    while i >= 0:
        s = lines[i].strip()
        if s == '' or is_attr_line(lines[i]):
            i -= 1
            continue
        return is_doc_line(lines[i])
    return False

def preceded_by_any_comment(lines, idx, comment_prefixes):
    i = idx - 1
    while i >= 0:
        s = lines[i].strip()
        if s == '':
            i -= 1
            continue
        for p in comment_prefixes:
            if s.startswith(p):
                return True
        return False
    return False

def preceding_comment_block_has_protects(lines, idx):
    """Rule 1a: walk upward over a contiguous run of blank/attribute/
    comment lines above a #[test] attribute (idx points at the #[test]
    line itself) and check whether any /// or // line in that run mentions
    "protect(s)". Stops at the first non-blank/non-attr/non-comment line."""
    i = idx - 1
    while i >= 0:
        s = lines[i].strip()
        if s == '' or is_attr_line(lines[i]):
            i -= 1
            continue
        if s.startswith('///') or s.startswith('//'):
            if PROTECTS_RE.search(s):
                return True
            i -= 1
            continue
        break
    return False

def test_fn_window_and_body_protects(lines, idx):
    """Rule 1b (plus v1's original forward scan, kept as a fallback): scan
    forward from the #[test] attribute to the function's closing brace and
    check the whole body for "protect(s)" -- this also catches a Protects
    line placed first inside the body, which is this session's own
    going-forward convention, without requiring it to be the literal first
    statement (a script cannot reliably find "first statement" past
    attributes/blank lines without a real parser)."""
    window = []
    j = idx
    fn_seen = False
    brace_depth = 0
    steps = 0
    while j < len(lines) and steps < 4000:
        window.append(lines[j])
        if re.match(r'^\s*(pub\s+)?(async\s+)?fn\s+\w+', lines[j]):
            fn_seen = True
        if fn_seen:
            brace_depth += lines[j].count('{') - lines[j].count('}')
            if brace_depth <= 0 and '{' in ''.join(window):
                break
        j += 1
        steps += 1
    body = '\n'.join(window)
    return bool(PROTECTS_RE.search(body))

PATH_ATTR_RE = re.compile(r'^\s*#\[path\s*=\s*"([^"]+)"\s*\]')

def resolve_mod_target(path, modname, lines=None, idx=None):
    """Rule 2: the file a `mod x;` declaration points at, resolved the way
    rustc does it, or None when no such file exists.
      1. A `#[path = "..."]` attribute directly above the declaration (a run
         of attribute/comment/blank lines is walked upward) names the file
         relative to the declaring file's directory.
      2. Otherwise, in a `mod.rs`/`lib.rs`/`main.rs` the module is the
         sibling `x.rs` or `x/mod.rs`; in any other file `foo.rs` it is
         `foo/x.rs` or `foo/x/mod.rs` (the `<mod>/tests.rs` layout).
    The old sibling-only rule missed (1) and the `foo/x.rs` half of (2), so
    it flagged a `mod tests;` whose file opens with `//!` as undocumented.
    Never returns a guess: an unresolved declaration stays None so the
    caller counts it undocumented rather than assuming a doc exists."""
    d = os.path.dirname(path)
    if lines is not None and idx is not None:
        i = idx - 1
        while i >= 0:
            s = lines[i].strip()
            if s == '' or s.startswith('//') or s.startswith('#['):
                m = PATH_ATTR_RE.match(lines[i])
                if m:
                    p = os.path.normpath(os.path.join(d, m.group(1)))
                    return p if os.path.isfile(p) else None
                i -= 1
                continue
            break
    base = os.path.basename(path)
    if base in ('mod.rs', 'lib.rs', 'main.rs'):
        root = d
    else:
        root = os.path.join(d, base[:-3])
    for c in (os.path.join(root, modname + '.rs'), os.path.join(root, modname, 'mod.rs')):
        if os.path.isfile(c):
            return c
    return None

def file_opens_with_module_doc(path):
    try:
        with open(path, 'r', encoding='utf-8', errors='replace') as f:
            for line in f:
                s = line.strip()
                if s == '':
                    continue
                return s.startswith('//!')
    except OSError:
        return False
    return False

def scan_rust_file(path):
    with open(path, 'r', encoding='utf-8', errors='replace') as f:
        text = f.read()
    lines = text.split('\n')
    loc = sum(1 for l in lines if l.strip() != '')

    items_total = 0
    items_undoc = 0
    tests_total = 0
    tests_unprotected = 0
    consts_with_numeric = 0
    consts_undoc = 0

    # Pre-scan: mark which line indices are #[test] fns and whether that
    # test is "protected" by either rule 1a or 1b, so the items loop below
    # can treat the matching `fn` item as documented.
    protected_test_fn_lines = set()
    for idx, line in enumerate(lines):
        if TEST_ATTR_RE.match(line):
            tests_total += 1
            protected = preceding_comment_block_has_protects(lines, idx) or \
                        test_fn_window_and_body_protects(lines, idx)
            if not protected:
                tests_unprotected += 1
            else:
                # Find the fn line this attribute governs (skip blank/attr
                # lines forward) so the items loop can exempt it.
                j = idx + 1
                while j < len(lines):
                    s = lines[j].strip()
                    if s == '' or is_attr_line(lines[j]):
                        j += 1
                        continue
                    protected_test_fn_lines.add(j)
                    break

    for idx, line in enumerate(lines):
        # Rule 2: a bare `mod x;` declaration is documented by its target
        # file's own `//!`, not by a preceding `///` at the declaration site.
        mdecl = MOD_DECL_RE.match(line)
        if mdecl:
            items_total += 1
            target = resolve_mod_target(path, mdecl.group(3), lines, idx)
            documented = preceded_by_doc(lines, idx)
            if not documented and target:
                documented = file_opens_with_module_doc(target)
            if not documented:
                items_undoc += 1
            continue
        if ITEM_RE.match(line):
            items_total += 1
            if idx in protected_test_fn_lines:
                continue  # rule 1: protected test fn counts as documented
            if not preceded_by_doc(lines, idx):
                items_undoc += 1
        m = CONST_RE.match(line)
        if m:
            rhs = m.group(3) if m.lastindex and m.lastindex >= 3 else ''
            has_numeric = bool(NUMERIC_RE.search(rhs)) if rhs else bool(NUMERIC_RE.search(line))
            has_inline_comment = '//' in line
            if has_numeric:
                consts_with_numeric += 1
                if not has_inline_comment and not preceded_by_any_comment(lines, idx, ('//',)):
                    consts_undoc += 1

    return dict(
        files=1, loc=loc,
        items_total=items_total, items_undoc=items_undoc,
        tests_total=tests_total, tests_unprotected=tests_unprotected,
        consts_with_numeric=consts_with_numeric, consts_undoc=consts_undoc,
    )

def scan_gd_file(path):
    with open(path, 'r', encoding='utf-8', errors='replace') as f:
        text = f.read()
    lines = text.split('\n')
    loc = sum(1 for l in lines if l.strip() != '')
    funcs_total = 0
    funcs_undoc = 0
    for idx, line in enumerate(lines):
        if FUNC_RE.match(line):
            funcs_total += 1
            if not preceded_by_any_comment(lines, idx, ('#',)):
                funcs_undoc += 1
    return dict(files=1, loc=loc, funcs_total=funcs_total, funcs_undoc=funcs_undoc)

def merge_rust(acc, r):
    for k in ('files','loc','items_total','items_undoc','tests_total','tests_unprotected','consts_with_numeric','consts_undoc'):
        acc[k] = acc.get(k, 0) + r[k]
    return acc

def merge_gd(acc, r):
    for k in ('files','loc','funcs_total','funcs_undoc'):
        acc[k] = acc.get(k, 0) + r[k]
    return acc

def main():
    repo = sys.argv[1]
    if len(sys.argv) > 2:
        # per-file mode: find_gaps.py <repo> <crate-or-dir> -> one line per file, worst first
        base = os.path.join(repo, 'cartalith-native', 'crates', sys.argv[2])
        if not os.path.isdir(base):
            base = os.path.join(repo, sys.argv[2])
        rows = []
        for f in list_rs_files(base):
            r = scan_rust_file(f)
            gaps = r['items_undoc'] + r['tests_unprotected'] + r['consts_undoc']
            rows.append((gaps, r['loc'], os.path.relpath(f, repo)))
        for g, l, p in sorted(rows, reverse=True):
            if g:
                print(g, l, p)
        return
    crates_root = os.path.join(repo, 'cartalith-native', 'crates')
    results = {}
    grand = {}
    for name in sorted(os.listdir(crates_root)):
        cdir = os.path.join(crates_root, name)
        if not os.path.isdir(cdir):
            continue
        acc = {}
        for f in list_rs_files(cdir):
            r = scan_rust_file(f)
            acc = merge_rust(acc, r)
        results[name] = acc
        grand = merge_rust(grand, acc)
    for name, acc in results.items():
        print(json.dumps({"crate": name, **acc}))
    print("TOTAL_RUST " + json.dumps(grand))

    shell_dir = os.path.join(repo, 'cartalith-native', 'godot-project', 'shell')
    gd_acc = {}
    for f in list_gd_files(shell_dir):
        r = scan_gd_file(f)
        gd_acc = merge_gd(gd_acc, r)
    print(json.dumps({"target": "godot-project/shell", **gd_acc}))

if __name__ == '__main__':
    main()

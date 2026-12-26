"""Builds C-4's measuring binary: C-10's wiring (its `wire.py`, with the sources put back in `finally`) with `c4.rs` in place of C-8's reader.
  wire.py test <exe out>    wire.py dll <dll out>   V_ARM=after turns C-4's switch on"""
import os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); C10 = HERE + '/../../refactor-r1.5-c10-2026-12-23/tools/'
RUN = 'C:/cw/c4_run/'
t = open(C10 + 'wire.py', encoding='utf-8').read()
def sub(a, b):
    global t; assert t.count(a) == 1, (t.count(a), a); t = t.replace(a, b)
h = open(C10 + 'c10.rs', encoding='utf-8').read()
h = re.sub(r'(?m)^(fn|const|type) ', r'pub(crate) \1 ', h)
open(RUN + 'c10.rs', 'w', encoding='utf-8', newline='\n').write(h)
sub("HERE = os.path.dirname(os.path.abspath(__file__)).replace('\\\\', '/')", f"HERE = {HERE!r}")
sub('#[path = "{HERE}/c10.rs"]', f'#[allow(dead_code)]\\n#[path = "{RUN}c10.rs"]')
sub('#[path = "{HERE}/../../refactor-r1.5-c8-2026-12-23/tools/compare.rs"]\\nmod c8_compare;', '#[path = "{HERE}/c4.rs"]\\nmod c4;')
if len(sys.argv) > 1 and sys.argv[1] == 'dll':
    sub("""p.geology_cover = std::env::var("V_COVER").is_ok();\\n    p.civ.rock_column = p.geology_cover || std::env::var("V_COLUMN").is_ok();\\n    p.rebound_lifts_beds = p.geology_cover;""", """p.relief_reads_rock = std::env::var("V_ARM").is_ok_and(|v| v == "after");""")
# The step's constants by environment, for the fit: K_WEAR, K_NEAR_KM, K_NEAR_CELLS.
sub("    else:\n        sub(PAR,", '''        LIB = W + 'cartalith-terrain/src/country.rs'
        for n in ('WEAR', 'NEAR_KM', 'NEAR_CELLS'):
            head, body = cur[LIB].split(f'const {n}: f64 = ', 1); body = re.sub(r'(?<![\\w`])' + n + r'(?![\\w`])', f'crate::geology::cover::knob("{n}", {n})', body); cur[LIB] = head + f'const {n}: f64 = ' + body
        cur[COV] = cur[COV].replace('\\nfn knob(', '\\npub fn knob(')
    else:\n        sub(PAR,''')
sub("files = [GOD, SUB, SUR, COV]", "files = [GOD, SUB, SUR, COV, W + 'cartalith-terrain/src/country.rs']")
exec(compile(t, 'wire.py', 'exec'))

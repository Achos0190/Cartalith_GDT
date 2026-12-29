"""T2-d, commit 7: the pins, the rename list and the test that reads the sources. argv: the numbers of LAYERING_PRINT are read from layer.txt."""
import os
import pathlib, re
R = pathlib.Path(os.environ['TREE'] + '/cartalith-native')
def ed(f, *pairs):
    p = R / f; raw = p.read_bytes().decode('utf-8'); crlf = '\r\n' in raw; t = raw.replace('\r\n', '\n')
    for a, b in pairs:
        n = t.count(a); assert n == 1, (f, n, a[:90]); t = t.replace(a, b)
    p.write_bytes((t.replace('\n', '\r\n') if crlf else t).encode('utf-8'))
ed('crates/cartalith-godot/src/rock_column_tests.rs',
   ("/// and the column by those two and the driver.", "/// and the column by those two and the pass."),
   ("/// whose functions need a running Godot, and `cartalith-civ`'s `pipeline.rs`, where `CivData` stands. MUTATIONS:", "/// whose functions need a running Godot, and `cartalith-civ`'s `pipeline.rs` and `mil_world.rs`, where `CivData`, the pass and the military reading stand. MUTATIONS:"),
   ('("lib.rs", [2, 1, 0]),            // the drawn map; Carve fjords, which asks how hard the coast is. The driver\n', '("lib.rs", [2, 0, 0]),            // the drawn map; Carve fjords, which asks how hard the coast is\n'),
   ('("pipeline.rs", [0, 1, 0]),       // `CivData::lithology`, in `cartalith-civ`\n', '("pipeline.rs", [0, 2, 0]),       // `CivData::lithology` and the pass, in `cartalith-civ`\n'),
   ("and the one file of cartalith-civ that holds `CivData` (T2-c).", "and the files of cartalith-civ that came from this one (T2-c, T2-d)."),
   ('    let civ_data = here.join("../cartalith-civ/src/pipeline.rs");\n', '    let civ = ["pipeline.rs", "pipeline/mil_world.rs"].map(|f| here.join("../cartalith-civ/src").join(f));\n'),
   (".chain([civ_data])", ".chain(civ)"))
now = dict(re.findall(r'\("([\w/.]+)", (\d+)\)', pathlib.Path(os.environ['LISTS'] + '/layer.txt').read_text(encoding='utf-8')))
L = 'crates/cartalith-engine/tests/layering.rs'
def pin(f, old, why, ind='    '):
    new = int(now[f]); d = new - old; assert d, f
    return (f'{ind}("{f}", {old}),\n', f'{ind}// {old} {"-" if d < 0 else "+"} {abs(d)}: R2 T2-d, {why}\n{ind}("{f}", {new}),\n')
ed(L,
   pin('civ_military_bridge.rs', 706, '`MilWorld`, `CivView`, the garrison and institution rules and their tests to `cartalith_civ::pipeline::mil_world`.'),
   ("    // Test-only: C-12's wiring through `compute_civilisation`, private to `lib.rs` (Ruling LC item 62).\n    (\"crater_keep_out_tests.rs\", 114),\n", ''),
   pin('junction_timeline_tests.rs', 183, 'the test of the switch alone, to `cartalith_civ::pipeline`.'),
   ("The pass goes to civ at T2-d; the wrapper stays (D-7).", "The pass went to civ at T2-d; the wrapper stays (D-7)."),
   pin('lib.rs', 7242, 'the civilisation pass, its helpers, `CivData`\'s Godot-free operations and their tests to `cartalith_civ::pipeline`.'),
   pin('regen_keep_tests.rs', 178, 'the test through `civ_merge`, to `cartalith_civ::regen_keep`.'),
   pin('seam_wiring_civ_tests.rs', 102, 'the village track and the ocean distance, with the pass, to `cartalith_civ::pipeline`.'),
   ("could not hold (it drives `compute_civilisation`, still this crate's).", "could not hold."),
   pin('zero_factions_tests.rs', 370, 'its own imports, which the military bridge handed it before.'),
   ("`compute_civilisation`, which only this crate sees; it moves with it (T5).", "`compute_civilisation`, the shell's wrapper; it moves with it (T5)."))
ed('crates/cartalith-civ/src/pipeline/fixtures.rs', ('pub fn civ_on(', 'pub(crate) fn civ_on('))
def lst(name): return [l.strip() for l in open(os.environ['LISTS'] + '/' + name, encoding='utf-8')]
left, came = lst('left.txt'), lst('came.txt'); new = {n.split('::')[-1]: n for n in came}; assert len(new) == len(came) == len(left) == 36
rows = [f'test {a} => {new[a.split("::")[-1]]}' for a in left if a != new[a.split('::')[-1]]]
assert len(rows) == 35
ed('docs/evidence/refactor-rr-2026-12-28/records/names.list',
   ('testprogram cartalith_godot => cartalith_civ 76\n', 'testprogram cartalith_godot => cartalith_civ 112\n# T2-d (refactor-r2-t2d-2026-12-29): the tests of the civilisation pass, of its helpers and of the military reading went to cartalith-civ with\n# what they test (36, counted in the line above).\n' + '\n'.join(rows) + '\n'))

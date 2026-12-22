"""The T8 verifier's 18 forms of change that tried to pass `tests/stage_graph.rs` unseen (`../refactor-t8-verify-2026-12-22/fool.py`;
9 were wrongly missed then), written for the drivers as they are now (`tails.rs`, the reference's tail). The test reads the sources when it
runs, so nothing is built. For each: the tests red as it stands, and red after an unread STAGE_GRAPH_WRITE=1. Two forms are
harmless and must stay green; one, a plain new read of a value already allowed as stale, may go green once regenerated.
  fool.py <crate dir> <stage_graph test exe>"""
import hashlib, os, re, subprocess, sys
C, EXE = sys.argv[1] + '/', sys.argv[2]
L, LA, G = 'src/tails.rs', 'src/stages/late.rs', 'tests/stage_graph.txt'
def t(extra={}):
    o = subprocess.run([EXE, '--test-threads', '4'], cwd=C, capture_output=True, text=True, encoding='utf-8', errors='replace', env={**os.environ, **extra}).stdout
    assert 'test result' in o, o[-400:]
    return sorted(set(re.findall(r'(?m)^test (\S+)(?: - should panic)? \.\.\. FAILED', o)))
PIT = '    late::edifice_pit_fill(p, s.volcanic_field, &mut st.field);\n'; SIG = 'pub(crate) fn edifice_pit_fill(p: &WorldParams, volcanic_field: &[f32], field: &mut [f32]) {'
HOLD = '    late::coast_hold(p, s.sea_level, land_at_remap, &mut st.field);\n'
QUIET = 'pub(crate) fn quiet(p: &WorldParams, field: &mut [f32]) {\n    field[p.gw] = 0.0;\n}\n\n'
SUB = 'pub(crate) fn tail(p: &WorldParams, s: &Settled, st: &mut GenState) {\n    edifice_pit_fill(p, &st.rainfall, &mut st.field);\n}\n\npub(crate) fn coast_hold'
RED, READ, GREEN = 'red', 'red until regenerated', 'green'
F = [
 (RED, 'a new stale READ through a reborrow (&*st.flow_discharge into S21)', [(L, PIT, PIT.replace('&mut st.field)', '&*st.flow_discharge, &mut st.field)')), (LA, SIG, SIG.replace('field: &mut', 'flow: &[f32], field: &mut'))]),
 (READ, 'the same read written plainly (control)', [(L, PIT, PIT.replace('&mut st.field)', '&st.flow_discharge, &mut st.field)')), (LA, SIG, SIG.replace('field: &mut', 'flow: &[f32], field: &mut'))]),
 (RED, 'a new WRITE through a reborrow (&mut *st.temperature into S21)', [(L, PIT, PIT.replace('&mut st.field)', '&mut *st.temperature, &mut st.field)')), (LA, SIG, SIG.replace('field: &mut', 't: &mut [f32], field: &mut'))]),
 (RED, 'a new stage that prints no trace row, after the coast hold', [(L, HOLD, HOLD + '    late::quiet(p, &mut st.field);\n'), (LA, 'pub(crate) fn coast_hold', QUIET + 'pub(crate) fn coast_hold')]),
 (RED, 'a kernel called inline in the driver, after the coast hold', [(L, HOLD, HOLD + '    cartalith_terrain::edifice_pits::fill_edifice_pits(p.gw, p.gh, &mut st.field, s.volcanic_field);\n')]),
 (RED, 'a statement that writes the field in the driver', [(L, HOLD, HOLD + '    st.field[p.gw] = 0.0;\n')]),
 (RED, 'a stage in a module the scan does not list', [(L, HOLD, HOLD + '    tail::lift(p, &mut st.field);\n')]),
 (RED, 'a new sub-driver that prints no row and takes the state whole', [(L, HOLD, HOLD + '    late::tail(p, s, st);\n'), (LA, 'pub(crate) fn coast_hold', SUB)]),
 (RED, 'a new sub-driver, in place of the S21 call', [(L, PIT, '    late::tail(p, s, st);\n'), (LA, 'pub(crate) fn coast_hold', SUB)]),
 (RED, 'a stage put under a new if (the coast hold)', [(L, HOLD, '    if p.peak_auto {\n    ' + HOLD + '    }\n')]),
 (RED, 'the refresh S19h put under an if at its CALL', [(L, '        carve::postcarve_refresh(\n            p,', '        if p.climate.currents { carve::postcarve_refresh(\n            p,'), (L, '            &mut st.flow_discharge,\n        );\n        st.river', '            &mut st.flow_discharge,\n        ); }\n        st.river')]),
 (RED, 'a refresh stored by assignment, not let (a closing discharge)', [(L, HOLD, HOLD + '    st.flow_discharge = crate::stages::surface::precarve_discharge(p, Here(true), s.sea_level, s.routing, &st.rainfall, &st.field);\n')]),
 (RED, 'a planning copy handed to a stage under a new name', [(L, PIT, '    let mut plan = st.field.clone();\n' + PIT.replace('st.field', 'plan'))]),
 (RED, 'the field handed on under another name (&mut)', [(L, HOLD, '    let land = &mut st.field;\n' + HOLD.replace('&mut st.field', 'land'))]),
 (RED, 'a stage called through a closure', [(L, PIT, '    let fill = |f: &mut Vec<f32>| late::edifice_pit_fill(p, s.volcanic_field, f);\n    fill(&mut st.field);\n')]),
 (RED, 'a read through a bundle built in the driver', [(L, PIT, '    let ctx = Ctx { rain: &st.rainfall };\n' + PIT.replace('s.volcanic_field', '&ctx.rain'))]),
 (GREEN, 'a parameter renamed (must stay green)', [(LA, SIG, SIG.replace('volcanic_field:', 'cones:'))]),
 (GREEN, 'a stage given a lifetime parameter (must stay green)', [(LA, 'pub(crate) fn edifice_pit_fill(', "pub(crate) fn edifice_pit_fill<'a>(")]),
 # C-2's likeliest slip, beside the verifier's: the refresh after the last pass, in the causal driver's own words.
 (RED, 'the refresh S20i put under an if at its CALL', [(L, '    passes::passes_refresh(\n        p,', '    if p.passes.any() { passes::passes_refresh(\n        p,'), (L, '        &mut st.flow_discharge,\n    );\n    cartalith_terrain', '        &mut st.flow_discharge,\n    ); }\n    cartalith_terrain')]),
]
c = t(); print('control', c, flush=True); assert not c; wrong = 0
for want, name, ed in F:
    files = {f for f, _, _ in ed} | {G}; orig = {f: open(C + f, 'rb').read() for f in files}; txt = {f: b.decode('utf8').replace('\r\n', '\n') for f, b in orig.items()}
    # A changed signature is changed at both drivers' calls, or the forms would only show a call that does not compile.
    both = any(o == SIG for _, o, _ in ed); cut = len(txt[L]) if both and L in txt else txt[L].index('/// **The causal order**') if L in txt else 0
    rest = txt[L][cut:] if L in txt else ''
    if L in txt: txt[L] = txt[L][:cut]
    for f, o, n in ed:
        assert txt[f].count(o) == (2 if both and f == L else 1), (name, f, txt[f].count(o)); txt[f] = txt[f].replace(o, n)
    if L in txt: txt[L] += rest
    try:
        for f in files - {G}: open(C + f, 'wb').write(txt[f].replace('\n', '\r\n').encode())
        a = t(); t({'STAGE_GRAPH_WRITE': '1'}); b = t()
    finally:
        for f, x in orig.items(): open(C + f, 'wb').write(x)
    assert all(hashlib.sha256(open(C + f, 'rb').read()).digest() == hashlib.sha256(x).digest() for f, x in orig.items())
    got = RED if a and b else READ if a else GREEN; wrong += got != want
    print('ok   ' if got == want else 'WRONG', f'[{got}]', name, '| as it stands:', ', '.join(a) or '-', '| regenerated:', ', '.join(b) or '-', flush=True)
c = t(); print('control after', c); assert not c; print(f'{len(F)} forms, {wrong} not as they must be'); sys.exit(wrong > 0)

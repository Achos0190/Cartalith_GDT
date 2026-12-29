"""T2-d's mutants: one changed line at a time in the moved code, the tests that should see it, the file restored in `finally`.
argv: names, or none for all. A test program that does not build is `NO BUILD`, never `RED`; one that ran nothing is an error."""
import subprocess, pathlib, sys, os, re
R = pathlib.Path('C:/cw/fx08c/cartalith-native'); os.chdir(R)
env = dict(os.environ, CARGO_TARGET_DIR='C:/cw/fx08c-target', CARGO_BUILD_JOBS='2', RAYON_NUM_THREADS='5')
P, W = 'crates/cartalith-civ/src/pipeline.rs', 'crates/cartalith-civ/src/pipeline/mil_world.rs'
CIV = ['cargo', 'test', '-p', 'cartalith-civ', '--lib', '--', 'pipeline', 'regen_keep']
GOD = ['cargo', 'test', '-p', 'cartalith-godot', '--lib']
M = [
 ('merge-routes-keeps-the-old-lanes', P, '            old.sea_routes = fresh.sea_routes;\n', ''),
 ('merge-downstream-drops-the-place-edits', P, '            fresh.place_extras = old.place_extras;\n', ''),
 ('merge-replace-forgets-the-parked-places', P, '            fresh.places.parked = old.places.parked;\n', ''),
 ('reprovince-always-cuts-anew', P, '    let (provinces, province_list) = if civ.provinces_follow_terrain {\n', '    let (provinces, province_list) = if false {\n'),
 ('pass-rock-by-the-live-switch', P, 'keep.as_ref().map_or(opts.rock_column, |k| k.rock_column)', 'opts.rock_column'),
 ('pass-a-step-is-not-named', P, '    mark("civ: consolidate ways");\n', ''),
 ('pass-crater-bar-not-read', P, '    let site_class: &[u8] = barred.as_deref().unwrap_or(&wb.classification);', '    let site_class: &[u8] = &wb.classification;'),
 ('river-network-switch-turned', P, 'Some((polys, order)) if map_rivers =>', 'Some((polys, order)) if !map_rivers =>'),
 ('ocean-and-wind-swapped', P, '    (ocean_field, wind_field)\n', '    (wind_field, ocean_field)\n'),
 ('controlling-faction-on-the-sea', P, 'if live_water == Some(1) {', 'if live_water == Some(2) {'),
 ('landmark-pairs-swapped', P, '("copper", rp.copper.as_slice()),\n        ("tin", rp.tin.as_slice()),', '("copper", rp.tin.as_slice()),\n        ("tin", rp.copper.as_slice()),'),
 ('economy-without-the-density', P, '            density: dens,\n            resources: Some(&resources),', '            density: None,\n            resources: Some(&resources),'),
 ('garrison-seat-not-read', W, '    faction > 0 && seat\n', '    let _ = seat;\n    faction > 0\n'),
 ('garrison-without-the-dial', W, '        exposure_scale: params.garrison_exposure_scale,\n', '        exposure_scale: crate::garrison::EXPOSURE_SCALE,\n'),
 ('manpower-levy-switch-not-read', W, '&inputs, self.improved_agrarian_levy)', '&inputs, false)'),
 ('a-second-reader-of-the-rock', W, '    faction > 0 && seat\n', '    if false { crate::build_lithology(&[], &[], &[], &[], &[], &[], 0.0); }\n    faction > 0 && seat\n'),
]
only = sys.argv[1:]
def run(c):
    r = subprocess.run(c, env=env, capture_output=True, text=True, encoding='utf-8', errors='replace'); o = r.stdout + r.stderr
    if 'could not compile' in o: return 'NO BUILD', re.search(r'^error.*', o, re.M)[0]
    n = [int(x) for x in re.findall(r'^test result: .*? (\d+) passed', o, re.M)]
    if not n or n[0] < 50: return 'ERROR', o[-300:]
    bad = sorted(set(re.findall(r'^test (\S+) \.\.\. FAILED', o, re.M)))
    return ('RED', f'{" ".join(c[2:4])}: {len(bad)}: ' + ', '.join(bad[:5])) if r.returncode else ('SURVIVED', f'{n[0]} passed')
if not only or 'control' in only:
    for c in (CIV, GOD): print('control', c[3], *run(c), sep='\t', flush=True)
for name, f, a, b in M:
    if only and name not in only: continue
    f = R / f; raw = f.read_bytes(); t = raw.decode('utf-8').replace('\r\n', '\n'); assert t.count(a) == 1, (name, t.count(a))
    try:
        f.write_bytes(t.replace(a, b).replace('\n', '\r\n').encode('utf-8')); out = run(CIV)
        if out[0] == 'SURVIVED': out = run(GOD)
        print(name, *out, sep='\t', flush=True)
    finally: f.write_bytes(raw)

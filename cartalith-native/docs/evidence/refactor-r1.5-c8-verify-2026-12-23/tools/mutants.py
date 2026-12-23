"""My mutants for the C-8 check. Each group of literals (every one must occur once) is applied together, tested, and written back in `finally`.
mutants.py <workspace> [group names]"""
import subprocess, sys
W = sys.argv[1] + '/crates/'; E, C, G, T = 'cartalith-engine/src/', 'cartalith-civ/src/', 'cartalith-godot/src/', 'cartalith-terrain/src/'
ENG = ['-p', 'cartalith-engine', '--lib', '--', 'rebound']
GOD = ['-p', 'cartalith-godot', '--lib', '--']
RC = GOD + ['rock_column_tests', 'the_panel_and_the_layers', 'wildlife_fingerprint', 'a_forced_lake_is_water']
M = {
 'beds lifted twice': ([(E + 'lib.rs', 'cartalith_erosion::lift_column(column, &before, field);\n            }\n            None => isostatic', 'cartalith_erosion::lift_column(column, &before, field);\n                cartalith_erosion::lift_column(column, &before, field);\n            }\n            None => isostatic')], ENG),
 'beds follow the cut as well': ([(E + 'lib.rs', 'cartalith_erosion::lift_column(column, &before, field);\n            }\n            None => isostatic', 'cartalith_erosion::lift_column(column, pre, field);\n            }\n            None => isostatic')], ENG),
 'tuff as sandstone': ([(T + 'geology.rs', 'mi: mi(13.0, 5.0, true),\n        formation: Formation::Volcanic,\n        legacy_class: 2,', 'mi: mi(13.0, 5.0, true),\n        formation: Formation::Volcanic,\n        legacy_class: 4,')], ['-p', 'cartalith-civ', '--lib', '--', 'column_lithology_is']),
 'landmarks, factions, mining town, regional population and atlas on the label through the chooser itself': ([
    (G + 'lib.rs', '    let lithology = civ.lithology(ws, sea_level, peak_m);', '    let lithology = cartalith_civ::civ_lithology(ws, sea_level, peak_m, false);'),
    (G + 'lib.rs', '&civ.lithology(ws, sea, peak_m),', '&cartalith_civ::civ_lithology(ws, sea, peak_m, false),'),
    (G + 'urban_bridge.rs', 'civ.lithology(ws, self.sea_level, self.world_peak_m())', 'cartalith_civ::civ_lithology(ws, self.sea_level, self.world_peak_m(), self.params.civ.rock_column)'),
    (G + 'ops_bridge.rs', 'civ.lithology(ws, sea, self.world_peak_m())', 'cartalith_civ::civ_lithology(ws, sea, self.world_peak_m(), self.params.civ.rock_column)'),
    (G + 'civ_military_bridge.rs', 'civ.lithology(ws, sea, self.peak_m)', 'cartalith_civ::civ_lithology(ws, sea, self.peak_m, false)'),
    (G + 'export_raster.rs', 'cartalith_civ::civ_lithology(ws, sea, p.peak_m, rock_column)', 'cartalith_civ::civ_lithology(ws, sea, p.peak_m, rock_column && false)')], GOD),
 'the app ships it on': ([(G + 'params.rs', '    p.geology_carve = true;\n', '    p.geology_carve = true;\n    p.civ.rock_column = true;\n    p.rebound_lifts_beds = true;\n')], GOD),
 'NOT A MUTANT, the repair: a kept layer keeps its rock whatever the switch': ([(G + 'lib.rs', 'opts.rock_column && ws.geology.column().is_some() && keep.as_ref().is_none_or(|k| k.rock_column);', 'keep.as_ref().map_or(opts.rock_column, |k| k.rock_column) && ws.geology.column().is_some();')], RC),
}
for name, (edits, args) in M.items():
    if sys.argv[2:] and name not in sys.argv[2:]: continue
    keep = {f: open(W + f, 'rb').read() for f, _, _ in edits}
    try:
        for f, a, b in edits:
            raw = open(W + f, 'rb').read(); crlf = b'\r\n' in raw; t = raw.decode().replace('\r\n', '\n'); assert t.count(a) == 1, (f, a, t.count(a)); t = t.replace(a, b)
            open(W + f, 'wb').write((t.replace('\n', '\r\n') if crlf else t).encode())
        r = subprocess.run(['cargo', 'test', '-q', '-j', '3', *args, '--test-threads', '4'] if '--' in args and args[-1] != '--' else ['cargo', 'test', '-q', '-j', '3', *args, '--test-threads', '4'], cwd=sys.argv[1], capture_output=True, text=True, encoding='utf-8', errors='replace')
        red = sorted({l.split(' ')[1].split('::')[-1] for l in r.stdout.splitlines() if l.startswith('---- ')})
        res = [l for l in r.stdout.splitlines() if l.startswith('test result')]
        print('DOES NOT COMPILE' if 'could not compile' in r.stderr else 'killed' if r.returncode else 'GREEN', '|', name, '|', ', '.join(red), res, flush=True)
    finally:
        for f, b in keep.items(): open(W + f, 'wb').write(b)

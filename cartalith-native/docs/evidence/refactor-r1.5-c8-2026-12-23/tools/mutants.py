"""C-8's mutants: each a literal that must occur once, built and tested alone, the file written back in `finally`. A mutant is killed when its tests
fail; one that does not compile is reported as such.  mutants.py <workspace> [names]"""
import os, subprocess, sys
W = sys.argv[1] + '/crates/'; ENG, CIV, GOD = 'cartalith-engine/src/', 'cartalith-civ/src/', 'cartalith-godot/src/'
E = ['-p', 'cartalith-engine', '--lib', '--', 'a_rebound_lifts', 'rebound_lifts_beds']
C = ['-p', 'cartalith-civ', '--lib', '--', 'column_lithology_is']
G = ['-p', 'cartalith-godot', '--lib', '--', 'rock_column_tests', 'the_panel_and_the_layers', 'wildlife_fingerprint']
LABEL = 'cartalith_civ::build_lithology(&ws.field, &ws.age_field, &ws.volcanic_field, &ws.crust_field, &ws.resistance_field, &ws.rainfall, %s)'
M = {
 'rebound asks only for the processes': (ENG + 'lib.rs', 'filter(|_| self.lift_beds)', 'filter(|_| self.on)', E),
 'the switch does not reach the gate': (ENG + 'stages/surface.rs', 'lift_beds: rock_on || p.rebound_lifts_beds', 'lift_beds: rock_on', E),
 'the cap, cut through or not': (CIV + 'lib.rs', 'column.exposed(i, z, r_expose).unwrap_or_else', 'column.top(i).unwrap_or_else', C),
 'any sediment hides the rock': (CIV + 'lib.rs', 'let r_expose = m_to_norm(R_EXPOSE_M, sea, peak_m) as f32;', 'let r_expose = 0.0 * m_to_norm(R_EXPOSE_M, sea, peak_m) as f32;', C),
 'the column is never chosen': (CIV + 'lib.rs', 'ws.geology.column().filter(|_| on_column)', 'ws.geology.column().filter(|_| on_column && sea > 9.0)', G),
 'the column is always chosen': (CIV + 'lib.rs', 'ws.geology.column().filter(|_| on_column)', 'ws.geology.column().filter(|_| on_column || sea < 9.0)', G),
 'the switch is not read': (GOD + 'lib.rs', 'keep.as_ref().map_or(opts.rock_column, ', 'keep.as_ref().map_or(true, ', G),
 'a kept layer follows the switch': (GOD + 'lib.rs', 'keep.as_ref().map_or(opts.rock_column, |k| k.rock_column)', 'opts.rock_column', G),
 'the switch off takes a kept layer off the column': (GOD + 'lib.rs', 'keep.as_ref().map_or(opts.rock_column, |k| k.rock_column)', 'opts.rock_column && keep.as_ref().is_none_or(|k| k.rock_column)', G),
 'a world without a column says it has one': (GOD + 'lib.rs', '|k| k.rock_column) && ws.geology.column().is_some();', '|k| k.rock_column);', G),
 'the landmarks read the label through the chooser': (GOD + 'lib.rs', 'let lithology = civ.lithology(ws, sea_level, peak_m);', 'let lithology = cartalith_civ::civ_lithology(ws, sea_level, peak_m, false);', G),
 'the data export reads the label through the chooser': (GOD + 'export_raster.rs', 'cartalith_civ::civ_lithology(ws, sea, p.peak_m, rock_column)', 'cartalith_civ::civ_lithology(ws, sea, p.peak_m, false)', G),
 'the driver keeps the label': (GOD + 'lib.rs', 'let lithology = cartalith_civ::civ_lithology(ws, sea_level, peak_m, rock_column);', 'let lithology = cartalith_civ::civ_lithology(ws, sea_level, peak_m, false);', G),
 'the record is not written': (GOD + 'project_bridge.rs', '        rock_column: civ.rock_column,\n    };\n    insert_doc', '        rock_column: false,\n    };\n    insert_doc', G),
 'the record is not read': (GOD + 'project_bridge.rs', 'rock_column: settlements_doc.rock_column,', 'rock_column: false,', G),
 'the trade reads the label': (GOD + 'civ_trade_bridge.rs', '        let sea_level = self.sea_level;\n        let lithology = civ.lithology(ws, sea_level, self.world_peak_m());', '        let sea_level = self.sea_level;\n        let lithology = ' + LABEL % 'sea_level' + ';', G),
 'the army reads the label': (GOD + 'civ_military_bridge.rs', 'civ.lithology(ws, sea, self.peak_m)', LABEL % 'sea', G),
 'Recompute hands on the switch': (GOD + 'lib.rs', 'rock_column: civ.rock_column,', 'rock_column: self.params.civ.rock_column,', G),
 'the layers read the label': (GOD + 'sample_bridge.rs', 'Ok(col) if f.civ_rock_column => cartalith_civ::column_lithology', 'Ok(col) if f.civ_rock_column && f.gw == 0 => cartalith_civ::column_lithology', G),
 'the panel reads the label': (GOD + 'sample_bridge.rs', 'if let (true, Ok(col)) = (f.civ_rock_column, f.geology)', 'if let (true, Ok(col)) = (f.civ_rock_column && f.gw == 0, f.geology)', G),
 'the wildlife cache misses the rock': (GOD + 'sample_bridge.rs', 'if let (true, Ok(c)) = (f.civ_rock_column, f.geology) {', 'if let (true, Ok(c)) = (f.civ_rock_column && f.gw == 0, f.geology) {', G),
}
def run(args):
    r = subprocess.run(['cargo', 'test', '-q', '-j', '3', *args, '--test-threads', '3'], cwd=sys.argv[1], capture_output=True, text=True, encoding='utf-8', errors='replace')
    failed = sorted({l.split(' ')[1].split('::')[-1] for l in r.stdout.splitlines() if l.startswith('---- ')})
    return r.returncode, failed, 'could not compile' in r.stderr, [l for l in r.stdout.splitlines() if l.startswith('test result')]
only = sys.argv[2:]
for args in ([] if only else [E, C, G]):
    code, failed, broken, res = run(args); print('control', args[1], 'GREEN' if code == 0 else f'RED {failed} {broken}', res, flush=True)
for name, (f, a, b, args) in M.items():
    if only and name not in only: continue
    orig = open(W + f, 'rb').read(); t = orig.decode().replace('\r\n', '\n'); assert t.count(a) == 1, (name, t.count(a))
    try:
        open(W + f, 'wb').write(t.replace(a, b).replace('\n', '\r\n').encode())
        code, failed, broken, _ = run(args)
        print(f"{'DOES NOT COMPILE' if broken else 'killed' if code else 'SURVIVED'}: {name}: {', '.join(failed)}", flush=True)
    finally:
        open(W + f, 'wb').write(orig)

"""Mutation runner for Ruling JN (exact literal replace, occurs-exactly-once, BUILD_ERROR apart from SURVIVED,
restore in a finally, hash check after). Usage: python mutate.py <group> ; groups below."""
import hashlib, os, subprocess, sys

ROOT = 'C:/cw/jn-wt/cartalith-native'
ENV = dict(os.environ, APPDATA='C:/cw/jn-scratch/appdata', LOCALAPPDATA='C:/cw/jn-scratch/local',
           CARTALITH_CONFIG_PATH='C:/cw/jn-scratch/cfg.cfg', CARGO_TARGET_DIR=sys.argv[2] if len(sys.argv) > 2 else 'C:/cw/jn-target')

CIV = ['cargo', 'test', '-j', '4', '-p', 'cartalith-civ', '--lib', 'lake_balance']
GEN = ['cargo', 'test', '-j', '4', '-p', 'cartalith-godot', '--test', 'lake_balance_generation']
PAR = ['cargo', 'test', '-j', '4', '-p', 'cartalith-godot', '--test', 'params_mapping', '--test', 'param_catalogue']
LOD = ['cargo', 'test', '-j', '4', '-p', 'cartalith-godot', '--lib', 'lod_bridge::tests::the_appearance_fingerprint']

LB = 'crates/cartalith-civ/src/lake_balance.rs'
MUTANTS = {
    'civ': [
        ('M1 fill branch never taken', LB, 'let balanced: Vec<usize> = if inflow_fill {', 'let balanced: Vec<usize> = if false && inflow_fill {', CIV),
        ('M2 switch ignored (fill always)', LB, 'let balanced: Vec<usize> = if inflow_fill {', 'let balanced: Vec<usize> = if true {', CIV),
        ('M6 share outside its window', LB, 'pub const RUNOFF_SHARE_FILL: f64 = 0.45;', 'pub const RUNOFF_SHARE_FILL: f64 = 0.40;', CIV),
        ('M3 drawn level without + LAKE_DEPTH', LB, 'let drawn = if inflow_fill { inflow_fill_level(q.level) } else { q.level };', 'let drawn = q.level;', CIV),
        ('M4 no next_down', LB, '{ d.next_down() } else { d }', '{ d } else { d }', CIV),
        ('M5 hold every paid cell', LB, '.filter(|&i| fill[i].min(drawn) as f64 - LAKE_DEPTH > field[i] as f64)', '.filter(|&i| fill[i].min(drawn) as f64 - LAKE_DEPTH > field[i] as f64 || true)', CIV),
    ],
    'gen': [
        ('M7 shares swapped', 'crates/cartalith-godot/src/render.rs', 'let share = if b.inflow_fill { cartalith_civ::lake_balance::RUNOFF_SHARE_FILL } else { cartalith_civ::lake_balance::RUNOFF_SHARE };', 'let share = if b.inflow_fill { cartalith_civ::lake_balance::RUNOFF_SHARE } else { cartalith_civ::lake_balance::RUNOFF_SHARE_FILL };', GEN),
        ('M8 when() drops the rule', 'crates/cartalith-godot/src/render.rs', 'LakeBalanceInputs { flow, temperature, inflow_fill }', 'LakeBalanceInputs { flow, temperature, inflow_fill: inflow_fill && false }', GEN),
        ('M9 funnel ignores the rule', 'crates/cartalith-godot/src/render.rs', 'gw, gh, sea, world, share, b.inflow_fill);', 'gw, gh, sea, world, share, false);', GEN),
    ],
    'par': [
        ('M10 app default off', 'crates/cartalith-godot/src/params.rs', '    p.lake_inflow_fill = true;\n', '    p.lake_inflow_fill = false;\n', PAR),
        ('M11 not withheld from the assistant', 'crates/cartalith-godot/src/param_catalogue.rs', '    "volc.cinder_floor_cull",\n    "lake_inflow_fill",\n];', '    "volc.cinder_floor_cull",\n];', PAR),
    ],
    'lod': [
        ('M12 fingerprint block dropped', 'crates/cartalith-godot/src/lod_bridge.rs', '    if a.lake_inflow_fill {\n        h ^= 0xB2;', '    if a.lake_inflow_fill && false {\n        h ^= 0xB2;', LOD),
    ],
}


def sha(p):
    return hashlib.sha256(open(p, 'rb').read()).hexdigest()


def main():
    group = sys.argv[1]
    for name, rel, old, new, cmd in MUTANTS[group]:
        path = os.path.join(ROOT, rel)
        raw = open(path, 'rb').read()
        text = raw.decode('utf-8')
        crlf = '\r\n' in text
        norm = text.replace('\r\n', '\n')
        assert norm.count(old) == 1, f'{name}: old text occurs {norm.count(old)} times'
        before = sha(path)
        try:
            mut = norm.replace(old, new)
            if crlf:
                mut = mut.replace('\n', '\r\n')
            open(path, 'wb').write(mut.encode('utf-8'))
            r = subprocess.run(cmd, cwd=ROOT, env=ENV, capture_output=True, text=True, encoding='utf-8', errors='replace')
            out = r.stdout + r.stderr
            if 'error[' in out or 'could not compile' in out:
                verdict = 'BUILD_ERROR'
            elif r.returncode != 0 and ('FAILED' in out or 'panicked' in out):
                verdict = 'KILLED'
            elif r.returncode == 0:
                verdict = 'SURVIVED'
            else:
                verdict = f'OTHER rc={r.returncode}'
            failed = [l for l in out.splitlines() if l.startswith('test ') and l.endswith('FAILED')]
            print(f'{verdict}: {name} | {failed[:4]}', flush=True)
        finally:
            open(path, 'wb').write(raw)
        assert sha(path) == before, f'{name}: restore failed'
    print('restored, hashes match')


main()

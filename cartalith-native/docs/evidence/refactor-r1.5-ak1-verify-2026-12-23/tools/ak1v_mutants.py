"""The verifier's AK-1 mutants (2026-12-23). usage: ak1v_mutants.py <name>...  -- applies one exact single-line mutation to
cartalith-godot/src/lib.rs, runs `probe_ak1v.sh` (build + the app probe `_ak1v_probe.gd`), restores the file in `finally`."""
import subprocess, sys, shutil
P = 'C:/cw/exitc/cartalith-native/crates/cartalith-godot/src/lib.rs'
SH = 'C:/Program Files/Git/usr/bin/bash.exe'
PROBE = 'C:/cw/exitc/cartalith-native/docs/evidence/refactor-r1.5-ak1-verify-2026-12-23/tools/probe_ak1v.sh'
M = {
 'a_cache_ignores_epoch': ('let at = (self.world_epoch, height);', 'let at = (0u64, height);'),
 'b_digest_of_first_half': ('let d = bake_bridge::field_digest(field);', 'let d = bake_bridge::field_digest(&field[..field.len() / 2]);'),
 'c_digest_of_second_half': ('let d = bake_bridge::field_digest(field);', 'let d = bake_bridge::field_digest(&field[field.len() / 2..]);'),
 'd_version_of_one_tile': ('(0..self.stages.tile_count()).fold(0u64, |a, t| a.wrapping_add(self.stages.version(PipelineStage::Height.id(), t)));', '(0..1usize).fold(0u64, |a, t| a.wrapping_add(self.stages.version(PipelineStage::Height.id(), t)));'),
}
for name in sys.argv[1:]:
    a, b = M[name]
    orig = open(P, newline='', encoding='utf-8').read()
    assert orig.count(a) == 1, (name, orig.count(a))
    shutil.copy(P, 'C:/cw/ak1v_mut_backup_lib.rs')
    try:
        open(P, 'w', newline='', encoding='utf-8').write(orig.replace(a, b))
        r = subprocess.run([SH, PROBE, 'mut_' + name], capture_output=True, text=True)
        out = r.stdout.splitlines()
        print(name, [l.strip() for l in out if 'FAIL' in l or 'DONE' in l or 'ERROR' in l] or out[-5:], flush=True)
    finally:
        open(P, 'w', newline='', encoding='utf-8').write(orig)
        print('restored', open(P, newline='', encoding='utf-8').read() == orig, flush=True)

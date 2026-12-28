"""Measuring library: adds the look key `emb_off` (bits: 1 macro band flat, 2 middle band flat, 4 micro grain off, 8 sub-cell tone off,
16 the light reads the grid's own height instead of the tile's added fine relief, 32 no valley shading) and `wl_field` (raw grids), builds, and writes the sources back.
measure_patch.py <workspace> <dll out>    CARGO_TARGET_DIR must be set."""
import os, shutil, subprocess, sys
W, out = sys.argv[1], sys.argv[2]
R = W + '/crates/cartalith-godot/src/render.rs'; L = W + '/crates/cartalith-godot/src/lib.rs'
raw = {f: open(f, 'rb').read() for f in (R, L)}
def sub(s, a, b, n=1):
    a, b = (x.replace('\n', '\r\n').encode() for x in (a, b)); assert s.count(a) == n, (s.count(a), a); return s.replace(a, b)
r = raw[R]
r = sub(r, '    #[serde(skip_serializing_if = "is_zero_f64")]\n    pub tile_meso_match: f64,\n', '    #[serde(skip_serializing_if = "is_zero_f64")]\n    pub tile_meso_match: f64,\n    #[serde(skip_serializing_if = "is_zero_f64")]\n    pub emb_off: f64,\n')
r = sub(r, '            tile_meso_match: 0.0,\n', '            tile_meso_match: 0.0,\n            emb_off: 0.0,\n', 2)
r = sub(r, '    "tile_meso_match"       =>', '    "emb_off" => emb_off, 0.0, 255.0, "m";\n    "tile_meso_match"       =>')
r = sub(r, '    let sh_micro = clamp01(sh + (n_micro - 0.5) * 0.20);\n', '''    let eo = appearance.emb_off as u32;
    let fl = appearance.sun_alt_deg.to_radians().sin();
    let sh = if eo & 1 != 0 { if appearance.npr.multi_sun { multi_sun_from_normal(appearance, 0.0, 0.0, 1.0) } else { fl } } else { sh };
    let sh_m = if eo & 2 != 0 { fl } else { sh_m };
    let n_micro = if eo & 4 != 0 { 0.5 } else { n_micro };
    let sh_micro = clamp01(sh + (n_micro - 0.5) * 0.20);
''')
r = sub(r, 'let micro_tone = if km_tile {', 'let micro_tone = if km_tile && a.emb_off as u32 & 8 == 0 {')
r = sub(r, '    let tile: &[f32] = styled.as_deref().unwrap_or(tile);\n', '''    let tile: &[f32] = styled.as_deref().unwrap_or(tile);
    let coarse_t: Vec<f32> = if a.emb_off as u32 & 16 != 0 {
        let (kx, ky) = (bounds.w / (w.max(2) - 1) as f64, bounds.h / (h.max(2) - 1) as f64);
        (0..pw * ph).map(|k| sample_arr(ctx.field, bounds.x + ((k % pw) as f64 - padf) * kx, bounds.y + ((k / pw) as f64 - padf) * ky, gw, gh) as f32).collect()
    } else { Vec::new() };
    let tile: &[f32] = if coarse_t.is_empty() { tile } else { &coarse_t };
''')
l = raw[L]
i = l.index(b'pub(crate) fn valley_shade_field('); j = l.index(b'{', l.index(b'->', i)) + 1
add = '''    /// Measuring only: a raw grid as floats.
    #[func]
    fn wl_field(&self, name: GString) -> PackedFloat32Array {
        let Some(f) = self.sample_refs() else { return PackedFloat32Array::new() };
        let v: Vec<f32> = if name.to_string() == "height" { f.field.to_vec() } else { f.water_bodies.map(|w| w.iter().map(|&x| f32::from(x)).collect()).unwrap_or_default() };
        PackedFloat32Array::from(v.as_slice())
    }

'''.replace('\n', '\r\n').encode()
l = l[:j] + b' if a.emb_off as u32 & 32 != 0 { return None; }' + l[j:]
k = l.index(b'    /// The pyramid level to draw at, for a camera showing'); l = l[:k] + add + l[k:]
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    open(R, 'wb').write(r); open(L, 'wb').write(l)
    p = subprocess.run(['cargo', 'build', '--lib', '-j', '3', *Q, '-p', 'cartalith-godot'], cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if p.returncode: print(p.stderr[-5000:]); sys.exit(1)
    shutil.copy2(os.environ['CARGO_TARGET_DIR'] + '/quick/cartalith_godot.dll', out); print('built', out)
finally:
    for f, b in raw.items(): open(f, 'wb').write(b)

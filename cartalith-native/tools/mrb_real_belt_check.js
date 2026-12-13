// mrb_real_belt_check.js -- runs the reference's own `buildOrogenyField` (v2.71, source v2.36's thrust-sheet belt) on
// a REAL world's inputs, so the port's `cartalith_terrain::build_orogeny_field` with `thrust_sheets` on can be compared
// with it on a whole world, not only on the small cases the golden fixture carries
// (`crates/cartalith-terrain/tests/golden_parity_orogeny_v236.rs`).
//
// Input: a `.oro` file the `mrb_belts` harness writes (`MRB_DUMP=<dir>`): u32 w, h, polyline count; f64 blur_r, fold_k,
// trench_k, fault_block_k, width_k; i32 seed; the stress, crust and shear fields as f32; then per typed polyline u32
// kind, u32 point count and u32 x, y per point; all little-endian. Output: the FNV-1a digest of the raw field's f32
// bytes, which the harness prints as `raw orogeny digest` for the same arm (equal on the `b2` arm when the port is the
// reference's to the bit).
//
// The function comes from `orogeny_v236_capture.js`, which slices it out of `reference/` by name; nothing is
// reimplemented here.
//
// Usage (from cartalith-native): node tools/mrb_real_belt_check.js <file.oro>
'use strict';
const fs = require('fs');
const { v71 } = require('./orogeny_v236_capture.js');

const file = process.argv[2];
if (!file) { console.error('usage: node tools/mrb_real_belt_check.js <file.oro>'); process.exit(2); }
const buf = fs.readFileSync(file);
let o = 0;
const u32 = () => { const v = buf.readUInt32LE(o); o += 4; return v; };
const f64 = () => { const v = buf.readDoubleLE(o); o += 8; return v; };
const W = u32(), H = u32(), n = u32();
const blurR = f64(), foldK = f64(), trenchK = f64(), faultBlockK = f64(), widthK = f64();
const seed = buf.readInt32LE(o); o += 4;
const field = () => { const a = new Float32Array(W * H); for (let i = 0; i < W * H; i++) { a[i] = buf.readFloatLE(o); o += 4; } return a; };
const stress = field(), crust = field(), shear = field();
const polylines = [];
for (let k = 0; k < n; k++) {
  const type = u32(), m = u32(), pts = [];
  for (let j = 0; j < m; j++) { const x = u32(), y = u32(); pts.push([x, y]); }
  polylines.push({ pts, type });
}
if (o !== buf.length) { console.error(`trailing bytes: read ${o} of ${buf.length}`); process.exit(2); }
const U = v71.buildOrogenyField(polylines, stress, crust, W, H, { blurR, seed, shear, widthK, foldK, trenchK, faultBlockK });
let h = 0xcbf29ce484222325n, nz = 0;
for (const b of new Uint8Array(U.buffer)) { h ^= BigInt(b); h = (h * 0x100000001b3n) & 0xffffffffffffffffn; }
for (const v of U) if (v !== 0) nz++;
console.log(`${file.split(/[\\/]/).pop()}: ${W}x${H}, ${n} polylines, ${nz} non-zero cells, raw orogeny digest 0x${h.toString(16).padStart(16, '0')}`);

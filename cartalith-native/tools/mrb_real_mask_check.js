// mrb_real_mask_check.js -- runs the reference's own boundary tracers on a REAL plate-boundary mask, so the port's
// `cartalith_terrain::trace_boundaries` can be compared with them on a whole world, not only on the small masks the
// golden fixture carries (`crates/cartalith-terrain/tests/golden_parity_orogeny_v236.rs`).
//
// Input: a mask dumped by the `mrb_belts` harness (`MRB_DUMP=<dir>`, raw bytes, one per cell, row-major). Output, per
// tracer: nodes, polylines, points, and an FNV-1a digest over (point count, then x and y of each point) per polyline,
// then the nodes, each value as four little-endian bytes -- the same digest `mrb_belts` prints as `trace digest` for
// the port's tracer on the same mask (`base` arm = v2.10, `b1` arm = v2.71 with the port's one loop-pass patch).
//
// The three tracers come from `orogeny_v236_capture.js`, which slices them out of `reference/` by name: v2.10's,
// v2.71's, and v2.71's with that patch (`LOOP_PATCH` there). Nothing is reimplemented here.
//
// Usage (from cartalith-native): node tools/mrb_real_mask_check.js <file.mask> <W> <H>
'use strict';
const fs = require('fs');
const { v71, v10, v71p } = require('./orogeny_v236_capture.js');

const [file, W, H] = [process.argv[2], Number(process.argv[3]), Number(process.argv[4])];
if (!file || !(W > 0) || !(H > 0)) { console.error('usage: node tools/mrb_real_mask_check.js <file.mask> <W> <H>'); process.exit(2); }
const m = new Uint8Array(fs.readFileSync(file));
if (m.length !== W * H) { console.error(`mask is ${m.length} bytes, not ${W}x${H}`); process.exit(2); }
for (const [tag, ref] of [['v2.10', v10], ['v2.71', v71], ['v2.71+patch', v71p]]) {
  const g = ref.traceBoundaries(m, W, H);
  let h = 0xcbf29ce484222325n, pts = 0;
  const mix = (v) => { for (let b = 0; b < 4; b++) { h ^= BigInt((v >>> (8 * b)) & 255); h = (h * 0x100000001b3n) & 0xffffffffffffffffn; } };
  for (const pl of g.polylines) { pts += pl.pts.length; mix(pl.pts.length); for (const [x, y] of pl.pts) { mix(x); mix(y); } }
  for (const [x, y] of g.nodes) { mix(x); mix(y); }
  console.log(`${tag}: nodes ${g.nodes.length} polylines ${g.polylines.length} points ${pts} digest 0x${h.toString(16).padStart(16, '0')}`);
}

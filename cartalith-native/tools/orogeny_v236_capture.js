#!/usr/bin/env node
/* Golden capture for the multi-ridge belt port (owner 2026-12-13, `RC_ENGINE_CHANGES.md` §6b):
 * `traceBoundaries` (v2.35, the crossing-number junction predicate and its walk) and
 * `buildOrogenyField` / `orogenyWidthScaleK` / `orogenBeltHalfWidth` / `smoothOrogeny` (v2.36, the
 * thrust-sheet collision belt), read from the DCC line's own file,
 * `reference/Cartalith v2.71 DCC test.html` (Ruling AP: the port follows the DCC line). The v2.10
 * `traceBoundaries` is captured on the same masks from `reference/Cartalith Gen1 v2.10.html`, so the
 * switch-off arm is pinned against its own reference too.
 *
 * Each function is sliced by NAME, not by a line number: the slicer finds `function NAME(` at column 0,
 * asserts it occurs exactly once, and brace-matches to its end with comments and string literals
 * skipped (`MISTAKES.md`: a start that is too late silently omits a definition; a name cannot be).
 * The slices are evaluated in a bare `vm` context; nothing else of the file runs. The frozen files are
 * READ ONLY here and never written.
 *
 * Usage (from `cartalith-native/`):
 *   node tools/orogeny_v236_capture.js > crates/cartalith-terrain/tests/fixtures/orogeny_v236_fixture.rs
 *
 * Prints Rust on stdout; diagnostics on stderr. Refuses to print anything unless every shape gate at
 * the bottom passes (non-empty outputs, the junction counts the two predicates must differ by, a belt
 * that actually reaches the floor and the cap). */
'use strict';
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const ROOT = path.resolve(__dirname, '..', '..');
const REF71 = path.join(ROOT, 'reference', 'Cartalith v2.71 DCC test.html');
const REF10 = path.join(ROOT, 'reference', 'Cartalith Gen1 v2.10.html');

function die(msg) { console.error('CAPTURE ABORTED: ' + msg); process.exit(1); }

/** The source text of `function NAME(...){...}` or `const NAME=...;` (one line) in `src`. */
function slice(src, name) {
  const fnRe = new RegExp('^function ' + name.replace(/\$/g, '\\$') + '\\(', 'gm');
  const hits = [...src.matchAll(fnRe)];
  if (hits.length === 0) {
    const cRe = new RegExp('^const ' + name + '=[^\\n]*$', 'gm');
    const c = [...src.matchAll(cRe)];
    if (c.length !== 1) die(`${name}: ${c.length} const definitions`);
    return c[0][0];
  }
  if (hits.length !== 1) die(`${name}: ${hits.length} function definitions`);
  const start = hits[0].index;
  let i = src.indexOf('{', start), depth = 0;
  for (; i < src.length; i++) {
    const ch = src[i], nx = src[i + 1];
    if (ch === '/' && nx === '/') { i = src.indexOf('\n', i); continue; }
    if (ch === '/' && nx === '*') { i = src.indexOf('*/', i + 2) + 1; continue; }
    if (ch === "'" || ch === '"' || ch === '`') {
      for (i++; src[i] !== ch; i++) if (src[i] === '\\') i++;
      continue;
    }
    if (ch === '{') depth++;
    if (ch === '}' && --depth === 0) return src.slice(start, i + 1);
  }
  die(`${name}: unbalanced braces`);
}

/* The port's one divergence from v2.71's `traceBoundaries` (`cartalith_terrain::trace_boundaries`' loop pass,
 * 2026-12-13, a section 7p change): when a loop-pass walk ends on a node it met an open chain from its middle, so
 * it also walks back from the start and joins the halves. Applied here as a textual patch of the reference's
 * own line, asserted to match exactly once, so the expected values stay the reference's code plus this visible
 * edit and nothing else. */
const LOOP_LINE = 'const pts=walk(x,y,ns[0][0],ns[0][1]);';
const LOOP_PATCH = 'let pts=walk(x,y,ns[0][0],ns[0][1]); { const e=pts[pts.length-1]; if(isNode(e[0],e[1])){ '
  + 'const bk=ns.filter(q=>!visited[id(q[0],q[1])] && Math.max(Math.abs(q[0]-ns[0][0]),Math.abs(q[1]-ns[0][1]))>1); '
  + 'if(bk.length){ const b=walk(x,y,bk[0][0],bk[0][1]); pts=b.reverse().concat(pts.slice(1)); } } }';

function load(file, names, patch) {
  const src = fs.readFileSync(file, 'utf8');
  let code = names.map((n) => slice(src, n)).join('\n');
  if (patch) {
    if (code.split(patch[0]).length !== 2) die('the loop-pass line to patch does not occur exactly once');
    code = code.replace(patch[0], patch[1]);
  }
  const ctx = vm.createContext({ Math, Float32Array, Int32Array, Uint8Array, Array, Object });
  vm.runInContext(code + '\n;globalThis.__f={' + names.filter((n) => !/^[A-Z_]+$/.test(n)).join(',') + '};', ctx);
  return ctx.__f;
}

const v71 = load(REF71, ['hash', 'vnoise', 'fbm', 'boxH', 'boxV', 'TERRAIN_DETAIL_MAX_K', 'orogenyWidthScaleK',
  'OROGEN_BELT_MAX_FRAC', 'OROGEN_BELT_MIN_CELLS', 'orogenBeltHalfWidth', 'thinMask', '_polyMeta',
  'traceBoundaries', 'buildOrogenyField', 'smoothOrogeny']);
const v10 = load(REF10, ['thinMask', '_polyMeta', 'traceBoundaries']);
const v71p = load(REF71, ['thinMask', '_polyMeta', 'traceBoundaries'], [LOOP_LINE, LOOP_PATCH]);

// ------------------------------------------------------------------ masks --

function mask(W, H, f) { const m = new Uint8Array(W * H); for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) m[y * W + x] = f(x, y) ? 1 : 0; return m; }
function mulberry32(a) { return function () { a |= 0; a = a + 0x6D2B79F5 | 0; let t = Math.imul(a ^ a >>> 15, 1 | a); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; }; }
/** A plate map's boundary band: nearest-of-N seeds, a cell marked where its right or lower neighbour
 *  belongs to another plate (both cells marked, so the band is up to two cells thick, as
 *  `boundaryMask` is across a margin). */
function voronoiMask(W, H, n, seed) {
  const r = mulberry32(seed), s = [];
  for (let k = 0; k < n; k++) s.push([r() * W, r() * H]);
  const id = new Int32Array(W * H);
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
    let b = 0, bd = Infinity;
    for (let k = 0; k < n; k++) { const d = (x - s[k][0]) ** 2 + (y - s[k][1]) ** 2; if (d < bd) { bd = d; b = k; } }
    id[y * W + x] = b;
  }
  const m = new Uint8Array(W * H);
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
    const i = y * W + x;
    if (x + 1 < W && id[i + 1] !== id[i]) { m[i] = 1; m[i + 1] = 1; }
    if (y + 1 < H && id[i + W] !== id[i]) { m[i] = 1; m[i + W] = 1; }
  }
  return m;
}

const MASKS = [
  // The staircase §6b.1 names: a three-cell band at slope 1/2 thins to a staircase whose interior
  // cells carry 3 or 4 neighbours in only 2 groups (the raw count calls each a junction).
  ['staircase', 24, 24, mask(24, 24, (x, y) => x - 2 * y >= 0 && x - 2 * y <= 2 && x > 1 && x < 22 && y > 1 && y < 22)],
  // Three thick arms meeting at one point: one true junction.
  ['y_junction', 25, 25, mask(25, 25, (x, y) => {
    const cx = 12, cy = 12, dx = x - cx, dy = y - cy;
    return (dx >= -1 && dx <= 0 && dy <= 0 && dy > -11) || (Math.abs(dy - dx) <= 1 && dx >= 0 && dx < 11) || (Math.abs(dy + dx) <= 1 && dx <= 0 && dx > -11 && dy >= 0);
  })],
  // An annulus: a pure loop with no node, walked by the second pass.
  ['ring', 21, 21, mask(21, 21, (x, y) => { const d = Math.hypot(x - 10, y - 10); return d >= 5 && d < 6.6; })],
  ['voronoi_small', 64, 48, voronoiMask(64, 48, 6, 7)],
  // A plate map on which the loop-pass patch's back walk must skip an unvisited neighbour of its start that
  // touches the first step (found by searching seeds; the patch with `>= 1` for `> 1` differs here).
  ['voronoi_back', 64, 48, voronoiMask(64, 48, 6, 2)],
  ['voronoi_plates', 160, 100, voronoiMask(160, 100, 14, 12345)],
];

// ----------------------------------------------------------- orogeny cases --

/** Inputs every belt case shares: exact in f32 by construction (small rationals), so the Rust test
 *  rebuilds them with the same arithmetic instead of carrying them. */
function fields(W, H) {
  const stress = new Float32Array(W * H), crust = new Float32Array(W * H), shear = new Float32Array(W * H);
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
    const i = y * W + x;
    stress[i] = 0.25 + ((x * 7 + y * 13) % 17) / 40;
    crust[i] = (y * 4 - x * 3 - 8) / 64;
    shear[i] = ((x * 5 + y * 3) % 11 - 5) / 50;
  }
  return { stress, crust, shear };
}
/** A staircase path from (x0,y0) toward (x1,y1): one step in x every cell, one in y whenever the line
 *  has moved a whole cell -- an 8-connected chain like a traced margin's. */
function path8(x0, y0, x1, y1) {
  const pts = [], n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0));
  for (let k = 0; k <= n; k++) pts.push([Math.round(x0 + (x1 - x0) * k / n), Math.round(y0 + (y1 - y0) * k / n)]);
  return pts;
}
const SMALL = { W: 72, H: 54, pts: path8(5, 9, 66, 45) };
const BIG = { W: 200, H: 140, pts: path8(10, 30, 190, 110) };
// (name, grid, type, blurR, widthK, seed, foldK, trenchK, faultBlockK)
const OROS = [
  ['col_w1', SMALL, 1, 6, 1, 12345, 0.192, 1.18, 0.6],
  ['col_floor', SMALL, 1, 6, 0.0625, 12345, 0.192, 1.18, 0.6],
  ['col_cap', SMALL, 1, 6, 4, 12345, 0.24, 1.34, 0.6],
  ['col_negseed', SMALL, 1, 6, 1, -2023406815, 0.192, 1.18, 0.6],
  ['sub_w1', SMALL, 2, 6, 1, 12345, 0.192, 1.18, 0.6],
  ['arc_w1', SMALL, 3, 6, 1, 12345, 0.192, 1.18, 0.6],
  ['rift_w1', SMALL, 4, 6, 1, 12345, 0.192, 1.18, 0.6],
  ['tra_w1', SMALL, 5, 6, 1, 12345, 0.192, 1.18, 0.6],
  ['col_big', BIG, 1, 18, 1, 4242, 0.216, 1.14, 0.6],
];

function fnv(f32) {
  const b = new Uint8Array(f32.buffer, f32.byteOffset, f32.byteLength);
  let h = 0xcbf29ce484222325n;
  for (const x of b) { h ^= BigInt(x); h = (h * 0x100000001b3n) & 0xffffffffffffffffn; }
  return '0x' + h.toString(16).padStart(16, '0');
}
const f32lit = (v) => { if (Object.is(v, -0)) return '-0.0f32'; const s = String(v); return (/[.e]/.test(s) ? s : s + '.0') + 'f32'; };
const f64lit = (v) => { const s = String(v); return (/[.e]/.test(s) ? s : s + '.0') + 'f64'; };

// ------------------------------------------------------------------- emit --

// Required as a module (`mrb_real_mask_check.js` does), it hands over the three loaded references and writes nothing.
if (require.main !== module) {
  module.exports = { v71, v10, v71p };
  return;
}

const out = [];
const gates = [];
out.push('// GENERATED by `cartalith-native/tools/orogeny_v236_capture.js` from `reference/Cartalith v2.71 DCC test.html`');
out.push('// (and its v2.10 tracer from `reference/Cartalith Gen1 v2.10.html`) under Node ' + process.version + '. Do not edit by hand.');
out.push('// Pulled into `golden_parity_orogeny_v236.rs` with `#[path]`; it has no tests of its own.');
out.push('#![allow(clippy::excessive_precision, clippy::approx_constant, dead_code)]');
out.push('');
out.push('/// One traced polyline: points, then `_polyMeta`\'s length, closed and curvature.');
out.push('pub struct Poly { pub pts: &\'static [(usize, usize)], pub length: f64, pub closed: bool, pub curvature: f64 }');
out.push('/// One tracer case: the mask (row-major \'0\'/\'1\'), then each reference\'s nodes and polylines. `polys_v271` is');
out.push('/// v2.71 with the port\'s one loop-pass patch (the capture script\'s `LOOP_PATCH`); `v271_raw` is unpatched v2.71\'s');
out.push('/// (polylines, points), and `v271_same` whether the patch changed anything on this mask.');
out.push('pub struct TraceCase { pub name: &\'static str, pub w: usize, pub h: usize, pub mask: &\'static str,');
out.push('    pub nodes_v271: &\'static [(usize, usize)], pub polys_v271: &\'static [Poly], pub v271_raw: (usize, usize), pub v271_same: bool,');
out.push('    pub nodes_v210: &\'static [(usize, usize)], pub polys_v210: &\'static [Poly] }');
out.push('');
const polyLit = (p) => `Poly { pts: &[${p.pts.map((q) => `(${q[0]}, ${q[1]})`).join(', ')}], length: ${f64lit(p.length)}, closed: ${p.closed}, curvature: ${f64lit(p.curvature)} }`;
out.push('pub const TRACE_CASES: &[TraceCase] = &[');
for (const [name, W, H, m] of MASKS) {
  const raw71 = v71.traceBoundaries(m, W, H), g71 = v71p.traceBoundaries(m, W, H), g10 = v10.traceBoundaries(m, W, H);
  const rawPts = raw71.polylines.reduce((s, p) => s + p.pts.length, 0);
  const same = JSON.stringify(raw71.polylines.map((p) => p.pts)) === JSON.stringify(g71.polylines.map((p) => p.pts));
  console.error(`${name}: unpatched v2.71 ${raw71.polylines.length} polylines ${rawPts} points; patched ${g71.polylines.length} polylines ${g71.polylines.reduce((s, p) => s + p.pts.length, 0)} points; same ${same}`);
  if (['staircase', 'y_junction', 'ring'].includes(name)) gates.push([`${name}: the patch leaves v2.71 untouched`, same]);
  gates.push([`${name}: the patch never changes the junction list`, JSON.stringify(raw71.nodes) === JSON.stringify(g71.nodes)]);
  const cells = m.reduce((a, b) => a + b, 0);
  console.error(`${name}: ${cells} mask cells; v2.71 ${g71.nodes.length} nodes ${g71.polylines.length} polylines; v2.10 ${g10.nodes.length} nodes ${g10.polylines.length} polylines`);
  gates.push([`${name} has mask cells`, cells > 0]);
  gates.push([`${name} v2.71 traced`, g71.polylines.length > 0]);
  gates.push([`${name} v2.10 traced`, g10.polylines.length > 0]);
  out.push(`    TraceCase { name: "${name}", w: ${W}, h: ${H}, mask: "${Array.from(m).join('')}",`);
  out.push(`        nodes_v271: &[${g71.nodes.map((q) => `(${q[0]}, ${q[1]})`).join(', ')}],`);
  out.push(`        polys_v271: &[${g71.polylines.map(polyLit).join(', ')}], v271_raw: (${raw71.polylines.length}, ${rawPts}), v271_same: ${same},`);
  out.push(`        nodes_v210: &[${g10.nodes.map((q) => `(${q[0]}, ${q[1]})`).join(', ')}],`);
  out.push(`        polys_v210: &[${g10.polylines.map(polyLit).join(', ')}] },`);
  if (name === 'voronoi_plates') gates.push(['the crossing number finds fewer junctions than the raw count', g71.nodes.length < g10.nodes.length]);
  if (name === 'staircase') gates.push(['the staircase is one chain under v2.71 and cut at junctions under v2.10', g71.nodes.length === 0 && g71.polylines.length === 1 && g10.nodes.length > 0]);
  if (name === 'y_junction') gates.push(['the Y has one junction cell under v2.71', g71.nodes.length >= 1 && g71.nodes.length <= 3]);
}
out.push('];');
out.push('');
out.push('/// `orogenyWidthScaleK(mapWidthKm)` at the extents named.');
const WK = [0, -5, 50, 400, 800, 1600, 12800, 20000, 40075];
out.push('pub const WIDTH_K: &[(f64, f64)] = &[' + WK.map((k) => `(${f64lit(k)}, ${f64lit(v71.orogenyWidthScaleK(k))})`).join(', ') + '];');
out.push('/// `orogenBeltHalfWidth(blurR, widthK, W, H)`: (blurR, widthK, W, H, half-width).');
const HB = [[18, 1, 2048, 1311], [18, 0.0625, 2048, 1024], [18, 16, 512, 341], [6, 1, 72, 54], [6, 0.0625, 72, 54], [6, 4, 72, 54], [18, 1, 20, 14], [18, 0, 2048, 1311]];
out.push('pub const HALF_BELT: &[(f64, f64, usize, usize, f64)] = &[' + HB.map(([b, k, w, h]) => `(${f64lit(b)}, ${f64lit(k)}, ${w}, ${h}, ${f64lit(v71.orogenBeltHalfWidth(b, k, w, h))})`).join(', ') + '];');
out.push('');
out.push('/// One belt case: the polyline\'s grid, type and options, then the reference\'s raw and smoothed field.');
out.push('/// `raw`/`smooth` are whole fields for `col_w1` only and empty elsewhere; every case is pinned by');
out.push('/// FNV-1a over the f32 bits of both fields plus every 97th raw cell.');
out.push('pub struct OroCase { pub name: &\'static str, pub w: usize, pub h: usize, pub pts: &\'static [(usize, usize)], pub kind: u8,');
out.push('    pub blur_r: f64, pub width_k: f64, pub seed: i32, pub fold_k: f64, pub trench_k: f64, pub fault_block_k: f64,');
out.push('    pub raw: &\'static [f32], pub smooth: &\'static [f32], pub raw_fnv: u64, pub smooth_fnv: u64, pub samples: &\'static [(usize, f32)] }');
out.push('pub const ORO_CASES: &[OroCase] = &[');
for (const [name, g, type, blurR, widthK, seed, foldK, trenchK, faultBlockK] of OROS) {
  const { stress, crust, shear } = fields(g.W, g.H);
  const pl = Object.assign(v71._polyMeta(g.pts.map((q) => q.slice())), { type });
  const U = v71.buildOrogenyField([pl], stress, crust, g.W, g.H, { blurR, seed, shear, widthK, foldK, trenchK, faultBlockK });
  const S = v71.smoothOrogeny(U, g.W, g.H, blurR, false);
  let nz = 0; for (const v of U) if (v !== 0) nz++;
  console.error(`${name}: ${nz} non-zero cells of ${U.length}; max ${Math.max(...U).toFixed(4)} min ${Math.min(...U).toFixed(4)}`);
  gates.push([`${name} stamped`, nz > 0]);
  // One case carries whole fields, so a mismatch can be located; the rest are pinned by hash and samples.
  const full = name === 'col_w1';
  const samples = [];
  for (let i = 0; i < U.length; i += 97) samples.push(`(${i}, ${f32lit(U[i])})`);
  out.push(`    OroCase { name: "${name}", w: ${g.W}, h: ${g.H}, pts: &[${g.pts.map((q) => `(${q[0]}, ${q[1]})`).join(', ')}], kind: ${type},`);
  out.push(`        blur_r: ${f64lit(blurR)}, width_k: ${f64lit(widthK)}, seed: ${seed}, fold_k: ${f64lit(foldK)}, trench_k: ${f64lit(trenchK)}, fault_block_k: ${f64lit(faultBlockK)},`);
  out.push(`        raw: &[${!full ? '' : Array.from(U).map(f32lit).join(', ')}],`);
  out.push(`        smooth: &[${!full ? '' : Array.from(S).map(f32lit).join(', ')}],`);
  out.push(`        raw_fnv: ${fnv(U)}, smooth_fnv: ${fnv(S)}, samples: &[${samples.join(', ')}] },`);
}
out.push('];');

gates.push(['the floor binds at widthK 1/16', v71.orogenBeltHalfWidth(18, 0.0625, 2048, 1024) === 8]);
gates.push(['the cap binds at a 20x14 grid', v71.orogenBeltHalfWidth(18, 1, 20, 14) === 0.3 * 14]);
gates.push(['widthK is exactly 1 at 800 km', v71.orogenyWidthScaleK(800) === 1]);
const bad = gates.filter(([, ok]) => !ok);
for (const [g, ok] of gates) console.error(`${ok ? 'PASS' : 'FAIL'} ${g}`);
if (bad.length) die(bad.length + ' gate(s) failed');
process.stdout.write(out.join('\n') + '\n');

# Provenance: sources, algorithms, formats

The engine's scientific grounding is real and cited. A rewrite that re-derives it
from scratch loses two hundred versions of calibration, so this file records
where the knowledge lives and what the port must carry forward.

Three layers, each handled differently:

1. **Academic grounding** — already credited in the app and derived in
   `docs/research/`. The port inherits it by porting the formulas.
2. **Algorithms** — published methods, independently implemented. Some can be
   swapped for a Rust crate; some cannot, because parity depends on their exact
   behaviour. The table below says which.
3. **File formats** — ZIP, DEFLATE, PNG, GeoJSON. All standard, all replaceable
   by crates.

## 1. Academic grounding — already credited, must travel

**The app ships a credits screen** (`#creditsModal`, "Credits & academic
principles") listing the methods studied and their sources, with the standing
claim that *algorithms were studied, not copied — every solver is an original
implementation*. That claim is the port's inheritance too: porting your own
implementation of a published method carries the same standing.

**The native app needs its own credits screen.** Dropping it in the rewrite would
quietly withdraw attribution the HTML app has always given. Not MVP-blocking —
but it belongs in Phase 1's definition of done, not discovered at release.

**The source project's `docs/research/` holds the derivations** — 38 documents, each carrying the
citations and the reasoning for one subsystem. These are not background reading;
they are why constants have the values they do. Archived 2026-11-29 as
`archive/source-project-docs/research/` (Ruling IG, owner answer: archived, with these links repointed).
The ones the terrain MVP depends on:

| Document | Grounds |
|---|---|
| `archive/source-project-docs/research/scale-invariant-terrain.md` | `terrainDetailK`, `riverFlowThresh`, channel initiation vs. map scale |
| `archive/source-project-docs/research/natural-rivers.md`, `archive/source-project-docs/research/river-overhaul.md`, `archive/source-project-docs/research/multiscale-rivers.md` | drainage networks, Strahler order, stream burning |
| `archive/source-project-docs/research/pipeline-order-audit.md` | why the generate() stages run in the order they do |
| `archive/source-project-docs/research/solar-energy-budget.md`, `archive/source-project-docs/research/gravity-influence.md` | insolation, axial tilt, rotation, lapse rate |
| `archive/source-project-docs/research/weather-model-v2.md`, `archive/source-project-docs/research/system-coupling-audit.md` | wind, moisture advection, climate↔erosion coupling |
| `archive/source-project-docs/research/physical-model-tails.md`, `archive/source-project-docs/research/engine-optimization.md` | model limits and where they were deliberately cut |

**Copy `docs/research/` into the new repository** — at minimum the six above (done; archived 2026-11-29 under `archive/source-project-docs/research/`).
A Rust port whose constants have no reachable derivation is a port that will be
"cleaned up" by someone who cannot see why 0.0004 is 0.0004.

**Two of those briefs point one level deeper than this repository holds.**
`archive/source-project-docs/research/gravity-influence.md` and `archive/source-project-docs/research/weather-model-v2.md`
each open by saying they cross-reference an owner-authored note at the *source
repository's root* — `Gravity influence.md` (546 lines) and `Weather Model.md`
(737 lines) in `Cartalith_RC` (identical copies also sit in `Cartalith-Gen1`) —
and neither note was copied here. The briefs carry the implementation path and
the scaling tables; the full derivations (the geoid-solver levels, the
intermediate-complexity circulation model the W1–W3 stages were assessed
against) live only upstream. Copy the two notes in, or keep this paragraph so
the dangling reference is at least a known one.

Representative citations, so the shape is clear: Braun & Willett (2013) for
stream-power incision; Strahler (1957) and Leopold & Maddock (1953) for drainage
order and hydraulic geometry; Mei et al. (2007) for velocity-field erosion;
Montgomery & Dietrich (1988) for channel initiation; Ekman (1905) with
Sverdrup (1947) and Stommel (1948) for ocean currents; North & Coakley (1979) for
the energy-balance obliquity term; Christaller (1933), Brandes (2001),
Zipf (1946), Verhulst (1838), Tallavaara et al. (2018) for the civilisation
layer; Diocletian's Price Edict and Broadberry & Gardner (2013) for transport and
agricultural ratios. The credits modal and `docs/research/` carry the full list —
this is a sample, not a replacement.

**River depth in the causal order (LC-31, 2026-12-22; built, off until SW-1).** `cartalith_hydrology::carve_graded_network` rests on two sources.
Lacey is new here; Leopold and Maddock is cited above, but the reference has no such rule for a river's bed:

| Source | What is taken | What was read, and what was not |
|---|---|---|
| Lacey (1930), regime slope of a river in its own sand | `S = 1 / (3340 Q^(1/6))`, `Q` in m3/s, silt factor 1 (`LACEY_SLOPE`) | Read in textbook form only: two pages by the builder, two others by the independent check, which confirmed that 3340 is the metric constant. **The 1930 paper was not opened** |
| Leopold and Maddock (1953), USGS Professional Paper 252 | the downstream depth exponent 0.40 in `0.27 Q^0.4` (`BED_DEPTH_F`) | **The paper was not opened by the builder**, and the check does not say that it was. The coefficient 0.27 is **not** from it: it is this project's judgement, shared with the journey planner (`cartalith_civ::river_class::DEPTH_COEFF_C`) |

The runoff that turns rain-weighted cells into m3/s, 0.01 m3/s a km2, is a judgement too (`RIVER_RUNOFF_M3S_PER_KM2`).

One studied-not-copied source sits outside the academic list **and outside the
credits modal**: the reference's map-icon placement takes its elevation
thresholds (`mountainTh: 0.58`, `hillTh: 0.53`, `placeMapIcons`'s own defaults)
and its ridge-clustering/z-order approach from studying **Nortantis**
(AGPL-3.0). The reference discloses this only in an inline comment ("the
Nortantis approach is studied for ALGORITHM only", v2.10 ~line 6915) and in
`archive/source-project-docs/BIOME_AND_VISUALS_PLAN.md` §B3, which chose that framing precisely to
keep licensing unconstrained. The port inherits the constants (default scatter
rules, `cartalith-assets/src/scatter.rs`); the disclosure should travel with
them — the native credits screen is the natural home.

## 2. Algorithms — what may be swapped for a crate, and what may not

The parity discipline (`PARITY_TESTING.md`) decides this, not taste. An algorithm
whose *exact output* feeds the heightmap must be hand-ported; one that only has
to be *correct* can come from a crate.

| Algorithm | Used for | Port as |
|---|---|---|
| **mulberry32** (PRNG) | every seeded decision | **Hand-port.** A different PRNG changes every world. Port and test it before anything else. |
| **Value noise / fBm / ridged** | terrain, warping, detail | **Hand-port.** `noise-rs` implements different hash and lattice functions; its output will not match. |
| **Priority-flood depression fill** (Barnes-style) | `buildWaterBodies`, lake classification | **Hand-port, carefully.** Equal-priority pop order decides the fill tie-break and therefore lake shape. v1.87 documents keeping the exact heap structure for this reason. |
| **JFA Voronoi** | plate assignment | **Hand-port.** Plate boundaries are the base of the whole heightmap. |
| **Chamfer distance transform** | coast/ocean distance fields | **Hand-port.** Cheap, and the approximation's exact values feed placement. |
| **D8 flow routing, Strahler ordering** | drainage network | **Hand-port.** The core hydrology. |
| **Blue-noise / dart-throwing rejection** | settlement and scatter placement | **Hand-port** where seeded and persisted; a crate is fine for anything regenerated freely. |
| **Dijkstra, Prim MST, A\*** | roads, sea lanes, routing | **Crate is fine** (`petgraph`) *if* tie-breaks match; otherwise hand-port. Routing is civ-layer, outside MVP — decide then. |
| **Brandes betweenness** | settlement centrality | **Crate is fine** (`petgraph`). Civ-layer, post-MVP. |
| **Catmull-Rom, RDP simplify** | route smoothing and thinning | **Crate is fine.** Presentation geometry, no parity claim. |
| **FNV-1a** | cache keys, test hashes | **Crate is fine** (`fnv`) — or hand-port, it is six lines. Must match only where golden hashes are compared. |
| **`Math.pow`, `tan`, `log2`** (`js_pow`, `js_tan`, `js_log2`) | every world-shaping formula, on every device | **Hand-port.** From `libm` 0.2.16's translation of FreeBSD msun; `js_pow` carries V8's own bracket. The platform's functions differ per device. See "Third-party code" |
| **CRC32** | ZIP integrity | **Crate** (`crc32fast`). Standard, no parity surface. |

The rule behind the table: **hand-port anything upstream of the heightmap;
take a crate for anything downstream of the pixels.**

## 3. File formats and libraries

The HTML app has **zero runtime dependencies** — it implements these itself
because a browser page loading from `file://` cannot assume a package manager.
That constraint does not apply to a Rust binary, so the port should use crates
rather than re-implementing a ZIP writer.

| Format | In the HTML app | In the port |
|---|---|---|
| **ZIP (PKZIP)** | hand-written `zipStore` / `unzipAny` | [`zip`](https://docs.rs/zip) crate |
| **DEFLATE** | native `CompressionStream('deflate-raw')`, added v1.90 | via `zip`, or `flate2` |
| **CRC32** | hand-written | `crc32fast`, via `zip` |
| **PNG** | canvas `toBlob` | `image` crate |
| **GIF** (vault Preview only; the HTML app has no GIF reader) | none | [`gif`](https://docs.rs/gif) 0.14 (MIT or Apache-2.0, pure Rust) through `image` 0.25.10's `gif` feature: `GifDecoder::into_frames` composites frames, honouring offsets, disposal and the global or local palette (`cartalith-vault/src/gif.rs`) |
| **JSON** | `JSON.stringify` / `parse` | `serde` + `serde_json` |
| **GeoJSON** | hand-built, RFC 7946 shape | `geojson` crate, or hand-built again |
| **`.f32` field dumps** | raw `Float32Array` bytes | plain little-endian reads — see `SAVEFILE_COMPAT.md` |

One caveat carried from `SAVEFILE_COMPAT.md`: the app's GeoJSON export uses
**local planar kilometres, not WGS84**, and says so — a generated world has no
true georeference. Keep that disclosure if the port keeps the export.

## 4. Code and rules learned from other projects

| What | Source and licence | What was taken | Where |
|---|---|---|---|
| Line-following labels: the 25 degree turn limit between neighbouring glyphs (`MAX_TURN` 0.436 rad, which RustGIS names as QGIS's default), the 0.8 glyph-spacing floor (`MIN_SPREAD`), the upright flip, and the straightest-window choice of where along the line a name goes | [opengeos/RustGIS](https://github.com/opengeos/RustGIS) `crates/render/src/line_labels.rs`, `main` at `9d25bd8a`, read 2026-12-05; Apache License 2.0 (`Copyright 2026 the RustGIS contributors`) | **Rules and constants only; no code copied** (`RUSTGIS_STUDY.md` section 3 row 1 rated its code too welded to its own types to reuse). The placement code is this project's own | `cartalith-civ/src/labels.rs` (`line_label_layout`, `LINE_LABEL_MAX_TURN`, `LINE_LABEL_MIN_SPREAD`), Ruling IT item 2 |
| The order point labels try places around their point (top right, top left, bottom right, bottom left, right, left, above, below) | QGIS's cartographic "around point" placement, recalled, not re-read (a labelled judgement in the code) | the order only | `map_overlay.gd` `POINT_LABEL_CANDIDATES`, Ruling IT item 2 |

## Licence position

The HTML app is original code throughout, implementing published methods. The
port continues that: it re-implements the author's own implementations, in
another language.

Where the port takes a crate instead (the table above), that crate's licence
applies to it. Most of the Rust ecosystem is MIT/Apache-2.0 dual-licensed, which
is compatible with anything reasonable — but run `cargo deny` or `cargo license`
before release rather than assuming. That check belongs in Phase 1's definition
of done alongside the credits screen, since both are release-blocking and neither
is visible until someone looks.

Recounted 2026-12-27 (`cargo license --all-features --avoid-dev-deps`): `Cargo.lock` holds 262 packages, 20 of them this
project's own; the command lists 222 of the other 242 (the rest are needed only by tests), 214 permissive and 8
MPL-2.0 (gdext, used unmodified; the Credits window gives the address of its source). No package is available only
under the GPL, LGPL or AGPL. The Credits window (`godot-project/credits.gd`) states the same.

The port itself is **MIT OR Apache-2.0** (Ruling IU item 8, 2026-12-05): `LICENSE`, `LICENSE-APACHE`, and `license` in `cartalith-native/Cargo.toml`.

Skills vendored into this folder carry their own licences — see `SKILLS.md` and
each skill's own `ATTRIBUTION.md`.

## Third-party code

Source copied or adapted into this tree (not a crate dependency: those are covered under "Licence position" above). One row per
file or function, added in the same commit as the code. Apache-2.0 requires that each file derived from Apache-2.0 code keeps the
upstream copyright and licence notice, states that it was changed, and carries over any upstream `NOTICE` text. A GPL-licensed
source (richdem-rs, GPL-3.0-only) is an oracle only: never linked, copied or adapted (`RUSTGIS_STUDY.md`).

| File or symbol here | Upstream project, file and commit | Upstream licence | What was changed |
|---|---|---|---|
| `cartalith-jsmath/src/libm/pow.rs` (`js_pow`, `js_tan`, `js_log2`; 2026-12-22, FX-10b/c) | the Rust `libm` crate 0.2.16, its translation of FreeBSD msun `e_pow.c`, `k_tan.c`, `e_log2.c` | MIT (the crate); Sun Microsystems' permissive notice, kept in the file | hand-ported to this crate's helpers; `js_pow` divides by the wider bracket of V8's own port |

RustGIS is a candidate source, nothing taken yet (Apache-2.0, reusable with attribution; `RUSTGIS_STUDY.md`).

Rules and constants learned from a source without copying its code are in section 4 above (RustGIS `line_labels.rs`, Ruling IT item 2: no code copied, so no row here).

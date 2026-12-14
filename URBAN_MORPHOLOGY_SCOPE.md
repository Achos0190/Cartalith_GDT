# URBAN_MORPHOLOGY_SCOPE.md — Phase 5: settlement layout (`cartalith-urban`)

> **Lean since 2026-11-29 (Ruling IG).** Milestones 1-17 are closed; the per-milestone golden, mutation and "corrections" logs were cut and are frozen verbatim in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md`. Every milestone heading, the *Findings* (what the reference actually does, including the defects a faithful port inherits), *Beyond the reference* and *Out of scope* are kept.

**What this is:** the definition of Phase 5 — the reference's town-layout
engine (script block 4, "UME") and its block-2 `_um*` adapter, as milestones
1-17 plus 8a and 17a, with what reading and porting each one found: ranges,
constants and why, fixture rules, and every mutation survivor with the
invariant it rests on. **What it is not:** status. Where any milestone stands is
`cartalith-native/docs/STATUS.md`'s "Phase 5 — Urban morphology" group; what
remains is `OUTSTANDING_WORK.md` (Towns).

Every "reference line N" resolves against `reference/Cartalith Gen1 v2.10.html`.
A milestone's range includes the section-header comment that introduces it (the
convention milestones 4-7 settled); where its first function starts later, that
line is named too. Every range was re-checked against the file on 2026-09-24;
the plan's original ranges, most of them wrong, are tabled under "Verification
convention" for anyone reading an older citation.

**Owner rulings that bind this subsystem** (`LARGE_ITEM_RULINGS.md`):

- **Ruling H (2026-09-12):** urban generation moves toward the owner's town plan
  (`design/owner-references-2026-09-12/urban-town-plan-walled-market-town.jpg`)
  by all three routes offered — renderer first, a new culture profile, and
  changing the ported algorithm — and a golden re-baseline is authorised, for
  `cartalith-urban` only, each departure disclosed with the golden it moved. **Ruling AA** (2026-09-23) and **Ruling AD** (2026-09-23)
  settle two of its candidates.
- **Ruling I (2026-09-12):** a citadel, and star forts that actually generate.
  **Ruling AC** (2026-09-23) sites the citadel by size tier.
- **Ruling J (2026-09-12):** a per-settlement city type, and regenerating one
  settlement at will.
- **Ruling N (2026-09-20):** a settlement binds to a river only through real
  geometry (milestone 5, finding 3).
- **`DECISIONS.md` §7p (2026-09-23):** a deliberate change this port made over
  the reference is the standard. Superseded behaviour below survives only as a
  dated line saying not to restore it.

What those rulings added is under "Beyond the reference", near the end.

**The source engine's later urban changes** are specified in
`RC_ENGINE_CHANGES.md`: §6p (site vectors and industry siting), §6q (the parcel
status gradient), §6r (the rules table the reference's host never set, and
§6r.5's unbounded frontage-retry loop in `buildParcels`), §6s (ward-set plot
grain, and §6s.4's corner-only water test), and §8.2's v2.66-v2.68 rows (v2.68:
`field`/`pasture` details the reference generated and never drew). That document
claims nothing about port status, and neither does this one. Each milestone
below names the section that changes its functions.

---

## What was verified, and what it turned out to be

`ROADMAP.md`'s Phase 5 entry originally read:

> Block 4, procedural city layouts. Already a self-contained DOM-free engine in
> the JS codebase, which suggests it ports cleanly into `cartalith-urban`,
> depending on `cartalith-civ` for settlement context.

Two of its claims held, one did not, and "cleanly" was true only of the
boundary.

### "Self-contained DOM-free engine" — confirmed, unusually strongly

Script block 4 (lines 28166-31104; 2,937 lines inside the `<script>` tags) is a
single `const UME = (() => { … })()` IIFE. Grepping it for `document`,
`window`, `canvas`, `ctx.`, `getElementById`, `localStorage` and
`requestAnimationFrame` returns **zero hits** (the only match in the range is
the word "context" in a comment). The reference brackets it with
`<!-- UM-ENGINE-START (pure JS, no DOM — extracted by tests/run_um.sh) -->`
(line 28164) and ends it with
`if(typeof module!=='undefined'&&module.exports)module.exports=UME;` — its own
authors already ran it headlessly under Node.

It ships its own parity apparatus: `hashModel(m)` (line 31087), a stable FNV
serialisation of graph, blocks, parcels and buildings written "for determinism
goldens", and a `_test` export of **fifteen** internal functions (`polyArea`,
`polyCentroid`, `pointInPoly`, `segInt`, `insetPoly`, `clipConvex`,
`extractFaces`, `makeGraph`, `addStreet`, `ensureCCW`, `convexHull`, `simplify`,
`chaikin`, `astar`, `distPtSeg`). **`hashModel` takes a finished `generate()`
model**, so it cannot be fed a partial subsystem: it is a milestone-16
instrument. Earlier milestones dump state directly, which is also stricter —
`hashModel` rounds coordinates to `Math.round(n.x*100)`.

### "Does not consume asset packs" — confirmed independently

`assetPack`, `AssetLibrary` and `AssetDB` return zero hits in block 4. It emits
**geometry with kind tags** (`b.kind` on buildings, `par.district` on parcels),
not image references; pack-driven town rendering would be a renderer decision,
not an engine input. Phase 4's own finding stands.

### "Depending on `cartalith-civ`" — wrong, and usefully so

`generate(seed, opts)`'s entire input surface is scalars and plain rasters:

| input | type |
|---|---|
| `seed` | `u32` |
| `pop`, `epochs`, `settlementAge`, `harbourScale` | numbers |
| `culture`, `site`, `faith`, `civicStyle`, `wallStyle`, `harbourDefence` | strings from fixed vocabularies |
| `walls`, `fortified`, `ruined`, `terrainAware`, `wallGenerations` | booleans |
| `rules` | a partial `DEFAULT_RULES` (milestone 4) |
| `opts.water` | `{mask, dt, mw, mh, cellM, riverPath, riverWidthM, riverOrder, seaLakeCells}` — a raster and a polyline |
| `opts.terrain` | `{grid, mw, mh, cellM, hMin, hMax}` — a heightfield raster |
| `opts.routeEnds` | `[{x,y}]` in the site box |
| `opts.primaryPaths` | `[[{x,y}…]]` in the site box |
| `opts.economy` | `{specialisation, oreBearing}` — `oreBearing` a nullable angle in radians |

No `Settlement`, no faction, no territory. The civ coupling lives **one layer
up**, in block 2's `_um*` adapter (lines 22036-22962), which turns a settlement
`p` into that object. The adapter holds **27** `_um*` functions: milestone 17's
20 (itemised there) plus 7 that "Out of scope for every milestone" excludes — 3
canvas-draw and 4 single-thread scheduling functions.

**The crate graph follows:** `cartalith-urban` never depends on `cartalith-civ`.
Its only dependencies are `cartalith-rng` and `cartalith-jsmath`, the
workspace's dependency-free leaf. The adapter lives in
`cartalith-civ::urban_adapter` (milestones 17 and 17a), the only piece that
needs civ types; `cartalith-civ` depends on `cartalith-urban`, not the other way.

### "Ports cleanly" — true of the boundary, false of the effort

| part | functions | lines | milestones |
|---|---|---|---|
| engine (block 4) | ~92 (90 top-level `function` declarations, plus `clamp` and `V`) | 2,937 | 1-16 and 8a |
| civ adapter (block 2) | 27 (20 in scope) | ~927 | 17 and 17a |
| **Phase 5** | **~119** | **~3,860** | **19** |

For scale, the Journey Planner was sized at ~70 functions / ~3,100 lines and the
Asset Library at 19 top-level functions / ~2,250 lines. Block 4 is also denser:
it is written several statements to a line, and several functions (`buildWall`
~190 lines, `grow` ~167, `buildBuildings` ~148, `applyStarFort` ~100) are single
algorithms, not dispatch tables. Read "ports cleanly" as "has no boundary
problems", not as "is small".

## What it actually generates, and how

A complete cadastral model, in this order:

1. **Site** (`buildSite`) — the setting in a fixed 1700 × 1250 m box
   (`SITE_WM`/`SITE_HM`). Either synthesises a river/coast/bay/landlocked site
   from the seed or — the host's path — wraps the real map's water mask,
   distance transform and river centreline (`opts.water`) and heightfield
   (`opts.terrain`). Returns closures: `height`, `slope`, `riverDist`,
   `isWater`, `bankSide`, plus `bridgePt`, `harbour`, `routeEnds`.
2. **Anchors** (`placeAnchors`) — the market square, scored over 400 seeded
   candidates against slope, flood band and distance from the break-of-bulk
   point (bridge or quay).
3. **Primary routes** (`buildPrimaries`) — an 8 m cost raster with a
   Tobler-flavoured slope penalty, then **A\*** from each route endpoint to the
   market, with reinforcement; or `buildPrimariesFromPaths` when the host
   supplies real roads; or, for the radial (Venus) culture, `buildRadialStreets`'
   concentric rings and spokes.
4. **Growth** (`grow`) — an epoch loop (default 8) spending a population-derived
   street-length budget on seeded candidate segments: near-perpendicular
   branching with jitter, a decaying exploration share, a market-distance
   density gradient, junction-angle and parallel-spacing rejection, bridgehead
   rules for the far bank, and optional successive wall generations gated on
   real elapsed years.
5. **Fortification** (`buildWall`, `applyStarFort`) — a curtain round the
   built-mass convex hull with gates at route crossings, or a bastioned *trace
   italienne* with a wet or dry moat, behind a population minimum and an
   anachronism guard.
6. **Cleanup** (`lanePass`, `removeWaterCrossings`, `pruneLargest`,
   `privatizeAlleys`, `clearFortZone`).
7. **Blocks** (`buildBlocks`) — planar face extraction over the street graph
   (angularly-sorted half-edge traversal with spur collapsing), each face inset
   by half the width of each fronting street.
8. **Parcels** (`buildParcels`) — series platting by vertex bisectors capped by
   ray-casts to the opposite boundary, log-normal frontages and depths, and a
   burgage re-subdivision cycle.
9. **Districts** (`assignDistricts`) and **buildings** (`buildBuildings`) —
   per-parcel footprints by building grammar, with ridge lines.
10. **Amenities** — `buildMarkets`, `buildCivic`, `buildFaithSites`,
    `buildGames`, `buildHarbour`, `addRiverBridges`.
11. **Hinterland and state** — `buildFarmland` (strip and ring fields),
    `buildDetails`, `applyDecay` (the "ruined" toggle), `computeMetrics`.

Streets **and** blocks **and** plots **and** footprints **and** districts **and**
walls **and** farmland. This port adds three stages of its own — see "Beyond
the reference".

## RNG: checked, not assumed

Block 4's header says `mulberry32` is "intentionally NOT redefined here … it
falls through to the byte-identical module-scope copy already in script block
1". There is no `mulberry32` in block 4, and the block-1 copy at line 2291 is
the one `cartalith-rng` already golden-verifies — literally the same function,
unlike Phase 2's `_civRng`, which was the same algorithm under a different
wrapper.

New here is the **seed derivation**: `stream(seed, label)` =
`mulberry32((seed>>>0) ^ fnv1a(label))`, giving labelled substreams (`'site'`,
`'anchors'`, `'grow/e3'`, `'parcels/blk7'`, …) so each stage draws
independently from one town seed. `stream` carries `range`/`int`/`pick`/`norm`/
`logn`/`chance` over one generator, so **call order is load-bearing**: `norm()`
is Box-Muller and consumes **two** draws, and `pick` consumes a draw even on an
empty array. Milestone 1 pins all of it.

## The V8 libm bill

Every transcendental `Math.*` block 4 calls must reproduce **V8's** result, not
the correctly-rounded one. ECMA-262 leaves them implementation-approximated;
V8 calls FDLIBM's `__ieee754_*`. The engine is full of threshold comparisons
(`attachPoint`'s 11 m snap, `rawEdge`'s 3.5 m minimum, `nearestNode`'s radius,
every A\* tie) where being *more* accurate than the reference is the wrong
answer, and a one-ulp difference was proved to change graph **topology**
(milestone 2). Measured against Rust's platform libm:

| JS | disagreements with the platform function | first needed | port |
|---|---|---|---|
| `Math.hypot` | 1,398 of the 4,096 integer offsets a 64 × 64 raster produces, all 1 ulp. On `(3, 3)`: true 4.242640687119285146…; `f64::hypot` 4.2426406871192847703 (correctly rounded); V8 4.2426406871192856585 (1 ulp high) | 1 | `js_hypot` |
| `Math.exp` | 20,721 of 240,000 | 5 | `js_exp` |
| `Math.sin` / `Math.cos` | 1,942 / 2,160 of 80,214 spanning every reachable reduction branch | 6 | `js_sin` / `js_cos` |
| `Math.log` | 1,647 of 60,009 | 6 | `js_log` |
| `Math.atan2` | 10,615 of 60,000 (17.7%; 20.4% over `JS_SEMANTICS_AUDIT.md`'s wider range) — the worst measured | 2 (`extractFaces`' sort key, line 28469); also `grow` (four sites) and `buildWall` (two) — seven in all | `js_atan2` |
| `Math.log10` | 960 of 60,000 | 14 (`buildCivic`'s rank scaling, line 29211 — the only call site) | `js_log10` |
| `Math.acos` | 544 of 60,000 | 10 (`cornerCut`, the only call site, feeding a threshold) | `js_acos` |
| `Math.min` / `Math.max` | on NaN: JS propagates it, `f64::min`/`max` absorb it | 4 | `js_min` / `js_max` |
| `Math.round` | negative halves: JS rounds toward +∞, `f64::round` away from zero | 6 | `js_round` |

`Math.pow(x, 2)` measured bit-identical to `x * x` on 60,000 arguments;
`Math.sqrt`, `abs`, `floor`, `ceil` and `sign` are exact by specification.

All of these live in `cartalith-jsmath` and are re-exported through
`cartalith-urban::geom`, which is the name every call site in this crate uses.
Their V8 goldens moved with them. The `hypot`, `exp`, `sin`/`cos`, `log` and
`round` ports carry rows the platform function is asserted to get wrong, so a
test fails if anyone "simplifies" one away. This is
`cartalith-rust-conventions`' float rule: match the reference, do not improve on
it.

---

## Milestones

Dependency-ordered. Each is self-contained and independently verifiable; the
reference's `_test` export and `hashModel` make most of them golden-verifiable
rather than hand-checked. 8a and 12 were built out of dependency order, and 17a
before 8-16 — each section says why.

### Milestone 1 — RNG substreams + geometry kernel

Reference lines 28177-28191 (`fnv1a`, `stream`) and 28282-28360 (`V` and the
polygon helpers), plus `convexHull` (29639-29646), which sits inside milestone
10's range but landed with this kernel. Modules `rng` and `geom`.

`fnv1a`, `stream` and its six derived draws; `V` (as `Vec2`), `polyArea`,
`polyCentroid`, `pointInPoly`, `segInt`, `distPtSeg`, `polySelfIntersects`,
`chaikin`, `simplify` (Douglas-Peucker), `ensureCCW`, `insetPoly`,
`clipConvex`, `convexHull`, and `js_hypot`.

Two reference behaviours are pinned as behaviours, not fixed as bugs:
`clipConvex` clips against the clip **segment** rather than the clip line (so a
subject poking past the window's corners can collapse to empty), and
`insetPoly` returns nothing at all — not a degenerate polygon — below area 15 or
on self-intersection at ≤60 vertices. Downstream code reads both.

`polySelfIntersects` is on neither `UME` export, so its test is a unit test of
the ported logic and is labelled as one; every other test here is golden
against the reference's output.

**Milestone 1's goldens passed on the wrong libm twice.** `rng::logn`
(`median * Math.exp(sig * norm())`) was on `f64::exp` until milestone 5, and
`rng::norm` (`Math.sqrt(-2 * Math.log(u1)) * Math.cos(2 * PI * u2)`) on
`f64::ln`/`f64::cos` until milestone 6. The goldens had landed on values the two
libms agree about — luck, not safety. They still pass on `js_*`, which is the
check.

### Milestone 2 — planar street graph

Reference lines 28362-28511 (`makeGraph` from 28363). All 15 functions:
`makeGraph`, `gKey`, `gridCellsForSeg`, `indexEdge`/`unindexEdge`/`edgesNear`,
`addNode`, `nearestNode`, `rawEdge`, `splitEdge`, `attachPoint`, `addStreet`,
`addPolylineStreet`, `extractFaces`, `edgeBetween`. Module `graph`.

- **Dense `Vec` with tombstones; ids never reused.**
- **`nextN`/`nextE` are not stored.** They are always `nodes.len()` and
  `edges.len()` — every increment is paired with a `push`, nothing is removed —
  and the capture asserts that against the reference's own counters on every
  scenario.
- **`gKey` does not survive as a function.** It only makes a `Map` key from two
  integers; an `(i64, i64)` tuple is the same partition, and the grid is only
  ever probed, never iterated, so no ordering is lost. 15 functions land as 14
  Rust items.
- **`cls` is `&'static str`, not an enum.** The reference compares it by string
  in six places and `hashModel` serialises it verbatim, so the string is the
  value; an enum would have had to guess the classes later milestones add
  (`'ringroad'`, `'lane'`, and `grow` passes a variable).

#### Golden verification

Done-milestone verification narration (golden diff counts, mutation tallies, survivors and the invariant each rests on). The rules it taught are kept under "Verification convention for this subsystem" below. Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

#### Findings

What reading and porting this milestone found (reference quirks kept for parity, ranges, constants and why, the data tables). Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

### Milestone 3 — A\* over the cost raster

Reference lines 28513-28547 (`astar` from 28514). Module `astar`.

The plan said the heap's tie-breaking is what makes the path reproducible, so it
is ported literally rather than swapped for `BinaryHeap`. This milestone proved
that rather than asserting it — after the verification method itself failed
first.

#### The goldens were vacuous, and mutation testing said so

Done-milestone verification narration (golden diff counts, mutation tallies, survivors and the invariant each rests on). The rules it taught are kept under "Verification convention for this subsystem" below. Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

#### What the reference's A\* actually is

Written down because a later reader will otherwise "fix" it:

- The heuristic is `0.9 ×` Euclidean distance **in cells**, while a step costs
  the trapezoidal mean of two metre-scaled raster values (`c·CS`, ~8-2000) — so
  it is wildly *under*-weighted normally and *over*-weighted where the raster is
  cheap.
- There is **no closed set** and no stale-entry check; cells are re-expanded.
- `if (i === gi) break` stops on the first *pop* of the goal, which under an
  inadmissible heuristic need not be its cheapest path.

The search is **reproducible, not optimal**, and the golden path is the
specification. A correctness-improving rewrite would move every primary route,
and every block, parcel and building grown against it.

#### Non-finite cost is the only route to `null`

An 8-connected full grid has no unreachable cell, so `astar` returns `null` only
by arithmetic: an `Infinity` or `NaN` tentative cost fails `c < g0[ni]` — every
comparison against NaN is false in Rust exactly as in JS. Goldens `moat` and
`nanSeals`; one of the few places where JS and Rust NaN semantics agreeing is
load-bearing.

#### One deliberate divergence

An out-of-range `start`/`goal` **panics** here. The reference reads past its
typed arrays, gets `undefined`, sails past its own guard (`undefined ===
Infinity` is false) and produces nonsense. Its only caller (`buildPrimaries`'
`toCell`) clamps to `[1, W-2] × [1, H-2]` first; loud beats silent for a case
that cannot happen.

The capture refuses to write unless every path is non-empty, starts at its start
cell and ends at its goal, the two sealed scenarios really returned `null`, and
the capture exceeds 300 path cells.

#### Corrections to later milestones

Done-milestone verification narration (golden diff counts, mutation tallies, survivors and the invariant each rests on). The rules it taught are kept under "Verification convention for this subsystem" below. Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

### Milestone 4 — generation rules + culture profiles

Reference lines 28193-28280 (`CULTURE_PROFILES` from 28199). `CULTURE_PROFILES`
(medieval/organic and Venus/radial), `resolveProfile`, `DEFAULT_RULES`,
`cloneRules`, `resolveRules`, `clamp`, `applyWildness`, `applyPlotChaos`. Module
`rules`.

Data, not algorithm — and it holds the most dangerous line in the subsystem.
Seven of the eight are on `UME`'s **public** export (lines 31096-31097) and
`clamp` is observed through `applyWildness`/`applyPlotChaos`, so no indirection
was needed.
The source engine later gave this table a host UI and one new field
(`RC_ENGINE_CHANGES.md` §6r.1; §6s.3's `parcels.wardGrain`); this port's host
sets `opts.rules` itself (see "Beyond the reference").

#### `clamp` is where a naive port silently builds a different town

`const clamp=(v,lo,hi)=>Math.max(lo,Math.min(hi,v));` The obvious Rust,
`lo.max(hi.min(v))`, is **wrong**: JS `Math.min`/`Math.max` *propagate* NaN,
Rust's `f64::min`/`max` *absorb* it. So `applyWildness(rules, NaN)` leaves eight
NaN street fields in the reference, while the naive port's inner `hi.min(NaN)`
returns `hi` and lands **every clamped field on its own upper bound** — a
maximally-wild rule set that looks entirely plausible, fed straight into `grow`.
(`cartalith-assets` milestone 3 hit the same trap from the other direction.) The
port routes `clamp` through `js_min`/`js_max`, goldens `wild_NaN` and
`chaos_NaN` pin it, and a test carries the `assert_ne!`-style device with the
reason written out.

`f64::clamp` would have agreed on every reachable input (it propagates NaN), but
it panics when `min > max` where the reference returns `lo`. **One documented,
unreachable divergence remains**: `Math.min(+0,-0)` is `-0` and
`Math.max(+0,-0)` is `+0`, where the comparison form returns whichever operand
`<` lands on. Only two of the eleven clamps have a zero bound, and neither can
reach a `-0` argument (`0.10*(2-w)` is `-0` only if `2-w` is, which subtracting
two finite doubles never produces; `deadEndBias+(w-1)*0.15` is `+0` at `w == 1`).
It is why two mutations survive, below.

#### Findings in the data

What reading and porting this milestone found (reference quirks kept for parity, ranges, constants and why, the data tables). Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

#### Mutation testing: 120 mutations, 114 dead, 4 survivors, 2 killed by the compiler

Done-milestone verification narration (golden diff counts, mutation tallies, survivors and the invariant each rests on). The rules it taught are kept under "Verification convention for this subsystem" below. Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

#### Golden verification

Done-milestone verification narration (golden diff counts, mutation tallies, survivors and the invariant each rests on). The rules it taught are kept under "Verification convention for this subsystem" below. Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

#### Corrections to later milestones

Done-milestone verification narration (golden diff counts, mutation tallies, survivors and the invariant each rests on). The rules it taught are kept under "Verification convention for this subsystem" below. Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

### Milestone 5 — the site model

Reference lines 28549-28741 (`shoreFromMask` from 28557). `shoreFromMask`,
`buildSite`, `terrainSuitability`. Module `site`.

#### `Math.exp`, the second libm divergence

The first golden run failed on one probe of one site, one ulp out — as milestone
1's first `dist_pt_seg` failed on `hypot`. FDLIBM's `__ieee754_exp` promises
under one ulp, not correct rounding. **One measured special case, reported
rather than explained:** across 244,000 arguments (240,000 random, every half-
and quarter-integer to ±20, and `1.0` at ±1 and ±2 ulp), V8 and FDLIBM agree
everywhere **except exactly `x == 1.0`**, where V8 returns the correctly-rounded
`e` and FDLIBM one ulp above it. Unreachable from the site model, whose `exp`
arguments are `-(d²)/(2σ²)`, never positive.

**`rng::logn` moved to `js_exp` here.** It has **five call sites** — 29524 in
`grow`, 30242 and 30288 in `buildParcels`, 30523-30524 in `buildBuildings` — so
every frontage width, plot depth and building dimension is drawn through it. The
next direct `Math.exp` is `logisticRamp`'s `1/(1+Math.exp(...))` (line 29392,
milestone 7).

#### Findings

1. **`buildSite` is two sites wearing one name, and which is live is decided per
   *field*.** A real water mask with no river centreline still runs the
   synthetic hills; a real heightfield with no water context still invents a
   synthetic channel. The port carries `Option<WaterCtx>`/`Option<TerrainCtx>`
   rather than one source enum, which would lie about the mixed cases the host
   produces. Four goldens are mixed on purpose.
2. **`kind` is not a closed vocabulary.** `kind = kind || 'river'` defaults only
   the falsy case; an unrecognised string falls through to the **coastline**
   branch while being returned verbatim — and milestone 9 compares
   `site.kind === 'coast'` directly (lines 29061, 29081), so an unknown kind and
   a real coast are different sites. `kind` stays a `String`. Pinned by `atoll`,
   which shares a seed with `coast` and produces a byte-identical shoreline under
   another name.
3. **A river path needs two points to make a site river-bound** (Ruling N,
   2026-09-20, which names this as the render half of the settlement
   river-binding defect). `build_site` reads `WaterCtx::has_real_river_path` —
   the predicate its own geometry branch and `cartalith_civ::um_water_ctx`
   already applied — for both `rk` and `real_river`. `pathOfOne`/`pathEmpty` are
   deliberately re-baselined: `golden_build_site` skips exactly those two
   (failing if either name stops existing) and
   `a_short_river_path_now_draws_as_no_river_at_all` asserts the new behaviour.
   No production world reaches the case: `um_water_ctx` assigns `river_path`
   only inside its own `hi - lo + 1 >= 2` guard. *(Superseded 2026-09-20: the
   reference's `!!W.riverPath` truthiness, under which an empty or one-point
   path made a site river-like. Do not restore it.)*
4. **A bay draws one fewer number than a coast.** The coastline branch draws its
   harbour abscissa only when the site is not a bay (a bay reuses its indent
   centre), so `bay` consumes 31 site-substream draws and `coast` 32, and their
   `routeEnds` diverge. `bay` and `coast` share seed 5 on purpose, and a test
   advances a fresh stream by hand through the whole budget (12 hills, the
   branch's own, then 3 or 4 endpoints) and rebuilds the endpoints.
5. **One mask, two truthiness tests.** `shoreFromMask` takes any non-zero cell
   as water; `isWater` tests `=== 1`. A cell holding `2` is water to the tracer
   and land to the query. Reproduced — golden `maskTwo`.
6. **`shoreFromMask`'s principal axis can collapse to `(0, 0)`.** One water cell
   in a 5 × 5 land field leaves four shore points with an isotropic scatter:
   `sxy == 0`, `l1 - sxx == 0` and `l1 - syy == 0`, so the fallback eigenvector
   is degenerate too, the `|| 1` on the axis length fires, every projection is
   zero, and the stable sort returns row-major order.
7. **The fallback eigenvector is ordinary.** With `sxy == 0` and `sxx > syy`,
   `(sxy, l1-sxx)` is `(0, 0)` on every symmetric coast. It is unobservable
   unless the shore has points in **two** rows (sorting a row-major list by y is
   the identity); `twoRowShore` is the fixture that sees it.
8. **Out of bounds is `undefined`, not a panic**, reached three ways: a NaN
   probe coordinate, a `dt` array shorter than its mask, and a terrain raster
   with `mw < 2`. All become `f64::NAN` here (goldens `shortDt`,
   `terrainShortGrid`, `terrainOneColumn`) — the deliberate divergence taken
   **the other way** from milestone 3's panic: quiet here because the case can
   happen.
9. **`bankSide` never returns 0.** `Math.sign(x) || 1` sends a point on the
   centreline, a `-0` and a NaN cross product to `+1`. `grow`'s bridgehead rule
   and `buildWall`'s far-bank test read it, so that definite answer is
   load-bearing. Swept over every vertex of every golden site.
10. **The bridge index starts at `-1`, and `Math.max(0, bi)` alone places the
    bridge when no slope ever compares.** An all-NaN heightfield never satisfies
    `s < bs`, so the bridge lands on `river[0]`; `terrainAllNaN` exists for it.
11. **The three analytic hills are drawn even when a real heightfield makes them
    dead** — twelve draws nothing reads, but twelve *positions* in the site
    substream. Skipping them on the real-terrain path would move every route
    endpoint.
12. **`waterPoly` is empty on two of the four paths** (landlocked, and coastal
    with real water), and nothing in block 4 reads it — only `generate()`'s
    return object (line 31081), i.e. the renderer. It is not the town's water.
13. **Six `||` defaults; only the NaN arm ever bites:** `riverWidthM || 20`,
    `riverOrder || 0`, `seaLakeCells || 0`, `hMax || 0`, `hMin || 0`, and
    `terrainSuitability`'s `site.riverW || 0`. A `0` width becomes 20
    (`widthFallbackZero`); a NaN Strahler order becomes 0 (`orderNaN`).

#### Golden verification

Done-milestone verification narration (golden diff counts, mutation tallies, survivors and the invariant each rests on). The rules it taught are kept under "Verification convention for this subsystem" below. Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

#### Mutation testing

Done-milestone verification narration (golden diff counts, mutation tallies, survivors and the invariant each rests on). The rules it taught are kept under "Verification convention for this subsystem" below. Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

#### Corrections to later milestones

Done-milestone verification narration (golden diff counts, mutation tallies, survivors and the invariant each rests on). The rules it taught are kept under "Verification convention for this subsystem" below. Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

### Milestone 6 — anchors and primary routes

Reference lines 28743-28833 (`placeAnchors` from 28744). `placeAnchors`,
`buildPrimaries`, `buildPrimariesFromPaths`. Module `routes`. The first
milestone to produce a real street graph end to end, so the first whose golden
is a whole-subsystem artefact.

#### `Math.sin`, `Math.cos`, `Math.log` — measured before trusting

Milestones 1 and 5 found their libm divergences **after** a golden failed; this
one measured first (numbers in "The V8 libm bill"), which is why every scenario
matched on its first run. `Math.sin` and `Math.cos` are the third and fourth
most-used functions in block 4 (27 and 26 call sites, after `Math.min`/`max`),
and `placeAnchors` calls both on each of its 400 candidates.

`rng::norm` moved to `js_log`/`js_cos` here. It is the highest-leverage function
in the subsystem — `logn` sits on it.

**One branch is deliberately not ported, and says so.** For
`|x| >= 2^19 · π/2` (~8.2e5) FDLIBM switches to Payne-Hanek reduction
(`__kernel_rem_pio2`, a hundred-odd lines of multi-precision arithmetic over a
66-word table). Every trig argument here is built from `range(-PI, 0)`,
`i/n * 2PI`, an `atan2` result or a bearing, none of which leaves `[-4π, 4π]`,
so the branch would be dead code with a real chance of being silently wrong.
`js_sin`/`js_cos` hand off to the platform libm above the threshold, a test
asserts they do, and the doc comment names it as the one unreproduced input
class.

#### Findings

What reading and porting this milestone found (reference quirks kept for parity, ranges, constants and why, the data tables). Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

#### Golden verification

Done-milestone verification narration (golden diff counts, mutation tallies, survivors and the invariant each rests on). The rules it taught are kept under "Verification convention for this subsystem" below. Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

#### Mutation testing

Done-milestone verification narration (golden diff counts, mutation tallies, survivors and the invariant each rests on). The rules it taught are kept under "Verification convention for this subsystem" below. Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

#### Corrections to later milestones

Done-milestone verification narration (golden diff counts, mutation tallies, survivors and the invariant each rests on). The rules it taught are kept under "Verification convention for this subsystem" below. Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

### Milestone 7 — organic growth

Reference lines 29384-29630 (`logisticRamp` from 29390; 29384-29389 is its doc
comment, which flags `k = 6.5` as tuned rather than measured).
`logisticRamp`, `estimateCarryingCapacity`, `wallOccupancy`, `grow`,
`supersedeWall`. Module `growth`. Its golden is a **per-epoch** graph hash, not
a single end-state hash, as the plan asked; it carries the total street length
placed, a per-epoch trace of the whole graph, every node and edge, a hash of
every provenance string, the spatial index, every `buildWall` call and every
supersession record.

#### What this milestone ported that belongs to later ones

`grow` calls `buildWall` (line 29748, milestone 10), `ringCrossings` (line
29631, milestone 10) and `distToLine` (line 28971, milestone 9). The last two
(six and three lines) are here as `ring_crossings` and `dist_to_line`, and
milestones 9 and 10 read them from `growth`.

`buildWall` arrives as a **`WallBuilder` trait object**, which is what made the
rest testable: the capture stubs the reference's own `buildWall` by one anchored
insertion, so both sides run the same no-op recorder and every branch that
*leads* to a wall — the fire epoch, the M-GRW-2b age gate, the M-GRW-2a
occupancy gate, the generation cap, the supersession — is golden-verified.
**What the stub changes:** it never writes `wallState.ring` or advances
`wallState.epoch`, so (a) a run starting at `ring: null` cannot reach
supersession, which is why the supersession fixtures **preset** a ring; and (b)
the age gate is measured from the initial epoch for every generation instead of
being re-armed by each circuit, which is why `genSupersede` supersedes twice in
successive epochs. Identical on both sides, so parity-neutral.

`WallState` holds all nine fields `buildWall` writes (`waterWalls`, `spurs`,
`spansWater`, `style`, `prov`, `fort`, `centroid`, `terrainDeflected`,
`_waterClosure`) and `WallGeneration` the six `supersedeWall` copies into its
history record (correction 5).

#### Findings

What reading and porting this milestone found (reference quirks kept for parity, ranges, constants and why, the data tables). Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

#### Golden verification

Done-milestone verification narration (golden diff counts, mutation tallies, survivors and the invariant each rests on). The rules it taught are kept under "Verification convention for this subsystem" below. Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

#### Two rounds of fixtures lost to one lesson

Done-milestone verification narration (golden diff counts, mutation tallies, survivors and the invariant each rests on). The rules it taught are kept under "Verification convention for this subsystem" below. Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

#### Round 2: twelve fixtures, and seven survivors turned into assertions

Done-milestone verification narration (golden diff counts, mutation tallies, survivors and the invariant each rests on). The rules it taught are kept under "Verification convention for this subsystem" below. Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

#### Mutation testing

Done-milestone verification narration (golden diff counts, mutation tallies, survivors and the invariant each rests on). The rules it taught are kept under "Verification convention for this subsystem" below. Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

#### Corrections to later milestones

Done-milestone verification narration (golden diff counts, mutation tallies, survivors and the invariant each rests on). The rules it taught are kept under "Verification convention for this subsystem" below. Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

### Milestone 8 — radial (Venus) streets and waterway

Reference lines 28835-28939 (`buildRadialStreets` from 28844, `buildWaterway`
from 28928). Module `radial`. `buildPlaza`, which sits between them in the
reference, is milestone 8a.

The second planning mode: `generate()` forks on `profile.planning` (line
31011); `'radial'` calls `buildRadialStreets` once — concentric rings, twelve
spokes off a central hub, twelve cross-spokes in the outer band — and **never
calls `grow`**; the ordinary face detector then turns ring × spoke crossings
into annular-wedge blocks. `buildWaterway` is a closed decorative canal outside
the outermost built ring, where nothing is built. Every ring radius is modulated
by two summed sines (amplitude 5.5%, too small for consecutive rings to cross)
and every spoke angle jittered ±0.045 rad — the reference's own post-review
softening. `stream(seed, 'radial-organic')` takes exactly **28** draws, none
conditional: the per-spoke draw is taken **before** `landSeg` decides whether
that spoke is laid. This port gives radial towns the wall lots and faubourg
under Ruling AA (see "Beyond the reference").

### Milestone 8a — the plaza

Reference lines 28941-28965. `buildPlaza` alone. Module `plaza`. Split out of
milestone 8 because `buildPlaza` runs on **both** branches of `generate()`
(lines 31018 and 31024) while the rest of milestone 8 serves the radial branch.
It is the difference between a town with an open market square and a town with
a block platted over its own anchor.

#### Where it runs is part of the port

On the organic branch `generate()` calls it **between the primaries and
`grow`**, so the town accretes around the square; on the radial branch it is the
branch's last call, **after** `buildWall` (line 31018). Putting it after `grow`
still produces a plaza and produces a different town.

#### Nothing new was built for it

`distPtSeg`, `V.norm`/`lerp`/`rot90`, `polyCentroid` and `addStreet` are
milestones 1-2; `stream`/`range` milestone 1; `site.riverDist` milestone 5.
`stream(seed, 'plaza')` is its own substream taking exactly two draws, so this
stage **cannot** perturb any other milestone's sequence.

#### The mutation sweep, and why its survivors were closable

Done-milestone verification narration (golden diff counts, mutation tallies, survivors and the invariant each rests on). The rules it taught are kept under "Verification convention for this subsystem" below. Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

#### Findings

What reading and porting this milestone found (reference quirks kept for parity, ranges, constants and why, the data tables). Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

#### Corrections to later milestones

Done-milestone verification narration (golden diff counts, mutation tallies, survivors and the invariant each rests on). The rules it taught are kept under "Verification convention for this subsystem" below. Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

### Milestone 9 — water infrastructure

Reference lines 28967-29154 (`distToLine` from 28971). `distToLine` (already
`growth::dist_to_line`, milestone 7), `buildHarbour`, `addRiverBridges`,
`detectRiverCrossings`. Module `water`. Quays, back streets, herringbone stubs,
the harbour road, piers, the breakwater mole and three harbour-defence
repertoires; bridges, fords, and the navigability guards that invalidate a
harbour on a stream too small to carry one.

- **`detectRiverCrossings` must run after every pass that can kill an edge** —
  `removeWaterCrossings` (line 31030), `privatizeAlleys` (31069) and
  `clearFortZone` (31072) — so a recorded bridge always has a live road on it
  (the reference's own comment at 31073-31075). This constrains runtime order
  (milestone 16's), not porting order.
- **`addRiverBridges` returns immediately on `site.usesRealWater`**, so the two
  crossing functions are never both active on one town.
- **`site.kind === 'coast'` is compared as a string twice** (lines 29061,
  29081) — whether a mole is built, and `'molefort'` as the `auto` defence.
  `rk` (`'river'`/`'riverthrough'`) is a different string test, not
  `Site::river_like`.
- `buildHarbour` writes `site.harbourInvalid` and `detectRiverCrossings`
  `site.bridges`/`site.ford`; nothing in block 4 reads them, so the port returns
  them as values (`HarbourOutcome`, `Crossings`) and `Site` stays immutable.

`water.rs`'s header records the `'harbour'` substream's draw order, including its
two conditional draws.

### Milestone 10 — fortification

Reference lines 29631-30032 (the `wall + gates` header at 29638). Nine
functions: `ringCrossings` (already `growth::ring_crossings`), `convexHull`
(already `geom::convex_hull`, milestone 1), `densifyLoop`, `nearestIdx`,
`cornerCut`, `townBank`, `builtMassHull`, `buildWall`, `applyStarFort`. Module
`fortify`. The largest single milestone: curtain tracing round the built-mass
hull, gates where primary routes cross it, wet/dry ditches, and the bastioned
trace.

- `builtMassHull` reads `Graph::from_paths` (milestone 2, finding 2).
- The `'ringroad'` street class arrived a milestone early, from
  `supersedeWall` (milestone 7).
- `cornerCut` is the subsystem's only `Math.acos` call site and feeds a
  threshold, so it uses `js_acos`.
- `WallState`/`WallGeneration`: milestone 7, correction 5.

`fortify/tests.rs`'s header records the fixtures and what each exists for.

#### Mutation testing: 225 mutations, 188 dead, 19 equivalent, 18 open (2026-09-24)

Done-milestone verification narration (golden diff counts, mutation tallies, survivors and the invariant each rests on). The rules it taught are kept under "Verification convention for this subsystem" below. Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

### Milestone 11 — graph cleanup passes

Reference lines 30034-30190 (the `clearFortZone` header comment; `_killEdge`
from 30038). `_killEdge`, `pruneLargest`, `removeWaterCrossings`,
`privatizeAlleys`, `clearFortZone`, `lanePass`. Module `cleanup`.

- **The ordering is load-bearing and is the reference's.**
  `removeWaterCrossings` and `clearFortZone` each end by calling `pruneLargest`
  themselves; the second water sweep must see the first's kills; and
  `detectRiverCrossings` runs after all of them (milestone 9). Written as the
  reference writes it.
- **`_killEdge` guards its `adj` splice; `splitEdge` does not** (milestone 2,
  finding 3). **Do not unify them.**
- **`_killEdge` does not unindex**, so a dead edge stays in the spatial grid and
  is filtered by `e.alive` in `nearestNode`/`addStreet` — which matters to
  `lanePass`, laying streets into a graph these passes have thinned.
- **`_killEdge` is the first writer that removes an edge id from `adj` without
  tombstoning through `splitEdge`**, so from here the `alive` filters milestone
  7 proved dead are live.

### Milestone 12 — blocks and parcels

Reference lines 30192-30342 (`buildBlocks` from 30193). `buildBlocks`,
`buildParcels`. Module `blocks`. The first stage whose output is building-sized.

Built out of dependency order, for a reason worth keeping: a street graph has
nothing discrete in it for a renderer to fill, and parcels are the smallest
stage that produces such shapes; every primitive both functions need was
already built and golden-tested at milestones 1-2 (`ensureCCW`, `insetPoly`,
`polyCentroid`, `pointInPoly`, `polyArea`, `polySelfIntersects`, `segInt`,
`edgeBetween`, `extractFaces`, and the `logn`/`chance`/`range` draws). That was
smaller than inventing a Voronoi or straight-skeleton subdivision to fake the
same shapes, and it is the reference's own algorithm. `buildBlocks` skips
`extractFaces`' outer face on milestone 2's first-index-wins tie-break, and
`hashModel` cannot take a partial model, so the golden dumps state directly.

**`Parcel::tone` is this port's own field**, a stable 0..1 scalar a renderer
varies rooftop brightness and saturation with. It is drawn from a **separate**
substream (`'roof-tone'`), never from the per-block `'parcels/…'` stream the
geometry comes out of: one extra draw there would shift every later frontage
and the parcels would stop matching the reference.

**Verification.** Golden, on milestones 2 and 7's terms: five scenarios, ~5,400
parcels, compared by a hash over the complete state (both polygons, face ids,
edge distances, every parcel field) plus written-out anchors. Every constant
was then mutated by one unit: ten were caught, and three survivors were real
coverage holes:

1. **The 2000 m probe ray survived**, because the fixtures' blocks were far
   deeper than the 14-46 m plot depth, so `min(t_min*0.42, depthTarget*1.35)`
   was always won by the depth term and the ray-cast caps never bound.
   `narrow_rows` (~30 m rows) closed it.
2. **`depthTarget*1.35`, the 120 m² floor and the 0.97 area-conservation trim
   survived**, because rectangular faces produce no acute vertices, no slivers
   and no over-filled block. `wedges` (diagonal cuts) closed the first.
3. **The 120 m² floor cannot be reached by a clean street lay** — measured, not
   assumed. `attach_point`'s `SNAP` is 11 m, so any two nodes closer than that
   merge, and an ~11 m cell (the only rectangle near 120 m²) collapses before
   `extract_faces` sees it. The floor guards the slivers `splitEdge` and
   crossing resolution can produce; `lanePass` (milestone 11) is the first stage
   that could produce one, and the place to revisit it.

The 140,000 m² ceiling is pinned by its own boundary test. The 7 m minimum
frontage, 4 m minimum depth, `riverW/2 + 1` wet margin and 0.97 trim are pinned
by the hash for every value the fixtures produce but not at their own boundaries
— `blocks/tests.rs` says so in its header.

**Later source-engine changes to `buildParcels`**: `RC_ENGINE_CHANGES.md` §6r.5
(the frontage-grant retry loop has no upper bound and hangs at low
`frontageWidthVariance`) and §6s.1-§6s.4 (the ward sets the plot grain; the
water test samples only a lot's four corners).

### Milestone 13 — districts and buildings

Reference lines 30344-30682 (`assignDistricts` from 30345). `assignDistricts`,
`bmap`, `rectPoly`, `buildBuildings`, `_rectPts`, `_peristyle`,
`buildFaithSites`. Module `districts`. Building grammars (burgage,
venus-mixed), the terrain-suitability building gate, churches and temples.

- The reference mutates its parcels in place (`district`, `provDistrict`,
  `suitability`, `empty`, `unsuitable`, `built`, `churchyard`); here those seven
  fields live on `Lot`, which borrows the milestone-12 `Parcel`.
  `assignDistricts` produces the `Lot` list.
- **`oreBearing` is a nullable angle in radians** (`_umOreBearing`, line 22613,
  returns `Math.atan2(by,bx) - orient` or `null`), and the ore-yard rule scores
  parcels by projection onto it. `site::Economy::ore_bearing` is declared `bool`,
  so the bearing travels as its own parameter (`GenOpts::ore_bearing`) until
  that field is corrected.
- `assignDistricts` and `buildFaithSites` read one field of `buildHarbour`'s
  return, `quay`, and take it as `Option<&[Vec2]>`; an empty quay is still a
  harbour (milestone 7, finding 10).

**Later source-engine changes here**: `RC_ENGINE_CHANGES.md` §6p (two site
vectors and the industry siting that consumes them), §6q (a `status` gradient on
every parcel) and §6s.1 (one ward classifier shared with `buildParcels`).

### Milestone 14 — amenities

Reference lines 29156-29382 (`buildMarkets` from 29160; `GAMES_SPEC` at 29263 is
inside the range). `buildMarkets`, `buildCivic`, `orientedRect`,
`gamesShapeAt`, `buildGames`. Module `amenities`. Rank-scaled specialised markets
(M-AMEN-1), the civic hall (M-ADMIN) and the population-gated games site
(M-GAMES), honestly omitted where nothing fits.

- Three arguments are narrowed to what the reference reads, and the two it
  mutates come back as reports: `build_markets` takes centroid lists and returns
  index lists (`Markets`) rather than setting `par.cleared` and splicing
  buildings; `buildGames` reads only `p.poly` and `wallState.ring`.
- `buildCivic`'s `anchors` argument is dead in the reference and absent here.
- `buildCivic`'s rank scaling (line 29211) is block 4's only `Math.log10`
  (`js_log10`).

### Milestone 15 — hinterland, decay, details, metrics

Reference lines 30684-30928 (the `details:` header and `FARM_SPEC` table at
30684-30710; `crossesStreet` from 30711). `crossesStreet`, `stripFields`,
`ringFields`, `buildFarmland`, `applyDecay`, `buildDetails`, `computeMetrics`,
and `FARM_SPEC`. Module `hinterland`.

- `buildFarmland` dispatches on the culture's `FARM_SPEC.pattern` (medieval
  strips, Venus rings); `crossesStreet` is the guard both share.
- `buildDetails`' `wallState` and `maxRF`, and `stripFields`' `rng`, are never
  read by the reference; dropped. (`buildFarmland` still *creates* the stream
  `stripFields` ignores — creating a substream is unobservable.)
- `applyDecay` returns index lists instead of writing `ruined`, as milestone 14
  does for markets.
- **`p.churchyard` is unreachable at the reference's own call site**:
  `generate()` calls `applyDecay` at line 31035, five lines before
  `buildFaithSites` (31040), the only function that sets it. Ported anyway,
  because `apply_decay` is a function, not a call site, and tested directly.

**Later source-engine change here**: `RC_ENGINE_CHANGES.md` §8.2, v2.68 —
`buildFarmland`'s `field`/`pasture` polygons were never drawn by the reference.
Assert that every detail kind the generator can emit reaches the renderer,
derived from a real town rather than a hand-written list; and do not build the
furrow hatching the row says a port should not make.

### Milestone 16 — `generate()` orchestration + `hashModel`

Reference lines 30930-31094 (`generate` 30931-31084; `hashModel` 31086-31094).
Module `generate`. The payoff: with every stage ported, this port's `hashModel`
is compared against the reference's over a matrix of seeds, cultures, site
kinds and population targets — the whole-subsystem golden the reference wrote
for exactly this. `hashModel` is checked **last**, because it rounds coordinates
to the centimetre and is the least informative failure; counts, histograms and
branch choices fail first.

- **Two orderings are not interchangeable**: `detectRiverCrossings` after every
  edge-killing pass (milestone 9), and `buildPlaza` in two positions (milestone
  8a).
- **`profile.noWalls` does not exist.** Line 30955 is
  `const walls = opts.walls !== false && !profile.noWalls`, and `noWalls`
  appears in the whole reference exactly twice — that line and the comment above
  it. No profile defines it, so the term is inert and `CultureProfile` has no
  such field.
- Four stages were ported as reporting functions (`build_markets`,
  `apply_decay`, `clear_fort_zone`, `detect_river_crossings`), and `generate()`
  applies their reports; `generate.rs`'s header tables how.
- The capture harness is `cartalith-native/tools/um_capture.js` — see
  "Verification convention" for why it had to be reconstructed.

This port's own stages (wall lots, courtyard rings, citadel) are in
`generate()` too — see "Beyond the reference".

### Milestone 17 — the civ adapter

Block 2, reference lines 22036-22962. The 20 pure functions of the `_um*`
adapter: `_umSiteBoxKm`, `_umWaterNearKm`, `_umWaterReachKm`,
`_umSiteKindFromTerrain`, `_umInferAge`, `_umWallSpec`, `_umInferWalls`,
`_umHarbourScale`, `_umPt`, `_umRayBoxExit`, `_umTerrainOrient`,
`_umWayBearingFrom`, `_umRouteEnds`, `_umPrimaryPaths`, `_umWaterCtx`,
`_umTerrainCtx`, `_umSiteProfile`, `_umOreBearing`, `_umPlaceContext`,
`_umCacheKey`. The only piece that needs `cartalith-civ`, `cartalith-hydrology`
and `cartalith-terrain`, so it lives **outside** `cartalith-urban`, in
`cartalith-civ::urban_adapter`, and the engine crate stays dependency-light.

- `_umWallSpec` and `_umInferWalls` live in `cartalith-civ::military`, because
  their first real consumer was the faction aggregates' fortified fraction; the
  adapter calls them from there.
- `_umPt` is a JS `[x,y]`-vs-`{x,y}` normaliser with no port target: `Way::pts`
  is typed.
- `_umCacheKey` is pure but keys only the LRU "Out of scope for every milestone"
  excludes.

**Settlement data the reference reads**: `p.specialisation` (→ `opts.economy`,
thence districts and details) and `p.traits` (→ `fortified`) reach the adapter
through `PlaceOverrides` (`specialisation`, `fortified_trait`), written by the
place editor into `cartalith-godot`'s `civ_roster_bridge::PlaceExtrasTable`.
Absent, the fallback is the reference's own — `economy: null`,
`fortified: false` — exactly the reference running on a world where nobody set
them. `civFactionCulture[p.faction]` has no counterpart (this port has no
faction-culture table), so a town is `medieval` unless its own town plan says
otherwise (Ruling J).

### Milestone 17a — the adapter and the first consumer

Out of dependency order on purpose. `archive/PARITY_AUDIT.md` §3.4 found 4,516 lines of
golden-tested engine across milestones 1-7 with **zero consumers**, because this
document's old "don't wire in what nothing calls" rule had held for so long that
the largest subsystem was also the least visible. *(That rule was superseded on
2026-08-23.)*

**The shape:**

- **`cartalith-civ::urban_adapter`** — `um_place_context(_with)` builds an
  `UrbanContext` from a settlement; `run_layout(ctx, rules)` builds
  `cartalith_urban::GenOpts` from it and calls `cartalith_urban::generate`. It
  runs **no stage of its own, in no order of its own**: every stage and its order
  is milestone 16's. `settlement_layout(_with)` is the one call a caller needs.
  *(Until 2026-09-02 `run_layout` ran a hand-ordered subset of `generate()` that
  skipped `buildHarbour`, `addRiverBridges`, `lanePass` and
  `removeWaterCrossings`, and so platted blocks off a graph the reference never
  hands `buildBlocks`. A second pipeline beside a verified one does not stay
  equivalent to it; do not reintroduce one.)*
- **`cartalith-godot::urban_bridge::urban_layouts(indices)`** — the batched
  entry point.
- **The consumers**: the City Viewer (`shell/city_viewer_window.gd`) and the
  map's deep-zoom town layer (`map_overlay.gd`), both drawn by
  `shell/urban_layout_draw.gd`.
- **`compute_civilisation()` never calls this subsystem.** A town is generated
  on demand, per settlement, never as a generation stage.

**Two deliberate deviations:**

1. **`traceRiverPolylines` is hoisted out of `_umWaterCtx`.** The reference calls
   it per settlement — a full-grid walk — and pays for that with the LRU this
   document rules out. The bridge traces once per batch
   (`urban_bridge::traced_river_polys`, shared by `urban_layouts` and
   `settlement_diagnostics`). The call and its result are unchanged.
2. **The map's reveal gate is `_umLayoutAlpha`'s own crossfade band**, 24 km →
   10 km of map-area span, ported verbatim as `map_overlay.gd`'s
   `_urban_layout_alpha`, with `URBAN_MIN_BOX_PX` (16 px) kept underneath as a
   floor so a narrow map area never draws a sub-pixel town. *(Superseded
   2026-08-24: a site-box-in-screen-pixels gate, adopted while the camera
   clamped at a zoom that could not reach a 24 km span. Measured, it first fired
   at a 47 km span on a 16 px speck; do not restore it.)*

**Block 2 is golden-verified too, and the recorded reason it could not be was
wrong.** The blocker read that `_um*` runs inside the host's full civ scope
(`field`, `flowField`, `civWays`, `state`, `_riverNet`, `currentWaterBodies`)
while the harness slices block 4 only. `cartalith-native/tools/um_block2_capture.js`
evaluates all four of the reference's `<script>` blocks in a bare `vm` context,
in the browser's order, with one self-similar `Proxy` standing in for the DOM;
its fixtures are `crates/cartalith-civ/tests/civ_it/golden_parity_urban_adapter.rs`. It
found two port defects the synthetic-field unit tests had not: `slope_at` on
`f64::hypot` where the reference uses `Math.hypot`, and `um_site_profile`
clamping the resource-context centre where the reference passes the raw point.
`urban_adapter.rs`'s header states which `_um*` functions that golden covers.

---

## Beyond the reference: owner-ruled additions

None of these has an ancestor in v2.10 or v2.11. Under `DECISIONS.md` §7p each
is the standard, not a divergence to undo. Every golden one of them moved is
disclosed case by case beside the test that moved — `generate/tests/golden.rs`'s
header for the whole town, `site/tests.rs`'s for Ruling N.

| Addition | Where | Ruling | What it is |
|---|---|---|---|
| Host-set generation rules | `urban_adapter::run_layout(ctx, rules)`; `shell/generation_rules_window.gd` | none — the Settlement Editor design canvas, artboard `1h` | The reference's host never set `opts.rules` (`RC_ENGINE_CHANGES.md` §6r.1). Here a world-level active rule set reaches `GenOpts::rules` as `Rules::to_patch()`, a fully populated patch; `None` is exactly `DEFAULT_RULES`, which every golden is pinned to. The window's two sliders call the real `apply_wildness`/`apply_plot_chaos` |
| Walled market-town rule set | `rules::MARKET_TOWN_RULES` in `RULES_PRESETS` | H | Shaped on the owner's plan. A `Rules` preset, not a third `CultureProfile`: every knob the plan needs is on `Rules`, and `amenities::games_spec` keys on the profile id, so a new id would silently take Venus's games table |
| Per-settlement town plan | `PlaceOverrides::{culture, variant}` and a per-settlement `rules_preset`, set from the City Viewer's *Town plan* | J | A settlement's culture profile, and its rule set: the world's active rules, `DEFAULT_RULES`, or a named preset. *Regenerate* sets a non-zero variant, which re-keys the position-derived seed |
| Wall lots and faubourg | `wallside::build_wall_lots`, after `buildParcels` on both planning branches | H; AA extends it to radial towns | Intramural lots backing onto the curtain's inner face, and a faubourg cluster against its outer face that `clearFortZone`'s rampart sweep exempts |
| Courtyard perimeter blocks | `courtyard::build_courtyard_rings`, after the wall lots, organic plan only | H; AD sites it | The outermost ring of dense blocks by market distance, re-platted as perimeter lots round an open court |
| Citadel | `citadel::build_citadel`, after the rampart sweep | I; AC sites it | A walled enclosure astride the curtain on its highest ground — towers, keep, court, inner gate and approach street — on organic towns with `pop_target >= CITADEL_MIN_POP` (10 000) and a curtain that is not a bastioned trace |
| Real river binding | `site::WaterCtx::has_real_river_path` | N | Milestone 5, finding 3 |

**Star forts** are the reference's own behaviour (Ruling I found them reachable,
not missing): the place editor's `fortified` trait reaches `GenOpts::fortified`,
and `generate()` grants the bastioned trace to a walled town on the `organic`
gate scheme with `pop_target >= FORT_MIN` (2 500).

### Mutation testing: `courtyard.rs` and `wallside.rs` (2026-09-24)

Mutation sweeps of `courtyard.rs` (59 mutations, 54 dead, 4 equivalent, 1 open) and `wallside.rs` (161 mutations, 153 dead, 6 equivalent, 1 open, 1 build error): every survivor is an equivalent mutant or a recorded open line. Cut 2026-11-29 (Ruling IG); the full text is in `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` under the same heading.

## Out of scope for every milestone

- **`_umDrawLayout`, `_umDrawLayoutPreview`, `_umLayoutAlpha`** (block 2), the
  City Viewer renderer that follows them (`_cv*`, from line 22964), and the
  block-1 LOD hook at lines 15603-15610 — canvas rendering and zoom crossfade.
  Not engine port targets: the shell draws towns (`shell/urban_layout_draw.gd`)
  and gates the map layer with `_umLayoutAlpha`'s band (milestone 17a).
- **`_umModelCache`, `_umCacheKey`, `_umScheduleGenStep`, `_umCacheEvict`,
  `_umModelFor`, `_umModelForNow`** — an LRU plus a one-per-frame
  `setTimeout(…,0)` queue, a workaround for the browser's single thread, not
  transliterated. The shell's replacement: `map_overlay.gd` requests at most
  `URBAN_BATCH_MAX` uncached towns per frame (24, the reference's
  `_UM_MODEL_CACHE_MAX`) and keeps one layout per settlement index. A cache of
  generated layouts must be invalidated by every input, the rules included
  (`RC_ENGINE_CHANGES.md` §6r.2).
- **The removed 17 culture profiles.** Documented upstream as history (the
  source repo's `urban-morphology/docs/07-culture-architecture.md` §3.10 — one
  of nine UME design documents under `Cartalith_RC`'s `urban-morphology/docs/`,
  **not vendored here**, unlike `docs/`) after a post-launch pass found them
  visually indistinguishable. Only `medieval` and `venus` are live and ported.
- **`buildGridStreets` and the palimpsest planning mode** — removed upstream,
  with no live caller.

## Verification convention for this subsystem

### The harness

Slice reference lines **28167-31103 as one contiguous block**, plus line 2291
(`mulberry32`, which block 4 deliberately does not define), and evaluate them in
a bare Node `vm.runInContext` with no DOM. Four assertions, all live:

1. **a block-comment balance scan on both boundaries**, with an orphan-close
   counter — Journey Planner milestone 4's design, adopted because an
   unterminated `/*` at a boundary silently swallows the rest of the slice;
2. **the slice's first line is block 4's header comment opening** (tightened
   from "the slice *contains* the `UME` IIFE header", which caught the
   one-line-late case only by luck);
3. **the slice ends at the `module.exports=UME;` export**;
4. **a negative control: block 4 must not define `mulberry32`** — the reason
   line 2291 is spliced in at all.

**The balance scan is necessary, not sufficient; keep the structural asserts.**
Run as a negative control:

| deliberately wrong slice | balance scan | structural asserts |
|---|---|---|
| ends inside a block comment | caught (depth 1) | caught |
| starts 3 lines into the header | caught (1 orphan `*/`) | caught |
| starts **1** line into the header | **not caught** — the header's prose contains `"Gen1's globals"`, and an apostrophe at depth 0 is read as a string delimiter that swallows the stray `*/` | caught |
| starts at the `<script>` tag | not caught | caught |
| ends one line early | not caught | caught |
| starts 7 lines early, swallowing the end of block 3 | not caught | caught |

**`const UME = …` is a lexical binding, not a property of the `vm` context's
global object**, so `ctx.UME` is `undefined` however well the slice ran — one of
the silently-empty-output incidents this project has shipped. Append
`globalThis.__UME = UME;` and assert a real object with a real `cityGen`.

**Exposing a function.** Where `_test` or the public export reaches it, the
expected values are the reference's own output. Where neither does (milestone 5
first), add it with **one anchored replacement of the `return {` line, asserted
to match exactly once**, and check the injected names are functions before
capturing anything; further anchored insertions (milestone 7's `buildWall` stub
and per-epoch observer) are likewise asserted exactly once. **The frozen file is
never written.** Rasters travel in the golden file, or — when too large — are
rebuilt from the same closed form and checked against the fnv1a of the
reference's own cells, so both sides provably run on identical inputs. Compare
bit for bit through `to_bits`, no tolerances; an fnv1a over an exact 64-bit dump
is a bit-for-bit statement, not a tolerance.

**Commit the capture script.** Milestones 1-15's scripts were thrown away and
survive only as prose in their `golden.rs` headers; milestone 16's
`cartalith-native/tools/um_capture.js` had to be reconstructed from those
headers, and is kept. So is block 2's `um_block2_capture.js`.

**Gate the capture on shape.** It refuses to write unless the output is
non-empty and the right shape — endpoints right, expected `null`s really `null`,
each discriminating fixture really discriminating — and the Rust side mirrors
the shape half as its own test, because `zip` stops at the shorter side and a
truncated `golden.rs` would otherwise pass. Three subsystems in this project
shipped a silently empty harness before this rule.

### A golden that passes is not a golden that tests anything

Every golden in milestones 3-8a and 12 matched the reference on its first run,
bar milestone 5's one `Math.exp` probe, and mutation testing is what showed how
little some of them tested. So: mutation-check every constant and comparator;
include at least one quantised or symmetric fixture beside the random ones; and
report every survivor with the invariant it rests on. **"Survived" and "cannot matter" are
different reports, and the second is a test** — an executable assertion of the
invariant. Use a **graded perturbation** (a large change to the same constant)
to show a constant is tested where a 37% nudge is simply below what the fixture
can express.

**Fixture rules, each from a sweep that needed it:**

- **Quantised inputs** (milestone 3). A continuous field never produces an exact
  tie, so a tie-break is invisible until the input is quantised.
- **Just-below-a-boundary inputs** (milestone 4). A quantised output — anything
  rounded, floored or bucketed — cannot see an input change smaller than half
  its step, so a constant inside a quantiser survives every small perturbation.
  Build fixtures just below each boundary as well as on it.
- **Build fixtures out of the geometry under test** (milestone 5). Masks uniform
  along one axis and probe grids of round fractions test almost nothing where
  the thresholds are metres wide; derive probes from the site's own polyline and
  ripple every mask.
- **Clear the coordinate's ulp** (milestone 6). A metre offset added to a large
  coordinate cannot express a one-ulp boundary.
- **Add fixtures; do not substitute them** (milestone 6). Replacing a fixture
  can lose a branch the old one reached — a sweep went 73 → 74 on a round meant
  to improve it. Re-run the full sweep after every fixture change.
- **Use the units the code reads** (milestone 7). A heightfield in metres makes
  every slope test reject; read the consumer before building the input.
- **A two-halved threshold needs a fixture that satisfies both halves**
  (milestone 7), and an invented shape usually satisfies neither; build it the
  way the engine would.
- **A continuous-comparison survivor is closable when one side of the comparison
  is a field the fixture can set** (milestone 8a).
- **A dozen hand-picked rows cannot test a bit-twiddling port** (milestone 6).
  Its first sweep left **63 survivors inside `js_sin`/`js_cos`/`js_log`** from a
  golden table built the way `js_exp`'s and `js_hypot`'s were — twelve rows
  cover twelve paths, not the branches. Pin a libm port with an FNV-1a **hash**
  over tens of thousands of results (24,000 sin, 24,000 cos, 30,000 log there),
  arguments drawn by the reference's own `mulberry32` so both sides evaluate the
  same points, with bands chosen to enter each branch on purpose — two of
  milestone 6's six trig bands exist only to reach `rem_pio2`'s second and third
  correction rounds, which no uniform band reaches.

### Mutation-harness rules, each from an incident

- **Stamp the file's mtime forward, and anchor patterns on code that cannot
  appear in prose** (milestone 3). A mutation written in the same second as the
  previous build was not rebuilt, and a pattern (`dl * 0.5 *`) matched inside a
  doc comment first — two false survivors.
- **Re-run every survivor in isolation** (milestone 4). A combined run reported
  34 survivors that all died individually: it had been reading a stale binary,
  most likely because a sibling fork was building in the same `target/`. A stale
  binary reports a healthy `N passed`, so a "did the tests run" gate cannot
  catch it — but add a parsed-count gate anyway, which catches a filter that
  silently matches nothing.
- **Give the sweep its own `CARGO_TARGET_DIR`** (milestone 6): zero false
  survivors across 600 mutations, where the shared directory produced 34.
- **Validate every structural pattern to match exactly once before the sweep**
  (milestone 5). A pattern matching zero times is otherwise counted as a kill.
- **Snapshot before writing anything; restore from the snapshot; re-run the
  suite as a post-sweep baseline; refuse to start while a lock file exists**
  (milestone 6). Two runners overlapped on one target directory: the first was
  killed mid-mutation, the second read the mutated file as its "original" and
  restored it to that, and `routes.rs` shipped `-(s * 5.61)` for `-(s * 4)`. A
  per-edit `finally` restores to whatever it read. Milestone 4's incident
  corrupts the *report*; this one corrupts the *source*.

### Range corrections

For anyone reading an older citation of this document's ranges. Every range the
plan first wrote needed correcting. **An end that runs too late
silently pulls in the next milestone's header; a start that is too late silently
omits a definition** — so check a range against the file before slicing, and
assert its boundaries in the capture.

| milestone | the plan said | the reference range | what was wrong |
|---|---|---|---|
| 2 | 28363-28513 | 28362-28511 | `edgeBetween` closes at 28511; 28513 is milestone 3's header |
| 3 | 28514-28556 | 28513-28547 | ran nine lines into milestone 5's site-model header |
| 4 | 28212-28289 | 28193-28280 | the start excluded `CULTURE_PROFILES`; the end ran into the `V` helpers |
| 5 | 28557-28742 | 28549-28741 | omitted the site-model header and `shoreFromMask`'s v0.98 note |
| 6 | 28744-28843 | 28743-28833 | ran ten lines into milestone 8's radial header |
| 7 | 29390-29630 | 29384-29630 | omitted `logisticRamp`'s doc comment |
| 8, with 8a | 28844-28970 | 28835-28939 and 28941-28965 | the start omitted the radial header; the end ran into the harbour header |
| 9 | 28971-29159 | 28967-29154 | ran five lines into milestone 14's header |
| 10 | 29631-30037 | 29631-30032 | ran into milestone 11's `clearFortZone` header |
| 11 | 30038-30192 | 30034-30190 | ran into milestone 12's blocks header |
| 12 | 30193-30344 | 30192-30342 | ran into milestone 13's districts header |
| 13 | 30345-30710 | 30344-30682 | ran 28 lines into milestone 15's header and `FARM_SPEC` |
| 14 | 29160-29389 | 29156-29382 | ran seven lines into `logisticRamp`'s doc comment |
| 15 | 30711-30930 | 30684-30928 | `FARM_SPEC` sat in milestone 13's claimed range; the end ran into 16's header |
| 16 | 30931-31086, plus `hashModel` | 30930-31094 | `generate` closes at 31084; 31086 is `hashModel`'s comment |
| 17 | ~22036-22960 | 22036-22962 | `_umDrawLayoutPreview` closes at 22962 |

Several module headers in `cartalith-urban` (`astar.rs`, `blocks.rs`,
`districts.rs`, `amenities.rs`, `hinterland.rs`, `water.rs`) quote the plan's
ranges from before this table.

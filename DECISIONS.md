# Decision log

> **Lean since 2026-11-29 (Ruling IG).** Every section number is unchanged (code cites `§7i`, `§7p` and the
> rest). Each keeps its decision and the reasons for it; measurement narratives, verification logs and the
> long §7p re-baseline entries are in `archive/DECISIONS_2026-11-29.md`.

Every major choice, what it beat, and why. Read the reasoning before revisiting
one — each was narrowed from real alternatives, not taken by default.
| # | Decision | Beat |
|---|---|---|
| 1 | Native rewrite | wrapping the HTML app (Tauri/Electron/Capacitor) |
| 2 | Rust engine | C/C++ |
| 3 | Godot shell via `gdext` | pure Rust (bevy, wgpu+winit) |
| 4 | 2D only for v1 (superseded for the 3D viewport by 4a) | 2D and 3D together |
| 4a | 3D vertex-mesh viewport approved, staged and gated; 2D stays the base (Ruling CS, 2026-10-19) | a vertex world; 3D held off indefinitely |
| 5 | Cloud session builds | local PC, or a hybrid |
| 6 | Personal/hobby bar | store distribution |
| 7 | Golden-value parity | independent correctness |
| 8 | Code in a new repository | code beside these docs |
| 9 | Godot version pinned at setup | a version pinned here |

## 1. Native rewrite, not a wrapped web app

Wrapping would cost almost nothing and reuse the whole tested engine. It was
rejected on the stated goal, not on merit: a wrapper still runs the same
Canvas2D/WebGL JS inside a webview, which is an installable icon rather than
different performance — and Android WebView GPU and touch behaviour is a known
source of quirks this project already works around.

If the goal were "ship an exe and apk quickly," wrapping would be the right call.
It is lower risk and far less work.

## 2. Rust, not C/C++

Performance is a wash — both compile through LLVM, neither is inherently faster
when written competently. Three things decided it:

- **Memory safety where it matters most here.** The engine manipulates large flat
  arrays across many sequential passes, exactly where C/C++ produces silent
  out-of-bounds and aliasing bugs. The HTML CHANGELOG records hitting this class
  repeatedly — edge-clamping errors, off-by-one indexing, antimeridian wraparound,
  NaN propagation — and catching it only through runtime testing, because JS
  offers no compile-time guarantee. Rust catches much of it at compile time, or
  panics at the faulty line rather than returning a wrong answer three passes on.
- **One toolchain, three targets.** `cargo` cross-compiles to Windows, Android
  (`cargo-ndk`), and WebAssembly, so a future browser build could share the engine
  core. C/C++ reaches WASM through Emscripten with clunkier tooling.
- **Mature Godot bindings.** `gdext` gives Rust GDExtension access without a
  hand-written C ABI bridge.

**The tradeoff, stated plainly:** the borrow checker fights the pattern this
generator leans on — passes mutating large shared arrays in place. Expect real
up-front thought about ownership (arena patterns, `&mut [f32]` threaded through
functions, `rayon` where Web Workers were) rather than mechanical translation.
A one-time cost during the port, not an ongoing tax.

## 3. Godot shell, not pure Rust

Godot solves for free what is not this project's differentiator: windowing, input
including touch, a UI system, and one-click export for Windows and Android —
which carries the NDK, Gradle, and signing plumbing a pure-Rust stack would have
to build by hand. The value lives in generation and simulation, which is what
moves to Rust.

## 4. 2D only for v1

3D means a second rendering pipeline — mesh generation, camera, lighting — on top
of porting and verifying a generation engine. Cutting it keeps the first milestone
achievable. `ROADMAP.md` Phase 3 brings it back.

*Superseded for the 3D viewport by §4a (Ruling CS, 2026-10-19). The text above
is kept as the original decision and its reasoning.*

## 4a. The 3D vertex-mesh viewport is approved, staged and gated (owner, Ruling CS, 2026-10-19)

**Decision.** `3D_VIEWPORT_SCOPE.md` is approved (`LARGE_ITEM_RULINGS.md`,
Ruling CS item 4), and its first milestone, 3D-0 (the measurement go/no-go),
is scheduled. For that scope this entry supersedes §4's "2D only". It does not
lift §4 for anything else.

**What stays as it was.**

- **2D stays the product's base.** The simulation is a raster, and every
  generation stage, save, export (`EXPORT_SCOPE.md`'s top-down bake) and
  editing tool works on it. The 3D view is a display of that raster: a vertex
  mesh displaced from the same deep-zoom height tiles the 2D view colours
  (the scope's reading V1). It is not a vertex world (V3), which would
  overturn the elevation-field architecture and the parity contract (§7).
- **3D moves no golden.** It is a pure consumer of verified fields.
- **The renderer stays `gl_compatibility`** (the scope's §2.2 and Q2 default).

**Why §4's reasons no longer block it.** §4 gave two reasons. The timing
reason was to keep the first milestone achievable, and Phase 1 shipped, so it
is satisfied. The cost reason, a second rendering pipeline, still stands. It
is paid by the scope's staged plan: milestones 3D-0 to 3D-8, each with
numeric bars, behind a measured runtime capability gate (the scope's §4), so
a device that cannot run 3D keeps 2D and is told why.

**Not decided here.** The scope's owner questions Q1 to Q9 carry defaults
that the milestones assume. Approving the scope did not rule on each one
individually. A later ruling that moves a default is recorded in
`LARGE_ITEM_RULINGS.md`, and the scope is changed to match.

One default has since been ruled on: Ruling CT (2026-10-19) set the 3D view's
vertical exaggeration to true scale, 1.0x, answering the scope's Q4.
Ruling EA items 12 to 14 (2026-11-01) then confirmed the other eight, Q1 to Q3
and Q5 to Q9, at their defaults, so no further default moved. The same ruling
made a live exaggeration slider a backlog row.

**3D-4's light departs from the scope's §3.4 (2026-12-12, measured).** §3.4
proposed a hillshade-off tile lit by a `DirectionalLight3D` as the default
from Standard up. Measured on a real world, that drape at the map's own sun is
15.9 mean |ΔL*| from the 2D picture (B1's bar is 1.0), because the 2D light
has terms one sun on one normal cannot carry. The build keeps the baked tile
and relights it by a measured ratio of the 2D light curve at the two suns
(`view3d_quadtree.gdshader`), which is the 2D picture exactly at the map's sun
and within 0.9-3.5 mean |ΔL*| of a true re-bake at the opposite sun.
`3D_VIEWPORT_SCOPE.md` 3D-4 records how; `STATUS.md` "3D-4: the lit drape" the numbers.

## 5. Cloud session builds; owner verifies on hardware

Godot cross-exports to Windows and Android from Linux given the right SDKs and
templates, so building needs no Windows machine.

What a container cannot do is run the `.exe` on Windows, install and touch-test
the `.apk`, or confirm real GPU behaviour. Build here, verify there — the same
carve-out the HTML project already documents for WebGL, Workers, canvas, and
touch. **Every milestone states which half it achieved.**

## 6. Personal/hobby distribution

Builds the owner runs: a plain `.exe`, a sideloaded `.apk`. No signing
certificates, store listings, or policy compliance yet. This can change later at
no architectural cost.

## 7. Golden-value parity, not independent correctness

The JS engine carries 200+ versions of measured, owner-verified correctness —
scale-invariant terrain detail, river formation, climate coupling, settlement
placement. Re-deriving that by feel would discard it silently.

Parity made the existing engine ground truth the port was checked against
mechanically (ended by Ruling LE, §7p). `PARITY_TESTING.md` covers how, and why exact bit-identity — the
standard the HTML project holds itself to JS-to-JS — is not achievable across
languages.

## 7a. Principled equivalence for GPU/optimized paths (owner decision, 2026-08-16)

§7 above still governs the CPU reference pipeline — every subsystem ported
this session (tectonics, climate, erosion, hydrology, rendering, real HTML
export round-trip) stays golden-verified against the JS engine and that
work is not being discarded or devalued.

What changes: for GPU-accelerated or otherwise re-optimized paths, exact or
tolerance-bound numerical matching against JS is **not** a requirement when
it becomes impractical. The GPU-compute pilot (`archive/GPU_COMPUTE_PILOT_SCOPE.md`,
`cartalith-gpu`) hit exactly this wall — `hash()`'s JS semantics depend on
IEEE-754 *double*-precision rounding at an intermediate magnitude (~2^61)
that exceeds `f32`'s useful range entirely, and WGSL has no working `f64`
support on this toolchain (`naga` doesn't implement `enable f64;`). Owner's
own framing: "rust, godot and wgpu are inherently a different type of code
language" — cross-hardware GPU determinism is a categorically different,
harder problem than the cross-*language*-on-CPU tolerance §7 already
accepted, and insisting on JS-array-diffable output from a GPU path is not
worth blocking real optimization over.

The replacement bar, for any path where JS-parity genuinely can't be
tested 1:1: implement the same **academic principles and generation flow**
the reference embodies (the actual algorithm/model being approximated, not
an arbitrary reinvention — `PROVENANCE.md`'s citation list still describes
*why* a formula looks the way it does even when its exact digits are no
longer being chased), and judge the result by whether it reaches an
**equal-or-better visual/qualitative outcome**, not by array diffing.
"Same seed reproduces the same world" (this port's own determinism
contract) still holds *within* whichever path (CPU or GPU) actually ran —
this is about JS-cross-checkability, not about abandoning determinism
inside the Rust/wgpu implementation itself.

**2026-11-23 - new PC worlds now default to the CPU path (owner Ruling HP, supersedes Ruling EY's "the PC keeps the GPU").** `EngineBridge.default_gpu_on()` is false on every device, so a world made without touching Preferences is the same world on the PC, tablet and phone for one seed (measured: `docs/evidence/cpu-default-2026-11-23/`). The GPU path stays available as `Preferences > GPU acceleration`; an explicit stored choice is kept, and a saved world carries `use_gpu` in its parameters, so a world made on the GPU reopens on it, and is generated again on it; the next New World goes back to the user's own choice (since 2026-12-27, `params::DEVICE_CHOICE`: until then it took over the opened project's path, so the same seed gave another world). The §7a principled-equivalence licence is unchanged (the GPU path is still a different world by design); only the boot default moved, a §7p deliberate change with no golden affected (`WorldParams::defaults` was always `use_gpu` false). The PC default of GPU on is not kept as an option.

*Measurements and the rest of this section's narrative: `archive/DECISIONS_2026-11-29.md` §7a.*

## 7b. Territory/border generation: cost-distance, strength-weighted (owner decision, 2026-08-16)

> **Correction notice (2026-08-19, cross-repo documentation audit).** The
> premise below — "no algorithm for this at all" — is **false**. The
> reference has a real, wired auto-generation function,
> `_civAutoPolity` (reference HTML line 20665, bound to the "Recalculate
> Territories" button at line 26662), which runs `buildTravelCost` plus a
> multi-source binary-heap Dijkstra seeded from **every settlement**
> (diagonal-weighted, capped at `MAX_REACH = GW*0.35`) and writes the
> territory raster through the local alias `terr` — the reason an earlier
> grep for `civTerritory[` write sites (`archive/PHASE2_SCOPE.md` milestone 9)
> missed it. RC's own vendored `archive/source-project-docs/research/political-fragmentation.md:48`
> already says so plainly. This does not retract the decision below — the
> port's capital-seeded, population-weighted design is still what's
> implemented, and may still be the better result — but the "nothing to
> golden-test against" premise in this section's own **Verification
> standard** is false: `_civAutoPolity`'s output (all-settlement-seeded,
> unweighted, reach-capped) is a real comparison point the port never had
> before. Whether to adopt it, offer it as a second mode, or leave the
> current design as-is un-reconciled is an open decision for the owner,
> not something this notice resolves.
>
> **Resolved (2026-08-19, owner decision).** The current design stays as
> the only mode. No reconciliation against `_civAutoPolity`, no second
> mode offered. Closed — do not revisit without new owner direction.

**Decision**: cost-distance Voronoi from capitals, weighted by faction
strength (capital population) — not straight-line Voronoi. Each land cell
is assigned to whichever capital reaches it at the lowest *effective*
cost, where effective cost is the real terrain travel-cost distance
(`buildTravelCost`/`roadDijkstra`, Phase 2 milestone 11) divided down by a
monotonic function of that capital's settlement population (higher
population → farther effective reach for the same terrain cost). This
produces borders that follow mountain ranges and rivers rather than being
geometrically arbitrary, and ties directly to two things this port already
has real, cited grounding for: multiplicatively-weighted Voronoi
diagrams (standard computational-geometry technique for size-weighted
spatial competition) and Christaller's central place theory (1933,
already cited in `PROVENANCE.md` for the civilisation layer generally —
this is exactly the "settlement hierarchy projects influence proportional
to size" idea Christaller describes, just applied to faction territory
instead of trade-catchment radius).

**Why not plain Voronoi**: straight-line nearest-capital ignores terrain
entirely and reads as artificial — worse than doing nothing, for a port
whose explicit goal (`DECISIONS.md` intro, owner's own framing) is an
equal-or-better visual/qualitative result, not a technically-simplest one.

**Why not simulated historical expansion** (a contested-territory
flood-fill/war-of-conquest model): considered and deferred, not rejected —
real complexity (temporal simulation, conflict resolution, balancing) for
a v1 that a static weighted-Voronoi pass doesn't need. Revisit only if the
static version's results feel wrong once actually seen, not preemptively.

*Measurements and the rest of this section's narrative: `archive/DECISIONS_2026-11-29.md` §7b.*

## 7c. Consequence of 7a, made explicit: GPU generation produces a different world than CPU, same seed (2026-08-16)

Worth stating plainly once the first real consequence showed up
(`GPU_LAYER_INTEGRATION_SCOPE.md` milestone 1, the GPU-safe noise
redesign): because the GPU noise primitive is a genuinely different hash
function from the CPU/JS-matching one (not a precision-tolerant port of
the same algorithm — that was proven unreachable), **any pipeline stage
that moves to GPU and depends on noise will produce different output than
the CPU path, for the same seed.** Not "close within tolerance" —
different, by design, the same way two different-but-valid noise
functions always diverge from their first call.

This does not break determinism *within* a path: the CPU path is fully
deterministic and JS-matching (unchanged); the GPU path is fully
deterministic given the new noise (same seed always reproduces the same
GPU-generated world). What breaks is the assumption that "seed + GPU
on/off" together fully determine one canonical world — they don't
anymore, once GPU touches anything noise-derived. §7a already anticipated
this ("this is about JS-cross-checkability, not about abandoning
determinism inside the Rust/wgpu implementation itself") but didn't spell
out the concrete UX consequence.

**Implication for later UI/UX work** (per the `cartalith-ui-per-milestone`
process): whenever a GPU-accelerated generation path is actually wired up
and user-facing, the UI needs to communicate this honestly — a GPU toggle
is not merely "faster," it's "a different (still valid, still
deterministic-per-seed) world," the same way the reference's own
archetype/world-structure toggles change generation, not a hidden
performance-only switch. Exact wording/placement is a UI-pass decision
when that toggle actually exists, not decided here — this entry exists so
the fact isn't rediscovered as a surprise, or worse, silently hidden from
the user, later.

## 8. Documentation here, code in a new repository

`Cartalith_RC` has strict conventions of its own — single HTML file, version per
file, a test and hash discipline tied to that file — that a Cargo workspace does
not fit. A separate repository avoids conflicts over `.gitignore` scope, CI
assumptions, and `CLAUDE.md` ownership.

These documents are written to be copied wholesale into that repository as its
seed documentation. Nothing here depends on staying in `Cartalith_RC`.

## 9. Godot version pinned at setup, not here

Install the latest stable Godot 4.x available when the repository is created, and
record the exact version in its own toolchain notes.

This document was written against a knowledge cutoff. A patch version hardcoded
here risks being stale — missing bugfixes, or naming a release no longer
recommended — by the time anyone executes the plan. Same discipline the HTML
project enforces about re-measuring rather than trusting a stale assumption.

## 7d. Behavior is the contract, not implementation (owner decision, 2026-08-17)

Owner's words, verbatim: "everything should be redesigned in rust and be more
effective (so if qgis/mapbox do the same job and have the same visual result
as the html version take the QGIS and mapbox examples and implementations as
leading — this kind of thing wasn't possible in an efficient way at the time
of the html). Other than that all described functions from the old project
should be maintained."

What this refines: §7's golden-parity discipline and §7a's principled-
equivalence carve-out both already distinguish *what a feature produces* from
*how it computes it*. This decision generalizes that distinction to the whole
port: the reference HTML app defines the **feature contract** — every
described function must exist and produce an equivalent result — but its
*implementations* were shaped by a single-file browser app's constraints
(no threads, no GPU compute, no native file I/O, one canvas). Where mature
tools in the same problem domain (QGIS, Mapbox GL, and by extension the
terrain/DCC lineage the shell now follows) solve the same job with the same
visual result more effectively, their approach is **leading**, and the
reference's approach is historical context, not a requirement.

What this does NOT change: the CPU generation pipeline's existing golden
verification stands — those algorithms were ported and verified precisely
because their *outputs* are the contract, and nothing here re-litigates a
verified stage. This decision governs how *unported and future* work is
approached (rendering architecture, tiling, layer compositing, interaction
models, file handling), and how already-ported presentation-layer code may be
*improved past* JS parity — the door §7a already opened for GPU, now open on
principle wherever a better-practice implementation preserves the behavioral
contract.

Practical test for any future pass: "would a user of the HTML app find this
feature present and its result equivalent or better?" If yes, the
implementation is free to differ. If a change would make a described function
absent or visibly worse, it violates the contract regardless of how modern
the replacement is.

## 7e. Settlement coastal flag computed from final geometry, not the reference's own pre-snap order (2026-08-19)

Owner report: settlements flagged coastal/river-adjacent weren't actually
landing on the water. Investigation found the real root cause was a missing
port of the reference's own `_civSnapToWaterEdge` (a bounded, tolerance-gated
water-edge snap the reference added in v1.36/v1.39, after milestone 8's
golden-parity harness had already deliberately scoped it out as DOM-coupled
logic) — now ported as `place_settlements_with_water_edge_snap`
(`cartalith-civ`), golden-verified against the real reference via 8 new unit
tests built from a small hand-copied Node harness, not guessed.

One small, deliberate deviation from the reference's own statement order
found along the way and disclosed here per this section's own pattern: the
reference computes a settlement's `coastal` flag (`_civIsCoastal`) ONCE,
*before* `_civSnapToWaterEdge` runs, and never re-checks it (reference lines
25423 vs 25558) — meaning the reference itself could, in principle, ship a
settlement whose flag no longer matches its final post-snap position, even
though in practice the snap only ever moves a site *closer* to water, so this
has never been observed to matter. This port recomputes `coastal` on the
FINAL position instead, in `place_settlements_with_water_edge_snap`, since
both the position and `civ_is_coastal` already exist at that point and
recomputing costs nothing extra. This is a correctness improvement with no
observed behavioral cost, not a redesign — flagged per this project's own
"never silently change a numerical result" discipline (`README.md`) rather
than left as an unstated difference from the reference's literal ordering.

Also disclosed: the reference's v1.46 landmass-scoped coastal-PREFERENCE
swap (reference line 25447 — redistributes WHICH settlements are flagged
coastal to hit a per-landmass target share, an abundance/distribution
concern) and its crossroads-settlement promotion pass (reference line
~25607) remain unported. Both are real, separate reference features,
confirmed by reading them, not conflated with the geometry bug this entry
fixes — left for a future pass if the owner wants them.

## 7f. The pre-carve `computeFlow(true)` is skipped when carving runs (2026-08-24)

`archive/GENERATION_PIPELINE_ARCHITECTURE_RESEARCH.md` §3.2.1 found, and this pass
confirmed by re-reading every statement between the two points, that
`generate_terrain` computes `flow_discharge` immediately before
`carveRiverValleys` and then **unconditionally overwrites it** at that
function's own step (3). The carve block in between reads `field`, `pre`,
`stress.stress_field`, `resistance_field`, `rainfall` and its own locally
computed `flow_for_network` — never `flow_discharge`. On the default path
(`carve_rivers: true`) the first call's result is therefore discarded unread.

**Why the reference does it.** It is a faithful port of the reference's own
order. In JS, `flowField` is a module global that the renderer, every overlay
and the sample readout may read at any moment, and `carveRiverValleys()` is
conceptually a separate op that could be invoked on its own — so the reference
has to leave the global current between the two. In this port it is a function
local with no observer between its two assignments.

**The deviation.** The call is skipped when `p.carve_rivers` is on. It is
**not** skipped when `carve_rivers` is off, because there it is the output —
the skip is conditional by construction, not an unconditional deletion.

**Why this is not a §7 parity question.** It changes no formula, no constant
and no operation order — the value that survives is the value that always
survived, computed from the same inputs by the same call. The claim is
*bit-identity*, and it is held to that by
`precarve_flow_skip_leaves_generation_bit_identical` (`cartalith-engine`),
which runs the same generation twice — once skipping, once with the
reference's literal call order restored through a private
`force_precarve_flow` escape hatch — and `assert_eq!`s every raster
`WorldState` carries plus `gpu_stages_used`, over four carving fixtures
(both `world` modes, several seeds) and two non-carving ones. `gpu_stages_used`
cannot differ: `flow_on_gpu` returns `Some` iff `gpu_flow` is `Some`, which is
fixed for the whole function, and the two flow calls inside the carve block
push the same `"flow"` string under the same condition.

Disclosed here rather than absorbed because `CLAUDE.md` requires it —
deviating from the reference's own call sequence is a decision even when the
output is provably identical. Same pattern as §7e.

*Measurements and the rest of this section's narrative: `archive/DECISIONS_2026-11-29.md` §7f.*

## 7g. New opt-in coupling between subsystems is an approved pattern (2026-08-24)

`archive/GENERATION_PIPELINE_ARCHITECTURE_RESEARCH.md` §4 asked, as its item 5,
whether the owner wants the door open to *adding* new feedback between
subsystems — beyond the reduction work §3.2 and §3.2.4 already cover — the
way the graphics literature has kept moving for a decade (erosion↔vegetation,
cryosphere↔albedo, dynamic lithology; the latter two already named as
documented follow-ups elsewhere in this repo).

**Owner's answer: yes, opt-in additions are fair game**, on the same terms
`ErosionPassParams` already demonstrates as a working pattern in this
codebase (`crates/cartalith-engine`, wired 2026-08-24, `1f7c295`/`8e666ac`):

- **Off by default.** A new coupling must not change any existing golden
  output when its toggle is left at its default.
- **Real physical justification**, not novelty for its own sake — the same
  bar the six existing erosion passes were held to.
- **Affordable because it is optional.** The cost of the *feature existing*
  is roughly the cost of one more conditional branch and one more toggle in
  `WorldParams`; the cost of *running* it is paid only by whoever turns it on.

This is a standing decision for future work in this area, not a one-time
approval — a later PR proposing a new opt-in coupling (e.g. erosion feeding
back into vegetation/biome classification) does not need to re-litigate
whether such additions are welcome, only whether the specific proposal meets
the three bars above. Raised via `archive/PARITY_AUDIT.md` pass 2 (§13, finding F3),
which found this decision existed only in conversation with no durable
record — recorded here so it has one.

## 7h. The save format is a tree, and it is no longer the reference's (owner decision, 2026-08-25)

Two owner statements, in order, both verbatim.

The requirement:

> "The save zip should have all project files and the folder structure should
> be a clean and clear tree without semantic overlap (not atlas and cartography
> and both storing map tiles)"

The compatibility ruling, given after this port raised that a tree is a
deliberate divergence from the reference's `exportZip()` and asked whether both
layouts should be written:

> "Agreed, importing and reading should work from the old and new format, and
> saving/exporting should strictly be the new format. (document this properly
> as I'd like to upgrade the html version to include some of the new
> functionality."

**What is decided.** Readers accept both the flat legacy layout and the new
tree. Writers produce only the tree. `SAVEFILE_COMPAT.md` is rewritten as a
normative, implementation-neutral **specification** rather than an
observational note, because the owner intends to implement it in the HTML app —
so its audience is a second implementer working in JavaScript who cannot read
this workspace's Rust.

**Why this is recorded here.** `CLAUDE.md`'s standing rule is not to deviate
from the reference silently, and this is the largest deviation the port has
made in a format the reference defined. Before the ruling it was a judgment
call this port would have had to justify; after it, it is settled, and the
distinction matters to whoever re-reads this in six months wondering whether it
is revisitable. It is not, absent a new owner decision.

**What it costs, disclosed.** A project saved by this port can no longer be
opened by an unmodified pre-upgrade `Cartalith Gen1` build. The earlier
"judgment call, disclosed" in `SAVEFILE_COMPAT.md` — writing the whole
parameter block under the reference's own nested names so that a save
round-tripped through the HTML app — was worth its cost while it was nearly
free. It stopped being free the moment it collided with the owner's structural
requirement: keeping it would have meant writing every raster twice, once at
the root for the reference and once under `rasters/` for the tree, which is
*literally* the duplication the first quote forbids. The flat writer survives
as an explicitly-labelled interoperability **export**, not as a save path
(`SAVEFILE_COMPAT.md` §1.1).

*Measurements and the rest of this section's narrative: `archive/DECISIONS_2026-11-29.md` §7h.*

## 7i. Routes are pass-aware, using the reference's own corridor detector (owner decision, 2026-08-26)

**The owner's words:** *"routes should be terrain aware. A steep cliff or
mountain or any other feature would probably always have a most passable point
and humans have a tendency to use those points naturally."*

**What is used instead is also the reference's own.** `buildRouteCorridors`
(reference line 5903) answers the same question at a scale that exists: it
looks `gw/64` cells out along four axes, takes the **minimum** of the two
flanking maxima — its own comment: *"a corridor needs a barrier on BOTH sides
of the axis — min, not max. One steep flank is a hillside; two is a pass"* —
and pushes the result through a knee at `0.45` so the field is near-zero almost
everywhere and spikes only at genuine pinch points. It is already ported
(`cartalith_civ::build_route_corridors`) and already carries golden coverage
through settlement suitability, which is the only consumer the reference gives
it. **The whole divergence is that a router now reads the field the reference
computed to describe exactly what a router needs.**

**How it is applied.** `RouteContext::corridors` carries the field;
`civ_pass_relief` turns a corridor value into a multiplier on the land cell's
*slope term*, `1 - 0.60 × corridor`. At full strength that is `0.40` — exactly
`_civEnhancedTravelCost`'s own pass factor, so the magnitude is the
reference's and only the detector changed. It never touches the `1 +`
baseline, so a pass is cheaper to **climb**, never cheaper than flat ground,
which is what stops a chain of cols out-competing a valley floor. `None` is
byte-for-byte the reference, and **every golden fixture passes `None`**, so
those tests keep meaning "matches v2.10" instead of quietly re-baselining onto
this port's own output.

**Relationship to §7d.** The §7d test — *"would a user of the HTML app find
this feature present and its result equivalent or better?"* — is answered by
both halves already existing in the HTML app: the detector, and the router that
never asked it anything.

The swamp/floodplain and river-crossing terms of `_civEnhancedTravelCost` that this section first left out were built on 2026-09-01 (`civ_swamp_penalty`, `civ_river_crossing_cost` in `cartalith-civ`, read by both the auto network and the Route/Way tools).

*Measurements and the rest of this section's narrative: `archive/DECISIONS_2026-11-29.md` §7i.*

## 7j. The Journey Planner applies its per-stage suggestions, not just shows them (owner decision, 2026-08-26)

**The owner's words:** *"per stage should auto pick either according to terrain
or animals/carriage. Basically it should always pick from technically best and
available per stage. (and scale to group and cargo size)."*

**The decision.** `jp_auto_stage_picks` applies them, behind `jp_compute`'s
opt-in `auto_stage` key and the party form's own "Re-pack per stage where it
pays" toggle — off by default, because it rewrites per-stage overrides and
doing that unasked the first time a route opens would be acting behind the
user.

**Four rules keep it from being a worse answer than the suggestion it
replaces**, all asserted in
`auto_stage_picks_only_emit_measured_improvements_and_apply_as_overrides`:

1. **The reference's +10% margin is kept.** Its stated reason — *"so a 1%
   numerical wobble never nags the user"* — applies at least as strongly when
   the swap is made rather than shown. A party that re-tacks its whole train
   for a 2% gain is not modelling anything real.
2. **A blocked stage is not skipped, and the margin does not apply to it.**
   There is no percentage between "cannot cross" and "can cross". This is the
   owner's own scenario: a train with carts does not cross Deep Sand *slowly*,
   it is refused outright — so a picker that skipped blocked stages would have
   been useless for precisely the case v1.66 was written for.
3. **Availability is checked, because `jp_calc_land` deliberately does not.**
   `jp_capacity_ex`'s v1.83 branch issues `group_size - declared` mounts to a
   Mounted Rider party, because in the reference a human typed "Mounted Rider"
   into the form and that *is* the declaration. With no human behind it, the
   first run of this picker duly "discovered" that a twelve-person, 900 kg
   merchant caravan travels **39% faster as riders** — by conjuring ten horses
   it does not own and leaving the cargo on the road. `jp_stage_mode_available`
   is this port's own gate and exists for that.
4. **A hand-set per-stage field always wins.** `auto_stage` fills gaps in
   `stage_overrides`; it never overwrites a value the user set.

**All-or-nothing application.** The picks are measured against the stages the
first plan derived, so applying them needs a second `jp_plan_full`. If that
replan derives a different number of stages, nothing is applied and no picks
are reported — rather than overrides landing on the wrong stages.

**Relationship to §7d.** The feature is present in the HTML app as a
recommendation the user must execute by hand, stage by stage, on a form that
had no per-stage vehicle control at all until v1.66 added one. "Equivalent or
better" is met by executing it.

*Measurements and the rest of this section's narrative: `archive/DECISIONS_2026-11-29.md` §7j.*

## 7k. Paint brush falloff: a probability-threshold edge, no palette index ever blended (owner ruling, 2026-08-31)

**The owner's ruling** (`LARGE_ITEM_RULINGS.md`, taken by interrogation over
`archive/UNWIRED_FUNCTIONS.md`'s Large section): *"Bind it — add a falloff term to
`PaintStamp`... This is a deliberate divergence from the reference, not a
parity fix... It must be recorded in `DECISIONS.md` as a divergence when it
lands. Also resolves the duplicate: two `Hardness` copies are on screen at
once today, and only one should survive."* This was the highest-severity row
in `archive/UNWIRED_FUNCTIONS.md` and the source of both remaining dangerous-class
entries there.

**Why this is a divergence and not a parity gap.** There is nothing to
port: the reference brush has no falloff of any shape to reproduce, hard or
soft. `DCC_SHELL_SPEC.md` §4.5.2's tool options row lists the two sliders
anyway, almost certainly carried over from the Sculpt row's own shape rather
than a deliberate reference behaviour this port had simply failed to find.

**The mechanism** (`cartalith_spatial::paint::PaintStamp::with_falloff`,
`paint.rs:180`). The categorical-blending objection the reference's own
comment raises is real and untouched by this: averaging two palette indices
produces a meaningless third index, so every painted cell still carries
exactly one clean index, always, at any hardness or softness. What softens
is the disc's own *edge* — which cells a dab touches at all — never the
*value* a touched cell receives.

**The bit-identity guarantee.** `PaintStamp::new`/`PaintStamp::ungated`
construct with `hardness: 1.0, softness: 0.0`. `(1.0 - 1.0) + 0.0` is `0.0`
with no rounding — IEEE 754 subtraction of two equal finite operands is
exact — so `feather_width()` is exactly `0.0` for every stamp that never
calls `with_falloff`, and `PaintStamp::apply` skips the falloff branch
entirely for it rather than evaluating a probability that always comes out
to 1. This is a **strict superset** of the old behaviour, not a
replacement: `cartalith-civ`'s territory brush (`cartalith-civ/src/
tools.rs:973`, `cartalith-godot/src/civ_tools_bridge.rs:345`) calls
`PaintStamp::ungated` and never `with_falloff`, so it is untouched by this
entry and stays a hard disc forever, by construction rather than by a
separate check. Every pre-existing golden/regression test for the hard-disc
case — `cartalith-spatial/tests/spatial_it/golden_parity_paint.rs`'s 7 cases (checked
against the reference's own `_paintAt`), `cartalith-civ`'s territory-brush
suite, and every hard-disc test already in `paint.rs`'s own module — passed
unchanged; none needed touching.

**Relationship to §7d.** Moot rather than met. §7d asks whether a divergent
implementation is equivalent-or-better for a reference *feature*; this one
has no reference feature to be equivalent to, so there is nothing it could
regress. Recorded per this section's own pattern (§7e, §7f) because
deviating from "the reference has none at all" is still a decision, not
because §7d's own test applies to it.

*Measurements and the rest of this section's narrative: `archive/DECISIONS_2026-11-29.md` §7k.*

## 7l. Crater frequency is an area density, behind an off-by-default flag (2026-09-02)

**The defect.** `stampCraters` (reference line 3569) stamps exactly
`state.crater.count` craters whatever the map represents:
`while(placed<c.count && guard<c.count*40)`. `cellKm=state.mapWidthKm/GW`
scales crater *size* correctly and the *count* not at all. Cartalith's own
width range runs 5 km to 40 000 km, an area ratio of **64 000 000:1**, so the
same slider position is a negligible density on a world and an unrenderably
dense one on a region. Verified in the reference and in
`cartalith_terrain::stamp_craters`, which ports it faithfully.

**Owner ruling, 2026-09-02: break parity here.** Raised as a §7a conflict and
ruled on directly — *"I'm the user telling you to break that on this point on
basis of the new information that I've provided to make the generation more
scientifically accurate."* So the density model is the **shipped default**
(`CraterParams::physical_model: true`), not an opt-in. Setting it `false`
restores the reference's own path byte for byte, and the import/inversion path
keeps it.

**The model.** `lambda = R20 * T * A * (20/Dmin)^b * I`, then
`N ~ Poisson(lambda)`, then diameters drawn from a truncated `D^-b` law over
`[Dmin, 400 km]`.

- `R20 = 5.6e-15 km^-2 yr^-1` — Grieve & Shoemaker's rate for `D >= 20 km`.
- `T` — a **geological** surface exposure age, default 100 Myr.
- `A` — the map's real area, so a 5 km region and a 40 000 km world differ by
  the 64 000 000x they actually differ by.
- `Dmin` — **resolution-aware**: `max(1 km, 2 cells)`. This is what makes the
  physical model tractable. At 2048 cells a 40 000 km map has 19.5 km cells, so
  its smallest *resolvable* crater is ~39 km, not 1 km — and under `D^-2` that
  floor removes the overwhelming majority of a population that would otherwise
  number in the hundreds of thousands. Physics and performance agree.
- `I = count/100` — the existing 0-200 slider as an intensity multiplier, so
  the reference's own default of 100 means "physically calibrated".

**Three clocks, and they must not be confused.** The owner's second ruling the
same day: *"the timeline for civilisation is different than a timeline for a
geological scale."* Cartalith now carries three distinct age quantities:

| Quantity | Scale | What it means |
|---|---|---|
| the civilisation Timeline (`archive/TIMELINE_SCOPE.md`, the year cursor) | years - millennia | when things happened to people |
| `CraterParams::surface_age_myr` | 10^4 - 10^9 years | how long this surface has collected impacts |
| `CraterParams::age` | 0-1, unitless | how *worn* each crater looks (morphology) |

Reading the year cursor into crater density would make a civilisation's rise
change the crater count, which is nonsense. They are not points on one axis and
nothing converts between them. `surface_age_myr` is deliberately its own
parameter for this reason.

**The size-frequency law is now built**, which the first cut deliberately left
out: the reference's three flat bands (90% at 0.5-5 km radius, 9% at 5-25, 1%
at 25-200) sampled *uniformly within* each band, which produces far too many
large craters relative to small ones. `crater_diameter_km` replaces them with
the inverse-CDF of a truncated power law. Morphology thresholds (`large`,
`basin`) are keyed off the drawn radius in both modes, so a crater of a given
size still looks the same — only how often each size is drawn changes.

**Still not built:** a piecewise size-frequency exponent. `CRATER_SFD_EXPONENT`
is a single `2.0` across 1-400 km, which is knowingly outside the range its
evidence covers (caveat 2 above). A piecewise law would be more faithful, but no
source in the supplied research gives a terrestrial exponent for the 1-20 km
band, and inventing one would be worse than extrapolating a measured one. The
constant is named and documented so it can be tuned when a source exists.

### 7l-i. Degradation over geological time (2026-09-02, same authorisation)

§7l built crater **frequency** and **size**; it did not build **morphology with
age**, which is what made its own record incoherent. `stamp_one_crater` scaled
depth by `1 - age*0.8` — linear in a unitless 0-1 term, carrying no length at
all, so a 1 km crater and a 100 km crater of the same age came out equally
fresh. Built now under the same crater authorisation, gated behind the same
`crater.physical_model` flag, so every golden stays bit-identical.

**`crater.age` multiplies the physical term; it does not feed it.** The two
answer different questions — `crater.age` is an authoring control that shallows
the whole population uniformly regardless of size, `tau` is size-dependent
physics. Folding `age` into the elapsed time was rejected: `age = 0` would then
mean "no degradation at all", so a cosmetic-looking slider would silently switch
off the physical model. Caveat 3 above already warned that conflating those two
would be a bug; a multiplier is what keeps them distinct.

> **Superseded the same day.** Both were put to the owner and both were ruled
> in — see §7l-ii immediately below, which also disposes of the two volcanism
> flags §7l-i's neighbours were holding open. Nothing above is retracted; the
> reasoning stands, the answer changed.

> **Amended 2026-12-22 (owner, Ruling LC item 20), in force since SW-1, 2026-12-23.** Behind `crater.own_age`, `crater.age`
> sets the wear speed (middle as measured, never zero) and no longer multiplies the depth. With the switch off,
> the text above holds.

### 7l-ii. The owner's three rulings of 2026-09-02

Three questions were put to the owner on 2026-09-02 and **all three were
answered yes**. They are recorded together because they landed together, and
implemented so that **any one is revertible without the others** — the volcano
flags are two independent lines in `cartalith_engine::params::defaults`, the
diffusivity coupling is one parameter on `crater_degradation_tau`, and the
`impact_field` damping is one multiplier in `stamp_one_crater`.

The pattern §7l established carries all three: **`WorldParams::defaults` keeps
the reference's behaviour** and `cartalith_engine::params::defaults` — the app
boundary every `WorldGen` routes through — turns divergence on. That is what
lets ~28 golden suites, sixteen of them in `cartalith-civ`, keep meaning "what
the reference does" while the shipped generator diverges.
`exactly_the_ruled_divergences_ship_at_the_app_boundary` now enumerates the
roster and fails if a fourth divergence appears in either function.

#### Ruling 1 — both volcanism flags ship

`volc.exclude_transform` and `volc.edifice_model` were built, tested and left
`false` at both boundaries because §7l's authorisation was *for craters*. They
now default `true` at the app boundary, `false` in `WorldParams::defaults`.

#### Ruling 2 — crater degradation reads the erosion diffusivity

`crater_degradation_tau` carried a private `kappa`. It now takes
`ErosionPassParams::diffuse_d`, because `hillslope_diffuse` (§7m) is the same
physics at a different scale and a world cannot coherently hold two unrelated
diffusivities.

**The calibration is preserved exactly, not approximately.** The formula becomes

```text
tau = ln2 · (d / d_ref) · (T / T_ref) · (D_ref / D)²
```

with `d_ref = CRATER_DEGRADATION_DIFFUSE_D_REF = 0.15`, the reference's own
`state.erosion.diffuseD`. At the default `d` that middle factor is `1.0` **bit
for bit**, and it is written first so the remaining operand order is untouched,
so the whole expression is the anchor it replaces, unchanged. §7l-i's half-life
still holds and is still asserted; `the_default_diffusivity_reproduces_the_old_anchor`
adds a direct `assert_eq!` against the old closed form at four `(D, T)` pairs.
`the_crater_anchor_matches_the_shipped_diffusivity`, in `cartalith-engine`
because the two constants live in crates that cannot see each other, fails if
either side moves.

#### Ruling 3 — `impact_field` degrades, gated behind `crater.physical_model`

`impact_field` marks shocked rock and impact melt for the lithology stage, and
was written pristine no matter how relaxed the crater — a fully degraded crater
still stamped a fresh impact signature.

**The gate stays**, on its true and smaller justification: `impact_field` is
saved (`cartalith-io`) and is pinned by `golden_parity_volc_craters`' two
reference-extracted `expected_impact` arrays. Those are the fixtures the gate
protects. `tau` is `None` whenever `crater.physical_model` is false —
`WorldParams::defaults` — so the factor is exactly `1.0` there and `(1 - t) ·
1.0` is bit-identical to the value it always was.
`the_reference_path_writes_an_undamped_shock_record` asserts the gate directly,
and an ungate mutant is killed by it.

*Measurements and the rest of this section's narrative: `archive/DECISIONS_2026-11-29.md` §7l.*

## 7m. Hillslope diffusion is corrected for real map extent (2026-09-02)

**The defect.** `hillslope_diffuse` (`cartalith-erosion/src/passes.rs`) computes
`delta = d * (l + r + u + dn - 4h)` — an explicit five-point Laplacian at a grid
spacing of exactly one cell, so `delta = d · dx² · ∇²z_real`. Matching the
physical `dz = D·dt/dx²·∇²z` requires `d` to scale as `1/cell_km²`. It did not:
`cartalith-erosion` contained **zero occurrences of `map_width_km`**, verified,
and the same literal `diffuse_d` applied at every extent.

**Scope, deliberately narrow.** The owner ruled 2026-09-02: *"let's only fix the
hillslope extent blindness."* Two investigations had shown why the larger
geological-clock feature was the wrong first move — at the app default
`stream.uplift = 0.0`, so a duration term wired to erosion today would mean
exactly one thing, a flatter world; and stream power equilibrates (measured in
this engine: per-iteration change falls to 2e-5 by 360 iterations), so more time
stops changing anything. **This is the extent fix alone. No clock.**

**The correction is one-sided, and that is the safety story.**
`hillslope_extent_scale(map_width_km, gw, d)` returns `(REF_CELL_KM/cell_km)²`
anchored at 800 km / 2048 — the app's own untouched default, the same
anchor-at-the-default discipline `terrain_detail_k` and `_V3D_RATIO0` use, so
the correction is **exactly 1.0** there and every golden fixture is
bit-identical. Reducing `d` for a coarse map is unconditionally safe. Raising it
is not: at 5 km / 2048 the raw factor is ~25 600x, which would take `d = 0.15`
to 3840 and detonate an explicit FTCS scheme whose stability bound is `d ≤ 0.25`.
Increases are therefore capped at `HILLSLOPE_STABLE_D`.

**Parity preserved without touching a single golden.** `d_scale` defaults to
`1.0` at every existing call site, so all five erosion golden suites pass
unedited. One subtlety made this non-obvious: `golden_parity_passes`'
`hillslope_diffuse_case_2` pins the reference at **`d = 0.9`**, already past the
stability wall. A blanket clamp would have broken parity, so the correction may
*reduce* `d` freely but may only *raise* it to the bound, and a `d` the caller
already chose above the bound passes through untouched. Asserted in
`an_already_unstable_d_is_never_reduced_by_the_correction`.

**Two siblings found and deliberately not fixed**, recorded so they are not lost:
`erode_thermal`'s `talus` is a raw normalised height difference across one cell,
so `tan θ = talus · peak_m / cell_km` gives 87° at 5 km, 7.0° at 800 km and
0.14° at 40 000 km against a real scree repose of 30-37°; and the velocity and
glacial kernels were not audited. `erode_thermal` is manual-op only, which is
why it waits.

*Measurements and the rest of this section's narrative: `archive/DECISIONS_2026-11-29.md` §7m.*

## 7n. A source-engine re-baseline the port carries is a decision, not a parity failure (2026-09-20)

§7's parity contract has one failure mode: a golden test goes red. That is
correct for a regression, but `RC_ENGINE_CHANGES.md` documents source-engine
versions where the owner changed `field` — the actual generated output — on
purpose, and says so in its own words: *"a world generated from the same seed
does not come back the same, which is a decision to carry across deliberately,
not a regression to chase"* (`RC_ENGINE_CHANGES.md` §8.1). Nothing distinguished
that from an ordinary bug before this entry: a fixture captured against the
frozen `reference/Cartalith Gen1 v2.10.html` fails on every one of these
identically to a real regression, and §7 alone gives no way to tell them apart.

**The decision.** When a golden test's failure is traceable to one of these
named upstream re-baselines rather than to a mistake in the port, it is
recorded as a decision — this entry, plus the register `PARITY_TESTING.md`
now carries — not silently fixed by widening a tolerance (§7's own rule) and
not left as an unexplained red test. `PARITY_TESTING.md`'s new "Deliberate
re-baselines are decisions, not failures" section is the mechanism: a named
list of instances, and a marker convention (`// RE-BASELINE: vX.XX —
RC_ENGINE_CHANGES.md §Y; DECISIONS.md §7n`) for the assertion site once a
port actually reproduces the re-baselined behaviour.

**What this is not.** It does not carry any of v2.48–v2.61 into the Rust
port, and it makes no claim about how much of that span is already built —
`OUTSTANDING_WORK.md` §2.9 covers that survey and it is explicitly
unestablished. It also does not cover v2.58: `RC_ENGINE_CHANGES.md` says
plainly that `hash_gen1.js` vs v2.57 is all identical there — it moves the
rendered river overlay, not a generated value — so it is a rendering
contract (§6j), not a re-baseline, and does not belong in this register.

**Verification technique to carry with the decision, not just the list.**
`RC_ENGINE_CHANGES.md` isolates each of v2.59, v2.60 and v2.61 to its own
cause inside one build — forcing the changed flag equal on both sides of a
diff and getting byte-identical output — rather than trusting the version
label. A port re-baselining a golden fixture should isolate the same way
before recording the row, not after.

*Measurements and the rest of this section's narrative: `archive/DECISIONS_2026-11-29.md` §7n.*

## 7o. Depression-filled flow routing: on at the app boundary, off in the golden baseline, and not a literal port (owner decision, 2026-09-22)

§7n already named v2.59 (depression-filled routing on by default) as a
re-baseline this port should carry — this entry is that carrying, and the two
things about it that don't fit §7's ordinary shape.

**Why it was built.** The owner reported rivers still reading as fragmented
after the vector-rendering rework (§7… the river-drawing work landed the same
day) had already fixed what a drawing-layer fix could fix. Root-caused to
`compute_flow` sorting by raw height with no depression fill — `RC_ENGINE_
CHANGES.md` §6g, its own **"highest-priority row"**: without it, most of a
generated world's land drains into an interior pit and stops there, which no
amount of bridging disconnected river fragments back together at the drawing
layer can repair, because the underlying network genuinely never reaches the
sea from most of the map. The owner authorized the real fix rather than
continuing to patch the symptom.

**Not a literal JS port, and said so rather than claimed otherwise.** The
reference's own fix (`buildRoutingSurface`, v2.41) postdates every HTML
snapshot in this repository — `reference/` holds v2.10 and v2.11 (the root also
holds v2.11),
and the source's own newest line is a dozen-plus versions further on
(`CLAUDE.md`'s own disclosure). There is no JavaScript here to diff against.
What is built is the **standard published algorithm** `RC_ENGINE_CHANGES.md`
names — Barnes, Lehman & Mulla 2014, Priority-Flood+ε — implemented from its
own well-known correct shape (a dual pit/open-queue flood fill from the
map's outlets, each raised cell tilted to `next_up()` of its source so no
flat ever forms), and *validated* against `RC_ENGINE_CHANGES.md` §6k's own
disclosed before/after numbers (interior-pit land 68.5%→0.0%, sea-draining
land ×1.63, etc.) rather than built to reproduce them exactly. Measured on
four real worlds, the port's own numbers land in the same shape as the
spec's, not identical to them (§6k's own 512px figures are themselves one
specific seed, not a universal constant). This is the same class of decision
§7a already opened for GPU paths — "principled equivalence", not byte parity
— extended here to a case where byte parity was never possible because the
reference to diff against doesn't exist in this repository at all.

**Gated the same way `crater.physical_model` (§7l) already is, not an
opt-in toggle the user must find.** `WorldParams::integrate_drainage` is
`false` in `cartalith_engine::WorldParams::defaults()` — the parity baseline
roughly thirty golden suites are captured against, all from v2.10/v2.11,
none of which have any fill — and `true` in `cartalith_engine::params`'s own
default-building function, which is what every world the shipped app
actually generates uses. A save file that doesn't carry the key (every
archive written before this flag existed, and every reference-app export)
reloads with it off, so an old world reloads as the world it was — mirroring
the source's own loader, which keeps defaulting an absent key to off even
after v2.59 turned the flag on for new generation.

*Measurements and the rest of this section's narrative: `archive/DECISIONS_2026-11-29.md` §7o.*

## 7p. A deliberate engine/graphics improvement over the legacy HTML takes priority over it, and the superseded approach is scrubbed, not kept alongside it (owner decision, 2026-09-23)

Owner's words, verbatim: *"any change we made in this project that improved
or changed this engine and graphics away from the html was meant as an
improvement over the legacy html and therefore should take priority. Any
suggestions that it should be in that case still be held to the old
superseded version is wrong."* Followed immediately by: *"the old information
in that case should be scrubbed and only the new system implemented."*

**What this sharpens, not replaces.** §7d already established that the
reference defines the *feature contract*, not the *implementation*, and that
a better-practice replacement is "free to differ" once it clears the "equal
or better" bar. This entry makes two things explicit that §7d left as
permission rather than instruction:

1. **Priority, not just permission.** Where this port's engine or graphics
   behavior was deliberately changed from what the legacy HTML did — GPU
   paths under §7a's principled-equivalence bar, the rendering architecture
   §7d itself named, HDR/wide-gamut output (Ruling AN), depression-filled
   flow routing (§7o), or any future case of the same shape — that new
   behavior **is the correct behavior**, full stop. A diagnosis or a fix that
   treats the legacy HTML's older, simpler behavior as the thing to restore
   is **wrong on its face** for anything already ruled a deliberate
   improvement; matching the superseded version is not a fallback position
   to fall back to.
2. **Scrub, don't dual-path.** Once a new system supersedes an old approach
   under this rule, the old approach is removed — code, comments, and doc
   text that frame the new behavior as "diverging from the reference" (as if
   the reference were still the standard being measured against) get
   corrected to describe the new system as the standard on its own terms.
   No two parallel implementations kept "for comparison," no CPU/legacy path
   retained as an alternate mode once its GPU/new-architecture replacement is
   the shipped default, no stale doc paragraph left implying the old
   behavior is still an option.

**What this does not change**, for the same reason §7a and §7d both already
say so: the **CPU simulation pipeline's own golden verification stands**.
This rule is about *engine and graphics* — presentation, rendering,
GPU/optimized compute paths, and generation-*architecture* choices — not
about re-litigating a simulation subsystem's ported, JS-golden-verified
numerical output. A change to how terrain height, hydrology, or economy
values are *computed* is still governed by §7's ordinary parity discipline
unless a specific decision (§7a, §7o, or a future entry of this shape) says
otherwise for that subsystem. The test for which side of the line a change
falls on is the same one §7d already gives: does it change what a described
*feature produces*, or how the *engine renders/computes it more effectively*
while the feature's result stays equivalent-or-better? The first still needs
its own ruling; the second is already covered by this entry.

**Practical instruction for any future pass, including the visual-bug
investigation this ruling was raised alongside**: when a reported visual
defect (river rendering, lake draw, a style preset, anything presentation-
layer) turns out to trace back to a *deliberate* engine/graphics change this
port already made on purpose, the fix is to correct the **defect in the new
approach**, not to revert toward what the legacy HTML rendered. If the
"chaotic" or "flickering" symptom is actually a bug *in* the new pipeline
(wrong blend mode, a stale shader uniform, an unhandled zoom-dependent case),
fix that bug while keeping the new pipeline's improvement intact — do not
treat "it didn't look like this in the old HTML" as evidence the new
approach itself is the problem.

**Since RR-5 (2026-12-29) this is how it stands.** Our own results at the app's settings are the baseline; no value is compared with the HTML
(`PARITY_TESTING.md`). 34 switches that acted only while a world is made are gone with their old branch (Rulings LE and LC item 50): a save that
carries one opens, the key is ignored, and generating it again gives today's land. They are listed in
`cartalith-native/docs/evidence/refactor-rr5-2026-12-29/README.md`; the entries below that name one of them are history. A new switch is made only
when a user may choose or when an opened project must keep behaving as it did, never to keep an old result.

**The re-baseline log.** Until RR-5 each deliberate change under this rule named its switch, which was **on in
`params::defaults` (new worlds in the app), off in `WorldParams::defaults` (the golden baseline) and off when
absent from a save**, unless the line says otherwise. One line per entry, in the order recorded; the full
entry (measurements, mutants, frames) is in `archive/DECISIONS_2026-11-29.md` §7p.

**Ruling LE (owner, 2026-12-22): the comparison with the HTML ends.** Once the owner has approved the refactor's
world-movers, our own results at the app's settings become the baseline and the switches that exist only for parity go
(`REFACTOR_PLAN.md` RR-4 on 2026-12-28, RR-5 on 2026-12-29: both done).

**Amendment, 2026-12-21 (owner, Ruling LC item 12; `REFACTOR_PLAN.md` D-2).** A switch introduced for a refactor
R1.5 fix is **on when absent from a save**: it is hidden, on in `params::defaults`, off in `WorldParams::defaults`, and
not in `LOADS_WHEN_ABSENT`, so `params::apply_saved_state` keeps the live value and an old save regenerates with the
fix (fixes are default behaviour, Ruling LA (ar)). Every other switch keeps the rule above.
*Corrected 2026-12-22:* keeping the live value is not enough, because opening a project never resets the table; the keys in
`R15_FIXES` are set to their app default after every load (`REFACTOR_PLAN.md` D-2). *Since RR-5 (2026-12-29)* those switches and the list are
gone: the fixes are the only behaviour there is.

- 2026-10-25 - abundant land feeds a field army, not a treasury (owner Ruling DE).
- 2026-10-26 - conscription and railways on the industrial rows (owner Ruling DL).
- 2026-11-22 - plates, drift and volcano count stay editable under a World-Structure archetype (owner finding F28). Keys named: `tect.plates`, `tect.vel`, `volc.count`.
- 2026-11-22 - peak altitude comes from the tectonics, not a 4 000 m default (owner Ruling GL, finding F29). Keys named: `peak_m`.
- 2026-11-22 - the peak law re-fitted (owner Ruling GQ).
- 2026-11-28 - the peak law re-fitted for taller default mountains (owner Ruling IC item 8). Keys named: `peak_m`, `peak_auto`.
- 2026-11-29 - Earth-summit peaks with the cones capped (owner Ruling IE). Keys named: `peak_earth`, `peak_m`, `peak_auto`.
- 2026-11-29 - land heights toward Earth's hypsometric curve (owner Ruling IH). Keys named: `hypsometry_earth`.
- 2026-11-29 - the remap keeps closed basins' depth and softens the belt skirt (owner Ruling II). Keys named: `hypsometry_ii`.
- 2026-11-29 - the climate's sea-level base is re-anchored to the remapped land, so lowlands keep their pre-remap warmth and height still cools at the same lapse (owner Ruling IJ). Keys named: `hypsometry_climate`. And the grass, forest and sand ramps hand over across their climate thresholds instead of switching (render only, `TerrainAppearance::climate_ecotone_c`, `0.0` in `js_reference()`).
- 2026-11-29 - a gentler lowland remap: each unprotected land cell keeps a quarter of its own height on top of the curve, and the climate is the unchanged model at those heights (owner Ruling IL). Keys named: `hypsometry_il`; `hypsometry_climate` (Ruling IJ) is off for new worlds from this date.
- 2026-11-30 - the `improvedAgrarian` (bracket 3) levy reaches its own mobilization band by the derived +0.3053 bonus the khanate's rule gives that bracket, which also clears the logistics-floor class (owner Ruling IN item 3, option D of `ECOLOGICAL_ARMY_TERM_SCOPE.md` section 10.16; the scope's "no switch needed" was overtaken by the owner's "behind section 7p"). Changes the levy and field army of bracket-3 factions only, never the standing army; Kingdom B's field army 48 538 -> 73 624, outside the stated 40 000-60 000 (owner-accepted); no generated faction is on bracket 3 at the default tech, so no world digest moves. Keys named: `improved_agrarian_levy` (hidden).
- 2026-11-29 - a merged road's cut end joins the road it was cut from (a fix in the merged-road pipeline, no switch: `consolidate_ways`' `join_cut_end`; the reference's consolidation is untouched).
- 2026-11-30 - the Journey Planner reads a river's current as a speed from discharge and slope (Manning with downstream hydraulic geometry, the slope read over a 20 km reach, then on the bank beside a carve-levelled bed, then to the river's mouth, then a labelled floor) and adds it to the hull's speed through the water, so upstream always costs and costs the slowest hull most, with a tracking floor; accepted river legs are measured along the drawn river (owner Ruling IM, built at `RIVER_LEG_CURRENT_SCOPE.md`'s defaults by Ruling IN item 2). Keys named: `civ.jp_river_current_im`, copied into each new journey (`JpPlan::river_current_im`; absent in a saved journey = off, so no saved journey's figures move). No world output changes.
- 2026-11-30 - the Journey Planner's river hulls are rebalanced (owner Ruling IP, `HULL_TABLE_SCOPE.md` at its defaults plus the Raft): the Longship is rowed at 5.5 km/h on river stages (11 at sea); every river hull has a draft and is refused on a stage shallower than 1.5 x its draft by the planner's depth model (`river_class::depth_m`); the Flatboat, Dugout and Raft are added (the Flatboat and Raft downstream only, drifting 16 h a day); the River Barge goes upstream only on the tow line at 3 km/h everywhere (no towpath model, said in the trace); the Keelboat holds 12 t; a leg's recommended hull is priced with the party's own days. Keys named: `civ.jp_hull_table_io`, copied into each new journey (`JpPlan::hull_table_io`; absent in a saved journey = off). No world output changes.
- 2026-12-01 - the glacial pass's snowline is the real-world equilibrium-line altitude for each row's latitude, in metres (4 500 m at the equator, 0 m from 72°), not a share of the peak; and where the 6-cell gully lattice clamp binds (40 075 km on 2 048 cells), each gully point and each 3 x 3 block of points takes its own spacing, turn and strength from the seed (owner Ruling IQ items 1 and 2; `docs/evidence/gully-snowline-iq-2026-12-01/`). Keys named: `passes.glacial_ela`, `tect.orogen_gully_irregular` (both hidden).
- 2026-12-01 - built, not switched on: volcano flank gullies spaced in kilometres by kind and cut no deeper than half the cone (owner Ruling CO item 2; `docs/evidence/volcano-gullies-co2-2026-12-01/`). Off at both boundaries because it doubled one census seed's edifice hollows; switching it on is a later owner call and a disclosed re-baseline. Keys named: `volc.gully_by_kind` (hidden).
- 2026-12-05 - a major river's existing name is laid glyph by glyph along the straightest stretch of its drawn run that the zoom shows (25 degree turn limit, 0.8 spacing floor, upright; rules learned from RustGIS `line_labels.rs`, `PROVENANCE.md` section 4), and a generated landmark label tries eight places around its point, with pins and icons as obstacles, before the map hides it (owner Ruling IT item 2; Ruling IU item 9's major-river threshold is the network's own headwater line, rank `u` 0.5). Shell-only: no generated field, golden or save moves. Keys named: `labels_follow_lines` (hidden). Evidence: `cartalith-native/docs/evidence/line-labels-it-2026-12-05/`.
- 2026-12-06 - a generated lake name is laid along its lake's long-axis centre line and a generated ridge name along its crest, in the live label pass, where it fits; otherwise at its point as before (the rest of owner Ruling IT item 2 and Ruling IU item 9). Shell and bridge only: no generated field, golden, label key or save moves; with the switch off `follow_label_lines` answers empty and nothing is laid. Keys named: `labels_follow_lines` (hidden, existing). Evidence: `cartalith-native/docs/evidence/follow-labels-2026-12-06/`.
- 2026-12-07 - major mountain ranges (connected land at least 1 500 m above sea, at least 150 km or 15 % of a narrower map long, at least 2:1 elongated) get generated names in the `Mountains` section's templates, in the culture of the faction holding most of the range, laid along the range's height-weighted spine; a Ridge landmark on a named range drops its "Ridge" descriptor (owner Ruling JI). Labels only: no generated field, golden or save moves; with the switch off no range is found and the label digests equal `origin/main`'s. Keys named: `labels_follow_lines` (hidden, existing). Evidence: `cartalith-native/docs/evidence/range-names-ji-2026-12-07/`.
- 2026-12-06 - a town's landing is reported, and a coastal town with no harbour works lands on a hard (CS-3 of `COASTAL_SETBACK_RESEARCH.md`, built under owner Ruling IX; section 9.4): the water end of the coastal rule's harbour street, or of a set-back river town's landing lane, with the walk from the market (Tobler); where the town has no harbour works, a slip to the shore the map draws and one to three boathouses, as details. Adds details only (rules version 16): no market, street, block or house moves, at 384 or at 2 048. On five 2 048 worlds no coastal-rule town lacked harbour works, so the hard is laid for none of them. With it, a coastal record whose market a later rule moved names where the market stands (`moved_record`; a report, not a layout change, so no switch). Keys named: `urban_landing` (hidden). Evidence: `cartalith-native/docs/evidence/coastal-setback-ix-2026-12-06/`.
- 2026-12-06 - on a coarse map a floodplain river town walks to a terrace where one is in reach (owner Ruling IX point 3; `COASTAL_SETBACK_RESEARCH.md` section 9.3): where Ruling HS recorded "no terrace in reach" for every flagged river town of a 384-class world without walking, section 3.4's walk now runs on the in-box heights and moves the market where it finds ground 2 m above the channel within 500 m. Moves town layouts only (rules version 15), never a cell, port or road; on four 384 seeds 64 of 621 flagged river towns walk (all hamlets), housed p10 rises 0 to 1.5 points and no census gate moves. On `main`'s later GF-9 worlds the same walk cost one seed 2.7 points of housed p10, so on a coarse grid a walked layout is kept only where it houses at least as many as the layout without the rule (`setback::housing_keep`, rules version 17): p10 then reads 95.0 to 95.0, 91.0 to 92.3, 84.5 to 84.5 and 89.8 to 91.0 on four seeds. A coarse coast stays unread and Inspect says so. Keys named: `urban_coarse_terrace` (hidden). Evidence: `cartalith-native/docs/evidence/coastal-setback-ix-2026-12-06/`.
- 2026-12-06 - a town box holding any sea, not only over the harbour badge's 2 %, is coastal to the setback rule where that sea is within the rule's 600 m cap of the box centre (owner Ruling IY item 2; `COASTAL_SETBACK_RESEARCH.md` section 9.9): its market comes to that water or stands back from it for a reason. The cap was measured first: on seed 483920 at 2 048 x 1 311 ten boxes hold sea under 2 %, one within the cap and nine 767 to 1 128 m from the centre; making all ten coastal took nine markets 680 to 938 m into their box's corner and three river hamlets off their river, so a sliver past the cap is not coastal (a labelled judgement, one line to change). Moves town layouts only (rules version 18; a fifteenth fixture pins it), never a cell, badge, port, sea lane or road: one hamlet of 246 on that world, none on the owner's 532187 or at 384. Keys named: `urban_coast_any_sea` (hidden). Evidence: `cartalith-native/docs/evidence/coastal-setback-iy2-2026-12-06/`.
- 2026-12-06 - a town's sea or lake harbour works (quay, back street, piers, harbour road) are laid only where its harbour point stands within 600 m of its market (owner Ruling IZ item 2; `COASTAL_SETBACK_RESEARCH.md` section 9.10); past it the town has no harbour works and no landing, and records why (`cartalith_urban::water::INVALID_OUT_OF_REACH`). The reference lays them at the shore nearest the box centre however far: on seed 483920 at 2 048 x 1 311 hamlets #136 and #149 had a harbour quarter 782 and 730 m from their markets. The reach is a labelled judgement (`cartalith_urban::setback::HARBOUR_WALK_M`): the research's 30-minute walk is longer than a town's box, so the distance that binds inside one is the owner's 600 m of Rulings HS and IZ item 1. A river port is not asked (it stands on the town's own river, inside a town stretched along it). Moves town layouts only (rules version 19; a sixteenth fixture pins it), never a cell, badge, port, sea lane or road: those two hamlets of 246 on that world, none on the owner's 532187 or at 384; B-FK1 stays 2 of 10 and 2 of 5 (its four are river towns with sea in their box). Keys named: `urban_harbour_reach` (hidden; it rides the setback's context, so it is in effect only with `urban_coastal_setback` or `urban_floodplain_setback` on). Evidence: `cartalith-native/docs/evidence/coastal-setback-iz2-2026-12-06/`.
- 2026-12-06 - Ruling JA: a river-through town (a river town whose box holds over 2 % sea) whose river port was built also gets a sea quay at its box's sea, beside its river port, on its side of the river and within walking reach of its market (`urban_sea_quay`); a river town under 600 people whose river port stands over 600 m from its market has the port moved to the river point nearest the market, its quay on the market's bank (`urban_port_near_market`). Both hidden, on in the app, riding the setback's context; rules version 22; a town the rule acted on keeps its layout only where it houses the setback's share of the one without it. Why: B-FK1's badged river towns had only a river port, 508 to 1 244 m from the drawn sea (`COASTAL_SETBACK_RESEARCH.md` 9.10), and 22 of 132 river ports on seed 483920 at 2 048 stood over 600 m from their hamlet, some on another branch, because the reference sites the port 95 m below the bridge point however far that is. Moves town layouts only, never a market, cell, port or road: 31, 6, 54 and 12 towns on the census worlds; housed p10 unchanged or up. Not reached: towns whose sea lies across or under their river (seed 483920 #29, the owner's #5 and #21), so B-FK1 stays 1 of 10 and 2 of 5. Keys named: `urban_sea_quay`, `urban_port_near_market` (hidden). Evidence: `cartalith-native/docs/evidence/coastal-setback-ja-2026-12-06/`.
- 2026-12-07 - Ruling JH: (1) a river port's quay moved to the map's drawn river edge (Rulings JD and JE) is kept only where the town keeps at least as many quay streets (the quay lane not counted) as the same town with its quay at the reference's inset, else that layout; (2) the City Viewer draws a riverbank river town's river from the map's drawn strokes where the town's own line is wider than every one (drawing only; frozen with the town); (3) the phone's CARTO context chip passes taps to the map. Rides the existing hidden `urban_port_near_market` for (1) and (2); rules version 25. Why: Ruling JE's move cost quay streets (the owner's 532187 #4 6 -> 0, seed 483920 #28, #51, its 384 capital #5 27 -> 15) and drew #5's quay inside the 385 m band the City Viewer drew (`COASTAL_SETBACK_RESEARCH.md` 9.14). Moves 6, 3, 15 and 4 layouts on the census worlds back toward the reference's quay, never a market; housed p10 unchanged; the owner's #5 unchanged. Keys named: `urban_port_near_market` (hidden). Evidence: `cartalith-native/docs/evidence/coastal-setback-jh-2026-12-07/`.
- 2026-12-06 - Ruling JE: (a) any river port's quay stands 4 m past the map's drawn river edge on the market's side where the map draws the river narrower than the town's own line and the reference's piers would not reach the drawn water (its quay streets judged by the drawn strokes, a quay lane inland to the town's dry ground, and the town kept only where it houses all it did without the rule); (b) a port Ruling JA moved whose quay is in drawn water or across a drawn river from the market takes the nearest drawn bank on the market's side, and a quay keeps only its points at the drawn edge. Rides the existing hidden `urban_port_near_market`; rules version 24. Why: the owner's 532187 #5 stood 93 m from the drawn water (line 385 m, river drawn about 140 m) and junction ports (seed 483920 #31, #82, #216) kept their quay in drawn water with no street (`COASTAL_SETBACK_RESEARCH.md` 9.13). Moves 15, 5, 36 and 7 layouts on the census worlds, never a market; housed p10 unchanged; B-FK1 with Ruling JD's count 1 of 5 -> 0 on the owner's world. Keys named: `urban_port_near_market` (hidden). Evidence: `cartalith-native/docs/evidence/coastal-setback-je-2026-12-06/`.
- 2026-12-06 - Ruling JD item 2: a river port Ruling JA moved to the market's bank has its quay at the map's drawn river edge on the market's side where the map draws the river wider than the town's own river line, so its quay street is laid (the reference's inset, half the line's width plus 4 m, is kept where the drawn river is no wider, where the walk runs along a stroke rather than across it, where the town's raster has no dry ground within 62 m of the edge, or where a drawn stroke lies between quay and market). Rides the existing hidden `urban_port_near_market`; rules version 23. Why: seed 483920's #4 at 2 048 had its moved quay inside the drawn river (line 188 m wide, drawn river about 152 m out from the centreline) and no quay street (`COASTAL_SETBACK_RESEARCH.md` 9.12). Moves 3, 1, 5 and 2 river-hamlet layouts on the census worlds, never a market; housed p10 unchanged. Item 1 is a census bar change (B-FK1 counts the river port of a town whose sea lies across or under its river), not generated output. Keys named: `urban_port_near_market` (hidden). Evidence: `cartalith-native/docs/evidence/coastal-setback-jd-2026-12-06/`.
- 2026-12-06 - Ruling JB: a town laid beside the map's wide water (`civ.bank_sites`) whose long bridge chain has its far bank off the town's box takes its far ferry landing at the map's drawn river edge, a settlement whose own point is land on an islet too small for the 90 % disc test lays a plan there with its market on the islet (no re-siting), and a wall with a river water gate has its stretches over the sea (the river's mouth included) routed along the shore, crossing the river on land (`urban_water_edges`, hidden, on in the app; rules version 21; `STATUS.md` "Ruling JB"). Why: the town's water raster is read clamped to its box, so the far bank of a river wider than the box was never found (912345 #7 at 384: no ferry); the reference refuses any settlement whose disc is over 90 % water (912345 #200 at 2 048 x 1 311: no town at all); a gated segment was skipped whole by Ruling HQ's routing, so a river-mouth wall ran straight over the bay (912345 #10). Moves town layouts only, never a cell, port or road: four towns on the census worlds; housed p10 99.8 against 100.0 on 912345 at 2 048 x 1 311, the islet hamlet itself. The census's street tolerance (1 m at the drawn edge) is a measurement bar, not a switch. Keys named: `urban_water_edges` (hidden). Evidence: `cartalith-native/docs/evidence/ruling-jb-2026-12-06/`.
- 2026-12-06 - a town laid beside the map's wide water (`civ.bank_sites`) that the water cuts keeps its market's piece of the plan as well as the largest, a street killed for the water or the box edge keeps its dry part, a coast or bay town's shoreline is bridged by no street, and a run of its wall over a drawn river gets a water gate (`urban_water_cuts`, hidden, on in the app; the town census reds of 2026-12-06, `STATUS.md` "Town census reds"). Why: the reference keeps the largest piece only and its town knows one river line, so at a confluence the market's streets were deleted (483920 #0 at 2 048, 83744 #6 at 384: an empty wall round the market, 46 and 42 % housed) and walls stood over a second drawn river; a hamlet whose one road ran past its box lost it with its houses (the owner's 532187 #26, 20 %). Rules version 19, a sixteenth pinned fixture.
- 2026-12-06 - a sheltered shore takes half the storm-surge height (owner Ruling IX point 2; `COASTAL_SETBACK_RESEARCH.md` section 9): with `urban_coastal_setback` on, a coastal town on a sheltered shore reads a 2 m band where Ruling HS gave it none. `H_SURGE` was swept at 4, 6 and 8 m against the census and frames and stays 4 m. Moves town layouts only (rules version 14), never a cell, port, sea lane or road; on the two measured 2 048 worlds one town's record gains the reason and no market moves (the full band at 4 m sets back 11 of 72 coastal towns for surge alone, as before). Keys named: `urban_sheltered_surge` (hidden). Evidence: `cartalith-native/docs/evidence/coastal-setback-ix-2026-12-06/`.
- 2026-12-06 - the landmark pass raises four cultural kinds the owner approved (Ruling IW, `CULTURAL_LANDMARKS_DESIGN.md`): Temple (an extra-urban sanctuary for a patron city, labelled Temple, Abbey or Monastery by its faith's siting mode, Q11), Tomb (a city founder's, the founder's name generated from the city's `tid` and flagged as generated), Monument (on a past battle's cell, raised by the side that held the field in the recorded territory; `Conflict::outcome` is never read) and Pilgrimage site (one per faith, promoting a sacred place already placed). The design said no switch was needed because the pass has no parity contract; the owner's brief put the four behind a hidden switch anyway, so a world saved before them reports them `not_buildable` as it did. No golden, terrain or civ field moves; the existing kinds' placements are unchanged (`the_new_inputs_move_no_existing_placement`, seeds 24601, 483920, 71077345). Keys named: `landmark_cultural_kinds` (hidden).
- 2026-12-07 - Ruling IW Q7: Pilgrimage site counts a town for a faith by the faith most of its people hold in the belief layer (`civ_belief_run`), where a current layer exists, rather than by its faction's faith; a town whose own faction holds the same base key keeps its faction's custom label (the layer counts a custom religion as its base, Ruling EA item 1 Q8). The layer is not saved, so a fresh or reloaded world reads by faction and places the same sites (saved since later the same day, Ruling EA item 1's `entities/belief.json`: a reopened world reads its saved layer; a fresh world still reads by faction). Measured on the three M8 seeds after 100 and 1 000 years of diffusion: 0 of 2 pilgrimage sites moved (`q7_measure_pilgrimage_sites_moved_by_belief`). No golden, terrain or civ field moves. Keys named: `landmark_pilgrim_belief` (hidden).
- 2026-12-07 - Ruling JN: a lake-balance pool that does not spill holds every cell its inflow pays for whose drawn surface stands above its bed, and its shore is drawn at that surface; the second `LAKE_DEPTH` margin under the balanced level is dropped, so a shallow pool is no longer all lake or all playa and lake area grows with the runoff share without steps (`cartalith_civ::lake_balance::lake_pools`, `inflow_fill_level`). The rule reads its own share, `RUNOFF_SHARE_FILL` = 0.45, re-picked by `lake_runoff_measurement` so lake area on 246371, 483920 and 912345 stays within 7.1 % of both its size before basin routing and the margin rule's area at 0.58; `RUNOFF_SHARE` (0.58) stays for the margin rule, so a world made before the ruling regenerates with its lakes. Terrain, flow, channels and the JS goldens do not move; lake cells, biomes, siting and the civ pins do. Keys named: `lake_inflow_fill` (hidden).
- 2026-12-08 - Ruling JQ item 4: the drawn glacier layer (`render::build_glacier_potential_rows`, read by every tile through `LodSnapshot::build`) and the Glacial feature landmark (`pool_glacial`, `LandmarkInputs::glacial_snow_rows`) gate on the latitude's equilibrium-line altitude in metres per grid row (`cartalith_engine::glacial_ela_rows_at`, the line the glacial pass already carves at since Ruling IQ item 1) instead of `passes.glacial_snowline`'s share of the peak (5.4 km at an 8.3 km peak); a landmark is placed only where the pass ran. Terrain, flow, climate, civ and the JS goldens do not move; the tiles' ice and the landmark table do. Keys named: `glacier_ela_draw` (hidden).
- 2026-12-08 - Ruling JQ item 2: the planner's hull recommendation under the hull table (`JpPlan::hull_table_io`) is the fastest fitting hull (`RECOMMEND_MARGIN_SPEED_FIRST` = 0, cost breaking only a tie in days), not the cheapest within 10 % of the fastest; a journey without the table keeps the old rule. No §7p switch: it is advice in the planner, not generated output, and the saved journey flag already scopes it. Evidence `docs/evidence/hull-speed-first-jq2-2026-12-08/`.
- 2026-12-12 - Ruling JZ: a town on a navigable river (Strahler 3 or more) whose mouth lies within 110 km along the river (`cartalith_civ::river_port::RIVER_PORT_MOUTH_KM`; Hamburg 110 km, Bordeaux 100 km, Antwerp 80 km sourced, London, Seville and Rouen recalled) joins the sea routes as a port standing at its mouth, so its lane starts where the map's river meets the sea. One switch, `civ.river_ports` (hidden), **`true` in `params::defaults`, `false` in `WorldParams::defaults`** and for a save without the key; no JS golden reads it (`civ_sea_routes` and `civ_sea_routes_lanes` keep their signatures; the extra ports are chosen in `compute_civilisation`). Measured on 9 worlds: 10 river towns gain a lane, 5 beyond the reach gain none, the stage's time unchanged within noise but for one world with 3 more ports (+11 %). `STATUS.md` "Ruling JZ".
- 2026-12-05 - karst dissolution on exposed soluble rock (closed depressions, runoff less what permeable rock takes in) and rock-dependent valley widths act in every new world, with the geology processes still off (owner Ruling IU item 1; decoupled in `85e480fe`; bars `GEOLOGY_FIRST_SCOPE.md` §7 "GF-9 after Ruling IR"; re-baseline and frames `docs/evidence/gf9-karst-carve-on-2026-12-05/`). Keys named: `geology_karst`, `geology_carve` (both hidden).
- 2026-12-05 - new worlds leave a scoria cone out of the height field when its 2.5-cell grid floor is over 5 km on the ground (owner Ruling IU item 4, option E; `docs/evidence/cinder-cull-iu4-2026-12-05/`). Only world-extent grids change (19.6 km a cell at 40 075 km); 800 km and 3 000 km are byte-identical. The row, pin, mark and colour stay; the cone adds no height and no `volcanic_field`. On in the app, off in `WorldParams::defaults` and for a save without the key. Keys named: `volc.cinder_floor_cull` (hidden).
- 2026-10-25 - lava flows follow the ground (owner request, Ruling DA step 1).
- 2026-10-25 - the world ceiling is higher (owner Ruling DB item 3). Keys named: `tect.orogen_relief`, `peak_m`, `tect.high_ceiling`.
- 2026-10-25 - a shield's rift zones follow the plate boundary (owner Ruling DB item 1).
- 2026-10-25 - young lava flows build benches at the sea (owner Ruling DB item 2). Keys named: `volc.lava_bench`.
- 2026-10-25 - lava domes on young stratocones (VA-6, Ruling DG: measure first, build only what holds). Keys named: `volc.kind_dome`, `volc.kind_maar`.
- 2026-10-25 - calderas by age, maars, a supervolcano and a drawn flood basalt (VA-6, owner Ruling DJ). Keys named: `volc.kind_caldera`.
- 2026-10-25 - a town's place of worship follows its ruling faction's religion (owner Ruling CY item 1).
- 2026-10-25 - places of worship are drawn in every town view (owner Ruling CY item 1).
- 2026-10-24 - acid crater lakes in Satellite relief (owner Ruling CX item 5).
- 2026-10-24 - an active volcano keeps a dry crater (owner Ruling CX item 6). Keys named: `volc.dry_active_craters`.
- 2026-10-24 - scoria cones are sized for the grid (owner Ruling CX item 4). Keys named: `volc.cinder_grid_law`.
- 2026-10-24 - volcano ages are re-spread (owner Ruling CX item 2).
- 2026-10-24 - VA-5's volcano morphometry is on in the app (owner Ruling CX item 1). Keys named: `volc.morphometry`.
- 2026-10-24 - Natural Vibrant and Antique Parchment draw the forest canopy below stand scale (Ruling CW's order: "the forest texture for flat lowland in Natural Vibrant").
- 2026-10-19 - pack sprites are resampled in premultiplied alpha in the app: an area-filtered map blit and a premultiplied library bake (Ruling CR, last paragraph).
- 2026-10-19 - orogenic belts get ridged, dissected mountain ranges in the app's height field; volcano summits saturate instead of being clipped (owner, Ruling CU item 1; `archive/MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md` H1 and H2 at its §4 defaults, built and measured in its §7). Keys named: `tect.orogen_relief`, `relief_model`.
- 2026-10-19 (later, after Ruling CV kept the term on) - the orogen relief term's ridged multifractal is replaced by slope-aligned gullies, its late fill by a capped breach, and Satellite relief's slope rock holds warm or vegetated ground (the build's own three visible defects; `archive/MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md` §7.7).
- 2026-10-18 - volcano flank pits are filled in the app's final height field (owner, Ruling CO; `archive/EDIFICE_AND_STREAKS_2026-10-18.md` variant (c-late)). Keys named: `volc.fill_edifice_pits`.
- 2026-10-18 - the rain field's weather-grid up-sample is a C2 B-spline in the app; the spike's other variants are removed (owner, Ruling CM; `archive/TERRAIN_STREAK_SPIKE_2026-10-18.md`). Keys named: `climate.rain_bspline`, `integrate_drainage`.
- 2026-10-18 - EF-9 importance-driven refinement ships ON by default (owner, Ruling CL).
- 2026-10-18 - belief coexistence, FH-R2 R2-2 (owner, Ruling CJ, `FH_R2_PLAN.md` Q4).
- 2026-10-13 - estuary cut capped at the downstream neighbour (owner, Ruling CH addendum 2, Q14).
- 2026-10-13 - tidal marsh accretes only (owner, Ruling CH addendum, Q12).
- 2026-10-18 - category from the grid, texture from the tile (Ruling CI follow-up; the owner's "detail at every zoom level").
- 2026-10-17 - kilometre-keyed zoom detail, with the relief-taper fix folded in (owner, Ruling CI item 1; the taper from `archive/MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md` §2.2, row S1).
- 2026-10-12 - river receiver guard (owner, Ruling CF addendum, option F1).
- 2026-10-12 - parcel water footprint and authored-battle spacing (owner, Ruling CF item 7).
- 2026-10-12 - lithology corner blend (owner, Ruling CG addendum 2).
- 2026-10-11 - adjustment stacks (owner, Ruling BZ order D, C, E, F; ET-C1/C2).
- 2026-10-11 - lake basin-area floor (owner, Ruling CC).
- 2026-10-05 - river-density slope ease (owner, "Follow up with 1"). Keys named: `integrate_drainage`.
- 2026-11-11 - rivers wander across smooth slopes (owner Ruling ER; entry added 2026-11-16 by the docs audit, which found this §7p switch had no entry here). Keys named: `rough_routing`, `integrate_drainage`.
- 2026-11-12 - the lake water balance is the new default (owner Ruling ET). Keys named: `lake_balance`.
- 2026-11-12 - routes share trunks instead of running as parallel strokes (owner Ruling EU item 1). Keys named: `civ.merge_ways`.
- 2026-11-13 - filled basins route floor-first, and a New World is made by the current rules (owner Ruling EV). Keys named: `basin_routing`.
- 2026-11-14 - a town wall hugs the built-up area (owner Ruling EW item 1, last point).
- 2026-11-14 - a river town sits on its river, and a town draws only the water the map has (owner Ruling EX). Keys named: `civ.river_front`.
- 2026-11-14, later - placement checked town by town, and corrected (Ruling EX's follow-ups: *"per town placement is critical. If it misses it just looks silly"*; the restraint on moving towns lifted). Keys named: `civ.river_front`.
- 2026-11-15 - which towns are river towns reads the map's rivers (Ruling EX's follow-up (c)). Keys named: `civ.river_front`.
- 2026-11-15, later - a river town builds to its bank (Ruling EX's follow-ups: *"per town placement is critical. If it misses it just looks silly"*).
- 2026-11-15, later still - big river towns grow on both banks, and the riverside mixes quays with houses on the water (Rulings FB and EZ item 1). Keys named: `urban_riverbank`.
- 2026-11-15, later again - the both-banks town reworked after the City Viewer (coordinator: the market square outside the wall, a wall round an unbuilt patch, the near bank shrunk). Keys named: `urban_riverbank`.
- 2026-11-15, evening - taut walls and street villages (owner Ruling FE items 1 and 2, answering `archive/TOWN_GENERATOR_JUDGEMENT.md` changes 1 and 2). Keys named: `urban_wall_hug`, `urban_street_village`.
- 2026-11-15, night - the fuller waterfront and the market square sized with the town (`archive/TOWN_GENERATOR_JUDGEMENT.md` changes 5 and 6). Keys named: `urban_riverbank`, `urban_market_scale`.
- 2026-11-16 - terrain detail follows the viewed scale, not the map's grid (owner, Ruling FG; F1-F3 of `WORLD_EMBOSS_FINDINGS_2026-11-15.md`). Re-baselines Ruling CI's deep-zoom tile law (2026-10-17 entry above).
- 2026-11-16 - towns and roads read the map's rivers, and a harbour needs sea in the town box (owner Ruling FF items 5 and 6; Ruling EX follow-ups (a) and (b)). Keys named: `civ.map_rivers`, `civ.harbour_box`.
- 2026-11-16 - port candidates move to the shore, and every drawn river crossing is charged (owner Ruling FI). Keys named: `civ.port_shore`, `civ.harbour_box`, `civ.map_crossings`, `civ.map_rivers`.
- 2026-11-17 - `civ.map_crossings` opens a coastal or lakeside routing cell on a drawn river (Ruling FI left item (iii)). Keys named: `civ.map_crossings`.
- 2026-11-17 - deep burgage plots, a prototype OFF at both boundaries (owner Ruling FE item 3). Keys named: `urban_burgage`.
- 2026-11-17 - deep plots, the second prototype, still OFF at both boundaries (owner Ruling FW item 4). Keys named: `urban_burgage`, `urban_market_road_bank`.
- 2026-11-17 - name styles from CSV (owner Ruling FZ). Keys named: `name_unnamed_kinds`, `urban_market_road_bank`, `civ.planner_dominant_biome`.
- 2026-11-18 - parallel streets PS-1: town types, the direction field and the ground gate, OFF at both boundaries (owner Rulings FY, GA, GC, GF). Keys named: `urban_parallel_streets`, `urban_burgage`.
- 2026-11-22 - parallel streets PS-2: back streets and a bent heading on a town with a grain, OFF at both boundaries (owner Rulings GH, GJ, GM). Keys named: `urban_parallel_streets`.
- 2026-11-22 - one river curve for town and map, RR-T1 (owner Ruling FE item 4, answered by Ruling HC). Keys named: `urban_river_smooth`, `civ.bank_sites`.
- 2026-11-24 - Ruling HZ: the setback guard seeks its town's crossings first (owner, after `9087364c`).
- 2026-11-28 - Ruling IB: parallel streets ON for new worlds, with no visible switch; PS-7's bridge roads (owner Ruling IB and its addition, "On should be the default and not have a visible switch"). Keys named: `urban_parallel_streets`, `urban_burgage`.
- 2026-11-23 - the coastal and floodplain setback (owner Ruling HS, `COASTAL_SETBACK_RESEARCH.md` sections 3 and 8). Keys named: `urban_coastal_setback`, `urban_floodplain_setback`.
- 2026-11-23 - Ruling HQ's answers: the whole bridge, ferries that always land, the markers off the main thread (owner Ruling HU). Keys named: `civ.bank_sites`.
- 2026-11-23 - Ruling HN's answers: more far bank, ferries, walls along the shore, the markers on the worker (owner Ruling HQ). Keys named: `civ.bank_sites`.
- 2026-11-23 - a town's water is the map's water, and its market's bank is the marker's (owner Ruling HN, the follow-up to Ruling HM below). Keys named: `civ.bank_sites`.
- 2026-11-23 - a river town stands on the drawn river's bank, with a river as wide as the map draws it (owner Ruling HM, and the owner's report of the same day). Keys named: `civ.bank_sites`.
- 2026-11-22 - settlements stand on the river bank (owner Ruling HG). Keys named: `civ.bank_sites`, `urban_growth_water_widen`, `urban_town_bridge_search`.
- 2026-11-16 - harbour towns lay out to their water, and a port candidate is a town within about 4 km of the ocean (owner Ruling FK). Keys named: `urban_harbour_front`, `urban_riverbank`, `civ.port_reach`, `civ.port_shore`.
- 2026-11-16 - the town leftovers: a street village's market on its roads' bank and at its landing, and the bank walk on one bank (`archive/TOWN_GENERATOR_JUDGEMENT.md` changes 2 and 5's open bars; Ruling FK's left item (iii)). Keys named: `urban_street_village`, `urban_riverbank`.
- 2026-11-17 - the town leftovers, second pass: a landing lane for river villages, walls set on the shore, the drawn town box (`OUTSTANDING_WORK.md`, the judgement row's (h), Ruling FK's left item (iii), the planned-versus-drawn box row). Keys named: `urban_street_village`, `urban_wall_hug`.
- 2026-11-16 - river towns stretched along their river (owner Rulings FN and FQ); on in the app since 2026-11-17 (Ruling FS). Keys named: `urban_river_stretch`, `urban_riverbank`.
- 2026-11-16 - a founding year for every settlement (owner Ruling FO item 1). Keys named: `civ.founding_year`.
- 2026-11-22 - every faction may be deleted, and a settlement of no faction keeps its own garrison (owner Rulings GI and GK). Keys named: `civ.loose_garrisons`, `civ.base_ag_tech`, `civ.sea_lanes`, `civ.site_map_terms`.
- 2026-11-22 - borders follow terrain (owner Rulings GN and GO). Keys named: `civ.border_friction`.
- 2026-11-23 - provinces follow the nations' border logic (owner Ruling HR). Keys named: `civ.border_friction`.
- 2026-11-22 - city-states and spheres of influence (finding F26, owner Ruling GL). Keys named: `civ.city_states`.
- 2026-11-22 - the orogen gullies' first lattice cell is at least 6 grid cells wide (`cartalith_terrain::orogen::MIN_LATTICE_CELLS`; the ice-area vertical streaks; `OUTSTANDING_WORK.md` "ice/white map streaks"). Keys named: `tect.orogen_relief`.
- 2026-11-22 - frozen towns are outside the switch story (owner Rulings GZ and HA, `TOWN_LAYOUT_SAVE_SCOPE.md`).
- 2026-11-28 - `ramp_strength` ships at 0.3 (owner Ruling IC item 6).
- 2026-11-30 - GF-9 (Ruling EA item 5): the geology processes were re-measured on today's app worlds and **none was switched on**, so no app world moved and Ruling CP's route A deletes nothing (`GEOLOGY_FIRST_SCOPE.md` §7 "GF-9 re-measured on today's app worlds"). Keys named: `geology_processes`, `relief_model`, `geology_karst`, `geology_carve` (all still off at both boundaries).
- 2026-12-13 - under World Structure, the plate margins the orogeny field is stamped along are traced with source v2.35's crossing-number junction test and its walk (the owner's "Pull in the multiridge belts", Ruling AP; `RC_ENGINE_CHANGES.md` §6b.1; MRB-1 of `cartalith-native/docs/evidence/multi-ridge-belts-2026-12-13/`), with one divergence from v2.71: its loop pass, which re-walks an open chain from every cell it leaves behind (11 points per skeleton cell on an 800 km world), walks the chain both ways instead. Classic worlds never build the field. Keys named: `tect.boundary_crossing_number` (hidden).
- 2026-12-13 - under World Structure, each collision margin is stamped as source v2.36's stack of four thrust sheets of fixed real width (half-belt `1.9 * blur_r * orogeny_width_scale_k`, floored at 8 cells and capped at 0.30 of the grid), instead of v2.10's one ridge with two satellites, and the orogeny field runs on V8's `exp`, `cos` and `hypot` so it is reference v2.71's to the bit (MRB-2 of `cartalith-native/docs/evidence/multi-ridge-belts-2026-12-13/`; `RC_ENGINE_CHANGES.md` §6b.2). Classic worlds never build the field. Built, **not yet switched on** (off at both boundaries): on a 40 075 km world the half-belt floors at 8 cells and the belt reads as one narrow ridge, which fails the batch's world-extent bar, so switching it on is the owner's call. Keys named: `tect.thrust_sheet_belt` (hidden). **Withdrawn the same day (owner Ruling KC D3, "Remove it", after `MOUNTAIN_BELT_REALISM_STUDY.md`): the sheets, the switch, the width helpers (`orogeny_width_scale_k`, `orogen_belt_half_width`) and their tests are deleted; the switch was never on in the app, so no world moves. The collision belt is redesigned in km as BR-1 to BR-6 (Ruling KC).**
- 2026-12-13 - under World Structure, a region map (one that does not wrap, narrower than 40 075 km) takes its plates from a planet-scale layout it is a window onto, instead of laying the archetype's whole plate count out inside its own rectangle (owner Ruling KC D1, "Window onto a planet"; BR-1 of `MOUNTAIN_BELT_REALISM_STUDY.md`; `cartalith_terrain::planet_window`). The plates are drawn on a 512 x 256 planet; the window is centred near a converging margin with continental crust on one side at least (weighted by closing speed, within 60 degrees of the equator); each map cell takes the plate nearest its warped planet position, with a km-based fine warp so a margin bends at every scale. Because a window is smaller than a plate, the crust is set per cell (the region's continentality field pulled toward each plate's own crust and re-cut so the archetype's land share plus a shelf is continental: continental crust is `1 / (1 - 0.306)` times the land, Cogley 1984), a margin is typed by the crust on its two sides where it runs (`compute_stress_typed`), and erosion resistance reads that crust (`resistance_from_crust`). An 800 km region sees one margin and no junction where it saw 21-27; land medians move toward Earth's (199-548 m at 800 km, before 255-911); a 40 075 km world is unchanged byte for byte. This changes where land is on every World Structure region world. Classic worlds never read it (Ruling KC D4: later). Keys named: `tect.planet_window` (hidden). **Amended the same day (owner: "Make sure image quality isn't any worse"):** the window's coasts were smooth blobs, so `window_crust` reads the continentality field through the margins' fine warp and adds a coast relief (value-noise octaves 160 km down to two cells, Hurst 0.5, faded to nothing 0.4 crust units from the coast's level) to the base field after its blur; coast box-counting dimension 1.05-1.24 against 1.00-1.10 before BR-1 and Earth's 1.01-1.27 (`cartalith-native/docs/evidence/br1-coast-detail-2026-12-13/`). Same switch, no new key; the planet and Classic worlds still do not move.
- 2026-12-13 - **built, not switched on:** under World Structure, on a map with a planet frame (a BR-1 window or the planet), collision and ocean-continent margins can be drawn as zones in km instead of `build_orogeny_field`'s stamps (owner Rulings KC D2, "2, but generative on tectonics", and KE; BR-2 and LB-2 of `MOUNTAIN_BELT_REALISM_STUDY.md`; `cartalith_terrain::belt`). Each margin point gets a cross-section: foreland basin, fold belt, internal zone, core, then the upper plate's retro slope and, where convergence across the margin is fast, a plateau; an ocean-continent margin runs trench, forearc, arc, plateau, retro-arc foreland. The upper plate is the continent by crust, else the plate pushing less (cause C4). Widths and slopes come from convergence, obliquity, crust and LB-1's column (salt halves the taper and mirrors it; thick cover reaches 1.8 times as far; a craton's thin cover gives basement-cored arches). The belt does not move the coast (`belt::keep_coast`: cells under the sea without the belt keep their belt-free values, but for the core) and its parameters are spread over 80 km (`SECTION_BLUR_KM`). Measured on five seeds (`cartalith-native/docs/evidence/mountain-belt-br2-2026-12-13/`): on the planet B6, B7, LB-B2 and B13 pass and coasts hold; at 800 km the belt fills most of a window whose land share is pinned (land medians 469-3 138 m against 240-559 m), so the switch is **off in the app too** until the owner rules. Classic worlds, the parity path and the switch-off arm are byte-identical. Keys named: `tect.belt_zones` (hidden, off at both boundaries).
- 2026-12-13 - new worlds give the supervolcano's caldera a scalloped, rough rim instead of an exact ellipse (landslide embayments as at Crater Lake, a chain of arcs as at Toba), and site a maar by groundwater: a river or the sea within 3 km makes the ground wet and the admissible ring-plain site nearest water is kept, instead of the first of eight bearings at one radius to survive the refusals (the "Volcano leftovers" row; before the refactor under Ruling KG; `cartalith-native/docs/evidence/volcano-leftovers-2026-12-13/`). Maars 1 -> 9 on six census worlds; the 246371 caldera lake departs from its ellipse by 0.098 of its area against 0.034. Keys named: `volc.super_scalloped_rim`, `volc.maar_water_sites` (hidden, on in `params::defaults`, off in `WorldParams::defaults` and for a save without the key).
- 2026-12-13 - **switched on by Ruling KF:** `tect.belt_zones` is on at the app boundary (`params::defaults`), and the
  engine draws BR-2's belts only where Ruling KF allows (`cartalith_terrain::belt::belts_on`, a pure function of the
  map's geometry, never a random draw):
  - always on the planet and on windows of 3 200 km and wider;
  - on a narrower window only where the traced margins hold at least 400 km of collision and the belt drawn there is
    at most a third of the window wide (both labelled judgements, calibrated on 15 seeds at 800 and 1 600 km);
  - otherwise the stamps run, byte-identical to the switch off.

  Measured (`cartalith-native/docs/evidence/mountain-belt-kf-2026-12-13/`):
  - 1 of 15 windows opens at 800 km and 5 of 15 at 1 600 km;
  - at 3 200 km and on the planet the bars equal BR-2's;
  - B13's land median at 3 200 km stays an owner question (the README's section 4).

  Still off in `WorldParams::defaults` and for a save without the key, so the parity path, the goldens and older saves
  do not move. Keys named: `tect.belt_zones` (hidden; on in the app, off in the parity defaults).
- 2026-12-13 - the Journey Planner reads a carve-levelled river's slope on the valley beside it: the bank is the lowest uncarved land in the nearest ring of cells that holds any, out to 2 km (it was the 3 x 3 neighbourhood, which the carve covers at 2048 x 1311), and before the floor slope it reads that bank's fall to the river's mouth (owner Ruling KI, "Better reading, RR-7 after"; no generation change, Ruling IO item 3). Why: on the map's carved network 25.7-31.5 % of navigable km at 2048 read the floor slope and B4's p50 fell to 0.54-0.74 m/s; with it 0 % and 0.99 m/s, 384 unchanged. New journeys only: the flag is copied into each journey (`JpPlan::river_reading_ki`, absent = off). Keys named: `civ.jp_river_reading_ki` (hidden). Evidence: `cartalith-native/docs/evidence/river-reading-ki-2026-12-13/`.
- 2026-12-13 - **LB-4, behind the same switch:** where BR-2's belts are drawn, the rock column takes a collision's rock
  from the belt's zones in km instead of GF-1's band of stress-blur cells (owner Ruling KE LD1 and LD5;
  `cartalith_terrain::geology::build_geology`'s `belt` input): gneiss and schist only in a collision's core (gneiss
  within 20 km of the margin), the fold belt, internal zone and retro wedge folded cover (LB-1's competent member over
  shale, limestone or sandstone by the foreland patch's latitude, `ForelandColumn::carbonate`), the foreland basin
  sandstone over shale. Measured in `cartalith-native/docs/evidence/mountain-belt-lb4-2026-12-13/`: LB-B5 on 13 of 13,
  land and hypsometry unchanged, karst and carve bars pass. The switch-off arm, the parity defaults and Classic worlds
  do not move. No new key: `tect.belt_zones`.
- 2026-12-14 - new worlds bound the height Ruling IL's kept share adds above the remap: the lift passes through a
  knee that keeps a small lift almost whole and never lets one pass 575 m (`cartalith_terrain::hypsometry::
  ki_lift_knee`, `KI_LIFT_CAP_M`; owner Ruling KI, "Fix before refactor"), so foothills and belt skirts no longer climb
  into the frost line. Fixed on the height side, as Ruling IN item 1 asks: the climate model is untouched. Measured
  (`cartalith-native/docs/evidence/frozen-heights-ki-2026-12-13/`): frozen land +14.3 / +15.0 / +15.3 % of Ruling II's
  at 800 / 1 200 / 2 400 km (IL +18.4 / +23.4 / +33.0 %); every newly frozen cell is explained by the lapse rate times
  the lift. Off in `WorldParams::defaults` and for a save without the key, so the parity path, the goldens and older
  saves do not move. Keys named: `hypsometry_ki` (hidden; on in the app, off in the parity defaults).
- 2026-12-14 - **BR-3 and LB-3, the fold field, on in the app behind a new key:** where BR-2's belts are drawn (Ruling
  KF's gate open), the belt carries trains of folds parallel to the margin (owner Rulings KB, KC, KE and KF; BR-3 and
  LB-3 of `MOUNTAIN_BELT_REALISM_STUDY.md`; `cartalith_terrain::belt::fold_relief`, added after the belt's 8 km blur):
  - wavelength 27 times the foreland column's competent member (Currie et al. 1962; `FOLD_PER_COMPETENT`), 1.15 times
    wider over salt, box folds over salt where the grid resolves them and folds verging away from the margin over shale;
  - each train broken into doubly plunging periclines by its own along-strike noise (`PERICLINE_KM`, `PLUNGE`);
  - axes turned by half the obliquity, at most 30 degrees (the transpression's stretching axis), so they step en echelon;
  - none on a craton's cover, none off a margin piece under 60-200 km (rings round short pieces), none where the
    wavelength nears three grid cells (so none on the planet's grid), and the field's mean is removed so the belt's
    width, slope and land do not move;
  - the rock reads it (LB-3; `geology::BeltRock::fold`): synclines in the fold belt, internal zone and retro wedge are
    shale over the competent member, crests the member.

  A new hidden key, `tect.belt_folds`, because a world saved on 2026-12-13 with `tect.belt_zones` on must regenerate
  as saved: on in `params::defaults`, off in `WorldParams::defaults` and for a save without the key. Measured in
  `cartalith-native/docs/evidence/mountain-belt-br3-2026-12-14/README.md`. Keys named: `tect.belt_folds` (hidden; on
  in the app, off in the parity defaults).
- 2026-12-14 - **the causal belt pipeline's switch, `tect.belt_causal`, and its first stage (CB-0), built off
  everywhere** (owner Rulings KK and KM; `MOUNTAIN_BELT_REALISM_STUDY.md` section 11). Ruling KK asks for the belts
  rebuilt in causal order behind one hidden switch, and Ruling KM O4 keeps it **off in `params::defaults` as well as
  in `WorldParams::defaults` and for a save without the key** until CB-9 flips it after the owner's acceptance: a
  world saved on a half-built pipeline would otherwise regenerate differently one milestone later. With it on, where
  BR-2's zones are drawn:
  - the relief stage reads them (`cartalith_terrain::orogen::apply_orogen_relief`, `gully_zone`): no gully term in
    the fold belt, internal zone, retro wedge, foreland basin and arches, and no 400 m lift where a zone is drawn,
    both ramped over 10 km (`ZONE_RAMP_KM`, a judgement), so BR-3's folds are not buried under the gully comb;
  - the late breach takes every zone cell into its mask (the engine's `late_breach_cells`).

  Without zones (Classic worlds, Ruling KF's shut gate) it does nothing. Measured in
  `cartalith-native/docs/evidence/causal-belts-cb0-2026-12-14/README.md`: the switch-off arm bit-identical; with it
  on, the folds read as ridges (B5 5/5, LB-B4 39/50) but too orderly (B1 1/5), closed basins in the belt 193 -> 24 at
  3 200 km, and the planet's ridge worse at x4, where no folds replace the gullies. Keys named: `tect.belt_causal`
  (hidden; off in the app and in the parity defaults).
- 2026-12-14 - **CB-2, the causal belt's envelope in metres, built behind the same switch** (owner Rulings KK, KM
  and KN; `MOUNTAIN_BELT_REALISM_STUDY.md` sections 11.1 stage 3, 11.2 items 1 and 2, 11.4). With the switch on and
  BR-2's zones drawn, no belt quantity reads the map's size: each margin's summit is the peak law at its own
  convergence and its length on the planet's grid (`planet_window::planet_margins`, read by windows and world maps
  alike), not at the map's width; its crest is 0.57 of that summit (measured on six DEM windows), with 150 km
  culminations, a section bounded by 300 km and a third of the length, and plunges at junctions, type ends and
  coasts (`belt::causal_sections`); no margin's crest is normalised to the map's strongest. The envelope joins after
  the normalisation in metres (`belt::join_envelope`), standing on the field without the belt and without the stamps
  under its zones (`belt::ground_under`), instead of through `compute_height`. The switch-off arm is bit-identical.
  Not moved here: the levelling and the world's `peak_m` anchor (section 11.2 item 1's last sentence), both CB-3;
  until then the ground under the envelope is unlevelled and the height bars CB-S2, B7, B10 and B11 fail
  (`cartalith-native/docs/evidence/causal-belts-cb2-2026-12-14/README.md`). Keys named: `tect.belt_causal` (hidden;
  off in the app and in the parity defaults).
- 2026-12-14 - **CB-3, the levelling before the causal belt's envelope and the planet unit anchor, built behind
  the same switch** (owner Rulings KJ, KK item 2, KM and KN; `MOUNTAIN_BELT_REALISM_STUDY.md` sections 11.1 stage 3,
  11.2 item 1, 11.5, 11.6 and 11.8). With the switch on and a causal belt drawn:
  - the ground under the envelope (`belt::ground_field`: `S0` without the stamps under the zones) is levelled with
    the world's own hypsometry switches and no belt protection (the engine's `level_land`, the one body both sites
    call), and only then does the envelope join in metres; the old remap site is skipped, so nothing levels the belt;
  - the world's sea level is solved after the volcanoes as before, not kept from `S0`: kept, it left a rim of low land
    round the coasts (+0.010 of the map on 3 200 km 31337), over bar B13a, and section 11.8's fallback is taken; the
    ground stays fitted to `S0`'s level (the level moves by metres, and re-fitting would mean levelling after the
    volcanoes);
  - the world's `peak_m` (`derived_peak_m`, where `causal_anchor` holds) is the peak law at the planet's collision
    energy and the planet's 40 075 km, so one seed has one anchor in every window; Ruling KF's gate still reads the
    map's own anchor (`gate_peak_m`), because BR-2's section width grows with the crest and the planet's anchor shut
    the gate on windows it had opened, so which maps draw a causal belt stays Ruling KF's rule until CB-4.

  Section 11.8's early kill for the anchor trips (frozen land on narrow windows where the gate is shut and the
  stamps scale with the planet's anchor); not reverted: the switch is off in the app and the choice is the owner's
  (O3). The study's stage 3 assumed the ground under a belt is the plains'; it is not (`S0` stands high under the
  belts, and the remap's fixed top is now the highest land with no belt), so CB-S2, B7, B10, B11 and B13b still
  fail, and how to scale that ground is an owner question before CB-4. Measured in
  `cartalith-native/docs/evidence/causal-belts-cb3-2026-12-14/README.md`. Keys named: `tect.belt_causal` (hidden; off
  in the app and in the parity defaults).
- 2026-12-15 - **CB-3b, the causal belt's ground read at the stamped field's scale, built behind the same switch**
  (owner Ruling KP; `MOUNTAIN_BELT_REALISM_STUDY.md` sections 11.1 stage 3 and 11.5's B13b). CB-3 normalised the
  ground on `S0`'s own range; `S0` has no collision crest, so its top was the highest land with no belt and every
  plain stood higher in the field's units than in the stamped world. An ablation on CB-3's worlds confirmed it before
  anything was built (no levelling: plains 26-231 % above the belt-free world's at 3 200 km; Ruling IL's keep share
  carried the rest through the remap). Now `belt::ground_field` reads each land cell as its height above the coast
  over the **stamped field's** (the field the map had with its old collision and ocean-continent stamps, its top
  computed in `tectonic_substrate` before the stamps are dropped), so the plains keep the heights they had with the
  old mountains; the sea and the coast do not move, and the map never stretches the ground past `S0`'s own range.
  The planet anchor stays (Ruling KP (a)). What beat what: a second remap top on belt maps (the other option CB-3
  named) would have moved the levelling, which Rulings IH to KI fixed, where this moves only the ground's units.
  Measured: B13b 1 -> 4 of 5 at 3 200 km and 5 of 5 on the planet, B10 and B11 on the planet much nearer f1; B13a
  fails on 31337 (+0.0081, the reference's 2 000-bin sea solve, not the ground), and B13b's two remaining failures are
  the planet anchor's (`cartalith-native/docs/evidence/causal-belts-cb3b-2026-12-15/README.md`). The switch-off arm
  is bit-identical. Keys named: `tect.belt_causal` (hidden; off in the app and in the parity defaults).
- 2026-12-15 - **CB-4, the tiers in place of the stamp fallback, and an exact sea level, built behind the same switch**
  (owner Rulings KM O1 and KP (a); `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.3). Where Ruling KF's gate is shut and
  `tect.belt_causal` is on, the world draws the **front tier**: the section's fold belt and front, the summit held at
  `PEAK_BASE_M`, the narrowest core, no plateau (`belt::Causal::front`: `causal_sections` reads the margin at
  `v_cm = 0`, so the peak law, the core and the plateau give the front tier by arithmetic and every bound, culmination
  and end stay the full tier's). It replaces the cell-sized collision and ocean-continent stamps, which the planet
  anchor scaled and which drove section 11.8's 800 km frozen-land jump (12.7 -> 20.2 %). The gate's thresholds are
  unchanged and choose the tier; `belts_on` stays the function (study 11.3 names it `belt_tier`; a `bool` beside it is
  the smaller change). Under the switch the world's sea level is solved on an **exact order statistic**
  (`cartalith_terrain::exact_world_structure_sea_level`), not the reference's 2 000-bin histogram that gives the coast's
  whole bin to land (B13a on 3 200 km 31337, +0.0081 in CB-3b); the reference solve stays everywhere else, golden-
  pinned, and the volcano estimate and the relief stage's `sea0` keep it. What beat what: keeping the stamps where the
  gate is shut (the anchor kill stays), or a cause-only rule with no window gate (study 11.3's alternative, Ruling KM
  O1 chose the thresholds); accepting the bin as a resolution effect (the owner's other option in CB-3b's section 10)
  was not taken because the exact solve is one small function and the bar is the owner's realism rule. The exact solve
  exposed one thing: on 800 km seed 2 the front tier's enclosed forearc sea (3.5 % of the map) was a hollow to the late
  breach (`orogen::breach_belt_pits`), which filled it into land (finished land share 0.336); with a causal belt drawn
  a cell more than the 50 m notch cap under the sea is now left out of the breach mask. Measured
  (`cartalith-native/docs/evidence/causal-belts-cb4-2026-12-15/README.md`): B13a 5 of 5 at 3 200 km (31337 +0.0009) and
  within 0.0035 on every 800, 1 600 km and planet window; 800 km frozen land 8.3 % against f1's 12.7 and CB-3b's 20.2;
  the switch-off arm bit-identical (digests 18 of 18); CB-T 0.86-1.32. Open, with numbers there: B13b +23.7 % on 810621
  (the anchor) and 3 of 5 at 800 km, the front belts' fold trains read as a washboard and spits at x1 on some windows,
  and Ruling KM O1 is re-judged on the sheets. Keys named: `tect.belt_causal` (hidden; off in the app and in the parity
  defaults).
- 2026-12-15 - **a world its km belts mostly protect keeps its lakes** (owner Ruling KQ (d);
  `cartalith_terrain::hypsometry::remap_land_heights`' `refit_free`). Where protected belt land alone holds the land
  median above Earth's, no curve reaches it: the fit ran to `GAMMA_MAX`, took the land outside the belts down to about
  60-250 m and the later passes drained its basins (seed 51203, Earth-like, 2 400 km at 384 cells: 1 lake cell of
  1 177). Such a world, where belts are drawn in km, is now fitted on the land the curve can move: 1 203 lake cells,
  the land outside the belts at 434 m. What beat what: refitting every world that way lifts the Classic medians to
  1.0-1.6 km and their frozen land past Ruling KI's guide; a lower `GAMMA_MAX` for all moves Classic worlds too (they
  fit 2.8-8); scaling the late breach's cap to the lake depth restored no cell, so it was not built. Cost: the whole
  land's median rises on the worlds it moves, at 3 200 km past Ruling KM O2's 1 006 m. Measured in
  `cartalith-native/docs/evidence/belt-lakes-51203-2026-12-15/README.md`. Off in `WorldParams::defaults` and for a save without
  the key. Keys named: `hypsometry_kq` (hidden; on in the app, off in the parity defaults).
- 2026-12-20 - **the thrust sheets on wide bare flanks, CB-6's step 5b, built behind a switch of their own** (owner
  Ruling LA (e), (o) and (p); `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.10, S1-S9). A new hidden key,
  `tect.belt_sheets`, because the sheets change stage 5 where `tect.belt_causal` and `tect.belt_folds` are already on,
  and a world saved with the folds alone must regenerate without them; it is off at both boundaries until the owner
  says, and read only under both. The sheets are a second pass of the folds' own machinery
  (`belt::structure::whalebacks` with a `Pass`: their own salt, lengths times `SHEET_K`, a forelimb), not a second
  generator; the folds' field and axes stay the folds' alone, bit for bit, and the two join by the higher before step
  7's fill. Sheets on forearc ground are accepted as a subaerial accretionary prism (Ruling LA (p)), a departure from
  round 4 row 3. What beat what: drawing the sheets from round 4's fold ground at a larger spacing (they would have
  stood where the folds stand), or one pass with the sheets as a third zone (the folds would have moved). The flank
  geometry (S1) is the prototype's `flank.geometry` and `own_ground` written from the specification's text and checked
  against it on the same stage-3 dump (`cartalith-native/docs/evidence/causal-belts-sheets-rust-2026-12-20/README.md`).
  Keys named: `tect.belt_sheets` (hidden; off in the app and in the parity defaults).
- 2026-12-21 - **CB-9: the causal mountain belts switched on in the app** (owner Rulings KM O4, LA (am), (ap), (aq)).
  `tect.belt_causal`, `tect.belt_sheets` and `tect.belt_rock` are on in `params::defaults`, **still off in
  `WorldParams::defaults`** (the JS parity boundary: no golden moves) and off for a save without the key, so an older
  world regenerates as made (pinned by `params_mapping.rs`'
  `an_old_save_without_the_causal_belts_regenerates_as_made_and_is_offered_all_three`, a pre-flip digest literal).
  Ruling LA (ap): the "New mountain ranges (early version)" toggle is hidden (`NOT_OFFERED`), and the three switches
  move together: `tect.belt_causal`'s `set_fn` writes all three and `params::rules_behind` offers them as one group
  (`params::BELT_PIPELINE`), while a save still loads each key as written. Classic worlds never read them. Evidence:
  `cartalith-native/docs/evidence/cb9-switch-2026-12-21/`.
- 2026-12-22 - **lava domes are at most 300 m high, on every world, with no switch** (owner Ruling LC item 35; built with C-5).
  Planets drew them up to 11 km high. No JS golden moves. Evidence: `cartalith-native/docs/evidence/refactor-r1.5-c5-2026-12-22/`.
- 2026-12-22 - **a planet's distances see across the date line, with no switch** (owner Ruling LC item 32; RX-07, RX-08, FU-01): the
  distance to water, copper and sea, the tide (the mudflats' too) and the travel cost. Regional maps are identical. The wrap is an
  argument and every JS golden passes `false`, so none moves. Evidence:
  `cartalith-native/docs/evidence/refactor-r1.5-seammaths-verify-2026-12-22/`.
- 2026-12-22 - **climate, hydrology, civ and assets use our own maths functions, with no switch** (owner Rulings LC items 21 and 37, LE item 2;
  FX-10b and FX-10c, first half), so that one seed gives one world on every device. `js_pow` follows the `pow` V8 ships itself, not
  the platform's one that `node` calls by default, because that one differs per device. No JS golden moves. Evidence:
  `cartalith-native/docs/evidence/refactor-r1.5-fx10bc-2026-12-22/`.
- 2026-12-22 - **the causal order of the last stages, on in the app since SW-1 (2026-12-23)** (owner Ruling LC items 11, 22, 31, 38 and 43; C-2). Erosion, the
  climate of the eroded land, the ice, the repairs, the young volcano forms, then the rivers, then the closing climate, where the reference
  carves its rivers in the middle and repairs after them. An old save regenerates with it on (the R1.5 amendment above). Keys named:
  `gen.causal_tail` (`WorldParams::causal_tail`; hidden, off in `WorldParams::defaults`). Evidence: `cartalith-native/docs/evidence/refactor-r1.5-c2-verify-2026-12-22/`.
- 2026-12-22 - **how deep rivers cut, in the causal order; acts only with `causal_tail`, so on in the app since SW-1** (owner Ruling LC items 31, 38 and 41;
  LC-31). The reference lowers a river's bed by a fixed share of the height scale at every cell, so level land gets a trench, deeper the
  closer the map. In the causal order a bed falls by the river's discharge and the distance (Lacey's regime slope) and lies a river's depth
  under its banks (Leopold and Maddock); on steeper ground it follows the ground, a valley is as wide as its river is there, and a last
  diagonal step to the sea is open. The belt breach there opens valleys that step over a corner instead of reading them as hollows and
  filling them. No switch of its own; the reference's order and the goldens do not move. Evidence:
  `cartalith-native/docs/evidence/refactor-r1.5-lc31-2026-12-22/README.md`.
- 2026-12-23 - **on in the app since SW-2 (the same day): a rebound lifts the beds with the land** (C-8, first half; FR-1's fault 5b). Isostatic rebound
  raised the land and left the boundary between two beds where it was, unless the rock processes were on (they are off in the app), so karst, the
  runoff and every reader of the open rock saw the cap where the bed under it lies open: 0.03 to 0.16 % of the land. On, the boundary rises
  with the land. No world without a rock column changes, so no golden can. Keys named: `gen.rebound_lifts_beds` (`WorldParams::rebound_lifts_beds`). Evidence: `cartalith-native/docs/evidence/refactor-r1.5-c8-2026-12-23/README.md`.
- 2026-12-23 - **on in the app since SW-2: the civilisation reads the world's rock column** (Ruling LC item 7, Q-3; C-8, RX-04). A new
  world's or a re-populated civilisation takes building stone, ore and soil from the rock that lies open on the finished land, in the seven
  classes of Ruling BJ's projection, instead of the reference's label, which guesses the rock from height, rain and age and which the map's own
  rock contradicts. A stored civilisation keeps the rock it was placed on (`rock_column` in `entities/settlements.json`), a world without a
  column keeps the label, and the drawn map keeps it too (GF-9). Keys named: `civ.rock_column` (`CivParams::rock_column`). Evidence: as above.
- 2026-12-23 - **the stream power's uplift follows the belt's envelope, with no switch; dormant** (Ruling LC item 10; RX-05). With `tect.belt_causal` on and
  `stream.uplift` above 0, the uplift lifts the ground where the range stands (`stages::relief::uplift_envelope`) instead of along the signed boundary stress. The strength
  keeps its meaning, the rate at the pattern's peak, but the envelope covers less ground, so one setting lifts less land in total. `stream.uplift` is 0 at both boundaries,
  so no default world and no golden moves; **a saved project with Uplift above 0 regenerates to other land.** Evidence: `cartalith-native/docs/evidence/refactor-r1.5-ak1-2026-12-23/`,
  checked in `refactor-r1.5-ak1-verify-2026-12-23/`.
- 2026-12-23 - **on in the app since SW-2: the continents wear their sediments** (owner Ruling LC items 43, 53 and 54; C-10). `build_geology` started every
  continental cell as granite and laid cover only in ground lower than a wide average that counted the sea floor, with widths in cells: planets had 23 % sediments and 68 %
  crystalline rock (the Earth 71 and 22, GLiM without water and ice). On, a new stage before the mountains (S4l) lays sandstone, limestone and shale by basins, arches and
  shields in planet kilometres; what was worn off since follows height over the last sea's level **and** age (distance from a margin, a judgement: the engine has no clock for
  uplift) and the belt's own zones (a basement-cored arch by how far the belt lifted it, under the thin cover it was drawn for); two beds are kept, as today. 68 % sediments, 30 % crystalline, 25 % limestone. It moves land: karst, runoff, valley widths, and in belts their
  erosion off the folded beds. No golden can move (the parity path has no column). Key named: `gen.geology_cover` (`WorldParams::geology_cover`). Evidence, with the bars it misses:
  `cartalith-native/docs/evidence/refactor-r1.5-c10-2026-12-23/README.md`.
- 2026-12-23 - **SW-1: R1.5's first three fixes switched on in the app together** (owner Ruling LC items 1, 12, 31, 34, 35, 38, 41 and 43):
  `gen.causal_tail` (the two entries of 2026-12-22 above), `crater.own_age` (C-6b: a crater starts at the measured depth for its size and wears by
  its own age and by the ground it struck) and `volc.age_weathering` (C-5 with NQ-6: a volcano wears by its own years, by kind; a dome or a maar may
  cross a planet's seam). On in `params::defaults`, off in `WorldParams::defaults`, so no golden moves; hidden. **They are the exception to "a save
  without the key loads it off"**: a saved world regenerates with them whatever its save says (`params::R15_FIXES`), so a regenerate no longer gives an older
  world back bit for bit. Until then a project keeps the land it was saved with. A world records how its volcanoes were stamped
  (`WorldState::volcanoes_aged`), so the furrows drawn close up follow the ground and not the switch. Evidence:
  `cartalith-native/docs/evidence/refactor-r1.5-sw1-2026-12-23/`, checked in `refactor-r1.5-sw1-verify-2026-12-23/`.
- 2026-12-23 - **on in the app: a planet's land fits at the date line** (owner Ruling LC items 32, 43 and 44; LC-32 with OG-11b). The reference
  reads 1.5 turns of a noise that repeats every 2 round a planet, and measures the crust's age and everything near the edge as far as the map's
  edge only, so the land stepped by 130 to 700 m there. On a whole-world map the noise now fades into itself over the last eighth, the age runs
  across, and volcanoes, craters, river valleys, the belt breach and the repairs of volcano flanks go over the line. A volcano over the line is one
  volcano, also in the zoomed tiles. Lava flows, lava benches, a maar's kept lake and a flood basalt still end there. No regional map reads it.
  Keys named: `gen.seam_fit` (`WorldParams::seam_fit`). Evidence: `cartalith-native/docs/evidence/refactor-r1.5-lc32-2026-12-23/` and
  `refactor-r1.5-og11bc-2026-12-23/`.
- 2026-12-23 - **on in the app: one open sea** (the same rulings; OG-11c). The belt breach and the drying of craters each had a rule for which water is
  sea and which is a hollow to fill, and both took a sea that touches no edge of the map for a hollow. Now the open sea is made once
  (`cartalith_terrain::open_sea`): what touches a pole on a planet or a side on a region, **and the largest sea wherever it lies**. A smaller sea that
  touches the map only at a planet's date line is no longer open; the water map calls it a lake as well. Keys named: `gen.largest_sea_open`
  (`WorldParams::largest_sea_open`), read on regions; a planet has the rule with `gen.seam_fit`. Evidence:
  `cartalith-native/docs/evidence/refactor-r1.5-og11bc-2026-12-23/`, checked in `refactor-r1.5-og11bc-verify-2026-12-23/`.
- 2026-12-23 - **on in the app since SW-2: a caldera that collapses below the sea stays there** (owner Ruling LC item 51; C-9). The coast hold (Ruling IH)
  sets land that has sunk since the heights were levelled one metre above the sea. It took a caldera's floor for such land, so the floor came back as a flat
  plain. Now S13 takes the floors inside a caldera's rim out of the hold, and S24 gives them a depth: what lies down to 100 m keeps it, the deepest of a
  world comes to 300 m (the owner's choice), the rest between by the logarithm of their own. A bay where the rim is open, a lake where it is closed. The
  hold does not keep fjords from opening: ice takes at most 8 cells of a world below the sea. Key named: `gen.collapse_below_sea`
  (`WorldParams::collapse_below_sea`). Evidence: `cartalith-native/docs/evidence/refactor-r1.5-c9-2026-12-23/`, checked in `refactor-r1.5-c9-verify-2026-12-23/`.
- 2026-12-23 - **SW-2: four more of R1.5's fixes switched on together** (`gen.geology_cover`, `gen.rebound_lifts_beds`, `gen.collapse_below_sea`,
  `civ.rock_column`; Ruling LC items 51, 53 and 54), as SW-1's: on in `params::defaults`, off in `WorldParams::defaults`, hidden, and a saved world has them when it is
  generated or populated again, whatever its save says (`params::R15_FIXES`). Opening a project moves nothing: its towns keep the rock they were placed on. Evidence:
  `cartalith-native/docs/evidence/refactor-r1.5-merge10-2026-12-23/`.
- 2026-12-26 - **on in the app: the hills outside the mountain belts follow the rock** (owner Ruling LC items 7, 57, 58 and 59; C-4). The noise that shapes the country outside
  the drawn belts read no rock, so granite and shale had the same hills. On, each hill there wears down towards the low ground beside it at the rate of the rock it shows
  (`cartalith_terrain::country::wear`: granite keeps 93 % of a hill, sandstone 82, shale 54), and the land rises again by four fifths of what its district lost, spread over 200 km.
  It reads the belts' stage 6 column (`BeltBeds::erosion`), **not `resistance_field`**, which knows plates and ages but no beds. The wear and the rise fade out over 20 km (three cells
  at least) towards a belt and the sea; belts, the sea and flat ground stay as they are. A Classic world and a parity world draw no causal belt and cannot reach it, so no golden moves.
  A fix in the sense of SW-1's entry: on in `params::defaults`, off in `WorldParams::defaults`, hidden, in `params::R15_FIXES`. Key named: `gen.relief_reads_rock`
  (`WorldParams::relief_reads_rock`). Named with it: the four fifths and the 200 km are textbook densities and a judgement, no source; the largest rise found is 283 m on a region and
  312 m on a planet; where hard rock meets shale new steps one cell wide appear. Evidence: `cartalith-native/docs/evidence/refactor-r1.5-c4-2026-12-23/`, checked twice (`cartalith-native/docs/evidence/refactor-r1.5-c4-verify-2026-12-24/`,
  `cartalith-native/docs/evidence/refactor-r1.5-c4-verify2-2026-12-26/`), switched on in `cartalith-native/docs/evidence/refactor-r1.5-c4-on-2026-12-26/`.
- 2026-12-27 - **on in the app: the young volcanoes stand on what the ice left** (owner Ruling LC items 11, 35 and 60, CO-2; C-7). The reference and the port
  stamped every volcano before the rivers and the ice, so a cone of 200 years was cut like a mountain of a million. On, a scoria cone, stratocone or shield under 10 000 years
  (`volcano_age::FRESH_YEARS`; the last ice went some 11 700 years ago) is off the land while the past wears it, and is laid on what is left: every place under it rises by the cone's thickness
  there and by nothing more (`cartalith_terrain::young_cones`; ash mantles hill and valley alike, Wright, Smith and Self 1980). It fills no valley. No draw, row, mark or sea level moves.
  A fix in the sense of SW-1's entry: on in `params::defaults`, off in `WorldParams::defaults`, hidden, in `params::R15_FIXES`, so no golden moves. Key named: `volc.young_after_ice`
  (`VolcanismParams::young_after_ice`); it acts with `gen.causal_tail`, `geology_model` and `tect.orogen_relief`. Named with it: valleys show through a young cone, the last river pass cuts gorges into fresh
  cones as it does today, an old caldera no longer cuts a young cone (summits up to 1.5 times the plan), and generating takes up to 3.5 % longer. Evidence: `cartalith-native/docs/evidence/refactor-r1.5-c7-2026-12-26/`, checked and
  mended twice (`cartalith-native/docs/evidence/refactor-r1.5-c7-fix-2026-12-27/`, `cartalith-native/docs/evidence/refactor-r1.5-c7-fix2-2026-12-27/`), passed by its third check (`cartalith-native/docs/evidence/refactor-r1.5-c7-fix2-verify-2026-12-27/`), switched on in `cartalith-native/docs/evidence/refactor-r1.5-c7-on-2026-12-27/`.
- 2026-12-27 - **on in two looks: a softer relief** (owner Ruling LC item 65, "D: softest"). Drawing only: no height, no world and no saved file moves. Four values in `render.rs`, three in
  `TerrainAppearance::vibrant_base` (Natural Vibrant, Satellite relief) and one in `satellite_relief`. (1) `tile_meso_match` 1: a zoomed tile divides its middle light band by the band's own step, as the map and the
  export already did; the reference does not (its slip, kept until now as the tile section's departure 2), so steep ground was lit up to four times too strongly. (2) `zoom_detail_hold` 2: on
  steep ground the added fine relief is asked under two of its limits and rounded, where the limit used to cut it off flat into a maze of walls. (3) `exag` 2.4 for the reference's 3.4. (4) Satellite relief's
  `land_tone_contrast` 0.25 for 0.5. `TerrainAppearance::default()`, the Quality tier and Antique Parchment looks and `js_reference()` keep the reference's values, so no golden moves. A project stores only the values its
  user set, so an untouched one takes the new relief on opening, and a value the user set stays, even at 3.4; a look saved to a file holds every value without saying who set it, so it is drawn as it was saved. Named with it: flatter
  whole maps and exports, a paler Satellite relief, less rugged planet mountains close up, and less detail at 16 times zoom than at 4 on the steepest ground (first told as "one very steep map"; it is most worlds' steepest place, and was before: `refactor-r1.5-soft-relief-mend-2026-12-27/`). Evidence: `cartalith-native/docs/evidence/refactor-r1.5-soft-relief-2026-12-27/`, switched on in `cartalith-native/docs/evidence/refactor-r1.5-soft-relief-on-2026-12-27/`.
  **With it, in the 3D view only:** the drape is no longer the 2D picture to the byte where land is brighter than 0.76 of white (snow; 0.84 at first): the 2D light clips such snow at white, and the shader undoes that and rolls it off below white. Evidence: `cartalith-native/docs/evidence/refactor-r1.5-soft-relief-3d-snow-2026-12-27/`.
  **Steep snow in 2D and exports** (after the independent check): `snow_form` 1 in `vibrant_base` rolls sunlit snow on ground of 30 to 45 degrees and more off below white (`render.rs::snow_shoulder`, the 3D shader's curve), because D's weaker shade left it one white. The curve itself leaves ground without snow alone, but the picture does not keep every byte: the local contrast carries the snow's change to its neighbours, up to 28 % of the other pixels of a snowy frame, by 7 of 255 at most. Beaten: from 15 degrees (moves a third of the owner's coast mountain sheet by more than 3 levels, for 3 %), from 45 (a fifth stays white).
  **The 3D camera turns about the drawn ground**, not the highest vertex near it on three tile levels (`View3DCamera.clamp_to_ground`), which dropped by hundreds of metres when the coarsest level left. The camera is held clear of that same ground, and a pitch or distance the ground forces on it is given back once the way is clear (`_asked_pitch`, `_asked_dist`); held against the highest vertex, it entered a deep valley at 8.2 km for the 5.4 asked and stayed there. Evidence of the first two: `cartalith-native/docs/evidence/refactor-r1.5-soft-relief-mend-2026-12-27/`.
  **The added fine relief stays off close up in 3D** (owner finding F20, 2026-11-21, confirmed as Ruling LC item 66): it fades from tile level 4 and is gone from level 7 (`lod_bridge::view3d_detail_scale`). For a day a deep tile kept half of it, because under the softer light a snowy summit without it is nearly blank; the owner chose the calm ground. Strength and limit fade together: with the strength alone steep ground still had 95 % of its bumps at level 6 and lost them all at level 7, now 74 % at level 5 and 26 % at level 6. Evidence, with the camera's change below: `cartalith-native/docs/evidence/refactor-r1.5-soft-relief-bumps-off-2026-12-27/`.
- 2026-12-27 - **on in the app: a volcano is no higher than the highest of its kind, the sea is as deep as Earth's, lava runs downhill, and no new town stands at a living crater** (owner Ruling
  LC items 61, 62 and 67 to 71; C-11, C-12, C-13 and the lava course). One unit of height is `peak_m / (1 - sea level)` metres on both sides of the coast. The reference draws a volcano in metres and divides by the
  peak alone, so a drawn metre came to 1.55 m at its own sea level of 0.42 and to 5.8 m at 0.84, and the sea floor of such a map lay up to 77 km deep. On: a drawn metre is always the 1.55 of an ordinary map,
  no higher than Paricutin, Kilimanjaro and Mauna Kea stand (`cartalith_terrain::height_limit_m`), and volcanoes that overlap share that height (`volcano_piles`; the joining formula is a judgement). The sea
  floor is brought to Earth's mean depth (3 682 m, Charette & Smith 2010) and its deepest place (10 935 m, Greenaway et al. 2021) where it passes them, times the "Ocean depth" slider, before the volcanoes stand on it
  (`sea_floor::settle_sea_floor`); no coast moves, and an ordinary map keeps every bit of its sea. A flow of lava turns downhill where its way leads up (`lava_flows::TraceInput::course`). Every pass that places a
  settlement reads the zone at craters (`crater_zone`; 4 km is the permanent danger zone at Kanlaon and Bulusan, PHIVOLCS).
  Fixes in the sense of SW-1's entry: on in `params::defaults`, off in `WorldParams::defaults`, hidden, in `params::R15_FIXES`, so no golden moves. Keys named: `volc.height_limit`, `gen.sea_floor_earth`,
  `volc.lava_course`, `civ.crater_keep_out`. The colours of a stored sea hang on what made it (`WorldState::sea_floor_settled`, saved), never on the switch. With them the lava of every style
  (`TerrainAppearance::lava_style`), drawing only. **Two of the five are drawn, so an existing project shows them on opening: the lava of the styles and the lava's course; its land does not move.** Named with it: with the limit the step that dries a
  living crater keeps to the crater (`edifice_pits::dry_active_craters`). Evidence: `cartalith-native/docs/evidence/refactor-r1.5-c11-2026-12-27/`, `cartalith-native/docs/evidence/refactor-r1.5-sea-depth-2026-12-27/`, `cartalith-native/docs/evidence/refactor-r1.5-volcano-groups-2026-12-27/`, each with its
  check (`-verify-`), switched on in `cartalith-native/docs/evidence/refactor-r1.5-volcano-golive-2026-12-27/`.
- **The date line and the open sea are fixes in the sense of SW-1's entry:** on in `params::defaults`, off in `WorldParams::defaults` (JS goldens run wrapped worlds), hidden, and a
  saved world regenerates with them whatever its save says (`params::R15_FIXES`). Evidence of the switch-on:
  `cartalith-native/docs/evidence/refactor-r1.5-seam-on-2026-12-23/`.

## 7q. Landmark generation has no parity contract (owner ruling 12, 2026-09-06; recorded here 2026-09-24)

Causally-placed landmarks (`cartalith-civ/src/landmark.rs`,
`LANDMARK_GENERATION_SCOPE.md`) are **exempt from §7's golden-value parity and
from §7a/§7d's equivalence tests.** There is nothing to diff against:
`FUNCTION_INDEX.md` returns nothing for "landmark", so the reference has no
landmark generator. Ruling 12 in `LARGE_ITEM_RULINGS.md` decided this and asked
for a note here, because §7a/§7d is where a lane looks. The note went unwritten
for eighteen days; the 2026-09-24 alignment audit found the gap.

**What the exemption does not lift.** The project's standing bar still applies,
and ruling 12 says so:
- property tests of what a placement must satisfy;
- mutation-tested constants, with every pinning test asserting a literal and not
  the constant against itself;
- probes on the drawn output, since `cargo test` cannot see the shell.

**Where it stops.** The exemption covers what landmarks *are* and *where they
go*. It does not cover the inputs they read. A landmark placer that consumes a
ported, golden-verified field (flow, the mountain-pass corridor detector, the
mineral resources) must not change that field's computation. §7's ordinary
discipline still governs those subsystems.

## 7r. The touch shells take a dp unit by two mechanisms, one per composition (MS-1 stage S2, 2026-11-07)

`MOBILE_SHELL_MS1_SPEC.md` §3.3; Ruling DV scheduled MS-1, and Ruling DY answered its questions.

- **The phone** keeps its own multiplier. `DccShell._phone_scale` becomes the density, capped at short side ÷ 412
  (MQ-3 (a)), and every `_pscale()`, `_ptap()`, `_pfont()` and `phone_present()` follows without an edit. The phone's root
  window keeps a factor of 1, so nothing is scaled twice.
- **The tablet** takes the viewport's content scale: the root `Window`'s `content_scale_factor`, in mode `DISABLED`, set
  to density × UI scale. In a `--vp` probe host the same effect comes from the `SubViewport`'s `size_2d_override` with
  stretch. Every `TABLET` figure, `role_px()` touch value and static-factory literal then reads as dp, with no call-site
  edit.
- **The PC** keeps a factor of 1.

**What it beat.** One root factor for both would have meant re-pointing the phone's 41 present sites and 25 consumer
lines, and every raw-pixel draw in the phone chrome would have grown, losing the 6T's pixel identity. A per-call-site
density for the tablet would have meant auditing 205 `role_px()` lines, the `_scaled()` lines and every factory literal,
which is DS-03 restated.

**Measured before the choice was built** (`cartalith-native/docs/evidence/ms1-2026-11-07/`, S0):

- `DISABLED` at a factor of 2 scales the canvas exactly. The engine raises the root's oversampling by itself, and a
  12 px label's edge test reads 0.925.
- `CANVAS_ITEMS` scales against the project's 1152 × 648 base instead, a factor of 2.083, so it is not used.
- Embedded dialogs, popups and colour pickers inherit the factor.
- Input maps back to canvas units.
- `size_2d_override` with stretch draws the same pixels as the root factor: 0 of 120 000 differ.

**What had to follow** were the three places that mix canvas units with physical pixels:

- `ViewportHost._update_lod()` multiplies by the final transform;
- `DccApp._capture_preview_png()` maps its crop through it;
- `view3d.gd` lays its `SubViewportContainer` out at size × factor and draws it at 1 / factor, so the 3D image is
  rendered at physical resolution.

Off a device without `--density`, the tablet's density is the legacy 1.0, so no existing probe moves.

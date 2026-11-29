> **Frozen 2026-11-29 (Ruling IG).** The full text of `DECISIONS.md` as it stood before its lean rewrite,
> verbatim below this note. Do not edit it; the current, lean file is `DECISIONS.md`. Paths inside it are the paths of
> the day: a document no longer at the root is in `archive/` (`archive/README.md` maps each move).

# Decision log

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

Parity makes the existing engine ground truth the port is checked against
mechanically. `PARITY_TESTING.md` covers how, and why exact bit-identity — the
standard the HTML project holds itself to JS-to-JS — is not achievable across
languages.

## 7a. Principled equivalence for GPU/optimized paths (owner decision, 2026-08-16)

§7 above still governs the CPU reference pipeline — every subsystem ported
this session (tectonics, climate, erosion, hydrology, rendering, real HTML
export round-trip) stays golden-verified against the JS engine and that
work is not being discarded or devalued.

What changes: for GPU-accelerated or otherwise re-optimized paths, exact or
tolerance-bound numerical matching against JS is **not** a requirement when
it becomes impractical. The GPU-compute pilot (`GPU_COMPUTE_PILOT_SCOPE.md`,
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

This reopens a redesigned, GPU-native hash/noise function as a real option
— the GPU pilot's "not viable" verdict was specifically about reproducing
JS's exact rounding, not about GPU noise generation being impossible in
principle. A GPU-safe hash is legitimate future work; scope it properly
(same discipline as every other milestone this session — a scope doc, not
an improvised inline rewrite) rather than retrofitting it into whichever
crate happens to be open at the time.

**2026-11-23 - new PC worlds now default to the CPU path (owner Ruling HP, supersedes Ruling EY's "the PC keeps the GPU").** `EngineBridge.default_gpu_on()` is false on every device, so a world made without touching Preferences is the same world on the PC, tablet and phone for one seed (measured: `docs/evidence/cpu-default-2026-11-23/`). The GPU path stays available as `Preferences > GPU acceleration`; an explicit stored choice is kept, and a saved world carries `use_gpu` in its parameters, so a world made on the GPU reopens on it. The §7a principled-equivalence licence is unchanged (the GPU path is still a different world by design); only the boot default moved, a §7p deliberate change with no golden affected (`WorldParams::defaults` was always `use_gpu` false). The PC default of GPU on is not kept as an option.

## 7b. Territory/border generation: cost-distance, strength-weighted (owner decision, 2026-08-16)

> **Correction notice (2026-08-19, cross-repo documentation audit).** The
> premise below — "no algorithm for this at all" — is **false**. The
> reference has a real, wired auto-generation function,
> `_civAutoPolity` (reference HTML line 20665, bound to the "Recalculate
> Territories" button at line 26662), which runs `buildTravelCost` plus a
> multi-source binary-heap Dijkstra seeded from **every settlement**
> (diagonal-weighted, capped at `MAX_REACH = GW*0.35`) and writes the
> territory raster through the local alias `terr` — the reason an earlier
> grep for `civTerritory[` write sites (`PHASE2_SCOPE.md` milestone 9)
> missed it. RC's own vendored `docs/research/political-fragmentation.md:48`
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

The reference has **no algorithm for this at all** — territory ownership
is set only by hand-painting with a brush tool, or restored from a save
file (`_civGenerateProvinces` partitions an *already-painted* territory
raster; nothing computes that raster programmatically). This is genuinely
new design, not a port, and falls under §7a's "principled equivalence"
latitude — there is no JS behaviour to approximate here at all, only
academic grounding to build from.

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

**Verification standard**: per §7a, this can't be golden-tested against
JS (nothing to compare against) — judge it by whether borders look
geographically plausible on real generated worlds (following terrain
features, stronger factions visibly larger) once implemented, the same
"equal-or-better visual result, judged by looking at it" standard §7a
already established.

**Blocked on**: Phase 2 milestone 11 (the travel-cost/Dijkstra
infrastructure this depends on) landing first — see `PHASE2_SCOPE.md`.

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

`GENERATION_PIPELINE_ARCHITECTURE_RESEARCH.md` §3.2.1 found, and this pass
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

**What it is worth**, measured on this machine with
`cargo run --release --example timing_bench -p cartalith-engine`, best of 3
after a warm-up, `WorldParams::defaults`:

| Size | Before | After | Saved |
|---|---|---|---|
| 512² | 0.3641 s | 0.3280 s | 36 ms (9.9 %) |
| 1024² | 1.1396 s | 1.0385 s | 101 ms (8.9 %) |
| 2048² | 4.8275 s | 4.3955 s | **432 ms (8.9 %)** |

One `compute_flow` call at 2048² measures 402 ms on the same machine, which is
what the saving should be and is.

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

**Also found and deliberately not taken**: §3.4 of the same research notes that
`compute_temperature`'s first call is likewise unread on the default path.
Left alone — it is one O(N) per-cell pass rather than a global sort-and-walk,
and skipping it would mean restructuring `apply_ocean_currents`' `&mut
temperature` argument. Recorded so the next reader knows it was considered.

## 7g. New opt-in coupling between subsystems is an approved pattern (2026-08-24)

`GENERATION_PIPELINE_ARCHITECTURE_RESEARCH.md` §4 asked, as its item 5,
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
the three bars above. Raised via `PARITY_AUDIT.md` pass 2 (§13, finding F3),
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

**Relationship to §7d.** This is §7d applied to file handling, which §7d's own
closing paragraph names as one of the areas it governs: the reference's flat
archive was shaped by a single-file browser app that had one concept to store,
the behavioural contract ("a project survives save and reload") is preserved
and enlarged, and the implementation is free to differ. The §7d test — "would a
user of the HTML app find this feature present and its result equivalent or
better?" — is answered by the format now carrying the civilisation layer,
history and annotations that the flat one dropped on the floor.

**One constraint the format took on from this decision, worth naming.** A
second implementation in JavaScript makes JSON's single number type a format
hazard rather than a language quirk: integers above 2^53 are unrepresentable
there. `SAVEFILE_COMPAT.md` §14.1 therefore *constrains the format* — every id,
index, count and year must fit the safe-integer range — rather than warning
implementers about it. §14.2 additionally requires readers to accept `1.0`
where an integer is specified, which is the durable form of the fix for
`GUI_GAP_REGISTER.md` KV-04, where exactly this class of bug silently discarded
every knowledge link a user had ever made.

## 7i. Routes are pass-aware, using the reference's own corridor detector (owner decision, 2026-08-26)

**The owner's words:** *"routes should be terrain aware. A steep cliff or
mountain or any other feature would probably always have a most passable point
and humans have a tendency to use those points naturally."*

**The obvious candidate, and why it was rejected on evidence.**
`_civEnhancedTravelCost` (reference line 20958) already carries a mountain-pass
test — a cell whose immediate neighbours along one axis are both `0.018`
higher, more than `0.15` above sea level — and cuts that cell's slope penalty
to `0.40×`, with its own comment saying why: *"Natural through-routes;
road-builders exploit them."* It is used by exactly one caller, the automatic
trunk-road network builder, and the manual Route/Way tools' grids
(`_civLandCostGrid`, `_civMixedCostGrid`) have never seen it. Wiring it in was
a two-line change and was the first thing tried.

**It was then measured, and it is dead.** On a ridged-noise fixture it fired on
**20 cells out of 12 288**. On a real generated 512×384 world it reached **zero
of four** long crossings — not "changed them slightly": zero. The reason is
structural, not a tuning miss: it is a *one-cell* test, and generated terrain
is smooth at one-cell scale. A real pass — hundreds of metres of col between
two summits — does not look like a local minimum between two immediate
neighbours. Shipping it would have satisfied the request on paper and changed
nothing on the map, which is the failure mode this port has a working rule
about.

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

**Measured on the shipped path** (`cartalith-godot/tests/pass_relief_measure.rs`,
seed 24601 at 512×384, 169 558 land cells):

| measurement | value |
|---|---|
| land carrying any corridor value | 30.8% |
| mean corridor over land | 0.064 → a **4%** slope discount on the average cell |
| land above half strength | 1.02% → **30–60%** off, where the pinch points are |
| long crossings whose route changed | 2 of 4 |

That is the shape the term has to have: invisible almost everywhere, decisive
at the ~1% of cells that are real passes. The test asserts loose bounds around
those numbers, so a later terrain-pipeline retune that makes the field dead —
or makes it broad — fails there rather than being noticed by eye.

**Cost.** `build_route_corridors` runs once per `RouteInputs::build`, i.e. once
per way/route commit or re-route, not once per Dijkstra leg. It is suppressed
for `RouteMode::Water` (no slope term to relieve) and for worlds under 128
cells wide, where its own `max(2, gw/64)` reach collapses to two cells and it
would be measuring noise rather than a range.

**Not taken in the same pass:** `_civEnhancedTravelCost`'s other two terms —
the swamp/floodplain penalty and the river ford-vs-bridge cost — are equally
absent from the route grids and equally defensible to add. They need
`flow`/`flow_thresh` plumbed onto `RouteContext`, which this term does not, so
they are named here as the obvious next step rather than bundled in.

> **Correction notice (2026-09-01).** The paragraph immediately above is
> history: **the obvious next step was taken.** Both terms are built and
> wired, and this section's own "not taken" wording is what
> `OUTSTANDING_WORK.md` §2.8 flagged as stale. Verified by opening each
> symbol rather than by re-reading a document:
>
> - `civ_swamp_penalty` and `civ_river_crossing_cost` are private `fn`s in
>   `cartalith-civ/src/lib.rs`, factored out of `civ_enhanced_travel_cost`
>   itself so the auto-network builder and the manual Route/Way tools cannot
>   drift apart — that function calls the same pair. Magnitudes are the
>   reference's: `1.8×` for low-lying land (within `0.06` of sea level) whose
>   flow exceeds `8 × flow_thresh`, and an additive `8 × mag × ford_k` river
>   crossing with `ford_k` `0.35`/`0.75`/`1.00` by Strahler order.
> - The plumbing this section said the corridor term did not need is now
>   there: `RouteContext::flow` and `RouteContext::flow_thresh`
>   (`cartalith-civ/src/tools.rs`), read by `civ_land_cost_grid` **and**
>   `civ_mixed_cost_grid` — so the ford term reaches `RouteMode::Land`,
>   which is why `RouteContext::river_order`'s own doc now names two
>   consumers instead of one.
> - All three `RouteContext` construction sites in
>   `cartalith-godot/src/lib.rs` — `way_commit`, `route_commit` and
>   `jp_reroute` — pass `Some(&ws.flow_discharge)` and a
>   `cartalith_hydrology::river_flow_thresh` value. There is no fourth
>   *production* site; the two others in the crate are test fixtures
>   (`infra_tools_bridge.rs`'s `#[cfg(test)]` helper and
>   `tests/pass_relief_measure.rs`), and both pass `flow: None` on purpose —
>   see the parity note below.
>
> **The parity position is unchanged, and deliberately so.** `flow: None`
> reproduces the reference's own falsy `flow` guard exactly — penalty `1.0`,
> crossing cost `0.0` — so every golden fixture predating the field still
> means "matches v2.10", the same argument `corridors: None` carries above.
> Coverage is the unit test
> `civ_swamp_penalty_and_river_crossing_cost_match_the_reference_formula` in
> `cartalith-civ/src/lib.rs`, which pins both formulas including the
> ford-cheaper-than-bridge ordering and the at-threshold boundary.

**Relationship to §7d.** The §7d test — *"would a user of the HTML app find
this feature present and its result equivalent or better?"* — is answered by
both halves already existing in the HTML app: the detector, and the router that
never asked it anything.

## 7j. The Journey Planner applies its per-stage suggestions, not just shows them (owner decision, 2026-08-26)

**The owner's words:** *"per stage should auto pick either according to terrain
or animals/carriage. Basically it should always pick from technically best and
available per stage. (and scale to group and cargo size)."*

**What the reference does.** It computes exactly this, twice per land stage:
`_jpBestLandTransportForStage` (line 18053, v1.53) measures which land mode is
fastest on that stage's own ground, and `_jpBestPackageForStage` (line 18080,
v1.66) measures which pack species and vehicle that stage's terrain rewards.
v1.66 exists because of an owner report quoted in the reference itself: *"at
the desert transitions they will exchange their mule and cart for camels with
travois and a different supply set-up... For now I cant make any such a
finetunement."* Both functions carry the same stated contract — **"measure,
never silently apply"** — and both are reached only from `_jpRenderResults`,
which renders "⚡ faster mode available" past a **+10%** margin and leaves the
swap to the user. Both were ported in milestones 2/6 with tests, and until now
neither had a production caller.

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

**Scaling to group and cargo is inherited, not re-implemented.** Every
candidate is measured through the same `jp_calc_land` the stage itself uses,
against that stage's *effective* plan — which already carries group size,
cargo, supply days and the animal counts. A twelve-person caravan and a lone
courier get different answers from the same terrain without this function
knowing anything about either. Animal *counts* are preserved rather than
resized: sizing a train from cargo stays `jp_auto_pick_transport`'s job for the
whole route, which is the reference's own division and its own words.

**All-or-nothing application.** The picks are measured against the stages the
first plan derived, so applying them needs a second `jp_plan_full`. If that
replan derives a different number of stages, nothing is applied and no picks
are reported — rather than overrides landing on the wrong stages.

**Relationship to §7d.** The feature is present in the HTML app as a
recommendation the user must execute by hand, stage by stage, on a form that
had no per-stage vehicle control at all until v1.66 added one. "Equivalent or
better" is met by executing it.

## 7k. Paint brush falloff: a probability-threshold edge, no palette index ever blended (owner ruling, 2026-08-31)

**The owner's ruling** (`LARGE_ITEM_RULINGS.md`, taken by interrogation over
`UNWIRED_FUNCTIONS.md`'s Large section): *"Bind it — add a falloff term to
`PaintStamp`... This is a deliberate divergence from the reference, not a
parity fix... It must be recorded in `DECISIONS.md` as a divergence when it
lands. Also resolves the duplicate: two `Hardness` copies are on screen at
once today, and only one should survive."* This was the highest-severity row
in `UNWIRED_FUNCTIONS.md` and the source of both remaining dangerous-class
entries there.

**What the reference does.** Nothing. `cartalith-spatial/src/paint.rs`
quotes it verbatim: painting is *"a hard disc... unlike `sculpt()`/
`brushHeight` there's no soft falloff here."* `Brush::hardness`/`softness`
(`paint_bridge.rs`) were accepted, clamped and stored since the Paint tool
shipped, but went nowhere — `PaintStamp::apply` never read either one.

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

- `hardness`/`softness` (`paint.rs:143-144`) are the two `DCC_SHELL_SPEC.md`
  §4.5.2 sliders, verbatim and uncombined by the caller. They combine into
  one *softening* amount inside `PaintStamp` itself,
  `((1.0 - hardness) + softness).clamp(0.0, 1.0)`
  (`PaintStamp::feather_width`, `paint.rs:199`) — moving either slider away
  from "fully hard" (`hardness = 1, softness = 0`) softens the edge a
  little, both pushing the same needle the same way, rather than one being
  forced into the other's exact inverse.
- That amount times the radius is the width, in cells, of a falloff band at
  the disc's own outer rim. Inside `radius - width` every cell paints
  unconditionally — what keeps the centre solid rather than fading it
  uniformly; from there out to `radius` (the disc's existing hard boundary,
  unchanged) the paint probability ramps linearly from 1 to 0
  (`passes_falloff`, `paint.rs:219`).
- The probability is decided against `cell_dither` (`paint.rs:249`): a
  deterministic hash of the cell's own absolute grid position, not a
  per-frame random draw, so repainting the same spot at the same brush
  settings keeps or drops exactly the same cells every time — the brush
  stipples the map, it does not flicker. It is MurmurHash3's public-domain
  `fmix64` finalizer over a salted position key, picked only for a fast,
  good avalanche — **not for JS parity**: there is no reference falloff to
  match, so `cartalith-rust-conventions`' precision-matching rules do not
  govern this function.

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
case — `cartalith-spatial/tests/golden_parity_paint.rs`'s 7 cases (checked
against the reference's own `_paintAt`), `cartalith-civ`'s territory-brush
suite, and every hard-disc test already in `paint.rs`'s own module — passed
unchanged; none needed touching.

**Verification.** `cargo test -p cartalith-spatial --lib`: 148 passed, 0
failed, including 4 new tests added with this entry — bit-identity at the
construction default and again with an explicit `with_falloff(1.0, 0.0)`
call at two different radii; a mottled (not merely smaller) edge at
`hardness=0.4`, checked over the full ~1 000-cell annulus rather than a
single ray so the assertion cannot pass by luck; determinism across two
applications of one stamp; softness alone feathering the edge while
hardness stays at `1.0`. `cargo test -p cartalith-spatial --test
golden_parity_paint`: 7 passed, unchanged. `cargo test -p cartalith-godot
--lib`: 409 passed, 0 failed, 6 pre-existing ignores, including 3 new tests
exercising the same two claims through `PaintEditor::stroke_at`/`Brush`'s
real public names rather than `PaintStamp` directly. `cargo test -p
cartalith-civ`: the 513-test lib suite plus every golden-parity suite in
the crate, all passing — the territory brush is provably unaffected.

**The duplicate slider.** `UNWIRED_FUNCTIONS.md` separately flagged
`Hardness` drawn live in two places at once. `world_workspace.gd:2103` (the
WORLD dock's Biome & Terrain Paint panel, which also carries `Softness` at `:2105` and
owns the actual `_paint_brush` dictionary) and `tool_bar.gd`'s unified tool
options bar only mirrored that same dictionary through `_paint_state`/
`_write_paint_state` and never held a value of its own. The dock's copy
survives; the tool bar's was deleted outright — between its `Size` slider
and `Land only` toggle — not hidden or disabled, matching Sculpt's own
precedent of a narrowed subset in the bar against the dock's fuller set
(the bar still has no `Softness` control at all, and none was added: nothing
here was ever duplicated for that field).

**Relationship to §7d.** Moot rather than met. §7d asks whether a divergent
implementation is equivalent-or-better for a reference *feature*; this one
has no reference feature to be equivalent to, so there is nothing it could
regress. Recorded per this section's own pattern (§7e, §7f) because
deviating from "the reference has none at all" is still a decision, not
because §7d's own test applies to it.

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

**What the goldens did instead of being re-baselined.** Six golden cases run
craters (`golden_parity_volc_craters` x2, `golden_parity_pipeline` x2,
`golden_parity_carve` x2). Their expected values were captured *from the
reference under Node*; regenerating them from this port's own output would turn
a parity test into a self-referential snapshot and silently delete the parity
coverage of every other stage in those pipelines. So each pins
`physical_model = false` instead, with the reason in the file. They remain true
reference parity; the new model has its own tests in
`cartalith_terrain::crater_density_tests`. **No golden data was discarded.**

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

**The calibration is a coincidence worth stating**: at the app's untouched
default (800 km, 2048x1311) with `T = 100 Myr`, `lambda ~= 92` — against the
reference's hand-tuned default `count` of 100. The physical model lands almost
exactly where the tuned constant already sat. Asserted in
`the_physical_model_lands_near_the_references_own_default`, so the claim fails
loudly if it stops being true.

**Three clocks, and they must not be confused.** The owner's second ruling the
same day: *"the timeline for civilisation is different than a timeline for a
geological scale."* Cartalith now carries three distinct age quantities:

| Quantity | Scale | What it means |
|---|---|---|
| the civilisation Timeline (`TIMELINE_SCOPE.md`, the year cursor) | years - millennia | when things happened to people |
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

**Sources, checked rather than accepted.** The owner supplied a research note;
these are the citations that survived verification:

- Grieve, R. A. F., & Dence, M. R. (1979). *The terrestrial cratering record:
  II. The crater production rate.* Icarus **38**, 230-242. **Confirmed** —
  volume and pages exact.
- Grieve, R. A. F., & Robertson, P. B. (1979). *The terrestrial cratering
  record: I. Current status of observations.* Icarus **38**. **Confirmed.**
- Grieve, R. A. F. (1984). *The impact cratering rate in recent time.* JGR,
  doi:10.1029/JB089iS02p0B403. **Confirmed.**
- Grieve, R. A. F., & Shoemaker, E. M. (1994), in *Hazards Due to Comets and
  Asteroids*, Univ. Arizona Press, pp. 417-462. **Chapter confirmed; the title
  in the supplied note is wrong** — it is *"The record of past impacts on
  Earth"*. This is the source of **(5.6 ± 2.8) x 10⁻¹⁵ km⁻² yr⁻¹ for D ≥ 20 km**,
  which is confirmed.
- Oetting, A., et al. (2025). *Slopes of Lunar Crater Size-Frequency
  Distributions on Exterior Impact Melt Deposits of Young Craters.* JGR Planets
  **130**, e2024JE008589. **Confirmed** — and it measures a CSFD slope of
  **2.85** for craters ≤10 m, i.e. the slope is *not* −2 across all sizes.
- French, B. M. (1998). *Traces of Catastrophe*, LPI Contribution 954. Cited
  twice in the supplied note's body and **absent from its reference list**.
- Fassett (2016), Hartmann (2008), Cai & Fa (2020), Wünnemann et al. (2010):
  confirmed real.
- **Not found: "Grieve (1981), The record of large scale impact on Earth."**
  The 1981 Grieve paper that exists is Grieve, Robertson & Dence, *Constraints
  on the formation of ring impact structures* — different topic, three authors.
  Treat that citation as unverified.

**Three caveats the supplied note understates, recorded because they bound
what this model may later claim:**

1. **5.6 x 10⁻¹⁵ is the highest of the published estimates**, not a consensus.
   Hughes (1981) gives (2.6 ± 0.9) x 10⁻¹⁵ and Hughes (2000) (3.46 ± 0.30) x
   10⁻¹⁵ km⁻² yr⁻¹ — roughly *half*. The note presents the high end as *the*
   figure without saying so.
2. **The −2 cumulative slope is for D ≳ 20 km and must not be extrapolated
   down.** The note's own table runs it to D = 1 km, which is exactly the
   extrapolation its §4 warns against — and this engine's smallest band is
   radius 0.5 km, i.e. **D = 1 km**, squarely in the invalid zone. Oetting
   (2025)'s 2.85 slope is direct evidence the exponent moves with size.
3. **The note's central formula is dimensionally incomplete.** The rate is per
   *year*; a density needs a surface age `T` (`rho = rate x T`). Its §7
   `lambda = rho_max I^gamma A F_scale` has no age term and never assigns
   `rho_max` a value, so it cannot be evaluated as written. **This is why the
   implementation anchors on the app's own default rather than on the
   terrestrial rate**: the physics fixes the *shape* (density x area, Poisson),
   and the anchor fixes the *scale*, without pretending to a calibration the
   source does not supply. `crater.age` is a morphological degradation term
   (0-1), **not** a surface exposure age in years; conflating the two would be
   a bug.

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

**The physics, and why it is the missing piece.** Crater topography relaxes
diffusively, so relief decays as `exp(-t/t_diff)` with `t_diff ∝ L²/kappa`. The
`L²` is the whole finding: at one diffusivity a 100 km crater's timescale is
**10 000x** a 1 km crater's, so one surface of one age holds fresh large craters
and erased small ones. That is why Earth's crater record is a *preserved subset*
rather than a census — the question §7l left open when it computed a production
rate but no survival.

**The anchor, and what it is not.** `kappa` is **not** measured and no
diffusivity is claimed. It is pinned exactly the way §7l pinned density — one
free constant chosen so the default lands where the tuned default already sat:

> a crater of `CRATER_D_MIN_KM` loses **half** its relief in one
> `CRATER_SURFACE_AGE_MYR`,

giving `tau = ln2 · (T/T_ref) · (D_ref/D)²` and introducing no numeric constant
that §7l had not already named. Averaged over the population the model actually
draws, the default map keeps **0.72** of its crater relief — worn, not erased;
asserted in `the_default_map_keeps_most_of_its_crater_relief` so the claim fails
loudly if it stops being true. The implied `kappa ≈ 7e-3 m² yr⁻¹` does land
inside the order of magnitude usually quoted for terrestrial hillslope
diffusion, which is recorded as a sanity check and nothing more — unlike §7l's
citations, that range has **not** been verified against a paper here.

**Each feature relaxes on its own length, not the crater's.** The four
`CRATER_FEATURE_*` fractions are read off the profile `stamp_one_crater`
already draws (bowl `1.00 D`, rim `0.20 D`, central peak `0.18 D`, basin rings
`0.33 D`), so they carry no calibration of their own — and the rim, a fifth of
the diameter wide, ages **25x** faster than the bowl it encloses. **This is the
visible change**: below about 2 km at the default surface age, craters lose
their rims entirely and become shallow depressions, which under §7l's `D^-2`
population is most of the count. The relief total barely moves (~13% over the
whole 0-4000 Myr range) because the few largest craters carry it and they are
the ones that barely relax.

**`crater.age` multiplies the physical term; it does not feed it.** The two
answer different questions — `crater.age` is an authoring control that shallows
the whole population uniformly regardless of size, `tau` is size-dependent
physics. Folding `age` into the elapsed time was rejected: `age = 0` would then
mean "no degradation at all", so a cosmetic-looking slider would silently switch
off the physical model. Caveat 3 above already warned that conflating those two
would be a bug; a multiplier is what keeps them distinct.

**Two things deliberately left alone, both needing their own ruling.**
`impact_field` is **not** degraded — it marks shocked rock and impact melt for
the lithology stage, which survives the topography, and damping it would move
biomes, settlement placement and roads, outside what §7l authorised. And
degradation is **not** wired to `stream.diffuse_d` (§7m's hillslope
diffusivity), which is the same physics at a different scale: coherent, but it
would make craters change when a user touches an erosion slider.

> **Superseded the same day.** Both were put to the owner and both were ruled
> in — see §7l-ii immediately below, which also disposes of the two volcanism
> flags §7l-i's neighbours were holding open. Nothing above is retracted; the
> reasoning stands, the answer changed.

### 7l-ii. The owner's three rulings of 2026-09-02

Three questions were put to the owner on 2026-09-02 and **all three were
answered yes**. They are recorded together because they landed together, and
implemented so that **any one is revertible without the others** — the volcano
flags are two independent lines in `cartalith_godot::params::defaults`, the
diffusivity coupling is one parameter on `crater_degradation_tau`, and the
`impact_field` damping is one multiplier in `stamp_one_crater`.

The pattern §7l established carries all three: **`WorldParams::defaults` keeps
the reference's behaviour** and `cartalith_godot::params::defaults` — the app
boundary every `WorldGen` routes through — turns divergence on. That is what
lets ~28 golden suites, sixteen of them in `cartalith-civ`, keep meaning "what
the reference does" while the shipped generator diverges.
`exactly_the_ruled_divergences_ship_at_the_app_boundary` now enumerates the
roster and fails if a fourth divergence appears in either function.

#### Ruling 1 — both volcanism flags ship

`volc.exclude_transform` and `volc.edifice_model` were built, tested and left
`false` at both boundaries because §7l's authorisation was *for craters*. They
now default `true` at the app boundary, `false` in `WorldParams::defaults`.

**The exclusion, re-measured with the flag on** (`volcano_transform_boundaries.rs`,
`arc_and_rift_pools_are_polluted_by_transform_cells`, 256x160 over 12 seeds —
26 960 boundary cells, 10 022 of them transform, 37.2%):

| pool | flag off | flag on |
|---|---|---|
| arc (`conv`) | 11 248 cells, **3 863 transform (34.3%)** | 7 385 cells, **0 transform (0.0%)**, 65.7% of the sites survive |
| rift (`div`) | 13 278 cells, **4 292 transform (32.3%)** | 8 986 cells, **0 transform (0.0%)**, 67.7% of the sites survive |

Zero is by construction, not by luck — the filter drops exactly the cells this
crate's own `classify_boundary` types `TRANSFORM`. The figure worth having is
the second one in each cell: **the correction removes about a third of the
candidate sites and leaves two thirds**, on every one of the twelve seeds, so
it corrects placement rather than starving it. `excluding_transform_leaves_both_pools_populated`
asserts the per-seed floor and the measurement test now asserts the aggregate.

**End to end at the shipped defaults** (96x72, seed 2026 — all three *flags*
against the parity baseline; ruling 2 contributes nothing here, since it
changes no default): **6 911 of 6 912 cells differ, mean |Δ| 0.0129,
max |Δ| 0.3416, land 5 578 → 5 589 cells.** Recorded because the first figure
invites the wrong conclusion. Essentially every cell moves — the field is
renormalised and then routed and carved, so any perturbation propagates
globally, the same chaotic sensitivity §7a already relies on. The *magnitude*
is what says this is the same world differently detailed: about 1% of full
scale on average, and a land fraction that moved by 11 cells in 6 912.
`the_shipped_defaults_generate_a_different_world_from_the_parity_baseline`
bounds the magnitude and deliberately does **not** bound the count.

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

**It reads the raw `diffuse_d`, not `hillslope_extent_scale`'s corrected
value.** That correction exists to make a one-cell Laplacian mean the same
physical diffusion at any cell size (§7m) — a discretisation fix for the kernel,
not a different `kappa`. `crater_degradation_tau` already works in kilometres
and megayears, so it wants the physical quantity. It also reads it whether or
not the hillslope *pass* is enabled: a diffusivity is a property of the
landscape, not of which buttons the user pressed.

**The coupling is the point, and it is made visible in three places**, because
a coupling nobody can see is worse than no coupling: the function's doc comment,
`stamp_craters`' doc comment, and the GUI control itself, whose label is now
*"Diffusivity D (also weathers craters)"*.

**One contract was narrowed, deliberately.** `ErosionPassParams`' documented
promise is *"off is bit-identical"* — every pass off means every knob inert.
`diffuse_d` is now the exception: under `crater.physical_model` it changes
generated terrain with every pass off, because it is no longer only an erosion
knob. Pinned in both directions by
`the_erosion_diffusivity_reaches_craters_only_under_the_physical_model`, which
asserts it is inert on the reference path — which is what keeps
`erosion_passes_off_leave_generation_bit_identical`, and the sixteen
`cartalith-civ` suites, true.

#### Ruling 3 — `impact_field` degrades, gated behind `crater.physical_model`

`impact_field` marks shocked rock and impact melt for the lithology stage, and
was written pristine no matter how relaxed the crater — a fully degraded crater
still stamped a fresh impact signature.

**The gate is kept, and the reason first recorded here was wrong.** This
paragraph originally claimed that damping `impact_field` "moves lithology, and
through it biomes, carrying capacity, settlement placement, roads and sea
routes: sixteen `cartalith-civ` golden suites… Ungated, sixteen suites fail.
That is measured history, not caution."

**Corrected 2026-09-02, by measurement.** It does not. `impact_field` reaches no
downstream consumer in the civilisation layer at all: `grep -rn impact_field
crates/cartalith-civ/src/` returns **nothing**, `build_lithology` takes no
impact field, and `compute_affordance_fields` passes only `field`, `age_field`,
`volcanic_field`, `crust_field`, `resistance_field` and `rainfall`. Run with the
gate deliberately removed, `cargo test -p cartalith-civ --no-fail-fast` gives
**27 of 27 binaries passing, 0 failures** — while `cartalith-terrain`'s own
`golden_parity_volc_craters` fails 2 of 5, which is what proves the ungate was
actually live.

The claim came from this session's own briefing, which carried the sixteen-suite
figure forward from the crater **height-field** change — where it was real and
measured — and attached it to a different field that does not share those
consumers. Two changes to the same subsystem, one blast radius, applied to the
wrong one.

**The gate stays**, on its true and smaller justification: `impact_field` is
saved (`cartalith-io`) and is pinned by `golden_parity_volc_craters`' two
reference-extracted `expected_impact` arrays. Those are the fixtures the gate
protects. `tau` is `None` whenever `crater.physical_model` is false —
`WorldParams::defaults` — so the factor is exactly `1.0` there and `(1 - t) ·
1.0` is bit-identical to the value it always was.
`the_reference_path_writes_an_undamped_shock_record` asserts the gate directly,
and an ungate mutant is killed by it.

**The physics, stated honestly: the shock record outlives the landform.** A
relaxed crater still has shatter cones and a melt sheet, so the damping must be
*gentler* than the topographic one, not equal to it. The rate is expressed the
only way this file already knows how — a feature length fed through the same
`1/(frac·D)²` law §7l-i's four `CRATER_FEATURE_*` fractions use — so it adds no
second mechanism. `CRATER_FEATURE_SHOCK = 2.0` is the shocked zone's own extent:
a continuous ejecta blanket and its shock aureole reach roughly one crater
*radius* beyond the rim, so the affected patch is about twice the crater's
diameter across, against the bowl's `1.00 D`. The shock timescale is therefore
exactly **4x** the bowl's.

**What is not claimed.** The 2:1 extent is a standard order-of-magnitude figure
for an ejecta blanket; **no shock-annealing rate was measured, fitted, or taken
from a source, and no source in this repository has been checked for one.** What
is defensible is the sign and the shape — monotone decay, on the same diffusive
law, slower than the relief. `the_shock_record_fades_but_outlives_the_landform`
asserts exactly that pair of claims and nothing stronger, and
`the_shock_aureole_relaxes_four_times_slower_than_the_bowl` pins the ratio
against the closed form with the `2.0` written as a literal, so a mutation of
the constant cannot move both sides of the comparison together.

One consequence worth naming: the `max` that resolves overlapping craters now
means "the fresher or larger signature wins" rather than "the one whose centre
is nearer", so a young crater overprints an ancient one. That is the right
behaviour and it was not available before.

## 7m. Hillslope diffusion is corrected for real map extent (2026-09-02)

**The defect.** `hillslope_diffuse` (`cartalith-erosion/src/passes.rs`) computes
`delta = d * (l + r + u + dn - 4h)` — an explicit five-point Laplacian at a grid
spacing of exactly one cell, so `delta = d · dx² · ∇²z_real`. Matching the
physical `dz = D·dt/dx²·∇²z` requires `d` to scale as `1/cell_km²`. It did not:
`cartalith-erosion` contained **zero occurrences of `map_width_km`**, verified,
and the same literal `diffuse_d` applied at every extent.

At 2048 cells a 5 km region has 0.00244 km cells and a 40 000 km world 19.53 km
cells. The ratio of cell **areas** is 8 000² = **64 000 000** — the identical
figure §7l cites for the crater count, one layer up the pipeline.

**Scope, deliberately narrow.** The owner ruled 2026-09-02: *"let's only fix the
hillslope extent blindness."* Two investigations had shown why the larger
geological-clock feature was the wrong first move — at the app default
`stream.uplift = 0.0`, so a duration term wired to erosion today would mean
exactly one thing, a flatter world; and stream power equilibrates (measured in
this engine: per-iteration change falls to 2e-5 by 360 iterations), so more time
stops changing anything. **This is the extent fix alone. No clock.**

**Not a defect everywhere.** `stream_power_kernel`'s extent-blindness is
dimensionally *correct* and was deliberately left alone: it computes
`area^0.5 / l` with both in cells, and `area_cells^0.5 / l_cells =
A_real^0.5 / L_real` — the cell size cancels identically at m=0.5, n=1. A 5 km
region and a 40 000 km world genuinely should incise the same per unit time.
"Fixing" it would introduce a bug.

**The correction is one-sided, and that is the safety story.**
`hillslope_extent_scale(map_width_km, gw, d)` returns `(REF_CELL_KM/cell_km)²`
anchored at 800 km / 2048 — the app's own untouched default, the same
anchor-at-the-default discipline `terrain_detail_k` and `_V3D_RATIO0` use, so
the correction is **exactly 1.0** there and every golden fixture is
bit-identical. Reducing `d` for a coarse map is unconditionally safe. Raising it
is not: at 5 km / 2048 the raw factor is ~25 600x, which would take `d = 0.15`
to 3840 and detonate an explicit FTCS scheme whose stability bound is `d ≤ 0.25`.
Increases are therefore capped at `HILLSLOPE_STABLE_D`.

**That cap is a real ceiling, recorded rather than hidden**: a very fine region
cannot express its full physical diffusion in one pass, and the correct upgrade
is **more passes**, not a larger coefficient — the explicit scheme's own
constraint. Named as the path if it ever matters.

**Parity preserved without touching a single golden.** `d_scale` defaults to
`1.0` at every existing call site, so all five erosion golden suites pass
unedited. One subtlety made this non-obvious: `golden_parity_passes`'
`hillslope_diffuse_case_2` pins the reference at **`d = 0.9`**, already past the
stability wall. A blanket clamp would have broken parity, so the correction may
*reduce* `d` freely but may only *raise* it to the bound, and a `d` the caller
already chose above the bound passes through untouched. Asserted in
`an_already_unstable_d_is_never_reduced_by_the_correction`.

**Reachability.** `passes.hillslope` is `false` by default, so this was a latent
bug, not an active one — and wrong by seven orders of magnitude the moment a
user ticked Hillslope on a region or a world. No new user-facing parameter: the
scale is derived from `map_width_km` and `gw` at the one call site that knows
them.

**Verified:** `cargo test --workspace` 2 626 passed, 0 failed (up from 2 619 —
seven new tests, nothing moved). No golden file edited.

**Two siblings found and deliberately not fixed**, recorded so they are not lost:
`erode_thermal`'s `talus` is a raw normalised height difference across one cell,
so `tan θ = talus · peak_m / cell_km` gives 87° at 5 km, 7.0° at 800 km and
0.14° at 40 000 km against a real scree repose of 30-37°; and the velocity and
glacial kernels were not audited. `erode_thermal` is manual-op only, which is
why it waits.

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

**First instances, reopened at `RC_ENGINE_CHANGES.md` §8.1 and confirmed
against its own text 2026-09-20** (that section's own count: *"Eight are
deliberate re-baselines"*): v2.48 (plate-age distance transform, exact and
wrap-aware), v2.50 (sub-cell crater/volcano amplitude conserved against the
drawn-radius floor), v2.51 (crater depth keyed to real diameter, Pike 1977),
v2.57 (`PLATE_BASE_BLUR_K` 0.35→0.18, the coastline stops tracing the raw
plate polygon), v2.59 (depression-filled routing on by default), v2.60 (the
river render stamp's width floor, plus §6l step 2c's sculpt-derived finishing
descent pass — `enforceChannelDescent`/`CHANNEL_DESCENT_CENTRE_HALFW` — the
half that actually moves `field`, taking the drawn chains' climb 12.55%→4.33%
at the cost of moving 0.74% of the map), v2.61 (true-coverage river paint,
river-fed pits reclassified as lakes, and v2.60's step 2c reverted — §6m.4
rules that **a port which has not implemented the descent pass should not**),
and v2.49 above `mapWidthKm` 12 800 (the river width scale floor stops
responding to real km). Full citations, one line each, are in
`PARITY_TESTING.md`.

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
none of which have any fill — and `true` in `cartalith_godot::params`'s own
default-building function, which is what every world the shipped app
actually generates uses. A save file that doesn't carry the key (every
archive written before this flag existed, and every reference-app export)
reloads with it off, so an old world reloads as the world it was — mirroring
the source's own loader, which keeps defaulting an absent key to off even
after v2.59 turned the flag on for new generation.

**Known, disclosed consequences, not silently absorbed.** Carving now
follows the routed network, so the heightfield itself moves under the flag
(47–75% of cells, by up to several hundred metres where a trench cuts a
basin rim) — expected, matching the source's own v2.59 shape, and gated
behind the same off-by-default flag as everything else here. Under
`world=true` (a wrapped map), the y-edge seeding this algorithm requires
sends a much larger share of land's drainage off the pole edges than before
(0.7%→51.7% on one measured wrapped world) — a real, disclosed side effect
of treating map edges as outlets on a topology that has no true edge in one
axis; not resolved further here, left for the owner if it matters in
practice. `_riverconnect_probe.gd`'s check A (every land-locked river end
bridged to a neighbour) now fails on exactly one run out of 1840 on the
shell's own test world — a single, isolated case where the new, much larger
network's geometry meets the drawing-layer bridging rule from a different
angle than before; not a systemic regression, disclosed rather than chased
to zero in the same pass.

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

**2026-10-25 - abundant land feeds a field army, not a treasury (owner Ruling DE).** The military manpower model's standing budget was `non_agricultural × E × extraction`, linear in the ecological factor `E` on both sides, so a faction with four times the world's land per head was paid four times the revenue per head and its standing army topped its own field army (59 of 290 harness factions on `d423b13e`, 64 on `9b0bec28`). Now the budget reads `E` below 1 only (`BUDGET_ECOLOGY_EXPONENT` 0, Domar 1970), and above 1 `E^0.5` raises the field share, capped at 0.90 of the levy (`FORAGE_EXPONENT`, `FIELD_CAP`, labelled judgements); `E` ≤ 1 takes both pre-ruling expressions by control flow. Port-only (the reference has no manpower model), so no golden moved. Measured on the 20 FH-R2 worlds (`g1_baseline.rs`, `ea0_ecological_ordering_diagnostic`): ordered 226 → 290 of 290, forced 132 → 160 and 128 → 160 of 160, standing-band verdicts within 59 → 138; exactly the 112 factions with `E` > 1 moved and the other 188 are bit-identical. Re-baselined, old beside new: `G1_0`'s manpower column (20 of 20, `RE-BASELINED 2026-10-25 under Ruling DE`), Kingdom B (standing 25 750 → 24 524, field 47 368 → 48 538; Kingdom A unchanged), the force-ladder excess (1.067 → 1.016), and `the_factor_still_discriminates_above_the_old_ceiling`, rewritten to pin the field ratio √1.4. The linear budget is not kept as an option. This is §7p applied.

**2026-10-26 - conscription and railways on the industrial rows (owner Ruling DL).** Chain 2's levy read no labour ratio, so on the two industrial ag-tech rows the standing army overtook the field army and even the levy (forced sweep: 264 and 129 of 290 ordered). Now, on `alpha_bracket` 4 and above only, the levy's reach moves toward `CONSCRIPTION_REACH` 0.80 of the military-age pool (cited: about 81 % of France's men fit for duty, 1914-18) and the field share's logistics toward 1, by a linear industrialisation index (`industrialisation`, `None` below bracket 4, so every pre-industrial row is unchanged by control flow). Two industrial-war mobilization bands were restated by the owner as shares of the citizen body (`Railway` 10-20 %, `Total` 15-25 %, from 20-40 % and 30-50 % of men). Port-only, so no golden moved. Measured on the 20 FH-R2 worlds: industrial rows 290 and 287 of 290 ordered; the four pre-industrial sweep hashes, every default and forced reading and `G1_0` (0 of 20) unchanged. Re-baselined, old beside new: the `ea0_` industrial literals and one unit levy pin (50 455 → 186 996). The levy without the term is not kept as an option on the industrial rows. This is §7p applied.

**2026-11-22 - plates, drift and volcano count stay editable under a World-Structure archetype (owner finding F28).** The port overrode `tect.plates`, `tect.vel` and `volc.count` with the archetype's derived values on every generate (`world_structure_derived`), so those three dials were dead whenever World Structure was on. The reference derives them only from the World-Structure UI handlers (`deriveFromWorldStructure`, v2.71 line 3244; "never inside generate()", invariant 5), so its sliders stay editable. The owner's condition was to keep the logic only if the original behaved the same; it does not. New `WorldParams::ws_tect_editable`: off in `WorldParams::defaults` and for a save without the key (the goldens and every saved world re-derive at generate time, unchanged), on in `params::defaults`. With it on the derivation runs once where a dial changes (`apply_world_structure_derivation`, called from the `world_structure.*` setters, `apply_archetype`, the sized archetype generate and the preview's parameter builder) and generate reads `p.tect` as it stands. Worlds made with a World-Structure archetype in the app now differ from before only when the user edits the three dials; with no edit the values equal the derived ones. This is §7p applied.

**2026-11-22 - peak altitude comes from the tectonics, not a 4 000 m default (owner Ruling GL, finding F29).** `peak_m` is the metres-per-unit scale every reader uses, and a 4 000 m default meant every world, whatever its plates, drift or size, topped out at one height. New `WorldParams::peak_auto`: off in `WorldParams::defaults`, off for a save without the key (the goldens and every saved world keep their stored `peak_m`), on in `params::defaults`. With it on, `resolve_peak` (called by the app's generate and archetype-generate) writes `derived_peak_m` into `peak_m`: 2 000 m plus 7 000 m times a saturating function of collision speed (90th percentile of the closing relative plate speed at the boundaries, 2 cm/yr per velocity unit, e-fold 3 cm/yr) times a saturating function of map width (e-fold 1 000 km), anchored on Himalaya, Andes, Alps and the old belts; constants are labelled judgements in `lib.rs`. The slider becomes an optional override and typing into it turns the derivation off. `generate_terrain` is untouched, so no golden and no FH-R2/G1 baseline moves; app worlds change in metres only: temperature lapse, snow, biomes and anything civ reads from them (measured in `docs/evidence/peak-2026-11-22/REPORT.md`). The 4 000 m default is not kept as a mode other than by turning the switch off. This is §7p applied.

**2026-11-22 - the peak law re-fitted (owner Ruling GQ).** F29's law put default worlds at 4.9-6.2 km and doubled the land below 0 C. The saturation is now `1 - exp(-(E/3.8 cm/yr)^1.25)` and the map-width scale 400 km (constants in `lib.rs`, fitted by `sweep_cold_share` and `measure_f29`); default worlds land 4.2-5.7 km, strong collisions still 7 km and over. Same switch, same boundaries; no golden or baseline moves. This is §7p applied.

**2026-11-28 - the peak law re-fitted for taller default mountains (owner Ruling IC item 8).** The saturation is now `1 - exp(-(E/2.48 cm/yr)^1.5)` and the map-width scale 450 km (`PEAK_SCALE_CM`, `PEAK_SHAPE`, `PEAK_SIZE_KM` in `cartalith-engine`'s `lib.rs`, fitted by `cartalith-godot`'s ignored `peak_refit_harness`). Default worlds (eight seeds, the app's parameters) rise from 4.5 / 4.8 / 4.9 / 5.1 km to 5.5 / 5.9 / 6.2 / 6.4 km at 800 / 1 200 / 2 400 km and the planet. The target is a labelled judgement: the summits of the ranges a small map holds (Elbrus, Denali) for 800 and 1 200 km; the large maps are held below Aconcagua and Everest by a measured bar (land below 0 C up by about ten points at most, 8-11 measured), because `peak_m` scales all land, not only crests: the Earth-summit fit put 45 % of a 2 400 km world's land below 0 C and a planet's mean land temperature at -10 C. Same switch (`peak_auto`), same boundaries; JS goldens unchanged. The FH-R2 and G1 harness (`fh_r2_baseline::generate_world_full`) now calls `resolve_peak` as the app's generate does (it never had, so F29's and GQ's "no baseline moves" held for the harness only), and its pins are re-recorded, attributed to `peak_auto` by forcing it off. Evidence: `cartalith-native/docs/evidence/peak-refit-2026-11-28/`. This is §7p applied.

**2026-11-29 - Earth-summit peaks with the cones capped (owner Ruling IE).** A new hidden switch, `peak_earth` (on in the app, off in `WorldParams::defaults` and for a save without the key), selects the Earth-summit fit of the peak law, `1 - exp(-(E/1.66 cm/yr)^1.5)` with a 875 km width scale (`EARTH_PEAK_SCALE_CM`, `EARTH_PEAK_SIZE_KM`; Ruling IC item 8's fit stays for off), and caps Ruling DB's higher ceiling at 1.3x `peak_m` (`orogen::EARTH_CONE_HEADROOM` 0.3) instead of twice it. Default worlds stand at about 5.4 / 6.2 / 7.3 / 7.8 km at 800 / 1 200 / 2 400 km and the planet. The owner asked for the climate base to be re-balanced with it so that high ground stays cold and low, flat land keeps its warmth; measured, the temperature model already does that (absolute metres times a fixed lapse rate), so lowland bands held within 0.2 C and no climate constant moved. What cools is land the taller peak lifts, because `peak_m` scales all land: that is a height-distribution question, scoped separately (`HEIGHT_DISTRIBUTION_SCOPE.md`). A hidden key rather than `peak_auto` so a world saved before the ruling regenerates as saved. JS goldens unchanged; the FH-R2/G1 pins re-recorded with attribution. Evidence: `cartalith-native/docs/evidence/peak-climate-ie-2026-11-29/`. This is §7p applied.

**2026-11-29 - land heights toward Earth's hypsometric curve (owner Ruling IH).** A new hidden switch, `hypsometry_earth` (on in the app, off in `WorldParams::defaults` and for a save without the key), remaps land once, after the sea level is settled and before erosion (`cartalith_terrain::hypsometry::remap_land_heights`): one monotone curve `U ((1 - 0.05) v^gamma + 0.05 v)` with gamma fitted per world so the land median is Earth's 420.5 m (ETOPO1, cited in the module), the coast and the highest point fixed, orogen belts and volcanic edifices protected by a blend (so Tibet-like plateaus keep their height), and an end-of-run guard that keeps the land the remap kept above the sea. Before erosion, not as a metres-only remap, because climate, routing and every reader must see one terrain (`HEIGHT_DISTRIBUTION_SCOPE.md` §4, re-checked at `generate_terrain_inner`). Protected plateaus get no climate term (owner: *"The plateaus should follow the climate simulation"*); the absolute-metre lapse is unchanged. Median land falls from 2.4-3.3 km to 0.42-0.45 km at every width, planet frozen land 67 -> 44 %; lake area at 800-2 400 km about halves (the upland-basin lakes go), disclosed. Re-baselines every app world's terrain; the switch-off worlds are byte-identical.

**2026-10-25 - lava flows follow the ground (owner request, Ruling DA step 1).** The seven radial colour ribbons `volcano_look` drew inside each polygenetic cone (`flow_tongues`: bearings from a hash, blind to the height field, never leaving the edifice) are replaced in Satellite relief by flows traced down the world's own height field from every active or dormant vent (`cartalith_terrain::lava_flows`), each drawn at its own eruption age. Render only and Satellite relief only (`lava_flows` 1.0 there, 0 in every other look and `js_reference`, byte-identical by control flow); no generated value moves, and the only pin that moved is the adjust census's satellite fingerprint column (`RE-BASELINED 2026-10-25`). The ribbons are not kept as an option. This is §7p applied.

**2026-10-25 - the world ceiling is higher (owner Ruling DB item 3).** With `tect.orogen_relief` on, H2's smooth top used to saturate toward 1, which flattened a tall cone on high ground into a cap with a straight edge (71077345). The app now saturates toward `orogen::high_ceiling_top(sea)` (twice `peak_m`) and lets the field exceed 1; the old top is not kept as a mode in the app (`tect.high_ceiling` is ON in `params::defaults`, OFF in `WorldParams::defaults` and `js_reference`, and a save without the key regenerates as saved). Every app world with ground above the knee is re-baselined, disclosed in `STATUS.md`.

**2026-10-25 - a shield's rift zones follow the plate boundary (owner Ruling DB item 1).** A rift edifice's shield rift-zone vents used a hashed bearing (Ruling DA step 1); a table generated since the ruling records the boundary's trend (`PlacedEdifice::rift_bearing`) and the vents, and the new fissure fields, lie along it. A table without the trend keeps the hashed bearing, so an old save draws what it drew; the hashed bearing is not kept as a mode for new worlds.

**2026-10-25 - young lava flows build benches at the sea (owner Ruling DB item 2).** The app's last field step adds a small, capped lava bench where a flow under 1 000 years old meets shallow sea (`volc.lava_bench`: ON in `params::defaults`, OFF in `WorldParams::defaults` and `js_reference`, a save without the key regenerates without benches). It moves the land mask at a few coasts, a disclosed re-baseline (`STATUS.md`, Ruling DB item 2).

**2026-10-25 - lava domes on young stratocones (VA-6, Ruling DG: measure first, build only what holds).** The app's field gains a low lava dome on the upper flank of every active or dormant arc stratocone, stamped on the finished field off river cells, with one volcano-table row of the new kind `dome` each (`volc.kind_dome`: ON in `params::defaults`, OFF in `WorldParams::defaults` and `js_reference`, a save without the key regenerates without domes). Placement is a rule on the table (kind, setting, activity) and a hash of the cone's centre, never a draw and never spread for variety (the owner's binding note under the VA-6 row). A disclosed re-baseline of every app world with such a cone (16 domes on six census worlds; `STATUS.md`). The other four VA-6 kinds are not built: the caldera rule, the supervolcano and the flood basalt failed bars and stay as off-at-both-boundaries measurement prototypes (`cartalith_terrain::volcano_kinds`), and the maar (`volc.kind_maar`) held its bars but did not read on the map; none was tuned to pass.

**2026-10-25 - calderas by age, maars, a supervolcano and a drawn flood basalt (VA-6, owner Ruling DJ).** The owner answered Ruling DG's five questions. (1) Old arc stratocones (at least 10 ka) collapse into calderas with a resurgent dome and young ones keep a crater (`volc.kind_caldera`), replacing VA-5's position-hashed caldera share: accepted as a disclosed re-baseline that moves settlements, outlets and small lakes near those cones (measured in `STATUS.md`: settlements within 3 cells 0.775-1.000, outlets within 5 cells 92.00-100 %, sea level identical); four calderas on the largest class exceed the cited 24 km and are reported, not capped. (2) Maars with only the crater kept off rivers and the sea, and a maar lake kept under Ruling CC's lake-area floor (`render::water_bodies_floored_keep`, threaded through the civ, drawn, tile, export, route and atlas classifications; the biome-band leg alone does not read it). (3) A supervolcano where a hotspot sits under a continent, zero or one a world, exempted from the bars: its caldera floor follows the rim's ground (the first build left the parent shield standing inside it, which read as a vent), and its parent's row becomes an extinct `supervolcano` row. (4) The flood basalt is a table row drawn in Satellite relief as a dark plateau with wandering trap risers (`volcano_look::trap_riser_at`); the terraced height-field prototype, which failed every bar, is removed, not kept beside it. (5) Domes unchanged. Each switch is ON in `params::defaults`, OFF in `WorldParams::defaults` and `js_reference`, and OFF for a save without its key. This is §7p applied.

**2026-10-25 - a town's place of worship follows its ruling faction's religion (owner Ruling CY item 1).** `urban_layouts` passes `CivData::town_faith` into layout, so the rite table (`religion_profile::religion_rite`) picks temple, shrine, mosque or church; a religion without a form of its own, and an unaffiliated town, keep the culture default by control flow. JS-captured urban goldens never set a faith and are unmoved. Re-baselined: `fh_r2_baseline.rs` `AT_CURRENT`'s urban column (20 of 20 rows, `RE-BASELINED 2026-10-25 under Ruling CY item 1`, old values beside the new); roster, relations and belief unmoved. Measured (`fh_r2_m3_rite_only`): site count, centres, yards and parcels unchanged on 228 towns; every one of the 280 houses that move sits under the new building (on the tree rebased onto Ruling CX item 6; 283 and 286 on the two earlier bases). The faith-blind layout is not kept as an app option. This is §7p applied.

**2026-10-25 - places of worship are drawn in every town view (owner Ruling CY item 1).** The reference's City Viewer marks a worship site with a `✝` glyph and its name (`_cvDrawCity`, v2.11 line 23644) and its two plan renderers draw nothing, although `buildFaithSites` generates each site's built form (cella, nave and transept, prayer hall and court, colonnade, steps, tower). The port now crosses `Town::churches` as `"worship_sites"` (`urban_bridge.rs::layout_dict`) and draws those polygons (`urban_layout_draw.gd::_draw_worship`) in the City Viewer, the map's town layer, the dock thumbnail and the export overlay: a slate roof, a paved precinct, ink columns, steps and a tower roundel (labelled-judgement colours). No generated value changes and no Rust pin moves; only drawn pixels do. The glyph-only view is not kept as an option. This is §7p applied.

**2026-10-24 - acid crater lakes in Satellite relief (owner Ruling CX item 5).** A lake inside an active or dormant edifice's summit zone is drawn turquoise to emerald with a pale sulphur slick (research §3.5, §6.2), on the screen, the export bake and the deep-zoom tiles alike; an extinct crater's lake keeps the lake palette. Render only, Satellite relief only (every other look and `js_reference` byte-identical by control flow); no pin moved. This is §7p applied: the generic palette for those lakes is replaced in that look, not offered beside it.

**2026-10-24 - an active volcano keeps a dry crater (owner Ruling CX item 6).** The owner: a young volcano with magma or lava in its crater must not be filled with a lake. `volc.dry_active_craters` (on in `params::defaults()`, off in `WorldParams::defaults()`, the thirteenth ruled divergence) raises each active edifice's summit-zone pooled cells to a flat floor half the classifier's lake depth under their pool level, as the last field step, so every classification path (map, tiles, export, civ) leaves them dry by its own rule with no mask to plumb; dormant and extinct craters keep their lakes. A raise rather than a classifier mask because the classification has thirteen call sites and the LOD tiles' own sub-cell lake test; the cost is that an active crater's depth below its lowest rim notch becomes a flat lava-lake floor. Measured on five census worlds, off → on: the field moves on 24601's archipelago only (the one world whose active craters pooled; the others' active vents held no water); active summit-zone lake cells 0/20/0/0/0 → 0/0/0/0/0, dormant and extinct unchanged (153/3039/25/26/259 and 6/2891/227/13/16); ocean on river paths 0 → 0; 1-3-cell lakes 42 → 31 on 24601 (x0.74; x1.00 elsewhere); outlets exact and within 5 cells 100.00 % on all five; settlements 34 → 35 on 24601 (0.971 within 3 cells), unchanged elsewhere; landmarks unchanged. No golden or pin moved. This is §7p applied.

**2026-10-24 - scoria cones are sized for the grid (owner Ruling CX item 4).** VA-5 sized a scoria cone's radius to its stamped height at the cited fresh H/W 0.179, but the final field keeps only about 0.45 of a cone's stamped height (erosion, diffusion, renormalisation; measured at every radius of at least 2.5 cells), so the cones stood at H/W 0.06-0.12. `volc.cinder_grid_law` (on in `params::defaults()`, off in `WorldParams::defaults()`, a twelfth ruled divergence) sizes each cone to the height it keeps, never below 2.5 cells, and on a World Structure world reads the metres per unit off an estimate of the final sea level (the configured 0.42 had made 24601's archipelago cones 1.8 times too steep: H/W 0.28, 44° flanks, past scoria's angle of repose). Five census worlds: H/W 0.061-0.120 → 0.132-0.167 against the cited 0.15-0.21 (two inside the band, three just under it), mean flank slope 25-30° against the cited fresh 30-33°; water, outlet, settlement and landmark bars held (`STATUS.md`). No golden moved; one app-world pin did, re-baselined: `recovery_keeps_every_road_on_the_settlements_it_joined`'s main-world length check now takes the 0.1 % re-routing slack its helper already applied (4 890.2 km rebuilt against 4 891.7 km filtered; `RE-BASELINED 2026-10-24`). The trial's alternative floor (2.0 cells) measured alike and is not kept as an option. This is §7p applied.

**2026-10-24 - volcano ages are re-spread (owner Ruling CX item 2).** Ruling CW's age map (`10^(1 + 5.5·draw)`, activity cut on the draw at 0.05 / 0.4) left every arc and rift volcano at 10 yr to about 1.6 ka at the default slider, so almost none was extinct. The draw now maps onto two log pieces with 500 ka at 0.25 and activity is cut on the years (active under 50 yr, dormant under 500 ka). Only the age table and what reads it move (the Satellite relief volcano colours, the landmark sub-kind text, the Sample panel); the height field is byte-identical on five census worlds and no draw moves, so no golden or pin moved. The old map is not an option: it survives only to read a table saved before the ruling (a row with no `years`), which is save compatibility, not a dual path. Measured and framed in `STATUS.md`, 2026-10-24. This is §7p applied.

**2026-10-24 - VA-5's volcano morphometry is on in the app (owner Ruling CX item 1).** `volc.morphometry` is now `true` in `cartalith_godot::params::defaults()` and stays `false` in `WorldParams::defaults()` (so `js_reference` and every golden are untouched by control flow); a save without the key, or with VA-5's `false`, reloads as saved. Every app world's volcanoes are re-baselined: scoria cones are sized from their height at the cited fresh H/W (Wood 1980) instead of the reference's 2-10 km radius draw, and four in five stratocones get a 0.6 km summit crater instead of the collapse caldera; no RNG draw moves (positions, settings, kinds and ages are identical). Measured on the five census worlds (`crates/cartalith-civ/tests/volcano_cx_bars.rs`, off → on): ocean cells on river paths 0 → 0; summit-zone lake cells fall (1785 → 179 on 71077345, 7870 → 5975 on 24601); 1-3-cell lakes 24/14/56/21/41 → 31/43/57/20/53, **over the 1.25x bar on three worlds**, nearly all of it small crater lakes in the new summit craters (24601's summit-zone small lakes 13 → 40); outlets within 5 cells 98.39-99.92 %; settlement counts unchanged, 0.71-0.95 within 3 cells; landmarks ±2 per kind. No Rust pin moved: the one failing test was the reference-export reload expectation, which now expects the key off (`params_mapping.rs`). The superseded radius draw survives only as the reference path's behaviour, not as an app option. This is §7p applied.

**2026-10-24 - Natural Vibrant and Antique Parchment draw the forest canopy below stand scale (Ruling CW's order: "the forest texture for flat lowland in Natural Vibrant").** Flat lowland forest in those looks had nothing new to draw past x16: the kilometre zoom-detail law's relief-taper floor adds almost no relief on flat ground, so `micro_relief_tone` had no curvature to turn into tone (measured on the Rust zoom ladder, four of nine forest crops on three worlds fell to 0.15-0.44x their x4 gradient at x64; the windowed shell's 24601 forest 0.31x). Both looks now draw Satellite relief's kilometre-keyed canopy texture (`render.rs::canopy_relief`) at `canopy_texture` 0.8, **cut to its octaves of 1 km and finer** by a new appearance field, `canopy_coarse_km` (4 km, every octave, in `default()`, `js_reference()` and Satellite relief, where it is not serialized; 1 km in the two looks). The cut walks the coarse octaves (their warp feeds the finer ones) but does not add them, so the finer octaves are the very values Satellite relief draws: a high-pass of one texture, not a second texture. Why the cut: the full canopy doubled the fit view's forest gradient in Natural Vibrant (5.26 -> 10.08 on one crop), a change to the look at fit, which Ruling CI keeps; with the cut, the fit frame's forest gradient is unchanged to two decimals on every crop (screen x1 capture: at most 2 levels on 0.4-1.4 % of pixels) while every crop's x16 and x64 hold at least 1.23x and 1.37x its x4. Strength 0.8 from a 0.5 / 0.65 / 0.8 sweep. The Quality tier look (`default()`) stays off, and `js_reference()` and every golden are untouched (off by control flow). Re-baselined: `export_raster.rs`' census "antique" fingerprint only (its pixels did not move on that 9.4 km-per-cell fixture), and `lod_bridge.rs`' depth test runs its octave-ratio claims with the canopy off (the canopy lifts both sides of that ratio). Measurements and frames: `cartalith-native/docs/evidence/forest-texture-nv-2026-10-24/`.

**2026-10-19 - pack sprites are resampled in premultiplied alpha in the app: an area-filtered map blit and a premultiplied library bake (Ruling CR, last paragraph).** The shipped chain point-sampled each 256² sprite once per map pixel while shrinking it 5-9× (`pack::Canvas::blit_sprite`, straight-alpha bilinear) and baked library art with `CatmullRom` on straight alpha composited by `imageops::overlay` (`raster::render_item`), which moved every soft-alpha pixel's RGB by one level per bake (AP-1's finding) and fringed dark ink with black. Now `pack::SpriteFilter::Area` (an exact premultiplied area average per map pixel) and `cartalith_assets::BakeFilter::Premultiplied` (premultiply, resample only when the footprint changes, composite and quantise once; a fully opaque source takes the old code by control flow). Both default to the shipped arithmetic in the engine (`WorldGen::sprite_area_blit` false, `AssetLibrarySession::bake_filter` Straight), so no Rust pin moved; the app turns both on (`viewport_host.gd` `PACK_SPRITE_AREA_BLIT`, `PACK_PREMULTIPLIED_BAKE`). Measured (`tests/sprite_filter.rs`, three synthetic samples at ×1/×4/×16/×64): strokes missed 0.000-0.019 of the floored target against 0.147-0.556 shipped; halo 0 against 0.107-0.146 on the castle's dark ink; ink mass 0.990-1.061; ×1 edge width 0.98-1.12 px (shipped 0.41-0.68, aliased). Export -> open -> export of a soft-edged sprite is now byte-stable (`the_premultiplied_bake_round_trips_soft_edges_byte_for_byte`); the straight bake's drift stays pinned under its own name, `RE-BASELINED 2026-10-19`. Not changed: the baked raster is magnified nearest, so its edges still widen with zoom (the app draws feature icons on AP-5's overlay instead); a stroke thinner than a pixel draws faint but continuous (solid thin lines are AP-10's stroke floor). The pack report and near-duplicate finder still bake straight (identical on opaque art). This is §7p applied: the switch exists for the engine's pins, and the app has no option.

**2026-10-19 - orogenic belts get ridged, dissected mountain ranges in the app's height field; volcano summits saturate instead of being clipped (owner, Ruling CU item 1; `MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md` H1 and H2 at its §4 defaults, built and measured in its §7).** The reference height formula makes every belt one smooth swell (`compute_height`'s uplift term `t` has one crest, and its only rough term is uniform over the map), so no shading or look could draw a range. The app now adds, before volcanism, a belt-localised term through the new parameter `tect.orogen_relief` (`TectonicParams::orogen_relief`): `t` spread 30 km into a belt, a 400 m lift and a kilometre-keyed ridged multifractal of 1 500 m (`cartalith_terrain::orogen`), cut into dendritic valleys by 24 iterations of in-belt stream power with the routing rebuilt every 4 (`orogen_dissect`, through the new `cartalith_erosion::stream_power_kernel_pinned_refreshed`), with the belt's closed hollows filled in the final field (the Ruling CO fill's Priority-Flood+ε). The same switch replaces the volcano stamp's clip at 1 with a smooth saturation (`orogen::soft_ceiling`, knee 0.9). `true` in `params::defaults()`, `false` in `WorldParams::defaults` and therefore under `js_reference` and every JS-captured golden, where every new statement is skipped by control flow (switch-off identity measured: every hstat, the land mask and every drainage terminal equal to HEAD on three worlds). A save without the key reloads off, so a project saved before this regenerates as it was saved. `relief_model` stays skipped under world structure (§4 Q4's default). What it beat: a uniform stronger stream-power pass (the investigation's arm G: rills, still a swell), ridges on the unspread `t` (crest-only), value noise (rectilinear crests), fitting each volcano under the ceiling (shrank coastal shields: 4 317 land cells to sea on 71077345), and half-resolution dissection (softer, more closed hollows). **Measured** on the investigation's nine worlds: top-decile median slope at least doubled on 6 of 9 (3.2-5.6×; the three misses have plateau top deciles), crests denser than the lowlands on 9 of 9 (2 before); **§4's channel-fraction bar fails (above the lowlands on 0 of 9, 0 before)**, a proxy the dissection itself lowers inside the belt, put to the owner. B8 ocean-on-river 0 → 0 on all nine, 1-3-cell lakes within 1.25× on all nine, drainage terminals agree on 97.4-99.2 % of land, settlements re-sited (28-68 % within 3 cells), landmark totals within 10. Cost: about +3.4 s per 2048 × 1311 generation in release (71077345 3.09 → 6.44 s). No JS golden or pinned app digest moved; two fixtures that need the smooth-belt world pin it off with the reason (`project_bridge` substrate tests, `gf0_geology_harness.rs`).

**2026-10-19 (later, after Ruling CV kept the term on) - the orogen relief term's ridged multifractal is replaced by slope-aligned gullies, its late fill by a capped breach, and Satellite relief's slope rock holds warm or vegetated ground (the build's own three visible defects; `MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md` §7.7).** The ridged term creased along its noise's closed zero contours: its 20 km first octave drew crest rings (worm-like at 3 000 km x16), and each ring enclosed a hollow the Priority-Flood+ε fill made dead flat (flat basins at x4-x16). Now `cartalith_terrain::orogen::gully_noise` (cosine stripes across the local slope on jittered lattice points, a kernel elongated down the slope, each octave following the slope so far; cited as the procedural "erosion noise" of Quílez, Clay John and Johansen, from memory) makes a spine with branching spurs that encloses nothing, and `orogen::breach_belt_pits` (Lindsay's hybrid breaching over Priority-Flood) notches a remaining hollow's sill instead of filling it, at most 50 m deep (deeper parts and below-sea floors are filled). The ridged term is removed, not kept as a second path (the owner's standing "scrub the superseded approach"). What it beat: the ridged term with only its coarse octaves removed (its fine octaves alone left 575 flat patches on 71077345 against 142), the gully term without a direction-only belt dome (spurs only beside the original swell), with equal per-octave slope (a scribble), without per-point turn and strength (a comb of parallel gullies), and an uncapped breach (850 m notches, a straight trench at x64). In Satellite relief only, the new appearance field `rock_slope_warm_deg` (40; `0.0` elsewhere, off by a branch) moves the slope-rock knee from 6° on cold bare ground to 40° on ground warmth or vegetation holds, ramping from half the knee; the single 6° knee was set against the pre-range slopes and greyed every belt and volcano flank. Measured on nine worlds: flat-fill patches 4-12x fewer, the switch-off field byte-identical to HEAD, rivers and lakes inside the first build's bars, +0.25-0.29 s per generation; numbers in §7.7 and `cartalith-native/docs/evidence/orogen-followup-2026-10-19/measurements.txt`.

**2026-10-18 - volcano flank pits are filled in the app's final height field (owner, Ruling CO; `EDIFICE_AND_STREAKS_2026-10-18.md` variant (c-late)).** The morphological edifice (§7l-ii) cuts radial gullies whose depth envelope shallows faster than a concave cone falls on the lower flank, so gully floors rise toward the toe and leave closed hollows of a few metres (about 600 per 800 km world), which RV-1's classifier pools into 1-3-cell lakes. The app now fills them after every generation stage with a 4-connected Priority-Flood+ε over the edifice flanks recovered from `volcanic_field` (`cartalith_terrain::edifice_pits`; summits within 0.4 of the radius are kept as real closed basins), through the new parameter `volc.fill_edifice_pits` (`VolcanismParams::fill_edifice_pits`): `true` in `params::defaults()`, `false` in `WorldParams::defaults` and therefore under `js_reference` and every JS-captured golden, where the morphological edifice is off as well; the step is skipped by control flow. It moves only `field` (flow, channels and climate are computed before it). A save without the key reloads unfilled (the rain up-sample's precedent), so a project saved before this regenerates as it was saved. What it beat: the stamp-time fill (variant (c), which erosion and the carve undid: lakes on edifices 41 -> 14), kilometre-keyed band-limited gullies (variant (a), lakes 61 -> 237), and leaving the pits. **Measured**, five app worlds at 2048 x 1311 / 800 km (`terrain_streak_spike.rs`, arms `head` and `pits_unfilled`), before -> after, seeds 71077345 / 314159 / 24601 / 483920 / 12345: 1-3-cell lakes on edifices 15 / 41 / 170 / 5 / 55 -> 11 / 4 / 10 / 0 / 10; all 1-3-cell lakes 31 / 61 / 176 / 33 / 87 -> 27 / 24 / 16 / 28 / 42; closed 1-3-cell depressions on edifices 986 / 618 / 1143 / 241 / 597 -> 64 / 88 / 151 / 12 / 75; ocean cells on river paths 0 throughout; traced rivers, channel and carved cells unchanged; basin outlets within 5 cells on 99.932 / 99.778 / 99.572 / 100.000 / 99.995 % of land; land biome cells unchanged 99.799-100 %; generation time on 314159 7.49 s (7.42..7.76) vs 7.56 s (7.44..7.95) unfilled, re-run 9.21 s (8.49..11.05) vs 8.74 s (8.40..10.63): no difference established. The root cause is filed as a design row (a gully depth capped by the cone's own fall, type-dependent spacing). Identity and pins: see `STATUS.md`, 2026-10-18 (Ruling CO entries). **Removed, not kept as options (this entry applied):** the follow-up's variant (a) (kilometre-keyed, band-limited gullies), the stamp-time fill (c) and the gully/lump ablations, with `EdificeVariant`, `StreakSpikeParams::edifice`, their entry points, tests and harness arms; the stamp code is its pre-spike text again, and parity, app and processes-on worlds hash identical across the removal. **Item 3, the tile-time furrows (variant (b)), ship in the deep-zoom tiles** behind the look tunable `edifice_furrows` (`TerrainAppearance`; `1.0` in `default()` and every look built on it, `0.0` in `js_reference()`, so the parity tile goldens skip them by control flow). They run only in `lod_bridge::tile_heights` (`render::add_tile_furrows`), never in the base raster, the fit view, the export bake or the info tiles, and only for a generated world (the edifice frame is recovered from `volcanic_field`, which a loaded save lacks). After a believability pass the law uses a fixed rill aspect, a gentle meander and the engine's metres per unit; the measured build's straight, evenly spaced hairlines (the "combed" read) and its loops on small cones are gone, and the dropped candidates (steeper octave fall-off, a slope gate, on/off masking, a strong warp) are not kept. Measured, luminance-gradient detail on volcano flanks, no furrows -> furrows, x16 / x64: 71077345 dome 4.17 -> 4.89 / 8.30 -> 8.70, 24601 3.56 -> 3.66 / 9.12 -> 9.31, 314159 2.39 -> 2.53 / 8.78 -> 9.21; x1 unchanged (0 pixels); tile cost at level 8 7.35 -> 7.64 ms and 7.09 -> 7.34 ms median (two runs), level 6 no difference established.

**2026-10-18 - the rain field's weather-grid up-sample is a C2 B-spline in the app; the spike's other variants are removed (owner, Ruling CM; `TERRAIN_STREAK_SPIKE_2026-10-18.md`).** The reference brings the rain field and its coastal and river-corridor boosts up from the coarse weather grid (at most 240 nodes wide) with `bilC`, which is C0: its slope jumps on every weather-grid line, so the rain carries a square crease lattice about `gw / 240` cells apart. The app now uses a uniform cubic B-spline (C2; de Boor 1978) through the new parameter `climate.rain_bspline` (`ClimateInputParams::rain_bspline`): `true` in `params::defaults()`, `false` in `WorldParams::defaults` and therefore under `js_reference` and every JS-captured golden, which run `bilC` by control flow. It reaches every rain computation that takes `WorldParams` (generation's priming and post-carve weather, `refresh_climate`, the heightmap import) and the Köppen view's two solstice runs (`compute_seasons_with`). A save without the key reloads bilinear (the plate-base blur's precedent, not `integrate_drainage`'s Ruling BW), so a project saved before this regenerates the rain, rivers and biomes it was saved with. What it beat: keeping bilinear (a measured lattice), and warping the bilinear coordinates (the `land_grain_warp` pattern), which only bends the creases. **Measured**, five app worlds at 2048 x 1311 / 800 km (`terrain_streak_spike.rs`, arms `head` and `rain_bilinear`), bilinear -> B-spline: rain lattice index 2.617 / 1.501 / 1.076 / 3.519 / 2.656 -> 0.986 / 0.981 / 0.956 / 1.082 / 0.984 (71077345, 314159, 24601, 483920, 12345); basin outlets identical on 99.83-99.99 % of land and within 5 cells on 99.93-99.999 %; traced rivers 528/343/197/509/490 -> 527/341/197/506/492; 1-3-cell lakes 30/61/176/34/89 -> 31/61/176/33/87; ocean on river paths 0 throughout; land biome cells unchanged 99.28-99.81 %, no biome fraction moving more than 0.0017; one seed's carve moved more than the rest (12345: carved cells 67 451 -> 70 114, order-3+ channel cells 3 608 -> 3 883; the others within 0.2 %); rendered luminance lattice 0.987-1.005 both ways; generation time unchanged within its spread. Fit-view frames changed on 1.8-9.6 % of pixels, almost all by 8 levels or less, along river strokes and biome edges; deep-zoom frames (x4/x16/x64, 71077345 and 314159, terrain-only ladder) show no visible change. Identity: parity worlds hash identical to `86ae9d0a` (13 arrays, 2 seeds); app and processes-on worlds move in field, rain, temperature, flow, order, river mask and floor, channels and (processes-on) regolith. No pinned digest moved: `cel_toon.rs` and the export digests use synthetic or `js_reference` worlds; the two GF-0 replica tests that rebuild generation stage by stage (`replica_reproduces_generate_terrain`, `gf11_built_stage_reproduces_the_measured_arm`) failed until their replicas read the same flag, and `sculpt_live_l0_bench`'s replica was updated with them. **Removed, not kept as options (this entry applied):** the spike's sub-cell carve (variant b: `carve_channel_network_subcell`, `chaikin_round`), its Rho8 light pass (variant c: `stream_power_kernel_rho8`, `rho8_factor`), the display-only MFD flow (`compute_flow_mfd`, no consumer) and the plain-D8 channel ablation (`build_channels_routed_plain_d8`, measured no effect), with their switches and tests; removing them moved no array of the parity, app or processes-on worlds (hashes identical to `86ae9d0a` before the app default was switched). The spike keeps two ablations (`StreakSpikeParams::skip_light_pass`, `skip_channel_carve`, off at both boundaries, no `PARAMS` row). Details: `STATUS.md`, 2026-10-18.

**2026-10-18 - EF-9 importance-driven refinement ships ON by default (owner, Ruling CL).** A deliberate app-side change to what the viewport draws at deep zoom: `LodBudget::ef9_refine` is `true` on the Balanced, Quality and Ultra tiers and `false` on Performance (`lod_worker.rs::budget_for_tier`), so the continuous effective level (`ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md` §8.5) draws more detail over boosted ground and adds a `z0 + 1` tile layer. Not a parity matter: it is viewport-only, so `js_reference()`, every grid digest, the golden suites and every export/bake path are unchanged (EF-9 is not reachable from them; workspace suite and `_exportdialog` green), and `--ef9 off` (or the Performance tier) is byte-identical to the previous default (24/24 settled captures against a build of the previous tip). The pinned LOD/viewport pins that moved are the tier-default test in `lod_worker.rs` and two probes (`_d6async` section 6, `_mapsharp`), updated from intent in the same change. Performance stays off because Q5 (§8.6) keeps the Android tier off until a phone shows no frame over one vsync per level change and no phone timing exists; that is a labelled judgement, not a measurement, and it is reversible by one literal. *(Corrected 2026-11-01, Ruling EA item 16: Performance is not the Android tier, because every device starts on Quality and `recommended_quality_tier` is applied nowhere, so the 6T already runs EF-9. The owner keeps EF-9 off on Performance for good, as the cheap tier, so that choice no longer waits on a phone timing.)* Companion fix: the boost field's first build per world (and after a sculpt) ran on the main thread, 3.4 / 44.5 / 191 ms at 512x384 / 2048x1311 / 4096x2621; it now runs on its own thread and the shell polls (`ef9_bridge.rs::BoostSlot`, main-thread cost under 3 ms). Measurements: `STATUS.md`, 2026-10-18.

**2026-10-18 - belief coexistence, FH-R2 R2-2 (owner, Ruling CJ, `FH_R2_PLAN.md` Q4).** Port-only, no reference ancestor (the reference has no belief model). `cartalith_civ::belief::belief_step` gains the research document's Mechanism B: a retention split by membership mode (`belief_retention`: birth 0.75, universal 0.5, initiatory 0.25, folk/civic/unclassified 0), axis-derived competition in the conversion logistic (`belief_competition_weight`, weak 0.25 / medium 0.5 / strong 1.0, `BELIEF_BX` 1.0), and a trade-diaspora migration over `trade::TradeFlow` (`BeliefNetwork::with_trade`, ceiling `BELIEF_INFLUX_MAX` 0.02, saturating in trade contact); every weight is a labelled judgement placing the research document's orderings. The single-net-rate model is scrubbed, not kept as a mode: it survives only as the `ret = 0`, `βX = 0`, `m = 0` case, and with every R2-2 weight set to zero the M1 harness reproduced all 20 M0 belief hashes. What moves is belief runs only (the layer is not persisted and nothing at generation reads it; GeoJSON and the relations faith term read the roster, not the layer): `belief_has_no_syncretic_equilibrium` is replaced by `roads_alone_still_fix_a_single_faith` plus the coexistence tests, and `cartalith-godot`'s `fh_r2_baseline` belief column is re-baselined to `M2_BELIEF` (20 of 20 moved, each old value kept beside the new); the roster, relations and urban columns and every JS-captured golden are unmoved. Measured bars, not-met cost bar included, in `STATUS.md`'s 2026-10-18 FH-R2 entry.

**2026-10-13 - estuary cut capped at the downstream neighbour (owner, Ruling CH addendum 2, Q14).** The reference's `coastalProcess` cuts every high-discharge cell below `sea + estuary_depth` (about 552 m above sea at the default) by an amount scaling with `ln(flow)`, so neighbouring channel cells were lowered unevenly and some ended below all eight neighbours: closed hollows counted as lakes (processes-on seed 24601: 169 one- to three-cell lakes, 53 with the cut off, control 49). Both `coastal_process` and `coastal_process_rock` now cap the cut at the cell's drop to its lowest neighbour on the pass-start surface. The coastal pass is off in the app and on the parity path, so parity, app and processes-on worlds hash identical to `e7948205` (2 seeds, 13 arrays). Re-baselined: `golden_parity_passes.rs` `coastal_process_case_0` (2 of 80 cells) and `case_2` (36 of 108), `RE-BASELINED 2026-10-13 under Ruling CH (addendum 2)`. Cases 1 and 3 and every other golden are unmoved. Measured with the pass on: B8 now passes on all five seeds (24601: 68 -> 65 app, 49 -> 59 processes-on). B7 (revised) passes on 3 of 4: 71077345 is now 5.614 against a control of 1.486; 24601 still fails. This is §7p applied: the uncapped cut is removed from both kernels, not kept as an option.

**2026-10-13 - tidal marsh accretes only (owner, Ruling CH addendum, Q12).** The reference's `coastalProcess` adds a centred value-noise bump, `(vnoise − 0.5)·marsh_band·0.55·fade`, to low-slope cells in the marsh band, so it lowers about half of them. On flat lowland that dug one- to three-cell hollows the lake classifier counts as lakes: with the coastal pass on, the app world's 1-3-cell lakes rose from 68 to 205 on seed 24601, and from 62 to 102 on 314159. Both `coastal_process` and `coastal_process_rock` now apply only a positive bump. The coastal pass is off in the app and on the parity path, so app and parity worlds are unchanged: hashes are identical to `1376bc9a`'s on two seeds (parity, app and processes-on worlds, 13 arrays). Re-baselined: `golden_parity_passes.rs`' `coastal_process_case_0/1/2`, 6 of 80, 8 of 99 and 1 of 108 cells, every one higher (`RE-BASELINED 2026-10-13 under Ruling CH`); case 3 is unmoved. With the pass on, the small lakes fall to 112 on 24601 (control 68; still above B8's bar, because of the estuary cut) and to 71 on 314159 (passes). This is §7p applied: the digging half of the bump is removed from both kernels, not kept as an option. Details: `GEOLOGY_FIRST_SCOPE.md` §7, "GF-4: accretion-only marsh and the second lake cause".

**2026-10-18 - category from the grid, texture from the tile (Ruling CI follow-up; the owner's "detail at every zoom level").** Under `KmZoomDetail` every octave adds about the same slope, so a deep-zoom tile's own slope grows with zoom and the material model, defined at grid scale, read forest as rock past x16. Decided: on a km-law tile every material decision (the six-material weights, R2's rock tint, lithology exposure, TWI, ice cover, snow shedding and Ruling AP's snow facing) reads the grid-scale gradient (`render.rs::coarse_grad_f`), the light keeps the tile's normals, and the sub-cell relief becomes a zero-mean tint along the cover-to-rock axis from its curvature (`micro_relief_tone`, `apply_micro_tone`; soil thins on convex and thickens in concave ground, Dietrich et al. 1995, Heimsath et al. 1997). What it beat: keeping the tile slope (the drift), the canopy look's coarse slope alone (`de1a07ff`; in Natural Vibrant it removed the only sub-cell colour), and a wider curvature stencil (tone dominated by `refine_tile`'s magnified fixed-frequency detail). Off by control flow under `js_reference()` and without a map width; no JS golden, grid or export digest moves; only tile digests. Numbers and re-baselines: `STATUS.md`, 2026-10-18.

**2026-10-17 - kilometre-keyed zoom detail, with the relief-taper fix folded in (owner, Ruling CI item 1; the taper from `MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md` §2.2, row S1).** The reference's `addZoomDetail` keys its octaves to the coarse cell (frequency `2^(o+1)` cycles per cell, `min(6, z - zBase)` octaves, amplitude `0.6` per octave, a full six-octave `fbm` each) and tapers them by `min(1, 8·|∇h|)` per coarse cell, which on the app's 2048-wide grid never reaches its cap on mountains (median 0.003-0.023 on top-decile land). The app's deep-zoom tiles and the info tiles over them now run `cartalith_terrain::amplify::KmZoomDetail` instead (`AmplifyOpts::km`, set only by `render::tile_amplify_opts` / `render::zoom_detail_km_law`, gated on the new appearance field `TerrainAppearance::zoom_detail_km`: `2.0` in `default()`, `0.0` in `js_reference()`). The law: octaves on a lattice fixed in kilometres (`λ_j = (800/2048/2)·2^-j` km, anchored so the 800 km / 2048 default lands on the reference's own octaves), amplitude `0.14·0.6·0.5^j` (`H = 1`, the self-similar spectrum: each octave adds the same slope, a labelled judgement; Mandelbrot & Van Ness 1968, Musgrave et al. 1989 as cited by `docs/research/scale-invariant-terrain.md`), one rotated `vnoise` per octave, a smooth top fade between one and half a coarse cell, a smooth bottom fade one octave above the reference's two-pixel floor, at most 8 octaves; and the taper `max(0.05, min(1, 8·|∇h|·1.5625 km / L), 0.3·(h - sea)/(1 - sea))` faded to zero over 0.035 above sea level. The elevation term is what keeps amplitude from collapsing where the coarse gradient is small but the relief is high. Kept from the reference: the hard `base < sea` skip and Ruling O's `clamp_toward_sea`. Not changed, deliberately: the engine's bake, region and slippy exports and EF-0's `sample_elevation` callers (`world_amplify_opts`, so EF-9 siting) keep the reference schedule (`km: None` from `AmplifyOpts::default()`), which is why no JS-parity golden moves; the base raster, the fit view and the 4096 export never run `add_zoom_detail`. Ridged detail on orogens (the investigation's other half of S1) is a follow-up, not built. **Measured**, windowed shell, four worlds (24601 archipelago 800 km, 314159 earth 800 km, 24601 earth 3000 km, 71077345 classic 800 km), four crops each picked by inputs (`_zoomdetail_probe.gd`), medians of 16: mean luminance gradient x1/x4/x16/x64 HEAD 3.55/1.58/0.75/0.41, after 3.55/1.58/3.14/2.89; sub-cell variance share x4/x16/x64 HEAD 0.24/0.59/2.2 %, after 0.24/2.5/9.45 %; unique colours x64 5 704 → 12 092; mountain crops (4) 1.57 → 1.04 → 0.97 before, 1.57 → 3.32 → 3.71 after, sub-cell at x64 4.3 → 40.7 %. Bars stated before the final run: (B1) median gradient at x64 and at x16 at least 0.8x x4 over all crops: **met** (1.83x, 1.99x); (B2) median sub-cell share at x64 at least 10 %: **not met, 9.45 %** (land crops 19.1 %; strength 3.0 reaches 12.9 % but reads heavier); (B3) every mountain crop at least 0.8x: **met** (1.98-2.80x). Coast crops still fall on three of four worlds: they are mostly sea, and the sea colour reads the grid bathymetry, which no amplifier reaches. Identity: a HEAD DLL and the new DLL at `zoom_detail_km = 0` drew 48 of 48 captures pixel-identical; x1 is identical on all 16 crops and x4 medians are identical. Cost: a 256 px land tile at level 6 / 8, median of 24, two runs: 6.32-6.50 / 7.05-7.35 ms off, 5.88-6.01 / 6.38-6.59 ms on (one `vnoise` per octave is cheaper than the reference's `fbm`). Frames (`cartalith-native/docs/evidence/zoom-detail-2026-10-17/`): mountains and snowfields that were smooth white blobs at x16/x64 now carry rough, rocky relief; plains get a gentle grain; rivers, coasts and lakes are unchanged; no seam was seen and tile seams are bit-exact by test. The new texture is isotropic stucco, not ridges, and on the 3000 km world it is heavy and blotchy where slope crosses the rock thresholds. **Re-baselined**: only `export_raster.rs`'s adjust-census fingerprint column (the serde fingerprint of every look, js_reference's included, moves with the new field; all 32 pixel hashes identical), with old -> new in the test. Tests: `amplify.rs`'s km-law tests (the octave law against a hand-written sum, the same km on a grid half as fine, the taper law, no coastline move, the Ruling O guard, seam-exact and EF-0-identical), `appearance_tiers.rs`'s replacement proof; 11 of 11 mutants killed. Harnesses: `tests/zoom_detail_ladder.rs` (terrain-only Rust ladder and the tile cost bench, both `#[ignore]`d) and `godot-project/_zoomdetail_probe.gd`.

**2026-10-12 - river receiver guard (owner, Ruling CF addendum, option F1).** The reference's `buildRiverNetwork` steers each channel cell to the best aspect-aligned lower neighbour, which is not the steepest-descent cell the discharge was accumulated along; on app worlds that sent big rivers into non-channel or smaller cells and broke 3 759 order-3+ chains on 37 worlds (`RIVER_GATE_MEASUREMENTS.md` "Chain breaks"). On the integrated-drainage path only, `cartalith_hydrology::build_channels_core` now takes the D8 receiver whenever the steered one is off the network or carries less discharge than the cell (the rule it already applied inside a filled depression); steering is kept wherever it agrees with the water. The reference path is unchanged by control flow, so no JS golden moves. Measured: 0 breaks on every world, 1.2 to 4.8 % of channel cells re-pointed, navigable length reaching water 12-31 % -> 48-66 % (all of it reaching water or the map border); frames read with no staircase look. One ignored-harness pin re-baselined (`river_gap_harness.rs` `BASELINE_LOOSE`). This is §7p applied: the steered-only receiver is scrubbed from the app path, not kept as an option. Details and numbers: `STATUS.md`, 2026-10-12, and `RIVER_GATE_MEASUREMENTS.md` "After the fix".

**2026-10-12 - parcel water footprint and authored-battle spacing (owner, Ruling CF item 7).** (1) The reference's `buildParcels` tests a lot for water at its four corners only (`RC_ENGINE_CHANGES.md` §6s.4); `cartalith_urban::blocks::lot_is_wet` samples nine points (vertices, edge midpoints, vertex mean) and is the one test for all three platting paths (`build_parcels`, the courtyard ring, the wall-side lots), whose separate copies are removed. Measured on 400 generated towns: the 7 lots it removes were all wet by a dense 9 x 9 footprint sample, no lot became wet, and one town changed. It moved one captured JS fixture, the milestone-15 hinterland golden (six scenarios, 13 lots, each field commented `RE-BASELINED 2026-10-12 under Ruling CF item 7`). (2) A drawn battle is exempt from §30 step 8's spacing rings (`Pool::authored`, set only by `pool_battlefield`); it still takes its place in the field, so generated landmarks keep their distance from it. Landmarks are parity-exempt (ruling 12). Details and numbers: `STATUS.md`, 2026-10-12.

**2026-10-12 - lithology corner blend (owner, Ruling CG addendum 2).** The reference's bake reads the rock type at the nearest cell (`lithB`), and so did this port's export bake and deep-zoom tiles (`RenderCtx::litho_at_f`). At deep zoom every rock contact drew as a crisp one-cell staircase. Now, when a pixel is smaller than a cell on both axes, the four jittered corner rocks' colour terms (palette, exposure tint, microtexture) are blended by bilinear weight; the category is never averaged. At one pixel per cell or coarser the nearest read stays, so the fit-view map and a grid-resolution export are unchanged, as is every `js_reference` golden (lithology weights 0). Measured: 0 fit-view pixels changed on two app worlds; 0.44-0.57 % of a 2× export's pixels changed, all on contacts; no cost difference established. Re-baselined: `cel_toon.rs`'s bake and tile digests for the three shipped looks (`RE-BASELINED 2026-10-12 under Ruling CG`). This is §7p applied: the nearest read under magnification is replaced, not kept as an option. Details: `STATUS.md`, 2026-10-12.

**2026-10-11 - adjustment stacks (owner, Ruling BZ order D, C, E, F; ET-C1/C2).** Terrain and water adjustment stacks live on `TerrainAppearance`, so one value reaches the screen, the exports and the tiles and the look fingerprint keys the caches. They run inside `finish_rgb` between the grade and the display matrix, clamp like every other stage, and keep the single quantiser. Each consumer weights by its own water decision; there is no second classifier. Identity is by control flow at three levels (empty stack, disabled or neutral entry, equal stacks needing no weight buffer), and a wrong-length weight switches the stage off. The module sits at `render::adjust` for the `#[path]` test targets. Port-only: `js_reference()` pins both stacks empty.

**2026-10-11 - lake basin-area floor (owner, Ruling CC).** A port-only post-pass, `cartalith_civ::apply_lake_area_floor`, runs after `build_water_bodies` (which stays reference-faithful, its goldens unmoved) at every production call site through `render::water_bodies_floored`, in the order build, floor, then forced lakes. The unit is the 4-connected depression (raised cells, x-wrapped in world mode); its area is its above-sea lake cells; a depression below the floor loses its lake class. Below-sea lakes, `fill_level` and `basin` are untouched, so the routing surface and every river are unaffected (field and routing hashes bit-identical on five worlds). The floor is `round(4 x gw*gh / (2048*1311))`, never below 1 (a labelled judgement; a no-op under about 1.0 M cells). Always on, no parameter. This is §7p applied: the small-pond classification of the reference is scrubbed from the app path, not dual-pathed. The water-balance candidate is parked (`LAKE_FILL_RESEARCH.md`).

**2026-10-05 - river-density slope ease (owner, "Follow up with 1").** On the integrated-drainage path (`integrate_drainage`, app-only) channel initiation drops the reference `channelThreshold` slope factor `(1+8*slope_n)^(-|ln d|)` when `river_density != 1`; the threshold is `thresh/density`. The reference path and density 1 are unchanged by control flow, so no JS golden moves. Reason: the reference's `abs` made any density away from 1 *lower* the threshold on steep ramps, drawing combs of parallel rivers; streak runs on seed 246371 went 762 / 228 / 518 -> 400 / 228 / 177 at 1.55 / 1.0 / 0.8. The signed form `(1+8s)^(-ln d)` was rejected: at 1.55 it equals today's threshold. This is §7p applied: the superseded behaviour is scrubbed from the app path, not dual-pathed.

**2026-11-11 - rivers wander across smooth slopes (owner Ruling ER; entry added 2026-11-16 by the docs audit, which found this §7p switch had no entry here).** `rough_routing`: with `integrate_drainage` on, every flow routing and the channel network pick each cell's receiver among its strictly lower neighbours with a seeded sub-grid roughness (`cartalith_hydrology::rough`), so a river on a planar slope no longer runs as a ruler line on a grid axis. Rivers move. ON in `params::defaults`, OFF in `WorldParams::defaults` (goldens unchanged by control flow) and OFF for a save without the key (`params::LOADS_WHEN_ABSENT`); a saved world keeps its own (`WorldState::routing_roughness`). Detail: `GENERATION_PARAMETERS.md`'s `rough_routing` row, `DELTA_GEOMETRY_RESEARCH.md` section 13, `LARGE_ITEM_RULINGS.md` Ruling ER. This is §7p applied.

**2026-11-12 - the lake water balance is the new default (owner Ruling ET).** The owner, after the RR-6 frames: *"In regards to the lakes, make it the new default on setting"*. Lakes were every pooled above-sea cell wetter than `LAKE_RAIN`, each full to its spill. Now (`cartalith_civ::lake_balance`, behind `lake_balance`) a basin holds water only where its inflow covers the evaporation over it, else it shrinks or is a playa (land under the climate biome, no new class); a river-fed basin in dry country can be a lake. Water classification only: terrain, flow and channels do not move. ON in `params::defaults`, OFF in `WorldParams::defaults` (every golden unchanged) and OFF for a save without the key. The rain-only rule is not kept as a second code path in the generator: the off state is the unchanged `build_water_bodies`, which is also the balance's input. This is §7p applied.

**2026-11-12 - routes share trunks instead of running as parallel strokes (owner Ruling EU item 1).** The owner: *"when any of them at any point come close to eachother visually just merge and become a single way to the same destination"*. The reference's network re-routes nothing: pass 1 is a tree over a grid with no reuse, every pass computes its Dijkstra trees up front, and consolidation merges only literally shared cells, so two corridors a few cells apart were drawn as two strokes, and its extend-back pass drew a shared corridor out of a town twice. Now (`cartalith_civ::way_merge`, behind `civ.merge_ways`) each edge is re-traced three times, biggest places first, over the pass-1 grid with cells another edge uses at the reference's own way discount (0.25), kept only within 15 % of the original path's undiscounted cost; a merged network is consolidated without extend-back (`civ_consolidate_merged_ways`), village tracks end where a road or an earlier village track that carries them on to their own destination begins (a connected chain of lines that reaches it; follow-up of 2026-11-13, after a verifier found tracks cut onto roads running the other way), junction ends are joined onto the drawn trunk, and the merged network's per-cell usage never falls below the reference network's, so a route keeps the class it had. The edge pairs, tiers and metropolis pick do not move. Measured in `STATUS.md` (2026-11-12, re-measured 2026-11-13): on the three main worlds, bundles at the opening view 5 → 0, strokes drawn over each other 86 → 0, convergent bundles at x4 98 → 4 (1 after the first follow-up; the destination rule leaves three tracks beside roads that do not lead where they go). ON in `params::defaults`, OFF in `WorldParams::defaults` (every golden unchanged) and OFF for a save without the key, so an old world's Recompute rebuilds the roads it had. The unmerged network is not offered as an app option for new worlds; the off state is the reference-parity path, unchanged. This is §7p applied.

**2026-11-13 - filled basins route floor-first, and a New World is made by the current rules (owner Ruling EV).** The owner, with two screenshots of seed 51203: *"Still see some heavy combing:"*, then *"resolve it"*. Two causes, both measured (`DELTA_GEOMETRY_RESEARCH.md` section 14). First, the world had rough routing, the lake balance and the shared trunks off in a build that ships them on: opening a save from before those rulings writes them off into the live table (`params::apply_saved_state`, correctly, for that world) and New World generated from that table. Now one list, `params::LOADS_WHEN_ABSENT`, drives both the load and a New World restore (`params::restore_new_world_rules`, run by `EngineBridge` before every run that makes a new world: New World's Create, the heightmap import and, since a verifier found that route open the same day, a generate at another seed than the open world's) that puts every rule a save turned off back to `params::defaults()` unless the user chose it this session; a saved world still loads and regenerates with its own rules. Second, the depression fill every routing surface is built from (`cartalith_hydrology::build_routing_surface`, Priority-Flood+epsilon with a first-in-first-out pit queue) tilts a filled basin as a chessboard distance from its spill, so water crossed it in parallel grid-axis runs hung from 45-degree lines, and on those lines a cell has one lower neighbour, which no receiver rule can bend. Now (`FillTilt::Floor`, behind `basin_routing`) the pit queue is ordered by the cell's own terrain height and raised in 5- and 7-ULP chamfer steps, so water inside a basin runs to its floor and out by one path. Rivers move where they cross filled ground: this overrides Ruling EN item 5 for this purpose, as Ruling ER did. ON in `params::defaults`, OFF in `WorldParams::defaults` (every golden unchanged by control flow) and OFF for a save without the key; the world records its tilt (`WorldState::basin_routing`, the substrate manifest's optional `basin_routing`) and every consumer that rebuilds its receiver tree uses it. The breadth-first tilt is not offered as an app option for new worlds; it stays as the reference-parity path. This is §7p applied.

**2026-11-14 - a town wall hugs the built-up area (owner Ruling EW item 1, last point).** The owner, on the city map: *"walls were expensive so a lot of free space between the wall and the first city on the inside is unrealistic."* The reference builds the curtain at the hull of the street nodes inflated 10 % and 16 m (its growth reserve), at epoch `max(3, floor(0.6 x epochs))`, before the last epochs of growth; and the street network is a growth tree, so its outer branches close no face, no block is cut there and no lot platted: a wall drawn round the street tips stands 50 to 100 m from the first house on a side (the 2026-09-22 measurement in `wallside.rs` read a median gap of 38 to 81 m). New: `cartalith_urban::wallhug::hug_wall`, run straight after `build_parcels` and before the wall lots, districts, buildings, farmland and the citadel, refits the circuit through the reference's own circuit code (`fortify::build_wall_from_mass`, the old `build_wall` body unchanged, terrain deflection off) to the star-shaped envelope of the buildable lots plus the streets that front them, grown by a wall street of 8 m (`CLEARANCE_M`, a labelled judgement; the Roman *pomerium* and medieval *intervallum* name the lane, no width was looked up), checked so every lot stands at least 5 m inside (`MIN_MARGIN_M`) and falling back to the original circuit if it cannot. Stray dead-end streets that ran only into the freed band are removed, gates are re-derived on the primaries that cross the new ring, and the citadel, wall lots, faubourg and fields follow it. **Chose shrinking the wall over filling the town to it**, because filling adds lots and so changes the population, which the owner asked to keep, and because most of the band was never platted land. `WorldParams::urban_wall_hug`: `false` in `WorldParams::defaults` and `js_reference`, `true` in `params::defaults()`, a save without the key loads it off; read fresh whenever a layout is asked for (`urban_layouts` keeps no cache, nothing stores a layout), so no golden, terrain, water or civ value moves and no generation is needed. Measured on the three seeds 483920, 912345 and 246371 (800 km, 6 factions; 37 walled towns; `wall_gap_census.rs`, `cargo test -p cartalith-godot --lib wall_gap_census -- --ignored --nocapture`), wall to nearest building inside it, off then on: median of the towns' medians 9.0 to 7.1 m, median 90th percentile 56.0 to 31.5 m, median share of the walled ground farther than 30 m from any building 0.076 to 0.024; the worst town, a 22 000-person city, 66.8 to 11.2 m median and 84.5 to 31.5 m p90. 32 of 37 towns refit; 4 kept (`NotSmaller`) and 1 (`MarginNotMet`) keep a p90 of 40 to 69 m. The layout head count moves -6.2 % to +5.6 % a town (mean absolute 1.8 %, total +0.8 %), because the wall lots are platted from the circuit; no street lot, block or building of the street plat is added or removed. Open pockets of unplatted ground inside a wall remain where the street plan itself leaves them. The reference circuit is not kept as an option in the app. This is §7p applied.

**2026-11-14 - a river town sits on its river, and a town draws only the water the map has (owner Ruling EX).** The owner, on seed 483920's settlement #6: *"The river passes below it. It's not on the river. And for the same matter double check this on the bigger map that it sits correctly."* Three causes, measured (`town_river_census.rs`, `STATUS.md` "Towns sit on their river"). (1) `um_water_ctx` compared traced river points, written at a cell's centre, with the settlement's cell index, so every real river reached the town half a cell east and south of where the map draws it; now `traced_to_cell` takes the half cell off, no switch (a coordinate fix; no golden reaches the function; `um_site_profile` is golden-pinned and keeps the reference's frame). (2) A box no real water reaches was laid out with the reference's synthetic river or shoreline, which the world does not have; with a river network present it is now `landlocked` (`dry_box_kind`), no switch, no golden. (3) Siting left most river towns beside their river; `civ.river_front` adds a river frontage term to settlement suitability (`build_river_front`, weight 0.25, reach 625 m, CPU and GPU kernel alike), one more term in the ranking under Ruling N's constraint. **`true` in `params::defaults`, `false` in `WorldParams::defaults`** and for a save without the key; the suitability and placement goldens pass `None` and do not move. The synthetic river and the half-cell frame are not kept as options. This is §7p applied.

**2026-11-14, later - placement checked town by town, and corrected (Ruling EX's follow-ups: *"per town placement is critical. If it misses it just looks silly"*; the restraint on moving towns lifted).** A placement audit (`town_river_census.rs::town_placement_audit`) checks every town of three worlds at 384 and 2 048 cells against the map. It found three more causes. (1) The civ pass's own rebuilt river network shares only about two thirds of its cells with the network the map draws, and the frontage term was built on the rebuild. (2) `um_water_ctx` handed the town a river stem lying wholly outside its 1.7 km box (its search reaches 1.8 cells, 3.75 km at 384), and the proxy's site kind ignored what the box held. (3) The term alone does not put river towns on their river at either size: measured with no snap, it left 7.6 % of river towns off at 384 and 39.7 % at 2 048 at weight 0.25, 15.4 % at 2 048 at 0.5, and only reached the target at 1.0, above every other weight in the sum. So, under the same `civ.river_front` switch (**`true` in `params::defaults`, `false` in `WorldParams::defaults`** and for a save without the key; with it off every placement path is the old one by control flow): the term reads the map's network, and its reach is floored at 1.5 cells (`SUIT_RIVER_FRONT_MIN_CELLS`); and a **river constraint** (`civ_settle_on_river`, in placement and in village seeding) moves a town that has the map's river inside the proxy's own search square, but is not within 625 m of it, onto the best-ranked dry cell on it, so Ruling N's ranking still chooses where on the river. Without a switch, because no golden reaches them: a stem that never enters the box is dropped, and `box_water_kind` makes the site kind agree with the box's water both ways (`dry_box_kind`, its first half, is gone). A save made with the key on between the two builds of this day regenerates to the new placement. Numbers in `STATUS.md` ("Towns sit on their river").

**2026-11-15 - which towns are river towns reads the map's rivers (Ruling EX's follow-up (c)).** The siting proxy `um_site_kind_from_terrain` (reference `_umSiteKindFromTerrain`) called a town a river town from flow cells above `riverFlowThresh`, a different set from the river network the map draws, the river constraint moves towns onto and the layout binds a town's river to (8 river towns at 2 048 had no map river cell in the proxy's square). With `WorldParams::urban_river_kind_map` the proxy counts the map's river cells (`stream_order >= 1`) instead; its sea test and three-cell rule are the reference's. The proxy is read on demand (the layout's first guess, trade navigability, the site profile), outside the civ pass that `civ.river_front` governs, so it took its own switch: off in `WorldParams::defaults` (the urban golden's `site_kind_matches_reference` keeps the flow test) and for a save without the key, on in the app. Measured in `STATUS.md` ("River towns read the map's rivers").

**2026-11-15, later - a river town builds to its bank (Ruling EX's follow-ups: *"per town placement is critical. If it misses it just looks silly"*).** Commit `ecb6b0b4`'s audit found every judged river-kind layout's nearest house further from its river's bank than the town's widest street; placement does not cause it. Read at the symbols against `reference/Cartalith v2.71 DCC test.html` (`buildSite` at line 34951, `_umWaterCtx` at 28044, `buildParcels`' margin at 36853, `buildHarbour`'s quay), the gap is **reference behaviour**, not a port divergence, and the real-water path carries a units defect: `_umWaterCtx` stamps the river into a 22 m mask as a band `riverW/2 + cellM/2` each side, the real-water `riverDist` is `dt * cellM` (the distance to that band's edge, quantised to 22 m), and every margin that reads it (`riverW/2 + 1` for a lot, `riverW/2 + 1.5` for the quay, `riverW/2 + 30` for the flood score) was written for the synthetic site, whose `riverDist` is the distance to the centreline. So the half-width is counted twice in the code, `isWater` is that band, and the reference's own river quay (`riverW/2 + 4` from the centreline) lies inside it and is dropped as wet on rivers of order 2 and up (on order 1 the band is only the cells the centreline crosses, and the quay can land dry). Measured, the gap does not grow with the width (before, at 384: medians 29.5, 42, 38, 34 m for widths 17, 24, 31, 38 m; 44, 245, 180, 59 layouts), so the doubling is not the dominant term: the 22 m quantisation and the second cause are. Second cause, structural and also the reference's: blocks are faces of the street graph and nothing runs along a river, so the ground between the last cross street and the water never closes into a block. Under a new switch **`WorldParams::urban_riverbank`** (**`true` in `params::defaults`, `false` in `WorldParams::defaults`** and for a save without the key; read fresh when a town is laid out): `cartalith_urban::Site::use_riverbank` measures a real river from its channel (`riverDist` to the centreline, or half the width plus the distance to a sea or lake cell; water = the channel or a sea/lake cell, `WaterCtx::open_water` from the adapter); `riverbank::fine_river_path` resamples the traced centreline every 8 m within 300 m of the box, keeping every traced vertex, because the reference's centreline walks (the river port's 95 m, the harbour's 115-150 m of shore) assume ~30 m vertices and a map-cell path made the quay run 4 km; `riverbank::build_embankment` lays a 4 m `quay` whose paved edge stands 1 m off the channel along each bank the town's streets come within 46 m of, and ties street ends onto it, never across the town wall; and two guards sweep any house (exact polygon test) or field strip that reaches into the water, since the lot test samples nine points and a field three. The river draws as its `water_poly` channel and the mask runs carry only sea and lake. Measured on 3 seeds with villages (`riverbank_gap_audit`), paired over the layouts judged both ways (512 at 384, 643 at 2 048): nearest house to bank median 39 m to 7 m and 38 m to 8 m. **The house itself is still over the widest street on most layouts** (509 to 450 of 512 at 384, 642 to 588 of 643 at 2 048, paired): a house fronting the embankment stands its 1 m clearance, 4 m of street and the block inset off the channel, about 7 m against streets of 3.4-5.4 m. Counting the embankment's water side as the town's frontage, which it is by construction, the town reaches its bank on 604 of 618 layouts at 384 and 581 of 666 at 2 048 (5 of 532 and 4 of 653 before). Streets crossing the river 45 to 1 and 12 to 2; field strips across it 61 to 0 and 114 to 0; houses in the channel, a sea or lake cell or `water_poly` 0 before and after. A consequence, not hidden: the closed riverside faces are platted, so housed population rises (median 114 % to 142 % of `pop_target` at 384). Numbers in `STATUS.md` ("River towns build to their bank").

**2026-11-15, later still - big river towns grow on both banks, and the riverside mixes quays with houses on the water (Rulings FB and EZ item 1).** Owner: *"Big river towns can grow around both banks when the terrain allows it"* and *"Riverside houses are fine, as well as having a street in between the river and house. So both conditions can exist (look at for example Amsterdam)"*. **Rides `urban_riverbank`** (no new switch: everything below is reached only on a riverbank site, so the reference path, the urban goldens and the FH-R2 / G1 harnesses, which pass the switch off, are unmoved by control flow). In `cartalith-urban`: a town of `riverbank::BOTH_BANKS_MIN_POP` and up (`plaza::PLAZA_MARKET_POP`, 1 500, the crate's chartered-town line) gets a bridge at the site's bridge point before it grows (`riverbank::lay_town_bridge`; an existing primary counts only if it crosses within the span's half-length, because any other crossing may be swept and a far bank grown from it is pruned with `prune_largest`), and `grow`'s reference bridgehead rule (190 m, kept with probability 0.35) is lifted for it (`GrowOpts::far_bank`), a far-bank origin needing `terrain_suitability >= 0.5` (`riverbank::far_bank_buildable`: no gorge, no marsh bank) and the far bank's streets capped at the market bank's (`FAR_BANK_MAX_RATIO` 1.0). The wall hug decides from the lots whether the circuit spans the river (`wallhug::one_bank_by_lots`, the reference's 32 % share applied to lots), refits it round the larger bank otherwise, and takes its last widening rather than keep a circuit round an empty bank. `build_embankment` alternates 90-220 m stretches of quay with `bank` edges (1 m, not drawn) along which the lots front the water, ties each run's ends into the streets, and riverside lots are judged on slope alone (`districts::lot_suitability`); a riverbank village (under 1 500) over 125 % of its target empties its outermost inland lots, outside its wall first (`riverbank::trim_overbuilt`), because the riverside faces this switch closes plat lots the village's people do not need (the other cause, the reference's 1 600 m street floor, is left alone). Measured (3 seeds, villages on, `both_banks_audit`, evidence `cartalith-native/docs/evidence/both-banks-2026-11-15/`): towns of 1 500 and up house a median 86 % -> 104 % of target at 384 and 83 % -> 100 % at 2 048 (under 80 %: 14 -> 7, 16 -> 6); on both banks 4 -> 24 of 33 and 1 -> 20 of 34; walls round an empty bank 6 -> 3 and 14 -> 5; villages' median 139 % -> 125 % and 146 % -> 125 % (over 200 %: 117 -> 1, 143 -> 3); river towns whose every house stands over 2 street widths from the bank 176 -> 87 and 238 -> 156; a house over the widest street 544 -> 259 of 617 and 607 -> 329 of 666 (`riverbank_gap_audit`); buildings in water 0. The 457 "wet" buildings of six bay towns (seed 483920, 2 048) were the census's channel test applied to a coast's shoreline polyline, not water; the test now reads river layouts only. Numbers in `STATUS.md` ("Big river towns on both banks").

**2026-11-15, later again - the both-banks town reworked after the City Viewer (coordinator: the market square outside the wall, a wall round an unbuilt patch, the near bank shrunk).** Still rides `urban_riverbank`, still nothing on the reference path: every change below is reached only on a riverbank site, so the urban goldens and the FH-R2 / G1 harnesses are unmoved by control flow. (1) **The far bank no longer competes with the near bank for street.** `grow` is the reference again (the bridgehead rule is not lifted inside the epochs; `GrowOpts::far_bank` is gone); a river town is laid out once, and when it may grow on both banks and houses under its `pop_target` it is laid out again from the same seed with a bridge laid **after** `grow` and a far bank grown by `growth::grow_far_bank` from a budget of its own, the shortfall as a share of what the first layout housed (`riverbank::second_pass`, `RiverbankPass`), capped at the market bank's street length; the far-bank streets are legalized by the reference's own rules (`growth::legalize_street`, split out of `grow` without moving a draw). A town that houses its target on one bank stays on one bank, as the ruling's *"can"* allows. (2) **The wall follows the built area.** On a riverbank site `wallhug::hug_wall` fits the circuit to `wallhug::outline` (a morphological closing of the lots: gaps under 80 m closed, wider ones left out, traced and opened by 8 m so it never runs down a one-cell neck) instead of the star `envelope`, keeps that shape across the river instead of the reference's convex hull (`fortify::BuiltMass::exact`), joins two facing quarters across the water they face, cuts the bank walk's self-crossing slivers (`untangle`), exempts the points within 10 m of the bank from the clearance test, and tries the other circuit (across the river, or round the market's bank alone) before keeping the grown one; `one_bank_by_lots` no longer walls the far bank alone. (3) **The market square stands by the market and inside the wall.** `plaza::riverbank_square` places the square on a primary beside the market, on its bank and 15 m back from the channel, instead of at the middle of the nearest primary (which on a real river put it a road's length away, sometimes across a confluence); the square counts as wall mass and a circuit leaving it outside is refused; specialised markets stand 30 m inside the wall (`amenities::build_markets_within`). (4) **Villages are grown to size, not emptied.** `riverbank::fit_village` lays an over-built riverbank village out again from a scaled street budget (a secant search, at most four layouts) and runs `trim_overbuilt` only on the layout it keeps when none falls inside 80-125 % of the target. The cost is a second layout for the towns and villages it applies to. Numbers in `STATUS.md` ("The both-banks town reworked").

**2026-11-15, evening - taut walls and street villages (owner Ruling FE items 1 and 2, answering `TOWN_GENERATOR_JUDGEMENT.md` changes 1 and 2).** Two routes. (1) **The taut wall rides `urban_wall_hug`** (Ruling FE item 1 refines Ruling EW item 1, whose switch it is): the hug's traced outline (`wallhug::outline`, or the star `envelope` off the riverbank path) is pulled into straight runs (`wallhug::tauten`: a re-entrant filled only under `TAUT_POCKET_MAX_M2` 8 000 m2 of open ground, runs of at least `TAUT_MIN_RUN_M` 40 m, no turn sharper than `TAUT_MAX_TURN` 75 degrees, moving no point inward), a circuit that would wall an open piece over 1 ha falls back to a smaller pocket cap or to the hug's other circuit (`taut_hull`, `OPEN_PATCH_MAX_M2`), and the circuit is built without the reference's Chaikin rounding, its runs and bank walk simplified outward only (`simplify_out`) with a tower at least every 90 m (`BuiltMass::taut`, `subdivide_runs`). The reference path (`build_wall`, `BuiltMass::taut` false) is untouched, so the urban goldens, `fh_r2_baseline` and `g1_baseline` (which lay towns out with the hug off) do not move. A world saved with the hug on between 2026-11-13 and this change redraws its walls taut, as the ruling asked of the switch. (2) **Street villages get a new switch, `urban_street_village`** (ON in `params::defaults`, OFF in `WorldParams::defaults`, OFF for a save without the key), because the change is not confined to riverbank villages: every settlement under `PLAZA_MARKET_POP` on the organic plan, river or not, gets lanes of `village::STREET_PER_HEAD_M` (0.25 m) a head with no 1 600 m floor, spent from the first epoch and started only within `ROAD_REACH_M` (40 m) of a primary (`GrowOpts::road_reach`); its green on the primary nearest the market point (`plaza::build_plaza_with`, `square_near`); the market's road kept through the real-water sweep (`cleanup::prune_keeping`); tofts lining its roads up to its target (`village::plat_tofts`); no courtyard ranges; and, short of 80 %, a second layout with more lanes (`riverbank::fit_short_village`). With the switch off every one of those paths is the reference by control flow (`road_reach` `None`, `green_at_market` false, `prune_keeping(None)` is `prune_largest`). Measured in `cartalith-native/docs/evidence/taut-wall-street-village-2026-11-15/`.

**2026-11-15, night - the fuller waterfront and the market square sized with the town (`TOWN_GENERATOR_JUDGEMENT.md` changes 5 and 6).** Two routes. (1) **The waterfront rides `urban_riverbank`** (Ruling EZ item 1: houses on the water and houses behind a quay street, mixed): every piece is reached only on a riverbank site. A chartered town (`BOTH_BANKS_MIN_POP` and up, organic plan) gets a back line along each bank its own streets reach (`riverbank::lay_back_street`): an existing street running along the river (within `BACK_PARALLEL_DEG` 30 degrees of it) 20-70 m from the channel's edge (`BACK_EXISTING_M`) is used as it is, else a new 4 m back street is laid 35-45 m back (`BACK_STREET_M`, drawn once per bank from its own `riverbank/waterfront` substream), with water lanes down to the embankment's line every 60-120 m (`WATER_LANE_GAP_M`), only inside the town's wall (the rampart sweep's largest-piece prune stranded a waterfront outside it, its houses kept and its streets gone) and only where it meets the town or can be tied to it; its embankment points go to `build_embankment_with`, which lays the quay and bank stretches along the whole of it whatever its streets' own 46 m reach. A street village's tofts may line the embankment's quay and bank edges (`village::plat_tofts`), only where the site took the riverbank geometry, so a harbour quay elsewhere stays unplatted as before. With `urban_riverbank` off none of it runs. (2) **The square gets a new switch, `urban_market_scale`** (ON in `params::defaults`, OFF in `WorldParams::defaults`, OFF for a save without the key), because the change is not confined to riverbank sites: every town on the organic plan whose law-sized square is larger than the reference's (about 5 300 people and up; smaller towns keep the reference's square, size and place) multiplies `build_plaza`'s two draws by `plaza::square_scale(pop_target)` (0.4 % of the research's settled-area law, a labelled judgement; the research has no sourced ratio) and places the square by the riverbank search on a riverbank site or nearest the market point on a primary elsewhere (`square_near_market`, which is a placement change off the river too: the reference's middle-of-the-nearest-edge rule cannot hold a square larger than the edge), shrinking in steps to the reference's size until it fits, else the reference's place and size. The draws stay two and in order, so no other stream moves; with the switch off `build_plaza_with` is `build_plaza` by control flow (`plaza/tests.rs` asserts it over every captured scenario). Village greens are not scaled: Ruling FE item 2's green is kept, and a scaled green measured worse (more villages under 80 % of target). The urban goldens, `fh_r2_baseline` and `g1_baseline` lay towns out with both off and do not move. Measured in `cartalith-native/docs/evidence/waterfront-square-2026-11-15/`.

**2026-11-16 - terrain detail follows the viewed scale, not the map's grid (owner, Ruling FG; F1-F3 of `WORLD_EMBOSS_FINDINGS_2026-11-15.md`). Re-baselines Ruling CI's deep-zoom tile law (2026-10-17 entry above).** Render-only: no generation, world data, save or JS golden moves. Gated on Ruling CI's own switch, `TerrainAppearance::zoom_detail_km` (`2.0` in the app, `0.0` in `js_reference()`), and, for F3, on `land_grain_warp` (`> 0` in the app, `0` in `js_reference()`); the superseded amplitude and taper are removed, not kept beside the new ones. **F1** (`cartalith_terrain::amplify::KmZoomDetail`, `km_zoom_detail_sum`, `km_detail_delta`, `km_local_relief`, `add_zoom_detail_km_padded`, `sample_elevation_rough`; `cartalith-godot` `render::zoom_detail_km_law`, `render::detail_roughness`): the kilometre lattice is kept; octave `j`'s amplitude is now `strength · relief_gain · ρ · max(R, floor) · (λ_j / L)^H` with `R` the coarse field's own relief per cell (gradient and four-neighbour curvature), `ρ` a biome roughness from the grid's temperature and moisture on `material_weights`' thresholds (cold 0.8, forest 0.5, grassland 0.35, sand 0.25; labelled), `H = 1`, so each octave's slope per coarse cell no longer grows with km per cell; Ruling CI's taper (`1.5625/L` slope term, `0.3·land` elevation term) is removed; the excursion is soft-capped (`tanh`) at a tenth of the land's height range (`peak_m/10`); `max_octaves` 8 -> 14 so the window reaches the ground floor. `relief_gain` 11 and `relief_floor` 0.00153 were set on the Rust zoom ladder so the 800 km / 2048 anchor keeps its shipped look (bar B6: median luminance gradient after/before x4 1.000, x16 1.000, x64 1.004 over 29 crops on three worlds; the 3000 km world falls 4.21 -> 3.34 at x16 and 9.17 -> 7.37 at x64, where Ruling CI's law was 3.75x too strong). **F2** (`lod_bridge::max_level_for_map`, `BASE_MAX_LEVEL` 10, `MAX_LEVEL` 16, `DETAIL_FLOOR_KM` 0.015, `level_for_zoom_to`, `tier_max_for_map`; `WorldGen::lod_max_level`, `lod_level_for_zoom`, `lod_budget`, `view3d_world`): the pyramid's depth is counted in ground units, `ceil(z_base + margin + log2(L / 15 m))` clamped to 10..16, under the kilometre law only; a tier keeps its distance from the map's own depth. Budget: level 16 is the last at which tile pixel positions are exact `f32` integers (`2^24` px); residency is the tier's fixed tile cache; measured tile cost on a 40 075 km / 2048 world, 256 px land tile, median of 24, two runs alone: level 10 7.2-7.7 ms, level 16 8.9-9.5 ms; Godot peak working set over the same deep-zoom capture 2.02 GB before, 2.03 GB after. Phone not measured. **F3** (`render::land_grain`, `GrainScale`, `grain_lattice`, `LAND_GRAIN_MAX_KM` 20, `RenderCtx::grain_scale`): a land-jitter lattice longer than 20 km of ground is capped there, its warp with it, and a capped lattice fades by output footprint; uncapped lattices (every one at the anchor) are byte-identical; the proposed low-relief fade is not built (the footprint fade already removes every capped lattice at a world's far zoom). **Bars, windowed shell, seed 1200** (`cartalith-native/docs/evidence/world-emboss-fg-2026-11-16/metrics.txt`): B1 added at x8 relative to 1 200 km, before 0.50-1.87, after 0.35-1.00 (not met: maps of 5 000 km and wider agree within 0.96-1.16 of each other, but their terrain at the pivot is smoother per cell, off-frame gradient 1.51 against 3.98); B2 bind_r at x8 before -0.13..0.56, after 0.45-0.78 (met at x8; 0.33-0.40 at x32 on wide maps, 0.42-0.55 at depth on the mountain pivot); B3 flat/steep at x8 before 0.43-1.19, after 0.10-0.33 (partly met); B4 world at 0.471 / 0.078 km/px against the native 1 200 / 200 km fit, luma gradient ratio before 1.54 / 0.50 (noise blobs), after 0.23 / 0.18 (not met: the native fit's gradient is mostly per-cell colour and shading of a terrain compressed 33x to 200x); B5 world 40 075 / 1024 gradient x4 -> x32 -> 0.078 -> 0.05 -> 0.025 km/px, desert before 22.0 -> 9.6 -> 3.4 -> 2.1 -> 1.2, after 5.5 -> 1.4 -> 1.2 -> 1.2 -> 1.2; mountain before 23.9 -> 9.5 -> 6.5 -> 4.2 -> 2.1, after 9.2 -> 3.3 -> 9.5 -> 8.5 -> 8.9 (not met from x4, where the coarse shading fades; held or rising from x32 to past 0.05 km/px, which is the owner's "stays it no matter the zoom" fixed); B6 met; B7 snow on warm land after 0.00 pp on every world and sweep frame (before up to 2.4), region mountain at 900 % 1.98 (before 2.74); B8 world at 250 % land_grain on/off 9.65 -> 0.01 luma. **Re-baselined**: `cel_toon.rs` digests and `export_raster.rs`'s census pixel columns of the four app looks (old -> new in each test; every `js_reference` digest and every fingerprint unchanged); two "the map width must not reach the raster" tests (`sdf_river_and_biome.rs`, `canopy_and_mottle.rs`) now hold that for every stage but the land jitter, which reads the width on purpose. Mutants: 26 of 26 killed (one after a test was added). **F3's low-relief fade, built the same day (a leftover of this ruling, `WORLD_EMBOSS_FINDINGS_2026-11-15.md` F3; `render::grain_relief_keep`, `land_grain_at`).** The first F3 build declined it, reasoning that the footprint fade removes every capped lattice at a world's fit view; that held at the fit view and not at x8, where a capped 20 km lattice is ~7 px wide, fully visible and, on uniform desert, a uniform speckle. A capped lattice's visibility is now also scaled by `keep = 1 - far * flatness * 0.75`, `far = smoothstep(0.5, 2.0, km per output pixel)`, `flatness = 1 - smoothstep(0.002, 0.010, grid slope)`: flat ground at 2 km a pixel or more keeps a quarter of the 20 km mottle, steep ground and every view under 0.5 km a pixel keep all of it. It applies to a deep-zoom tile's texel and an export pixel only (`GrainScale::relief_fade`), **not the screen raster**, whose pixel is a cell the viewer magnifies (a 1 200 km / 512-cell map's raster has 2.3 km cells and shows 20 km blotches 30 px wide at its fit view, not speckle). The 800 km anchor is byte-identical by control flow (no lattice there is capped, and a lattice the cap does not touch returns before `keep` is read), and 50 of 74 map-area frames of the sweep, every native and region frame among them, are byte-identical before and after. Render-only, no switch of its own: it rides `land_grain_warp > 0` (`js_reference()` unchanged). Measured in the windowed shell (seed 1200; `cartalith-native/docs/evidence/land-grain-flat-2026-11-16/`): within-block luma standard deviation on flat desert blocks at x8, 40 075 km / 1 024 cells 7.58 -> 3.27, the world / 1 024 7.46 -> 3.19, the world / 2 048 7.63 -> 2.95 (bar S1: 4.0 and 0.6x; the remaining ~3 is the grain the deep-zoom frames carry too), x4 6.55 -> 2.30; `bind_r` at x8 0.71 -> 0.88, 0.77 -> 0.86, 0.13 -> 0.26; flat/steep at x8 0.33 -> 0.29 and 0.85 -> 0.74; B8 and B2 and B3 held. The measured gradient at x4 and x8 falls with the speckle (5.49 -> 3.91 and 2.92 -> 1.79 on the world desert), so B5's x4-to-x32 leg, already unmet, reads further from met: the speckle was counted as detail and was not terrain-bound.

**2026-11-16 - towns and roads read the map's rivers, and a harbour needs sea in the town box (owner Ruling FF items 5 and 6; Ruling EX follow-ups (a) and (b)).** Two switches, because they are two concerns with different blast radii. (1) **`civ.map_rivers`**: the civilisation pass sited towns (Ruling N's river term, `build_river_reach`) and priced road crossings (the ford/bridge rate and the navigable discount in `civ_enhanced_travel_cost`) on its own rebuild of the river network (`fresh_river_network_with`, the reference's `_riverNet` rebuilt on the final field), which shares only about two thirds of its cells with the network the map draws; with the switch on it reads the map's (`WorldState::stream_order` traced along `channels`, `cartalith-godot`'s `civ_river_network`), and the export's suitability layer follows. The rebuild stays as the fallback for a world with no map network (a loaded save), not as a second option. The crossing's flow gate (`flow > river_flow_thresh`, the reference's own rule) is unchanged, so about half the map-river crossings still cost nothing; routed, not decided here. (2) **`civ.harbour_box`**: `civ_is_coastal`'s 12.5 km ocean reach (a ruled proxy, Rulings N and AR) badged river towns a cell or two up from the sea whose own 1.7 km box holds none; the badge (port, sea lanes, recovery, trade) is now kept only with sea in the box (`um_box_has_sea`, the layout's own 2 % test), applied after placement and on the Settlement tool's drop; the proxy itself is unchanged. Both **`true` in `params::defaults`, `false` in `WorldParams::defaults`** and for a save without the key; no JS golden reads either. Numbers in `STATUS.md` ("Towns and roads on the map's rivers; harbours need sea in the box").

**2026-11-16 - port candidates move to the shore, and every drawn river crossing is charged (owner Ruling FI).** Two switches, because they are two concerns: where a port town stands, and what a road pays. (1) **`civ.port_shore`** (items 1 and 3, one mechanism): after Ruling EX's river constraint, a town `civ_is_coastal` badges as a port candidate whose own 1.7 km box holds no sea (`um_box_has_sea`, Ruling FF item 6's test) moves to the nearest cell within `SHORE_NUDGE_KM` (4 km, a labelled judgement set in the measured gap between the towns it recovers, 0.4-2.3 km from a sea box, and those it leaves, 4.2-12 km) whose box does, under the same dry-land, landmass and spacing tests (`civ_settle_on_shore` in `place_settlements_on_rivers`); a town on its river keeps to a river cell where one qualifies, and the badge is re-taken where the pin now stands. A town the radius test does not badge never moves, so inland towns are not re-sited; the radius proxy (Rulings N and AR) and Ruling EX's siting are unchanged. `civ.harbour_box` is not reused: it decides which towns are harbours, this moves towns. (2) **`civ.map_crossings`** (item 2): `civ_enhanced_travel_cost` charged a ford or bridge only where discharge exceeds `river_flow_thresh` (the reference's gate), so about half the drawn crossings were free; with the switch a routing cell over any full-resolution cell of the pricing network's rivers (`civ.map_rivers`' map order) pays at least the at-threshold rate (`civ_map_river_crossing_cost`; the larger of that and the reference's charge), and the routing cell reads every full-resolution cell it covers, so at 2 048 (a 1 024-wide routing grid) a one-cell river cannot slip between samples. `civ.map_rivers` is not reused: it chose the network, this chooses the gate. Both **`true` in `params::defaults`, `false` in `WorldParams::defaults`** and for a save without the key; no JS golden reads either. The Route tool's cost grids (`tools.rs`) keep the reference's gate (outside the generated network, as with Ruling FF). Numbers in `STATUS.md` ("Ports on the shore and every drawn river crossing charged").

**2026-11-17 - `civ.map_crossings` opens a coastal or lakeside routing cell on a drawn river (Ruling FI left item (iii)).** At 2 048 eight drawn crossings still read free. None was cheap: the road router's 1 024-wide grid tests water at one full-resolution sample per routing cell, while the switch's charge reads the whole block, so where a drawn river reaches the shore or a lake a block could hold a dry river cell under a wet sample, the router never entered it, and the drawn, smoothed way crossed there one cell from the routed crossing. With the switch, such a cell is passable and read at its dry river cell (`civ_routing_cell_passable`, shared by the router and the census's charge map), so it is charged as a ford or bridge. It changes only which cells are water to the router, and only on maps wider than `RW_CAP`, where routing is coarse; at 1:1 the block is the sample, so the reference's test stands (and the FH-R2 and G1 harnesses, 384 wide, did not move). Alternatives not taken: raising the charge (it cannot reach a cell the router never enters), and redefining the census's "free" (it would hide a road drawn across a cell its router called water). Numbers in `STATUS.md` ("Drawn river crossings that read free").

**2026-11-17 - deep burgage plots, a prototype OFF at both boundaries (owner Ruling FE item 3).** One switch, **`urban_burgage`**: **`false` in `WorldParams::defaults` and in `params::defaults`**, and `false` for a save without the key. Off in the app too is an exception to this section's rule, as the river stretch's first prototype was (`496c7a2d`): Ruling FE asked for the plots to be measured and shown before the owner decides, and `TOWN_GENERATOR_JUDGEMENT.md` change 4's "on in `params::defaults`" waits for that decision. On the organic plan of a town that is not a street village, `grow` lays its streets 60 m apart (24) with an 80 m segment median (56), its spacing test reads every street within that distance (`Graph::edges_within`; the reference's query reaches about one 26 m index cell), lots are platted to 30 / 42 m targets (22 / 30) capped at 90 m (46) and reach 0.48 of their block (0.42), and the interior lane pass splits faces from 24 000 m2 (12 000) (`cartalith_urban::burgage`). The judgement's lower street budget a head was not built: the wider spacing already leaves `grow` short of its budget. A `Rules` preset alone (the judgement's suggestion, after `MARKET_TOWN_RULES`) could not do it: the depth cap and the waist are `build_parcels` literals, not rules. Measured: deeper plots, but both depth bars missed and five of seven must-hold bars fail at 2 048 (`STATUS.md`, "Deep burgage plots, a prototype"). If the owner drops it, it is scrubbed, not kept as a second path.

**2026-11-17 - deep plots, the second prototype, still OFF at both boundaries (owner Ruling FW item 4).** The same switch, `urban_burgage`, now also lays back lanes two plot depths behind each deep face's longest street (`burgage::back_lane_pass`), carries an epoch's unlaid street into the next (`GrowOpts::whole_budget`), and reads a deep-plot town's unbuilt ground at 56 m (`burgage::UNBUILT_REACH_M`, the reference's 40 m scaled by the far plot target 42 / 30) in Ruling FQ's stretch gate. Off is unchanged by control flow. Measured against the tree after `urban_market_road_bank`: the depth bars are still missed and housed p10, wall / hull and riverside fail (`STATUS.md`, "Deep plots, second prototype"); the owner's default is to drop it, scrubbed, not kept as a second path.

**2026-11-17 - name styles from CSV (owner Ruling FZ).** A user *name style* is a new naming path that is **off unless chosen**: `cartalith_civ::name_style` (parser, generator, export; process registry keyed `style:<id>`) is reached only through a roster culture key that starts `style:` (`settle_name_for_key`, `civ_continents_with_styles`), a world default style, or the new `ns_*` functions. Every built-in culture key takes the original `civ_settle_name` / `naming::decorate` branch untouched, so the JS goldens (`golden_parity_settlement_naming` and the civ tests) are byte-identical, and an exported built-in culture imported again names exactly what the culture names for a fixed seed (pinned for all seven cultures, settlements and every decorated kind). The one divergence is a switch: **`name_unnamed_kinds`** (rivers get names and landmark kinds with a name-style section get a `style_name`): `false` in `WorldParams::defaults`, `true` in `params::defaults`, `false` for a save without the key (`LOADS_WHEN_ABSENT`), read live, offered to the assistant (142 rows). It changes no generated field, only whether `get_rivers`/`river_at`/`landmark_names` carry a name. The user library is per device (`user://name_styles`); each world saves a copy of the styles it uses (`entities/name_styles.json`, `SAVEFILE_COMPAT.md`), and hand-given settlement names are recorded (`extras.name_given`; an older save has no record, so Rename all skips every name of it unless told otherwise). The process-wide registry (rather than a second argument through about ten naming call sites) is a labelled judgement, safe because ids are content hashes.
**2026-11-17 - a river town's market on its roads' bank (the 483920 #4 under-build row).** One switch, **`urban_market_road_bank`**: `false` in `WorldParams::defaults` (the reference's market, every urban golden), `true` in `params::defaults`, `false` for a save without the key. Where a town's box centre is in the channel the reference's nudge takes the first dry ring point, bearing 0 first, which can be the bank across the river from every road; `grow`'s bridgehead rule then refuses most origins and the town barely grows (483920 #4 in the app's world at 384: 3 245 of 20 000). On, that market goes to the bank holding more road by the street village's rule (`village::road_bank_market`), and the layout is kept only where it houses at least as many, each counted to its target (a hairpin bend can make "the other bank" worse: the census's 912345 #10 at 2 048, 66 -> 31 % without the guard). Measured: every must-hold bar holds at 384 and 2 048; switch off byte-identical (`STATUS.md`, "River towns whose market fell on the far bank").
**2026-11-21 - the Journey Planner names a stage for its main biome (owner finding F33).** One switch, **`civ.planner_dominant_biome`**: **`false` in `WorldParams::defaults`** (the reference's `_jpDeriveStages`: a stage a short neighbour is merged into keeps the survivor's biome name, so 0.5 km of desert plus 1.5 km of grass is "Hot Desert"), **`true` in `params::defaults`**, `false` for a save without the key. `JpWorld::dominant_stage_biome` makes a land stage take the biome over most of its km; km, terrain and every other field are the survivor's as before, so only the biome-keyed numbers of a merged stage can move. Every JS golden builds `JpWorld` with it `false`. Separately, and with no switch because no number moves: a SEA stage's biome (the last land point passed, the reference's rule, still read by the weather odds) is no longer printed; the planner shows `open water`. Same day, no switch and no output change: the planner's river channels are cached under a hash of their inputs (F6), and a collapse run takes an optional `end_year` that, when sent, is where the last recorded year lands (F11); both leave every request without it as it was.

**2026-11-18 - parallel streets PS-1: town types, the direction field and the ground gate, OFF at both boundaries (owner Rulings FY, GA, GC, GF).** One switch, **`urban_parallel_streets`**: **`false` in `WorldParams::defaults` and in `params::defaults`**, and `false` for a save without the key, until the owner rules at PS-7; the exception `urban_burgage` takes, for the same reason (the owner asked to see the parallel streets measured and shown first). With it on, every town of 1 500 and up that is not a street village gets `cartalith_urban::field::plan`: a type (market-street, river-front, organic-core or no grain; never a planted grid), a doubled-angle direction field round an organic core whose share grows with the town's age, and section 9.3's ground gate (market's bank plus the bridge-strip far bank), reported on `Town::parallel` and nothing else. **At PS-1 it changes no layout**: it draws no random number and writes neither the graph nor the site; measured, the five town audits are byte-identical off and on and against Ruling GB's census at both sizes, and all 35 / 36 towns' geometry hashes match (`PARALLEL_STREETS_SCOPE.md` section 10). PS-2 is the first milestone that moves streets, behind the same switch.

**2026-11-22 - parallel streets PS-2: back streets and a bent heading on a town with a grain, OFF at both boundaries (owner Rulings GH, GJ, GM).** `urban_parallel_streets` stays **`false` in `WorldParams::defaults` and in `params::defaults`** until the owner rules at PS-7, and with it on a town of 1 500 and up whose direction field has a grain (`Town::parallel`'s `field`) is grown differently: its headings bend toward the grain by `PARALLEL_GAIN` 0.4 times the field's strength, half of the taps on an edge that runs with a strong grain become a back street (a rib of one 90 m block depth square to the frontage and a street walked both ways, with rare cross lanes), a street no longer ends as a T on a street oblique to a strong grain, `lane_pass` leaves four-cornered blocks of rectangularity 0.75 and over whole, `riverbank::second_pass` judges the town against 1.25 times its target for the far bank, and `hug_wall` refuses a jagged refit ring and keeps the grown circuit. A village, a radial town and a town with no grain are laid out exactly as with the switch off, and every reference path passes `field: None` (the 48 growth goldens and every urban golden are unmoved). This **moves generated streets only behind the switch**, so no pin is re-baselined; PS-2's measured values on the census world at 384 (quads outside the core 61.5 %, housed p10 100, FS-1 22 of 35 against a re-seed's 10, needle lots 12.1 %, FS-2 delta 0.297 market-street / 0.231 river-front, wall sharp vertices 3 / 6 / 125) are recorded as its baseline that later milestones must not worsen; the FS-2 delta, the market-street phi cap and the needle bar are judged against a re-roll of today's `grow`, not as absolute caps (Ruling GM). `PARALLEL_STREETS_SCOPE.md` sections 11 to 14. This is section 7p applied.

**2026-11-22 - one river curve for town and map, RR-T1 (owner Ruling FE item 4, answered by Ruling HC).** One switch, **`urban_river_smooth`**: **`false` in `WorldParams::defaults`** (every golden, the raw traced centreline), **`true` in `params::defaults`**, `false` for a save without the key (`LOADS_WHEN_ABSENT`), read live, new layouts only. With it on, a riverbank town's river is the stretch of the polylines the map itself draws (`river_geometry_any`, handed through `PlaceOverrides::river_smooth`) that passes within 0.75 cell of the traced vertex the town binds to, in place of the raw D8 trace; a river with no such run, and a river carried on to its sea, keep the raw path. It changes generated layouts (the river, quays, bank classes, bridge search and stamped band all read it), so it is a section 7p switch. Measured on 665 river towns at 384 x 288: offset to the map curve median 329 m -> 14 m, vertices over 30 deg 424 -> 148, buildings in water 0 -> 0; in the app (220 towns, real drawn rivers) median 354 m -> 0.1 m, 204 within 30 m. Bank: the market on the map marker's side 75.5 % -> 85.3 %; the market flips bank in 12 % of towns whose marker kept its side because `place_anchors` samples its market, so any geometry change reshuffles it. `RIVER_REALISM_SCOPE.md` RR-T1; frames in `docs/evidence/river-town-2026-11-22/`.
**2026-11-22 - a stream is a stream, RR-T2 (owner Ruling HE), under `urban_river_smooth` (no new switch).** The town calls a watercourse a stream when the map draws it in the headwater class (rank 0.5 or above); it is laid at 5 m, with no quay street and no river port. Water the map merged into a heavier run (`parallel_of`) is not a stream. Changes generated layouts; same defaults, load rule and boundary as RR-T1 above. `RIVER_REALISM_SCOPE.md` RR-T2.
**2026-11-24 - a land road meets its town where the town is drawn (owner report 2026-11-23: *"the attachment from routes (sea and land) to the settlements when you zoom in"*).** No new switch: the same **`civ.bank_sites`** (off in `WorldParams::defaults` and for a save without the key, on in `params::defaults`), and it changes only what the map draws: `civ.ways` and every reader of them (the town layouts, the planner, the saves) are untouched, no layout moves, `URBAN_RULES_VERSION` stays 5 and no golden moves. With the switch on, `get_roads` draws each generated way through `bank_site::WorldGen::route_drawn`: (1) **in the traced frame**: a way's points are whole cells and every reader takes the cell `(x, y)` for the cell itself, but the map drew them at the cell's corner, half a cell north-west of the markers, towns, rivers and terrain (2.0 px at the opening view and 126 px at x64 on seed 483920 at 384 cells, every world, switch off or on); (2) each end a town reads as its own is carried onto the town's own copy of the road by the town's bank move (`attach_ends`) and ended at the town's market as the markers' table has it (`finish_end`), unless the move or the last leg would make a river crossing the way itself does not have, when that end is not moved and ends at its own landing on its own bank; (3) the map then draws a named end (`town_a`/`town_b`) at the marker below the town layer and at the plan's market with it (`map_overlay.gd`, `_road_points_drawn`). The town point is `WorldGen::town_anchors` (the box centre: the bank point of Ruling HM or the cell centre), one source a route can read (the sea lanes attach in the overlay instead, `77bfe5e7`). With the switch off a world draws its ways exactly as before, half-cell corner included (a legacy save is unchanged). Measured (`_roadattach_probe.gd`, `tools/road_attach_drive.gd`; evidence `cartalith-native/docs/evidence/town-road-regressions-2026-11-23/`). The drawing of a way at the cell's corner is not kept as an option under the switch. This is §7p applied.

**2026-11-24 - Ruling HZ: the setback guard seeks its town's crossings first (owner, after `9087364c`).** `URBAN_RULES_VERSION` 7. Where the housing-and-crossings guard of Ruling HS would refuse a set-back layout for fewer crossings than the unshifted one, `generate` lays the town once more with `GenOpts::reseek_crossings` and the guard compares that layout instead. The second layout differs from the first only by two acts: `setback::reseek_crossing` lays a street across the river from the market's own network where none of it crosses, and `setback::gate_bridges` gives a bridge road a gate where it meets the wall, so the field-of-fire sweep keeps it (the cause read at 483920 #30: the host's crossing road stood 33 m from the nearest gate). Generated civ roads are computed before towns and are not re-routed. A town whose set-back layout still has fewer crossings is refused as before. Recorded against the 4 coastal "set back without a reason" at 483920: 3 after.

**2026-11-28 - Ruling IB: parallel streets ON for new worlds, with no visible switch; PS-7's bridge roads (owner Ruling IB and its addition, "On should be the default and not have a visible switch").** `urban_parallel_streets` (PS-1/PS-2, above): **`false` in `WorldParams::defaults`** (every golden), **`true` in `params::defaults`**, `false` for a save without the key (`LOADS_WHEN_ABSENT`), so an older save keeps its towns. It is **not a user control**: `params::NOT_OFFERED` (with `urban_burgage`, which stays off) keeps the registry row a save records but offers it nowhere (`get_param_info`'s `offered: false`, the command search, `param_catalogue::EXCLUDED`). Before switching on, PS-7 fixed the two crossings the switch lost (`URBAN_RULES_VERSION` 9, behind the switch only): for a walled town with a grain, the streets joining each river crossing to the market (`cartalith_urban::setback::bridge_roads`) are never taken by `wallhug::hug_wall` as stray, and `setback::gate_bridges` (handed the market) gates them wherever they pass the wall, judging a graze as the rampart sweep does (`cleanup::fort_clear_dist`, `cleanup::fort_keep_r`). Measured on Ruling HZ's six worlds: crossings lost 0 (PS-6: 1), setback refusals 0 (PS-6: 1), every gate and PS-2 bar held, switch-off rows unchanged (`PARALLEL_STREETS_SCOPE.md` section 20).

**2026-11-23 - the coastal and floodplain setback (owner Ruling HS, `COASTAL_SETBACK_RESEARCH.md` sections 3 and 8).** Two switches, **`urban_coastal_setback`** and **`urban_floodplain_setback`**: `false` in `WorldParams::defaults` (every urban golden), `true` in `params::defaults`, `false` for a save without the keys (`LOADS_WHEN_ABSENT`), read live, new layouts only; a world opened from a save without them is offered the update once on Ruling HN's card (`WorldGen::town_rules_offer`). `URBAN_RULES_VERSION` is 6 and the switch record gains both (a tenth fixture pins the housing guard; the nine others did not move). **It amends Ruling FK item 1** (research Q1, default yes, Ruling HS "the previous placement work must remain unharmed"): a coastal town's **quay** stays at the water (`water::build_harbour` reads the shore, not the market) and its **market** may stand back up to 600 m where a hazard gives a reason, so `harbour_front_market`'s "never farther from the water" holds only where the coastal rule does not act. Only on a 2 048-class grid (a world cell of 625 m or less, `cartalith_civ::setback::FINE_MAX_CELL_M`): on a coarser grid nothing moves (CS-0: the per-cell fields are one value over the box) and a floodplain river town records "no terrace in reach". (1) **Coast**, a box holding sea by the harbour badge's own test: the market comes to 70 m from the sea raster (within 100 m of the drawn sea), unless that point has a reason: storm surge (under `H_SURGE` 4 m within 100 m of an **exposed** sea; a sheltered shore has no surge band), a cliff top within 50 m, or marsh or flood ground; then the nearest reason-free ground no more than 600 m from the sea, recorded with its reason, the harbour street joining it to the water. (2) **River**: Rulings HG, HM and HN stand; a market on floodplain (landform 6 or flood over 0.55, and under 2 m above its channel) walks straight away from its river on its own bank to the first ground 2 m up that is not wetland, within 500 m, with a landing lane back; none in reach: it stays, recorded. (3) **The guard**: a layout the rule changed is kept only where it houses at least 0.9 of the layout without it and keeps as many crossings; otherwise the layout without it, counted as a refusal (never a reason). No raiding reason (Q4), lakes excluded (Q5), frozen towns stay frozen. **Not built**: the map marker following a coastal market (Q6; the markers' table reads the generator's market only to choose a river bank, so a coastal marker stays at its cell's point) and the trading port's continuous harbour quarter (Q7). Bars and the `H_SURGE` sweep are in `cartalith-native/docs/STATUS.md` and the research's section 8. **A deliberate change away from the reference**, whose market is the box centre or its harbour point.

**2026-11-23 - Ruling HQ's answers: the whole bridge, ferries that always land, the markers off the main thread (owner Ruling HU).** The same switch, **`civ.bank_sites`** (off in `WorldParams::defaults`, on in `params::defaults`, off for a save without the key). `URBAN_RULES_VERSION` is 5: with the switch off every layout is still rules v1's (the six v1 fixture hashes did not move), and of the bank fixtures only the ferry town moved. With it on, beyond Ruling HQ: (1) **the 400 m bridge limit counts the whole bridge, approaches included** (`cleanup::BRIDGE_MAX_SPAN_M` against the summed length of the chain's streets, the census's own measure; HQ measured the water alone), so the owner's 532187 town, 404 m with its approaches, crosses by ferry; 10 towns on the six census worlds changed from a bridge to a ferry. (2) **a ferried street's dry part stays** up to its landing (`cleanup::Stub`), so a ferry no longer takes the houses of the approach it replaced. (3) **a ferry whose road stops in the water still lands**: along the line of that road to the first dry ground (`FERRY_REACH_RIVERS` 2 river widths, a labelled judgement), else straight across, square to the centreline, past it (the 8 crossings HQ lost now all cross by ferry). (4) the house sweep's off-the-box test (HN) is removed: it swept no house on the six worlds. **Not layout:** the map's markers no longer build their table (`bank_site::market_table`) on the main thread after a sea-level move, a sculpt, an open or a parameter write: they answer the last table while a thread of their own builds the new one from a snapshot (`MarketJob`, `MarketSnap`, one job at a time), and the shell re-asks when it lands; the labels, an export copy and probes still read the exact table in place. The town context has one builder for the drawn town and the job (`urban_bridge::town_batch_in`). Bars, causes and what is left are in `cartalith-native/docs/STATUS.md`. **A deliberate change away from the reference**, which lays every crossing as a bridge.

**2026-11-23 - Ruling HN's answers: more far bank, ferries, walls along the shore, the markers on the worker (owner Ruling HQ).** The same switch, **`civ.bank_sites`** (off in `WorldParams::defaults`, on in `params::defaults`, off for a save without the key). `URBAN_RULES_VERSION` is 4: with the switch off every layout is still rules v1's (the six v1 fixture hashes did not move), v2's fixture moved again, v3's did not, and a ninth pins a town on a river too wide to bridge. With it on, beyond Ruling HN: (1) **a both-banks town's far bank** may hold up to twice the market bank's streets (`riverbank::BANK_SITES_FAR_BANK_MAX_RATIO`, against Ruling FB's 1.0, which still holds with the switch off) and draws up to 40 000 candidates (`growth::BANK_SITES_FAR_BANK_TRIES`, against 2 600). Measured on the owner's town, both bound, the tries first; the share stays the town's shortfall, so no town is grown past its target. (2) **a crossing longer than 400 m over the water is a ferry** (`cleanup::BRIDGE_MAX_SPAN_M`, the owner's figure as a labelled judgement, bracketed by Regensburg's 336 m and Prague's 516 m). It has no bridge street and a landing on each bank at the water's edge (a `ferry` detail drawn as a dashed route between two landing stages), and every prune keeps the street piece at each landing (`Graph::ferries`). The span is the length of the bridge's streets that lies in the water, not the whole chain with its dry approaches. (3) **a wall left over the water** after its wet vertices go is routed round the water along the shore (`wallhug::ring_round_water`: A* over an 8 m lattice clear of the water by 6 m, pulled straight, never self-crossing, never across a gated river wall), and a spike tip that cannot go alone goes with the dry vertex at its base. **Not layout:** the markers' table (every settlement's town origin and market, 0.75 s at 234 settlements) is built in the generation worker's render warm-up, `WorldGen::warm_render_caches`, not at the first marker draw on the main thread after a generate or an import. A live sea-level move still rebuilds it on the main thread (measured), and so, by the same key, does a sculpt (not measured). Bars, causes and what is left are in `cartalith-native/docs/STATUS.md`. **A deliberate change away from the reference**, which lays every crossing as a bridge and draws no water to route a wall round.

**2026-11-23 - a town's water is the map's water, and its market's bank is the marker's (owner Ruling HN, the follow-up to Ruling HM below).** The same switch, **`civ.bank_sites`**: `false` in `WorldParams::defaults`, `true` in `params::defaults`, `false` for a save without the key, and **a world opened from such a save is offered the update once** (a card that blocks nothing; "no" writes no parameter, so it is never the user's rule for the next new world, Ruling EV). `URBAN_RULES_VERSION` is 3: with the switch off every layout is still rules v1's (the six v1 fixture hashes did not move), the v2 fixture moved, and an eighth pins a town on the map's shore. With it on, beyond Ruling HM: (1) **lake and sea**: the town's water raster asks the host where the map draws lake or sea (`UrbanWorld::map_water`; the renderer's own rule, the bilinear of its shore field, held to the tiles' water mask by a test), at each 22 m cell's centre and four corners, in place of the reference's nearest-cell lake; the sea share that names a town seaside keeps the reference's test, so no site kind, port or badge moves; the look's `smooth_shores` is not read (a layout cannot follow a view), so the default look's shore is the one; (2) **the town's point** is where its road reaches the bank, else Ruling HM's rule, and never in the map's drawn lake or sea; (3) **the town's river** at a junction is the run the map draws wider through the box, 8 m wider than drawn, and never so wide that it covers the point the town was stood on; (4) **the layout rules of that regime** (`GenOpts::bank_sites`): the rampart sweep keeps the market's streets as well as the largest piece, ground past a river's end is the market's bank, a village is fitted from 97 % of its target (80 % elsewhere), no street stands in the water or off the box but a bridge (a chain of wet streets one of which crosses the town's own river), no house stands off the box, and the wall's vertices in the water go unless a water gate stands on the run; (5) **the marker** reads the market the layout puts down (`cartalith_urban::generate::market_only`, the generator's own market code run without laying the town out; a full layout only where the candidates stand on two banks), and where no clear point is left on the market's bank it stands at the market's own dry ground rather than across a river, so it may stand inside a stroke's one-pixel floor at the opening zoom. **The river look's width slider moves no town**: every width read is the geometry's on the ground. Bars, causes and what is left are in `cartalith-native/docs/STATUS.md`. **A deliberate change away from the reference**, which has no drawn water to agree with.

**2026-11-23 - a river town stands on the drawn river's bank, with a river as wide as the map draws it (owner Ruling HM, and the owner's report of the same day).** The same switch, **`civ.bank_sites`** (the ruling names it; a second switch would let a world show its marker on the bank and its town in the river): `false` in `WorldParams::defaults`, `true` in `params::defaults`, `false` for a save without the key. **From this change it moves generated town layouts**, so the paragraph below, which says it changes no generated output, describes the switch as Ruling HG left it. Town layouts are generated on demand by the host, not in the pipeline: no JS golden and no baseline pin reaches them, and with the switch off every layout is as before (the six rules-v1 fixture hashes of `cartalith_civ::town_freeze` did not move). `URBAN_RULES_VERSION` is 2, with a seventh fixture for the new path, and the per-town switch record gains `civ_bank_origin`. With it on: (1) a settlement whose cell centre is inside its drawn river is laid out round the nearest dry point 30 m outside that river's edge (`bank_site::origin_point`), on the bank its roads are on; (2) the edge is the river's **width on the ground** (`RiverGeometry`'s `widths`, RR-1's law, with no pixel floor, no zoom law and no look), because a layout is generated once, hashed and may be frozen in a save, so it cannot follow a view: this is the edge every view's stroke converges on as the zoom deepens under the default look; (3) the town's own river is laid at least that wide (it was 12 to 46 m while the map drew up to a cell, 2 083 m at 384 cells) and every other drawn river in its box is open water to it; (4) its box grows by twice its distance from the river, so the river stays in the box and the bank keeps the reference's depth of land; (5) the host's roads keep to the market's bank; (6) the marker follows the market's bank. **What stays on the cell**: the settlement's cell itself, its seed, its site kind, its wall's relative elevation, and every road's own points. Measured on six worlds (`cartalith-native/docs/STATUS.md`): building corners inside a drawn river fell from 22-76 % of all corners to 0-107 corners a world, the fronted bank share rose on all six, housed p10 held on four and fell on two (by 2 and 7 points), no river town lost its river. (7) A town that stays round its cell, clear of the drawn river, beside one drawn wider than a town's own 46 m channel has its box grown by that river's width (`TOWN_CHANNEL_MAX_M`), for the same land. **A deliberate change away from the reference**, which has no drawn river width to agree with: its towns read a 12 to 46 m channel whatever the map draws.

**2026-11-22 - settlements stand on the river bank (owner Ruling HG).** One switch, **`civ.bank_sites`**: **`false` in `WorldParams::defaults`**, **`true` in `params::defaults`**, `false` for a save without the key (`LOADS_WHEN_ABSENT`). **It changes no generated output**: every settlement keeps its cell, nothing in the engine reads the field, and no golden or baseline pin moves (it is a switch because the ruling asks for one, and so that a saved world keeps the look it was saved with). With it on, the shell draws each settlement's marker at the point `cartalith-godot`'s `bank_site::bank_point` answers for the density the map is drawn at (`WorldGen::settlement_bank_offsets`, read by `map_overlay.gd::_settle_pos`): the nearest dry point clear of every drawn river stroke (`river_geometry_any`; the edge is half of `river_px_width`, so the one-pixel floor counts) by 2 px, on the bank the cell centre is already on, and west (then north) for a centre on the centreline, where such a town's market more often stands (measured: 30 of 41 on the three seeds it was chosen on, 10 of 18 on a fourth; a weak lean, and the cause in the layout was not traced). **Derived at draw time, never stored**, for two measured reasons: the drawn stroke's width in cells follows the zoom (a 0.4-cell river is 0.4 cells wide at x16 and a whole pixel, 0.4 cells at 384 or 2.2 cells at 2 048, at the opening view), and a settlement reaches the map by six paths (the placement cascade, the river constraint, junction hamlets, seeded villages, recovery hamlets, a hand drop with or without Snap to water), which one function then covers. **Why the cell is not moved** (the ruling's first wording): a whole-cell move that clears the stroke and keeps the town within `SUIT_RIVER_FRONT_M` of its river exists for only 54 to 62 of the 108 to 118 settlements inside a stroke at the opening view on the four 384 x 288 census worlds, and a moved cell would re-route roads and re-seed villages, so other settlements would move too. **Not built: the town layout's origin.** The layout still reads the cell (`um_place_context_with`), so close up the town plan and the roads meeting it are where they were. Laying the town around the bank point is an owner question, not a field: the drawn river's width is a share of one cell (`river_realism::W_MAX_CELLS`), so on a coarse grid its edge lies further from the centreline than the 625 m a river town may stand from its river (`SUIT_RIVER_FRONT_M`; at 384 cells over 800 km a 0.9-cell river's edge is 940 m out) and a town laid on that edge has no river in its box; and it moves every river-town layout, which the town-layout save (Rulings GZ, HA) reports as a difference on a frozen town (`OUTSTANDING_WORK.md` 2a). The switch itself touches no layout: nothing but `bank_site.rs` reads it, so a frozen town's check is the same with it on or off. Measured, frames and mutants: `docs/STATUS.md` ("Settlements stand on the river bank"), `docs/evidence/settlements-on-bank-2026-11-22/`.
**2026-11-17 - under-built towns, Ruling GB: a widened growth disc and a bridge search.** Two switches, **`urban_growth_water_widen`** and **`urban_town_bridge_search`**: both `false` in `WorldParams::defaults` (the reference's radius and single bridge point, every urban golden), `true` in `params::defaults`, `false` for a save without the keys (`LOADS_WHEN_ABSENT`), read live, new layouts only. (A) A town whose reach disc is under 0.8 land grows over 1 / sqrt(land share) times its reach, at most 1.6 (organic plan, not a street village, not stretched); (B) where the site's bridge point cannot hold a crossing, a both-banks town's second layout tries the nearest centreline vertices (25 m apart, at most 24) with the same tests, and `Site::alt_bridge_pt` keeps that span through the real-water sweep. Goldens and `fh_r2_baseline` / `g1_baseline` unmoved (off by control flow); census, every must-hold bar held but the wall/hull maximum at 2 048 (1.21 -> 1.25, one town that gains 14 points); two named targets only partly met and three towns worse, listed in `STATUS.md`, "Under-built towns, Ruling GB".

**2026-11-16 - harbour towns lay out to their water, and a port candidate is a town within about 4 km of the ocean (owner Ruling FK).** Two switches, because they are two concerns: what a harbour town's plan looks like, and which towns are port candidates. (1) **`urban_harbour_front`** (item 1). The reference pins every real-water town's market at its box centre (v0.98's overlay rule), so a town whose sea is a strip at its box edge grew 400-650 m inland of it (`cfa1cf0d`'s frames), and its harbour stood alone on the shore; a river traced to the last land cell ended at the market. With the switch, for a town whose box holds sea (`um_box_has_sea`'s test): (a) the adapter carries a river whose traced end stops in the box down the trunk it stopped on (`urban_adapter::river_downstream`; a junction is another traced river's cell within 1.5 cells and no higher) and on to the sea in a straight line (`river_to_sea`), as a second water context (`UmWater::to_sea`), never in place of the traced one; (b) `cartalith_urban::generate` lays the town out as the reference does, and when the town's body (buildings within `max_rf` of the market) has no house within `HARBOUR_REACH_M` (23 m: half a 22 m raster cell, the quay's 5 m inset and its 7 m width, a labelled judgement) of its open water, or when the river was carried on, lays it out again: the market moved toward the nearest open water to the reference's own market-to-harbour distance (`placeAnchors`' 100 m, 120 m on a `river` site; `harbour_front_market`), onto the bank a dry line joins to the host's roads (`harbour_market_reaches_a_road`), a street from the market down to the water (`harbour_street`), the host's roads kept where the map draws them (laid from the pin, joined to the market at the nearest point a dry line reaches, else at their inner end as the reference joins them; `routes::build_primaries_from_paths_at`, `dry_join`), and the carried river; then, if that costs the town its houses, the carried river alone. A second layout is kept only when it houses at least `HARBOUR_HOUSING_KEEP` (0.9, a labelled judgement) of the first's people or of the target, whichever is less; otherwise the reference's layout stands (one harbour and one river-mouth village at 384 keep it, `STATUS.md`). The layout reports where the map pin falls (`Town::pin`: the box centre where the market moved, the market otherwise), and the map's town layer and the City Viewer's POI pins anchor on it (`layout["pin"]`, falling back to the market), so the town's water still lies on the map's. `urban_riverbank` is not reused: it governs a river town's banks, this every harbour town. (2) **`civ.port_reach`** (item 2): `civ_is_coastal`'s port-candidate radius in `place_settlements_on_rivers` is `PORT_REACH_KM` (4 km, rounded to whole cells, at least one: `civ_port_radius_cells`) instead of the reference's `max(6, floor(gw / 60))` cells (about 12.5 km at 384); `civ.port_shore` is not reused, since it moves towns and this decides which are candidates. Both **`true` in `params::defaults`, `false` in `WorldParams::defaults`** and for a save without the key; no JS golden reads either (the urban goldens pass `GenOpts` with both fields off and are byte-identical by control flow; placement goldens call the reference entry points). Numbers in `STATUS.md` ("Harbour towns built to their water").

**2026-11-16 - the town leftovers: a street village's market on its roads' bank and at its landing, and the bank walk on one bank (`TOWN_GENERATOR_JUDGEMENT.md` changes 2 and 5's open bars; Ruling FK's left item (iii)).** No new switch: each change is confined to an existing switch's path. (1) **`urban_street_village`** now also moves a street village's market point, which the reference pins at the box centre (v0.98), in two cases: across the river to the landing on the bank holding more of the host's roads within `max_rf` (`village::road_bank_market`; only abeam of the river, `village::abeam`, since past a river's end "the other bank" is the side of its extension), and down to `LANDING_M` (32 m, a labelled judgement) from its river's channel edge when the box centre stands further inland (`village::landing_market`; the reference's ring search then sets it on dry ground joined to a road, Ruling FK's path). `Town::pin` keeps the reference's market in both, so the village sits on the map where it did and the host's roads are laid from the pin (`routes::build_primaries_from_paths_at`). Its tofts line a road along the bank on its river side too, cut back a metre short of the water (`village::bank_behind`), and a green that cannot stand within the judgement's 60 m of the market point at its drawn size is laid at 0.85 or 0.67 of it (`plaza::GREEN_SHRINK`). (2) **`urban_riverbank`** now also offsets the wall's bank walk to the market's bank by `Site::bank_side` at every centreline vertex (`fortify::town_bank`); the reference's per-vertex test (`nl . (market - v) < 0`) is a coin toss where the river runs toward the market and drew the wall across the river every few tens of metres. Both switches stay **`true` in `params::defaults`, `false` in `WorldParams::defaults`** and for a save without the key; the urban goldens pass `GenOpts` with both off, and `fh_r2_baseline`/`g1_baseline` lay towns out with every switch off, so none moves. **Measured and not kept:** a new switch `urban_river_growth` (a chartered river town's growth demand read 1.6 times nearer along its river, `growth::river_demand`) moved the judgement's 15 % riverside share not at all and worsened wall / hull p90, so it was removed with its plumbing; and a shore pull for walls over the sea (`wallhug::pull_off_open_water`) moved no ring out of the water and walled a 2.47 ha field, so it was removed. Numbers in `STATUS.md` ("Town leftovers").

**2026-11-17 - the town leftovers, second pass: a landing lane for river villages, walls set on the shore, the drawn town box (`OUTSTANDING_WORK.md`, the judgement row's (h), Ruling FK's left item (iii), the planned-versus-drawn box row).** No new switch: each change is confined to an existing switch's path. (1) **`urban_street_village`** now also lays a lane (`village::landing_lane`, 4 m, ending 2 m short of the channel) from a street village's market straight down to its river when the landing or its roads' bank moved the market (`Town::pin` set, not by the harbour front) and it stands more than 10.8 m (two of the census's street widths) from the channel's edge; a street or lane the lane runs along takes its provenance, a primary keeps its own. Up to two tofts (`LANDING_TOFTS`) on a landing lane or on Ruling FK's harbour street are platted first, nearest the water, even in a village its block lots already house; a village with no landing street is platted exactly as before. (2) **`urban_wall_hug`** now also sets the fitted wall's stretches over an open-water cell on the shore (`wallhug::snap_wall_to_shore`): the reference's circuit builder clips a hull to the land only on a coast site, so a river-mouth town's sea side kept its clearance over the sea; each wet sample moves at most 45 m, a dry vertex never moves, gates stay on the ring, a bastioned trace is left alone, and a ring the snap cannot dry is kept as it was. (3) **No generation output:** `urban_layout_boxes` reports the box the town is drawn in (the stretch verdict cached by a content key, `urban_adapter::stretch_choice_key`). Both switches stay **`true` in `params::defaults`, `false` in `WorldParams::defaults`** and for a save without the key; the urban goldens pass `GenOpts` with both off, and `fh_r2_baseline` / `g1_baseline` (all 11 ignored tests) pass unchanged. Numbers in `STATUS.md` ("Town leftovers, second pass").

**2026-11-16 - river towns stretched along their river (owner Rulings FN and FQ); on in the app since 2026-11-17 (Ruling FS).** One switch, **`urban_river_stretch`**: **`false` in `WorldParams::defaults`, `true` in `params::defaults`**, and `false` for a save without the key, as this section's rule asks. It first shipped off in both as a prototype (`496c7a2d`) because it worsened housed share, wall / hull p90 at 384 and unbuilt ground inside walls. Ruling FQ asked for it on once those rows were fixed, with the riverside bar lowered from 15 % to about 5 %; the rows were fixed (below) but the share measured 4.1 % (384) and 3.7 % (2 048), so it stayed off at both boundaries, an exception to this section's rule, pending the owner. **Ruling FS (owner 2026-11-17) accepted the measured share and removed that exception**, once the 246371 #11 "stretched town loses its water" frame was diagnosed: not a stretch defect but a drawing fault of the *unstretched* town, whose river band crosses itself at a tight bend; the map look's fill then fanned the polygon from its first vertex and painted 877 ha of open water the engine's mask does not have (`urban_layout_draw.gd::_fill_parts` now resolves such an outline into simple pieces; `_bandfill_probe.gd`). The class audit found no stretched town that loses water, quay or harbour against its unstretched layout (`cartalith-native/docs/evidence/river-stretch-2026-11-16/fs/`). If the owner drops it, it is scrubbed, not kept as a second path. What it changes: a river town of 1 500 and up (`cartalith_urban::stretch::STRETCH_MIN_POP`; in practice about 5 000 and up) with a real centreline, `urban_riverbank` on and no sea in its reference box is planned on its river (`stretch::plan_river_stretch`: depth 450 m, reach `max_rf^2 / 450` up to 1.5 x `max_rf` each way, cut at open water, a 120 m unbuildable bank, another settlement's reach or the half-way line to it) and laid out in a box elongated along it (`GenOpts::site_box`; `um_water_ctx_box`, `um_terrain_ctx_box`, `um_primary_paths_reach`); every stage that zones by distance from the market reads `Site::market_dist` (`StretchFrame::dist`), and a road along the market's bank is laid before growth (`stretch::lay_river_spine`). **Ruling FQ's fix** is a test on the result, not a retuned constant: the stretched layout is kept only where it holds the ruling's bars, each by its own bound or by being no worse than the same town unstretched (`stretch::stretch_holds`: housed at least 90 % of target, wall at most 1.12 x its hull, the square inside the wall, no unbuilt patch inside it over 0.5 ha); else a milder plan with half the extra reach is tried (`StretchPlan::milder`); else the town is laid out in the reference's box (`urban_adapter::run_layout`, `UrbanContext::plain`), as with the switch off. The map's town layer claims pins and culls by each town's planned box (`WorldGen.urban_layout_boxes`), not the reference's 1.7 km. The site kind and the harbour front keep the reference box's answers. `urban_riverbank` is not reused: it governs a river town's banks, this its extent. No JS golden reads it (the urban goldens pass `GenOpts` with `site_box` and `river_stretch` `None`, byte-identical by control flow); `fh_r2_baseline` lays towns out with `PlaceOverrides::default()` (`river_stretch` `None`) and `g1_baseline` lays none out, so neither moves. Numbers and frames in `cartalith-native/docs/evidence/river-stretch-2026-11-16/` (`fq/` for Ruling FQ).

**2026-11-16 - a founding year for every settlement (owner Ruling FO item 1).** One new switch, **`civ.founding_year`**, the usual §7p shape: `true` in `params::defaults`, `false` in `WorldParams::defaults` (the reference has no founding year) and for a save without the key, so an old world is never stamped on load. It adds one field, `PlaceExtras::founded: Option<i64>`, beside the place-editor extras keyed by the stable `tid`, saved as `extras.founded` (`SAVEFILE_COMPAT.md` 9.1; absent means unknown, year 0 is a year). **Why this derivation and not another.** The year is `-um_infer_age(max(pop, 20))`, minus the engine's own existing settlement age (the reference's `_umInferAge`, which the town generator already draws a town at), measured back from the civilisation timeline's year 0, so a place's founding year and the age of its drawn town are one fact and there is no second clock. The model is monotone in population, which is the growth order the engine already assumes (larger is older). It reads no random number and nothing reads the year, so no settlement, name, population, road or golden moves; `fh_r2_baseline` and `g1_baseline` did not move. The timeline's collapse and recovery steps found nothing to derive from: they never found a settlement (`TIMELINE_SCOPE.md` section 8 defers founding), a settlement's ownership spans start at the first recorded year, which is a lower bound on nothing, and a faction's history has no founding date; the one other fact the engine has is a hand drop, which is founded in the year the timeline cursor shows. **What it deliberately does not do:** back-fill an old save (unknown stays unknown), or follow a later change to the age override (the year is a stored fact, not a view of `age`). Editing: `civ_edit_settlement`'s `founded` / `founded_clear` keys, refused beyond +-1 000 000 and when both are given; a call that sets only the year does not mark the civ layer stale.

**2026-11-22 - every faction may be deleted, and a settlement of no faction keeps its own garrison (owner Rulings GI and GK).** Ruling GI made zero factions a valid world: with no faction there is no faction army, levy or war, and every settlement keeps its own garrison, `cartalith_civ::garrison::loose_garrison` (the unchanged manpower model's standing army for a polity of one). That needed no switch: no world with a faction moved. Ruling GK extends it to the unclaimed settlements of a world that keeps its factions, which changes their garrison readouts and siege garrisons from none to a figure, so it is a switch, **`civ.loose_garrisons`: `true` in `params::defaults`, `false` in `WorldParams::defaults`** and for a save without the key. No generated output and no JS golden reads it (garrisons are read live in `civ_military_bridge::garrisons_for`); `fh_r2_baseline` and `g1_baseline` do not read garrisons and held. Ruling GK item 2, without a switch: loose garrisons read the world's `civ.base_ag_tech`, not the Unclaimed row's default (no shipped world had loose garrisons in a faction world before, and the zero-faction state was one day old). This is §7p applied.
**2026-11-22 - sea lanes that call at ports, stop running side by side and share trunks, and siting that reads confluences and the coast (owner findings F16, F39, F36).** Two switches, **`true` in `params::defaults`, `false` in `WorldParams::defaults`** and for a save without the key; no JS golden reads either (`civ_sea_routes` keeps its signature and calls `civ_sea_routes_lanes` with the switch off; the suitability goldens pass `confluence: None`). (1) **`civ.sea_lanes`** (F16, F39): the reference traces each lane pair's least-time path alone, so lanes sail past ports (cause of F39: nothing makes a lane call, and open water costs the same everywhere, so the owner's seed-83744 lane arcs 4 km off the coast, which the owner then chose to keep: Ruling GU) and run as parallel wires (F16: no lane is attracted to another). `cartalith_civ::sea_lanes::lane_paths` splits a lane at a port within `CALL_RADIUS_CELLS` (6), prices a cell in another lane's 4-cell zone at 2x away from ports, merges near-parallel lanes after smoothing (`snap_parallel`), and re-traces every lane three times with `way_merge`'s trail-reinforcement discount, keeping a re-trace only within `DETOUR_TOL` (0.25) of the pair's own wind-and-current time. All the numbers are labelled judgements. **Revised three times, 2026-11-22:** the first build priced coastal water at 0.85 of open water (Ruling GR: too close); the second used a 2.5 km standoff cost (Ruling GS); the third a swing cost on cells far from a lane's own chord, which also pulled the seed-83744 arc onto the coast (Ruling GU). None exists now: no cell is priced for nearness to land or distance from a chord. The trunk discount applies only at or beyond half the lane's own median land distance (`REUSE_OFFSHORE_SHARE`), so a long offshore lane is not drawn onto a coastal trunk; anti-threading (the zone cost and `snap_parallel`) stands. (2) **`civ.site_map_terms`** (F36): `build_river_confluence` adds a cell two traced rivers share, valued by the joined river's tier, as one more suitability term (0.15) and 0.10 more on the existing coast term, inside the ranking as Ruling N requires; the settlement explanation lists both. `fh_r2_baseline` and `g1_baseline` re-recorded with attribution: forced off, both switches leave all 11 ignored tests holding; `civ.sea_lanes` alone moves none; `civ.site_map_terms` alone moves 20 of 20 worlds. Numbers in `STATUS.md` and `cartalith-native/docs/evidence/sea-routes-siting-2026-11-22/`.
**2026-11-22 - settlements founded where roads converge (owner finding F27, Ruling GL).** One switch, **`civ.junction_settlements`, `true` in `params::defaults`, `false` in `WorldParams::defaults`** and for a save without the key; no JS golden reads it (the pass is port-only, called only behind the switch; `civ_seed_villages` and every reference function keep their signatures). `cartalith_civ::junction::civ_junction_settlements` takes the drawn ways and the settlements, finds junctions (way ends within `JUNCTION_TOL_CELLS` 2.5 of other ways, degree 3, a way passing through counting 2), and founds a hamlet with chance `JUNCTION_BASE_CHANCE` 0.35, x(1 + `JUNCTION_RIVER_BOOST` 1.0) within 4 km of a river, x(1 + `JUNCTION_MIDWAY_BOOST` 0.8 x midness) where midness is how evenly the site sits between its two nearest Town-or-larger settlements (both within 150 km), capped at 0.95, village spacing kept; all numbers are labelled judgements (the owner gave none). At generation it runs before the village pass (measured: after it, villages had already filled every junction's surroundings, 0 or 1 founded per world) with its own stream (`JUNCTION_STREAM_SEED` xor the settlement count), so no other draw moves; founded hamlets are appended as villages. In recovery-mode `civ_run_collapse_simulation` steps the same function runs over the carried-forward ways, a step's share of a century of the chance, on a per-year stream; they are written to the snapshots. Attribution (forced off): `g1_baseline` manpower moves 20 of 20 and its FIELD_CAP count 18 to 13; `fh_r2_baseline` belief moves 20 of 20, roster, relations and urban 0 of 20. Numbers in `STATUS.md` and `cartalith-native/docs/evidence/junctions-2026-11-22/`.

**2026-11-22 - borders follow terrain (owner Rulings GN and GO).** One switch, **`civ.border_friction`**, a strength in `0..=1`: **0.6 in `params::defaults`** (the research's Q7 default the ruling accepted), **0 in `WorldParams::defaults`** and for a save without the key. At 0 the territory is §7b's cost-distance Voronoi exactly, by control flow (`cartalith_civ::border_terrain::assign_territory_terrain` returns `assign_territory`). Above 0 the sweep reads a second field, `territory_friction`, built from the road cost, which itself is never changed, so the road network, the journey planner and the settlement explanation are bit-identical (`border_friction_moves_territory_not_roads` hashes ways, sea routes and road edges at both strengths). Why a second field rather than a stronger road cost: the road cost is a reference constant tuned for roads and read by golden-pinned consumers (`BORDER_FORMATION_RESEARCH.md` §3 O1). The friction prices height above the range-scale mean (not steepness, not valleys: both were measured and made borders worse), discounts passes by the route-corridor detector, multiplies by the router's biome friction and marsh penalty, and charges rivers both ways through an edge cost; then `snap_seams` moves each seam onto a ridge, canyon floor or major river within `gw/64` cells, never handing a settlement to another faction; the shell draws the seams as a smoothed line (`civ_border_lines`), empty at 0. No JS golden reads territory (§7b). `fh_r2_baseline` and `g1_baseline` were re-recorded under the ruling with attribution: at 0 all 12 ignored tests held. This is §7p applied.

**2026-11-23 - provinces follow the nations' border logic (owner Ruling HR).** No new switch: the same **`civ.border_friction`** (0.6 in `params::defaults`, 0 in `WorldParams::defaults` and for a save without the key), because a province's split is the same question as a nation's and one strength keeps them consistent. At 0 the provinces are `civ_generate_provinces`' nearest-seat split exactly, by control flow (`cartalith_civ::border_terrain::provinces_terrain` returns it), so the JS reference `_civGenerateProvinces` is still that path. Above 0 the province list is still `civ_generate_provinces`' (ids, names and seats unchanged, so the vault's `Province::id` links hold); the cells are grown from each seat over the same friction and river edge cost through the same sweep (`assign_territory_with_edges`) with steps between factions impassable, then snapped by `snap_seams` once per faction onto the same walls, with the seats as pins (a town may change province, never faction); the seams are drawn as a lighter line (`civ_province_lines`), and the raster province line is not drawn on such a world. Edits carry the grown shape (`carry_provinces`) rather than re-cut it, because the friction rasters are not resident after a generate; painted-in cells take the nearest seat until a Recompute. No `fh_r2_baseline` or `g1_baseline` pin moves with it (three of the twelve were already red on `origin/main`, byte-identical with the province call bypassed; STATUS). This is §7p applied.

**2026-11-22 - city-states and spheres of influence (finding F26, owner Ruling GL).** One switch, **`civ.city_states`: `true` in `params::defaults`, `false` in `WorldParams::defaults`** and for a save without the key. A settlement of no faction with at least 5 000 people (`cartalith_civ::city_states::CITY_STATE_MIN_POP`, placed in the measured gap between towns, at most 2 609, and cities, at least 7 316) is a city-state; one bounded multi-source sweep from every city-state over the territory cost (the road cost, or Ruling GO's friction with its river edge cost), each seat's steps divided by `territory_weight(pop)` and stopped at a tenth of the grid width (`SPHERE_REACH_FRAC`, a judgement picked by measurement), gives each sphere the unclaimed land its front reaches first. Claimed land, water and other spheres are walls; a faction's settlement is never aligned. Ruling GL's "no automatic factions": loose places inside a sphere are aligned and shown, never changed; only the user's **Make this sphere a faction** (`WorldGen::civ_promote_sphere`) appends a faction through the roster, moves the seat (made its capital) and its aligned places into it and writes the sphere's cells as committed Territory paint, as one undo step (`EntryKind::SpherePromote`). The spheres are derived on read (`cartalith-godot`'s `city_state_bridge`), from the claims on screen and the settlements of the recorded year they belong to, so they follow the collapse/recovery timeline per recorded year with no stored state and no save-format change; `compute_civilisation` never reads the switch, so no JS golden and no `fh_r2_baseline`/`g1_baseline` pin moves (all held). Why derived rather than generated: a sphere depends on populations that the timeline changes per year, and Ruling AT already keeps the claims on screen per year; deriving keeps one source of truth. This is §7p applied.

**2026-11-22 - the orogen gullies' first lattice cell is at least 6 grid cells wide (`cartalith_terrain::orogen::MIN_LATTICE_CELLS`; the ice-area vertical streaks; `OUTSTANDING_WORK.md` "ice/white map streaks").** The Ruling CU gully term keys its first octave to 20 km, so on cells wider than about 9 km its stripe (period one lattice cell) was about two cells wide, the grid's Nyquist limit: alternate columns 150 m apart on a high plateau, the vertical streaks the owner saw on white ground (seed 4242, 256 x 192, 2 400 km). Found by generation ablation (`tests/ice_column_ripple.rs`): only `tect.orogen_relief` off removes it (grid-scale alternation along x 1.374 on, 0.641 off). The cap `f0 <= gw / 6` applies to the first octave only, so every world whose cells are under about 3.3 km at the 20 km wavelength, which includes the 800 km worlds from 256 cells up, generates byte-for-byte as before (no pinned golden or baseline moved: `cargo test --workspace` green before and after). Widths of 2 / 4 / 5 / 6 / 8 cells read 1.374 / 1.189 / 1.054 / 0.978 / 0.901 along x against 1.224 / 1.140 / 1.052 / 0.973 / 0.914 along y; 6 is the least that is isotropic (a labelled judgement). Changes the height field of coarse-cell worlds (the 256 x 192 / 2 400 km example, and planet-scale worlds, whose first lattice cell was about one grid cell wide); the app default (`orogen_relief` on) only; the JS goldens and `WorldParams::defaults` never run the term. No dual path: the old behaviour is gone.

**2026-11-22 - frozen towns are outside the switch story (owner Rulings GZ and HA, `TOWN_LAYOUT_SAVE_SCOPE.md`).** No new switch, and no generated output moves: an unfrozen town is the computation it was, and the JS goldens are untouched. A town a user has marked (a POI, label, icon or saved measurement in it) is **frozen**: `urban_layouts` serves its stored layout (`entities/town_layouts.json`, `SAVEFILE_COMPAT.md` §9.10) instead of generating it, so **its drawing is stored data, not generator output**, and a later §7p change to the town generator (a new switch, a re-baseline) does not reach it. The user is told instead (the City Viewer's banner, "Check frozen towns", the open report) and re-lays it explicitly with "Re-lay with current rules" (one undo step, marks follow, none deleted). What a §7p change must do now: **bump `cartalith_civ::town_freeze::URBAN_RULES_VERSION` and re-pin its six fixture hashes** whenever it moves a generated layout under any switch setting (`the_rules_version_and_fixture_hashes_are_pinned` goes red otherwise), so frozen towns can name the version they were drawn by. A new `urban_*` switch must be added to `town_freeze::switch_record` (its exhaustive destructure of `PlaceOverrides` makes that a compile error, not an omission); a switch absent from an older recipe reads as off.

**2026-11-28 - `ramp_strength` ships at 0.3 (owner Ruling IC item 6).** `TerrainAppearance::default()` started the colour ramp at 0.0, so editing the ramp changed nothing until a second control was found (and `right_dock.gd` folded the Colour relief row to a dead line). Now `0.3` (a labelled judgement, the owner's "about 0.3"); `js_reference()` pins `0.0` explicitly, so the JS-parity path never enters the ramp. A deliberate look change, so §7p: no old save is re-baselined. `appearance.json` now always writes `ramp_strength`, and `project_open` pins a file without the key (or without an `appearance.json`) to `0.0` (`pin_pre_ic_ramp`), so a project saved before keeps the look its author saw; a stored value is never overwritten. Measured on seed 483920, 1024x655, the shipped look, 0.3 against 0.0 over the map rectangle: fit 51.8 % of pixels move by more than 2/255 (mean 5.99/255, max 38.0), x4 52.7 % (5.62, 39.0), x16 95.6 % (14.01, 47.3); the unchanged remainder at fit and x4 is sea, which the ramp never touches. Frames: `cartalith-native/docs/evidence/ic-rows-2026-11-28/`. Pinned render tests that hash or measure the default image now build it with `TerrainAppearance::ramp_off()` (the pre-IC default) so they keep protecting the feature they name; the new default is pinned once, in `appearance_tiers.rs::ramp_ships_visible_at_point_three`. This is §7p applied.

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

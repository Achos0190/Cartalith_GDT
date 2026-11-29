# Roadmap

A sketch, deliberately not over-planned. Each phase gets its own scope document —
as `archive/MVP_SCOPE.md` serves Phase 1 — written when it starts, informed by what the
previous phase actually taught.

**This file defines the phases. It does not track them.** Read it for what a
phase *is*, where its boundary sits, and which decisions shaped it. For where
any of it stands today — done, partial, blocked, declined — read
**`cartalith-native/docs/STATUS.md`**, which is the only place progress is
recorded. Where a phase description below was written before the work started
and the work then contradicted it, the correction is recorded in the phase's own
section rather than by quietly rewriting the original text.

## Phase 0 — Walking skeleton

No engine logic. Prove `gdext` + Godot + Rust builds and runs on two targets
with placeholder content: a triangle, a button, a printed line. Steps in
`TOOLCHAIN.md`.

The two targets are Windows and Android — committed at `export_presets.cfg`.
A WASM target was considered (`DECISIONS.md` §2) but has never been committed to
and is not scheduled.

**The Android export is the risk.** gdext's own docs call Android support
experimental (`REFERENCES.md`). Surface trouble here immediately rather than
discovering it mid-Phase 1.

## Phase 1 — Terrain MVP

Scope in `archive/MVP_SCOPE.md`, which carries the seven success criteria. The phase is
the full pipeline — tectonics, height, climate, erosion, hydrology —
parity-verified (`PARITY_TESTING.md`), rendered in 2D, reading HTML saves
(`SAVEFILE_COMPAT.md`), and packaged as an `.exe` and an `.apk` confirmed on the
owner's hardware.

Two things belong in the definition of done and are easy to forget: the **credits
screen** and a **licence check** over the crates pulled in (`PROVENANCE.md`).

## Phase 2 — Civilisation layer

Block 2: factions, settlements, territory, roads, provinces, economy. A new
`cartalith-civ` crate depending on `cartalith-engine`'s terrain without modifying
it. `archive/PHASE2_SCOPE.md` carries the milestone definitions.

It will need its own golden data. Settlement suitability is exactly the kind of
subtly-tuned scoring — soil × rainfall optimum, flood penalty, coastal preference
— that a rewrite gets plausibly wrong; read the v1.30 "one function" CHANGELOG
entry before starting.

The Journey Planner is large and largely self-contained. Consider it a sub-phase
rather than bundling it. **That advice was taken**: it became its own scope
document, `archive/JOURNEY_PLANNER_SCOPE.md`, with six engine milestones and five
integration steps. Economy aggregation was likewise split out into
`archive/ECONOMY_SCOPE.md`.

## Phase 3 — Rendering and 3D

Two halves, scoped separately.

**2D fidelity beyond MVP's "correct and plain"** — multi-octave grain, hillshade
quality, NPR styles — is `archive/TERRAIN_APPEARANCE_SCOPE.md`, six milestones plus a
follow-up.

**The 3D drape** deferred in `DECISIONS.md` §4, and with it the point to evaluate
`Terrain3D` and `godot_heightmap_plugin` (`REFERENCES.md`) — as a dependency or as
reference for a Godot-idiomatic clipmap renderer. **The owner parked 3D on
2026-08-31**, the same day the research it commissioned landed:
`cartalith-native/docs/3D_TERRAIN_RENDER_RESEARCH.md` explores the options,
makes a recommendation, and parks itself with three questions unanswered.
`DECISIONS.md` §4 stood until 2026-10-19 (see below).

**2026-10-18: the 3D viewport track is scoped, not built.** The owner asked
for the 3D mode on the roadmap: *"Maybe 3D should be done with vertices."*
`3D_VIEWPORT_SCOPE.md` reads that as a display mesh displaced from the
existing height tiles and morphed by the same continuous level `L(x)` as the 2D
deep zoom (EF-9). The simulation stays a raster. The scope answers the
research's three questions against today's tree (no shared wgpu/Godot device
under `gl_compatibility`; stay on `gl_compatibility`; a raised floor buys
headroom, not techniques). It defines a measured runtime capability gate and
milestones 3D-0 (a measurement go/no-go) to 3D-8. **The owner approved it on
2026-10-19** (Ruling CS item 4), recorded as `DECISIONS.md` §4a beside §4, and
3D-0 was scheduled. How far it has got is `STATUS.md`'s answer.

**The UI/UX half went further than this entry anticipated.** The entry named it
as "the moment to install a UI/UX skill (`SKILLS.md`), once the interface
outgrows four controls". What it became instead is a full DCC-style shell with
its own scope document (`DCC_SHELL_SCOPE.md`): a hold was called on the GUI on
2026-08-18 and **lifted later the same day** by the owner — *"replace the current
GUI and replace it in full … including all it's wiring and functionality"* — and
that replacement has been its own line of work since.

## Phase 4 — Asset Library

Block 3, the sprite and texture pack system. `archive/ASSET_LIBRARY_SCOPE.md` carries the
milestone definitions.

The paragraph this entry originally carried said the phase was "lower priority
unless custom art becomes a near-term goal — and probably better after Phase 3
establishes what art plugs into. Confirm before starting." **The owner's explicit
direction started it**, which satisfied the confirmation; it did not wait for
Phase 3, and the dependency this entry assumed does not exist.

**Two corrections to that paragraph, from reading the real code:** an asset is
not arbitrary art but one PNG bound to a slot in a **frozen, ordered
vocabulary**, and an asset pack is a real shipping serialization format
(PKZIP + `pack.json`/`pack.csv`), not a proposal. The renderer genuinely
draws pack sprites; the vector glyphs are the *fallback*. Also confirmed:
Phase 5's urban morphology does **not** consume asset packs, so the two are
independent.

**Asset pack tools (owner request, 2026-10-18; a proposal, not scheduled).**
These are tools for refining a pack someone already has: open it in the
library, a pack report, seam fixing for ground textures, near-duplicates,
refine verbs that write new variants, folder import adapters, and diff and
merge. The milestones are AP-1…AP-9, and the owner questions are in
`ASSET_PACK_TOOLS_PROPOSAL.md`.

The proposal also narrows the sentence above. "The renderer genuinely draws
pack sprites" holds for feature icons and trait badges only. Settlement, POI,
sea-mark and custom art is not drawn on the map. Feature icons are baked at
grid resolution, so they do not stay sharp at deep zoom.

## Phase 5 — Urban morphology

Block 4, procedural city layouts. Already a self-contained DOM-free engine in the
JS codebase, which suggests it ports cleanly into `cartalith-urban`, depending on
`cartalith-rng` alone; the civ coupling lives one layer up in block 2's `_um*`
adapter (`cartalith-civ` depends on `cartalith-urban`). `URBAN_MORPHOLOGY_SCOPE.md` carries the
milestone definitions.

**Started 2026-08-18. Two corrections to the paragraph above, from actually
reading the code — see `URBAN_MORPHOLOGY_SCOPE.md`:**

- "DOM-free" is right (zero hits for any browser API in block 4's whole range),
  but **"ports cleanly" is true of the boundary and false of the effort**: 92
  engine functions / 2,937 lines plus a 28-function / 925-line civ adapter —
  ~3,860 lines, **the largest single unported subsystem** this port found,
  bigger than the Journey Planner and the Asset Library. ~17 milestones, not one
  phase-sized push.
- **The engine has no civ dependency.** `generate(seed, opts)` takes only scalars
  and two plain rasters; no civ types anywhere. The coupling is inverted:
  `cartalith-civ/Cargo.toml` carries `cartalith-urban`, not the other way.

**A third correction, 2026-09-13: the ~17 milestones are no longer the shape of
what is left.** Every milestone has code, and 16 and 17 closed under adversarial
verification on 2026-09-03 (`9e79e52`). What remains is defects, filed in
`OUTSTANDING_WORK.md`; where they stand is `cartalith-native/docs/STATUS.md`’s.

## Phase 6 — Story and tracking layer (owner direction, 2026-10-17)

**The goal:** Cartalith should help worldbuilders, writers and dungeon masters plot
stories and keep track of their world's structure, not only generate and draw it.
The workflow it serves is Premise → Land → Peoples → Places that matter → Time →
Movement → Presentation → Run & revise. Most of the engine for this already exists
(factions, places, timeline, conflicts, the journey planner, the Markdown vault,
export); what is missing is the way the shell organises it around that workflow.

**What belongs to this phase** (the reasoning, the row-by-row audit of what is built
against what is new, and the owner questions are in `STORY_MENUS_PROPOSAL.md`;
the mock is `design/story-menus-2026-10-17/mockup.html`):

- **Menu and rail restructure (SM-1 to SM-7):** `Data` becomes `World` with Records
  and Technical bands; a new `Story` menu (timeline and political history, journeys,
  conflicts, notes for this place); `File ▸ Export ▸` with player and DM presets; a
  `Window ▸ Session mode` for use at the table; a STORY section in the left rail and
  a standalone Settlements node; story verbs on the map's context card.
- **New features the audit exposed, none of which exist yet:** a vault view of
  places without notes; a per-item "DM only" mark so a player map can be exported;
  print and VTT writers; a free-text timeline event store; list windows for saved
  journeys and for all conflicts; the Settlement Editor's Timeline and Political
  history tabs (`DESIGN_SETTLEMENT_EDITOR.md`, `design/settlement-editor-2026-09-21/`).
- **Boundary:** this is shell and data-model work over existing engine calls. It
  adds no generation behaviour, so it moves no generated golden. A change that does
  (for example a new event store that feeds the simulation) is a separate ruling.
- **Approved by the owner at the proposal's defaults** (Ruling CK, 2026-10-18),
  including Q1 (an eighth top-level menu, `Story`, against the seven
  `DCC_SHELL_SPEC.md` §2 specifies) and Q2 (on tablet, Data's rows merge into the
  existing `World` menu). How far SM-1 to SM-7 have got is `STATUS.md`'s answer; the
  routed rows are in `OUTSTANDING_WORK.md`.

## Render target (owner direction, 2026-10-17)

A second target image — a photoreal map render with a navy-to-turquoise depth ramp
and shelf, forest canopy texture, ridged and shaded mountains, thin river networks
and a ragged ice edge — recorded in `VISION.md` ("Second target") with its gap
assessment in `RENDER_TARGET_GAP_ASSESSMENT_2026-10-17.md`. **Standing requirement
with it: zoom that gains detail at every zoom level is a hard feature**, so every
render item is judged at several zoom levels, never at fit view only.

- **Zoom detail first** (Ruling CI): key the zoom-detail frequency to kilometres and
  change its octave decay, as a golden re-baseline behind the app-side divergence so
  the JS-parity goldens stay put (`LOD_DETAIL_SCOPE.md`, LOD-D5's open question).
- **A "Satellite relief" look** with a coast-distance shelf and halo term, added
  beside the existing looks; Natural Vibrant stays the default until the new look
  passes its own zoom ladder. Its land tone pass is Ruling CU item 2, judged at
  ×1/×4/×16/×64 against the target.
- **Then, in the owner's order:** mountain relief (ridges and rock; the height field
  may be the limit, so this meets the elevation-field work, EF-0 to EF-9), forest
  canopy texture, and the square mottle. The mountain-range row was parked by Ruling
  CI's addendum, **un-parked by Ruling CU** and kept on by Ruling CV
  (`archive/MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md`; the multi-sheet belt is its own
  `OUTSTANDING_WORK.md` §2.9 row). Streaks and volcano edifices are Rulings CM and CO
  (`archive/TERRAIN_STREAK_SPIKE_2026-10-18.md`, `archive/EDIFICE_AND_STREAKS_2026-10-18.md`);
  volcano colour and form is an owner note for later
  (`archive/VOLCANO_APPEARANCE_NOTE_2026-10-19.md`).
- **How far any of this has got is `STATUS.md`'s answer**, not this section's.
- **Out of scope for the render:** world shape (two continents with archipelagos) is a
  World Structure archetype question.

## Not a phase: LOD and large worlds

The tiled-LOD deep-zoom system matters as worlds grow. Godot's terrain plugins may
cover the 3D case; the 2D case may need its own answer if 20,000 km worlds — the
ones v2.05–v2.09 were fixing — turn out to matter natively too.

This section originally ended "revisit when a concrete need appears rather than
building it speculatively." **The owner triggered that revisit on 2026-08-17**,
choosing to lay the foundation without waiting for the need — data structures
only, touching nothing in the live pipeline. It therefore has scope documents of
its own and is no longer an unscheduled option:
`archive/LOD_TILING_BASE_SCOPE.md` for the standalone base, and
`archive/LOD_TILING_INTEGRATION_SCOPE.md` for threading it through the pipeline.

**A second concrete need arrived on 2026-09-12**, in two parts: owner-supplied
research (`research/lod extra info.md`) and a target image — the Aletsch
glacier read top-down, with 3D still parked (`LARGE_ITEM_RULINGS.md`, Ruling K).
What the pyramid could not do was measured first: a tile carried a shade ratio
over one grid-resolution colour texture, so a deeper level could not show more —
detail per screen pixel fell from 0.0220 to 0.0017 between zoom 1 and zoom 40.
**The order is the owner’s:** port `renderBiomeTileRGBA` so tiles carry colour,
then draw ice from fields that already exist — no glaciation model, no second
terrain dataset. `LOD_DETAIL_SCOPE.md` carries the milestones, LOD-D0 to D6 (D7
optional); it extends `archive/LOD_TILING_INTEGRATION_SCOPE.md`’s M1 and does not reopen
Z3, Z4 or the atlas. Its acceptance bar is the research’s own, turned into numbers:
one continuous zoom, three seeds, zero pops, zero holes, no seams. It sits behind
the GUI work. The research’s crate names are not this workspace’s and much of
what it proposes was already built; that is recorded in the scope document rather
than scheduled twice.

## Options kept open, not scheduled

~~Save-file **writing** (`SAVEFILE_COMPAT.md`)~~ — **no longer open.**
Authorised by the owner 2026-08-23 after five register rows (FI-01, DM-04,
JP-06, JP-08, MEA-07) had queued up behind it. The format decisions and the one
disclosed limitation (`state.erosion`) are recorded in
`crates/cartalith-godot/src/params.rs`.

**Reference Map Reconstruction Mode** — load an existing map image as an
adjustable-opacity reference and sculpt a heightmap over it, with land and river
edge detection and hand-drawn plate boundaries that only inform resource
generation. Requested by the owner 2026-09-13; researched in
`archive/REFERENCE_MAP_RECONSTRUCTION_RESEARCH.md`, and the owner’s answers to its
eleven questions are Ruling M in `LARGE_ITEM_RULINGS.md`. **Designed, not
scheduled:** no build rows exist until the work is started, and its first step is
the owner’s placement and canvas question.

Store distribution (`DECISIONS.md` §6) and a WASM target sharing
`cartalith-engine` (`DECISIONS.md` §2) are things the architecture permits
and nobody has committed to. Raise them rather than assuming they are queued.

~~**Markdown Vault integration**~~ — **no longer unscheduled. Scheduled
2026-08-24 on the owner's own instruction**, naming three entity kinds:
continents, provinces and settlements (explicitly *not* POIs, which stay an
unported concept). `archive/MARKDOWN_VAULT_SCOPE.md` is the scope document this
section demanded, and carries the milestone definitions.

The verification this section asked for was done first and changed the plan:
**continents did not exist**. `generate_continentality_field` is a per-cell
scalar, not an entity — but `build_landmass_quality`'s golden-verified
8-neighbour flood fill has always labelled land components and always threw
the labelling away, so `cartalith_civ::civ_continents` keeps it. Settlements
(`tid`) and provinces (`id`) were real as expected.

POIs and "regions" as §35 criteria 6-7 mean them are **unsatisfiable in this
port** and are recorded as such rather than faked.

**Priority and framing, owner 2026-08-18**: *"Its not a critical part."* It
does not compete with engine or parity work; the owner's 2026-08-24 go-ahead
scheduled it, it did not promote it. The target is a **generic Markdown
vault** — Obsidian is one compatible vault and the owner's own, but nothing
may require it and no Obsidian-specific behaviour belongs in the core. **An
Obsidian plugin is a wish, deferred outright.** Nothing shipped writes an
`obsidian://` link, a wikilink or a block reference. *(2026-10-31: no longer
true of the last two. Ruling BF (2026-09-27) made the vault's syntax
Obsidian's exactly, and `cartalith-vault` now writes wikilinks, keeping any
block reference, when it renames a note or links an unlinked mention
(`VAULT_EDITOR_PROPOSAL.md` §6). Nothing writes an `obsidian://` link.)*

`DCC_SHELL_SPEC.md` §9's vault block in the Data manager assumes more than
the V1 design allows (`obsidian://` links, note links in exported GeoJSON,
two-way sync — the last an explicit V1 non-goal) and **was deliberately not
touched by this work**; `archive/DCC_CONTROL_INDEX.md` records the conflict and
`archive/MARKDOWN_VAULT_INTEGRATION.md`'s header resolves it.

**Landmark generation** — owner-supplied research imported 2026-08-30
(`archive/LANDMARK_GENERATION_RESEARCH.md`) and cataloged the same day
(`LANDMARK_GENERATION_SCOPE.md`). Placed here rather than as a numbered phase
because it is not one subsystem's work: it composes terrain, hydrology,
civilisation, urban and vault data that already spans Phases 1, 2 and 5, the
same cross-cutting shape the Markdown Vault entry above has — not a new
pipeline stage with its own start/end.

The 2026-08-30 investigation found this closer to buildable than the research's
own "Cartalith already possesses or intends to possess" hedge suggested: a
golden-verified mountain-pass corridor detector (`DECISIONS.md` §7i) and a
population-weighted cost-distance influence field (`DECISIONS.md` §7b)
already existed and mapped closely onto two of the research's own suitability
terms; a TPI-equivalent computation already existed, buried inside the 2D
renderer's ambient-occlusion pass (`cartalith-godot/src/render.rs`) rather
than exposed as reusable data; and 15 mineral resources, soils and lithology
were all real. What that pass found **completely absent** was
viewshed/visibility and any general-purpose Poisson-disc sampler — the two the
research leans on hardest for landmark *significance* rather than mere
placement. `LANDMARK_GENERATION_SCOPE.md` §1 is the full inventory, §3 lays
out nine dependency-ordered milestones, and §4 poses six questions —
persistence, Markdown Vault entity status, whether the golden-parity contract
even applies here, the crate boundary, the viewshed cost budget, and the
manual-icon relationship — raised for an owner ruling.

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

No engine logic: prove `gdext` + Godot + Rust builds and runs on Windows and Android (committed in `export_presets.cfg`) with a triangle, a button and a printed line; steps in `TOOLCHAIN.md`. A WASM target was considered (`DECISIONS.md` §2) and is not scheduled. The longer text, with the corrections recorded as each phase started, is in `archive/ROADMAP_2026-11-29.md` under the same heading.

## Phase 1 — Terrain MVP

The full terrain pipeline (tectonics, height, climate, erosion, hydrology), parity-verified (`PARITY_TESTING.md`), rendered in 2D, reading HTML saves (`SAVEFILE_COMPAT.md`) and packaged as an `.exe` and an `.apk` (scope in `archive/MVP_SCOPE.md`). The definition of done includes the credits screen and a licence check over the crates (`PROVENANCE.md`). The longer text, with the corrections recorded as each phase started, is in `archive/ROADMAP_2026-11-29.md` under the same heading.

## Phase 2 — Civilisation layer

Block 2: factions, settlements, territory, roads, provinces, economy, in a new `cartalith-civ` crate depending on `cartalith-engine`'s terrain without modifying it (`archive/PHASE2_SCOPE.md`). Settlement suitability is subtly tuned scoring and needs its own golden data. The Journey Planner is large and largely self-contained: *"Consider it a sub-phase rather than bundling it"*, and that advice was taken. It and economy aggregation were split out as their own scopes (`archive/JOURNEY_PLANNER_SCOPE.md`, `archive/ECONOMY_SCOPE.md`). The longer text, with the corrections recorded as each phase started, is in `archive/ROADMAP_2026-11-29.md` under the same heading.

## Phase 3 — Rendering and 3D

Two halves. **2D fidelity** beyond the MVP (multi-octave grain, hillshade quality, NPR styles): `archive/TERRAIN_APPEARANCE_SCOPE.md`. **The 3D drape**, deferred in `DECISIONS.md` §4, scoped as `3D_VIEWPORT_SCOPE.md` (a display mesh displaced from the existing height tiles, morphed by the same continuous level `L(x)` as the 2D deep zoom, behind a measured capability gate; milestones 3D-0 to 3D-8) and approved by the owner on 2026-10-19 (Ruling CS item 4, `DECISIONS.md` §4a); the research is `cartalith-native/docs/3D_TERRAIN_RENDER_RESEARCH.md`. **The UI half** became a full DCC-style shell (`DCC_SHELL_SCOPE.md`): the hold called on the GUI on 2026-08-18 was lifted the same day (*"replace the current GUI and replace it in full ... including all it's wiring and functionality"*). Where each stands is `STATUS.md`'s answer. The longer text, with the corrections recorded as each phase started, is in `archive/ROADMAP_2026-11-29.md` under the same heading.

## Phase 4 — Asset Library

Block 3, the sprite and texture pack system (`archive/ASSET_LIBRARY_SCOPE.md`): an asset is one PNG bound to a slot in a frozen, ordered vocabulary, and a pack is a real shipping format (PKZIP + `pack.json`/`pack.csv`); the vector glyphs are the fallback. Phase 5 does not consume packs. **Asset pack tools** (owner request, 2026-10-18; a proposal): tools for refining a pack someone already has, milestones AP-1 to AP-9 in `ASSET_PACK_TOOLS_PROPOSAL.md`. Feature icons and trait badges are drawn from packs; settlement, POI, sea-mark and custom art is not yet, and feature icons are baked at grid resolution, so they do not stay sharp at deep zoom. The longer text, with the corrections recorded as each phase started, is in `archive/ROADMAP_2026-11-29.md` under the same heading.

## Phase 5 — Urban morphology

Block 4, procedural city layouts: a self-contained DOM-free engine in `cartalith-urban` depending on `cartalith-rng` alone; the civ coupling is one layer up (`cartalith-civ` depends on `cartalith-urban`). It was the largest single subsystem ported (92 engine functions, 2 937 lines, plus a 28-function civ adapter), as about 17 milestones (`URBAN_MORPHOLOGY_SCOPE.md`). Every milestone has code; what is left is defects, filed in `OUTSTANDING_WORK.md`. The longer text, with the corrections recorded as each phase started, is in `archive/ROADMAP_2026-11-29.md` under the same heading.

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
`crates/cartalith-engine/src/params.rs`.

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
renderer's ambient-occlusion pass (`cartalith-render/src/render.rs`) rather
than exposed as reusable data; and 15 mineral resources, soils and lithology
were all real. What that pass found **completely absent** was
viewshed/visibility and any general-purpose Poisson-disc sampler — the two the
research leans on hardest for landmark *significance* rather than mere
placement. `LANDMARK_GENERATION_SCOPE.md` §1 is the full inventory, §3 lays
out nine dependency-ordered milestones, and §4 poses six questions —
persistence, Markdown Vault entity status, whether the golden-parity contract
even applies here, the crate boundary, the viewshed cost budget, and the
manual-icon relationship — raised for an owner ruling.

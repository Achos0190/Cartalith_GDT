# Owner rulings

> **Lean since 2026-11-29 (Ruling IG).** This file keeps, in full, the rulings still in force: the ones a later
> change must obey (defaults, design rules, platform rules, discipline) or that still carry open work. Every other
> ruling keeps its heading and one line: **superseded** by the ruling named, or **one-shot, done** (an answer or a
> schedule whose result is built and recorded in `cartalith-native/docs/STATUS.md`). **No letter disappears**: code
> cites rulings by letter, so `grep "Ruling XX"` must land here. Every ruling's full original text, with its
> evidence, is in `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.
>
> **Nothing in this file is status.** These are decisions. Is it built? `cartalith-native/docs/STATUS.md`. Is it
> queued? `OUTSTANDING_WORK.md`. Was it decided? Here. Cite a ruling rather than re-asking the owner.
>
> Two obligations outlive the rulings of 2026-08-31 that made them: **paint-brush falloff is recorded in
> `DECISIONS.md` as a deliberate divergence from the reference**, and **colour management ships behind a default
> that leaves sRGB byte-identical, or re-baselines deliberately and says so**.

## Before the lettered rulings (2026-08-31 to 2026-09-06), condensed

Code and documents cite these by number ("ruling 14", "ruling 26"). Each keeps its number and its answer here;
the reasoning, costs and evidence are in `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

**2026-08-31, the eighteen Large rows.**
Taken 2026-08-31, by interrogation over `archive/UNWIRED_FUNCTIONS.md`'s Large section (sixteen rows with proposals, plus the two recorded without one because they needed a decision rather than a design). Recorded here so the build can cite a ruling instead of re-asking.

**2026-08-31, the eighteen Large rows: Build.**
- **CARTO ▸ Labels: the whole panel**: **All three steps, in order**
- **Label collision culling**: **Build with the labelling pass**
- **CARTO ▸ Icons: generated placement**: **Build, and add a sea-marks asset family**
- **The river entity**: **One binding plus viewport hit-testing**
- **Civilisation authoring operations**: **Re-entrant civ stages plus a civ parameter group**
- **Settlement diagnostics overlay**: **Surface the data now** (ruling stands; its stated premise was wrong — see below)
- **Landmark funnel**: **Both halves**
- **Cut · Copy · Paste · Select all**: **Selection sets → clipboard → commands**
- **`Units` (km / mi)**: **Build, and add nautical miles**
- **Rebindable keyboard shortcuts**: **Per-context table with conflict detection**
- **Saved measurements + CSV**: **Fold into the caller-owned save slots**
- **Colour management**: **Build it**
- **Paint brush falloff**: **Bind it — add a falloff term to `PaintStamp`**
- **CPU worker threads**: **Build it — a configurable pool**
- **`Report an issue`**: **Replace with a local diagnostic dump**

**2026-08-31, the eighteen Large rows: Schedule separately.**
- **The manual-icon tool**: **Milestone E of `archive/UNIFIED_TOOL_PLAN.md`**, as its own scoped pass. Arming, rendering and persistence are three distinct gaps; the persistence half depends on the caller-owned save slots being writable.
- **`Region ▸ New world from selection`**: **A scoped parity pass.** The resample is built and tested; the orchestration — allocate, clear warp fields, invalidate caches, refresh climate, empty the civ layer — is new `WorldGen` state and must not be folded into GUI work.

**2026-08-31, the eighteen Large rows: Deferred, with research first.**
- **The 3D viewport**: **Deferred — but explore options first.** Owner, verbatim: *"For 3d I'd like to first explore options, so defer for now. If you can put Sonnet or another smal agent on it to do some research on how to render the terrain as detailed as you can. Since we're in a game engine anyway…"* A research pass was dispatched the same day; its output is `cartalith-native/docs/3D_TERRAIN_RENDER_RESEARCH.md`. `DECISIONS.md` §4 stands until that is read. The two menu rows and the phone 2D/3D FAB stay drawn and disclosed; the FAB's toast becomes honest when `Preferences ▸ Graphics ▸ relief exaggeration` lands as a Small row.

**Owner ruling — 2026-09-03, the pack-import warning.**
**A golden re-baseline is authorised, and it is the first one this project has taken.** Every agent brief in this effort carries the line *"a golden re-baseline needs an owner ruling — you do not have one."* This is that ruling, and its scope is deliberately narrow.

**Owner ruling — 2026-09-03, trait sprites.**
`trait` is the one clause of that warning that is **true**: `asset_bridge.rs` round-trips `manifest.structures.traits` and `pack.rs` composites no trait sprite. Scheduled as an ordinary backlog row rather than folded into the warning fix.

**Owner rulings — 2026-09-04.**
- **1.** The pack warning: re-derive the whole list before ruling again.
- **2.** "Selection wins, the tool appends" DOES extend to the Journey planner.
- **3.** The flat export keeps `world_origin`.

**Owner rulings — 2026-09-05, the five held groups from the menu design-conformance audit.**
- **1.** Phone MORE — build the bespoke screens per `06-phone.md` §6.6.
- **2.** Left dock — restructure to the 12 mode-gated blocks
- **3.** Δ vertical — keep it live in 2D, and re-present it horizontally.
- **4.** All three structural moves — go to where the newest design puts them.
- **5.** All 37 no-design surfaces — derive from the DCC vocabulary and build them.

**2026-09-05 (evening) — the round-2 design canvas.**
- **6.** The WORLD left dock — Option B. The A/B mode switch comes back.
- **7.** The timeline's pill on-state matches the WORLD dock's.

**2026-09-06 — all nineteen open decisions answered.**
- **8.** What is a conflict attached to? → GEOMETRY WITH OPTIONAL REFERENCES.
- **9.** Journey route on regenerate? → INVALIDATE.
- **10.** Landmark persistence? → PERSIST
- **11.** Settlement density? → RAISE THE `ecological_factor` CEILING.
- **12.** Parity contract for landmarks? → EXEMPT.
- **13.** Landmark as a vault `EntityKind`? → YES
- **14.** Generated landmarks vs the manual icon tool? → ONE LAYER, TWO ORIGINS.
- **15.** 16K/32K export? → UN-SHELVE.
- **16.** Viewshed budget? → CHEAP AND COARSE, PLUS A MANUAL "recompute and refine".
- **17.** Sculpt stamp on sea-level move? → RE-READ LIVE
- **18.** Shrink `STATUS.md`? → NO. *(Superseded by Ruling IG, 2026-11-29: `STATUS.md` was rewritten lean.)*
- **19.** Diagnostics window? → NO WINDOW.
- **20.** Phone app bar `☰` / `▤`? → STALE.
- **21.** `statusMid`'s `repaint NN ms`? → `_refresh_map()` WALL TIME.
- **22.** Declared-but-unused residue? → DELETE `init_gpu_f64`, KEEP `--good` / `--accH`.
- **23.** Store distribution and signing? → NOT YET, a deliberate non-goal.
- **24.** Landmarks in the crate graph? → CONSOLIDATE INTO `cartalith-civ`.
- **25.** WASM target? → NOT YET, a deliberate non-goal.
- **26.** The 16K/32K export codec? → PNG.
- **27.** The timeline stores mutations, not snapshots.
- **28.** LOD tiles are stored in the save, optionally.
- **29.** Tiled output lives in the save path only, never in Data ▸ Export.

## 2026-09-07 — three rulings from the GUI parity work

All three were put to the owner with the measurement that raised them, and all three were answered the same day. **Two are code; the third deliberately is not.**

### Ruling A — Android file-picking goes through SAF

**The question.** Opening a project `.zip` on Android lands in the user’s real
Documents and lists **zero files** — a 3.5 MB `Werk.zip` sits there, invisible.
The two available mechanisms are exactly complementary, measured with **zero
permissions**: the in-shell `DirAccess` browser lists directories fine and
**cannot see a file another uid wrote**; SAF
(`DisplayServer.file_dialog_show`, `FEATURE_NATIVE_DIALOG_FILE = true`) browses
the whole device but its **directory** URI is unusable by `DirAccess` (err 31),
so it cannot back a storage root.

**Ruled: route file-picking to SAF.** `choose_file()` — Open project, import
asset pack, choose sprite sheet — goes through Android’s own picker.
**Folder-picking KEEPS the in-shell browser** it was just given, which is what
closed the owner’s original complaint. Two mechanisms, split by mode, each on
the side it actually works.

**What this obliges.** `OPEN_FILE` returns a `content://` document URI.
**`FileAccess` and `ZIPReader` both accept it — measured, err=0 and an exact
byte length** — but the CALLERS do not know that: `app.gd`'s
`_on_open_zip()`/`_on_import_pack()` and `asset_library_window.gd` treat the
return as a filesystem path. **Audit every caller before shipping it**, and
expect anything doing `get_base_dir()`, `path_join()` or a `dir_exists` check on
the result to need a branch.

**Explicitly NOT ruled: `MANAGE_EXTERNAL_STORAGE` is not being added.** It was
offered and declined. It would let one browser serve both modes, and it needs
`export_presets.cfg` (guarded), a manual "All files access" grant the user
currently **cannot** give because the toggle is greyed out, and a Play Store
justification. **Do not re-propose it as a shortcut.**

### Ruling B — the selected Preferences chip keeps Medium and gains the accent

**One-shot, done:** a style answer for one Preferences chip; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

### Ruling C — the invisible OFF switch track is a CANVAS defect, not a shell one

**One-shot, done:** a canvas defect, not a shell change; nothing was built. Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-07 (late) — the two tablet exceptions, so "100%" has a meaning

**Context.** The owner checked the tablet and found it still shows the PC layout. `TABLET_UI_SPEC.md` had parked adoption behind *"an owner decision that has not been made"* — a decision that had in fact been given the same day. Of the canvas’s items, §4.2 named exactly **two as not adoptable**, and those two decide what "match 100%" can mean on tablet. Both are now ruled.

### Ruling D — `Run stage NN` is DRAWN, and runs the whole pipeline

**Superseded** by Ruling FM (2026-11-16): the per-stage tablet `Run stage NN` button was never built; Rulings DT, DY and EG reshaped the shells. Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

### Ruling E — the tablet shows the ENGINE’s stage names, not the canvas’s

**One-shot, done:** the tablet stage-name answer; the tablet shell was since reshaped (Rulings DT, DY, EG); a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-07 (late) — Ruling F: asset packs keep `.zip` AND their format

**Owner: *"For assetpacks let’s keep the zip and formatting as is (identical to
the html)."*** Given immediately after the project extension became `.ctl`, and
it settles the obvious follow-on question before anyone asks it.

**Two separate things are ruled here, and the second is the one that binds:**

1. **The extension stays `.zip`.** Asset packs are a different artefact from a
   project save. `.ctl` was adopted so the project picker stops offering
   archives the reader will refuse; a pack picker has no such problem.
2. **The FORMAT stays identical to the HTML app’s.** This is the constraint,
   not the filename. **A pack written here must remain readable by the HTML
   app and vice versa**, so nothing about the entry names, the layout or the
   metadata may drift toward this port’s conventions.

**What this forbids, stated because a tidy-minded pass would otherwise do it:**
renaming pack exports to `.ctl` "for consistency"; folding pack entries into
the project archive’s naming scheme; or applying `SAVEFILE_COMPAT.md`’s rules to
a pack — **that document governs project archives and says so; a pack is not
one.**

**Already true in the tree, and that is why this ruling costs nothing.** The
`.ctl` change deliberately split the ten GDScript sites into two populations
and left five alone: asset packs (`app.gd:3338`,
`asset_library_window.gd:1282`/`:3213`/`:3226`), the atlas cache
(`menus.gd:4174`/`:4201`) and tile export (`data_manager_window.gd:3152`).
**The ruling confirms a decision rather than reversing one — which is the good
case, and worth recording precisely because nothing has to change.**

**The atlas cache and tile exports are NOT covered by this ruling.** They kept
`.zip` on the same reasoning — different artefacts — but the owner spoke only of
asset packs, and their format is this port’s own rather than the HTML app’s. Do
not extend the interoperability half to them without asking.

## 2026-09-08 — Ruling G, made and WITHDRAWN the same hour

**Superseded** by itself: withdrawn the same hour (2026-09-08), refuted by its own verifier; no successor. Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

### Ruling G — **WITHDRAWN the same hour it was made.** `action()` does NOT take `2px 12px`

**Superseded** by itself: withdrawn the same hour (2026-09-08), refuted by its own verifier; no successor. Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-12 — urban generation, fortification, and the LOD zoom target

Given through `AskUserQuestion` on 2026-09-12, after the main loop compared the owner’s two reference images against the code. **Both images are vendored** at `design/owner-references-2026-09-12/` — `urban-town-plan-walled-market-town.jpg` and `lod-zoom-target-aletsch-sentinel2.jpg` — so a lane opens the reference itself rather than a description of it. The option labels quoted below are the exact labels the owner selected.

### Ruling H — urban generation moves toward the town plan by all three routes, and a re-baseline is authorised

**One-shot, done:** the urban re-baseline toward the owner's town plan, authorised and carried out; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

### Ruling I — a citadel, and star forts that actually generate

**One-shot, done:** the citadel and star forts, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

### Ruling J — a menu to set a settlement’s city type and regenerate that settlement alone

**One-shot, done:** the per-settlement city-type menu, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

### Ruling K — the LOD zoom target is the Aletsch image, top-down; sharpness first, then ice

Selected: *"Top-down equivalent (Recommended)"* and *"Sharpness first, then ice
(Recommended)"*. **3D stays parked** (2026-08-31): the target is the image’s
relief, snow, ice and vegetation as read from above, not its oblique camera.
**The order is ruled.** First port `renderBiomeTileRGBA`, so LOD tiles carry
colour rather than a shade ratio — without it no zoom level can add detail. Then
draw ice from fields that already exist: `glacial_kernel`’s carved troughs, the
`passes.glacial_snowline` parameter, and the snow and rock material fractions.
**A glaciation model — ice extent, flow, moraine stripes — was offered and not
chosen.** The owner-supplied research `research/lod extra info.md` is the
design input for both steps.

## 2026-09-13 — Ruling L: the PC left rail, re-sorted by the owner

**The owner re-sorted every category and control on the PC left rail**, starting from the code-derived
inventory of 2026-09-12. Vendored verbatim at `design/owner-references-2026-09-12/left_rail_tree_resorted.md` — **the tree in that file is the
specification; this entry records only its standing rules and the owner’s resolved decisions.**

**Grouping rules (the owner’s, abridged):** WORLD ▸ PIPELINE holds what the seed-driven pipeline reads
or writes, in stage order; WORLD ▸ SCULPT holds everything done by hand on the map surface (height
molding and biome painting), and **the mode pill is the only gate**; CIVIL is anything about people;
CARTO is how the map is drawn, and **every visibility toggle lives in Layers**; each tab’s Tools row
lists only tools that can be armed there.

**Resolved decisions, as the owner wrote them:**
1. Droplet Erode, Carve fjords and Center landmasses stay in Hydrology — on-demand passes grouped with
   the domain they act on, not with Sculpt.
2. **Biome paint lives in WORLD ▸ Sculpt ▸ Biomes (left dock).** The right-dock copy is a duplicate, to
   retire once Sculpt ▸ Biomes is live; Biome paint (B) in the Tools row stays the way to arm it.
3. **Resources is removed** — its values are calculated, not set; stage 10 stays a read-only row in
   Pipeline status.
4. **Linked vault notes live under CIVIL, per entity** — never a standalone category; Continents’ notes
   move from WORLD ▸ World data to Territories ▸ Linked notes. **Standing rule for any future note link.**

**It supersedes one earlier instruction, in mechanism not intent.** 2026-09-07: sculpt tools appear only
when the sculpt menu is accessed, implemented as `_sculpt_body.visible = armed_tool == "sculpt"`. The
re-sort makes **SCULPT mode itself** that gate and has picking a feature arm the tool, so the
armed-tool gate goes.

**Two things a builder must know, checked by the main loop when this was recorded:**
- The tree carries the inventory’s *"(disabled: no binding)"* notes on **Erode (droplet)** and **Count
  painted lakes as water**. **Those notes are wrong** — both guards ask the live `WorldGen`, both methods
  are exported `#[func]`s, and both buttons are enabled. Carry the controls over; drop the notes.
- **Decision 1 keeps Center landmasses in Hydrology, while the tree places it in Generate ▸ Run.**
  **Owner, 2026-09-13: "Tree is leading"** — where the notes and the tree disagree, the tree wins;
  Center landmasses goes to Generate ▸ Run.

## 2026-09-13 — Ruling M: Reference Map Reconstruction Mode (owner answers to the research's eleven questions)

**One-shot, done:** answers to `archive/REFERENCE_MAP_RECONSTRUCTION_RESEARCH.md`; the mode was never scheduled and its research is archived. Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-20 — Ruling N: settlement river/coastal binding uses real geometry, not a proxy

**The finding is `ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md` EF-7.** The owner, discussing that document's design: *"a settlement should be properly rendered on a coast and along/around a river."* A targeted investigation (read-only, checked at the symbol, not assumed) confirmed this is real and precisely locatable, in both `Cartalith Gen1 v2.11.html` and this port, byte-for-byte the same design:

- **Siting** (`cartalith-civ`'s `build_settlement_suitability`'s river term, `civ_is_coastal`) decides "has river"/"has coast" from per-cell statistical proxies — flow accumulation, Strahler order sampled at the settlement's own cell, distance to the nearest ocean cell — with no reference to any real, connected waterway or coastline. A cell can score full river marks from locally-high flow that belongs to a disconnected channel.
- **Rendering** (`cartalith-urban`'s `build_site`) does pick one real traced river polyline for local layout, but its binding test is `riverPath` truthiness — true for an empty or one-point path. A **known, deliberately-reproduced** bug (`URBAN_MORPHOLOGY_SCOPE.md` milestone 5, finding 3, golden-pinned as `pathOfOne`/`pathEmpty`), carried for parity, never recognised as something to fix.
- No scope document anywhere names this as a defect to close — the existing paper trail treats the proxy design as parity to preserve.

**Owner ruling, 2026-09-20 — the large option, with one explicit constraint:**

> "From the description I'd say Large. Keep in mind that this should also always be in proximity of the best settlement locations as per the layer for it."

Siting itself changes, not just the downstream render binding: a settlement only scores as river/coastal when a real, connected waterway or coastline genuinely reaches it. **The existing suitability ranking stays the authority for where settlements go overall** (food, defensibility, resources, and the rest) — the fix changes what the river/coastal *term inside that ranking* measures, from a raw proxy value to real-geometry proximity. It is not a separate gate that bypasses or overrides the ranking.

**What this authorises, concretely** (full detail in EF-7):
- The suitability river term becomes distance-to-nearest-point-on-a-real-traced-river-polyline (`cartalith_hydrology::trace_river_polylines`'s existing whole-world output — no new field needed for this half), not a raw flow/order sample.
- The coastal term becomes the equivalent check against a real traced coastline — **blocked on EF-6** (coastline vectorisation, not yet built). The river half has no such dependency and can proceed first.
- `build_site`'s `riverPath`-truthiness bug is fixed in the same pass, same family of defect: require a minimum real length before a site draws river-bound. `pathOfOne`/`pathEmpty` are the golden fixtures this deliberately re-baselines.

**Explicit deviation, disclosed per `DECISIONS.md`'s own rule, not assumed correct.** This re-baselines `build_settlement_suitability`'s and `civ_is_coastal`'s golden tests and ripples into anything downstream of settlement placement — economy, urban layout, faction territory. That blast radius is why this got a design pass and a recorded ruling before any build, rather than being built straight from the owner's word.

**Not scheduled as a build yet.** The river half is unblocked; the coastal half waits on EF-6. Neither has a build row in `OUTSTANDING_WORK.md` as of this ruling.

*Stale, noted 2026-09-24: both halves have since been built.* The river half is `649897f` (the suitability river term reads real traced river geometry, and `build_site`'s `riverPath` truthiness fix went in with it, re-baselining `pathOfOne`/`pathEmpty`). The coastal half is `9ad4399` (`build_coast_reach`, proximity to EF-6's traced coastline, is the suitability coastal term). **`civ_is_coastal` was deliberately left as a proxy.** It is the port and sea-lane eligibility gate, not the suitability term, and `9ad4399` scoped Ruling N to suitability only, so the "re-baselines `civ_is_coastal`'s golden tests" sentence above did not happen as written. Its east-west wrap on non-wrapping maps was a separate defect. Ruling AR fixed it (`c4435ee`: the `world` argument to `civ_is_coastal`). Status lives in `cartalith-native/docs/STATUS.md`.

## 2026-09-21 — Ruling O: v2.69's tile-refinement sea-level clamp lands

**One-shot, done:** the v2.69 tile-refinement sea-level clamp landed. Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-21 — Ruling P: CA-19, the biome colour table becomes user-editable

**One-shot, done:** the user-editable biome colour table, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-21 — Ruling Q: water bodies reclassify by hydrological topology, not size

**The finding is `archive/HYDROLOGY_CLASSIFICATION_RESEARCH.md`, imported verbatim 2026-09-08, and `OUTSTANDING_WORK.md`'s own row on it.** `build_water_bodies` calls the *largest* below-sea connected component the ocean and every other one a lake — size-primary, relative rather than an absolute threshold, but size all the same, with no connectivity, basin-topology, connection-type or map-boundary state anywhere in it. Three failure modes follow directly: a world with little ocean and one huge inland basin makes the lake the ocean (largest wins); a genuinely marine body truncated by the map edge that is not the largest component becomes a lake (the research's `MAP_BOUNDED`/`UNRESOLVED` case, unrepresented here); and a Caspian-shaped case (a saline, connectivity-isolated sea) is unrepresentable in either direction, since salinity is not a stored property and `endorheic` is not a state.

**The additive first step — deriving `ocean_connected`/`map_boundary_contact`/`basin_type` beside the existing classification, changing nothing it classifies — was already built and verified 2026-09-21 (commit `c6de2a2`), byte-identical, no golden moved.** `inflow_count`/`outflow_count`/`salinity` were deliberately not attempted there; they need a river/flow network the topology function doesn't carry.

**Owner ruling, 2026-09-21: authorise the full reclassification, not just the additive metadata.** `build_water_bodies` moves to a topology-primary rule per the research. This re-baselines `build_water_bodies_largest_below_sea_component_is_ocean` and ripples into `build_biome_raster`, route costing (`RouteContext::water_bodies`), lake labelling (`lake_features`, keyed on `== 2`) and landmark placement — every downstream consumer of `WaterBodies::classification`. Each moved golden is recorded at the symbol, what changed and why, per `cartalith-porting-discipline` — not a tolerance widened.

## 2026-09-21 — Ruling R: IN-13 trade flows use per-faction currencies with exchange rates

**The finding is `OUTSTANDING_WORK.md`'s IN-13 row.** Trade flows (who trades with whom, prices, tariffs, caravans as entities) cannot be built without first deciding what "currency" means in this world — `TradeBalance` already names *what* moves, never *who* holds it or in what unit.

**Owner ruling, 2026-09-21: each faction has its own currency, with an exchange rate between any two.** Cross-faction trade needs a conversion step at the point of exchange, not a single universal unit of account. This is a design decision at the start of a large, unbuilt subsystem — no golden exists yet to move, and the build itself is not scheduled by this ruling; it only settles the question that was blocking a design.

*Status note, 2026-09-24:* this ruling is **still unbuilt**. What shipped instead was Ruling AB's single world-wide scarcity price index, with Ruling AE's tariffs (`bbc255f`). No `currency` or `exchange_rate` exists in any crate: the only matches are doc comments saying that a value is *not* a currency. Ruling AR (2026-09-24) confirms that R stands and is not superseded, and that per-faction currencies are built on top of AB's pricing.

*Stale, noted 2026-09-27: built as Ruling AU shaped it* -- a user-set name, symbol and rate per faction on the roster (`civ_roster_bridge.rs::FactionCurrency`), conversion only in `cartalith_civ::currency`, saved in `entities/factions.json` (`SAVEFILE_COMPAT.md` §9.2). Where it stands is `STATUS.md`'s to say.

## 2026-09-21 — Ruling S: v2.71 half 2, woodland as a spatial area — declined

**The finding is `OUTSTANDING_WORK.md`'s v2.71-half-2 row (`RC_ENGINE_CHANGES.md` §8.2).** This port has zero spatial representation for woodland anywhere — only an abstract `woodland_ha` hectare figure feeding trade/fuel economics. The RC spec states two behavioural rules (arable wins in a conflict; no street-crossing guard, unlike farmland) but names no siting algorithm, polygon shape or density constants, and `Cartalith_RC` was not reachable from this session's filesystem to check the real `buildFarmland` v2.71 code. The row asked the owner to choose between waiting for the real source or building a non-ported placeholder now.

**Owner ruling, 2026-09-21: disregard woodland as a spatial area, for now.** *"I'm not satisfied with it in the HTML version."* Not a resourcing deferral — the owner has looked at how the reference itself handles woodland and does not want it ported as-is, faithfully or not. Moved to `OUTSTANDING_WORK.md` §5 (declined and shelved). Reversible by a word, but a future re-proposal should design something the owner finds satisfying rather than default back to a faithful port of the reference's own woodland placement.

## 2026-09-21 — Ruling T: hydrology's world-wrap case gets its own rule, size-primary

**The finding is `OUTSTANDING_WORK.md`'s own follow-up row to Ruling Q**, flagged by the agent that built Ruling Q rather than decided silently: the topology-primary boundary-touching-is-ocean rule was applied uniformly to `world=true` (toroidal) maps, where the X edge is not a real edge at all — `archive/HYDROLOGY_CLASSIFICATION_RESEARCH.md` never addresses wrapped-world topology, so this was a judgment call, not something the research dictated. Confirmed to move real output: every golden file's `case_1_world_wrap` fixture moved under the uniform rule.

**Owner ruling, 2026-09-21: special-case `world=true`.** A wrapped map keeps the old size-primary (largest-below-sea-component-is-ocean) rule; only bounded (non-wrapped) maps use Ruling Q's boundary-touching rule. Needs a build: `build_water_bodies` branches on `world`, and `case_1_world_wrap`'s golden fixture in `golden_parity_waterbodies.rs` (and any of the twelve other re-baselined files whose fixtures are wrapped-world) reverts toward its pre-Ruling-Q values for the wrapped case specifically — re-derive, don't guess, per the standing discipline.

## 2026-09-21 — Ruling U: Refine detail moves to Preferences ▸ Tiles & LOD

**One-shot, done:** Refine detail moved to Preferences, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-21 — Ruling V: GeoJSON import creates an unknown faction rather than remapping or dropping it

**The finding is `OUTSTANDING_WORK.md`'s `archive/FUNCTIONAL_CONTRACT.md` DM-03 row.** The GeoJSON parser is built and hardened (`cartalith_io::parse_geojson`, verified against a 25-case table plus a 20 000-level nest); applying an imported document stalled on one open question: what happens when an imported feature names a faction this world does not have.

**Owner ruling, 2026-09-21: create it.** An unknown faction name in an imported document becomes a new faction in this world, preserving the import's own intent rather than remapping by fuzzy name match or silently dropping authorship into "unclaimed." Still owed alongside the apply logic itself: the Data-manager Import route in GDScript, which doesn't exist yet.

## 2026-09-21 — Ruling W: the pack-import unused-section warning names all four undrawn sections

**One-shot, done:** the pack-import warning names the four undrawn sections (built). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-21 — Ruling X: `Data ▸ Export ▸ Maps ▸ tiles` stays in the export menu

**The finding is `OUTSTANDING_WORK.md`'s own row, deliberately not ruled on by the 2026-09-07 menu audit that found it.** Ruling 29 (*"the tiled output should only live in the save menu. It has no merit in the export menu"*) scopes its own body to the LOD pyramid and the proposed Build Manager. `Data ▸ Export ▸ Maps ▸ tiles` is a different artefact — a region-marquee PNG tile grid (`PANE_PURPOSE.export_maps`), not the LOD pyramid — and the row's badge, tooltip and code all describe that different thing.

**Owner ruling, 2026-09-21: Ruling 29 does not cover this row. Leave it in the export menu.** No code change — this closes the ambiguity, not a build.

## 2026-09-21 — Ruling Y: build GPU device reuse across generations, with explicit device-loss handling

**The finding is `OUTSTANDING_WORK.md`'s own row, re-scoped by measurement 2026-09-03.** Six pipeline builds total 2.60 ms against a device handshake of several hundred milliseconds — the device, not the pipelines, is where the reuse value is. Holding a `wgpu::Device` alive between `generate_terrain` calls changes lifetime and failure semantics around Wgpu's `lost` flag, which this project has already measured losing on `forward_plus`/Vulkan.

**Owner ruling, 2026-09-21: build it, with a real recovery path for device loss** — not a feature that assumes the device never dies. The `lost` flag must be handled explicitly (re-acquire the device and retry, or fall back to CPU for that generation, rather than an unhandled panic/hang) since this project has already measured hitting it.

## 2026-09-21 — Ruling Z: shrink the phone MAP tab's half-open detent to fit its real content

**One-shot, done:** the phone MAP tab detent was shrunk to its content (built). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-23 — Ruling AA: the urban-algorithm town-plan row's radial arterials extend the radial branch, not organic `grow`

**One-shot, done:** radial arterials extend the radial branch, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-23 — Ruling AB: IN-13 trade prices are scarcity-derived from `TradeBalance`

**The finding is `OUTSTANDING_WORK.md`'s IN-13 row's remaining "prices, tariffs" piece.** No price exists anywhere in the engine today (`TradeFlow::volume` is a physical demand quantity, not monetary); the obvious candidate input is `TradeBalance`'s already-computed per-good surplus/deficit, but using it as the price basis is a design call, not a code-derivable default — the alternative was a new fixed per-good table, which the reference has none of to port (values would be invented).

**Owner ruling, 2026-09-23: derive price from `TradeBalance`'s existing surplus/deficit (scarcity-based).** No new authored data. This still leaves open how the derivation itself is shaped (the specific curve from surplus/deficit to a price number) and the three other IN-13 blockers unresolved (tariff-rate source — reuse `civ_faction_relations` or a new field; confirming a faction-aware match doesn't move the existing single-faction/no-tariff probe output; caravan entity semantics) — this ruling settles only the price-basis question.

*Status note, 2026-09-24:* the price is built (`bbc255f`, each `TradeFlow` carries `price`). The other blockers were ruled by AE (tariffs), AF and AP (caravans) and AQ (sea lanes).

## 2026-09-23 — Ruling AC: a citadel enclosure is sited on a settlement's size tier, not faction-seat status

**One-shot, done:** the citadel siting rule, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-23 — Ruling AD: courtyard-perimeter blocks are gated by outermost ring, distance from market

**One-shot, done:** the courtyard-perimeter block gate, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-23 — Ruling AE: IN-13 tariffs get their own relationship field, not `civ_faction_relations`

**The finding is IN-13 trade flows' second remaining sub-question**: whether a cross-faction tariff rate reuses `civ_faction_relations`'s existing pairwise score, or needs a dedicated field — `civ_faction_relations`'s own module doc is explicit that it deliberately is not diplomacy/treaties/vassalage, so reusing it for tariffs would repurpose a value past its stated scope.

**Owner ruling, 2026-09-23: a new relationship field**, not a reuse of `civ_faction_relations`. Not yet built — this settles the source, not the field's own shape or default values. Two of IN-13's four original sub-questions remain: confirming the faction-aware trade match doesn't move the existing single-faction/no-tariff probe output (a verification constraint, not an owner decision), and caravan semantics (settled below, Ruling AF).

*Stale, noted 2026-09-24: built.* `cartalith_civ::trade::Tariff` and `tariff_rate` shipped with AB's pricing in `bbc255f`.

## 2026-09-23 — Ruling AF: one caravan is one aggregate shipment per way

> Partly superseded: its cadence question by Rulings AP and AQ (a derived view replaces the persisted Journey entity).

**The finding is IN-13 trade flows' fourth sub-question**: what a "caravan" entity represents — one `TradeFlow` row, an aggregate per way, or a manually-initiated shipment — which decides whether caravans are a visualization of the existing stateless trade match or a real simulated, persisted thing with its own movement/consumption rules against the Timeline's year cursor.

**Owner ruling, 2026-09-23: one aggregate shipment per way** — a periodic bundle of all matched trade volume currently routed over one way, not one entity per individual flow and not a manual player action. Closest in shape to `cartalith_civ::travel_library::Journey` (route + start_year + a persisted DTO), fewer entities than a per-flow model, easier to keep in sync with `trade_flows()`'s own deliberately stateless match. Not yet built — the exact tick/refresh cadence against the trade match and the Timeline's year cursor is still an implementation detail for whoever builds it.

*Superseded in part, noted 2026-09-24.* **Ruling AP** (2026-09-23) kept "one per way" and replaced the persisted, `Journey`-shaped entity with a **derived view**: one row per loaded way, rebuilt from the live trade match, nothing saved. So the cadence question above no longer arises. The land half is built as that view (`da51a57`: `TradeNetwork::way_goods`, and `civ_trade_flows`'s `caravans` array). Ruling AQ gave sea lanes one caravan each; that half is not built.

## 2026-09-23 — Ruling AH: keep 2048×1311 as the Android resolution ceiling

**The finding is `MEMORY_OPTIMIZATION_SCOPE.md` §8's own row**: 4096px needs 2.41 GiB and 8192px needs 9.65 GiB, so 2048×1311 is the last preset that fits Android's real memory budget; the doc twice declined to change `RESOLUTION_PRESETS` unilaterally.

**Owner ruling, 2026-09-23: keep 2048×1311 as the Android ceiling.** Higher presets stay desktop-only where memory allows. Documentation-only — no code change needed.

## 2026-09-23 — Ruling AI: fix military manpower's era-fixed standing-army ratio, and make it vary by agricultural/industrial development too

**One-shot, done:** the military standing-army ratio fix, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-23 — Ruling AJ: add the save-format byte-plane shuffle; leave lossy u16 quantization alone

**The finding is `STATUS.md`'s save-compression row**: a byte-plane shuffle would make saves 27–36% smaller and write faster (lossless), but needs a `format_version` bump and ends the save format's current "bare dump, no transformation" promise (`SAVEFILE_COMPAT.md` §8). A separate, lossy option — quantizing saved rasters to `u16` — was also on the table, currently barred by this project's own parity-testing rules.

**Owner ruling, 2026-09-23: add the byte-plane shuffle. Do not add u16 quantization** (not asked for, stays barred). `SAVEFILE_COMPAT.md` §8's bare-dump promise needs correcting to record the shuffle as a deliberate, disclosed departure, the same way every other save-format decision in that document is recorded.

**Built same day, commit `027248c`.** `PROJECT_FORMAT_VERSION` 1→2; fail-loud by entry name (`rasters/heightmap.shuffled.f32`), not version number, so a pre-change reader refuses the archive under §6.4 rather than misreading shuffled bytes. Real backward-compat proof: a genuine v1 archive generated with the unmodified pre-ruling writer reads bit-identically and re-saves cleanly to v2. Measured 25.2–36.3% smaller across three grid sizes, writes faster too. `SAVEFILE_COMPAT.md` §8/§18 corrected in place.

## 2026-09-23 — Ruling AG: unify label glyph layout on `map_overlay.gd`'s own (more recent) font-size model

**The finding is the `label_glyph_layout` row** (`archive/UNWIRED_FUNCTIONS.md`): two competing label-layout implementations exist — the engine's `label_glyph_layout`/`arc_label_layout` (Rust, `cartalith-civ/src/labels.rs`, introduced `29d0f50`/`611c5fa`, 2026-08-18) and `map_overlay.gd`'s own GDScript re-implementation with a different font-size model (introduced `fd9de7c`, 2026-09-01, **two weeks later**). `label_box_at`/`label_handles` already size off the engine's (older) font model, while the drawn glyphs size off the GDScript file's own (newer) model — a real mismatch between hit-testing/box placement and what's actually drawn.

**Owner ruling, 2026-09-23: unify the models under the most recent one.** Checked at the symbol before recording this: `map_overlay.gd`'s own font-size model is the more recent of the two (2026-09-01 vs. 2026-08-18), so unification means bringing `label_box_at`/`label_handles` onto `map_overlay.gd`'s own model — not switching label drawing to call the engine's `label_glyph_layout` as originally proposed (that would have reverted to the OLDER model). Whether the engine's `label_glyph_layout`/`arc_label_layout` should also be updated to match (so the two stay unified going forward rather than just patched once) is an implementation call for whoever builds this, not decided here. Not yet built.

## 2026-09-23 — Ruling AK: the general tool row (Inspect/Measure/Region-select/domain tools) moves to a new always-visible top bar, overriding the current design canvas

**One-shot, done:** the general tool row move; the shell was since reshaped (Rulings DY, DZ); a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-23 — Ruling AL: a generated landmark draws its own per-kind glyph inside its class ring, and can be clicked to inspect

**One-shot, done:** per-kind landmark glyphs and inspection, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-23 — Ruling AM: a settlement's authored history events are a `chronos` block in its own vault note, in the Chronos Timeline plugin's exact syntax

**The question.** `archive/STORY_PLANNING_SCOPE.md` SP-3 wants authored events interleaved by date with a settlement's simulated history, and §3 already ruled they live in the Vault rather than in a new store. But `cartalith-vault::block` holds one opaque free-text body per entity with no dated-entry schema, so *some* markup for "a dated entry" had to be chosen before a typed accessor could exist (the SP-3 scoping pass, `OUTSTANDING_WORK.md` §2.3).

**Owner ruling, 2026-09-23:** authored events go in the settlement's existing vault note as a fenced ` ```chronos ` code block, following the **Chronos Timeline** Obsidian plugin's syntax **exactly** — `- [Date~Date] #Color {Group Name} Event Name | Description`, with `@` periods, `*` points and `=` markers, dates `YYYY[-MM-DD[Thh:mm:ss]]`, negative years valid. **The reason is interoperability, and it is deliberate:** the same note opened in real Obsidian with that plugin installed draws a working interactive timeline with no Cartalith involvement. A private variant of the syntax would forfeit that for nothing, so none is accepted or invented.

**Two consequences, both built into the reader (`cartalith_vault::chronos`):**

- **Where in the note: anywhere, not inside the machine block.** §3's original wording ("inside the machine block") is superseded: the `CARTALITH:BEGIN/END` block is Cartalith-owned and replaced wholesale on every block write (`block::upsert`), so an author's event list inside it would be overwritten by the next export. The block is user content and lives outside it, like any other prose. `archive/STORY_PLANNING_SCOPE.md` §3 corrected to match.
- **Year precision only.** This port's clock is the Timeline's signed `i64` year and `archive/STORY_PLANNING_SCOPE.md` §5 forbids a finer parallel clock, so `[1879-03-14]` is read as 1879; month/day/time are validated loosely and dropped. The note keeps them, so Obsidian still sees them. *Superseded 2026-09-23 by Ruling AO's addendum:* month and day are now kept (`chronos::Event`'s `start_md`/`end_md: Option<MonthDay>`, a fixed 365-day calendar, `MONTH_DAYS`); only time of day is still dropped.

**Read-only, and nothing fails.** Cartalith reads the block and never writes one; the author edits the note in Obsidian or in the Vault window's existing editor. A line that is not valid Chronos is reported (count plus the line text) and skipped, never fatal — one typo must not blank a settlement's history. `> ORDERBY`/`> DEFAULTVIEW` flags and `#` comments are view directives, not events, and are passed over silently.

**Addendum, 2026-09-23 — the write path (owner: *"even when using input fields it should add the syntax accordingly"*).** The "Read-only" paragraph above is superseded for *adding* events; existing lines are still edited in the note itself. The Settlement Editor's Political history tab now has an **Add event** form (year, optional end year, name, optional description, colour and group) that composes the Chronos line and writes it into the note, so the author never types the syntax:

- `cartalith_vault::chronos::to_line` is `parse_line`'s inverse, refusing any value that would not read back identically (`every_optional_combination_round_trips_through_the_real_parser`, all 16 optional-part combinations, plus the owner's cheatsheet lines as literal text). `chronos::append_line` puts the line at the end of the note's last `chronos` block, or appends a new block at the end of the note — **never** into a block inside the machine block. Appended, not sorted: Chronos does not assume source order (`> ORDERBY`) and the reader sorts by year itself.
- `VaultSession::add_chronos_event` writes the free-text body under the same `expect_hash` / `Error::SourceChanged` guard as `write_file` — **not** `write_block` — and re-syncs any link that was in step with the note, so the author's own add does not show as Stale.
- `#[func] vault_add_chronos_event(rel, expect_hash, event)` returns `{ok, error, hash, conflict}`; `place_editor_window.gd::_build_add_event_form` / `_submit_event` draw the form and tell the author when the note changed elsewhere (nothing written; the list is re-read so the retry is against what they now see).
- Only the plain `-` event kind is authored from the UI (SP-3's need). The serializer writes all four kinds because the grammar is shared; the UI does not offer periods, points or markers.
- Evidence: the unit tests in `chronos::tests` and `tests::an_authored_event_is_written_as_chronos_and_a_concurrent_edit_refuses_it`; windowed probe `_pechronos_add_probe.gd`, which types into the real fields and presses the real button.

## 2026-09-23 — Ruling AN: build toward HDR/wide-gamut output — the three finishing stages become one pass with one quantisation

**One-shot, done:** the HDR/wide-gamut direction for the finishing stages, built as the editing tools' colour work; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-23 — Ruling AO: SP-2/SP-4's three open questions, ruled

`archive/STORY_PLANNING_SCOPE.md` §6 named three unresolved questions gating SP-2 and SP-4. The owner ruled all three directly, in response to being asked exactly what was still needed:

**Grain (SP-2): a real calendar date, not a fraction of a year — and it reuses Chronos's own date, not a second system.** The reference has no defined calendar object, but it consistently treats a year as 365 days with no month structure — `restCadence`/layover fields cap at 365, the food-demand formula multiplies by `*365*2` (`Cartalith Gen1 v2.11.html:6622`), and the Journey Planner already computes trip length in real days (`jpFmtDays`, `totalDays`) walking a season cycle by day-offset (`jpSeasonAt(startSeason, dayOffset)`, `:19313`). **Corrected same day**: Ruling AM already committed this port to writing dates in the Chronos plugin's own `YYYY-MM-DDThh:mm:ss` syntax for authored events, and Chronos's format carries a real year/month/day (`chronos::Event.start`/`.end` are years only today — §5's "no finer clock" rule for THAT feature — but the on-disk syntax and `chronos::parse`'s own grammar already accept month and day; only the reader currently discards them). SP-2 needs day-level positioning, so it should use that same year/month/day rather than inventing a parallel `(year, day_of_year)` representation the rest of the app doesn't share. **The calendar itself still needs a real, disclosed choice**: the reference's own 365-day-year assumption argues for a plain 12-month calendar with no leap years (month lengths summing to 365 — the simplest scheme that stays compatible with Chronos's `MM`/`DD` ranges and this port's existing day-count math), but no specific month-length table exists anywhere in this project yet. Whoever builds SP-2 picks one, states it plainly, and should extend `chronos::Event`/`chronos::parse`'s month/day handling (currently dropped) rather than duplicate date math elsewhere.

**Regenerate semantics (SP-2): re-snap onto the new terrain.** A journey's route polyline is recomputed against the regenerated world rather than kept as-is with a staleness mark or invalidated outright. This is real, disclosed scope beyond the minimum: a re-snap needs to handle a stop point that no longer exists (a settlement that moved or was removed) and a route that is no longer geometrically valid — whoever builds this should name the edge-case behaviour explicitly rather than assume the happy path.

**Attachment model (SP-4): a conflict can reference a settlement or province.** Not free-geometry-only — a drawn conflict (front, siege, battle marker) can optionally link to a real settlement/province, so moving the place moves the conflict and "what conflicts happened here" becomes a real query. This is what unblocks Landmark M9's cultural-interpretation work downstream. Real added scope over the free-geometry-only option: the attachment needs a real reference (by `tid` or similar stable id, not by name or position), and behaviour on the referenced entity's deletion/regenerate needs deciding by whoever builds it.

Not yet built. See `OUTSTANDING_WORK.md`'s SP-2/SP-4 rows for status.

*Stale, noted 2026-09-24:* the two addenda below record SP-2 and SP-4 as built. Status is in `cartalith-native/docs/STATUS.md`, not here.

**Addendum, 2026-09-23 — SP-2 built; the three points this ruling left to the builder, as decided.** Implementing this ruling's own open points, not a new owner decision.

- **The calendar: `cartalith_vault::chronos::MONTH_DAYS` = `[31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]`**, `DAYS_PER_YEAR` = 365. The Gregorian lengths with February fixed at 28 — no leap year, ever. It was chosen over an invented scheme because it keeps Chronos's own `MM`/`DD` meaning what an Obsidian user expects for 365 of 366 days. The owner's EBSS vault was checked first: it writes bare years and one `YYYY-MM` (`[4349-09]`, `Timeline Summary.md`) and names no months or month lengths, so there was no in-world calendar to match. The only date Chronos can write that this calendar cannot hold is `-02-29`. It reads as its bare year, the way every month/day read before this change. It is not refused.
- **Where the date lives.** `chronos::Event` gains `start_md`/`end_md: Option<MonthDay>`. They are absent unless the source wrote a month this calendar has. With both absent, `to_line` writes byte-for-byte what it wrote before; the 16-combination round-trip test is unchanged and still passes. The calendar maths is `MonthDay::{new, day_of_year, from_day_of_year}`, `day_number` and `date_of_day_number`, all beside the parser, so there is one date representation. The cursor's day is `WorldGen::civ_day` (0..364), beside `CivData::year` and not a second clock: `civ_goto_year` still moves only the year, and only journeys read the day. A saved journey departs on **1 January of `Journey::start_year`**, because SP-1's persisted entity carries a year and nothing finer. A full departure date is a format change left for later.
- **Rest days are spread evenly** over the journey (`journey_progress::JourneyTimeline::at`), not taken as a whole stop every Nth day. Arrival is derived as departure + `ceil(total_days)`, where `total_days` is `jp_plan`'s own figure (travel + rest + layovers).
- **Re-snap policy** (`journey_progress::resnap_journey`, `story_bridge.rs`). The route snapshot keeps only its two endpoints as stops; `_jpRerouteForMode` re-paths the same two. Each endpoint is bound to the nearest old settlement within the planner's own stop radius (`jp_stop_radius_cells`), matched by **`tid` and name together**, because a fresh generate re-issues `tid`s from 1.
  - **(a) The stop no longer exists** (no new settlement has that `tid` and name): **the journey is dropped** and reported by name in `journey_resnap_report()` and the log. A route to a place that no longer exists would still look planned.
  - **(b) The route is no longer valid** (an unreachable leg under the journey's mode): **kept and flagged**, with the straight-line fallback and `unreachable_legs`. This matches how `route_commit` treats a freshly drawn route. The planner then judges it; usually that is a blocked stage, which draws no marker.
  - An endpoint that was not a settlement keeps its cell, scaled by any grid-size change.

### Addendum, 2026-09-23 — SP-4's open points, decided by the builder

The ruling left the attachment's deletion/regenerate behaviour to whoever built SP-4. These are the calls made (`cartalith_civ::conflict`, `cartalith-godot/src/conflict_bridge.rs`), each stated so it can be overruled:

- **A province is referenced by its seed settlement's `tid`, not by `Province::id`.** `civ_generate_provinces` numbers provinces positionally (faction order, then settlement order) on every run, so an id survives a recompute only by coincidence; the seed's `tid` survives it by construction. A province whose seed stops being a seed stops resolving. (`ConflictAnchor::Province(u64)`.) Provinces are a live entity — `get_provinces()`, `civ.province_list`, the vault's province links — so both halves of the ruling's "settlement or province" are built.
- **Moving the place moves the conflict by translation.** The shape is stored as drawn plus the anchor's position when attached (`Conflict::anchor_at`); it is drawn translated by however far the anchor has since moved. Attaching and detaching never move the drawing. No settlement-move operation exists in this port today, so this is exercised by unit test only.
- **The referenced place is deleted** (`civ_delete_settlement`, or a province seed lost to a recompute): **the anchor is kept, not cleared**; the shape draws where it was attached, at half alpha, and the right dock says "missing". If the `tid` resolves again, it re-attaches. Clearing it would lose the author's link silently; re-binding it would be worse.
- **Auto-populate / Clear places** (`civ_populate`, `civ_clear_places`) reissue every `tid` on the same grid: conflicts are **kept, every anchor detached first** (shape baked where drawn), because a kept `tid` would re-bind to an unrelated new town.
- **A new world** (generate, import, recentre) **or opening a project** empties the store, as it empties knowledge links and landmarks — `tid`s restart and the grid may differ. This is deliberately *not* SP-2's re-snap: a conflict has no route to re-solve, and there is no stable cross-world identity to re-snap onto.
- **Outcome is free text**, not an enum: a closed outcome vocabulary is the first step of the resolution model `archive/STORY_PLANNING_SCOPE.md` §5 rules out.
- **Years are plain `i64`**, the Timeline cursor's unit: SP-4's only question of time is "active in the cursor's year", which needs no day grain.
- **Persistence: `entities/conflicts.json`, engine-owned** (`SAVEFILE_COMPAT.md` §9.7), the landmarks slot's arrangement — the store is engine state GDScript has no view of.
- **The manpower read is the world as it stands, not the conflict's year.** `conflict_sides_manpower` returns exactly CIVIL ▸ Military's figures (`manpower_by_faction`). A year-scoped read would need the manpower pass rebuilt over a `TimelineSnapshot` (settlement populations and ways per year); not done, and said so in the dock.

## 2026-09-23 — Ruling AP: fourteen open items ruled in one sitting, from the owner-decision backlog compiled the same day

The backlog compiled earlier the same day (`OUTSTANDING_WORK.md`'s cross-referenced decision clusters) was put to the owner as fourteen `AskUserQuestion` prompts, each with a recommended option. Recorded here rather than left scattered across rows, so a later reader finds the ruling in one place per this file's own convention.

**Which source-engine line this port follows: the DCC line, not the v2.22 mainline.** The reference forked at v2.22; every engine change from v2.25 on exists only on that branch, and `RC_ENGINE_CHANGES.md` already catalogues v2.11→v2.73 against it. This authorizes re-freezing the reference snapshot against the DCC line and resuming porting from that document's own change list — `OUTSTANDING_WORK.md` §2.8's re-freeze row is no longer blocked on "which line," only on the mechanical work of choosing an exact target version and re-generating the frozen snapshot + function index.

**Landmark state persists across save/reload.** Reverses the assumption every landmark row to date has shipped under ("regenerate on load, no save-tree slot"). Real work: a save-format addition (an `entities/landmarks.json`-shaped slot, following the conflicts/journeys precedent), plus deciding what "state" actually means per landmark (a name the player gave it, at minimum — `research §25`'s discovered/named/monumentalized states are the fuller shape, not yet scoped in detail).

**Province-level territory assignment: not now.** The lasso stays faction-only; no work authorized here.

**The 16K/32K single-image export: resume it.** Un-shelves `EXPORT_SCOPE.md`'s batches B–D. Still gated on the two sub-questions the backlog named (five scope questions — content types, label/road/river detail, settlement filters, UI-freeze tolerance; and the codec/size tradeoff, where nothing makes a 32K file small and the one compressed option is blocked by licensing) — **not answered by this ruling**, raise them as their own batch when this is picked up rather than guessing.

**Multi-ridge mountain ranges ("the Himalaya problem"): scheduled.** The spec contradiction blocking it (`RC_ENGINE_CHANGES.md` §6b.2 vs §9) was resolved 2026-09-21; this ruling is the scheduling authorization that row's own text said it still needed. Large (multi-sheet orogenic belt geometry) — a multi-batch feature, not a single dispatch.

**Snow gets an aspect (slope-direction) term.** Reverses LOD-D4's declined golden re-baseline. A real, visible change to the main map's `materialWeights` snow term, not just LOD tiles — every existing snowy mountain's rendered look changes. Scheduled, not yet built.

*Stale, noted 2026-09-24:* built in `19c38d9`, and verified partial. It shipped as `TerrainAppearance::snow_aspect_c` (2.0 °C shipped; 0.0 under `js_reference()`) and `snow_aspect_shift`. The Rust render hashes were re-baselined, and the JS-parity goldens did not move. LOD-D4's bar 1b is still not met. Status is in `STATUS.md`.

**Asset library images: embedded in the save file.** Real save-format work — the library currently persists item definitions with no image payload at all.

**Crater model constants: kept as they are.** No work authorized — this closes the question rather than opening a task. The port's independently-derived constants stay; re-deriving to match the reference exactly was declined.

**IN-13 caravans: the derived view.** One row per way with active trade load, nothing persisted, rebuilt from the live trade match every time — not a saved entity with its own refresh rule. **Not yet resolved by this ruling**: whether a sea trade route counts as a "way" for this purpose or needs its own entity — Ruling AF's own text flagged this as "one more question, not yet asked"; it is asked now and **still open**, raise it before building the sea-lane case. *(Answered 2026-09-24 by Ruling AQ: one caravan per sea lane. The land half was built as this derived view in `da51a57`.)*

**"Fixed size" map labels: fix them to actually stay fixed.** Confirms the already-flagged bug is a real defect, not intended behavior.

**Landmarks become vault-linkable.** A new `cartalith_vault::EntityKind` variant, consistent with settlements and provinces. Identity is expected to be as weak as those two (derived, not stable across a regenerate) — that weakness is accepted, not a blocker.

**The parity contract (`DECISIONS.md` §7a/§7d) does not apply to landmarks.** All landmark work is confirmed divergence-by-addition, tested for internal correctness and determinism rather than against a reference that never existed for this subsystem. Closes the question this file's landmark rulings (AL, and M9's own row) had been implicitly assuming but never formally settled.

**The landmark viewshed budget: the conservative default already shipped stays.** No work authorized — M7's existing default is ratified as-is rather than replaced.

**Landmark code stays in `cartalith-civ`.** No crate split authorized.

*Correction, 2026-09-23, same evening — five of the landmark items above re-asked questions already ruled.* Persistence (ruling 10), vault-linkability (ruling 13), the parity contract (ruling 12), the viewshed budget (ruling 16) and crate placement (ruling 24, since superseded by the owner's ratify-the-split ruling) were all settled on 2026-09-06; today's answers match them, so nothing conflicts. Two things this ruling called new work **already exist**: the `entities/landmarks.json` save slot (`project_bridge.rs`'s `SLOT_LANDMARKS`, holding settings and the last run's placements) and `cartalith_vault::EntityKind::Landmark` (`45630cc`). What genuinely remains is per-landmark authored state (a player-given name first) and a shell entry point for linking a landmark to a note. Cause: the backlog these questions came from was compiled from `LANDMARK_GENERATION_SCOPE.md` §4, which still listed them as open (fixed in `d1b331c`); `MISTAKES.md` now carries the rule — search this file before putting a question to the owner.

**Not asked, disclosed here as builder's calls instead** (genuinely low-stakes, no other work depends on the answer): the ice/snow memory-budget doc ambiguity (`≤10 MiB` — read as the binary/1024²-based convention, the stricter reading) and map-thumbnail hillshade (left flat, as already decided — nobody has asked for it since). GPU memory pooling's VRAM-retention question stays open with its own filed reopen trigger (`OUTSTANDING_WORK.md` §2.6); not urgent enough to ask about today.

## 2026-09-24 — Ruling AQ: four open items ruled, from questions raised by the day's investigations

**One-shot, done:** four investigation answers (sea level live, and others), built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-24 — Ruling AR: four items the civilisation alignment audit raised

**One-shot, done:** four civilisation-audit answers (saving the missing rasters, and others), built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-24 — Ruling AS: four items the engine alignment audit and the sculpt cleanup raised

**One-shot, done:** four engine-audit answers (the World Structure orogeny port, and others), built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-24 — Ruling AT: Go to year, the viewshed refine, and splat under a sculpt

**One-shot, done:** Go to year, the viewshed refine and splat under a sculpt, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-24 — Ruling AU: tile shading, glaciation, currencies, legacy archives

**One-shot, done:** tile shading, glaciation, currencies and legacy archives, answered and built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-24 — Ruling AV: Peak viewshed, the Android vault picker, Military wording, deep-zoom info views

**One-shot, done:** peak viewshed, the Android vault picker and deep-zoom info views, built (its Military wording superseded by Ruling AW); a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-24 — Ruling AW: war campaigns over time are not declined

**Supersedes Ruling AV's Military wording and `MILITARY_MANPOWER_SCOPE.md` §4's
decline of campaigns, change over time, and per-settlement garrisons.** The
owner, in their own words: war campaigns over time "should not be declined".
Asked what to build, the owner answered: **"Territory over time and siege lines
drawn in their own Conflict layer under Carto."** Asked about garrisons: **yes,
derived.**

- **Territory over time.** A war's effect is shown as territory changing across
  the Timeline's year cursor: the claims a conflict moves between recorded
  years, read through the existing timeline snapshots (Ruling AT's base model).
- **Siege lines in their own Conflict layer under CARTO.** A new map layer,
  listed with the other CARTO layers, draws conflicts: siege lines around a
  besieged settlement and the fronts between the sides, following the year
  cursor. It is its own layer, not part of the SP-4 conflict overlay in CIVIL.
- **Per-settlement garrisons, derived.** Each faction's standing army is split
  across its settlements by a stated rule (walls, capital, border exposure),
  shown per settlement and usable as a conflict's starting forces.

What the owner did not ask for is not implied: no unit-by-unit movement and no
combat rule that resolves battles on its own. Settle any such step with the
owner before building it.

## 2026-09-26 — Ruling AX: the map-context forks (`MAP_CONTEXT_SCOPE.md` §10)

Asked through the session's question tool the day the owner scheduled the map
context work; the owner picked the recommended answer to each.

**F1 — phone long-press: drop the sample pin *and* open the verbs, at 480 ms.**
This settles the collision between `06-phone.md` §7 (pin, 480 ms) and the
shipped `map_overlay.gd` (`_TOUCH_HOLD_MS := 500`, menu). CM-5 is unblocked.

**F2 — build the phone's thumb fan, after CM-5.** CM-6 is unblocked, ordered
after CM-5.

**F3 — the ring's cardinals are global: Inspect / Measure / Undo / Region**,
with each domain's four tool families on the diagonals (§5.1).

**F4 — a settlement right-clicked in CARTO shows one "…in CIVIL ›" row**, not
CIVIL's verbs inline.

F5 (ring customisation and the tablet edge sliders) was not asked; the scope's
recommendation, *later*, stands until the owner says otherwise.

## 2026-09-28 — Ruling AY: migrate old conflict anchors on load

**One-shot, done:** old conflict anchors migrate on load, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-28 — Ruling AZ: the owner-blocked rows, answered in one sitting

Asked through the session's question tool, in four rounds, to clear every row
the backlog tiering had marked as waiting on the owner.

**Garrisons.** The border-exposure weight becomes a **user setting**, not a fixed
value (the owner's own answer, replacing the scale of 1). A faction with no
settlement marked Capital gets **no capital weight anywhere** — the rule matches
what the dock shows.

**Exit buttons.** Apply the proposed rule everywhere: **Close** for windows that
only show or apply changes live; **OK / Cancel** only where changes are held
until confirmed.

**LOD tile sawtooth.** Not accepted as within tolerance: **keep fixing** the last
configuration (1.67 against the bar).

**Invisible label fix.** The owner had not (or cannot confirm they had) run
CARTO ▸ Generate labels, so the fix was likely working as designed: close the
defect, and make the need to generate labels clearer on screen.

**Mouse clipped after setting a siege status.** Close as not reproducible; the
owner will re-report with exact steps if it recurs.

**Screens with no design** (phone error and storage-full states, the Data
manager in the Environment prototype, phone sheets covering the tab bar, a
touch hint for map drag, two export panes too wide for a phone): **derive them
from the DCC canvases' own vocabulary**, per the standing rule, build them, and
show the owner screenshots to approve.

**Village map style.** Softer: **more colour bands**, matching the other presets.

**Performance and platform.** Build now: **phone memory reduction** (the 878 MB
peak for a default world, R1), **a smaller Android APK** (strip the remaining
debug symbols), and **a GPU memory pool** kept between generations. Performance
telemetry stays parked.

**16K/32K export (E4 and the codec).**
- Overlays in v1: **settlements, labels, roads and ways, icons and borders**.
- Settlements: **the user picks a minimum tier** (default towns).
- Rivers: **the vector line**, not the baked ink.
- Town plans: **drawn above a size** readable at the export's resolution.
- **No UI freezing** — the per-band 1-2 s freeze is not acceptable for v1;
  render off the main thread with progress.
- Codec: **offer JPEG alongside PNG** (amends ruling 26, which set PNG only);
  the dialog still shows the expected size.

**Research tracks to start:** the **3D viewport** (its three commissioned
questions), **importance-driven refinement (EF-9)**, and **GPU stream-power
erosion** (needs a scope first).

**The v2.73 footpath class:** the owner will supply the v2.73 (or newer DCC)
source file; the re-freeze and port wait on that file arriving. *Same day, the owner added: "Version 2.71 seems to be latest, 2.73 doesn't seem to exist." So the v2.73 footpath row, and the v2.72/v2.73 entries in `RC_ENGINE_CHANGES.md`, are unverified until the source folder is checked.*
**Resolved by Ruling BQ, 2026-09-28, later the same day: confirmed — v2.72 and
v2.73 do not exist, v2.71 is the latest. The footpath row is closed as having
no source, not left waiting on a file that will not arrive.**

## 2026-09-28 — Ruling BA: CM-7's two engine rows

**One-shot, done:** CM-7's two engine rows, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-29 — Ruling BB: labels do not regenerate automatically after a sculpt

Asked through the session's question tool after `09858bd` added the CARTO ▸
Labels cue. The owner chose **"No, keep the cue"**: after a sculpt commit the
generated labels stay where they were until the user presses Generate labels,
and the Labels panel's "The terrain has changed since labels were last
generated" cue is the signal. `engine_bridge.gd`'s note that the re-run is "a UI
decision, not a binding decision" is now answered.

## 2026-09-29 — Ruling BC: the tool ring matches the mockup's style and shape, in the theme's colours

**One-shot, done:** the tool ring styled to the mockup in the theme's colours, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-29 — Ruling BD: the river carve is fixed at its source, and the valley is shaded along the smooth line

**One-shot, done:** RV-1: the river carve fixed at its source and re-baselined; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-27 — Ruling BE: one vault window, with a real Markdown editor

**One-shot, done:** one vault window with a real Markdown editor, built (the editor's open work is `VAULT_EDITOR_PROPOSAL.md`'s); a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-27 — Ruling BF: vault templates and Markdown follow Obsidian exactly

Owner: *"I do have a templates folder in my obsidian vault. Maybe we should
implement the same structure as obsidian to use templates. (same for how
bold/links/etc work in markdown. I'd like to keep that syntax aligned. Same as
for example with the chronos timeline plugging and formatting we did before."*

This is the same rule as Ruling AM (Chronos): **Obsidian's own syntax and
structure, exactly, with no Cartalith variant.** A note written or created in
Cartalith must read identically in Obsidian, and the reverse.

**Templates** (Obsidian core Templates plugin):
- **The template folder** is read from `.obsidian/templates.json` (`folder`),
  then from the Templater plugin's `templates_folder` if that plugin is
  present. `template::discover`'s "the path contains *template*" rule is
  kept only as the fallback when neither setting exists.
- **Placeholders:** `{{title}}`, `{{date}}`, `{{time}}`, `{{date:FORMAT}}` and
  `{{time:FORMAT}}` are filled.
  - Formats use Moment.js tokens; the defaults come from `templates.json`'s
    `dateFormat`/`timeFormat`, else Obsidian's own defaults (`YYYY-MM-DD`,
    `HH:mm`).
  - `{{date}}` means **today's real date**, as in Obsidian.
  - The existing `{{…_Name}}` tokens (`template::fill_title`) keep working.
  - This reverses `fill_title`'s deliberate "leave `{{title}}` and `{{date}}`
    alone" — Obsidian fills them.
- **Templater's `<% … %>`** is JavaScript only Templater can run. It is left
  verbatim, never executed or imitated.
- **The editor** gains **Insert template** at the caret, as Obsidian's command
  does.

**Markdown** — the editor's toolbar and Preview match Obsidian's syntax:
- `**bold**`, `*italic*`, `~~strike~~`, `==highlight==`;
- `[[note]]`, `[[note|alias]]`, `[[note#heading]]`, `![[embed]]`;
- `#tag`, `- [ ]` tasks, `> [!note]` callouts, headings, lists, quotes, code.

Underline stays `<u>…</u>`, since Obsidian has no native underline. Ctrl+E
toggles Write/Preview, as Obsidian's reading-view shortcut does.

## 2026-09-27 — Ruling BG: landslip and pinnacle landforms

Asked by the owner with a photograph of the Trotternish ridge and the Old Man of
Storr (Isle of Skye), and whether the generator could make it. It can already
make the glacial lochs, the moorland and the stepped basalt escarpments. It
cannot make the landslip (rotational slump blocks tilted back beneath a
ragged scarp) or the pinnacles, which are far below one cell. The owner:
*"I want the landslip and pinnacle forms."*

**Landslips** are a generation process. They act on steep escarpments where
a strong caprock lies over a weak substrate. Each one:
- cuts a ragged arcuate scarp back into the plateau edge;
- rotates and back-tilts the detached blocks downslope;
- leaves hummocky ground whose hollows fill with small lochans.

There is also a sculpt stamp to place a landslip by hand. The process moves
generated output, so it re-baselines with every old → new golden value
disclosed.

**Pinnacles** exist at two scales:
- as placed, named landmarks with their own marker, on slipped blocks and
  sea cliffs;
- as spires that appear in the LOD tile detail at deep zoom (ties to EF-9).

Sea stacks use the same rule on coastal cliffs.

It is scoped first: rock-strength source, slump model with its literature,
a measurement proving it fires only where geology supports it, and the
milestones.

## 2026-09-27 — Ruling BH: geology first; every landform process reads it

Owner: *"I believe it's important for landforms and terrain to be informed by
the geology layer and age layers and lithology layer. Can we order the
generator in such a way all this informs the geological features and how strong
they are carved and created by the simulator."*

Where the code stood when this was ruled (checked 2026-09-27):
- `build_age_field` derives rock age from the plates.
- `compute_resistance` sets resistance to 0.6 × crust type + 0.4 × age.
- Resistance drives **only** `stream_power_kernel` (with
  `recompute_resistance_after_erosion`).
- Lithology is a derived label that informs no shaping process, except the
  optional `dynamic_lithology`, which is off by default.
- Thermal, glacial, coastal, the river carve and volcanism do not read
  rock.

The ruling:
1. **Lithology is a real model computed before any erosion.** Each cell gets a
   rock type from its plate setting, age, volcanism and deposition. Each type
   carries properties: strength, erodibility, jointing and layering,
   solubility and permeability.
2. **Layering is explicit.** Caprock over a weak substrate is recorded as such.
3. **Every shaping process reads it:**
   - stream-power incision (already partly);
   - the thermal talus angle;
   - glacial erodibility;
   - coastal cliff retreat;
   - karst in soluble rock;
   - landslip susceptibility;
   - where pinnacles and stacks survive.
   Resistant rock stands as ridges, scarps and cliffs; weak rock becomes
   lowland.
4. **Stages are reordered** so geology is complete before any process that
   reads it. `archive/EROSION_GEOLOGICAL_TIME_SCOPE.md`'s geological time is the
   clock they run on. *Correction, same day, from `GEOLOGY_FIRST_SCOPE.md`: that scope has no clock (the owner declined one on 2026-09-02), so BH builds none; see the scope's owner question 4.* *Superseded the same day by Ruling BJ: the owner chose to add a simple clock (the scope's GF-7).*

It moves every generated world, so it re-baselines with every old → new
disclosed (DECISIONS §7p). It is scoped first. **Ruling BG (landslips and
pinnacles) builds on this model**, so the order is: BH scope, BH build, BG.

## 2026-09-27 — Ruling BI: map style presets and new drawing techniques

Asked after `MAP_STYLE_RESEARCH.md` (`6f8b303`).

**Build all eight researched presets:**
- Atlas, Imhof relief and Blueprint, all buildable from today's knobs;
- Ink wash and Woodcut, which need small renderer additions;
- Vintage atlas;
- Nautical and Night, which need new ramps.

Each follows the research document's knob values. They join
`render_workspace.gd`'s `STYLE_PRESETS` and take their colours from the
preset itself.

**Schedule all four new techniques**, each scoped first, since each is a
new rendering method:
- true Tanaka illuminated contours;
- Raisz physiographic pictograms;
- mappa-mundi figurative icons;
- Ordnance Survey-style symbology.

Where the research flagged the existing `hachure` field's drawing as
unverified, verify it before any preset relies on it.

## 2026-09-27 — Ruling BJ: the geology-first scope's owner questions

**One-shot, done:** the geology-first scope's four answers (11 rock types, lithology painting), built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-27 — Ruling BK: code is annotated so a human can audit it

Owner: *"I'd also like the code to be properly annotated so it can be easily
audited by a human. Take this with you for work to be done and all the code
that is done we'll do later."*

**Standing, from now on:** every change leaves its code auditable.
- Every function, module and type has a doc comment saying what it does, why
  it exists, and what it must never do.
- Every non-obvious constant says where its value comes from: a measurement
  (with the command or probe that measured it), a citation, the reference
  (with the v2.11 function), or a labelled judgement.
- Every non-obvious branch, workaround or deliberate divergence says why,
  and names the ruling or commit behind it.
- Every test says what it protects and what would make it fail.
- Comments describe the code as it is. Prose that a change makes stale is
  fixed in the same change (MISTAKES: "Change behaviour → hunt the prose").

This is part of "done" for every lane, and the main loop checks it when
verifying.

**Existing code** gets a separate annotation-audit pass later. It is a
backlog row, not in scope for current lanes, except for code a lane already
touches.

## 2026-09-27 — Ruling BL: Night's rivers stay dimmer

With rivers now drawn through the style (the per-style rivers lane), Night's
rivers pass through the preset's −0.35 exposure grade and read dimmer than
the old overlay's bright cyan. The owner was asked whether to keep them
luminous (draw them after the grade) or leave them as part of the image:
*"Stay dimmer."* Night's rivers go through the grade like the rest of the map.

## 2026-09-27 — Ruling BM: relief tracks rock by construction and by uplift-driven erosion

GF-2, GF-3 and GF-7 (`22ec647`, `ec4e078`, `5875636`) built rock-aware stream
power, a threshold hillslope and a geological clock, all behind
`geology_processes`, which is off in the app. None made relief track rock
(B1/B2/B4, `GEOLOGY_FIRST_SCOPE.md` §5.6–§5.8). The light pass lowers land by
1–7 m, rebound returns 78–93 % of that, and the carve sets channel depth.
With no ongoing uplift there is nothing for differential erosion to act
against.

Asked how relief should come to track rock, the owner chose **both**:
1. **Rock-aware construction.** Rock strength enters how the heightmap is
   built, before erosion, for the big shapes: hard caps held up as plateaus
   and scarps, weak rock lowered.
2. **Uplift-driven erosion.** An ongoing uplift field, derived from the
   existing tectonics, lets differential erosion wear weak rock faster and
   leave hard rock standing, for the detail.

Scope both before building. They re-baseline app worlds when switched on,
with disclosure. The clock (GF-7) should then act on uplift plus erosion, as
the scope originally intended.

## 2026-09-27 — Ruling BN: the Ruling BM scope's owner questions

Asked after `GEOLOGY_FIRST_SCOPE.md` was amended for Ruling BM (`14c53a4`):
- **Q14, coastline: yes.** Rock-aware construction may move the coastline.
  Weak coastal rock can be lowered below sea level into new bays and inlets,
  and hard headlands stay. This reverses the scope's default ("land stays
  land") and must still make no inland pits.
- **Q12, uplift sources: all of them.** Convergence, flexure and the
  continental background, **plus rift shoulders (uplift) and basin
  subsidence**. This reverses the scope's narrower default.
- **Q18, order: relief first** (GF-10 → GF-13), then GF-4, GF-5, GF-6 and
  GF-8, with GF-9 last.

The other questions (Q13, Q15, Q16, Q17, Q19) keep the scope's defaults.

## 2026-09-27 — Ruling BO: overnight standing answers

**One-shot, done:** standing answers for one night's geology work (GF-10 to GF-13); superseded in effect by Rulings BY, CG and CP. Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-28 — Ruling BP: a freeze during generation is acceptable; zoom and sharpen must be fast

Owner, verbatim: *"A freeze during generation/sim isn't an issue even the html
had loadscreen messages. As long as zooming and sharpening is fast"*.

- A multi-second main-thread stall while generating, simulating or doing a
  full recolour (`build_color_texture`: 2.6 s at 2048², 48.6 s at 8192²,
  measured 2026-09-28) is **accepted**. It is not a defect to engineer away.
- The 16.7 ms per-frame bar applies to **interactive** paths: zoom notches,
  pan, and deep-zoom tile arrival ("sharpening"). Work there is judged
  against it.
- Same day, owner: *"But if it can be sped up I'm not against it"*. So
  speeding up generation or the full recolour is welcome when it is cheap
  and changes no output (byte-identical), but it ranks below the interactive
  bar. No generation work needs to be moved off the main thread for its own sake.

## 2026-09-28 — Ruling BQ: v2.72 and v2.73 do not exist

Owner, verbatim: *"v2.72/73 this version doesn't exist. I was mistaken."*
Confirms the same-day note already on record (§ the v2.73 footpath row, above):
*"Version 2.71 seems to be latest, 2.73 doesn't seem to exist."* **v2.71 is the
latest real source version.** The v2.72/v2.73 entries in `RC_ENGINE_CHANGES.md`
§8 were recorded by `6aa1ff3` (2026-09-20) from an unverified source and reached
this branch in the merge `24384a4`.

- `RC_ENGINE_CHANGES.md` keeps both entries as history, each marked at its
  heading as not a real source version, and its span/count figures corrected
  (v2.11 → v2.71; 47 items, not 50).
- Per `DECISIONS.md` §7p, what this port already built from those entries stays
  built — the raster river display-area bar and the village-green plaza `kind`
  are real, tested improvements. Their provenance is re-labelled everywhere as
  "a port improvement; its spec was recorded as RC v2.72/v2.73, which does not
  exist," in `STATUS.md` and in the code comments that cited them.
- The v2.73-half-2 footpath class was never built and has no source to port
  from; its `OUTSTANDING_WORK.md` row is closed rather than left blocked. The
  idea can be re-raised as a port-original feature if the owner wants one.
- `OUTSTANDING_WORK.md`, `STATUS.md` and `archive/FUNCTIONAL_CONTRACT.md` had each
  carried a "v2.72"/"v2.73" count or provenance claim; all are corrected in the
  same pass as this ruling.

## 2026-09-28 — Ruling BR: show the original raster under a painted layer, on an opacity slider

**One-shot, done:** the original raster under a painted layer on an opacity slider, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-28 — Ruling BS: journey supply = foraging plus suggested resupply stops; the all-or-nothing block goes

**One-shot, done:** journey supply as foraging plus suggested resupply stops, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-28 — Ruling BT: roads are routed on a finer grid on large worlds

**One-shot, done:** roads routed on a finer grid on large worlds, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-09-28 — Ruling BU: rivers become water in the map itself, not a line layer on top

Owner, verbatim: *"the rivers already on the map should be more profound
themselves, like the new lines we have created. But this time in the map
itself, no longer the current depressions."*

- **Direction, not a build order.** Rivers stop being a stroke drawn over a
  finished raster (RV-2/RV-5's current shape) and become membership in the
  map's own per-pixel colour field, merged seamlessly with RV-4's sea/lake
  shoreline field. RV-3's shaded valley groove — the "current depressions"
  named above — is retired for any cell the new river-water field covers.
- **Scoped in full** as `archive/RIVERS_IN_MAP_SCOPE.md`, milestones RIM-1 through
  RIM-7, marked FIRST NEXT in `OUTSTANDING_WORK.md` §2.5. Nothing is built
  by this ruling; it authorizes the direction and the scope document that
  follows it, per this file's own convention of recording the reasoning
  rather than re-asking the owner later.
- **River generation is untouched.** This is a rendering-layer change only,
  in the same class as RV-2 through RV-5 before it — no generation golden
  moves.
- Supersedes the "zoom-sensitive rivers" research row's standalone framing
  (folded into RIM-5) and §13's "rivers stay a separate system from the
  terrain colour raster" framing in `archive/TERRAIN_APPEARANCE_SCOPE.md`, both
  noted at their own documents.

## 2026-10-05 — Ruling BV: river density no longer eases the channel threshold on slope, on the integrated path

**One-shot, done:** river density no longer eases the channel threshold on slope, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-10-10 — Ruling BW: four owner calls on labels, import, river combs and old saves

**One-shot, done:** four calls on labels, import, river combs and old saves, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-10-10 — Ruling BX: hatching fix, preset styling and the editing-tools scope

**One-shot, done:** the hatching fix, preset styling and the editing-tools scope, carried out; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-10-10 — Ruling BY: geology construction alone, and one shared look-undo history

**One-shot, done:** geology construction alone and one shared look-undo history, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-10-10 — Ruling BZ: editing-tools order, hatching candidate (b), generate freeze, v2.71 file

**One-shot, done:** the editing-tools build order and hatching candidate, carried out; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-10-11 — Ruling CA: GF-11 cost bar, lake fix to be shown first, label culling, river comb factor

**One-shot, done:** four bar and order answers (GF-11 cost, the lake fix shown first, label culling, comb factor), carried out; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-10-11 — Ruling CB: the editing-tools owner questions, rivers in exports, label weight, FH-R2

**One-shot, done:** the editing-tools questions, rivers in exports and label weight, answered and built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-10-11 — Ruling CC: lake fix is a basin-area floor that scales with world size

**One-shot, done:** the lake fix as a basin-area floor scaled with world size, built (later lake balance: Ruling ET); a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-10-11 — Ruling CD: journey planner conformance (rivers, slope, way types)

**One-shot, done:** journey planner conformance (river travel, slope, way types), built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-10-12 — Ruling CE: the New World seed preview is built, with an approximation disclaimer

**One-shot, done:** the New World seed preview is built with its disclaimer (`archive/NEW_WORLD_PREVIEW_PROPOSAL.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-10-12 — Ruling CF: the open-rulings round (chroma, Night, press ICC, planner goldens, FH-R2, river gates, output moves)

Owner, answering the coordinating session's prompt for rulings, in the owner's selections:

1. **ET-F1 chroma bar: the exact-grey Rust fix**, not a restated tolerance. Greys must stay exactly neutral through the Look path. It may move look outputs; re-baseline them and disclose it (DECISIONS §7p).
2. **Night (Dark): lift the darkest surfaces slightly** for legibility.
3. **Press `.icc` loader: deferred.** Own synthetic ICC v4 profile plus the generic fallback stand until a real press profile is available to test.
4. **Planner leftovers (seam-run endpoints, off-map km): fix and re-baseline** the pinned goldens that move.
5. **FH-R2: proceed with a plan first.** Draft the research read (S1-S7 location to be found or asked) and the re-baseline plan for owner sign-off before any code.
6. **Order-versus-discharge river gate and River Transport discharge gate: measure first**, report numbers, change nothing yet. Ruling BV (no river density/threshold changes) stands meanwhile.
7. **Parcel-water re-baseline and authored-battle spacing: do both, with re-baseline** and disclosure per DECISIONS §7p.
8. **Delta look and interior hatching on 512x328: deferred**; Ruling BV stands.

**Addendum (2026-10-12, to Ruling CF item 6).** The measurement (`archive/RIVER_GATE_MEASUREMENTS.md`, "Chain breaks") found a defect: `cartalith_hydrology::build_channels_core` steers each channel cell to an aspect-steered receiver that is not the D8 receiver the discharge flows to, so 3,759 order-3+ chains break across 37 worlds. **Owner ruled: option F1, the full fix** — a receiver guard in `build_channels_core` (when the steered receiver carries less discharge than the cell itself, use the D8 receiver), on the integrated-drainage path so the reference-path goldens stay put; one network for generation, drawing and planning. It moves app-world rivers and everything downstream: look at frames first for a staircase look, then re-baseline and disclose per DECISIONS §7p. The gate thresholds themselves stay as they are (Ruling BV); re-run the gate measurements after the fix before any gate decision (owner questions 9-11 take their defaults: keep the draw-side bridge and re-measure loose ends; count a river leaving the map border as reaching an outlet in the measurement only).

## 2026-10-12 — Ruling CG: GF-13 stays off, FH-R2 R2-0/R2-1 approved, planner slope gains Tobler asymmetry

**One-shot, done:** GF-13 off, FH-R2 R2-0/R2-1 approved, Tobler asymmetry, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-10-12 — Ruling CH: GF-4 bars and glacial wiring

**One-shot, done:** GF-4's bars and glacial wiring, carried out; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-10-17 — Ruling CI: the photoreal target render and the zoom-gains-detail requirement

Owner, after `RENDER_TARGET_GAP_ASSESSMENT_2026-10-17.md` (commit `adb12bf5`) against the second target render (`design/vision-render-2026-10-17/target_map_render.webp`, VISION.md "Second target"):

1. **Zoom that gains detail at every zoom level is a hard feature** (standing; Ruling K / LOD_DETAIL_SCOPE.md). The assessment measured detail per pixel falling at every step past about x4 (median mean gradient 2.48 → 1.10 → 0.77 from x4 to x64; unique colours 42k → 25k → 4.6k). **Approved: re-key `add_zoom_detail`'s frequency to kilometres and change its octave decay** (LOD-D5's recorded open question), as a golden re-baseline done behind the app-side `params::defaults()` divergence so the JS-parity (`js_reference`) goldens stay put (DECISIONS §7p, `MISTAKES.md` "Change generated output"): measure zoom ladders before and after, disclose each re-baselined app pixel pin old → new, read frames at x4 / x16 / x64.
2. **Add the target as a new named look ("Satellite relief")**, with no frame or paper, a navy deep ramp and a turquoise shelf, and a **coast-distance shelf/halo term in the sea colour** (0 in `js_reference()`, on in the new look). **Natural Vibrant stays the default** until the new look passes its own zoom ladder.
3. **Investigate mountain relief first** (the highest ground reads as a snow blob with no ridges; the height field itself may be the limit — EF refinement / relief gain / ridge shading at x4–x64), then forest canopy, then the square mottle (`bio_jitter` on/off test). Assessment questions 5 (overlay defaults) and 6 (world shape) take their recommended defaults: leave the default; world shape is a World Structure archetype question, not rendering.

**Addendum (2026-10-18, to Ruling CI).** After the zoom-detail re-key (`1fc9208f`: mean gradient at x64 0.41 → 2.89, the km law on in the app look, `js_reference` unchanged) and `archive/MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md` (`36930b48`):
1. **Real mountain ranges in the height field: not yet.** Parked as a row (the investigation's H1/H2/H3 measurement spike and the multi-sheet belt); the owner wants to look at the new zoom detail and the Satellite relief look first.
2. **Snow shedding by slope and slope rock go into the new "Satellite relief" look ONLY** (the investigation's R1/R2), alongside the navy deep ramp, turquoise shelf and the coast-distance shelf/halo term of Ruling CI item 2. Natural Vibrant and the reference rule stay as they are.

## 2026-10-18 — Ruling CJ: FH-R2 Q1 and Q4 approved

**One-shot, done:** FH-R2 Q1 and Q4 approved and built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-10-18 — Ruling CK: the story menus proposal approved at its defaults

> Partly superseded: Q2 and Q3 by Ruling DY (PQ6: World renamed Records; the tablet menu split reopened).

Owner, after seeing the mock (`design/story-menus-2026-10-17/mockup.html`) and `STORY_MENUS_PROPOSAL.md`: **approve Q1–Q7 at their recommended defaults.** Q1: add an eighth top-level menu, `Story`, against `DCC_SHELL_SPEC.md` §2's seven (with the rail section and the card verbs). Q2: on tablet, merge Data's rows into the existing tablet `World` menu below its pipeline rows. Q3: the renamed Data menu is called `World`. Q4: move export to `File ▸ Export ▸` (imports stay; a signpost row remains in World). Q5: Session mode is a toggle in `Window` that also seeds a layout. Q6: STORY is a node-list section of the rail, not a fourth domain (Ruling L item 4 forbids a standalone notes category). Q7: `Add event` stays limited to the four conflict kinds until a free-event store exists. Milestones SM-1 to SM-7 are scheduled in that order; probes that pin menu contents, rail nodes or card labels are updated in the same batches; `ROADMAP.md` Phase 6 is the home.

*Reopened in part on 2026-11-01 by Ruling DY (PQ6): the World menu is renamed Records, which reopens Q3, and a touch tablet narrower than 1 180 dp shows separate World and Records menus, which reopens Q2.*

## 2026-10-18 — Ruling CL: EF-9 ships ON by default

Owner, after the EF-9.4 continuous effective-level rebuild (`273bc220`; `ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md` §8.5): **ship EF-9 (`LodBudget::ef9_refine`) ON by default in the app.** Measured on vs off: I4 seam 18/18 vs 17/18, pops 0 vs 13, D3 8/12 vs 8/12 (the failing runs are today's display path in both states), payoff 33/34 views, about +0.9 ms per frame and +2.4 ms per camera step (medians). Done as a tier default with the toggle still available (`viewport_host.gd::set_ef9_refine`); it is a deliberate app-side change (DECISIONS §7p): the viewport moves, so pinned LOD/viewport pins are re-baselined with disclosure, and `js_reference` and every grid digest stay byte-identical. The cheapest tier may keep it off if its frame-time budget needs it.

## 2026-10-18 — Ruling CM: terrain-streak spike outcome

**One-shot, done:** the terrain-streak spike's outcome, carried into Ruling CO; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## 2026-10-18 — Ruling CN: a non-destructive colour-paint tool in CARTO ▸ Colours

Owner, 2026-10-18, answering where painting belongs: *"The carto function has a colours tab. That's also where we need to have the terrain paint tools and colour selection to choose a colour for the terrain."* Read as a **presentation tool**, separate from WORLD paint (Biome, Terrain, Splat and Rock paint edit world data and stay in WORLD per `DCC_SHELL_SPEC.md` §4.5.2): **build a non-destructive "Paint colour" tool in `CARTO ▸ Colours`** — a brush plus a colour picker (with the print-gamut check the colour picker already carries), strokes stored in map kilometres so they gain detail at every zoom level (the hard requirement of 2026-10-17), composited consistently in the screen, deep-zoom tiles and export, saved with the project as an additive optional slot, with its own undo, hideable and clearable, and never touching world data or generation. Blend modes (replace / tint / multiply), behaviour across a regenerate (by position, in km) and the storage format are the scope's design questions, with defaults. The owner chose the layer itself (recommended option), not only shortcuts to WORLD paint; shortcut rows from CARTO into the WORLD paint tools remain a separate, optional nicety.

## 2026-10-18 — Ruling CO: volcano pit fill (c-late) ships; edifice follow-ups take their defaults

Owner, after `archive/EDIFICE_AND_STREAKS_2026-10-18.md` (`a0d0d1af`): the volcano pits come from the edifice gully term (4 cells: about 1.56 km at 800 km, about 5 km at 3000 km; at Earth width every volcano is clamped to a 2-cell radius). **Owner: ship variant (c-late), the pit fill on the FINAL field** (1-3-cell lakes on volcanoes from a median of 41 to 10, outlet agreement 99.93 %, frames indistinguishable from today at every zoom): off in `js_reference`/parity, ON in the app-side `params::defaults()`, as a deliberate app-side change with a disclosed re-baseline (DECISIONS §7p). The doc's other questions **take their defaults**: retire variant (a) as built in favour of a design row for type-dependent gully spacing and a gully depth capped by the cone; give tile-time furrows (b) a believability pass, then wire them into the deep-zoom tiles (zoom requirement); fold the 314159 streak row into the river-comb row (the streaks are the river comb: height north-south excess 1.48 falls to 0.21 with the carve off; no streak at any zoom with the river layer hidden); file the coarse-scale 2-cell radius floor as its own row.

## 2026-10-18 — Ruling CP: GF-9 waits for a switch-on of the geology processes (route A, later)

Owner, after `GEOLOGY_FIRST_SCOPE.md` §7 "GF-9 opened at its symbols" (`21dfc52e`): GF-9 is the last geology step and assumes the app ships the geology processes ON, which Ruling CG keeps off (GF-13's revised B4 holds on 2 of 5 seeds; the coastal B7 fails on 2 seeds). **Owner: wait, then switch on and take route A.** GF-9 stays parked; nothing is built now and the processes stay OFF in the app. A later switch-on is a deliberate, disclosed re-baseline of every app world (DECISIONS §7p) decided by the owner, after which route A deletes the old/new switches and removes `tect.dynamic_lithology`. Until then: G9-2 (build the civ projection early behind its own off switch) and G9-3 (remove `dynamic_lithology` before the switch-on) take their defaults (no). GF-6's leftover (RV-3 valley shade does not read the carve width `ω`) and GF-8's leftover (Rock draft layers not saved in `drafts/paint.json`) remain open rows.

## 2026-10-18 — Ruling CQ: asset pack refinement tools approved at the proposal's defaults

Owner, after `ASSET_PACK_TOOLS_PROPOSAL.md` (`c2e7eeb7`): **approve Q1–Q10 at the recommended defaults.** Q1: *Import pack* also fills the library as the reference's `importPackZip` does, and a separate *Open pack in library…* row is kept. Q2: draw settlement, POI, sea-mark and custom-family art on the map, behind a switch that is on in the app. Q3: move feature icons to a sprite pass that stays sharp at deep zoom, after AP-5's measurement, with export following the screen (an engine change: its pixel pins are re-baselined with disclosure, `js_reference` untouched). Q4: harmonise a pack to the Look by baking pixels. Q5: per-sprite pivot is baked as pan, no pack format change. Q6: no size-per-kilometre yet. Q7: refine tools write a new variant and never replace the original. Q8: keep the blank-licence → "CC0" export bytes but confirm before exporting with a blank licence. Q9: tags and licences stay in the project, not in `pack.json`. Q10: the loose-folder import adapter first. **Build AP-1 first**, then the first cut (pack report, seam checker, near-duplicate finder, batch fit/trim/pad, variant generation), all within Ruling F (pack format unchanged). The proposal's hard zoom requirement applies: sprites must keep quality at ×16 and ×64.

## 2026-10-18 — Ruling CR: line-art conversion method and AP-10

Owner, 2026-10-18, on the asset pack tools: *"be conscious about what might be needed to convert line art to proper assets. In the html version the lines weren't solid enough and often it became a blobby mess."* After `archive/LINEART_METHODS_RESEARCH_2026-10-18.md` and `ASSET_PACK_TOOLS_PROPOSAL.md` §9 (`909d08bc`): **approve the research's ranked pipeline and new milestone AP-10 (line-art conversion as a refine tool), with the recommended defaults** — Q-L1 solid lines at ×1 (a 1 px minimum stroke width) with a per-variant line-weight control (0.5–1.5 px, default 1.0), Q-L2 Otsu after paper flattening (not Sauvola), Q-L3 rebuild the signed distance field on load rather than save it, Q-L4 keep 256² pack sprites, Q-L5 vector-trace SVG export later, Q-L6 an optional "even line weight" verb (off by default). The pipeline: clean the ink at import at full source resolution (local paper flattening, threshold, despeckle, pinhole fill, scans-only 1 px gap closing), store a signed distance field of the cleaned mask (at least 2 texels across the thinnest stroke), render it with a 1 px edge ramp and 1 px minimum stroke width, one ink colour from the Look palette baked into the variant (Ruling CQ Q4), export keeps the PNG pack format. It writes a NEW variant, never replacing the original (Ruling CQ Q7). Fixing the blit (`blit_sprite`: one bilinear sample while shrinking 5–9×) and the bake (`render_item`: CatmullRom on straight alpha) is a separate, cheaper change behind a switch. Potrace is GPL and must not be linked. All measurements so far are on synthetic samples: real scans are to be tested in AP-10.

## Ruling CS — painted icon edges, colour-paint default blend and layers, Fit all, 3D approved (owner, 2026-10-19)

Four answers to the questions raised by AP-5, CP-2/CP-3, AP-7 and `3D_VIEWPORT_SCOPE.md`:

1. **Painted feature icons stay faithful** when magnified (AP-5 Q-P1): no alpha sharpening, so soft art and drop shadows survive. Line-art icons already meet the ≤ 1 px bar.
2. **Colour-paint default blend is Colour** (the owner's answer was *"1, but use paint kayersy"* — read as: option 1, **Colour**, **and organise paint into layers**). Interpretation recorded here; the layers part is to be confirmed against the first build: named paint layers with order, visibility and per-layer clear, each holding marks, composited in order before the light. Lava defaults stay as shipped until the owner rules otherwise.
3. **AP-7 Fit all stays placement-only** (no new variant; Undo restores placements).
4. **The 3D vertex-mesh viewport (`3D_VIEWPORT_SCOPE.md`) is approved** and 3D-0 (the measurement gate) is scheduled. `DECISIONS.md` §4 ("2D only for v1") gets a superseding entry beside it.

## Ruling CT — 3D vertical exaggeration (owner, 2026-10-19)

After 3D-0 (`791ad1d1`, GO for 3D-1) the owner chose, from the true-scale vs 3.4× captures at ×16/×64: **the 3D view defaults to true scale, 1.0× vertical exaggeration** (*"The first truescale 1 @ 16x"*), not 2D's 3.4×, which draws needles. This is 3D_VIEWPORT_SCOPE.md Q4. The ruling does not yet cover a user slider; 3D-1 may add one only if it costs nothing.

## Ruling CU — mountain ranges un-parked; Satellite relief land tone pass (owner, 2026-10-19)

The owner, seeing Satellite relief near-identical to Natural Vibrant on land and unlike the target render, said *"unpark and continue"* to the assistant's plan: **(1)** un-park the mountain-range row (Ruling CI's addendum had parked it as *"Not yet"*; `archive/MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md` H1, ridged / dissected orogen height field, `relief_model` under world structure, the volcano clip), and **(2)** build a land tone pass for the Satellite relief look only (tonal range, saturation, relief and edge contrast measured against `design/vision-render-2026-10-17/target_map_render.webp`; switch-guarded, other looks byte-identical). Both are judged at ×1/×4/×16/×64. Order: tone pass first (cheap, measurable), then the mountain height-field work under the investigation's §4 defaults, each re-opened at its symbols before building. One agent at a time (owner, 2026-10-19).

## Ruling CV — mountain ranges stay on at 24 dissection iterations (owner, 2026-10-19)

After `782ec8c7` (ridged, dissected orogen ranges; one of three bars, the channel fraction, fails and the measure itself falls when ranges are dissected): **keep `tect.orogen_relief` on** in `params::defaults()`, and **accept 24 dissection iterations** (about +3.4 s per 2048×1311 world generation). The multi-sheet belt stays its own `OUTSTANDING_WORK.md` §2.9 row. Also the master Landmarks switch hides hand-placed POI icons (commit `4be27175`) and the landmark zoom law's numbers stand.

## Ruling CW — volcano appearance approved at the research defaults; order of the remaining work; two agents (owner, 2026-10-24)

The owner directed: *"Do volcanoes first, the 6T isn't connected, after the textures from then on whatever is still outstanding."* Answers to the follow-up: **all nine questions in `VOLCANO_APPEARANCE_RESEARCH.md` §8 at the recommended defaults (all yes)** — a render-only classification first; a per-volcano age in years on a log scale up to 3 million years; active/dormant/extinct derived from age; Satellite relief first with every other look byte-identical; a subtle capped daytime glow on active craters; volcano age overriding the slope-rock warmth rule; the shape corrections (they move the height field, an app-only divergence) only after measuring final heights; new types in the research's order (caldera with lake and resurgent dome, lava dome, maar, flood basalt); a tephra/tuff rock palette slot. **Order: volcano appearance (VA-0…), then the forest texture for flat lowland in Natural Vibrant, then whatever remains outstanding.** The 6T is not connected, so device passes (3D-0(c), CP-4, E5, AP-8 on Android) stay open and are not attempted. **Agent cap: two at a time** (owner, 2026-10-24; supersedes the one-at-a-time instruction of 2026-10-19).

## Ruling CX — volcano morphometry on, ages re-spread, and the crater-lake rules (owner, 2026-10-24)

After VA-5 (`a45b4e6d`, built behind `volc.morphometry`, off at both boundaries) and the VA-1 report's finding that at the default `volc.age` almost no volcano is extinct on the approved age map, the owner decided:

1. **Turn `volc.morphometry` on in the app**: `params::defaults()` on; `WorldParams::defaults()` and `js_reference()` stay off. A disclosed `DECISIONS.md` §7p re-baseline of every app world's volcanoes. A save without the key reloads as saved (off).
2. **Re-spread volcano ages** so a world has a realistic mix of young, dormant, old-green and extinct volcanoes: map the age draw onto the log age scale so that about 500 ka falls at the dormant boundary, as the research's §6.1 justified. This changes only the age table and the look, **not the height field or any random draw order**. The hotspot chains keep their extinct members. Save compatibility: the optional `volcanoes` key already saved must still load, and an old table reloads as saved.
3. **Fix `center_landmasses`**, which shifts every world grid except the geology column (so a centred world's rock is misregistered): re-open it at the symbol, write a failing test first, fix it, and shift the volcano table consistently.
4. **Try a grid-resolution-aware cinder-cone law.** The 0.39 km grid and erosion hold cinder height-to-width at 0.06-0.12 against the cited 0.15-0.21. Measure first on the five census worlds (71077345, 24601, 314159, 483920, 246371). Keep the law only if it measurably improves toward the cited ratio without breaking the rivers, lakes, settlements and watersheds bars.
5. **The acid crater-lake colour**: turquoise or emerald for the crater lakes of active and dormant volcanoes in Satellite relief, per the research (§3.5, §6.2).
6. **(Owner addition, the same day.) A young volcano with magma or lava in its crater must not be filled with a lake.** An active volcano (age below the active threshold in the volcano table) keeps a dry crater showing the lava and the glow. A dormant one may hold an acid (turquoise or emerald) crater lake. An extinct one may hold a normal lake. Switch-guarded like the other volcano behaviour. It is a generation-side water change, so it is measured on the water bars: ocean cells on river paths, 1-3-cell lakes within 1.25x, outlet agreement. Any golden or pin that moves gets a RE-BASELINED comment and a `DECISIONS.md` §7p line.

Each item is judged at x1/x4/x16/x64 with before/after frames, and committed separately. **Not in this ruling:** VA-6 (new volcano kinds).

## Ruling CY — places of worship drawn, then the rite switched on; FH-R2 Q6 and Q7 confirmed as built (owner, 2026-10-24)

**One-shot, done:** places of worship drawn, then the rite switched on, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling CZ — governments (G1) approved at every recommended default (owner, 2026-10-25)

**One-shot, done:** governments (G1) built at every recommended default (`archive/GOVERNMENTS_SCOPE.md`; STATUS "Governments"). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling DA — terrain-following lava flows, step by step (owner, 2026-10-25)

**One-shot, done:** terrain-following lava flows, built step by step; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling DB — fissure fields, a lava bench and the higher world ceiling (owner, 2026-10-25)

**One-shot, done:** fissure fields, a lava bench and the higher world ceiling, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling DC — the optional LLM assistant: yes, with prose and commands, remote and local, phone and desktop, each behind its own setting (owner, 2026-10-25)

The owner answered the first three questions of `archive/LLM_INTEGRATION_RESEARCH.md` §7 (the research follows his question *"what if we added LLM integration to Cartalith with an API; call a local model or whatever the user has; it has to work with an API key"*). Verbatim: **(a)** scope = prose **and** map commands, both; **(b)** providers = remote **and** local; **(c)** platforms = phone as well as desktop; and **"all three, but guarded by settings"**.

Read together: Q1 is yes (the feature is wanted); Q2 is both prose/Vault assist and natural-language commands; Q3 is both hosted and local providers. Each capability sits **behind its own setting**, and the **whole feature is off by default** (this is also the research's recommended Q6 default, but Q6 itself is not yet ruled). Generation stays model-free: the model never sits on the seed-deterministic generation path.

Consequences, as labelled judgements the owner may overrule:

1. **Command actions need a grouped-undo milestone first.** The research's own condition (§6 "Deferred", Risk 5, Q10): per-tool undo means a model-emitted batch is not one-step undoable today. Commands are therefore limited to view/layer/parameter actions (LLM-5) until a grouped undo exists; edit actions (sculpt/paint) remain a separate owner ruling (Q10 open). Every action is a proposal the user confirms, executed by the existing undoable setters.
2. **Phone is in scope, not deferred.** Android needs the `INTERNET` permission declared in the export preset (none exists today), a cleartext/LAN policy for local servers, and **Android Keystore** key storage (a plugin); LLM-8 is promoted from "later" to a v1 deliverable. Its unknowns (TLS roots, Keystore plugin, the open SAF vault milestone) stay the largest risks.
3. **Per-capability settings:** at least prose/Vault assist, commands, remote providers, local providers, each independently switchable, all off until the user turns them on; the consent screen names what is sent. With everything off, a full session opens zero sockets (the LLM-2 bar).
4. Both an OpenAI-compatible adapter (covers local and hosted) and the Anthropic adapter are in v1 (LLM-1, LLM-4).

**Still open:** Q4 (transport; default hybrid), Q5 (key storage with no OS store), Q6 (default state; the "off by default" above is the owner's wording but the consent-screen form is not ruled), Q7 (Vault writes marked as model-generated), Q8 (cost caps), Q9 (answered in substance by (c): Android is in v1; its sequencing relative to desktop is not ruled) and Q10 (edit actions). No scope document exists yet; the `OUTSTANDING_WORK.md` row records the next step.

## Ruling DD — the LLM assistant's remaining questions: hybrid transport, no plaintext key, consent screen, click-only Vault prose, no enforced cap, desktop-then-phone, edit actions behind grouped undo (owner, 2026-10-25)

> Partly superseded: its "Apply never regenerates" rule by Ruling DS.

The owner answered the questions Ruling DC left open (`archive/LLM_INTEGRATION_RESEARCH.md` §7), as recorded by the main loop:

- **Q4 transport = Hybrid.** A Rust protocol crate (`cartalith-llm`: requests, SSE parsing, validation, redaction, mock-transport tests) over Godot's `HTTPClient` for the wire.
- **Q5 key storage where no OS credential store exists = environment variable or refuse.** No plaintext key file.
- **Q6 default = off by default, plus one consent screen naming what is sent.**
- **Q7 Vault writes = model prose is written to the Vault only on a user click, and marked model-generated.**
- **Q8 cost caps = NO enforced cap.** The owner chose "No cap". A token counter is still shown.
- **Q9 phone sequencing:** answered by Ruling DC (phone is in v1). Within v1, the research default stands unless the owner says otherwise: desktop first, then phone.
- **Q10 = the model MAY run edit actions (sculpt/paint)** once a grouped undo exists and is tested.

Consequences, as labelled judgements the owner may overrule:

1. **Grouped undo is a hard prerequisite for any edit action, and for commands generally.** No model-proposed action that changes the map runs before a single-step grouped undo exists and its test is green. Edit actions are still proposals the user confirms.
2. **Settings guard each capability.** Prose/Vault assist, commands, view/layer/parameter actions, edit actions, remote providers and local providers are each their own switch, all off until turned on; edit actions are a separate switch from commands.
3. **Q8 deviates from the research's recommendation, by owner choice.** `archive/LLM_INTEGRATION_RESEARCH.md` §5.3 and Q8 recommended a default per-session token cap. The owner ruled no enforced cap. The deviation is recorded here rather than reverted: no cap is enforced by default, but a visible running token counter, `max_tokens` on every request and no automatic retry beyond one remain, since they limit a single runaway request, not spend. A cap setting may exist as an opt-in, off by default. The risk (an unbounded bill on a hosted key) is the user's and the consent screen must say so.
4. **No plaintext key anywhere.** Where neither Credential Manager nor Android Keystore is reachable, the key comes from an environment variable or the feature refuses to call a remote provider. This overrides the research's "last resort plain file".
5. **Consent form:** one screen, shown before the first call, naming what is sent (the prompt and only the sources the user opted in), to which endpoint, and the cost-cap deviation above.
6. `LLM_ASSISTANT_SCOPE.md` is the resulting scope document.

## Ruling DE — the ecological army term: C1 at gamma 0 plus C2 (owner, 2026-10-25)

After `ECOLOGICAL_ARMY_TERM_SCOPE.md` (`2789cf8a`), the owner approved the scope's recommended candidates, **C1 with gamma = 0 plus C2 (beta 0.5, capped at 0.90 of the levy), "as recommended"**. Q1 and Q2 are those words; Q3 to Q6 are read as the scope's recommended defaults, which is what "as recommended" names:

1. **Q1:** C1 at gamma = 0. The standing army's budget reads the faction's ecological factor `E` only where the land falls short (`E` ≤ 1, linear, unchanged by control flow); above 1, abundant land adds no revenue (Domar 1970).
2. **Q2:** yes, C2: a one-sided forage term on the field army, `field = levy · min(0.90, (0.34 + 0.20·L) · E^0.5)` for `E` > 1 only, so geography above 1 still moves a military output where the literature puts it (supply on the march). beta 0.5 and the 0.90 cap are labelled judgements the owner accepted.
3. **Q3:** keep `E` ≤ 1 linear.
4. **Q4:** keep `standing < field < levy` as an invariant asserted on the harness, empty factions excluded and counted, on the pre-industrial rows.
5. **Q5:** accept the §6 re-baseline under `DECISIONS.md` §7p (`G1_0` manpower, Kingdom B, the discrimination test rewritten), no switch for the old budget, old values beside new.
6. **Q6:** the industrial levy (§3 point 4) is its own row, not built here.

**Build order:** EA-0 (the diagnostic harness, committed first), EA-1 (the term), EA-2 (re-baseline, probes and prose), each with the scope's numeric bars; a bar that fails stops the build for a report rather than a tuning.

## Ruling DF — a local LLM provider on the same machine scales Cartalith back to the lowest-power GPU (owner, 2026-10-25)

Owner, on the LLM assistant (Rulings DC, DD): when a local provider is selected, show a warning that GPU resources should be changed; when the LLM software runs on the **same machine**, scale Cartalith back to the least powerful GPU (usually the CPU's integrated graphics) so the dedicated card is left to the LLM. He first said it need not be automatic if it cannot be checked, then: *"I think it should be easy to check though. It's visible in the ip address if it's on the local network or on the same machine. So maybe automatically switching should hinge on that with a user override."*

The rule, with its labelled judgements (the owner may overrule):

1. **Same-machine detection reads the base-URL host only.** `localhost`, `127.0.0.0/8` (so `127.0.0.1`), `::1` and `::ffff:127.0.0.1` count as the same machine. Private LAN ranges (`10/8`, `172.16/12`, `192.168/16`, link-local `169.254/16` and `fe80::/10`) and every remote host do **not**: the LLM runs on another computer, so nothing is switched.
2. **Behaviour.** Same machine: the automatic low-power-GPU preference applies while that provider is the active one. LAN or remote: no switch. The **warning is always shown for a local preset** and states what was detected and what will happen.
3. **User override**, a setting with three values: **Automatic** (default, rule 1), **Always low-power GPU**, **Never change**.
4. **Edge cases are covered by the override and a visible "detected as" line**, not by guessing: Docker and WSL (a container's `localhost` may or may not be the host's GPU), SSH tunnels and port forwards (a `localhost` URL whose server is elsewhere), a hostname that resolves to localhost, `host.docker.internal`. Hostnames other than `localhost` are **not resolved** (no DNS call, no network) and are classed "unknown, no switch".
5. **What the app can switch is limited, and the rule does not promise more.** See `LLM_ASSISTANT_SCOPE.md` s.5a: the compute path (wgpu) can be pointed at another adapter without a restart; the Godot display adapter is not known to be switchable from inside the running app, so for it the rule is the warning and the "detected as" line.
6. **Address classification is a pure function tested with no network** (new bar, milestone LLM-2), covering IPv4, IPv6, bracketed forms, hostnames, ports and a refused userinfo.

## Ruling DG — VA-6 new volcano kinds, measure first, build only the kinds whose bars hold (owner brief, 2026-10-25)

**One-shot, done:** VA-6 measured first; its five questions were answered by Ruling DJ. Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling DH — the custom quick bar: every recommended default approved, with the Assistant chip's condition recorded (owner, 2026-10-25)

**One-shot, done:** the custom quick bar at every recommended default, built (device passes: `CUSTOM_QUICK_BAR_SCOPE.md`); a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling DI — the assistant's parameter-driving questions P1-P5: every recommended default approved (owner, 2026-10-25)

> Partly superseded: its "Apply never regenerates" rule by Ruling DS.

Owner, on `LLM_ASSISTANT_SCOPE.md` s.5b's owner questions P1-P5, approved the recommended defaults. Recorded as answered:

1. **P1. Reject an out-of-range or fractional model number; no clamping.** The proposal validator stays stricter than `params::set`, which clamps and rounds for a human's slider. After validation passes, any `clamped` or `rejected` entry from `set_params` is a bug and rolls the group back.
2. **P2. The model may flip boolean switches**, tagged "advanced" where a ruling is involved. The six excluded keys stay out.
3. **P3. Parameters and summary statistics are their own context-source checkbox**, off until ticked.
4. **P4. Two-step catalogue only**: no one-step "send the whole catalogue", even for a large-context hosted model, so there is one behaviour to test.
5. **P5. Never send map images for now.** Deferred; it is a privacy and cost decision and would need a later ruling.

Consequences: LLM-6a is unblocked with these as fixed inputs; the validator (`cartalith-llm` `catalogue.rs`) rejects rather than coerces; the context-source checkbox in LLM-3's panel gains a parameters-and-statistics entry; no image path is built; the scope's P1-P5 are marked answered and the `OUTSTANDING_WORK.md` LLM row carries the answers.

## Ruling DJ — VA-6's five questions answered: calderas as a disclosed re-baseline, maars relaxed, the supervolcano exempted from the bars, the flood basalt render-only, domes unchanged (owner, 2026-10-25)

**One-shot, done:** VA-6's five answers (calderas, maars, the supervolcano), built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling DK — pop-out windows scheduled with both a global setting and a per-window button; the small Cartalith LLM add-on not scheduled (owner, 2026-10-25)

> Partly superseded: the small model by Ruling EP (2026-11-11) and Ruling ID (2026-11-28, which reopens it).

The owner's answers to `POPOUT_WINDOWS_SCOPE.md` §7 (Q1-Q7) and to `SMALL_LLM_ADDON_RESEARCH.md`, relayed by the coordinating session, recorded verbatim:

**Pop-out windows**

1. **Q1: default OFF.**
2. **Q2: BOTH a global setting and a per-window pop-out button, from the start.** This **deviates** from the scope's recommendation ("global first, per-window later at PW-6"). Consequence: the per-window "Pop out / Dock" button moves into the pilot milestone (PW-2) and the old PW-6 is retired into it.
3. **Q3: remember each window's monitor and position per device, clamped on-screen.**
4. **Q4: v1 windows are the faction roster, then the other civilisation windows, then the planner.** Data Manager, Asset Library and file dialogs stay embedded.
5. **Q5: keep the main map live while the planner is native.**
6. **Q6: the OS title-bar frame is acceptable for v1.**
7. **Q7: if PW-0 shows a large `gl_compatibility` cost, CONTINUE ANYWAY.** This **deviates** from the recommended "stop and report". Consequence: PW-0 and `STATUS.md` still record the measured numbers, and stop-and-report is kept **only** if the cost makes the app unusable, meaning it fails an existing bar in `PERFORMANCE_BENCHMARKS.md`.

The feature is scheduled; the first milestone is PW-0 (a measurement spike, no shipped code).

**Small Cartalith-tailored LLM add-on**

The owner chose **"Not now."** The research stays on file, **nothing is scheduled**, and no milestone SL-0..SL-7 is opened. The owner will adopt the go/no-go gate pass rates after seeing SL-0 numbers; section 9's bars in the research are proposals until then.

**Consequences:** `POPOUT_WINDOWS_SCOPE.md` marks Q1-Q7 answered and re-orders its milestones for Q2 and Q7; `SMALL_LLM_ADDON_RESEARCH.md` is marked not scheduled by owner decision; both `OUTSTANDING_WORK.md` rows are updated. Nothing is built by this ruling.

## Ruling DL — the industrial levy: K2 at reach 0.80, a measure-first row for the industrial standing excess, a guard for the logistics-floor case, the industrial-war mobilization bands restated (owner, 2026-10-26)

The owner's answers to `ECOLOGICAL_ARMY_TERM_SCOPE.md` §10.6 (`7bf7ee97`), relayed by the coordinating session:

1. **Q1: K2 at R = 0.80.** Conscription raises the levy's reach toward 0.80 of the military-age pool (the ~80 % of men fit for duty France mobilised in 1914-18), and railway logistics enter the field share, **on the industrial labour brackets only** (`alpha_bracket` 4 and above). The ordering `standing < field < levy` stays **asserted on the pre-industrial rows only** (Ruling DE Q4) and is **reported** on the industrial rows.
2. **Q2: yes**, the high-state-capacity standing-army excess on the industrial rows gets its own **measure-first** row: write the row and a short measure-first note; do not build it.
3. **Q3: yes, guard** the `improvedAgrarian` logistics-floor case (a faction at the 0.150 logistics floor, `E` just under 1, high soldier upkeep, so standing ≈ field), so that a recurrence on any world is prevented, or at least detected by a test and handled in the model; measured first, minimal.
4. **Q4: restate the industrial mobilization bands** against the denominator that makes them reachable (`Total industrial mobilization` 30-50 % of citizens cannot be reached with a 0.25 military-age pool and a 0.98 citizen ceiling; France's total was about 21 % of its population): write the restated bands with citations and their denominators, labelled as the owner's restatement, and make the code, tests and tooltips read them consistently.

Decisions taken inside the build (labelled judgements, open to the owner): the industrialisation index is a linear ramp between `ALPHA_BRACKETS[3]` (0.45) and `[5]` (0.10), as the scope's replica used; the two restated cells are the owner's figures read as shares of **men** and halved onto the table's citizen denominator (10-20 % and 15-25 %), and `Early industrial` (15-30 %), which can be reached as stated, was left alone; Q3 is met by detection and classification rather than by a term that forces the ordering (measured: the case is a chain-2 shortfall in bracket 3, and a cap on the standing army would assert the ordering against itself). Outcome and numbers: `STATUS.md`, Ruling DL.

**Owner answers to the two questions Ruling DL left open (`ECOLOGICAL_ARMY_TERM_SCOPE.md` section 10.8), relayed 2026-10-26 and recorded here as a note on this ruling, not a new letter:** **Q7 (restate `Early industrial` mobilization, 15-30 %, on the male-denominator reading): ask later, keep as stated** -- the band stays 15-30 % and nothing is changed or scheduled. **Q8 (prevent, rather than name, the `improvedAgrarian` logistics-floor class): a measure-first row** -- measure whether a bracket-3 levy term would remove the class and what it would move (Kingdom B among them) before any build; no code is to change under this answer.

## Ruling DM — build a retrieval knowledge base over the Vault AND the world's own data (owner, 2026-10-26)

The owner, after `RAG_KNOWLEDGE_BASE_RESEARCH.md`'s first form (a study of retrieval for the Vault), decided, relayed by the coordinating session: **BUILD it ("make it so")**, and it must serve as a knowledge base for the owner's **world** as well as the Vault.

1. **Two knowledge sources.** (a) Vault notes; (b) the generated and edited world's data -- settlements, factions, religions, governments, relations, trade, landmarks, rivers, regions, volcanoes, timeline and story events, journeys -- exposed as retrievable documents **rendered from the engine's own getters**, deterministic, with "not available" in place of any invention.
2. **Citations name the source kind.** Every fact in an answer says whether it came from **WORLD DATA** or a **VAULT NOTE**.
3. **Authority rule.** The Vault story is canon for names and story; world data is authoritative for figures. A conflict shows both, never a merge.
4. **Build starts at step 1:** link-, tag- and heading-aware retrieval plus BM25 over both source kinds, with contextual chunk headers and citations, wired into the LLM-8 query-tool framework as `search_knowledge` / `read_source` tools and into the grounded prose context. Embeddings, fusion and a reranker (steps 2 and 3) are built only if RK-9's measured gate shows misses.
5. Milestones RK-0 onward, with numeric bars, are in `RAG_KNOWLEDGE_BASE_RESEARCH.md` section 8; its section 10 holds the questions K1-K10 with recommended defaults, still open.

Consequences recorded by the writing session, open to the owner: (i) the knowledge tools return world and note free text, a **deliberate departure** from `LLM_ASSISTANT_SCOPE.md` s.5b.9 item 9 ("no free text from the world reaches a result"), confined to these tools and the pre-retrieval pack and gated by a hostile-corpus extension (RK-7) before they can be turned on (question K5); (ii) the feature is off by default with its own context-source settings, and zero sockets when off, as every assistant capability; (iii) generation output must not move.

## Ruling DN — the retrieval knowledge base's ten questions K1-K10 answered (owner, 2026-10-26)

The owner's answers to `RAG_KNOWLEDGE_BASE_RESEARCH.md` section 10, relayed by the coordinating session when it released RK-0 to RK-3, recorded here and not as a note on Ruling DM because they are decisions, not clarifications:

1. **K1: the Vault and the world's data are two separate checkboxes, both OFF by default** (the Ruling DI P3 pattern). The plumbing is RK-5/RK-6; nothing is sent today.
2. **K2: local endpoints only until a hosted endpoint is opted in, per endpoint.**
3. **K3: private and DM notes are fully excluded**: frontmatter `dm: true` or `private: true`, tag `dm-only` or `secret` (frontmatter or inline `#hashtag`), or a folder named `DM`, `Private` or `Secrets`. An excluded note yields zero chunks, zero gazetteer entries and zero edges, and is not counted. **World data has no marker today, and the consent text must say so** (RK-5/RK-6).
4. **K4: the Vault index is not persisted in step 1.** It is persisted (per vault, in its own `user://` file, with the word-list disclosure) only if RK-3's cold-build bar fails; if the bar fails at 10 000 notes the build stops and reports the number and this question instead of persisting.
5. **K5: the knowledge tools may return world and note free text**, gated by RK-7's hardening. **Until RK-7 the tools stay unexposed to the model** (nothing in `cartalith-llm` or the shell offers `search_knowledge`, `read_source` or `related_sources`; the retrieval library is not wired to the assistant) and, when exposed, only behind the existing hostile-corpus gates.
6. **K6: pre-retrieval on for local presets, the tools offered to all** (later milestones, RK-5/RK-6).
7. **K7: a whole small vault is never sent to a hosted model**; retrieval only.
8. **K8: a sources list on every answer.**
9. **K9: the Vault holds roughly 2 000 to 10 000 notes.** `cartalith_vault::LIST_CAP` is raised from 2 000 to 12 000 (a labelled judgement: headroom above the stated maximum), the Rust defaults that followed it follow the new number, and the cold-build time and memory at 2 000, 5 000 and 10 000 synthetic notes are measured against RK-3's bar.
10. **K10: no embedding model and no new crate until RK-9's numbers.** Step 1 uses an in-repo BM25 (small, deterministic, mutation-tested); `tantivy` is proposed, with numbers, only if the in-repo index misses a bar.

Decisions taken inside the build (labelled judgements, open to the owner): BM25 constants are Robertson's defaults (k1 1.2, b 0.75) and field weights title 3.0, header 0.5, body 1.0 (the research puts the header below the body); the gazetteer adds a fixed 4.0 to a document whose name the query contains; stop words are a 61-word English list removed from query and index; the tokenizer folds diacritics and joins a thousands comma; a world's rivers get documents from order 3 up (rivers are unnamed); the continent a settlement stands on is found by re-labelling the land components and matching `civ_continents` by cell count and bounding box. Outcome and numbers: `STATUS.md`, Ruling DN.

## Ruling DO — intern the knowledge index's terms before RK-9, then build RK-5, RK-6 and RK-7 under the gates (owner, 2026-10-26)

**One-shot, done:** a build-order instruction for RK-5 to RK-9, carried out. Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling DP — one shared private-note rule: the union of the knowledge base's list and the place prose's list (owner, 2026-10-26)

The owner's decision, after the two features each shipped their own list (K3 in Ruling DN; the LLM-11 convention in `LLM_ASSISTANT_SCOPE.md` s.5d): **a note is private if ANY marker from EITHER list matches**, decided by one pure function that both features use, which also returns the matched marker for the audit and consent text.

**One rule, in `cartalith_vault::private` (Ruling DP, owner 2026-10-26).** Two features each grew their own list of "private" markers: the retrieval knowledge base (K3, Ruling DN) and the grounded place prose (LLM-11, `LLM_ASSISTANT_SCOPE.md` s.5d). The owner's decision is the **union**: a note is private when ANY marker from EITHER list matches, and both features call the one pure function `private_marker(path, text)`, which returns the matched marker (a fixed-vocabulary label, never note text) for the audit and consent text. The clauses, first match wins: (1) a folder named `DM`, `Private` or `Secrets` at any depth, case-insensitive; (2) **malformed frontmatter** (an opening `---` that never closes, or a frontmatter line that is not blank, a comment, indented, a list item or `key: value`) -- **fail closed: the note is withheld**; (3) a frontmatter key `private`, `dm`, `dm-only`, `gm-only` or `secret` with `true`/`yes`/`y`/`1`/`on`, and **any value that is neither recognised-true nor recognised-false is also withheld**; (4) `ai`, `llm` or `cartalith-llm` with `false`/`no`/`n`/`0`/`off`/`exclude` (an unrecognised value withheld the same way); (5) a frontmatter tag `private`, `dm`, `dm-only`, `gm-only`, `secret` or `no-ai`, with or without `#`, case-insensitive, nested tags included; (6) the same tags as inline `#hashtags` (the `#` starts a line or follows whitespace; a heading and a URL fragment are not tags). Frontmatter keys are case-insensitive; BOM, CRLF, quotes and a trailing YAML comment are handled. Effect of the union: the knowledge base now also excludes `ai: false`, `llm: false` and the tags `private`, `dm`, `gm-only`, `no-ai`; the place prose now also withholds notes in a `DM/`, `Private/` or `Secrets/` folder and any tag nested under a listed tag. The old per-feature lists are deleted. World data still has no private marker (Ruling DN K3).

Decisions taken inside the build (labelled judgements, open to the owner): **malformed frontmatter and an unrecognised flag value are withheld** (fail closed means withheld; the cost is that a note which opens with a horizontal rule and never closes it is withheld until fixed); an empty value (`private:`) is read as absent; the function lives in `cartalith-vault` because the knowledge base already depends on it and it has no network path, which meant `cartalith-llm` takes one workspace path dependency and its `no_network` test now names it; the audit text names marker KINDS, never a path. The visible badge in the Vault note list was not built (it needs a per-note read), and is filed in `OUTSTANDING_WORK.md`.

## Ruling DQ — assistant profiles: a Local / External switch over named, per-device bundles (owner, 2026-10-26)

The owner's request: *a global switch in the assistant (Local / External) with persistent per-device profiles that hold the settings for a local model and an external model across projects.* The owner's answers, recorded as decisions:

1. **A profile is a named bundle of** provider preset, endpoint base URL, model, thinking mode (for example `reasoning_effort` none), the `Send: ...` context-source ticks (**separate per profile, default off**), `max_tokens` (**a profile can pin its own**), the retry limit, and the local-provider GPU override.
2. **Two built-in profiles ship.** `Local`: LM Studio, `http://127.0.0.1:1234/v1`, model `qwen3.8-27b`, thinking off; **on the phone its address is empty, the user enters the LAN URL**. `External`: Anthropic, `claude-sonnet-5-5`. Users can add, rename, duplicate and delete custom profiles.
3. **The switch** sits in the Assistant panel header, in Assistant settings and in the Assistant chip's menu; **switching applies everything at once**.
4. **Persistence:** an allow-listed `[llm_profiles]` section of `cartalith_settings.cfg`, per device and never in a world save; phone and desktop have their own sets; the last used profile is restored at startup; one default profile per device.
5. **Keys stay in the secure store, one entry per profile account;** a profile never holds a key; exports and saves never carry keys; deleting a profile never removes its stored key without asking (a confirmation offering Forget key).
6. **Safety:** switching to a profile whose endpoint has no consent shows the consent card first; the master switch, Commands and Edit stay global and a profile never turns one on; a remote profile requires https; context ticks default off for a new profile; nothing is sent while the master switch is off; the GPU rule (Ruling DF) applies to local profiles only.

Decisions taken inside the build (labelled judgements, open to the owner): (a) **the live `[llm]` keys stay the one thing every reader consults and the active profile mirrors them** (an edit anywhere is written through to it; a switch writes the whole profile in one save), rather than readers resolving through the profile; (b) the Local and Remote provider switches are **global like the master switch** (a profile never turns a provider class on, so a switch to a profile the gate would refuse shows the gate's reason); (c) with the master switch **off** a switch shows no consent card (nothing can be sent, and turning the master switch on asks); with it on, the profile is applied tentatively so the card tells the truth about the new ticks, and a decline restores every value; (d) **a profile with a problem (a remote address over http://, an unknown provider) is switched to, with the reason, and the gate refuses it** (cleartext_remote), because refusing the switch would leave a profile nobody can open to repair; no card is offered for it; (e) the built-in accounts are `lm_studio` and `anthropic`, the provider-id accounts keys lived under before profiles, so an existing saved key still resolves; a custom profile's account is `pf_<id>`, and a duplicate gets its own account and **no key**; (f) a new profile is blank (nothing chosen, every tick off), and settings made before profiles existed are kept as a custom profile named `Previous settings` at the first switch; (g) a fresh install changes nothing until the first switch, and the default profile is what a restart restores when the last used one is gone; (h) thinking is `default` or `none`; `none` is sent on every request where the preset has a known field, nothing otherwise; the retry limit is 0 or 1, never more; (i) the chip's menu is the desktop and tablet right-click menu; the phone reaches the switch in the panel header and settings; (j) a stored set from a newer build is read for the fields this build knows and rewritten without the others on the user's next edit; (k) at most 16 profiles, names 1 to 40 characters and unique ignoring case; built-ins cannot be renamed or deleted, only edited and reset. Design and evidence: `LLM_ASSISTANT_SCOPE.md` s.5g.

## Ruling DR — edit actions over a painted region (LLM-7): scheduled, the recommended defaults E1-E6 taken, and the three build-time judgements recorded (owner, 2026-10-26)

The owner's words, on `LLM_ASSISTANT_SCOPE.md` s.5c: *"continue development on this - maybe a way also to paint an area or communicate to the llm how, what and where"*. Recorded as the owner's answers (the recommended defaults of s.5c, taken because s.5c and Ruling DD say nothing against them):

1. **E6 answered: scheduled now.** s.5c is no longer "for the future"; LLM-7 is built with the region input as its first slice (`LLM_ASSISTANT_SCOPE.md` s.5h).
2. **E1: raise, lower and smooth only.** No ridge, noise, cliff, canyon or volcano operation in this version.
3. **E3: local endpoints only.** The region's heights are sent, so an edit request goes only to a model on this computer or the local network; a hosted endpoint is refused in Rust before anything is dialled.
4. **E4: sculpt only.** The model does not paint colours in the region; that is a later row.
5. **E5: the preview is the app's.** It is computed from the validated operations on a copy of the region; the model supplies no preview.

Two defaults were adjusted by the build, as **labelled judgements the owner may overrule**:

6. **E2 (mask encoding): run-length rows, not a coarse polygon.** The default was "a coarse polygon plus statistics; run-length only if measurement shows the polygon loses the shape". The brief for this build named the alternative ("a downsampled coordinate list or run-length rows, caps labelled"), and a polygon cannot describe a concave, holed or two-part painted region without a simplification step that would itself need a bar. The model gets at most 24 rows of at most 6 x ranges each (a row with more has its smallest gaps closed and the text says `approximate`), the bounding box in cells and kilometres, the cell count and area, and the region's measured lowest, mean and highest height in metres, land share and mean slope. Numbers only, never an image (Ruling DI P5).
7. **The region input is two things.** The existing Region select rectangle ("Use the box") and a new paint brush ("Paint region" in Assistant > Edit: the window hides, a bar on the map offers brush size, Undo stroke, Clear and Done). The brush is an unlisted tool id armed from the Assistant, not a palette cell, so no existing tool count changes.

New questions the build raised, each taken at its recommended default and open to the owner:

8. **E7: a region over committed colour paint is refused.** A sculpt clears the paint under it (Ruling AS) and the undo cannot bring it back, so the assistant refuses to edit there, with the count of painted cells, rather than destroy work Edit > Undo cannot restore. The user clears the paint or paints a different region.
9. **E8: the bounds.** At most 250 000 cells in a region (about 9 percent of the default grid), 3 edits per proposal, 500 m per raise or lower, 600 m moved in all (and, in the engine, no single cell ends more than 600 m from where it began), strength 0.05 to 1, at most 8 smoothing passes. **The world's ceiling is not a rule**: a first cut refused a raise whose region maximum plus the raise passed the peak, and three real worlds showed it refused every raise where one summit stood above the peak, so the engine's clamp stops such cells and the preview counts them. The numbers are labelled judgements with no measurement behind them (the 431.8 m figure that motivated the per-cell bound is a measurement); the validator and the engine call carry the same numbers and a test pins them equal.
10. **E9: an Edit request is its own conversation.** `propose_edit_actions` is the only tool in it; it needs the Edit switch, "Send: the painted region and its heights" and a local endpoint, and does not need the Commands switch or the parameter source. The region source is global, not part of a profile (a profile switch never turns it on).

## Ruling DS: Apply on a setting proposal also regenerates the world (owner, 2026-10-26)

The owner, on the assistant's parameter-proposal card: Apply must also rebuild the world with the changed settings, because the user otherwise has to switch screens and menus to press Generate. **This overrides the "Apply never regenerates" rule of Ruling DD and Ruling DI (`LLM_ASSISTANT_SCOPE.md` s.5b.4 item 4).** What it means: (1) Apply still writes the settings first, as one grouped undo step (LLM-5), and only after every change was written does the app start the rebuild through its existing user path, so the discard-hand-edits confirmation, the phone memory question, the busy overlay, progress, cancel and failure handling all apply and are not re-implemented; if a question is needed it appears right after Apply, with the settings already written and undoable. (2) The button reads "Apply and regenerate", and the card's effect line says what follows: a full rebuild when any change needs one (the verdict's `regen` class from `params::invalidates`), only the climate refresh when every change is climate or settlement class, nothing when all take effect at once (then the button is the plain "Apply N changes"). (3) One Edit > Undo restores the settings only; it does not rebuild the world, and the undone card says so ("press Generate to rebuild it"). (4) A card with refused or invalid changes, or Apply while a world generates or is finalized, behaves as before (no Apply, or disabled with the reason). A failed or declined rebuild leaves the new settings applied and says so. (5) A global user switch, "Regenerate when I apply a proposal" in `Preferences > Assistant`, default ON (the owner wants it); off restores the old settings-only Apply. Not a per-profile value. The view and edit cards are unchanged: they never regenerate.

## Ruling DT: the mobile shell's four defaults: PLAN becomes STORY, MORE becomes MENU, the domain tab keeps GENERATE, auto-populate on (owner, 2026-10-31)

> Partly superseded: "the domain tab keeps GENERATE" by Ruling EH (the phone's GENERATE column retires).

Owner, on `MOBILE_SHELL_PROPOSAL.md` section 7, Q1 to Q4, verbatim: *"Yes to all four defaults"*. Recorded as answered:

1. **Q1. The phone's PLAN tab becomes STORY**, holding TIME · JOURNEYS · CONFLICTS · NOTES, the desktop Story menu's own bands. The journey planner is STORY ▸ Journeys, and CIVIL ▸ Journeys opens it rather than a second planner.
2. **Q2. MORE becomes MENU**: the eight desktop menus row for row, in the same order and under the same names, plus Quick and Status. The PC menu bar itself is unchanged (owner, 2026-10-31: *"Leave the pc menu as is"*). Ruling DH Q9's *"a section in MORE"* for pinned commands now reads *a section in MENU*.
3. **Q3. The domain tab reads GENERATE while WORLD is the domain**, and CIVIL or CARTO otherwise. The domain fan and the sheet title name it WORLD · GENERATE.
4. **Q4. New World's AUTO-POPULATE block is on by default, with all four switches on**: settlements (factions and territories), routes, names and labels, and landmarks and points of interest. Each runs the shell's existing pass after the terrain is generated; routes are greyed, with their reason, while settlements are off.

Q5 to Q9 stay open with their stated defaults. This answers questions; it schedules nothing. When the milestones that build these land (MS-2, MS-4, MS-6 and MS-8), the documents that name today's phone tabs `MAP · GENERATE · PLAN · MORE` are corrected in the same change: `ANDROID_UI_SPEC.md` section 0.3 and `DESIGN_HANDOFF.md`. `design/dcc-environment-2026-08-31/spec/06-phone.md` is an imported design spec and stays verbatim.

## Ruling DU: the mobile shell's remaining defaults, Q5 to Q9, all taken (owner, 2026-10-31)

**One-shot, done:** the mobile shell's Q5 to Q9 defaults, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling DV: the mobile shell refactor starts with MS-1, and this pass is its documentation (owner, 2026-10-31)

**One-shot, done:** MS-1 started as documentation only; MS-1 is built (`MOBILE_SHELL_MS1_SPEC.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling DW: the assistant's action catalogue approved, AQ1 to AQ6 at their defaults, AC-0 first (owner, 2026-10-31)

Owner, on `ASSISTANT_ACTIONS_PROPOSAL.md`, verbatim, in two messages: *"Yes to all AQ defaults, start with AC-0"* and *"And I approve the design"*. The second came directly after the first, in the exchange about that proposal (including its `list_actions` browse-by-type addition), so it is recorded as approving that document's design. Recorded:

1. **The design is approved:**
   - progressive disclosure over one generated action catalogue;
   - four always-on tools (`list_actions` to browse by type, `search_actions`, `describe_action` for up to three actions, `propose_actions` by id) and a ~200-token capability map;
   - the scoped buttons as action packs, and pre-retrieval of actions;
   - execution only through the click paths, in one undo group, with Session mode checked;
   - a request-size guard.
2. **AQ1 to AQ6 take their defaults:**
   - AQ1: v1 kinds are query, view, select, setting, edit and window (open only). File actions (Save, Close, New world, Open, Export) are left out.
   - AQ2: actions that open a window open it and stop.
   - AQ3: a card may hold up to five actions applied as one undo step, never a destructive one among them.
   - AQ4: pre-retrieval of actions is on for local profiles if AC-0 shows a gain.
   - AQ5: Ruling DI P4 is not reopened: no native deferred loading; one behaviour everywhere.
   - AQ6: the design aims at the Local reference's 8 192 window, with the guard refusing below it and a warning for a 4k profile.
3. **AC-0 is the first milestone**: measure before building. AC-1 to AC-7 stay unscheduled.

This does not answer `archive/PC_SHELL_PROPOSAL.md`'s PQ1 to PQ9.

## Ruling DX: the menu questions: the phone follows the mockup, one label, no Alt+arrows in text, the card rows off the phone (owner, 2026-11-01)

**One-shot, done:** the menu questions (phone follows the mockup, one label, no Alt+arrows in text), built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling DY: every remaining shell and editor question answered: a modular Context panel, the planner in its own window, World renamed Records, notes opening in Write (owner, 2026-11-01)

The owner, on request (*"Prompt me the questions"*), answered every open question in four documents:
`archive/PC_SHELL_PROPOSAL.md` (PQ1–PQ9), `MOBILE_SHELL_PROPOSAL.md` (Q10–Q12), `MOBILE_SHELL_MS1_SPEC.md` (MQ-1–MQ-5) and
`VAULT_EDITOR_PROPOSAL.md` (VQ1–VQ7). The answers raised follow-ups, and those were asked too.

The questions were multiple choice. Below, a label in quotation marks is the option the owner picked, and *italics*
mark the owner's own text, verbatim and with its spelling. A judgement taken to make an answer buildable is labelled
as one; each is open to the owner.

**PC shell (`archive/PC_SHELL_PROPOSAL.md` §7)**

1. **PQ1, the Context panel: *"1, but it should be modular. Make suggestions for modules."*** Option 1 was
   "Desktop and tablet". The follow-up questions offered eleven modules. The owner answered "Tabs you arrange" and
   chose ten: History; Economy; Military; Faith, culture & relations; Territory; City layout; Here; Routes &
   journeys; Links; Recent & bookmarks. The eleventh, "Compare", was not chosen.
   - **The right dock becomes the Context panel on the desktop and the tablet.**
   - **What the owner chose:**
     - Each module is a tab; Inspect · Note · Ask is the default set.
     - `+` adds a module, and dragging reorders.
     - Any tab can open in its own window.
     - A module that does not fit the selected kind is hidden, not removed.
     - The arrangement is saved with the user's settings, never in the world file.
   - **Each module reuses a builder that already ships**, in the Place editor, the faction window, the right dock or
     the vault crate. The panel and the window are two hosts for one implementation.
   - **Judgements:**
     - Inspect cannot be removed, because it anchors the panel.
     - "Open in a window" is on the desktop only, because the tablet's windows are modal sheets (§3.11).
     - Ctrl+1/2/3 stay on Inspect, Note and Ask whatever the order. Added modules have no default key.
     - Window ▸ Context panel lists the modules as check rows, so each has a menu path and its key can be rebound.
       These rows are not on the phone.
   - **With Compare not chosen,** flow F8's pin and banner remain the way to compare two subjects.
   - **Bookmarks: "In the world file".** Asked the same day, after the mockup was built, because the Recent &
     bookmarks module needed a home for them.
     - Bookmarks are saved inside the world file, as a new optional slot in the project `.zip`, beside PQ5's saved
       conversation.
     - The recent list stays session-only.
2. **PQ2: "Approve it".** The strip in every domain is the design for `archive/GUI_GAP_REGISTER.md` CV-24. The wait the owner
   set on 2026-09-03 is over: CV-24 can be built, as PC-3.
3. **PQ3: "Yes, those five".**
   - Five windows stop blocking the map and follow the selection until pinned: the faction roster, the Place editor,
     the City viewer, Conflicts and Saved journeys.
   - These stay modal: the Data manager, the Asset library, New world, Export, Open project and the file dialogs.
4. **PQ4: *"Planner should open in a separate window that doesn't block the map (that way a user could put it on a
   second screen for example)"*.** This replaces the default that was asked, which put the planner in a wide
   workspace beside the map.
   - **On the desktop the planner opens in its own non-blocking window**, one of §3.6's. The map stays visible and
     takes clicks, and the selection still feeds Start here, Add as stop and End here.
   - **This moves work earlier.** `POPOUT_WINDOWS_SCOPE.md` found that the planner is not a window today: it swaps
     the main view, so popping it out was a re-hosting job. PC-8 now does that re-hosting.
   - **The second screen comes through Ruling DK's per-window Pop out button**, which makes the window native (DK Q2).
     An embedded window cannot leave the main window, so that use waits for PW's planner step. DK Q5 already keeps
     the map live while the planner is native.
   - **DK's order is unchanged:** the roster, then the other civilisation windows, then the planner. The first two
     already pop out (PW-2, PW-3), so the planner's PW-4 is next. PC-8 and PW-4 re-host the same view and are best
     done as one change.
   - **The tablet and the phone are unchanged.**
5. **PQ5: *"1, but the user should have the option to save it. Default off, prompted at first use."*** Option 1 was
   "One per session". The follow-up's answer was "Inside the world file".
   - **The conversation:** one per session, cleared only by New.
   - **The preference:** "Save the assistant conversation with the world". It is off by default.
   - **The first-use prompt:** the assistant's first use asks the question once. It says that the conversation then
     travels inside the world file when the file is shared.
   - **When on:** the conversation is saved in the world file, as a new optional slot in the project `.zip`, and
     restored when the world opens.
   - **Save format:** this changes it. `SAVEFILE_COMPAT.md` gains the slot when it is built, not before.
   - **The assistant's security bars still hold:**
     - the key is never in a save, a log or an export (`LLM_ASSISTANT_SCOPE.md`);
     - private notes are never offered to Ask (Ruling DP).
6. **PQ6: "Rename to 'Records'".** The default was to keep "World". The answer reopens Ruling CK Q3, which named the
   renamed Data menu "World". The follow-ups' answers: "File, after New world…" for Generate world, and "File · World
   · Records · Story" for the narrow tablet.
   - **The World menu is now Records** on the desktop, and on a tablet 1 180 dp wide or more.
   - **Generate world (Ctrl+R) moves to File, right after New world…,** on every form factor, the phone's MENU
     included.
   - **A touch tablet narrower than 1 180 dp shows four menus: File · World · Records · Story.**
     - World keeps only the WORLD domain's rows: Generate world, Reset generation parameters, Reset one stage,
       Pipeline / Sculpt, and Seed & size…. That is what "World" means in the domain tab.
     - Records is the desktop's Records menu.
     - This reopens Ruling CK Q2, which merged Data's rows into the tablet's World menu below its pipeline rows. It
       also amends Ruling DU's Q7, which kept the shipped bar `☰ · File · World · Story` below 1 180 dp.
     - The option said the fourth menu adds about 80 dp to a bar that can be 600 dp wide, and that this was not
       measured. Measuring it is a bar for the build.
   - **Judgement:** on that bar File leaves out Generate world, because World holds it. One row per command per bar.
   - **Search keeps the old name.** `command_index.gd` `EXTRAS` gains a pointer row titled **"Records (was World)"**,
     beside Ruling DX's "Run pipeline" alias, which now points to File.
     - *Corrected the same day by the drafts:* an alias titled plain "World" would never show. Window ▸ Workspace ▸
       World is a live row with that exact title. Draft `07_command_index.gd` adds a rule to `command_index.gd::build`
       that skips an alias while a menu row has the same title (`_has_menu_title()`, new in that draft; the shipped
       `build()` appends every extra).
7. **PQ7: "Both, one shared state".** The simulator keeps both entry points: the Place editor's Timeline tab and
   CIVIL ▸ Timeline's Simulate, over one state. Nothing is deleted.
8. **PQ8: "Yes, all of them".** The new keys are taken:
   - Ctrl+R; Ctrl+1/2/3; Ctrl+J; Ctrl+Shift+F; Ctrl+Shift+V;
   - Alt+←/→, inert while typing (Ruling DX PQ12).
9. **PQ9: "Quick fields only".** Inspect's edit mode holds name, class, faction and fortified. The Place editor keeps
   its six tabs and follows the selection.

**Mobile shell (`MOBILE_SHELL_PROPOSAL.md`)**

10. **Q10: "Side drawer on a grip".** The phone's quick pins move from the MAP sheet's row to a drawer opened from a
    grip. MENU keeps its Quick section.
11. **Q11: "Away from the dominant hand".** The grip sits on the left by default and flips with Preferences ▸
    Handedness.
12. **Q12: "Yes, as shipped".** The tablet keeps three things as shipped:
    - the quick bar's cluster;
    - the cartwheel on a 500 ms hold;
    - the cartwheel's dock of four.

**MS-1 (`MOBILE_SHELL_MS1_SPEC.md` §8)**

13. **MQ-1: "Width: under 600 dp = phone".** This is option (c), the recommendation:
    - under 600 dp wide is a phone;
    - under 500 dp tall in landscape is a phone landscape;
    - everything else is a tablet.

    It lands with MS-7's floating docks. MS-1 ships today's rule and moves no device.
14. **MQ-2: "Accept DPI ÷ 160".** This applies only if S0 finds no way to read the platform density from GDScript.
    The measured change is recorded in `DECISIONS.md`.
15. **MQ-3: "Keep as today".** Until MS-2 to MS-6, phones narrower than 412 dp keep the 412-unit layout shrunk to
    fit, and UI scale stays off on phones.
16. **MQ-4: "No".** The PC gets no UI scale setting and keeps its own density sets. The question noted that its
    original default had cited *"Leave the pc menu as is"*, and that the later PC refactor request overtook that
    reason. The owner's answer stands on its own.
17. **MQ-5: "Re-present in place".** The default was close and rebuild.
    - When the layout changes class, every open window stays open and is re-presented in the new layout. Nothing is
      freed.
    - Each of the 28 files that call `phone_present()` gets a re-present path. This enlarges S4.
    - The spec's quiescence rule is unchanged: a swap still waits for held input.

**Vault editor (`VAULT_EDITOR_PROPOSAL.md` §8)**

18. **VQ1: *"1, but keep an undo that reverts untill the opened state. This should be session only."*** Option 1 was
    "Yes, autosave". The follow-up's answer was "First open this session".
    - **Autosave:** about a second after typing stops, and on leaving the note. Ctrl/Cmd+S saves at once.
    - **Outside edits:** a change made outside Cartalith raises the conflict banner and is never overwritten.
    - **The undo:** each note keeps a session undo history. It reaches back to the note as it was **the first time it
      was opened since Cartalith started**. Closing and reopening the note does not move that point, and quitting
      clears it. None of it is written to disk.
    - **A revert** goes through the same hash guard as a save.
19. **VQ2: "Yes, offer to create".** Following an unresolved link offers to create the note with a template choice,
    never silently.
20. **VQ3: "Yes, after the count".** A rename rewrites links in other notes after saying how many will change.
21. **VQ4: "Open in Write".** The default was Preview.
    - **A note opens in Write**, with Preview a toggle (Ctrl/Cmd+E), as today.
    - **Following a link in Write:** Ctrl/Cmd-click with a pointer; on touch, the `Open ›` chip, which shows when the
      caret sits in a link.
    - **Judgement:** the Context panel's Note tab is the same editor in a narrower frame (`archive/PC_SHELL_PROPOSAL.md` §3.4),
      so it opens in Write too.
22. **VQ5: "Yes, ⌖ and its template".** A link to a world entity with no note shows ⌖ and, when followed, offers that
    kind's template and Centre on map.
23. **VQ6: "Revert, ask first".** Cancel becomes "Revert to opened…". It says what will be lost and asks, and the
    revert is one undo step.
24. **VQ7: "Yes, 12 000".** The question's list of capped lists was not exact. It named browse, the link picker, the
    index and search. Search is not one of them, and three caps were missing. Read at the symbols in `vault_window.gd`,
    the caps are:
    - **four `vault_list_files(2000)` calls:**
      - the connection header's note count (`_build_connection_header`);
      - the Browse list (`_build_browse`);
      - the link picker (`_build_editor_pane`);
      - the folder tree (`_refresh_browse_tree`);
    - **the index's own `vault_refresh_backlinks(2000)`** (`_build_index`);
    - **the default of 2000** in `engine_bridge.gd::vault_list_files`.

    All of them take the crate's `LIST_CAP` (12 000) instead of a number of their own. The corrected list does not
    change the answer.

**Consequences:**
- Each document marks its questions answered and carries the changes above.
- The mockup and the GDScript drafts follow the answers.
- `OUTSTANDING_WORK.md` and `STATUS.md` are updated.

Nothing is built by this ruling. No open question remains in those four documents.

## Ruling DZ: the tool-options bar holds tool settings only; Generate, New seed, Center landmasses and Bake leave it (owner, 2026-11-01)

The owner, verbatim, while reviewing the desktop mockup: *"The buttons in the top rail new seed, generate and bake can
be removed. Please see to only keep the paint/sculpt brush settings here."*

The owner was then asked what the bar should hold for every other tool, and chose "Tool settings only".

Recorded:
1. **The tool-options bar holds the armed tool's settings and nothing else.**
   - For sculpt and paint, that is brush size, strength and mode.
   - Each other tool keeps its own settings: Measure, Way, Route, Territory, Settlement, Icon, Label and Conflict.
   - *Judgement:* a tool's **Commit** and **Discard** stay. They finish that tool's own draft, and
     `DCC_SHELL_SPEC.md` §4 lays the row out as "context label → parameters → spacer → commit/discard".
2. **With no tool armed, the bar shows only the context name and a one-line hint.** For example, "GENERATE · WORLD"
   and "Click selects · right-click opens the card · Q opens the cartwheel". The hint's wording is a judgement.
3. **What leaves the bar, and where each item stays** (`MISTAKES.md`, "Delete a surface"):
   - **Generate world:** the WORLD dock, File ▸ Generate world (Ctrl+R) and, on the narrow touch tablet, World ▸
     Generate world.
   - **New seed and Center landmasses:** the WORLD dock's RUN section.
   - **Bake ALL & finalize:** the WORLD dock's Finalize foot. The bar's copy only ever pressed that button.
   - **The "generating…" readout:** the busy overlay and the status bar's `pass` cell, which the same handler
     already writes.
4. **The quick bar's pins at the bar's right end stay.**
5. **The journey planner's bar row moves into the planner's window** (Ruling DY, PQ4), with PC-8. That row is the
   journey picker, a carriage readout, and re-route…, save journey and export table.
6. **The phone is unchanged:** its tool strip appears only while a tool is armed, and then holds that tool's
   settings.

**Consequences:**
- `archive/PC_SHELL_PROPOSAL.md` gains §3.12 and milestone PC-11.
- `DCC_SHELL_SPEC.md` §4 carries a note: an owner decision is newer than a canvas.
- Draft `archive/drafts/pc-shell/11_tool_options_bar.gd` holds the change, and two probes change with it.
- The mockup follows.

Nothing is built by this ruling.

## Ruling EA: the backlog's open decisions, worked through: religion, geology, rock drafts, story extras (owner, 2026-11-01)

The owner asked to work through the decisions `OUTSTANDING_WORK.md` §4 says are owed (*"Let's work trough the
decisions, prompt me and think your questions trough"*).

Before each question was put, its premise was re-checked at the symbols and against every ruling up to DZ. A label in
quotation marks is the option the owner picked. The questions are numbered as §4 numbers them.

**Not asked, because already answered.** Item 7's follow-up, *"the default age slider makes every arc/rift volcano
young"*, was answered by Ruling CX item 2 (re-spread volcano ages, about 500 ka at the dormant boundary).
- It is built: `cartalith_terrain::volcano_attr::respread_age_years`.
- It was measured on the five census worlds (`STATUS.md`, 2026-10-24).
- §4 had not been re-checked after Ruling CV, so it still listed the item.

**Religion expansion (`FH_R2_PLAN.md` §9; item 1)**
1. **Q5, belief determinism for S3b: "Your saved simulation".**
   - **What is saved:** the belief state is saved with the project, as a new optional save slot.
   - **What S3b reads:** when S3b (R2-5) is built, it reads that state. A world nobody simulated falls back to the
     ruler's faith, as towns read it today (`urban_bridge.rs::town_faith`).
   - **What does not change:** fresh worlds.
   - **What it does not schedule:** this answer does not schedule S3b. R2-5 still needs the go-ahead that Ruling CY
     withheld, and its deity-siting part needs S5.
   - **Premise checked:** belief is not saved today (`project_bridge.rs` restores `belief: Vec::new()`), so a run
     made in the simulator is lost on reload.
2. **Q8, the fixed list: "Yes, and add an S7 row".**
   - The built list is confirmed: `roster::CIV_RELIGIONS`, 15 entries, `none` included. A custom religion counts in
     its base faith's share of the spread.
   - World-instanced religions and schisms (S7) become their own unscheduled `OUTSTANDING_WORK.md` row.
   - Until S7, two custom variants of the same base faith count as one faith in the spread.
3. **The R2-1 seven's derived type words: "Confirm all".**
   - **Organized:** The One God, The Revealed Law, The Middle Path and The Divine Throne.
   - **Cult:** The Mysteries.
   - **Folk:** Spirit Ways.
   - **None, shown as a dash:** The Covenant.

   These are display only (`religion_profile::RELIGION_PROFILES`, read by `civ_religion_vocabulary`).
4. **M2's cost bar: "Accept; re-measure the bar".**
   - **The breach:** 2.4× on the 1 024-wide world, 0.75 ms (0.72..0.79) against 0.30 ms (0.30..0.33) per 100 years
     (`STATUS.md`, 2026-10-18), against a 2× bar. It is accepted.
   - **Why it is acceptable:** the run happens only on demand, never during generation.
   - **The new bar:** the cost is re-measured on today's tree, because the recorded figure predates R2-3 and R2-6.
     The result is recorded as the new bar, disclosed as set after the result. The precedent is Ruling CA's GF-11
     cost bar.

**Geology (items 2 and 3)**
5. **GF-9, when to switch the geology processes on: "Re-measure, switch on what passes".**
   - **What is re-measured:** every switch-on bar, with frames, on today's app worlds. That is twice: for the
     processes alone, and for the processes plus rock-aware construction.
   - **What is switched on:** whatever passes, under Ruling BO. The rest is reported.
   - **Why re-measure:** the readings on file are from 2026-10-12/13 worlds, re-baselined six times since (Rulings CM,
     CO, CU/CV, CX, DB, DJ).
   - **Ruling CP's route A** applies to what is switched on.
6. **GF-8, unfinished Rock drafts: "Tie it to the switch-on".**
   - Saving Rock drafts is built as part of the GF-9 switch-on, and dropped if the switch-on never comes.
   - **Premise checked:** `WorldGen::rock_paint_gate` refuses while `geology_processes` is off. That is the app
     default (`params::defaults()`), so no user can make a Rock draft today.

**Story menus (item 4)**
7. **`STORY_MENUS_PROPOSAL.md` §8's later rows: "None for now".** All four stay unscheduled:
   - a per-item DM-only mark;
   - free timeline events;
   - print and VTT writers;
   - a CIVIL ▸ Settlements rail node.

   **Recorded with it:** the Player map export still includes a secret place whenever its layer is on, because
   nothing marks a place DM-only. Free events can already be written as chronos lines in a place's note (Ruling AM).

**Planner and rivers (items 5 and 6)**
8. **The credited-edge reading: "Keep it centred".**
   - `road_edge_map_path` keeps the exact inverse, `round(cx/sc)`, of the router's `round(px*sc)`
     (`routing_grid_scale`). The band `jp_road_cells` credits stays centred on the road.
   - This is recorded as a deliberate divergence from the reference's `(cx+0.5)/sc`, and the §3.1 row closes.
   - **Premise checked:** in v2.11 that reading belongs to `buildRoadsOp`.
     - The reference retired that tool's only UI at v0.64, and its zip loader sets `roads=null`.
     - The port's road edges come from its own road network (`CivData::road_edges`), which the reference never
       stores.
     - So adopting the reference reading would have copied a drawing offset that becomes a one-cell error once
       rounded.
9. **River navigability and the river-mouth delta gate: "Keep both".**
   - **Navigability:** a river is navigable from Strahler order 3 (`river_class.rs::NAVIGABLE_ORDER`), with no
     discharge gate (River Transport's question 4 at its default).
   - **Delta fans:** they keep `river_delta.rs`'s order-and-discharge rule (`MIN_ORDER` 3 and `MIN_DISCHARGE_FRAC`).
   - **The measurement behind it,** taken after fix F1 (`archive/RIVER_GATE_MEASUREMENTS.md`):
     - a discharge OR would take navigable cells from 73 737 to 159 641 at 512×328;
     - only 271 cells of high-discharge river are still below order 3;
     - discharge alone would add 1 246 to 1 977 small fans per map shape, pooled over that shape's twelve seeds, and 105
       on the owner's world.
       - *Corrected the same day:* the question put to the owner said "about 1 200 to 2 000 small fans per world". The
         figures are per shape, pooled over twelve seeds, not per world.
       - The answer's direction holds: discharge alone would mostly add fans on small order-1–2 streams.
   - **Rows to close:** the rivers-in-map row and the River Transport row stop reading "awaiting the owner".
   - **Not measured:** `archive/RIVER_GATE_MEASUREMENTS.md`'s "what would move" table misses a third reader of
     `NAVIGABLE_ORDER`, `landmark.rs::pool_portage`. With no change made, nothing moves.
10. **The `stage_overrides` re-chunk point: "Detect, drop and tell me".**
    - **The problem:** a saved journey's per-leg overrides are keyed by stage number (`project_bridge.rs`,
      `journey_planner_view.gd::_stage_overrides`). The port-only river legs are rebuilt from the current heights
      (`story_bridge::jp_world_parts`), so after a regenerate, a sculpt or an engine change, an override can apply
      to a different leg.
    - **The fix:**
      - each override saves a small fingerprint of the leg it was set on, as an optional additive save field;
      - an override whose leg no longer matches is dropped, with a notice naming it;
      - nothing is ever applied to a different leg.
    - **What it costs:** small. `SAVEFILE_COMPAT.md` gains the field when it is built.

**Pop-out windows (`POPOUT_WINDOWS_SCOPE.md` §11 finding 5; from the "Open after 2026-10-26" list)**
11. **Dialogs a pop-out spawns: "Yes, same monitor".**
    - **What changes:** a confirmation or picker opens on the screen of the window that asked. Where it would not fit
      inside that window (finding 6: a native window's popups are embedded and clipped), it opens as its own window
      on that screen, through the existing `opener_screen`/`centred_in` helpers.
    - **The sites, found by grep:**
      - five `DccWidgets.confirm(app` calls (the roster, the Place editor twice, the Vault twice);
      - the Vault's compare and write-preview dialogs;
      - the assistant's consent card (`LlmConsent.present(app`);
      - the Vault's folder chooser.
    - **Not affected:** the planner spawns none.
    - **What it costs:** small. GDScript only, plus a probe.

**3D, colour paint and EF-9 (§4 items 8 to 10; they had run on their defaults)**
12. **3D Q3, shading once terrain shows (3D-4): "Lit, map shading a toggle away".** 3D-4 shows frames of both.
13. **3D Q5, phones: "Let the speed check decide".**
    - The capability gate, built in 3D-1 after 3D-0's measurement, offers 3D on a phone only where the device measures
      smooth enough.
    - It is calibrated on the OnePlus 6T in the owner's device pass. The 6T has not been measured in 3D yet.
14. **3D, the rest: "Keep all, add the slider row".**
    - **Confirmed at their defaults:**
      - Q1 (the display mesh from the raster's tiles) and Q2 (`gl_compatibility`), both already in `DECISIONS.md` §4a;
      - Q6 (overlays in 3D-6);
      - Q7 (read-only tools in 3D, brushes later);
      - Q8 (rivers painted into the colour);
      - Q9 (enter top-down, then tilt).
    - **3D-1's two departures stand:**
      - `Window ▸ 3D view` is the menu home; the approved PC menus keep it there.
      - The 3D/2D pill is on the phone only. That is interim: the approved mobile shell moves it into the phone's MAP
        view row.
    - **New row:** a live height-exaggeration slider, which Ruling CT left unbuilt, becomes a small backlog row.
15. **Colour paint (`COLOUR_PAINT_SCOPE.md` §17): "Confirm as built".**
    - **Ruling CS item 2's "use paint layers" is satisfied** by the named layers, as built (`PaintLayers`): order,
      visibility, lock, rename, per-layer clear and delete, up to `MAX_LAYERS` 32.
    - **Lava, Embers and the two glows keep opening on Replace.** On the Colour blend a lava crust would take the
      ground's lightness.
    - **Confirmed as shipped:**
      - Q2: saved looks carry no paint;
      - Q3: exports include paint;
      - Q4: land-only per mark;
      - Q5: paint keeps its kilometres when the map changes size (the notice half is not built);
      - Q7: the lava defaults.
    - **Q7's premise corrected:** cooling along a stroke ships at **0.0** (`colour_paint_tool.gd::heat_along`), not the
      0.6 that §17 and `OUTSTANDING_WORK.md` quoted. The 0.6 came from the CP-1M cost benchmark.
    - **Q6 dropped:** the long-press it waited on was settled by Ruling AX F1 on 2026-09-26.
16. **EF-9 on the Performance tier: "Keep it off on Performance".**
    - 'Performance' stays the cheap tier for good: `lod_worker.rs::budget_for_tier`, `ef9_refine` false there.
    - **Premise corrected:** phones start on Quality, not on Performance. A saved project restores the tier it was saved
      on (`project_bridge.rs`), so a phone runs Performance only if someone chose it.
      - `WorldGen` starts on Quality on every device (`quality: QualityTier::Quality`), and
        `recommended_quality_tier` is applied nowhere. So the 6T already runs EF-9.
      - The 6T timing in the owner's device pass is pointed at Quality.
      - The recorded cost is desktop-only: +0.9 to +1.2 ms per frame.

**Consequences:**
- `OUTSTANDING_WORK.md` §4 and §3.1 are refreshed against this ruling.
- The answered rows close or become build rows: S7, the cost re-measure, GF-9's re-measure, the override fingerprint,
  the pop-out dialogs and the exaggeration slider.
- The owning documents mark their questions answered: `FH_R2_PLAN.md`, `GEOLOGY_FIRST_SCOPE.md`,
  `STORY_MENUS_PROPOSAL.md`, `archive/RIVER_GATE_MEASUREMENTS.md`, `POPOUT_WINDOWS_SCOPE.md`, `3D_VIEWPORT_SCOPE.md` and
  `COLOUR_PAINT_SCOPE.md`.

Nothing is built by this ruling.

## Ruling EB: the phone map's control row (DS-13) and Ruling EA's three small designs: the owner's answers (owner, 2026-11-01)

**One-shot, done:** the phone map's control row (DS-13) and Ruling EA's three small designs, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling EC: touch panning (DS13-Q1/Q2), and the HTML working copy's next versions: features, the toll fix, corners, slider preview (owner, 2026-11-01)

The owner asked to be prompted for the open questions. Two sets were put, each premise checked at its symbol first. A
label in quotation marks is the option the owner picked; every answer took the recommended option.

**Touch panning** (`MOBILE_SHELL_PROPOSAL.md` §2.5; the research is `archive/MAP_INTERACTION_RESEARCH.md`). This answers
Ruling EB item 1. It binds the Godot shell and the HTML working copy alike.
1. **DS13-Q1: "Only with drawing tools".** ✋ appears on the control row only while a drawing tool is armed (sculpt,
   paint, territory, way and the like), and gives the finger back to panning.
2. **DS13-Q2: "Yes, drag pans".** With a tap-only tool armed (Inspect, Measure, Settlement, Label, Icon, Route), a
   one-finger drag past the touch slop pans the map. A tap still selects or places, and a hold still opens the card.
   The shipped Godot build pans one finger only while ✋ is latched, so this is a build row, and
   `phone_menu.gd::GESTURES`'s "Drag — Pans the map" claim becomes true when it lands.
3. **Stray strokes: "Yes, ignore it".** Once two fingers have been down, nothing more of that touch reaches a drawing
   tool (Krita's fix for the same defect, `archive/MAP_INTERACTION_RESEARCH.md` §4).
4. **Thumb zoom with a drawing or placing tool: "Off unless ✋ is on".** With such a tool armed, a tap acts at once,
   and double-tap and thumb zoom work only while ✋ is on. ✋ has one meaning: the finger moves the map.

**The HTML working copy** (`html/`; the owner's earlier request: *"can you check and improve the visuals and
performance of the html? Maybe even upgrade some features based of the godot version"*). The premises come from the
2026-11-01 audits of v2.72, re-checked against v2.73.

5. **Features to port, all four offered:**
   - Export map image: a standalone PNG. Today the rendered image goes only inside the project .zip
     (`bakeSingle`'s one caller).
   - Find runs commands: the search box also runs any menu command by name.
   - Relations and history: fill "Diplomatic relations — not yet implemented", and add a settlement's holders by
     recorded year.
   - The Measure tool: distance, bearing, area, radius, cross-section and height difference. It comes after stage 2,
     because it must work by touch.
6. **The planner's toll bug: "Apply Godot's fix".** `_jpClaimedAt` tests `civTerritory[…] >= 0`, so every cell, the sea
   included, reads as claimed. The per-frontier toll (`JP_COST_TOLL_PER_BORDER` 6) never fires. Godot's
   `cartalith-civ::jp_claimed_at` uses `> 0`.
   - **The fix changes planner results**, measured by the audit on two seeds: tolls appear, and the infrastructure
     tier changes on 12 of 77 and 41 of 84 stages.
   - **Two consequences come with it:** unclaimed land reads "Ruined Region", and stages over water lose the
     claimed-land floor.
   - **Unaffected:** world generation.
   - **Disclosure:** the version's changelog states the change.
7. **Corners: "Rounded, as the design".**
   - Controls take the design's radii, about 10–16 px on buttons, inputs, chips and pins. Panels and bands stay square.
   - This replaces v2.23's `*{border-radius:0 !important}`. The newer design wins, and the Godot theme already rounds
     controls (`dcc_theme.gd`, `btn_radius`).
8. **Slider drag: "Preview while dragging".**
   - While a look slider is dragged, the map renders a half-resolution preview, and it renders exactly on release.
   - The audit measured 0.7–1 s per step at the 1 024 grid and 2.6–4.3 s at 2 048, on a loaded shared machine.
   - The preview is never cached, saved, exported or baked, so the exact render, and what `hash_gen1` hashes, stays
     byte-identical.

**Consequences:** `MOBILE_SHELL_PROPOSAL.md` §2.5 marks DS13-Q1 and Q2 answered. The HTML's next versions carry items
5–8, with the audits' performance and visual fixes. The HTML's v2.73 already builds items 1–4 as its defaults. Nothing
in `cartalith-native/` is built by this ruling.

## Ruling ED: the stylus and haptics on the OnePlus Pad 3: the device, the VIBRATE permission, the input plugin and the pen's own motor (owner, 2026-11-02)

**Superseded** by Ruling EE (2026-11-02), then Ruling EK (2026-11-09) for the pen plugin. Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling EE: the stylus is standard input only — pressure and touch; no haptics, no root, no plugin, no pen SDK (owner, 2026-11-02)

> Partly superseded: the "no Kotlin plugin, no BLE" clause by Ruling EK (a read-only Stylo 2 plugin).

The owner researched the pen's own haptics and settled the scope: *"we're not going into restricted area anymore. I
did some research and it's impossible. So standard stylus input with pressure and touch is what it is."*

This supersedes the parts of Ruling ED that looked past standard input:

- **Off:** the haptic feedback (SH-7, SH-8, SH-12), the Bluetooth pen-motor experiment (Ruling ED Q13), and the open
  Magisk/root module route. The app will not root a device, force-grant a protected permission, bind to OnePlus's
  private pen service, or ship a pen-motor driver.
- **Off too:** the Kotlin input plugin (SH-10) with its Gradle build (Ruling ED Q9), and anything else that reaches
  beyond what Godot already delivers. "Standard" is the pointer input the engine passes today: pressure, tilt, hover
  and touch.
- **Kept:** SH-1's VIBRATE permission already landed in `export_presets.cfg` and stays. It is for the OnePlus 6T and
  any device that has a motor; it is moot on the Pad 3, which has no vibrator (Ruling ED).
- **The active work:** the standard stylus-input milestones — SH-2 (input hygiene within standard settings), SH-3 (pen
  draws, finger pans, with a palm rule; Ruling EC), SH-4 (the pressure curve, GDScript only, engine law unchanged),
  SH-5 (tilt to the brush: the GDScript toggle, and the Rust `paint_stroke_options` field as its own parity-gated
  change — still standard input), SH-6 (the hover cursor's inner ring), and SH-9 (the stylus tester). Built as GDScript
  drafts in `archive/drafts/stylus-input/`.

The restricted area is not pursued, researched further, or documented as a route.

## Ruling EF: the HTML working copy's order — fixes and feature ports first, then stage 3 (owner, 2026-11-02)

Asked whether stage 3 or the audit fixes and the Godot feature ports came next, the owner answered: *"Fixes and
feature ports first then stage 3."* This answers Q1 of the version plan written from the 2026-11-01 audits of v2.72
(`html/audits/v2.72-2026-11-01/PLAN.md`), whose recommendation put the four ports after stage 3; the owner's order
puts them before it.

**The order.** Each is one new `Cartalith v2.NN DCC test.html`, its number confirmed free in Cartalith_RC when its
lane starts (RC's newest is v2.71 as of 2026-11-02):
1. **v2.74, the fix pass and the design alignment.** The plan's §5 (the Sun slider's cache key, the Settlements rows,
   Credits under Settings, the contrast and native-control fixes, the clippings, the boot render behind the start
   card, the shell's resize cost), with Ruling EC item 6 (the toll fix) and item 7 (rounded corners), and the plan's
   §8 items that follow an existing ruling or the drawing (V24's washed on-state, V25, V29, V30).
2. **v2.75, the speed pass.** The plan's §6 (generate: the routing-surface cache, the flood seeding, stage progress,
   the civ edge-cost table) and §7 (the zoom, LOD, slider, brush and render-tail costs), with Ruling EC item 8 (the
   half-resolution slider preview). `hash_gen1` stays ALL IDENTICAL.
3. **v2.76, the first ports** (Ruling EC item 5): Export map image, Find runs commands, faction relations and a
   settlement's political history.
4. **v2.77, the Measure tool** (Ruling EC item 5), on v2.73's touch layer.
5. **Then stage 3**: the Context panel's modules, the selection history and the planner window, with the map card's
   two journey verbs (F07).

**The plan's other questions are unanswered and take its stated defaults** — these are defaults, not rulings, and an
answer replaces any of them: Q3, the light accent `#8b550d`; Q5, the washed on-state, keeping a fill only for
tool-mode segments; Q6, the place popup's dark palette unchanged (its light theme is fixed either way); Q7 and Q8, no
change to icons, fonts or the status-bar chips; Q9, the darker box behind the scale bar and legend; Q10(a)–(c) and
(e), each built and shown to the owner; Q11, the view still resets on a domain switch; Q13(a), the port's CV-26
relation weights, labelled as its judgement, without FH-R2's religion extension; Q13(b)–(d) and Q14, nothing built.

## Ruling EG: tablets under 900 dp of shortest width use the phone GUI, sized by density (owner, 2026-11-07)

MS-1 measured an 11-inch tablet at density 2: the desktop-parity shell leaves its map 346 dp wide beside two 400 dp
docks (`MOBILE_SHELL_MS1_SPEC.md` B3, measured 2026-11-07). The owner answered: *"On 11" tablet we might just use the
phone gui"*. Then, on how the phone GUI is sized there: *"Agreed on the density to prevent the blow up"*.

1. **The line.** The owner's 900 dp shortest-width line (`design/dcc-environment-2026-08-31/BUILD_ANSWERS.md` §2.3,
   `MOBILE_SHELL_MS1_SPEC.md` §2.2) is now a ruling. Below 900 dp of shortest width a touch window gets the phone
   shell, **at every aspect ratio**. The code applies the line only below aspect 0.6 today (`_is_tablet_sized()` sits
   after the aspect test), so a 16:10 or 4:3 tablet under 900 dp is wrongly a tablet. That gate is the change.
   At 900 dp and above, the tablet shell stays as built.
2. **Density, not the short side.** On such a tablet the phone GUI is sized in dp from the display density, never by
   the short side ÷ 412. A 2 400 px short side would give 5.8 by that rule, against a density of 2, and blow every
   phone surface up nearly threefold. This is the multiplier MS-1 S2 already ships for phones,
   `_phone_scale = min(density × ui_scale, short_px ÷ 412)`, at least 1. The extra room is then left empty or used by
   the phone layout's own dp-native reflow (MS-2 to MS-6). It is never filled by magnification.
3. **What it moves.** The class can now change on one device: a tablet near 900 dp crosses the line when it rotates
   or is split-screened. So S4 (a class change without a restart, `MOBILE_SHELL_MS1_SPEC.md` §3.5) is no longer an
   edge case on tablets, and MS-7 (the tablet docking rule) is measured above 900 dp only. The S4.0 inventory
   (`cartalith-native/docs/evidence/ms1-2026-11-07/S4_INVENTORY.md`) carries the consequences.

It changes no generated output and no save.

**Addendum, 2026-11-08: the owner's answer to Q-S4-1.** Asked whether Ruling EG's 900 dp shortest-width line or Ruling
DY MQ-1 (c)'s 600 dp width line decides phone versus tablet (`S4_INVENTORY.md` X8), the owner answered: *"At 11" and
900dp shortline just use the phone gui. (adapted/scaled according. But it's only sensible at this size)"*.

- **EG's line decides.** Below 900 dp of shortest width a touch window uses the phone GUI. DY MQ-1 (c)'s width classes
  stay as layout classes *inside* the tablet shell, for MS-7, and never choose between phone and tablet.
- **Adapted, not blown up.** On such a tablet the phone GUI is adapted and scaled to the screen, by density as item 2
  says, never by short side ÷ 412.
- **Only at this size.** The owner limits this to the band just under the line, an 11-inch tablet being the case in
  point. It is not a licence to stretch the phone GUI over larger screens. At 900 dp and above, the tablet shell stays.
- **Correction to item 3.** Rotation does not cross a shortest-width line, because min(width, height) is the same either
  way (found by the S4.0 inventory). What crosses it is split screen, a freeform window, a fold, Display size or UI
  scale. S4 is still needed on tablets for those.

## Ruling EH: the phone's GENERATE column retires; Landmark types moves to a window; CQ-8's three extensions are built (owner, 2026-11-08)

Three answers, given together:

1. **Retire the phone's GENERATE column.** MS-3 kept it (`82234124`), because its touch tuning was set on glass and
   many probes pin it, and added an ALL segment that mounts the full WORLD dock. The owner chose the proposal's
   form: the WORLD sheet becomes the dock's own categories (Generate, Planet, Geology, Hydrology, Climate, Ecology,
   World data, Terrain, Biomes), and the parallel GENERATE column is removed. The `MISTAKES.md` "Delete a surface"
   row applies in full. Every route into the column, and every function only it reaches, gets a new home proven by
   real taps before it goes; the probes that pin it are re-pointed or retired with that proof. Its glass-set touch
   figures are re-measured on the 6T, not assumed to carry over.
2. **Assets ▸ Landmark types moves to a window.** It was the last three-level menu path (finding M7; `5c1d178f`
   flattened the other four). Its roughly 49 type rows are read-only engine state whose per-family ids collide in
   one popup. The submenu tree is replaced by one `Landmark types…` row that opens a browsable list window. Nothing it
   shows may be lost. The phone MENU follows through MS-4's generated walk, so `_ms4_probe`'s computed count moves.
3. **CQ-8: all three extensions are built** (`CUSTOM_QUICK_BAR_SCOPE.md` Q1, Q8, Q10):
   - **Per-domain visibility.** There is still one global pin list, and each pin may be shown only in chosen domains
     (WORLD, CIVIL, CARTO).
   - **Toggle pins.** Check and radio rows (layers, autosave, theme) can be pinned as chips that show their live
     on or off state, read from the command's own state source, never a mirrored copy.
   - **Pin tools.** A tool (Measure, Region…) can be pinned as well as menu commands. It arms through the palette's
     own path, never a second Measure implementation.

None of this changes generated output or the save format. The quick-bar pins stay per-user (`[quick_bar]`), out of
world saves.

## Ruling EI: an unnamed landmark is linked by its type and nearest place (owner, 2026-11-08)

**One-shot, done:** an unnamed landmark linked by its type and nearest place, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling EJ: the phone's per-tool option bars stay; arming drops the sheet only from the map (owner, 2026-11-09)

Two answers on MS-5's tool strip (`c302a4ed`):

1. **The per-tool option bars stay as the full options.** The strip shows a tool's common chips and Commit / Discard.
   Tapping the tool chip still opens the full option bar. Nothing is deleted.
2. **Arming drops the sheet to peek only when the tool was armed from the map** (the fan, the strip or the context
   card). Arming from the dock keeps the sheet where it is, so the tool's options stay visible.

## Ruling EK: Ruling EE is revisited, so a read-only Stylo 2 Bluetooth plugin may be built; double tap = last tool, slide = brush size (owner, 2026-11-09)

Asked about `STYLO2_PEN_PROPOSAL.md` (`9cee84bf`), the owner chose to **revisit Ruling EE now** rather than run SP-0
first. They set double tap's default to **Last tool** and the side slide's to **Brush size**.

- **Superseded in EE:** "no Kotlin plugin, no Gradle, no BLE" is lifted, for one narrow, **read-only** Stylo 2
  plugin as the proposal scopes it.
  - It is a Kotlin Godot v2 Android plugin wrapping a fixed BLE client, with a GDScript facade.
  - It is off by default. `BLUETOOTH_CONNECT` is asked for only when the user switches it on, and no scan or
    location permission is used.
  - On desktop, the 6T and any other device it is absent, and absent without an error.
  - Its writes are limited to the three query commands: battery, firmware and name.
- **Kept from EE:** no haptics. The pen-enable command, the two vibration commands and the firmware services are
  never written. The app does not root a device, apply to Oplus for an authCode (proposal P7: no), or ship a pen
  SDK.
- **The client must be fixed before it ships** (proposal §2.4/§5). It must serialise the notification
  subscriptions, report connected only after they are confirmed, close the connection on an unexpected disconnect,
  check error statuses and match the paired pen exactly. The vibration-setting write is removed.
- **Defaults:**
  - Double tap selects the **last tool**. Off, the eraser/lower toggle, Undo, the Tool fan and any pinnable command
    can be chosen per tool kind (P8 default).
  - The slide sets **brush size**, with Zoom and Timeline year as options.
  - Battery appears in settings and the tester, with a chip at 20 % or below (P5 default).
  - No vibration-feel setting (P6).
  - The plugin is experimental and in the owner's own builds only until SP-7 passes (P9).
- **Still worth running:** SP-0's raw-input check. If the pen also sends a standard key, that path is used where it
  is enough.
- **Everything goes through existing entry points** (`arm_tool`, the brush steppers, `undo_last`, `pin_key`). No
  generated output moves. The Gradle build switch is accepted (P10).

## Ruling EL: user-given landmark names are saved with the world; the phone's slider steppers come back (owner, 2026-11-09)

**One-shot, done:** user-given landmark names saved with the world, and the phone slider steppers, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling EM: the screen decides phone or tablet; the welcome idle-mode fix is applied; pen pressure per tool (owner, 2026-11-09)

Three answers to the open questions of 2026-11-09 (`OUTSTANDING_WORK.md`), and the bug that prompted the first.

1. **The actual screen decides phone versus tablet, never the UI scale.** `DccTheme.classify()` reads the 900 dp line
   against the shortest side over the density alone (`class_short_dp`). UI scale still sizes the UI within the class
   (`dp` and the width class stay over density x scale). This **reverses the UI-scale clause** of
   `MOBILE_SHELL_MS1_SPEC.md` 2.2 and 3.6 (a scale "can cross a line"); those passages carry a note. A stored 200 % on
   the OnePlus Pad 3 (2 400 / 2.225 = 1 078.7 dp short) is a tablet; 125 % too. `_ms1class_probe.gd`'s rows for 200 % and
   125 % on the Pad (and the 4K at density 2, 125 % rows) now expect tablet. The 11-inch at density 2 (834 dp short) stays
   a phone at any scale, by Ruling EG.
2. **The welcome idle-mode fix is applied now**, not held for the performance pass. `app.gd::_open_welcome_when_drawn()`
   holds `OS.low_processor_usage_mode` off across its frame waits and restores the value it found (the pattern of
   `view3d_gate.gd`), so the welcome card appears on the Pad without a touch.
3. **Pen pressure.** Biome paint: pressure is off, and the area comes from the slider only. Sculpt keeps pressure as
   strength (`cartalith-terrain` `sculpt.rs`: k = cov x intensity x p). The per-tool "Pressure controls" choice
   (strength / size / off) is still to build. Colour paint's use of pressure stays unchecked.

Also found the same day, not a decision: a finger on the phone MENU, a sheet or a window panned the map behind it,
because `ViewportHost._on_map()` tested geometry only. Fixed by requiring the topmost picked control at the press to be
the map's own (`STATUS.md`, "Scroll-fix").

## Ruling EN: rivers are drawn by zoom, ranked by discharge, about half the network at the opening view; exports follow the rule (owner, 2026-11-09)

> Partly superseded: item 5 ("rivers never move") by Rulings ES and EV.

Answering `archive/RIVER_ZOOM_VISIBILITY_RESEARCH.md` (`01fd37ef`):

1. **The key is discharge, not stream order or width.** The research's length-weighted discharge rank `u` is
   non-decreasing downstream, so a river can lose its head but never its middle. The biggest rivers show first.
2. **Denser than proposed.** About **half** the drawn network length is visible at the opening (fit) view, not the
   proposed 25-30 %. It fills in smoothly to the whole network as zoom grows. `P_FULL` (or the equivalent constant)
   is set so that `f` is about 0.5 at the measured opening view; it is labelled as derived from this ruling and
   measured, not assumed. Töpfer's 0.5 exponent stays.
3. **Exports follow the zoom rule**, at their own scale: an export looks like the map at that scale.
4. **The research's other defaults are taken:**
   - a hidden river cannot be picked;
   - the order-1 alpha is retired, keeping a width de-emphasis;
   - delta fans fade in by their on-screen reach;
   - no estuary or braided-channel model;
   - the vector fallback follows the same rule;
   - river labels are out of scope.
5. **Never moves:** the generated river network, goldens, the planner or saves. Painted pixels move, and the new
   probe captures are signed off against this ruling. RZ-0 (measuring the three keys on the 37 worlds) is still
   run first, and its result is recorded.

### Addendum to Ruling EN (owner, 2026-11-11, after the RZ-2 before/after pairs of seed 246371, x0.4 to x16)

The owner looked at the frames and said, in four messages relayed by the coordinator:

- "The difference should be more extreme and also deltas don't look natural." (Deltas are another agent's redesign;
  not touched here.)
- "On opening view, global/world I'd like to see maybe 5~10%."
- "And that should scale to map size as well."

These **replace item 2** ("about half at the opening view", "Toepfer's 0.5 exponent stays") and nothing else of EN:

1. **A whole-world map (about 40 000 km wide) opens at about 7.5 % of the drawn network length** (the middle of
   the owner's 5 to 10 %): the biggest rivers only. The rank by discharge is unchanged (items 1, 3, 4, 5 stand).
2. **A smaller map opens with more**: the share SEEN at the opening fit view is `0.075 * sqrt(40 075 km / width_km)`,
   capped at 1 (Toepfer and Pillewizer's square-root law on the map's scale at the fit view, the coordinator's
   form): 0.34 at 2 000 km, 0.67 at 500 km, the whole network at 225 km and below.
3. **Zooming in grows it to the whole network at x64 relative to the opening fit view**, geometrically (a constant
   factor per octave), not at an absolute pixels-per-cell: `f(z) = start^(1 - ln z / ln 64)`, `z = ppc / fit_ppc`.
   A 1024-wide and a 2048-wide grid therefore show the same progression. The visible share rises x1 to x64 as
   0.075, 0.12, 0.19, 0.49, 1.0 on a world. This **retires** the absolute `P_FULL` of 1.84 px per cell and the
   0.5 exponent. The constants (`Z_FULL` 64, the band as half of `f`, the start share 0.06 = 0.075 / 1.25, the
   reference window 942 x 603 px) are labelled as derived from these remarks in `river_stroke.rs`.
4. **One function** (`river_stroke::river_visibility`, with `open_share` / `start_share` / `set_scale`) serves the screen
   shader (a GLSL copy held equal by a test), the tiles and the export.

Open for the owner: the fit density is taken in a fixed reference window (the owner's own, 942 x 603) rather than the
live viewport, so tiles and exports do not depend on the window; on another window the opening share is a little off.

### Second addendum to Ruling EN (owner, 2026-11-11, relayed by the coordinator)

The owner: *"I'd actually like to push down to 5.5%"*.

This replaces only the 7.5 % of the first addendum's item 1: **a whole-world map opens at 5.5 % of the drawn network
length**. The map-size scaling stands: the share seen at the opening fit view is `0.055 * sqrt(40 075 km / width_km)`,
capped at 1 (0.25 at 2 000 km, 0.49 at 500 km, the whole network at 121 km and below). Everything else of EN and its
first addendum stands. Built as `river_stroke::OPEN_SHARE_GLOBAL` 0.055 (the start share `0.044` = 0.055 / 1.25 is
the default scale and the shader's default uniform).

Recorded, not a blocker: at a hard cut of `f = 0.055` (`river_zoom_measurement.rs`, discharge key, median over 12
seeds) the share of top-decile outlets not drawn at the opening view is 39 % on 512x328 (15 % at 7.5 %), 55 % on
1024x656 (48 %) and **16 % on the owner world** (4 %).

## Ruling EO: on touch, a tap on a map element selects it and shows its action chips (owner, 2026-11-11)

Answers the touch question of the "Edit any map element directly from its context" row (`OUTSTANDING_WORK.md` §2.12; audit in `archive/EDIT_FROM_CONTEXT_AUDIT.md`).

1. **A tap selects the element and shows its action chips**: Move, Delete, Rename and Note, as they apply to that element. A decision, not a default.
2. **A long-press keeps the full context card** (`MAP_CONTEXT_SCOPE.md` fork F1 stands).
3. **The chips are the card's own rows**, not a second set: each runs the existing path and one undo step.

## Ruling EP: the custom Cartalith LLM is Qwen3.5-4B, and it waits until Cartalith is done (owner, 2026-11-11)

Answering `SMALL_LLM_ADDON_RESEARCH.md` Part B (`d3fa6655`): *"Qwen 3.5 at 4b. But let's not do this until
cartalith is done"*.

- **The model is Qwen3.5-4B.** This answers Q-SL-1. Qwen3-4B stays the fallback if a step of the Qwen3.5 pipeline
  fails to prove out.
- **Deferred:** no training, data generation or model download starts until the rest of the outstanding Cartalith
  work is finished. The course outline (Part B, lessons L0 to L11, milestones SL-8 to SL-15) stays on file as the plan.
- **The other questions keep the plan's defaults for now:**
  - local Qwen3.8-27B as the teacher;
  - train on Windows first, then WSL2;
  - two adapters;
  - personal use first;
  - serve through LM Studio first;
  - the owner reviews the examples once;
  - nights only on the GPU;
  - no phone version yet.

  The owner can change any of them when the work starts. This partly reopens Ruling DK.

## Ruling EQ: colour paint gets pen pressure, labels and icons get notes, short river stubs hide, the river share follows the live window (owner, 2026-11-11)

**One-shot, done:** colour-paint pressure, label and icon notes, short river stubs hidden, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling ER: straight rivers are fixed at the root and in the drawing; more directions answered by measurement (owner, 2026-11-11)

**One-shot, done:** straight rivers fixed at the root and in the drawing, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling ES: rivers by volume, subtle colour, falls from slope and rock, lakes measured first (owner, 2026-11-12)

Answering `RIVER_REALISM_SCOPE.md` §6 (`d2c6dd44`), questions Q1 to Q4; Q5 and Q6 were not asked. The owner, verbatim,
question by question:

1. **Q1, the biggest river's width:** *"Show me 1 and 2 cella"*. RR-1 is built: the drawn width follows discharge,
   `w = W_MAX_CELLS * sqrt(Q / Q_max)` (`river_realism::W_MAX_CELLS`, one knob, the full width in cells of the world's
   largest drawn river). Comparison frames at 1.0 and 2.0 on the owner world and seed 483920 at x1, x4, x16 and x64 are
   in `cartalith-native/docs/evidence/river-realism-2026-11-12/`. **Decided (owner, 2026-11-12, after seeing the 1-versus-2-cell
   frames): *"1 cell"*. `W_MAX_CELLS = 1.0` stands and is no longer pending.**
2. **Q2, colour by volume and climate:** *"Yes, subtle"*. RR-2 is built: tone by discharge rank, small water
   translucent, turbidity by slope and aridity, the floodplain lift in dry country only. **Presets may opt out**
   (`river_turbidity`, `river_translucency`, `river_floodplain_arid` set to 0). **Follow-up (owner, 2026-11-12):** the built
   trunk is darker than the scope's "x1/x4 colour moves under 8 levels" bar allows, and the owner, shown it at the opening
   view, chose *"Keep it darker"*. **The missed subtlety bar is accepted by the owner**; it is not a defect to fix.
3. **Q3, waterfalls:** *"Draw them from slope and rock"*. RR-4 is built: rapids and waterfalls drawn on the river from
   x16, the slope test being the waterfall landmark's own constraints, and knickpoints read on any world that has a
   geology column, even with the geology processes off. **The landmark's gate is unchanged.**
4. **Q4, lake balance:** *"Measure first"*. Only RR-6's harness is built (`tests/params_it/lake_balance_harness.rs`): it reports
   the lakes that would appear or vanish on the owner world and two seeds, with a frame. **No switch is flipped**;
   nothing in the water classification moves. **Follow-up:** the owner asked to see the lake frames first and then
   decided; see Ruling ET below.
5. **Q5 and Q6 take the scope's defaults** (not asked): Q5, channel heads by area and slope (RR-7), **waits**; Q6,
   heads fade in from x4, **yes**, so RR-3 is built. RR-5 (lake tone) and RR-8 (meander wavelength by width) are
   render only and built if the budget allows. RR-0 (measure first) runs first.

Everything except RR-6's harness is render only: no world field, save key or golden moves, and it follows the one
visibility and geometry law in `river_stroke`, so the screen, the tiles, the export and picking agree.

## Ruling ET: the lake water balance is the new default setting (owner, 2026-11-12)

After the RR-6 lake frames (Ruling ES item 4, "Measure first"), the owner, verbatim: *"In regards to the lakes, make it
the new default on setting"*. Read as: the per-basin lake water balance of `RIVER_REALISM_SCOPE.md` RR-6 becomes a
generation setting, on for new worlds.

1. **A setting, `lake_balance`.** Per `DECISIONS.md` section 7p it is **on in `params::defaults`** (new worlds, the
   app) and **off in `WorldParams::defaults`** (every golden unchanged). **A save without the key loads it off**, so a
   saved world keeps its lakes. It is a user-facing parameter: the parameter catalogue (and so the assistant's), the New
   World screen and World ▸ Hydrology.
2. **What it does.** A lake holds water only where the inflow covers the evaporation over it (`cartalith_civ::
   lake_balance`; evaporation `2.0 * clamp(T, 0, 35) / 25` cell-units, a labelled judgement carried from the harness);
   otherwise the basin shrinks to what its inflow pays for or is a **playa**. One implementation: the harness calls the
   shared `lake_pools`. It governs the water classification only; terrain, flow and channels do not move.
3. **A playa is not a new class.** It is land (class 0) drawn by the climate biome beneath it, so arid basins read as
   sand and every lake consumer keeps its meaning. A salt-flat tint, and the trade module's salt-lake source reading
   playas, were open follow-ups when this ruling was written; **both were built the same day** (the playa follow-up
   below, `STATUS.md`): the playa is still no class, a separate mask (`WaterBodies::playa`) that render and trade read.
4. **The routed network is unchanged.** A lake that no longer spills keeps the river that crossed it; the outlet cut is
   not skipped (Ruling EN item 5 is not touched beyond Ruling ER's override). Measured through the shipped path on
   the owner world: 322 lakes become 356 before Ruling CC's floor (282 become 307 with it); seed 483920, 41 become 66;
   seed 912345, 26 become 45; the owner world's lake cells fall 44 283 to 28 226
   (`cartalith-native/docs/evidence/lake-balance-2026-11-12/`).
5. **Maar lakes are exempt** (Ruling DJ item 2): a crater lake the balance would dry still stands.

## Ruling EU: routes merge into shared ways; the planner joins ways and offers river stretches (owner, 2026-11-12)

The owner, verbatim: *"make sure all routes that are drawn are correct, and when any of them at any point come close to
eachother visually just merge and become a single way to the same destination (some times it seems like a bundle of
wires that are paralel going to a single point when they already had a logical point of convergence. Same for the
planner; when a planned route comes close to a way its often more logical to take that path completely to the
destination. Same when we come close to a river with the planner that flows in roughly the same direction as the route
the user is planning (even if its for a short stretch or every stretch of river that is along the planned path or gives
the planned route a quicker alternative) give the option per stretch of river to use the river as a travel path/medium
and use the planner for the best recommended vessel."*

The owner confirmed this reading of it, in three parts:

1. **Generated ways merge into shared trunks.** Routes that come close on the way to the same place become one way, and
   every drawn way is checked for correctness (water, duplicates, ends that do not meet). This changes generated ways
   **for new worlds**: per `DECISIONS.md` section 7p, `civ.merge_ways` is **on in `params::defaults`** and **off in
   `WorldParams::defaults`** (every golden keeps the reference's network). **A save without the key loads it off**, so a
   saved world keeps its ways, and a Recompute or Generate roads on it rebuilds the roads it had.
2. **The planner joins a way heading toward the destination** when a planned route comes close to one.
3. **The planner offers river stretches**, per stretch, where a navigable river runs roughly along the route or gives a
   quicker alternative, with the best recommended vessel.

Part 1 is built first (`cartalith_civ::way_merge`; measured in `cartalith-native/docs/STATUS.md`). Parts 2 and 3 are
routed from `OUTSTANDING_WORK.md`.

## Ruling EV: river combs are resolved at the root: a New World is made by the current rules, and filled basins route floor-first (owner, 2026-11-13)

The owner, verbatim, with two phone screenshots of seed 51203 (the river flow view and the relief view at zoom 788 %,
the APK from `da0dbbbf`): *"Still see some heavy combing:"*, and then, on the diagnosis: *"resolve it"*.

1. **A New World is made by the current generation rules.** The screenshotted world had rough routing (Ruling ER),
   the lake water balance (Ruling ET) and the shared road trunks (Ruling EU item 1) off in a build that ships them
   on: opening an older save loads the rules it predates off for that world, and New World generated from that
   table. Now New World's Create and the heightmap import put every generation rule back to `params::defaults()`
   unless the user set it this session; one list (`params::LOADS_WHEN_ABSENT`) drives both the load and the
   restore. **A saved world keeps loading, and regenerating, with its own rules** (a save without a key still loads
   it off). The New World screen's Lake water balance box shows the value Create will use. This changes no default,
   so it needs no re-baseline.
2. **Basin routing, `basin_routing`, for new worlds.** Even with rough routing on, a filled depression was crossed
   by parallel grid-axis runs hung from a 45-degree ruler line: the depression fill tilts a basin as a chessboard
   distance from its spill, and on that line a cell has one way down. Now the fill runs down the basin's own floor
   first, in chamfer steps (`cartalith_hydrology::FillTilt::Floor`), so water inside a basin runs to its floor and
   leaves by one path. Rivers move where they cross filled ground: this **overrides Ruling EN item 5** ("never
   moves: the generated river network") **for this purpose only**, as Ruling ER did. Per `DECISIONS.md` §7p it is
   off in `WorldParams::defaults` (every golden unchanged) and on in `params::defaults`; **a save without the key
   loads it off**, so a saved world keeps its rivers. No GUI control, like `rough_routing`; the assistant's
   catalogue leaves it out. The GPU flow kernel is skipped when it is on.
3. **What moves with it, measured** (`DELTA_GEOMETRY_RESEARCH.md` section 14): on seed 51203, 246371, 483920 and
   912345 the straight share on filled ground falls from 26-34 % to 7-14 % and its longest stretch from 25-88 cells
   to 16-21; the comb share stays under 2 %. **Lakes grow** where a basin's water now reaches its floor: the lake
   balance takes a pool's inflow from the routed discharge, and the carve follows the converged trunk into the floor
   (lake cells under the balance +17 % on 51203, +23 % on 246371, +1 % and +6 % on the small worlds). That is
   disclosed here, not ruled; it is an owner question in `OUTSTANDING_WORK.md`.
4. **The owner's own world keeps its combs until it is made again.** A saved world stores its rivers and its
   routing record (`WorldState::basin_routing`, `routing_roughness`), so nothing is re-routed on load. To see the
   fix on seed 51203, on a build with this change: New World with the same seed and settings.

**Verifier follow-up (2026-11-13, the same day; built under this ruling's "resolve it", no new decision).** A verifier
found five gaps in what item 1 built and one understatement in item 3; each was confirmed at its symbol and is closed or
corrected (`DELTA_GEOMETRY_RESEARCH.md` 14.1, 14.3, 14.6, 14.8):
- **The rules follow the seed, not the route.** WORLD ▸ Generate world after New seed (and the tool-options Generate,
  and the assistant's regenerate) made the new seed's world by an opened save's rules. Any generate at a seed other
  than the open world's now gets the current rules too; a generate at the open world's own seed still regenerates it
  with its own rules, which is what item 1's "keeps regenerating with its own rules" means.
- **The New World preview draws the table Create uses** (it drew the live one, and the plate-base blur differs).
- **Nothing is changed silently:** the New World screen names every rule Create will change, and the status hint names
  the rules a run put back. The restore itself is unchanged (a save's explicit `false` cannot be told from an old
  default, and the owner's world was saved with the three rules off).
- **A run that fails puts the open world's rules back** (a heightmap the engine cannot read leaves that world open).
- **The lake balance's shores were drawn cell-stepped in dry country** (from x7.88, before this ruling too): fixed,
  render only (a balanced lake is contoured by depth, not by the rain test the balance replaced).
- **Item 3's lake figures are `use_gpu` off.** On the owner's world as the app makes it (GPU on), lake cells under the
  balance and Ruling CC's floor grow +52 % on the map and **2.06x inside the owner's window** (8 622 -> 17 782 cells;
  most of the growth is the balance's inflow, +4.5 % by the rain test alone). Still disclosed, not ruled: the owner
  question in `OUTSTANDING_WORK.md` §2.13 now carries these figures and the options.
- **The two tilts do not fill exactly the same depressions** (as the code's doc and `DELTA_GEOMETRY_RESEARCH.md` 14.3
  first claimed): the floor tilt's larger rise fills a few more rim cells and can capture a basin behind a low saddle;
  measured, 0.05-0.09 % of land cells drain to another seed. Recorded, not fixed.

**Follow-up (2026-11-13): the lake growth question, answered.** The owner was asked what to do about basin routing
plus the balance doubling lake area in the owner's view (+52 % map-wide, GPU on; `DELTA_GEOMETRY_RESEARCH.md` 14.6).
The options were: keep; a runoff share of the rain; cap the carve inside a filled depression; or turn basin routing
off. The owner chose, verbatim: **"Runoff share of rain"**.

1. **The balance counts a runoff share of rain as inflow, not all of it.** A pool's inflow (the highest routed
   discharge among its cells) is multiplied by `cartalith_civ::lake_balance::RUNOFF_SHARE`, **0.58**, before it is
   compared with the evaporation over the pool. **Basin routing stays on** (Ruling EV item 2 is unchanged).
2. **Gate (`DECISIONS.md` section 7p).** The share is part of the lake balance, so it is on exactly where `lake_balance`
   is: on in `params::defaults` (new worlds, the app) and off in `WorldParams::defaults` (every golden unchanged). It
   has no setting of its own. **Disclosed:** lake classification is derived from the field, not stored, so a world
   saved with `lake_balance` on (Ruling ET, written 2026-11-12) draws its lakes with the share when reopened; a save
   without the key still loads the balance off and keeps its rain-test lakes.
3. **The constant is calibrated, not cited.** The literature span (observed runoff coefficients about 0.05 to 0.6, the
   Budyko/Fu curve) frames it; a climate-dependent Fu share read at each pool's own climate was built and measured
   first and dropped: this model's inflow is the whole upstream catchment's discharge, so a pool in dry country fed by
   a wetter catchment read at the clamp floor on every measured world (clamped 0.1-0.6 it shrank the lakes 33 % and
   60 % on seeds 483920 and 912345). The owner's target (lake area within about 20 % of its pre-Ruling-EV size) picks
   0.58: **+7 %, -19 % and +15 %** on 246371, 483920 and 912345 (GPU on), against **+7 %, +1 % and +31 %** with the
   whole discharge. The window is narrow (below about 0.555 seed 483920 is more than 20 % smaller; at 0.60 a large basin
   on 912345 spills and the area jumps). `DELTA_GEOMETRY_RESEARCH.md` 14.10.

## Ruling EW: the city map look, its markers and user-placed points of interest (owner, 2026-11-13)

**One-shot, done:** the city map look, markers and user POIs built as CL-0 to CL-11 (`archive/CITY_MAP_LOOK_SCOPE.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

**Item 4 amended (owner, 2026-12-21):** asked whether a press on a POI head drawn on top of a settlement's pin should keep
selecting the settlement underneath (the nearest anchor wins, a tie goes to the older kind), the owner answered *"Pick
what's drawn on top"*. A press inside a mark's drawn shape now picks the mark drawn on top there (icons over POIs over
landmarks over settlements, the map's draw order); the nearest-anchor rule decides only a press that lands in a hit pad and
on no drawn shape. Built in `map_overlay.gd` `_pick_mark` / `_drawn_under`; Ruling LA (as).

## Ruling EX: a river town sits on its river, and a town draws only the water the map has (owner, 2026-11-14)

The owner, on the City Viewer frame of seed 483920's settlement #6 sent with Ruling EW item 1 (`cartalith-native/docs/evidence/city-look-2026-11-13/wallhug_before_after.png`):

> *"Can you check the town/city you just sent me. The river passes below it. It's not on the river. And for the same matter double check this on the bigger map that it sits correctly."*

Measured first (`cartalith-native/crates/cartalith-godot/src/town_river_census.rs`, the windowed `_townriver_probe.tscn`; numbers and frames in `cartalith-native/docs/STATUS.md`, "Towns sit on their river", and `cartalith-native/docs/evidence/town-river-2026-11-14/`). Three causes, all real:

1. **That town was not on a river, and its layout invented one.** Settlement #6 was laid out `riverthrough` with `uses_real_water` false: the flow proxy (`um_site_kind_from_terrain`, two cells, 4 km, at 384 cells) saw river and sea cells, but none reached the 1.7 km town box, so `build_site` drew the reference's synthetic west-to-east river through it. On the map its river ends in a pool about a cell and a half away.
2. **The town's river was drawn half a cell off the map's.** `um_water_ctx` compared traced river points (written at `col + 0.5`) with the settlement's `col`, so every real river reached the layout half a cell east and south of where the map draws it (1.04 km each way at 384 cells): 39 % of river towns drawn more than half a cell off at 384, 30 % at 2 048.
3. **Siting left most river towns beside their river.** At the app's 2 048 cells, 60 % of river towns had their river further than 625 m (half the box's short side) from the marker.

**What this ruling records** (the owner asked for the check and the fix; the brief that carried the request set the form: a Ruling N siting term, a term in the ranking, on for new worlds and off at the reference boundary):

- `um_water_ctx` reads traced points in the settlement's frame (`traced_to_cell`): a coordinate fix, no switch. `um_site_profile` keeps the reference's frame because it is golden-pinned; moving it is left open.
- A box no real water reaches is laid out `landlocked` when the world has a river network (`dry_box_kind`): no invented river or shoreline. No switch; no golden reaches it.
- **`civ.river_front`**: settlement suitability gains a river frontage term (`build_river_front`, weight 0.25, reach 625 m), under Ruling N's constraint that the ranking stays the authority. On in `params::defaults`, off in `WorldParams::defaults` and for a save without the key (`DECISIONS.md` §7p). The weight is a measured judgement; 0.40 put more towns on rivers but moved most of a world's towns, which Ruling N's constraint rules out.

**Follow-ups, owner, 2026-11-14** (on the build above, verbatim):

1. *"You can push it harder, roads will connect anyway. But per town placement is critical. If it misses it just looks silly."*
2. *"Placement should be checked and corrected by an opus agent"*

What they change: the restraint recorded in the last bullet (keep most of a world's towns on their cells) is **lifted** for this term; moving towns is accepted. The goal is every river town on its river, as near 0 % off as practical, and a town that cannot sit on a river is not a river town: it is drawn landlocked or coastal, never with an invented river. Ruling N's constraint still holds: the suitability ranking decides where on the river a town goes. Built the same day under `civ.river_front` (the same switch, §7p unchanged); the check, the causes and the numbers are in `cartalith-native/docs/STATUS.md` ("Towns sit on their river"), the frames in `cartalith-native/docs/evidence/town-river-2026-11-14/`.

## Ruling EY: phones and tablets default to the CPU path (owner, 2026-11-14)

**Superseded** by Ruling HP (2026-11-23): CPU by default on every device. Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling EZ: riverside houses, the PC's GPU default, and the GPU used where it pays (owner, 2026-11-15)

> Partly superseded: item 2 (the PC's GPU default) by Ruling HP (CPU by default on every device).

Answers to the questions raised by `ed6e3b96` (`urban_riverbank`), `5721443c` (the frame check) and `fbf2a0d6` (GPU per stage), verbatim:

1. *"Riverside houses are fine, as well as having a street in between the river and house. So both conditions can exist (look at for example Amsterdam)"*. A river town's riverside may have houses backing directly onto the water **and** houses fronting a quay street along the bank, mixed within one town (Amsterdam's canals). Neither is to be the only form. The open defect stays open: 71 of 209 river towns on seed 483920 at 384 still stand every house more than two street widths from the bank (`cartalith-native/docs/evidence/riverbank-2026-11-15/framegap.txt`); the fix may now use either form.
2. *"User preference remains here with the current default behaviour."* The PC keeps its current GPU default (Ruling EY unchanged: touch devices default to the CPU, the PC to the GPU), and the user's own setting wins.
3. *"Yes, gpu should be used in the most efficient way."* Answers "should a narrower GPU path use only the kernels that are identical across devices (plate assignment, blur)?" with yes, and extends it: the GPU path should use the GPU only for kernels where it is measured faster on that device, and keep the device-identical kernels where possible, so the GPU path gains speed and stops producing a different world per device. It is still a different world from the CPU path (Ruling EY's reason for the touch default stands). Measurements: `PERFORMANCE_BENCHMARKS.md` §12.6 (on the 6T the GPU wins only plate assignment and the base blur; on the PC it is 1.5 to 25 times faster per kernel but no faster end to end).
4. The stray `QBLEAK shared` quick-bar pin a probe wrote into the owner's real PC settings: *"Yes"* (remove it). Removed 2026-11-15 by the coordinator, with a backup beside the file (`cartalith_settings.cfg.bak-2026-11-15`).

## Ruling FA: overlapping pins tilt about their tips into a heart or a fan (owner, 2026-11-15)

Owner, verbatim: *"When the pins in a town overlap put them at a angle so the pin from the teardrop touches the place but the straight line is at a 90° angle. Effectively creating a hear like shape (and when it's three close to each other a fan like shape)"*.

Replaces CL-1's head-overlap nudge (`pin_marker.gd::fan_offsets`, `map_overlay.gd::_fan`, which slide heads apart with leader lines). Overlapping teardrop pins keep their **tips on the exact place** and **rotate about the tip**: two pins tilt to either side so their straight stems meet at 90° (each 45° off vertical), which reads as a heart; three or more spread as a fan about the same tips. The click hit follows the drawn, rotated pin. Applies to the map and the City Viewer, and to the pins the owner means "in a town" (CL-10's settlement-pin case is decided by this ruling for pin-style markers; the Circles marker style is unaffected). Owning document: `archive/CITY_MAP_LOOK_SCOPE.md` (CL-1, CL-10).

## Ruling FB: big river towns grow on both banks where the terrain allows (owner, 2026-11-15)

Owner, verbatim: *"Big river towns can grow around both banks when the terrain allows it."* Answers `dab668a8`'s owner call (option a over option b): a large river town may extend across its river with bridges, rather than being held to the reference's one-bank layout with a 190 m bridgehead. "When the terrain allows it": the far bank is built only where it is buildable (slope, water, suitability), so a gorge or a marsh bank stays empty. The defects `dab668a8`'s V1 prototype showed must not ship: the wall must follow the built-up area and not cross the river around an empty interior, and villages must not be over-built (it reached 703 % of target). With Ruling EZ item 1 (houses may back onto the water or front a quay) this is the riverside design. Owning document: `URBAN_MORPHOLOGY_SCOPE.md`; evidence `cartalith-native/docs/evidence/town-housing-2026-11-15/`.

## Ruling FC: a town's teardrop pins show only when the town itself can be seen (owner, 2026-11-15)

Owner, verbatim: *"Hm, I'd like the tear drops from towns only visible when zoomed in enough so we can see the town on the map, or when the map view has been opened."* Seen right after Ruling FA's capture (`c33c0485`), where a town's points of interest crowd the world map. The teardrop pins belonging to a town (its points of interest and in-town landmarks) are hidden on the world map until the zoom is deep enough that the town's own layout is drawn on the map (the same zoom the town-layout layer uses, not a new threshold), and always show in the town's map view (the City Viewer). Pins not belonging to a town are unaffected. Owning document: `archive/CITY_MAP_LOOK_SCOPE.md`.

## Ruling FD: a CARTO pin palette for placing pins by hand (owner, 2026-11-15)

**One-shot, done:** the CARTO pin palette built as PP-1 to PP-7 (`archive/PIN_PALETTE_SCOPE.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling FE: the town generator judgement's owner questions (owner, 2026-11-15)

**One-shot, done:** the town generator judgement's answers, built (`archive/TOWN_GENERATOR_JUDGEMENT.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling FF: town markers, city look default, tablet rail, pin colours, river network, harbour badge (owner, 2026-11-15)

Owner answers to the coordinator's decision prompts:
1. **Town markers: always pins.** Towns and villages on the world map draw as teardrop pins at every zoom (capital, city, town, village, hamlet icons per marker style), tilting under Ruling FA and decluttered under CL-12, instead of discs/glyphs. Settles CL-10's shape question.
2. **City look: the map look is the default** (Ruling EW's `map` look); the ink look stays selectable.
3. **Tablet domain rail: text only, like desktop.** Closes the tablet canvas row's last item.
4. **Pin colours: keep as is** (volcano stays Terrain green, road junction stays Other grey).
5. **River network: town siting and roads read the map's own river network** (`WorldState::stream_order`/`channels`), not the civ pass's rebuilt network, for new worlds (§7p: a switch ON in the app, OFF in the reference baseline). Settles Ruling EX follow-up item (a) and Ruling N's older river term.
6. **Harbour badge only with sea in the town box.** `civ_is_coastal`'s 12.5 km reach no longer badges a river town whose box has no sea; port and sea-lane eligibility follow (§7p switch). Settles Ruling EX follow-up item (b).
Also: build a fresh APK and install it on connected devices.

## Ruling FG: terrain detail follows the viewed scale, not the map's grid (owner, 2026-11-15)

Owner, on the world/region emboss difference: *"with the LOD scaling mechanism [the map scale] shouldn't make a difference. As the viewed scale constantly goes lower effectively."* After `WORLD_EMBOSS_FINDINGS_2026-11-15.md` (`f7afcc79`), the owner chose to build all three proposed changes (render-only; re-baselines Ruling CI's deep-zoom tile law under `DECISIONS.md` §7p):
- **F1** the zoom-detail law's octave amplitude scales with the coarse field's own local relief and with biome/rock, sized in km and capped in metres, with the slope and height terms that fade on wide cells removed; the 800 km anchor's shipped look kept.
- **F2** LOD depth counted in ground metres (finest about 10-20 m on any map), within a measured memory and time budget.
- **F3** `land_grain` lattices keyed to km with a ceiling, fading on low relief at far zoom.
Bars B1-B8 as in the findings (width invariance, terrain binding, flat land smooth, equal-km/px equivalence, zoom always gains detail, anchor kept, no noise snow, no mottle).

## Ruling FH: zoom refinement depth, saving refined layers, disk cap (owner, 2026-11-16)

Answers to `ZOOM_REFINEMENT_SCOPE.md`'s questions:
1. **Depth: as deep as the LOD goes** (to about 2 m texels on a 40 075 km world), not stopping at about 15-20 m. Owner, verbatim: *"but a user should be asked at saving the project how many layers they want to save. A calculation should warn them about the approximate size"*. So refined tiles **can** go into a save (overrides the scope's Q7 default "no"): on save, the user picks how many refined levels to include, with an estimated size shown before saving.
2. **Disk cap: a user setting** in Preferences, defaulting to the scope's values (2 GB desktop, 512 MB phone), refined tiles evicted before user bakes.
3. **Start with ZR-0** (measure, go/no-go) before building the rest; other questions keep the scope's defaults until the owner says otherwise.

## Ruling FI: ports, river crossings and river-mouth towns after the harbour gate (owner, 2026-11-16)

After `8919dc7c` (Ruling FF items 5 and 6) cut ports from 15 to 5 at 384 (sea lanes 9 to 1; one seed with no port):
1. **Move coastal towns to the shore**: a town that the placement treats as a port candidate is placed so its own box touches the sea, so the port count recovers without false badges.
2. **Charge every crossing of a drawn map river**: road costs bridge or ford wherever a road crosses a river the map draws (map river order), not only where flow exceeds the river threshold (new worlds only; §7p).
3. **River-mouth towns that read as seaside shift to the shore** (the one cell to the coast) and so become harbours.

## Ruling FJ: one note entry on the card; the vault holds the detail (owner, 2026-11-16)

Owner, on the phone card (screenshot of a capital's card showing both NOTE ▸ *Create note…* and INFO ▸ *Attach note to …*): *"There's two options for notes here, should maybe just open the vault and have these options in detail there."* The card (desktop, tablet, phone) shows a **single** note entry for the selected thing: *Open note* when one is linked, otherwise *Note…*, which opens the vault focused on this place. The vault then offers the detail: create a new note (with the folder chooser), attach an existing note, unlink, and the place's linked notes. The separate *Create note…* and *Attach note to …* rows are removed from the card. Owning documents: `VAULT_EDITOR_PROPOSAL.md`, `MAP_CONTEXT_SCOPE.md`.

## Ruling FK: harbour towns lay out to their water; port reach about 4 km (owner, 2026-11-16)

After `cfa1cf0d` (Ruling FI: ports 5 to 10, sea lanes 1 to 5; five river-mouth towns left their river and some harbour walls stand 400-650 m from their own sea):
1. **Harbour towns lay out to the water**: keep the shore nudge; the town layout grows toward its sea (quay, harbour district) and a river-mouth town's river runs through the town to the sea, so no harbour stands inland of its own water.
2. **Port reach shrinks to about 4 km** (from `civ_is_coastal`'s 12.5 km), so only towns that can reach the shore are port candidates.

## Ruling FL: domain tool palette, the quick bar's three deferred extras, parallel generation timing (owner, 2026-11-16)

1. **MS-3: a tool palette only.** The phone and tablet domain sheet gets a row of the domain's own tools at its top (for example Sculpt and Paint in WORLD, Pins and Measure in CARTO); no second chip strip (the section headers already serve as chips).
2. **CQ-8's three deferred extras are all wanted:** export and import of the quick-bar layout as a file; a pin may replace one of the ring's four diagonal slots; a domain's own tools can be pinned to the bar.
3. **Parallelising the serial generation floor waits for the refactor** (`CODEBASE_REFACTOR_PROPOSAL.md`), where the fills are unified anyway and an exact parallel fill is a candidate (`TERRAIN_COMPUTE_METHODS_RESEARCH.md`).

## Ruling FM: Ruling D superseded (owner, 2026-11-16)

The docs audit (`archive/DOCS_AUDIT_2026-11-16.md`) found Ruling D's (2026-09-07) per-stage *Run stage NN* tablet button was never built (`TABLET_UI_SPEC.md` had claimed it). Owner: **superseded** -- the later shell rulings (DT, DY, EG) reshaped the tablet and phone shells, and the pipeline is run from Generate.

## Ruling FN: river towns may stretch along their river (owner, 2026-11-16)

**Superseded** by Ruling FQ (2026-11-16), then Ruling FS (2026-11-17): the river stretch ships on. Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling FO: the desktop shell leftovers' five questions (owner, 2026-11-16)

**One-shot, done:** the desktop shell leftovers' five answers (founding year and others), built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling FP: custom pins as an asset category (owner, 2026-11-16)

Owner: *"under assets we should maybe create a category for the pins. So a user can add their own they so please."* Answers:
1. **Each added icon is a new placeable kind** in CARTO's pin palette, under a *Custom* category, with a user-chosen name and category colour. (Overriding a built-in kind's icon was not chosen.)
2. **Custom pins travel in asset packs**, so they can be shared and imported with other art (`ASSET_PACK_TOOLS_PROPOSAL.md`'s pack format).
3. **They live in the user's asset library, usable in every world**; a world saves which custom pins it uses (kind id, name, colour and the icon itself or its pack reference) so it still opens and draws correctly on another device or without the library.

## Ruling FQ: ship the river stretch, riverside bar about 5 % (owner, 2026-11-16)

**Superseded** by Ruling FS (2026-11-17): accepted at 4.1 / 3.7 % and shipped. Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling FR: the whole asset library persists per device (owner, 2026-11-16)

The custom-pins build (`782a5e85`) found the asset library is a session store: imported art is not kept across restarts, and opening a world replaced it with a pixel-less record (fixed for pins only, through `user://custom_pins.zip`). Owner: **persist the whole library** the same way -- everything imported stays across restarts and world openings, stored per device; worlds keep saving what they use.

## Ruling FS: accept the river stretch at 4.1 / 3.7 % and ship it after the water defect (owner, 2026-11-17)

After `872fe397` (every worse row fixed; riverside 4.1 % at 384 and 3.7 % at 2 048, short of Ruling FQ's ~5 %), owner: **(a)** -- accept the measured share and turn `urban_river_stretch` on in `params::defaults` once the 246371 #11 defect (the stretched 2.1 km box loses the open water and harbour quays) is diagnosed and fixed. The judgement's riverside bar is recorded as the measured 4.1 / 3.7 %, a floor for later changes.

## Ruling FT: no map rotation (owner, 2026-11-17)

Owner: *"I don't think map rotation is a necessity."* The map does not rotate; the phone MAP sheet's North-up toggle is dropped (it waited on rotation). Follow-up the same day: *"Keep the scale bar, in fact there is one already"* -- the scale bar stays always drawn (as it is on PC and tablet); the phone MAP sheet's scale-bar toggle is dropped too.

## Ruling FU: industrial standing armies, candidate C3; the below-band majority measured first (owner, 2026-11-17)

From `25a47318` (`ECOLOGICAL_ARMY_TERM_SCOPE.md` §10.9-§10.10, Q9-Q15):
1. **Build C3** (Q9, Q11, the defaults of Q12-Q14): on brackets 5 and 6 only, soldier upkeep x (fee / 0.09056)^0.5, reading (a); exponent 0.5; bracket 6 included; the ordering asserted on all six rows after the fix. The 0.5 and the reference fee are fitted to the bar and say so. No §7p switch (port-only model, no JS golden; Ruling DE Q5 and DL precedent). Q15: the `Modern mechanized` band is kept as written.
2. **Open a measure-first row** (Q10) for the 164 of 290 industrial factions below the 5-10 % band (median E 0.25, the ecological floor). Nothing built there without a ruling.

## Ruling FV: industrial economies are less bound by their own land (owner, 2026-11-17)

From `f4f00a92` (`ECOLOGICAL_ARMY_TERM_SCOPE.md` §10.13, Q16-Q20): 168 of 290 industrial factions sit below the 5-10 % standing band because chain 1 is linear in the ecological factor E below 1 (Ruling DE C1, as designed). Owner: **yes** (Q16) -- **candidate A**, a gated floor `g = max(E, 0.67)` (Q17, Q18), on brackets 5 and 6 only (Q19), pre-industrial rows untouched (Q20). The 0.67 is fitted to the band's lower edge and says so. Measured before build: sweep 253 / 1 / 36, grid era-13 262 740 / 0 / 20 284, 0 unordered.

## Ruling FW: assistant region edits widened; deep plots get a second prototype (owner, 2026-11-17)

**One-shot, done:** assistant region edits widened and the second deep-plots prototype, carried out; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling FX: the assistant's context budget -- trim the flow and raise the local window, at the measured optimum (owner, 2026-11-17)

From `eb12de8f` (live runs, qwen3.8-27b at 8 192 tokens): the three-group parameter flow sits at 75-82 % of the window, so one repeated `get_param_schema` round is refused by the size guard (1 of 3 runs). Owner (AQ6): *"Trim the flow and raise the local window, find the optimal balance."* Both: shorten what the flow sends (schema size, no repeated schema round) and raise the local preset's context, choosing the context length by measurement on this machine (first-token latency, tok/s, VRAM headroom on the RX 7800 XT, success over repeated live runs), not by a default. The preset, the size guard and the scope record the chosen figure and why.

## Ruling FY: plan a parallel-street town generator (owner, 2026-11-17)

**One-shot, done:** the parallel-street generator was planned (`archive/PARALLEL_STREETS_SCOPE.md`) and built through PS-7 (Ruling IB). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling FZ: name styles from CSV (owner, 2026-11-17)

**One-shot, done:** name styles imported from CSV, built; a one-shot answer; its outcome is recorded in `cartalith-native/docs/STATUS.md` (older entries: `archive/STATUS_2026-11-29.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling GA: parallel streets, PS-0 with every default (owner, 2026-11-17)

**One-shot, done:** PS-0 ran with every default (`archive/PARALLEL_STREETS_SCOPE.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling GB: under-built towns -- widen growth for water, try other crossings (owner, 2026-11-17)

From `f4c166c6` (`cartalith-native/docs/evidence/underbuilt-towns-2026-11-17/`): (A) towns whose 720 m growth disc is mostly water cannot reach their size -- **widen the growth radius by 1/sqrt(land share), capped at 1.6x, only where the land share is under 0.8** (ablation: 246371 #0 29 -> 58 %, 483920 #10 55 -> 76-98 %); (B) a river bending in a V round the market makes `lay_town_bridge` fail, so the far bank stays empty -- **try the nearest centreline vertices within `max_rf` for a crossing with both ends valid**. Both new worlds only (§7p), every must-hold bar held, frames for the owner. 246371 #7's mostly-water box is left as it is. The five app-world towns are to be re-checked from the app after the fix.

## Ruling GC: parallel streets after PS-0 -- rear households and a larger footprint; a looser order cap for market-street towns (owner, 2026-11-17)

**One-shot, done:** a PS-0 follow-up, carried into PS-1 and PS-2. Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling GD: the chronos timeline -- per-item timeline data consolidated on Cartalith's timeline; vault timelines recognised and offered (owner, 2026-11-17)

Owner, on VE-7's "drawn chronos track" (no specification until now): *"I want that to be the timeline data per item consolidated on the cartalith timeline. If any timelines are found in the vault the program should recognise it and ask what to do with it."*
1. **One timeline.** Each item's own timeline data -- a settlement's founding year and history, a faction's or conflict's span, a journey, a note's chronos events -- is shown consolidated on Cartalith's timeline (the year strip and its views), filterable per item, not as separate per-note charts.
2. **Vault timelines are recognised.** When the vault holds timelines (Chronos Timeline blocks, `chronos::parse`, Ruling AM; and any other recognisable dated-event form the scope names), the program detects them and **asks the user what to do**: for example link them to a map item, import their events onto Cartalith's timeline, keep them as the note's own, or ignore -- per timeline, remembered.
3. A short design (where it sits in `VAULT_EDITOR_PROPOSAL.md` and `archive/TIMELINE_SCOPE.md` / `archive/STORY_PLANNING_SCOPE.md`, the prompt's options and defaults, desktop/tablet/phone forms) comes before the build, with owner questions; it is drawn from what the engine already holds at its symbols.
4. **Alternative to weigh, owner the same day:** *"Or make it the primary cartalith timeline"* -- the consolidated chronos timeline becomes Cartalith's primary timeline (the main timeline view and, possibly, Chronos syntax as its storage/interchange format), rather than a view beside the existing year strip. The design compares both (a view on the existing timeline, or the primary timeline) with what each moves -- the year strip, `archive/TIMELINE_SCOPE.md`'s simulation, Story, saves -- and recommends one.

## Ruling GE: the chronos timeline -- (a), a passive badge, every other default (owner, 2026-11-17)

On `CHRONOS_TIMELINE_DESIGN.md` (`ff9abdc3`): **Q1 (a)** -- a consolidated view on today's year strip (founding, ownership, conflict, journey and note lanes, filterable by item, kind and faction), plus Chronos export of a filtered view and Chronos as an import format; the year cursor, the simulation's snapshots, Story and the save format stay as they are. **Q3: a passive "timelines found" badge**, no automatic prompt. **Q2, Q4-Q10: every default** as written (selection-follows view; unlinked notes default to Keep; a note's year is the engine's year with an editable epoch offset of 0; private-note events saved, flagged private and hidden from the assistant and exports; only `founded` sets a field; the six layer pills stay intent; the cursor's day saved as an additive `day` member). Build CT-0...CT-9 in order; F3/F4 only past CT-0's 0.90 precision gate.

## Ruling GF: parallel streets Q12-Q13 defaults; start PS-1 (owner, 2026-11-18)

**One-shot, done:** PS-1 started with the Q12-Q13 defaults. Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling GG: parallel streets after PS-1 -- river-front first; start PS-2 (owner, 2026-11-18)

On PS-1 (`8a3b33d7`, `archive/PARALLEL_STREETS_SCOPE.md` §10): **Q14 -- river-front stays first** in the type rule, as built (a river town with a road through its market is river-front, not market-street). **Q15 -- default**: F_req 1.12 decides Q13 (b). **Start PS-2** with its measure-first step 0 (go bars: quads >= 60 %, housed p10 >= 90, FS-1's 85 % kept share in >= 28 of 35 towns), reporting with before/after frames.

## Ruling GH: parallel streets after PS-2 step 0 -- judge the footprint against a re-roll (owner, 2026-11-21)

**One-shot, done:** a PS-2 step-0 instruction, carried out. Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling GI: every faction may be deleted (owner, 2026-11-21)

On F2 (`ae063511` kept a floor of one faction because the economy, manpower and collapse models read faction 1): **it must be possible to delete all factions.** With no faction, the collapse model and the military models work on loose settlements: armies are only each settlement's own garrison, no faction armies, levies or wars between factions. The economy, manpower and timeline paths must handle zero factions explicitly (no faction is never encoded as a plausible faction id). Relates to F26 (city-states that gather loose settlements into a faction).

## Ruling GJ: PS-2 -- try a lower heading strength (owner, 2026-11-22)

**One-shot, done:** a PS-2 tuning instruction, carried out. Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling GK: loose settlements always keep their own garrison, at the world's base tech (owner, 2026-11-22)

After Ruling GI (`4f803210`): (1) **an unclaimed settlement always keeps its own garrison** (`garrison::loose_garrison`), also in a world that has factions -- a §7p switch, new worlds only, since it changes output for worlds with factions; (2) **loose settlements read the world's base agricultural tech** (`civ.base_ag_tech`), not the Unclaimed row's default.

## Ruling GL: findings F25-F29 (owner, 2026-11-22)

**One-shot, done:** findings F25-F29 sent to research and built (borders as Ruling GO; `archive/BORDER_FORMATION_RESEARCH.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling GM: PS-2 accepted on look (owner, 2026-11-22)

**One-shot, done:** PS-2 accepted on look and built. Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling GN: what "continental influence" meant (owner, 2026-11-22)

On `archive/BORDER_FORMATION_RESEARCH.md` Q1: *"Terrain features, like mountain ridges, canyons, rivers historically gave good strategic and defensive positions. Making them natural borders. Like the mountains between France and Spain, the Rhine river etc."* Borders should come to rest on defensible terrain features -- ridges and crests, canyons and gorges, major rivers -- rather than on straight bisectors. The build option is still the owner's to pick after the research summary.

## Ruling GO: borders -- terrain friction plus snapping to features (owner, 2026-11-22)

On `archive/BORDER_FORMATION_RESEARCH.md`: build **O1, a territory friction field** (relief, ridges and canyons dear; rivers cheap along and dear across; passes discounted; forest, marsh and desert as multipliers; the road cost untouched) **plus O2, snapping the settled border seam to the nearest ridge, canyon or river**, and **O4, a thin smoothed border line** drawn over the wash. Unclaimed or thin margins (O5) where friction is high follow. New worlds only (§7p), a strength slider where 0 reproduces today's territory; re-baselining the manpower ecological bars and the FH-R2/G1 worlds is accepted (research Q10 default). Q4 rivers as connectors-and-barriers (both signs), Q6 passes pull borders, Q9 no era-dependent friction for now.

## Ruling GP: build the tooling plan (owner, 2026-11-22)

**One-shot, done:** the tooling plan was built (`cartalith_trace`, `fennara_drive.py`; `archive/TOOLING_PLAN.md`). Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling GQ: re-fit the tectonic peak for milder defaults (owner, 2026-11-22)

After F29 (`1ee81d3e`: default worlds 4 949-6 233 m, land below 0 °C roughly doubled), owner: **re-fit**. Keep "from tectonics, no hard cap", but tune the law's constants so a default world lands about 4.5-5 km and its cold-land share stays close to today's; strong collisions still reach high (7-9 km). The fit is measured on the three seeds and several drift settings and reported.

## Ruling GR: sea lanes further offshore; only the big arc reeled in (owner, 2026-11-22)

On the F39 frame for seed 83744 (`3c276bfd`): *"After is way too close, I like before better. Just the big arch could be reeled in a little bit."* The coast pull is too strong. Keep the lanes out in open water as before; reduce only the large detour arc (by the port calls and a mild limit on how far a lane may swing beyond a direct coastal course), and keep a minimum standoff from the shore away from ports.

## Ruling GS: sea lanes keep their original distance from the coast (owner, 2026-11-22)

After `41ea9901`: *"Yea know what just keep it as it originally was for the distance from the coast."* Remove the 2.5 km standoff cost (and no coast discount), so a lane's distance from the shore is decided as it was before F39. The port calls, trunk sharing (F16) and the swing limit that reined in the big arc stay.

## Ruling GT: the timeline ladder (owner, 2026-11-22)

On the design page `design/timeline-designs-2026-11-22/timeline_designs.html` (asked for 2026-11-22: calmer yet as informative, borrowing from Chronos; then *"a minimalist view that's expandable to something more granular up until opening a markdown document with the consolidated cartalith timeline"*): **option C, the ladder**, with every default of T2-T10 --
L0 a minimal strip (period bands, at most five landmark ticks: the vault's `=` markers, then conflicts, then capitals' foundings), L1 four lanes (Founding, Conflict, Journey, From the vault; points against ranges), L2 a filterable table of every event, L3 a **generated, read-only** Markdown document in Chronos syntax at `_cartalith/Consolidated timeline.md`, written only on "Open as document", marked `cartalith: generated-timeline`, and never written over a file lacking that marker; private-note events are left out of it. The strip rests at L0 on the phone and L1 on desktop and tablet, remembered per device. A live note event and its imported copy are one mark with both origins. The prompt becomes one quiet line per timeline with a preview on the shared axis; choices apply on click with Undo (Import and Link still ask for the entity). Periods come from the vault's `@` lines (centuries when there are none). A vault `#colour` tag colours that item's mark only.

## Ruling GU: a long lane keeps its own open-sea course (owner, 2026-11-22)

After `46b53f7d` (Ruling GS: no coast pricing, threading merged; seed 83744's south-west lane joined the coast trunk at 1.4 km offshore against 4.2 before): **keep that lane's own open-sea course** -- weaken trunk sharing for long lanes (or where joining a trunk pulls a lane far toward the coast), so the arc stays offshore, while threading stays merged.

## Ruling GV: cut-out regeneration modes and world provenance (owner, 2026-11-22)

Answers to `archive/WORLD_SCALE_CHATGPT_REVIEW_2026-11-22.md` §6, written into `WORLD_SCALE_TERRAIN_PLAN.md` §5, §6, §8, §9 and §9a. All of it stays parked behind the refactor with the rest of world-scale terrain.
1. **Q1, A versus B:** *"Also offer free B"*. Three modes, each opening a new world and never writing to the parent: keep **New world from selection** (fidelity A, as shipped); add the constrained **Regenerate region from source** (plan §9: parent substrate, normalisers and climate taken, rivers pinned, civ copied 1-to-1); and add a free **Re-simulate region** (fidelity B, plan §9a) that knowingly lets rivers and coasts move. B is labelled honestly in the UI: a new world inspired by the region, with towns re-sited, not copied. It must still keep the parent's plate layout, coarse climate, normalisers and sea level. Then, mid-answer: *"Do note for now it's proof of concept and check how it sits with your research"*. So B is a **proof of concept**: an experimental mode behind a default-off setting, with no save-format promises and a measured PoC bar (plan §9a), not a product bar; promoting it needs a later ruling on the PoC's numbers (review §8).
2. **Q2:** a `world.region_source` manifest on every region world (parent seed, rules version and hash, digest, grid, extent, wrap, bounds). MAY, additive, no `format_version` bump.
3. **Q3:** a `generation_rules_version` with a fixture-hash guard, and a digest of `heightmap` and `flow_discharge`, in every save; built before the tiled pipeline.
4. **Q4:** cell-unit parameters in ground units for new worlds, behind a switch (§7p), scheduled with the tiled-pipeline scope; reference width 2048, so default-resolution worlds stay byte-identical.
5. **Q5:** the cut-out is a world-construction mode, not a third save type; the plan's two save types stay.
6. **Q6:** Generate on a region-origin world warns now (if the shell does not already), and offers Regenerate region from source once it exists.

**Ruling GV, owner addendum (2026-11-22):** *"It should not yet be implemented into cartalith as a full thing."* Free B ("Re-simulate region") is a **proof of concept only**: it lives in an ignored test harness and scratch frames (the review's §8 two-step PoC), **not in the app** -- no menu entry, no setting, no save field, no shell code -- until a later ruling promotes it on the PoC's measured result. Where `WORLD_SCALE_TERRAIN_PLAN.md` §5/§9a say "behind a default-off setting", read "harness only" until then.

**Ruling GV, second addendum (owner, 2026-11-22):** *"so our original thesis still stands and the chatgpt one we can reject"*, then *"Drop it"*: **free B (Re-simulate region) is dropped entirely**, not even a harness proof of concept. Ruling GV keeps only: New world from selection (as shipped), the plan's constrained Regenerate region from source, the `region_source` manifest, a generation-rules version and field digest in every save, the parent's global normalisers carried into a region, cell-unit parameters in ground units behind a switch, and the Generate-on-a-region-world warning.

## Ruling GW: a save carries the art its world uses (owner, 2026-11-22)

`SAVEFILE_COMPAT.md` §16.5: the archive stores `library/assets.json` (index, name, transform) but not the pixels, which live per device in `user://asset_library/` (Ruling FR). Owner: **embed the used art in the save** -- only the images the world actually places (pins, sprites, stamps) are written into the `.zip` under `library/art/<key>.png`; opening the world on another device adds any missing ones to that device's library (never replacing an existing key with different bytes without asking). Unused library items are not embedded. A save without `library/art/` opens as today. Also from this pass: VE-7's "drawn chronos track" row is superseded by Ruling GT's ladder.

## Ruling GX: a newer save compression, backwards compatible (owner, 2026-11-22)

Owner: *"update the underlying compression algorithm keep it backwards compatible. But saves from today should use the new compression."* Today (`format_version` 2, Ruling AJ): byte-plane shuffle + deflate (method 8). The measured candidate (`SAVEFILE_COMPAT.md` §18.1; `TERRAIN_COMPUTE_METHODS_RESEARCH.md` §6, whose recommendation is "zstd with byte-plane shuffle and delta"): **shuffle (+ delta if measured better) + Zstandard** for the raster entries -- at 2048x1311, shuffle+zstd-9 15.6 MiB vs shuffle+deflate 16.7 MiB; at 4096², write 1.92 s -> 0.52 s (zstd-3) or 85 vs 97 MiB (zstd-9). Rules:
- **Every save written from today uses the new compression**; `format_version` 3.
- **The reader opens every older archive** (format 1 and 2, deflate, with and without the shuffle) exactly as before; a round-trip test per older version.
- Pick level and delta by measurement on real 2k and 4k worlds (size, write and read ms, on the PC and the 6T), recorded in `SAVEFILE_COMPAT.md` §18.
- **Known price, accepted by this ruling:** §18.3 -- the legacy HTML reader and JSZip reject an archive with any zstd entry, so the HTML app can no longer open new saves (HTML work is on hold, owner 2026-11-08). Saves stay valid zip containers (method 93).
- Built together with Ruling GW (art in the save) as one format-3 change.

## Ruling GY: PS-3 answers (owner, 2026-11-22)

**One-shot, done:** PS-3 answers, built. Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling GZ: town layouts kept in the save without graphics (owner, 2026-11-22)

Owner: *"how we can save town layouts without it being graphics (I'm think a hash string or something like that) that way if a user maps poi or pins a town that information won't be lost."* Today a layout is regenerated from the seed, the settlement and the generator rules (not stored); POIs are stored in absolute grid coordinates (`SAVEFILE_COMPAT.md` §11.2a), so a rules change can move the town under a pin. Approved design, to be scoped (`TOWN_LAYOUT_SAVE_SCOPE.md`) before any build:
1. **Recipe** per town: its layout inputs plus a generator-rules version and the `urban_*` switches it was made with.
2. **Fingerprint**: a hash of the generated layout; on open, a mismatch is reported, never silently accepted.
3. **Frozen layout**: a town freezes automatically the first time the user places a pin or POI in it (or edits it); its streets, plots and buildings are stored as compact vector data (integer coordinates, Zstandard), never images; a frozen town never changes with later rules. The City Viewer offers "regenerate with current rules" with a before/after.
4. **Anchors**: a pin also records what it sits on (building, street, plot) so it re-attaches after a regenerate.
New slot `entities/town_layouts.json` (format 3, no version bump); a save without it regenerates as today.

## Ruling HA: the town-layout save scope's answers (owner, 2026-11-22)

`TOWN_LAYOUT_SAVE_SCOPE.md` (`b37692e6`, Ruling GZ): every default (Q1 deflated JSON, §3.3 unchanged; Q2 freeze on a pin in any settlement; Q3 one frozen layout through the timeline with a chip at a 2x population gap; Q4 and Q5 ask first, never automatic, and the City Viewer's "Regenerate" becomes "New variant"; Q7 "Check frozen towns" and "Re-lay all frozen towns"; Q8 an unmatched pin stays and is listed, nothing deleted; Q9 no lock glyph; Q10 a manual "Freeze this town"; Q11 keep a row whose settlement is gone) **except Q6: labels, icons and measurements inside a town anchor to it too, not only POIs.** Build TL-0...TL-8 after PS-4 and the river-through-town smoothing land (TL-0 pins the rules version after them); then a new APK for both devices (owner).

## Ruling HB: PS-4 answers (owner, 2026-11-22)

**One-shot, done:** PS-4 answers, built. Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling HD: fix E and the water gate (owner, 2026-11-22)

After `2aa402de` (`archive/PARALLEL_STREETS_SCOPE.md` section 17): **Q26** -- the water gate (reverted: met PS-4's riverside bar but raised needle lots above PS-2's baseline, and 483920 #7 became a long wall round an empty field) is **built again inside PS-5**, whose platting owns needles; the shell must then draw water gates in walls. **Q27** -- fix E's 2048 misses (riverside 3.4 vs 3.5 %, needles 12.2 vs 12.1 %, FS-1 kept 20 vs 21 of 39) are **accepted**, as Q24 accepted them.

## Ruling HC: the river through a town follows the map (owner, 2026-11-22)

RR-T1 (`RIVER_REALISM_SCOPE.md`, `urban_river_smooth`) answered. **(1) Follow the map.** One shared curve wins over keeping the town's old bank: the bank bar becomes *the market stands on the same side of the river as the map's marker*, replacing "no bank swap". **(2)** The 11 % of towns (53 of 478) whose market changed bank while the marker kept its side are investigated before the commit; a small, measurable fix goes in, otherwise the cause is reported. **(3)** The harbour-front sea extension (a river carried on to its sea) is smoothed as a follow-up, a separate commit, the same switch if it fits.

## Ruling HF: the world's timeline range follows the vault (owner, 2026-11-22)

Owner: *"The world should follow the highest and lowest value from the vault until a user overrides the start and end dates."* The world's timeline start and end (the strip's track, the collapse/recovery simulation's span, `tl_range`) **default to the lowest and highest year found in the vault's linked or imported timelines**; once the user sets a start or end date it wins and is kept (saved per world), and the vault no longer moves it. With no vault timelines, today's rule holds. **The world's own generated events outside that range keep their years** and are not re-dated; the axis is not widened for them -- they are listed in L2's table (with a "before the range" / "after the range" note) and counted, not drawn.

## Ruling HE: a stream is a stream, with no port (owner, 2026-11-22)

*"If a river is in fact a stream it should be sized accordingly and not get a port."* A watercourse below the map's own river-drawing gate is a **stream** in the town, by the rule the map uses, so town and map agree; it is laid and drawn at stream width, never river width; and it never produces a port, quay, harbour front or water lanes, nor makes the town river-front typed. Built as RR-T2 (`RIVER_REALISM_SCOPE.md`).

## Ruling HG: settlements sit on the river bank, not in it (owner, 2026-11-22)

Owner, after RR-T1/RR-T2: *"Only thing for on the map is that the settlements detect the edge of a river and sit on the bank, not in it."* On the main map a settlement's marker (and the position the town is laid around) must sit on dry land beside the drawn river's edge -- the edge being the drawn stroke's width (`river_geometry_any` widths), not the cell centre -- never on the water. Measure first how many settlements sit inside the drawn river today; the fix nudges the position to the nearest bank cell on the side the town's market already uses (Ruling HC), and changes generated output behind a §7p switch.

## Ruling HH: a Windows installer (owner, 2026-11-22)

Owner: *"as an exe has extra stuff, I think we should start thinking about an installer."* **Inno Setup, per-user, unsigned for now.** One `Cartalith-Setup-v.YY.MM.DD-NNN.exe` that installs into the user's own folder (no admin), adds Start-menu (and optional desktop) shortcuts and an uninstaller, and upgrades in place, keeping settings and worlds (they live in `%APPDATA%`, never in the install folder; the uninstaller never removes them). The `.iss` script is kept in the repository and built after every Windows export; the setup file goes to the D: drop folder beside the APK. Code signing is revisited before any public release (SmartScreen shows "unknown publisher" until then).

## Ruling HI: self-signed now, SignPath later (owner, 2026-11-22)

Owner: *"Let's do a self signed for now and in due time we'll go for signpath."* The Windows exe, engine DLL and setup are signed with a self-signed code-signing certificate (`CN=Cartalith (self-signed)`, CurrentUser store, private key non-exportable, never in the repository); SignPath Foundation's free open-source signing replaces it before any public release (requires the source to be public).

## Ruling HJ: three old owner questions (owner, 2026-11-22)

- **Ruling FF's crossings:** keep the flow-based crossing rule; do not gate road crossings on the map's drawn river order (no road moves).
- **Way tool:** fix the waypoint spacing so the Corridor and Pull sliders act (the Waypoints slider stays).
- **Saved 0-degree bearings:** disclose only; never migrate saved data (note it where the save notes and About list such things).

## Ruling HK: zero factions, and the city-state spheres as the default for everything (owner, 2026-11-22)

Owner, on the New World screen: *"The new world screen still needs at least 1 faction."* then *"Should be able to put 0 here and have the city-state sphere of influence behaviour as default for everything."*

- `civ.factions` may be **0** (range minimum 0, New World's Factions box on every form). A 0-faction world places its settlements with none claimed and no capital (Ruling GI's loose settlements: base tech, loose garrisons).
- At 0 factions the city-state system **covers every settlement**: a settlement that no seat of `CITY_STATE_MIN_POP` (5 000) or more reaches is aligned to the larger neighbour whose sphere reaches it; if none does, the largest settlement of its local cluster becomes a **minor seat** of its own, even below 5 000. `civ.city_states` stays on by default for new worlds, and the rule lives under that switch (`city_states::spheres`' `minor_seats`, passed by `city_state_bridge::minor_seats`). With any faction count above 0 the rule is Ruling GL's, unchanged.
- "Make this sphere a faction" works for minor seats like any other. The rule keys on the **setting** being 0, not on the roster being empty, so promoting one sphere does not make the others' minor seats vanish.
- Read as: "the sphere behaviour" is Ruling GL's spheres (reach `SPHERE_REACH_FRAC`, weight by population); a literal "every settlement its own city-state" and "one sphere per landmass" were considered and not built. A world emptied of factions by deletion (Ruling GI) keeps Ruling GL's rule, since its setting is not 0.

## Ruling HL: the phone's Frozen badge under the title (owner, 2026-11-23)

`TOWN_LAYOUT_SAVE_SCOPE.md` TL-6 (`a9649689`) put the phone City Viewer's "Frozen" badge in the scrolling side column; owner: **move it under the title**, always visible, as the scope sketched.

## Ruling HM: the town follows the drawn edge; the marker follows the market's bank (owner, 2026-11-23)

After `4e273cb2` (Ruling HG's marker half, `civ.bank_sites`): **the town plan is laid around the same drawn-edge point as the marker** (owner chose this over a metre offset, knowing that on coarse grids the edge can lie past the 625 m river-front reach; the build must then keep the town's river -- e.g. widen the river-front reach to cover the drawn edge -- rather than lose it). And **where the marker's bank and the market's bank disagree, the marker follows the market**, so the map and the City Viewer always agree. Behind `civ.bank_sites`; bump `URBAN_RULES_VERSION` and re-pin the frozen-town fixture hashes (frozen towns stay frozen and report the rules change).

## Ruling HN: HM ships; close its misses; old saves offered the update; lake and sea edges next (owner, 2026-11-23)

After `165da718`/`4221aba1`/`df926fc1` (towns on the bank, river at the map's width): **keep `civ.bank_sites` on for new worlds** and close the misses next -- housed p10 dipping on two worlds (owner's 97 -> 90 %, 83744 85 -> 83 %), 4 of ~1 230 markers across from their market (a market-only path through the generator if needed), walls and streets over the drawn stroke. **Opening an older world offers, once, to turn the switch on** ("This world was made before towns sat on the bank -- update?"); frozen towns stay as they are. **Lake and sea edges** in towns match what the map draws, with the same bar (no building over the map's drawn lake or sea). **The river look's width slider does not move towns**: towns follow the river's real ground width; the look only paints.

## Ruling HO: the tablet opens on a full-screen worlds grid (owner, 2026-11-23)

`TABLET_UI_SPEC.md`'s `scrPicker` (found as the one remaining tablet-canvas difference by shell batch B, `4fcf0d94`): **the tablet starts on a full-screen worlds grid** -- the user's worlds as tiles filling the screen, with New world and Open as tiles -- instead of the modal welcome card. Desktop and phone keep their own start screens.

## Ruling HP: CPU by default on every device (owner, 2026-11-23)

`de3bb411` found that the same seed gave a different world on the PC (GPU path by default, Ruling EY) than on touch devices (CPU path); with the same stored choice every device is byte-identical. Owner: **the compute path defaults to CPU everywhere**, so one seed gives one world on every device; GPU stays a per-device choice the user can turn on (it changes plate placement, so it is a different world, `DECISIONS.md` §7a). Supersedes Ruling EY's per-form default; a choice already stored on a device is kept.

## Ruling HQ: HN's answers; check the setback research against today's placing first (owner, 2026-11-23)

After `c284465e` (Ruling HN): **raise the far-bank cap for bank-site towns** (`FAR_BANK_MAX_RATIO`; the owner's 532187 town houses 78 %, aim at least 90 %); **limit bridge span** (beyond a realistic span, about 400 m, a ferry landing instead of a bridge); **route walls along a shore** (the two capitals with a wall run across water); **move the 0.75 s first-marker cost into the generation worker**. On `COASTAL_SETBACK_RESEARCH.md` (`9bb0a3c7`, `662f3d95`): before any setback rule, **check today's placing against the text** on Sonnet/Opus -- does the current engine already set towns back where the research says it should (and where it should not), measured at the symbols -- and report before CS-1.

## Ruling HR: provinces follow the nations' border logic (owner, 2026-11-23)

Owner: *"Provinces should follow the same borderlogic as nations."* Today `cartalith_civ::civ_generate_provinces` splits each faction's territory by per-cell nearest province seed (a Voronoi split inside the faction), while faction borders follow Ruling GO (friction cost-distance on defensible terrain, seam snapping to rivers, crests and canyon floors, a drawn border line). Provinces get the same: grown by the same friction cost-distance from their seats, seams snapped to the same natural features, drawn with the same line style (lighter weight than a national border); still never crossing a faction boundary. Behind the existing `civ.border_friction` switch if it fits (it changes generated output: §7p).

## Ruling HS: CS-0's answers -- build the setback rule, markets to the water without a reason (owner, 2026-11-23)

After CS-0 (`8391599f`, `e62a5095`; `COASTAL_SETBACK_RESEARCH.md` §7): **build CS-1 onward** for detailed (2048-class) grids; coarse grids report "no terrace in reach" rather than guessing. **A coastal market with no hazard reason comes down to the water** (class (d)), and is set back only where storm surge, a cliff or marsh justifies it -- **without harming the river/coast placement of Rulings HG, HM, HN and HQ** (their bars -- 0 buildings, streets and ungated walls over drawn water, 0 markers across from their market, housed p10 held, no town losing its river -- are hard gates for every CS milestone). **A sheltered shore (bay, lagoon) has no surge band**: sheltered harbours sit at the water (settles the owner's 532187 #1 as class (b)). Sweep `H_SURGE` against frames before pinning it.

## Ruling HT: PS-5 reuses the deep-plots code (owner, 2026-11-23)

**One-shot, done:** PS-5 reuses the deep-plots code, built. Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling HU: HQ's answers (owner, 2026-11-23)

After `62a9443e`/`f296e24e`: **the 400 m span counts the whole bridge, approaches included** (so the owner's 532187 town, 404 m with approaches, crosses by ferry); **every remaining main-thread marker rebuild** (live sea-level move, sculpt, opening a save, a parameter write; about 0.8 s at 236 settlements) **moves to a background job**; **trace now** the two ferry hamlets that lost housing (83744 #85 95 -> 76 %, 246371 #205 11 -> 0 %) and the 8 towns that lost their crossing for want of a landing pair, before PS-5 and the setback rule build on them.

## Ruling HV: the coast gets its own line (owner, 2026-11-23)

Ruling HR's province lines replaced the old raster province line, which also outlined coasts; that outline is gone. Owner: **the coast gets its own line** -- a coastline stroke traced from the map's drawn sea and lake edge (not from province or territory cells), its own layer toggle and style-preset ink, drawn in the map, the tiles and the export, smooth at every zoom, never doubling a border line that runs along the shore. Render-only, so no §7p switch.

## Ruling HW: stop at PS-2 + fix E (owner, 2026-11-23)

**Superseded** by Ruling IB (2026-11-28): PS-7 fixes the two crossings and switches parallel streets on. Full text: `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

## Ruling HX: a city-states section in CIVIL > Factions (owner, 2026-11-24)

Owner: *"A city states section in civil - factions would be good."* CIVIL > Factions gains a **City-states** section beside the faction list: each city-state seat (including Ruling HK's minor seats) with its population, aligned settlements and sphere size; select to show it on the map; "Make this sphere a faction" from the row (the same `civ_promote_sphere`, with undo/redo); and the `civ.city_states` switch state shown, with a short note when it is off (older saves). Desktop, tablet and phone forms. Queued after the current build (budget).

## Ruling HY: New World resets numeric rules to the app defaults too (owner, 2026-11-24)

`77bfe5e7` found a New World made after opening an older save inherits that save's `civ.border_friction` (0) because `restore_new_world_rules` resets only on/off rules. Owner: **New World resets it to the app default as well** -- a new world always starts from the app's current rules. Queued (small).

## Ruling HZ: HS's guard and landing (owner, 2026-11-24)

After `9087364c`: on the guard that keeps 483920 #30 back 318 m because the set-back layout has one crossing fewer, the owner asked *"Can we run the roads after the setback?"* -- read as: **lay the town's crossings and road ends after the setback is applied**, so the set-back town seeks its own bridge or ferry from its new market (and the drawn roads attach to it, `261d1249`) instead of the setback being refused for a crossing the pre-setback layout had. The guard then compares crossings found after re-seeking; generated civ roads (computed before towns) are not re-routed. **CS-3's landing: later.**

## Ruling IA: reorganise tools and context menus by global function and selected item (owner, 2026-11-28)

Owner: *"maybe we should move and order how the tools and context menu's work based on global function and selected menu item. But this will be for after we indexed all menu's and before the refactor."* After the menu and function placement audit (queue item 5) has indexed every menu, tool and context entry on desktop, tablet and phone, a design pass reorganises the tool strip, tool ring and context card/menus so they follow (a) global functions available everywhere and (b) what the selected menu item / domain / object offers -- one placement model, proposed with a mockup and owner questions before any build. Ordered between the audit and the refactor.

## Ruling IB: PS-7 -- fix the two crossings, then switch on; shore walls get their own row (owner, 2026-11-28)

After PS-6 (`a91625d2`, `94eb54ad`): **one measured row fixes the two crossings lost with `urban_parallel_streets` on** (483920 #19 at 2048x1536, the rampart sweep killing its 217 m bridge; 483920 #30 at 2048x1311, HZ's guard refusing the setback with 0 crossings after re-seek), **then the switch goes on for new worlds** (on in `params::defaults`, off in `WorldParams::defaults` and for saves without the key). **The shore-routed wall staircase (Ruling HQ's `ring_round_water`, with or without the switch) gets its own row**: smooth the shore wall to the drawn shore.

**Owner addition, the same day:** *"On should be the default and not have a visible switch."* `urban_parallel_streets` is on for new worlds and **offered in no UI**: not in the parameter catalogue's offered rows, the New World or parameter screens, the command search, or the assistant's action catalogue. The key stays in `WorldParams` and in saves, so an older save loads it off and keeps its look (`DECISIONS.md` §7p); it is no user control. The same applies to `urban_burgage`, which stays off and internal. (Built as `params::NOT_OFFERED`, `param_catalogue::EXCLUDED` and `get_param_info`'s `offered`; `archive/PARALLEL_STREETS_SCOPE.md` section 20.)

## Ruling IC: eight open owner questions answered (owner, 2026-11-28)

1. **Zoom refinement (ZR) after ZR-0's no-go: closed**; detail on zoom comes from the world-scale terrain plan.
2. **Ruling GB's 1.6 growth cap: kept** (246371 #0 stays as it is).
3. **Ruling FC: kept as built** (owner, 2026-11-29: "Keep as is"; the question put on 2026-11-28 misdescribed FC).
4. **3D-3's CDLOD morph: dropped** (no measurable effect; remove the code).
5. **Phone sliders get `+`/`-` fine-adjust buttons** (Ruling EH item 1 follow-up).
6. **`ramp_strength` starts visible**, default about 0.3, so colour-ramp edits show at once (a small change to the default look; measure and frame it).
7. **16k/32k: 32k waits for tiling** (world-scale terrain); no page-file change.
8. **Peak law: re-fit the three constants for taller default mountains** (`cartalith_engine::derived_peak`), behind §7p, measured.
The small-LLM questions stay held.

## Ruling ID: the small Cartalith model's questions (owner, 2026-11-28; reopens Ruling DK)

`SMALL_LLM_ADDON_RESEARCH.md` Q-SL-1..10. Scope (owner): **a model that writes relatively creatively and knows how to drive Cartalith's tools/MCP.** **Base:** Qwen3.5-4B (Qwen3-4B fallback). **Teacher:** the owner asked for Claude, *"but tell me if it's okay according to the terms"* -- **held until the terms are confirmed** (see below); the local Qwen3.8-27B is the teacher meanwhile. **Use:** both personal use through LM Studio first **and** a path to a shipped add-on must stay possible (so data licence must allow redistribution). **Training:** Windows-native Unsloth, then WSL2; nights only, the owner unloads LM Studio's model first; two adapters (terrain/tool use and prose); phone tier only after the 4B passes. **Review of labels and prose traces:** Claude Opus, with Fable as advisor (not the owner). **Order:** after the GUI/engine list (Ruling priority order), starting with SL-0's go/no-go.

Terms note (recalled, not re-verified at the time of this ruling): Anthropic's consumer terms prohibit using outputs to develop or train AI models, and the commercial terms prohibit training models that compete with Anthropic's services. A Claude-taught model -- especially one meant for redistribution -- is therefore likely not permitted; the local Qwen3.8-27B (Apache-2.0) is the safe teacher. Claude may still be used as an evaluator/reviewer, which is not training on its outputs. Confirm against the current terms before any Claude-taught data is produced.

**Ruling ID, terms confirmed (2026-11-28):** Anthropic's Usage Policy (effective 2026-11-12) prohibits "use outputs to train an AI model (e.g., model scraping or model distillation) without prior authorization from Anthropic"; the commercial terms also bar training competing models except as expressly approved. **So Claude is not the teacher** unless Anthropic gives written authorization; the **local Qwen3.8-27B (Apache-2.0) is the teacher**. Claude Opus (with Fable as advisor) reviews labels and evaluates outputs, which is not training on Claude's outputs. Sources: https://www-cdn.anthropic.com/files/4zrzovbb/website/6ae2f5bb8675bcd9fac006125817ba1393b396e4.pdf (Usage Policy), https://www-cdn.anthropic.com/471bd07290603ee509a5ea0d5ccf131ea5897232/anthropic-vertex-commercial-terms-march-2024.pdf (commercial terms, 2024 version).

## Ruling IE: Earth-summit peaks with a re-balanced climate; cones capped; lowland distribution scoped (owner, 2026-11-29)

Answers to the peak re-fit's questions (`c4371de6`, `cartalith-native/docs/evidence/peak-refit-2026-11-28/REPORT.md`):
1. **Peaks go to Earth-summit heights** (the report's option: about 5.4 / 6.2 / 7.3 / 7.8 km for 800 km / 1 200 km / 2 400 km / planet), owner, verbatim: *"and we have to readjust the base climate setting to keep cold at heights and make the more flat areas still keep the same warmth"*. So the climate's base is re-balanced with it: high ground stays cold, while low and flat land keeps today's warmth (bar: mean lowland temperature and lowland frozen share as before the re-fit, within a stated tolerance; frozen share above a stated height rises). Behind §7p (`peak_auto` or a new hidden key), new worlds only.
2. **Scope a height-distribution change** so crests rise without lifting the lowlands (mean land about 2 km today, Earth about 840 m): research and a scope with measurements first, new worlds only.
3. **Cap volcanic and high-ceiling cones** above the range peak (about 1.3x the peak height, measured; `tect.high_ceiling`).

## Ruling IF: auto-placed names follow the same editable logic (owner, 2026-11-29)

Owner, verbatim: *"I want the auto placed ones to follow the same editable logic"* -- after being told settlement names, drawn by their pins, cannot be edited with the Label tool. Every name the app places on the map (settlement names drawn by their pins included) is selectable, movable, renamable, resizable and hideable with the Label tool on desktop, tablet and phone, through the same label store and form as generated labels (`3ee8526b`), and the edits survive save, reopen and regeneration. A rename here renames the label only, not the settlement record, unless the design finds the two must stay one (raise it).

## Ruling IG: documentation holds only what describes the current Godot app (owner, 2026-11-29)

Owner, verbatim: *"we should only have the research and information present for the current godot version"*. Answers:
1. **Documents that no longer describe the current app move to one `archive/` folder** (`git mv`, so history and links follow); nothing in it is read by default.
2. **`STATUS.md` and `LARGE_ITEM_RULINGS.md` are rewritten lean**, as `OUTSTANDING_WORK.md` was on 2026-11-22: STATUS says what the app does now, per area; the rulings file keeps only rulings still in force; the old texts are frozen verbatim in `archive/`.
3. **Kept in place as current:** the porting references (`JS_SEMANTICS_AUDIT.md`, `SAVEFILE_COMPAT.md`, `PARITY_TESTING.md`, `RC_ENGINE_CHANGES.md`, `reference/`), scope and research documents whose milestones are still open in `OUTSTANDING_WORK.md`, and the `design/` canvases still used as the GUI target. Everything else, the source project's `docs/` included, is judged per file.
4. **Order:** a read-only audit classifies every file now; the moves and rewrites are applied between batches, when no lane is editing STATUS or OUTSTANDING.

**Ruling IG, owner answers on the audit (2026-11-29; plan `archive/DOCS_RESTRUCTURE_PLAN_2026-11-29.md`, `95a54eb0`):** `html/` stays in place; the 15 `docs/research/` notes cited by `PROVENANCE.md` are archived with their links repointed; `design/pin-icons-2026-11-15/` and `design/landmark-*` stay as source art; `archive/PARALLEL_STREETS_SCOPE.md` and `archive/GUI_GAP_REGISTER.md` are archived (the register's device-build recipe copied to `ANDROID_BUILD_SCOPE.md` first). The remaining owner items take the plan's defaults (`SAVEFILE_COMPAT.md` kept untrimmed; `FEATURES.md` kept and refreshed). Ruling letters never disappear: the lean rulings file keeps a one-line stub for each.

## Ruling IH: the height distribution follows Earth's curve (owner, 2026-11-29)

Answers to `HEIGHT_DISTRIBUTION_SCOPE.md`'s owner questions: **target Earth's hypsometric curve** (about 71 % of land below 1 km, mean about 840 m; the scope's Kossinna figures to be confirmed against a cited source); **method H1, a monotone land remap** (coastlines, crest heights and height order kept); **high plateaus inside orogen belts are protected** (Tibet-like plateaus stay high); **one rule at every map width; new worlds only, behind a hidden §7p switch; the absolute-metre lapse stays, no plateau-warmth term.**

Owner addition, the same day: *"The plateaus should follow the climate simulation."* Protected plateaus get no special climate handling: their temperature, snow, glacier and biome come from the normal climate simulation at their real height, with no warmth term and no exemption from the lapse.

## Ruling II: Ruling IH's follow-ups (owner, 2026-11-29)

Answers to the height-distribution build's questions (`e9c8ff20`, `4f2bdde2`): **scope lowland lake placement** as its own row (lake area roughly halves at 800-2 400 km once upland basins drop; measure first, then fix, new worlds only); **soften the steep skirt** where a protected belt meets the lowered plain while the plateau bar still holds (measured); **old volcanoes are not protected as crests**, they erode with age; **the mean land height is not fitted** (median and plateaus take precedence).

## Ruling IJ: lowlands keep their old warmth under Earth hypsometry (owner, 2026-11-29)

Asked after the owner's before/after visuals (`C:/cw/owner_visuals_2026-11-29/`): with `hypsometry_earth` (Ruling IH) the lowlands drop from about 2.0-2.4 km to about 0.5-0.6 km and, under the unchanged absolute-metre lapse, warm 10-12 °C (912345 at 800 km: mean 7.8 -> 19.4 °C), turning boreal and shrub plains into savanna with hard, saturated, straight-edged strips. Owner answer: **keep the old warmth** -- re-balance the climate base so lowland temperature and biomes match the world before the remap, while height still cools at the same lapse so high ground stays cold (Ruling IE item 1's bar: mean lowland temperature and lowland frozen share as before, within a stated tolerance). Smooth the hard diagonal biome edges too. Behind a hidden §7p switch, new worlds only; Ruling IH's "plateaus follow the climate simulation" and "no plateau-warmth term" stand. Owner addition, the same day: *"Plus climate should follow the models."* The re-balance comes out of the climate simulation (its inputs or parameters, grounded), with temperature, snow, glacier, rainfall and biome still produced by the normal simulation everywhere; no post-hoc offset, per-biome override or lowland-only patch.

## Ruling IK: Ruling IA's proposal approved (owner, 2026-11-29)

`MENU_REORGANISATION_PROPOSAL.md` (`fbd772f1`), reviewed with its mockup. Owner: *"Then agreed on the restructure"*, after confirming the scope: **grouping and placement only; the mockup's graphics are not integrated** (*"Only how the tools and context menu's are grouped?"*). Questions Q1-Q14 are answered at the proposal's recommended defaults: the two-axis rule; Import moves to File (atlas rows stay in Preferences); one storage home in Preferences; Reset generation parameters to File's WORLD band; unconditionally disabled rows leave the menus and become backlog rows (the timeline layer toggles stay); Draw a conflict leaves Story, Conflict gets key C and a card row; ring slots unchanged, Lasso joins Territory's sub-ring; CARTO's empty Context panel shows the "Here" reading, Compare dropped; phone readings raise the sheet at peek; the phone MENU always shows Quick, long-press pins; plain workspace commands are pinnable; one name "Pins" with POI aliases; bookmarks get four doors; build order IA-0, IA-1, IA-2, then IA-3 to IA-7, before the refactor.

## Ruling IL: a gentler lowland remap (owner, 2026-11-29)

After Ruling IJ (`4f297d20`, `hypsometry_climate`) restored the lowland mean temperature, the owner saw its side effects (frames `C:/cw/owner_visuals_2026-11-29/world_seed*_ij.png`): mountain belts much whiter (frozen share at 3 km and above about 50 -> 100 %), the sea 9-13 degC colder, and the warm savanna/tropical coastal tail mostly gone, because the remap squeezes the lowland (once 0.7-4 km) into under 1 km so one base shift matches its mean but not its spread. Owner answer: **make the lowland remap gentler** -- Ruling IH's remap keeps more of the lowland's old height spread, so the climate base needs a smaller shift, the warm tail returns and the belts and sea are less cold; lowlands may sit somewhat above Earth's curve. Climate still follows the models (Ruling IJ's addition); plateaus stay protected; behind the hidden switches, new worlds only. Owner addition, the same day: *"Yeah for the climate it can be a bit warmer, the new one basically removes desert and savanna."* The result may sit a little warmer than the remap-off world (lowland mean up to about +2 degC); desert, savanna and tropical shares must come back to at least the remap-off world's. Then: *"So somewhere in between"* -- between the Ruling IJ world (too cold) and the Ruling II world before it (too warm): lowland mean from about the remap-off value to a few degC above it, savanna and desert clearly present without the II world's strips, belts less white than IJ. Then: *"Oh no if its 50 to 70% that would be grand already"*, *"For the desert savannah"* -- desert and savanna land 50-70 % of the way from the IJ world (about none) to the Ruling II world (savanna about 4.4 %), i.e. half to two-thirds of the II world's shares. Snow: *"Snow should be back like before, maybe 15% more from II"* -- the snow and frozen shares back near the Ruling II world's, at most about 15 % more. Temperature: *"Lowlands can come up to a good 19?"* -- the lowland mean may run as warm as the Ruling II world's (about 19 degC at 800-2 400 km). Asked which part of the year the climate shows, the owner set the standing rule: *"any map should generated at around mid-year the most average global climate"* -- every generated map shows the annual-mean climate (what `cartalith_climate::compute_temperature` and the annual-mean wind at `decl = 0` already give; seasons are not modelled), so the 19 degC is a year-round lowland mean. And: *"you don't see the Netherlands sitting year round at 1 degree c"* -- on an Earth-width (40 075 km) planet the lowland annual mean per latitude band is checked against Earth's observed zonal means (the Netherlands at 52 N is about 10 degC), from the climate model's own inputs, not a patch. Clarified: *"Match Earth, while respecting it's own climate model. So if the heattransport etc is what it is. It's realistic."* -- Earth is the reference; where the world's own heat transport, currents, winds or geography make a band differ, that is correct and stays; only the remap and the measured base shift are tuned, never the model's physics. **Decision (owner, the same day): keep share k = 0.25 with no base shift** (`hypsometry_climate` off by default; IJ's ecotone blending kept): on the 40 075 km planet over five seeds the lowland bands sit within about 3 degC of Earth's (recalled zonal means) except the far south, which is the symmetric model's own; desert and savanna return 75-94 % of the way from IJ to II; frozen share at 3 km and above at or under II's; median land about 0.9-1.1 km.

## Ruling IM: river legs from discharge and the drawn river (owner, 2026-11-29)

The journey planner's river current comes only from a stretch's slope (`cartalith_civ::jp_river_condition`: 8 and 35 m/km), so a big slow lowland river reads Neutral both ways and upstream costs nothing; stretch distances follow grid cells (`river_stretch::jp_river_candidates`), not the drawn river line. Owner answer: **scope and build** -- the current from discharge and slope together, upstream on a flowing river always costing something, distances measured along the drawn river; measure first; behind a hidden §7p switch, new journeys only. After Ruling IL (both read the remapped heights).

## Ruling IN: owner answers of 2026-11-30 (climate, river current, levy, small shell calls)

1. **Climate against the cited Earth bands** (`docs/evidence/lowland-remap-il-2026-11-29/earth_reference.md`): **leave the climate model as is** -- the offsets (N40 +5.3 C, N50 +4.1, equator +3.6, the warm southern polar bands from one shared `pole_temp`, a sea 2.6-3.0 C warm) are accepted as this world's own climate. Owner: *"keep all information. We might revisit the topic"* -- the evidence and numbers stay; no calibration is built.
2. **Ruling IM: build at `RIVER_LEG_CURRENT_SCOPE.md`'s defaults** (Q1-Q8 as recommended), IM-1 to IM-6.
3. **DL Q8, the `improvedAgrarian` levy: option D** (`ECOLOGICAL_ARMY_TERM_SCOPE.md` §10.16): the levy reaches its band by the derived +0.305 bonus (the khanate's rule), Kingdom B's field-army pin re-based (73 624 against its stated 40 000-60 000, disclosed). Behind §7p.
4. **Small shell calls:** rename the vault template's "Points of interest" folder to "Pins" with a migration for existing vaults; the phone's disabled Save goes grey like the desktop's; the town plan's title becomes movable and resizable by the Label tool like other names (Ruling IF leftover). Touch resize for icons: left as is.

## Ruling IO: Ruling IM's follow-ups (owner, 2026-11-30)

After IM-1..IM-6 (`972c73eb`): (1) **cap the channel current** at about 4 m/s (steep reaches read 4-8 m/s at p90; rapids are hazards, not speed), behind the same `civ.jp_river_current_im` switch; (2) **scope a hull-table rebalance** (the Longship is recommended on 47 of 47 offers): measure first, propose hull speeds, costs, cargo and draft limits per river size with sources, owner decides before any build; (3) **keep the planner reading around the carve-levelled beds** (56-62 % of navigable km level at 2048 from carving on the IH lowlands) -- no generation change; (4) **one river network**: River Transport routing and the river legs use the same drawn network, behind the same switch.

## Ruling IP: the hull table (owner, 2026-11-30)

`HULL_TABLE_SCOPE.md` (in `e3220679`) answered at its defaults **plus the Raft**: HQ1 the Longship rowed at 5.5 km/h on river stages, 11 at sea; HQ2 a draft per hull and a depth gate at 1.5 x draft; HQ3 add the Flatboat, the Dugout **and the Raft**; HQ4 the River Barge goes upstream only by towing, at 3 km/h everywhere until a towpath model exists (said in the trace); HQ5 price the party's own days into the hull cost; HQ6 the Keelboat's hold 12 t; HQ7 no sea hulls up rivers in this scope. Build HT-1 to HT-5 behind a hidden switch, new journeys only. Owner, the same day: *"River depth doesn't have to be shown in the map. A numeric value for the planner is plenty"* -- depth is a planner number only (the draft gate and its readout), no map layer or overlay.

## Ruling IQ: the planet look's generation options (owner, 2026-12-01)

From `docs/evidence/planet-look-2026-11-30/README.md`: (1) **`glacial_snowline` in metres** (a real-world snow line, still cooled by latitude), not a share of normalised height, behind a hidden switch, new worlds only; (2) **irregular gully spacing** where the 6-cell `MIN_LATTICE_CELLS` clamp binds (deterministic per belt), hidden switch, new worlds only; (3) **`ramp_strength` applies to relief only** -- the height ramp stays visible on terrain shading (Ruling IC) but no longer tints biome colours (render-only); (4) **IL's keep share stays 0.25**.

## Ruling IR: glacier line, snow facing and GF-9 (owner, 2026-12-01)

(1) **`passes.glacial_ela` stays on** for new worlds although it glaciates more of a planet (belt cells 23→39 % at 0-20° on seed 810621 at 40 075 km; `25193c6b`); the drawn glacier layer and the glacial landmark **stay on the old share-of-peak rule** until the owner has seen frames. (2) **Snow facing per tile is kept** (`615a593a`): a km-law tile takes its snow facing from its own drawn gradient, superseding the Ruling CI follow-up clause (2026-10-18) that made facing a grid-scale decision. (3) **GF-9: karst and carve are decoupled** from the processes gate (their own switch, on once their own bars hold). (4) **GF-9: B1 and B2 are restated** against today's worlds before the rock processes are judged again (not kept as written).

## Ruling IS: world-scale terrain by fixed-level block regeneration (owner, 2026-12-05)

From a discussion of `WORLD_SCALE_TERRAIN_PLAN.md`: (1) **keep the map** -- no move to a vertex/polygon world model and no spherical fly-through; the bar is that a 40 075 km world zoomed to a 200 km view looks like a native 200 km map at 2k, ideally 4k-8k. (2) The working hypothesis is **fixed-level blocks, each regenerated by the real pipeline from its parent** (plan §14). (3) **Blocks that are 100 % sea do not get the same treatment**, to save compute (plan §14.4). (4) **It waits for the refactor**; no measurement or build before it. (5) Fable reviews the hypothesis and the technical design and makes the plan proper (plan §15).

## Ruling IT: RustGIS follow-ups, slope cell size and line labels (owner, 2026-12-05)

From `RUSTGIS_STUDY.md`, the owner answered "Both": (1) **latitude-aware ground cell size for the display slope and shading** -- measure on a 40 075 km render first, then the render-only part behind a hidden switch (generation passes stay with `WORLD_SCALE_TERRAIN_PLAN.md`); (2) **labels that follow a line plus candidate-position placement** -- per-character placement along drawn river runs first (25 degree turn limit, spacing floor, upright flip, learned from RustGIS `line_labels.rs` under Apache-2.0 with attribution recorded in `PROVENANCE.md`), point labels try several positions before hiding with pins and icons as obstacles, behind a hidden switch. Both may go ahead of the refactor. The licence question (MIT vs MIT OR Apache-2.0) and generated river names stay owner calls.

## Ruling IU: decisions owed, answered (owner, 2026-12-05)

(1) **Karst and carve both on** for new worlds (processes off; `85e480fe` measured karst B5/B8 and carve B8 on 5 of 5; carve's weak-rock widening on 1 of 5 accepted). (2) **B1′ and B2′ adopted** as the rock processes' bar (`GEOLOGY_FIRST_SCOPE.md` §7 "GF-9 after Ruling IR"); the processes stay off until they pass. (3) **Volcano gullies by kind stay off**; iterate (the lump term next) until 71077345 improves. (4) **Edifice radius floor: option E** -- cull scoria cones whose floor exceeds 5 km on the ground; others unchanged. (5) **Ruling FF: low-flow crossings stay free.** (6) **`EXPORT_URBAN_MIN_BOX_PX` lowered to about 32 px.** (7) **The `poi` icon family is renamed "Pin icons".** (8) **Licence: MIT OR Apache-2.0**; add `LICENSE-APACHE` beside `LICENSE`; RustGIS-derived files recorded in `PROVENANCE.md`. (9) **River names are generated for major rivers** (above a size threshold, from the culture's name style; renamable and hideable). (10) **The four cultural landmark kinds:** Claude drafts a short design per kind (temple, pilgrimage site, tomb, monument) from the civ data, with defaults, for the owner's approval.

## Ruling IV: tectonics on the sphere as a generation option (owner, 2026-12-05)

From the proof of concept (artifact "Plates on a Sphere", https://claude.ai/artifact/JWw4vjzq1Vuarh7ERyWSoZ): the flat-grid plate layout makes the poles look wrong on a world map (polar plates pinch into wedges; seeds stick at the top and bottom rows), and a top-to-bottom wrap (torus) is rejected. **Spherical tectonics becomes a generation option** in New World for world-extent maps: plate seeds as unit vectors, great-circle Voronoi for `assign_plates` and seed relaxation, plate motion as Euler-pole rotations, rasterised to the same equirect grid so later stages read the same layout. New worlds only, behind its own switch, re-baselined; regions stay flat. Owner: it also matters for a future 3D sphere view. Placement: with world-scale terrain (`WORLD_SCALE_TERRAIN_PLAN.md`), after the refactor, unless the owner moves it.

## Ruling IW: the cultural landmark kinds approved (owner, 2026-12-05)

`CULTURAL_LANDMARKS_DESIGN.md` §8 answered: Q1 **approved, build CL-0 to CL-5**; Q2 the tomb holds a **generated founder** named from the faction's culture, flagged as generated, a typed name always wins; Q3 tombs for Metropolis, Capital and City, plus Towns under faiths that hold the dead sacred; Q4 the monument **derives who held the field** from territory, nothing added to `Conflict`; Q5 the monument stands **on the battle's cell**; Q6 temples exclude `revealed_law` and `flame_creed` until FH-R2 S4 and read a custom religion's institution override; Q7 one pilgrimage site per faith, 250 km, territory now and belief shares later; **Q11 separate labels** (Temple, Abbey, Monastery by siting mode), departing from the draft's default; Q8 a `Tombs` name-style section, `tomb` re-routed from `Ruins`; Q9 pilgrimage-site icon options drawn in code for the owner to choose, the plain pin until then; Q10 global caps, no per-faction budgets.

## Ruling IX: the coastal setback's three points (owner, 2026-12-06)

`COASTAL_SETBACK_RESEARCH.md` §7.7 answered, CS-1 onward is go at 2 048-class grids: (1) **yes**, a reason-free town's market point comes to the water (extending what `harbour_front_market` does for badged harbours to coastal towns with no setback reason); (2) a **sheltered shore takes half `H_SURGE`** (sweep `H_SURGE` against frames before fixing its value); (3) **agreed**: at 384 the river rule acts only where §3.4's walk finds a terrace and otherwise reports "no terrace in reach". Each behind a hidden switch, new worlds only, `URBAN_RULES_VERSION` bumped where layouts move.

## Ruling IY: coastal setback follow-ups and small calls (owner, 2026-12-06)

`COASTAL_SETBACK_RESEARCH.md` §9.6: (1) **B-FK1 restated to 54 m** (23 m plus the 22 m water raster's cell diagonal); harbour placement unchanged. (2) **Boxes under 2 % sea are treated as coastal** -- any sea in the box makes a town coastal to the rule (departing from the default; the 600 m cap's interaction to be measured). (3) **The landing hard is kept as is**, not widened to towns with a pier. (4) **The 384 terrace bar stays at 0.4 %.** Also: (5) the rock processes are **judged by B1′ alone** (B2′ dropped until weak rock is readable); (6) **draw the accelerator column ourselves** in Godot's own popups so they read "Ctrl+[" / "Ctrl+="; (7) **"Start way here" on open water stays allowed**; (8) **the phone Splat/Biomes probes are kept**.

## Ruling IZ: sea slivers within the cap, harbours within reach (owner, 2026-12-06)

After `53bd119d`: (1) Ruling IY item 2 is narrowed to **coastal only where the box's sea lies within the 600 m cap of the box centre** (variant B, as shipped; one layout moves on 483920, #89), not every sliver; (2) **harbour works are laid only within walking reach of the town** (a scoped change to `build_harbour`, behind a switch), for hamlets such as 483920 #136 and #149 whose harbour quarter stands 760-850 m from their houses.

## Ruling JA: river towns by the sea, and far river ports (owner, 2026-12-06)

After `8922f686`: (1) a river-through town with sea in its box (483920 #7, #29; the owner's 532187 #5, #21) **also gets a sea quay** at the drawn sea, beside its river port, so B-FK1 reads its sea works; (2) a river hamlet's port that stands far from its houses (22 of 132 river ports over 600 m on 483920 at 2 048; sometimes on another branch) is **moved to the market's own bank**. Both behind hidden switches, new worlds only, measured with the census.

## Ruling JB: the town census questions (owner, 2026-12-06)

After `dc1da055` (`urban_water_cuts`), all four Opus proposals approved: Q1 the census gives streets a **1 m tolerance** at the drawn water edge (quays keep 2 m); Q2 a long bridge chain whose far bank lies outside the box takes its **far landing from the map's drawn river edge** (912345 #7); Q3 a hamlet on a tiny islet **lays a few houses** there (912345 #200), no re-siting; Q4 a river-mouth capital's wall is **split at the shore and only the sea stretch routed** (912345 #10). Behind switches where layouts move; Opus.

## Ruling JC: Ruling JB's two leftovers (owner, 2026-12-06)

(1) The islet hamlet's housing drop is **accepted** (912345 #200 houses 14 % on its islet; that world's housed p10 100.0 -> 99.8). (2) `_rivertown_probe.gd`'s ONE CURVE bar is **restated from 90 % to 85 %**, like the all-towns bar: GF-9 (`7b091d22`) changed the terrain and the reading to 173 of 194; no town rule moved it.

## Ruling JD: Ruling JA's two leftovers (owner, 2026-12-06)

(1) JA-1: for a river-through town whose sea lies across its river or under it (483920 #29; the owner's 532187 #5, #21), **B-FK1 counts the river port as its works** (a census bar change, no layout change). (2) JA-2: a river port moved to the market's bank is placed at **the map's drawn river edge** where the drawn river is wider than the town's own river line (483920 #4), so its quay street is laid.

## Ruling JE: Ruling JD's leftovers (owner, 2026-12-06)

(a) A river port's quay also **moves to the drawn river edge when the drawn river is narrower than the town's river line** (the owner's 532187 #5: works 93 m from the drawn water, river line 385 m vs ~140 m drawn). (b) **Junction ports are fixed too** (483920 #31, #82, #216 keep their old quay in drawn water with no street): find the right bank at a junction instead of keeping the old quay. Behind `urban_port_near_market`, census measured; Opus.

## Ruling JF: offer old worlds the new generation rules (owner, 2026-12-06)

After the owner regenerated a pre-Ruling-GO world and got straight province borders (`civ.border_friction` loads as 0 when absent, `LOADS_WHEN_ABSENT`): when an old world opens and any generation rule is at its load-absent value while `params::defaults` differs (`civ.border_friction` 0.6 and the other §7p rules), the app **offers "Update to the new rules"** — one click, one undo step, then a regenerate. Extends CS-7's existing old-world offer (today two HS switches) to every rule in `LOADS_WHEN_ABSENT` / `NUMERIC_RULES`. Nothing changes without the click; desktop, tablet and phone.

## Ruling JG: volcano gullies by kind stay off (owner, 2026-12-06)

After `93e47b5c` (hollows lower on all four seeds, but stratocones less dissected and the big cone's radial fan softer at fit and x4): `volc.gully_by_kind` **stays off**; today's 4-cell law remains until a version keeps the fan.

## Ruling JH: Ruling JE's leftovers and the CARTO chip (owner, 2026-12-06)

(1) **Keep the quay streets**: a quay moves to the drawn river edge only if it keeps at least as many quay streets as before; otherwise it stays (owner's 532187 #4 6 -> 0, 483920 #28 4 -> 2, #51 6 -> 4, 384 capital #5 27 -> 15 under `acd6a4b3`). (2) The City Viewer **draws a town's river at the map's drawn width** where the town's own river line is wider (owner's #5, line 385 m), so a quay at the drawn edge no longer looks inside the river. (3) The phone's CARTO context chip **passes taps through to the map** (`viewport_host.gd::_vp_context` to `MOUSE_FILTER_IGNORE`).

## Ruling JI: mountain range names (owner, 2026-12-07)

Major mountain ranges get **generated names**, like rivers: from the owning culture's name style and the `Mountains` section's templates ("The {name} Range" ...), laid along their crest through `line_label_layout`, renamable and hideable with the Label tool, behind `labels_follow_lines` (new worlds; deterministic per seed). Today only the Ridge landmark labels a spine, reading "Ridge".

## Ruling JJ: Windows display scaling and UI scale on the PC (owner, 2026-12-07)

On Windows the shell renders 1:1 and ignores the OS display scale (`DccShell._ui_scale()` returns 1.0 off touch; Preferences > UI scale is built only on touch, `menus.gd::_build_ui_scale_submenu`). Now: the PC **starts at Windows' own display scale** (e.g. 150 % on a high-DPI laptop; `DisplayServer.screen_get_scale`/DPI ÷ 96) and **offers Preferences > UI scale on the PC too**, a stored choice overriding the OS figure. Supersedes MQ-4's "the PC keeps its own density sets" (Ruling DY) for the desktop.

## Ruling JK: the Label manager approved; every selected label glows (owner, 2026-12-07)

Owner: *"the label thing looks good. implement it. also make sure every selected label always gets a glow"*. (1) `LABEL_MANAGER_SCOPE.md` is **approved at its defaults** (Q1-Q13 as drafted): build LM-0 to LM-6 (LM-7 two-line wrapping stays later), mockup `design/label-manager-2026-12-07/label-manager.html` as the target. (2) **Every selected label always gets a glow** on the map, whatever its kind (generated point labels, hand-placed labels, river/lake/range/ridge names laid along a line), on desktop, tablet and phone, while it is selected (Label tool or the manager's Locate), never exported or saved; replaces the line-label outline of `9cd6b791` with the same glow for consistency.

## Ruling JL: mountain ranges get their own label style (owner, 2026-12-07)

Owner: *"I agree"* to the default: range names (Ruling JI) get their own label category and style, larger, spaced capitals and a halo, so they read on snow. Built as part of the Label manager's per-category style (LM-3), not separately.

## Ruling JM: the Label manager's verification on Opus xhigh, its fixes on Fable (owner, 2026-12-07)

Owner: *"I want the checks for the label manager on xhigh and the fix if needed on fable"*. An independent verifier (Opus, xhigh effort) checks LM-0 to LM-2 once built; any fix it finds needed runs on Fable (`FABLE-ALLOWED`). A one-off exception to the Fable rule of 2026-12-06 (refactor and world-scale terrain only), for this work alone.

## Ruling JN: shallow pools fill in proportion to their inflow, behind a hidden switch (owner, 2026-12-07)

Owner: *"Default yes for the lake, hidden switch"*. `lake_balance::lake_pools`'s second `LAKE_DEPTH` margin (a shallow non-spilling pool all lake or all playa) is dropped behind a new hidden §7p switch (on in `params::defaults`, off in `WorldParams::defaults` and when absent); `RUNOFF_SHARE` is re-picked with the harness sweep (`lake_removed_share_measurement.rs`) so whole-map lake totals stay near the 2026-11-13 calibration; `g1_baseline` / `fh_r2_baseline` re-recorded keeping old values. Evidence `cartalith-native/docs/evidence/lake-balance-2026-12-07/`.

## Ruling JO: the junction rule's three losers are accepted (owner, 2026-12-07)

Owner: *"I'm fine with the villages. The percentage is good"*. `urban_junction_nearest` (`8c56dc01`) stays as built; 483920 #97 (260 to 156 of 400), 532187 #20 (640 to 582) and 483920 #31 at 2048 (400 to 390) are accepted, no follow-up.

## Ruling JP: the three exact speed-ups land now, before the refactor (owner, 2026-12-07)

Owner: *"I'd rather have the speedups now"*. From `PERFORMANCE_TECHNIQUES_RESEARCH.md`: the cache-blocked `cartalith_terrain::box_v`, the branch-light `cartalith_erosion::MinHeap::pop` with the division-free wrap (a `debug_assert!` against NaN priorities at `push`), and the packed `u64` key in `cartalith_hydrology::build_routing_surface_with`. Bit-identical output is the gate (every golden, every §7p switch, world digests); no ruling needed for the output. Timings re-measured before/after on the PC, quiet if possible.

## Ruling JQ: long menus split, faster hulls preferred, planet-look frames first, glaciers on the new snowline (owner, 2026-12-07)

Owner answers to four open rows. (1) **Long menus: both.** Preferences' application-level rows (Open panels in their own window, Theme, Units, Stylus, Keyboard shortcuts, Diagnostic trace, Reset to default settings) move into an **Application** submenu, and the Lighting rig defaults list is shortened so it fits at 1600x900 and the 1280x800 tablet without scrolling (`menus.gd`). (2) **Hull advice: prefer faster hulls.** The planner's recommendation weighs speed above cost, so a small party is not handed the cheapest hull (the Dugout on 78-80 % of offers) by default (`jp_hull_io`; re-run `measure_current_model_im6` `HT_HULLS=1` before/after). (3) **Planet look (a): frames first.** Render before/after of a raised `ZOOM_DETAIL_KM_CAP_FRAC` (or `H` below 1) at several zooms for the owner before any change; nothing moves until the owner has seen them. (4) **Glaciers: move them.** The drawn glacier layer (`render::build_glacier_potential`) and the glacial-feature landmark move from the share-of-peak rule to the Ruling IQ snowline; output-changing, so a hidden §7p switch per the usual rule and pins re-recorded keeping old values. Supersedes Ruling IR item 1's hold.

## Ruling JR: a sculpted world locks Generate until the user unlocks it (owner, 2026-12-07)

Owner: *"when using sculpt the generate pipeline should get a lock, a simple lock symbol with a small hover explanation that generation will undo all sculpting would suffice. That said, a user should be able to unlock it with a check box that they understand this."* Once a world holds sculpt stamps (draft or committed), every Generate entry point (WORLD dock's Generate, `Run pipeline` in the menu, the assistant's Apply-and-regenerate, any stage re-run that rebuilds heights) is **locked**: the button shows a lock symbol and is disabled, its tooltip says that generating will undo all sculpting. A checkbox beside it ("I understand generating discards my sculpting") unlocks it for that world; the lock comes back after the next sculpt stamp. Desktop, tablet and phone (on touch the explanation is shown on tap/long-press, since there is no hover). The existing hand-edit discard question stays as the second step. Not saved into exports.

## Ruling JS: map and canvas text ignores the app's Text size (owner, 2026-12-07)

Owner: *"Map/canvas items should ignore the text size from the program"*. Preferences > Text size scales the shell's UI text only. Text drawn on the map or a canvas (map labels, the planner's canvas, the City Viewer, the 3D view) keeps its own size and does not follow it; this is the intended behaviour, not a leftover. Closes the "canvas-drawn text is not scaled" clause of the Text size leftovers row.

## Ruling JT: the done log gets a guard exception; sculpt marker in the save; Performance submenu; planet-look side-by-sides first (owner, 2026-12-08)

Owner answers. (1) **The done log**: `archive/OUTSTANDING_DONE_LOG.md` stays where it is and gets an exception in `.claude/hooks/guard_rules.json` (`except`), the only file under `archive/` that may be edited; the rest of `archive/` stays frozen (Ruling IG). (2) **Sculpt marker**: a committed sculpt leaves a small marker in the save so a reopened world keeps Generate locked (Ruling JR); old saves without it reopen unlocked. (3) **Preferences**: the PERFORMANCE band (8 rows, GPU acceleration included) moves into a Performance submenu. (4) **Planet look**: the owner wants side-by-side frames before deciding on arm B (cap 0.25 on coarse maps).

## Ruling JU: the planet look keeps the detail cap at 0.1 (owner, 2026-12-08)

Owner, after the six-arm side-by-sides (`cartalith-native/docs/evidence/planet-look-jq3-2026-12-08/`): *"Keep at 0.1"*. `ZOOM_DETAIL_KM_CAP_FRAC` stays 0.1 and `H` stays 1; arm B (cap 0.25 on coarse maps) is not built. Closes the Planet look row's item (a). The jump-entry finding that shrank the measured gap is fixed separately (`91bdb7af`).

## Ruling JV: towns and multi-ridge belts deferred; the PDF print sheet is next, from an existing Rust crate (owner, 2026-12-08)

Owner: *"Defer towns for a later moment. Prioritise the pdf export and find a rust implementation on github. Same for the multiridge, we can do that in another session."* (1) Every Towns and urban layout row is **deferred** to a later session (the markers-vs-market build was stopped before it committed). (2) **Multi-ridge orogenic belts** are deferred to another session. (3) **The PDF print sheet is the priority**: survey existing Rust PDF implementations on GitHub (licence, maintenance, raster image support, page size in mm, text and fonts, vector drawing, size), pick one, and build step one (a raster-page PDF with title block, scale bar and legend, `RUSTGIS_STUDY.md` §3 row 10) on it rather than writing a PDF writer.

## Ruling JW: river names readable on mobile and drawn whenever their river is on screen from a set zoom (owner, 2026-12-08)

Owner: *"I believe the scaling of the river text is off, on mobile anyway. It's too small and when you zoom it disappears. Can't we just render river names when they are within the viewport starting from 4x or 6x?"* (1) River names on the phone and tablet are too small: size them by the same law as the other map labels on that form (readable at the form's density). (2) A river name must not vanish as the user zooms in: from a threshold zoom (4x or 6x; build it as one named constant, default 4x, and show the owner frames at both) every named river whose drawn course is in the viewport gets its name, laid along the visible part of its course, re-laid as the view moves. Below the threshold today's rule stands. This replaces the placement rule that drops names at deep zoom; it also bears on the zoom-stutter row (river-name placement is one of its two causes), so the new placement must fit the frame budget (spread over frames or cached per zoom step).

## Ruling JX: the Ruling JW leftovers (owner, 2026-12-09)

(1) *"No, they should come into focus when we move past the town or aside of the town when there is enough screen space."* A river name keeps giving way to a town's name (Ruling IT item 2 stands); it must take another spot along the visible course clear of the town, so it appears as soon as the view leaves room beside the town or the user pans past it, never wait for a deeper zoom when there is space. (2) *"Yes."* Region, range, lake and the other generated names follow the same phone size law as river names (`_pin_unit()`, the phone's map unit).

## Ruling JY: seven owner answers (owner, 2026-12-12)

1. **Zoom stutter:** all three fixes, in order, measured after each: install fewer LOD tiles per frame; then fewer canvas items per chunk; then bake settled layers to a texture.
2. **Phone Sculpt strip:** at the sheet's "half" show only the SCULPT chip; brush size, Commit and Discard appear when the sheet is at "peek".
3. **Phone town title:** fit it to the phone's width (scale or wrap); desktop and tablet unchanged.
4. **Test saves in the home folder:** the four from 2026-12-08 deleted; `world_165639*` kept.
5. **Longship:** keep its table speed, but offer it only for the party sizes it suits.
6. **Glaciers at the new snowline:** accepted (34 % of land by cells on a 40 075 km planet).
7. **Road fix `49b7e025`:** no §7p switch; a bug fix, recorded as a re-baseline.

Also 2026-12-12: an owner-only budget override script in `.claude/hooks/` (`e5e29ac3`), and Fable allowed for the timeline visual comparison against `design/timeline-designs-2026-11-22/`.

**Ruling JY item 5 follow-up (owner, 2026-12-13).** Asked whether to keep the first build's range of 12 to 30 people for the Longship (`8805654d`), the owner answered: *"Wider, 6-40"*. `LONGSHIP_PARTY_MIN` is 6 and `LONGSHIP_PARTY_MAX` 40 in `cartalith_civ`; the rule, its switch (`hull_pax_io`) and the table speed are unchanged. The two numbers are the owner's decision, not a measurement; the Skuldelev and Gokstad figures stay in the constants' doc comments as background only. (Also listed as Ruling KB item 1.)

## Ruling JZ: river towns near a coast take a sea route (owner, 2026-12-12)

Owner report: *"By the river settlements that have their river close to a coast don't draw an ocean route at the moment."* Answer: *"1, but visually it's the same as 2. So whichever is computationally cheaper. And find a proper distance."* A settlement on a river whose mouth lies within a set distance upstream joins the sea routes by way of its river mouth; on the map it reads the same as a port. Build the cheaper of (a) a river leg to the mouth plus the lane and (b) treating the town as a port; choose the upstream distance from cited evidence (historical river ports' distance from the sea, navigable reach) and measure it on several seeds.

## Ruling KA: timeline strip against the mockup (owner, 2026-12-12)

After the Fable comparison (`cartalith-native/docs/evidence/timeline-mockup-compare-2026-12-12/`): (R1) the older rows above the ladder (transport, RECORDED chips, the second year track, DATE, "EVENTS none", layer pills; on the phone the play row and slider) are **folded into one slim row** above the ladder, so the ladder takes most of the strip as in the mockup; nothing is removed. (R5) the read-only consolidated document (L3) **hides its formatting toolbar**.

Owner, 2026-12-12, after the build (`6a667516`): older sea lanes re-routing when a river port joins the network is **fine**; keep one shared lane network (no second routing pass).

## Ruling KB: Longship range, multi-ridge belts, zoom step 3 (owner, 2026-12-13)

1. **Longship party range: "Wider, 6–40"** (asked whether to keep the 12–30 built in `8805654d`). `LONGSHIP_PARTY_MIN` 6, `LONGSHIP_PARTY_MAX` 40.
2. **Multi-ridge belts (MRB-2, `96dc7516`, held off; Q2):** shown before/after frames at x4 for an 800 km map and a 40 075 km world, the owner answered *"I'd like you to study real world maps because this doesn't look like anything."* So MRB-2 stays off; the next step is a study of real collisional mountain belts (relief, ridge count and spacing, belt width, how they read on real maps and DEMs) set against the port's frames, before any belt is switched on. Neither the reference's v2.36 shape nor a size gate is accepted as the answer yet.
3. **Zoom step 3 (bake settled layers): "Build it anyway"**, though step 2 (`ec11fa81`) met the bar — for headroom on slower devices.

## Ruling KC: mountain belts after the realism study (owner, 2026-12-13)

Answering `MOUNTAIN_BELT_REALISM_STUDY.md` §8 (commit `7a1c11e7`), shown its real-vs-port sheets:

- **D1, planform: "Window onto a planet".** A region map is a cut-out of a planet-scale plate layout, so an 800 km window sees only the margins that cross it. Accepted that this changes every World Structure region world (§7p, behind a switch per the usual practice).
- **D2, belt types: "2, but generative on tectonics".** Belts are typed (fold belt with plateau, narrow fold belt with high core, belt over subduction, and so on), but the type is **not picked from a list**: it emerges from the margin's own tectonics (convergence rate and angle, continental vs oceanic plates, margin age, etc.).
- **D3, MRB-2: "Remove it".** The v2.36 thrust-sheet belt (`96dc7516`, `tect.thrust_sheet_belt`) is deleted, code, switch and tests; MRB-1 (the junction fix) stays.
- **D4, Classic worlds: "Later".** Only after the World Structure version is accepted.
- **D5, the bars:** not asked separately; the study's §7.2 bars stand as the acceptance test unless the owner says otherwise.

Per Ruling KB and the owner's 2026-12-13 word, this work is done **before the refactor**.

## Ruling KD: 3D overlays after the refactor (owner, 2026-12-13)

Asked whether the 3D view gets all labels, pins and the rest: *"If not we can add it after the refractor."* None is drawn in 3D today (3D-6 is unbuilt), so **3D-6, overlays, moves to after the refactor**, and it now covers everything the 2D map draws on top of the terrain: labels, settlement and icon billboards, user pins, landmarks, roads, borders, sea lanes and journey routes, and the graticule. 3D-4's remainder, 3D-5, 3D-7 and 3D-8 stay before the refactor.

## Ruling KE: the rock under the belts (owner, 2026-12-13)

Answering `MOUNTAIN_BELT_REALISM_STUDY.md` §10.6 (commit `39edd042`):

- **LD1, mechanism: "1 and inspect the system in place already for rock types. I think it should be used along with it. Attest my assumption here."** A seeded foreland column per margin segment (200-600 km of planet km), **built as part of the existing rock system, not beside it.** The coordinator's attestation, from §10.3 at its symbols: the assumption is right in direction. `cartalith_terrain::geology::build_geology` is the one rock model the app already reads (karst, carve, the Sample panel, the rock layer), so the foreland column must be expressed in its rock types (sandstone, shale, limestone cover; gneiss/schist core; salt as a hidden attribute) so one rock map drives belt form and everything else. As it stands it cannot simply be reused: it runs after the belt is shaped, gives every collision margin the same gneiss/schist band in grid cells, puts no sedimentary rock in belts, and plates carry no attribute. So LB-1 extends it: the per-segment column is decided before the belt (with BR-2), the belt reads it, and `build_geology` draws its collision zones from the same segments in km (LB-4).
- **LD2-LD6: "Accept all".** Salt under about 0.3 of collision-margin length, weighted to latitudes 10-35°; salt a hidden attribute, not a twelfth rock type; impacts kept out of the belt work; rock-band widths in km (moves the rock layer, karst and carve on World Structure worlds; §7p); salients and recesses later.

## Ruling KF: where BR-2's belts are on (owner, 2026-12-13)

Answering BR-2's 800 km question (commit `24f2d4a7`; `cartalith-native/docs/evidence/mountain-belt-br2-2026-12-13/README.md` section 4): **"3200 km + planet only"**, the recommended default. `tect.belt_zones` goes on for World Structure windows of 3 200 km and larger and for the planet; 800 km windows keep the old stamps until BR-3's fold field gives the high ground structure, when the question is asked again with sheets. LB-4 follows on the same terms.

**Amended the same day:** *"Maybe make it a statistical chance on anything smaller than that size for the switch to flip."* Below 3 200 km the switch is not simply off: each world flips it by a seeded chance (deterministic from the world seed, so a world never changes between loads). The coordinator's default, a labelled judgement for the owner to adjust: chance = window width / 3 200 km (an 800 km window about 1 in 4), so the new belts grow likelier as the window widens. Re-asked with sheets once BR-3 lands.

**Amended again, replacing the chance:** asked whether a seeded chance breaks reproducibility (it does not, but the owner chose a rule over luck): **"new belts only where the map shows a wide enough stretch of collision margin."** Below 3 200 km the switch is decided by the window's own geometry, not a coin flip: on when the window holds a long enough stretch of collision margin for a belt of its computed width to read as a belt. Coordinator's starting thresholds, a labelled judgement for the build to calibrate on sheets: at least 400 km of collision margin inside the window (about one LB-1 segment), and the belt's full width no more than a third of the window. Otherwise the old stamps until BR-3.

## Ruling KG: only output-changing rows before the refactor (owner, 2026-12-13)

Asked which of the 39 before-refactor rows are necessary before the refactor, the coordinator answered: the refactor's gate is "proven identical", so only rows that change generated output (or are already in flight) must land first; the rest can follow it. Owner: *"Do so."* Kept before the refactor: the Towns rows (deferred by Ruling JV, but golden-moving), the rivers, hull, climate and current rows, the mountain belts (Rulings KB, KC, KE, KF), the volcano leftovers, the 3D rows Ruling KD kept before, the planet look, and zoom step 3 (in flight). Moved after the refactor, unchanged: render target gaps, the deep-zoom lattice, ET-C2 and Curves, the RustGIS rows, Raisz/OS symbology, the print sheet, landslips (scope first), every shell, vault, performance and annotation (Ruling BK) row. Device checks are unaffected.

## Ruling KH: faster, quieter tests (owner, 2026-12-13)

Answering `TEST_SUITE_PRUNING_STUDY.md` (`3c638ac9`), the owner chose all four offered changes, none of which deletes a test: (1) a parallel test runner, longest binaries first, with a one-line summary (the study's `par_test.py`; 704 s to 279 s measured); (2) a tier rule for agents (targeted tests while iterating, the full workspace only to declare green, before a push or rebase, and after a shared-crate change; never read a full log) and untracked `*.uid`/`*.import` hidden from `git status` locally; (3) worlds that several tests regenerate are generated once per test binary, no assertion removed; (4) the `cartalith-godot` integration binaries that re-include `render.rs`/`params.rs` merged into fewer binaries, with every `--test <name>` citation updated. The study's other decisions (doctest off, probe archive, the eight old harnesses, debug-info level) were not asked and stay open.

**Ruling KG amended (owner, 2026-12-13):** the four Towns and urban layout rows (deferred by Ruling JV) go **after the refactor** too, with the town goldens re-baselined there.

## Ruling KI: rivers, hulls and climate before the refactor (owner, 2026-12-13)

- **Hull table (Rulings IO/IP): "Accept as is".** The census shares stand (the Dugout for a 4-person party on 78-80 % of offers; the Longship's table speed unchanged). The row closes; the Travel Library vessel draft field and the vessel reference table's missing rows are feature work and move after the refactor.
- **Climate and heights: "Fix before refactor".** Bring frozen land at 800-2 400 km toward the owner's guide of about 15 % above Ruling II's (it reads 19-33 %), and find seed 83744's 20 % lake loss, behind a hidden §7p switch.
- **River current (Ruling IM) and RR-7: "Better reading, RR-7 after".** Improve how the current is read round the carved beds (no generation change, Ruling IO item 3) before the refactor; RR-7, channel heads by area and slope, goes after it.

## Ruling KJ: belt heights, land median, hull shift, GF-1's line (owner, 2026-12-14)

- **B13 at 3 200 km: "Separate target for belt maps".** A window centred on a collision belt is judged against its own land-height target, not within 15 % of the same world with belts off; belt maps may sit higher, as real orogens do. The bar's new target is set by the mountain-belt row, with its source named.
- **Median land 0.82-0.91 km under Ruling KI's frozen-land fix: accepted.** The band accepted with Ruling IL moves down to include it.
- **The river-current reading's hull census shift (`0afcc39d`; Longship 25.2 to 21.0 %, Dugout 6.7 to 10.1 % on 9 of 119 cells): accepted.**
- **GF-1's limestone/sandstone switch at 30 degrees (a straight line on the planet): fixed after the refactor**, reading the foreland facies; worlds unchanged until then.

## Ruling KK: a causal mountain-belt pipeline before the refactor (owner, 2026-12-14)

The owner judged the belts as effects stacked on top of each other instead of each layer following from the one below, asked for the scale to be verified, and asked that missing rock layers be built ("if we currently don't have proper rock layers we should adjust for it"). A read-only Fable audit (2026-12-14) confirmed it at the symbols: `orogen::apply_orogen_relief` adds a lift and gully noise that read no zone, fold or rock and bury the folds; `orogen_dissect` runs with `resist: 0.0`; `hypsometry::remap_land_heights` re-levels land per map after the belts set their heights; the rock is painted from the fold's sign after the relief exists; `ForelandColumn` has no bed sequence; seven belt quantities are still sized by the map rather than in km (`peak_law`'s width factor, the crest normalised to the map's strongest margin, the per-map remap, `FOLD_MIN_CELLS`, the gully lattice clamp, cell-sized stamps on shut-gate maps, `belt_weight`'s p99.5 normalisation); belts are wider (sections 219-982 km against 150-300) and steeper (up to 175 m/km against 8-52) than real ones.

1. **"Before the refactor".** Rebuild belt terrain in causal order behind one hidden §7p switch: plates and margins; a bed stack per foreland patch (3-5 beds: weak, competent, weak, detachment, basement); the belt envelope with along-strike variation and its height target; trunk rivers routed on the envelope (BR-4's water gaps by cause); structure (folds of the beds); geology as the bed stack cut by the surface; rock-aware dissection with the trunks kept; then volcanoes, ice and carving. Every belt quantity in km, none by map size. It replaces BR-4's and BR-5's present designs and comes before BR-6.
2. **"Allow, re-baseline".** The land-height levelling moves to where the envelope is set; Rulings IE-KI's height bars are re-measured and re-accepted.
3. **"Stop and park"** BR-4's trellis build (local branch `br4-drainage`).

## Ruling KL: the refactor checks that every layer informs the next; parameter jitter after it (owner, 2026-12-14)

The owner, after Ruling KK: *"For the refactor I'd like to make sure that every simulation layer informs the next layer correctly. As we see now this 'order of processes' seems to have become a slight issue. Also that the generation parameters are randomised between a small margin to ensure realism and introduce a certain amount of unpredictability. We'll figure out those bands after the refactor."*

1. **Layer order is a refactor deliverable.** R0's inventory maps the whole generation pipeline as a data-flow graph: for every stage, what it reads, what it writes, and whether it derives from the layer below or adds an independent term on top (the Ruling KK audit's table, extended past the belts to climate, hydrology, erosion, ice, volcanoes, vegetation and the tile path). R1's design orders the stages causally. A stage found to ignore its inputs, or to be undone by a later one, is reported and routed with a ruling; the refactor's no-behaviour-change rule still holds for each step, so a re-ordering that changes worlds lands as its own ruled change.
2. **Parameter jitter, after the refactor.** Generation parameters vary per world within small bands around their set values. The variation is drawn from the world seed, so a seed still reproduces its world exactly (the reproducibility rule behind Ruling KF's amendment). The bands are set after the refactor, each with its source.

## Ruling KM: the causal pipeline's owner decisions (owner, 2026-12-14)

On `MOUNTAIN_BELT_REALISM_STUDY.md` §11.9:

- **O1: "Keep thresholds as tier choice".** Ruling KF's two thresholds choose the full belt or the front tier; the stamp fallback goes. Re-judged on CB-4's sheets.
- **O2: "Accept 224-1 006 m".** The land median target for a 3 200 km belt-centred window (Ruling KJ), from the six real belt windows; the 800 km span is re-derived in CB-3.
- **O4: "One switch-on at the end".** `tect.belt_causal` stays off in `params::defaults` until CB-9, then is turned on once, after the owner accepts the sheets.
- **O6: "Keep per map".** The lowland levelling stays fitted per map (Ruling IH).
- O3 (the planet unit anchor moving metres on land with no belt) is read as covered by Ruling KK item 2's re-baseline; O5 is decided on CB-8's sheets.

## Ruling KN: CB-0's smoothed flanks wait for CB-8 (owner, 2026-12-14)

CB-0 (`05db81f6`) drops the gully term in belt zones behind `tect.belt_causal`; where BR-3 draws no folds or faint ones nothing replaces it (the planet ridge at x4 reads as a smooth tube, the 800 km flank smooths, seed 31337's snowfield loses texture; B1 coherence 4/5 to 1/5; `cartalith-native/docs/evidence/causal-belts-cb0-2026-12-14/README.md` §4). Owner: **"Defer to CB-8".** Rock-aware dissection is what carves that texture back; the image bar for those zones is judged at CB-8, and no gully term is re-added in the meantime. The switch stays off in the app (Ruling KM O4).

## Ruling KO: the phone's MAP tab and the planner's first open (owner, 2026-12-14)

- **The MAP tab keeps switching the domain to CARTO** ("Keep switching to CARTO"), as `_pick_phone_tab` does until MS-3 and `_ms2_probe` leg 11 asserts.
- **The planner's first open keeps the busy card** (`56a40af2`); the Rust warm step that removes the wait goes after the refactor.

## Ruling KP: CB-3's two follow-ups (owner, 2026-12-15)

On CB-3 (`7111185f`, `cartalith-native/docs/evidence/causal-belts-cb3-2026-12-14/README.md`):

- **(a) "Keep planet anchor".** `derived_peak_m` keeps the planet's collision energy under `tect.belt_causal`, although §11.8's early kill trips at 800 km (frozen land 12.7 to 20.2 %, on gate-shut windows whose stamps scale with the anchor); CB-4 replaces those stamps, and the anchor is re-measured after it.
- **(b) "Scale on the old field".** The belt-free ground S0 is normalised over the stamped field's range (the range the map had with its old mountains), so the plains keep today's heights; B13b, B7, B10, B11 and Ruling KI's guide on belt maps are re-measured after it.

## Ruling KQ: the overnight questions of 2026-12-15 (owner, 2026-12-15)

- **(a) CB-5's foreland trough: "Fill and drain it".** Stage 3 is made drainable before CB-5 is tried again: sediment fills the foreland moat and a river drains it along its length, as the Ganges and the Po do. A held corridor and O7 are not taken.
- **(b) Small maps (Ruling KM O1): "Show me the pictures first".** CB-4's 800 km sheets were sent the same evening; whether a front-tier core may rise out of the sea stays open, and CB-4 stays as built behind its switch.
- **(c) Frozen land at 800 km: "Accept 8.3 %"** under CB-4, against 12.7 % in the app; no tuning step.
- **(d) Seed 51203's lakes: "Now, before the refactor".** The fix (`5f5ed043`'s diagnosis) is built behind a §7p switch, checked on several seeds, and the owner sees before and after pictures.

## Ruling KR: small maps' arc cores, judged by realism (owner, 2026-12-15)

Asked, after CB-4's 800 km sheets, whether the mountain core should rise out of the sea on small maps with the washboard ridges fixed in CB-6, the owner answered: "As said the goal is realism". Read as:

- **(a) Yes, a front-tier arc core may rise above sea level** (this closes Ruling KM O1 and KQ (b)), as real island arcs do (Japan, the Aleutians). The bar is a realistic arc, so a chain of islands with gaps passes; matching the old map's unbroken land bridge is not required.
- **(b) The washboard ridges on low plains are a defect**, fixed in CB-6 (folds).
- **(c) Realism decides later look questions of this kind** without asking again; the owner is shown the sheets.

## Ruling KS: folds first, then the rivers that form; CB-5 dropped (owner, 2026-12-15)

Asked "Do you approve changing the order in your Ruling KK to folds first, then rivers, and dropping CB-5's separate main rivers?", with the prototype's sheets (`cartalith-native/docs/evidence/causal-belts-cb5-o8-2026-12-15/`), the owner answered: "Yes sure". This answers O8 (`MOUNTAIN_BELT_REALISM_STUDY.md` section 11.9) and amends Ruling KK's order:

- **(a) New order:** plates, bed stack, envelope with its basins filled by sediment, folds with sediment-floored synclines, geology, then erosion, which carves the rivers that form.
- **(b) CB-5 (separately placed trunk rivers) is dropped**, with no fixed share of older rivers. The sediment fill of Ruling KQ (a) moves into CB-6.
- **(c) Put to the owner with the question, and binding on CB-8:** it must show that erosion keeps those rivers and that they hold still between map resolutions. The fallback is to fix their courses in place, as the prototype's pinned trunks did.
- **(d) CB-6 must fix** the folds that read as contour lines (seeds 12345 and 31337) and the comb of parallel rivers (31337).
- **(e) No river comb** (owner, the same evening: "Watch out for the river combing though, i see it popped up again in the prototype"). It stops CB-6 and CB-8 from landing: no flank of any test world may drain as a comb. CB-R2 is read per flank as well as per world, because a world's median can hide one bad flank, and the frames of every seed are opened for it.

## Ruling KT: Godot 4.8 (owner, 2026-12-15)

WinGet had replaced the machine's Godot 4.7.2 exe with 4.8 in place, and 4.8 cannot export with 4.7.2's templates. Offered a return to 4.7.2, the owner answered: "id rather we update to 4.8 in that case". Read as:

- **(a) The project's editor and export templates are Godot 4.8 stable**, from godotengine's GitHub release only, checked against its SHA-512 list. The editor is kept outside WinGet so it cannot change version by itself (`TOOLCHAIN.md`, "Godot").
- **(b) This is a move, not a feature pass.** Only what 4.8 breaks is changed; new 4.8 features are separate work.

## Ruling KU: rivers cannot be off, so what only served "off" is cut (owner, 2026-12-15)

The owner, on being told that `ViewportHost.set_layer_visible("rivers", false)` had been ignored since F23 (2026-11-21) and that ten probes compared a frame with itself through it: "Rivesr cant be off. So anything that uses that can be cut." Read as:

- **(a) The switch is gone.** `set_rivers_in_map` / `rivers_in_map` (engine and `engine_bridge.gd`), the `"rivers"` arms of `ViewportHost.set_layer_visible` / `layer_visible`, `river_geometry`'s `None` when off, the `rv{}` term of the tile cache key, and `river_geometry_any` (now plain `river_geometry`, the cached one) no longer exist. A saved world or style that carries an old rivers flag still loads, with the rivers drawn (the key was already ignored).
- **(b) Probes.** Deleted because on/off was their subject: `_riverzoom_probe`, `_riverstroke_probe`, `_mouthstep_probe`. Rewritten without a switch: `_rivlake_probe` (geometry plus two pixel checks, a named mutant for each turns it red). The off frame of `_bankframes`, `_rivcolour`, `_rivstyle` and `_shorestep` is the river water removed by `river_opacity` 0, a look value (a Style slider). `_rv3shade` takes one frame per target. Only the layer call was removed from `_fgui4`, `_overlaystyle`, `_rv3cost`, `_gf6lod`, `_rivercomb`, `_small3`, `_rivergap`, `_zoomdetail`, `_lodsweep`, `_ac4` (rivers became roads in its assistant layer test), `_gsw`, `_infotiles`, `_mapdata`, `_zoomcost`, `_p13fix` and `_etf1`.
- **(c) Not cut.** The export dialog's Rivers checkbox stays (it leaves rivers out of an export; the owner is asked whether to keep it), `get_rivers`, river styles, names and the `min_order` filters.
- **(d) Left on purpose.** The Rust `#[func]` diagnostics whose only caller was a deleted probe (`river_rank_cost`, `river_visibility_stats`, `river_realism_stats`, `river_paint_stats`, `river_straightness`, `river_deltas`, `playa_stats`, `set_river_realism_marks`) stay with their Rust tests; one `OUTSTANDING_WORK.md` line asks whether to keep them.

## Ruling KV: the unfinished new mountain ranges can be tried in the app (owner, 2026-12-15)

The owner: "what is still outstanding? Because I love the new mountain range work and I'd like to see incorporated what we got so far". Read as:

- **(a) `tect.belt_causal` is offered**, as World ▸ Tectonics ▸ "New mountain ranges (early version)" and to the assistant. It runs what is built: CB-0 to CB-4.
- **(b) It stays off for new worlds** until CB-9 turns it on once (Ruling KM O4 stands), and off for a save without the key. Ruling KS (e) stands too: CB-6 and CB-8 still do not land with a river comb; this version has one on some flanks, and the owner is told so.
- **(c) No promise of a stable world.** Later milestones change what the switch generates, so a world made with it on will not regenerate the same after them.

## Ruling KW: four owner questions of 2026-12-19

Asked the open owner questions before the refactor, the owner answered:

- **(a) The export dialog's Rivers checkbox goes** ("Remove it"). With Ruling KU, rivers are never left out of a map or an export.
- **(b) Android's 3D tile-layer memory** (`View3DGate.LAYERS["standard_phone"]`, 34 MB): "3, but instead of testing step by step we should see if we can just tie it to a percentage of available memory". Read as: decided after the refactor with 3D-7, and the budget is to be designed as a share of the device's available memory rather than a fixed figure tuned step by step.
- **(c) The eight river diagnostics with no caller since Ruling KU are cut** ("Cut them"): `river_rank_cost`, `river_visibility_stats`, `river_realism_stats`, `river_paint_stats`, `river_straightness`, `river_deltas`, `playa_stats`, `set_river_realism_marks`.
- **(d) Fix before CB-9:** the belt worlds that `hypsometry_kq` lifts above Ruling KM O2's span (seeds 42, 1 and 300125 at 3 200 km, 1.12-1.68 km median) are brought back inside 224-1 006 m while keeping their lakes, before the new ranges become the default.

## Ruling KX: what "no river comb" means (owner, 2026-12-19; answers O9)

Shown that real mountain flanks without folds (Peru's Pacific side, the Sierra Nevada's west side, central Chile) also drain as parallel rivers, one big river every 41-56 km, and that no real flank passed CB-R2 as written (`cartalith-native/docs/evidence/causal-belts-cb6-flanks-2026-12-19/`), the owner chose:

- **(a) A comb is drainage denser than real flanks.** Parallel rivers pass when they are no closer together than on real mountainsides. This refines Ruling KS (e).
- **(b) CB-R2 is read as Hovius defined it** (flank half-width over mean outlet spacing; *corrected 2026-12-19: first recorded inverted, as "mean outlet spacing over flank half-width"*), with the limit **1.86**, the top of the real readings. The old reading and its 1.91-2.23 band are retired.
- **(c) Flanks without folds move to CB-8.** CB-6 is judged on its folded flanks; bare flanks must pass at CB-8 (erosion carves the rivers), and CB-9 still does not switch on until every flank of every test world passes.

## Ruling KY: a stream town keeps the map's drawn width and its ports (owner, 2026-12-19; answers the RR-T2 question)

Shown that stream-ranked river towns are common (47-60 per world at 384 cells; `cartalith-native/docs/evidence/rr-t2-stream-towns-2026-12-19/`) and that with `civ.bank_sites` on (the default) Ruling HM's width floor gives them the map's drawn width, so they pass the quay and harbour gates (`build_embankment_with`, `build_harbour`, `river_w < 12 m`) that Ruling HE meant to close to streams, the owner chose:

- **(a) Keep as is:** the port gates stay on width, so a stream drawn wide enough gets a quay and harbour. Ruling HM wins over HE's "a stream gets no port" where they meet. No generation change.
- **(b) A stream keeps the map's drawn width inside the town;** no house sits on drawn water.

## Ruling KZ: CB-R2 does not judge a coast that cuts across the folds (owner, 2026-12-19; answers O10)

Shown that CB-6 round 4 passes CB-R2 (limit 1.86) on every folded flank but one, 1 600 km seed 12345 `0+`, whose front is a bay coast cutting the belt across the strike so the synclines reach the sea side by side (`cartalith-native/docs/evidence/causal-belts-cb6-folded-2026-12-19/`), the owner chose: **CB-R2 does not apply to a front that cuts across the strike** (a ria coast: south-west Ireland, Galicia). Hovius measured fronts that run along the strike. Such flanks are judged by eye on the frames. CB-6 may be built in Rust from `MOUNTAIN_BELT_REALISM_STUDY.md` §11.10 round 4.

## Ruling LA: the plate border is drawn outside the world; seed 2's arc accepted; O11's early uplift tested; Chronos's one block is all (owner, 2026-12-20)

Asked in the morning of 2026-12-20 after the night's lanes (Fable advised on (a) and (c) under the owner's night rule):

- **(a) The plate border is drawn outside the world, around the full raster, so it covers no cells.** Towns were placed under it, without pin, plan or click target (8 of 56 larger stream towns on 483920 at 384 cells; `cartalith-native/docs/evidence/rr-t2-stream-towns-2026-12-19/` "Third pass"). **An exported image grows by the border's margin; map pixels stay 1:1.** No generation, seed, save or `URBAN_RULES_VERSION` change; default-look render goldens re-baseline. Touches `render.rs` `apply_border`, `border_cover_f`, `lib.rs` `get_border_inset_frac`, `map_overlay.gd` `_interior_rect` and its call sites, the export band tests.
- **(b) Seed 2's island arc (round 2, `9698abd4`) is accepted as it is:** it lost its south-west chain of 4-5 islands for one island, a hook and islets with about 150 km of empty shelf; real arcs have gaps.
- **(c) O11 (wide bare flanks, `MOUNTAIN_BELT_REALISM_STUDY.md` §11.9; thrust-sheet round `cartalith-native/docs/evidence/causal-belts-cb6-sheets-2026-12-20/`):** test "part of the uplift stands from the start" (`pre`) on every flank as a CB-8 item before adopting it. The owner asked to see the sheets' before/after frames before deciding the rest (sheets for the two width failures, the land-locked-sea flank, the 483920 regression, reading 1.86 only within real width); those stay open.
- **(d) Chronos:** the one live block in `Timeline Summary` (21 items) and the dated table in `EBSS Home` are all the owner meant; the two in Obsidian's trash are rightly not read.
- **(c), later the same morning:** looking at the sheets' frames (`frames/cb6s_31337_west.jpg`, `cb6s_12345_worst.jpg`, `cb6s_heldout_region1600_s483920_draw1.jpg`; columns 1 stage 5, 2 stage 5 + CB-8's candidate erosion, 3 stage 5 + sheets, 4 sheets + the same erosion), the owner said columns 2 and 4 look most realistic and leaned to **column 4**, asking the advisor to check. **Fable (advisor) agreed:** columns 1 and 3 are undissected whalebacks no real belt shows; on 31337 column 4 gives strike ridges with trellis drainage (Zagros, Sub-Andean, recalled) where column 2 drains dendritically; on 12345 and 483920 the two look alike. So the target is stage 5 + sheets (`sh=110+in=0.5+long=1`) + the CB-8 candidate erosion, pending the owner's confirmation. Fable's points the owner may not have noticed: 31337's south-east comb is thinner, not gone; the sheets are symmetric where real ones have a steep front limb; at 800 km sheet ground still reads as contours (coherence 0.68-0.75); erosion depth depends on cell size; straight ruled river strokes on the flats in every column. Open for the owner: exempt 12345 `2+` (enclosed-sea front) as KZ did; a minimum outlet count or spread before a flank is read (settles 483920's 2.99 on 4 clustered outlets, which looks fine by eye); next, early uplift re-run with the sheets on every flank before any build specification (consistent with (c)).
- **(e), on the owner's return the same day:** **column 4 is confirmed** as the target (stage 5 + thrust sheets on wide bare flanks + the CB-8 erosion); the sheets may get a build specification behind a switch, their CB-R2 verdict deferred to CB-8.
- **(f) Of Fable's package for O11, the owner accepted two parts:** (1) make CB-8's erosion independent of cell size **first**, before tuning anything else; (2) **CB-R2 ≤ 1.86 binds only on flanks with 6 or more outlets**; flanks with 3-5 are judged by eye. Not accepted (left open): judging the land-locked-sea flank (12345 `2+`) by eye, and setting early uplift aside.
- **(g) Main:** the town-wall commits (`76208600`, `a49f4066`, `68d6de98`, `b3c21eaf`, `7d1e81b7`) failed verification three times; the owner chose to **restore the wall code to its pre-wall content on the branch** (one commit, no force-push), move main past the verified work behind it, and re-apply the wall once it passes.
- **(h) The land-locked-sea flank (12345 `2+`, 2.46 on 12-14 outlets) is judged by eye, temporarily,** until the lake and basin work shows whether the comb or the small enclosed seas are the unrealistic part. Not a KZ exemption.
- **(i) Early uplift (`pre`) is re-tested after the scale-independent erosion,** kept as an option meanwhile.
- **(j) Every row that needs the owner and a device moves to after the refactor** (3D gestures and tile streaming on the 6T and Pad, zoom-fill timing on the phones, the in-session vault badge, the keyboard and Seed field with the cover off, the 004 hang re-check on the OnePlus 12, and the rest of "Device passes"): none blocks the refactor, and the refactor changes the code they test. **Pen haptics cannot be tested on the Pad** (owner): that row is dropped for the Pad; haptics on the phones come later, and may be verified with the phone's own motion sensors (accelerometer) rather than by hand.
- **(k) The straight-shore wall does not land until 483920 #7 and #10 are straight too** (round 4 straightened #3 but left #7 and #10 on their stepped walls because a straight line ran under houses).
- **(l) CB-8's erosion is `net+smooth`** (drainage area on a fixed 1.5625 km grid, smoothed between blocks; `cartalith-native/docs/evidence/causal-belts-cb8-cells-2026-12-20/`): cuts 0.92-1.04 as deep at half the cell size; no binding failure on any design surface under (f) and (h).
- **(m) Valleys finer than 1.5625 km on 800 and 1 600 km maps come from a later detail pass** (BR-6 / LOD detail, after CB-9), not from CB-8.
- **(n) 1 600 km 71077345 `1+`** (1.96-2.05 on 5 outlets under `net+smooth`) is judged by eye under the 6-outlet rule (f).
- **(o) The thrust sheets' build specification** (study §11.10, S1-S9) is reviewed by an independent Opus agent in place of the owner; if it passes, the sheets are built in Rust.
- **(p) Thrust sheets on forearc ground are accepted as a subaerial accretionary prism** (Makran, the Olympic Mountains; Davis, Suppe and Dahlen 1983), a deliberate departure from round 4 row 3 (no fold train on a forearc); washboard on low ground (Ruling KR (b)) is read by the spec's 'Low ground' bar on the frames. The 15 review edits of 2026-12-20 are applied; the sheets are built in Rust after them (owner, 2026-12-20).
- **(q) Round 4 of the straight-shore wall may land if its verifier passes it** (it straightens 483920 #3); straightening #7 and #10 moves to after the refactor, where world-scale terrain should help (owner, 2026-12-20). This replaces (k).
- **(r) Rock types inform what the tectonics generate, not only how erosion cuts** (owner, 2026-12-20): CB-7's lithology is an input to the belt's structure (where folds, thrust sheets and their spacing and width form, e.g. weak cover folds, strong basement thrusts; Ruling BH's geology-first order) as well as to CB-8's erosion. CB-7 starts with a short study of which structural choices lithology should drive, with sources, before its build spec.
- **(s) BR-6 (close-up belt detail, including valleys finer than 1.5625 km, item (m)) moves to after the refactor,** beside world-scale terrain and zoom detail (owner, 2026-12-20). Before the refactor the mountain chain is CB-8 and the sheets in Rust, CB-7 (study first, (r)), KW (d) heights, then CB-9.
- **(t) The sheets' forelimb bar is read only on sheets over 50 m** (owner, 2026-12-20): on 12345 the sheets stand at a median 17 m on flat ground and read 0.95-0.99 (the prototype fails too); sheets that low are invisible on the map.
- **(u) The sheets' CB-R4 bar counts closed-basin area on sheet ground, which must not grow** (sheets on minus off), not the basin count: a sheet that splits a basin passes (1 600 km 31337: 441 → 413 km²), a new hollow fails.
- **(v) Forearcs depend on trench sediment** (owner, 2026-12-20; Clift and Vannucchi 2004): about 4 in 10 margins are accretionary (thrust sheets, prism rock), the rest a bare crystalline forearc; this takes sheets off some wide flanks that O11's sheets now cover. CB-7 §11.11 carries it.
- **(w) CB-7's erosion contrast is c = 1** (the literature's landscape range; G6 passes on 3 of 3 worlds).
- **(x) The mature look stays:** 39-84 % of fold crests breached is accepted; LB-1's competent member keeps its thickness.
- **(y) Owner's read of CB-7's frames** (2026-12-20, `causal-belts-cb7-study-2026-12-20/frames/`): on 3 200 km 4242 the rock-aware columns (rock c=1, and rock with vergence) look best; on 1 600 km 71077345 the rock-blind column looks best. CB-7's spec review must find what makes 71077345 worse with rock (the study names a continuous strike valley along the forearc-granite / fold-belt contact and a smoother granite forearc) and say whether G-R6 (prism rock on the outer forearc) and (v) (forearcs by trench sediment) fix it, with frames, before CB-7 is built.
- **(z) LB-1's competent member is 1.3x its study thickness (0.25-0.57 km), replacing (x)'s "keeps its thickness"** (owner, 2026-12-20, from frames at today / x1.3 / x1.5 / x2 / x3 in `C:/cw/cb7m/`: crests kept on 4242 12 / 14 / 18 / 31 / 57 %, on 71077345 43 / 61 / 68 / 82 / 94 %). A Fable realism read against real belts is requested; CB-7 §11.11 carries 1.3x unless that read changes the owner's mind.
- **(aa) Fold spacing stays coupled to the competent member** (owner, 2026-12-20): at 1.3x thickness (z) the folds also widen 1.3x (L3: spacing 27 x member x 1.3), as buckling theory has it; CB-7's review re-renders the chosen look with the wider folds before the build.
- **(ab) Fable's four realism faults are must-fix items for CB-7's spec review** (Fable read 2026-12-20): (1) the knife-edge strike valley at the granite contact on 1 600 km 71077345 (real ones are wide lowlands segmented by transverse rivers; grade the contact, e.g. a schist or fault band, or prism rock per (v)); (2) breached folds leave speckle instead of paired limb ridges, zigzags at plunging noses and synclinal mountains (Hack 1960); (3) ruler-straight rock contacts (cream trapezoid, constant-width gneiss and schist ribbons); (4) a too-smooth, blank granite forearc. Each needs frames before CB-7 is built.
- **(ac) CB-8 carves only inside the belts' drawn zones, with a soft fade at their edge** (owner, 2026-12-20, from the verifier's frame of 800 km 4242): far lowlands keep today's look; no straight seams where carving stops.
- **(ad) Seed 12345 is judged by eye for the thrust sheets** (owner, 2026-12-20): the forelimb bar under (t) (3 200 km, 1.02-1.11; the prototype fails too) and the basin-area bar under (u) (1 600 km, two NONE basins merge, +65-70 km²) bind on the other worlds; 12345's enclosed seas and flat ground are read on the frames.
- **(ae) CB-8's inland hollows are filled or breached before carving** (owner, 2026-12-20): on 1 600 km 483920 CB-8 routed a valley network into three small below-sea hollows that are not the ocean, and `build_water_bodies` then pooled it into a ~3 700 km² branching lake; fill or breach such hollows before CB-8 so they stop being destinations.
- **(af) CB-7 review answers** (owner, 2026-12-20, from the review frames `review_crop_*` of `9144ef08`): (1) LB-B5's 10 % cap counts gneiss only; the isograd schist band along an arc's inner fold belt is allowed (it fixes 71077345's knife-edge valley, 339 → 56 m); (2) the fractured-crystalline factor F = 0.5, as published (forearc relief 301 m); (3) the one-cell outcrops and the band's edge that read as etched lines on 1 600 km 71077345 get a wider-outcrop study before the build; (4) the basement arch's straight zone edge is fixed by warping the zone lookup in Rust, framed before landing.
- **(ag) CB-8 cuts only to sea level, and the belt outline is warped** (owner, 2026-12-20, after the Opus check of `08f08a23`): (1) CB-8's implicit step takes a sea receiver's base level as `max(h_r, sea)`, not the sea floor's depth (which flattened steep coasts; a 182 m step on 1 600 km 4242); (2) the zones' drawn outline, where the carved texture stops in straight segments, gets a noise warp, like the rock-edge warp of (af) (4). Both land in the same build as (ae)'s hollow fill.
- **(ah) Build in Rust, tune in Rust; no Python prototypes by default** (owner, 2026-12-20: "Isn't it easier to just build it in rust, test, adjust?"; "I don't want to waste tokens"): the causal belts' Rust and the `mrb_belts` harness now measure every bar and render frames, so changes go straight to Rust behind the switch and are adjusted there; a Python prototype only for a wholly new design question, and only after asking the owner. The CB-7 outcrop study already running finishes (stopping it would waste what it has spent); CB-7's build then goes to Rust directly.
- **(ai) The belt outline warp goes into CB-7's build; lakes are judged at CB-9** (owner, 2026-12-20, after `34d30bde`): (1) CB-8's straight stop follows the stage-5 rise, so the warp is applied where the belt draws its zones and `E` (G-R10 (b)'s warp, extended from zone 3 to every zone edge), built with CB-7; (2) CB-8 now leaves fewer lake cells than base on 4 of 5 worlds (closed dips above sea get outlets); judged by eye on the frames at CB-9.
- **(aj) Deep enclosed pits inside a belt are judged at CB-9 by eye** (owner, 2026-12-20, after the Opus check of `34d30bde`): on 3 200 km 12345 stage 5 leaves pits 4-7 km deep inside the mountains (one 369-cell slot floored at −2 275 m, rims ~4.8 km); CB-8 now leaves their rims standing where the fade build canyoned them, which is what moved 12345 `2+` (2.09 → 2.75). Judged with 12345's land-locked seas (LA (h)) on the CB-9 frames; fixed only if they look wrong.
- **(ak) The owner judges the causal belts by eye on full-resolution worlds; bars guide, frames decide** (owner, 2026-12-20: "build a few worlds at region and world at different km ranges and you send me the highest resolution images and I say okay or nay and if further research or agent time is needed for the visuals"). After CB-7's build (`dc13ccf1`), worlds at 800, 1 600, 3 200 km and a whole world are exported at 8 192 px with the belt switches on and off; the owner's yes/no on each decides what gets more agent time. The three CB-7 answers given just before (the late stages read rock at the network's scale; investigate the three new CB-R2 flanks; fix G10's reader, not the band) are held until that review says which still matter.
- **(al) Exports past 8K keep 8K's symbol size** (owner, 2026-12-20, after the all-layers 32K export: "No labels should be smaller. I believe the same size as at 8k would be okay"): labels (and the pins and marks that scale with them) stop growing at the 8 192 px export's gain; a 16K or 32K export draws them at the pixel size an 8K export does, so the larger image shows more map around the same-sized names.
- **(am) The eye review passes: no nay** (owner, 2026-12-20, on the full-resolution review set of Ruling LA (ak): ten 8K exports of five worlds with the causal belts off and on, the five close-ups, the 16K and 32K exports and the all-layers 32K: "So far it looks okay", then "Couldn't find a nay"). Read under (ak), which made the owner's eye the test: no further agent time goes to the belts' look before CB-9. CB-7's three held answers (the 800 km dotted band edge, whose cause the Opus verifier of `dc13ccf1` re-traced to CB-8's ramp across the kappa step; the three new CB-R2 flanks; G10's reader) do not block CB-9; they move to after the refactor with BR-6 and the close-up detail.
- **(an) KW (d) under CB-9** (owner, 2026-12-20, on `cartalith-native/docs/evidence/kw-d-heights-2026-12-20/README.md`): KW (d) needs no remap fix, since every CB-9 world's median is in span (`hypsometry_kq` does not run under `belt_causal`). The lake cells CB-9's unprotected substrate levelling loses (64-91 % kept) are judged by eye at CB-9 ("Judge at CB-9"). The two belt effects, 71077345 at 800 km losing its lakes (445 cells to 0-1) and 4242 at 1 600 km's frozen land falling from 7.9 % to 1.0 %, are investigated now, before CB-9 ("Investigate now").
- **(ao) High basins inside belts keep their lakes** (owner, 2026-12-20, "Keep them", on `cartalith-native/docs/evidence/cb9-belt-effects-2026-12-20/README.md`): CB-6's `fill_own` drains every basin a belt owns, including enclosed high basins that on Earth hold lakes or salt flats (Titicaca on the Altiplano, Tibet's salt lakes, Iran's playas); without it 42 at 3 200 km keeps 207 lake cells, not 75. CB-6 changes so enclosed basins inside belts hold water (a lake, or a salt flat where the climate is dry), before CB-9.
- **(ap) CB-9's toggle** (owner, 2026-12-20, on `cartalith-native/docs/evidence/cb9-prep-2026-12-20/PLAN.md`): (1) "New mountain ranges (early version)" is **hidden** once the causal belts are the default ("Hide it"): the new ranges are how worlds are made, and an old save keeps the ranges it was generated with (the "Update to the new rules" card is the way to move one on). Hiding it changes the offered count and the pinned `NOT_OFFERED` list, in the same change. (2) `tect.belt_causal`, `tect.belt_sheets` and `tect.belt_rock` move **together** wherever one is set ("All three together"), so no surface, including the update card, can make the half pipeline (causal belts without sheets or rock) that the app never ships.
- **(aq) High belt basins wet end to end: after the refactor** (owner, 2026-12-21, on `cartalith-native/docs/evidence/cb6-belt-basins-2026-12-20/README.md`): (ao)'s premise did not hold at the symbols. Most of 42's 207 lake cells are the foreland moat, which Ruling KQ (a) fills and drains (it stands), and true high basins kept by CB-6 are drained later by the shared passes (`integrate_drainage`/`basin_routing`/`carve_rivers`, CB-8, `breach_belt_pits`, stream power, glacial). CB-6 stays as it is for CB-9. Keeping high basins wet, by exempting them in those passes, is one Opus xhigh lane after the refactor with BR-6, with its own CB-R2 reading; the proposed threshold is 100 km² and 50 m (a labelled judgement under Lake Prespa, to be checked against a source).
- **(ar) The grey bar is fixed as default behaviour, no switch** (owner, 2026-12-21: *"Fix the grey bar"*, then *"Shouldn't be behind a switch, default behaviour"*): `stamp_one_crater` clamps only the cells a crater changed, and only at 0, wherever H2's soft top is on (`tect.orogen_relief`, on in the app); `soft_ceiling` owns the top. The reference clamp stays only where nothing is above 1 (the JS goldens), so no golden moves. Saved worlds regenerate with the fix (disclosed, DECISIONS §7p). Built `de708efd`; evidence `cartalith-native/docs/evidence/volcano-bar-4242-2026-12-21/`.
- **(as) Pick what's drawn on top** (owner, 2026-12-21: *"Pick what's drawn on top"*): Ruling EW item 4 amended (see there). A press inside a mark's drawn shape picks the mark drawn on top; the nearest-anchor rule is kept for presses in a hit pad only.
- **(at) The moat fix is reverted for the build** (owner, 2026-12-21: *"Revert it, build"*): `ae0bfd11`'s `slope_away` cleared the counter-slope at the mountain foot but drew straight escarpments up to 347 m and 45° parallel rivers (Opus check `e33ba010`). The code is back to `680d50f6`'s (`81b2c2c3`'s toe and edge fix stays); the redesign is `POST_REFACTOR_DECISIONS.md` item 5.

## Ruling LC: the refactor fixes its findings first, and realism decides the simulated map (owner, 2026-12-21)

*(Named LC, not LB, because "LB-1" and "LB-3" already name belt milestones.)* Given during phase R0 of the codebase
refactor (`CODEBASE_REFACTOR_PROPOSAL.md`), after the census (`cartalith-native/docs/evidence/refactor-r0-2026-12-21/`).

1. **Findings are fixed with the refactor, preferably before it** (owner: *"Things that need fixes from your findings
   should be fixed with the refractor. Preferably before hand."*). A phase **R1.5, pre-refactor fixes**, runs before
   R2: each fix its own small, verified commit, default behaviour without a switch (Ruling LA (ar)); the gate baselines
   are re-recorded after the batch, so R2's identity gates compare against the fixed tree. A structural R2 step still
   never changes behaviour.
2. **Realism is preferred for the simulated map and geology; deviation from the current baseline is accepted** (owner:
   *"The idea for the simulated map and geology is that realism is preferred. If that causes deviation on the current
   baseline - this is an accepted consequence."*). "The current baseline" is the pre-refactor app worlds recorded in R0
   (the `coast_detail` digests, the `device_stage_bench` digest, the GUI frames): those may move for a realism fix.
   Each such fix still carries its evidence: the physical reason, cited; a measurement on a ruler the project already
   has (DEM coast metrics, the hypsometry curve, the belt study's measures); frames looked at at several zooms (zoom
   gains detail; image quality must not get worse).
   - **Not changed by this ruling:** JS goldens never move (`DECISIONS.md` §7p); a realism fix that would move one is
     off in `WorldParams::defaults` and on in `params::defaults`. Accidental differences between duplicate
     implementations (a 1-ULP raise against `1e-6`, `1.4142` against `SQRT_2`, `.hypot` against `js_hypot`) are
     correctness or parity choices, not realism, and are decided per family with a stated reason. Rows parked until
     after the refactor (the moat, lake loss, CB-T, BR-6; `POST_REFACTOR_DECISIONS.md`) stay parked; a fix that overlaps
     one is flagged to the owner, not folded into R1.5.
   - **Still owner questions:** realism against speed, realism against user data or old saves, and cases where it is
     unclear which version is more realistic.
3. **Regenerate keeps the user's own marks** (owner, 2026-12-21, "Keep them"): `release_world` today drops the user's
   icons, labels, infrastructure and colour paint on every regenerate; R1.5 keeps them where they still apply (same
   seed and size); a new world still starts clean.
4. **The `cargo deny` advisories are fixed in R1.5** (owner, 2026-12-21, "Yes, in R1.5"): 16 RustSec findings (`zip`
   8.6.0, `serde_json`, `zstd`) and 4 yanked serde crates, upgraded before R2, each its own verified commit with saves
   and goldens identical, never inside a structural step. This is the owner ruling that the `Cargo.toml` edits need.
5. **The Windows export excludes the probes and `tools/`** (owner, 2026-12-21, "Exclude them"): the Windows preset's
   `exclude_filter` matches the Android one, within the owner's standing probe-scene authorisation for
   `export_presets.cfg`; confirmed by listing the `.pck`.
6. **Refactor timings are PC only for now** (owner, 2026-12-21): the 6T before/after runs when the owner is home and
   says so; the standing no-device rule holds.
7. **The design's owner questions** (owner, 2026-12-21, on `REFACTOR_DESIGN.md` §10, Q-1 to Q-9 and FX-10):
   - **Q-1 (b2), carve last:** river carving moves after the last terrain pass, so the drawn network (stream order,
     river mask, river floor) matches the final surface (not Fable's default, re-derive without carving).
   - **Q-2 (b3), land now:** a closing climate and flow refresh after the last terrain writer lands in R1.5; lake
     counts are recorded before and after; up to 10 % more generation time on the PC is accepted.
   - **Q-3 (a4), accept:** civ reads the rock column; old saves open unchanged, and only an explicit re-populate gives
     the rock-aware result.
   - **Q-4, the narrow no-break space (U+202F)** is the one thousands separator in the whole UI.
   - **Q-5, yes:** new crates `cartalith-render` and `cartalith-app`; `params` moves into `cartalith-engine`.
   - **Q-8 (b4), measure then exempt:** river-mouth cells are exempted from Ruling IH's coast hold only if they exist
     and the coast metrics do not get worse.
   - **Q-9 (a1, a2), fix in R1.5:** the orogen relief and dissection outside the causal belts' zones become rock- and
     fold-aware before R2 (not Fable's default, park), an Opus xhigh lane; overlaps with the parked moat and BR-6
     rows are flagged, not folded in.
   - **FX-10, switch:** `js_hypot` / `js_exp` on every parity-bound path; app worlds may shift.
   - Not asked, Fable's defaults stand: Q-6 deletes the 14 unreferenced `#[func]`s after a dynamic-reference search;
     Q-7 (only if it arises) GDScript wins for `plates_for_km`, Rust for `overlay_adjust`.
8. **The pipeline follows a correct causal order; no landform looks like an afterthought** (owner, 2026-12-21: *"Make
   sure that the simulation pipeline follows a correct causal order, so things like volcanoes and craters wont look
   like an afterthought (pristine)."*). Every landform is placed before the processes that act on it during its
   lifetime, and is weathered by its own age: an old caldera, supervolcano, dome, maar, flood basalt, lava bench or
   crater goes through erosion, diffusion and drainage like the ground around it; only a feature young enough to be
   fresh (an active cone, a recent crater, by its recorded age) may stay sharp. At R0 the late stamps run after
   erosion (`pipeline_dataflow.md`: S21 `fill_edifice_pits`, S23 `late_kinds`, `dry_active_craters`,
   `lava_benches`; *corrected 2026-12-21 at the code: S13's calderas and supervolcano run before erosion, the flood
   basalt moves no cell, and the pristine look comes from age-blind weathering, `CAUSAL_ORDER_DESIGN.md` §0*); R1.5 re-orders
   them or ages them in place, with frames at several zooms as the evidence, and the stage graph test of T8 pins the
   order afterwards.
9. **Item 8 covers every feature in the generation pipeline, not only volcanoes and craters** (owner, 2026-12-21:
   *"This should count for all features in the generation pipeline. Ask fable for the correct causal order and check
   with me on processes."*). Fable (FABLE-ALLOWED, refactor) designs the correct causal order for the whole pipeline
   (`CAUSAL_ORDER_DESIGN.md`); the owner confirms it process by process before R1.5 builds it.
10. **Answers on the Opus review** (owner, 2026-12-21, on `REFACTOR_DESIGN_REVIEW.md`):
    - **T8 first:** `generate_terrain_inner` is split into named stage functions with no behaviour change (proven
      identical against R0) before R1.5's re-orderings, which then move named stages. This one step precedes the
      fixes, reversing item 1's order for it alone.
    - **Regenerate keeps all user-made data** (extends item 3): on a same-seed, same-size regenerate, marks, points of
      interest, custom pins, frozen towns, vault timelines and links, timeline start and end, events, snapshots,
      sculpt, civ tools and forced lakes survive; only generated data is rebuilt; anything that no longer fits is
      flagged, never deleted.
    - **The Windows export drops editor-only addons too** (extends item 5): one exclude list on both presets
      (probes, `tools/`, editor addons), confirmed by listing the `.pck`.
    - **RX-05: re-pattern, keep dormant:** stream-power uplift is patterned on the belt envelope so it is causal if
      ever turned on; its strength stays 0 and Ruling BY stands.
11. **The causal order, process by process** (owner, 2026-12-21, on `CAUSAL_ORDER_DESIGN.md`, all as recommended):
    CO-1 every volcano weathered by its own age (including the deep-zoom tile furrows); CO-2 volcanoes under 10 000
    years laid down after the ice and erosion, built as its own step after the owner has seen CO-1's frames (still
    declinable then); CO-3 calderas and the supervolcano stay before erosion, rims and floors aged; CO-4 each crater
    weathered by its own age and setting, re-calibrated against dated real craters, the calibration sheet shown to the
    owner before a constant is pinned; CO-5 maars and domes aged by their volcano, same count; CO-6 the ice and every
    optional erosion pass before the rivers are traced; CO-7 pit fill, belt breach and coast hold before the carve, so
    the carve is the last terrain write (flank lakes and river mouths measured); CO-8 the closing climate and flow
    after the carve on every app world, plus a climate before the ice; CO-9 rock resistance before the mountain relief
    (Q-9); CO-10 the levelling spares craters on maps with no belt; CO-11 every stage in §3.12's keep table stays.
12. **`REFACTOR_PLAN.md` approved; code work starts** (owner, 2026-12-21, "Approve, start"): R2-0's test-only gate
    harnesses and T8's identity split begin; R1.5's owner gates (CO-1's frames before CO-2, the crater calibration
    sheet, OG-6 the zip version) still come to the owner. With it:
    - **D-2, a switch for an R1.5 fix is on when absent from a save** (an amendment to `DECISIONS.md` §7p, recorded
      there): old saves regenerate with the fixes.
    - **NQ-1, sculpt is re-applied after a same-seed regenerate**; Ruling JR's lock warning stays only for a
      regenerate that does not keep data, with its wording corrected.
    - **NQ-2, civilisation edits are user-made data** (roster, custom religions, renames, place extras, added years,
      conflicts, world name): re-applied by stable keys after a regenerate or re-populate; what no longer resolves is
      flagged, never deleted.
    - NQ-3 not asked; the plan's default stands: Fable review 1 after T8.
13. **The owner's eye is the gate for every world-moving R1.5 change** (owner, 2026-12-21: "comparing with the before
    refractor and after will not lead to a positive result. Might be better if the human factor is used her as a visual
    check? For the gui nothing really moves tho."). Before/after digests gate only the steps meant to move nothing (T8,
    R2, R3; the GUI frame gate throughout). Each block-D item that moves a world shows the owner its §5 frames before and
    after at four zooms with its ruler's numbers, and its switch stays off until the owner has seen them
    (`REFACTOR_PLAN.md` OG-10).
14. **The export's 2154x1642 is correct** (owner, 2026-12-21: "is placed around the map that measures the 2k
    resolution"): the map border is drawn around a 2048-wide map, so the export probe's "decodes at 2048 px wide" checks
    (`exportdialog`, all forms) are wrong and are corrected in FX-12 to measure the map inside the border. The probe's
    other two failures (a named look leaving the exported pixels unchanged, the overwrite target left at 5 bytes) are
    still triaged in FX-12. Frames: `cartalith-native/docs/evidence/refactor-r2-0-2026-12-21/failures-review/`.
15. **No "duplicate civilisation pass" is removed** (owner, 2026-12-21: "there is an initial civilisation pass that
    drops settlements based on terrain/resources/etc and a second pass that does additive settlements or in other words
    the settlement network that forms around bigger places"). `REFACTOR_PLAN.md` FX-05 is withdrawn: in
    `compute_civilisation`, `ways0` is consolidated from the base network before the junction hamlets and villages are
    appended, and the second `consolidate` runs on the grown settlement list. Any later step that merges civ passes
    (R2 T2, T7, X1) must keep both the placement pass and the additive network pass, and say so in its brief.
16. **Duplicates are sorted before anything merges, and near-duplicates go to Fable and the owner** (owner, 2026-12-21:
    "the near duplicate might need either me or fable or both to catch properly. I mean double lake code could be a near
    duplicate"). A read-only audit (Opus) classes every duplicate the plan names, plus the families the census missed
    (lakes first: water bodies, fill, balance, forced lakes, drawn lake shapes), as **true duplicate** (same inputs, same
    job: merged in R2 as identity), **separate pass** (different data or causal place: kept, and the code says so, item
    15) or **near-duplicate** (almost the same, a real difference). Every near-duplicate goes to a Fable review
    (FABLE-ALLOWED: the refactor) that says which behaviour is right and why, then to the owner (`REFACTOR_PLAN.md`
    OG-11). Merging a near-duplicate changes output, so it is a block-D world-mover with OG-10's frames, never an R2
    identity step.
17. **OG-1, the product defects FX-12 found** (owner, 2026-12-21; evidence
    `cartalith-native/docs/evidence/refactor-r1.5-fx12-2026-12-21/README.md`):
    - **e1, Stylus tester:** the window keeps its size and its content **scrolls**, so the four readouts and Reset
      below 600 px are reachable (`stylus_tester.gd`).
    - **e2, Generation rules on the tablet:** fixed so the footer stays inside the window and only the panes grow or
      scroll (`generation_rules_window.gd`).
    - **g1, status bar:** a fixed height, so the "stale" slot no longer grows it by 1 px.
    Each is an FX-12p row in block C. Every other red was a probe, fixture or timing fault: fixed in the probes, never in
    the product.
18. **OG-11, the near-duplicates** (owner, 2026-12-21, on Fable's review,
    `cartalith-native/docs/evidence/refactor-dup-audit-2026-12-21/FABLE_REVIEW.md`; built as it recommends):
    - **Fixed, lakes:** L-05 (atlas export passes the forced-lake mask), L-06 (no paint on forced lakes in a project
      opened without a civilisation layer), L-07 (restored maar lakes get the water-edge band).
    - **Fixed, world seam and craters:** L-13 (a lake across the seam has one name, a label on each visible half; first
      read how a user's rename of a generated label is keyed), F-04 (flank pits wrap on world maps), F-14 (dry crater
      floors read the classifier's ocean).
    - **F-05 / O-09 is fixed in R1.5, after C-2** (the belt breach wraps, with one ocean rule). Only this part of
      `breach_belt_pits` leaves the parked row: lake loss itself stays parked (`POST_REFACTOR_DECISIONS.md` item 1).
    - **Approved as a set:** fix S-04, H-02 and L-08 (gate only); merge S-02 (inside FX-13), S-03, S-05 and X-08 (inside
      FU-01, in the terrain form); keep every other NEAR row, with a comment saying why.
    - Every item that moves a world or a frame still goes to the owner first (OG-10).
19. **Three questions from the documentation pass** (owner, 2026-12-21):
    - **NQ-6, domes and maars may be sited near a world map's seam**, as everywhere else: `late_kinds` learns `world`.
      A world-mover, built with the volcano steps of block D, frames first (OG-10).
    - **NQ-5, a saved heightmap with a cell that is not a number opens, is repaired and warns**: bad cells are filled
      from their neighbours, the user is told how many, and the file is left alone until they save. First measure what
      the app does today.
    - **`CLAUDE.md`** may name `claude/codebase-refactor` as a push branch and have its refactor rows corrected.

    **NQ-4 (the coordinator's reading of OG-10, not a new decision):** a world-moving change without a switch waits on
    its own branch, unmerged, until the owner has seen its frames.
20. **OG-3, the crater calibration sheet is approved** (owner, 2026-12-22, on
    `cartalith-native/docs/evidence/refactor-r1.5-c6a-2026-12-21/CRATER_CALIBRATION_SHEET.md`; the owner was told that the
    ageing beats a flat share only slightly and that many source values came from summaries):
    - **The rule and its constants as proposed:** settling to a share of 0.52 over 0.02 Myr, then wear with the ground at
      4 m/Myr on quiet ground and about 370 m/Myr in mountain belts.
    - **The starting depth is corrected** to the measured size law in the same step and behind the same switch
      (`crater.own_age`). This widens CO-4, which was about ageing only.
    - **The "Crater age" slider sets the wear speed:** middle as measured, left slower, right faster, never off. It no
      longer shallows every crater (amends `DECISIONS.md` §7l-i; its objection, a slider that silently switches the model
      off, is met by never reaching zero).
    - **Ages stay evenly spread,** so a sharp young crater is rare. The design's "a few sharp young ones" is dropped.
    C-6b still shows its frames first (OG-10).
21. **Night answers** (owner, 2026-12-22):
    - **The remaining maths calls are matched to the reference too, the town generator first** (new step FX-10c, after
      FX-10b): ported `sin`, `cos`, `atan2`, `log`, `log10` and `acos` lines take their helper.
    - **Compile only what is new, and keep SSD writes low:** builder and verifier share one target dir, merged-tree checks
      reuse `C:/cw/merge-target`, and a gate is not rerun on unchanged code. Generated test sweeps stay near 50 cases, in
      memory. The proof gates are unchanged.
    - The owner's two guard changes are committed; the two skill files' text on panics is corrected; old folders in
      `C:/cw` are deleted, with `keep/br4-water-gaps`, `keep/b43-comments` and `keep/cb9-probes` kept as local branches.
22. **Morning answers** (owner, 2026-12-22):
    - **OG-4, Fable review 1 (`FR1.md`): go ahead** with the re-order's preparation and C-2 once the T8 check confirms that
      nothing moved. The dynamic-lithology fix goes inside C-2. C-2 stays off until its frames are seen (OG-10).
    - **The climate step before the ice runs on every world,** also with ice off (one more weather run there; amends CO-8's
      "no added weather run"), on the owner's condition: *"As long as the glaciers and ice erosion are on the places the
      climate would cause this"*. That is a bar for C-2: glaciers, ice erosion and the drawn ice lie where the climate that
      feeds them puts them, measured and shown.
    - **Ice opening a fjord** through the coast hold: its own row after the refactor, with frames.
    - **NQ-5 widened:** damaged temperature and rainfall cells are repaired like heights, with the count in the message.
    - **Same-seed regenerate (FX-08):** an edited town that is no longer generated waits in a visible list with a "put it on
      the map" button; erosion, fjords, painted rock and assistant ground edits are not repeated and the user is warned
      before the run, while Center landmasses is applied again; a journey over changed ground is laid again (as built); a
      world whose towns were cleared on purpose stays empty.
23. **Claude 5.6 models** (owner, 2026-12-22):
    - **The app's `External` profile gets no default model: people decide themselves** (*"No default, people. Need. To
      dexide"*). Amends Ruling DQ item 2, which shipped `claude-sonnet-5-5`. **Report only for now**, no app change until
      the owner says so (`cartalith-native/docs/evidence/llm-claude-5-6-2026-12-22/README.md`).
    - **For this project's own agents, Sonnet means `claude-sonnet-5-6`** (`.claude/settings.json`, from the next session).
24. **Shell answers** (owner, 2026-12-22):
    - **S-04 approved on its pictures** (OG-10): the dock's town thumbnail uses the City Viewer's framing; it merges once
      its check passes.
    - **A very wide river is limited in both the thumbnail and the City Viewer:** part of the river shows and the houses
      keep at least about 60 % of their size. Pictures first.
    - **The faction names in CIVIL's "Territory, food and resources" are fixed now** (`_fill_faction_economy` used the
      faction id as an array index).
25. **Wide rivers approved on their pictures** (owner, 2026-12-22, OG-10): `r1.5-shell-followup` merges once checked. **The
    town framing will also read the drawn river** (`drawn_river`), as its own step with pictures: hamlet 86 on seed 1200
    loses its river because the frame follows the town model's river instead.
26. **The lake fixes are approved on their pictures** (owner, 2026-12-22, OG-10): `r1.5-og11a-lakes` (L-05, L-06, L-07 and
    two more paint paths) merges once checked; its H-02 assert only together with NQ-5's wiring. **"Center landmasses"
    turns the forced lakes too**, fixed now with the regenerate work.
27. **"Center landmasses" moves the user's marks at the moment it is pressed** (owner, 2026-12-22): everything placed by
    hand turns with the land at once, not at the next regenerate.

28. **Two older shell bugs are fixed now** (owner, 2026-12-22): Timeline "Exist only" opens the wrong place, and pin
    colours go stale after a colour change or a move into a new faction. **The crash at exit** (0xC0000005 after
    `fgui2_walk`, 2 of 10 on the base) is investigated now.

    **LC-25, continued:** the frame zooms out for the drawn river **only where the river hardly shows**; towns whose river
    already shows well keep their size.
29. **Craters, first look at C-6b's frames** (owner, 2026-12-22): **too much is gone, craters should stay more visible.**
    Softer variants within the sources are shown next to the approved rule before anything is chosen; item 20's constants
    are open again. Fewer crater lakes is accepted as realistic. The starting depth blends from 2 to 4 km instead of
    jumping at 3.2 km. The slider's reach is a quarter to four times.

30. **Towns may move, come or go when they simply follow the changed ground** (owner, 2026-12-22: *"If it simply follows
    the terrain and changes that lead to the placement it's alright"*). For every world-mover: a change in settlements is
    accepted once its cause is traced to the terrain and what placement reads from it; a change without such a cause is a
    fault. It is still reported.

31. **C-2, the causal re-order: approved on its pictures, to be switched on** (owner, 2026-12-22, OG-10), after an
    independent check and a timing run on a quiet machine; more than 10 % slower comes back to the owner first (OG-7).
    - The switch-on may update the expected numbers in tests and records, limited to what the new order really changes,
      each with its reason, `cartalith-godot/src/lib.rs`'s test included.
    - **The river carve's depth on flat ground is its own step after it:** today a river lowers 6 to 17 m per cell even on
      level land, which leaves deep slots. With its own pictures.

32. **The seam fixes RX-07, RX-08 and FU-01 are approved on their pictures** (owner, 2026-12-22, OG-10) and merge once
    checked, with the mudflats' `wrap` line. **The land itself is made to fit at the seam in this phase too,** as its own
    step with pictures: land stops against sea there in 12 and 5 rows on two worlds (0 to 4 is normal); the likely cause
    is `build_age_field`, which does not wrap.

33. **LC-25's second version is approved on its pictures** (owner, 2026-12-22): a town zooms out for the drawn river only
    when water covers less than 10 % of either of its two pictures. `r1.5-drawn-river` merges once checked.

34. **Craters: variant A is chosen** (owner, 2026-12-22, on `refactor-r1.5-c6b-2026-12-22/sheets/variants/`; it replaces
    item 20's constants): share after settling 0.59, quiet ground 1 m/Myr, mountain belts 180 m/Myr with the belt weight
    squared, rims fading 0.13 per Myr, the depth blended from 2 to 4 km. **No extra depth for the eye:** realistic depth.
    C-6b is approved on its pictures (OG-10) and is switched on after its check. Bar 2 is set again for these constants.

35. **C-5 with NQ-6 is approved on its pictures** (owner, 2026-12-22, OG-2 and OG-10, on
    `refactor-r1.5-c5-2026-12-22/sheets/`): volcanoes wear by their own recorded age, by kind. It is switched on after its
    check, and only once the cause of the moved settlements is traced (item 30). C-7 may then start.
    - **A very old supervolcano may lose its lake.** Exception to Ruling DJ item 3: a caldera that has filled in with age
      may drain. Younger ones keep theirs.
    - **Lava domes are capped at 300 m** on every world, whole planets included, as a fix without a switch: planets drew
      them 9 to 11 km high. Planets that have domes change.
36. **Rivers are always drawn, with no switch** (owner, 2026-12-22, repeating 2026-12-15): in the app, in exports, and in
    every picture made for the owner, "terrain only" ones included.

37. **FX-10b/c, first half, is approved on its pictures** (owner, 2026-12-22, OG-10): one sea lane and one hamlet move.
    `r1.5-fx10bc` merges once checked, together with the seam fixes. Coordinator's reading of Ruling LE, not asked of the
    owner: `js_pow` follows V8's built-in version, because Node's default `pow` differs per platform.

38. **C-2 is switched on although close maps get more deep cuts, and the fix is the very next step** (owner, 2026-12-22, on
    pictures of three maps). Item 31 was approved on "2 % more deep cuts", which is the sum over maps of 800 km and wider;
    cells cut over 500 m are 1.7 times as many at 400 km and 2.7 times at 150 km. LC-31 therefore also covers the belt
    breach (S22), which fills hollows the rivers then cut through, and a river's last diagonal step into the sea.
    **`main` and the app builds wait until LC-31 is in.** The timing condition of item 31 stands.

39. **Rivers fill their beds, and the drawn line blends into the land** (owner, 2026-12-22, on the pictures of item 38: "the
    rivers should be filled correctly. Maybe just keep the vector lines and find a balance so this doesnt look like such a
    contrast with the line vs terrain?"). Direction for a drawing-only step right after LC-31: the vector rivers stay; the
    water's width follows the carved bed, and its edge and colour go over into the ground beside it, at every zoom level.
    Pictures first (OG-10). Note: those pictures drew rivers with a test tool's flat blue line, not with the app's own river
    drawing; the step starts by judging the app's own.
    **Narrowed the same day:** asked whether the ice-world picture, which the app drew itself, has the same problem, the
    owner answered "only the last few". So the app's river drawing is fine as it is and **no drawing step is planned**;
    LC-31's own pictures, drawn by the app, show whether the new beds still fit it. Only a misfit there reopens this item.

40. **FX-08b's screens and texts are approved** (owner, 2026-12-22, on `refactor-r1.5-fx08b-2026-12-22/`); `r1.5-fx08b` merges
    once checked, with the lake fixes and the repair of damaged saves it carries. **The waiting list moves beside the map**
    (side panel, so the map stays usable while it is open): a step of its own, FX-08c, after that merge.
41. **The river depth of LC-31 is approved** (owner, 2026-12-22, "Looks right", on the four app-drawn sheets of
    `refactor-r1.5-lc31-2026-12-22/`: 150 km, 400 km, 3,200 km and 800 km lowland). In the causal order a river's depth and fall follow its
    discharge and the distance. The flatter valley floors on close maps (about 1.5 times today's flat low land) were named in the
    question and accepted. It merges after its independent check; it goes live with the causal order. No drawing step follows (item 39).
42. **The app's texts and dead controls** (owner, 2026-12-22, on `gui-text-audit-2026-12-22/`, asked "find gui texts where function is
    described but missing"):
    - The 48 wrong or outdated texts are corrected and all developer language becomes plain sentences. The owner sees the old and new
      texts before the merge.
    - All "Not built" blocks and the controls that do nothing are removed. A control returns when its function is built. Each removed
      one has a row in `OUTSTANDING_WORK.md` first.
    - "Bake ALL levels & finalize" and the controls round it are hidden until the map reads baked tiles; that reader is a row for after
      the refactor, with world-scale terrain. The code stays.
    - The 35 generation settings that Search offers without a control: **open**, the owner chooses from the list. Closed by item 43.
43. **The night's results, decided by the owner on 2026-12-23** (from pictures and question dialogs):
    - **The new generation order goes live** (SW-1: `gen.causal_tail` with LC-31, `crater.own_age`, `volc.age_weathering`; on the seven
      sheets of `refactor-r1.5-sw1-2026-12-23/`). Named in the question and accepted: 2 to 5 % slower, 42 % less lake area and more
      snow on the 150 km map, and other land when an old project is regenerated.
    - **The date line fix is accepted and switched on** (LC-32, `seam_fit`; three sheets of `refactor-r1.5-lc32-2026-12-23/`), together
      with its follow-up OG-11b and OG-11c once the owner has seen the pictures of that part. Accepted with it: mostly new towns, roads
      and names on a regenerated planet, and two volcano ownership corrections that also apply with the switch off.
    - **C-8 (towns read the real rock column) stays off until the column has its sediment cover.** That cover is a step of its own
      and is built first (`refactor-r1.5-c8-2026-12-23/README.md`, section 8). It moves all land once.
    - **The waiting list beside the map (FX-08c)** is approved, with the tab name "WAITING" and its tooltips.
    - **The new texts of item 42 are approved** on the short list of 24 rows, and so are the words for closing during a run or an export.
    - **GT-frame may report rounding:** a frame whose only differences are 1/255, in at most 24 pixels, in runs one pixel wide, is
      printed as `ROUNDING` with its places and does not fail. Two controls must still fail: a colour wash one step lighter, and one
      letter two steps off.
    - **The x of a popped-out window that has its own question open counts as Cancel** for that question; the window stays open.
    - **The 35 generation settings without a control:** none gets a control for now. They leave Search and keep working at their
      defaults (closes the open point of item 42).
44. **OG-11b and OG-11c go live with the date line fix** (owner, 2026-12-23, "Yes.", on the three sheets of
    `refactor-r1.5-og11bc-2026-12-23/`), once their independent check has passed: `seam_fit` and `largest_sea_open` are switched on
    together, after the new order (SW-1).
45. **The "Pop out" button becomes an icon** (owner, 2026-12-23, with a picture: a rounded square open at the top right, a thick arrow
    going out), in the app's own colour scheme. The words stay as its tooltip.
46. **Natural Vibrant takes the "rich" palette** (owner, 2026-12-23, on `world-look-study-2026-12-23/sheets/`: "The alternative rich, it's
    not too much brighter but just enough to still be natural and vibrant"). Natural Vibrant is a fantasy map style, not a satellite
    picture; the eight fantasy maps the owner sent serve together as its reference. Saved maps in this look change colour, no land
    moves. Satellite relief keeps its present land colours by name. The rule for the sea's depth and the grain are still being studied;
    the pale edge along the coast is open (both settled by item 47).
47. **Relief, sea and coast of the map's look** (owner, 2026-12-23, on the sheets of `world-look-study-2026-12-23/`):
    - **Calm plains.** The fine relief added on zooming no longer has a lowest strength per kilometre of ground, which gave planets an
      even maze of bumps. Relief shows where the terrain or the forest has it. Named in the question and accepted: plains gain hardly
      any detail between 4 and 16 times zoom, and the fix against the glassy look (Ruling IQ, 1 December) is partly undone. Maps of
      800 km stay as they are. With it: planet mountains without flat tops (the cap of 0.1 of Ruling JU stays) and no colour speckle
      finer than a few picture pixels.
    - **The sea of Natural Vibrant by real depth in metres:** light shelf to 200 m, slope to 3,000 m, darkest from 6,000 m.
    - **A pale edge in the water along the coast**, wide where the sea is shallow. Pictures first; the owner can still refuse it.
48. **The new map look is approved** (owner, 2026-12-23, on sheets 1 to 8 of `refactor-r1.5-look-2026-12-23/`): the rich palette, the sea by
    metres, the calm plains, and the pale coast edge, which stays in Natural Vibrant. The styles Ink, Watercolor, Print, Atlas and
    Cel / Toon follow the new colours. Once it is merged, app builds for Windows and Android are made and put in the usual folder on
    D:; nothing is installed on a device.
49. **Town plans and sediments** (owner, 2026-12-23, question dialog):
    - **FX-10d may change town plans:** 27 of 877 on 20 worlds, about 7 visibly, on opening a project; frozen towns keep theirs. Land,
      rivers, places, people and roads stay identical. In exchange every device draws the same town.
    - **The sediment cover (C-10, `geology_cover`) goes live with the towns on the real rock (C-8), once its checks have passed**, the
      mountain belt bars first (on the four sheets of `refactor-r1.5-c10-2026-12-23/`). If the mountains get worse it goes back to the
      owner. Named and accepted: belts get lower in places, and all land changes once at the next generation.
50. **The code clean-up (R2 to R4), after `refactor-r2-prep-2026-12-23/` and Fable's review of it** (owner, 2026-12-23, question dialog):
    - **It waits until every world change is live.** Nothing of it starts before, the proof tool included.
    - **T5, the split of `cartalith-godot`: "Safe first, the full design later."** First the review's cheaper target: fields into
      `WorldSession`, free helpers out unchanged, function bodies only from `self.` to `self.s.`, proved by a script. The designed
      rewrite of the bodies comes afterwards as a step of its own.
    - **T2-e, T3-e and T5-f are dropped** (they only move test harnesses, about 15,500 lines).
    - **RR-5: a very old project that is generated again takes today's rules for the land**, so the 18 generation-only switches can go.
      Rules that act on opening (towns, planner, lakes, labels, armies) stay. Opening a project never changes anything.
51. **C-9: a caldera whose floor sinks below the sea stays a bay (rim open) or a lake (rim closed), but shallower than shown** (owner,
    2026-12-23, on three sheets of `refactor-r1.5-c9-2026-12-23/` made with a limit of 600 m: "Yes, but shallower", 300 m being the
    example in the question). The limit is 300 m. It goes live after its checks, together with the sediments. The new sheets with 300 m: "Looks good".
52. **FX-10d may also move a river or a road by a cell** (owner, 2026-12-23, "Yeah that is alright", after the correction that LC item 49's
    "rivers and roads stay identical" did not hold for one planet: three rivers one cell aside, one road of 76, all places unchanged). It
    merges once its check has passed.
53. **The sediment cover goes live with the mended arches** (owner, 2026-12-23, on the new sheets of `refactor-r1.5-c10-2026-12-23/`, "Yes, go
    live"), once the remaining tests and a short recheck pass, in one switch-on with C-8 (`rock_column`, `rebound_lifts_beds`) and C-9
    (`collapse_below_sea`). Named and accepted: the arches' highest ground 1 to 4 % lower on the maps measured, 10 % at worst; their middle
    heights lower where soft beds cover them; all land changes once at the next generation.
54. **OG-11d, one name for a lake across the date line** (owner, 2026-12-23, on its picture: "Looks good to me"). Goes live with item 53 after
    its check. A new planet gives other automatic lake names; an opened project keeps its names and edits.
55. **Generate asks an older project which new rules to apply, with tick boxes** (owner, 2026-12-24: "Ask what new rules to apply with tick
    boxes."), after his project of seed 51203 kept drawing straight province borders: a project from before 2026-11-22 holds
    `civ.border_friction` 0, Ctrl+R keeps a project's own rules, the offer at opening came once, and the setting had left Search (item 43).
    Coordinator's reading, not asked of the owner: rules in plain groups, all ticked at first, the choice remembered in the project; words
    and pictures come to the owner before it goes live.
56. **A religion layer on the map, now** (owner, 2026-12-24: "a way to visualize the religious spread/dominance"; on waiting until after the
    weekly reset: "I think itll fit now"). Named to the owner: colour for the leading religion of an area, its strength for how dominant it
    is, mixed areas that do not rely on colour alone, a legend and the year shown. Pictures first.
57. **All three of the night's pieces are approved on their pictures** (owner, 2026-12-24: "Keep everything"): the tick boxes at Generate with
    their words, as built (the question also comes after a slider that generates again, while a box stays unticked; coordinator's reading of
    "keep"); the religion layer, whose row is called "Religions" ("2 yes"); and C-4, the hills that follow the rock
    (`relief_reads_rock`), which goes live after its independent check. Named with C-4: a quiet change, Classic worlds do not change, not
    every bar was met.
58. **C-4 in its mended form is approved** (owner, 2026-12-24, "Looks okay", on the new sheets of `refactor-r1.5-c4-2026-12-23/`, after its
    check had found a wall along the belts' edge that item 57's yes did not know of). It is switched on once a second independent check
    has passed. Named: a softer effect than before the mend, four regions where hard and soft rock differ little, and a rebound figure
    (80 % over 200 km) without a source.
59. **C-4 may be switched on with what its second check found** (owner, 2026-12-26: "Yes"). The check passed
    (`refactor-r1.5-c4-verify2-2026-12-26/`). Named to the owner before the answer: the land rises by up to 283 m on a region and 312 m on
    a planet, not the 84 m and 133 m told earlier, as wide smooth swells with the middle height within about 3 %; and new small steps where
    hard rock meets shale outside the belts (worst map: the middle step from 1.5 m to 30 m, about 4 degrees; elsewhere up to 9 % of such
    borders).

60. **C-7 goes live** (owner, 2026-12-27: "Yes, go live", on the sheets 7106, 7103, 9601 and the roughest one, 9701, of
    `refactor-r1.5-c7-fix2-2026-12-27/`): volcanoes younger than 10 000 years stand whole on the land the ice left. Named with the
    question: new steps up to 2.3 km on 9701, 2 to 4 % more generation time, and existing projects changing only when generated again.
61. **A volcano's height gets a realistic limit** (owner, 2026-12-27: "Yes, limit it"). Volcanoes came out up to 39 km high on maps with a
    very high sea level, before C-7 too. A world change: pictures before and after first, and the clean-up waits for it.
62. **No new town in or right beside a living volcano's crater; a dead volcano's fertile crater may hold one** (owner, 2026-12-27, to the
    option "Yes, but only the crater": "1, but if a volcano has died and it's crater is fertile it can be inside the crater itself.").
    The fertile lower slopes stay allowed. A world change: pictures first, and the clean-up waits for it.
63. **Planet projects saved since 2026-12-23 show the joined names of rivers and ranges over the date line on opening** (owner,
    2026-12-27: "Yes, leave it"). Names the user typed are kept.
64. **The user can rename the world** (owner, 2026-12-27: "Maybe somewhere where it's already shown and have a pencil icon next to it to
    click and edit the name?"). Coordinator's reading: a pencil beside the name in the top bar, and a File row near Save. The project
    file keeps its own name.
65. **The softest relief shading is the default** (owner, 2026-12-27: "D: softest", on the sheets A to D of
    `refactor-r1.5-soft-relief-2026-12-27/`; asked after his "the embossing still seems quite hard"). In Natural Vibrant and Satellite relief:
    `tile_meso_match` 1, `zoom_detail_hold` 2, `exag` 2.4, and `land_tone_contrast` 0.25 in Satellite relief. Named with the question: a weaker
    light everywhere, so the whole map and the exports get flatter too; Satellite relief gets paler; mountains on a planet look less rugged close
    up (**this changes what item 47 gave them**); on one very steep map 16 times zoom shows less detail than 4 times; only the drawing changes,
    not the land; and it applies to existing projects too. A relief value the user set himself stays. Styles built on the two looks follow, as
    in item 48; the Quality tier and Antique Parchment looks, which were not on the sheets, keep the earlier relief.
    *Correction to what he was told (2026-12-27, after the independent check):* "on one very steep map" was too narrow. At the steepest place of
    nearly every world 16 times looks calmer than 4 times; that was so before in 9 of 13 (6 of 13 in Satellite relief) and is so now in 12 (11).
66. **No added bumps close up in the 3D view** (owner, 2026-12-27: "3D up close: No, turn them off", asked whether the deep 3D view may
    keep half of the map's added fine relief). It confirms his finding F20 of 2026-11-21 ("3D view: turn off the embossing at deeper zooms
    (spiky, unnatural)"), which stood in no ruling and which the softer relief of item 65 had narrowed to half for a day. They fade out from
    tile level 4 and are gone from level 7. The 2D map and the exports keep them. What it costs, so that no check asks for it back: a snowy
    summit at 64 times zoom shows hardly any fine detail in 3D.
67. **The height limit goes live, together with a sea as deep as Earth's** (owner, 2026-12-27; to the pictures of the limit alone,
    `refactor-r1.5-c11-2026-12-27/`: "Yes, and fix the sea depth too"). Items 67 to 71 go live together, on condition that the last check
    passed; it passed but for one test, which was mended first (`refactor-r1.5-volcano-golive-2026-12-27/`). Item 61 carried out: a drawn metre of a volcano
    is what it is on an ordinary map, however high the sea stands, and no volcano stands over the highest of its kind on Earth (scoria
    cone 424 m, stratocone 4 900 m, shield 10 200 m). The two go on together because the limit alone would sink the islands of maps with
    a very deep sea: their sea floor lay up to 77 km down. Now the sea has Earth's mean and greatest depth at most, and the "Ocean
    depth" slider still makes it shallower or deeper. Ordinary maps keep their sea.
68. **Towns stay 4 km from the rim of a living crater; an extinct one with fertile ground may hold a town** (owner, 2026-12-27). Item 62
    carried out, as the code has it (`cartalith_civ::crater_zone`): no new settlement in the crater of an active or a dormant volcano
    (one that last erupted under 500 000 years ago) or within 4 km of its rim, but never on more than the upper half of its flank, so the
    lower slopes stay open on a small cone too. In the crater of an extinct volcano a settlement may stand where the soil is at least as
    good as the world's middle land, and round it anywhere. It holds for every settlement the app places, villages and hamlets too; a
    town the user places and a town that stands are left alone.
69. **Lava runs downhill** (owner, 2026-12-27): where a flow's way leads up it turns to the lowest ground beside it, and it is no longer
    than its kind allows. Drawn flows, so existing projects show it at once; a bench of new land at the sea follows at their next
    Generate.
70. **Lava in every map style, coloured to the style** (owner, 2026-12-27: "The lava colouring should go with the style"). It was drawn in
    Satellite relief only. Drawing only, so existing projects show it at once.
71. **Groups of overlapping volcanoes are limited too** (owner, 2026-12-27: "Yes, limit groups too"): volcanoes that stand on each other
    share the height their kind may reach.
72. **Satellite relief's grey deep sea is fine as it is** (owner, 2026-12-27). On island maps whose sea was one flat dark shade the deep
    sea turns grey with item 67, as that style draws the deep sea of every ordinary map.
73. **The volcanoes, craters and sea floor go into the working branch** (owner, 2026-12-28, on the before/after sheet of
   `refactor-r1.5-volcano-golive-verify-2026-12-28/`: *"Yes, looks good"*), with young volcanoes standing in old
   collapsed craters instead of being cut open by them.
74. **The clean-up of the code may start by itself** once item 73 is merged and the new reference values are recorded
   (owner, 2026-12-28: *"Yes, start"*). The small open choices take the plan's own defaults (OG-12): both layering tests
   stay, T6 as approved, `WorldParams::defaults` stays. This ends the "Wait" of 2026-12-23.
75. **Phone, CIVIL panel: the Journeys button scrolls along with the list** (owner, 2026-12-28); the panel keeps its height.
76. **Asset-pack symbols are cut off at the map frame** (owner, 2026-12-28: *"Yes, cut them off"*).
77. **The clean-up first, the speed-ups after** (owner, 2026-12-28: *"Good, refractor first speedups after"*). Measured on a quiet PC,
    `world40k` takes 7.8 s against 6.6 s for the program of 2026-12-21 (+18 %), from the world changes of R1.5 and not from a code move.
    That is over OG-7's 10 %; the moves go on, and R3 wins it back. OG-7 still stops a step that is itself slower than its parent.
78. **An older project is always warned before its first Generate** (owner, 2026-12-29, question dialog: "Always warn"). Since RR-5 a Generate makes the land by today's rules, whatever the
    box "Mountains, rock, volcanoes and ice" says, and a project whose only older rules RR-5 took out was asked nothing. Before the first Generate of an older project the app says that the land will
    change and that the open map stays as it is on Cancel; the land box says what it still controls. Opening an older project goes on showing its saved land.
79. **The last step of the split is the small version** (owner, 2026-12-30: *"Yea"*, to "Shall I make that last step the small version, with 60 to 80
    functions instead of all 641?"). T5-2 thins only the `#[func]` bodies that touch the user's own data, the three compositions that
    `gate_world` copies, and the largest ones. It amends item 50's "the full design later": Fable review 2 (FR-2) found three of four sampled
    bodies already thin (`cartalith-native/docs/evidence/refactor-fr2-2026-12-30/FR2.md`).
80. **Opening a project no longer adds its empty slots and collections to the device's asset library** (owner, 2026-12-30: "Yes"). They piled up over
    many projects, and since `r2-assetrec` a save keeps the project's own record without them. It amends Ruling FR for what holds no picture; pictures
    a project brings along still go into the library. What is there already is not removed.
81. **A card before Generate replaces a cut-out region or a freshly imported picture with a different world** (owner, 2026-12-30: "Yes"). As item 78's
    card: it says that the map will be replaced, and Cancel leaves everything as it is.

## Ruling LD: work on the globe (owner, 2026-12-22)

The owner, recalling the artifact "Plates on a Sphere" (https://claude.ai/artifact/JWw4vjzq1Vuarh7ERyWSoZ): *"Should
become a thing also in cartalith to create on a globe"*. Asked how far, they chose **"Work on the globe"**: a globe is a
place to create on, so painting, sculpting and placing things happen directly on it, besides seeing the world on it and
computing plates on the sphere (Ruling IV). Asked when, they chose **with world-scale terrain**, after the refactor.

- **It amends Ruling IS item 1** ("keep the map ... no spherical fly-through"): a globe view and editing on it are now
  wanted. The rest of IS stands, including the bar that a 40 075 km world zoomed to 200 km looks like a native map.
- **Not decided:** whether the world model itself moves off the equirectangular grid, or the globe is a view and an input
  surface over today's grid. That is the design's first question, with the cost of each.
- **Nothing is built before the refactor closes.** Fable designs it with world-scale terrain (Fable's scope, 2026-12-06).

## Ruling LE: our own standard instead of the HTML (owner, 2026-12-22)

*"not sure if after all this time we should compare with the html anymore. We've advanced quite a bit"*. Asked how:

1. **The comparison with the HTML app ends.** After the owner has approved the new worlds (C-2, C-5, C-6b and the other
   world-movers), our own results **with the app's settings** are recorded as the standard the tests guard. Then the old
   HTML path, and the switches that exist only for it, are removed. Opening old HTML saves keeps working. Until that
   moment the JS goldens stay as they are: they still guard the steps that must move nothing.
2. **The maths calls (FX-10b, FX-10c) are switched so that one seed gives one world on every device,** no longer for the
   HTML's sake: the platform's own `sin`, `exp`, `hypot` and the like may round differently on Windows and Android, while
   `cartalith-jsmath` is our code. The scope is therefore every such call that shapes a world, port-only ones included.

This ends `PARITY_TESTING.md`'s premise and amends Ruling LC item 2 ("JS goldens never move") from that moment on. For
new work it takes effect in planning now: no new switch is designed to outlive the owner's approval only for parity.

## Ruling LF: zoom tiles hold the detail of a native 200 km map, and speed is a design goal (owner, 2026-12-27)

The owner restated the goal of world-scale terrain (Ruling IS), verbatim: *"It's not as much a 16k world. But each tile
should be able to be regenerated scaled to the pixel density of the zoom on the current map. This should lead to the
current world view with its current detail (or lack thereof) and when zooming to a region of 200km end up with the same
amount of detailed terrain as a region that's generated at 200km/2k (the higher pixel density)"*, and *"Well also have to
optimise for speed as this is a rather heavy step in the end"*. Asked four questions, with the analysis of that day at
hand (`cartalith-native/docs/evidence/world-scale-preanalysis-2026-12-27/README.md`):

1. **Waiting time:** about 2 to 4 s for a coarser real level and 10 to 20 s for full detail on the PC, at the first
   visit, is accepted **as a start**. Both are estimates. It is the first test's target; making it faster comes after the
   detail is right.
2. **Depth:** real terrain down to about **76 m a cell on the PC and the Pad, about 300 m on the 6T**, as a setting. Below
   that, today's fine texture.
3. **All worlds get tiles**, sculpted, imported and older ones too, with plainer mountains where the app does not know how
   they were formed.
4. **A plain stays a plain:** it gets valleys, streams and low hills, never mountains the world map does not show.
5. **Baking is the way out if zooming live is too slow**, verbatim: *"If it isn't feasible at all the bake terrain option
   could also be used to offer to create the LOD tiles. That way it's an active proces and we won't have discard it if it
   isn't possible with life on the fly zooming"*. So the first test's speed result never ends the work: tiles that are good
   but slow are made by the bake option (hidden today, Ruling LC item 42), as something the user starts. Both ways use
   the same tile maker and the same store, so the reader of baked tiles (R7) is needed either way.
6. **The clean-up gets one step for it** (*"Sure, add the step"*): T2-f splits the terrain generation in two, so that a
   tile can reuse the first half. It moves no world.
7. **A cut-out is generated again from the original seed and coordinates, at a finer grid** (owner, 2026-12-30, verbatim: *"The cutout should be
   regenerated from the original seed an coordinates to create a higher km/cell map density. This however come with the new code"*). Read as: the
   same piece of the same world with fewer kilometres per cell, so more real detail, not another map and not the coarse one enlarged. It confirms
   Ruling GV's "Regenerate region from source" and uses this ruling's tile maker. Built with world-scale terrain, after the refactor. Until then
   Generate on a cut-out makes a different map, and the card of Ruling LC item 81 says so; the card then offers this instead (Ruling GV, Q6). It
   needs the parent's seed, rules and place in the region world's save (`world.region_source`, Ruling GV, Q2), which is not written yet.
   **The manifest is written first, ahead of the new terrain code** (owner, 2026-12-30: "Sure"), so that cut-outs made from then on can use it.

**It amends Ruling IS:** the "ideally 4k-8k" bar is dropped, and no whole world is held at a fine density, so the 16k and
32k whole-world rows are history. The 16K and 32K image export is another subject and stays. Building still waits for the
refactor (Ruling IS item 4).

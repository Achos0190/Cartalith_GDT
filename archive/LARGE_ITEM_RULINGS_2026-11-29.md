> **Frozen 2026-11-29 (Ruling IG).** The full text of `LARGE_ITEM_RULINGS.md` as it stood before its lean rewrite,
> verbatim below this note. Do not edit it; the current, lean file is `LARGE_ITEM_RULINGS.md`. Paths inside it are the paths of
> the day: a document no longer at the root is in `archive/` (`archive/README.md` maps each move).

# Owner rulings on the eighteen Large rows

> **Relationship to `cartalith-native/docs/STATUS.md`** (added 2026-08-31)
>
> **Nothing in this file is status, and it should never be read as any.** These
> are *decisions* — what the owner chose, what each choice commits to, and what
> cost was stated and accepted. A decision is true from the moment it is taken
> and does not go stale as code lands; that is exactly why it lives in its own
> document rather than in a ledger that gets rewritten.
>
> - **Is it built?** → `cartalith-native/docs/STATUS.md`, the single source of
>   truth for progress.
> - **Is it queued, and what blocks it?** → `OUTSTANDING_WORK.md`.
> - **Which control is it, and what is behind it today?** →
>   `UNWIRED_FUNCTIONS.md`, whose Large section this file rules on.
> - **Was it decided, and what did that commit to?** → here.
>
> Two rulings below carry obligations that outlive them and are easy to lose:
> **paint-brush falloff must be recorded in `DECISIONS.md` as a deliberate
> divergence from the reference when it lands**, and **colour management touches
> the one surface every golden-parity fixture pins**, so it ships behind a
> default that leaves sRGB byte-identical or it re-baselines deliberately and
> says so. Cite a ruling from here rather than re-asking the owner.

Taken 2026-08-31, by interrogation over `UNWIRED_FUNCTIONS.md`'s Large section
(sixteen rows with proposals, plus the two recorded without one because they
needed a decision rather than a design). Recorded here so the build can cite a
ruling instead of re-asking.

**These are decisions, not schedules.** Nothing below is in flight; the work in
flight on this date is the 59 trivial/small/medium rows.

---

## Build

| Row | Ruling | What that commits to |
|---|---|---|
| **CARTO ▸ Labels: the whole panel** | **All three steps, in order** | (1) a `label_class` field on `MapLabel`; (2) a generated labelling pass emitting per-class placements — this is what makes the drawn-count column real; (3) a per-class typography record carrying size/halo/tracking. Note `halo` and `tracking` do not exist anywhere in the engine today, so step 3 creates them. |
| **Label collision culling** | **Build with the labelling pass** | Measure-and-suppress rides in the same pass that places labels. Explicitly *not* a standalone job — culling a set nothing generates is half a feature. Unblocks icon placement rule 1. |
| **CARTO ▸ Icons: generated placement** | **Build, and add a sea-marks asset family** | A generated placement pass, *plus* a fourth family in `cartalith-assets` so `SEA MARKS` and the *snap sea marks to coast* rule become real. **This answers owner question 4**: the design's four placement families become literal rather than mapped onto the engine's three. Carries new slots, new glyphs and a coastline snap test. |
| **The river entity** | **One binding plus viewport hit-testing** | `get_rivers()` returning polylines with `id, name, length_km, source_elev, discharge, catchment_km2, tributaries, navigable`, and river hit-testing so the dock context becomes reachable. Closes the seven dashed fields, the three Actions and CARTO's rivers-as-ways prose together. |
| **Civilisation authoring operations** | **Re-entrant civ stages plus a civ parameter group** | Expose the civ pipeline's own stages as five re-entrant `#[func]`s over an *existing* world, plus a civ `PARAMS` group. Turns CIVIL from a generate-time output into an editable layer. The single largest CIVIL gap, taken whole rather than split. |
| **Settlement diagnostics overlay** | **Surface the data now** (ruling stands; its stated premise was wrong — see below) | ~~Add `cartalith-urban` as a dependency of `cartalith-godot`.~~ **No Cargo edit is needed and none should be made.** The option was put to the owner citing `UNWIRED_FUNCTIONS.md`'s line that *"the crate is not even a dependency of `cartalith-godot`"*. That sentence is a quotation of a pre-milestone-17a finding and is stale. Verified 2026-08-31: `cartalith-godot/src/urban_bridge.rs:44` already does `use cartalith_civ::urban_adapter::{…}` and calls `urban_adapter::settlement_layout` at `:238`; `cartalith-civ/Cargo.toml:22` carries `cartalith-urban`, and the comment there records the indirection as **deliberate layering**, kept so `cartalith-urban`'s only dependency stays `cartalith-rng`. A direct edge would buy nothing and break a defended decision. **The scoped `Cargo.toml` authorisation is therefore withdrawn as unnecessary — not exercised.** What the owner actually chose — surface urban data now rather than defer to `URBAN_MORPHOLOGY_SCOPE.md` — stands, and is reachable through `urban_adapter` today. The accepted risk is unchanged: milestones 8–16 are largely unbuilt, so every field without data must be dashed with its reason, never left blank. |
| **Landmark funnel** | **Both halves** | A crowding parameter on the placement pass *and* a rejected-candidate coordinate list plus a new overlay layer to draw it. `landmark_funnels()` returns eight scalars today and carries no coordinates, so the dict grows. |
| **Cut · Copy · Paste · Select all** | **Selection sets → clipboard → commands** | In that order. Step one — a selection *set* per entity kind, replacing the three unrelated single-`i64` selections — is independently valuable and pays for itself even if the clipboard never lands. |
| **`Units` (km / mi)** | **Build, and add nautical miles** | One formatter ahead of all five hard-coded call sites, plus the settings key, plus a third unit. Nautical earns its place because the app has sea routes and navigable rivers. Closes the written promise at `phone_menu.gd:84-85`. |
| **Rebindable keyboard shortcuts** | **Per-context table with conflict detection** | A binding table in `DccSettings`, applied over the menu accelerators at build time. Per-context, not flat — the same key means different things with a tool armed. |
| **Saved measurements + CSV** | **Fold into the caller-owned save slots** | A measurement store as a save slot, riding the `project_bridge.rs` read/write section being built on this date for the other four slots. Deliberately *not* a second persistence mechanism. |
| **Colour management** | **Build it** | A colour space on the render target, threaded through to the texture. Owner overrode the recommendation to defer. **The cost that was stated and accepted:** every golden-parity fixture is sRGB, so this touches the one surface the parity harnesses pin. Do it behind a default that leaves sRGB byte-identical, or re-baseline deliberately and say so. |
| **Paint brush falloff** | **Bind it — add a falloff term to `PaintStamp`** | The highest-severity row in the document, now ruled. **This is a deliberate divergence from the reference**, not a parity fix: `cartalith-spatial/src/paint.rs` quotes the reference verbatim — *"a hard disc… unlike `sculpt()`/`brushHeight` there's no soft falloff here"*. It must be recorded in `DECISIONS.md` as a divergence when it lands. Also resolves the duplicate: two `Hardness` copies are on screen at once today, and only one should survive. |
| **CPU worker threads** | **Build it — a configurable pool** | Call `ThreadPoolBuilder` at engine init with a count from settings; expose a `#[func]` to read and set it. Rationale accepted: on the 6T, saturating all eight cores stutters the UI thread and thermally throttles mid-generation. |
| **`Report an issue`** | **Replace with a local diagnostic dump** | Rename to a *save diagnostic report* action writing generation info, missing bindings, project format version, GPU state and the last error to a file the user attaches themselves. No endpoint required. Three of those five readouts are being built on this date as trivial rows. |

## Schedule separately

| Row | Ruling |
|---|---|
| **The manual-icon tool** | **Milestone E of `UNIFIED_TOOL_PLAN.md`**, as its own scoped pass. Arming, rendering and persistence are three distinct gaps; the persistence half depends on the caller-owned save slots being writable. |
| **`Region ▸ New world from selection`** | **A scoped parity pass.** The resample is built and tested; the orchestration — allocate, clear warp fields, invalidate caches, refresh climate, empty the civ layer — is new `WorldGen` state and must not be folded into GUI work. |

## Deferred, with research first

| Row | Ruling |
|---|---|
| **The 3D viewport** | **Deferred — but explore options first.** Owner, verbatim: *"For 3d I'd like to first explore options, so defer for now. If you can put Sonnet or another smal agent on it to do some research on how to render the terrain as detailed as you can. Since we're in a game engine anyway…"* A research pass was dispatched the same day; its output is `cartalith-native/docs/3D_TERRAIN_RENDER_RESEARCH.md`. `DECISIONS.md` §4 stands until that is read. The two menu rows and the phone 2D/3D FAB stay drawn and disclosed; the FAB's toast becomes honest when `Preferences ▸ Graphics ▸ relief exaggeration` lands as a Small row. |

**Parked later the same day.** Owner: *"On part of the 3D let's keep that for
later at this moment, it will be implemented later on."* The research document
stands complete at **1 530 lines** (counted 2026-09-01; this line read "1 486"
when written, and drifted inside a single day) with its recommendation made;
three commissioned
questions were never answered and are listed under its own *Status: parked*
heading, so resuming is cheap. `DECISIONS.md` §4 continues to stand. **No 3D
work of any kind is scheduled.**

### Two corrections to that research brief, same day

The first brief was written with mobile as a hard design constraint. The owner
reversed both halves of that framing:

1. **The Adreno 630 is a capability *gate*, not a *ceiling*.** Verbatim: *"It
   shouldn't just take the adreno 630 as limit, it might be that a base amount
   of processing power is needed and if a adreno 630 can't bring enough power 3D
   rendering should be disabled based on a machines power."* So the target
   render is designed first, the hardware it requires is established second, and
   insufficient hardware becomes a **runtime capability gate with named tiers** —
   not a reason to down-scope the approach. A gated-off 3D viewport must
   disclose *why*, per this repository's standing rule that a control with
   nothing behind it says so; a silently missing menu item is the wrong shape.
2. **Visibility-driven streaming is the central question, above the geometry
   survey.** Verbatim: *"the research should find viable methods of rendering
   large worlds without taking the whole whole world to be rendered at once.
   Other large mmo's seem to have methods of rendering o ly what's visible
   instead of the whole world. Research all the existing methods and find the
   best ones."* The brief now covers frustum and occlusion culling (including
   what Godot 4.7 ships natively), chunked streaming with hysteresis, the LOD
   seam problem, CDLOD/clipmaps/virtualized geometry, sparse virtual texturing,
   impostors, GPU-driven culling into indirect draws, floating-origin precision
   at world scale, and the documented streaming architectures of large-world
   MMOs and open-world titles — ranked for *this* application, where the source
   is a generated heightfield plus classification layers rather than authored
   art.

---

## Consequences for the open owner questions

- **Question 4** (*how do four icon placement families map onto three asset
  families?*) is **answered**: they do not map — a fourth family is created.
- **Question 5** (*paint falloff: bind it, or delete all three sliders?*) is
  **answered**: bind it, as a recorded divergence.
- **Question 7** (*are the four unwritten save slots deliberate or an
  oversight?*) is answered by implication — a fifth slot is now scheduled for
  saved measurements, so the list is a live contract rather than residue.
- Questions **1, 2, 3, 6, 8, 9, 10** remain open. Question 1 still blocks the
  right dock's `rdExtraMode()` Medium row, which is why that row was excluded
  from the build in flight.

---

# Owner rulings on the four GUI blockers — 2026-09-03

A second round, asked and answered on 2026-09-03 when the owner reprioritised
GUI work. Four rows sat in `OUTSTANDING_WORK.md` §3.1 *blocked on an owner
decision and nothing else*; three are now unblocked and one is reclassified.

The owner also set the GUI order these serve: **the §3.2 rows blocked on other
work first, then the unblocked rows, then the rows blocked on a design that does
not exist.**

| Item | Ruling | What it means for the build |
|---|---|---|
| **DS-03 — the tablet interior is not a scaled desktop** | **Keep everything; reflow only** | The tablet gets the **full desktop inventory**, in a denser or scrolling layout. No control is removed, so the ~30% of desktop content currently deleted comes back. This is a *content* answer and it retires the per-control question entirely: there is no "which controls leave" list to build, because none leave. The styling problem is not solved by it — `DccTheme.TABLET`'s key space is still exhausted, with one desktop integer mapping to two tablet figures in at least five verified places, and §57 refuted the obvious placement for a role-keyed resolver. **That architectural half remains, and is now the whole of DS-03.** |
| **The right dock does not follow the armed tool** (`rdExtraMode`, nine contexts) | **Selection wins; the tool appends a section** | The dock keeps showing the selected entity; an armed tool adds its own section *below* rather than replacing the view. This is the answer to **owner question 1**, which `LARGE_ITEM_RULINGS.md` above records as still blocking this row. The naive merge — flipping the dock away from a selected settlement the moment a tool arms — is explicitly rejected. Nothing is yanked away mid-edit, so no "is editing" signal is needed. |
| **CV-24 / ED-02** — the year scrubber as program scope; the undo-history panel | **Both wait for a design pass** | `TIMELINE_SCOPE.md` §4's standing instruction — design the panel first rather than guess its region — is upheld rather than overridden. **These move from §3.1 (blocked on an owner decision) to §3.3 (blocked on a design that does not exist).** They are not closed and not startable; the ruling is that guessing is worse than waiting. |
| Stop shipping the ~218 `_*_probe` / `_*_shot` scenes inside the APK | **Exclude them — a scoped authorisation to edit `export_presets.cfg`** | **This overrides a standing prohibition and the override is deliberately narrow.** Agents are otherwise forbidden to touch `export_presets.cfg`; this authorises adding the probe/shot patterns to `exclude_filter` and nothing else. It does not authorise any other change to that file, and it does not extend to `Cargo.toml`, `.gitignore` or `project.godot`, which remain off limits. Note the precedent worth honouring: the Settlement diagnostics row carried a scoped `Cargo.toml` authorisation that was later **withdrawn as unnecessary** once the code was read — so verify the exclusion is actually needed before exercising it. |

## Consequences for the open owner questions

- **Question 1** (*does `rdExtraMode()` replace the right dock's ten selection
  contexts, or sit beside them?*) is **answered**: it sits beside them. The
  selection keeps the dock; the tool appends.
- Questions **2, 3, 6, 8, 9, 10** remain open. Question 3 (the WORLD left-dock
  A/B switch) was **not** put to the owner in this round on purpose: it is
  doubly blocked, and the captions and gate live in the truncated tail of
  `02-rail-and-domains.md` §8, so there is no label to build the control with
  even once the call is made. Asking it would have produced an answer that
  still could not be executed.

## Owner ruling — 2026-09-03, the pack-import warning

**A golden re-baseline is authorised, and it is the first one this project has
taken.** Every agent brief in this effort carries the line *"a golden re-baseline
needs an owner ruling — you do not have one."* This is that ruling, and its scope
is deliberately narrow.

**Authorised:** edit the warning string in `cartalith-assets/src/manifest.rs`
(`"N pack section(s) not yet used by the live map (…)"`), and re-capture the three
fixtures that pin it — `golden_parity_pack_manifest.rs:131`, `:292`, and
`tests/fixtures/reference_pack_captured.json:320`.

**Not authorised by this ruling:** any other golden, any other function, or a
re-capture of `parsePackManifest`'s other outputs. One string, three fixtures.

**The cost, stated because it is permanent.** The port now diverges from
`Cartalith Gen1 v2.11.html`'s own `parsePackManifest` output on this string. Every
future parity comparison of that function carries the divergence, so it must be
disclosed there rather than rediscovered as a failure. `DECISIONS.md` §7a is the
protection this overrides; the owner overrode it knowingly, choosing one source of
truth over a port-side filter.

**Why the alternative was rejected:** annotating port-side would have kept parity
intact but left a known-false string in the tree, corrected only at the point of
display — two places to keep in step instead of one.

## Owner ruling — 2026-09-03, trait sprites

`trait` is the one clause of that warning that is **true**: `asset_bridge.rs`
round-trips `manifest.structures.traits` and `pack.rs` composites no trait sprite.
Scheduled as an ordinary backlog row rather than folded into the warning fix.

## Owner rulings — 2026-09-04

**1. The pack warning: re-derive the whole list before ruling again.** The
2026-09-03 trait ruling rested on the premise that `trait` was the warning's one
true clause. That premise did not survive being re-opened — `composite_map_icons`
(`pack.rs:470`) draws settlement and poi sprites too. Rather than widen the
re-baseline on a second premise that might also be wrong, the owner asked for the
measurement first: **for every section name the warning can emit, establish
whether `pack.rs` actually composites it, and report the true unused set.** No
further edit to the string until that lands. Audit-only; it closes nothing by
itself.

*Why this matters beyond the row:* two premises in a row failed on contact here.
The measurement is the cheap way to stop ruling on the third.

**2. "Selection wins, the tool appends" DOES extend to the Journey planner.**
`rdMode4()` (rule 8) is the last built context that replaces the selection; it
becomes an appended section like every other. **Carry the conversion hazard
across with it:** rule 1's conversion silently took Commit/Discard away from a
live uncommitted draft, because `_tool_section()` answers with one id whose
`match` reached the ordinary tools before the draft clause. Every transition
INTO the converted state has to be enumerated and proved, not just the disarm
path. Batch 22's Lane A was told rule 8 was out of scope (this ruling did not
exist when it was dispatched) — it is batch 23's.

**3. The flat export keeps `world_origin`.** It is this port's own
interoperability surface, not Gen1's, and a reader that does not know the key
ignores it. Provenance stays in both the project save and the flat export.
Closes the question Lane C raised rather than decided.

## Owner rulings — 2026-09-05, the five held groups from the menu design-conformance audit

The audit (four Fable 5.1 auditors + an adversarial cross-check, 283 items
enumerated from code) produced 99 deviations. Six were fixed under "fix what
needs no input"; five groups were held because each needed a decision. All five
are now ruled, and **four of the five go toward the drawings**, which is worth
recording: the earlier `Data ▸ Conversion` precedent made the canvas the stale
party, and these do not follow that pattern.

**1. Phone MORE — build the bespoke screens per `06-phone.md` §6.6.** The shell's
re-presentation of the desktop popups is superseded. Five purpose-built screens:
Project, Civilization, Data, Simulation, Preferences. This is a phone-navigation
rewrite, not a conformance fix, and should run as its own multi-batch arc.
**Unresolved and stated rather than guessed:** `phone_menu.gd` names
`docs/ANDROID_UI_SPEC.md` as its authority and that file is not in this
repository — it lives in the owner's design project. The build proceeds from
`06-phone.md`; if the missing spec later contradicts it, `06-phone.md` is what
was ruled on here.

**2. Left dock — restructure to the 12 mode-gated blocks** of
`04-left-dock.md` §3. One body per rail node, gated by mode. **This deliberately
hides controls that are reachable today**, which is the opposite instinct to the
tablet ruling ("keep everything, reflow only") — the two surfaces are being
decided differently on purpose. Architectural; touches all three workspaces.

**3. Δ vertical — keep it live in 2D, and re-present it horizontally.** The
Measurement Toolbar canvas's "vertical tools appear only in 3D relief" is
recorded as superseded: the heightmap carries the data and this port has no 3D
viewport, so gating it there would make the mode unreachable. **Beyond the
options offered, the owner asked for a presentation change**: rotate it so the
readout is horizontal, with **X = distance and Y = height**. That is a
cross-section profile chart, not the current numeric list — scope it as new
drawing work over the same measurements, not as a relayout.

**4. All three structural moves — go to where the newest design puts them.**
Journey planner becomes a CIVIL rail node (v3/RP) rather than a Data menu row;
Atlas "Refine detail for the current view" moves to the WORLD rail beside Bake &
finalize; the Asset-pack submenu flattens from four bands to the newest 9-row
expansion. **A consequence was raised before the ruling and the ruling stands:**
the flat shape has nowhere for `Clear library… destructive`, which the bands
carry. **Do not silently drop it** — find it a home and say where, because losing
a destructive action to a layout change is a capability loss wearing conformance
clothes.

**5. All 37 no-design surfaces — derive from the DCC vocabulary and build them.**
The 2026-08-25 ruling ("where none exists, derive from the DCC canvases' own
vocabulary") is extended to the whole set. Eight of them are not really
undesigned — the DCC Shell canvas draws a bespoke breadcrumb browser whose own
comment says it "replaces the stock OS tree picker", and `browse_dialog.gd`
already exists — so those eight stock `FileDialog`s are derivable work. **The
other 29 have no drawing at all**, so the owner will first see them running
rather than drawn; each should carry, in its own source, which canvas vocabulary
it was derived from.

---

## 2026-09-05 (evening) — the round-2 design canvas

Put to the owner as thirteen artboards at
<https://claude.ai/code/artifact/782c0fd3-b6ce-4320-a491-a8b48d63e9cd>, page 1
carrying the two questions only the owner could settle.

**6. The WORLD left dock — Option B. The A/B mode switch comes back.**
Answered `Option b` against two artboards drawing the same content twice. This
settles **Owner question 3**, which had been open since before 2026-09-05 and was
filed in §3.3 as *doubly* blocked — an owner call **and** captions that no longer
exist in any readable file.

Three consequences travel with it, and they are the cost of the option chosen:

- ~~**The two captions are DERIVED, not read.**~~ **WITHDRAWN 2026-09-06 — this
  consequence was false when written, and following it would have made the tree
  lie.** `ldSwA:'GENERATION PIPELINE',ldSwB:'SCULPT',` is at
  `design/dcc-environment-2026-08-31/Cartalith DCC Environment.dc.html:1940`,
  `ldCollapsedLabel`'s word for mode a at `:1937`, and `04-left-dock.md:138`
  binds segment B's text to `{{ ldSwB }}`. **The captions are QUOTED.** That file
  is whole — 239 712 bytes, 1 994 lines, ending `</script></body></html>` — since
  commit `660cbef` ("Design answered: the files are whole"); `04-left-dock.md`
  §0's truncation note and its §9.1 "Lost to truncation" table were never
  updated. The derivation reasoning is kept in `world_workspace.gd` as
  **corroboration, not provenance**.
- ~~**The pill costs 34 px**, which pushes World data below the fold.~~
  **BOTH HALVES MEASURED WRONG, 2026-09-06.** Read off the drawn nodes at
  1920×1080: the band is **40.0 px**, confirmed by hiding it and watching every
  category move up by exactly 40.0. And it does **not** cause the fold crossing —
  the scroll fold is `y=1054`, the World data header is at `y=1656` with the pill
  and `y=1616` without: a 40 px shift onto a header already ~562 px below the
  fold. **8 of 9 categories are below it either way; only `Generate` clears it,
  and the cause is Generate's expanded body.** The artboard's B1 caption carries
  the same two errors. Related: the shipped comment's reason for the short form —
  that `GENERATION PIPELINE` would not fit — is false too; it measures **185 px
  in a 372 px dock, 187 px spare**. `PIPELINE` stays on the newest-canvas rule,
  not on a width.
- **`WorldDockB.dc.html` must be fixed before it is built.** Its lit half is
  drawn as a filled amber slab (`--acc` / `--accInk`). `dcc_widgets.gd:1194`
  reserves that treatment for the tool bar's three SCULPT / PAINT / MEASURE
  segments *"and nothing else"*, citing `GUI_GAP_REGISTER` §48 (DS-02) — the pass
  that **removed every filled amber slab in the shell**. The lane flagged the
  pill's *radius* as its open question and missed the *fill*, on the single
  element the owner was being asked to approve.

**7. The timeline's pill on-state matches the WORLD dock's.** Owner: *"For the
timeline b as well"* — resolving, in one decision, the split the design critic
asked to be resolved once across **Timeline**, **WorldDockB** and **BiomePaint**.

**Resolved to the WASHED treatment** — `accent_wash_2` fill, `accent` ink,
border — which is what `DccWidgets.segment()` → `set_segment_on()` already
builds and what the approved `Religion.dc.html` uses. This is not a style
preference: the filled alternative is the one DS-02 deleted shell-wide, so
building it would reintroduce something a previous pass deliberately removed.
~~**Recorded as an interpretation** … if the filled look was meant specifically,
this reverses.~~ **HEDGE RETIRED 2026-09-06 — the canvas settles it.**
`ldSwABg` is `var(--wash2)` and `ldSwACol` is `var(--acc)` at
`Cartalith DCC Environment.dc.html:1941-42`, and `tlSpeeds` carries its own
`bg:'var(--wash2)'` for §7. Owner ruling, shipped code and prototype all agree;
`ldSwitch:s.domain==='WORLD'` also settles which domains show the pill.
**One real open question remains, and it is a token question rather than a
correction:** the prototype's `--wash2` is alpha **0.16**, while
`DccWidgets.set_segment_on()` paints `accent_wash` at **0.09**. The operative
instruction — go through `set_segment_on()` — is unchanged; moving the shell to
0.16 would re-base 141+ call sites and is filed in `OUTSTANDING_WORK.md`.

---

## 2026-09-06 — all nineteen open decisions answered

`OUTSTANDING_WORK.md` §4 goes to **zero**. Put to the owner in five rounds, each
option grounded in what the scope documents say and in how comparable tools
(Azgaar's FMG, grand-strategy titles, DCC apps) solve the same problem.

**Five went against the recommendation offered. Each is recorded with its cost;
none of them is agreement.** Q2 was amended rather than chosen.

**8. What is a conflict attached to? → GEOMETRY WITH OPTIONAL REFERENCES.**
Settles what `STORY_PLANNING_SCOPE.md` §6 called the highest-leverage unanswered
question. Unblocks **SP-4** and through it **landmark M9**. Two obligations that
are not optional: a deleted referenced entity leaves the geometry and dashes the
reference through the existing absent-vs-set discipline (omit the key, `has()`,
state the reason) — **never a sentinel id**; and the reverse query *"which
conflicts touch this settlement?"* must be answerable, or the references are
decoration.

**9. Journey route on regenerate? → INVALIDATE.** *(Against the recommendation,
which was to keep it with a staleness mark.)* The cost stands and is recorded: a
regenerate is cheap and frequent here, so this repeatedly discards authored work.
Build the mitigations rather than re-litigating — invalidation must be **loud**,
**re-plan from the same endpoints** must be one click (party, season, carriage
and stages are authored inputs and survive), and the Journey entity itself is not
deleted; only its polyline is invalid.

*Superseded 2026-09-23 by Ruling AO:* on regenerate a journey's route is
**re-snapped** onto the new terrain, not invalidated (`journey_progress::resnap_journey`;
AO's addendum gives the policy for a stop that no longer exists). AO re-ruled
this without naming ruling 9; this note is the link.

**10. Landmark persistence? → PERSIST** in `entities/landmarks.json`. Consistent
with the recorded finding that research §25's state transitions cannot be
recomputed. Needs a `SAVEFILE_COMPAT.md` entry and a format-version note.

**11. Settlement density? → RAISE THE `ecological_factor` CEILING.** It saturates
at 2.0 on 5 of 6 real factions, so the ceiling and not the ecology is deciding.
**This ruling IS the golden re-baseline authorisation** — record it as such, since
a lane will otherwise correctly refuse. Re-measure afterwards: if it still pins on
most factions the ceiling was not the binding constraint and the row re-opens.

**12. Parity contract for landmarks? → EXEMPT.** `FUNCTION_INDEX.md` returns
nothing for "landmark"; there is no reference to diff against. **Write it into
`DECISIONS.md` as a §7-series note**, not only here — §7a/§7d is where a lane
looks. The project's standing bar (property tests, mutation-tested constants,
probes on drawn output) applies anyway; it was not separately ruled.
*Written 2026-09-24 as `DECISIONS.md` §7q.*

**13. Landmark as a vault `EntityKind`? → YES**, finish the wiring. The template
exists and `template.rs:155` recognises it; `links.rs:81-84` does not resolve it.
The half-wired state was the worst of the three.

**14. Generated landmarks vs the manual icon tool? → ONE LAYER, TWO ORIGINS.**
One collection with an `origin` field. The renderer draws one layer; **M6 spacing
sees everything**, so generation cannot place a landmark on top of a hand-placed
icon; a regenerate replaces only the generated ones. Costs a migration of
`annotations/icons.json`.

**15. 16K/32K export? → UN-SHELVE.** *(Against the recommendation.)* Back on the
critical path with `EXPORT_SCOPE.md` §5's costs unchanged: the **render-once
decision must be reversed** (establish what depends on it first); four measured
gaps close; **the codec question is now live and may need its own decision** —
WebP dies at 16 383 px, JPEG XL dies on its AGPL encoder, and neither survivor is
obvious; and the banded renderer that was prototyped, measured byte-identical and
reverted should be recovered from history rather than rewritten. Note also that
the reference's own bake draws **terrain and nothing else**.

**16. Viewshed budget? → CHEAP AND COARSE, PLUS A MANUAL "recompute and refine".**
*(Amended by the owner; the refine action is theirs.)* Coarse keeps a regenerate
interactive; an explicit action upgrades it. **The shell already has this
vocabulary** — `Refine detail for the current view` on the WORLD tool-options
bar. Follow it rather than inventing a second. Open while building: view-scoped or
whole-world, and whether a refined result persists (interacts with ruling 10).

**17. Sculpt stamp on sea-level move? → RE-READ LIVE**, matching the reference.
*(Against the recommendation.)* This port's snapshot at `sculpt.rs:1076` becomes
the divergence to remove. **The cost stands: one global slider retroactively
changes every committed stamp.** Together with ruling 9 this is one coherent
position — *the world is live and authored artefacts follow it* — and both need
the same thing built: **the change is visible when it happens.**

**18. Shrink `STATUS.md`? → NO.** The tax is the accepted price of one place
holding state. Closes the §4 row **and** the §3.1 blocker pointing at it. Not to
be re-opened as an efficiency idea.

**19. Diagnostics window? → NO WINDOW.** The spec draws exactly two (§8 Asset
library, §9 Data manager) and §2.6's Window menu names those two; §2.5 gives
`Working set` as a read row and `GPU acceleration` as a toggle plus readout.
**`performance_window.gd` folds away** — and its DCC restyle hours earlier is
superseded, not wasted, since the *rows* move. **Inventory what it shows and give
each item a menu-row home or drop it deliberately**, or this quietly loses
capability.

**20. Phone app bar `☰` / `▤`? → STALE.** Adopt `[world pill] · ⌕ · ⋮` per the
2026-08-31 Android canvas; newer-canvas-wins applies. Scopes stage 3 of the shell
rebuild. **Measure that everything the two glyphs reach is still reachable
before deleting either** — the phone MORE rewrite passed exactly that test.

**21. `statusMid`'s `repaint NN ms`? → `_refresh_map()` WALL TIME.** The number a
user can act on and the one measurable honestly without a rendering-server hook.
Quote it as a median with min..max, harness run alone.

**22. Declared-but-unused residue? → DELETE `init_gpu_f64`, KEEP `--good` /
`--accH`.** They look alike and are not: the function is pilot residue with no
caller, the two tokens are declared-and-never-used **in the prototype too**, so
declaring them is fidelity. **Record that reason beside them** or the next
dead-code sweep removes them and is right to by its own rule.

**23. Store distribution and signing? → NOT YET, a deliberate non-goal.** Stay on
debug signing; this repo continues to hold no secret. `--export-release` failing
at signing is **expected and correct** — the unsigned APK it leaves is the good
one. Keep that attached to the APK recipe.

**24. Landmarks in the crate graph? → CONSOLIDATE INTO `cartalith-civ`.**
*(Against the recommendation, which was to ratify the existing split.)* A real
refactor, scheduled as its own row: the terrain-derived half moves in, the
dependency direction wants watching, and **golden tests must not move** — a crate
move that changes a value is a re-baseline and this ruling does not grant one.

*Superseded 2026-09-23:* the owner ruled to **ratify the existing split** after
all (`OUTSTANDING_WORK.md`'s closed "Consolidate landmarks into `cartalith-civ`"
row) — landmark synthesis stays in `cartalith-civ` (`landmark.rs`), the
analytical field library stays in `cartalith_terrain::analysis`. Ruling AP
confirmed no crate split. The consolidation above was never carried out.

**25. WASM target? → NOT YET, a deliberate non-goal.** Recorded as decided rather
than unexamined, because it is not cheap: every crate on the shared path would
have to stay wasm-compatible, forbidding threads, filesystem and some
dependencies in exactly the crates doing the heavy work. Zero `wasm32` hits in
any `Cargo.toml` today, which is correct.

**26. The 16K/32K export codec? → PNG.** Owner, 2026-09-06: *"For the codec in
export use png, even if size balloons. We should just inform the user of the
expected file size."* And, clarifying the deliverable the same day: *"this would
be an user generated monolithic image of the map. No layers, no extensive
information. Just to be used outside of Cartalith in an image viewer."*

The survey had already eliminated the alternatives on their own terms — **WebP
dies at 16 383 px**, below the smaller of the two target sizes, and **JPEG XL
dies on its AGPL encoder**. Size was the only argument left against PNG and the
owner spent it deliberately. The clarification removes the rest of the question:
one flat raster, no sidecar metadata, no layer preservation, no tiling.

**Three consequences follow, and they are build items rather than open
questions.**

**Export RGB, not RGBA — ALREADY TRUE, nothing to change.** Measured
2026-09-06: `render::bake_rect` fills `vec![0u8; w*h*3]`, `encode_png_rgb8` takes
exactly that, and `write_tiles` cuts 3-byte runs. **There is no alpha on this
path to drop.** This paragraph first claimed dropping it "cuts the pre-encode
allocation by a quarter" and quoted a saving of 2.75 → 2.06 GB at 32K; that
saving was never available, because the buffer has always been three-channel.
The instruction stands as a constraint on anything added later, not as work.

**And the memory figures it quoted were the RAW BUFFER, not the peak** — the
error that mattered. `w*h*3` is 2.06 GB at 32 768 × 20 976 and 515 MB at
16 384 × 10 488, but the export also allocates the local-contrast pass's luma
and its blur buffers. **The file's own budget said 15 B/px and was itself too
low** — `blur_once` allocates two buffers, not one, and both live until it
returns. Corrected bound **23 B/px**, against a **measured 21.7 B/px** from
host-polled peak resident memory. **So 32K really costs about 15.8 GB and 16K
about 3.95 GB** — 7.7× what this ruling first said. Anything reasoning about
whether a device can hold an export must use the peak, not the buffer. Establish that the
renderer's output really is opaque everywhere before dropping the channel; if
any pass writes alpha, composite onto the theme's ground rather than keep it.

**Report memory as well as file size, before the run.** The instruction is to
tell the user the expected size, which is only useful *ahead* of a long export —
the Data-manager route pane's ESTIMATE block is the existing shape for that.
Derive bytes-per-pixel from real exports at smaller sizes rather than a generic
PNG rule of thumb: map imagery compresses unusually well, so a textbook figure
will be wrong in the user's favour and still wrong. **Memory is the harder
constraint** — and by more than this ruling first allowed. Against a real peak
of ~15.8 GB at 32K and ~3.95 GB at 16K, a phone that already peaks near 878 MB
on a 2048×1311 world cannot hold **either** new size. **The export refuses
rather than dying mid-run** (built 2026-09-06): a failed `Vec` inside a
GDExtension aborts the process and takes the editor and any unsaved world, so
`refuse_unaffordable` runs before the allocation. **Note it gates every width,
the three that shipped before this ruling included** — a deliberate behaviour
change, since an 8K export on a device with 2 GB free aborted today.

**The FILE is far smaller than §6 guessed, and in the wrong direction.**
Measured across three worlds: **213.9 MB at 32K** (208.3 .. 229.8) and 80.4 MB
at 16K — a 9.6× compression ratio, not the 2-4× §6.3 assumed, so its
"500 MB - 1 GB" is 2.3-4.7× too high. This ruling warned a textbook figure would
be "wrong in the user's favour"; it was wrong **against** the user instead. The
estimate now ships a model fitted to five real exports.

**PNG is scanline-ordered, and that is still the good news — but the prototype
cannot be recovered, and this ruling was wrong to say it could.** It said
*"recover that prototype from history rather than rewriting it"*. **It is not in
history:** the banded renderer was reverted *before* its pass committed.
`git log --all --diff-filter=A -- '*export_bands*'` returns nothing, and
`git log --all -S ExportBandPlan` returns only two commits whose diffs are prose.
**`EXPORT_SCOPE.md` §4.1-§4.3 is the entire surviving artefact**, and any banded
implementation is a rewrite against that description. The design property holds
— a band of rows is what a PNG encoder consumes next, where a tiled format would
not be — so the approach is right and only the "recover it" instruction was
false. **Note also that the existing `tiled` flag is NOT this**: `write_tiles`
slices tiles out of an already-whole raster, so it costs the same peak and buys
nothing at 32K. Check Godot's own
`Image`/`save_png` dimension limits early: if it cannot write a 32K PNG in one
call, the banded path stops being an optimisation and becomes the only route.

Unchanged by this ruling: **the render-once decision still has to be reversed**
(ruling 15's first cost), and what depends on it must be established first.

**27. The timeline stores mutations, not snapshots.** Owner, 2026-09-06: *"for
the timeline we basically only have to track mutations per year. If a position
doesn't change for 50 years that's 50 datapoints we do not need."*

**The current shape is worse than the archive-size discussion suggested, and the
memory cost is the headline.** `TimelineSnapshot` is `{ year, territory:
Vec<i32>, settlements: Vec<NamedSettlement>, ways: Vec<Way> }` — every recorded
year keeps a **full territory raster and a complete copy of every settlement and
way**. `CivData.timeline` is a live `Vec<TimelineSnapshot>`, so this is resident
memory first and archive size second: one snapshot's territory at 2 048 × 1 311
is **10.74 MB in RAM**, and the phone already peaks near 878 MB with no timeline
at all.

**On disk the redundancy is real but milder, and an earlier framing of mine was
wrong.** Deflate compresses each year's entry **independently**, so temporal
redundancy is entirely unexploited — 100 unchanged years cost 100 × ~40 KB, not
~40 KB. The 294× figure measured for a territory raster is *spatial* coherence
within one year and says nothing about the year-over-year case this ruling is
about.

Build notes, not decisions:

- **The unit is a mutation** — a cell whose owner changed, a settlement whose
  fields changed, a way added or removed. Everything else is inherited.
- **Reconstruction must be exact, and that is the property to test:** replay to
  year N and compare against a full snapshot taken the old way. A delta chain
  that drifts is worse than the redundancy it replaces.
- **Keyframes are probably still wanted**, because the timeline has a year cursor
  the user drags and pure deltas make a late year replay from the beginning.
  State the interval and why.
- **This ends `SAVEFILE_COMPAT.md` §10.2's `history/territory/<year>.i32` as the
  on-disk shape**, so it needs a `format_version` bump and §18.4's **fail-loud**
  discipline: a reader that ignores the marker must not read plausible-looking
  noise.
- **Measure resident memory and archive size before and after** rather than
  asserting the win.

**28. LOD tiles are stored in the save, optionally.** Owner, same message: *"the
LOD tiles should be stored in the save, or at least optional to include."*

**The archive can already carry them, which makes this smaller than it looks.**
`cartography/tiles/**` round-trips today as **foreign entries**, with a test
asserting a tile survives open-and-resave byte-identically. This is promotion to
a first-class optional slot, not new plumbing.

Two things it does need:

1. **A producer.** Tiles are synthesised on demand (`lod_bridge::
   synthesize_tile_rgba`) and the atlas cache is explicitly deferred at M3, so
   nothing currently holds a tile set to write.
2. **Invalidation.** Tiles are *derived*, so a stored set is a cache that can go
   stale against a regenerated or sculpted heightmap. `cartalith-spatial`'s
   `StageGraph`/`Staleness` is the existing mechanism. **Silently drawing a stale
   tile over a re-sculpted world is the failure to design against — prefer
   dropping them to drawing them.**

**Optional means the default must be chosen.** Recommended **off, with the size
shown at save time**: a pyramid is ~4/3 of its base level, which makes this the
one slot capable of outgrowing the three float grids that dominate the archive
today. **Measure a real pyramid before writing a default into the UI** — the
previous ruling in this file shipped four unmeasured figures.

**29. Tiled output lives in the save path only, never in Data ▸ Export.** Owner,
2026-09-06: *"the tiled output should only live in the save menu. It has no merit
in the export menu."*

**This resolves PR-10's open question by rejecting its premise rather than
answering it.** The round-3 canvas took Gaea's lesson — that what you build and
how it is written are different objects — and proposed a **Build dialog plus a
persistent Build Manager under `Data ▸ Export`**, with build type, tile grid and
inter-tile blending as a named, saved, reusable definition. The owner's answer is
that there is no such object here: a tile pyramid is **not an export product**,
it is part of what a project stores.

**It agrees exactly with ruling 28, which was decided independently a few hours
earlier**, and the two together now say one thing rather than two: tiles are an
**optional slot inside the project archive** (`cartography/tiles/**`, already
round-tripping as a foreign entry), written when the user saves, defaulting off,
with the size shown at save time. **Ruling 28's "size shown at save time" now has
a home** — the save affordance, not a preferences pane and not an export dialog.

**What this deletes from the design, and it is most of it:**

- no build dialog, no build manager, no saved build definitions;
- **no build type, no tile grid, no blending percentage** — those describe a file
  layout the user chooses, and there is no such choice when the destination is
  the archive's own slot;
- `Preferences ▸ Tiles & LOD` keeps only what changes how the app **draws right
  now**: the atlas-cache size cap (a `_todo` row today), tile size (256/512/1024
  as shipped, not the canvas's four), the memory readouts, and clear/rebuild.

**Do not conflate this with ruling 26.** The 16K/32K PNG is a *monolithic single
image for an external viewer* — one flat raster, deliberately not tiled, and the
owner scoped it that way on the same day. Tiled output going to the save path
takes nothing away from it: they are different artefacts with different
destinations, and the export menu keeps the one it already has.

---

## 2026-09-07 — three rulings from the GUI parity work

All three were put to the owner with the measurement that raised them, and all
three were answered the same day. **Two are code; the third deliberately is
not.**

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

**The question.** The owner asked for the selected option to be **bold**. What
shipped is IBM Plex Mono **Medium (500)** — measured at **+3.3% ink**, real and
repeatable and subtle. True Bold (700) means a fourth face.

**Ruled: keep Medium, and add the accent ink to the selected chip.**

**The reason is layout, and it is the whole point of the ruling.** Medium’s
advance is **identical to Regular at 93.00**, so nothing re-flows. A Bold face
has a wider advance and would re-flow **every chip row** — and chip rows on the
phone are exactly where this project’s clipping defects have been appearing
(`CREATE WORLD` at 7 of 46 dp painted, the SAVE foot’s primary button
off-screen). **Colour costs no layout at all**, so it buys legibility for free.

**This supersedes the literal reading of the owner’s own earlier wording**
(*"make the text of the selected option bold"*) — by the owner, with the
trade-off in front of them. **Record it at the call site** or a later
conformance pass will read the accent as drift and remove it.

### Ruling C — the invisible OFF switch track is a CANVAS defect, not a shell one

**The question.** On the light palette an OFF switch is a lone dark knob: its
track is `#f4f2ee` against a `#fbfaf7` ground, **1.03:1**, so the track is
invisible and the control does not read as a switch. **`ENV:1354` specifies
exactly this**, so changing the shell would be a deviation from the reference.

**Ruled: take it back to the designer. Fix the REFERENCE, not the shell.**

**So this is the one ruling that produces no code change, and that is
deliberate.** Parity with the canvases is the standing definition of done for
GUI work; patching the shell around a canvas defect would put the two out of
step and guarantee a later conformance pass reverts it. **Same principle that
settled the radius question:** one source of truth, and when it is wrong you
change it there.

**Until the canvas is corrected the shell keeps drawing `ENV:1354` as written**,
and `_cklight_probe` continues to pin it — so the current behaviour cannot drift
while the question is open. **Do not "fix" this in `dcc_widgets.gd`.**

---

## 2026-09-07 (late) — the two tablet exceptions, so "100%" has a meaning

**Context.** The owner checked the tablet and found it still shows the PC
layout. `TABLET_UI_SPEC.md` had parked adoption behind *"an owner decision that
has not been made"* — a decision that had in fact been given the same day. Of
the canvas’s items, §4.2 named exactly **two as not adoptable**, and those two
decide what "match 100%" can mean on tablet. Both are now ruled.

### Ruling D — `Run stage NN` is DRAWN, and runs the whole pipeline

**The question.** The canvas draws a run button per pipeline stage. **The
engine has no partial recompute** — one `generate()` resolves all ten stages
together, and they share state.

**Ruled: draw the buttons as the canvas draws them, wired to a FULL run**, with
that stage’s result brought into view. Visually 100%, no engine work.

**The obligation this creates, and it is the whole reason the ruling is written
down: the affordance implies a capability the engine does not have.** Each
button MUST carry a tooltip saying it recomputes the whole pipeline — stages are
not independent. **A control that silently does something larger than its label
says is the defect this project keeps finding**, so this one says it out loud.

**Explicitly NOT ruled: partial recompute is not being built.** It was offered
and declined as Phase-scale — it needs a per-stage dependency graph, cache
invalidation, and golden re-verification per stage, and would want its own scope
document. **Do not re-propose it as part of a tablet pass.**

### Ruling E — the tablet shows the ENGINE’s stage names, not the canvas’s

**The question.** The canvas names its ten stages differently from
`progress.rs::STAGE_NAMES`, which `_assert_stage_names()` actively guards
against drift.

**Ruled: keep the engine’s names.** A recorded, deliberate departure from the
canvas’s labels.

**Why this is the conservative answer rather than the lazy one.** The guard
stays meaningful, the golden fixtures are untouched, and — the part that decides
it — **a user reading a progress bar sees the same words the logs and the error
messages use.** A display-name mapping would have kept the guard working on ids
while making the UI and the logs disagree, which is a debugging cost paid every
time something goes wrong, forever, to win a resemblance.

**Renaming the engine’s stages was also declined:** it touches `progress.rs`,
the guard, every golden fixture carrying a stage name, and the documents quoting
them — **and it changes strings the HTML reference produced, which is the parity
baseline this whole port is measured against.**

**So "100% on tablet" now means: every layout and style, with these two named
exceptions, both recorded at their call sites.**

---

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

---

## 2026-09-08 — Ruling G, made and WITHDRAWN the same hour

### Ruling G — **WITHDRAWN the same hour it was made.** `action()` does NOT take `2px 12px`

> **WITHDRAWN 2026-09-08, refuted by the batch’s own verifier and then
> confirmed by a fourth independent census. The ruling below is WRONG and is
> kept only because how it was wrong is worth more than the ruling was.**
>
> **The census had the right arithmetic and the wrong population.** The
> canvas *does* disambiguate the action button — the thing this ruling and
> the backlog row both said it does not. It tags every radius-8 node with a
> height role variable, and that role **is** the population:
>
> | Role | Resolves to | What it is | N |
> |---|---|---|---|
> | `--btnH` | 28px | **the action button** | 14 |
> | `--ctl` | 24px | the small inline chip | 15 |
> | `--tool` | 30px | the tool bar | 1 |
>
> **All eight `2px 12px` nodes are `--ctl` (7) or `--tool` (1). Not one is
> `--btnH`.** And `role_px("btn_pad_x"/"btn_pad_y")` feeds exactly `action()`
> and `modal_button()`, both `--btnH`-class — so the ruling moved the inline
> chip’s padding into the button’s slot.
>
> **What `--btnH` actually draws:** `4px 14px` ×3, `4px 15px` ×3,
> `4px 13px` ×3, `6px 18px` ×2, `0 14px` ×2, `4px 12px` ×1 — **y=4 on 10 of
> 14, x=14 on 5 of 14**, the only x with a plurality.
>
> **So the shipped code was already half right and the ruling made it worse.**
> `action()`’s own literal is `10`/`4`; **y=4 is the canvas figure**. Only x
> is open, 10 against a plurality of 14 — and that is the half with the named
> regression history, so it stays guarded and unapplied.
>
> **The gate worked and was overridden.** The brief said a re-count
> disagreeing with 8 of 18 must stop and report. The lane recounted, got 47
> nodes rather than 18, reasoned that *"the rule protects the winner, not the
> literal fraction"*, and implemented. **The winner was itself wrong under the
> population the key actually serves, which is precisely what the gate
> existed to catch.** A stop-and-report gate that is reasoned past is not a
> gate.
>
> **Reverted in the tree**: `btn_pad_x`/`btn_pad_y` are back at the shipped
> `[11, 18]`/`[3, 9]`, and the correct census is written into the comment
> above them. **Four wrong figures have now passed through this one row**
> — `4px 12px`, `3px 11px`, `2px 12px`, and 18-as-the-population — which is
> the argument for counting the population before the plurality.

**Not an owner ruling.** Made by the main loop under the owner’s standing rule
that **the canvases in `design/mcp-2026-09-07/` are the authority for GUI**,
and recorded here so it is not re-litigated in the next brief. **Reverse it
freely** — it is a judgement on a genuinely ambiguous canvas, not a fact.

**Why the row stalled.** It had been re-opened at the canvas on 2026-09-07 and
**both figures previously in play turned out to be wrong.** `4px 12px` occurs
four times in the PC canvas and **on none of the controls carrying**
**`border-radius:8px`** — the shape the shell’s buttons use.
`DccTheme.ROLE["btn_pad_x"]`’s own comment claimed `3px 11px`, but **every**
instance of that in the canvas carries `border-radius:999px`: it is a **pill**
(the add/subtract mode chips, the breakpoint targets), not the action button.
**A false claim sitting in shipping code**, corrected in place with a census.

**What blocked it was that the canvas draws no single control unambiguously**
**"the action button."** The census of what it gives a radius-8 control:

| Padding | Count | Share |
|---|---|---|
| **`2px 12px`** | **8** | **8 of 18** |
| `2px 9px` | 5 | |
| `3px 10px` | 2 | |
| `0 14px` | 2 | |
| `2px 13px` | 1 | |

**The ruling: take `2px 12px`.** It is the canvas’s commonest treatment for
**exactly the shape the shell’s buttons already use**, which is the narrowest
defensible reading of "match the canvas" when the canvas does not name the
control. The alternative — leaving the shipped `10/4`, which matches **no**
census entry — is the one option the owner’s rule clearly excludes.

**It is conditional on the count, and the lane was told so.** If a re-count
disagrees with 8 of 18, the ruling rests on a wrong number and stops. **A
ruling built on a figure that has already been wrong twice in this row gets to
be provisional.**

**This change has a named regression history and is guarded because of it.**
x 10 → 12 widens and y 4 → 2 shrinks; the same class of change shipped **a
265 px tool bar** and **DS-03’s eight over-wide minimums**. `_ds03fit_probe`
and `_ds03shot_probe` run **before and after**, and a regression in either is a
stop-and-report rather than something to tune around. **A laid-out size is not
a minimum** — the rule that class of bug keeps teaching.

---

## 2026-09-12 — urban generation, fortification, and the LOD zoom target

Given through `AskUserQuestion` on 2026-09-12, after the main loop compared the
owner’s two reference images against the code. **Both images are vendored** at
`design/owner-references-2026-09-12/` — `urban-town-plan-walled-market-town.jpg`
and `lod-zoom-target-aletsch-sentinel2.jpg` — so a lane opens the reference
itself rather than a description of it. The option labels quoted below are the
exact labels the owner selected.

### Ruling H — urban generation moves toward the town plan by all three routes, and a re-baseline is authorised

**The owner selected all three options offered:** *"Renderer first
(Recommended)"*, *"New culture profile"* and *"Change the ported algorithm"*. The
third was offered with the description *"Alter grow/fortify/blocks themselves so
every town changes. Departs from the reference and needs a golden
re-baseline."* **So this is the owner ruling that the handoff’s "a golden
re-baseline needs an owner ruling" requires — scoped to urban generation
(`cartalith-urban`) and to nothing else.**

**The target, as drawn in the plan:** a near-circular curtain with evenly spaced
round towers, and gates only where the approach roads cross it; a citadel
straddling the wall; a central market plaza with a well; radial arterials cut by
a few curving cross-streets into legible wedge blocks; lots along each block’s
frontage with open garden courtyards behind; green commons inside the wall beside
the citadel; suburbs strung along the roads outside the gates, thinning with
distance, with a clear gap left against the wall wherever there is no gate; and
strip farmland in parcels of differing orientation, scattered with trees.

**What the code already has, verified 2026-09-12:** a hull-traced curtain with
gates (`fortify.rs::build_wall`); a bastioned star fort behind `opts.fortified`
(`apply_star_fort`); the plaza and radial streets; epoch growth with wall
generations and an extramural share (`growth.rs`); blocks and parcels; a
courtyard building grammar (`districts.rs`); strip and ring fields; and garden
trees, orchards and wells generated by `hinterland.rs::build_details` — **which
`shell/urban_layout_draw.gd` does not draw at all.** Exactly two culture profiles
exist, `medieval` and `venus`.

**Sequencing is the main loop’s, not the ruling’s**, and follows the option
labels. **Renderer first** — draw what the model already generates; no parity
risk. **Then a third culture profile** — additive: the goldens exercise
`medieval` and `venus` by name, and nothing found pins the count at two. **Then
the algorithm changes**, each recorded as a **deliberate departure from the
reference** — what changed, why, and which golden moved — per
`cartalith-porting-discipline`, and never as a widened tolerance. A re-baseline
under this ruling still re-derives the golden it replaces and names it in the
commit.

**All of it sits behind the GUI.** The owner’s instruction of the same day was to
take the GUI rows first, starting with the tablet interface, which has not been
overhauled yet. None of Rulings H-K reorders that.

### Ruling I — a citadel, and star forts that actually generate

Selected: *"Build a citadel"* and *"Enable star forts"*. **The citadel is new
engine work**: a fortified enclosure attached to the circuit — the plan’s sits
astride the wall on the north-east, with its own towers and a single large
building inside. Today only a *"Castle keep"* civic **building** style exists
(`amenities`), not an enclosure.

**Star forts turned out to be reachable already, and the question that produced
this ruling said otherwise.** It told the owner star forts never appear because
settlements carry no `fortified` trait. **Re-opened at the symbols, that is
false:** `civ_settlement_toggle_trait` (the Place Editor’s trait chips, through
`civ_roster_bridge.rs::toggle_trait`) writes the trait, `urban_bridge.rs` reads it
into the town’s `fortified` request, and `generate.rs` grants the fort when the
town is walled, at least `FORT_MIN` in population and on the `organic` gate
scheme. **What is actually missing is the drawing:**
`urban_layout_draw.gd::_draw_wall` branches on `curtain`, `palisade` and `ditch`
only, and its own comment says the `bastioned` branch was left out because *"this
port’s settlements carry no traits"* — a reason that went stale when trait
toggling shipped. So a settlement marked Fortified can generate a star fort that
is drawn as a plain curtain. **The ruling stands; the work it implies is smaller
than the question made it look.**

### Ruling J — a menu to set a settlement’s city type and regenerate that settlement alone

The owner’s own words, typed into the fortification question: *"Let’s create a
menu to modify city types and be able to regenerate a specific settlement at
will"*. **New GUI capability, verified absent:** `city_viewer_window.gd` carries no
culture, city-type or regenerate control, and `urban_bridge.rs::urban_layouts`
takes settlement indices and nothing that selects a profile. **No canvas draws
it**, so it needs a design derived from the DCC canvases’ own vocabulary (owner
ruling, 2026-08-25) before it is built — and as GUI work it falls under the
standing definition of done.

### Ruling K — the LOD zoom target is the Aletsch image, top-down; sharpness first, then ice

Selected: *"Top-down equivalent (Recommended)"* and *"Sharpness first, then ice
(Recommended)"*. **3D stays parked** (2026-08-31): the target is the image’s
relief, snow, ice and vegetation as read from above, not its oblique camera.
**The order is ruled.** First port `renderBiomeTileRGBA`, so LOD tiles carry
colour rather than a shade ratio — without it no zoom level can add detail. Then
draw ice from fields that already exist: `glacial_kernel`’s carved troughs, the
`passes.glacial_snowline` parameter, and the snow and rock material fractions.
**A glaciation model — ice extent, flow, moraine stripes — was offered and not
chosen.** The owner-supplied research `docs/research/lod extra info.md` is the
design input for both steps.

---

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

---

## 2026-09-13 — Ruling M: Reference Map Reconstruction Mode (owner answers to the research's eleven questions)

**The research is `REFERENCE_MAP_RECONSTRUCTION_RESEARCH.md`** (its questions are §5). The owner's answers, verbatim where given, and what each changes in the proposed design:

1. **Plate-edge roughness — "Tectonic alpha might be it."** **Checked at the symbol, 2026-09-13: it is not an edge control.** `tect.alpha` ("Tectonic α", 0–1.2) is used only in `cartalith_terrain::compute_height`, as `0.5 + α·(0.40·base_field + 0.50·stress) + …` — it scales how strongly plate base and boundary stress raise **height**. Plate edges in the generator are shaped only by warp (`compute_warp`, large-scale bends), Lloyd relaxation and plate count. **Answer 2 makes this moot:** with drawn boundary lines, roughening means displacing the owner's own lines — the generator's warp formula (amplitude) plus a finer detail octave from the same noise. **Confirmed by the owner the same day ("yes"):** edge roughness on drawn lines is **Edge warp** (the generator's `compute_warp` formula, amplitude) **plus Edge detail** (a finer octave from the same noise functions); α stays a height parameter.
2. **How plates are drawn — "Draw boundary lines."** Not sites or painted regions. The user draws boundary polylines over the reference; plates are the regions those lines enclose (closed against the map edge), and the roughening in 1 displaces the lines. Design consequence: the constrained assignment becomes a line-bounded region fill (labelling cells between drawn lines), not a site-seeded Voronoi; lines that do not close a region are reported, never silently joined.
3. **Do drawn plates change height — "No, is only to inform the resources generation step."** Apply rebuilds only the plate-derived substrate the resources step reads, and never touches height, hydrology or climate. **RM-11 ("grow relief from plates") is dropped.** **What "the resources step" reads from plates, checked at the symbols 2026-09-13:** `cartalith_civ::build_resource_potentials` takes `boundary_type` (subduction and ocean–ocean arc cells seed the copper distance field), `shear_field`, `age` and `volcanic`, plus lithology; `cartalith_civ::build_lithology` takes `age`, `volc`, `crust` and `resist`. So Apply must rebuild exactly `plate_id` → boundary mask and **type**, **shear**, stress, **crust**, **age**, **resistance** and **volcanic** from the drawn lines, then mark civ stale so resources recompute — and nothing else.
4. **Plate crust and drift — "As proposed":** inferred from the sculpt (`classify_plate_crust`, `infer_plate_velocities`), with optional per-plate overrides.
5. **Reference image storage — "embed in the save file."** The original image bytes go into the project zip (`annotations/reference.<ext>`), with a size warning.
6. **Registration — "Scale rotation and offset only."** No perspective or rubber-sheet warping.
7. **Placement and canvas — "Not yet, will be the first question when we start this."** No canvas is commissioned now; the first step of the build is the placement/canvas question to the owner.
8. **Editing opened projects — "Automatic, sculpting should always be available."** An opened project becomes editable on open, without a "Continue editing" action: RM-0 promotes a loaded world automatically (rebuilding the substrate, keeping the saved climate). Its open-time cost must be measured and stated; if it is large, the rebuild may run lazily on first edit, but the user never has to ask for it.
9. **Detection scope — "yes, what else would be possible?"** v1 is land/water and rivers. Possible later classes, recorded for the owner: mountain/hill symbols (hachures, icons) as uplift hints; forest and biome colour regions (seeding biome paint); roads and borders as lines; lakes as a separate water class; shallow-sea shading as shelf depth; settlement markers; painted hillshade as a rough height guess; labels by OCR (the least robust).
10. **Formats — yes:** PNG/JPEG/WebP decoded by Godot, PNG also through Rust; source cap 4096 px on phone, 8192 px on desktop.
11. **Export — yes:** the reference image is never drawn into any export.

**Not scheduled.** This ruling records the design decisions; build rows wait until the work is started, whose first step is question 7.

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

**The finding is `OUTSTANDING_WORK.md`'s v2.69 row, checked at the symbol and measured, not merely "confirmed inherited."** `amplify_region`'s underwater term already tapers going down into water and measures symmetric (0.32%/0.32%) at that layer alone — fine. One layer up, `add_zoom_detail` (the deep-zoom octave-stacking pass) gives a water cell zero extra octaves (`if base < sea { continue; }`) while a land cell gets up to six *unclamped* extra octaves with no `[0,1]` clamp on the write-back. Measured on a synthetic coastal gradient: 0.00% land→sea at z=2 rising to 0.17% at z≥4, and 0.00% sea→land at every level tested — strictly one-directional, and more extreme than the HTML's own asymmetry because this port's water cells are fully exempt rather than merely tapered.

**Owner ruling, 2026-09-21: land the fix.** Both functions clamp the excursion toward sea level at half the remaining headroom, per `RC_ENGINE_CHANGES.md`'s own v2.69 entry — fixing only one left a third of the drift in the HTML's own report, so both move together. `cartalith-terrain/tests/golden_parity_amplify.rs` currently pins the asymmetric behaviour byte-exact against the frozen v2.11 reference; that golden is authorised to move, re-derived rather than a tolerance widened, with the change recorded at the symbol per `cartalith-porting-discipline`. This departs from the frozen reference's own generated pixels near every coastline — a real, disclosed parity deviation, not a silent one.

## 2026-09-21 — Ruling P: CA-19, the biome colour table becomes user-editable

**The finding is `OUTSTANDING_WORK.md`'s CA-19 row.** The biome colour table is buildable as a writable, user-facing control today; the only reason it wasn't already exposed is `DECISIONS.md` §7a's general protection against moving a golden without a ruling.

**Owner ruling, 2026-09-21: authorise it.** The fixed palette becomes user-editable; whatever golden currently pins the fixed colours as a constant is re-baselined to treat the table as data rather than a literal, with the change recorded at the symbol.

## 2026-09-21 — Ruling Q: water bodies reclassify by hydrological topology, not size

**The finding is `HYDROLOGY_CLASSIFICATION_RESEARCH.md`, imported verbatim 2026-09-08, and `OUTSTANDING_WORK.md`'s own row on it.** `build_water_bodies` calls the *largest* below-sea connected component the ocean and every other one a lake — size-primary, relative rather than an absolute threshold, but size all the same, with no connectivity, basin-topology, connection-type or map-boundary state anywhere in it. Three failure modes follow directly: a world with little ocean and one huge inland basin makes the lake the ocean (largest wins); a genuinely marine body truncated by the map edge that is not the largest component becomes a lake (the research's `MAP_BOUNDED`/`UNRESOLVED` case, unrepresented here); and a Caspian-shaped case (a saline, connectivity-isolated sea) is unrepresentable in either direction, since salinity is not a stored property and `endorheic` is not a state.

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

**The finding is `OUTSTANDING_WORK.md`'s own follow-up row to Ruling Q**, flagged by the agent that built Ruling Q rather than decided silently: the topology-primary boundary-touching-is-ocean rule was applied uniformly to `world=true` (toroidal) maps, where the X edge is not a real edge at all — `HYDROLOGY_CLASSIFICATION_RESEARCH.md` never addresses wrapped-world topology, so this was a judgment call, not something the research dictated. Confirmed to move real output: every golden file's `case_1_world_wrap` fixture moved under the uniform rule.

**Owner ruling, 2026-09-21: special-case `world=true`.** A wrapped map keeps the old size-primary (largest-below-sea-component-is-ocean) rule; only bounded (non-wrapped) maps use Ruling Q's boundary-touching rule. Needs a build: `build_water_bodies` branches on `world`, and `case_1_world_wrap`'s golden fixture in `golden_parity_waterbodies.rs` (and any of the twelve other re-baselined files whose fixtures are wrapped-world) reverts toward its pre-Ruling-Q values for the wrapped case specifically — re-derive, don't guess, per the standing discipline.

## 2026-09-21 — Ruling U: Refine detail moves to Preferences ▸ Tiles & LOD

**The finding is `OUTSTANDING_WORK.md`'s §3.1 row.** A 2026-09-05 ruling put "Refine detail for the current view" on the WORLD rail beside Bake & finalize; the 2026-09-07 design canvas doesn't draw it there at all, and its GENERATE panel explicitly routes atlas/LOD work to Preferences ▸ Tiles & LOD instead. The canvas postdates the ruling.

**Owner ruling, 2026-09-21: follow the canvas.** Move the control from the WORLD tool-options bar (`app.gd::_tool_options_generate()`) to Preferences ▸ Tiles & LOD. This is the standing "an owner decision is newer than any canvas" rule read the other way around — here the canvas is newer than the ruling it revisits, so the canvas wins.

## 2026-09-21 — Ruling V: GeoJSON import creates an unknown faction rather than remapping or dropping it

**The finding is `OUTSTANDING_WORK.md`'s `FUNCTIONAL_CONTRACT.md` DM-03 row.** The GeoJSON parser is built and hardened (`cartalith_io::parse_geojson`, verified against a 25-case table plus a 20 000-level nest); applying an imported document stalled on one open question: what happens when an imported feature names a faction this world does not have.

**Owner ruling, 2026-09-21: create it.** An unknown faction name in an imported document becomes a new faction in this world, preserving the import's own intent rather than remapping by fuzzy name match or silently dropping authorship into "unclaimed." Still owed alongside the apply logic itself: the Data-manager Import route in GDScript, which doesn't exist yet.

## 2026-09-21 — Ruling W: the pack-import unused-section warning names all four undrawn sections

**The finding is `OUTSTANDING_WORK.md`'s `FUNCTIONAL_CONTRACT.md` cap. 6 row**, re-derived 2026-09-13: the pack-import warning names only `trait` as unused, but `structures.settlement`, `structures.poi`, `custom` and `seamarks` art are every bit as undrawn — none has a compositor reaching the live map. `manifest.rs`'s own comment above `unused.push("trait")` said widening the list was a behaviour decision the owner had not made, and is golden-pinned (`golden_parity_pack_manifest.rs`, `golden_parity_pack_zip.rs`, plus a test asserting the OLD behaviour, `settlement_and_poi_are_not_named_by_the_unused_warning`, which this ruling makes false by name).

**Owner ruling, 2026-09-21: name all four.** Honest disclosure now; drawing any of the four into the live map composite is separate, unauthorised future work. Needs a build: extend the `unused` push-list in `manifest.rs`, invert or remove the now-false test, and re-derive whatever golden fixture pins the warning string's exact wording — the standard re-baseline discipline, not a silent string change.

## 2026-09-21 — Ruling X: `Data ▸ Export ▸ Maps ▸ tiles` stays in the export menu

**The finding is `OUTSTANDING_WORK.md`'s own row, deliberately not ruled on by the 2026-09-07 menu audit that found it.** Ruling 29 (*"the tiled output should only live in the save menu. It has no merit in the export menu"*) scopes its own body to the LOD pyramid and the proposed Build Manager. `Data ▸ Export ▸ Maps ▸ tiles` is a different artefact — a region-marquee PNG tile grid (`PANE_PURPOSE.export_maps`), not the LOD pyramid — and the row's badge, tooltip and code all describe that different thing.

**Owner ruling, 2026-09-21: Ruling 29 does not cover this row. Leave it in the export menu.** No code change — this closes the ambiguity, not a build.

## 2026-09-21 — Ruling Y: build GPU device reuse across generations, with explicit device-loss handling

**The finding is `OUTSTANDING_WORK.md`'s own row, re-scoped by measurement 2026-09-03.** Six pipeline builds total 2.60 ms against a device handshake of several hundred milliseconds — the device, not the pipelines, is where the reuse value is. Holding a `wgpu::Device` alive between `generate_terrain` calls changes lifetime and failure semantics around Wgpu's `lost` flag, which this project has already measured losing on `forward_plus`/Vulkan.

**Owner ruling, 2026-09-21: build it, with a real recovery path for device loss** — not a feature that assumes the device never dies. The `lost` flag must be handled explicitly (re-acquire the device and retry, or fall back to CPU for that generation, rather than an unhandled panic/hang) since this project has already measured hitting it.

## 2026-09-21 — Ruling Z: shrink the phone MAP tab's half-open detent to fit its real content

**The finding is `OUTSTANDING_WORK.md`'s own row, reported and deliberately left unchanged 2026-09-06.** The half-open detent height (`PHONE_DETENT_HALF_FRAC = 0.46`) was transcribed faithfully from the prototype's own `Math.round(fh*0.46)`. The sheet it opens is ~92% blank regardless of world state (933 of 1 003 rows blank with no world, 912 WITH one) — not an empty-state bug, genuinely more vertical space than the real content needs.

**Owner ruling, 2026-09-21: shrink the detent to fit the real content.** A deliberate deviation from the transcribed prototype value, authorised because the prototype's own proportion does not describe this content's actual size. Needs a build: re-derive the half-open fraction (or switch to a content-sized detent if this shell has that mechanism elsewhere) rather than the flat transcribed 0.46.

## 2026-09-23 — Ruling AA: the urban-algorithm town-plan row's radial arterials extend the radial branch, not organic `grow`

**The finding is `OUTSTANDING_WORK.md`'s "change the ported urban algorithm toward the owner's town plan" row (Ruling H), candidate 1.** A scoping pass found the wedge-block geometry the owner's reference image shows (radial arterials cut by a few curving cross-streets) already exists on `cartalith-urban`'s Venus/`"radial"` branch (`radial.rs::build_radial_streets`, sharing `blocks.rs`'s bisector platting with the medieval branch) — but radial towns never call `grow` and are excluded from the wall-lots/faubourg suburb machinery (`generate.rs`: gated on `profile.planning != "radial"`), so the owner's combined image (wedges + suburbs + wall gaps together) needed a choice: extend the radial branch to carry that machinery, or reshape organic `grow`'s own macro-structure instead.

**Owner ruling, 2026-09-23: extend the radial branch.** Port/open the suburb-thinning and wall-gap machinery (already built and verified for the organic branch — commits `5d780dc`/`21c6949`) onto `"radial"` towns, rather than reshaping `grow`'s macro-structure. Lower blast radius: touches the 4 of 29 orchestration golden cases that are Venus/radial, not the 25 organic-branch cases a `grow` reshape would put at risk.

## 2026-09-23 — Ruling AB: IN-13 trade prices are scarcity-derived from `TradeBalance`

**The finding is `OUTSTANDING_WORK.md`'s IN-13 row's remaining "prices, tariffs" piece.** No price exists anywhere in the engine today (`TradeFlow::volume` is a physical demand quantity, not monetary); the obvious candidate input is `TradeBalance`'s already-computed per-good surplus/deficit, but using it as the price basis is a design call, not a code-derivable default — the alternative was a new fixed per-good table, which the reference has none of to port (values would be invented).

**Owner ruling, 2026-09-23: derive price from `TradeBalance`'s existing surplus/deficit (scarcity-based).** No new authored data. This still leaves open how the derivation itself is shaped (the specific curve from surplus/deficit to a price number) and the three other IN-13 blockers unresolved (tariff-rate source — reuse `civ_faction_relations` or a new field; confirming a faction-aware match doesn't move the existing single-faction/no-tariff probe output; caravan entity semantics) — this ruling settles only the price-basis question.

*Status note, 2026-09-24:* the price is built (`bbc255f`, each `TradeFlow` carries `price`). The other blockers were ruled by AE (tariffs), AF and AP (caravans) and AQ (sea lanes).

## 2026-09-23 — Ruling AC: a citadel enclosure is sited on a settlement's size tier, not faction-seat status

**The finding is `OUTSTANDING_WORK.md`'s "a citadel enclosure straddling the town wall" row (Ruling I), whose own text named "settle the design first: which settlements get one" as a separate blocker independent of the GUI-sequencing gate (which was lifted 2026-09-22).**

**Owner ruling, 2026-09-23: largest settlements only, by size tier — not gated on faction-seat status.** Matches how the existing rare bastioned-wall star fort is already gated by size/class. Still open: whether the citadel's area counts inside the wall circuit for growth purposes (the row's own second named question), and the citadel's own build (nothing like it exists yet — `fortify.rs` has no castle-enclosure construction, only the curtain/gates/spurs/star fort).

*Stale, noted 2026-09-24: the citadel is built.* It is `cartalith_urban::citadel::build_citadel`, gated in `generate.rs` on `CITADEL_MIN_POP` (this ruling's size tier), in `9467a23`. Whether the citadel's area counts toward growth is still unruled.

## 2026-09-23 — Ruling AD: courtyard-perimeter blocks are gated by outermost ring, distance from market

**The finding is the urban-algorithm town-plan row's candidate 4, "perimeter lots with open courtyards held at high density"** — real, un-shipped work (courtyard buildings exist today only as per-parcel typology on strip lots, not the ring-around-a-shared-courtyard block subdivision the owner's image describes), blocked only on what "perimeter" means structurally: the outermost ring by distance from the market/town centre, a district flag, or a rules threshold.

**Owner ruling, 2026-09-23: the outermost ring by distance from market.** Matches how other density gradients already keyed on market distance work in this engine (e.g. Clark's demand-decay gradient in `growth.rs`). Not yet built — this ruling settles only the gating definition.

*Stale, noted 2026-09-24: built* as `cartalith_urban::courtyard::build_courtyard_rings`, which `generate.rs` calls with `anchors.market` (`ae6a8c8`).

## 2026-09-23 — Ruling AE: IN-13 tariffs get their own relationship field, not `civ_faction_relations`

**The finding is IN-13 trade flows' second remaining sub-question**: whether a cross-faction tariff rate reuses `civ_faction_relations`'s existing pairwise score, or needs a dedicated field — `civ_faction_relations`'s own module doc is explicit that it deliberately is not diplomacy/treaties/vassalage, so reusing it for tariffs would repurpose a value past its stated scope.

**Owner ruling, 2026-09-23: a new relationship field**, not a reuse of `civ_faction_relations`. Not yet built — this settles the source, not the field's own shape or default values. Two of IN-13's four original sub-questions remain: confirming the faction-aware trade match doesn't move the existing single-faction/no-tariff probe output (a verification constraint, not an owner decision), and caravan semantics (settled below, Ruling AF).

*Stale, noted 2026-09-24: built.* `cartalith_civ::trade::Tariff` and `tariff_rate` shipped with AB's pricing in `bbc255f`.

## 2026-09-23 — Ruling AF: one caravan is one aggregate shipment per way

**The finding is IN-13 trade flows' fourth sub-question**: what a "caravan" entity represents — one `TradeFlow` row, an aggregate per way, or a manually-initiated shipment — which decides whether caravans are a visualization of the existing stateless trade match or a real simulated, persisted thing with its own movement/consumption rules against the Timeline's year cursor.

**Owner ruling, 2026-09-23: one aggregate shipment per way** — a periodic bundle of all matched trade volume currently routed over one way, not one entity per individual flow and not a manual player action. Closest in shape to `cartalith_civ::travel_library::Journey` (route + start_year + a persisted DTO), fewer entities than a per-flow model, easier to keep in sync with `trade_flows()`'s own deliberately stateless match. Not yet built — the exact tick/refresh cadence against the trade match and the Timeline's year cursor is still an implementation detail for whoever builds it.

*Superseded in part, noted 2026-09-24.* **Ruling AP** (2026-09-23) kept "one per way" and replaced the persisted, `Journey`-shaped entity with a **derived view**: one row per loaded way, rebuilt from the live trade match, nothing saved. So the cadence question above no longer arises. The land half is built as that view (`da51a57`: `TradeNetwork::way_goods`, and `civ_trade_flows`'s `caravans` array). Ruling AQ gave sea lanes one caravan each; that half is not built.

## 2026-09-23 — Ruling AH: keep 2048×1311 as the Android resolution ceiling

**The finding is `MEMORY_OPTIMIZATION_SCOPE.md` §8's own row**: 4096px needs 2.41 GiB and 8192px needs 9.65 GiB, so 2048×1311 is the last preset that fits Android's real memory budget; the doc twice declined to change `RESOLUTION_PRESETS` unilaterally.

**Owner ruling, 2026-09-23: keep 2048×1311 as the Android ceiling.** Higher presets stay desktop-only where memory allows. Documentation-only — no code change needed.

## 2026-09-23 — Ruling AI: fix military manpower's era-fixed standing-army ratio, and make it vary by agricultural/industrial development too

**The finding is `MILITARY_MANPOWER_SCOPE.md`'s finding 2**: on sparse worlds (33 settlements), standing armies read 0.19–1.20% of population against a 1–2.5% target band, traced to the model sitting at Imperial Rome's fixed ratio regardless of era — the era table's own "standing" column was meant to vary, and never has. Fixing it moves outputs already validated against the owner's worked example.

**Owner ruling, 2026-09-23: fix it, and go further — the ratio should also vary by how agricultural vs. industrialised a nation is**, in the owner's own words: *"a heavily industrialised nation needs less manpower to foot a larger army than an agricultural nation that is dependant on individual farmers without machines."* **This maps directly onto an axis the engine already has**: `roster::AG_TECH_LEVELS` (6 tiers, `farmers_per_urbanite` derived from a real historical series — England's agricultural-labour-share data, CAMPOP/Broadberry & Gardner 2013 — already a per-faction field, `FactionEntry::ag_tech`, defaulting to `"traditionalAgrarian"`) — no new classifier needed, reuse it. Re-validate the fix against the owner's original worked example within a stated tolerance, not just against the sparse-world band.

**Correction, 2026-09-23, same day — this ruling's own premise was false.** A dispatched build read `manpower.rs` fresh (last touched `45630cc`, 2026-09-06, untouched by anything today) and found there is no era-fixed ratio: `standing = total × (1−α) × ecological_factor × fiscal_extraction_efficiency / SOLDIER_UPKEEP`, where `α = f/(1+f)` already comes from `AG_TECH_LEVELS.farmers_per_urbanite` — the exact mechanism this ruling asked for **already exists and is strong**, measured at an equal population/land/institutions: 1 090 (subsistence) → 2 219 (traditional) → 24 617 (industrial) standing army — **11.09× over traditional, 22.6× over subsistence** (arithmetic corrected 2026-09-23: this read "1 090 → 24 617, an 11.09× spread", but 24 617 / 1 090 = 22.6×). `ERA_BANDS` is read only for the pass/fail *verdict*, never as an input to the headcount — `era_for` is an *output*, which is what "era should not be the driver" actually asked for. "Imperial Rome's ratio" in finding 2 described a measured *result* at one ag-tech level, not a hardcoded constant — the only literal ratio in the chain is `SOLDIER_UPKEEP = 3.0` (Roman legionary pay against a subsistence wage, per its own doc, unrelated to era). No behaviour was changed; one mutation-tested unit test was added pinning the 11.09× spread. Re-measured with today's date (post Ruling 11's ecological-ceiling raise and today's government-default wiring): the sparse 33-settlement world now reads 3 of 6 factions within band (was 1 of 6 in the stale finding-2 text), and a 108-sample sweep across seeds/world-sizes found most of the remaining "below band" cases trace to a *different*, already-known effect (finding 3's map-scale/ecological-factor interaction: 33 of 36 below-band cases on an 800 km world vs. 11 of 36 on a 2000 km one) — not era, not industrialization. **Options for a fresh ruling**: (a) accept the ag-tech rule as already satisfied, correct finding 2's stale figures; (b) take on the map-scale normalization of land-capacity÷population separately (its own ruling, not this one); (c) rule on whether the era table's own band shape (non-monotone in α — the Iron Age band sits *above* the High-medieval one) should be reproduced by re-fitting `SOLDIER_UPKEEP` to vary with α, which would re-baseline the owner's original Kingdom A/B worked example. **`MILITARY_MANPOWER_SCOPE.md` finding 2 and this ruling's own "never has" wording are both stale** and need correcting once the owner picks an option.

**Owner ruling, 2026-09-23, same day: all three.** (a) The ag-tech scaling is accepted as already satisfying the original ask — that piece of finding 2 closes. (b) Take on the map-scale normalization of land-capacity÷population as a real follow-up build. (c) Re-fit `SOLDIER_UPKEEP` to vary with the ag-tech share (α), reproducing the era table's own non-monotone band shape, accepting that this re-baselines the original Kingdom A/B worked example — re-derive it, don't just widen a tolerance around the old numbers.

## 2026-09-23 — Ruling AJ: add the save-format byte-plane shuffle; leave lossy u16 quantization alone

**The finding is `STATUS.md`'s save-compression row**: a byte-plane shuffle would make saves 27–36% smaller and write faster (lossless), but needs a `format_version` bump and ends the save format's current "bare dump, no transformation" promise (`SAVEFILE_COMPAT.md` §8). A separate, lossy option — quantizing saved rasters to `u16` — was also on the table, currently barred by this project's own parity-testing rules.

**Owner ruling, 2026-09-23: add the byte-plane shuffle. Do not add u16 quantization** (not asked for, stays barred). `SAVEFILE_COMPAT.md` §8's bare-dump promise needs correcting to record the shuffle as a deliberate, disclosed departure, the same way every other save-format decision in that document is recorded.

**Built same day, commit `027248c`.** `PROJECT_FORMAT_VERSION` 1→2; fail-loud by entry name (`rasters/heightmap.shuffled.f32`), not version number, so a pre-change reader refuses the archive under §6.4 rather than misreading shuffled bytes. Real backward-compat proof: a genuine v1 archive generated with the unmodified pre-ruling writer reads bit-identically and re-saves cleanly to v2. Measured 25.2–36.3% smaller across three grid sizes, writes faster too. `SAVEFILE_COMPAT.md` §8/§18 corrected in place.

## 2026-09-23 — Ruling AG: unify label glyph layout on `map_overlay.gd`'s own (more recent) font-size model

**The finding is the `label_glyph_layout` row** (`UNWIRED_FUNCTIONS.md`): two competing label-layout implementations exist — the engine's `label_glyph_layout`/`arc_label_layout` (Rust, `cartalith-civ/src/labels.rs`, introduced `29d0f50`/`611c5fa`, 2026-08-18) and `map_overlay.gd`'s own GDScript re-implementation with a different font-size model (introduced `fd9de7c`, 2026-09-01, **two weeks later**). `label_box_at`/`label_handles` already size off the engine's (older) font model, while the drawn glyphs size off the GDScript file's own (newer) model — a real mismatch between hit-testing/box placement and what's actually drawn.

**Owner ruling, 2026-09-23: unify the models under the most recent one.** Checked at the symbol before recording this: `map_overlay.gd`'s own font-size model is the more recent of the two (2026-09-01 vs. 2026-08-18), so unification means bringing `label_box_at`/`label_handles` onto `map_overlay.gd`'s own model — not switching label drawing to call the engine's `label_glyph_layout` as originally proposed (that would have reverted to the OLDER model). Whether the engine's `label_glyph_layout`/`arc_label_layout` should also be updated to match (so the two stay unified going forward rather than just patched once) is an implementation call for whoever builds this, not decided here. Not yet built.

## 2026-09-23 — Ruling AK: the general tool row (Inspect/Measure/Region-select/domain tools) moves to a new always-visible top bar, overriding the current design canvas

**The finding, disclosed honestly rather than hidden**: the owner sent three screenshots of the running app (WORLD, CIVIL, CARTO) showing the "TOOLS block" — Inspect, Measure, Region select, Pan (a disabled legend), plus per-domain tools (WORLD: Biome paint, Sculpt-mode only; CIVIL: Settlement/Territory/Way/Route; CARTO: Icon/Label) — as a horizontal `HFlowContainer` row inside each domain's own left-dock panel, and asked for it to move into "a horizontal toolbar that sits on top, following the dcc design from claude design." **A dispatched build checked the actual current canvas before building anything, and it does not agree**: `design/dcc-environment-2026-08-31/Cartalith DCC Environment.dc.html` (`ENV:316-327`, `ENV:1828-1829`; confirmed against `spec/04-left-dock.md` §2.4 too) draws these tools as text pills with key-letter hints, pinned in the **left dock**, not a top bar. The only top bar any canvas draws is the existing Sculpt/Paint/Measure toolbar (`Cartalith Paint Toolbar.dc.html`, already built as `tool_bar.gd`'s `DccToolBar`), and it appears only while one of those three specific tools is armed — it was never meant to carry general tools like Inspect/Measure/Region-select.

**Owner ruling, 2026-09-23: build it as instructed anyway** — a direct owner decision outranks a design canvas, this project's own standing rule (`DCC_SHELL_SPEC.md`'s own precedent, cited elsewhere in this file). Three follow-up questions the build surfaced, all confirmed the same day: **keep the new bar as built** (icons, not the canvas's text-pill style; always visible, not conditional on an armed tool the way the canvas's own top row is). The phone is deliberately unchanged (no top bar in the phone spec, `06-phone.md` §6.3) — not raised as a question, disclosed here since it's a real, if minor, platform divergence from this ruling's own desktop/tablet scope.

**This is a real, disclosed departure from the current canvas**, recorded per this project's own rule that an owner decision does not silently override a design document — the canvas itself should be corrected or annotated to match, the same way other owner-overrides-canvas moments in this file are recorded, so a future pass doesn't get re-confused by the mismatch.

## 2026-09-23 — Ruling AL: a generated landmark draws its own per-kind glyph inside its class ring, and can be clicked to inspect

**The finding is the owner's report, verbatim:** *"currently all landmarks are rendered with the same circle and not the associated icon from the generative settings. Nor can I click to inspect them on the map."* Both halves were true at the symbol. `map_overlay.gd::_draw_landmark_ring` drew an open ring (radius = class, size within class = importance) and nothing else, although `shell/dcc_icons.gd` already carried a glyph for every one of the 49 engine kinds (`landmark_glyph()` resolves all 49; checked against `cartalith_civ::landmark::kinds()`) and nothing in `map_overlay.gd` called it. And `_gui_input` hit-tested settlements only, so a landmark had no click target at all.

**What is KEPT from ruling 14 (2026-09-06), and why it is still right.** The ring stays. Its radius still encodes CLASS (`LANDMARK_CLASS_RADIUS`) and its size within the class still encodes `importance` (±25%), which were the two readable fields ruling 14 chose the ring over a flat per-kind glyph to keep. The class colours are unchanged (cool neutral for physical classes, the civ accent for cultural). The "one layer, the ring wins over a generated POI glyph at the same cell" de-dup (`_icon_shadowed_by_ring`) is untouched and its three probes pass unchanged (`_iconmerge_probe`, `_ringdedup_probe`, `_vfy_iconmerge_probe`).

**What is ADDED.** Inside each ring, `DccIcons.get_icon(DccIcons.landmark_glyph(kind))`, tinted the ring's own class colour, over a translucent dark plate (`LANDMARK_PLATE`, alpha 0.62 — translucent for ruling 14's other reason: a landmark annotates the terrain, it does not sit on top of it). A 16-unit glyph is illegible inside a 4.5 px ring, so every class radius is multiplied by `LANDMARK_MARK_SCALE` = 2.0, which preserves the class RATIOS (continental is still 2x local; the largest local is still smaller than the smallest continental). The glyph is rasterised at the smallest bucket (`LANDMARK_GLYPH_RASTERS`) at or above its on-screen size, read from `get_screen_transform()`, so it stays crisp under camera zoom without caching one texture per continuous size. **A kind with no glyph** (none exists today; the engine's type list is data and can grow ahead of the glyph table) draws the pre-AL ring alone — never a wrong or blank icon.

**One ordering change, forced by a measurement.** Landmarks now draw BEFORE hand-placed icons, not after: with a plate and a glyph, a ring drawn last covered an authored icon on the same cell (`_vfy_iconmerge_probe` measured the authored POI at 0 pixels; it was 32 before AL and is 45 after the reorder). Authored content wins the pixel; the ring still shows around it.

**Click to inspect.** `map_overlay.gd` gained `landmark_hovered`/`landmark_selected`, fired from `_gui_input` exactly where the settlement pair fires (mouse and touch-hold paths both), re-emitted by `viewport_host.gd` and fanned out by `app.gd::_wire_selection()` to any workspace with `on_landmark_selected`. The right dock has a new `CTX_LANDMARK` context showing every field `bridge.landmarks()` returns — kind (the engine's own label), class, elevation (m), importance and suitability (%), cell, and the causal chain as a numbered list, which is the generation's own reasoning and so what "inspect" means here. Hovering draws the same on-canvas card a settlement hover does. The context is dropped on regenerate, world load and a landmark re-run, since the row is a snapshot of a replaced list.

**Settlement vs landmark under one pointer: the NEARER CENTRE wins, an exact tie goes to the settlement** (`_pick_mark`). Not "settlement always wins" — a town inside a ~20 px ring would make the landmark unclickable from most of its own mark; not "landmark always wins" — a small pin inside a big ring would lose its clicks, a regression. Right-click is unchanged (settlement hit only).

**Disclosed cost:** the marks are twice their pre-AL size, so a dense world reads busier at fit zoom (321 landmarks on the probe's pinned 800 km world). `LANDMARK_MARK_SCALE` is the single knob if the owner wants them smaller; below ~1.5 the local-class glyphs stop being legible. The selected landmark is not highlighted on the map (a settlement pin is not either).

**Verified** by `cartalith-native/godot-project/_lmglyph_probe.gd` (windowed): synthetic pixel checks (different kinds differ, a no-glyph kind puts no ink inside its ring) and a live shell on a pinned world with a real `landmark_run()` — a click on a landmark puts every field of `bridge.landmarks()[i]` in the dock, and settlement / empty-map clicks behave as before. GDScript only; no Rust touched.

## 2026-09-23 — Ruling AM: a settlement's authored history events are a `chronos` block in its own vault note, in the Chronos Timeline plugin's exact syntax

**The question.** `STORY_PLANNING_SCOPE.md` SP-3 wants authored events interleaved by date with a settlement's simulated history, and §3 already ruled they live in the Vault rather than in a new store. But `cartalith-vault::block` holds one opaque free-text body per entity with no dated-entry schema, so *some* markup for "a dated entry" had to be chosen before a typed accessor could exist (the SP-3 scoping pass, `OUTSTANDING_WORK.md` §2.3).

**Owner ruling, 2026-09-23:** authored events go in the settlement's existing vault note as a fenced ` ```chronos ` code block, following the **Chronos Timeline** Obsidian plugin's syntax **exactly** — `- [Date~Date] #Color {Group Name} Event Name | Description`, with `@` periods, `*` points and `=` markers, dates `YYYY[-MM-DD[Thh:mm:ss]]`, negative years valid. **The reason is interoperability, and it is deliberate:** the same note opened in real Obsidian with that plugin installed draws a working interactive timeline with no Cartalith involvement. A private variant of the syntax would forfeit that for nothing, so none is accepted or invented.

**Two consequences, both built into the reader (`cartalith_vault::chronos`):**

- **Where in the note: anywhere, not inside the machine block.** §3's original wording ("inside the machine block") is superseded: the `CARTALITH:BEGIN/END` block is Cartalith-owned and replaced wholesale on every block write (`block::upsert`), so an author's event list inside it would be overwritten by the next export. The block is user content and lives outside it, like any other prose. `STORY_PLANNING_SCOPE.md` §3 corrected to match.
- **Year precision only.** This port's clock is the Timeline's signed `i64` year and `STORY_PLANNING_SCOPE.md` §5 forbids a finer parallel clock, so `[1879-03-14]` is read as 1879; month/day/time are validated loosely and dropped. The note keeps them, so Obsidian still sees them. *Superseded 2026-09-23 by Ruling AO's addendum:* month and day are now kept (`chronos::Event`'s `start_md`/`end_md: Option<MonthDay>`, a fixed 365-day calendar, `MONTH_DAYS`); only time of day is still dropped.

**Read-only, and nothing fails.** Cartalith reads the block and never writes one; the author edits the note in Obsidian or in the Vault window's existing editor. A line that is not valid Chronos is reported (count plus the line text) and skipped, never fatal — one typo must not blank a settlement's history. `> ORDERBY`/`> DEFAULTVIEW` flags and `#` comments are view directives, not events, and are passed over silently.

**Addendum, 2026-09-23 — the write path (owner: *"even when using input fields it should add the syntax accordingly"*).** The "Read-only" paragraph above is superseded for *adding* events; existing lines are still edited in the note itself. The Settlement Editor's Political history tab now has an **Add event** form (year, optional end year, name, optional description, colour and group) that composes the Chronos line and writes it into the note, so the author never types the syntax:

- `cartalith_vault::chronos::to_line` is `parse_line`'s inverse, refusing any value that would not read back identically (`every_optional_combination_round_trips_through_the_real_parser`, all 16 optional-part combinations, plus the owner's cheatsheet lines as literal text). `chronos::append_line` puts the line at the end of the note's last `chronos` block, or appends a new block at the end of the note — **never** into a block inside the machine block. Appended, not sorted: Chronos does not assume source order (`> ORDERBY`) and the reader sorts by year itself.
- `VaultSession::add_chronos_event` writes the free-text body under the same `expect_hash` / `Error::SourceChanged` guard as `write_file` — **not** `write_block` — and re-syncs any link that was in step with the note, so the author's own add does not show as Stale.
- `#[func] vault_add_chronos_event(rel, expect_hash, event)` returns `{ok, error, hash, conflict}`; `place_editor_window.gd::_build_add_event_form` / `_submit_event` draw the form and tell the author when the note changed elsewhere (nothing written; the list is re-read so the retry is against what they now see).
- Only the plain `-` event kind is authored from the UI (SP-3's need). The serializer writes all four kinds because the grammar is shared; the UI does not offer periods, points or markers.
- Evidence: the unit tests in `chronos::tests` and `tests::an_authored_event_is_written_as_chronos_and_a_concurrent_edit_refuses_it`; windowed probe `_pechronos_add_probe.gd`, which types into the real fields and presses the real button.

## 2026-09-23 — Ruling AN: build toward HDR/wide-gamut output — the three finishing stages become one pass with one quantisation

**The question** (`OUTSTANDING_WORK.md` §20, carried in §3.1 as blocked): is §20's high-precision display pipeline about fixing a measured precision defect, or about building toward HDR/wide-gamut output? `TERRAIN_APPEARANCE_SCOPE.md` milestones 5 and 6 had rejected it on the first reading, because no defect was measured: clipping *fell* from 0.78% to 0.68%.

**Owner ruling, 2026-09-23: build toward the HDR/wide-gamut future, as the staged version the row itself scoped.** That means removing the `u8` round trips *between* the three whole-raster correction stages (`apply_local_contrast`, `apply_color_grade`, `apply_color_space`) and quantising once at the end. HDR output itself is **not** part of this ruling: Godot's texture stays `RGB8`, PNG/BigTIFF stay 8-bit, and no export default moves. A 16-bit or float encoder is separate future work.

**What was built, and one deviation from the row's wording.** The row said to widen "the intermediate buffer" to `f32`. What shipped is `render::finish_rgb`/`finish_raster`: all three stages **fused per pixel in `f64`**, with one quantiser. Once local contrast's two blurs exist, each stage is a function of its own pixel, so a buffer buys nothing a register doesn't. It would also cost 12 B/px on top of `export_raster.rs`'s *measured* 23 B/px `PEAK_BYTES_PER_PIXEL` gate, and that measurement is what keeps a 32K export from aborting the process. Local contrast is now split into a measurement (`local_contrast_rows` → `LocalContrast::delta`) and an application (inside the fused pass). The single quantiser is the seam a future higher-precision encoder replaces; `render::finish_pixel_continuous` exposes the unquantised value.

**Kept deliberately:**
- Each stage still clamps to `0..=255`. That is range, not precision, and dropping it is the HDR step itself.
- The quantiser is the one the old last stage used: truncation, except where the colour space re-encoded the pixel, which rounds (`apply_color_space`'s own documented reason).
- The three `apply_*` functions remain as the fused pass with two stages switched off. They are byte-identical to the passes they replaced; the old-chain hashes were reproduced exactly on `43a2f76`.
- Exports stay in the working space (sRGB). `export_raster.rs`'s 2026-09-06 decision is untouched: `finish_raster` is called with `ColorSpace::Srgb` there, and `_exportraster_probe.gd` §15 still passes byte-identical.

**The four call sites:**
- Screen: `lib.rs::build_color_texture`.
- Layer and whole-raster PNG export: `export_raster.rs`, `export_raster_png` and `export_layers`.
- Banded E1/E2 export: `render::bake_export_band`. It now corrects only the band's own rows and no longer spends work on apron rows it discards.
- LOD tiles: `render::render_biome_tile_rgba`. Its inline per-pixel local contrast became the `delta` closure of the same fused pass.

Two stay partially chained:
- `export_snapshot_png` runs only the grade, so there was nothing to fuse; that is unchanged.
- With an asset pack loaded, the screen quantises once before the icon composite (which draws in bytes) and applies the colour space after it.

**The re-baseline, measured:**
- **At the shipped default there is none.** The grade is at rest and the space is sRGB, so only one stage runs and there is no intermediate quantisation to remove. `tests/color_space.rs`'s `FINISHED_RENDER_FNV1A` = `0x6154_1058_49e7_10d6` did **not** move. That is the control.
- **Where two or three stages run, pixels move up by one to three levels and never down.** Each difference is a fraction the old intermediate truncation threw away.
- **Synthetic fixture** (128×79), fused vs the old chain:

  | Case | Pixels differing | Worst move |
  |---|---|---|
  | Default + Display P3 | 5 012 / 10 112 | 1 |
  | Antique sRGB | 5 139 | 2 |
  | Antique P3 | 9 318 | 2 |
  | Strong grade | 5 276 | 2 |

- **Mean |error| against the continuous value**, fused vs old: 0.275 vs 0.478, 0.478 vs 0.828, 0.254 vs 0.838 and 0.454 vs 0.832. So the new output is **42–70% closer to the true colour**, not merely different.
- **New pin:** `ANTIQUE_P3_FNV1A` = `0xf96d_1e67_6c25_daae`, previously `0x6c83_b198_b39e_4d68`.
- **One more digest re-derived:** `tests/layer_stack.rs`'s Antique screen digest, `0xae24_83aa_9cb4_63bf` → `0x4427_8798_5bad_05ae`. It moved for the same reason: it is the only look there with a grade that is not at rest. The default, Vibrant and `js_reference` screen digests and all four bake digests are unchanged.
- **Real 512² world, seed 12345:**

  | Case | Pixels moved | Deltas |
  |---|---|---|
  | Default sRGB | 0% | — |
  | Default P3 | 68.8% | 0..1 |
  | Antique sRGB | 70.9% | 0..2 |
  | Antique P3 | 97.3% | 0..3 (3 channels at 3) |

- **Live shell (`_finishpass_probe.gd`, windowed, HEAD build vs this build):**

  | Output | Pixels moved | Deltas |
  |---|---|---|
  | Default screen | 0 | — |
  | Default 2K export | 0 | — |
  | Antique+P3 screen | 95.8% | 0..3 |
  | Antique 2K export | 69.3% | 0..2 |

  Side by side and at 60× difference gain, the pictures are indistinguishable and the difference image has no structure.

**No JS reference exists for this**: the reference renders through 8-bit canvas `getImageData`. The bar was therefore "equivalent or better, measured", not byte identity.

## 2026-09-23 — Ruling AO: SP-2/SP-4's three open questions, ruled

`STORY_PLANNING_SCOPE.md` §6 named three unresolved questions gating SP-2 and SP-4. The owner ruled all three directly, in response to being asked exactly what was still needed:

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
- **Outcome is free text**, not an enum: a closed outcome vocabulary is the first step of the resolution model `STORY_PLANNING_SCOPE.md` §5 rules out.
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

Asked through the session's question tool; the owner picked each answer. The questions arose from work the same day, each with its evidence recorded in `OUTSTANDING_WORK.md`.

**Sea level becomes a live control.** The reference's Sea level slider moves the live world's sea level and re-derives the coastline, lakes, biomes and the civ layer's water-dependent inputs without regenerating (v2.10 12720, `bind('sea')`). This port applied it only on the next Generate (`set_sea_level` writes `params.sea_level`). **Make it live, as the reference does.** Ruling 17 lands with it: a sculpt draft is re-stamped through `SculptStamp::with_sea_level` as the slider moves. Owned by `OUTSTANDING_WORK.md` §2.5, "Sea level is not a live control".

**Sea trade gets caravans: one per sea lane.** Settles the question Ruling AP left open. Each seaborne trade route between two ports is a lane with its own caravan row, derived from the same live trade match and never saved — the same derived view as the land caravans (`da51a57`). Owned by the IN-13 piece 4 row, §2.3.

**Every tooltip that names developer code is rewritten, not only default panels.** The four visible labels were already fixed (`3a12d64`); the tooltip sweep (~795 at the 2026-09-23 count) covers all of them, with the code names kept as `##` comments beside the string. Owned by §2.10's "Developer code names are shown to users" row.

**SP-3 gets the combined strip.** The owner's 2026-08-25 fork asked for both tracks on one strip; it was built as four separate lists on one tab. Build one strip with ownership, population/tier, authored events and journeys passing interleaved by date, keeping the lists as the detail beneath it. Owned by a new §2.3 row.

## 2026-09-24 — Ruling AR: four items the civilisation alignment audit raised

Asked through the session's question tool after the 2026-09-24 code-versus-documentation audit; the owner picked each answer.

**A reopened project must support every civilisation readout, by saving the missing rasters.** Today `project_open` restores the civ layer but `load_save` marks the world `WorldSource::Loaded`, and journey planning, trade flows, military, town layouts and the faction economy all refuse a Loaded world — while telling the user the save "carries no civilisation layer", which is false for a project. **Extend the project format to store the flow/river/channel rasters those readouts need**, so they work on open without recomputing. A format change: it needs a `SAVEFILE_COMPAT.md` entry, and older projects without the rasters must still open (and say what they cannot do).

**A saved journey keeps its full plan.** `entities/journeys.json` stores the whole plan — all plan fields, stage overrides, layovers, animal choices and trim — not only the 20-field party preset, so a reopened journey plans exactly as it did and SP-2 markers and SP-3 pass dates stop being planned from defaults.

**Per-faction currencies stand (Ruling R is kept).** Ruling AB's world-wide scarcity price index was built instead of R; R is not superseded. Build per-faction currencies with exchange rates on top of AB's scarcity pricing.

**Fix coastal detection's east-west wrap on non-wrapping maps.** `civ_is_coastal` wraps x even when the map is not a world, so an edge settlement can count as coastal because of water on the opposite edge. Wrap only on world maps; the affected goldens are a disclosed re-baseline under this ruling.

## 2026-09-24 — Ruling AS: four items the engine alignment audit and the sculpt cleanup raised

Asked through the session's question tool; the owner picked each answer.

**Port the reference's World Structure orogeny derivation.** With World Structure on, this port fixes `OrogenyParams { fold_k: 0.16, trench_k: 1.0, fault_block_k: 0.0 }`; the reference derives `foldIntensity = 0.6 + tectonicEnergy` and `trenchDepth = 0.7 + 0.8·oceanDepth` and carries `faultBlock 0.6` (v2.10 2265, 2536-2538), so horst-and-graben terrain never forms here. Port the derivation; World-Structure and archetype worlds change, a disclosed re-baseline under this ruling.

**Turn the ocean-grain lattice fix on in the shipped look.** `TerrainAppearance::sea_grain_warp` stays 0.0 on the reference-parity path (`js_reference()` must pin it explicitly first, since it inherits the field through `..default()`) and becomes non-zero in `default()`. Only the Rust render hashes move, disclosed. The framing of the fix as a "divergence" is scrubbed per §7p.

**The phone keeps 4K and 8K in New World, with a memory warning.** Ruling AH's 2048 ceiling stands as the recommendation; the phone offers the higher presets but warns about memory before generating rather than hiding them.

**A sculpt commit clears painted override cells it covers.** Today painted biome/terrain cells survive a sculpt commit (and are dropped on regenerate and load). A sculpt changes the ground, so the paint under a committed stamp is cleared.

## 2026-09-24 — Ruling AT: Go to year, the viewshed refine, and splat under a sculpt

Asked through the session's question tool; the owner picked each answer.

**Go to year: a recorded year's snapshot becomes the new territory base.**
Going to a recorded year makes its snapshot the paint base and clears the paint
layer and any pending stroke, so the next stroke, subtract or recompute edits
that year rather than erasing it. **Going to an unrecorded year leaves
territory, base and paint untouched.** That departs from the reference's
`terr.fill(0)` on a year with no snapshot, deliberately, so scrubbing the
timeline strip can no longer erase unsaved territory. The strip's comments and
its board-D readout ("territory holds at …") then become true and stay.

**Ruling 16's "recompute and refine" covers the current view only**, beside
Preferences ▸ Tiles & LOD's existing *Refine detail for the current view*.
**A refined viewshed result is saved with the project** in
`entities/landmarks.json`; a regenerate or sculpt that changes the terrain
marks it stale and falls back to the coarse result.

**A sculpt commit clears splat (ground-texture) paint under its stroke as well
as biome and terrain paint**, as shipped in `5639e3d`: a sculpt changes the
ground.

## 2026-09-24 — Ruling AU: tile shading, glaciation, currencies, legacy archives

Asked through the session's question tool; the owner picked each answer.

**Deep-zoom tiles keep the reference tile's shading** (`LOD_DETAIL_SCOPE.md`
owner question 1). The shipped app does not switch tiles to match this port's
screen; the gap at LOD entry stays as measured, and no change is made.

**New worlds turn the glacial erosion pass on** (`LOD_DETAIL_SCOPE.md` owner
question 3). It is an app-default divergence: `cartalith_godot::params::defaults()`
enables it, `WorldParams::defaults()` and every golden stay as they are. Cold
mountains gain carved troughs and ice by default; generation takes longer, and
the cost is to be measured and disclosed.

**Per-faction exchange rates are user-set** (Ruling R, kept by AR). Each faction
carries its own currency; the user types its rate in the faction roster and the
engine only converts. No rate is derived from the economy.

**Legacy flat `.zip` archives import their settlements, labels and icons**,
mapped onto today's settlements, annotations and icons, with a report of
anything that did not map.

## 2026-09-24 — Ruling AV: Peak viewshed, the Android vault picker, Military wording, deep-zoom info views

Asked through the session's question tool; the owner picked each answer.

**Peak landmarks score the land they overlook.** `pool_peak` gains a
visible-land term from the existing coarse viewshed, so `peak` joins the kinds
whose `needs_viewshed` is true. Landmarks carry no parity contract
(`DECISIONS.md` §7q); the standing bar applies.

**The Android vault folder is picked through a small Android plugin**: a `.aar`
that opens the system folder picker (`ACTION_OPEN_DOCUMENT_TREE`), takes a
persisted grant, and hands the tree URI to `vault_connect_saf`.

**CIVIL ▸ Military says the campaign items were declined, in one line**: war
campaigns over time were considered and declined; the conflict overlay shows
each side's manpower. No "needs a decision".

**Build LOD-D7: info and debug views get deep-zoom tiles** like the terrain
view (`LOD_DETAIL_SCOPE.md` owner question 6).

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

Asked through the session's question tool after `36312e2` moved conflict
anchors from the cell corner to the cell centre. The owner chose the
recommendation: **when a project saved before that fix is opened, shift each
stored conflict anchor (`ConflictAnchorDto::at`) by half a cell on both axes**,
so old conflicts draw exactly where they did, now centred on the pin. Keyed on
the save's format (an additive marker the new writer sets), tested from a real
pre-fix archive.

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

Asked through the session's question tool when CM-7 stopped at them; the owner
chose the recommendation for both.

**Deleting a way from the context card is undoable**: it records an undo step
like other edits, so Edit ▸ Undo restores the way.

**A picked river is "the branch to its mouth"**: the stretch clicked plus
everything downstream to where it meets the sea or a lake. That line is what
the card names and what *Trace downstream* and *Show catchment* act on.

## 2026-09-29 — Ruling BB: labels do not regenerate automatically after a sculpt

Asked through the session's question tool after `09858bd` added the CARTO ▸
Labels cue. The owner chose **"No, keep the cue"**: after a sculpt commit the
generated labels stay where they were until the user presses Generate labels,
and the Labels panel's "The terrain has changed since labels were last
generated" cue is the signal. `engine_bridge.gd`'s note that the re-run is "a UI
decision, not a binding decision" is now answered.

## 2026-09-29 — Ruling BC: the tool ring matches the mockup's style and shape, in the theme's colours

Owner, after seeing the tablet ring screenshots: *"The ring BTW doesn't look like
1-to-1 the mockup"*, then: *"It's the style and shape, that the ring follows the
color scheme of the set theme is correct."*

So `design/map-context-2026-09-25/` (`Main`, `Tablet`, `Phone`) is the reference
for the ring's **style and shape**, 1-to-1:
- the scrim behind an open ring and the disc behind the slots;
- slot size, with the label inside the slot;
- the hover wedge toward the hovered direction;
- the 46 px centre button, and the accent `‹ BACK` with its glow at a sub-ring's
  centre;
- the caption pill;
- the sub-ring layout;
- the phone thumb fan's equivalents.

Its **colours do not carry over**. The mockup's dark hex values are one theme's
rendering; the shipped ring takes the active theme's tokens (`DccTheme`), and
that is correct as built. Where the mockup's contrast refinement (its README,
"What the 2026-09-25 refinement changed") sets a contrast relationship, such as
disc opacity or disabled-label contrast, keep the relationship in the theme's
tokens.

## 2026-09-29 — Ruling BD: the river carve is fixed at its source, and the valley is shaded along the smooth line

Asked through the session's question tool after `_riverzoom_probe` measured the
causes (commit `19d3ba8`).

**RV-1: fix it, and re-baseline.** The carve (`enforce_channel_descent`) must
stop leaving junction pits that classify as lakes. Measured: 11-18% of traced
river cells are lake-class, and about half of those "lakes" are 1-3 cells. The
generated rivers and lakes change in every world. The golden values are
re-recorded, and each old → new is disclosed in the same commit.

**RV-3: re-cut the valley on the line.** Keep the carve for hydrology, but shade
the terrain from a smooth valley cut along the vector river. Today the stepped
carve shows as dark grooves, and about 30% of them have no river drawn on
them. How terrain looks near rivers changes; the render and tile golden
values are re-recorded and disclosed.

Both follow DECISIONS §7p: the port's improved behaviour wins over matching the
legacy HTML.

## 2026-09-27 — Ruling BE: one vault window, with a real Markdown editor

Owner, after the vault showcase screenshots: *"can we consolidate screenshot 2
and 3 into a single window and give the editor basic word editor functions,
bold, understriped, text size, header, like a functional markdown editor."*

**One window.** Screenshot 2 was browse and edit (`open_browse`). Screenshot 3
was the entity-scoped view (`open_for`). They become one layout:
- The tree and search on the left. Attached notes carry a link marker.
- On the right, an **Attached to** block listing each link: entity name, kind
  and faction, plus Show on map, Open place editor, Attach and Detach. A
  frontmatter `tid` that resolves to a real entity is shown as "by frontmatter,
  not attached", with an Attach action.
- Below it, the note pane. It is a read-only preview until **Edit** switches
  that same pane to the editor. There is no separate form underneath.
- Opening from an entity preselects that entity's notes.
- Screenshot 3's advanced actions move into a collapsed **More** section: map
  snapshot, Cartalith block, field fill, and write confirmations.

**The editor** is a functional Markdown editor:
- A toolbar with Bold, Italic, Underline, Strikethrough, a heading/size picker
  (Normal, H1, H2, H3), bullet and numbered lists, quote, code, and a
  note link (`[[…]]`).
- Ctrl+B, Ctrl+I and Ctrl+U shortcuts. A button wraps the selection, or inserts
  the markup at the cursor.
- A Write / Preview toggle.
- Themed; it fills the pane.
- Save keeps the existing hash guard, which refuses when the file changed on
  disk.
- On the phone, the toolbar is a scrollable row above the keyboard.

**Defaults taken, stated to the owner:**
- Markdown has no underline, so Underline writes `<u>…</u>`, which Obsidian
  renders.
- Markdown stores no arbitrary font size, so "text size" is the heading level.

Build it from the DCC vocabulary and the approved Vault Browser mockup
(`design/vault-browser-2026-09-21/`); screenshots go to the owner for approval.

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
   reads it. `EROSION_GEOLOGICAL_TIME_SCOPE.md`'s geological time is the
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

Answers to four questions in `GEOLOGY_FIRST_SCOPE.md`. Its other questions keep
their defaults.

- **Rock types: 11** (the scope's table).
- **Painting lithology: yes, in this build.** Hand-painting rock types (like
  biome painting) is part of BH, not a later GF-8. Erosion responds to the
  painted rock.
- **Coastal pass: on in the app at GF-4**, when cliff retreat starts
  reading rock, so hard headlands and soft bays follow the geology.
- **Time: add a simple clock.** Scope a geological-time parameter that scales
  how far each process runs. This reverses the "no clock" default. The
  2026-09-02 decline covered the erosion-time scope's larger design; the
  owner now wants a simple one.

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

Given before the owner stepped away, so work can continue without them:
- **Geology relief (GF-10 → GF-13):** if every measurement bar passes,
  **switch `geology_processes` (and the relief model) ON in the app**, and
  disclose the world change in the commit. If any bar fails, leave it off.
- **UI designs derived from the DCC vocabulary** (for example, the planner
  sheet covering the tab bar, the map-drag hint, phone failure states):
  **build them, commit, and leave screenshots for the owner to review
  later.**
- **Forced lakes** (the lake tool): **draw them.** A forced lake is real water
  on the map, and labels and rivers respect it.
- **The stale checkout** (`cartalith_wt_route`, in the user folder): if its
  uncommitted edits have already landed, delete it; otherwise report it.
  *Done the same day: its `way_render_geometry` / `render_brks` edit had
  already landed in `cartalith-godot/src/lib.rs`, so the checkout was
  removed.*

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
- `OUTSTANDING_WORK.md`, `STATUS.md` and `FUNCTIONAL_CONTRACT.md` had each
  carried a "v2.72"/"v2.73" count or provenance claim; all are corrected in the
  same pass as this ruling.

## 2026-09-28 — Ruling BR: show the original raster under a painted layer, on an opacity slider

Owner, verbatim: *"when painting layers like terrain/biome is to have the
original terrain/biome raster on an opacity slider so you can see where the
current ones sit."*

- While a paint tool is armed on a raster layer (terrain/height, biome, and
  any other paintable raster), the shell can show that layer's **original**
  (as generated, before any hand painting) raster together with the current
  one, with an **opacity slider** controlling the original.
- It is a viewing aid only. It never changes the data, the save or the
  export.
- Routed as a backlog row in `OUTSTANDING_WORK.md`.

## 2026-09-28 — Ruling BS: journey supply = foraging plus suggested resupply stops; the all-or-nothing block goes

The owner noted that the planner often marks journeys blocked by cargo and supply
constraints, and chose to combine two proposals: live foraging and resupply
stops. The owner's answers, verbatim: *"Stops should be suggested, Trade is
possible, the old rule should go."*

- **Foraging first.** Per leg, what the land provides (forage, grazing,
  hunting, water sources, from biome × season × wildlife) is subtracted from
  the party's need. Only the remaining gap is carried.
- **Suggested resupply stops.** Walking the route, where the carried gap would
  exceed carrying capacity, the planner **suggests** a stop at the last
  feasible point before it: settlements restock everything (trade is possible
  there), rivers, lakes and oases restock water, and good pasture restocks
  fodder. The user accepts or declines each one. An accepted stop becomes a
  stage with its own time and cost, on the map and in the log.
- **The old rule goes.** The reference's hard block on carry capacity is
  retired (DECISIONS §7p). A journey is blocked only when a single stretch
  between two possible resupply points cannot be carried even after
  foraging, and the message names that stretch.

## 2026-09-28 — Ruling BT: roads are routed on a finer grid on large worlds

Diagnosis (commit `63bedc8d`): on the owner's world (2048×1311, seed 246371),
20 of 236 ways stop 59-585 cells short of their own settlement. The routing
grid is capped at `RW = min(GW, 384)`, as in the reference. Corridor
consolidation claims shared cells busiest-edge-first, and the reference's
deliberately bounded endpoint snap (`_snapT2`) cannot reach back to the
settlement. This is inherited JS behaviour. It becomes visible only above the
384-cell cap, which the reference's canvas never exercised.

Two fixes were offered: extend each short way back along its own corridor, or
route on a finer grid at large world sizes. Owner, verbatim: *"The alternative
is what i prefer, document it"*.

- The routing grid scales with world size instead of stopping at 384. The
  cap is raised or tied to the world grid, so a 2048-wide world routes near
  full resolution. It is a deliberate improvement on the reference
  (DECISIONS §7p).
- Worlds at or below 384 cells route exactly as before, so no golden moves.
  That is a hard check.
- Generation may get slower (Ruling BP accepts a freeze during generation).
  Measure the cost at 2048 and 8192 and report it. If it is severe, bring
  back a bounded option rather than silently capping.
- Done means every way's endpoints reach its own settlements on the owner's
  world. `_roadsettle_probe` checks each way against its own A→B
  settlements, not the nearest endpoint.

## 2026-09-28 — Ruling BU: rivers become water in the map itself, not a line layer on top

Owner, verbatim: *"the rivers already on the map should be more profound
themselves, like the new lines we have created. But this time in the map
itself, no longer the current depressions."*

- **Direction, not a build order.** Rivers stop being a stroke drawn over a
  finished raster (RV-2/RV-5's current shape) and become membership in the
  map's own per-pixel colour field, merged seamlessly with RV-4's sea/lake
  shoreline field. RV-3's shaded valley groove — the "current depressions"
  named above — is retired for any cell the new river-water field covers.
- **Scoped in full** as `RIVERS_IN_MAP_SCOPE.md`, milestones RIM-1 through
  RIM-7, marked FIRST NEXT in `OUTSTANDING_WORK.md` §2.5. Nothing is built
  by this ruling; it authorizes the direction and the scope document that
  follows it, per this file's own convention of recording the reasoning
  rather than re-asking the owner later.
- **River generation is untouched.** This is a rendering-layer change only,
  in the same class as RV-2 through RV-5 before it — no generation golden
  moves.
- Supersedes the "zoom-sensitive rivers" research row's standalone framing
  (folded into RIM-5) and §13's "rivers stay a separate system from the
  terrain colour raster" framing in `TERRAIN_APPEARANCE_SCOPE.md`, both
  noted at their own documents.

## 2026-10-05 — Ruling BV: river density no longer eases the channel threshold on slope, on the integrated path

Owner, on being shown the coastal river combs and three options: *"Follow up with 1"* (option 1 of three; the other two, draw-side comb thinning and both together, are not built).

- On the integrated-drainage path only, channel initiation uses `thresh/density` with no slope factor whenever `river_density != 1`. The reference path and density 1 are unchanged; no golden moves.
- Reason and numbers: `DECISIONS.md` §7p's 2026-10-05 paragraph and `STATUS.md`.
- Combs are reduced, not eliminated; draw-side thinning (option 2) stays an open, owner-gated row in `OUTSTANDING_WORK.md`.

## 2026-10-10 — Ruling BW: four owner calls on labels, import, river combs and old saves

Owner, answering four questions put by the coordinating session:

1. **Region labels: offer both, not one default.** The owner asked that the user can choose between fixed (constant on-screen size) and scaling (grows with the map) for region labels. Shell default stays as shipped (fixed) unless the size-mode control already offers both, which is checked, not assumed.
2. **Legacy HTML import: migrate the label `sizeMode` on import** so an imported label behaves as its author intended (the reference's `fixed` means grows-with-terrain; the shell's Fixed means constant on screen). Native saves are unaffected.
3. **River combs: build option 2, draw-side thinning** (spacing about L/2 after Hovius 1996, with an order or discharge cap so a real lighter parallel river is not hidden; delta fans re-verified). No change to river density or thresholds (Ruling BV).
4. **Old saves: turn `integrate_drainage` on when loading a project saved before it existed**, accepting that those worlds' rivers visibly change on load and need a re-baseline of any affected check.

## 2026-10-10 — Ruling BX: hatching fix, preset styling and the editing-tools scope

Owner, answering the coordinating session's questions:

1. **Diamond-lattice / diagonal hatching in the base texture: authorised, candidate (a)** - relax sub-threshold 1-cell grooves after the light stream-power pass, scoped to that pass's output. A re-baseline of generation-path world hashes and cell-colour hashes is authorised (RV-1 pin precedent); parity tests against the JS reference are not to be moved.
2. **Style presets also restyle** icon glyph inks, journey-marker labels, and pin and faction colours. The coordinator's caution stands as a design constraint, not a refusal: faction colours identify ownership, so a restyle must keep factions distinguishable (a contrast guard), and pins keep their meaning.
3. **Android build:** made after the running agents land (colour confirm flow, ramp bar, continent-label fade, legacy import), not after the queue.
4. **Editing tools (the 2026-10-10 PhotoCraft/MapTiler row), scope:** (C) adjustment stacks are PER LAYER (terrain, water, labels/overlays), not one whole-map stack; (D) the brush engine applies to biome/colour paint, height sculpt, and river/road drawing; (E) colour management covers exported PNGs with an embedded profile, a print (CMYK) gamut warning in the picker, wide-gamut/HDR display, and importing images with profiles; (F) a Look control with hue, saturation and brightness sliders plus dark/light/pastel variants of each preset.

## 2026-10-10 — Ruling BY: geology construction alone, and one shared look-undo history

Owner, answering the coordinating session's questions after GF-10 measured NO-GO (0 of 5 seeds on the pre-registered rule; `GEOLOGY_FIRST_SCOPE.md` §5.10):

1. **Ship rock-aware height construction alone (GF-11); do not build the uplift-driven erosion stage (GF-12).** The prototype showed construction makes real scarps and keeps B8 on 4 of 5 seeds, and that the uplift stage is what erases them and adds lakes and cost (B9 2.65x). GF-11 therefore needs its own bars, written before the measurement; GF-12 stays unbuilt. Landslip landforms (Ruling BG) may build on GF-11.
2. **One shared undo/redo history for look edits** (ramp stops, biome colours, style presets and later adjustment stacks), one entry per gesture, separate from the heightmap undo unless unifying them is trivial. The ramp bar and the colour dialog already produce one `final` callback per gesture.

3. **(2026-10-10, after GF-11's first measurement) Existing lakes are exempt from B14.** `GEOLOGY_FIRST_SCOPE.md` §4.14 (a depression on the structural surface keeps its depth) and B14 (every cell newly below sea is ocean) contradicted each other; the owner ruled that an existing lake bed may go below sea level as a lake, and B14 judges only land that was not already a depression. The GF-11 retry must register its amended rule BEFORE measuring and disclose that it was written after the first result.

4. **(2026-10-10, after the GF-11 retry) The exemption extends to G3.** Lake cells in existing depressions of the structural surface are counted and reported but not judged by G3 (lake share on river paths and the 1-3-cell lake count), consistent with item 3. The rule is amended again BEFORE the next measurement and the amendment is disclosed as made after seeing results. Seed 24601's 6.75 % lake share was above-sea pools in kept depressions, not below-sea lake beds.

## 2026-10-10 — Ruling BZ: editing-tools order, hatching candidate (b), generate freeze, v2.71 file

Owner, answering the coordinating session's questions:

1. **Editing tools build order: D, C, E, F** (brush engine, per-layer adjustment stacks, colour management, Look control with variants).
2. **Base-texture hatching: try candidate (b)**, shading from a lightly low-passed height (as RV-3's `valley_shade_field` does). One `cell_color` hash re-baseline is authorised (RV-1 pin precedent); `golden_parity_*` tests against the JS reference are not to be moved. Candidate (a) failed and was reverted (STATUS.md, 2026-10-10).
3. **Generate freeze: move water bodies and valley shading to a worker thread** to cut the main-thread block (about 1.5 s at 2048, about 5.8 s at 4096), after a cache-key audit; the window stays responsive with a progress indicator.
4. **The v2.71 DCC line file is not available.** The re-freeze (`OUTSTANDING_WORK.md` section 2.8) stays blocked; the port keeps following the DCC line from `RC_ENGINE_CHANGES.md` and the specs as they stand.

5. **(2026-10-10, answered earlier the same day, recorded late) Three small calls.** (a) EF-9.1: **keep the 5-term importance fit** (pooled 2.74x gain, accepted by the pre-declared rule at a +0.003 margin) rather than ship slope alone (2.42x). (b) **Colour relief (`ramp_strength`) keeps its shipped default of 0**, with the hint under the ramp rows saying why ramp edits are invisible at 0; no look change. (c) **The 4 px screen floor on map handle radii stays** (visibility over exact hit-circle accuracy when zoomed far out).

## 2026-10-11 — Ruling CA: GF-11 cost bar, lake fix to be shown first, label culling, river comb factor

Owner, answering the coordinating session's questions:

1. **GF-11 cost: accept about 1.2x.** The G5 construction-cost bar is relaxed from 1.20x to 1.25x (measured 1.211 and 1.187). This unblocks the rest of the geology-first line (GF-2/3, GF-4 to 6, GF-8/9, GF-13) and the landslip landforms that take their inputs from it.
2. **Lake fix: show the difference between candidate 1 (basin-area floor) and candidate 2 (per-basin water balance) before choosing.** Nothing is built until the owner has seen the comparison. (`LAKE_FILL_RESEARCH.md` shortlist; the basin id and outlet data exist, `WaterBodies::basin` and `basin_outlet`.)
3. **Generated labels: keep exact culling** (no overlaps; fewer names at the shipped size; zooming in reveals more). Not relaxed, and no regenerate-on-resize.
4. **River combs: thin more strongly than the current factor** (S = 0.5 x length, cap 24 cells). The new strength is not fixed by the owner: the coordinating session proposes S = 1.0 x length with a cap of 32 cells, to be shown on a few seeds before it ships. Ruling BV still applies: no river density or threshold change.

## 2026-10-11 — Ruling CB: the editing-tools owner questions, rivers in exports, label weight, FH-R2

Owner, answering the coordinating session's questions (the numbering is `EDITING_TOOLS_SCOPE.md` section 11 where it applies):

1. **PNG tagging (scope question 3): yes, tag every exported PNG as sRGB by default.** File bytes change, pixels do not; Display P3 stays an explicit export option; the heightmap PNG stays untagged (ET-E1).
2. **Style variants (scope question 5): dark, light and pastel are generated by rule** over each of the 17 presets, each of the 51 renders checked by the contrast guard, with hand-tuned overrides only where a guard fails (ET-F2).
3. **Exports match the screen for rivers:** exports carry the floodplain tint and the bank line as the on-screen look does (closes the rivers-in-map owner nod).
4. **Thin-glyph label weight: a heavier weight on Woodcut, Ink and Vintage**, as a per-preset label weight so the lettering stays readable.
5. **HDR (scope question 1): ship wide-gamut now and defer HDR display and HDR export until asked, AND investigate why Forward+ lost the device on the owner's RX 7800 XT** before any HDR decision (ET-E4 splits into the wide-gamut part, which proceeds, and a Forward+ investigation).
6. **CMYK print-gamut warning (scope question 2): the owner's own ICC profile plus a labelled generic fallback**, CIEDE2000 with the threshold measured from the profile's noise (ET-E3).
7. **Roads (scope question 6): add freehand (unrouted) roads** as well as least-cost routing (ET-D4 gains a freehand mode, an explicit toggle; the routed mode stays the default).
8. **FH-R2 (religion expansion S1 to S7 plus the S3 ruling): scheduled after editing-tools milestone F.**
9. **Paint undo (scope question 4)** was built at its default, one undo step per stroke, and is not contradicted by any answer.

## 2026-10-11 — Ruling CC: lake fix is a basin-area floor that scales with world size

Owner, after seeing the measured comparison of candidate 1 (basin-area floor) and candidate 2 (per-basin water balance) in `LAKE_FILL_RESEARCH.md`:

1. **Build candidate 1, the basin-area floor, at a 4-cell floor** at the reference size (the harness worlds, 2048 x 1311 cells). Candidate 2 (water balance) is parked until single basin ids, a temperature-based evaporation term and river/lake consistency exist.
2. **The floor must scale properly with world size.** The owner did not answer whether Ruling BY binds a lake fix with either offered option; the answer given was that the floor has to scale to the world. Read as: a fixed cell count is wrong, so the floor is expressed so that it means the same on a small grid and a large one (the coordinating session's reading: 4 cells at 2048 x 1311, scaled by the grid's cell count relative to that, never below 1 cell; a labelled judgement, to be checked against the harness worlds). Ruling BY is read as limiting only the GF-11 bars, not a lake fix; lakes the owner or the paint tool forced (`apply_force_lake`) are never removed.

**Addendum (2026-10-11, to Ruling CA item 4).** Strength chosen after measurement: comb spacing S = 2.0 x stream length, capped at 32 cells (both labelled judgements; Hovius 1996 supports only the order of the ratio, about 0.5). Measured over 16 (factor, cap) pairs on four worlds: the cap never binds, nothing real is lost at any pair, and factors above 2 to 4 add only short stubs. On the 512 x 328 / 40 075 km world 52 strands are removed (28 before) and streaks with a parallel neighbour fall from 54 to 39, but the interior hatching there is untouched: it is out of the comb rule's reach and would need a new draw-side rule that changes `COMB_DISCHARGE_FRAC` (a river threshold, Ruling BV), so it needs an owner ruling.

## 2026-10-11 — Ruling CD: journey planner conformance (rivers, slope, way types)

Owner, after `PLANNER_AUDIT_2026-10-11.md`:

1. **River travel: build it.** Real river channels become navigable for River Transport, with direction from the flow (the routing surface) and speed scaled by discharge and order: faster downstream, slower upstream. Port-only change per DECISIONS 7p; the planner river-stage golden may be re-baselined for it, disclosed as made after seeing the result, and no other golden moves without its own ruling.
2. **Land speed: slope only.** Slope affects planned land speed on and off roads. River crossings and fords/bridges stay verdict text (not in planned time). Moves the planner land goldens: re-baseline disclosed the same way.
3. **Way types differ, from one shared table.** Road, Track, Ancient and sea lane each get their own cost discount in the Route tool's router and their own planner row, read from a single shared table so the router and the planner cannot drift.
4. **Small port-side fixes the audit found, no ruling needed beyond 7p:** the sea condition must be computed for the vessel a stage actually uses; a hidden generated way must not stay credited through its edges; the Route tool's way list must include `civ.road_edges` so the router and planner see the same network.

**Addendum (2026-10-11, to Ruling CD).** 5. **Track gets its own slower planner row, and the reference-verified planner goldens that move because of it are re-baselined** (owner, answering the coordinating session's question after batch 1: the candidate was `Dirt Track / None / Wild`, which moved the M5/M6/SP-2 plans from 41.318 to 43.203 days). The re-baseline is disclosed as made after seeing the result; every moved value is listed old and new in `STATUS.md`; no other golden moves without its own ruling.

## 2026-10-12 — Ruling CE: the New World seed preview is built, with an approximation disclaimer

Owner, after reading `NEW_WORLD_PREVIEW_PROPOSAL.md` and seeing its mockup: **"Let's put the new screen in with a disclaimer that the preview is an approximation."**

1. **Build milestones NWP-1 to NWP-4** of the proposal: the engine's own early stages at 320 px with the two cell-unit settings rescaled to the target resolution (recommendation (a)), a `preview_land_mask` binding, and the new two-column New World dialog with the grey-on-blue preview, the seed dice and lock, the four-thumbnail history and the plates control.
2. **A visible disclaimer is part of the screen**, on the preview itself, in plain words: it is an approximation of the plate layout and the land/ocean split, not the finished map (it will not show fine coastline, small islands, lakes or relief).
3. **The proposal's recommended defaults stand** for its open questions unless the owner says otherwise: Create uses the width-scaled plate count (so the preview shows the plates the world will have; 800 km stays at 14, today's default), "36 for world" means the 40,075 km width, log-linear scaling, the seed lock lasts for the session, four history thumbnails (session only), grey #8f9295 on blue #2b4d6b, and under an archetype the derived plate count is shown read-only.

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

**Addendum (2026-10-12, to Ruling CF item 6).** The measurement (`RIVER_GATE_MEASUREMENTS.md`, "Chain breaks") found a defect: `cartalith_hydrology::build_channels_core` steers each channel cell to an aspect-steered receiver that is not the D8 receiver the discharge flows to, so 3,759 order-3+ chains break across 37 worlds. **Owner ruled: option F1, the full fix** — a receiver guard in `build_channels_core` (when the steered receiver carries less discharge than the cell itself, use the D8 receiver), on the integrated-drainage path so the reference-path goldens stay put; one network for generation, drawing and planning. It moves app-world rivers and everything downstream: look at frames first for a staircase look, then re-baseline and disclose per DECISIONS §7p. The gate thresholds themselves stay as they are (Ruling BV); re-run the gate measurements after the fix before any gate decision (owner questions 9-11 take their defaults: keep the draw-side bridge and re-measure loose ends; count a river leaving the map border as reaching an outlet in the measurement only).

## 2026-10-12 — Ruling CG: GF-13 stays off, FH-R2 R2-0/R2-1 approved, planner slope gains Tobler asymmetry

Owner, answering the coordinating session's prompt after GF-13's assessment (`GEOLOGY_FIRST_SCOPE.md` §7 "GF-13 under Ruling BY", commit `0e2ea5ff`) and the planner slope fix (`c0f41f98`):

1. **GF-13: keep `relief_model` off.** The revised B4 holds on 3 of 5 seeds (12345 fails on share, 314159 on ratio); per GF-13's rule and Ruling BO a failed bar means leave it off. App worlds are unchanged.
2. **Investigate the deep-zoom staircase** (one-cell staircase on lowered edges in constructed worlds; arm A has none) and fix it behind `relief_model`, then re-measure, before any further switch-on decision.
3. **FH-R2: approve Q0 and Q2** of `FH_R2_PLAN.md` — import the research doc into the repo, and keep the new religion/government archetypes out of the default pick so S1 moves nothing. Start R2-0 and R2-1.
4. **Planner slope: add Tobler asymmetry** (downhill faster than uphill, so A→B and B→A plan differently). Slope does NOT additionally stack on the Hills / Mountain Trails terrain rows (the owner chose the asymmetry option only). The port-only planner goldens that move are re-baselined and disclosed per DECISIONS §7p; reference-verified goldens (slope off) must not move.
   **Addendum, owner clarified 2026-10-12:** keep the existing slope on Hills / Mountain Trails; asymmetry only. (The sentence above reads as if slope stops stacking on those rows; the first build, `833665d5`, did that and was corrected the same day.)

**Addendum 2 (2026-10-12, to Ruling CG item 2).** The follow-up (`5587de37`, `GEOLOGY_FIRST_SCOPE.md` §7 "Follow-up: what the remaining artefacts are") found the remaining deep-zoom stair is the lithology colour sampled at the nearest cell (`RenderCtx::litho_at_f`), shared with app worlds. **Owner: build the lithology blend as its own renderer row** (blend the lithology colour terms of each jittered corner's rock by the bilinear weights), as a divergence from the reference's nearest read under DECISIONS §7p: measure, look at frames, re-baseline and disclose any pinned export/snapshot/deep-zoom pixels that move, and confirm the fit-view map and `js_reference` goldens stay. Follow-up owner questions 5 (flat-resolution gradient), 6 (3-cell feather) and 7 (check the deep carve in GF-4..GF-9 measurements) take their defaults: no, no, yes.

## 2026-10-12 — Ruling CH: GF-4 bars and glacial wiring

Owner, answering the coordinating session after `GEOLOGY_FIRST_SCOPE.md` §7 "GF-4 measured" (commit `5627735d`):

1. **B7 is revised to leave out the tidal-marsh noise** (owner chose to revise rather than keep the bar). It is disclosed as a change made after seeing the result: B7 measured 1.27-1.49x with the marsh and 1.62-2.17x without it, and passes on only 2 of 4 measurable seeds even then. The revision must be written into the scope with that disclosure and must not be presented as a pre-registered bar. The coastal flip in the app (Ruling BJ) is not approved by this; B8 (small-lake rise on 2 of 5 seeds) still stands as a failing bar and the small lakes are to be investigated (the scope default) before any flip.
2. **Wire the glacial rock kernel** (`glacial_kernel_rock`) into every processes-on world, with the `replica_reproduces_generate_terrain` test in `gf0_geology_harness.rs` changed in the same commit and a disclosed re-baseline per DECISIONS §7p. App worlds do not change (processes remain off there).

**Addendum (2026-10-13, to Ruling CH).** The small-lake rise (B8) was found (`456ca989`, `GEOLOGY_FIRST_SCOPE.md` §7 "GF-4 under Ruling CH") to be the tidal marsh: its noise is centred on zero, so it lowers about half the flat cells in its band and digs 1-3-cell hollows that count as lakes. **Owner: make the marsh accretion-only (`max(0, bump)`) in BOTH the reference coastal kernel and the rock kernel**, fixing it at the cause; the app-path reference marsh golden is re-recorded with disclosure (DECISIONS §7p, a deliberate change away from legacy, Ruling AP/BN stance) and frames are looked at. **And investigate the second small-lake cause** on processes-on seed 24601 (169 small lakes with the marsh off against a control of 49) before any switch-on of the processes. The coastal flip in the app (Ruling BJ) remains unapproved until B7/B8 are re-measured.

**Addendum 2 (2026-10-13, to Ruling CH).** The second small-lake cause (`49c55056`, `GEOLOGY_FIRST_SCOPE.md` §7 "GF-4: accretion-only marsh and the second lake cause") is the coastal pass's estuary cut, which lowers every high-discharge cell up to `estuary_depth` (about 552 m above sea at the default 0.08) and leaves closed hollows. **Owner: cap the cut so a cell is never lowered below its downstream neighbour, in both coastal kernels**, measured first, with the coastal goldens re-recorded with disclosure (DECISIONS §7p) and frames read. **B7 (revised) still failing on seeds 24601 and 71077345 is accepted; the coastal flip in the app stays off.**

## 2026-10-17 — Ruling CI: the photoreal target render and the zoom-gains-detail requirement

Owner, after `RENDER_TARGET_GAP_ASSESSMENT_2026-10-17.md` (commit `adb12bf5`) against the second target render (`design/vision-render-2026-10-17/target_map_render.webp`, VISION.md "Second target"):

1. **Zoom that gains detail at every zoom level is a hard feature** (standing; Ruling K / LOD_DETAIL_SCOPE.md). The assessment measured detail per pixel falling at every step past about x4 (median mean gradient 2.48 → 1.10 → 0.77 from x4 to x64; unique colours 42k → 25k → 4.6k). **Approved: re-key `add_zoom_detail`'s frequency to kilometres and change its octave decay** (LOD-D5's recorded open question), as a golden re-baseline done behind the app-side `params::defaults()` divergence so the JS-parity (`js_reference`) goldens stay put (DECISIONS §7p, `MISTAKES.md` "Change generated output"): measure zoom ladders before and after, disclose each re-baselined app pixel pin old → new, read frames at x4 / x16 / x64.
2. **Add the target as a new named look ("Satellite relief")**, with no frame or paper, a navy deep ramp and a turquoise shelf, and a **coast-distance shelf/halo term in the sea colour** (0 in `js_reference()`, on in the new look). **Natural Vibrant stays the default** until the new look passes its own zoom ladder.
3. **Investigate mountain relief first** (the highest ground reads as a snow blob with no ridges; the height field itself may be the limit — EF refinement / relief gain / ridge shading at x4–x64), then forest canopy, then the square mottle (`bio_jitter` on/off test). Assessment questions 5 (overlay defaults) and 6 (world shape) take their recommended defaults: leave the default; world shape is a World Structure archetype question, not rendering.

**Addendum (2026-10-18, to Ruling CI).** After the zoom-detail re-key (`1fc9208f`: mean gradient at x64 0.41 → 2.89, the km law on in the app look, `js_reference` unchanged) and `MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md` (`36930b48`):
1. **Real mountain ranges in the height field: not yet.** Parked as a row (the investigation's H1/H2/H3 measurement spike and the multi-sheet belt); the owner wants to look at the new zoom detail and the Satellite relief look first.
2. **Snow shedding by slope and slope rock go into the new "Satellite relief" look ONLY** (the investigation's R1/R2), alongside the navy deep ramp, turquoise shelf and the coast-distance shelf/halo term of Ruling CI item 2. Natural Vibrant and the reference rule stay as they are.

## 2026-10-18 — Ruling CJ: FH-R2 Q1 and Q4 approved

Owner, answering the coordinating session after R2-0/R2-1's vocabulary half landed (`f69b9515`): **approve `FH_R2_PLAN.md` Q1 and Q4 at the plan's defaults.** Q1: the religion axes are approved and the existing eight are classified as the plan proposes, with `flame_creed` a dualist, exclusive-leaning religion (distinct from `one_god`). Q4: S2's three terms (retention split, axis-derived competition, trade-diaspora influx) and M2's bars as written in the plan's §6 are approved, including **replacing `belief_has_no_syncretic_equilibrium`**. Build R2-1's `ReligionProfile` table and R2-2 in that order, measurement-first (M0 baseline hashes already recorded; M2 bars gate it). **Q9 (governments) stays out of FH-R2** and needs its own row and ruling; if governments are ever built, exclude the new forms from `civ_default_government` first. The default pick still cycles only the original eight religions (Q2).

## 2026-10-18 — Ruling CK: the story menus proposal approved at its defaults

Owner, after seeing the mock (`design/story-menus-2026-10-17/mockup.html`) and `STORY_MENUS_PROPOSAL.md`: **approve Q1–Q7 at their recommended defaults.** Q1: add an eighth top-level menu, `Story`, against `DCC_SHELL_SPEC.md` §2's seven (with the rail section and the card verbs). Q2: on tablet, merge Data's rows into the existing tablet `World` menu below its pipeline rows. Q3: the renamed Data menu is called `World`. Q4: move export to `File ▸ Export ▸` (imports stay; a signpost row remains in World). Q5: Session mode is a toggle in `Window` that also seeds a layout. Q6: STORY is a node-list section of the rail, not a fourth domain (Ruling L item 4 forbids a standalone notes category). Q7: `Add event` stays limited to the four conflict kinds until a free-event store exists. Milestones SM-1 to SM-7 are scheduled in that order; probes that pin menu contents, rail nodes or card labels are updated in the same batches; `ROADMAP.md` Phase 6 is the home.

*Reopened in part on 2026-11-01 by Ruling DY (PQ6): the World menu is renamed Records, which reopens Q3, and a touch tablet narrower than 1 180 dp shows separate World and Records menus, which reopens Q2.*

## 2026-10-18 — Ruling CL: EF-9 ships ON by default

Owner, after the EF-9.4 continuous effective-level rebuild (`273bc220`; `ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md` §8.5): **ship EF-9 (`LodBudget::ef9_refine`) ON by default in the app.** Measured on vs off: I4 seam 18/18 vs 17/18, pops 0 vs 13, D3 8/12 vs 8/12 (the failing runs are today's display path in both states), payoff 33/34 views, about +0.9 ms per frame and +2.4 ms per camera step (medians). Done as a tier default with the toggle still available (`viewport_host.gd::set_ef9_refine`); it is a deliberate app-side change (DECISIONS §7p): the viewport moves, so pinned LOD/viewport pins are re-baselined with disclosure, and `js_reference` and every grid digest stay byte-identical. The cheapest tier may keep it off if its frame-time budget needs it.

## 2026-10-18 — Ruling CM: terrain-streak spike outcome

Owner, after `TERRAIN_STREAK_SPIKE_2026-10-18.md` (`df64f48c`): the radial streaks on 71077345's dome come from the volcano edifice model (`EDIFICE_GULLY_SPACING_CELLS`, the §7l-ii ruling), not from the river carve or the flow routing; the earlier "diagonal fine structure" figures were a measurement artefact. **Owner: (1) re-scope the dome streaks as an edifice and zoom-law row** (gully spacing keyed to kilometres, sub-cell gullies at zoom, fix the pits the gullies leave; measure first, no change yet); **(2) retire the sub-cell carve (b) and the Rho8 routing (c) variants** (scrub the superseded approach, do not dual-path — DECISIONS §7p / the engine-improvement standing rule); **(3) ALSO ship variant (a), the smooth (B-spline) rain up-sample**, switched on in the app-side `params::defaults()` (0/off in `js_reference()`), as a deliberate app-side change with a disclosed re-baseline: it removes the square crease lattice from the rain field and moves every app world's rain-derived values. **(4)** Locate 314159's remaining streaks with the river layer hidden before any further generation change (the straight vertical river strokes are the comb already in the backlog).

## 2026-10-18 — Ruling CN: a non-destructive colour-paint tool in CARTO ▸ Colours

Owner, 2026-10-18, answering where painting belongs: *"The carto function has a colours tab. That's also where we need to have the terrain paint tools and colour selection to choose a colour for the terrain."* Read as a **presentation tool**, separate from WORLD paint (Biome, Terrain, Splat and Rock paint edit world data and stay in WORLD per `DCC_SHELL_SPEC.md` §4.5.2): **build a non-destructive "Paint colour" tool in `CARTO ▸ Colours`** — a brush plus a colour picker (with the print-gamut check the colour picker already carries), strokes stored in map kilometres so they gain detail at every zoom level (the hard requirement of 2026-10-17), composited consistently in the screen, deep-zoom tiles and export, saved with the project as an additive optional slot, with its own undo, hideable and clearable, and never touching world data or generation. Blend modes (replace / tint / multiply), behaviour across a regenerate (by position, in km) and the storage format are the scope's design questions, with defaults. The owner chose the layer itself (recommended option), not only shortcuts to WORLD paint; shortcut rows from CARTO into the WORLD paint tools remain a separate, optional nicety.

## 2026-10-18 — Ruling CO: volcano pit fill (c-late) ships; edifice follow-ups take their defaults

Owner, after `EDIFICE_AND_STREAKS_2026-10-18.md` (`a0d0d1af`): the volcano pits come from the edifice gully term (4 cells: about 1.56 km at 800 km, about 5 km at 3000 km; at Earth width every volcano is clamped to a 2-cell radius). **Owner: ship variant (c-late), the pit fill on the FINAL field** (1-3-cell lakes on volcanoes from a median of 41 to 10, outlet agreement 99.93 %, frames indistinguishable from today at every zoom): off in `js_reference`/parity, ON in the app-side `params::defaults()`, as a deliberate app-side change with a disclosed re-baseline (DECISIONS §7p). The doc's other questions **take their defaults**: retire variant (a) as built in favour of a design row for type-dependent gully spacing and a gully depth capped by the cone; give tile-time furrows (b) a believability pass, then wire them into the deep-zoom tiles (zoom requirement); fold the 314159 streak row into the river-comb row (the streaks are the river comb: height north-south excess 1.48 falls to 0.21 with the carve off; no streak at any zoom with the river layer hidden); file the coarse-scale 2-cell radius floor as its own row.

## 2026-10-18 — Ruling CP: GF-9 waits for a switch-on of the geology processes (route A, later)

Owner, after `GEOLOGY_FIRST_SCOPE.md` §7 "GF-9 opened at its symbols" (`21dfc52e`): GF-9 is the last geology step and assumes the app ships the geology processes ON, which Ruling CG keeps off (GF-13's revised B4 holds on 2 of 5 seeds; the coastal B7 fails on 2 seeds). **Owner: wait, then switch on and take route A.** GF-9 stays parked; nothing is built now and the processes stay OFF in the app. A later switch-on is a deliberate, disclosed re-baseline of every app world (DECISIONS §7p) decided by the owner, after which route A deletes the old/new switches and removes `tect.dynamic_lithology`. Until then: G9-2 (build the civ projection early behind its own off switch) and G9-3 (remove `dynamic_lithology` before the switch-on) take their defaults (no). GF-6's leftover (RV-3 valley shade does not read the carve width `ω`) and GF-8's leftover (Rock draft layers not saved in `drafts/paint.json`) remain open rows.

## 2026-10-18 — Ruling CQ: asset pack refinement tools approved at the proposal's defaults

Owner, after `ASSET_PACK_TOOLS_PROPOSAL.md` (`c2e7eeb7`): **approve Q1–Q10 at the recommended defaults.** Q1: *Import pack* also fills the library as the reference's `importPackZip` does, and a separate *Open pack in library…* row is kept. Q2: draw settlement, POI, sea-mark and custom-family art on the map, behind a switch that is on in the app. Q3: move feature icons to a sprite pass that stays sharp at deep zoom, after AP-5's measurement, with export following the screen (an engine change: its pixel pins are re-baselined with disclosure, `js_reference` untouched). Q4: harmonise a pack to the Look by baking pixels. Q5: per-sprite pivot is baked as pan, no pack format change. Q6: no size-per-kilometre yet. Q7: refine tools write a new variant and never replace the original. Q8: keep the blank-licence → "CC0" export bytes but confirm before exporting with a blank licence. Q9: tags and licences stay in the project, not in `pack.json`. Q10: the loose-folder import adapter first. **Build AP-1 first**, then the first cut (pack report, seam checker, near-duplicate finder, batch fit/trim/pad, variant generation), all within Ruling F (pack format unchanged). The proposal's hard zoom requirement applies: sprites must keep quality at ×16 and ×64.

## 2026-10-18 — Ruling CR: line-art conversion method and AP-10

Owner, 2026-10-18, on the asset pack tools: *"be conscious about what might be needed to convert line art to proper assets. In the html version the lines weren't solid enough and often it became a blobby mess."* After `LINEART_METHODS_RESEARCH_2026-10-18.md` and `ASSET_PACK_TOOLS_PROPOSAL.md` §9 (`909d08bc`): **approve the research's ranked pipeline and new milestone AP-10 (line-art conversion as a refine tool), with the recommended defaults** — Q-L1 solid lines at ×1 (a 1 px minimum stroke width) with a per-variant line-weight control (0.5–1.5 px, default 1.0), Q-L2 Otsu after paper flattening (not Sauvola), Q-L3 rebuild the signed distance field on load rather than save it, Q-L4 keep 256² pack sprites, Q-L5 vector-trace SVG export later, Q-L6 an optional "even line weight" verb (off by default). The pipeline: clean the ink at import at full source resolution (local paper flattening, threshold, despeckle, pinhole fill, scans-only 1 px gap closing), store a signed distance field of the cleaned mask (at least 2 texels across the thinnest stroke), render it with a 1 px edge ramp and 1 px minimum stroke width, one ink colour from the Look palette baked into the variant (Ruling CQ Q4), export keeps the PNG pack format. It writes a NEW variant, never replacing the original (Ruling CQ Q7). Fixing the blit (`blit_sprite`: one bilinear sample while shrinking 5–9×) and the bake (`render_item`: CatmullRom on straight alpha) is a separate, cheaper change behind a switch. Potrace is GPL and must not be linked. All measurements so far are on synthetic samples: real scans are to be tested in AP-10.

## Ruling CS — painted icon edges, colour-paint default blend and layers, Fit all, 3D approved (owner, 2026-10-19)

Four answers to the questions raised by AP-5, CP-2/CP-3, AP-7 and `3D_VIEWPORT_SCOPE.md`:

1. **Painted feature icons stay faithful** when magnified (AP-5 Q-P1): no alpha sharpening, so soft art and drop shadows survive. Line-art icons already meet the ≤ 1 px bar.
2. **Colour-paint default blend is Colour** (the owner's answer was *"1, but use paint kayersy"* — read as: option 1, **Colour**, **and organise paint into layers**). Interpretation recorded here; the layers part is to be confirmed against the first build: named paint layers with order, visibility and per-layer clear, each holding marks, composited in order before the light. Lava defaults stay as shipped until the owner rules otherwise.
3. **AP-7 Fit all stays placement-only** (no new variant; Undo restores placements).
4. **The 3D vertex-mesh viewport (`3D_VIEWPORT_SCOPE.md`) is approved** and 3D-0 (the measurement gate) is scheduled. `DECISIONS.md` §4 ("2D only for v1") gets a superseding entry beside it.

## Ruling CT — 3D vertical exaggeration (owner, 2026-10-19)

After 3D-0 (`791ad1d1`, GO for 3D-1) the owner chose, from the true-scale vs 3.4× captures at ×16/×64: **the 3D view defaults to true scale, 1.0× vertical exaggeration** (*"The first truescale 1 @ 16x"*), not 2D's 3.4×, which draws needles. This is 3D_VIEWPORT_SCOPE.md Q4. The ruling does not yet cover a user slider; 3D-1 may add one only if it costs nothing.

## Ruling CU — mountain ranges un-parked; Satellite relief land tone pass (owner, 2026-10-19)

The owner, seeing Satellite relief near-identical to Natural Vibrant on land and unlike the target render, said *"unpark and continue"* to the assistant's plan: **(1)** un-park the mountain-range row (Ruling CI's addendum had parked it as *"Not yet"*; `MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md` H1, ridged / dissected orogen height field, `relief_model` under world structure, the volcano clip), and **(2)** build a land tone pass for the Satellite relief look only (tonal range, saturation, relief and edge contrast measured against `design/vision-render-2026-10-17/target_map_render.webp`; switch-guarded, other looks byte-identical). Both are judged at ×1/×4/×16/×64. Order: tone pass first (cheap, measurable), then the mountain height-field work under the investigation's §4 defaults, each re-opened at its symbols before building. One agent at a time (owner, 2026-10-19).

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

After FH-R2 R2-4 stopped at its switch (`49be2c5d`: the app draws no place of worship, so a new rite would only reshape an undrawn gap in the houses; `STATUS.md`'s R2-4 entry), the owner decided:

1. **Draw places of worship in town views, then switch the rite table on** (R2-4 / S3a). Draw every town's place of worship in its rite's building form in the City Viewer and anywhere towns are drawn, for every town including unaffiliated ones (a settlement with no faith takes the culture's default form). Then pass each settlement's faith into town layout, so the rite table applies: **temple** for `sun_cult`, `sky_pantheon`, `god_king`; **shrine** for `earth_mother`, `sea_lords`, `old_gods`; **mosque** for `revealed_law`; **church** for `one_god`. The other seven religions keep today's towns until S4 gives them forms of their own. The app today passes no faith to town layout and the shell never receives the town buildings (`Town::churches`); both are what this changes. Measured on the same bars as the R2-4 report: site count, centres and plots unchanged; every house that moves is explained by the new building. Any golden or pin that moves gets a RE-BASELINED comment and a `DECISIONS.md` §7p line; old saves reload as saved. **Not in this ruling:** S3b / R2-5 (plural sites, minority quarters, deity siting) and governments (G1, Q9).
2. **FH-R2's defaults are confirmed as built:** Q6, a custom religion is its base profile plus overrides, applying in its holders' lands only (R2-3, `STATUS.md`); Q7, every faction starts on `plural`, with the lose/win rates tolerant x0.5/x0.5, exclusive x2/x0.25 and persecuting x4/x0.1 (R2-6, `STATUS.md`).

## Ruling CZ — governments (G1) approved at every recommended default (owner, 2026-10-25)

After `GOVERNMENTS_SCOPE.md` (`a2567163`), the owner **approved all nine of its §9 questions at the recommended defaults**:

1. **Q1:** append the six core forms (`merchant_republic`, `city_league`, `sacral_monarchy`, `holy_order`, `feudal_realm`, `nomad_khanate`) after `city_state`, in the scope's §2 order.
2. **Q2:** accept the 12 authored, uncalibrated manpower rows of §3.1-§3.2; each row's doc comment says "authored ordering" and names its anchor or labels its judgement.
3. **Q3:** build the optional pair (`stratocracy`, `tributary_hegemony`) as G1-2, both at `CITIZEN_SHARE` 0.30, so §4.1 does not arise.
4. **Q4:** freeze both derivations (`CITIZEN_MODERNISATION`'s identity and `SOLDIER_UPKEEP_BY_BRACKET`'s geometric mean) to the first nine forms, the reference's, with the 0.30 floor pinned as a literal. New forms are priced by the calibration, not into it.
5. **Q5:** build the khanate's levy knob (`GOVERNMENT_LEVY_BONUS`, one row) as G1-5, its value set by §3.3's rule and pinned with its derivation.
6. **Q6:** keep every new form out of `civ_default_government` (`CIV_GOVERNMENTS_REFERENCE_LEN = 9`), as Ruling CJ already required. G1-6 is not proposed and not built.
7. **Q7:** no relabel of `theocracy`; the hierocracy reading goes in its doc comment only.
8. **Q8:** no coupling of government to the economy, relations, religion or the timeline in G1; the picker hints say what is not modelled.
9. **Q9:** group the picker by axis, with the stored vocabulary order unchanged.

**Build order:** G1-0 (measurement column on the 20 FH-R2 harness worlds, with a positive control), G1-1 (the guards first, then the six core forms), G1-2, G1-3 (hub UI, including the unknown-key display that must never read "None / Unclaimed"), G1-4 (save compatibility, no `format_version` bump), G1-5, each with the scope's numeric bars and committed separately. Zero movement of generated output is the bar throughout; a pin that moves without the scope saying it should is a failure, not a re-baseline.

## Ruling DA — terrain-following lava flows, step by step (owner, 2026-10-25)

The owner asked: *"Will the revised volcano system also go with lava flows? Like in Iceland and Hawaii and such, not only at waterline but also on land"*, and queued it: *"Que it after the current volcano work"* (`OUTSTANDING_WORK.md` row "Terrain-following lava flows"). With the Ruling CX items landed, the coordinating session briefed the build in the row's own order, each step measured at x1/x4/x16/x64 before the next:

1. **Render-only terrain-following flows** for each young or active vent (the volcano table's age and activity, the edifice's position): traced downhill on the world's own height field with lateral spread and branching, young-lava colour and a capped daytime glow while active, cooling to dark basalt, then weathering and vegetation by each flow's own eruption age; distinct from rivers; consistent in the screen, the deep-zoom tiles (kilometre-keyed) and the export; Satellite relief first, every other look byte-identical; the length law from the cited literature, judgements labelled; flow state reproducible from the seed and the volcano table (no new random draw, old saves reload as saved).
2. **Fissure flows and lava fields** on the same logic (Iceland), only if step 1 measures well and reads believably.
3. **A lava delta or bench** where a flow meets the sea only after measuring, since it moves the land mask: behind a switch, generation-side, on the water and settlement bars; otherwise stop and report the numbers and the decision needed.

Decisions taken inside that brief (labelled judgements, open to the owner): the flows are drawn for **active and dormant** edifices only (an extinct one's flows are older than 500 kyr, the age the look already greens or weathers away); the length law is a log-uniform draw per flow from bands bracketing cited flows (shield 8-50 km: Kilauea 2018 about 13 km, Mauna Loa 1984 25 km, 1859 51 km, USGS; basaltic stratocone 4-20 km; andesitic stratocone 1.5-8 km; scoria cone 1-8 km, the last three judgements), since the engine knows neither effusion rate (Walker 1973) nor volume (Malin 1980); the seven radial colour ribbons `volcano_look` drew inside each cone are **retired** in favour of the traced flows (DECISIONS §7p: scrubbed, not kept beside); a Satellite relief look saved before the term (no `lava_flows` key) reopens with the flows off, as it was saved.

**Outcome of step 1 (2026-10-25):** built (`STATUS.md`, Ruling DA step 1). Steps 2 and 3 are not built; the decision each needs is in the `OUTSTANDING_WORK.md` row. The brief's other item, the caldera lake cut by a straight edge on 71077345, is real (H2's soft ceiling flattening a tall cone's high side) and is **not fixed**: a cone-scaling trial failed the archipelago's settlement bar and did not remove the edge; the decision it needs is its own `OUTSTANDING_WORK.md` row.

## Ruling DB — fissure fields, a lava bench and the higher world ceiling (owner, 2026-10-25)

The owner answered the three decisions Ruling DA left open (`OUTSTANDING_WORK.md` rows "Terrain-following lava flows: steps 2 and 3" and "Volcano summits flattened at the soft ceiling"), to be built in the order 3, 1, 2, each measured:

1. **Fissure fields:** derive the rift direction at generation from the plate boundary and record it in the volcano table (an optional save key; old saves reload as saved), then render fissure fields and spatter lines in Satellite relief.
2. **Lava delta: yes**, a small bench at the sea may add land; measure it against the settlement-within-3-cells and outlet-within-5-cells bars and the lake and coast metrics on five worlds before keeping it; cap the bench to labelled-judgement sizes (Kilauea 2018, about 1.5 km² of new land, USGS); if the bars fail, keep it behind a switch and report.
3. **Summit ceiling edge on 71077345: "Higher world ceiling"** (every world re-baselined, disclosed). Built first; if raising the ceiling fails a bar, stop and report rather than tune. Sea-level behaviour to be checked (24601 sets its sea level from the height histogram; the earlier attempt moved coasts).

Decisions taken inside the build (labelled judgements, open to the owner): the higher top is relative to the sea, `1 + (1 - sea)` in field units, i.e. twice `peak_m` in metres on every world (a fixed 2.0 let the Hawaii-like seed 8 reach about 26 600 m); the World Structure sea level is solved on the field as the old top left it, so no coast moves through the solve; the heightmap exports keep their 0..1 encoding and clip summits above 1 (a known limit, not changed).

**Outcome of item 3 (2026-10-25):** built and on in the app (`STATUS.md`, Ruling DB item 3); every bar held.

**Outcome of item 1 (2026-10-25):** built (`STATUS.md`, Ruling DB item 1): the trend is recorded for every rift edifice (record-only, no generated value moves), and fissure fields are drawn in Satellite relief under the existing `lava_flows` look term. Judgements inside it (open to the owner): the fissure and sheet bands in `lava_flows`' module doc, an older second fissure beside the newest, and a shield's rift-zone vents taking the recorded trend.

**Outcome of item 2 (2026-10-25):** built and on in the app (`STATUS.md`, Ruling DB item 2): every bar held on the five census worlds, so no switch-off was needed. Judgements inside it (open to the owner): flows under 1 000 years build benches, water up to 50 m deep, 5 m above the sea, a smooth seaward lobe; benches are rare and small on the census worlds because most young flows meet deep water.

## Ruling DC — the optional LLM assistant: yes, with prose and commands, remote and local, phone and desktop, each behind its own setting (owner, 2026-10-25)

The owner answered the first three questions of `LLM_INTEGRATION_RESEARCH.md` §7 (the research follows his question *"what if we added LLM integration to Cartalith with an API; call a local model or whatever the user has; it has to work with an API key"*). Verbatim: **(a)** scope = prose **and** map commands, both; **(b)** providers = remote **and** local; **(c)** platforms = phone as well as desktop; and **"all three, but guarded by settings"**.

Read together: Q1 is yes (the feature is wanted); Q2 is both prose/Vault assist and natural-language commands; Q3 is both hosted and local providers. Each capability sits **behind its own setting**, and the **whole feature is off by default** (this is also the research's recommended Q6 default, but Q6 itself is not yet ruled). Generation stays model-free: the model never sits on the seed-deterministic generation path.

Consequences, as labelled judgements the owner may overrule:

1. **Command actions need a grouped-undo milestone first.** The research's own condition (§6 "Deferred", Risk 5, Q10): per-tool undo means a model-emitted batch is not one-step undoable today. Commands are therefore limited to view/layer/parameter actions (LLM-5) until a grouped undo exists; edit actions (sculpt/paint) remain a separate owner ruling (Q10 open). Every action is a proposal the user confirms, executed by the existing undoable setters.
2. **Phone is in scope, not deferred.** Android needs the `INTERNET` permission declared in the export preset (none exists today), a cleartext/LAN policy for local servers, and **Android Keystore** key storage (a plugin); LLM-8 is promoted from "later" to a v1 deliverable. Its unknowns (TLS roots, Keystore plugin, the open SAF vault milestone) stay the largest risks.
3. **Per-capability settings:** at least prose/Vault assist, commands, remote providers, local providers, each independently switchable, all off until the user turns them on; the consent screen names what is sent. With everything off, a full session opens zero sockets (the LLM-2 bar).
4. Both an OpenAI-compatible adapter (covers local and hosted) and the Anthropic adapter are in v1 (LLM-1, LLM-4).

**Still open:** Q4 (transport; default hybrid), Q5 (key storage with no OS store), Q6 (default state; the "off by default" above is the owner's wording but the consent-screen form is not ruled), Q7 (Vault writes marked as model-generated), Q8 (cost caps), Q9 (answered in substance by (c): Android is in v1; its sequencing relative to desktop is not ruled) and Q10 (edit actions). No scope document exists yet; the `OUTSTANDING_WORK.md` row records the next step.

## Ruling DD — the LLM assistant's remaining questions: hybrid transport, no plaintext key, consent screen, click-only Vault prose, no enforced cap, desktop-then-phone, edit actions behind grouped undo (owner, 2026-10-25)

The owner answered the questions Ruling DC left open (`LLM_INTEGRATION_RESEARCH.md` §7), as recorded by the main loop:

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
3. **Q8 deviates from the research's recommendation, by owner choice.** `LLM_INTEGRATION_RESEARCH.md` §5.3 and Q8 recommended a default per-session token cap. The owner ruled no enforced cap. The deviation is recorded here rather than reverted: no cap is enforced by default, but a visible running token counter, `max_tokens` on every request and no automatic retry beyond one remain, since they limit a single runaway request, not spend. A cap setting may exist as an opt-in, off by default. The risk (an unbounded bill on a hosted key) is the user's and the consent screen must say so.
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

The coordinating session briefed VA-6 of `VOLCANO_APPEARANCE_RESEARCH.md` (caldera with lake and resurgent dome, lava dome, maar, flood basalt, and the owner's supervolcano note) **measure-first**: measure on five worlds (71077345, 24601, 314159, the Hawaii-like seed 8 and 483920; 246371 was measured too) what each kind changes at generation, against Ruling CX's bars (ocean on river paths 0, 1-3-cell lakes within x0.9-1.2, outlets within 5 cells at least 99.5 %, settlements within 3 cells at least 0.85, the sea level unchanged by construction as under `tect.high_ceiling`), with placement derived from the existing volcano table under the owner's three notes filed under the VA-6 row (the co-occurrence table; the binding rule that placement follows tectonics, magma supply and geological history and never spreads kinds for variety; supervolcanoes possible but very rare, zero or one per world, usually none, an old quiet caldera with an ash apron). Then build **only** the kinds whose bars hold, behind switches off in `WorldParams::defaults` and on in `params::defaults` as disclosed re-baselines; report a failed kind with numbers rather than tune it; write the owner's questions where the net is a design question.

**Outcome (2026-10-25):** the **lava dome** is built and on in the app (`volc.kind_dome`); the caldera rule, the supervolcano and the flood basalt failed bars; the maar held its bars but did not read on the map and is built off at both boundaries. Numbers in `STATUS.md`'s VA-6 entry; the questions for the owner in the VA-6 row of `OUTSTANDING_WORK.md`.

## Ruling DH — the custom quick bar: every recommended default approved, with the Assistant chip's condition recorded (owner, 2026-10-25)

Owner, on `CUSTOM_QUICK_BAR_SCOPE.md`'s Q1-Q11, approved the scope's recommended defaults. Recorded as answered:

1. **Q1. One global pin list** (not one per domain). Per-domain visibility is CQ-8.
2. **Q2. Pins sit at the palette bar's right end**, not in the contextual options bar.
3. **Q3. The ring dock, plus sharing a diagonal's sub-ring; no replacement of a built-in slot.** This lifts `MAP_CONTEXT_SCOPE.md` fork F5 (Ruling AX, "ring customisation: later") for those two things only; replacing a diagonal stays declined (CQ-8).
4. **Q4. The bar ships empty**, with the `＋` chip.
5. **Q5. Caps: 24 bar pins, 4 dock pins (plus the Assistant chip), 9 children per shared sub-ring.** 9 is the geometric ceiling in `radial_ring.gd`; 24 and 4 are labelled judgements.
6. **Q6. The Assistant chip appears automatically when the assistant is enabled AND a provider is configured, with a user switch to hide it; this condition is recorded as a ruling (this one).** The condition, exactly: *shown iff the assistant is enabled, a provider is configured, and the user has not turned the chip off.* The five states and the gate reason strings are `CUSTOM_QUICK_BAR_SCOPE.md` section 5, built in CQ-7 behind LLM-3's panel. It changes only by a later ruling.
7. **Q7. Per-device storage only**; no sync between desktop and phone.
8. **Q8. Toggle commands (check and radio rows) are not in v1** (CQ-8).
9. **Q9. Phone: a chip row in the MAP sheet and a section in MORE.**
10. **Q10. Tools are not pinnable in v1.**
11. **Q11. The Customise window and the chip only**, unless Godot's `PopupMenu` can report a right-click; CQ-3 decides that with a windowed check (CQ-0's headless finding is in the scope, section 11).

Consequences: milestones CQ-0 to CQ-7 are unblocked in order (CQ-7 still gated on LLM-3); a pin is stored per device and never in a project, export or archive (CQ-1's leak bar); `MAP_CONTEXT_SCOPE.md` F5 and the "later" sentences listed in the scope's risk 9 are fixed when CQ-4 lands.

## Ruling DI — the assistant's parameter-driving questions P1-P5: every recommended default approved (owner, 2026-10-25)

Owner, on `LLM_ASSISTANT_SCOPE.md` s.5b's owner questions P1-P5, approved the recommended defaults. Recorded as answered:

1. **P1. Reject an out-of-range or fractional model number; no clamping.** The proposal validator stays stricter than `params::set`, which clamps and rounds for a human's slider. After validation passes, any `clamped` or `rejected` entry from `set_params` is a bug and rolls the group back.
2. **P2. The model may flip boolean switches**, tagged "advanced" where a ruling is involved. The six excluded keys stay out.
3. **P3. Parameters and summary statistics are their own context-source checkbox**, off until ticked.
4. **P4. Two-step catalogue only**: no one-step "send the whole catalogue", even for a large-context hosted model, so there is one behaviour to test.
5. **P5. Never send map images for now.** Deferred; it is a privacy and cost decision and would need a later ruling.

Consequences: LLM-6a is unblocked with these as fixed inputs; the validator (`cartalith-llm` `catalogue.rs`) rejects rather than coerces; the context-source checkbox in LLM-3's panel gains a parameters-and-statistics entry; no image path is built; the scope's P1-P5 are marked answered and the `OUTSTANDING_WORK.md` LLM row carries the answers.

## Ruling DJ — VA-6's five questions answered: calderas as a disclosed re-baseline, maars relaxed, the supervolcano exempted from the bars, the flood basalt render-only, domes unchanged (owner, 2026-10-25)

The owner's answers to Ruling DG's five questions (the VA-6 row of `OUTSTANDING_WORK.md`), relayed by the coordinating session:

1. **Q1 calderas: accept the age rule as a disclosed re-baseline** that moves settlements, outlets and lakes near old stratocones. On in `params::defaults`, off in `WorldParams::defaults` and `js_reference`; old saves reopen as saved (optional save key); `DECISIONS.md` §7p. Still re-measure every Ruling CX bar on six or more worlds and report the exact moves (settlements within 3 cells, outlets within 5 cells, small lakes), keep the sea level identical by construction, and **do not silently exceed sensible sizes: report the diameters**.
2. **Q2 maars: relax the site rule and allow a small maar lake to stand** under the lake-area floor (check the 4-cell floor); measure; on in the app if the bars hold, else report numbers.
3. **Q3 supervolcano: exempt this one rare feature from the bars and build it**: zero or one per world, usually none, an old quiet caldera with an ash apron, not an active vent, placed by the tectonic rule already prototyped; report its local effects on the few worlds that have one.
4. **Q4 flood basalt: a render-only texture** (trap terrain and steps, a dark basalt plateau) that does **not** move the height field; Satellite relief only.
5. **Q5 domes: keep the faithful cited sizes** (sub-pixel at fit view, visible from x4); no change.

Binding, restated: placement follows tectonics, magma supply and history, never even spreading. Zoom detail at x1/x4/x16/x64 judged on frames looked at. If a kind fails a bar beyond what is accepted here, report numbers rather than tune.

**Outcome (2026-10-25):** all four built and on in the app; the measured moves, the caldera diameters (four above the cited 24 km), the supervolcano's local effects, the maar exemption and the frames are in `STATUS.md`'s VA-6 entry.

## Ruling DK — pop-out windows scheduled with both a global setting and a per-window button; the small Cartalith LLM add-on not scheduled (owner, 2026-10-25)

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

The owner's instructions to the lane that followed RK-0 to RK-4, relayed by the coordinating session and recorded here because they are decisions:

1. **Intern the index's terms to cut the memory first** (the 1.5 GB peak at 10 000 notes was "desktop ok, phone matters"), as a small row before RK-9, measured at 2 000, 5 000 and 10 000 synthetic notes before and after. Bars: peak at 10 000 notes at most 1.1 GB or the number reported; build time not worse than +15 percent; recall results identical to the digit on the three seeds. **Met: 917 MB, 22 percent faster, identical** (`cartalith-native/docs/evidence/rag-2026-10-26/REPORT.md` section 5).
2. **Then RK-5 (the three tools), RK-6 (app-side pre-retrieval and the citation display) and RK-7 (injection and privacy hardening)**, under: K1 two separate boxes, `Vault notes` and `World data`, both off by default; K2 local endpoints only until a hosted endpoint is opted in, per endpoint; K7 never send a whole small Vault to a hosted model; K8 a sources list on every answer; K6 pre-retrieval on by default for local presets and user-toggleable, **because the owner's own evaluation found some local models never call tools**; K3 private and DM notes fully excluded, and the consent text states that world data has no private marker; and the `LLM_ASSISTANT_SCOPE.md` s.5b.9 item 9 departure (knowledge tools return free text) allowed **only behind these gates** (Ruling DN K5).
3. **The local model may be used to refine how tools and context are given** (LM Studio, the ROCm runtime 2.64.0 only, one large model resident at a time), with single-run observations recorded as such.

Decisions taken inside the build (labelled judgements, open to the owner): the tools ride the Commands conversation, and with the generation-parameter source unticked a knowledge box alone makes a questions-only conversation with no settings, query or view tool; the pack is the top 5 hits and at most 3 000 characters (an estimate of about 750 tokens, measured live at 187 to 654); the 12-lookup budget is the LLM-8 query budget, shared; **`read_source` and `related_sources` accept only an id the request already returned** (found live: a 14B model made one up); a list an excerpt cuts short says how many items are not shown; a citation has three states, verified, **named, not read** (a sent source names it and the index holds it) and unverified; a conflict between a note and the world is shown as two separately labelled sources and is not merged (the s.5.1 `conflict` field is not computed); `kinds` and `next_heading` are dropped from the tool table; the world input is re-collected on every call (0.28 s at the default grid) and the index rebuilt when its hash changes, and the Vault is refreshed per call, synchronously; the hosted opt-in is per origin and is withdrawn with that origin's consent. Outcome and numbers: `STATUS.md`.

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

Owner, on `MOBILE_SHELL_PROPOSAL.md` section 7, Q1 to Q4, verbatim: *"Yes to all four defaults"*. Recorded as answered:

1. **Q1. The phone's PLAN tab becomes STORY**, holding TIME · JOURNEYS · CONFLICTS · NOTES, the desktop Story menu's own bands. The journey planner is STORY ▸ Journeys, and CIVIL ▸ Journeys opens it rather than a second planner.
2. **Q2. MORE becomes MENU**: the eight desktop menus row for row, in the same order and under the same names, plus Quick and Status. The PC menu bar itself is unchanged (owner, 2026-10-31: *"Leave the pc menu as is"*). Ruling DH Q9's *"a section in MORE"* for pinned commands now reads *a section in MENU*.
3. **Q3. The domain tab reads GENERATE while WORLD is the domain**, and CIVIL or CARTO otherwise. The domain fan and the sheet title name it WORLD · GENERATE.
4. **Q4. New World's AUTO-POPULATE block is on by default, with all four switches on**: settlements (factions and territories), routes, names and labels, and landmarks and points of interest. Each runs the shell's existing pass after the terrain is generated; routes are greyed, with their reason, while settlements are off.

Q5 to Q9 stay open with their stated defaults. This answers questions; it schedules nothing. When the milestones that build these land (MS-2, MS-4, MS-6 and MS-8), the documents that name today's phone tabs `MAP · GENERATE · PLAN · MORE` are corrected in the same change: `ANDROID_UI_SPEC.md` section 0.3 and `DESIGN_HANDOFF.md`. `design/dcc-environment-2026-08-31/spec/06-phone.md` is an imported design spec and stays verbatim.

## Ruling DU: the mobile shell's remaining defaults, Q5 to Q9, all taken (owner, 2026-10-31)

Owner, on `MOBILE_SHELL_PROPOSAL.md` section 7, Q5 to Q9, verbatim: *"Yes to Q5 through Q9 too"*. With Ruling DT this answers every question the proposal asked. Recorded as answered:

1. **Q5. Two-finger tap undoes and three-finger tap redoes, on by default**, with a switch to turn them off in Touch & gestures (for a stylus that triggers them by accident).
2. **Q6. The phone app bar's `⋮` overflow goes.** Its three rows already live elsewhere: Save project and Close project in MENU ▸ File, Theme in MENU ▸ Preferences. The app bar is the world pill (which opens MENU ▸ File), Undo (hold for history) and Search.
3. **Q7. Below 1 180 dp the tablet keeps the shipped bar `☰ · File · World · Story`**, with ☰ holding the other menus as today. From 1 180 dp the tablet shows the eight menus whole. *(Amended on 2026-11-01 by Ruling DY, PQ6: below 1 180 dp the bar is `☰ · File · World · Records · Story`.)*
4. **Q8. A floating dock closes when the map is touched, unless it is pinned.** A docked one is not affected.
5. **Q9. The sheet's peek detent is 76 dp instead of 66**, so the header holds the armed tool's line.

This answers questions; it schedules nothing. Q9 and Q6 change shipped values (`DccShell.PHONE_DETENT_PEEK` 66, the `⋮` built by `_build_phone_app_bar`). When the milestone that builds them lands, `ANDROID_UI_SPEC.md`'s descriptions of the detents (section 0.2) and of the app bar are corrected in the same change. Dated records that quote 66 dp or the `⋮` (`STATUS.md` entries, `GUI_GAP_REGISTER.md`, closed `OUTSTANDING_WORK.md` rows) stay as written.

## Ruling DV: the mobile shell refactor starts with MS-1, and this pass is its documentation (owner, 2026-10-31)

Owner, on `MOBILE_SHELL_PROPOSAL.md` section 6, verbatim: *"Start the refactor with MS-1, mind this is documentation only."* Recorded:

1. **MS-1 is the refactor's first milestone**: size classes in dp, re-evaluated on every resize, and a UI scale. MS-2 to MS-10 stay unscheduled.
2. **This pass is documentation only.** Its output is the build specification `MOBILE_SHELL_MS1_SPEC.md`. No file under `cartalith-native/` changes; building MS-1 waits for a later instruction.
3. **A standing answer this file did not carry, cited so it can be found from here.** `design/dcc-environment-2026-08-31/BUILD_ANSWERS.md` section 2.3 (owner, 2026-08-31, imported verbatim in commit `660cbef`): *"Tablet threshold — shortest-width ≥ 900 dp gets the desktop-parity shell. Below 900 dp: the phone shell with touch density. Not Android's 600 dp, because the desktop shell has a hard floor: 48 rail + 400 dock = 448 dp of chrome before any map."* The proposal's section 3 moved this line to 600 dp of width without asking, and none of Q1 to Q9 covered it, so Rulings DT and DU do not change it and the 900 dp answer stands. `MOBILE_SHELL_MS1_SPEC.md` section 2.2 records that the shipped code applies it only below aspect 0.6; its MQ-1 asks where the line should end up.

This schedules MS-1's specification. It answers none of the specification's questions MQ-1 to MQ-5.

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

This does not answer `PC_SHELL_PROPOSAL.md`'s PQ1 to PQ9.

## Ruling DX: the menu questions: the phone follows the mockup, one label, no Alt+arrows in text, the card rows off the phone (owner, 2026-11-01)

Owner, after the menu parity check, verbatim: *"Also add the PC menu implementation to outstanding work. Q13 follow the new mock-up. Pq13 as you see fit. Pq10 on phone I suppose we can't have them?. Pq 11, just 1. Pq12, no."* Recorded:

1. **Q13 (`MOBILE_SHELL_PROPOSAL.md`): the phone's MENU follows the mockup.** It repeats the desktop menus row for row, as Ruling DT Q2 says, instead of opening the shipped phone screens for File, Assets, Preferences and Help. A phone-only row those screens carry gets a home in the mockup's menus, marked phone and tablet only, or a stated drop (`MISTAKES.md`, "Delete a surface").
2. **PQ10 (`PC_SHELL_PROPOSAL.md`): the two rows go in Edit, after Find on map…, on the desktop and the tablet: "Context card" (Shift+F10) and "Cartwheel at the pointer" (Q). They are not on the phone.** The owner's question, *"on phone I suppose we can't have them?"*, has the answer recorded here:
   - no accelerator fires on the phone, so its menu bar is a hidden model;
   - the phone has no cartwheel;
   - its card opens with a long-press.

   This is a stated exception to Q13's row for row.
3. **PQ11: one label.** The regenerate command is **"Generate world"** on every form factor. The tablet's "Run pipeline" row is renamed, which departs from the tablet canvas's text (DS-03). An owner decision is newer than a canvas. `command_index.gd` `EXTRAS` keeps "Run pipeline" as an alias, so search still finds it.
4. **PQ12: no.** Alt+← and Alt+→ do not move the selection while a text field has focus.
5. **PQ13, delegated** ("as you see fit"). Decided under that delegation:
   - **The phone's Window menu follows the mockup, as Q13 does:** the "Context panel" check and its submenu.
   - **On the phone they open what the phone has:** the check shows or hides the selection sheet; Inspect opens it; Note opens the vault at the selection's note; Ask opens the assistant. No separate "Right dock" row remains on the phone.
   - **Why:** it keeps the phone row for row with the desktop, and gives every row a meaning there. `PC_SHELL_PROPOSAL.md` §3.11's "the phone gets the model, not the panel" stands: the rows reach the phone's sheet, not a panel.
6. **The PC menu implementation is its own row in `OUTSTANDING_WORK.md`**, beside the mobile one.

This answers PQ10 to PQ13 and Q13. PQ1 to PQ9 and Q10 to Q12 stay open. *(Ruling DY answered them later the same day.)*


## Ruling DY: every remaining shell and editor question answered: a modular Context panel, the planner in its own window, World renamed Records, notes opening in Write (owner, 2026-11-01)

The owner, on request (*"Prompt me the questions"*), answered every open question in four documents:
`PC_SHELL_PROPOSAL.md` (PQ1–PQ9), `MOBILE_SHELL_PROPOSAL.md` (Q10–Q12), `MOBILE_SHELL_MS1_SPEC.md` (MQ-1–MQ-5) and
`VAULT_EDITOR_PROPOSAL.md` (VQ1–VQ7). The answers raised follow-ups, and those were asked too.

The questions were multiple choice. Below, a label in quotation marks is the option the owner picked, and *italics*
mark the owner's own text, verbatim and with its spelling. A judgement taken to make an answer buildable is labelled
as one; each is open to the owner.

**PC shell (`PC_SHELL_PROPOSAL.md` §7)**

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
2. **PQ2: "Approve it".** The strip in every domain is the design for `GUI_GAP_REGISTER.md` CV-24. The wait the owner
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
    - **Judgement:** the Context panel's Note tab is the same editor in a narrower frame (`PC_SHELL_PROPOSAL.md` §3.4),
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
- `PC_SHELL_PROPOSAL.md` gains §3.12 and milestone PC-11.
- `DCC_SHELL_SPEC.md` §4 carries a note: an owner decision is newer than a canvas.
- Draft `cartalith-native/drafts/pc-shell/11_tool_options_bar.gd` holds the change, and two probes change with it.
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
   - **The measurement behind it,** taken after fix F1 (`RIVER_GATE_MEASUREMENTS.md`):
     - a discharge OR would take navigable cells from 73 737 to 159 641 at 512×328;
     - only 271 cells of high-discharge river are still below order 3;
     - discharge alone would add 1 246 to 1 977 small fans per map shape, pooled over that shape's twelve seeds, and 105
       on the owner's world.
       - *Corrected the same day:* the question put to the owner said "about 1 200 to 2 000 small fans per world". The
         figures are per shape, pooled over twelve seeds, not per world.
       - The answer's direction holds: discharge alone would mostly add fans on small order-1–2 streams.
   - **Rows to close:** the rivers-in-map row and the River Transport row stop reading "awaiting the owner".
   - **Not measured:** `RIVER_GATE_MEASUREMENTS.md`'s "what would move" table misses a third reader of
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
  `STORY_MENUS_PROPOSAL.md`, `RIVER_GATE_MEASUREMENTS.md`, `POPOUT_WINDOWS_SCOPE.md`, `3D_VIEWPORT_SCOPE.md` and
  `COLOUR_PAINT_SCOPE.md`.

Nothing is built by this ruling.

## Ruling EB: the phone map's control row (DS-13) and Ruling EA's three small designs: the owner's answers (owner, 2026-11-01)

The owner put these questions after reviewing the DS-13 design (`MOBILE_SHELL_PROPOSAL.md` §2.5) and the small designs
for Ruling EA items 10, 14 and 15, live in the mockup's canvas, version 13. A label in quotation marks is the option the
owner picked. *Italics* mark the owner's own words.

**DS-13, the touch map's control row**
1. **One-finger panning (DS13-Q1 and Q2): not yet decided.** The owner asked first: *"Research how other mapping apps
   have their interface for map interactions."* The research is done: `MAP_INTERACTION_RESEARCH.md` (2026-11-01). It
   supports both defaults and names two findings they do not cover: Krita's stray-stroke guard, and when thumb zoom
   should be active with a placing or drawing tool. **Answered by Ruling EC items 1–4 (2026-11-01):** every default was
   kept, with both findings adopted.
2. **The zoom step (DS13-Q5): "Keep 1.35×".** The −|+ rocker keeps `viewport_host.gd::ZOOM_BUTTON_STEP` 1.35, the
   reference's step. The mockup's 1.6 goes.
   - *Corrected 2026-11-01:* the question said *"The mockup had drawn 1.6×"*. The mockup's touch rocker already
     stepped 1.35 (`MC_ZOOM_STEP`). The 1.6 was its desktop pointer column (`hZoomIn`, `hZoomOut`), which now uses
     the same constant. The answer stands.
3. **One-handed continuous zoom (DS13-Q3): "Add it".** This was against the default, "not in the first version".
   - **The gesture:** double-tap, keep the finger down, and slide to zoom continuously, Google Maps style.
   - **It needs the plain double-tap too.** The double-tap zoom in `MOBILE_SHELL_PROPOSAL.md`'s gesture table is
     designed but not built, so both are built together.
   - **The conflict to design around:** the two-finger tap is undo (Ruling DU Q5). The gesture must not collide with
     undo or with a drawing tool's strokes. That is settled with item 1's answer.
4. **The 3D camera (DS13-Q4): "Yes, same buttons".** From 3D-2, the same −|+ and recentre buttons drive the 3D camera:
   zoom moves the camera in and out, and recentre frames the world.

**Ruling EA's small designs**

5. **EA 14, the live 3D height slider: "Yes, remember it".** Against the default.
   - **What changes:** the last value set becomes the default for the next session, as if it were set in Preferences ▸
     3D viewport defaults. It writes that preference.
   - **What it never touches:** the world, its save, or `WorldState`.
6. **EA 14, the slider's range: "Up to 4×".** Against the default of 3×.
   - **The range:** 1× (true scale, Ruling CT's default) to 4×.
   - **The cost, accepted:** spires on steep ground above about 3.4×, which `3D_VIEWPORT_SCOPE.md` §8.3 measured.
     - *Corrected 2026-11-01:* §8.3 measured no threshold. On the raw tile heights it saw "spires everywhere" at 3.4×,
       the only value above 1× it tried, and coastal bluffs that spike even at 1.0×. The question called 3.4× *"the
       measured spire point"*, and the 3× default *"just under that"*. Both overstated it. The owner's answer
       accepted spires either way, so it stands.
   - **To revisit:** at 3D-3, when the terrain mesh lands, judged on frames.
7. **EA 15, colour paint's map-width notice: "Offer 'scale with the map'".** Against the default.
   - **What changes:** the notice gets a button that rescales every paint mark to the new map width, as one undo step.
   - **The rule is unchanged:** marks keep their real kilometres unless the user presses that button (Ruling EA item
     15, Q5).

**Consequences:** `MOBILE_SHELL_PROPOSAL.md` §2.5, `3D_VIEWPORT_SCOPE.md` and `COLOUR_PAINT_SCOPE.md` carry the answers,
and the mockup follows. Nothing is built by this ruling.

## Ruling EC: touch panning (DS13-Q1/Q2), and the HTML working copy's next versions: features, the toll fix, corners, slider preview (owner, 2026-11-01)

The owner asked to be prompted for the open questions. Two sets were put, each premise checked at its symbol first. A
label in quotation marks is the option the owner picked; every answer took the recommended option.

**Touch panning** (`MOBILE_SHELL_PROPOSAL.md` §2.5; the research is `MAP_INTERACTION_RESEARCH.md`). This answers
Ruling EB item 1. It binds the Godot shell and the HTML working copy alike.
1. **DS13-Q1: "Only with drawing tools".** ✋ appears on the control row only while a drawing tool is armed (sculpt,
   paint, territory, way and the like), and gives the finger back to panning.
2. **DS13-Q2: "Yes, drag pans".** With a tap-only tool armed (Inspect, Measure, Settlement, Label, Icon, Route), a
   one-finger drag past the touch slop pans the map. A tap still selects or places, and a hold still opens the card.
   The shipped Godot build pans one finger only while ✋ is latched, so this is a build row, and
   `phone_menu.gd::GESTURES`'s "Drag — Pans the map" claim becomes true when it lands.
3. **Stray strokes: "Yes, ignore it".** Once two fingers have been down, nothing more of that touch reaches a drawing
   tool (Krita's fix for the same defect, `MAP_INTERACTION_RESEARCH.md` §4).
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

The owner asked for research into the OnePlus Pad 3's pen and haptics so that the terrain's relief can be "felt",
scoped to the Godot version (`STYLUS_HAPTICS_RESEARCH.md`). Four of its owner questions were put, each premise checked
first. A label in quotation marks is the option the owner picked; *italics* mark the owner's own words.

1. **The device (research Q1): "Pad 3 + Stylo 2".** The research's assumption stands: the OnePlus Pad 3 (OPD2415) with
   the OnePlus Stylo 2.
2. **The VIBRATE permission (Q7): "Yes, enable it".**
   - The Android preset in `export_presets.cfg` gains `permissions/vibrate=true`. That is the key Godot 4.7.2's
     exporter reads (`platform/android/export/export_plugin.cpp`, `"permissions/" + "VIBRATE".to_lower()`).
   - Without it, every `dcc_shell.gd::_haptic` call was silent on Android.
   - Done the same day, as SH-1's preset half. It has not been seen on a device: the next APK and an
     `adb logcat | grep -i "VIBRATE permission"` confirm it.
3. **The input plugin (Q9): *"Whichever gives the best and most extensive feature set."***
   - **The main loop's reading:** accept the Gradle build and plan the Kotlin input plugin (SH-10). It recovers
     everything Godot 4.7.2 drops on Android: the eraser end, the pen's side keys, the batched samples between frames,
     the hover distance, palm-cancel flags, and motion prediction and front-buffered ink. Godot fixes upstream would
     cover less, later, and are not in the project's hands.
   - **Upstream reports stay optional.** Richer vibration (primitives and envelopes) still goes through Godot's built-in
     `JavaClassWrapper`, so it waits for nothing.
   - **The owner can override this reading.**
4. **The pen's own motor over Bluetooth (Q13): "Yes, try it"**, against the recommendation, with the risks accepted.
   - **An experiment, not a feature.** The premise comes from an unverified, AI-written project (research §2.3): that the
     Stylo 2 takes a texture setting and a single-pulse command over Bluetooth.
   - **Discovery first, read-only.** The first step lists the pen's Bluetooth services and characteristics without
     writing anything. It confirms or refutes the premise before any write.
   - **Never touched:** the firmware-update services.
   - **Built in:** an off switch, and written steps for re-pairing the pen through OnePlus's own settings.
   - **Permissions:** the Bluetooth runtime permissions it needs (BLUETOOTH_CONNECT, and BLUETOOTH_SCAN for discovery)
     are asked only when the experiment is switched on.
   - **Refined by a summary the owner supplied the same day** (attributed to XDA/the OnePlus community,
     `STYLUS_HAPTICS_RESEARCH.md` §2.3): the apps that drive the pen's motor (HiPaint, Notein) do it with OnePlus/Oppo's
     **licensed** pencil SDK, gated by a privileged permission. So the experiment is the read-only discovery step only;
     actually driving the motor is the official-SDK route (Q10). Reverse-engineering the SDK out of firmware or another
     app, stubbing its authentication, or a root module that force-grants the permission are **out of scope and declined**
     — they circumvent OnePlus's and those apps' software protections.

**The other nine questions** (Q2–Q6, Q8, Q10–Q12) keep the research's recommended defaults until the owner says
otherwise. **What comes first:** SH-0, measuring on the tablet, decides how much of the relief design the Pad 3 can
use. Its first step was `adb shell cmd vibrator_manager list`, to find whether the tablet's body has a vibrator
(research §1.4).

**Update, 2026-11-02 — the owner states the Pad 3 has no haptics** (*"The pad does not have haptics."*). This resolves
SH-0's first measurement and research §1.4: the tablet's body cannot vibrate, so `Input.vibrate_handheld()` is a no-op
on it for lack of hardware, not the permission. What follows:
- **Q2 (is "feel the relief" on by default) resolves on the Pad 3:** there is no body vibrator to turn on. A *felt*
  relief there has only the pen's own motor through the licensed OnePlus/Oppo SDK (Q10) — uncertain and limited — or
  non-haptic cues (sound per contour and the on-screen relief, Q11).
- **The VIBRATE permission stays** (item 2): it is for the OnePlus 6T and any device that does have a motor; it is
  simply moot on the Pad 3.
- **The contour-tick design (§7) stands,** but on the Pad 3 its output is the sound-and-visual fallback (§7.7), not a
  body buzz. How to pursue the felt relief on the Pad 3 — chase the pen SDK, lean on sound and visual, or pause it —
  is an open owner call.

## Ruling EE: the stylus is standard input only — pressure and touch; no haptics, no root, no plugin, no pen SDK (owner, 2026-11-02)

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
  drafts in `cartalith-native/drafts/stylus-input/`.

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

VE-9 found that a placed landmark has no name, so a vault `[[...]]` link cannot reach it (`923cb657`). The owner
chose a generated name: **the landmark's type plus its nearest named place**, for example *"Waterfall near Vhal
Serai"*.

- **Stable.** The name is derived from the landmark and the world, so the same landmark gets the same name on every
  load. It never changes because a different landmark was placed elsewhere.
- **Overridable.** A name the user gives the landmark (renaming it in the editor) replaces the generated one.
- **Ties.** If two landmarks would get the same generated name, a deterministic suffix tells them apart. The rule is
  chosen and labelled by the builder.
- **No nearby place.** "No nearest place" is never written as a made-up place name: the builder states what the name
  falls back to.

It changes no generated output and no world save beyond what a user-given name already stores.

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

Two answers:

1. **A user-given landmark name is saved with the world.** VE-9 (`df36f8d1`) keeps the override (Ruling EI) for the
   session only, because nothing stored it and no control set it.
   - **Save:** it goes into the project save as an optional slot, the `SAVEFILE_COMPAT.md` way. An old save without
     the slot loads unchanged, and the slot round-trips byte-exact.
   - **Control:** a control to give or clear the name is added on the landmark's Inspect page and its context card.
   - **Generated output:** none moves. The generated name stays the fallback.
2. **The phone's +/− steppers beside sliders come back.** Ruling EH item 1 (`3af1e0ac`) dropped them with the
   GENERATE column. They are restored on the phone's dock sliders. Each step goes through the slider's own value path
   and undo, with the 44 dp floor.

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

Answering `RIVER_ZOOM_VISIBILITY_RESEARCH.md` (`01fd37ef`):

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

Answers the touch question of the "Edit any map element directly from its context" row (`OUTSTANDING_WORK.md` §2.12; audit in `EDIT_FROM_CONTEXT_AUDIT.md`).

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

Four answers, given together:

1. **Colour paint gets per-point pressure.** Pressure sets how much colour goes on at each point, the way sculpt
   strength works. Colour marks store it as a new **optional** field. Old saves load unchanged and re-serialise byte
   for byte (`SAVEFILE_COMPAT.md`). The colour-paint row in the Pressure controls (Ruling EM) then offers
   strength / off, with strength as the default.
2. **Vault notes on labels and icons.** The note-binding kinds (`SAVEFILE_COMPAT.md` §13.3.4) gain label and icon.
   The change is optional, so old vaults are unchanged. Right-click > Note on a label or icon opens or creates its note.
3. **Short river stubs are hidden.** A visible piece of river shorter than about 3 cells **on screen** is not drawn
   until zoom makes it longer. It is part of the one shared Ruling EN visibility function for screen, tiles and
   export, and the generated network never moves.
4. **The river opening share follows the live window**, not a fixed reference window. The opening view always
   shows the target share (5.5 % at world scale, scaled by map size). Tiles and exports may rebuild when the window
   is resized, and that cost is to be measured. An export uses its own size as its window.

## Ruling ER: straight rivers are fixed at the root and in the drawing; more directions answered by measurement (owner, 2026-11-11)

Answering `DELTA_GEOMETRY_RESEARCH.md` section 11 (`c6f96225`), which offered: (1) fix the routing; (2) a
drawing-only meander; (3) both; (4) leave it. The owner, verbatim: *"3, and would it change if we had 32 instead of 8
directions?"*

1. **Both are built.**
   - **A routing change for new worlds.** Rivers may move: this **overrides Ruling EN item 5** ("never moves: the
     generated river network") **for this purpose only**. Everything else of EN stands. Per `DECISIONS.md` §7p it is
     off in `WorldParams::defaults` (the goldens and every old world unchanged) and on in `params::defaults`. A saved
     world keeps its rivers.
   - **A bounded display meander for close zoom.** Render only: no world field, save key or golden. It stays inside
     the traced cells, shows from about x16, and is part of the one drawn geometry, so the screen, the tiles, the
     export and picking agree under the one visibility law in `river_stroke`.
2. **"Would it change with 32 directions?" is answered by measurement** on the owner world and seeds 483920 and
   912345: D8, D16, D32, a D-infinity direction (least transverse deviation) and D8 with a tie-break or a perturbation.
   The best candidate by straightness, plausibility (no uphill flow, no broken drainage, lakes and outlets intact) and
   cost is built. The answer and the table are in `DELTA_GEOMETRY_RESEARCH.md` section 13.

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
4. **Q4, lake balance:** *"Measure first"*. Only RR-6's harness is built (`tests/lake_balance_harness.rs`): it reports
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

Answers to `CITY_MAP_LOOK_SCOPE.md` §6, given after the before/after example (`cartalith-native/docs/evidence/city-look-2026-11-13/example_before_after.png`):

1. **Where the look applies (Q1):** *"Everywhere, but let's correct one thing. I can't see the castle in the new one. The green, grass should always reflect the local terrain and the castle/fortifications are missing in the right one and only has a marker, I want the full walled thing. And walls were expensive so a lot of free space between the wall and the first city on the inside is unrealistic."* So: the City Viewer, the map's town layer and export, through one shared draw; the ground takes the **local terrain's** colour (biome/land cover at the settlement), never a fixed green; the citadel or castle is **drawn in full** as a walled fortification (curtain, towers, gate, keep), not only as a pin; and the town wall **hugs the built-up area**: a wide empty band between the wall and the first buildings is unrealistic because walls were expensive. The last point changes generated layouts and is a §7p change (on for new layouts, off at the reference boundary).
2. **Old style (Q2):** *"Keep both"* — the ink-and-parchment style stays as a selectable alternative beside the new look.
3. **Marker click (Q3):** *"Card with a Note section"* — a left click (tap on touch) on a marker opens the existing information card, extended with a Note section that opens or creates the linked vault note (one path; reuse `ContextNote`).
4. **Points of interest (Q5):** *"Yes, user-placed POIs"* — the user can place taverns, shops and other points of interest as pins with vault notes. This reverses the earlier decision not to port POIs (CV-01).

Questions not asked (Q4, Q6–Q9) take the scope's defaults.

**2026-11-14, owner confirmation on touch (item 3).** A **tap** on a marker shows its action chips (Ruling EO), and a **long-press** opens the card with its Note section. This confirms the reconciliation the CL-2/CL-3 build had recorded as a judgement; no change to the build.

**2026-11-14, owner request on the marker shape (item 3, the pins).** *"Can you keep the old circle markers as an option"* — the landmark class rings drawn before the teardrop pins (`d2a8b6a3`). Built as a per-user **marker style** setting, `Pins` (the teardrop, the default) or `Circles` (the original ring, restored from git history), in Preferences ▸ Graphics beside Town look and in the Assets menu beside Landmark types; the hit test follows the chosen style (the ring's own footprint for circles, the pin's head plus stem for pins), and the card, the Note section, the chips and the user-placed points of interest behave identically in both. Not part of any world save.

**2026-11-14, item 4 built (CL-11).** User-placed points of interest: a CARTO tool places one of twelve kinds (tavern or inn, shop, smithy, temple, shrine, guild, gate, well, ruin, camp, mine, other) with a name; it is a first-class marker (teardrop pin, orange with a note, the shared hit test, the card with its Note section, Move, Rename, Change kind and Delete, one undo step each in the annotation ledger, shown in the City Viewer inside a town), saved as the optional `annotations/pois.json` (`SAVEFILE_COMPAT.md` section 11.2a), bound to the vault as the entity kind `poi` by a stored never-reissued id, and found by Find on map. CV-01 is thereby reversed in the code: `cartalith-vault`'s `EntityKind` has a ninth variant.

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

Owner choice, *"CPU on phones/tablets"*. The GPU path gives a different world per device for one seed; the CPU digest is identical on PC, 6T and Pad (`PERFORMANCE_BENCHMARKS.md` section 12). On touch-class devices `use_gpu` defaults off at boot (`EngineBridge.default_gpu_on`); the PC keeps GPU on. GPU stays a user setting: `Preferences > GPU acceleration` now stores an explicit choice (`DccSettings.gpu_enabled`), which always beats the default.

## Ruling EZ: riverside houses, the PC's GPU default, and the GPU used where it pays (owner, 2026-11-15)

Answers to the questions raised by `ed6e3b96` (`urban_riverbank`), `5721443c` (the frame check) and `fbf2a0d6` (GPU per stage), verbatim:

1. *"Riverside houses are fine, as well as having a street in between the river and house. So both conditions can exist (look at for example Amsterdam)"*. A river town's riverside may have houses backing directly onto the water **and** houses fronting a quay street along the bank, mixed within one town (Amsterdam's canals). Neither is to be the only form. The open defect stays open: 71 of 209 river towns on seed 483920 at 384 still stand every house more than two street widths from the bank (`cartalith-native/docs/evidence/riverbank-2026-11-15/framegap.txt`); the fix may now use either form.
2. *"User preference remains here with the current default behaviour."* The PC keeps its current GPU default (Ruling EY unchanged: touch devices default to the CPU, the PC to the GPU), and the user's own setting wins.
3. *"Yes, gpu should be used in the most efficient way."* Answers "should a narrower GPU path use only the kernels that are identical across devices (plate assignment, blur)?" with yes, and extends it: the GPU path should use the GPU only for kernels where it is measured faster on that device, and keep the device-identical kernels where possible, so the GPU path gains speed and stops producing a different world per device. It is still a different world from the CPU path (Ruling EY's reason for the touch default stands). Measurements: `PERFORMANCE_BENCHMARKS.md` §12.6 (on the 6T the GPU wins only plate assignment and the base blur; on the PC it is 1.5 to 25 times faster per kernel but no faster end to end).
4. The stray `QBLEAK shared` quick-bar pin a probe wrote into the owner's real PC settings: *"Yes"* (remove it). Removed 2026-11-15 by the coordinator, with a backup beside the file (`cartalith_settings.cfg.bak-2026-11-15`).

## Ruling FA: overlapping pins tilt about their tips into a heart or a fan (owner, 2026-11-15)

Owner, verbatim: *"When the pins in a town overlap put them at a angle so the pin from the teardrop touches the place but the straight line is at a 90° angle. Effectively creating a hear like shape (and when it's three close to each other a fan like shape)"*.

Replaces CL-1's head-overlap nudge (`pin_marker.gd::fan_offsets`, `map_overlay.gd::_fan`, which slide heads apart with leader lines). Overlapping teardrop pins keep their **tips on the exact place** and **rotate about the tip**: two pins tilt to either side so their straight stems meet at 90° (each 45° off vertical), which reads as a heart; three or more spread as a fan about the same tips. The click hit follows the drawn, rotated pin. Applies to the map and the City Viewer, and to the pins the owner means "in a town" (CL-10's settlement-pin case is decided by this ruling for pin-style markers; the Circles marker style is unaffected). Owning document: `CITY_MAP_LOOK_SCOPE.md` (CL-1, CL-10).

## Ruling FB: big river towns grow on both banks where the terrain allows (owner, 2026-11-15)

Owner, verbatim: *"Big river towns can grow around both banks when the terrain allows it."* Answers `dab668a8`'s owner call (option a over option b): a large river town may extend across its river with bridges, rather than being held to the reference's one-bank layout with a 190 m bridgehead. "When the terrain allows it": the far bank is built only where it is buildable (slope, water, suitability), so a gorge or a marsh bank stays empty. The defects `dab668a8`'s V1 prototype showed must not ship: the wall must follow the built-up area and not cross the river around an empty interior, and villages must not be over-built (it reached 703 % of target). With Ruling EZ item 1 (houses may back onto the water or front a quay) this is the riverside design. Owning document: `URBAN_MORPHOLOGY_SCOPE.md`; evidence `cartalith-native/docs/evidence/town-housing-2026-11-15/`.

## Ruling FC: a town's teardrop pins show only when the town itself can be seen (owner, 2026-11-15)

Owner, verbatim: *"Hm, I'd like the tear drops from towns only visible when zoomed in enough so we can see the town on the map, or when the map view has been opened."* Seen right after Ruling FA's capture (`c33c0485`), where a town's points of interest crowd the world map. The teardrop pins belonging to a town (its points of interest and in-town landmarks) are hidden on the world map until the zoom is deep enough that the town's own layout is drawn on the map (the same zoom the town-layout layer uses, not a new threshold), and always show in the town's map view (the City Viewer). Pins not belonging to a town are unaffected. Owning document: `CITY_MAP_LOOK_SCOPE.md`.

## Ruling FD: a CARTO pin palette for placing pins by hand (owner, 2026-11-15)

The owner's idea (*"utilising carto mode and an option to drop pins, the full, categorized, selection then becomes available in the right bar"*) with the coordinator's design, and the owner's answers, verbatim: *"Town pins, hide when zoomed out. Yes on the palette. Yes, for other maybe an question mark style like we have and an exclamation mark one."*

1. A **Pins** tool in CARTO's tool strip; while active the right bar shows a categorised **pin palette** (search, recents, collapsible categories, every icon in the current marker style). Pick, then click to drop (stays armed; drag-and-drop also works); the new pin's card opens with Name focused and its vault-linked Note section. It extends the existing CARTO Point of interest tool (CL-11), not a second path.
2. **User pins inside a town hide when zoomed out**, exactly as Ruling FC's generated town pins do.
3. **One palette and one card** for generated landmarks and user pins (Change kind reopens the palette).
4. A user pin may take **any** kind with an icon (not only the 12 POI kinds), and a **free-text kind** for things with no icon, drawn with the question-mark pin (`other`) or a new **exclamation-mark** pin (`notice`), chosen by the user.
Owning document: `PIN_PALETTE_SCOPE.md`.

## Ruling FE: the town generator judgement's owner questions (owner, 2026-11-15)

Answers to `TOWN_GENERATOR_JUDGEMENT.md` §5 (Fable's judgement against `MEDIEVAL_TOWN_GROWTH_RESEARCH.md`):
1. **Wall: taut.** Straight curtain runs between towers, accepting about a fifth more open ground inside the wall than the hugged trace (judgement change 1; refines Ruling EW item 1).
2. **Villages: rows along the road.** Villages become street villages (houses lining the through road, green at the landing), not the towns' courtyard blocks of Rulings H and AD (judgement change 2).
3. **Deep plots: prototype first.** Deep burgage plots with backland are built behind their own switch, measured and shown in frames before the owner decides (judgement change 4).
4. **River through the town: under river realism.** Smoothing the river inside town layouts is routed to `RIVER_REALISM_SCOPE.md`, not the town work (judgement change 3).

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

The docs audit (`DOCS_AUDIT_2026-11-16.md`) found Ruling D's (2026-09-07) per-stage *Run stage NN* tablet button was never built (`TABLET_UI_SPEC.md` had claimed it). Owner: **superseded** -- the later shell rulings (DT, DY, EG) reshaped the tablet and phone shells, and the pipeline is run from Generate.

## Ruling FN: river towns may stretch along their river (owner, 2026-11-16)

The town-leftovers batch (`0e4af349`) found the judgement's 15 % riverside bar geometrically out of reach for a compact town: one row of houses on the water is about 580 houses (about 6.4 km of bank) for a town of 20 000, while the town box holds at most about 3.4 km of bank. Its growth prototype (demand read 1.6x nearer along the river) moved nothing and was removed. Owner choice among (a) drop the bar and judge by frames, (b) lower it to about 5 %, (c) let towns stretch along rivers: **(c)**. Large river towns may grow elongated along their river beyond today's square town box, where the terrain allows. New worlds only (a §7p switch, OFF on load when the key is absent); judged in the City Viewer first, with the 15 % bar measured on the bank actually built.

## Ruling FO: the desktop shell leftovers' five questions (owner, 2026-11-16)

From `7c865fb4`/`12cb6983` (PC-4, PC-6; `STATUS.md`):
1. **Founding year: add it.** Settlements gain a founding-year field in the engine (a §7p generation change, new worlds only; absent on load = unknown, never a plausible year), shown on Inspect's AT YEAR line.
2. **One route name everywhere: "Route N" from 1.**
3. **Picking a conflict always moves the year to its start**, as built.
4. **The planner window's minimum width is accepted** as it is.
5. **The tablet's collapsed year strip grows to 44 px and gains the slider.**

## Ruling FP: custom pins as an asset category (owner, 2026-11-16)

Owner: *"under assets we should maybe create a category for the pins. So a user can add their own they so please."* Answers:
1. **Each added icon is a new placeable kind** in CARTO's pin palette, under a *Custom* category, with a user-chosen name and category colour. (Overriding a built-in kind's icon was not chosen.)
2. **Custom pins travel in asset packs**, so they can be shared and imported with other art (`ASSET_PACK_TOOLS_PROPOSAL.md`'s pack format).
3. **They live in the user's asset library, usable in every world**; a world saves which custom pins it uses (kind id, name, colour and the icon itself or its pack reference) so it still opens and draws correctly on another device or without the library.

## Ruling FQ: ship the river stretch, riverside bar about 5 % (owner, 2026-11-16)

Of Ruling FN's three options after the prototype (`496c7a2d`, `urban_river_stretch`, off at both boundaries): **(a)**. Fix the rows that got worse first: 483920 #12's walled empty 35.5 ha at 384 with its square outside the wall, 246371 #2 at 2 048 housed 54 %, 483920 #1 and #4 at 2 048 at 72-73 % housed, 246371 #15's wall/hull 1.08 -> 1.22, the extra unbuilt walled patch, and the town pin box and town-layer culling margin in `map_overlay.gd`, which still assume the 1.7 km box. Then turn the switch on in `params::defaults` (the normal §7p shape: still OFF in `WorldParams::defaults` and on load when absent). The judgement's riverside bar becomes **about 5 %** of houses within two street widths of the bank for towns of 1 500 and up, replacing 15 %.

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

From `8d7e131c` (`LLM_ASSISTANT_SCOPE.md` E10-E12) and `cd4448c7` (the deep burgage prototype):
1. **E10: all five sculpt stamps become assistant region edits** -- ridge, cliff, canyon, mesa and volcano, redesigned to the first slice's rule (bounded to the painted cells, previewed bit for bit): clip to the mask, a path derived from the painted region, a stated noise seed, ceilings, and hydrology. Design first in the scope, then build; ridge first.
2. **E11: colour paint inside a painted region** is an assistant edit operation (through Ruling CN's colour-paint marks and its undo).
3. **E12: a seventh profile context tick for the painted region**, off in every built-in and new profile; reverses the recorded omission in `dcc_settings.gd` deliberately.
4. **Deep plots: a second prototype** with back lanes two plot depths behind each street to make rectangular blocks (then the street budget), still OFF at both boundaries, re-measured against every must-hold bar, with real town plans beside the frames (`TOWN_GENERATOR_JUDGEMENT.md` §6).

## Ruling FX: the assistant's context budget -- trim the flow and raise the local window, at the measured optimum (owner, 2026-11-17)

From `eb12de8f` (live runs, qwen3.8-27b at 8 192 tokens): the three-group parameter flow sits at 75-82 % of the window, so one repeated `get_param_schema` round is refused by the size guard (1 of 3 runs). Owner (AQ6): *"Trim the flow and raise the local window, find the optimal balance."* Both: shorten what the flow sends (schema size, no repeated schema round) and raise the local preset's context, choosing the context length by measurement on this machine (first-token latency, tok/s, VRAM headroom on the RX 7800 XT, success over repeated live runs), not by a default. The preset, the size guard and the scope record the chosen figure and why.

## Ruling FY: plan a parallel-street town generator (owner, 2026-11-17)

After the second deep-plots prototype (`e53a480a`, off: `grow` makes triangular blocks, so deep lots fan into block middles; the Bavarian cadastral plans show long, mostly parallel streets with strip plots), owner on Q5-Q6: **"Plan parallel streets."** Scope (do not build yet) a `grow` variant that lays long, near-parallel streets with rectangular blocks where a town's plan calls for it (planted towns, market-street towns, river-front towns), so deep burgage plots become possible. The scope reads the current street network at its symbols, the research and real plans, proposes the design behind a §7p switch, bars at the existing must-hold figures plus the plot targets (depth/frontage >= 3, >= 10 % of lots over 40 m), milestones and owner questions. The `urban_burgage` prototype stays in and off until the scope is decided (Q8's 56 m census reach kept). Owner, the same day, on the off/on frames: *"Because in the base I like the overall impression better, under scrutiny it doesn't hold up."* The design keeps the base's first-sight impression (silhouette, varied street rhythm, how it reads at the town layer's zoom) and fixes what fails close up (block shapes, plot form, street logic); the scope carries a gate that protects the first-sight impression.

## Ruling FZ: name styles from CSV (owner, 2026-11-17)

Owner idea and answers (`OUTSTANDING_WORK.md` row "Name styles from CSV"): a `Data > Name styles...` window to import a CSV per name style.
1. **Columns, human-readable:** Start | Start weight | Middle | Middle weight | End | End weight | Suffix | Suffix weight; a weight sits in the column next to its fragment (blank = 1), and the file itself carries an explanation of what a weight does (a comment row the importer skips).
2. **Sections for everything that can be pinned or labelled:** settlements, rivers, mountains and mounts, cliffs, holy sites, lakes, bays, provinces, continents, the world, and every other labelled or pinnable kind. A CSV has no sheets, so each section starts with a clear separator row (for example `[Rivers]`); a section holds its own fragment columns and/or its templates (`{name}`). (An .xlsx with one sheet per section is a possible later addition, not this ruling.)
3. **Export template:** a button writes any built-in culture in this exact format as a worked example; export then import unchanged must reproduce the same names (a test).
4. **Rename all is offered:** one undoable step that renames generated names with a style and never touches a hand-given name.
5. Rivers and the other kinds that are unnamed today get names from the style for new worlds (a §7p switch). Built-in cultures stay byte-identical (JS goldens). Styles live in the user's library, usable in every world, with a per-world copy; preview with a reseedable sample; per-faction and world-default assignment; desktop, tablet and phone forms.

## Ruling GA: parallel streets, PS-0 with every default (owner, 2026-11-17)

On `PARALLEL_STREETS_SCOPE.md` (`2fca4746`): **start PS-0, the measure-first spike, with every recommended default** of Q1-Q10 -- the scope's §4 type rule picks which towns get parallel streets; no planted grids in this build; an organic core kept, growing with town age; FS-2 replaces "bearing entropy not below today's"; a rear household on deep lots decided after PS-0; a footprint up to 1.4x accepted; `urban_burgage` folded in and its back lanes and budget flags scrubbed at PS-7; FS-4/FS-5 judged by the owner after a verifier's pre-screen; a spindle market on the spine; the must-hold bars strict. PS-1 onward waits on PS-0's go bars. Owner, the same day: *"As long as i get visual results"* -- every PS milestone reports to the owner with before/after City Viewer frames and map-zoom frames, not numbers alone. And: *"there was alot that ended looking like needles"* (the deep-plot frames' fans of long, thin, tapering lots) -- PS-0 measures needle lots (a lot whose width tapers below a floor, or whose length/width is far past the real plans', or whose shape is a sliver triangle) and the build carries a bar that keeps them near zero, shown in close-up frames.

## Ruling GB: under-built towns -- widen growth for water, try other crossings (owner, 2026-11-17)

From `f4c166c6` (`cartalith-native/docs/evidence/underbuilt-towns-2026-11-17/`): (A) towns whose 720 m growth disc is mostly water cannot reach their size -- **widen the growth radius by 1/sqrt(land share), capped at 1.6x, only where the land share is under 0.8** (ablation: 246371 #0 29 -> 58 %, 483920 #10 55 -> 76-98 %); (B) a river bending in a V round the market makes `lay_town_bridge` fail, so the far bank stays empty -- **try the nearest centreline vertices within `max_rf` for a crossing with both ends valid**. Both new worlds only (§7p), every must-hold bar held, frames for the owner. 246371 #7's mostly-water box is left as it is. The five app-world towns are to be re-checked from the app after the fix.

## Ruling GC: parallel streets after PS-0 -- rear households and a larger footprint; a looser order cap for market-street towns (owner, 2026-11-17)

From PS-0 (`9ce4e63c`, `PARALLEL_STREETS_SCOPE.md` §8; verdict adjust): only 7 of 28 towns of 5 000+ fit a 1.4x deep-plot footprint on the market's bank. Owner on Q5/Q6: **both** -- a lot over about 30 m deep holds a rear household (backland, real medieval practice), and where ground allows the footprint may grow beyond 1.4x, including far-bank growth. On Q11: **market-street towns may reach a per-town street-order phi of about 0.35** (the traced Neumarkt and Dinkelsbuehl sit at 0.29-0.32); other town types keep FS-2's 0.25 cap; planted grids stay out. Next: re-scope PS-2 (back streets and cross lanes that close blocks square at both ends, §8.6) and fold these answers into §5's bars, then PS-1.

## Ruling GD: the chronos timeline -- per-item timeline data consolidated on Cartalith's timeline; vault timelines recognised and offered (owner, 2026-11-17)

Owner, on VE-7's "drawn chronos track" (no specification until now): *"I want that to be the timeline data per item consolidated on the cartalith timeline. If any timelines are found in the vault the program should recognise it and ask what to do with it."*
1. **One timeline.** Each item's own timeline data -- a settlement's founding year and history, a faction's or conflict's span, a journey, a note's chronos events -- is shown consolidated on Cartalith's timeline (the year strip and its views), filterable per item, not as separate per-note charts.
2. **Vault timelines are recognised.** When the vault holds timelines (Chronos Timeline blocks, `chronos::parse`, Ruling AM; and any other recognisable dated-event form the scope names), the program detects them and **asks the user what to do**: for example link them to a map item, import their events onto Cartalith's timeline, keep them as the note's own, or ignore -- per timeline, remembered.
3. A short design (where it sits in `VAULT_EDITOR_PROPOSAL.md` and `TIMELINE_SCOPE.md` / `STORY_PLANNING_SCOPE.md`, the prompt's options and defaults, desktop/tablet/phone forms) comes before the build, with owner questions; it is drawn from what the engine already holds at its symbols.
4. **Alternative to weigh, owner the same day:** *"Or make it the primary cartalith timeline"* -- the consolidated chronos timeline becomes Cartalith's primary timeline (the main timeline view and, possibly, Chronos syntax as its storage/interchange format), rather than a view beside the existing year strip. The design compares both (a view on the existing timeline, or the primary timeline) with what each moves -- the year strip, `TIMELINE_SCOPE.md`'s simulation, Story, saves -- and recommends one.

## Ruling GE: the chronos timeline -- (a), a passive badge, every other default (owner, 2026-11-17)

On `CHRONOS_TIMELINE_DESIGN.md` (`ff9abdc3`): **Q1 (a)** -- a consolidated view on today's year strip (founding, ownership, conflict, journey and note lanes, filterable by item, kind and faction), plus Chronos export of a filtered view and Chronos as an import format; the year cursor, the simulation's snapshots, Story and the save format stay as they are. **Q3: a passive "timelines found" badge**, no automatic prompt. **Q2, Q4-Q10: every default** as written (selection-follows view; unlinked notes default to Keep; a note's year is the engine's year with an editable epoch offset of 0; private-note events saved, flagged private and hidden from the assistant and exports; only `founded` sets a field; the six layer pills stay intent; the cursor's day saved as an additive `day` member). Build CT-0...CT-9 in order; F3/F4 only past CT-0's 0.90 precision gate.

## Ruling GF: parallel streets Q12-Q13 defaults; start PS-1 (owner, 2026-11-18)

On `PARALLEL_STREETS_SCOPE.md` §7 after the PS-2 re-scope (`1115b2dc`): **Q12** (a) market-street towns may move phi by up to 0.30 from today; (b) no lowered entropy floor unless PS-2's step 0 shows 0.90 binds. **Q13** (a) rear households on at most 40 % of deep lots, front lots filled first, a back lane within 30 m or a 2.5 m side passage required; (b) a town short of ground keeps today's layout. **Start PS-1** (the town-type rule with Ruling GC's split and the ground recount, go bar 90 % of towns 5 000+ at both sizes), reporting with before/after frames.

## Ruling GG: parallel streets after PS-1 -- river-front first; start PS-2 (owner, 2026-11-18)

On PS-1 (`8a3b33d7`, `PARALLEL_STREETS_SCOPE.md` §10): **Q14 -- river-front stays first** in the type rule, as built (a river town with a road through its market is river-front, not market-street). **Q15 -- default**: F_req 1.12 decides Q13 (b). **Start PS-2** with its measure-first step 0 (go bars: quads >= 60 %, housed p10 >= 90, FS-1's 85 % kept share in >= 28 of 35 towns), reporting with before/after frames.

## Ruling GH: parallel streets after PS-2 step 0 -- judge the footprint against a re-roll (owner, 2026-11-21)

PS-2 step 0 (`ff3de3d8`, `PARALLEL_STREETS_SCOPE.md` §11) was a no-go on FS-1 (18 of 35 towns keep 85 % of today's footprint, bar 28), but a plain re-seed of today's generator keeps only 10 of 35. **Q16: FS-1 is restated against a re-roll** -- PS-2 must keep the footprint at least as well as a re-seed of today's `grow` does (same towns, same measure). **Q17: next**, find why river towns lose a bank (483920 #0, #11, 912345 #2, 246371 #4), fix it, then re-run step 0 under the restated bar (with FS-2's caps and the needle bar as they stand). No third heading variant without a ruling.

## Ruling GI: every faction may be deleted (owner, 2026-11-21)

On F2 (`ae063511` kept a floor of one faction because the economy, manpower and collapse models read faction 1): **it must be possible to delete all factions.** With no faction, the collapse model and the military models work on loose settlements: armies are only each settlement's own garrison, no faction armies, levies or wars between factions. The economy, manpower and timeline paths must handle zero factions explicitly (no faction is never encoded as a plausible faction id). Relates to F26 (city-states that gather loose settlements into a faction).

## Ruling GJ: PS-2 -- try a lower heading strength (owner, 2026-11-22)

After step 0b (`f0ba5f2b`, `PARALLEL_STREETS_SCOPE.md` §12: FS-1 against the re-roll, quads, housing and the new wall bar pass; FS-2's delta 0.398 / 0.274 and needle lots 12.6 % fail), owner on Q18: **(a), the third heading variant -- a lower heading gain**, keeping step 0b's fixes (`PARALLEL_FAR_BANK_SLACK`, `wallhug::ring_is_jagged`), re-measured against every step-0 bar with frames. FS-2's caps and the needle bar stay as they are.

## Ruling GK: loose settlements always keep their own garrison, at the world's base tech (owner, 2026-11-22)

After Ruling GI (`4f803210`): (1) **an unclaimed settlement always keeps its own garrison** (`garrison::loose_garrison`), also in a world that has factions -- a §7p switch, new worlds only, since it changes output for worlds with factions; (2) **loose settlements read the world's base agricultural tech** (`civ.base_ag_tech`), not the Unclaimed row's default.

## Ruling GL: findings F25-F29 (owner, 2026-11-22)

- **F25 borders: research first** -- a research note on how real borders form (natural barriers, rivers, watersheds, passes, travel cost, historical examples), read against how borders are drawn today at the symbols, with options and owner questions before any build.
- **F26 city-states: spheres of influence, no automatic factions; and also beside nations** -- sizeable towns are city-states with a sphere of influence that loose settlements align to; the user decides when a cluster becomes a faction (no auto-promotion); city-states exist whether or not nations are present.
- **F27 junction settlements: both** -- road junctions get a waypoint/hamlet founding chance (higher near a river and midway between larger settlements) at generation and over the timeline as roads appear; §7p, new worlds only.
- **F29 peak altitude: from tectonics, no hard cap** -- peak height follows plate-collision energy and map size; the 4 000 m default stops being a cap; the slider becomes an optional override; §7p, new worlds only.

## Ruling GM: PS-2 accepted on look (owner, 2026-11-22)

After seeing the real plans beside today's towns and the PS-2 prototype at gain 0.4 (step 0c, `d95bd335`), owner: *"I like ps2"*. Q19 is answered by acceptance: **build PS-2 at gain 0.4** with step 0b's `PARALLEL_FAR_BANK_SLACK` and `ring_is_jagged`, behind `urban_parallel_streets` (still OFF at both boundaries until PS-7). The FS-2 delta, the market-street phi cap and the needle bar are judged against a re-roll of today's `grow` (as Ruling GH did for FS-1), not as absolute caps; the measured values (needles 12.1 %, market-street delta 0.297, river-front 0.231) are recorded as PS-2's baseline that later milestones must not worsen.


## Ruling GN: what "continental influence" meant (owner, 2026-11-22)

On `BORDER_FORMATION_RESEARCH.md` Q1: *"Terrain features, like mountain ridges, canyons, rivers historically gave good strategic and defensive positions. Making them natural borders. Like the mountains between France and Spain, the Rhine river etc."* Borders should come to rest on defensible terrain features -- ridges and crests, canyons and gorges, major rivers -- rather than on straight bisectors. The build option is still the owner's to pick after the research summary.

## Ruling GO: borders -- terrain friction plus snapping to features (owner, 2026-11-22)

On `BORDER_FORMATION_RESEARCH.md`: build **O1, a territory friction field** (relief, ridges and canyons dear; rivers cheap along and dear across; passes discounted; forest, marsh and desert as multipliers; the road cost untouched) **plus O2, snapping the settled border seam to the nearest ridge, canyon or river**, and **O4, a thin smoothed border line** drawn over the wash. Unclaimed or thin margins (O5) where friction is high follow. New worlds only (§7p), a strength slider where 0 reproduces today's territory; re-baselining the manpower ecological bars and the FH-R2/G1 worlds is accepted (research Q10 default). Q4 rivers as connectors-and-barriers (both signs), Q6 passes pull borders, Q9 no era-dependent friction for now.

## Ruling GP: build the tooling plan (owner, 2026-11-22)

On `TOOLING_PLAN.md` (`ea0d8ace`): **build all four** -- (1) install the `cartalith-playtest` skill under `.claude/skills/` (done by the coordinator the same day); (2) the Fennara launcher on the real shell, TP-2/TP-3 (scratch copy, all three forms, `dump_ui` / `type_text` / `menu_open` helpers in a project script, the MIT addon unmodified); (3) the `cartalith-trace` logging crate (TR-0 approved: the `tracing` and `tracing-subscriber` dependencies, MIT), off by default, JSON lines, never notes, keys or prompts; (4) the eight F12 assistant terrain-edit fixes.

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

Answers to `WORLD_SCALE_CHATGPT_REVIEW_2026-11-22.md` §6, written into `WORLD_SCALE_TERRAIN_PLAN.md` §5, §6, §8, §9 and §9a. All of it stays parked behind the refactor with the rest of world-scale terrain.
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

PS-3 measured a no-go (`4d540795`, `PARALLEL_STREETS_SCOPE.md` section 15). **Q20 (a):** restate the 83 m+ depth bar **by area** (traced plans 32-40 %) and build the back-street tier **together with PS-5's platting**, which owns the needle lots and rear lanes. **Q21:** drop the spindle market. **Q22:** PS-2's baseline on today's world is **58.5 % quads** (the census world moved under Rulings GQ, F27 and GO).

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

PS-4 measured a no-go (`68c45f38`, `PARALLEL_STREETS_SCOPE.md` section 16). **Q23 (a):** where a lane to the water meets a riverside wall, open a **water gate** (measured first) -- today the wall refuses every water lane, so change 5's lanes have never been laid in a walled town. **Q24:** build **fix E** on its own as a PS-2 first-sight fix (a stretched town under the switch takes the switch-off town's stretch choice), behind `urban_parallel_streets` (off), judged on the frames. **Q25:** the riverside bar is carried by PS-5's rear households and platting; until then it is judged against PS-2's 3.8 % / 3.5 %.

## Ruling HD: fix E and the water gate (owner, 2026-11-22)

After `2aa402de` (`PARALLEL_STREETS_SCOPE.md` section 17): **Q26** -- the water gate (reverted: met PS-4's riverside bar but raised needle lots above PS-2's baseline, and 483920 #7 became a long wall round an empty field) is **built again inside PS-5**, whose platting owns needles; the shell must then draw water gates in walls. **Q27** -- fix E's 2048 misses (riverside 3.4 vs 3.5 %, needles 12.2 vs 12.1 %, FS-1 kept 20 vs 21 of 39) are **accepted**, as Q24 accepted them.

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

PS-5 (platting by quarter, rear households, the back-street tier of Ruling GY, the water gate of Ruling HD) is not built. Owner: **reuse `cartalith_urban::burgage`** (the deep-plots code behind `urban_burgage`: `DEPTH_M` 42 m beyond and `DEPTH_CORE_M` near the market) for PS-5's plot depths by tier, rather than a second platting implementation. This answers the open owner question on deep plots (`TOWN_GENERATOR_JUDGEMENT.md` Q5-Q8, default "drop"): the code is kept and folded into PS-5 under `urban_parallel_streets`; whether `urban_burgage` stays as its own switch is PS-5's call, stated in its report. PS-5 starts after Ruling HQ lands (same town code).

## Ruling HU: HQ's answers (owner, 2026-11-23)

After `62a9443e`/`f296e24e`: **the 400 m span counts the whole bridge, approaches included** (so the owner's 532187 town, 404 m with approaches, crosses by ferry); **every remaining main-thread marker rebuild** (live sea-level move, sculpt, opening a save, a parameter write; about 0.8 s at 236 settlements) **moves to a background job**; **trace now** the two ferry hamlets that lost housing (83744 #85 95 -> 76 %, 246371 #205 11 -> 0 %) and the 8 towns that lost their crossing for want of a landing pair, before PS-5 and the setback rule build on them.

## Ruling HV: the coast gets its own line (owner, 2026-11-23)

Ruling HR's province lines replaced the old raster province line, which also outlined coasts; that outline is gone. Owner: **the coast gets its own line** -- a coastline stroke traced from the map's drawn sea and lake edge (not from province or territory cells), its own layer toggle and style-preset ink, drawn in the map, the tiles and the export, smooth at every zoom, never doubling a border line that runs along the shore. Render-only, so no §7p switch.

## Ruling HW: stop at PS-2 + fix E (owner, 2026-11-23)

PS-5 measured a no-go (`a15b2d27`, `PARALLEL_STREETS_SCOPE.md` section 18): the full prototype raised deep blocks by area to 27-31 % but dropped housed p10 (96 -> 91 %, 100 -> 87 %), quads by count, and put market squares outside the wall. Owner: **stop at PS-2 + fix E**; no further PS-5 attempt. Next for parallel streets: PS-6 (integration) and PS-7 (the visual gates and the owner's on/off decision for `urban_parallel_streets`). `urban_burgage` keeps its own switch, off, and is scrubbed with the rest if parallel streets ship (Ruling HT's switch question).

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

**Owner addition, the same day:** *"On should be the default and not have a visible switch."* `urban_parallel_streets` is on for new worlds and **offered in no UI**: not in the parameter catalogue's offered rows, the New World or parameter screens, the command search, or the assistant's action catalogue. The key stays in `WorldParams` and in saves, so an older save loads it off and keeps its look (`DECISIONS.md` §7p); it is no user control. The same applies to `urban_burgage`, which stays off and internal. (Built as `params::NOT_OFFERED`, `param_catalogue::EXCLUDED` and `get_param_info`'s `offered`; `PARALLEL_STREETS_SCOPE.md` section 20.)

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

**Ruling IG, owner answers on the audit (2026-11-29; plan `DOCS_RESTRUCTURE_PLAN_2026-11-29.md`, `95a54eb0`):** `html/` stays in place; the 15 `docs/research/` notes cited by `PROVENANCE.md` are archived with their links repointed; `design/pin-icons-2026-11-15/` and `design/landmark-*` stay as source art; `PARALLEL_STREETS_SCOPE.md` and `GUI_GAP_REGISTER.md` are archived (the register's device-build recipe copied to `ANDROID_BUILD_SCOPE.md` first). The remaining owner items take the plan's defaults (`SAVEFILE_COMPAT.md` kept untrimmed; `FEATURES.md` kept and refreshed). Ruling letters never disappear: the lean rulings file keeps a one-line stub for each.

## Ruling IH: the height distribution follows Earth's curve (owner, 2026-11-29)

Answers to `HEIGHT_DISTRIBUTION_SCOPE.md`'s owner questions: **target Earth's hypsometric curve** (about 71 % of land below 1 km, mean about 840 m; the scope's Kossinna figures to be confirmed against a cited source); **method H1, a monotone land remap** (coastlines, crest heights and height order kept); **high plateaus inside orogen belts are protected** (Tibet-like plateaus stay high); **one rule at every map width; new worlds only, behind a hidden §7p switch; the absolute-metre lapse stays, no plateau-warmth term.**

Owner addition, the same day: *"The plateaus should follow the climate simulation."* Protected plateaus get no special climate handling: their temperature, snow, glacier and biome come from the normal climate simulation at their real height, with no warmth term and no exemption from the lapse.

## Ruling II: Ruling IH's follow-ups (owner, 2026-11-29)

Answers to the height-distribution build's questions (`e9c8ff20`, `4f2bdde2`): **scope lowland lake placement** as its own row (lake area roughly halves at 800-2 400 km once upland basins drop; measure first, then fix, new worlds only); **soften the steep skirt** where a protected belt meets the lowered plain while the plateau bar still holds (measured); **old volcanoes are not protected as crests**, they erode with age; **the mean land height is not fitted** (median and plateaus take precedence).

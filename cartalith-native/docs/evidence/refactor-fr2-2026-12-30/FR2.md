# FR-2: Fable review 2, the midpoint of R2

**Step:** FR-2 of `REFACTOR_PLAN.md` §3.5. **Date:** 2026-12-30. **Read at:** worktree `C:/cw/pile`, branch `r2-fr2`,
commit `a5a7188a5`.

**What this is.** A read-only review before the heavy half of R2: T5-a to T5-e (the new crate `cartalith-app` and its
`WorldSession`), then T4, T6, M1 and T5-2. It answers the eight questions of the brief and gives corrected text for
the plan rows that must change.

**What was done and what was not.** Nothing was built, run, timed or changed. Every number below is a count made by a
script or a `grep` over the source at the commit above; section 5 says how. No gate, probe or test was run by this
review, so "green" and "red" below are the evidence folders' words, and are marked so.

**Marks.** **[fact]**: the symbol or file was opened and says this. **[estimate]**: a count by word match or a rule of
thumb; the method is given and the true number may differ. **[judgement]**: an opinion, with its reason.

---

## 1. For the owner: one page

**Verdict.** What stands is sound, and nothing built so far has to be undone. **But T5 as the plan writes it does not
do its job, and must be corrected before it starts.** The correction is small in words and large in effect.

**What is good.**

- The crates stand as the target says: the civilisation pass in `cartalith-civ`, drawing and export in
  `cartalith-render`, and the Godot crate above both. The two differences from the target are the two the plan already
  recorded.
- The seams left behind are honest borders, each one line or one small trait. None is a trap for T5.
- The "safe way" for T5 (fields move under their names, bodies only change `self.` to `self.s.`, a tool proves it) is
  the right way, and the proof tool already has the mode for it.

**What must change.**

1. **The plan forgot the middle of the state.** `WorldGen` has 145 fields. The rows T5-b to T5-e name 33 of them, 21
   are listed as staying, and **91 are named by no row**: the world itself, the parameters, the civilisation, the look
   settings, the caches, the vault, the pins. Run as written, T5 ends with 21 small helpers moved (198 lines) and the
   app crate nearly empty. With the middle moved first, the same steps free 208 helpers (about 5 300 lines), which is
   what the plan expects. So T5-a becomes three steps: the crate (T5-a0), **the spine** (T5-a1, the 90 forgotten
   fields, by script), and the helpers the spine frees (T5-a2).
2. **`WorldSession` is a plain struct inside `WorldGen`. No `RefCell` around it, no `Rc`, no lock.** Godot's binding
   already guards the whole object; a second guard adds only new ways to crash at run time. The plan's words
   "`RefCell` inside" can be read as asking for the wrapper, so the row is reworded.
3. **Start values need a hard rule.** 17 fields start at a value that is not zero, empty or "none" (sea level 0.42,
   latitudes 55 and 5, the look, the UI scale and so on). A convenient Rust shortcut would silently start them all at
   zero. The rule and the 17 values are in section 4.
4. **The regenerate check must be green before T5 starts.** It is the gate for "regenerate keeps what the user made",
   and it has been red since RR-5 for a known, harmless reason. A gate that is always red cannot show a new fault.
5. **Three small order faults** in the rows T5-b to T5-d, and two rows (T4, M1) with a sentence that is no longer
   true. All in section 4.

**Decisions that are yours** (each with my advice and an answer the work can assume until you rule):

| | Decision | Advice | Cost and gain in plain words |
|---|---|---|---|
| D1 | **T5-2: the full rewrite, or a small one?** | **The small one.** | The plan says 638 bodies and 21 900 lines by hand. The real size is 641 bodies and about 11 300 lines of code; the rest was comments. About three in four of those bodies are already thin. The full rewrite is months of hand work with no tool to prove it, for bodies that have nothing to gain. The small one takes the 60 to 80 bodies that hold real logic (opening and saving a project, regenerate, undo, the commits of paint and routes, journeys), gives each a test without Godot, and leaves the rest. That is where a mistake would lose your work, and where a test buys safety. |
| D2 | **T6: the document map as "push", or keep today's "pull"?** | **Keep pull.** Move only the list of slot names into Rust. | Today the app collects the seven shell documents at the moment of saving. The design changes that to every owner reporting its change when it happens. One forgotten report then saves an old document with no error. That is a new way to lose work, for no gain the user sees. |
| D3 | **T6: auto-populate in Rust?** | **No, or later.** | It is a 169-line script that presses the same buttons the user does. A Rust version would be a second path for the same actions, to be kept equal by hand. |
| D4 | **Twelve fields the plan leaves on `WorldGen` although they hold nothing of Godot** (the road and sphere undo, the regenerate hold, the journey caches, the bank jobs). Move them too? | **Move the undo trio and the regenerate hold; the rest only where it is cheap.** | Left as planned, undo and regenerate are split across two structs, and every "clear all" must remember both. That split is the likeliest place for a silent fault (section 3, question 8). |
| D5 | **Two warm-up calls run on a worker thread with only the shell's "generating" flag as a guard.** Record for after the refactor? | **Record it; do not fix it in R2.** | It is today's behaviour, not something T5 makes worse. Fixing it changes behaviour, and R2 is identity only. |

**Tests wanted first** (four, small, in this order; section 3, question 4):

1. The regenerate check green again on T5's parent.
2. The populated-project builder run on the parent and on each step, its saved file compared member by member.
3. One Rust test of the 17 start values, in `cartalith-app`.
4. The existing undo, colour-paint and regenerate-keep probes added to the gate for the length of T5 (they exist;
   they are only not in the gate's list).

---

## 2. Rules for the briefs of T5 (one line each; reasons in section 3)

1. `WorldSession` is a plain struct, a field `s` of `WorldGen`. Never `RefCell<WorldSession>`, `Rc`, `Arc`, `Mutex` or
   `Box` around it. The 48 `Cell` and `RefCell` fields move as they are: 48 before, 48 after, counted by script.
2. `WorldSession` has **no `Default`**: not derived, not written. `WorldSession::new()` names every field. The start
   values test writes the 17 values as literals, never as the constant it is checking.
3. **Never `self.s = WorldSession::new()`**, anywhere. The session holds fields with three lifetimes (the app's, the
   project's, the world's); replacing it whole resets the look, the libraries and the vault binding.
4. A session method never takes a closure that can reach the session, and never returns a `Ref` or `RefMut`.
5. A `#[func]` keeps its receiver: `&mut self` stays `&mut self`, `&self` stays `&self`. No step changes one.
6. A helper moves at the first step where everything it names is already in `cartalith-app`. Until then it waits.
7. Every method that names fields on both sides after a step (`two-places`) is listed in the step's evidence with one
   line saying why it is right. `clear_undo`, `release_world`, `absorb_with_cultures`, `project_open` and `load_save`
   are the ones to read by eye.
8. A step that rewrites `self.` in a file re-reads every test that reads that file's text (about 51 places). A pin
   that must **not** find a word passes when the text changed shape: give it the new shape.
9. While T5-a1 runs, no other branch edits `cartalith-godot/src`. It touches about 614 bodies.
10. A function called once per cell or per pixel from another crate is not moved alone: the loop moves with it, or it
    stays (section 3, question 7).

---

## 3. Findings, by question

### Question 1. Is what stands sound?

**Yes.** Nothing found that T5 would have to undo.

- **The crate graph matches the target, with the plan's two recorded corrections.** **[fact]** `cargo metadata
  --no-deps --offline`: `cartalith-civ` depends on climate, engine, erosion, hydrology, jsmath, noise, rng, terrain,
  urban, vault; `cartalith-render` on assets, civ, climate, engine, hydrology, io, jsmath, noise, spatial, terrain;
  `cartalith-godot` on both and on assets, climate, engine, gpu, hydrology, io, jsmath, knowledge, llm, noise, rng,
  spatial, terrain, trace, vault. The corrections are render needing civ and civ needing climate.
  `cartalith-app` does not exist yet and is already ranked (`layering.rs`, `RANKS`: render 7, app 8).
- **`ExportRiverSource`** is a three-method trait in `cartalith-render/src/export_raster_core.rs`, implemented for
  `WorldGen` in `cartalith-godot/src/export_raster.rs` and for the gate's and the tests' own worlds. **[fact]** It is
  the right border: after T5 the implementation moves to `WorldSession` with no change to the trait. **[judgement]**
- **`CivView` and `MilWorld`** (`cartalith-civ/src/pipeline/mil_world.rs`) are borrowed views, not state. **[fact]**
  One hazard for T5-b: **a second, different `CivView`** exists in `cartalith-godot/src/way_census.rs`. Two types with
  one name are a trap for a move by text. Name it in T5-b's brief; do not rename it in a moving step.
- **`RebuildInputs` does not exist.** **[fact]** `grep` finds no such type in the workspace; the rebuild's types are
  `CivRebuild`, `CivRebuilt` and `KeptCiv` in `cartalith_civ::pipeline`. A brief that names `RebuildInputs` names
  nothing.
- **`gate_world` holds copies of three `WorldGen` methods**, and says so: *"Where it is a method of `WorldGen`
  (`appearance_rebased`, `export_render_with`'s composition), a `cargo test` cannot call it and the lines are copied
  here; a change to those methods is not seen by a gate until this copy follows"*
  (`cartalith-render/src/gate_world.rs`), and `screen_grid` is *"a copy of"* `build_color_texture`'s loop. **[fact]**
  **Consequence for T5:** GT-export and GT-lod do not watch those three methods. T5-a1 rewrites `self.` in exactly
  them. Only GT-frame sees a slip there. They are also the first bodies worth lifting out (question 5): once they are
  free functions in `cartalith-render`, the copies go and the gates test the live code.
- **Wrappers kept in `lib.rs`.** `lib.rs` passes on about twenty `cartalith-render` modules under their old names
  (`pub(crate) use cartalith_render::{…}`), so bodies read as before. **[fact]** That is a border, not a debt; R4 may
  drop the passing-on when the bodies are thinned.
- **Leftover.** `cartalith-godot` still has a normal dependency on `cartalith-climate`; the only uses are
  `journey_bridge.rs` and one test file. **[fact]** (join 1 already noted it.) Not T5's concern.
- **Public surface.** Not counted by this review. Each step's README names what it made `pub`. T5 will widen it most:
  every field of `WorldSession` must be `pub`, because the `#[func]` bodies in the other crate read them. That is the
  price of the safe way, and acceptable while `cartalith-app` has one user. **[judgement]**

### Question 2. T5's order and cut

**The state, counted.** **[fact]** by `worldgen_census.py` (the tool of PREP) re-run today: `WorldGen` has **145
fields** (9 with a Godot type, 48 in a `Cell` or `RefCell`), **1 183 methods**, of which **873 `#[func]`** (356 `&mut
self`, 513 `&self`, 4 with none); 641 `#[func]`s name a field directly. Helpers: 310, of which 281 hold no Godot word.

By group **[estimate]** (my grouping of the fields; a method "names" a field when `self.<field>` stands in its body, a
lower bound, since a method reaching a field through a helper is not counted):

| Group | Fields | In `Cell`/`RefCell` | Methods naming it | of which `#[func]` | Files | Methods writing it |
|---|---|---|---|---|---|---|
| core world (`gw`, `gh`, `source`, `world`, `sea_level`, `seed`, …) | 23 | 0 | 278 | 148 | 38 | 36 |
| parameters and rules | 6 | 0 | 102 | 54 | 22 | 11 |
| civilisation and its tools | 15 | 0 | 281 | 165 | 36 | 73 |
| look settings | 21 | 6 | 63 | 46 | 7 | 25 |
| render caches | 22 | 21 | 51 | 29 | 6 | 17 |
| Godot handles | 9 | 7 | 13 | 12 | 2 | 4 |
| editors and undo | 19 | 1 | 302 | 206 | 32 | 138 |
| towns and markets | 14 | 13 | 31 | 13 | 2 | 16 |
| journeys | 6 | 0 | 26 | 19 | 4 | 10 |
| assets, knowledge, vault | 6 | 0 | 159 | 136 | 13 | 11 |
| project and export | 4 | 0 | 44 | 37 | 8 | 6 |

**Entanglement** (methods naming both groups): core with civilisation 124; core with editors 92; civilisation with
editors 82; core with parameters 60; parameters with civilisation 40. Towns and markets, and journeys, are nearly
closed in themselves. 472 of the 910 methods that name any field name a core, parameter or civilisation field. The
single most-named fields: `civ` 216 methods, `gw` 203, `gh` 172, `source` 125, `params` 99, `vault` 97.

**Finding 2.1: no T5 row moves the middle. [fact]** The rows T5-b, T5-c, T5-e and T5-d name 33 fields by their files.
The plan lists 21 that stay. **91 fields are named by no row**, among them every one in the list above, and the type
`WorldSource` that holds the world. `REFACTOR_PLAN.md` does not contain the word `WorldSource`. T5-a's row moves no
field at all ("skeleton" and four platform helpers).

What that does to the steps, by simulation **[estimate]** (a helper is free when it holds no Godot word, every field it
names is in the session, and every `WorldGen` method it calls is free too):

| | Plan as written: helpers free so far | With the middle in T5-a1: method bodies changed in the step | helpers free so far |
|---|---|---|---|
| T5-a | 3 | 614 | 131 (3 218 lines) |
| T5-b | 5 | 82 | 138 |
| T5-c | 17 | 291 | 187 |
| T5-e | 17 | 64 | 193 |
| T5-d | **21 (198 lines)** | 82 | **208 (5 295 lines)** |

The plan's own paragraph expects 194 free helpers. That number is only reached when the middle moves. So the middle
was meant to move; no row says when.

**Finding 2.2: T5-a becomes three steps. [judgement]**

- **T5-a0, the crate.** The row as written, minus the word "skeleton": the crate, the platform helpers, an **empty**
  `pub struct WorldSession {}` with `new()`, and the field `s: WorldSession` on `WorldGen`, set in `init`. Small, and
  it proves the layering test and the build recipe (the Android one too) accept the new crate.
- **T5-a1, the spine.** The 90 fields of the middle (the 91 minus `ef9`, see below), by script, replayable, with P-1's
  `self-prefix s` proof. The script takes a field list, so the step may land as two or three commits that each build
  (core, parameters and civilisation; then look and caches; then the rest), with the full gates on the last. Before
  it, five small types move so the fields can: `WorldSource`, `ValleyShadeTiming` and `LodCtxCache` from `lib.rs`,
  `RulesAge` with the Godot-free part of `rules_question.rs`, and the constants two start values read
  (`TERRITORY_ALPHA_DEFAULT` in `lib.rs`; `bake_bridge::ORIGIN_GENERATED`, which sits in a T5-d file). **[fact]** for
  where each type and constant stands; `WorldSource`'s whole `impl` was not read.
- **T5-a2, the helpers the spine frees** (131 by the simulation), as methods of `WorldSession`, text unchanged. Its
  own step because its proof is another: a move, not a prefix.

**Finding 2.3: the order b, c, e, d is right, with three corrections. [fact]** for each named use:

- `regen_turn.rs` (T5-c) names `regen_keep::{Flag, HeightLog, HeightOp}` (`use crate::regen_keep::{self as rk, Flag,
  HeightLog, HeightOp}`), and the plan moves `HeightLog` "and its kin" only at T5-d. A type in `cartalith-app` cannot
  name one still in `cartalith-godot`. Those three move at T5-c.
- `name_style_bridge.rs` (T5-b) calls `regen_keep::seat_now` and `regen_keep::GivenNames::note`, and names
  `label_bridge::Joined` (T5-c). They are uses in function bodies, so rule 6 of section 2 is enough: those helpers
  wait.
- `town_layout_bridge.rs` (T5-c) calls `town_water::setback_switches` (T5-d) and `urban_bridge::layout_dict`, which
  builds a Godot dictionary and stays for good. Rule 6 again; the plan already moves `urban_bridge::rules_pairs`.

**Finding 2.4: which fields cannot move, and why. [fact]**

- **Nine must stay:** `base` and the eight texture handles (`trait_textures`, `marker_textures`, `feature_textures`,
  `river_color_tex`, `river_water_mask_tex`, `shore_field_tex`, `river_field_tex`, `river_detail_tex`). They hold Godot
  objects.
- **Twelve the plan leaves because their type sits in a glue file. None of those types holds a Godot value**
  (the struct bodies of `WayUndo`, `WayUndoEntry`, `PromoteUndo`, `SphereRedo`, `SphereCache`, `KeptUser`,
  `RegenReport`, `JourneyCarry`, `JourneyPlanCache`, `JpRiverCache`, `StrokeIndex`, `MarketJob`, `BankJob` were
  scanned: no Godot word; types nested inside them were not followed). So they *can* move once the type is cut out.
  `ef9` (`ef9_bridge::Ef9Cache`) is a thirteenth of the same kind, which the plan's list misses.
- **What that split costs.** `clear_undo` names `undo`, `redo`, `ledger`, `anno_undo`, `way_undo`, `sphere_undo` and
  `sphere_redo`. After T5-c as planned, the first four are in the session and the last three are not. The regenerate
  hold (`regen_held: KeptUser`, 25 fields of user data) stays outside the session, so "regenerate keeps what the user
  made" can never be tested without Godot. This is decision D4: move the undo trio at T5-c and the regenerate hold at
  T5-d. The others (`sphere_cache`, the journey caches, the bank and market jobs, `ef9`) may stay; nothing is lost.
- **`vault` moves, with one thing to know.** Its type is `cartalith_vault::VaultSession`, free of Godot. But on
  Android the provider behind it is `vault_saf.rs`'s `SafVaultProvider`, which holds a Godot `Callable` and calls the
  shell (`self.dispatch.callv(…)`). So the session is not `Send` and will, on Android, call script from inside a
  vault method. That is safe under the plain-struct form (question 3). The census of PREP did not see it.

**Can each step be proved?** Yes, as far as reading goes: `tools/move_check` has the mode `self-prefix s` and prints
`unprefixed`, `two-places`, `othertype` and `value` lines. **[fact]** (the words stand in its source). It has never
run on 614 bodies. **[judgement]** Run it once on a throw-away branch before T5-a1's brief is written, with one
planted fault (one `self.gw` turned into `self.gh`) that must turn it red.

### Question 3. The form of `WorldSession`

**Advice: a plain struct, owned by `WorldGen` as the field `s`. Nothing around it.**

**Why this is safe, and simpler than the plan's words.**

- `WorldGen` already lives in gdext's own borrow cell. **[fact]** `godot-core-0.5.6/src/storage/single_threaded.rs`:
  `InstanceStorage` holds `user_instance: GdCell<T>`; `get()` and `get_mut()` borrow it and fail with a bind error
  when a `&mut` call is already running. So for every `#[func]`, "one writer or many readers" is already checked at
  the door. A `RefCell<WorldSession>` inside would check the same thing a second time, at 873 doors, and each check
  is a new place where a chain that compiles today panics tomorrow.
- With a plain field, `self.s.civ` and `self.way_undo` are separate paths, so the compiler goes on accepting what it
  accepts now, and refusing what it refuses now. **[fact]** of the language. That is what design §9.1 wants ("the
  compiler keeps refusing what it refuses today"); a wrapper would move those refusals to run time.
- `Deref` from `WorldGen` to the session (so that no body needs editing) was considered and **rejected**: a borrow
  through `Deref` takes the whole of `self`, and bodies that hold one field while writing another stop compiling.
  **[judgement]**
- Cost at run time: none. The field lies inside `WorldGen`'s own allocation; `self.s.x` is the same pointer and
  another offset. **[fact]** of the language.

**The real chains where a second borrow can happen** (all exist today; T5 changes none):

1. **Two threads, both with `&self`.** The shell runs `warm_render_caches(&self)` and `warm_open_caches(&self)` on a
   `Thread` (`engine_bridge.gd`: the first at the end of the generation and import workers, after the `&mut` call has
   returned; the second in the open-and-warm worker). Both fill `RefCell` caches. A `&self` call from the
   main thread during that time is let in by gdext: its cell counts shared borrows in a plain `UnsafeCell` state, with
   no atomics (`godot-cell-0.5.6/src/cell.rs`, `borrow`), and the main-thread check is compiled only under the
   "balanced" safeguards (`godot-ffi-0.5.6/src/binding/single_threaded.rs`, `ensure_main_thread`). **[fact]** Then two
   threads are inside one `RefCell`. Only the shell's "generating" flag prevents it. Whether that flag covers every
   caller was **not checked**: about 234 calls of `world_gen.<fn>(` stand in shell scripts outside `engine_bridge.gd`
   (50 of them `has_method`, 11 in comment lines). **[estimate]** This is decision D5. `bank_site.rs` says of its own warm call: *"it must
   never run while another thread may use it"*.
2. **The `&mut self` workers** (`generate`, `generate_sized`, `regenerate_sized`, `generate_world_structure`,
   `import_heightmap`, `region_new_world`, `landmark_run`, `landmark_refine_view`). gdext refuses every other caller
   while they run; the script gets nil. The code knows it (`progress_bridge.rs`: one open menu, 360 panics during one
   generation). **[fact]** T5 must not turn any of these into `&self` (rule 5): that would swap a refusal for chain 1.
3. **The vault on Android.** `vault_*` `#[func]` → `VaultSession` → `SafVaultProvider::call` → `Callable::callv` →
   `vault_saf_handler.gd::_saf_dispatch`. The dispatcher calls only the Android driver, never the engine. **[fact]**
   It is the only place where Rust calls script: no `#[signal]`, `emit` or `call_deferred` elsewhere. If that script
   ever called the engine, a `&mut` outer call would be refused (harmless), and a `&self` outer call would be let in.
   A one-line test that the dispatcher's file names neither `world_gen` nor `bridge.` keeps it so.
4. **One thread, one `RefCell`, borrowed twice.** 62 `borrow_mut()` and 49 `borrow()` sites, no `try_borrow`, and no
   function returns a guard. **[fact]** Today's chains work, and a move that keeps the text keeps them. Rule 4 keeps
   it so for new code.

**Background threads.** The crate's own threads (the bank and market jobs, the ef9 boost, the generation watch) and
`cartalith-render`'s (the tile worker, the export session) all take owned copies by `move`, checked by the compiler.
No `unsafe impl Send` or `Sync` exists in the Godot crate. **[fact]** None of them touches the session, and T5 gives
none of them a reason to.

**Start values. [fact]** `init` sets 17 fields to something other than zero, empty, false or none:

| Field | Start | Field | Start |
|---|---|---|---|
| `sea_level` | `0.42` | `river_field_width` | `Cell(1.0)` |
| `params` | `params::defaults()` | `river_width_max_cells` | `Cell(river_realism::W_MAX_CELLS)` = 1.0 |
| `route_join_ways` | `true` | `river_view_px` | `Cell(river_stroke::REF_VIEW_PX)` = (942.0, 603.0) |
| `snap_zoom` | `1.0` | `territory_opacity` | `TERRITORY_ALPHA_DEFAULT` = 82/255 |
| `lat_n` | `55.0` | `stages` | `pipeline_stage_graph(1)` |
| `lat_s` | `5.0` | `poi_next_id` | `1` |
| `quality` | `QualityTier::Quality` | `world_origin` | `Some(ORIGIN_GENERATED)` = `Some("gen")` |
| `look` | `render::LOOK_VIBRANT` = "Natural Vibrant" | `npr` | `session_npr()` |
| `color_space` | `Srgb` | | |

A `#[derive(Default)]` on `WorldSession`, or `..Default::default()` in `new()`, compiles and starts all 17 wrong. Some
would show at once (sea level 0); some would not (`poi_next_id` 0, `route_join_ways` false, `snap_zoom` 0). Hence rule
2. The library sessions that start in `init` (`TravelLibrary::new`, `AssetLibrarySession::new`, `BakeState::new`,
`KnowledgeState::new`) read no disk and no environment by their bodies **[fact]**, so `WorldSession::new()` can run in a plain test.

**Undo.** Nothing in the form changes it. The risk is the split of question 2 (finding 2.4), not the struct.

### Question 4. Proof

**What the gates see today. [fact] and [estimate] as marked.**

- GT-func's shape list calls 266 `WorldGen` functions, 179 of the 641 that name a field, and **none with `&mut
  self`**. **[fact]** by the census.
- Of the 356 `&mut self` functions, 299 are named in some probe script among 843, but **only 80 in one of the 22
  probes the gate runs**. **[estimate]** by word match; a probe that drives the UI reaches more through the shell, and
  no call log exists to say how much. 57 are named in no probe at all, among them the ten `colour_paint_layer_*`,
  `timeline_resync_apply`, `timeline_resync_undo`, `timeline_decide_undo`, `town_freeze_points`, `town_relay_apply`,
  `towns_relay_all`, `label_manager_delete`, `rules_answer`, `rules_answer_undo`, `paint_undo`, `route_discard`,
  `journey_set_plan`, `civ_seed_villages_undo`, `set_undo_budget_mb`.
- **The regenerate check is red and has been since RR-5.** The four `regenflow` cells of GT-frame compare saves, and
  the reference saves still carry the 34 parameter keys RR-5 removed. T3-c read the red by hand; T3-d did not run it.
  **[fact]** from those READMEs; not re-run. A red that is expected hides a red that is not.
- GT-save's app route (`_resavefix_probe.gd`) opens and re-saves committed fixtures. Its **build** mode, which makes
  the populated project through the real editing calls (a forced lake, a frozen town, an icon, a label, a legacy pin,
  a custom pin, a journey, a colour paint mark, a vault link, timeline events, a user timeline, an uncommitted sculpt),
  is not run by the gate. **[fact]**

**State-changing paths without a test, ranked by what the user could lose. [judgement]**

1. **Regenerate with user data** (`regenerate_sized`, `regen_take`, `regen_settle`, `release_world`,
   `absorb_with_cultures`): everything the user made on a world. The gate for it is the red one. `release_world`
   writes 24 fields, `absorb_with_cultures` 33: after T5 they write on both sides.
2. **Opening and saving a project** (`project_open` writes 28 fields, `load_save` 54, `project_save_with_documents`):
   covered for what the fixtures hold; not for a field the fixtures never fill.
3. **Undo and redo across kinds** (`ledger`, named by 41 methods in 10 files; split by T5-c). Probes exist
   (`_announdo_probe`, `_undogroup_probe`, `_redodock_probe`, `_paintundo_probe`, `_undofixes_probe`); none is in the
   gate.
4. **A second world or project in one run** (the resets): only a fault on the second one shows. `_newworld_sync_probe`
   and `_newproj_probe` are gated and cover part.
5. **Colour paint layers and the timeline resync**: no probe names them.

**The few tests that buy the most, in order.**

| | Test | Before | What it buys |
|---|---|---|---|
| PT-1 | `regenflow` green on T5's parent: record its saves anew on that commit (the 34 keys are gone by ruling), so that only its four cells change in the reference | T5-a1 | the regenerate gate works again; a red is a fault |
| PT-2 | Run `_resavefix_probe` in build mode on the parent and on every T5 step; compare the two `populated.ctl` member by member | T5-a1 | the editing calls with `&mut self` that the builder makes, and the whole save, checked for identity at every step. First run it twice on the parent: if two runs differ, say which members and compare the rest |
| PT-3 | The start-values test in `cartalith-app`, the 17 literals above, growing with each step | T5-a1 | a wrong start can no longer pass |
| PT-4 | Add the existing probes `_announdo_probe`, `_undogroup_probe`, `_regenkeep_cases_probe`, `_colourpaint_probe` and `_paintundo_probe` to the gate's list for T5. Run each on the parent first; one that is red there is recorded and left out, not mended inside T5 | T5-c | undo, keep and colour paint are watched while their state is split and moved |
| PT-5 | Extend the populated builder with what it lacks: a drawn road, a faction and a religion edit, a conflict, a name style, a landmark name, a colour paint layer, a rules answer | T4 | the save path sees every kind of user data before the save code moves |

PT-1 to PT-3 are small. PT-4 costs gate time, not code. PT-5 is real work and can wait for T4.

### Question 5. T5-2

**The size is half what the plan says. [fact]** The 873 `#[func]` bodies hold 13 202 lines of code; the 641 that name
a field hold **11 274**. The plan's "about 21 900 lines" counted the doc comment of each next function as part of the
body before it.

**How much is logic. [estimate]** Of those 11 274 lines: 935 (8 %) carry a Godot word, which is conversion; 1 491
(13 %) are braces and returns; 8 848 (78 %) are the rest, an upper bound on logic, since a line that shapes an answer
without a Godot word counts as logic. By size: 237 bodies have at most 3 such lines (355 lines in all); 177 have 4 to
10 (1 131); 175 have 11 to 40 (3 534); **52 have more than 40, and hold 3 828 lines, 43 % of all**. The thirty largest
hold a third: `project_open` 361, `project_save_with_documents` 204, `civ_trade_flows` 182, `build_color_texture` 160,
`jp_compute` 137, `export_geojson` 125, `town_debug_json` 105, `town_bank_census` 96, `load_save` 93 and so on down
to 52.

**By eye, 44 bodies drawn at random** (seed 20261230): **33 (75 %) already are "convert, call one thing, convert"**, or
one guard away from it (`sculpt_add_point_p`, `vault_reload_link`, `get_seed`, `civ_add_year`, `redo_labels`,
`poi_list`, `region_set`, `label_place_set` and their like); 5 (11 %) only shape an answer from a few fields
(`ns_world_state`, `civ_salt_access`, `set_finalized`, `reset_params`, `vault_landmark_entity_id`); **6 (14 %) hold
logic worth a session method** (`paint_commit`, `build_territory_texture`, `route_commit`, `slippy_export_tiles`,
`export_session_begin`, `river_pick`). **[fact]** for the sample, **[estimate]** for the whole.

**What the full T5-2 brings now. [judgement]** Every action callable from a Rust test, and a Godot crate that is
conversion only. Against that: 641 bodies rewritten by hand, with no tool that can prove a rewrite, each needing a
new test, when three in four have nothing to thin. The gain sits in about one body in seven.

**The smaller version, which I advise (decision D1).** Thin a body only when it earns it:

1. it changes user data and is not thin: project open, save and load; regenerate and keep; undo and redo; the commits
   of paint, routes and sculpt; journeys;
2. or it is a composition a gate copies today: `appearance_rebased`, `export_render_with`'s composition,
   `build_color_texture`'s loop (question 1). These go to `cartalith-render` as free functions, and `gate_world`'s
   copies are deleted;
3. or it is among the 52 with more than 40 lines of logic and something else needs to call it.

That is about 60 to 80 bodies and some 4 000 lines **[estimate]**, each with its test. The three of point 1 that
matter most (`project_open`, `project_save_with_documents`, `load_save`) belong in T4, not at the end: see question 6.
The rest stays as it is after T5, and stays correct.

### Question 6. T4, T6, M1: what in their rows is no longer true

**T4.**

- **Moving the `*Doc` structs alone does not make a save testable without Godot. [fact]** Under the safe way the
  logic stays in the `#[func]` bodies `project_open` (835 lines with its comments, names 36 fields, writes 28) and
  `project_save_with_documents`, in `cartalith-godot`. The row's purpose needs those two, and `load_save`, lifted into
  session methods in the same step. That is the best-paying piece of T5-2, and it lets GT-save's Rust half call the
  real path. It needs `vault` in the session, which finding 2.4 gives.
- "After T5-d" is right: `project_bridge.rs` names `landmark_bridge` (15 times), `travel_bridge` (12),
  `civ_tools_bridge` (8), `sculpt_bridge` (7), `paint_bridge` (7), `name_style_bridge` (4) and `town_layout_bridge`
  (3). **[fact]** It also names `civ_military_bridge`, `conflict_bridge` and `gen_watch`, which no step moves; the row
  already cuts the two `conflict_bridge` functions out.
- The symbols the row names all still exist where it says (`civ_from_project`, `region_export_zip`, `PoisDoc`,
  `ENGINE_OWNED_SLOTS`, `project_document_slots`). **[fact]**
- **`rules_question.rs` has no row in §4.1.** **[fact]** It is 549 lines with five Godot words, came after the table
  was written, and the spine needs its type `RulesAge`.

**T6.**

- **The document map as push adds a silent fault** (decision D2). Today `app.gd::_project_documents` collects the
  seven shell-owned documents at save time, on top of `bridge.project_engine_built_documents()`. **[fact]** Design
  §8.2 replaces that with each owner calling `project_set_document(slot, text)` when its content changes. A missed
  call saves an old document without an error, and GT-save's fixture route does not go through the shell, so no gate
  would see it. **[judgement]** Keep the pull; put the slot list in Rust (FU-05, at T4).
- **Auto-populate in Rust is a second path** (decision D3). `auto_populate.gd` is 169 lines that call the workspace's
  own handlers (`_populate_world_now`, `_generate_roads`, `_lm_run`, `_regenerate_labels`), and `_lm_run` starts a
  thread. **[fact]** A `WorldSession::auto_populate` would call the engine directly and would have to be kept equal
  to those handlers by hand. Ruling LC item 74 approved T6 as designed, so this is the owner's to change.
- **The part of T6 with a safety value** is the one the row does not name: the direct `world_gen` calls from shell
  scripts go through `EngineBridge`, which knows whether a generation runs (chain 1 of question 3). **[judgement]**
- FU-03 and FU-04: both sides still exist (`new_world_dialog.gd::plates_for_km` and
  `cartalith_engine::plates::plates_for_km`; `colour_paint_tool.gd::_simplify_keep` and
  `cartalith_spatial::stroke_simplify::simplify_keep`). **[fact]** The arm64 condition stands.

**M1.**

- **`lod_bridge::appearance_fingerprint` is now in `cartalith-render`, which does not depend on `cartalith-rng`.**
  **[fact]** §4.7's table says "yes" in that column, true when the file was in the Godot crate. Merging it now adds a
  dependency of render on rng, to be written into `Cargo.toml` and the target graph, or the site stays. The same holds
  for `gate_world::fnv`.
- `cartalith_rng::hash` does not exist yet (`cartalith-rng/src` is one `lib.rs` with no `fnv`). **[fact]** M1 makes it.
- The other sites stand where the table says, in `cartalith-civ`, `cartalith-terrain` and the Godot crate. **[fact]**
  by `grep`; the folds themselves were not read again.

### Question 7. Speed

**What the release profile has. [fact]** `cartalith-native/Cargo.toml`: `[profile.release] lto = "fat",
codegen-units = 1`. The dev profile has `opt-level = 1` and no LTO; `android-dev` inherits it. The APK recipe builds
`--release`.

**So there is no setting left to turn on. [judgement]** With fat LTO and one codegen unit the whole program is one
unit, and the optimiser may inline across any crate border. The 1.3 % on map tiles and the 1 % on export (the READMEs
of T3-b, join 1 and T3-d; not measured here) are therefore not "inlining is impossible" but "the optimiser now
decides differently": functions meet in another order and code lies elsewhere in memory. That fits what was seen:
six `#[inline]` hints did not remove it, and a plain copy of the parent measured 0.0 %.

**The rule that cures the class, for R3 to measure:**

- **Design rule (rule 10 of section 2): a hot loop lives whole in one crate.** A border is crossed with a slice or a
  whole grid, never once per cell or pixel. Where a per-cell function must be called from another crate, it is
  generic or marked `#[inline]`, and the step says so. No blanket `#[inline]`, and never `#[inline(always)]` as a
  first try. This is also what keeps the dev and Android-dev builds usable, where no LTO helps: T2-c's debug wash loop
  was slow until its hint.
- **One build measure worth a trial in R3: profile-guided optimisation** of the release library, with the GT-time
  workloads as the profile. It answers exactly the "decides differently" class. It costs a two-pass build recipe, and
  whether it carries to the Android build was **not checked**. Measure before adopting; it is not for R2.

**Does T5 risk more? Little. [judgement]** The safe way moves state and cold helpers. `self.s.x` costs nothing
(question 3). The exceptions are small accessors called per cell from drawing loops; rule 10 covers them, and GT-time
stays in the gate list of T5-a1 and T5-a2. T5-2 would add one call per `#[func]`, which is cold.

### Question 8. The three likeliest ways the rest of R2 breaks the app with every gate green

1. **A reset or a start value lost between the two structs. [judgement]** After T5, "clear the world", "clear undo"
   and "close the project" each write fields on both sides (`release_world` 24 fields, `clear_undo` 7, with three of
   them staying outside as planned). A field forgotten on one side leaves old data in a new world: a stale undo step
   applied to another world's roads, a pin of the last project. Every gate starts from a fresh process and one
   world, so none sees it. **Guard:** rules 2, 3 and 7; decision D4; PT-3; and one probe that makes a world, edits,
   makes a second world and saves, with the save compared to one made from a fresh start.
2. **A state-changing call that no gate reaches, behind proof that passes on nothing. [judgement]** 276 of the 356
   `&mut self` functions are named in no gated probe (by word match), the regenerate gate is red by habit, three
   methods the gates "cover" are covered as copies, and about 51 tests read source text that the rewrite changes. P-1
   proves the text of a move, not that the gates would have seen a wrong one. **Guard:** PT-1, PT-2, PT-4; rule 8;
   the planted fault before T5-a1.
3. **T6 saving an old or missing shell document. [judgement]** If the document map becomes push, or auto-populate
   gets a second path, the shell and the engine can disagree about what is current, and the save writes the engine's
   view. GT-save does not pass through the shell; GT-frame compares pictures, not the seven documents. **Guard:**
   decisions D2 and D3; and if push is chosen all the same, a probe that edits each of the seven kinds, saves, and
   reads each document back out of the file.

---

## 4. Corrected text for the plan, ready to paste

Each block replaces the named text in `REFACTOR_PLAN.md`. Counts are today's, at `a5a7188a5`; a builder derives them
again at its own parent. The column for who builds and who checks is left to the plan's keeper: this report names
no one for it.

**§3.5, the order line** (replaces "FR-2. T5-a, T5-b, T5-c, T5-e, T5-d, **then T4**."):

```
FR-2. PT-1, PT-2, PT-3. T5-a0, T5-a1, T5-a2. PT-4. T5-b, T5-c, T5-e, T5-d, PT-5, **then T4**.
```

**§3.5, new rows before T5** (above the row T5-a):

```
| PT-1 | **The regenerate check green again** (FR-2): the four `regenflow` cells of GT-frame have been red since RR-5, because the reference saves carry the 34 removed parameter keys. Record those saves anew on T5's parent, so that only those four cells of the reference change; say so in the evidence. From here a red `regenflow` is a fault | `tools/`, the GUI reference | set at launch | GT-frame, all cells green on the parent |
| PT-2 | **The populated project, built on both sides** (FR-2): `_resavefix_probe.gd` in build mode, on the parent and on every T5 step, the two `populated.ctl` compared member by member. First twice on the parent: members that differ between two runs of one commit are named and left out | `tools/rr_gates.py` | set at launch | its own run on the parent |
| PT-3 | **The start values, written down** (FR-2 §3, question 3): the 17 fields `init` starts at something other than zero, empty, false or none, as literals, in one test of `cartalith-app` that T5-a1 to T5-d extend | `cartalith-app` | with T5-a0 | the test |
| PT-4 | **Undo, keep and colour paint in the gate while T5 runs** (FR-2): `_announdo_probe`, `_undogroup_probe`, `_regenkeep_cases_probe`, `_colourpaint_probe`, `_paintundo_probe` join the gated probes. Each runs on the parent first; one that is red there is recorded and left out, not mended in T5 | `tools/run_probe.py` | set at launch | GT-frame |
| PT-5 | **The populated project holds every kind of user data** (FR-2): the builder gains a drawn road, a faction and a religion edit, a conflict, a name style, a landmark name, a colour paint layer and a rules answer | the probe | set at launch | GT-save |
```

**§3.5, the row T5-a** (replaced by three rows):

```
| T5-a0 | New crate `cartalith-app`: the platform helpers (`volume_free_bytes`, `process_resident_bytes_impl`, `preview_world_params`, `preview_checked`, `PreviewArg`, the `PREVIEW_*` constants, `parse_vm_rss_kb`), an empty `pub struct WorldSession` with `new()`, and the field `s: WorldSession` on `WorldGen`, set in `init`. **`WorldSession` is a plain struct owned by `WorldGen`: no `RefCell`, `Rc`, `Arc`, `Mutex` or `Box` around it, and no `Default`** (FR-2). PT-3's test starts here | §4.1 | as T5-a's row | GT-layer; GT-func; GT-frame; the Android build recipe accepts the crate |
| T5-a1 | **The spine** (FR-2 finding 2.1: 91 fields were named by no row). Into `WorldSession`, under their names, by a script that is committed and can be run again: the world (`gw`, `gh`, `map_width_km`, `sea_level`, `source`, `world`, `seed`, `lat_n`, `lat_s`, `stages`, …), the parameters and rules, `civ` and its slots, the look settings, the caches without a Godot type, `vault`, the pins, the conflicts, the project fields: every field no later row names and that does not stay, 90 today. First the types they need: `WorldSource`, `ValleyShadeTiming`, `LodCtxCache` from `lib.rs`; `RulesAge` with the Godot-free part of `rules_question.rs`; the constants `TERRITORY_ALPHA_DEFAULT` and `ORIGIN_GENERATED`. About 614 method bodies change `self.` to `self.s.`. The script takes a field list, so the step may be two or three commits that each build; the gates run on the last. **No other branch edits `cartalith-godot/src` while it runs.** Before the brief: P-1's `self-prefix s` once on a throw-away branch, with one planted fault that must turn it red | `lib.rs` and every file with an `impl WorldGen` | as T5-a's row | P-1 `self-prefix s` with every `two-places`, `value`, `othertype`, `unprefixed` line explained; 48 `Cell`/`RefCell` fields before and after; PT-2; PT-3; GT-frame (all cells); GT-func; GT-save; GT-world; GT-export; GT-lod; GT-time |
| T5-a2 | The helpers the spine frees (131 today), as methods of `WorldSession`, text unchanged. A helper moves only when everything it names is in `cartalith-app`; the others wait for their step | as T5-a1 | as T5-a's row | P-1 (a move); GT-layer ceilings lowered; GT-frame; GT-func; GT-time |
```

**§3.5, the rows T5-b to T5-d** (the "What" cell of each gains the sentence shown; the rest stands):

```
T5-b, add: "The helpers of `name_style_bridge` that call `regen_keep::seat_now`, `regen_keep::GivenNames` or name `label_bridge::Joined` wait for T5-c and T5-d. A second, different `CivView` stands in `way_census.rs`: do not confuse or rename it here."

T5-c, add: "Also `Flag`, `HeightLog` and `HeightOp` from `regen_keep.rs`, which `regen_turn` names (they were in T5-d's row). Also, by Ruling <D4>, the types `WayUndo`, `WayUndoEntry`, `PromoteUndo` and `SphereRedo` and their fields `way_undo`, `sphere_undo`, `sphere_redo`, so that all undo state moves in one step; `clear_undo` then names one side only. The helpers that call `town_water::setback_switches` wait for T5-d."

T5-d, replace "Also `HeightLog` and its kin from `regen_keep.rs`" by: "Also the rest of `regen_keep.rs`, and, by Ruling <D4>, `KeptUser` and `RegenReport` with their fields `regen_held` and `regen_report`."
```

**§3.5, the paragraph "How T5-a to T5-e run: the safe way"** (replaces it whole):

```
**How T5-a0 to T5-e run: the safe way** (Ruling LC item 50; PREP-F §1.3, target B; corrected by FR-2). `WorldSession`
is a plain struct, the field `s` of `WorldGen`, with nothing around it: gdext's own cell already guards every `#[func]`
call, and a second guard would only add run-time panics. Each step moves the state types as they are, then the
fields into `WorldSession` under their present names (they are `pub`: the bodies in the other crate read them), then
the helpers that have become free (208 in all by FR-2's simulation, 21 if the spine is left out) as its methods, text
unchanged. The bodies of the 873 `#[func]`s stay in `cartalith-godot` and change only `self.` to `self.s.`; P-1 proves
it. A `#[func]` keeps its receiver. Nine fields stay on `WorldGen` because they hold a Godot object (`base` and the
eight texture handles). Eight more stay because their type is in a glue file and moving it buys little: `sphere_cache`,
`journey_carry`, `journey_plans`, `jp_river_cache`, `bank_index_cache`, `bank_job`, `market_job`, `ef9`; with Ruling
<D4> unanswered, also `way_undo`, `sphere_undo`, `sphere_redo`, `regen_held` and `regen_report`. `vault` moves; on
Android its provider calls the shell (`vault_saf.rs`), so the session is not `Send` and no thread is ever given it.
Never `self.s = WorldSession::new()`: the session holds fields with the app's, the project's and the world's
lifetime. Where §4 says that a method or "session code" goes to app, read it this way until T5-2.
```

**§2, the bullet "T5's start values"** (replaces it whole):

```
- **T5's start values.** No Rust test can make a `WorldGen`: gdext gives `Base` no public constructor. So: (1) every
  `value`, `two-places`, `othertype` and `unprefixed` line P-1 prints is explained in the step's list, and an honest
  move prints none; (2) a field that has moved starts in `WorldSession::new()`, which names **every** field: no
  `#[derive(Default)]`, no `impl Default`, no `..Default::default()`; (3) one test in `cartalith-app` (PT-3) compares
  the fields with values written down from the parent's `init` **as literals**, never as the constant under test.
  The 17 that are not zero, empty, false or none: `sea_level` 0.42, `params` `params::defaults()`, `route_join_ways`
  true, `snap_zoom` 1.0, `lat_n` 55.0, `lat_s` 5.0, `quality` Quality, `look` "Natural Vibrant", `npr`
  `session_npr()`, `color_space` Srgb, `river_field_width` 1.0, `river_width_max_cells` 1.0, `river_view_px`
  (942.0, 603.0), `territory_opacity` 82/255, `stages` `pipeline_stage_graph(1)`, `poi_next_id` 1, `world_origin`
  `Some("gen")`. T5-a1 to T5-d each add their fields; (4) GT-frame.
```

**§3.5, the row T4** (the "What" cell):

```
Save documents to `cartalith_app::project`: `project_bridge`'s `*Doc` structs, `civ_from_project`, `geology_save`, `substrate`, `legacy_import`, `world_art`, `region_export_zip`; FU-05: one slot list, in Rust, read by the shell (the shell goes on collecting its seven documents at save time). **And the three bodies that hold the save logic become session methods, each with a test that needs no Godot: `project_open`, `project_save_with_documents`, `load_save`** (FR-2: the structs alone leave the logic in `cartalith-godot`). GT-save's Rust half then calls those methods. **After T5-d and PT-5:** `project_bridge` names the editors that T5-b to T5-d move. First cut `conflict_bridge::{anchor_key, anchor_from_key}` out of the glue. The slot list names `poi_bridge::PoisDoc` too
```

**§3.5, the row T6** (the "What" cell; the two struck parts wait for Rulings <D2> and <D3>):

```
The shell reaches the engine through `EngineBridge` only: the direct `world_gen.<fn>(` calls in shell scripts (about 175 without the `has_method` checks and comment lines, FR-2) go through it, so that one place knows a generation is running. FU-03 and FU-04 moves, now identity by FX-15 and FX-15b'. The paint tool switches to `simplify_keep` only after FX-15d's leg D has run on an arm64 device (OG-9). **Not built unless the owner rules otherwise (FR-2, decisions D2 and D3):** the project document map as push (`project_set_document` on every change), and auto-populate as a `WorldSession` method
```

**§3.5, the row M1**, add to the "What" cell:

```
`lod_bridge::appearance_fingerprint` and `gate_world::fnv` stand in `cartalith-render` since T3, which has no dependency on `cartalith-rng`: merging them adds that edge to `Cargo.toml` and `CRATE_GRAPH_TARGET.md`, or they stay. `cartalith_rng::hash` is made by this step
```

**§3.5, the row T5-2** (the "What" cell; this is the advised small version, for Ruling <D1>):

```
**The designed split, where it pays** (owner, Ruling LC item 50: "Safe first, the full design later"; sized by FR-2). The 641 `#[func]` bodies that name a field hold about 11 300 lines of code (not 21 900: that count took in comments), and about three in four are already "convert, call one thing, convert". A body is thinned only when (1) it changes user data and is not thin: regenerate and keep, undo and redo, the commits of paint, routes and sculpt, journeys (project open, save and load are done in T4); or (2) a gate copies it today: `appearance_rebased`, `export_render_with`'s composition and `build_color_texture`'s loop go to `cartalith-render` as free functions and `gate_world`'s copies are deleted; or (3) it has more than 40 lines of logic and another caller needs it. About 60 to 80 bodies. **A body is thinned only together with a test that calls the session method**, one group at a time. The others stay as T5 left them
```

**§4.1, a new row in the file table:**

```
| `rules_question.rs` | the Godot-free part (`RulesAge`, `BOXES`, `WITNESSES`, the ageing rules) to `cartalith-app` at T5-a1; the `#[func]`s stay | T5-a1 |
```

**§4.7, the table row `lod_bridge::appearance_fingerprint`**, the column "Crate depends on `cartalith-rng`?":

```
no (`cartalith-render` since T3) | merge only with the new edge declared; else stays
```

---

## 5. How the counts were made

All from `C:/cw/pile/cartalith-native` at `a5a7188a5`. The scripts of this review were kept outside the repository
and are not committed; each rule is given so it can be written again in a few lines.

- **The base census:** `python -I docs/evidence/refactor-r2-prep-2026-12-23/tools/worldgen_census.py
  crates/cartalith-godot/src godot-project/_func_shape_list.txt godot-project`. Gives 145 fields, 1 183 methods,
  873 `#[func]`, 641 naming a field, 310 helpers, the 21 staying fields, 208 free helpers under target B.
- **Groups and entanglement:** the same walk over every `impl WorldGen` block; a method names a field when
  `self.<field>` not followed by `(` stands in its body with comments removed; it writes it when that is followed by
  an assignment or a `&mut` use. The groups are my own sorting of the 145 names.
- **The step simulation:** the field sets of the rows are taken from the files each row names (T5-b: `civ_tools`,
  `landmark_store`, `landmark_user_names`, `landmark_kind_overrides`, `landmark_error`, `landmark_refine_error`,
  `name_styles`; T5-c: `sculpt`, `icons`, `paint`, `labels`, `infra`, `undo`, `redo`, `ledger`, `anno_undo`,
  `town_layouts`, `town_rev`, `town_relaying`; T5-e: `asset_pack`, `asset_library`, `asset_store`, `pack_epoch`,
  `knowledge`; T5-d: `travel_library`, `bake`, `bake_land`, `urban_rules`, `stretch_choices`, `town_water_cache`,
  `height_log`, `route_join_ways`, `snap_zoom`). A helper is free when it has no Godot word, names only moved
  fields, and calls only free methods; repeated until nothing changes. "Bodies changed" counts methods naming a field
  of the step.
- **Body sizes (question 5):** each `#[func]` body from its opening brace to its own closing brace, comments and
  blank lines dropped; a line is "conversion" when it holds a Godot word (`GString`, `VarDictionary`, `Variant`,
  `Packed…Array`, `Gd<`, `vdict!`, `varray!`, `to_variant`, `StringName`, `Callable`, `base()`), "brace" when it is
  only brackets or a bare `return`, else "other". The sample: Python's `random.Random(20261230).sample` over the 641,
  44 drawn, each read.
- **Coverage (question 4):** a `&mut self` function is "named in a probe" when its name stands as a word in a
  `_*_probe.gd`; "gated" when that probe is in `tools/run_probe.py`'s `PROBES` or run by `tools/rr_gates.py`.
- **Crate graph:** `cargo metadata --no-deps --offline --format-version 1`.
- **gdext:** the sources of `godot-core`, `godot-cell` and `godot-ffi` 0.5.6 in the cargo registry of this machine, at
  the files named in question 3.

---

## 6. Not verified

- **Nothing was run.** No build, test, gate, probe or timing. Every "green", "red" and percentage is an evidence
  folder's word. That `regenflow` is red today, and for the reason given, is from the READMEs of T3-c and T3-d.
- **P-1's `self-prefix s` mode** was seen in the tool's source, not run. That it scales to 614 bodies is unproved.
- **The simulation is a word match.** The numbers of free helpers and changed bodies are estimates; a macro, a field
  reached through a helper, or a local named like a field can move them. The builder derives them again.
- **`WorldSource`'s whole `impl`** and the types nested inside the twelve glue types were not read; that they are free
  of Godot rests on the struct bodies and on one doc comment.
- **The two-thread chain (question 3, chain 1) was not provoked**, and the 234 direct shell calls were not sorted into
  guarded and unguarded. Whether a worker path can reach the vault's Android provider was not traced past
  `snapshot_on_disk`, which reads the desktop provider only.
- **Whether the five probes of PT-4 are green today**, and whether `_resavefix_probe` in build mode writes the same
  file twice, are unknown. PT-2 and PT-4 start by finding out.
- **Coverage through the UI.** Gated probes that click through the shell reach more `&mut self` functions than the 80
  whose names stand in their scripts. No call log exists to count them.
- **Speed.** No timing was taken. Profile-guided optimisation is a candidate to measure, not a finding; its use on
  the Android build was not looked into.
- **Not read:** the evidence READMEs of T2-b, T3-0, T3-a, T3-b and S1-a2 (their plan rows only), RR-5's README in
  full, `rr_gates.py` beyond its save route, the bodies of the FNV sites, and `MISTAKES.md` beyond its trigger index.
- **Public surface widened by T2 and T3** was not counted.

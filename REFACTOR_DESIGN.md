# Refactor design (R0 similarity judgement and R1 design)

> **Design reasoning, not the plan.** The plan of record is `REFACTOR_PLAN.md` (2026-12-21); it supersedes this document's step list, order, models and gates.

Written 2026-12-21 by the R0/R1 architect run (`CODEBASE_REFACTOR_PROPOSAL.md` §6.2 item 3). Code was read at the
frozen baseline worktree `C:/cw/r0` (detached at main `926d06b9`). Inputs: the R0 census in
`cartalith-native/docs/evidence/refactor-r0-2026-12-21/` and its `baseline/README.md`.
This document defines; it does not track (status goes to `cartalith-native/docs/STATUS.md`). It changes no code.
Companion: `CRATE_GRAPH_TARGET.md`.

**How to read a claim.** Each claim carries its source: **[code]** = I opened the symbol in `C:/cw/r0`;
**[census]** = taken from the named census file and not re-opened; **[baseline]** = `baseline/README.md`;
**[judgement]** = my reading, labelled. Section 11 lists what I did not read. Symbols are named, not line numbers.

---

## 0. One-page summary

**Strategy: both, and no rewrite.** Three subsystem restructurings carry most of the value, and a short list of
targeted merges removes the real duplicates. Of the families I opened, most "similar" code is correctly separate
(parity-bound against the JS reference, or a different algorithm that shares only a name), so the design merges
little and moves a lot.

**How much of the census this judges.** The four similarity files hold 54 families. 16 verdicts rest on code I
opened (several only in part), 25 on the census's own evidence, and 13 have no verdict beyond a default rule: merge only what a
step-time diff shows identical, otherwise leave (§4.1, §5.1, §6, §11).

**Phases, in order.**

| Phase | What | Rule |
|---|---|---|
| R2-0 | gate harnesses (§2.2), test-only | lands first, so every later claim is measured |
| **R1.5** | **pre-refactor fixes** (§3; Ruling LC, owner, 2026-12-21) | each fix is its own small, verified commit; behaviour changes live here; realism decides the simulated map, and the baseline may move for it |
| re-record | every baseline of `baseline/README.md` re-run on the fixed tree | that tree is R2's identity reference |
| R2 | structural steps (§8) | a structural step never changes behaviour, except the few named class-2 fixes where the fix is the unification itself |
| R3, R4 | optimise, close out | as the proposal; timings on the PC only for now (Ruling LC item 6) |

**R1.5 in one table** (detail in §3).

| Class | Items |
|---|---|
| 1. Fix before R2: defects (11) | clippy unblock (the `city_states` loop is not infinite; the fix is identity-preserving); population sort tiebreak; the export presets exclude probes and `tools/`; civ's second `consolidate()` call; `#[func]` bodies that can panic; the proposal's stale digest; regenerate keeps the user's icons, labels, infrastructure and paint; dependency advisories; `js_hypot`/`js_exp` on parity-bound paths; the save re-save gate; three GUI probes that are red on the baseline itself |
| 1. Fix before R2: realism (6) | temperature before the glacial pass on the `geology_processes` path (c4); the civilisation layer reads the rock column (a4); uplift patterned on the belt (a3); sea-level estimates, measured first (c1, c2); coast distance wraps on a wrapped world (a6, and the function's other callers); travel cost wraps |
| 2. Fix inside an R2 step, because the fix is the unification (7) | `sample_bridge::bil_c` wrap edge; shell sRGB threshold; `plates_for_km`; `overlay_adjust.gd`; the two document-slot lists; dead code and unreferenced `#[func]`s; `#[path]`-included sources |
| 3. Owner choice first (9 lines, §10) | the river network is fixed before the erosion passes reshape the terrain (b2); a closing climate refresh (b3: it touches the parked lake-loss row and costs time); the coast hold at river mouths (b4: it narrows Ruling IH); the rock-blind relief outside the belt zones (a1, a2: belongs with parked belt rows); "re-populate" on old saves after a4; one thousands separator; the two new crates; deleting 14 unreferenced `#[func]`s; two conditional tie-breaks |
| Not fixed, with reasons (§3.5) | a5, b1, b5, b6, c3, c5; the flood raises (one ULP against `1e-6`) |

**The three restructurings.**

1. **Thin Godot layer.** `cartalith-godot` holds about 56 000 lines of Godot-free product logic and 28 500 mixed
   [census: `census_godot_small.md`]. Target: `params` goes to `cartalith-engine`; the civilisation driver
   (`compute_civilisation`, `CivData`) goes to `cartalith-civ`; render and export go to a new `cartalith-render`;
   the session state, save documents, undo, knowledge and asset glue go to a new `cartalith-app`. What stays in
   `cartalith-godot` is `#[func]` forwarding and Variant conversion.
2. **`cartalith-civ/src/lib.rs`** (31 675 lines, about 9 000 of them the journey planner [census]) is split into
   modules by pure moves with re-exports.
3. **`generate_terrain_inner`** is one 1 440-line function [code]. It becomes named stage functions in the same
   order with the same statements, plus a stage graph that a test pins (Ruling KL). No stage moves in R2: the
   re-orderings and refreshes realism asks for land in R1.5.

**The similarity verdicts in one table** (detail in §4 to §6).

| Verdict | Families |
|---|---|
| Same system, merge (exact or proven-equal bodies) | D8 distance table (erosion = hydrology) [code]; `bil_c` (terrain = climate, text-identical) [code]; `box_h`/`box_v` (terrain lib = render: same per-row and per-column float order) [code]; the JS min-heap (erosion, civ f32, civ f64 [code]; urban [census]); the sRGB EOTF (render = print gamut) [code]; `world_structure_derived` vs `apply_world_structure_derivation` [census]; FNV-1a 64 production copies; shell exact-duplicate groups [census]; class-A dead code [census] |
| Same system, real-reason difference: one core, the difference as a parameter | JS heap priority and value types; the road step cost restated outside `road_dijkstra_multi`; `adjust::eotf` as an odd-symmetric wrapper |
| Correctly separate: do not merge | the priority floods (17 rows: three different pop orders, 4- vs 8-neighbour, different stop rules); `build_travel_cost` vs `slope_at`; the two chamfers (truncated `1.4142`, golden-pinned, vs `SQRT_2`); `civ_rdp_simplify` vs `geom::simplify`; `town_freeze::centroid` vs `poly_centroid`; `terrain::analysis::box_h` (different edge rule); the two Chaikins (f32 vs f64); the segment-distance and `slope_at` helpers (differ in text and last bit); the two sampler conventions; the three undo mechanisms; the GPU crate's CPU mirrors |
| Accidental difference that changes output: a fix, classified in §3 | `sample_bridge::bil_c` wrap edge; population sorts with no tiebreak; sRGB threshold 0.03928 vs 0.04045; thousands separators (an owner choice) |

**Causal order (Ruling KL).** Read at the code: b3 and b4 are real; a4 is real; a1 and a2 are real only outside
the causal belt's drawn zones; c4 is real only on the `geology_processes` path; c3 is not a defect of the
finished world. From the census: a3, a6, b2, c1, c2. Six realism fixes are scheduled (RX-03 to RX-08), two wait
for an owner line (RX-01, RX-02), and b2 and a1/a2 are owner choices. Then the stage graph is recorded and R2
moves no stage.

**Gates.** Four gates of the proposal's §5 do not exist as code today and land first (R2-0): the §7p switch dump,
a per-field world digest (today's digests read the height field and five terrain arrays only [code]), a save
open/re-save check, and a `#[func]` return-shape dump.

**Step order (§8.4).** R2-0 gates; R1.5 fixes; re-record; then exact-duplicate sweep, `params` to engine, the
dev-dependency cycle and layering test, civ `lib.rs` split, civ driver to civ, render crate, stage functions, JS
heap and road step, app session and save documents, shell orchestration, shell duplicates, small merges. Fable
reviews after the first R2 step, after the render crate, and at R4.

**Missing information that could change this design:** the rest of the GUI baseline run (three probes are red on
the baseline already, FX-12), and the bodies I did not open (§11).

---

## 1. Strategy statement

**Targeted refactoring and subsystem restructuring, both; no rewrite, no new abstraction layers** [judgement].

- **Why not targeted only.** The cost a contributor pays daily is structural: a change to render, export, save
  documents or the civilisation driver recompiles and links the gdext cdylib, and cannot be tested without it.
  `device_stage_bench`, `fh_r2_baseline` and `g1_baseline` live in `cartalith-godot` only because
  `compute_civilisation` does [code: `compute_civilisation` is a private free function in
  `cartalith-godot/src/lib.rs`]. `coast_detail.rs` includes `src/params.rs` by `#[path]` for the same reason
  [code].
- **Why not restructuring only.** A handful of exact duplicates are free to remove and prove the gates before the
  large moves.
- **Why no rewrite.** The JS goldens and the recorded digests are the product's proof. Every R2 step is a move or
  an extraction that keeps statements, float operation order and RNG stream ownership.
- **`ponytail` applied.** A shared core is proposed only where at least two production callers run the same
  statements today. Where one caller is parity-bound and another is free, they stay apart. Two new crates, not
  five. No trait is introduced where a function parameter carries the difference.
- **Fixes are not parked.** Per the owner's 2026-12-21 instruction, every finding is classified in §3 and
  scheduled; nothing is left as an open list.

**What would change the strategy.** If the per-field digest harness (G0-b) shows run-to-run instability in any
field, that is fixed in R1.5 before any R2 step. If the lod_worker baseline shows the render move costs frame
time (it should not: `lto = "fat"`, `codegen-units = 1` in `[profile.release]` [code: workspace `Cargo.toml`]),
the render crate boundary is redrawn.

---

## 2. Gates (confirms and amends proposal §5)

### 2.1 What the existing digests cover [code]

| Harness | Reads | Does not read |
|---|---|---|
| `device_stage_bench` (`cartalith-godot/src/device_stage_bench.rs`), `terrain=` | `ws.field`, `ws.temperature`, `ws.rainfall`, `ws.flow_discharge`, `ws.river_mask` | `river_floor`, channels, stream order, the substrate grids (`crust_field`, `boundary_type`, `shear_field`, `age_field`), the geology column, sea level, every other `WorldState` member |
| the same, `civ=` | `Debug` of every settlement and way | territory, provinces, sea routes, road edges, trade, timeline, roster, belief, water bodies |
| `coast_detail` (`cartalith-godot/tests/coast_detail.rs`), `digest` | `ws.field` only | everything else |
| `fh_r2_baseline` | roster, relations, belief, top-three urban layouts on 20 worlds at grid 384 | terrain |
| `g1_baseline` | governments and manpower on the same 20 worlds | terrain |

A refactor step that moved `river_floor`, the rock column or territory would pass every digest that exists.
`MISTAKES.md`, "Write a digest that answers": the consumer must read exactly what the digest covers.

### 2.2 R2-0: harnesses that land first (test-only code, no product behaviour)

| Id | Harness | What it is | Why first |
|---|---|---|---|
| G0-a | `switch_dump` | the scratch test kept as `baseline/switch_dump_test.rs.txt`, landed as an ignored test in `cartalith-godot/tests/` (it moves with `params` at step T1) | no test pins the value of every field of `params::defaults()` and `WorldParams::defaults()` [baseline §6] |
| G0-b | `world_field_digest` | an ignored test: one FNV-1a per `WorldState` member and per `CivData` member over a fixed matrix: parity defaults (`WorldParams::defaults`) at a small grid; app defaults at `region800`, `region3200`, `world40k` (seeds 12345 and 71077345); the GPU arm at `region800`. Run as three separate processes that must agree | §2.1; three processes is also the cheap test for `HashMap` iteration order reaching output (civ F9, unverified by the census) |
| G0-c | stage trace | a feature-gated hook (`stage-trace`) at each stage boundary of `generate_terrain_inner` recording one FNV per tracked field. It is the one R2-0 item that edits product source: the hook calls compile to nothing without the feature, and **no `Cargo.toml` in the workspace may enable the feature** (cargo unifies features across a `--workspace` build, which would put the hook into the timing and digest runs); the trace test is run with `--features stage-trace` on its own | localises a moved digest to the stage that moved it; produces the measured writes table of §7 |
| G0-d | save re-save | fixtures (one project archive per format generation `SAVEFILE_COMPAT.md` names, one legacy flat `.zip`) opened and re-saved, compared **per decompressed archive member** plus the member list | no such test exists [baseline §8]; step T4 moves the code that writes saves. Per member, not raw zip bytes, so a codec upgrade (R1.5 FX-09) can be judged honestly |
| G0-e | `#[func]` contract | (1) the `_has("x")` / `#[func]` name join as a script (the method of `has_guard_join.md`); (2) a Godot probe that, on one fixed world, calls a curated list of read-only `#[func]`s and writes a canonical dump of each return (keys, value types, a digest of values) | the shell reaches the engine by name through `_has` guards, so a rename returns the guard default silently [census]; the returned dictionary keys are the real contract and nothing checks them today |
| G0-f | frame and workflow set | §2.4 | proposal §3.2: a functional baseline on three forms |

G0-b, G0-c and G0-d decide what "identical" means for everything after them: Opus high writes them, and a fresh
Opus high verifier mutates them (a one-ulp change in each covered field must turn the harness red). G0-a and
G0-e(1) are Sonnet high.

### 2.3 The gate table, with commands

Run from `<worktree>/cartalith-native`, one cargo at a time, own target directory. **The values quoted in the
table are R0's.** R1.5 moves some of them on purpose; from the re-record onward the pass values are those of the
re-recorded folder, and R2 compares against that folder only.

| Gate | Command | Pass means |
|---|---|---|
| Workspace tests | `python -I tools/par_test.py --out <dir>` | `passed 7608 failed 0 ignored 232 binaries 81`, or more passed and none removed: diff `cargo test --workspace --no-fail-fast -- --list` against `baseline/1b_test_names_by_binary.tsv` by test name [baseline §1]. A moved test changes its binary, so compare names |
| JS goldens | the 619 names of `baseline/2_golden_tests.tsv` | all pass, and `git diff --stat` shows no file under any `tests/fixtures` changed. A step that edits a fixture stops |
| Height digests | `COAST_ARMS="b1;c9;w1;k1;f1;c0" COAST_WORLDS="region800,region3200,world40k" cargo test --release -p cartalith-godot --test coast_detail -- --ignored --nocapture --test-threads 1` | all 90 digests equal the recorded table. All three sizes are mandatory: at 800 km `w1 = k1 = f1`, at `world40k` `b1 = w1` and `k1 = f1`; only 3 200 km separates every arm [baseline §3] |
| World digest, CPU | `SNAP_REPS=5 cargo test --release -p cartalith-godot --lib device_stage_bench -- --ignored --nocapture --test-threads 1` | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235 settlements=43 ways=60 gpu_stages_used=[]` [baseline §4] |
| World digest, GPU | the same with `SNAP_GPU=1 SNAP_REPS=2` | `terrain=1cc4d6f53d934736 civ=8e0465ff7dce3852`, `gpu_stages_used=["plate_assignment", "base_field_blur"]`; valid on this PC's GPU only |
| Field digests | G0-b | every member unchanged in all three processes |
| Baselines | `cargo test -p cartalith-godot --lib fh_r2_baseline -j 2 -- --ignored --nocapture`; `cargo test -p cartalith-godot --lib g1_baseline -j 2 -- --ignored --nocapture --test-threads 1` | 7 and 5 pass; the printed `G1`, `EA row`, `G1CMP`, `IA` lines diff clean. `river_gap_bars` (`river_gap_harness.rs`) joins once the baseline lane has run it [baseline §5] |
| §7p switches | G0-a | the four dumps byte-identical to `baseline/6_dump_*.txt` (sha256 in `6_dump_sha256.txt`) |
| Saves | G0-d, plus the 119 names of `baseline/8_save_tests.tsv` | members identical; all pass |
| Shell names | G0-e(1) | no `_has("x")` without a `#[func] x`; the unmatched list stays the 12 known false positives [census: `has_guard_join.md`] |
| Shell returns | G0-e(2), after a DLL rebuild and a `--headless --import` (then diff `project.godot` and restore its `;` comment block) | dump identical |
| Frames and workflows | G0-f on desktop 1600x900, tablet 1280x800, phone 393x852 | frames pixel-identical; probes green |
| GDScript | `--check-only` on every touched script and on `shell/app.gd` | clean |
| clippy | `cargo clippy --workspace --all-targets --keep-going -- --cap-lints warn` | no lint above `baseline/7_clippy_per_lint.tsv`, no crate above `7_clippy_per_crate.tsv` (991 unique today). After R1.5 FX-01 the as-configured run completes and becomes the gate |
| Mutation | for each new shared core: literal mutants of its constants and comparisons | each mutant is killed by a named test or the survivor is explained; each survivor re-run in isolation (the stale-binary rule) |
| Timing | `device_stage_bench`, three processes of five reps | terrain-total and civilisation medians not more than 1 % above the baseline pooled maximum (4447.3 ms and 2308.7 ms [baseline §4]). R2 must not regress; an R3 step must land outside the pooled range to claim a gain. **PC only for now** (Ruling LC item 6): the 6T before and after waits for the owner, so no step claims a phone gain |
| Layering | the test of `CRATE_GRAPH_TARGET.md` §4 (lands with step T9) | green |

**Which gates a behaviour fix may move.** An R1.5 fix names in advance the gates it is expected to move; every
other gate must stay identical, and the JS goldens never move (§7p). After the R1.5 batch the whole of
`baseline/` is re-recorded on the fixed tree into a new dated folder, and R2 compares against that folder.

### 2.4 The fixed GUI set (G0-f)

**The gate is the set the baseline lane recorded**, `PROBES` in `baseline_gui/run_probe.py` [code: the table
read], because that is the set a "before" exists for: `viewerframe`, `declutter`, `newproj`, `newworld_sync`,
`savereopen`, `pc1roster`, `factionhub`, `civilcensus`, `exportdialog`, `vault`, `llmpanel`, `fgui2_walk`,
`lmglyph`, `ctxphone`, `townpins`, each on the forms that table names (desktop 1600x900, tablet 1280x800, phone),
frames hashed into each run's `result.json`, plus the LOD digests and tile timings of `baseline_gui/lod/`
(three processes).

- **Three of them are red on the R0 tree itself** [code: `batch1.log` and `batch2.log`, read while batch 2 was
  still running]: `exportdialog` (6 fails on desktop, tablet and phone), `vault` desktop (1 fail),
  `newworld_sync` desktop (exit 1 after 978 s). A probe that is red before the refactor cannot gate it, so R1.5
  triages them first (FX-12). Green when I read: `savereopen`, `declutter` on three forms, `newproj`,
  `pc1roster` on two, `llmpanel` on two.
- **Added at the re-record after R1.5, if green on the fixed tree** (file names confirmed, bodies not opened):
  `_urbanviewer_probe`, `_view3d_probe` (frames); `_newworld_rules_probe`, `_autopopulate_probe`,
  `_pc9menus_probe`, `_storymenus_probe`, `_pc4context_probe`, `_pc8planner_probe`, `_routeplanner_probe`,
  `_pechronos_probe`, `_colourpaint_probe`, `_sculptpaint_probe` (workflows); and the `render_it` binary's
  `cel_toon` and `export_raster` censuses. They cover the journey planner, the menus, paint and the 3D view,
  which the recorded set does not.
- **One new end-to-end probe** (test-only, R2-0): new world at the dialog's defaults, auto-populate, place one
  icon and one label, save, reopen, export a small PNG; assert the reopened world's G0-e(2) dump equals the dump
  taken before saving. It is the only probe that crosses generate, civilisation, save and export in one run.
- **FX-08's probe** (regenerate keeps the user's marks) joins the set when FX-08 lands.

Each runs as the `cartalith-playtest` skill prescribes (windowed, scratch APPDATA, input posted inside Godot or
to the app's own window, never a desktop click; frames opened and looked at; one mutant that must turn it red).
Device runs wait for the owner (Ruling LC item 6).

---

## 3. R1.5: pre-refactor fixes (Ruling LC)

Ruling LC (owner, 2026-12-21, `LARGE_ITEM_RULINGS.md`): findings are fixed with the refactor, preferably before
it; realism is preferred for the simulated map and geology, and deviation from the current baseline is an
accepted consequence. So every finding of the census, of the baseline run and of this read is classified here
and scheduled. No finding is left unclassified.

**Rules of the phase.**

- **R2-0's harnesses land first**, so each fix can show what it moved and that nothing else did. R0's recorded
  worlds, digests and frames (`baseline/`) are R1.5's "before" set.
- **One finding, one commit, one verifier of its own.** Default behaviour, no switch (Ruling LA (ar)), **unless**
  the fix can change what `WorldParams::defaults()` generates: JS goldens never move (`DECISIONS.md` §7p), so
  such a fix is off in `WorldParams::defaults()`, on in `params::defaults()`, off when absent on load, with its
  `PARAMS` and `JS_PATHS` rows (`MISTAKES.md`, "Change generated output"). Where a fix sits on a path the parity
  defaults never reach, control flow is the gate and a test asserts it.
- **Each fix names the gates it is expected to move.** Any other gate that moves fails the fix.
- **A realism fix carries its evidence** (Ruling LC item 2): the physical reason, cited; a measurement on a
  ruler the project already has; frames looked at at several zoom levels (zoom gains detail; image quality must
  not get worse). The citations below are from memory: each fix's author verifies the reference before it enters
  a code comment (Ruling BK).
- **Realism does not settle a duplicate's accidental difference.** Those are parity or correctness choices and
  are decided per family with a stated reason (§3.1 FX-10, §3.2, §6).
- **Parked rows stay parked** (`POST_REFACTOR_DECISIONS.md`: the moat, lake loss, CB-T, BR-6). A fix that
  overlaps one is flagged to the owner (§3.4), not folded in.
- **After the batch every baseline is re-recorded** on the fixed tree (digests, stage bench, switch dumps, GUI
  frames, clippy, the test list), and that tree is R2's identity reference.
- Models per proposal §6.2: Sonnet high for clear-spec fixes with a Sonnet verifier; Opus high where float order,
  NaN, generation output or a cross-crate contract is involved, with a fresh Opus high verifier.

### 3.1 Class 1: fix before R2

**Defects** (not realism). There is no FX-02: the coast-distance wrap is RX-07.

| Id | Symbol | The change in one sentence | Evidence it is a defect | Gates expected to move | Model |
|---|---|---|---|---|---|
| FX-01 | `cartalith_civ::city_states::spheres` (the `while minor_seats` loop); six test literals in `cartalith-erosion`, `cartalith-llm`, `cartalith-urban` | Rewrite the loop as `if minor_seats { loop { ... } }` with the same body, and put a scoped `#[allow(clippy::approx_constant)]` with a reason on each test literal, never changing a literal's value | clippy stops on 7 deny-by-default findings, so `cartalith-godot` is never linted [baseline §7]. **The loop is not infinite** [code]: the flag is immutable, the exit is `let Some(..) = next else { break }`, and each round labels at least its own seat cell (pushed at distance 0 with `label[c] == 0`), so the candidates strictly shrink. The defect is the blocked lint, not the loop. A flagged literal may be the reference's truncated constant, which is why none is edited | none (identity). clippy as configured then completes; `cartalith-godot`'s first as-configured count is recorded, and a new deny-level finding there becomes a further FX row | Sonnet high |
| FX-03 | the shell's population sorts (`similarity_shell.md` F10 lists the sites) | Add the row's index (or `tid`) as the last sort key | [census] they sort by population alone. `sort_custom` is not a stable sort, so the order of equal rows is an implementation detail: it can change with the list's prior order or a Godot version | workflow probes stay green; a frame moves only if the fixed world has a tie | Sonnet high |
| FX-04 | `godot-project/export_presets.cfg`, both presets' `exclude_filter` (Ruling LC item 5) | Give the Windows preset the probe exclusion the Android preset has (`_*`), and add `tools/*` to both | [code] Windows has `exclude_filter=""`; Android excludes `_*` but **not** `tools/*`; the folder holds 806 probe scripts and 141 tool scripts | none of the test gates. Proof: a grep that no product script loads a `res://_` or `res://tools/` path, then a Windows export and **a listing of the `.pck`** showing neither. An APK is built only when the owner asks, so Android's listing waits for the next build | Sonnet high |
| FX-05 | the civilisation driver's stage 7 (`compute_civilisation`), `consolidate()` | Remove the second `consolidate()` call **if** a test shows `consolidate` is idempotent on the 20 baseline worlds | [census: `census_civ_urban.md`] it is computed twice | none (identity, a time saving). If it is not idempotent it goes to §3.3 | Opus high |
| FX-06 | the 16 `#[func]` bodies that hold an `unwrap`/`expect` [census] | Replace each one reachable from user input with a logged error and the function's documented empty return | a panic that crosses the gdext boundary can take the Godot process down (`cartalith-rust-conventions`) | G0-e(2) identical (success paths do not change) | Sonnet high, Opus high verifier |
| FX-07 | `CODEBASE_REFACTOR_PROPOSAL.md` §5 | Replace the example digest `632b22edf25908e1` with a pointer to the re-recorded baseline | it is not this tree's digest [baseline §4] | none (document) | Sonnet high |
| FX-08 | `WorldGen::release_world` and the shell's live regenerate (Ruling LC item 3) | A regenerate with the same seed and size keeps the user's icons, labels, infrastructure and colour paint (re-seeding the paint editor's water mask from the new water bodies); a new world starts clean | [code: the function's own doc] the four are "authored by the user, held nowhere else in the process, and gone the instant this runs", on every generation slider's `drag_ended`, with no prompt and no undo | a new probe (place the four, nudge a slider, all four remain; New World clears them); G0-d | Opus high |
| FX-09 | workspace `Cargo.toml`s: `zip` 8.6.0, `serde_json`, `zstd`, the four yanked serde crates (Ruling LC item 4) | Upgrade each in its own commit | `cargo deny` fails on 16 RustSec advisories [baseline §7] | none: saves and goldens identical. G0-d compares per decompressed member; if a new deflate changes an archive's raw bytes while every member is identical, the commit says so | Sonnet high, Opus high verifier |
| FX-10 | plain `f64::hypot` and `exp` on parity-bound paths (`JS_SEMANTICS_AUDIT.md` §4.1: about 14 sites where a one-ulp divergence "survives in `f64`, reported, not changed", and civ's slope and journey-planner sites "left alone: covered by their own passing golden tests") | On a function that is a port of a reference function, use `js_hypot` and `js_exp`; on the port's own code keep the std function. One commit per crate | **A parity decision, not a realism one:** a parity-bound path promises the reference's result on every input, and std's correctly-rounded `hypot` is not V8's. A golden can only stay green or get closer; if one moves, that site reverts and is documented as fixture-pinned. Not touched: the D8 tables (bit-identical by proof) and sites absorbed by an `f32` store | every app-world digest can move: mostly a last bit, but one ulp can flip a discrete outcome (a comparison, a count), which the audit itself warns of, so each crate's commit is looked at on frames like a realism fix; the timing gate applies. **This is this design's own decision; the alternative is "leave as audited"** (§10) | Opus high |
| FX-12 | the GUI probes that are red on the R0 tree itself: `exportdialog` (6 fails on desktop, tablet and phone), `vault` desktop (1 fail), `newworld_sync` desktop (exit 1 after 978 s) [code: `baseline_gui/batch1.log`, `batch2.log`, read while the lane was still running] | For each, open its log and frames, decide whether the probe is stale or the product is wrong, and fix the one that is wrong | a probe that is red before the refactor cannot gate it; it is either a product defect nobody saw or a stale test (`MISTAKES.md`: `cargo test` cannot see a broken shell) | those probes turn green; nothing else | Sonnet high triage; Opus high if the product is wrong |
| FX-11 | the missing save re-save gate | This is harness G0-d of R2-0 (§2.2); it is listed here so the finding maps to its row | [baseline §8] no test opens an old save and re-saves it identically | none | Opus high |

**Realism fixes** (Ruling LC item 2). Worlds move, by design; JS goldens do not.

| Id | Flag and symbol | The change | Physical reason (cited) | Ruler and frames | Golden safety | Model |
|---|---|---|---|---|---|---|
| RX-01 | b3: after the last `refresh_climate` in `generate_terrain_inner`, `fill_edifice_pits`, `breach_belt_pits`, `volcano_kinds::late_kinds`, the flood-basalt row, `dry_active_craters`, `lava_benches` and the Ruling IH coast hold all write `field` [code: their order read at the symbols]. **Waits for the owner's line on Q-2** (it touches the parked lake-loss row) | One more `refresh_climate` after the last of them, run only when one of them changed a cell | Climate and drainage are functions of the finished topography: temperature follows elevation (the standard-atmosphere lapse rate) and rain follows relief (Roe 2005, *Annu. Rev. Earth Planet. Sci.* 33); flow routing is derived from the elevation model (O'Callaghan & Mark 1984, *CVGIP* 28) | `river_gap_bars`; rainfall and discharge differences mapped on the 15 baseline worlds; lake counts before and after; frames at three zooms. **Must not move:** the 90 height digests (the refresh never writes `field`). Cost measured: at most one Climate plus one Hydrology share of the 6 700 ms baseline (929 + 162 ms is the upper bound [baseline §4]) | the listed stages are app-only by control flow (their own comments say "off in `WorldParams::defaults`" for the last three [code]); a test asserts the dirty flag is false at `WorldParams::defaults()` | Opus high |
| RX-02 | b4: the Ruling IH coast hold and river mouths. **Not in this batch: Q-8** (measure first, then the owner decides, because an exemption narrows Ruling IH) | exempt `river_mask` cells from the hold | Rivers grade to base level, the sea, at their mouths (Schumm 1993, *J. Geology* 101) | `coast_metrics.py` (the coast dimension must not get worse), `river_gap_bars`, frames of five river mouths at three zooms | the hold runs only when `hypsometry_earth` is on [code], which is off in `WorldParams::defaults()` | Sonnet high count; Opus high fix |
| RX-03 | c4: in the carve block `rock.glacial(.., &temperature, ..)` runs under `rock.on && p.passes.glacial` and reads the priming climate's temperature, computed before stream power cut the valleys; the code's own comment says so ("the only one computed by now") [code] | Compute `temperature` on the current field immediately before that call | Glacier extent is set by the temperature at the ice surface, through the equilibrium line (Ohmura, Kasser & Funk 1992, *J. Glaciology* 38) | glaciated area and ELA on three `geology_processes` worlds before and after; frames of two glaciated ranges at three zooms. **No default world moves:** in the app `geology_processes` is off, so the glacial pass runs in the passes block, after the post-carve `compute_temperature`, with only the velocity pass between [code] | `geology_processes` is off in both defaults [code] | Opus high |
| RX-04 | a4: `compute_civilisation` builds `cartalith_civ::build_lithology`, derives soil from it, and names no `geology` member anywhere in its body [code: grep of the driver]; the map, rock paint, the sample card and the landmark views read the column [code] | Where a column exists, the civilisation layer reads its exposed rock; `build_lithology` remains for worlds without one | Building stone, ore and soil parent material are properties of the rock actually at the surface; a settlement's resources and the map's geology must be one model (candidate citation for the design read: Kesler & Simon 2015, *Mineral Resources, Economics and the Environment*) | `fh_r2_baseline` and `g1_baseline` columns re-recorded with the old value beside the new (their docs require a ruling: Ruling LC is it); a resource census before and after; frames of resource overlays | `WorldParams::defaults()` has `geology_model` off, so no column, so `build_lithology` by control flow | Opus xhigh design read, then Opus high |
| RX-05 | a3: stream-power uplift is patterned on `stress.stress_field` [census] while the mountains come from the causal belt | Under `tect.belt_causal`, pattern uplift on the belt envelope | Rock uplift in an orogen is focused where convergence builds the belt (Willett 1999, *J. Geophys. Res.* 104 B12) | none moves at defaults: `stream.uplift` is 0.0 in both [code]. The belt study's measures on three worlds with uplift raised | `tect.belt_causal` is off in `WorldParams::defaults()` | Opus high |
| RX-06 | c1, c2: the orogen stage scales to `sea0`, a sea level solved on the field before the relief is added (`apply_world_structure_sea_level`), and the volcano stage to `sea_for_scale`; the final `sea_level` is solved later [code: the two definitions; census: the size of the error] | **Measure first:** a read-only harness prints each estimate against the final `sea_level` on the 15 baseline worlds; where the error exceeds 1 % of land relief [judgement threshold], solve once and re-run the two stages with the solved level | There is one sea surface; a stage that scales to a different level than the map ends with places its landforms at the wrong height | the hypsometry curve (`peak_refit_harness::measure_height_distribution`); the belt study's measures | the orogen stage runs only under `tect.orogen_relief`, off in `WorldParams::defaults()` [code]; `sea_for_scale` is taken under `volc.cinder_grid_law && world_structure.enabled` [code], whose parity default I did not read: a §7p switch if it is on there | Sonnet high harness; Opus high fix |
| RX-07 | a6 and wider: `cartalith_terrain::infer::chamfer_dist(src, w, h)` has no wrap argument at all [code], and its callers on wrapped worlds are `climate::tides`, three production sites in `cartalith-civ/src/lib.rs`, `urban_adapter`, and `cartalith-godot`'s coast distance and sample card (`region_edit` works on a patch, where wrap does not apply) [code: grep] | A `wrap` argument; the port's own callers pass `world`; the callers that are ports of reference functions (tides, civ) pass it behind a §7p switch | A planet has no edge at the date line: distance to the coast is continuous across it | seam symmetry test; frames across the seam of a `world40k` world | `golden_parity_tides.rs` exists [code], and the reference has the same seam, hence the switch for those callers; `wrap = false` is bit-identical | Opus high |
| RX-08 | civ F8: `build_travel_cost` takes its slope without wrap [census] | Wrap the slope under `world`, behind a §7p switch | as RX-07 | roads crossing the seam on two `world40k` worlds; `civ=` moves on wrapped app worlds only | the reference has the seam (JS golden), hence the switch | Opus high |

RX-03 first (the smallest), then RX-07 and RX-08, then RX-04 (the largest), with RX-05 and RX-06 fitted where a
lane is free; RX-01 and RX-02 when the owner has answered Q-2 and Q-8. The baselines are re-recorded once, after
the last.

### 3.2 Class 2: fixed inside an R2 step, because the fix is the unification itself

| Id | Finding | R2 step | Why it cannot be a separate earlier commit | Proof |
|---|---|---|---|---|
| FU-01 | `sample_bridge::bil_c` uses `fx.rem_euclid(ww)`, which returns `ww` itself for a tiny negative `fx` (for example `-1e-20`): `x0` becomes `ww` and the read lands on the next row's first cell, or past the array on the last row [code; reasoned from the body, not run]. `cartalith_terrain::bil_c` uses `((fx % w) + w) % w`, which returns 0 there | X1 | the corrected body **is** terrain's body, so fixing first would write the same function a second time and then delete it. A correctness choice: terrain's form is right at the edge | a test at `fx = -1e-20` under wrap; equality with the old body elsewhere on a random sweep; the zero-size guard stays at the call site |
| FU-02 | the shell computes sRGB linearisation with 0.03928 in one place and 0.04045 in another [census: `similarity_shell.md` F12] | S1 | one helper replaces both, with 0.04045 (the IEC value the Rust side uses in `render::srgb_eotf` [code]) | no 8-bit channel value lies between the thresholds (10/255 = 0.03922, 11/255 = 0.04314), so for every 8-bit colour the two are equal [arithmetic]; the test sweeps 0 to 255 |
| FU-03 | `new_world_dialog.gd::plates_for_km` is the only GDScript rule that changes a generated world [census; body read] | T6 | the fix is the move to `cartalith_engine` behind one `#[func]` | an exhaustive old-against-new comparison over every width the dialog can produce. A difference goes to §3.3 |
| FU-04 | `overlay_adjust.gd` is an independent GDScript port of the Rust adjustment code [census] | T6 | the fix is deleting the port and calling Rust | pixel comparison on fixed inputs for every adjustment kind; a difference goes to §3.3 |
| FU-05 | two lists of save slots: `ENGINE_OWNED_SLOTS` and `cartalith_io::project::DOCUMENT_SLOTS` [census] | T4 | the fix is one list | G0-d |
| FU-06 | dead code: class A (`military::WALL_SPECS`, `trade::CIV_SETTLEMENT_ARCHETYPES`, `urban_adapter::um_primary_paths`, `way_join::spliced_share`), `io::chunk_len`, `spatial::has_emissive`, `gpu::is_enabled`, `hydrology::Roughness::noise_at`, the 14 `#[func]`s referenced nowhere, `colour_paint_tool::_simplify` [census] | X1, S1 | deletion is the step | a dynamic-reference search first (`call("name")`, `Callable`, `has_method`, probes and tools), then all gates |
| FU-07 | tests include another target's source by `#[path]` (`coast_detail.rs` includes `src/params.rs` [code]) | T1, T2 | the include disappears when the module moves into a library | workspace tests by name |

### 3.3 Class 3: an owner choice first

Only what Ruling LC leaves to the owner: realism against speed, realism against user data or old saves, a fix
that overlaps a parked row or narrows an earlier ruling, and cases where it is unclear which version is more
realistic. One line answers each.

| Id | Question | Options | Recommended |
|---|---|---|---|
| Q-1 | **Unclear which is more realistic (b2).** The river products (`channels`, `stream_order`, `river_mask`, `river_floor`) are fixed in the carve block, and the passes after it (velocity, glacial, hillslope, the evolve cycles, sediment fill) then reshape the terrain [census; the order of the carve, the passes and the closing `refresh_climate` read at the code]. Climate and discharge are refreshed after the passes; the drawn river network is not | A: leave. B: re-derive `stream_order` and `river_mask` from the final discharge without carving again. C: move the carve after the passes | B, after an Opus xhigh design read; ruler `river_gap_bars` |
| Q-2 | **Overlaps a parked row, and realism against speed (RX-01, flag b3).** A closing climate refresh makes rainfall and discharge describe the terrain after `breach_belt_pits`, which the parked lake-loss row owns, so lake counts can move. It also costs generation time | A: land it in R1.5 and record lake counts before and after as input to the parked row. B: hold it with the lake-loss row | A, accepting up to 10 % of generation time on the PC; above that, come back with the number |
| Q-3 | **Realism against old saves (RX-04).** An old save keeps its stored civilisation, but "re-populate" on it will place settlements and resources on the column's geology, not as before | accept, or keep `build_lithology` for worlds saved before the fix | accept |
| Q-4 | **UI, not realism.** Three thousands separators in the UI (nine implementations) [census: `similarity_shell.md` F11] | the owner names one | the owner names one; S1 then uses one helper |
| Q-5 | Two new crates (`cartalith-render`, `cartalith-app`) and `params` in `cartalith-engine` | yes / other names | yes |
| Q-6 | The 14 `#[func]`s referenced nowhere (listed in §10) | delete / keep some as planned API | delete after the dynamic-reference search |
| Q-7 | Asked only if it happens: FX-05 finds `consolidate()` is not idempotent; FU-03 or FU-04 finds the GDScript and Rust results differ | | for `plates_for_km` the GDScript result wins (worlds were made with it); for `overlay_adjust` the Rust result wins (export draws it) |
| Q-8 | **Narrows Ruling IH (RX-02, flag b4).** The coast hold lifts every cell that was land at the remap and that the carve or erosion cut under the sea back to one metre above it, river mouths included [code]. Whether that harms the rivers is not shown: a cell one metre above the sea, beside the sea, still drains | first a read-only count on the 15 baseline worlds: how many held cells lie on `river_mask`, and which of `field` and `river_floor` the renderer and the civilisation layer read there. Then A: exempt river cells from the hold. B: leave | measure first; A only if the count is not zero and `coast_metrics.py` does not get worse |
| Q-9 | **Belongs with parked belt rows (flags a1, a2).** Outside the causal belt's drawn zones, and in its fade band, the old relief term and its stand-in dissection still shape app worlds without reading rock [code: `orogen_relief_stage`] | A: park with the CB-8 moat and BR-6 rows. B: an R1.5 fix | A |

### 3.4 Overlaps with parked rows and earlier rulings, flagged and not folded in

| Fix | What it touches | What the owner should know |
|---|---|---|
| RX-01 (Q-2) | lake loss under causal belts, which names `breach_belt_pits` (`POST_REFACTOR_DECISIONS.md` item 1) | RX-01 does not change what `breach_belt_pits` does to the terrain. It makes rainfall and discharge describe the breached terrain, and the lake classification reads rainfall, so lake counts can move. The design is ready; it waits for the owner's line |
| RX-02 (Q-8) | Ruling IH, the coast hold | the hold exists to undo what the carve does at the coast; an exemption for river cells narrows it, so the coast metrics are its bar and the owner decides |
| a1, a2 (Q-9) | the CB-8 moat redesign (item 5) and BR-6 | the rock-blind relief survives only where the causal pipeline draws no zone; making it rock-aware is belt design, not a refactor fix |
| Q-1 option C | the CB-8 moat redesign and CB-T (item 2) both live in the carve and belt-dissection code | another reason to prefer option B now |

### 3.5 Not fixed, with the reason

- **a1, a2:** not "legacy path only", as the census's wording suggests. `tect.orogen_relief` is on in
  `params::defaults()` and the stage runs on app worlds [code]. On a causal belt the relief's gully term and the
  stand-in dissection are held off the drawn zones, where CB-8's `belt::dissect::dissect` erodes and reads the
  rock when CB-7's beds exist [code: `orogen_relief_stage`, doc and body]. What stays rock-blind is the ground
  outside the drawn zones and the fade band. That is belt design, which is parked: Q-9.
- **b1:** `level_land` runs on app worlds under a protect mask built from the belt skirt and the volcanic field
  [code: call site]. It is the hypsometry remap of Rulings IE, IH and II, so designed. Whether it flattens
  anything outside the mask that an earlier stage built is the census's reading; I did not open its body.
- **The flood raises:** hydrology's routing surface raises by one ULP (`next_up`, pinned by its test "pit must
  sit one ULP above the ring"); civ's `build_water_bodies` raises by `EPS = 1e-6`, the reference's constant, which
  its tests assert; `belt::structure::FILL_EPS_M` is `1e-6` in metres and `construction::FILL_TOL` is a tolerance
  [code: grep of the four]. Kept as they are: a parity choice for civ's, the smallest representable raise for
  the port's own surface, and they belong to flood systems that stay separate (§4.2).
- **a5:** erosion is rock-blind while `geology_processes` is off, which `params::defaults()` sets by ruling [code].
- **b5, b6:** the soft ceiling and S19h's replacement of the priming climate are designed [census].
- **c3:** the two climate-refresh orders. The finished world's climate and discharge already come from
  `refresh_climate`, which generation calls after the passes [code]; S19h's reference order is an intermediate.
  RX-01 makes `refresh_climate` the last word in every case.
- **c5:** the column is pre-erosion by GF-1's design; its readers take exposed rock against the final field.
- **`construction::flood4`:** its heap key is `(height by total_cmp, index)`, unique, so its order does not
  depend on the heap [code].
- **The six-and-more point-to-segment helpers and the three `slope_at` copies:** read and found to differ in
  text and in last-bit result (§6.3); they are the port's own measurement helpers with no parity path, and
  merging them would move census numbers for no user-visible gain.
- **Timings on the 6T:** PC only for now (Ruling LC item 6); the 6T before and after waits for the owner.

---

## 4. Families: the terrain-side crates (`similarity_engine.md` F1 to F16)

Step ids (X1, T1, H1 and so on) are the R2 steps of §8. Every step's rollback is the same and is not repeated:
one step is one commit on the working branch, so `git revert <commit>` restores the previous tree, and the gates
are re-run on the reverted tree.

### 4.1 Verdict table

| Census family | Verdict | Evidence | Action |
|---|---|---|---|
| F1 depression fill and its heaps (17 rows) | **Not one system.** Three groups that must not merge, plus one heap that should | see §4.2 | heap only, step H1 |
| F2 hashes | Same function where the constants match; persisted values exist | §4.5 | step M1 |
| F3 noise (14 rows) | No verdict per row. Default rule: the parity-bound ones each mirror one reference function and stay; any two the step-time diff shows identical merge into `cartalith-noise` [census] | not opened | none planned in R2 |
| F4 distance transforms (10 rows) | Correctly separate: `build_age_field`'s diagonal is the truncated `1.4142`, golden-pinned; `infer::chamfer_dist` uses `SQRT_2` [census]. A parity choice, kept. `infer::chamfer_dist(src, w, h)` has no wrap argument [code] | signature and callers read | RX-07 adds the wrap argument |
| F5 samplers (11 rows) | Two real conventions (cell-corner, texel-centre) stay apart [census]. Inside the cell-corner one, `cartalith_terrain::bil_c` and `cartalith_climate::bil_c` are **text-identical** [code: bodies diffed] | §4.3 | step X1 |
| F6 blur (10 rows) | `cartalith_terrain::box_h` and `render::box_h` are the same statements in the same float order; `box_v` differs in form only: terrain runs the columns in parallel blocks, render one column at a time, with the same additions in the same order per column, and terrain's own test `box_v_matches_the_column_at_a_time_form` pins exactly that equivalence [code: all four bodies read]. `terrain::analysis::box_h` has a different edge rule (it skips cells outside and divides by the count) and stays | §4.3 | step X1 |
| F7 polyline and polygon (13 rows; the point-to-segment copies) | The segment-distance copies are **not** the same code (§6.3) [code]; the other rows have no verdict | §6.3 | none |
| F8 slope (9 rows) | Correctly separate where one side is the reference's (`build_travel_cost`); the three same-signature `slope_at` bodies are not text-identical (§6.3) [code] | `JS_SEMANTICS_AUDIT.md` §4.1; §6.3 | none; FX-10 and RX-08 |
| F9 D8 tables | `cartalith_erosion::d8_table` and `cartalith_hydrology::d8_table` are the same loop, and all nine values are bit-identical to V8's [code; `JS_SEMANTICS_AUDIT.md` §4.1] | §4.3 | step X1 |
| F10 flow routing | No verdict. Default rule: leave; the receivers and accumulations are parity-bound per crate [census] | not opened | none |
| F11 tile stores | No verdict. Default rule: leave until T5 puts the caches side by side | not opened | none |
| F12 sea-level solvers | Related, not duplicates: `world_sea_level`, `world_sea_level_without`, `sea_for_scale` answer different questions (final level, level without islands, an early estimate) [code: signatures; census] | | none; RX-06 measures the estimate |
| F13 hypsometry | No verdict. Default rule: leave; each remap is a separately ruled switch (`hypsometry_*` in `params::defaults` [code]) | not opened | none |
| F14 climate refresh orders | Two orders, for a real reason: S19h is the reference's intermediate order, and the finished world already comes from `refresh_climate`, which generation calls after the passes [code] | call order read | none; RX-01 adds the last refresh |
| F15 World Structure derivation | Same three formulas with opposite gates in `world_structure_derived` and `apply_world_structure_derivation` [census; both are in `cartalith-engine/src/lib.rs`, code: signatures] | §4.4 | step M1 |
| F16 the GPU crate's CPU mirrors | Correctly separate: they are the exactness oracle of the two shipped kernels (`GPU_PATH_KERNELS`), with no outside caller [census] | | mark them `#[cfg(test)]` or `#[doc(hidden)]` at T9 if a step-time grep confirms no caller |

### 4.2 F1: the priority floods are three systems, and the heap is a fourth thing

**Evidence [code].**

- **Group P (parity-bound, order from the heap's shape).** `cartalith_erosion::MinHeap` (sift-up stops on
  `parent <= child`, sift-down takes a child only when strictly smaller, ties keep the left child) is the JS
  `MinHeap` of `streamPowerKernel`; its doc cites `PROVENANCE.md`: equal-priority pop order decides lake shape.
  `cartalith_civ`'s `MinHeap` (f32, used by `build_water_bodies`) and `DijkstraHeap` (f64, used by
  `road_dijkstra_multi`) are the same sift rules. Pop order among equal keys is whatever the array layout gives.
- **Group Q (the port's own routing surface).** `cartalith_hydrology::build_routing_surface_with` is
  Priority-Flood+ε with a std `BinaryHeap<Reverse<u64>>` whose key packs `(order key, cell index)`; equal heights
  pop in ascending index whatever the heap does. Its order key maps `-0.0` to `+0.0` before the bit transform.
- **Group L (local floods).** `cartalith_erosion::construction::flood4` (4-neighbour, key
  `(OrdF32 via total_cmp, index)`, where `-0.0` orders before `+0.0`), `cartalith_spatial::colour_paint::fill`'s
  `pour_point` (4-neighbour, `HeapCell`, stops at the pour point), and the floods in `terrain::edifice_pits`,
  `terrain::orogen`, `terrain::belt::dissect`, `terrain::belt::structure`, `terrain::hypsometry`,
  `terrain::volcano_kinds` (heap construction sites listed; bodies not opened).

**Verdict.** Group P, Q and L differ in pop order under equal keys (heap shape, index, index with a different
zero rule), in neighbourhood and in stop rule. Each difference is real: P is the reference, Q is Barnes 2014 with
RichDEM's tie rule, `flood4` is 4-neighbour so that it agrees with `build_water_bodies`' 4-connected ocean (its
doc says so). Merging any two would change a pop order somewhere. **No flood is merged.** The census's 17 rows
are a family by name only.

**What is merged: the JS heap (step H1).**
- **Target core:** `cartalith_jsmath::JsMinHeap<P, V>` with `P: Copy + PartialOrd` (used at `f32` and `f64`) and `V: Copy` (erosion stores `i32`, civ `usize` [code]). **Storage grows:** a `Vec` that `push` appends to, with `with_capacity` as a hint. Erosion's heap is a fixed array indexed up to the cell count, which is right for a flood (one entry per cell) and wrong for `road_dijkstra_multi`, which pushes on every relaxation [code]. The sift logic is erosion's (pair entries, moving hole, branch-light pop), which its own tests hold pop-for-pop to the reference swap form for priorities that are not NaN.
- **The real difference carried:** the priority type. `DijkstraHeap`'s doc explains why f64 there is load-bearing.
- **Why `cartalith-jsmath`:** it is the leaf every user already depends on (erosion, civ, urban), and a JS-shaped
  heap is a JS-semantics helper.
- **NaN.** The branch-light pop equals the swap form only without NaN. `road_dijkstra_multi` cannot push one: a
  push is guarded by `nd < dist[j]`, false for NaN [code]. `build_water_bodies` pushes terrain heights. The
  `debug_assert!(!prio.is_nan())` moves with the core; the step-time read confirms the two remaining civ users
  (`MinHeap::with_capacity(8)` and the second water flood) and urban's.
- **Callers that move:** `erosion::stream_power_routing`, `erosion::passes` (one site), civ's four heap sites,
  urban `astar` [census]. **Deleted:** erosion's `MinHeap`, civ's `MinHeap` and `DijkstraHeap`, urban's copy.
- **Gate:** the pop-for-pop tests move with the core and gain an f64 arm and a comparison against civ's old
  swap-form body kept as a test-only reference; goldens of erosion (34) and civ (180); all digests.
- **Acceptance:** one heap type in the workspace for the JS order; three types deleted; timing gate holds (the
  civ heaps gain the faster layout, so a small gain is possible but is not claimed).
- **Alternatives:** leave three copies (about 200 lines; rejected because H1 also unlocks the road-step merge of
  §5); a trait over heaps (rejected: one generic struct is enough).
- **Risk:** medium-low. **Model:** Opus high (order and NaN), Opus high verifier.

**Perf note for R3, not R2.** `terrain::belt::dissect`'s `Router::route` re-floods on every step and is about
82 % of the causal belts' extra time (`POST_REFACTOR_DECISIONS.md` item 2). That is an R3 candidate with its own
digest gate (routing every few steps changes worlds, so it is also an owner question there).

### 4.3 Step X1: the exact-duplicate sweep

| Item | Target | Callers that move | Deleted | Carried difference |
|---|---|---|---|---|
| D8 table | `pub fn cartalith_terrain::d8_table() -> [f64; 9]` (terrain is below both users) | `erosion::stream_power_routing`, hydrology's receiver passes | both `pub(crate)` copies | none |
| `bil_c` | `pub fn cartalith_terrain::bil_c` (today private) | `cartalith_climate`'s callers | climate's copy | none. `sample_bridge::bil_c` joins here as FU-01 (a named class-2 fix) |
| `box_h`, `box_v` | `pub fn cartalith_terrain::{box_h, box_v}` | `render`'s callers, including `smooth_sea_h` | render's copies, kept one step as `#[cfg(test)]` references the way terrain keeps `box_h_reference` | none: `1.0 / (2.0 * r as f64 + 1.0)` and `1.0 / (2 * r + 1) as f64` are the same double for every radius in range |
| dead code | FU-06 | none | the listed symbols | none |

- **Gate:** all of §2.3; plus, for `box_h`/`box_v` and `bil_c`, a test that the old body (kept test-only for one
  step) equals the new on random fields, wrapped and not.
- **Acceptance:** four duplicate bodies and the dead symbols gone; no digest, golden or frame moved except by
  FU-01's named edge case.
- **Alternatives:** leave `d8_table` twice (eight lines; merged anyway because the step is nearly free and it is
  the first proof of the gates).
- **Risk:** low. **Model:** Sonnet high, Sonnet high verifier. This is the first R2 step, so the first Fable
  review follows it.

### 4.4 F15: one home for the World Structure formulas (step M1)

- **Target:** `apply_world_structure_derivation` calls `world_structure_derived` for the three values instead
  of restating them; the gates each function applies today stay exactly where they are.
- **Gate:** `golden_parity_world_structure` (5 tests), `world_structure_orogeny`, the coast digests (every arm
  goes through `apply_world_structure_derivation` [code: `coast_detail.rs`]).
- **Risk:** low-medium (float expressions must be moved, not rewritten). **Model:** Opus high.
- **Alternative:** leave both, with a test asserting they agree on a parameter sweep (cheaper; chosen if the
  step-time read finds the two bodies differ in operation order).

### 4.5 F2: hashes (step M1)

**Evidence [code: `fn` list].** Production FNV-1a 64: `cartalith_civ::town_freeze::fnv1a64` (persisted: the town
layout fingerprint), `cartalith-godot`'s `asset_bridge::fnv1a64`, `asset_store::fnv` (persisted: an asset file
name [census]), `undo_group_bridge::fnv1a`, and private copies in `cartalith_assets::raster` and
`cartalith_knowledge::gate`. 32-bit: `cartalith_io::atlas::fnv1a32_hex` (persisted names, with a reference
test) and `cartalith_urban::rng::fnv1a` (a label to a seed: it feeds generation). About 35 test-only copies.

**Verdict.** The 64-bit copies are one function if their constants match (a step-time check: offset basis
`0xcbf29ce484222325`, prime `0x100000001b3`). The two 32-bit functions are a different width with their own
persisted or generation-feeding outputs, and stay where they are.

- **Target:** `cartalith_rng::hash::{fnv1a64, fnv1a64_from}` (a leaf crate that civ, urban, terrain, erosion and
  the Godot-side crates already depend on). `assets` and `knowledge` keep their private copies: an eight-line
  function does not justify a new crate edge.
- **Proof for the persisted users:** the published FNV vectors (`fnv1a_matches_the_published_vectors` exists
  [code]) plus one test per persisted site hashing a fixed input to today's value; G0-d.
- **`DefaultHasher`** (10 production sites [code]): `urban_adapter::stretch_choice_key`,
  `bank_site::bank_state_key`, `knowledge_service::hash_world` and the `story_bridge` and `context_pick_bridge`
  helpers are in-process cache keys by their docs and call sites ("In-process only", "stable-within-the-process")
  [code]. I found no write of one to a document [grep, not a proof]. **No change**, plus one sentence in each
  doc: never persist this value (std does not promise the algorithm across releases). G0-d would catch a
  persisted one, since a toolchain bump would change the bytes.
- **Risk:** low. **Model:** Sonnet high; Opus high verifier for the persisted sites.

---

## 5. Families: civilisation and urban (`similarity_civ_urban.md` F1 to F12)

### 5.1 Verdict table

| Census family | Verdict | Evidence | Action |
|---|---|---|---|
| F1 heaps (the JS heap four times) | Same system; the priority type is the real difference | §4.2 [code] | step H1 |
| F2 grid Dijkstra | The kernel `road_dijkstra_multi` is parity-bound (JS heap order). `way_merge`, `sea_lanes` and `city_states::spheres` are the port's own searches on std `BinaryHeap` with their own keys [code: construction sites; `spheres` read in full]. **The searches stay separate; the step-cost expression they restate is one thing** | §5.2 | step H1 |
| F3 journey planner (`jp_*`, about 9 000 lines in `lib.rs`) | One subsystem in the wrong file | [census] | step T7 |
| F4 flood fill and components (14+) | Correctly separate by default: different connectivity and labels; `build_water_bodies`' component pass and its priority flood are the reference's [code] | bodies of the others not opened | merge only step-time text-identical helpers |
| F5 distance fields (7) | As engine F4 | not opened | none |
| F6 polygon and polyline | `civ_rdp_simplify` measures distance to the infinite line, `geom::simplify` to the segment: different outputs, each the reference of its own subsystem [census]. `town_freeze::centroid` is a vertex mean and feeds saved pin anchors; `poly_centroid` is an area centroid [census]. **Separate.** The two Chaikin smoothers were not opened | | none |
| F7 betweenness | No verdict. Default rule: leave | not opened | none |
| F8 slope | `build_travel_cost` (plain `hypot`, no wrap, JS golden) against `slope_at` (`js_hypot`, wrap): parity-bound against free. **Separate** | `JS_SEMANTICS_AUDIT.md` §4.1 | FX-10, RX-08 |
| F9 spatial indices | Determinism of `HashMap` iteration reaching output is unverified [census]. The baseline's three processes gave one `civ=` digest [baseline §4], which is evidence for settlements and ways only | | G0-b's three-process run covers every member; an unstable member becomes an FX row |
| F10 RNG, seeds, FNV | Three copies of "seed zero becomes one" [census]; `town_freeze::fnv1a64` persisted | | one helper beside `cartalith_rng`'s generator at M1; §4.5 |
| F11 libm mix (62 plain `.hypot`, 44 `js_hypot`) | Not accidental: the plain sites were left alone on purpose and are golden-covered. A parity choice: parity-bound functions get `js_*` | `JS_SEMANTICS_AUDIT.md` §4.1 | FX-10 |
| F12 cross-crate duplicates | `CivParams` lives in `cartalith-engine` because it is a member of `WorldParams` [code]. That is the right home | | none |

### 5.2 F2: the road step cost (inside step H1)

- **Evidence [code].** `road_dijkstra_multi` computes, when no `edge_cost` is given,
  `(if diagonal { SQRT_2 } else { 1.0 }) * 0.5 * (cost[i] as f64 + cost[j] as f64)`. `city_states::spheres`
  restates the same expression in its sweep. The census lists `way_merge::step`/`path_cost`,
  `way_join::path_cost`, `sea_lanes` and `urban::astar` as further restatements (not opened).
- **Target:** `pub(crate) fn road_step_cost(cost: &[f32], i: usize, j: usize, diagonal: bool) -> f64` beside
  `road_dijkstra_multi`, `#[inline]`, with exactly that expression. Each restater whose expression is the same
  token for token calls it. A restater with a different operation order is left alone and gets a comment saying
  why.
- **Gate:** civ goldens (180), `fh_r2_baseline`, `civ=` and field digests.
- **Acceptance:** one definition of the step rule; the search loops themselves untouched.
- **Alternative rejected:** one generic Dijkstra with a pluggable heap. The kernel's heap order is the
  reference's and the others' is the port's; a shared loop would have to carry both, which is more code than it
  removes.
- **Risk:** low-medium (float order). **Model:** Opus high.

### 5.3 F3 and the size of `lib.rs` (step T7)

- **Target layout** (module names are proposals; the step-time read fixes the cut lines):
  `civ::journey` (every `jp_*` item), `civ::water` (`build_water_bodies`, `WaterBodies`, `cc_visit`, `wb_seed`,
  `wb_visit`, the lake constants), `civ::roads` (`build_travel_cost`, `DijkstraHeap` until H1,
  `road_dijkstra_multi`, way building), `civ::sites` (suitability and placement), `civ::names`, and the driver's
  future home `civ::pipeline` (step T2). `lib.rs` keeps `pub use` re-exports, so every outside path
  (`cartalith_civ::build_water_bodies` has more than 30 callers in `cartalith-godot` [code]) still resolves.
- **Rule:** bodies move byte for byte; visibility widens only from private to `pub(crate)`/`pub(super)` where a
  moved item is now reached across a module line. One module per commit.
- **Gate:** workspace tests by name, civ goldens, digests. A pure move cannot change a digest, so a moved digest
  means the move was not pure.
- **Acceptance:** `lib.rs` under 6 000 lines; no item renamed; no public path changed.
- **Risk:** low per commit, wide in lines. **Model:** Sonnet high, Sonnet high verifier.

---

## 6. Families: `cartalith-godot`, the small crates and the shell

### 6.1 `similarity_godot_small.md` F1 to F11

| Census family | Verdict | Action |
|---|---|---|
| F1 hashes | §4.5 | M1 |
| F2 samplers | §4.3 and FU-01 | X1 |
| F3 blur | §4.3 | X1 |
| F4 tile and memo caches (about 30 `RefCell<Option<(String, Arc<..>)>>` fields on `WorldGen` [census]) | Same pattern, one per product. A generic memo type is justified only once they sit together in `cartalith-app`'s session | T5, as a sub-step: one `KeyedMemo<T>` only if the step-time read shows the bodies really are the same three lines; `MISTAKES.md` "Fix a stale cache" applies: enumerate every writer before touching an invalidation |
| F5 JSON document stores; two atomic-write recipes (`cartalith_io::write_atomic`, the vault's `.cartalith-tmp`) | Correctly separate: `cartalith-vault` has no workspace dependency [code: its `Cargo.toml`], and a shared recipe would add one for a dozen lines [judgement] | none |
| F6 colour (three or more sRGB transfer pairs, eight `lerp`s, smoothstep variants) | Not opened per pair. A transfer pair is the same function only if a sweep proves it | at T3 they land in one `cartalith_render::colour` module; merge only pairs equal over the whole 0 to 255 domain (or bit-equal on a float sweep); the rest stay with a comment |
| F7 slope (`slope_at` in four crates) | §5.1 F8 | none |
| F8 polyline and segment | engine F7 | step-time diff only |
| F9 settings and environment | Nothing to merge: there is no Rust settings reader [census] | none |
| F10 render entry points; `shore_field.gdshaderinc` mirrors `render::shore_field` | A real two-language duplicate (shader and CPU) | none in R2. A parity probe between the two is a candidate R2-0 addition if none exists (not checked) |
| F11 three undo mechanisms | Correctly separate: they hold different kinds of state (height stacks in `undo.rs`, grouped shell actions, look and year history) [census] | none; they meet in FX-08 |

### 6.2 `similarity_shell.md` F1 to F15

| Census family | Verdict | Action |
|---|---|---|
| F1 widgets, F2 theme, F3 form-factor branches | Not opened. Design vocabulary, not engine logic | S1 merges only exact duplicates |
| F4 coordinate transforms, F5 pin hit-tests | Not opened | none unless exact |
| F6 menu walkers (four) | Same traversal four times [census] | S1: one walker |
| F7 busy guards, F8 file dialogs | Same pattern [census] | S1: one helper each if the bodies are the same |
| F9 probe boilerplate (`DriveCtx` is used by 0 of 806 probes [census]) | Test-side duplication | not in R2: rewriting 806 probes risks the gate itself. New probes use `DriveCtx`; old ones are left |
| F10 population sorts | defect | FX-03 |
| F11 thousands grouping | owner choice | Q-4 |
| F12 colour maths | FU-02 | S1 |
| F13 declutter, label placement (about 684 lines [census]) | Stays in GDScript: it needs Godot's font metrics, which is legitimate presentation work [judgement] | none |
| F14 `_fit_box` and `_plan_fit_box` | Not opened | S1 if exact |
| F15 exact duplicates (13 groups) | Same code | S1 |

**Step S1** (shell duplicates): Sonnet high; gate = `--check-only`, the workflow probes on three forms, frames;
`MISTAKES.md` "Change behaviour": grep every probe and drive that names a node or function S1 touches and run
each on the form that changed. Acceptance: the 13 groups each have one body; four menu walkers are one.


### 6.3 Small helpers diffed for this design [code; the Chaikins at their signatures only]

| Helper | Copies | Result of the diff | Decision and reason |
|---|---|---|---|
| sRGB transfer | `render::srgb_eotf`, `print_gamut::srgb_eotf`, `adjust::eotf` (and the matching `oetf`s; `colour_import::srgb_oetf`) | the first two are the same expression (`v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055)^2.4`); `adjust::eotf` is its odd-symmetric extension (`abs`, then `copysign`) for out-of-gamut negatives | one `srgb_eotf` in `cartalith_render::colour` at T3; `adjust::eotf` calls it on `abs`. A real difference kept as a wrapper. The `oetf`s were not diffed: same rule, merge only what a bit-compare sweep proves equal |
| segment distance | `infra_tools_bridge::seg_dist`, `town_measures::seg_dist`, `sea_site_census::seg_dist`; also `context_pick_bridge::point_segment` (returns the closest point too), `civ::tools::dist2_to_segment` (squared), `spatial::colour_paint::seg_dist2` (squared, arrays), `urban::geom::dist_pt_seg` (golden) | the three same-signature copies differ: degenerate test `l2 < 1e-18` against `l2 > 0.0`, and `hypot` against `sqrt` of squares. The others differ in what they return | **not merged.** No parity path is involved; the differences are a last bit and a degenerate threshold, and merging would move census numbers that are evidence baselines for no user-visible gain. `urban::geom::dist_pt_seg` is golden-pinned and stays in any case |
| `slope_at` | `cartalith-civ/src/lib.rs`, `climate::windthrow`, `erosion::passes` (one signature); `godot::pack`, `render`, `sample_bridge` (others) | the three same-signature bodies are not text-identical (neighbour selection is written differently) | **not merged in R2.** They may be equal in value; proving it needs an equivalence test per pair, and each sits beside a parity-bound caller. Left with a cross-reference comment |
| Chaikin | `civ::border_terrain::chaikin` (`(f32, f32)`), `urban::geom::chaikin` (`Vec2`, f64) | different element precision | **separate:** a real difference (f32 map geometry against f64 town geometry) |

---

## 7. Causal order (Ruling KL)

Source of the flags: `pipeline_dataflow.md` (stages S1 to S25 of `cartalith_engine::generate_terrain_inner`).
I re-verified at the code the flags the census marked UNVERIFIED and the ones whose verdict depends on a default;
the rest are taken from the census and say so.

### 7.1 Verdict per flag

"Code" in the third column means I read the symbols named; "census" means the flag is the census's reading and
I did not re-open the statements. I read the closing part of `generate_terrain_inner` (from the carve block to
the `WorldState` build) for the order of calls, not every statement of every stage.

| Flag | Real? | Read at | Where it goes (§3) |
|---|---|---|---|
| a1: `apply_orogen_relief`'s lift reads no fold or rock | Real outside the causal belt's drawn zones and in its fade band; inside them CB-8 reads the rock. The stage runs on app worlds (`tect.orogen_relief` is on in `params::defaults`) | code: `orogen_relief_stage` (doc and body), `OrogenInputs`; not `apply_orogen_relief`'s body | Q-9 (park with the belt rows) |
| a2: `orogen_dissect` with `resist`, `climate_k`, `uplift` at 0 | Real, same extent as a1: the stand-in is pinned on every drawn zone cell under causal belts | code for the pinning (the stage's doc); census for the zero arguments | Q-9 |
| a3: uplift patterned on `stress.stress_field` | Real, dormant: `stream.uplift` is 0.0 in both defaults | code (defaults; the `stress.stress_field` argument at the `rock.stream_power` calls) | RX-05 |
| a4: civilisation reads `build_lithology`, not the column | Real | code: the driver calls `cartalith_civ::build_lithology` and names no `geology` member; the readers of `WorldState::geology` listed | RX-04 |
| a5: erosion rock-blind while `geology_processes` is off | By ruling | code: `params::defaults` | not a defect |
| a6: coast distance does not wrap | Real, and wider than the flag: `infer::chamfer_dist` has no wrap argument and about ten call sites | code (signature, callers) | RX-07 |
| b1: `level_land` re-levels | Designed: the hypsometry remap, run under a protect mask of belt skirt and volcanic field | code: call site; census for the effect | not fixed (§3.5) |
| b2: the passes rewrite `field` after the carve block fixed the river products | Real | census; code for the order (carve, then passes, then `refresh_climate`, which refreshes temperature, rainfall and discharge but not the river products) | Q-1 |
| b3: field writes after the last climate and discharge | Real | **code:** after the last `refresh_climate` come `fill_edifice_pits`, `breach_belt_pits`, `late_kinds`, the flood-basalt row, `dry_active_craters`, `lava_benches`, the coast hold | RX-01, waiting on Q-2 |
| b4: the coast hold undoes the carve at river mouths | Real | **code:** the Ruling IH hold lifts every cell that was land at the remap and is at or under the sea to one metre above it, with no exception for river cells; its comment records that the carve cuts such cells. Whether a held river-mouth cell harms anything is not shown | Q-8 (measure first) |
| b5: soft ceiling; b6: S19h replaces the priming climate | Designed | census | not defects |
| c1: `sea0`; c2: `sea_for_scale` | Real approximations of unknown size: `sea0` is a sea level solved before the relief is added | code: the two definitions; census: the size | RX-06 (measure first) |
| c3: two climate refresh orders | Real as an intermediate; **not a defect of the finished world**, whose climate and discharge come from the closing `refresh_climate` | code | not fixed; RX-01 completes it |
| c4: the glacial pass reads a stale `temperature` | Real on the `geology_processes` path only (the priming temperature, by the code's own comment). In the app the pass runs after the post-carve `compute_temperature`, with the velocity pass between | code: both call sites and the temperature writes between them | RX-03 (no default world moves) |
| c5: the column is pre-erosion; its readers | Resolved: save, rock paint, sample card, render, civ's `karst_view` and `rock_view` | code | not a defect |
| `use_gpu` shipped value | Resolved: `false` in `WorldParams::defaults`; the shell's `default_gpu_on()` returns `false` (Ruling HP); a stored preference can turn it on | code | the GPU digest is a gate (§2.3) |

**So the order of work is:** the re-orderings and refreshes that realism asks for land in R1.5 (RX-03 to RX-08,
and RX-01, RX-02 and Q-1 as the owner answers), each its own ruled commit. Then the stage graph below is recorded on the fixed tree, and **no R2 step moves
a stage.**

### 7.2 Making the order explicit without changing output (step T8)

1. **Stage functions.** `generate_terrain_inner` (1 440 lines [code]) and `tectonic_substrate` (about 410) are
   cut into one function per stage of `pipeline_dataflow.md`, called in today's order from a driver of about a
   hundred lines. State passes through one `GenState` struct holding the fields that are locals today. Statements
   are moved, not rewritten; each Mulberry32 stream stays owned by the stage that owns it today; rayon closures
   keep their bodies.
2. **A graph taken from the code, not written beside it.** Two columns, produced two ways. **Writes are measured:** with the `stage-trace` feature (G0-c) every tracked field of `GenState` is hashed at each stage boundary, and a field whose hash changed in a stage was written by it. That is a lower bound (a conditional write that does not fire on the traced world is not seen), so the trace runs over the whole G0-b matrix and the union is taken. **Reads and declared writes come from the source:** each stage function takes `&` to what it reads and `&mut` to what it writes instead of the whole `GenState`, so the borrow checker enforces the declaration, and a small source scan in the test (the stage functions live in one module with one parameter per line) lists each stage's `&` and `&mut` parameters. The two are written to one text file, `stage_graph.txt`, committed beside the test.
3. **The test** regenerates both columns and fails if they differ from the committed file, and it asserts that every measured write is a declared write (measured within declared). So a re-ordering, a new write or a new read shows up as a diff in review and cannot land silently. That is Ruling KL's check in executable form.
4. **The stale-edge list.** From the table the test computes every pair "product P was last computed from field
   F at stage i, and F was written again at stage j > i with no recompute of P". It must equal a committed
   allow-list. After R1.5 the expected entries are only those the owner chose to keep (b2, if Q-1 is answered "leave"). A later fix
   removes its entry in the same commit as its fix; an entry can never be added without a ruling.
5. **The coarse graph stays.** `cartalith_engine::staleness::pipeline_stage_graph` (four nodes: height,
   hydrology, climate, civ [code]) keeps its owner-decided shape; one new assertion checks that every edge of the
   fine graph maps onto an edge or a node of the coarse one.

- **Gate:** the stage trace of the pre-step tree equals the post-step trace at every boundary (the strongest
  identity check available: it compares every field at every stage, not only the end), plus all of §2.3.
- **Acceptance:** no function in `cartalith-engine/src/lib.rs` over 300 lines; `stage_graph.txt` and the
  allow-list committed; timing gate holds.
- **Alternatives:** a `Tracked<T>` wrapper that records reads at run time (rejected for R2: it touches every
  field access and risks the hot loops; signatures give the same guarantee at compile time); leaving the function
  whole and adding only the trace (rejected: reads would stay undeclared).
- **Risk:** medium. The danger is an accidental change of evaluation order when a block becomes a function
  (a moved `let`, a closure capturing by reference instead of by value). The per-stage trace is what catches it.
- **Model:** Opus high, Opus high verifier; Opus xhigh after two gate failures (proposal §6.2).
- **Parameter jitter** (Ruling KL's second half) starts after R4 and uses `stage_graph.txt` as its map.

---

## 8. Thin Godot layer, and the ordered step list

### 8.1 Where each Godot-free piece goes

Crate ranks and the layering rule are in `CRATE_GRAPH_TARGET.md`.

| Piece (today in `cartalith-godot`) | Target | Why there | Step |
|---|---|---|---|
| `params.rs` (2 867 lines: `PARAMS`, `defaults()`, `NOT_OFFERED`, `LOADS_WHEN_ABSENT`, `JS_PATHS`) | `cartalith_engine::params` | its code names only `cartalith_engine` types; every other crate name in it is inside a comment [code: grep of the file] | T1 |
| `compute_civilisation` (1 047 lines), `CivData`, `KeptCiv`, `coarse_ocean_wind_fields`, and what the driver calls inside the Godot crate [code: its body scanned]: `civ_roster_bridge` (no Godot type in the file), the free functions `civ_river_network`, `map_river_network`, `map_river_net`, `harbour_badge`, `recovery_index_map`, `recovery_phase_of`, `remap_after_recovery`, and, through `sea_live_bridge::water_bodies_at`, **`render::water_bodies_floored_balanced` with `LakeBalanceInputs`, `apply_forced_lakes`, `keep_maar_lakes`, `playa_mask`** (they name only civ and terrain items [code]) | `cartalith_civ::pipeline`, and `cartalith_civ::water` for the water-body wrapper | civ already depends on engine for `WorldState` and `CivParams` [code]. The water-body wrapper must move down first, or the driver would depend on the renderer; render then imports it from civ | T2 |
| `render.rs` (16 764 lines), `export_session`, `export_stream`, `export_options`, `lod_worker`, the Godot-free parts of `river_stroke`, `export_raster` and `lod_bridge`, colour | new crate `cartalith-render` | `render.rs` names no other module of the Godot crate and no Godot type [code: grep of `crate::` and Godot type names]; `export_session` none; `river_stroke` has 18 Godot mentions and `export_raster` 45, so those two are cut along a seam [code]. The image codecs (`png`, `tiff`, `jpeg-encoder`, `pdf-writer`, `moxcms`) move with it | T3 |
| save documents: the serde `*Doc` structs of `project_bridge.rs`, `civ_from_project`, `geology_save`, `substrate` | new crate `cartalith-app`, module `project` | they name civ types 273 times and io 91 [code: grep]; `cartalith-io` is below engine and civ, so they cannot go there | T4 |
| session state: `WorldSource`, the `CivData` slot, undo (`undo.rs`), paint, icons, labels, infrastructure, the keyed caches | `cartalith_app::WorldSession` | this is the engine API the shell-side orchestration moves behind | T5 |
| `knowledge_service.rs` | `cartalith_app::knowledge` (the index itself is already `cartalith-knowledge`) | names knowledge, llm, vault only [code] | T5 |
| `asset_store.rs` | `cartalith_app::assets` | names assets and io [code]; putting it in `cartalith-assets` would add an assets-to-io edge for one file | T5 |
| `llm_keystore.rs` | `cartalith_llm::keystore` | names only `cartalith_llm` [code]; its `catch_unwind` stays with it | T5 |
| `bank_site`, the census and bench harness modules | follow their subject: civ-side to `cartalith-civ` tests or `pipeline`, render-side to `cartalith-render` | they are in the cdylib only because the driver was | T2, T3 |

**What stays in `cartalith-godot`:** the `#[gdextension]` entry, the `WorldGen` class with every `#[func]` under
its present name, the `*_bridge.rs` conversion between Variant types and plain Rust, `Gd<ImageTexture>` handling,
and the thread hand-offs that touch Godot objects. A `#[func]` body becomes: convert arguments, call one
`WorldSession` or render function, convert the result.

### 8.2 Shell-side state and orchestration that moves behind the engine API (step T6)

| Shell item | Today | Target | Proof |
|---|---|---|---|
| `plates_for_km` | GDScript rule writing `tect.plates` [code] | `cartalith_engine::plates_for_km`, one `#[func]` | FU-03 |
| `app.gd::_project_documents` | the shell assembles the save's shell-owned slots at save time: overlay adjust, style, journeys, measurements, bookmarks, assistant conversation, settlement types [code] | each owner calls `project_set_document(slot, text)` when its content changes; the session holds the slot map; save is one call. The slot list becomes FU-05's single list | G0-d and the end-to-end probe: archives member-identical |
| `AutoPopulate.run` | calls workspace UI handlers by name [census] | the sequence of engine calls becomes one `WorldSession::auto_populate(options)`; the shell keeps the progress display | `_autopopulate_probe`; G0-b's civ members identical for the same options |
| `colour_paint_tool::_simplify_keep` | feeds saved paint marks [census] | Rust, beside the colour-paint code in `cartalith-spatial` | exhaustive old-against-new on recorded strokes; a difference is an owner question because it would change saved marks |
| `overlay_adjust.gd` | a second port of `render::adjust` [census] | deleted; calls Rust | FU-04 |
| shell stores (`TradeStore`, `SettlementTypeStore`, `LookHistory`, `UndoGroup`, `YearRecordHistory`, `VaultStore`) | static GDScript stores [census] | only the two that author a save document (`SettlementTypeStore`, `TradeStore`) move their document into the session in T6; the others are view state and stay | G0-d |
| the roughly 81 direct `world_gen` calls that bypass `EngineBridge` in 21 files [census] | bypass | routed through `EngineBridge` | G0-e(1), probes |
| label placement and declutter, the 3D pick, camera, quadtree | GDScript | stay: presentation that needs Godot's own metrics and scene [judgement] | none |

**A Rust GUI is out of scope** (owner, 2026-12-20; `POST_REFACTOR_DECISIONS.md` item 4).

### 8.3 The restructuring steps

**T1, `params` to `cartalith-engine`.** Move the file; `cartalith-godot` keeps `pub use cartalith_engine::params`
under its old path so no `#[func]` body changes; tests drop their `#[path]` includes (FU-07); G0-a moves with it.
Gate: switch dump byte-identical, `params_it`, `params_mapping`. Acceptance: no `#[path = "../src/params.rs"]`
left. Alternative: a separate `cartalith-params` crate (rejected: one more crate for one file whose only
dependency is engine). Risk: low. Model: Sonnet high.

**T9, the dev-dependency cycle.** `CRATE_GRAPH_TARGET.md` §3. Sonnet high.

**T7, civ `lib.rs` split.** §5.3. Sonnet high.

**T2, the civilisation driver to `cartalith-civ`.** First sub-step: move `water_bodies_floored_balanced` and its
three helpers from `render.rs` to `cartalith_civ::water` (§8.1). Then move `compute_civilisation` with its present signature and
body, `CivData` and the types it holds; `cartalith-godot` re-imports them. The harnesses that exist only because
of the driver's home (`device_stage_bench`, `fh_r2_baseline`, `g1_baseline`, the censuses) move to
`cartalith-civ`'s ignored tests in the same step or the next, and the gate commands of §2.3 change their `-p`
accordingly (the names stay, so the baseline diff by name still works). Gate: `civ=` and G0-b's civ members,
`fh_r2_baseline`, `g1_baseline`, FX-05's result. Acceptance: a full world plus civilisation is generated by a
test that links no gdext. Alternative: a new `cartalith-world` crate above civ for the driver (rejected: civ
already has every dependency the driver needs). Risk: medium (`civ_roster_bridge`, the water-body wrapper and the driver's helper functions must
be cut along a line the step-time read finds). Model: Opus high, Opus high verifier.

**T3, `cartalith-render`.** First the modules with no Godot type (`render`, `export_session`,
`export_stream`, `export_options`), then `lod_worker` and the Godot-free parts of `river_stroke`, `export_raster` and
`lod_bridge` along the seam where a `WorldGen` borrow becomes a plain argument struct. Gate: `render_it` (23
goldens and its censuses), the frame set, the export probes, the lod_worker timing baseline once recorded.
Acceptance: `cartalith-godot` declares no image codec dependency; render tests build without gdext.
Alternative: put render into `cartalith-app` (rejected: the save code and the renderer change for different
reasons, and render is the larger compile). Risk: medium-high by size (about 30 000 lines), low per statement.
Model: Sonnet high for the pure moves, Opus high for the `export_raster` and `lod_bridge` seams. The midpoint
Fable review follows this step.

**T4 and T5, `cartalith-app`.** T4 moves the save documents and makes one slot list. T5 moves session state in
slices, one `#[func]` group per commit (project and save; civ accessors; undo and paint; caches; knowledge and
assets), each slice turning the group's bodies into `WorldSession` methods that return plain Rust types. `WorldGen`
keeps its 136 fields' worth of state [census] only as one `WorldSession` plus the Godot handles. Gate: G0-d,
G0-e(1) and (2) after every slice, the workflow probes. Acceptance: `cartalith-godot`'s code lines at or below
the census's 38 731 glue lines plus what remains of the mixed 28 539; no `RefCell` cache on the Godot class.
Alternative: leave the god object and only move free functions (rejected: the shell-side orchestration of §8.2
has nowhere to go without a session type). Risk: high blast radius (867 `#[func]`s on `WorldGen` [census]),
which is why it is late, sliced, and guarded by the return-shape dump. Model: Opus high for T4 and the first T5
slice, Sonnet high for the following slices, Opus high verifier throughout.

**T6, shell orchestration.** §8.2. Opus high for `auto_populate` and the document map, Sonnet high for the rest.

### 8.4 Ranking and order

Value = (duplication removed + performance headroom + thin-layer progress) / (risk + blast radius). The inputs
are my judgement on a 0 to 5 scale; the last column is the arithmetic. A ratio favours cheap steps, so the
column "size of the gain" is given beside it: the three large restructurings are worth the most in absolute terms
and are not first by ratio.

| Rank | Step | Dup. | Perf headroom | Thin layer | Risk + blast | Value | Size of the gain |
|---|---|---|---|---|---|---|---|
| 1 | T1 `params` to engine | 1 | 1 | 4 | 1 | 6.0 | small, immediate |
| 2 | X1 exact duplicates | 3 | 1 | 1 | 1 | 5.0 | small; proves the gates |
| 3 | T2 civ driver to civ | 1 | 3 (benches and profiling without the cdylib) | 5 | 3 | 3.0 | **large**: Godot-free end-to-end tests |
| 4 | T3 `cartalith-render` | 2 | 4 (render and LOD benchable alone) | 5 | 4 | 2.75 | **large**: about 30 000 lines out of the cdylib |
| 5 | H1 JS heap and road step | 3 | 2 | 0 | 2 | 2.5 | medium |
| 6 | T6 shell orchestration | 2 | 1 | 4 | 3 | 2.3 | medium |
| 7 | T8 stage functions and graph | 1 | 4 (per-stage timing; the serial floor of Ruling FL item 3 becomes addressable) | 1 | 3 | 2.0 | **large** for Ruling KL |
| 8 | T7 civ `lib.rs` split | 1 | 1 | 2 | 2 | 2.0 | medium; precondition of T2 |
| 9 | T9 cycle and layering test | 0 | 0 | 2 | 1 | 2.0 | small; makes the graph enforceable |
| 10 | M1 small merges | 2 | 0 | 0 | 1 | 2.0 | small |
| 11 | T4/T5 app session | 2 | 2 | 5 | 5 | 1.8 | **large**, and the riskiest: sliced, late |
| 12 | S1 shell duplicates | 3 | 0 | 0 | 2 | 1.5 | small |

**Execution order** (dependencies decide, not the ratio alone):

| # | Step | Model (build / verify) | Depends on |
|---|---|---|---|
| 0 | R2-0 gates G0-a to G0-f | Opus high / Opus high (G0-a, G0-e(1): Sonnet high) | the baseline folder |
| 0.5 | **R1.5** (§3): the defects FX-01 to FX-12, the realism fixes RX-03 to RX-08, and RX-01, RX-02 and Q-1 once the owner has answered; one commit and one verifier each | per §3 | R2-0 |
| 0.9 | re-record every baseline on the fixed tree: digests, stage bench, switch dumps, GUI frames, clippy, the test list | Sonnet high | R1.5 |
| 1 | X1 exact-duplicate sweep (with FU-01, FU-06) | Sonnet high / Sonnet high | then **Fable review 1** |
| 2 | T1 `params` to engine (FU-07) | Sonnet high / Sonnet high | |
| 3 | T9 dev-dependency cycle, layering test | Sonnet high / Sonnet high | |
| 4 | T7 civ `lib.rs` split | Sonnet high / Sonnet high | |
| 5 | T2 civ driver to civ (FU-07) | Opus high / Opus high | T1, T7 |
| 6 | T3 `cartalith-render` | Sonnet high and Opus high / Opus high | T2; then **Fable review 2** |
| 7 | T8 stage functions and graph | Opus high / Opus high | G0-c |
| 8 | H1 JS heap, road step cost | Opus high / Opus high | T7 |
| 9 | T4 save documents (FU-05), T5 session slices | Opus high then Sonnet high / Opus high | T2, T3 |
| 10 | T6 shell orchestration (FU-03, FU-04) | Opus high and Sonnet high / Opus high | T5 |
| 11 | S1 shell duplicates (FU-02, FU-06) | Sonnet high / Sonnet high | |
| 12 | M1 small merges | Sonnet high / Opus high | T2 |
| R3 | optimise: `Router::route` (CB-T, a parked owner row), the serial floor (Ruling FL item 3), lod_worker, the data-layout review | Opus high | T8, T3 |
| R4 | close-out: documents, `[workspace.lints]` (panic denial, `RUSTGIS_STUDY.md` §8), **Fable review 3** | | |

Steps 7 and 8 touch only the terrain-side crates and civ's search code, so they can run beside step 6 or 9 when
the guard's cap allows two lanes: their files are disjoint. Their timing gates are not (one machine), so a timing
run waits until no other lane is building. Timings are on the PC only for now (Ruling LC item 6); the 6T before
and after waits for the owner.

---

## 9. Reviews the proposal's §3.1 and §3.2 ask for

### 9.1 Concurrency and reliability

Thread owners today [census: `census_godot_small.md`]: the GDScript `Thread` that runs generation, `LodWorker`
with its own rayon pool, `spawn_tracked`, the bank and markets pool, the export session and stream threads, and
`gen_watch`. `WorldGen` holds 32 `RefCell` and 47 `Cell` fields and is main-thread state.

Rules for R2:

- **No step changes which thread runs what.** A moved function keeps its caller's thread. `WorldSession` stays a
  single-threaded type (`RefCell` inside, not `Sync`), so the compiler keeps refusing what it refuses today.
- **Snapshots stay snapshots.** What crosses to `LodWorker` and the export threads crosses as owned `Arc` data
  today (`SnapshotInputs`, `OwnedInk`, `OwnedSplat` [code: `export_session`'s imports]); T3 keeps those types as
  the crate boundary.
- **Rayon closures keep their bodies** in every move, because a reduction's association order is part of the
  float result (`render::box_h`'s own comment makes that argument for row parallelism [code]).
- **Panics.** Treated as fatal at the gdext boundary. FX-06 removes the reachable ones before R2; the workspace
  lint that forbids new ones lands at R4, after the moves, as `RUSTGIS_STUDY.md` §8 advises.
- **Serial floor.** Parallelising it (Ruling FL item 3) is R3 work on top of T8's stage functions, with digest
  gates; it is not attempted during a move.

### 9.2 Data layout, allocation, FFI batching (criteria for R3, not R2)

R3 candidates are judged on measurements taken on the R2-finished tree: the per-stage timing that T8 makes
possible; `Router::route`'s repeated flood; allocation counts per stage (fields allocated and dropped inside a
stage that could be reused from `GenState`); and `#[func]` calls per frame from the shell (735 guarded call sites
[census]; candidates for batching are calls made in a loop per settlement or per label). Nothing is changed on a
hunch: each candidate names its expected gain and is kept only if the timing gate shows it outside the baseline's
pooled range.

### 9.3 Data compatibility beyond the project archive

No R2 step changes a format. What must stay readable, and what checks it:

| Data | Check |
|---|---|
| project archives and legacy `.zip` saves | G0-d, the 119 save tests |
| `entities/town_layouts.json` (frozen layouts, `town_freeze::fnv1a64` fingerprints) | G0-d must include a fixture with frozen towns; §4.5's fixed-input hash test |
| asset packs and their content-hash file names | §4.5's fixed-input hash test |
| the vault | `cartalith-vault`'s own tests; the vault is not moved |
| `DccSettings`, export presets on disk, Android storage paths | not touched by any step; the end-to-end probe starts from a scratch APPDATA and from a copied settings file |
| the 200 `PARAMS` keys, 46 `NOT_OFFERED`, 102 `LOADS_WHEN_ABSENT` [census] | G0-a |

### 9.4 Structure metrics (recorded at R0, re-read at R4)

| Metric | Today | Target |
|---|---|---|
| `cartalith-godot` code lines | 123 234, of which 38 731 glue [census] | glue plus conversion only |
| `cartalith-civ/src/lib.rs` | 31 675 lines [census] | under 6 000 |
| longest function in `cartalith-engine` | `generate_terrain_inner`, 1 440 lines [code] | under 300 |
| dev-dependency cycles | 1 [code] | 0 |
| tests including another target's source by `#[path]` | at least 1 [code] | 0 |
| direct `world_gen` calls bypassing `EngineBridge` | about 81 [census] | 0 |
| clippy as configured | does not complete [baseline] | completes; count recorded |
| stale edges in the stage graph | b2, b3, b4, c4 on the R0 tree | after R1.5: only what the owner keeps (Q-1) |

---

## 10. Owner questions, one line each

Ruling LC already decided four things, which are in R1.5 as fixes and not asked again: a regenerate keeps the
user's icons, labels, infrastructure and paint (FX-08); the advisory-flagged dependencies are upgraded (FX-09);
the Windows export excludes probes and `tools/` (FX-04); timings are PC only for now. The realism fixes RX-03 to
RX-08 are scheduled under item 2 of the same ruling and are not questions.

What is left, detailed in §3.3:

| # | Question | Recommended default |
|---|---|---|
| Q-1 | The drawn river network is fixed before the erosion passes reshape the terrain (b2). Leave, re-derive stream order and river mask from the final discharge, or carve last? | Re-derive (option B), after a design read |
| Q-2 | A closing climate refresh after the last terrain write (b3) touches the parked lake-loss row (lake counts can move) and costs time. Land it now, or hold it with that row? | Land now, record lake counts; accept up to 10 % of generation time on the PC |
| Q-3 | RX-04 changes what "re-populate" gives on an old save (the stored civilisation itself is kept). Accept? | Accept |
| Q-4 | Which thousands separator should the whole UI use? | The owner names one |
| Q-5 | Two new crates (`cartalith-render`, `cartalith-app`), and `params` into `cartalith-engine`? | Yes |
| Q-6 | Delete the 14 `#[func]`s referenced nowhere: `timeline_export`, `timeline_imported_counts`, `geojson_inspect`, `knowledge_world_input_json`, `asset_pack_colour`, `route_join_ways`, `is_cancelled`, `is_finished`, `ns_can_undo_rename`, `arc_label_line_width`, `set_river_deltas`, `set_river_meander`, `rock_lod_detail`, `town_frozen_count` [census]? | Delete after the dynamic-reference search, except any named as planned API |
| Q-7 | Only if it happens: `consolidate()` not idempotent; `plates_for_km` or `overlay_adjust` differ between GDScript and Rust | GDScript wins for `plates_for_km`, Rust for `overlay_adjust` |
| Q-8 | The coast hold (Ruling IH) also lifts river-mouth cells (b4). Exempt river cells? | Measure first; exempt only if such cells exist and the coast metrics do not get worse |
| Q-9 | Outside the causal belt's drawn zones the old rock-blind relief still shapes app worlds (a1, a2). Park with the belt rows, or fix now? | Park with the CB-8 moat and BR-6 rows |

One decision in R1.5 is this design's own and the owner can overrule it in a word: FX-10 puts `js_hypot` and
`js_exp` on the parity-bound functions that still use the std ones. It can move every app world (a last bit, and
through it a discrete outcome); the alternative is "leave as audited".

**Why two things the brief named are not questions.** Hashes that feed persisted values: the FNV sites that are
persisted keep their function and get a fixed-input test (§4.5), and I found no `DefaultHasher` value written to
a document, so nothing changes and there is nothing to choose. The Windows export: decided by Ruling LC item 5.

---

## 11. What I did not read

So that nobody takes a verdict above for more than it is.

- **Not opened at all:** the bodies behind engine families F3 (noise), F4 (the chamfer bodies), F10
  (flow routing), F11 (tile stores), F13 (hypsometry); civ families F4, F5, F7 and the two Chaikin bodies (signatures read);
  `way_merge`, `way_join`, `sea_lanes`, urban's `astar`; every colour function (F6); the GLSL
  `shore_field.gdshaderinc`; `refresh_climate`'s body, and the statements inside each closing stage of
  `generate_terrain_inner` (I read their order and the coast hold, §7.1); `orogen_dissect`, `apply_orogen_relief`, `level_land` and `belt::dissect::dissect` (bodies); `climate::tides`; `consolidate`; the 16
  `#[func]` bodies with `unwrap`; `AutoPopulate`; every probe script (file names only); the GDScript families
  F1 to F9 and F13 to F15; `overlay_adjust.gd`; `_simplify_keep`.
- **Opened only in part:** `project_bridge.rs`, `render.rs`, `export_raster.rs`, `lod_worker.rs` (their `use`
  lines and a grep of crate names, not their bodies); `JS_SEMANTICS_AUDIT.md` (§4.1's table and policy, not the
  per-site list of §4.2 and §4.3); `MISTAKES.md` (the trigger index and the four rows the brief named);
  `PERFORMANCE_BENCHMARKS.md` and `PROGRAM_OUTLINE.md` (headings).
- **Reasoned, not run:** FU-01's `rem_euclid` edge (from the body and the documented behaviour of
  `f64::rem_euclid`); the termination of the `city_states` loop; FU-02's 8-bit argument. This run built and ran
  nothing.
- **Grep, not proof:** that no `DefaultHasher` value is persisted; that `params.rs` names other crates only in
  comments.
- **Read partway:** the GUI baseline (`baseline_gui/`): its probe table, the LOD summary and the two batch logs
  while batch 2 was still running. Not recorded when this was written: `river_gap_bars`.

Where a step depends on one of these, its text says "step-time read": the building agent opens the symbol first,
and if the body contradicts this document's assumption it stops and reports instead of proceeding.

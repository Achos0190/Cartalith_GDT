# Review of the R2 preparation (design review 2)

2026-12-23. Read only: nothing compiled, no code changed. Tree: worktree `C:/cw/docs`, branch `r2-prep` (`3fc0226d0`), beside the branches `r1.5-merge8`,
`r1.5-fx10d` and `r1.5-c10-cover`. Reviewed: `README.md` in this folder. `REFACTOR_PLAN.md`, `STATUS.md` and `OUTSTANDING_WORK.md` are not edited; section 8
holds the text to paste.

**Marks.** **[opened]** = I read the code or ran a script over it and the command or symbol is named. **[inferred]** = follows from what I opened, not read itself.
Every count from a script is a **lower bound**: the scripts read text, not types.

## 0. Verdict

**The preparation is sound and its order corrections are right. Start the first batch, with three changes. Change the target of T5 before anyone starts it.**

1. **T5 as planned is the least-guarded work in the whole clean-up, and the largest.** 638 of the Godot class's 873 functions, about 21 900 lines, would be rewritten by hand.
   The gate that is meant to guard them (GT-func) calls 181 of those 638 and not one that changes state; 457 bodies, 16 090 lines, are outside it. A cheaper target gives nearly the same result with a
   proof by script (section 1).
2. **Three harness moves (T2-e, T3-e, T5-f; about 15 500 lines and a new Cargo feature) buy nothing for the product.** Drop them (section 6).
3. **The move checker P-1 is the tool every later proof rests on. As specified it would call some impure moves pure.** Section 4.3 lists what it must compare.
4. **Two holes no named gate covers:** nothing compiles the Android-only code during R2, and a gate whose `-p` changes can pass on zero tests (section 5).
5. The sorting of the hidden switches holds on my sample of 13. One owner question must be asked **before RR-4**, not before RR-5, and its premise needs a
   sentence more (section 2).

## 1. T5: how much of `impl WorldGen` is rewritten

### 1.1 What gdext allows [opened]

- **Several blocks in several files of one crate: yes.** `godot` is 0.5.6 (`Cargo.lock`). Its macro documentation (`godot-macros-0.5.6/src/lib.rs`, "Multiple
  inherent `impl` blocks") allows one primary block and any number of `#[godot_api(secondary)]` blocks. The crate already has 58 of them in 42 files [opened: grep].
  Limits: no `#[signal]` and no `#[rpc]` in a secondary block. `WorldGen` has no `#[signal]` (grep: none in the crate).
- **A block in another crate: no, and not because of gdext.** Rust allows an inherent `impl` only in the crate that defines the type (error E0116). The plan does
  not assume otherwise (§4.1, `name_style_bridge.rs` row: the block "stays"), and README section 5 items 3 and 4 say it. **So all 873 `#[func]` signatures stay
  in `cartalith-godot` for good.**
- **The order of the class's method list can change when files move; nothing reads it.** Each block pushes its registration into one list
  (`__registration_storage`, `inherent_impl.rs`) [opened]; in which order the blocks run I did not read, so take it as not fixed [inferred]. The only reader of the
  method list in the shell is `engine_bridge.gd` (`get_method_list`, looking for `export_raster_png` by name) [opened]. Four probes also call it; I did not open
  them. This closes README section 5 item 4 for the app.

### 1.2 The measurement [opened: `tools/worldgen_census.py`, written for this review]

`python -I tools/worldgen_census.py crates/cartalith-godot/src godot-project/_func_shape_list.txt godot-project`

| What | Count | Body lines |
|---|---|---|
| Fields of `WorldGen` | 141 | |
| ... with a Godot type (`base` and eight textures) | 9 | |
| ... in a `Cell` or `RefCell` | 48 | |
| Methods in `impl WorldGen` blocks | 1 168 | 35 362 |
| `#[func]` | 873 (867 at R0) | 26 491 |
| ... `&mut self` | 353 | |
| ... that name a field directly | 638 | 21 928 |
| ... with no Godot word in signature or body | 224 | 3 664 |
| Helpers (no `#[func]`) | 295 | 8 871 |
| ... with no Godot word at all | 267 | 7 619 |
| ... of them free to move: they name no field that stays and call, also through other helpers, no method that stays | **194** | **5 125** |
| `#[func]`s that GT-func calls | 268 | |
| ... of them `&mut self` | **0** | |
| `#[func]`s outside GT-func | **605** | **18 949** |
| ... of the 638 that name a field: called by GT-func 181, not called **457** | | **16 090** |
| ... whose name stands in no probe script at all | 107 (55 `&mut self`) | 2 115 |

Median `#[func]` body: 19 lines; a tenth are over 61; the longest is `project_open` with 846. The field `civ` is named by 210 methods, `gw` by 196.
The shape list holds 873 `WorldGen` rows (268 called, 605 excluded) and the script finds the same 873.

**Limits of the script.** It does not see a field reached through a local alias, a macro, or a helper that is handed `self` whole. "Stands in a probe script" is a
word match, so the 107 is a lower bound on what no probe calls. "Free to move" is an upper bound: the compiler may find a use the script cannot see.

### 1.3 What it means

The design's target (`REFACTOR_DESIGN.md` §8.1 and §8.3) is: every `#[func]` body becomes "convert, call one `WorldSession` method, convert". That is **638
bodies and 21 928 lines rewritten by hand**, plus a new session method for each. README section 5 item 3 says rightly that P-1 cannot prove it. What is left
to prove it:

- GT-func: 268 read-only functions, 30 of them empty on the fixture world (plan §2). None of the 353 that change state.
- GT-world: it restates the bodies of the `#[func]`s on its four routes; it does not call them (plan, G0-b: "the `#[func]` bodies the routes restate" are not exercised).
- The probes: 107 functions are in none.

**Three targets, with their cost:**

| | A. As planned | B. State and helpers move, bodies stay (recommended) | C. Types only |
|---|---|---|---|
| What moves to `cartalith-app` | all logic | the 120 fields that can go, as `WorldSession`, under their present names; the 194 helpers free to move (5 125 lines) as its methods, text unchanged | the state types and free functions (the first commit of each T5 step) |
| What changes in the 873 bodies | rewritten | only `self.<field>` to `self.s.<field>` and `self.<helper>(` to `self.s.<helper>(` | nothing |
| Proof | probes and GT-func, with the gaps above | **P-1 by tokens** (equal after `self.s.` is read as `self.`), then the compiler | P-1 |
| `WorldSession` can be built in a test | yes | yes | no |
| Lines left in `cartalith-godot` for the class | about 9 000 [inferred: 873 forwarders of about ten lines] | about 30 000 | about 35 000 |
| Risk | high | low | lowest |

**B is the target I would set.** It gives what the session type is for (state that a test can build without Godot, and a home for T6), and the proof is a script.
The logic that stays inside `#[func]` bodies can be thinned later, one group at a time, **only where a test then calls the session method**. That is not
movement for its own sake; A partly is.

How B runs: a field moves into `WorldSession` in the step that moves its type (README's order T5-b, c, e, d). 21 fields stay on `WorldGen`: the 9 with a Godot type and 12 whose type is in a glue file that stays (`city_state_bridge`, `story_bridge`,
`context_pick_bridge`, `regen_bridge`, `bank_site`) [opened, same script], until that type is cut out. A helper moves when every field and helper it names is in the
session; the other 101 helpers stay and take `&self.s`. No moving type has a Godot conversion of its own (grep for `ToGodot`, `FromGodot`, `GodotConvert`: none) [opened].

**What only the owner can decide here:** whether the acceptance "no logic in a `#[func]`" may be relaxed to B (section 9, question 1).

## 2. The hidden switches

### 2.1 The sample [opened]

Ten drawn by `random.seed(20261223); random.sample(NOT_OFFERED, 10)` and three I distrusted (`gen.causal_tail`, `tect.belt_rock`, `geology_carve`). For each:
every line that reads the field outside test files, then the lines in files that are not generation code opened by hand.

| Switch | README says | Readers found | Holds |
|---|---|---|---|
| `lake_inflow_fill` | B, on opening or drawing | `lib.rs`, `render`, `infra_tools_bridge`, `bank_site`, `town_water`, `sea_live_bridge` | yes |
| `urban_coast_any_sea`, `urban_sheltered_surge` | B, on opening | `town_water.rs` only | yes |
| `improved_agrarian_levy` | B, on opening | `civ_military_bridge`, `knowledge_bridge` | yes |
| `hypsometry_ii`, `_il`, `_ki` | B, only while generating | `engine::level_land`, called from `stages::relief::remap_land` and `stages::substrate::causal_height`; see below the table | yes |
| `volc.maar_water_sites` | B, only while generating | `stages/late.rs`; the other hits are tests | yes |
| `volc.age_weathering` | A, with the saved flag kept | `stages/relief.rs`, `stages/late.rs`, and `WorldState::volcanoes_aged` (written in `generate_terrain_inner`) | yes |
| `crater.own_age` | A | `stages/relief.rs` only (grep of the field over the four crates that could read it, uncut); nothing at draw time reads it, so no saved flag is needed | yes |
| `gen.causal_tail` | A | one line in the engine (`tails::tail_causal` or `tail_reference`); `bake_bridge` and `world_digest` hits are tests | yes |
| `tect.belt_rock` | B, only while generating | `stages/substrate.rs`; `project_bridge` and `elevation.rs` hits are tests | yes |
| `geology_carve` | B, only while generating | `stages/carve.rs`; the `project_bridge` hit is a test | yes |

Set check [opened, script over `params.rs`]: `NOT_OFFERED` (49) minus `LOADS_WHEN_ABSENT` minus `R15_FIXES` is empty; 46 hidden keys are in `LOADS_WHEN_ABSENT`,
56 keys there are not hidden. Both match README section 2.4.

**Up to the callers.** The stages run only under `generate_terrain_inner` and `tectonic_substrate`. Besides `generate_terrain`, three public functions of the
engine run the substrate (`orogen_belt_weight`, `belt_zone_map`, `belt_envelope`); outside tests only `peak_refit_harness` calls them. `project_bridge`'s
`impl WorldGen` blocks, which hold `project_open`, call `generate_terrain` nowhere. In the Godot crate's non-test code one function calls it,
`WorldGen::make_world` (`regen_bridge.rs`), reached only through `run_generation` from `generate_sized`, `generate_world_structure_sized` and `regenerate_sized`
[opened: grep with the enclosing function of each hit; harness and test files left out by name]. So "only while generating" holds for the five sampled keys of
that group, and opening an old project makes no land. `refresh_climate_routed` also runs stages; I did not follow it (README files four keys under it).

**Verdict: the sorting is right on this sample.** Not opened: the bodies behind the 13 `urban_*` keys other than the two drawn.

### 2.2 What is missing

1. **The owner question about the 18 keys must come before RR-4, not before RR-5.** RR-4 sorts 620 tests into "stays", "record again" and "goes". A test that
   runs a kernel with one of the 18 switched off lands in another pile once that off-branch is to go. Sorted first and asked later, part of RR-4 is done twice. [inferred]
2. **The question's premise lacks one fact.** The app already offers an old world today's rules: `WorldGen::town_rules_offer` reads
   `params::rules_behind` (Rulings HN, HS and JF; the shell asks in `app.gd`) [opened]. So today the user may decline. Removing the 18 takes that choice away for
   them. The old land does not come back either way, as README says. Put both sentences into the question.
3. **RR-5a needs GT-save's list of allowed keys first.** Removing a `PARAMS` row changes the params member of every re-saved fixture. The plan says the gate has no
   such list (§2, GT-save). Without it the step that removes the three `R15_FIXES` rows is red by design and someone re-records by hand.
4. **More places name the keys than README lists:** `param_catalogue.rs` (the assistant's catalogue names all three `R15_FIXES` keys), `EXCLUDED`, `JS_PATHS`,
   `settle_fixes` with its test `every_fix_switch_is_on_whatever_a_save_says`, and `params_mapping.rs`. [opened: grep]
5. **An old save that still carries a removed key must open.** `apply_as_saved` hands every saved key to `set` and skips what is rejected [opened]; I did not open
   `set`. RR-5a adds one test: a save with `"gen.causal_tail": false` opens, the world is made in the new order, and the next save no longer writes the key.

## 3. The order changes

| Change | Verdict | Basis |
|---|---|---|
| T4 after T5-d | **right** | `project_bridge`'s document code calls `conflict_bridge::{anchor_key, anchor_from_key}` (lines 867 and 876) and names the editors' types. No file of T5-b to T5-e names a T4 file (`module_deps.txt`: only `knowledge_bridge`, which stays, and tests) [opened] |
| `info_tile` with `lod_bridge` | **right** | `module_deps.txt`: `info_tile` names `lod_bridge`, `render`, `sample_bridge` [opened, the list; not the file] |
| FX-10e before T2-a | **right** | `render::keep_maar_lakes`: `(x as f64 - e.cx).hypot(y as f64 - e.cy) <= rr` decides which cells are lake [opened]. `std_maths_ban.rs` on `r1.5-fx10d` exempts all of `render.rs` and names this function as LATER [opened] |
| T1 before RR-4 | **right, and incomplete** | `params.rs` names nothing of its crate, in code or tests (grep of `crate::` over both halves: none) [opened]. **Missing: `with_call_args` and `reference_grid_h`.** The plan leaves their home open (§4.1: "wherever their callers land"). 19 files use them, among them every harness RR-4 will record at app settings. Both name only `WorldParams`. **Move them into `cartalith_engine::params` as T1-b** |

**Cycles.** I gave every file of `module_deps.txt` the target of the plan's §4.1 table with README's corrections and printed every edge that points upward
[opened: `tools/upward_edges.py`]. It ranks 123 files; **14 files with a mixed target ("godot + app" and the like) are not ranked**, because they are cut by hand at
their step. Left over:

- `with_call_args` and `reference_grid_h` (above);
- `regen_keep.rs` to `bake_bridge` and `sculpt_bridge`: README's split of the file settles it;
- `world_digest.rs` to `erode_bridge`: README has it.

`compute_civilisation`'s body (1 061 lines) names of its own crate only `sea_live_bridge::water_bodies_at`, `render::{water_bodies_floored_balanced,
LakeBalanceInputs}`, `regen_keep::{PlaceRecord, Network}` and `civ_roster_bridge` [opened]. `water_bodies_at` is a one-line wrapper [opened]. **No cycle between
civ and render is left, as far as text shows.** A glob import and an unqualified call are not seen.

**`CivData`'s four `impl` blocks must go to civ with the type** (the same rule that keeps `impl WorldGen` at home): `lib.rs`, `civ_religion_bridge.rs` twice,
`urban_bridge.rs`. None names a module bound for render or app by path; the block in `lib.rs` (434 lines) has one line with a Godot type, which T2-c cuts out
first [opened]. Their callees are methods of the same blocks or functions of `cartalith-civ`, with two exceptions that must move at T2-c with them:
`custom_religion_name` (the plan's row for `civ_religion_bridge.rs` has it) and **`faction_rgb_default`** (`lib.rs`; README lists it for T2-d, one step too late).

**Two small gaps in T4's text:** `poi_bridge::PoisDoc` with `pois_to_doc` and `pois_from_doc` is a save document in a glue file that stays; FU-05's single slot
list must name it. `civ_military_bridge::GARRISON_EXPOSURE_SCALE_MIN` and `_MAX` are read by `project_bridge` outside its `impl WorldGen` block (line 3278): they go
to civ with T2-d.

## 4. The first batch

### 4.1 Disjoint, pure, worth it?

| Step | Disjoint | Pure | Worth starting early | Cost in merge conflicts |
|---|---|---|---|---|
| P-1 | yes: new files only | n/a | **yes, first** | none |
| T7-a | yes. No open branch touches `cartalith-civ/src/lib.rs` (`git diff --stat` of the three branches) [opened] | yes: `mod tests` is one block from line 20 802 to the end; no `macro_rules!`, no `static` and no doc test in the file; `std_maths_ban.rs` has no row for it, here or on `r1.5-fx10d`, and scans every file of the crate [opened] | **yes.** `lib.rs` loses about 20 000 of 31 875 lines | none now. **Later: every lane that edits the moved text on a branch cut before T7-a must redo that edit by hand**; git does not follow part of a file. Merge T7-a only when no open branch has edits in that file |
| T1 | **not with T9**: both edit `layering.rs`, and so do merge8 (30 lines) and FX-10d (6) [opened] | yes (section 3) | yes: 11 includes and 21 doubled tests go, RR-4 is unblocked | C-10's switch-on, C-4 and C-7 write `params.rs` afterwards; a whole-file `git mv` is followed [inferred] |
| T9 | see T1. FX-10d adds a line to `cartalith-gpu/Cargo.toml` | yes | modest: a dev-only cycle, legal in Cargo. `cargo test -p cartalith-civ` then builds `wgpu` [inferred] | one line |
| S1-a | yes after merge8 (nine shell files) | **the 22 dead functions: yes. The eleven merged groups: not provable by a script**; a merged helper changes which script is loaded when | dead functions: yes. Merges: wait for RR-2's reference frames | low |

Three corrections:

1. **T1 and T9 are one lane, in this order: merge8, FX-10d, T1, T1-b, T9.** `layering.rs` holds pinned counts (`known.len() == 26`, `GODOT_FREE_CEILING`,
   `ALLOWED_UPWARD_DEV`). `MISTAKES.md`, "Land a ratchet, a pinned count or an allow-list while other lanes run": run it again on the merged tree.
2. **S1-a is cut in two.** S1-a1 deletes the 22 dead functions (proof: each name searched in `.gd`, `.tscn`, `.json`, `.py` and the probes, then the parse check).
   S1-a2 merges the doubled groups and `_pyramid_tiles`, after RR-2.
3. **T7-a also mends prose.** Seven doc comments name `cartalith-civ/src/lib.rs` as the home of a journey or resource item (`garrison.rs`, `landmark.rs` three times,
   `golden_parity_sea_routes.rs`, `cartalith-godot/src/lib.rs` twice) [opened]. Ruling BK: the move fixes the ones it makes false. The two small test modules
   before the planner (`join_cut_end_tests`, `pin_node_onto_trunk_tests`) stay where they are.

### 4.2 The first batch as I would start it

| Order | Step | When | Model (builder / verifier) | Gate |
|---|---|---|---|---|
| 1 | **P-1**, the move checker (section 4.3) | now | **Opus high / Opus high**: every later proof rests on it | its twelve mutants red; a commit against itself green; fails on what it cannot parse |
| 1 | **P-3, three gate repairs** (section 5: Android check, no gate passes empty, one version constant) | now | Sonnet high / Sonnet high | each repair's mutant |
| 1 | **T7-a**, commit 1: `mod tests` to `src/tests.rs`. Commit 2: the planner to `journey.rs` | now | Sonnet high / Sonnet high | P-1; exact test names; GT-bench civ; full suite |
| 2 | **P-2**: `export_digest` as the live export, the clippy list | when a build slot is free | Sonnet high / Sonnet high | GT-export twice, equal |
| 2 | **R4-4**: the 4.8 Android template | before the builds of Ruling LC item 48 | as planned | as planned |
| 3 | **T1, T1-b, T9**, one lane | after merge8 and FX-10d | Sonnet high / Sonnet high | GT-switch, GT-layer on the merged tree, GT-save io route |
| 3 | **S1-a1**: the dead shell functions | after merge8 | Sonnet high / Sonnet high | parse check; touched probes, parent against step |

Not in the first batch: S1-a2, and everything README puts in wave 2.

### 4.3 What P-1 must compare

README's rule is "the same tokens, apart from `pub`, paths and `use`". **"Apart from paths and `use`" is the hole**: that is where a move stops being pure.

1. **Tokens of every item, attributes included.** `#[inline]`, `#[cfg(..)]`, `#[derive(..)]`, `#[serde(..)]`, `#[repr(..)]`, `#[ignore]`, `#[test]`, `#[allow(..)]`
   and `#[must_use]` are part of the item. Doc comments are compared and printed, not failed (their path prose changes).
2. **The item's surroundings.** The `impl` header, the `#[cfg]` on the `mod` line that holds it (41 `#[cfg(test)] mod` lines in `lib.rs` alone [opened]), and
   crate-level attributes. A function that leaves a `#[cfg(test)]` module, or enters one, has changed.
3. **Visibility: only wider, and listed.** `pub(crate)` to `pub` is printed with the item's name. Narrower is red.
4. **Paths: only by a written prefix map.** `crate::render::` to `cartalith_render::` is in the step's map or the step is red. No free pass for "paths".
5. **Which name is meant.** For every name a moved item uses and does not define: if the workspace defines that name more than once, print it for a check by
   hand and require a line in the step's map. This is the real danger: `slope_at` and `lerp` are defined in 6 files, `fnv` in 9, `bil_c`, `box_h`, `box_v`,
   `smoothstep` and `clamp01` in 3 [opened: grep of `fn <name>` over `crates/*/src`]. Some of those pairs are the plan's NEAR rows: same name, different result.
   A glob import in the new home picks one without a word from the compiler. **A glob import in a destination file is printed too.**
6. **Words whose value depends on where they stand:** `env!`, `option_env!`, `module_path!`, `file!`, `line!`, `include_str!`, `include_bytes!`, `include!`,
   `type_name`, and a `log::` call without `target:`. Red unless listed. `env!("CARGO_PKG_VERSION")` is written into exports and GeoJSON at five places
   (`export_raster.rs` twice, `geojson_bridge.rs`, `lib.rs` twice) [opened].
7. **Statics.** Every `static`, `thread_local!`, `OnceLock` and `LazyLock` in a moved item is printed; red if the file is also included by `#[path]` elsewhere
   (two copies of one state).
8. **Order.** A `macro_rules!` must stand before its first use, also across `mod` lines. Field order and variant order are inside the item and covered by 1.
9. **`cfg` and Cargo.** Every feature a moved item names exists in the new crate. The new crate enables the same features of the dependencies the code uses.
   `serde_json`'s `float_roundtrip` is switched on by `cartalith-io` alone [opened]: a test moved into a crate that does not reach `cartalith-io` parses floats with the
   other parser when run with `-p`.
10. **Names reached as strings.** Every moved or deleted function name is searched in `.gd`, `.tscn`, `.json`, `.py`, `.sh`, `_func_shape_list.txt` and in Rust
    tests that read source text. Hits are printed.
11. **Nothing vanishes.** An item taken out with no twin is red unless the step's list says "deleted".
12. **Tests.** Exact names from `cargo test --workspace -- --list` on both commits, with the rename list; the set of ignored tests equal; doc tests counted. A text
    count is not enough: `count_tests.py` and the suite differ by three.

**Doc tests: no danger found.** `cartalith-godot` is `cdylib` only, so its doc examples never ran; in an `rlib` they would. All 13 fenced blocks in its doc
comments are marked `text`, `js` or `gdscript`, and the six largest moving files have no indented block [opened]. P-1 still counts them.

**Mutants it must turn red:** one digit; one dropped line; one swapped operand; a removed `#[inline]`; an added `#[cfg(test)]`; a `use` that now names another
function of the same name; a narrowed visibility; a static that now exists twice; a macro used before its definition; an `env!` moved unlisted; an item deleted
unlisted; a test renamed without a rename line.

**How to build it.** Read tokens with a real tokeniser, not line patterns: raw strings, a brace inside a string, a lifetime against a character. `syn` 2 is
already in `Cargo.lock` [opened]; a small Rust test or example that uses it fails by itself on what it cannot parse. That adds a dev-dependency line to one
`Cargo.toml`. A Python tokeniser of about a hundred lines also does it. The lane chooses and says why.

## 5. What R2 can change with every named gate green

Most dangerous first.

1. **A rewritten `#[func]` body (T5).** Section 1.2: 605 functions outside GT-func, all 353 that change state among them. Closed by target B, where the bodies are
   not rewritten.
2. **Android-only code is never compiled.** About 35 `cfg` lines on the target in `cartalith-godot/src` (`lib.rs` 13, `llm_keystore.rs` 13, `llm_bridge.rs` 3 and
   others) [opened]. T5-a moves the platform helpers (`process_resident_bytes_impl`, `volume_free_bytes`), which have a Windows arm and an Android or Linux arm. Every
   gate runs on the PC. A move that breaks the Android arm is found at the next APK build, weeks later. **Add to every step that touches such a file:
   `cargo check --target aarch64-linux-android -p cartalith-godot`** (a check, not a build to ship).
3. **A gate that passes on nothing.** The plan changes `-p` for GT-coast, GT-bench, GT-world, GT-save, GT-lod, GT-export and GT-info. `cargo test -p X --lib name`
   with a filter that matches nothing ends with exit 0. GT-world's comparator wants every recorded line; the others must be read. **Every gate fails when its output
   has no digest line or fewer tests than its record.** (`MISTAKES.md`: silently-empty golden output.)
4. **A probe run on an old library.** `cargo test` does not rebuild the `.dll` the probes load (`MISTAKES.md`). Until RR-2 the frame gate is "parent against
   step": with one `.dll` for both runs it compares the parent with itself and passes. Each run records the hash of the `.dll` it loaded, and the two differ for a
   Rust step.
5. **A name that now means another function** (section 4.3 item 5). GT-world catches it on the generation path; on a path run only by a rare tool or an export
   option, nothing does.
6. **The ignored harnesses.** T2-e, T3-e and T5-f are checked by "each harness's own digests", which exist only if someone runs them, and they are `#[ignore]`d
   (`MISTAKES.md`, "Put a check behind `#[ignore]`"). Section 6 drops the moves.
7. **A source-reading test that goes quiet** (README section 5 item 1). Add: `rock_column_tests.rs` builds its file list from `CARGO_MANIFEST_DIR/src` [opened], so
   after the move it reads the new crate's folder and may find none of the files it means. It must fail when it reads fewer files than it names.
8. **The version string.** All 20 crates say `0.1.0` today [opened], so `env!("CARGO_PKG_VERSION")` gives the same text in every crate. The day one crate's version
   is raised, exports and GeoJSON written by moved code carry another number than the app. One constant in the engine, used at the five places.
9. **Speed.** Release builds use `lto = "fat"` and one codegen unit [opened], so a crate line costs no inlining in what ships. Test builds use `opt-level = 1`
   without it: GT-time and GT-lod can read slower with nothing wrong. Compare times only from release runs.
10. **Float results do not depend on the crate.** Rust does not reorder or fuse float operations, so a move cannot change a digest by itself. [inferred from the
    language rules; stated because it is the first thing a red digest will be blamed on]

## 6. What is not worth doing

| Step | Verdict | Gain |
|---|---|---|
| **T5 as "rewrite every body"** | **replace by target B** (section 1.3) | 21 928 lines not rewritten by hand; the proof becomes a script |
| **T2-e, T3-e, T5-f** (harness moves) | **drop** | about 15 500 lines not moved; no `test-worlds` feature; GT-bench, GT-base and GT-world keep their `-p cartalith-godot`. The harnesses are `#[ignore]`d measuring tools. They can call the moved code from where they are, because `cartalith-godot` depends on every crate below it. The helpers they share (`generate_world*`, `empty_civ`) stay `#[cfg(test)]` in one crate, which is README section 5 item 6 solved by not moving. No test target includes any of them by `#[path]` (grep of the includes: `params`, `render`, `pack`, eleven others, no harness), so layering rule 8 and T3-f are not held up. Price: `GODOT_FREE_CEILING` exempts these files by name, and "render tests build without gdext" holds for the unit tests only |
| **RR-5b** (`WorldParams::defaults`, 301 call sites in 122 files) | **shrink to a rename of the doc comment** | 301 call sites untouched. **It cannot go anyway:** the app's own `params::defaults()` starts with `WorldParams::defaults(0, 0, 0)` and switches the rules on [opened]. It is the constructor underneath, and "every optional rule off" is still what the tests of the 102 off-branches kept for old saves need. Its doc comment stops calling it the HTML's settings; the fields of the switches RR-5a retires go. This departs from the plan's RR-5 text (section 9) |
| **H1's step-cost helper** | **drop; keep the heap** | six one-line sites (`len * 0.5 * (a + b)`) gain nothing from a shared function, and each is a tie-break risk |
| **R3-1's O-11** | drop | README found it gains nothing in the app |
| **`crate_layering.rs`** | **join into `layering.rs` at T9** | one guard instead of two that every new dependency must edit. The rank rule already refuses an upward edge; an exact edge list adds only noise for a downward one. Deleting a guard is the owner's call (section 9) |
| **T6's auto-populate and document map** | **park** (`POST_REFACTOR_DECISIONS.md`); keep FU-03 and FU-04 | those two remove real doubles (`plates_for_km`, `simplify_keep`). The other half rewrites working shell sequencing behind frame gates only, with no line or speed gain named in the plan |
| **T7 after T7-a** | stop unless a block is closed | within one crate a split saves no build time. Tests out and the planner out take 20 000 lines; the rest is "roads, sites, names", which call each other |
| **T3-f's `params_it` part** | **bring forward into T1** | 21 doubled tests go as soon as the include goes |
| **P-2, R4-4** | bring forward | as README says |
| T3-0 to T3-d (the render crate) | **keep: the main gain** | about 45 000 lines leave the library that every glue change recompiles [inferred: nothing was built] |
| T2-a to T2-d, T4, X1, M1, T9 | keep | |

Build time: I could not compile, so every build-time gain here is inferred.

## 7. Smaller findings

- README T5-a counts 33 `RefCell` fields; the script finds 48 with `Cell<` in the type (`Cell`, `RefCell` and `OnceCell` together). Not a contradiction, a different count.
- README section 4.2: the three tests between 8 084 and 8 081 are untraced. P-1's test mode (item 12) settles it with `--list`.
- T2-e's nine files that use `fh_r2_baseline`'s world makers are the best argument for dropping the harness moves: the feature flag exists only to move them.
- `gen_watch` (D-7): `project_open` calls `gen_watch` five times inside `impl WorldGen` [opened]; it stays glue, so T4 needs no hook.

## 8. Text to paste

**`REFACTOR_PLAN.md` §3.4, after P-1 and P-2:**

> | P-3 | **Three gate repairs.** (1) `cargo check --target aarch64-linux-android -p cartalith-godot` joins the gate set of every step that touches a file with a `cfg` on the target. (2) Every gate fails when its output holds no digest line or fewer tests than its record. (3) A probe run records the hash of the `.dll` it loaded; for a Rust step the parent's and the step's differ. Also one `APP_VERSION` constant in the engine for the five `env!("CARGO_PKG_VERSION")` sites | Sonnet high / Sonnet high | one mutant per repair |

**§3.4, P-1's row, replace "apart from visibility, paths and `use`":**

> ...with the same tokens, attributes included. Visibility may only widen and is printed. A path may change only by the step's written prefix map. Every name the item uses that the workspace defines more than once, every glob import in the new file, every `env!`, `module_path!`, `include_str!` and untargeted `log::` call, and every static is printed and must be in the step's list. The `cfg` of the surrounding `mod` and `impl` is part of the item. Twelve mutants (`refactor-r2-prep-2026-12-23/FABLE_REVIEW.md` §4.3). Opus high / Opus high.

**§3.5, additions:**

> - **T1-b:** `with_call_args` and `reference_grid_h` to `cartalith_engine::params`. T1 also removes `params_it`'s 21 doubled tests.
> - **T1 and T9:** one lane, after merge8 and FX-10d; both edit `layering.rs`. T9 joins `crate_layering.rs` into it (owner's yes).
> - **T7:** T7-a (tests, then the planner) and no further split unless a block is closed. The move mends the doc comments that name `cartalith-civ/src/lib.rs`.
> - **S1:** S1-a1 (22 dead functions) now; S1-a2 (the doubled groups, `_pyramid_tiles`) after RR-2.
> - **T2-e, T3-e, T5-f:** withdrawn. The harnesses stay in `cartalith-godot` and call the moved code; `GODOT_FREE_CEILING` exempts them by name. No `test-worlds` feature.
> - **T4:** FU-05's slot list names `poi_bridge::PoisDoc` too.
> - **T2-c:** `CivData`'s four `impl` blocks go with it, and with them `custom_religion_name` and `faction_rgb_default`; the one Godot-typed line of the block in `lib.rs` is cut out first.
> - **T5 (owner's yes, question 1):** each step moves the state types, then the fields into `WorldSession` under their present names, then the helpers that are free to move (194 by `tools/worldgen_census.py`) as its methods, text unchanged. `#[func]` bodies change only `self.` to `self.s.`; P-1 proves it. A body is thinned later only together with a test that calls the session method.
> - **H1:** the heap only.
> - **T6:** FU-03 and FU-04 only; auto-populate and the document map are parked.

**§3.4, RR-4 and RR-5:**

> - RR-4 starts after the owner's answer on the 18 generation-only switches.
> - RR-5a first gives GT-save its list of allowed keys. It also edits `param_catalogue.rs`, `EXCLUDED`, `JS_PATHS`, `settle_fixes` and `params_mapping.rs`, and adds the test "a save that still carries a removed key opens".
> - RR-5b: `WorldParams::defaults` stays: `params::defaults()` is built on it. Its doc comment loses the HTML. No call site changes.

**§3.6:** R3-1 without O-11.

## 9. What only the owner can decide

1. **T5's target.** May the Godot layer keep the bodies of its 873 functions, with only the state and the helpers moved out, proved by script? Or must every
   body be rewritten into the session, as designed, with 605 of them outside the function gate? **Recommended: the first.**
2. **Start before the last world changes?** README question 1. **Recommended: yes**, for the batch of section 4.2.
3. **The 18 generation-only switches** (README question 2), asked before RR-4 and with the fact that the app offers the update today and the user may decline.
4. **Drop the three harness moves and park half of T6?** They are in the plan the owner approved. **Recommended: yes.**
5. **One layering guard instead of two.** **Recommended: yes.**
6. **`WorldParams::defaults` stays** (section 6, RR-5b), against the wording of RR-5 under Ruling LE. The HTML path and its switches still go. **Recommended: yes.**

## 10. Not checked

- Nothing was compiled, so "pure" and "no cycle" mean: as far as text shows.
- The claims of README I took over without opening the code: the X1 bodies, the T3 line counts, the 128 doubled test names, T6's shell callers, the S1 list.
- C-4, C-7, C-9 and OG-11d have no branch; their files are the plan's.
- Whether the PC has the `aarch64-linux-android` target and NDK for `cargo check` [inferred from the APK builds made here].
- `params::set`'s answer to an unknown key.
- Target B's borrow checking: field paths through `self.s` borrow apart as before [inferred]; a first trial on one group (name styles: 21 methods) settles it quickly.
- Every number here comes from reading text. Nothing was built, run or timed.

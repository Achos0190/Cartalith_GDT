# CB-9 prep: making the causal mountain belts the default (2026-12-20)

Read-only preparation at `77c0267c`. **Nothing in the tree was changed.** One measurement was made on a throwaway
worktree (the three defaults below flipped, `python -I cartalith-native/tools/par_test.py --workers 3`, 531 s, worktree and
target dir removed afterwards): it is the source of section 2's "will move" list. CB-9's definition is
`MOUNTAIN_BELT_REALISM_STUDY.md` section 11.7 (row CB-9) and 11.6; the rulings are KM O4 (one flip), KS, KW (d), KX, and
LA (ai), (aj), (am), (an), (ao) in `LARGE_ITEM_RULINGS.md`.

**What CB-9 ships:** `tect.belt_causal` + `tect.belt_sheets` + `tect.belt_rock` on in `params::defaults`, with
`tect.belt_folds` (already on) and `tect.belt_zones` (already on). The harness arm `cb9` in `peak_refit_harness.rs`
`ki_arm` is exactly that set.

**Order constraint.** Two Opus lanes are still changing `hypsometry::remap_land_heights_on` (the levelling that
`level_land` calls) and CB-6's `fill_own` (Ruling LA (ao): enclosed basins inside belts keep their lakes). The flip lands
**after both**: every belts-on number below (digests, lake counts, medians) is only final once they have. Steps 1-3 of
section 6 touch only tests and harness arms and can be done before, if no lane has those files open (check
`git diff --stat` in each lane's worktree for `tests/coast_detail.rs`, `tests/mrb_belts.rs`, `src/peak_refit_harness.rs`;
the hypsometry lane is the likely one to touch the last).

---

## 1. Exactly which defaults flip, and where

### 1.1 The flip (three lines)

`cartalith-native/crates/cartalith-godot/src/params.rs`, function `defaults()`:

| Line (symbol) | Now | After |
|---|---|---|
| `p.tect.belt_causal = false;` | off | `true` |
| `p.tect.belt_sheets = false;` | off | `true` |
| `p.tect.belt_rock = false;` | off | `true` |

Rewrite the three comments above them (they say "off here too until CB-9" / "until the owner says"): cite Ruling LA (am)
and the CB-9 commit. **`WorldParams::defaults` in `cartalith-engine/src/lib.rs` (`belt_causal: false`, `belt_sheets: false`,
`belt_rock: false` in the `TectonicParams` literal) stays false**: that is the parity boundary (section 2.3).

Nothing else needs to flip. `tect.belt_zones` and `tect.belt_folds` are already `true` in `params::defaults`; the engine
reads sheets and rock only under `belt_causal` (`generate_terrain_inner`'s `StructureInputs { sheets, rock }`, the `warp`
and `beds` lines), so the three are one switch in effect.

### 1.2 Where it reaches, and where it does not

- Only a World Structure map with a planet frame (`belt_causal_planet_anchor`'s condition: `world_structure.enabled &&
  tect.belt_zones && (p.world || planet_window_on)`). **Classic** (`world_structure.enabled` false, which is the
  `params::defaults` state and the New World dialog's empty `_archetype`) never reads it: byte-identical, proved by
  `hypsometry_kq.rs`'s `same(&world(707, 800.0, false, ...))` line and by the engine's `belt_causal_moves_only_belts_drawn_in_zones`.
  The Earth-like archetype and every named archetype (`WorldGen::apply_archetype` only writes the five World Structure
  numbers; it never writes a belt key) take the causal belts.
- The toggle: `ParamSpec` row `tect.belt_causal`, label **"New mountain ranges (early version)"**, offered (not in
  `NOT_OFFERED`, Ruling KV (a)); catalogue gate in `param_catalogue.rs` (`("tect.belt_causal", "world_structure.enabled", true, ...)`),
  catalogue description string `("tect.belt_causal", "On: ranges narrower and lower, shaped from how their plates met;
  unfinished, rivers can run in parallel. Off: today's ranges.")`. **Recommended:** keep it offered (so the owner can
  go back to the stamped ranges; offered count stays 148, `PARAMS.len()` 200, `NOT_OFFERED` unchanged, and
  `param_catalogue.rs`'s pinned list does not move), drop "(early version)" from the label, and rewrite the description
  (it now says "unfinished, rivers can run in parallel", false after CB-8). The shell has no code of its own for it: the
  Tectonics panel builds from `PARAMS`; `grep belt_causal godot-project` finds nothing. **Owner/builder decision, not
  made here:** hiding it instead means `"tect.belt_causal"` into `NOT_OFFERED` (offered 148 to 147, and
  `param_catalogue.rs` line ~572 pins the whole list) and into `param_catalogue::EXCLUDED`. Ruling KV (a) offered it only
  as an early version; no ruling says to withdraw it.
- Half-pipeline hazard of the kept toggle: a save made between CB-4 and today carries an explicit `belt_causal: false` and
  explicit `sheets/rock: false` (or no sheets/rock key). Turning the toggle on in such a world gives causal belts without
  sheets or rock, a state the app does not ship. Cheapest fix: the `tect.belt_causal` row's `set_fn` also sets sheets and
  rock (`|p, v| { p.tect.belt_causal = v != 0.0; p.tect.belt_sheets = v != 0.0; p.tect.belt_rock = v != 0.0 }`), if the
  round-trip tests accept a multi-key setter; otherwise accept and document. Ask, do not guess.

### 1.3 The save rule (verified at the symbols)

`params::LOADS_WHEN_ABSENT` already holds `("tect.belt_causal", Bool(false))`, `("tect.belt_sheets", Bool(false))` and
`("tect.belt_rock", Bool(false))`. **No edit there.** Semantics (`params.rs`: `LOADS_WHEN_ABSENT`, `apply_saved_state`,
`restore_new_world_rules`, `rules_absent_from`, `rules_behind`):

1. A save **without** the key loads the row's absent value, `false`, into the live table: it regenerates as it was made.
2. A **new world** (Create, import, generate at another seed) calls `restore_new_world_rules`, which writes every
   Bool row back to `defaults()`: so after the flip a new world made after opening an old save gets the belts on. A
   user who turned a rule off by hand this session (`rules_chosen`) keeps it off.
3. A save **with** the key (every save written since CB-0 carries `tect.belt_causal`, and `belt_sheets`/`belt_rock`
   since 2026-12-20) loads exactly what it has. Saves with `belt_causal: true` from the owner's early-version trials and
   no sheets/rock keys load sheets and rock off, as they were generated; Ruling KV (c) already says such a world does not
   regenerate the same after CB-6 to CB-8.
4. The old-save offer card (`WorldGen::town_rules_offer`, `rules_behind`) will now list the three keys for a save that
   lacks them ("This world was made by older generation rules - update?"), because the live value is the absent value
   while `defaults()` differs. Update regenerates the terrain with the new belts. That is the existing Ruling JF
   behaviour (it already does this for `tect.orogen_relief`, `lake_balance`...), not new design. Check the card's note text
   (`app.gd` `_rules_offer_note`, six names then "and N more") reads sensibly with three more labels:
   "Folds in the mountain belts" is not among them; the three labels are "New mountain ranges (early version)" (rename,
   above), "Thrust sheets on wide mountain flanks", "Rock types in mountain belts".

**Test to add (a literal, not the constant against itself):** a save-without-the-keys test in `params_mapping.rs` beside
`an_old_save_without_border_friction_is_offered_it` (`old_save_without(&[...])`, `offer_for`): after `apply_saved_state`
the three are `false`, `rules_behind` lists them, applying the listed defaults leaves nothing to offer, and a generated
Earth-like 800 km window from those params has the height digest of the **pre-flip build** (record the `f1`/`k1`
digest from the current `main` before touching anything; paste the literal). Mutants: `LOADS_WHEN_ABSENT`'s row to
`Bool(true)` (red); `apply_saved_state` skipping absent keys (red).

---

## 2. What moves, and how each regenerates

### 2.1 Measured on the throwaway flip (par_test, 7 598 tests, 531 s): **4 failures, all expected**

| Test (file) | Why it moves | Fix |
|---|---|---|
| `exactly_the_ruled_divergences_ship_at_the_app_boundary` (`tests/params_mapping.rs`, assert near line 1748, plus the two after it for sheets and rock) | asserts `!app.tect.belt_causal`, `!app.tect.belt_sheets`, `!app.tect.belt_rock` | Change to `app.x && !parity.x` (as the `belt_zones`/`belt_folds` lines above do). **This test panics at its first failed assert, so the asserts after it were not reached.** The `neutral` block later in it (near line 1850, `neutral.tect.belt_zones = false` ... `assert_eq!(neutral, parity)`) must gain `neutral.tect.belt_causal = false; neutral.tect.belt_sheets = false; neutral.tect.belt_rock = false;` or it goes red next. Run it after the edit and read the second panic. |
| `project_bridge::tests::a_new_world_after_opening_a_pre_ruling_er_archive_is_made_by_the_app_rules` (`src/project_bridge.rs`, `want` list near line 8369) | the restore now puts three more rules back | add `"tect.belt_causal"`, `"tect.belt_sheets"`, `"tect.belt_rock"` to `want` (it is sorted afterwards). Also check the `assert_eq!` tuple above it names the app's values for the rules the fixture predates; add the three there too |
| `hypsometry_kq::a_mostly_protected_belt_world_keeps_its_deep_hollows` (`tests/params_it/hypsometry_kq.rs`) | its `world()` builds on `params::defaults()`, so both arms are now belts-on and the remap under test does not run under `belt_causal` (Ruling LA (an): "`hypsometry_kq` does not run under `belt_causal`"); measured "deep pooled cells: off 9 on 9" | pin `p.tect.belt_causal = false` (and sheets, rock) in the file's `world()` helper: the tests are about the belts-off remap and their literals (1 vs 1 203 cells, 2026-12-15) stay |
| `hypsometry_kq::reachable_medians_shut_belts_and_classic_worlds_do_not_move` (same file) | the premise `belt_zone_map(&world(1, 800.0, ...)).is_none()` fails: with `belt_causal` the shut gate draws the front tier | same pin; do not change its literals |

Everything else in the suite passed, including `param_catalogue.rs` (counts and `NOT_OFFERED` list are unchanged because
the toggle stays offered; if the toggle is hidden, `PARAMS.len()` 200, `offered.len()` 148 and the `NOT_OFFERED`
literal at line ~572 move) and the LLM/assistant corpora tests. The Rust suite is therefore **not** where the
flip hurts; the ignored harnesses are (2.2), because they are measurements that silently change meaning.

### 2.2 The ignored measurements and harness arms (they pass vacuously and silently change what they measure)

All are `#[ignore]` and build on `params::defaults()`, so after the flip every "belts off" arm is belts-on, with no
failure. **Pin them in the same commit, before the flip is believed:**

| File and symbol | What changes | Pin |
|---|---|---|
| `tests/coast_detail.rs` `world_params` | sets `belt_folds` and `belt_causal` per arm (`belt_causal = arm == "c0"`), so `b1`, `w1`, `k1`, `f1` stay belts-off **and bit-identical**; but `belt_sheets` and `belt_rock` are not set, so `c0` becomes the CB-9 world and its 6 digests move | add `p.tect.belt_sheets = false; p.tect.belt_rock = false;` for every arm and a new arm `c9` (sheets and rock on). Then `c0` keeps its pre-flip meaning and `c9` is the new one |
| `tests/mrb_belts.rs` `world_params` (`p.tect.belt_causal = arm.split('+').next() == Some("c0")`, modifiers `+sh`, `+rk`) | `+sh` and `+rk` set sheets/rock true: with them true by default `c0` plain silently includes them and the modifiers do nothing | set `p.tect.belt_sheets = false; p.tect.belt_rock = false;` before the modifier loop, so `c0` = CB-8's rock-free arm and `c0+sh+rk` = what ships |
| `src/peak_refit_harness.rs` `ki_arm` (arms `kq/earth`, `il/earth`, ...) | every `*/earth/*` arm becomes belts-on; the KI/IH/II/IL records (the "before" column) are belts-off | add a change `"legacy" => (belt_causal, belt_sheets, belt_rock) = (false, false, false)` (after `earth`) and keep `causal` and `cb9` (now `cb9` equals the default; keep it as a label). Update the doc comment that says "off in `params::defaults` until CB-9" (two places, `measure_cb9_belt_effects`'s doc too) |
| `tests/params_it/nwprev_cost.rs` (`app_params`), `tests/ki_frames.rs`, `tests/mountain_relief.rs`, `tests/render_it/*` (Earth-like ones), `src/fh_r2_baseline.rs` `generate_world_tuned` | built on `params::defaults()`; any of them that sets `world_structure.enabled` is now belts-on | grep each for `world_structure` (the 25 `src/` and 89-file `tests/` hits are mostly Classic and unaffected); pin or accept per file, and note the choice in the commit |
| `_newworld_rules_probe.gd` (`LOADED_OFF`/`APP_ON` lists, fixture `project_pre_substrate_2026-09-24.zip`) | lists the rules the old fixture predates; the three belt rules are not in it, so it still passes | optional: add the three keys to both lists (they load off from that fixture and are on in the app); then a mutant (a row left false) is red |

### 2.3 The 18 switch-off digests

`COAST_WORLDS=region800,region3200,world40k COAST_SEEDS=12345,4242,71077345 COAST_ARMS="k1;f1"` (3 worlds x 3 seeds x
2 arms = 18 lines; the reference lines are `causal-belts-arc-cores-2026-12-15/harness/id_new_coast_digests_final.txt` and
`causal-belts-cb6-rust-2026-12-20/harness/coast_digests_switch_off.txt`, which CB-7 and CB-8 matched line for line).
Command: `cd cartalith-native && COAST_WORLDS=... COAST_SEEDS=... COAST_ARMS="k1;f1" cargo test --release -p cartalith-godot --test coast_detail -- --ignored --nocapture measure_coast_detail`; compare the `height digest` after stripping the `| generate N ms` suffix.

- **After the flip they must still be identical**, because `world_params` pins `belt_causal` per arm. They are **not**
  "the belts-on identity": they remain the belts-off identity and are the proof that the switch-off path survives the
  flip. Run them before and after the flip, same machine, same command.
- **The belts-on identity is new.** Record `c9` (after step 2 above) for the same 18 world/seed combinations
  (`COAST_ARMS="c9"`: 9 lines) and keep them as `harness/coast_digests_cb9.txt` in the CB-9 evidence folder. Their
  literal values are pinned **after** the two Opus lanes land (the levelling and `fill_own` both change belts-on output),
  and only in the evidence folder, not in a test (a digest in a test would assert the engine against itself).
- The pre-flip `c0` digests (belts-on without sheets and rock, the CB-8 state) are not to be kept: CB-8's README
  recorded them for CB-8's acceptance.

### 2.4 What must NOT move: the JS parity goldens

All `golden_parity_*` tests (`cartalith-terrain/tests/golden_parity_world_structure.rs`, `cartalith-civ/tests/civ_it/golden_parity_*.rs`,
`cartalith-assets`, `cartalith-godot/tests/golden_parity_{render,npr,tile_biome}`) build their parameters from
`WorldParams::defaults(...)` in their own crates; `cartalith_godot::params` is compiled into only the godot crate's
tests and `src/`, and none of the `golden_parity_*` files names `params::`. So they cannot see `params::defaults`.
They stay pinned by:
1. `WorldParams::defaults` keeping `belt_causal/sheets/rock: false` (and `belt_zones/belt_folds: false`);
2. `params_mapping.rs`'s `exactly_the_ruled_divergences_ship_at_the_app_boundary`, whose `!parity.tect.belt_causal`
   (and sheets, rock) asserts stay, now as `app.x && !parity.x`, and the `neutral == parity` comparison (2.1);
3. the engine tests `belt_causal_moves_only_belts_drawn_in_zones` (`parity baseline has no causal pipeline`) and
   `belt_zones_move_only_maps_with_a_planet_frame`.
**Mutant for the pin:** `belt_causal: true` in the `TectonicParams` literal of `WorldParams::defaults` (`lib.rs` near line
2349) must turn `exactly_the_ruled_divergences...` and the engine test red; run it with a Python exact-literal
replacement (occurs once, restore in `finally`), never sed. Also add the flip's own mutant: `params::defaults`'
`belt_causal` left `false` turns the new `app.tect.belt_causal` assert red.

### 2.5 Evidence and docs that become "before" columns or need text

- Section 11.6: BR-2, BR-3, LB-4 and KF evidence lines become the "before" column; re-run the Rulings IE-KI table
  (section 11.6, "Harness function" column: `measure_peak_refit`, `measure_height_distribution`, `measure_lowland_lakes`,
  `measure_lowland_climate`, `measure_lowland_remap_il`, `measure_frozen_ki`) as a World Structure arm,
  switch off against on (`legacy` against default), five seeds, 800, 1 200, 2 400, 3 200 km and the planet. KW (d)
  already did this for medians (`kw-d-heights-2026-12-20/`, `ki_cb9.txt`); re-run it after the two lanes land because
  the remap lane changes the arm that prints them. Karst's and the carve's bars (LB-B7) are owed ("not run",
  CB-7 README section 8) and the study says CB-9 re-runs them.
- Docs: `GENERATION_PARAMETERS.md` (the three rows near lines 578-580 default column, plus the count sentence at line 32),
  `DECISIONS.md` section 7p (a "switched on by CB-9" line after the KF one near line 1088), `STATUS.md` (the Ruling KV
  line near 1737 says "still off by default"), `PROGRAM_OUTLINE.md` (line ~98 and the "last refresh once CB-9 and
  LA (ao) land" item in `OUTSTANDING_WORK.md` 4a), `OUTSTANDING_WORK.md` rows moved to `archive/OUTSTANDING_DONE_LOG.md`,
  and `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.7 (the sentence "It is also off in `params::defaults` until CB-9").
  Comments to fix in code: `params.rs` (three default comments, the `belt_zones` comment "off here until CB-9", the
  `ParamSpec` comments "off for new worlds until CB-9"), `coast_detail.rs` and `mrb_belts.rs` module docs ("as
  `params::defaults` does until CB-9"), `peak_refit_harness.rs` (lines ~695-745, ~964).

---

## 3. Probes and tests that assume the old stamped belts; Classic; export estimate

- **Stamped-belt assumptions found:** `hypsometry_kq.rs` (two tests, 2.1) and the harness arms of 2.2. No `.gd` probe or
  shell script reads `belt_causal`, `belt_zones` or "New mountain ranges" (only `world_workspace.gd`'s text "Mountain-belt
  shaping ... has no dials", which stays true). `grep -rn "belt" godot-project/_*probe.gd` finds only `_zoomhud_probe.gd`
  (check it names the belt only as a word).
- **The New World preview** (`cartalith_engine::preview::preview_field`, drawn by `new_world_dialog.gd`, with
  `PREVIEW_DISCLAIMER` quoting "Classic's coastline agrees closely (about 97-98 % in measured runs); low-land arc ..."):
  `preview_field` runs the substrate, which is where the causal belts and the sea level solved "after the volcanoes"
  (CB-4) live. Two things to re-measure with `tests/params_it/nwprev_cost.rs` (ignored, `--ignored --nocapture
  --test-threads=1`, its doc has the command): the preview's latency with belts on (the New World dialog calls it per
  slider move) and `nwprev_overlap`'s land/ocean agreement for the Earth-like archetype. If the agreement or the
  latency leaves what the disclaimer and the dialog's debounce assume, say so before landing; Classic (the dialog's
  default) is untouched.
- **Classic archetype:** no change in output (section 1.2). A test already pins it for the remap
  (`same(&world(707, 800.0, false, ...))`); add one more for the belts: a Classic `params::defaults()` world's height digest
  against the pre-flip build's, same literal source as 1.3.
- **Export size estimate:** `export_raster.rs` `estimate_file_bytes` / `estimate_jpeg_file_bytes` are closed-form models of
  `(w, h, gw)` only (`FILE_BYTES_PER_PX` 1.137, decay 0.162, grid exponent 0.11; JPEG q90 0.201); they read no terrain,
  so no test moves (`estimate_file_bytes_tracks_the_measured_exports` reads a table of measured files). What can move is
  how well the model fits belts-on worlds: its fit (`export-estimate-2026-12-20/`) is -17.8 .. +10.7 % over 29 PNGs on
  a 1 200 km world at default look. Evidence already in hand: the owner's eye-review set on the same build, 8192 px JPEG q90
  (`C:/cw/review_2026-12-20/README.md`, not committed), belts on against off: 6.27 vs 6.41 MB (800 km 4242), 5.49 vs 5.42
  (1 600 km 71077345), 4.68 vs 4.83 (3 200 km 4242), 4.70 vs 4.84 (3 200 km 12345), 3.38 vs 3.37 (world): -3.1 % to
  +1.4 %, well inside the model's residual band. So **no refit is expected**; the builder confirms with
  `_exportestimate_probe.gd --widths 2048,8192 --grids 2048 --seeds <two Earth-like belts-on worlds>` (needs a rebuilt
  DLL; compare its `est` and `file` columns with `m1.txt`/`m2.txt`) and refits with `fit2.py` only if a row leaves
  -17.8 .. +10.7 %.
- **Tile path** (`elevation.rs`: `world_elevation_tile`, `world_elevation_tile_conformed`, `conform_tile_in_place`):
  reads the finished world field (`state.field`) and no belt switch (`grep belt elevation.rs` is empty); its tests use
  their own params. The study's "tile path's entry points" and "volcanoes after dissection" (CB-9 row, stage 8) are
  therefore checks, not builds: the builder confirms at `generate_terrain_inner` that volcano stamping (`late_kinds`, the late breach) runs on
  the dissected field in the belts-on branch (the CB-4 text in the engine says the late breach takes the zones), and
  that a tile of a belts-on world conforms to its neighbours (the existing `a_conformed_tile_agrees_bit_for_bit_with_its_coarser_neighbour` family).
  Fine belt detail on tiles is BR-6, after the refactor (Ruling LA (s)); do not start it.

---

## 4. Performance

Method rules (MISTAKES.md "Quote a timing"): median with min..max, harness alone, quiet machine, `generate N ms` from
`mrb_belts` / `coast_detail`, no point estimates in comments.

- **CB-7** (`causal-belts-cb7-rust-2026-12-20/README.md` section 6, quiet machine, two runs each): CB-8 with the rock
  1.22 and 1.13 times CB-8 rock-blind; **whole world 1.11 times (3 200 km 4242: 7.8 s to 8.7 s) and 1.09 times
  (800 km 71077345: 11.3 s to 12.2 s)**.
- **CB-8** (`causal-belts-cb8-rust-2026-12-20/README.md` section 8): five repeats, machine at 100 % load on 21 of 30 samples,
  3 200 km 12345: switch off 8.0 s (7.3..50.8), CB-8 59.9 s (10.3..144.5), CB-8 over off 2.84, 1.34, 1.50, 8.32, 1.46,
  **median 1.50**; planet 12345: off 10.8 s (6.5..12.7), CB-8 12.0 s (7.4..17.2), median 1.19. On the two quietest
  repeats CB-8 adds 34-46 % at 3 200 km. CB-8's own erosion is 1.9-8.5 s at 3 200 km, 3.6-9.9 s at 1 600 km, 3.4-15.6 s at
  800 km (120 sequential steps). **CB-T (at most 1.5 times the switch-off arm) is therefore not shown to be met**; its
  README (section 8 and its closing list) owes a quiet-machine re-measure. That re-measure is a CB-9 entry bar.
- **Not recorded:** a phone (OnePlus 6T or Pad) generation time with belts on. The Pad and 6T have no belts timing in the
  evidence read. At 2 048 cells a 3 200 km world costs about 8-9 s desktop with CB-7 on a quiet machine; the phone is
  slower by a factor nobody has written down for this pipeline. If the owner wants it before the APK, the builder times
  one 1 600 km Earth-like world on the Pad (adb install -r only, one agent per device, per the device rules in the standing brief),
  belts on and off, three runs each, and records min..max. Not required for the flip itself.
- **Steps:** (1) on a quiet machine: `MRB_ARMS` for `f1` against `c0+sh+rk` (the CB-9 world) on 3 200 km 12345, 800 km
  71077345, planet 12345, 5 repeats each in one process, medians with min..max; (2) the 2 048-cell New World preview
  (`nwprev_cost`, section 3); (3) the full `generate_world_structure_sized` through the app on the desktop at 2 048 for the
  five review worlds, belts off against on (`_review_probe.gd`-style, scratch, one run each, wall seconds). If
  the median ratio is over 1.5, that is a report to the owner (Ruling KS gate), not a silent ship; the CB-8 README names
  the speed-ups (routing every few steps, a cheaper flood) as changing the erosion and needing the Python comparison.

---

## 5. The owner's eye review: a small frame set (screen size, not high resolution)

The belts already passed the owner's eye at 8K (Ruling LA (am), "Couldn't find a nay"). What is deferred to CB-9 is the
**lakes and pits** (LA (ai) 2, (aj), (an), (ao)). The frames below are for those, small and in pairs.

**Worlds** (from the evidence READMEs), each as `belts off (legacy)` against `belts on (the default)`:

| World | Why | Read from | Before (lake cells, belts off, `kq`, 384 cells) | Look at |
|---|---|---|---|---|
| 12345, 3 200 km | LA (aj): pits 4-7 km deep inside the mountains (a 369-cell slot floored at -2 275 m, rims ~4.8 km); land-locked seas (LA (h)); CB-R2 `2+` (2.09 to 2.75) | CB-8 README | not in the 384 table | the pits and seas: do they read as basins in a range (Altiplano, Tarim) or as holes? |
| 71077345, 800 km | LA (an): 445 lake cells to 0-1 at 384; levelling fix gives 701 to 4 124 at 2 048 | `cb9-belt-effects-2026-12-20/README.md` section 1 | 5 / 449 | the plain behind the coastal range drains to the sea: right; are there intermontane lakes inside the broad range |
| 4242, 800 km | LA (an), (ac): lakes 7 / 78 to 10 / 46; the frozen land question | same, section 3 | 7 / 78 | lake count in the north (the review set said "ON loses most lakes in the north") |
| 4242, 1 600 km | frozen land 7.9 % to 1.0 % at 384, 1.70 % to 2.29 % at 2 048; lakes 441 / 23 326 off, 293 / 17 188 on | same, section 2 | 29 / 455 | one long snow crest instead of the stamped ridge; lake loss on the old range's flanks |
| 42, 3 200 km | LA (ao): 75 lake cells with `fill_own`, 207 without | same, "Left for the owner" | 4 / 128 | **after the `fill_own` lane lands**: do enclosed high basins hold lakes or, in dry climate, salt flats |
| 31337, 3 200 km | belts on 12 / 1 786-1 799 against 6 / 673 off; the snowfield texture lost under CB-0 (Ruling KN) | same | 6 / 673 | lake density and the snowfield |

**Frames** (two kinds, both small):

1. **Lake maps, the harness's own** (`measure_cb9_belt_effects`, lakes cyan, frozen land white, ocean blue, height ramp):
   `cd cartalith-native && CBX_WORLDS=12345:3200,71077345:800,4242:800,4242:1600,42:3200,31337:3200 CBX_ARMS="kq/earth/legacy;kq/earth" CBX_GW=1024 CBX_FRAMES=C:/cw/cb9_eye/frames cargo test --release -p cartalith-godot --lib -- --ignored measure_cb9_belt_effects --nocapture --test-threads=1`
   (needs the `legacy` change of 2.2; before that arm exists use `kq/earth` for off and `kq/earth/cb9` for on on the
   current tree). 1 024 px wide: 12 PNGs, each well under 1 MB. It also prints the `CBX` rows (lake cells and lakes,
   4-connected, and what became of the first arm's lake cells).
2. **The app's own look**, belts on only, at screen size: the review probe's flow (`generate_world_structure_sized(seed,
   km, 2048, 1311, "earth")` then `export_image(out, {"width": 2048, "format": "jpeg", "quality": 90})`, as
   `C:/cw/review_2026-12-20/hi/_review_probe.gd` does at 16384; copy it into scratch, do not edit it in place; pass
   `--width 2048`). Six JPEGs (about 0.5 MB each). Open every one before sending.

Deliver: a 6-row contact sheet (off, on, app render) in the evidence folder `cb9-prep-2026-12-20/frames/` (or the
CB-9 evidence folder), with the counts above beside each row, and four plain questions to the owner: pits as basins or
as holes (12345); lakes inside the range (71077345, 4242); salt flats or lakes in the dry high basins (42); and
whether the lake density now reads as Earth's (about 1.8 % of land, HydroLAKES, in the cb9-belt-effects README).
Ruling LA (aj) says a pit is fixed only if it looks wrong.

---

## 6. Step list for the builder

Preconditions: both Opus lanes (`remap_land_heights_on`, `fill_own`) landed and pushed; `git fetch`; own worktree under
`C:/cw/` with its own `CARGO_TARGET_DIR`; read `MISTAKES.md`'s trigger index; Ruling BK annotations on every changed line.

1. **Record the pre-flip baselines** (before any edit), on the landed `origin/...` head, quiet machine:
   `coast_detail` 18 digests (`k1;f1`, section 2.3) into `harness/coast_digests_before.txt`; the `f1` and Classic digests used
   by the save-rule test (1.3); `mrb_belts` lines for `c0+sh+rk` (the CB-9 world as it stands) for the "before" column.
2. **Pin the harnesses** (pure no-behaviour-change commit; section 2.2): `coast_detail.rs` and `mrb_belts.rs` set sheets
   and rock false per arm and gain `c9`; `peak_refit_harness.rs` `ki_arm` gains `legacy`; `hypsometry_kq.rs`'s `world()` pins
   the three false. Run `COAST_ARMS="k1;f1"` again: **identical to step 1, line for line**. This commit is green before the
   flip exists.
3. **Add the failing tests first** (red on the current tree): the app-side asserts in `params_mapping.rs`
   (`app.x && !parity.x` x3, `neutral.* = false` x3), the three keys in `project_bridge.rs`'s `want`, and the save-rule test of
   1.3. They fail now (the flip is not there), which is the "probe earns authority by failing before" rule.
4. **Flip** the three lines in `params::defaults` (section 1.1) and fix the comments and the toggle's label and
   description (1.2). Mutants for each: `belt_causal`/`sheets`/`rock` left `false` in `defaults()` turns its assert
   red (three Python exact-literal mutants, restore in `finally`); `WorldParams::defaults` flipped to true turns the
   parity assert and `belt_causal_moves_only_belts_drawn_in_zones` red (2.4); `LOADS_WHEN_ABSENT` row to true turns the
   save test red.
5. **Tests:** targeted first (`cargo test -q -p cartalith-godot --test params_mapping`, `--test params_it hypsometry_kq::`,
   `--lib project_bridge::tests::a_new_world`), then the full gate: `cd cartalith-native && python -I tools/par_test.py`
   with `CARGO_TARGET_DIR` set to the worktree's own (the throwaway flip took 531 s with 3 workers on a loaded machine; the
   same four failures appeared and no other). Green is 0 failures **after the last rebase**, and the result-line count equals
   the binary count.
6. **Digests after:** `k1;f1` 18 lines identical to step 1 (the switch-off survives); `c9` 9 new lines to the evidence
   folder. A `k1`/`f1` digest that moved means a switch leaked: stop.
7. **Re-baselines (section 2.5):** Ruling IE-KI table, switch off against on, five seeds, four widths and the planet;
   KW (d) medians in 224-1 006 m (B13c); B13a within 0.005; B13b within 15 %; every bar the study names for CB-9 ("every bar at every
   scale"): CB-R2 (Ruling KX: every flank of every test world), CB-R4 basin count, CB-T. The held answers (800 km dotted
   band edge, three new CB-R2 flanks, G10's reader) are **not** entry bars (Ruling LA (am) moved them to after the refactor).
   Report any bar the lanes left red as red; do not widen a band.
8. **Performance (section 4),** quiet machine, medians with min..max. Over 1.5: stop and report.
9. **Eye frames (section 5)** made, opened, and delivered to the owner with the four questions. The flip commit is not
   pushed to `main`; the coordinator moves `main` after verification (owner, 2026-12-19). The owner's accept of the lake
   frames (LA (an), (aj), (ao)) is the CB-9 acceptance; no further lake work before it.
10. **Docs in the same commit** (section 2.5): `STATUS.md`, `GENERATION_PARAMETERS.md`, `DECISIONS.md` 7p, the study's
    11.6/11.7 text, `OUTSTANDING_WORK.md` rows into `archive/OUTSTANDING_DONE_LOG.md` (print the headings before and after the
    scripted edit), `PROGRAM_OUTLINE.md`'s causal-belt text. Parse-check any `.gd` touched (none expected).
11. **Windowed probe (not `cargo test`):** a drive on desktop, tablet and phone form that opens World ▸ Tectonics, finds the
    renamed toggle, turns it off and on, generates an Earth-like 800 km world under scratch APPDATA, and opens the old-save
    offer card on `project_pre_substrate_2026-09-24.zip` and reads its note (it now carries three more names). `cargo test`
    cannot see a broken shell, and the DLL the shell loads must be rebuilt first (`cargo build -p cartalith-godot`, then the
    import pass; diff `project.godot` afterwards and restore its `;` comments).

### Risks (MISTAKES.md rows that apply)

- **Re-baseline of a digest or golden against itself.** Never paste the engine's new belts-on digest into a test: the
  belts-on digests live in the evidence folder; tests pin the **switch-off** literals (recorded in step 1 from the build
  before) and the parity side. (Rows: "Never assert a constant against itself", "Write a digest that answers": the
  consumer must read exactly what the digest covers.)
- **Silently empty or vacuous harness output.** After the flip every `*/earth` harness arm is belts-on with no failure; the
  `legacy` arm and a print of the three switch values in each harness line (assert non-emptiness and the values read back
  from `get_params()`, as the review README did) are what keeps "off" meaning off. A harness whose arm modifier is a no-op
  (`+sh`, `+rk` when already true) reports a healthy number. (Rows: "Watch for silently-empty golden output", "A stale
  binary reports a healthy N passed": rebuild the DLL and use `par_test`, which builds first.)
- **"Never encode no value as a plausible value":** the three `LOADS_WHEN_ABSENT` rows say `false` meaning "generated
  without it". Do not change them to follow the default; that is the save rule.
- **Changing behaviour:** the hunt for prose describing the old behaviour (`MISTAKES.md`, ×49): the labels, the catalogue
  description, `PREVIEW_DISCLAIMER`, the harness doc comments, STATUS line ~1737, the Ruling KV text, and any frame
  caption saying "belts off by default".
- **Fitted constants:** a constant fitted with the belts off (`peak_refit_harness`'s IE-KI guides, the export-size model)
  must be re-read with belts on before it is called fine ("Fit a constant ... say which switches were on").
- **Timing:** one noisy run is not CB-T. Quiet machine, median of five with min..max, harness alone.
- **Declaring green on a partial run or an unrebuilt DLL:** `par_test` without `--only`/`--no-doc`, rerun after the last
  rebase; a Godot drive needs the rebuilt DLL.
- **Two lanes landing late:** if either changes belts-on output after step 1's baselines, redo steps 1 and 6-7. The 18
  switch-off digests should not move for either lane (neither is behind a switch the `k1`/`f1` arms set); if they do,
  that lane leaked a change into the parity or belts-off path, and CB-9 stops.
- **The kept toggle's half pipeline** (1.2) and **the old-save card now listing three more rules** (1.3): both are
  user-visible; neither is covered by `cargo test`; the windowed probe of step 11 is the check.

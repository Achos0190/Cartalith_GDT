# The volcanoes, the sea floor and the lava go live (C-11, C-12, C-13, the lava course, the lava style), 2026-12-27

Branch `r1.5-volcano-groups`, worktree `C:/cw/pile`. The owner approved all five on 2026-12-27 (Ruling LC items 67 to 72) on condition that the last check
(`../refactor-r1.5-volcano-groups-verify-2026-12-27/`) passed. It passed but for one test. Section 1 mends what that test found; the rest is the switch-on.

## 1. The mend: a lake at the foot of a volcano is no lake in its crater

**Cause, found again from the ground up** (`tools/dry.rs`, on the ground the step gets). `edifice_pits::dry_active_craters` dries the pools of a living volcano's
**summit zone**: 0.40 of its radius, or 1.25 times the crater's rim, whichever is wider. On a stratocone or a shield the crater is much smaller (volcano 20 of the failing
world: rim 1.5 cells, zone 10.9), so most of the zone is slope. With the height limit that cone is lower, and a lake laps on its foot: a pool of 694 cells at 600 m, its
bed at -62 m, none of it in the crater and 21 cells in the zone. The step lifted 20 of them, up to 512 m, into a flat terrace, and left the one under the sea level as the lake cell
the test saw. Both signs have one cause: **the zone is not the crater.** Skipping cells under the sea level was not the fault.

**The mend.** `volcano_attr::crater_t` is the crater: the rim with the same quarter of margin, and at least the vent's own cell. With `volc.height_limit` the step keeps to it;
without, to the summit zone as before.

**Why the switch and not always.** An ungated zone would move **3 of 51 of today's worlds** (45 cells: 5507, 5519, 9110). The brief says to stop there. Tied to the height limit, today's worlds keep
every bit, and from the switch-on every world has the right rule. The old arm goes when the switches go (RR-5).

**Proof, on 51 worlds** (147 living volcanoes; `measure/hash_before.txt`, `hash_after.txt`, `sweep_before_summary.txt`, `sweep_mended_summary.txt`):

| | Before the mend | Mended |
|---|---|---|
| Switches off: worlds whose land, rain, warmth, rivers, volcano marks or rock differ | | **0 of 51** |
| Switches on: worlds that differ | | 4 (the failing one, 5507, 5519, 9110) |
| Switches on: lake cells in a living volcano's crater | 0 | **0** |
| Switches on: terraces (a raised cell over 100 m above a lake cell beside it) | 8, on 2 worlds | **0** |
| Switches on: cells the step raises, outside a crater | 26 | **0** |

Every gate with the switches off has its known value (`measure/gates_off_mended.txt`).

**The tests.** `an_active_crater_holds_no_lake_and_glows_on_an_app_world` now says what it protects, no lake in a living **crater**, and has a second world. The old control needed `peak_earth` off, a setting
the app does not ship, to show a pool at all; seed 5505 holds a lake in a living crater without the step under the app's own settings, the only one of 51 (`measure/without_the_step.txt`), and none with it.
New: `a_lake_at_the_foot_of_a_living_volcano_is_left_alone` (`cartalith-civ`) and `the_height_limit_keeps_the_dry_step_to_the_crater` (`cartalith-engine`, the wire). Five mutants, all red (`measure/mutants_mend.txt`).

**Left, a new row:** `volcano_look::crater_lake` colours a lake acid by the same summit zone, so a lake on the slope or at the foot of a living or dormant volcano is turquoise in Satellite relief. Mending it changes today's pictures.

## 2. The switch-on

**First the join.** The softer relief (`0d1ac39ba`) was merged before the switch-on, so the records are made once, on the joined tree. With the switches off that tree gives the relief's
values and nothing else (`measure/gates_joined_off.txt`): GT-lod `10126c6758f89c33`, GT-export `82f074e56500130f`, GT-info `6a1dcb2133c099f2`; GT-bench, GT-world, `fh_r2`, `g1` and the
knowledge fixtures at C-7's.

**On, together:** `volc.height_limit`, `volc.lava_course`, `civ.crater_keep_out`, `gen.sea_floor_earth` in `params::defaults` (off in `WorldParams::defaults`, so no JS golden moves), each with a row in
`PARAMS`, `NOT_OFFERED`, `R15_FIXES`, `JS_PATHS` and the catalogue's `EXCLUDED`; and `TerrainAppearance::lava_style` 1 in every look but `js_reference()`.

| Record | Off | On | The check's dry run |
|---|---|---|---|
| GT-bench, processor | `14dcc0aee843d283` / `45f30fd714504dc8`, 46 towns, 67 ways | `2a16925531dfa19b` / `a250b7c007471339`, 45, 64 | `102dda51bd4380fd` / `28d9be07a7fea673`, 45, 64: **the mend** |
| GT-bench, graphics card (this PC only) | `fa89a9136fcc1ab4` / `babf422fb7e0c631`, 45, 61 | `e7421a20dd9769b8` / `3bcc2bd223f2ef20`, 46, 59 | `12775145ef6d79e4` / `3a8688dffe0884e1`, 46, 59: **the mend** |
| GT-bench, planet | `0365cfb0ff33d1c1` / `bc358b9650623306`, 49, 73 | `94f1d385f5e84499` / `d2e3de4f7ce48f94`, 49, 73 | the same |
| GT-lod | `10126c6758f89c33` | `2d44bfec8c8e10c4` | does not apply: made before the relief |
| GT-export | `82f074e56500130f` | the same | not moved there either |
| GT-info | `6a1dcb2133c099f2` | the same | not moved there either |
| GT-world | 1 960 lines | 256 lines move, 35 of them the switches and the settled-floor record themselves (`world_lines.txt`) | 256 |
| `fh_r2` | as pinned | 11 of 20 rows | 9: **the mend** moves 314159 at 800 km, two rows |
| `g1` | as pinned; standing 146, 9, 135 | 14 of 20 rows; standing 147, 9, 134; E over 1 on 116 (115); at the field cap 12 (11) | 12 rows, the same verdicts: **the mend**, the same two rows |
| Knowledge fixtures | equal | all three made again | 71077345 moves |
| `export_raster` census | equal | the fingerprint of the four app looks; every picture column and `js_reference` stand | the same |

**Why the two bench worlds and two baseline rows differ from the check's: the mend, and nothing else.** The same tree with the drying step as it was before the mend (`tools/variant.py nomend`) gives the
check's values digest for digest: both bench worlds, its GT-lod `470bbac77a258b43`, 9 and 12 rows (`measure/gates_nomend.txt`; taken before the relief was joined). In those worlds a living volcano's wide
summit zone reached a pool on its slope; the step filled it, and does not any more.

## 3. Test expectations edited, and the changed rule each follows from

| Test | Was | Is | Why |
|---|---|---|---|
| `params_it/param_catalogue.rs`, the row count and the two lists of hidden switches | 211 rows | 215 | four new rows, hidden like every fix |
| `params_mapping.rs`, the authorised differences between the app and the goldens | eleven fixes | fifteen | the four differ from `WorldParams::defaults` by ruling |
| the same, the civ group | 37 rows | 38 | `civ.crater_keep_out` |
| the same, `every_fix_switch_is_on_whatever_a_save_says` | eleven keys | fifteen, and a small world on which the lava's course moves something | the load rule covers the new ones; the test's old world had no flow that climbs |
| the same, `an_old_save_without_the_causal_belts_...` | | holds the four off in its picture of the time before the fixes | it compares with the world of that time |
| `project_bridge`, `the_manifest_records_each_optional_grid_as_it_was` | record false | true | its world is made with the app's settings, which settle the sea floor |
| `render_it/lava_flows.rs`, `lava_flows_are_satellite_relief_only` | no other look has lava | the flows' own look is Satellite's; every app look has `lava_style` 1 and is compared with it taken off | item 70: lava in every style |
| the same, `lava_flows_serialises_only_when_set` | absent by default | written at 1, and `{}` reads 1 | the same |
| `volcano_appearance.rs`, `every_other_look_is_byte_identical_...` | | with `lava_style` 0 | the same; the volcano's other colours are still Satellite's alone |
| the same, the crater test of section 1 | | its two switches no longer set by hand | they are the app's defaults |
| `coast_detail.rs`, `mrb_belts.rs`, `gf0_geology_harness.rs` | | hold the generation switches off | they compare with worlds pinned before the switch-on |
| `resave_gate.rs` | 11 keys since the fixture | 15, and the three `.app.tsv` | the four keys are written into every saved project |
| `export_raster` census, `fh_r2_baseline`, `g1_baseline`, `layering` line pins | | section 2; each with what it was | the worlds and the looks, no formula |

No bar was lowered. With each of the five off again, or missing from one list, a test turns red (`measure/mutants_on.txt`).

## 4. Old projects

Nineteen projects made with the five switches off (eighteen worlds, regions of 200 to 1 200 km and planets, and the populated fixture), opened by three libraries of the joined tree, drawn in eighteen
styles and a tile of each, saved again (`tools/old_open.sh`, `old_read.py`):

| | Archives, but for the four new keys in `params.json` | Pictures equal, byte for byte |
|---|---|---|
| The height limit, the sea depth and the crater rule on; the two drawn lava changes off | 19 of 19 the same | **722 of 722** |
| Everything on, as it ships | 19 of 19 the same | 393 of 722 |

**An existing project's world does not move. Its lava does:** the course and the colours are drawn from the stored volcanoes each time, so they show as soon as a project is opened, on 15 of the 19. Lava is
all that differs, at most 0.86 % (median 0.05 %) of a picture. This is what "lava in every map style" asks; it is said here because "old projects open pixel-identical" does not hold for lava.

The app's re-save gate, which the check had read but not run: only `params.json` differs, by the four keys; recorded; 5 passed (`tools/save.sh`). GT-switch: the four dumps without the fifteen keys have
R0's digests (`measure/switches.txt`).

## 5. The app, in a window

The library of the final tree (after the maths mend of section 6) in the real shell, a scratch profile, frames judged by script (`tools/app.py`, `golive_drive.gd`, `app_read.py`):

- **An ordinary map (24601, 800 km), a planet (9419) and a volcanic map (7106, 800 km)**, each made on the New World screen, saved, and shown in nine styles: 19 checks of 19 on each, no script error,
  27 frames all drawn and all different from the one before.
- **Lava on the new relief** (the project of seed 71077345, 800 km, made with the switches off and opened; at 0.713, 0.419 of the map; once more with a library that does not draw the two lava changes):

| | Pixels the lava changes | Its core, with and without |
|---|---|---|
| Natural Vibrant, 2D, 16 times zoom | 14.9 % | 128 83 33 against 231 223 202 |
| Natural Vibrant, 3D, 6 km of ground, tile levels 8 to 11 | 18.5 % | 109 73 32 against 212 197 163: much the same brown as in 2D |
| Satellite relief, 2D | 0.8 %: it had its lava before, only the course moved | 132 102 85 against 76 60 53 |
| Satellite relief, 3D | 2.2 % | 74 57 61 against 151 110 95 |

  The other seven styles draw it too, on 12 to 15 % of the zoomed view, each in its own colours. 28 checks of 28.

**Found on the way, not mended** (a row in `OUTSTANDING_WORK.md`): choosing a style fits the whole map again, so a user who had zoomed in loses his place.

**Not looked at:** the owner has not seen lava in 3D with the new relief; no device and no phone or tablet form was run.

## 6. The full suite

The first run on the switched-on tree: 8 060 passed, **1 failed**, `std_maths_ban::world_shaping_code_calls_no_platform_maths`. Two calls of the platform's maths came with the branch's earlier builds, whose lanes ran
other crates' tests: the crater rule measured its distances with std `hypot` (`crater_zone::bar_craters`, C-12), and the styles' lava uses `powf` (`volcano_look::style_lava`). The first shapes worlds, so
it uses `cartalith_jsmath::js_hypot` now (Ruling LE), in a commit of its own; the second only draws and stands on the test's list of drawing functions, beside the three of its file that were there.
Every gate was run again after it: no value moved, and the app's three new worlds of section 5, made before and after it, are the same but for the seconds the landmarks took.

**The final tree: 8 061 passed, 0 failed, 259 ignored, 92 test programs and the doc tests** (`cargo test --workspace --no-fail-fast`).

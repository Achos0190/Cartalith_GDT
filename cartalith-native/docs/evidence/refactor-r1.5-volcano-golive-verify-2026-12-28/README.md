# Independent check of the volcano, sea floor and lava go-live, 2026-12-28

Checked: `r1.5-volcano-groups` at `fd91b2c98` (mends `8d95b6a99`, `074068c11`; merges `3e8fce09d`, `2a9dc7846`), against the working branch at `cf8fb59b9`.
No product code was changed. "Today" below is the same code with the four generation switches off, or the working branch's own library where a line says so.

**Recheck of the mend `e8619066b`: PASS on all six points; see the last part of this file. What follows up to there is the first check, of `fd91b2c98`; the sheet is the mended one.**

**Verdict: FAIL on one ruled bar, "no lake in a living crater" (Ruling CX item 6; the bar of the C-11 row in `REFACTOR_PLAN.md`). Everything else passes, with notes.**

**For the owner: `before_after_sheet.jpg`** (three worlds, Natural Vibrant and Satellite relief, whole map and a close-up, before and after).

## 1. The mends: 50 worlds of the checker's own (`tools/g.rs`; `measure/sweep_*.txt`)

14 classic, 14 volcanic, 10 of the other archetypes, 8 planets, 4 at 2048 cells; 111 active volcanoes (under 50 years).

| | Today | On | On, with the drying step as before the mend | On, no step |
|---|---|---|---|---|
| Lake cells in an active crater (worlds) | 0 | **16 (2)** | 16 (2) | 29 (6) |
| Cells the step raises outside a crater | 366 | 0 | 159 | |
| Cells inside a flat raised patch | 324 | 11, all in craters | 58 | |
| Steps over 100 m the step makes | 90 | 3 | 88 | |
| Pits / rivers that climb over 50 m, round the crater | 12 / 2 | 8 / 2 | 7 / 2 | 8 / 2 |
| Steps over 300 m round the crater | 29,345 | 5,220 | 5,218 | 5,220 |

**The mend does what it says.** Tying it to the limit is sound: today's arm is untouched, and the terraces are gone.

**The find: two worlds have a lake in an active crater, and today neither has** (62041 and 62328, volcanic, 400 km; `measure/crater_lakes.txt`).
- 62041: a stratocone 30 years old, 23.6 km in radius. All 14 cells of its crater are part of a lake of 192 cells. The app's own saved world shows the same 14 (`measure/app_crater_lake.txt`).
- 62328: two scoria cones of 32 and 44 years, one cell each.
- Cause: with the limit the cones are lower, so these craters lie under the sea level but closed off from the sea (ground -183 to -39 m). `edifice_pits::dry_active_craters` skips every cell under
  the sea level (`field[i] >= sea_level`). The mend did not cause it: the step as it was before leaves the same 16 cells. The builder's README says that skip "was not the fault"; that is true of its world, not of these.
- **Leaving the condition out is not a finished mend** (`measure/sweep_sub.txt`): the 16 cells go, but the craters become plugs lifted by up to 632 m, with 40 steps over 100 m instead of 3.
- No test sees it: `an_active_crater_holds_no_lake_and_glows_on_an_app_world` has two worlds, neither with a crater under the sea.

`js_hypot` for `hypot`: 0 of 1,722,875 decisions differ.

## 2. The switch wiring (`measure/paths.txt`, `tools/paths.gd`, the shipped library, headless)

All four are on in a new `WorldGen`, after Reset, in a cut-out of a new and of an old project, and in an old project generated again. `lava_style` is 1 in every look but `js_reference()`.
- **A project that stored "off" does not keep off. Every fix is on after opening, by Ruling LC items 1 and 12** (`params::settle_fixes`, test `every_fix_switch_is_on_whatever_a_save_says`). The brief of this check said the opposite;
  the code follows the ruling. The land does not move until the next Generate; that then equals a new world's land bit for bit.
- The test project had no old rules to ask about, so box by box was not exercised beyond that.
- Parameters built by hand: `cartalith-civ/examples/_memlane_peak.rs` (a memory benchmark) misses these switches and many older ones.
- `_regenkeep_probe.gd` keeps its own copy of `R15_FIXES` with eleven keys; four are missing. Its comment says a missing one turns the gate red. It does not: 6 passed as shipped and 6 with the list completed (`measure/keep_gate.txt`).

## 3. Edited expectations

Each follows from a changed rule. What nothing protects at the app's default settings:
- **A lake in an active crater under the sea level** (section 1).
- **A lake drawn acid in the summit zone outside the crater**: the bar went from the zone to the crater.
- **Coast roughness** (`coast_detail`): the ordinary test holds the new switches off. With them on its two worlds still pass (1.096 and 1.110; bar 1.08). With the app's belts as well, seed 12345 reads **1.054, under the bar**, and 1.059
  without the new switches: an older hole, which this switch-on moves by 0.005 (`measure/coast_at_defaults.txt`).
- **Belt shapes** (`mrb_belts`) and **the stage replica** (`gf0_geology_harness`) describe a world the app no longer makes.
- **Recovery hamlets at craters** through an old project: `an_old_save_regenerates_with_the_fixes` leaves `civ.crater_keep_out` out, and `crater_keep_out_tests` does not reach them that way.

In `params_mapping`, `project_bridge` and `lava_flows` no hole was found.

## 4. Old projects (`measure/old_projects.txt`)

Eleven: eight made by the working branch's library (62041 with an active volcano beside a lake among them) and three fixtures, two of them from before lava.
- Opened and saved: only `params.json` differs, by the four keys, in 11 of 11.
- 814 pictures (18 styles, three zoom levels, two views): 657 equal. 8 projects have a changed picture, at most **0.86 %** of a whole map. With the two lava changes taken off, **814 of 814 are equal**.
- Recompute of the civilisation: the same result as in the working branch, and standing towns stay.
- Generate again: the land follows, the sea floor is recorded as settled, and in all eight made projects the land and the towns equal a new world's; only the towns' numbers differ.

## 5. Records (`measure/gates.txt`)

All as recorded: CPU `2a16925531dfa19b` / `a250b7c007471339` (also from a fresh build in another tree), GPU `e7421a20dd9769b8` / `3bcc2bd223f2ef20`, planet `94f1d385f5e84499` / `d2e3de4f7ce48f94`, GT-lod `2d44bfec8c8e10c4`,
GT-export `82f074e56500130f`, GT-info `6a1dcb2133c099f2`, GT-world 1,960 lines with 0 different, the knowledge fixtures.

## 6. The two rows

| 50 worlds | Today | On |
|---|---|---|
| Worlds with a lake drawn acid outside a crater | 15 | 18 |
| ... over 0.01 % of the map | 3 | 3 |
| Cells / volcanoes | 632 / 20 | 836 / 27 |
| Flows partly in a lake | 94 of 1,025, in 20 worlds | 95 of 1,095, in 21 worlds |
| Flows that come out of a lake again (what can be seen) | 7, 12.6 km in all | **1, 0.6 km** |

- **Acid lakes: a little worse.** Where it shows it is plain: colour distance about 60 of 441. The worst world, 62041, has 0.048 % of its map so today and 0.026 % on.
- **Lava and lakes: better.** Lava is not drawn on water, so only a flow that comes out again can be seen.

## 7. Merges and documents

- Both merges: the hand-made parts are the ceilings of `layering.rs`, two module lines and the new argument in `seam_wiring_civ_tests.rs`. All right.
- The working branch has moved on by seven commits (the shell, thin streams in 3D). A trial merge conflicts in `STATUS.md` only.
- Rulings LC 67 to 72 match the code. No settlement stands at an active or dormant crater in 50 worlds (9 today, 0 on). The reference values in `REFACTOR_PLAN.md` and `STATUS.md` are right.
- The C-11 row's "no lake in a living crater" is not true as it stands (section 1).

## Not run

The full suite, the stage references, `fh_r2`, `g1`, GT-save's app route, no window and no device: the sheet and all pictures come from the map's own renderer, headless, without labels, roads or icons. The builder's mutants were not repeated.
STATUS's "an ordinary map without a high volcano keeps every bit" was not checked apart.

The tools hold paths of this check's scratch folder (`C:/cw/glv_run`) and its two worktrees, which are gone.

# Recheck of the mend `e8619066b`, 2026-12-28

Checked: `git diff eb061e8c1 e8619066b`, all five switches on. The harness holds both rules in one binary (`tools/r.rs`, `tools/wire2.py`): its "before" is the tree `eb061e8c1` and its "after" the tree `e8619066b`,
to the bit, on all 100 worlds (`measure/recheck_hashes.txt`). Section 1's fail is mended.

Worlds: C = the 50 of section 1. K = 50 new ones that neither the first check nor the builder drew: 32 volcanic maps of 400 to 800 km (8 with 100 volcanoes), 6 archipelagos, 2 rifts, 8 planets, 2 maps of 2,048 cells.
D = 48 small planets of 512 cells with 100 volcanoes, because no living volcano of C or K stands over the date line. Planets are where these rules act least: their cells are wide.

## R1. No lake cell in a living crater: PASS (`measure/recheck_craters*.txt`)

A living crater here: a stratocone, shield or stamped scoria cone under 50 years, and three areas, none by `crater_t`: (a) within the rim the row gives, (b) within the rim as the finished ground has it, walked out from the
vent on 32 bearings, (c) the vent's own cell.

| Set | Living volcanoes | Lake cells before (a / b / c) | Worlds before | After |
|---|---|---|---|---|
| C | 111 | 14 / 8 / 3 | 2 (62041, 62328) | **0 / 0 / 0** |
| K | 229 | 43 / 66 / 8 | 7 (81059, 81118, 81767, 82121, 83122, 83244, 84201) | **0 / 0 / 0** |
| D | 113, 6 over the date line | 0 / 0 / 0 | 0 | **0 / 0 / 0** |
| 71549 | 7 | 31 / 30 / 4 | 1 | **0 / 0 / 0** |

- The date line: 6 living volcanoes over it are dry, but they were dry before as well, so this shows no harm and not a mend.
- A vent under the open sea stays under it (57 to 54 in C, 128 to 121 in K).

## R2. Young cones on old calderas: PASS, with one remark

| 100 worlds (C / K) | Before | After |
|---|---|---|
| Steps over 300 m round craters (this check's own ring, wider than section 1's) | 77,404 / 148,625 | 76,739 / 145,684 |
| Needles of 200 m / pits of 200 m on volcanoes | 157 / 2 | 158 / 2 |
| Steps over 100 m the drying makes | 3 / 10 | 3 / 0 |
| Most the drying raises a cell | 177 / 296 m | 177 / 240 m (371 m at 71549) |
| Highest over the limit of its kind | under 0 | under 0 |

- **It looks like a cone now** (`recheck_young_in_old.txt`, 169 young cones inside an old caldera). Before, 40 had their crater rim over 50 m under the old caldera's rim, a funnel; now 7. Vents under the sea: 72 to 28.
  62041, the cone at 249,171: vent 428 m in a ring of 1,057 m before; now vent 2,100, rim 2,330, falling to 1,140 at the old rim.
- Five of the 7 looked at (`recheck_falls_and_low.txt`): what the volcanoes add there is a hill with its top at the crater rim; the ground under it slopes. Not the pile rule.
- **Remark: it is seldom Vesuvius in Somma.** A moat between the young cone and the old wall stands in 11 of 169, against 31 before. The young cones are 40 to 80 cells in radius and the calderas 5 to 19, so they bury the wall.
  That is credible for a cone that has outgrown its caldera, and it comes from the sizes, not from this commit.
- **No jump at 10,000 years** (`recheck_order_and_age.txt`): a cone of 9,999 years with its crater beside one of 10,001 with its caldera, at seven distances from 0 to 1.2 radii. Steepest step of the pair 315 to 367 m; both
  young 340 to 607 m; the young one alone 319 m. The change of shape itself, crater to caldera, was there before.
- **New land: credible.** +0.085 % over the 100 worlds: 11,793 cells, 11,756 of them in an old caldera and 11,034 on a young volcano as well; 35 cells lost. 71549 (volcanic, 300 km) +4.07 %: 1,471 cells, all on a young volcano,
  1,464 in an old caldera. The most in the new set is 83244, +3.59 %.
- Ground also falls, by up to 1,028 m in a cell (62287) and 793 m (82121). At the 12 deepest falls looked at the volcanoes add as much as before or more; the neighbours move far less: streams that cut elsewhere.

## R3. Order and switches off: PASS

- Every call of the rule again with its volcanoes back to front and shuffled twice, on K: a cell moves by at most 5.2e-12 m.
- Switches off: 0 of 100 worlds differ from `eb061e8c1` (land, rain, warmth, discharge, volcano mark, stream order, receivers, volcano rows). On: 83 of 100 move.
- Old projects: 11 of 11 archives the same in every member as with the go-live's library; 809 of 814 pictures the same, the other 5 Satellite relief (the acid water).

## R4. Acid water: PASS, with one remark (`measure/recheck_acid.txt`, `tools/a.rs`, both trees, 100 worlds)

| Lake cells | Before | After |
|---|---|---|
| Inside the rim of a living or dormant volcano, acid | 4,666 of 4,744 | 2,117 of 2,197 (all dormant) |
| In the quarter beyond, tinted | 193 | 4 |
| Farther out, tinted | 1,219 on 28 worlds | **0** |
| Greatest step of the colour in a twentieth of a cell, one volcano owning both ends (of 441) | 14.6 | 14.6 |
| ... where the owner changes; places over 40 | 81.7; 82 | 76.3; **25** |

- There are fewer lakes in craters after it because the old calderas hold cones now and not holes. The 80 cells in a rim that are not acid belong to another volcano whose disc overlaps: 67 to an extinct one's crater (78 before),
  13 to the flank of a living or dormant one (0 before: the wider zone coloured flanks too).
- **Remark: the fade at the rim has no edge, but where one volcano's ground ends and another's begins inside one lake the colour still stops short**, in 25 places in 100 worlds. Such seams were there before the mend (82).
  Whether each of the 25 was among them was not looked at.

## R5. Recorded values and test diffs: PASS (`measure/recheck_gates.txt`)

All as recorded: GT-bench processor `24528f73409c9c9e`/`ff9e8355f4956a62`, graphics card `9c1bd25fc52c3dd4`/`107303fa4112b4af`, planet `94f1d385f5e84499`/`d2e3de4f7ce48f94`; GT-lod `2d44bfec8c8e10c4`; GT-export `82f074e56500130f`;
GT-info `6a1dcb2133c099f2`; GT-world 1,960 lines, 0 differ; knowledge fixtures 1 of 1; `fh_r2` 7 of 7, `g1` 5 of 5.
Tests at the commit: engine 300 and terrain 563 (library), `layering` 13, the civ file `dry_active_craters` 8, `volcano_look` 6; 0 failed.
The diffs: no assertion taken away and no bar loosened. New values in `fh_r2_baseline` (3 rows) and `g1_baseline` (6 rows, 6 hashes) with the old ones beside them, two knowledge fixtures, three line ceilings of `layering.rs` (+2, +4, +9).

## R6. The sheet: made again

`before_after_sheet.jpg` is drawn anew the same way, "after" now `e8619066b`. **62041 changed plainly** (its close-up of the living cones: 26 % of the pixels, 4 to 5 % by over 30 steps). 63086 changed a little (its ground rises by up to 163 m in
one caldera; close-ups 0.2 to 3.8 % of the pixels). 61259's ground is the same to the bit; only its acid lakes in Satellite changed (0.2 % of the pixels).

## Not run in the recheck

The full suite, the stage references, GT-save's app route, clippy, no window and no device. The builder's mutants were not repeated. The order test ran on K only.

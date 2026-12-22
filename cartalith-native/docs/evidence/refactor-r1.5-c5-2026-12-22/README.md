# R1.5 step C-5 with NQ-6: volcanoes age (CO-1, CO-3, CO-5)

2026-12-22, branch `r1.5-c5` on `c7a3e8d61`. Owner Ruling LC items 8, 11 and 19. The switch is `volc.age_weathering`, off in both
defaults, with no `PARAMS` row (`REFACTOR_PLAN.md` D-2). **The owner approved it on the sheets the same day (Ruling LC item 35).**
It is switched on after its check.

- The rule and the real volcanoes it was compared with: `VOLCANO_AGE_CALIBRATION_SHEET.md`.
- The owner's pictures: `sheets/`, listed below.
- Why settlements move: `town_trace_app.txt` (the app's worlds), `town_trace_bars.txt` (two worlds of the bars' harness).
- Off-switch gates: `gates.txt`. Mutants: `mutants.txt` (20, one or more per rule, all killed).

## What was mapped first: the ages volcanoes have today

| Kind | Its age in years | Who read it before this step |
|---|---|---|
| Scoria cone, stratovolcano, shield | recorded at the stamp from the volcano's own draw (`respread_age_years`): 10 years to 3.2 million; at the default slider at most about 720 000, hotspot chains to 3.2 million | the colours, the activity state, crater-lake rules, lava flows, and the choice of which cones collapse into calderas. **The shape read the draw, not the years** |
| Dome, maar | its parent's | the colours |
| Supervolcano | its parent's, at least 631 000 | the colours |
| Flood basalt | its parent's, at least 3.2 million | the colours; nothing is stamped |
| A volcano from a table saved before 2026-10-24 | none recorded | read under the old map for colours. **The ageing never guesses it: such a row keeps the age-blind shape** |

## What was built

| Piece | Symbol |
|---|---|
| The law: height, crater and gully share by kind and years | `cartalith_terrain::volcano_age::weathering` |
| The stamp by it | `Edifice::aged`, `Edifice::worn_at`, `stamp_one_volcano` (`EdificeModel::Morphometric::age_weathering`) |
| Calderas | `reprofile_calderas(.., aged)` |
| The supervolcano: its wall worn, its depth not counted twice | `stamp_supervolcano(.., aged)`, `super_years` |
| Domes and maars by their parent; sites unchanged | `late_kinds`, `LateKinds::aged` |
| NQ-6: sites, distances and stamps across a planet's seam | `LateKinds::wrap`, `column`, `apart`, `fill_new_pockets` |
| The deep-zoom furrows by the same share | `RecoveredEdifice::furrows`, `EdificeFrame::with_ages`, `edifice_furrow_at`; `LithoSource::volcano_ages` carries the switch to the tiles |

**Choices worth knowing**

- **A scoria cone wastes as a whole** (Wood 1980). Every other kind loses its height at the summit only, so the ground between
  its gullies stays at the old surface.
- **The gully pattern is today's** (four cells apart, one noise), so the radial fan the owner kept (Ruling JG) does not move.
  Only the depth follows age. A gully never goes below 15 % of the cone's height there, so it cannot dig a pond at the foot.
- **`volc.gully_by_kind` is not read while the ageing is on.** Ruling JG keeps that law off.
- **NQ-6 is behind the same switch.** D-2 would give it none (domes and maars are off on the parity path), but the off gates
  hold planets, and the plan wants wrapped worlds to move once.
- **In the app every stratovolcano of a subduction arc over 10 000 years has a caldera** (Ruling DJ). So an old one shows a
  part-filled caldera, and the summit crater's own fill (gone in about 150 000 years) is hardly ever seen.

## Shared target: two lanes' crates were mixed

`C:/cw/merge-target` is shared by worktrees, and cargo gives a workspace crate the same artifact name in each. My engine was
once linked against another lane's terrain crate (a build error showed it). Every number here comes from builds with
`RUSTC_WORKSPACE_WRAPPER` set to a pass-through of this lane, which gives the workspace crates names of their own. The gates
run before that were run again.

## What changes with the switch on

20 worlds, off against on (`census.txt`, pooled in `pooled.txt`; `cx_bars.txt` for the six worlds of Ruling CX's bars).
"Final" is the finished map, after rivers and ice.

**Better**

| | Off | On |
|---|---|---|
| Relief round the mid-flank, stratovolcanoes **under 10 000 years** (29) | 210 m | **175 m** |
| The same, **over 500 000 years** (40) | 179 m | **214 m** |
| So the old ones are now the more gullied; before it was the young ones | | |
| Caldera still open, over 500 000 years (40) | 780 m | **484 m** |
| Scoria cone's crater, over 500 000 years (67) | 58 m | **none** |
| Maar's hollow, over 500 000 years (5) | 68 m | **none** |
| Stamped height of a scoria cone over 500 000 years | 818 m | **628 m** (as built: about 990) |
| 1-3-cell lakes, six worlds, the bar's own classifier (bar: within 1.25x) | 137 | **109**, no world higher |
| River cells in the sea (bar: 0) | 0 | 0 |

**Worse, or a price**

| What | How much |
|---|---|
| **One supervolcano loses its lake.** On seed 246371 at 800 km it is 3.05 million years old: its floor fills and 12 497 lake cells (about 1 900 km²) go. The two at 631 000 years hold no lake either way | **allowed**: Ruling LC item 35 makes a caldera filled in by age an exception to Ruling DJ item 3. Younger ones keep theirs (`an_old_supervolcano_may_lose_its_lake_and_a_younger_one_keeps_it`, both sides) |
| Old stratovolcanoes and calderas stand **higher** than today, not lower: 4 080 m to 4 418 m over 500 000 years | about 8 % |
| Settlements that stay within 3 cells | 98, 98, 88, 85, 80 and 52 % on the six worlds; the 52 % is the island world, 11 of 21. The cause is traced below |
| Rivers that keep their outlet within 5 cells | 100, 100, 100, 100, 93 and 86 %. The 86 % is the world of the lost lake |
| Coast cells that change side | 0 to 2 843 a world, median 89. The sea level moves by less than 0.0001 |
| Lakes, 20 worlds, as drawn | 909 to 894; cells 1 714 013 to 1 708 302; 1-3-cell ones 176 to 180 |
| Domes and maars, 20 worlds | 39 to 38 and 25 to 25: the site rules did not change; one dome on planet 810621 is refused now, why was not traced |

**The rest of the map barely moves.** Land share, and the 10, 50 and 90 % points of land height, have a median change of 0 over
the 20 worlds; the largest are on the island worlds, where volcanoes are most of the land.

**Scoria cones against Wood 1980.** Height over width in finished worlds: 0.127 young, 0.102, 0.079, 0.095 over 500 000 years.
Expected 0.179 falling to 0.125 and lower. The grid flattens the young ones as it did before, and among the old ones the
ground the cone stands on is as steep as the cone, so this ruler does not show the fall; the stamped heights do.

**Time and memory:** no cost. Four worlds, seven runs each in turn, other work running on the PC: 9.72 s to 9.73, 9.83 to 9.85,
8.88 to 8.43, 8.44 to 7.64 (ranges in `time_memory.txt`). Peak memory 307.4 to 307.7 MiB and 259.2 to 258.7.

**NQ-6 hardly ever fires.** In 60 planets with the app's settings, not one dome or maar came to stand at the seam: 12 volcanoes
stand near it, and none of them got one. With the volcano slider at its top, four planets were found
(`seam.txt`: seeds 53, 133, 136, 144). The two seam sheets are of 133 and 144 at that setting.

## Found on the way, not fixed

1. **Domes on a whole-planet map were 9 to 11 km high.** Fixed on the owner's word (Ruling LC item 35): see "The dome cap". The
   seam sheets were drawn before it and show such a dome.
2. **The volcano table is read without the seam.** Colours (`VolcanoIndex`), the maar-lake rule and the pit fill see only the part of a
   dome or maar on its own side. The land is whole; its colour stops at the edge. Same family as OG-11b.
3. **Volcanoes near the seam are cut by it.** `stamp_one_volcano` clips at the map's edge. Not in this step's brief.

4. **A caldera that collapses under the sea is lifted back, flat, to one metre above it.** The coast hold (S24) raises all ground
   that was land when the heights were levelled (S12); the collapse (S13) comes after that. On the archipelago (24601) 7
   calderas and 2 961 cells stand so today, on the island world (seed 8) 11 and 3 881; with the ageing 7 and 3 274, 11 and
   3 383. It is as old as the calderas, and the same cause as the parked row on ice that cannot open a fjord.
5. **The bars' harness measures island worlds no user gets.** `volcano_cx_bars` leaves out the archetype's tectonics and the
   resolved peak. The app's own island world keeps 15 of its 20 towns, not 11 of 21.

## Why settlements move

`town_trace` (`volcano_cx_bars.rs`) on the app's six worlds. **Every move follows changed ground, water or sea level. None has
another reason.**

| World (800 km) | Towns off > on | Still within 3 cells |
|---|---|---|
| 71077345 | 40 > 40 | 36 |
| 24601, archipelago | 37 > 36 | 26 |
| 314159 | 40 > 40 | 36 |
| 483920 | 40 > 40 | 40 |
| 246371 | 40 > 40 | 33 |
| 8, islands | **24 > 20** | 15 |

- **The first thing that changes is the height,** where the volcanoes are stamped. On the two worlds with a World Structure the sea level
  then follows, because it is solved from all heights: 1.93 m on the island world, 0.16 m on the archipelago. Rivers, rain and
  temperature change after that.
- **Nothing else is involved:** the switch-off world given the other's height, rock, rivers and climate makes exactly the
  switch-on world's towns, on all six (asserted).
- **Few causes, then a chain.** The placement takes the best site first, and each shuts out others within 93 cells. So one changed
  site moves its neighbours. The moves form 35 such groups. The site that set each off:
  - 29: its own ground, shore, lake or river cells changed within 3 cells;
  - 1 (246371): its route-corridor score changed, from ground farther off;
  - 5: its score is the same to 0.001, and it lost or won the last place because a better site came or went elsewhere.
- **The island world:** five of its seven groups lie 5 to 15 volcano radii from any volcano. There the sea level's 1.93 m moved the
  shore, and shore sites with it. The other two are flanks that became too steep. Four towns fewer is the sum of those.
- **The archipelago:** five of seven groups lie on a volcano, each with a changed shore or lake. The other two are a river bed cut
  283 m deeper and a site whose ground moved 2 m.

## The dome cap (Ruling LC item 35; its own commit, no switch)

A dome is at most 300 m high (`DOME_H_M`'s upper end). `late_kinds` widened it to three cells and kept its shape. Off in
`WorldParams::defaults` with `kind_dome`, so no JS golden runs it. **Regional maps with domes move too, not only planets:** at 800 km
the shape alone reached 351 m, at 3 200 km about 1 400.

| Gate | Moved by the cap |
|---|---|
| `stage_reference.txt` | 9 of 19 worlds. In each the first line that differs is S23b, the stage that stamps domes; then only stages and fields that hold the finished land or the volcano table (72 lines). Re-recorded |
| GT-coast | 33 of 90: all six arms of two planets and of two 3 200 km worlds, five and one of two others, and arm `b1` of three 800 km worlds. No land share moves |
| GT-lod | `24554e6069c08462`: the 72 tiles of the planet, none of the region's |
| GT-export | all 12 lines |
| `params_mapping`, two old-save digests | both worlds have a dome. Re-recorded, the old values beside them |
| `knowledge_eval_*.json` | 35 numbers: border cells, claimed cells and the relations read from them. Regenerated |
| `fh_r2_baseline`, `g1_baseline` (ignored) | 11 of 20 and 15 of 20 rows and six sweep hashes; no roster, government or count. With the cap taken out all 12 tests hold. Re-recorded |
| **Not moved** | GT-bench, GT-world (420 lines), GT-info, every other test of the engine, civilisation and terrain crates |

Every later world-mover moves these again; the merge that comes last records them last.

## Frames

`sheets/`: 26 sheets on seven regional worlds and two planets. Each has the young volcano before and after, then the old one, at
x1, x4, x16 and x64. The yellow ring marks it at x1. Satellite relief, Quality, with the tiles' furrows. At x64 a wide volcano is
shown at its mid-flank. Judged by numbers only; the owner approved them (Ruling LC item 35).

| Sheet | What it shows |
|---|---|
| `strato_s483920_classic`, `strato_s71077345_classic`, `strato_s31337_800`, `strato_s246371_classic`, `strato_s246371_3200` | a young cone with a clean flank against an old one with a part-filled caldera and deeper gullies |
| `cinder_*` (7) | a young cone keeps its crater; an old one is a lower mound without one |
| `shield_s246371_3200` (1.8 million years), `shield_s483920_3200`, `shield_s314159_classic` | the old shield's summit pit is nearly gone |
| `dome_s246371_3200`, `dome_s71077345_classic` | the old dome has a talus slope for its steep edge |
| `maar_*` (4) | the old maar is a flat, faint hollow; the young one is unchanged |
| `supervolcano_s246371_classic` | 3.05 million years: worn rim, filled floor, **its lake gone** |
| `supervolcano_s314159_classic`, `supervolcano_s246371_3200` | 631 000 years: worn rim, same depth |
| `seam_s133_planet`, `seam_s144_planet` | a dome that now stands by the date line (drawn before the dome cap) |

Change in the picture inside the volcano's own disc, mean over 256 grey levels: 1 to 12 at x4, 0 for a young maar. **The effect is
modest at x1 and x4**: much of the relief there comes from the mountains a volcano stands on, and rivers and ice still cut young
cones until C-7.

## Off-switch gates (`gates.txt`)

| Gate | Result |
|---|---|
| GT-par | 7664 passed, 0 failed, 246 ignored, on the last commit that changes code; the switch-on branch 7665, 0, 246 |
| GT-coast | 90 of 90 identical |
| GT-bench CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235` |
| GT-world | 420 lines; only the 7 `params` lines differ from the C-2 preparation's |
| GT-trace | 19 of 19 traces and worlds, on both tails |
| GT-switch | one line more, `VolcanismParams.age_weathering: false`; without it and C-2's own key all four dumps equal lane A's |
| GT-lod | `4a97a55f7595ebf8` in three processes |
| GT-export, GT-info | 12 and 96 lines, equal to lane B's |
| GT-save, io route | 4 passed |
| GT-layer | 13 passed; the pin of `lod_worker.rs` raised by 42 lines, reason beside it |
| Clippy | run again after the dome cap: no new warning from this step (one in the cap's test, fixed; the terrain crate then run alone) |

Not run: GT-bench GPU, GT-frame, the app route of GT-save, a device. The renderer changed only where the furrow share is
read, which is 1 with the switch off (GT-lod).

## For the merge with C-2

| File | This step's change |
|---|---|
| `stages/relief.rs`, `volcanism` | one field in the `Morphometric` literal |
| `stages/relief.rs`, `old_volcano_kinds` | one argument to `reprofile_calderas`; a line for `aged` and one argument to `stamp_supervolcano` |
| `stages/late.rs`, `late_kinds` | two fields in the `LateKinds` literal: `aged`, and `wrap` = planet and switch |
| `lib.rs` | the field and its default |
| `tests/layering.rs` | the pin of `lod_worker.rs` |

`late_kinds` keeps its `chan` argument, so C-2's water mask goes in unchanged. `tails.rs` is not touched. **C-2's vent rule (K3,
K4) and this step meet in one place:** it takes off every cell `late_kinds` moved, and a stamp across the seam is among them.

## What C-7 needs

- `volcano_age::FRESH_YEARS` is the split: a volcano under it has no weathering at all, so it can be stamped later as it is.
- Split `stamp_volcanoes_provinces_traced` into plan and stamp as an identity commit first (FR1 §2.4). The stamp needs from the
  plan only what the table's row holds, plus the shape and the gully seed, which follow from the centre and radius.
- `reprofile_calderas` never touches a volcano under 10 000 years except to swap a hashed caldera for a crater. That swap has to
  move with the young stamp.
- C-7 is what would make young cones look untouched: today's rivers and ice still cut them.

## The switch-on commit: branch `r1.5-c5-on`

Two commits of the C-2 lane first (the load rule `params::R15_FIXES` and its pin, copied), then the switch-on as the last commit:
the default, the `PARAMS` row, `NOT_OFFERED`, `EXCLUDED`, `JS_PATHS`, `R15_FIXES`. **Approved (Ruling LC item 35); it goes on after the check.**

- Tests that state a rule were given the rule: a fix is on whatever a save says, so the round trips compare with it on, and the
  "old save without belts" digests are taken with R1.5's fixes off, as when they were recorded. No digest was changed.
- The three `knowledge_eval_*.json` fixtures were regenerated, because their worlds moved.
- **After C-2's switch-on is merged, regenerate those three again,** and record the ignored pins there: `fh_r2_baseline`,
  `g1_baseline`. Recorded on this branch they would be wrong the moment C-2 lands, so they were not.
- For `DECISIONS.md` §7p: "`volc.age_weathering` (2026-12-22, R1.5 C-5, Ruling LC items 11 and 19): every volcano is weathered by
  its own years, and a dome or maar may cross a planet's seam; on for every app world, saved ones too; off in
  `WorldParams::defaults`, so no JS golden moves."

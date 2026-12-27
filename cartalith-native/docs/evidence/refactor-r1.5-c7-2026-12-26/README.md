# C-7: young volcanoes are stamped after the ice (`volc.young_after_ice`), built and off, 2026-12-26

> **Corrected 2026-12-27.** Two statements below are false: "no cone lost" and "no hole". The independent check (`../refactor-r1.5-c7-verify-2026-12-27/`, sections 2 and 3) found young islands flattened to a plate at 1 m, and holes of up to 2 735 m where K7 worked the ground out near the top of the world.
> Both are mended in `../refactor-r1.5-c7-fix-2026-12-27/`, which also replaces the smoothing (section 1, choice 2 of section 3), K7's duty 2 and the measurements and pictures here.

Branch `r1.5-c7`, worktree `C:/cw/c5`, from `claude/codebase-refactor` (`383d4a526`). Not pushed. Four commits: the identity (`4887a12d8`), the switch (`ec340d182`), its tests (`8a197f430`), this folder.
The owner approved the idea (OG-2, Ruling LC item 35) and sees the pictures before it goes on. **Off everywhere: no map changes until then.**

## 0. For the owner

**What changes when it goes on.** A volcano younger than 10 000 years came after the last ice. Today it is on the map before the rivers and the ice of the past work, so they cut it like an old mountain. With the switch on, the
land is worn without it, and then the volcano is laid on top: it fills the small valleys under it and stands whole. Older volcanoes, lava domes, maars and the supervolcano stay as they are.

**What you will see.** Only the young volcanoes change, about 1 in 4 of those planned. Their slopes are smoother and their rivers cut less deep. The rest of the map stays the same but for single cells beside a river. With the ice as the app has it, ice takes at most 4 to 34 m
on a map, so most of the change you see is the rivers that no longer cut the young cones; with the ice sliders at their strongest it cuts up to 461 m into a cone.

Measured on 22 maps (14 regions, 8 planets, cold, mild and hot) on the processor, 4 of them on the graphics card too, 3 with the strongest ice, and 2 small planets for the date line.

| Bar | Result | Met |
|---|---|---|
| Volcanoes under 10 000 years come after the ice, none older does | 115 of 512 come after (54 scoria cones, 51 stratocones, 10 shields); 84 more are young but too small for the grid and were never drawn | yes |
| The sea level stays the same | the same to the last bit on every map | yes |
| A young cone on ice stands clean, an old one carries the marks | strongest ice: up to 421, 461 and 342 m cut into young cones before, none now; the old cones keep their marks | yes |
| No cone lost | ~~each of the 115 is on the map~~ **False: some ended as a flat plate at 1 m** (the check, section 2). Three small ones are now nearly hidden: two under a younger, much larger volcano, one at the top of the height scale | ~~yes~~ **no** |
| No cone twice | none | yes |
| No hole, no wall at the foot | ~~no cell is lowered~~ **False: K7 left holes of up to 2 735 m under the highest cones** (the check, section 3). K8 lowers none. Steps of over 50 m at the foot: 1 501, against 1 692 as volcanoes are stamped today; on three maps a few more (2, 7 and 4) | ~~yes~~ **no** |
| No dry river | none, of 385 000 river cells | yes |
| No lake cut off | away from the cones at most 1 lake cell a map is gone (strongest ice: 13 gone, 17 come). On one map a lake between young cones is mostly gone (105 cells, now 8) | yes, with that note |
| No town in the water | none | yes |
| No town on a young cone where none was before | **7 before and 7 now, but 6 of the 7 are in other places** | **no** |
| Nothing breaks at the date line | tests, and two small planets with a young cone over the line: whole on both sides | yes |
| Processor and graphics card do the same | the same changes to within a metre on the 3 regions; the planet is another world on the card to begin with | yes |
| Time | nothing runs twice; the two new stages take at most 21 ms together, on a quiet machine, three runs alike | yes |

**The largest changes, one cell, in the finished map:** +4 173 m and -3 630 m (seed 7103), -3 682 m and +3 208 m (seed 7101), all on a young volcano: where a river had cut a gorge into it, and where the ground under it is worn lower. On one hot map of the volcanic kind
(seed 7106, volcanoes up to 34 km high today) -11 257 m and +5 217 m. Away from the volcanoes at most +488 m and -279 m, single cells beside a river that took another course; with the strongest ice -2 622 m (seed 7108).

**Other things that move:** 880 of 911 towns stay in their cell, and people change by -1.2 % in all (most: 7108, -14 %). Domes 34 to 32, maars 8 to 9.

**Pictures** (`sheets/`, off beside on; whole map and closer; drawn by the app's own library, looked at by a script only, `sheets.txt`): `7101` and `7102` cold regions with 5 and 6 young volcanoes, `7102i` the same as 7102 with the strongest ice, `7103` the largest change,
`7206` a planet, `7109` a map where little changes. Each as `_sat.jpg` (Satellite relief) and `_nat.jpg` (Natural Vibrant). No frame is empty or black. Clearly different pixels: whole maps 0.0 to 0.4 %, close up 1.4 to 10.3 % on the regions, 0.0 to 0.3 % on the planet and 0.0 to 0.4 % on 7109.
Nobody has looked at them.

**For you to decide:** 1. does it go on? 2. scoria cones: see choice 1 of section 3.

## 1. How it works

The volcanoes are all planned first and then stamped, in the same order (commit 1; bit-identical). With the switch on two stages are added to the causal order (`cartalith_terrain::young_cones`, `stages::late`):

- **K7, the young cones off**, first in `tail_causal`: takes every young cone off the land again, by its row in the table, and its lava off the rock column. All that S8 to S14 worked out has seen the land with every volcano on it: this land is the planning copy, and no second copy of a stage is needed.
- **K8, the young cones on**, after the last erosion pass (`erode_finish_clamp`), before the repairs: lays them on the worn land, the oldest first.

A cone is laid on the ground **smoothed** over a third of its radius, or it would carry the valley under it up its own side and look as cut as before. Where it is thin it hides little: a valley is filled by at most two thicknesses of the cone, and a ridge higher than the lava stays out.

The five duties of `CAUSAL_ORDER_DESIGN.md` section 3.3:

| Duty | How |
|---|---|
| 1. Sea level and world top from all volcanoes | K7 comes after S10 to S12; `sea_level` asserted equal on every world measured and in the tests |
| 2. The late stamp stays under the world's top by the same soft rule | `soft_ceiling_undone`, then the cone, then `soft_ceiling_to`; per cell, so local |
| 3. The rock column sees the planned land, and the lava is as thick as the height added | K7 takes the lava cap off, K8 puts it on with its floor at the ground it was laid on: 0.00 m off on every world |
| 4. `land_at_remap` from the planned land | it is S12's, before K7 |
| 5. The supervolcano's host | its site is chosen before K7; a young host, and any young cone the collapse reached, is never taken off (Ruling DJ item 3) |

## 2. What reads the land between the two stamps

| Reader | Sees the young cone? | Why |
|---|---|---|
| First climate and drainage (S16, S17) | yes | they come before the tail. They only drive the first light erosion; the shadow of a mountain that is not there yet is a small error in a climate nobody sees. Moving them would change the switch-off order |
| Light erosion, the ice age's climate (K1), the ice, coast, slopes, long-term wear, sediments, tidal flats | no | it had not erupted |
| Craters (S11) | the crater is struck on the planned land | it stays in the ground and the cone covers it. An impact under 10 000 years on a young cone would be covered too: not separated, as neither the crater's nor the cone's order is known |
| Rock column (S14) | yes, then taken off and put back | duty 3. Where the lava is thinner than a ridge is high, the ridge keeps its own rock |
| Rock strength (`resistance_field`) | no, as today | it is made before any volcano (S7), and after K8 only K5 touches it, to record what the rivers cut. The carve itself reads the column, so it cuts lava |
| Pit fill, open sea, belt breach | yes | after K8 |
| Water sites, domes and maars | yes | after K8: a dome sits on the finished cone |
| Dry craters, lava benches | yes | after K8. A bench is cut into a fresh cone at the coast, as lava does |
| Coast hold (S24) | the planned coast | a scoria island that now ends just under the sea is held 1 m over it |
| Rivers, last climate, lakes, soils, towns, roads, hazards, deep-zoom furrows | yes | after K8, from the finished land and the same table |
| Supervolcano's ash marks | unchanged | where its ash outranks a young cone in the marks, the rock stays tuff, as today |
| The Erode tool and the rock painter's re-erosion, used later by hand | yes, as ground | a tool acts on what is there |

The reference's order (`tail_reference`) does nothing with the switch, and neither does a world without a volcano table.

## 3. Choices made

1. **A young scoria cone gets its whole planned height.** Its radius was sized for 45 % of that height (`CINDER_KEPT_SHARE`, measured in October 2026, when erosion took the rest). Today's erosion takes next to nothing: scoria cones of all ages keep 0.80 to 1.07 of it (49 cones on 10 maps).
   A young cone at 45 % would be lower than an old one beside it. **So every scoria cone of the app, old or young, now stands about twice as steep as measured ones** (height to width 0.18, Wood 1980). That was so before C-7; whether to make them lower is a separate decision.
2. **Smoothing over a third of the radius, a fill of two thicknesses:** judgements, no source. A tenth lets the valleys through, three radii levels the hills (both tested).
3. **A young cone the supervolcano's collapse reached stays before the ice,** not only the host: what fell in is gone, and a fresh cone in a caldera would read as an active vent. To the letter I-6 allows this for the host only. No such cone on any map measured.
4. **Oldest first:** a younger volcano buries an older small one under it (seed 7113, (7, 45); seed 7104, (446, 6)). Today both are added up.
5. **K7 and K8 print no trace row,** as `open_sea` did while its rule was off, so the recorded traces stand.

## 4. Measured

`measure/cpu.txt`, `gpu.txt`, `ice.txt`, `seam.txt`, `again.txt` (`tools/c7w.rs`; `pool.py` adds them up). 1 024 cells across; the small planets 256. 31 pairs of worlds that count, plus 38 small planets made only to find a cone over the date line.

- **On the cones** the regions' land moves by a middle of -90 to +10 m (7106 and 7112, with 4 cells, apart), from -2 533 m at the 1st hundredth (7101) to +3 575 m at the 99th (7103). Within half a radius beside them 4 to 98 % of the cells move by more than 1 m, at most 1.6 % by more than 100 m.
  Elsewhere at most 0.6 % by more than 1 m. A planet has only 5 to 52 such cells: a middle of -44 to +1 176 m on them.
- **On 7106** the middle is -2 903 m: eight young volcanoes lie on one another there, and the pile of a younger cone on an older one is lower than their sum.
- **Rivers on young cones** cut at most 694 m now (2 476 m before) on 7101, 441 (1 443) on 7103, 226 (1 797) on 7107. On 7109 still 1 314 (1 443): a river at the foot.
- **Old cones** away from young ones move by 0 to 13 m, one cell 51 m (7112).
- **The coast:** land gained up to 245 cells (7103), 85 (7101), 52 (7107); lost at most 7 (7106). A cone that is laid on wears no coast away.
- **Largest single cells** with their neighbours, before and after, for K7, K8 and the finished map: the `largest` lines. K8's own: +12 851 m (7103), +34 985 m (7106), the height of the cone itself.
- **The two domes gone** (7201, 7205) had the young cone, 2 cells wide, as their parent; none of the eight sites on it was free any more (`again.txt`: one more "no site"). Which of river, sea, map edge or another summit refused each was not separated.
- **Towns on young cones:** new on 7101 (52,463), 7103 (906,272) and (910,214), 7105 (338,456), 7106 (510,338) and (505,383). Four stand at 1 m on the coast, one at 143 m, one at 3 063 m where the land was already 3 089 m high. There is no rule against towns on volcanoes, on or off.

## 5. Tests and mutants

`young_cones::tests` (10, on made-up ground), `late.rs` (1), `engine_it/young_cones.rs` (4, generated worlds): I-6, I-7 (equal draws), I-8 (equal table order), the sea level; the graph's rules (`stage_graph.txt`) hold K7 and K8 in their place, and I-1 to I-5, I-9 and I-10 stay green.
**55 mutants, one for each new constant and branch and for each wrong place in the order: 55 red** (`mutants.txt`, `tools/mutants.py`, green control, sources compared after). The first run left 6 alive and one that did not build: one branch was dead and is gone, the age law was read where every cone is
fresh and is gone, and three tests were sharpened.

## 6. Gates, switch off

| Gate | Value | Against `../refactor-r1.5-c4-on-2026-12-26/` |
|---|---|---|
| GT-bench CPU, GPU, planet | `3656d9253a701518` / `0d494bae12c38067`; `92263429a11864e6` / `28e238d7b30d1603`; `a0e150a7df257a30` / `009441c1bdcc4e8b` | equal |
| GT-lod, GT-export, GT-info | `4207cf25c14503fc`; `5b3b227ee250afb5`, 12; `6744e633f182a2f8`, 96 | equal |
| GT-world | 1 925 lines | the 1 918 equal; one new line a route, the switch itself |
| GT-base | fh_r2 7, g1 5 | equal |
| GT-coast | 90 digests | 90 of 90 equal |
| GT-switch | R0's plus the ten keys and one field, `young_after_ice: false`; without them all four have R0's sha256 (`tools/switches.py`) | equal, one field more |
| GT-save, io and app route | 5 passed, no record moved | equal |
| GT-trace | graph 15 passed; both references, causal and not, 13 passed | equal |
| GT-lint, GT-layer | no warning on a new line; layering 13 passed | not in C-4-on's list |
| Parameters | 210 rows | equal |

**The full suite, once, on the committed code:** 7 943 passed, 0 failed, 258 ignored, 92 binaries, doctests 1 / 0 / 2 (`par_test.py`). That is C-4-on's 7 928 and the 15 new tests. After it only this folder was added.

## 7. Not run

- The gates with the switch on. Every gate that makes an app world with a young volcano will move; the switch-on takes them again.
- GT-frame, a device, a save that is loaded and generated again with the switch on. No person has looked at the pictures.
- The Erode tool and the rock painter on a young cone.
- Regions wider than 3 200 km and grids over 1 024 cells with the final code.

## 8. The switch-on

One commit, the files of C-4's (`8c8a55665`):

1. `cartalith-engine/src/lib.rs`: the field's comment. `cartalith-godot/src/params.rs`: `p.volc.young_after_ice = true` in `defaults`, a `PARAMS` row `volc.young_after_ice`, `NOT_OFFERED`, `JS_PATHS` with an empty path, `R15_FIXES` (not `LOADS_WHEN_ABSENT`). `param_catalogue.rs`: `EXCLUDED`.
2. Tests: `params_it/param_catalogue.rs` (211 rows, both lists), `params_mapping.rs` (`exactly_the_ruled_divergences_ship_at_the_app_boundary`, `FIXES`, the neutral list, the switches of the old save), `resave_gate.rs` (`KEYS_SINCE_THE_FIXTURE`, 11), `layering.rs` (two line counts), `stage_graph.rs` (`OPEN_STEPS` empty).
   `an_old_save_regenerates_with_the_fixes` demands that the key moves its world: that world needs a young volcano.
3. Pins that keep it off: `gf0_geology_harness.rs`, `coast_detail.rs`, `mrb_belts.rs`, beside C-4's.
4. The three `*.app.tsv` records of GT-save. The reference values of GT-bench, GT-lod, GT-export, GT-info, GT-world and GT-base, where they move.
5. Decide whether K7 and K8 now print trace rows, and record the causal traces again if so.
6. `DECISIONS.md` section 7p, `CAUSAL_ORDER_DESIGN.md`, `GENERATION_PARAMETERS.md`, `PROGRAM_OUTLINE.md`, `SAVEFILE_COMPAT.md`, `REFACTOR_PLAN.md`, `OUTSTANDING_WORK.md`, `STATUS.md`, `archive/OUTSTANDING_DONE_LOG.md`.

## 9. Lines for the other documents

- **`STATUS.md`**, Codebase refactor: "C-7 is built and off (`volc.young_after_ice`, 2026-12-26, branch `r1.5-c7`): volcanoes under 10 000 years are laid on what the rivers and the ice left. It waits for its check and the owner's look."
- **`OUTSTANDING_WORK.md`**: "C-7: independent check of `r1.5-c7`, then the owner sees `refactor-r1.5-c7-2026-12-26/sheets/` and says on or off." New rows: "Scoria cones stand about twice as steep as real ones since erosion takes little off them (`CINDER_KEPT_SHARE`): owner decision." "A volcanic map of 800 km plans a stratocone of 34 km (seed 7106): check the height law on hot small maps."
  "Towns may stand on the slope of an active volcano (7 on 22 maps, with or without C-7): wanted?"
- **`REFACTOR_PLAN.md`**, C-7: built, off; the choices of section 3 here.
- **`LARGE_ITEM_RULINGS.md`**: nothing until the owner decides.

Tools (`tools/`): `c7w.rs` with `wire.py` (the harness), `pool.py`, `build.sh`, `gates.sh`, `switches.py`, `save.sh`, `mutants.py`, `pic_build.py`, `on_tiles.gd`, `pics.sh`, `sheets.py`.

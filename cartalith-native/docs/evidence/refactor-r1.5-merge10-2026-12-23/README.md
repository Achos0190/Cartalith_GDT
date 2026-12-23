# The join `r1.5-merge10` and SW-2: sediments, lifted beds, sunken calderas and towns on the world's own rock, switched on

2026-12-23, `C:/cw/t8`. The working branch with FX-10d, FX-10e and the look and window fixes (`c0b940ec7`), then `r1.5-c10-cover` (`dde3e743a`), `r1.5-c9` (`7364cca84`) and the evidence of their checks (`r1.5-c9-verify`, `r1.5-c10-verify`). Not pushed.
**`r1.5-og11d` (`92b415a8e`) is not in it**: its check found a fault; it is not an ancestor of the head.

- **On in the app** (Ruling LC items 51, 53 and 54): `gen.geology_cover`, `gen.rebound_lifts_beds`, `gen.collapse_below_sea`, `civ.rock_column`; for saved worlds when they are generated or populated again. Opening a project moves nothing.
- **Land, rivers, towns and tiles change once, on every world.** No recorded world stays as it was.
- **With the four forced off, the same binary gives FX-10d's joined values,** one by one, so nothing but these four moved anything.

## 1. The join

Three conflicts: two entries of `DECISIONS.md` (both kept), the count of order rules (47 and 72, from 46 and 71 and mine), one import in `volcano_kinds.rs` (both). No call the maths guard objects to.
**Test gaps of the checks, closed, each with its mutant red:** a supervolcano's floor leaves the coast hold (`stages::relief::tests`); S4k hands on how far an arch stands, and S14 takes the volcanoes off (`engine_it/platform_cover.rs`). The comment at `WORN_PER_LIFT` now says 2.2 m for each metre an arch *stands*.
Seen with the last: S14 does not take every volcano off whole. Where cones overlap a remnant stays, and 0.6 % of the cells beside volcanoes name another rock than without them (1.8 % if it took none off). Small, not changed.

## 2. Reference values of this tree

They replace those of `../refactor-r1.5-fx10d-2026-12-23/README.md`, "On the joined tree". "Alone" says which switch moves the value by itself (`runs_log.txt`: g cover, b rebound, r rock column, c calderas).

| Gate | Value | Was | Alone |
|---|---|---|---|
| GT-bench CPU | `terrain=3656d9253a701518 civ=0d494bae12c38067`, 46 towns, 67 ways | `497ed02ddc9fcb5f`, `6d83c248aadf3130`, 45, 65 | land: cover, rebound; civ: those and the rock column. No caldera of this world lies below the sea |
| GT-bench GPU (this PC's card) | `terrain=92263429a11864e6 civ=28e238d7b30d1603`, 45 towns, 61 ways | `bd6bd09d1e6d0bc5`, `e5c247c04553aad8`, 44, 59 | not measured |
| GT-bench planet | `terrain=a0e150a7df257a30 civ=009441c1bdcc4e8b`, 49 towns, 73 ways | `17b3cd2ee56a27e3`, `ee0ceb94b94db41b`, 52, 76 | as CPU |
| GT-lod | `4207cf25c14503fc`, 130 of 144 tiles | `296c00d982b043e5` | cover 130, rebound 95, calderas 50 (the region's), rock column 0 |
| GT-export | `5b3b227ee250afb5`, 12 artifacts | `f2b53354744fe1e3` | not measured |
| GT-info | `6744e633f182a2f8`, 96 tiles | `dd24cce54575b57a` | not measured |
| GT-world | `world_lines.txt`, 1 911 lines, 273 a route | 1 897 | changed lines of the seven routes: cover 200, rebound 116, rock column 109, calderas 7 (its own parameter only) |
| GT-coast | `coast_digests.txt`: 90 of 90 moved | | not measured |
| GT-switch | R0's four dumps plus the nine keys of `R15_FIXES`, on in the app, off in the engine; rows and hidden list too | five keys | |
| GT-save | the io records as they are; the three app records: `params.json` 132 bytes longer, the four keys, nothing else | | |
| GT-base | `AT_CURRENT` 20 of 20 rows (relations, belief, urban; roster none), `G1_0` 20 of 20 (manpower; governments none), the `ea0` lines: standing 141 / 10 / 139, 109 with E over 1 (118), 9 at the cap, industrial 247 / 2 / 41. **Still 290 of 290 ordered, every ruled bar holds** | | not measured |
| GT-trace | both stage references as they are | | |
| Knowledge fixtures | the three made again | | |
| Parameters | 209 rows | 205 | |

**Tests that changed with it:** the two that lose their world take seed 31337, as C-10's table says; a test that saves and reopens a world now saves its rock column, as the app does; `an_old_save_regenerates_with_the_fixes` holds nine keys, the calderas on archipelago 24601 at 512 cells; the GF-0 harness keeps the four off.

## 3. Together for the first time (`together.txt`, `tools/sw2.rs`)

| Question | Answer |
|---|---|
| Which rock stands in a sunken caldera under the sediment cover? | **Andesite, on every cell of floor and wall** (archipelago 24601, island world 8, the 150 km map: 14 932 floor cells, 13 806 of the wall). On the rim and the flank 86 to 100 % andesite, the rest tuff. No sediment, no granite |
| A caldera below the sea over a planet's date line | **None came up on 60 small planets of 160 volcanoes each,** as none did on 250 in C-9. The stage test holds the case (`a_caldera_over_the_date_line_leaves_the_hold_on_both_sides`) |
| A town's rock against the panel's | **the same at all 158 towns** of four worlds, and all four civilisations stand on the column. The old label named another rock at 123 of them. No town in water |
| An old project | opened, nothing moves: GT-save's app route re-saves three old projects, every member as recorded but the four new keys, and the stored towns keep the old rock (`rock_column` absent). Generated again, the populated one of 2026-12-21 is another land and its towns stand on the world's own rock. **A project older than the rock model (saved before 2026-09-27) gets neither sediments, own rock nor calderas:** its save has no `geology_model`, which then loads off (Ruling EV), and without it these fixes have nothing to act on. That is today's rule, not new; the owner's "today's rules" for such projects comes later (`old_projects.txt`) |

## 4. Gates

On `d982ea3c3` (`final.txt`):

| Gate | Result |
|---|---|
| **The full suite** | **7 878 passed, 0 failed,** 258 ignored, 90 binaries, doctests 1 / 0 / 2 (layering and the JS goldens inside) |
| Stage graph with trace; stage references, both orders | 15; 13 |
| GT-base on the new pins | 12 passed (7 and 5). With the four off, on the old pins: 7 and 5 |
| GT-save | io route inside the suite; app route: the probe's own PASS, then 5 of 5 on the new records |
| Clippy, capped | 923 warnings, no error |
| **In a window on the desktop,** a library of this code, a project copy, scratch settings | `_regenflow_probe`, legs `same, waiting, other, old`: a world made, saved, opened, generated again, another seed, an older project; closed by itself with exit 0. 105 checks, 0 failed |

After these gates only this folder was added.

## 5. For the documents pass

`DECISIONS.md` §7p, `GENERATION_PARAMETERS.md` (209 rows) and `SAVEFILE_COMPAT.md` are done in the switch-on commit. Lines owed:

- **`REFACTOR_PLAN.md`:** C-8, C-9 and C-10 "built, checked, **on** since SW-2, 2026-12-23 (`refactor-r1.5-merge10-2026-12-23/`)". C-9's row: strike "same cause as ice that cannot open a fjord": it is wrong, the check agrees. The gate table: GT-lod, GT-export and GT-info as above; GT-switch nine keys.
- **`STATUS.md`:** "SW-2 on: continents wear sediments, calderas below the sea are bays or lakes at most 300 m deep, towns read the world's own rock"; the three rows out of "Open".
- **`OUTSTANDING_WORK.md`:** the same three out. The fjord row: ice takes at most 8 cells of a world below the sea; a fjord needs ice that flows on below the snowline. New small rows: a flooded caldera gets no landmark pin; calderas above the sea keep a too large drop; the ground under overlapping volcanoes (section 1). C-10's own rows stay (the drawn map keeps its old rock tint, GF-9).

## 6. Not run

GT-frame, a device, timing (C-10 asks for one: its stage adds noise and a look at every plate for each cell), any look at a picture.

Files: `runs_log.txt`, `final.txt`, `world_lines.txt`, `coast_digests.txt`, `ea0.txt`, `together.txt`; `tools/`: `wire.py` (the measuring binary, the four by environment, with `sw2.rs`), `arms.sh`, `rec.py`, `app_save.sh`.

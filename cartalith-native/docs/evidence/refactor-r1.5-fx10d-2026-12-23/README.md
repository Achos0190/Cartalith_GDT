# FX-10d: the second half of the maths calls

**Continued the same day, after the map look, the date line switches and the window margins came in: see "On the joined tree" at the end. That section holds the
values in force.** The sections between are the state at `58a06ef0c`, before that join.

**Purpose (Ruling LE item 2):** one seed gives one world on every device. 236 calls of the platform's maths now use `cartalith-jsmath`, our own code, and a
guard test holds every crate to it. Branch `r1.5-fx10d`, from `98f567cf7`, not pushed. 2026-12-23, Windows PC, CPU. No switch (Ruling LA (ar)).

## What a user would notice

- **Land, sea, rivers, places, people, roads, sea lanes: nothing.** On 20 worlds no height moved by more than 0.7 mm, and none of the others moved at all. **Two more worlds, looked at later, do move a little: on one planet two rivers and a road go one cell aside for a few cells. See the end.**
- **About one town in thirty has another street plan.** 27 of 877 towns, on 17 of the 20 worlds. Most differ by a few houses; 7 are visibly laid out anew (building
  count 2 to 11 % other). It shows as soon as an old project is opened, without regenerating, because a town that is not frozen is laid out live. On worlds made from
  an imported heightmap it is one in eight (17 of 130). **Allowed by the owner, Ruling LC item 49.**
- **A frozen town keeps its plan,** and is listed as "drawn by older rules" at each opening until it is laid again: `URBAN_RULES_VERSION` is 32.
- **One close-up picture changes a little.** Of six tiles compared, one (800 km world, 16 times closer) has 12 % of its pixels changed, nearly all by 1 or 2 of 255,
  35 of 41 984 by 5 to 10. Two others change by 1 at most, three not at all. Why: the water, see the end.
- **Not yet the same on every device:** worlds made on the graphics card, and what stands under "Left for later".

## Commits

| Commit | What | Calls | Records it moves |
|---|---|---|---|
| `3b6aaa1ba` | terrain | 139 | GT-world: `ws.volcanoes` (ages), 7 lines |
| `9dad67d90` | erosion, nine of them `pow` in hot loops | 16 | GT-bench CPU and planet, GT-lod, GT-world 49 more lines, GT-coast (see below), `g1_baseline` 4 rows and six hashes, two old-save digests in `params_mapping.rs` |
| `850524d4c` | engine: peak height, plate count and headings, geological clock (its message says 11 calls; it is 10) | 10 | two knowledge fixtures, 112 river heights by at most 3 steps in the last place |
| `fddba7dea` | spatial: strokes, fills, ruler | 13 | none |
| `e2fe15a9d` | gpu: numbers handed to the card | 4 | none |
| `5d8a1ef57` | app: town sites, drawn river course and width, sea winds, a pin's town, a dragged road's end | 20 | none |
| `71dda01dd` | the town generator, rules 32 | 34 | 7 of 19 pinned fixture towns |
| `b6dd64b36` | the guard | | |
| `58a06ef0c` | the stage records re-taken, two line pins (`bank_site.rs` +1, `g1_baseline.rs` +2) | | `stage_reference.txt`: 11 of 19 worlds, `_causal`: 7 of 8; volcano ages; in `rock_ws` also the rock column, in `no_carve` the land from the erosion passes on |

**Not every commit is green alone:** the stage records are red from `3b6aaa1ba`, and the two line pins of `layering.rs` from `9dad67d90`, both until `58a06ef0c`. I found them
only in the last gate run. Merge the branch whole.

Every call, with what became of it: `sites.tsv` (236 to helpers, 244 left). The plan's numbers were a little low: terrain has 161 calls, not 124; urban 34, not 29.

- **No JS golden moved and no tolerance was touched.** No ported line got further from its golden.
- **One test bar changed, by the same ruling:** the wall refit may change a town's people by 12 % instead of 10 %. One fixture went from +9.4 to +10.8 %: a last digit now
  picks a wall course with ten wall lots more. The other half of that test (no street lot, no block added or removed) is as strict as before.

## Twenty worlds

`tools/fx.rs`, `tools/cmp.py`; 150 to 3 200 km, an archipelago, four planets, the app's settings. Full lines: `worlds.txt`.

| | |
|---|---|
| Worlds where any height differs | 4: 0.034 % of the cells at 150 km (seed 4242), under 0.01 % on the others (600, 800 and 1 200 km) |
| Largest difference | 0.0007 m |
| Sea level | the same on 20 |
| Peak height | another last digit on 6 (about 1e-12 m) |
| Land, lake and river cells | the same on 20 |
| Places, people, names, roads, sea lanes | the same on 20 |
| Town plans | 27 of 877, all by the town generator's own commit: the land, engine and app commits add none |

**The first half's fear did not come true:** a place that changes rank and re-lays its neighbours (6 of 11 towns on one planet then) was not seen on any of these.

Towns laid out visibly anew: r400a #15 (2 213 to 2 076 buildings), r800a #13 (5 272 to 4 946), r800b #24 (2 132 to 1 961), #23 (3 058 to 3 148) and #37 (440 to 449),
r800d #4 (5 087 to 4 884), r1200 #3 (4 982 to 4 426).

Imported heightmaps (`tools/towns.rs`, three worlds): 17 of 130 plans with `urban_snap_inputs` on, 22 with it off. No town turns, no site digest moves.

## New reference values

They replace those of `../refactor-r1.5-sw1-2026-12-23/merge/README.md`.

| Gate | New value | Moved by |
|---|---|---|
| GT-bench CPU | `terrain=497ed02ddc9fcb5f civ=6d83c248aadf3130`, 45 towns, 65 ways | erosion; civ did not move |
| GT-bench GPU (this PC's card) | `terrain=bd6bd09d1e6d0bc5 civ=e5c247c04553aad8`, 44 towns, 59 ways | not split by commit; civ did not move |
| GT-bench planet | `terrain=379d5e0a58fa1dda civ=7060ab11ee846eaa`, 56 towns, 90 ways | erosion; civ did not move |
| GT-lod | `106ec6b4967e5a4c`, 66 of 144 tiles | erosion |
| GT-export | `77b9b4d63b082ad4`, **unchanged** | |
| GT-info | `03089b1bc6c1e6ff`, **unchanged** | |
| GT-world | `world_lines.txt` here, 1 890 lines, 56 moved (8 names in seven routes) | terrain 7, erosion 49 |
| GT-coast | `coast_digests.txt` here, 34 of 90 moved, no planet; every land share is the same | run once, at the end |
| GT-trace | the two `stage_reference` files in the tree | terrain; `no_carve` also erosion |
| GT-base | `g1_baseline` in the tree; `fh_r2_baseline` **unchanged** | erosion |
| Old-save digests | `0x2a14_ec40_a2bf_81e5` (was `0x1cb0_c51d_202c_0989`), `0x2a09_81f2_61f5_dc1a` (was `0x208c_1e74_0e96_eaa0`) | erosion |
| GT-save, GT-switch | unchanged, both routes; no switch added | |

`g1_baseline`: all 327 lines it prints, rounded to a tenth of a man, are the same before and after; only the hashes of the full numbers move.

## What stays on the platform's maths

244 calls, each in the guard's `ALLOWED` with its reason: they draw, measure or talk. The large ones: `render.rs` 109, the printing tools, the readouts under the pointer,
the assistant's place facts, the delta arms (towns read the river without them).

**Left for later, because the map-look lane has these files (done since, see the end):**

| File | Calls | What |
|---|---|---|
| `cartalith-terrain/src/amplify.rs` | 10 | **shapes land:** the detail between the cells, from which a cut-out region is made. Needs `exp2` and `tanh`, for which there is no helper yet |
| `cartalith-godot/src/render.rs` | 109 | one shapes something: `keep_maar_lakes` decides which cells of a crater are lake, and towns read that. The rest draws |
| `cartalith-godot/src/lod_bridge.rs` | 2 | draws only |

In `ALLOWED` the first two are marked LATER.

## The guard

`cartalith-jsmath/tests/std_maths_ban.rs` now reads every crate folder, new ones included, and reads words instead of lines. Of the ten ways round it (the check of 2026-12-22,
finding 7) nine are closed: `<f64>::sin`, `x.sin ()`, `f64 :: sin`, an alias, a line break, a comment, a second function of an allowed name, a file merely called
`*_tests.rs`, `libm::sin`. Open and said in its header: a macro that is handed the name, a glob import, `libm::pow` (its name is an integer's method too). **Shaders are not covered.**
Clippy's `disallowed-methods` is no longer worth a second list, in my view.

`js_sin`, `js_cos` and `js_tan` hand angles of 823 549 radians and more to the platform; the largest angle I found in the land code is about 13 000 (the wander waves on a planet).

## Time

`tools/quiet_time.py`: old and new release program in turn, 4 runs of 2 each. **The PC was busy (66 % CPU before, 49 % after), so read these as rough.** Medians, milliseconds:

| | 800 km, old | new | planet, old | new |
|---|---|---|---|---|
| Whole run | 9 721 [9 438 to 11 377] | 9 775 [9 441 to 10 400], +0.6 % | 9397 [8556 to 11703] | 9 792 [8 701 to 10 316], +4.2 % |
| Tectonics | 3 177 | 3 288 | 2 749 | 2 888 |
| Volcanoes and craters | 990 | 986 | 807 | 808 |
| **Erosion** | 1 830 | 1 813 | 1 377 | 1 503 |
| Civilisation | 3 231 | 3 143 | 3 938 | 3 907 |

Within OG-7's 10 %. `pow` in erosion costs nothing I can see at 800 km and perhaps 0.1 s on a planet, inside the spread. The town generator is not in this bench and was not timed.

For a quiet run, about 12 minutes; the programs are ready in `C:/cw/t8-target/fx10d/time`:

```
python -I C:/cw/t8/cartalith-native/docs/evidence/refactor-r1.5-fx10d-2026-12-23/tools/quiet_time.py
```

## Gates on the final commit

| Gate | Result |
|---|---|
| All tests of the crates touched and of those that read them (14 crates), at `b6dd64b36` | 7 284 passed, 2 failed (the line pins, mended in `58a06ef0c`), 257 ignored |
| Again after that: app, engine, jsmath | 3 004 passed, 0 failed, 220 ignored |
| Layering; stage graph; stage records, with trace | 13; 15; 13 passed |
| Ignored baselines `fh_r2`, `g1`; knowledge | 7; 6; 18 passed |
| GT-save, io and app route | 4 passed; probe 6 of 6, then 1 passed |
| Clippy, capped, against SW-1's check | 986 against 987; the two extras are other lanes' (`bake_bridge.rs`, `lib.rs`), no error |

**Mutants** (`tools/mut.py`), each an exact literal against a green control:

```
terrain, province seeds: std cos	control green(4)	mutant red	KILLED
terrain, belts: operands of atan2 swapped	control green(4)	mutant red	KILLED
erosion, stream power: std pow	control green(4)	mutant red	KILLED
erosion, routing weights: another exponent	control green(118)	mutant red	KILLED
spatial, radial strokes: sine and cosine swapped	control green(22)	mutant red	KILLED
gpu, clay: std ln	control green(4)	mutant red	KILLED
app, river width: std pow	control green(4)	mutant red	KILLED
app, sea lanes' wind: a type alias	control green(4)	mutant red	KILLED
guard: paths not seen	control green(4)	mutant red	KILLED
guard: a second function of an allowed name passes	control green(4)	mutant red	KILLED
guard: a file only called _tests.rs	control green(4)	mutant red	KILLED
engine, peak law: base and exponent swapped	control green(432)	mutant red	KILLED
```

## Not run, and limits

- The full suite (the verifier's), a window, a device. That a phone now gives the same world is argued from the code.
- The bank sites and drawn rivers of the running app (`bank_site.rs`, `river_meander.rs`) are not in the 20 worlds: those town plans are laid on the traced rivers.
- **The world comparison is with two binaries of one PC.** It shows what changed, not that two devices agree.

## Texts due

- `STATUS.md`: *FX-10d is built: every call that shapes a world on the processor uses our own maths (248 calls); town rules 32; the guard holds every crate.*
- `OUTSTANDING_WORK.md`: strike FX-10d. The small find about clippy's `disallowed-methods` can be closed.
- `REFACTOR_PLAN.md`: the reference values of the last section.

## On the joined tree

`357c950ec` joins `claude/codebase-refactor` (`ccb13e7e1`). Three conflicts: the distances of `edifice_pits.rs` keep both the wrap over the date line and our hypot; `g1_baseline.rs`
has the other side's planet rows, my four 800 km rows and six hashes taken again; two line pins. The new code of the look and the switches brought no call the guard objects to, but one in `amplify.rs`.

| Commit | What | Calls |
|---|---|---|
| `6db408f21` | `keep_maar_lakes`: which cells of a maar's crater stay lake; towns read it | 1 |
| `200829514` | `amplify.rs`: the detail between the cells. `js_tanh` is new, V8's own (0 of 300 008 arguments differ from `node`, std on 52 498; `tools/tanh.js`); `2^x` is `js_pow(2, x)` | 11 |

**No call that shapes a world on the processor is left on the platform's maths.** The rest of `render.rs` and `lod_bridge.rs` draws only and stays: no key, save or comparison reads a tile's pixels,
so two devices may differ by a colour step. The guard names `render.rs` function by function now, so a new call there is seen. Shaders stay as they are.

### Why one tile changed more than its heights: the water

`tools/tile.sh`, on the new look, seed 810621 at 800 km: the tile drawn with each grid of the world as it was with the platform's `pow`. 16 times closer, pixels that differ, those by 5 or more, the largest step:

| Everything as before | Only the heights | Only temperature, or rain | **Only the discharge** |
|---|---|---|---|
| 5 308, 88, 11 | 378, 0, 1 | 0 | **5 013, 88, 11** |

So it is still there on the new look, and it is the wetness of the ground, read from the discharge. **A last digit in a height can turn the way of the water** where two neighbours lie equally low: on this world 446 of
2.7 million cells have a discharge that differs by more than a tenth, 61 of them streams of 100 cells of catchment and more, the largest 929 (the world's largest river has 877 000). Where a stream takes another way its bed
follows: 229 cells moved by over 10 cm, one by over 1 m (1.6 m). The 20 worlds above have the same in small: rivers, as cells of the river mask, did not change on any. It is a tie decided the other way, no worse and no better.

### Values in force

They replace those of `../refactor-r1.5-merge8-2026-12-23/README.md`.

| Gate | Value | |
|---|---|---|
| GT-bench CPU | `terrain=497ed02ddc9fcb5f civ=6d83c248aadf3130`, 45 towns, 65 ways | civ as before |
| GT-bench GPU (this PC's card) | `terrain=bd6bd09d1e6d0bc5 civ=e5c247c04553aad8`, 44 towns, 59 ways | civ as before |
| GT-bench planet | `terrain=17b3cd2ee56a27e3 civ=ee0ceb94b94db41b`, 52 towns, 76 ways | both moved |
| GT-lod | `296c00d982b043e5` | |
| GT-export, GT-info | `f2b53354744fe1e3`, `dd24cce54575b57a` | unchanged |
| GT-world | `joined/world_lines.txt`, 56 of 1 897 lines moved, the same eight names as above | |
| GT-coast | `joined/coast_digests.txt`, 38 of 90 moved against `../refactor-r1.5-seam-on-2026-12-23/coast_digests.txt` | |
| GT-base, GT-trace, knowledge fixtures | in the tree | |

All of it was already so at the join: `keep_maar_lakes` and `amplify.rs` moved none of these values.

### One planet where it can be seen

GT-bench's planet (seed 12345, 2 048 cells, 19.6 km a cell), the same program with the platform's `pow` and with ours. **`pow` in erosion alone explains the whole difference:** with the platform's `pow` put back, the program gives
the old digests of the join, terrain and civ.

- **Two large rivers run one cell aside for two or three cells** (at column 415 instead of 416, rows 7 to 9; round 384, 99), and a smaller one round 138, 20. The bed goes with them, so single cells there differ by 80 to 520 m: 251 cells by over 1 m,
  10 by over 100 m, of 2.1 million.
- **One road of 76 takes a course at most one cell aside.** All 52 places keep their cell, name, kind and people; their stored suitability moves in the sixth to fourth digit, which is what else the civ digest reads.
- Seven more worlds of the joined tree compared the same way (four planets of 1 024 cells, 800, 1 200 and 3 200 km) and a planet of 2 048 cells with other settings: no river cell, place, road, lane or plan moves.

So over 29 comparisons a river or a road moved on one. It is again a tie decided the other way. **This goes beyond last digits and came to light after the erosion commit was in; the owner has not seen it.**

### Gates on `200829514`

| Gate | Result |
|---|---|
| All tests of 14 crates | 7 315 passed, 0 failed, 257 ignored |
| Stage graph; stage records, with trace; layering | 15; 13; 13 passed |
| `fh_r2`, `g1`; knowledge | 7; 6; 18 passed |
| GT-save, io and app route | 4 passed; probe 6 of 6, then 1 passed |
| Clippy against SW-1's check | 987 against 987, no error; the one new line of mine (`tanh.rs`) is mended in the commit after, `x = x * y` to `x *= y`; jsmath's tests run again |
| Tile time, before and after `amplify.rs`, twice in turn on a busy PC | no difference established (800 km, 16 times closer: 30.9 and 30.0 ms before, 30.6 and 31.4 after) |

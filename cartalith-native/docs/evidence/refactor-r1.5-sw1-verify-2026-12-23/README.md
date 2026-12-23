# SW-1 verified (independent check), 2026-12-23

Branch `r1.5-sw1-verify` on `r1.5-sw1` (head `df283203c`). The builder's evidence is `../refactor-r1.5-sw1-2026-12-23/`. Nothing here is merged,
pushed or switched on; no device, no picture opened (every look is a script's number).

## Verdict: ready for the owner's yes

Nothing found that a user would see as wrong and that the order does not own. Three things the owner and the coordinator should know before saying yes
(section 4, the details are there): **(a)** the 150 km map loses 42 % of its lake cells, and it is *not* the carve draining hollows as the builder's list
suggests but ground that is higher now, before the carve; **(b)** the planet's "river behind a 39 m wall" is no drawn river: it is a one-cell channel
stub no run passes through; **(c)** the planner's discharge is lost by the carve, as the builder said, but the proof for *why* differs (section 6), and it
is not new: today's order has it as badly on close maps and SW-1 makes it better on wide ones. All of it is in the sheets' range or inherited.

Also for the coordinator: **`r1.5-sw1` is based on `cdfd4f7ad`, older than the docs pass 7 on `r1.5-merge3` (`1f47f6cdf`).** The crates are identical between the
two; the documents are not, and SW-1 edits no document (its texts are "texts due", builder README section 10). The merge will conflict in `DECISIONS.md`,
`GENERATION_PARAMETERS.md` and `SAVEFILE_COMPAT.md` unless the texts are applied on top of docs pass 7.

## 1. "Only the three switches move anything" - held

Same binary (`tools/sv.rs` wired by `tools/wire_s.py`, which restores every source byte for byte; `git status` clean after each build), the three forced off by
`SVV_OFF=ckv` at the end of `params::defaults()`. Every old record is reproduced; all-on reproduces the builder's new records exactly.

| Gate | all three off (old record) | all three on (builder's record) |
|---|---|---|
| bench CPU 800 km | `c88c4ad7cf4a64f9 / 23d3e0d8aa93d235`, 43 towns, 60 ways = old | `0ea1661af214cc3c / 6d83c248aadf3130`, 45 / 65 = builder's |
| bench GPU | `1cc4d6f53d934736 / 8e0465ff7dce3852` = old | `2a03108bf9bb0eef / e5c247c04553aad8` = builder's |
| planet 40 075 km | `b9e6d91a1eeeb199 / 6d36dbf0f97a102c`, 55 / 83 = old | `05b8618c45fe2276 / 7060ab11ee846eaa`, 56 / 90 = builder's |
| GT-export | `ed579ee2496165c2` = old | `77b9b4d63b082ad4` = builder's |
| GT-info | `2c69715e08a2c163` = old | `03089b1bc6c1e6ff` = builder's |
| GT-lod | `24554e6069c08462` = old | `506cbceb63a218e0` = builder's |
| GT-coast (90 digests) | **90 of 90 equal** to the LC-31 check's record (which equalled R0) | **90 of 90 moved** |
| GT-world (1 862 lines) | the 413 non-parameter lines equal the then-main record (`refactor-r1.5-seammaths-verify-2026-12-22/gt_world_lines.txt`); the 7 new lines are `ws.volcanoes_aged` | 242 of 1 862 differ (builder: 242) |

`runs/gates/` has the digest lines and the sorted coast and world lines. The GPU and planet benches are the ones the builder did not run per switch; I ran them
all-off and all-on, not per switch (the three switches were not separated further: see section 11).

## 2. Moved expectations: moved by the switches, not by a re-baseline

The old pins, taken back from `cdfd4f7ad` into the same binary (`SVV_OLD=1`):

- `fh_r2_baseline` (7 tests) and `g1_baseline` (5, with `ea0_ecological_ordering_diagnostic`): **all pass with the three off** against the old pins. With the three on they
  **fail** against the old pins (fh: "M1/M2: 20 of 20 worlds moved"; g1: `g1_0_baseline_columns` and `ea0_ecological_ordering_diagnostic`). So every re-recorded row of the
  two files is the switches', and is exactly reproducible under off. (`runs/pins/`)
- The three knowledge fixtures (`knowledge_eval_9137/24601/71077345.json`): the **old** files equal what the engine produces with the three off; the **new** files
  equal what it produces with them on (`committed_fixture_worlds_equal_what_the_engine_produces_today`, both arms ok).
- The two tests that took another seed (`runs/pins/seed_*`, the old and new seed run against both arms):
  - `port_candidates_move_onto_the_shore`: seed 12345 and 314159 pass with the three off and **fail on the test's own premise** with them on ("the fixture has a port
    candidate with no sea in its box"); seed 1 passes both. It is a reach failure of the fixture, not a behaviour failure: the new order moved the one port the
    old seed needed. The new seed is still a real test (the premise assertion that guards its reach passes, and then the move assertions run).
  - `provinces_follow_terrain_through_reprovince_and_polity_move`: seed 483920 passes off and fails on a premise `expect("a reshaped province")` on; seed 912345 is the reverse:
    it fails its premise with the three off ("the fixture must reach the growth note") and passes on. The seed is chosen because the shipped order reaches the premise
    on it. Same reading: the old seed's failure is "the fixture no longer reaches the case", which is ruled behaviour (the land under the province moved), not a regression.
  I did not mutation-test the new seeds' assertions.
- Not sampled by me, but all mechanical: the registry count 200 to 203, `params_mapping` neutral lines, the round-trips with `settle_fixes`, `resave_gate` (three keys written true;
  `params.json` compared apart), the layering pins, the `stage_graph.txt` literal. All pass in the full suite (section 10).

Coverage gap to know: `gf0_geology_harness.rs` forces the three **off** (it replays the old order), so the GF-0 bars are not tested on the shipped order.

## 3. The load rule (`R15_FIXES`) and `WorldState::volcanoes_aged`: 79 checks, 0 fail

`tools/sv.rs::sv_load` (`runs/measure/load.txt`; two seeds, 256 by 192 at 150 km; control: the tiles' furrows read the record, so the checks below cannot pass vacuously).

- **Old project, whose save says false, and one whose save lacks the keys (every older build):** opens complete with no warning; the three are on after opening; the land is bit
  for bit as made; the record says unstamped (no `volcanoes_aged` in the geology member); the tiles at 16 and 64 times round the largest volcano equal the tiles of the
  as-made world, with the live switches on; the export's rock inputs say unstamped; **saved and reopened**: still unstamped, same land, same tiles; the second save writes the fixes
  `true`; **regenerated**: it is the new world of its seed, not its old land, stamped, and its saved-and-reopened tiles are the regenerated world's.
- **A project from today's code:** reopens stamped and bit for bit, tiles equal.
- **`params.json` with each of the three keys at `false`, 0, 0.0, "false", null, [], {}, -1, 1e9; native block a string, an array, null, absent; state null:** all three on after opening, every time.
- **Odd `volcanoes_aged` in the geology member** (hand-made): `false` and absent open complete and unstamped; a flag `true` with no volcano table opens complete, no table.
  **A non-boolean value (a string, a number, null, "true", an array) makes the whole geology member unreadable**: the project opens "incomplete", with the warning
  shown, and without its rock column and volcano table. That is how every odd known field of that member behaves, so it is not new, and only a hand-edited file reaches it. A row is
  cheap (read the flag leniently) but it is no blocker.

An opened, not regenerated project looks as it was made: yes, by the checks above. The one thing that changes silently is *regenerate*, which gives another land by
ruling (builder section 7, point 5; the update offer does not say so; the builder noted it).

## 4. Seed 4242 at 150 km (`runs/measure/lakes.txt`)

**Lakes.** Today 33 lakes, 13 975 lake cells; with the order 38 and 8 032; all three on 57 and 8 134. 12 lost bodies of 30 cells or more hold the loss (6 813 cells,
of them 3 416 in one). All of it is the causal order alone (order and all-on agree).

- The lost lakes are **not drained hollows**: of the 6 684 cells in the 12 largest, "outlet cut" is **0**, "floor raised" is 6 684. Today they are water at 25 m above the sea
  in a basin whose pour point is 82 m, whose ground stood at 1 m before the late breach (pits at sea level, 1 m above it, in land that stands at the 25 to 82 m of the lake's rim and above). In the new order the same cells
  are ground at 113 to 476 m (median 226) **before their own carve**, with no hollow left (58 cells of 3 416 are still in one) and no other water. The count of closed hollows over
  20 m is unchanged (dry 22 and 22; lake 32 and 33), and the late breach now drains 176 hollows of 100 cells or more where it drained 60: the new order has more of its sinks opened as valleys, not
  pits. So the loss is "the old land had sea-level pits there, the new land does not", which is the C-2 order's doing, upstream of the carve and of LC-31. I did not isolate which
  reordered stage removes the pit (the switch is one switch). A closed pit cut down to the sea in land that stands hundreds of metres higher round it has no real-world model, so realism leans to the new land;
  but this is the one change on that map a user would see at once (the lake of the crater frame), so it belongs on the sheet's list, as the builder has it.
- **White ground, 5 % to 24 %.** `climate_check`: with the order, the stored temperature is **exactly** the one recomputed from the finished land (0.0 % of cells over 0.5 degrees, land and window);
  today's stored temperature is that of a different land: over the volcano window mean 2.37 against 0.20 below zero recomputed (28.7 % of its cells over 0.5 degrees, 90th percentile
  12 degrees), over all land 13.73 against 13.70. The old climate was computed before the late stamps (domes, maars, craters) and the carve changed the ground; the closing refresh
  of the order reads the finished land once. The window's 2.8 degrees is the lapse rate over the massif's cells the old climate did not know were high. **Right for the order.**
  (All-on: -0.55 in the window, the C-5 ageing moves the massif's heights slightly more.)

## 5. Planet seed 9001: the "shut mouth" behind a 39 m wall (`runs/measure/dbg_planet.txt`, `planet.txt`)

**Cause: the cell is a one-cell channel stub that no drawn river passes through; the river beside it reaches the sea.** The detector flags cell (844, 738): a channel cell, bed 1.0 m, whose
sea receiver (843, 739) sits at a corner with side cells of 40.3 and 41.5 m. The run list (`V_DBG`) shows the only run within one cell is run 3579 (five points, half-width 0.04 cells):
it ends at (843, 737) towards the sea cell (842, 738), and pass 3 of `carve_network` cuts that step's lower side (842, 737) from 14.7 m to 1.0 m: the drawn mouth is open. The stub (844, 738) stands on the held
coast (1 m above the sea, `coast_hold`), is in `chan` and in no run, so the carve never visits it. The other "shut" mouth of the order, (258, 935), has sides of 1.0 m against a bed of 0.0: a 1 m sill.
Today's order has 5 on that world (beds 2 to 26 m). Nothing a user sees is shut; the number "2" in the builder's table counts stubs.

## 6. The planner's discharge: the carve loses it; the stated mechanism is unproven (`runs/measure/drain.txt`, `disch*.txt`)

Measured on the channel cells whose trace flow is 20 cells or more (150 km seed 4242; 400 km seed 1999):

| land the drainage is computed on | 150 km, today: discharge / trace flow p10 / 50 / 90 and share under 0.1 | 150 km, all on | 400 km, today | 400 km, all on |
|---|---|---|---|---|
| before the carve | 0.75 / 0.98 / 1.18, 0 % | 0.77 / 0.99 / 1.17, 0 % | 0.65 / 0.98 / 1.28, 0 % | 0.70 / 0.97 / 1.27, 0 % |
| right after the carve | 0.00 / 0.018 / 1.00, 65 % | 0.00 / 0.016 / 1.00, 66 % | 0.00 / 0.27 / 1.21, 47 % | 0.00 / 0.78 / 1.23, 34 % |
| finished land | 0.00 / 0.011 / 0.93, 72 % | 0.00 / 0.016 / 1.00, 66 % | 0.00 / 0.07 / 1.22, 51 % | 0.00 / 0.78 / 1.23, 34 % |

- **Confirmed: the carve takes the water out of its own channels** (0 % under 0.1 before, 65 % after; the later stages add a little more today and nothing with the order's closing refresh).
- **Not confirmed as stated:** 55 to 60 % of the channel steps do have a neighbour lower than the river's next cell, and the carve cut most of those neighbours (`diversion` lines); but the
  discharge ratio is the same with such a neighbour (median 0.015) and without (0.016). A diversion upstream starves every cell below it, so a per-cell test cannot show the cause; only
  the before/after table can. The side-cell bowls are a likely mechanism (the graded bed falls 0.04 m per 0.073 km cell, so a disc of a neighbouring bend cuts a side cell below the next bed cell)
  but that is a hypothesis.
- **Not new, not a regression:** today's order loses it as badly on close maps (0.018) and the order improves it on wide ones (400 km median 0.27 to 0.78; 800 km 0.82 to 0.89; planet 0.82 to 0.90).
  It only shows in the planner on maps of 150 km and closer.

**Smallest fix, as a row (not built):** in the closing refresh (`passes::closing_refresh`), after the moisture correctors, set `flow_discharge[i] = max(flow_discharge[i], trace_flow[i])` on every `chan` cell,
the trace flow being the `flow_for_network` the carve was cut with (it must be kept to there, today it is dropped in `river_carve`). One pass over the channel cells; moves only the planner's and the hull table's discharge on
the river cells. The larger alternative (stream burning: route the final drainage on a surface with the bed cells set one cell-level below the neighbours they could be diverted into)
fixes the cause but moves the whole drainage and the climate correctors that read it. The row needs an owner decision (it moves the planner), and a GT bar: "discharge / trace flow under 0.1 on fewer than 5 % of the channel cells at 150 km".

## 7. D-2's switch-on list (read in the code; documents are the coordinator's)

For each of `gen.causal_tail`, `crater.own_age`, `volc.age_weathering`: default `true` in `params::defaults()` and `false` in `WorldParams::defaults()`; a PARAMS row (registry 203); in `NOT_OFFERED`;
in `param_catalogue.rs`' `EXCLUDED`; in `JS_PATHS` as `("key", "")`; in `R15_FIXES`; not in `LOADS_WHEN_ABSENT`, so neither `rules_absent_from` nor `rules_behind` offers them.
`crater.age`'s catalogue text and its `slider_speed` (0.25 / 1 / 4, "never none") agree. **Documents are not in the branch**: `DECISIONS.md` section 7p and 7l-i, `GENERATION_PARAMETERS.md` (203 rows),
`SAVEFILE_COMPAT.md` section 8.4 (`volcanoes_aged`), `STATUS.md`, `PROGRAM_OUTLINE.md` are the builder's "texts due" (its README section 10); I read them and they match the code.

## 8. The timing (`quiet_sw1.txt`, copied from `C:/cw/quiet_sw1.txt`)

Region 800 km: today 7 366 ms, new 7 508 (ratio 1.019, OG-7 limit 1.10 times 8 176: within); planet 7 093 to 7 370 (1.039); region with the ice off 6 935 to 7 273 (1.049). Quiet machine (1.9 % CPU over 5 s, no build, no Godot).
I did not re-time; I checked that `old.exe` and `new.exe` are what the file says, by running both (`runs/measure/exe_*.txt`, `runs/gates/exe_sha256.txt`): both 51 037 696 bytes; `old.exe` prints today's digests
(CPU `c88c4ad7cf4a64f9 / 23d3e0d8aa93d235`, planet `b9e6d91a1eeeb199 / 6d36dbf0f97a102c`, ice off `045ea3479fef630b / c1dcf3ed94dba683`) and `new.exe` the new ones (`0ea1661af214cc3c / 6d83c248aadf3130`,
`05b8618c45fe2276 / 7060ab11ee846eaa`, `fa2bdbfc4de083e3 / 1038a40abc7ed0b5`), the same as my own build's. The stage split in the file shows where the time goes: erosion 449 to 1 425 ms, climate 980 to 191.

## 9. GT-frame: what new reference frames are needed (not made)

Every probe that generates a map (14 of 15) draws a different world now, so the R0 reference set no longer applies; `viewerframe` (seed 1200, 5 frames) and the `declutter` export frames are byte gates.
The set is the 38 R0 runs of `refactor-r0-2026-12-21/baseline_gui/all_results.json`, which are 29 distinct probe-by-form cells (the rest are repeats). **Needed:** one full run of the 29 cells with
`tools/run_probe.py <probe> <form> --proj <copy> --out-root <run>` (about 30 to 45 minutes of wall clock, windowed, under the `C:/cw/.win_lock` lock, scratch `APPDATA`), as the new reference;
a **second** full run for the gate (`tools/frame_gate.py --ref --run --masks`), with the masks of `refactor-r2-0-2026-12-21/lane-d/masks/` kept only if leave-one-out on the two sets does not leak (the masks were
built from 4 to 5 runs per cell; rebuild them from 4 to 5 new runs if it does, which is the expensive path: 29 cells times 5 runs, about 3 hours). `civilcensus` opens a project and `savereopen` loads one headless, so those two
keep their projects. So: **2 runs (about 1 to 1.5 hours) in the likely case, 5 in the bad one.**

## 10. Full workspace suite, once, at the end

`par_test.py --workers 1 --threads 3 --heavy-threads 3`: **passed 7 785, failed 0, ignored 257, binaries 89**, doctests 1 passed, 2 ignored (`runs/gates/par_test.txt`).
By name, **0 of R0's 7 535 test names are gone** (the 3 that do not show are doctests, run apart), 202 are new. This includes GT-switch (`switch_dump`), GT-save (`resave_gate`) and the layering gate.
Clippy over the workspace, all targets: 987 against R0's 991, the same five extras as the LC-31 check (`collapsible_if` in `stages/surface.rs`, `type_complexity` in `layering.rs`, three `unnecessary_cast`), 0 errors (`runs/gates/lint.txt`).

## 11. Not run

- Each switch alone (GT-coast, GPU, planet): only all-off and all-on. Because every old record is reproduced all-off in the same binary and every new one all-on, a switch moving something that
  the other two also move is not separated; the three belong to one ruling and ship together.
- Which reordered stage removes the sea-level pits of the old 150 km land (section 4).
- A fix of section 6 or 5, as asked; mutation tests of the two new seeds; the timing again; GT-frame; GT-has and GT-deny; any device; any picture.
- No spot mutants of my own (the LC-31 check's two were killed by SW-1's new tests, as the builder said).

## Files

`tools/sv.rs` (the measuring module; `sv::lv_measure`, `sv::lv_seamscan`, `sv::sv_load`), `tools/wire_s.py` (wires it in, builds, restores sources), `tools/gates_s.sh`, `tools/runs_s.sh`,
`quiet_sw1.txt` and `.sh`, `runs/gates/*`, `runs/measure/*`, `runs/pins/*`. Scratch binaries and the full gate outputs are in `C:/cw/sw1v/` and are not kept.

# C-2: the causal tail (2026-12-22)

`REFACTOR_PLAN.md` rows C-2 and C-3; `FR1.md` §2.3; Ruling LC items 11, 16, 18, 20 and 22. Branch `r1.5-c2` from `r1.5-c2-prep`
(`a1f1c6f1b`), worktree `C:/cw/t8`, not pushed. `gen.causal_tail` is **off everywhere** and has no `PARAMS` row. The
switch-on waits on `r1.5-c2-on` for the owner's eye (OG-10).

| Commit | |
|---|---|
| `5681ebf32` | the review of the preparation: scan holes closed, nine order rules added, four dropped, the count pinned (test only) |
| `ced03c810` | GT-world prints one line a parameter, compared by name (test only) |
| `72115eca8` | the causal order in `tail_causal`; its invariants hold; its rules and its record |
| `61e30d7b9` | maars sited by the trace's own network; rivers keep their beds beside them |
| `1cd6ef318`, `5738cd3a8`, `86b213bb7` | mutants, gate script, measuring harness |
| `0837da656` | the line pin of `world_digest.rs` |

## 1. The order as built

`light_block` (only with a carve) · S20a velocity · **K1 climate on the eroded land** · **S20b ice** · S19f coastal, on its own flow · S20d
hillslope · S20e evolve cycles · S20f sediment · S20g tidal flats · S20h clamp · S21 pit fill · S22 belt breach · S23a supervolcano row ·
**K2 water sites** · S23b domes and maars · **K3 ground under the vents** · S23d dry craters · S23e lava benches · S24 coast hold · (only
with a carve: **K4 land to trace** · S19g1 river trace · **S19g river carve** · **K5 lithology after the carve**) · **K6 closing climate** ·
S23c flood-basalt row.

- One order for every world: K1 and K6 have no condition, ice on or off (Ruling LC item 22).
- **One function refreshes the climate:** `refresh_climate` is K1, K6 and the recompute after an edit. An edit that is undone and
  recomputed gives back the generated climate bit for bit, also on a world with no pass on, where the reference's order does not.
- 67 order rules speak of it, each with its reason (`stage_graph.txt`); eight recorded worlds hold it on the running code.
- Dynamic lithology (off by default) is updated after the carve (FR-1, fault 10).

**Two departures from FR-1, both measured:**

1. **§2.3 g, the maars' water from K1's discharge, does not work.** With it a river ran through 13 of 33 maars on 51 close
   worlds of 512 cells, against none in today's order. K2 is now the trace's own network on the land the vents are sited on.
2. **That alone was not enough** (16 of 36): a fresh maar is a deep hollow and pulls the river beside it in. So the rivers are traced on
   the land without the domes and maars (K3, K4) and cut the land with them: 0 of 36. The bar is Ruling DJ item 2.

## 2. The owner's condition: is the ice where the climate puts it?

**Yes, on every world and with the rock processes on and off.** 2 048 cells wide; three ice worlds, three warm ones (`ice.txt`, `ice_rock.txt`).

| Sum over six worlds | Rock off, today | after | Rock on, today | after |
|---|---|---|---|---|
| 1. Cells the ice cut, more than a cell from ground that passes its two tests | 0 | **0** | 0 | **0** |
| 2. Cells whose temperature is not that of the land the ice met | 0 | **0** | 14 331 374, up to 17.1 °C | **0** |
| 2b. Cells cut where the climate of that land has no ice | 0 | **0** | 36 | **0** |
| 3. Drawn ice off its own rule | 1 | **0** | 20 | **0** |
| 3b. Cells whose stored temperature is not the finished land's | 8 518 321 | **0** | 8 333 378 | **0** |
| Cells cut by ice that are still ice ground at the end | 94 to 99 % | the same | 92 to 99 % | the same |

4. **Ice off:** K1 runs and the ice cuts nothing (`noice.txt`).

Points 1 and 2 already held in today's order with the rock processes off and no velocity pass: the app's own worlds. What was
wrong there is 3b: the stored climate was that of an earlier land.

On the 24 worlds of section 3, with the rock processes off, points 1, 2 and 2b are 0 as well and 3b falls from 37 259 396 cells to 0. For point 3 the first runs counted
every drawn value above zero; the renderer's blur leaves values far below sight, under a ten-thousandth, further out than its one cell. Two worlds showed such
cells (1 120 today, 5 429 after). Counted from a ten-thousandth up, both have none (`p3.txt`).

A cold world with the ice switched off draws less ice than today (445 892 cells for 513 460): the draw is weighted by the stored
discharge, which is now the finished land's.

## 3. What changes with the switch on

24 worlds of 2 048 cells: five seeds with belts at 800, 1 600, 3 200 and 40 075 km, four classic at 800 km (`cut.txt`, `belt1.txt`, `belt2.txt`;
`tables.py` prints every world). Sums:

| | Today | After | |
|---|---|---|---|
| Channels that stop on dry land | 3 578 | **0** | better |
| Channels that reach the sea | 3 614 | 7 015 | better |
| River cells whose recorded floor is not the land | 317 654 | **0** | better |
| River mouth cells the coast hold lifted (C-3) | 179 | **0** | better |
| Ocean cells on river paths | 0 | 0 | same |
| River cells under the channel threshold, median of worlds: cell / bed | 31.4 % / 5.4 % | 30.2 % / 5.0 % | same |
| Lake cells / lakes / one-cell lakes | 937 364 / 3 113 / 443 | 925 245 / 3 063 / 439 | a little worse |
| Flank lakes of up to 3 cells (Ruling CO) | 14 | 13 | same |
| Straight short rivers at the shore (comb) | 172 of 36 886 | 204 of 36 596 | a little worse |
| River cells cut 500 m or deeper | 103 978 | 106 134 | a little worse |
| Domes / maars / maars with a river through | 27 / 20 / 0 | 27 / 20 / 0 | same |
| Rivers within a cell of an old one, median [least] | | 98 % [94] | |
| Towns within three cells of an old one, median [range] | | 54 % [35 to 70] | changed |

**Better**

- **Rivers end at water.** Channels that stopped on dry land: 3 578 on 24 worlds, now 0; channels that reach the sea 3 614 to 7 015. The coast hold used to lift their mouths (C-3: 179 river cells
  lifted, now 0), and the ice and the repairs used to bury them.
- **The drawn river lies in its bed:** river cells whose recorded floor is not the land's height: 317 654 of 1 328 681, now 0.
- **The stored climate and discharge are the finished land's** (section 2).
- No ocean cell on a river's path, before or after.

**Worse**

- **More deep gorges.** River cells cut 500 m or deeper: 103 978 to 106 134 (2 % more), river cells in a gorge of 500 m or deeper 105 364 to 107 693. On single worlds from 64 % fewer to 57 %
  more; on the three close maps (60 and 150 km) 1.5 to 2.7 times as many. Not new, and not made by the order: the carve lowers a river by a fixed
  share of the height scale at every cell, here 6 to 17 m a cell, so a river over level ground becomes a trench. Today the later stages fill part
  of it. Slots in level ground are as many as before (`slots.py`, 14 worlds, over 300 m: 5 144 to 5 109). **A row of its own is
  needed: `carve_channel_network`'s `drop` in metres a kilometre.**
- **Fewer lake cells:** 937 364 to 925 245 (1.3 %), bodies 3 113 to 3 063, one-cell lakes 443 to 439. Two worlds carry most of it. On 800 km seed 71077345 one basin of 2 147 cells is no longer drawn as a lake: its
  rim stands at 912 m instead of 997 m, and what it can hold is then under the classifier's least depth. On the classic 800 km seed 12345 the lakes
  lose 15 %. This is the parked lake-loss row: measured, not touched.
- **Towns move.** About 54 % [35 to 70] of the towns stand within three cells (1.2 km at 800 km) of an old one; the number of towns hardly changes.
- **Slightly more straight short rivers at the shore** (the comb's streak): 0.47 % to 0.56 % of the drawn rivers, never more than three, as before, in one
  block of 128 cells. There is no comb. CB-R2 per flank was not re-read: it is read on the belt's relief (S6), which the tail does not touch.
- **Close maps change most.** At 60 km and 2 048 cells the carve touches three quarters of the map, and half of the changed land moves by 60 m or
  more. On 51 close worlds of 512 cells the maars fall from 51 to 36: 43 of today's 51 stand on a river's carved bed, whose ground is not
  level yet when they are now sited, and the slope rule refuses more places. At 2 048 cells and 800 km or more none is lost.

**No real change:** the sea level and the land share; the hypsometry curve (no band moves by more than 0.26 % of the land); the coast against the DEM
measures (21 worlds: box dimension within 0.002, islands and large inlets equal, `coast.txt`); the moat (at most 0.5 % of the ground beside a
belt, `moat.txt`: measured, not touched); frozen land, mean temperature and rain; domes 27 and maars 20 (three moved on two of 24 worlds); flank
lakes of up to three cells 14 to 13 (Ruling CO); no active crater gained a lake.

**Design §4.5 expected almost no river cell to carry less stored water than a channel needs. It is 25 to 45 % in both orders,** cell for
cell, because a carved bed is flat and several cells wide and the water runs beside the drawn line. Counted over the bed's width it is
5 % [1 to 10] before and 5 % [1 to 8] after.

## 4. The volcano worlds (`cx.txt`: `volcano_cx_bars`, arms `app,causal_tail`)

Six census worlds, 800 km. Every bar of the harness holds: no ocean cell on a river's path; lakes of up to three cells 0.73 to 1.00 times today's
(bar 1.25); no water in an active crater; domes 6 and maars 9, all where they were. Outlets within five cells for 99.3 to 100 % of the land.
Towns within three cells 60 to 93 % (27 % on the Hawaii-like world, 19 towns to 22). One dormant caldera's lake (1 460 cells on 71077345) is gone
in this harness's plain classification and stays in the app's, which counts the water balance.

## 5. Time and memory

Release build, seven runs an order, one world a process, the orders alternating (`peak_c2.py`, `time.txt`), median [min..max]:

| World, 2 048 cells | Total s, today | after | CPU s, today | after | |
|---|---|---|---|---|---|
| region 800 km | 24.1 [16.8..44.8] | 27.4 [19.4..34.1] | 35.4 [33.8..35.6] | 34.8 [34.0..36.0] | CPU -2 % |
| the same, a second set (`time2.txt`) | 18.0 [14.3..55.6] | 18.5 [13.1..22.0] | 34.2 [32.7..36.3] | 35.3 [34.6..35.8] | CPU +3 % |
| region, no ice | 20.2 [16.5..23.7] | 20.6 [16.8..27.3] | 33.3 [32.3..34.3] | 35.4 [34.8..36.0] | CPU +6 % |
| planet | 20.9 [18.9..35.4] | 21.9 [19.2..33.8] | 40.8 [39.3..43.6] | 41.8 [40.4..42.6] | CPU +2 % |

**The wall time cannot be judged here (OG-7 is open).** Other lanes were compiling all the while: the region's two sets say +14 % and +3 %, with
spreads of over 100 %, and the first set's civilisation, which the switch hardly touches, is +26 %. The CPU time spreads by a few per cent and shows
no rise near 10 %. The 6 % without ice is the extra weather run the owner accepted. **It must be timed again on a quiet machine.**

Peak working set: unchanged (688, 657 and 523 MiB). Peak commit: 877 to 897, 845 to 866 and 689 to 746 MiB, so up to 8 % more on the planet.

## 6. Gates, switch off, on `5738cd3a8` (`gates.txt`, `gates.sh`)

| Gate | Output | |
|---|---|---|
| GT-par | `passed 7652 failed 0 ignored 242 binaries 86`, doctests 1/0/2, on `86b213bb7`; names against R0: 0 removed, 54 added | HIT |
| GT-coast, six arms | 90 of 90 identical | HIT |
| GT-bench CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235` | HIT |
| GT-bench GPU | `terrain=1cc4d6f53d934736 civ=8e0465ff7dce3852` | HIT |
| GT-world, by line name | 413 of 413 lines of the preparation's record equal. The seven whole-table `params` lines are now 1 428 lines, one a parameter: the record from here on is `world_lines.txt` (1 841 lines, sha256 `4220d9d1...`) | HIT; the literal `cfc29afb...` is of the old form |
| GT-trace, feature on | reference 19 of 19 traces and worlds; causal record 8 of 8 | HIT |
| GT-switch | only the engine's field `causal_tail: false`; the table and the not-offered list unchanged | HIT |
| GT-save, io route | 4 passed, nothing re-recorded | HIT |
| GT-layer | 13 passed, on `0837da656` | HIT |
| Clippy | as configured exit 0; capped 988, the same 5 extra and 8 gone against R0 as before | HIT |
| Goldens | inside GT-par; no golden file touched | HIT |

The first GT-par and GT-layer run was red on one thing, `world_digest.rs`' line pin; `0837da656` raises it for the per-parameter lines the review asked for.
Later commits hold evidence and one number in a doc comment.

**Mutants** (`mutants.txt`, `mutants_scan.txt`): 19 for the order (10 on the graph, 9 on run worlds) and 7 for the scan, all killed, the controls green before and after. An invariant each for I-1 to I-4 and I-8 to I-10.

## 7. The sheets (`frames/`): before left, after middle, what changed right

Each row is one zoom: x1, x4, x16, x64. The share under the right-hand map is the ground in that window that moved by a metre or more.

| Sheet | For the owner, in one sentence |
|---|---|
| `ice1600_4242_ice_and_snowline` | A cold region: the ice cut the land only where the climate has ice, before and after. |
| `warm3200_4242_ice_and_snowline` | A warm region: ice only on the high mountains, and only where the climate allows it. |
| `b800_12345_mouth` | A river that stopped just short of the coast now runs into the sea. |
| `c800_71077345_volcano`, `_moved` | Volcano country: the volcanoes stay where they were; valleys beside them run a little differently. |
| `ice1600_4242_moved`, `_calm` | The cold region where it changed most, and a place where next to nothing should change. |
| `b1600_31337_moved`, `_lake`, `_calm` | Mountains and lakes: a few valleys moved; the largest lake is as it was. |
| `w40k_31337_moved`, `_calm` | A whole planet: the picture is the same; single valleys differ up close. |
| `b800_71077345_moved` | **The worst place found:** a mountain basin stands about 100 m higher, its rivers cut deep slots, and a lake beside it is gone. |

The frames were made by the shipped tile code without a window (`causal_frames.rs`), and were **judged by numbers only: nobody has looked at
them yet.**

`judge.txt` reads every frame pair by numbers: the fine detail after against before is 1.00 in the middle at every zoom [0.87 to 1.66], and a third to one per cent of the pixels change; the outliers are frames in which
a river line came or went. The picture gets no softer or
harsher; where it changes, a river or its valley moved.

## 8. The switch-on (`r1.5-c2-on`)

**Prepared, not finished, and not committed as a switch-on.** The branch holds two commits on top of this one: `21698ba00`, the load rule (`params::R15_FIXES`: opening
a save never switches a fix off, tested for a save that says `false`, one without the key, one with no native block and the next new world),
and `87ffe97aa`, its layering pin. `21698ba00` alone fails `godot_free_lines_never_rise`; the next commit puts that right.

The switch-on itself is `switch_on.patch`, against `87ffe97aa`: default, row, `NOT_OFFERED`, `EXCLUDED`, `JS_PATHS`, `R15_FIXES`, and five test files. With it
applied the workspace gives 7 646 passed and 7 failed (6 tests, one with its companion):

| Still red | What it needs |
|---|---|
| `exactly_the_ruled_divergences_ship_at_the_app_boundary` | the switch in its list of authorised fields |
| `a_fully_non_default_table_round_trips_exactly` | to expect that a fix comes back on |
| `an_old_save_without_the_causal_belts_...` | its two recorded digests are of the old order: set the order back for them, or record them anew |
| `godot_free_lines_never_rise` and its companion | `params.rs` 2 910, `param_catalogue.rs` 434 |
| `civ_pipeline_tests::port_candidates_move_onto_the_shore` | its fixture world no longer has a port candidate without sea; the test is in `cartalith-godot/src/lib.rs`, which another lane owns |
| `knowledge_bridge` fixture worlds | `regenerate_knowledge_fixtures` |

The first four edits and the one in `lib.rs` were refused by the permission check when tried together, so none was made. After the owner's yes also: the pins of
`fh_r2_baseline` (M0 moves, seen) and `g1_baseline` (not run to its end), the re-save record, and the `DECISIONS.md` §7p line.

## 9. For the next steps

- **C-5** (volcano ages, NQ-6): domes and maars have their place (S23b) and their ground (K3). What an old maar looks like is C-5's. If C-5
  moves a stamp, K4 must take it off the traced land too.
- **C-6b** (craters): nothing here depends on it. S9 stays in the head; rivers now react to every crater change through the whole tail.
- **OG-11b:** `dry_active_craters` (S23d) now runs before the trace. Its flood still knows the sea by the map's edge.
- **OG-11c:** the breach (S22) still reads the world's seam as an edge.
- **S18**, the first discharge on a world without a carve, is computed and read by nothing in the causal order: one flow
  accumulation to save, once the reference's order no longer shares the head.
- **The carve's drop** (section 3) and **ice opening a fjord** (Ruling LC item 22) are rows for after the refactor.

## 10. Not run

- Nobody has looked at the frames. GT-save's app route, GT-lod, GT-frame and the progress probes (Godot) were not run. The marks now fall at the erosion,
  the trace and the closing climate, and the graph file holds them there.
- CB-R2 per flank; whether every lava bench is still reached by a flow; biome shares.
- The time on a quiet machine (section 5).
- Causal reference worlds on the GPU path.

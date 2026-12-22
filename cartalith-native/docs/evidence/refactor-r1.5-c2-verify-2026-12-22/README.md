# Verification of C-2, the causal re-order (2026-12-22)

Branch `r1.5-c2-verify`: `r1.5-c2` (`71a5cac84`) with `claude/codebase-refactor` merged in, no conflict. The merge changed no file under
`crates/`. Worktree `C:/cw/t8`, target `C:/cw/t8-target`, not pushed. Ruling LC items 22, 30 and 31; `REFACTOR_PLAN.md` C-2, C-3.

**Verdict: SWITCH ON. The order is right and nothing in it has to be mended first. Two things go with it: the owner hears the number for close
maps before the commit (section 5), and LC-31 follows directly and takes the belt breach with it.**

Tools: `tools/c2v.rs` (own counters, none of the lane's code), `edits.rs`, `load.rs`, `wire.py` (hooks them in, keeps the land after every
stage, restores the sources), `muts.py`, `gates.sh`, `quiet_time.py`, `sums.py`. World names starting with `v` are mine; the others are the lane's.

## 1. The checks

| # | Check | | Evidence |
|---|---|---|---|
| 1 | The order against the design | **CONFIRMED** | section 2 |
| 2 | The ice lies where its climate puts it | **CONFIRMED** | section 3 |
| 3 | Channels ending on dry land to 0; rivers in their bed; lifted mouths 0 | **CONFIRMED** | six own worlds: 591 to 0; 84 372 to 0; 121 to 0 |
| 3 | No river vanished to get there | **CONFIRMED** | mouths 2 246 to 2 256, channel cells +1.0 %, rivers of three cells or fewer 491 to 485 |
| 4 | "Slightly more straight short rivers at the shore" | **REFUTED**, in its favour | the lane's count needs the mouth at the water, and the old rivers stopped short of it. Counted with the mouth within six cells: 73 to 73 |
| 4 | "Fewer lake cells" | **PARTIAL**: true, harmless, cause not given | section 4 |
| 4 | "2 % more deep gorges ... not made by the order" | **REFUTED** | section 5: true in sum on wide maps; on close maps cuts over 500 m are 1.7 and 2.7 times as many, and the order makes them |
| 5 | Towns follow the changed ground | **CONFIRMED** | section 6 |
| 5 | "The number of towns hardly changes" | **PARTIAL** | true of the sum (24 worlds, 1 164 to 1 170), not of a world: nine of 24 change by more than 5 %, from 12.5 % fewer to 17 % more |
| 6 | Edits after generation agree with the new order | **CONFIRMED**, and better than claimed | section 7 |
| 7 | The load rule | **CONFIRMED**, one side effect | section 8 |
| 8 | `switch_on.patch`: 7 646 passed, 7 failed | **CONFIRMED** to the number | section 9 |
| 9 | Switch off: nothing moves | **CONFIRMED** | section 10 |
| 10 | Mutants | **8 of 9 killed**; the survivor is a gap in a test, section 11 | section 11 |
| 11 | Time | not judged; ready | section 12 |

## 2. The order

Read stage by stage in `tails.rs` against `CAUSAL_ORDER_DESIGN.md` §4.2 and `FR1.md` §2.3 h. The order is FR-1's, with K2 to K4 in place of
its discharge mask and K5 for its fault 10. **What a stage reads and something later still changes:**

| Reader | Reads | Changed after it by | Judged |
|---|---|---|---|
| light erosion, velocity | the first climate's rain | K1 | by design: the past's climate |
| coastal pass | K1's rain, its own fresh flow | nothing before it | right |
| K2 water sites | the land before the vents | S23b, S23d, S23e, S24 | right for a vent's site. Crater floors, benches and held coast cells move after it, so K2 and the trace can differ there; no river was found in a vent on any world |
| river trace | K1's rain | K6 | the allowed one (§4.5): a weather run less |
| river trace | the land without the vents (K4) | the vents stand again | **causal, not stale**: it is the ground the vent came up beside. The river keeps its bed and cuts the vent's skirt where it touches it. 13 domes and maars on my six worlds: no river cell inside, no maar opened; two skirts cut on `v400c`, 257 m at the deepest (62 m before) |

K4 puts the older ground back for the trace, also on a cell the coast hold lifted inside a vent's outline; the graph file says so. Not seen to matter.

## 3. The ice

Own test: the land just before and just after the ice, the climate worked out from that land here, and the snowline by latitude. Three ice
or warm worlds, rock processes off and on, both orders (`ice_off.txt`, `ice_rock.txt`), and the six worlds of `m1.txt`.

- **Cut ground more than a cell from ice ground: 0**, on every world, both orders. **Drawn ice more than a cell from ice ground: 0.**
- **The temperature the ice is handed is that of the land it meets: 0 cells off.** In today's order with the rock processes on it is off on up to
  916 101 cells, by up to 7.7 °C; the test sees that, so it can fail.
- The stored temperature is the finished land's: 0 cells off, against 6 793 to 449 099 today.
- The ice itself is weak: on the six worlds of `pits.txt` it cuts hardly any cell by more than 20 m (30 cells of a planet before, 8 after).

## 4. The lakes

The two worlds that carry the loss, and two more, followed stage by stage (`lakes.txt`, `m1.txt`):

- **800 km, 71077345: the 2 147-cell lake was made by the old order.** The basin spills at 912 m by itself. The belt breach fills the ground beside
  it and **dams it to 997 m**. In the new order the river then cuts that dam back to 912 m, and what is left is too shallow to be drawn.
- **`v800b`, 1 916 cells:** a sea inlet. The old order's coast hold closed its mouth, one metre above the sea, and left a lake behind it
  that stood at 106 m. The new order's river cuts the mouth open. `v800c`, 1 653 cells: a gorge the breach had dammed to 169 m.
- **Classic 800 km, 12345 (-15 %):** no lake of 40 cells or more went as a whole; its hollows hold less (50 184 to 43 546 cells). Not traced further.
- **Not in the lane's README: `near150_4242` loses half its lake cells** (13 975 to 6 787). The one lost lake I followed has its rim cut from 506 to 480 m
  by the deeper carve of section 5; the others I did not.

So the losses I followed are dams that today's late repairs built, and the carve's depth. None is a lake the order itself wrongly removes.

## 5. The deep slots: on close maps the order makes them

`pits.txt`, `flats.txt`, `lakes.txt`. The belt breach (S22) notches a sill by 50 m at most and **fills** a hollow deeper than that. Today it runs after the
rivers have cut the hollows open and finds little to do. Now it runs first, finds them closed, and fills them; then the river is carved
across that fill at its fixed 6 to 17 m a cell.

| River cells the carve cuts deeper than | 14 worlds, 800 km and wider | `v400c`, 400 km | `near150_4242`, 150 km |
|---|---|---|---|
| 200 m | 183 984 to 177 549 | 31 002 to 41 414 | 229 003 to 413 467 |
| 500 m | 52 561 to 51 599 | 10 410 to 17 442 | 60 960 to 162 419 |
| 1 000 m | 8 871 to 8 208 | 1 360 to 5 692 | 12 243 to 56 783 |
| 2 000 m | 1 065 to 1 137 | 0 | 0 |
| Cells the breach raised by over 50 m | 39 245 to 87 101 | 2 651 to 10 931 | 28 653 to 58 623 |
| Of those, then cut by over 200 m | **305 to 3 434** | **5 to 2 904** | **260 to 26 169** |

- **On maps of 800 km and wider nothing is worse in sum;** single worlds go from a third to 1.4 times. **On the two close maps cuts over 500 m are 1.7 and
  2.7 times as many, over 1 000 m 4.2 and 4.6 times.** The lane's README does say 1.5 to 2.7 for 500 m; the question put to the owner said "2 % more",
  which is the sum over the wide maps. **He should hear the close maps' number.**
- **The breach's new place is the whole cause.** With the breach left out of both orders the carve cuts equally deep in both: over 500 m 60 960 and 60 308 on
  `near150_4242`, 10 410 and 10 442 on `v400c`, 3 985 and 3 899 on `v3200b` (`abl_without.txt`). Leaving it out is no answer: it holds the closed
  hollows down (547 with it, 14 151 without, on `v3200b`).

- **Worst place: `v3200b` (seed 555, 3 200 km, belts) at 1572,1061.** Ground filled to 2 502 m, and a slot through it whose bed falls to 3 m above the
  sea and stays there for 112 cells, about 180 km, to the coast; 100 cells of this world are cut by over 2 000 m, against 16. In today's order the river lies at 903 m there. The owner has not seen this one: the sheet he approved
  shows a basin 100 m higher.
- **The slot's floor is a closed hollow, 436 m deep, drawn as a lake of 186 cells.** The bed is open all the way to the coast, but its last step into the sea is
  diagonal, and the carve cuts a side cell for a diagonal step only between two cells of a run. So the mouth stays shut by a wall of 439 m. An older flaw.
  It is the exception: over 16 worlds the hollows a carve leaves in its own bed fall from 55 to 31, those over 100 m deep from 10 to 7.
- **Dead-flat shelves**, the defect the breach was written against, do not come back in number: 53 437 to 57 959 cells on
  the 14 wide worlds, 135 827 to 37 200 on the two close ones.

It is no reason to keep the old order: the design placed the breach before the rivers on purpose (CO-7), and the fault sits in the two rules that meet,
the fixed drop and the 50 m cap. It is the reason to **do LC-31 next and to give it the breach as well.**

## 6. The towns

`towns.txt`: ten worlds, among them all nine whose count changes by more than 5 %.

- **The cause is the terrain, and nothing else.** The old world given the new land, rivers, discharge and climate gives the new world's towns: the same
  number, every one at its place (within three cells), on all ten. The same world run twice gives the same towns, and a discharge moved by one bit in
  every cell moves none: nothing random, nothing unstable.
- Given one input at a time, the river network moves most towns on nine of the ten worlds; then the discharge and the land; the climate least.
- The ten that moved furthest on each world, 100 in all, with their ground before and after: 73 had their land, river or lake change within 12 cells. The
  other 27 did not (23 hamlets, two towns, two capitals): they follow the towns around them, because placement keeps its distances and junction hamlets
  stand on the roads.
- Not traced: three of the lane's cold and warm worlds that also change by more than 5 % (7 to 12 %), and my `v3200b` (52 to 45) and `v400c` (44 to 40).

By Ruling LC item 30 this is accepted.

## 7. Edits after generation

`edits.txt`: a region, a planet and a world without ice, 640 cells wide, both orders, through the app's own functions.

| | Today's order | The causal order |
|---|---|---|
| Erode, undo, recompute | the climate and every discharge cell differ from the generated ones | the generated world, bit for bit |
| Sea level up and down again | the same | bit for bit |
| "Recompute now" with nothing changed | up to 192 099 rain cells move, and towns placed anew stand elsewhere | nothing moves |
| A sculpt stroke in a corner | **pulls down up to 11 023 river cells elsewhere**, some under the sea | none |
| Save, reopen, recompute | differs | bit for bit |
| Save, reopen, regenerate | | bit for bit |
| Forced lake | the mask and nothing else | the same |

- An edit goes through `refresh_climate`, which is now also the closing climate: there is no second order left in use. The river lines are not
  traced again after an edit; that is as before and documented.
- **Not covered:** regenerate with kept data (FX-08 is not in this tree). Colour paint holds no height and reads none.

## 8. The load rule

`load.txt`, on real files, one session's table throughout. The switch is on after: a save that says `false`, the HTML app's own export, a second
`false`, two projects of September, a legacy archive, a value of the wrong type, the update offer taken, and the next new world.

- The update offer never lists it, so the user is not asked; that is D-2 as ruled.
- No preset, archetype or template writes it: the shell sets only the keys it names, and the key is kept from the assistant.
- **Side effect, low:** an opened old world now has **the same atlas key as the world a regenerate makes, while the land differs**. Before, an old
  save regenerated its own land, so the key was right. A baked atlas is not read for drawing yet, but "bake" skips tiles that exist, so an atlas
  baked before a regenerate keeps the old land's tiles. It holds for every fix of R1.5, with or without a switch. Own row; drop the
  world's tiles on a regenerate, or put a build number in the key.
- **The comment in `switch_on.patch` is wrong:** "a row so a save records which order made its world". An old world saved again says `true`.

## 9. The switch-on commit

Applied to `r1.5-c2-on` merged with this branch: `par_test: passed 7646 failed 7`. **No failure is a real fault.** With the old order put back in the same binary, every
one of the world tests is green, `fh_r2` and `g1` included, so the new order is the only cause.

| File | What has to change | New value |
|---|---|---|
| `crates/cartalith-godot/src/{params,param_catalogue}.rs`, `tests/params_it/{gf0_geology_harness,param_catalogue,project_round_trip,save_round_trip}.rs`, `tests/params_mapping.rs` | `switch_on.patch`, as it is, but for the comment named in section 8 | |
| `tests/params_mapping.rs`, `exactly_the_ruled_divergences_ship_at_the_app_boundary` | set `causal_tail` in the list of authorised fields | |
| the same, `a_fully_non_default_table_round_trips_exactly` | after the load, `gen.causal_tail` is on: expect `original` with that key at the app's value | |
| the same, `an_old_save_without_the_causal_belts_regenerates_as_made_...` | set `causal_tail = false` in its two worlds and keep both digests: they then still prove the belts' load rule. Its doc says an old save regenerates "the terrain it was made with, bit for bit"; that ends with D-2 | otherwise earth `0x481c1b2e1f464325`, classic `0x5cdc02ad074faba3` |
| `crates/cartalith-engine/tests/layering.rs` | the pins; `the_ratchets_fail_on_growth_...` follows | `params.rs` 2 910, `param_catalogue.rs` 434 |
| `crates/cartalith-godot/src/lib.rs`, `port_candidates_move_onto_the_shore` | its shared world (seed 12345) no longer has a port without sea. Give this test a world of its own, seed **314159**: one town moves and harbours go from 1 to 2, and in the old order too (`port_seeds.txt`) | |
| `crates/cartalith-knowledge/tests/fixtures/knowledge_eval_{24601,71077345,9137}.json` | `regenerate_knowledge_fixtures`; tried: all 100 tests of the crate are green on them, no answer key moved | |
| `crates/cartalith-godot/src/fh_r2_baseline.rs`, `AT_CURRENT` | 20 of 20 rows: relations, belief, urban. The roster column stays | the run prints them |
| `crates/cartalith-godot/src/g1_baseline.rs`, `G1_0` | 20 of 20 rows: manpower. The governments column stays | the run prints them |
| the same, `ea0_ecological_ordering_diagnostic` | lines 895, 916, 1028, 1048, 1062, 1082 (`ea0_pins.txt`). Every ordering it asserts still holds | (126, 16, 148); 105; six digests; (239, 1, 50); (26, 0, 264); 14 |
| `tests/fixtures/resave_gate/*.app.tsv` | the app route: `params.json` gains the key. The io records do not move | re-record with `RESAVE_GATE_RECORD=1` after checking that it is the only difference |
| Records that name today's worlds | GT-bench (CPU: `terrain=60ab2dbca996dab2 civ=c7e833cd0f4e1a38 settlements=48`), GT-coast (90), GT-world, GT-lod, GT-export, GT-info, GT-switch, GT-func, GT-frame: new records, named in `REFACTOR_PLAN.md` §2. `stage_reference*.txt` and the JS goldens **do not move** | |
| `DECISIONS.md` §7p; `GENERATION_PARAMETERS.md` (201 rows and the new one); `STATUS.md`; `PROGRAM_OUTLINE.md` | the switch's line, saying that an old save regenerates with it on | |
| Prose that says "off everywhere" or "both boundaries" | `WorldParams::causal_tail`'s doc in `cartalith-engine/src/lib.rs`, `staleness.rs`, the C-2 README's head | |

## 10. Gates, switch off

On the merged tree (`gates.txt`, `tools/gates.sh`). Its `crates/` are those of `71a5cac84`.

| Gate | Output | |
|---|---|---|
| GT-par, once | `passed 7652 failed 0 ignored 242 binaries 86`, doctests 1/0/2 | HIT |
| GT-coast, six arms | 90 of 90 identical | HIT |
| GT-bench CPU / GPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235` / `terrain=1cc4d6f53d934736 civ=8e0465ff7dce3852` | HIT |
| GT-world, by line | 413 of 413 of the preparation's; all 1 841 of C-2's own record | HIT |
| GT-trace, feature on | reference 19 of 19 traces and worlds; causal 8 of 8 | HIT |
| GT-lod (the lane had not run it) | `4a97a55f7595ebf8`, one process | HIT |
| GT-switch | the engine's new field alone | HIT |
| GT-save | io route 4 passed (in GT-par); **app route run**: probe exit 0, 6 steps OK, 1 passed against the records | HIT |
| GT-layer | 13 passed (in GT-par) | HIT |
| Clippy | as configured exit 0; capped 988, 5 extra and 8 gone against R0, as before | HIT |

## 11. Mutants

Six of mine on the engine (release, `stage_graph` and `stage_reference` with the trace) and three on the load rule (on the switch-on tree). Controls green, or
unchanged, before and after (`mutants_engine.txt`, `mutants_params.txt`).

| Mutant | |
|---|---|
| A dome stays on the land the rivers are traced on | KILLED: the maar test and the causal record |
| The climate before the ice only where the ice is on | KILLED, by the scan alone (`replacing_stages_replace`); no recorded causal world has the ice off |
| The ice is told a temperature one degree too cold | KILLED: the causal record |
| A recompute after an edit routes without the roughness | KILLED: I-3 and the undo test |
| The carve is told of no lakes | KILLED: the causal record |
| **The water sites are unknown on a world with domes off and maars on** | **SURVIVED.** Both are switches the user is offered, so such a world exists. The code is right; no test holds it. A one-line case in `causal_no_river_runs_through_a_maar` (`kind_dome = false`) would |
| Opening a save does not settle the fixes | KILLED |
| The switch also loads off when a save lacks it | KILLED |
| The app ships the old order | KILLED |

## 12. The timing run (OG-7)

Ready in `C:/cw/c2v`: `r0.exe` (R0's own), `old.exe` (this tree), `new.exe` (this tree with the patch). When no lane builds:

```
python -I C:/cw/t8/cartalith-native/docs/evidence/refactor-r1.5-c2-verify-2026-12-22/tools/quiet_time.py
```

It refuses to start on a busy machine, alternates the three binaries, times the 800 km bench world, the planet and the bench world without ice, and prints
WITHIN or OVER against OG-7's 10 %. About 20 to 25 minutes for the seven runs it does unasked.

It was tried once with `--force` on a busy machine (`qt_smoke.txt`), to see that it runs and that `r0.exe` and `old.exe` make the same world; **those times are
not a result.** The three binaries must stay in `C:/cw/c2v` until then.

One thing it will show: the progress steps shift. The climate before the ice, the ice and the repairs now count as "Erosion", which becomes the
second-longest step, and "Climate" gets short.

## 13. For LC-31

- **Take the breach with it** (section 5): a river that will cut the sill anyway needs no fill before it. With `V_NOBREACH=1` the binary of `wire.py`
  measures without it.
- **Cut the side cell for a river's last, diagonal step into the sea too** (section 5).
- **Test the bed's own closure:** no closed hollow deeper than a few metres whose lowest cell the carve cut. `pits` in `c2v.rs` counts it.
- The drop is a fixed share of the height scale **per cell**, so finer grids and closer maps cut deeper: on `near150_4242` the carve touches
  1.25 of 2.69 million cells, and cells cut over 1 000 m go from 12 243 to 56 783 with this order.
- On the last cells before the sea the bed drops from about 60 m to 2 m within five cells and stays there; the coast shows it.
- Rivers still climb, in both orders: 5 286 steps to 4 277 on six worlds rise by over half a metre, up to 2 009 m on the planet, where a run crosses a
  hollow the carve keeps as a lake and the app does not draw (F-11).

## 14. Not run

- The time (section 12). GT-frame, GT-export, GT-info, GT-func and the progress probes: no Godot window was opened.
- Nobody but the owner has looked at the frames; I judged by numbers and did not open them.
- The app save route with the switch on, and the new records themselves: they belong to the switch-on commit.
- The ignored measuring harnesses that hold bars on app worlds (`gf4_bars`, the comb, the belts, the volcano worlds) were not run with the switch on. `gf0`'s are set
  back to the old order by the patch; the others will read the new one.
- Regenerate with kept data (FX-08) is not in this tree: whoever merges second should run its tests with the switch on.
- The GPU path in the new order: the tail runs no GPU stage, read at the code, not run.

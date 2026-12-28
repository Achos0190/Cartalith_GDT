# T2-f: the head of the terrain generation by itself (2026-12-28)

R2 step T2-f (`REFACTOR_PLAN.md` §3.5; owner Ruling LF item 6; the request is R-3 in `world-scale-preanalysis-2026-12-27/README.md` §4).
Branch `r2-t2f`, commit `644394b97` on `0c5eb1691` (`f0333335e` after it changes a comment of the test only), worktree `C:/cw/fx08c`. No behaviour changes.

## What it is

`generate_terrain_inner(p, force_precarve_flow, keep, tail) -> (WorldState, Option<HandDown>)`. `generate_terrain` picks the tail, by the line that stood in the
driver, and passes it with `keep` false. **The head alone** is the same function with a tail that does nothing and `keep` true.

`stages::HandDown` (private to the crate) holds, each as the stage named took it:

| Field | Taken by | On the test's three worlds |
|---|---|---|
| `belt_env` | S6 | region and planet; the Classic world draws no belt |
| `belt_weight` | S12 | all three |
| `cover` | S14 | all three |
| `held_curve` | S12 | all three; the curve itself only on the Classic one, whose land S12 levels |
| `land_curve` | K10 | the Classic one |
| `caldera_floors` | the tail (borrowed) | all three |

**Why the tail is an argument and there is no `fn head`.** The scan in `tests/stage_graph.rs` had to stay as it was, and it reads S1 to S18 and the statement `tail(...)` in the function
named `generate_terrain_inner`. A function of its own for the head would leave that scan with no stages. This way the driver with the flag off is the parent's: `move_check` finds
seven differences in it (`move.list`): the signature, three statements that copy only under `keep`, the line that picks the tail (gone to `generate_terrain`), and two for the pair handed back.

## Is the row's list complete?

Read again at `0c5eb1691`, with the volcano groups and the sea depth live. **Yes for what the row asks**: by their signatures the head's stages take nine values by value, plain numbers apart. Five are the row's; its sixth,
`caldera_floors`, is lent to the tail. The other four a tile does not need, by the pre-analysis: `oro` (S6), `crater_relief` (S12), `raw_land` (K10: "no K10 on a tile") and
`volcano_trace` (S14, whose rows are kept as `volcanoes`).

**What the pre-analysis wants for a tile and this struct does not hold**, because no stage takes it by value and the row does not name it. Not built:
- **the belt's zones, folds and frame** (`belt_rock`): the driver owns them to its end. `belt_zone_map` gives the zones by running the substrate again;
- **the sea floor's curve** (`FloorCurve`): `settle_sea_floor` returns it and S6b (`relief::frame_as_drawn`) drops it;
- **the crater list**;
- **the open sea** (`late::open_sea`): made in the tail, so a head run cannot give it.

And one to know: **`cover.depth_m` is filled only on worlds with a causal belt** (S4k). Elsewhere it is empty as S14 takes it; S14 sets the depths on its own copy, on the ground as it stands there.

## The test

`stages::tests::the_head_alone_hands_down_what_the_world_was_made_from`: an 800 km region with its belt (seed 6), a planet (seed 6) and a Classic 800 km region (seed 314159), under the app's settings;
each has a young volcano and a caldera under the sea. 3.6 s in the debug build.
- The nineteen values the head hands the tail are equal, bit for bit, in the head run and in the run that makes the world. That run is `generate_terrain`'s: their finished land and discharge are compared too.
- The belt's record, the cover, the weight and the held curve are compared with S4 to S6b run by hand in the test; the land curve with the held one, on which S12 lays the land; the floors with the world's own run.
- **Mutants** (`mutant.txt`): the belt's record, the weight, the cover or the floors taken before the last stage that reads them; the land curve or the held curve as it was a stage earlier; kept unasked: **7 of 7 red**, the control green.

## Gates

Against RR-1's records, on `644394b97` (`gates.txt`), `-j 3`:

- **`names`:** new against the record: the new test's name, and four that came with T1, T9 and T2-b; nothing lost. **`par`,** once: 7,717 passed, 0 failed, 259 ignored.
- **`trace`, `layer`, `lint`, `switch`, `world` (1,960 lines), `bench`** (processor), **`bench-gpu`, `bench-planet`, `coast` (90 digests), `base`, `save`, `lod`, `export`:** equal to the records.
- **`surface`** against `0c5eb1691`: the libraries' public names are the parent's; everything here is private to the engine.

The step left `stage_graph.rs` unchanged (`git diff 0c5eb1691 644394b97` names no such file), and its 14 tests, 15 under `stage-trace`, were green. The check's findings added one test to it (below). In `stage_graph.txt` only the hand-written list of
plain statements moved, four in, one out, one changed; the generated parts are byte-equal. **It caught a fault of mine before the commit:** the first form of the new test
named `causal_tail`, and `the_tail_switch_is_read_once` went red.

**On the merged tree** (`74474537a`, with `claude/codebase-refactor` at `1b477f52b`, X1 included): `names`, `layer`, `trace` (21 tests, the record's 20 and the check's), `lint`, `bench`
and `world` equal the records, 6 of 6; so they did on `55afffc33`, before X1 (`gates.txt`, last two parts). The merge after it (`3248af9ea`) brings no Rust.

## Peak memory, the flag off

One terrain a process, polled from outside, three alternating pairs (`mem.txt`, `tools/ab.py`). `world40k` in GT-time **is** the planet, and it has no belts, so `belt_env` is
never made there; two worlds with belts are added, from `coast_detail`'s arm `c9`.

| World | parent, working set, median [min..max] | step | commit, parent and step |
|---|---|---|---|
| `world40k`, no belts | 277.5 MiB [277.4..277.8] | 277.6 [277.4..277.7] | 288.5, 288.5 |
| the planet with belts | 510.8 MiB [510.7..511.4] | 511.7 [510.8..512.1] | 517.6, 517.7 |
| a 3,200 km region with belts | 653.8 MiB [653.1..654.6] | 653.6 [653.6..654.3] | 664.6, 664.3 |

Equal within the spread; one kept field of a planet would be 8 MiB. What a head run with the flag **on** costs was not measured.

## Time

**Passed, on a quiet machine** (`quiet.txt`, `quiet.jsonl`, `tools/quiet.py`). GT-time (`world40k`, five generations a process), release programs built in the same folder, five rounds of parent, step and a
byte-identical copy of the parent, the order changed every round. `C:/cw/.quiet_wanted` stood from 21:48:31 to 22:05:31; no compiler, Godot or test program was seen before or after any run, and others used 1.1 to 8.3 % of
the processor. The bar, set beforehand: a stop is more than 3 % slower in the median and more than the copy's own difference.

| Median of 25 [min..max] | parent `0c5eb1691` | step `644394b97` | copy of the parent |
|---|---|---|---|
| terrain | 4,627 ms [4,570..4,837] | 4,622 [4,575..5,247], **-0.11 %** | 4,650 [4,568..5,676], +0.49 % |
| terrain and civilisation | 7,788 ms [7,601..8,002] | 7,756 [7,570..8,533], **-0.40 %** | 7,789 [7,619..9,097], +0.02 % |
| processor time, median of 5 | 191.6 s | 191.5 s, -0.05 % | 194.5 s, +1.51 % |

**Before that it was not passed.** With two lanes beside, the terrain's median read +4.05 % (three pairs, `time.txt`; both together +2.87 %, processor time -0.10 %) and +3.95 % (six rounds, `time2.txt`, `tools/ab3.py`; +1.19 %,
+0.59 %), over the 3 % that the brief calls a stop. The copy of the parent read +3.19 % and +4.74 % in the same six rounds: a loaded machine cannot tell 3 % by the clock.

## The planet's 2.3 s since G0-k (asked with the quiet slot)

RR-1 read 8,520 to 8,905 ms where G0-k's record of 2026-12-21 was 6,362. In the same slot, three rounds of today's parent against the program of that record: lane B's commit `6fd2a9f7e`, built anew with today's
compiler; it makes the recorded world (`terrain=4e8658818fc66499`).

| Median of 15, ms | record, 2026-12-21 (median of 5) | the same commit today | today's parent | today's parent less the old program |
|---|---|---|---|---|
| Tectonics | 2,056 | 2,049 | 2,642 | **+593** |
| Volcanism and impacts | 559 | 563 | 618 | +55 |
| Erosion, Hydrology, Climate together | 1,244 | 1,229 | 1,338 | +109 |
| terrain | 3,862 | 3,844 | 4,616 | **+772** |
| civilisation | 2,500 | 2,771 | 3,160 | **+389** |
| both | 6,362 | 6,586 | 7,767 | **+1,181** |

- **About 1.2 s of it is the program**, 0.8 s in the terrain and 0.4 s in the civilisation; processor time says the same (164.3 against 193.5 s). The two make different worlds (55 towns and 83 ways then, 49 and 73 now).
- **About 0.2 s is the same program being slower today than on 2026-12-21**, all of it in the civilisation; the terrain takes what it took. Why was not looked for.
- **The rest of RR-1's figures, 0.8 to 1.1 s, was most likely the other lanes' programs beside it.** That is a subtraction, not a measurement: RR-1's own program was not run again.
- **Erosion and Climate must be read together.** Alone they say +702 and -608 ms, because the causal order (R1.5) moved work from under the one mark to under the other.
- **Where the 0.6 s of Tectonics probably is:** S6b (`relief::frame_as_drawn`, new with the volcanoes' height and the sea's depth) stands under that mark and makes the volcanoes, the craters, the sea level and the land's curve once more on a
  copy; the volcano stage itself takes 618 ms. Not measured apart. It is a lead for R3.
- **Ruling LC item 77** (owner, 2026-12-28) covers the 18 %: the moves go on and R3 wins it back. With that G0-k is closed.

## Not run

A window (GT-frame, GT-func, the save gate's app route), a device, GT-android (no file with a `cfg` on the target was touched), GT-info, GT-deny, GT-has.

## The check, and its three findings

`check.md` (not the builder): **PASS**, with three small findings, closed here:
- **1 and 2, nothing guarded what `generate_terrain` itself does** (that it passes `keep` false; that the tail goes in bare). `stage_graph.rs::generate_terrain_only_picks_the_tail`
  holds its body to two statements: the line that picks the tail, and the call. The check's two mutants (`keep` true; work wrapped round the tail) are red on that test alone, the control
  green, 15 tests (`mutant.txt`, second part; `tools/mutants_guard.py`). The scan is untouched.
- **3, what a tile also needs stood only on this page:** now in the world-scale block of `OUTSTANDING_WORK.md`, with what a head run does today beside making the ground.

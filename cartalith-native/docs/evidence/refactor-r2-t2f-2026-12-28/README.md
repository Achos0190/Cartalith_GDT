# T2-f: the head of the terrain generation by itself (2026-12-28)

R2 step T2-f (`REFACTOR_PLAN.md` §3.5; owner Ruling LF item 6; the request is R-3 in `world-scale-preanalysis-2026-12-27/README.md` §4).
Branch `r2-t2f`, commit `644394b97` on `0c5eb1691` (`f0333335e` after it changes a comment of the test only), worktree `C:/cw/fx08c`. No behaviour changes.

**Open: the time gate is not settled.** Its first run hit the brief's stop on the terrain's median. See "Time".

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

**Why the tail is an argument and there is no `fn head`.** `tests/stage_graph.rs` must stay as it is, and it reads S1 to S18 and the statement `tail(...)` in the function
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

`stage_graph.rs` is unchanged (`git diff 0c5eb1691 644394b97` names no such file) and its 14 tests, 15 under `stage-trace`, are green. In `stage_graph.txt` only the hand-written list of
plain statements moved, four in, one out, one changed; the generated parts are byte-equal. **It caught a fault of mine before the commit:** the first form of the new test
named `causal_tail`, and `the_tail_switch_is_read_once` went red.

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

GT-time (`world40k`, five generations a process), parent against step, release programs built in the same folder. **Three pairs** (`time.txt`), the machine at 10 to 19 % before:

| | parent, median [min..max] | step | |
|---|---|---|---|
| terrain | 5,807 ms [5,498..7,812] | 6,042 [5,525..6,421] | **+4.05 %** |
| terrain and civilisation | 9,380 ms [8,945..11,992] | 9,649 [8,978..10,351] | +2.87 % |
| processor time of the process | 202.7 s | 202.5 s | -0.10 % |

**The terrain's median is over the 3 % that the brief calls a stop.** To learn whether it is real, a second run was laid down before it was started and is given whole (`time2.txt`, `tools/ab3.py`): six
rounds of three programs, the third a byte-identical copy of the parent. The machine was busier (32 to 57 % before, other lanes compiling):

| | step against parent | the copy against the parent it is a copy of |
|---|---|---|
| terrain, median of 30 | **+3.95 %** | +3.19 % |
| terrain and civilisation | +1.19 % | +4.74 % |
| processor time, median of 6 | +0.59 % | +1.12 % |

**What this says, and what it does not.** The clock on this machine, with two lanes beside, cannot tell 3 %: two equal programs differ by as much. Processor time, which `MISTAKES.md` asks for on a busy PC, shows no
cost beyond that spread. But the terrain's median was above 3 % both times, so by the letter the gate is not passed, and I did not go on until a run fitted. **Owed:** the same three pairs on a
quiet machine, or the coordinator's word that processor time decides.

## Not run

A window (GT-frame, GT-func, the save gate's app route), a device, GT-android (no file with a `cfg` on the target was touched), GT-info, GT-deny, GT-has. No independent check.

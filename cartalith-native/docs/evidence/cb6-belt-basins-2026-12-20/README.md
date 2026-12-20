# Ruling LA (ao): high basins inside belts keep their lakes — measured, not built (2026-12-20)

Ruling LA (ao) (owner, "Keep them"): CB-6's `fill_own` (`cartalith_terrain::belt::structure`) drains every basin a belt
owns, "including enclosed high basins that on Earth hold lakes or salt flats"; "without it 42 at 3 200 km keeps 207 lake
cells, not 75". This lane built the change, measured it, and found the ruling's premise does not hold at the symbols.
**Nothing is committed to the engine.** The owner decides how to go on (section 5).

Base `9e8e37ca` (with `ee86f99b`'s levelling; the fix `75d5ef06` landed during the lane and is not in these rows). Harness
`peak_refit_harness.rs` `measure_cb9_belt_effects`, arm `kq/earth/cb9` (`belt_causal`, `belt_sheets`, `belt_rock`, folds
on), 384 cells. The temporary engine hooks are `hooks.patch` (not in the tree); every row is in `rows.txt`.

## 1. What was built and measured

`kept_basins` (in `hooks.patch`): stage 3's enclosed basins (a plain priority flood of `S3` from the sea and the map's
edge, 8-connected patches) kept when at least 100 km², at least 20 m under their spill, and no more than half in the
foreland basin; both fills treat a kept cell as sea (a base level, never raised). A unit test
(`a_large_deep_basin_inside_a_belt_keeps_its_ground`, also in the patch) was written but not run, since the code is not
committed.

| seed, km (384 cells) | before: lakes / cells | kept basins | foreland basins kept too |
|---|---|---|---|
| 42, 3 200 | 7 / 75 | 7 / 75 | 8 / **212** |
| 1, 3 200 | 7 / 27 | 7 / 27 | |
| 300125, 3 200 | 15 / 671 | 16 / 695 | 16 / 695 |
| 31337, 3 200 | 12 / 1 799 | 18 / **1 335** (+33 playa) | 17 / 1 388 |
| 12, 3 200 | 26 / 602 | 26 / 632 | 26 / 631 |
| 4242, 800 | 10 / 46 | 9 / 49 | |
| 4242, 1 600 | 7 / 144 | 7 / 144 | |
| 71077345, 800 | 1 / 3 | 1 / 3 | |
| 71077345, 1 600 | 0 / 0 | 0 / 0 | |

The hooks build with keeping off (`CB6_NOKEEP`) is bit for bit the before row on all nine. Medians moved at most 8 m,
frozen land at most 0.38 point (31337).

## 2. 42's 207 lake cells are the foreland moat, not high basins

42's stage-3 basins that touch a belt zone (`rows.txt`, last block): the largest are **foreland basin** (zone 1): 12 014 km²
344 m deep (130 of 173 cells foreland), 6 875 km² 245 m, 3 125, 2 292, 1 944, 1 736 km², spilling at **268-1 122 m**.
Keeping those as well (`CB6_KEEPFORE`) gives 42 **212** lake cells, the ruling's 207. Keeping the non-foreland ones
(core and forearc basins spilling at 4 760-7 226 m) gives 75: none of them ends as a lake.

So the number the ruling was given is the foreland moat, which Ruling KQ (a) has filled and drained along its length
("Fill and drain it", the Ganges and the Po). On Earth foreland basins are drained by axial rivers; a closed foreland
basin 12 000 km² and 344 m deep is not the Altiplano.

## 3. Why the kept high basins hold no water: later passes drain them

Fate of the kept belt-zone cells (not zone NONE) in the finished world (`KEEPFATE` rows; cells that are lake):

| arm | 42 (101 kept) | 31337 (123) | 300125 (531) | 12 (187) |
|---|---|---|---|---|
| kept | 0 | 5 | 23 | 19 |
| + CB-8 off | 0 | 2 | 38 | 0 |
| + late breach off (`breach_belt_pits`) | 0 | 5 | 54 | 23 |
| + both off | 10 | 2 | 128 | 13 |
| + both off, `noero` | 16 | | 149 | |
| + both off, `noglac` | 10 | | 129 | |
| + both off, `nointeg/nobasin/nocarveriv` | **38** | | **282** | |
| + both off, all five off | 38 | | 276 | |

No single pass holds the high basins dry; the integrated drainage with its river carve (`integrate_drainage`,
`basin_routing`, `carve_rivers`) is the largest, then CB-8, the late breach, stream power and the glacial pass. Every one
routes water through a closed basin and cuts its rim, as on the belts-off worlds. Making these basins hold water means
excepting them in five passes that run on every world, not changing CB-6.

## 4. 31337 loses lakes with the change

Keeping its basins takes 31337 from 1 799 lake cells to 1 335 (464 fewer), though it gains 6 small lakes and 25 playa
cells. Cause not measured. Likely the partition of `fill_own`'s owned patches: a zone-NONE lake that used to be one large
not-owned patch is cut out as a kept cell, and what is left of its patch becomes belt-owned and is filled.

## 5. For the owner

The change the ruling asks for does not reach its aim:
- (a) **the 207 cells are the foreland moat**, which Ruling KQ (a) fills;
- (b) **the high basins drain later in the pipeline anyway**;
- (c) it costs 31337 a quarter of its lakes.

Options:
1. **Leave CB-6 as it is** (recommended). Ruling KQ (a) stands. The lake share under CB-9 is in Earth's range (the
   cb9-belt-effects README: 0.1-6.4 % of land at 384 cells, Earth 1.8 %).
2. **Keep the foreland moat's large basins as lakes.** This reverses KQ (a): 42 gets 212 cells.
3. **Make high basins inside belts hold water end to end.** Keep them in CB-6 and except them in CB-8 (like D13's inland
   hollows), the late breach mask, the integrated routing and the carve, stream power and the glacial pass. This is a
   pipeline change across shared passes. The ruling and the realism case (Titicaca, Tibet, Iran) are for it, but it is a
   larger lane, with an Opus xhigh build and its own CB-R2 reading.

Thresholds used here, if option 3 is taken: 100 km² and 50 m. Both are labelled judgements, set under the smallest
classic tectonic intermontane lake, Prespa: about 259 km², about 54 m deep (recalled, not checked against a source).
The unit test in `hooks.patch` uses 50 m.

## 6. Not done, because nothing is committed to the engine

These bars apply only to an engine change, and there is none:
- CB-R2 per flank and coherence;
- the `coast_detail` digests;
- the mutants;
- `par_test.py`.

No frames: no basin was kept.

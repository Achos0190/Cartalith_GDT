# BR-1's coasts: detail restored (2026-12-13)

Owner rule: *"Make sure image quality isn't any worse."* BR-1 (`849a3cc7`, `cartalith_terrain::planet_window`, switch
`tect.planet_window`) made a World Structure region a window onto a planet's plates. Its 800 km coasts came out as
smooth blobs and lozenge-shaped seas (`../mountain-belt-br1-2026-12-13/sheet_br1_800km_real_before_after.jpg`). This
batch finds why by ablation and gives the window's coast fractal detail, behind the same switch. The planet world and
Classic worlds do not move.

## 1. The ruler

`tools/coast_metrics.py` measures the port's dumped worlds and real DEM windows with the same code. Land is height
above the sea level (port) or above 0 m (real); coast cells are land cells with a sea neighbour inside the map.

- **D**: the coast's box-counting dimension over boxes of 2 to 64 cells (0.78 to 25 km on an 800 km map at 2 048
  cells, 3.1 to 100 km at 3 200 km). A smooth curve reads 1.0.
- **L ratio**: coast length at the fine ruler over the coarse one (1 and 25 km at 800 km; 5 and 100 km at 3 200 km).
- **islands**: land components (8-connected) of 4 cells or more. **inlets4 / inlets16**: sea concavities that a
  closing by a disc of 4 or 16 cells fills (narrower than 3 or 12 km at 800 km).
- **D_shelf**: D of the -1 000 m isobath, the outline of the continental crust.

**Real coasts.** These are eight 800 x 512 km windows at the port's 800 km grid, from Terrain Tiles z8 (credit in
section 8; the tiles are not committed):

| window | centre | D | L ratio | islands | inlets4 | inlets16 |
|---|---|---|---|---|---|---|
| Namibia | -23.0, 15.5 | 1.010 | 1.05 | 1 | 3 | 1 |
| Brittany | 48.2, -3.6 | 1.139 | 1.61 | 47 | 76 | 15 |
| west Scotland | 57.0, -5.6 | 1.142 | 1.64 | 53 | 94 | 31 |
| Aegean | 38.3, 24.5 | 1.174 | 1.83 | 207 | 219 | 71 |
| Zagros, Gulf | 28.9, 52.8 | 1.205 | 1.94 | 68 | 69 | 12 |
| Dalmatia | 43.6, 15.8 | 1.260 | 2.32 | 190 | 237 | 22 |
| Kyushu | 32.8, 130.6 | 1.263 | 2.42 | 314 | 344 | 57 |
| Texas, Gulf | 28.6, -96.0 | 1.272 | 2.44 | 29 | 126 | 16 |

So Earth's coasts read **1.01 to 1.27** on this ruler. The literature agrees. Richardson's measurements, as analysed
by Mandelbrot (1967, *How long is the coast of Britain?*, Science 156:636), give the west coast of Britain about 1.25,
Australia's coast 1.13 and South Africa's, the smoothest in the atlas, 1.02. Norway's fjord coast, at finer rulers,
reads about 1.52 (Feder 1988, *Fractals*). D_shelf reads 0.95 to 1.09 on the real windows; the Zagros window's Gulf is
too shallow to have a -1 000 m isobath.

## 2. Before BR-1, BR-1, and the fix

These are the app's parameters with the Earth-like archetype on the `coast_detail` harness, five seeds, at 2 048
cells wide. "Before" is the switch off (`b1`), byte-identical to the world before BR-1. The fix's land share is
compared with that.

| world | D before / BR-1 / fix | L ratio | islands | inlets4 | inlets16 | D_shelf fix | land fix - before |
|---|---|---|---|---|---|---|---|
| 800 km s12345 | 1.011 / 1.032 / **1.106** | 1.07 / 1.11 / 1.44 | 1 / 6 / 63 | 3 / 9 / 74 | 3 / 6 / 20 | 1.058 | +0.0012 |
| 800 km s31337 | 1.010 / 1.042 / **1.113** | 1.06 / 1.17 / 1.48 | 10 / 16 / 52 | 18 / 18 / 61 | 5 / 7 / 19 | 1.018 | +0.0010 |
| 800 km s4242 | 1.041 / 1.017 / **1.134** | 1.19 / 1.09 / 1.57 | 11 / 5 / 55 | 23 / 21 / 124 | 14 / 9 / 31 | 1.030 | -0.0021 |
| 800 km s810621 | 1.091 / 1.057 / **1.184** | 1.37 / 1.26 / 1.88 | 28 / 4 / 82 | 6 / 24 / 171 | 14 / 9 / 41 | 1.004 | +0.0029 |
| 800 km s71077345 | 0.997 / 1.030 / **1.054** | 0.96 / 1.13 / 1.22 | 10 / 9 / 32 | 2 / 7 / 31 | 1 / 6 / 10 | 0.998 | +0.0010 |
| 3 200 km s12345 | 1.008 / 1.056 / **1.184** | 1.08 / 1.25 / 1.96 | 1 / 11 / 153 | 6 / 24 / 241 | 3 / 15 / 52 | 1.043 | +0.0014 |
| 3 200 km s31337 | 1.010 / 1.082 / **1.200** | 1.06 / 1.38 / 2.12 | 10 / 31 / 98 | 18 / 29 / 207 | 5 / 18 / 39 | 1.070 | +0.0016 |
| 3 200 km s4242 | 1.046 / 1.076 / **1.235** | 1.23 / 1.37 / 2.34 | 17 / 9 / 170 | 30 / 35 / 316 | 15 / 14 / 65 | 1.059 | +0.0020 |
| 3 200 km s810621 | 1.095 / 1.069 / **1.234** | 1.45 / 1.33 / 2.31 | 27 / 7 / 167 | 1 / 21 / 305 | 10 / 14 / 64 | 1.086 | +0.0036 |
| 3 200 km s71077345 | 0.996 / 1.014 / **1.171** | 0.97 / 1.09 / 1.86 | 9 / 5 / 122 | 3 / 16 / 160 | 1 / 3 / 30 | 0.991 | +0.0023 |

**What BR-1 did.** BR-1 did not lower the mean dimension: 1.036 against 1.030 before at 800 km. Both were well under
Earth's range. It did lower it on two seeds (4242: 1.041 to 1.017; 810621: 1.091 to 1.057), and on 810621 it
collapsed the islands from 28 to 4. The look changed too. The coasts and the shelf edge now follow one smooth field,
so they read as blobs and lozenges.

## 3. Why: the ablations

Each ablation is one literal change on the BR-1 commit (`tools/ablate.py`). Every row is the 800 km window (`w1`) on
the five seeds, showing D / islands / inlets16.

| ablation | s12345 | s31337 | s4242 | s810621 | s71077345 | mean D |
|---|---|---|---|---|---|---|
| before BR-1 (`b1`) | 1.011 / 1 / 3 | 1.010 / 10 / 5 | 1.041 / 11 / 14 | 1.091 / 28 / 14 | 0.997 / 10 / 1 | 1.030 |
| BR-1 | 1.032 / 6 / 6 | 1.042 / 16 / 7 | 1.017 / 5 / 9 | 1.057 / 4 / 9 | 1.030 / 9 / 6 | 1.036 |
| `pull_zero`: crust from the continentality field alone | 1.039 / 7 / 7 | 1.061 / 10 / 9 | 1.013 / 9 / 7 | 1.075 / 4 / 10 | 1.058 / 10 / 10 | 1.049 |
| `cf_zero`: crust from the plates alone | 1.044 / 10 / 13 | 1.073 / 16 / 21 | 1.042 / 13 / 14 | 1.031 / 10 / 12 | 1.066 / 17 / 19 | 1.051 |
| `no_shelf`: the coast on the crust's step | 0.995 / 6 / 1 | 1.018 / 9 / 2 | 1.018 / 9 / 3 | 1.025 / 5 / 2 | 1.029 / 2 / 1 | 1.017 |
| `rug_one`: no age damping of the height noise | 1.078 / 17 / 22 | 1.073 / 17 / 19 | 1.070 / 14 / 18 | 1.080 / 16 / 24 | 1.058 / 8 / 9 | 1.072 |
| `no_blur`: the plate-base blur off | 1.045 / 8 / 8 | 1.043 / 17 / 7 | 1.020 / 8 / 11 | 1.060 / 5 / 9 | 1.035 / 8 / 5 | 1.041 |

What the ablations show:

- **Where BR-1 puts the coast.** Before BR-1, a 16-plate map had margins everywhere (21-27 junctions at 800 km), so
  most coasts lay near young crust. BR-1 has one margin, and most of its coast lies far from it.
  `compute_height` damps the height noise there: `rug = exp(-age * (1 + age_inf * 6))`, falling to the noise's floor
  of a quarter. Turning that damping off (`rug_one`) is the largest single gain: D 1.036 to 1.072, and islands 4-17
  to 8-17. It is not the fix, because `rug` shapes every land cell's relief, not just the coast's.
- **What draws the coast.** The crust that the coast follows is smooth below about 100 km, whether it comes from the
  continentality field (`pull_zero`, 1.049) or from the plates (`cf_zero`, 1.051).
  `generate_continentality_field` is three octaves of value noise across the map. The window's plates are larger than
  the map. So the coast is the level set of a smooth ramp: blobs, and lozenges where two lobes meet.
- **Not causes.** The base-field blur (`no_blur`, 1.041) is not a cause. The shelf is not either: without it
  (`no_shelf`) the coast sits on the crust's step and is smoother still (1.017).

No single BR-1 part removed detail that the world before it had. Before BR-1 was itself smooth: 0.997-1.091 against
Earth's 1.01-1.27. So restoring the old mechanism would not reach the brief's bar ("within the real range"). The fix
adds the missing scales to the window's crust instead.

## 4. The fix

`cartalith_terrain::planet_window::window_crust` now returns the crust and a coast relief. Both are used only in a
window, behind `tect.planet_window`.

1. **The outline bends.** The continentality field is read through the margins' own fine warp (`fine_warp_km`,
   320 to 20 km, on its own seed `CRUST_WARP_SEED`). The crust's outline stops drawing lozenges.
2. **The coast is rough at every scale.** `coast_detail_km` is value-noise octaves from 160 km down to two cells. The
   top octave's amplitude is 0.3 (`COAST_DETAIL_K`), and each next octave is `2^-0.5` of the one above
   (`COAST_DETAIL_H`). The relief is scaled into crust units and weighted 1 at the coast's crust level, falling to 0
   at 0.4 from it either way (`COAST_DETAIL_BAND`). `tectonic_substrate` adds it to the base field **after** the
   blur, which would otherwise erase every octave finer than a few cells. Flat interiors and the ocean floor keep
   the relief they had.

**What each part does.** These are the fix's parts on a 1 024-cell grid, the unit test's grid, with seeds ordered
12345, 4242, 31337, 810621, 71077345:

| arm | D |
|---|---|
| before BR-1 | 0.994, 1.038, 1.010, 1.067, 0.990 |
| BR-1 | 1.040, 1.036, 1.072, 1.067, 1.016 |
| warp only (`COAST_DETAIL_K` 0) | 1.056, 1.055, 1.073, 1.050, 1.015 |
| relief only (no warp) | 1.091, 1.189, 1.092, 1.129, 1.006 |
| the fix | 1.100, 1.120, 1.098, 1.189, 1.011 |

The relief carries the dimension. The warp bends the outline at 20-320 km, mostly above the ruler's 25 km top box,
so it adds little to D. It is there for the lozenges. With relief only, the shelf edge and the big seas keep BR-1's
smooth lobes. With the warp they bend: D_shelf on 800 km s12345 is 1.001
without the warp and 1.058 with it.

**Tried and dropped** (frames looked at, scratch only). These were:

- an fBm added to the crust before the cut: deep-water pockets inside the shelf, and land moth-eaten at 3 200 km;
- a gradient-scaled displacement of the finished height about a provisional sea level: a scratchy grain over land
  interiors, and bright rims on the shelf's step;
- the same detail at Hurst 0.6: D 1.04-1.10 on three 800 km seeds, about 0.02 under Hurst 0.5;
- amplitude 0.4: under 0.02 more D and more shoals; on the fBm-before-the-cut design it pushed 3 200 km s810621's land
  share past the 0.005 bar (+0.00503);
- a seaward-only fade, with inland fades of 0.1 or 0.25: 0.1 gave 800 km D 1.05-1.10.

## 5. Bars

| bar | result |
|---|---|
| Coast complexity after >= before BR-1, every seed, 800 and 3 200 km | **pass**: D +0.057 to +0.103 at 800 km, +0.139 to +0.190 at 3 200 km (section 2) |
| Within the real range (1.01-1.27 on the same ruler) | **pass**: 1.054-1.184 at 800 km, 1.171-1.235 at 3 200 km. L ratio 1.22-1.88 at 800 km, inside the real 1.05-2.44 |
| Islands and inlets not collapsed | **pass**: islands 32-82 at 800 km (before 1-28, BR-1 4-16) and 98-170 at 3 200 km. inlets16 10-41 and 30-65. The real windows read 1-314 islands and 1-71 inlets16 |
| B13 land share within 0.005 of before | **pass**: largest change +0.0036 (3 200 km s810621). Fix land 0.3013-0.3039 |
| BR-1's bars | **pass**: on all five 800 km seeds, 2 plates, 1 margin and 0 junctions (`mrb_belts`, `mrb_fix_lines.txt`). The plates and the margin skeleton are BR-1's; see the note below |
| The 40 075 km planet byte-identical | **pass**: the `world40k` digests on the fix equal the pre-fix build's on all five seeds (`fix_lines.txt`, `pre_lines.txt`), and both arms are equal |
| Classic worlds byte-identical | **pass**: `the_planet_window_moves_only_world_structure_regions` is green. The `b1` (switch off) digests on the fix equal the pre-fix build's |
| A mutant reverting the fix fails the complexity bar | **pass**: `revert` (relief and warp both off) is KILLED (section 6) |
| `cargo test --workspace --no-fail-fast` | **pass**: 10 533 passed, 0 failed, 225 ignored |
| Cost | `generate_terrain`, 800 km s12345, release, three interleaved runs: 4 293 ms (4 273..4 299) against BR-1's 4 081 (4 032..5 045), about 5 % more (the warp on every cell, the octaves in the band only) |

**The margins' type mix moves.** A margin is typed by the crust on its two sides (`compute_stress_typed`). The crust
outline now bends, so the collision/arc split along the one margin shifts. On 800 km s12345 the shares go from
collision 0.467 and arc 0.504 to 0.397 and 0.571; on s4242 from 0.499 and 0.481 to 0.570 and 0.411. The longest
collision run on s12345 is now typed arc, and s4242 gains a 938 km collision run. The plates, the skeleton and the
junction count do not change.

## 6. Mutants

`tools/mutants.py`: exact literal, asserted once, the guarding test run, the source restored and re-checked.

| mutant | change | guarding test | result |
|---|---|---|---|
| `revert` | `COAST_DETAIL_K` 0.0 and the warp dropped (BR-1's coast) | `a_window_coast_is_rough_at_every_scale` | KILLED |
| `coast_k0` | `COAST_DETAIL_K` 0.0 | `a_window_coast_is_rough_at_every_scale` | KILLED |
| `relief_dropped` | the engine skips adding the relief | `a_window_coast_is_rough_at_every_scale` | KILLED |
| `coast_k0_unit` | `COAST_DETAIL_K` 0.0 | `the_coast_relief_lives_at_the_coast` | KILLED |
| `band_wide` | `COAST_DETAIL_BAND` 4.0 | `the_coast_relief_lives_at_the_coast` | KILLED |
| `no_warp` | the field read at the cell, not through the warp | `the_crust_outline_bends_with_the_margins` | KILLED |

## 7. Frames and sheets (opened and looked at)

- **`sheet_coast_800km_before_br1_fix.jpg`**: five 800 km seeds, before BR-1 | BR-1 | the fix, one renderer
  (`dem.render`), each panel titled with its D.
- **`sheet_coast_3200km_before_br1_fix.jpg`**: the same at 3 200 km.
- **`sheet_coast_real_vs_fix.jpg`**: five real 800 km coasts (Namibia, Brittany, Aegean, Dalmatia, Kyushu) beside the
  fix's five seeds, with the same renderer and ruler.
- **`sheet_coast_zoom_before_br1_fix.jpg`**: the app's tile path (Quality, Satellite) at fit, x4 and x16, for 800 km
  s12345 and s810621. Before BR-1 is another world and frames its own coast (0.66, 0.78 and 0.72, 0.52 of the map).
  BR-1 and the fix frame the same point, where both have coast (0.45, 0.78 and 0.819, 0.695;
  `mrb_belts.rs`'s new `MRB_FRAME_AT`).

**Looked at.**

- At 800 km the fix's coasts have capes, bays, inlets and offshore islands at every scale. The lozenge seas of BR-1
  bend (s12345's southern sea, s4242's eastern lobe), and the shelf outline follows the warped crust.
- At x4 and x16 the tile path draws the new coast through the same amplification as before. s810621 at x16 shows a
  low archipelago.
- The margin coasts stay straight where the crust steps steeply (s71077345's Andean margin). That is real behaviour:
  Namibia reads 1.010.

**Limits the frames show, for the owner.**

1. **Lacy low plains at 3 200 km.** Where a broad continental lowland lies near the coast's crust level (3 200 km
   s12345 west, s810621 south-west), the band reaches it. It reads as a drowned lowland: sea pockets inland and
   islets one or two cells across. That is busier than Earth's structural coasts (the Aegean's islands are coherent
   blocks). Coherent capes and drowned valleys would need the rock and the rivers (Ruling KE's foreland column, or
   BR-4's water gaps), not more noise.
2. **The shelf-to-deep step.** Deep basins at -3 000 m keep smooth outlines (800 km s71077345's southern oval); only
   the warp bends them. D_shelf is 0.99-1.09, inside the real 0.95-1.09.
3. **A blocky beach at x16 that predates the fix.** A cluster of land cells held at +1 m beside deep water draws as
   a flat with cell-sized steps at x16 (800 km s12345, west of the margin ridge). These are cells the hypsometry
   remap's coast hold keeps above the sea. Before BR-1, BR-1 and the fix all have them: 70-783, 11-785 and 8-796 such
   cells next to water deeper than 500 m on the ten worlds. Not this batch's; noted for the renderer.

## 8. Saves made with v.26.12.13-001

Build v.26.12.13-001 shipped BR-1 without this fix. A world saved with it reopens unchanged, because a save carries
the finished height raster (`rasters/heightmap.f32`, `SAVEFILE_COMPAT.md`) and the map is drawn from that.
`params.json` holds `tect.planet_window: true`, and the fix rides that same switch, as the brief asked. So
**regenerating** such a world in a build with this fix gives the fixed coasts, which is different terrain from the
one saved. No separate switch keeps BR-1's smooth coasts. They were never in a release before 2026-12-13, and the
owner asked that they not be kept.

## 9. Reproduce

From `cartalith-native/`, with `CARGO_TARGET_DIR` under `C:/cw`. Run Python with `-I`.

```
COAST_FIELDS=<fields> COAST_ARMS="b1;w1" cargo test --release -p cartalith-godot --test coast_detail -- --ignored --nocapture
COAST_WORLDS=world40k cargo test --release -p cartalith-godot --test coast_detail -- --ignored --nocapture
python -I docs/evidence/br1-coast-detail-2026-12-13/tools/coast_metrics.py port <fields> <out.json>
bash docs/evidence/br1-coast-detail-2026-12-13/tools/fetch_coasts.sh <terrain-tiles dir>
python -I docs/evidence/br1-coast-detail-2026-12-13/tools/coast_metrics.py real <terrain-tiles dir> <out.json>
MRB_OUT=<frames> MRB_WORLDS=region800 MRB_SEEDS=12345 MRB_FRAME_SEEDS=12345 MRB_ARMS=w1 MRB_FRAME_AT=0.45,0.78 \
  cargo test --release -p cartalith-godot --test mrb_belts measure_multi_ridge_belts -- --ignored --nocapture
python -I docs/evidence/br1-coast-detail-2026-12-13/tools/coast_sheets.py <pre fields> <fix fields> <fix frames> <br1 frames> <tiles> <out>
python -I docs/evidence/br1-coast-detail-2026-12-13/tools/mutants.py
python -I docs/evidence/br1-coast-detail-2026-12-13/tools/ablate.py <849a3cc7 worktree>/cartalith-native <target> <out>   (see its header)
```

Files here:

- `coast_metrics.json`: before, BR-1 and the fix per world, plus the real windows.
- `ablate_metrics.json`: section 3.
- `pre_lines.txt` and `fix_lines.txt`: the harness's per-world lines and digests.
- `mrb_fix_lines.txt`: BR-1's bars on the fix.
- `mutants.log`.
- `tools/`.

The real tiles came from https://registry.opendata.aws/terrain-tiles (accessed 2026-12-13). The credit, from
https://github.com/tilezen/joerd/blob/master/docs/attribution.md:

> SRTM, GMTED2010 and 3DEP terrain data courtesy of the U.S. Geological Survey (public domain). ETOPO1 terrain data
> courtesy of the U.S. National Oceanic and Atmospheric Administration (public domain). Europe terrain data produced
> using Copernicus data and information funded by the European Union - EU-DEM layers.

# BR-2 and LB-2: mountain belts as zones in km, built and not switched on (2026-12-13)

Owner Rulings KC D2 ("2, but generative on tectonics") and KE (the foreland column, read by the belt).
`MOUNTAIN_BELT_REALISM_STUDY.md` §7 (BR-2, bars B1-B13) and §10 (LB-2, bars LB-B1-LB-B7).

**Status: built behind `tect.belt_zones`, off in the app.** The brief asked for the switch on in `params::defaults`.
It is off there, because at 800 km the result changes the map more than the owner's rule allows without a decision
("image quality must not get worse"; section 4). Nothing in the app moves: the switch-off arm is byte-identical to
`f760f045` on all 20 measured worlds (section 3).

## 1. What was built

- `cartalith_terrain::belt` (new). For each pair of plates meeting at a collision or an ocean-continent margin, one
  cross-section per margin point, in km:
  - a collision runs, from the lower plate, foreland basin, fold belt, internal zone, core, then on the upper plate
    the retro slope, with a plateau where convergence across the margin is fast (`PLATEAU_CM`);
  - an ocean-continent margin runs trench, forearc, arc (the core), then plateau and retro-arc foreland;
  - the upper plate is the continent on an ocean-continent margin (crust vote), else the plate pushing less (cause
    C4 of the study, fixed).
- What sets the section (Ruling KC D2): the margin's convergence (core width, plateau), its obliquity (every width
  narrows), its crust (collision or ocean-continent, blended along the margin) and, from LB-1's column, the
  detachment and cover (LB-2: salt halves the taper and mirrors it on the back side; a thick cover reaches 1.8 times
  as far at the same height and runs a wider fold belt; a craton's thin cover gives basement-cored arches).
- The crest comes from the peak law: `peak_m` times the margin's stress amplitude over the map's strongest.
- `keep_coast`: the belt shapes the land and does not move the coast (section 2).
- Section parameters are spread over 80 km (`SECTION_BLUR_KM`, `spread_field`), so the belt does not step where the
  nearest margin point jumps at a concave bend.
- The engine draws collision and ocean-continent margins this way, instead of `build_orogeny_field`'s stamps, only
  on a map with a planet frame (a BR-1 window or the planet) under World Structure with `tect.belt_zones` on.
- Hidden key `tect.belt_zones` (§7p): `false` in `WorldParams::defaults` and in `params::defaults`, `false` for a
  save without the key, not offered. A harness arm `+nh` (no hypsometry remap) was added for diagnosis.

## 2. Two fixes found while measuring

1. **Coasts.** The first build lifted the foreland and forearc out of the sea. A world's land share is fixed, so the
   lowlands drowned and the coast followed a smooth contour of the belt: coast dimension D 0.99-1.01 on three of five
   800 km windows (Earth 1.01-1.27; islands 55 to 9 on 4242). `keep_coast` gives every cell under the sea without the
   belt its belt-free value, so the World Structure solve splits land from sea where it did. Only the core may rise
   out of the sea (a suture is the belt's highest ground, not a strait). After: D 1.06-1.18 at 800 km, 1.11-1.23 at
   3 200 km, 0.98-1.07 on the planet (`coast_metrics.json`).
2. **A cliff at a Voronoi edge.** On 4242 at 800 km, 300 km off the margin, a salt wedge reaching 400 km met a
   craton's arches along a straight line: a 2-3 km step. Spreading the parameters removed it (checked on the frames).

## 3. Measured (five seeds 12345, 31337, 4242, 810621, 71077345; 800 km, 3 200 km, planet)

Tools: the study's `measure.belt_profile` through `tools/br2_measure.py`, BR-1's `coast_metrics.py`, the harness's
land lines. k1 is BR-2 on, w1 is BR-2 off.

| Bar | 800 km | 3 200 km | planet | Verdict |
|---|---|---|---|---|
| B6 width 90-220 km (collision) | 106 pooled (123, 82); w1 34 | 183 pooled (189, 272, 171); w1 62 | 176 pooled (176, 235, 157, 137, 176); w1 157 | pass pooled at every scale; 4 of 5 at the planet |
| B7 slope at most 55 m/km | 163; w1 221 | 66; w1 178 | 34 (29-42, 5 of 5); w1 30 | **fail** at 800 and 3 200 km, pass on the planet |
| LB-B2 salt / shale slope 0.35-0.65 | no shale station | 0.98 | 0.58 (0.49-0.62, 5 of 5); w1 1.13 | pass on the planet only |
| LB-B3 thick / thin width at least 1.3 | 1 thin station | 1.05 | 1.00 | **fail** |
| B13 land share within 0.005 | 4 of 5 (4242 +0.0056) | 5 of 5 | 5 of 5 | **fail** on 4242 at 800 km |
| B13 land p50 within 15 % | 0 of 5: 469-3 138 m against 240-559 | 1 of 5: 422-768 against 311-592 | 5 of 5 (-13.7 % to +4.1 %) | **fail** at 800 and 3 200 km |
| B13 Classic byte-identical | engine test `belt_zones_move_only_maps_with_a_planet_frame` | | | pass |
| switch off byte-identical | 5 of 5 digests equal `f760f045`'s | 5 of 5 | 5 of 5 | pass |
| BR-1 coasts (D, Earth 1.01-1.27) | 1.059-1.178 (w1 1.054-1.184) | 1.106-1.232 (w1 1.171-1.235) | 0.982-1.072 (w1 0.999-1.077) | in Earth's range; 31337 and 4242 at 800 km 0.04-0.05 lower |
| generation time | 4.3-5.4 s (w1 4.1-4.5 s) | 4.1-5.0 s (w1 3.8-4.3 s) | 4.5-4.8 s (w1 4.4-4.9 s) | about +10 % |

Not judged here: B1-B5 (BR-3's fold field), B8 (BR-4), B10-B11 (BR-5), B12, LB-B4 (LB-3), LB-B5 and LB-B7's karst
and carve bars (LB-4, not started). LB-B1 and LB-B6 are LB-1's, unchanged.

Why B7 fails off the planet: the ruler takes relief above the 10th percentile of a +-200 km profile. In an 800 km
window with 30 % land, most profiles reach deep sea, so relief is 5-9 km and the half-relief width is the land's. The
belt as designed measured 40-48 m/km on its own uplift field (4242 and 810621 at 800 km, dumped before the pipeline,
on the build before the parameter spread; the dump was scratch code, not kept). The real
belt windows the bars came from are 74-100 % land (computed here from the study's Terrain Tiles windows).

Why LB-B2 and LB-B3 fail at 3 200 km: the crest sits near `peak_m` (5-8 km). A salt or thick-cover wedge at 1 degree
then puts its half-relief point 130-230 km from the crest, at or past the ruler's 200 km, so the widths saturate.
Only the fore side reads the cover, so even the design gives about 1.26.

On 12345 at 800 km the one margin's cells are 0.40 collision and 0.57 island arc; the tracer tags its polylines as
an arc, so the ruler has no station there, while the belt draws the collision cells (the belt reads each cell's
margin type, not the polyline's).

The rock map (`sheet_rock_map_before_after.jpg`; LB-1's column under every cell, then `rock_top` with BR-2 off and
on): on the planet the rock map hardly moves, because `build_geology` still draws its own collision widths (LB-4
would read the belt's zones); at 800 km it changes where the heights did (the cover and the basement show through
in new places on the high ground), with the metamorphic band still at the geology's width, not the belt's.

Land medians of the study's real 800 x 512 km belt windows, for B13 (computed here): Valley and Ridge 314 m, Alps 538,
Rockies 1 109, Zagros 1 409, Himalaya 1 447, Andes (Bolivia) 3 073.

## 4. What the owner needs to decide

At 800 km a window's land share is pinned at the archetype's (0.30) and the belt of real width (300-500 km) fills
most of it. Land medians go from 240-559 m to 469-3 138 m. On 31337, 4242 and 71077345 the window is almost all
high ground (grey and snow at x4 and x16; `sheet_800km_zoom_before_after.jpg`). That lies inside the real windows'
range (314-3 073 m), but the maps lose their lowlands. At 3 200 km and on the planet the belts read as belts, the
coasts hold and the bars mostly pass (`sheet_3200km_before_after.jpg`, `sheet_planet_real_before_after.jpg`).
The choices, for a ruling:

1. Switch on everywhere and accept the 800 km look; BR-3's folds would then give the high ground its structure.
2. Switch on at 3 200 km and the planet only; at 800 km keep the stamps until BR-3 lands.
3. Let a window's land share follow the planet, so a window on a belt is mostly land, as real belt windows are.
   This is BR-1's ground and moves every region.
4. Keep the switch off and rework the profile (lower crests, about 0.6 of `peak_m` as on Earth's 5 km-smoothed
   belts, so the flanks reach less far).

LB-4 is not started. It reads these zones and should wait for this decision.

## 5. Mutants (`tools/mutants.py`, run alone after the measurements; `mutants.log`)

16 named literal mutants, each against the test that guards it: upper plate by push and by crust vote, the retro
side's salt term, the cover's reach, the salt taper, the arches, the plateau's convergence, the wedge's slope, the
arc's distance, the engine's switch, the absent key, the app default, the coast rule (three), the parameter spread.
All 16 red. `arches_flat` survived the first run: the test's window caught the thick-skinned flank, not the arches;
the window was moved past the flank's toe and the mutant re-run alone turned it red.

## 6. Reproduce

From `cartalith-native/`, `CARGO_TARGET_DIR` under `C:/cw`, Python with `-I`:

```
MRB_FIELDS=<f> MRB_OUT=<frames> MRB_ARMS="w1;k1" MRB_WORLDS=region800 MRB_FRAME_SEEDS=12345,4242 \
  cargo test --release -p cartalith-godot --test mrb_belts measure_multi_ridge_belts -- --ignored --nocapture
MRB_FIELDS=<f2> MRB_OUT=<frames2> MRB_ARMS="w1;k1" MRB_WORLDS=world40k,region3200 MRB_FRAME_SEEDS=12345,4242 (same)
python -I docs/evidence/mountain-belt-br2-2026-12-13/tools/br2_measure.py <f> <out.json>
COAST_FIELDS=<c> COAST_ARMS="w1;k1" cargo test --release -p cartalith-godot --test coast_detail -- --ignored --nocapture
COAST_FIELDS=<c> COAST_WORLDS=world40k COAST_ARMS="w1;k1" (same)
python -I docs/evidence/br1-coast-detail-2026-12-13/tools/coast_metrics.py port <c> <out.json>
python -I docs/evidence/mountain-belt-study-2026-12-13/tools/fetch.py <dl> 8 <box>   (each real window), then 3, the world
python -I docs/evidence/mountain-belt-study-2026-12-13/tools/make_windows.py <real>   (MBS_DL=<dl>)
python -I docs/evidence/mountain-belt-br2-2026-12-13/tools/br2_sheets.py <real> <frames> <frames2> <out>
python -I docs/evidence/mountain-belt-br2-2026-12-13/tools/br2_rock_sheet.py <f or f2, holding .rock.u8 and .col.u8> <out.jpg>
python -I docs/evidence/mountain-belt-br2-2026-12-13/tools/mutants.py
```

Files: `harness_lines.txt` (land, medians, times, digests), `belt_metrics_800km.json`,
`belt_metrics_3200km_planet.json`, `coast_metrics.json`, the five sheets (800 km, 800 km zoom, planet, 3 200 km, rock
map), `mutants.log`. Real relief: Terrain Tiles
(Mapzen / AWS Open Data; tiles not committed).

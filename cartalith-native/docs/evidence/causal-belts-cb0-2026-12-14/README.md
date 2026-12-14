# CB-0 and CB-1 of the causal belt pipeline (2026-12-14)

Owner Rulings KK and KM; `MOUNTAIN_BELT_REALISM_STUDY.md` section 11 (CB-0 and CB-1 in section 11.7, the bars in
section 11.5). Arms below: **f1** = BR-3's belts through Ruling KF's gate (the app today), **c0** = f1 with the new
hidden switch `tect.belt_causal` (CB-0). **k1** = BR-2's belts without folds, run only for the identity bar.

The switch is **off everywhere** until CB-9 (Ruling KM O4): in `params::defaults`, in `WorldParams::defaults` and for
a save without the key. No world the app makes moves.

## 1. What was built

**CB-0, the relief stage reads the zones** (`cartalith_terrain::orogen::apply_orogen_relief`, `gully_zone`,
`ZONE_RAMP_KM`, `OrogenInputs::zone`; the engine's `generate_terrain_inner` and `late_breach_cells`). With the switch on
and BR-2's zones drawn (`Substrate::belt_rock`, so only where Ruling KF's gate is open):

- the gully term is weighed by zone: 0 in the fold belt, the internal zone, the retro wedge, the foreland basin and the
  basement arches; 1 in the core, the plateau, the forearc, the trench and off the belt;
- the 400 m lift is dropped wherever any zone is drawn;
- both weights are box-blurred over `ZONE_RAMP_KM` (10 km, half the first gully octave; a labelled judgement), so a
  zone edge is not a cliff;
- the late breach (`breach_belt_pits`) takes every drawn zone cell into its mask beside the belt weight's own cells.

Without zones (Classic worlds, a shut gate, the switch off) every line is the old one: the weights default to 1 and the
mask is the old mask.

**CB-1, the bed stack** (`cartalith_terrain::foreland::beds_at`, `BedStack`, `Bed`, `DETACHMENT_SHARE`,
`WEAK_RATIO_MAX`, `BASEMENT_ROCK`). Section 11.1's stage 2, on the patch's own `column_at`, which does not move:

- thin cover (2 km to under 8): shale, the competent member, shale;
- thick cover (8-12 km): shale, member, shale, a second member, shale;
- a craton's cover: no stack, the basement only (BR-2's arches);
- the member is the column's own (limestone where `carbonate`, else sandstone) and the one BR-3 folds; a thick
  cover's second member is a new draw in `COMPETENT_KM`;
- the detachment layer is 0.1 of the cover (0.2-1.2 km); the weak beds share what is left, none more than twice
  another; the beds and the detachment sum to the cover; the basement is gneiss (LB-4's core rock);
- a bed's erodibility is its rock's `kappa` (`geology::ROCK_PROPS`), read, never stored.

It is data only: nothing reads it but its two tests. Section 11.7's row says "printed by the harness"; the brief for
this lane said nothing reads it yet but its tests, and the harness prints nothing of it.

## 2. The switch-off arm is bit-identical

Both harnesses were built at origin/main (`900c1108`) and at this tree and run on the same worlds.

| Harness | Worlds | Result |
|---|---|---|
| `coast_detail` digests, arms k1 and f1 | 800 km, 3 200 km and the planet, seeds 12345, 4242, 71077345 | 18 of 18 equal (`identity/base_coast.txt`, `harness/new_coast.txt`) |
| `mrb_belts` f1 height dumps, sha256 | 3 200 km seeds 12345, 31337, 4242, 810621, 71077345; 800 km 123456 | 6 of 6 equal (`identity/*_height_sha.txt`) |
| `mrb_belts` f1 lines | the same | equal but for the timing lines (trace and stamp ms) |

The engine's `belt_causal_moves_only_belts_drawn_in_zones` adds: the parity default is off; a Classic world and a
window with the relief off are identical with the switch on. And `coast_detail`'s c0 arm at 800 km on 12345, 4242
and 71077345 (all three gates shut) equals f1's digest: with no zones the switch is inert.

## 3. CB-0's bars (f1 -> c0)

Section 11.7: CB-0 answers whether BR-3's folds read as ridges once the gullies stop burying them (B2-B5 before and
after) and how many of the closed basins the dissection and the wider breach mask drain without the gullies. Read on
the `mrb_belts` dumps at 3 200 km on five seeds (12345, 31337, 4242, 71077345, 810621 in that order below), 800 km
seed 123456 (the one gate-open 800 km window) and the planet seed 12345. Worlds passing, of those measured.

| Bar (band) | 3 200 km f1 -> c0 | 800 km 123456 f1 -> c0 | Script |
|---|---|---|---|
| B1 coherence in the fold belt (0.10-0.45, 4 of 5) | 0.33 0.35 0.39 0.56 0.44 (4/5) -> 0.47 0.41 0.54 0.71 0.60 (**1/5, fails**) | 0.17 -> 0.27 | `br3_measure.py` |
| B2 crests per 50 km (3-6) | 3 3 3 3 3 (5/5) -> 3 4 3 3 4 (5/5) | 4 -> 3 | the same |
| B3 ridge p90 (35-70 km) | 58 38 94 95 74 (2/5) -> 60 42 105 89 62 (3/5) | 50 -> 54 | the same |
| B4 ridge ends per 100 km (6-12) | 8.8 11.1 5.6 5.5 7.5 (3/5) -> 8.7 11.0 5.3 5.7 7.7 (3/5) | 10.5 -> 9.9 | the same |
| B5 crest spacing (5-12 km) | 9.4 9.4 10.9 12.5 9.4 (4/5) -> 9.4 7.8 9.4 10.9 9.4 (5/5) | 7.8 -> 8.6 | the same |
| LB-B4 spacing over the member (20-35, segments) | 27/52 -> **39/50** | 2/2 -> 2/2 | the same |
| B6 width, B7 slope (pooled collision) | 180 km, 64 m/km -> 175 km, 63 m/km | 288 km, 73 -> 288 km, 70 | `br2_measure.py` |
| Closed basins over 25 km^2 touching a belt zone (CB-R4's count; 0 is its CB-9 bar) | 24 61 41 54 13 (193) -> 2 7 9 1 5 (**24**) | 3 -> 2 | `br4_measure.py` |
| Lakes, share of land | 0.057 0.003 0.064 0.003 0.075 -> 0.055 0.002 0.056 0.001 0.076 | 0.0082 -> 0.0078 | the same |
| Rivers across the front, per 100 km | 2.00 1.85 1.06 1.05 0.77 -> 1.95 1.79 0.88 1.15 0.92 | 0 -> 0 | the same |
| B13a land share (within 0.005) | -0.0002 +0.0002 +0.0024 -0.0002 -0.0010 (5/5) | -0.0003 | `cb0_move.py` |
| Coast dimension D (f1's, BR-1's range) | within 0.006 of f1 on 5/5 | +0.001 | BR-1's `coast_metrics.py` |
| CB-T time (at most 1.5 times f1) | 0.97, 1.00 (12345, 4242) | 1.00 | `coast_detail` lines, section 6 |

The planet (seed 12345): B6 and B7 176 km, 40 m/km both arms; no folds on its grid, so B2-B5 and LB-B4 are empty;
the harness reads RMS 80 m over 0.41 of its cells; land share 0.3006 both arms (`coast_detail`, three seeds: within
0.0002).

**What CB-0 moves** (`cb0_move.py`; height c0 - f1 on f1's land): on the drawn zones' land a mean of -217, -225, -242,
-257, -253 m at 3 200 km and -301 m at 800 km (the lift dropped, the gully term's peaks gone), RMS 409-533 m; land p99
falls 335-389 m at 3 200 km (12345: 7 466 -> 7 089 m) and 311 m at 800 km. On land no belt reaches, RMS 8-20 m and a mean of 0 to +6 m (the per-map
levelling re-reads the lower belt). CB-2's envelope sets the belt's height in metres; until then c0's belts are lower
and carry less snow.

**Answers to section 11.7's two questions.**

1. The folds do read as ridges without the gullies: B5 5/5, B3 3/5 and LB-B4 39 of 50 segments, the best of any arm;
   B2 and B4 unchanged. But the fold belt becomes too regular: B1 coherence rises above the real belts' 0.45 on 4 of
   5 seeds. The gullies were supplying the incoherence the real belts have; the folds alone are too orderly (CB-6's
   whalebacks and CB-8's dissection are where that returns).
2. Without the gullies, and with the zones in the breach mask, 169 of the 193 closed basins over 25 km^2 drain at
   3 200 km and 24 remain. On 12345, the world BR-4's ablation read (`C:/cw/br4/RESUME.md`: 24 with the relief on,
   308 with it off), 2 remain. CB-R4's bar of at most 30 is for the stage-5
   surface, before dissection, and is not read here. One remaining basin is new and large: on 4242 a 16 692 km^2
   flat 3 m deep (spill 8 m) over the basement arches and the internal zone, where the lift and the gullies both
   went and nothing replaced them (`br4_basins.py region3200_s4242_c0`). It holds no lake.

## 4. The frames (x1, x4, x16), opened

`sheets/`: before | after, rows x1, x4, x16, for 3 200 km 12345, 4242 and 71077345, 800 km 123456 and the planet
12345, and the five 3 200 km seeds at x1. Opened beside the real Zagros and Valley and Ridge at the same widths
(the first two columns of `../mountain-belt-br3-2026-12-14/sheet_*.jpg`).

- **3 200 km.** At x4 and x16 the fold trains run as continuous ridges where the gully comb crossed them (12345's west
  flank, 71077345's whole fold belt), closer to the real Zagros at 800 km; 4242's retro flank trades the comb for
  dendritic valleys. At x1 the belts are lower and carry less snow; the west half of 31337's snowfield (its retro-arc
  foreland and fold zones) loses its dissection texture and reads smooth (`sheets/s31337_x1_snowfield_crop.jpg`,
  before left), and 4242's arches north of the crest read flatter (the 3 m flat of section 3). Coasts, rivers and the
  land away from the belts do not change.
- **800 km 123456.** At x4 the retro side's fold trains read as Zagros-like whalebacks cut by transverse rivers; the
  fold belt and internal zone west of the crest lose their texture and read smooth, with faint folds. x16 on the core
  is unchanged. x1: lower, less snow.
- **The planet.** x1 barely moves (0.2 % of pixels differ by more than 30 in their RGB sum) and x16 reads the same
  (6.7 %, along the snow line). **At x4 the ridge is worse**: it loses
  its ribs and reads as a smooth tube, and the junction knot at its west end reads flat-topped
  (`sheets/planet_x4_ridge_crop.jpg`).

**Fine relief lost** (`cb0_detail.py`: RMS of the height less its 20 km box mean, on land, f1 -> c0). In the zones
CB-0 takes the gullies from: 389 -> 324, 394 -> 353, 509 -> 413, 379 -> 337, 328 -> 260 m at 3 200 km (10-21 %
less), 520 -> 441 m at 800 km (15 %), 171 -> 121 m on the planet (29 %). In the zones that keep them (core, plateau,
forearc): 2-5 % less. The fold field is in both arms, so what is lost is the gullies' share.

**The image bar fails** on the planet at x4, in part on the 800 km fold-belt flank at x4 and on 31337's snowfield at
x1. The cause is the design
of CB-0 itself: where BR-3's folds are absent or faint (none on the planet's grid, below 4 cells per wavelength;
faded ones at 800 km and on 31337's wide snowfield), the gully term goes and nothing takes its place. Not bent here. Two ways out, for the owner: weigh the gully term off
only where BR-3's fold field is resolved (a few lines in `apply_orogen_relief`, but then CB-0 no longer measures
section 11.7's question as written), or leave it to CB-8's "gully decision on sheets". The app is not affected: the
switch is off.

## 5. Named mutants

`tools/mutants.py`, all run alone after the measurements (`mutants.log`): exact-literal replacement asserted once,
the guarding test run, the file's bytes restored in `finally`, a build error never counted as a kill.

| Mutant | Guard | Result |
|---|---|---|
| `gully_fold_kept` (FOLD_BELT dropped from `gully_zone`) | `orogen::zones_hold_the_gullies_and_the_lift_off_the_fold_belt` | KILLED |
| `lift_unweighted` (`lift * wl` as `lift`) | the same | KILLED |
| `ramp_zero` (`ZONE_RAMP_KM` 0.0) | the same | KILLED |
| `causal_unfiltered` (the switch's filter at the relief call dropped) | engine `belt_causal_moves_only_belts_drawn_in_zones` | KILLED |
| `zone_not_passed` (`zone: None` at the relief call) | the same | KILLED |
| `breach_zone_dropped` (`!= NONE` as `== 255` in `late_breach_cells`) | the same | KILLED |
| `app_default_on` (`params::defaults` sets it true) | `params_mapping::exactly_the_ruled_divergences_ship_at_the_app_boundary` | KILLED |
| `absent_key_on` (the absent-key row true) | `params_mapping::a_state_this_port_does_not_recognise_is_survivable` | KILLED |
| `offered` (dropped from `NOT_OFFERED`) | `params_it::internal_switches_keep_their_rows_and_are_offered_nowhere` | KILLED |
| `detachment_half` (`DETACHMENT_SHARE` 0.5) | `foreland::the_bed_stack_has_the_designs_shape` | KILLED |
| `weak_ratio_4` (`WEAK_RATIO_MAX` 4.0) | the same | KILLED |
| `member_copied` (`draw(11)` as the column's own `draw(4)`) | the same | KILLED |
| `weak_sandstone` (weak beds as sandstone) | the same | KILLED |
| `cell_from_point` (the patch cell from the point, not the segment) | `foreland::the_bed_stack_is_one_per_patch_and_a_function_of_planet_km` | KILLED |

14 of 14 red. The tree's diff after the run equalled the diff before it.

## 6. Time (CB-T)

`coast_detail` with the arms interleaved `f1;c0` five times, run alone after every other measurement
(`harness/time_*.txt`). Generation in ms, median (min..max) of five:

| World | f1 | c0 | c0 / f1 |
|---|---|---|---|
| 3 200 km 12345 | 4 882 (4 627..5 690) | 4 743 (4 687..4 819) | 0.97 |
| 3 200 km 4242 | 4 789 (4 713..6 263) | 4 778 (4 737..5 393) | 1.00 |
| 800 km 123456 | 4 927 (4 795..5 336) | 4 906 (4 859..5 634) | 1.00 |
| planet 123456 | 5 499 (4 648..5 621) | 5 631 (4 628..5 730) | 1.02 |

The bar (at most 1.5) passes. The two 10 km box blurs of the zone masks cost nothing measurable.

## 7. Citations

Section 11 names four sources as recalled: O'Brien 1957, Oberlander 1965, Suppe et al. 1992, Whipple and Tucker 1999.
**No constant here is pinned on any of them, and none was opened.** `ZONE_RAMP_KM`, `DETACHMENT_SHARE` and
`WEAK_RATIO_MAX` are labelled judgements in their doc comments; `DETACHMENT_SHARE`'s comment names O'Brien's division
of the Zagros column only as the source of the detachment's place in the stack, marked recalled. The stack's order is
Ruling KK's own words ("weak, competent, weak, detachment, basement"); the rocks' `kappa` is the existing table.

## 8. Reproduce

The harness arms are `c0` in `cartalith-godot/tests/mrb_belts.rs` and `coast_detail.rs` (`mrb_belts` also dumps
`.water.u8` now, the water classification `br4_measure.py` reads lakes from). With a scratch `APPDATA`,
`LOCALAPPDATA` and `CARTALITH_CONFIG_PATH`:

```
MRB_WORLDS=region3200 MRB_SEEDS=12345,31337,4242,810621,71077345 MRB_ARMS="f1;c0" MRB_FIELDS=<fields> \
  MRB_OUT=<frames> MRB_FRAME_SEEDS=12345,4242,71077345 cargo test --release -p cartalith-godot --test mrb_belts \
  measure_multi_ridge_belts -- --ignored --nocapture
COAST_WORLDS=region800,region3200,world40k COAST_SEEDS=12345,4242,71077345 COAST_ARMS="k1;f1;c0" \
  cargo test --release -p cartalith-godot --test coast_detail measure_coast_detail -- --ignored --nocapture
python -I tools/br4_measure.py <fields> <out.json> region
python -I ../mountain-belt-br3-2026-12-14/tools/br3_measure.py <fields> <out.json>
python -I ../mountain-belt-br2-2026-12-13/tools/br2_measure.py <fields> <out.json>
python -I ../br1-coast-detail-2026-12-13/tools/coast_metrics.py port <fields> <out.json>
python -I tools/cb0_move.py <fields>
python -I tools/cb0_detail.py <fields>
python -I tools/cb0_sheets.py <frames> sheets
```

Section 11.5 names `mountain-belt-causal-2026-12-14/tools/` for the pipeline's scripts; this lane's brief named this
folder, so CB-0's are here. `br4_measure.py` and `br4_basins.py` are copied from the parked branch `br4-drainage`
unchanged but for a provenance header.

Files: `harness/` the harness lines of both arms; `identity/` the origin/main digests and hashes; `bars/` each
script's output; `sheets/`; `mutants.log`.

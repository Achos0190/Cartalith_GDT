# CB-9: the causal mountain belts on in the app (2026-12-21)

Plan: `cartalith-native/docs/evidence/cb9-prep-2026-12-20/PLAN.md`. Rulings: KM O4 (one flip), LA (am) (the eye review
passed), LA (ap) (the toggle hidden; the three switches move together), LA (aq) (CB-6's `fill_own` unchanged; high belt
basins wet end to end after the refactor). Built on `238ec842`.

## What changed

- `params::defaults`: `tect.belt_causal`, `tect.belt_sheets`, `tect.belt_rock` **on**. `WorldParams::defaults` (the JS
  parity boundary) keeps all three off, and so does a save without the keys (`LOADS_WHEN_ABSENT`, unchanged).
- Ruling LA (ap): `tect.belt_causal` is in `NOT_OFFERED` and `param_catalogue::EXCLUDED` (offered 148 to 147); its label
  lost "(early version)". The three move together: `tect.belt_causal`'s `set_fn` writes all three
  (`params::BELT_PIPELINE`), `rules_behind` offers them as one group (the "Update to the new rules" card), and
  `apply_saved_state` still loads each key as saved (the coupled row first, absent keys put back after the loop).
  `restore_new_world_rules` now reports every rule whose value changed, so a key written through the coupling is reported.
- The WORLD workspace drew a row for every parameter, hidden ones included (all of `NOT_OFFERED`, against Ruling IB);
  `world_workspace.gd`'s `_build_param_row` now skips a key the table marks not offered. Found by `_cb9_probe.gd` C2,
  which failed before the fix (`probe/`).
- Harness arms pinned first, in their own commit: `coast_detail.rs` (every arm sets all three; new arm `c9`),
  `mrb_belts.rs` (sheets and rock held off before `+sh`/`+rk`), `peak_refit_harness.rs` `ki_arm` (`causal` pinned to
  causal-only, new `legacy` = all three off), `hypsometry_kq.rs` (its belts-off literals keep their world).
- Not pinned, by choice: the other ignored measurements built on `params::defaults()` (`ki_frames.rs`,
  `mountain_relief.rs`, `nwprev_cost.rs`, the Earth-like render harnesses) measure "the app's world", which is now belts-on.

## Identity (`harness/`)

- `coast_digests_before.txt`: the 18 switch-off digests (`k1;f1`, region800, region3200, world40k x 12345, 4242,
  71077345) on `238ec842`, identical to `causal-belts-cb6-rust-2026-12-20/harness/coast_digests_switch_off.txt`.
- `coast_digests_pinned.txt` (after the pin commit) and `coast_digests_after.txt` (after the flip): identical line for line.
- `coast_digests_cb9.txt`: the belts-on identity (`c9`, 9 lines), identical to `coast_digests_cb9_preflip_arm.txt` (the
  same arm before the flip): the flip changed defaults only. Kept here, never in a test.
- The save rule is pinned in `params_mapping.rs` by a pre-flip digest literal (a 256 x 164, 800 km Earth-like world
  loaded from a save without the keys, and a Classic world).

## Performance (CB-T, bar: at most 1.5 times the switch-off arm): **not met**

Quiet machine (CPU load 4 % before the run, nothing else building), release, `coast_detail` alone, 2 048 cells, `f1`
(the app before CB-9) against `c9` (the app now), five interleaved repeats in one process; median (min..max)
(`harness/cbt_timing_f1_vs_c9.txt`):

| world | belts off (`f1`) | belts on (`c9`) | ratio |
|---|---|---|---|
| 3 200 km, 12345 | 4.46 s (4.40..4.50) | 7.17 s (7.14..7.20) | **1.61** |
| 800 km, 71077345 | 3.88 s (3.88..4.03) | 12.49 s (12.43..12.65) | **3.22** |
| planet, 12345 | 4.60 s (4.58..4.63) | 7.04 s (7.03..7.06) | **1.53** |

All three are over 1.5; the 800 km window is over 3. Nothing was tuned to pass. The plan (section 4) says this is a
report to the owner (Ruling KS gate), not a silent ship; CB-8's README names the speed-ups (routing every few steps, a
cheaper flood), which change the erosion. Not measured: a phone generation time with belts on.

New World preview (`harness/nwprev_belts_on.txt`, release, alone): Earth-like 800 km `land_mask` 213 ms (196..219); the
dialog runs it behind its 0.12 s debounce on a poll timer. Land/sea agreement with the finished world, belts on:
Earth-like 98.9 % (97.9..99.1), every archetype passes the 96 % bar. No pre-flip number exists to compare the latency with.

## Checks the plan left open

- **Volcanoes after dissection:** `generate_terrain_inner` calls `orogen_relief_stage` (CB-8's dissection) before the
  volcanism block that stamps the edifices, and `late_kinds` runs after the late breach: volcanoes stand on the dissected
  field in the belts-on branch.
- **Tile path:** `elevation.rs` reads no belt switch; new test `a_world_with_the_causal_belts_conforms_at_every_seam`
  (a 192 x 128, 3 200 km Earth-like window with all three on) conforms bit for bit at every mixed-level seam.
- **Export estimate:** see the export section below.

## Probe (`probe/`, windowed, real shell, scratch APPDATA, desktop 1600x900, tablet 2560x1600 touch, phone 1080x2340 touch)

`_cb9_probe.gd`: 23 checks, 0 failures on each form. Boot holds the three on and not offered; no control in the shell
names a belt row and the command index finds none; New World, Earth-like, Create: a World Structure world with all three
on; the pre-substrate archive loads all three off and the old-world offer lists all three. Before the World workspace fix
C2 failed on desktop (the three rows were drawn): that is the probe's red.

## Frames for the owner (`frames/`, screen size)

`lakes_<seed>_<km>_off_on.png`: the harness's lake maps (`measure_cb9_belt_effects`, 1 024 cells; lakes cyan, frozen
land white, ocean blue), belts off (`kq/earth/legacy`) left, belts on (`kq/earth`) right. `region<km>_s<seed>_on.jpg`:
the app's own render, belts on, 2 048 px JPEG q90 (`export_image`, default look; every switch read back on). All opened.

Numbers (`harness/cbx_rows_1024.txt`; lake share of land is lake cells over land cells, grid 1 024 x about 655):

| world | arm | land median | frozen land | lake cells | lakes | lake share of land |
|---|---|---|---|---|---|---|
| 12345, 3 200 km | off | 440 m | 13.2 % | 10 099 | 104 | 4.9 % |
| | on | 494 m | 4.7 % | 7 993 | 195 | 3.9 % |
| 71077345, 800 km | off | 540 m | 10.5 % | 6 910 | 28 | 3.4 % |
| | on | 824 m | 9.2 % | 9 479 | 10 | 4.7 % |
| 4242, 800 km | off | 402 m | 4.1 % | 6 209 | 87 | 3.1 % |
| | on | 392 m | 3.6 % | 5 389 | 48 | 2.7 % |
| 4242, 1 600 km | off | 585 m | 3.1 % | 3 154 | 92 | 1.6 % |
| | on | 617 m | 3.5 % | 3 001 | 91 | 1.5 % |
| 42, 3 200 km | off | 542 m | 27.2 % | 1 686 | 60 | 0.8 % |
| | on | 569 m | 18.1 % | 7 881 | 63 | 3.9 % |
| 31337, 3 200 km | off | 726 m | 34.2 % | 484 | 21 | 0.2 % |
| | on | 777 m | 24.4 % | 882 | 46 | 0.4 % |

What the frames show (my read, for the owner to judge): 12345's range is narrower and holds a long lake on its crest;
71077345's coastal ridge is gone and the two plain lakes became one larger lake at the range's foot; 4242 at 800 km keeps
a crater lake on the summit and gains a branched lake by the south-east volcano; 4242 at 1 600 km has one snow crest
where the stamped belt drew two ridges and a sea channel; 42 gains a large branching lake along the foot of its range
(the foreland, where Ruling KQ (a) expects drainage); 31337's ranges are smaller and its northern lowland reads as a
snowfield.

### Four plain questions (plan section 5)

1. **12345, 3 200 km:** do the pits and the long crest lake read as basins in a range (Altiplano, Tarim) or as holes?
2. **71077345 and 4242, 800 km:** are the lakes inside and beside the range right (71077345's single foot lake, 4242's
   summit crater lake and south-east branched lake)?
3. **42, 3 200 km:** the new lake along the range foot is wet, not a salt flat; is that right for that climate, or should
   it drain (Ruling KQ (a)) or dry?
4. Does the lake density now read as Earth's? HydroLAKES puts lakes at about 1.8 % of land (cb9-belt-effects README);
   belts on reads 0.4-4.7 % across these six windows (off: 0.2-4.9 %).

The owner's accept of these frames is CB-9's acceptance (plan step 9); no lake work before it.

## Export estimate

`harness/export_estimate_earth1200.txt` (a scratch copy of `_exportestimate_probe.gd`'s loop on Earth-like 1 200 km
worlds, seeds 4242 and 12345, belts on and off, debug DLL; files deleted after measuring). The estimate
(`export_raster::estimate_file_bytes`, closed-form in the image size) is unchanged by the belts by construction; what moves
is the written file:

| seed | format, width | belts off: err | belts on: err |
|---|---|---|---|
| 4242 | PNG 2 048 / JPEG 2 048 | +11.1 % / -0.6 % | +14.0 % / +5.5 % |
| 4242 | PNG 8 192 / JPEG 8 192 | +33.1 % / +29.9 % | +29.5 % / +28.2 % |
| 12345 | PNG 2 048 / JPEG 2 048 | +11.8 % / +1.7 % | +16.7 % / +7.1 % |
| 12345 | PNG 8 192 / JPEG 8 192 | +49.3 % / +52.7 % | +45.7 % / +47.3 % |

The belts move the error by -4 to +6 points; they do not cause a miss. But **both arms** leave the model's fitted band
(-17.8 .. +10.7 %, `export-estimate-2026-12-20/`, fitted on Classic 1 200 km worlds) at 8 192 px on Earth-like worlds,
over-estimating by 28-53 %: an Earth-like world's export compresses better than the fit's Classic worlds. That is a
fit-coverage gap that predates CB-9 ("fit a constant: say which switches were on"); not refitted here (the refit tool
is Python, and the miss is not CB-9's). For the owner to schedule.

## Fable's realism review (2026-12-21, overnight, in the owner's place; FABLE-ALLOWED advisor, read-only)

**Verdict: accept CB-9 visually, with follow-ups after the refactor; nothing blocks.** The owner's own look stays welcome; this records what realism decided while they slept.

- **42, large lake along the range foot:** should drain (Ruling KQ (a): humid forelands are overfilled and drained by an axial river, Ganges, Po); about 2-3× Lake Maracaibo by frame estimate. Not broken (reads as a drowned foredeep). After the refactor, with the (aq) lane. *Decided by realism.*
- **31337, northern lowland as a snowfield:** plausible at about 50-55° N in a continental interior (Labrador, Mongolian plateau); the hard white edge is the harness colouring, the app render reads as tundra/taiga. Its height change was not measured. *Decided by realism, medium confidence.*
- **71077345, two lakes merged at the range foot:** fine (Issyk-Kul, Van, Qinghai). Follow-up: its area differs about tenfold between the 1 024-cell lake map and the 2 048-cell render. *Decided by realism.*
- **Deep belt pits (LA (aj)):** acceptable in map view (12345's reads as a 60 km crest-parallel lake). Follow-up: a floor near −2 275 m under rims near 4.8 km would be a lake kilometres deep (Baikal 1.6 km): cap pit depth or lake fill; check in 3D. *Decided by realism for the map view.*
- **Overall:** reads as real collisional ranges (42 Zagros/Himalaya in character, 12345 Andes-like, 4242 at 1 600 km one clean crest). Weak points: featureless white snow interiors, blocky flat-topped massifs on 31337 (BR-6 / close-up detail). *Decided by realism.*
- **4242 at 800 km's summit crater lake and branched lake:** fine. **Lake density 0.4-4.7 % of land:** in Earth's range (1.8 % mean). *Decided by realism.*
- **Parked for the owner:** (6) a straight-edged grey bar (about 3 × 21 km) on the east side of 4242's 800 km volcano snow disc: an artefact (the same spot was flagged in the 2026-12-20 8K review), traced and fixed 2026-12-21 (a crater stamp's square clamp, `volcano-bar-4242-2026-12-21/README.md`); whether the round snow disc is acceptable is taste. (7) The CB-T speed bar missed (1.53-3.22×): the owner's call.

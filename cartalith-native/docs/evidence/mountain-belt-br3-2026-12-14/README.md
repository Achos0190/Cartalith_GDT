# BR-3 and LB-3: the fold field (2026-12-14)

Owner Rulings KB, KC, KE and KF; `MOUNTAIN_BELT_REALISM_STUDY.md` sections 7.1 (BR-3) and 10.5 (LB-3, bar LB-B4).
Built in `cartalith_terrain::belt` (`fold_relief`, `fold_profile`, `fold_wavelength_km`, `margin_piece_km`) and
`cartalith_terrain::geology` (`BeltRock::fold`), behind a new hidden key `tect.belt_folds`: on in `params::defaults`,
off in `WorldParams::defaults` and for a save without the key. Arms below: **k1** = BR-2's belts through Ruling KF's
gate (today's app), **f1** = k1 with the folds (the app after this change).

## 1. What it draws

Where BR-2 draws a belt, each cell reads its distance from the margin and the foreland column at itself (LB-1's
`factors_at`, now with the blended `competent_km`):

- **Wavelength** 27 times the competent member (Currie et al. 1962), 8-12 km on LB-1's 0.19-0.44 km members;
  1.15 times wider over salt (`SALT_SPACING_K`).
- **Style**: over shale an asymmetric fold verging away from the margin (forelimb 0.35 of the wavelength); over salt
  a box fold, squared off only where the grid has at least 8-16 cells per wavelength (`BOX_MIN_CELLS`), so a 3 200 km
  map draws salt folds round and 800 km draws them square.
- **Periclines**: each train is raised and plunged out along strike by its own value noise (`PERICLINE_KM` 18 km,
  `PLUNGE` (0.25, 0.5)), so ridges end and neighbouring trains end at different places.
- **En echelon**: the axes turn from the strike by half the obliquity, at most 30 degrees (the transpression's
  stretching axis; Sanderson and Marchini 1984, Tikoff and Teyssier 1994).
- **Where**: grown from the suture to full halfway to the crest's edge (the crest carries ranges), withheld on a
  craton's cover, withheld off a margin piece under 60-200 km (around a short piece the distance contours close into
  rings), faded where the wavelength nears 2.5-4 grid cells (none on the planet's 19.6 km cells).
- **Relief** 110 m per km of wavelength (about 1 km on a 9 km fold), capped at 0.8 of the belt's own height there;
  the field's mean is removed (`FOLD_MEAN`), so the belt's width, slope and land share stay BR-2's.
- **Rock (LB-3)**: in the fold belt, internal zone and retro wedge, synclines (fold below the mean) are shale over the
  competent member; crests keep the member (LB-4). The foreland basin stays sandstone.

The field is added after BR-2's 8 km blur, so the folds are not smoothed away.

## 2. How the constants were chosen

Each build was measured on 3 200 km seeds 12345 and 4242 and its x4 frames opened.

| Build | Changes | What the frames and bars showed |
|---|---|---|
| v1 | relief 70 m/km, cap 0.5, from the crest's edge, plunge (0.35, 0.6) on 40 km | folds under the relief stage's gullies: fold-belt crests per 50 km 2.0 with and without them, spacing 12.5 km against an 8.5 km design |
| v2 | relief 110 m/km, cap 0.8, from halfway out | B2 3.0, LB-B4 3/9 segments: 39 % of trains plunged out at any station, so the ruler's spacing was 1.37 wavelengths |
| v3 | plunge (0.2, 0.45) on 30 km | LB-B4 7/10 on 12345, but on 4242 the trains ran unbroken for hundreds of km and read as contour lines at x4 |
| v4 | plunge (0.3, 0.55) on 18 km | discrete periclines stepping past each other, the best look; LB-B4 3/9 (segments at 35-40) |
| v5 | plunge (0.25, 0.5) on 18 km | between the two: LB-B4 5/9 and 3/8, periclines still discrete; concentric rings on 12345's lowland |
| v6 (shipped) | v5 plus the margin-piece gate and the box-fold resolution gate | the rings gone from 12345's retro lowland; bars as v5 |

## 3. Bars (five seeds at 3 200 km, the five gate-open seeds at 1 600 km, the one at 800 km)

Measured with the study's ruler (`measure.py`) restricted to BR-2's fold belt and internal zone on land
(`tools/br3_measure.py`; the study's section 10.5 reads B1-B5 "on fold-belt segments only"); B6 and B7 with BR-2's
`br2_measure.py`; coasts with BR-1's `coast_metrics.py`; B13 from the harness's lines (`tools/br3_lines.py`).
Worlds passing the bar, of those measured.

| Bar (real belts' band) | 3 200 km k1 -> f1 | 1 600 km k1 -> f1 | 800 km (123456) k1 -> f1 | Planet |
|---|---|---|---|---|
| B1 coherence (0.10-0.45) | 0.42-0.54 (3/5) -> 0.33-0.56 (4/5) | 0.31-0.44 (5/5) -> 0.25-0.47 (3/5) | 0.23 -> 0.17 | no folds (sub-cell) |
| B2 crests per 50 km (3-6) | 2 (0/5) -> 3 (5/5) | 3 (5/5) -> 3-5 (5/5) | 3 -> 4 | - |
| B3 ridge p90 (35-70 km) | 110-147 (0/5) -> 38-95 (2/5; 74, 94, 95 over) | 65-120 (1/5) -> 53-77 (4/5) | 33 -> 50 | - |
| B4 ridge ends per 100 km (6-12) | 3.8-4.6 (0/5) -> 5.5-11.1 (3/5) | 5.3-7.3 (1/5) -> 6.7-9.2 (5/5) | 11.0 -> 10.5 | - |
| B5 crest spacing (5-12 km) | 15.6 (0/5) -> 9.4-12.5 (4/5) | 11.7-12.5 (3/5) -> 5.5-8.6 (5/5) | 8.2 -> 7.8 | - |
| **LB-B4** spacing over t_c (20-35 per segment, 5+ stations) | 0/47 -> **27/52** segments; stations 8 520 of 13 954 | 3/16 -> **11/15**; stations 2 312 of 2 656 | 1/1 -> 2/2 | - |
| B6 width (90-220 km), pooled collision | 183 -> 180 km | 141 -> 140 km | 57 -> 57 km (pool includes shut gates) | unchanged |
| B7 slope (at most 55 m/km), pooled | 66 -> 64 m/km | 118 -> 118 | 175 -> 175 | unchanged |
| B13 land share (within 0.005) | 5 of 5: -0.001 to 0 | 5 of 5: -0.001 to 0 | 0 | 5 of 5 identical |
| B13 land p50 (within 15 %) | 5 of 5: -0.9 to -4.2 % | 5 of 5: -0.6 to -1.7 % | -4.0 % | identical |
| Coast D (Earth 1.01-1.27) | 1.106-1.232 -> 1.114-1.233 | 1.118-1.201 -> 1.134-1.203 | 1.133 -> 1.134 | identical |

Per world at 3 200 km (f1; k1 in `bars_r3200.txt`): 12345 B3 58, B4 8.8, LB-B4 5/9; 31337 38, 11.1, 7/13; 4242 94,
5.6, 3/8; 71077345 95, 5.5, 7/14; 810621 74, 7.5, 5/8. The three whose ridges run over 70 km have half or more of
the fold belt over salt (0.48-0.60 of its land, against 0.37 and 0.10 on 12345 and 31337, which pass); a correlation
on five worlds, not a cause found. Of the 25 failing LB-B4 segments at 3 200 km, the seven of 3.4-3.9 cells per
wavelength (where the grid fade has begun) read 36-88; of those drawn whole, seven read 35-36 and one 19.9, just over
the lines, and ten read 40-59 (4.6-5.9 cells).
`drawn` in `bars_*.txt` counts only segments of at least 4 cells per wavelength: 27/45 at 3 200 km.

B7 off the planet and B13's land median at 3 200 km (against the switch off) are BR-2's open items, not moved here
(`../mountain-belt-kf-2026-12-13/README.md` section 4; the owner's ruling at 3 200 km is still owed). B13 above is
the fold field's own regression check, f1 against k1.

## 4. Identity

- **Switch-off arm**: `coast_detail` k1 height digests equal LB-4's (`../mountain-belt-lb4-2026-12-13/harness_lines.txt`,
  LB-4 final) on 9 of 9 (region800, region3200, world40k; seeds 12345, 4242, 71077345) in a first pass and on 8 of 8
  in the timing pass on the final build (`timing_lines.txt`; both before the rebase, section 10).
- **Planet**: f1 equals k1 bit for bit on 5 of 5 (RMS 0 m; the folds are sub-cell) and its sheets are the same.
- **Shut gates**: the five 800 km windows Ruling KF shuts are bit-identical with and without the key.
- **Classic and the parity defaults**: `cartalith_engine`'s `belt_folds_move_only_drawn_belts_on_a_fine_grid` (Classic
  identical, the planet and a coarse 3 200 km window identical, a 1 024-wide 3 200 km window moved in its fold belt
  more than 3 times the land no belt reaches, its synclines shale); `params_mapping`'s
  `exactly_the_ruled_divergences_ship_at_the_app_boundary` (on in the app, off in the parity defaults) and
  `a_state_this_port_does_not_recognise_is_survivable` (off for a save without the key).

## 5. Generation time

`timing_lines.txt`: `coast_detail` at 2 048 wide, arms k1, f1, k1, f1 interleaved, on a machine other lanes were
loading at the same time. Where the folds are drawn (3 200 km) f1 over k1 is 1.05-1.11 (median of two each, three
seeds): about +5 to +11 %. Where they are not (the shut 800 km gates, the planet: identical bytes) the same ratio reads
0.96-1.34, which is the spread of the machine, so the 3 200 km figure is an upper reading, not a measurement to the
per cent. The harness's own one-pass times (`b13.txt`, bottom) spread 0.4-2.6 between arms of one world. The fold field adds one blend of the
foreland column (`factors_at`) and one value-noise read per belt cell, and one connected-component pass per margin.

## 6. Sheets

Real Zagros | real Valley and Ridge | before (k1) | after (f1), rows x1, x4, x16 (`tools/br3_sheets.py`; real frames
from Terrain Tiles via the study's `fetch.py`, `tools/br3_real.py`):

- `sheet_3200km_s12345.jpg`, `sheet_3200km_s4242.jpg`, `sheet_3200km_x1_all_seeds.jpg`
- `sheet_1600km_s12345.jpg`, `sheet_1600km_s810621.jpg`
- `sheet_800km_s123456.jpg` (the one 800 km window Ruling KF opens: the "800 km question asked again with sheets")
- `sheet_planet_s12345.jpg`, `sheet_planet_s4242.jpg` (before | after, identical)

Every frame was opened. Coasts and rivers are unchanged at every zoom; the land away from the belts is unchanged
(height change p95 under 1 m in zone NONE on 3 200 km 12345). The fold belts now carry strike-parallel periclines
that end and step past each other, where BR-2 drew dendritic gullies on a smooth envelope; on 12345 the crest at x16
now carries fold noses.

## 7. Mutants

`mutants.log` (`tools/mutants.py`: exact literal asserted once, restored in `finally`): 22 named, 21 red (20 of the
suite's 21, and the replacement below).
`spacing_off_40` survives by design (that test reads its wavelength from `fold_wavelength_km`, so the mutant moves
the field and its expectation together; the constant is guarded by `per_competent_20`) and is replaced by
`phase_stretched`, red. One test was fixed during the run (`box_on_any_grid` first survived: the test read a quarter
wavelength, where a box and a cosine both stand at 0.5).

## 8. Seen, not fixed

- Where a collision's core is wide (4242) the crest's inner half is still BR-2's smooth snowfield at x16: the folds
  grow in from halfway to the crest's edge. BR-6 (x16 detail) is its row.
- At 1 600 km x4, faint arcs where a margin bends sharply (12345's west lowland): the trains follow the distance to
  the margin, which curves round a bend. The margin-piece gate removed the rings round short pieces, not these.
- B3 over 70 km on three 3 200 km worlds whose belts are mostly salt.

## 9. Files

| File | What |
|---|---|
| `harness_lines.txt` | the `mrb_belts` harness's KF and MRB lines, every world and arm |
| `b13.txt` | `tools/br3_lines.py` on it: land share, land median, B13, the harness's own timings |
| `bars_<run>.txt` / `.json` | `tools/br3_measure.py`: the study's measures in its mask and the fold mask, LB-B4 per segment |
| `belt_<run>.txt` | BR-2's `br2_measure.py`: B6, B7, LB-B2, LB-B3 |
| `coast_<run>.txt` | BR-1's `coast_metrics.py`: coast D and the rest |
| `timing_lines.txt` | `coast_detail` digests and paired times |
| `mutants.log` | the mutant run |
| `tools/` | `br3_real.py`, `br3_measure.py`, `br3_lines.py`, `br3_summary.py`, `br3_sheets.py`, `mutants.py` |
| `*_rebased.txt` | section 10: 3 200 km and 800 km again on the tree after the rebase |

Reproduce: `cargo test --release -p cartalith-godot --test mrb_belts -- --ignored --nocapture` with `MRB_ARMS="k1;f1"`,
`MRB_WORLDS` (region800, region1600, region3200, world40k), `MRB_SEEDS`, `MRB_FRAME_SEEDS`, `MRB_OUT` and
`MRB_FIELDS`; then the tools above on `MRB_FIELDS`.

## 10. After the rebase

Sections 2-7 were measured on `e3aa004b` with this change. The commit was then rebased over `a8e55fca` (owner Ruling
KI, `hypsometry_ki`, on in the app: it bounds Ruling IL's lift, so it moves heights in both arms) and the Ruling KH
test moves. The 3 200 km (five seeds) and 800 km (six seeds) harness runs were repeated on the rebased tree
(`harness_lines_rebased.txt`, `b13_rebased.txt`, `bars_r3200_rebased.txt`, `coast_r3200_rebased.txt`): every fold-belt
bar and LB-B4 count above is unchanged (LB-B4 27/52 segments, B2 3 on 5 of 5, the same B3, B4 and B5 to the printed
digit but for 31337's k1, p90 117 -> 118 km and ends 4.4 -> 4.3), B13 passes on all eleven worlds (land p50 within
4.0 %), coast D is the same to three places, and the five 800 km windows the gate shuts are unmoved by the key (RMS
0 m, no cell moved to three places; bit-identical by digest before the rebase, section 4).
The 1 600 km and planet runs were not repeated. Green on the rebased tree: `par_test` 7 434 passed, 0 failed.

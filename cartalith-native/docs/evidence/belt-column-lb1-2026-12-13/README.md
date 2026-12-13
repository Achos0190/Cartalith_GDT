# Belt lithology LB-1: the foreland column per margin segment (2026-12-13)

Owner Ruling KE (2026-12-13; LD1: *"built as part of the existing rock system, not beside it"*; LD2: salt under about
0.3 of collision-margin length, weighted to 10-35 degrees of latitude; LD3: no twelfth rock type). Design and bars:
`MOUNTAIN_BELT_REALISM_STUDY.md` section 10.5 (LB-1; bars LB-B1 and LB-B6). Status is `STATUS.md`'s ("Belt
lithology LB-1"); what is left is `OUTSTANDING_WORK.md`'s mountain-belt row.

## 1. What was built

- `cartalith_terrain::foreland` (new): the foreland column as a **pure function of planet km and the seed**.
  `segment_at` cuts the planet into patches about `SEGMENT_KM` (460 km) across (the nearest site of a jittered lattice,
  x wrapped round the planet), so a margin crossing them is cut into segments of a few hundred km. `column_at` gives
  each patch one column: thick (8-12 km) or thin (1-5 km) cover alternating across the lattice (Thomas 2006's
  embayments and promontories), the detachment (a craton's cover, `Basement`, under 2 km; else salt with probability
  0.63 inside 10-35 degrees and 0.23 outside it, else shale), and the competent member's thickness (0.19-0.44 km,
  Currie et al. 1962). `factors_at` reads the same columns blended across patch edges over about 80 km
  (`BLEND_KM2`), for a belt whose width must not step at a patch edge. Every constant names its source or is a
  labelled judgement in the module.
- `cartalith_terrain::planet_window::PlanetFrame`: where a map lies on the planet in km. `window_plates` returns the
  window's frame (it was internal); `PlanetFrame::world` is a world map's.
- Read by nothing in generation yet: the belt (BR-2 and LB-2) and `build_geology` (LB-4) read it in the batches that
  follow. No switch: no world changes (`cargo test --workspace` green with every golden unmoved).
- Stage order: the column depends on planet km and the seed only, so it exists before the plates, the stress and the
  belt; nothing it reads is computed later (LD1's "decided before the belt").
- The rock types are `build_geology`'s own: the column carries a cover thickness and a detachment, and LB-4 expresses
  them as the existing limestone, sandstone and shale over the basement; salt is an attribute, not a rock (LD3).

## 2. Bars

Five seeds (12345, 31337, 4242, 810621, 71077345), the app's parameters with BR-1 on (`mrb_belts.rs` arm `w1`), release
build. `harness_lines.txt` holds the harness's lines.

| Bar | Measured | Verdict |
|---|---|---|
| LB-B1 segments 200-600 km along strike, on 4 of 5 seeds at the planet extent | whole segment runs along every collision margin of the 40 075 km world: median 334-425 km (p25 181-342, p75 484-528); 0.55-0.85 of the runs inside 200-600 km | **pass** on 5 of 5 (the median) |
| LB-B1 1-3 changes of cover class or detachment per 1 000 km of collision margin | 2.19-2.33 | **pass** on 5 of 5 |
| Ruling KE LD2: salt under about 0.3 of collision-margin length | 0.206, 0.272, 0.288, 0.349, 0.433 (31337, 810621, 12345, 4242, 71077345); mean 0.31. Over the whole planet the share is 0.30 (unit test, five seeds; 0.56 inside the band) | at the ruling's level on average; **71077345 reads 0.43**: its collision margins lie mostly inside 10-35 degrees, where the ruling's weighting puts salt |
| LB-B6 the column bit-identical at matched planet km (800 km window, 3 200 km window, planet world) | by construction: `column_at` reads only planet km and the seed (unit test `the_column_is_a_function_of_planet_km`: one planet round east and west, and a brute-force nearest site across the date line). On the app's worlds: every margin cell of the 800 km window has a margin cell of the 3 200 km window within 3 km of it in planet km (share 1.000 on 5 of 5), and 0.995-0.9996 of those read the same segment; the rest sit within 3 km of a patch edge, where 3 km is the matching tolerance, not a difference in the column | **pass** |

Other shares along the planet's collision margins: a craton's cover (basement) 0.064-0.149, thick cover
0.443-0.522.

## 3. Mutants (`mutants.log`; `tools/mutants.py`, Python exact replace, occurs-once asserted, restored in `finally`)

| Mutant | Change | Test that turns red |
|---|---|---|
| `seam_shift_dropped` | the site copy across the date line not shifted (`sx + (iu - i) as f64 * cw` dropped) | `the_column_is_a_function_of_planet_km` |
| `thick_range` | `THICK_COVER_KM` (2.0, 12.0) | `the_attributes_stay_in_range_and_cover_alternates` |
| `parity_i_only` | the thick/thin parity `(i + j + phase)` as `(i + phase)` | `the_attributes_stay_in_range_and_cover_alternates` |
| `salt_band_flat` | `SALT_P_IN_BAND` 0.23 | `salt_covers_about_three_tenths_of_the_planet` |
| `salt_outside_high` | `SALT_P_OUTSIDE` 0.43 | `salt_covers_about_three_tenths_of_the_planet` |
| `segment_long` | `SEGMENT_KM` 1500 | `a_line_is_cut_into_segments_of_a_few_hundred_km` |
| `blend_step` | `BLEND_KM2` 1.0 | `factors_blend_across_patch_edges` |
| `frame_origin` | the window frame's origin at its centre (`x0_km: cx * ckm`) | `the_window_is_the_same_window_at_any_resolution` |

All eight KILLED. A first `wrap_dropped` mutant (`rem_euclid(PLANET_KM)` removed in `segment_at`) survived because it
is equivalent: the 3 x 3 scan's seam shift already finds the right site copy for any x; the mutant was replaced by
`seam_shift_dropped` and the test given a brute-force oracle across the date line.

## 4. Reproduce

From `cartalith-native/`, with `CARGO_TARGET_DIR` under `C:/cw`:

```
cargo test --release -p cartalith-godot --test mrb_belts measure_foreland_column -- --ignored --nocapture
python -I docs/evidence/belt-column-lb1-2026-12-13/tools/mutants.py
```

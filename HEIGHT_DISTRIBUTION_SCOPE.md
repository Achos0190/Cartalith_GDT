# Height distribution: crests up, lowlands not (owner Ruling IE item 2, 2026-11-29)

A scope. It defines milestones and holds the reasoning; it does not track them (`cartalith-native/docs/STATUS.md`
does). Owner, Ruling IE item 2: *scope a height-distribution change so crests rise without lifting the lowlands
(mean land about 2 km today, Earth about 840 m): research and a scope with measurements first, new worlds only.*

## 1. Why this exists

`peak_m` is the metres of the land range's 1.0: every land cell's height is `(h - sea) / (1 - sea) * peak_m`
(`cartalith-climate`'s `meters_per_unit`, the reference's `metersPerUnit()`). Raising the peak therefore lifts all
land in proportion, not only the crests. Ruling IE item 1 raised the default peaks to Earth-summit heights
(`WorldParams::peak_earth`; `cartalith_engine::EARTH_PEAK_SCALE_CM`), and the measurement behind it
(`cartalith-native/docs/evidence/peak-climate-ie-2026-11-29/REPORT.md`) shows what follows: the mean land height rises
with the peak, so on a planet two thirds of the land is below 0 C and broad plateaus a frame shows as brown upland
turn white (`483920_2400_before_after.png`). The climate is not what is wrong there: temperature is absolute metres
times a fixed lapse rate (`cartalith_climate::compute_temperature`), and the measurement found land below 500 m and
below 1 000 m exactly as warm as before. The land itself is too high.

## 2. Measurements: today's hypsometry against Earth's

Harness: `cartalith-godot`'s `peak_refit_harness::measure_peak_refit` (ignored; it prints `median` and `hyps` per
world). The app's world (`params::defaults()`, CPU, 384 cells wide), six factions, eight seeds (the FH-R2 five plus
483920, 912345, 246371). Seed means. "Before" is the app before Ruling IE (Ruling IC item 8's peak), "after" with
`peak_earth` on. Land share in per cent per 1 km band.

| map | arm | `peak_m` | mean land m | median land m | 0-1 km | 1-2 km | 2-3 km | 3-4 km | 4-5 km | 5 km + |
|---|---|---|---|---|---|---|---|---|---|---|
| 800 km | before | 5 472 | 2 315 | 2 397 | 15.9 | 22.1 | 33.4 | 21.8 | 5.2 | 1.7 |
| 800 km | after | 5 366 | 2 272 | 2 355 | 16.1 | 22.7 | 34.9 | 20.2 | 4.8 | 1.3 |
| 1 200 km | before | 5 887 | 2 478 | 2 583 | 15.0 | 19.2 | 29.4 | 26.9 | 6.9 | 2.5 |
| 1 200 km | after | 6 191 | 2 603 | 2 719 | 14.4 | 17.2 | 26.8 | 29.5 | 8.8 | 3.3 |
| 2 400 km | before | 6 157 | 2 561 | 2 692 | 15.0 | 17.7 | 26.6 | 29.2 | 8.6 | 2.9 |
| 2 400 km | after | 7 255 | 3 008 | 3 172 | 13.3 | 12.5 | 20.7 | 26.5 | 19.5 | 7.6 |
| planet | before | 6 444 | 2 593 | 2 699 | 17.6 | 20.1 | 22.0 | 20.2 | 14.8 | 5.2 |
| planet | after | 7 824 | 3 137 | 3 278 | 14.5 | 16.1 | 17.8 | 17.8 | 16.2 | 17.7 |
| **Earth** | — | 8 849 (Everest) | **~840** | **~400-500** | **~71** | **~16** | **~7.5** | **~3.8** | **~1.7** | **~0.3** |

The Earth row is **recalled, not checked**: the mean land elevation of about 840 m (often given as 797-840 m) and the
hypsometric shares come from the standard hypsometric curve (Kossinna's table, reproduced in oceanography texts such
as Sverdrup, Johnson & Fleming 1942: 20.9 / 4.7 / 2.2 / 1.1 / 0.5 / 0.1 % of Earth's surface in those bands, over
29.2 % land). Confirm before a bar is fixed to it.

Reading:
- Our median land cell stands at about 0.44 of the peak (2.4 / 5.5 km to 3.3 / 7.8 km); Earth's stands at about 0.05
  of Everest. Our land is a plateau world: the 2-4 km bands hold about half of it; Earth's hold about a tenth.
- The lowlands are the minority: 13-18 % of land is below 1 km here, about 71 % on Earth.
- The shape barely depends on the peak (the 800 km rows hardly move): it is the substrate's own distribution, scaled.

## 3. Where the distribution comes from (read at the symbols)

- `cartalith_engine::generate_terrain_inner`: the substrate (`compute_height`, plates, stress, flexure, resistance)
  is normalised by `cartalith_terrain::normalize_field`, a plain min-max to `[0, 1]`, so the land's distribution above
  the sea is whatever the substrate's shape is, linearly.
- Sea level: `p.sea_level` (0.42 by default) or, with World Structure on, `apply_world_structure_sea_level`'s
  histogram solve for the archetype's land fraction. Land share is held by it; nothing ties the land's *heights* to a
  target.
- H2's smooth top (`orogen::soft_ceiling_to`, knee 0.9) and Ruling DB's higher ceiling only touch the top tenth.
- Every metres reader goes through `peak_m / (1 - sea)`: climate (`compute_temperature`, `compute_temp_into`,
  `build_weather_grid`, `current_wind_field`), the glacier potential (`render::build_glacier_potential`), karst depth
  and the orogen dissection (`geology::m_to_norm`), the edifice model's `m_per_unit`, and the shell's samplers.

## 4. Candidate methods

| | method | where | what it moves | cost |
|---|---|---|---|---|
| H1 | **monotone land remap**: `u' = u^gamma` on `u = (h - sea)/(1 - sea)` for land only, gamma > 1 fitted to a target mean or median; `u` = 1 (crest) and `u` = 0 (coast) fixed | once, after normalisation and the sea solve, before erosion | every stage downstream: erosion, rivers, lakes, climate, glaciers, settlements, roads; the land mask and land share are unchanged by construction (monotone, sea fixed) | small: one loop, one constant |
| H2 | **histogram specification** to a target hypsometric curve (percentile match) | same place | as H1, but the distribution is the target exactly on every world | small; erases each world's own shape |
| H3 | **metres-only remap**: the field stays, `meters_per_unit` becomes a curve | every metres reader (§3's list) | climate, glaciers, labels, samplers; **not** erosion or hydrology, which keep seeing the linear field | medium: every reader must route through one function, or they disagree |
| H4 | **lower plains at the source**: a lower continental base in the substrate, orogens standing on it | `compute_height` and the plate stage | everything, including the shape of ranges; the most physical | large: research on the stage constants first |
| H5 | **more erosion time** on the uplands (diffusion, stream power) | the erosion stages | relief style as well as heights; slow | medium; risks the look the owner already accepted |
| H6 | not a height change: a **plateau warmth** term in the climate (the mass-elevation, or Massenerhebung, effect: broad high ground is warmer than free air at its height) | `compute_temperature` and every temperature reader | climate only; heights stay | small per reader, but many readers, and it would weaken "cold at heights" |

Recommended to try first: **H1**, then H2 if the owner wants the Earth curve itself. Both keep coasts and land
share, are one stage, and sit behind one §7p switch. H3 is rejected unless the owner wants erosion untouched, because
a field that erodes as a plateau and is drawn as a lowland disagrees with itself. H4 is the right long-term answer if
H1's plains look painted on.

## 5. Milestones (definitions, not status)

**Note (2026-11-29, Ruling IH).** The owner answered §7: Earth's curve, H1, belt plateaus protected (and following the
climate simulation, no warmth term), one rule at every width, new worlds only behind a hidden §7p switch, the lapse
unchanged. HD-0, HD-1 (with HD-2's per-world fit of gamma, to the median), and HD-4 were built under that ruling as
`hypsometry_earth`; HD-3 (H2) and HD-5 (H4) were not asked for. Two departures from the text below, both measured:
the curve carries a 5 % linear share (a pure power flattened the coastal plain and let erosion cut it under the sea),
and the remap is protected by the orogen belt **and** each volcanic edifice (the cones are most worlds' highest
points). The §2 Earth row's median and mean are now cited (ETOPO1, 420.5 m and 796 m; Kossinna 466 m and 871 m;
Simpson & Simpson 2018, arXiv:1810.08658, Table 2); the band shares stay recalled. How far this got and every bar's
reading: `cartalith-native/docs/STATUS.md`. Open owner questions from the build: the steep skirt where a protected
belt meets the lowered plain (`PROTECT_FULL_AT`), whether old volcanoes count as crests (the highest point moved on 4
of 32 worlds), lake area halving at 800-2 400 km (the HD-1 lake bar is not met: the upland-basin lakes go), and
whether to fit the mean (1.1-1.3 km against Earth's 0.8-0.87 km, the protected belts).

**Note (2026-11-29, Ruling II).** The owner answered the build's questions: lowland lakes scoped and fixed, the skirt
softened, old volcanoes unprotected, the mean not fitted. Built as `hypsometry_ii`; how far it got:
`cartalith-native/docs/STATUS.md`.

Every bar is measured on the eight seeds at 800, 1 200, 2 400 km and the planet with the harness above, against the
same worlds with the switch off; frames before and after at 800 km and 2 400 km, looked at, and at x1/x4/x16 zoom in
the app for the relief (the zoom-gains-detail requirement).

- **HD-0, measure.** The harness prints the hypsometry and the hypsometric integral per world (it prints the shares
  and median since Ruling IE). Done when the table in §2 is reproduced from the command.
- **HD-1, prototype H1 behind a hidden key** (`params::NOT_OFFERED`; off in `WorldParams::defaults`, on in
  `params::defaults()`, off for a save without it). Bars, seed means per extent:
  - median land at or below 1 000 m, and mean land 700-1 200 m at 2 400 km and on the planet;
  - land share below 1 km at least 50 %;
  - `peak_m` unchanged, and the 99.5th percentile of land height within 3 % of the switch-off world's;
  - land mask identical (same cells above the sea);
  - frozen land share on the planet at or below the pre-IE 59 %; frozen share above 3 000 m not lower than switch off;
  - rivers, lakes, settlements within 10 % of switch off; no seed with zero settlements.
- **HD-2, fit gamma per world or globally** (one constant, or a fit to each world's own median): the same bars, with
  the per-seed spread reported.
- **HD-3, H2 as an alternative arm** if the owner asks for Earth's curve: the bars above plus the band shares within
  5 points of §2's Earth row.
- **HD-4, re-baseline**: the 12 `fh_r2`/`g1` baselines and the knowledge fixtures re-recorded with attribution by
  the switch; JS goldens never move; `DECISIONS.md` §7p, `GENERATION_PARAMETERS.md`, `STATUS.md`.
- **HD-5 (only if H1's plains look painted on)**: research H4's substrate constants, a separate scope.

## 6. Risks

- Lower plains carry rivers more slowly: meanders, lakes and floodplains change, and settlements that read river
  terms move. That is the point, but the settlement bars must hold.
- The erosion kernels were tuned on today's distribution; a γ that is too strong may leave crests as isolated spikes
  on a flat plain (look at the frames, not only the table).
- Every pin that reads heights moves once (§HD-4).

## 7. Owner questions, with defaults

1. **Target.** Earth's curve (median about 0.5 km, mean about 0.84 km), or a softer midpoint? *Default: median land
   at or below 1 km, mean about 1 km at the planet's 7.8 km crest.*
2. **Method.** H1 (a power curve that keeps each world's own shape) or H2 (every world on Earth's curve)? *Default:
   H1.*
3. **Plateaus.** Keep Tibet-like plateaus inside orogen belts (exclude belt cells from the remap) or let them drop
   with the rest? *Default: let them drop; revisit after the frames.*
4. **Extents.** All map widths, or the large ones only (the 800 km rows barely changed under Ruling IE)? *Default:
   all, one rule.*
5. **Climate.** Once the land is lower, keep the absolute-metre lapse as is? *Default: yes; H6's plateau warmth is
   not built.*
6. **Old worlds.** New worlds only, behind §7p, as Ruling IE said. *Default: yes.*

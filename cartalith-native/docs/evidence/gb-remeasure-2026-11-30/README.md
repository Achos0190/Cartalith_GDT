# Ruling GB leftovers re-measured on today's default world (2026-11-30)

Measure only: no product code changed. Tree `76dfa086` (origin/main), seeds 483920, 912345 and 246371, 800 km,
villages on, `params::defaults()`, at 2 048 x 1 311 and 384 x 288. Towns are settlements with a target of 1 500 or
more. Housed % = buildings' population / target.

## Two harnesses, two worlds

- **App world** (`app_*`): `_towncensus_probe.gd` on the dev DLL built from this tree (`WorldGen`, what the app
  lays out; `civ.bank_sites` on is the app default, "off" is that switch alone off). `app_2048_384_rows/` used a
  scratch copy that prints every settlement's row (`scripts/allrows_probe.diff.txt`, one line; not committed);
  `towns_app_*.txt` are those rows filtered to towns (`scripts/parse_app.py.txt`). `app_default_probe_2048/` is the
  unmodified probe. The run log's font/theme ERRORs are the fresh worktree's missing `.import` cache; the probe is
  headless and reads engine state only, 0 `SCRIPT ERROR`.
- **Census world** (`census/`): the Rust `town_river_census::both_banks_audit` and `town_housing_audit`
  (`#[ignore]`d, release, `scripts/audit.sh.txt`). It lays towns on the raw river trace without `civ.bank_sites`, so
  it is not the app's context; its indices differ from the app's. `towns_*.txt` from `scripts/parse_census.py.txt`.

## Matching the named towns

The GB row's towns (483920 #8 59 %, #11 65 %, 912345 #0 68 %, 246371 #0, 912345 #30) were indices in the
2026-11-17 app world (`underbuilt-fix-2026-11-17/app_world_compare.txt`), which recorded no cell or name. In
today's app world those indices are different settlements: 483920 #8 and #11 and 912345 #30 are hamlets of 400,
912345 #0 and 246371 #0 are capitals of 20 000 at (230,330) and (278,276). No position match is possible, so each
item is re-measured as a class: towns under 70 %, over-housed towns, wall/hull, and where the widen cap binds.

## Results

| Item | 2026-11-17 | Today, app world 2 048 (bank sites on) | Today, 384 app | Census 2 048 / 384 |
|---|---|---|---|---|
| Towns under 70 % housed | 483920 #8 59, #11 65, 912345 #0 68 | **1 of 76 rows (38 towns): 483920 #0 capital 63 %** (off 59 %) | 246371 #2 41 % (off 121 %) | 0 / 0 (min 87 / 84 %) |
| Under 80 % | - | + 912345 #2 73 % (off 138 %) | + 912345 #17 70, 246371 #9 73, #17 74, 912345 #9 75 | 0 / 0 |
| Over 125 % (probe's count, all river settlements) | - | 8 + 4 + 6 (483920, 912345, 246371) | 2 + 2 + 2 | - |
| Towns over 150 % | 912345 #30 142, census #2 164 | 6 (max 912345 #17 173 %, target 1 968) | - | 9 / 7 (max 246371 #27 200 %, target 1 833) |
| Wall/hull max (walled towns >= 1 500) | 1.25 | not measured by the probe | - | **1.33** (912345 #15) / 1.12 |
| Unbuilt patch inside the wall over 1 ha | 0 at 2 048 | - | - | 3 (483920 #20 **14.2 ha**, 246371 #12 2.0, 912345 #15 1.1) / 2 |
| 1.6 widen cap binds (cap raised to 3.0 in a scratch DLL) | 246371 #0 | **3 rows of 76 move**: 483920 #0 on 63 -> 61 %, off 59 -> 68 %; 483920 #22 off 62 -> 80 % (`cap_compare_2048.txt`) | - | - |

## Frames (`frames/`, `plot_town.py` from `shore-wall-2026-11-29`)

- `town_483920_0_on.png`: a river-mouth capital, the river running into the sea. The west bank is fully built; the
  east bank is walled, built on half its ring and loose beyond it. Most of the box is sea.
- `town_912345_2_on.png`: **the walled ring round the market is empty**; the houses stand across the river at the
  bridge (`NO STREET NEAR THE MARKET`, origin moved 165 m). With bank sites off it houses 138 %.
- `town_246371_2_on.png` (384): a capital on the point between two arms of a river drawn 1.6 km wide; a 1 616 m
  ferry; the town fills the point, the far bank is empty.

Not re-measured: the east thinning and the unbuilt wedge of the old 246371 #0 and 483920 #11, which can no longer be
identified (above).

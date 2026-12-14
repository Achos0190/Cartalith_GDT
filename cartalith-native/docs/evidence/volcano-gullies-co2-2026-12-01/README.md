# Ruling CO items 2 and 4: volcano gullies by kind, and the edifice radius floor (2026-12-01)

Owner Ruling CO (`LARGE_ITEM_RULINGS.md`, 2026-10-18), items 2 and 4, both "measure first". Findings only; status is
`cartalith-native/docs/STATUS.md`, the open questions are in `OUTSTANDING_WORK.md`.

## How it was measured

`crates/cartalith-godot/tests/render_it/co2_volcano_gullies.rs` (ignored; release; run alone, 124 s), app parameters
(`params::defaults()`), sea 0.42: 71077345, 314159, 24601 (Archipelago) and 483920 at 800 km (2048 x 1311), and
71077345 at 3 000 km and at 40 075 km (2048 x 1024, a world). Arms: `gully_off` (the app as shipped: the 4-cell law)
and the by-kind law (`volc.gully_by_kind` forced on). **In `logs/co2_run.txt` that arm is named `app`**: the run was
made while the switch was still on in `params::defaults`; the harness now calls it `by_kind`, and the two are the same
parameters. Gully spacing and depth are read on the final field, on a ring at 0.6 of each edifice's radius (edifices of
at least 6 cells with their summit on land); hollows are land cells strictly below their four neighbours inside an
edifice footprint. The terrain unit test `capped_gullies_leave_no_closed_hollow` measures the gully term alone on a
flat plane. Frames go through the shipped tile path (Quality, Natural Vibrant, no rivers or overlays); each pair is
`gully_off` left, by-kind right.

## Item 2: gully spacing by kind, depth capped by the cone

The research (`VOLCANO_APPEARANCE_RESEARCH.md` §2.3) cites stage behaviour, not a spacing in km for any kind, so the
spacings are labelled judgements (`cartalith_terrain::gully_spacing_km`).

| World | Hollows on edifices, 4-cell -> by kind | Strato ring spacing km p50 | Strato gully depth m p50 / p90 |
|---|---|---|---|
| 71077345, 800 km | 90 -> **236** | 2.43 -> 3.55 | 31 / 140 -> 17 / 137 |
| 314159, 800 km | 2328 -> 2325 | 4.19 -> 3.79 | 77 / 251 -> 73 / 302 |
| 24601, 800 km | 556 -> **261** | 2.79 -> 2.76 | 60 / 301 -> 28 / 145 |
| 483920, 800 km | 92 -> 72 | 2.99 -> 3.19 | 48 / 146 -> 32 / 160 |
| 71077345, 3 000 km | 20 -> 14 | 12.4 -> 12.5 | 142 / 733 -> 136 / 656 |
| 71077345, 40 075 km | 1 -> 1 | no edifice of 6 cells | -- |

- On a flat plane the gully term leaves **0** hollows on a stratocone against the shipped law's 529 (shield 4 -> 0,
  cinder 1 -> 0). With the unchanged lump term back in, 108 remain: on the gentle lower flank the lumps make hollows
  of their own, which the shipped final-field fill drains.
- 71077345 doubles. A first build (no fade near the summit) read 251; fading converging gullies by their spacing at
  each radius took it to 236 only, so the cause is not the summit alone. Not located.
- Scoria cones are below 6 cells at 800 km except three on 24601 (ring spacing 3.8 -> 5.4 km). The shield on 71077345
  goes 15 -> 9 gullies on its ring (4.9 -> 8.2 km).
- Frames (opened): `pair_s71077345_800_x4/x16`: the big stratocone's flank shows fewer, straighter, darker spokes,
  and the incision lowers the lower flank (the coastline and crater lake shift). `pair_s24601_arch_800_x16`: no visible
  difference. `pair_s71077345_3000_x16` (the frame lands on an orogen): no visible difference. `pair_s71077345_800_fit`:
  no visible difference at fit.

Verdict: built, measured, **left off in the app**; the owner's call (`OUTSTANDING_WORK.md`).

## Item 4: the radius floor (measured only)

`FLOOR` lines in the log. At 40 075 km (19.57 km a cell) every scoria cone of 71077345 (15) stands at the cinder law's
2.5-cell floor, 48.9 km radius, H/W 0.009; every stratocone (4) and the shield at the stamp's 2-cell floor, 39.1 km,
H/W 0.045; edifice footprint 0.02 % of land. At 3 000 km all 13 scoria cones sit at their floor (3.66 km) and nothing
at 2 cells; at 800 km 2-6 scoria cones per world sit at their floor (0.98 km) and nothing at 2 cells. The options are
in `OUTSTANDING_WORK.md`.

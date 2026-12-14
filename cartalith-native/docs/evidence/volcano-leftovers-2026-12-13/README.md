# Volcano leftovers (2026-12-13)

The `OUTSTANDING_WORK.md` row "Volcano leftovers: supervolcano caldera lake an exact ellipse at x4; maars rare from site
refusals", built before the refactor because it changes generated output (Ruling KG). Two hidden §7p switches, on in
`params::defaults`, off in `WorldParams::defaults` and for a save without the key:

- `volc.super_scalloped_rim` -- `cartalith_terrain::volcano_kinds::stamp_supervolcano(.., scalloped)` and `rim_push`;
- `volc.maar_water_sites` -- `volcano_kinds::late_kinds` with `LateKinds::maar_water`, `nearest_water`.

## Measured

Census: `crates/cartalith-civ/tests/civ_it/volcano_cx_bars.rs` `volcano_leftovers_census` (`LEFT_ARMS=pre_left,app`, release,
six census worlds at 2048 x 1311 over 800 km; `pre_left` is the app with both switches off). Raw output:
`census_pre_left_vs_app.txt`.

### Maars, placed against refused

Per world: scoria cones, maars placed, and cones refused by the last site's reason (`site` = edge, sea, river, other
summit), `pre_left` -> `app`:

| world | cones | maars | refused site | refused dry | refused steep |
|---|---|---|---|---|---|
| 71077345 | 14 | 1 -> 3 | 8 -> 10 | 1 -> 1 | 4 -> 0 |
| 24601 archipelago | 17 | 0 -> 0 | 17 -> 17 | 0 -> 0 | 0 -> 0 |
| 314159 | 11 | 0 -> 2 | 2 -> 1 | 2 -> 0 | 7 -> 8 |
| 483920 | 14 | 0 -> 1 | 8 -> 8 | 1 -> 1 | 5 -> 4 |
| 246371 | 12 | 0 -> 3 | 8 -> 5 | 3 -> 1 | 1 -> 3 |
| 8 Hawaii-like | 14 | 0 -> 0 | 14 -> 14 | 0 -> 0 | 0 -> 0 |
| **all** | **82** | **1 -> 9** | 57 -> 55 | 7 -> 3 | 17 -> 15 |

Every refused **site** by reason (`MaarRefusal`), summed over the six worlds, before (8 sites a cone) and after (48 a
cone): centre at sea 346 -> 2 103, steep 139 -> 891, other summit 87 -> 499, dry 44 -> 205, sea in crater 18 -> 92,
river in crater 14 -> 92, edge 2 -> 22. Before the change the eight bearings at one hashed radius decided: most cones
refused on their first eight sites (sea, a slope, a summit) though admissible ground lay a bearing or a radius away.
After it, the refusals that remain are the setting's own: the archipelago's and the Hawaii-like world's scoria cones sit
on small islands (every site's centre at sea), and the rest of the refused cones stand on a parent edifice's flank (steep,
or inside its summit zone). The maar share of monogenetic vents is 9 of 91 (10 %); the West Eifel's is 27 % of 250
Quaternary centres (Büchel 1993, abstract as indexed by Springer, full text not read), on a field chosen for its maars.

### The caldera lake

`caldera_lake_outline` (same file): the lake within 1.1 caldera radii of the supervolcano row, the moment-fitted ellipse
of equal area, the symmetric difference over the lake area, and the boundary length over that ellipse's perimeter
(against 4/pi for a staircase). Only 246371 holds a rule-placed supervolcano with a lake; on the other worlds the forced
measurement site held no lake (24601's forced site holds a non-caldera pond, not read).

| 246371 | lake cells | sym diff / area | boundary / ellipse perimeter |
|---|---|---|---|
| before (`pre_left`) | 11 267 | 0.034 (a rasterised ellipse) | 1.268 |
| after (`app`) | 12 483 | 0.098 | 1.366 |

The third printed measure (RMS `|q-1|` of the boundary cells, 0.227 -> 0.258) is dominated by the two resurgent-dome
islands' shores and says nothing about the outer shore; it is not used.

## Frames (looked at)

`frames/`, before (`pre_left`) left, after right, Satellite relief at the Quality tier
(`cartalith-godot/tests/volcano_appearance.rs` `volcano_census`, `VA_BEFORE=pre_left`). Every frame of the run was
opened, including x64 (not kept, to keep this folder small):

- `*_x1_*` (all six): identical outside the volcanic features -- coasts, rivers, lakes and colours unchanged; the
  246371 and 314159 calderas change outline.
- `s246371_classic_supervolcano_x4/x16`: the caldera lake's shore is scalloped (embayments on the NE and SE shores, a
  promontory between) and rough, where it was an exact ellipse. The two resurgent-dome islands are still circles
  (unchanged; not in the row).
- `s314159_classic_supervolcano_x4/x16`: the dry caldera's wall follows the same scalloped rim.
- `*_maar_x4/x16`: new maars beside cones near a river or the shore (246371: one with a lake, one dry; 314159: one
  dry crater by the river). 246371's maar frame also shows a stream east of the cones that the before frame lacks:
  drainage near the supervolcano re-routes because the scalloped rim moves the caldera wall before erosion runs (the
  supervolcano is stamped before erosion). No other river moved on any frame.

## Mutants

`tools/mut.py` (exact replace, occurs-once, restore in `finally`, hash-checked). 17 mutants, 17 killed: the first pass
(`mutants_first_pass.txt`) left `no_rough` and `rank_farthest` alive; `the_rim_roughness_pulls_in_as_well_as_out` and
the wet-ground assertion in `a_maar_is_sited_by_water_and_dry_ground_stays_dry` kill them.

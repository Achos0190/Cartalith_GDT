# Ruling LA (an): what the causal belts (CB-9) do to lakes and frozen land (2026-12-20)

Owner Ruling LA (an), widened the same day: *"This is a rather dramatic drop in lakes. That requires proper investigation."*
Input: `../kw-d-heights-2026-12-20/README.md`. CB-9 = `tect.belt_causal` + `belt_sheets` + `belt_rock`, folds on, Earth-like.

Harness: `peak_refit_harness.rs` `measure_cb9_belt_effects` (`CBX` rows: lake cells and 4-connected lakes, frozen land,
land over 3 000 m with its latitude and frozen share, and what became of the first arm's lake cells). Arms are
`measure_frozen_ki`'s (`off` no remap, `kq` the app's remap). Ablations ran on temporary engine hooks, kept as
`ablation_hooks.patch` and not in the tree: `NOLEVEL` (skip the substrate's `level_land` under `belt_causal`), `NOCB8`
(skip CB-8's erosion), `NOD13` (no inland hollows in CB-8), `NOUP` (CB-8's implicit step never raises a cell),
`NOFILLOWN` (CB-6's `fill_own` fills no basin), `JOINBASIN` (the fix below, switchable). Raw rows: `rows_384.txt`,
`rows_2048.txt`. Frames (`frames/`): one pixel a cell at 384, 2 048-cell grids shrunk to 1 024 px; lakes cyan, frozen
land white.

## 1. 71077345 at 800 km: 445 lake cells to none

**Cause, two parts.**
- **The belt's own terrain** (384 and 2 048). `off/earth/causal` alone has none of the 445 cells (they are land, 580 m
  higher); CB-8 (`NOCB8` 1 cell), its hollows (`NOD13` 1), its pit-raising step (`NOUP` 1) and CB-6's basin fill
  (`NOFILLOWN` 8) are not it. The frames say why: with the belts off the lakes sit in a plain dammed by the old stamped
  coastal range, a ridge one or two cells wide along 600 km of coast (`71077345_800_384_off_earth.png`,
  `71077345_800_2048_kq_earth.png`). The causal belt draws a broad range instead, and the plain behind it drains to the
  sea through river valleys (`..._kq_earth_cb9.png`). At 2 048 cells: 12 842 lake cells belts off, 3 823 with the belts,
  both unlevelled.
- **The substrate levelling, at the app's grid.** At 2 048 cells the levelling under `belt_causal` took 3 823 lake cells
  to 701 (`NOLEVEL`: 3 819). The lakes lost are upland hollows whose rim is the belt's envelope
  (`71077345_800_2048_off_earth_cb9.png`, the lake below the snow): the levelling runs on the ground before the
  envelope joins (CB-3), Ruling II's basin rule reads the ground's basins, and these are no basin of the ground.

**Realism.** The old lakes needed a knife-edge dam no collisional belt has (real belts are tens to hundreds of km wide,
`MOUNTAIN_BELT_REALISM_STUDY.md`); a plain behind a broad coastal belt draining to the sea is the ordinary Earth case.
Losing those is right. Losing the hollows within the belt is not: intermontane and piggyback basins keep lakes on Earth
(Ohrid, Titicaca, the Tibetan lakes).

**Built (the second part):** the substrate levelling reads Ruling II's basins on the ground **with the envelope joined**
(`hypsometry::remap_land_heights_on`, `level_land`'s `basin_ref`; only the substrate's call passes one, so every world
without `belt_causal` is bit for bit as before). First build (`ee86f99b`): 71077345 at 800 km, 2 048 cells, 701 to
4 124 lake cells, median 833 to 839 m, frozen land 6.64 to 6.73 % (`71077345_800_2048_kq_earth_cb9_fixed.png`).

**Corrected the same day (its verifier):** that build did not keep the joined basin's depth. It took the reference's
depth `d`, which already holds the envelope's step `de` between the overflow point and the floor, and remapped the floor
as `curve(u + d) - d` while the overflow point's ground went to `curve(u + d - de)`, so with the envelope joined again a
basin ended about `(1 - slope) de` deeper on the lowland (shallower where the curve is steeper than 1). On 71077345 its
4 124 cells were mostly new lakes: 1 252 of the 3 823 unlevelled lake cells stayed lake. Now each basin cell is remapped
against its overflow point's ground (`spill_pour_and_basin_weight` carries the overflow point through the
Priority-Flood): the floor goes its ground depth under where the curve puts that point, so the joined basin keeps its
depth exactly for an additive join. Rows `rows_overflow_fix_2048.txt`, `rows_overflow_fix_384.txt` (first arm
`off/earth/cb9`, unlevelled):

- 71077345 at 800 km, 2 048 cells: **3 110 lake cells in 20 lakes; 1 326 of the 3 823 unlevelled lake cells stay lake**
  (the rest are land, a mean 524 m lower), median 827 m, frozen land 6.64 %. So the fix keeps a few more of the old
  lakes than the first build and makes fewer new ones, but most of the 3 823 are still lost; why is traced in section 4 (2026-12-21).
- The nine worlds at 384 cells: within 2 lake cells and one lake of the first build on each world (300125 671 to 669
  cells, 15 to 14 lakes; 71077345 at 800 km 1 to 2 lakes; the rest unchanged; 3 365 cells, 85 lakes in all), medians
  441-903 m (KM O2's 224-1 006 m), frozen land within 0.04 point of the first build (Ruling KI's limit untouched).

Tests: `hypsometry::tests::a_basin_of_the_reference_keeps_its_depth` (no step, the basins read on the reference;
mutant: basins read on `field`), `an_envelope_step_at_the_overflow_is_not_counted_twice` (steps of 100 and 300 m, with
and without Ruling IL and KI; the first build's depth reads 140 to 166 m and 340 to 365 m; mutants red alone), and
`cartalith-engine`'s `the_substrate_levelling_keeps_the_basins_the_envelope_rims` (the call site: 715 against 581
lake-deep cells at 256 cells; mutant `substrate_basin_ref(None)` red).

## 2. 4242 at 1 600 km: frozen land 7.9 % to 1.0 %

**Cause: the substrate levelling of a belt that stands at about 20 degrees.** `kq + cb9` 1.01 %, `NOLEVEL` 6.58 %; CB-8
does not explain it (`NOCB8` 3.09 %). The belt's land over 3 000 m is 5.1 % of land at a mean 3 660 m and latitude 21.7,
20 % of it frozen; belts off it was 11.1 % of land at a mean 5 020 m, 72 % frozen.

**It does not hold at the app's grid.** At 2 048 cells frozen land goes **up** with the belts: 1.70 % (belts off, `kq`)
to 2.29 % (`kq + cb9`); land over 3 000 m 3.4 % to 4.6 %, half of it frozen
(`4242_1600_2048_kq_earth*.png`: one long snow crest in place of the stamped ridge's).

**Realism: the new state is right; nothing built.** At 15-25 degrees Earth's mean-annual 0 C level stands at about
4.5-5 km (the Altiplano near 3.8 km at 15-20 S is not frozen), and a few per cent of land over 3 000 m is Earth's
order. A belt-world with 11 % of its land at a mean 5 km is the outlier.

## 3. The general lake loss under CB-9 (owner's widening)

**Cause: the substrate levelling, and nothing after it.** `NOLEVEL` restores 98-100 % of the unlevelled arm's lakes on
every world (384 cells: 42 180 vs 118, 1 36/37, 300125 817/820, 31337 2 730/2 733, 12 661/662, 4242 at 800 km 62/65).
No later pass does (`noero`, `nocarveriv`, `novelo`, `nohill`, `nobasin`, `nointeg`, `noglac`, `nocoast` on 42 and
31337), and neither does CB-8. The fix above changes these 384-cell worlds by at most 13 cells (table): their lakes
are not basins when the ground is levelled; they form later, in relief the levelling lowered (42's lost cells end
60 m lower as land). It is Ruling II's lowland effect, the one the belts-off worlds already have, and CB-9 has less of it:

| seed, km (384 cells) | lakes / cells, belts off, `kq` (ships today) | `off + cb9` | `kq + cb9` | `kq + cb9`, fixed |
|---|---|---|---|---|
| 42, 3 200 | 4 / 128 | 8 / 118 | 7 / 75 | 7 / 75 |
| 1, 3 200 | 4 / 15 | 6 / 37 | 7 / 27 | 7 / 27 |
| 300125, 3 200 | 12 / 754 | 20 / 820 | 15 / 671 | 15 / 671 |
| 31337, 3 200 | 6 / 673 | 8 / 2 733 | 12 / 1 786 | 12 / 1 799 |
| 12, 3 200 | 25 / 402 | 23 / 662 | 26 / 602 | 26 / 602 |
| 4242, 800 | 7 / 78 | 14 / 65 | 9 / 49 | 10 / 46 |
| 4242, 1 600 | 29 / 455 | 14 / 159 | 8 / 145 | 7 / 144 |
| 71077345, 800 | 5 / 449 | 0 / 0 | 1 / 1 | 1 / 3 |
| 71077345, 1 600 | 0 / 0 | 1 / 1 | 0 / 0 | 0 / 0 |
| **all nine** | **92 / 2 954** | | **85 / 3 356** | **85 / 3 368** |

The levelling keeps 64-100 % of the belt worlds' lake cells; belts off it keeps 38-99 % (31337 673 of 1 777, 12 402 of
636). Medians with the fix stay in KM O2's 224-1 006 m (442-903 m); frozen land moves by at most 0.11 point.

At 2 048 cells (the app): 4242 at 1 600 km 441 lakes / 23 326 cells belts off, 293 / 17 188 with CB-9 (291 / 17 190
fixed), 2.1 % of land; the lakes lost are small ones on the flanks of the old stamped range. (Corrected 2026-12-20 by its
verifier: this line also named "a channel through it" as a lost lake; in `4242_1600_2048_kq_earth.png` that channel is
drawn in ocean colour, sea and not lake, so it is not among the lake cells lost.)

**Realism of the density.** CB-9's worlds hold lakes on 0.1-6.4 % of land at 384 cells, 0.5-2.1 % on the two 2 048-cell
worlds once fixed. Earth's lakes of 10 ha and more cover about 1.8 % of land (HydroLAKES, Messager et al. 2016), most of
them in once-glaciated land, which the engine does not make. In range; no further fix.

**Left for the owner (not built):** CB-6's `fill_own` grades every basin the belt owns to drain (study section 11.10;
Rulings KS, KX, KZ). Without it 42 at 3 200 km has 207 lake cells with CB-9, not 75; 71077345 at 2 048 cells 897, not
701. On Earth arid intermontane basins keep endorheic lakes (the Altiplano, Tibet, Iran). Keeping them where the climate
is dry would be a CB-6 change and is the owner's call.

## 4. Where 71077345's lost lakes go (Part B, 2026-12-21)

Question (owner, Ruling LA (an)): with `75d5ef06`'s fix, 71077345 at 800 km on 2 048 cells keeps 1 326 of its 3 823
unlevelled lake cells; where do the other 2 497 go? Traced stage by stage on temporary engine hooks (kept as
`lake_trace_hooks.patch`, not in the tree; raw rows `rows_lake_trace_2048.txt`). Arms `off/earth/cb9` (unlevelled) and
`kq/earth/cb9` (the app's). "Deep" = pooled deeper than `LAKE_DEPTH` (0.004 of the field, 93 m on this world) under a
4-connected Priority-Flood.

**The levelling keeps the basins.** 2 246 of the 2 497 lost cells lie in a basin of the unlevelled joined surface,
2 219 of them in one: an upland basin of 77 852 cells, sill 2 039 m, up to 727 m deep. Right after the levelling the
lost cells are deep in both arms alike (87 % and 87 %), 237 m against 224 m mean depth, while their ground drops from
1 637 m to 978 m. So the fix does what it says; the basin the reference sees survives the levelling with its depth.

**The later passes decide which hollows hold water, in both arms.** Deep land cells over the whole map:

| stage | unlevelled | levelled |
|---|---|---|
| joined surface, before / after the levelling | 74 697 / 74 697 | 74 697 / 62 708 |
| CB-6 (`fill_own`, folds) | 65 123 | 57 833 |
| CB-8 (relief stage) | **8 770** | **9 157** |
| after volcanism | 9 380 | 9 465 |
| after the carve block | 5 976 | 5 661 |
| before / after the late breach | 5 842 / **2 588** | 5 651 / **2 457** |

CB-8 drains about 87 % of the basin cells in both arms and the late breach (`breach_belt_pits`, notch cap 50 m, under
the 93 m lake depth) halves what is left, so the final field holds only 5 % fewer deep cells levelled than unlevelled.
Which hollows survive differs: CB-8's `rise` is read off the levelled ground, so it cuts a different relief. The lost
cells are 88 % deep after CB-8 unlevelled and 63 % levelled; the 1 784 new lake cells are 15 % and 82 %. Every one of
the 1 387 lost cells still deep at the breach had its overflow point inside the breach mask, and the breach drained all
of them (none is deep on the final field). In the big basin, lake cells go from 3 082 to 2 433: the lakes move within
it rather than vanish.

**The lake balance magnifies the difference, and temperature does not cause it.** Before the balance (rain gate) the
arms have 1 387 and 1 170 lake cells (19 and 21 lakes); Ruling JN's inflow fill grows them to 3 823 and 3 110 (26 and
20 lakes). Swapping the arms' temperature fields changes 0 and 3 cells, although the lost cells are 3.6 C warmer
levelled. What differs is the pools' shape and inflow after CB-8 and the breach.

**Answer.** It is not the remap itself and not the protection: the levelling keeps the reference's basins (the
16 % drop in deep cells across the levelling, 74 697 to 62 708, is not traced to a rule here and does not carry through,
since CB-8 leaves the levelled arm more deep cells than the unlevelled one). The loss is the later passes, CB-8 and the
late breach, acting on the lowered relief: they keep a different, slightly smaller set of hollows. The overlap count
(1 326 of 3 823) overstates the loss; the net is 3 823 to 3 110 lake cells (-19 %), 26 to 20 lakes. Keeping basin
depth fully in the levelling (keep share 1 for belt basins) cannot recover it: depth is already kept, and CB-8 resets
both arms to about 9 000 deep cells. No small fix; nothing built.

**Options for the owner.** (a) Accept: this world loses a fifth of its lake area to which hollows the erosion and the
breach keep, not to the levelling; (b) under Ruling LA (aq), after the refactor: leave belt-interior hollows deeper
than the lake depth out of the late breach's mask (every lost cell here was drained by it) and out of CB-8's
drainage, a pipeline change across shared passes.

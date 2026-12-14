# Ruling KI: frozen land held near Ruling II's (2026-12-13/14)

Owner Ruling KI (2026-12-13), the climate item, "Fix before refactor". The `OUTSTANDING_WORK.md` row "Climate and
heights, what is left" carried two items:

- **(b)** at 800-2 400 km all frozen land sat 19-33 % above Ruling II's level against the owner's guide of about 15 %
  (the 3 km band at or under II's);
- **(d)** seed 83744 kept a 20 % lake loss (cause not measured) and the belt skirt's 95th-percentile slope did not fall.

Ruling IN item 1 keeps the climate model as it is, so the fix is on the height side only.

## 1. Cause (b): Ruling IL's lift, by the lapse rate alone

`GAIN` rows (`rows/final_classic.txt`): for every cell frozen in an arm and not in Ruling II's world, the harness
compares the two worlds' height `dh` and temperature `dT` and the lapse rate times `dh`.

- **100 % of the newly frozen cells are explained by the lapse rate alone** in every arm, every seed and every width.
  `T = t_sea(lat) - lapse * h`; the sea temperature is unchanged (21.06 C in every arm).
- Under IL the gained cells stand 302-591 m higher at 800 km, 384-729 m at 1 200 km and 516-909 m at 2 400 km
  (per-seed means). They are foothills and belt skirts at 500 m-2 km in II's world (`h_ii` bands), 22-84 % of them
  in the belt skirt.
- The lift grows with the width because IL keeps `k = 0.25` of `u - remap(u)`, and the remap lowers wider worlds'
  uplands further (their off-world medians: 2.2 / 2.5 / 2.9 km).

So the cause is the size of IL's lift on high, unprotected land, not the climate model.

## 2. The fix: the lift through a knee (`ki_lift_knee`, `KI_LIFT_CAP_M` = 575 m)

`cartalith_terrain::hypsometry::remap_land_heights` takes `lift_cap_m: Option<f64>`:

- `None` keeps Ruling IL's `k u + (1 - k) r` expression for expression (control flow, not a neutral value);
- `Some(c)` gives `r + ki_lift_knee(k (u - r), c)`, with `ki_lift_knee(l, c) = l / (1 + (l/c)^4)^(1/4)`.

The knee keeps a 50 m lift at 99.99 % and a lift of `c` at 84 %, and never reaches `c`. It is strictly increasing, so
heights keep their order. It is computed with multiplies and two square roots (no libm). The switch is
`WorldParams::hypsometry_ki` (hidden, §7p): on in `params::defaults`, off in `WorldParams::defaults` and for a save
without the key.

### The sweep (`rows/sw1_*.txt`, `rows/sw2_*.txt`, `summary_sweep.txt`; hook in `sweep_hook.txt`, never committed)

Frozen land above II's, five seeds, 800 / 1 200 / 2 400 km:

| candidate | 800 | 1 200 | 2 400 | spread |
|---|---|---|---|---|
| IL as shipped | +18.4 | +23.4 | +33.0 | grows with width |
| IL share 0.20 | +12.9 | +15.8 | +22.2 | grows |
| IL share 0.15 | +8.8 | +10.5 | +13.4 | grows |
| hard cap 450 m | +13.6 | +13.4 | +12.2 | flat, kinked |
| tanh cap 300 / 450 / 600 m | +8.1 / +10.8 / +13.0 | +8.4 / +11.4 / +13.8 | +7.1 / +10.9 / +14.5 | flat |
| p2 knee 600 m | +11.9 | +12.5 | +12.9 | flat |
| p4 knee 400 / 500 / 650 m | +11.0 / +13.1 / +15.3 | +11.2 / +13.3 / +16.4 | +10.0 / +13.0 / +17.7 | flat |
| **p4 knee 575 m (shipped)** | **+14.3** | **+15.0** | **+15.3** | flat |

A smaller share alone keeps the spread with width. A cap flattens it. p4 keeps small lifts almost whole, as a hard cap
would, without its kink. 575 m was interpolated between 500 and 650 and then measured.

## 3. Results, Classic worlds (`rows/final_classic.txt`, `summary_classic.txt`)

Five seeds (483920, 912345, 246371, 83744, 51203), 384 cells wide, CPU, on the tree rebased onto `b1d3a714`. Seed
means:

| | width | frozen land % | vs II | per seed | frozen at 3 km+ % | lowland T (C) | median land (m) | land % |
|---|---|---|---|---|---|---|---|---|
| off | 800 | 20.74 | +120 % | | 51.3 | 11.05 | 2 175 | 73.09 |
| II | 800 | 9.41 | | | 69.5 | 20.13 | 427 | 73.04 |
| IL | 800 | 11.15 | +18.4 % | +4..+41 | 68.7 | 17.86 | 904 | 73.08 |
| **KI** | 800 | **10.76** | **+14.3 %** | +4..+28 | 68.7 | 18.17 | 817 | 73.08 |
| II | 1 200 | 10.30 | | | 73.3 | 20.02 | 417 | 72.96 |
| IL | 1 200 | 12.71 | +23.4 % | +5..+53 | 72.0 | 17.30 | 1 004 | 72.99 |
| **KI** | 1 200 | **11.84** | **+15.0 %** | +4..+30 | 72.1 | 17.83 | 861 | 72.99 |
| II | 2 400 | 10.50 | | | 77.7 | 19.91 | 416 | 72.94 |
| IL | 2 400 | 13.97 | +33.0 % | +6..+72 | 75.9 | 16.55 | 1 129 | 72.98 |
| **KI** | 2 400 | **12.11** | **+15.3 %** | +4..+33 | 76.3 | 17.46 | 908 | 72.97 |

- Land share: KI equals IL to two decimals; every remap arm is within 0.07 points of the switch-off world (the remap
  holds the coast; the later passes move a few cells). The sea's temperature does not move.
- Frozen land at and above 3 km stays at or under II's.
- Desert and savanna stay 90-95 % of the way from IJ's world to II's (IL 78-94 %).
- **The median land falls to 0.82-0.91 km**, under the 0.9-1.1 km accepted with Ruling IL at 800 and 1 200 km. Bounding
  the lift lowers the uplands; that is the fix, not a side effect. It is the owner's to weigh.

Hypsometry, land share by band (seed means, %):

| width | arm | 0-250 | 250-500 | 500-1 000 | 1 000-1 500 | 1 500-2 000 | 2 000-3 000 | 3 000+ |
|---|---|---|---|---|---|---|---|---|
| 800 | off | 8.8 | 5.4 | 7.9 | 7.8 | 13.0 | 31.9 | 25.3 |
| 800 | II | 37.4 | 15.8 | 14.6 | 9.9 | 6.0 | 6.3 | 9.8 |
| 800 | IL | 13.8 | 9.8 | 30.2 | 18.5 | 9.1 | 8.4 | 10.2 |
| 800 | KI | 13.9 | 11.4 | 33.4 | 14.4 | 8.5 | 8.1 | 10.2 |
| 1 200 | IL | 13.6 | 6.8 | 27.6 | 22.4 | 10.0 | 8.4 | 11.2 |
| 1 200 | KI | 13.6 | 7.5 | 36.3 | 15.0 | 8.7 | 7.7 | 11.2 |
| 2 400 | IL | 13.9 | 6.1 | 22.1 | 25.8 | 11.8 | 8.8 | 11.4 |
| 2 400 | KI | 14.0 | 6.6 | 35.8 | 17.8 | 7.5 | 7.0 | 11.2 |

KI keeps IL's lowland (0-250 m) and its high ground (3 km+). It moves the 1-2 km band down into 500 m-1 km.

The off, II and IL rows (45) and IL's GAIN rows (15) on this tree are identical, at every printed figure, to the same
rows run on `0827740c` before the rebase. Columns added since were stripped before the comparison.

## 4. Belts: off, and at main's state (`rows/final_earth.txt`, `rows/final_earth_nobelt.txt`)

The Earth-like archetype (World Structure, a planet frame) is the only place `tect.belt_zones` (Ruling KF) reaches.
Five seeds, 800 / 1 200 / 2 400 / 3 200 km, frozen land against II's:

| belts | arm | 800 | 1 200 | 2 400 | 3 200 |
|---|---|---|---|---|---|
| main's state | off | +2.1 | +6.8 | +10.0 | +3.5 |
| main's state | IL | +0.0 | +1.3 | +1.5 | +0.1 |
| main's state | **KI** | +0.0 | +1.3 | +1.5 | +0.1 |
| off | IL | +0.0 | +1.4 | +2.1 | +1.9 |
| off | **KI** | +0.0 | +1.4 | +2.1 | +1.9 |

- On these worlds IL's lifts are mostly under the knee, so KI equals IL within 2 m of median land: 447 / 511 / 704 /
  715 m with belts at main's state against IL's 447 / 512 / 706 / 716.
- KI does not move KF's B13 land median at 3 200 km.
- The belts change every arm's rows (the belts-on and belts-off row hashes differ in every arm), and KI's relation to
  IL is the same in both.

## 5. (d): the lakes and the skirt

### Seed 83744's 20 % loss was Ruling II's, and is gone under IL and KI

Lake cells, 800 / 1 200 / 2 400 km:

| arm | lake cells | of the switch-off world's |
|---|---|---|
| off | 3 878 / 3 818 / 3 799 | |
| II | 3 192 / 3 063 / 3 053 | 0.82 / 0.80 / 0.80 |
| IL (main) | 4 094 / 4 053 / 4 017 | 1.06 |
| **KI** | 4 105 / 4 067 / 4 044 | 1.06-1.07 |

Under II, the cells pooled above the sea deeper than `LAKE_DEPTH` fall from 2 392 to 342 (2 454 to 192 and 2 537 to
168). Below-sea lakes hold (2 863 to 2 900). The water balance dries 22 % of off's lakes and about none of II's.

No single later stage restores II's pooled cells. Each of these was ablated, in both arms (`rows/lakes_*.txt`):

- glacial erosion, the lake water balance, the river carve, the rock carve, karst, integrated drainage, basin routing;
- the velocity, hillslope and coastal passes (identical rows: those passes are off in the app);
- impact craters, volcanoes, the caldera / supervolcano / maar kinds;
- stream power (`stream.iters = 0`) and its deposition (`stream.deposit = 0`);
- the basin rule's floor.

The depressions are lost between the remap and the lake classifier through the passes together, not through any one
of them. That is narrowed, not pinned. IL's kept share restores them and KI keeps that.

### Seed 51203 is the world that loses lakes now (`rows/lakes_passes.txt`)

Lake cells: off 936 / 1 289 / 1 271, IL 484 / 583 / 451, KI 433 / 637 / 526.

- 98 % of the off world's lake cells are one below-sea inland basin (852 / 837 / 850 cells).
- That basin exists only with the river carve on. Off with the carve off: 58 cells below the sea, lakes
  320 / 828 / 869.
- With the carve off in both arms, II has more lakes than off (510 / 961 / 957).
- Under the remap the basin stays above the sea, deep, and rain-gated dry. The inflow fill (Ruling JN) holds part of
  it.

This is the carve's below-sea basin, made only in the higher-relief off world. It is not a remap fault.

### The belt skirt's slope (m/km, p50 / p95, Classic)

| arm | 800 | 1 200 | 2 400 |
|---|---|---|---|
| off | 34 / 204 | 29 / 152 | 15 / 85 |
| II | 49 / 210 | 46 / 179 | 32 / 113 |
| IL | 47 / 191 | 43 / 158 | 28 / 96 |
| **KI** | 48 / 192 | 44 / 160 | 30 / 98 |

The 95th percentile under every remap arm is about the switch-off world's own at 800 km (204). It is the belt's own
relief, not a wall the remap makes. A remap that keeps crests and order cannot lower it below the terrain's own.

## 6. Frames (`sheets/`, `make_sheets.py`; `ki_frames.rs`, ignored)

Two seeds (51203, the hardest-hit; 483920) at 800 / 1 200 / 2 400 km, 2048 wide, satellite look through the shipped
tile path, rivers drawn over them. Views: x1, and x4 and x16 at the coldest changed spot and at a lake. Before
(left) = KI off, after (right) = on.

All six sheets were opened, and the full-size pairs at x16:

- coasts are unchanged at x1;
- cold uplands are greener with less snow after: the target;
- lakes keep their shapes;
- rivers keep their courses, with minor reroutes at x16 (51203 800 km: one river's trace shifts; 483920 2 400 km: a
  river's path inside a lake);
- no new artefacts.

`KIF` figures (`rows/frames_kif.txt`): 51203 frozen 12.50 to 11.94, 12.41 to 10.97, 11.33 to 7.95 %; 483920 6.99 to
6.97, 6.65 to 6.59, 6.35 to 6.02 %. Lake cells move by 4.5 % or less, both ways.

## 7. Parity, saves and pins

- **Switch off = main, byte for byte.** With `hypsometry_ki` forced off in `params::defaults` (`build_kioff.py`,
  restored), these outputs equal origin/main `b1d3a714`'s:
  - FH-R2's 7 baselines pass on the old pins;
  - `g1_baseline` prints the same rows, the same EA lines (hash-equal) and the same two reds;
  - the three committed `knowledge_eval_*` fixture worlds are reproduced (`committed_fixture_worlds_equal_what_the_engine_produces_today` green).
- **Classic and parity:** `WorldParams::defaults` has the switch off, and the call site passes `None` unless both IL
  and KI are on. The JS goldens do not move.
- **A pre-existing red on main, not this change's.** `g1_0_baseline_columns` (707 / 800 km manpower, 2 rows) and
  `ea0_ecological_ordering_diagnostic` (the six sweep hashes) are red on `b1d3a714` itself (`baselines/g1_main.txt`).
  The cause is the Volcano leftovers (`757efd92`): with `volc.super_scalloped_rim` and `volc.maar_water_sites` forced
  off on `b1d3a714`, both pass (`baselines/main_volc_leftovers_off.txt`, `baselines/bisect_main.py`). That commit did not
  run these pins.
- **Re-recorded for Ruling KI** (`baselines/rerecord.py`, from the switch-on log `baselines/baselines_on.txt`):
  - FH-R2 `AT_CURRENT`: relations, belief and urban on 20 of 20 rows, the roster on none; M2, M3, M5 and M6 still pass.
  - `G1_0`: manpower on 20 of 20 rows, governments on none. The two 707 / 800 rows name both steps: before Ruling KI,
    and before the Volcano leftovers.
  - EA-0: standing (133, 14, 143) to (137, 8, 145); E > 1 113 to 104; field capped 12 to 13; industrial standing
    (249, 0, 41) to (247, 1, 42); earlyIndustrial mobilization (26, 0, 264) to (25, 0, 265); industrial mobilization
    (290, 0, 0) to (289, 1, 0); the six sweep hashes (both steps named). Ordered is still 290 of 290 on all six rows.
  - All 12 ignored baselines pass on the new pins (`baselines/baselines_rerec.txt`).
- **The knowledge fixtures** were regenerated with the switch on (`regenerate_knowledge_fixtures`). Settlements moved
  52 / 42 / 46 (were 47 / 45 / 42), and provinces, trade and rivers moved with them.

## 8. Mutants (`mutants.log`, `mutants.py`)

One named literal mutant per check, each run alone after the measurements on the tree rebased onto `13ed123a`, and
restored with a hash check. The clean tree was green on every named test set first.

- **16 of 17 are red:**
  - the knee: `q2` unsquared, one square root, no `l` guard, no `c` guard;
  - the cap at 550 and at 600 m;
  - the cap divided by `span` instead of `peak_m`;
  - the lift added to `u` instead of `r`;
  - the engine default on, and the call site never capping;
  - the app default off;
  - the key dropped from `NOT_OFFERED`, `EXCLUDED`, `JS_PATHS`, `LOADS_WHEN_ABSENT` and the bridge's restore list.
- **1 is equivalent:** dropping `p.hypsometry_il &&` at the call site. With IL off the share is 0, so the lift is 0
  and the knee returns 0, and `r + 0.0` equals IH's `0 u + 1 r` bit for bit. The guard is kept so that identity
  holds by control flow.

`mutants.log` names each mutant's failing tests.

## Files

- `rows/`: every measurement row (`KI seed` / `GAIN seed` / `KIF`). `final_*` ran on the shipped code. `sw*` ran on
  the sweep hook. `lakes_*` are the ablations on 83744 and 51203.
- `summary_*.txt`: `summ.py` over the rows.
- `final_runs.sh`, `sweep1.sh`, `sweep2.sh`: the runs.
- `build_kioff.py`, `build_nofloor.py`: the attribution builds (each restores its file in `finally`).
- `sheets/`: before/after sheets (JPEG, quality 80).
- `baselines/`: the pins' logs and scripts.

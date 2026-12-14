# Ruling KI: the river current read round the carved beds (2026-12-13)

Owner, Ruling KI (2026-12-13): *"Better reading, RR-7 after"* -- improve how the journey planner reads a river's
current round the carve-levelled beds, with no generation change (Ruling IO item 3). Built as
`JpWorld::channel_slope`'s Ruling KI rungs behind the hidden per-journey switch `civ.jp_river_reading_ki`
(`JpPlan::river_reading_ki`).

Worlds: `params::defaults()` through `fh_r2_baseline::generate_world`, 800 km, the IM seeds; the tree is origin/main
`0827740c` plus this change. Nothing is pinned; the numbers are observations. Runs are release builds of the ignored
harnesses in `cartalith-godot/src/river_leg_current_census.rs`.

## 1. Why the floor bound (the candidates, `candidates_2048.txt`)

`measure_carved_reading_ki` (seeds 483920 and 912345, 2048 x 1311, cell 0.39 km): the nearest uncarved land is 1-2
cells from a navigable channel (p10 1, p50 2, p90 2): the carve's disc reaches past the 3 x 3 neighbourhood Ruling
IO's bank rung read, so that rung saw only carved cells on about half the network and fell through to the bed's mouth
slope, which on the remapped lowlands is under the floor (a bed held about 0.7 m above the sea for tens of km).

| reading | 483920 floor km | p10 / p50 / p90 m/s | 912345 floor km | p10 / p50 / p90 m/s |
|---|---|---|---|---|
| shipped (Ruling IO) | 25.7 % | 0.01 / 0.74 / 3.72 | 31.5 % | 0.01 / 0.54 / 4.00 |
| bank in the nearest ring, out to 2 km | 6.5 % | 0.07 / 0.88 / 3.68 | 8.1 % | 0.06 / 0.78 / 4.00 |
| the same, then the bank to the mouth | 0.0 % | 0.10 / 0.99 / 3.98 | 0.0 % | 0.08 / 0.99 / 4.00 |

The ring's reach did not matter past 2 km (5 and 10 km gave identical lines), so `river_class::BANK_RING_KM` is 2 km.
A longer reach on the bed was not a candidate: IM-0's `run3_*_reach50km` / `reach100km`
(`../river-leg-current-2026-11-30/`) left 31-43 % of km level at 2048, because the bed itself is level there.

## 2. The bars (`im6_*_ki0.txt` Ruling IO's reading, `im6_*_ki1.txt` Ruling KI's)

`measure_current_model_im6` with `HT_HULLS=1`; 384: five seeds, `IM_ROUTES=30`; 2048: `IM_SEEDS=483920,912345
IM_GW=2048 IM_ROUTES=12`; `KI_READING=0|1`.

- At **384 every line is identical** with the reading on and off: one ring at 2.08 km cells is Ruling IO's 3 x 3
  neighbourhood, and the bank-to-mouth rung finds no slope where the floor still binds there (51203's 15.3 %, 83744's
  5.1 %: chains that end in a lake or sink no lower than the valley).
- At **2048** the floor share falls from 25.7 / 31.5 % to 0.0 / 0.0 % (1 km each) and B4's p50 rises from 0.74 / 0.54
  to 0.99 / 0.99 m/s; the p10 from 0.01 to 0.10 / 0.08.
- The off column today is not Ruling IO's 2026-11-30 figure (0.51 / 0.35 m/s, 30.9 / 36.4 %): generation has moved
  since (other rulings' switches), and the harness reproduces the shipped reading on today's worlds exactly (the
  candidates' "shipped" row and `im6_2048_ki0` agree on every figure).

## 3. The planner (`HULL` lines; `grid_*_ki0|1.txt` the hull census)

The census as the 2026-12-07 follow-up ran it (`HT_HULLS=1 HT_GRID=1 HT_CARGOS=0,100,1000,4000`, five seeds, 10
routes): at 384 identical; at 2048, 9 of 119 offer-cells change their recommended hull, pooled Longship 25.2 -> 21.0 %,
Dugout 6.7 -> 10.1 %, Flatboat 25.2 -> 26.1 %, River Barge 42.9 % unchanged; the 4-person party with no cargo: Dugout
4 -> 6 of 10 offers, Flatboat 3 -> 1. In the IM-6 run one of three 2048 offers changes its leg: later stages' currents
rise (5.6 -> 12.1 km/h on one), the Keelboat's leg 0.84 -> 0.74 d, the River Barge's 0.91 -> 0.79 d, the recommendation
unchanged (Flatboat). The IM-6 offers' recommended hulls, the shares the owner accepted under Ruling KI, do not move:
at 384 Dugout 12 of 15 (80 %), Flatboat 3, Longship 0, on and off; at 2048 River Barge 2, Flatboat 1, on and off.

## 4. Generation (B10)

No generation file changes. Of the 12 ignored `fh_r2_baseline::` / `g1_baseline::` tests (release), 10 pass and
`g1_0_baseline_columns` and `ea0_ecological_ordering_diagnostic` fail; both fail with the same hashes on origin/main
`0827740c` without this change (run in a detached worktree, 2026-12-14: seed 707 rows 6 and 24 manpower hash, and the
six ag-tech sweep hashes), so their pins were moved by an earlier generation change, not by this one.

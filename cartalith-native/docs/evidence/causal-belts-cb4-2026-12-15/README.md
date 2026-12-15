# CB-4 of the causal belt pipeline: the tiers replace the stamp fallback, and an exact sea level (2026-12-15)

`MOUNTAIN_BELT_REALISM_STUDY.md` section 11.3 and 11.7's CB-4 row, owner Rulings KM O1 and KP, and the one small item
CB-3b's README section 10 left open (B13a on 31337). Everything stays behind `tect.belt_causal`, off in the app and in
the parity defaults (Ruling KM O4); the switch-off arm is bit-identical (section 3).

Arms, as in CB-3b's README: **f1** the switch off (the app: BR-2 and BR-3's belts through Ruling KF's gate); **c0** the
switch on; **w1** BR-2's zones off (the belt-free world bar B13b compares with). **CB-3b** is `5dab3feb` (the baseline
binary, built from `origin/main` and run here again on the same worlds), **CB-4** this tree.

Contents: 1 what was built; 2 a bug the exact sea level exposed; 3 the switch-off arm; 4 bars; 5 the gate-shut windows
(800 and 1 600 km); 6 section 11.6's table and section 11.8's kills; 7 frames, opened and judged; 8 tests and mutants;
9 what is left and what the verifier should read hardest; 10 reproduce.

## 1. What was built

- **The front tier** (`belt::Causal::front`, `tectonic_substrate`'s `front`, `BeltEnvelope::front`). Where Ruling
  KF's gate (`belt::belts_on`) is shut and the switch is on, the world draws the section's **fold belt and front only**:
  `causal_sections` reads each margin at `v_cm = 0`, so the peak law gives exactly `PEAK_BASE_M` (2 000 m), `section()`
  gives the narrowest core and no plateau, and the margin's bounds, culmination, ends and coast plunge are the full
  tier's. The old collision and ocean-continent stamps (scaled to the planet anchor, section 11.8's 12.7 -> 20.2 %
  frozen-land jump) are no longer drawn where the gate is shut. The gate's thresholds are unchanged and choose the tier
  (Ruling KM O1); `belts_on` stays the one function (study 11.3 names it `belt_tier`; a `bool` next to it is the
  smaller change).
- **An exact sea level, under the switch only** (`cartalith_terrain::exact_world_structure_sea_level`, the engine's
  `world_sea_level`): the midpoint of the `target`-th and `target + 1`-th smallest field values,
  `target = floor((1 - continentality) n)`, clamped to 0.05..0.95, instead of `apply_world_structure_sea_level`'s
  2 000-bin histogram, which gives the coast's whole bin to land. It replaces the reference solve at the two places the
  world's sea level is set (`early_sea` on the stamped field, the final `sea_level`); the volcano estimate and the
  orogen relief's `sea0` keep the reference solve, and the switch-off path never reaches the new function.
- **The late breach leaves a deep enclosed sea alone** (`generate_terrain_inner`'s mask, `deep_sea`): section 2.

Ponytail: one `bool`, one `v_cm` read, one selection function, one mask term. No new switch, no new constants (the
cap is `OrogenTuning::breach_max_depth_m`, 50 m).

## 2. A bug the exact sea level exposed (found, diagnosed and fixed in this lane)

The first build with the exact solve put **800 km seed 2's finished land share at 0.336** (f1 0.303; the solve itself
read 0.3000). Probe (dev profile, 1 024 x 656, seed 2, a `CB4_DBG` print at each stage, removed): the share holds at
0.300 through the flow, carve and erosion stages and rises to **0.333 across `orogen::breach_belt_pits`**, the late
breach (45 041 cells changed, 23 560 crossing from sea to land, 23 215 of them more than 1 m under the sea). The front
tier's ocean-continent margin leaves a forearc basin the arc and the continent enclose; 3.5 % of the map is sea no
edge-connected flood reaches, so the breach's mask (`belt != 0 && !open_sea`) reads it as a closed hollow and the fill
raises "a below-sea floor" one step above its neighbour: the sea turns to land. With the reference solve the basin is
shallower and the same code moved 37 cells. Fix: with a causal belt drawn, a cell more than the notch cap (50 m) under
the sea is not breach ground (`deep_sea`, `causal_drawn && field < sea - max_depth`). The hollows the mask is for (a
carved gorge floor dropping under the sea inland) are within the cap of it. Land share after: 0.3012 against 0.3009
without the switch. Test: `belt_causal_leaves_an_enclosed_sea_out_of_the_late_breach`.

## 3. The switch-off arm

`coast_detail` height digests, arms `k1` and `f1`, region800, region3200 and world40k, seeds 12345, 4242, 71077345:
**18 of 18 identical** to CB-3b's `../causal-belts-cb3b-2026-12-15/harness/id_new_coast.txt` (the final binary,
`harness/id_new_coast.txt`). The `mrb_belts` f1 arm's land shares match the baseline binary's on every world run. The
new code reads only `p.tect.belt_causal` (the `front` flag, `causal_sea.is_some()`, `causal_drawn`).

## 4. Bars (`bars/table.md`, `bars/split_*_cb4.jsonl`; f1 / CB-3b / CB-4, the five seeds in the order 12345, 31337, 4242, 810621, 71077345 unless named)

**B13a, land share against f1** (within 0.005; `cb3b_split.py`, signed, terrain land share of c0 minus f1):

| World | CB-3b | CB-4 |
|---|---|---|
| 3 200 km, five seeds | +0.0006 +**0.0081** -0.0007 -0.0028 +0.0036 (4 of 5; 31337 fails) | -0.0027 +0.0009 -0.0023 -0.0035 -0.0018 (**5 of 5**) |
| 1 600 km (31337, 4242, 71077345; gate shut) | -0.0006 +0.0003 +0.0004 | -0.0011 +0.0003 +0.0001 |
| 800 km (123456, 1, 2, 3, 4) | -0.0019 +0.0006 -0.0010 -0.0005 -0.0006 | -0.0029 +0.0004 -0.0032 -0.0035 -0.0011 |
| planet five | -0.0002 +0.0003 0.0000 0.0000 +0.0009 | -0.0003 -0.0001 -0.0010 0.0000 0.0000 |

The exact solve is the cure: 31337 +0.0081 -> +0.0009. The residual -0.002 to -0.0035 at 3 200 km and 800 km is every
seed's land share landing a hair under f1's 0.303 (the reference's bin gives the coast to land), inside the band.

**B13b, land with no belt against the belt-free world** (within 15 %): 3 200 km 4 of 5 (-3.8, -7.2, -2.4, **+23.7**,
-8.9 %; 810621's is the planet anchor, Ruling KP (a), as CB-3b's +25 %; CB-3b's others -2.9, -6.7, +0.5, -7.0 %); planet 5 of 5 (within 2 %); 1 600 km 3 of 3
(+5.9, +0.1, -7.2 %); **800 km 3 of 5** (123456 **+65.7 %** the anchor, as CB-3b's +67 %; seed 1 **-17.0 %**; seeds 2, 3,
4 -1.9, +7.5, +7.5 %). Seed 1 reads a plains median of 172 m against 207 m over the few cells the front belt leaves
(`E` covers 0.89 of its land).

**Everything else, 3 200 km and the planet**: as CB-3b to the digit or within rounding (B1, B2-B5, B6, B7, B10, B11,
closed basins, CB-S1, CB-S2, coast D). Gate-open windows draw what CB-3b drew; only the sea moved. B7 77 m/km pooled at
3 200 km (113 at 800 km), B6 and B7's pass counts unchanged (B7 0 of 3 at 3 200 km, 4 of 5 on the planet), B10 above
2 km 4 of 5 and above 4 km 5 of 5 on the planet, B11 2 of 5 (the largest bodies 6.3, 3.4, 1.3, 12.3, 8.5 M km^2), B1 1
of 5 at 3 200 km (Ruling KN's), coast D 5 of 5 at 3 200 km (1.144-1.238) and 3 of 5 on the planet (as f1 and CB-3b).

**Front-tier windows (new here; CB-3b drew stamps, so the belt bars read nothing)**, CB-4 only:

| Bar | 800 km (123456 full; 1, 2, 3, 4 front) | 1 600 km (31337, 4242, 71077345) |
|---|---|---|
| CB-S2 crest over summits, finished (0.5-0.7) | 0.51 0.62 0.82 0.59 0.60 (4 of 5) | 0.50 0.51 0.80 (2 of 3) |
| CB-S2 on `E` alone | 0.67 0.62 0.82 0.51 0.72 (3 of 5) | 0.53 0.53 0.63 (3 of 3) |
| CB-S1 section width (150-300 km) | 191 97 0 77 189 (2 of 5) | 79 173 141 (1 of 3) |
| B2 crests per 50 km (3-6) | 4 1 9 4 5 (3 of 5) | 3 4 4 (3 of 3) |
| B3 ridge p90 (35-70 km) | 58 49 20 18 14 (2 of 5) | 35 43 76 (1 of 3) |
| B4 ridge ends per 100 km (6-12) | 8.0 9.6 15.8 22.0 20.0 (2 of 5) | 13.8 10.0 6.3 (2 of 3) |
| B5 crest spacing (5-12 km) | 8.4 8.6 2.7 5.9 7.4 (4 of 5) | 5.9 8.6 9.4 (3 of 3) |
| B1 fold coherence (0.10-0.45) | 0.30 0.49 0.49 0.52 0.42 (2 of 5) | 0.30 0.42 0.63 (2 of 3) |
| closed basins over 25 km^2 in the belt | 2 0 0 1 0 | 0 5 1 |
| coast D (1.01-1.27) | 1.148 1.100 1.120 1.107 1.160 (5 of 5) | 1.144 1.182 1.091 (3 of 3) |
| land median (m; f1 / CB-4) | 508 -> 811, 495 -> 797, 431 -> 778, 449 -> 514, 432 -> 512 | 601 -> 728, 548 -> 621, 512 -> 848 |
| `E`'s share of land (B13c reads 20 % or more) | 0.68 0.89 0.73 0.31 0.56 | 0.42 0.31 0.62 |

B6 and B7 read nothing on a front window (no collision margin is read from a front section). On the three 800 km
seeds where the section is a tight 20-50 km ridge (2, 3, 4) B3's p90 is 14-20 km and B4's ridge ends 16-22 per 100 km:
a short-ridged, choppy front belt, not the 35-70 km ridges of a full belt. The front belt is not "inside Ruling KF's
third" of the window on seed 1 (`E` covers 0.89 of its land).

## 5. The gate-shut windows

Seeds screened with the baseline binary's f1 arm (`MRB_ARMS=f1`, the gate's own log line): **800 km: 123456 open
(collision margin 532 km, belt 0.30 of the window); 1, 2, 3, 4, 5 shut** (312 km / 0.54, 47 / 0.58, 392 / 0.84, 400 /
0.37, 0); **1 600 km: 12345 and 810621 open; 31337, 4242, 71077345 shut**. So 123456 at 800 km draws the full tier
(its f1, CB-3b and CB-4 frames agree to the exact sea level), and the front tier is measured on 800 km 1, 2, 3, 4 and
1 600 km 31337, 4242, 71077345.

Terrain land share and land median (m), f1 / CB-3b / CB-4:

| 800 km seed | land share | land median |
|---|---|---|
| 123456 (full) | 0.304 / 0.302 / 0.301 | 508 / 814 / 811 |
| 1 | 0.300 / 0.301 / 0.301 | 495 / 564 / 795 |
| 2 | 0.303 / 0.302 / 0.300 | 431 / 483 / 778 |
| 3 | 0.305 / 0.305 / 0.302 | 449 / 505 / 514 |
| 4 | 0.303 / 0.302 / 0.301 | 432 / 470 / 512 |

The front tier **raises the land median by 280-350 m on seeds 1 and 2** (over CB-3b) and by 80 m on seeds 3 and 4: the
plateau-less belt is a broad low crest at about 1.2-2 km standing over most of the window's land.

## 6. Section 11.6's table on the `ki` arm and section 11.8's kills (`harness/ki_cb4.log`, `bars/table_11_6.md`)

`measure_frozen_ki`, the five Ruling KI seeds, the switch-on arms of this tree against CB-3's switch-off arms. Frozen
land, `ki` arm, median (min..max) over the five seeds:

| Width | f1 | CB-3b | CB-4 | land median f1 / CB-3b / CB-4 (m) |
|---|---|---|---|---|
| 800 km | 12.7 (7.3..18.4) | 20.2 (15.2..24.3) | **8.3 (4.3..20.9)** | 504 / 602 / 908 |
| 1 200 km | 9.0 | 17.3 | 9.8 (1.5..13.9) | 541 / 655 / 729 |
| 2 400 km | 16.8 | 14.2 | 7.9 (3.2..14.1) | 560 / 565 / 548 |
| 3 200 km | 28.9 | 14.4 | 14.4 (8.2..22.6) | 656 / 601 / 610 |
| planet | 46.5 | 46.3 | 46.7 | 808 / 877 / 878 |

- **Section 11.8's anchor kill (800 km frozen land 12.7 -> 20.2 %) is cured and then some**: with the stamps gone it
  reads 8.3 %, 4.4 points under f1 (paired median -6.6 points, -10.1..+4.5, against CB-3b's +7.4). The land median
  rises +376 m paired (+195..+754) against CB-3b's +127. Frozen land is now below the app's on four of five seeds at
  800 and 1 200 km, so the kill's direction reversed rather than vanished: that is the front belt's cooler, higher
  land, not the anchor. **Whether either is in the owner's accepted bands is the owner's** (the study names no
  numbers). Ruling KI's guide on belt maps (ki frozen about 15 % above ii): 800 km +16 % (+2..+37), 1 200 km +22 %,
  2 400 km +23 %, 3 200 km +10 % (+5..+84), planet +7 %: nearer the guide than CB-3b's +1 % at 800 km, a little over it
  at 1 200 and 2 400 km.
- B13a (section 11.8's other early kill): cured, section 4. Tapers move coasts: coast D inside BR-1's range on every
  window that has a belt (5 of 5 at 3 200 km, 5 of 5 at 800 km, 3 of 3 at 1 600 km). CB-T: section 7.

## 7. Cost (`harness/time_cb4.txt`; `coast_detail`, f1 and c0 alternated five times each, medians, the machine otherwise idle)

| World | f1 (ms) | c0 (ms) | ratio |
|---|---|---|---|
| 800 km seed 2 (front) | 4 343 | 5 122 | 1.18 |
| 800 km seed 31337 | 4 512 | 5 594 | 1.24 |
| 3 200 km seed 2 | 5 475 | 7 238 | 1.32 |
| 3 200 km seed 31337 | 6 524 | 5 582 | 0.86 |
| planet seed 2 | 5 951 | 7 322 | 1.23 |
| planet seed 31337 | 5 006 | 5 435 | 1.09 |

CB-T (at most 1.5): 0.86-1.32. Individual runs vary 4.3-10.7 s on this shared machine (a few runs doubled); the
medians are the figure, and CB-3b's 1.00-1.12 was taken the same way. The front tier adds no loop over the map.

## 8. Tests and mutants (`harness/mutants.log`)

New tests, each saying what it protects (Ruling BK):
`belt::tests::the_front_tier_reads_no_convergence_and_draws_no_plateau`;
`tests::exact_sea_level_leaves_exactly_the_promised_share_on_land` (terrain, the fixture the bin gets wrong);
`tests::belt_causal_draws_the_front_tier_where_the_gate_is_shut` (engine, 800 km seed 4242, gate shut, summit
2 000 m, no plateau, an open window never front); `tests::the_exact_sea_level_is_used_only_under_a_causal_belt`;
`tests::belt_causal_leaves_an_enclosed_sea_out_of_the_late_breach` (section 2). CB-3's
`belt_causal_anchor_leaves_ruling_kf_gate_alone` now reads the tier (`!front`): with the front tier a shut gate still
draws a belt, so "a belt is drawn" no longer told the full tier from the front.

39 named mutants (CB-3b's 27 and CB-4's 12): **37 red, 2 survive, both expected and named**:

- `sea_wiring_off` (`world_sea_level(false, ..)` at both call sites) survives every cargo test, including the
  generation-level land-share tests: on a 160 x 102 window the reference solve happens to match the exact one. Its guard
  is the harness bar B13a on 31337 at 3 200 km (+0.0081 with the reference solve, +0.0009 with the exact one,
  section 4), which is what the exact solve was built for; the function itself is held by four red mutants
  (`sea_selector_inverted`, `sea_midpoint_low`, `sea_midpoint_high`, `sea_off_by_one`).
- `deep_sea_ungated` (the breach's `deep_sea` without `causal_drawn &&`) changes only the switch-off arm's mask, which
  no unit test of the switched arm reads; the identity digests (section 3) are its guard, and they ran on the final
  tree (18 of 18). Not demonstrated red here: it would take a rebuild of the 16-minute `cartalith-godot` harness per
  mutant. **Verifier, 2026-12-15:** the rule is now the pure function `breach_leaves_deep_sea` (the closure calls it,
  same expression) with its own test, `tests::the_late_breach_leaves_deep_sea_alone_only_under_a_causal_belt`; the
  mutant, re-pointed at the function's body, is **killed** (`tools/mutants.py deep_sea_ungated`). So 39 mutants, 38 red,
  `sea_wiring_off` the one expected survivor.

CB-3b's `gate_reads_anchor` survived the first run and was **killed** after the gate test was made to read the tier
(above).

## 9. What is left, and what the verifier should read hardest

- **Ruling KM O1 on the sheets** (`sheets/`, section 5's frames below). The owner's.
- **x16 smoothness** of the gate-shut belts (the crest is a broad smooth slope under the texture on 800 km seeds 1, 2,
  4 and 1 600 km 31337 and 71077345) is Ruling KN's (CB-8's gullies), as the brief said.
- **Not Ruling KN's, mine, and open: the front belt's fold trains read as a regular washboard** at x1 and x4 where they
  run across low plains (1 600 km 71077345's desert; 800 km seeds 1, 2 and 3 at x1; 1 600 km 4242 east of the crest),
  and on **800 km seed 2 thin straight ridges of fold crest stand above the forearc sea as spits** pointing into the
  bay. Both are `fold_relief` (BR-3) reading a front section's whole width; neither shows at 3 200 km or the planet
  (the full tier) where the belt is a ridge with a flank. I did not tune it: it is the front tier as designed (a fold
  belt with its front), at a scale where the fold wavelength (about 8 km) is a visible share of a 100 km belt.
  **Verifier, 2026-12-15, on the spits:** the land the switch-on arm gains over f1 on 800 km seeds 1, 2 and 3 lies in
  the `CORE` zone for 92 %, 91 % and 99 % of its cells (13 074 of 14 145, 17 169 of 18 961, 7 163 of 7 216; zone dump
  against the f1 height, verifier's own run). So the spits are the arc core under `S0`'s sea that `belt::join_envelope`
  lets stand where the crest clears the coast (study section 11.4's islands rule), striped by the fold field where its
  troughs drop back under the sea: the fold field shapes them, the emergence rule makes them land. Design, not a code
  fault; whether a front-tier arc core should emerge at all is part of the owner's O1 look.
- **`E` covers 0.56-0.89 of the land of four of the five 800 km windows** (the belt is most of the island there), and
  B13b reads seed 1 at -17 % over a plains median of 172 m.
- Verify: `late_breach` mask's `deep_sea` (an 800 km seed 2 world with the term removed reads 0.336); the front
  flag's path (`causal_sections`'s `v_cm = 0` is the whole tier); that `exact_world_structure_sea_level` is never called
  with the switch off.

## 10. Reproduce

As CB-3b's README section 11, with this lane's tools. Worktree and targets under `C:/cw`, scratch APPDATA and
`CARTALITH_CONFIG_PATH` set, the release harnesses copied out before measuring (baseline = `origin/main` `9ad9f2a7`):

```
cargo test --release -p cartalith-godot --test mrb_belts --test coast_detail --lib --no-run
MRB_ARMS="c0;f1" MRB_WORLDS=region800 MRB_SEEDS=123456,1,2,3,4 MRB_FRAME_SEEDS=<same> MRB_FIELDS=<fields> MRB_OUT=<frames> \
  <mrb_belts.exe> measure_multi_ridge_belts --ignored --nocapture
  (and region1600 31337,4242,71077345; region3200 and world40k's five; baseline binary with "f1;c0;w1")
KI_ARMS="off/earth/causal;ii/earth/causal;ki/earth/causal" KI_WIDTHS=800,1200,2400,3200,40075 \
  <cartalith_godot lib tests.exe> measure_frozen_ki --ignored --nocapture --test-threads=1
COAST_ARMS="k1;f1" COAST_WORLDS=region800,region3200,world40k COAST_SEEDS=12345,4242,71077345 <coast_detail.exe> measure_coast_detail --ignored --nocapture
COAST_ARMS="f1;c0;f1;c0;f1;c0;f1;c0;f1;c0" COAST_WORLDS=region800,region3200,world40k COAST_SEEDS=2,31337 <coast_detail.exe> ...   (timing, alone)
python -I ../causal-belts-cb2-2026-12-14/tools/cb2_measure.py <fields> <bars>/cb2.json "*"        (and br2, br3, br4 `region`, coast_metrics `port`)
python -I tools/cb4_bars.py <base bars> <new bars> region3200:12345,31337,4242,810621,71077345 region800:123456,1,2,3,4 ...
python -I tools/cb3b_split.py --f <new fields>:f1 --pair <new fields>:c0,<base fields>:w1 <stem>...      (Windows paths with C:/)
python -I ../causal-belts-cb3-2026-12-14/tools/cb3_ki_table.py ../causal-belts-cb3-2026-12-14/harness/ki_116.log harness/ki_cb4.log
python -I tools/cb4_sheets.py <base frames> <new frames> sheets region800:800km:123456 ... world40k:planet:12345
python -I tools/mutants.py [name ...]                  # alone, after the measurements; CARGO_TARGET_DIR under C:/cw
```

Frames are `sheets/` (x1, x4, x16 rows; f1, CB-3b, CB-4 columns). Section 7's judgements of each, as opened:

- **800 km 123456 (full tier)**: the three columns agree at x1, x4 and x16 (a crest snowfield in f1, none in CB-3b and
  CB-4); the exact sea moved a coast pixel or two.
- **800 km seed 1**: x1 the thin dark stamp ridge is gone and a wide hatched fold belt runs the north-west highland;
  the island south of it is unchanged; x4 the belt reads as a grey braided valley with white patches, the north coast
  is a spit that was a thin land bridge in f1; x16 a smooth green slope under texture, the crest gone.
- **800 km seed 2**: x1 and x4 as section 9: a rounded grey-white belt along the north coast, fold-ridge spits and
  a fan of straight streaks in the bay and desert; x16 a smooth white-grey slope. Worse than f1 at x1 (the spits).
- **800 km seed 3** (x4 and x16 frame open sea, the framing following f1's coast): x1 a hatched grey wedge replaces the
  stamp ridge; plausible as a fold belt, comb-like.
- **800 km seed 4**: x1 a broad grey arc with a visible fold pattern, a better mountain than the stamp's thin line; x4 a
  wide grey massif with ice patches; x16 smooth, lakes and glaciers in place.
- **1 600 km 31337**: x1 the east range's crest is a green hatched hill, the island's crest in the south-west is a
  wide ribbed belt; x16 forested rounded hills, no ridge (smoother than f1's grey crest).
- **1 600 km 4242**: x1 a wide pale-grey ribbed belt and a snowy crest; x4 terraced fold trains east of the crest;
  x16 a grey ridge with ice and the valleys cut: the most mountain-like of the front windows.
- **1 600 km 71077345**: x1 and x4 the washboard stripes across the desert plain next to a narrower green belt; x16
  an unbroken forested slope, no crest.
- **3 200 km, five seeds, x1, and 12345 and 31337 at x4 and x16; planet 12345 and 4242**: CB-3b and CB-4 agree at every
  scale (the gate is open; only the sea level moved), CB-3b's gains over f1 (pale highland gone, ridge on the plains)
  kept.
- **Read for Ruling KM O1** (the owner's): the front tier is a belt of real width, the stamp was a pinstripe, and on
  800 km seed 4 and 1 600 km 4242 it is better; on seeds 1, 2 and 1 600 km 71077345 the regular fold wavelength shows as
  stripes and spits at x1, and the crest is smooth at x16 on every front window. It is a plausible replacement for
  the stamp; it is not yet a better-looking one everywhere.

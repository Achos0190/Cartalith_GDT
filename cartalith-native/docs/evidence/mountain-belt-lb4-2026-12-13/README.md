# LB-4: the rock column reads BR-2's belts (2026-12-13)

Owner Ruling KE (LD1, LD5) and the coordinator's brief after Ruling KF: `build_geology`'s collision rock comes from the
same margins and the same BR-2 zones as the belt, in km, behind the same switch (`tect.belt_zones`, through Ruling KF's
gate). Bars LB-B4 to LB-B7 are `MOUNTAIN_BELT_REALISM_STUDY.md` section 10.5. BR-2's and Ruling KF's own evidence is
`../mountain-belt-br2-2026-12-13/README.md` and `../mountain-belt-kf-2026-12-13/README.md`.

## 1. What was built

- **`cartalith_terrain::geology`.** `GeologyInputs.belt: Option<BeltRock>`: BR-2's zone per cell and the map's
  `PlanetFrame`. With a belt, a continental cell in one of the belt's rock zones (`belt_rock_zone`) takes its rock from
  the zone, in km:
  - a collision's core (`CORE`, nearest margin a collision): gneiss within `GNEISS_HALF_KM` (20 km) of the margin,
    schist to the core's edge (BR-2's core is 40-110 km across, `belt::CORE_KM`);
  - the fold belt, the internal zone and the retro wedge, on any margin: the foreland column's folded cover, LB-1's
    competent member over shale, the contact `competent_km` (0.19-0.44 km) below the surface; the member is limestone
    when the column's patch is carbonate (`ForelandColumn::carbonate`, below), else sandstone;
  - the foreland basin: sandstone over shale (clastic fill);
  - everything else (plateau, basement arches, an arc's forearc and the arc itself) keeps GF-1's rules.
  With a belt, GF-1's collision band in cells (`W_CORE`, `W_OROGEN` times the stress blur) is not drawn, and step 3's
  cover in structural lows is barred only inside a collision core (the belt's own clearance), not within `W_OROGEN`
  cells of every collision margin.
- **`cartalith_terrain::foreland`.** `ForelandColumn` gains `carbonate`: the patch's site lies within GF-1's
  `CARBONATE_LAT_DEG` (30 degrees) of the equator. That is the study's "carbonate where the latitude band allows", read
  per patch as LB-1's salt band already is. It adds no draw, so no other attribute moved.
- **`cartalith-engine`.** `Substrate.belt_rock` carries the zones the belt drew and its frame to `build_geology`.
  `belt_zone_map(p)` is the measurement instrument: the zones generation drew, for harnesses only.
- **Harnesses.** `mrb_belts.rs` dumps `<stem>.exposed.u8` (the rock at the finished surface), `.zone.u8` and
  `.btype.u8`. `gf5_karst.rs` and `gf6_carve.rs` take `GF5_KM`/`GF6_KM` and `GF5_WS`/`GF6_WS` (the Earth-like World
  Structure world), and assert that the app ships karst and the carve on (Ruling IU item 1), switching them off only for
  their control arm. The old asserts said both shipped off; they were stale.

### Two defects found on the first rock sheets, fixed before the commit

The first build drew two things the sheets showed at once:

- **A ruler-straight limestone-sandstone contact** across every belt crossing 30 degrees: the cover read GF-1's
  per-row latitude rule. GF-1's own cover lies only in structural lows, so its line was broken; a whole fold belt made
  it a straight line across the map. A noise-wandered limit (tried next) moved the contact only some 80 km over 400 km,
  still a straight line at x1. The fix follows the study: the facies is the column patch's, so a contact runs along the
  patch edges where the belt's width already changes, never along one latitude.
- **A granite bar across a 1 600 km belt** (12345): the internal zone asked for a collision as its nearest margin cell,
  and where an island arc's margin cell was nearer, GF-1's rules gave granite. The internal zone is now cover on any
  margin (a retro-arc internal zone, the Andes' Eastern Cordillera, is folded cover too).

## 2. Method

- Worlds: the `mrb_belts` harness's Earth-like World Structure worlds, 2048 wide: 3 200 km and the planet on five seeds
  (12345, 31337, 4242, 810621, 71077345), and the windows whose Ruling KF gate opens below 3 200 km (800 km 123456;
  1 600 km 12345 and 810621). Arms: `w1` (switch off) and `k1` (switch on).
- **Before** is BR-2 on with GF-1's rock band. It was dumped twice and the two agree byte for byte on all eight worlds
  compared: once from the KF commit (`b1d3a714`), once from this change with a temporary hook that passed `belt: None`
  (`LB4X_OFF`, an environment read in the engine, removed before the commit; the bar dumps need the new harness).
- **After** is this change, measured on `b1d3a714`. The commit sits on `13ed123a` (Ruling KH's test moves and tooling,
  a shell card width, shared test worlds): nothing there touches terrain generation.
- `tools/lb4_measure.py` (LB-B5), `tools/lb4_rock_sheet.py` (zones and exposed rock), `tools/lb4_sheets.py`
  (rendered frames, real | before | after), `tools/lb4_change_sheet.py` (where the heights moved).

## 3. Bars (k1, before -> after)

### LB-B5: rock agrees with the belt (`lb4_b5.json`)

Bar: in BR-2's fold belt at least 80 % of land exposes limestone, sandstone or shale and at most 10 % gneiss or schist;
in a collision's core at least 50 % gneiss or schist. A core cell counts toward the collision core only when its nearest
margin cell is a collision.

| World | Fold belt sedimentary | Fold belt gneiss + schist | Collision core gneiss + schist | Bar |
|---|---|---|---|---|
| 3 200 km 12345 | 0.405 -> 1.000 | 0 -> 0 | 0.874 -> 0.974 | pass |
| 3 200 km 31337 | 0.522 -> 1.000 | 0 -> 0 | 0.796 -> 0.818 | pass |
| 3 200 km 4242 | 0.146 -> 1.000 | 0 -> 0 | 0.937 -> 0.937 | pass |
| 3 200 km 810621 | 0.686 -> 1.000 | 0 -> 0 | 0.995 -> 0.998 | pass |
| 3 200 km 71077345 | 0.677 -> 1.000 | 0 -> 0 | 0.625 -> 0.988 | pass |
| planet 12345 | 0.009 -> 1.000 | 0.595 -> 0 | 1.000 -> 1.000 | pass |
| planet 31337 | 0.014 -> 0.991 | 0.384 -> 0 | 1.000 -> 1.000 | pass |
| planet 4242 | 0.040 -> 1.000 | 0.593 -> 0 | 0.997 -> 0.997 | pass |
| planet 810621 | 0.049 -> 1.000 | 0.400 -> 0 | 0.998 -> 0.998 | pass |
| planet 71077345 | 0.012 -> 1.000 | 0.810 -> 0 | 1.000 -> 1.000 | pass |
| 1 600 km 12345 | 0.372 -> 1.000 | 0 -> 0 | 0.975 -> 0.983 | pass |
| 1 600 km 810621 | 0.533 -> 1.000 | 0 -> 0 | 0.949 -> 0.949 | pass |
| 800 km 123456 | 0.052 -> 1.000 | 0 -> 0 | 0.858 -> 0.915 | pass |

Before, the fold belt failed on all 13 (granite where GF-1 drew no cover; on the planet GF-1's band, `W_OROGEN` times
the stress blur in cells, reached about 50 cells, some 1 000 km, either side of the margin at 19.6 km cells, and put
gneiss and schist across the whole belt; measured on the before dumps: p95 49 cells). The internal zone went the same way: sedimentary
0.01-0.37 -> 0.99-1.00, gneiss and schist up to 0.84 -> 0.

### LB-B4: fold wavelength

Not measurable until BR-3 draws folds (27 x the competent member). LB-4 puts the competent member at the surface of
every fold belt, the precondition BR-3 reads.

### LB-B6: window consistency

By construction: the rock reads `foreland::column_at` at the cell's planet km, and the facies is the patch's, so a
window and the planet read the same column at matched planet km (LB-1's bar). Nothing in LB-4 depends on the window.

### LB-B7: no regression

- **B13** (`b13_and_height_change.md`): land share unchanged to three places on all 13 worlds; land p50 unchanged on 11,
  -2 m on 3 200 km 71077345, +5 m (+1 %) on 800 km 123456; p90 and p99 within 4 m. B13's own owner question from Ruling
  KF (the 3 200 km land median) is untouched.
- **Classic worlds byte-identical**: the engine test `a_drawn_belt_reaches_the_rock_column` generates a Classic world
  with the geology model on, switch off and on: field and rock equal.
- **The switch-off arm byte-identical**: `coast_detail`'s height digests, KF build against this one: w1 equal on 9 of 9
  (800 km, 3 200 km and the planet, seeds 12345, 4242, 71077345); k1 equal at 800 km, where the gate is shut on all
  three; k1 moved at 3 200 km and on the planet, as it should.
- **Karst's B5 and B8, the carve's B8** (`GEOLOGY_FIRST_SCOPE.md` section 5.2), both arms, `harness_lines.txt`:

| World | Karst B5 (exact half) | Karst B8 | Carve B8 | Exposed limestone |
|---|---|---|---|---|
| 3 200 km, 1024 wide, 5 seeds | pass -> pass (5/5) | pass -> pass (5/5) | vacuous both arms (below) | 38.7k/27.6k/16.8k/32.0k/0 -> 28.1k/54.7k/55.5k/65.5k/0 |
| 800 km 123456 | pass -> pass | pass -> pass | pass -> pass | 122k -> 40k |
| 1 600 km 12345 | pass -> pass | pass -> pass | pass -> pass | 108k -> 256k |
| 1 600 km 810621 | pass -> pass | pass -> pass | pass -> pass | 165k -> 72k |

  Karst's B5 depressions bar is "not measurable" (under 100 new cells) on every seed in both arms. The carve at 3 200 km
  on 1 024 cells panics in both arms with "the carve switch moved nothing": its half-widths are under a cell there, so
  its B8 is vacuous and was measured on the gate-open windows at 2 048 instead.

## 4. Land, hypsometry, heights and time

- **Land share and hypsometry**: the table in `b13_and_height_change.md`. No cell changed between land and sea on any
  world.
- **Heights**: LB-4 moves 4-13 % of cells; the median move is 0-8 m, p99 8-97 m. The largest single moves (up to 3 km)
  are valleys whose river moved to a neighbouring cell once the rock under it changed: one cell's floor fills, the next
  is cut (`sheet_lb4_change.jpg`).
- **Time**: generation does the same work plus one `column_at` per belt cell. Another lane's builds loaded the machine
  throughout, so single timings scattered (5.9-69 s on the same world). Paired runs, alternating the two builds
  (`harness_lines.txt`): 3 200 km 12345 median 11.8 s (KF) against 10.8 s (LB-4); the planet 11.2 s against 9.6 s. No
  cost above the noise.

## 5. Looked at

Every frame was opened.

- **Rock maps** (`sheet_lb4_rock.jpg`, `sheet_lb4_rock_more.jpg`; zones | exposed rock before | after): before, a
  gneiss-schist band a fixed number of cells wide along each collision margin (some 80 km either side at 3 200 km),
  granite across most of the fold belt, and on the planet a band some 1 000 km either side whatever the belt's width. After, the core is gneiss with a schist rim, the fold belt, internal
  zone and retro wedge are folded cover, the foreland basin a sandstone strip at the front. Facies change at patch
  edges (1 600 km 810621: limestone west of a patch edge, sandstone east), never along one latitude.
- **Rendered maps** (`sheet_lb4_3200km_s12345.jpg`, `_s4242`, `_s31337`, `sheet_lb4_planet_s12345.jpg`, `_s4242`,
  `sheet_lb4_800_1600km.jpg`; real | before | after at x1, x4, x16): at x1 and x4 before and after are hard to tell
  apart. The harness renders with the legacy lithology (`cartalith_civ::build_lithology`), so the rock map does not
  tint these frames; the only changes are the heights through erosion: a few valleys re-routed, flanks a few metres
  lower.
- **One x16 regression, recorded** (`crop_planet_s4242_x16_coast.jpg`): on the planet, seed 4242, an island inside
  GF-1's old band had gneiss coasts that erosion left some 10 m above the sea (p50). As cover they erode to the sea
  surface (p50 0 m), and the renderer draws a coast on land at the sea surface along the cell edges: a stepped
  coastline at x16 where it was smooth. This is the renderer's artefact the mountain row already records (land held at
  the sea's level beside deep water draws cell steps at x16), not new geometry; across the 13 worlds coast cells under
  0.5 m fall from 7 638 to 6 436 (planet 4242 247 -> 441 and 1 600 km 12345 547 -> 738 rise; 3 200 km 810621
  1 689 -> 1 020 and five others fall).
- **GF-1's own carbonate line**: outside the belts, GF-1's cover in structural lows still switches facies at one
  latitude (30 degrees). On planet 12345 LB-4 widens the cover beside the old band, so that straight line now runs some
  2 000 km. It was there before in GF-1's patches; reading the patch facies for all cover would end it, but that moves
  rock away from the belts and is outside LB-4.

## 6. Tests and mutants

- **Unit tests**: `geology::tests::a_drawn_belt_gives_cover_in_the_fold_belt_and_gneiss_only_in_the_core` (the zones in
  km, the arc's core and internal zone, the clearance), `foreland::tests::the_cover_facies_is_the_patchs_and_follows_its_edges`.
- **Engine test**: `a_drawn_belt_reaches_the_rock_column` (a 3 200 km window's fold belt has no gneiss or schist and at
  least 80 % cover; a Classic world's field and rock do not move with the switch).
- **Named mutants**: `tools/mutants.py`, 12 of 12 red (`mutants.log`), run alone after the measurements: the gneiss half-width, GF-1's band back, the fold belt not read, the core read on any margin, the internal zone asking for a collision again, the basin as cover, the cap always limestone, the facies read at the point's latitude (the straight contact) or flipped, the contact at a fixed depth, step 3's clearance in cells, and the engine not passing the belt.

## 7. Files

| File | What it holds |
|---|---|
| `lb4_b5.json` | LB-B5 per world and zone, both arms, with each zone's rock shares |
| `b13_and_height_change.md` | B13's land share and hypsometry, and the height change, per world |
| `harness_lines.txt` | the harness's land lines, the height digests, the paired timings, the karst and carve bar lines |
| `mutants.log` | the mutant results |
| `sheet_lb4_rock.jpg`, `sheet_lb4_rock_more.jpg` | zones, exposed rock before, after |
| `sheet_lb4_3200km_s*.jpg`, `sheet_lb4_planet_s*.jpg`, `sheet_lb4_800_1600km.jpg` | rendered frames |
| `sheet_lb4_change.jpg` | where the heights moved |
| `crop_planet_s4242_x16_coast.jpg` | the stepped island coast at x16, before | after |
| `tools/` | `lb4_measure.py`, `lb4_rock_sheet.py`, `lb4_sheets.py`, `lb4_change_sheet.py`, `mutants.py` |

The real frames are `../mountain-belt-kf-2026-12-13/tools/kf_real.py`'s and are not committed. The temporary hook
(`LB4X_OFF`) is not in the tree.

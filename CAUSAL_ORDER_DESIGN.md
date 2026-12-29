# Causal order of world generation: design

> **Design reasoning, not the plan.** The plan of record is `REFACTOR_PLAN.md` (2026-12-21); it supersedes this document's step list, order, models and gates.
> **Corrected 2026-12-22** at the places named, each with a dated line, from Fable review 1 (`cartalith-native/docs/evidence/refactor-t8-fable-review-2026-12-22/FR1.md`,
> section 6) and the C-2 preparation. The design itself is not rewritten.

**What this is.** A design for the order of every stage of world generation, so that each feature is formed
before the processes that act on it and is weathered by its own age (Ruling LC items 8 and 9, owner,
2026-12-21). It is written for the owner to confirm **process by process**: every process in section 3 ends in
one question that one line answers.

**What this is not.** It carries no status (`cartalith-native/docs/STATUS.md` does), it changes no code, and it
re-asks nothing Ruling LC item 7 already answered. It designs the order; the build lanes of R1.5 build it.

**How it was made.** Read-only, on the frozen tree `C:/cw/r0` (main `926d06b9`). No build, no test and no
generation was run, so **every effect on a world in this document is a prediction, not a measurement.**

**Evidence tags.** `[code]` = read at the named symbol on `926d06b9`. `[census]` = from
`cartalith-native/docs/evidence/refactor-r0-2026-12-21/pipeline_dataflow.md` (stage numbers S1 to S25 are its).
`[review]` = from `REFACTOR_DESIGN_REVIEW.md` sections 8 and 9 (Opus xhigh). `[research]` = from
`VOLCANO_APPEARANCE_RESEARCH.md`. `[judgement]` = mine, labelled. A citation marked **(to verify)** is from
memory and must be checked before it is pinned in code.

**The rule that never moves.** JS goldens do not move. Every change here is a hidden `DECISIONS.md` §7p switch:
off in `WorldParams::defaults`, on in `cartalith_engine::params::defaults`, off when absent on load. The old
order stays alive behind the switches, so a saved world's parameters still reproduce that world.
*(2026-12-22: Ruling LE keeps the goldens fixed only until `REFACTOR_PLAN.md` RR-4; RR-5 took the old order and all these switches out, 2026-12-29: read every "under a switch" below as history. And an R1.5 fix
switch is on, not off, when absent from a save: Ruling LC item 12.)*

---

## 0. Three premises corrected at the code

Ruling LC item 8 names the late stamps as "run after erosion". Three parts of that are different at the code.
The owner's rule stands; only where the fault lies moves.

1. **Calderas and the supervolcano are not stamped after erosion.** `volcano_kinds::reprofile_calderas` and
   `stamp_supervolcano` (S13) run after the sea level is solved and **before** the geology column, the light
   stream-power pass, the river carve and the ice pass `[code: generate_terrain_inner; review §9]`. They are
   eroded like every other edifice. Their fault is that erosion does not know their age.
2. **The flood basalt moves no cell.** `volcano_kinds::flood_basalt_row` writes a table row only (Ruling DJ
   item 4, render-only) `[code; review §9]`.
3. **The main volcanoes and all craters are stamped after the heaviest erosion, not after all of it.** In an
   app world the strongest erosion is the mountain-belt dissection (S6: `orogen_dissect` and
   `belt::dissect::dissect`) `[judgement, from step counts: 120 routed steps for CB-8
   (POST_REFACTOR_DECISIONS.md item 2) against 9 for the light pass]`. Edifices (S8) and craters (S9) come
   after it and before the light stream-power pass, the carve and the ice pass `[code, the order]`.

**So where is the "pristine" look made?** `[code; review §9]`

| Cause | Symbol |
|---|---|
| Erosion treats a 50-year-old cone and a 3-million-year-old cone alike | the light pass, the carve and `RockContext::glacial` read no age |
| A volcano's flank gullies do not deepen with age | `Edifice::add_at`: depth is `h * rough * 1.3`, capped by `EDIFICE_GULLY_CONE_CAP`, no age term |
| Age only lowers a cone by up to half and rounds its profile | `stamp_one_volcano`: `h = .. * (1 - age * 0.5)`; `Edifice::new`: `EDIFICE_AGE_ROUNDING` |
| Every crater degrades by the same age | `crater_degradation_tau(.., surface_age_myr, ..)`: the world's one surface age (100 Myr default), never the crater's own |
| A maar is stamped fresh beside a cone of any age | `volcano_kinds::late_kinds`: no age gate, no age term |
| Seven writers change the terrain after the rivers and the climate are fixed | S20 ice pass (rivers only), S21 `fill_edifice_pits`, S22 `breach_belt_pits`, S23 `late_kinds`, `dry_active_craters`, `lava_benches`, S24 coast hold |

**Young and fresh by design, and right to be:** `dry_active_craters` (active, under 50 years:
`ACTIVE_LIMIT_YEARS`), `lava_benches` (flows under 1 000 years: `BENCH_MAX_YEARS`) `[code]`.

**What the owner should expect.** By the recorded ages, about four in ten volcanoes of a default world are
under 10 000 years old (about 9 % active, about 31 % young dormant; from `volcano_attr::respread_age_years` at
`volc.age` 0.40) `[code, derived; an estimate, not counted on a world]`. Under the owner's own rule those
**stay fresh**. The change shows on the other six in ten.

---

## 1. One-page summary

### 1.1 Today and target, side by side (app worlds)

| # | Today (app defaults) | Target |
|---|---|---|
| 1 | Plates, crust, stress, flexure (S1-S5) | the same |
| 2 | Causal belts: bed stack, envelope, land levelling, folds, beds (S4k) | the same |
| 3 | Mountain relief and dissection (S6); outside the drawn belts it reads no rock | **Rock resistance first (S7 moves up)**, then relief and dissection, which read it outside the belts (Q-9) |
| 4 | Rock resistance (S7) | (moved to row 3) |
| 5 | Volcanoes, all ages alike (S8) | Volcanoes **10 000 years and older**, each **weathered by its own age** |
| 6 | Craters, all one age (S9) | Craters, each **weathered by its own age and by where it lies** |
| 7 | Ceiling, sea level (S10-S11) | the same, solved on a copy that also holds the young volcanoes |
| 8 | Calderas, supervolcano (S13) | the same place, **aged** |
| 9 | Rock column (S14), first drainage and climate (S16-S17) | the same |
| 10 | Light river erosion, karst (S19a-d) | the same |
| 11 | **Rivers traced and carved** (S19g), climate refreshed (S19h) | **Climate on the eroded surface** (feeds the ice and the river trace) |
| 12 | Ice pass (S20), climate refreshed | **Ice pass**, with every optional erosion pass |
| 13 | Volcano pit fill (S21), belt breach (S22) | **Volcanoes under 10 000 years**, laid on the eroded ground |
| 14 | Domes, maars, dry craters, lava benches (S23) | Pit fill, belt breach, domes and maars (**aged**), dry active craters, lava benches, coast hold: today's inner order, all **before** the rivers |
| 15 | Coast hold (S24) | **Rivers traced, then carved: the last change to the terrain** (Q-1) |
| 16 | (stored rivers, flow and climate describe older surfaces) | **Closing climate and flow on the final terrain, on every app world** (Q-2) |

### 1.2 The biggest visible changes (predicted)

1. **Old volcanoes look old.** Lower, rounder, gullied, with no crisp crater; an old scoria cone becomes a low
   mound. Young ones stay sharp, and sit on valley floors the ice and rivers cut before them. **This shows
   on regional maps.** On a world-wide map every volcano is two cells wide (Ruling CO) and small cones are
   recorded but not stamped (Ruling IU item 4), so there the age shows only in the deep-zoom tiles and in
   colour.
2. **Craters differ.** A few sharp young ones, subdued old ones on quiet ground, almost none surviving in
   mountain belts.
3. **Rivers agree with the terrain everywhere.** Carved after the ice, they run in the glacial valleys instead
   of being smoothed by them; a river mouth reaches the sea instead of being lifted back above it; rivers bend
   round young cones.
4. **Old maars are shallow, silted hollows**; only a young one is a crisp ring.
5. **Stored rain, temperature and river flow describe the map you see**, on every app world.
6. **Lake counts can move** (the repairs run before the carve; the closing climate feeds the lake balance).
   They are recorded before and after; the parked lake-loss row is flagged, not folded in.

### 1.3 Generation time (estimate)

**About the same as today: within about 2 % either way on a default app world `[estimate]`.** The reason is a
count of call sites, not a timing: a default app world runs the weather model three times today (first
climate S17, after the carve S19h, after the ice pass S20) `[code]`, and three times in the target (first
climate, climate before the ice, closing climate). The closing refresh the owner approved (Q-2, up to 10 %)
therefore costs nothing extra once the tail is re-ordered. The age rules are arithmetic inside existing stamps.

For scale, the R0 record (2048 x 1311, seed 12345, CPU, median of 15) is 6 700 ms in total, of which the
Climate stage is 929 ms and holds two weather runs, the ice pass and the tail
(`cartalith-native/docs/evidence/refactor-r0-2026-12-21/baseline/4_stage_timing_table.md`; recorded there, not
measured by this document). One weather run is therefore under about 460 ms, under 7 % of the total.

Not in this estimate: the Q-9 relief lane's own cost, and the parked CB-T row (generation is already over its
1.5x bar; this design adds nothing to it). The build lane must time each step as median [min..max], PC only.

### 1.4 The owner questions, one line each

| # | Question | Recommended |
|---|---|---|
| CO-1 | Weather every volcano by its own recorded age (older: lower, rounder, gullied, crater filled; under 10 000 years: fresh)? | **Yes** |
| CO-2 | Lay volcanoes under 10 000 years down **after** the ice and erosion, on the eroded ground? | **Yes, as its own step after CO-1 is seen** |
| CO-3 | Keep calderas and the supervolcano where they are (before erosion) and age their rims and floors? | **Yes** |
| CO-4 | Weather each crater by its own age and by where it lies (fast in mountains, slow on old quiet ground)? | **Yes** |
| CO-5 | Weather maars and domes by their volcano's age, same count (a crisp maar only beside a young cone)? | **Yes** |
| CO-6 | Run the ice pass, and every optional erosion pass, **before** the rivers are traced? | **Yes** (follows from Q-1) |
| CO-7 | Run the three drainage repairs (volcano pit fill, belt breach, coast hold) before the rivers are carved, so the carve is the last change? | **Yes**, with a re-check of volcano-flank lakes |
| CO-8 | Compute the stored climate and river flow after the carve on every app world, and a climate before the ice? | **Yes** (Q-2; no added weather run) |
| CO-9 | Compute rock resistance before the mountain relief, so relief outside the drawn belts can read it (Q-9)? | **Yes** |
| CO-10 | On maps with no mountain belt, let the land levelling spare craters as it spares volcanoes? | **Yes** |
| CO-11 | Everything marked "keep" in section 3.12 stays as it is? | **Yes** |

Already answered, not asked again: carve last (Q-1), the closing refresh (Q-2), civ reads the rock column
(Q-3), measure then exempt at river mouths (Q-8), rock-aware relief outside the belts in R1.5 (Q-9), all Ruling
LC item 7; **the stage split comes first** (T8 before the re-orders, Ruling LC item 10, as relayed by the
coordinator); uplift is re-patterned on the belt envelope and stays at strength 0 (RX-05; Ruling BY stands), so
this order holds **no uplift-driven erosion process**; the flood basalt stays render-only (Ruling DJ item 4).

---

## 2. The natural sequence, and the one rule this design applies

### 2.1 What a real landscape goes through

| Step | In nature | Time it takes | Source |
|---|---|---|---|
| 1 | **Tectonic framework**: plates, their motion, the margins between them | 10^7 to 10^8 years | Wilson cycle; Cox and Hart, *Plate Tectonics* (to verify) |
| 2 | **Crust and rock**: continental against oceanic crust, its age, the rock column | set with step 1 | Watts 2001, *Isostasy and Flexure of the Lithosphere* (to verify) |
| 3 | **Uplift and belts**: convergence builds a belt; folds and thrust sheets form in the bed stack; erosion cuts the belt **while** it rises, not afterwards | 10^6 to 10^7 years; a belt nears a balance of uplift and erosion in a few Myr | England and Molnar 1990 (to verify); Willett and Brandon 2002 (to verify); `MOUNTAIN_BELT_REALISM_STUDY.md` §11 |
| 4 | **Volcanism and impacts, spread across time**: each has a birth date and is then worked on by everything after it. An impact can be 100 Myr old; a cone can be 50 years old | single events | impact record limited by erosion: Hergarten and Kenkmann 2015 (to verify); Earth Impact Database, about 200 structures (to verify) |
| 5 | **Long-term erosion**: rivers incise, slopes diffuse, drainage joins up; sharp forms round off | 10^4 to 10^7 years | stream power: Whipple and Tucker 1999 (to verify); slope diffusion: Culling 1960 (to verify); cone decay: Wood 1980, Davidson and De Silva 2000, Karátson et al. 2012 `[research §2.3]` |
| 6 | **Glaciation**: ice carves U-shaped valleys above the snowline and leaves basins | repeated over 2.6 Myr; the last maximum ended about 19 000 years ago, the ice age about 11 700 years ago | Clark et al. 2009 (to verify); Walker et al. 2009 (to verify) |
| 7 | **Young features**: what formed after the ice and has had no time to weather: fresh cones, domes, lava reaching the sea | under about 10 000 years | `[research §6.2]`, age band "under 10 ka" |
| 8 | **Present-day drainage**: rivers are the fastest part of a landscape to adjust, so today's rivers fit today's surface, run in the valleys the ice left, and bend round young lava | 10^2 to 10^4 years | underfit streams: Dury 1964 (to verify); lava dams: Hamblin 1994 (to verify) |
| 9 | **Climate and biomes**: rain and temperature follow the finished relief; life follows them | present | orographic rain: Roe 2005 (to verify) |

Two loops in nature that a single pass cannot hold, and how the engine already cuts them `[code]`:
erosion needs rain, and rain needs the relief erosion makes. The engine computes a **first climate** on the
un-eroded surface and uses it for erosion (a stand-in for past climate), then computes climate again on the
result. This design keeps that and adds only what the order needs.

### 2.2 The placement rule

> **A feature is formed before every process whose time window falls after its birth, and after every process
> whose window ended before it.** Where the grid can show the process, the feature goes through the real pass.
> Where the feature is smaller than the grid can erode (a scoria cone, a gully, a dome, a maar), it is weathered
> by a formula of its own recorded age at the moment it is stamped.

The second sentence is not a shortcut. The engine already weathers craters that way
(`crater_degradation_tau` is the closed-form answer to slope diffusion `[code]`), and a 1 km cone on a 0.4 to
1.6 km grid cannot be eroded by a grid pass at all `[code: volcano_kinds module doc says the same of domes and
maars]`.

### 2.3 The rule applied: ages against windows

| Process in the engine | Window it stands for `[judgement]` | Feature ages recorded `[code]` |
|---|---|---|
| Belt building and dissection (S4k, S6) | tens of Myr | craters: 0 to the surface age (100 Myr default) |
| Light river erosion, karst (S19a-d) | the last 10^5 to 10^6 years | volcanoes: 10 years to 3.16 Myr (`respread_age_years`) |
| Ice pass | ended about 10 000 years ago | supervolcano: at least 631 000 years (`SUPER_LAST_ERUPTION_YEARS`) |
| Carve, coast, climate | present | calderas: at least 10 000 years (`CALDERA_MIN_YEARS`) |
| | | dry craters: under 50 years; lava benches: under 1 000 years |

What follows from the table:

- **No volcano predates the belts.** The oldest recorded edifice is 3.16 Myr; the belts stand for tens of Myr.
  Moving old volcanoes ahead of the belt dissection would be wrong by the rule (and would disturb CB-8's
  calibrated measures and two parked rows). **Volcanoes stay after S6.**
- **Volcanoes split once, at the ice.** At 10 000 years and older a volcano has been through at least the end
  of the last glaciation and belongs before the erosion and ice passes. Under 10 000 years it belongs after
  them. The 10 000-year line is the one the code and the research already use (`CALDERA_MIN_YEARS`; the
  research's youngest age band).
- **Between 10 000 years and 3 Myr the difference is carried by the age formula**, because the engine has one
  light erosion pass, not one per age. More bins (erode, stamp, erode, stamp) would cost a routing solve each
  and are not proposed `[judgement]`.
- **Most craters are older than every volcano**, and many are older than the belts. They cannot be moved ahead
  of the belts without re-opening CB-8, so they are weathered in place by their own age and by the erosion rate
  of where they lie (fast in a belt).
- **The rivers come last**, after everything that shapes the ground, and the stored climate after the rivers.

---

## 3. Process by process

Each section has the same fields. **Change** is one of: *move* (same process, new place), *age-in-place*
(same place, weathered by recorded age), *split* (one stage becomes two), *new process*, *keep*.
"RNG" says what happens to seeded draws. Every seeded stream belongs to one stage and no placement draw reads
the terrain `[census; code: stamp_volcanoes_provinces_traced, stamp_craters]`, so no re-order here can shift
another stage's draws. Switch names are suggestions; the build lane may rename them.

The evidence worlds, unless a section says otherwise: the R2-0 gate worlds, plus the five volcano census worlds
of Ruling CX item 4 (seeds 71077345, 24601, 314159, 483920, 246371). Frames at x1, x4, x16 and x64, opened and
looked at, before and after. The rulers: DEM coast metrics, the hypsometry curve, the belt-study measures, lake
counts.

### 3.1 Rock resistance before mountain relief (S7 moves ahead of S6) — CO-9

- **Nature.** Rock exists before relief is cut into it; hard rock stands as ridges, weak rock as valleys.
- **As built (C-1 and C-4; on since 2026-12-26).** S7 runs before S6. Outside the drawn zones the relief stage wears the hills by the
  rock of **the belt's stage 6 column** (`BeltBeds::erosion`, read by `cartalith_terrain::country::wear`), **not by `resistance_field`**: that field knows a
  plate's kind and age but no beds, and since C-10 the country has beds. Stream power in its place was tried and failed: shale came out the steeper. `orogen_dissect` and the
  gully term are unchanged and still read no rock. The target and the change below are the design as it was before the build.
- **Code before C-1.** `orogen_relief_stage` (S6: `apply_orogen_relief`, `orogen_dissect`, `belt::dissect::dissect`)
  ran before `resistance_field` (S7) and before the rock column (S14). `orogen_dissect` runs stream power with
  `resist: 0.0`. Inside the drawn belt zones the CB-8 dissection reads the stage-6 beds; outside them nothing
  reads rock `[code; census a1, a2]`. The lift is held off every drawn zone `[review]`.
- **Target.** Compute `resistance_field` first. It is a pure function of `plate_id`, `plates` and `age_field`
  (in a window, `resistance_from_crust(base_raw, age_field)`), all final before S6 `[review §8]`. Then the
  relief stage reads it outside the zones. "Fold-aware" has nothing to read there: cells with no zone are by
  definition where no belt was drawn (island arcs, rifts, transforms) `[review §8]`.
- **Change.** *Move* (S7 up), then the Q-9 lane's own change to `orogen_dissect` and the gully term.
- **Acts on / leaves alone.** Acts on relief outside the drawn zones. Leaves CB-8's zones, bars and measures
  alone.
- **Visible.** Outside the belts, valleys follow weak rock and ridges hard rock instead of a rock-blind lattice.
- **RNG.** None: the resistance field and the gully term are positional.
- **Evidence.** The move alone must leave every digest unchanged (S7 reads nothing S6 writes: proved by the
  stage trace). The Q-9 change: frames of an island arc and a rift at four zooms; hypsometry curve; belt-study
  measures unchanged inside zones.
- **Cost and risk.** Move: nil. **Overlaps the parked moat row (the fade band at the mountain foot), the parked
  lake-loss row (the hollows `orogen_dissect` leaves) and BR-6 (the gully term) `[review §8]`. Flagged; not
  folded in.**
- **Question CO-9.** Compute rock resistance before the mountain relief, so relief outside the drawn belts can
  read it? **Recommended: yes.**

### 3.2 Volcanoes weathered by their own age (S8) — CO-1

- **Nature.** A composite cone passes five stages: fresh; small gullies and a degraded crater; no crater and
  established gullies; deeply cut with large flat-topped remnants and glacial valleys; barely recognisable
  (Davidson and De Silva 2000). A scoria cone's height-to-width falls from about 0.18 when fresh to 0.125 at
  0.2 to 0.7 Myr and 0.058 at 0.8 to 3 Myr (Wood 1980). A stratocone loses little height (under 10 to 20 m per
  Myr over the long run, 66 to 112 m per Myr while young: Karátson et al. 2012); it ages by dissection
  `[research §2.3]`.
- **Code today.** `stamp_volcanoes_provinces_traced` → `place_sized_volcano` → `stamp_one_volcano`. Age (a
  draw, 0 to 1) lowers the cone by up to half, rounds its profile and fades its `volcanic_field` mark. Gully
  depth, crater depth and rim have no age term. `PlacedEdifice::years` records the age in years `[code]`.
- **Target.** Same place. Under a switch (suggested `volc.age_weathering`) the stamp reads `years`:

  | Quantity | Today | Target (calibrated by the lane to the cited values; a labelled judgement until then) |
  |---|---|---|
  | Height kept | `1 - age * 0.5`, any kind | by kind: scoria cones fall to about 0.7 by 0.5 Myr and about 0.3 by 2 Myr (Wood's ratios); stratocones and shields keep 0.9 or more |
  | Flank gullies | one depth at every age | none under 10 000 years, growing with log(age) to the cone cap (`EDIFICE_GULLY_CONE_CAP`) by stage 4 |
  | Summit crater | one depth at every age | fills with age; gone on a composite cone by stage 3, on a scoria cone by about 0.5 Myr |
  | Profile rounding | from the draw | from `years` |

  Calibrated so that an edifice of median age keeps about today's gully depth, which keeps Ruling CO's
  flank-lake measures comparable `[judgement]`.
- **Change.** *Age-in-place* (the missing process: age-dependent degradation).
- **Acts on / leaves alone.** Acts on the stamp's shape only. Leaves alone: placement, radius, the
  `volcanic_field` mark (placement-only `[code]`), the table's keys, lithology, the scoria-cone cull.
- **Visible.** Old cones are low and furrowed, young ones crisp. Frames must **pair an old and a young edifice
  of the same kind** in one view.
- **RNG.** None. No draw added, removed or re-ordered; gully patterns are positional.
- **Evidence.** Paired frames at four zooms per kind; height-to-width of scoria cones by age band against
  Wood's three values; the volcano bars already in the tree re-run (`volcano_cx_bars`, `dry_active_craters`,
  `volcano_appearance` tests); 1-3-cell flank lakes (Ruling CO); crater lakes by activity class (Ruling CX
  items 5 and 6).
- **Where it can show.** A scoria cone is 2 to 10 km wide and about seven in ten edifices are scoria cones
  `[code: place_sized_volcano]`. On a 800 to 3 200 km map (cells of 0.4 to 1.6 km at 2 048 across) cones,
  stratocones and shields all span several cells. On a world-wide map every volcano is clamped to a two-cell
  radius (Ruling CO) and scoria cones are recorded but not stamped where the grid floor is over 5 km (Ruling IU
  item 4, `cinder_floor_cull`), so there the height field cannot carry the age.
- **Four duties of the build lane.**
  1. **Deep zoom.** The x16 and x64 tiles draw their own radial furrows on volcano flanks
     (`render::add_tile_furrows`, `cartalith_terrain::edifice_furrows`, Ruling CO item 3; on in the shipped
     look; bodies not opened). They must read the same age formula, or a young cone is furrowed and an old one
     is not at deep zoom.
  2. **Crater lakes.** A crater that fills with age no longer pools a lake. Ruling CX items 5 and 6 let a
     dormant volcano hold an acid lake and an extinct one a normal lake. The lane reports crater lakes by
     activity class before and after, and the owner sees the sheet before the fill depths are pinned.
  3. **The table.** The row's `h` records the aged height, as it records the damped height today `[code]`.
     The row's `crater` (rim and floor as shares of the radius) stays the original geometry, because the
     summit zone, `dry_active_craters` and the render read it; the lane checks the summit zone still looks
     right on a cone whose crater has filled.
  4. **No double count.** `CINDER_KEPT_SHARE` (0.45, Ruling CX item 4) sizes a scoria cone to the height it
     keeps on this grid, and was calibrated on today's age-blind law. The age formula must be fitted with it,
     not on top of it.
- **Cost and risk.** Cost nil. Terrain crate, plus the tile furrows of duty 1. Risk: the map's colour of a
  volcano comes from the render's own age rules (`volcano_look.rs`, not opened), so this section's claims are
  for terrain shape only. No save change: `years` is already an optional saved key (`SAVEFILE_COMPAT.md`, the
  `volcanoes` rows).
- **Question CO-1.** Weather every volcano by its own recorded age? **Recommended: yes.**

### 3.3 Young volcanoes laid down after the ice (S8 split) — CO-2

- **Nature.** A cone that erupted after the ice left sits **on** the glaciated, river-cut ground: it fills a
  valley floor, it is not cut by the valley, and the river bends round it.
- **As built (C-7; on in the app since 2026-12-27, Ruling LC item 60).** Every volcano is still planned and stamped at S8, so the sea level, the ceiling, the land mask and
  the rock column are those of the land with all of them on it: that is the planning copy of duties 1 to 4. **The ground without the young ones is not that land with them taken off again**, as first built: the ceiling
  squeezes all summits to nearly one height and cannot be undone. K9 keeps the land before the ceiling, K10 takes the young cones off there and leads the rest through the same ceiling, levelling and old kinds,
  K7 bares that ground after the rock column is made, and K8 lays the cones down after the ice (`cartalith_terrain::young_cones`). A cone raises the ground under it by its own thickness and by nothing more:
  **it fills no valley**, unlike the first line above. Two fills were tried and both made faults (`cartalith-native/docs/evidence/refactor-r1.5-c7-fix2-2026-12-27/`). The supervolcano's host and whatever the collapse reaches stay at S8.
  The target and the change below are the design as it was before the build.
- **Code before C-7.** Every edifice was stamped at S8, so a 50-year-old cone goes through the light river pass and
  the ice pass like a 3 Myr one `[code]`.
- **Target.** One planning pass, unchanged, makes every draw and writes the whole table and the whole
  `volcanic_field` mark. The stamps then split on `years`: 10 000 and older at S8 as today; younger in the
  young-features stage after the ice pass (section 4). Five things the late stamp needs, each a named duty of
  the build lane:
  1. **Sea level and ceiling unchanged.** Solve them on a planning copy of the field that holds every edifice,
     as S10's early sea level already does on a copy (Ruling DB) `[code]`. The coast then does not move
     because a volcano landed late.
  2. **Ceiling for the late stamp.** The soft ceiling has already run; the late stamp is limited to `world_top`
     by the same soft rule, locally.
  3. **Rock column.** `build_geology` (S14) must see the planned surface, or the young edifice's volume is
     added to the column when it lands. The check is relative: on young-edifice cells the volcanic thickness
     the column holds equals the height the late stamp added. (Column top cannot equal the field: with the
     geology processes off, erosion lowers the ground and the column does not follow, census c5.)
  4. **Land mask.** The coast hold's `land_at_remap` is taken from the same planning copy.
  5. **The supervolcano's host.** The supervolcano sits on the **youngest** continental hotspot edifice
     (`supervolcano_site`), which will often be under 10 000 years by its draw; `stamp_supervolcano` collapses
     that cone, and `record_supervolcano` then sets its row to at least 631 000 years `[code: doc comments]`.
     The host must be on the field before the collapse. The site is chosen on the planning copy; a host that
     was held back as young is stamped at `old_volcano_kinds`, immediately before its caldera, and never in the
     young-features stage. Otherwise a fresh cone would land inside the finished caldera, which Ruling DJ
     item 3 rules out.
- **Change.** *Split.* **Declinable**: section 3.2 works without it.
- **Acts on / leaves alone.** Moves only edifices under 10 000 years. Leaves every draw, the table order and
  the mark alone.
- **Visible.** Young cones are uncut by ice and rivers and stand on valley floors; with the carve last
  (section 3.9) rivers route round them.
- **RNG.** None. The planning pass consumes the volcano stream exactly as today; only when a planned edifice is
  written to the field changes. The stage trace must show equal draw counts with the switch on and off.
- **Evidence.** Frames of a young cone in a glaciated belt and of one on a river, at four zooms, before and
  after; sea level equal to the switch-off world (the proof duty 1 works; the final land fraction may differ,
  because the cones meet a different surface); DEM coast metrics; the column check of duty 3; no cone inside
  the supervolcano's caldera.
- **Cost and risk.** One field copy and a few stamps: milliseconds `[estimate]`. Risk: the five duties above;
  it is the one step here that touches the sea solve, so it is built last and alone.
- **Question CO-2.** Lay volcanoes under 10 000 years down after the ice and erosion, on the eroded ground?
  **Recommended: yes, as its own step after CO-1 has been seen.**

### 3.4 Calderas and the supervolcano (S13) — CO-3

- **Nature.** A caldera forms in days and then fills: lake, sediment, later lava. A 7 700-year-old caldera is
  sharp (Crater Lake; Bacon 1983, to verify); a 631 000-year-old one is a broad, subdued basin (Yellowstone;
  `SUPER_LAST_ERUPTION_YEARS` `[code]`).
- **Code today.** `reprofile_calderas` (arc stratocones of 10 000 years and more) and `stamp_supervolcano` run
  after the sea level and **before** the rock column and all later erosion `[code]`. Their shape has no age
  term.
- **Target.** Same place: by the rule a feature of 10 000 years or more belongs before the erosion and ice
  passes, and that is where they are. Add the age formula of section 3.2 to rim sharpness and floor fill
  (same switch).
- **Change.** *Keep* the place; *age-in-place* the shape.
- **Acts on / leaves alone.** Leaves counts, sites and Ruling DJ's answers alone (the supervolcano stays exempt
  from the bars, item 3).
- **Visible.** An old caldera has a worn rim and a flat, filled floor; a young one stays sharp.
- **RNG.** None.
- **Evidence.** Frames of the supervolcano and of an old and a young caldera at four zooms; crater-lake rules
  of Ruling CX item 6 still hold.
- **Cost and risk.** Nil. `super_scalloped_rim` is a stamp-time shape that the age term softens; the owner sees
  the sheet.
- **Question CO-3.** Keep calderas and the supervolcano where they are, and age their rims and floors?
  **Recommended: yes.**

### 3.5 Craters weathered by their own age and their setting (S9) — CO-4

*(2026-12-22: Ruling LC item 20 and the crater calibration sheet replace this section's numbers and widen the step to the
starting depth and the `crater.age` slider.)*

- **Nature.** Earth keeps few craters because erosion removes them: fast in mountain belts (hundreds of metres
  per Myr), slowly on old quiet ground (a few metres per Myr) (Hergarten and Kenkmann 2015; Portenga and
  Bierman 2011; both to verify). A young crater is sharp anywhere.
- **Code today.** `stamp_craters` places craters uniformly over the grid, sea included, and
  `crater_degradation_tau` gives every crater the world's one `surface_age_myr`. The per-crater `age` draw only
  shallows the bowl by up to 40 % `[code]`. Craters land after the belt dissection, so a large one in a belt is
  close to pristine: at the reference age the **smallest** crater keeps half its relief and one three times
  wider keeps over 90 % `[code: tau = ln2 * (D_min / D)^2 at the reference]`.
- **Target.** Same place. Under a switch (suggested `crater.own_age`):
  1. **Own age.** The crater's formation time is its existing draw times the surface age. No new draw.
  2. **Setting.** The degradation rate is multiplied by the erosion rate of where the crater lies, read from
     the belt weight S6 already returns: fast in a belt, slow elsewhere.
  3. **Calibration.** Own age alone would make the average crater **fresher** than today (today every crater is
     as old as the surface). The reference rate is therefore re-set against dated real craters (for example
     Meteor Crater about 50 000 years, Bosumtwi about 1 Myr, Ries about 15 Myr, Manicouagan about 214 Myr; ages
     to verify), with its sources, before any constant is pinned. The owner sees the sheet.
- **Change.** *Age-in-place.* Not moved ahead of the belts: that would re-open CB-8.
- **Acts on / leaves alone.** Acts on how much of the bowl, rim, peak and rings is kept. Leaves count, position
  and size alone. Volcano and crater stamps both **add** to the field `[code: add_rounded in both]`, so which
  runs first does not change the picture; S8 stays before S9.
- **Visible.** A few sharp young craters, soft old ones on plains, almost none in mountain belts.
  *(The "few sharp young ones", here and in the summary, are dropped by the owner, 2026-12-22, Ruling LC item 20: ages stay evenly spread, so a sharp young crater is rare.)*
- **RNG.** None. The crater stream is consumed exactly as today.
- **Evidence.** A sheet of craters by age and setting at four zooms; relief kept against age, by setting;
  count of craters with over half their relief, in belts and outside; lake counts (crater lakes).
- **Cost and risk.** Nil. Risk: the calibration is a judgement until its sources are checked. **Flagged, not
  designed:** a crater cannot be older than the crust it lies on, and craters are stamped on the sea floor
  too; the lane first counts how many land at sea.
- **Question CO-4.** Weather each crater by its own age and by where it lies? **Recommended: yes.**

### 3.6 Maars and domes (S23 `late_kinds`) — CO-5

*(Corrected 2026-12-22: there is no fallback to "the first drainage's flow". That flow is unweighted and is dropped after S17, and
S18's discharge is empty on a carving world. The climate before the ice runs on every world, so its flow always exists. Ruling
LC item 19 also lets maars and domes stand near a world map's seam.)*

- **Nature.** A maar is a crater blown out where magma met groundwater; its lake silts up and its ring wears
  down within tens to hundreds of thousands of years (Lorenz 1986, to verify). A dome is a small, steep plug
  that crumbles into a talus apron.
- **Code today.** `late_kinds` runs after everything. A dome goes on every arc stratocone under 500 000 years.
  A maar goes beside **every** wet scoria cone, of any age, with depth and ring from hashed draws and no age
  term. Both rows carry the parent's age. The wet-site test reads `rainfall` and `channels.chan`, and
  `nearest_water` treats a missing `chan` as "no river" `[code; review §8, §9]`.
- **Target.** Both stay in the young-features stage, because both are smaller than the grid can erode. Their
  shape is weathered by the parent's `years` with the formula of section 3.2: a maar or dome under 10 000 years
  is crisp; older ones are shallower and softer; the oldest maars are faint dry hollows. Counts do not change
  (Ruling DJ items 2 and 5 are not re-opened). Because the river trace now comes later, the wet-site test reads
  the **latest flow before the trace**, thresholded as the trace will threshold it, in place of `chan`: the
  flow of the climate before the ice, or, on a world where that refresh does not run (every pass off), the
  first drainage's flow. The input is required. A missing flow is a refusal to place a maar, reported; it is
  never read as "no water nearby".
- **Change.** *Age-in-place*, plus one changed input.
- **Acts on / leaves alone.** Leaves the count rules, the eight-bearing and water-site rules and "the crater
  never sits on a river" alone.
- **Visible.** A crisp maar only beside a young cone.
- **RNG.** None: hashed draws are positional. Which sites count as wet can change, because the water input
  changes; that moves some maars on some worlds.
- **Evidence.** Maar and dome counts per census world before and after; **zero maar craters on river cells**
  after the trace (Ruling DJ item 2); paired frames old and young.
- **Cost and risk.** Nil. Risk: the changed water input moves some maars; the count bar catches a collapse.
- **Question CO-5.** Weather maars and domes by their volcano's age, same count? **Recommended: yes.**

### 3.7 The ice pass and the optional erosion passes (S20, S19e, S19f) — CO-6

- **Nature.** The last ice age ended about 11 700 years ago. Rivers have re-occupied the glacial valleys
  since; they are small for the valleys they run in.
- **Code today.** In an app world `RockContext::glacial` runs in the passes block, **after** the rivers were
  traced and carved, reading the temperature of the refresh that followed the carve. The stored rivers and
  `river_floor` then describe the surface before the ice `[census b2]`. Velocity, hillslope, the evolve
  cycles, sediment fill and tidal flats, when a user turns them on, run there too. On the geology-processes
  path the ice already runs before the trace, but reads the first climate's temperature `[census c4]`.
- **Target.** The whole passes block keeps its internal order and moves ahead of the river trace. A climate
  refresh on the eroded surface runs immediately before the ice (section 3.10), so the ice reads a temperature
  of the surface it acts on. This is one order for both paths `[review §8]`.
- **Change.** *Move.* It carries Q-1 and makes RX-03 app-wide.
- **Acts on / leaves alone.** Acts on everything 10 000 years and older. Leaves alone the young features,
  which land after it.
- **Visible.** Rivers run in U-shaped valleys; the ice no longer smooths a carved river away.
- **RNG.** None.
- **Evidence.** Frames of a glaciated belt valley with its river at four zooms; `river_floor` equal to the
  field on every river cell; frozen-land share (Ruling KQ (c)) recorded; lake counts (glacial basins).
- **Cost and risk.** Nil added. Risk: lakes in glacial basins meet the belt breach (section 3.8); **overlaps
  the parked lake-loss row.**
- **Question CO-6.** Run the ice pass, and every optional erosion pass, before the rivers are traced?
  **Recommended: yes.**

### 3.8 The three drainage repairs (S21, S22, S24) — CO-7

None of the three is a landform. Each repairs something a stamp or a pass leaves that nature would not: a
closed hollow no water has yet found a way out of. They belong after the erosion and ice passes and **before**
the rivers are traced, so the rivers are routed on the repaired surface and the carve is the last change
`[judgement]`. Their order among themselves and among the young features of S23 is kept exactly as today
(section 4.2), because each one's bars were measured in that order.

| Repair | Today | Target | Evidence and risk |
|---|---|---|---|
| `edifice_pits::fill_edifice_pits` (S21, Ruling CO) | after the carve; its comment says a stamp-time fill failed because "erosion and the carve cut them again" `[code]` | before the trace | The carve's doc now lists four rules against making pits (`carve_channel_network` `[code]`), so the reason may no longer hold. **Bar: Ruling CO's 1-3-cell flank lakes (median 10).** If it fails, a second fill limited to flank cells the carve lowered, with `river_floor` re-synced, becomes one named exception |
| `orogen::breach_belt_pits` (S22, Ruling CU item 1) | after the carve and the ice | before the trace | What it does is not changed. **Overlaps the parked lake-loss row (lake counts recorded before and after) and the parked moat row (its counter-slope measures read the final field and are re-measured)** `[review §8]` |
| Coast hold (S24, Ruling IH) | last; lifts carved river mouths back to sea + 1 m `[census b4]` | before the carve | The carve never turns land into water (its rule 3: no cut takes land below `sea + CARVE_LAND_MARGIN`) `[code: carve_channel_network's doc comment; its body was not read]`. If that holds, Ruling IH's coast still holds after the carve **and no river mouth is lifted, by construction**; invariant I-10 is the proof. Q-8's "measure, then exempt" becomes: count the lifted river cells today, show zero after, DEM coast metrics not worse. No exemption code |

- **Change.** *Move* (three).
- **RNG.** None.
- **Question CO-7.** Run the three drainage repairs before the rivers are carved, so the carve is the last
  change to the terrain? **Recommended: yes, with the flank-lake re-check.**

### 3.9 River trace and carve (S19g) — answered by Q-1, no new question

- **Nature.** Rivers adjust fastest; today's rivers fit today's surface.
- **Code today.** Routing, `build_channels_routed_with`, `strahler_from_receivers`, `trace_river_polylines`,
  widths, `carve_channel_network`, then `river_mask` and `river_floor`, in the middle of the pipeline, on the
  first climate's rain `[code]`.
- **Target.** The trace and the carve are the last two terrain stages. The trace reads the flow of the
  pre-ice climate's rain, re-accumulated on the surface it traces. **After the carve nothing writes the
  field.**
- **Change.** *Move.*
- **Visible.** See 1.2 item 3. River courses change on every app world; accepted (Ruling LC item 2).
- **RNG.** None.
- **Evidence.** No river comb on any flank of any test world (Ruling KS (e)), every seed's frames opened;
  CB-R2 per flank, **on a drained surface**; ocean cells on river paths; outlet agreement; 1-3-cell lakes.
- **Cost and risk.** Moved, not added. The civilisation reads these rivers, so its digest moves too.

### 3.10 Climate: first, before the ice, closing (S17, S19h, S20) — CO-8

- **Nature.** Climate follows relief. Erosion over a million years ran under past climates.
- **Code today.** First climate on the un-eroded surface (S17). After the carve, flow is routed with the
  **first** rain and only then is the weather re-run (S19h, the reference's order). `refresh_climate` runs after
  the passes block **only when a pass is on**; a world saved with no pass keeps flow routed with the first
  rain `[census c3; review]`. Seven writers follow the last refresh `[census b3]`.
- **Target.**

  | Climate | Computed on | Feeds |
  |---|---|---|
  | First (kept) | the un-eroded surface | light river erosion, karst: the stand-in for past climate |
  | Before the ice | the eroded surface | the ice pass (temperature), the river trace (rain), the maar wet-site test |
  | **Closing** | the final field, after the carve, **on every app world** | everything stored: `temperature`, `rainfall`, `flow_discharge`, and all that reads them |

  The middle refresh runs when the ice pass or an evolve cycle is on; otherwise the trace reads the first rain,
  as today. *(Corrected 2026-12-22, Ruling LC item 22: it runs on every world. A world with the ice off then has three
  weather runs, against two today.)*
- **Change.** *Move* (S19h's refresh to before the ice; S20's to the end), made unconditional. It is RX-01,
  RX-03 and Q-2 as one change.
- **RNG.** None.
- **Evidence.** A stage-graph test that no field writer follows the closing refresh; lake counts before and
  after (Q-2); biome shares; timing as median [min..max].
- **Cost and risk.** Three weather runs today, three in the target, on a default app world `[code, counted
  call sites; estimate]`. A later saving exists and is **not** proposed now: with a temperature-only derive
  before the ice and the full climate just before the trace, the closing step needs only flow and temperature,
  which saves one weather run (up to about 7 % of the total `[estimate]`) at the price of rain that is stale on
  carved cells. That is a candidate for the parked CB-T row.
- **Question CO-8.** Compute the stored climate and river flow after the carve on every app world, and a
  climate before the ice? **Recommended: yes.**

### 3.11 Land levelling on maps with no belt (S12) — CO-10

- **Code today.** With a causal belt on the map, land levelling runs inside the substrate, before volcanoes and
  craters. With none, `level_land` runs at S12 after them; its protect mask is the belt skirt and
  `volcanic_field`, so volcanoes are spared and craters are remapped `[code; review §9]`.
- **Target.** Add the crater mark (`impact_field`) to the protect mask.
- **Change.** *Keep* the place; one input added. **RNG.** None.
- **Evidence.** A no-belt world: crater depth before and after the remap; hypsometry curve unchanged within
  its bar.
- **Question CO-10.** On maps with no mountain belt, let the land levelling spare craters as it spares
  volcanoes? **Recommended: yes.**

### 3.12 Kept as they are — CO-11 (one answer for the list)

| Stage | What it is | Why it is already in the right place |
|---|---|---|
| S1-S3 | counts, continentality, device and routing settings | inputs only |
| S4 `tectonic_substrate` | plates, crust, stress, flexure, crust age, the causal belt (bed stack, envelope, levelling, folds, beds) | the framework comes first; Rulings KK, KM, KS set its inner order |
| S5 | arc islands, the sea solver choice | derived from the plates |
| S6 (its place) | mountain relief and dissection | erosion while the belt rises; only its inputs change (3.1) |
| S10-S11 | ceiling, sea level | derived; solved once (on the planning copy under CO-2) |
| S14-S15 | rock column; construction (off in the app) | rock before the erosion that reads it |
| S16-S17 | first drainage and first climate | the stand-in for past climate |
| S19a-d | light river erosion and rebound, slope threshold, karst, resistance update | long-term erosion, before the ice. Its uplift term is re-patterned on the belt envelope and stays at strength 0 (RX-05; Ruling BY stands): no uplift-driven erosion |
| S23 `dry_active_craters` | active craters kept dry (under 50 years) | young by recorded age; stays in the young-features stage |
| S23 `lava_benches` | lava reaching the sea (under 1 000 years) | young by recorded age; stays in the young-features stage |
| S23 table rows | supervolcano record, flood basalt (render-only, Ruling DJ item 4) | they move no cell. The supervolcano record stays where it is; the flood basalt row picks its site from the final field, so it runs after the carve. The table's row order must not change |
| S25, civilisation, render caches | the stored world and what reads it | after the closing climate; civ reads the rock column (RX-04, accepted) once the terrain has stopped moving |

- **Question CO-11.** Everything in this table stays as it is? **Recommended: yes.**

### 3.13 Processes nature has that this design does not add

Listed so they are not mistaken for oversights. None is proposed for R1.5 `[judgement]`.

- **Uplift-driven erosion.** Decided: strength stays 0 (Ruling BY; RX-05 only re-patterns it).
- **Lava burying what it flows over.** Stamps add to the ground; lava does not fill a crater or a valley.
- **Old island chains sinking.** Hotspot chain members age along the chain, but an old island does not subside.
- **The moat a large shield presses into the crust.** Not modelled for edifices.
- **More than one erosion pass per age band** (section 2.3).
- **The geology clock** (`geo_age`, GF-7): it scales pass counts and is not tied to feature ages here.
- **Soil and plant cover by lava age** in the civilisation's soils.

---

## 4. The target stage graph

Written for the refactor's T8 test: after T8 has split `generate_terrain_inner` into named stage functions
(decided first, Ruling LC item 10), this section says which named stage runs where and what each may read and
write. **Stage names are suggestions.** Reads and writes are **declared from the code and the census as read**;
the measured writes come from the R2-0 stage trace, and where the two disagree the trace wins and this table is
corrected.

### 4.1 Two orders, one set of stages

- **Parity order: unchanged.** With every switch below off, the stage list is the one T8 records from R0.
  Proof: equal stage trace and equal per-field digests, and JS goldens unmoved. The review notes the parity
  path would stay identical by control flow alone, because every pass and every S21-S24 gate is off in
  `WorldParams::defaults` `[review §8]`. The switches are still needed: an **app** save made before this
  change must keep reproducing its world from its own parameters (§7p: off when absent on load). A test
  asserts both: the gates are off in `WorldParams::defaults`, and a parameter set without the new keys runs
  the R0 order.
- **Target order: the app's**, with the switches on.

| Switch (suggested name) | Gates | Can be declined alone |
|---|---|---|
| `gen.causal_tail` | stages 17 to 26 below: CO-6, CO-7, CO-8 (Q-1, Q-2, RX-01, RX-03) | no: Q-1 and Q-2 are answered |
| `volc.age_weathering` | CO-1, CO-3, CO-5 | yes |
| `crater.own_age` | CO-4, and CO-10's protect mask | yes |
| `volc.young_after_ice` | CO-2 | yes |
| `gen.sea_floor_earth` (2026-12-27, no CO of its own) | the sea floor settled once, between stages 5 and 6, before the volcanoes stand on it (`stages::relief`, S6b) | no: with `volc.height_limit` (Ruling LC item 67) |
| `volc.height_limit` (likewise) | the size of a volcano in stages 6 and 7, its young ones in the last stages, and the crater that S23d dries | no: with `gen.sea_floor_earth` |
| `gen.relief_reads_rock` (the Q-9 lane's own) | the relief change of CO-9 (moving S7 up is an identity and needs none) | owned by that lane |

### 4.2 Target order with declared reads and writes

"field" is the height field. A stage writes nothing that is not listed.

| # | Stage | Census | Reads | Writes |
|---|---|---|---|---|
| 1 | `init` | S1-S3 | parameters | derived counts, continentality, routing roughness, fill tilt |
| 2 | `substrate` | S4 | seed, parameters, continentality | warp, plates, `plate_id`, stress (`stress_field`, `boundary_mask`, `boundary_type`, `shear_field`), flexure, `base_raw`, `age_field`, heterogeneity, orogeny, belt (zones, folds, beds, envelope), **field**, stage-6 rock beds |
| 3 | `arc_islands_sea` | S5 | plates, field | field, the sea solver |
| 4 | `resistance` | **S7, moved up** | `plate_id`, plates, `age_field`, `base_raw` | `resistance_field` |
| 5 | `orogen_relief` | S6 | field, orogeny, `stress_field`, belt zones and beds, `sea0` (an estimate), **outside the zones the rock of the belt's stage 6 beds (Q-9 lane, C-4; section 3.1)** | field, belt weight, `cut_m`, `orogen_belt` |
| 6 | `volcano_plan` | S8 | `boundary_mask`, `stress_field`, `boundary_type`, `plate_id`, plates, the volcano stream | volcano table (every edifice), `volcanic_field` and its trace (every edifice) |
| 7 | `volcano_stamp_old` | S8 | table, `sea_for_scale` (an estimate) | field (edifices of 10 000 years and more, aged); a planning copy of the field holding every edifice |
| 8 | `craters` | S9 | the crater streams, `surface_age_myr`, `diffuse_d`, **belt weight** | field, `impact_field` |
| 9 | `ceiling` | S10 | field, planning copy | field, planning copy |
| 10 | `sea_level` | S11 | **planning copy** | `sea_level`; solved once, never written again |
| 11 | `level_land` (maps with no belt only) | S12 | field, `sea_level`, belt skirt, `volcanic_field`, **`impact_field`** | field, `land_at_remap` |
| 12 | `old_volcano_kinds` | S13 | table, field, planning copy (the supervolcano's site), `sea_level` | field (calderas, supervolcano, aged; a held-back supervolcano host is stamped here first), table rows |
| 13 | `geology_column` | S14 | planned surface, `volcanic_field` and trace, crust, age, beds | `geology` |
| 14 | `construction` (off in the app) | S15 | field, `geology` | field |
| 15 | `first_drainage`, `first_climate` | S16-S17 | field, `sea_level` | flow area, `temperature`, `rainfall` (first) |
| 16 | `light_erosion` | S19a-d | field, `stress_field`, `resistance_field`, first `rainfall`, `geology` | field, `resistance_field`, `geology` (rock on) |
| 17 | `pass_velocity` (optional) | S20 | field, `rainfall` | field |
| 18 | `climate_before_ice` | S19h, moved | field, `sea_level` | `temperature`, `rainfall`, `flow_discharge` |
| 19 | `ice` | S20, S19e | field, **`temperature` of stage 18**, `sea_level`, `geology` | field, `resistance_field`, `geology` |
| 20 | `passes_rest` (optional: coastal, hillslope, evolve, sediment fill, tidal flats), then the clamp | S19f, S20 | field, `rainfall`, `flow_discharge` | field (an evolve cycle also refreshes climate, as today) |
| 21 | `volcano_stamp_young` | S8 | table, field, `world_top` | field (edifices under 10 000 years) |
| 22 | `late_block`, today's inner order: `fill_edifice_pits`, `breach_belt_pits`, `record_supervolcano`, `late_kinds` (domes, maars, aged), `dry_active_craters`, `lava_benches`, coast hold | S21-S24 | field, `volcanic_field`, `orogen_belt`, table, `sea_level`, `land_at_remap`, `rainfall` and the latest flow that exists (stage 18's, else stage 15's; in place of `chan`) | field, table rows |
| 23 | `river_trace` | S19g | field, `rainfall` (stage 18's, or the first when stage 18 did not run), roughness, tilt | `channels`, `stream_order`, polylines, widths |
| 24 | `river_carve` | S19g | field, polylines, widths, receivers, lake surface, `sea_level` | **field (the last write)**, `river_mask`, `river_floor` |
| 25 | `closing_refresh` | S20's refresh, moved, unconditional | final field, `sea_level` | `temperature`, `rainfall`, `flow_discharge` (final) |
| 26 | `flood_basalt_row` | S23 | final field, `base_raw`, table | one table row |
| 27 | `world_state` | S25 | everything | `WorldState` |

*Corrected 2026-12-22, row 3: S5 (`relief::arc_islands_sea`) writes **no field**. It reads the belt's record and the field and makes
the sea solver's values.*

*Corrected 2026-12-22, row 18: it runs on every world, and it is `refresh_climate`, not S19h's body (Ruling LC item 22).*

*Corrected 2026-12-22, row 20: the coastal pass does not read stage 18's `flow_discharge`, which is older than the ice. It
**routes its own fresh flow** over the surface it is about to cut (`carve::coastal`, S19f).*

*Corrected 2026-12-22, row 22: S23 is five stages since the C-2 preparation, and its water input comes from the climate of stage 18,
never from stage 15's flow.*

*Corrected 2026-12-22, rows 22 and 24 (LC-31, Ruling LC items 38 and 41): in this order the breach and the carve have rules of their own.
`breach_belt_valleys` also lets water pass over a corner, and `carve_graded_network` lowers a bed by the river's discharge and the distance,
no longer by a fixed drop a cell. The reference order keeps `breach_belt_pits` and `carve_channel_network`.*

After generation, unchanged: `WorldGen::absorb` (civilisation, editors), then `warm_render_inputs` (render
caches only) `[census E5, E6]`.

### 4.3 What re-runs after the last terrain writer

The last terrain writer is `river_carve`. After it:

1. `closing_refresh`: temperature, weather, flow on this rain, moisture correctors, ocean currents
   (`refresh_climate`'s order `[code]`).
2. `flood_basalt_row` (reads the final field for its site).
3. Outside generation, as today: the civilisation and the render caches read the finished `WorldState`.

Nothing else. `river_mask` and `river_floor` are written by the carve itself, so they cannot be stale.

### 4.4 Invariants for the stage-graph test

| # | Invariant | Closes |
|---|---|---|
| I-1 | With `gen.causal_tail` on, no stage after `river_carve` writes the field | b2, b3, b4 |
| I-2 | On every cell of `river_mask`, `river_floor` equals the field in the returned world | b2, b4 |
| I-3 | `temperature`, `rainfall` and `flow_discharge` are last written after the last field write, on every app world, passes on or off | b3, c3 |
| I-4 | `ice` reads a `temperature` written after the last field write before it | c4 (RX-03, app-wide) |
| I-5 | `sea_level` is written once | c1, c2 stay as named estimates |
| I-6 | With `volc.young_after_ice` on, for the planned scoria cones, stratocones and shields of stage 6 only (not domes, maars or the supervolcano's host): none of 10 000 years or more is stamped after `ice`, none younger before it; `sea_level` equals the switch-off world's | CO-2 |
| I-7 | Each seeded stream is drawn by one stage, and its draw count is equal with every switch on and off | reproducibility |
| I-8 | The volcano table's row order is equal with every switch on and off | saves, `VolcanoIndex` |
| I-9 | With every switch off the stage list equals R0's; JS goldens do not move | §7p |
| I-10 | The coast hold changes no cell of `river_mask` (it runs before the carve), and no cell that was land at the remap is water in the returned world | Q-8, Ruling IH |

*Corrected 2026-12-22, I-7: "drawn by one stage" is false for the plates. S4b draws them, and S4j draws the planet's plates again
from the same seed for a causal belt. What must hold: **no stage's draws depend on another stage having drawn; each stream is a
pure function of the seed, a salt and parameters, and its draw count is equal with every switch on and off.***

### 4.5 Stale edges that stay, each with its reason (the allow-list)

| Edge | Why it stays |
|---|---|
| First climate feeds `light_erosion` | by design: the stand-in for past climate (section 2.1) |
| `river_trace` reads rain computed before the ice and the late block; the stored rain is the closing one | bounded: the lane reports the share of river cells whose stored discharge falls under the channel threshold, expected near zero |
| `geology` is built before erosion and not updated while `geology_processes` is off in the app | census c5, Ruling CG; a later switch-on of the processes removes it (Ruling CP). Its readers were not opened here |
| `sea0`, `sea_for_scale` | named estimates of the sea level; RX-06 measures them |
| `volcanic_field` is a placement mark and never follows erosion | by design `[code]`: lithology, the pit fill and the table read where an edifice was placed |
| `fill_edifice_pits` after the carve | **only if** CO-7's flank-lake bar fails with the fill before the carve; then it is one named exception and `river_floor` is re-synced after it |

*Corrected 2026-12-22: this list was not complete. Missing were `flow_discharge <- rainfall` (S19h weights the discharge by the first
rain) and `river <- geology`, both only in the reference's order, and, in the causal order, `volcanoes <- rainfall` (a maar is
placed by the rain on the eroded land). The `geology` row's reason is also untrue for karst, which writes the column under its own
switch. **The full, tested list is `cartalith-native/crates/cartalith-engine/tests/stage_graph.txt`.***

---

## 5. Build plan for R1.5

**Basis (decided, Ruling LC item 10):** T8 lands first. `generate_terrain_inner` is already a list of named
stage functions proven identical to R0, with `stage_graph.txt` recorded. Every step below **moves or changes
named stages**; none re-shapes the big function.

**Rules for every step.** One commit per verified step, explicit paths only. A switch is added **off
everywhere** first, with proof that every digest is unchanged; it is turned on in
`cartalith_engine::params::defaults` in a **separate** commit that carries the evidence, the `RE-BASELINED`
comments and one `DECISIONS.md` §7p line. Parity digests and JS goldens must not move at any commit. Each new
test is shown to fail on a mutant that removes the change, re-run in isolation. Every brief carries Ruling BK
(annotation), the ponytail rule and the `MISTAKES.md` rows for changing generated output, quoting timings and
reading drainage only on a drained surface. Timings: PC only, median [min..max]. Lanes are serial where they
share a measure (lake counts, flank lakes, belt measures).

| Step | What | Model | Proof and evidence |
|---|---|---|---|
| C-1 | Move `resistance` ahead of `orogen_relief` (identity) | Sonnet high | every digest unchanged, app and parity; `stage_graph.txt` updated |
| C-2 | **The tail**, behind `gen.causal_tail`: stages 17 to 26 of section 4.2. One change that carries Q-1, Q-2, RX-01 and RX-03 | **Opus xhigh**; verifier Sonnet high | invariants I-1 to I-5, I-9, I-10 as tests; lake counts before and after (parked row 1); flank 1-3-cell lakes (Ruling CO); river comb per flank (Ruling KS (e)); ocean cells on river paths; outlet agreement; DEM coast metrics; hypsometry curve; moat counter-slope re-measured, not fixed (parked row 5); every lava bench still reached by a flow traced on the final field; frames at four zooms; timing |
| C-3 | RX-02 / Q-8 as a measurement: river cells the coast hold lifts, before and after C-2 | Sonnet high | the count, and DEM coast metrics not worse; no exemption code if the count is zero after |
| C-4 | The Q-9 relief lane (already ruled): relief outside the drawn belts reads the rock, as built the belt's stage 6 column (section 3.1) | **Opus xhigh** (its own lane) | its own bars; **flag** the moat, lake-loss and BR-6 overlaps |
| C-5 | Volcano age formula, behind `volc.age_weathering` (CO-1, CO-3, CO-5): `Edifice::new`, `Edifice::add_at`, `stamp_one_volcano`, `reprofile_calderas`, `stamp_supervolcano`, `late_kinds`, and the deep-zoom furrows (`edifice_furrows`, `render::add_tile_furrows`) | **Opus xhigh** (calibration to cited values and image bars) | section 3.2 (with its four duties), 3.4, 3.6 evidence; I-7, I-8 |
| C-6 | Craters, behind `crater.own_age` (CO-4, CO-10): `stamp_craters`, `crater_degradation_tau`, the `level_land` protect mask | Opus high | section 3.5 and 3.11 evidence; the calibration sheet with sources goes to the owner before a constant is pinned |
| C-7 | Young volcanoes after the ice, behind `volc.young_after_ice` (CO-2), **only if approved**, last and alone (as built: section 3.3) | **Opus xhigh** | section 3.3's five duties; I-6 |
| C-8 | RX-04: civilisation reads the rock column, once the terrain has stopped moving `[review §8]` | as the R1 design sets | its own |
| C-9 | **Re-record every baseline, once** | Sonnet high | below |

The order C-2, C-4, then the feature steps follows the review's order `[review §8]`. C-5 and C-6 touch only
the terrain crate and two stage functions, so after T8 they are file-disjoint from C-2 and C-4; they stay
serial because they share the flank-lake and lake-count measures.

**Which gates move, and what is re-recorded at C-9.**

| Gate | Moves? |
|---|---|
| JS goldens | **never** |
| G0-a switch dump | four new keys (plus the Q-9 lane's): on in the app dump, off in the engine dump |
| G0-b world digest | `terrain=` and `civ=` move on every app world at each switch-on commit; the parity digests do not. Per-step digests are kept as evidence |
| G0-c stage trace, `stage_graph.txt` | the app order becomes section 4.2; the parity order is R0's |
| G0-d save re-save | a save without the new keys re-saves as loaded; no new saved field (ages already ride `volcanoes[].years`; craters have no table) |
| G0-e `#[func]` contract | unchanged: the switches are hidden |
| G0-f GUI frames | every frame that shows a map is re-recorded; the others must not move |
| R0 stage timings | re-recorded; compared with Q-2's 10 % |
| Bars with pins | re-measured and re-accepted where they read the final field: Ruling CO (flank lakes), CU (belt hollows), CX and DJ (volcano bars, crater lakes, maar and dome counts), IH (coast, hypsometry), KQ (c) (frozen land), the CB bars, lake counts |

---

## 6. What was not read, and what is uncertain

**Not read (so nothing here rests on them):**

- The bodies of the ice kernels (`glacial_kernel_to`, `glacial_kernel_rows`, `glacial_ela_rows`),
  `belt::dissect::dissect`, `orogen::breach_belt_pits`, `apply_orogen_relief`, `carve_channel_network`,
  `supervolcano_site`, `stamp_supervolcano` (doc comments and call sites only), the deep-zoom furrow law
  (`edifice_furrows`, `render::add_tile_furrows`), and the lava-flow trace's call sites.
- `cartalith-godot/src/volcano_look.rs` and the other render readers of the volcano table (file list only):
  how the map colours a volcano by age is not described here.
- `compute_civilisation`, `WorldGen::absorb`, `staleness::recompute_stale`, `pipeline_stage_graph` (the census
  was relied on). What a user's edit after generation re-runs is outside this design.
- `DECISIONS.md` §7p's own text (the rule is taken from `CLAUDE.md` and the brief), Ruling DJ's full text
  (archived; headline only), `HEIGHT_DISTRIBUTION_SCOPE.md` and `RIVER_REALISM_SCOPE.md` (headings only),
  `CRATE_GRAPH_TARGET.md`, `REFACTOR_DESIGN_REVIEW.md` outside sections 8 and 9, `SAVEFILE_COMPAT.md` outside
  the `volcanoes` and crater rows.
- Ruling LC item 10 itself: its content is as the coordinator relayed it.

**Uncertain, in order of how much rests on it:**

1. **Nothing was run.** Every visible change, and the statement that lake counts "can move", is a prediction.
2. **The time estimate** is a count of weather call sites and a recorded stage median, not a timing.
3. **The 10 000-year line.** It is the code's and the research's youngest band, used here as "after the ice".
   What time the ice pass stands for was not read from its kernel; the line is a judgement.
4. **The age formula's numbers** (section 3.2's table) and the **crater calibration** (section 3.5) are
   judgements until the lane checks each cited value; citations marked "to verify" are from memory.
5. **Whether the carve still re-cuts volcano-flank hollows** (Ruling CO's reason for a late fill). The carve's
   doc lists four rules against pits; whether they were written before or after Ruling CO was not checked.
6. **Maars and domes without `chan`.** The wet-site test's new water input moves some maars; whether domes use
   `chan` in the same way was taken from the review, not re-read.
7. **Declared reads and writes** in section 4.2 are from reading, not from the stage trace.
8. **The share of young volcanoes** (about four in ten) is derived from the age map at the default
   `volc.age`; hotspot chains add older members, so a world's own share differs.
9. **Old volcano tables without `years`** do not arise in generation (new worlds always record it), but the
   lane must never read a missing age as age zero.

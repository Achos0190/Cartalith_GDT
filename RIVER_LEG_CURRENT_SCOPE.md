# River legs: current from discharge and slope, distance along the drawn river (Ruling IM)

Scope of 2026-11-30, for owner Ruling IM (2026-11-29, `LARGE_ITEM_RULINGS.md`): *the current from discharge and slope
together, upstream on a flowing river always costing something, distances measured along the drawn river; measure first;
behind a hidden §7p switch, new journeys only. After Ruling IL.* This document **defines** milestones IM-0 to IM-6; it
does not track them (`cartalith-native/docs/STATUS.md` does). IM-0, the measurement, is done here: the harness is
`cartalith-godot/src/river_leg_current_census.rs` (`measure_river_leg_current`, `#[ignore]`, pins nothing) and its
output is `cartalith-native/docs/evidence/river-leg-current-2026-11-30/`.

Evidence tags: **[M]** measured in this pass by the command in §2; **[C]** cited, source named; **[R]** recalled from
the literature, to be confirmed against the source before a constant is pinned on it; **[J]** a labelled judgement.

## 1. What ships, read at the symbols — and where the row's diagnosis is wrong

The `OUTSTANDING_WORK.md` row and the brief this pass was given say the planner's river current "comes only from slope"
(`cartalith_civ::jp_river_condition`, 8 and 35 m/km), so "a big slow lowland river reads Neutral both ways and upstream
costs nothing". **On a channel that is not what the code does**, and the measurement in §2 agrees with the code:

- A channel stage's condition is set in `jp_derive_stages_legs` (the `c.cat == "river"` arm) by
  `JpWorld::channel_score` — the step-weighted mean of `cos(travel, flow) x river_class::magnitude(discharge)` over the
  stage's channel points — banded by `river_class::condition_from_score` at the sea condition's 0.25 / 0.60 edges
  (Ruling CD item 1). `jp_river_condition` (the slope rule) is only the **fallback**, for a stage with no channel point
  of known direction: a lake margin, or a River Transport point off the network.
- `river_class::magnitude` is `min(1, ln(Q/T + 1) / 5)` (the router's crossing magnitude). It reaches the 0.25 edge at
  `Q/T = 2.49` and the 0.60 edge at `Q/T = 19.1`, and saturates at `Q/T ≈ 147`. A cell is navigable only from Strahler
  order 3 (`river_class::NAVIGABLE_ORDER`), and an order-3 cell already carries a median 29-46 times the river
  threshold on these worlds [M]. So **almost every navigable kilometre reads Strong**: 1.40 downstream and 0.55
  upstream (`jp_route_lookup`'s `"river"` row), whatever its slope.
- **Slope plays no part** on the channel path. A 0.3 m/km lowland trunk and a 15 m/km mountain reach of the same
  discharge get the same factor. The bed gradient enters only `river_class::channel_terrain` (Rapids at 35 m/km,
  Moderate at 8 m/km), which is the terrain row, not the current.
- **The factor multiplies the hull's own speed** (`jp_calc_water_ex`: `ship.speed_kmh x hours x t_mod x r_mod x ...`).
  A 2 km/h River Barge and an 11 km/h Longship are both slowed to 0.55 of their speed by the same river, so the current
  is not a speed at all, and a hull can never be stopped by a current it cannot stem. Every one of the 51 offers
  measured in §2 recommends the Longship [M].
- Where Neutral does occur it is real and the row's complaint holds there: the slope fallback reads 67-84 % of
  navigable km Neutral [M] (it would if it were used), and two offered stages read Neutral on the channel path [M]; with
  the magnitude saturated there, the low score can only come from a low `cos`, a stage whose travel runs mostly across
  the flow (inferred, not traced). On those, upstream costs nothing.
- **Distances.** `river_stretch::jp_river_candidates` walks the planner's own channel chain
  (`fresh_river_channels_with`, the receiver tree `JpWorld::river_net` carries) and measures `channel_km` as the sum of
  cell steps (`step_km`). The map draws a different object: `river_geometry_any` → `river_geometry_uncached` →
  `river_draws(1)`, i.e. `cartalith_hydrology::river_entities` over `ws.stream_order` / `ws.channels`, smoothed by
  `river_render_polyline` (RDP at 0.5 cell, then the way spline) and displaced by `river_meander::display_meander`.
  `urban_bridge::drawn_river_runs` hands those runs to the towns (only under `urban_river_smooth`).

So Ruling IM's three asks stand, but restated against the code: **(a)** the current must read slope as well as
discharge, and must stop saturating at order 3; **(b)** it must be a speed added to or taken from the hull's speed
through the water, so upstream always costs on a flowing river and costs most for the slowest hull; **(c)** a leg must
be measured on the river the map draws: today it walks the same river through cells up to one cell to the side (§2.2),
and measures 2-6 % short of the drawn, meandered line.

## 2. Measurement (IM-0)

Command (release, alone): `cargo test --release -p cartalith-godot --lib river_leg_current_census -- --ignored
--nocapture --test-threads 1`, with `IM_ROUTES=30` for the five-seed run and `IM_SEEDS=483920,912345 IM_GW=2048
IM_ROUTES=12` for the app-resolution run. Worlds: `params::defaults()` through `fh_r2_baseline::generate_world` (Ruling
IL on, the peak resolved as the app does), 800 km wide, six factions; seeds 483920, 912345, 246371, 83744, 51203 at 384 x
246 (2.08 km cells) and 483920, 912345 at 2048 x 1311 (0.39 km cells). Logs: `run_384_800km.txt`,
`run_2048_800km.txt`, `run2_*.txt` (adds the 20 km reach slope and the one-cell match), `run3_*_reach{50,100}km.txt`
(`IM_REACH_KM=50` / `100`) and `run4_*.txt` (adds why a step reads flat; every other line identical to `run2_*`) in `cartalith-native/docs/evidence/river-leg-current-2026-11-30/`.
Each navigable cell is weighted by its step km to its receiver. All [M].

### 2.1 Today's condition over the whole navigable network

Straight downstream (straight upstream mirrors it: `condition_from_score` is symmetric).

| seed, grid | navigable km | Strong | Mild | Neutral | slope-only fallback would read Neutral | bed step <= 0 m/km |
|---|---|---|---|---|---|---|
| 483920, 384 | 1 262 | 1 125 (89 %) | 137 | **0** | 1 025 (81 %) | 9.9 % |
| 912345, 384 | 1 786 | 1 655 (93 %) | 131 | **0** | 1 497 (84 %) | 4.4 % |
| 246371, 384 | 1 787 | 1 553 (87 %) | 234 | **0** | 1 329 (74 %) | 9.1 % |
| 83744, 384 | 1 386 | 1 159 (84 %) | 226 | **0** | 1 026 (74 %) | 8.9 % |
| 51203, 384 | 1 839 | 1 485 (81 %) | 354 | **0** | 1 408 (77 %) | 30.8 % |
| 483920, 2048 | 1 829 | 1 530 (84 %) | 299 | **0** | 1 251 (68 %) | **62.4 %** |
| 912345, 2048 | 1 968 | 1 682 (85 %) | 287 | **0** | 1 324 (67 %) | **56.1 %** |

Every Mild km is order 3; every order-4 and order-5 km is Strong. By discharge bin (483920, 384): `Q/T < 19.1` 137 km
all Mild, `19.1-147` 1 069 km all Strong, `>= 147` 57 km Strong. km-weighted medians by order (384-wide, range over the
five seeds): order 3 `Q/T` 29-46, bed step gradient 2.3-3.4 m/km; order 4 `Q/T` 86-255, 1.4-2.7 m/km. At 2048 wide the
median single-step gradient is **0.00 m/km** at every order: over half the navigable km steps onto a cell no lower than
itself (the filled, routed surface quantises a gentle bed into flats and steps). A per-cell slope is therefore not a
slope the model can use; §3.4 reads it over a reach.

**Reading the slope over a reach** (the drop from a cell to the first cell `L` km down its receiver chain, over the
distance walked; `run2_*.txt`, `run3_*_reach{50,100}km.txt`). Share of navigable km whose slope is still `<= 0`:

| seed, grid | single step | L = 20 km | L = 50 km | L = 100 km |
|---|---|---|---|---|
| 483920, 384 | 9.9 % | 2.4 % | 4.2 % | 4.1 % |
| 912345, 384 | 4.4 % | 1.0 % | 0.4 % | 0.4 % |
| 246371, 384 | 9.1 % | 5.3 % | 2.7 % | 2.7 % |
| 83744, 384 | 8.9 % | 3.2 % | 0.2 % | 0.2 % |
| 51203, 384 | 30.8 % | 25.0 % | 18.7 % | 14.6 % |
| 483920, 2048 | 62.4 % | 51.4 % | 39.2 % | 30.7 % |
| 912345, 2048 | 56.1 % | 46.7 % | 42.1 % | 42.6 % |

Why a step reads flat (`run4_*.txt`): **none** of it is the planner's metres clamping at sea level (`JpWorld::height_m`'s
`max(0)`: 0 km on every world). At 384, 21-566 km per world are steps between cells of exactly equal `ws.field` and 0-96
km step **up** (the receiver tree is routed over the filled, tilted routing surface, `routing_view_with`, not over
`ws.field`); at 2048, 917-1 053 km per world are exactly equal field values and 89-187 km rise. So the world's height
field holds long, exactly level flats under the navigable channels, much more of them at the app's resolution. Their
cause (depression filling, the channel carve's floor lock `ws.river_floor`, or Ruling IL's remap) is **not measured
here**; it is IM-1's first question, since it decides where the model's slope can come from.

With the 20 km reach the Manning candidate's km-weighted median on order 3 is 1.5-2.3 m/s at 384 wide but 0.56-0.93 m/s at
2048 (1.0 at 50 km, 1.4-1.7 at 100 km), and order 4 and 5 at 2048 stay at the slope floor (0.17-0.41 m/s) even over 100 km.
**No reach length makes the field's slope grid-independent on these worlds**; §3.4 takes that into account.

### 2.2 Drawn line against grid cells

| seed, grid | drawn runs' grid km (all orders) | smoothed / grid | smoothed + meander / grid | planner cells on a drawn run's cell | within one cell of one |
|---|---|---|---|---|---|
| 483920, 384 | 15 580 | 0.992-0.996 | 1.037-1.042 | 66.0 % | 99.8 % |
| 912345, 384 | 13 580 | 0.992-0.995 | 1.034-1.042 | 66.2 % | 99.2 % |
| 246371, 384 | 16 550 | 0.983-0.995 | 1.024-1.044 | 62.8 % | 97.6 % |
| 83744, 384 | 14 839 | 0.989-0.993 | 1.029-1.043 | 63.9 % | 100.0 % |
| 51203, 384 | 16 011 | 0.985-0.993 | 1.023-1.041 | 57.7 % | 98.4 % |
| 483920, 2048 | 15 400 | 0.993-0.996 | 1.048-1.061 | 60.9 % | 98.0 % |
| 912345, 2048 | 15 701 | 0.994-0.996 | 1.059-1.061 | 55.3 % | 95.3 % |

(Ratio ranges are over the run-order bins `<3`, `3`, `4`, `5+`.)

The drawn curve is **within 1-2 % of the grid length** smoothed (it cuts corners) and 2-6 % **longer** with the display
meander (which only wanders inside the traced cells; its wavelength is fixed when no widths are passed, as here — the app
passes the width profile, which lengthens the wavelength, so the app's ratio sits at or below these). Only 55-66 % of
the planner's navigable cells are exactly a cell the map draws a river through, but 95-100 % are within one cell of one:
**the planner walks the same rivers, up to a cell to the side of the drawn line** (its chain is `fresh_river_channels_with`'s
receiver tree, the map's is `ws.channels`; the two step through neighbouring cells). For the candidate stretches along
the routes, 25-49 % of a stretch's cells are exactly on the one drawn run that holds most of them (an exact-cell count,
so a lower bound on the match); on that matched span the drawn (meandered) length is a median 1.02-1.06 of its grid
length (p10 0.97-1.03, p90 1.06-1.09). So the distance part of Ruling IM moves a leg's km by about +2 to +6 % and puts
its dash on the drawn line instead of up to a cell beside it.

### 2.3 The stretches offered today

On 30 walking routes per world at 384 (pairs of the 16 most populous places, 3-25 % of the width apart, as
`way_join_census` picks them) and 12 at 2048:

| | 384, five seeds | 2048, two seeds |
|---|---|---|
| candidates (`jp_river_candidates`, the corridor and floor `jp_river_offers_bounded` uses) | 262 (101 down, 161 up); 11 371 channel km | 39 (16 down, 23 up); 1 204 km |
| candidate km reading Strong (either way) | 10 607 (93 %) | 1 204 (100 %) |
| candidate km reading Neutral | 0 | 0 |
| offers (an exact re-plan saves >= 0.05 d) | 37 (27 down, 10 up) | 14 (6 down, 8 up) |
| offer stages by condition | Strong Down 121, Mild Down 3, Neutral 2, Mild Up 22, Strong Up 23 | Strong Down 60, Mild Up 17, Strong Up 50 |
| recommended hull | Longship 37 of 37 | Longship 14 of 14 |

An upstream stretch is offered when the Longship's 11 km/h x 0.55 (6 km/h) beats walking; nothing in the model says
whether that hull, oared upstream against a 2 m/s current (§3), would move at all.

## 3. The model: current from discharge and slope, boat speed through the water

### 3.1 Current speed from discharge and slope

Two standard results, used together:

- **Downstream hydraulic geometry** (Leopold and Maddock 1953, USGS Professional Paper 252 [C] for the form: width,
  depth and velocity vary with discharge as power functions, `w = a Q^b`, `d = c Q^f`, `v = k Q^m`, with `b + f + m = 1`).
  The widely quoted downstream means are `b ≈ 0.5`, `f ≈ 0.4`, `m ≈ 0.1` [R: from the paper's summary tables, to confirm
  against the text]. The port already uses `w ∝ Q^0.5` for the drawn width (`RIVER_REALISM_SCOPE.md`). `m ≈ 0.1` says
  velocity rises only slowly downstream: the falling slope nearly cancels the growing depth.
- **Manning's equation** (Manning 1891; Chow 1959, *Open-Channel Hydraulics*, for the roughness tables [R]):
  `v = R^(2/3) S^(1/2) / n`, SI units, with the hydraulic radius `R ≈ d` for a wide channel, `S` the energy slope (the bed
  slope for steady uniform flow) and `n` Manning's roughness: about 0.025-0.033 for clean straight natural channels,
  0.033-0.045 for winding ones, higher for weedy or bouldery beds [R: Chow's table 5-6].

Combining them gives the candidate: **`v_c = (c Q^f)^(2/3) S^(1/2) / n`**, i.e. `v_c ∝ Q^0.27 S^0.5`, with `Q` in
m³/s. The harness's labelled values (`river_leg_current_census::manning_current_ms`): `c = 0.27`, `f = 0.4` (a 2 200 m³/s
river — the Rhine's mean at the Dutch border [R] — gets ~6 m depth), `n = 0.035`, and `Q` from the effective catchment
(`discharge x cell_km²`, `get_rivers`' `catchment_km2`) times 0.01 m³/s/km² (10 L/s/km², ~315 mm/yr runoff) [J]. Sanity
checks [R, figures recalled]: the lower Rhine (Q ~2 200 m³/s, S ~1e-4, d ~6 m) gives ~1.0 m/s against an observed
~1-1.5 m/s; the lower Mississippi (Q ~17 000, S ~5e-5, d ~12 m) ~1.1 m/s against ~1-2 m/s; a 10 m³/s mountain stream at
S = 0.02 ~3 m/s. Order of magnitude right at both ends, which is all a travel model needs.

On today's worlds (§2.1) this gives km-weighted medians of 1.6-2.1 m/s on order 3 at 384 wide, and a p10 of 0.1-1.3
m/s: **a spread from slack to fast that the five-band factor cannot express**. At 2048 wide the single-step slope
collapses it to the floor (p50 0.13-0.17 m/s), and a reach alone does not restore it (§2.1), which is why §3.4's slope
ladder is part of the model, not a tuning.

Why not keep `magnitude` and add slope to it: `magnitude` is a log of `Q/T`, a ratio to a grid-dependent threshold
(`river_flow_thresh` moves with grid size: 37.8 at 384, 1 074 at 2048 on the same 800 km), so it has no unit and no
physical scale. A speed in m/s is comparable with the hull's km/h, which is what (b) needs.

### 3.2 Boat speed through the water, and upstream always costing

A boat moves at its speed through the water `v_h` (the hull table's `speed_kmh`: River Barge 2, Keelboat 4, River
Galley 5, Fishing Vessel 8, Longship 11) plus the current along its heading. Over ground, for a leg at angle `θ` to the
flow (`cos θ` is what `channel_score` already computes):

**`v_g = v_h + v_c cos θ`**, floored by the slowest way a crew still makes headway upstream (§3.3).

- Downstream `v_g > v_h` always; upstream `v_g < v_h` whenever `v_c > 0`, so **upstream on a flowing river always costs**,
  and costs the slow hull the most (a 1 m/s = 3.6 km/h current takes 90 % of a Keelboat's 4 km/h, 33 % of a Longship's).
  This is the ask in (b), and it is what the multiplier cannot do.
- A still channel (`v_c = 0`) reads exactly neutral, by arithmetic, not by a band.
- The five condition names stay as **labels** for the planner's text (banded on `v_c cos θ / v_h`, so the label means the
  same thing for every hull), never as the speed.

### 3.3 When the current beats the hull: tracking

Historically a boat that could not row or sail against a current was hauled from the bank (tracking, the cordelle), poled,
or warped. The Lewis and Clark keelboat ascending the Missouri in 1804 averaged about 15 miles (24 km) a day by the
National Park Service's account, with good days of 14-20 miles and bad days of 4-5, the pace depending on wind and on
hauling along the bank (NPS, Jefferson National Expansion Memorial, "Corps of Discovery"; npshistory.com, *Lewis and
Clark*; Reclamation's Lewis and Clark pages give 5-20 miles, 14 a good day) [C]. The candidate: where `v_h + v_c cos θ`
falls below a **tracking speed** `v_t` the leg goes at `v_t` with the hauling crew's day, `v_t` = 1.5 km/h on a
12-hour day (~18 km/day, the middle of the Missouri figures) [J, from the cited range]; where the leg also has rapids
(`River with Rapids`), the existing `invalid_water` rules stand. Rapids upstream become a portage, which the planner
already has.

### 3.4 The slope the model reads

The single-cell bed step is unusable: 4-31 % of navigable km at 384 and 56-62 % at 2048 step onto a cell no lower, and a
reach does not cure it at the app's resolution: 31-43 % of km is still `<= 0` over 100 km at 2048 (§2.1). The slope the
model reads is therefore a **ladder**, each rung said in the leg's trace:

1. **The reach slope** over `REACH_KM` = 20 km down the receiver chain [J], where it is positive.
2. Else **the slope from the cell to its run's mouth** (the drawn run's last point, its own height against the cell's,
   over the arc length between): a river that reaches the sea or a lake drops over its course even where the field is
   level for tens of km. *Not measured in this pass*; IM-1 measures how much of the network it leaves at `<= 0`.
3. Else the floor `S_MIN` = 1e-5 (0.01 m/km, about the lower Amazon's gradient [R]), and the trace says "level reach,
   floor slope" — so a flowing river never reads zero, and the floor is never presented as a measured slope.

If IM-1 finds the flats are an artefact of generation (the carve's floor lock or the remap), the right fix is upstream of
the planner and is the owner's call (Q8); this scope does not change generation.

**As built** (`JpWorld::channel_slope`): IM-1 found the flats are the carve's (Q8's default kept: read round them), and the
ladder became bed reach, bank reach (the lowest uncarved land in the 3 x 3 neighbourhood), bed to mouth, floor. Ruling IO
moved the planner onto the map's (carved) network and 31-36 % of navigable km at 2048 read the floor. **Ruling KI**
(owner 2026-12-13, "Better reading", no generation change; per journey, `JpPlan::river_reading_ki`) reads the bank in the
nearest ring holding uncarved land out to `river_class::BANK_RING_KM` (2 km; at 2048 on 800 km the carve reaches 1-2
cells past the channel, so the 3 x 3 bank was carved on about half the network) and adds a fourth rung, the bank to the
mouth, before the floor. A longer reach was not chosen: IM-0's `run3_*_reach50km` / `reach100km` left 31-43 % of km at
`<= 0` at 2048, because the bed itself is level there; the valley beside it is not.

## 4. Distance along the drawn river

A leg's km, its stage chunking and its drawn dash must come from **one line: the drawn run** (`river_geometry_any`'s
`DrawnRun::pts`, the curve the map, tiles and exports rasterize). The design:

1. **Stretches are found on the drawn runs**, not on `fresh_river_channels_with`'s chain. Each drawn run carries its
   traced cells (`River::pts`), orders and discharge per point (`DrawnRun::orders`, `DrawnRun::discharge`), so the
   navigability gate (order >= 3, land) and the current inputs are available on the run itself. The planner's chain is
   within one cell of a drawn run on 95-100 % of its cells (§2.2), so the stretches found are the same rivers; what
   changes is that the leg's points and its dash are the drawn line's, not cells beside it.
2. **km are arc length along the drawn curve** between the stretch's entry and exit, on the curve as drawn (smoothed and
   meandered; the meander is part of the drawn line, Ruling ER part B). §2.2's ratio says this moves a leg's km by
   about +2 to +6 %; the gain is that the dash on the map, the km in the card and the days agree.
3. **The planner's routing network is unchanged** (superseded by Ruling IO item 4, 2026-11-30: with the same switch,
   River Transport routing and the planner read the map's network too; `JpWorld::for_journey`, `RouteInputs::build`). The router's mixed-domain discount and `JpWorld::channel_at` for River
   Transport keep reading `river_net` (Ruling CD item 1, F6's cache): this scope changes river **legs** (Ruling EU item 3)
   and the channel stage's current, not routing. Unifying the two networks is a separate question (owner question Q5).
4. **A loaded save has no drawn network** (`river_draws` returns `None` for `WorldSource::Loaded`). There a leg keeps the
   grid measure and says so in its trace — never a zero-length or invented line.

## 5. The §7p switch plan

- **One hidden switch, `jp_river_current_im`** (name a judgement), in `params::NOT_OFFERED` and
  `param_catalogue::EXCLUDED`: on in `cartalith_godot::params::defaults()`, off in `cartalith_engine::WorldParams::defaults()`,
  off when absent on load. It reaches the planner as a `JpWorld` flag beside `measure_slope`, so `cartalith-civ`'s planner
  tests and every JS golden see it off by construction.
- **New journeys only.** The flag is also written **into each saved journey** (`JpPlan`, a new optional field; absent =
  off) when the journey is created, and a saved journey plans with its own value, not the world's. A journey made before
  the switch replays bit for bit; a new one gets the model. This is the "new journeys only" of the ruling, and the
  precedent is the per-leg override fingerprints the planner already stores.
- **Switch off is identity by control flow**: with the flag off `jp_derive_stages_legs`, `jp_calc_water_ex`,
  `jp_river_candidates` and `jp_river_offers` take today's branches; no arithmetic is shared with the new path.
- **No generation output moves**: the switch reads the world, never writes it. The 12 ignored baseline tests
  (`fh_r2_baseline::`, `g1_baseline::`) must hold, and are run to show it.

## 6. Bars (numbers from §2)

Measured by re-running `measure_river_leg_current` with the switch on, on the same seven worlds, plus the unit tests named.

| bar | today [M] | target |
|---|---|---|
| B1 upstream always costs: navigable km where the upstream factor (`v_g / v_h`) is >= 1 for any hull | 0 km straight up a channel (2 offered stages read Neutral); the slope fallback would read 67-84 % Neutral | **0 km on every world, every hull**, including stages whose channel score falls to the fallback |
| B2 the current reads slope: km-weighted Spearman between `v_c` and reach slope within each order and `Q/T` bin | undefined (the factor is constant at Strong on 81-93 % of km) | **>= 0.5** in every bin holding >= 50 km |
| B3 the current reads discharge: same, `v_c` against `Q` at fixed slope bin | the factor is constant above `Q/T` 19 | **> 0** in every bin holding >= 50 km (expected weak: `m ≈ 0.1-0.3`) |
| B4 plausible speeds: km-weighted p10 / p50 / p90 of `v_c` at 384 and 2048 | n/a (no speed) | p50 within 0.5-2.5 m/s, p90 <= 4 m/s, p10 >= 0.1 m/s at both grid widths, and the two widths' p50 within a factor 1.5 of each other on the same seed (the slope must make the model grid-independent; today's single-step reading differs by 13-16x) |
| B5 hulls are told apart: share of offers recommending the Longship | 51 of 51 | **< 80 %**, with at least one upstream offer on the five seeds recommending tracking or declining for a slow hull |
| B6 legs on the drawn line: share of a leg's points on its drawn run | 25-49 % of candidate cells exactly on one run (95-100 % of planner cells within one cell) | **100 %** with the switch on; leg km equal to the drawn arc to 1e-9 km |
| B7 leg km change: per-leg drawn km / today's grid km | 0.97-1.09 (matched spans) | reported, not gated (it is the measure that changes) |
| B8 switch off moves nothing: plans with the flag off against the tree before IM-2, on the same worlds | — | bit-identical (hash of every stage's km, condition and days) |
| B9 saved journeys replay: a journey saved before the switch, loaded with it on | — | bit-identical plan |
| B10 no generation output moves | — | the 12 ignored baseline tests hold; JS goldens untouched |

## 7. Milestones

- **IM-0 — measure.** Done in this pass: §2, the harness, the evidence folder.
- **IM-1 — the current model, pure.** `river_class::current_ms(q_m3s, reach_slope)` and `river_class::reach_slope(...)` with
  their constants, each named to its source; unit tests pinning literals from §3.1's sanity checks (Rhine, Mississippi,
  mountain stream) and a mutant per constant. No caller yet. First, trace the exactly level channel flats of §2.1 to the
  step that makes them (Q8), and measure §3.4's rung 2 (slope to the run's mouth). Bars: B4 on the harness.
- **IM-2 — ground speed and tracking.** `jp_calc_water_ex` gains the additive path behind the flag: `v_g = v_h +
  v_c cos θ`, the tracking floor, the label banding; the trace names the current in km/h. Bars: B1, B3, B5, B8.
- **IM-3 — the flag and the journey record.** `jp_river_current_im` in params, the catalogue exclusion, `JpWorld` flag,
  the per-journey field in the save and its absent-means-off load, the round-trip test. Bars: B8, B9, B10.
- **IM-4 — stretches on the drawn runs.** `jp_river_candidates` over `DrawnRun`s handed in through `JpWorld` (a new
  optional slice; `None` keeps the grid chain, as on a loaded save), arc-length km, entry and exit on the drawn curve.
  Bars: B6, B7.
- **IM-5 — the planner's forms.** The River stretches group and the leg card show the current in km/h and "tracking"
  where it applies, on desktop, tablet and phone; windowed probes with real input and frames looked at
  (`cartalith-playtest`). `cargo test` cannot see this.
- **IM-6 — re-measure and record.** The harness with the switch on, all bars, STATUS and the evidence folder.

## 8. Risks

- **Discharge has no unit.** `flow_discharge` is a rainfall-weighted cell count; the m³/s conversion is a labelled
  judgement (0.01 m³/s/km²) and the depth coefficient another. B4 bounds the result, not the constants; if a later
  ruling changes rainfall or `river_density`, the speeds move with it.
- **The field is level under much of the network at 2048** (§2.1), so the speeds rest on rung 2 of §3.4's ladder there,
  which is unmeasured; B4's grid-independence bar may fail until Q8 is answered.
- **The reach can leave the river.** A 20 km walk down the receiver chain can run into a lake or the sea; the walk stops at
  the chain's end, which on a short coastal river is a short reach. Measured as part of IM-1.
- **Two networks stay two** (until Ruling IO item 4 made them one, 2026-11-30). IM-4 moves legs onto the drawn runs while River Transport routing keeps `river_net`, up to a
  cell to the side; a journey could show a leg on the drawn line and a River Transport stage a cell beside it. Q5 asks
  whether to unify.
- **Longship dominance is partly the hull table**, not the current: 11 km/h on a river is the reference's figure. B5 may
  need the owner's view of the table, not only this model.
- **Tracking needs a bank.** A gorge or a delta has no towpath; the floor applies everywhere in this scope (Q3).

## 9. Owner questions, with defaults (the work proceeds on the defaults)

- **Q1 — the current model.** Manning with downstream hydraulic geometry, `v_c ∝ Q^0.27 S^0.5`, as §3.1. *Default: yes.*
- **Q2 — the constants.** `n = 0.035`, `c = 0.27`, `f = 0.4`, 0.01 m³/s/km², reach 20 km, `S_MIN` 1e-5. *Default: these,
  each re-checked against its source at IM-1.*
- **Q3 — tracking.** A floor of 1.5 km/h on a 12-hour day where the current beats the hull; rapids stay a portage; no
  "no towpath" terrain. *Default: yes.*
- **Q4 — the meander counts.** Leg km along the drawn curve including the display meander (it is the line the map shows).
  *Default: yes.*
- **Q5 — one river network.** Should River Transport routing also move onto the drawn runs (one network for routing,
  legs and the map)? *Default: no, not in this scope; a later measured proposal.* **Answered yes by Ruling IO item 4 (2026-11-30).**
- **Q6 — labels.** Keep the five condition names as labels banded on `v_c cos θ / v_h`. *Default: yes.*
- **Q7 — a loaded save.** Without a drawn network a leg keeps grid km and says so. *Default: yes.*
- **Q8 — the level flats.** If IM-1 traces §2.1's exactly level channel flats to a generation step, fix it there (a
  generation change, its own §7p switch and re-baseline) or keep reading round it with §3.4's ladder? *Default: read round
  it (no generation change in this scope); report the cause to the owner.*


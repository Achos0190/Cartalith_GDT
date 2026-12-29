# Coastal setback: research, engine mapping and a proposed rule

> **Lean since 2026-11-29 (Ruling IG).** The original (1 134 lines, with every cited example, the CS-0 tables and the as-built narration) is frozen as `archive/COASTAL_SETBACK_RESEARCH_2026-11-29.md`. Kept: the Summary (0), the proposed rule and bars (3), milestones (4), owner questions (5), sources (6), the CS-0 verdict (7.7) and the built bars (8.3). **Open:** CS-3's landings (`OUTSTANDING_WORK.md`, Ruling HS leftovers).

**Research and design only, 2026-11-23.** This document defines; it does not
track. Status lives in `cartalith-native/docs/STATUS.md`.

**Why it exists.** The open row in `OUTSTANDING_WORK.md` read *"Ruling FK
leftovers: harbours still over 23 m from water (483920 #5 at 384, #10 at
2 048); hamlet 154:136 about 400 m inland"*. The owner answered it on
2026-11-23:

> "This isnt necesarily bad. Sometimes coastal settlements where built a bit
> off the coast for good reasons; less influence from storms, not near a
> cliff. Whilst retaining access as they arent beyond walking distance. Maybe
> Sonnet or Opus can provide a bit of research to support this and help in
> building code around it."

The owner then set the scope:

- *"But thats generally for sea's/coasts not really for rivers."*
- Revised: *"oh the floodplain for rivers is a solid point, keep it."*

So the scope is:

- **Sea and coast:** the full setback rule.
- **Rivers:** the bank rule of Rulings HG, HM and HN stays the default. A river
  town may sit back **only where the terrain shows a floodplain**, on higher
  ground, with its landing or bridge at the river. Storms, cliffs and raiders
  are coast reasons, and this document gives them no river role (section 1.8).
- **Lakes:** excluded. Section 1.8 explains why.

**Evidence tags.**

- **[source, search summary]** means a web search returned the cited page
  with its wording. **No page was opened in full this session** (the one
  fetch attempted, of Perseus, failed), so every web claim carries this tag,
  and a claim beyond what the summary said is tagged separately.
- **[recalled]** means from memory, not re-checked this session.
- **[inference]** means my reasoning.
- **[code]** means read at the named symbol in this tree, at `cbc49e73` (origin/main).

---

## 0. Summary

1. **Historical coastal settlements were often set back from the shore, at
   walking distance from a landing they used.** The reasons vary: piracy and
   raiding, storms and surges, cliffs, marsh and malaria, and silting or a
   shifting shore. Sections 1.1 to 1.5 give the sources.
2. **The paired "port + mother town" is common and well attested** (all from
   search summaries, tagged in 1.6).
   - **Same-day walking distance (0.5–5 km):**
     - Lynton above Lynmouth: 500 ft up, joined by an 862 ft cliff railway.
     - The Cycladic choras above their ports: Schinoussa's is 1.2 km away;
       Iraklia's is 4.5 km by road.
     - Sóller and Port de Sóller, about 3 km apart.
     - Burnham Overy Town and Burnham Overy Staithe, about a mile apart.
     - Canterbury and Fordwich, about 2 miles apart (a river outport).
   - **Larger outports (4–7 km):**
     - Athens and Piraeus: the Long Walls ran about 6 km.
     - Ravenna and Classe, about 4 km.
     - Bruges and Damme, about 7 km.
     - Exeter and Topsham, about 6 km (an estuary outport).
3. **Thucydides states the piracy reason directly** (1.7): the old towns were
   built away from the sea, and later towns on the shore.
4. **Walking distance has a well-anchored scale.**
   - About half an hour each way. This is Marchetti's one-hour daily travel
     budget, about 2.5 km at 5 km/h on the flat.
   - Tobler's hiking function adjusts that speed for slope.
   - Bracton's 6⅔-mile market rule is the outer bound for a day's round trip
     with business at the far end. It is not a daily walk to the shore.
5. **Settlements sit right on the water when the water is the economy and the
   harbour shelters.** Fishing villages in sheltered clefts (Staithes) and
   trading ports are the cases. The setback is a response to a hazard. It is
   not a default.
6. **Rivers:**
   - Towns sit on the flood-free terrace with the crossing or landing at the
     river. Oxford stands on a gravel terrace above flood level, with its
     crossings at the terrace edge.
   - Where there is no terrace, they sit on raised ground inside the floodplain:
     the Nile's villages on levees and mounds.
   - Bankfull flow, which reaches the floodplain, recurs about every 1.5 years
     (Leopold, Wolman and Miller).
7. **The engine already has most of the inputs:**
   - the flood field;
   - the floodplain landform class;
   - a wetland mask;
   - cliff slopes;
   - a wind field;
   - per-town heights.
   **It also has the reference's own precedent:** `civ_snap_to_water_edge`
   refuses flood cells, *"the bank terrace, not the channel"*. **It lacks an
   exposure or fetch field on the civ side and any notion of a landing as its
   own feature.**
8. **The proposal:**
   - **No cell moves.** The cell, the badge, roads, ports and sea lanes stay as
     they are.
   - Inside the town box (1.7 x 1.25 km), the town's core (its market) stands on
     the nearest hazard-free ground, up to a cap.
   - The **quay or landing stays at the water** and is joined to the core by a
     path.
   - The marker follows the market, as Ruling HM already rules for rivers.
   - The Ruling FK bar is restated so it applies to the quay. The town body is
     then allowed back by its recorded setback.
9. **Two `DECISIONS.md` section 7p switches, both layout-only:**
   - `urban_coastal_setback`;
   - `urban_floodplain_setback`.
10. **A conflict needs a ruling.** The proposal changes Ruling FK item 1 (*"no
    harbour stands inland of its own water"*). It also changes
    `harbour_front_market`'s documented promise never to move a market farther
    from its water. That needs an owner ruling and a `DECISIONS.md` entry
    (question Q1).

---

## 1. Research

### 1.1 Raiding and piracy

Raiding and piracy: Thucydides states that the old towns were built away from the sea and later towns on the shore (cited in Summary 0, item 3). Cut 2026-11-29 (Ruling IG); the full text with its cited examples is in `archive/COASTAL_SETBACK_RESEARCH_2026-11-29.md` under the same heading.

### 1.2 Storms, surge and tsunami

Storms, surge and tsunami: why a core stands above the surge line; the engine reads it as `H_SURGE`. Cut 2026-11-29 (Ruling IG); the full text with its cited examples is in `archive/COASTAL_SETBACK_RESEARCH_2026-11-29.md` under the same heading.

### 1.3 Cliffs and unstable shores

Cliffs and unstable shores: why the core stays back from a cliff edge. Cut 2026-11-29 (Ruling IG); the full text with its cited examples is in `archive/COASTAL_SETBACK_RESEARCH_2026-11-29.md` under the same heading.

### 1.4 Marsh, malaria and fresh water

Marsh, malaria and fresh water: why a wetland shore is set back. Cut 2026-11-29 (Ruling IG); the full text with its cited examples is in `archive/COASTAL_SETBACK_RESEARCH_2026-11-29.md` under the same heading.

### 1.5 Shifting shorelines and silting

Shifting shorelines and silting: why a silting estuary moves the town to an outport. Cut 2026-11-29 (Ruling IG); the full text with its cited examples is in `archive/COASTAL_SETBACK_RESEARCH_2026-11-29.md` under the same heading.

### 1.6 Paired port and inland town: distances

The paired port and inland town, with distances: Lynton and Lynmouth, Sóller and Port de Sóller, Canterbury and Fordwich (0.5-5 km), Athens and Piraeus, Ravenna and Classe, Bruges and Damme, Exeter and Topsham (4-7 km); Summary 0 item 2. Cut 2026-11-29 (Ruling IG); the full text with its cited examples is in `archive/COASTAL_SETBACK_RESEARCH_2026-11-29.md` under the same heading.

### 1.7 Walking distance: how far is "walkable"

Walking distance: about half an hour each way (Marchetti's one-hour daily budget, about 2.5 km at 5 km/h on the flat; Tobler's hiking function for slope; Bracton's 6 2/3-mile market rule as the outer bound); Summary 0 item 4. Cut 2026-11-29 (Ruling IG); the full text with its cited examples is in `archive/COASTAL_SETBACK_RESEARCH_2026-11-29.md` under the same heading.

### 1.8 When settlements sit on the water, and the scope of the rule

When settlements sit on the water and the scope of the rule: where the water is the economy and the harbour shelters, the setback is a response to a hazard, not a default; Summary 0 item 5. Cut 2026-11-29 (Ruling IG); the full text with its cited examples is in `archive/COASTAL_SETBACK_RESEARCH_2026-11-29.md` under the same heading.

## 2. The engine today, read at the symbols

### 2.1 How a coastal or river town's cell is chosen

The engine as read on 2026-11-23 for this section (the cell choice, the box and the marker, the harbour-distance check); the symbols are `civ_snap_to_water_edge`, `harbour_front_market` and the town box in `cartalith-civ`; Ruling HM rules the marker follows the market. Cut 2026-11-29 (Ruling IG); the full text with its cited examples is in `archive/COASTAL_SETBACK_RESEARCH_2026-11-29.md` under the same heading.

### 2.2 Where the town and its marker stand inside the box

The engine as read on 2026-11-23 for this section (the cell choice, the box and the marker, the harbour-distance check); the symbols are `civ_snap_to_water_edge`, `harbour_front_market` and the town box in `cartalith-civ`; Ruling HM rules the marker follows the market. Cut 2026-11-29 (Ruling IG); the full text with its cited examples is in `archive/COASTAL_SETBACK_RESEARCH_2026-11-29.md` under the same heading.

### 2.3 What "a harbour over 23 m from water" means

The engine as read on 2026-11-23 for this section (the cell choice, the box and the marker, the harbour-distance check); the symbols are `civ_snap_to_water_edge`, `harbour_front_market` and the town box in `cartalith-civ`; Ruling HM rules the marker follows the market. Cut 2026-11-29 (Ruling IG); the full text with its cited examples is in `archive/COASTAL_SETBACK_RESEARCH_2026-11-29.md` under the same heading.

### 2.4 Data the engine has for deciding a setback

| Reason | Field today | Where | Resolution, notes |
|---|---|---|---|
| Low, flood-prone ground (river) | `build_flood_field` (TWI + discharge + lowland, reference `buildFloodField`) | `cartalith-civ`, built in `cartalith-godot/src/lib.rs` civ pass | per cell; `SETTLE_FLOOD_SAFE` 0.55 is the reference's line |
| Floodplain | `build_landform_field` class 6: `s < 0.5`, `r_norm < 0.35`, beside a cell with flow over `flow_hi` | `cartalith-terrain/src/landform.rs` | per cell; class 1 is **cliff** (`s > 4.5`) |
| Marsh / wetland | `build_wetland_mask` (moist > 0.62, low < 0.18, slope < 1) | `cartalith-civ` | per cell, land only |
| Tidal flats, marsh accretion | `apply_tidal_sedimentation`, erosion's coastal pass `marsh_band` | `cartalith-erosion/src/passes.rs` | **alter heights only**; no persistent mask found (searched `tidal`, `marsh` in engine and erosion). The tide field exists (`cartalith_climate::tides::compute_tide_field`) but only while `tidal_flats` is on |
| Cliff at the shore | landform class 1; slope from the height field | as above | per cell |
| Exposure / fetch | `river_delta::exposure` (share of a half-disc in front of a point that is water) | **`cartalith-godot`**: `cartalith-civ` and `cartalith-urban` cannot call it (crate direction); would need moving or re-deriving | sub-cell |
| Wind | `cartalith_climate::current_wind_field`, computed in the civ pass for the planner | `cartalith-godot/src/lib.rs` | per cell (onshore component = wind · shore normal) |
| Defensibility | `civ_relative_elevation`, `terrain_ruggedness_d`, `civ_place_defensibility` | `cartalith-civ/src/military.rs` | per cell |
| **Availability at layout time** | the flood field is a local of the civ pass (`cartalith-godot/src/lib.rs`, `let flood = build_flood_field(...)`) and is **not kept**: `urban_bridge.rs` hands the layout's `SiteProfileWorld` `flood: &[]`, so `floodplain` reads `0` there today. The wetland mask and the landform field are likewise built where used | — | the rule must keep these fields or recompute them per layout: a CS-0 cost item |
| In-box relief | `TerrainCtx` (heights, `cell_m`, `h_min`, `h_max`) | `cartalith-urban/src/site.rs` | interpolated from the world grid: **at 384 the box is smaller than one cell, so it may not resolve a cliff or terrace** (CS-0) |
| Raiding | none | — | no data; question Q4 |

---

## 3. Proposed rule

### 3.1 Shape

**No cell moves** [design]:

- The settlement's cell, its port badge (`um_box_has_sea`), FI's nudge, FK's
  port reach, roads, sea lanes and every civ-level pin stay as they are.
- The setback lives **inside the town layout**: where the market (the town's
  core) stands in its 1.7 x 1.25 km box, and where the quay or landing stands.
- Town layouts are generated on demand with no golden. Two `urban_*` switches
  following the `urban_harbour_front` precedent therefore move no generated
  field. The FH-R2 and G1 pins are **expected** not to move; CS-2 checks this.

A setback beyond the box (the 3–7 km outport band) needs a **paired port
hamlet** that carries the badge. That is a later milestone, CS-6, and question
Q3.

### 3.2 The coastal rule (`urban_coastal_setback`)

**Which towns.** A town whose box holds sea (`um_box_has_sea`), whether a
harbour or not. Lakes are excluded (Q5).

**Inputs.** For each candidate core point `p` on the box's 22 m raster, three
**hazard reasons**, each a yes or no:

1. **Surge or storm band:**
   - `p`'s height above sea is under `H_SURGE`, **and**
   - `p` lies within `D_SURGE` of open water that is exposed.
   - Exposure is the share of water in a half-disc of radius `R_EXP` facing
     out from the nearest shore point (`river_delta::exposure`'s definition,
     re-derived on the civ side). It must be at least `E_EXPOSED`.
2. **Cliff edge:** the shore within `D_CLIFF` of `p` is cliff (landform
   class 1, or a height rise over `H_CLIFF` within one raster cell of the
   water), and `p` is within `D_CLIFF` of the cliff top.
3. **Marsh or flood:** `p` is a wetland cell (`build_wetland_mask`), or its
   cell's flood field exceeds `SETTLE_FLOOD_SAFE`, or its height above sea is
   under the tide range where a tide field exists.

**Formula** [design]:

```
setback_core = the reference's own market point (today's harbour_front_market answer) if it has no reason;
             else the nearest raster point q to the water with no reason, such that
                  dist(q, water) - dist(market0, water) <= D_CAP_BOX
                  and walk_min(q -> landing) <= T_WALK_MAX;
             else (no such q) the reference point, reason recorded as "no safe ground in reach".
```

- `walk_min` is Tobler's function summed along the path, in minutes.
- **A port with a quay keeps its quay** (`build_harbour`) at the water whatever
  the core does. Its harbour road joins core and quay (3.3).
- **Defensible high ground** is not a fourth hazard: among reason-free points
  at equal distance, the higher one (`civ_relative_elevation` sampled in the
  box, or `TerrainCtx` height) wins the tie. This is the hill chora of 1.1 and
  Winchelsea's Iham hill as a preference, never as a reason to move a town
  with no hazard [design].
- **Housing guard.** A set-back layout replaces the reference layout only if
  it houses at least `HARBOUR_HOUSING_KEEP` (0.9) as many people, the guard
  `urban_harbour_front` already applies; otherwise the reference stands and
  the census reports it [design].
- **Grain at 384.** The flood, wetland and landform fields are per cell, and
  at 384 a cell (2.08 km) is larger than the town box, so these reasons are
  all-or-nothing for a town there: they can say *whether* to set back, not
  *where to*. Only the in-box heights (`TerrainCtx`) can pick the point, and
  CS-0 measures whether they resolve anything at 384. 483920 #5 is a 384
  case [inference from the cell and box sizes].
- **Pull to the water.** For a trading port (sea lanes call there, or
  population at least `PORT_QUARTER_POP`), the harbour quarter stays
  continuous: buildings line the harbour road from the quay to the core, with
  no field gap between them. This follows Athens' Long Walls in spirit, at
  town scale [inference].

**Constants.**

| Constant | Proposed | Source or label |
|---|---|---|
| `D_CAP_BOX` | 600 m | **judgement**: about half the box's short side (625 m), so the quay and the core both stay in the box; within the Lynton–Lynmouth and Schinoussa band (0.26–1.2 km) |
| `T_WALK_MAX` | 30 min | Marchetti's one hour a day, halved for one way [source]; binding only beyond the box (CS-6) |
| walking speed | Tobler, 5.04 km/h on the flat | [source] |
| `H_SURGE` | swept in CS-1 (start 4 m above sea on an exposed shore, 2 m sheltered) | **judgement**; to be measured against the world's real height units (`peak_m`). No historical figure is cited for it |
| `D_SURGE` | 100 m | the ICZM Article 8 setback [source], as a floor |
| `R_EXP`, `E_EXPOSED` | `river_delta`'s radius and `EXPOSURE_SHELTERED` (0.55, `cartalith-render/src/river_delta.rs`) | reuse the existing labelled judgements |
| `D_CLIFF`, `H_CLIFF` | 50 m, 15 m | **judgement**, swept in CS-1 |
| `PORT_QUARTER_POP` | `PLAZA_MARKET_POP` (1 500, `cartalith-urban/src/plaza.rs`) | **judgement**, reusing an existing threshold |

### 3.3 The landing as its own small feature

A **landing** is three things [design]:

1. **The landing point:** the shore point the core's path reaches the water at.
   Choose the point within `T_WALK_MAX` of the core that minimises
   `walk_min + λ · exposure`, preferring, in order:
   - low slope at the water;
   - a river mouth or a cleft through a cliff (Lynmouth, Staithes);
   - lower exposure (a cove).

   λ is a judgement swept in CS-1.
2. **The path** from the core to the landing point:
   - For a harbour town, the **existing harbour road** of `build_harbour`.
   - Otherwise a lane like `village::landing_lane`, generalised from villages
     to towns: dry samples, never across a river.
3. **What stands at the landing:**
   - a harbour town's **quay** (unchanged);
   - otherwise a **hard**: a strip of landing plus one to three sheds or
     boathouses (the *naust* or staithe).
   - Beyond the box, a **port hamlet** (CS-6, Q3) as a separate settlement
     tied to its mother town (`landing_of`).

The landing is drawn on the map at the zoom where the town plan is drawn, and
in the City Viewer. Inspect lists it as, for example: *"Landing: 420 m, 6 min
on foot (set back for storm exposure)"*.

### 3.4 The river floodplain rule (`urban_floodplain_setback`)

**The bank rule stays the default.** Rulings HG, HM and HN are unchanged
wherever the origin is not floodplain.

**When it applies.** Only where HM's origin point (the drawn edge plus
`ORIGIN_BANK_GAP_M`) is floodplain:

- its cell is landform class 6, or the flood field there exceeds
  `SETTLE_FLOOD_SAFE`; **and**
- the in-box heights show the origin under `H_FLOOD` above the channel.

CS-0 measures whether `TerrainCtx` resolves this at 384 and at 2 048. If it
does not at 384, the rule acts at 2 048 only and says so.

**What moves.** The market moves straight away from the river, along the
perpendicular to the nearest drawn centreline point, **on the same bank HM
chose** (`roads_bank`, the market's bank). It stops at the first raster point
that is:

- above `H_FLOOD`, and
- not wetland,

within `D_CAP_RIVER`. That point is the terrace edge.

- **No flood-free ground within the cap:** the market stays at HM's origin,
  and the reason is recorded as "no terrace in reach".
- The Nile's answer, raised ground inside the floodplain, is the same rule: a
  levee rise counts as flood-free ground wherever it is [source, 1.8].

**What stays at the river:**

- the **bridge** (`bridge_pt`, unchanged);
- a **landing lane** from the market to the drawn edge (`landing_lane`
  generalised).

The river still runs through the town box, so Ruling HM's *"keep the town's
river"* holds. `D_CAP_RIVER` must keep the drawn edge inside the box.

**The marker** follows the market (Ruling HM's rule, unchanged in kind). It
moves to the terrace on the same bank. HN's "marker across from its market"
count must not rise.

**Constants.**

| Constant | Proposed | Source or label |
|---|---|---|
| `D_CAP_RIVER` | 500 m | **judgement**: inside the box's 625 m half-height, less HM's 60 m clearance and a street |
| `H_FLOOD` | swept in CS-1 (start: the bankfull depth the town's channel width implies, at least 2 m) | **judgement**; bankfull recurs about every 1.5 years [source] |

### 3.5 How it meets the town plan, the marker and ports

| Part | Today | With the rule |
|---|---|---|
| Cell, badge, ports, sea lanes, roads | FI, FK and EX as built | unchanged (no cell moves) |
| Market (core) | reference point; FK's `harbour_front_market` pulls toward water (100 / 120 m); HM's drawn edge for rivers | on the nearest hazard-free ground, capped; no reason means today's answer exactly |
| Quay | `build_harbour` at the shore | unchanged: at the water |
| Path | harbour road (harbours), `landing_lane` (street villages) | harbour road, or a landing lane for any set-back town |
| Marker | HM: follows the market (rivers); otherwise the cell | follows the market for coast too (Q6) |
| Walls | wall hug, `snap_wall_to_shore` | the wall rings the core; the quay may stand outside the wall [inference] |
| Frozen towns | frozen | stay frozen; `URBAN_RULES_VERSION` bump and fixture re-pins (as HM) |
| Old saves | switch absent means off | offered once, as Ruling HN does (Q8) |

### 3.6 What the Ruling FK bar becomes

The bar was "every harbour's body within `HARBOUR_REACH_M` (23 m) of its
water". It becomes [design; the new wording needs Q1]:

- **B-FK1:** every harbour's **quay or landing** has a building or street
  within 23 m of open water. **0 over.** (Restated by Ruling IY item 1, 2026-12-06, to **54 m**: 23 m plus the
  22 m water raster's cell diagonal; section 9.8.)
- **B-FK2:** every harbour's **body** is within `setback + 23 m` of its water,
  where `setback` is the distance the rule recorded with a reason. **0 over.**
- **B-FK3:** towns with a body gap over 23 m and **no recorded reason**: **0**.
  This is the old bar, which still applies to every town without a reason.

### 3.7 Measurable bars

**Census** (`town_river_census.rs`):

- seeds 483920, 912345 and 246371;
- at 384 and at 2 048;
- before and after the switch;
- the medians run alone (MISTAKES: timings).

| Bar | Target |
|---|---|
| B-FK1, B-FK2, B-FK3 | 0, 0, 0 |
| Ports and sea lanes | equal before and after (no cell moves) |
| Housed p10; towns under 80 % housed | p10 not lower by more than 1 point; count not higher |
| Buildings in water; buildings over the drawn river or sea (HN) | 0; not higher |
| Core buildings in a hazard band the town was set back from | 0, except the quay row |
| Setback p90 | at most `D_CAP_BOX` (coast) and `D_CAP_RIVER` (river) |
| Walk from core to landing, maximum | at most `T_WALK_MAX` |
| Floodplain towns with a terrace in reach left on the floodplain | 0 |
| HN's markers across from their market | not above 4 |
| `fh_r2_baseline`, `g1_baseline` (11 ignored tests) | 0 pins moved |
| Share of coastal towns set back | reported per reason, with no target. A world where every town is set back, or none is, is a finding to bring to the owner |

**Frames.** Windowed shell, the app's world, the same three seeds, before and
after, opened and looked at. The zoom levels' meaning is the map's own; CS-0
confirms what is drawn at each one.

| Zoom | Bar |
|---|---|
| x1 | 0 port badges lost; no marker drawn in sea or in a drawn river; marker offset from today's within the recorded setback (sub-pixel to 1 px at 384) |
| x4 | every set-back marker on land, on the hazard-free side, at least 1 px inland of the drawn coast; none on drawn marsh |
| x16 | the path from core to landing is drawn continuously, and its water end is 0 px from the drawn water edge. If the town layer is not drawn at x16, the same bar in the City Viewer, fitted and at x0.25, as Ruling FK's frames were |

### 3.8 The section 7p switches

- **`urban_coastal_setback`** and **`urban_floodplain_setback`**:
  - **`false`** in `cartalith_engine::WorldParams::defaults()`;
  - **`true`** in `cartalith_engine::params::defaults()` once ruled;
  - **off on load** when the key is absent (`params::LOADS_WHEN_ABSENT`).
- Each needs `PARAMS` and `JS_PATHS` rows, a `GENERATION_PARAMETERS.md` row and
  a `town_freeze::switch_record` field.
- They are two switches because these are two concerns, as with FK's pair.
- Both are read fresh at layout time and never stored, like
  `urban_harbour_front`.
- No golden reads either.

---

## 4. Milestones

| Id | What | Done when |
|---|---|---|
| **CS-0** | **Measure first.** On the three seeds at 384 and 2 048, for every harbour town, every coastal town and every HM river origin, record: <br>• which reasons the shore point or origin has (surge band with exposure, cliff, marsh or flood, floodplain); <br>• whether `TerrainCtx` relief resolves them in the box at each size; <br>• the distance to the nearest reason-free point; <br>• the FK leftovers re-measured (#5, #10, 154:136), and whether any reason explains them; <br>• the baseline of every bar in 3.7; <br>• the cost of keeping or recomputing the flood, wetland and landform fields at layout time. <br>Data only; no product code. | A table per size. **Go/no-go:** if under 5 % of coastal towns at 2 048 have any reason, or relief does not resolve at either size, bring it to the owner before CS-1 |
| CS-1 | The hazard test and the nearest safe point, as pure functions with unit tests. Each constant is a literal, mutation-tested. | Tests red under each mutant; the constants swept and recorded |
| CS-2 | The coastal core setback in the layout (`urban_coastal_setback`), with the quay unchanged and the harbour road as the path. | B-FK1–3, ports, housing and baseline bars at both sizes |
| CS-3 | The landing for set-back towns without a harbour: point, lane and hard; drawn on the map and in the City Viewer; shown in Inspect. | x16 and City Viewer frames; walk bar |
| CS-4 | The river floodplain setback (`urban_floodplain_setback`) on the market's bank, with the bridge and landing lane at the edge and the marker following the market. | Floodplain bar, HN bars and HM's river-kept bar |
| CS-5 | The census and audit restated (B-FK1–3, reasons per town), and the FK row closed or re-routed with numbers. | `town_river_census` prints the new bars |
| CS-6 | *(Only if Q3 says yes)* A port hamlet beyond the box, `landing_of` its mother town, carrying the badge within `T_WALK_MAX`. Moves civ output: section 7p and a baseline re-record. | Ports not reduced; baseline attribution |
| CS-7 | Old-world offer (as HN), `URBAN_RULES_VERSION` bump, fixture re-pins, frozen towns reporting the rules change. | Probe across a reopen |

Every build brief carries the `MISTAKES.md` rules:

- never encode "no value" as a plausible value: a town with no reason has
  **no** setback record, not `0 m`;
- never assert a constant against itself;
- `cargo test --workspace` and the shell parse-check before calling anything
  green;
- frames are opened and looked at.

It also carries Ruling BK's annotation rule.

---

## 5. Owner questions, with defaults

| # | Question | Default |
|---|---|---|
| Q1 | Amend Ruling FK item 1 and `harbour_front_market`'s "never farther from the water", so that a harbour's **quay** stays at the water and its **town** may stand back up to the cap where the terrain gives a reason? Needs a `DECISIONS.md` entry. | **Yes** |
| Q2 | In-box caps: 600 m on the coast, 500 m on rivers? | **Yes** (both judgements, swept in CS-1) |
| Q3 | Beyond the box (1–5 km, chora and port): build a paired port hamlet (CS-6)? | **Later**; off until CS-2 to CS-4 are judged in frames |
| Q4 | Raiding as a reason? The engine has no data for it; it would be a world setting ("dangerous seas") that widens the setback and prefers sites hidden from the sea. | **Off**, not built |
| Q5 | Lakes: include large lakes? | **Excluded** (no evidence gathered) |
| Q6 | On the coast, should the map marker follow the set-back market, as HM's does for rivers? | **Yes**, so the map and the City Viewer agree |
| Q7 | Trading ports: keep the harbour quarter continuous from the quay to the core? | **Yes**, for ports with sea lanes or at least `PLAZA_MARKET_POP` |
| Q8 | Old worlds: offer the update once, as Ruling HN does? | **Yes**; frozen towns stay frozen |
| Q9 | Walking limit 30 minutes (Tobler-weighted), used only beyond the box? | **Yes** |
| Q10 | Two switches (`urban_coastal_setback`, `urban_floodplain_setback`) or one? | **Two**, two concerns |

---

## 6. Sources

Each source is tagged in the text where it is used. **All were read as search
summaries; none was opened in full.** CS-0 or a reviewer should open the
ones a decision rests on (Thucydides 1.7, Lynton, Burnham Overy, Schinoussa,
Oxford). The main pages:

- Thucydides 1.7 (Crawley): <https://cts.perseids.org/read/greekLit/tlg0003/tlg001/1st1K-eng1/1.7.1>
- Small Cyclades guide: <https://www.naxos.gr/wp-content/uploads/2018/04/SMALL-CYCLADES-GUIDE-EN.pdf>
- Greek choras: <https://greekreporter.com/2026/06/04/spectacular-greek-choras-need-see/>; <https://theculturetrip.com/europe/greece/articles/how-pirates-shaped-the-design-of-this-greek-island>
- Sóller: <https://en.wikipedia.org/wiki/S%C3%B3ller>
- Santa Caterina dello Ionio: <https://summerinitaly.com/guide/santa-caterina-dello-ionio>
- Norwegian boathouses: <https://arkeologi.blogspot.com/2005/12/boathouses-in-post-medieval-norway.html>
- Winchelsea: <https://www.winchelsea.com/the-town-story/history/new-winchelsea>; <https://en.wikipedia.org/wiki/Winchelsea>
- Tsunami stones: <https://www.smithsonianmag.com/smart-news/century-old-warnings-against-tsunamis-dot-japans-coastline-180956448/>; <https://en.wikipedia.org/wiki/Tsunami_stone>
- ICZM Protocol Article 8: <https://www.marinespecies.org/r/images/2/2d/Article_8_FINAL.pdf>
- Lynton and Lynmouth: <https://en.wikipedia.org/wiki/Lynton_and_Lynmouth_Cliff_Railway>; <https://www.cliffrailwaylynton.co.uk/about/history/>
- Dunwich: <https://en.wikipedia.org/wiki/Dunwich>
- Malaria in Italy: <https://pmc.ncbi.nlm.nih.gov/articles/PMC3395869>; <https://dynamic-rsnz.natlib.govt.nz/newspapers/RMPOST19330403.2.54>; <https://academic.oup.com/book/9850>
- Ephesus and Miletus: <https://ancientportsantiques.com/wp-content/uploads/Documents/PLACES/Turkey/Miletos&Ephesos-Brueckner2017.pdf>; <https://www.ancientportsantiques.com/wp-content/uploads/Documents/PLACES/Turkey/Ephese-Stock2016.pdf>
- Zwin, Damme: <https://en.wikipedia.org/wiki/Zwin>; <https://visit-bruges.be/damme/damme>
- Burnham Overy: <https://en.wikipedia.org/wiki/Burnham_Overy>; <https://www.britainexpress.com/counties/norfolk/az/burnham-overy.htm>
- Fordwich, Topsham: <https://www.britainexpress.com/photo.htm?photo=1129>; <https://en.wikipedia.org/wiki/Topsham,_Devon>
- Long Walls: <https://www.livius.org/articles/place/athens/athens-photos/athens-long-walls>; <https://en.wikipedia.org/wiki/Long_Walls>
- Classe: <https://en.wikipedia.org/wiki/Classis_(port)>
- Marchetti: <https://pure.iiasa.ac.at/id/eprint/4071/1/RR-95-04.pdf>
- Tobler: <https://en.wikipedia.org/wiki/Tobler%27s_hiking_function>
- Bracton: <https://amesfoundation.law.harvard.edu/Bracton/Unframed/English/v3/198.htm>
- Staithes: <https://en.wikipedia.org/wiki/Staithes>; <https://www.british-history.ac.uk/vch/yorks/north/vol2/pp365-371>
- Oxford: <https://prod.british-history.ac.uk/node/15951>; <https://www.oxford.gov.uk/downloads/file/951/huca-8--thames-crossing-and-floodplain--thames-waterfront>
- Nile settlement: <https://www.britannica.com/place/Egypt/Rural-settlement>
- Wolman and Leopold, floodplains: <https://pubs.usgs.gov/pp/0282c/report.pdf>

---

## 7. CS-0 measured (2026-11-23)

**Owner, Ruling HQ (2026-11-23):** *"Check the current placing first on sonnet/opus and see if the current results
align with the text."* Data only; no product code changed. Measured on `676fbad2` (origin/main), **before Ruling HQ's
build** (the far-bank cap, the bridge span limit and the shore walls were being built in parallel and are not in these
numbers). Evidence: `cartalith-native/docs/evidence/coastal-setback-cs0-2026-11-23/` (its `README.md` says how to run
each piece again).

### 7.1 How it was measured

CS-0 measurement (2026-11-23): method, per-world alignment, the baselines of 3.7's bars and the field cost at layout time; the verdict is 7.7. Cut 2026-11-29 (Ruling IG); the full text with its cited examples is in `archive/COASTAL_SETBACK_RESEARCH_2026-11-29.md` under the same heading.

### 7.2 Alignment, per world

CS-0 measurement (2026-11-23): method, per-world alignment, the baselines of 3.7's bars and the field cost at layout time; the verdict is 7.7. Cut 2026-11-29 (Ruling IG); the full text with its cited examples is in `archive/COASTAL_SETBACK_RESEARCH_2026-11-29.md` under the same heading.

### 7.3 What the numbers say

CS-0 measurement (2026-11-23): method, per-world alignment, the baselines of 3.7's bars and the field cost at layout time; the verdict is 7.7. Cut 2026-11-29 (Ruling IG); the full text with its cited examples is in `archive/COASTAL_SETBACK_RESEARCH_2026-11-29.md` under the same heading.

### 7.4 The Ruling FK leftovers, re-measured

CS-0 measurement (2026-11-23): method, per-world alignment, the baselines of 3.7's bars and the field cost at layout time; the verdict is 7.7. Cut 2026-11-29 (Ruling IG); the full text with its cited examples is in `archive/COASTAL_SETBACK_RESEARCH_2026-11-29.md` under the same heading.

### 7.5 Baselines of section 3.7's bars (today, before any rule)

CS-0 measurement (2026-11-23): method, per-world alignment, the baselines of 3.7's bars and the field cost at layout time; the verdict is 7.7. Cut 2026-11-29 (Ruling IG); the full text with its cited examples is in `archive/COASTAL_SETBACK_RESEARCH_2026-11-29.md` under the same heading.

### 7.6 Cost of the fields at layout time

CS-0 measurement (2026-11-23): method, per-world alignment, the baselines of 3.7's bars and the field cost at layout time; the verdict is 7.7. Cut 2026-11-29 (Ruling IG); the full text with its cited examples is in `archive/COASTAL_SETBACK_RESEARCH_2026-11-29.md` under the same heading.

### 7.7 Verdict

- **The research's own go/no-go passes:** 11 of 36 coastal towns at 2 048 (31 %, over the 5 % line; 10 under input 1)
  have a reason, and the in-box heights resolve it at 2 048 (34 of 36 boxes split). The 2 048 coast is **one seed's 33
  towns plus the owner's three**, a small sample. **At 384 the heights and cells do not resolve the coast** (the surge
  test is true almost everywhere and the cell fields are constant over the box), so a coastal rule should act at
  2 048-class grids only, or treat a 384 world's coast as "no reading", and say so.
- **Does today's placing align with the text?** Partly.
  - **Coast at 2 048:** the town bodies mostly stand at the water, as the text expects of a shore with no reason (21 of
    the 25 (d) have houses or streets within 40 m of the sea). What differs is the **market point**: 100-150 m back in
    most (d), and 4 whole towns back with no coast reason. Five or six towns sit at the water on low or cliff-edged
    ground where the text would set the core back; the owner's town is one of them only under the constants-row
    reading. At 384 the coast's agreement is an artefact of the grain.
  - **Rivers:** the bank default holds for two thirds (384) to three quarters (2 048) of river towns, as the text says.
    20-30 % stand on a flagged floodplain cell; at 2 048 section 3.4's own walk finds a terrace for 40 of 51 of them,
    median 168 m away, so the text's floodplain move is available there; at 384 it is for 30 of 253.
- **Is CS-1 onward justified?** **Go, at 2 048-class grids, with three points for the owner first:**
  1. **(d) is not a setback question.** The drafted rule never moves a reason-free market toward the water, so it
     leaves the 25 (d) as they are. Whether their market point should come to the water (today `harbour_front_market`
     does that for badged harbours only) is a separate ruling; it is the larger difference from the text, by count;
  2. **`H_SURGE` and the sheltered shore:** sweep `H_SURGE` against frames before fixing it (the 2 048 classes swing
     between 4 and 8 m: 483920 d 24 to 12), and settle section 3.2's own disagreement about a sheltered shore (half
     `H_SURGE`, or no surge band), which decides the owner's own town;
  3. **The river rule at 384:** CS-4 works on 2 048 heights; at 384 it should act only where the walk finds a terrace
     and otherwise report "no terrace in reach", which is what section 3.4 already says.

**Frames** (`combined.png`; one row a town, the map at x4 and x16 and the City Viewer, `civ.bank_sites` on, desktop
1600 x 900, the real shell through `tools/town_bank_drive.gd`, all looked at): (a) 483920 #166 sits on a wide river
mouth, its market far from the drawn sea and beside the river; (a) 912345 #16 at 384 fills the shore, its market at the
inland edge; (c) 483920 #3 straddles a river mouth with its walls to the sea; (c) #34 is walled on a steep green
shore with its quay; (d) #30 reaches the sea with its houses while its market stands at the top of the town; (d) #7
is a road hamlet along its river, its houses 204 m from the drawn sea.

## 8. CS-1 onward built (2026-11-23, owner Ruling HS)

**Owner, Ruling HS:** build CS-1 onward for 2 048-class grids; a coastal market with no hazard reason comes down to the
water; a sheltered shore has no surge band; sweep `H_SURGE` before pinning it; coarse grids report and do not guess;
Rulings HG, HM, HN, HQ and HU's bars are hard gates. Evidence: `cartalith-native/docs/evidence/coastal-setback-2026-11-23/`
(its `README.md` says how each piece was run). Status lives in `cartalith-native/docs/STATUS.md`.

### 8.1 What was built, per milestone

As-built narration of CS-1 onward and the `H_SURGE` sweep at 4, 6 and 8 m (seed 483920, 2 048 x 1 311, 33 coastal towns); the bars are 8.3. Cut 2026-11-29 (Ruling IG); the full text with its cited examples is in `archive/COASTAL_SETBACK_RESEARCH_2026-11-29.md` under the same heading.

### 8.2 The `H_SURGE` sweep (the product at 4, 6 and 8 m; seed 483920 at 2 048 x 1 311, 33 coastal towns)

As-built narration of CS-1 onward and the `H_SURGE` sweep at 4, 6 and 8 m (seed 483920, 2 048 x 1 311, 33 coastal towns); the bars are 8.3. Cut 2026-11-29 (Ruling IG); the full text with its cited examples is in `archive/COASTAL_SETBACK_RESEARCH_2026-11-29.md` under the same heading.

### 8.3 Bars (before = `origin/main` at `94064bc5`, after = this build; `civ.bank_sites` on)

| Bar | 384 (four seeds, and the app world) | 483920 at 2 048 | owner's 532187 at 2 048 |
|---|---|---|---|
| Towns laid out differently from before | **0 of 234, 235, 239, 239, 236** (coarse grids: nothing moves) | — | — |
| Coast classes (CS-0's census, H 4 m): a / b / c / d | unchanged | 2/2/5/24 -> **2/22/4/5** | 0/1/1/1 -> 0/1/1/1 |
| Coastal markets set back without a recorded reason | unchanged | 26 -> **4** (#7: its river runs between it and the sea; #166 and #236: the box holds 1.1 % and under 0.1 % sea, under the badge's 2 % test; #30: the guard kept the layout without the rule, its crossings) | 1 -> **0** |
| Town body within its recorded setback + 23 m (B-FK2) | — | 0 over | 0 over |
| Quay or nearest building within 23 m of the sea, badged towns (B-FK1) | unchanged | 4 over -> 4 over (hamlets with no quay, nearest building 29-36 m; #7 behind its river) | 2 over -> 2 over (#20 365 -> 32 m, #33 70 -> 30 m) |
| Quays over 23 m from the drawn sea | unchanged | 9 of 17 -> 8 of 18 (median 36 -> 21 m) | 0 of 1 |
| Coast market-to-sea p90 | unchanged | 318 -> 232 m | 405 -> 133 m |
| Ports (badges; no cell moves) | unchanged | 9 -> 9 | 3 -> 3 |
| River (c) towns (on floodplain at the market) | unchanged | 41 -> 17 (25 towns set back to a terrace, each recorded) | 11 -> 4 (6 set back) |
| River setback as recorded (market to the river's centreline, so the market's starting offset and half the river's width are in it; the walk itself is capped at 500 m) | — | 122-621 m | 327-745 m (#9 745, #16 568, #0 551) |
| Guard refusals | 0 | 1 (#30) | 0 |
| **Hard gates** (`_towncensus_probe.gd`, 2 048 x 1 536 for 483920): housed p10 | held (identical rows) | 97.5 -> **97.5** | 98.8 -> **99.8** |
| Buildings, streets, ungated walls over drawn river / lake / sea | 0 | **0** | **0** |
| Markers across from their market, x1 / x4 / x16 / x64 | 0 | **0** | **0** |
| Towns losing their river | 0 | **0** | **0** |
| Towns losing a crossing (bridge or ferry) | 0 | **0 of 20** (3 gained one) | **0 of 1** (1 gained one) |
| Longest bridge with approaches (400 m gate) | as before | 395 m (pass) | 160 m (pass) |
| Ferry gates (length, landing in water) | pass | pass (9 ferries in 8 towns) | pass (the owner's #1: ferry 404 m, housed 91 %, unchanged) |
| Over-housed (over 125 %), not a gate | unchanged | 4 -> 5 | 1 -> 3 |

**Research bars not met, for the owner:** (1) "set back without a reason: 0": the guard refused #30, a capital, because the rule's layout had fewer crossings (a count; whether it lost its crossing outright was not checked), so it stays 318 m back with no reason. Should the guard compare the count, or only refuse a town that loses every crossing?
(2) B-FK1: four badged hamlets per world have no quay, and their nearest building stands 29-36 m from the drawn sea, over
B-FK1's 23 m, because the harbour street stops 5 m short of the 22 m raster's sea, which stands up to a cell's diagonal
landward of the drawn shore (CS-3's landing hard would close it); (3) boxes with under 2 % sea are not coastal to the rule
(the badge's own test), so two hamlets keep markets 838 and 1 030 m from a sliver of sea at the box's edge.

## 9. Ruling IX built (2026-12-06)

**Owner, Ruling IX:** (1) yes, a reason-free town's market point comes to the water; (2) a sheltered shore takes half
`H_SURGE`, the value fixed after a sweep against frames; (3) at 384 the river rule acts only where section 3.4's walk
finds a terrace and otherwise reports "no terrace in reach"; each behind a hidden switch, new worlds only. Evidence:
`cartalith-native/docs/evidence/coastal-setback-ix-2026-12-06/`. Status lives in `cartalith-native/docs/STATUS.md`
("Ruling IX"). The worlds are today's (the hypsometry and peak rulings of 2026-11-29 changed every world since
section 8's tables: seed 483920 at 2 048 x 1 311 now has 72 coastal towns by the census's test, where it had 33).

### 9.1 Point 1: already the rule

Section 8's `coast_market` acts for every town whose box holds sea by the badge's own 2 % test
(`urban_adapter::BOX_SEA_FRAC`), badged or not, so nothing was built. Re-measured (`sweep/cs0_h4_483920.txt`):

| Seed 483920 at 2 048 x 1 311, 72 coastal towns | Count |
|---|---|
| Market at the water, no reason (class b) | 42 |
| A recorded reason (surge, cliff, marsh), set back or held | 20 |
| Listed "set back without a reason" | 12 |
| of them: laid round their river's bank (the river rule's towns) | 5 (#5, a badged hamlet, is one: the guard refused its coastal layout) |
| of them: unbadged hamlets whose box holds under 2 % sea | 7, markets 540 to 955 m from that sea; 6 past the 600 m cap, #101 at 540 m |

Whether a box under 2 % sea counts as coastal stayed open here; owner Ruling IY item 2 answered it and section 9.9 builds it.

### 9.2 Point 2: the sheltered shore and the `H_SURGE` sweep

`urban_sheltered_surge` (hidden): a town on a sheltered shore (exposure under `E_EXPOSED`) reads a band of
`SHELTERED_SURGE_SHARE` (0.5) of `H_SURGE`. The sweep ran the product at 4, 6 and 8 m with the switch on, and at 4 m
with it off (`sweep.sh`, `sb_table.py`; headless dumps of every town through `cs0_probe.gd`):

| | switch off, 4 m | 4 m | 6 m | 8 m |
|---|---|---|---|---|
| 483920: coastal towns with a record (of 72) | 20 | 20 | 31 | 43 |
| 483920: set back for surge alone | 11 | 11 | 22 | 34 |
| 483920: surge beside a cliff or marsh reason | 4 | 5 | 6 | 7 |
| 483920: guard refusals | 2 | 2 | 2 | 2 |
| 483920: towns whose record differs from the 4 m column (markets that move) | 1 (#27 loses the surge reason) (0) | — | 13 (13) | 26 (25) |
| Owner's 532187: coastal towns with a record (of 5) | 3 | 3 | 3 | 3 |
| Owner's 532187: set back for surge alone | 1 | 1 | 1 | 1 |
| Owner's 532187: markets that move against the 4 m column | 0 | — | 0 | 0 |

Every surge-only set-back is a market standing 82-121 m from its sea instead of 70 m (most to 104 m, the first raster cell
past the 100 m band). **Frames** (`sweep_frames.png`: three towns, the map at x4 and the City Viewer at each height,
desktop 1600 x 900 through `tools/town_bank_drive.gd`, opened and looked at): the map draws the same low shore for #28
(flips at 6 m) and #117 (flips at 8 m) as for towns that never flip; at 6 and 8 m #28's market square stands one block
further inland with its harbour quarter still at the water; at 8 m #27 leaves a bare strip between its houses and the
sea. Nothing in the frames tells a 4 m shore from a 6 or 8 m one, because the in-box heights are the bilinear of 391 m
cells and read low within 100 m of any shore; a higher value only moves more towns. What separates the values is the
share: surge alone sets back 15 % of coastal towns at 4 m, 31 % at 6 m and 47 % at 8 m, and CS-0 read the text as
expecting the core back for 5 or 6 towns in 36 (14-17 %, section 7.7). **`H_SURGE` stays 4 m** (the research's start,
and section 3.2's own "start 4 m exposed, 2 m sheltered"). **A finding for the owner:** the half band on sheltered
shores changes one record and no layout on these two worlds: the sheltered shores measured here stand over 2 m at
their market point, or already had a cliff or marsh reason.

### 9.3 Point 3: the river rule on a coarse grid, and the coast's "no reading"

`urban_coarse_terrace` (hidden): on a coarse grid (a world cell over 625 m) section 3.4's walk runs on the in-box
heights, which there are the bilinear of 2 km cells: a "terrace" is ground 2 m above the channel within 500 m, the
valley's own slope. Where the walk finds none the town stays and records "no terrace in reach", as before. The coastal
rule does not act on a coarse grid; `Town::coast_unread` says so and Inspect shows "Coast: no reading".

Seeds at 384 x 288, the switch off against on (`m2/`, `m2_table.py` over `cs0_probe.gd` dumps; `m2/census_*.txt`):

| | 483920 | 912345 | 246371 | 83744 |
|---|---|---|---|---|
| River towns recording floodplain | 161 | 141 | 154 | 165 |
| Walk to a terrace (off -> on) | 0 -> 21 | 0 -> 9 | 0 -> 22 | 0 -> 12 |
| Recorded setback from the centreline, m (min / median / max) | 250 / 545 / 910 | 197 / 393 / 800 | 197 / 542 / 1 100 | 201 / 436 / 764 |
| Guard refusals (on) | 1 | 2 | 1 | 1 |
| Housed p10, % (off -> on) | 93.5 -> 95.0 | 92.3 -> 93.5 | 92.3 -> 93.5 | 93.5 -> 93.5 |
| Towns losing their river (off -> on) | 0 -> 0 | 1 -> 1 | 0 -> 0 | 0 -> 0 |
| Markers across from their market, x1 / x4 / x16 / x64 | 0 | 0 | 0 | 0 |
| Buildings / wall runs / streets over drawn river, lake or sea (off -> on) | 0 -> 0 | 1 wall run -> 1 | 0 -> 0 | 1 wall run -> 1 |
| Ferries; bridge towns (off -> on) | 14 -> 14; 0 -> 0 | 11 -> 11; 1 -> 1 | 11 -> 11; 1 -> 1 | 8 -> 8; 7 -> 7 |

Every town that walks is a hamlet, and every market that moves is one of them (asserted by `m2_table.py`). The
recorded distance is market to centreline, so it holds the market's starting offset and half the drawn river (several
hundred metres wide at 384); the walk itself is capped at 500 m. The census's reds (912345: #107 lays out no town, #7
a wall run over the drawn sea; 83744: a wall run over the drawn river) are the same with the switch off, so they are
`main`'s, not this rule's. **Frames** (`m2/coarse_walk_frames.png`, three walked hamlets, the map at x1, x4 and x16 and
the City Viewer, off and on, opened): off, each hamlet is strung along its river's bank; on, it stands back from the
river on its road with a lane down to the water; the census counts no marker across from its market at any zoom.

### 9.4 CS-3: the landing

`urban_landing` (hidden). **The point** is the water end of the path the layout already lays: the coastal rule's
harbour street (section 8), or a set-back river town's landing lane. **The walk** is `walk_minutes`, Tobler's function
over the in-box heights sampled every 11 m, straight from the market. **The hard** (`lay_hard`) is laid only for a
coastal-rule town with no harbour works: a `landing` detail from the street's end to the nearest point of the map's
drawn shore within 40 m (else the raster's edge, 5 m on), and one to three `boathouse` details (one per 1 500 people,
5 x 8 m, left out where they would stand in water or on a house). Inspect: "Landing: 279 m, 3 min on foot" under the
Setback and Reason rows. `lambda` and the low-slope, cleft and cove preferences of section 3.3 are not built: the
harbour street already aims at the nearest water a dry line reaches.

| 2 048 x 1 311, the switch on | 483920 | owner's 532187 | 912345 | 246371 | 83744 |
|---|---|---|---|---|---|
| Landings | 115 (59 coast, 56 river) | 14 (3 coast, 11 river) | 103 | 80 | 101 |
| Hards (coastal-rule towns with no harbour works) | 0 | 0 | 0 | 0 | 0 |
| Longest walk, minutes (bar: 30) | 6.1 | 10.6 | — | — | — |
| Towns whose market, houses or streets differ from the switch off | 0 of 245 | 0 of 43 | — | — | — |

At 384 (483920) the switch moves 0 of 236 layouts and reports 21 landings (the walked river towns' lanes). **The
finding for the owner:** no generated town in these five worlds lacks harbour works, so the hard is laid nowhere
in them. It is pinned by a fixture (a quay-less hamlet on a drawn shore: its hard ends on that shore to a third of a
millimetre, 71 m from its market) and its drawing is checked on a plate in the real shell on desktop, tablet and
phone (`inspect/landing_plates.png`).

### 9.5 CS-5: the record and the bars restated

**The record.** `moved_record`: where the layout's ring search moves a market the coastal rule placed (to dry ground
joined to the host's roads), the record names where the market stands and why ("its roads' bank"), instead of the
point the rule first chose. Three towns of the owner's world: #21 "set back 407 m (storm surge, its roads' bank)"
(was "set back 121 m" with its market 420 m from the drawn sea), #5 and #26.

**The census** (`cs0_hazard_census`, final build; `final/cs0_*.txt`):

| Bar (section 3.6 and 3.7) | 483920 at 2 048 | owner's 532187 at 2 048 |
|---|---|---|
| B-FK1: badged harbours whose nearest street, building, harbour works or hard's end is over 23 m from the drawn sea | 3 of 15 (5 by streets and buildings alone) | 2 of 5 |
| Harbour works (quay line, piers) themselves over 23 m from the drawn sea | 10 of 15 | 3 of 5 |
| B-FK2: a recorded set-back town's body past its setback + 23 m | 0 | 1 (#5: its raster's "sea" is the estuary the map draws as river) |
| B-FK3: coastal markets set back with no record | 12, 11 of them with the sea past the 600 m cap | 0 |
| Coastal setback as recorded, p90 / max (bar: 600 m) | 167 / 255 m | 407 / 407 m |
| River setback as recorded, p90 / max (market to centreline; the walk is capped at 500 m) | 549 / 719 m | 539 / 661 m |
| Walk from market to landing, maximum (bar: 30 min) | 6.1 min | 10.6 min |
| Guard refusals | 2 | 0 |

**Town census gates** (`_towncensus_probe.gd`, every Ruling IX switch off against all on; `gates/`): housed p10 98.8
and 98.8 (483920 at 2 048 x 1 536), 98.3 and 98.3 (owner's world); towns losing their river 0 and 0; markers across
from their market 0 at x1, x4, x16 and x64; buildings and streets over drawn water 0; every count equal in both arms.
Both arms exit 1 for reds that do not depend on these switches (two ungated wall runs over the drawn river on 483920;
on the owner's world one wall run over the drawn river and hamlet #26 at 20 % of its switch-off housing). The two
arms ran on the CS-3 build before the record-only change of this section; the on arm was run again on the final
build and its summary and gate lines are the same, byte for byte (`final/census_*.txt`).

### 9.6 For the owner

1. **B-FK1 stays open (2b (b)). Answered by Ruling IY item 1: restated to 54 m, section 9.8.** The hard closes nothing here, because every one of these hamlets has harbour works;
   the works themselves stand over 23 m from the drawn sea in 10 of 15 (the hamlets' nearest street or building at 20
   to 36 m), since the town's water is a 22 m raster that reaches up to a cell's diagonal landward of the drawn shore. Either B-FK1 is restated to 23 m plus that diagonal (54 m), or
   harbour works are carried on to the drawn shore (a change to `build_harbour`'s placement). Default: restate.
2. **Boxes under 2 % sea (2b (c)). Answered by Ruling IY item 2: any sea in the box makes a town coastal to the
   rule; built with the cap's interaction measured, section 9.9.** 7 hamlets on 483920 have a sliver of sea in their box and are not coastal to the
   rule; for 6 the sea is past the 600 m cap. Default: leave them; a town whose sea is past the cap is not coastal.
3. **The hard lies dormant** on the measured worlds. Default: keep it (it is the answer for a coast too steep for
   harbour works), and do not widen it to towns that already have a pier.
4. **A walk at 384 calls a 0.4 % valley slope a terrace** (2 m in 500 m on 2 km cells). That is what point 3 of the
   ruling asked for; 64 of 621 flagged hamlets move. Say so if a steeper bar is wanted there.

### 9.7 After the rebase: the coarse grid's housing guard, and the bars on `main`'s new worlds

Sections 9.1 to 9.5 were measured on the tree at `c2579124`. `main` then turned karst and carve on for new worlds
(GF-9), so the same seeds make other worlds. Re-measured on them (`post/`, `post2/`):

**The guard.** On the new seed 483920 at 384 x 288 the coarse walk took housed p10 from 95.0 to 92.3 %: three of
the 17 walked hamlets housed less (97.5 to 92.2, 100 to 96.2, 100 to 98.8), each above the guard's 0.9, and the
first of them is the p10 town. Section 3.7's bar is one point. A coarse grid's "terrace" is a slope read off cells
wider than the box, so the guard there now asks for all of the housing (`housing_keep`: 1.0 on a coarse grid, 0.9 on
a fine one; rules version 17): 14 walk, 4 are refused, no town houses less than with the walk off.

| Every Ruling IX switch off -> all on, final build | 483920 | 83744 | 912345 | 246371 | 483920 at 2 048 x 1 536 |
|---|---|---|---|---|---|
| Housed p10, % | 95.0 -> 95.0 | 91.0 -> 92.3 | 84.5 -> 84.5 | 89.8 -> 91.0 | 100.0 -> 100.0 |
| Towns losing their river | 0 -> 0 | 0 -> 0 | 0 -> 0 | 0 -> 0 | 0 -> 0 |
| Markers across from their market, x1 / x4 / x16 / x64 | 0 | 0 | 0 | 0 | 0 |
| Buildings over drawn water | 0 -> 0 | 0 -> 0 | 0 -> 0 | 0 -> 0 | 0 -> 0 |
| Reds both arms share (`main`'s) | none | 1 town with no street near its market | 1 street over the drawn river, 1 ferry shorter than half its river | none | 6 ungated wall runs over the drawn river, 1 town with no street near its market |

Hazard census, 483920 at 2 048 x 1 311 on the new world (`post2/cs0_483920.txt`): 66 coastal towns, 17 with a record,
B-FK1 restated 2 of 10, B-FK2 0, unreasoned 11 (9 with the sea past the cap), 53 coastal and 50 river landings, 0
hards, longest walk 6.0 minutes. The two drives pass on the rebased build (Inspect 27 checks, the plate 6; desktop).

### 9.8 Ruling IY item 1: B-FK1 restated to 54 m (2026-12-06)

Owner answer to 9.6 point 1: **B-FK1 is restated to 54 m**, the 23 m reach plus the 22 m water raster's cell diagonal
(22 x sqrt 2 = 31.1 m, so 54.1, written 54); harbour placement is unchanged and no layout moved. The census bar is
`town_river_census::cs0::FK1_REACH_M` (the literal 54.0, pinned by `b_fk1_is_restated_to_54_m`) and the line that
counts it is the last of `cs0_hazard_census`'s `CS0 quays` summary, printed beside the old 23 m reading.

Re-run on `main` at `412a3c37` (karst and carve on for new worlds), fresh `cs0_probe.gd` dumps at 2 048 x 1 311, the
census built in the same tree (`docs/evidence/coastal-setback-iy-2026-12-06/`):

| World | Badged harbours with sea in the box | Over 23 m (the old reading) | **B-FK1 over 54 m** |
|---|---|---|---|
| seed 483920 | 10 | 2 | **2 (8 of 10 pass)** |
| the owner's 532187 | 5 | 2 | **2 (3 of 5 pass)** |

The restatement moves **nothing on these worlds** (2 and 2 before and after). The hamlets at 28 to 30 m in these dumps
(seed 483920 towns 17 and 37) are river rows, outside the coast bar, so the 29-to-36 m hamlets of 9.5 are not in this
world's coast count. The four that are still over are all coastal towns whose sea is far (`surge+cliff`, their quay
508 to 1 244 m from the drawn sea, the nearest street or building 145 to 743 m): seed 483920 towns 7 (145 m) and 29 (364 m), the owner's city 5 (743 m) and village 21
(420 m). They are the cases Ruling IY item 2 (a box with any sea is coastal to the rule) and the 600 m cap measurement
address, not a raster-diagonal effect, so B-FK1 does **not** read 0 and is not closed by this restatement.
(**Corrected by section 9.9:** these four boxes hold over 2 % sea and are coastal to the rule already, so Ruling IY
item 2 does not reach them either; B-FK1 reads 2 and 2 after it.)

### 9.9 Ruling IY item 2: a box with any sea is coastal to the rule, and the 600 m cap (2026-12-06)

Owner: *boxes under 2 % sea are treated as coastal: any sea in the box makes a town coastal to the rule (the 600 m
cap's interaction to be measured)*. Built as `urban_coast_any_sea` (hidden; on for new worlds, off in
`WorldParams::defaults` and on load; rules version 18). Evidence: `cartalith-native/docs/evidence/coastal-setback-iy2-2026-12-06/`.

**What a "sliver box" is.** A town box whose own sea count (`UmWater::sea_frac`, the bilinear `field < sea_level`
cells of its 22 m raster, lakes excluded) is above 0 and at most 2 % (`urban_adapter::BOX_SEA_FRAC`). The harbour
badge, ports, sea lanes and the site kind keep the 2 % test; only `SetbackCtx::coast` reads the new switch.

**The cap, measured first.** The cap (`COAST_CAP_M`, 600 m) bounds how far from its sea the rule may stand a market
it sets back. It says nothing about how far a market may travel to reach the water, and a sliver is by its nature at
the box's edge: the box is 1 700 x 1 250 m, so a sliver on a long side is at least 625 m from the centre. Counted on
`cs0_probe.gd` dumps of the current tree (`cap_table.py`; a trace line per sliver box, removed before the commit):

| World | Settlements | Sliver boxes | Sea within 600 m of the box centre | Sea past it |
|---|---|---|---|---|
| seed 483920 at 2 048 x 1 311 | 246 | 10 (all hamlets) | 1 (#89, 539 m) | 9 (767 to 1 128 m) |
| seed 483920 at 2 048 x 1 536 (the town census's world) | 243 | 6 | 0 | 6 (780 to 904 m) |
| the owner's 532187 at 2 048 x 1 311 | 43 | 0 | 0 | 0 |
| seed 483920 at 384 x 288 | 236 | 0 | 0 | 0 |
| the owner's 532187 at 384 x 288 | 34 | 0 | 0 | 0 |

Then each arm was laid out on seed 483920 at 2 048 x 1 311 (the same dumps, the switch off against each variant):

| | A: every sliver box is coastal | B: a sliver box is coastal where its sea is within the cap of the box centre |
|---|---|---|
| Layouts that differ from the switch off | 10 of 246 | 1 of 246 (#89) |
| How far the market moves | 467 m (#89); the other nine 680 to 938 m, into the box's corner | 467 m |
| River hamlets whose market leaves their river for the sliver | 3 (#129, #184, #233; #233 keeps 111 of 186 houses, #184 loses its floodplain record) | 0 |
| Housing guard refusals among them | 0 (a hamlet houses its 400 either way, so the guard does not see the move) | 0 |
| Hards laid (`urban_landing`) | 6, each at a box corner | 0 (#89 has harbour works) |
| "Set back without a reason" in the hazard census (11 with the switch off) | not run | 10, 9 of them with the sea past the cap |

Plots from the dumps (`plot_past_cap_A.png`, opened; #166 and #215 were plotted and looked at too): under A the hamlets of #233, #184, #134, #219, #166 and #215 stand
against the corner of their box, 700 m and more from the point their roads meet at; #233 was a street village on
its river's bank and is a cluster by a cove with its river left behind; #219 is a wedge between two roads. Two of
the nine read well under A (#149 and #136 come to a harbour quarter the layout already builds at their far shore,
767 and 849 m from the box centre; under B that quarter stays detached from its hamlet, as it is today).
#89, the one inside the cap, is the case the owner's answer describes (`plot_89_within_cap.png`): with the switch
off it is a few houses at the box centre and a harbour quarter 540 m off at the shore; with it on the hamlet stands
at that harbour.

**Built: B** (`cartalith_civ::setback::sliver_coastal`). A box with any sea is coastal to the rule where its
raster's sea is no more than the cap from the box centre's cell, on the raster the rule itself reads
(`SetbackCtx::sea_m`). A labelled judgement on the table above: a town whose centre is farther from a sliver than
the rule may ever stand a market from its sea is not in reach of it, and bringing it there cost three river hamlets
their river. **For the owner:** if every sliver box should be coastal whatever the distance (A), it is one line
(`sliver_coastal` answering `true`); the table is what it does.

**Bars** (the switch off against on, the final build):

| | 483920 at 2 048 x 1 311 (dumps) | 483920 at 2 048 x 1 536 (town census) | owner's 532187 at 2 048 | 483920 and 532187 at 384 |
|---|---|---|---|---|
| Layouts that move | 1 (#89) | 0 | 0 | 0 and 0 |
| Housed p10, % | 98.8 -> 98.8 | 100.0 -> 100.0 | 98.3 -> 98.3 | no layout moves |
| Towns losing their river; markers across from their market at x1, x4, x16, x64; buildings over drawn water | #89 has no river | 0; 0; 0 (both arms) | 0; 0; 0 (both arms) | no layout moves |
| B-FK1 (over 54 m) | 2 of 10 -> 2 of 10 | | 2 of 5 (no sliver box) | |
| B-FK3, set back without a reason | 11 -> 10 (9 past the cap) | | 0 | |

The town census exits 1 in both arms for reds that are `main`'s and the same with the switch off (483920: six
ungated wall runs over the drawn river, one town with no street near its market; the owner's world: one wall run,
and hamlet #26 under a quarter of its switch-off housing). On a coarse grid the coastal rule does not act, so the
switch can only add "Coast: no reading" to a sliver box's Inspect; neither 384 world has one.

**What this item does not do.** Section 9.8 expected it to reach the four badged harbours still over B-FK1. It does
not: seed 483920's #7 and #29 and the owner's #5 and #21 have boxes over 2 % sea and are coastal to the rule
already (set back for surge and cliff, their quays 508 to 1 244 m off). B-FK1 stays 2 of 10 and 2 of 5.


### 9.10 Ruling IZ item 2: harbour works only within walking reach of the town (2026-12-06)

Owner, Ruling IZ: (1) section 9.9's cap stands as shipped; (2) *harbour works are laid only within walking reach of
the town*, for hamlets such as seed 483920's #136 and #149. Built as `urban_harbour_reach` (hidden; on for new
worlds, off in `WorldParams::defaults` and on load; rules version 19). Evidence:
`cartalith-native/docs/evidence/coastal-setback-iz2-2026-12-06/`.

**What was wrong, read at the symbols.** A town on the map's water with no river in its box takes its shore from the
water raster (`cartalith_urban::site::shore_from_mask`) and its harbour point at the shore vertex nearest the **box
centre** (`build_site`), and `cartalith_urban::water::build_harbour` then lays a quay, a back street, stubs, piers
and a road to the market there, asking only that the water is navigable (40 open-water cells) and the shore no
cliff. It never asks how far that is. A box is 1 700 x 1 250 m, so a cove in its corner gives a hamlet at the centre
a harbour quarter up to a kilometre off, with houses of its own round the quay.

**The reach: 600 m, a labelled judgement** (`cartalith_urban::setback::HARBOUR_WALK_M`). The research's walking
limit is 30 minutes (section 3.2, Marchetti), about 2.5 km on the flat: longer than a box's diagonal, so it can
refuse nothing inside one. The limit that binds inside a box is the owner's own 600 m (`COAST_CAP_M`, Ruling HS: the
farthest the coastal rule stands a market from its sea; Ruling IZ item 1: whether a sliver of sea is in reach of a
town at all), 7 minutes on the flat at Tobler's 5.04 km/h and inside the Lynton-Lynmouth and Schinoussa band
(0.26 to 1.2 km, section 0). So one distance now answers both "is this sea in reach of the town" questions. It is
measured straight from the market to the harbour point, as the works' own road to the market is laid.

**Measured first** (`reach_table.py` over `cs0_probe.gd` dumps of `main` at `51088d18`; market to the nearest point
of the works, the quay line and the piers):

| World | Shoreline harbours (sea or lake; not a river port) | Their works' distance from the market | Over 600 m |
|---|---|---|---|
| seed 483920 at 2 048 x 1 311 | 46 (43 on coast or bay sites, 3 in sliver boxes) | coast and bay 45 to 222 m (median 60); sliver boxes 54, 730 and 782 m | **2: #149 (730 m) and #136 (782 m)** |
| the owner's 532187 at 2 048 x 1 311 | 2 | 2 and 43 m | 0 |
| seed 483920 at 384 x 288 | 6 | 6 to 210 m | 0 |
| the owner's 532187 at 384 x 288 | 4 | 2 to 94 m | 0 |

(Section 9.9 measured those two boxes' sea 767 and 849 m from the box centre, where the market stands; the works
reach a little toward it by their back street.) Every badged harbour on a coast or bay site has its works within 222 m, so
the rule takes works from no badged port on these four worlds.

**When no shore is in reach: no harbour works, and no landing.** The hamlet is then an inland hamlet with sea in the
corner of its box, which is what Ruling IZ item 1 already says of it (its sea is past the cap, so it is not coastal
to the rule). A hard (CS-3) is a coastal-rule town's harbour street meeting its water; these hamlets have no such
street, and a hard 750 m from the houses would be the same detached object, smaller. The town keeps a record of why
it has no quay (`Town::site.harbour_invalid`, `"out of reach"`, beside the reference's `"unnavigable"` and
`"cliff"`). **Ports and sea lanes are untouched:** the harbour badge, `civ.port_reach` and `civ.sea_lanes` read the
box's sea (`um_box_has_sea`, over 2 %), never the layout's works, and the two hamlets were never badged.

**Scope: a shoreline harbour, not a river port** (`build_harbour`'s `!rk`). A river town's port is on its own river
by the bank rules, a little downstream of its bridge point, and a town stretched along its river has its port
inside its streets at a distance from the market that says nothing: seed 483920's city #21 has its port 722 m
from its market and among its houses; the owner's capitals #7 and #0 have theirs at 861 and 732 m. The market's
distance would take those away, so it is not asked of a river port. **For the owner (a finding, not built):** many
river hamlets do have a bare quay line and piers far from their houses, on another reach or branch of the river
(plot `plot_river_ports.png`: #216's stand 815 m off on the other tributary, #4's 996 m off at the box's edge). By
the market-to-works distance over 600 m: 22 of 132 river ports on seed 483920 at 2 048, 6 of 33 on the owner's
world, and 54 of 137 and 14 of 28 at 384. The cure there is where the port is put (near the market's bank), not
whether it is laid; it needs its own measure of "inside the town" and is a separate row.

**Bars** (`urban_harbour_reach` forced off against on in one build; the off arm is `main` town for town: 0 of 246,
43, 236 and 34 rows differ from the dumps of the tree before the change):

| | 483920 at 2 048 x 1 311 | owner's 532187 at 2 048 x 1 311 | 483920 at 384 | 532187 at 384 |
|---|---|---|---|---|
| Layouts that move | **2 of 246 (#136, #149)** | 0 of 43 | 0 of 236 | 0 of 34 |
| Towns with harbour works | 178 -> 176 | 35 -> 35 | 143 -> 143 | 32 -> 32 |
| Badged harbours, and those with works | 10 and 10 -> 10 and 10 | 5 and 5 | 6 and 6 | 10 and 10 |
| Housed p10, % | 98.8 -> 98.8 | 98.3 -> 98.3 | 95.0 -> 95.0 | 97.5 -> 97.5 |
| B-FK1 (over 54 m) | 2 of 10 -> 2 of 10 | 2 of 5 -> 2 of 5 | | |
| Quays in the hazard census, and those over 23 m from the drawn sea | 37 and 9 -> 35 and 9 | 4 and 3 -> 4 and 3 | | |
| "Set back without a reason" (coast) | 10 -> 10 | 0 -> 0 | | |

The two hamlets, off -> on: #136 quay streets 4 -> 0, buildings 109 -> 157, streets 2 305 -> 1 784 m; #149 quay
streets 5 -> 0, buildings 129 -> 178, streets 2 382 -> 1 184 m; both house 400 of 400 either way and neither market
moves. Without the far quarter taking a share of the growth, each is one hamlet round its road
(`plot_136_149.png`, opened: buildings and streets in one picture, off beside on).

**B-FK1 is not moved by this, and the reason is now read.** Section 9.9 and the backlog expected this change to
reach it. It does not: the four badged harbours still over 54 m (seed 483920's #7 and #29, the owner's #5 and #21)
are all **`riverthrough` sites**, river towns whose box also holds over 2 % sea. Their harbour works are a river
port on their river, 508 to 1 244 m from the drawn sea, and the bar measures to the sea. **For the owner:** either
the bar counts a river port as the works of a river town with sea in its box (it then reads 0 on both worlds if
each port is within 54 m of its river, to be measured), or such a town is given a sea quay as well. Neither is this
ruling's change.

### 9.11 Ruling JA: river towns by the sea, and far river ports (2026-12-06)

Owner, Ruling JA (after `8922f686`): (1) a river-through town with sea in its box also gets a **sea quay** at the
drawn sea, beside its river port, so B-FK1 reads its sea works; (2) a river hamlet's port standing far from its
houses is **moved to the market's own bank**. Built as two hidden switches, `urban_sea_quay` and
`urban_port_near_market` (on for new worlds, off in `WorldParams::defaults` and on load, `NOT_OFFERED`; both ride
the setback's context as Ruling IZ's reach does; rules version 22). Opus, by the owner's rule for town placement
(2026-12-06): the results below are for the owner to judge whether Fable is needed. Evidence:
`cartalith-native/docs/evidence/coastal-setback-ja-2026-12-06/`.

**Item 2, read at the symbols.** A river site's port is `site.harbour`, set by `cartalith_urban::site::build_site` a
little downstream (95 m) of the bridge point, which is the flattest crossing in the middle half of the centreline,
however far that is from the market; `water::build_harbour` then lays the quay on the centreline's left bank (both
banks are land, so its water test never turns it). With `urban_port_near_market` a town under 600 people
(`setback::PORT_MOVE_MAX_POP`, the generator's own hamlet line, where it gives a hamlet no church) whose port stands
over 600 m (`HARBOUR_WALK_M`) from its market has the port moved to the centreline vertex nearest the market
(`setback::port_near_market`) and its quay laid on the side of the channel the market stands on
(`water::HarbourOpts::market_bank`). Cities and capitals are not asked: their ports stand inside their streets.

**Item 1, read at the symbols.** A `riverthrough` site is a river town whose box holds over 2 % sea; its only
harbour works were the river port. With `urban_sea_quay`, where that river port was built, `setback::sea_quay` lays
a second harbour's works with `build_harbour`'s own body (split out as `water::harbour_at`; `build_harbour`'s draws
and output are unchanged, the 58-case golden is green) on the shore of the setback raster's sea cells (lakes
excluded), as `site::shore_from_mask` traces a coastal town's, on its own draw stream, with no mole and no defence.
The shore point is the one nearest the river port among those that are dry, no cliff (`build_harbour`'s 0.5),
within 600 m of the market or the town's own radius where larger, **joined to the market by dry ground** (no
water on the straight line between them), and not under the river: a sea cell within the river's half width plus
a cell of its centreline, or under one of the map's drawn river strokes, is the river's. Those last two were
found by looking: the first build laid seed 483920 #7's "sea" quay on its river bank 125 m from the drawn sea (the
map draws a river mouth's open water as sea under the river's stroke) and the owner's #5's inside its 385 m wide
river, and #21's across its river from the town.

**A housing guard** (`generate::generate_ja`): a town the rule acted on is laid out again with both switches off and
the rule's layout is kept only where it houses the setback's share of that one (0.9 on a fine grid, all of it on a
coarse one, `setback::housing_keep`), as Ruling HS's guard keeps a set-back market. Measured before it: the owner's
532187 at 384 x 288 fell from housed p10 97.5 to 90.4 % (its town #28 from 2 298 to 1 804 of 2 250 with a sea quay;
three small towns with moved ports to 359, 374 and 463 of 400, 400 and 498). With it, 97.5 to 98.8.

**Bars** (both switches forced off against on in one build; the off arm is `main` at `78fc1bb6` town for town on all
four worlds, 0 rows differ; market to works is the nearest point of the works, quay line and piers):

| | 483920 at 2 048 x 1 311 | owner's 532187 at 2 048 x 1 311 | 483920 at 384 | 532187 at 384 |
|---|---|---|---|---|
| Layouts that move | 31 of 246 | 6 of 43 | 54 of 236 | 12 of 34 |
| ... by `urban_sea_quay` alone / `urban_port_near_market` alone | 12 / 25 | 1 / 5 | 6 / 50 | 3 / 9 |
| River ports over 600 m from their market | 22 -> 4 | 6 -> 2 | 54 -> 21 | 14 -> 8 |
| ... of towns under 600 people | 21 -> 3 | 4 -> 0 | 50 -> 17 | 11 -> 5 |
| River-through towns with a sea quay | 0 -> 12 of 18 | 0 -> 1 of 3 | 0 -> 6 of 26 | 0 -> 3 of 6 |
| Housed p10, % | 100.0 -> 100.0 | 98.4 -> 98.4 | 96.2 -> 98.8 | 97.5 -> 98.8 |
| B-FK1 (badged harbours over 54 m, `cs0_hazard_census`) | 1 of 10 -> 1 of 10 | 2 of 5 -> 2 of 5 | | |
| Badged harbours whose works stand over 23 m from the drawn sea (the same census) | 6 -> 1 | 3 -> 2 | | |
| Badged harbours with no works within 54 m of the drawn sea (`ja_table.py`, from the dumps) | 5 -> 1 (#29) | 3 -> 2 (#5, #21) | 3 -> 2 | 6 -> 3 |
| No market moves | yes | yes | yes | yes |

(B-FK1 counts the nearest street, building, hard or harbour works; it reads 1 of 10 on seed 483920 before this
change, not section 9.10's 2, on `main` at `78fc1bb6`. Read by the works alone, the sea quays take the badged
harbours without works near the drawn sea from 5 to 1 and from 3 to 2: what is left is #29 on seed 483920 and the
owner's #5 and #21, whose sea is across or under their river.) The
town census (`_towncensus_probe.gd`, seed 483920 at 2 048 x 1 536 and the owner's world) reads the same bars in both
arms and exits 0 in both. After the rebase onto `main` at `01d80331` (Ruling JB) the same towns move on all four
worlds.

**The named towns** (seed 483920 at 2 048 unless said; plots `plot_*.png`, frames `frames_*`):
- **#7** (town, riverthrough, badged): a sea quay on the south shore 367 m from its market, its works 1 m from the
  drawn sea; the town grows to it (buildings 527 -> 750, housed 2 491 -> 3 011 of 2 072); its river port stands.
- **#29** (town, riverthrough, badged): **no sea quay**: the sea in its box lies across its river's loop from the
  market, so no shore point is joined to it by dry ground. B-FK1 stays red for it.
- **#216** (hamlet): port 815 -> 45 m from the market, at the junction; the hamlet is laid round it as a compact
  cluster (buildings 152 -> 87, housed 390 -> 452 of 400) instead of a strip along the river.
- **#4** (hamlet, market set back 445 m from its floodplain): port 996 -> 407 m, at the centreline vertex nearest
  the market; its quay and piers stand in the drawn river in the plot (the map draws the river wider there than the
  town's centreline width), so no quay street is laid.
- **The owner's #5** (city) and **#21** (village): **no sea quay**. #21's sea lies past its river's mouth across the
  river from the market; #5's nearest drawn sea is 985 m from its market, and every sea cell nearer lies under its
  385 m wide river. B-FK1 stays 2 of 5 for them. The owner's #23 (village) gets one, 65 m from its market.

**For the owner.** The sea quay reaches only river towns whose sea is on the town's side of the river; for #29, #5 and
#21 the sea is across or under the river, and B-FK1 can only go green for them if the bar counts their river port, or
the town is allowed a quay it reaches by its bridge. A moved port can land in drawn water where the map draws the
river wider than the town's centreline width (#4).

### 9.12 Ruling JD: the river port counted, and moved ports at the drawn river edge (2026-12-06)

Owner, Ruling JD (Ruling JA's two leftovers): (1) for a river-through town whose sea lies across its river or under it,
B-FK1 counts the river port as its works (a census bar change, no layout change); (2) a river port moved to the
market's bank is placed at the map's drawn river edge where the drawn river is wider than the town's own river line, so
its quay street is laid. Opus, by the owner's rule for town placement: the results are for the owner to judge. Evidence:
`cartalith-native/docs/evidence/coastal-setback-jd-2026-12-06/`.

**Item 1, the census** (`town_river_census::cs0_sea_across_river`, read in `cs0_hazard_census`). A badged town laid out
`riverthrough` has its sea "across or under its river" where the straight line from its market to the nearest drawn sea
sample of the dump's lattice passes a sample under a drawn river stroke (the lattice draws a stroke over sea, so a sea
under the river is the same test). For such a town B-FK1 takes its river port's works (quay line and piers, every 4 m)
and their gap to the drawn water they stand at, sea or river, beside the gap it already read. It reads exactly the
three towns the ruling names, and no other, in every arm:

| | B-FK1 before (over 54 m) | B-FK1 with item 1 | Towns it counts (river port's gap to drawn water; the sea works' gap B-FK1 read) |
|---|---|---|---|
| seed 483920 at 2 048 x 1 311 | 1 of 10 | **0 of 10** | #29 (0 m; 237 m) |
| owner's 532187 at 2 048 x 1 311 | 2 of 5 | **1 of 5** | #21 (25 m; 364 m), #5 (**93 m**; 743 m) |

The owner's **#5 stays red**: its river port is counted, but its works stand 93 m from the drawn water. The city's own
river line is 385 m wide and the map draws its river about 140 m wide there (the drawn stroke ends about 84 m out from
the centreline on the port's side, the town's 22 m raster about 160 m out), so the reference's quay, laid at half the
line's width plus 4 m (196 m out), stands on dry land beyond both: the inverse of #4's case below. Counting it green
regardless of that gap would be counting the existence of a port, not its works at the water; that is the owner's call.

**Item 2, the layout** (`cartalith_urban::water::drawn_edge`, through `HarbourOpts::drawn_rivers`; the existing hidden
switch `urban_port_near_market`; rules version 23). For a port Ruling JA moved, each quay point on the market's side
walks out from the centreline along its normal: where the reference quay point (half the line's width plus 4 m) lies
under one of the map's drawn river strokes, the piers start where the walk leaves those covering strokes, and the quay
stands at the first point at least 4 m past that edge that the town's own water raster calls dry. The reference's quay
is kept where the walk runs along a stroke rather than across it (it has not left the covering strokes within the
widest one's width: seed 483920's #216, a port at a junction, had its quay laid 400 m down its river in the first
build), where the raster's dry ground is over 62 m past the drawn edge (`QUAY_RASTER_REACH_M`, two cell diagonals of
the 22 m raster; #4 measured 48 m), and where the straight line from the quay to the market crosses a drawn stroke (the
quay would not be on the market's bank: #31 and #82, ports at a junction, had it on the trunk's far bank in the first
build). Found by plotting the first build, as section 9.11's two fixes were.

**Measured** (`on` against Ruling JA's build `ron`; every changed town also differs from the build with the switch
forced off, so every change is the switch's; no market moves anywhere):

| | 483920 at 2 048 | owner's 532187 at 2 048 | 483920 at 384 | 532187 at 384 |
|---|---|---|---|---|
| Layouts that change | 3 of 246 (#4, #28, #52) | 1 of 43 (#6) | 5 of 236 | 2 of 34 |
| ... with quay streets 0 before and some after | #4 (0 -> 3), #52 (0 -> 2) | none (#6: 2 -> 1) | all 5 (#10, #16, #48, #50, #190) | 2 (#7, #22) |
| Housed p10, % | 100.0 -> 100.0 | 98.4 -> 98.4 | 98.8 -> 98.8 | 98.8 -> 98.8 |

(At 384: #10 0 -> 2, #16 0 -> 2, #48 0 -> 3, #50 0 -> 5, #190 0 -> 4 quay streets; #190's quay stood across the river
from its houses and now stands at them; `compare_jd.txt`.) Seed 483920's #4: quay samples on water 13 of 13 -> 6 of 26,
quay streets 0 -> 3, the quay 390 m from its market; the hamlet is laid round the port as a compact plan (buildings
179 -> 149, housed 400 -> 499 of 400). #52 lost its western strip (buildings 161 -> 91) and still houses 400 of 400;
#28 already had quay streets (5 -> 4). The town census gates (`_towncensus_probe.gd`, seed 483920 at 2 048 x 1 536 and
the owner's world, the switch off and on) exit 0 in all four runs and read the same bars in both arms (housed p10
100.0 and 98.4). B-FK1 does not move with item 2 (it reads badged harbours; every changed town is a river hamlet).

**For the owner.** (a) The owner's #5: B-FK1 now counts its river port and still reads it red, because the town's
river line is wider than the river the map draws, so its quay stands 93 m inland of the drawn water; item 2's rule
covers only the opposite case (the drawn river wider than the line). (b) Item 2 keeps the reference's quay, still in
drawn water with no street, where the drawn edge is not on the market's bank or the walk runs along a stroke (seed
483920's #31, #82 and #216 at 2 048 are such ports at a junction).

### 9.13 Ruling JE: quays at the drawn edge where the drawn river is narrower, and junction ports (2026-12-06)

Owner, Ruling JE (section 9.12's two leftovers): (a) a river port's quay also moves to the drawn river edge where the
map draws the river narrower than the town's own river line (the owner's 532187 #5); (b) junction ports (seed
483920's #31, #82, #216) are fixed by finding the right bank instead of keeping the old quay. Behind the existing
hidden `urban_port_near_market`; rules version 24; Opus, by the owner's rule for town placement: the results are for
the owner to judge. Evidence: `cartalith-native/docs/evidence/coastal-setback-je-2026-12-06/`.

**The rule** (`cartalith_urban::water::drawn_edge` and `walk_edge`, called from `harbour_at` for every river port when
the switch hands it the map's drawn strokes; `keep_quay_points`; `generate`'s `ja_guard_share`):

- **(a), any river port, moved or not.** Where the reference quay point (half the line's width plus 4 m out, on the
  market's side) is under no drawn stroke, the walk from the centreline finds the drawn edge (forward while the
  centreline is under a stroke, or back to the drawn water where the centreline itself is drawn dry, at most the
  line's width) and the quay stands 4 m past it. It acts only where the reference's own piers (13 m here, 0.55 of the
  width up to 13 m, times the harbour scale's root) would not reach the drawn water: without that test 103 of 246
  towns on seed 483920 at 2 048 moved by a few metres, because the town's line is drawn a few metres wider than the
  map's river almost everywhere. The quay then stands inside the town's own river band, which the town's water test
  calls water by construction, so its quay streets are judged by the drawn strokes (`map_dry`), a quay lane runs
  inland to the town's first dry ground where the harbour road to the market starts (`QUAY_BAND_PROV`,
  `QUAY_LANE_PROV`), and the wet-quay sweep keeps both.
- **(b), a moved port.** Where its reference quay point is not on the market's bank (in drawn water, or across a
  drawn river from the market) and the walk along the normal finds no edge (it runs along a tributary, or ends on the
  trunk's far bank), the nearest drawn bank on the market's bank is taken over 32 directions (the first build's single
  direction toward the market drew #31's quay into a 1 m stub at a market that stands at the drawn edge).
- **One quay, not a comb.** A quay keeps only its shore points at the drawn edge where two or more found it, else
  only its reference points on the market's bank where two or more are (the first builds drew #5's quay alternately at
  the drawn edge and 170 m inland, and #82's from the bank by the market out across the trunk).
- **Housing.** A town where only (a) acted is laid out again with the switch off and keeps the rule's layout only
  where it houses the whole of that layout's people or its target, whichever is less (share 1, a labelled judgement:
  the rule moves a quay and nothing else). Measured without it: the owner's 532187 #11 at 2 048 (a town of 1 868
  whose far port, 500 m off across the river, moved to its own bank) housed 1 804 against 2 148 and took the world's
  housed p10 from 98.4 to 98.3 %. With it #11 keeps Ruling JD's layout.

**Measured** (`on` against `main` before JE, `base`; every changed town also differs from the build with the switch
forced off; `je_table.txt`, `compare_je.txt`):

| | 483920 at 2 048 | owner's 532187 at 2 048 | 483920 at 384 | 532187 at 384 |
|---|---|---|---|---|
| Layouts that change | 15 of 246 | 5 of 43 | 36 of 236 | 7 of 34 |
| ... of them the switch-off layout (housing guard) | none | none | 1 (#145) | 1 (#10) |
| ... of the changed towns, quay gap to the drawn water over 0 m, before -> after | 7 -> 1 | 3 -> 1 | 24 -> 2 | 4 -> 1 |
| Housed p10, % | 100.0 -> 100.0 | 98.4 -> 98.4 | 98.8 -> 98.8 | 98.8 -> 98.8 |
| Markets moved | 0 | 0 | 0 | 0 |

(The quay gap is the nearest sample, every 4 m, of the quay line and piers to the dump's drawn sea, lake or river
cells at 8 m.) The named towns at 2 048: the owner's **#5** quay gap 97 -> 20 m on the dump's lattice (the census's own
measure, below, 12 m), quay streets 11 -> 13 along the drawn edge with its lane up to the town; seed 483920's **#31**
quay streets 0 -> 1, **#82** 0 -> 2, **#216** 0 -> 1, each quay on the market's bank of the drawn river by its market.
Losses, for the owner: the owner's **#4** (a moved hamlet) has its quay at the drawn edge but quay streets 6 -> 0
(housed 499 -> 400 of 400); seed 483920's #28 4 -> 2 and #51 6 -> 4; at 384 seed 483920's capital #5 27 -> 15 and
hamlet #67 6 -> 2.

**B-FK1** (`cs0_hazard_census`, `cs0/`): seed 483920 unchanged (1 of 10 as restated, 0 of 10 with Ruling JD's count);
the owner's 532187 **1 of 5 -> 0 of 5** with Ruling JD's count: #5's river port now 12 m from the drawn water (93 m
before). The town census gates (`_towncensus_probe.gd`, `gates/`: seed 483920 at 2 048 x 1 536 and the owner's world, the
switch forced off and on) exit 0 in all four runs and read housed p10 100.0 and 98.4 % in both arms, with 0 buildings
in water and 0 street edges over the drawn river.

**Frames** (`tools/town_bank_drive.gd` in the real shell, desktop, `frames/`; opened): with the switch on, #31's, #82's
and #216's piers stand at their own bank by the market in the City Viewer; #5's quay and lane stand inside the river
the City Viewer draws at the town's own 385 m line (with the switch off its quay ran along that river's edge); the
map at x4 and x16 draws the marker, not the plan. Each run reads the drive's Ruling HM marker checks red for #31, #82
and #5 in both arms, so not this rule's.

**For the owner.** In the City Viewer the town draws its river at its own line's width (385 m for #5), so #5's quay
at the drawn edge draws inside the City Viewer's river; on the map it stands at the drawn water. The quay-street
losses above.

### 9.14 Ruling JH: keep the quay streets, the City Viewer's river at the drawn width, the CARTO chip (2026-12-07)

Owner, Ruling JH (section 9.13's leftovers): (1) a quay moves to the drawn river edge only if the town keeps at least as
many quay streets; (2) the City Viewer draws a town's river at the map's drawn width where the town's own line is wider;
(3) the phone's CARTO context chip passes taps through to the map. (1) and (2) ride the hidden `urban_port_near_market`;
rules version 25; Opus, by the owner's rule for town placement: the results are for the owner to judge. Evidence:
`cartalith-native/docs/evidence/coastal-setback-jh-2026-12-07/`.

**The rule.** (1) `cartalith_urban::generate`'s `keep_quay_streets`, run first in `generate_ja`: where the layout's
river port has any quay point where `water::drawn_edge` placed it (`HarbourWorks::drawn_edge`), the town is laid out
again with every quay at the reference's inset (`SetbackCtx::quay_at_reference`, which only withholds the drawn strokes
from the harbour; Ruling JA's port move still stands) and the drawn-edge layout is kept only where its live quay-class
streets, Ruling JE's quay lane left out (`quay_streets`), are at least as many; ties keep the move. Ruling JA's housing
guard then runs as before. (2) `cartalith_civ::urban_adapter::view_river`: with the switch on, for a river town on the
riverbank geometry (whose raster runs hold no river band) whose line is wider than every drawn stroke through its box,
the layout carries those strokes (`UrbanLayout::drawn_river`, frozen with the town under `drawn_river` and
`drawn_river_w`), and both looks draw them as round-capped bands in place of the town's band and of the line fallback
(`urban_shore.gd::draw_drawn_river`; `smooth_water_poly` and `smooth_river` answer empty then). A box that also holds a
river drawn wider than the town's line keeps the town's band (a labelled ceiling). (3) `viewport_host.gd::
set_viewport_context` sets the chip `MOUSE_FILTER_IGNORE` on the phone and `PASS` elsewhere (the tooltip).

**Measured** (`on` against `main` at `c13b6fe5`, Ruling JE's build; `compare_jh.txt`; quay counts from the dumps, which
include the quay lane, one or two edges):

| | 483920 at 2 048 | owner's 532187 at 2 048 | 483920 at 384 | 532187 at 384 |
|---|---|---|---|---|
| Layouts that change | 6 of 246 | 3 of 43 | 15 of 236 | 4 of 34 |
| Housed p10, % | 100.0 -> 100.0 | 98.4 -> 98.4 | 98.8 -> 98.8 | 98.8 -> 98.8 |
| Markets moved | 0 | 0 | 0 | 0 |

The named losses come back: the owner's **#4** quay streets 0 -> 6 (housed 400 -> 499 of 400), seed 483920's **#28**
2 -> 5 and **#51** 4 -> 6 at 2 048, at 384 its capital **#5** 15 -> 27 (housed 23 982 -> 23 223 of 20 000) and #67
2 -> 6. A town whose dump count reads lower after (532187's #19 6 -> 5, 483920's #7 at 384 8 -> 6, 532187's #9 at 384
5 -> 4) is one the guard judged without the lane, which the dump counts: #19's JE layout held 4 quay streets and a
two-edge lane against the reference's 5 (traced; the other two not traced). The owner's **#5 at 2 048 is unchanged** (13 quay streets in both arms; its row identical in both
dumps), so B-FK1 stays as section 9.13 left it, 0 of 5 with Ruling JD's count.

**Frames** (`frames/`, `tools/town_bank_drive.gd` in the real shell, desktop; opened): #5 in the City Viewer at x1
draws, before, the town's own 385 m line across the foot of the plan with the piers standing inside it; after, the
map's drawn river along the town's south-west wall (where the map at x16 draws it, beside the town and into the lake)
and the lake, the piers at the water's edge and the quay lane running down to them. The map frames match between arms.
Both runs read the drive's Ruling HM marker check red for #5 in both arms (section 9.13), not this rule's.

**The chip** (`touch/`): `_pinpalette_touch_probe.gd` leg P5, a castle armed and a tap on a bare map point inside the
chip, drops the pin there (tip 0.00 px off, one undo step) at 393 x 852 and 1 080 x 2 340; red on `main`; red with the
chip `PASS` on the phone again.

**Mutants**: 9 Rust (`mutants_rust.txt`) and 3 shell, all killed.

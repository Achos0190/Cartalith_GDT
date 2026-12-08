# River hulls: a rebalance of the planner's hull table (Ruling IO item 2)

**A scope of 2026-11-30, for the owner to decide before anything is built.** Ruling IO (owner, 2026-11-30) after
Ruling IM: *"scope a hull-table rebalance (the Longship is recommended on 47 of 47 offers): measure first, propose hull
speeds, costs, cargo and draft limits per river size with sources, owner decides before any build."* This document
defines; it does not track. Status is `cartalith-native/docs/STATUS.md`'s.

Evidence tags: **[code]** read at the symbol on this tree; **[measured]** this pass's harness output;
**[cited]** a source opened on 2026-11-30 (named); **[recalled]** from memory, not re-checked in this pass, to be
confirmed before it pins a constant; **[judgement]** a labelled choice.

## 1. What decides the hull today

### 1.1 The table (`cartalith_civ::jp_ship_stats`, the reference's `JP_SHIPS`, line 17318) [code]

Only four hulls may work a river (`ShipStats::river`); the rest are sea hulls and never reach a river offer.

| Hull | Speed through water, km/h | Cargo, kg | Crew | River | Sea | Refused water | Draft |
|---|---|---|---|---|---|---|---|
| River Barge | 2.0 | 30 000 | 12 | yes | no | River with Rapids | not modelled |
| Keelboat | 4.0 | 8 000 | 8 | yes | coastal | none | not modelled |
| River Galley | 5.0 | 3 000 | 30 | yes | no | River with Rapids | not modelled |
| Longship | 11.0 | 5 000 | 40 | yes | open sea | none | not modelled |

Every figure is the reference's, taken as given (the doc comment says so). No hull has a draft, so no river is ever too
shallow for any hull; the only per-river refusal is the rapids list.

### 1.2 How a hull's day is costed (`jp_calc_water_ex`) [code]

Under Ruling IM a channel stage's ground speed is `v_g = v_w + v_c cos θ`, with `v_w` the hull's speed times the
terrain (`jp_terrain_water_mod`: Calm 1.00 ... Rapids 0.50), pace, infrastructure and weather terms, over a 9-12 h
sailing window (`jp_water_window`). Upstream against a current the hull cannot stem, the crew tracks at 1.5 km/h for
12 h (`river_class::TRACKING_KMH`) if that beats the hull's own still-water day; otherwise the stage is refused (the
River Barge, 2 km/h).

### 1.3 How the recommended hull is picked (`river_stretch::jp_rank_river_vessels`, `jp_recommend`) [code]

Each hull is planned on the leg's own stages; its **cost** is `crew x days x JP_COST_CREW_DAY (1.4) + cargo t x km x
JP_COST_PER_TKM_RIVER (0.011)` day-wages. `jp_recommend` keeps the hulls whose days are within `RECOMMEND_MARGIN`
(0.10, `JP_STAGE_PICK_MARGIN`) of the fastest fitting hull, and takes the cheapest of those. The party's own wages are
not part of the hull's cost.

**So the Longship wins by construction.** Its 11 km/h is 2.2x the next river hull's 5; on any river the next hull's
days are far outside the 10 % margin, so the Longship is the only hull the cost comparison ever sees.

## 2. The measurement (`river_leg_current_census::measure_current_model_im6`, `HULL` lines)

Run on the IM-0 worlds with Ruling IM and Ruling IO on (the 4 m/s cap, the map's network), release, 2026-11-30: five
seeds at 384 x 246 (30 routes each) and seeds 483920 and 912345 at 2048 x 1311 (12 routes each), 800 km. Logs:
`cartalith-native/docs/evidence/river-leg-current-2026-11-30/io_384_800km.txt`, `io_2048_800km.txt`. [measured]

- **64 offers, Longship recommended on 64** (51 at 384, 13 at 2048). With the rebuilt network instead (the attribution
  run, `io_*_rebuilt_net.txt`): 47 offers, Longship 47.
- **By direction and discharge** (the largest discharge on the offered channel, m3/s by the IM-1 runoff):

  | | Q < 100 | Q 100-1 000 | Q >= 1 000 |
  |---|---|---|---|
  | Downstream | Longship 15 | Longship 32 | none offered |
  | Upstream | Longship 7 | Longship 10 | none offered |

  Offers sail orders 3-5 and discharges of 22-610 m3/s (median 132): mid-size rivers, 0.9-3.5 m deep by
  `river_class::depth_m` (22 m3/s: 0.93 m; 55: 1.34; 132: 1.90; 610: 3.51).
- **The other hulls' leg days over the Longship's** on the same offer (p10 / p50 / p90): Keelboat 1.53 / 1.78 / 3.51
  at 384 and 2.14 / 2.67 / 2.87 at 2048; River Galley 1.42 / 1.60 / 2.79 and 1.82 / 2.16 / 2.27; River Barge 1.77 /
  2.25 / 5.15 and 3.50 / 5.14 / 6.20. On **every** offer the Longship is the only hull within the 10 % margin.
- **The Keelboat is the cheapest hull on all 64 offers** (for example a 52 km downstream order-3 leg: Keelboat 0.58 d
  and 6.4 day-wages, Longship 0.35 d and 19.5; a 95 km upstream order-5 leg: Keelboat 5.33 d and 59.7, Longship 1.44 d
  and 80.8). The margin, not the cost, decides.
- **Refusals:** the River Barge cannot make 11 of the 51 offers at 384 (a current it cannot stem upstream), the River
  Galley 3 (rapids). No hull is ever refused for depth: no hull has a draft.
- Upstream offers on which a Keelboat is tracked from the bank: 8 at 384, 0 at 2048.

## 3. Historical figures

| Craft | Speed | Cargo | Crew | Draft | Upstream | Tag and source |
|---|---|---|---|---|---|---|
| Missouri keelboat (Lewis and Clark, 1804) | upstream about 15 mi (24 km) a day by sail, oar, pole and tow line; bad days 4-5 mi | about 12 t (12-15 t) | 22 oarsmen plus officers (an expedition crew; commercial keelboats far fewer) | about 3 ft (0.9 m); 2-5 ft loaded by source | yes, slowly | [cited] Wikipedia "Lewis and Clark's keelboat"; NPS "Boats on the Missouri"; Douglas County History Center; the daily figure is already `TRACKING_KMH`'s source |
| Ohio and Mississippi flatboat | downstream only, drifting: 40-52 mi (64-84 km) a day, 3-5 mph with the current | 30-50 t typical (record 180 t) | 4-5 | 2-3 ft (0.6-0.9 m) | **no** (broken up for lumber) | [cited] Encyclopedia.com "Flatboats and Keelboats"; Louisiana Maritime Museum blog; the cargo range [recalled] |
| Skuldelev 5, small longship (about 1030) | 6-7 kn average under sail (13-15 top); about 2.5-3 kn sustained under oars | small | about 30 | 0.6 m | rowed | [cited] Viking Ship Museum Roskilde, Skuldelev 5 page; oar speed from its Skuldelev 3 and Skjoldungen pages |
| Skuldelev 2, ocean longship | 6-8 kn average under sail | small | 65-70 | 1.0 m | rowed | [cited] Viking Ship Museum Roskilde; Wikipedia "Skuldelev ships" |
| Skuldelev 3, coastal trader | 4-5 kn average under sail, 2.5 kn under oars | about 4.5 t [recalled] | 5-8 | 0.75-0.9 m | rowed, slowly | [cited] Viking Ship Museum Roskilde, Skuldelev 3 |
| Horse-towed river barge (Rhine, Seine, canals) | about 3-4 km/h towed, 20-30 km a day | 20-100 t | 2-4 plus the team | 1-1.5 m | yes, towed, needs a towpath | [recalled] |
| Roman river barge (Zwammerdam type) | towed or poled | 20-50 t | small | under 1 m | towed | [recalled] |
| Log raft | the current only | a few t | 2-4 | 0.3 m | **no** | [recalled] |
| Dugout canoe | 4-6 km/h paddled | under 1 t | 2-4 | 0.3 m | paddled | [recalled]; the expedition's cottonwood dugouts are on lewis-clark.org, not opened |

What the figures say against the table:

1. **The Longship's 11 km/h is a sailing speed** (6 kn). On a winding river a longship was rowed, at about 2.5-3 kn
   (4.5-5.5 km/h): the table credits it with its open-water sail speed on every river.
2. **No hull has a draft**, though the figures span 0.3 m (raft, dugout) to 1-1.5 m (towed barges); the planner's own
   depth model puts the offered rivers at 0.9-3.5 m.
3. **Two historically central river craft are missing**: the downstream-only flatboat (and raft), and the small
   paddled boat. The one cited keelboat carried 12 t, not 8 t.

## 4. Proposed table

[judgement] for every figure not tagged otherwise; each to be re-checked against its source at the build.

| Hull | River speed, km/h | Cargo, kg | Crew | Draft, m | Upstream | Refused water | Basis |
|---|---|---|---|---|---|---|---|
| Longship | **5.5** on a river (11.0 kept at sea) | 5 000 | 40 | 0.8 | rowed | none | rowed 3 kn [cited]; draft between Skuldelev 5 and 2 |
| River Galley | 5.0 | 3 000 | 30 | 0.8 | rowed | Rapids | unchanged but draft |
| Keelboat | 4.0 | **12 000** | 8 | 0.9 | poled, rowed, tracked | none | Lewis and Clark's hold and draft [cited] |
| River Barge | **3.0** (towed) | 30 000 | 6 | 1.2 | **towed only, where a towpath exists** (Q4) | Rapids | horse towing [recalled] |
| **Flatboat** (new) | 1.0 steering, plus the current | 40 000 | 4 | 0.7 | **no** | Rapids | [cited] flatboat figures |
| **Raft** (new) | 0.5 steering, plus the current | 3 000 | 3 | 0.3 | **no** | Rapids | [recalled] |
| **Dugout** (new) | 5.0 paddled | 600 | 3 | 0.3 | paddled | none | [recalled] |

Rules that come with it:

- **Draft limit per river size.** A hull can work a channel stage only where `river_class::depth_m(Q) >= draft x
  DRAFT_MARGIN`, `DRAFT_MARGIN` 1.5 [judgement: the depth model is a mean-flow depth; low water and the keel's
  clearance need more]. At 1.5 a 0.3 m hull works 9 m3/s and up, 0.8 m 47 m3/s, 0.9 m 63 m3/s, 1.2 m 120 m3/s. Read
  at each offer's largest discharge (§2), it would refuse the 0.8 m hulls on 1 of the 64 offers, the Keelboat on 10
  and the River Barge on 28 [measured from the `HULL` lines]; the gate reads each stage's own discharge, so it refuses
  more than that (not measured). The refusal reads like the rapids one: "too shallow for the <hull> (about 1.1 m
  deep, it draws 0.9)".
- **Downstream-only hulls.** A flatboat or raft is offered only on a leg whose every stage runs downstream
  (`cos θ > 0`); on any upstream stage it is refused with its reason, never tracked.
- **The river speed of a sea-capable hull** is its rowed speed on a river stage and its table speed at sea: one new
  field, `river_speed_kmh`, absent for the river-only hulls (their one speed is a river speed).
- **The recommendation** (superseded by Ruling JQ item 2, 2026-12-08: under the hull table it is the fastest fitting hull,
  `RECOMMEND_MARGIN_SPEED_FIRST` = 0, cost only breaking a tie in days; the paragraph below is the rule as proposed)
  keeps `jp_recommend`'s rule (cheapest within 10 % of the fastest) but prices the party's time:
  a hull's cost adds the travelling party's own wages over its days (`JP_COST_WAGE_DAY` per person-day), so a slow hull
  pays for the days it adds. With the proposed speeds the Longship (5.5) and the River Galley (5.0) are within 10 % of
  each other on still water; on the measured currents the Galley is then the cheaper of the two (30 crew against 40),
  and where both are too deep the Keelboat or the Dugout. This is arithmetic on the proposed numbers, **not
  measured**; the bars below measure it.

## 5. Bars (to be met at the build, on the IM-0 worlds, both widths, with the census harness)

- **H1 no monopoly:** no hull recommended on more than 60 % of offers at either width.
- **H2 every river hull earns a place:** each of Keelboat, River Galley, Longship and at least one new hull is
  recommended on at least one offer at some width; a hull recommended nowhere is reported with why.
- **H3 draft:** no offer recommends a hull on a stage shallower than `draft x DRAFT_MARGIN`; every refusal names the
  depth and the draft.
- **H4 one way:** no flatboat or raft on any upstream stage; at least one downstream offer recommends one.
- **H5 history:** a downstream flatboat day on a 1 m/s river comes to 60-90 km (the cited 64-84); a keelboat's tracked
  upstream day stays 18 km (Ruling IM).
- **H6 nothing else moves:** with the switch off every journey plans bit for bit as today (the IM-0 harness diffed, as
  B8 is); JS goldens untouched; a saved journey keeps its own value.

## 6. Switch plan (§7p)

One hidden switch, `civ.jp_hull_table_io` [judgement on the name], copied into each new journey's plan as
`river_current_im` is, on in `params::defaults`, off in `WorldParams::defaults` and off when absent on load,
`NOT_OFFERED` and `EXCLUDED`. The reference's `JP_SHIPS` rows stay as they are behind the switch's off branch. The
new hulls exist only with it on, and a library override (`TRAVEL_LIBRARY_SPEC.md`) gains the draft and upstream fields
as optional, absent meaning "not modelled" (never 0).

## 7. Milestones

- **HT-0** (this document): measured, proposed.
- **HT-1:** the draft field and the depth gate (H3), on the existing four hulls.
- **HT-2:** river speed for sea-capable hulls (the Longship rowed), and the party's time in the hull cost.
- **HT-3:** Flatboat, Raft and Dugout, downstream-only rule (H4, H5).
- **HT-4:** the planner shows draft, depth and "downstream only" in the hull list and the trace; the vessel reference
  table gains the two columns; desktop, tablet and phone probe.
- **HT-5:** bars H1-H6 re-measured and reported.

## 8. Owner questions, with defaults

- **HQ1 — the Longship on a river.** Rowed, 5.5 km/h on river stages, 11 at sea? *Default: yes.*
- **HQ2 — draft.** A draft per hull and a depth gate at 1.5 x draft on the planner's depth model? *Default: yes, 1.5.*
- **HQ3 — new hulls.** Add Flatboat, Raft and Dugout? *Default: Flatboat and Dugout; Raft only if you want it.*
- **HQ4 — towing.** The River Barge moves upstream only by towing, and only where there is a towpath. There is no
  towpath model; until one exists, tow it everywhere at 3 km/h? *Default: yes, everywhere, said in the trace.*
- **HQ5 — the recommendation.** Price the party's own days in the hull cost (so a slow hull pays for its days), or
  keep pure hull cost with the 10 % margin? *Default: price the party's days.*
- **HQ6 — the Keelboat's hold.** 12 t (the cited expedition boat) instead of 8? *Default: 12 t.*
- **HQ7 — sea hulls on rivers.** Should the Cog or Dhow be allowed up a deep lower river (draft permitting)?
  *Default: no, not in this scope.*

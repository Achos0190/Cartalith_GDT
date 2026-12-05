# Cultural landmarks: a design for Temple, Pilgrimage site, Tomb and Monument

**A design for the owner's approval, drafted 2026-12-05 from Ruling IU item 10** (*"Claude drafts a short design per
kind (temple, pilgrimage site, tomb, monument) from the civ data, with defaults, for the owner's approval"*). It
builds nothing. It answers, for each of the four kinds that `landmark.rs::kinds()` still ships `buildable: false`,
the questions `LANDMARK_GENERATION_SCOPE.md` M8 left open (*"who raises a temple away from a town, how one kind is
chosen from another's placements, where a named figure comes from, how a victory is recorded"*), each with a causal
rule that names the symbol supplying every input. Where the engine lacks an input the row says **needs new data**
and names the smallest addition. Owner questions with defaults are at the end (section 8).

> **This document defines a design; it does not track it.** Whether any of it is built is `cartalith-native/docs/STATUS.md`'s
> answer. The four kinds stay `buildable: false` until the owner approves (section 8, Q1).

The binding rules are carried over unchanged. `LANDMARK_GENERATION_SCOPE.md` section 2's **Category A/B/C rule**: every
weight below is Category C (an engineering weighting, not a formula), a named constant with a comment, and each term
says which of its inputs is Category A or B. Research section 26: *a physical feature is separated from its cultural
reading* and *cultural meaning is never hardcoded into geography*, which is why none of these four has a terrain
detector of its own. And `MISTAKES.md`'s *never encode no value as a plausible value*: where an input is absent a kind
reports `NoTerrain` with the reason; it never guesses.

Evidence tags: **[read]** = opened at the symbol on 2026-12-05; **[judgement]** = a labelled engineering choice;
**[recalled]** = from memory of the literature, to be confirmed before any constant is defended by it.

## 1. What the engine already holds, and what it does not

Opened on 2026-12-05. Prefer the symbol to a line number.

| Input | Where | Read as |
|---|---|---|
| Settlements: cell, population | `LandmarkInputs::settlements` (`LandmarkSite { x, y, population }`) | [read] only these three numbers reach the pass today |
| Settlement tier, faction, name, stable id | `NamedSettlement { tid, placement: SettlementPlacement { faction, capital, kind: SettlementKind, coastal }, name, pop }`; `civ_base_pop_for_kind` (Metropolis 45 000, Capital 15 000, City 6 000, Town 1 500) | [read] in the civ layer; **not passed to the landmark pass** |
| Founding year | `PlaceExtras::founded: Option<i64>` (Ruling FO item 1; on in `params::defaults`, `civ.founding_year`; year 0 is the generated world, so -1000..-60; `None` = unknown) | [read] in the bridge only |
| Who owns the ground | `LandmarkInputs::territory` (`assign_territory`: faction id per cell, `0` unowned) | [read] already used by `cultural_kinds::pool_interpreted` |
| Each faction's faith | `LandmarkInputs::faiths: &[FactionFaith { faction_name, religion (engine key, a custom religion resolved to its base), religion_label }]`, index = faction id | [read] |
| A faith's structure | `religion_profile(key)`: object, exclusivity, membership, locus, institution, type; `religion_rite(key)` (Ruling CY: `temple` for `sun_cult`/`sky_pantheon`/`god_king`, `shrine` for `earth_mother`/`sea_lords`/`old_gods`, `mosque` for `revealed_law`, `church` for `one_god`); `belief::religion_domain` | [read] owner-approved tables (Rulings CJ, CY) |
| A custom religion's overrides | `AxisOverrides { object, exclusivity, membership, locus, institution }` on the library; `effective_axes` reads only exclusivity and membership; **`object`, `locus` and `institution` are recorded and read by nothing** (`religion_profile` module doc) | [read] |
| Roads | `LandmarkInputs::ways` (`Way`: class, `hidden`, polyline in whole-grid cells); `Ctx::ways` (`ways_here` per cell, `rank`) | [read] |
| Drawn conflicts | `LandmarkInputs::battles: &[BattleMark { x, y, name, start_year, end_year }]` from `Conflict`; `Conflict::sides: Vec<i32>` (faction ids), `Conflict::outcome` **free text by decision** (SP-4 section 5, Ruling AO addendum: *"a closed vocabulary of outcomes is the start of a resolution model"*) | [read] `BattleMark` drops `sides` |
| Who held ground in a year | `timeline::civ_territory_at`; `campaign::year_in_force`; `campaign::SiegeRing::defender` (the owner of the cell under a point in the territory in force, when that owner is one of the conflict's sides) | [read] a precedent for exactly this reading |
| Present year, former places | `LandmarkInputs::history` (`LandmarkHistory { now_year, settlements, ways, ruins }`); `temporal_kinds::era_of` (a battle that ended before `now_year` is `Past`) | [read] |
| Terrain | `Derived` (`tpi_fine`, `tpi_broad`, `tpi_hi`, `slope`, `vis`), `channel`/`flow`, `water`, `biome`, `Ctx::influence` (section 13's gravity, `GRAVITY_BETA` 1.5), `Ctx::nearest_settlement_km` | [read] |
| Names | `name_style::NameStyle::{stem_bounded, decorate, feature_name}`, one section per feature family; `section_for_kind` already routes `temple`, `shrine`, `sacred_grove`, `ceremonial_site`, `pilgrimage_site` to `Holy sites`, `tomb` and `ruin` to `Ruins`, `monument` and `rock_formation` to `Monuments`; `civ_faction_culture` over the roster's culture column | [read] |
| Landmark names | `place_name::landmark_names` (Ruling EI: type label + nearest named place; user names win) | [read] |
| People | **No person, ruler, founder or dynasty record exists anywhere** (grep over the workspace: no `ruler`, `founder`, `dynasty` field outside prose and the religion tables' `RulerCult`). The vault's `EntityKind` has no person variant | [read] |
| Pin icons | `icons/pins/glyph` and `icons/pins/painted` both hold `temple.png`, `tomb.png` and `monument.png`; **neither holds `pilgrimage_site.png`**. `PinMarker.KIND_ICON` has no row for it and the owner ruled *no row stretches to a near miss* | [read] files tracked in git |

**One correction found on the way.** `OUTSTANDING_WORK.md`'s "Town pins" row said *the painted icon set has no `temple`*.
`painted/temple.png` exists (`830bd2e3`, re-seated in `3209bc13`). The row is trimmed in the commit that adds this document.

### The five small additions the whole design needs

Everything else is composition of the table above. These are the only new inputs, each a field on an existing
pass-side record, none a new subsystem, none stored in a save (they are read from state the world already saves):

| # | Addition | Needed by | Filled from |
|---|---|---|---|
| **N1** | `LandmarkSite` gains `faction: i32`, `kind: SettlementKind`, `tid: u64`, `name: String`, `founded: Option<i64>` (`None` stays `None`) | Temple (patron tier, faction), Tomb (founder city), Pilgrimage (adherent towns) | `landmark_bridge::settlement_to_site` from `NamedSettlement` and `civ.place_extras` |
| **N2** | `FactionFaith` gains `culture: String` (the roster's culture key, which may be a `style:` key) and `axes: AxisOverrides` | Tomb and Temple names (culture); Temple's institution reading for custom religions | `civ.faction_roster` and `civ.religions` in the `faiths` block of `landmark_run_inner` |
| **N3** | `BattleMark` gains `sides: Vec<i32>` and `held_by: Option<i32>` (the side holding the field in the territory in force at `end_year`, computed by the bridge as `SiegeRing::defender` is) | Monument | the bridge, which already resolves anchors and holds the timeline |
| **N4** | `detect` is handed the placements made so far (`&[Landmark]`), read-only, and `pilgrimage_site` is declared after `ceremonial_site` in `kinds()` so every sacred kind is already placed when it runs | Pilgrimage site | `generate` (`out`) |
| **N5** | One pin icon, `pilgrimage_site`, in both sets; optionally one `Tombs` name-style section (section 8, Q8) | Pilgrimage site, Tomb | owner-approved art; one `SECTIONS` row |

N1 to N3 change the *inputs* of the pass, not what any existing kind reads; an existing kind's placements must stay
bit-identical (CL-0's bar, section 7).

## 2. Common rules for all four

- **Class and spacing.** All four are class `Cultural` (6 km shared ring, `DEFAULT_CLASS_RADIUS_KM`), default armed when
  buildable, default caps unchanged from `kinds()` (Temple 16, Pilgrimage 8, Tomb 12, Monument 12). The caps are global,
  as every other kind's are; per-faction fairness is Q10.
- **Order.** The pass runs classes Continental, Regional, Local, Cultural and, inside a class, in table order
  (`generate`). The four sit last in their class, so on a re-run **no existing kind's placement can move**, except that
  Temple and Tomb, which are not overlays, add themselves to the shared field and so can crowd out a *later* non-overlay
  Cultural-class kind. By table position none exists after them (the Historical Cultural-class row,
  `battlefield_historic`, is `authored`, so exempt). That claim is a bar (section 7), not an assumption.
- **No new generated output outside the landmark pass.** The pass has no parity contract (Ruling 12, confirmed by Ruling AP)
  and draws no random number; a saved world keeps its stored results and stored `armed` rows until its user re-runs, so
  no section 7p switch is needed. A world re-run after this lands shows the new kinds only where their `armed` row says.
- **Honest degradation.** Each kind reports `NoTerrain` (funnel row, reason in words) when its inputs are absent: no
  `territory`, no `faiths`, no settlements, no recorded battle. None falls back to a plausible placement.
- **Causal chain first.** Each candidate's chain starts with the cause (the faith, the founder, the battle), then the
  measured fact (the distance, the road), then the label, as `pool_interpreted` already does.
- **Annotation (Ruling BK).** Every constant below is a named `const` with its source stated; every test says what it
  protects; every `not_built` string is rewritten or removed in the commit that builds the kind.

## 3. Temple

### Who raises it, and why there

The temple the City Viewer draws inside a town is already the faith's building (`religion_rite`, Ruling CY item 1), and
`kinds()`' own reason for refusing Temple is that a landmark *at* a town records it twice. So the landmark is the
**extra-urban sanctuary of a faith that builds monumentally**: a hill sanctuary, an abbey, a monastery, raised by a
faction for a patron city, **away from every settlement**. The real pattern: Greek extra-urban sanctuaries stood at the
margin and high ground of a polis's territory and bound it together (de Polignac, *Cults, Territory and the Origins of
the Greek City-State*, 1984) [recalled]; Cistercian houses were sited in watered valleys apart from towns [recalled]; Buddhist
monasteries clustered along trade routes that patronised them (Liu, *Ancient India and Ancient China*, 1988) [recalled].

**Who:** a faction whose faith (resolved through `FactionFaith::religion`) passes the gate below. **Why there:** it is raised
for a **patron**, a settlement of that faction at rank City or above, within a day's walk of it.

| Faith gate (all from approved tables) | Reads | Faiths |
|---|---|---|
| `religion_rite` is `temple` or `church` | Ruling CY's table | `sun_cult`, `sky_pantheon`, `god_king`, `one_god` |
| or the profile's `institution` is `TemplePriesthood`, `HierarchicalClergy` or `Monastic` | Ruling CJ's table | adds `the_path` (and `god_king`, `one_god` again) |
| a custom religion: the same two tests on its **effective** rite (its base's) and effective institution (its own override, if set) | needs **N2** | custom religions; **this makes Temple the first reader of the `institution` axis**, which is recorded and read by nothing today |

Not raisers, and silent rather than defaulted: `earth_mother`, `sea_lords`, `old_gods` (folk, place-bound: Ruling CY's own
table calls theirs *small shrines, not a monumental temple*, and Shrine already reads them); `spirit_ways` (*no temples*);
`ancestor_rites`, `covenant_folk`, `mysteries`, `flame_creed` (no building form of their own until `FH_R2_PLAN.md` S4);
`revealed_law` (rite `mosque`, institution congregational: a town building, not an extra-urban one; Q6); `none`.

### Where, and how many

- **Domain.** Land cells inside the raising faction's own territory (`territory[i] == F`), at least `TEMPLE_CLEAR_KM` = 5 km from
  **any** settlement of any faction (the same clear ring `ABANDONED_CLEAR_KM` uses, so the in-town building is never doubled)
  [judgement], and at most `TEMPLE_PATRON_KM` = 30 km from a patron city of F, one day's walk [judgement, 25-30 km/day
  recalled for medieval foot travel].
- **One per patron.** Each candidate belongs to its nearest patron city; **a patron raises at most one**. This is the
  count rule: *one extra-urban temple per city of rank City or above in a temple-raising faction*, ranked by score, bounded
  by the cap of 16. It answers "how many per culture" causally: a faction with five cities has at most five.
- **Siting mode** by the faith's structure, which picks one weight set (Category C, named constants):

| Mode | Faiths | Terms (weight) |
|---|---|---|
| **Precinct** (a hill sanctuary) | rite `temple` | stands above surroundings `tpi_broad` (0.30), seen from the patron and its roads `vis` (0.25), patron demand `Ctx::influence` (0.20), a way within 3 km (0.15), water within 2 km (0.10) |
| **Abbey** (a watered valley) | rite `church`, `HierarchicalClergy` | water within 2 km (`channel`/`flow`) (0.30), sheltered low ground, negative `tpi_fine` (0.25), patron demand (0.20), a way within 3 km (0.15), slope under the farmland limit (0.10) |
| **Monastery** (remote, on a route) | `Monastic` | clear of towns beyond 8 km (0.30), water (0.20), a way within 6 km but not on it (0.20), `tpi_hi` shoulder or slope (0.15), patron demand (0.15) |

  A term whose input is absent is dropped and the sum renormalises (`weighted_sum`), as everywhere else.
- **Spacing.** Not an overlay: Temple enters the shared field and keeps the 6 km Cultural ring from every placed kind. It
  **may** share a cell with a Sacred mountain (which is an overlay and blocks nothing): a temple on its sacred peak is the
  design, and the chain says so.

### Told apart from the others

Shrine is a *spring* read by a folk faith (overlay, Local); Sacred mountain/grove and Ceremonial site are *overlays* on a
physical landmark; Temple is the only one of the five that **chooses its own cell** and does so for a *patron*. It is also
the only one gated on `religion_rite`/`institution` rather than on `religion_domain` or `locus`. Its chain begins
*"raised by {faction} ({faith}) for {patron}, {n} km away"*.

### Name, record, icon

- **Name:** Ruling EI's generated link name (*Temple near {nearest place}*); the pin's name style routes to `Holy sites`
  (`{name} Temple`, `The Shrine of {name}`, `{name} Sanctuary`, `The {name} Grove`) with the stem drawn from the *patron's*
  culture, so the name is in the raising faction's own tongue. The siting mode appears in the chain (*precinct*, *abbey*,
  *monastery*), not as a separate label (Q11).
- **Records:** the faction, the faith and its label, the patron's name and rank, the distance to it, the mode, the nearest
  way. It records no founding year (a building has none in the data).
- **Icon:** `temple` exists in both sets. **Needs no art.**
- **Viewshed flag:** Precinct reads `vis`, so `needs_viewshed` becomes true for `temple`; `Needs::of` and its pinning test
  move together (the shell draws its viewshed tag from the flag).
- **Needs new data:** N1 (patron tier and faction), N2 (institution override and culture).

## 4. Tomb

### Where the figure comes from

The world holds no persons (section 1). The smallest honest source is the one fact every settlement already has: **it was
founded**. The Tomb is the burial of **the founder of a city**, named from the culture of the faction that holds the city.
The name is **generated, and the chain says so**: *"founder of {city} (a name drawn from {culture}'s names; the world
records no persons)"*. The name is a pure function of the founded city's stable `tid` (not of the tomb's cell), so it
survives a regenerate for any kept settlement, and a user's typed name wins as it does for every landmark (Ruling EI).
**Needs new data:** N1 (`tid`, `name`, `faction`, `founded`) and N2 (`culture`).

The year is **the founding year if the world records it** (`PlaceExtras::founded`), and is **omitted, not defaulted**, when
`None` (an old save, or `civ.founding_year` off): the chain then says *founding year not recorded*. No death year is
invented.

### Who raises it, and why there

The founder's own city, or its heirs, which is the faction holding it now. Real siting: Roman law kept burial outside
the city (the Twelve Tables, *hominem mortuum in urbe ne sepelito*, Cicero *De Legibus* II.58) and tombs lined the roads
leaving it (the Appian Way) [recalled]; tumuli and mausolea stood where they could be seen from the road or the city
[recalled]. So: **extramural, beside a way that leaves the city, on a rise.**

- **Domain.** Land cells in the city's own territory, between `TOMB_NEAR_KM` = 2 and `TOMB_FAR_KM` = 8 from the city
  [judgement: beyond the town box, within sight of its road], with a way within `TOMB_ROAD_KM` = 1 [judgement].
- **Terms (Category C):** a way within 1 km (0.30, `ways_here`), stands above its surroundings (0.25, `tpi_fine`),
  seen from the city and its roads (0.25, `vis`), clear of a floodable channel margin (0.10, `channel`/`slope`), the
  faith's regard for the dead (0.10: `WorshipObject::AncestorVeneration` or `RulerCult`, i.e. `ancestor_rites` and `god_king`,
  through the profile; custom overrides need N2).
- **Which cities.** One tomb per city of rank Metropolis, Capital or City, ranked by population then score, bounded by
  the cap of 12. **A faith that holds its dead sacred (`ancestor_rites`, `god_king`) extends the set to Towns.** So the
  count is causal (*one per large city*) and the culture varies it.
- **Spacing.** Not an overlay; the 6 km Cultural ring applies.

### Told apart, name, record, icon

- **Told apart:** the only kind placed by a **person-shaped cause** (a founder), and the only one a *road leaving a named
  city* explains. A Ruin is a place that fell (`LandmarkHistory::ruins`); a Tomb is a place that was **made** for a
  burial. Their candidate cells need not coincide and the spacing ring keeps them apart if they do.
- **Name:** *Tomb of {figure}* with the figure's stem from `NameStyle::stem_bounded(rng, "Settlements", seen)` in the
  faction's culture, the RNG seeded from the city's `tid` and `GENERATOR_VERSION`. The pin's name style currently routes
  `tomb` to `Ruins`, whose templates are `The Ruins of {name}`, `{name} Barrow`, `Old {name}`; only the middle one reads
  as a person, so the design proposes one new `SECTIONS` row, `Tombs` (`Tomb of {name}` 50, `{name} Barrow` 30, `The {name}
  Mound` 20 [judgement]), re-routed in `section_for_kind` (Q8).
- **Records:** the city, its faction and culture, the founding year (or its absence), the road, the distance, the
  generated founder's name with the flag that it is generated.
- **Icon:** `tomb` exists in both sets. **Needs no art.**
- **Viewshed flag:** reads `vis`, so `needs_viewshed` becomes true for `tomb`.
- **Limit, stated:** a founder city that has since fallen (a Ruin or an Abandoned settlement) does not get a tomb in this
  design, because `FormerSettlement` and `RuinedSite` carry no faction or culture. Adding them is a larger change; the
  design does not need it.

## 5. Monument

### Who raises it, and how a victory is recorded

A monument commemorates a **victory, a founding or a death**. Founding and death are the Tomb's and the city's own record;
the Monument is the **victory** kind, because the engine records exactly one thing that can be commemorated: a **drawn
battle** (`ConflictKind::Battle`, SP-4).

**How the victory is recorded without a resolution model.** `Conflict::outcome` is free text by the owner's decision and
the engine decides no winner (SP-4 section 5; Ruling AO addendum). So the design records **who held the field**, never who
"won": the faction, among the battle's `sides`, that owns the cell of the battle in the territory recorded in force at the
battle's `end_year` (`civ_territory_at`, `year_in_force`; the same reading `SiegeRing::defender` already makes for a
siege). It is a derived reading from **recorded territory**, computed by the bridge, never stored, and the chain says
*"raised by {faction}, which held the field in year {y}"*, not *"victory"*. If no territory was recorded that early, or
the owner of the cell is not one of the sides, there is no holder and **no monument**, with the funnel saying why.
**Needs new data:** N3 (`sides`, `held_by` on `BattleMark`).

An **authored** winner (a `winner: Option<i32>` on `Conflict`) would be a simpler and stronger source, but it is a field
the owner ruled against once as an enum and must be asked about, not assumed (Q4, default no).

### Where, how many, and told apart

- **Domain.** A drawn battle that **ended before the present year** (`temporal_kinds::era_of == Past`, the Historic
  battlefield's era), whose cell is land, with a known holder. A battle still being fought commemorates nothing yet.
- **Placement.** On the battle's own cell, as an **overlay** (research section 26: one place carries two records) and
  **authored** (a drawn battle is exempt from spacing, Ruling CF item 7, as `pool_battle` already treats it). The battle
  field and the monument share a cell; the shrine-over-spring and temple-over-peak overlays are the precedent. Offsetting
  the monument to commanding ground within 3 km is Q5.
- **How many.** **At most one per battle**, so the count is the number of past drawn battles with a holder, bounded by
  the cap of 12. If the cap binds, rank by Battlefield's own term (settled weight near enough to remember it,
  `BATTLEFIELD_TERMS`, here the *holder's* settlements only).
- **Told apart:** Battlefield and Historic battlefield are **the field**, placed for every drawn battle; Monument is the
  **holder's memorial**, placed only for a past battle that a faction demonstrably held. A battle with no recorded
  territory has a Historic battlefield and no Monument.
- **Name:** *{battle name} Monument*; the pin's section is `Monuments` (`The {name} Stone`, `{name} Monument`, `The {name}
  Spire`), stem from the holder's culture; an unnamed battle is `Monument near {nearest place}` (Ruling EI fallback).
- **Records:** the battle's name and years, the holder, the other sides, the year the territory was read at, the
  nearest settlement. The battle's free-text `outcome` is **never read**.
- **Icon:** `monument` exists in both sets. **Needs no art.**

## 6. Pilgrimage site

### How one kind is chosen from another's placements

The research chain is *culturally significant site, then shrine, then pilgrimage route, then settlement* (research
section 1). A pilgrimage site is therefore **not a new place; it is a role a sacred place takes on.** Of the sacred
landmarks the pass has just placed (**Shrine, Sacred mountain, Sacred grove, Ceremonial site and, new, Temple**), the
generator **promotes the one each faith draws pilgrims to**, as an **overlay** on that cell (the same mechanism
`cultural_kinds` uses, `Pool::overlay`), so the two keys (`shrine@x,y` and `pilgrimage_site@x,y`) are distinct records of
one place. **Needs new data:** N4 (`detect` reads `out`, and `pilgrimage_site` is declared after `ceremonial_site` so every
base kind is already placed). N1 is needed for the faith of each town.

### Who it is for, and the rule

A town is **an adherent town of faith R** if its faction's faith has label R (`FactionFaith::religion_label`; a custom
religion is its own faith, which the library keeps unique by name). Static, from `territory` and `faiths`; the belief
simulation's per-settlement shares (`SettlementReligionState`, saved since Ruling EA item 1) are the better source and a
later upgrade (Q7).

A sacred landmark S in the land of faction F (faith R) is **eligible** when:

1. R has at least `PILGRIM_MIN_TOWNS` = 3 adherent towns of rank Town or above within `PILGRIM_REACH_KM` = 250 km of S, and **at
   least one is farther than `PILGRIM_JOURNEY_KM` = 25 km** (a journey, not an errand) [judgement; a pilgrim's day is
   20-30 km, the Camino de Santiago's stages, [recalled]; ten days is the reach].
2. A way passes within `PILGRIM_ROAD_KM` = 5 km of S (pilgrims need a road; `ways_here`).

The **choice** is by pilgrim gravity: `Sum over adherent towns of P_i / d_i^1.5` (research section 13's form and
`GRAVITY_BETA`, Category B), restricted to R's towns. **One site per faith** (default), the highest; so the count is
*one per faith with a sacred place that draws*, bounded by the cap of 8. A faith with no sacred placement (every faith that
Temple's gate (section 3) and the readings of `cultural_kinds` leave silent) has no pilgrimage, which is honest: the engine
holds no sacred site for it.

### Told apart, name, record, icon

- **Told apart:** it **always shares the cell of exactly one base kind** and its chain begins *"the place {n} towns of {faith}
  travel to"*, then names the base kind. It never chooses its own cell, so it cannot be mistaken for a second shrine.
- **Name:** Ruling EI's *Pilgrimage site near {place}*; the pin's section is `Holy sites` (already routed). The faith's name is in the chain.
- **Records:** the faith, the base landmark's key, the number of adherent towns in reach, the farthest one, the way and
  its class, the gravity score. **No route is drawn and none stored**; a pilgrim route (`civ_dijkstra_path` from each
  adherent town) is a later layer, not this kind.
- **Icon: needs new art.** Neither set holds `pilgrimage_site.png`, and the owner ruled that no row stretches to a near
  miss, so until the art exists it draws the drawn pin (`PinMarker.icon_name_for` returns `""`). Proposal: a pilgrim's
  staff and a scallop or gourd over a path rising to a gate, cut as options in the glyph and painted looks, the owner choosing
  one as for the temple (*"Do A"*, `icons/pins/README.md`). Q9.

## 7. Build order and bars (a plan, not a status)

Milestones **CL-0 to CL-5**, each one commit, each with its bars. None starts before Q1 is answered.

| | Does | Bar |
|---|---|---|
| **CL-0** | N1 to N3 (inputs) with the bridge filling them; `generate` unchanged | every existing kind's placements **bit-identical** on `real_world(256, 192, 24601)`, 483920 and 71077345 (the set `LANDMARK_GENERATION_SCOPE.md` M8 used), with empty and full new inputs |
| **CL-1** | Temple (N2 culture and axes) | a fixture per mode places beside a patron and nowhere with the cause removed; a faction with no raiser faith places nothing; one per patron; a custom religion with an overridden institution places where its base would not; each constant has a named mutant that turns a test red |
| **CL-2** | Tomb | a founder city with a road places a tomb 2-8 km out; a founderless world (no `founded`) names no year; the same `tid` names the same figure after the cell moves; a Town gets one only under `ancestor_rites` or `god_king` |
| **CL-3** | Monument (N3) | a past battle with a recorded holder places on its cell; the same battle with no recorded territory places none and the funnel says why; two sides, holder not a side, still battle: none; the `outcome` text, set to anything, never changes a placement |
| **CL-4** | Pilgrimage (N4) | on a fixture with three adherent towns and a road, exactly one promotion on the strongest base; every promotion's cell equals a placed base's; a second faith gets its own; the base kinds' placements unchanged by arming it |
| **CL-5** | N5 and the strings: the pilgrimage icon, the four `not_built` reasons deleted, `needs_viewshed` flags for Temple and Tomb with `Needs::of` and its pin test, the dock rows, `STATUS.md` | a windowed probe lists the four kinds on desktop, tablet and phone with chains; frames opened; edge worlds (all-ocean, one-cell landmass, no civ layer, no territory) place nothing and say why; the whole workspace `cargo test` green |

All four together must also pass: determinism (two runs identical), no panic across the gdext boundary on any
degenerate input, and `landmark_names` unchanged for every existing kind.

**Risks.** (1) At coarse grids (a 40 075 km world is about 20 km a cell) the km bands above collapse to one cell
(`Ctx::cells` floors at 1), so the "away from towns" rule reads as "not on a settlement's cell"; the harness must run at
x1 and at a regional scale, and say which it measured (`MISTAKES.md`, *time the worst case at 40 075 km*). (2) A generated
founder name can collide with a real settlement's; `seen` per run keeps them distinct from each other, not from every
place name. (3) Holder-of-the-field is an inference, and the chain must keep saying *held the field*, never *won*.
(4) Static faith by territory ignores a settlement that converted; Q7's upgrade fixes it.

## 8. Owner questions, with defaults

| # | Question | Default |
|---|---|---|
| **Q1** | Approve the four designs as drafted, to be built as CL-0 to CL-5? | Yes |
| **Q2** | The Tomb's figure: a **generated founder** named from the faction's culture (flagged as generated in the chain), or only an **unnamed barrow**, or a name the user types? | Generated founder, flagged; a typed name always wins |
| **Q3** | Tombs for Metropolis, Capital and City only, with Towns added under faiths that hold the dead sacred? | Yes |
| **Q4** | Monument: read **who held the field** from recorded territory (default), or add an optional authored `winner` to `Conflict`, which reopens the Ruling AO decision against an outcome enum? | Derive the holder; add nothing to `Conflict` |
| **Q5** | Monument on the battle's own cell (overlay), or offset to commanding ground within 3 km? | On the cell |
| **Q6** | Temple excludes `revealed_law` (mosque, congregational) and `flame_creed` until `FH_R2_PLAN.md` S4 gives them a building, and reads a custom religion's **institution override** (the first reader of that axis)? | Yes, both |
| **Q7** | Pilgrimage: one per faith, 250 km reach, adherent towns by **territory** now and by the saved **belief shares** later? | Yes, yes, later |
| **Q8** | Add one `Tombs` name-style section (`Tomb of {name}`, `{name} Barrow`, `The {name} Mound`) and re-route `tomb` from `Ruins`? | Yes |
| **Q9** | Draw the `pilgrimage_site` icon in code as options for the owner to choose, in both sets; the drawn pin until then? | Yes; options first |
| **Q10** | Per-faction budgets so one large faction cannot take every slot of a cap? | No; global caps like every other kind |
| **Q11** | One label *Temple* for all three siting modes, with the mode in the chain, or separate labels (Abbey, Monastery)? | One label, mode in the chain |

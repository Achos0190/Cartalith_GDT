# Journey planner — implementation spec

> **Port note — not part of the vendored spec.** This file is the owner's
> layout spec for the rebuilt planner, imported verbatim on 2026-08-19
> (`c634110`) with `design/Journey Planner DCC.dc.html`, and its text is not
> edited. The marked port notes record where a later owner ruling or a newer
> design canvas supersedes it, or where the build departs from it; where two
> canvases disagree, the newer wins (`CLAUDE.md`). It is not status — that is
> `cartalith-native/docs/STATUS.md`'s — and it is not the engine: the `jp*` port,
> its boundary and its request keys are `archive/JOURNEY_PLANNER_SCOPE.md`.

Rebuild of the Cartalith Gen1 v2.10 journey planner on the DCC shell. **Every field and
every computation of the v2.10 planner is kept**; only the layout and visual system change.
The planner itself is part of the shell (INFRA workspace); the Travel library that feeds it
is an addition, specified separately in `TRAVEL_LIBRARY_SPEC.md`.

Mockups: `Journey Planner DCC.dc.html` — `1a` distance spine (the chosen and only
maintained direction), `2a`–`2b` Travel library. The alternative "parameter bench"
direction and the table form of the library were reviewed and deleted.

## 1 · What was wrong with v2.10

The v2.10 planner (`#civPlannerSec`, `_jpRenderPartyForm`, `_jpRenderResults`) was a
full-screen modal over the map with a ~900 px scrolling wall of party controls, a second
scrolling wall of accordion stage cards (15 override fields × N stages), and a results
column below the fold. Three consequences, all layout:

1. The number you were tuning for (calendar days) was rarely on screen with the control
   you were tuning.
2. Per-stage overrides were invisible in aggregate — you could not see which stages had
   been touched without opening each accordion.
3. Blocked stages sorted in route order, so the one thing that made the journey
   impossible could sit at the bottom of the list.

Nothing about the model was wrong, so nothing about the model changed.

## 2 · Placement in the shell

- Domain rail: **INFRA**; tool label **JOURNEY** at the foot of the rail.
- Menu bar unchanged (File · Edit · Assets · Data · Preferences · Window · Help), and
  `Data ▸ Journey planner… ⇧J` opens it, matching `DCC_SHELL_SPEC.md` §2.4.
- Shell geometry is obeyed exactly: 34 px menu bar, 34 px tool options bar, 1 px
  hairlines at `rgba(255,255,255,.10)`, radius 0, accent `#e0a34a`, warn `#e0a840`,
  block `#b55950`, water `#7d9dae`, mono `IBM Plex Mono` for all labels and numerals.
- Tool options bar carries the journey-level controls: route picker, party preset,
  carriage auto/manual, "re-route for <mode>…", save journey, export table.
- Timeline bar carries the journey calendar: one band per day, coloured travel /
  water / weather hold / rest-layover.

> **Port note — placement superseded.** Owner ruling, 2026-09-05
> (`LARGE_ITEM_RULINGS.md`, item 4): *"Journey planner becomes a CIVIL rail node
> (v3/RP) rather than a Data menu row."* The newer DCC environment canvas
> (2026-08-31) draws it that way — CIVIL node `planner`
> (`design/dcc-environment-2026-08-31/spec/02-rail-and-domains.md`), its left
> dock in `04-left-dock.md` §6d, its results context and tool-options line in
> `05-right-dock-and-bars.md` §1.13 and §2.2.14. So there is no INFRA rail
> (INFRA merged into CIVIL on 2026-08-20) and no `Data ▸ Journey planner…` row;
> ⇧J survives as a global accelerator (`app.gd::_unhandled_key_input`), and
> every entry point calls `app.gd::open_journey_planner()`, which lights the
> rail node and arms the `journey` takeover. The timeline band this section
> describes borrows the shell's `timeline_row` while the planner is up.

## 3 · Direction 1a — distance spine

Route map (236 px) and terrain profile (150 px) share one horizontal distance axis, so
elevation, stage boundaries, settlements and water legs line up vertically. **The profile
is the stage selector** — click a band to inspect it; ⌥ click isolates; ⇧ drag trims.

| region | contents |
| --- | --- |
| left dock, 340 px | journeys list, then the whole party form (§5) |
| centre top | route map + route totals panel |
| centre spine | terrain profile with stage bands, km/day track, distance/day axis |
| centre strip, 32 px | stops · layover days, laid out along the distance axis |
| centre lower left | stage inspector — all 15 override fields for the selected stage (§6) |
| centre lower right, 642 px | stage matrix (§7) |
| right dock, 312 px | results — verdict card then collapsible groups (§8) |

## 4 · Rejected alternative

A "parameter bench" direction was built and rejected: results as a persistent KPI band
under the tool options bar, the party form opened out into a three-column bench, the matrix
full width, and reference panels in a bottom strip. It read as a spreadsheet rather than a
map tool and lost the spine's spatial anchor. Kept here only so the decision is on record.

## 5 · Party form — fields (all 26, unchanged from v2.10)

**Traveler** — group size (people) · pace (Easy / Steady / Forced) · hours per day (land)
· trade cargo (kg) · supplies carried (days) · carry food (on = carried, off = live off
the land) · grazing · foraging.

**Season & weather** — season · weather (auto = weighted by the season's own odds for the
biome, or a forced condition) · season drift during the journey · rest days (auto · 1 in N).

**Carriage** — auto / manual · transport mode · mount · vessel · donkeys · mules · camels
· horses · carts · wagons · travois · sleds · auto-promote Walking → Baggage Train when
overloaded. In auto, counts are computed (terrain × biome, km-weighted) and read-only.

**Route conditions** — road quality · infrastructure · desert water · respect seasonal
closures.

**Stops** — layover days per settlement the route threads.

Auto-valued fields show `auto · <resolved value>` so the resolved value is never hidden.
The fodder-ceiling advisory ("a mule carries at most ~N days of its own fodder at this
grazing setting") stays attached to the supplies field, where it is caused.

> **Port note — the count.** The engine's plan carries **28** fields, not 26
> (`journey_bridge::plan_to_pairs`, which `jp_default_plan()` returns). Carriage
> *auto / manual* is not a plan field but a request flag (`jp_compute`'s
> `auto_carriage`), and layovers are a separate map keyed by stop (`layovers`).
> The newer canvas (`04-left-dock.md` §6d) draws these fields as five groups:
> Traveler, Season, Carriage, Route, and Stops · Layovers.

## 6 · Stage inspector — the 15 override fields

Travel mode · group size · cargo kg · pace · hours/day · weather · carry food · supplies
days · grazing · foraging · road quality · infrastructure · mount · desert water · vessel.

Rules: a blank field inherits the party form and reads `Inherit (value)`; an auto field
reads `Auto (resolved)`; a field that cannot apply to the stage (vessel on a land stage,
mount on a train) is disabled with `—` and the reason. Overridden fields carry the accent
border. Header shows terrain, distance, ascent, biome and the override count; footer shows
this stage's days, km/day, load, ascent and arrival day. Actions: clear overrides · copy to
all land stages · isolate stage. Faster-mode advisories appear here with a **use here**
action.

## 7 · Stage matrix

One row per stage, two column groups, so the journey reads as a progression rather than a
set of cards:

- **OVERRIDES** (editable, lit cell = set, blank = inherits): mode · pace · hours, with
  the remaining fields behind "N more fields".
- **MODEL · PER STAGE** (read-only, dim): terrain · biome, weather, cargo kg remaining,
  supply days remaining, km/day, days. Cargo and supply run cumulatively down the route,
  so consumption, climate and terrain change are visible stage over stage.

Problem stages are pinned to the top (blocked first, then warnings), then route order.
Column tools: clear column · fill down.

## 8 · Results

Verdict card first: state (feasible / feasible—strained / impossible), calendar days as
the headline number, travel · rest · layover split, confidence band, and the reason in
prose with the actions that resolve it. Then collapsible groups:

- **Time** — travel days · rest days · layovers · mean/best/worst · arrival season.
- **Load** — cargo · supplies · capacity · carriers · speed penalty, with a capacity bar
  marking the overload threshold.
- **Supply reach** — carried days and km · longest gap and where · water/arid runs ·
  foraging offset · per-leg bar with resupply ticks.
- **Cost** — food/fodder · wages · tolls/ferry · animal upkeep · total · per km and per day.
- **Vessels** — per water leg: vessel, hold used, sailing window.
- **Calculation trace** — opens in its own window (`⧉`).

> **Port addition — River stretches and On ways (Ruling EU items 2 and 3,
> 2026-11-13).** Two groups after *Resupply stops*, on every form (the desktop
> planner window, CIVIL ▸ Journeys on the tablet, the phone's results sheet).
> *River stretches* lists each navigable stretch along the route that the
> engine measured as quicker (`jp_compute`'s `river_offers`: direction, length
> along the route, days saved by an exact re-plan, the water types and currents,
> and a hull menu with each hull's days, the recommended one starred and a hull
> that cannot work the stretch disabled with the engine's reason); **use river**
> sails it as a river leg whatever the journey's transport, **decline** sends its key to the
> engine (`river_declined`) and recomputes, so the stretch is not offered again this session and the next candidate is
> measured in its slot (**offer declined again** undoes it), an accepted leg offers **walk instead** and its own
> hull menu, and a saved leg the world no longer has is named with its reason.
> Offered stretches draw dashed in the water colour on the route map with their
> number. *On ways* lists the stretches the route rides a way (`way_spans`: name
> or class, km) and what the way join did when it was committed; the route map
> draws those stretches with a casing. A river leg's stage greys its own Vessel
> override (§6) with that reason: the leg's hull is chosen in *River stretches*.
> An accepted leg changes only the ground it covers: the walk to the river and
> back is planned as walking, every other stage is planned as walked, and a
> per-stage override (§6) stays on the stage it was set on (overrides are keyed
> by the stages of the route as walked, so accepting or removing a leg never
> moves one; a river leg's own stages take none). The accepted leg's hull menu
> is drawn from the result, so a journey reopened from a save has it too. The
> engine measures at most 32 candidate stretches per compute, after the
> accepted ones are set aside; when a route has more, the section says how many
> were not measured. The main map keeps drawing the committed (walked) route;
> the party's marker follows the river leg.

> **Port addition — the river's current as a speed (Ruling IM, 2026-11-30,
> `RIVER_LEG_CURRENT_SCOPE.md`).** A journey created with the world's hidden
> `civ.jp_river_current_im` on (every new journey in the app) costs a river
> stage at the hull's speed through the water plus the measured current along
> its heading, so upstream always costs and costs a slow hull most; a hull the
> current beats is tracked from the bank, or cannot make the stage. *River
> stretches* prints each leg stage's current in km/h after its label and says
> when the recommended hull is tracked; the leg stage's inspector footer shows
> "current" and the trace's row reads "river current". An accepted leg is
> measured along the drawn river; one no drawn river covers says it is measured
> on the traced cells. A saved journey keeps the way it was made.

> **Port addition — the rebalanced river hulls (Ruling IP, 2026-11-30,
> `HULL_TABLE_SCOPE.md`).** A journey created with the world's hidden
> `civ.jp_hull_table_io` on (every new journey in the app) ranks river legs over
> the Flatboat, Dugout and Raft too; the Longship is rowed at 5.5 km/h on a
> river; a hull is refused where the stage's depth is under 1.5 x its draft
> ("Too shallow for the Keelboat: about 1.3 m deep here, and it draws 0.9 m");
> the Flatboat and Raft only go with the current; the River Barge goes upstream
> on the tow line at 3 km/h, which the trace says (no towpath model). The
> recommended hull is the cheapest within 10 % of the fastest, its cost now
> including the party's own days. (Ruling JQ item 2, 2026-12-08: for a journey under the
> hull table the recommended hull is the fastest fitting hull, cost breaking only a tie in
> days; a journey without the table keeps this rule.) *River stretches* prints the stretch's depth
> as a number ("depth ~1.9 m"; owner: depth is a number for the planner, never
> drawn on the map), the hull menu names each hull's draft and "downstream
> only", and a leg stage's trace carries a factor-1 "depth vs draft" row. The
> trace's reconciliation closes within 1e-9 relative (float order), no longer
> exactly.

> **Port note — the trace is inline.** Built as an inline collapsible group over
> the selected stage, not a `⧉` window, as `archive/GUI_GAP_REGISTER.md` §7.12
> recommended; it draws every land/water factor from the engine's structured
> trace and reconciles `∏ factor == daily_km`. No owner ruling amends this line
> of the spec.

## 9 · Blocked and strained states

A blocked stage sets the verdict to impossible, colours the stage in the list, matrix,
profile band and map, and offers its resolutions inline (turn off closures, re-route
land-only, depart earlier). Strain — load above ~90% of capacity, a supply gap longer than
the carry, a confidence band widening past a season change — is warned but not blocking.

## 9a · Stale overrides (Ruling EA 10)

*Added 2026-11-01. A design for the owner's approval, drawn in the mobile mockup
(`design/mobile-shell-2026-10-31/`); nothing of it is built. The build row is `OUTSTANDING_WORK.md`'s "A saved
journey's per-leg overrides can land on a different leg".*

**Ruling EA item 10, "Detect, drop and tell me":**
- each override saves a fingerprint of the leg it was set on;
- an override whose leg no longer matches is dropped, with a notice naming it;
- nothing is ever applied to a different leg.

The fingerprint is the build's to define. This section designs the notice.

- **When.** The notice appears only when something was dropped, at the recompute that dropped it. That happens on
  opening a saved journey after a regenerate, a sculpt or an engine change, or when one of those happens while the
  planner is open. A one-line toast says it at that moment, for example *1 leg change dropped: stage 3 was rebuilt
  after the regenerate*.
- **Where.** At the top of the planner, above the selection rows and the verdict card, in every form:
  - the desktop's planner window (Ruling DY, PQ4);
  - the touch tablet's CIVIL ▸ Journeys dock;
  - the phone's STORY ▸ Journeys.
- **What it says.** One warning row, coloured `warn` (`dcc_theme.gd`: `#e0a840` dark, `#9a6a12` light), naming each
  dropped change by stage, its leg's two ends and the field:

  > 1 leg change no longer fits this world and was dropped: stage 3, Thornwood → High Saddle (pace override "forced
  > march"). The legs were rebuilt after the world changed; nothing was applied to a different leg.

  Several drops are listed in one row, separated by semicolons, with "N leg changes … were dropped".
- **Actions.**
  - **Show stage N** opens the first named stage's inspector (§6), so the user can set the value again on the leg
    they mean.
  - **Dismiss** removes the notice.

  Neither restores anything: a dropped override is gone, which is the ruling.
- **Not a blocked state.** The verdict and the stages are computed without the dropped override, and nothing is
  coloured as blocked (§9). The notice reports what the planner did; it does not stop the journey.
- **In the mockup:** Story ▸ Saved journeys… ▸ the third journey ("before the regenerate"), on the desktop and the
  phone. The test `ea.js` checks the text word for word, the two actions, the notice's place at the top and that
  Dismiss removes it. Its captures are `ea-10-desktop-planner-stale.png` (desktop-shell evidence) and
  `ea-10-phone-planner-stale.png` (mobile-shell evidence).

## 10 · Still to build

Light theme, blocked-stage inspector state, journey list/picker, and the 2560 tablet
breakpoint — all on direction 1a.

> **Port note.** This list is the design project's own to-do for the mockup as
> of 2026-08-19, not a record of what the port has built — that is
> `STATUS.md`'s.

## 11 · Build note: the touch crosshair (2026-11-17, owner 2026-11-16)

On the touch forms (phone, tablet) the planner has a second way to place stops, built from the owner's *"maybe it's easier to
use a crosshair system for the journey planner on android to drop waypoints and then commit the journey"*. **Desktop is
unchanged** (it clicks: the context card, the Route tool, PC-8's Start here / Add as stop / End here).

- **Entry.** The planner's Journeys section carries **Drop waypoints with a crosshair** at its top on the touch forms
  (`JourneyPlannerView._touch_crosshair_wanted()`, `start_crosshair()`); the empty-route note names it.
- **The mode** is `shell/journey_crosshair.gd`: the planner steps aside (Inspect is armed, as every route back to the map does),
  the map shows a fixed crosshair at the centre of the map view and a four-button bar anchored to the bottom edge (44 UI units
  tall each, capped at 640 wide on a tablet, nowhere near the crosshair): **Add start** then **Add waypoint**, **Undo last**,
  **Commit journey** (disabled below two waypoints), **Cancel** (gives the planner back, adds no route). The map pans and zooms
  under it as ever. A second Add on the same spot (under 0.75 cell) is refused.
- **One route model.** Commit calls `JourneyPlannerView.commit_waypoints()`, which is `_commit_stops()`: `route_begin("mixed")`,
  `route_append_stop` for each, `route_commit`, the same three calls End here and the Route tool make, then
  `open_journey_planner_with_route()`. The probe compares the committed route's length with the Route tool's calls on the same
  stops (273.31 km both).
- **Live route: not built, by measurement.** The only call that solves a route is `route_commit` (the draft holds points), so a
  live preview is a commit followed by a delete on every press. Measured 2026-11-17 on the windowed harness, 512x384, three
  waypoints, five runs: 188 to 208 ms, median 189 ms (a single solve earlier in the session read 110 ms), and the cost is the route-input build per call, not the legs. That is over
  ten frames per press on this PC and more on a phone, so the preview is straight legs between numbered waypoints and the route
  is computed once, on commit. Revisit if the engine gains a draft solve that reuses its inputs.
- **Probe.** `_pf_probe.gd --leg cross` on the phone (1080x2340, density 2.625), the tablet (1700x1000, density 1.0) and the
  desktop (1600x900, no crosshair offered).

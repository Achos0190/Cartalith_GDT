# FR-1: Fable review 1, of T8-a to T8-c (2026-12-22)

`REFACTOR_PLAN.md` §3.2, gate OG-4. Read-only review of branch `t8-c-stage-graph` at `4905670c` (from `4ef9b46b`), in
worktree `C:/cw/fr1`. **Nothing was built, run or measured.** Every statement about code is marked `[read]` (opened at
the named symbol on `4905670c`) or `[predicted]` (my judgement of what would happen). An Opus verifier checks
separately that the split moved nothing; this report judges only whether the split is the right base for the causal
re-order.

Ruling LC items 19 to 21 and Ruling LD are not on `4905670c`; they were read from the main checkout
(`claude/codebase-refactor`).

---

## 1. For the owner: one screen

**Is the foundation sound? Yes.** The two big functions are now 53 small stage calls. Each stage's signature says what
it reads and what it changes, and the compiler holds it to that. The re-order can be done as moves of named stages,
which was the point of doing T8 first.

**Three things change before the re-order starts.** All three are preparation that moves no world.

1. **A few stages are cut finer or get their toggles tidied**, so that the new order is a plain list of calls and the
   old order stays a plain list of calls beside it. The largest: stage S23 (late volcano steps) becomes five stages,
   not three.
2. **The guard test is made to protect the order itself.** Today it protects two recorded files: the graph and the
   recorded stage traces. Moving a stage turns it red until both are regenerated. From the first re-order on,
   regenerating both is the normal procedure, and neither file knows *why* an order is right. I add a short
   hand-written list of "A must come before B, because ..." rules, and a few checks that run a small world and look
   at the result.
3. **Four corrections to my own design** (section 6), the main one being that the climate step before the ice runs on
   every world, not only when the ice is on. My design's fallback for the other case read a value that does not
   exist.

**The 25 stale values marked "stays": 23 are right. Two are small faults.**

- **Rock hardness ignores the river carve** (only when the user turns on "dynamic lithology"; off by default). The
  deepest cut on the map, the river valleys, never hardens the rock map. Fix: four lines, inside C-2.
- **The rock column's bed boundary does not rise when the land rebounds after erosion** (app worlds). Predicted to be
  smaller than a cell on the map. Not fixed now: measured when the civilisation starts reading the rock column (C-8).

**One question for you, with a default** (realism against speed is yours, Ruling LC item 2):

- **Should the climate step before the ice run on every world, also when the ice is switched off?** You approved
  CO-8 as "no added weather run". That stays true for the default world (three runs today, three after). A world
  generated with the ice **off** would take one more weather run than today: about 7 % by the design's estimate, not
  measured, inside the 10 % of Q-2. **My default: yes, run it always.** It keeps one order for every world and
  removes a case where a value is missing. If you say no, the step stays conditional and the maar test needs a
  second, weaker water input for ice-off worlds.

**One note, no answer needed.** The coast hold (Ruling IH) lifts back any land the ice cut below the sea, so the ice
cannot open a fjord. That is the ruling working as written; I only record it, for when coasts are next looked at.

**My answer to the builder's question:** the climate step before the ice uses the **new** rain (section 5.4).

---

## 2. Corrections for the C-1 and C-2 briefs, in order

### 2.1 C-1 (resistance before relief)

1. Move the one call in `generate_terrain_inner`. `relief::orogen_relief` keeps its signature; it gets
   `&resistance_field` only at C-4.
2. Regenerate `stage_graph.txt` and re-record `tests/fixtures/stage_reference.txt` (two rows change places per
   world). Proof of identity: per world, the rows sorted are equal to the old rows sorted, and every `WorldState`
   digest is equal. Lane A's bench and coast traces likewise. The plan's GT-trace command runs `--test stage_graph`
   only; the record is written and checked by `--test stage_reference -- --ignored` with `--features stage-trace`,
   which C-1 must run by name.
3. Measure peak memory against the parent (`refactor-t8-2026-12-21/ab_bench.py peak`): the resistance grid
   (10 MiB at 2 048 x 1 311) is now alive through S6. Report it; it is not a stop (C-4 needs the grid there).
4. Correct the doc sentences of `relief::orogen_relief` ("It dissects rock-blind because ... comes after it") and
   `relief::resistance` ("Its place after the relief stage is an accident ...").
5. **Before C-1, as its own test-only commit:** the ORDER RULES part of `stage_graph.txt` and the test that asserts
   it (the third bullet of 2.2 c, alone; it needs nothing else from C-2's preparation). It starts with rules that
   hold today, for example `S14 geology < S19a light stream power | rock before the erosion that reads it`. C-1 then
   adds `S7 resistance < S6 orogen relief | rock exists before relief is cut into it (CO-9)` in the commit that makes
   it true. From C-1 on, every causal move adds its rule in its own commit.

### 2.2 C-2 (the tail), before the switch exists: identity commits

Each is gated as T8 was: the 17 reference worlds' digests equal, the bench trace equal after dropping new rows,
GT-par. None moves a world.

a. **Cut `late::late_volcano_rows` (S23) into five stages**, in today's order: `supervolcano_row` (reads no field),
   `late_kinds` (domes and maars), `flood_basalt_row` (reads the field, writes one row), `dry_active_craters`,
   `lava_benches`. Three is the minimum C-2 needs; five is right because OG-11b changes `dry_active_craters` alone
   (it needs the ocean), NQ-6 changes `late_kinds` alone (it learns `world`), and each then shows its own reads. The
   old S23 trace row's digest must equal the last new row's.

b. **Placement leaves the stage bodies; toggles stay in them.** `[read]` Today several stages hold a condition that
   is about *where the stage sits in the reference order*, not about whether the user asked for it:
   `passes::glacial_pass` (`!(rock.on && p.carve_rivers)`), `carve::rock_glacial` (`rock.on`), `passes::coastal_pass`
   (`!p.carve_rivers`), `surface::precarve_discharge` (`p.carve_rivers && !force`), and `if p.passes.any()` around
   the clamp and the refresh in `erosion_passes`. A causal driver that only re-ordered today's calls would drop the
   ice on a rock-processes world and the clamp's gate. So:
   - `erode_finish_clamp` and `passes_refresh` test `p.passes.any()` themselves; `erosion_passes` becomes a straight
     list.
   - The pass stages become `pub(super)` so a second driver can call them.
   - `carve_block` is cut in two: `light_block` (S19a to S19d, owning the `pre` copy) and the rest. Both orders
     call `light_block`.

c. **The test learns to hold more than one order, and to protect order** (`tests/stage_graph.rs`; section 5.6):
   - `scan()` takes the tail driver's name; the file gets one generated part per order. "What the world keeps" is
     found from the driver's last stage call, not from the literal `late::coast_hold(`.
   - The scan fails on a stage call that sits inside an `if`, `match` or loop of a driver, except the gates listed
     by name in the test (today: `carve_rivers`; after step d: the order switch). A stage tests its own toggle.
   - A hand-written **ORDER RULES** part of `stage_graph.txt`: lines `A < B | order | reason`. The test asserts each
     against the scanned order. `STAGE_GRAPH_WRITE=1` never writes it. (Landed before C-1, see 2.1 step 5; here it
     gains the order column.)
   - The allow-list gets an order column (`both`, `reference`, `causal`). The step column accepts only a step that
     exists and is still open (today any `C-1` to `C-9` passes unchecked `[read]`).

d. **Add `gen.causal_tail`, off everywhere, with a second tail driver** (section 5.5). `generate_terrain_inner`
   holds the shared head and one dispatch: `tail_reference` (today's calls, never edited again) or `tail_causal`.
   Both call the **same** stage functions. A test asserts the switch is never named under `src/stages/` and is read
   once in `lib.rs`'s dispatch, so no stage body can branch on it. `carve_rivers` keeps gating what it gates today:
   `light_block`, `river_trace` and `river_carve` each run only with it (as a listed driver gate around those three
   calls, or as each one's own toggle; the builder picks one form and the scan lists it). New thin stages, each a toggle and one kernel call:
   `ice` (runs with `passes.glacial`, on every world), `coastal_before_trace` (S19f's form: its own flow on the
   surface it acts on), `climate_on_eroded` and `closing_refresh` (both call `refresh_climate`; two functions
   because a stage's id is its first trace row), `water_sites` (step g).

### 2.3 C-2, the order itself

e. **`climate_on_eroded` (design stage 18) is `refresh_climate`, and it runs on every world under the switch**
   (sections 5.4 and 6). Not S19h's body, and not conditional. `postcarve_refresh` stays in the reference tail only.

f. **Give `refresh_climate` the `&Routing` it uses.** `[read]` It rebuilds the roughness and the tilt from `p`
   (`roughness_for(p)`, `fill_tilt_for(p)`), so `passes_refresh` and `evolve_cycles` read the routing without
   declaring it, while `postcarve_refresh` declares it. Keep the public function as a wrapper for callers outside
   generation. Same values, so an identity commit; it also stops building the roughness grid again per refresh.

g. **The maar wet-site input is a mask stage, `water_sites`**: the discharge of `climate_on_eroded`, thresholded as
   the trace will threshold it (`river_flow_thresh`), handed to `late_kinds` in the parameter that takes `chan`
   today. `[read]` `late_kinds` reads `chan = None` as "no river anywhere" (`river_at`), and
   `surface::precarve_discharge` returns an **empty** vector on every carving world. Neither may ever stand in for
   "dry": with step e there is always a discharge, so there is no fallback and no absent case.

h. **The causal tail's order**, each line a stage call:
   `light_block`; `velocity_pass`; `climate_on_eroded`; `ice`; `coastal_before_trace`; `hillslope_pass`;
   `evolve_cycles`; `sediment_fill`; `tidal_flats`; `erode_finish_clamp`; `water_sites`; `edifice_pit_fill`;
   `late_belt_breach`; `supervolcano_row`; `late_kinds`; `dry_active_craters`; `lava_benches`; `coast_hold`;
   `river_trace`; `river_carve`; `closing_refresh`; `flood_basalt_row`. (C-7 later adds `volcano_stamp_young`
   after the clamp.)

i. **Fix fault 10 here** (section 4): with `tect.dynamic_lithology` on, call `recompute_resistance_after_erosion`
   once after `river_carve`, on the carve's own before and after, in the causal tail only. One frame of the
   resistance overlay with the option on, before and after. If the coordinator prefers, a step of its own right
   after C-2.

j. **Invariants become checks on a world that was run**, in the ordinary suite, on a small world with the app's
   switches (each with a named mutant):
   - I-1: in the causal graph the last writer of `field` is `river_carve` (graph).
   - I-2: on every `river_mask` cell, `river_floor == field` in the returned world (run).
   - I-3: `refresh_climate` on the returned `field` gives exactly the stored `temperature`, `rainfall` and
     `flow_discharge` (run). This is the check that the closing refresh is real and unconditional; the graph alone
     cannot see a call that sits under a condition.
   - I-4: no field writer between `climate_on_eroded` and `ice` (graph; the list in `todays_invariants_hold`
     becomes empty for the causal order and stays `["S20a velocity"]` for the reference order).
   - I-10: the coast hold changes no `river_mask` cell (graph: it runs before the trace) and no cell that was land
     at the remap is at or under the sea in the returned world (run).
   - I-9: the reference part of the graph file is unchanged by C-2, byte for byte.

k. **I-8, the flood-basalt row.** `[read]` It is pushed last today and neither later step appends, so the table's
   order does not change when it moves behind the carve. `dry_active_craters` and `lava_flows` skip the
   `FloodBasalt` kind by name (`edifice_pits.rs`, `lava_flows.rs`), so they should not notice its absence
   `[predicted]`. Prove it at step time: with only that row moved, every other digest equal.

l. **Progress marks.** `progress::advance` is monotonic and the reference tail calls Erosion, Hydrology, Climate in
   that order. In the causal tail: Erosion at `light_block`, Hydrology at `river_trace`, Climate at
   `closing_refresh`; `climate_on_eroded` advances nothing. The shell's progress probes are re-run.

m. **The allow-list after C-2.** The six lines marked `C-2` become `reference | stays | the reference's order`. The
   causal order must list none of them, and two of today's "stays" lines stop being needed there `[predicted]`
   (`field <- flow_discharge` and `geology <- flow_discharge`; the test will force their order column to `reference`). New causal
   lines are likely `[predicted, not derived from the scan's rules]`: the maar rows are written from a water mask and
   a rain that are both older than the final ones, so something like `volcanoes <- rainfall` or
   `volcanoes <- flow_discharge`. The builder reads the exact pairs off the failing test and gives each its reason;
   the bound is the design's bar, zero maar craters on river cells after the trace.

n. **Reports C-2 owes beyond the plan's §5 list:** the share of river cells whose stored discharge is under the
   channel threshold (design §4.5); timing of a default world **and** of a world with the ice off (one more weather
   run there); the count of maars moved by the new water input.

### 2.4 Notes for later briefs (not ordered)

- **C-4:** `relief::orogen_relief` gains `&resistance_field`. Nothing else in the cut changes.
- **C-6b:** `[read]` `OrogenRelief::belt_weight` is `Some` only with `hypsometry_earth`. The craters need it
  whenever the relief stage ran, so it is kept always there; `None` then means "no relief stage", never "quiet
  ground". `relief::remap_land` gains `&impact_field` (CO-10). Ruling LC item 20 replaces my design's §3.5 numbers
  and widens the step to the starting depth and the slider.
- **C-5 and NQ-6:** Ruling LC item 19 lets `late_kinds` site across the seam; step a gives it its own stage.
- **C-7:** the plan-and-stamp split of S8 is not a stage cut. It is inside
  `cartalith_terrain::stamp_volcanoes_provinces_traced`. Do it first as its own identity commit (plan every
  edifice, then stamp in the same order; equal digests), then split the stamps on `years`. The planning copy changes
  the signatures of S10, S11, S12, S13 and S14.
- **OG-11b:** `edifice_pit_fill`'s kernel needs `world`; `dry_active_craters` needs the ocean.
- **OG-11c:** `[read]` the open-sea flood is about 25 lines inside the body of `late::late_belt_breach`. It becomes one
  product, `open_sea`, made by one function and read by the breach and by `dry_active_craters`, so "one ocean rule"
  is one piece of code.
- **C-8:** the civilisation must read rock through `GeologyColumn::exposed(i, final_field[i], r_expose)` and never
  cache it earlier (section 4, line 5). It measures fault 5b first.

---

## 3. What I call a fault

| # | What | Seen where | Smallest fix | When |
|---|---|---|---|---|
| 10 | With dynamic lithology on, the resistance field is updated after the light erosion and inside the ice, and never after the river carve, the deepest cut. The stored field (kept in `WorldState`; `[read, by grep]` read by `cartalith-civ`'s `lib.rs` and landmark pass, and the shell's resource overlay tests the switch) shows gorge floors as soft as the plateau beside them | `[read]` `tect.dynamic_lithology` has a `ParamSpec` row and the shell lists it (`world_workspace.gd`, `new_world_dialog.gd`), so a user can turn it on; off in both defaults | one `recompute_resistance_after_erosion` after `river_carve`, causal tail only | C-2 (2.3 i) |
| 5b | With the rock gate off (the app), `RockContext::rebound` lifts the land and not the contact (`lift_column` runs only when `on`). After the light erosion and the ice, the surface stands higher above each bed boundary than it should, so readers of exposed rock (karst runoff and carve widths, both on in the app: `[read]` `params::defaults` sets `geology_karst` and `geology_carve`; the civilisation after C-8) see a little too much cap rock | `[read]` `RockContext::rebound`; size `[predicted]` under a cell | lift the contact whenever a column exists; it moves app worlds through the karst readers, so measure first: count cells whose exposed rock differs | measured at C-8; fixed there only if the count is not near zero |

Not among the 25, but faults of the same kind:

| What | Fix |
|---|---|
| **My design's fallback for the maar test** ("stage 15's flow" when stage 18 does not run): S16's flow is unweighted area and is dropped after S17; S18's discharge is empty on carving worlds `[read]` | stage 18 runs always (2.3 e, g) |
| **Two sea-level estimates are invisible to the graph**: `sea0` inside `relief::orogen_relief` and `sea_for_scale` inside `relief::volcanism` are computed from `field` inside the stage body `[read]`, so they are not products and the 31 lines do not hold them. Design §4.5 lists them | add them to the hand-written "what the scan cannot see" lines of `stage_graph.txt`; RX-06 measures them as planned |
| **The guard test protects its text more than the order** | 2.2 c and 2.3 j; section 5.6 |

---

## 4. The 25 stale values marked "stays"

"Instances" are from the generated table of `stage_graph.txt`. "Causal order" says what the line becomes once C-2 is
on.

| # | Product <- input | Verdict | Why | In the causal order |
|---|---|---|---|---|
| 1 | `river <- rainfall` | **Right** | The trace needs a rain, and the stored rain can only be computed after the carve. The difference is the rain's response to the carve and the late block, at the rain's own coarse grid | stays; trace reads `climate_on_eroded`'s rain instead of the first; C-2 reports the share under the threshold |
| 2 | `field <- rainfall` | **Right**, one instance ends | S19a, S19c: the first climate stands in for the past one; correct. S20a velocity: erosion, same reasoning. S19f, S20f: fine. **S19g1: the rivers are traced on the rain of the un-eroded land**; that one is today's weak spot and C-2 ends it | stays for the erosion instances; the trace reads the newer rain |
| 3 | `field <- temperature` | **Right** | The ice age is not the present climate. The S19e instance (first temperature on rock-processes worlds) is I-4's and ends with C-2 | stays |
| 4 | `field <- flow_discharge` | **Right** | S20c, only on a world without a carve: the pass ran on the discharge of its time | not needed: `coastal_before_trace` computes its own flow |
| 5 | `geology <- field` | **Right, reason reworded; one small fault (5b)** | `[read]` `contact` is an absolute height and `exposed(i, surface, ..)` is read on the surface handed in. So rock at the surface follows erosion by construction, as long as each reader passes the current field. What does not follow: regolith (zero in the app), and the rebound's lift (5b). The file's reason ("nothing updates it while `geology_processes` is off") is also untrue for karst, which runs under its own switch | stays; C-8 reads through `exposed` on the final field |
| 6 | `geology <- rainfall` | **Right** | Regolith records erosion under the climate of its time. In the app only karst writes, and finds nothing to strip (T8 README) | stays |
| 7 | `geology <- temperature` | **Right** | as 6, for the ice | stays |
| 8 | `geology <- flow_discharge` | **Right** | as 6, for the coastal pass | not needed (as 4) |
| 9 | `geology <- resistance_field` | **Right** | the strength the stream power cut against, at that time | stays |
| 10 | `resistance_field <- field` | **Fault, small** | section 3 | fixed by 2.3 i: the last update follows the last cut |
| 11 | `resistance_field <- temperature` | **Right** | the ice's own update, on the ice's own cut | stays |
| 12 | `rock <- geology` | **Right** | `[read]` `RockContext` holds a flag, three numbers and the clock; no column data | stays |
| 13 | `sea <- field` | **Right** | the arc-island cells are a set left out of the solve (Ruling KR); what later stands on them does not matter to that | stays |
| 14 | `sea_level <- field` | **Right** | the sea level is a boundary condition; solving it again after erosion would make a loop (sea, base level, erosion, sea). After S11 land can only be gained slowly (deposits, benches) and the coast hold stops losses | stays (I-5) |
| 15 | `world_top <- field` | **Right** | follows the sea level | stays |
| 16 | `belt_weight <- field` | **Right** | where the belt lies; it reads the field only to tell land from sea | stays; C-6b reads it too, as position |
| 17 | `orogen_belt <- field` | **Right** | as 16 | stays |
| 18 | `cb7_rock <- field` | **Right** | `[read]` the column takes the beds by depth after the cut (`beds.depth_after(cut_m)`), cell by cell. A crater or a caldera dug after S6 does not expose deeper beds; too small to see, and craters in belts nearly vanish with C-6b | stays |
| 19 | `land_at_remap <- field` | **Right by ruling** | its purpose (Ruling IH). Consequence recorded for the owner: land the ice or the coastal pass cuts below the sea is lifted back, so no fjord and no retreating cliff | stays; with the hold before the carve, the carve's own rule (no land cell cut below `sea + CARVE_LAND_MARGIN`, `[read]` its doc and constant) keeps I-10 |
| 20 | `land_at_remap <- volcanic_field` | **Right** | the mask reads the volcanoes only to protect them | stays |
| 21 | `super_site <- field` | **Right** | placement | stays |
| 22 | `impact_field <- field` | **Right** | placement. `[read, by grep over `.rs`]` only saves, centring, export and copies name it; the shell was not searched. If a reader ever labels craters from it, C-6b's erased craters would get labels: then the mark must fade with the crater | stays |
| 23 | `volcanic_field <- field` | **Right** | volcanic rock stays volcanic when the cone is cut down | stays |
| 24 | `volcano_trace <- field` | **Right** | consumed at S14 | stays |
| 25 | `volcanoes <- field` | **Right** | placement, and `h` is the height as stamped. Any text that prints a summit's height must read the field, not `h` (not checked here) | stays |

The six that end with C-2 are right as listed. `flow_discharge <- rainfall` and `river <- geology`, which my design
missed, belong on the list.

---

## 5. Full reasoning

### 5.1 The cut (question 1)

The stage boundaries follow the census ids, and for the head of the pipeline (S1 to S18) that is what the causal
order needs: C-1 is one moved call, C-4 one added parameter, C-6b two.

The tail is different. T8 moved the bodies without changing them, which was right for an identity step. But the
bodies of S19 and S20 carry the **reference's placement** inside them (2.2 b). The causal order is a different
placement of the same processes, so the placement has to come out of the bodies first. That is preparation, not a
defect of T8.

| Step | Can it be done as moves today? | What must change first |
|---|---|---|
| C-1 | yes | nothing |
| C-2 | no | S23 in five; placement conditions out of five stage bodies; `carve_block` in two; pass stages callable; one process, one stage for the ice and for the coastal pass in the causal tail |
| C-5 | yes | nothing in the cut (the change is inside terrain kernels) |
| C-6b | yes | `belt_weight` kept whenever the relief ran |
| C-7 | no | S8's plan and stamp, split inside the terrain crate; a planned surface through S10 to S14 |
| OG-11b | yes after S23 is cut | `world` and the ocean as inputs |
| OG-11c | better with a cut | the open-sea flood out of S22's body, as a product |

Renames: none needed now. `late_volcano_rows` disappears with its cut. `postcarve_refresh` keeps its name and
becomes reference-only.

### 5.2 `GenState` and the signatures (question 2)

They show the data flow well. Starting `GenState` only after S18, when every field has a value, is the right call.
What hides something:

1. **`p` hides more than switches.** `refresh_climate` derives the routing from `p` (2.3 f). Two sea estimates are
   computed from `field` inside S6 and S8 (section 3).
2. **`flow_discharge` is an empty vector between S18 and S19h on a carving world.** It is documented, and nothing
   reads it there today. It is still "no value" stored in a type that cannot say so. The causal tail closes the
   window by step e. In R2 it should be an `Option`.
3. **`&mut Geology` is handed to ten stages that write it only on rock-processes worlds.** The graph over-declares:
   several of the 31 lines exist in the app only because of that. It hides nothing, but it makes the list look worse than the
   app's worlds are.
4. **By-value "last reader" doubles as memory management.** It works, and the re-order keeps every single reader
   single. C-6b makes `belt_weight` read twice (S9 borrows, S12 consumes), which is fine.
5. **For two tail drivers**, the locals of `generate_terrain_inner` that the tail reads (`volcanic_field`,
   `orogen_belt`, `land_at_remap`, `super_site`, `base_raw`, `volcanoes`, `sea.causal_sea`, `world_top`) need a
   struct to cross into the tail drivers. Stages keep taking the single fields, so the graph loses nothing. The
   `record_usage` call that sits between S23 and S24 today is not a stage and moves to the shared end.

### 5.3 The stale values (question 3)

Section 4. Two general points:

- **The scan cannot rank them.** A line such as `sea_level <- field` covers every re-order of field writers against
  the sea solve. The pair is allowed, so any such move passes. This is why the allow-list alone does not protect
  causality (5.6).
- **Weighing time and loops.** None of the 23 "right" lines would be made more correct by a re-solve without
  creating a loop (sea level, climate, rivers). The engine's cut of the erosion-and-rain loop (a first climate for
  erosion, a later one for the present) is the standard one and stays.

### 5.4 Old rain or new rain before the ice (question 4)

**New rain: `climate_on_eroded` is `refresh_climate` itself.** Decided; not an owner question.

- `[read]` S19h weights the discharge by the old rain because the reference's `computeFlow(true)` reads a global
  that still holds the old rain. `refresh_climate`'s own doc records that the port left that order on 2026-09-29
  because it made every recompute depend on history.
- `[read]` Who reads this step's products: the ice reads temperature only; `river_trace` and the coastal pass
  accumulate their own flow from the current `rainfall`; the moisture correctors read the discharge to correct the
  new rain; the maar test wants water where the trace will find it. No reader wants the old weighting.
- The app's stored discharge is already new-rain today (S20i runs on every default app world). Old rain here would
  be a step back.
- One function then serves this step, the closing refresh and the recompute after an edit. `postcarve_refresh`
  stays where it is, golden-pinned, in the reference tail, and the stale line `flow_discharge <- rainfall` exists
  only there.

### 5.5 Two orders behind one switch (question 5)

One rule: **a stage holds what it does and whether the user asked for it; a driver holds where it runs.** Then:

- `generate_terrain_inner`: the shared head (S1 to S18, built once), one dispatch on `gen.causal_tail`, the shared
  end (S25).
- `tail_reference`: today's calls, in today's order. Frozen. It exists for the JS goldens.
- `tail_causal`: the list of 2.3 h.
- Both call the same stage functions and `light_block`. The few stages that exist only for one order are wrappers
  of a toggle and one kernel call (`rock_glacial` and `glacial_pass` on one side, `ice` on the other; all three
  call `RockContext::glacial`). The logic is in the kernel once.
- The switch is read once, in the dispatch, and never named under `src/stages/`. A test asserts it.
- The test scans each tail driver, writes one generated part per order, and reads the allow-list and the order
  rules per order. The reference part must not change at C-2 (I-9).
- The reference worlds stay as recorded. Six to eight of them are recorded again with the switch on, as the causal
  record.

An `if` around half the calls of one driver would hide the second order from the scan, as the T8-c builder says.
Two straight lists cannot.

### 5.6 What the guard test protects (question 6)

`[read]` In the ordinary suite (GT-par) the five tests of `stage_graph.rs` read source text and two text files.
None generates a world. The tests that run the generator are `a_live_world_follows_the_graph` (needs the
`stage-trace` feature; three 96 x 64 worlds; row order only) and `stage_reference.rs` (all `#[ignore]`d; 17 worlds
with digests).

So today the order is protected by four things:

1. the graph file equals the source: this fails on any move, and `STAGE_GRAPH_WRITE=1` regenerates it;
2. `the_recorded_worlds_follow_the_graph` (ordinary suite): the recorded traces' row order must equal the scanned
   order. This is what catches "moved, and the graph regenerated unread" (T8-c's mutant). It is cleared only by
   re-recording the traces, which runs the real generator (`STAGE_REFERENCE_WRITE=1`, ignored test, feature on);
3. the recorded digests, when someone runs the ignored gate;
4. `todays_invariants_hold`: I-4, I-5, I-7 and "the coast hold is last".

That is a sound guard for an identity step: nothing moves unless two records are deliberately rewritten. **It is
not yet a guard of causality.** From C-1 on, rewriting both records is what every causal step does, and block D
re-records the digests on purpose. A wrong order that was regenerated with the same two commands looks exactly
like a right one. What then stands between a wrong order and the tree is a reviewer reading a diff, the allow-list,
and four invariants.

**Changes that pass, once both records are regenerated as a causal step does, and break causality**
`[predicted from the test's code]`:

- **Any re-order of field writers among themselves.** `stale()` treats the field as history, so "pit fill before
  the ice" or "young volcanoes before erosion" changes no stale pair and no invariant.
- **Any move covered by an allowed pair** (5.3): the sea solve before the volcanoes, for example.
- **A refresh called under a condition in a driver.** `replacing_stages_replace` checks the stage's body, not its
  call site. `passes_refresh` sits under `if p.passes.any()` today, which is the census's defect c3, and the test
  counts it as an unconditional replace.
- **A re-order inside one stage body** (S23's five steps): this one passes the ordinary suite with no record
  regenerated at all, because no signature and no trace row's name changes; only the ignored digests see it.
- **A stage that computes a stale thing from `p` or inside its body.**

The fixes are in 2.2 c and 2.3 j: order rules written by hand with their reasons, no conditions around stage calls
in drivers, finer stages, and invariants checked on a world that was run. The order rules are the important part.
They are the causal order as a list a person wrote and a test enforces, and regenerating the graph cannot change
them.

### 5.7 The globe and world-scale blocks (question 7)

The cut leaves room for both, and blocks neither. A stage is a function from named fields to named fields, and
nothing in a signature says the grid is a rectangle; the grid's shape lives in the kernels (`gw`, `gh`, `world`,
neighbours by index). Plates on a sphere touch S4a to S4k only, and that part already thinks on the planet:
`planet_window` draws the planet's plates and cuts a window from them, and a world map's belt lengths are read off
the planet grid. Making the planet's plates a product of S4b (section 6, I-7) is the one change that helps the globe
directly. For regenerating a block from its parent, the natural hand-over is the line the code already draws after
S13: `Settled` (sea level, top, rock gate, routing) and the placement marks are what a parent gives a block, and
S14 onward is what a block runs. The hard part is not in the cut: flow and rain entering across a block's edge.
`Routing` is where that inflow would be carried. Nothing to build now.

---

## 6. Corrections to my own design (`CAUSAL_ORDER_DESIGN.md`), for the docs lane

1. **§4.4 I-7** is wrong as written. `[read]` S4b draws the plates, and S4j calls `planet_plates` again for a causal
   belt. On a window the two calls have the same arguments (`window_plates` calls `planet_plates(seed, n, lloyd)`
   itself). On a world map they do not: S4b builds on the map's grid with the continents, S4j on the planet grid
   without. Restate the invariant as what it was for: *"No stage's draws depend on another stage having drawn. Each
   stream is a pure function of the seed, a salt and parameters, and its draw count is equal with every switch on
   and off."* Better still, make the planet's plates a product of S4b that S4j reads (identity on windows
   `[predicted]`, one Lloyd run saved); then the stricter wording holds with no exception. A block-B candidate.
2. **§4.5** add `flow_discharge <- rainfall` (reference order only) and `river <- geology`. Reword the geology row
   as in section 4, line 5: karst writes the column under its own switch, and exposure is read on the current
   surface.
3. **§4.2 row 3 (S5)**: reads the belt's record and the field; writes the sea solver's two values; writes no field.
4. **§4.2 stage 18 and §3.10**: runs on every world under the switch, and is `refresh_climate`. Delete "the middle
   refresh runs when the ice pass or an evolve cycle is on; otherwise the trace reads the first rain".
5. **§3.6**: delete the fallback to "the first drainage's flow". The input is the `water_sites` mask.
6. **§4.2 row 22**: S23 is five stages; the coastal pass before the trace computes its own flow.
7. **§3.5 and §3.6** are overtaken by Ruling LC item 20 (the crater rule, depth law and slider) and item 19 (domes
   and maars at the seam).
8. **§1.3**: add that a world with the ice off runs three weather passes in the target, against two today.

---

## 7. What was not read, and questions left for the owner's return

**Not read:** the bodies of `carve_channel_network` (its doc and `CARVE_LAND_MARGIN` only), `build_geology`,
`isostatic_rebound`, `late_kinds` beyond its water test, `breach_belt_pits`, `stamp_volcanoes_provinces_traced`
(so "placement draws do not read the field" is still the census's word), `staleness.rs`, and every reader of
`PlacedEdifice::h`. `stage_reference.rs` was read for its gating only. `MISTAKES.md`: the trigger index.

**Questions, none blocking** (each has a default the lanes can follow until the owner answers):

0. The climate step before the ice on every world, at the price of one more weather run on ice-off worlds
   (section 1)? Default: yes.
1. Fault 10 (dynamic lithology after the carve): inside C-2, or its own step after it? Default: inside C-2.
2. The coast hold and fjords (section 4, line 19): record only, or a row for after the refactor? Default: record
   only.

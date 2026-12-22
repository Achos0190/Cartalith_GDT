# The identity preparation for C-2 (2026-12-22)

From Fable's review FR-1 (§2.2, §2.3 f and j; owner go-ahead Ruling LC item 22). Branch `r1.5-c2-prep` from `00832c506` (C-1's
end), worktree `C:/cw/t8`, not pushed. **No generated value moved.** The re-order is the next lane.

| Item | Commit | |
|---|---|---|
| 1 | `8c8f994cb` | order rules: written by hand, asserted, never regenerated |
| 2 | `d45cf0b33` | S23 cut into five stages |
| 3 | `394814f33` | placement out of the stage bodies; `carve_block` cut; one straight driver in `src/tails.rs` |
| 4 | `688ce2e30` | the refresh takes the `Routing` it uses |
| 5 | `e382d6675` | one graph, allow-list and rule set per tail order |
| 6 | `db8ce7cde` | `WorldParams::causal_tail` and `tail_causal`, off, a copy of today's order |
| 7 | `3de9ba7a2` | invariants on generated worlds; C-2's own as expected failures |
| 8 | `be4ae229b` | comments and allow-list reasons FR-1 found wrong |
| merge | `f81ce4baa` | `claude/codebase-refactor` (`0cdc6bbf3`, T8 verified), no conflict |
| 5, more | `3b759f99b` | the scan accounts for every statement of a driver (T8 verification) |
| 9 | `fa456bbb0` | two reference worlds; the doc comments the T8 verification found wrong |
| 10 | `184f00443` | the unlifted rock boundary, measured |

## The stages as they stand

`generate_terrain_inner` holds S1 to S18 and S25. A tail driver holds S19 to S24, both drivers in this order today:

`light_block` (S19a `light_erosion`, S19b `threshold_hillslope`, S19c `karst`, S19d `dynamic_lithology`), S19e `rock_glacial`,
S19f `coastal`, S19g1 `river_trace`, S19g `river_carve`, S19h `postcarve_refresh` (all S19 under the gate `carve_rivers`);
S20a `velocity_pass`, S20b `glacial_pass`, S20c `coastal_pass`, S20d `hillslope_pass`, S20e `evolve_cycles`, S20f
`sediment_fill`, S20g `tidal_flats`, S20h `erode_finish_clamp`, S20i `passes_refresh`; S21 `edifice_pit_fill`, S22
`late_belt_breach`, **S23a `supervolcano_row`, S23b `late_kinds`, S23c `flood_basalt_row`, S23d `dry_active_craters`, S23e
`lava_benches`**, S24 `coast_hold`.

- **A driver holds where a stage runs, a stage holds what it does and its toggle.** A process with two places in the reference's
  order takes a `Here(bool)` from the driver: S18, S19e, S20b, S20c. The test lists every value passed. The trace row prints
  either way, so the record kept its rows.
- **Every pass runs from any driver on every world:** S20b with `Here(true)` is FR-1's `ice`; S19f is already its
  `coastal_before_trace` (own flow, own toggle only). The clamp and S20i test `p.passes.any()` themselves.
- **What crosses into the tail:** `Settled` gained the read-only `causal_sea`, `volcanic_field`, `super_site` and `base_raw`;
  `GenState` gained `volcanoes`; `orogen_belt` and `land_at_remap` go by value to their last readers.
- **`Routing::of(p)` is the only maker of a `Routing`.** Before the old rebuild was removed, a temporary assertion compared the
  passed routing with the rebuilt one at every refresh of the 17 reference worlds of that day: equal at all 21 (16 rough and `Floor`, 5 plain
  and `Breadth`). Both functions are pure and `p` is never written during a run, so no path can differ.

## The switch has no `PARAMS` row yet

`WorldParams::causal_tail` is off in both defaults and nothing outside the engine can set it. A row now would be wrong:
`save_state` writes every row, so a project saved before C-2 would carry an explicit `false`, which `apply_saved_state` honours,
and keep the old order for good (against Ruling LC item 1). C-2 adds `gen.causal_tail` with `NOT_OFFERED` in the commit that turns
it on. GT-switch's app and engine dumps gain the one field; the table and the not-offered list are unchanged.

## The scan, after the T8 verification

It read calls and skipped what it did not know. Now every statement of a driver must be a stage, a sub-driver, a trace row, the named
gate (`p.carve_rivers`), a progress mark, or one of 27 **plain statements** listed by hand in `stage_graph.txt`. So these fail, and
regenerating the file does not help: a kernel or a write in a driver, any other `if`, loop or closure around a stage, a stage without a
trace row, a sub-driver or a module the scan does not know, a product passed as `&*x` or under a new name. The header now says what is
still only shown, not failed: one more reader of a value that is already allowed to be stale.

`fool.py`, `fool.txt`: the verifier's 18 forms, 9 of them wrongly missed then (commit `3b759f99b` says 11; that count is wrong), and one more (S20i under an `if` at its call). 16 red both ways, the plain
new read red until regenerated, the two harmless ones green.

**Two more reference worlds:** `currents_off` and `gpu` (the GPU path without World Structure). They kill the verifier's V1, V2 and V3. No
cheap world tells lava benches from dry craters (V7): 48 worlds of 40 to 300 km gave none, so an order rule holds the pair.

## The order rules

37 lines in `tests/stage_graph.txt`, each `earlier < later | order | reason`: 34 for both orders, 3 for the reference's. They
cover, in short: stress before mountains, substrate before the arc islands, **rock before the relief and before the rivers**,
volcanoes and craters before the sea level and before the erosion that wears them, the sea level before the remap, the remap
before calderas and before the coast hold, the column before what reads it, rain before rivers, rivers before ice, ice before the
hollows are filled and drained, those before maars, waves before the trace, trace before carve, and the volcano rows' own order.

## The invariants

| | Where | Today |
|---|---|---|
| I-5, I-7 | graph, both orders | hold |
| I-8 table order; I-10 no settled land under the sea; no world keeps an uncomputed climate | run, both orders | hold |
| the coast hold is last; I-4 but for the velocity pass | graph, reference | hold |
| I-1, I-3, I-4, I-10 | graph, `tail_causal` | `should_panic` until C-2 |
| I-2; I-3 with the ice and with no pass on | run, `tail_causal` | `should_panic` until C-2 |

**The marked tests were tried against the target order** (`shape.py`, `shape.txt`; scratch, restored): with `tail_causal` in FR-1's
order of §2.3 h and plain versions of its three new stages, all six assertions hold, the unmarked ones stay green, the order rules
hold, no stage is lost, and the reference part of the graph file does not change by a byte (I-9).

## Gates, on `184f00443` (`gates.txt`, `gates.sh`)

| Gate | Output | |
|---|---|---|
| GT-par | `passed 7649 failed 0 ignored 242 binaries 86`, doctests 1/0/2; names against R0: 0 removed, 51 added | HIT |
| GT-coast, six arms | 90 of 90 identical | HIT |
| GT-bench CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235` | HIT |
| GT-bench GPU | `terrain=1cc4d6f53d934736 civ=8e0465ff7dce3852` | HIT |
| GT-world, the literal hash | 420 lines, `cfc29afb...` | **NOT HIT**, explained below |
| GT-world without the new key's text | 420 lines, `a24bdcc1abe33e8a407d939fc283c45db692c86b66c97bfbc7f649da9db7cb7b` (`world_key.txt`) | HIT |
| GT-trace, feature on | `stage_graph` 15 passed; reference worlds 19 of 19 traces and worlds, and 19 of 19 of both **through `tail_causal`** | HIT |
| GT-switch | the app and engine dumps gain `WorldParams.causal_tail: false` and nothing else; without it all four hashes are lane A's | HIT |
| GT-save, io route | 4 passed | HIT |
| GT-layer | 13 passed | HIT |
| Clippy | as configured exit 0; capped 988, the same 5 extra and 8 gone against R0 as C-1 | HIT |
| Peak memory | unchanged, below | HIT |

**GT-world's literal hash moves because the gate also hashes the parameters.** `world_digest.rs` folds `WorldParams`' `Debug` text into one
`params` line per route: those 7 lines differ, the other 413 (every field of the world and of the civilisation) are equal line by line.
`world_key.py` leaves the text `causal_tail: false, ` out of that one fold and gets lane A's hash. **From here on the record to compare
with is `cfc29afb2a500b3360f2786710cf2308ce9acdeeab7e1f6b1af3cb6234d23fc6`** (`world_lines.txt`), and every step that adds a parameter
moves it again.

**Per commit:** the reference worlds before each commit that changes code; GT-bench's CPU digest after items 2 and 3, equal both times
(`percommit.txt`; item 3's line shows the hash that was `HEAD` when it ended, the build is `394814f33`). Items 4 to 10 were benched once, by the
final gates: each bench is a fat-LTO rebuild of eleven minutes.

**The trace record** (`rec.txt`): against C-1's, in all 17 worlds every old row and every world digest is equal and in the same
order. S23's row is S23e's; four S23 rows a world are new, and S20's nine in the two worlds with no pass on. Two worlds are new.

**Peak memory** (`peak.txt`):

| World, MiB, median of 5 [min..max] | Working set before | after | Commit before | after |
|---|---|---|---|---|
| bench, 2 048 wide | 647.4 [647.2..647.7] | 647.8 [647.6..647.9] | 857.0 [854.7..858.5] | 858.5 [858.1..859.4] |
| region 3 200 km, belts | 622.1 [620.5..622.8] | 622.0 [620.6..622.7] | 632.0 [630.1..632.5] | 631.9 [630.1..632.6] |
| planet, belts | 486.9 [485.7..487.8] | 486.7 [485.7..488.0] | 493.0 [491.3..494.4] | 492.6 [491.4..494.7] |

"Before" is C-1's own `coast_detail` binary for the two belt worlds; for the bench world it is item 2's, because C-1's had been built over.

**Mutants** (`mutants.py`, `mutants.txt`): 23, controls green before and after, all killed; and the 19 forms above. Asked for: resistance put back behind the
relief with the graph file regenerated (the order rules), and a pass dropped from the second driver, regenerated (`no_stage_is_lost`)
and on the reference worlds.

**Not run:** GT-save's app route and the progress probes (Godot); GT-lod; timing; GT-trace on the bench and coast worlds at full
size.

## The rock boundary that a rebound does not lift (FR-1 5b), for C-8 and the owner

With `geology_processes` off (the app) a rebound lifts the land and not the bed boundary under it. `contact.py`, `contact.txt`: a
throw-away patch adds up each cell's missed lift; the finished world is then asked which rock it shows with the boundary as stored and with
it lifted. App parameters, 2 048 x 1 311.

| World | Land cells | With two beds | Show another rock | Boundary off by, median / 95 % / most |
|---|---|---|---|---|
| GT-bench's, 800 km | 1 319 304 | 443 567 | **416 (0.032 %)** | 1.3 / 14 / 41 m |
| belts, 3 200 km | 810 266 | 220 886 | **1 287 (0.159 %)** | 2.4 / 30 / 102 m |
| ice, 65 to 85 degrees, 800 km | 810 649 | 434 977 | **734 (0.091 %)** | 1.4 / 8.8 / 46 m |

Nearly always the harder cap (limestone, sandstone) is shown where the shale under it should be. Lifting the boundary as it goes would move
the land through karst and the carve widths: 277, 7 605 and 164 485 cells, by a median of 2 m, 1 mm and 1 mm, but with single cells up to 66,
673 and 43 m. **Those large single changes were not traced to a cause.** The count is near zero, so the wrong rock hardly matters by itself.
*Corrected 2026-12-22 (review of this preparation): this said "the fix is not free", which nothing here shows. No control was run that
moves one cell by a millimetre, and a river that takes the next cell would do as much; C-8 settles it.*

## Where FR-1 is wrong at the code

1. **§2.3 m, "the causal order must list none of" the six C-2 lines.** Three end: `river <- field`, `river <- geology`,
   `flow_discharge <- rainfall`. **`temperature`, `rainfall` and `flow_discharge <- field` stay**, with another meaning: the climate
   before the ice is still read after the land has moved (the trace reads its rain, the water sites its discharge). The stored
   values are clean. C-2 rewords those lines; a graph test (I-3) holds the part that matters.
2. **§2.3 m, the new line.** It is `volcanoes <- rainfall` alone. `field <- flow_discharge` and `geology <- flow_discharge` end, as
   FR-1 predicted.
3. **§3, fault 10:** the update after the carve makes the kept resistance current, but `resistance_field <- field` stays on the list,
   because S20e and S20f read an older one.
4. **The coastal pass: FR-1 is right and `CAUSAL_ORDER_DESIGN.md` §4.2 row 20 is wrong.** Row 20 has it read `flow_discharge`,
   which in the new order is stage 18's: computed before the ice. S19f routes a fresh flow over the surface it is about to cut, and its
   estuaries need that one, since the ice has just moved the drainage. FR-1 §2.3 h and §6 item 6 say so; C-2 calls S19f as it stands.
   The price is one flow accumulation, only with the coastal pass on (off in the app).
5. **§2.2 d, "gates `light_block`, `river_trace` and `river_carve`":** in the reference's order S19e, S19f and S19h sit under
   `carve_rivers` too. The gate is around the whole of S19 there.

## For the C-2 lane

**First:** put `tail_causal` into §2.3 h's order. `shape.py` holds a working draft of the list, of `climate_on_eroded`,
`closing_refresh` and `water_sites`, and of the test tables to fill: `REPLACES`, `REPLACED_IN_CAUSAL` (S19e by S20b, S20c by S19f,
S19h and S20i by the two refreshes), `PLACED`, `ALIASES`, and the plain statements in `stage_graph.txt`. Its bodies are drafts without comments or a measured water rule. Then take
the six `should_panic` marks off, add C-2's order rules, record a causal set of reference worlds in place of
`stage_reference_*_through_the_causal_tail`, and take `C-2` out of `OPEN_STEPS`. The switch goes on last, in its own commit, with
its `PARAMS` row.

**The owner's condition (item 22), that glaciers and ice erosion lie where the climate puts them.** `glacial_kernel_rows` erodes a
cell only where the land stands at or above its latitude's snowline **and** the temperature it is handed is under 0 °C, then cuts the
two flank cells, and the rebound lifts a wide area a little. So "in the right place" depends on whose temperature and whose land.
Measure per world, at 800, 3 200 and 40 075 km, both orders, rock processes on and off:

1. **The ice's own cells:** on the land and the temperature handed to S20b, count the cells that pass both tests; then the cells the
   kernel lowered (field before and after the kernel, **before** the rebound). Lowered cells more than one cell from a passing one
   must be 0.
2. **Against the climate of the land the ice met:** recompute the temperature on exactly the field handed to S20b. It must equal the
   one S20b read, bit for bit (0 cells differ in the causal order). In the reference's order count the difference: S19e worlds read
   the first temperature, of the un-eroded land, and a velocity pass comes between.
3. **The drawn ice** (Ruling JQ item 4) reads the stored climate, which is the closing one: every drawn glacier cell must pass its own
   rule on the returned land and climate (0 off). Then report, with a frame, the share of eroded cells still at or above the
   snowline and under 0 °C there, and the share of drawn glacier the ice eroded. Those two differ by what the ice and the carve
   themselves lowered, so they cannot be zero.
4. **Ice off:** the climate before the ice still runs (Ruling LC item 22) and no cell may change at S20b.

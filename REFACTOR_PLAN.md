# Codebase refactor: the plan of record (R2-0 to R4)

**This is the plan of record for the codebase refactor.** It replaces the step lists in three documents:
`REFACTOR_DESIGN.md` (§2.1, §3's model columns, §8's ranked and execution orders), `REFACTOR_DESIGN_REVIEW.md` (§6, §10)
and `CAUSAL_ORDER_DESIGN.md` (§5). Those three documents stay as the design reasoning. Where one of them disagrees
with this file about order, model, gate or switch policy, this file wins. Where this file disagrees with an owner
ruling, the ruling wins; this file must then be corrected.

**Status lives in `cartalith-native/docs/STATUS.md`, not here.** This file defines steps; a "Merged" line over each table of §3 marks what is in (as of `9cee3fd61`), and `STATUS.md` says how it was checked
(`CLAUDE.md`, "One place holds state").

**Our own standard has replaced the HTML's (Ruling LE, owner, 2026-12-22; step RR-4, 2026-12-28).** The numbers the golden
tests hold are a record of our own results, and the records at the app's settings stand beside them. A step that is meant to
move one writes it again and says so. RR-5 (2026-12-29) took the HTML path out, with the switches that existed only for it.
§2 ends with the gates that lose their meaning there.

**Inputs.** Ruling LC items 1 to 59, Ruling LD and Ruling LE (`LARGE_ITEM_RULINGS.md`). The R0 evidence in
`cartalith-native/docs/evidence/refactor-r0-2026-12-21/`, called **EV** below. `CODEBASE_REFACTOR_PROPOSAL.md` §2
(agent rules), §5 (gates) and §6.2 (models). `CRATE_GRAPH_TARGET.md`. `MISTAKES.md`'s trigger index. The duplicate
audit (`README.md`, ids such as L-05) and its Fable review (`FABLE_REVIEW.md`) in
`cartalith-native/docs/evidence/refactor-dup-audit-2026-12-21/`, called **DUP** below. Where the two disagree, the
review wins (its §4 corrects eight of the audit's readings).
The check of every step of RR, R2, R3 and R4 against today's code (2026-12-23), `refactor-r2-prep-2026-12-23/README.md`, is called
**PREP** below, and its Fable review, `FABLE_REVIEW.md` in the same folder, **PREP-F**. Where those two disagree, PREP-F wins; where
the owner decided otherwise (Ruling LC item 50), the owner wins.

**Where the code facts come from.** Every code fact below was read in the frozen R0 tree `C:/cw/r0` (main
`926d06b9`), read-only, on 2026-12-21, except what cites DUP (read at `c096a431` and `cbbc4b51`) or an R2-0 lane's
evidence. Symbols are named in preference to line numbers. Where a line number is
given, it is R0's and will drift. Counts state the command that produced them.

---

## 0. One-page owner summary

**Phase order.**

1. **R2-0, gate harnesses.** Build the checks every later step must pass. Nothing in the product changes.
2. **T8, the identity split.** `generate_terrain_inner` and `tectonic_substrate` become named stage functions.
   The output is proven identical to R0. `stage_graph.txt` records the order. Fable review 1 follows.
3. **R1.5, fixes and causal order.** It runs in four blocks:
   - A: triage the red GUI probes (FX-12).
   - B: identity fixes, gated on R0 exactly.
   - C: UI and session behaviour (the U+202F separator, regenerate keeps user data, the approved product defects).
   - D: world-moving fixes, in the review's order (wrap fixes, FU-01, FX-10, then causal order C-2 to C-8, with the
     lake, seam and crater fixes of Ruling LC item 18 around C-2).
   **Nothing of 4 and 5 starts before the last world change is live, the proof tool included (owner, Ruling LC item 50).**
4. **RR, re-record every baseline once**, on the fixed tree, after the proof tools P-1 to P-3. Then our own standard replaces
   the comparison with the HTML (RR-4, which needs T1), and the HTML path goes (RR-5; Ruling LE).
5. **R2 families, then R3, then R4.**
   - R2 families are structural; their order stands above the table of §3.5. T5, the split of the Godot layer, goes the safe
     way first; thinning the bodies that earn it is a step of its own at the end (T5-2, Ruling LC item 79).
   - R3 is optimisation.
   - R4 is close-out, including Fable review 3.

**What changes worlds, and what must stay identical.**

- **Generated worlds change only in R1.5 block D.**
  - Wrapped app worlds change at RX-07, RX-08, OG-11b and OG-11c, and with NQ-6 inside C-5. OG-11d changes lake names on them.
  - OG-11b also changes worlds whose ocean misses the edge rows.
  - Parity digests change at FX-10. The JS golden files do not change; Ruling LC item 7, FX-10 answer. FX-10d moved the erosion's last digits with no switch, and on about one planet in seven a river a cell aside for the same seed (Ruling LC item 52).
  - Every app world changes at SW-1 (which switches C-2 with LC-31, C-5 and C-6b on), at C-7, and once at SW-3 (the sediment cover of C-10, with C-8's two switches and C-9's); every whole-world map at SW-2 (LC-32 with OG-11b and OG-11c). C-5's dome cap moves worlds with no switch. C-4 (on since 2026-12-26) changes every app world that draws a mountain belt and has land outside it; Classic worlds and small maps that lie wholly in a belt stand. C-7 (on since 2026-12-27, Ruling LC item 60) changes every app world that has a volcano under 10 000 years, Classic ones too. The switch-on of 2026-12-27 (C-11, C-12, C-13, the lava course; Ruling LC items 67 to 71) changes every app world with a volcano over the limit or a sea deeper than Earth's, and towns at living craters; an ordinary map without a high volcano keeps every bit.
  - Re-populate changes at C-8, which is RX-04 and went on with C-10 in SW-3: civilisation reads the rock column. A saved civilisation itself is kept (Ruling LC item 7, Q-3).
- **Everything else is identity:**
  - every R2-0, T8 and R2 step;
  - the block-B fixes;
  - the block-C UI steps for worlds. Their frames move only in the probes they name.
- **Drawn or exported output that moves with no world change:** LC-46 (the look: colours, sea and fine relief of saved maps too), FU-01 (wrapped render samples, last bits), OG-11a (atlas
  channels, the paint mask and the water-edge band at forced and maar lakes), S-04 (dock thumbnails of river towns), LC-24a
  and LC-25 (thumbnails and the City Viewer).
- **The goldens did not move before RR-4** (Ruling LE); since then they are our own record. Guaranteed by `DECISIONS.md` §7p and the CAUSAL_ORDER_DESIGN invariant I-9.
- **Saves.** A world in an old save opens unchanged, because saves store the heightmap and substrate
  (`SAVEFILE_COMPAT.md`). Regenerating an old save gives the fixed world, under Ruling LC item 1, which cites Ruling LA (ar).

**Generation time (estimate, PC only, Ruling LC item 6).**

| Source | Effect |
|---|---|
| The causal re-order (`CAUSAL_ORDER_DESIGN.md` §1.3) | About ±2 % on a default app world. It runs three weather passes today and three in the target. A world with the ice off runs one more than today (Ruling LC item 22); the design estimates about 7 %, not measured. |
| R0 reference | 6 700 ms in total, of which Climate is 929 ms (EV `baseline/4_stage_timing_table.md`). |
| FX-10's libm switch | Not measured. |
| The Q-9 relief lane (C-4) | Not measured. |
| C-8's lithology change, C-10's cover and C-9 (SW-3) | Not timed alone. The tree before OG-11d against SW-1's order, five alternating runs of two on a PC that was also working: 800 km 9 409 to 9 368 ms (ratio of medians 0.996, of minima 1.036), a planet 8 765 to 8 654 ms (0.987, 1.026), all parts together. Within OG-7's 10 % by the clock; read it as rough (`refactor-r1.5-merge11-2026-12-23/README.md`). |
| R2 | Must not move time. |

- **Limit:** the owner accepted up to 10 % for the closing refresh (Ruling LC item 7, Q-2).
- **Stop rule:** any step whose TOTAL median goes over R0's recorded maximum of 6 754.9 ms by more than that 10 % stops and reports.

**Models (`CODEBASE_REFACTOR_PROPOSAL.md` §6.2, with Ruling LC item 10's order).**

| Work | Builder | Verifier |
|---|---|---|
| A pure move that P-1's script proves (T1, T2-a, T2-c, T2-d, T3-a to T3-d, T7), and harness plumbing | Sonnet high | Sonnet high (R2: Opus high where §3.5 says so) |
| Cores: T8, G0-b, G0-c, G0-d, G0-e2; **in R2 P-1, T4, every step of T5 and every step that is not a pure move** | Opus high | Opus high |
| The causal-order core steps C-2, C-4, C-5 and C-7, and the C-8 design read | Opus xhigh | Opus high |
| FX-12 triage | Opus high (review §6) | — |
| A family that fails its gate twice | Escalates to Opus xhigh | — |

**R2's builders** (owner, 2026-12-23, in chat: "no need to fire up opus for simple tasks"; not a ruling): a step that only moves code and is proved by P-1's script has a Sonnet builder. P-1, T4, T5-a to T5-e and T5-2 and every step that is not a pure move have an Opus builder. The verifier column of §3.5 is as it stood: a Sonnet verifier for a move is the owner's to say.

**Fable reviews (FABLE-ALLOWED, refactor, Fable high, never on Ultracode).**

| Review | When | What it checks |
|---|---|---|
| FR-1 | After T8 | The stage split and graph that every causal step builds on |
| FR-2 | After T3 | The R2 midpoint: the render crate exists, the civ driver is out |
| FR-3 | At R4 | The whole |

**Owner gates inside the plan.**

- Product defects found by FX-12 (OG-1, answered: Ruling LC item 17).
- The near-duplicates (OG-11, answered: item 18).
- The before and after frames of every change that moves a world or a frame (OG-10, item 13).
- CO-1's frames before CO-2 is built (OG-2).
- CO-4's calibration sheet before any crater constant is pinned (OG-3, answered: item 20).
- Each Fable review (OG-4).
- A ruled bar that fails, a zip advisory with no patch, or the 10 % time limit (OG-5 to OG-7).
- RX-06's measurement (OG-8).
- A `_simplify_keep` difference (OG-9).
- The owner's go before each phase starts (memory: refactor planning order).

**Not in this plan.**

- The parked rows: the CB-8 moat, lake loss under causal belts, CB-T and BR-6. One part of `breach_belt_pits` is no longer
  parked: its seam and ocean rule (OG-11c, Ruling LC item 18).
- A Rust GUI.
- Work on the globe (Ruling LD) and spherical plates (Ruling IV): designed with world-scale terrain, after the refactor closes.
- Zoom tiles (Ruling LF), also after it. **But read `cartalith-native/docs/evidence/world-scale-preanalysis-2026-12-27/README.md`, its part on R2 and R3,
  before the brief of X1, T3-c, T5, R3-1, R3-2 or R3-3 is written.** Above all: X1 must not delete the tile kernels that have no
  shipping caller (`tile_erode`, `tile_flow`, `stream_power_kernel_pinned_refreshed`, `stream_power_kernel_rock_refreshed`,
  `tile_channel_thresh`, `cartalith_engine::elevation`, `zr0_refine.rs`). The new step it proposes, splitting
  `generate_terrain_inner` into a head and a tail, is T2-f in §3.5 (owner, 2026-12-27).
- Device timing, until the owner says (Ruling LC item 6).

---

## 1. Decisions this plan makes that the three documents do not

**D-1. Identity before world-movers inside R1.5.**
- The R0 numbers are pass values only until the first commit that moves a world. Those numbers are:
  - the 90 coast digests (EV `baseline/3_coast_digest_table.md`);
  - the CPU world digest `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235 settlements=43 ways=60`;
  - the lod digest-of-digests `4a97a55f7595ebf8` (EV `baseline_gui/README.md`).
- So every identity item (blocks A, B, C) runs first and is gated on R0 exactly.
- From block D on, each world-mover records its own before and after:
  - in its own evidence folder;
  - "before" is the parent commit;
  - every later step's gate is the newest recorded value.
- Source: `MISTAKES.md`, "change generated output" and "write a digest that answers".

**D-2. Switch policy, one test per item.**
- **Ruling LE (2026-12-22):** these switches are temporary. They let the owner compare before and after, and they go at RR-5. *Done 2026-12-29: the rest of D-2 is history. No switch is made any more to keep an old result (`PARITY_TESTING.md`).*
- Ruling LC item 1 makes every R1.5 fix default behaviour, with no switch.
- Ruling LC item 2 allows a switch only where a realism fix would move a JS golden.
- **A switch therefore exists only where `WorldParams::defaults` runs the changed code.** That is the parity path the JS goldens are captured on.
- Every such switch is:
  - off in `WorldParams::defaults`;
  - on in `params::defaults` (the app boundary);
  - listed in `NOT_OFFERED` (internal, Ruling IB);
  - **not** listed in `LOADS_WHEN_ABSENT`.
- The last point matters. Its source is `params::apply_saved_state` and the doc on `LOADS_WHEN_ABSENT`:
  - `apply_saved_state` first writes every `LOADS_WHEN_ABSENT` row, then the save's own keys.
  - A key in that list that the save lacks therefore loads with the row's value (off for generation rules). Its doc says *"a regenerate from the save's parameters must reproduce that world"* (the Ruling EV convention).
  - A key **not** in the list keeps the value already in the live table (`lib.rs`'s `apply_saved_state(&mut self.params, …)`). For a hidden switch no surface can change, that value is `params::defaults`'s: on.
  - **Corrected 2026-12-22 (review of the C-2 preparation, its point 6): that last step is not enough.** The live table is
    never reset when a project opens, so one save holding an explicit `false` switches the fix off for every later
    project and new world until a restart. Therefore, for every switch of this kind:
    1. the commit that adds it, off, adds the struct field only and **no `PARAMS` row** (a row would write `false` into
       every project saved meanwhile). C-7's row may not exist before the owner's yes at OG-2;
    2. before the first switch-on, `apply_saved_state` ends by setting every key of `R15_FIXES` to its app default,
       whatever the save says, with a test (a save with `false`, then one without the key, then a new world: all on);
    3. the switch-on commit adds default, row, `NOT_OFFERED`, `EXCLUDED`, `JS_PATHS` and `R15_FIXES` together;
    4. a rollback removes the row with the switch.
  - So leaving the new switches out of the list makes an old save regenerate with the fix. That is Ruling LC item 1, citing LA (ar): *"Saved worlds regenerate with the fix"*.
  - This is a deliberate exception to the EV convention for R1.5's fixes only (`DECISIONS.md` §7p, amendment of 2026-12-21; Ruling LC item 12), and each switch-on commit's §7p line says so.
- Tests that each switch-on must extend:
  - `tests/params_mapping.rs::exactly_the_ruled_divergences_ship_at_the_app_boundary`;
  - the switch dump (GT-switch).
- `every_absent_row_is_a_parameter_and_applies_exactly` must stay unchanged; no row is added.
- Items that need a switch under this test:

| Item | Switch | Why it is reachable from `WorldParams::defaults` |
|---|---|---|
| C-2 | `gen.causal_tail` | The tail runs on the parity path in reference order (S19h) |
| LC-31 | None of its own: it acts only in the causal order, behind `gen.causal_tail`. The carve and the breach have a rule for each order and their driver tells them which (`stages::Causal`) | The parity path runs the reference order, whose carve and breach are unchanged |
| LC-32 | `gen.seam_fit` (`WorldParams::seam_fit`), read on planets only | JS goldens run whole planets through these passes: with the switch on in `WorldParams::defaults` 12 of them turn red |
| OG-11b, OG-11c | `gen.seam_fit` on a planet, `gen.largest_sea_open` on a region | Both go on together with LC-32, in SW-2 |
| C-8 | `rebound_lifts_beds` and `civ.rock_column` | The parity path has no rock column, so no golden can move. They have a switch because they move app worlds; SW-3 switched them on with C-10 |
| C-10 | `geology_cover`, a struct field | As C-8 |
| C-9 | `collapse_below_sea`, a struct field | A caldera's floor under the sea is a bay or a lake only where the switch is on; the golden worlds run calderas at defaults. No D-2 row listed it before SW-3 |
| C-4 | `relief_reads_rock`, a struct field until its switch-on, since then `gen.relief_reads_rock`. It stays inside `orogen_relief_stage`'s `cb8` branch (`Some` only under `tect.belt_causal`, an app switch: the call site filters `cb8` on `p.tect.belt_causal`). It has a switch because it moves app worlds; it never reaches the `cb8 = None` path, which the parity defaults run | Proven either way by GT-gold and the parity digests not moving |
| C-5 | `volc.age_weathering` | Volcano stamps run at defaults |
| C-6 | `crater.own_age`: own age and setting, the corrected starting depth, and `crater.age` as the wear speed, all behind this one switch (Ruling LC item 20). A stored `crater.age` of 0 then means the slowest wear, never no wear | Crater stamps run at defaults |
| C-7 | `volc.young_after_ice`, a struct field until its switch-on, since then a row and the eleventh key of `R15_FIXES` | Same as C-5 |
| C-11, C-12, C-13, the lava course | `volc.height_limit`, `civ.crater_keep_out`, `gen.sea_floor_earth`, `volc.lava_course`: struct fields until their switch-on, since then rows and the twelfth to fifteenth key of `R15_FIXES`. The lava of the styles is `TerrainAppearance::lava_style`, an appearance field: 1 in every look, 0 in `js_reference()` | C-11 and the course as C-5; C-12: the reference asks no volcano where a town may stand; C-13: the reference's sea floor has no metres |

- Checked at step time, with no switch if the test fails:
  - RX-07 and RX-08: **settled, no switch.** JS goldens do run wrapped worlds, but by direct call, so the wrap is an argument and every golden passes `false` (`refactor-r1.5-seam-2026-12-22/README.md`). The mudflats' line needs none either: no golden and no reference world runs that pass on a planet;
  - CO-10's `level_land` mask: a switch only if `level_land` runs at defaults;
  - FX-10 (owner-accepted; the golden files do not move);
  - FU-01 (render only);
  - OG-11a and OG-11d: forced lakes and lake names are outside the JS goldens (L-05 and L-13), so none is expected;
  - RX-05: **settled, no switch.** It acts only with the belt on and `stream.uplift` above 0, which is 0 in both defaults. A saved project with
    Uplift above 0 regenerates to other land. AK-1 changes a key and no land.

**D-3. Pinned bars at a switch-on commit.**
- These move when a switch turns on:
  - `fh_r2_baseline`'s and `g1_baseline`'s hashes;
  - the ruled bars that read the final field: Rulings CO (flank lakes), CU (belt hollows), CX and DJ (volcano bars, crater lakes, maar and dome counts), IH (coast, hypsometry), KQ (c) (frozen land), the CB bars, and lake counts (`CAUSAL_ORDER_DESIGN.md` §5, gate table).
- The switch-on commit re-pins them, with `RE-BASELINED` comments and one `DECISIONS.md` §7p line.
- **A ruled bar that fails its threshold is not re-pinned.** The lane stops and reports HIT or NOT HIT (OG-5).

**D-4. Behaviour changes leave R2.**
- Ruling LC item 1 says a structural R2 step never changes behaviour. So every class-2 difference the design left inside an R2 step is settled in R1.5 first, and the R2 move then becomes identity:
  - FU-01 (`bil_c`) is settled in R1.5 by adopting `cartalith_terrain::bil_c` (X-08, Ruling LC item 18). The design review found that this is not identity, and Fable that the two wrap forms differ on every wrapped sample. A patch that kept `rem_euclid` would leave two different functions, so X1 could not merge them.
  - The thousands separator (Q-4, U+202F) becomes FX-13 in R1.5, with S-02's three helper forms.
  - The menu walkers (S-03), the town thumbnail's fit (S-04) and the sRGB threshold (S-05) are near-duplicates, so they are block-C rows and S1 does not carry them.
  - FU-02's sRGB threshold, FU-03's `plates_for_km`, FU-04's `overlay_adjust` and `_simplify_keep` get their equality proofs in R1.5 (FX-15). FU-02's answer is ruled (0.04045, S-05). A difference in FU-03 or FU-04 is settled there by Ruling LC item 7's Q-7 answer; one in `_simplify_keep` is OG-9.

**D-5. Fable review 1 moves from after X1 to after T8.**
- §6.2 places FR-1 "after the first R2 family". Ruling LC item 10 made T8 the first structural family.
- The causal-order steps all build on T8, so T8 is the review that pays.
- The owner was not asked (NQ-3); the default, after T8, stands (Ruling LC item 12).

**D-6. Verifier of C-2.**
- `CAUSAL_ORDER_DESIGN.md` §5 names Sonnet high. C-2 is a core step, so its verifier is Opus high (§6.2; the brief).

**D-7. `gen_watch` stays in the cdylib.**
- On a device the logcat tag is the module path of the `log!` call site. The owner greps `cartalith_godot` (`gen_watch::begin`/`mark` log through `log::info!(target: TARGET, …)` in `gen_watch.rs`).
- So no `log!` call leaves `cartalith_godot::gen_watch`.
- Moved code that marks progress takes a hook instead (T2-b). Two `log!` calls outside `gen_watch` would move with their code
  (`log::info!` in `bank_site`, `log::warn!` in `urban_bridge`'s `log_slow_town`); they take a hook too.

**D-8. One commit per verified step.**
- Explicit paths only.
- Rollback is `git revert <sha>` of that commit. A switch-on rolls back by reverting its one-line commit.
- No `stash`, `reset --hard` or force push. These are refused by `.claude/hooks/guard.py`.

**D-9. What may merge (Ruling LC items 15, 16 and 18).**
- An R2 step merges only rows DUP classes TRUE. A NEAR row merges only where item 18 says so, in R1.5.
- `compute_civilisation` keeps all three `consolidate` calls, and both the placement pass and the additive network pass.
  T2-c, T2-d, T7 and X1 say so in their briefs and carry DUP's O-01 code fact, so that no mover re-derives the merge.
- The other 16 NEAR rows stay (L-14, L-18, L-19, L-20, X-09, X-10, X-11, F-06, F-11, M-02, M-03, M-04, M-06, N-05, D-01,
  O-04), each with a comment saying why. X1 writes those comments, and one on each SEPARATE pair whose code does not
  yet say so (item 16). F-11's comment names `DECISIONS.md` §7o, not §7f (`FABLE_REVIEW.md` §4 item 6).

---

## 2. Gates: the exact commands

All commands run from `cartalith-native/` on the PC. `<run>` is the step's evidence folder under
`cartalith-native/docs/evidence/refactor-<step>-<date>/`. A gate passes when its output equals the reference
named. Until RR, the reference is R0 (EV) or the newest block-D record under D-1. From RR on, it is the RR record: `cartalith-native/docs/evidence/refactor-rr-2026-12-28/records/`, run and compared by `python -I tools/rr_gates.py <run> <gate>...` (GT-frame's is RR-2's).

| Id | Gate | Command | Pass |
|---|---|---|---|
| GT-par | workspace tests | `python -I tools/par_test.py --out <run>/par_logs`, and `cargo test --workspace --no-fail-fast -- --list > <run>/names.txt` | R0: `passed 7608 failed 0 ignored 232 binaries 81` (EV `baseline/README.md` §1); the third go-live tree (`602401a29`): `passed 7888 failed 0 ignored 258 binaries 90`; `391a68b49`, by plain `cargo test`: 7950 passed, 0 failed, 259 ignored; C-7's switch-on (branch `r1.5-c7-on`): 7968 passed, 0 failed, 259 ignored, 92 binaries; the volcano and sea switch-on (branch `r1.5-volcano-groups`, with the softer relief in it): **8061 passed, 0 failed, 259 ignored, 92 binaries**; after the test consolidation, with that switch-on and its crater mend in it (2026-12-28): **7711 passed, 0 failed, 257 ignored, 61 binaries**, without doctests (`refactor-r1.5-test-consolidation-2026-12-28/ledger.tsv` is the rename list from `8ecf7d2c0`); **since RR-4: 7,490 passed, 0 failed, 259 ignored, 62 binaries** (310 tests of one shape are 81; `refactor-rr4-2026-12-28/ledger.tsv`). Names are diffed by test name against `baseline/1b_test_names_by_binary.tsv`, not by total. In R2 a name may change binary, never disappear. New tests only add. **Exact names, plus the step's written rename list** (P-1): a test's name holds its module path, so moving tests into another module renames them. **RR-1 (2026-12-28): `passed 7712 failed 0 ignored 259 binaries 61`, doc tests 1 / 0 / 2; 7971 names listed, 259 ignored (`refactor-rr-2026-12-28/records/`).** |
| GT-gold | JS goldens | inside GT-par; `baseline/2_golden_tests.tsv` lists R0's 619; `refactor-rr4-2026-12-28/sorting.tsv` says what each is now | 618 passed and 1 ignored until RR-4. Since then: every golden and both records at the app's settings pass (`records/gold.txt`) |
| GT-coast | 107 coast digests | `COAST_ARMS="b1;c9;w1;k1;f1;c0;app" COAST_WORLDS="region800,region3200,world40k" cargo test --release -p cartalith-godot --test coast_detail -- --ignored --nocapture --test-threads 1` | equal to `refactor-r1.5-merge10-2026-12-23/coast_digests.txt` (since SW-3, which moved all 90; SW-2 moved the 30 of `world40k`, SW-1 all 90). With the four keys of SW-3 off they equal FX-10d's joined record, `refactor-r1.5-fx10d-2026-12-23/joined/coast_digests.txt` (38 of 90 moved against SW-2's). **FX-10d moved values with no switch, so the older tables (the seam check's and R0's) are not reached by any switch any more.** `-p` follows the test when T1 moves it **RR-1: the same 90 again. The harness holds `relief_reads_rock`, `young_after_ice`, `height_limit`, `lava_course` and `sea_floor_earth` off in every arm, so it does not see them.** Since 2026-12-29 the arm `app` has the five on: 17 more digests, 15 by the command here and 2 by a second run of it with `COAST_ARMS=app COAST_WORLDS=region200 COAST_SEEDS=6,31` (`refactor-r2-gaps-2026-12-29/`). |
| GT-bench | stage bench digest and timing | `SNAP_REPS=5 cargo test --release -p cartalith-godot --lib device_stage_bench -- --ignored --nocapture --test-threads 1`; GPU arm with `SNAP_GPU=1 SNAP_REPS=2`; planet with `SNAP_WORLD=1` | since the volcano and sea switch-on with the crater mend of 2026-12-28 (`refactor-r1.5-volcano-golive-2026-12-27/README.md`, section 7): CPU `terrain=24528f73409c9c9e civ=ff9e8355f4956a62`, 45 towns, 64 ways; GPU (this PC only) `terrain=9c1bd25fc52c3dd4 civ=107303fa4112b4af`, 46 and 59; planet `terrain=94f1d385f5e84499 civ=d2e3de4f7ce48f94`, 49 and 73. With its four switches off they are C-7's (`refactor-r1.5-c7-on-2026-12-27/README.md`, section 3): CPU `terrain=14dcc0aee843d283 civ=45f30fd714504dc8`, 46 towns, 67 ways; GPU (this PC only) `terrain=fa89a9136fcc1ab4 civ=babf422fb7e0c631`, 45 and 61; planet `terrain=0365cfb0ff33d1c1 civ=bc358b9650623306`, 49 and 73. With `volc.young_after_ice` off they are SW-3's (`refactor-r1.5-merge10-2026-12-23/README.md`, section 2): CPU `terrain=3656d9253a701518 civ=0d494bae12c38067`, GPU `terrain=92263429a11864e6 civ=28e238d7b30d1603`, planet `terrain=a0e150a7df257a30 civ=009441c1bdcc4e8b`, the same counts. With SW-3's four off as well the binary of that day gave FX-10d's joined values (CPU `terrain=497ed02ddc9fcb5f civ=6d83c248aadf3130`, 45 and 65). **R0's `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235` is no longer reached by switches off:** FX-10d moved the erosion's last digits with no switch. Timing: median [min..max] reported against `baseline/4_stage_timing_table.md` **RR-1: CPU, GPU and planet as given above; timings in `refactor-rr-2026-12-28/README.md`.** |
| GT-base | M0 and G1 hashes | `cargo test -p cartalith-godot --lib fh_r2_baseline -j 2 -- --ignored --nocapture`; `cargo test -p cartalith-godot --lib g1_baseline -j 2 -- --ignored --nocapture --test-threads 1` | 7 and 5 pass. The printed `G1`, `EA row`, `G1CMP` and `IA` lines are diffed against `baseline/5_g1_baseline.log` until SW-1; since then against the values in the code (`AT_CURRENT`, `G1_0`, the `ea0` lines); SW-3 re-pinned them (12 pass: 7 and 5), C-7's switch-on 14 of the 20 worlds, and the volcano and sea switch-on 14 (`g1`) and 11 (`fh_r2`) **RR-1: 2585 value lines, compared in any order (`records/base.txt`).** |
| GT-switch | switch dump | `cargo test -p cartalith-godot --test switch_dump -- --ignored --nocapture --test-threads 1` (lands at G0-a) | the four sha256 in `baseline/6_dump_sha256.txt` (app `99490df0…`, engine `5ec467e2…`, not-offered `6e52791f…`, table `99df3498…`); in block D, only the step's own new key differs. Since the volcano and sea switch-on (2026-12-27) the four dumps are R0's plus the fifteen keys of `R15_FIXES` (`true` in the app, `false` in the engine; in the table and the hidden list too) **RR-1: the same, and the whole dumps are `records/switch.txt`.** |
| GT-world | per-field world digest | `cargo test --release -p cartalith-godot --lib world_digest::world_digest -- --exact --ignored --nocapture --test-threads 1` (G0-b; a `#[cfg(test)]` lib module, since `cartalith-godot` is cdylib-only and a `tests/` file cannot link it) | one digest per field of the world and of `CivData`, by four routes (fresh generate, keep path, project-open, post-generation ops), **compared by line name, not by one hash:** every recorded line present and equal, every extra line the step's own key. **1 960 lines, 280 a route, since the volcano and sea switch-on**: `refactor-r1.5-volcano-golive-2026-12-27/world_lines.txt` (five new lines a route: its four switches and the record of the settled sea floor; 221 of C-7's 1 925 moved). Before it `refactor-r1.5-c7-on-2026-12-27/world_lines.txt` (1 925, 275 a route; one new line a route, the switch itself, and 172 of C-4's 1 918 moved: the height and what is read from it; with the switch off all 1 918 stand). Comparator: `refactor-r1.5-c2-2026-12-22/world_cmp.py`. Take only lines that match `^WDIG\|`, after stripping `\r`: `^WDIG` alone also takes seven `WDIG_COUNT` lines **RR-1: the same 1 960 lines (`records/world.txt`).** |
| GT-trace | stage trace, two commands | (1) `cargo test -p cartalith-engine --features stage-trace --test stage_graph`; (2) `cargo test --release -p cartalith-engine --features stage-trace --test stage_reference -- --ignored`, which runs the recorded worlds through the generator. The first alone reads text and generates only three small worlds (T8-c; `generate_terrain_inner` and `tectonic_substrate` are both in `cartalith-engine/src/lib.rs`) | (1) stage list, reads, writes and order rules equal to `stage_graph.txt`, with **50 order rules for the reference order and 87 for the causal one** (`stage_graph.rs::RULES`) and no stale edge left open for a step (`OPEN_STEPS` is empty since C-7's switch-on). Under switches off, the list equals R0's (I-9). (2) every trace and every world digest equal to `tests/fixtures/stage_reference.txt` (19 worlds) and `stage_reference_causal.txt` (8 worlds in the causal order). Both are `#[ignore]`d, so a plain `cargo test` does not see them; five of the LC-31 check's mutants are caught by the second alone |
| GT-save | save re-save | `cargo test -p cartalith-godot --test resave_gate -- --nocapture` (the io route), **plus the app route until T4**: run `_resavefix_probe` windowed, then `RESAVE_APP_OUT=<dir> cargo test -p cartalith-godot --test resave_gate -- --ignored` (`refactor-r2-0-2026-12-21/lane-c/README.md`; the io route cannot see `project_bridge.rs`'s save documents) (G0-d; `-p cartalith-app` from T4) | every member of every fixture re-saves with equal decompressed bytes and an equal compression method; compressed bytes are also equal while no codec crate changed. The params member may differ by exactly the step's own new switch key, as GT-switch does (`save_state` writes every `PARAMS` row). **The gate does not implement that clause** (lane C, limit 2): the first step that adds a key goes red until it has checked by hand that its key is the only difference and re-recorded with `RESAVE_GATE_RECORD=1`, or has given the gate an allowed-key argument **RR-1: both routes green, no record moved.** |
| GT-func | `#[func]` return shapes | `python -I tools/run_probe.py func_shape desktop --proj <project copy> --out-root <run>`, over `_func_shape_probe.tscn` and its list `_func_shape_list.txt`. The FX-12 repairs added the `func_shape` entry to `PROBES`; the comparator is lane C's `tools/compare_shapes.py` | equal to G0-k's record. **The list holds 942 of 943 `#[func]`s, 271 of them called;** `PopoutClose.hold` is on a class the probe's `CLASSES` does not name. A moved `#[func]` outside the called set needs its own check. X1's 11 deletions remove 11 rows; 4 of the 11 are called **RR-1: `refactor-rr-2026-12-28/records/func_shape.tsv`, 542 lines (534 since X1); the list has 944 rows, 271 called (933 and 267 since X1) for 945 `#[func]`s, `PopoutClose.hold` outside. This replaces G0-k's record.** |
| GT-has | `_has`/`#[func]` join | `sh tools/has_func_join.sh` (G0-e1): `grep -rhoE '_has\("[a-z_0-9]+"\)' godot-project --include=*.gd`, against the `fn` names within 3 lines after each `#[func` in `crates/cartalith-godot/src` plus every `rename = x`, by `comm -23` (EV `has_guard_join.md`) | the 8 known `_host_has` false positives and nothing else (12 before LC-42 removed four guards) **RR-1: the 8, from 731 guards and 975 functions (964 since X1).** |
| GT-lod | lod tile digest | `TILE_REPS=7 TILE_DIGESTS=<run>/lod.txt cargo test --release -p cartalith-render --lib lod_tile_bench -- --ignored --nocapture --test-threads 1`, three processes | digest-of-digests **`4b3500e86d805ddb`** over 324 tiles since R2 T3-0's first commit (2026-12-28), which added the tiles on both sides of a planet's seam: until then the digest did not see `TileFields::new` forget the world wrap (X1's check). Tests only; the 288 tiles of before are equal one by one (`refactor-r2-t3-0-2026-12-28/seam.txt`). Before it `cc9cbd4d43d24963`, the same day, when its tiles gained the grid raster of the local-contrast band, delta fans and a young-volcano world seen on an acid lake and a delta (test only, three processes, `refactor-p2-p3-2026-12-28/`); before it `63f56503fe5b8124`, the same day, when they took the app's set-up (session NPR, valley-shaded height, a painted river); before that `2d44bfec8c8e10c4` since the volcano and sea switch-on (`refactor-r1.5-volcano-golive-2026-12-27/`, section 2; 72 of 144 tiles, all of the 800 km world's; three processes); `10126c6758f89c33` since steep snow keeps its form (8 of 144 tiles; with `snow_form` 0 the value before; three processes, `refactor-r1.5-soft-relief-mend-2026-12-27/`); `26ba9baab98ad9c5` since the softer relief (Ruling LC item 65, `refactor-r1.5-soft-relief-on-2026-12-27/`); `47646743df22f7b0` since C-7's switch-on; `4207cf25c14503fc`, 130 of 144 tiles, before it (SW-3 and FX-10d; `refactor-r1.5-merge10-2026-12-23/`). It was read in one process; three processes are owed. `-p` becomes `cartalith-render` at T3-c **RR-1: `cc9cbd4d43d24963` in three processes, twice; its record was renewed at T3-0.** |
| GT-export | export digests | `cargo test --release -p cartalith-render --lib export_digest -- --ignored --nocapture --test-threads 1` (G0-g; in `cartalith-render` since T3-d) | PNG, TIFF, JPEG, PDF and the tile manifest, three worlds, one digest-of-digests each: **`f6dac009c2e44602`** over 15 artifacts (the gate world), **`0ef0dc37d036bde2`** over 15 (`young/`, the young-volcano world, seed 1: a young cone, lava and an acid-tinted crater lake, asserted by the test) and **`fb343df8d21a5e29`** over 2 (`planet/`, the wrapped case). Drawn as the app exports: session NPR, the live lake rule, painted river, delta fans, valley shading, volcano colours (`refactor-p2-p3-2026-12-28/`, "After the recheck"). The composition is a copy of `export_render_with`'s, not a call: T3-0 cut its parts out and left the method, so a step that touches it still owes the live exports of T3-0's row (`refactor-r2-t3-0-2026-12-28/tools/live.sh`). Before the delta run was added, `b068ddb301d8e8a7` and `aff8e4ee53fe0682`; before the check, `b3f946c6e31d7eb8` and `7ce07033861fa30c`; before P-2, `82f074e56500130f` over 12 (softer relief, Ruling LC item 65; SW-3 `5b3b227ee250afb5`; LC-46 `f2b53354744fe1e3`), with bare `build_water_bodies` (L-08) **RR-1: the same three, twice.** |
| GT-info | info-tile digest | `cargo test --release -p cartalith-render --lib info_tile_digest -- --ignored --nocapture --test-threads 1` (G0-h; in `cartalith-render` since T3-c) | two worlds: **`6a1dcb2133c099f2`** over 96 tiles (the gate world, unchanged by P-2; since the softer relief, Ruling LC item 65; SW-3 gave `6744e633f182a2f8`; LC-46 gave `dd24cce54575b57a`) and **`48d99273bbd7034f`** (seed 1; `f98fd61616075ed9` on P-2's first seed) over 96 tiles (`young/`, GT-export's young-volcano world, the tiles on its young cone) **RR-1: the same two, twice.** |
| GT-frame | GUI frame gate (review §5a) | `python -I tools/frame_gate.py --ref <ref> --run <run> --masks <masks>` over `tools/run_probe.py <probe> <form> --proj <project copy> --out-root <run>` runs (both required, and `--target <cargo target directory>` when that is not `<src>/target`; lock `C:/cw/.win_lock`, scratch APPDATA). Reference: `C:/cw/rr_ref/gui2` (RR-2, on `f057cf090`); masks: `refactor-rr-2026-12-28/gui/masks/` | (1) **byte**: `viewerframe`'s five frames and `declutter`'s `*_export_*` frames hash for hash, plus GT-lod and GT-export. (2) **masked**: shell frames with the mask from G0-f2, zero tolerance outside it. **One exception, ROUNDING (Ruling LC item 43):** a frame whose only differences are 1 of 255, in at most 24 pixels, in runs one pixel wide (no differing pixel touches one in the column beside it, not even at a corner), is printed as `ROUNDING` with its places and does not fail; everything else fails (`rounding_places`; not for byte frames). **INFO cells:** the cells named, each with its reason, in the mask folder's `info_cells.json` (`frame_gate.py`'s own `INFO_CELLS` only for a mask folder without one) have their pixels reported and never failed (check lines, sizes and missing frames still do). When a step touches the GDScript shell, their `--diff-out` images go to the owner. A cell leaves the list only with 0 leaks in at least 4 held-out runs. (3) **excluded**: `x4` frames, `townpins` phone, `newproj`; their numeric check lines gate. (4) **check lines** per probe and form: the set of `FAIL` lines equals the reference, no `OK` line disappears, measured numbers normalised. `newworld_sync` gates since 2026-12-28 (`[tag]` check lines are read; no probe is skipped by name); RR-2 records new references for every repaired probe. **Saves:** a `.ctl` a probe writes is compared by GT-save's rule (members, order, method, size, CRC-32, stored bytes; never the zip's clock), and the count is printed. **The reference is RR-2's** (recorded 2026-12-28 on `f057cf090`, after the last world change; R0's frames do not apply since SW-1). Its frames are outside git, pinned by `refactor-rr-2026-12-28/gui/manifest.sha256` (`gui_ref.py verify`); a run is made with `make_copy.sh` and `record.sh` from that folder, whose `README.md` has the commands. A step runs against it and no longer records its parent first, while the parent's world and texts are still RR-2's. Each run keeps the hash of the `.dll` it loaded (`run_probe.py` records it as `dll_sha256`). **For a step that changes Rust add `--rust-step`** (P-3): a cell fails when either run names no library, the library changed during a run, or both name the same one. A different hash proves nothing by itself: `run_probe.py` refuses a library older than its source, and one of another tree (it must be byte for byte the build in `--target`, whose `cartalith_godot.d` lists only files under `--src`), records the tree, commit and dirty count, and exits 0 only for a PASS. Cost and reach: 40 cells, about 55 minutes of window time a full pass, one lock a cell. Every cell gates its check lines; **18 of the 23 with frames gate their pixels**; `ctxphone`, `regenflow` x3 and `regenflow_shots` report only, each with its cause (`gui/README.md`). A step that changes a screen of those runs that probe on its parent and on itself and looks at the difference. Never record into a reference folder that exists: another lane may be gating against it |
| GT-lint | clippy | `cargo clippy --workspace --all-targets --keep-going -- --cap-lints warn`, de-duplicated as EV `baseline/README.md` §7 | no new finding against the committed list `cartalith-native/tools/clippy_list.tsv` (counted by lint and message): the list is exact, so a finding fewer is red as well until the step writes it anew: add `--message-format=json` to the command and give its output to `move_check lint <json> --against ../clippy_list.tsv`. `--write` refuses what is new unless `--new` names it (rules below). P-2 removed five findings of the gate files (a `type_complexity` in `tests/layering.rs`; `i32` to `i32` casts in `export_digest.rs` x2, `info_tile_digest.rs` and `lod_tile_bench.rs`), and RR-1 wrote the list again on `74e6ea24d`: **1,050 findings, 171 different** (1,048 and 169 since X1). R0's `7_clippy_capped.json` (991) is untracked and no longer used. After FX-01, `cargo clippy --workspace --all-targets` completes as configured |
| GT-deny | advisories | `cargo deny check` | R0: 16 advisories and 4 yanked (`7_cargo_deny_summary.txt`). After FX-09a, the last to land: `advisories ok`. Never worse afterwards **RR-1: `advisories ok, bans ok, licenses ok, sources ok`.** |
| GT-layer | layering test | `cargo test -p cartalith-engine --test layering` (G0-j) | the rules marked active pass; the Godot-free lines still inside `cartalith-godot` never rise, per file (`GODOT_FREE_CEILING`). A step that takes a file out of the crate takes its row out and lowers `GODOT_FILES` by that file (since T3-d): the scan must find them all. It counts test-only lines too, so run it on the merged tree, not only on the lane. A raised pin carries a comment naming the step. **A second layering test must pass too:** `cargo test -p cartalith-rng --test rng_it crate_layering`, whose `ALLOWED` lists every dependency of every crate |
| GT-time | world40k timing | `SNAP_WORLD=world40k SNAP_REPS=5 cargo test --release -p cartalith-godot --lib device_stage_bench -- --ignored --nocapture --test-threads 1` (G0-i adds the arm) | median [min..max] against G0-k's record **RR-1: medians 8793, 8520, 8847, 8905 ms (four runs of five, 8.15 to 9.61 s), with another lane's windows at times; G0-k's was 6362 ms (`refactor-rr-2026-12-28/RR-1.md`, "Times").** **On a quiet PC, `0c5eb1691`: 7,788 ms [7,601..8,002], median of 25 (`refactor-r2-t2f-2026-12-28/quiet.txt`); a loaded PC cannot tell 3 % by the clock, so run a byte-identical copy of the parent beside the step.** |
| GT-android | the Android-only code compiles | `cargo ndk -t arm64-v8a check -p cartalith-godot` (the toolchain of `ANDROID_BUILD_SCOPE.md` §1.3 and §3.14; no device, no APK). Run for every step that touches a file with a `cfg` on the target | exit 0. It compiles the `cfg(target_os = "android")` blocks, which no desktop build does |

Every comparison with a committed record strips `\r` first: this checkout is CRLF and a fresh dump is LF (lanes A and C).

**Rules for every step that moves code** (PREP §5, PREP-F §5).
- **P-1 proves the move** (`cartalith-native/tools/move_check/`), and the step gives it its lists: paths, renamed tests, deleted items. Move the text
  verbatim, without rustfmt, and put every edit in a commit of its own: an edited item is named, not proven.
- **P-1 is red on a wider visibility, a changed `mod` line and a lost comment line** until the step's list names each, with a reason (`wider`, `mod -`/`mod +`, `comment-gone`).
- **A step that moves code also runs `rr_gates.py <run> surface --parent <commit> [--surface-list <list>]`** (public surface of every library by rustdoc JSON; 24 s warm, 78 s cold).
- **Before a file moves, look for tests that read source files:** `grep -rnE "read_dir|include_str" crates/*/{src,tests} --include=*.rs`. An
  `include_str!` of a moved file stops the build. A `read_dir` compiles either way and sees the old folder without the file, or the new one with it
  (T1: `stage_graph.rs::the_tail_switch_is_read_once`). A test that must not find a word is the quiet kind: it passes when the file has left its
  folder. Give it the new place, and pin the lines the file may hold: a file that is skipped is a hole (T1's first form).
- **A step that renames a test or moves it to another program** adds its lines to `docs/evidence/refactor-rr-2026-12-28/records/names.list`, which `rr_gates.py names` reads.
  The list goes from the record to today, so a test that is renamed or moved **again** has its standing line edited; a second line is red (`stale list entry`).
- **Every step runs `move_check lint --against` before it writes.** `--write` only when no line says `the list has`; it refuses a new finding
  that is not named with `--new "<lint>: <message>"`, and the brief says which may be. The step that changes a finding commits the list with it.
- **T5's start values.** No Rust test can make a `WorldGen`: gdext gives `Base` no public constructor. So: (1) every
  `value`, `two-places`, `othertype` and `unprefixed` line P-1 prints is explained in the step's list, and an honest
  move prints none; (2) a field that has moved starts in `WorldSession::new()`, which names **every** field: no
  `#[derive(Default)]`, no `impl Default`, no `..Default::default()`; (3) one test in `cartalith-app` (PT-3) compares
  the fields with values written down from the parent's `init` **as literals**, never as the constant under test.
  The 17 that are not zero, empty, false or none: `sea_level` 0.42, `params` `params::defaults()`, `route_join_ways`
  true, `snap_zoom` 1.0, `lat_n` 55.0, `lat_s` 5.0, `quality` Quality, `look` "Natural Vibrant", `npr`
  `session_npr()`, `color_space` Srgb, `river_field_width` 1.0, `river_width_max_cells` 1.0, `river_view_px`
  (942.0, 603.0), `territory_opacity` 82/255, `stages` `pipeline_stage_graph(1)`, `poi_next_id` 1, `world_origin`
  `Some("gen")`. Also two whose `new()` differs from their type's derived `Default`: `bake.tile_size` 1024 and
  `conflicts`' first id 1 (`refactor-fr2-2026-12-30/CHECK.md`). T5-a1 to T5-d each add their fields; (4) GT-frame.
- **GT-func runs in every step that touches a file with a `#[func]`:** gdext lists them in source order.
- **No gate passes on nothing:** a gate fails when its output holds no digest line, or fewer tests than its record. A changed
  `-p` can match no test and still end with 0. `python -I tools/gate_check.py run <gate> <record> <log>` (P-3)
  runs the gate and checks its log in one command (short, crashed, another gate's or older than the source is red)
  before the values are compared; GT-lint, GT-frame, GT-func and GT-has have no entry and refuse in their own comparators.
- **Android-only code is compiled:** GT-android for every step that touches a file with a `cfg` on the target.
- **Source-reading tests follow the code.** The step edits its files' rows in `std_maths_ban.rs`, `rock_column_tests.rs` and
  `gui_text_words.rs`. A scan goes on into the new crate and fails when it reads fewer files than it names.
- A step that starts before RR's records exist is gated on its own parent commit, never on an older record.

**What Ruling LE does to the gates.**
- **Since RR-4 (2026-12-28):** GT-gold is no comparison with the HTML any more. The values it keeps, and the two records at the
  app's settings (`cartalith-engine/tests/fixtures/stage_reference_app.txt`, `cartalith-godot/tests/fixtures/civ_record_app.txt`),
  are our own record, and R2, R3 and R4 are gated on that. No record that stays reads the off side of a switch of RR-5.
- **What became of the others at RR-5 (2026-12-29):** GT-switch stays and dumps 181 rows and both settings; its engine dump shows the plain
  constructor, no standard. `params_mapping.rs::exactly_the_ruled_divergences_ship_at_the_app_boundary` stays as the list of what the app's settings
  add to that constructor. The reference order in `stage_graph.txt` and the reference worlds of `tail_reference` are gone; the causal order and the
  nine app worlds stay. Invariant I-9, D-2 and `R15_FIXES` are gone.
- **GT-coast lost its older arms and GT-world 33 parameters' rows** (`refactor-rr5-2026-12-29/README.md`, "Records"): the arms held switches off
  that no longer exist, and GT-coast now holds 17 lines at the app's settings. GT-bench and GT-base are untouched.

**Required in every step's gate set:** GT-par, GT-gold, GT-coast, GT-bench (digest), GT-switch, GT-world, GT-save
and GT-lint. Each step adds the gates its files reach, named in its row. GT-frame runs for any step that touches
`cartalith-godot`, the shell, or render output. `cargo test` cannot see a broken shell (`MISTAKES.md`).

---

## 3. Step list

Column key:
- **Moves**: what the step may change. `nothing` means every gate equals its reference.
- **Model**: builder / verifier.
- **Rollback**: `revert` means `git revert` of the step's commit or commits.

### 3.1 R2-0: gate harnesses (13 steps)

None of these changes the product. Every R2-0 step: moves nothing; rollback is revert.

**Merged:** all 13.

| Id | What | Files / symbols | Model | Gate |
|---|---|---|---|---|
| G0-a | Land the switch dump as a test | `cartalith-godot/tests/switch_dump.rs` from EV `baseline/switch_dump_test.rs.txt` | Sonnet high / Sonnet high | GT-switch reproduces the four R0 sha256 |
| G0-b | Per-field world digest by four routes | **Fresh generate.** **Keep path:** `KeptCiv`, `compute_civilisation` with kept settlements. **Project-open:** `project_bridge`, `civ_from_project`. **Post-generation ops:** `erode_op`, `recompute_stale`, a sculpt stamp, live sea level. One digest per `WorldParams`-derived field and per `CivData` field (§4.2 lists them). The keep route is seeded with user-made state in six carried fields (`seed_carried_state`), because kept values that equal fresh ones hide a dropped carry-over. Not exercised: the other `civ_merge` modes, a civ rebuild after an op, the `#[func]` bodies the routes restate, `world_structure` and `use_gpu` | Opus high / Opus high | stable over two runs. A mutant that flips one cell of one field changes exactly that field's digest |
| G0-c | `stage-trace` feature | `cartalith-terrain` and `cartalith-engine` Cargo features. No `Cargo.toml` may enable it by default; G0-j checks this | Opus high / Opus high | off: the required set equals R0. On: prints the stage list and every digest still equals R0 |
| G0-d | Save re-save, per member | Fixtures: one populated project (frozen towns, icons, labels, journeys, pins, POIs, vault links and timelines, colour paint, sculpt, forced lakes); one old archive committed as bytes (pre-substrate); one flat legacy archive. Per-member table of method (Stored, Deflated, Zstd: `cartalith-io/src/project.rs` writer) | Opus high / Opus high | a mutant that drops one member, or changes one method, turns it red. An empty fixture proves nothing (`MISTAKES.md`) |
| G0-e1 | `_has`/`#[func]` join as a script | `tools/has_func_join.sh` from EV `has_guard_join.md` | Sonnet high / Sonnet high | 12 known false positives |
| G0-e2 | `#[func]` return-shape dump | a GDScript probe under scratch APPDATA (`#[func]`s return Godot types and need the engine running). It calls only the side-effect-free `#[func]`s: getters and readouts, no save, export, LLM, file or undo call; the list is chosen by reading each body **and its callees**, and the excluded names are listed. Each is called with no world and with the G0-d world, printing the return's type and keys (design §2.2) | Opus high / Opus high | stable over two runs; the exclusion list committed |
| G0-f1 | Frame gate comparator | `tools/frame_gate.py`: byte, masked, INFO and check-line modes, from review §5a items 1 to 4; `tools/frame_gate_selftest.py`; EV `baseline_gui/run_probe.py` copied to `tools/run_probe.py` | Sonnet high / Sonnet high | on R0's `_a`/`_b` runs: passes. A one-pixel change outside the mask fails it |
| G0-f2 | Masks from R0 runs | Masks built from two runs did not hold on a third. The mask is therefore the union over **every** run of the cell (4 or 5), grown by 1 px, with text lines widened to the frame's width. Leave-one-out then decides: a cell that leaks in any held-out run is an INFO cell (GT-frame) | Sonnet high / Sonnet high | mask files committed, one per probe, form and frame size; `INFO_CELLS` equals the leaking set |
| G0-g | Export digests | PNG, TIFF, JPEG, PDF and the tile manifest from a small generated world (`gate_world.rs`), not the G0-d fixture, at a fixed size (`export_raster`, `export_session`, `print_sheet`) | Sonnet high / Sonnet high | stable over two runs |
| G0-h | Info-tile digest | `info_tile`'s tiles for the same generated world (`gate_world.rs`) at x1, x4, x16 | Sonnet high / Sonnet high | stable over two runs |
| G0-i | Timing at world40k | `device_stage_bench` arm on a `world40k` world | Sonnet high / Sonnet high | median [min..max] over 5 reps recorded |
| G0-j | Layering test | parses every `Cargo.toml` (real TOML) against `CRATE_GRAPH_TARGET.md`'s target table; rules 7 and 8 pending; `#[path]` includes matched in all three forms (`../src/`, `../../src/` and cross-crate `../../../cartalith-godot/src/`), with 18 listed today (§4.4); `stage-trace` default-off; a ratchet on the Godot-free lines still inside `cartalith-godot` (today: every non-"godot" row of §4.1, plus the Godot-free parts of `lib.rs`), which may only fall. T9 deletes its two `gpu` dev-edge allowances; T1 rewrites its `params` entries (`KNOWN_PATH_INCLUDES`, `GATE_HARNESS_TESTS`) | Sonnet high / Sonnet high | passes on R0. A mutant edge fails it |
| G0-k | Record every "before". **Closed 2026-12-28**, the quiet GT-time record last (`refactor-r2-t2f-2026-12-28/README.md`) | runs G0-a to G0-j on R0 into `refactor-r0-2026-12-21/baseline_r2-0/`. GT-world's record is the fix round's `a24bdcc1…`, which replaces `db6c5cb1…` (today's record: §2). GT-time is recorded on an idle PC: a loaded one gave a median about 26 % higher (lane B's verifier). Adds the `func_shape` entry to `run_probe.py` | Sonnet high / Sonnet high | — |

### 3.2 T8: identity split (4 steps)

**Merged:** all 4.

- T8 may start before G0-k where the records it is judged against are already confirmed on the merged R2-0 tree.
- **The reference traces have a hole.** No world in them turns `geology_processes` on, so T8 cannot see a rock pass that
  lands in the wrong stage (lane A). Before T8-a merges, one processes-on world is traced on the tree before T8 and
  added to the reference.
- The traced worlds all carve rivers (44 lines each). With `carve_rivers` off, S19a to S19h print nothing (36 lines), and
  S16 and S18 build the same routing surface twice (DUP, O-11). T8 keeps both builds and notes it; R3-1 may reuse one.

| Id | What | Files / symbols | Model | Gate | Moves | Rollback |
|---|---|---|---|---|---|---|
| T8-a | `generate_terrain_inner` (1 440 lines) into named stage functions over a `GenState` | `cartalith-engine` (`generate_terrain_inner`), stage names from `pipeline_dataflow.md` S1 to S25 (with S4a-S4k and S19a-S19h) | Opus high / Opus high (xhigh after two fails) | required set + GT-trace (per-stage digest equal to R0's trace, `refactor-r2-0-2026-12-21/lane-a/stage_trace_bench.txt` and `stage_trace_coast.txt`; until T8-c lands its test, by running GT-bench and GT-coast with `--features cartalith-engine/stage-trace`) + GT-lod + GT-frame byte part | nothing | revert |
| T8-b | `tectonic_substrate` the same way | `cartalith-engine` (`tectonic_substrate`) | Opus high / Opus high | as T8-a | nothing | revert |
| T8-c | `stage_graph.txt`, the stage-graph test, the stale-edge allow-list (`CAUSAL_ORDER_DESIGN.md` §4.5) and the map from the coarse graph | `cartalith-engine/tests/stage_graph.rs` | Opus high / Opus high | GT-trace; a mutant that swaps two stages fails it | nothing | revert |
| FR-1 | **Fable review 1** of T8-a to T8-c (FABLE-ALLOWED). Report: `cartalith-native/docs/evidence/refactor-t8-fable-review-2026-12-22/FR1.md`. Its corrections are worked into C-1, C-2, C-4 to C-8, OG-11b and OG-11c below | — | Fable high | report to the owner (OG-4) | — | — |

### 3.3 R1.5: fixes and causal order (81 rows, 2 owner gates)

**Merged:** every row but FX-15b' (FX-05 is withdrawn).

**Block A: FX-12 triage first, in the review's order (§5a).**

Each red is sorted by reading the code path, never by editing an expectation until it passes:
- **Stale probe:** the expectation is recomputed from product inputs, and a mutant must turn it red again.
- **Harness, fixture or capture-timing defect:** fixed in the probe or its project copy.
- **Product defect:** goes to an R1.5 row with the owner's knowledge (OG-1).

The triage is `cartalith-native/docs/evidence/refactor-r1.5-fx12-2026-12-21/README.md`; the letters below (a, b2, g1) are
its rows. It found three product defects, the FX-12p rows of block C. Every other red is repaired in the probe, never in
the product (Ruling LC item 17).

| Id | Probe | Cause and repair | Model | Gate | Moves |
|---|---|---|---|---|---|
| FX-12a | `newworld_sync` hang at `plates=23` (desktop, tablet) | Stale (a): since `1e9e72ca` a generate over a changed world first asks. Press the card's *Discard and create*, and bound the wait | Opus high / Opus high | the probe completes; its check lines become a gate (remove it from `GATES_NOTHING`) | nothing in the product |
| FX-12b | `factionhub` FH9, every form | Harness (b): `_strip_entries` rebuilds the zip through `ZIPReader`, which cannot read Zstandard; use the raw copy of `_claimsabsent_probe.gd::_strip`. (b2): the click goes into the harness `SubViewport` | Opus high / Opus high | FH9 green on three forms | nothing |
| FX-12c | `exportdialog` | Stale (c1): the file is the map plus `margin_px` on each side (Ruling LC item 14); expect `width + 2 * margin_px` and pin the margin independently. Harness (c2, c3): close the file before the overwrite | Opus high / Opus high | the expectation computed from `margin_px` | nothing |
| FX-12d | `civilcensus` phone (34 fails) | Stale (d): MS-4 (`9bae6952`) removed the menu path. Open CIVIL through the domain tab by real input | Opus high / Opus high | the 34 lines pass | nothing |
| FX-12e | `fgui2_walk` overflow (`Stylus tester`, `GENERATION RULES`) | Product (e1, e2) | Opus high / Opus high | red until FX-12p-e1 and FX-12p-e2 land | nothing here |
| FX-12f | `vault`, `lmglyph`, `ctxphone`, `townpins` phone, and the unstable captures | Stale or fixture: f1, f2, f4, f5, f8. Capture waits: f3, f6, f7, g3. g1 is product (FX-12p-g1). g2 (`factionhub`, the map after a generate) is a product effect: a new world is fitted once to the map area of that moment, and a stale slot still on screen makes the bar taller. FX-12p-g1 ends it | Opus high / Opus high | each check line green; an INFO cell returns to pixel gating only by GT-frame's rule | nothing |

Each block-A step rolls back by revert.

**Block B: identity fixes, gated on R0 exactly.**

Every block-B step moves nothing and rolls back by revert. One of the 17 rows, FX-05, is withdrawn.

| Id | What | Files / symbols | Model | Gate |
|---|---|---|---|---|
| FX-01 | Clippy as configured completes: `while minor_seats` to `if minor_seats { loop {…} }`; six test literals | `cartalith_civ::city_states::spheres`; tests in erosion, llm, urban | Sonnet high / Sonnet high | required set + GT-lint as configured |
| FX-04 | One exclude list on both presets: `_*`, `tools/*`, and the Android editor-addon entries (`addons/fennara/bin/*`, `addons/fennara/dist/*`, `addons/fennara/ai/*` and the rest of the Android list) | `godot-project/export_presets.cfg` `exclude_filter` (Windows is `""` at R0) | Sonnet high / Sonnet high | both `exclude_filter` lines equal. A Windows export's file list has no `_*`, `tools/` or `addons/fennara/` entry (Ruling LC items 5, 10) |
| FX-05 | **Withdrawn (owner, 2026-12-21, Ruling LC item 15).** The two `consolidate` calls are not a duplicate: `ways0` is the base network's ways, built before the junction hamlets and the village pass are appended to `settlements`; the second call runs on the grown list (the additive network round the larger places). Equality on 20 worlds would not prove they are the same in general. All three `consolidate` calls stay (D-9) | — | — | — |
| FX-06 | Panics reachable from GDScript in `#[func]` bodies. **The census's 16 bodies cannot panic from any GDScript input:** each `unwrap` or `expect` is behind a check, and stays with its proof in a comment. The one reachable site, which the census missed, is `export_print_sheet`: `Variant::to` on a wrong-typed `page`, `landscape` or `date`. It now answers `{ok: false, error}`. The thread-start `expect`s in `bank_site.rs` (`bank_points_marker`, `market_job_start`) stay: only the OS refusing a thread can fire them | `export_raster.rs`; comments elsewhere (`cartalith-native/docs/evidence/refactor-r1.5-fx06-2026-12-21/`) | Sonnet high / Opus high | required set + GT-func; the panicking inputs tried in a real Godot; the source scan `variant_type_guard.rs` keeps an unchecked `Variant::to` out |
| FX-07 | **Done** (`f17cc9b7f`). Stale example digest `632b22edf25908e1` replaced with a pointer to the RR record | `CODEBASE_REFACTOR_PROPOSAL.md` §5 | Sonnet high / Sonnet high | document only |
| FX-09a | zip 8.6.0 to 9.9.0: 8 advisories (§4.6). Lands after FX-09c | four crates' `Cargo.toml`, and the calls zip 9 changes | Opus high / Opus high | GT-save, both routes (decompressed bytes and methods; the R0 old-archive bytes fixture opens); GT-deny `advisories ok` |
| FX-09b | serde_json to >=1.0.157 | `Cargo.lock` (`cargo update -p serde_json`) | Sonnet high / Sonnet high | GT-save byte-equal (io uses `float_roundtrip`); GT-par |
| FX-09c | zstd ^0.13.4, zstd-safe ^7.4.0, zstd-sys >=2.1.2 and below 2.2.0, which bundles another libzstd | `Cargo.lock` | Sonnet high / Opus high | GT-save **decompressed** equality and method; compressed Zstd bytes may differ (§4.6) |
| FX-09d | serde, serde_core, serde_derive off the yanked 1.0.229 | `Cargo.lock` (`cargo update -p serde`) | Sonnet high / Sonnet high | GT-save, GT-par |
| FX-09e | pin-project-lite (yanked 0.2.17) and ctutils to >=0.4.4 | `Cargo.lock` | Sonnet high / Sonnet high | GT-deny: no yanked crate, 0385 gone |
| FX-15a | FU-03: `plates_for_km` GDScript against a Rust candidate, exhaustively over every width the dialog offers | `new_world_dialog.gd::plates_for_km` | Opus high / Opus high | equality recorded. **Equal at all 100 000 widths** (`cartalith_engine::plates::plates_for_km`), so T6 stays identity |
| FX-15b | FU-04: `overlay_adjust.gd` against the Rust adjustment code, pixel by pixel on fixed inputs, every kind | `overlay_adjust.gd`, `adjust.rs` | Opus high / Opus high | **Different, in HSL on greys only:** at most one 8-bit level, on 5 of 2 225 100 random samples. Levels, Curves and Gradient map are equal. Rust wins (Q-7), in block C (FX-15b') |
| FX-15c | FU-02: 0.03928 against 0.04045, over float inputs (review §2: `Color` channels are floats), in `markdown_highlighter.gd::_luminance` **and** `map_overlay.gd::_lin` (so also `rel_luminance` and `contrast_ratio`; S-05). Two drives use 0.03928 as well (`tools/town_save_drive.gd`, `tools/ui_defects_1212_drive.gd`); as independent oracles they may keep it | the shell | Sonnet high / Sonnet high | the difference recorded: no 8-bit value changes, one decision does (S-05). The merge itself is S-05 in block C |
| FX-15d | `colour_paint_tool::_simplify_keep` against a Rust candidate on recorded strokes | the shell, `cartalith-spatial` | Opus high / Opus high | **equal on Windows x86-64** (`cartalith_spatial::stroke_simplify::simplify_keep`), on simulated strokes: no human recording exists. **Not proved for Android arm64**, where fused arithmetic could keep other points; OG-9 stays open until leg D of `_fx15_probe.gd` has run on a device. A difference would change saved marks (design §8 T6 row) |
| C-1 | `resistance` ahead of `orogen_relief` (CO-9) | T8's stage functions | Sonnet high / Opus high | required set + GT-trace (graph updated); every digest unchanged |
| RX-05 | Stream-power uplift patterned on the belt envelope under `tect.belt_causal`; dormant (uplift strength 0 in both defaults) | stream-power uplift source (`stages::relief::uplift_envelope`, handed on as `Settled::uplift_field`; `stress.stress_field` when it answers nothing) | Opus high / Opus high | required set; a test with uplift strength above 0 shows the new pattern. Ruling BY stands: GF-12 stays dropped (Ruling LC item 10) |
| FX-17 | **The crash while the app closes** (0xC0000005; Ruling LC item 28). Cause: the library is unmapped while a thread of ours can still run it (the diagnostic trace's writer, which wakes every 250 ms, and rayon's idle global pool, which yields 32 times before it sleeps); neither can be waited for. Fix: on Windows, outside the editor, the library pins itself in memory until the process ends. **Its open question is settled:** the window close that did nothing was Godot dropping the close under an exclusive dialog, with the old library too; the title bar's x now always gets an answer (`shell/modal_gate.gd`, `refactor-r1.5-close-button-2026-12-23/`) | `cartalith-godot/src/lib.rs` `on_stage_init` (`GetModuleHandleExW` with `PIN`); `lod_worker.rs`'s comment on the pool; `tools/exit_catcher.rs`, `tools/exit_check.py` | Opus high / Opus high | `exit_check.py` green and its mutant `no_pin` red; headless closes 0 in 200 and `fgui2_walk` all forms 0 in 10; the editor's extension reload still replaces the file. Moves nothing generated: the end of a run |

**Block C: UI and session behaviour.**

In block C, worlds stay identical; frames move only where named. Every block-C step rolls back by revert.

| Id | What | Files / symbols | Model | Gate | Moves |
|---|---|---|---|---|---|
| FX-03 | Population sorts get the row index (or `tid`) as last key | shell sites in EV `similarity_shell.md` F10 | Sonnet high / Sonnet high | GT-frame check lines; frames only where ties exist | the order of rows with equal population |
| FX-13 | One thousands separator, U+202F, one helper, in the sign-aware form `right_dock.gd::_thousands` has (S-02: the `str(n)` form writes `- 123 456`) | the nine implementations (EV `similarity_shell.md` F11) | Sonnet high / Sonnet high | GT-frame: text in named probes; a negative number in the helper's test | number text in the UI |
| FX-15b' | The overlay adjustments go through the Rust stack (Q-7). Three notes from FX-15b: the caller carries alpha, which the Rust stack does not have; the document `[]` is an empty stack in Rust and a refusal in the GDScript (the shell never writes it); `get_stack_json()` rounds to about 15 digits where Rust writes every digit, so saved text can change | `overlay_adjust.gd`, `adjust.rs` | Opus high / Opus high | `fx15_overlay_adjust.rs`; GT-frame; GT-save | greys under HSL, by at most one 8-bit level |
| S-03 | One menu walk that descends into every submenu; each surface keeps its own row filter (Ruling LC item 18). Read `phone_menu.gd`'s walker, which DUP did not open, before it joins | `command_index.gd::_walk_popup`, `shortcuts_dialog.gd::_walk_popup` | Sonnet high / Sonnet high | both lists dumped before and after, and equal. If a blank-titled submenu exists, the command index gains its rows; that is the correct result | nothing expected |
| S-04 | The dock's town thumbnail uses the City Viewer's fit, river included: one static function both call (item 18) | `right_dock.gd::_plan_fit_box`, `city_viewer_window.gd::_fit_box`, `fit_with_water` | Opus high / Opus high | GT-frame; OG-10 | dock thumbnails of river towns |
| LC-24a | Beside a very wide river the houses keep at least 60 % of their size, and part of the river shows (Ruling LC item 24; approved on its pictures, item 25) | `city_viewer_window.gd::fit_with_water` | Opus high / Opus high | GT-frame; OG-10 | dock thumbnails and City Viewer of towns on very wide rivers |
| LC-24b | CIVIL's "Territory, food and resources" names each faction by its id, not by its place in the list (Ruling LC item 24) | `_fill_faction_economy` | Sonnet high / Opus high | a roster with a gap in its ids; GT-frame | the faction names in that list |
| LC-25 | The town framing reads the river the map draws (`drawn_river`), not the town model's (Ruling LC item 25). **Second version, approved (item 33):** the frame of before stays unless water covers less than 10 % of either of the town's two pictures (the dock's square and a 5:3 canvas); then it is fitted to the drawn river's bank and one drawn width past it, within the 60 % and 10 m rules. About 11 towns of 238 and 11 of 237 change. After LC-24a, with pictures | `city_viewer_window.gd::fit_with_water` and `_water_shows` | Opus high / Opus high | GT-frame; OG-10 | the framing of towns whose drawn river hardly shows |
| S-05 | One sRGB threshold, 0.04045 (IEC 61966-2-1), with a comment (item 18) | `map_overlay.gd::_lin`, `markdown_highlighter.gd::_luminance` | Sonnet high / Sonnet high | FX-15c's sweep; GT-frame | **the pin glyph's ink on 34 of 16 777 216 fill colours**, from near-black to white at equal contrast: `PIN_GLYPH_DARK`'s green lies between the thresholds. None of the 34 is a shipped or generated faction colour; a user's own could be. Nothing else |
| FX-08a | Engine side of "regenerate keeps all user-made data" (§4.5, with the owner's answers of Ruling LC items 22, 26 and 27) | `release_world`, `absorb`, a new keep set. Also the false "drawn by other town switches" warning on open: `town_layout_bridge::param_switches` lacks the per-town key `civ_bank_origin` that `town_freeze::switch_record` writes (`refactor-r2-0-2026-12-21/lane-c-verify/README.md`) | Opus high / Opus high | GT-world on fresh generate unchanged. New test: regenerate of the G0-d world keeps every listed item. A mutant that drops one fails. A test holds the two town switch key sets together, per-town keys apart | nothing generated; what a regenerate keeps |
| FX-08b | Shell side: intent and wording. **Screens and texts approved (Ruling LC item 40)** | `world_workspace.gd::_regenerate_live`, `_authored_inventory`, `_confirm_discard`, `new_world_dialog.gd::generate_checked(new_world)`; `SAVEFILE_COMPAT.md` (§4.5 prose list) | Opus high / Opus high | GT-frame; a probe regenerates a populated world and checks the marks | the discard prompt |
| FX-08c | **The waiting list lies beside the map** (Ruling LC items 40 and 43): a tab WAITING in the right dock on desktop and tablet, the lower sheet on the phone, so the map stays usable while it is open. A row whose thing has a place shows that place on the map at the zoom the user has, and rings it, in 3D too. The engine says where a waiting settlement stood (`regenerate_unfitted`, `x` and `y`) | `right_dock.gd::open_waiting_list`, `regenerate_cards.gd::fill_waiting`, `viewport_host.gd::move_view_to`, `regen_keep.rs::Flag::at` | Opus high / Opus high | GT-frame; the FX-08b flow probe (`_regenflow_probe.gd`) on three forms with the list open and a map click through; OG-10 | the regenerate screens |
| FX-12p-e1 | The Stylus tester keeps its size and its content scrolls (Ruling LC item 17) | `stylus_tester.gd` | Opus high / Opus high | `fgui2_walk` desktop and tablet; GT-frame | that window |
| FX-12p-e2 | The Generation rules footer stays inside the window on the tablet; only the panes grow or scroll. Why the outer column is laid out 1 004 px tall was not isolated: find that first | `generation_rules_window.gd` | Opus high / Opus high | `fgui2_walk` tablet; GT-frame | that window |
| FX-12p-g1 | The status bar has a fixed height, so the "stale" slot no longer grows it by 1 px | the shell's status bar (`Slot_stale`) | Opus high / Opus high | GT-frame | the bar and the strip above it, by 1 px |
| FX-16a | **"Exist only" opens the town under the pin** (Ruling LC item 28). The map named a town by its place in a shortened list and the engine read that number in its full list, so 25 of 25 pins opened another town and **Delete deleted another town** (seed 1200, severity 0.9). Fix: the map always holds the whole lists, the year's tids go beside them and `_tl_absent` leaves the others out | `map_overlay.gd::_tl_absent` and `set_timeline_marks`, `civilization_workspace.gd` (the timeline filter) | Opus high / Opus high | `_existonly_probe` on three forms (17 of 17); a mutant that forgets `_tl_absent` turns it red | which town a pin opens or deletes while a year filter is on |
| FX-16b | **Faction colours reach pins, border lines and docks at once** (Ruling LC item 28): a pick, an add, a remove and a made-faction undo or redo go through one route, `_refresh_civ_data` and `ViewportHost.refresh_territory()`; a drag redraws only what shows a faction colour | `civilization_workspace.gd::_refresh_civ_data`, `viewport_host.gd::refresh_territory`, `app.gd::_on_roster_edited` | Opus high / Opus high | `_factioncolour_probe` on three forms (86 of 86); two mutants | pin and border colours after a colour change |
| FX-16c | **A right click offers no way that is not drawn.** The pick asked the engine for the nearest way, which knows nothing of "Exist only", a hidden way type or the zoom. Now `way_pick_all` (in place of `way_pick`) answers every way in reach, nearest first, and the shell takes the first that `way_drawn` says is drawn | `context_pick_bridge.rs::way_pick_all`, `map_overlay.gd::way_drawn`, `ContextBroker.engine_picks` | Sonnet high / Opus high | a hidden way type and a year filter: no way offered that is not drawn | the right-click card |
| FX-16d | **Province lines follow Recompute and every claim edit.** `ViewportHost.refresh_territory` left them out on the ground that a claim edit does not move provinces, which is wrong | `viewport_host.gd::refresh_territory` | Sonnet high / Opus high | province lines equal the engine's after a Recompute, driven by a probe | the province lines |
| FX-16e | **A faction colour drag redraws the pins alone.** Measured first (2 048 x 1 536, a tick): 75 to 77 ms, of which the map's layers 52, the claim wash 21, the faction list 5. Now 29 ms, of which the wash is about 20: the palette texture that would cut it is a row in `OUTSTANDING_WORK.md`, small finds | the `faction_colour_dragged` signal (`faction_roster_window.gd`), `viewport_host.gd` | Opus high / Opus high | the split measured first; the frame after a tick equals the frame after a full redraw | nothing visible but the drag |
| FX-16f | **Stops picked for a journey survive a failed run and turn with "Center landmasses".** `world_loaded` cleared them, and a failed run emits it (`refactor-r1.5-fx08b-fix-verify-2026-12-22/README.md`, G1) | `journey_planner_view.gd`: `setup`, `turn_stops` | Sonnet high / Opus high | the check's legs `failbegun` and `survivors` with stops picked: they are there after a failed run and after the turn, on the right towns | the planner's picked stops |
| LC-42 | **The app's texts and dead controls (Ruling LC item 42).** The 48 wrong or outdated texts are corrected and developer language becomes plain sentences; "Not built" blocks and controls that do nothing go, **each with a row in `OUTSTANDING_WORK.md` first**; "Bake ALL levels & finalize" and the controls round it are hidden, the code stays. The settings that Search offered without a control leave Search and get no control (Ruling LC item 43): 36, not the audit's 35 (`ws_tect_editable`). The list: `gui-text-audit-2026-12-22/README.md` | the shell's scripts; `param_catalogue.rs` and the bridge texts the audit names | Opus high / Opus high | the owner sees old and new texts before the merge; every removed control has its row; GT-frame; GT-func and GT-has | texts and controls of the shell |
| FX-17b | **A picture imported just before a generation survives a close during that generation.** `flush_library_store` returns at once while `bridge.generating` is true, and the exit left it true after waiting for the run. An app that is killed during a run still loses it (`OUTSTANDING_WORK.md`, small finds) | `engine_bridge.gd::_exit_tree`, `shell/app.gd::flush_library_store` | Sonnet high / Opus high | a probe imports a picture, starts a generation, closes within it, reopens: the picture is there | the picture library at exit |
| WM-1 | **Window margins** (owner, 2026-12-23: "The button covers the frame edge"): no button or body of a window lies over the window's own frame line, and a window that opens is at least as large as its content needs | `dcc_shell.gd` (the `AcceptDialog` panel), `dcc_theme.gd`, `dcc_widgets.gd`, `popout_host.gd` | Opus high / Opus high | every window on three forms at the text sizes; GT-frame. Its check's leftovers were mended in a second round with no row of its own | every window's edge |

**Block D: world-movers, in the review's order (§8).**

Each world-mover:
- carries §5's evidence;
- has two commits where D-2 gives it a switch: switch added off (identity), then switch on;
- records its own before and after (D-1);
- shows the owner its frames first (OG-10); one without a switch waits on its own branch, unmerged, until then. Items that move only drawn or exported output do too (Ruling LC item 18).

Rows are in execution order. OG-11a may run at any time before H1. OG-11b and OG-11c sit in the stages C-2 moves, so they
land after it and those worlds re-baseline once (`FABLE_REVIEW.md` §6).
**Order (Ruling LC items 31, 35, 38, 41, 43 and 44).** The seam fixes, the first half of the maths, C-5, C-6b, C-2 and LC-31
came first, with every switch off. SW-1 switched the three on in one commit and took the records once. LC-31 has no switch of its own and acts only
in the causal order, so it went live with it. LC-32 and C-8 are built behind their own switches. **SW-2** then switched LC-32, OG-11b and OG-11c on
together. **C-10** gives the rock column its sediments, and **SW-3** switched it on with C-8's two and C-9's (the same day), so the land moved once.
**C-4** came after C-10 because it reads the rock that
C-10 lays, and went on by itself on 2026-12-26. **C-7**, last and alone, on 2026-12-27 (Ruling LC item 60). **Two more came with that yes** (items 61 and 62): a height limit for volcanoes and
no town at a living crater. They went on together on 2026-12-27 with what the owner asked for on the way, a sea as deep as Earth's (C-13), groups of volcanoes, lava that runs downhill and lava in every style (items 67 to 72). With their merge the worlds stand still, and RR and R2 may start (Ruling LC item 50). Each still shows its own frames. The order of the merges is in `OUTSTANDING_WORK.md`, item 4. A change that moves a world
and has no switch (the seam fixes, FX-10b/c, the dome cap in C-5) records its own before and after (D-1).
**Ruling LC item 30** applies to all of them: a change in settlements is accepted once its cause is traced to the terrain and
what placement reads from it, and it is still reported; one without such a cause is a fault.
**Ruling LC item 36** (rivers are always drawn, with no switch) adds no step; it binds every picture made for OG-10: rivers drawn, "terrain only" ones too.

Every block-D step rolls back by revert, except where noted.

| Id | What | Files / symbols | Model | Gate | Moves |
|---|---|---|---|---|---|
| RX-07 | `chamfer_dist` gains wrap on wrapped worlds. **Ruling LC item 32: it merges with the mudflats' `wrap` line**, `stages/passes.rs::tidal_flats` giving `TideParams { wrap: p.world, .. }`, so the Tides layer and the engine's tidal-flats pass agree. That line moves wrapped worlds that run the pass: D-2's question is asked again for it | `cartalith_terrain::infer::chamfer_dist` and its callers (`climate::tides`, three sites in `cartalith-civ/src/lib.rs`, `urban_adapter`) | Opus high / Opus high | required set; seam test | wrapped app worlds |
| RX-08 | Travel-cost slope wraps under `world` | `build_travel_cost` | Opus high / Opus high | as RX-07 | roads on wrapped worlds |
| FU-01 | `sample_bridge::bil_c` becomes `cartalith_terrain::bil_c`, with the zero-size guard kept at the bridge (X-08, Ruling LC item 18). Today `x0` can equal `ww` for a tiny negative `fx`: out of the row, and past the slice on the last one | `sample_bridge::bil_c`; its callers in `info_tile.rs` and `sample_bridge.rs` | Sonnet high / Opus high | test at `fx = -1e-20` on the last row; GT-lod, GT-info (may move on wrapped worlds); OG-10 | render samples on wrapped worlds, in the last bits |
| LC-32 | **The land fits at the date line (Ruling LC items 32 and 43)**, on whole planets only. **Two causes, both measured pass by pass:** the noise in the crust's make-up does not close round the planet (`compute_heterogeneity` reads 1.5 turns of a pattern that repeats every 2; the larger one), and the crust's age stopped at the map's edge (`build_age_field`, the only one this row named before). The noise now fades into itself over the last eighth of the way round, the age runs across, and volcanoes, craters, calderas and river valleys at the line are whole. Behind `gen.seam_fit`; SW-2 switched it on. **Named to the owner and accepted:** a regenerated planet gets mostly new towns, roads and names. The rain and lava at the line are small finds in `OUTSTANDING_WORK.md` | `cartalith_terrain::build_age_field`, `on_the_circle`, `volcano_attr::stands_over_the_line`; `carve_network` | Opus high / Opus high | §5 evidence; land against sea at the seam like between other columns; regional maps identical; OG-10 | every whole-world map |
| FX-10a | Classify every std `hypot` and `exp` line, and every `sqrt` spelling of a reference `Math.hypot`: parity-bound or not (`cartalith-native/docs/evidence/refactor-r1.5-fx10a-2026-12-21/`; every site is in its `sites.tsv`) | read only | Opus high / Opus high | the list | nothing |
| FX-10b | FX-10a's list to `js_hypot` and `js_exp`: 58 std calls and 7 `sqrt` spellings, plus the 7 port-only sites that must agree with a parity-bound partner, each in its partner's commit. **Since Ruling LE item 2 the scope is wider:** every such call that shapes a world, port-only ones included, so that one seed gives one world on every device; the lane sorts FX-10a's port-only lines again by that question. `render.rs`'s `shade` and `sea_shade_from` take `js_hypot3`: their two chained calls port one 3-argument call. The three D8 tables stay only if their fixed arguments are shown to give the same value everywhere; a port-only line that shapes no world stays. **Six commits, in this order:** climate; terrain; erosion; civ's std calls; civ's `sqrt` spellings (alone, so a changed faction can be traced to the tie rule); godot. No switch. **Split in two halves since Ruling LE item 2 (2026-12-22):** the first half is climate, hydrology, civ and assets (176 calls, with the new `js_pow`, `js_tan`, `js_log2`); everything else is FX-10d | `sites.tsv`, by symbol | Sonnet high / Opus high | GT-gold: no golden file moves, none newly fails; if one does, revert that site and document it as fixture-pinned. Digests before and after **per commit** (D-1), GT-bench's time. Climate, terrain and both civ commits may move app worlds: OG-10. Erosion and godot must not move a world digest; godot also runs GT-frame, GT-lod and GT-export, and goes to the owner (OG-10) if any of them moves. After climate, re-measure `golden_parity_weather`'s documented drift | app and parity digests (Ruling LC item 7, FX-10), climate most; the Erode tool's output; tile and frame bytes |
| FX-10c | **After FX-10b (Ruling LC item 21):** the ported `sin`, `cos`, `atan2`, `log`, `log10` and `acos` lines that still use std take their `cartalith-jsmath` helper, the town generator first (`um_terrain_orient`, `um_route_ends`, `um_primary_paths_reach`). The list: 79 parity-bound lines and 6 partners; 11 lines also need the reference's degree conversion, not `to_radians` or `to_degrees`. **Purpose since Ruling LE item 2:** one seed, one world on every device, so port-only lines that shape a world are in scope too, and `pow`, `tan` and `log2`, which had no helper when the list was made, get one of our own and switch too wherever they shape a world | `refactor-r1.5-fx10c-2026-12-22/sites.tsv`, `sites_no_helper.tsv` | Opus high / Opus high | as FX-10b; town layouts compared before and after, with a fixture town that is rotated and has roads; `URBAN_RULES_VERSION` goes up if any layout moves; OG-10 for anything that moves | on generated worlds nothing expected; on imported heightmaps a street or building in some towns |
| FX-10d | **The second half of the maths calls (Ruling LE item 2):** terrain, erosion, engine, the town generator (`cartalith-urban`), spatial, the numbers handed to the graphics card, and the app's town sites, river course and sea winds. 248 calls take a `cartalith-jsmath` helper (236 by the first commits, 12 more in FX-10e's two places); every call left has its reason in the guard test `cartalith-jsmath/tests/std_maths_ban.rs`, which then holds every crate. Shaders are not scanned: a GPU's `sin`, `exp` and `pow` differ per device and no helper fixes that, so GPU worlds stay device-dependent. Whether clippy's `disallowed-methods` replaces the guard is looked at after this step (`OUTSTANDING_WORK.md`, small finds). **Named to the owner and accepted (Ruling LC items 49 and 52):** about one town plan in thirty changes (27 of 877 by the builder, 33 of 1 387 by the check; about 7 visibly), on opening a project; frozen towns keep theirs. **The first text said rivers and roads stay; the check showed they may not:** on one planet in about seven a river runs a cell aside for the same seed (1 of 14 planets and 0 of 16 regions in the check; three rivers and one road of 76 on the bench planet), 2 of 157 sea lanes of one region moved, places and people did not. While a world is made no call reaches the platform's maths (counted on 30 worlds, the check's `plat.rs`). The guard misses a new call inside a function that is on its list (`OUTSTANDING_WORK.md`). **Its commits are not green alone: merge the branch whole** | `refactor-r1.5-fx10d-2026-12-23/README.md`, `sites.tsv`; `std_maths_ban.rs`; `URBAN_RULES_VERSION` 32 | Opus high / Opus high | as FX-10b; the guard test lists every crate; erosion's `powf` loops timed | land by under 1 mm on a few worlds; a river or a road one cell aside on some planets; one town plan in thirty |
| FX-10e | **The two places FX-10d left for later** ("LATER" in `std_maths_ban.rs`, both marks gone): the crater lakes' radius test (`render::keep_maar_lakes` used std `hypot`, and towns read which cells are lake; 1 call), and `amplify.rs`, the detail between the grid's cells, from which a cut-out region is made (11 calls, with `js_tanh`, V8's own, and `2^x` as `js_pow(2, x)`). The first had to be done **before T2-a**, which takes it to civ, where the guard allows no std maths. Checked together with FX-10d | `render::keep_maar_lakes`; `cartalith-terrain/src/amplify.rs` | Opus high / Opus high | lake cells before and after on the 20 worlds; GT-world; GT-lod; both LATER marks gone | at most single cells of crater lakes; worlds cut out of another world, in the last bits |
| OG-11a | L-05, L-06, L-07: forced lakes reach the atlas export and, in a project opened without a civilisation layer, the paint mask; restored maar lakes get the water-edge band. H-02: `build_water_bodies` states and asserts (debug) that heights are numbers, which H1 needs. **H-02's commit lands only with NQ-5's wiring** (Ruling LC item 26): a debug build would otherwise panic on a damaged save | `AtlasFields::build`, `loaded_water_mask`, `grid_biome_boundary_dist` and its two callers (they need the volcano table), `build_water_bodies` | Opus high / Opus high | required set; one test and mutant per item; OG-10 | atlas images, paint and the biome edge on worlds with such lakes |
| C-2 | **The tail** behind `gen.causal_tail`: stages 17 to 26 (`CAUSAL_ORDER_DESIGN.md` §4.2). Carries CO-6, CO-7, CO-8, Q-1 (carve last), Q-2 (closing refresh on every app world, review c3), RX-01 (without `flood_basalt_row`), RX-03. Lakes are counted with §5's one counter. **From FR-1 (§2.3) and Ruling LC item 22:** the climate before the ice runs on every world, ice on or off; glaciers, ice erosion and drawn ice lie where the climate that feeds them puts them, measured and shown; the maar's wet-site test reads the water where the trace will find it (the stage `water_sites`), never an empty flow; with `tect.dynamic_lithology` on, the resistance is updated once more after the carve. **C-3's count is taken here.** **Approved on its pictures; the owner decided it is to be switched on (Ruling LC items 31 and 38).** The conditions: an independent check (verdict SWITCH ON) and a quiet timing run (more than 10 % slower comes back to the owner first, OG-7); the switch-on may update the expected numbers it really changes, each with its reason, `cartalith-godot/src/lib.rs`'s test included. The switch-on is SW-1 | T8 stages, `tails::tail_causal`; `refresh_climate`, `fill_edifice_pits`, `breach_belt_pits`, coast hold, `river_carve`, glacial pass | **Opus xhigh** / Opus high | I-1 to I-5, I-9, I-10 as tests, I-2, I-3 and I-10 on a world that was run; an order rule per move; §5 evidence, timing also with the ice off; the share of river cells under the channel threshold and the maars that moved; check at step time that I-8 holds where stage 26 moves the flood-basalt row | every app world |
| C-3 | RX-02 / Q-8 as a measurement: river cells the coast hold lifts, before and after C-2. **Done inside C-2, by its lane;** the row keeps the bar | measure only | Sonnet high / Sonnet high | the count, and the DEM coast metrics not worse; no exemption code if the count is 0 | nothing |
| C-2b | **A world with domes off and maars on has a test** (the C-2 verifier's surviving mutant: the water sites unknown on such a world). **Done inside SW-1** | `cartalith-engine/tests/stage_reference.rs::causal_no_river_runs_through_a_maar`; the stage `water_sites` | Sonnet high / Sonnet high | the verifier's mutant turns it red | nothing |
| OG-11b | F-04 and F-14: flank pits wrap on world maps; dry craters read the classifier's ocean, through one open-sea helper that OG-11c shares. Also read whether `EdificeFrame::from_volcanic_field` recovers a volcano across the seam as two (the review did not verify it). FR-1: `edifice_pit_fill` must be handed `world`, and `dry_active_craters`, its own stage since the C-2 preparation, the ocean. Behind `gen.seam_fit`; SW-2 switched it on (Ruling LC item 44) | `fill_edifice_pits`, `fill_edifice_flank_pits`, `dry_active_craters` | Opus high / Opus high | seam test; count of changed cells; how many baseline worlds have an ocean that misses the edge rows; lake counts, beside the parked row; OG-10 | wrapped worlds; worlds whose ocean misses the edge rows |
| OG-11c | F-05 / O-09: the belt breach wraps, with one ocean rule: below-sea cells connected (with wrap) to a pole row, or in the largest below-sea component. Wrapping alone does not fix it, and the "largest" rule alone would fill a second sea. Lake loss itself stays parked. FR-1: the open-sea flood stands inside the body of `late::late_belt_breach`; it becomes one product, `open_sea`, made by one function and read by the breach and by `dry_active_craters`. Behind `seam_fit` on a planet and `largest_sea_open` on a region; SW-2 switched both on (Ruling LC item 44) | `breach_belt_pits` and the S22 open-sea flood in `generate_terrain_inner` | Opus high / Opus high | count of cells whose open-sea flag changes; lake counts before and after; OG-10 | wrapped belt worlds |
| C-4 | Q-9: relief outside the drawn belts reads the rock (Ruling LC item 7, Q-9). **Built, mended, checked twice, approved (Ruling LC items 57 and 58, and item 59 with the larger rises and the rock steps) and on since 2026-12-26** (`gen.relief_reads_rock`, the tenth key of `R15_FIXES`; `cartalith-native/docs/evidence/refactor-r1.5-c4-on-2026-12-26/`). It reads the rock of the belt's stage 6 column (`BeltBeds::erosion`), **not `resistance_field`** as first planned: that field holds plates and ages, not beds. The dissection at the margins still reads no rock. **Figures of the second check** (`cartalith-native/docs/evidence/refactor-r1.5-c4-verify2-2026-12-26/`): the largest rise is 283 m on a region (seed 2113) and 312 m on a planet (seed 2122), not the 84 and 133 m the build named; the land's middle height stays within 2 % on every world tried but seed 2 (+2.1 %) and seed 2114 (-2.7 %); where hard rock meets shale outside the belts new steps one cell wide appear, on up to 9 % of the contacts in general and 18 % on the worst map (seed 2104, 800 km, 2 048 cells) | `cartalith_terrain::country`, `orogen_relief_stage` | **Opus xhigh** / Opus high | own bars; **flag** overlaps with the CB-8 moat, lake loss and BR-6 (parked) | every app world with relief outside the belts |
| C-5 | Volcano ageing (CO-1, CO-3, CO-5) behind `volc.age_weathering`, including the deep-zoom furrows. NQ-6 is built with it, in the stage `late_kinds` that the C-2 preparation cut out. **Approved on its pictures (Ruling LC item 35):** a caldera that has filled in with age may drain, so a very old supervolcano may lose its lake (exception to Ruling DJ item 3; younger ones keep theirs); **lava domes are capped at 300 m on every world, whole planets included, as a fix with no switch** (planets drew them 9 to 11 km high), so this step moves worlds with its switch off. To be switched on in SW-1 (owner's decision, item 35), once the moved settlements are traced to the terrain (traced by the lane and confirmed by its check: the ground is the whole cause, the traced river lines included) | `Edifice::new`, `Edifice::add_at`, `stamp_one_volcano`, `reprofile_calderas`, `stamp_supervolcano`, `late_kinds`, `edifice_furrows`, `render::add_tile_furrows` | **Opus xhigh** / Opus high | I-7, I-8; frames at x1, x4, x16, x64 | every app world with volcanoes |
| **OG-2** | **Owner sees CO-1's frames** (Ruling LC item 11) | — | — | **answered (item 35): approved**; C-5 is on since SW-1, so C-7 may start | — |
| C-6a | Crater calibration sheet: own age and setting against dated real craters, with sources | read and compute only | Opus high / Opus high | `cartalith-native/docs/evidence/refactor-r1.5-c6a-2026-12-21/CRATER_CALIBRATION_SHEET.md` to the owner | nothing |
| **OG-3** | **Owner reads the calibration sheet** before any constant is pinned (Ruling LC item 11) | — | — | **approved**, next row | — |
| OG-3 answer | **Approved 2026-12-22 (Ruling LC item 20):** the sheet's rule and constants; the starting depth corrected in C-6b behind the same switch; `crater.age` becomes the wear speed; ages stay evenly spread. C-6b measures depth in the finished map, and is judged by the sheet's section 6 bars | — | — | — | — |
| C-6b | Craters by own age and setting (CO-4) behind `crater.own_age`, with the sheet's rule and constants (its section 4); the starting depth corrected to the measured size law; `crater.age` sets the wear speed, never zero (`DECISIONS.md` §7l-i, amended): 0.50 is the default and the measured speed, and a stored 0 is the slowest wear. **Constants since Ruling LC item 34 (the owner chose variant A, which replaces item 20's):** share left after settling 0.59, settling time 0.02 Myr, quiet ground 1 m/Myr, mountain belts 180 m/Myr with the belt weight squared, rims fading 0.13 per Myr, a new crater's depth blended from the simple to the complex law between 2 and 4 km (item 29), realistic depth with nothing added for the eye, the slider's reach a quarter to four times (item 29). Bar 2 is set again for them (`refactor-r1.5-c6b-2026-12-22/README.md`). Fewer crater lakes is accepted as realistic. CO-10 levelling spares craters. FR-1: `OrogenRelief::belt_weight` is `Some` only with `hypsometry_earth` today; keep it whenever the relief stage ran, so that `None` means "no relief stage", never "quiet ground"; `relief::remap_land` is handed `impact_field` | `stamp_craters`, `stamp_one_crater`, `crater_degradation_tau`, `level_land` protect mask | Opus high / Opus high | **the nine bars of the sheet's section 6, bar 2 as set again:** its 16 rows, setting, order, young stays sharp, depth the same at every grid and never over a fresh crater's (measured in the finished map), nothing else moves, crater lakes reported, CO-10, frames. §5 evidence; D-2 test for `level_land`; OG-10 | every app world with craters |
| SW-1 | **One combined switch-on of C-2 (with LC-31), C-6b and C-5** (Ruling LC items 31, 34, 35, 38, 41 and 43): the default in `params::defaults`, the hidden `PARAMS` row, `NOT_OFFERED`, `EXCLUDED`, `JS_PATHS` and `R15_FIXES` for `gen.causal_tail`, `crater.own_age` and `volc.age_weathering` together (D-2), with the load rule. With it: a world records how its volcanoes were stamped (`WorldState::volcanoes_aged`), so the zoomed tiles and exports of an old project follow its ground and not the switch; and tests for the wiring of C-5, C-6b and LC-31. The records are taken once on the switched tree (§2); no ruled bar was re-pinned. **Timing (OG-7), quiet PC: 1.9 % slower at 800 km, 3.9 % on the planet, 4.9 % with the ice off.** The branches `r1.5-c2-on`, `r1.5-c5-on` and `r1.5-c6b-on` are superseded and never merge | `params.rs`, `param_catalogue.rs`, `params_mapping.rs`, `stage_graph.txt`, `LithoSource::of` | Opus high / Opus high | every changed expectation listed with its reason; every recorded number holds again with the three forced off; a ruled bar that fails is not re-pinned (OG-5); an old save opens as it was made and regenerates with the fixes on (item 1) | every app world |
| SW-2 | **The switch-on of the date line fix and the open sea** (Ruling LC items 43 and 44): `gen.seam_fit` (LC-32, OG-11b) and `gen.largest_sea_open` (OG-11c) together, as SW-1 did it: default, hidden row, `NOT_OFFERED`, `EXCLUDED`, `JS_PATHS`, `R15_FIXES`. **Regions do not move**, but for a rare one whose largest sea touches no side. **Still held by no test** (`refactor-r1.5-lc32-verify-2026-12-23/README.md`, section 11): rivers and dry craters in the region's test, a dome in the owner's test, a test through `LodSnapshot` | `params.rs`, `param_catalogue.rs`, the records with a planet in them | Opus high / Opus high | as SW-1; regional maps identical but for a region whose largest sea touches no edge | every whole-world map; hardly any region |
| SW-3 | **The switch-on of the sediment cover, the beds a rebound lifts, calderas below the sea and towns on the world's own rock** (Ruling LC items 43, 49, 51, 53 and 54): `gen.geology_cover` (C-10), `gen.rebound_lifts_beds` and `civ.rock_column` (C-8) and `gen.collapse_below_sea` (C-9) together, as SW-2 did it: default, hidden row, `NOT_OFFERED`, `EXCLUDED`, `JS_PATHS`, `R15_FIXES` (nine keys since). **Named SW-2 in its commit message, in the decision entries of `DECISIONS.md` §7p and in `GENERATION_PARAMETERS.md`, where SW-2 is the date line's switch-on above; this plan calls it SW-3.** FX-10d, OG-11d and the look's and the windows' second rounds were joined in the same tree. **Named to the owner and accepted (Ruling LC item 53):** the arches' highest ground 1 to 4 % lower on the maps measured and 10 % at worst, their middle heights lower where soft beds cover them; all land changes once at the next generation. **Not in item 53, accepted by the coordinator only or not yet named:** planet 24601 feeds 0.76 times the people of the old label (bar 0.8), the median slope of small maps that lie wholly in a forearc falls by up to a fifth, and the drawn map keeps its old rock tint (`OUTSTANDING_WORK.md`, GF-9). **A project saved before the rock model has no `geology_model`, which loads off, so it gets neither sediments, own rock nor sunken calderas when generated again** (`OUTSTANDING_WORK.md`) | `params.rs`, `param_catalogue.rs`, `params_mapping.rs`, the records of every world | Opus high / Opus high | as SW-1; with the four keys off the same binary gives FX-10d's joined values | every app world, once |
| LC-31 | **Rivers cut less deep on flat ground (Ruling LC items 31, 38 and 41), in the causal order only.** The reference lowers a bed by a fixed share of the height scale at every cell, 3 to 34 m on the worlds measured, so level land gets a trench, deeper the closer the map. Here a bed falls by the river's discharge and the distance (Lacey's regime slope), lies a river's depth under its banks (Leopold and Maddock), a valley is as wide as its river is there, and a last diagonal step to the sea is open. The belt breach opens valleys that step over a corner instead of reading them as hollows and filling them. Today's order is unchanged. **Bar 3b is missed and told:** closed hollows over 20 m are 2.6 % more than C-2's, pockets of one to four cells beside a channel | `cartalith_hydrology::carve_graded_network`, `RiverGrade`; `cartalith_terrain::orogen::breach_belt_valleys`; `stages::Causal` | **Opus xhigh** / Opus high | the ten bars of `refactor-r1.5-lc31-2026-12-22/README.md`; its pictures drawn by the app's own river drawing (approved, item 41; no drawing step follows, item 39) | every app world with rivers, once SW-1 is in |
| AK-1 | **The atlas key follows the land.** An opened old world and its regenerated version shared one key while the land differs, so a bake would have kept the old land's tiles. The key now holds a digest of the heights (`field_digest`), so sculpting, erosion, undo and a turned map move it too. Once, every existing key changes; nothing is deleted, and an orphaned key keeps three small files (`OUTSTANDING_WORK.md`, small finds) | `bake_bridge.rs::world_key_signature`, `field_digest`; `WorldGen::land_digest` | Opus high / Opus high | a mutant: an old save regenerated with a fix keeps no tile of its old land; the key differs between the two worlds | atlas tiles of regenerated old worlds |
| C-7 | Young volcanoes after the ice (CO-2) behind `volc.young_after_ice`, **only if OG-2 approved**, last and alone. FR-1: first an identity commit that splits plan from stamp inside `stamp_volcanoes_provinces_traced` (plan every edifice, then stamp in the same order), then the split on `years`; the planning copy changes the signatures of S10 to S14. **Built, sent back twice, passed by its third check, and on since 2026-12-27, Ruling LC item 60** (`volc.young_after_ice`, the eleventh key of `R15_FIXES`; `cartalith-native/docs/evidence/refactor-r1.5-c7-on-2026-12-27/`). As built the ground without the young cones is made from the land before the ceiling (K9, K10), because the ceiling cannot be undone, and a cone raises the ground by its own thickness and fills no valley (`CAUSAL_ORDER_DESIGN.md` §3.3) | stage 6 split | **Opus xhigh** / Opus high | I-6; §3.3's five duties (`CAUSAL_ORDER_DESIGN.md`) | every app world with young volcanoes |
| C-11, C-12, C-13 | **The volcanoes' height, no town at a living crater, and the sea's depth** (Ruling LC items 61, 62 and 67 to 72), with the lava's course and the lava of every style. **Built, checked three times, mended, and on since 2026-12-27** in one commit (`cartalith-native/docs/evidence/refactor-r1.5-volcano-golive-2026-12-27/`). The check of the switch-on found lakes in living craters on 2 of 50 worlds; mended 2026-12-28 (section 7 there): a young cone stands on the floor of an old caldera, and a crater closed off under the sea is dried too. C-11 and C-13 go together: the limit alone sinks the islands of maps with a deep sea. S6b (`relief::frame_as_drawn`) settles the sea level and the land curve on the volcanoes as they were drawn, so that a lower one moves its own ground only | `relief.rs` S6b, S8; `volcano_piles`, `sea_floor`, `lava_flows`; `crater_zone` | Opus xhigh / Opus high | every gate with the switches off; the bars of the three checks; no lake in a living crater | every app world with a high volcano or a deep sea; every look where lava lies |
| C-8 | RX-04: civilisation reads the rock column (`geology`) instead of `build_lithology`; a stored civilisation is kept, only re-populate changes (Q-3). Behind `civ.rock_column`, off until SW-3. Its first half, behind `rebound_lifts_beds`, off until SW-3: a rebound lifts the bed boundary with the land. **Fault 5b is settled:** single cells move by up to 673 m because other rock gives other runoff, a river takes another cell and the carve follows it. **Both stayed off until the column had its sediment cover (Ruling LC item 43):** the inside of continents was granite, so a planet would have lost a quarter to half of its rural people. They went on with C-10, in SW-3; the switch-on list, with the two tests that then change, is section 7 of `refactor-r1.5-c8-2026-12-23/README.md` | `compute_civilisation`, `cartalith_civ::civ_lithology`; `cartalith_erosion::lift_column` | **Opus xhigh** read, then Opus high / Opus high | GT-bench civ; settlement and resource maps before and after; old-save open shows the stored civ | `civ=` on every app world, once on |
| C-10 | **The continents wear their sediments** (Ruling LC item 43; called C-8b in C-8's README, section 8). `build_geology` lays granite wherever ground is not low, and planets are 47 to 80 % granite where the Earth has 20 % crystalline rock. Sandstone, limestone and shale become the rule inside continents and bare basement the exception, drawn in the planet's own kilometres. Behind `geology_cover`, a struct field, off until SW-3. Two beds are enough. **The check sent it back once:** a cut into a hill began at the wrong bed, and a basement-cored arch showed no basement where it was low; both mended (the arch is worn by how far its belt lifted it, 2.2 m for each metre it stands). Left, as rows: the erosion knows two beds and the map all; arches may wear 2.5 to 3.9 km of cover on a 3 200 km map. **Approved to go live once its checks have passed, the mountain belt bars first; if the mountains get worse it goes back to the owner (Ruling LC item 49).** **Its switch-on, SW-3, took `rebound_lifts_beds` and `civ.rock_column` with it** (and C-9's), so the records moved once; the list is section 8 of `refactor-r1.5-c10-2026-12-23/README.md` | `cartalith_terrain::geology` (`build_geology`), a stage of its own before the relief | **Opus xhigh** / Opus high | rock shares by area against GLiM on planets and regions; the same planet at two resolutions alike; lakes and closed hollows counted; with the switch off every record equal | every app world, once on |
| C-9 | **A caldera that collapses below the sea comes back as a flat floor one metre above it** (found by C-5; `refactor-r1.5-c5-2026-12-22/README.md`, "Found on the way", 4). The coast hold (S24) lifts all ground that was land when the heights were levelled (S12); the collapse (S13) comes after that. Today 7 calderas and 2 961 cells on the archipelago (seed 24601) and 11 and 3 881 on the island world (seed 8). **Not the same cause as ice that cannot open a fjord** (Ruling LC item 22), as the row first said: the lane and its check both found it wrong. Ice takes at most 8 cells of a world below the sea, by at most 1 m (the lane, 20 worlds), and at most 5 land cells by at most 1.8 m (the check, 10 other worlds, 66 to 74 degrees and 62 to 80), so the hold cannot be what stops a fjord; one fix does not serve both (`OUTSTANDING_WORK.md`, the fjord row). **A second fault stood behind the hold:** the collapse took the cone's drop as stamped, though the ground had been pressed and levelled since and cones stand on each other, so floors lay 5 km under the sea in the median of the archipelago. **Behind `collapse_below_sea`, a struct field with no `PARAMS` row until SW-3:** a floor is a bay where the rim is open and a lake where it is closed, at most 300 m under the sea (Ruling LC item 51), in the order of its own depths. **Pictures first** (OG-10), at x1, x4 and x16 | `stages::late::coast_hold` (S24), `volcano_kinds::{reprofile_calderas, calderas_below_the_sea, settle_calderas}` (S13 finds the floors, S24 sets their depth) | Opus high / Opus high | §5 evidence; the count of such calderas and cells before and after on the 20 worlds; the DEM coast measures and the hypsometry curve not worse (Ruling IH); OG-10 | worlds with calderas that collapse below the sea (12 of the lane's 20), and by the rivers that no longer cross the old plain |
| RX-06 | The early sea-level estimates (`sea0`, and `sea_for_scale` in the volcanoes and in the craters) measured against the final level. **Measured: within 0.05 % of it** on 40 worlds of 800 km, and as close on 3 200 km windows and planets in both orders; no change, no code (OG-8) | measure only | Sonnet high / Sonnet high | numbers to the owner (OG-8) | nothing |
| NQ-5 | A saved heightmap with a cell that is not a number opens, is repaired from its neighbours and warns with the count. **Temperature and rainfall cells too** (Ruling LC item 22). First measure today's behaviour. **Two halves.** First `cartalith-io`: the repair function; a cap on what `read_entry_bytes` reserves (a damaged ZIP64 size aborts the process today); and the three missing tests (a wrong CRC refused by the save reader and by the pack reader, a non-ASCII member name carried). Then the wiring in `cartalith-godot` and the shell, after FX-08a and the shell steps, which touch the same files. **The repair runs before `build_water_bodies`**, or OG-11a's finite-height assert panics on such a save | `cartalith-io/src/project.rs`, `cartalith-assets`; then the project-open path (`civ_from_project`'s caller) and the shell's open message | Opus high / Opus high | a damaged fixture opens, a sound one opens byte-identical; GT-save; a mutant per test | only damaged saves |
| NQ-6 | Domes and maars may be sited near a world map's seam. **Built with C-5**, so wrapped worlds move once and the owner sees one set of frames | `late_kinds` gains `world` | Opus high / Opus high | seam test; count of kinds per strip; OG-10 | wrapped worlds with such volcanoes |
| OG-11d | L-13: one name and one size test for a lake across the seam, a label on each visible half. A user's rename of a generated label is keyed `class\|name\|x\|y` (`label_bridge::auto_key`), and the name moves when sizes shift; **the key is the edit's origin and is never filed again**, and `label_bridge/lake.rs::settle_lakes` works out from the origins which edit each label shows, never on another lake (user data, NQ-2). **The first form lost a name or put it on another lake when a world change was taken back; its check turned it down, the second form's check found none.** No switch: `LabelBridge::joined_lakes` is saved only on planets and only when true, so an older project keeps its older count. Approved on its picture (Ruling LC item 54) | `lake_features_styled`, `label_bridge::line::lake_cells` | Opus high / Opus high | renames survive on an old project; OG-10 | on wrapped worlds with such a lake: its name and those of all smaller lakes |
| LC-46 | **The map's look** (Ruling LC items 46 to 48; the study is `world-look-study-2026-12-23/README.md`, changes G1 to G3, C1 and C2). Drawing only: Natural Vibrant takes the "rich" palette and Satellite relief keeps today's land colours by name; its sea is coloured by depth in metres (200, 3 000, 6 000); plains stay calm on zooming (the lowest relief strength no longer counts per kilometre), planet mountains lose their flat tops with Ruling JU's cap of 0.1 kept, and no colour speckle is finer than a few picture pixels. **The pale edge along the coast is in it**, approved on its pictures (item 48), and the styles built on Natural Vibrant (Ink, Watercolor, Print, Atlas, Cel / Toon) follow. **Second round** (the check's small faults): a parameter that the picture is drawn from draws it again without a Generate (`WorldGen::drawing_key`), and the coast edge and the sea's shades look across a planet's date line (`render::across`) | `TerrainAppearance::with_look`, `render::rich_palette`, `render::sea_ramp_by_metres`, `RenderCtx::coast_edge_at`, `render::zoom_detail_km_law`, `cartalith_terrain::amplify`, `render::land_grain_at` | Opus high / Opus high | the study's bars (its section 4); 800 km maps keep their relief; OG-10 | tiles, exports and frames of saved maps too; no land |

Block-D rollback notes:
- **C-2, C-4, C-5, C-6b, C-7, and C-11 to C-13 with the lava:** revert the switch-on commit. For C-4, for C-7 and for the last group that is one commit each; a world made with it keeps its land.
- **SW-2 and SW-3:** the same. A world made with them keeps its land and its rock column.
- **C-8:** its two switches went on in SW-3, so reverting SW-3 turns them off; a civilisation placed on the column keeps that rock whatever the switch says.

### 3.4 RR: the proof tools, then re-record every baseline, once (8 steps)

**Merged:** all 8.

| Id | What | Model | Gate |
|---|---|---|---|
| P-1 | **Built, checked twice and finished 2026-12-28 (`refactor-p1-verify-2026-12-28/`; the three holes the second check found for T5 are mended): `cartalith-native/tools/move_check/`** (Rust with `syn`; the head of its `src/main.rs` says how a step uses it; what it cannot see: `cartalith-native/docs/evidence/refactor-p1-2026-12-28/README.md`). **A tool that proves a move.** Every item a commit takes out of one file stands in another **with the same tokens, attributes included**. Visibility may only widen and is printed. A path may change only by the step's written prefix map. Every name the item uses that the workspace defines more than once, every glob import in the new file, every `env!`, `module_path!`, `include_str!` and untargeted `log::` call, and every static is printed and must be in the step's list. The `cfg` of the surrounding `mod` and `impl` is part of the item. An item with no twin is red unless listed as deleted. A second mode compares exact test names, ignored ones and doc tests with the parent and a written rename list. It fails on what it cannot parse. With it a compact clippy list, committed | Opus high / Opus high | the twelve mutants of PREP-F §4.3 red; a commit against itself green |
| P-2 | From RR-1, brought forward, test files only: `export_digest::with_ctx` classifies as the live export does (`water_bodies_floored_balanced`, `shore_field_forced_with`; L-08), and the four clippy warnings of the R2-0 gate files are fixed | Sonnet high / Sonnet high | GT-export recorded twice, equal |
| P-3 | **Three gate repairs:** the Android check in the gate set; no gate passes on an empty or shorter output; a probe run records the hash of the `.dll` it loaded, and for a Rust step the parent's and the step's differ (the same one is red; a different one proves nothing by itself, so the runner also refuses a library older than its source). Also one `APP_VERSION` constant in the engine for the five `env!("CARGO_PKG_VERSION")` sites | Sonnet high / Sonnet high | one mutant per repair |
| RR-1 | The engine records, after P-2: GT-par names, GT-coast, GT-bench CPU and GPU, GT-base, GT-switch, GT-world, GT-save, GT-func, GT-has, GT-export, GT-info, GT-lod (three processes), GT-time, GT-lint (as configured and capped, against P-1's committed list), GT-deny, into `refactor-rr-2026-12-28/` (its README has the table a builder copies from) | Sonnet high / Sonnet high | each recorded twice and stable |
| RR-2 | GUI records: every probe of `run_probe.py`, three forms, two runs each; new masks; new check-line sets. The first reference frames since SW-1 (GT-frame). Built otherwise: recorded twice, the second is the reference; 18 of its 23 cells with frames gate their pixels | Sonnet high / Sonnet high | two runs agree under GT-frame |
| RR-3 | The baseline README for RR. **Finished 2026-12-28** (branch `r2-frame-t1`): `refactor-rr-2026-12-28/README.md` | Sonnet high / Sonnet high | document |
| RR-4 | **Our own standard (Ruling LE), after the owner approved every world-mover.** **Finished, checked, merged 2026-12-29** (`rr4-records`): `refactor-rr4-2026-12-28/README.md`. Built otherwise: the tests of class (c) are marked, not deleted; they go with RR-5. What it was: **Needs T1.** Sort the golden-named tests (621 names: R0's 619 and the `libm::pow` and `libm::tanh` goldens), and beside them the guards of the HTML path without that word (`stage_reference.txt`, GT-switch's engine dump, `params_mapping.rs`): (a) the app runs the same code at the same settings: the value stays, as a regression record of our own; (b) the app runs it differently: re-record at `params::defaults`; (c) it only tests the HTML path, or the off branch of one of RR-5's 18 switches: goes with it. Add digests at app settings where only (c) covered a stage. A mutant per crate shows that the new records catch what the old ones did. **From the test consolidation** (`refactor-r1.5-test-consolidation-2026-12-28/README.md`): 126 goldens are near twins of another; `params_mapping.rs` has 14 tests of one shape ("a save without key X loads as ...") that are one table; `site::tests::golden_data_is_not_vacuous` compares `x.min(y)` with itself; and the metropolis floor of `timeline::tier_for_population` is held by two goldens of `civ_it` only (`golden_parity_metropolis_recovery`, `golden_parity_settlement_population`), so the rule needs a test of its own if they go | Opus high / Opus high | GT-par by name, with the list of what became of each test |
| RR-5 | **The HTML path goes (Ruling LE), in three parts.** **Checked and merged 2026-12-29:** `refactor-rr5-2026-12-29/README.md`. What the row had wrong: GT-coast did not start from `params::defaults` (its arms set the older switches), and `the_raw_count_tracer_is_still_v210s` stays, because the drawn fault lines still use that tracer. What it was: **RR-5a, the switches:** the reference tail, the switches of `R15_FIXES`, `rebound_lifts_beds`, `geology_cover`, `CivParams::rock_column`, `relief_reads_rock`, `VolcanismParams::young_after_ice`, `height_limit` (with the wide zone of `edifice_pits::dry_active_craters`), `lava_course`, `CivParams::crater_keep_out`, `WorldParams::sea_floor_earth`, **and 18 hidden switches that act only while generating** (owner, Ruling LC item 50: a very old project that is generated again takes today's rules for the land; the list is below the table). **`geology_model` belongs to these land rules too** (a reading of Ruling LC item 50, not a ruling; the owner is asked only if someone objects): PREP (§2.4) sorted the hidden `NOT_OFFERED` keys and lists the other `LOADS_WHEN_ABSENT` keys as staying; `geology_model` is one of those others, yet it has no control (`param_catalogue::EXCLUDED`), loads off from a save that lacks it (`LOADS_WHEN_ABSENT`), sits in the "land" box of `rules_question::BOXES`, and is read by the generation (`stages/substrate.rs`, `stages/relief.rs`), the geological clock (`geo_clock.rs`) and, only with `geology_processes`, the deep-zoom rock detail (`rock_detail_bridge.rs`). First GT-save gets its list of allowed keys. The step edits `param_catalogue.rs`, `EXCLUDED`, `JS_PATHS`, `settle_fixes`, `rules_question.rs` (`BOXES`, `WITNESSES`) and `params_mapping.rs`, and adds the test "a save that still carries a removed key opens". **What a save records stays:** `WorldState::volcanoes_aged` with the un-aged furrows, `CivData::rock_column` with `build_lithology`. **Rules that act on opening stay** (towns, planner, lakes, labels, armies), and so does a switch the user can see. **RR-5b:** `WorldParams::defaults` itself stays, because `params::defaults` is built on it; its doc comment stops calling it the HTML's settings (OG-12). **RR-5c, the documents:** `PARITY_TESTING.md`, `DECISIONS.md` §7p, `ARCHITECTURE.md`, the porting skill. Opening flat HTML saves stays | Opus high / Opus high | every RR-4 record unchanged; GT-save; old fixtures open |

**The 18 switches of RR-5a:** `peak_earth`, `hypsometry_ii`, `hypsometry_il`, `hypsometry_ki`, `hypsometry_kq`,
`geology_carve`; `tect.orogen_gully_irregular`, `tect.boundary_crossing_number`, `tect.planet_window`, `tect.belt_zones`,
`tect.belt_folds`, `tect.belt_causal`, `tect.belt_sheets`, `tect.belt_rock`; `volc.gully_by_kind`, `volc.cinder_floor_cull`,
`volc.super_scalloped_rim`, `volc.maar_water_sites`. Found by field name (PREP §2.4); 13 hidden switches were opened as a sample
and held (PREP-F §2). Before one goes, its readers are read one by one. `volc.gully_by_kind` is off in the app, so today's rule
there is the off branch. `geology_model` goes with them (see the RR-5 row).

P-1 to P-3 and RR-1 to RR-3 move nothing. RR-4 changes only tests and records. RR-5 removes code but no app world may move. Each rolls back by
revert.

### 3.5 R2: structural families (32 rows, 3 of them withdrawn)

Every R2 step is identity. R2's gate is the RR record. Every R2 step moves nothing and rolls back by revert.

**Merged:** T7 (T7-a), T1 with T1-b, T9, X1, T2-b, T2-f, T2-a, H1, T3-0, T3-a, T2-c, and S1's first half (S1-a1).

**Effort, changed 2026-12-26** (owner, in chat: "Xhigh for the refractor of the code itself"; not a ruling). Every agent that
changes code in R2, R3 and R4 is **Opus at xhigh**, pure moves included; this replaces the Sonnet builders of the next paragraph. The owner added the same day:
"xhigh only for the actual code work. Other stuff can be Sonnet or as you see fit." Checks, pictures, records and documents are therefore
Sonnet by default, with Opus high where a missed fault would change worlds; the verifier column below gives way to this.
Documentation, builds by recipe and read-only counts stay on Sonnet.

**Models, changed 2026-12-23** (owner, in chat: "no need to fire up opus for simple tasks"; not a ruling). The Model column reads builder / verifier. A step that only moves code and is proved by P-1's script has a **Sonnet builder**: T2-a, T2-c, T2-d, T3-a, T3-b, T3-c and T3-d (and T1, T7, T9, T3-f, which already had one). P-1, T4, T5-a to T5-e, T5-2 and every step that is not a pure move have an **Opus builder**: T2-b, T3-0, H1, T6, and X1, M1 and S1, which merge duplicates or delete code and are not moves. **Only builders were changed; verifiers stand as written** (T2-c, T2-d and T3-b to T3-d keep an Opus verifier although their proof is the script; the owner may lower them). Borderline, left as moves: T9 (test files between crates) and T3-f (`#[path]` includes). A step that fails its gate twice still goes to Opus xhigh.

**Order** (PREP §3 as PREP-F corrects it; the table is not in this order): T7-a; T1 with T1-b, then T9, one lane, because both
edit `layering.rs`; S1-a1. X1, T3-0, T2-b, T2-f. H1, T2-a. T3-a. T2-c, then T2-d; beside them T3-b, then T3-c. T3-d after T2-d, then
T3-f. S1-a2. FR-2. T5-a0, T5-a1, T5-a2. T5-b, T5-c, T5-e, T5-d, **then T4**. T6. M1 (its asset sites after T5-e, the others
any time after T2-c). T5-2 last, as a step of its own.

**Tests due before a step** (FR-2). They are parts of the named step's gates, not steps, so they are not rows and are not counted:

- **PT-1, before T5-a1: the regenerate check green again.** The four `regenflow` cells of GT-frame have been red since RR-5,
  because the reference saves carry the 34 removed parameter keys. Record those saves anew on T5's parent, into a new reference
  folder with its manifest (GT-frame's rule), so that only those four cells differ from RR-2's; say so in the evidence. From
  here a red `regenflow` is a fault.
  **Built 2026-12-30 (`r2-pt`, `cartalith-native/docs/evidence/refactor-r2-pt-2026-12-30/`):** the four cells are recorded again in `C:/cw/rr_ref/gui3`; `frame_gate.py`
  takes `--ref` twice, the later root's cell standing for the earlier one's.
- **PT-2, before T5-a1: the populated project, built on both sides.** `_resavefix_probe.gd` in build mode, on the parent and on
  every T5 step, the two `populated.ctl` compared member by member. First twice on the parent: members that differ between two
  runs of one commit are named and left out.
  **Built 2026-12-30:** `rr_gates.py ... populated --proj <step's copy> --parent-proj <parent's copy>`.
- **PT-3, from T5-a0: the start values, written down.** §2's fields as literals, in one test of `cartalith-app` that T5-a1 to
  T5-d extend.
- **PT-4, after T5-a2 and before T5-b: undo, keep and colour paint in the gate while T5 runs.** `_announdo_probe`,
  `_undogroup_probe`, `_regenkeep_cases_probe`, `_colourpaint_probe` and `_paintundo_probe` join `run_probe.py`'s `PROBES`. Each
  runs on the parent first; one that is red there is recorded and left out, not mended in T5.
  **Built 2026-12-30:** the five and `_undokinds_probe.gd`, as the gate `rr_gates.py ... keep --proj <copy>`; all were green
  on the parent.
- **PT-5, after T5-d and before T4: the populated project holds every kind of user data.** The builder gains a drawn road, a
  faction and a religion edit, a conflict, a name style, a landmark name, a colour paint layer and a rules answer.
  **Built 2026-12-30**, so it stands before T5-a1: the `populated` gate holds these and the other kinds listed in the
  evidence, through an open and a save and through a Generate with the keep.

| Id | What | Files / symbols | Model | Extra gates |
|---|---|---|---|---|
| X1 | **Merged 2026-12-28 (branch `r2-x1`; `cartalith-native/docs/evidence/refactor-r2-x1-2026-12-28/`), X-07 with it.** Exact duplicates: the design's list (D8 table, `bil_c`, `box_h`, `box_v`), plus X-05 (the two `sample_arr` = `terrain::bil_c` without wrap), X-06 (the three `slope_at`; this reverses design §6.3) and, optionally, X-07 (`blur_once` = `smooth_orogeny`'s pair). Also FU-06 dead code and the **11** unreferenced `#[func]`s of Q-6 (`town_frozen_count`, `timeline_imported_counts` and `ns_can_undo_rename` are called by probes). `um_primary_paths` has one test use since FX-10c (`urban_adapter/tests.rs`): the test moves to `um_primary_paths_reach` with `js_max(SITE_WM, SITE_HM)`. DUP §5 searched the names for dynamic use; repeat it at step time. `sample_bridge::bil_c` joins as identity because FU-01 took terrain's form. Built otherwise: terrain's `box_v` works in bands of 64 rows, so the renderer keeps no scratch buffer the size of the grid. Writes D-9's comments `sample_bridge::bil_c` is done (FU-01); only its guard is left. After FX-10d, which makes the two `d8_table`s equal again. The deleted names also leave `_func_shape_list.txt` | design §4.3; DUP §2.2 and §5 | Opus high / Sonnet high | GT-func per its row; GT-has. Assert `src.len() == dst.len() == w * h` at render's callers (X-03). Render's `box_v` goes **to** terrain's, which allocates 4 bytes a cell of scratch: check the time (OG-7) and the peak memory. X-05's callers keep their empty-grid guards; GT-time (hot code crosses a crate border: `bil_c`, `box_h`, `box_v`, `slope_at`, the D8 table) |
| T1 | **Merged with T1-b 2026-12-28 (branch `r2-t1`; `docs/evidence/refactor-r2-t1-2026-12-28/`).** `params` to `cartalith_engine::params`, with `git mv`; `cartalith-godot` keeps `use cartalith_engine::params;`. The **nine** `params.rs` `#[path]` includes (seven test programs, two examples; twelve before the test consolidation) are rewritten in the same commit, with `gui_text_words.rs`'s `include_str!` and `city_states_section_mutant.py`. **T1-b:** `with_call_args` and `reference_grid_h` follow into the same module; `lib.rs` imports them, so their users stand as they are | `params.rs` | Sonnet high / Sonnet high | GT-layer; the test names of every moved test |
| T9 | **Merged 2026-12-28 (branch `r2-t1`; `docs/evidence/refactor-r2-t9-2026-12-28/`).** Break the gpu dev-dependency cycle; turn on layering rules. `tests/affordance.rs` and both examples go to civ; of `tests/multi_gpu.rs` only the one test that calls `generate_terrain`, to `cartalith-engine/tests/integrated_gpu_8192.rs`; the file stays with `timing_harness.rs`. After FX-10d. Joining `crate_layering.rs` into `layering.rs` waits for the owner's yes (OG-12). The moved test names `wgpu::DeviceType`, and rule 6 keeps `wgpu` out of `cartalith-engine`: it compares `format!("{:?}", d.device_type)` instead. `layering.rs::an_upward_dev_edge_fails_and_a_stale_allowance_fails` lost its stale half and is `an_upward_dev_edge_fails` | `cartalith-gpu`, `cartalith-engine`, `cartalith-civ` `Cargo.toml` | Sonnet high / Sonnet high | GT-layer active rules |
| T7 | **Merged 2026-12-28 (branch `r2-t7a`, `cartalith-native/docs/evidence/refactor-r2-t7a-2026-12-28/`).** **T7-a**, two commits: the whole `mod tests` to `src/tests.rs`, so that no test changes its name; then the journey planner (`jp_fatigue` to `jp_auto_stage_picks`) to `src/journey.rs`. About 20 000 of 31 875 lines. No further split unless a block is closed. The move mends the doc comments that name `cartalith-civ/src/lib.rs`. Merged only when no open branch has edits in that file. D-9 binds it | `cartalith-civ/src/lib.rs` | Sonnet high / Sonnet high | GT-bench civ; GT-base |
| T2-a | **Built, checked, merged 2026-12-29 (`r2-t2a`; `cartalith-native/docs/evidence/refactor-r2-t2a-2026-12-28/`).** Water wrapper: `sea_live_bridge::water_bodies_at` with `water_bodies_floored_balanced` to `cartalith_civ::water`. Identity (L-01). L-05, L-06 and L-07 are OG-11a and are never folded in here After FX-10e | §4.2 | Sonnet high / Opus high | GT-world; GT-time (hot code crosses a crate border: `water_bodies_at`, `water_bodies_floored_balanced`) |
| T2-b | **Merged 2026-12-28 (branch `r2-t2b`, `cartalith-native/docs/evidence/refactor-r2-t2b-2026-12-28/`).** `gen_watch` hook (D-7, §4.2) | `compute_civilisation`'s 14 marks | Opus high / Opus high | a desktop test with a capturing `log` logger: `record.module_path() == Some("cartalith_godot::gen_watch")`, target `cartalith-gen`, the 14 marks in order |
| T2-f | **Merged 2026-12-28 (branch `r2-t2f`, `cartalith-native/docs/evidence/refactor-r2-t2f-2026-12-28/`).** The tail is an argument and the head stays in `generate_terrain_inner`, which `stage_graph.rs` reads. Owner, 2026-12-27, Ruling LF item 6. Split `generate_terrain_inner` into a head (S1 to S18) and the tail, so that a zoom tile can later get its hand-down record by running the head again, with no change to the save. The head returns what S6, S12, S14 and K10 take by value today (`belt_env`, `belt_weight`, `cover`, `land_curve`, `caldera_floors`, and `held_curve` once the sea depth is in). A flag keeps them; with it off, as every caller has it now, each is dropped where it is dropped today, so peak memory stays the same. Read the stage list again first: the volcano and sea depth switch-on changes S6b. `cartalith-native/docs/evidence/world-scale-preanalysis-2026-12-27/README.md` §4, R-3 | `cartalith_engine::generate_terrain_inner`, `stages/`, `tails.rs` | Opus xhigh / Opus high | GT-world; `stage_graph.rs` unchanged; peak memory and GT-time equal; one test that a head run with the flag on gives the same fields as the world's own run |
| T2-c | **Merged 2026-12-29 (`cartalith-native/docs/evidence/refactor-r2-t2c-2026-12-29/`).** `CivData`: widen visibility in place (identity commit), then move it with its **four** impl blocks (the fourth is in `urban_bridge.rs`), `KeptCiv`, `CivRebuild`, `CivRebuilt`, `SettlementExplanation`, `civ_roster_bridge`, `custom_religion_name` and `faction_rgb_default`, **and the civ half of `regen_keep.rs`** (`PlaceRecord` is a field type of `CivData`). In `cartalith-civ` they are `pipeline`, `faction_roster` and `regen_keep`; `faction_rgb_default` moved here, not at T2-d. The one Godot-typed line of the block in `lib.rs` is cut out first | §4.2 | Sonnet high / Opus high | GT-world (`CivData` fields by four routes) |
| T2-d | **Checked (PASS) and merged 2026-12-29, after RR-5 and T3-b (`cartalith-native/docs/evidence/refactor-r2-t2d-2026-12-29/`, `cartalith-native/docs/evidence/refactor-r2-join1-2026-12-29/`).** The civ driver and its Godot-free helpers, and the Godot-free part of `civ_military_bridge` (`cartalith_civ::pipeline::mil_world`); D-9 binds it. Without the seven functions that take `CivTools` (`civ_rebase_territory_paint`, `civ_commit_territory_paint`, `civ_reset_territory_paint`, `civ_clear_places_state`, `civ_year_loaded`, `civ_polity_move_plan`, `civ_polity_move_apply`): T5-b. With `GARRISON_EXPOSURE_SCALE_MIN` and `_MAX` | §4.1 `lib.rs` sub-table | Sonnet high / Opus high | GT-bench civ; GT-base; GT-time (hot code crosses a crate border: `compute_civilisation`) |
| T2-e | **Withdrawn (owner, Ruling LC item 50).** The civ harnesses stay in `cartalith-godot` and call the moved code; `GODOT_FREE_CEILING` exempts them by name | — | — | — |
| T3-0 | **Built, checked, merged 2026-12-29 (`r2-t30`, `cartalith-native/docs/evidence/refactor-r2-t3-0-2026-12-28/`):** `river_stroke_core.rs` and `export_raster_core.rs`, Godot-free, stand beside the files they were cut from. Left where they are: `AtlasFields` (T3-d) and the composition in `export_render_with`. Seam cuts in place: `river_stroke`'s geometry, `export_raster`'s band export and `with_export_rivers`, `bake_bridge::human_bytes` | §4.3 | Opus high / Opus high | GT-export, GT-lod, GT-frame byte part. **GT-export alone does not prove this step:** it copies `export_render_with`'s composition, so a moved or cut seam in the live method is invisible to it. The step also writes exports through the live methods (`WorldGen::export_raster_png`, `export_image`) on the parent and on itself and compares the files byte for byte. No GT-frame probe does that: `viewerframe`'s frames are the town viewer's canvas, `declutter`'s `*_export_*` frames are the marker overlay over grey, and `exportdialog` keeps only a 5-byte placeholder of its export. `_exportoptions_probe.gd` (headless, not one of `run_probe.py`'s) already writes live `export_raster_png` and `export_image` files under `user://_exportoptions_probe`; run it on both and `cmp` the folders |
| T3-a | **Merged 2026-12-29 (`r2-t3a`, `cartalith-native/docs/evidence/refactor-r2-t3a-2026-12-29/`); checked apart 2026-12-29 (PASS).** `colour_import_tests` stayed (it names `asset_bridge`), `paint_preview_cost` stayed with `paint_bridge` until T5-c. New crate `cartalith-render`: `render`, `pack` (one commit, they name each other), `colour_import`, `adjust`, `print_gamut`, `print_sheet`, `volcano_look`, `export_stream`, `export_options` (pure half) | §4.3 | Sonnet high / Opus high | GT-frame byte part, GT-export, GT-layer; GT-lod's times against the parent (`render::shade`, `pack`: GT-time draws nothing) |
| T3-b | **Checked (PASS) and merged 2026-12-29, after RR-5 (`cartalith-native/docs/evidence/refactor-r2-t3b-2026-12-29/`, `cartalith-native/docs/evidence/refactor-r2-join1-2026-12-29/`).** The point test and the switches are `town_water_core`, the two curves `way_render`, the sampling `sample`. River family, sampling and shading: `river_delta`, `river_field`, `river_meander`, `river_realism`, `river_straight`, `river_stroke_core` (T3-0), `valley_shade`, `sample_bridge`, `town_water`'s point test with `setback_switches`, `way_render_polyline`, `river_render_polyline` | §4.3 | Sonnet high / Opus high | GT-lod, GT-frame byte part; GT-info stays equal; GT-lod's times too (`bil_c`, `coverage`, `pixel_paint`, `valley_shade_field`); GT-func (the order of the `#[func]`s in `river_stroke` and `sample_bridge`) |
| T3-c | **Checked (PASS) and merged 2026-12-29 (`cartalith-native/docs/evidence/refactor-r2-t3c-2026-12-29/`).** `lod_bridge`, `lod_worker`, `lod_tile_bench`, and `info_tile` with `info_tile_digest` and `gate_world` (`info_tile` names `lod_bridge`, so it cannot go before it) | §4.3 | Sonnet high / Opus high | GT-lod in three processes; GT-info, whose `-p` changes here; GT-lod's times too (`LodWorker::render_tile`); GT-func |
| T3-d | **Checked (PASS) and merged 2026-12-30 (`cartalith-native/docs/evidence/refactor-r2-t3d-2026-12-29/`).** `AtlasFields` moved whole, to `cartalith_render::atlas_fields`; rule 7 of `layering.rs` is on, and its scan names every file it must find. Moves `export_digest` too, and with it ends `gate_world.rs`'s `#[path]` in `cartalith-godot`'s `lib.rs` and the `#[allow(dead_code)]` on both its `mod` lines (T3-c). `export_session` and `export_raster_core` (T3-0: the rivers of an export, the crop, the PNG encoder, the tile writer, the size model, `human_bytes`), then `AtlasFields` out of `export_raster`. After T2-d: `AtlasFields::build` calls `map_river_network` and `civ_river_network`, and T2-a changes its water call | §4.3 | Sonnet high / Opus high | GT-export; GT-func |
| T3-e | **Withdrawn (owner, Ruling LC item 50).** `peak_refit_harness` and `town_river_census` stay in `cartalith-godot`. Layering rule 7 went on with T3-d | — | — | — |
| T3-f | **Merged 2026-12-30, read by the coordinator; nothing to check apart, since no code moved (`cartalith-native/docs/evidence/refactor-r2-t3f-2026-12-30/`): no include could go.** The renderer's and the river modules' second copies (76 of the 124) had gone with T3-a and T3-b; 48 are left, from modules that have not moved: `paint_bridge` 42 (T5-c), `knowledge_service` 5 (T5-e), `substrate` 1 (T4). **The step's text as planned:** **Tests that run twice go (owner, 2026-12-22).** About 300 tests are compiled into several programs because `render_it` and `params_it` (and, until 2026-12-28, `ki_frames`, `mrb_belts` and `volcano_appearance`) include `cartalith-godot` source by `#[path]`. After T1 and T3 they use the crates instead, except the modules that move later (§4.4): those includes go with T4 and T5. Count before and after, by module path: a test may lose its second home, never its last Counted at `0025ffd60`: 129 test names run in more than one program, 309 extra copies. **Partly done ahead of the plan** (2026-12-28, `refactor-r1.5-test-consolidation-2026-12-28/`): `ki_frames`, `mrb_belts` and `volcano_appearance` are modules of `render_it`, `mountain_relief` of `params_it`; 124 names, each in two programs, are left (`tools/dups.py`), all of them this step's. All copies together run for 0.1 s: what the step saves is compile time | the test targets of §4.4 | Sonnet high / Sonnet high | GT-par by name; GT-layer |
| FR-2 | **Fable review 2** (R2 midpoint, FABLE-ALLOWED). **Done 2026-12-30:** `cartalith-native/docs/evidence/refactor-fr2-2026-12-30/FR2.md`, its facts checked in `CHECK.md` beside it. Its corrections are worked into §2, the rows below and §4 | — | Fable high | report (OG-4) |
| H1 | **Built, checked, merged 2026-12-29 (`r2-t2a`; `cartalith-native/docs/evidence/refactor-r2-h1-2026-12-28/`).** `JsMinHeap`, one copy, in `cartalith-jsmath`, below both civ and urban. **The heap only:** the six one-line step costs stay where they are; each is a tie-break risk for no gain (PREP-F §6). Its condition, OG-11a's H-02, is in. Civ and urban gain a debug NaN assert. Erosion's `MinHeap` is a fixed-capacity, branch-light form (Ruling JP): the shared heap keeps its sift and lets erosion preallocate | design §5 H1; `road_dijkstra_multi`, `spheres`, `way_merge::step`, both `path_cost`, `sea_lanes::search`, urban `astar` | Opus high / Opus high | GT-bench civ; GT-base; GT-time (hot code crosses a crate border: the heap's push and pop, `cartalith_civ`'s `MinHeap`, in the road, sphere and sea-lane searches) |
| T4 | Save documents to `cartalith_app::project`: `project_bridge`'s `*Doc` structs, `civ_from_project`, `geology_save`, `substrate`, `legacy_import`, `world_art`, `region_export_zip`; FU-05: one slot list, in Rust, read by the shell (the shell goes on collecting its seven documents at save time). **And the three bodies that hold the save logic become session methods, each with a test that needs no Godot: `project_open`, `project_save_with_documents`, `load_save`** (FR-2: the structs alone leave the logic in `cartalith-godot`). GT-save's Rust half then calls those methods. **After T5-d and PT-5:** `project_bridge` names the editors that T5-b to T5-d move. First cut `conflict_bridge::{anchor_key, anchor_from_key}` out of the glue. The slot list names `poi_bridge::PoisDoc` too | §4.1 | Opus xhigh / Opus high | GT-save, GT-world project-open route; PT-5 |
| T5-a0 | **Built, checked (PASS) and merged 2026-12-30 (`cartalith-native/docs/evidence/refactor-r2-t5a0-2026-12-30/`).** Four items more moved, because the named ones call them or their tests do: `ARCHETYPES`, `archetype_knobs_str`, `preview_land_mask_inner`, `preview_height_field_inner`. New crate `cartalith-app`: the platform helpers (`volume_free_bytes`, `process_resident_bytes_impl`, `preview_world_params`, `preview_checked`, `PreviewArg`, the `PREVIEW_*` constants, `parse_vm_rss_kb`), an empty `pub struct WorldSession` with `new()`, and the field `s: WorldSession` on `WorldGen`, set in `init`. **`WorldSession` is a plain struct owned by `WorldGen`: no `RefCell`, `Rc`, `Arc`, `Mutex` or `Box` around it, and no `Default`** (FR-2). The first step of the app crate, before T4. PT-3's test starts here | §4.1 | Opus xhigh / Opus high | GT-layer; GT-func; GT-frame; GT-android (the Android build recipe accepts the crate) |
| T5-a1 | **The spine** (FR-2 finding 2.1: 91 fields were named by no row; the list is in `refactor-fr2-2026-12-30/CHECK.md`). Into `WorldSession`, under their names, by a script that is committed and can be run again: the world (`gw`, `gh`, `map_width_km`, `sea_level`, `source`, `world`, `seed`, `lat_n`, `lat_s`, `stages`, …), the parameters and rules, `civ` and its slots, the look settings, the caches without a Godot type, `vault`, the pins, the conflicts, the project fields: every field no later row names and that does not stay, 90 today. First the types they need: `WorldSource`, `ValleyShadeTiming`, `LodCtxCache` from `lib.rs`; `RulesAge` with the Godot-free part of `rules_question.rs`; the constants `TERRITORY_ALPHA_DEFAULT` and `ORIGIN_GENERATED`. About 614 method bodies change `self.` to `self.s.` (FR-2's estimate). The script takes a field list, so the step may be two or three commits that each build; the gates run on the last. **No other branch edits `cartalith-godot/src` while it runs.** The run on a throw-away branch, with planted faults, is done: `DRY_RUN_T5A1.md` in T5-a0's evidence says what the brief must carry, and `tools/move_fields.py` there is the script to start from | `lib.rs` and every file with an `impl WorldGen` | Opus xhigh / Opus high | P-1 `self-prefix s` with every `two-places`, `value`, `othertype`, `unprefixed` line explained; 48 `Cell`/`RefCell` fields before and after; PT-1; PT-2; PT-3; GT-frame (all cells); GT-func; GT-save; GT-world; GT-export; GT-lod; GT-time |
| T5-a2 | The helpers the spine frees (131 by FR-2's estimate), as methods of `WorldSession`, text unchanged. A helper moves only when everything it names is in `cartalith-app`; the others wait for their step | as T5-a1 | Opus xhigh / Opus high | P-1 (a move); GT-layer ceilings lowered; GT-frame; GT-func; GT-time; PT-2; PT-3 |
| T5-b | Civ tools, landmarks, GeoJSON apply, timeline, name styles (state only) Also the seven `CivTools` functions named at T2-d, with `PolityMove` and `PolityRefusal`. **FR-2:** the helpers of `name_style_bridge` that name `label_bridge::Joined` wait for T5-c. A second, different `CivView` stands in `way_census.rs`: do not confuse or rename it here. | §4.1 | Opus xhigh / Opus high | GT-world post-op route; GT-frame; GT-func; its fields' start values (rules above); PT-2; PT-3; PT-4 |
| T5-c | Editors: icons, labels and label style, paint, sculpt, infra, measure, undo (`undo_one_with`/`redo_one_with`), selection, `annotation_undo` with `TownTable` Also the Godot-free part of `regen_turn.rs`, and `urban_bridge::rules_pairs`, which `TownTable` calls. **FR-2:** also `HeightLog`, `HeightOp` and `replay_sculpt` from `regen_keep.rs`, which `regen_turn` names (`Flag` stands in `cartalith_civ::regen_keep` already). Also the types `WayUndo`, `WayUndoEntry`, `PromoteUndo` and `SphereRedo` and their fields `way_undo`, `sphere_undo`, `sphere_redo`, so that all undo state moves in one step and `clear_undo` names one side only (decision D4: advice of FR-2, followed unless the owner says otherwise). | §4.1 | Opus xhigh / Opus high | GT-frame; GT-save; GT-func; its fields' start values (rules above); PT-2; PT-3; PT-4 |
| T5-d | Journeys, travel library, bake, the Godot-free core of `bank_site`, the urban session code, the `town_water` cache accessor Also the rest of `regen_keep.rs`. **FR-2:** also `KeptUser` and `RegenReport` with their fields `regen_held` and `regen_report` (decision D4: advice of FR-2, followed unless the owner says otherwise). | §4.1 | Opus xhigh / Opus high | GT-frame; GT-bench civ; GT-func; its fields' start values (rules above); PT-2; PT-3; PT-4 |
| T5-e | Assets (`asset_bridge` with `asset_store`), `knowledge_service`, `param_catalogue`, `world_summary`. `llm_keystore` stays in `cartalith-godot`, beside its Android half | §4.1 | Opus xhigh / Opus high | GT-save (asset file names); GT-func; GT-frame; its fields' start values (rules above); PT-2; PT-3 |
| T5-f | **Withdrawn (owner, Ruling LC item 50).** The app harnesses and tests stay in `cartalith-godot`; GT-bench, GT-base and GT-world keep their `-p` | — | — | — |
| T6 | The shell reaches the engine through `EngineBridge` only: the direct `world_gen.<fn>(` calls in shell scripts (56 outside `engine_bridge.gd`, not counting `has_method` checks and comment lines; the drive scripts under `tools/` are not the shell) go through it, so that one place knows a generation is running. FU-03 and FU-04 moves, now identity by FX-15 and FX-15b'. The paint tool switches to `simplify_keep` only after FX-15d's leg D has run on an arm64 device (OG-9). **Not built (decisions D2 and D3: advice of FR-2, followed unless the owner says otherwise; T6 was approved with both in Ruling LC item 74):** the project document map as push (`project_set_document` on every change; the shell goes on collecting its documents at save time, the slot list in Rust, T4), and auto-populate as a `WorldSession` method (it stays in the script) | the shell, `cartalith-app` | Opus xhigh / Opus high | GT-frame; GT-func |
| S1 | Shell duplicates, in two steps. **S1-a1, merged 2026-12-28 (branch `r2-s1a1`; `docs/evidence/refactor-r2-s1a1-2026-12-28/`):** FU-06's 22 unreached GDScript functions are gone (each name searched again in every tracked text file, and as a name built from parts); what they leave without a reader is in `STATUS.md`. **S1-a2, checked (PASS) and merged 2026-12-29 (branch `r2-s1a2`; `docs/evidence/refactor-r2-s1a2-2026-12-29/`):** DUP's S-01 list and `_pyramid_tiles`, ten families in one commit each; `_write_layers` with `_apply_layer_stack` stays two (its warning differs now). Not here: the separator (FX-13), the menu walkers (S-03), the two fit boxes (S-04), the sRGB threshold (S-05) | the shell | Opus high / Sonnet high | GT-frame |
| M1 | FNV merge (§4.7) and the World Structure formulas (design §4.4) `bake_bridge::field_digest`, in the atlas key, keeps its value for ever. **FR-2:** `lod_bridge::appearance_fingerprint` and `gate_world::fnv` stand in `cartalith-render` since T3, which has no dependency on `cartalith-rng`: merging them adds that edge to `Cargo.toml` and `CRATE_GRAPH_TARGET.md`, or they stay. `cartalith_rng::hash` is made by this step | §4.7 | Opus high / Opus high | one fixed-input test per persisted or generation-feeding site, at today's value; `golden_parity_world_structure` |
| T5-2 | **The designed split, where it pays** (owner, Ruling LC item 50: "Safe first, the full design later"; narrowed by Ruling LC item 79, 2026-12-30, to FR-2's small version). The 641 `#[func]` bodies that name a field hold about 11 300 lines of code (not 21 900: that count took in comments), and about three in four are already "convert, call one thing, convert" (FR-2's sample). A body is thinned only when (1) it changes user data and is not thin: regenerate and keep, undo and redo, the commits of paint, routes and sculpt, journeys (project open, save and load are done in T4); or (2) a gate copies it today: `appearance_rebased`, `export_render_with`'s composition and `build_color_texture`'s loop go to `cartalith-render` as free functions and `gate_world`'s copies are deleted; or (3) it has more than 40 lines of logic and another caller needs it. About 60 to 80 bodies, not all 641. **A body is thinned only together with a test that calls the session method**, one group at a time. The others stay as T5 left them | `cartalith-godot`, `cartalith-app` | set when it is planned | a test per method; GT-func; GT-world; the probes |

**How T5-a0 to T5-e run: the safe way** (Ruling LC item 50; PREP-F §1.3, target B; corrected by FR-2). `WorldSession`
is a plain struct, the field `s` of `WorldGen`, with nothing around it: gdext's own cell already refuses a `&mut self`
`#[func]` while any call runs, and any call while such a one runs, so a second guard would only add run-time panics. Each step
moves the state types as they are, then the fields into `WorldSession` under their present names (they are `pub`: the bodies
in the other crate read them), then the helpers that have become free (208 in all by FR-2's simulation, 21 if the spine is
left out) as its methods, text unchanged. The bodies of the 873 `#[func]`s stay in `cartalith-godot` and change only `self.`
to `self.s.`; P-1 proves it. A `#[func]` keeps its receiver. Nine fields stay on `WorldGen` because they hold a Godot object
(`base` and the eight texture handles). Eight more stay because their type is in a glue file and moving it buys little:
`sphere_cache`, `journey_carry`, `journey_plans`, `jp_river_cache`, `bank_index_cache`, `bank_job`, `market_job`, `ef9`.
`way_undo`, `sphere_undo`, `sphere_redo`, `regen_held` and `regen_report` move too (decision D4, the advice of FR-2).
`vault` moves; on Android its provider calls the shell (`vault_saf.rs`), so the session is not `Send` and no thread is ever
given it. Never `self.s = WorldSession::new()`: the session holds fields with the app's, the project's and the world's
lifetime. The briefs carry FR-2's ten rules (`FR2.md` §2). Where §4 says that a method or "session code" goes to app, read it
this way until T5-2.

### 3.6 R3: optimisation (3 steps)

| Id | What | Model | Gate | Moves |
|---|---|---|---|---|
| R3-1 | The serial floor (Ruling FL item 3), now addressable per stage after T8. One identity candidate from DUP: keep `trace_river_polylines`' result (O-07), after reading it again on the causal order. **First lead (Ruling LC item 77):** S6b, `relief::frame_as_drawn`, makes the volcanoes, craters and sea level a second time on a copy: about 0.6 s of `world40k`'s 1.2 s since 2026-12-21, not measured apart; civilisation is the other 0.4 s (`refactor-r2-t2f-2026-12-28/README.md`). O-11 is dropped: S18 runs only on worlds that do not carve, so the app gains nothing | Opus high / Opus high | GT-world identity; GT-bench, GT-time faster or equal | time only |
| R3-2 | `lod_worker` | Opus high / Opus high | GT-lod; frame byte part | time only |
| R3-3 | Data-layout review: a report, and steps only after the owner's go | Opus high | — | nothing |

- More candidates for R3, none measured: OUTSTANDING_WORK "Performance, GPU and memory", from `rust_performance_repository_audit.md` (2026-12-26).
- `Router::route` is the parked CB-T row (Ruling LC item 2), so it is not an R3 step.
- Every R3 step rolls back by revert.

### 3.7 R4: close-out (4 steps)

| Id | What | Model | Gate |
|---|---|---|---|
| R4-1 | Documents: `ARCHITECTURE.md`, `README.md`, `CRATE_GRAPH_TARGET.md` (§3 superseded by this plan's §4.1), `CODEBASE_INVENTORY.md` cut, `STATUS.md` | Sonnet high / Sonnet high | prose matches code (each claim names a symbol) |
| R4-2 | `[workspace.lints]`: panic denial in production (`RUSTGIS_STUDY.md` §8), clippy as configured clean | Sonnet high / Opus high | GT-lint as configured exit 0 |
| R4-3 | **Fable review 3** (FABLE-ALLOWED) | Fable high | report (OG-4) |
| R4-4 | **Before the first APK after the refactor: reinstall Godot's 4.8 Android build template** (`ANDROID_BUILD_SCOPE.md` §3.14, step 1). `cartalith-native/godot-project/android/.build_version` read `4.7.2.stable` on 2026-12-22 (the folder is not in git), while `STATUS.md` says the template is 4.8; unzip `android_source.zip` of the 4.8 export templates into an empty `android/build/`, write `4.8.stable` into `.build_version`, keep the `.gdignore`. Builds only on the owner's word (`godot-project/android/`) **Was due before the builds of Ruling LC item 48; which checkouts have it: `STATUS.md` "Codebase refactor"** | Sonnet high / Sonnet high | `.build_version` reads `4.8.stable`; a trial export logs no `ERROR` line; the `.so` in the APK is not 0 bytes |

**Step counts per phase** (counted 2026-12-30 by the rule below, from the table rows by script):
- R2-0: 13 steps.
- T8: 4 steps (FR-1 included).
- R1.5: 81 rows (80 to build, since FX-05 is withdrawn; C-3 is done inside C-2, NQ-6 with C-5 and C-2b with SW-1) and 2 owner-gate rows
  (OG-2 and OG-3, whose answer row is not counted either):
  - block A: 6;
  - block B: 17 (FX-05 included);
  - block C: 24;
  - block D: 34, with the joint row of C-11, C-12 and C-13 (OG-2 and OG-3 counted separately; FX-10e new in pass 9, SW-3 new in pass 10).
- RR: 8 steps (P-1, P-2 and P-3 new in pass 9).
- R2: 32 rows, 29 steps (T2-f added 2026-12-27; T5-2 new; T2-e, T3-e and T5-f withdrawn; FR-2 included; T5-a split into
  T5-a0, T5-a1 and T5-a2 on 2026-12-30, FR-2).
- R3: 3 steps.
- R4: 4 steps (FR-3 included).
- **Total 145 rows, 141 to do or done** (FX-05, T2-e, T3-e and T5-f withdrawn). **The rule:** a step is a table row in §3.1 to §3.7 that is not an
  owner-gate row (OG-2, OG-3, "OG-3 answer") and not withdrawn. Whether each is done is in `STATUS.md`, not here; the count of
  merged, built and open steps is in `STATUS.md`'s refactor entry, counted with this rule.

---

## 4. The review's open gaps, closed at the code

### 4.1 Where every `cartalith-godot` source file goes

`cartalith-godot/src` holds 126 `.rs` files. Of those, 112 are top-level and 14 sit in the subdirectories
`city_state_bridge/`, `icon_bridge/`, `label_bridge/`, `landmark_bridge/` and `town_layout_bridge/`. The count comes from
`find crates/cartalith-godot/src -name '*.rs' | wc -l` in `C:/cw/r0/cartalith-native`.

R2-0 added four `#[cfg(test)]` files after that count: `world_digest.rs` (stays), `export_digest.rs` (in
`cartalith-render` since T3-d), `info_tile_digest.rs` and `gate_world.rs`, which those last two share (both there since T3-c).

**Corrected 2026-12-23** (PREP §2.2, PREP-F §3). Line counts and totals below are R0's; the harness rows that say "stays" lost their
target when T2-e, T3-e and T5-f were withdrawn. New files since R0:

| File | Lines | Target | Step |
|---|---|---|---|
| `regen_keep.rs` | 1 445 | civ (about 1 135; there since T2-c as `cartalith_civ::regen_keep`), app (203) | T2-c; `HeightLog`, `HeightOp`, `replay_sculpt` at T5-c, the rest at T5-d |
| `regen_keep_tests.rs` | 757 | with the code each test calls | T2-c, T5-b |
| `regen_turn.rs` | 460 | godot + app | T5-c |
| `rules_question.rs` | 549 | the Godot-free part (`RulesAge`, `BOXES`, `WITNESSES`, the ageing rules) to app, the `#[func]`s stay | T5-a1 |
| `regen_bridge.rs`, `popout_close.rs` | 992, 93 | godot, glue | stays |
| `rock_column_tests.rs`, `seam_wiring_tests.rs` | 279 | the first stays until its calls of `project_bridge` can follow (it reads civ's `pipeline.rs` and `mil_world.rs` too, for `CivData::lithology` and the pass); the second stays | T4 at the earliest |

**How the "Godot" column was produced.** It counts non-comment lines that match any of these:
- `#[godot_api`, `impl WorldGen`, `use godot`, `godot::`, `Gd<`;
- `GString`, `VarDictionary`, `Variant`, `Packed…Array`, `godot_print`.

The line count is `wc -l`. Two hits were opened by hand:
- `fh_r2_baseline.rs`'s single hit is the string "Harness Variant", so the file counts as Godot-free.
- `llm_keystore_android.rs`'s two hits are a real `godot::classes::Os` call, so that file is glue.

**Totals by target, in lines:**

| Target | Lines |
|---|---|
| render | 44 844 |
| app | 30 130 |
| glue-only files that stay | 24 104 |
| `lib.rs` (split, see sub-table) | 31 280 |
| mixed godot + app | 19 417 |
| mixed godot + render | 8 527 |
| render tests | 5 189 |
| app tests | 5 202 |
| civ tests | 4 187 |
| engine | 2 867 |
| mixed godot + civ | 2 568 |
| civ | 1 998 |
| llm | 234 |

**Placement rule.**
- A file goes to the lowest crate that ranks above every crate it names (`CRATE_GRAPH_TARGET.md` ranks: render 7, app 8, godot 9).
- A harness goes to the lowest crate that holds everything it uses.
- A pure file that names a mixed file waits for that file's seam cut. Examples:
  - `annotation_undo` waits for `TownTable`;
  - `g1_baseline` waits for `CivView`/`MilWorld`.
- Files that name each other move in one commit: `render` with `pack`, and the river family.

**Corrections to `CRATE_GRAPH_TARGET.md` §2's dependency lists, found by this table.**
- **render** needs civ, for `map_river_network` and `civ_river_network`, which `export_raster` calls.
- **civ** needs climate, for `coarse_ocean_wind_fields` (T2-d; rank 3 below rank 6).
- **app** needs every crate its files name: hydrology, jsmath, urban, climate, knowledge, llm, vault, spatial, assets, io and render.
- The T3 and T5 steps recompute both lists from the moved files' `use` lines, and the G0-j test enforces them.

| File | Lines | Godot use (hits) | Target | Step | Note |
|---|---|---|---|---|---|
| `adjust.rs` | 1127 | no | render | T3-a (in) | `render::adjust` (declared inside `render.rs`) |
| `annotation_bridge.rs` | 452 | yes (7) | godot | stays | glue: 7 `#[func]`s over annotation undo |
| `annotation_undo.rs` | 636 | no | app | T5-c | after `TownTable` reaches app in the same commit (seam: it names `town_layout_bridge`) |
| `asset_bridge.rs` | 3267 | no | app | T5-e | Asset Library session (`cartalith_app::assets`); carries its `#[path]` submodules |
| `asset_bridge_ap89_tests.rs` | 380 | no | app | T5-e | tests of `asset_bridge` |
| `asset_bridge_move_tests.rs` | 183 | no | app | T5-e | tests of `asset_bridge` |
| `asset_bridge_pins_tests.rs` | 174 | no | app | T5-e | tests of `asset_bridge` |
| `asset_store.rs` | 515 | no | app | T5-e | `asset_bridge::store` by `#[path]`; persisted FNV file names (M1 fixed-input test first) |
| `asset_store_tests.rs` | 327 | no | app | T5-e | tests of `asset_store` |
| `bake_bridge.rs` | 664 | no | app | T5-d | bake/atlas state; `human_bytes` stands in `cartalith_render::export_raster_core` since T3-d |
| `bank_site.rs` | 3316 | yes (24) | godot + app | T5-d | 15 `#[func]`s stay; the Godot-free markers-table core is cut to `cartalith_app::bank_site` |
| `border_harness.rs` | 592 | no | godot (harness or test) | stays | ignored harness; names `civ_tools_bridge` (app) |
| `bugsweep_seed707.rs` | 212 | no | godot (harness or test) | stays | ignored harness; names `infra_tools_bridge`, `journey_bridge` |
| `campaign_bridge.rs` | 126 | yes (9) | godot | stays | glue |
| `chronos_bridge.rs` | 700 | yes (32) | godot | stays | glue (14 `#[func]`s) |
| `city_state_bridge.rs` | 634 | yes (14) | godot | stays | glue; Godot-free helpers cut to app at T5-b if the step-time read finds any |
| `city_state_bridge/tests.rs` | 222 | no | godot | stays | unit tests of the glue file |
| `civ_military_bridge.rs` | 1572 | yes (24) | godot + civ | T2-d (in) | glue stays; `CivView`, `MilWorld`, `resolve_institutions`, `garrisons_for`, `way_logistics_weight` (Godot-free) are in `cartalith_civ::pipeline::mil_world` so `g1_baseline` and `knowledge_bridge` can follow |
| `civ_religion_bridge.rs` | 555 | yes (23) | godot + civ | T2-c | glue stays; its two `impl CivData` blocks and `custom_religion_name` move with `CivData` |
| `civ_roster_bridge.rs` | 1488 | no | civ | T2-c | `FactionRoster`, `PlaceExtrasTable` are `CivData` field types |
| `civ_tools_bridge.rs` | 997 | no | app | T5-b | `CivTools` session state |
| `civ_trade_bridge.rs` | 1008 | yes (37) | godot | stays | glue |
| `colour_import.rs` | 646 | no | render | T3-a (in) | `pack::colour_import` by `#[path]`; moves with `pack` |
| `colour_import_tests.rs` | 704 | no | godot (harness or test) | stays | names `asset_bridge` (app); it reads `cartalith-render` as a library since T3-a |
| `colour_paint_bridge.rs` | 423 | yes (26) | godot | stays | glue over `cartalith_spatial::colour_paint` |
| `conflict_bridge.rs` | 566 | yes (23) | godot | stays | glue over `cartalith_civ::conflict` |
| `context_pick_bridge.rs` | 2194 | yes (31) | godot | stays | glue; Godot-free pick helpers cut to app at T5-d if the read finds a pure seam |
| `device_stage_bench.rs` | 331 | no | godot (harness or test) | stays | ignored harness with a GPU arm; gpu dev-depends on civ, so it cannot sit in civ; app is the lowest crate above civ and gpu |
| `ef9_bridge.rs` | 434 | yes (17) | godot | stays | glue |
| `erode_bridge.rs` | 695 | yes (10) | godot | stays | glue; the post-generation erode op is covered by G0-b's post-generation arm |
| `export_options.rs` | 457 | no | render | T3-a (in) | the Godot-free half (the `Dictionary` walk is in `export_raster.rs` and stays) |
| `export_raster.rs` | 4588 | yes (50) | godot + render | T3-0, T3-d (in) | 18 `#[func]`s stay; its Godot-free half is `cartalith_render::export_raster_core`, `AtlasFields` `cartalith_render::atlas_fields` |
| `export_session.rs` | 2112 | no | render | T3-d (in) | with `export_raster`'s pure half |
| `export_stream.rs` | 931 | no | render | T3-a (in) |  |
| `fh_r2_baseline.rs` | 1454 | no (1 false hit: a string) | godot (harness or test) | stays | Godot-free (its one hit is the string "Harness Variant") |
| `g1_baseline.rs` | 1288 | no | godot (harness or test) | stays | `CivView`/`MilWorld` are in civ (T2-d) |
| `gen_watch.rs` | 216 | no | godot | stays | the `log!` call site must stay in `cartalith_godot::gen_watch`: the device's logcat tag is the module path (see T2-b) |
| `geojson_apply.rs` | 893 | no | app | T5-b | names `civ_tools_bridge` (app) |
| `geojson_bridge.rs` | 599 | yes (15) | godot | stays | glue |
| `geology_save.rs` | 456 | no | app | T4 | save documents (`cartalith_app::project`) |
| `icon_bridge.rs` | 1938 | no | app | T5-c | `IconEditor` |
| `icon_bridge/brush.rs` | 144 | yes (5) | godot | stays | glue |
| `icon_bridge/generate.rs` | 522 | yes (12) | godot | stays | glue |
| `icon_bridge/pick.rs` | 27 | yes (5) | godot | stays | glue |
| `info_tile.rs` | 540 | no | render | T3-c (in) | reads `sample` and `lod_bridge` (render) |
| `infra_tools_bridge.rs` | 2439 | no | app | T5-c | `InfraTools` (ways, routes, ruler) |
| `journey_bridge.rs` | 1290 | no | app | T5-d | `JourneyWorld` assembled from live state |
| `junction_census.rs` | 96 | no | godot (harness or test) | stays | names `way_census` (app) |
| `junction_timeline_tests.rs` | 148 | no | godot (harness or test) | stays | `#[path]` from `lib.rs`; names `project_bridge` |
| `knowledge_bridge.rs` | 1192 | yes (23) | godot | stays | glue |
| `knowledge_service.rs` | 404 | no | app | T5-e | `cartalith_app::knowledge` (it names knowledge, llm, vault: two rank-1 crates, so not `cartalith-knowledge`) |
| `label_bridge.rs` | 2771 | no | app | T5-c | `LabelBridge` |
| `label_bridge/auto.rs` | 211 | yes (19) | godot | stays | glue |
| `label_bridge/generate.rs` | 613 | yes (24) | godot | stays | glue |
| `label_bridge/line.rs` | 264 | yes (15) | godot | stays | glue |
| `label_bridge/manager.rs` | 158 | yes (16) | godot | stays | glue |
| `label_bridge/pick.rs` | 29 | yes (5) | godot | stays | glue |
| `label_bridge/style.rs` | 725 | no | app | T5-c | Godot-free label style |
| `label_bridge/style_api.rs` | 401 | yes (26) | godot | stays | glue |
| `landmark_bridge.rs` | 374 | no | app | T5-b | Godot-free helpers over `cartalith_civ::landmark` |
| `landmark_bridge/rejects.rs` | 233 | yes (7) | godot | stays | glue |
| `legacy_import.rs` | 311 | no | app | T4 | legacy flat `.zip` import (`cartalith_app::project`) |
| `lib.rs` | 31280 | yes (986) | godot + civ, engine, render, app | T1-b, T2-c, T2-d, T3-b, T5-* | see the `lib.rs` sub-table |
| `llm_bridge.rs` | 535 | yes (34) | godot | stays | glue |
| `llm_keystore.rs` | 234 | no | godot | stays | its Android arm calls `llm_keystore_android`, which needs `godot::classes::Os` |
| `llm_keystore_android.rs` | 615 | yes (2) | godot | stays | platform glue (`godot::classes::Os` user data dir) |
| `llm_models.rs` | 221 | yes (17) | godot | stays | glue |
| `llm_stream.rs` | 2011 | yes (127) | godot | stays | glue (31 `#[func]`s) |
| `lod_bridge.rs` | 3485 | no | render | T3-c (in) | Godot-free by its own doc |
| `lod_sweep.rs` | 1140 | yes (17) | godot | stays | glue (sweep `#[func]`s); its detail statistic is `cartalith_render::tile_detail` since T3-c |
| `lod_tile_bench.rs` | 169 | no | render (tests) | T3-c (in) | ignored harness, a unit test module of the crate; GT-lod |
| `lod_worker.rs` | 3813 | no | render | T3-c (in) | in one commit with `info_tile` and `lod_bridge` |
| `measure_bridge.rs` | 1185 | no | app | T5-c | names `infra_tools_bridge` (app) and `sample_bridge` (render) |
| `name_style_bridge.rs` | 925 | yes (22) | godot + app | T5-b | `#[godot_api(secondary)] impl WorldGen` stays; `NameStylesState`, `restore` go to app; `name_unowned_continents` to civ |
| `ops_bridge.rs` | 439 | yes (9) | godot | stays | glue (its `release_world` caller is the region export: a new world, FX-08) |
| `pack.rs` | 1539 | no | render | T3-a (in) | `render` and `pack` name each other: one commit |
| `paint_bridge.rs` | 2395 | no | app | T5-c | `PaintEditor`; `cartalith-godot`'s `render_it` `#[path]`-includes it, so that program moves to app's tests |
| `param_catalogue.rs` | 432 | no | app | T5-e | names engine and llm |
| `params.rs` | 2867 | no | engine | T1 (in) | `cartalith_engine::params` |
| `peak_refit_harness.rs` | 1089 | no | godot (harness or test) | stays | ignored harness; names `render` |
| `poi_bridge.rs` | 723 | yes (23) | godot | stays | glue over `cartalith_civ::poi` |
| `print_gamut.rs` | 662 | no | render | T3-a (in) | `cartalith_render::print_gamut` |
| `print_gamut_tests.rs` | 221 | no | render | T3-a (in) | tests of `print_gamut` |
| `print_sheet.rs` | 583 | no | render | T3-a (in) |  |
| `progress_bridge.rs` | 82 | yes (7) | godot | stays | glue |
| `project_bridge.rs` | 12050 | yes (54) | godot + app | T4 | 21 `#[func]`s stay; the serde `*Doc` structs, `civ_from_project`, the document-slot map go to `cartalith_app::project` |
| `region_edit_bridge.rs` | 498 | yes (27) | godot | stays | glue |
| `render.rs` | 16764 | no | render | T3-a (in) |  |
| `river_delta.rs` | 2101 | no | render | T3-b (in) | river family, one commit (they name each other and `river_stroke`'s pure half) |
| `river_field.rs` | 2001 | no | render | T3-b (in) | river family |
| `river_leg_current_census.rs` | 1283 | no | godot (harness or test) | stays | names `coarse_ocean_wind_fields`, `map_river_net` (in civ since T2-d) |
| `river_meander.rs` | 270 | no | render | T3-b (in) | river family |
| `river_realism.rs` | 854 | no | render | T3-b (in) | river family |
| `river_straight.rs` | 303 | no | render | T3-b (in) | river family |
| `river_stroke.rs` | 3939 | yes (26) | godot + render | T3-0, T3-b (in) | 17 `#[func]`s stay; the stroke geometry is `river_stroke_core.rs` since T3-0, in `cartalith-render` since T3-b. `river_stroke` passes its names on for the files that stay (`lib.rs`, `bank_site.rs`, `label_bridge/line.rs`) |
| `rock_detail_bridge.rs` | 183 | yes (5) | godot | stays | glue |
| `sample_bridge.rs` | 4279 | no | render | T3-b (in) | `cartalith_render::sample`; its two tests that name `journey_bridge` are `sample_journey_tests.rs` in `cartalith-godot`, over the same fixture file (`sample/tests/world.rs`, by `#[path]`) until T5-d |
| `sculpt_bridge.rs` | 1539 | no | app | T5-c | `SculptEditor` |
| `sea_live_bridge.rs` | 441 | yes (11) | godot + civ | T2-a | 3 `#[func]`s stay; `water_bodies_at` (a one-line forward) goes with `water_bodies_floored_balanced` to `cartalith_civ::water` |
| `sea_site_census.rs` | 677 | no | godot (harness or test) | stays | names `way_census` |
| `selection.rs` | 390 | no | app | T5-c |  |
| `story_bridge.rs` | 1266 | yes (16) | godot | stays | glue |
| `substrate.rs` | 416 | no | app | T4 | `cartalith_app::project` |
| `timeline_bridge.rs` | 1174 | no | app | T5-b | collapse simulator wiring |
| `town_layout_bridge.rs` | 1196 | yes (32) | godot + app | T5-c | 12 `#[func]`s stay; `TownTable` and freeze glue go to app |
| `town_layout_bridge/tests.rs` | 320 | no | app (tests) | T5-c | with `TownTable`; stays if it drives `#[func]`s (step-time read) |
| `town_layout_bridge/tests/census.rs` | 244 | no | godot (harness or test) | stays | ignored census |
| `town_measures.rs` | 510 | no | godot (harness or test) | stays | names civ and urban only |
| `town_river_census.rs` | 3931 | no | godot (harness or test) | stays | ignored census; names `render`, `river_delta`, `town_water` |
| `town_water.rs` | 291 | yes (1) | render + app | T3-b (in) | the point test is `cartalith_render::town_water_core`; its one `impl WorldGen` cache accessor goes to the session at T5-d |
| `trace_bridge.rs` | 65 | yes (8) | godot | stays | glue |
| `travel_bridge.rs` | 1811 | no | app | T5-d | Travel Library store |
| `undo.rs` | 1600 | no | app | T5-c | height undo stacks |
| `undo_group_bridge.rs` | 300 | yes (7) | godot | stays | glue; its FNV copy is an M1 site |
| `urban_bridge.rs` | 1930 | yes (65) | godot + app | T5-d | 12 `#[func]`s stay; Godot-free town-layout session code cut to app |
| `valley_shade.rs` | 904 | no | render | T3-b (in) | names `river_stroke`'s pure half |
| `vault_bridge.rs` | 3250 | yes (157) | godot | stays | glue (92 `#[func]`s) |
| `vault_saf.rs` | 344 | yes (10) | godot | stays | Android SAF glue |
| `volcano_look.rs` | 1252 | no | render | T3-a (in) |  |
| `wall_gap_census.rs` | 162 | no | godot (harness or test) | stays | names `fh_r2_baseline` |
| `way_census.rs` | 1190 | no | godot (harness or test) | stays | names `landmark_bridge` (app) |
| `way_drag_window_census.rs` | 157 | no | godot (harness or test) | stays | names `infra_tools_bridge` |
| `way_join_census.rs` | 531 | no | godot (harness or test) | stays | names `way_census` |
| `world_art.rs` | 315 | no | app | T4 | save art (`cartalith_app::project`) |
| `world_summary.rs` | 129 | no | app | T5-e | assistant tool; `tests/params_it` `#[path]`-includes it |
| `zero_factions_tests.rs` | 369 | no | godot | stays | drives glue modules (`city_state_bridge`, `civ_trade_bridge`, `knowledge_bridge`) |

**`lib.rs` sub-table** (31 280 lines; 559 `#[func]`; 137 free functions, by `grep -c` at R0):

| Part | Target | Step |
|---|---|---|
| `WorldGen` struct, every `#[func]` body, the `Dictionary` walk of export options | godot (stays) | — |
| `CivData` (`struct CivData`), its `impl CivData` block (`faction_rgb`, `belief_key`, `belief_current`, `civ_belief_run`, `belief_regime`, `civ_goto_year`, `live_year_record`, `record_live_context`, `prune_unfounded`, `civ_add_year`, `civ_remove_year`, `civ_year_diff`), `KeptCiv`, `CivRebuild`, `CivRebuilt`, `SettlementExplanation`, `faction_rgb_default` with `FACTION_RGB`, `CIV_FACTION_COUNT` | civ (`cartalith_civ::pipeline`) | T2-c |
| **In (T2-d).** `compute_civilisation_with` (the pass; `compute_civilisation`, its wrapper, stays in godot since T2-b) and its Godot-free helpers: `barred_sites` with `hamlet_ground`, the constant `CONTINENT_MIN_CELLS`, `map_river_network`, `map_river_net`, `civ_river_network`, `coarse_ocean_wind_fields`, `faction_economy` (its test wrapper `faction_economy_aggregates` stays), `faction_claimed_cells`, `claim_grid_known`, `controlling_faction`, `harbour_badge`, `religion_shares`, `jp_merge_stage_override`, `junction_step_hook`, `adopt_junction_hamlets`, `junction_hamlet`, `recovery_phase_of`, `recovery_index_map`, `remap_endpoints`, `remap_after_recovery`, `landmark_geology_inputs`, `landmark_resource_pairs`, `landmark_room_estimate` | civ | T2-d |
| **In (T2-d).** `CivData` operations: `civ_merge`, `civ_reprovince`, `civ_unclaim_all`, `province_cell_counts` | civ | T2-d |
| `CivData` operations that take `CivTools`: `civ_rebase_territory_paint`, `civ_commit_territory_paint`, `civ_polity_move_plan`, `civ_polity_move_apply`, `civ_reset_territory_paint`, `civ_clear_places_state`, `civ_year_loaded` | app | T5-b |
| `way_render_polyline`, `river_render_polyline` | render (`way_render`) | T3-b (in) |
| `reference_grid_h`, `with_call_args` | `cartalith_engine::params` | T1-b (in) |
| `preview_world_params`, `preview_checked`, `PreviewArg`, the `PREVIEW_*` constants, `preview_land_mask_inner`, `preview_height_field_inner`, `ARCHETYPES`, `archetype_knobs_str` (`cartalith_app::new_world`); `volume_free_bytes`, `process_resident_bytes_impl`, `parse_vm_rss_kb` (`cartalith_app::platform`) | app | T5-a0 (built) |
| `undo_one_with`, `redo_one_with` | app | T5-c |
| `region_export_zip` | app | T4 |
| inline `#[cfg(test)]` modules | follow the code they test | with it |

### 4.2 T2 completed: `gen_watch`, `CivData`

**`gen_watch`** (`gen_watch.rs`, 216 lines, Godot-free).

Current state:
- `begin` and `mark` log with `log::info!(target: TARGET, …)`; `TARGET = "cartalith-gen"`.
- A watchdog thread reads `cartalith_engine::progress::snapshot`.
- References by `grep -c gen_watch`:

| File | References | Notes |
|---|---|---|
| `lib.rs` | 33 | 14 of them are `gen_watch::mark` calls inside `compute_civilisation` (lines 5457 to 6504 at R0) |
| `bank_site.rs` | 16 | |
| `project_bridge.rs` | 7 | |
| `urban_bridge.rs` | 1 | |
| `progress_bridge.rs` | 2 | |

- The device's logcat tag is the module path of the `log!` call site, and the owner greps `cartalith_godot`.
- `cartalith-civ` depends on neither `log` nor `cartalith-trace` at R0.

Plan:
- `gen_watch.rs` stays in `cartalith-godot`.
- The pass takes `mark: &dyn Fn(&'static str)`: `compute_civilisation_with` since T2-b, in `cartalith_civ::pipeline` since T2-d.
- The godot wrapper `compute_civilisation` keeps the old signature and passes `&gen_watch::mark`.
- Same rule for `bank_site`'s and `urban_bridge`'s Godot-free cores when T5-d moves them: the hook is a parameter, and the `log!` call never moves.

Gate: T2-b's capturing-logger test, desktop only (no devices).

**`CivData`** (`lib.rs`, `struct CivData`).

Its private fields:
- `settlements`, `ways`, `sea_routes`, `road_edges`, `territory`;
- `provinces`, `province_list`, `provinces_follow_terrain`, `continents`;
- `trade_balances`, `explanations` (`SettlementExplanation`), `water_bodies`, `next_tid`;
- `timeline`, `year`, `territory_year`, `names_tracked`, `dens`;
- `faction_roster` (`civ_roster_bridge::FactionRoster`), `religions`;
- `place_extras` (`civ_roster_bridge::PlaceExtrasTable`), `village_tids`, `belief`, `belief_seed_key`.

Its impl blocks:
- `lib.rs`'s `impl CivData`. It is pure; its one Godot mention is a doc comment.
- `civ_religion_bridge.rs`'s two `impl CivData` blocks: `religion_edit`, `religion_delete`, `religion_users`, `ruler_custom_religion_name`. These are pure.
- `urban_bridge.rs`'s `impl crate::CivData`: `town_faith`. Pure.

Its holder is `WorldGen::civ: Option<CivData>`. There are 262 `self.civ` occurrences, from `grep -rhoE '\bself\.civ\b' crates/cartalith-godot/src | wc -l` at R0. Do not reuse the design's 486: `.civ.` also matches `p.civ.` in `params.rs`.

Plan, ponytail:
1. T2-c commit 1 makes every field and method `pub` in place. Nothing moves; identity.
2. T2-c commit 2 moves the type, all four impl blocks, `KeptCiv`, `SettlementExplanation` and `civ_roster_bridge` to civ. Built 2026-12-29 as three modules: `pipeline`, `faction_roster` (`civ_roster_bridge.rs` whole) and `regen_keep` (its civ half, since `PlaceRecord` is a field of `CivData`).

No extension trait and no accessor layer are needed. Access sites change only their path.

### 4.3 T3 completed: module lists and seams

Module dependencies read at R0 (`use crate::…` and `crate::` paths):

| Module | Depends on |
|---|---|
| `render` | `pack`, and declares `adjust` |
| `pack` | `render` (a cycle), and `colour_import` (`#[path]`) |
| `print_gamut` | `crate::pack::colour_import` |
| `info_tile` | `sample_bridge` (`debug_raster_with`, `Rgb`) |
| `lod_worker` | `info_tile`, `lod_bridge`, `render`, `river_delta`, `river_field`, `river_stroke`, `sample_bridge::flow_log_max` |
| `lod_bridge` | `lod_sweep` (glue) only in one test. `lod_sweep`'s helper was cut (T3-c: `cartalith_render::tile_detail`) |
| `export_raster` | `bake_bridge::human_bytes`, `lib.rs`'s `civ_river_network`/`map_river_network`, `print_sheet`, `lod_bridge`, `lod_worker`, the `river_*` modules |
| `sample_bridge` | `journey_bridge` only in its ignored tests. Those go to app tests |
| `town_water` | `sea_live_bridge::water_bodies_at` (to civ at T2-a) and `render::tile_water_class`/`shore_field_forced_with`. Its one `impl WorldGen` (the cache accessor) goes to the session at T5-d |
| `measure_bridge` | `sample_bridge`, `infra_tools_bridge`. To app |
| `paint_bridge` | `#[path]`-included by `cartalith-godot`'s `tests/render_it`, which holds only `paint_preview_cost` since T3-a. That include goes at T5-c |

**The seams to cut in place before any move (T3-0; built 2026-12-28, `<file>_core.rs` is the Godot-free half of `<file>.rs`):**
- `river_stroke`: its 17 `#[func]`s stay; the stroke geometry becomes a pure file.
- `export_raster`: its 18 `#[func]`s stay; the band export and `with_export_rivers` become pure.
- `bake_bridge::human_bytes`: moves to render, and `bake_bridge` imports it.

**Final membership of `cartalith-render`.** This is the "render" rows of §4.1, plus the pure halves cut at T3-0 and
`way_render_polyline`/`river_render_polyline`.

### 4.4 `#[path]` includes from test targets (FU-07)

There are 7 includes in 3 test files (26 in 11 until 2026-12-28, when five files became modules of the shared test programs; 18 in 6 until T1; 13 until T3-a; 9 until T3-b). Command: `grep -rn '#\[path *= *"[^"]*src/' --include=*.rs crates/*/tests`.

| File | Includes |
|---|---|
| `cartalith-godot/tests/params_it/main.rs` | `param_catalogue`, `knowledge_service`, `world_summary`, `substrate`, `geology_save` |
| `cartalith-godot/tests/render_it/main.rs` | `paint_bridge` |
| `cartalith-gpu/tests/multi_gpu.rs` | `../src/timing_harness.rs` (own crate; stays) |

- T1 rewrote every `params` include as a dependency on `cartalith_engine::params`, the gate harnesses' and the two examples' too.
- T3-a took the renderer's four, T3-b the two river modules. T4 and T5 rewrite the rest as their modules move: `paint_bridge` at T5-c; `param_catalogue`, `knowledge_service` and
  `world_summary` at T5-e; `substrate` and `geology_save` at T4. T3-f (built 2026-12-30) found no double home of a
  moved module left: T3-a and T3-b had removed theirs.
- **Left for T4 and T5, the tests that run twice (48 names, each in two programs):** T4: `substrate` 1 (and the include of
  `geology_save`, which holds no test). T5-c: `paint_bridge` 42, and with the include `cartalith-godot`'s `render_it`
  program. T5-e: `knowledge_service` 5 (and the includes of `param_catalogue` and `world_summary`, no tests).
- G0-j's rule matches all three path forms.

### 4.5 FX-08 completed: regenerate keeps all user-made data (Ruling LC items 3 and 10)

**This section is the design as it stood before the build** (R0's code). What was built is in the code (`regen_keep.rs`,
`regen_bridge.rs`, `regen_turn.rs`), `refactor-r1.5-fx08a-2026-12-22/README.md` and `refactor-r1.5-fx08b-2026-12-22/README.md`.

**What cleared before FX-08.**

`release_world` is called from three places:
- `generate_sized`;
- `generate_world_structure_sized`;
- `ops_bridge`'s region export. That one makes a new world, so it keeps clearing.

`release_world` clears:
- `reset_forced_lakes`, `source`, `civ`, `sculpt`, `icons`;
- `pois` and `poi_next_id`, `custom_pins`;
- `town_install(TownTable::default())` (the frozen towns), `civ_tools`;
- `paint` (the `PaintEditor`), `labels`, `infra`;
- the undo, redo, way-undo, annotation-undo and sphere stacks;
- `wildlife`, the `lod_worker` invalidate and `clear_seed`;
- `carried_foreign`, `world_art`;
- `vault.store.links`, `timelines`, `tl_start`, `tl_end`, `vault.events`, `vault.store.snapshots`.

`release_world` carried journeys through `stash_journeys_for_resnap`.

`absorb` then:
- recreates `sculpt`, `icons`, `civ_tools`, `paint` (water mask from `wb_class`), `labels` and `infra`;
- clears the undo stacks;
- calls `landmark_store.invalidate()`;
- resets `conflicts = ConflictStore::new()` (SP-4, tid-bound);
- clears the vault links, timelines, `tl_start`, `tl_end`, events and snapshots a second time;
- sets `world_name = naming::world_name(seed)`;
- sets `bake.finalized = false`;
- passes `None` forced lakes to `compute_civilisation`;
- calls `resnap_carried_journeys`.

`colour_paint` (Ruling CN, `Arc<ColourPaint>`) is **not** cleared by `release_world`. It is cleared with `name_styles` on the project-close path (`colour_paint = None` beside `name_styles = Default::default()`).

**Telling regenerate from New World.**
- Equal seed and size cannot do it, because a New World can reuse a seed.
- The shell already knows: `new_world_dialog.gd::generate_checked(on_cancel, new_world, populate)` carries `new_world`, and `world_workspace.gd::_regenerate_live` calls it through `_regenerate_now` without it.
- FX-08 was to thread that flag into the bridge as `keep_user_data`. **Built differently:** a call of its own, `regenerate_sized`; a new world still calls `generate_sized` or `generate_world_structure_sized`.
- The keep set applies only when the flag is set **and** seed, `gw`, `gh`, `map_width_km`, the world (wrap) flag and the region mode equal the current world's.
- Otherwise the behaviour is today's: clear everything, with the existing discard prompt.

**The keep set** (Ruling LC item 10's list, mapped to fields):

| User data | Field |
|---|---|
| marks | `icons`, `labels`, `infra`, `paint` (`PaintEditor`), `colour_paint` |
| POIs | `pois`, `poi_next_id` |
| custom pins | `custom_pins` |
| frozen towns | the `TownTable` |
| vault timelines and links | `vault.store.links`, `timelines` |
| timeline start and end | `tl_start`, `tl_end` |
| events | `vault.events` |
| snapshots | `vault.store.snapshots` |
| sculpt | `sculpt`, its stamps re-applied after generation |
| civ tools | `civ_tools` |
| forced lakes | passed to `compute_civilisation` instead of `None` |
| journeys | already carried |
| civilisation edits (NQ-2, Ruling LC item 12) | roster names and colours, custom religions, settlement renames, `place_extras`, added timeline years, `conflicts`, the world's name; re-applied by stable keys |

Keep rules:
- Undo stacks still clear. They hold deltas against the old heights.
- The `PaintEditor`'s water mask is re-seeded from the new `wb_class`.

**"What no longer fits is flagged, never deleted"** (Ruling LC item 10).
- An item bound to an id that the new world does not reissue stays stored and is listed in one `#[func]` report, `regenerate_unfitted()`, shown once in the status line.
- Ids that can be reissued: a `tid`, a settlement, a way, a province.
- Data in this class: vault links to entities, snapshots, `conflicts`, frozen towns whose settlement moved, POIs on cells that became water.

**The owner's answers since the plan was approved:**
- An edited town that is no longer generated waits in a visible list with a "put it on the map" button (item 22).
- Erosion, fjords, painted rock and the assistant's ground edits are not repeated; the user is warned before the run (item 22).
- "Center landmasses" is applied again (item 22). It turns the forced lakes too (item 26), and it turns everything placed by
  hand **at the moment it is pressed**, not at the next regenerate (item 27).
- A journey over changed ground is laid again. A world whose towns were cleared on purpose stays empty (item 22).

Prose that FX-08b must change:
- `world_workspace.gd`'s `_authored_inventory`/`_confirm_discard` wording. On a keep-regenerate the prompt lists only what will not fit.
- `SAVEFILE_COMPAT.md`'s "a regenerate places the settlements afresh and keeps no labels or icons" (the `substrate` advice paragraph), and the same advice in the message a project without a substrate shows on open. Both stay true until FX-08b.
- Ruling JR's lock tooltip (`EngineBridge.GENERATE_LOCK_TIP`), which says generating undoes all sculpting. See NQ-1.

The civ-layer edits (NQ-2) and the JR lock (NQ-1) are answered in §7.

### 4.6 FX-09 completed: every advisory (Ruling LC item 4, one commit each)

Source: EV `baseline/7_cargo_deny.log`.

| Crate | R0 | Advisories | Fix | Reaches us through |
|---|---|---|---|---|
| zip | 8.6.0 | RUSTSEC-2026-0367, 0368, 0369, 0429, 0545, 0546, 0547, 0548 | **9.0.5 or later clears all eight** (seven are patched from 9.0.0, 0548 from 9.0.5, by the advisory database); the step takes 9.9.0, with zstd 0.14.4, zstd-safe 8.3.0 and zstd-sys 2.1.3. `Cargo.lock` alone holds zstd-sys there: a plain `cargo update` takes 2.2.0 and another libzstd, so read GT-save before accepting that. The log itself names no patched version, only "4 dependents have version requirements that preclude updating" (`zip = '^8.6.0'` in assets and io, dev in engine and godot), so the four requirements change. zip 9 needs zstd 0.14 | declared in `cartalith-assets` (optional, deflate), `cartalith-io` (deflate+zstd); dev in `cartalith-engine`, `cartalith-godot` |
| serde_json | 1.0.151 | 0649, 0650 (>=1.0.157), 0659 (>=1.0.156) | `cargo update -p serde_json` | 12 crates declare it; io with `float_roundtrip` |
| zstd | 0.13.3 | 0391 | ^0.13.4 or >=0.14.3 (FX-09c the first, FX-09a then the second) | zip |
| zstd-safe | 7.2.4 | 0398, 0403 | ^7.4.0 or >=8.2.0 | zstd |
| zstd-sys | 2.0.16 | 0410 | >=2.1.2 | zstd-safe |
| ctutils | 0.4.2 | 0385 | >=0.4.4 | digest, from sha1, hmac, md-5, pbkdf2, sha2; sha1 and hmac come from zip, sha2 from lopdf |
| pin-project-lite | 0.2.17 (yanked) | — | `cargo update -p pin-project-lite` | futures-util, tracing |
| serde, serde_core, serde_derive | 1.0.229 (yanked) | — | `cargo update -p serde`; serde pins `serde_core = '=1.0.229'`, so they move together | 6 crates declare serde |

**Archive-member compression check.**
- The project writer emits Stored, Deflated and Zstd members (`cartalith-io/src/project.rs`).
- The shell's `ZIPReader` reads Deflate only, so a member the shell reads must stay Deflated.
- G0-d therefore records the method of every member, and every FX-09 commit must keep:
  - every method the same;
  - every decompressed member the same;
  - the R0 old-archive fixture opening.
- **What zip 9 reads differently from 8.6.0** is in `SAVEFILE_COMPAT.md` §3.4 and `cartalith-native/docs/evidence/refactor-r1.5-fx09-verify-2026-12-22/README.md`.
- **Compressed bytes may differ after FX-09c** if libzstd's version changes (`MISTAKES.md`, "change a file format's codec"). The gate there is decompressed equality, not byte equality.

### 4.7 M1 completed: the FNV sites

How the list was made:
- grep of the offset bases `cbf29ce484222325` and `811c9dc5` (both spellings) in `crates/*/src`;
- each hit classified by its enclosing function and module, not by file name;
- corrected by DUP §2.5 and `FABLE_REVIEW.md` §3 flag 5, which read the fold at each site.

Correction: `lod_bridge::appearance_fingerprint` and `lib.rs`'s `drawn_water_digest` are production code. Earlier lists marked them as tests.

| Site | Width | Use | Crate depends on `cartalith-rng`? | M1 action |
|---|---|---|---|---|
| `cartalith_civ::town_freeze::fnv1a64` | 64 | persisted (town layout fingerprint) | yes | merge into `cartalith_rng::hash::fnv1a64`, with a fixed-input test at today's value |
| `cartalith_civ::landmark::landmark_seed` | 64 | feeds generation | yes | **stays**: not FNV-1a (a murmur finaliser after each word, M-02). Never "simplify" it to the shared fold |
| `cartalith_civ::landmark::raised_kinds::pool_pilgrimage` | 64 | feeds generation | yes | merge; fixed-input test |
| `cartalith_civ::landmark::refined_view::RefineModel::{new, for_inputs}` | 64 | cache key | yes | merge |
| `cartalith_civ::name_style::NameStyle::id` | 64 | **persisted** (`style:<id>` keys in saved worlds) | yes | merge, with a fixed-input test at today's value |
| `asset_bridge::fnv1a64` (godot, to app) | 64 | asset ids | godot yes; app per T5-a0 | merge after T5-e |
| `asset_store::fnv` | 64 | in-process sync check | as above | merge. `fingerprint` continues from its state with word steps (`(h ^ weak_sig) * P`); those stay at the site |
| `asset_store::content_hash` | 64 | persisted (asset file name) | as above | **stays whole**: a multiply-xorshift, not FNV, with no unseeded core inside (M-03) |
| `bank_site::bank_sites_offer` | 64 | cache key | yes | merge |
| `lib.rs` `drawn_water_digest` (`#[func]`) and the GF-8 probe digest | 64 | diagnostic strings that probes compare | yes | merge; the GT-frame check lines must equal |
| `lod_bridge::appearance_fingerprint` | 64 | **persisted**: inside `tile_producer_id`, stored with a project's pyramid | no (`cartalith-render` since T3) | merge, with a fixed-input test at today's value, only with the new edge declared (M1's row); else stays |
| `undo_group_bridge::fnv1a` | 64 | group key | yes | merge |
| `cartalith_civ::belief_map::picture_key` | 64 | cache key | yes | merge |
| `religion_layer_bridge::religion_key_u64` | 64 | cache key | yes | merge |
| `regen_keep::ground_hash` | 64, word-wise | "same ground" check | — | **stays**: another fold |
| `cartalith_terrain::region_edit::path_digest` | 64 | edit digest | yes | merge |
| `lod_worker`'s word-wise digest (`SnapshotInputs::fingerprint`) | 64, word-wise | cache key | — | **stays**: a different function by its own doc |
| `cartalith_engine::gpu_divergence_bench::hash_bits` | 64 | bench | no | stays |
| `cartalith_io::project::lod_source_key` | 64 | persisted | no | stays |
| `cartalith_io::atlas::fnv1a32_hex` | 32 | persisted | no | stays |
| `cartalith_assets::raster::item_hash` | 32, every 7th byte | raster ids | no | stays: the reference's `itemHash` (M-06) |
| `cartalith_knowledge::{embed::text_hash, eval::hash, gate::fnv}` | 64 | index keys; `gate` is seeded | no | stays |
| `cartalith_vault::{backlinks::token_bits, provider::content_hash}` | 64 | index or content keys | no | stays |
| `cartalith_urban::rng::fnv1a` | 32 | feeds generation | yes | stays: different width |
| `cartalith_terrain::stage_trace::fnv`, `world_digest`, `gate_world::fnv` | 64 | digests the R2-0 gates record | — | if merged, they must stay bit-identical |

- About 35 further copies sit in test-only or harness code, for example `trade/tests.rs::parity_digest`, `colour_import_tests::fnv`, `lod_tile_bench::fnv` and `town_river_census`. They may follow the merge when their crate moves; this is not required.
- Constants: each merge first checks for offset basis `0xcbf29ce484222325` and prime `0x100000001b3` (design §4.5). A site with other constants or another fold stays.

---

## 5. What each world-moving R1.5 item must bring

Every block-D item that moves a world carries, in its evidence folder:

1. **A cited reason.**
   - The realism source: a paper, a DEM measurement, or a `CAUSAL_ORDER_DESIGN.md` §3 section with its citations.
   - The ruling item.
2. **An existing ruler**: a harness that already exists and measures what the change claims to improve. Named per item:

| Item | Ruler |
|---|---|
| OG-11b, OG-11c | the counts their rows name, and frames at the seam |
| RX-07 / RX-08 | a seam-crossing count on two `world40k` worlds (design §3, RX-08) |
| FX-10 | GT-gold and the parity digests |
| C-2 | where the ice lies against the climate it read (Ruling LC item 22; the four measures at the end of the C-2 preparation's README), lake counts, flank 1-3-cell lakes (Ruling CO), the river comb per flank (Ruling KS (e)), ocean cells on river paths, outlet agreement, DEM coast metrics, the hypsometry curve, the moat counter-slope **measured, not fixed** (parked) |
| C-4 | its own bars, plus the belt measures of `MOUNTAIN_BELT_REALISM_STUDY.md` |
| C-5 | the volcano bars (Rulings CX, DJ) and `VOLCANO_APPEARANCE_RESEARCH.md`'s measures |
| C-6b | the nine bars of the calibration sheet's section 6 |
| LC-31 | cells cut over 500 m and 1 000 m on a 400 km and a 150 km map (C-2's verifier counted 10 410 to 17 442 and 60 960 to 162 419 over 500 m), the closed hollows a carve leaves in its own bed, lake counts, and pictures drawn by the app |
| C-9 | the calderas and cells that collapse below the sea, before and after, on the 20 worlds |
| LC-32, SW-2 | rows where land stops against sea at the line, and the step in metres there, against the other columns |
| C-10 | rock shares by area against the four GLiM groups; lakes and closed hollows |
| LC-46 | the bars of `world-look-study-2026-12-23/README.md`, section 4 |
| C-7 | I-6, `sea_level` equal to the switch-off world's |
| C-8 | the settlement and resource maps, `fh_r2_baseline`'s M0 hashes |

3. **Frames at several zooms, for the owner's eye (OG-10, Ruling LC item 13):** x1, x4, x16 and x64 (memory: zoom gains detail), before and after, of the same world and window. Image quality must not get worse at any zoom.
4. **Lake counts** before and after, on the 20 baseline worlds, for every item that changes the field. The parked lake-loss row is measured here, not fixed.
   One counter (L-14): cells and 4-connected bodies with world wrap (`peak_refit_harness::lake_components`), over the drawn
   classification (`water_bodies_at` with the world's forced lakes, maar table and balance), never bare
   `build_water_bodies`. Optional at C-2 (F-11): how many hollows the carve kept as lakes are not drawn, and the reverse.
5. **Timing:** median [min..max], PC only, against the parent commit.
6. **The §7p switch**, where D-2 gives one:
   - its name;
   - the `params::defaults` line;
   - the `NOT_OFFERED` entry;
   - its absence from `LOADS_WHEN_ABSENT` and its entry in `R15_FIXES` (D-2);
   - its row in `params_mapping.rs::exactly_the_ruled_divergences_ship_at_the_app_boundary`;
   - the `DECISIONS.md` §7p line;
   - the `RE-BASELINED` comments.

Every step also follows Ruling BK annotation for new and changed code, and runs mutant tests in isolation (`MISTAKES.md`).

---

## 6. Owner gates inside the plan

| Gate | When | What the owner sees | Default if no answer |
|---|---|---|---|
| OG-1 | after block A | each product defect FX-12 found, with the code path | **answered** (Ruling LC item 17): three fixes, the FX-12p rows |
| OG-2 | after C-5 | CO-1's frames at four zooms (Ruling LC item 11), with C-5's volcano age calibration sheet | **answered (item 35): approved.** C-5 is on since SW-1, so C-7 may start |
| OG-3 | after C-6a | the crater calibration sheet with sources (Ruling LC item 11) | **answered** (item 20): approved, with the starting depth corrected in the same step. C-6b still shows its frames (OG-10) |
| OG-4 | FR-1, FR-2, FR-3 | the Fable report | the next phase waits. **FR-1 answered** (item 22): go ahead. **FR-2 reported** 2026-12-30: D1 answered (item 79); D2 to D5 follow its advice unless the owner says otherwise |
| OG-5 | any switch-on | a ruled bar that fails: HIT or NOT HIT | the switch stays off |
| OG-6 | FX-09a | no published zip version clears all eight advisories | **does not apply**: 9.0.5 and later clear all eight |
| OG-7 | any step | TOTAL median more than 10 % over R0's maximum (Ruling LC item 7, Q-2) | the step stops. Ruling LC item 77 (2026-12-28): the +18 % of `world40k` from R1.5's world changes waits for R3; a step is judged against its own parent |
| OG-10 | every change that moves a world or a frame (Ruling LC items 13 and 18) | its §5 frames, before and after at x1, x4, x16 and x64, side by side, with its ruler's numbers. Approved so far: S-04 (item 24), LC-24a (item 25), OG-11a (item 26), C-2 (item 31; to be switched on, item 38), the seam fixes (item 32), LC-25's second version (item 33), C-6b's variant A (item 34), C-5 with NQ-6 (item 35), FX-10b and the first half of FX-10c (item 37), FX-08b's screens (item 40), LC-31 (item 41), SW-1, LC-32, FX-08c and LC-42 (item 43), OG-11b and OG-11c (item 44), LC-46 whole, coast edge included (items 46 to 48), FX-10d's town plans, and C-10 with C-8 once its checks have passed (item 49) | the switch stays off. An item with no switch waits on its own branch, unmerged (Ruling LC item 19) |
| OG-11 | after the duplicate audit and its Fable review (Ruling LC items 15 and 16) | each near-duplicate: what differs, which behaviour Fable judges right and why | **answered** (item 18): OG-11a to OG-11d, S-02 in FX-13, S-03 to S-05, X-08 in FU-01, L-08 in RR-1; the rest stay (D-9) |
| OG-8 | RX-06 | `sea0` and `sea_for_scale` against the final sea level | **answered by the measurement:** within 0.05 %, no change |
| OG-9 | FX-15d | `_simplify_keep` differs from its Rust candidate | the GDScript stays. Equal on Windows; open for Android arm64, and answered by the device run before T6 switches the paint tool |
| OG-12 | before R2 | three points of PREP-F §9 that Ruling LC item 50 does not answer: one layering test instead of two (T9); parking the auto-populate and document-map half of T6; `WorldParams::defaults` staying as the constructor under `params::defaults`, against the wording of Ruling LE | both tests stay; T6 as approved; it stays, because the app's own settings are built on it. **Taken as they stand (Ruling LC item 74)** |
| — | each phase | the owner's go (memory: refactor planning order). **RR and R2: after the last world change is live** (Ruling LC item 50) | wait |

---

## 7. Questions this plan raised

All are closed. NQ-1 and NQ-2: Ruling LC item 12, as proposed. NQ-3 was not asked, and its default stands. NQ-4 to NQ-6:
item 19.

**NQ-1. Ruling JR's regenerate lock against Ruling LC item 10's "sculpt survives".**
- JR (2026-12-07) locks Generate on a sculpted world because generating "discards" sculpting.
- LC item 10 (newer) keeps sculpt on a same-seed regenerate.
- **Answered, as proposed:** sculpt stamps are re-applied after a same-seed regenerate. The JR lock stays only for a regenerate that will not keep data (changed seed or size). Its tooltip and checkbox wording change to the truth.

**NQ-2. Civ-layer user edits on a same-seed regenerate.**
- `CivData` holds user edits that LC item 10's list does not name: faction roster renames and colours, custom religions, settlement renames, place extras, added timeline years, plus `conflicts` and the world's name.
- **Answered, as proposed:** they count as "all user-made data". They are re-applied by stable keys. An edit whose key no longer resolves is flagged by `regenerate_unfitted()`, never deleted.
- Landmarks stay invalidated, because they are generated output.

**NQ-3. Fable review 1 after T8 instead of after X1 (D-5).**
- **Default, standing:** after T8.

**NQ-4. What OG-10's "the switch stays off" means for a change that has no switch.**
- D-2 gives FU-01, FX-10b, OG-11a to OG-11d and S-04 no switch, and perhaps none to RX-07, RX-08, C-4 and C-8.
- **Settled** (the coordinator's reading of OG-10, recorded in item 19): such a commit waits on its own branch, unmerged, until the owner has seen its frames.

**NQ-5. A saved heightmap that holds a cell which is not a number** (`FABLE_REVIEW.md`, H-02).
- **Answered:** it opens, the bad cells are filled from their neighbours, and the user is told how many. The file is left alone until they save. First measure what the app does today. This replaces Fable's "report, never replace". Item 22 adds damaged temperature and rainfall cells. Step: row NQ-5 in block D.

**NQ-6. Domes and maars are never sited near the seam of a world map**, because `late_kinds` has no `world` (F-06).
- **Answered:** they may be, as everywhere else. A world-mover, with the volcano steps. Step: row NQ-6 in block D.

---

## 8. Contradictions found against Ruling LC

**In `REFACTOR_DESIGN.md`:**

| Design says | Ruling LC says |
|---|---|
| R1.5 before T8 (§8 execution order) | item 10: T8 first |
| Q-1 recommends B (re-derive), and §3.4 prefers B | item 7: carve last |
| Q-9 recommends park | item 7: fix in R1.5 |
| RX-01 runs "only when a late stage changed a cell" | item 11, CO-8: the closing refresh runs on every app world |
| FX-08 keeps four kinds | item 10: all user-made data |
| FX-04 says nothing on the editor addons | item 10: drop them |
| RX-05 not flagged against Ruling BY | item 10: re-pattern, keep dormant, BY stands |
| FU-01 to FU-04 and the separator are behaviour changes inside R2 steps X1, S1 and T6 | item 1: a structural step never changes behaviour (moved to R1.5 by D-4) |
| Fable review 1 after X1 | follows from item 10's order (D-5) |

**In `CAUSAL_ORDER_DESIGN.md`:**

| Design says | Ruling LC says |
|---|---|
| §4.1 and §5 put every change behind a hidden switch that is off when absent on load | item 1 (citing LA (ar)): fixes are default behaviour and saved worlds regenerate with the fix. Resolved by D-2: switches only where the parity path runs the code, and none in `LOADS_WHEN_ABSENT` |
| C-2's verifier is Sonnet high | the brief's Opus for cores, §6.2 (D-6) |
| CO-8 adds no weather run; the climate before the ice runs only when the ice or an evolve cycle is on (§3.10) | item 22: on every world, one more run with the ice off |
| JS goldens do not move, and the old order stays alive behind the switches (its opening) | Ruling LE: true until RR-4 (2026-12-28); RR-5 took the old order out (2026-12-29) |

**In `REFACTOR_DESIGN_REVIEW.md`:** none against Ruling LC. It keeps RX-06 as "measure only on World-Structure worlds or drop". This plan keeps it as a measurement (OG-8).

**In Ruling LC itself: none open.** Item 8's premise that the S13 calderas and supervolcano run after erosion was corrected
in the ruling's text on 2026-12-21, from `CAUSAL_ORDER_DESIGN.md` §0. This plan follows item 11's CO-3.

**A step-time check, not a contradiction.**
- `CAUSAL_ORDER_DESIGN.md` §4.2 moves the flood-basalt row to stage 26.
- Invariant I-8 requires the volcano table's row order to be equal with every switch on and off.
- C-2 checks this. If the row order changes, the row keeps its index.

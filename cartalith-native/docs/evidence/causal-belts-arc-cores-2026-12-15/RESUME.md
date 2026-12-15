# Arc cores (Ruling KR): work in progress, paused 2026-12-15 (weekly budget)

Branch state: detached from `origin/main` 7651a619 plus this one commit, in worktree `C:/cw/arc`, target `C:/cw/arc_target`.
Not pushed; it needs the Opus check. `tect.belt_causal` stays off in the app, so nothing here reaches a user build.
Not done: the sheets for the other seeds, STATUS.md, OUTSTANDING_WORK.md and the study's section 11.5; the README. The
study's section 11.3 paragraph is written for the finished lane and says more than is verified: read it with this file.

## Cause (found by dumping the stages; `tools/arcstats.py`, `arcdbg.py`)
A. The front arc's crest `E` is about 1.1 km (0.57 x 2 000 m x culmination), but `join_envelope` read the sea floor under
   the core as `under + E`, and that floor stands 2-6 km below the coast in the field's metres (sea heights are scaled as
   land, so the abyssal floor is exaggerated): median depth of the arc's S0-sea core cells 2 180 m (seed 1), 6 446 m
   (seed 2); only 9-22 % of core cells emerged.
B. Where the boundary type turns from ocean-continent to ocean-ocean (`btype::ARC_OO`, the true island arc) `margins()`
   drew nothing, `typed` counted it as "not a margin" so the crest plunged to zero over a section width, and
   `ground_under` wiped the old stamp under the zone. 800 km seed 2's west arc and seed 1's south coast are this.

## What was built (all in `belt.rs`, `cartalith-engine/src/lib.rs`, harness `mrb_belts.rs`)
- Front tier only (`Causal::front`): `ARC_OO` margins are drawn as arcs (`margins()`: pairs filter, `typed` pools, `oc_raw`);
  the engine also drops the `ARC_OO` polyline stamps there.
- `Belt::arc: Arcs { top_m, weight }` (`arc_field`): edifice top from a shelf `ARC_SHELF_M` = 600 m under the coast, the
  fold-free `E`, times an island factor from `arc_isle_noise` (planet km, wavelength `ARC_ISLE_KM` = 45 km, two lattices
  2:1, seeded from the world seed). `join_envelope` raises an arc's sea cells toward that top by `weight`
  (smoothstep over 500-1 000 m of `E`).
- Best settings (scan C of the sheets): shelf 600 m, `ARC_ISLE_GAIN` (0.25, 2.2), `ARC_ISLE_BAND` (0.35, 0.60), 45 km.
  The first build (45 % / 75 % / 1.55 / shelf 1 000) left 0-5 islets. Seed 2 now: about 5 elongated islands with straits,
  spacing median 38 km, length median 35 km (12-85), peaks median 956 m up to 2.2 km, along a shelf SW to NE. Seed 4: a
  chain of separate islands. Seed 3: land plus one islet. Seed 1: shelf and one tiny island (its OC arc lies 160 km north).
- The wall: `on_ground()` shared by `ground_field` (now takes `zone`) and `join_envelope`. A core cell that S0 sank only by a
  stamp (its stamp-free `under` is at or over the coast) is read as ground, levelled with the land beside it.

## Verified
- `cargo test --release -p cartalith-terrain --lib belt::` 32 passed; engine `belt_causal` 10 passed (before the debug line
  was removed; rerun). Not run: `par_test.py` on the final tree.
- 13 named mutants (`tools/mutants.py`; logs in `harness/mutants{1,2,3}.log`): all KILLED except `engine_oo_stamp_kept`
  (expected: no unit test reads the stamps left in S0).
- Switch-off identity: `coast_detail` digests 18/18 equal to CB-4's `id_new_coast.txt` (`harness/id_new_coast_digests.txt`).
- Planet and 3 200 km: full tier arcs unchanged; planet and 3 200 km differ from CB-4 only through the wall fix.
- The wall reproduced on 3 200 km 12345 (median step 736 m, p90 1 143; 31337 p90 1 301) and is gone (median -24 m, p90 179;
  31337 p90 70): `tools/wall.py`. 4242 has 58 lifted cells, unchanged.
- Bars on 800 km (123456,1,2,3,4), 1 600 km (31337,4242,71077345), 3 200 km and planet: `bars/table_cb4_vs_arc_raw.md`
  (columns f1 | CB-4 | this tree; the header says CB-3b by mistake), `bars/b13_split.jsonl`.
  3 200 km and planet move only slightly (CB-S2 12345 0.69 to 0.71, B3 76 to 78, planet B3 252 to 243).

## NOT verified, and a problem found last
1. **The sea level rises 100 m at 800 km seed 1** (0.5748 to 0.5802 in field units; seed 4: 0.585 to 0.689). B13b falls
   from -17 % to -45 % (seed 1), -2 to -34 % (seed 2), +7.5 to -32 % (seed 4); 1 600 km 71077345 -7 to -19.5 %; the land median
   at 800 km rises (seed 1 797 to 895 m). Found by a debug print at the solve (removed): the field the exact solve sees has
   850 714 cells over the S0 coast `c0` against 805 478 wanted (CB-4 about 812 000). The extra 45 000 are S0-sea cells that
   stand over `c0`: by zone, CORE 24 285, FOREARC 17 508, a RETRO-like zone 3 590 (zones 4, 7, 2), `E` 0.7-1.6 km. CB-4 had
   6 683 (CORE only). The forearc cells have no business emerging. Either the island noise leaves a forearc of
   `E` over 700 m (the OO section's forearc rises to the crest over 160 km), or the CORE-emerges rule (kept) reads the
   OO arc's `E` that includes forearc ramp. Next: look at which of these 45 000 are islands (`arcstats.py` counts only ~2-6
   islands, 2.8k cells), and restrict emergence to the arc cells carrying `Arcs` weight, or damp `E` in `ARC_OO`
   forearcs. Then re-run the B13 split on seeds 1-4.
2. Seeds 3 and 4: removing the `ARC_OO` stamps from S0 changes S0's range (seed 4 raw0 max 1.173 to 0.993) so the sea
   and the plains shift; B13b compares with a world (w1) that still has the stamps. Decide whether to keep the stamp drop
   (the collision stamps are already dropped under the switch) or keep the stamps and let the arc stand on them.
3. Seed 4's sheet (`sheets/seeds3_4_f1_cb4_new_800km.jpg`, bottom row) shows the west coast broken into a striped strip
   and a sea intrusion: the CORE-emerges rule drawing fold stripes (CB-6's washboard) on the arc, not the island noise.
4. No arc-centred crops at x4/x16, no sheets for 1 600 km, none of the mandated sheets for seeds 1 and 2 beyond the
   dumps (frames are in `C:/cw/arc_out/{bs_fr,wf_fr}`, not copied: 800 MB). `tools/cmp3.py` and `rend.py` make them.
5. Offshore islands on continental fronts: not counted for the whole map; only the arc core band (`arcstats.py`).
6. Land share at 1 600 km 4242 is 0.3032 (CB-4 0.3014), B13a 0.0021 (within 0.005).
7. Docs: STATUS.md, OUTSTANDING_WORK.md (the Ruling KR row and the wall line at "For the arc-core lane"), the README here.
   Ruling BK annotations on all new code are written; the `join_envelope`, `Causal::front` docs updated.
   The island-spacing citations (Alaska Peninsula about 50 km, Honshu 2.8 volcanoes per 100 km, Aleutians passes) are
   recalled from searches in the first half of the lane: re-check before they go in a README.

## Commands
Build and run as in CB-4's README; the harness runs used `tools/runbase.sh`, `runnew.sh`, `runextra.sh` (paths in
`C:/cw/arc_bin/`, `C:/cw/arc_out/`); fields of the last run: `C:/cw/arc_out/{bs_f,wf_f,dbg_f}`.

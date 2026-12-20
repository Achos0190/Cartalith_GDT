# Straight-shore wall (owner report 2026-12-19, "That wall should be straight")

The owner's frame: `../rr-t2-stream-towns-2026-12-19/frames_desktop_384/town3_cv_on_z4.png` (seed 483920, 384 x 288,
town #3 Orenelywash, City Viewer x4). The waterfront wall runs as a staircase of right-angle jogs while the shore and the
street beside it run diagonally. Reproduced on `origin/claude/cartalith-rust-godot-setup-lhgtgh` `3a282bfb`
(`frames_desktop/town3_z4_before.png` is pixel-for-pixel the owner's plan).

## Cause, at the symbols

- The world is made the way the shell makes it (`EngineBridge.generate`, as the RR-T2 frames were). The census's engine
  call (`_towncensus_probe.gd`) makes another world: its #3 is a different town with a straight wall (`MISTAKES.md`,
  "Reproduce an owner's world").
- Town #3 is a river site (`site_kind` river, river laid 796 m wide). Its wall along the river stood on the town's 22 m
  water raster (`wallhug::wall_off_water` routes on cell edges). On a shore at a slope of about 0.2 that gives 22 m risers
  and 108 m treads.
- **Ruling IB's fix is intact.** `wallhug::settle_on_shore` (`774e2eb3`, 2026-11-29) has not changed since; the bisect
  the brief asked for has no target. `generate.rs` still calls it through `settle_wall_on_shore` under
  `GenOpts::bank_sites`. Diagnostic prints (`logs/settle_diag_483920_3.txt`, scratch `SWALL_DBG` lines, not committed)
  show that the settle ran on that run (18 of 49 ring vertices within the 30 m reach) and that every candidate was
  refused:
  - **On the shore** would take in 248 street samples: the waterfront street outside the wall.
  - **Parallel at one offset behind the furthest street.** `behind` is 23.2 m, set by two short lanes (the quay lane
    beside the landing). The lines at 31.2, 27.2 and 25.2 m each left 40, 29 and 22 lots outside.
  - So the run kept its staircase.
- The same result with `urban_port_near_market` off (`h3p` in that log). So Rulings JD, JE and JH's quays did not cause
  it. The waterfront street is the one along the whole frontage.
- **Why the fix's own check missed it.** `shore-wall-2026-11-29/scratch_code/shore_metric.py` reads `shore_m 0`,
  `stairs 0` on this wall in both modes. `stairs` needs every side of a step at 50 m or less. Its shore is the sea and
  lake boundary or the viewer's open-water shore, and neither includes the river channel. Its ten towns had no run that
  fell through the last fallback. That is a new `MISTAKES.md` row, "Measure a shape defect".

## Change (`cartalith-urban/src/wallhug.rs`; `civ.bank_sites` only)

`settle_on_shore` gets one more candidate, tried last, after the line on the shore and the three uniform offsets, so every
run they laid is unchanged. The new line is laid behind each street where that street is (`local_offset`). That is
`clear` (8, 4 or 2 m) past each taken street point, minus `SETTLE_REACH_M / SETTLE_TAPER_M` (0.75) of the distance along
the shore, and never less than `SETTLE_INSET_M`. The wall therefore runs parallel to the waterfront street and rises
behind a lane on the same slant a settled run already meets the shore on.

- The new line is simplified at `SETTLE_LOCAL_SIMPLIFY_M` (2 m), so it keeps one tower per bend and not one per scallop.
- It is kept only when it turns less in total than the run it replaces (`total_turn`). Without that guard, 483920 #19
  became two teeth where it had one jog. The dumps from before the guard are not kept; the guard's test reproduces the shape.
- §7p: the change acts only under `civ.bank_sites` (off in `WorldParams::defaults`, on in `params::defaults`). No JS
  golden reaches it. `URBAN_RULES_VERSION` is 26 -> 27, and none of the 18 fixture hashes moved.
- The reference (HTML) was not checked, on the coordinator's instruction ("This was fixed before"): the settle is not
  the reference's at all.

**Saved town layouts** (`entities/town_layouts.json`, `TOWN_LAYOUT_SAVE_SCOPE.md`): a frozen layout keeps its geometry,
staircase included. Its recorded `rules_version` (26) no longer matches, so the open-project report counts it as "drawn by
older rules" (`town_layout_bridge::town_open_report`), and re-laying it in the City Viewer gives the straight wall. Nothing
is re-laid silently.

## Measure (`logs/metric_table.txt`, `tools/stair_metric.py.txt`)

Every town of seeds 483920 and 912345 at 384 x 288 was dumped with `town_debug_json` at 2 m, as the shell makes them
(`tools/dumpall.sh.txt`, `tools/_swall_probe.gd.txt`). BEFORE is `3a282bfb`'s `wallhug.rs`; AFTER is this change. Water is
every water class in the dump. Waterfront wall is the ring within 40 m of water. A stair step is two neighbouring vertices
there, each turning 75-105 degrees the opposite way, joined by a side of 50 m or less (no cap on the treads).

| | walled towns | waterfront wall | right-angle turns | per km | stair steps |
|---|---|---|---|---|---|
| before | 24 | 20.0 km | 55 | 2.75 | 15 |
| after | 24 | 19.8 km | 23 | 1.16 | 1 |

- **Town #3:** 23 right-angle turns become 1, and 13 steps become 0.
- **Changed towns:** 483920 #0, #3, #7 and #10, and 912345 #8 and #10. All are river sites, and every one has fewer
  right-angle turns. The other 16 waterfront towns are unchanged.
- **Housing:** houses move by -7 to +16 a town (#7 +16: wall lots between the old and new line).
- **No building vertex on the map's drawn water** (sea, lake or river stroke) in any changed town, before or after.
  Houses on the town's own raster water where the map draws land were there before too (#7: 1 171 -> 1 210 vertices).
- **Plots** (`plots/<seed>_<n>.png`: before left, after right; wall orange, streets brown, quay green; dark blue the
  drawn river, pale blue the town's raster water where the map draws land): every changed town.
  `483920_3_before_wide.png` is the owner's staircase.

## Frames (opened and looked at)

`frames_desktop/` (1600 x 1000, viewer 1560 x 960) and `frames_phone/` (450 x 975, density 1.094, `--force-touch`; the
full phone sheet), each `town<n>_z<1|4>_<before|after>.png`. Windowed Godot 4.8, scratch APPDATA, under `C:/cw/.win_lock`;
every run ended `rc 0` (`logs/frames_*.txt`).

- **#3, river 796 m:** the staircase is gone. The wall runs along the shore behind the waterfront street and rises once
  around the landing's lane.
- **#7, river 1 432 m:** three right-angle turns become a wall along the water. The x4 frame shows the new line.
- **#10, river 1 333 m:** the change is a short stretch, mostly outside the x4 crop. *Corrected 2026-12-20 (verifier):*
  the x4 frames are not the same; 588 pixels differ on desktop and 147 on the phone, at the crop's lower-left edge.
- **#1, a sea coast:** the control. Its wall along the sea is straight before and after and unchanged.

No lake town on these two worlds is walled on its shore; a lake frame is not made.

## Checks

- **Unit tests** (`wallhug/tests.rs`):
  - `a_shore_wall_behind_a_waterfront_street_runs_straight`: a 22 m staircase, a waterfront street 5.3 m off the shore
    and a lane 17.3 m in. Every uniform line leaves a lot outside. The wall is straight at `y = 96`, with 3 vertices along
    the top, no turn of 75 degrees or more, the streets outside and the lot inside.
  - `a_street_following_line_that_turns_more_than_the_old_run_is_not_kept`: the guard.
- **Mutants** (`tools/mutants.py.txt`, `logs/mutants_result.txt`; exact literal, restored, hash checked): all six killed.
  - A: local candidates off.
  - B: slant 0.
  - C: clearance not added.
  - D: floor dropped.
  - E: turn guard dropped.
  - F: simplify at 0.5 m.
- **`_rivertown_probe.gd --quick`**, app state, after: `RESULT: PASS (0 failed) checks=20`
  (`logs/rivertown_quick_after.txt`). KY (b): 0 of 14 859 stream-town building vertices in a drawn stroke.
- **`python -I cartalith-native/tools/par_test.py`:** OK, passed 7 482, failed 0, ignored 231, 81 binaries, doctests
  1 / 0.

## Follow-up after the verifier (2026-12-20)

The verifier found five things wrong with the change above. Each is fixed in `wallhug.rs`, except where noted.

### What was wrong

1. **The street-following line ran over the street it followed.**
   - On #3, within 4.55 m of the wall's centreline, it covered 163 m of quay, 189 m of bank and 115 m of street.
   - Cause: the clearance was the street's centreline plus the taper, with no width for the drawn strokes.
   - Also, `SETTLE_LOCAL_SIMPLIFY_M`'s doc said "never simplified onto the street". That was false: a plain
     Douglas-Peucker pass moved the line both ways.
2. **Sharp V's the stair metric did not count.** The lane head on #3 turned 73.7 degrees. #7 had 62 and 68 degrees
   at its landing.
3. **#7's landing.** Towers stood close together, the gray strip met the wall without a gate, and new houses stood on
   the beach.
4. **Short sides:** 3.8 m on #10 and 4.0 m on #7.
5. **Prose:** `total_turn` had no "must never" clause, and the #10 frame line above was wrong.

### Change (`civ.bank_sites` only; only the street-following candidate)

- **The drawn stroke is the clearance.**
  - `ShoreStreet { pt, band }` gives each street sample a band: the wall's drawn half-width plus the street's.
  - `drawn_wall_half_m`: curtain 2.25, palisade 1.1, ditch 0.8 m.
  - `drawn_street_half_m`: half of `W_FILL`, plus the casing's 1.2 m. Primary 4.2, ringroad and quay 3.5, street
    2.8, lane 2.1 m.
  - Both come from `godot-project/shell/urban_layout_draw.gd`'s `WALL_W`, `W_FILL` and the 2.4 m casing: the ink
    plan only. *Round 3 widens them to the default map look's, which draws wider (below).*
  - A riverbank house line (`BANK_CLASS`) is not drawn, so it has no band. The line may run in front of it, and a
    riverbank's houses come inside the wall.
- **`line_clears`** judges every street sample against the drawn line. A line that comes within a sample's band is
  refused.
- **The simplify only moves inland.** It is now `simplify_out` turned to the land, and its result must still clear.
- **Flat tops.** `local_offset`'s plateau is at least half of `SETTLE_LOCAL_MIN_SIDE_M` wide, so the line rises
  behind a lane head with a flat top, not a point. This is what removes the V's.
- **No side shorter than two tower radii** (`SETTLE_LOCAL_MIN_SIDE_M` = 7.2 m, the ink plan's towers; round 3 makes
  it 9.0 m, the map look's), on the runs the street-following line lays.
  - `merge_short_sides` drops the vertex of a short side, outer first. It only keeps a result that still clears.
  - `drop_loose_ends` closes up a run's end vertex that makes a short side and lies within `SETTLE_LOCAL_SIMPLIFY_M` (2 m) of the chord. *(Corrected in round 3: this said 1.5 m.)*
  - Both run only where the street-following line laid a run. This keeps every ring the earlier candidates settle
    unchanged.
- **Lots under the wall:** a lot within the wall's drawn half-width of the new line is not "left outside".
- `URBAN_RULES_VERSION` goes from 27 to 28. Frozen saves keep their wall and report older rules. The eighteen pinned
  hashes are unchanged.

### #7, explained

- **The gray strip is not a bridge.** It is a wall spur (`fortify.rs`'s `wall_spurs`, "dip a spur into the water").
  - It is wall, so no gate belongs where it meets the ring.
  - Before the change it ended on the beach. Now it meets the wall at a tower.
  - Its endpoints are not moved. Moving them would change towns this change must not touch.
- **The houses on the beach** are wall lots laid on drawn land, between the old line and the new one: +31 houses
  against before.
  - None stands on drawn water (`wetv` 0).
  - With the line pulled straight, the clustered towers at the landing are gone.
- **The primary street stub at the landing** dead-ends about 21 m short of the market, before and after this change.
  That predates this work.

### Measures (`logs/metric2_*.txt`, `tools/vmetric.py.txt`)

Every town of 483920 and 912345 at 384 x 288, measured with the verifier's metric.

- **Waterfront wall:** the ring within 40 m of water.
- **ra:** turns of 75-105 degrees.
- **t60:** turns of 60 degrees or more.
- **teeth:** a turn of 45 degrees or more whose neighbours both turn the other way.
- **deg/km:** total turn per km of waterfront wall.

| | waterfront | ra | t60 | teeth | deg/km |
|---|---|---|---|---|---|
| before (`3a282bfb`) | 19.8 km | 55 | 92 | 55 | 749 |
| after (`76208600`) | 19.6 km | 23 | 65 | 32 | 651 |
| after2 (this change) | 19.5 km | 22 | 59 | 25 | 645 |

Changed towns, after against after2 (t60, teeth, shortest waterfront side). Over the 474 towns, 468 are byte-identical
to both earlier dumps, and the same six towns change as before:

| town | after: t60 | after: teeth | after: shortest side | after2: t60 | after2: teeth | after2: shortest side |
|---|---|---|---|---|---|---|
| 483920 #0 | 2 | 0 | 1.4 | 2 | 0 | 1.4 |
| 483920 #3 | 4 | 4 | 8.1 | 1 | 1 | 7.6 |
| 483920 #7 | 2 | 2 | 4.0 | 0 | 0 | 7.7 |
| 483920 #10 | 1 | 1 | 3.8 | 1 | 1 | 7.6 |
| 912345 #8 | 6 | 4 | 1.4 | 5 | 2 | 1.4 |
| 912345 #10 | 0 | 0 | 29.1 | 0 | 0 | 7.9 |

- **#3's lane-head V (73.7 degrees) is gone.** Its one remaining turn over 60 degrees is the west end, at (888, 1326),
  62.7 degrees, down from 87.5.
- **#7's 62 and 68 degree V's are gone.**
- **#10's remaining turn** is at (1354, 1645), 72.4 degrees, up from 62.9. It is at a run's end, outside the street
  band, and the stretch is otherwise straighter.
- **912345 #10** gains one 30-60 degree turn (369 -> 446 deg/km), and has no turn over 60 degrees.
  The cause was not traced.
- **#0 and 912345 #8 keep their 1.4 m sides.** Those sides are in runs the uniform candidates laid, which this change
  does not touch.

**Stroke overlap** (`tools/vover.py.txt`): metres of street within 4.55 m of the wall's centreline, over the whole ring.

| town | quay | bank | street | primary |
|---|---|---|---|---|
| #3 before | 5 | 6 | 55 | 36 |
| #3 after | 163 | 189 | 115 | 29 |
| #3 after2 | 0 | 0 | 14 | 27 |
| #7 after | — | — | 117 | — |
| #7 after2 | — | — | 112 | — |

- On #3, the street and primary metres left after2 are where the land wall meets streets at gates and corners. The
  shore run clears its band.
- On #7, before had 135 m of street and after2 has 112 m. Most of it is along the land side, which this change does
  not move.

**Drawn water:** no building vertex stands on the map's drawn water in any changed town, before, after or after2.

### Frames (opened and looked at)

The new frames are `frames_desktop/` and `frames_phone/`, `*_after2.png`. They were run windowed in Godot 4.8 under
`C:/cw/.win_lock`, and every run ended `rc 0` (`logs/frames_after2_*.txt`).

Pixels that differ from the `after` frames:

| | #1 | #3 x1 | #3 x4 | #7 x1 | #7 x4 | #10 x1 | #10 x4 |
|---|---|---|---|---|---|---|---|
| desktop | 0 | 307 091 | 215 975 | 12 706 | 68 166 | 6 935 | 6 930 |
| phone (sheet) | 0 | 39 011 | 13 006 | 6 969 | 12 018 | 1 257 | 1 220 |

- **#3:** the wall runs straight behind the waterfront street. It clears the quay and the lane head, and the lane gets
  a flat-topped notch.
- **#7:** the V at the landing is gone. The spur meets the wall at a tower.
- **#10:** the change is a short stretch at the crop's lower-left edge.
- **#1:** the control, unchanged.

### Checks

- **Unit tests:** 52 wallhug tests.
  - New ones cover the stroke clearance, the stub past a waterfront street, a lot under the wall, the riverbank house
    line, a line touching a stroke, the minimum side, loose ends, and that rings settled by an earlier candidate keep
    their run ends.
  - `town_freeze`'s v28 literal is updated.
- **Mutants** (`tools/mutants2.py.txt`, `tools/mutants_p.py.txt`, `logs/mutants2_result.txt`): each mutant was run in
  isolation with the exact literal, then restored, with the hash checked.
  - **Killed:** A, B, C, E, E2, F, G, G2, I, J, J2, J3, S, K, L, M, N, O, O2, P.
  - **Survived:**
    - **H:** `clears` dropped from the `find`. *Corrected in round 3:* this said the check was a backstop because the
      simplify already checks `clears`. The simplify does not; only the merge does. Without the check, 483920 #5's
      line came within 0.55 m of the primary beside both gates. Round 3 adds the test that kills H.
    - **P2:** the gate on `drop_loose_ends` on the untangle path. *Corrected in round 4:* a fixture reaches that
      path once, but never where the gate changes the result.
- **`_rivertown_probe.gd --quick`**, app state: `RESULT: PASS (0 failed) checks=20` (`logs/rivertown_quick_after2.txt`; the probe file as of the rebase onto `addca596`).
- **`python -I cartalith-native/tools/par_test.py`** on the rebased commit: OK, passed 7 509, failed 0, ignored 231,
  81 binaries, doctests 1 / 0 (`logs/par_test_after2.txt`). Clippy reports nothing new in `wallhug` or `town_freeze`.

## Round 3 (2026-12-20, second verifier)

The second verifier's files are in `C:/cw/vsw_scr/`, outside the tree. Its `vover2.py` is kept here as
`tools/vover2.py.txt`.

### What was wrong

- **The default look still drew the wall over #3's quay.**
  - Round 2's bands came from the ink plan (`urban_layout_draw.gd`).
  - The default map look (`urban_layout_look.gd`, Ruling FF) draws wider:
    - `_draw_curtain`: a band of `WALL_W` x 1.2 (5.4 m) with a 1.3 m outline each side, 4.0 m a side;
    - `_draw_streets`: a fill of `W_FILL` x 1.25 with a 2.0 m casing (quay 3.875 m a side);
    - towers of radius `WALL_TOWER_R_M` x 1.25 (4.5 m).
  - Quay metres touching the wall on #3 in the map look: 43 before the work, 189 after round 1, 147 after round 2.
- **Mutant H was not a backstop.** Dropping the find's `clears` changes 483920 #5: its line came within 0.55 m of the
  primary beside both gates. The README's claim that "the simplify already checks `clears`" was false.
- **Prose:**
  - this README gave `drop_loose_ends` 1.5 m (the code uses `SETTLE_LOCAL_SIMPLIFY_M`, 2 m);
  - `DRAWN_CASING_HALF_M` said "never more than 2.4 m", which a pixel floor breaks below about 0.42 px/m;
  - "from `urban_layout_draw.gd`" and "no two towers overlap" held for the ink plan only;
  - `STATUS.md`'s "No side is under 7.2 m" was false for 483920 #0 and 912345 #8.

### Change

- **Bands.** `drawn_street_half_m` and `drawn_wall_half_m` take the wider of the two looks, and cite both.
  - In practice that is the map look: curtain 4.0; primary 4.75, ringroad and quay 3.875, street 3.0, lane 2.125,
    other 2.875 m a side.
  - Palisade (1.1) and ditch (0.8) stay the ink plan's widths, because the map look draws those styles with the ink
    plan's strokes.
  - A bastioned wall takes the curtain's 4.0 m, a judgement erring wide.
  - `SETTLE_LOCAL_MIN_SIDE_M` is 9.0 m: twice the map look's tower radius.
  - The docs now say a band in metres cannot follow either look's pixel floors at low zoom.
- **H.** New test `a_street_following_line_beside_a_gate_street_is_refused`. It has a primary leaving beside a run's
  end, as on #5, and only the find's `clears` turns it red.
- **#5 is not changed.** It keeps its tower-every-few-metres wall. Re-ending runs at gates is not small, so it is a row
  in `OUTSTANDING_WORK.md`.
- **Tests.**
  - `a_waterfront_primary_sets_the_band_past_the_clearance`: a band past the 8 m clearance (mutant C).
  - A rounding case in `a_line_that_touches_a_street_stroke_does_not_clear` (mutant G2).
  - The fixtures now pass the map look's wall half-width.
- **Rules version.** `URBAN_RULES_VERSION` is 29. The pinned hashes are unchanged.

### Which towns fall back

The wider bands refuse the street-following line on **912345 #8 and #10**. Both fall back to their wall from before
this work, byte-identical to `3a282bfb`'s:

- 912345 #10's kink (369 -> 446 deg/km in round 2) goes with it.
- So does its small gain: one right-angle turn comes back, 567 deg/km.

Over the 474 towns, **470 are byte-identical to before this work**. The four that change are 483920 #0, #3, #7 and
#10.

### Measures (`logs/metric3_*.txt`, `logs/overlap3_both_looks.txt`)

Waterfront wall over both seeds, 384 x 288:

| | ra | t60 | teeth | deg/km |
|---|---|---|---|---|
| before | 55 | 92 | 55 | 749 |
| after round 1 | 23 | 65 | 32 | 651 |
| after round 2 | 22 | 59 | 25 | 645 |
| after round 3 | 25 | 62 | 30 | 660 |

Round 3 is slightly behind round 2 because 912345 #8 and #10 return to their walls from before the work.

**Stroke overlap.** Metres of street outside the ring whose drawn stroke touches the wall's, from `vover2.py`, ink plan
(`ink`) and `--map` (`map`). Not shown: 483920 #0, unchanged from before in both looks (ink primary 55, street 9; map
primary 60, street 14), and 912345 #8 and #10, identical to before in both looks.

**Quay** (the verifier's measure):

| town | look | before | round 1 | round 2 | round 3 |
|---|---|---|---|---|---|
| 483920 #3 | ink | 14 | 176 | 0 | **0** |
| 483920 #3 | map | 43 | 189 | 147 | **0** |

**Primary and street**, before against round 3:

| town | look | primary before | primary round 3 | street before | street round 3 |
|---|---|---|---|---|---|
| 483920 #3 | ink | 24 | 20 | 4 | 0 |
| 483920 #3 | map | 33 | 27 | 38 | 0 |
| 483920 #7 | ink | 18 | 14 | 14 | 14 |
| 483920 #7 | map | 25 | 19 | 14 | 14 |
| 483920 #10 | ink | 29 | 29 | 0 | 0 |
| 483920 #10 | map | 40 | 40 | 0 | 0 |

No street class in either look is worse than before. *(Round 4: this covers streets only; the houses under the wall on
#7 were worse, see round 4.)* #7's and #10's remaining metres are no more than before the work; I
did not trace where along the ring they lie.

**Shortest waterfront side:** #3 12.0 m, #10 10.4 m. #7 keeps a row of 7.7 m sides along a stretch that is
unchanged from before the work, not on its street-following run. **Drawn water:** `wetv` 0 in every changed town.

**Turns that remain** (≥ 45 degrees, flanked by opposite turns):

| town | where | turn | change |
|---|---|---|---|
| 483920 #3 | (1273, 1197) | 70 degrees | 60 in round 2 |
| 483920 #7 | (1595, 1708) | 57 degrees | new |
| 483920 #10 | (1351, 1642) | 72 degrees | unchanged |

- **#3:** a dip between two lane heads.
- **#7:** the 9 m minimum side merged the 6 m flat bottom of a dip toward the water into a point.

### Frames (opened and looked at)

- **Map look:** `*_after3.png`.
- **Ink plan:** `ink_*_before.png` (pre-change DLL) and `ink_*_after3.png`.
- **Both forms:** desktop (`frames_desktop/`) and phone (`frames_phone/`, the full sheet).
- **Runs:** every run ended `rc 0` (`logs/frames_r3*` and `logs/frames_pre_L1_*`). The probe copy takes `SWALL_LOOK`
  (0 for the map look, 1 for the ink plan): `tools/_swall_probe.gd.txt`.
- **#3:** in both looks the wall runs straight behind the quay, which is clear of it, with one notch at the lane head.
- **#7:** the landing as in round 2.
- **#10:** a short stretch at the crop's lower-left edge.
- **#1:** 0 pixels differ, in both looks and both forms.

### Checks

- **Unit tests:** 54 wallhug tests.
- **Mutants:** each run in isolation (`tools/mutants3.py.txt`, `logs/mutants3_result.txt`; G2 and P2 alone,
  `logs/mutants3_g2_p2.txt`).
  - **Killed:** A, B, C, E, E2, F, G, G2, H, I, J, J2, J3, S, K, L, N, O, O2, P, Q, Q2, Q3, M.
    - Q drops the map look's street term.
    - Q2 drops the map look's curtain.
    - Q3 sets the minimum side to the ink plan's.
    - G2 was killed after the rounding case was added.
  - **Survived:** P2, on the untangle path: reached once by the fixtures, never where it changes the result.
- **`_rivertown_probe.gd --quick`**, app state: `RESULT: PASS (0 failed) checks=20` (`logs/rivertown_quick_after3.txt`).
- **`par_test`**, on the rebased commit: OK, passed 7 512, failed 0, ignored 231, 81 binaries, doctests 1 / 0
  (`logs/par_test_after3.txt`). Clippy reports nothing new.

## Round 4 (2026-12-20, third verifier)

The third verifier's files are in `C:/cw/v3_scr/`, outside the tree. Its `ov.py` is kept here as `tools/ov.py.txt`.

### What was wrong

- **#7, north of the landing.** The round-3 ring ran 4-7 m inland of the old wall (old `x = 1562.5`; new
  `(1562.5, 1094) -> (1567.4, 1117) -> (1569.4, 1232)`). It lay under a row of about ten houses for about 140 m. In
  the map look their roofs covered the wall; in the ink plan they drew red, as outside.
- **Cause:** the lot rule spared a lot whose centre lay under the new line's drawn stroke (within `wall_half`). It
  looked only at the lot's centre. Those lots reached about 5.4 m past the line. Their houses are built to the lot's
  edge after the wall, so they ended up under the wall and outside it.
  - My frames missed this because they were centred on the landing.
  - The verifier's mutant V1 (spare at 2.25 m) left #7 unchanged, because those centres were 1.2 m past the line.
- **Prose:**
  - `drawn_wall_half_m` called the bastioned wall "a curtain-width line". Its trace is drawn 5.5 m wide, and
    `settle_wall_on_shore` returns before any bastioned wall, so that arm is never reached.
  - STATUS's round 3 said "No class is worse" on six towns. Only four change, and #7's houses were worse.
  - The "no class worse" line in this README covers street classes only.
  - P2's path is reached once by the fixtures, though never where the gate changes the result.

### Change

- **Footprint check.** A lot is spared only where every corner of it that the line leaves outside lies within
  `wall_half` of the line (`lot_under_stroke`), so all of it is inside the wall or under its stroke.
  - `settle_on_shore` takes the lots' polygons as `plots`, in the order of `lots`. `settle_wall_on_shore` passes the
    parcels' polygons.
  - `wall_half` is the map look's, the wider look's, so the check holds in both looks.
- **Two rules tried and dropped.** Both made all four towns fall back to their walls from before the work, #3 included:
  - refusing a line that cuts more lots than the old run did, counted over the run;
  - refusing a line that cuts any lot the old run did not.
- **Rules version.** `URBAN_RULES_VERSION` is 30. The pinned hashes are unchanged.

### Result

- **#7 and #10 fall back to their walls from before the work.** With the footprint check, every line laid behind
  their streets leaves a lot reaching past the stroke.
  - Their dumps are byte-identical to `3a282bfb`'s.
  - Their ink-plan frames are pixel-identical to the frames from before the work (0 pixels differ, desktop and phone).
  - Their straightening is lost with it: #7's three right-angle turns and #10's two are back.
- **483920 #0 and #3 still change.**
- **Unchanged towns.** Over the 474 towns, **472 are byte-identical to before the work**.

**Houses under the wall** (`tools/covered.py.txt`, `logs/houses_under_wall_r3_r4.txt`). Each cell gives before →
round 3 → round 4.

- **under, inside:** buildings with their centre inside the ring and within the wall's drawn half-width of it (ink
  2.25 m, map 4.0 m).
- **under, outside:** the same with the centre outside, the verifier's `under`.
- **outside:** every building with its centre outside the ring.

| town | look | under, inside | under, outside | outside |
|---|---|---|---|---|
| 483920 #0 | ink | 74 → 74 → 74 | 70 → 70 → 70 | 564 → 565 → 565 |
| 483920 #0 | map | 111 → 113 → 113 | 122 → 120 → 120 | 564 → 565 → 565 |
| 483920 #3 | ink | 44 → 35 → 35 | 21 → 12 → 12 | 1203 → 1174 → 1174 |
| 483920 #3 | map | 105 → 97 → 97 | 51 → 44 → 44 | 1203 → 1174 → 1174 |
| 483920 #7 | ink | 37 → 21 → **37** | 61 → 71 → **61** | 1096 → 1108 → **1096** |
| 483920 #7 | map | 55 → 39 → **55** | 63 → 75 → **63** | 1096 → 1108 → **1096** |
| 483920 #10 | ink | 72 → 66 → **72** | 25 → 31 → **25** | 1585 → 1582 → **1585** |
| 483920 #10 | map | 109 → 101 → **109** | 70 → 69 → **70** | 1585 → 1582 → **1585** |

**#0 is not clean.** Its change dates from round 1 and is the same in rounds 3 and 4. Against before the work, it has
one more building outside (564 → 565) and two more inside under the map look's stroke (111 → 113).

- The ring moves at nine vertices, near `(1671, 1386)` to `(1694, 1430)`, and 180 buildings downstream are re-platted.
- No building that stood inside before stands outside now.
- One house, at `(1660.7, 1405.5)`, is newly within 4.0 m of the ring (3.1 m).
- The other differences are re-platted lots, among them the faubourg.
- The verifier's `under` is 2 lower in the map look.
- This is listed in `OUTSTANDING_WORK.md`.

**Why #3 may rely on sparing a lot under the stroke.** The verifier found that with 2.25 m (V1), #3 falls back
entirely.

- #3's line is laid right behind the lots that front its waterfront street. Some of those lots' centres fall just
  past it.
- With the footprint check, a spared lot lies wholly inside the wall or under its drawn stroke in the default map
  look (4.0 m a side). It is not left outside the wall in that look.
- In the ink plan (2.25 m a side), up to 1.75 m of such a lot shows past the drawn wall. That is a judgement.
- The measure bears it out: #3's houses under the wall and outside it are fewer than before the work in both looks.

**#3's 70-degree dip** at `(1273, 1197)` is still there. The footprint check does not remove it: the line there passes
the check. I did not trace it further. In the ink plan, the U's bottom row
still draws outside (`ink_town3_z1_after4.png`). Listed in `OUTSTANDING_WORK.md`.

**Waterfront turns** over both seeds:

| | ra | t60 | teeth | deg/km |
|---|---|---|---|---|
| before | 55 | 92 | 55 | 749 |
| round 3 | 25 | 62 | 30 | 660 |
| round 4 | 30 | 67 | 32 | 674 |

**Street overlap** in both looks (`logs/overlap4_both_looks.txt`): #3 as in round 3, with quay 0 in both looks. #0 is
unchanged from before but for 2 m of quay near a tower in the map look.

### Frames (opened and looked at)

- **What:** each changed town's whole waterfront (x1 frames), with #7 and #10 as well, in both looks (map look
  `*_after4.png`, ink plan `ink_*_after4.png`), desktop and phone.
- **#0 before:** in both looks (`town0_*_before.png`, `ink_town0_*_before.png`).
- **Runs:** every run ended `rc 0` (`logs/frames_r4_*`, `logs/frames_pre0_*`). The towns are chosen with
  `tools/frames4.sh.txt`'s `TOWNS`.
- **#7 and #10:** the old walls. Their ink frames are pixel-identical to before the work.
- **#0:** one short stretch changes, at the east end of the shore.
- **#3:** as in round 3.

### Checks

- **Unit tests:** 55 wallhug tests. The new test `a_lot_reaching_past_the_wall_refuses_the_street_following_line` is
  the only test that turns red when the footprint check is dropped (mutant R).
- **Mutants:** each run in isolation (`tools/mutants4.py.txt`, `logs/mutants4_result.txt`, `logs/mutants4_g2_p2.txt`).
  - **Killed:** A, B, C, E, E2, F, G, G2, H, I, J, J2, J3, S, K, L, N, O, O2, P, Q, Q2, Q3, R, R2, M.
  - **Survived:** P2.
- **`_rivertown_probe.gd --quick`**, app state: `RESULT: PASS (0 failed) checks=20`
  (`logs/rivertown_quick_after4.txt`).
- **`par_test`:** `logs/par_test_after4.txt`.

## Not done

What is left is in `OUTSTANDING_WORK.md` ("Straight-shore wall, what is left"):

- the 23 right-angle turns that remain, among them #19's jog, which the guard keeps;
- #5's dense towers, which predate this change;
- no run at 2 048 cells and no lake town.

`tools/` keeps the scratch runners as text. To run them, copy `_swall_probe.gd` (and a `.tscn` that loads it) into a
project copy with the main tree's `.godot` and `*.import` files.

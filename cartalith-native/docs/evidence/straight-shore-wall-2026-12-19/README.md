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
  - Both come from `godot-project/shell/urban_layout_draw.gd`'s `WALL_W`, `W_FILL` and the 2.4 m casing.
  - A riverbank house line (`BANK_CLASS`) is not drawn, so it has no band. The line may run in front of it, and a
    riverbank's houses come inside the wall.
- **`line_clears`** judges every street sample against the drawn line. A line that comes within a sample's band is
  refused.
- **The simplify only moves inland.** It is now `simplify_out` turned to the land, and its result must still clear.
- **Flat tops.** `local_offset`'s plateau is at least half of `SETTLE_LOCAL_MIN_SIDE_M` wide, so the line rises
  behind a lane head with a flat top, not a point. This is what removes the V's.
- **No side shorter than two tower radii** (`SETTLE_LOCAL_MIN_SIDE_M` = 7.2 m).
  - `merge_short_sides` drops the vertex of a short side, outer first. It only keeps a result that still clears.
  - `drop_loose_ends` closes up a run's end vertex that makes a short side and lies within 1.5 m of the chord.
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
    - **H:** `clears` dropped from the `find`. The simplify and the merge already check `clears`, and the offset
      clearance enforces the band on the samples, so the extra check is a backstop.
    - **P2:** the gate on `drop_loose_ends` on the untangle path. No fixture reaches that path with a loose end.
- **`_rivertown_probe.gd --quick`**, app state: `RESULT: PASS (0 failed) checks=20` (`logs/rivertown_quick_after2.txt`; the probe file as of the rebase onto `addca596`).
- **`python -I cartalith-native/tools/par_test.py`** on the rebased commit: OK, passed 7 509, failed 0, ignored 231,
  81 binaries, doctests 1 / 0 (`logs/par_test_after2.txt`). Clippy reports nothing new in `wallhug` or `town_freeze`.

## Not done

What is left is in `OUTSTANDING_WORK.md` ("Straight-shore wall, what is left"):

- the 23 right-angle turns that remain, among them #19's jog, which the guard keeps;
- #5's dense towers, which predate this change;
- no run at 2 048 cells and no lake town.

`tools/` keeps the scratch runners as text. To run them, copy `_swall_probe.gd` (and a `.tscn` that loads it) into a
project copy with the main tree's `.godot` and `*.import` files.

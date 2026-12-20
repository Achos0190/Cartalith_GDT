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
- **#10, river 1 333 m:** the change is a short stretch outside the x4 crop; the x4 frames are the same.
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

## Not done

What is left is in `OUTSTANDING_WORK.md` ("Straight-shore wall, what is left"):

- the 23 right-angle turns that remain, among them #19's jog, which the guard keeps;
- #5's dense towers, which predate this change;
- no run at 2 048 cells and no lake town.

`tools/` keeps the scratch runners as text. To run them, copy `_swall_probe.gd` (and a `.tscn` that loads it) into a
project copy with the main tree's `.godot` and `*.import` files.

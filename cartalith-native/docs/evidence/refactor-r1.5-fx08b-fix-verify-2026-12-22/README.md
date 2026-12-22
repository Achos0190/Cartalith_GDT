# `r1.5-fx08b-fix`: check of the six fixes (2026-12-22)

Tree: `r1.5-fx08b-fix` (`4277df83a`) and one commit of mine, the `_llmundoregen_probe` split you decided. Branch `r1.5-fx08b-fix-verify`, not pushed. No shell or
engine code was changed.

**Verdict: MERGE.** The six faults are fixed. One small silent loss is left, G1. It is the same loss as "Center landmasses" clearing the picked stops, which you put on
the list and not in the way, so I put it there too. By the first brief's rule ("any silent loss is a FIX FIRST") it would hold the merge: your call, the fix is one line.

## The six faults, with my own reproductions

| # | Result |
|---|---|
| F1 | holds: the layering test is green in the full suite |
| F2 | holds: region projects of 256 x 100, 256 x 256 (500 km) and a whole world, each over a world of the other type, and one over its own type: Generate means the project. Also after the New world window was opened and shut, also at 612.5 km. A plain project is still itself after Generate |
| F3 | holds: 21 things, each alone on a world, each walked to its end (leg `quiet`). Every one that another seed drops is named. Not asked: nothing at all, colour marks, the world's own name style; the last two are still there afterwards. **So dropping "colour marks" from the list is right.** A terrain stroke counts also while biome is the layer shown |
| F4 | holds, read in the panel's own card |
| F5 | the sentence is true now. Attaching the note again works, but the row stays in the list until the old link is unlinked in the note ("Attached to") |
| F6 | holds: road, and conflict; the line drawn is where the engine has it |

## Found

**G1. Stops picked for a journey are gone after a failed run, without a word.** Pick a stop, press Generate, the run fails: the stop is gone, and
"Generate again", which the card says brings everything back, does not bring it back. A road, a route and a conflict begun do come back (leg `failbegun`).
`journey_planner_view.gd::setup`: `world_loaded` clears the stops, and a failed run emits it. Fix: not while `bridge.regenerate_held()`. A normal kept run keeps them,
as claimed. It is the same loss as the known one at "Center landmasses".

## Beyond the brief

- `LinkStore::refile_marks`: notes, pictures, choices and events follow a mark; a mutant on the events is caught.
- Lines drawn again after a rebuild: only for the tool that is armed; with Inspect, Measure, Sculpt or Colour armed nothing is drawn.
- A conflict begun does not go to another world, and stays over an edit of the ground in place.
- Picked stops over a kept run: the row is the town on that spot, or none when it left the list (leg `survivors`).

## `_llmundoregen_probe`

The one check is two now, and both pass on desktop and tablet:

- **a.** everything but the numbers is the same: the digest without `ways_generated`, places, roads (their ends by town name), lanes, provinces, landmasses,
  factions, claimed cells.
- **b.** 8 of 15 towns carry a note and keep their number; no old number names another town. Control: 7 numbers were dealt anew.

A rebuild that leaves a noted town waiting opens the waiting list over the card, so the probe closes it.

| Mutant that changes the world after a kept run | Result |
|---|---|
| one ground cell 0.001 higher (engine) | **a** red, nothing else |
| one inhabitant more in one town | **a** red |
| every number one up (engine) | **a** and both **b** red |

**The panel-height line** is an old bar, not a fault. It wants the idle transcript below 150 px (2026-11-17). Since owner finding F4 (`4b90dad85`, 2026-11-22) that floor is 200 px on
purpose. This is on `main`, so it predates the refactor. The floor does let go, from 380 to 200; a user sees nothing wrong. Left red: the bar needs 200.
On the phone form the probe stops early with five red lines, the same five with the probe as it was.

## Other mutants

| Mutant | Builder's probe |
|---|---|
| `label_styles_uncounted` | caught |
| `events_stay_under_the_old_number` | caught |
| `a_picked_stop_keeps_its_old_row`, `conflict_world_not_noted`, `lock_not_told_after_an_open` | **survive**; the app does all three right (`survivors`) |
| `numbers_dealt_again`: ids named by the old places are not reserved | **survives** `_llmundoregen_probe`: other code keeps them apart there |

**An interruption.** At about 22:06 another agent stopped its own `mut2.py` by file name and hit mine too, so its restore did not run and a shell mutant stayed in my project copy
`C:/cw/s3v_run`. Everything run on that copy after it was thrown away and run again: `UR_a_town_grows_by_one` and all engine mutants (`logs/mutants_void.txt` has the void rows).
Before that the copy was synced, its shell folder compared with this tree (equal), and the library built again from clean source. My first form of that town
mutant did nothing (the engine lists no settlements on the worker thread) and passed; it now runs on the main thread.
At the end `C:/cw/fx08` holds no mutant: no difference to the commit in `crates/` or `shell/`.

## `SAVEFILE_COMPAT.md`

Spot-checked against the writers and files saved here: `network`, `parked` and its `reason` words, `named_*`, `unlogged`, `layer`, bookmarks with a negative id. All right.

## Gates, final tree

| Gate | Result |
|---|---|
| Full suite (`par_test.py`) | 7715 passed, 0 failed, 249 ignored, 88 programs |
| clippy against R0 | 5 new, 9 gone: the same as before this step |
| GT-world | 420 lines, `cfc29afb...` |
| GT-bench CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235` |
| `frame_gate.py`, `factionhub` and `declutter`, desktop and phone, against the shell of `claude/codebase-refactor` | PASS: 65 frames, 1 337 lines; notes of 79 and 229 px, the ones the shell-bugs README explains |

## Listed, not fixed

- The assistant's "Generate is locked" line shows broken characters for "▸" (`llm_assistant_window.gd::_apply_effect_text`).
- "Center landmasses" clears the stops picked for a journey.
- "Invalid polygon data, triangulation failed" in `_existonly` (`pin_marker.gd::draw`, from the settlement pins); also on `r1.5-shell-bugs` alone.

## Not run

A device, the GPU arm, GT-coast, GT-save, `newworld_sync` and the rest of the builder's probe set (his runs stand); `failbegun` and `quiet` ran without a window. No image was opened.

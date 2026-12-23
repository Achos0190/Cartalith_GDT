# R1.5: the GUI texts on top of the two shell lanes (2026-12-23)

Branch `r1.5-shell-merge-texts`: `r1.5-shell-merge` (`2ad1b449d`) with `r1.5-gui-texts` (`74175fb18`) merged in. No conflicts; 14 files joined by git. Kept apart because the owner has still to read the texts.
The other branch's account: `../refactor-r1.5-shell-merge-2026-12-23/README.md`.

**Verdict: the two fit together. Before the texts are merged, mend texts 1 to 3 below;** 4 and 5 are choices of words.

## Texts of `74175fb18` that are not right at the code (about 32 read)

| # | Text | At the code | New or older |
|---|---|---|---|
| 1 | Sculpt, Plateau: "High land with a flat top; terraces cut its slopes into steps." | The terraces are on the top: `sculpt.rs`, `FeatureParams::Plateau` rounds the noise of the top to that many levels; its test is called `plateau_quantizes_its_top_into_the_requested_number_of_terraces`. The slopes are the brush's soft edge | New |
| 2 | "Out of date: the climate was not worked out again after ..." | `EngineBridge.STALE_REASONS` has no sentence for three reasons the engine gives: `sea_level` (`sea_live_bridge.rs`), `restore_new_world_rules` and `revert_new_world_rules` (`lib.rs`). They come out as "after sea level" and "after restore new world rules" | New (before, the raw name stood there) |
| 3 | Preferences, Processor threads: "Automatic ... one thread for each processor core" | True. But the row below still says "all but four cores (default)", and the default is Automatic (`_restore_cpu_pref`) | The second text is older; side by side they contradict |
| 4 | Town viewer, Walls: "Auto follows the size, threat and wealth of the place." | `um_wall_spec` reads the kind of place, its people, its age, the garrison speciality, the Fortified trait and rough ground. "Threat" is the trait and "wealth" the number of people; the user finds neither word | New, loose |
| 5 | CIVIL, Military: "Below 1 the standing army is smaller by that much" | Not for the two industrial farming levels, where the loss has a floor (`INDUSTRIAL_BUDGET_ECOLOGY_FLOOR`) | New, exact but for them |

**Read and right**: farming hint of the standard plow; the three reasons why erosion is not repeated; rock paint and what a save keeps; market square, wall, harbour, ford and crossing lines of the town plan; Mountains, Hills, Cliff (high side
on the left), Canyon, Lake, Basin, Freehand; hue, saturation, lightness; Re-route ("the route stays as it is"); Save journey (first or last settlement); Select all in WORLD and CARTO; graphics card; 3.4x; spacing 18 %; scatter; grid steps for new strokes;
pen pressure; every fifth contour thicker; a hidden kind of place can still be clicked; icons that overlap a label; landmarks 0 to 200; levy up to 90 %; Generate roads; plates of an imported heightmap; no longitude for a region; painted lakes.

## Checks

| Check | Result |
|---|---|
| `_guitext_probe`, three forms | 31 checks each, none failed |
| The word list over the new words of both shell lanes | none of the listed words on the screen (90 strings; the three hits are two file paths and a key). `tests/gui_text_words.rs` passes with them in the tree |
| Touched crates | 5 744 passed, 0 failed, 253 ignored, 68 programs. The full suite ran on `r1.5-shell-merge` |
| Waiting list, desktop, windowed | `_regenflow_probe`, twelve legs: 277 checks, none failed. The checker's own legs: the same red lines as on `r1.5-shell-merge`, known there |
| Close button, desktop | the checker's eight legs and the lane's `world` (271 checks), `save`, `export`: one red line, Esc after a click beside the question, older |

In a window one more line of `_waitverify_probe` is red, on both branches: after the planner its press on a row does not arrive. The planner's own window, 1 280 x 800, still lies over the dock there (leg `afterplanner`): the probe's fault.

**`_landmark_probe`'s red line is older**: "the engine flags the seven kinds whose scorer reads the viewshed, got 10, want 7" is red on the shell and probe of `c5bb7b95e` as well (with the library of `r1.5-shell-merge`,
whose landmark code is the base's).

## Not run

The full suite here; tablet and phone for the shell probes here (done on `r1.5-shell-merge`); the other texts of the lane; a device. Nobody looked at a picture.

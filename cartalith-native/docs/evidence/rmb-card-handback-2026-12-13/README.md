# Two desktop shell faults, 2026-12-13: the right-button drag under the card, and the town title's T2

Shell at `origin/main` ec11fa81 plus this change; debug dll built from the same tree. Every run went through
`cartalith-native/tools/fennara_drive.py` (the real windowed shell, scratch APPDATA / LOCALAPPDATA /
`CARTALITH_CONFIG_PATH` under `C:/cw/<root>`, `--fresh`), launched by `run.sh` here. "Before" is a scratch root whose
`shell/context_card.gd`, `map_overlay.gd` and `shell/viewport_host.gd` are `HEAD`'s; "after" carries the change. The
drives are the same file in both.

## 1. The right-button drag never reached the ring (desktop)

**Confirmed with real mouse events.** `tools/ringdock_repaint_drive.gd` sends the right button through
`Input.parse_input_event` (`InputEventMouseButton` / `InputEventMouseMotion`, device 0, the id a physical mouse has), so
Godot routes each one through the window and its embedded card exactly as it routes a physical mouse's event; nothing is
pushed into a viewport by hand. Before: after the 300 ms hold opened the card beside the ring, the slide onto the
Assistant dock chip lit nothing (caption "ring · centre cancels") and the release left the ring open
(`logs/rd_desk_before.txt`, `frames/ring_desktop_before_01_slide.png`).

**Cause:** the card, an embedded `PopupPanel`, is the focused window and takes every mouse event; its
`_on_card_window_input` handed back only emulated (touch) motion and the LEFT release (CQ-5's tablet fix).

**Fix (ponytail: the same hand-back):** `context_card.gd::_on_card_window_input` also hands back motion with the right
button held and the right button's release while `MapOverlay.rmb_ring_active()` (a right press outstanding, `_rmb_press`)
says the ring gesture is live. After: the slide hovers "Dock · Assistant", the release closes the ring and opens the Ask
tab, a frame is drawn after it (`logs/rd_desk_after2.txt`, `frames/ring_desktop_after_01_slide.png`,
`frames/ring_desktop_after_02_lift.png`). Tablet 1700 x 1000 green before and after (`logs/rd_tab_*.txt`); its frames
differ only in the bottom readout row (y 744..750 of the 1280 x 760 capture: the repaint timing).

## 2. The desktop town title's T2 (a drag on the title moved nothing)

**Not the drive's `_drag`: a shell fault.** Instrumented runs (`logs/tt_desk_diag4.txt`, `logs/tt_desk_diag_press_target.txt`;
temporary `DIAG` lines, removed): the camera did not move across T1's click (-52131, -24427 at x64), but the viewport went
from 950 to 948 px wide (370 -> 372: the click opens the Labels category and the CARTO dock grows 2 px) and the title box
went from x 432.6 to 324.8. The map is fitted to the viewport (`MapOverlay._displayed_rect`, scale = min(w / gw, h / gh)),
so a resize rescales the map about the camera origin while `_camera.position` stays in screen pixels: 52131 x 2 / 950 =
110 px, the 108 px measured. T2's press then landed on the map's "CARTO" badge label (`mouse_filter` PASS, rect
420..479 x 129..153), not the map, so the Label tool never saw it. Compare `frames/title_desktop_before_01_title.png`
with `frames/title_desktop_before_02_selected.png`: the whole town slides left on the click.

**Fix:** `ViewportHost._keep_view_centre_on_resize` (first on `resized`) re-solves the camera so the map point at the
view's centre stays there, at the same zoom, using the fit at the old size (`MapOverlay.displayed_rect_for`, the one
formula `_displayed_rect` now calls). After: the title moves 1.9 px on the click, T2 to T4 and save pass, **28 checks,
0 failures** (`logs/tt_desk_after.txt`, again in `logs/tt_desk_final.txt`; before 4 failures, `logs/tt_desk_before.txt`), and the reopen leg 12 / 0 (`logs/ttr_desk_reopen.txt`). New check **T1c** (not the
phone, whose tap may re-centre on purpose): the click leaves the title within 3 px of where it was. Tablet 28 / 0 before
and after; frames differ only in the bottom readout row and the save dialog's scratch-root path. Phone 450 x 975: 29 / 0 before and after (`logs/tt_phone_*.txt`), frames identical but for a
6 x 8 px patch of the top readout (the resize path also runs there). Desktop frames before
the click are pixel-identical above the readout.

## Mutants (`mutants.py`, exact literal, scratch root only, restored in `finally`)

| Mutant | Drive | Result |
|---|---|---|
| `no_rmb_release` (the right release not handed back) | ringdock, desktop | KILLED: ring stays open, Ask tab not shown, 0 frames |
| `no_rmb_motion` (right-button motion not handed back) | ringdock, desktop | KILLED: no dock hover ("ring · centre cancels"), ring stays open |
| `no_resize_keep` (the resize hook unconnected) | town_title, desktop | KILLED: T1c (432.6 -> 324.8), T2, T2c, T2d |

The un-mutated controls are the green after-runs above (`logs/rd_desk_after2.txt`, `logs/tt_desk_after.txt`).

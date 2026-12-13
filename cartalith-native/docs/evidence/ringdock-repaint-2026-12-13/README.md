# Ring dock repaint fault (Pad 2026-12-12, second pass item 1): shell-side reproduction attempt, 2026-12-13

The Pad defect: after a touch hold, a slide onto the ring dock's Assistant chip and a lift, the chip ran (the Ask
panel opened) but the screen stopped repainting until a key event (`../device-pad-2026-12-12/README.md`, "Second pass",
CQ-5; frames `g02_after_lift.jpg` to `g07_esc.jpg`).

## What was run

`cartalith-native/godot-project/tools/ringdock_repaint_drive.gd`, through `cartalith-native/tools/fennara_drive.py`
(the real shell owns its window, so `OS.low_processor_usage_mode` is on, as on the device; a probe hosted in a
SubViewport never turns it on). Shell at `origin/main` 2d3868be, debug dll built from the same tree. The finger is sent
through `Input.parse_input_event` (`InputEventScreenTouch` / `ScreenDrag`), so the mouse events are Godot's own
emulation, as on Android. The Assistant chip is made LIVE with a dead local URL and a consented origin (nothing is sent).
Frames drawn are counted with `Engine.get_frames_drawn()` over one second after the lift and after a later zoom.

| Form | Result | Log |
|---|---|---|
| Tablet (1700 x 1000, `--force-touch --density=1.0`) | **Does not reproduce.** Hold opens ring + card, the slide hovers "Dock · Assistant", the lift closes the ring and opens the Ask tab (focus in its TextEdit, the card stays open); **1 frame drawn after the lift, 18 after a zoom**; the frame after the lift shows the ring gone and the card re-placed | `tablet.log`, `tablet_01_before_lift.png`, `tablet_02_after_lift.png` |
| Desktop (1600 x 900, right-button hold) | **Different fault found:** after the 300 ms hold opens the card, the right-button drag never reaches the ring (caption stays "ring · centre cancels", no dock hover) and the release does not close it. The card, an embedded `PopupPanel`, is the focused window and takes every mouse event; `context_card.gd::_on_card_window_input` hands back only emulated (touch) motion and the LEFT release. Nothing was drawn after the release because nothing changed | `desktop.log`, `desktop_01_rmb_slide_swallowed.png` |
| Phone (450 x 975) | Not applicable: the phone's hold opens its own sheet, no cartwheel and so no dock | `phone.log` |

**Mutant:** `mutant_render_stop.py` turns the render loop off right after a ring pick runs
(`context_broker.gd::ring_release`, scratch copy only, restored). The drive goes red (0 frames after the lift, 0 after
the zoom), and its frame (`tablet_mutant_02_after_lift.png`) looks like the Pad's `g02_after_lift.jpg`: ring and card
still drawn while the Ask tab has opened underneath. So the drive can see the device's symptom; the shell does not
produce it off-device.

## What this leaves

- The fault is not in the shell's ring / dock / card code as it runs on Windows with idle mode on. It needs an
  Android-only factor. The leading candidate: the chip's action focuses a text field (the Ask tab's TextEdit,
  `llm_assistant_window.gd` `_input.grab_focus.call_deferred()`), which on Android raises the soft keyboard, while the
  card is still the focused embedded window. The hold card's "Label manager…" item (item 2) does the same: the window's
  `open()` focuses its search field (`label_manager_window.gd::open`). Records ▸ Label manager… also focuses it but opens
  from a menu that has already closed, and works. This is a hypothesis, not a finding.
- The OnePlus 6T cannot reach this path: the class is decided by the screen's shortest side in dp (Ruling EM), 384 dp
  on the 6T, so it is always the phone form and has no cartwheel. The Pad was reserved for another lane.
- Device re-check owed on the Pad (see `OUTSTANDING_WORK.md`): with a FINGER, repeat hold, slide, lift onto the
  Assistant chip; then onto a dock chip that focuses no text field (pin one to the dock first in Customise, for example Factions, and remove it after); then the hold
  card's Label manager… item. Record whether the soft keyboard appears, `adb shell dumpsys input_method | grep -i
  mInputShown`, and whether a tap afterwards repaints. If only the text-field cases freeze, the keyboard is the factor.

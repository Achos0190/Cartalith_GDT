# Four small shell items (Ruling LC item 43 and the owner's picture, 2026-12-23)

Branch `r1.5-shell-small`, from `r1.5-shell-merge-texts` (f2c98867a). One commit each. Tools in `tools/`, logs in `logs/`.

## 1. The x of a pop-out whose own question is open is that question's Cancel

**Cause.** Godot drops the close request of a window that has an exclusive child and tells no script. Letting it through (as `modal_gate.gd`
does for the main window) is no way out for a pop-out: `AcceptDialog` answers a close by queueing its own hide, which nothing can take
back, so the window would go and the question with it.

**Fix.** `PopoutClose.hold` (`popout_close.rs`) keeps `WM_CLOSE` of that one window back while a question is open over it, and gives the
window its own procedure back afterwards. `shell/popout_close.gd`, one node in each native window, presses the question's Cancel
(`DccWidgets.cancel_button`): the card's own cancel button whatever it says, the stock confirmation's, or the "Cancel" of the shell's
file browser and folder picker.

- Two questions: the upper one is answered, the next x answers the lower one.
- No Cancel (a card without one, a message with only OK): nothing happens. The question and the window stay.
- During a run: nothing happens, as for every button there (`BusyOverlay`).
- Alt+F4 and the system menu's Close are the same request.
- Windows only. Elsewhere the x stays dropped while a question is open, as Godot has it. Tablet and phone have no pop-outs.

`layering.rs` lists the new file with its 7 lines without Godot in them (an empty struct, as in `progress_bridge.rs`); the total stays under
its ceiling.

## 2. GT-frame reports rounding

A masked frame whose only differences are one step of 255, in at most 24 pixels, none beside another in the next column, is printed as
`ROUNDING` with its places and does not fail. "One pixel wide" is the shell finds check's own wording ("single pixel columns at letter
edges"), and every real case in the kept frames is an upright column of 3 to 13 pixels. Frames compared byte for byte still fail.
The rule stands in `REFACTOR_PLAN.md` (GT-frame) and in the head of `tools/frame_gate.py`.

## 3. Search offers a setting only while it has a control

Asked of the controls: `DccWidgets.as_param` marks a control with the setting it sets, `CommandIndex` lists a setting only while such a
control exists. No list of names in the shell.

- 153 settings listed before, 116 now. 37 rows went: 36 without any control and GPU acceleration, which stays findable as its row in
  Preferences. The text audit counted 35; the 36th is `ws_tect_editable`, which is not in its list.
- The other way: 14 settings of the New world form and CIVIL's garrison dial stay, and a press now opens them. Before, it said
  "This setting has no control."
- `_searchsettings_probe` holds the list of settings without a control as a tripwire: a new one makes it red.
- The assistant is not touched: it reaches settings through `param_get`, not through Search.
- `fgui2_walk` prints the number of command rows; that number falls by 37.

## 4. Pop out and Dock are icons

Two glyphs in `DccIcons` after the owner's picture, in the set's one stroke, so thinner than his. Words stay as tooltip and as the screen
reader's name. The button row's two ends are now boxes kept equally wide (`PopoutHost._balance`), because the Follow chip is wider than the
icon alone. That also puts Close in the middle of a popped-out window, where "Fit screen" used to push it aside.
The picture for the owner: `frames/popout_icon.png`.

Found on the way: the light palette never reached a dialog's button row (an internal child, which `_recolor_subtree` skipped). Pop out,
Fit screen and Follow stayed dark there. They now follow the palette, disabled icons too.
The docked note's own "Pop out" button (`right_dock.gd`) is another button and still has its word.

## New words

None.

## Checks

On the merge with `r1.5-shell-merge-texts` (efcaf315f), DLL of this branch.

| Item | Before | After | Mutants caught |
|---|---|---|---|
| 1, `_popx_probe` | 18 red, x and Alt+F4 dropped | 34 checks pass; tablet and phone: no pop-outs | 8 of 8 (`popx_mutants.txt`) |
| 2, `frame_gate_selftest.py` | 2 red | 62 checks pass | 7 of 7 (`rounding_mutants.txt`) |
| 3, `_searchsettings_probe` | 36 without a control listed | 15 checks pass on each form; `_ms9_probe --only param` presses each setting, 660 to 662 checks | 7 of 7 |
| 4, `_popicon_probe` | red in every window | 163 checks pass, eight windows, both palettes, four states | 7 of 7 (`popicon_mutants.txt`) |

The close button's own probe (leg `world`) and the checkers' legs (`block`, `swap`, `popout`, `typing`) pass on the desktop, tablet and
phone, except `popout` on tablet and phone: its control wants a native window, and those forms have none.

**Neighbouring probes** (`neighbours_*.txt`): roster, windows, planner, dialogs, context windows, F3. No line is red that was not red
before. Many were red before: these probes count one operating system window more than they expect, on every form, also on f2c98867a.
Not looked into here. The first run in `neighbours_new.txt` shows `popicon` with 6 red lines: the light palette fault above and the
probe's own mouse events, both mended since (`merged_tree.txt`).

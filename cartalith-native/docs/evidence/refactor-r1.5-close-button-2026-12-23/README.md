# The title bar's x always gets an answer

2026-12-23, branch `r1.5-close-button`, from `claude/codebase-refactor` 1f47f6cdf. GDScript only. Library: a copy of `fx08c-target`'s debug DLL.

## Fault

Godot drops the system's close request while the main window has an exclusive child (`Window::_event_callback`, 4.8 source), and every `AcceptDialog` is one by
default. With a dialog open the x and Alt+F4 did nothing. Every dialog `_closebutton_probe.gd` could open, x pressed over each (`logs/census.txt`):

| Form | Old: swallowed | Old: answered | New: answered |
|---|---|---|---|
| desktop | 30 | 8 | 39 of 39 |
| tablet | 33 | 4 | 38 of 38 |
| phone | 33 | 3 | 37 of 37 |

(The card "Force 3D Full?" opened in the walk of the new tree only, so the old rows are one short. Not looked into.)

- **Swallowed:** the start screen, New world, the save and open browsers, the question before a regenerate, every confirmation, the Data manager, asset library,
  vault, settings, export, travel library, rules, shortcuts, About and the rest.
- **Answered:** the windows that are not exclusive (on the desktop Factions, Conflicts, Landmark types, Label manager, Journey planner, Stylus tester), and Pack
  report and Validate pack, whose parent window is hidden. Those two had the opposite fault: clicks beside them reached the shell. Now they do not.
- **A generation** did not swallow it, but the question came up without taking input, so it could not be answered until the run was over.

## Fix

- `shell/modal_gate.gd` (new, one node, added in `DccShell._ready`). A dialog straight over the shell gets `transient = false` while it is open, so Godot does not
  hold it as the main window's exclusive child and the close arrives at `_close_requested`. It stays `exclusive`. The other thing Godot did, keeping mouse, touch
  and keys from the shell behind, the node does in `_input`, before every other `_input` of the shell.
- `app.gd`, `_close_requested`: while the app is busy it asks `_ask_exit_while_busy`. Saving needs the engine, which the worker holds, so the choice is to leave
  without saving or to keep waiting. When the run is over the ordinary question takes its place.
- `busy_overlay.gd`: that one question keeps its input during a run.

Not `exclusive = false` per dialog: about 30 windows, and code that reads `exclusive` would go wrong. The ordinary question opens over the open dialog through
`DccWidgets.stack_host`, as other questions already do. The first version listened to `visibility_changed` and missed the cards: `popup_centered` on an open window
sets `transient` again without a signal. So the open windows are looked at every frame.

**New texts** (all in `_ask_exit_while_busy`): "Cartalith is still busy, so nothing can be saved until it is done. Exit the app anyway?", "Keep waiting". "Exit
Cartalith" and "Discard and exit" existed. Pictures: `busy_question_*.png`.

## Checks

`_closebutton_probe.gd`: the shell in the real main window, real window messages, clicks and keys through the window. Three forms, 1600x900, 1280x800 and 393x852.

| Leg | Old | New, each form |
|---|---|---|
| `world`: x over every dialog; question on top and focused; dialog still open; nothing reaches the shell; Cancel leads back; no question answered | red | 241 / 235 / 229 checks, 0 failed |
| `welcome`: 5 clicks and 5 keys stay out (control: they get in once it is closed); then x ends the app | red | pass |
| `welcome_sys`, `welcome_alt`: the same with the system menu's Close and Alt+F4 | not run | pass |
| `busy`: answerable during the run, replaced after it | red | pass |
| `busy_exit`: "Discard and exit" during a run | red | pass |
| `first_run`: x during a first generation, nothing to lose | not run | pass |

`first_run` failed once on the desktop: the small world was finished before the close arrived. The leg now makes a larger one.

Mutants, 8 of 8 killed (`logs/mutants.txt`). A ninth had a syntax error and is replaced by `look_once`.

Neighbouring probes, 17 cells: 9 green. The 8 red ones fail with the same lines on the old tree (`logs/neighbours_*.txt`), so they are older: `backnav` desktop and
phone, `busysync`, `menuwire`, `asstfix` phone, `popdlg`, `regenflow` desktop and phone.

## Limits

- "Discard and exit" during a run, and the x during a first run, wait for the worker to finish (`EngineBridge._exit_tree`), as before. The window stands still until
  then. Measured only on worlds of 768 cells, where it is seconds.
- Pop-out windows (native): the x of a pop-out with a question of its own over it is still dropped by Godot. The main window's x is not affected. Not run.
- A dialog opened in the same moment as the close: one frame (about 16 ms) in which a close can still be dropped.
- Not run: `cargo test` (no Rust changed), `fgui2_walk`, a real tablet or phone, Linux, a screen reader.

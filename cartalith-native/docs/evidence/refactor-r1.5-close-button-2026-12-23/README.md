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

## New words, for the owner

| Where | Words |
|---|---|
| Exit question during a run | "Cartalith is still busy, so nothing can be saved until it is done. Exit the app anyway?", button "Keep waiting" |
| Exit question while a map picture is exported | "A map picture is still being exported. If you exit now, it stops. Exit the app?" |
| The busy card after "Discard and exit" in a run, and after the x in a first run | "CLOSING" and "Waiting for the current work to stop. This can take a moment." |

"Exit Cartalith" and "Discard and exit" existed. Pictures: `busy_question_*.png`, `closing_*.png`.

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

# After the check (2026-12-23, `refactor-r1.5-close-button-verify-2026-12-23`)

`r1.5-shell-finds-verify` (6780af9cc) is merged in, without conflict. Library: `shellc-target`'s debug DLL, 23:14; it lacks that branch's last engine commit
(FX-16c, which ways a right click offers), which nothing here touches. "Before" is this branch after the merge, without the commits below.

| # | Fault | What was done | Before | After |
|---|---|---|---|---|
| 1 | library pictures lost | nothing new: FX-17b's line (`generating = false` in `EngineBridge._exit_tree`) cures it. Shown by taking it out (mutant `no_flag`) | 0 of 60, both with "Discard and exit" and with the x in a first run (nothing unsaved) | 60 of 60, both, three forms |
| 2 | dialog in the project's picture | `_capture_preview_png` draws the shell's own canvas once more instead of reading the screen. Dialogs, menus and the busy card lie on canvases of their own. Every save with a picture goes through it | differs from the bare map by 92.6 of 255 on average | 0.00: the same picture, pixel for pixel |
| 3 | typed text not saved | the shell's fields already write on losing the focus, so a save takes the focus from them first. **Narrowed after the second look, fault 9: only "Save and …" in the exit question does** | "Aurelia" | "ZyxAurelia", three forms |
| 4 | a running export is not named | one sentence in the ordinary question; it can still save | not said | said during the export, gone after it |
| | the wait after "Discard and exit" | the busy card says that the app is closing; `quit()` still draws the frame it is called in | "generating" | "closing", at least one frame drawn, three forms |
| 5 | two mutants survived | leg `world`: a wheel notch over the map beside a card; clicks into the dialog under the question | survived | both killed |
| 7 | main x asks inside a pop-out | `DccWidgets.stack_host` looks only at dialogs drawn in the same window as its host | in the pop-out | in the main window |
| 8 | pan goes on without the button | one line in `viewport_host.gd`: a pan ends when the main window loses the focus, which an opening dialog takes | map moves | map still |

`_busysync_probe.gd` said that a picture taken with the busy card up must show the card; it now must not.

**Left, as a proposed row.** Fault 6: the x of a pop-out does nothing while its own question is open. The same node could let the close through, but then the
pop-out would shut with its question unanswered. What should happen there is a choice, so it is not done.

**Runs** (`logs/after_check_*.txt`). `_closebutton_probe.gd` on three forms: `world`, `welcome`, `welcome_alt`, `busy`, `busy_exit`, `first_run`, `save`, all green on
the final code; `export` green one build earlier (the exit then waited two frames more; the question is the same code). 6 mutants in 7 runs, all killed. A card covers the whole
map on the phone, so the wheel is tried on the desktop and the tablet only. Neighbouring probes, 15 cells: the same red lines as before, nothing new; the picture check in
`busysync` is green with its new expectation.

**Not run.** `regenflow` again (it was red on the old tree). `welcome_sys` again. The pop-out and the pan as checks of their own: they were measured with the verifier's legs, before and
after, on the desktop. The save in the 3D view: the picture is drawn from the same canvas, so it should show what the window shows, but this was not tried. How the closing card looks
on a real tablet or phone. `cargo test`.

# After the second look (2026-12-23)

| # | Fault | What was done | Before | After |
|---|---|---|---|---|
| 9 | after a save the next keys were the shell's: Delete and Enter deleted a town | typed text is taken over only by "Save and exit", "Save and close" and "Save and create", at the press of that button (`confirm_unsaved_world`). Ctrl+S, File > Save, Save as and Share project leave cursor, caret and text alone, and typed text out of the file, as before this branch | 219 towns of 220 after Ctrl+S, and one more gone after Share project | 220 of 220, the letter is corrected |
| 10 | "is still being exported" stayed after the export | `_ask_exit` takes the sentence out of the open question when the export ends or is cancelled | said | gone, the question stays |
| 11 | older: after Close project the asset library was not kept | own commit. `EngineBridge.close_world` is the only place that makes a new engine at run time. It writes the library out, then opens the same folder in the new engine | 0 of 60 on disk; 40 pictures added in the moment of closing were lost as well, and the library was empty for the rest of the session | 60 of 60: 40 in that moment, 5 each after the close, with a project opened, over a new world, after a second close; a second start of the app reads 60 |

The line the checker tried (`if then.is_valid()`) cures Ctrl+S but not Share project, which also has something following the save. It is the mutant `when_followed`.

**Limits.** After a "Save and exit" that fails, or whose Save as is cancelled, the typed text is taken over and the cursor is out of its field: the town and label panels build themselves anew when
they take text over. The user has pressed a button in a question by then, as with a click anywhere else in the shell. If the library cannot be written when a project closes (a full disk), what was
not written yet is lost; the console says so, nothing else does.

**Deleting a town has never been undoable** (by reading). `civ_delete_settlement` removes it and marks the layer as edited; it keeps no copy and writes no undo step, on the base tree and since it was
added (e63d5d916). `undo.rs` lists such edits as "no snapshot".

**Runs** (`logs/second_look_*.txt`), final code. `_closebutton_probe.gd`, three forms: `world`, `welcome`, `busy`, `busy_exit`, `first_run`, `save`, `export`, `library`; desktop and tablet: `typing` (town and
label, 19 checks; red on both before). The checker's legs: `typedel`, `typing` on desktop and tablet, `closelib`, `words`, `labels`, `values`, `lib`, `popout` on the desktop. All green; 220 towns
stay. Six mutants, all killed: `every_save`, `when_followed`, `no_commit`, `sentence_stays`, `no_reopen`, `no_flush`. Neighbours, 15 cells: the same red lines as before. In the checker's second probe
one helper is renamed (`_town_field_of`), because its parent now has a `_town_field`.

**Not run:** the `typing` leg on the phone (no keyboard there); Save as through the file browser's buttons; a full disk at Close project; `regenflow`; real devices; `cargo test`.

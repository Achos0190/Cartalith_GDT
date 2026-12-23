# Check apart: the title bar's x always gets an answer

2026-12-23, branch `r1.5-close-button-verify`, on `r1.5-close-button` 50ad7ffbe (base 1f47f6cdf). Not built by the one who checked it. Nothing was repaired.

**Verdict: MERGE AFTER fault 1 is fixed.** The blocking and the close do what the lane says. One case loses work that was
not lost before. It is narrow, and a line that cures it was tried. If that case is accepted, nothing else stops the merge.

How: `_closebutton_verify_probe.gd` (new), run on the tree with the fix ("new") and on the base ("old"), windowed, with real window messages for the
close and events through `Input.parse_input_event`, the road of the system's own events. Library: the builder's (debug). Printed lines: `logs/`.

## Faults

| # | Fault | New or older | Weight |
|---|---|---|---|
| 1 | "Discard and exit" during a run drops pictures of the asset library that are not on disk yet | **new** | work lost, narrow |
| 2 | "Save and exit" over an open dialog stores a picture of the dialog as the project's thumbnail | **new** | looks |
| 3 | "Save and exit" does not take text that was typed but not entered | older, **now in more windows** | small |
| 4 | The exit question does not say that a picture export is running and will stop | **new** | small |
| 5 | The builder's probe does not notice two ways of breaking the gate | new | test gap |
| 6 | The x of a pop-out is dropped while its own question is open | older | small |
| 7 | The main x then puts the exit question into the pop-out, not into the main window | older | small |
| 8 | A drag with the middle button goes on without the button after a dialog came up in between | older | small |

1. **Steps** (leg `lib`): add 60 pictures to the asset library, start a run at once, press the x, "Discard and exit". On disk afterwards: 0 of 60. Old tree, same
   steps: 60 of 60, because the question could only be answered after the run. New tree without a run (`libidle`): 60 of 60. The library belongs to the device, not to
   the world, so the user did not choose to discard it. Cause: `app.gd::_exit_tree` calls `flush_library_store`, which does nothing while `bridge.generating` is true.
   The worker has ended by then (`EngineBridge._exit_tree` waited for it), but nobody clears the flag. Tried in a throwaway copy, one run: `generating = false`
   after `wait_to_finish()` in `EngineBridge._exit_tree` gives 60 of 60. How long the
   loss is possible: the store had written the 60 small pictures by itself after 1.6 s (leg `lib --time`), so the run must start within about that time; more and
   larger pictures take longer (not measured).
2. **Steps** (leg `saveexit --when dialog`): save a project, open the Data manager, x, "Save and exit". `preview.png` in the file shows the Data manager and no map. The
   cause is older: `_capture_preview_png` takes the last frame, so without a dialog the exit question itself already sat in the middle of the picture.
3. **Steps** (leg `textsave`): Factions, type in the name, do not press Enter, x, "Save and exit". The file has the old name. On the desktop the old tree does the same.
   Closing the window first enters the text. New is only that the windows that used to swallow the x (Factions on the tablet and phone; by reading also Settlement types)
   are now in reach of it. On the tablet the probe's typing did not reach the field, so this is measured on the desktop only.
4. **Steps** (leg `export`): export a map picture of 8192 px or more, x during it. The question is the ordinary one ("This world has unsaved changes. Exit the app?"). Old: x
   swallowed. No file is harmed: pressed at the start of a 16384 px export over an existing file, the old file stayed as it was and no half file was left; pressed at a
   quarter of an 8192 px export, it was finished on the way out (2 of 2).
5. Mutants, below: `not_first` and `nested_too` pass the builder's `world` leg. Its listener is the first node of the shell and hears an event last, so it cannot see that a
   wheel notch reaches the map before the gate; and it never asks whether the dialog **under** a question hears anything.
6. Confirmed as the builder suspected: pop-out Factions, its own question open, its x: not heard. Without the question it is heard.
7. Same situation, main window's x: the question comes, drawn inside the pop-out (`DccWidgets.stack_host` takes the innermost exclusive window wherever it is).

## What was asked, and the answer

| Asked | Answer |
|---|---|
| Does anything reach the shell behind a dialog? (`block`, `nested`, `drag`, `touchnext`, `card`) | No. Mouse, wheel, right, middle and side buttons, double click, pen, one and two fingers, gestures, 27 key strokes with the Menu key, F10, Alt, Tab and shortcuts, actions, pad: nothing, with and without the keyboard in the dialog (desktop and tablet; on the phone a dialog covers the window, so keys only). Printed lines equal to the old tree's, line by line. Hover marks behind a dialog exist on both |
| Lists, tooltips, nested, opened again alone, file browser (`inside`, `reopen`) | Right. Row by key and mouse, Escape and a click beside shut only the list. Tooltip in the dialog, none from the shell. 52 of 52 checks in every order of opening and closing; better than old in one (the lower dialog shut first: old let clicks through) |
| Shell built again under an open dialog (`swap`) | Still deaf, x still answered |
| Close: twice, over a dialog, in a run, first run | One question, no question of another dialog answered |
| Close during a save or an autosave | By reading only: both write in one go on the main thread, so the close waits until the file is complete |
| "Save and exit" during a regenerate | **Better.** Cause on the old tree: `EngineBridge.save_project` refuses while the worker holds the engine, the question is already gone, and its "then exit" runs only after a good save. The hint says "Could not save"; the world stays unsaved. The new question does not offer to save; afterwards the ordinary one comes, and its "Save and exit" saved and ended the app |
| 2048 world, "Discard and exit" 3 s into the run | The window stands still for 19 s (merged tree 23 s), one run each, debug library, 3 threads, a busy PC. Nothing tells the user |
| Back on the phone and desktop | One level a press: question, nested, dialog, then the exit question. During a run Back leaves the question open, as before |
| The builder's red neighbours | 6 of 8 run on the old tree (`backnav` twice, `menuwire`, `asstfix` phone, `popdlg`, `busysync`): red, same lines as the builder's |
| Trial merge with c5bb7b95e, shell finds, FX-08c, GUI texts | No conflict. Own library built. Builder's probe 13 of 13 runs green (241 / 235 / 229), mine 5 of 5 |
| The word check `gui_text_words.rs` on the merged tree | 3 of 3 green, both new texts included |

## Mutants (desktop)

| Mutant | Builder's probe | This probe |
|---|---|---|
| `not_first`: the gate does not move to the front | **survives** (`world`) | killed: the wheel moves the map |
| `nested_too`: a dialog under a question is freed too | **survives** (`world`) | killed: its buttons answer |
| `clicks_only`: keys pass | killed | killed |
| `no_wheel`: the wheel passes | survives (`welcome` only) | killed: 10 wheel events |
| `wait_quits`: "Keep waiting" ends the app | killed | |
| `second_x_quits`: the second x ends the app | survives (`world` only) | killed |
| `plain_child`: `exclusive` off as well | killed | killed |

An eighth, `all_open`, changed nothing the leg could see and proves nothing. In `logs/mutants.txt` the text beside `no_wheel` names a line that is always there; the real
one is in the table.

## Not run

A real tablet or phone. Real pen or touch hardware. The full `cargo test` (no Rust changed). A release library for the 19 s. `regenflow` on the old tree. An unsaved vault
note with the x during a run. The assistant window. The blocking beside the Data manager with the mouse: it covers the whole window, so only the smaller dialogs were tried.
The frame in which the busy question makes way for the ordinary one: both happen between two looks at the system's messages, so no close can land there (by reading).

Files: `tools/run.py` (one leg), `runm.py` (builder's probe on the merged tree), `reg.py` (neighbours), `mut.py`.

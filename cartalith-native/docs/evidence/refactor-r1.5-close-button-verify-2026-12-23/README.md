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

# Second look (2026-12-23), at `r1.5-close-button` 6a612405e

Only what changed after the first look. Probe: `_closebutton_recheck_probe.gd`; "before" is the builder's copy without his later commits. Lines: `logs/recheck/`.

**Verdict: MERGE AFTER fault 9 is mended.** Faults 1, 2, 3, 4, 5, 7 and 8 above are cured. The cure of 3 made a worse one.

## Faults

9. **New, the worst of both looks: after Ctrl+S the user's typing becomes commands, and can delete a town.** `_commit_typed_text` runs on every save and takes the
   cursor out of the field, so the next keys go to the shell. Steps (leg `typedel`): CIVIL, select a town, Edit, type in its name, Ctrl+S, Delete to correct a letter, Enter to
   finish. Delete opens "Delete place?", Enter says yes: 220 towns become 219, and Undo does not bring it back. Before: the letter is corrected, 220 towns. Also (leg
   `typing`, desktop and tablet): "m" takes the Measure tool, "q" opens the cartwheel, letters are lost. The same for a conflict's name and a label's text.
   **Tried in a throwaway copy, one run each:** `if then.is_valid(): _commit_typed_text()` in `_write_project_busy`, so only where something follows the save (both exits do). 220 towns
   stay, the cursor stays, and the builder's leg `save` is still green. A plain Ctrl+S then leaves typed text out of the file, as it always did.
10. **New, small.** The export sentence stays in an open question after the export has ended or was cancelled ("is still being exported"). Asked again it is gone.
11. **Older, found on the way, not this lane's: after File > Close project the asset library is no longer written to disk** for the rest of the session. Steps (leg `closelib`): close the
    project, add 5 pictures, wait 6 s: 0 on disk, on the base tree too. `EngineBridge.close_world` makes a new engine and nobody opens the library's folder in it. Only the console says
    so. With a run after it the exit loses 60 of 60 (`lib.txt`, first part).

## Answers

| Asked | Answer |
|---|---|
| 1. Library pictures | 60 of 60 with "Discard and exit" in a run; 60 of 60 with the x in a first run, nothing unsaved (desktop, tablet, phone; the tablet's is the builder's run) |
| 2. The picture | Same as the window (difference 0.00) in 2D, 2D zoomed and 3D, on desktop and tablet: Ctrl+S, the save behind Save as, over an existing file, with a dialog, a menu or the busy card up. Phone: 0.00 too; where the window itself had changed since the first look at it, the picture has the same difference. Never empty or black, a minimised window included. It takes 13 to 30 ms. The autosave stores no picture (by reading) |
| 3. What a save takes over | An empty name is refused (town, faction). "", "-" and "abc" in a year leave it; "7" becomes year 7, 999999999 becomes 100000, "3 / 0" becomes 0; a tariff or rate of "-5x" is refused. That is what a click elsewhere does too. No run starts. The New world form takes the number and changes nothing until Create. The autosave takes nothing over (by reading). In the assistant's settings a half-typed address would be stored and asked for its models (by reading) |
| 4. Closing card | Not left behind by "Keep waiting", Escape or a save that failed; after the failed save the x asks again |
| 5. Pan, pop-out | The pan ends with the dialog, desktop and tablet; beside an open Factions window it still works. With a pop-out's question open the main question is in the main window |
| 6. System menu's Close | Green on three forms |

**Not run:** Save as through the file browser's own buttons and its "Overwrite" question (the save behind them was run); a real tablet or phone; the label field where a user finds it (the probe
had to unfold its panel); `cargo test`.

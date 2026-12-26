# Straight province borders on a project of the owner, and the tick boxes at Generate (2026-12-24)

Owner, on v.26.12.23-002: "provence borders draw straight lines. On my map (51203 Continental/World Classic)", "done on a
cntrl+r command". Then, on what Generate should do: "Ask what new rules to apply with tick boxes."

## The cause

Ctrl+R makes the open project again by the rules it was saved with (Ruling EV). A project from before 2026-11-22 has
`civ.border_friction` 0, which is the old split by nearest seat: straight lines. The owner's file was not read, so that his
project holds 0 is an inference: every path that starts from the app's rules draws curved lines, and only this one does not.

Real shell, seed 51203, "Continent 12 000 km", "Whole world", Classic, 2 048 x 1 024 (5.86 km a cell):

| Path | friction | seam on the straight split | same in the build before the refactor (`926d06b90`) |
|---|---|---|---|
| New World | 0.6 | 8 % | yes (0 %, one seam) |
| New World, then Ctrl+R | 0.6 | 8 % | yes |
| Old project (key absent), Ctrl+R | **0** | **100 %** | not run with the key absent |
| Old project (0 written out), Ctrl+R | **0** | **100 %** | yes |
| Old project, Recompute, Auto-populate | 0 | raster line drawn, as above | not run |
| Old project open, New World with its seed and size | 0.6 | curved (6 lines) | yes |
| Project of this evening saved, opened, Ctrl+R, Recompute, Auto-populate | 0.6 | 8 % | not run |
| Old project, "Keep as it is", Ctrl+R | 0 | raster line drawn | not run |

`_makes_another_world` is no fault: Create passes `new_world`, so a New World takes the app's rules also at the open seed.
**There was no way left**: after one save the 0 is in the file, so the offer "Update to the new rules" (absent keys only)
never came again, and no screen has a control for the rule. "Reset generation parameters" sets it, but also the size and type.

**The size of a cell is not the cause.** At 0.6, seam on the straight split / pieces of 20 cells round that lie on a line:
800 km 2 % / 23 %; 5 000 km 6 % / 36 %; 12 000 km 8 % / 41 %; 40 075 km (19.6 km a cell) 1 % / 22 %. At 0: 100 % / 100 % on all.
12 000 km as a region has no seam at all. Numbers: `tools/measure.py` on saved worlds.

## What was built

`crates/cartalith-godot/src/rules_question.rs` (which rules are old, the boxes, what is remembered), one card in
`regenerate_cards.gd::ask`, `app.gd::take_rules` (one undo step). Every way to Generate ends in
`world_workspace.gd::_regenerate_live`, so all of them ask, in the card that already asked about lost work.
- The rules are written last, after every question that can cancel. Cancel changes nothing.
- Unticked boxes are kept in the project (`params.json`, `rules_left_old`) and come back unticked. A project with nothing old
  is written as before. No world moves unless a box is ticked; no reference value changed.
- Undo puts the settings back; the map follows at the next Generate, which asks again.
- **The offer at opening stays as a notice, and its button opens this question**, so there is one list. It stays because it is
  the only thing that tells the user before he presses Generate. A save that lacks only the three town switches keeps
  "Update", which needs no Generate.

### An old value, or one the user wants?

A rule is the project's age when (1) the file has no key for it, or (2) no screen has a control for it, or (3) it has a
control, but a rule without one that went live on the same day or earlier is old in the file too (`WITNESSES`; dates from git:
`tools/dates.py`). Else it is in doubt: a box with only doubt starts unticked, and beside aged rules a doubted one is left
alone. After one answer a doubted rule counts as the user's own. Rules set by hand are recorded from now on
(`rules_set_by_hand`) and never asked. Weak spot: the assistant could set some rules without a control; an older file does
not say so, and such a rule is shown ticked.

### `geology_model`

In the land box, so a project from before 2026-09-27 gets sediment and its own rock when that box is ticked. The owner's
decision that very old projects take today's land **without being asked** is not built here; that stays with RR-5.

## New words, for approval

Title: "New rules for this world" (or the known "Regenerate this world?" when work is lost). Buttons: "All", "None", "Cancel",
"Generate" (or "Regenerate").
Text: "This project was made with older rules. Tick the new ones it should take. A rule you leave unticked stays as it was, and you
are asked again next time. Edit ▸ Undo puts the old rules back." (phone: "The undo button on the map puts the old rules back.")
Below: "Your own work is kept. Towns and roads can move; what no longer fits goes to the waiting list."

| Box | Name | Sentence |
|---|---|---|
| borders | Borders follow the land | Borders of nations and provinces run along rivers and mountain ridges, not in straight lines. |
| towns | Towns at their river and shore | Towns stand on the river bank or at their harbour, and their streets and walls are laid out again. A town with a saved layout keeps it. |
| roads | Shared roads and sea lanes | Roads join into main roads and cross the rivers you see. Ships use sea lanes and river ports. |
| states | City-states and hamlets | Small city-states appear, and hamlets where roads meet. Garrisons and armies are counted anew, and towns get a founding year. |
| rivers | Rivers and lakes | Rivers wander over flat land and reach the sea. Lakes fill as far as their water allows. |
| land | Mountains, rock, volcanoes and ice | The land itself is made by newer rules, so everything on the map can change. |
| journeys | Journeys on rivers | Journey times count the current and the size of the boat. |
| names | Names and landmarks | Rivers, mountains and cliffs get names, and temples, tombs and monuments appear. |

Under a box, when the app cannot tell an old value from his own choice: "Not ticked: the old rule may be your own choice." or
"Not included, it may be your own choice: Glacial erosion." (the names of the rules left alone).

Card at opening: "This world was made by older generation rules. Do you want newer ones?" / "You choose which ones, and the world is
then generated again. Generate world asks the same later." / "Choose the new rules…", "Keep as it is".
Undo: "New rules". City-states: "This world was made before city-states existed. Generate world asks which new rules to take: tick
City-states and hamlets." Opening an old file: "Choose the new rules, offered next, ...".

## Checked

- Red first: the table above, on the evening's build. Green: both files ask, ticked; Ctrl+R then gives 0.6 and 6 curved lines.
- `godot-project/tools/rules_question_drive.gd` (replaces `rules_offer_drive.gd`), real clicks, desktop, tablet and phone, dark and
  light. `bank_offer_drive.gd` on desktop and phone, `open_warning_drive.gd` on desktop.
- Each box ticked alone on the old fixture runs through.
- Mutants: 8 in Rust (`tools/mut.py`), 4 and 7 in the shell (`tools/smut.py`, `tools/smut2.py`).
- `cargo test -p cartalith-godot` and `layering` on the final tree. **No full suite.**
- Found on the way and mended: on the phone the answers of a scrolling card lay 39 px under the sheet's edge and under the dialog's own
  empty button bar, so taps did not reach them (`regenerate_cards.gd::_show`).

## After the check (`../refactor-r1.5-province-lines-verify-2026-12-24/`), on `r1.5-merge12`

| Fault | Mended |
|---|---|
| 1 An unticked box cannot be seen in dark | `DccWidgets.tick_box` draws its own box. Frame against the card on the PC: 6.2 : 1 dark, 4.6 : 1 light, also after a flip of the colours with the card open. merge12 did not change this by itself |
| 2 One box: the sentence is cut | the list takes the height of its text once that has wrapped (`_fit_list`) |
| 3 Undo leaves the new `peak_m` | it is a member of the undo step; redo writes what the run made |
| 4 A refused run leaves the new rules on | a run that is refused or fails takes back the settings, the answer, the undo step and the unsaved mark, and the question returns, also at "Generate again" |
| 5 `_func_shape_list.txt` | rows for `rules_question`, `rules_answer`, `rules_answer_undo` |
| 6 A low window | the list gives way, down to a window 420 px high, and grows back with it |
| 7 The land's sentence; the doubt untold | a sentence true for every project; the two lines above |

The check's own run for fault 4 was not refused: GPU was off, so it ran and finished (its log shows the summary of a finished run). The
fault was real all the same. `rules_card_drive.gd` makes a true refusal (GPU on, budget 1 MB) and a run that fails in the worker.

Mutants of this part (`tools/smut2.py`): 7 of 8 killed. `list-height-taken-once` survives: on this PC one pass gives the same height; the
further passes stay because the shell's other cards needed two frames for the wrapped height (`DccWidgets._fit_card_height`).
Drives: `rules_card_drive.gd` on desktop and phone in dark and light, tablet in light; `rules_question_drive.gd` on desktop and phone in
both, tablet in dark. `_func_shape_probe` passes.

**For the owner:** the question also comes after moving a dial in the World dock. One line switches that:
`world_workspace.gd::ASK_RULES_AFTER_A_DIAL` (`false`: only at Generate; the dial then runs by the project's own rules).

Other stock tick boxes of the app (export, travel library, label manager) still use Godot's drawing and may be as dark; not touched.

Pictures: `51203_before_after.jpg` (left Ctrl+R as it was, right with the box ticked), `question_dark.jpg`, `question_light.jpg` (desktop
top and end, phone top and end; eight boxes, one unticked), `one_box.jpg` (one box dark and light, the doubt lines, a window 420 high, phone dark and light).

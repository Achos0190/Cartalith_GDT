# The Pad's 2026-12-13 findings, fixed off-device (build v.26.12.13-001)

Rows: `OUTSTANDING_WORK.md` "Found on the Pad 2026-12-13" items 1 to 3, "Smaller Pad findings", and the Pad's compact-strip
line in "Vault timeline as the world's own". Device evidence: `../device-pad-2026-12-13/README.md` (finding A, "New defects"
1 to 4, `logs/vault_session_godot_errors_and_hecate.log`, `frames/f03_filter2.jpg`, `frames/j01_strip_crop_crop.png`). No
device was used: the Pad recheck comes with the next build.

## The stand-in

`godot-project/tools/pad_lag_drive.gd` runs the Pad's actions in the REAL shell through real input (taps on the tree
rows, the buttons and the Path field, typed keys), with a scratch vault connected through the real SAF handler over
`tools/saf_fs_driver.gd` (a desktop vault never reaches the handler). Per action it logs the provider calls, the time,
**every text field that took or lost the keyboard focus** (`LineEdit`/`TextEdit` `focus_entered`/`focus_exited`) and
every engine error (an `OS.add_logger` catcher). Forms: tablet 1700 x 1000 and 1524 x 1000 (the Pad's own dp size,
`pad_dp`) with `--force-touch`, desktop 1600 x 900, phone 450 x 975, and 1280 x 800 `--force-touch` (which the shell
classifies as the phone form, Ruling EM). Launcher: a scratch copy of `fennara_drive.py` with the two extra forms; every
run `--fresh`, scratch APPDATA, its own root under `C:/cw`. The scratch vault holds the Pad's table note (the owner's "The
Seven Wardens" table shape, its apostrophe link included) and a note whose field line is a sentence.

## Item 1: the ~3.0 s between a tap and its frame

What the slow set shares, measured (`logs/before_tablet.log`, `SUMMARY` line; the same on every form):

| Action (Pad: slow or fast) | Text focus moved by the action |
|---|---|
| Assistant chip (slow, 2.97 s) | `+TextEdit` (the Ask field, `llm_assistant_window.gd::present_in`, `_input.grab_focus.call_deferred()`) |
| Create (slow, 3.4 to 3.9 s) | `-LineEdit` (the Path field the person typed in is freed by the rebuild) |
| Note select after a search (slow) | `-LineEdit` (the tree's search field) |
| Tab switch, Open to edit, Factions chip (fast, ~0.6 s) | none |
| New-note form, a second note select (slow on the Pad) | none in the stand-in (see below) |

On Android a focus move into or out of a `LineEdit`/`TextEdit` is a soft-keyboard request (`virtual_keyboard_show` /
`_hide`). The OS answers it with a window relayout that waits for the app's surface to post a new frame; the shell runs in
low-processor mode (`app.gd::_enable_idle_mode`) and had already drawn the change, so no frame came until the OS's own
3 s timeout, which is what `OplusHecate ... didn't commit buffer within 3000ms` reports (each slow action in the Pad's
log is followed by one, 3.07 s later). **Fix:** `app.gd::_draw_through_ime`: on the touch forms, every text field's
focus change asks for a frame each process tick for `IME_DRAW_S` (1.0 s), by an empty `queue_redraw()` of the app
root; it never touches `OS.low_processor_usage_mode`. Off-device check: frames drawn in the 0.5 s after the Path field
took focus by a tap, **0 before, 30 after** (tablet), and 30 to 31 after the Ask field's focus; the desktop draws 0, as
before (not touch).

**What needs the Pad:** that the 3 s is gone on the Assistant chip, Create and a select out of the search field (the
Pad-side loop, `../device-pad-2026-12-13/tools/pm.sh`), and whether the new-note form and a plain second note select
are still slow: in the stand-in neither moves a text focus (the Pad's form may have followed a focused editor; its
selects each logged the item 3 fault, which this change removes), so if they stay at 3 s the cause is not found yet.

## Item 2: the table errors

Cause: `markdown_editor.gd` wrote a link's meta unquoted (`[url=wiki:Lumen's Character Sheet]`), and Godot's BBCode
parser reads a `'` in a tag value as the start of a quoted string: the tag swallowed the link text and the closing tags,
`[/cell]` no longer matched, and every later `[cell]` failed (`push_cell: current->type != ITEM_TABLE`, then
`set_cell_border_color`, `set_cell_padding`). The owner's note has `[[Lumen's Character Sheet]]` in its fifth row; the
first four rows render, rows six and seven fail (3 cells x 3 errors, and the same again for the second render). Outside
a table the same link drew as raw `[url=...]` text. **Fix:** `MdEditor._tag_val` quotes every `wiki:`/`ext:` meta (double
quotes, single when the value holds a double quote); checked headless that the meta read back is the value exactly with
`'`, `[` and `]` in it. Drive: the engine errors and the raw `[/i][/color][/center][/cell]` on screen with the last rows run together before
(`frames/before_pad_dp_table_note.png`), 0 errors and every cell after (`frames/after_pad_dp_table_note.png`). `_mdedit_probe`, `_ve7static_probe` and `_ve0_probe`
pinned the unquoted form; their expectations now read the quoted one.

## Item 3: `get_local_mouse_position: get_viewport() is null`

Cause: the tree's `item_selected` handler ran `_select_file` inside the signal, and the rebuild took the Tree out of the
scene (`_clear`: `remove_child`) while `Tree.gui_input`, which emitted the signal, was still handling the press.
**Fix:** `_select_file.call_deferred(rel)` in `_build_browse_tree`. Drive: the error on the second select before, none
after on any form; the window close logged none before or after in the stand-in.

## Item 4: the smaller findings

- **Popup rows 20 dp** (the Import dropdown): only menus that call `DccWidgets.style_popup` had the tablet's 44 px row;
  every other `OptionButton`/`MenuButton` kept Godot's stock list. `dcc_shell.gd::_on_window_node_added` now styles each
  `PopupMenu` as it enters the tree on the tablet (`_style_touch_popup`). Drive: the Ask panel's two dropdowns at 21.0 px
  before, every visible dropdown 44.0 px after.
- **Create keeps the template's name:** the button now follows the Path as it is typed (`VaultWindow._create_label`,
  used by the vault window's form and the Note tab's, `context_note.gd`). Drive: "Create Vesorenmere.md" before over the
  edited Path, "Create Pad_test_note.md" after (`frames/before_pad_dp_form_edited.png`, `frames/after_pad_dp_form_edited.png`).
- **Open to edit / Centre on map past the window:** the Pad's frame `f03_filter2.jpg` shows why: a field line that is a
  sentence became one unwrapped chip wider than the window, and the chip row's minimum width pushed the note pane out.
  `VaultWindow._field_chip` caps a frontmatter or field chip at `FIELD_CHIP_CHARS` (48) characters with "…" and the full
  text in its tooltip. Drive, a note with such a line at the Pad's 1524 x 1000: "Open to edit" ends at x 1816 against the
  window's 1402 before, at 1368 after (`frames/after_pad_dp_long_field_chip.png`; `logs/before_pad_dp.log`).

Not touched (other lanes): the vault header's "1. World Manifest" and the timeline prompt's size (R8).

## Item 5: the compact strip after Import

The Pad's 105 px strip (`j01_strip_crop_crop.png`) is the **tablet's L0** (`ChronosItems._sync_visibility`: the tablet's
L0 has no count line and no level control, a tap on it climbs; the drive `timeline_rfix_drive.gd` logs the same strip as
`RECT L0 ... 1656 106`). L0 draws landmarks as plain dim ticks without the lanes' shapes (`ChronosLanes._draw`, design T5),
at most five, markers first, then the room 599f9ec6 opened for other events. The Pad's frame has five ticks: the three
`=` markers (3980, 4410, 4560) and two imported events (the red tick at about 3021, "Varrowmere founded" with its `#red`,
and one at about 4512). So 599f9ec6 applies and worked on the Pad; there is no gap to fix. Points and ranges as shapes are
L1's (the lanes view the Pad drew after a collapse and expand).

## Results

| Run (`logs/`) | Failed checks |
|---|---|
| before, tablet 1700 x 1000 / Pad 1524 x 1000 | 10 each: table errors and cells, get_viewport, both buttons past the edge, 0 frames after the Path and Ask focus, Create's name, two 21 px popups |
| before, desktop | 7 (the same, less the touch-only frames and popup checks) |
| before, phone 450 x 975 | 4 (table and get_viewport; the phone has no right-edge or popup check, and its form and Ask take no focus) |
| after, every form (`final_*.log`) | 0 |

The desktop draws 0 frames after a focus before and after (the redraw is touch-only). `_ve0_probe` windowed at 1600 x 1000:
52 checks, 0 failed (`logs/ve0_desktop.log`); `_mdedit_probe` 58/0 and `_ve7static_probe` 88/0 headless.
`cargo test --workspace --no-fail-fast` after the rebase on f760f045: 10 533 passed, 0 failed (no Rust changed here).

## Mutants

`mutants.py` (exact literal, occurs once, restored in `finally`), each through the tablet drive, all KILLED
(`logs/mutants.log`): M1 no redraw in `_ime_draw_tick` (frames 0), M2 the select not deferred (get_viewport), M3 Create
not following the Path, M4 no `_style_touch_popup` (21 px rows), M5 `_tag_val` unquoted (table errors), M6 the chip cap
removed (Open to edit at 1896 > 1482).

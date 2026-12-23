# No window paints over its own frame (owner, 2026-12-23: "The button covers the frame edge")

Branch `r1.5-window-margin`, from `r1.5-merge7` (59212d4c5). The owner's picture: `frames/window_margin.png`.

## Two causes, one place

`DccShell._style_window_chrome` gives every `AcceptDialog` its panel.

1. **No margin.** The panel had a 1 px frame and a content margin of 0, so the button row and the body lay on the frame. Now 6 px on the
   desktop, 9 px on the tablet (`DccTheme.role_px("grid_gap_y")`).
2. **The wrong tone.** The frame's colour is translucent, Godot draws no ground under a border, and behind a window lies the engine's grey
   clear colour. The line was 105 grey in the dark palette and almost black (61) in the light one. Hidden while the content covered it.
   `DccTheme.solid_frame` mixes it with the panel: 56 and 201, as the palette means it. The question cards and the slicer had it too.

On the phone a dialog is the whole screen: no frame and no margin, so its layout is what it was.

## What had to follow

- Travel library lays its body over the whole window by hand: it keeps the margin now.
- New world's own 10 px margin counts the dialog's in, so the form has the room it had. Its left column scrolls where the main window is too
  low: on a 1280 x 800 tablet it lay 31 px over the button row before.
- A window that opens smaller than its content needs grows to it, as far as the main window has room, title bar included
  (`DccWidgets._grow_to_content`). Before: New world 20 px too narrow, the slicer 15 px too low.
- The one-line prompt (`DccWidgets.prompt`) was 100 px high whatever it held. It fits its content now.

## The note's button and the text

- The docked note's "Pop out" is the same icon, with the same tooltip and screen reader name (`PopoutHost.pop_out_button`). Where nothing
  can pop out it still says "Open in a window".
- "Center landmasses": "12 baked map tiles are no longer used." instead of "are deleted"; the doc comment of `center_landmasses` too.

## Checks

`_window_frame_probe` (new) opens the windows of the close button's census and those a command does not open, docked and popped out, dark and
light, and reads every pixel of each window's outermost line. It compares with the palette, not with the box.

| | Before | Now |
|---|---|---|
| Desktop 1600 x 900 | 85 red | 360 checks, none red |
| Tablet 1280 x 800 | 79 red | 310 checks, none red |
| Phone 393 x 852 | 44 red | 6 red, all the older kind below |

The phone's six lines are no frame matter and stand word for word on the old tree: five windows whose content asks for more than the screen
has (file browser 2 px, the wide "Validate pack" card 29 px, the assistant and its settings), and the card's right edge because of it.

Six mutants, all killed (`logs/mutants.txt`, `tools/wmut.py`). The neighbouring pop-out probes (`logs/neighbours.txt`): no line red that was
not red before, but one: "the worker is joined" in `_popout_windows_probe`, a count of the assistant's thread six frames after its reply. It passes
in the same run's second place, and the change does not touch it. The docked note's button is checked in `_pcl_pop_probe`.
`gui_text_words` 3 and `layering` 13 passed. No full suite (Rust: one comment).

## Not done

- The stylus tester is a plain window without a panel: it has no frame of its own to cover.
- Small panels (`PopupPanel`: context card, layers list) keep a margin of 0: they are not windows with a button row.
- Close stands 9 px left of the middle, as before: the resize grip at the right end is not counted in.

## After the check (branch `r1.5-window-margin-2`)

The numbers are the faults of `../refactor-r1.5-window-margin-verify-2026-12-23/README.md`. `_window_least_probe` (new) has a leg for each; its lines in
`logs/least_old.txt` and `logs/least_new.txt`, mutants in `logs/mutants2.txt` (`tools/mut3.py`).

| | Now |
|---|---|
| 1 | Credits: the text's least size is gone, so its own scroller works. Quick bar: the body lies in a scroller |
| 2, 3 | the grip and the remembered size stop at what the content needs, as far as the main window has room (`DccWidgets._least_size`) |
| 4 | a window whose author named no least size keeps half of its first one |
| 5 | back in the main window a window takes that window's scale, and its size is turned from screen pixels into units; the remembered size too (`PopoutHost.prepare`) |
| 6 | both columns of New world follow the focus |

`_window_frame_probe -- --ui 1.5` is the run on a low main window (600 units high). Its two checks of the limit now count the title bar. Not measured there: the
planner and the stylus tester, which are larger than such a window by their own rule, before the margin and after it.
The one-line prompt's 7 px stay.

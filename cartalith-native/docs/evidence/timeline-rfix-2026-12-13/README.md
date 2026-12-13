# Timeline findings R2-R11 and the Pad's two timeline findings (2026-12-13)

What the 2026-12-12 mockup comparison (`../timeline-mockup-compare-2026-12-12/README.md`) left open after Ruling KA (R1,
R5), and two findings from the Pad pass (`../device-pad-2026-12-12/README.md`, "Third pass", findings 3 and 4). R7 needs
no action (Ruling DY wins).

## Sheets

`side-by-side/<surface>_<form>.png`, 29 sheets. Each has three panels at their own pixels: the MOCKUP (the left column of
the 2026-12-12 sheet for the same surface, i.e. `design/timeline-designs-2026-11-22/timeline_designs.html` option C), the
app BEFORE (main at `8805654d`) and the app AFTER (this change). The app panels are cropped from the drive's full-size
root-viewport frames around the rect the drive logged (`RECT` lines in `logs/`). Made by `make_sheets.py`. Forms: desktop
1600 x 900, tablet 1700 x 1000 (`--force-touch`), phone 393 x 852. Every run used `--fresh` and a scratch APPDATA.

| Finding | What changed | Symbol | Sheets |
|---|---|---|---|
| R2 | L2 draws each row's mark as an icon in the lanes' shapes (filled disc, hollow ring, diamond, ring with dot, pill twice as wide as tall, hollow pill), tinted as in the lanes; the title is text only | `ChronosItems.mark_shape`, `mark_icon`, `_fill_table`; `ChronosLanes._tint` made static | `L2_*` |
| R3 | Desktop search field: no 36 px floor, the mono face at the pills' size, a 1 px outline with no vertical margin: 29 px before, 16 px after, beside 16 px pills (checked within 2 px) | `ChronosItems._build_filters` | `L2_desktop` |
| R4 | The read-only generated document is in the mono face and the body's ink (the highlighter's `plain` mode keeps only match colours) | `MdEditor.set_read_only`, `MarkdownHighlighter.plain` | `L3_*` |
| R6 | Phone: the open note's page does not scroll, and the editor's 360 px floor made it 827 px in an 832 px window whose Close bar starts at 776; a host that fills a fixed page sets `fill_host` and the floor drops to 120 px | `MdEditor.fill_host`, `_page_text_min`, `FILL_TEXT_MIN_PX`; `VaultWindow._build_editor_pane` | `L3_phone` |
| R8 | The prompt opens 760 wide and as tall as its list (scroll capped at 420 px or 55 % of the view), grows when a line opens; the count is in the title bar only (the header stays on the phone, whose title bar is not legible) | `ChronosPrompt.fit_to_list`, `_build_cards`, `setup`; `ChronosItems._open_prompt` | `prompt_*`, `prompt_open_*` |
| R9 | A 10 px gutter between the cards and the scrollbar: a line's last control stands 20 px from the bar, was 10 px (the sheet's "touches"; the drive's bar is 16 px) | `ChronosPrompt` `CardsGutter` | `prompt_open_tablet` |
| R10 | The epoch offset field is as wide as its text | `ChronosPrompt._more` | `prompt_more_*` |
| R11 | At L1 the filter bar sits right under the strip's Filter button, above the lanes | `ChronosItems._home_filters` | `filters_*` |
| Pad 3 | L0's landmark ticks fill the room the markers, conflicts and capital foundings leave with any other on-track event, so imported points and ranges show at L0 (L1 already drew them on every form) | `ChronosItems._pick_landmarks` | `L0_*`, `L1_*` |
| Pad 4 | A decided line reopens with the choice it carries lit ("decided: import" lights Import...) | `ChronosPrompt._default_choice` | `prompt_reopened_*` |

The Pad's clipped Undo is checked with the same 16 px bar (10 px before, 20 px after). The Pad's 20 dp entity rows, the vault header naming and the Create button's file name are not part of
this change.

## Proof

- `godot-project/tools/timeline_rfix_drive.gd` (extends `world_timeline_drive.gd`): imports the Annals note onto the world
  through the real prompt and checks every finding above through real input. Before: desktop 22 of 40 failed, tablet
  21 of 39, phone 393 18 of 35. After: desktop 40, tablet 39, phone 393 35 checks, 0 failed. Logs in `logs/`.
- `tools/timeline_rfix_mutants.py`: 16 named literal mutants in four groups, 16 killed; `logs/mutants.log` (the R9 mutant survived the first run, whose bar was 6 px, and is killed at 16 px in `logs/mutants_prompt2.log`).
- The six timeline drives (`timeline_fold_drive`, `world_timeline_drive`, `ladder_drive`, `ladder_fix_drive`,
  `vault_copy_import_drive`, `chronos_scan_race_drive`) on desktop, tablet and phone 393: `logs/reg_after_summary.txt`.

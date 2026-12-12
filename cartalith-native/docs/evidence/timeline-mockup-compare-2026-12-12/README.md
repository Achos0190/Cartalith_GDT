# The timeline against the owner's mockup, and the vault import re-check (2026-12-12)

The mockup is `design/timeline-designs-2026-11-22/timeline_designs.html`, option C, the ladder (Ruling GT). It was
rendered in headless Chrome at a 1500 px layout, 2x, in its dark palette. The app is `main` at `32608c29` plus this
pass's fixes, driven through the real shell by real input (`fennara_drive.py --shell`, `--fresh`, scratch APPDATA) on
desktop 1600 x 900, tablet 1700 x 1000 at density 1.0 and phone 393 x 852 at density 1.0. The world is seed 483920
(256 x 192); the vault is synthetic, in the mockup's own names and years (3000 to 4769). Frames are the root viewport
at its full size (`DriveCtx.shot`), not Fennara's 1280 px capture.

The app's dark palette was asserted by the drive (`ladder_fix_drive.gd`), so both sides are dark.

## Side-by-side sheets (mockup left, app right)

In `side-by-side/`, one PNG per surface and form (27 files). Each is the mockup's drawing of the level and its
desktop, tablet or phone figure, against the app's crop and, for L0 and L1, the whole window.

| Surface | Desktop | Tablet | Phone |
|---|---|---|---|
| L0, the minimal strip | `L0_desktop.png` | `L0_tablet.png` | `L0_phone.png` |
| L1, lanes by kind | `L1_desktop.png` | `L1_tablet.png` | `L1_phone.png` |
| L2, the table (event rows) | `L2_desktop.png` | `L2_tablet.png` | `L2_phone.png` |
| L3, the consolidated document | `L3_desktop.png` | `L3_tablet.png` | `L3_phone.png` |
| Filters (Kind, Source, Faction) | `filters_desktop.png` | `filters_tablet.png` | `filters_phone.png` |
| The "vault timelines new" badge | `badge_desktop.png` | `badge_tablet.png` | `badge_phone.png` |
| The prompt, as it opens | `prompt_desktop.png` | `prompt_tablet.png` | `prompt_phone.png` |
| The prompt, one line opened | `prompt_open_desktop.png` | `prompt_open_tablet.png` | `prompt_open_phone.png` |
| The prompt, after Import | `prompt_imported_desktop.png` | `prompt_imported_tablet.png` | `prompt_imported_phone.png` |

## Findings

"Wins" says which side is right where they differ: the mockup, or a later owner decision (a newer owner decision
outranks a canvas, `DCC_SHELL_SCOPE.md`).

### Fixed in this pass (before and after in `fixes/`, before on the left)

| # | Surface, form | Difference | Severity | Code | Wins | Frame |
|---|---|---|---|---|---|---|
| F1 | Prompt, all forms | The verdict sentence stood as a 120 px column of three lines beside "More"; the mockup runs it on one line with "More" after it | small | `ChronosPrompt._detail` (`fit`) | mockup | `F1_F2_prompt_sentence_*.png` |
| F2 | Prompt, all forms | A blank band (about 50 px desktop, 80 px phone) between the sentence and the next timeline: the empty result and warning lines still held a row each | small | `ChronosPrompt._detail` (`tidy`) | mockup | same |
| F3 | Prompt, all forms | On a card with no sentence, "More" stood a third of the way along the line with nothing before it | small | `ChronosPrompt._detail` (`say`) | mockup | `F3_prompt_more_*.png` |
| F4 | L2, all forms | Every row and its rule started 16 px to the right of its column title (a hidden tree's indent) | small | `ChronosItems.setup` (`item_margin`) | mockup | `F4_*.png` |
| F5 | L2, desktop | "Kind" was half as tall again as "Source" and "Faction" (stretched to the search field's line) | small | `ChronosItems._build_filters` | mockup | `F4_F5_L2_rows_and_pills_desktop.png` |
| F6 | L2, tablet | "Open as document" lettered at 10 px beside 13 px menus | small | `ChronosItems._build_filters` | mockup | `F4_F6_L2_rows_and_bar_type_tablet.png` |
| F7 | L1, tablet | Three empty lanes' titles touched (13 px type in 14 px lanes) | small | `ChronosLanes._empty_h` | mockup | `F7_L1_empty_lanes_tablet.png` |
| F8 | L1, desktop and tablet | A point's label drawn under two earlier bars in the overflow sub-row ("Ledger entry 4420") | small | `ChronosLanes._layout` | mockup (labels "where they fit") | `F8_L1_label_under_mark_desktop.png` |
| F9 | Prompt, all forms (behaviour) | Import, Import again (all duplicates), Undo: "undone" was shown and all 21 events stayed, with no way back | medium | `ChronosPrompt._apply` | n/a (found by the new import drive) | `logs/before_vault_copy_import_*.log` |

### Routed (not built; rows in `OUTSTANDING_WORK.md`, Timeline and story)

| # | Surface, form | Difference | Severity | Code | Wins |
|---|---|---|---|---|---|
| R1 | L0 and L1, all forms | The mockup's strip is the ladder alone ("a 40 px strip under the map"). The app keeps the older rows above it: transport, RECORDED chips, a second year track with its own cursor, DATE, "EVENTS none", the six layer pills and a footnote; on the phone the play row and the slider. The ladder is about a third of the expanded strip | large | `app.gd::_build_timeline_expanded`, `_fill_timeline_strip`, `DccShell._build_phone_sim_strip` | open: Ruling GE kept the year cursor and the simulation's controls; Ruling GT's page is newer and draws none of them. An owner question |
| R2 | L2, all forms | The mark column is a font glyph (a box for a vault range, a diamond, a ring); the mockup draws the lanes' own marks (pill, dot, ring) | small | `ChronosItems.mark_glyph`, `_fill_table` | mockup |
| R3 | L2, desktop | The search field is 36 px tall beside 16 px pills; the mockup's bar is one height | small | `ChronosItems._build_filters` | mockup |
| R4 | L3, all forms | The source reads in the editor's proportional type and its code colour (red-orange); the mockup shows plain monospace | medium | `markdown_highlighter.gd`, `markdown_editor.gd` | mockup for the look; the editor's rule for code blocks is the vault editor's own |
| R5 | L3, all forms | Three rows of disabled formatting buttons above a read-only note; the mockup shows the banner and the source | small | `MdEditor.set_read_only` | open (an owner question: hide them on a read-only note?) |
| R6 | L3, phone | The window's Close button lies over the note's last visible line | medium | `vault_window.gd` (phone) | mockup |
| R7 | L3, desktop | The mockup says Preview shows it as a timeline; the app opens it in Write | none | `vault_window.gd` | Ruling DY (notes open in Write) and STATUS "Timeline ladder L2 tab and read-only L3": the later decision wins. No action |
| R8 | Prompt, desktop and tablet | A title bar and a header both say how many timelines; the window is a fixed 550 px tall, so a short list leaves half of it empty | small | `ChronosItems._open_prompt` (760 x 560) | the shell's window rule for the title bar; the mockup for the height |
| R9 | Prompt, tablet | The "Show" link of a line touches the list's scrollbar | small | `ChronosPrompt._card` | mockup |
| R10 | Prompt, More | The epoch offset field spans the card's whole width | small | `ChronosPrompt._more` | not drawn in the mockup |
| R11 | L1, desktop and tablet | Filter opens its three menus under the lanes, far from the Filter button | small | `ChronosItems._sync_visibility` | the mockup says "behind a single Filter button in the strip header" and does not draw it open |

### Differences that stay (no action)

- **L2 "Kind: all" lit.** The mockup lights the Kind pill with nothing filtered. The app lights a pill only when it
  filters (drive-checked in `ladder_drive.gd`), which is the reading that carries information.
- **L1 empty lanes are short.** The mockup's four lanes are equal; the app gives a lane with no marks its title and a
  rule only (`ChronosLanes.EMPTY_LANE_H`, a recorded choice for the tablet's room). On this world the Founding,
  Conflict and Journey lanes are empty because the world's own events lie before the vault's track (Ruling HF).
- **The legend** under the mockup's L1 is in the big drawing only, not in its device figures. The app has none.
- **A cursor off the track** shows as a chip at that edge ("◂ 0"). Not in the mockup; the app must not draw a year
  where it is not.
- **The phone's L2 sheet** has a title and a close button where the mockup draws a grab handle (the shell's sheet).
- **The phone's tapped title** carries lane, source and note; the mockup shows title and year.
- **L2 lists the world's own events before the track** with "(before the range)" (Ruling HF).

## Drives

All on desktop, tablet and phone 393 x 852, `--fresh`, after the fixes. Logs in `logs/`.

| Drive | Desktop | Tablet | Phone |
|---|---|---|---|
| `ladder_fix_drive.gd` | 66 checks, 0 failed | 66, 0 | 65, 0 |
| `ladder_drive.gd` | 0 failed | 0 failed | 0 failed |
| `world_timeline_drive.gd` | 38, 0 | 38, 0 | 40, 0 |
| `vault_copy_import_drive.gd` (new) | 30, 0 | 30, 0 | 30, 0 |
| `chronos_scan_race_drive.gd` | 4 checks, 0 failed | 4, 0 | 4, 0 (run before the fixes; the drive's phone path did not change) |
| `dup_verdict_drive.gd` | 26, 0 | not run | not run |

Before the fixes `vault_copy_import_drive.gd` failed two checks on each form (F9). Two drives were stale and are
corrected: `ladder_fix_drive.gd` looked for L2's table under the strip (on the desktop it has been in the Context
panel since 2026-11-29) and `chronos_scan_race_drive.gd` was written for the phone only.

Mutants: `cartalith-native/tools/timeline_visual_mutants.py`, results in `logs/mutants.txt`. 9 of 9 killed, each by its
own named check, in four runs (the mutants of a run are aimed at different checks). They are applied to the scratch
copy of the shell only.

The logs are the drives' own output; `Â·` in them is a middle dot printed through a Windows pipe.

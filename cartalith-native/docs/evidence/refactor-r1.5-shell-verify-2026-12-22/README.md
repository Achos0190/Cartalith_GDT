# R1.5 block C, adversarial check of the two shell lanes

2026-12-22. Branch `r1.5-shell-verify` = `r1.5-shell-c` (8b61b6c13) + `r1.5-fx12p` (3ee1c861b) + `claude/codebase-refactor` (df00fbc8d). No
merge conflict, and none against that branch's later tip 0cdc6bbf3 (`git merge-tree`; T8 is **not** in the tree that was run). No Rust file
differs from `r1.5-shell-c`, so its DLL (built 07:28:49, last merge 07:25:31) was used unchanged. "Before" is the same project with the shell
files of 90370cd1e and the same DLL. `r1.5-shell-followup` (c1dfc4097) was merged in later (e9e3b670f); its own section says what ran on that tree. Windowed runs under the shared lock and a scratch APPDATA. No frame was opened by eye.

## Verdicts

| Lane | Verdict |
|---|---|
| `r1.5-shell-c` | **MERGE** (S-04 approved, Ruling LC item 24) |
| `r1.5-fx12p` | **MERGE**. The exit crash is not its doing: the base tree crashes too |
| `r1.5-shell-followup` | **MERGE** |

Merge them as this branch, not one by one: the probe repairs (14609ce6e) belong with them, or eight probes and a drive go red.

## Item by item

| # | Claim | Result | Measured |
|---|---|---|---|
| 1 | FX-03 strict order | CONFIRMED | 100 sorts over 50 generated lists (missing keys, ints and floats mixed, infinities, 17 to 90 rows) equal a selection made without the helper; the comparator's own text is irreflexive, asymmetric, total and transitive over 15 keys. The diff changes only the last key of the nine lists and the vault's list. A NaN key would tie with everything, as before; only the wildlife list has a float key |
| 2 | FX-13, no U+202F leaves the screen | CONFIRMED | all 195 call-site lines read. By run: a saved project (43 entries, unpacked) holds none in its text entries, with the route name in it as the control; nor do the route name, the suggested journey name, the assistant's 102 action rows, the diagnostic report, the generation info, any pinnable command title or any editable field. Four command rows carry it, none pinnable; command search and place search compare with a plain space |
| 3 | S-03 lists equal | CONFIRMED | own dump of every row and field: command index 597 / 624 / 619 (desktop / tablet / phone), built and refreshed; shortcuts 40 / 38 / 36. The only differences are the run folder's path and the live memory figure. 42 / 50 / 49 submenu rows, 0 with a blank title. Leaving `phone_menu.gd` apart is right: it draws one popup as a page, emits `about_to_popup`, keeps separators and never recurses |
| 4 | S-04 one box | CONFIRMED | 467 towns of three worlds (238 on seed 483920 and 208 on an archipelago, seed 77021, all of them; 21 of seed 1200): dock = viewer for every one, the viewer's box unchanged for every one. Pixels: 24 towns, the dock's 84 px picture against a drawing made with the viewer's old box, 0 px differ |
| 5 | S-05 one threshold | CONFIRMED | scripts, shaders, themes and scenes searched: `overlay_adjust.gd::_eotf` and `view3d_quadtree.gdshader` hold 0.04045, nothing holds 0.03928 but probes and two drives. FX-15 leg C: 34 of 16 777 216 fills change |
| 6 | e1 Stylus tester | PARTIAL | input holds on all three forms (111 / 127 / 4 checks). **The tilt dial does overlap:** at 100 % text the Reset button covers 5 % of it; at 130 % the ends of the "pen link", "pen battery" and "pen firmware" lines run over it; at 150 % nothing at either end of the scroll. The pressure bar overlaps nothing. Same at UI scale 125 and 150 %. The app offers 90, 100, 115, 130 and 150 % text, so 130 stands for 125 |
| 7 | e2 cause | CONFIRMED | before, tablet: the column is 1 004 tall at the first open and 692 after a 1 px resize. With the five notes put on one line before the first open it is 353 and the footer is on screen. After: the footer stays inside at the first open, 1 px taller, back, at the minimum size, at a second open and for each text size chosen while it is open (on the tablet the window is rebuilt and closed by some of those, as before) |
| 8 | g1 bar height | CONFIRMED | 38 states (each slot empty, usual and longest text, all at once, "Recomputing…", symbols from a fallback font, button shown or not) at five text sizes and UI scale 100, 125, 150 %: one rectangle each. Tablet 45 instead of 36, so the area above is 9 shorter; desktop 27 instead of 26. The phone draws no bar |
| 9 | exit crash | REFUTED as fixed, and not the lane's: see "Exit crash" |
| 10 | stale probes | REPAIRED | commit 14609ce6e. The lanes missed three: `_statusbar4_probe` (26 px), `_ms1unit_probe` (36 dp) and `_cp47_probe` (`1,200 km`) |
| 11 | whole shell | all 31 cells of `run_probe.py`'s table once: every check passed, no FAIL line that the reference lacks (`logs/checklines.txt`; reference FX-12's run a, else R0). Lines that differ hold a path, a time, a random world's digest or a pin count (the map is 1 or 9 px shorter). **Two cells are red, by the exit crash only:** `fgui2_walk` desktop and tablet (0 issues, then 0xC0000005) |
| 12 | mutants | DONE | `logs/mutants.txt`: one or more per item and one per repaired probe, all killed but one (below) |

**One mutant of mine survived:** the rules column put straight back in the dialog. At 100 % text the pane's new scroller alone keeps the footer in;
the wrapper matters at a first open at 150 %, which the lane's own probe covers (`e2_column_in_dialog`, killed there). Taking the scroller out is killed.

## The follow-up branch (`r1.5-shell-followup`)

| Claim | Result | Measured |
|---|---|---|
| houses keep 60 % | CONFIRMED | every town of seeds 483920, 1200 and 77021 (683) in five window shapes (1:1, 5:3, 3:5, 4:1, 1:4): none under 60 %. Before: 10 to 57 % for the worst. The real City Viewer (headless layout): six towns at three window sizes, two on the phone, every wall or house point on the canvas |
| nothing built falls outside | CONFIRMED | the built mass is inside every frame; no house, wall or quay point of a changed town is outside. Houses beyond a wall were outside before and are the same number |
| 456 towns unchanged | CONFIRMED | exact comparison: 231 of 238 and 225 of 237 equal to the last bit; the 7 and 12 it names changed |
| the 10 m exception | CONFIRMED | 50 generated towns: the water and 10 m past it are always in the frame, and only those 10 m take a town under 60 % (14 of the 50; no real town of the three seeds) |
| no other caller | CONFIRMED | `fit_box` is called by the viewer (transform and title) and the dock; `fit_with_water` by `fit_box` alone. Probes read `_fit_box()` |
| faction names | CONFIRMED | desktop, tablet, phone, with the roster window's own buttons: as generated, one added, coloured, three removed, one added back: each row under its own faction's name |

**`refresh_faction_colors`, a gap in the ids: cannot be reached.** `get_factions()` makes the id from the place (`1..n`) and `civ_remove_faction` takes no id and drops
the last one; no save or edit can leave a hole. **But its colours do go stale, with one normal action** (both trees, so not this branch's): only `ViewportHost.refresh()` calls
it, and the roster's handlers do not. After a colour pick for faction 2 its 43 pins keep the old colour (`0afa14` in the roster, `56b4e9` on the map);
after + Add faction and moving a place into it, the pin has faction 1's fallback orange. The next full map refresh cures it. A fix is one call in
`_on_roster_changed`.

**`_tl_apply_filters` ("Exist only"): reachable, and wrong.** CIVIL, Timeline, Simulate (collapse), then Exist only and a year in the run: places in the
middle of the list are gone, so the map's numbers slip. Seed 1200, severity 0.9: year 50 shows 102 of 237 places and 98 carry another place's number;
all 25 pins tried select another place (`Qiromarrest` opens `Zafashkadrest`). Not new: the same code is in the base. It needs its own row.

Mutants, both killed: names looked up by place again; the limit at 0.4 (`logs/followup.txt`).

**Red on the base too:** `_urbanviewer` 1: its fixture finds no town that the stretch changes any more (index -1), so the world moved, not the viewer.
`_claimsabsent` 2: both ask for a province line; since Ruling HR one is drawn only between two provinces of the same faction, so likely the probe's small
world has none (read, not proven). `_cl89` 2: the exported tile has 0 px of title and 0 of pier in **both** looks, so the tile it renders misses the town; why was not found. `_worship` 6 here: five towns whose viewer does not show the edited layout and one reopen check; `_citylook1` 1: the keep's roof has another colour at its centre. Causes not found.

## Can the bar be slimmer?

**Tablet: no,** not with the button in it. The touch rule gives the button 44 units and the border is 1, so 45 is the least. The text alone needs
17 to 25 units, so the old 36 would do for every text size if Recompute stood elsewhere. **PC: by 1 px only.** The button is 26 at 100 % text; one of 25
would bring the bar back to 26. At 115, 130 and 150 % text the bar is 28, 29 and 33.

## Exit crash

`fgui2_walk` still dies at exit (0xC0000005, always after its verdict line), and so does the tree without either lane:

| Tree | Form | Crashes in plain runs |
|---|---|---|
| base (neither lane) | tablet | 2 of 10 |
| final | tablet | 3 of 7, and 0 of 3 under the debugger |
| final | desktop | 1 of 10, and 0 of 1 under the debugger |
| final | phone | 0 of 1 |
| `r1.5-shell-c` alone | tablet | 0 of 3 |
| `r1.5-fx12p` alone | tablet | 1 of 3 |
| its status bar alone / its e1 and e2 alone | tablet | 1 of 5 / 1 of 5 |

("Final" is this branch before and after the follow-up was merged in; the two differ in two shell files.)

So the README of `r1.5-fx12p` should not lay it on the first version's lambda: its "0 of 19 before" does not hold on this machine today. Neither half of that lane
carries it alone: the status bar without e1 and e2 crashed, and e1 and e2 without the status bar crashed. The numbers are too small to say
whether the rate moved. The cause was not found: under a debugger that prints the stack (`tools/dbg.py`) four runs ended cleanly, so no
stack was caught. A headless walk hangs at the start and cannot stand in. The app's user sees nothing of it but an exit code; it can
turn a green gate red, so `run_probe.py` cells of this probe need a rerun rule or their own row.

## Screens where the two separators now stand side by side

- **Right dock, Landmark:** "Elevation" has U+202F, the lines under "Why it is here" (`landmark.rs`: flow, surface, population, metres, km) an ordinary space.
- **Phone, the hold card of a landmark:** the first of those lines; its button opens the section above.
- **CIVIL, Info here on a landmark:** the same lines in the status hint, beside the coordinates readout.
- **Right dock, section readout:** the label `above 2 000 m` beside grouped heights.
- **New world:** size names (`Planet · 40 075 km`) and the plates tooltip. City Viewer tooltip `1,200`, notes from the vault (`8,420`): commas.

## Seen on the way

- **S-04 is larger on island worlds than the owner's crops show.** The lane's README says only hamlets change. On the archipelago 22 of 208 towns do,
  among them a walled town (6) and two villages (2, 20), and the frame grows up to 5.4 times (town 6; 3.1 on seed 483920). This is the
  wide-river case the owner has already asked to limit (Ruling LC item 24): towns 6, 7, 2 and 65 of seed 77021 are the hardest cases for it.
- A long `stale` or `pass` text widens the whole shell past the window on both trees (tablet, 150 % text: 1 820 units of map in 1 280). Not new.
- Red on both trees, not touched: `_foodshed` "no row", `_jpunits` (2), `_stage5hud` "cells grouped" (wants commas), `_sp4conflict`, `_menudefect`,
  `_cmdindex`, `_in13` (hangs), `_unitsflip` and `_vfy_unitsrest` (their world is refused), `_pw5` desktop (1), `_cl89` (2), `_clipboard` (1).

## Not run

- A device. The other forms of the windowed-only pairs (desktop only), and any probe outside `logs/probe_pairs_before_after.txt` and `run_probe.py`'s table.
- `_statushint`, `_ctxpicks`, `_diagreview`, `_ve8`, `_popout`, `_factionroster`: refused the way they were started (headless, or a missing argument). None reads a changed text.
- The tree with T8 merged in.

# R1.5 block A: the FX-12 probe repairs

Repairs the GUI probes that the FX-12 triage (`../refactor-r1.5-fx12-2026-12-21/README.md`; its row ids are used here) found red for a
probe, fixture or timing reason. **No product file changed**: `git diff --name-only c8000ae1` (the merged head) lists probe scripts, one new probe helper,
`tools/run_probe.py` and this folder. Rulings: LC items 13, 14 and 17. The product defects stay red on purpose and belong to FX-12p.

Tree: branch `r1.5-fx12-probes` from `cbbc4b51`, worktree `C:/cw/fx12b`. The repairs and their mutants were made on that tree; then the pushed
`claude/codebase-refactor` (`c8000ae1`: FX-06, FX-09 with zip 9.9, FX-15) was merged, the debug DLL rebuilt (sha256 `a52536e8...373b`) and the
final two passes run on the merged tree. Runs: `tools/run_probe.py` on a project copy
of its own (`config/name`, 125 untracked `*.import` files, two import passes, 77 `;` comment lines kept), a scratch `APPDATA` per run,
the shared window lock. Mutants ran on a second copy, restored in `finally`. Godot 4.8-stable console. No device, no push. Frames were
compared by script only; none was opened by eye and none is committed.

## Repairs

| Id | Probe, form | Before (triage) | Repair | Now | Mutant that turns it red |
|---|---|---|---|---|---|
| a | `newworld_sync` desktop, tablet | hangs at `plates=23`, killed by the runner | `_create` answers the shell's "Discard and create" card (and FAILs if the card is missing or uninvited); `_generate_by` waits at most 240 s, prints FAIL and stops. `--density` accepted, so the phone form runs too | completes on three forms | `a_skip_discard`: "a generation finished within 60 s ... FAIL" |
| b | `factionhub` FH9 NOGRID, every form; `_polity_probe`, `_terrmissing_probe` (latent) | "could not open ... the engine refused the save" | archives are stripped by the raw copy (`_probe_kit.gd::strip_zip_entries`); factionhub now wants exactly one entry dropped (was "at least one") | green | `b_empty_entries_*` (the kit writes entries without their bytes): red in all three |
| b2 | `factionhub` tablet, phone: FH9 MOVE | the click hovers nothing | `_click` pushes into the harness SubViewport `_vp` | green | `b2_click_into_hub` |
| c1 | `exportdialog`, every form: 3 "2048 px wide" lines | the image is 2154 wide | `_check_size`: image = report's `width`/`height` + 2 x `margin_px`, **and** = 2154 x 1642 literally | green | `c1_export_loses_margin` (Rust, margin 0 in `PlateFrame::for_export`) fails the literal; `c1_report_loses_margin` (Rust, `margin_px` reported 0) fails the relation. Neither check alone sees both |
| c2, c3 | `exportdialog`, every form: overwrite, named look | "Access is denied (os error 5)" | the section-5 file handle is closed | both green, and the 5-byte `dlg_<form>.png` is gone | `c2_handle_left_open` |
| d | `civilcensus` phone | 34 FAIL lines | CIVIL by a finger held on the domain cell, slid to the fan's CIVIL target and lifted; Timeline by taps on MENU, Story, Timeline. The leg first moves to Populate: the walk ends on Timeline, so the old order would have passed without a jump | green | `d1_fan_pick_ignored`, `d2_timeline_opens_economy` (product) |
| f1 | `vault` desktop | looks for "ProbeVault" | wants the bound folder's leaf **and** no "ProbeVault" | green | `f1_stored_name_shown` (product) |
| f2 | `lmglyph` L13 | the contest mark is decluttered away | `declutter_enabled` off for L12/L13, then on again | green | `f2_landmark_never_picked` (product), `f2_declutter_left_on` |
| f3 | `lmglyph` frames | 54 to 99 % of pixels differ between runs | `_shot` settles first | contact sheet and synthetic frame identical, live frames differ in text only | `f3_no_settle` (bound 0): FAIL "the busy overlay is still visible" |
| f4 | `ctxphone` SEL, PC | no `reference_pack.zip` in the copy | `run_probe.py::lay_out_fixtures` puts it beside the copy when it is missing | green | `f4_pack_not_laid_out` |
| f5 | `ctxphone` STL | picks the SEL icon (after f4) | the label and icon are removed, and the spot is checked to hold the settlement alone | green | `f5_fixture_left`: `got=icon want=settlement` |
| f6 | `ctxphone` frames | sheet rows shifted 1 to 7 px | `_peek_settled` (same rectangle over two frames, at most 150) before every shot and after every grab drag | 22 frames repeat | `f6_card_never_rests` (product, a 30 s ease) |
| f7 | `townpins` phone P1 | a coach tip over the pin, 4 of 5 runs | `_img` settles first | green in every run | `f7_no_settle` |
| f8 | `townpins` phone P3 icons, painted | assumes a pair | the whole overlapping group is read: two pins are -45/45, three or more are distinct and symmetric (here -60/0/60); the twins must differ by more than 30 degrees | green on both forms | `f8_pair_20deg`, `f8_fan_one_sided` (product) |
| g1 | `factionhub` shots | bottom bar 1 px off between runs | `_shot` calls `refresh_staleness()` first and FAILs if the slot in the frame disagrees with `stale_stages()` | frames repeat | `g1_no_refresh` (poll stopped) |
| g3 | `declutter` frames | tile-shaped blocks differ | `_shot` settles first | frames repeat | `g3_no_settle`: "105 map tiles are pending" |
| - | `run_probe.py func_shape desktop` | no entry | added (`out_file`, `--world` the committed populated save) | 534 lines, equal to lane C's `run5_after_fix_shapes.tsv` | not a check of its own; lane C's M1 and M2 stand |

New expectations come from: the owner's 2154 x 1642 (Ruling LC item 14) and the export's own report (c1); the bound folder's name
(`vault_label`, f1); Ruling FA's 45/45 pair and symmetric fan (f8); the phone's own tab bar and MENU rows (d). Every wait is bounded and
prints a FAIL when it runs out.

### `_probe_kit.gd`

One new file, preloaded by seven probes: `strip_zip_entries` (moved from `_claimsabsent_probe.gd::_strip`, which now calls it, instead of a
fourth copy) and `unsettled`/`settle`, the wait of f3, f7 and g3. `settle` waits for **four** things. Three are the triage's: the busy
overlay, the tile pyramid, a phone toast. The fourth was found here: a zoom rebuilds the overlay's marker, name and line layers in the
background while the old ones stay on screen (`map_overlay.gd::pending_builds`). Before it was waited for, `declutter` desktop's
`circles_fit` differed by 16 833 px between two runs (`analysis/frames_a_vs_b_before_builds_wait.txt`).

## Mutants

`analysis/mutants.txt`, 22 of 22 KILLED (`tools/mutants.py`: exact literal, occurs once, BUILD_ERROR told apart, restored in `finally`; KILLED
needs exit 1 **and** a FAIL line with the expected text). Two are DLL builds (`tools/rustmut*.py`; the source was restored and
`git status` was clean).

## Gate runs

Two windowed passes, a and b, on the merged tree (terrmissing is headless by its header). `check_lines/` has each run's log without the
engine's own lines.

| Probe | Form | Run a | Run b | Checks ok / FAIL (a, b) |
|---|---|---|---|---|
| `newworld_sync` | desktop | PASS, 653 s | PASS, 552 s | 124 / 0; 124 / 0 |
| `newworld_sync` | tablet | PASS, 530 s | PASS, 601 s | 124 / 0; 124 / 0 |
| `newworld_sync` | phone | PASS, 595 s | PASS, 604 s | 124 / 0; 124 / 0 |
| `factionhub` | desktop | PASS, 66 s | PASS, 68 s | 575 / 0; 575 / 0 |
| `factionhub` | tablet | PASS, 65 s | PASS, 91 s | 576 / 0; 576 / 0 |
| `factionhub` | phone | PASS, 85 s | PASS, 95 s | 620 / 0; 620 / 0 |
| `exportdialog` | desktop | PASS, 25 s | PASS, 21 s | 58 / 0; 58 / 0 |
| `exportdialog` | tablet | PASS, 23 s | PASS, 21 s | 58 / 0; 58 / 0 |
| `exportdialog` | phone | PASS, 19 s | PASS, 22 s | 58 / 0; 58 / 0 |
| `civilcensus` | desktop | PASS, 13 s | PASS, 17 s | 65 / 0; 65 / 0 |
| `civilcensus` | phone | PASS, 23 s | PASS, 16 s | 68 / 0; 68 / 0 |
| `vault` | desktop | PASS, 14 s | PASS, 9 s | 57 / 0; 57 / 0 |
| `lmglyph` | desktop | PASS, 31 s | PASS, 22 s | 21 / 0; 21 / 0 |
| `ctxphone` | phone | PASS, 82 s | PASS, 63 s | 131 / 0; 131 / 0 |
| `townpins` | desktop | PASS, 61 s | PASS, 57 s | 105 / 0; 105 / 0 |
| `townpins` | phone | PASS, 47 s | PASS, 47 s | 105 / 0; 105 / 0 |
| `declutter` | desktop | PASS, 20 s | PASS, 20 s | 69 / 0; 69 / 0 |
| `declutter` | tablet | PASS, 21 s | PASS, 21 s | 69 / 0; 69 / 0 |
| `declutter` | phone | PASS, 37 s | PASS, 36 s | 69 / 0; 69 / 0 |
| `func_shape` | desktop | PASS, 16 s | PASS, 7 s | 0 / 0; 0 / 0 |
| `polity` | desktop | PASS, 26 s | PASS, 27 s | 40 / 0; 40 / 0 |
| `terrmissing` | headless | PASS, 1 s | PASS, 0 s | 16 / 0; 16 / 0 |
| `claimsabsent` | desktop | FAIL, 20 s | FAIL, 19 s | 52 / 2; 52 / 2 |

Parse check (`--check-only`, stderr text; a deliberately broken file was seen to fail it): 0 errors on the 13 touched `.gd` files and
`shell/app.gd`. No Rust file changed, so the cargo suite was not run here.

## Do the frames repeat now?

`tools/pairs.py` counts the pixels that differ between passes a and b, with the clock (phone, the top 50 rows) and the status bar (desktop and tablet, the last 27
rows: generation time, frame time) set aside. Full output: `analysis/frames_a_vs_b.txt`.

- **No frame of `declutter` (three forms), `townpins` (both), `factionhub` phone, `exportdialog` tablet and phone** differs outside that text.
- `ctxphone` phone: up to 34 px at the two ends of the sheet's scroll bar (x 1072..1079) in the `_half` frames, nothing else.
- `lmglyph`, `exportdialog`, `polity` and three `factionhub` frames on desktop: up to 339 px of numbers in the left dock (x 116..295, y 610..827) in 1 or 2
  text columns. The control that prints them was not identified.
- `factionhub` desktop and tablet `after_generate`: see g2 below.

**The 9 INFO cells of `frame_gate.py`** (evidence for the later promotion step, which needs 0 leaks in at least 4 held-out runs and new masks; nothing
was promoted here):

| Cell | Runs compared | Verdict |
|---|---|---|
| `declutter` phone | 4 | looks stable: 0 px |
| `declutter` tablet | 4 | looks stable: 0 px |
| `exportdialog` phone | 4 | looks stable: 0 px |
| `ctxphone` phone | 4 | looks stable but for the scroll bar's ends (34 px) |
| `lmglyph` desktop | 4 | looks stable but for the left dock's numbers (339 px); before, 54 to 99 % |
| `factionhub` desktop | 6 | 27 of 28 frames, but for the same dock numbers in three; `after_generate` is not (g2) |
| `llmpanel` desktop, tablet, phone | 2 each, before the merge | **not stable**: up to 4 187 px in 35 of 36 frames. Its probe was not touched |

Pairwise over every run of the final probe version (two before the merge, two after; six for `factionhub`): `tools/info_cells.py`,
`analysis/info_cells.txt`. `townpins` phone, EXCLUDED today, is also at 0 px over 4 runs, `x4` frames included, and so are `declutter`'s `x4` frames.

## Left red or open

- **`fgui2_walk`** (Stylus tester, GENERATION RULES): product defects, not touched and not run (Ruling LC item 17, FX-12p).
- **`_claimsabsent_probe.gd`: 2 of 54 red before and after this work** ("control: a province overlay draws", "no provinces: the overlay is back
  after a territory commit"). It is not one of the triage's cells; it was run because its `_strip` moved. The unmodified file fails the
  same two lines on the same build. On its world both `build_province_boundary_texture()` and `civ_province_lines()` answer
  empty. Not diagnosed further.
- **g2, the two states of `factionhub`'s `after_generate` map: cause found, a product effect, still there.** A new world is fitted **once** to the map area of
  that moment (`viewport_host.gd::_reset_view_2d`). While the old world's `stale` slot is still shown, the status bar is taller, so the area is lower;
  whether the one-second staleness poll has hidden the slot by then is a race. When the bar shrinks afterwards the map keeps its centre and is not
  fitted again. The probe now prints the map's rectangle at every shot, and six runs caught both states (desktop width 885.13 four times, 886.34 twice; tablet
  670.19 four times, 659.32 twice). `tools/g2.py` forced the slot shown, then hidden, across the generate: shown gives 885.13 and
  659.32, hidden gives 886.34 and 670.19, every number equal (`analysis/g2_stale_slot_experiment.txt`). So a user's new map comes out up to 1.6 %
  smaller on the tablet. The fixed status-bar height the owner approved (Ruling LC item 17, g1) should remove it on desktop and tablet; check
  `map=` after that lands. Until then `factionhub` desktop and tablet can differ in this one frame, by 58 622 and 5 328 px.
- **`_terrmissing_probe` crashed once at exit** (0xC0000005, after `RESULT PASS checks=16 fails=0`; pass b was repeated and is the repeat). It is not new:
  1 of 120 headless runs on the DLL from before the merge and 2 of 127 on the merged one (this run included) (`tools/crash.sh`), always after the verdict. `STATUS.md`
  ("Windowed probes' exit-time crash", 2026-12-06) closed one cause of this; another is left. Not diagnosed.

## For the coordinator

- `frame_gate.py` still lists `newworld_sync` in `GATES_NOTHING`. It completes now, so its check lines can gate. That edit was out of
  scope here, as were the masks and `INFO_CELLS`.
- The R0 check-line references predate these repairs: several FAIL lines are gone, some lines were renamed and some added, so RR-2 has to re-record them.
- `newworld_sync` needs 9 to 11 minutes per form and holds the window lock all that time.
- `newworld_sync` on the phone form could never have run: the runner passes `--density` there and the probe refused the flag. It is accepted now.

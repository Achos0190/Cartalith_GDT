# Check of batch D round 2 joined with Rename world (`r1.5-merge14`, `53611711a`), 2026-12-27

**Verdict: FAIL, on one point of item 3: a long world name pushes the menu bar's theme button off a narrow window, and
at tablet 150 % the rename pencil with it.** Everything else asked passed.

Built from the worktree `C:/cw/fx08c`, `-j 3`; DLL dated 2026-12-27 12:49:24 (head commit 12:39:59). The probes ran
windowed from a copy of the project under an empty APPDATA.

## Fails

**Menu bar, 48-character name** (`tools/_vsd_name_probe.gd --wleg bar`, `_vsd_barw_probe.gd`). The bar's least width is
1205 units on the desktop form and 908 on the tablet form.

| Window | Head, 48-character name | Head, generated names | Base `8cbe0a3d6`, generated names |
|---|---|---|---|
| desktop 1000x700 | theme button off screen (x 1195) | theme off for 4 of 5 seeds (976 to 1081) | off for 3 of 5 (945 to 1050) |
| tablet 1280x800, UI 150 % (853 wide) | **theme button and pencil off screen** | on screen (695 to 818) | on screen (652 to 775) |
| tablet 1280x800, 100 % | on screen | on screen | not run |

Undo and the menus stayed on screen in every case. Part of the desktop case is old; the pencil adds about 31 px (seed
4242: 980 on base, on screen; 1011 on head, off). `WORLD_NAME_BAR_W` caps the name at 320 whatever room there is.

## Notes (not failures of anything asked)

- **Chronos document:** the frontmatter line is `world: <name>` unquoted (`timeline_items.rs::consolidated_document`).
  A typed `Realm: The #2` is written as is, which is not valid YAML; `[[x]]` or a leading quote also change its meaning.
  Generated names could not do this. Not run through a YAML parser.
- **Print sheet title:** emoji, Hebrew and Arabic print as `?` (`win_ansi`, a documented ceiling that typed names now
  reach), and the title is cut at 40 characters while a name may have 48.
- U+2028 is accepted and draws the bar's name on two lines. A name of zero-width spaces only is accepted and looks blank.

## Passed

1. **Round 2 findings.** Typed seed kept through a restack, desktop and tablet 150 % (`_vsd_resize_probe --wleg seed`),
   focus leg 4/0. A temporary shrink is not remembered and a dragged size is (`_d2_saved_probe`, 11/0). Lake water
   balance unticked by a real click over the pre-substrate project stays off after Create, save and reopen, and the
   notice and hint do not claim it (`_vsd_lake_probe`, desktop and tablet, 32/0 each). `_newworld_rules_probe` unedited:
   193 checks, 0 failed. Phone: vertical swipes from a ramp handle scroll and change no stop, both sheets
   (`_vsd_ramp_probe`); sideways moves and delete by touch works (`_d2_ramp_probe` 24/0 phone, 13/0 tablet).
2. **Rename.** Builder's probe 73/73/80, 0 failed (pencil, name, File row, cancel, empty, too long, " · "). Mine,
   desktop, tablet and phone, 50/0 each: emoji, Hebrew and Arabic typed by hand, stored exactly, glyphs found, one line;
   Recent worlds, the open-project screen and the Chronos document show the new name; export title shows a Latin one;
   kept through save and reopen, same-seed regenerate and Rename all; a new world gets a generated name. Unsaved flag
   set; the "unsaved changes" mark seen with autosave off (with autosave on there is no drawn mark, as before).
3. New World opened after a rename fits the screen and holds no old name (both narrow windows).
4. **Diff `8cbe0a3d6..53611711a`:** Rust changes are the name's cleaning, the typed flag and keeping it; no generation
   code. Probe edits since my check of `e971410d4` are the two world-name probes only. `_worldname_probe`'s pre-name
   leg now strips the flat archive instead of the tree one: the old probe fails here because `ZIPReader` cannot read the
   tree's members, so this is a mend; the tree layout without a name is no longer covered by it.
5. **Regression:** `menuwire` desktop 0 failed, tablet and phone 1 each (the known `PenLinkChoice`); `backnav` 30/30/29,
   `credits` 10/0 x3, `nwlook` shrink (12/0 x3), shrinkall 4/0, fit (7 sizes), `newworld_items` 70/0, `popdlg` 98/0,
   `guitext` 35/0 x3. No script errors. GT-bench CPU `14dcc0aee843d283/45f30fd714504dc8`, 46 towns, 67 ways.
6. **Full suite** (`par_test.py`, 2 workers): **7970 passed, 0 failed, 259 ignored**, 92 binaries, doctests 1/0/2.

## Not run

`autopopulate` (another agent); no device; `phonescroll`, `phoneclose`, `pc6ask`, `nwsize`; no mutants of my own this
round and the builder's not repeated; the `regen_keep_gate` ignored tests the rename README reports red on base; no
pixel or picture check (layout was graded from control rects).

Tools: `tools/`. Scene files are two-line wrappers around each script; `run.py` and `batch.sh` hold my scratch paths.

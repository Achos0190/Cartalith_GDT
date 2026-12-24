# New world: the look (owner, 2026-12-24: "the width value seems to disappear, the seed value isn't readable")

Branch `r1.5-newworld-look` (from `claude/codebase-refactor`), commits aa3984211, 30c1f3e06, 9320dbfb2, c81561362, d7e3d0952.
`before_after.png`: top light colours at 100 %, bottom dark at 150 %, both 1600 x 900; left the owner's/coordinator's pictures
before, right the same windows after. Before pictures are the coordinator's `light_p_4width` and `ui15_p_4width`.

| Fault | Cause | Since | Mend | Check that stays (mutant) |
|---|---|---|---|---|
| 1 Light colours | `rebuild_theme` walked the tree while painters (`_palette_watch`) repainted on every theme edit; the walk read the new ink as old and mapped it again (LIGHT `text_bright` #111210 = DARK `panel_alt`; LIGHT accent #a4650f = a DARK token); one shared StyleBox was recoloured once per holder | painter 2026-11-23 (`1e9e72ca6`), collision of tokens 2026-08-18 | palette hold during the flip, walk first, chrome last, one repaint of stale painters at the end; boxes recoloured once; the missing override names listed | `_themeflip_probe.gd` legs flip (4 flips, every colour held to the token tables), boot `--theme light` (5 mutants) |
| 1b Ink below 4.5 : 1 | selected text (Godot white on accent wash 1.7), placeholders and read-only values (2.3 light, 2.9 dark), stock TextEdit, arrows (engine ignores `*_icon_modulate`, stock arrows white) | always (never styled) | `DccTheme.quiet_ink()`, theme-level LineEdit/TextEdit entries, spin arrows redrawn in ink | `_nwlook_probe.gd` leg ink over the census of windows, desktop/tablet/phone, both palettes (4 mutants) |
| 2 Seed below the fold | preview stage fixed at 410 high | first shell | stage takes the room the column leaves, 150..410 | leg fold (mutant fold_fixed) |
| 3 Tab jumps Width to Factions | not a fault: every Button, dropdown and switch is `FOCUS_NONE` since 2026-08-18; Tab visits fields and Generate only | decision | kept; pinned with `follow_focus` in sight | leg tab |
| 4 Cut texts | dropdown row = label 132 + control, ellipsis | first shell | row is a grid that stacks when the widest entry does not fit; phone too; a face still cut in a stacked row carries its text as tooltip; Plates note wraps (it made the column 22 px too wide on every archetype but Classic) | legs texts, survey (mutants never_stack, phone_nostack, plates_nowrap) |

Not mended: a lossy round trip (38 colours where two tokens share a hex, e.g. LIGHT panel = raised; the dark theme-resource hover well returns slightly
darker after light and back); the phone's slider labels ellipsise by `DccWidgets.slider`'s decision (listed as notes); the Look at 125 % on the phone and
a real device were not looked at.

Tools: `tools/themeflip_mutants.py`, `tools/nwlook_mutants.py` (windowed, take the window lock). Probes: `_themeflip_probe`, `_nwlook_probe` in the project.

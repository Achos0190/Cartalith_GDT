# Window check before the build (2026-12-24, branch `build-2026-12-24` at `946bc0f02`)

**Verdict: not sound. No build was made.** Library: the debug DLL built from this tree (`cargo build -p cartalith-godot -j 3`,
`C:/cw/c6b-target`, a junction `cartalith-native/target` for the run, removed after). Real shell, windowed, scratch APPDATA per run,
window lock per run. Runner and legs: `tools/` (`run.py`, `_wcheck_probe.gd`, `_wflip_probe.gd`, the `matrix*.sh`/`batch*.sh`).

## a. New world, 2 palettes x UI 100/125/150 % x 1280x720, 1600x900, tablet (1280x800 touch), phone (393x852 touch) = 24 runs, twice

Pass 1 (`logs/matrix1_all_legs.out`): the lane's own legs fold, texts, ink (census of 20+ windows) plus mine, in one process.
Pass 2 (`logs/matrix2_mine.out`): mine only, after I fixed my pixel reader (it ignored the UI scale and the scrollers' clip).
Mine: `inview` (Seed and Width wholly in the window; every control reachable by its scroller), `typed` (4242 into Seed, 1600 into Width
with key events, Enter; on touch focus by a tap), `pixels` (every number field read off the drawn picture: ink against field >= 4.5).

| What | Result |
|---|---|
| Seed and Width ink against field, as drawn | 9.3 to 15.6 : 1 (editable fields, from pixels, over the 24 runs of pass 2); read-only derived counts (Capitals ... Hamlets) 5.45 dark / 4.87 light (theme ink against the drawn field; their glyph is too thin to read a full pixel) |
| Seed row in sight, typed values arrive, nothing cut | **green in 22 of 24 runs** (desktop 1280x720 and 1600x900 at 100/125/150, tablet 100/125, phone all) |
| **Tablet at UI 150 % (853 x 533 units), dark and light** | **RED.** The window is clamped to the screen (853 wide) but the two columns are laid out for 1000: the right column starts at x=710 and Width (share in view 0.02), Plates, Resolution, Archetype, every switch (0.00) and the Auto-populate block lie outside it. A tap on Width finds nothing; typing there cannot be done. 24 controls cut. Picture: `tablet_ui150_dark_cut.png` |
| Phone | Seed in sight, typing works. Width sits below the fold of the phone's scrolling card on opening (my "wholly in view on opening" check is red on all six, which is by the card's design; the scroller reaches it) |

The lane's `nwlook` probe did not see the tablet fault: its `texts` leg passes there (it measures a text against its own box, not against the window) and
its `fold` leg only looked at 1600x900. Not introduced here as far as the diff shows: `DESKTOP_SIZE`/`DESKTOP_MIN_SIZE` and the column layout in
`shell/new_world_dialog.gd` are untouched since `5edfe4dcf`; I did not run the base. Notes: the lane's `fold` leg raises a SCRIPT ERROR on a phone (no left scroller; leg is for desktop
and tablet); its `tab` leg is red on a touch tablet at 100 % (focus by Tab is a keyboard matter, so I left it out on touch).

## b. Palette flips with a world open (`_wflip_probe.gd` = `_themeflip_probe` flip leg + populated fixture opened + About + Shortcuts + New world, map hashed after each flip)

| Form | Result |
|---|---|
| Desktop, start dark | **green**: 12 895 colours, 0 wrong in light, dark, light, dark; map picture md5 equal at all 5 reads |
| Desktop, start light | **green** (`wflip_light2`); `--theme light` boot leg `_themeflip_probe --leg boot` green (headless) |
| Tablet | **RED, 4 colours:** `icon_hover_pressed_color` of the map's Zoom out, Zoom in and Reset view buttons stays the dark palette's `#c8cbcd` in the light palette (should be `#23241f`) |
| Phone | **RED:** the same three buttons, plus in the light state: a tab bar's hover and selected boxes of a hidden dialog (`App/@AcceptDialog@662/.../TabContainer`), `title_button_color` of the Chronos `LadderTable`; in the dark state afterwards a `ColorRect` `#0000008c` returns as `#ffffff8c` (not identified, not shown to be visible) |
| Map | unchanged by every flip on all three forms |

Headless `_themeflip_probe` legs flip, collide, boot: `fails=0` (38 lossy colours listed as known).

## c. Small items

`draw_key_probe` (headless, 209 parameters): key moved with no picture change 1, key and picture 7, neither 201, picture moved with key still 0 (= `refactor-r1.5-small-a` README).
`draw_v` desktop: 38 ok, 0 bad; `civ.border_friction` and `civ.bank_sites` writes redraw nothing (0 redraws); Peak altitude still redraws (control 44 % of the map moves; reset peak: 1 redraw, screen equals a forced redraw).
`small_a_waiting`: desktop, tablet, phone: bad 0 (the waiting list opens by itself for the lake edits and says "4 other things no longer fit", then restore empties it).

## d. The other probes, once (desktop)

`_window_frame` 360 checks / 0 fails; `_window_least` (least) 54 / 0; `_closebutton` leg world 271 / 0; `_guitext` 35 / 0; `_nwlook` survey 4 / 0, arrows2 2 / 0; `_regenflow` leg begun 43 / 0;
`_landmark` exit 0. Red and already recorded as known in `refactor-r1.5-small-b-2026-12-24/README.md`: `_popout_settings` (6 reds on the OS window count, assistant window) and
`_factioncolour` (control "Recompute moved the engine's province lines"). Not run: those probes on tablet and phone, `_window_*`/`_guitext` on tablet and phone.

## Not checked

A real device; the Look at 125 % on the phone; UI scales between; 4K/hi-dpi forms (the tablet here is 1280x800 at density 1, not the Pad's dp); the three icon colours' effect on screen while pressed.

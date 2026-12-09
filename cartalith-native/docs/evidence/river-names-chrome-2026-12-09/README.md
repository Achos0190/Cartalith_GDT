# River names clipped to the map a person can see (2026-12-09, Ruling JX follow-up)

Tree: `origin/main` 5608c36a plus this change (`map_overlay.gd::_river_view_clip`, `shell/viewport_host.gd::uncovered_rect`,
`tools/river_names_jw_drive.gd`; no Rust). Release DLL built from that tree. World: seed 51203, 2048 x 1311, 800 km (the
New World defaults), JW's three views at x4 and x6 plus the pan-past sweep (`JX_SWEEP=1`). Arms (`tools/run.sh`): base =
the same scratch shell with `map_overlay.gd` from 5608c36a, which is also the mutant (the clip back to the whole viewport);
new = this tree.

## The fault (read at the symbols)

`_river_view_clip` was the middle of `_visible_local`, i.e. the whole window. On the phone the map is drawn edge to edge
under the shell's chrome, so a name could be laid under the top card, the tool sheet or the tool chip and counted as
placed. The shell already tells `ViewportHost` where its chrome is (`DccShell.phone_content_insets()` ->
`set_safe_insets()`; the chip band through `phone_tool_pill_reserve()` / `ViewportHost._pill_reserve()`), which is what
places the host's own HUD. The clip now takes that: `ViewportHost.uncovered_rect()` = the host's rect, on the phone less
those insets and the chip band; `_river_view_clip` intersects the view with it.

## Results (`logs/`)

The new drive check (`under_chrome=`, `CHROME` line; FAIL when a placed river name's glyph box meets the top card, tool
sheet or tool chip, rects read from the shell's own nodes):

| form | base (= mutant) | new |
|---|---|---|
| phone 450x975 | **4 under chrome, FAIL** (The Tibarcica under the tool chip at v0 x4 and x6 and sweep 0; under the top card at sweep 4) | 0, all checks green |
| phone 393x852 | **2 under chrome, FAIL** (The Sevtibum under the chip; The Tibarcica under the top card at sweep step 4) | 0, all checks green |
| desktop 1600x900 | - | 0 failing (no chrome rects); eligible/named 10/10 |
| tablet 1700x1000 | - | 0 failing; 10/10 |

Desktop and tablet: the clip is the host's own rect there, which is narrower than the window (the side docks): placed
names over the x4+x6 views went 17 -> 12 (desktop) and 19 -> 12 (tablet) against the JX log, the difference being names
laid under the docks and never seen. The visible map is the same (`frames/desktop_new_v0_x4.png` against JX's
`desktop_new_v0_x4.png`, identical names on screen). `line_labels_drive.gd`: desktop, tablet 1700x1000, phone 450x975 and
393x852 0 failing (`logs/log_<form>_new_ll.txt`).

## Frames (`frames/`)

- 450 phone, view v0 x4: before `phone_base_v0_x4.png` (The Tibarcica counted placed, under the INSPECT chip, unreadable),
  after `phone_new_v0_x4.png` (not laid there; the view has no free place in the uncovered map, so it waits for a pan or x6).
- 393 phone, sweep step 4: before `phone_393_base_sweep4.png` (laid under the top card), after `phone_393_new_sweep4.png`
  (not laid). The two frames look alike: the name was invisible in both; the logs carry the difference.

## Zoom bar (`_zoomcost_probe`, desktop 1600x900, release DLL, seed 24601, interleaved, alone; `logs/zc_summary.txt`)

Frames over 16.7 ms, 8 runs each (pairs 1-4 base first, 5-8 new first): base 36, 36, 35, 40, 35, 37, 40, 38 (median 36.5,
35..40); new 43, 38, 38, 41, 36, 33, 39, 36 (median 38, 33..43). The ranges overlap and the first run of a pair ran higher
in both arms; within JX's own spread (34..45). Not claimed worse or better.

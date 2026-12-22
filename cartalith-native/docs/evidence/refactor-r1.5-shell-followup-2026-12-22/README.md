# R1.5 shell follow-ups: very wide rivers, and faction names by id

2026-12-22, branch `r1.5-shell-followup` from `8b61b6c13`. GDScript only, the DLL is that commit's. Ruling LC item 24.
**The river commit moves pictures: it waits for the owner's eye (`pictures/`). The faction commit stands alone and comes first.**

## 1. Very wide rivers

`CityViewerWindow.fit_with_water` still grows the frame to the nearest water plus one river width, but neither the frame's width nor its
height may pass 1 / `WATER_FIT_MIN_TOWN` (0.6) of the built mass's own. Width and height apart, so the houses keep 60 % in the dock's
square and in any shape of City Viewer window. Exception, `WATER_FIT_MIN_SHOWN_M` (10 m, a judgement): the frame always reaches the nearest
water and 10 m past it, so a tiny hamlet some way from its river may still fall under 60 %. No town of the two seeds does.

| Seed | Town | Site | River, m | Frame before, m | Frame after, m | Houses' size, dock, % | Wide viewer (5:3) | Tall viewer (3:5) |
|---|---|---|---|---|---|---|---|---|
| 483920 | 104 Zafwahgate | river | 549 | 1275 x 1275 | 686 x 214 | 32 -> 60 | 19 -> 60 | 32 -> 60 |
| 483920 | 139 Vesanweshallows | riverthrough | 374 | 872 x 868 | 726 x 310 | 50 -> 60 | 30 -> 60 | 50 -> 60 |
| 483920 | 212 Galregcastra | river | 303 | 755 x 704 | 677 x 415 | 54 -> 60 | 35 -> 60 | 54 -> 60 |
| 483920 | 214 Mirasilawick | river | 249 | 677 x 577 | 649 x 188 | 57 -> 60 | 40 -> 60 | 57 -> 60 |
| 483920 | 218 Casulpopolis | river | 288 | 735 x 742 | 630 x 622 | 51 -> 60 | 50 -> 60 | 51 -> 60 |
| 483920 | 221 Krunhaskvragpeak | riverthrough | 118 | 459 x 324 | 459 x 261 | 70 -> 70 | 60 -> 70 | 70 -> 70 |
| 483920 | 235 Orenbrynbrynnessreach | river | 326 | 757 x 757 | 256 x 531 | 42 -> 60 | 42 -> 60 | 25 -> 60 |
| 1200 | 86 Viknordness | river | 182 | 693 x 766 | 693 x 607 | 61 -> 68 | 48 -> 60 | 68 -> 68 |
| 1200 | 147 Sahwahmarch | river | 428 | 994 x 994 | 398 x 255 | 24 -> 60 | 15 -> 60 | 24 -> 60 |
| 1200 | 152 Ashashmarch | river | 287 | 666 x 814 | 220 x 767 | 57 -> 60 | 57 -> 60 | 41 -> 60 |
| 1200 | 153 Mornkarskskerry | riverthrough | 162 | 448 x 507 | 421 x 507 | 63 -> 63 | 63 -> 63 | 56 -> 60 |
| 1200 | 156 Thala'elrest | river | 280 | 776 x 649 | 745 x 300 | 58 -> 60 | 41 -> 60 | 58 -> 60 |
| 1200 | 165 Lorilyveldell | river | 319 | 991 x 739 | 991 x 260 | 63 -> 63 | 51 -> 63 | 63 -> 63 |
| 1200 | 187 Mirtazsahrahgate | riverthrough | 181 | 786 x 420 | 786 x 258 | 73 -> 73 | 73 -> 73 | 73 -> 73 |
| 1200 | 216 Krunbraktor | riverthrough | 297 | 688 x 688 | 587 x 408 | 51 -> 60 | 36 -> 60 | 51 -> 60 |
| 1200 | 220 Silorawyndell | river | 361 | 837 x 861 | 366 x 644 | 45 -> 60 | 45 -> 60 | 28 -> 60 |
| 1200 | 225 Tamanwesilailabend | river | 286 | 664 x 664 | 477 x 370 | 43 -> 60 | 33 -> 60 | 43 -> 60 |
| 1200 | 233 Brakmorgmorgdun | river | 419 | 973 x 973 | 229 x 544 | 34 -> 60 | 34 -> 60 | 20 -> 60 |
| 1200 | 236 Implucum | river | 206 | 550 x 657 | 464 x 491 | 45 -> 60 | 45 -> 60 | 51 -> 60 |

100 % is a frame that ignores the water. Seed 483920: 7 of 238 towns change, the other 231 have the same frame to the last digit written
(0.1 mm). Seed 1200: 12 of 237, 225 the same. All 19 are hamlets here. No house, wall or quay point of a changed town lies outside its
new frame. Coasts and bays: none changed. Through-rivers: five hamlets changed (139, 221, 153, 187, 216); in 187 only the part of the frame that a
5:3 or squarer picture never needed, so its houses stay the same size.

**Water that shows** (share of the picture, from `tools/shellf_sheets.py`): 13 to 67 % in every dock picture and 7 to 68 % in the City
Viewer, **except 86 Viknordness**: dock 1.0 -> 0.2 %, viewer 7.7 -> 3.9 %. Its frame reaches the river of the town model, north of it; the
picture draws the map's river (`drawn_river`), which runs along the west. `fit_with_water` has never read `drawn_river`. Reading it
could move the frame of any of the 410 towns that carry one, so it is reported, not changed.

## 2. Faction names

`_fill_faction_economy` looks names up by id. `_shellf_probe` compares every row's name and people with the roster by id: a hand-made
roster with ids 1, 2, 5 and an unknown 7; seed 483920 and 1200 as generated; and both with factions 1 and 3 taken out.

**The same fault elsewhere:** every array read in `shell/` and `map_overlay.gd` whose index is a faction, culture, religion, settlement,
province or landmark number was listed by script and opened. **No other site is wrong today.** Right only because of something else:

| Site | Right because |
|---|---|
| `viewport_host.refresh_faction_colors` appends in list order; `map_overlay._faction_color`, `_refresh_styled_factions` and `set_faction_custom` read place `id - 1` | the engine's ids are 1..n without gaps (only the last faction can be removed) |
| `civilization_workspace._tl_apply_filters` ("Exist only") hands the map a shortened settlement list; the map's place in it is then used on the full list (click, town layouts) | later settlements are appended, so a filter only cuts the tail. One attempt to make a gap (delete, record a year, undo) failed, because a deletion is not undone |

Right by design: `_religion_faction_column`, `set_faction_religions` and `faiths[f - 1]` (written at `id - 1`, not appended); `select("settlement" / "culture" /
"landmark", id)`, whose id is defined as the place in the list; pickers that keep an `ids` array beside their labels.

## Gates

| Gate | Result |
|---|---|
| `_shellf_probe` (headless) | 9 of 9 on both seeds |
| mutants (`mutants.txt`) | 7 of 7 killed, control and restore green |
| parse check | the probe, both touched scripts, `shell/app.gd`, `right_dock.gd`: 0 errors. GT-has: the 12 known names |
| GT-frame, base against this branch | `factionhub` desktop: 107 px on 3 of 28 frames, over the WORLD dock (place x 116-273, y 610-827: the run's own stage times), phone 0 px; `declutter` desktop and phone 0 px, exports byte equal; `civilcensus` desktop and phone: six lines, the six faction names, each now one place up |
| `_shellc_probe` 42 of 42, `_viewerframe_probe` (10 of 10; 218 of 219 river towns open with their water), `_faithfaction`, `_gsw` | green |
| red on the base too, with the same failing lines | `_cl89` 2 (base: the verifier's own run), `_worship` 5, `_citylook1` 1, `_claimsabsent` 2, `_urbanviewer` 1 |
| not run | `_jprestore` (refuses headless), the tablet form, an Android device, the other probes that open the viewer |

## Reproduce

`_shellf_probe.gd`, `tools/shellf_compare.py`, `shellf_sheets.py` and `shellf_mutants.py` carry their commands. The pictures come from
`_shellc_dump_probe.tscn -- --boxes --ids ...` and `_viewerframe_probe.tscn -- --quick 1 --shots ... --ids ...`, on each tree.

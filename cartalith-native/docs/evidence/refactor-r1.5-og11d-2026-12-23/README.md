# OG-11d: a lake over the date line is one lake

2026-12-23, branch `r1.5-og11d`, on `1230d360c`. Row OG-11d of `REFACTOR_PLAN.md`, L-13, Ruling LC item 18. Not pushed.

## What a user notices

- **A new planet:** a lake that crosses the date line has one name, with a label on each side. Before, it had two names. The other lakes are named by their size, so many of them have another name than the same seed gave before.
- **Renaming** one side renames the other. Reset takes the name off both. A side the user named apart keeps its own name. Size, place and hiding stay a matter of each label.
- **An older project opens with every lake name, place and edit as it was.** Its lakes are counted in the new way when it is generated again or turned with "Center landmasses".
- **Edits stay with their lake.** A renamed, hidden, moved or locked lake label is found again by the place it stands on.
- **"Center landmasses" renames no lake any more** (before: see the table).
- **Regions:** nothing moves.

## 1. How an edit is keyed

An edit of a generated label is stored under `class|generated name|x|y` (`label_bridge::auto_key`), in `annotations/labels.json`, `auto_overrides`; a lock the same way in `style.locks`. The **name is in the key**, and names are dealt out in the order of size.
So any shift of names left the edit on no label: kept, listed as "not on this world", not shown. The present key cannot carry this row. The place can: that is what the fix uses, and the file keeps its form.

## 2. The fix

| | |
|---|---|
| Count | `labels::lake_features_styled(.., wrap)`: parts that meet over the date line are one lake, with one size and one name, and a row for each part of at least 24 cells (the floor every lake label has); if no part is that large but the lake is, the largest part has the label |
| Edits | `label_bridge/lake.rs::follow_lakes`, before each labelling run: an edit or lock whose key the run does not have goes to the lake whose own water its old anchor stands on, the label on the same spot first, else the nearest on that lake. The key must hold a lake's name, so a river's edit is never taken |
| | An edit whose lake is gone stays stored and is listed by `regenerate_unfitted`, as before. It never goes to another lake |
| | Two edited halves that lie whole after a turn: the one with a typed name goes on the label, then the larger half's; the other stays stored and listed |
| Older projects | `LabelBridge::joined_lakes`, saved as `joined_lakes` in `annotations/labels.json`, only when `true` and only on planets, as `rock_column` is for the towns. Absent: the older count. No switch, no `PARAMS` row (D-2) |

A new planet's archive therefore has `annotations/labels.json` even with no label of the user's in it. `SAVEFILE_COMPAT.md` section 11.1 says so.

**Every other reader of lakes:**

| Reader | |
|---|---|
| The map's labels, the Labels panel, the label manager, the Label tool, the live cull, exports with labels | read the same generated labels, so they agree |
| The line a lake's name is laid along (`follow_label_lines`) | stays on its own side of the line, one for each label. Its flood is now the shared `labels::lake_cells` |
| Landmarks (`landmark.rs::pool_lake`) | already one lake over the line. Keyed by kind and cell, not by a lake's name |
| Sample panel, context card, the assistant's place facts | say "lake", never which one |
| Label manager's style | by category (all lakes), not by name; only its **locks** are by key, and they follow |
| Vault notes | hang on hand-placed labels, never on generated ones |
| Lake area, floor and water balance | go over the line already |

## 3. Twenty planets at the app's settings

2 048 x 1 024 cells, 40 075 km, seeds 7 919 to 158 380 (`planets.txt`, by `tools/measure.rs`):

| | |
|---|---|
| Planets with a named lake over the date line | **12 of 20** (19 such lakes, from 25 to 388 722 cells) |
| Lake labels with another name on a new world | **356 of 628**, all on those 12 planets: 14 to 45 on each. None on the other 8 |
| "Center landmasses" on an **older project**: renamed once, at that moment | the same 356. The user's own names stay |
| "Center landmasses" on a **new planet** | **0** |
| "Center landmasses" **as it was before this change** | 331, on 14 of the 20 planets, and again at every turn; every edit of those labels was left on no label |

## 4. Gates

`tools/gates.sh`, output in `gates.txt`. The older build is the library of `826e3a8b0`, whose code is that of the base.

| Gate | Result |
|---|---|
| cartalith-civ, cartalith-engine (JS goldens, layering) | 2 055 passed, 0 failed |
| cartalith-godot | 2 571 passed, 0 failed |
| GT-save, both routes | 5 of 5 on the committed records |
| GT-func | 538 shapes, 0 differ from the older build |
| GT-has | OK |
| `og11d_probe.gd` | a planet made, edited and saved by the older build, opened by this one, saved, generated again, turned: 34 steps, PASS. With the older build on both sides an earlier form of it had 10 failures |
| Clippy | none on a changed line |
| Mutants | 23, all red (`mutants.txt`): 17 on the unit tests, 6 on the probe. Two were green at first; each got a case of its own and is red now |

The reference values of `refactor-r1.5-merge8-2026-12-23/README.md` were not taken again: no terrain, settlement, tile or parameter code is touched, and none of those records holds a lake name. Full suite: the verifier's.

**Picture:** `before_above_after_below.png`, seed 1, 1 024 cells, in the app's own window: the right end of the map and its left end side by side, the white line between them is the date line. Above: "Lake Prisimparccastra" and "Aurimpulpcastra Mere". Below: "Lake Impvalcastra" on both sides. Judged by the printed labels (`shots.txt`) and by a difference of the two pictures, not looked at.

## 5. Found on the way, not changed

- **Mountain ranges have the same fault** (read in the code): `labels/range.rs::range_features` does not go over the line, so such a range is two, with two names (each named from its own seed, so no other name shifts).
- **Rivers too** (read in the code): a river is cut at the date line and each piece is named by its own head and mouth. Its name is also drawn from cell numbers, so "Center landmasses" renames **every** generated river name.
- **Landmasses have the opposite fault** (read in the code): one name, correctly, but the centre is a plain mean of columns, so the one label of a landmass over the line can stand far from it (`civ_continents_with_styles`).
- **Seas** have no names.
- **A turn changes a little water at the old date line:** seed 1, 512 cells: 17 851 lake cells before, 17 847 after; a pool of seven cells is cut off a lake. So something in the water classification still knows the line.
- **Changing the world's name style** still leaves edits of lake labels on no label: their old names are not of the new style.
- **A hidden lake that a turn cuts in two** stays hidden on one side only.
- **Two lakes of exactly one size that begin in the same row** may swap names at a turn. Their edits stay right.

## 6. Lines for the shared documents

- **`REFACTOR_PLAN.md`**, OG-11d: "built 2026-12-23 (`refactor-r1.5-og11d-2026-12-23/`), no switch; an older project keeps its lake names until it is generated again or turned (`joined_lakes`)".
- **`STATUS.md`**: "OG-11d: a lake over a planet's date line has one name and a label on each side; edits of lake labels follow their lake by place. Built, not verified". Open rows of block D one fewer after the check.
- **`OUTSTANDING_WORK.md`**: strike OG-11d. New rows, for the owner: ranges and rivers over the date line have a name for each side; a landmass's label over the line stands at a plain mean; a turn renames every generated river; a turn changes a few lake cells at the old line.

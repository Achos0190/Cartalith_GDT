# r1.5-merge13: the joined tree, compiled and checked (2026-12-24)

Branch `r1.5-merge13`, from c349c9333 (tick boxes at Generate + religion layer + two New world repairs on the live tree). Build folder `C:/cw/exitc-target`, scratch APPDATA for every run, window lock per run, `-j 3`. Logs in `logs/`, tools in `tools/`; the drives themselves are `godot-project/tools/religion_check13.gd` (cases `main planet oneNone custom proj layers flip`, env `CK_CASE`) and `owner_case13.gd`.

## What was mended

- **Compile**: clean. Nothing in `layering.rs` was broken by the join (13 passed); the ceiling row for `rules_question.rs` (327) was already in the tree.
- **Two pins the join broke**, `params_it/ac2_actions.rs`: the Religions layer row is one more `view` action in the assistant's catalogue (13 -> 14 view entries, 12 -> 13 proposable, total sum 14). Seen red first (`left: 14 right: 13`), then green.
- **`_func_shape_list.txt`**: three rows for `religion_layer_key`, `build_religion_layer`, `religion_at` (the probe refuses a `#[func]` it has no row for).
- **Rename** (own commit 2af6eeeb3): the row is "Religions" (layer lists on the three forms, tooltip, key title RELIGIONS, the layer's sentences, Satellite tip). Layers popover checked windowed on desktop, tablet, phone: row present, no "faiths" in text or tooltip.

## The religion layer, independent check (`religion_check13.gd`, 0 failed in every case)

| case | what it shows |
|---|---|
| main (800 km, seed 9141) | before a run: 0 of 38 274 map pixels differ with the layer on, only the offer sentence, territory not paled, no settlement carries shares. After a run: key shares equal `get_settlements()` shares (population weighted); 10 towns: leader at the cell = the town's leader, pixel colour points at it (muting-shader corrected); stripes: the most mixed land shows both colours in bulk (185 and 294 of 961 px). Edit of a nation's religion -> layer gone (never the old picture), run -> right; put back -> gone, run -> right; seeded villages -> gone, run -> right, undo -> gone; regenerate -> gone, run -> right |
| proj | saved, another world, opened: same key, shares equal the saved world |
| planet (40 075 km) | date line: 73 rows covered on both edges, 71 same leader; cell across the seam from a seam town covered; Center landmasses -> gone (and `civ_populate` refuses on it: not re-tested to "right") |
| oneNone | all nations one religion: that faith plus the unclaimed people's own (matches settlements); all none: grey row only, state ok |
| custom | custom religion held: own row 25.1 %; rename -> new name in the key, recolour ok, delete while held refused, nation lets go -> gone, delete ok |
| flip (tablet, phone) | four palette flips with the layer on: key >= 4.5:1 in both palettes, rows and key intact, "right" after |

Layer off, release gates on the joined tree: GT-export `5b3b227ee250afb5` (12 artifacts), GT-info `6744e633f182a2f8` (96 tiles), GT-world 1 911 lines identical to `merge10/world_lines.txt`, GT-lod digest-of-digests `4207cf25c14503fc` (one process; the three-process run was not done).

## Mutants of my own (`tools/mut.py`, `mutrun2.sh`; exact literal, occurs once, restored byte for byte; each turned the drive red)

- `shell_stale` (`religion_wash.gd::refresh` never rebuilds on its own key): main 9 failed.
- `weight` (`belief_map.rs::people_shares` drops the people weighting): main 5 failed.
- `remap` (`religion_layer_bridge.rs` custom remap off): custom 6 failed.
The mends of pins have their own mutant in the original failure (the old counts fail).

## Tick boxes (`rules_question_drive`, `rules_card_drive`) and the New world repairs

- `rules_question_drive` desktop dark, phone light, tablet dark: 0 FAIL (29-30 ok lines each); `rules_card_drive` desktop dark, phone dark: 0 FAIL.
- `_nwlook_probe --wleg fit`: tablet 1280x800 UI 150 %, UI 125 %, phone 393x852 at 125 %, desktop 1600x900: pass. `_wflip_probe --leg world`: tablet dark, tablet light, phone: 0 fails.
- **My attack**: tablet 1180x720 at UI 200 % (590x360 units): the New world window is wider than the window (content needs 748, window 590; the Width row's controls lie outside). `LEFT_COL_MIN_W` 360 is the floor of the repair, measured at 150 %. Not new (before the repair it was worse), not data loss, shown as a limit: UI 200 % on a tablet narrower than about 1500 px. The desktop clamps 200 % by `_desktop_max_scale`; the touch form does not. Not mended here (a layout decision: stack the columns below ~750 units).
- UI 175 % is not a scale the app offers (`UI_SCALES` 1, 1.25, 1.5, 2); my first attack at 1.75 ran at 1.0.
- **Owner's case** (`owner_case13.gd`, seed 51203, 12 000 km, whole world, Classic, old project with marks): Ctrl+R asks only for the borders box, ticked: curved province lines (6, none straight), `civ.border_friction 0 -> 0.6` the only parameter moved, the pin and the label kept; again after a reopen with None then only borders: same.

## Rest of the suite

Clippy `--workspace --all-targets` as configured: 1 452 warnings, none on a changed line. `gui_text_words` 3 passed. GT-has: only the 8 known. GT-func: `func_shape.tsv` 542 lines against lane C's 534: nothing removed or changed, eight rows added (the three religion rows' two plus `rules_question`, `regenerate_kept`, `regenerate_unfitted`, each with its noworld and world line). GT-save: io and app routes pass (5 passed). Full `par_test` on the final tree: OK, 7 919 passed, 0 failed, 258 ignored, 92 binaries, 1 doctest passed (`logs/par_final.txt`). The run before the last pin was mended had 1 failed (that pin), all others passed.

## Not run

GT-lod in three processes; a truly one-religion world (unclaimed people keep their own); Center landmasses back to "right" (populate refuses on a world map); a generic undo-ledger op on the layer (only the seeded-villages undo); the religion checks on tablet and phone beyond the layers list and the flip; any device.

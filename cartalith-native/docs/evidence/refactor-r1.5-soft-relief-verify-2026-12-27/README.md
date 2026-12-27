# Independent check of `r1.5-soft-relief` (2026-12-27)

Head `3c77bd274`, base `8cbe0a3d6`. Head rebuilt after `cargo clean -p` of the three changed crates; base built in its own
worktree and target (removed afterwards). Pictures were judged by script, none opened. No product file changed.

**Result: PASS with notes.** The code does what it says. Some statements about it are wrong or missing.

## Wrong or missing statements

1. **"On one very steep map 16 times shows less detail than 4 times"** (Ruling LC item 65). By that measure (median 8 px block
   spread of lightness) it happens at the steepest place of **15 of 15** worlds in Natural Vibrant (12 of 15 before) and 14 of 15
   in Satellite relief (11 of 15 before). Against the 4 times frame magnified over the same ground, 16 times still adds detail in
   29 of 30 and 28 of 30 places, as before. `numbers/zoom.txt`.
2. **The 2D map and exports burn out steep snow, and nothing says so.** The builder mended this in the 3D view only. Seed 90017,
   300 km, Natural Vibrant, steepest place, 64 times: near white **58.7 %** (35.5 % before), wholly white 8 px blocks 29.7 %
   (7.8 %), block spread 0.19 (4.98): the detail there is gone. At 16 times 20.2 % (18.1 %). Satellite relief is hardly affected.
3. **STATUS: the 3D ground "keeps its height (level 7 geometry equal to the earlier one)".** False since `b86d91941`: from level 7
   a 3D tile keeps half of the added relief, where it kept none.
4. **The camera drop is older, but it grew.** Same move, seed 483920, frame 132: **268 m on the base**, 455 m on the head; 1.31
   against 1.60 times the neighbouring frames. The probe's own rule (1.5 times) counts 0 pops on the base and 1 on the head.
5. **3D README, section 2:** the "now" row and the phone's "now" figures are from before `b86d91941`. At the head, light on is
   0.66 / **1.16** / **0.35** / **1.06** (not 1.05, 0.08, 0.96), light off at 64 times 4.1 (not 1.82), phone 0.29 / **1.58** /
   **0.77** / 1.50. Section 3's last figures are right. "Tablet and phone at 64 times 0.8" reads 0.74 and 0.77.
6. Smaller: STATUS "Unchanged: Default ... Tanaka relief" holds for 2D only (every style's 3D view gets the half detail and the
   snow curve). Owner finding F20 (no embossing at deep 3D zoom) is now half undone with no ruling that says so.

## What held

| # | Check | Result |
|---|---|---|
| 1 | Drawing only | Diff reaches render paths only. GT-bench CPU and planet, GT-lod (3 runs), GT-export, GT-info equal the stated values; land hashes equal base and head |
| 2 | Default is variant D | All 14 sheets redrawn with the look untouched are byte-identical to the committed ones |
| 3 | 18 styles | 2 worlds, raster, tiles, export: exactly the 7 named differ, 11 are byte-equal. Base untouched equals head with the four old values (48 images) |
| 4 | Projects and looks | 9 cases made with the base build: untouched takes the new relief, a set value stays (also 3.4), saved look file loads and re-saves byte-identical, `appearance.json` unchanged over make, save, save |
| 5 | Tiles and export | No step at tile edges (boundary ratio median 0.65, max 1.34; before 0.64, 1.32). Screen agrees with export at 4 times as well or better than before |
| 6 | 3D | Summit near white 0.2 / 0.6 / 2.9 %; detail 1.90 / 2.87 / 0.82 (bar 0.63); light errors as claimed; skirts at most 0.00001 of pixels; no pop in the quadtree probe's dolly |
| 7 | Old reds | On the base: phone leg S 0.979 (head 0.964, so worse), tablet leg H 760 px, phone leg K 0.0 MB. The base also fails B6 at 64 times on tablet and phone; the head passes it |
| 9 | Suite log | 7,974 passed, 0 failed, 259 ignored in 111 binaries; head differs from the tested commit only by that log. Not rerun |

## The two changed probe rules

- **"The probe's truth was wrong": fair.** The old re-bake differs from the refreshed one by 2.4 to 2.5 grey levels in the mean
  (44 to 46 % of pixels) and has less contrast. But taking the refresh out again leaves desktop 16 times and top green (1.45 and
  1.41, bars 1.73 and 1.74), so no bar guards the truth itself.
- **Absolute bars:** run on the base with the refreshed truth, the eight values equal `R_ABS_MAX` and `R_ABS_MAX_PHONE` exactly.
- **Phone Satellite within 4.50 L\*: acceptable.** It no longer has to halve (3.94 of 6.84), but 4.50 is the new shader with the old
  look; the base build itself read 5.43 of 11.27.
- **Mutants of my own** (scratch copy): `relight_k` 0.7 turns four absolute bars red (desktop 2.49 and 2.28, phone 2.04 and 2.24);
  `relight_k` 0.6 turns the phone Satellite bar red (4.80).

## Not run

Full suite, any device, the camera move on tablet and phone, the builder's cause statements for legs S, K and H, the relief menu.
`tools/` are the scripts as run from a scratch folder (paths are that folder's); `numbers/probes.txt` holds the probe lines.

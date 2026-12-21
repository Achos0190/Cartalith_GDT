# R2-0 lane D: frame gate (G0-f1) and masks (G0-f2)

Base `c61993f7`, branch `r2-0-lane-d`. Tooling and evidence only: no Rust, `Cargo.toml`, `STATUS.md` or `OUTSTANDING_WORK.md` touched (the
coordinator records the step). No Rust suite was run (nothing Rust changed); the Python gates below are the green. No devices.

## Headline: the plan's mask recipe was measured insufficient, and what shipped departs from it

1. **G0-f2 says "mask = the pixels that differ between two runs". That did not hold.** Built that way and tried on a third run of the
   same cell, the masks left 3 140 px of `exportdialog` and 122 042 px of `factionhub` tablet outside (status-line digits differ run
   to run, a clock digit changes with the hour, text was wider than the span two runs covered), and `declutter` phone and `ctxphone`
   differ in blocks of map that no two runs enumerate.
2. **What shipped instead:** masks from **every available run of the cell, 4 or 5 of them** (R0's one or two, three or four of this
   lane's, and one fresh complete run), the differing pixels grown by **1 px**, and each cluster of them that is at most 24 rows high
   and at least 12 px wide (a line of text) widened to the **frame's whole width**. These three choices are mine, labelled as
   judgements in `_bands`, and are arguments of `mkmask`.
3. **A fresh, complete, unfiltered run (the plan's own command) against masks it was not built from** failed 7 of the 18 cells that have
   masked frames (table below), plus one flaky check line. The masks were then rebuilt including that run, so the final masks are
   in-sample for it; the out-of-sample verdict is `fresh_gate_output_outofsample.txt`. **Those 7 cells, and 2 more that leaked in the leave-one-out, are now INFO cells** (fixes above);
   the comparator prints frame, count and bounding box for each, and `--diff-out` writes the pixels.
4. **11 masks cover more than 5 % of their frame** (flagged below) and so gate little: `lmglyph` (known red) is 73 % and 96 %.
5. Each mask is the union over all frames of its cell: most `factionhub` frames are gated more loosely than their own diffs need.
6. Two of the gate's own defects were found only by that fresh run and fixed before commit: `census.tsv` quotes the run's scratch path
   (now compared as normalised text), and `savereopen`'s only check line (`save/reopen probe: PASS`) was not recognised as one.

## Fixes after the verifier's FIX FIRST verdict (branch `r2-0-lane-d-fix`; evidence in `../lane-d-verify/`)

1. **INFO mode (`INFO_CELLS` in `frame_mode`).** **Rule: a cell is pixel-gated only if its mask had 0 leaks in at least 4 held-out runs**
   (leave-one-out, `masks_tool.py holdout`). The 9 cells that did not are INFO: `ctxphone` phone, `lmglyph` desktop, `declutter` phone and
   tablet, `factionhub` desktop, `llmpanel` desktop, tablet and phone, `exportdialog` phone. For them the comparator computes the masked diff,
   prints `info: N px outside the mask` per frame, writes the `--diff-out` image, and **never fails on pixels**. A missing frame, an empty
   or undecodable file and a size change still fail, and their check lines still gate (as `x4`). Owner direction (Ruling LC item 13,
   2026-12-21): the owner's eye covers what an automated comparison cannot, so **when a step touches the GDScript shell, the INFO diff
   images of these 9 cells go to the owner.** The other 9 masked cells stay pixel-gated (0 leaks in 4 or 5 folds each).
2. **Text tables** (`.tsv`/`.txt`, `civilcensus`'s `census.tsv`): only the three path normalisers, split on tabs, no clock or whitespace
   normaliser (`table_fields`). A changed tooltip ("about 1.0 s" to "9.0 s") and a value moved one tab column now fail.
3. **Failed counts.** A non-zero `N failed` in a summary or product line (`== done: 3 failed ==`, `RESULT: PASS (4 failed, 7 checks)`) is
   fail-class. FAIL lines are compared as a **multiset** (a FAIL printed 4 times instead of once fails: `NEW FAIL LINE x3`).
4. **Product numbers and engine diagnostics.** `fgui2_walk`'s `WALK N command rows` and the bake's `N baked, N skipped, N failed` are OK lines
   with their digits kept. Per cell, the set of engine `ERROR:`/`WARNING:` lines and script backtrace lines (normalised: paths, GDScript line
   numbers, leak counts) is compared: one the reference lacks fails (`NEW ERROR LINE`), one the reference has may vanish. The reference's own
   error lines were measured: across R0's 62 logs they are `read_file ... zip_reader`, `Attempting to make child window exclusive`, ObjectDB
   and RID leak counts at exit, `Failed to load image`, `project_open could not read`, and `Couldn't open directory` (scratch paths, normalised);
   none varies between runs of one cell after normalising. If one leaks later, list it here.
5. **Byte-mode message** says `pixels equal, ENCODING differs` or `PIXELS DIFFER (N px)`; both still fail.
6. **Open follow-up (not done now):** the probes should wait for layout and tiles to settle (`factionhub` desktop's bottom bar row; the
   `declutter` and `ctxphone` map blocks) so those cells can be promoted back to pixel-gated by deleting them from `INFO_CELLS`.

Gates of the fixes: selftest 50 checks, 0 bad (23 new; run against the pre-fix comparator, 13 of them are BAD there, which is
the point: they are the verifier's escapes; the other 10 are controls and the structural INFO checks that hold on both); `--self-pairs` PASS; the plan's unfiltered command on the fresh run, **final masks**: the one real
FAIL (`townpins` phone P1); the same command against the **out-of-sample masks** (built without the fresh run): the same one FAIL, plus
`info:` lines for 7 of the 9 INFO cells (ctxphone, declutter phone and tablet, llmpanel x3, lmglyph; `factionhub` desktop and `exportdialog`
phone did not leak on that run) and 0 failures from the 9 gated cells (`fresh_gate_output_outofsample.txt`); leave-one-out: the leaky set
equals `INFO_CELLS` exactly and all 9 gated cells are 0 in every fold (`holdout_output.txt`).

## What was built

| file | what it is |
|---|---|
| `cartalith-native/tools/frame_gate.py` | the GT-frame comparator: byte, masked, excluded and check-line modes (review 5a items 1 to 4), plus `mkmask` |
| `cartalith-native/tools/run_probe.py` | R0's `baseline_gui/run_probe.py`, copied. **More than "only paths" changed:** `--proj`, `--out-root`, `--scratch` (env `CARTALITH_GUI_PROJ`, `_OUT`, `_SCRATCH`) are new, `--proj` and `--out-root` are **required** (R0's folders as defaults would have let a run overwrite the reference or gate R0 against R0), and the lock owner string is `frame-gate-run-probe-...` instead of `r0-laneP-...` |
| `cartalith-native/tools/frame_gate_selftest.py` | 50 mutants and controls of the comparator, on temp copies of R0 runs |
| `masks/` (24 files) | one 1-bit PNG per probe, form and frame size, plus `INDEX.json` |
| `masks_tool.py`, `gates.py` | building the masks from all runs; the leave-one-out measure; the in-sample gate runs |
| `*_output.txt` | the recorded outputs |
| `runs/logs`, `fresh/logs` | logs and result JSON of this lane's 62 new runs (35 in `runs`, 27 in `fresh`). Their frames (about 270 MB) stay **untracked** in the main checkout under `.../lane-d/runs/frames` and `.../lane-d/fresh/frames`, as R0's do. The coordinator should know the logs were removed from the main checkout's untracked copy so the merge cannot collide (they arrive with this branch) |

Dependencies: Pillow and numpy, already installed (nothing was installed). R0's runner is stdlib-only, but decoding 1080 x 2340 PNGs in
pure Python for a masked compare is too slow. **Masks are PNG, not run-length text:** 1-bit PNG is about 70 KB for all 24, opens in any
viewer (a mask you can look at is one you can distrust), loads with the decoder the comparator needs anyway, and needs no parser of our own.

**Plan commands that do not run as written:** (a) GT-func's `python -I tools/run_probe.py func_shape desktop`: `PROBES` has no `func_shape`
entry (the probe is `_func_shape_probe.tscn`, needs `--out <file> --world <fixture>`); whoever wires GT-func adds it, and it needs a project
copy of a tree that contains lane C's probe, which R0's copy does not. (b) every `run_probe.py` call needs `--out-root` and `--proj`.

## The four modes (code: `frame_mode`, `classify`, `normalise`)

1. **byte**: `viewerframe` (5 frames), `declutter` `*_export_*` (2 per form). A `.png` that does not decode (exportdialog's 5-byte
   `dlg_<form>.png` placeholder) is compared by bytes too; a `.tsv`/`.txt` table (`civilcensus`'s census.tsv) field by field after the path normalisers only.
2. **masked** (INFO for the 9 cells in `INFO_CELLS`: reported, never failed): every other frame, RGBA, zero tolerance outside the mask for that probe, form **and size** (a probe saves crops of other
   sizes: exportdialog 512x320, lmglyph 768x96 and 900x400, so "one per probe and form" is one file per size). A frame whose size has no mask fails.
3. **excluded**: names containing `x4`, every `townpins` phone frame, every `newproj` frame. Counted, not compared.
4. **check lines**, for every cell including red and excluded ones: the set of FAIL-class lines equals the reference's (a new one and a vanished
   one both fail); every reference OK-class line appears at least as often in the run. Normalised, each because two real runs differed by
   exactly it: `NN ms` and `N.N s` numbers, scratch, frames and user-data paths, `llmpanel`'s ephemeral loopback port and `godot.log (N bytes)`,
   the export reply's `"ms": N`, `ctxphone`'s clock-dependent `time_left got= want=`, whitespace, and the digits of summary lines
   (`RESULT FAIL checks=575 fails=6`). **Measured product numbers are kept** (`got=3 want=4`, `bytes: 3627478`, `2154 x 1642`): they are
   the identity. `newworld_sync` is skipped by name (`GATES_NOTHING`) before anything is read, so the unfiltered command does not need its run.

Refuses (non-zero): no cells, a cell with no log, a reference log with no check line, nothing compared, a missing frame, a size mismatch, a
frame whose size has no mask, an empty file, an undecodable run frame, reference and run being the same folder. A frame the run has and the
reference lacks is listed, not failed. A probe in the reference that was not run is a failure, never a silent skip.

## Commands

    python -I tools/run_probe.py declutter desktop --out-root <RUN> --proj <project copy> --scratch C:/cw/<scratch>   # windowed, takes C:/cw/.win_lock
    python -I tools/frame_gate.py --ref <R0 baseline_gui> --run <RUN> --masks <lane-d/masks>                      # the plan's command, unfiltered
    python -I tools/frame_gate.py --ref <R0 baseline_gui> --run <R0 baseline_gui> --masks <lane-d/masks> --self-pairs
    python -I masks_tool.py build   --r0 <R0>/frames --runs <lane-d/runs/frames> --runs <lane-d/fresh/frames> --out masks
    python -I masks_tool.py holdout --r0 <R0>/frames --runs <lane-d/runs/frames> --runs <lane-d/fresh/frames>
    python -I tools/frame_gate_selftest.py --ref <R0 baseline_gui> --masks <lane-d/masks>

The default reference cell is R0's untagged run, or `_a` where that is all there is (`viewerframe`). All runs of this lane used R0's own project
copy `C:/cw/r0gui/godot-project` and DLL (frozen `926d06b9`), one process at a time under the window lock (owner file, released only if ours).

## G0-f1 gates (all HIT)

| gate | result |
|---|---|
| on R0's two runs (`--self-pairs`) | PASS: 9 cells, 49 frames, 1 018 reference check lines (`gates_output.txt`) |
| R0's first run against each of this lane's 35 later runs | PASS in all 35 (in-sample). **Out-of-sample: 7 of 18 masked cells failed before INFO mode** (see the section below) |
| the plan's unfiltered command on the fresh complete run (29 cells: 27 compared plus the 2 skipped `newworld_sync`; **in-sample**, the final masks include that run; the coordinator's "26" differs by one cell, which I could not identify), final masks | 28 of 29 cells PASS (9 of them INFO for pixels); the one FAIL is a real check-line flip in `townpins` phone (`fresh_gate_output.txt`) |
| a one-pixel change outside the mask fails | HIT (`declutter`, `exportdialog`): "1 px differ OUTSIDE the mask" |
| the same change inside the mask passes (control) | HIT |
| a dropped OK line fails | HIT (`declutter`; `townpins` phone, whose frames are excluded) |
| an added FAIL line fails | HIT (`declutter`; a second one on the red `fgui2_walk`) |
| a reference FAIL line vanishing fails | HIT (`exportdialog`) |

### Mutants (`selftest_output.txt`: 50 checks, 0 bad, of which the first 27 are the originals listed here and 23 the fixes' own, listed in the section above; each runs on a temp copy of an R0 run, the restore is deleting the copy)

| mutant | outcome |
|---|---|
| 1 px of a `viewerframe` frame; 1 px of a `declutter` `*_export_*` frame | BYTE MISMATCH |
| 1 px outside the mask (`declutter` fit, `exportdialog` look frame) | OUTSIDE the mask |
| 1 px inside the mask (control) | PASS |
| frame 1 px narrower / missing / zero bytes / truncated PNG | SIZE MISMATCH / MISSING FRAME / empty file / does not decode |
| no `--masks`, or an empty mask folder | NO MASK |
| an `x4` frame altered; every `townpins` phone frame altered (excluded) | PASS |
| an OK line dropped (`declutter`; `townpins` phone) | OK LINE MISSING |
| a number inside an OK line changed (`155 pins` to `156 pins`) | OK LINE MISSING |
| only a wall-clock number changed (control) | PASS |
| a FAIL line added (`declutter`; `fgui2_walk`) | NEW FAIL LINE |
| a reference FAIL line removed (`exportdialog`) | FAIL LINE GONE |
| an empty run root; reference == run | refused |

## G0-f2: runs and masks

R0 had two runs for only 9 cells. Second runs (tag `b`) of the other cells were made on R0's tree, then third runs (`c`) of every cell, fourth
(`d`) of four, and finally one fresh complete run (no tag; every cell but `newworld_sync`): 62 runs, all windowed, all with the same failing
lines as R0's except where noted. Frames of this lane: untracked; masks and logs: committed.

### Mask sizes (`masks/INDEX.json`); `diff px` is the raw union over all pairs of runs; **bold = over 5 % of the frame (weakness); 11 masks**

| probe form size | runs | diff px | masked px | masked % |
|---|---|---|---|---|
| ctxphone phone 1080x2340 | 4 | 234 591 | 387 447 | **15.33 %** |
| declutter desktop 1600x900 | 5 | 238 | 20 800 | 1.44 % |
| declutter tablet 1700x1000 | 4 | 26 931 | 101 716 | **5.98 %** |
| declutter phone 1080x2340 | 5 | 287 973 | 414 924 | **16.42 %** |
| exportdialog desktop 1600x900 | 5 | 1 611 | 77 864 | **5.41 %** |
| exportdialog tablet 1280x800 | 4 | 297 | 17 920 | 1.75 % |
| exportdialog phone 393x852 | 4 | 52 | 602 | 0.18 % |
| exportdialog 512x320 crop (desktop, tablet, phone) | 4 or 5 | 0 | 0 | 0 % |
| factionhub desktop 1600x900 | 4 | 87 272 | 200 551 | **13.93 %** |
| factionhub tablet 1280x800 | 5 | 35 746 | 88 931 | **8.68 %** |
| factionhub phone 1080x2340 | 4 | 783 | 27 000 | 1.07 % |
| fgui2_walk desktop 1600x900 | 4 | 395 | 27 200 | 1.89 % |
| fgui2_walk tablet 1280x800; phone 1024x767 | 4 | 0 | 0 | 0 % |
| llmpanel desktop 1600x900 | 4 | 4 466 | 129 774 | **9.01 %** |
| llmpanel tablet 1280x800 | 4 | 5 004 | 94 720 | **9.25 %** |
| llmpanel phone 393x852 | 4 | 1 321 | 30 261 | **9.04 %** |
| lmglyph desktop 1600x900 | 4 | 571 376 | 1 047 201 | **72.72 %** |
| lmglyph desktop 768x96 | 4 | 61 116 | 70 832 | **96.07 %** |
| lmglyph desktop 900x400 | 4 | 0 | 0 | 0 % |
| townpins desktop 1600x900 | 4 | 237 | 20 800 | 1.44 % |

No mask needed: `viewerframe` and `declutter` export frames (byte), `townpins` phone and `newproj` (excluded), cells with no frames
(`civilcensus`, `pc1roster`, `savereopen`, `vault`, `newworld_sync`).

### Out-of-sample: the fresh complete run against the masks built before it (`fresh_gate_output_outofsample.txt`)

| result | cells |
|---|---|
| PASS (11 of the 18 cells with masked frames) | declutter desktop; exportdialog desktop, tablet, phone; factionhub desktop, tablet, phone; fgui2_walk desktop, tablet, phone; townpins desktop |
| **FAIL (7), now INFO** | `ctxphone` phone (3 082 px outside, a block at y 937..1367); `declutter` phone (13 998) and tablet (26 639, `circles_fit`, a block of map): map that differs run to run; `llmpanel` desktop (70 px per frame, x 115..273), tablet (116) and phone (157): small bits of text or a caret; `lmglyph` (59 616 and 22 407 px): about 16 % of the frame differs between any two runs |
| two defects of the gate itself, fixed | `civilcensus` desktop (`census.tsv` quotes the scratch path), `savereopen` (its check line was not recognised) |
| a real flip, not fixable by a mask | `townpins` phone: `FAIL P1 phone/pins/x4 the drawn pin is the faction colour (1 of 2)` where both R0 runs and run `b` printed `PASS ... (2 of 2)`. The probe's own check line is flaky on that form |

### Leave-one-out on the final masks (`holdout_output.txt`)

For each run, the mask is rebuilt from the others and the number is the pixels of that run that differ from each other run outside it
(zero in every fold means it would have passed an unseen run).

- **0 in every fold (9 cells, pixel-gated):** declutter desktop, exportdialog desktop and tablet, factionhub tablet and phone, fgui2_walk desktop, tablet and phone, townpins desktop.
- **leaks (9 cells, now INFO), so a green tree could fail:** `ctxphone` phone (up to 100 587 px) and `declutter` phone (354 452) and tablet (79 917 in the fresh fold): blocks of map; `factionhub` desktop (up to 325 275): the bottom timeline bar sits at another row in some runs; `lmglyph` (up to 246 069); `llmpanel` desktop, tablet, phone (348 to 4 824 px); `exportdialog` phone (156).
- The cause of the map-block differences is unconfirmed (progressive tile fill is a reading, not a test). Until it is found and those probes wait
  for it, `ctxphone`, `declutter` phone and tablet, `lmglyph` and `llmpanel` are weak gates. Treating some of them like `x4` is a one-line change in
  `frame_mode`, but the excluded list is the approved plan's, so it was not made here.

## Other findings

- `factionhub` frames are named `factionhub_desktop_*.png` on every form (the probe's naming); the folder carries the form.
- After a step that adds a check to a probe, its new OK line is "extra" (not a failure); a step that removes or rewords a check line must re-baseline deliberately.
- R0's `README` states `exportdialog`'s 5 red lines and the runner counts 6 `fails` (the 6th is the `RESULT: FAIL` line); both are the same set.

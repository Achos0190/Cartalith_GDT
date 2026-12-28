# RR-2, dry run of the GUI recording, 2026-12-28

Branch `rr2-dry` from `a27f910a5`, worktree `C:/cw/emb`. Debug library built `-j 3`, sha256
`897a98e319ec94070308dad2eb365441877fe37714143a6168ac93a6fec9b152`; project copy `C:/cw/rr2/copy` (own `config/name`,
125 untracked `*.import` files, two imports); Godot 4.8-stable; this PC, other lanes running. All through the branch's own
`tools/run_probe.py`, `frame_gate.py` unedited. **This is not the reference**: frames and logs stay in
`C:/cw/rr2/{runA,runB}`, out of git. No frame was opened; everything below is from scripts over logs and pixels.

## Result

- **36 cells** (`cells.md`). Pass A ran all of them: **63 minutes of window time**, lock waits not counted. Pass B re-ran the
  26 cells with frames or timed waits (about 54 minutes).
- 33 cells green on pass A. Three printed a `FAIL`-class line: `func_shape` (stale list, mended), `regenflow_shots phone`
  (below), `civilcensus` (not a fault: the gate reads `ok no SCRIPT ERROR ...` as a FAIL, both forms).
- Check lines were the same in A and B for every cell run twice (`newworld_sync` compared line by line, the rest by the gate).
- **As the tools stand the real recording cannot pass**: see "Must change first".

## Where the time goes

| probe | cells | seconds each | note |
|---|---|---|---|
| `regenflow` | 3 | 440 to 505 | too long: one run holds the window lock 8 minutes |
| `regenflow_shots` | 2 | 425 to 660 | too long; the desktop cell repeats `regenflow desktop`'s form and legs, pressed by signal |
| `viewerframe` | 1 | 120 | byte gate, equal in A and B |
| `fgui2_walk` | 3 | 100 | saves a frame only when a window fails: none now |
| every other | 27 | 1 to 80 | `newworld_sync` now takes 32 to 51 s (it was about 600 s on 2026-12-21) |

Fixtures a cell needs, all committed and all reached by `run_probe.py` itself: `func_shape`
(`resave_gate/populated_2026-12-21.ctl`), `ctxphone` (`reference_pack.zip`, laid beside the copy), `regenflow` and
`regenflow_shots` (`--fixtures crates`). No new fixture is needed.

## Red lines

| cell | line | cause | done |
|---|---|---|---|
| `func_shape` | `unclassified #[func]: WorldGen.choose_new_world_rule` | **stale list**: `b67cbadeb` added the function, not its row | row added to `_func_shape_list.txt` (`exclude`: `&mut self`, 2 arguments). Green, 542 shape lines. Mutant: without the row (pass A) it is red |
| `regenflow_shots phone` | `no row is pressable: the 3D view's card leaves no map beside the list` | **real fault**, row in `OUTSTANDING_WORK.md` | not mended. A scratch subclass printed `can_show=true`, 0 rows, then 134 after a second `_refresh_waiting` |
| same | `a click puts a town down, and the list stays` | **this set-up** (2.8 scale): a candidate point lies on the map's floating button, which opens the LAYERS popup, and the popup takes every later tap. A first tap on a fresh map places a town at both scales | not mended |
| same | `premise: another form` (twice) | **this set-up**: at density 2.8125, 1280 x 800 is 455 x 284 dp, still a phone | not mended |
| same | `(320, 568) ... every place on the free map` (twice) | **this set-up**: 320 x 568 px is 114 x 202 dp there; the free map has a negative height | not mended |

The same legs are green on `regenflow phone` (393 x 852). The six lines were identical in A and B. The known reds with rows
(`_ap5`, `_plateframe`, the quadtree probe's legs H and K) are in probes that `PROBES` does not run.

## Masks and INFO cells

**Old masks: rebuild all of them.** With lane D's masks, A against B:
- **fail** (gated cells): `exportdialog desktop` (422 px at x116..295 y580..826), `exportdialog tablet` (77 px at
  y774..775), `factionhub phone` (165,582 px in `dock_faction_card`: two 129-row blocks differ, cause not found);
- **cover nothing**: the three `fgui2_walk` masks (no frames now);
- **missing**: `regenflow` and `regenflow_shots`, five cells that did not exist;
- **far too wide**, so they gate little: `lmglyph` 73 and 96 % of the frame (from these two runs: 7 and 0 %),
  `declutter phone` 16 % (1 %), `ctxphone` 15 % (1 %), `factionhub desktop` 14 % (1.5 %) and tablet 9 % (1.75 %).

Trial masks from A and B (`masks_from_runs.py`) pass A against B on every frame; that is in-sample and proves only that
the chain runs. **INFO cells cannot be decided from two runs** (`INFO_CELLS` needs 4 held-out runs). Expected from the
sizes of the A-B differences: `regenflow_shots` both forms (25 and 15 % of the frame masked), `factionhub phone`,
`llmpanel desktop` and `tablet`, `regenflow phone` likely INFO; `declutter phone` and `tablet`, `exportdialog phone`,
`lmglyph`, `factionhub desktop`, `ctxphone` worth re-measuring for promotion.

## Must change first

Items 1 to 4 are in files the gate-repair lane holds (`frame_gate.py`, `run_probe.py`); nothing there was edited.

1. **`frame_gate.py` compares `regenflow`'s saved projects byte for byte.** The probe writes ten `.ctl` files into
   `--out`; they differ in every run, so all five `regenflow` cells fail. Compare only PNG, `.tsv`, `.txt` and `cards.json`
   (equal in A and B), or compare a `.ctl` member by member.
2. **`newworld_sync` would still gate nothing.** Take it out of `GATES_NOTHING`, and let `_VERDICT` accept a `[tag]`
   prefix: its 133 `[newworld_sync]   OK` lines per form are not counted (only the RESULT line is).
3. **`run_probe.py`, `regenflow_shots`:** pass `--legs ask,waiting,beside,center,fail,old,other,threed` (the legs that
   take frames; this drops the four set-up lines of `form` and `small`), and drop its `desktop` form (saves 7 minutes a
   pass). Splitting `regenflow` into leg groups would end the 8-minute hold of the lock.
4. Small, same file: `classify` should read a line that begins `ok` as OK even when it names `SCRIPT ERROR`.
5. Decide whether the 3D-row fault is mended before the recording; if not, its line is part of the reference.

## For the real recording

`commands.md` (order of commands), `record.sh` (one pass, every cell, a scratch folder per pass: `run_probe.py` empties
`<scratch>/<cell>` before it takes the lock, so two passes must not share one), `masks_from_runs.py`. The gate-repair
lane's `run_probe.py` also records the library's hash and refuses a library older than a source file, so build after the
last checkout. About 65 minutes a pass; three full passes and a fourth for the leaking cells is about four hours of window
time.

## Not run

No device; no Rust test (no Rust changed); `.gd`: only a probe's list changed. The trial masks were not judged on a third
run. Whether `regenflow_shots phone` was ever green before was not looked up.

## The tools, mended after the dry run (2026-12-28, branch `rr2-dry`, on `74e6ea24d`)

- **Saves** (`.ctl`) are compared by GT-save's rule, member by member, and the count is printed. The two dry passes' 50
  saves are equal in every member; only the zip headers' clock differed.
- **`newworld_sync` gates:** `[tag]` lines are read (134 OK lines a form) and no probe is skipped by name.
- **A line that begins `ok` is OK**, whatever it names.
- **Two more causes of a false red, found by running the new probes twice:** a scratch folder deeper than
  `C:/cw/<a>/<b>` made every engine `ERROR:` path "new"; `viewkeep`'s style-change control and nine lines of the 3D
  quadtree probe print readings that differ between two runs of one build (`frame_gate.py::_VOLATILE`; the quadtree's
  `PASS` lines are compared by name, its `FAIL` lines whole).
- `frame_gate_selftest.py`: 90 cases, 0 bad; 16 bad on the gate as it was. Mutants: a member change not seen (2 bad), a
  save with no member accepted (1), the `[tag]` prefix dropped (4), the `ok` rule dropped (2), the scratch rule dropped
  (1), the varying readings not replaced (2).
- **`regenflow_shots`:** desktop dropped; the phone runs the eight legs that take frames; the town is no longer put down
  under a floating button. 153 s, 169 checks, 1 red (the 3D rows, mended in the next commit).
- **Added:** `plateframe` (desktop, phone), `packclip`, `viewkeep`, `view3d_quadtree` (desktop). 24 to 51 s each, the
  quadtree 190 s. All green twice; pass against pass under masks from the same two runs: 0 cells failed.

## The 3D rows on the phone, mended (the second commit)

The cause was timing, not room: `right_dock.gd` asked whether a row could be pressed when 3D was switched on, before the
3D view's card had been laid out, and nothing asked again. `view3d.gd` now says when the card is laid out or moved
(`card_rect_changed`) and the dock reads the list again. `regenflow_shots phone`: 169 checks and 1 red before, 180 and 0
after. The 3D leg alone on desktop, tablet and phone 393 x 852: the same lines before and after (20, 22 and 5 checks).
Mutant: without the card's connection in `view3d.gd`, the run is red on the same line as before.

## Plan for the recording (on the merged tree)

- **Two full passes, no cell left out:** 40 cells, about 54 minutes of window time a pass, so about 108 minutes.
  `regenflow` is 24 of the 54 and holds the window lock 8 minutes a cell.
- **A control pass C of the quick cells with screenshots** (15 cells, about 8 minutes; `commands.md`), about 116 in all.
  `regenflow`, `regenflow_shots phone`, `factionhub`, `view3d_quadtree`, `viewerframe` and `newproj` keep masks from two
  runs (or need none); they stay gated, and a red there later is settled by running that cell again. A cell is proved for
  pixel gating only by 4 held-out runs (`INFO_CELLS`); this plan does not prove that for any cell.
- **The dry passes as extra mask runs, only where the picture is the same:** for each cell, gate the dry run against pass
  A under masks made from A and B; add the dry run's folder to that cell's masks only if it passes. The merged tree has
  three GUI changes since the dry passes, so some cells will not.
- **If two hours must be cut:** the only second pass that adds no pixel evidence is that of the cells without
  screenshots (`savereopen`, `func_shape`, `civilcensus`, `vault`, `pc1roster`, `fgui2_walk`, `newworld_sync`,
  `viewkeep`), about 10 minutes. It is kept in the plan: it is what proves their check lines are stable.

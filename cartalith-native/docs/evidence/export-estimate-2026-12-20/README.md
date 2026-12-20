# Export file-size estimate on small grids (2026-12-20)

OUTSTANDING "Export estimate `file_bytes` model ~2x low on 384-cell grids". Written file against
`export_image_estimate`, from `_exportestimate_probe.gd` (headless, debug DLL built from this tree's parent commit for the
*old* estimate column, scratch APPDATA, Godot 4.8).

## What was measured

`godot --headless --path . _exportestimate_probe.tscn -- --widths 2048,4096` (`m1.txt`), `--widths 8192` (`m2.txt`),
`--widths 16384 --grids 384,2048 --seeds 20260906` (`m3.txt`), `--seeds 20260906 --opts-json
'{"style":{"tunables":{"border_width_frac":0.0}}}'` (frame off, `m4.txt`), `--grids 384 --seeds 20260906 --widths 32768
--fmts png` (`m5.txt`), and `--fmts jpeg --q 50|95 --grids 384,2048 --seeds 20260906` (`m6_q50.txt`, `m6_q95.txt`).
Grids 384 x 288, 1024 x 656 and 2048 x 1311, world 1200 km, seeds 20260906 / 7 / 991733, default look, PNG and JPEG q90.
The `est` column in every `ROW` is the **old** model's (the DLL these ran on); `file` is the bytes on disk. `fit2.py` is
the least-squares fit (needs numpy): `python -I fit2.py m1.txt m2.txt m3.txt m4.txt` (it reads the `ROW` lines; the
files here are the grep'd lines, which is all it reads).

## What the old model missed

The old model was a power law in `width / grid width` ("the picture's information is bounded by the grid"). **The
written size barely depends on the grid.** At 2048 px a 384-cell grid writes 3.0 - 3.5 MB and a 2048-cell grid 3.1 - 3.5 MB; at
4096 px 11.1 - 13.6 MB against 10.9 - 12.6 MB. Per pixel a 384-cell file is 0.80 - 0.87 of a 2048-cell one. So the old
variable made small grids 2 - 4x too low at their widths. Separately, the old fit had drifted with the renderer even at 2048
cells: 8192 px wrote 28.1 MB in 2026-09, 39 - 48 MB now (-29 % median at 8192, -41 % at 16384). Which part of the renderer
(per-pixel terrain detail, hillshade, grain) carries the bytes was **not isolated by ablation**; the measured claim is the
grid independence, not the mechanism.

## The refit

Both formats: bytes/px = A x (w / 2048)^-B x (gw / 2048)^C over the written file's width `w` (map plus frame), least
squares on `ln` over 29 framed files per format (35 with the unframed six):

| | A | B | C | rounded to | residual range, framed | unframed |
|---|---|---|---|---|---|---|
| PNG | 1.1374 | 0.1620 | 0.1055 | 1.137 / 0.162 / 0.11 | -17.8 .. +10.7 % | -4.0 .. +6.2 % |
| JPEG q90 | 0.2006 | 0.1187 | 0.1003 | 0.201 / 0.119 / 0.10 | -20.5 .. +16.7 % | -2.1 .. +17.7 % |

A two-variable fit (no grid term) left PNG at -20.9 .. +23.1 % and JPEG at -23.7 .. +29.4 %, outside the bar for JPEG: the
small grid term is needed. **Held out** (not in the fit): PNG 32 768 px on the 384-cell grid wrote 532.1 MB against a model of
542.6 MB (+2.0 %); JPEG q50 and q95 at 384 and 2048 cells, 2048 and 4096 px: -8.4 % .. +23.4 % (the quality table of 2026-10
holds; the +23.4 % is q50 at 4096 px on 2048 cells, where the q90 model is itself +17.7 %). **Not re-measured**: JPEG 32K
(still flagged `file_bytes_extrapolated`), PNG at 32K on a larger grid, grids past 2048.

## Table: written files and the estimate, before and after

Written = three worlds in seed order 7 / 991733 / 20260906 where there are three (`m1`-`m3`, `m5`). Old err is the median over the worlds.

| format | grid | width | written, 3 worlds (MB) | old estimate (MB) | old err (median) | new estimate (MB) | new err (min .. max) |
|---|---|---|---|---|---|---|---|
| PNG | 384 | 2048 | 3.45 / 3.00 / 3.14 | 1.89 | -40 % | 3.32 | -4 .. +11 % |
| PNG | 384 | 4096 | 13.65 / 11.07 / 11.62 | 5.45 | -53 % | 11.87 | -13 .. +7 % |
| PNG | 384 | 8192 | 50.59 / 39.15 / 41.27 | 15.75 | -62 % | 42.45 | -16 .. +8 % |
| PNG | 384 | 16384 | 146.82 | 45.49 | -69 % | 151.77 | +3 .. +3 % |
| PNG | 384 | 32768 | 532.13 | 131.37 | -75 % | 542.58 | +2 .. +2 % |
| PNG | 1024 | 2048 | 3.42 / 2.97 / 3.07 | 2.47 | -20 % | 3.03 | -11 .. +2 % |
| PNG | 1024 | 4096 | 12.19 / 10.28 / 10.39 | 7.12 | -31 % | 10.81 | -11 .. +5 % |
| PNG | 1024 | 8192 | 47.01 / 37.56 / 37.32 | 20.56 | -45 % | 38.65 | -18 .. +4 % |
| PNG | 2048 | 2048 | 3.54 / 3.12 / 3.21 | 3.41 | +6 % | 3.26 | -8 .. +5 % |
| PNG | 2048 | 4096 | 12.56 / 10.87 / 10.86 | 9.85 | -9 % | 11.65 | -7 .. +7 % |
| PNG | 2048 | 8192 | 48.47 / 39.93 / 39.16 | 28.46 | -29 % | 41.69 | -14 .. +6 % |
| PNG | 2048 | 16384 | 138.43 | 82.18 | -41 % | 148.99 | +8 .. +8 % |
| JPEG | 384 | 2048 | 0.63 / 0.52 / 0.56 | 0.32 | -43 % | 0.60 | -5 .. +16 % |
| JPEG | 384 | 4096 | 2.48 / 1.98 / 2.14 | 0.90 | -58 % | 2.20 | -11 .. +11 % |
| JPEG | 384 | 8192 | 9.70 / 7.91 / 8.34 | 2.51 | -70 % | 8.12 | -16 .. +3 % |
| JPEG | 384 | 16384 | 31.41 | 6.99 | -78 % | 29.90 | -5 .. -5 % |
| JPEG | 1024 | 2048 | 0.68 / 0.55 / 0.59 | 0.44 | -25 % | 0.54 | -20 .. -2 % |
| JPEG | 1024 | 4096 | 2.11 / 1.74 / 1.81 | 1.24 | -32 % | 1.98 | -6 .. +14 % |
| JPEG | 1024 | 8192 | 8.61 / 7.22 / 7.14 | 3.45 | -52 % | 7.31 | -15 .. +2 % |
| JPEG | 2048 | 2048 | 0.71 / 0.58 / 0.62 | 0.64 | +3 % | 0.58 | -19 .. -0 % |
| JPEG | 2048 | 4096 | 2.19 / 1.82 / 1.88 | 1.77 | -6 % | 2.12 | -3 .. +17 % |
| JPEG | 2048 | 8192 | 8.82 / 7.45 / 7.32 | 4.94 | -34 % | 7.83 | -11 .. +7 % |
| JPEG | 2048 | 16384 | 28.06 | 13.78 | -51 % | 28.84 | +3 .. +3 % |


At 2048 cells and 2048 px the old estimate was +6 % (PNG); at 4096 px -9 %. Within the bar the owner set (+-25 %) on grids 384,
1024 and 2048 at widths 2048 and 4096, PNG and JPEG q90: the new model's worst is -20 % (JPEG, 1024 cells, 2048 px) and +17 %.

## The pin (part 2)

`MapOverlay._plate_scissor_rect` = `_plate_clip_rect` plus a pin-head allowance at the top only (1.25 x the metropolis tier's pin height,
`PLATE_PIN_ALLOWANCE_K`); names stay inside the plate itself through `_into_plate`. `_plateframe_probe.gd` check 10 picks the drawn pin
whose head rises highest (`_settlement_pin_geom`, read after the view settles: a zoom's new pin layout replaces the old one in the
background), requires it to rise past the plate's top edge (control) and the overlay's ink to fill >90 % of a strip down the head's
centre line above the plate edge. Runs (scratch APPDATA, DLL from this tree; seed 483920, 384 x 288):

| run | result |
|---|---|
| desktop `--vp 1600x1000` | PASS, 40 checks; head rises 13.9 local px (7.5 fb px); strip 12 of 12 px ink |
| phone `--vp 1080x2340 --force-touch --density 2.8125` | 39 checks, 1 red: check 9's control (0 labels slid), pre-existing; head rises 89 local px (48 fb px); strip 473 of 473 px ink |
| desktop, `PLATE_PIN_ALLOWANCE_K := 0.0` | check 10 red: 0 of 12 px ink |
| phone, `PLATE_PIN_ALLOWANCE_K := 0.0` | check 10 red: 0 of 473 px ink (check 9's control reads 0 with and without the allowance) |

Check 7's outside-ink measure starts at the scissor's top edge (the allowance), so it still reads 0 on the other three sides.

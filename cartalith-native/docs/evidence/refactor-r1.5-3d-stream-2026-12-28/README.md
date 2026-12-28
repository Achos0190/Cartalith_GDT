# Thin streams missing in the 3D view (2026-12-28)

Branch `r1.5-3d-stream`. Shader only (`shell/view3d_quadtree.gdshader`) and the quadtree probe: no Rust, no world, no
saved file and no 2D pixel moves, so no gate was rerun. Windows desktop, windowed, scratch APPDATA, frames judged by script.

## Cause

Seed 483920, x4, near the highest summit. All 143 water-blue pixels the 2D crop had and the 3D crop lacked (desktop, the
4.09 x pair) were drawn by 3D at **level 4**, inside nodes of **level 5** (debug mode 2). Checked and ruled out:

- **The tile's own colour**: the 2D tile and the 3D drape at level 5 have the same river coverage, pixel for pixel
  (`rgba` alpha, 6 tiles), and both hold the stream. 3D's smaller added relief (F20) does not move a river.
- **The node chosen**: every drawn node was level 5.
- **A tile border, the water pass, the surface hiding it**: the view is top down, the missing pixels follow the level.

So it was the **level chosen per pixel**. 3D draws level `round(L)` at each pixel. 2D draws one level for the whole view,
`round(lam)` without the importance boost (4 here), plus finer tiles where the boost is high, and **each tile's rivers
show at full strength wherever that tile lies**, whatever its weight (`lod_tile.gdshader`, `k = mix(w, 1, 1 - alpha)`).
The thinnest streams are in the finer tile only (where the pixel drew level 4, neither coarser tile held them), so 3D broke
them where `L` fell under 4.5.

The 130-pixel "line" of the report is these pieces: many short ones, not one.

## Mend

Where the pixel's level is coarser than the node's, the node's own tile's river coverage is added (colour times
`1 - alpha`); its ground is not. Not by design: nothing asked for the two views to differ here.

## How common (12 places: 4 first-order streams each of seeds 483920, 9701, 24601; desktop; `logs/census.txt`)

| Zoom | missing in 3D, before | after | places over 20 px, before / after | 3D only, before / after |
|---|---|---|---|---|
| 4 | 1 465 px | 25 | 10 / 0 | 2 / 1 128 |
| 16 | 1 929 px | 192 | 7 / 2 | 1 / 757 |
| 64 | 13 px | 13 | 0 / 0 | 0 / 0 |

- **Left at 16** (150 px at one place of seed 9701, 27 px at one of 24601): at the first, 2D lays a level-7 tile from
  `L` 6.25 (its prefetch) while 3D splits the node only at 6.5 (node bound 6.40). Splitting earlier would draw more
  tiles; not done, frame time not measured. The second was not looked at.
- **3D only** now: thin streams 3D draws where 2D laid no finer tile. In one place read through (seed 9701, x4) 3D had
  level-5 nodes where 2D had not listed the level-5 tile. Showing them only where 2D's rule would (mode 1 of the census:
  a flag per node) gave 748 and 757 px for the same missing counts, so the simpler rule was kept.

## Check and runs (`logs/probes.txt`)

`_view3d_quadtree_probe.gd` leg B, "the 2D map's water, thin streams included, is in 3D" (x4 and x16; a 2D pixel with
blue over red by 0.1 needs one within 2 px in 3D; at most 40 may lack it):

| Form | with the mend | mutant `if (m > 0)` to `if (m > 8)` | whole probe with the mend |
|---|---|---|---|
| desktop 1600x900 | 1 and 0 px | 158 px, red | 74 of 74 |
| tablet 1700x1000 | 0 px at x4 | red | 72 of 73: leg H, 759 px (old) |
| phone 1080x2340 | 1 px at x4 | red | 72 of 73: leg K, 0.0 MB (old) |

Light probe (`_view3d_light_probe.gd --full`, desktop, with the mend): 115 of 115.

Not run: the light probe on tablet and phone, the basic-tier terrain probe (its shader is another file), any Rust test or gate
(no Rust changed), a device. Frame time, desktop, static / orbiting / zooming, median 3.2 / 5.9 / 5.5 ms with the mend
(3.4 / 5.9 / 5.5 recorded before it, another run; no run of before and after side by side).

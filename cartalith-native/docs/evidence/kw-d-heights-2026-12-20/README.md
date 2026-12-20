# Ruling KW (d): belt-world heights under CB-9 (2026-12-20)

**Finding: no remap change is needed for CB-9.** With `tect.belt_causal` on, levelling runs at the substrate's `level_land` call (no protection, `refit_free = false`) and the old call is skipped, so `hypsometry_kq` never acts on a CB-9 world (`ki/earth/cb9` and `kq/earth/cb9` are identical on 42, 1, 300125). The 1.12-1.68 km lift KW (d) named exists only with the causal belts off.

Harness: `peak_refit_harness.rs` `measure_frozen_ki`, new arm `cb9` (`belt_causal` + `belt_sheets` + `belt_rock`, folds on). 384-cell grid, `params::defaults`, Earth-like. Raw rows: `before_*.txt`, `ki_cb9.txt`. Belts-off rows reproduce the KQ (d) evidence exactly (42: 1 118 m, 128 lakes; 31337: 673 of 1 777; 12: 402 of 636).

Median land m / frozen % of land / lake cells:

| seed, km | off (no remap) | kq, belts off (ships today) | off + cb9 | kq + cb9 (CB-9 ships) |
|---|---|---|---|---|
| 42, 3 200 | 1 224 / 29.74 / 129 | 1 118 / 29.17 / 128 | 1 041 / 18.03 / 118 | 594 / 16.12 / 75 |
| 1, 3 200 | 2 066 / 36.92 / 18 | 1 617 / 36.35 / 15 | 1 889 / 25.94 / 37 | 900 / 19.31 / 27 |
| 300125, 3 200 | 1 929 / 34.92 / 774 | 1 680 / 34.48 / 754 | 1 770 / 22.64 / 820 | 843 / 15.85 / 671 |
| 31337, 3 200 | 1 614 / 50.35 / 1 777 | 721 / 35.22 / 673 | 1 297 / 40.13 / 2 733 | 711 / 22.35 / 1 786 |
| 12, 3 200 | 1 048 / 40.30 / 636 | 569 / 37.21 / 402 | 729 / 29.27 / 662 | 497 / 26.82 / 602 |
| 4242, 800 | 820 / 8.34 / 177 | 497 / 8.25 / 78 | 899 / 4.78 / 65 | 440 / 3.50 / 49 |
| 4242, 1 600 | 1 360 / 8.01 / 501 | 656 / 7.93 / 455 | 1 965 / 6.65 / 159 | 762 / 1.01 / 145 |
| 71077345, 800 | 1 048 / 18.44 / 445 | 566 / 16.61 / 449 | 1 450 / 21.83 / 0 | 905 / 14.15 / 1 |
| 71077345, 1 600 | 1 212 / 22.42 / 0 | 619 / 18.20 / 0 | 1 452 / 21.23 / 1 | 871 / 11.58 / 0 |

Open for CB-9 (owner): (1) every CB-9 median is inside KM O2's 224-1 006 m, but the substrate remap (no protection, (f4)'s path) keeps only part of the lakes (42: 75 of 118; 1: 27 of 37; 300125: 671 of 820; 31337: 1 786 of 2 733; 12: 602 of 662); (2) (f2) needs no median fix under CB-9 (31337 711 m, frozen 22.4 %, inside Ruling KI); (3) the belts themselves: 71077345 at 800 km goes from 445 lake cells to 0-1, and 4242 at 1 600 km from 7.9 % frozen land to 1.0 %.

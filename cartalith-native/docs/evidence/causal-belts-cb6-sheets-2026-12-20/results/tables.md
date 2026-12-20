# Tables (`sheets.py tab`), 2026-12-20

CB-R2 by `hk.py` on drained surfaces after CB-8's candidate (`grow+K=2+D=0.5+keep=1`). Bare = folded share under 0.5.

## results/r1.jsonl

| world | surface | arm | bare flank: candidate -> sheets (transverse outlets), * over 1.86 | folded flanks over 1.86 after |
|---|---|---|---|---|
| region1600_s71077345 | new+wide+wob=15+stiff=40 | off | 0- 0.25 (4) -> 0.25 (4); 1+ 2.41* (6) -> 2.41* (6) | none |
| region1600_s71077345 | new+wide+wob=15+stiff=40 | sh=110+in=0.5 | 0- 0.25 (4) -> 0.25 (4); 1+ 2.41* (6) -> 2.41* (6) | none |
| region1600_s71077345 | new+wide+wob=15+stiff=40 | sh=110 | 0- 0.25 (4) -> 0.25 (4); 1+ 2.41* (6) -> 2.41* (6) | none |
| region3200_s12345 | new+wide+wob=15+stiff=40 | sh=110+in=0.5 | 0+ 1.04 (5) -> 1.04 (5); 2+ 2.47* (12) -> 2.19* (12) | none |
| region3200_s12345 | new+wide+wob=15+stiff=40 | sh=110 | 0+ 1.04 (5) -> 1.04 (5); 2+ 2.47* (12) -> 2.2* (12) | none |
| region3200_s31337 | new+wide+wob=15+stiff=40 | sh=110+in=0.5 | 0+ 2.15* (6) -> 1.58 (5) | none |
| region3200_s31337 | new+wide+wob=15+stiff=40 | sh=110 | 0+ 2.15* (6) -> 2.15* (6) | none |
| region800_s71077345 | new+wide+wob=15+stiff=40 | sh=110+in=0.5 | 0- 2.0* (10) -> 1.38 (7) | none |
| region800_s71077345 | new+wide+wob=15+stiff=40 | sh=110 | 0- 2.0* (10) -> 2.0* (10) | none |

Bare flanks over 1.86 / read: candidate 9 / 14, with the sheets 7 / 14 (pairs above, each counted once per line).

| world | surface | arm | sheet cells | sheets | sheet m p50 / p90 | coherence on sheets | B13a | B13b |
|---|---|---|---|---|---|---|---|---|
| region1600_s71077345 | new+wide+wob=15+stiff=40 | off@grow+K=2+D=0.5+keep=1 | 0 | 0 | None | None | 0.0 | 0.0 |
| region1600_s71077345 | new+wide+wob=15+stiff=40 | sh=110+in=0.5@grow+K=2+D=0.5+keep=1 | 126332 | 48 | [0, 177] | 0.54 | 0.0 | 0.0 |
| region1600_s71077345 | new+wide+wob=15+stiff=40 | sh=110@grow+K=2+D=0.5+keep=1 | 64304 | 28 | [0, 127] | 0.45 | 0.0 | 0.0 |
| region3200_s12345 | new+wide+wob=15+stiff=40 | sh=110+in=0.5@grow+K=2+D=0.5+keep=1 | 23704 | 63 | [0, 79] | 0.3 | 0.0 | 0.0 |
| region3200_s12345 | new+wide+wob=15+stiff=40 | sh=110@grow+K=2+D=0.5+keep=1 | 22318 | 59 | [0, 78] | 0.29 | 0.0 | 0.0 |
| region3200_s31337 | new+wide+wob=15+stiff=40 | sh=110+in=0.5@grow+K=2+D=0.5+keep=1 | 44603 | 75 | [3, 406] | 0.28 | 0.0 | 0.0 |
| region3200_s31337 | new+wide+wob=15+stiff=40 | sh=110@grow+K=2+D=0.5+keep=1 | 22396 | 39 | [0, 397] | 0.24 | 0.0 | 0.0 |
| region800_s71077345 | new+wide+wob=15+stiff=40 | sh=110+in=0.5@grow+K=2+D=0.5+keep=1 | 115004 | 11 | [7, 176] | 0.44 | 0.0 | -0.0 |
| region800_s71077345 | new+wide+wob=15+stiff=40 | sh=110@grow+K=2+D=0.5+keep=1 | 76762 | 10 | [7, 141] | 0.48 | 0.0 | -0.0 |

## results/main.jsonl

| world | surface | arm | bare flank: candidate -> sheets (transverse outlets), * over 1.86 | folded flanks over 1.86 after |
|---|---|---|---|---|
| region1600_s12345 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1 | - | 0+ 2.36* (4) |
| region1600_s31337 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1 | 0+ 1.16 (9) -> 1.16 (9); 1+ 1.58 (3) -> -; 2- 0.24 (3) -> 0.24 (3) | none |
| region1600_s483920 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1 | 0+ 1.15 (5) -> 1.15 (5) | none |
| region1600_s483920 | new+wide+wob=15+stiff=40_1 | sh=110+in=0.5+long=1 | 0+ 1.15 (5) -> 2.99* (4) | none |
| region1600_s483920 | none | sh=110+in=0.5+long=1 | 0+ 1.15 (5) -> 1.15 (5) | none |
| region1600_s71077345 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1 | 0- 0.25 (4) -> 0.25 (4); 1+ 2.41* (6) -> 2.41* (6) | none |
| region1600_s71077345 | new+wide+wob=15+stiff=40_1 | sh=110+in=0.5+long=1 | 0- 0.27 (4) -> 0.36 (5); 1+ 2.41* (6) -> 2.26* (6) | none |
| region1600_s71077345 | none | sh=110+in=0.5+long=1 | 0- 0.53 (7) -> 0.53 (7); 1+ 2.41* (6) -> 2.41* (6) | none |
| region3200_s12345 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1 | 0+ 1.04 (5) -> 1.04 (5); 2+ 2.47* (12) -> 2.46* (12) | none |
| region3200_s31337 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1 | 0+ 2.15* (6) -> 1.17 (4) | none |
| region3200_s4242 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1 | - | none |
| region3200_s483920 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1 | 0+ 0.83 (21) -> 0.56 (16) | none |
| region3200_s483920 | new+wide+wob=15+stiff=40_1 | sh=110+in=0.5+long=1 | 0+ 0.81 (21) -> 0.68 (19) | none |
| region3200_s483920 | none | sh=110+in=0.5+long=1 | 0+ 0.77 (20) -> 0.66 (17) | none |
| region3200_s71077345 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1 | 0- 0.37 (4) -> -; 1+ 0.49 (4) -> 1.54 (3) | none |
| region3200_s71077345 | new+wide+wob=15+stiff=40_1 | sh=110+in=0.5+long=1 | 0- 0.37 (4) -> 0.2 (3); 1+ 0.49 (4) -> 0.49 (4) | none |
| region3200_s71077345 | none | sh=110+in=0.5+long=1 | 0- 0.29 (3) -> 0.26 (3); 1+ 0.49 (4) -> 1.54 (3) | 2- 2.02* (8) |
| region800_s12345 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1 | - | none |
| region800_s31337 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1 | 0+ 0.65 (5) -> 0.74 (6) | none |
| region800_s4242 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1 | - | none |
| region800_s483920 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1 | 0+ 0.61 (4) -> - | none |
| region800_s483920 | new+wide+wob=15+stiff=40_1 | sh=110+in=0.5+long=1 | 0+ 0.61 (4) -> - | none |
| region800_s483920 | none | sh=110+in=0.5+long=1 | 0+ 0.61 (4) -> - | none |
| region800_s71077345 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1 | 0- 2.0* (10) -> 1.64 (8) | none |
| region800_s71077345 | new+wide+wob=15+stiff=40_1 | sh=110+in=0.5+long=1 | 0- 2.01* (8) -> 1.64 (7) | none |
| region800_s71077345 | none | sh=110+in=0.5+long=1 | 0- 2.0* (10) -> 1.64 (8) | none |

Bare flanks over 1.86 / read: candidate 8 / 31, with the sheets 5 / 26 (pairs above, each counted once per line).

| world | surface | arm | sheet cells | sheets | sheet m p50 / p90 | coherence on sheets | B13a | B13b |
|---|---|---|---|---|---|---|---|---|
| region1600_s71077345 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 126332 | 42 | [1, 180] | 0.52 | 0.0 | 0.0 |
| region3200_s12345 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 23704 | 60 | [0, 82] | 0.31 | 0.0 | 0.0 |
| region3200_s31337 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 44603 | 62 | [5, 440] | 0.31 | 0.0 | 0.0 |
| region800_s71077345 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 115004 | 12 | [10, 183] | 0.42 | 0.0 | -0.0 |
| region1600_s12345 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 19333 | 8 | [0, 13] | 0.24 | 0.0 | -0.0 |
| region1600_s31337 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 88485 | 27 | [2, 148] | 0.45 | 0.0 | 0.0 |
| region1600_s483920 | new+wide+wob=15+stiff=40_1 | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 109390 | 44 | [3, 158] | 0.42 | 0.0 | -0.0 |
| region1600_s483920 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 109390 | 41 | [1, 147] | 0.42 | 0.0 | -0.0 |
| region1600_s483920 | none | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 109390 | 41 | [1, 147] | 0.42 | 0.0 | -0.0 |
| region1600_s71077345 | new+wide+wob=15+stiff=40_1 | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 126332 | 37 | [2, 189] | 0.43 | 0.0 | 0.0 |
| region1600_s71077345 | none | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 126332 | 42 | [1, 180] | 0.52 | 0.0 | 0.0 |
| region3200_s4242 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 0 | 0 | None | None | 0.0 | 0.0 |
| region3200_s483920 | new+wide+wob=15+stiff=40_1 | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 70535 | 118 | [4, 438] | 0.27 | 0.0 | 0.0 |
| region3200_s483920 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 70535 | 114 | [9, 453] | 0.31 | 0.0 | 0.0 |
| region3200_s483920 | none | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 70535 | 114 | [9, 453] | 0.31 | 0.0 | 0.0 |
| region3200_s71077345 | new+wide+wob=15+stiff=40_1 | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 68496 | 94 | [5, 457] | 0.35 | 0.0 | 0.0 |
| region3200_s71077345 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 68496 | 93 | [3, 450] | 0.31 | 0.0 | 0.0 |
| region3200_s71077345 | none | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 68496 | 93 | [3, 450] | 0.3 | 0.0 | 0.0 |
| region800_s12345 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 0 | 0 | None | None | 0.0 | 0.0 |
| region800_s31337 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 73800 | 9 | [3, 133] | 0.75 | 0.0 | -0.0 |
| region800_s4242 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 0 | 0 | None | None | 0.0 | 0.0 |
| region800_s483920 | new+wide+wob=15+stiff=40_1 | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 213126 | 24 | [1, 154] | 0.69 | 0.0 | 0.0 |
| region800_s483920 | new+wide+wob=15+stiff=40 | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 213126 | 27 | [0, 136] | 0.68 | 0.0 | 0.0 |
| region800_s483920 | none | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 213126 | 27 | [0, 136] | 0.68 | 0.0 | 0.0 |
| region800_s71077345 | new+wide+wob=15+stiff=40_1 | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 115004 | 14 | [4, 178] | 0.46 | 0.0 | -0.0 |
| region800_s71077345 | none | sh=110+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 115004 | 12 | [10, 183] | 0.43 | 0.0 | -0.0 |

## results/sens.jsonl

| world | surface | arm | bare flank: candidate -> sheets (transverse outlets), * over 1.86 | folded flanks over 1.86 after |
|---|---|---|---|---|
| region1600_s31337 | new+wide+wob=15+stiff=40 | sh=130+in=0.5+long=1 | 0+ 1.16 (9) -> 1.16 (9); 1+ 1.58 (3) -> 1.58 (3); 2- 0.24 (3) -> 0.24 (3) | none |
| region1600_s31337 | new+wide+wob=15+stiff=40 | sh=90+in=0.5+long=1 | 0+ 1.16 (9) -> 1.16 (9); 1+ 1.58 (3) -> 1.58 (3); 2- 0.24 (3) -> 0.24 (3) | none |
| region1600_s483920 | new+wide+wob=15+stiff=40 | sh=130+in=0.5+long=1 | 0+ 1.15 (5) -> 1.15 (5) | none |
| region1600_s483920 | new+wide+wob=15+stiff=40 | sh=90+in=0.5+long=1 | 0+ 1.15 (5) -> 0.66 (3) | none |
| region1600_s71077345 | new+wide+wob=15+stiff=40 | sh=130+in=0.5+long=1 | 0- 0.25 (4) -> 0.36 (5); 1+ 2.41* (6) -> 2.41* (6) | none |
| region1600_s71077345 | new+wide+wob=15+stiff=40 | sh=90+in=0.5+long=1 | 0- 0.25 (4) -> 0.25 (4); 1+ 2.41* (6) -> 1.94* (5) | none |
| region3200_s12345 | new+wide+wob=15+stiff=40 | sh=130+in=0.5+long=1 | 0+ 1.04 (5) -> 1.04 (5); 2+ 2.47* (12) -> 2.46* (12) | none |
| region3200_s12345 | new+wide+wob=15+stiff=40 | sh=90+in=0.5+long=1 | 0+ 1.04 (5) -> 1.04 (5); 2+ 2.47* (12) -> 2.46* (12) | none |
| region3200_s31337 | new+wide+wob=15+stiff=40 | sh=130+in=0.5+long=1 | 0+ 2.15* (6) -> 1.66 (5) | none |
| region3200_s31337 | new+wide+wob=15+stiff=40 | sh=90+in=0.5+long=1 | 0+ 2.15* (6) -> 1.16 (4) | none |
| region3200_s483920 | new+wide+wob=15+stiff=40 | sh=130+in=0.5+long=1 | 0+ 0.83 (21) -> 0.55 (16) | none |
| region3200_s483920 | new+wide+wob=15+stiff=40 | sh=90+in=0.5+long=1 | 0+ 0.83 (21) -> 0.48 (16) | none |
| region3200_s71077345 | new+wide+wob=15+stiff=40 | sh=130+in=0.5+long=1 | 0- 0.37 (4) -> 0.21 (3); 1+ 0.49 (4) -> 1.54 (3) | none |
| region3200_s71077345 | new+wide+wob=15+stiff=40 | sh=90+in=0.5+long=1 | 0- 0.37 (4) -> -; 1+ 0.49 (4) -> 1.54 (3) | none |
| region800_s12345 | new+wide+wob=15+stiff=40 | sh=130+in=0.5+long=1 | - | none |
| region800_s12345 | new+wide+wob=15+stiff=40 | sh=90+in=0.5+long=1 | - | none |
| region800_s31337 | new+wide+wob=15+stiff=40 | sh=130+in=0.5+long=1 | 0+ 0.65 (5) -> 0.74 (6) | none |
| region800_s31337 | new+wide+wob=15+stiff=40 | sh=90+in=0.5+long=1 | 0+ 0.65 (5) -> 0.74 (6) | none |
| region800_s483920 | new+wide+wob=15+stiff=40 | sh=130+in=0.5+long=1 | 0+ 0.61 (4) -> 0.44 (3) | none |
| region800_s483920 | new+wide+wob=15+stiff=40 | sh=90+in=0.5+long=1 | 0+ 0.61 (4) -> - | none |
| region800_s71077345 | new+wide+wob=15+stiff=40 | sh=130+in=0.5+long=1 | 0- 2.0* (10) -> 1.81 (9) | none |
| region800_s71077345 | new+wide+wob=15+stiff=40 | sh=90+in=0.5+long=1 | 0- 2.0* (10) -> 1.71 (9) | none |

Bare flanks over 1.86 / read: candidate 8 / 30, with the sheets 4 / 28 (pairs above, each counted once per line).

| world | surface | arm | sheet cells | sheets | sheet m p50 / p90 | coherence on sheets | B13a | B13b |
|---|---|---|---|---|---|---|---|---|
| region1600_s31337 | new+wide+wob=15+stiff=40 | sh=90+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 100503 | 36 | [2, 139] | 0.47 | 0.0 | 0.0 |
| region1600_s483920 | new+wide+wob=15+stiff=40 | sh=90+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 114789 | 42 | [1, 141] | 0.42 | 0.0 | -0.0 |
| region1600_s71077345 | new+wide+wob=15+stiff=40 | sh=90+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 136759 | 46 | [1, 174] | 0.49 | 0.0 | 0.0 |
| region3200_s12345 | new+wide+wob=15+stiff=40 | sh=90+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 23734 | 60 | [0, 82] | 0.31 | 0.0 | 0.0 |
| region3200_s31337 | new+wide+wob=15+stiff=40 | sh=90+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 47027 | 64 | [2, 433] | 0.34 | 0.0 | 0.0 |
| region3200_s483920 | new+wide+wob=15+stiff=40 | sh=90+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 73045 | 117 | [4, 438] | 0.28 | 0.0 | 0.0 |
| region3200_s71077345 | new+wide+wob=15+stiff=40 | sh=90+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 69742 | 91 | [1, 443] | 0.3 | 0.0 | 0.0 |
| region800_s12345 | new+wide+wob=15+stiff=40 | sh=90+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 14632 | 2 | [0, 108] | 0.26 | 0.0 | 0.0 |
| region800_s31337 | new+wide+wob=15+stiff=40 | sh=90+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 79739 | 9 | [3, 137] | 0.66 | 0.0 | -0.0 |
| region800_s483920 | new+wide+wob=15+stiff=40 | sh=90+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 238001 | 33 | [2, 147] | 0.72 | 0.0 | 0.0 |
| region800_s71077345 | new+wide+wob=15+stiff=40 | sh=90+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 121542 | 14 | [2, 179] | 0.57 | 0.0 | -0.0 |
| region1600_s31337 | new+wide+wob=15+stiff=40 | sh=130+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 67801 | 28 | [1, 142] | 0.49 | 0.0 | 0.0 |
| region1600_s483920 | new+wide+wob=15+stiff=40 | sh=130+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 85536 | 38 | [1, 158] | 0.44 | 0.0 | -0.0 |
| region1600_s71077345 | new+wide+wob=15+stiff=40 | sh=130+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 109342 | 35 | [2, 186] | 0.46 | 0.0 | 0.0 |
| region3200_s12345 | new+wide+wob=15+stiff=40 | sh=130+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 23434 | 59 | [0, 84] | 0.32 | 0.0 | 0.0 |
| region3200_s31337 | new+wide+wob=15+stiff=40 | sh=130+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 39433 | 54 | [4, 462] | 0.32 | 0.0 | 0.0 |
| region3200_s483920 | new+wide+wob=15+stiff=40 | sh=130+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 55062 | 98 | [2, 404] | 0.31 | 0.0 | 0.0 |
| region3200_s71077345 | new+wide+wob=15+stiff=40 | sh=130+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 64285 | 87 | [5, 461] | 0.3 | 0.0 | 0.0 |
| region800_s12345 | new+wide+wob=15+stiff=40 | sh=130+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 0 | 0 | None | None | 0.0 | 0.0 |
| region800_s31337 | new+wide+wob=15+stiff=40 | sh=130+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 71092 | 8 | [0, 128] | 0.64 | 0.0 | -0.0 |
| region800_s483920 | new+wide+wob=15+stiff=40 | sh=130+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 151854 | 17 | [0, 149] | 0.64 | 0.0 | 0.0 |
| region800_s71077345 | new+wide+wob=15+stiff=40 | sh=130+in=0.5+long=1@grow+K=2+D=0.5+keep=1 | 93104 | 11 | [0, 191] | 0.66 | 0.0 | -0.0 |

## results/erosion.jsonl

| world | surface | arm | bare flank: candidate -> sheets (transverse outlets), * over 1.86 | folded flanks over 1.86 after |
|---|---|---|---|---|
| region1600_s71077345 | new+wide+wob=15+stiff=40 | off | 0- 0.25 (4) -> 0.82 (3); 1+ 2.41* (6) -> 2.21* (5) | none |
| region1600_s71077345 | new+wide+wob=15+stiff=40 | off | 0- 0.25 (4) -> 0.75 (3); 1+ 2.41* (6) -> 2.34* (6) | none |
| region1600_s71077345 | new+wide+wob=15+stiff=40 | off | 0- 0.25 (4) -> 0.43 (6); 1+ 2.41* (6) -> 0.89 (7) | none |

Bare flanks over 1.86 / read: candidate 3 / 6, with the sheets 2 / 6 (pairs above, each counted once per line).

| world | surface | arm | sheet cells | sheets | sheet m p50 / p90 | coherence on sheets | B13a | B13b |
|---|---|---|---|---|---|---|---|---|
| region1600_s71077345 | new+wide+wob=15+stiff=40 | off@grow+K=2+D=0.5+keep=1+mfd=1.1 | 0 | 0 | None | None | 0.0 | 0.0 |
| region1600_s71077345 | new+wide+wob=15+stiff=40 | off@grow+K=2+D=0.5+keep=1+pre=0.25 | 0 | 0 | None | None | 0.0 | 0.0 |
| region1600_s71077345 | new+wide+wob=15+stiff=40 | off@grow+K=2+D=0.5+keep=1+pre=0.75 | 0 | 0 | None | None | 0.0 | 0.0 |

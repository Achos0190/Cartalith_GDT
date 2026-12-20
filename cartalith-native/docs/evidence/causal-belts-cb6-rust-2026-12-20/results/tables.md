**Tuning worlds** (5 worlds)

| Surface | Folded flanks over 1.86 / read | Hovius p50 / max (folded) | Bare flanks over / read | Coherence p50 (min-max) | Width p50 km | Spacing p50 km | Length p50 / p90 km | Height p50 m | CB-R4 max | Stuck p50 |
|---|---|---|---|---|---|---|---|---|---|---|
| bare (Python stage 3) | 6 / 13 | 1.01 / 5.94 | 5 / 9 | 0.29 (0.25-0.48) | 9.5 | 20.35 | 16.6 / 110.1 | 221.0 | 4 | 0.24 |
| bare (engine, folds off) | 6 / 13 | 1.06 / 5.94 | 5 / 9 | 0.29 (0.25-0.48) | 9.5 | 20.35 | 16.6 / 110.1 | 221.0 | 4 | 0.25 |
| round 4 (Python, as committed) | 0 / 13 | 0.66 / 1.36 | 3 / 8 | 0.82 (0.74-0.85) | 5.4 | 12.5 | 18.4 / 69.4 | 448.0 | 4 | 0.24 |
| round 4 (Python, T fixed) | 0 / 12 | 0.59 / 1.22 | 3 / 8 | 0.84 (0.76-0.86) | 5.0 | 12.5 | 20.4 / 72.3 | 460.0 | 4 | 0.24 |
| CB-6 (engine) | 0 / 12 | 0.76 / 1.65 | 3 / 8 | 0.85 (0.72-0.87) | 4.9 | 12.5 | 19.2 / 69.6 | 478.0 | 4 | 0.22 |

**Held-out worlds** (4 worlds)

| Surface | Folded flanks over 1.86 / read | Hovius p50 / max (folded) | Bare flanks over / read | Coherence p50 (min-max) | Width p50 km | Spacing p50 km | Length p50 / p90 km | Height p50 m | CB-R4 max | Stuck p50 |
|---|---|---|---|---|---|---|---|---|---|---|
| bare (Python stage 3) | 2 / 7 | 1.06 / 4.14 | 1 / 6 | 0.51 (0.45-0.59) | 11.4 | 21.9 | 26.1 / 122.2 | 227.0 | 4 | 0.13 |
| bare (engine, folds off) | 3 / 7 | 1.06 / 4.14 | 1 / 6 | 0.51 (0.45-0.57) | 11.5 | 21.9 | 26.1 / 122.2 | 227.0 | 5 | 0.13 |
| round 4 (Python, as committed) | 0 / 6 | 0.56 / 1.01 | 1 / 6 | 0.84 (0.8-0.89) | 4.75 | 13.3 | 16.4 / 78.9 | 412.0 | 4 | 0.13 |
| round 4 (Python, T fixed) | 0 / 6 | 0.69 / 0.96 | 1 / 6 | 0.86 (0.8-0.9) | 4.7 | 13.3 | 19.7 / 79.9 | 426.0 | 4 | 0.14 |
| CB-6 (engine) | 0 / 6 | 0.55 / 0.79 | 1 / 6 | 0.85 (0.81-0.91) | 4.7 | 14.1 | 21.1 / 80.1 | 406.5 | 5 | 0.13 |

| World | Surface | Coherence | Flanks: Hovius (outlets); b = bare, * = over 1.86 |
|---|---|---|---|
| region1600_s12345 | bare (Python stage 3) | 0.29 | 0+ 0.66 (5) 0- 3.38* (10) 2+ 1.0 (4) 2- 5.94* (4) |
| region1600_s12345 | bare (engine, folds off) | 0.29 | 0+ 0.66 (5) 0- 3.37* (10) 2+ 1.0 (4) 2- 5.94* (4) |
| region1600_s12345 | round 4 (Python, as committed) | 0.79 | 0+ 0.66 (5) 0- 0.64 (4) 2+ 0.49 (3) |
| region1600_s12345 | round 4 (Python, T fixed) | 0.8 | 0+ 0.66 (5) 0- 0.52 (4) 2+ 0.49 (3) |
| region1600_s12345 | CB-6 (engine) | 0.78 | 0+ 0.41 (3) 0- 0.63 (4) 2+ 1.65 (5) |
| region1600_s31337 | bare (Python stage 3) | 0.48 | 0+b 0.88 (16) 0- 1.01 (15) 1+b 0.87 (4) 1- 0.05 (6) 2+b 1.25 (3) |
| region1600_s31337 | bare (engine, folds off) | 0.48 | 0+b 0.88 (16) 0- 1.06 (16) 1+b 0.87 (4) 1- 0.05 (6) 2+b 1.25 (3) |
| region1600_s31337 | round 4 (Python, as committed) | 0.74 | 0+b 0.46 (9) 0- 0.78 (7) 1+b 0.87 (4) 1- 0.05 (6) 2+b 1.25 (3) |
| region1600_s31337 | round 4 (Python, T fixed) | 0.76 | 0+b 0.58 (11) 0- 0.78 (7) 1+b 0.87 (4) 1- 0.05 (6) 2+b 1.25 (3) |
| region1600_s31337 | CB-6 (engine) | 0.72 | 0+b 0.63 (11) 0- 0.68 (11) 1+b 0.87 (4) 1- 0.05 (6) 2+b 1.25 (3) |
| region1600_s483920 | bare (Python stage 3) | 0.59 | 0+b 1.85 (8) 0- 0.71 (19) |
| region1600_s483920 | bare (engine, folds off) | 0.57 | 0+b 1.85 (8) 0- 0.86 (22) |
| region1600_s483920 | round 4 (Python, as committed) | 0.81 | 0+b 1.85 (8) 0- 0.55 (16) |
| region1600_s483920 | round 4 (Python, T fixed) | 0.84 | 0+b 1.85 (8) 0- 0.53 (16) |
| region1600_s483920 | CB-6 (engine) | 0.82 | 0+b 1.85 (8) 0- 0.37 (14) |
| region1600_s71077345 | bare (Python stage 3) | 0.45 | 0+ 0.92 (16) 0-b 1.15 (19) 1+b 0.51 (5) 1- 1.06 (6) |
| region1600_s71077345 | bare (engine, folds off) | 0.45 | 0+ 0.91 (16) 0-b 1.15 (19) 1+b 0.51 (5) 1- 1.06 (6) |
| region1600_s71077345 | round 4 (Python, as committed) | 0.8 | 0+ 0.45 (9) 0-b 1.14 (12) 1+b 0.51 (5) |
| region1600_s71077345 | round 4 (Python, T fixed) | 0.8 | 0+ 0.47 (9) 0-b 1.07 (11) 1+b 0.51 (5) |
| region1600_s71077345 | CB-6 (engine) | 0.81 | 0+ 0.55 (10) 0-b 1.08 (11) 1+b 0.51 (5) |
| region3200_s12345 | bare (Python stage 3) | 0.35 | 0+b 2.23* (9) 0- 3.89* (24) 1+b 3.02* (3) 2+b 2.49* (10) 2- 0.78 (5) |
| region3200_s12345 | bare (engine, folds off) | 0.35 | 0+b 2.23* (9) 0- 3.89* (24) 1+b 3.02* (3) 2+b 2.49* (10) 2- 0.78 (5) |
| region3200_s12345 | round 4 (Python, as committed) | 0.82 | 0+b 1.32 (5) 0- 1.0 (9) 2+b 2.37* (11) 2- 0.8 (4) |
| region3200_s12345 | round 4 (Python, T fixed) | 0.84 | 0+b 0.99 (4) 0- 1.17 (10) 2+b 2.37* (11) 2- 0.45 (3) |
| region3200_s12345 | CB-6 (engine) | 0.85 | 0+b 1.56 (6) 0- 0.98 (10) 2+b 3.15* (11) 2- 0.84 (5) |
| region3200_s31337 | bare (Python stage 3) | 0.26 | 0+b 2.59* (8) 0- 2.31* (13) 1+ 0.44 (12) 2+ 0.34 (8) 2-b 1.64 (5) 3+b 2.52* (5) |
| region3200_s31337 | bare (engine, folds off) | 0.26 | 0+b 2.59* (8) 0- 2.31* (13) 1+ 0.44 (12) 2+ 0.34 (8) 2-b 1.64 (5) 3+b 2.52* (5) |
| region3200_s31337 | round 4 (Python, as committed) | 0.85 | 0+b 2.84* (9) 0- 0.71 (3) 1+ 0.39 (11) 1- 0.16 (3) 2+ 0.22 (4) 2-b 1.6 (4) 3+b 2.52* (5) |
| region3200_s31337 | round 4 (Python, T fixed) | 0.86 | 0+b 2.84* (9) 0- 0.71 (3) 1+ 0.39 (11) 2+ 0.22 (4) 2-b 1.6 (4) 3+b 2.52* (5) |
| region3200_s31337 | CB-6 (engine) | 0.87 | 0+b 2.65* (8) 0- 0.9 (4) 1+ 0.37 (11) 2+ 0.12 (5) 2-b 1.64 (5) 3+b 2.52* (5) |
| region3200_s4242 | bare (Python stage 3) | 0.25 | 0+ 3.33* (40) 0- 3.51* (47) |
| region3200_s4242 | bare (engine, folds off) | 0.25 | 0+ 3.44* (40) 0- 3.46* (46) |
| region3200_s4242 | round 4 (Python, as committed) | 0.82 | 0+ 1.29 (13) 0- 1.36 (19) |
| region3200_s4242 | round 4 (Python, T fixed) | 0.84 | 0+ 1.12 (11) 0- 1.22 (16) |
| region3200_s4242 | CB-6 (engine) | 0.85 | 0+ 1.07 (11) 0- 1.45 (20) |
| region3200_s483920 | bare (Python stage 3) | 0.53 | 0+b 2.05* (37) 0- 1.91* (40) |
| region3200_s483920 | bare (engine, folds off) | 0.53 | 0+b 2.05* (37) 0- 1.97* (40) |
| region3200_s483920 | round 4 (Python, as committed) | 0.88 | 0+b 2.13* (38) 0- 0.89 (15) |
| region3200_s483920 | round 4 (Python, T fixed) | 0.89 | 0+b 2.13* (38) 0- 0.84 (17) |
| region3200_s483920 | CB-6 (engine) | 0.91 | 0+b 2.13* (38) 0- 0.79 (12) |
| region3200_s71077345 | bare (Python stage 3) | 0.49 | 0+ 1.83 (16) 0-b 0.69 (9) 1+b 0.41 (16) 1- 0.72 (9) 2- 4.14* (17) |
| region3200_s71077345 | bare (engine, folds off) | 0.49 | 0+ 1.98* (18) 0-b 0.69 (9) 1+b 0.41 (16) 1- 0.76 (10) 2- 4.14* (17) |
| region3200_s71077345 | round 4 (Python, as committed) | 0.89 | 0+ 0.58 (5) 0-b 0.69 (9) 1+b 0.41 (16) 1- 0.19 (3) 2- 1.01 (4) |
| region3200_s71077345 | round 4 (Python, T fixed) | 0.9 | 0+ 0.85 (3) 0-b 0.69 (9) 1+b 0.41 (16) 1- 0.19 (3) 2- 0.96 (4) |
| region3200_s71077345 | CB-6 (engine) | 0.89 | 0+ 0.55 (4) 0-b 0.89 (11) 1+b 0.41 (16) 1- 0.12 (3) 2- 0.71 (4) |


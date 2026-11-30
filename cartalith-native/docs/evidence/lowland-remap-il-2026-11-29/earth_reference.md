# Earth reference for the IL planet band table (cited, 2026-11-30)

Replaces the **recalled** Earth column in `bands.py` / `bands_planet2k.txt` / `summary.txt`, which said "to confirm against a
tabulated, cited climatology". This is that check. **The verdict does not hold as recalled**; the numbers are below.

## Source

No published table of zonal-mean annual near-surface temperature per 10-degree band with a land-only split was found
(searched: Peixoto and Oort, Hartmann *Global Physical Climatology*, NCEP/NCAR and ERA5 zonal-mean pages, IPCC AR4 figures,
NASA GISTEMP zonal means; the hits were figures or interactive plots, not tables). So the values are **computed from the
published gridded climatology itself**, area-weighted per band, by `earth_reference.py` in this folder. Nothing is typed in.

- **Primary: NCEP/NCAR Reanalysis 1** (Kalnay et al. 1996, *Bull. Amer. Meteor. Soc.* 77, 437-470, doi:10.1175/1520-0477(1996)077<0437:TNYRP>2.0.CO;2),
  PSL derived long-term mean, 12 monthly means, **1991-2020**, 2 m air temperature, T62 Gaussian grid (192 x 94):
  `https://downloads.psl.noaa.gov/Datasets/ncep.reanalysis.derived/surface_gauss/air.2m.mon.ltm.nc`
  Land-sea mask `https://downloads.psl.noaa.gov/Datasets/ncep.reanalysis/surface_gauss/land.sfc.gauss.nc` (1 = land, taken as > 0.5);
  surface height `https://downloads.psl.noaa.gov/Datasets/ncep.reanalysis/surface_gauss/topo.sfc.gauss.nc` (the model's T62 orography).
- **Second reading: NCEP-DOE Reanalysis 2** (Kanamitsu et al. 2002, *Bull. Amer. Meteor. Soc.* 83, 1631-1643), monthly means
  `https://downloads.psl.noaa.gov/Datasets/ncep.reanalysis2.derived/gaussian_grid/air.2m.mon.mean.nc` averaged over 1991-2020 by
  the script, land mask `https://downloads.psl.noaa.gov/Datasets/ncep.reanalysis2/gaussian_grid/land.sfc.gauss.nc`. R2's own
  orography file was not found at the same path, so **R1's T62 orography is used in both readings** (stated, not hidden).
  The two readings differ by 0.3-0.5 C in the means, which is a rough size of the reanalysis uncertainty, not a bound on it.

## Method

Annual mean = the 12 monthly means weighted by month length. Per band (key = the edge nearer the equator, as `bands.py`:
N10 = 10-20 N, S0 = 0 to 10 S), cell weight = the sine-latitude area of the cell clipped to the band. Four sets: all surface;
all land; **land below 500 m** (land cell with model orography < 500 m: the like-for-like set, since the planet column is land
below 500 m); sea. Global, land and sea means use the same weights. Planet column: the five-seed mean of `rows_planet2k.txt`
(2048 x 1024, 40 075 km, arm `il`), exactly `bands.py`'s. Raw outputs: `earth_reference_bands.txt` (R1, with the re-scores of arms
off / ii / il against all three Earth columns) and `earth_reference_bands_r2.txt`.

## Earth values and the re-score (annual mean, C; `*` = beyond +-3 C)

| Band | Recalled (all) | R1 all | R1 land | R1 land<500 m | cells | R2 land<500 m | planet IL | IL - R1 | IL - R2 |
|---|---|---|---|---|---|---|---|---|---|
| N0 | 26.5 | 26.3 | 23.8 | 24.9 | 129 | 25.1 | 28.5 | +3.6* | +3.5* |
| N10 | 26.0 | 26.2 | 25.9 | 26.6 | 161 | 26.3 | 26.9 | +0.3 | +0.7 |
| N20 | 23.0 | 22.8 | 21.3 | 23.7 | 197 | 22.9 | 23.7 | -0.0 | +0.8 |
| N30 | 17.5 | 15.5 | 11.2 | 16.5 | 155 | 16.6 | 18.9 | +2.4 | +2.3 |
| N40 | 10.0 | 8.5 | 6.0 | 7.6 | 257 | 8.0 | 12.9 | +5.3* | +4.9* |
| N50 | 3.0 | 2.4 | 0.1 | 1.7 | 381 | 2.2 | 5.7 | +4.1* | +3.5* |
| N60 | -4.0 | -5.0 | -6.8 | -5.8 | 514 | -5.0 | -2.4 | +3.4* | +2.6 |
| N70 | -12.0 | -11.6 | -15.3 | -12.4 | 172 | -11.3 | -11.4 | +1.1 | -0.0 |
| N80 | -18.0 | -16.2 | -19.8 | -18.8 | 23 | -17.8 | -20.6 | -1.8 | -2.9 |
| S0 | 26.0 | 25.8 | 23.5 | 24.7 | 149 | 25.2 | 28.3 | +3.6* | +3.1* |
| S10 | 24.5 | 24.4 | 22.2 | 25.0 | 98 | 25.1 | 26.7 | +1.7 | +1.6 |
| S20 | 21.0 | 21.4 | 20.0 | 22.1 | 129 | 22.6 | 23.4 | +1.3 | +0.8 |
| S30 | 16.0 | 16.7 | 15.9 | 17.2 | 85 | 17.8 | 18.9 | +1.7 | +1.1 |
| S40 | 10.0 | 9.9 | 7.2 | 9.7 | 12 | 10.1 | 12.6 | +2.8 | +2.5 |
| S50 | 3.0 | 3.2 | 4.2 | 4.4 | 7 | 5.1 | 5.4 | +1.0 | +0.3 |
| S60 | -6.0 | -7.4 | -21.7 | -11.6 | 6 | -10.8 | -2.7 | +9.0* | +8.1* |
| S70 | -25.0 | -28.6 | -35.0 | -18.5 | 42 | -17.5 | -11.7 | +6.7* | +5.8* |
| S80 | -45.0 | -37.6 | -39.5 | -22.3 | 32 | -21.3 | -21.5 | +0.8 | -0.2 |

"Recalled (all)" is the old typed column, an all-surface comparator; "R1 all" is the cited counterpart of it. The cells column
is the count of 192 x 94 cells (area-equivalent) in the land-below-500-m set: **S40 (12), S50 (7), S60 (6) rest on a handful
of T62 cells, N80 on 23**, so those bands are weak evidence either way.

Means (area-weighted, all heights unless stated): R1 global 14.21, land 8.46, sea 16.49, land below 500 m 13.45; R2 global
14.67, land 8.97, sea 16.94, land below 500 m 13.71. Planet (IL, five seeds): global 14.16, land 9.33, sea 19.53. So the
planet's global mean is within 0.5 C and its land mean within 0.9 C of Earth's, and **its sea is 2.6-3.0 C warm** (the recalled "about 17" was
right to a half degree).

## Verdict

- **Against the like-for-like cited column (R1 land below 500 m), IL is within +-3 C in 11 of 18 bands** and beyond in seven:
  N0 +3.6, N40 +5.3, N50 +4.1, N60 +3.4, S0 +3.6, S60 +9.0, S70 +6.7. R2 agrees on six (N60 falls to +2.6, within; N0 +3.5,
  N40 +4.9, N50 +3.5, S0 +3.1, S60 +8.1, S70 +5.8). The recalled-value claim "within 3 C of Earth from 80 N to 50 S" is
  therefore **not confirmed**: N40, N50 (both readings) and the two equatorial bands (both, barely) are beyond, and N60 on R1.
- The recalled column was too warm in the northern mid-latitudes (N30 17.5 against 15.5, N40 10.0 against 8.5, by the
  all-surface reading) and far off at the south pole (S80 -45 against -37.6; S70 -25 against -28.6); that is why N30 and N40 moved.
- **Against the all-surface column the bands beyond are** N30 +3.5, N40 +4.4, N50 +3.3, N80 -4.4, S60 +4.8, S70 +16.8, S80 +16.1.
- **None of this is the remap.** IL, ii and `off` (no remap) differ by 1.5 C or less in every band (`earth_reference_bands.txt`:
  e.g. N40 12.9 / 12.1 / 12.7); IL equals the remap-off world within 0.6 C (largest at S80, -21.5 against -20.9). The offsets are the climate model's own against the
  reanalysis (consistent in sign with the planet's warm sea, +2.6 to +3.0 C; no cause is measured here), and the south has no
  polar-continent term. Ruling IL's job (restore the lowland to the remap-off
  world's temperature without IJ's side effects) stands as measured; what falls is only the sentence that the result sits
  within 3 C of Earth's zonal means over most of the globe.
- The southern polar bands (S60-S80) stay the symmetric-model finding already recorded: `pole_temp` at both poles, no
  Antarctic plateau.

## Caveats

- Reanalysis is a model product, not observation; R1 and R2 differ by 0.3-0.5 C, and R1 is known to carry its own biases,
  which this check does not quantify. Land values over sparse-station regions are more model than data.
- 2 m air temperature on a ~1.9 degree grid; "land below 500 m" is a cell whose smoothed model orography is < 500 m, so it
  admits cells containing higher ground and drops narrow lowlands the planet's 2048 x 1024 grid resolves. The planet's land
  is also a procedurally generated continent layout, not Earth's, so a band's lowland is a different sample of climates
  (continental interiors, coasts). A like-for-like test is a statement about means, not about Earth's geography.
- `bands.py`'s typed `EARTH` dict and `summary.txt`'s sentences are left as written (the evidence of what was first measured);
  this file supersedes them.

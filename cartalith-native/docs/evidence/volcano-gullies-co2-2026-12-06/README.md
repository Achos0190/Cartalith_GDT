# Volcano gullies by kind: why 71077345 worsened, and the fix (2026-12-06)

Follows `../volcano-gullies-co2-2026-12-01/README.md` (Ruling CO item 2, `OUTSTANDING_WORK.md` row "Volcano gullies by
kind", Ruling IU item 3). Findings only; status is `cartalith-native/docs/STATUS.md`. `volc.gully_by_kind` stays **off**
at both boundaries; no app world and no pin moves.

## How it was measured

`crates/cartalith-godot/tests/render_it/co2_volcano_gullies.rs` (ignored; release; 96 s alone), the 2026-12-01 worlds and arms
(`gully_off` = the app as shipped, `by_kind` = the switch forced on), app parameters, sea 0.42, on `origin/main`
`69b112cc`. The harness now splits each count of closed hollows (land cells strictly below their four neighbours inside
an edifice) by the final pit fill's own mask (`edifice_pits::flank_mask_from_volcanic_field`): no recovered edifice,
flank (filled), or summit zone (`t < SUMMIT_T` = 0.4 of the recovered radius, never filled, because a caldera is a real
basin). Log: `logs/co2_run.txt`; mutants: `logs/mutants.txt`.

## What made the hollows (71077345, 800 km)

| Arm | Hollows | no edifice / flank / summit zone |
|---|---|---|
| gully_off | 90 | 1 / 1 / 88 |
| by_kind (2026-12-01 law) | 236 | 1 / 0 / 235 |
| by_kind with the lump term removed (diagnostic only) | 245 | 1 / 0 / 244 |

- **The lump term is not the cause**: removing it moved the count up, not down (236 -> 245).
- Every hollow sits in the summit zone the final fill never touches. A per-hollow dump (diagnostic, not committed) put
  199 of the 236 on the 157-cell (61 km) stratocone at (1375, 649), at t 0.2-0.4 of its stamped radius (rim 0.24): the
  by-kind gullies ramp in from the rim, so the upper flank between the rim and 0.4 is cut at near full depth (48
  gullies, the count clamp), and the hollows later stages leave in those gullies are outside the fill's reach. Under the
  shipped law the same edifice holds 31.

## The fix

`cartalith_terrain::Edifice::add_at`, capped branch: the gullies begin at `max(rim, edifice_pits::SUMMIT_T)` instead of
at the rim, with the ramp's width unchanged (a share of the flank below the rim, so the depth never out-climbs the cone's
fall: `capped_gullies_leave_no_closed_hollow` still reads 0). The gully term no longer cuts where the fill cannot drain.
No new constant: the start is the fill's own `SUMMIT_T`.

| World | Hollows gully_off -> by_kind (2026-12-01) -> **by_kind (this fix)** | summit zone, gully_off -> fix |
|---|---|---|
| 71077345, 800 km | 90 -> 236 -> **83** | 88 -> 82 |
| 314159, 800 km | 2423 -> (2325 on the 12-01 tree) -> **2400** | 171 -> 139 |
| 24601 Archipelago, 800 km | 570 -> (261) -> **235** | 567 -> 233 |
| 483920, 800 km | 92 -> (72) -> **59** | 84 -> 52 |
| 71077345, 3 000 km | 20 -> 14 -> **14** | 20 -> 14 |
| 71077345, 40 075 km | 2 -> 2 -> **2** | 0 -> 0 |

The gully_off counts moved since 2026-12-01 (314159 2328 -> 2423, 24601 556 -> 570) with other work on main; the
bracketed by_kind figures are the 12-01 run and are not comparable. 314159's 2 252 or so are cells no recovered edifice
owns, the same in both arms. **The hollow bar clears on all four seeds.**

Stratocone ring readings (p50 spacing km, depth p50/p90 m), gully_off -> fix: 71077345 2.43 -> 3.99, 31/140 -> 18/137;
314159 4.19 -> 3.79, 77/251 -> 73/235; 24601 2.79 -> 2.86, 60/299 -> 27/139; 483920 2.99 -> 2.88, 48/146 -> 26/142.

## Frames (opened; each pair is gully_off left, the fix right)

- `pair_s71077345_800_x4`: the big stratocone. The fix keeps the 12-01 law's look on the lower flank (it is shallower
  and fades into the plain; the shipped law's sharp spokes there are gone) and its upper-flank spokes under the snow are
  now softer than in the 12-01 by-kind frame, since nothing is cut above 0.4. The coastline and the crater lake shift
  as on 12-01 (the incision lowers the lower flank).
- `pair_s71077345_800_x16`: the crater lake's shore is more ragged on the right; flank texture alike.
- `pair_s71077345_800_fit`: the stratocone's radial fan reads much weaker at fit.
- `pair_s24601_arch_800_x4/x16`: both cones read smoother and less serrated; the inland lake between them is smaller.
- `pair_s314159_800_x4`, `pair_s483920_800_x4`, `pair_s71077345_3000_x16`: small differences.

**Verdict:** the hollow bar is met on every seed, but the frames are not plainly "no worse": the by-kind law (with or
without this fix) draws stratocones less dissected than the shipped law, most visibly the big cone at fit and x4. Whether
that look is wanted is the owner's call; the switch is not turned on (`OUTSTANDING_WORK.md`, owner questions).

## Mutants (`logs/mutants.txt`, Python exact-literal replace, restored in `finally`)

All killed: the start `self.s.rim.max(crate::edifice_pits::SUMMIT_T)` -> `self.s.rim`
(`capped_gullies_begin_below_the_fill_summit_zone`, `the_cone_caps_the_gully_depth`); the ramp width `1.0 - self.s.rim`
-> `1.0 - start`; `EDIFICE_GULLY_RAMP_U` 0.25 -> 0.5; `EDIFICE_GULLY_MEANDER` 0.25 -> 0.0.

# T2-f: independent check (2026-12-28)

Checked: `644394b97`..`b95a3331a` on `0c5eb1691`, branch `r2-t2f`. Not the builder. Nothing mended.

**Verdict: PASS.** The claim held against everything below. Three small findings, none of them in what a world gets.

## Read
- Engine diff: no stage moved. With the flag off `kept_env`, `kept_weight` and `hand_down` are `None`, `cover` and `caldera_floors`
  are not cloned, `held_curve` and `land_curve` are `Copy`, and the closure of `keep.then` captures nothing else that owns memory.
  `generate_terrain_inner` has no early return, `?` or cancel check; no progress mark moved.
- `HandDown` is crate-private. The one dead-code allowance is on it (`expect`, outside tests). `keep = true` has no caller but the test, by design.

## Run apart: 17 worlds, a temporary test, not committed
Causal belts off (region, planet); planet without structure; geology off; height limit and sea depth off one at a time and both
(S12 fits its own curve: the test's three worlds do not reach that); orogen relief off; rivers not carved; reference tail; lake
rules and young volcanoes off; the card on (region, planet, Classic; its kernels ran); a 6,400 km region; engine defaults (2).
On each: `generate_terrain` equals a listened run in all 27 fields of `WorldState`; `keep` with the real tail gives the same 27;
head alone equals the real run at the tail's door; both head runs keep the same values; belt record, cover, weight, held curve
equal S4 to S6b by hand, and the land curve equals S8 to S12 by hand. All equal. "Forced lakes" is not a generation switch I found.

## Mutants of my own (head test, `stage_graph`)
| Mutant | Head test | `stage_graph` |
|---|---|---|
| `generate_terrain` passes `keep = true` | green | green (14) |
| work wrapped round the tail in `generate_terrain` | red | **green** (14) |
| the cover copied without its depths | red | red (plain statements) |

## Findings
1. **Nothing guards that `generate_terrain` passes `keep = false`.** The world is the same either way, so no value test can see it;
   only memory. The test asserts `none.is_none()` on its own call, not on `generate_terrain`'s.
2. **`stage_graph` sees less than before at one spot.** The tail used to be chosen inside the scanned driver; now `generate_terrain`
   chooses it and is not scanned. The hand-written list itself is still an exact two-way match and its new lines only copy. A wrapper
   round the tail is left to the value tests; the head test caught mine (GT-world was not run on a mutant).
3. **The four things not handed back are only in this folder's README.** All four are true by the code (`belt_rock` stays with the
   driver; `settle_sea_floor`'s `FloorCurve` is dropped at S6b; the crater list never leaves the crater stage; `late::open_sea` is a
   tail stage). `OUTSTANDING_WORK.md`, the plan's row and STATUS do not name them. The world-scale pre-analysis lists them among what a
   tile needs, but from before this step. One line in the world-scale block of `OUTSTANDING_WORK.md` would close it.

For whoever calls the head later: there is no entry point for it yet (private function, crate-private struct); a head run also resets
the global progress counter and records device usage; its `WorldState` is a half-made world.

## Gates, run again on `b95a3331a`
`rr_gates.py` on a clean tree (the logs' `dirty=0`), `-j 3`: **8 of 8 passed** — `names`, `layer`, `lint`, `trace`, `bench`, `bench-gpu`,
`bench-planet`, `world`. Compared by hand as well: the three bench digest pairs are RR-1's (`24528f73.../ff9e8355...`,
`9c1bd25f.../107303fa...`, `94f1d385.../d2e3de4f...`), and `world`'s 1,960 lines equal `records/world.txt` as a set.
Not run by this check: `par`, `gold`, `coast` and the rest of the builder's list, timing, memory, a window, a device.

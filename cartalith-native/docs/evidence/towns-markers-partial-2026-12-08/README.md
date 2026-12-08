# Towns row clause (a): the markers' table vs the laid-out market. Partial, stopped 2026-12-08 (towns work deferred)

Nothing committed or pushed. The work-in-progress diff is `wip.diff`, against origin/main 68f155a4. It was not built or tested as a whole.

## Measured (headless, `_marketgap_probe.gd`; before = origin/main plus census fields `kx`/`ky`/`skind`; villages on; 800 km; `civ.bank_sites` on)
Distance from `market_points` (marker, road ends, labels) to the laid-out market (`town_bank_census` `mx`/`my`):
- 51203 at 384x288, 239 towns: 25 over 1 m. Bay 12 of 24 (median 110 m, max 690 m), coast 4 of 7 (max 575 m), river 3 of 152 (max 451 m), riverthrough 9 of 48 (max 134 m), landlocked 0. Worst: #233 bay 690 m, #19 coast 575 m, #135 bay 530 m, #238 and #26 river 451 m.
- 483920 at 2048x1536, 243 towns: 1 over (#223 riverthrough, 30 m).
- 246371 at 2048x1536, 240 towns: 2 over (#7 capital riverthrough 270 m, #11 22 m).
- 51203 at 4096x3072: measured only with villages OFF (41 towns, all 0 m). The run with villages on was not finished.
Logs: `before2_gap_*.log` (villages on), `before_gap_*.log` (villages off, except the 384 one).

## Cause, from diagnosis of 384 #19, #26 and #233 (not the pin frame)
`bank_site::market_table` takes `cand[0]` from `um_market_offsets` unless the candidates stand on two banks of a drawn centreline. A harbour hamlet's candidates are [box centre (front=false), shore market (front=true)]. `generate` keeps the harbour-front layout, so the marker stays at the box centre and the drawn market is about 575 m away (#19: pin (850, 625), market (1419, 542)). River towns such as #26 (origin_m 110) keep a pass other than the first in the same way. A first attempt that measured offsets from the layout's pin changed nothing on these worlds (identical numbers), and was reverted. With `civ.bank_sites` on, `origin_m` is always Some for drawn-river towns, and the harbour pin is the box centre.

## Candidate fix in wip.diff (not measured)
Hidden §7p switch `urban_market_laid`, registered in the same places as `urban_junction_nearest` (engine field, params defaults, NOT_OFFERED, PARAMS row, JS_PATHS, LOADS_WHEN_ABSENT, EXCLUDED, regen Live, tests counted 188). With it on, `market_table` lays the town out wherever `cand.len() > 1`. Still to do: measure the table's cost (the probe prints `market_points_stats.last_ms`), the after gap, road-attach numbers, mutants, frames, docs.

## Road attach before (`_roadattach_probe.gd`, switch on), for (c)/(d)
- 4096: 356 road ends, 29 not named (own bank / no market), market median 0 max 848 m, walled 13, empty rings 0.
- 384: 367 road ends, 55 not named, market max 2569 m, walled 7, empty rings 0.
Logs: `before_road_*.log`.

Note: `after_gap_*.log` came from the reverted pin-frame attempt. Its 384 figures are identical to the before figures, and its 2048 and 4096 runs were stopped part-way. They are not after-fix figures.

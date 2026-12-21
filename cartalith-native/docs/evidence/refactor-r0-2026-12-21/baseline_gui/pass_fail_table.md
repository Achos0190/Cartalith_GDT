| probe | role | form | verdict | exit | wall s | frames | its own summary line |
|---|---|---|---|---|---|---|---|
| viewerframe | gate | desktop | **PASS** | 0 | 107 | 5 | RESULT: PASS (0 failed) checks=10 |
| declutter | gate | desktop | **PASS** | 0 | 16 | 5 | PASS lines only (B1..B8, C1..C6, X1..X5), 0 FAIL |
| declutter | gate | tablet | **PASS** | 0 | 16 | 5 | PASS lines only (B1..B8, C1..C6, X1..X5), 0 FAIL |
| declutter | gate | phone | **PASS** | 0 | 19 | 5 | PASS lines only (B1..B8, C1..C6, X1..X5), 0 FAIL |
| newproj | smoke: New world + generate (real clicks) | desktop | **PASS** | 0 | 24 | 2 | [np   17.62s] RESULT PASS |
| newworld_sync | smoke: New world dialog -> engine -> dock | desktop | **HANG** | 1 | 978 | 0 | no RESULT line: hung at case 2 (see below) |
| newworld_sync |  | tablet | **TIMEOUT** | -9 | 300 | 0 | no RESULT line: hung at case 2 (see below) |
| pc1roster | smoke: civilisation (Factions window opens on current faction) | desktop | **PASS** | 0 | 22 | 0 | RESULT: PASS (0 failed, 7 checks) |
| pc1roster |  | tablet | **PASS** | 0 | 22 | 0 | RESULT: PASS (0 failed, 7 checks) |
| factionhub | smoke: civilisation (Faction hub, 575+ checks) | desktop | **FAIL** | 1 | 59 | 28 | FACTIONHUB RESULT FAIL  checks=575 fails=6 |
| factionhub |  | tablet | **FAIL** | 1 | 59 | 28 | FACTIONHUB RESULT FAIL  checks=576 fails=7 |
| factionhub |  | phone | **FAIL** | 1 | 64 | 29 | FACTIONHUB RESULT FAIL  checks=620 fails=8 |
| civilcensus | smoke: CIVIL dock census | desktop | **PASS** | 0 | 10 | 0 | _civilcensus_probe [desktop]: PASS |
| civilcensus |  | phone | **FAIL** | 1 | 12 | 0 | _civilcensus_probe [phone]: 34 FAILURE(S) |
| savereopen | smoke: save to scratch path + reopen (real EngineBridge) | headless | **PASS** | 0 | 1 | 0 | save/reopen probe: PASS |
| exportdialog | smoke: export | desktop | **FAIL** | 1 | 17 | 6 | RESULT: FAIL (5 failed) |
| exportdialog |  | tablet | **FAIL** | 1 | 17 | 6 | RESULT: FAIL (5 failed) |
| exportdialog |  | phone | **FAIL** | 1 | 17 | 6 | RESULT: FAIL (5 failed) |
| vault | smoke: vault | desktop | **FAIL** | 1 | 9 | 0 | VAULT    1 FAILED: panel: the vault window shows the connection |
| llmpanel | smoke: assistant panel against a loopback mock server (no network) | desktop | **PASS** | 0 | 20 | 12 | RESULT: PASS (0 failed) |
| llmpanel |  | tablet | **PASS** | 0 | 20 | 12 | RESULT: PASS (0 failed) |
| llmpanel |  | phone | **PASS** | 0 | 20 | 12 | RESULT: PASS (0 failed) |
| fgui2_walk | smoke: every window-opening command walked, overflow check | desktop | **FAIL** | 1 | 93 | 1 | WALK ---- 1 checks, 1 FAILED ---- |
| fgui2_walk |  | tablet | **FAIL** | 1 | 96 | 2 | WALK ---- 1 checks, 1 FAILED ---- |
| fgui2_walk |  | phone | **PASS** | 0 | 97 | 32 | WALK ---- 1 checks, PASS ---- |
| lmglyph | known red | desktop | **FAIL** | 1 | 17 | 4 | LMGLYPH ---- 1 FAILED ---- |
| ctxphone | known red | phone | **FAIL** | 1 | 56 | 22 |  |
| townpins | known red (phone) / control (desktop) | desktop | **PASS** | 0 | 51 | 8 | 102 PASS lines, 0 FAIL |
| townpins |  | phone | **FAIL** | 1 | 27 | 8 | 2 FAIL (P3 icons, P3 painted: capitals tilt 0.0 not -60) |

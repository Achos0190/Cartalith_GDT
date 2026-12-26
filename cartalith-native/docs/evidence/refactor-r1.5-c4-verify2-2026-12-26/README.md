# C-4 (`relief_reads_rock`): second, independent check, 2026-12-26

Branch `r1.5-c4-verify2` from `c858aec9d`. Nothing in the engine is changed. Seeds 2101 to 2122 are new.

- **Switch off:** all gates equal to merge10 (`measure/gates2_stdout.txt`), 90 coast digests included.
- **Switch on:** `tools/c4w.rs` (put in by `tools/wire.py`, which restores the sources): `measure/w1024.txt`, `w2048.txt`; rock contacts in `s_*.txt` and `t_*.txt` (`contact`, `pair` lines); `contacts_2104.jpg` shows the new steps of seed 2104 at 2 048 cells (own hill shading by `tools/scarp_sheet.py`, not the app's picture).
- **Tests with the switch on:** `tools/switchon.py` is a throwaway patch, `measure/trial_results.txt` its result. Gates with the switch on: `gates_on_stdout.txt`. No gate value moves but the switch's own line, because no gate world draws a belt; only the coast digests (arm c9) move.
- **Belt study and coast, off and on:** `belts.txt`, `coast_m_off.txt`, `coast_m_on.txt`.
- **Mutants:** `mutants.txt` (tests), `wmut.txt` and `s_mut.txt` (metres on whole worlds). `M_FADE`, `M_NEAR`, `M_100`, `M_CUT` are this check's own.

# Phone navpad with Sculpt armed, 2026-12-09

`STATUS.md` "Phone navpad with a drawing tool armed". Verdict: **the row rides the tool strip as built; no shell change.**
DLL built once from `011b428a` (`CARGO_TARGET_DIR=C:/cw/t_navpad`); every run `fennara_drive.py --shell` with the scratch
root `C:/cw/navpad_root` (scratch APPDATA, LOCALAPPDATA and `CARTALITH_CONFIG_PATH`), `--fresh`, windowed, real input.

- `navpad_run.sh [--fresh] FORM SCRIPT TAG`: one run (`phone_393` is 393 x 852, `phone` is 450 x 975).
- `navpad_mut.py`: a mutant applied to the SCRATCH copy's `shell/viewport_host.gd` only, restored in a `finally`.
- `logs/b393.txt`, `logs/b450.txt`: `tools/navpad_anchor_drive.gd` on the tree, 17 checks, 0 failures each. Per detent:
  the navpad's rect, the strip's rect and buttons, the host insets and the band between the app bar and the strip.
- `logs/m393.txt`: mutant `floor_y := coords_size.y` (the strip's reserve dropped): N4 red at start, half and peek.
- `logs/m393b.txt`: mutant `floor_y + 100.0` (row lifted onto the band): N2 red at start and peek, N1 red at half (no room).
- `frames/phone393_start_inspect.png`: Inspect, peek: the row 18 px above the one-row strip.
- `frames/phone393_half_sculpt.png`, `frames/phone450_half_sculpt.png`: Sculpt, half: the row 18 / 19 px above the
  three-row strip; the map band is 157 / 199 px.
- `frames/phone393_peek_sculpt.png`: Sculpt, peek.

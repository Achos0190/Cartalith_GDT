# The exit crash fix (FX-17), checked apart: MERGE

2026-12-23, Windows 11, Godot 4.8-stable. Tree: `r1.5-exit-crash` (8ee8b031a) with `claude/codebase-refactor` (1f47f6cdf) merged, 348f3125e.
**old** = that same tree with the pin's condition made false, so the two libraries differ in nothing else. Trace on where the log says so, 3 rayon threads,
scratch APPDATA. The builder's catcher watched every run in the project copy and in the exported app.

## Result

| Closes | old: runs, crashed | new: runs, crashed |
|---|---|---|
| shell in the project copy, headless, closed while something runs or idle | 54, **3** | 54, **0** |
| the short run after it that opens the saved files again | 23, **4** | 22, **0** |
| project copy in a window, real close message | 19, **1** | 17, **0** |
| **exported release app**, real close message | 14, **4** | 14, **0** |
| together | 110, **12** | 107, **0** |

All 12 are 0xC0000005 with the trace on; the 9 whose fault line was kept are all in `cartalith-trace`. The new library was never unmapped before the process ended, in any run.
With the old one, the 3 rayon threads (4 with the trace writer) had its code on their stack at the unload every time. **A crash in a rayon thread was not reproduced here**, only
those threads at the unload: 3 threads were allowed instead of 16. For that half the builder's 14 of 140 stands alone.

## 1. Is the pin sound?

Yes. One Win32 call with a valid address and out-pointer; a refusal is logged and leaves things as they were. What can still run after Godot's objects are gone:

- **Threads of ours:** rayon's idle threads, the trace writer, and a tracked job that outlasts the 120 s limit. None calls a Godot API (each `spawn` in `crates/` read); the logger writes to stderr only. Before, that last one would have run unmapped code.
- **Statics:** Rust drops none, so no GPU device is released by a static at exit, before or after. The `thread_local`s in shipped code hold plain memory. Closes during and after GPU generation: clean, both libraries.
- **Files:** the project and settings writers replace the file in one step on the main thread; the export's writer and closer are joined when the `WorldGen` goes. The trace writer is the only thread that can be cut off, at its last line (read, not run).
- **Time from Godot's shutdown to the process end:** 172 to 328 ms with the new library, 172 to 313 ms with the old, apart from the two runs in section 2 that waited for a job. No run hung.

## 2. Closing during work

Same steps, both libraries. The exit prompt's own button was pressed by the probe. "Window" means the message came from outside, through Windows.

| Work running at the close | Runs per library | Ended after | Files |
|---|---|---|---|
| first generation (1024x768) | 7 headless | 10 to 16 s: it waits for the run | none expected |
| regenerate | 5 headless | 3 to 4 s | the saved project opens again, 5 of 5 |
| tiles, 4 in flight | 3 headless | 0.8 to 0.9 s | project untouched |
| export, terrain band being rendered (8192 px) | 3 headless | 25 to 29 s: it waits for the band | partial file removed, nothing left |
| export, file being closed | 3 headless; window: old 1, new 0 | about 2 s | picture finished, byte for byte the same in all 7; checked chunk by chunk once |
| save | 6 headless; window: old 4, new 3 | under 2 s | opens again every time, no temporary file left |
| autosave | 3 headless, 2 window | about 1 s | project and autosave both open again |

**`on_stage_deinit` waits:** with the GPU on, the markers' job was still running at the close, and the process ended 2.9 s (new) and 3.0 s (old) after Godot's shutdown began, against 0.2 s otherwise.
With tiles in flight, no pool thread was left at the old library's unload. **No work is lost that was not lost before.**

## 3. The editor

A real reload, headless: an editor plugin replaced the DLL on disk and called `GDExtensionManager.reload_extension`, twice per run. The two libraries differ in size, so the catcher's log shows which one is mapped.

| | Library in memory after each reload |
|---|---|
| old, new, old | replaced both times |
| new, old, new | replaced both times |
| control: the editor condition taken out | **never replaced, and Godot still answers "reloaded" (status 0)** |

So the condition is needed, and losing it would be silent: no check in the repository guards it. Not shown: the reloaded library doing work (in the editor `WorldGen` is a placeholder), and F5 from an open editor.

## 4. Release and export

Release builds of both libraries (fat LTO) and a Windows export of each from the scratch copy with the installed 4.8 templates; no file of the repository changed. Numbers above. The crash is easier to meet there: 4 of 14.

## 5. `exit_check.py`

Old library: red 2 of 2. New: green 2 of 2. No library at all: red. A probe that quits at once with 0: red. No library with a probe that prints PASS: red.
Fifteen made-up results fed to `judge` (`tools/judge_mut.py`): 12 judged rightly, **3 wrongly passed** (fault V1).

## 6. The dropped close

Confirmed. Closed 12 s after the window was up, with the welcome screen open: dropped **2 of 2 old, 2 of 2 new, and 4 of 4 in the exported app** (2 each); Escape and a second close ended all 8.
Control, old library with only `exclusive = false` on that screen: **3 of 3 ended, in 0.4 s**. The builder's logs carry his numbers. Fixed in its own lane; not touched.

## 7. Linux and Android

The call sits under `#[cfg(windows)]` and the `windows-sys` feature under `cfg(windows)`; elsewhere the function installs the logger as before. `cargo ndk -t arm64-v8a check`: passes. Linux: read only, no target installed. Neither is protected by this fix, and neither was looked at for the same crash.

## 8. Gates, on 348f3125e

| Gate | Result |
|---|---|
| `par_test.py --workers 1 --threads 3 --heavy-threads 3` | OK, 7,771 passed, 0 failed, 257 ignored, 89 binaries; doctests 1 passed. The same total `STATUS.md` gives for 1f47f6cdf. `layering` and `stage_graph` are in it |
| `cargo clippy -p cartalith-godot` | exit 0; no warning on a line this lane wrote |
| Android check | exit 0 |

## Faults

None blocks the merge.

- **V1, low, this lane.** `exit_check.judge` passes a log in which the library was unmapped but the thread list after it is missing (it even says "stayed mapped"), one where another extension's list follows instead, and one where a clean unload is followed by a second, dirty one.
  Cause: a missing list counts as "never unmapped", and only the first list is read. It needs the catcher to fail half way, not seen in any run. Fix: every UNLOAD of the library must have its own list, and all must say 0.
- **V2, low, this lane.** Nothing guards the editor condition (section 3).
- **V3, low, older, both libraries.** "Save and exit" in the prompt while a regenerate runs neither saves nor exits; the app stays open with its world. Steps: save a world, Generate, close, "Save and exit". 1 of 1 each. Cause not traced.
- **V4, note, older, both libraries.** Closing during a generation or export freezes the window until that work ends, 10 to 29 s here.
- The builder's README still lists the release build, an exported app and the full suite as not run; they are run here.

## Not run

- Windowed closes during tiles, a rendering export, a generation and a regenerate, and the new library's windowed close while an export file is being closed: queued, stopped when the PC was needed. All are covered headless, through the same `_close_requested`, where only the message from Windows is missing.
- A second headless series without the trace (rayon only), stopped before it began.
- FX-17b (the picture imported just before a generation): its own row.
- 32K exports, a job past the 120 s limit, a long session, Windows shutdown or sign-out, a device.

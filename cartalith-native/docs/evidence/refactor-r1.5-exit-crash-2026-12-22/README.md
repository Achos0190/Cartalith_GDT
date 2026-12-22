# The crash while the app closes: cause and fix (Ruling LC item 28)

2026-12-22, branch `r1.5-exit-crash`, Windows 11, Godot 4.8-stable, debug DLL. All runs under a scratch APPDATA.

## Cause

Our library's code is taken out of memory while threads of ours can still run it. Godot frees its extensions as the last
thing it does; the process ends about 0.1 s later. A thread that wakes in between returns into memory that is gone: 0xC0000005.
Two kinds of thread do that, each caught in the act with its stack (`logs/stack_*.txt`):

| Thread | Why it wakes | Where it was seen |
|---|---|---|
| **The diagnostic trace's writer** (`cartalith-trace`, `writer`) | waits with `recv_timeout(250 ms)`, for ever | `fgui2_walk`: the walk presses `Preferences > Diagnostic trace`, which starts it. Off for a user unless switched on there |
| **Rayon's global pool** (16 threads here, one per core) | after its last job an idle thread looks for work and yields 32 times before it sleeps (`rayon-core`, `ROUNDS_UNTIL_SLEEPY`). Harmless once asleep | `_terrmissing_probe`: it paints a picture and quits at once |

Neither can be waited for as the tile pool and the tracked jobs are (`lod_worker::shutdown_pool`, `shutdown_jobs`): rayon has no way to stop its
global pool. `lod_worker.rs` said that pool "has no work in flight" at exit. That is true and not enough: idle threads run code too.

How it was caught: `tools/exit_catcher.rs` (in `cartalith-native/tools/`), a small extra extension in the project **copy**. It stays loaded,
costs nothing during the run, lists the threads that still have our code on their stack at the moment our library is unmapped, and
writes the stack at a fault. No debugger, no registry change, nothing installed.

## What makes it frequent

Not a window order: time. The walk needs only one of its rows, the trace; the rayon case needs parallel work right before the quit.
Neither needs a window. The headless runs use `_terrmissing_probe` (1 to 4 s each), library as it was:

| Headless run | Ended with 0xC0000005 |
|---|---|
| as it is: quits straight after painting a picture | 14 of 140 (6 of 60, 1 of 20, 7 of 60) |
| the same, waiting 3 s before the quit | **0 of 60** |
| the same, waiting 3 s, with the trace switched on | **18 of 100** (6 of 40, 12 of 60) |

18 % is what a 250 ms timer gives for a gap of about 45 ms, and it is the range seen in the walks (1 to 4 of 10). In 25 runs under the catcher,
the 2 that crashed were the 2 with rayon threads still yielding at the unload; in the other 23 all 16 were asleep. `RAYON_NUM_THREADS=5` leaves
5 threads instead of 16 (3 of 3), so it is the global pool and not the tile pool.

## Fix

`lib.rs`, `on_stage_init`: on Windows, outside the editor, the library asks Windows to keep it mapped until the process ends
(`GetModuleHandleExW` with `PIN`). One call; it covers every thread of ours, the ones nobody has found included. `on_stage_deinit` still
waits for running work as before. The editor is left out because its extension reload has to replace the file (checked: there the library
is unmapped as before, `logs/editor.txt`).

| Run | Before | After |
|---|---|---|
| headless, as it is | 14 of 140 | 0 of 240 |
| headless, trace on | 18 of 100 | 0 of 180 |
| `fgui2_walk` tablet | 1 of 6 (2 of 10 and 3 of 7 in the check of block C) | 0 of 8 |
| `fgui2_walk` desktop | 0 of 4 (1 of 10 there) | 0 of 4 |
| real app closed by its window, trace on | 1 of 20 | 0 of 19; one close was dropped by the engine, see below |

The windowed numbers alone are too few to prove anything; the headless ones and the check below do. The headless rows hold three rounds of
20 in turn, before and after. The "after" rows: 180 and 120 headless runs and the 20 window closes used the first version of the fix (the same call from a
helper in `lod_worker.rs`, a0bacee04); 60 and 60 headless runs and all walks used the final one.

Check: `python -I cartalith-native/tools/exit_check.py --proj <copy>/godot-project --scratch DIR`, one run of a few seconds. It does not wait for a
crash: it fails when the library is unmapped with threads inside its code. Old library: red 3 of 3 (16 threads). Fixed: green 3 of 3.
Mutant `no_pin` (the condition made false, rebuilt): red.

## Can a user lose work?

By this crash: no. It comes after the scene tree, every `WorldGen` and all of Godot's own levels are down. From reading the code:

- Save, Save and exit, and the autosave run on the main thread; the quit comes after the write returned.
- Settings are written when they change, on the main thread. The picture library is flushed in `DccApp._exit_tree`.
- A running export's threads are joined when its `WorldGen` goes; a running generation is joined by `EngineBridge._exit_tree`.
- The trace writer writes each line as it comes, unbuffered, so at most the last line of a log is cut.

One narrow gap beside it, read and not run: `flush_library_store` returns at once while `bridge.generating` is true, and its 1.5 s timer does
too. A picture imported less than 1.5 s before a generation, with the app closed during that generation, would not be in the library.
Not changed.

## Does it happen to a user?

Yes, seldom. `tools/close.py` starts the real app (no probe) and closes it with the window's own close message, as the title bar's x does; the menu and the
back key end in the same `get_tree().quit()`. With the trace on, 1 of 20 closes crashed, in the trace writer. With the trace off, 0 of 3, with the 16
rayon threads there each time: then it needs a close within a moment of heavy work. A long session makes it no likelier by itself; a
trace left on does. The user sees nothing but, at most, a Windows error report.

## The window close that did nothing: an older, separate fault, not the fix

Run 20 of the first closes was still running 60 s after the close. **Godot drops the title bar's close while the window has an exclusive child** (`Window`,
`WINDOW_EVENT_CLOSE_REQUEST`: "has an exclusive child, can't get events until child is closed"; the same lines in 4.5 and 4.8), and the welcome screen is an
`AcceptDialog`, exclusive by default. `DccApp._close_requested` is never called. That run had met the welcome screen: its log ends with the error line
`open_welcome` prints under an empty APPDATA, and the catcher shows no shutdown. The other closes came before the screen was up.

| Close, 2 s after the welcome screen is up (`tools/close3.py`) | Ended |
|---|---|
| old library | 0 of 3 |
| fix | 0 of 3; on the merged tree 0 of 2 |
| old library, the same screen with `exclusive = false` (scratch copy) | **4 of 4, in 0.5 s** |

The main thread does not hang: it runs its idle loop (0.1 to 0.2 s of processor time in 10 s; stacks in `logs/stacks_not_ended.txt`), the window answers messages, and
Escape, which closes the welcome screen, followed by a new close ends the app (8 of 8 tried; the first three runs, on the old library, were made before the script tried it). `IsHungAppWindow` says "hung" for this window even
before the close, also in the 4 control runs that ended at once, so it means nothing here.

So the title bar's x does nothing while the welcome screen, or by the same rule any exclusive dialog, is open. Not changed here: it is not the crash, and it is
a choice (`open_project_dialog.gd` says of the welcome "Nothing about this is a gate").

**48 closes at six moments** (0.5 to 5.8 s after the window is up, trace on, `RAYON_NUM_THREADS=3`, other lanes building):

| Library | Ended cleanly | Crashed (all in the trace writer) | Dropped, welcome screen up |
|---|---|---|---|
| old | 19 | **3** | 2 |
| fix, merged tree | 23 | **0** | 1 |

Every close sent before the welcome screen was up ended the app, within 7 s; every one sent after it was dropped, with either library.

## Excluded

- GDScript lambdas, deferred calls, sub-windows, late GPU resources: every caught fault is in a thread of our library, after Godot's own teardown.
  This does not prove those free of faults of their own; none was seen.
- `lod_worker`, the markers' job, exports, the assistant's stream: none of their threads was alive at the unload in any run logged here.
- The Fennara addon in the project copy: no thread with its code at its unload, in any run.
- Godot itself: freeing an extension at exit is what it documents. No issue to report.

## Not run, and limits

- `cargo test --workspace` (this lane builds the library only). Run: `layering` (13) and `stage_graph` (14), both green; the first holds the
  line ratchet that made the pin move out of `lod_worker.rs`.
- Merged with `a7d3bc882` and rebuilt: `exit_check` green 4 of 4 and red on the mutant; headless with the trace on 0 of 60 (old library in turn: 3 of 40), as it is 0 of 60; `fgui2_walk` tablet and desktop clean, one each; `layering` and `stage_graph` green.
- The release build and an exported app: same code path, not run. Linux and Android: not looked at; the call is Windows only.
- In the editor (also `--import`) the old rare crash is still possible.
- The machine was fully loaded by other lanes, which raises the rayon rate. Before and after ran in turn, under the same load.

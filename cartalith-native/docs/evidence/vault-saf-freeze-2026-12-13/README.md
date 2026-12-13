# The large-vault freeze on Android, 2026-12-13

Row: `OUTSTANDING_WORK.md` "Vault and save format", the freeze and the "Save refused: not found" rows, from the Pad's
third pass (`../device-pad-2026-12-12/README.md`, findings 1 and 2).

## What was found (desktop stand-in; no device was reachable)

SAF cannot run on a PC, so `godot-project/tools/saf_fs_driver.gd` answers the SAF driver contract from a real folder and
counts every call; the vault is connected through the real handler and the real Rust `SafVaultProvider`
(`vault_connect_saf`). `tools/vault_io_count_drive.gd` then runs the Pad's actions in the real shell (desktop form) on a
210-note scratch vault (10 region folders of 20 notes plus 10 at the top; made by `_vsafcache_probe.gd`). A read-caller
trace (a temporary `get_stack()` in the stand-in, not committed) named three causes, all O(notes) per action:

1. **`vault_saf_handler.gd::_resolve` listed every folder on a note's path, fresh, for every op**, and `list` walked the
   whole tree. A read or a stat of one note cost depth (3 here) folder listings; Android's provider builds each listing
   by stat-ing every entry of the folder, which is where `com.android.externalstorage` spent its 60-69 % CPU.
2. **`vault_window.gd::open_browse` and `open_for` cleared the private-badge answers** (`privacy().clear()`), so every
   Browse, note open and place view re-read every note's frontmatter (`_badge_tree` -> `vault_private_marks`): 211 reads.
3. **Unlinked mentions read every candidate note, three times per note open** once the backlink index is built
   (`_build_browse_backlinks` and the side panel's two builds -> `vault_file_mentions`): ~600 reads.

## Before and after (the drive's own lines, `drive_before.txt`, `drive_after.txt`)

`children` = folder listings asked of the provider, `read` = notes opened. "Before" is origin/main `dc91ba6d`'s five
shell files in the same scratch copy (the before run predates the drive's last three checks).

| Action | before children / read | after children / read |
|---|---|---|
| Browse, first open | 670 / 214 | 0 / 214 (the tree was walked once at connect: 12 listings) |
| Browse again | 670 / 214 | 0 / 3 |
| Open a note | 700 / 216 | 0 / 5 |
| Type and Save now | 20 / 3 | 17 / 3 (the guarded atomic write: O(path depth), cache off) |
| Open another note | 696 / 216 | 0 / 5 |
| New-note form (a place's view) | 679 / 211 | 1 / 0 |
| Create | 107 / 11 | 5 / 11 |
| Refresh index (a person's whole-vault request) | 1955 / 432 | 0 / 432 |
| Back to the front, open a note | 2391 / 796 | 13 / 610 (one fresh walk, badges and that note's mentions decided once) |
| First open of a note with the index built | 2499 / 832 | 0 / 213 (its mentions confirmed once, then memoised) |
| Open a note already seen | 2391 / 796 | 0 / 9 |
| That note again | 2499 / 832 | 0 / 9 |

Bar (the brief): an action asks O(1) listings, not O(notes). Met: after the fix every action but a write asks 0 or 1
listing, a write O(path depth), and a whole walk happens only at connect, on a return to the front, or on the person's
Refresh. Reads: an open is 5 to 9 notes, except the first open of each note per vault state (mention candidates, which
the engine narrows by word fingerprint; on this vault every note is a candidate, the worst case).

## Fix

- `vault_saf_handler.gd`: the listing cache (`_kids`, `_children`, `_mutate`, `_retry_fresh`, `forget`, `generation`).
  Text and modified times are never cached: `read` and `meta` reach the provider, so the conflict and deleted-note
  banners fire as before (probe B1, B2; drive "a save over a deleted note is refused as missing").
- `vault_saf_connect.gd::forget_listings`, called by `app.gd::_notification` on `NOTIFICATION_APPLICATION_RESUMED` and
  by the vault window's Refresh index / Rebuild.
- `vault_window.gd`: the private badges are kept across opens; cleared on a return to the front (`app.gd`) and Refresh.
- `engine_bridge.gd::vault_file_mentions`: memoised per note on an Android vault, keyed on the handler's `generation`.
- Finding 2 ("Save refused: not found" after Recreate): not a stale id. The Save press that found the note deleted
  wrote that line to the status bar, which the Pad's vault window covers, and nothing replaced it after Recreate. Now
  Recreate writes "<name> recreated with your text." (drive check; mutant M4 reproduces the Pad's exact line). The next
  save after Recreate is accepted (probe B4).

Ceiling (documented in the handler): a note added by a sync client while Cartalith stays in front is listed only after
the next return to the front or Refresh index (probe I6a pins it); a read of that path finds it at once (I1). The same
holds for the badges and the mention lists, which are display only.

## Proof

- `_vsafcache_probe.gd` (headless; `--vault <scratch>`): 21/21. Mutants `probe_mutants.py`, output `probe_mutants.txt`:
  six, all red.
- `tools/vault_io_count_drive.gd` (real shell, desktop): PASS after, 13 failures before. Mutants `drive_mutants.py`, output
  `drive_mutants.txt`: four, all red (badges cleared on open, memo off, no forget on resume, no Recreate status).
- The existing SAF probes re-run headless on the final tree (see the STATUS entry for which).

## Not done: the Pad

The Pad (192.168.1.22:44999) did not answer `adb connect` or ping at 01:20 and again at about 02:10 (2026-12-13); mDNS
listed only the 6T. No APK was built, nothing was installed, and the owner's vault and Syncthing were not touched. The
device timing of each action on the owner's vault is owed (the brief's steps: `svc power stayon true`, a test folder
`_cartalith_test_<date>`, Syncthing checked before and after, the folder deleted at the end).

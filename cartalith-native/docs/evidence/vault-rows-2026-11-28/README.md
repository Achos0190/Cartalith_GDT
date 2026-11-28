# Vault rows, 2026-11-28 (OUTSTANDING_WORK.md "Vault and save format")

Three rows: a refused vault connect shown in the window, VE-4's SAF side, and TL-5's arm64 town. STATUS.md has the entry;
this folder has the evidence. Nothing here was run on a device.

## Files
- `mutants.py` (GD mutants: the headless `write` ones run on a full scratch copy, the windowed ones on the drive launcher's
  scratch root), `mutants_write_result.txt`, `mutants_drive_result.txt`; `mutants_rust.py` and `mutants_rust_result.txt` for
  `town_freeze/diff.rs`.
- `tl5_urban_js_libm_swap.txt`, `tl5_urban_1ulp_perturbation.txt`, `tl5_adapter_libm_swap.txt`: the libm experiment (the
  experiment code was temporary and is not in the tree; the sites and bit meanings are in each file's header).
- `tl5_detail_run.txt`: the new `detail` on a real "changed" (the same world with `urban_parallel_streets` flipped).
- `frames/`: refusal on desktop, tablet and phone; the conflict banner raised by a focus-in.

## Row 1: refusal in the window
`tools/vault_refusal_drive.gd`, real shell on three forms, the REAL `vault_saf_android.gd` over the mocked Java of
`tools/saf_fakes.gd` (moved out of `_vaultpadsaf_probe.gd`; only `prepare()` is replaced). Controls: the engine's own refusal
text DOES quote `content://...` (so stripping is exercised); a good folder binds and the note is gone. Also proves
`SafConnect.friendly_name`: a vault stored under an address as its name is drawn by its folder name while connected and
while only known. A first run found the address drawn in "known to this project" and in the connection header: fixed.

## Row 2: VE-4 SAF side
`_vesafwrite_probe.gd` (headless, 29 checks): atomic write, cut-off write leaves the original byte for byte, the swap undone
on a refused rename, no-rename provider keeps the new text in the temp, stale temp replaced, new note deleted on failure,
a provider that ignores truncate cannot leave a tail, read-only refusals (write, move, folder move, `can_move`), connect
warning, and the real Rust provider mapping a deleted note to kind "missing". `tools/vault_focus_drive.gd` (real shell,
three forms): the focus-in check on unchanged / clean / typing / deleted, through the real `NOTIFICATION_WM_WINDOW_FOCUS_IN`.

## Device-check lines (not testable here)
1. `ContentResolver.openOutputStream` on a real provider for the temp sibling, and `DocumentsContract.renameDocument` of
   the note to `.<name>.cartalith-bak` then the temp to `<name>`: whether the provider allows a dot-name and renames over
   the same folder (external storage does; a cloud provider may not, and then the in-place fallback runs).
2. A read-only grant: `isWritePermission()` false on the persisted permission. Needs a folder shared read-only.
3. The focus check on a note edited by another app (Files, a sync client).
4. The refusal text on the 6T and the Pad after revoking the folder in Android settings.

## Row 3: TL-5 arm64 town
See STATUS.md and OUTSTANDING_WORK.md. Short form: the cause was not found; every std-libm site was ruled out on x86 by
swapping to jsmath and by one-ulp moves; the report now names the first differing member, so the next APK settles it.

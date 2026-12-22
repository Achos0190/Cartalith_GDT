# R1.5 FX-09a and FX-09c: zip and the zstd family

Branch `r1.5-fx09-zip` from `cbbc4b51`, 2026-12-21. Two steps: FX-09c (`Cargo.lock` only), then FX-09a (four `Cargo.toml`
requirements, `Cargo.lock`, and the call sites zip 9 no longer compiles with). No fixture and no record was re-recorded.

## Versions

| Crate | Before | After FX-09c | After FX-09a | Why this one |
|---|---|---|---|---|
| zip | 8.6.0 | 8.6.0 | **9.9.0** | patched ranges in the advisory database: 0367, 0368, 0369, 0429, 0545, 0546, 0547 `>= 9.0.0`, 0548 `>= 9.0.5`. 9.10.0 was three days old; it read and wrote the corpora below exactly as 9.9.0 did |
| zstd | 0.13.3 | 0.13.5 | 0.14.4 | 0391: `^0.13.4` or `>= 0.14.3`; zip 9.9.0 needs `^0.14.4` |
| zstd-safe | 7.2.4 | 7.4.1 | 8.3.0 | 0398, 0403: `^7.4.0` or `>= 8.2.0` |
| zstd-sys | 2.0.16+zstd.1.5.7 | **2.1.3+zstd.1.5.7** | 2.1.3+zstd.1.5.7 | 0410: `>= 2.1.2`. 2.2.0 bundles libzstd 1.6.0; 2.1.3 keeps the 1.5.7 the app already shipped, so raster bytes cannot move |

Sources: RustSec advisory-db commit `068bac9` (2026-12-21, the copy `cargo deny` fetched) and the crates.io index, both read
on 2026-12-21. Carried along by zip: constant_time_eq 0.4.2 -> 0.6.2, lzma-rust2 0.16.5 -> 0.25.0, ppmd-rust 1.4.0 -> 1.6.0,
typed-path 0.12.3 -> 0.13.0; new nix 0.32.0 (not built for Windows or Android) and zeroize_derive 1.5.0.
OG-6 does not apply: a published version clears all eight.

The lock file alone holds zstd-sys at 2.1.3. A plain `cargo update` takes 2.2.0 (libzstd 1.6.0); read GT-save before accepting that.

**Were we exposed?** Not through any call found: the workspace never calls `ZipArchive::extract`, `ZipStreamReader` or a
`*_decrypt` reader, does not enable `legacy-zip` or `seekable`, and does not build for wasm32. Every read goes through
`by_index`, `by_index_raw` or `by_name` into memory.

## Gates

| Gate | FX-09c | FX-09a (final tree) | Log |
|---|---|---|---|
| GT-save io route | HIT, 4 passed | HIT, 4 passed | `logs/gt_save_io_step_*.log` |
| GT-save app route (headless probe, scratch copy and APPDATA) | HIT | HIT | `logs/gt_save_app_step_*.log` |
| Compressed bytes (`RESAVE_GATE_DECOMPRESSED_ONLY` **not** set) | equal | equal | same |
| GT-deny | 12 -> 8 advisories | **0, `advisories ok`**; 3 duplicate and 15 wildcard warnings, as before | `logs/deny_{before,c,a}.txt` |
| GT-par | not run | HIT: 7625 passed, 0 failed, 238 ignored, 84 binaries; names against R0: 23 added (all from R2-0), 0 gone | `logs/final_gates.log` |
| GT-world | not run | HIT: 420 lines, `a24bdcc1...` | `logs/gt_world_wdig.txt` |
| GT-bench CPU | not run | HIT: `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235` | `logs/gt_bench.txt` |
| GT-export | not run | HIT: `0ed3a02f77429031` over 12 | `logs/gt_export.txt` |
| GT-layer | not run | HIT: 13 passed | `logs/final_gates.log` |
| GT-lint | not run | HIT: completes as configured; 988 unique capped (R0 991). The 4 not in R0 are in three R2-0 files this lane did not touch | `logs/clippy_vs_r0.txt` |
| `cargo tree -d` | - | one zip, one zstd, one zstd-safe, one zstd-sys | `logs/cargo_tree_d.txt` |
| Android `arm64-v8a` compile of `cartalith-io` and `cartalith-assets` | - | builds (not run on a device) | - |

GT-coast, GT-switch, GT-base and GT-frame were not in this lane's brief and were not run.

After the final gates only a comment in `cartalith-io/Cargo.toml` and this folder changed.

## Compatibility, beyond GT-save

- **Differential reader** (`tools/zdiff_main.rs.txt`): zip 8.6.0 and 9.9.0 in one program, the same archives through
  `by_index_raw`, `by_index` and `by_name`; name, method, sizes and content digest compared. 151 archives, 1595 entries: the
  repository's fixtures (repeated across worktrees), app saves found under `C:/cw`, archives made by Python, PowerShell
  `Compress-Archive` and bsdtar (`tools/corpus_tools.py`), hostile ones, and one per extra-field shape
  (`tools/corpus_extra_fields.py`). 11 differ (`logs/zdiff_8.6.0_vs_9.9.0.txt`):
  - **Refused now, opened before (1):** an entry whose data is longer than its declared size. zip 9 stops at the declared size.
    No writer in the workspace makes one.
  - **Opened now, refused before (6):** archives with a malformed timestamp, NTFS or Unicode-path extra field. The names and
    bytes read are the plain header's, and the path checks run on them as before.
  - **Name decoding (4):** names not flagged as UTF-8 now decode as UTF-8 when valid, otherwise CP437, and `by_name` finds them.
    A member of that kind that the project reader did not recognise was dropped silently before; it is now carried.
- **Still refused:** bad CRC, truncated, no central directory, encrypted, unknown method, not a zip. Traversal names are
  refused by our own `unsafe_path_reason` and oversized entries by our own limits, neither of them zip's; their tests pass unchanged.
- **Writer:** the same 12 entries (Zstd, Deflated and Stored, non-ASCII names, fixed date) give byte-identical whole archives
  from 8.6.0 and 9.9.0 at Zstd levels 1, 3, 9 and 19, and 8.6.0 reads what 9.9.0 wrote, so an older build can open a new save.
  Packs, region tiles, slippy tiles and the atlas all go through `cartalith_assets::zip_store`, which uses only those options.
- **Headers:** the three app re-saves match those of the FX-09c build field by field except the clock (`tools/hdr.py`).
- **Godot's `ZIPReader`** gives the same names, lengths and MD5 for all 58 non-raster members of the three re-saves and the
  reference pack before and after FX-09a (`tools/zipread.gd`, `logs/zipreader_step_a.txt`). The gallery in the real shell was
  not opened: this lane ran headless.

## Code zip 9 forced

`ZipFile::name()` returns `ZipResult<Cow<str>>` and `file_names()` yields the same. Product code: `cartalith-assets`
`archive.rs` (`read_pack_entries`) and `pack_import.rs` (`read_pack_entries_limited`, an undecodable name refuses the pack),
`cartalith-io` `project.rs` (`read_tree`'s name list). Everything else is test code, including `cartalith-godot/src`
`lib.rs`, `lod_bridge.rs`, `lod_worker.rs` and `project_bridge.rs`: only `.unwrap()` after a name read.

## Mutants (`tools/io_mut.py`, `logs/mutants.log`)

Lane C's four io-route mutants re-run on zip 9.9.0, plus `zstd_level_4`, which changes only compressed bytes: 5 of 5 KILLED.

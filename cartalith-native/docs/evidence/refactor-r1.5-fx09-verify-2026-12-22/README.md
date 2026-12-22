# FX-09a and FX-09c, independent verification

Tree checked: `r1.5-fx09-zip` (`1cc51945`) merged on `e167ae88`, merge `559f9f6d`, no conflict. Old side: `926d06b9` (zip 8.6.0).
Verdict: **MERGE**. No save that opens today from a real writer stops opening, and none opens differently without a warning.

## How old and new were compared

`tools/v09dump.rs.txt` is one program over the product's own readers (`read_project`, `read_height_samples`, `read_document`), which also
saves again what it opened. `tools/v09pack.rs.txt` does the same for both pack readers. Each was built once in the `926d06b9` tree and once
in the merged tree (as an untracked example), given the same archives, and the outputs were diffed.

| Input | Archives | Result |
|---|---|---|
| 55 distinct real archives: every tracked fixture, every version in git history, probe saves under `C:/cw` (no owner save) | 55 | 0 differences |
| own corpus, `tools/corpus.py` | 130 | the differences below, nothing else |
| every byte of 5 saves set to up to 10 other values, every truncation, and 7 x 40 000 random edits (`tools/rf.py`) | 451 391 | 0 panics; 0 cases where the world differs without a new warning (`logs/fuzz_totals.txt`) |
| saves written by the new build, read by `926d06b9` | 102 + 3 app re-saves | equal contents |
| the same project written by both builds | 101 | 80 identical but for the clock; the other 21 are exactly those whose carried members differ |
| 6 GiB archives and `large_file` members, each version reading the other's (`tools/z64_main.rs.txt`) | 4 | all read |

## Every difference

| Shape | 8.6.0 | 9.9.0 | Can a real user file show it? |
|---|---|---|---|
| member longer than its declared size (or declared 0) | read | heightmap or manifest: save refused; other members: skipped with a warning | only a damaged file or a writer that never fills in the size. Our writer and the HTML app's `zipStore` always declare it |
| **end record with a non-zero disk number, or unequal member counts** (not in the lane's list) | opened | refused, "Multi-disk ZIP files are not supported" | only a damaged file |
| ZIP64 field holding values the header does not mark | opened | refused | seen only by damaging a ZIP64 archive; a save under 4 GiB has no ZIP64 fields, and a 6 GiB one from 8.6.0 reads |
| malformed timestamp, NTFS or Unicode-path extra field | refused | opened, plain header name, path checks still run | yes, and it is a gain |
| member name not UTF-8, or UTF-8 without its flag | silently dropped from a project | carried and saved again as UTF-8 | **yes**: a save unpacked and re-zipped by Explorer or Windows `tar` with a non-ASCII file added. A gain |
| **carried member with a name over about 65 400 bytes** (not in the lane's list) | re-saved | the next save fails | no: Windows names stop far below that |

Same in both: ZIP64, data descriptors, duplicate names, comments, prefix junk, Zstandard levels -5 to 22, checksums, several frames, 128 MiB
windows, wrong CRC, truncated directory, backslash names, `..`, absolute paths, drive letters.

**One undecodable name cannot refuse a save.** zip 9 `ZipFileData::name` takes UTF-8, else CP437, and `to_char` maps all 256 bytes; the only
error branch needs all-ASCII bytes that are not UTF-8. A save with one member per high byte (128 names) opens and re-saves.

## Mutants (`logs/mutants.txt`)

| Mutant | Result |
|---|---|
| pack path check skipped | KILLED |
| pack name changed | KILLED |
| wrong CRC accepted, save reader | **SURVIVED** the `cartalith-io` and `cartalith-assets` tests |
| wrong CRC accepted, pack reader | **SURVIVED** |
| non-ASCII carried names dropped again | **SURVIVED** |
| pack `take` limit removed | SURVIVED; zip 9 now stops at the declared size, which is checked first |

The three bold ones are missing tests, not defects.

## Also measured

- zstd-sys 2.2.0 (libzstd 1.6.0) in place of 2.1.3: 0 of 189 members changed a compressed byte. `cargo update -p zip` leaves zstd-sys alone;
  a plain `cargo update` moves it.
- Not caused by FX-09, in both builds: `read_entry_bytes` reserves the size the archive declares, so a damaged ZIP64 size aborts the process
  ("memory allocation of 2251799813685388 bytes failed").

## Gates on the merged tree (`tools/gates.sh`, `logs/gates.txt`)

| Gate | Result |
|---|---|
| GT-par | 7 625 passed, 0 failed, 238 ignored, 84 binaries; doctests 1/0/2; names 23 added, 0 gone |
| GT-save io route / app route | 4 passed / 1 passed (51, 20 and 18 members), compressed bytes compared |
| GT-world | 420 lines, `a24bdcc1abe33e8a407d939fc283c45db692c86b66c97bfbc7f649da9db7cb7b` |
| GT-bench CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235 settlements=43 ways=60` |
| GT-coast `b1;c9` | 30 of 30 digests equal R0's row for the same world, seed and arm |
| GT-switch | the four R0 sha256 |
| GT-export | `0ed3a02f77429031` over 12 |
| GT-layer | 13 passed |
| Clippy | completes as configured; 988 unique capped against R0's 991; the 4 new are in R2-0 test files FX-09 does not touch |
| `cargo deny check` | `advisories ok, bans ok, licenses ok, sources ok` (advisory-db `068bac9`) |
| `savereopen` headless | PASS, as R0 |
| `exportdialog` | desktop and tablet: 54 check lines equal R0's, paths and times normalised, with the same 5 red lines. **Phone not run**: other lanes held the window lock for over 40 minutes |
| Android arm64 | `cargo ndk -t arm64-v8a check --locked -p cartalith-godot`: rc 0, zstd C code compiled (not run on a device) |

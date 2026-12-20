# Chronos blocks in the owner's vault: scan and import on the PC and the 6T, 2026-12-20

Owner request, 2026-12-20: *"my vault has several chronos timeline blocks; make sure this scan and import works on all
devices (check first)."* A check, not a fix: nothing in the app was changed. Build under test: the branch head
`a82b4f0c` for the PC (own debug DLL, `C:/cw/cvc_target`), and the installed v.26.12.16-001 on the 6T (not reinstalled).
The Pad was not used (another lane checks it).

**Privacy.** The owner's vault was copied whole (all 206 files) to a scratch folder and only the copy was read; the
original was never written or opened by the app. Nothing of any note's text is quoted here beyond paths and counts, and
**no frames are committed**: the strip and prompt frames show the notes' own period names, and this repository is pushed
off the machine. Every frame was opened and read when taken (desktop 1600x900, tablet 1700x1000, phone 450x975, the 6T).
The scratch copy, the synthetic folder and the phone's folder are deleted.

## 1. What is in the vault (counted independently of the app)

`count_chronos_fences.py` (Python, a regex over the raw bytes, **not** `chronos::parse`) over the copy of the folder the
app has bound (`markdown_vault.json` `binding`, read-only): **190 `.md` notes, one fenced `chronos` block, in one note.**

| Note | Blocks | Item lines | Flags | Other |
|---|---|---|---|---|
| `1. World Manifest/Timeline/Timeline Summary.md` | 1 | **21**: 16 `-` events (one is a `YYYY-MM` date), 4 `@` periods, 0 `*` points, 1 `=` marker | 2 `>` lines (a `DEFAULTVIEW` and an `ORDERBY`) | LF line ends, no BOM, no front matter, fence is exactly three backticks and `chronos` at column 0, closed, no line that is not an item, a flag or blank |

- **The owner's "several chronos blocks" is not borne out by this folder.** One block. The same count over every `.md` in
  the whole Obsidian vault above it (267 notes outside `.obsidian`, `.smart-env`, `.trash`;
  `count_obsidian_root_md_only.txt`) is the same one block. The other fences in the vault are `json`, `all`, `leaflet`,
  `ebss`, `consider`: none is a near-miss spelling of `chronos` (no `Chronos`, `~~~chronos`, `chronos title=`, indented
  or callout form anywhere), and no note has a BOM, CRLF line ends, a tilde fence or a fence inside a callout. If the owner
  has several blocks, they are in a vault this PC does not bind (the Pad's, or a folder not yet connected); say where and
  the same drive runs on it.
- The scan finds one more candidate that is not a chronos block: `1. World Manifest/EBSS Home.md`, **a dated table**
  (form F4, 9 events, years 4295..4649). It is correct behaviour (the table form is on) and is why the badge says 2 on the
  PC and 1 on the 6T (only the chronos note was pushed there).

## 2. PC: the scan, the import and the strip, three forms

`godot-project/tools/chronos_vault_check_drive.gd` (new; extends `world_timeline_drive.gd`), run through the real shell by
`tools/fennara_drive.py` on each form with a scratch APPDATA, a fresh new world (seed 483920) and the scratch vault copy.
It counts the expectation itself with a RegEx (not the Rust parser), pages the scan like the strip does, compares per
note, presses the badge, opens the note's line in the prompt, picks "the world (its own timeline)" with real keys, presses
Import, and reads the strip. `drive_desktop.log`, `drive_tablet.log`, `drive_phone.log`.

| | desktop 1600x900 | tablet 1700x1000 | phone 450x975 |
|---|---|---|---|
| notes read by the scan | 190 of 190 | 190 of 190 | 190 of 190 |
| chronos candidates / blocks (expected 1 / 1) | 1 / 1 | 1 / 1 | 1 / 1 |
| events in the candidate (expected 21), skipped lines | 21, 0 | 21, 0 | 21, 0 |
| years of the candidate | 3000..4769 | 3000..4769 | 3000..4769 |
| badge (candidates incl. the table) | 2 | 2 | 2 |
| import onto the world: rows | 21 (4 period, 16 event, 1 marker), no entity | same | same |
| decision | import, onto the world | same | same |
| strip count line | "4 periods", track 3000..4769 | same | same |
| strip canvas | 4 bands, 17 events (16 + the marker; 7 of them ranges) | same | same |
| save and reopen | the 21 rows stand | same | same |
| checks | 20 passed, 0 failed | 20 passed, 0 failed | 20 passed, 0 failed |

The periods draw as bands (4), the 16 events and the marker as marks on the track, the track widens to the note's years
(`tl_range()` 3000..4769, `from_world`), and the note is unchanged afterwards. The vault has 0 `*` points, so a point from
this vault was not exercised; points are exercised by the synthetic folder below (`crlf.md`) and by the older
`world_timeline_drive.gd`.

**Positive control.** The drive's per-note comparison (`items == expected and skipped == 0`) must go red when the scan
reads fewer items than the file holds. The windowed mutant run (a copy of the vault with one block line made unreadable,
`- [43x4~4323]`, through `CVC_VAULT`) was queued but **never ran**: another lane held `C:/cw/.win_lock` for over 25 minutes
and the queued run was stopped. What was run instead, headless and without the window: the Rust scan itself over the
original copy and over that mutated copy (`cargo test -p cartalith-vault --lib ct0_corpus_pass_over_a_real_vault -- --ignored
--nocapture`, `CARTALITH_CT0_VAULT` set): the original note reads **21** events (3000..4769), the mutated one **20**, against
the 21 item lines the independent count sees, so the comparison would fail on the mutant. That is evidence for the
comparison's input, not a run of the drive on the mutant.

## 3. 6T (build v.26.12.16-001, scratch folder on the phone)

Only the note that holds the block was pushed (`/sdcard/CartalithChronosScratch/1. World Manifest/Timeline/Timeline Summary.md`,
14 432 bytes, md5 identical to the copy), connected through the system folder picker ("Allow Cartalith to access files in
CartalithChronosScratch"; the app logged `[vault-saf] connect ok`), a new scratch world generated on the phone, then
Menu > Story > Timeline. The frames are read, not committed.

| | result |
|---|---|
| vault window after connect | "Connected - CartalithChronosScratch"; searching "Timeline" lists the note by path, so the SAF listing and the note both reach the app |
| scan, **after the app was relaunched** (vault restored at start, world generated after) | strip says "1 vault timeline new"; the prompt lists "Timeline Summary . 21 events . 3000 to 4769" (PC: 21, 3000..4769) |
| import onto "the world (its own timeline)" (Import..., row 0 of the entity list, Import) | "Imported to the world's timeline: added 21, already on the timeline 0"; "decided: import" |
| strip after Done | "All 61 events" (44 the world's own + 17 non-period rows) and four period bands, the track spans 3000..4769; PC reads 17 events and 4 bands |
| **scan after connecting the vault in the running session** | **FAILED, twice: no badge.** Run 1: world generated, vault connected through the picker, then the strip opened; no "vault timeline new" while it was watched, and none after closing and reopening the strip. Run 2 (the owner's order): world, strip open at L1, then connected; no badge while it was watched. The relaunch in between shows it works once the vault is restored at start |

That in-session failure is the **same symptom as the 6T pass of 2026-12-13 (defect 5)**, whose fix (`add_vault` puts the
connected vault first; the shell's scan retries on "no vault is connected") was proved on desktop, tablet and the phone
form on the PC (the badge came after the connect) and never on the device. The PC drives above do not show it because they
connect with `vault_connect` (a path); the device connects with `vault_connect_saf`. What is known: the SAF vault is
connected and lists its note (frame of the vault window's search), the engine call `timelines_scan` finds the note after a
relaunch, and the strip's scan (`ChronosItems._start_scan`) does not surface it in-session. What is **not** known: why.
Candidates read from the code, none tested: (a) `timelines_scan` gates on `self.vault.is_bound()`, which for a SAF vault
asks the handler `available` (`SafVaultProvider::available`); an in-session handler may answer false there while `list`
works; (b) the scan loop's timer dies while the ladder is out of the tree (`_start_scan` returns without rearming when
`is_inside_tree()` is false) and nothing restarts it after a connect (the vault window never calls
`ChronosItems.vault_changed`); (c) a scan error other than "no vault" sets `done` for the whole session. Telling these
apart needs a logcat line per scan call on a device build.

## 4. What the scan does with odd fences (synthetic folder, information not checks)

18 small notes written by the drive into a scratch folder and scanned on the PC (`drive_desktop.log`, the `EDGE` lines).
**None of these shapes occurs in the owner's vault** (section 1); they say where the parser stops. Whether Obsidian's own
Chronos plugin would draw each is recalled from CommonMark, not tested.

| Note | Found | Cause, at the symbol |
|---|---|---|
| CRLF line ends, front matter before the block, fence indented 3 spaces, in a list item, two blocks in a note, trailing spaces after `chronos`, `` ``` chronos `` (space before the word), an empty block, 3 000 items in one block | found as expected (the two blocks as ordinals 0 and 1; the empty block as a candidate with 0 events) | `chronos::parse` and `timelines::detect_forms` trim each line and read a fence as 3+ backticks then exactly `chronos` |
| fence indented 4 spaces | **found** (CommonMark: an indented code block, no fence; Obsidian would not draw it) | the same `trim()` drops all indentation |
| `~~~chronos` | **not found** | only the backtick is counted (`ticks = len - trim_start_matches('`')`) |
| `` ```chronos title=x `` (an info string) | **not found** | `line[ticks..].trim() == "chronos"` is an exact match |
| `` ```Chronos `` | **not found** | the same exact, case-sensitive match |
| `> ```chronos` (in a callout or quote) | **not found** | a quoted line does not start with a backtick |
| a block never closed | **not found** | `detect_forms` pushes a candidate only at the closing fence, while `chronos::parse`'s own doc says an unclosed fence runs to the end (so the two readers disagree) |
| a BOM before a first-line fence | **not found** | `str::trim` does not strip U+FEFF |
| a block whose lines include `[1200~]` (open end) and a `+` symbol | 7 of 9 lines read, 2 skipped (listed, not dropped) | `parse_line` accepts only `- @ * =` and a closed `[a~b]`; these two are inferred from the rules, not read from the output |

## 5. Open lines (also in `OUTSTANDING_WORK.md`)

1. **6T: a vault connected while the app is running raises no "vault timeline new" badge** (this pass, twice;
   2026-12-13 defect 5 on the same build line). Needs a diagnostic line per `_start_scan` outcome on a device build.
2. **Owner question:** where are the several chronos blocks? This PC's bound vault, and the whole Obsidian vault above it,
   have one. The Pad's vault was not read here.
3. **Parser edges** (section 4) are an owner decision, not a defect found in this vault: only the unclosed fence is a
   real inconsistency between two readers in the port.

## 6. Cleanup and disclosures

- The PC scratch copies (`C:/cw/chronos_scratch`: the vault copy, the md-only copy of the parent vault, the mutant copy,
  the synthetic folder) and the drive's scratch root are deleted; the worktree is removed.
- 6T: `/sdcard/CartalithChronosScratch` removed; the vault was disconnected in the app ("known to this project but not
  connected" is the app's own record and stays, as `_cartalith_test_2026-12-15` did); the scratch worlds were never
  saved (the app was stopped, `am force-stop` of Cartalith only). The phone was left on the launcher.
- Slips: the first launch after the phone woke from doze showed a black surface that did not come up (EGL_BAD_SURFACE in
  logcat) and was relaunched; two taps on the map while looking for a menu (no effect). No owner world was opened or
  touched on the 6T: every tap in the welcome list area was a fresh-frame "+ NEW WORLD".
- The owner stopped Dormi on purpose today, so no Dormi checks were made.

**Correction (verifier, 2026-12-20).** The 4-backtick fence is *not* read whole: `four_ticks.md` gives 1 event where the note holds 2. `timelines::detect_forms` re-wraps the body in a 3-backtick fence before `chronos::parse`, so a ```` ``` ```` line inside a ````` ```` `````-fenced block closes the wrapper early and drops the later events. A second disagreement between the two readers, beside the unclosed fence. The owner's block is a plain 3-backtick fence, so their vault is not affected.

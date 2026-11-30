"""IA-6 / IA-7 (Ruling IK): check four `tools/ia0_menu_dump.gd` runs against IA-3's and against each other.

    python -I ia7_dump_diff.py BEFORE_DIR AFTER_DIR

Each directory holds dump_desktop.txt, dump_tablet_wide.txt, dump_tablet_short.txt and dump_phone.txt (the launcher's
logs; `ia3_dump_diff.rows` reads them). BEFORE is IA-3's evidence (`docs/evidence/menu-reorg-ia3/`). Checks:
  1. every form: the same command ids before and after (0 id changes), each with the same text and path, except the
     short tablet bar's literal IA-7 moves below (New world… and New world from selection… File -> World, Fit world
     ☰ ▸ Window -> ☰) and the IA-6 rename of the Pins icon family's row; the accelerator count is unchanged; IA-5's Ctrl+B row (`IA5_ADDED`), landed in between, is the one allowed addition;
  2. the short bar's World menu lists, in order, exactly the desktop's File WORLD band (File's rows before "Open
     project…", Reset one stage's ten rows included) plus Generation pipeline, Sculpt and Seed & size…, and its File
     menu carries none of the band's ids;
  3. the phone's rows equal the desktop's minus exactly `PHONE_ABSENT` below (`MENU_REORGANISATION_PROPOSAL.md` 4.3,
     as `menus.gd::PHONE_ABSENT` codes it) plus exactly `PHONE_EXTRA` (4.3's phone-only row and the touch rows).
Literal tables, written from the proposal, never read from `menus.gd`. Prints `DIFF|...` and `RESULT|PASS` or
`RESULT|FAIL|n`; exit 0 or 1. Protects: `menus.gd::_build_world_band`, `_phone_omits`, `_build_fit_world_row`.
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).parent))
from ia3_dump_diff import ARROW, is_command, rows  # noqa: E402

FORMS = ["desktop", "tablet_wide", "tablet_short", "phone"]
# Short bar moves: id -> (old path, new path).
SHORT_MOVES = {10: ("File", "World"), 18: ("File", "World"), 67: ("☰" + ARROW + "Window", "☰")}
# IA-6 (P-12): the asset family "Points of interest" is "Pins"; its Icon families row (a list row) carries a live count.
RENAMED = {201003: ("Points of interest", "Pins")}
# IA-5 (`052fba23`, landed between IA-3's dumps and these): Edit ▸ Bookmark the selection, Ctrl+B, the one new command row.
IA5_ADDED = {1300: "Bookmark the selection"}
WORLD_TAIL = ["Generation pipeline", "Sculpt", "Seed & size…"]
# 4.3's absent rows, as (path, text) on the desktop.
CTX = "Window" + ARROW + "Context panel"
PHONE_ABSENT = {("Edit", "Context card"), ("Edit", "Cartwheel at the pointer"), ("Edit", "Previous context window"),
                ("Edit", "Next context window"), ("Preferences", "Open panels in their own window"),
                (CTX, "Pin to the current subject"), (CTX, "Follow the selection"), (CTX, "Reset panel")}
PHONE_ABSENT |= {(CTX, m) for m in ["City layout", "Economy", "Faith, culture & relations", "Here", "History", "Links",
                                     "Military", "Recent & bookmarks", "Routes & journeys", "Territory"]}
PEN = "Preferences" + ARROW + "Stylus" + ARROW + "Pen link (Stylo 2)"
PHONE_EXTRA_ROWS = {("Help", "Gesture reference…"), ("Preferences", "Handedness"), ("Preferences", "UI scale"),
                    ("Preferences" + ARROW + "Handedness", "Left"), ("Preferences" + ARROW + "Handedness", "Right"),
                    ("Preferences" + ARROW + "Stylus", "Pen link (Stylo 2)")}


def phone_extra_ok(k):
    return k in PHONE_EXTRA_ROWS or k[0] == PEN or k[0].startswith(PEN + ARROW)


def keyset(rs):
    return {(r["path"], r["text"]) for r in rs if r["kind"] != "readout"}


def main(bdir, adir):
    fails = []
    dumps = {}
    for form in FORMS:
        b, a = rows(pathlib.Path(bdir) / ("dump_%s.txt" % form)), rows(pathlib.Path(adir) / ("dump_%s.txt" % form))
        if not b or not a:
            fails.append("%s: empty dump (before %d, after %d)" % (form, len(b), len(a)))
            continue
        dumps[form] = a
        bid = {r["id"]: r for r in b if is_command(r)}
        aid = {r["id"]: r for r in a if is_command(r)}
        gained = set(aid) - set(bid)
        for i in sorted(gained & set(IA5_ADDED)):
            if aid[i]["text"] == IA5_ADDED[i]:
                print("DIFF|IA5_ADDED|%s|%d|%s|%s" % (form, i, aid[i]["path"], aid[i]["acc"]))
                gained.discard(i)
        if set(bid) - set(aid) or gained:
            fails.append("%s: command ids changed: lost %s, gained %s" % (form, sorted(set(bid) - set(aid)), sorted(gained)))
        moved = 0
        for i in sorted(set(bid) & set(aid)):
            o, n = bid[i], aid[i]
            if i in RENAMED and (o["text"].split("   ")[0], n["text"].split("   ")[0]) == RENAMED[i]:
                print("DIFF|RENAMED|%s|%d|%s -> %s" % (form, i, o["text"], n["text"]))
            elif o["text"] != n["text"]:
                fails.append("%s: id %d renamed %r -> %r" % (form, i, o["text"], n["text"]))
            if o["path"] != n["path"]:
                if form == "tablet_short" and SHORT_MOVES.get(i) == (o["path"], n["path"]):
                    moved += 1
                    print("DIFF|MOVED|%s|%d|%s -> %s|%s" % (form, i, o["path"], n["path"], n["text"]))
                else:
                    fails.append("%s: id %d moved %s -> %s" % (form, i, o["path"], n["path"]))
        if form == "tablet_short" and moved != len(SHORT_MOVES):
            fails.append("tablet_short: %d of the %d IA-7 moves seen" % (moved, len(SHORT_MOVES)))
        ab, aa = sum(1 for r in b if r["acc"] != "-"), sum(1 for r in a if r["acc"] != "-")
        ab += sum(1 for i in IA5_ADDED if i in aid and aid[i]["acc"] != "-")
        if ab != aa:
            fails.append("%s: accelerators %d -> %d" % (form, ab, aa))
        print("DIFF|FORM|%s|rows %d -> %d|command ids %d|accelerators %d" % (form, len(b), len(a), len(aid), aa))
    if "desktop" in dumps and "tablet_short" in dumps:
        d, t = dumps["desktop"], dumps["tablet_short"]
        band = []
        for r in d:
            if r["path"] == "File" and r["text"] == "Open project…":
                break
            if r["path"] in ("File", "File" + ARROW + "Reset one stage"):
                band.append(r["text"])
        world = [r["text"] for r in t if r["path"] in ("World", "World" + ARROW + "Reset one stage")]
        want = band + WORLD_TAIL
        print("DIFF|BAND|%d rows: %s" % (len(band), " / ".join(band)))
        if len(band) < 5 or world != want:
            fails.append("short World %r != File band + modes %r" % (world, want))
        band_ids = {r["id"] for r in d if r["path"] in ("File", "File" + ARROW + "Reset one stage") and r["text"] in band and is_command(r)}
        stray = sorted(r["id"] for r in t if r["path"].startswith("File") and r["id"] in band_ids and is_command(r))
        if stray:
            fails.append("short File still carries band ids %s" % stray)
    if "desktop" in dumps and "phone" in dumps:
        dk, pk = keyset(dumps["desktop"]), keyset(dumps["phone"])
        gone, extra = dk - pk, pk - dk
        print("DIFF|PHONE|absent %d (table %d)|extra %d" % (len(gone), len(PHONE_ABSENT), len(extra)))
        if gone != PHONE_ABSENT:
            fails.append("phone absent rows differ from 4.3: not in table %s; table rows present %s" % (sorted(gone - PHONE_ABSENT), sorted(PHONE_ABSENT - gone)))
        bad = sorted(k for k in extra if not phone_extra_ok(k))
        if bad:
            fails.append("phone rows not on the desktop and not declared: %s" % bad)
    for f in fails:
        print("DIFF|FAIL|" + f)
    print("RESULT|PASS" if not fails else "RESULT|FAIL|%d" % len(fails))
    return 0 if not fails else 1


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.exit(main(sys.argv[1], sys.argv[2]))

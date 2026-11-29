"""IA-3 / IA-4 (Ruling IK): diff two `tools/ia0_menu_dump.gd` runs and check the diff is exactly the move table.

    python -I ia3_dump_diff.py BEFORE.txt AFTER.txt FORM      (FORM: desktop, tablet_wide, tablet_short, phone)

A COMMAND row is a ROW line whose kind is item, check or radio and whose id is below 100 000 or in a list block
(200 000 to 211 999): those ids are persisted (pins, rebinds), so a moved row must keep its id. Rows that run nothing
(`_todo`, readouts, signposts: ids from 100 000, numbered in build order) and submenu parents (positional ids) are
compared by TEXT only. Every command id present before is classified as unchanged, moved (path changed), renamed (text
changed) or dropped; every id present after but not before is added. Each class is compared with the literal tables
below, written from `MENU_REORGANISATION_PROPOSAL.md` section 2 and 6.1 as Ruling IK answered them, so a stray move, a
lost id or a missing rename fails. Then the accelerators: the count before plus the three IA-4 keys, none used twice.
Prints `DIFF|...` lines and `RESULT|PASS` or `RESULT|FAIL|n`; exit 0 or 1. Must never read the moves from `menus.gd`.
"""
import sys

ARROW = " ▸ "


def rows(path):
    out = []
    for line in open(path, encoding="utf-8", errors="replace"):
        line = line.rstrip("\r\n")
        # The launcher's log reaches the file through a cp1252 console, so UTF-8 text arrives double-encoded
        # (one ellipsis as three cp1252 characters). Undo that when it applies; leave a line that is already clean.
        try:
            line = line.encode("cp1252").decode("utf-8")
        except (UnicodeEncodeError, UnicodeDecodeError):
            pass
        i = line.find("IA0|ROW|")
        if i < 0:
            continue
        f = line[i:].split("|", 7)
        out.append({"path": f[2], "id": int(f[3]), "kind": f[4], "state": f[5], "acc": f[6], "text": f[7]})
    return out


def is_command(r):
    return r["kind"] in ("item", "check", "radio") and (r["id"] < 100000 or 200000 <= r["id"] < 212000)


# The move table, desktop paths (proposal section 2). Moves: id -> (old path, new path).
MOVED = {600: ("Edit", "File")}
MOVED.update({i: ("Edit" + ARROW + "Reset one stage", "File" + ARROW + "Reset one stage") for i in range(610, 620)})
MOVED.update({i: ("Records" + ARROW + "Import", "File" + ARROW + "Import") for i in range(400, 405)})
MOVED[412] = ("Records" + ARROW + "Sources & validation", "Records")
RENAMED = {23: ("Find on map…", "Search…"), 61: ("Context panel", "Show Context panel"), 62: ("Timeline", "Timeline strip"),
           59: ("Clear caches…", "Clear caches (all worlds)…")}
# Leaves whose submenu was renamed (path changes, text does not): Lighting rig defaults, Relief exaggeration.
SUBMENU_RENAMES = {"Preferences" + ARROW + "Lighting rig defaults": "Preferences" + ARROW + "Lighting rig defaults for new worlds",
                   "Preferences" + ARROW + "Relief exaggeration": "Preferences" + ARROW + "Relief exaggeration for new worlds"}
DROPPED = {17, 727, 409, 410, 411, 413, 414, 627, 628, 629, 637, 206001, 206002, 209001}
ADDED = {67: "Fit world", 68: "Zoom in", 69: "Zoom out", 79: "Layers…", 739: "Settlement types…", 740: "Generation rules…"}
# Rows that run nothing, dropped by TEXT (readouts, signposts, `_todo`s). The four storage readouts' texts are live paths.
DROPPED_TEXT_PREFIX = ["projects ", "tile atlas cache ", "asset packs ", "exports ", "imports live under", "asset packs under",
                       "Timeline is in Story", "Export is in File", "Print sheet (PDF)", "VTT battle map", "Anti-aliasing", "3D viewport defaults"]
NEW_KEYS = {"Ctrl+0", "Ctrl+Equal", "Ctrl+Minus"}


def main(before_path, after_path, form):
    fails = []
    before, after = rows(before_path), rows(after_path)
    if not before or not after:
        print("RESULT|FAIL|empty dump (before %d rows, after %d)" % (len(before), len(after)))
        return 1
    bid = {r["id"]: r for r in before if is_command(r)}
    aid = {r["id"]: r for r in after if is_command(r)}
    # Ladders and lists may repeat an id across forms' popups; on one bar each command id is one row.
    for name, rs in (("before", before), ("after", after)):
        ids = [r["id"] for r in rs if is_command(r)]
        dup = sorted({i for i in ids if ids.count(i) > 1})
        if dup:
            print("DIFF|NOTE|%s has command ids on two rows: %s" % (name, dup))
    # The short tablet bar's World menu holds the two reset rows before and after (File leaves them out there).
    short = form == "tablet_short"
    for i, r in sorted(bid.items()):
        n = aid.get(i)
        if n is None:
            if i not in DROPPED:
                fails.append("id %d (%s %s) is gone but is not in the drop table" % (i, r["path"], r["text"]))
            else:
                print("DIFF|DROPPED|%d|%s|%s" % (i, r["path"], r["text"]))
            continue
        if i in DROPPED:
            fails.append("id %d (%s) should have been dropped" % (i, r["text"]))
        want_path = r["path"]
        for old, new in SUBMENU_RENAMES.items():
            want_path = want_path.replace(old, new)
        if i in MOVED and not (short and (i == 600 or 610 <= i < 620)):
            old, new = MOVED[i]
            if r["path"] != old:
                fails.append("id %d was at %s, the table says %s" % (i, r["path"], old))
            want_path = new
        want_text = r["text"]
        if i in RENAMED:
            if r["text"] != RENAMED[i][0]:
                fails.append("id %d read %r before, the table says %r" % (i, r["text"], RENAMED[i][0]))
            want_text = RENAMED[i][1]
        if n["path"] != want_path:
            fails.append("id %d moved %s -> %s (expected %s)" % (i, r["path"], n["path"], want_path))
        elif n["path"] != r["path"]:
            print("DIFF|MOVED|%d|%s -> %s|%s" % (i, r["path"], n["path"], n["text"]))
        if n["text"] != want_text and not (r["kind"] == "readout"):
            # Live texts (Undo's step count, the autosave interval) change with state; only the table's renames count.
            if i in RENAMED or (r["text"].split("   ")[0] != n["text"].split("   ")[0]):
                fails.append("id %d text %r -> %r (expected %r)" % (i, r["text"], n["text"], want_text))
        elif n["text"] != r["text"]:
            print("DIFF|RENAMED|%d|%s -> %s" % (i, r["text"], n["text"]))
        if n["acc"] != r["acc"]:
            fails.append("id %d accelerator %s -> %s" % (i, r["acc"], n["acc"]))
    for i, n in sorted(aid.items()):
        if i in bid:
            continue
        if ADDED.get(i) != n["text"]:
            fails.append("id %d (%s %s) is new but is not in the add table" % (i, n["path"], n["text"]))
        else:
            print("DIFF|ADDED|%d|%s|%s|%s" % (i, n["path"], n["text"], n["acc"]))
    for i in ADDED:
        if i not in aid:
            fails.append("added id %d (%s) is missing" % (i, ADDED[i]))
    # Rows that run nothing: by text.
    bt = [r["text"] for r in before if not is_command(r) and r["kind"] != "submenu"]
    at = [r["text"] for r in after if not is_command(r) and r["kind"] != "submenu"]
    for t in bt:
        if t in at:
            continue
        if any(t.strip().startswith(p) for p in DROPPED_TEXT_PREFIX):
            print("DIFF|DROPPED_TEXT|%s" % t)
        elif not t.startswith("Working set") and not t.startswith("Campaigns"):
            fails.append("non-command row %r is gone but not in the drop table" % t)
    for t in at:
        if t not in bt and not t.startswith("Working set") and not t.startswith("Campaigns"):
            fails.append("non-command row %r is new" % t)
    # Accelerators.
    bacc = [r["acc"] for r in before if r["acc"] != "-"]
    aacc = [r["acc"] for r in after if r["acc"] != "-"]
    added = sorted(set(aacc) - set(bacc))
    print("DIFF|ACCELERATORS|before=%d after=%d added=%s" % (len(bacc), len(aacc), added))
    if len(aacc) != len(bacc) + 3 or set(added) != NEW_KEYS:
        fails.append("accelerators: %d before, %d after, added %s (want +3: %s)" % (len(bacc), len(aacc), added, sorted(NEW_KEYS)))
    twice = sorted({k for k in aacc if aacc.count(k) > 1})
    if twice:
        fails.append("accelerators used twice: %s" % twice)
    print("DIFF|COUNT|menu rows before=%d after=%d" % (len(before), len(after)))
    for f in fails:
        print("DIFF|FAIL|%s" % f)
    print("RESULT|%s" % ("PASS" if not fails else "FAIL|%d" % len(fails)))
    return 0 if not fails else 1


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.exit(main(sys.argv[1], sys.argv[2], sys.argv[3]))

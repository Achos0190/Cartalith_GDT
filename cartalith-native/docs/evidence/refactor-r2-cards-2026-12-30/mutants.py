"""The mutants of Ruling LC items 80 (what an open lends the asset library) and 81 (the plan's `replaces` and its card).

    python -I mutants.py rust <cargo target dir> [<mutant>...]
    python -I mutants.py card <drive scratch root of fennara_drive.py --shell desktop> <out dir> [<mutant>...]

Each mutant is one exact literal that occurs once, replaced, run, and put back, also after an error. `rust` edits this tree and
runs the asset tests of the two crates: no other build may use the tree meanwhile. `card` edits only the scratch copy of the
project, whose drive step (`rules_question_drive.gd`, RQ_PART=replaced) must then print a FAIL line. A run without a mutant comes
first and must be green. Exit 0 when every mutant is caught."""
import os
import pathlib
import re
import subprocess
import sys

NATIVE = pathlib.Path(__file__).resolve().parents[3]
GODOT = r"C:\Users\Vincent\Godot\4.8-stable\Godot_v4.8-stable_win64_console.exe"  # the pinned build
LIBRARY, ART, STORE, BRIDGE = ("cartalith-assets/src/library.rs", "cartalith-godot/src/world_art.rs", "cartalith-godot/src/asset_store.rs",
                               "cartalith-godot/src/asset_bridge.rs")
RUST = {
    "nothing is lent": (LIBRARY, "if before.as_ref() != Some(&*slot) && self.items(&uid).is_empty() {", "if false {"),
    "a slot with a picture is lent": (LIBRARY, " && self.items(&uid).is_empty() {\n                self.lent", " {\n                self.lent"),
    "a later merge's state counts as the device's": (LIBRARY, ".entry(uid).or_insert(before);", ".insert(uid, before);"),
    "a made slot stays": (LIBRARY, "None => _ = own.remove_custom_slot(&uid),", "None => {}"),
    "a built-in slot keeps the project's tags": (LIBRARY, "Some(before) => _ = own.slots.insert(uid, before),", "Some(_) => {}"),
    "a place in a collection stays": (LIBRARY, "            own.collections.remove(name, uid);\n", "            let _ = (name, uid);\n"),
    "the place of a picture is lent": (LIBRARY, "!had.contains(uid) && self.items(uid).is_empty()", "!had.contains(uid)"),
    "a place the device had is lent": (LIBRARY, "|uid| !had.contains(uid) && self", "|uid| (true || had.is_empty()) && self"),
    "the library without it still has the list": (LIBRARY, "std::mem::take(&mut own.lent)", "own.lent.clone()"),
    "an empty collection comes in": (LIBRARY, "if !uids.is_empty() {\n                self.collections.add", "{\n                self.collections.add"),
    "a touched slot stays lent": (LIBRARY, "        self.lent.slots.remove(uid);\n", ""),
    "a touched slot's places stay lent": (LIBRARY, "        self.lent.places.retain(|(_, u)| u != uid);\n", ""),
    "a tag does not touch": (LIBRARY, "Option<&mut SlotMeta> {\n        self.keep_slot(uid);\n", "Option<&mut SlotMeta> {\n"),
    "a picture does not touch": (LIBRARY, "v.push(item);\n                self.keep_slot(uid);\n", "v.push(item);\n"),
    "another spelling does not touch": (LIBRARY, "        if nuid == uid {\n            self.keep_slot(uid);\n", "        if nuid == uid {\n"),
    "a rename does not touch": (LIBRARY, "keep the old id\n        }\n        self.keep_slot(uid);\n", "keep the old id\n        }\n"),
    "a deletion does not touch": (LIBRARY, "        self.keep_slot(uid); // gone by", "        // gone by"),
    "collecting does not touch": (LIBRARY, "        for uid in uids {\n            self.keep_slot(uid);\n        }\n", ""),
    "a clear does not touch": (LIBRARY, "        self.lent = Lent::default();\n", ""),
    "a blank licence wins": (LIBRARY, " && !pack.license.trim().is_empty() {", " {"),
    "the user's collecting goes past the library": (BRIDGE, "self.db.collect(name, uids);", "self.db.collections.add(name, uids);"),
    "a slot added by name stays lent": (BRIDGE, "        self.db.keep_slot(&uid);\n", ""),
    "the store writes what is lent": (STORE, "session.db.own().to_library_file()", "session.db.to_library_file()"),
    "the next world finds it": (ART, "        session.db = session.db.own();\n", ""),
    "a Generate with the keep lets it go": (ART, "    if session.held.is_some() {\n        session.db", "    {\n        session.db"),
}
CARDS = "shell/regenerate_cards.gd"
CARD = {
    "nothing is asked": (CARDS, 'return warning(plan) != "" or _loses(plan)', 'return bool(plan.get("older_land", false)) or _loses(plan)'),
    "the older land is left out": (CARDS, 'TODAYS_RULES if older else ""]', '""]'),
    "the plain card has no warning": (CARDS, '\t\tif warn != "":\n\t\t\t_warn(col, warn)', '\t\tif older:\n\t\t\t_warn(col, warn)'),
    "the card of losses has no warning": (CARDS, '\tif warn != "":\n\t\t_warn(outer, warn)', '\tif older:\n\t\t_warn(outer, warn)'),
    "the card of losses says it twice": (CARDS, 'var why := "" if replaces else ', "var why := "),
    "the plain card says the work is kept": (CARDS, 'SAVE_FIRST if replaces else "Your own', '"Your own'),
    "the title is the old one": (CARDS, '"Replace this map?" if replaces else "New land', '"New land'),
}


def swap(path, old, new):
    """Writes `new` for `old`, which must occur once, and returns the file's bytes before."""
    raw = path.read_bytes()
    text = raw.decode("utf-8")
    nl = "\r\n" if "\r\n" in text else "\n"
    old, new = old.replace("\n", nl), new.replace("\n", nl)
    if text.count(old) != 1:
        sys.exit(f"{path.name}: {text.count(old)} times: {old!r}")
    path.write_bytes(text.replace(old, new).encode("utf-8"))
    return raw


def rust(target):
    """`green`, `RED` with the tests that failed, or `BUILD ERROR`."""
    env = dict(os.environ, CARGO_TARGET_DIR=target, CARGO_BUILD_JOBS=os.environ.get("CARGO_BUILD_JOBS", "3"))
    failed = []
    for args in (["-p", "cartalith-assets", "--lib"], ["-p", "cartalith-godot", "--lib", "--", "asset_store", "world_art", "asset_bridge"]):
        r = subprocess.run(["cargo", "test", "-q", *args], cwd=NATIVE, env=env, capture_output=True, text=True, encoding="utf-8", errors="replace")
        out = r.stdout + r.stderr
        if "could not compile" in out:
            return "BUILD ERROR"
        failed += re.findall(r"^    ([\w:]+)$", out, re.M)
        if r.returncode and not failed:
            return "BUILD ERROR"
        if failed:
            break  # a mutant of the library is seen by its own crate; the second one is the slow build
    return "RED " + " ".join(sorted({f.rsplit("::", 1)[-1] for f in failed})) if failed else "green"


def card(root, out):
    """The same for the drive on the desktop form; `BUILD ERROR` when it never ended."""
    env = dict(os.environ, RQ_PART="replaced", RQ_SAVE="none", RQ_OUT=out)
    dll = str(pathlib.Path(root) / "target/debug/cartalith_godot.dll")
    r = subprocess.run([sys.executable, "-I", str(NATIVE / "tools/fennara_drive.py"), GODOT, "--shell", "desktop", "res://tools/rules_question_drive.gd",
                        "--dll", dll, "--out", str(pathlib.Path(out) / "dr"), "--root", root, "--timeout", "900", "--fresh"],
                       env=env, capture_output=True, text=True, encoding="utf-8", errors="replace")
    text = r.stdout + r.stderr
    if "RESULT" not in text:
        return "BUILD ERROR"
    fails = re.findall(r"FAIL  (.+?)(?:  --|$)", text, re.M)
    return f"RED {len(fails)}: {fails[0]}" if fails else "green"


def main():
    kind = sys.argv[1]
    base, todo, run = (NATIVE / "crates", RUST, lambda: rust(sys.argv[2])) if kind == "rust" else (
        pathlib.Path(sys.argv[2]) / "godot-project", CARD, lambda: card(sys.argv[2], sys.argv[3]))
    names = sys.argv[3 if kind == "rust" else 4:]
    todo = {n: todo[n] for n in names or todo}
    first = run()
    print("no mutant:", first, flush=True)
    if first != "green":
        sys.exit(1)
    left = 0
    for name, (file, old, new) in todo.items():
        before = swap(base / file, old, new)
        try:
            got = run()
        finally:
            (base / file).write_bytes(before)
        left += not got.startswith("RED")
        print(f"{name}: {got}", flush=True)
    print(f"{len(todo)} mutants, {left} not caught")
    sys.exit(bool(left))


main()

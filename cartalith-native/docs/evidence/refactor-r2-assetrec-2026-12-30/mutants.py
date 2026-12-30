"""The mutants of the asset library's kept record (held_record.rs and the lines that call it).

    python -I mutants.py <cargo target dir> <scratch dir> <project copy made by make_copy.sh> [<mutant>...]    (none named: all)

Every mutant is one exact literal of the tree beside this file, put behind `m("<name>")`, which reads the variable
`LR_MUT`: one build holds them all, and each is then a run of its own. First comes a run with none switched on, which
must be green. The Rust mutants run the tests of `held_record`, `world_art` and `asset_store`; those of the wiring, which no cargo test reaches (it is
`#[func]`s on `WorldGen`), run the probe's build mode once and its other-device leg per mutant. Exit 0 when every mutant
is caught. The sources are put back as they were, also after an error. It must never run while another build uses the tree."""
import os
import pathlib
import re
import shutil
import subprocess
import sys

NATIVE = pathlib.Path(__file__).resolve().parents[3]
SRC = NATIVE / "crates"
GODOT = r"C:\Users\Vincent\Godot\4.8-stable\Godot_v4.8-stable_win64_console.exe"  # the pinned build, as rr_gates.py
RECORD = "cartalith-assets/src/held_record.rs"
MODEL = "cartalith-assets/src/library.rs"
ASSETS, STORE, LIB, REGEN, PROJECT, ART = (f"cartalith-godot/src/{f}.rs" for f in ("asset_bridge", "asset_store", "lib", "regen_bridge", "project_bridge", "world_art"))
HOLD = '        world_art::hold(&mut self.asset_library, "", Default::default());\n'
ABSORB = """        // What the outgoing project's file held beside its world is not this world's either.
        self.carried_foreign.clear();
        self.world_art.clear();
""" + HOLD
LOAD = HOLD + "        // The project-scoped half of the Markdown Vault. A knowledge link\n"
# name -> (file, the literal, what stands there instead). A `~` in the new text is the literal itself.
RUST = {
    # What a save writes of the project's own.
    "nothing-held": (RECORD, "    let Some(held) = held else { return own };\n", "    let Some(held) = held.filter(|_| !m()) else { return own };\n"),
    "uid-blank-name": (RECORD, 'text("name").filter(|s| !s.is_empty())', 'text("name").filter(|s| m() || !s.is_empty())'),
    "uid-blank-set": (RECORD, 'text("set").filter(|s| !s.trim().is_empty())', 'text("set").filter(|s| m() || !s.trim().is_empty())'),
    "blank-slot": (RECORD, "    let Some(s) = db.get(uid) else { return Value::Null };\n", "~    if m() { return Value::Null }\n"),
    "keep-library-wins": (RECORD, "        (was, now) if now == *base => was.clone(),\n", "        (was, now) if !m() && now == *base => was.clone(),\n"),
    "keep-edit-lost": (RECORD, "        (_, now) => now,\n", "        (was, now) => if m() { was.clone() } else { now },\n"),
    "keep-unknown-lost": (RECORD, "                        now.insert(key.clone(), was.clone());\n", "                        if !m() { now.insert(key.clone(), was.clone()); }\n"),
    "keep-removed-back": (RECORD, "                    (None, Some(_)) => {}\n", "                    (None, Some(_)) => { if m() { now.insert(key.clone(), was.clone()); } }\n"),
    "stale-key": (RECORD, '            fields.remove("h");', '            if !m() { fields.remove("h"); }'),
    "absent-lost": (RECORD, "                own.entry(&item.uid).or_default().push(item.was.clone());\n                continue;\n", "                if !m() { own.entry(&item.uid).or_default().push(item.was.clone()); }\n                continue;\n"),
    "unplaced-lost": (RECORD, "        slots.extend(self.unplaced.iter().cloned());\n", "        if !m() { slots.extend(self.unplaced.iter().cloned()); }\n"),
    "numbers-twice": (RECORD, "            *img = n.into();\n", "            if !m() { *img = n.into(); }\n"),
    "not-an-object": (RECORD, "let (Ok(_), Ok(mut was @ Value::Object(_))) = (parse_library_json(text.as_bytes()), serde_json::from_str(text)) else { return held };\n",
                      "let (Ok(_), Ok(mut was)) = (parse_library_json(text.as_bytes()), serde_json::from_str::<Value>(text)) else { return held };\n        if !m() && !was.is_object() { return held }\n"),
    "items-reshaped": (RECORD, "Some(uid) if known_shape &&", "Some(uid) if (m() || known_shape) &&"),
    "second-record": (RECORD, "&& !held.slots.contains_key(&uid) =>", "&& (m() || !held.slots.contains_key(&uid)) =>"),
    "blank-licence": (RECORD, 'if read["pack"]["license"] == "" {', 'if !m() && read["pack"]["license"] == "" {'),
    "none-is-a-record": (RECORD, "is_none_or(|h| h.text == NONE)", "is_none_or(|h| !m() && h.text == NONE)"),
    "no-record-unread": (RECORD, "if text.is_empty() { NONE }", "if !m() && text.is_empty() { NONE }"),
    "empty-library": (RECORD, " && db.total_items() == 0 {\n", " && !m() && db.total_items() == 0 {\n"),
    "unread-rewritten": (RECORD, "    if held.unreadable() {\n", "    if !m() && held.unreadable() {\n"),
    "own-text": (RECORD, "    if read == *now {\n", "    if !m() && read == *now {\n"),
    "project-text": (RECORD, "is_ok_and(|was: Value| was == merged)", "is_ok_and(|was: Value| !m() && was == merged)"),
    "art-lost": (RECORD, "        let keys = self.absent()", "        let keys = self.absent().filter(|_| !m())"),
    "art-of-unknown-slots": (RECORD, "self.unplaced.iter().filter_map(|s| s.get", "self.unplaced.iter().filter(|_| !m()).filter_map(|s| s.get"),
    # What of the device's is not the project's.
    "strangers-written": (RECORD, "self.strangers.get(uid) != Some(", "m() || self.strangers.get(uid) != Some("),
    "strangers-touched": (RECORD, "self.strangers.get(uid) != Some(", "!m() && self.strangers.get(uid) != Some("),
    "strangers-numbered": (RECORD, "Some(&unnumbered(rec.clone()));", "Some(&if m() { rec.clone() } else { unnumbered(rec.clone()) });"),
    "strangers-collected": (RECORD, "= collected.contains(uid) ||", "= !m() && collected.contains(uid) ||"),
    "strangers-pictured": (RECORD, "if items.is_empty() && !touched {", "if (m() || items.is_empty()) && !touched {"),
    "nothing-to-write": (RECORD, "if held.is_none() && rec.is_none() {", "if !m() && held.is_none() && rec.is_none() {"),
    "collected-by-all": (RECORD, ".filter(|(name, uids)| base.get(name) != Some(uids));", ".filter(|(name, uids)| m() || base.get(name) != Some(uids));"),
    "collections-leak": (RECORD, "                if was.get(name).is_some() ||", "                if m() || was.get(name).is_some() ||"),
    "collections-project": (RECORD, "                if was.get(name).is_some() ||", "                if !m() && was.get(name).is_some() ||"),
    "collections-new": (RECORD, "base.get(name) != Some(&*uids) {", "!m() && base.get(name) != Some(&*uids) {"),
    "collections-dangling": (RECORD, "list.retain(|uid| uid.as_str()", "list.retain(|uid| m() || uid.as_str()"),
    "collections-empty": (RECORD, "                !list.is_empty()\n", "                m() || !list.is_empty()\n"),
    # Which picture of the library an item of the project is, at the open.
    "item-by-name": (RECORD, '                None => self.was.get("name")', '                None => !m() && self.was.get("name")'),
    "item-by-key": (RECORD, 'match self.was.get("h").and_then(Value::as_str) {', 'match self.was.get("h").and_then(Value::as_str).filter(|_| !m()) {'),
    "item-of-any-slot": (RECORD, "        self.uid == uid\n", "        (m() || self.uid == uid)\n"),
    "former-unknown": (RECORD, ".position(|(slot, called)| *slot", ".position(|(slot, called)| !m() && *slot"),
    "former-any-slot": (RECORD, ".position(|(slot, called)| *slot == self.uid", ".position(|(slot, called)| (m() || *slot == self.uid)"),
    "former-any-name": (RECORD, "== self.uid && called == name)", "== self.uid && (m() || called == name))"),
    "former-of-a-key": (RECORD, '.filter(|_| self.was.get("h").is_none())?', '.filter(|_| m() || self.was.get("h").is_none())?'),
    "former-as-good": (RECORD, "map(|n| n + 1)", "map(|n| if m() { 0 } else { n + 1 })"),
    "pairs-unsorted": (RECORD, "        pairs.sort_unstable();\n", "        if !m() { pairs.sort_unstable(); }\n"),
    "picture-twice": (RECORD, "= free[f].take()", "= if m() { free[f].clone() } else { free[f].take() }"),
    "item-twice": (RECORD, "            if held.items[n].here.is_none()\n", "            if (m() || held.items[n].here.is_none())\n"),
    # What is written for a picture that is here.
    "here-not-matched": (RECORD, "it.hash == here.hash &&", "!m() && it.hash == here.hash &&"),
    "one-for-two": (RECORD, "!of.contains_key(&(here.uid.as_str(), *i))", "(m() || !of.contains_key(&(here.uid.as_str(), *i)))"),
    "elsewhere-moves-in": (RECORD, "let stays = here.uid", "let stays = !m() && here.uid"),
    "elsewhere-untouchable": (RECORD, "&& unnumbered(now.clone()) == here.base &&", "&& (m() || unnumbered(now.clone()) == here.base) &&"),
    "elsewhere-unfindable": (RECORD, '&& known(it, &item.uid, &item.was["name"]) &&', '&& (m() || known(it, &item.uid, &item.was["name"])) &&'),
    "name-unfindable": (RECORD, "&& !known(it, &here.uid", "&& !m() && !known(it, &here.uid"),
    "name-of-a-key": (RECORD, 'if rec["h"].is_null() &&', 'if (m() || rec["h"].is_null()) &&'),
    "brought-back-old": (RECORD, "keep(&was, &here.base, now)", "keep(&was, &if m() && here.base.is_null() { now.clone() } else { here.base.clone() }, now)"),
    "slot-change-ignored": (RECORD, "&& !changed(&here.uid);", "&& (m() || !changed(&here.uid));"),
    "slot-change-of-record": (RECORD, "library.get(uid).map(bare) != at_open ||", "!m() && library.get(uid).map(bare) != at_open ||"),
    "slot-change-of-collections": (RECORD, "|| collections_of(&now", "|| !m() && collections_of(&now"),
    "slot-change-by-items": (RECORD, """            take(&mut rec, "items");\n            rec\n""", """            if !m() { take(&mut rec, "items"); }\n            rec\n"""),
    "slot-change-of-the-projects": (RECORD, "self.slots.get(uid).map(|slot| slot.base.clone())", "self.slots.get(uid).filter(|_| !m()).map(|slot| slot.base.clone())"),
    "any-collection": (RECORD, "uids.iter().any(|u| u == uid)", "uids.iter().any(|u| m() || u == uid)"),
    "key-per-slot": (RECORD, "keys.borrow_mut().entry((uid.to_string(), i))", "keys.borrow_mut().entry((uid.to_string(), if m() { 0 } else { i }))"),
    # What the user does with it.
    "brought-back-twice": (RECORD, "find(|item| item.here.is_none() && item.is", "find(|item| !m() && item.here.is_none() && item.is"),
    "copies-are-one": (RECORD, "        let copies = db.items(uid).iter().filter(|it| it.hash == hash).count();\n", "~        let copies = if m() { 1 } else { copies };\n"),
    "rename-leaves-pictures": (RECORD, "item.here.as_mut().map(|h| &mut h.uid)", "item.here.as_mut().filter(|_| !m()).map(|h| &mut h.uid)"),
    "put-back-is-another": (RECORD, "        if self.items.iter().filter(|item| item.stands", "        if !m() && self.items.iter().filter(|item| item.stands"),
    "moved-stays": (RECORD, "match self.beyond(db, from, &hash) {", "match self.beyond(db, from, &hash).filter(|_| !m()) {"),
    "moved-in-unseen": (RECORD, "            None => self.arrived(db, key_of, to, index),\n", "            None => if !m() { self.arrived(db, key_of, to, index) },\n"),
    "undone-deletes": (RECORD, "            item.here = None;\n", "            if !m() { item.here = None; }\n"),
    "undone-of-the-open": (RECORD, "is_some_and(|h| h.base.is_null())", "is_some_and(|h| m() || h.base.is_null())"),
    "beyond-the-first": (RECORD, ".nth(left)", ".nth(if m() { 0 } else { left })"),
    "misses-none": (RECORD, "any(|item| item.uid == uid &&", "any(|item| !m() && item.uid == uid &&"),
    "misses-elsewhere": (RECORD, "is_none_or(|h| h.uid != uid)", "is_none_or(|h| !m() && h.uid != uid)"),
    "rename-left": (RECORD, "            self.slots.insert(new.to_string(), slot);\n", "            self.slots.insert(if m() { old } else { new }.to_string(), slot);\n"),
    "rename-leaves-items": (RECORD, "uids.filter(|uid| *uid == old)", "uids.filter(|uid| !m() && *uid == old)"),
    "delete-leaves-items": (RECORD, "retain(|item| item.uid != uid)", "retain(|item| m() || item.uid != uid)"),
    "clear-ignored": (RECORD, "        self.slots.clear();\n", "        if !m() { self.slots.clear(); }\n"),
    "clear-leaves-items": (RECORD, "        self.items.clear();\n", "        if !m() { self.items.clear(); }\n"),
    "clear-too-much": (RECORD, "        self.slots.clear();\n", "~        if m() { self.unplaced.clear(); }\n"),
    # What a picture was called before.
    "former-twice": (MODEL, "self.former.retain(|f| *f != old);", "self.former.retain(|f| m() || *f != old);"),
    "former-slot": (MODEL, "items.iter_mut().for_each(|it| it.remember(uid));", "items.iter_mut().filter(|_| !m()).for_each(|it| it.remember(uid));"),
    "former-not-loaded": (MODEL, "LibraryItem { former: item.former.clone(), ..library_item }", "LibraryItem { former: if m() { Vec::new() } else { item.former.clone() }, ..library_item }"),
    "former-not-stored": (STORE, "if let (false, Some(obj)) = (item.former", "if let (false, Some(obj)) = (m() || item.former"),
    "former-name": (ASSETS, "                        item.remember(uid);\n", "                        if !m() { item.remember(uid); }\n"),
    "former-move": (ASSETS, "        item.remember(from);\n", "        if !m() { item.remember(from); }\n"),
    "former-of-a-copy": (ASSETS, "LibraryItem { former: Vec::new(), ..item }", "LibraryItem { former: if m() { item.former.clone() } else { Vec::new() }, ..item }"),
    # The session tells the record.
    "hold-no-key": (ART, "art, &session.db, &|uid, i| session.image(uid, i)", "art, &session.db, &|uid, i| session.image(uid, i).filter(|_| !m())"),
    "own-text-form": (ART, "let own = if keys.is_empty() {", "let own = if !m() && keys.is_empty() {"),
    "arrival-no-key": (ASSETS, "&|uid, i| self.image(uid, i).map(store::content_key)", "&|uid, i| self.image(uid, i).filter(|_| !m()).map(store::content_key)"),
    "arrival-not-told": (ASSETS, "        self.tell_held(|held, db, key_of| held.arrived(db, key_of, uid, db.items(uid).len() - 1));\n", "        if !m() { self.tell_held(|held, db, key_of| held.arrived(db, key_of, uid, db.items(uid).len() - 1)); }\n"),
    "move-not-told": (ASSETS, "        self.tell_held(|held, db, key_of| held.moved(db, key_of, from, to, new_index));\n", "        if !m() { self.tell_held(|held, db, key_of| held.moved(db, key_of, from, to, new_index)); }\n"),
    "undo-not-told": (ASSETS, "        self.tell_held(|held, db, _| held.undone(db, uid, &hash.unwrap_or_default()));\n", "        if !m() { self.tell_held(|held, db, _| held.undone(db, uid, &hash.unwrap_or_default())); }\n"),
    "delete-custom": (ASSETS, "            self.images.remove(uid);\n            self.forget_held(uid);\n", "            self.images.remove(uid);\n            if !m() { self.forget_held(uid); }\n"),
    "delete-built-in": (ASSETS, "                self.clear_slot_items(uid);\n                self.forget_held(uid);\n", "                self.clear_slot_items(uid);\n                if !m() { self.forget_held(uid); }\n"),
    "clear-not-told": (ASSETS, "            held.cleared();\n", "            if !m() { held.cleared(); }\n"),
    "rename-not-told": (ASSETS, "                held.renamed(uid, &nuid);\n", "                if !m() { held.renamed(uid, &nuid); }\n"),
    "candidate-removed": (ASSETS, "            && !self.held.as_ref()", "            && !self.held.as_ref().filter(|_| !m())"),
}
WIRING = {
    "absorb-record": (LIB, ABSORB, ABSORB.replace(HOLD, "        if !m() { " + HOLD.strip() + " }\n")),
    "absorb-art": (LIB, ABSORB, ABSORB.replace("self.world_art.clear();", "if !m() { self.world_art.clear(); }")),
    "absorb-foreign": (LIB, ABSORB, ABSORB.replace("self.carried_foreign.clear();", "if !m() { self.carried_foreign.clear(); }")),
    "load-record": (LIB, LOAD, LOAD.replace(HOLD, "        if !m() { " + HOLD.strip() + " }\n")),
    "undo-is-a-deletion": (LIB, "index >= 0 && if undo {", "index >= 0 && if undo && !m() {"),
    "generate-loses-it": (REGEN, "        self.asset_library.held = k.library_record.take();\n        // The same seed", "        if !m() { self.asset_library.held = k.library_record.take(); }\n        // The same seed"),
    "failed-generate-keeps-it": (REGEN, "                self.asset_library.held = k.library_record.take();\n                self.regen_held", "                if !m() { self.asset_library.held = k.library_record.take(); }\n                self.regen_held"),
    "open-does-not-hold": (PROJECT, "        world_art::hold(&mut self.asset_library, data.text_of(SLOT_ASSETS).unwrap_or_default(), Default::default());\n", "        if !m() { world_art::hold(&mut self.asset_library, data.text_of(SLOT_ASSETS).unwrap_or_default(), Default::default()); }\n"),
    "restore-does-not-hold": (PROJECT, "        world_art::hold(&mut self.asset_library, &raw, art);\n", "        if !m() { world_art::hold(&mut self.asset_library, &raw, art); }\n"),
    "unrestored-art-lost": (PROJECT, "in self.world_art.clone().into_iter()", "in self.world_art.clone().into_iter().filter(|_| !m())"),
    "refused-art-lost": (PROJECT, ".chain(kept).chain(art)", ".chain(kept.into_iter().filter(|_| !m())).chain(art)"),
    "used-slots-unsaid": (PROJECT, "world_art::document(&mut self.asset_library, &used)", "world_art::document(&mut self.asset_library, &if m() { Default::default() } else { used })"),
    "left-out-always": (PROJECT, "is_some_and(|h| h.unreadable())", "is_some_and(|h| m() || h.unreadable())"),
    "left-out-of-nothing": (PROJECT, "unread && self.asset_library.db.total_items() > 0", "unread && (m() || self.asset_library.db.total_items() > 0)"),
}


def with_mutant(texts, name, spec):
    """The sources `texts` ({file: text}) with the mutant `name` in them, behind its switch."""
    file, old, new = spec
    out, module = dict(texts), "crate::held_record" if file in (RECORD, MODEL) else "cartalith_assets::held_record"
    out[file] = texts[file].replace(old, re.sub(r"\bm\(\)", f'{module}::mutant("{name}")', new.replace("~", old)))
    return out


def main():
    target, scratch, copy = (pathlib.Path(a).resolve() for a in sys.argv[1:4])
    wrong = [n for n in sys.argv[4:] if n not in {**RUST, **WIRING}]
    chosen = {n: spec for n, spec in {**RUST, **WIRING}.items() if n in sys.argv[4:] or not sys.argv[4:]}
    if wrong:
        raise SystemExit(f"no such mutant: {wrong}")
    originals = {f: (SRC / f).read_bytes().decode("utf-8").replace("\r\n", "\n") for f in (RECORD, MODEL, ASSETS, STORE, LIB, REGEN, PROJECT, ART)}
    for name, (file, old, new) in {**RUST, **WIRING}.items():
        if "m()" not in new:
            raise SystemExit(f"{name} has no switch: it would be on in every run")
        if originals[file].count(old) != 1:
            raise SystemExit(f"{name}: the literal occurs {originals[file].count(old)} times in {file}")
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_BUILD_JOBS="3")
    env.pop("LR_MUT", None)
    # Mutants of one literal, or of overlapping ones, cannot stand in one text: they go into rounds, a build each.
    rounds = []
    for name, spec in chosen.items():
        for r in rounds:
            if r["text"][spec[0]].count(spec[1]) == 1:
                break
        else:
            rounds.append(r := {"text": dict(originals), "names": []})
        r["text"], r["names"] = with_mutant(r["text"], name, spec), r["names"] + [name]
    survivors = []
    try:
        for n, r in enumerate(rounds):
            r["text"][RECORD] += '\n/// Whether the mutant `name` is switched on (`mutants.py`).\npub fn mutant(name: &str) -> bool {\n    std::env::var("LR_MUT").is_ok_and(|v| v == name)\n}\n'
            for f, t in r["text"].items():
                (SRC / f).write_bytes(t.replace("\n", "\r\n").encode("utf-8"))
            rust, wiring = [x for x in r["names"] if x in RUST], [x for x in r["names"] if x in WIRING]
            cmd = ["cargo", "test", "-p", "cartalith-assets", "-p", "cartalith-godot", "--lib", "--no-run", "--message-format=short"]
            p = subprocess.run(cmd, cwd=NATIVE, env=env, capture_output=True, text=True, encoding="utf-8", errors="replace")
            exes = re.findall(r"\((.*cartalith_(?:godot|assets)-[0-9a-f]+\.exe)\)", p.stderr)
            if p.returncode or len(exes) != 2:
                raise SystemExit("BUILD ERROR\n" + "\n".join(x for x in p.stderr.splitlines() if "error" in x)[:3000])
            for name in ["none"] + rust:
                red, rc = [], 0
                for exe, tests in zip(sorted(exes), (["held_record"], ["world_art", "asset_bridge::store"])):  # the assets crate's program sorts first
                    q = subprocess.run([str(NATIVE / exe), *tests, "-q"], env=dict(env, LR_MUT=name), capture_output=True, text=True,
                                       encoding="utf-8", errors="replace", timeout=120)
                    if "test result:" not in q.stdout or " 0 passed; 0 failed" in q.stdout:
                        raise SystemExit(f"{name}: {tests} ran no test")
                    rc, red = rc or q.returncode, red + re.findall(r"tests::(\w+) --- FAILED", q.stdout)
                verdict(name, bool(rc), f"{len(red)} test(s): " + ", ".join(red), survivors)
            if wiring:
                subprocess.run(["cargo", "build", "-p", "cartalith-godot"], cwd=NATIVE, env=env, check=True, capture_output=True)
                shutil.copy2(target / "debug/cartalith_godot.dll", copy / "target/debug/cartalith_godot.dll")
                probe(copy, scratch, env, "none", True)
                for name in ["none"] + wiring:
                    rc, fails = probe(copy, scratch, env, name, False)
                    verdict(name, bool(rc), "; ".join(fails), survivors)
    finally:
        for f, t in originals.items():
            (SRC / f).write_bytes(t.replace("\n", "\r\n").encode("utf-8"))
    print(f"{len(chosen)} mutants in {len(rounds)} build(s), {len(survivors)} not as expected: {survivors}")
    sys.exit(bool(survivors))


def verdict(name, red, what, survivors):
    """Prints one run; with a mutant on it must be red. A red run with none on ends the script: nothing of that build counts."""
    if name == "none" and red:
        raise SystemExit(f"the control run is red: {what}")
    if name != "none" and not red:
        survivors.append(name)
    print(f"{'red  ' if red else 'green'} {name}: {what}"[:230], flush=True)


def probe(copy, scratch, env, name, build_mode):
    """The probe's build mode, or its other-device leg on what that made; `(exit code, its FAIL lines)`. Scratch only."""
    out = scratch / "probe"
    if build_mode:
        shutil.rmtree(out, ignore_errors=True)
    (out / "vault").mkdir(parents=True, exist_ok=True)
    env = dict(env, LR_MUT=name, CARTALITH_CONFIG_PATH=str(out / "c.cfg"), **{k: str(out) for k in ("APPDATA", "LOCALAPPDATA", "TEMP", "TMP")})
    fx = NATIVE / "crates"
    args = (["--build", "--vault", str(out / "vault"), "--pack", str(fx / "cartalith-assets/tests/fixtures/reference_pack.zip"),
             "--old", str(fx / "cartalith-godot/tests/fixtures/project_pre_substrate_2026-09-24.zip")] if build_mode
            else ["--elsewhere", str(out / "populated.ctl")])
    p = subprocess.run([GODOT, "--headless", "--path", str(copy / "godot-project"), "--script", str(NATIVE / "godot-project/_resavefix_probe.gd"),
                        "--", "--out", str(out), *args], env=env, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=120)
    if "resavefix probe: " not in p.stdout:
        raise SystemExit(f"{name}: the probe did not end\n" + p.stdout[-1500:])
    return p.returncode, [x.strip()[6:90] for x in p.stdout.splitlines() if x.strip().startswith("FAIL: ")]


if __name__ == "__main__":
    main()

"""The mutants of the asset library's kept record (held_record.rs and the lines that call it).

    python -I mutants.py <cargo target dir> <scratch dir> <project copy made by make_copy.sh>

Every mutant is one exact literal of the tree beside this file, put behind `m("<name>")`, which reads the variable
`LR_MUT`: one build holds them all, and each is then a run of its own. First comes a run with none switched on, which
must be green. The Rust mutants run the tests of `held_record` and `world_art`; those of the wiring, which no cargo test reaches (it is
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
ASSETS, LIB, REGEN, PROJECT, ART = (f"cartalith-godot/src/{f}.rs" for f in ("asset_bridge", "lib", "regen_bridge", "project_bridge", "world_art"))
ABSORB = """        // What the outgoing project's file held beside its world is not this world's either.
        self.carried_foreign.clear();
        self.world_art.clear();
        self.asset_library.held = None;
"""
LOAD = """        self.asset_library.held = None;
        // The project-scoped half of the Markdown Vault. A knowledge link
"""
# name -> (file, the literal, what stands there instead). A `~` in the new text is the literal itself.
RUST = {
    "nothing-held": (RECORD, "    let Some(held) = held else { return own };\n", "    let Some(held) = held.filter(|_| !m()) else { return own };\n"),
    "uid-blank-name": (RECORD, 'text("name").filter(|s| !s.is_empty())', 'text("name").filter(|s| m() || !s.is_empty())'),
    "uid-blank-set": (RECORD, 'text("set").filter(|s| !s.trim().is_empty())', 'text("set").filter(|s| m() || !s.trim().is_empty())'),
    "blank-slot": (RECORD, "    let Some(s) = db.get(uid) else { return Value::Null };\n", "~    if m() { return Value::Null }\n"),
    "item-by-name": (RECORD, "        None => item.get(\"name\")", "        None => !m() && item.get(\"name\")"),
    "item-by-key": (RECORD, '    match item.get("h").and_then(Value::as_str) {\n        Some(key) => key_of', '    match item.get("h").and_then(Value::as_str).filter(|_| !m()) {\n        Some(key) => key_of'),
    "keep-library-wins": (RECORD, "        (was, now) if now == *base => was.clone(),\n", "        (was, now) if !m() && now == *base => was.clone(),\n"),
    "keep-edit-lost": (RECORD, "        (_, now) => now,\n", "        (was, now) => if m() { was.clone() } else { now },\n"),
    "keep-unknown-lost": (RECORD, "                        now.insert(key.clone(), was.clone());\n", "                        if !m() { now.insert(key.clone(), was.clone()); }\n"),
    "keep-removed-back": (RECORD, "                    (None, Some(_)) => {}\n", "                    (None, Some(_)) => { if m() { now.insert(key.clone(), was.clone()); } }\n"),
    "stale-key": (RECORD, '                        fields.remove("h");\n', '                        if !m() { fields.remove("h"); }\n'),
    "here-not-matched": (RECORD, "here.iter().position(|(hash, ..)| *hash", "here.iter().position(|(hash, ..)| !m() && *hash"),
    "brought-back-twice": (RECORD, "absent.iter().position(|a| is_item", "absent.iter().position(|a| !m() && is_item"),
    "brought-back-old": (RECORD, "keep(absent.remove(p), &Value::Null, item)", "keep(absent.remove(p), &if m() { item.clone() } else { Value::Null }, item)"),
    "absent-lost": (RECORD, "        items.extend(absent.into_iter().cloned());\n", "        if !m() { items.extend(absent.into_iter().cloned()); }\n"),
    "misses-none": (RECORD, "is_some_and(|s| !s.absent.is_empty())\n", "is_some_and(|s| !m() && !s.absent.is_empty())\n"),
    "rename-left": (RECORD, "            self.slots.insert(new.to_string(), slot);\n", "            self.slots.insert(if m() { old } else { new }.to_string(), slot);\n"),
    "clear-ignored": (RECORD, "        self.slots.clear();\n", "        if !m() { self.slots.clear(); }\n"),
    "clear-too-much": (RECORD, "        self.slots.clear();\n", "~        if m() { self.unplaced.clear(); }\n"),
    "strangers-written": (RECORD, "if self.strangers.get(&uid) != Some(&rec) ||", "if m() || self.strangers.get(&uid) != Some(&rec) ||"),
    "strangers-touched": (RECORD, "if self.strangers.get(&uid) != Some(&rec) ||", "if (!m() || !self.strangers.contains_key(&uid)) && self.strangers.get(&uid) != Some(&rec) ||"),
    "strangers-collected": (RECORD, "|| collected.contains(&uid) =>", "|| (!m() && collected.contains(&uid)) =>"),
    "collected-by-all": (RECORD, ".filter(|(name, uids)| base.get(name) != Some(uids));", ".filter(|(name, uids)| m() || base.get(name) != Some(uids));"),
    "strangers-pictured": (RECORD, 'rec["items"].as_array().is_some_and(Vec::is_empty)', 'm() || rec["items"].as_array().is_some_and(Vec::is_empty)'),
    "unplaced-lost": (RECORD, "        slots.extend(self.unplaced.iter().cloned());\n", "        if !m() { slots.extend(self.unplaced.iter().cloned()); }\n"),
    "numbers-twice": (RECORD, "            *img = n.into();\n", "            if !m() { *img = n.into(); }\n"),
    "collections-leak": (RECORD, "            all.retain(|name, uids| was", "            all.retain(|name, uids| m() || was"),
    "collections-own": (RECORD, " || of_written(uids));\n", " || (!m() && of_written(uids)));\n"),
    "collections-project": (RECORD, "was.get(name).is_some() || base", "(!m() && was.get(name).is_some()) || base"),
    "collections-new": (RECORD, "base.get(name) != Some(&*uids)", "(!m() && base.get(name) != Some(&*uids))"),
    "not-an-object": (RECORD, "Ok(mut was @ Value::Object(_))) = (parse_library_json(text.as_bytes()), serde_json::from_str(text)) {",
                      "Ok(mut was)) = (parse_library_json(text.as_bytes()), serde_json::from_str::<Value>(text)) && (m() || was.is_object()) {"),
    "items-reshaped": (RECORD, "Some(uid) if known_shape &&", "Some(uid) if (m() || known_shape) &&"),
    "second-record": (RECORD, "&& !held.slots.contains_key(&uid) =>", "&& (m() || !held.slots.contains_key(&uid)) =>"),
    "blank-licence": (RECORD, 'if read["pack"]["license"] == "" {', 'if !m() && read["pack"]["license"] == "" {'),
    "none-is-a-record": (RECORD, "is_none_or(|h| h.text == NONE)", "is_none_or(|h| !m() && h.text == NONE)"),
    "empty-library": (RECORD, " && db.total_items() == 0 {\n", " && !m() && db.total_items() == 0 {\n"),
    "unread-rewritten": (RECORD, "    if held.was.is_null() {\n", "    if !m() && held.was.is_null() {\n"),
    "own-text": (RECORD, "    if read == *now {\n", "    if !m() && read == *now {\n"),
    "project-text": (RECORD, "is_ok_and(|was: Value| was == merged)", "is_ok_and(|was: Value| !m() && was == merged)"),
    "art-lost": (RECORD, "        let keys = self.absent()", "        let keys = self.absent().filter(|_| !m())"),
    "art-of-unknown-slots": (RECORD, "self.unplaced.iter().filter_map(|s| s.get", "self.unplaced.iter().filter(|_| !m()).filter_map(|s| s.get"),
    "hold-no-key": (ART, "art, &session.db, &|uid, i| session.image(uid, i)", "art, &session.db, &|uid, i| session.image(uid, i).filter(|_| !m())"),
    "document-no-key": (ART, "&session.db, &|uid, i| session.image(uid, i).map(content_key), &now", "&session.db, &|uid, i| session.image(uid, i).filter(|_| !m()).map(content_key), &now"),
    "own-text-form": (ART, "let own = if keys.is_empty() {", "let own = if !m() && keys.is_empty() {"),
    "delete-custom": (ASSETS, "            self.images.remove(uid);\n            self.forget_held(uid);\n", "            self.images.remove(uid);\n            if !m() { self.forget_held(uid); }\n"),
    "delete-built-in": (ASSETS, "                self.clear_slot_items(uid);\n                self.forget_held(uid);\n", "                self.clear_slot_items(uid);\n                if !m() { self.forget_held(uid); }\n"),
    "clear-not-told": (ASSETS, "            held.cleared();\n", "            if !m() { held.cleared(); }\n"),
    "rename-not-told": (ASSETS, "                held.renamed(uid, &nuid);\n", "                if !m() { held.renamed(uid, &nuid); }\n"),
    "candidate-removed": (ASSETS, "            && !self.held.as_ref()", "            && !self.held.as_ref().filter(|_| !m())"),
}
WIRING = {
    "absorb-record": (LIB, ABSORB, ABSORB.replace("self.asset_library.held = None;", "if !m() { self.asset_library.held = None; }")),
    "absorb-art": (LIB, ABSORB, ABSORB.replace("self.world_art.clear();", "if !m() { self.world_art.clear(); }")),
    "absorb-foreign": (LIB, ABSORB, ABSORB.replace("self.carried_foreign.clear();", "if !m() { self.carried_foreign.clear(); }")),
    "load-record": (LIB, LOAD, LOAD.replace("self.asset_library.held = None;", "if !m() { self.asset_library.held = None; }")),
    "generate-loses-it": (REGEN, "        self.asset_library.held = k.library_record.take();\n", "        if !m() { self.asset_library.held = k.library_record.take(); }\n"),
    "open-does-not-hold": (PROJECT, "        world_art::hold(&mut self.asset_library, record, Default::default());\n", "        if !m() { world_art::hold(&mut self.asset_library, record, Default::default()); }\n"),
    "restore-does-not-hold": (PROJECT, "        world_art::hold(&mut self.asset_library, &raw, art);\n", "        if !m() { world_art::hold(&mut self.asset_library, &raw, art); }\n"),
    "unrestored-art-lost": (PROJECT, "in self.world_art.clone().into_iter()", "in self.world_art.clone().into_iter().filter(|_| !m())"),
    "refused-art-lost": (PROJECT, ".chain(kept).chain(art)", ".chain(kept.into_iter().filter(|_| !m())).chain(art)"),
}


def with_mutant(texts, name, spec):
    """The sources `texts` ({file: text}) with the mutant `name` in them, behind its switch."""
    file, old, new = spec
    out, module = dict(texts), "crate::held_record" if file == RECORD else "cartalith_assets::held_record"
    out[file] = texts[file].replace(old, re.sub(r"\bm\(\)", f'{module}::mutant("{name}")', new.replace("~", old)))
    return out


def main():
    target, scratch, copy = (pathlib.Path(a).resolve() for a in sys.argv[1:4])
    originals = {f: (SRC / f).read_bytes().decode("utf-8").replace("\r\n", "\n") for f in (RECORD, ASSETS, LIB, REGEN, PROJECT, ART)}
    for name, (file, old, _) in {**RUST, **WIRING}.items():
        if originals[file].count(old) != 1:
            raise SystemExit(f"{name}: the literal occurs {originals[file].count(old)} times in {file}")
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_BUILD_JOBS="3")
    env.pop("LR_MUT", None)
    # Mutants of one literal, or of overlapping ones, cannot stand in one text: they go into rounds, a build each.
    rounds = []
    for name, spec in {**RUST, **WIRING}.items():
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
                for exe, tests in zip(sorted(exes), ("held_record", "world_art")):  # the assets crate's program sorts first
                    q = subprocess.run([str(NATIVE / exe), tests, "-q"], env=dict(env, LR_MUT=name), capture_output=True, text=True,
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
    print(f"{len(RUST) + len(WIRING)} mutants in {len(rounds)} build(s), {len(survivors)} not as expected: {survivors}")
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

"""Mutants for Ruling IT item 2's rest (river names in their culture's style; renamed and hidden with the Label tool).

Each mutant is one exact-literal replace that must occur exactly once; the file is restored in a `finally` and checked byte
for byte. A mutant the check still passes is SURVIVED; one whose literal does not occur once is NOT_APPLIED (its own failure).

  python -I river_names_mutants.py rust WORKSPACE TARGET_DIR [name ...]
      Rust mutants in WORKSPACE (cartalith-native) against the named unit tests (`cargo test -p cartalith-godot --lib`).
  python -I river_names_mutants.py shell GODOT DLL SCRATCH_ROOT OUT_DIR FORM [name ...]
      Shell mutants in SCRATCH_ROOT's copy (never the repository) against `river_names_drive.gd`'s edit phase, each with a
      fresh APPDATA whose projects root is inside the scratch.
"""
import os, pathlib, shutil, subprocess, sys

HERE = pathlib.Path(__file__).resolve()
DRIVER = HERE.parent / "fennara_drive.py"
NSB = "crates/cartalith-godot/src/name_style_bridge.rs"
LB = "crates/cartalith-godot/src/label_bridge.rs"
OV = "map_overlay.gd"
# name -> (file, literal, replacement, test filter or drive phase, the test name or check prefix that must go red)
RUST = {
    # a tie goes to the higher id
    "owner_tie_high": (NSB, "if best.is_none_or(|(_, b)| n > b) {", "if best.is_none_or(|(_, b)| n >= b) {",
                       "a_river_belongs_to_the_faction_holding_most_of_its_course"),
    # an unheld cell (0) counts as a faction
    "owner_counts_unheld": (NSB, "        if f > 0 {\n            *by.entry(f).or_insert(0) += 1;", "        if f >= 0 {\n            *by.entry(f).or_insert(0) += 1;",
                            "a_river_belongs_to_the_faction_holding_most_of_its_course"),
    # the per-feature style is ignored (every river in the first feature's style)
    "each_ignores_style": (NSB, "            style.feature_name(&mut rng, section, &mut seen)\n        })\n        .collect()\n}\n\n/// Ruling IT",
                           "            items[0].0.feature_name(&mut rng, section, &mut seen)\n        })\n        .collect()\n}\n\n/// Ruling IT",
                           "a_style_per_feature_names_each_from_its_own_and_one_style_is_unchanged"),
    # a rebuild drops the river's edit instead of re-filing it
    "rivers_no_refile": (LB, "                self.refile_pin_edit(was, &now);\n            }\n        }\n    }\n\n    /// Ruling IT item 2 (rest): each",
                         "            }\n        }\n    }\n\n    /// Ruling IT item 2 (rest): each",
                         "a_river_name_takes_an_edit_and_keeps_it_across_a_rebuild"),
    # the river rows are not editable (not a base for an override)
    "rivers_not_a_base": (LB, "            .chain(self.rivers.iter().map(|(_, lb)| lb))\n", "",
                          "a_river_name_takes_an_edit_and_keeps_it_across_a_rebuild"),
    # owner, 2026-12-06: an Abbey is named from the Temples section (Q11's separate label lost)
    "abbey_as_temple": ("crates/cartalith-civ/src/name_style.rs", '("temple", Some("Abbey")) => "Abbeys",', '("temple", Some("Abbey")) => "Temples",',
                        "every_pin_kind_has_a_real_section"),
    # a battle monument is named from the rock formations' section again
    "monument_as_rock": ("crates/cartalith-civ/src/name_style.rs", '("monument", _) => "Memorials",', '("monument", _) => "Monuments",',
                         "every_pin_kind_has_a_real_section"),
}
SHELL = {
    # the Label tool's pick does not see river names
    "river_unpicked": (OV, "\tvar rk := river_label_key_at(gx, gy)\n", "\tvar rk := \"\"\n", "V1 "),
    # a renamed river keeps drawing its generated name
    "river_ignores_rename": (OV, "var lb := {\"text\": String(ed.get(\"text\", row.get(\"name\", \"\")))",
                             "var lb := {\"text\": String(row.get(\"name\", \"\"))", "V3b"),
    # a hidden river name is still drawn
    "river_ignores_hidden": (OV, "\t\tif bool(ed.get(\"hidden\", false)):\n\t\t\tcontinue\n", "", "V6b"),
    # an edit is not re-read after the label changes (the map only learns at the next world refresh)
    "river_names_not_reread": ("shell/viewport_host.gd", "\t\toverlay.set_river_names(_bridge.river_name_rows())\n\toverlay.set_labels",
                               "\t\tpass\n\toverlay.set_labels", "V3b"),
    # a river's name can be dragged off its river
    "river_dragged": ("shell/workspaces/cartography_workspace.gd", "_auto_drag = not app.viewport.overlay.is_river_label_key(ak)",
                      "_auto_drag = true", "V8 "),
}


def mutate(path, old, new, body):
    raw = path.read_bytes()
    src = raw.decode("utf-8").replace("\r\n", "\n")
    if src.count(old) != 1:
        return "NOT_APPLIED (literal occurs %d times)" % src.count(old)
    try:
        m = src.replace(old, new)
        path.write_bytes((m.replace("\n", "\r\n") if b"\r\n" in raw else m).encode("utf-8"))
        return body()
    finally:
        path.write_bytes(raw)
        assert path.read_bytes() == raw


def rust(ws, target, names):
    out = {}
    for name in names or list(RUST):
        rel, old, new, test = RUST[name]

        def body():
            crate = "cartalith-civ" if "cartalith-civ" in rel else "cartalith-godot"
            p = subprocess.run(["cargo", "test", "-j", "4", "-p", crate, "--lib", "--", test],
                               cwd=ws, capture_output=True, text=True, encoding="utf-8", errors="replace",
                               env=dict(os.environ, CARGO_TARGET_DIR=target))
            text = p.stdout + p.stderr
            if "error[" in text or "could not compile" in text:
                return "BUILD_ERROR"
            if ("::tests::%s ... FAILED" % test) in text:
                return "KILLED by %s" % test
            return "SURVIVED" if "1 passed" in text else "UNCLEAR"
        out[name] = mutate(pathlib.Path(ws) / rel, old, new, body)
    return out


def fresh_appdata(root):
    r = pathlib.Path(root)
    for d in ("appdata", "localappdata", "worlds"):
        shutil.rmtree(r / d, ignore_errors=True)
        (r / d).mkdir(exist_ok=True)
    (r / "appdata" / "cartalith_settings.cfg").write_text('[storage_roots]\n\nprojects="%s"\n' % (r / "worlds").as_posix())


def run_phase(godot, dll, root, out, form, phase):
    env = dict(os.environ, RN_PHASE=phase, SN_SHOTS=str(pathlib.Path(out) / "shots"))
    p = subprocess.run([sys.executable, "-I", str(DRIVER), godot, "--shell", form, "res://tools/river_names_drive.gd",
                        "--dll", dll, "--out", str(pathlib.Path(out) / phase), "--root", root, "--timeout", "900"],
                       capture_output=True, text=True, encoding="utf-8", errors="replace", env=env)
    pathlib.Path(out).mkdir(parents=True, exist_ok=True)
    (pathlib.Path(out) / ("%s_%s_stdout.txt" % (form, phase))).write_text(p.stdout, encoding="utf-8")
    return p.stdout.splitlines()


def shell(godot, dll, root, outdir, form, names):
    out = {}
    for name in names or list(SHELL):
        rel, old, new, must = SHELL[name]

        def body():
            fresh_appdata(root)
            lines = run_phase(godot, dll, root, str(pathlib.Path(outdir) / form / ("mut_" + name)), form, "edit")
            fails = [l for l in lines if l.startswith("FAIL")]
            red = [l for l in fails if l.startswith("FAIL  " + must)]
            return ("KILLED by %s" % red[0][:110]) if red else ("KILLED (other check) %s" % fails[0][:110] if fails else "SURVIVED")
        out[name] = mutate(pathlib.Path(root) / "godot-project" / rel, old, new, body)
    return out


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    if sys.argv[1] == "rust":
        res = rust(sys.argv[2], sys.argv[3], sys.argv[4:])
    else:
        res = shell(*sys.argv[2:7], sys.argv[7:])
    for k, v in res.items():
        print("%-24s %s" % (k, v))
    sys.exit(0 if all(v.startswith("KILLED by") for v in res.values()) else 1)


if __name__ == "__main__":
    main()

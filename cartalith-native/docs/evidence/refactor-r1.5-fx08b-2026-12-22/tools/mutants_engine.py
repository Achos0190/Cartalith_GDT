"""Engine mutants of FX-08b, and the three the verifier found that no test held: one library with every mutant behind the
environment variable FX08_MUT, the named cases of `_regenkeep_cases_probe.gd` for each. The sources are put back in a
`finally`; rebuild afterwards. Control (no mutant) first.   usage: python -I mutants_engine.py <out file>"""
import io, os, subprocess, sys
S = "C:/cw/fx08/cartalith-native/crates/cartalith-godot/src/"
T, L, P, NS, C = S + "regen_turn.rs", S + "lib.rs", S + "project_bridge.rs", S + "name_style_bridge.rs", S + "infra_tools_bridge.rs"
V = "C:/cw/fx08/cartalith-native/crates/cartalith-vault/src/links.rs"
env = lambda n: f'std::env::var("FX08_MUT").is_ok_and(|m| m == "{n}")'
# name: file, literal, replacement (MUT is the switch), cases
M = {
    "notes_not_refiled": (T, "    store.reassign_entities(kind, moves);\n", "    if !MUT {\n        store.reassign_entities(kind, moves);\n    }\n", "turnnotes"),
    "notes_one_after_another": (T, "    store.reassign_entities(kind, moves);\n", "    if MUT {\n        for (a, b) in moves {\n            store.reassign_entity(kind, *a, *b);\n        }\n    } else {\n        store.reassign_entities(kind, moves);\n    }\n", "turnnotes"),
    "events_not_refiled": (T, "    events.events.iter_mut().for_each(|e| refile(Some(&e.entity_kind), &mut e.entity_id));\n", "    if !MUT {\n        events.events.iter_mut().for_each(|e| refile(Some(&e.entity_kind), &mut e.entity_id));\n    }\n", "turnnotes"),
    "styles_not_saved_while_held": (P, "        if let Some(civ) = self.held_civ() {\n            // A faction given", "        if let Some(civ) = self.held_civ().filter(|_| !MUT || self.civ.is_some()) {\n            // A faction given", "turnstyles"),
    "names_record_lost": (P, "    documents.extend(data.documents.get(SLOT_NAME_STYLES)", "    documents.extend(data.documents.get(SLOT_NAME_STYLES).filter(|_| !MUT)", "turnstyles"),
    "same_world_for_the_caches": (L, "            // shading (`world_epoch`), live tiles and the pyramid of a reopened project, and the tiles baked on disk.\n            self.world_epoch = self.world_epoch.wrapping_add(1);\n", "            // shading (`world_epoch`), live tiles and the pyramid of a reopened project, and the tiles baked on disk.\n            self.world_epoch = self.world_epoch.wrapping_add(u64::from(!MUT));\n", "turndrawn"),
    "baked_tiles_stay": (L, "            self.lod_worker.clear_seed();\n            self.atlas_clear();\n", "            self.lod_worker.clear_seed();\n            if !MUT {\n                self.atlas_clear();\n            }\n", "turndrawn"),
    "turns_a_finalized_world": (L, "        if let Err(msg) = self.bake.check(cartalith_engine::bake::Mutation::HeightEdit) {\n            return dict! { \"ok\" => false, \"offset\"", "        if let Err(msg) = self.bake.check(cartalith_engine::bake::Mutation::HeightEdit) && !MUT {\n            return dict! { \"ok\" => false, \"offset\"", "turndrawn"),
    "conflict_anchor_stays": (T, "            c.anchor_at.0 = t.x(c.anchor_at.0);\n", "            if !MUT {\n                c.anchor_at.0 = t.x(c.anchor_at.0);\n            }\n", "turnnotes"),
    "border_draft_stays": (T, "            t.draft(&mut e.territory_draft, |s, dx| s.cx += dx as i64);\n", "            if !MUT {\n                t.draft(&mut e.territory_draft, |s, dx| s.cx += dx as i64);\n            }\n", "turnnotes"),
    "measurement_stays": (C, "        drafts.chain(self.measure_points.iter_mut()).for_each(|p| p.0 = x(p.0));\n", "        drafts.chain(self.measure_points.iter_mut().filter(|_| !MUT)).for_each(|p| p.0 = x(p.0));\n", "turnnotes"),
}
bash = lambda c, **k: subprocess.run(["C:/Program Files/Git/bin/bash.exe", "-c", c], capture_output=True, text=True, encoding="utf-8", env=dict(os.environ, **k)).stdout
out, rows = sys.argv[1], []
def say(t):
    print(t, flush=True); rows.append(t); io.open(out, "w", encoding="utf-8", newline="\n").write("\n".join(rows) + "\n")
def cases(cs, mut):
    o = bash(f"bash C:/cw/fx08_cases.sh m {cs}", FX08_MUT=mut)
    bad = [l.strip() for l in o.splitlines() if "FAIL:" in l]
    return bad if "regenkeep cases:" in o else ["did not finish"]
kept = {f: io.open(f, encoding="utf-8", newline="").read() for f in {v[0] for v in M.values()}}
try:
    new = dict(kept)
    done = set()
    for n, (f, a, b, _) in M.items():
        crlf = "\r\n" in kept[f]
        a, b = (x.replace("\n", "\r\n") if crlf else x for x in (a, b.replace("MUT", env(n))))
        if n == "notes_one_after_another":   # shares its line with the first: nested into it
            a, b = a.strip(), b.strip()
        assert new[f].count(a) == 1, (n, new[f].count(a))
        new[f] = new[f].replace(a, b)
    for f, t in new.items():
        io.open(f, "w", encoding="utf-8", newline="").write(t)
    built = bash("bash C:/cw/fx08_b.sh")
finally:
    for f, t in kept.items():
        io.open(f, "w", encoding="utf-8", newline="").write(t)
if "BUILD_ERROR" in built:
    say(built); sys.exit(1)
bad = cases("turnnotes,turnstyles,turndrawn", "")
say(f"control {'green' if not bad else 'RED ' + str(bad)}")
for n, (*_, cs) in M.items():
    bad = cases(cs, n)
    say(f"{n} {'KILLED' if bad else 'SURVIVED'} | {cs} | {(bad or ['-'])[0][:170]}")

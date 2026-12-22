"""FX-08a mutants: one per kept item, each dropping or breaking exactly that item, graded by the probe and its gate.

usage: python -I mutants.py <worktree>/cartalith-native <all.sh> [name ...]

`all.sh <tag>` builds the debug DLL, runs `_regenkeep_probe.gd` headless and then `tests/regen_keep_gate.rs`; it is the
command the control run used. For each mutant: the exact literal must occur once (CRLF-insensitive), the file is put back
in a `finally`, and its hash is compared with the one from before the run. KILLED needs a red gate test or a FAIL line of
the probe; a build that fails is BUILD_ERROR, never KILLED. Run alone: nothing else may build from this tree meanwhile.
"""
import hashlib
import io
import subprocess
import sys

ROOT, ALL = sys.argv[1], sys.argv[2]
# Git's own: a bare "bash" from Python finds the Windows Subsystem for Linux one, which runs nothing here (NO_RESULT).
BASH = "C:/Program Files/Git/bin/bash.exe"
S = ROOT + "/crates/cartalith-godot/src/"
B, K, P, L = S + "regen_bridge.rs", S + "regen_keep.rs", S + "project_bridge.rs", S + "lib.rs"

M = {
    # --- marks and tools (regen_bridge.rs)
    "labels": (B, "        self.labels = k.labels.take().or_else(|| self.labels.take());\n", ""),
    "icons": (B, "        self.icons = k.icons.take().or_else(|| self.icons.take());\n", ""),
    "pois": (B, "        self.pois = std::mem::take(&mut k.pois);\n", ""),
    "poi_counter": (B, "        self.poi_next_id = k.poi_next_id;\n", ""),
    "custom_pins": (B, "        self.custom_pins = std::mem::take(&mut k.custom_pins);\n", ""),
    "ways_routes": (B, "            infra.way_drag_forget();\n", "            infra.way_drag_forget();\n            infra.ways.clear();\n"),
    "routes": (B, "            infra.way_drag_forget();\n", "            infra.way_drag_forget();\n            infra.routes.clear();\n"),
    "region": (B, "            infra.way_drag_forget();\n", "            infra.way_drag_forget();\n            infra.region = None;\n"),
    "journeys": (B, "infra.journeys = before.into_iter().map(", "infra.journeys = before.into_iter().take(0).map("),
    "journeys_always_relaid": (B, "!same_ground && !self.route_holds(j, &old_places)", "true"),
    "journeys_missing_stop_dropped": (B, ".map(|j| laid.remove(&j.id).unwrap_or(j)).collect();", ".filter_map(|j| if same_ground { Some(j) } else { laid.remove(&j.id) }).collect();"),
    "frozen_towns": (B, "        self.town_install(Arc::clone(&k.towns));\n", ""),
    "paint": (B, "            self.paint = Some(e);\n", "            let _ = e;\n"),
    "painted_borders": (B, "            fresh.territory_paint = kept.territory_paint;\n", ""),
    "name_stream": (B, "            fresh.name_rng = kept.name_rng;\n", ""),
    "colour_paint": (B, "        self.icons = k.icons.take()", "        self.colour_paint = None;\n        self.icons = k.icons.take()"),
    "landmark_names": (B, "        self.icons = k.icons.take()", "        self.landmark_user_names.clear();\n        self.icons = k.icons.take()"),
    # --- the ground
    "sculpt_not_applied": (B, "            stamps = rk::replay_sculpt(ed, Arc::make_mut(&mut ws.field).as_mut_slice(), &k.height_log, sea);\n", "            let _ = (ed, ws);\n"),
    "sculpt_locks": (B, "                crate::store_sculpt_locks(ws, &ed.water);\n", ""),
    "sculpt_log": (B, "        self.height_log = std::mem::take(&mut k.height_log).after_regenerate();\n", ""),
    "sculpt_draft": (B, "            self.sculpt = Some(kept);\n", "            self.sculpt = Some(crate::sculpt_bridge::SculptEditor { water: kept.water, ..crate::sculpt_bridge::SculptEditor::new(p.gw, p.gh, None, None, 1) });\n"),
    "forced_lakes": (B, "k.forced_lakes.take().is_some_and(|m| self.merge_forced_lakes(&m))", "k.forced_lakes.take().is_some_and(|_| false)"),
    # --- filed by id
    "conflicts": (B, "        self.conflicts = std::mem::take(&mut k.conflicts);\n", ""),
    "vault_links": (B, "        store.links = std::mem::take(&mut k.links);\n", ""),
    "timeline_decisions": (B, "        store.timelines = std::mem::take(&mut k.decisions);\n", ""),
    "timeline_range": (B, "        (store.tl_start, store.tl_end) = k.tl_range;\n", ""),
    "map_snapshots": (B, "        store.snapshots = std::mem::take(&mut k.snapshots);\n", ""),
    "events": (B, "        self.vault.events = std::mem::take(&mut k.events);\n", ""),
    "foreign_entries": (B, "        self.carried_foreign = std::mem::take(&mut k.foreign);\n", ""),
    "world_name": (B, "        self.world_name = k.world_name.take().or_else(|| self.world_name.take());\n", ""),
    # --- the civilisation
    "timeline_years": (B, "        civ.timeline = std::mem::take(&mut old.timeline);\n", ""),
    "year": (B, "        civ.year = old.year;\n        if let", "        if let"),
    "roster": (B, "            civ.faction_roster = r;\n", "            let _ = r;\n"),
    "religions": (B, "        civ.religions = std::mem::take(&mut old.religions);\n", ""),
    "names_tracked": (B, "        civ.names_tracked = old.names_tracked;\n", ""),
    "shown_year": (B, "old.territory_year.filter(|y| civ.timeline.iter().any(|s| s.year == *y))", "old.territory_year.filter(|_| false)"),
    "belief": (B, "            (civ.belief, civ.belief_seed_key) = std::mem::take(&mut old.belief);\n", ""),
    "region_names_and_ids": (B, "        rk::hold_regions(old, civ, &bound.provinces, &bound.continents);\n", ""),
    "derive_again": (B, "        if derive || ground {\n", "        if false && (derive || ground) {\n"),
    "place_names": (K, "            s.name.clone_from(&l.name);\n", ""),
    "place_tier": (K, "            (s.placement.kind, s.placement.capital) = (l.placement.kind, l.placement.capital);\n", ""),
    "place_faction": (K, "            s.placement.faction = l.placement.faction;\n", ""),
    "place_population": (K, "            s.pop = l.pop;\n", ""),
    "place_extras": (K, "            civ.place_extras.0.insert(w.tid, row);\n", ""),
    "deleted_places": (K, "            gone.insert(i);\n            continue;\n", "            continue;\n"),
    "hand_placed": (K, "        civ.settlements.push(s.clone());\n", ""),
    "hand_placed_extras": (K, "            civ.place_extras.0.insert(p.tid, e);\n", "            let _ = e;\n"),
    "parked": (K, "    civ.places.parked = parked;\n", "    drop(parked);\n"),
    "old_ids": (K, "            tids[i] = w.tid;\n", "            let _ = i;\n"),
    "new_ids_from_one": (K, "    let first_new = old.next_tid.max(1);\n", "    let first_new = 1000;\n"),
    "road_ids": (K, "    civ_inherit_way_tids(&mut civ.ways, &civ.settlements, &old.way_tids);\n", ""),
    # --- the save
    "saved_log": (P, "            baked,\n            unlogged,\n        };\n", "            baked: Vec::new(),\n            unlogged,\n        };\n"),
    "saved_record": (P, "        generated: generated_dto(&civ.places),\n", "        generated: None,\n"),
    "saved_parked": (P, "        parked: parked_dtos(&civ.places),\n", "        parked: Vec::new(),\n"),
    "saved_borders": (P, "        claim_paint: paint_runs(tools.and_then(|t| t.territory_paint.cells())),\n", "        claim_paint: Vec::new(),\n"),
    # --- the frozen-town warning
    "per_town_switch": (S + "../../cartalith-civ/src/town_freeze.rs", 'pub const PER_TOWN_SWITCHES: &[&str] = &["civ_bank_origin"];', "pub const PER_TOWN_SWITCHES: &[&str] = &[];"),
}


def main():
    want = sys.argv[3:] or list(M)
    results = []
    for name in want:
        path, a, b = M[name]
        raw = open(path, "rb").read()
        before = hashlib.sha256(raw).hexdigest()
        crlf = b"\r\n" in raw
        text = raw.decode("utf-8").replace("\r\n", "\n")
        assert text.count(a) == 1, (name, text.count(a))
        text = text.replace(a, b)
        try:
            io.open(path, "w", encoding="utf-8", newline="").write(text.replace("\n", "\r\n") if crlf else text)
            out = subprocess.run([BASH, ALL, "mut"], capture_output=True, text=True, encoding="utf-8", errors="replace").stdout
        finally:
            open(path, "wb").write(raw)
        assert hashlib.sha256(open(path, "rb").read()).hexdigest() == before
        if "BUILD_ERROR" in out:
            grade, why = "BUILD_ERROR", next((l for l in out.splitlines() if l.startswith("error")), "")
        else:
            red = [l for l in out.splitlines() if "... FAILED" in l or "FAIL:" in l]
            ran = "test result" in out
            grade = "KILLED" if red else ("SURVIVED" if ran else "NO_RESULT")
            why = "; ".join(x.strip().replace("test ", "").replace(" ... FAILED", "") for x in red)[:200]
        results.append(grade)
        print(f"{grade:11} {name:30} {why}", flush=True)
    print("TOTAL", {g: results.count(g) for g in sorted(set(results))}, flush=True)


main()

"""Mutants of the FX-08a fixes, all in ONE debug DLL and switched on one at a time by FX08_MUT=<name>, so that sixty-odd
mutants cost one build. A mutant is killed by the first of: the unit tests, `_regenkeep_cases_probe.gd` (the named cases),
`_regenkeep_probe.gd` with `regen_keep_gate.rs`. The control (no name) must be green on all of them first.

usage: python -I mutants_fix.py apply | restore | run <out file> [name ...]
Edits the lane's own worktree between `apply` and `restore`, which puts every file back byte for byte from a copy.
Nothing may be committed in between. The three shell scripts it calls are the lane's (README, "How to run").
"""
import io, os, subprocess, sys
S = "C:/cw/fx08/cartalith-native/crates/cartalith-godot/src/"
BK = "C:/cw/fx08_scr/orig/"
BASH = "C:/Program Files/Git/bin/bash.exe"
K, B, T, L, P = S+"regen_keep.rs", S+"regen_bridge.rs", S+"regen_turn.rs", S+"lib.rs", S+"project_bridge.rs"
m = lambda n: f'crate::mutant("{n}")'
M = {}   # name -> (file, literal, switched, cases); a name starting with "g:" runs the main probe and gate instead of cases

def skip(name, f, a, cases):
    """The mutant leaves out the whole statement(s) `a`."""
    ind = a[:len(a) - len(a.lstrip(" "))]
    M[name] = (f, a, f"{ind}if !{m(name)} {{\n{a}{ind}}}\n", cases)

def expr(name, f, a, b, cases):
    """`b` holds MUT where the switch goes."""
    M[name] = (f, a, b.replace("MUT", m(name)), cases)

# --- fix 1
expr("half_made_world_stays", B, "            Err(_) => {\n                self.release_world();\n", "            Err(_) => {\n                if !MUT {\n                    self.release_world();\n                }\n", "die")
skip("held_dropped_on_failure", B, "                self.regen_held = Some(k);\n", "die")
expr("failure_says_true", B, "                false\n            }\n        }\n    }\n", "                MUT\n            }\n        }\n    }\n", "die")
expr("plan_hides_held", B, "        if self.source.is_none() && self.regen_held.is_some() {\n            d.set(", "        if !MUT && self.source.is_none() && self.regen_held.is_some() {\n            d.set(", "die")
# --- fix 2, 3
expr("no_ids_above_bound", K, "d.next_tid.max(highest.saturating_add(1))", "d.next_tid.max(if MUT { 1 } else { highest.saturating_add(1) })", "centre")
skip("populate_ids_from_one", L, "            regen_keep::shift_ids(&mut fresh, old.next_tid.saturating_sub(1));\n", "populate")
expr("shift_not_generated", K, "    civ.settlements.iter_mut().chain(civ.places.generated.iter_mut().flatten()).for_each(|s| up(&mut s.tid));\n", "    civ.settlements.iter_mut().chain(civ.places.generated.iter_mut().flatten().filter(|_| !MUT)).for_each(|s| up(&mut s.tid));\n", "populate")
skip("reprovince_renumbers", L, "    regen_keep::keep_province_ids(&was, civ);\n", "provinces")
skip("recompute_renumbers", L, "            regen_keep::keep_province_ids(&was_seats, &mut fresh);\n", "provinces")
skip("delete_moves_indices", L, "        civ.places.before_delete(&civ.settlements);\n", "provinces")
# --- fix 4
expr("set_forgotten", K, "            w.set = w.set.or(PlaceSet::differing(", "            w.set = (if MUT { PlaceSet::default() } else { w.set }).or(PlaceSet::differing(", "coincide")
expr("faction_set_forgotten", K, "        let (c, t) = self.faction_set.get(&i).copied().unwrap_or_default();\n", "        let (c, t) = self.faction_set.get(&i).copied().filter(|_| !MUT).unwrap_or_default();\n", "coincide")
expr("set_not_saved", P, "        set: regen_keep::place_sets(civ).into_iter()", "        set: regen_keep::place_sets(civ).into_iter().filter(|_| !MUT)", "coincide")
expr("faction_set_not_saved", P, "faction_set: r.faction_sets(&civ.faction_roster),", "faction_set: if MUT { Default::default() } else { r.faction_sets(&civ.faction_roster) },", "coincide")
# --- fix 5
skip("ways_not_removed_again", B, "        rk::remove_ways_again(civ, &old.removed);\n", "removals")
expr("lanes_not_removed", K, "id| !removed.gone_lanes.contains(&id)", "id| MUT || !removed.gone_lanes.contains(&id)", "removals")
expr("gone_roads_forgotten", K, "    net.gone_roads = not_here(", "    net.gone_roads = if MUT { Default::default() } else { not_here(", "removals")
expr("cleared_ways_forgotten", K, "(net.no_roads, net.no_lanes) = (removed.no_roads, removed.no_lanes);", "(net.no_roads, net.no_lanes) = if MUT { (false, false) } else { (removed.no_roads, removed.no_lanes) };", "removals")
expr("claims_return", B, "        if old.places.claims_cleared {\n", "        if old.places.claims_cleared && !MUT {\n", "removals")
expr("network_not_saved", P, "        network: civ.places.network.as_ref().map(NetworkDto::from),\n", "        network: civ.places.network.as_ref().filter(|_| !MUT).map(NetworkDto::from),\n", "removals")
expr("cleared_not_saved", P, "        cleared: [(civ.places.claims_cleared,", "        cleared: [(!MUT && civ.places.claims_cleared,", "removals")
expr("faction_returns", K, "    let want = if seeded > old.0.len() {", "    let want = if !MUT && seeded > old.0.len() {", "faction")
expr("removed_faction_holds_towns", B, "        let ground = rk::unclaim(civ) || ground", "        let ground = (!MUT && rk::unclaim(civ)) || ground", "faction")
# --- fix 6
expr("report_drops_decisions", B, "        for d in &self.vault.store.timelines {\n", "        for d in self.vault.store.timelines.iter().filter(|_| !MUT) {\n", "dangling")
expr("report_drops_events", B, "        for e in &self.vault.events.events {\n", "        for e in self.vault.events.events.iter().filter(|_| !MUT) {\n", "dangling")
expr("report_drops_landmark_notes", B, "l.entity_kind.known() == Some(EntityKind::Landmark) &&", "!MUT && l.entity_kind.known() == Some(EntityKind::Landmark) &&", "dangling")
expr("waiting_hidden_after_reopen", B, "            return flag_rows(&self.civ.as_ref().map(", "            return flag_rows(&self.civ.as_ref().filter(|_| !MUT).map(", "listed")
expr("report_drops_conflicts", B, "            if c.anchor.is_some_and(", "            if !MUT && c.anchor.is_some_and(", "flags")
expr("report_drops_towns", B, "                None => out.push(Flag::stored(\"town\"", "                None if MUT => {}\n                None => out.push(Flag::stored(\"town\"", "flags")
expr("report_drops_drowned", B, "            if *was && !now {", "            if *was && !now && !MUT {", "flags")
# --- fix 7
expr("years_not_bound", K, "chain(recorded_ids(&self.timeline))", "chain(recorded_ids(if MUT { &[] } else { &self.timeline }))", "years")
expr("year_roads_new_ids", K, "    for (k, t) in removed.chain(recorded) {\n", "    for (k, t) in removed.chain(recorded.filter(|_| !MUT)) {\n", "years")
skip("years_row_missing", B, "        out.extend(rk::years_row(civ));\n", "years")
expr("unedited_called_edit", K, "    pub fn is_edit(&self) -> bool {\n", "    pub fn is_edit(&self) -> bool {\n        if MUT {\n            return true;\n        }\n", "years")
expr("journey_end_by_nearness", B, "            Some(_) if !on(old_places, p)", "            Some(_) if !MUT && !on(old_places, p)", "journey")
# --- region names
expr("landmass_name_not_put_back", K, "        if let Some((_, name)) = old.given.continents.iter().find(", "        if let Some((_, name)) = old.given.continents.iter().filter(|_| !MUT).find(", "regions")
skip("region_names_not_reported", B, "        out.extend(rk::GivenNames::rows(civ));\n", "regions")
expr("landmass_names_not_saved", P, "        named_landmasses: given.continents,\n", "        named_landmasses: if MUT { Vec::new() } else { given.continents },\n", "regions")
# --- owner's answers: put on the map, cleared, lost edits, the turn
expr("put_on_water", K, "    if !dry(x, y) {\n", "    if !MUT && !dry(x, y) {\n", "put")
expr("put_forgets_origin", K, "    if q.generated.is_some() {\n        civ.places.placed.push(", "    if !MUT && q.generated.is_some() {\n        civ.places.placed.push(", "put")
expr("placed_not_saved", P, "        placed: parked_dtos(&civ.places.placed),\n", "        placed: parked_dtos(if MUT { &[] } else { &civ.places.placed }),\n", "put")
expr("cleared_world_refills", K, "    let emptied = old_places.places_cleared;\n", "    let emptied = old_places.places_cleared && !MUT;\n", "cleared")
expr("cleared_not_recorded", L, "        places_cleared: true,\n", "        places_cleared: !MUT,\n", "cleared")
skip("populate_keeps_it_empty", B, "        old.places.places_cleared = false;\n", "cleared")
expr("lost_count_missing", B, "            if f.count > 0 {\n", "            if !MUT && f.count > 0 {\n", "lost")
expr("ground_not_turned", T, "            HeightOp::Turn { offset, .. } => {\n", "            HeightOp::Turn { .. } if MUT => {}\n            HeightOp::Turn { offset, .. } => {\n", "centre")
expr("early_sculpt_lost", T, "                stamps += n;\n", "                stamps += n;\n                if MUT {\n                    cartalith_engine::center::turn_world(ws, gw, gh, 1);\n                }\n", "centre")
expr("marks_not_turned", T, "        if gw == 0 || !self.height_log.turned() {\n", "        if MUT || gw == 0 || !self.height_log.turned() {\n", "centre")
expr("towns_not_held", T, "            dropped = rk::OldCiv::from(c).into_dropped();\n", "            dropped = rk::OldCiv::from(c).into_dropped();\n            if MUT {\n                dropped.towns.clear();\n            }\n", "centre")
expr("claims_not_held", T, "            dropped.claims = paint.as_ref()", "            dropped.claims = paint.as_ref().filter(|_| !MUT)", "centre")
expr("towns_not_turned", B, "        if let Some(t) = turn {\n            civ.settlements", "        if let Some(t) = turn.filter(|_| !MUT) {\n            civ.settlements", "centre")
expr("turn_forgotten_after", K, "        self.ops.retain(|o| !matches!(o, HeightOp::Other(_)));\n", "        self.ops.retain(|o| !matches!(o, HeightOp::Other(_)) && !(MUT && matches!(o, HeightOp::Turn { .. })));\n", "centre")
expr("dropped_not_saved", P, "                towns: parked_dtos(&dropped.towns),\n", "                towns: parked_dtos(if MUT { &[] } else { &dropped.towns }),\n", "centre")
# --- the first round's mutants on lines that were rewritten: each kind must cross
for n, a in {
    "k_labels": "        self.labels = k.labels.take().or_else(|| self.labels.take());\n",
    "k_icons": "        self.icons = k.icons.take().or_else(|| self.icons.take());\n",
    "k_pois": "        self.pois = std::mem::take(&mut k.pois);\n",
    "k_custom_pins": "        self.custom_pins = std::mem::take(&mut k.custom_pins);\n",
    "k_towns": "        self.town_install(Arc::clone(&k.towns));\n",
    "k_height_log": "        self.height_log = std::mem::take(&mut k.height_log).after_regenerate();\n",
    "k_conflicts": "        self.conflicts = std::mem::take(&mut k.conflicts);\n",
    "k_links": "        store.links = std::mem::take(&mut k.links);\n",
    "k_decisions": "        store.timelines = std::mem::take(&mut k.decisions);\n",
    "k_range": "        (store.tl_start, store.tl_end) = k.tl_range;\n",
    "k_snapshots": "        store.snapshots = std::mem::take(&mut k.snapshots);\n",
    "k_events": "        self.vault.events = std::mem::take(&mut k.events);\n",
    "k_foreign": "        self.carried_foreign = std::mem::take(&mut k.foreign);\n",
    "k_world_art": "        self.world_art = std::mem::take(&mut k.world_art);\n",
    "k_world_name": "        self.world_name = k.world_name.take().or_else(|| self.world_name.take());\n",
    "k_name_stream": "            fresh.name_rng = kept.name_rng;\n",
    "k_timeline": "        civ.timeline = old.timeline;\n",
}.items():
    skip(n, B, a, "g:")
expr("k_paint", B, "        if let Some(mut e) = k.paint.take() {\n", "        if let Some(mut e) = k.paint.take().filter(|_| !MUT) {\n", "g:")
expr("k_sculpt_draft", B, "        if let Some(mut kept) = k.sculpt.take() {\n", "        if let Some(mut kept) = k.sculpt.take().filter(|_| !MUT) {\n", "g:")
expr("k_infra", B, "        if let Some(mut infra) = k.infra.take() {\n", "        if let Some(mut infra) = k.infra.take().filter(|_| !MUT) {\n", "g:")
expr("k_claims", B, "            fresh.territory_paint = kept.territory_paint.clone();\n", "            fresh.territory_paint = if MUT { Default::default() } else { kept.territory_paint.clone() };\n", "g:")
expr("k_sculpt_replay", B, "k.height_log.after_last_turn(), sea);\n", "if MUT { &[] } else { k.height_log.after_last_turn() }, sea);\n", "g:")
expr("k_forced_lakes", B, "k.forced_lakes.as_deref().is_some_and(|m| self", "k.forced_lakes.as_deref().is_some_and(|m| !MUT && self", "g:")
expr("k_shown_year", B, "        let shown = old.territory_year.and_then(", "        let shown = old.territory_year.filter(|_| !MUT).and_then(", "g:")
expr("k_parked", K, "    civ.places.parked = parked;\n", "    civ.places.parked = if MUT { Vec::new() } else { parked };\n", "g:")
expr("k_deleted_places", K, "            gone.insert(i);\n            continue;\n", "            if !MUT {\n                gone.insert(i);\n            }\n            continue;\n", "g:")
expr("k_journeys", B, "            infra.journeys = done.journeys;\n", "            infra.journeys = if MUT { Vec::new() } else { done.journeys };\n", "g:")
if "gone_roads_forgotten" in M:   # the closing brace of that switch
    f, a, b, c = M["gone_roads_forgotten"]
    tail = "&removed.gone_roads, net.roads.iter().map(|r| r.0).collect());\n"
    M["gone_roads_forgotten"] = (f, a + tail, b + tail.replace(";\n", " };\n"), c)
TAIL = '''
/// Scratch: whether FX08_MUT names this mutant.
pub(crate) fn mutant(name: &str) -> bool {
    std::env::var("FX08_MUT").is_ok_and(|m| m == name)
}
'''
rd = lambda p: io.open(p, encoding="utf-8", newline="").read()
def wr(p, s): io.open(p, "w", encoding="utf-8", newline="").write(s)
FILES = [K, B, T, L, P]

def sh(script, *a, mut=""):
    e = dict(os.environ, FX08_MUT=mut)
    return subprocess.run([BASH, script, *a], capture_output=True, text=True, encoding="utf-8", errors="replace", env=e).stdout

def judge(name, cases):
    """The first red check, or "" when all are green."""
    u = sh("C:/cw/fx08_t.sh", "-p", "cartalith-godot", "--lib", "-j", "5", "-q", "--", "regen_", "project_bridge", "civ_merge", mut=name)
    if "test result: ok" not in u:
        return "unit: " + " ".join(l.strip() for l in u.split("\n") if l.startswith("    "))[:120] if "FAILED" in u else "unit: did not run"
    if cases != "g:":
        c = sh("C:/cw/fx08_cases.sh", "mut", *([cases] if cases else []), mut=name)
        if "regenkeep cases: PASS" not in c:
            f = [l.strip() for l in c.split("\n") if "FAIL:" in l]
            return "cases: " + (f[0][:140] if f else "did not finish")
    if cases in ("g:", ""):
        g = sh("C:/cw/fx08_gate.sh", "mut", mut=name)
        if "probe exit 0" not in g or "test result: ok" not in g:
            f = [l.strip() for l in g.split("\n") if "FAIL:" in l or "... FAILED" in l]
            return "gate: " + (f[0][:140] if f else "red")
    return ""

if sys.argv[1] == "apply":
    os.makedirs(BK, exist_ok=True)
    text = {}
    for p in FILES:
        s = rd(p); assert "crate::mutant(" not in s, p; wr(BK + os.path.basename(p), s); text[p] = (s.replace("\r\n", "\n"), "\r\n" in s)
    bad = [(n, text[f][0].count(a)) for n, (f, a, b, c) in M.items() if text[f][0].count(a) != 1]
    if bad: sys.exit(f"literals: {bad}")
    for n, (f, a, b, c) in M.items():
        s, cr = text[f]; assert s.count(a) == 1, n; text[f] = (s.replace(a, b), cr)
    s, cr = text[L]; text[L] = (s + TAIL, cr)
    for p, (s, cr) in text.items(): wr(p, s.replace("\n", "\r\n") if cr else s)
    print(len(M), "mutants in")
elif sys.argv[1] == "restore":
    for p in FILES: wr(p, rd(BK + os.path.basename(p)))
else:
    out = open(sys.argv[2], "a", encoding="utf-8", buffering=1)
    done = set() if not os.path.exists(sys.argv[2]) else {l.split()[0] for l in open(sys.argv[2], encoding="utf-8")}
    if "control" not in done:
        r = judge("", ""); out.write(f"control {'green' if not r else 'RED ' + r}\n")
        if r: sys.exit("control red")
    for n, (_, _, _, c) in M.items():
        if n in done or (sys.argv[3:] and n not in sys.argv[3:]): continue
        r = judge(n, c); out.write(f"{n} {'KILLED by ' + r if r else 'SURVIVED'}\n")
    out.write("END\n")

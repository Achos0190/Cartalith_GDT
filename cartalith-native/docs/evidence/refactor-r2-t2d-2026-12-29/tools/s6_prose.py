"""T2-d, commit 6: the sentences the move made stale. Each old text must stand exactly once (or as often as said)."""
import os
import pathlib, re
R = pathlib.Path(os.environ['TREE'] + '/cartalith-native/crates')
def ed(f, *pairs):
    p = R / f; raw = p.read_bytes().decode('utf-8'); crlf = '\r\n' in raw; t = raw.replace('\r\n', '\n')
    for a, b in pairs:
        n = t.count(a); assert n == 1, (f, n, a[:90]); t = t.replace(a, b)
    p.write_bytes((t.replace('\n', '\r\n') if crlf else t).encode('utf-8'))
def links(f):
    """Doc links that named the crate from outside, or the shell's class."""
    p = R / f; raw = p.read_bytes().decode('utf-8'); out = []
    for l in raw.split('\n'):
        if l.lstrip().startswith('//'):
            l = re.sub(r'\[`cartalith_civ::([\w:]+)`\]', r'[`crate::\1`]', l)
            l = re.sub(r'\[`(WorldGen(?:::\w+)?)`\]', r'`\1`', l)
        out.append(l)
    p.write_bytes('\n'.join(out).encode('utf-8'))
C, E, G = 'cartalith-civ/', 'cartalith-engine/', 'cartalith-godot/'
for f in ('pipeline.rs', 'pipeline/mil_world.rs'): links(C + 'src/' + f)
ed(C + 'src/pipeline.rs',
   ("made again) and [`CivRebuilt`] (what came of it). The state only: the pass that fills it is still\n//! `cartalith-godot`'s `compute_civilisation_with`, and so are the functions that need the Territory tool.\n",
    "made again) and [`CivRebuilt`] (what came of it). The pass that fills it is [`compute_civilisation_with`], below them with the\n//! helpers that it and its callers share; the military reading is [`mil_world`]. In the shell stay the wrapper that logs the\n//! pass's steps (`cartalith-godot`'s `compute_civilisation`) and the functions that need the Territory tool.\n"),
   ("///   silent-loss failure `civ_roster_bridge`'s", "///   silent-loss failure `faction_roster`'s"))
t = (R / (C + 'src/pipeline.rs')).read_bytes().decode('utf-8'); n = len(re.findall(r'\[`compute_civilisation`\]', t)); assert n == 2, n
(R / (C + 'src/pipeline.rs')).write_bytes(t.replace('[`compute_civilisation`]', '[`compute_civilisation_with`]').encode('utf-8'))
ed(C + 'src/pipeline/mil_world.rs', ("/// `pub(crate)`, not private: `project_bridge.rs`'s\n", "/// `pub`, not private: `cartalith-godot`'s `project_bridge.rs`'s\n"))
ed(C + 'src/pipeline/tests.rs', ("own snapshot semantics; and the belief layer's and the custom religions' half that stands on [`CivData`]. The tests that also\n//! need `civ_merge` or `religion_shares` are in `cartalith-godot`'s `civ_timeline_tests`.\n",
   "own snapshot semantics; the belief layer and the custom religions, through `civ_merge` and `religion_shares` too; and the\n//! small helpers of the pass on plain grids. The pass itself is tested in `pass_tests.rs`.\n"))
ed(C + 'src/regen_keep/tests.rs', ("the tests that also\n//! need `civ_merge`, `civ_clear_places_state` or the log of the ground's edits are its `src/regen_keep_tests.rs`.", "the tests that also\n//! need `civ_clear_places_state` or the log of the ground's edits are its `src/regen_keep_tests.rs`."))
ed(C + 'src/lib.rs',
   ("persisted across a save. `civ_military_bridge::defences` composes both into\n", "persisted across a save. `pipeline::mil_world::MilWorld` composes both into\n"),
   ("/// `specialisation` and `fortified` **do** -- `cartalith-godot`'s\n/// `civ_military_bridge::defences` fills both off\n", "/// `specialisation` and `fortified` **do** --\n/// [`pipeline::mil_world::MilWorld::defences_of`] fills both off\n"),
   ("The bridge switched: `cartalith-godot/src/lib.rs`'s\n/// auto-populate path calls *this* function", "The bridge switched: the\n/// auto-populate path (now [`pipeline::compute_civilisation_with`]) calls *this* function"),
   ("/// `pub` (not crate-private like the rest of this function's neighbourhood)\n/// because `cartalith-godot`'s village-seeding path\n/// (`crates/cartalith-godot/src/lib.rs`, `civ_seed_villages` call site)\n/// must replicate",
    "/// `pub` (not crate-private like the rest of this function's neighbourhood)\n/// because the village-seeding path (`civ_seed_villages`' call site, in\n/// `cartalith-godot` until [`pipeline::compute_civilisation_with`] came here)\n/// must replicate"),
   ("/// `compute_civilisation` in `cartalith-godot` calls it, or its merged form,", "/// [`pipeline::compute_civilisation_with`] calls it, or its merged form,"))
ed(C + 'src/landmark.rs',
   ("`landmark_resource_pairs` in `cartalith-godot/src/\n/// lib.rs` zips", "`landmark_resource_pairs` in\n/// `pipeline.rs` zips"),
   ("    /// `compute_civilisation` (`cartalith-godot/src/lib.rs`) is a private\n    /// function in a cdylib, so its call sequence is reproduced here.\n",
    "    /// The app's own pass is [`crate::pipeline::compute_civilisation_with`]. It was a\n    /// private function in a cdylib when this was written (until R2 T2-d), so its call sequence is reproduced here.\n"))
ed(C + 'src/timeline.rs',
   ("generation time (`compute_civilisation`, `cartalith-godot/src/lib.rs`)", "generation time (`compute_civilisation_with`, `pipeline.rs`)"),
   ("lives on `CivData` (`cartalith-godot/src/lib.rs`)", "lives on `CivData` (`pipeline.rs`)"),
   ("the military reading consumes (`civ_military_bridge`'s manpower model:", "the military reading consumes (`pipeline::mil_world`'s manpower model:"),
   ("the military reading consumes (`civ_military_bridge::defences_of`:", "the military reading consumes (`pipeline::mil_world`'s `defences_of`:"))
ed(C + 'src/faction_roster.rs', ("//! `civ_military_bridge::defences` (`um_wall_spec`", "//! `pipeline::mil_world`'s `defences_of` (`um_wall_spec`"), ("(`civ_military_bridge::garrisons_for`)", "(`pipeline::mil_world::garrisons_for`)"))
ed(C + 'src/way_class.rs', ("//! R4, read at their symbols): `cartalith-godot`'s\n//! `civ_military_bridge::way_logistics_weight` is", "//! R4, read at their symbols):\n//! `pipeline::mil_world::way_logistics_weight` is"),
   ("(the military logistics weight in `cartalith-godot`'s\n    /// `civ_military_bridge`, the landmark", "(the military logistics weight in\n    /// `pipeline::mil_world`, the landmark"))
ed(C + 'src/manpower.rs', ("See `civ_military_bridge.rs` for where each", "See `pipeline::mil_world` for where each"))
ed(C + 'src/roster.rs', ("wired at `civ_military_bridge.rs` (`MIL", "wired at `pipeline::mil_world` (`MIL"), ("through `civ_military_bridge.rs` (`entry.government`)", "through `pipeline::mil_world` (`entry.government`)"), ("per faction (`civ_military_bridge.rs`)", "per faction (`pipeline::mil_world`)"))
ed(C + 'src/urban_adapter.rs', ("across a save, and `civ_military_bridge::defences` and\n", "across a save, and `pipeline::mil_world`'s `defences_of` and\n"),
   ("    /// `civ_military_bridge::defences` both do", "    /// `pipeline::mil_world`'s `defences_of` both do"), ("both `civ_military_bridge::defences` and", "both `pipeline::mil_world`'s `defences_of` and"))
ed(C + 'examples/affordance_gpu_compare.rs', ("is `compute_civilisation`'s (`cartalith-godot/src/lib.rs`)", "is `compute_civilisation_with`'s (`src/pipeline.rs`)"))
ed(C + 'examples/_memlane_peak.rs', ("//! Reproduces `cartalith-godot::compute_civilisation`'s default auto-populate", "//! Reproduces `cartalith_civ::pipeline::compute_civilisation_with`'s default auto-populate"))
ed(C + 'examples/civ_timing_bench.rs',
   ("`compute_civilisation()` itself\n// (`cartalith-godot`) can't be benchmarked directly from here -- it's a\n// private fn in a cdylib-only crate (`ARCHITECTURE.md`'s gdext boundary) --\n// this covers", "`compute_civilisation()` itself\n// was a private fn of the cdylib-only `cartalith-godot` when this was written\n// (its body is `cartalith_civ::pipeline::compute_civilisation_with` since R2 T2-d);\n// this covers"),
   ("`compute_civilisation` itself, which is\n/// private to the cdylib crate (see the header).", "`compute_civilisation` itself (see the\n/// header)."))
ed(C + 'tests/civ_it/iterative_network.rs',
   ("//! `world_placements` mirrors `cartalith-godot`'s `compute_civilisation`\n//! auto-populate path up to the network call (that function is private to a\n//! cdylib and cannot be called from here), with",
    "//! `world_placements` mirrors `cartalith_civ::pipeline::compute_civilisation_with`'s\n//! auto-populate path up to the network call (that function hands out only the finished\n//! layer, and was private to a cdylib until R2 T2-d), with"),
   ("mirroring `cartalith-godot`'s\n/// `compute_civilisation` (the module doc says why it cannot be called\n/// directly).", "mirroring\n/// `compute_civilisation_with` (the module doc says why it is not called\n/// directly)."))
ed(C + 'tests/civ_it/landmark_timing.rs', ("/// `cartalith-godot/src/lib.rs` repeats on", "/// `cartalith_civ::pipeline` repeats on"), ("`landmark_geology_inputs()` in cartalith-godot/src/lib.rs\n", "`landmark_geology_inputs()` in `cartalith_civ::pipeline`\n"), ("`landmark_geology_inputs()` (cartalith-godot/src/lib.rs) redoes", "`landmark_geology_inputs()` (`cartalith_civ::pipeline`) redoes"))
ed(C + 'tests/no_platform_maths.rs', ("//! sites, roads, sea lanes, town plans) is assembled inside `cartalith-godot`, a library that only builds as a `cdylib` and\n//! cannot be linked into a test file; the world digests there are guarded by the text scan alone.",
   "//! sites, roads, sea lanes: `cartalith_civ::pipeline::compute_civilisation_with`, in this crate since R2 T2-d; and the town\n//! plans) is not run here; the world digests of `cartalith-godot` that hold it are guarded by the text scan alone."))
W = "`cartalith_civ::pipeline::compute_civilisation_with`"
ed(E + 'src/lib.rs',
   ("its one reader is\n/// `cartalith-godot`'s `compute_civilisation` — the civ layer is built above\n/// this crate (`ARCHITECTURE.md`: `cartalith-civ` is stateless, the\n/// orchestration lives in the Godot bridge), so there", "its one reader is\n/// " + W + " — the civ layer is built above\n/// this crate (`ARCHITECTURE.md`), so there"),
   ("called by\n    /// `cartalith-godot`'s `compute_civilisation` after", "called by\n    /// `cartalith_civ`'s `compute_civilisation_with` after"),
   ("In `cartalith-godot`'s `compute_civilisation`\n", "In `cartalith_civ`'s `compute_civilisation_with`\n"),
   ("Read once, by `cartalith-godot`'s `compute_civilisation`, when", "Read once, by `cartalith_civ`'s `compute_civilisation_with`, when"),
   ("roster (`cartalith-godot`'s `compute_civilisation`, `Fac", "roster (`cartalith_civ`'s `compute_civilisation_with`, `Fac"),
   ("Read by `cartalith-godot`'s\n    /// `compute_civilisation`, by no stage", "Read by `cartalith_civ`'s\n    /// `compute_civilisation_with`, by no stage"),
   ("(`cartalith-godot::\n    // compute_civilisation`, outside", "(`cartalith_civ::pipeline::\n    // compute_civilisation_with`, outside"),
   ("struct** -- `cartalith-godot`'s `civ_military_bridge.rs` reads it", "struct** -- `cartalith_civ`'s `pipeline::mil_world` reads it"),
   ("Read fresh by `civ_military_bridge.rs` at\n", "Read fresh by `cartalith_civ::pipeline::mil_world` at\n"))
ed(E + 'src/progress.rs', ("in `cartalith-godot::\n//!     compute_civilisation` (`build", "in `cartalith_civ::pipeline::\n//!     compute_civilisation_with` (`build"))
ed(E + 'src/staleness.rs', ("`compute_civilisation` lives in `cartalith-godot` (it builds\n///   Godot-facing types), so this crate cannot call it", "The civilisation pass lives in `cartalith-civ`, which builds\n///   on this crate, so this crate cannot call it"))
ed(E + 'src/params.rs', ("literals from `civ_military_bridge.rs`'s own\n", "literals from `cartalith_civ::pipeline::mil_world`'s own\n"), ("Read fresh by `civ_military_bridge.rs`'s garrison computation, never\n", "Read fresh by `mil_world`'s garrison computation, never\n"),
   ("// `civ_military_bridge.rs`'s garrison computation reads it fresh\n", "// `cartalith_civ::pipeline::mil_world`'s garrison computation reads it fresh\n"))
ed(G + 'src/lib.rs',
   ("/// Tests for [`province_cell_counts`], the Territory tab's per-province cell\n/// count, over plain integer grids.\n", ""),
   ("Runs with no Godot runtime, for the reason `civ_timeline_tests` above\n/// states: `CivData` carries no `godot` type, and neither does `StageGraph`.", "Runs with no Godot runtime:\n/// `CivData` carries no `godot` type, and neither does `StageGraph`."),
   ("Godot runtime (the same reason `civ_timeline_tests` keeps `CivData` free\n/// of `godot` types);", "Godot runtime (the same reason `CivData` is kept free\n/// of `godot` types);"),
   ("so the body may leave this crate (step T2-d) and the log call may not.", "so the body stands in `cartalith_civ::pipeline` (step T2-d) and the log call here."),
   ("(`civ_military_bridge::garrisons_for`)", "(`cartalith_civ::pipeline::mil_world::garrisons_for`)"),
   ("the PNG export and\n/// `compute_civilisation`.\n", "and the PNG export.\n"))
ed(G + 'src/city_state_bridge.rs', ("in `lib.rs::compute_civilisation`)", "in `cartalith_civ::pipeline::compute_civilisation_with`)"))
ed(G + 'src/civ_trade_bridge.rs', ("//! `compute_civilisation` (`lib.rs:818`) computes", "//! `cartalith_civ::pipeline::compute_civilisation_with` computes"), ("/// calls `compute_civilisation` (`lib.rs:818`) makes", "/// calls `compute_civilisation_with` makes"),
   ("`landmark_geology_inputs` (`lib.rs`) and\n        // `compute_civilisation` both", "`landmark_geology_inputs` and\n        // `compute_civilisation_with` (`cartalith_civ::pipeline`) both"), ("route `civ_military_bridge.rs:396` already uses", "route `cartalith_civ::pipeline::mil_world` already uses"), ("the same reuse `civ_military_bridge.rs`'s manpower pass", "the same reuse `cartalith_civ::pipeline::mil_world`'s manpower pass"))
ed(G + 'src/world_digest.rs', ("cannot link it, and `CivData`, `KeptCiv`, `compute_civilisation`, `civ_merge`\n//! and `civ_from_project` are private to this crate.", "cannot link it, and `compute_civilisation` and\n//! `civ_from_project` are private to this crate."))
ed(G + 'src/seam_wiring_civ_tests.rs', ("could not hold** (R1.5, Ruling LC item 32): the slope of the village\n//! tracks, the Fjord layer, and the ocean distance in placement. Each could be switched off alone and every test stayed\n//! green (`docs/evidence/refactor-r1.5-seammaths-verify-2026-12-22/README.md`, section 10).\n",
   "could not hold** (R1.5, Ruling LC item 32): here the Fjord layer. The slope\n//! of the village tracks and the ocean distance in placement are `cartalith_civ`'s `pipeline/pass_tests.rs`. Each could be switched off\n//! alone and every test stayed green (`docs/evidence/refactor-r1.5-seammaths-verify-2026-12-22/README.md`, section 10).\n"))
ed(G + 'src/regen_keep_tests.rs', ("and of the two passes of this crate that `cartalith_civ::regen_keep`'s rules are called from\n//! (`civ_merge`, `civ_clear_places_state`), on small", "and of `civ_clear_places_state`, the pass of this crate that `cartalith_civ::regen_keep`'s rules are\n//! called from, on small"))
ed(G + 'tests/params_mapping.rs', ("// `crater_keep_out_tests` the other.", "// `cartalith_civ`'s `crater_keep_out_tests` the other."), ("-- `civ_military_bridge.rs`'s garrison computation\n", "-- `cartalith_civ::pipeline::mil_world`'s garrison computation\n"), ("// `civ_military_bridge.rs`'s garrison computation reads it fresh", "// `cartalith_civ::pipeline::mil_world`'s garrison computation reads it fresh"))
ed(G + 'tests/planner_audit_journey.rs', ("/// (`cartalith-godot/src/lib.rs`) builds them", "/// (`cartalith_civ::pipeline`) builds them"))
R = pathlib.Path(os.environ['TREE'] + '/cartalith-native/godot-project')
ed('shell/workspaces/civilization_workspace.gd', ("(`garrisons_for` in `civ_military_bridge.rs`:", "(`garrisons_for` in `cartalith-civ`'s `mil_world.rs`:"))
ed('_mm8garrison_probe.gd', ("(`garrison_is_capital`, `civ_military_bridge.rs`)", "(`garrison_is_capital`, `mil_world.rs`)"))

//! **The stage graph** (`REFACTOR_PLAN.md` T8-c; `CAUSAL_ORDER_DESIGN.md` §4.4 and §4.5; owner Ruling LC items 10 and 12).
//!
//! `stage_graph.txt` lists every generation stage in order with what it reads and writes, and which stale values
//! generation is allowed to carry. This file reads the same facts off the source and off the recorded traces, and fails
//! when they differ, so a moved stage, a new read or a new write has to appear in the text file, where a reviewer sees it.
//!
//! - **Order, reads and writes** come from the source: the calls in the drivers (`generate_terrain_inner`,
//!   `tectonic_substrate`, `tails.rs`, `light_block`), each argument by its name, `&` a read and `&mut` a rewrite.
//!   The compiler holds a safe function to its signature, and the scan holds a driver to calls it can read: every statement of
//!   a driver is a stage, a trace row, a progress mark, a named gate ([`GATES`]) or one of the plain statements the text file
//!   lists by hand ([`the_drivers_do_nothing_else`]), a call of a sub-driver among them. A stage's argument is a name and no
//!   expression ([`products`]). Any other statement or argument fails, and regenerating the file does not help. A progress mark that
//!   moves shows in the generated part.
//! - **The runtime order and the measured writes** come from `fixtures/stage_reference.txt`, `stage_reference_causal.txt` and `stage_reference_app.txt`, the traces of 19, 8 and
//!   9 worlds, which `stage_reference.rs` compares with the running code. With the `stage-trace` feature this file runs three worlds itself.
//! - **Two things are per order**: the tail driver ([`ORDERS`]) and so each graph, and the lines of the allow-list and the order
//!   rules, which name the order they speak of or `both`.
//! - **Stale values** are computed (see [`stale`]) and must equal the hand-written allow-list exactly: a new one fails, and so
//!   does an allowance nothing needs any more.
//! - **Order rules** are written by hand with their reasons (`FR1.md` section 5.6): the graph and the traces are regenerated
//!   whenever a stage is moved on purpose, and neither knows why an order is right. The rules do.
//!
//! What it cannot see: a switch a stage reads from `p`, and a value it works out from its inputs inside its body; whether a pass
//! that is declared to write a field did so (the traces show that per world). And what it only shows, without failing once the
//! file is regenerated: one more reader of a value that is already allowed to be stale. Read the file's diff for that.
//!
//! `STAGE_GRAPH_WRITE=1 cargo test -p cartalith-engine --test stage_graph` rewrites the generated parts of the file and never
//! the allow-list or the order rules. Review the diff: it is the point of the file.

use cartalith_engine::staleness::{pipeline_stage_graph, PipelineStage};
use std::collections::{BTreeMap, BTreeSet};

/// This crate, for its sources and the two text files.
const ROOT: &str = env!("CARGO_MANIFEST_DIR");
/// How each generated part of `stage_graph.txt` starts, before its order's name. The text above the first is written by hand.
const BEGIN: &str = "# BEGIN GENERATED";

/// The orders the tail can run in, as `(name, its driver in tails.rs)`: one generated part each, and one check each of the
/// allow-list and the order rules.
const ORDERS: [(&str, &str); 2] = [("reference", "tail_reference"), ("causal", "tail_causal")];

/// How many order rules speak of each order, so that none is lost or added unseen. A step that writes a rule changes its number.
const RULES: [(&str, usize); 2] = [("reference", 50), ("causal", 87)];

/// The R1.5 steps (`REFACTOR_PLAN.md` §3.4) still to land, which an allowance may name as the one that ends it. A step takes its
/// own id out in the commit that lands it, and every allowance that names it. C-1 landed as `e804693d2`, C-2 with the
/// causal tail, C-8 on 2026-12-23 (both its switches on), C-4 with the commit that switched `relief_reads_rock` on (2026-12-26),
/// C-7 with the one that switched `volc.young_after_ice` on. None is left, so an allowance may only say `stays`.
const OPEN_STEPS: [&str; 0] = [];

/// The modules of `src/stages/` that hold stages.
const MODULES: [&str; 6] = ["relief", "substrate", "surface", "carve", "passes", "late"];

/// The driver's calls that are not in `src/stages/` but make something a stage reads, with the row name each gets here.
/// They print no trace row of their own under that name.
const HELPERS: [(&str, &str); 10] = [
    ("world_structure_derived", "S1 derived counts"),
    ("rock_context", "S14 rock gate"),
    ("climate_params_for", "S17 climate parameters"),
    ("weather_params_for", "S17 weather parameters"),
    // OG-11c: prints no row, so that the recorded traces stand while its rule is off.
    ("open_sea", "S21b open sea"),
    // C-7: as the open sea. The recorded worlds run on `WorldParams::defaults`, where `volc.young_after_ice` is off.
    // C-11, C-13: likewise, `volc.height_limit` and `sea_floor_earth` are off there.
    ("frame_as_drawn", "S6b frame"),
    ("land_before_ceiling", "K9 land before the ceiling"),
    ("ground_under_young", "K10 ground under young"),
    ("young_cones_off", "K7 young cones off"),
    ("young_cones_on", "K8 young cones on"),
];

/// Names in the drivers that stand for other products: a borrow of one, a flag read off one, or a bundle.
const ALIASES: [(&str, &[&str]); 17] = [
    ("warp_x", &["warp"]),
    ("warp_y", &["warp"]),
    ("world_structure_arg", &["continental_field"]),
    ("window_cf", &["continental_field"]),
    ("belt_frame", &["window_frame"]),
    ("belt_rock", &["stamps", "window_frame"]),
    ("window", &["window_crust"]),
    ("stress_field", &["stress"]),
    // RX-05: the stream power's uplift source, S4e's stress or (belt_causal, belt drawn, `stream.uplift` not 0) the belt's envelope.
    ("uplift_field", &["stress", "uplift_env"]),
    ("gpu_device", &["gpu_set"]),
    // `HeightFormula`, which borrows the fields S4a to S4i made.
    ("height", &["base_field", "stress", "flexure_field", "heterogeneity_field", "age_field", "warp"]),
    // `SeaSolver::causal_sea`, handed to the tail by itself.
    ("causal_sea", &["sea"]),
    // The field as S19 found it (`light_block`'s copy). Never stale: the stages that read it want the old surface.
    ("pre", &[]),
    // The field as the river carve found it (`tail_causal`'s copy for K5), and as the domes and maars found it (for K3). As `pre`.
    ("uncut", &[]),
    ("ground", &[]),
    // The river cells, read off the network.
    ("chan", &["river"]),
    // The driver's own argument beside `p`: the map's real width.
    ("window_km", &[]),
];

/// **Placement** (`stages::Here`): `(driver, stage, the value it passes)`, every one there is. The reference's order runs these
/// at one place on some worlds and at another on the rest; the driver says which, never the stage. One more or less fails
/// ([`the_placements_are_the_listed_ones`]). Here too, which rule a stage follows (`stages::Causal`) where the orders have one each.
const PLACED: [(&str, &str, &str); 9] = [
    ("generate_terrain_inner", "precarve_discharge", "!p.carve_rivers || force_precarve_flow"),
    ("tail_reference", "rock_glacial", "s.rock.on"),
    ("tail_reference", "glacial_pass", "!(s.rock.on && p.carve_rivers)"),
    ("tail_reference", "coastal_pass", "!p.carve_rivers"),
    // One place for the ice on every world, and the coastal pass needs none: S19f serves every world.
    ("tail_causal", "glacial_pass", "true"),
    // LC-31: how a river's bed falls, and whether the breach opens valleys that step over a corner.
    ("tail_reference", "late_belt_breach", "false"),
    ("tail_reference", "river_carve", "false"),
    ("tail_causal", "late_belt_breach", "true"),
    ("tail_causal", "river_carve", "true"),
];

/// **The stages of the reference's tail that the causal one does without**, each with the causal stage that does its work.
const REPLACED_IN_CAUSAL: [(&str, &str); 4] = [
    ("S19e rock glacial", "S20b glacial"),
    ("S20c coastal", "S19f coastal"),
    ("S19h refresh", "K1 climate on eroded"),
    ("S20i refresh", "K6 closing refresh"),
];

/// The one line that reads `WorldParams::causal_tail` ([`the_tail_switch_is_read_once`]).
const DISPATCH: &str = "let tail = if p.causal_tail { tails::tail_causal } else { tails::tail_reference };";

/// The lines of the parameter table (`src/params.rs`) that name `causal_tail`, in their order: the app's default, the list of hidden
/// keys, the row, its (empty) reference path and the list of the refactor's fixes ([`the_tail_switch_is_read_once`]).
const TABLE_LINES: [&str; 6] = [
    "p.causal_tail = true;",
    "pub const NOT_OFFERED",
    "ParamSpec { key: \"gen.causal_tail\", group: \"world\", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,",
    "get_fn: |p| Value::Bool(p.causal_tail), set_fn: |p, v| p.causal_tail = v != 0.0 },",
    "(\"gen.causal_tail\", \"\"),",
    "pub const R15_FIXES",
];

/// The conditions a driver may put a stage call under: these and no other, so that a driver stays a list. A stage tests its own
/// toggle; a process with two places takes a [`PLACED`] value. Any other `if`, loop, `match` or closure is read as one plain
/// statement, so the stages in it vanish from the graph and the statement is on nobody's list.
const GATES: [&str; 1] = ["p.carve_rivers"];

/// The drivers another driver calls, with their files; the tail drivers beside these ([`ORDERS`]).
const SUB_DRIVERS: [(&str, &str); 2] = [("tectonic_substrate", "lib"), ("light_block", "carve")];

/// The stages that **replace** what they take by `&mut`: the only writes that end a stale value, as `(stage, its toggle, what it
/// replaces)`. A stage with a toggle counts as run, like every stage here; on a world with it off, the value it would have
/// ended stands. The passes that refresh the climate inside an optional loop are not here, because on most worlds they do
/// not run. [`replacing_stages_replace`] holds each to its body.
const REPLACES: [(&str, Option<&str>, [&str; 3]); 4] = [
    ("climate_on_eroded", None, ["temperature", "rainfall", "flow_discharge"]),
    ("closing_refresh", None, ["temperature", "rainfall", "flow_discharge"]),
    ("postcarve_refresh", None, ["flow_discharge", "temperature", "rainfall"]),
    ("passes_refresh", Some("p.passes.any()"), ["temperature", "rainfall", "flow_discharge"]),
];

/// Of [`REPLACES`], what a stage reads before it replaces it: S19h weights its discharge by the first climate's rain, the
/// reference's order, and only then simulates the new rain. `(stage, what it reads, the one product that depends on it)`.
const READS_OLD: [(&str, &str, &str); 1] = [("postcarve_refresh", "rainfall", "flow_discharge")];

/// A stage function as written: its parameters as `(name, type)`, and its body without comments.
struct Fun {
    params: Vec<(String, String)>,
    body: String,
}

/// One row of the graph.
#[derive(Clone, Debug, Default)]
struct Stage {
    /// The trace row's name (`S19a light stream power`), or a helper's.
    id: String,
    /// The function.
    func: String,
    /// Whether the row is printed by the running program under `id`.
    traced: bool,
    /// The gate its driver puts it under ([`GATES`]); `""` for none.
    scope: String,
    /// Products read and not written, and those of [`READS_OLD`].
    reads: BTreeSet<String>,
    /// Of `reads`, those taken by value: this stage is their last reader.
    takes: BTreeSet<String>,
    /// Products changed in place.
    rewrites: BTreeSet<String>,
    /// Products recomputed whole ([`REPLACES`]).
    replaces: BTreeSet<String>,
    /// Products this stage is the first to make.
    makes: BTreeSet<String>,
}

impl Stage {
    /// Every product this stage leaves changed.
    fn writes(&self) -> BTreeSet<String> {
        [&self.rewrites, &self.replaces, &self.makes].into_iter().flatten().cloned().collect()
    }
}

/// The whole graph: the stages in order, every printed trace row in order with its gate, the products `WorldState` keeps,
/// every placement a driver passes ([`PLACED`]), and every statement of a driver that is none of these, as `(driver, text)`.
#[derive(Default)]
struct Graph {
    stages: Vec<Stage>,
    rows: Vec<(String, String)>,
    /// The progress marks, as `(mark, its gate, how many rows of `rows` print before it)`.
    marks: Vec<(String, String, usize)>,
    kept: BTreeSet<String>,
    placed: BTreeSet<(String, String, String)>,
    plain: Vec<(String, String)>,
}

/// Whether `c` can be part of an identifier.
fn ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// A source file with its `//` comments blanked. No string in these files holds `//`, which [`source`] checks is still
/// true of the drivers' own text by finding every function it needs.
fn source(rel: &str) -> String {
    let t = std::fs::read_to_string(format!("{ROOT}/src/{rel}")).expect("a source file of this crate");
    t.lines().map(|l| l.split("//").next().unwrap_or("")).collect::<Vec<_>>().join("\n")
}

/// The index just past the bracket that closes the one at `open`.
fn close(t: &str, open: usize) -> usize {
    let mut depth = 0i32;
    for (i, c) in t[open..].char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return open + i + 1;
        }
    }
    panic!("an unclosed bracket at {open}: {}", &t[open..(open + 60).min(t.len())]);
}

/// `t` split at its top-level commas, trimmed, empties dropped.
fn commas(t: &str) -> Vec<String> {
    let (mut depth, mut out, mut cur) = (0i32, Vec::new(), String::new());
    for c in t.chars() {
        match c {
            '(' | '[' | '{' | '<' => depth += 1,
            ')' | ']' | '}' | '>' => depth -= 1,
            _ => {}
        }
        if c == ',' && depth == 0 {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    out.push(cur);
    out.iter().map(|s| s.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|s| !s.is_empty()).collect()
}

/// The function `name` of the comment-free source `t`, with or without lifetime parameters, or `None`.
fn function(t: &str, name: &str) -> Option<Fun> {
    let at = t.find(&format!("fn {name}(")).or_else(|| t.find(&format!("fn {name}<")))?;
    let open = at + t[at..].find('(')?;
    let end = close(t, open);
    let params = commas(&t[open + 1..end - 1])
        .iter()
        .map(|p| p.split_once(": ").expect("name: type"))
        .map(|(n, ty)| (n.trim_start_matches("mut ").to_string(), ty.to_string()))
        .collect();
    let brace = end + t[end..].find('{').expect("a body");
    Some(Fun { params, body: t[brace..close(t, brace)].to_string() })
}

/// The products an argument names: its first identifier after the borrow and the `st.`/`s.` prefixes, through [`ALIASES`].
/// Empty for `p`, literals and `None`. Panics on an argument that is more than a path (`a.b.c`), a borrow of one, or one of four plain
/// views of it: a reborrow (`&*x`) would read as nothing at all, and work done inside an argument
/// (`s.sea_level + f64::from(st.rainfall[0])`) would read as its first name.
fn products(arg: &str) -> Vec<String> {
    let a = arg.trim_start_matches("&mut ").trim_start_matches('&');
    let view = [".as_ref()", ".as_deref()", ".as_mut()", ".is_some()"].iter().find_map(|v| a.strip_suffix(v));
    let path = view.unwrap_or(a);
    let whole = path.split('.').all(|n| !n.is_empty() && n.chars().all(ident));
    assert!(whole, "`{arg}` is more than the name of what it hands over: do the work in a stage");
    let a = path.strip_prefix("st.").or_else(|| path.strip_prefix("s.")).unwrap_or(path);
    let name: String = a.chars().take_while(|&c| ident(c)).collect();
    if matches!(name.as_str(), "p" | "None") || name.starts_with(|c: char| c.is_numeric()) {
        return Vec::new();
    }
    match ALIASES.iter().find(|(n, _)| *n == name) {
        Some((_, to)) => to.iter().map(|s| (*s).to_string()).collect(),
        None => vec![name],
    }
}

/// The names a `let` pattern binds. Type names and paths in it are not among them.
fn bound(pattern: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = pattern;
    while let Some(i) = rest.find(ident) {
        let word: String = rest[i..].chars().take_while(|&c| ident(c)).collect();
        rest = &rest[i + word.len()..];
        if word.starts_with(|c: char| c.is_lowercase()) && word != "mut" && !rest.starts_with("::") {
            out.push(word);
        }
    }
    out
}

/// `t` on one line, its white space single.
fn flat(t: &str) -> String {
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The statements of `block` (a function's or a gate's text without its own braces), each on one line. A block expression
/// (`if`, a loop) ends at its brace unless an `else` follows; the block's last expression is a statement too.
fn statements(block: &str) -> Vec<String> {
    let (mut depth, mut from, mut out) = (0i32, 0, Vec::new());
    for (i, c) in block.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        let first = block[from..].trim_start();
        let is_block = ["if ", "for ", "while ", "loop ", "match ", "unsafe ", "{"].iter().any(|k| first.starts_with(k));
        let ends = c == ';' || c == '}' && is_block && !block[i + 1..].trim_start().starts_with("else");
        if depth == 0 && ends {
            out.push(flat(&block[from..=i]));
            from = i + 1;
        }
    }
    out.push(flat(&block[from..]));
    out.retain(|s| !s.is_empty());
    out
}

/// A statement that is one call and nothing else, `[let pattern =] path(arguments);`, as `(pattern, path, arguments)`.
fn call(statement: &str) -> Option<(&str, &str, Vec<String>)> {
    let s = statement.trim_end_matches(';').trim_end();
    let (pattern, s) = match s.strip_prefix("let ") {
        Some(l) => l.split_once(" = ")?,
        None => ("", s),
    };
    let open = s.find('(')?;
    let path = &s[..open];
    let whole = !path.is_empty() && path.chars().all(|c| ident(c) || c == ':') && close(s, open) == s.len();
    whole.then(|| (pattern, path, commas(&s[open + 1..s.len() - 1])))
}

/// The name of the first trace row printed in `body`.
fn row(body: &str) -> Option<String> {
    let at = body.find("stage_trace!(")?;
    body[at..].split('"').nth(3).map(str::to_string)
}

/// The progress mark the statement `s` sets, as written after `crate::progress::`, or `None`. A mark touches a counter and nothing of
/// the world, but where it stands is what the user sees run.
fn mark(s: &str) -> Option<String> {
    let m = s.strip_prefix("crate::progress::")?.strip_suffix(';')?;
    call(s).map(|_| m.replace("crate::progress::", ""))
}

/// Reads the graph of the order whose tail driver is `tail` off the source.
fn scan(tail: &str) -> Graph {
    let mut texts: BTreeMap<&str, String> = MODULES.iter().map(|m| (*m, source(&format!("stages/{m}.rs")))).collect();
    texts.insert("lib", source("lib.rs"));
    texts.insert("tails", source("tails.rs"));
    let mut g = Graph::default();
    let end = Walk { texts: &texts, tail }.driver("lib", "generate_terrain_inner", "", &mut g);

    // What the world keeps: the names the driver still uses after its last stage. The device handle is read there for its
    // usage, and nobody keeps it.
    let words: BTreeSet<&str> = end.split(|c| !ident(c)).filter(|w| *w != "gpu_set").collect();
    for s in &g.stages {
        g.kept.extend(s.writes().into_iter().filter(|w| words.contains(w.as_str())));
    }
    g
}

/// What every step of a scan reads: the sources by module, and the tail driver of the order scanned.
struct Walk<'a> {
    texts: &'a BTreeMap<&'a str, String>,
    tail: &'a str,
}

impl Walk<'_> {
    /// Adds the driver `name` of file `file`, run under the gate `scope`, to `g`, and returns the text after its last stage.
    fn driver(&self, file: &str, name: &str, scope: &str, g: &mut Graph) -> String {
        let body = function(&self.texts[file], name).unwrap_or_else(|| panic!("no driver {name}")).body;
        self.block(&body[1..body.len() - 1], file, name, scope, g)
    }

    /// Adds the statements of one block of the driver `name` to `g`, in order, going into the drivers it calls and into its
    /// gates. Every statement ends up as a stage, a trace row, a gate, a progress mark, or in [`Graph::plain`], where a sub-driver's
    /// call goes too, its arguments with it. A gate followed by anything but one plain `else {` panics.
    fn block(&self, block: &str, file: &str, name: &str, scope: &str, g: &mut Graph) -> String {
        let mut end = String::new();
        for s in statements(block) {
            if s.starts_with("cartalith_terrain::stage_trace!(") {
                g.rows.push((row(&s).expect("a row name"), String::new()));
            } else if let Some(gate) = GATES.iter().find(|x| s.starts_with(&format!("if {x} {{"))) {
                assert!(scope.is_empty(), "{name}: `{gate}` inside another gate");
                let open = s.find('{').expect("the gate's block");
                let shut = close(&s, open);
                self.block(&s[open + 1..shut - 1], file, name, gate, g);
                // What runs with the gate shut may not be a stage: the graph has one list, not two.
                let rest = s[shut..].trim();
                let other = rest.strip_prefix("else {").and_then(|o| o.strip_suffix('}'));
                assert!(rest.is_empty() || other.is_some(), "{name}: `{gate}` goes on with `{rest}`, which the graph cannot show");
                for o in statements(other.unwrap_or("")) {
                    match mark(&o) {
                        Some(m) => g.marks.push((m, format!("without {gate}"), g.rows.len())),
                        None => g.plain.push((name.to_string(), format!("else {o}"))),
                    }
                }
                end.clear();
                continue;
            } else if let Some(m) = mark(&s) {
                g.marks.push((m, scope.to_string(), g.rows.len()));
            } else if self.sub_driver(&s, scope, g) {
                g.plain.push((name.to_string(), s));
                end.clear();
                continue;
            } else if self.stage(&s, file, name, scope, g) {
                end.clear();
                continue;
            } else {
                g.plain.push((name.to_string(), s.clone()));
            }
            end += &s;
            end.push('\n');
        }
        end
    }

    /// Adds the driver the statement `s` calls to `g`, or says that it calls none. `tail` is the name the driver chosen by
    /// [`DISPATCH`] goes by.
    fn sub_driver(&self, s: &str, scope: &str, g: &mut Graph) -> bool {
        let Some((_, path, _)) = call(s) else { return false };
        let func = path.rsplit("::").next().unwrap_or("");
        let func = if path == "tail" { self.tail } else { func };
        let home = if func == self.tail { Some("tails") } else { SUB_DRIVERS.iter().find(|(d, _)| *d == func).map(|(_, f)| *f) };
        let Some(home) = home else { return false };
        self.driver(home, func, scope, g);
        true
    }

    /// Adds the stage the statement `s` calls to `g`, or says that it calls none this scan knows: a function of a module of
    /// [`MODULES`] that prints a trace row and does not take the whole state, or one of [`HELPERS`].
    fn stage(&self, s: &str, file: &str, name: &str, scope: &str, g: &mut Graph) -> bool {
        let Some((pattern, path, args)) = call(s) else { return false };
        let (module, func) = path.rsplit_once("::").unwrap_or(("", path));
        let helper = HELPERS.iter().find(|(h, _)| *h == func);
        // A stage is named with its module, and bare inside its own module's sub-driver.
        let home = if module.is_empty() && MODULES.contains(&file) { file } else { module };
        let home = if helper.is_some() && !MODULES.contains(&home) { "lib" } else { home };
        if !MODULES.contains(&home) && helper.is_none() {
            return false;
        }
        let Some(fun) = function(&self.texts[home], func) else { return false };
        if fun.params.iter().any(|(_, ty)| ty.contains("GenState")) {
            return false;
        }
        let mut s = Stage { func: func.to_string(), scope: scope.to_string(), ..Stage::default() };
        match (row(&fun.body), helper) {
            (Some(r), _) => {
                g.rows.push((r.clone(), scope.to_string()));
                (s.id, s.traced) = (r, true);
            }
            (None, Some((_, id))) => s.id = (*id).to_string(),
            (None, None) => return false,
        }
        let replaced = REPLACES.iter().find(|(f, ..)| *f == func).map(|(.., r)| r);
        let made = |g: &Graph, p: &String| g.stages.iter().any(|q| q.writes().contains(p));
        assert_eq!(args.len(), fun.params.len(), "{func}: arguments against parameters");
        for (arg, (_, ty)) in args.iter().zip(&fun.params) {
            if ty == "Here" || ty == "Causal" {
                let value = arg.strip_prefix(ty.as_str()).and_then(|v| v.strip_prefix('(')?.strip_suffix(')'));
                let value = value.unwrap_or_else(|| panic!("{name}: write {func}'s placement or rule at the call, not `{arg}`"));
                g.placed.insert((name.to_string(), func.to_string(), value.to_string()));
                continue;
            }
            // A write into a temporary is a write dropped (`&mut st.field.clone()`).
            assert!(!arg.starts_with("&mut ") || !arg.contains('('), "{func}: `{arg}` writes into a temporary");
            for p in products(arg) {
                let rewritten = arg.starts_with("&mut ") || ty.contains("&mut ");
                if rewritten && replaced.is_some_and(|r| r.contains(&p.as_str())) {
                    s.replaces.insert(p);
                } else if rewritten && made(g, &p) {
                    s.rewrites.insert(p);
                } else if rewritten {
                    s.makes.insert(p);
                } else {
                    let scalar = matches!(ty.as_str(), "f64" | "f32" | "i32" | "usize" | "bool" | "Option<f64>" | "Option<PlanetFrame>");
                    // A flag read off a product (`x.is_some()`) does not consume it.
                    if !ty.contains('&') && !scalar && !arg.starts_with('&') {
                        s.takes.insert(p.clone());
                    }
                    s.reads.insert(p);
                }
            }
        }
        for p in bound(pattern) {
            s.makes.extend(products(&p));
        }
        for w in s.writes() {
            s.reads.remove(&w);
        }
        s.reads.extend(READS_OLD.iter().filter(|(f, ..)| *f == func).map(|(_, r, _)| (*r).to_string()));
        for r in &s.reads {
            assert!(made(g, r), "{} ({func}) reads `{r}`, which no earlier stage makes", s.id);
        }
        g.stages.push(s);
        true
    }
}

/// The coarse node of [`pipeline_stage_graph`] a product belongs to.
fn node(product: &str) -> PipelineStage {
    match product {
        "routing" | "flow_area" | "flow_discharge" | "traced" | "river" => PipelineStage::Hydrology,
        "temperature" | "rainfall" | "climate_params" | "weather_params" => PipelineStage::Climate,
        _ => PipelineStage::Height,
    }
}

/// The step ids of the stages at `at`, short (`S19g1`), without repeats.
fn ids(g: &Graph, at: &[usize]) -> String {
    let mut v: Vec<&str> = at.iter().map(|&i| g.stages[i].id.split(' ').next().unwrap_or("")).collect();
    v.dedup();
    v.join(" ")
}

/// What the product `p`, written by stage `i`, was computed from, as `(input, the stage that read it)`: what `i` reads, what it
/// changes in the same go when `p` is new, and, for a product it takes by value, what that one was computed from.
///
/// Products a stage rewrites together are not inputs of each other: they moved together.
fn inputs(g: &Graph, i: usize, p: &str) -> BTreeSet<(String, usize)> {
    let s = &g.stages[i];
    let elsewhere = |f: &str| READS_OLD.iter().any(|&(func, old, to)| func == s.func && old == f && to != p);
    let mut out: BTreeSet<(String, usize)> = s.reads.iter().filter(|f| !elsewhere(f)).map(|f| (f.clone(), i)).collect();
    if s.makes.contains(p) {
        out.extend(s.rewrites.iter().map(|f| (f.clone(), i)));
    }
    for taken in &s.takes {
        for k in (0..i).filter(|&k| g.stages[k].writes().contains(taken)) {
            out.extend(inputs(g, k, taken));
        }
    }
    out
}

/// Where each stale value was computed and where its input changed after that, by `(product, input)`.
type Stale = BTreeMap<(String, String), (Vec<usize>, Vec<usize>)>;

/// **The stale values**: every `(product, input)` where a product was computed from an input, a later stage changed the input,
/// and the old product was used after that, by a later stage or by being kept in the world. Every stage counts as run.
///
/// Two rules keep the list about caches and not about history. The height field is the land itself: that S8 raised it before
/// S19 cut it is the model, so `field` counts as stale only against an input that is later **replaced** whole (the climate),
/// because then it was shaped by a provisional value. And a value replaced whole starts afresh.
fn stale(g: &Graph) -> Stale {
    let n = g.stages.len();
    let mut out = Stale::new();
    for (i, s) in g.stages.iter().enumerate() {
        for p in s.writes() {
            let end = (i + 1..n).find(|&k| g.stages[k].replaces.contains(&p));
            for (f, at) in inputs(g, i, &p).into_iter().filter(|(f, _)| *f != p) {
                // A stage that reads an input and then replaces it (S19h's rain) leaves its other products on the old one.
                let moved: Vec<usize> = (at..end.unwrap_or(n))
                    .filter(|&j| j > at && j != i || j == i && s.reads.contains(&f))
                    .filter(|&j| g.stages[j].replaces.contains(&f) || (p != "field" && g.stages[j].rewrites.contains(&f)))
                    .collect();
                let Some(&first) = moved.first() else { continue };
                let used = (first.max(i) + 1..end.unwrap_or(n)).any(|k| g.stages[k].reads.contains(&p) || g.stages[k].rewrites.contains(&p))
                    || (end.is_none() && g.kept.contains(&p));
                if used {
                    let e = out.entry((p.clone(), f)).or_default();
                    e.0.push(at);
                    e.1.extend(moved);
                }
            }
        }
    }
    for (at, moved) in out.values_mut() {
        for v in [at, moved] {
            v.sort_unstable();
            v.dedup();
        }
    }
    out
}

/// The generated part of `stage_graph.txt` for one order, between its [`BEGIN`] and `END` lines.
fn render(g: &Graph) -> String {
    let list = |v: &BTreeSet<String>, mark: &BTreeSet<String>| {
        let v: Vec<String> = v.iter().map(|x| if mark.contains(x) { format!("{x}*") } else { x.clone() }).collect();
        if v.is_empty() { "-".to_string() } else { v.join(", ") }
    };
    let none = BTreeSet::new();
    let mut o = String::from("\nSTAGES, in the order they run\n");
    let mut scope = "";
    for s in &g.stages {
        if s.scope != scope {
            scope = &s.scope;
            o += &match scope {
                "" => "  -- every world --\n".to_string(),
                gate => format!("  -- only with {gate} --\n"),
            };
        }
        o += &format!("{} [{}]\n    reads    {}\n", s.id, s.func, list(&s.reads, &s.takes));
        for (k, v) in [("makes   ", &s.makes), ("rewrites", &s.rewrites), ("replaces", &s.replaces)] {
            if !v.is_empty() {
                o += &format!("    {k} {}\n", list(v, &none));
            }
        }
    }
    o += &format!("\nKEPT in WorldState\n    {}\n", list(&g.kept, &none));

    o += "\nTRACE ROWS, in the order they print, and the progress marks between them\n";
    let under = |scope: &str| if scope.is_empty() { String::new() } else { format!("  ({scope})") };
    for at in 0..=g.rows.len() {
        for (m, scope, _) in g.marks.iter().filter(|m| m.2 == at) {
            o += &format!("    -- {m}{}\n", under(scope));
        }
        if let Some((r, scope)) = g.rows.get(at) {
            o += &format!("    {r}{}\n", under(scope));
        }
    }

    // The coarse graph: which of its nodes feeds which, stage by stage.
    let coarse = pipeline_stage_graph(1);
    let mut pairs: BTreeMap<(u32, u32), Vec<usize>> = BTreeMap::new();
    for (i, s) in g.stages.iter().enumerate() {
        for p in s.writes() {
            for f in s.reads.iter().chain(&s.rewrites) {
                if node(f) != node(&p) {
                    pairs.entry((node(f) as u32, node(&p) as u32)).or_default().push(i);
                }
            }
        }
    }
    o += "\nCOARSE GRAPH (staleness::pipeline_stage_graph), and the stages behind each edge\n";
    for ((f, p), at) in &pairs {
        let name = |x: u32| PipelineStage::ALL[x as usize].name();
        let known = coarse.upstream(PipelineStage::ALL[*p as usize].id()).contains(&PipelineStage::ALL[*f as usize].id());
        o += &format!("    {} -> {} ({}): {}\n", name(*f), name(*p), if known { "an edge of it" } else { "generation only" }, ids(g, at));
    }

    o += "\nSTALE VALUES as computed: product <- input | computed at | input changed at\n";
    for ((p, f), (at, moved)) in stale(g) {
        o += &format!("    {p} <- {f} | {} | {}\n", ids(g, &at), ids(g, &moved));
    }
    o
}

/// `stage_graph.txt`, with line ends as `\n`.
fn file() -> String {
    std::fs::read_to_string(format!("{ROOT}/tests/stage_graph.txt")).expect("tests/stage_graph.txt").replace("\r\n", "\n")
}

/// Whether a hand-written line whose order column says `column` speaks of `order`. Panics on a name that is no order.
fn speaks_of(column: &str, order: &str, line: &str) -> bool {
    assert!(column == "both" || ORDERS.iter().any(|(o, _)| *o == column), "`{column}` is no order: {line}");
    column == "both" || column == order
}

/// The allow-list's entries for `order`: `(product, input)`, the R1.5 step that ends it (`stays` for none), the reason.
fn allowed(text: &str, order: &str) -> Vec<(String, String, String, String)> {
    let part = text.split("\nALLOWED STALE VALUES").nth(1).expect("the allow-list").split(BEGIN).next().unwrap_or("");
    part.lines()
        .filter(|l| l.starts_with("    ") && l.contains(" <- "))
        .filter_map(|l| {
            let c: Vec<&str> = l.split('|').map(str::trim).collect();
            let [edge, column, step, reason] = c[..] else { panic!("an allowance is `product <- input | order | step | reason`: {l}") };
            let (p, f) = edge.split_once(" <- ").expect("product <- input");
            // The reference order never changes, so no step can end what it carries.
            let known = step == "stays" || OPEN_STEPS.contains(&step) && column == "causal";
            assert!(known, "`{step}` is neither `stays` nor an open R1.5 step of the causal order: {l}");
            assert!(reason.len() > 10, "no reason: {l}");
            speaks_of(column, order, l).then(|| (p.to_string(), f.to_string(), step.to_string(), reason.to_string()))
        })
        .collect()
}

/// Protects the order of the stages and what each reads and writes (I-9 of `CAUSAL_ORDER_DESIGN.md` §4.4: the stage list is
/// R0's until a switch says otherwise). MUTATION: swap two stage calls in a driver, or hand a stage one more field; red.
#[test]
fn the_graph_file_matches_the_source() {
    let text = file();
    let head = text.split(BEGIN).next().expect("a header");
    let part = |(order, tail): (&str, &str)| {
        format!("{BEGIN} {order} (STAGE_GRAPH_WRITE=1 rewrites this part)\n{}\n# END GENERATED {order}\n", render(&scan(tail)))
    };
    let now = format!("{head}{}", ORDERS.map(part).join("\n"));
    if std::env::var_os("STAGE_GRAPH_WRITE").is_some() {
        std::fs::write(format!("{ROOT}/tests/stage_graph.txt"), now).expect("write the graph");
        return;
    }
    if let Some((w, n)) = text.lines().zip(now.lines()).find(|(w, n)| w != n) {
        panic!("stage_graph.txt no longer describes the code.\nfile: {w}\ncode: {n}\nIf the change is meant, run with STAGE_GRAPH_WRITE=1 and review the diff.");
    }
    assert_eq!(text, now, "stage_graph.txt no longer describes the code");
}

/// Protects the allow-list both ways, in each order: a stale value nobody allowed fails, and so does an allowance nothing needs,
/// so a step that ends one must delete its line. Each entry names the open R1.5 step that ends it, or says `stays` and why.
/// MUTATIONS: leave a line for an edge that does not exist; name C-1, which has landed, or C-9, which does not exist; red.
#[test]
fn the_stale_values_are_exactly_the_allowed_ones() {
    for (order, tail) in ORDERS {
        let found: BTreeSet<(String, String)> = stale(&scan(tail)).into_keys().collect();
        let list = allowed(&file(), order);
        let listed: BTreeSet<(String, String)> = list.iter().map(|(p, f, ..)| (p.clone(), f.clone())).collect();
        assert_eq!(list.len(), listed.len(), "{order}: an allowance is listed twice");
        let new: Vec<_> = found.difference(&listed).collect();
        let dead: Vec<_> = listed.difference(&found).collect();
        assert!(new.is_empty(), "{order}: stale values with no allowance: {new:?}");
        assert!(dead.is_empty(), "{order}: allowances nothing needs any more, delete them: {dead:?}");
    }
}

/// The hand-written list of the drivers' plain statements: `(driver, text)`.
fn plain_statements(text: &str) -> BTreeSet<(String, String)> {
    let part = text.split("\nPLAIN STATEMENTS").nth(1).expect("the plain statements").split("\nORDER RULES").next().unwrap_or("");
    let lines = part.lines().filter(|l| l.starts_with("    "));
    lines.map(|l| l.trim().split_once(" | ").unwrap_or_else(|| panic!("a plain statement is `driver | text`: {l}"))).map(|(d, s)| (d.to_string(), s.to_string())).collect()
}

/// Protects the scan itself: whatever a driver does beside calling stages is on the list a person wrote, so a kernel or a write
/// put into a driver, a stage behind a new condition or in a closure, a stage without a trace row, a module or a sub-driver
/// the scan does not know, and a product handed on under another name all fail here, also once the file is regenerated. The
/// stage modules on disk are the listed ones. MUTATIONS: put S19h under `if p.climate.currents {`; hand the
/// tail `None` for `orogen_belt`; red.
#[test]
fn the_drivers_do_nothing_else() {
    let listed = plain_statements(&file());
    let found: BTreeSet<(String, String)> = ORDERS.iter().flat_map(|(_, tail)| scan(tail).plain).collect();
    let new: Vec<_> = found.difference(&listed).collect();
    let dead: Vec<_> = listed.difference(&found).collect();
    assert!(new.is_empty(), "a driver holds statements that are no stage the scan knows: {new:#?}");
    assert!(dead.is_empty(), "plain statements no driver holds any more, delete them: {dead:#?}");
    let mut files: Vec<String> = std::fs::read_dir(format!("{ROOT}/src/stages"))
        .expect("the stage modules")
        .map(|e| e.expect("an entry").file_name().to_string_lossy().trim_end_matches(".rs").to_string())
        .filter(|f| f != "mod")
        .collect();
    files.sort();
    let mut modules = MODULES.map(str::to_string);
    modules.sort();
    assert_eq!(files, modules, "a stage module the scan does not read");
}

/// The hand-written order rules for `order`: `(earlier, later, reason)`, each stage by its row name.
fn rules(text: &str, order: &str) -> Vec<(String, String, String)> {
    let part = text.split("\nORDER RULES").nth(1).expect("the order rules").split(BEGIN).next().unwrap_or("");
    part.lines()
        .filter(|l| l.starts_with("    "))
        .filter_map(|l| {
            let c: Vec<&str> = l.split('|').map(str::trim).collect();
            let [edge, column, reason] = c[..] else { panic!("a rule is `earlier < later | order | reason`: {l}") };
            let (a, b) = edge.split_once(" < ").unwrap_or_else(|| panic!("a rule is `earlier < later | order | reason`: {l}"));
            assert!(reason.len() > 20, "no reason: {l}");
            speaks_of(column, order, l).then(|| (a.to_string(), b.to_string(), reason.to_string()))
        })
        .collect()
}

/// Protects **causality itself**: each hand-written rule holds in the scanned order it names, between stages that exist there, and says why.
/// Regenerating the graph and re-recording the traces cannot make a wrong order pass here. MUTATION: put S7 back behind S6,
/// regenerate the graph file; red.
#[test]
fn the_order_rules_hold() {
    for (order, tail) in ORDERS {
        let g = scan(tail);
        let rules = rules(&file(), order);
        assert!(RULES.contains(&(order, rules.len())), "{order}: {} order rules, not the number in `RULES`", rules.len());
        let at = |id: &str| g.stages.iter().position(|s| s.id == id).unwrap_or_else(|| panic!("{order}: an order rule names `{id}`, which is no stage of it"));
        for (a, b, reason) in &rules {
            assert!(at(a) < at(b), "{order}: `{a}` must run before `{b}`: {reason}");
        }
    }
}

/// Protects the switch: `causal_tail` is declared, defaulted off and read in `lib.rs`'s [`DISPATCH`], and named nowhere else in this
/// crate but on the parameter table's own lines ([`TABLE_LINES`]), so no stage and no driver can branch on the order it runs in,
/// nor ask a helper beside the table. MUTATIONS, each red: `if p.causal_tail {` in a stage; in `params.rs` a function that returns
/// `p.causal_tail`, called from `stages/carve.rs`.
#[test]
fn the_tail_switch_is_read_once() {
    let mut found = Vec::new();
    let src = std::path::PathBuf::from(format!("{ROOT}/src"));
    let mut dirs = vec![src];
    while let Some(d) = dirs.pop() {
        for e in std::fs::read_dir(d).expect("this crate's sources") {
            let path = e.expect("an entry").path();
            if path.is_dir() {
                dirs.push(path);
                continue;
            }
            let text = std::fs::read_to_string(&path).expect("a source file");
            for l in text.lines().map(|l| l.split("//").next().unwrap_or("").trim()) {
                if l.split(|c| !ident(c)).any(|w| w == "causal_tail") {
                    // A list of keys on one line grows with every key: its name is enough.
                    let l = if l.ends_with("];") { l.split_once(": &[&str] = &[").map_or(l, |(name, _)| name) } else { l };
                    found.push((path.file_name().expect("a name").to_string_lossy().into_owned(), l.to_string()));
                }
            }
        }
    }
    found.sort_by(|a, b| a.0.cmp(&b.0)); // by file, each file's lines in their order: a folder is not read in the same order everywhere
    let own = ["pub causal_tail: bool,", "causal_tail: false,", DISPATCH].map(|l| ("lib.rs".to_string(), l.to_string()));
    let table = TABLE_LINES.map(|l| ("params.rs".to_string(), l.to_string()));
    assert_eq!(found, [&own[..], &table[..]].concat());
}

/// Protects what the scan cannot see since T2-f: `generate_terrain`, which chooses the tail and is no driver, does nothing beside
/// that. The tail goes in bare (work wrapped round it would be on nobody's list), and nothing is kept: the last `false` is
/// `generate_terrain_inner`'s `keep`, which no world shows, only its memory. MUTATIONS, each red: `keep` handed `true`; the tail
/// wrapped in a closure that writes a field after it.
#[test]
fn generate_terrain_only_picks_the_tail() {
    let body = function(&source("lib.rs"), "generate_terrain").expect("the generator's entry").body;
    assert_eq!(statements(&body[1..body.len() - 1]), [DISPATCH, "generate_terrain_inner(p, false, false, tail).0"]);
}

/// Protects the causal order against losing a process: every stage of the reference's tail runs in it too, unless
/// [`REPLACED_IN_CAUSAL`] names the stage that took its work over, which must then run. MUTATION: drop `tidal_flats` from
/// `tail_causal` and regenerate the graph file; red.
// RR-4, class (c): only the HTML's order runs this, so it goes with RR-5.
#[test]
fn no_stage_is_lost_between_the_orders() {
    let ids = |tail| scan(tail).stages.into_iter().map(|s| s.id).collect::<BTreeSet<_>>();
    let (reference, causal) = (ids("tail_reference"), ids("tail_causal"));
    for s in reference.difference(&causal) {
        let by = REPLACED_IN_CAUSAL.iter().find(|(old, _)| old == s).map(|(_, new)| *new);
        assert!(by.is_some_and(|new| causal.contains(new)), "`{s}` runs in the reference's order only, and no causal stage is named for its work");
    }
}

/// Protects the rule that a driver, and only a driver, holds a stage's place: the placements passed are exactly [`PLACED`].
/// MUTATION: run S19e everywhere (`Here(true)`), which cuts a world with ice twice, or hand either carve the other's rule; red.
#[test]
fn the_placements_are_the_listed_ones() {
    let listed: BTreeSet<_> = PLACED.iter().map(|(d, f, v)| (d.to_string(), f.to_string(), v.to_string())).collect();
    let placed: BTreeSet<_> = ORDERS.iter().flat_map(|(_, tail)| scan(tail).placed).collect();
    assert_eq!(placed, listed);
}

/// Protects [`REPLACES`] and [`READS_OLD`], on which every stale value's end rests: each body assigns each field whole, or
/// hands all three to `refresh_climate_routed`, outside any condition or loop but the toggle named there, and names a field before
/// assigning it only where [`READS_OLD`] says so. MUTATION: put S19h's assignment under an `if`; red.
#[test]
fn replacing_stages_replace() {
    let texts: Vec<String> = MODULES.iter().map(|m| source(&format!("stages/{m}.rs"))).collect();
    for (func, toggle, fields) in REPLACES {
        let body = texts.iter().find_map(|t| function(t, func)).unwrap_or_else(|| panic!("no {func}")).body;
        // A top-level statement of a stage function is indented by four spaces.
        let top: Vec<&str> = body.lines().filter(|l| l.starts_with("    ") && !l.starts_with("     ")).map(str::trim).collect();
        let refresh = match toggle {
            None => top.iter().any(|l| l.starts_with("refresh_climate_routed(")),
            Some(t) => {
                let flat = body.split_whitespace().collect::<Vec<_>>().join(" ");
                let at = format!("if {t} {{ refresh_climate_routed(");
                assert!(flat.contains(&at) && top.contains(&format!("if {t} {{").as_str()), "{func} does not refresh under `{t}` alone");
                true
            }
        };
        for f in fields {
            let whole = format!("*{f} = ");
            assert!(refresh || top.iter().any(|l| l.starts_with(&whole)), "{func} does not replace {f} unconditionally");
            let before = body.split(&whole).next().unwrap_or("");
            let read = !refresh && before.split(|c| !ident(c)).any(|w| w == f);
            assert_eq!(read, READS_OLD.iter().any(|&(at, old, _)| at == func && old == f), "{func}: whether it reads the old {f}");
        }
    }
}

/// Protects the invariants of `CAUSAL_ORDER_DESIGN.md` §4.4 that hold in both orders, and the two facts only the
/// reference's order has. The causal order's own are below; the checks on
/// a generated world are in `stage_reference.rs`. MUTATION: call `settle_sea_level` a second time (I-5), or `planet_plates`
/// in one more stage (I-7); red.
#[test]
fn the_invariants_of_both_orders_hold() {
    for (_, tail) in ORDERS {
        invariants_of_every_order(&scan(tail));
    }
    let g = scan("tail_reference");
    // The coast hold is the last word on the land in the reference's order, or it does not hold the coast (Ruling IH).
    assert_eq!(writers(&g, "field").last(), Some(&"S24 coast hold"), "the last field writer");
    // I-4 as far as this order goes: one stage may come between a climate and the ice, the velocity pass (off in the app).
    assert_eq!(between_climate_and_ice(&g), ["S20a velocity"], "I-4");
}

// **What only the causal order keeps** (C-2). Written before that order existed, as expected failures, and not touched since.

/// Protects I-1: the river carve has the last word on the land, so the drawn rivers lie in the valleys the map shows.
/// MUTATION: move S24 behind the carve and regenerate the graph file; red.
#[test]
fn causal_i1_the_carve_is_the_last_field_writer() {
    assert_eq!(writers(&scan("tail_causal"), "field").last(), Some(&"S19g channels and carve"), "I-1:");
}

/// Protects I-3 in the graph: temperature, rain and discharge are recomputed after the last change of the land, by a stage that
/// runs on every world: under no gate and no toggle (the census's c3: the reference order's last refresh runs only with a pass on).
/// MUTATION: put K6 inside the carve's gate and regenerate; red.
#[test]
fn causal_i3_every_world_ends_in_a_climate_refresh() {
    let g = scan("tail_causal");
    let land = g.stages.iter().rposition(|s| s.writes().contains("field")).expect("a field writer");
    for product in ["temperature", "rainfall", "flow_discharge"] {
        let last = g.stages.iter().rposition(|s| s.writes().contains(product)).expect("a climate stage");
        let s = &g.stages[last];
        let always = s.scope.is_empty() && REPLACES.iter().any(|(f, toggle, _)| *f == s.func && toggle.is_none());
        assert!(last > land && always, "I-3: {product} is last written by `{}`, the land by `{}`", s.id, g.stages[land].id);
    }
}

/// Protects I-4: nothing moves the land between the climate the ice reads and the ice, so the ice lies where the climate of the
/// land it meets puts it (owner, Ruling LC item 22). MUTATION: run S20a behind K1 and regenerate; red.
#[test]
fn causal_i4_the_ice_reads_the_climate_of_the_land_it_meets() {
    assert!(between_climate_and_ice(&scan("tail_causal")).is_empty(), "I-4:");
}

/// Protects I-10 in the graph: the coast hold runs before the rivers are traced, so it lifts no river cell. MUTATION: as I-1's; red.
#[test]
fn causal_i10_the_coast_is_held_before_the_rivers() {
    let g = scan("tail_causal");
    let at = |id: &str| g.stages.iter().position(|s| s.id == id).expect("a stage");
    assert!(at("S24 coast hold") < at("S19g1 river trace"), "I-10:");
}

/// The stages that write `product`, in order.
fn writers<'g>(g: &'g Graph, product: &str) -> Vec<&'g str> {
    g.stages.iter().filter(|s| s.writes().contains(product)).map(|s| s.id.as_str()).collect()
}

/// The stages that move the land between the last climate computed before the ice (S20b) and the ice (I-4): the ice reads the
/// climate of a land they have changed since.
fn between_climate_and_ice(g: &Graph) -> Vec<&str> {
    let ice = g.stages.iter().position(|s| s.id == "S20b glacial").expect("the ice");
    let climate = (0..ice).rev().find(|&k| g.stages[k].replaces.contains("temperature")).expect("a refresh");
    g.stages[climate + 1..ice].iter().filter(|s| s.writes().contains("field")).map(|s| s.id.as_str()).collect()
}

/// The invariants no order may break: I-5 and I-7.
fn invariants_of_every_order(g: &Graph) {
    // I-5: the sea level is written once.
    assert_eq!(writers(g, "sea_level"), ["S11 sea level"], "I-5");
    // I-7: each seeded stream is drawn by one stage, so no re-order can shift another stage's draws. The plates are the known
    // exception: S4j makes the planet's plates again from the same seed for a causal belt, a second copy of the same draws
    // and not a continuation of S4b's.
    let texts: Vec<String> = MODULES.iter().map(|m| source(&format!("stages/{m}.rs"))).collect();
    let drawn_in = |kernels: &[&str]| -> Vec<&str> {
        let has = |s: &&Stage| {
            let f = texts.iter().find_map(|t| function(t, &s.func));
            f.is_some_and(|f| kernels.iter().any(|k| f.body.contains(&format!("{k}("))))
        };
        g.stages.iter().filter(has).map(|s| s.id.as_str()).collect()
    };
    assert_eq!(drawn_in(&["build_plates", "window_plates", "planet_plates"]), ["S4b plates", "S4j orogeny"], "I-7, plates");
    assert_eq!(drawn_in(&["stamp_volcanoes_provinces_traced", "stamp_volcanoes_simple_traced"]), ["S8 volcanism"], "I-7, volcanoes");
    assert_eq!(drawn_in(&["auto_crater_count", "stamp_craters", "stamp_craters_on"]), ["S9 craters"], "I-7, craters");
}

/// The worlds of the record `file` as `(name, rows)`, a row being its name and its `key=value` pairs.
#[allow(clippy::type_complexity)] // a parsed text file, read once below
fn recorded(file: &str) -> Vec<(String, Vec<(String, Vec<(String, String)>)>)> {
    let text = std::fs::read_to_string(format!("{ROOT}/tests/fixtures/{file}.txt")).expect("the recorded traces");
    let mut out: Vec<(String, Vec<(String, Vec<(String, String)>)>)> = Vec::new();
    for l in text.lines() {
        if let Some(w) = l.strip_prefix("== ") {
            out.push((w.to_string(), Vec::new()));
        } else if let Some(r) = l.strip_prefix("STAGE_TRACE|") {
            let mut c = r.split('|').skip(1);
            let name = c.next().unwrap_or("").to_string();
            let kv = c.filter_map(|x| x.split_once('=')).map(|(k, v)| (k.to_string(), v.to_string())).collect();
            out.last_mut().expect("a world").1.push((name, kv));
        }
    }
    out
}

/// The rows the graph says a world prints that prints `rows`: every row, less those under a gate that was shut.
fn expected_rows(g: &Graph, rows: &[String]) -> Vec<String> {
    let ran = |scope: &str| scope.is_empty() || g.rows.iter().any(|(r, s)| s == scope && rows.contains(r));
    g.rows.iter().filter(|(_, s)| ran(s)).map(|(r, _)| r.clone()).collect()
}

/// Protects the link between the graph and the running program, in each order: every recorded world printed the graph's rows in
/// the graph's order, and every value a trace shows changing was changed by a stage declared to write it.
#[test]
fn the_recorded_worlds_follow_the_graph() {
    follow("tail_reference", "stage_reference", 19, false);
    follow("tail_causal", "stage_reference_causal", 8, false);
    // The two above go with RR-5 (RR-4, class (c)); this one, at the app's settings, stays.
    follow("tail_causal", "stage_reference_app", 9, true);
}

/// The rows S6b prints: it runs these four stages on a copy of the land first, for the sea level and the land curve the world
/// keeps (`stages::relief::frame_as_drawn`; with `volc.height_limit` or `sea_floor_earth`, so in every world of the app). The
/// graph has them once, in their own place.
const REHEARSED: [&str; 4] = ["S8 volcanism", "S9 craters", "S10 ceiling", "S11 sea level"];

/// [`the_recorded_worlds_follow_the_graph`] for one tail driver and its record of at least `least` worlds, each with the rows of
/// S6b in it or none of them.
fn follow(tail: &str, file: &str, least: usize, rehearsed: bool) {
    let g = scan(tail);
    let mut worlds = recorded(file);
    assert!(worlds.len() >= least, "{} worlds recorded", worlds.len());
    let mut seen = 0usize;
    for (w, rows) in &mut worlds {
        let first = rows.iter().position(|(r, _)| r == REHEARSED[0]).expect("S8 prints its row in every world");
        let twice: Vec<&str> = rows[first..].iter().take(2 * REHEARSED.len()).map(|(r, _)| r.as_str()).collect();
        assert_eq!(twice == [REHEARSED, REHEARSED].concat(), rehearsed, "{w}: S6b's rows: {twice:?}");
        if rehearsed {
            rows.drain(first..first + REHEARSED.len());
        }
        let names: Vec<String> = rows.iter().map(|(r, _)| r.clone()).collect();
        assert_eq!(names, expected_rows(&g, &names), "{w}: the trace's order against the graph's");
        // Per stage that ran: the last row printed when it was done. Its own, or, of a stage that prints none (the young cones,
        // K7 and K8), the one before it, so what it wrote shows from the next row on.
        let done: Vec<(&Stage, usize)> = (0..g.stages.len())
            .filter(|&i| !g.stages[i].traced || names.contains(&g.stages[i].id))
            .filter_map(|i| {
                let row = names.iter().rposition(|n| g.stages[..=i].iter().any(|s| s.traced && s.id == *n))?;
                Some((&g.stages[i], if g.stages[i].traced { row } else { row + 1 }))
            })
            .collect();
        // Per traced value: its last digest and the row that printed it.
        let mut last: BTreeMap<&str, (&str, usize)> = BTreeMap::new();
        for (at, (row, kv)) in rows.iter().enumerate() {
            for (k, v) in kv.iter() {
                let product = match k.as_str() {
                    "edifices" => "volcano_trace",
                    "rock_top" | "rock_sub" | "contact" | "regolith" | "volcanic_setting" | "construction" => "geology",
                    "stress_field" | "boundary_mask" | "boundary_type" | "shear_field" => "stress",
                    k => k,
                };
                if let Some((old, from)) = last.insert(k, (v, at)).filter(|(old, _)| old != v) {
                    seen += 1;
                    let written = done.iter().any(|(s, row)| (from + 1..=at).contains(row) && s.writes().contains(product));
                    // `ran` says whether a stage ran; it is not a value anything carries.
                    assert!(written || k == "ran", "{w}: {k} went from {old} to {v} by `{row}`, and no stage since declares writing {product}");
                }
            }
        }
    }
    // At least 15 a world: 300 over 19 worlds was the floor when only the reference's order was recorded.
    assert!(seen > 15 * least, "only {seen} changes seen: the traces were not read");
}

/// Protects the same order on the running code, not on the record: with a carve, without one, and with an erosion pass on. A
/// pass prints its row on or off, so only the carve changes how many there are.
#[cfg(feature = "stage-trace")]
#[test]
fn a_live_world_follows_the_graph() {
    use cartalith_engine::{generate_terrain, WorldParams};
    let golden = WorldParams::defaults(96, 64, 12345);
    let bare = WorldParams { carve_rivers: false, ..golden.clone() };
    let mut pass = golden.clone();
    pass.passes.hillslope = true;
    for (p, want) in [(golden, [59, 59]), (bare, [50, 51]), (pass, [59, 59])] {
        for ((_, tail), want) in ORDERS.into_iter().zip(want) {
            let p = WorldParams { causal_tail: tail == "tail_causal", ..p.clone() };
            let (_, lines) = cartalith_terrain::stage_trace::capture(|| generate_terrain(&p));
            let names: Vec<String> = lines.iter().filter_map(|l| l.split('|').nth(2)).map(str::to_string).collect();
            assert_eq!(names, expected_rows(&scan(tail), &names));
            assert_eq!(names.len(), want, "{tail}: how many rows this shape of world prints");
        }
    }
}

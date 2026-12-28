//! Compares two trees item by item and says what the step list must hold.

use crate::tree::{Item, Meaning, R, Tok, Tree, Vis, comments, crate_of, tok_text, unknown};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write;

/// The step's written list: one entry a line, `#` starts a comment. See `main.rs` for the words.
#[derive(Default)]
pub struct List {
    pub maps: Vec<(Vec<String>, Vec<String>)>,
    pub self_prefix: Option<String>,
    pub lines: BTreeSet<String>,
}
impl List {
    pub fn read(text: &str) -> Result<List, String> {
        const WORDS: [&str; 19] = [
            "deleted", "added", "edited", "doc", "name", "glob", "place", "static", "static-twice", "cfg", "feature", "home", "file",
            "meaning", "test", "testcopies", "visibility", "notcompiled", "edition",
        ];
        let mut l = List::default();
        for (n, line) in text.lines().enumerate() {
            let line = line.split(" #").next().unwrap().trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (w, rest) = line.split_once(' ').ok_or(format!("list line {}: `{line}` says nothing", n + 1))?;
            let segs = |s: &str| s.trim().split("::").map(str::to_string).collect::<Vec<_>>();
            match w {
                "map" => {
                    let (a, b) = rest.split_once(" => ").ok_or(format!("list line {}: map needs ` => `", n + 1))?;
                    l.maps.push((segs(a), segs(b)));
                }
                "self-prefix" => l.self_prefix = Some(rest.trim().into()),
                w if WORDS.contains(&w) => {
                    if !l.lines.insert(line.to_string()) {
                        return Err(format!("list line {}: `{line}` stands twice", n + 1));
                    }
                }
                _ => return Err(format!("list line {}: unknown word `{w}`", n + 1)),
            }
        }
        l.maps.sort_by_key(|m| std::cmp::Reverse(m.0.len()));
        Ok(l)
    }
}

#[derive(Default)]
pub struct Report {
    /// Faults no list entry can excuse.
    pub red: Vec<String>,
    /// List entries the step must have written, and how often each was needed.
    pub needs: BTreeMap<String, usize>,
    pub info: Vec<String>,
    pub used: BTreeSet<String>,
    pub text: String,
}
impl Report {
    fn need(&mut self, line: String) {
        *self.needs.entry(line).or_default() += 1;
    }
    /// Settles the needs against the list. True: green.
    pub fn close(&mut self, list: &List, mine: impl Fn(&str) -> bool) -> bool {
        let mut left: BTreeSet<&String> = list.lines.iter().filter(|l| mine(l.split(' ').next().unwrap())).collect();
        let mut missing = vec![];
        for (n, c) in &self.needs {
            // Items that share one id (twins under opposite cfgs) are counted, so that one entry cannot hide a second.
            let counted = ["deleted", "added", "edited", "static", "static-twice", "doc", "place", "visibility"].contains(&n.split(' ').next().unwrap());
            let line = if counted && *c > 1 { format!("{n} x{c}") } else { n.clone() };
            // `file cartalith-native/docs/evidence/x/*` covers an evidence folder; nothing else takes a star.
            let star = list.lines.iter().find(|l| {
                l.starts_with("file cartalith-native/docs/evidence/") && l.strip_suffix('*').is_some_and(|p| n.starts_with(p))
            });
            if let Some(l) = list.lines.get(&line).or(star) {
                left.remove(l);
                self.used.insert(l.clone());
            } else {
                missing.push(line);
            }
        }
        let mut t = String::new();
        self.info.iter().for_each(|l| writeln!(t, "note  {l}").unwrap());
        self.used.iter().for_each(|l| writeln!(t, "listed  {l}").unwrap());
        self.red.iter().for_each(|l| writeln!(t, "RED  {l}").unwrap());
        missing.iter().for_each(|l| writeln!(t, "NOT LISTED  {l}").unwrap());
        left.iter().for_each(|l| writeln!(t, "STALE LIST ENTRY  {l}").unwrap());
        self.text = t;
        self.red.is_empty() && missing.is_empty() && left.is_empty()
    }
}

struct Align<'a> {
    list: &'a List,
}
impl Align<'_> {
    fn mapped(&self, segs: &[String]) -> Option<(usize, Vec<String>)> {
        self.list.maps.iter().enumerate().find(|(_, (a, _))| segs.starts_with(a)).map(|(k, (a, b))| (k, [&b[..], &segs[a.len()..]].concat()))
    }
    /// Ok: the same tokens but for mapped paths (the maps used are returned). Err: the first difference.
    fn tokens(&self, a: &Item, b: &Item) -> Result<Vec<usize>, String> {
        let dot = Tok::S(".".into());
        let (mut i, mut j) = (0, 0);
        let mut used = vec![];
        while i < a.toks.len() && j < b.toks.len() {
            let (x, y) = (&a.toks[i], &b.toks[j]);
            if x != y {
                let ok = match (x, y) {
                    (Tok::P { segs: s, bang: g, look: l }, Tok::P { segs: t, bang: h, look: m }) if g == h && l == m => match self.mapped(s) {
                        Some((k, v)) if v == *t => {
                            used.push(k);
                            true
                        }
                        _ => false,
                    },
                    _ => false,
                };
                if !ok {
                    let near = |t: &[Tok], k: usize| t[k.saturating_sub(4)..(k + 5).min(t.len())].iter().map(tok_text).collect::<Vec<_>>().join(" ");
                    return Err(format!("`{}` became `{}`", near(&a.toks, i), near(&b.toks, j)));
                }
            }
            i += 1;
            j += 1;
            if let Some(p) = &self.list.self_prefix {
                let field = Tok::S(p.clone());
                let is = |t: &[Tok], k: usize| t.get(k) == Some(&field) && t.get(k + 1) == Some(&dot);
                if *x == Tok::S("self".into()) && a.toks.get(i) == Some(&dot) && b.toks.get(j) == Some(&dot) && is(&b.toks, j + 1) && !is(&a.toks, i + 1) {
                    j += 2;
                    used.push(usize::MAX);
                }
            }
        }
        if i < a.toks.len() || j < b.toks.len() {
            let rest = |t: &[Tok], k: usize| t[k..(k + 8).min(t.len())].iter().map(tok_text).collect::<Vec<_>>().join(" ");
            return Err(format!("one ends early: left over before `{}`, after `{}`", rest(&a.toks, i), rest(&b.toks, j)));
        }
        Ok(used)
    }
}

/// Pairs every item with its twin: best evidence first, so that an edited twin is reported as edited and not as lost.
fn pair(old: &Tree, new: &Tree, al: &Align) -> Vec<Option<usize>> {
    let mut to: Vec<Option<usize>> = vec![None; old.items.len()];
    let mut taken = vec![false; new.items.len()];
    let mut groups: HashMap<(&str, &str), Vec<usize>> = HashMap::new();
    for (k, i) in new.items.iter().enumerate() {
        groups.entry((i.kind, &i.bare)).or_default().push(k);
    }
    let site = |a: &Item, b: &Item| a.file == b.file && a.inner == b.inner && a.name == b.name;
    // How alike two homes are, for choosing between equal texts.
    let near = |a: &Item, b: &Item| {
        (a.name == b.name) as usize * 4 + (a.inner.last() == b.inner.last()) as usize * 2 + (a.file.rsplit('/').next() == b.file.rsplit('/').next()) as usize
    };
    for pass in 0..6 {
        for (k, a) in old.items.iter().enumerate() {
            if to[k].is_some() {
                continue;
            }
            let Some(g) = groups.get(&(a.kind, a.bare.as_str())) else { continue };
            let free = g.iter().copied().filter(|&n| !taken[n]);
            let same = |n: &usize| a.toks == new.items[*n].toks && a.docs == new.items[*n].docs;
            let toks = |n: &usize| al.tokens(a, &new.items[*n]).is_ok();
            let here = |n: &usize| site(a, &new.items[*n]);
            let best = |v: Vec<usize>| v.into_iter().rev().max_by_key(|&n| near(a, &new.items[n]));
            let hit = match pass {
                0 => free.filter(|n| here(n) && same(n)).min(),
                1 => best(free.filter(same).collect()),
                2 => free.filter(|n| here(n) && toks(n)).min(),
                // A module's documentation has no tokens to know it by: only the same file name and module will do.
                3 if a.kind == "moddoc" => best(free.filter(|&n| near(a, &new.items[n]) == 7).collect()),
                3 => best(free.filter(toks).collect()),
                4 => free.filter(here).min(),
                _ => {
                    let v: Vec<usize> = free.collect();
                    let alone = old.items.iter().enumerate().filter(|(o, i)| to[*o].is_none() && i.kind == a.kind && i.bare == a.bare).count() == 1;
                    (v.len() == 1 && alone && a.kind != "impl" && a.kind != "moddoc").then(|| v[0])
                }
            };
            if let Some(n) = hit {
                to[k] = Some(n);
                taken[n] = true;
            }
        }
    }
    to
}

/// Standard names every module sees. A workspace item that newly takes one of them over changes the code that uses it.
const PRELUDE: &str = " Some None Ok Err Option Result Vec String Box Clone Copy Default Iterator From Into Drop Fn FnMut FnOnce ";

pub fn compare(old: &Tree, new: &Tree, list: &List, changed: &[String]) -> Report {
    let mut rep = Report::default();
    let al = Align { list };
    for (t, w) in [(old, "parent"), (new, "step")] {
        for e in &t.errors {
            // A file no program compiles, and that did not change, cannot have been moved.
            let f = e.split(':').next().unwrap();
            if t.orphans.contains(f) && !changed.iter().any(|c| c == f) {
                rep.info.push(format!("not read, not compiled, unchanged: {e}"));
            } else {
                rep.red.push(format!("{w}: {e}"));
            }
        }
        if t.items.is_empty() {
            rep.red.push(format!("{w}: no items at all"));
        }
    }
    let to = pair(old, new, &al);
    let hit: HashSet<usize> = to.iter().flatten().copied().collect();
    let mut used_maps = vec![0; list.maps.len()];
    let mut prefixed = 0;
    let (mut same, mut edited) = (0, 0);
    let mut moves: BTreeMap<(String, String), usize> = BTreeMap::new();

    // How often the workspace defines a free name; library code and tests alike.
    let mut defined: HashMap<&str, usize> = HashMap::new();
    new.items.iter().flat_map(|i| &i.defs).for_each(|d| *defined.entry(&d.name).or_default() += 1);

    // The old meaning, told in the step's items.
    let carry = |m: &Meaning| -> BTreeSet<String> {
        m.iter()
            .map(|(r, c)| {
                let t = match r {
                    R::Def(s, rest) => to[*s].map_or_else(|| format!("gone: {}", old.id(*s)), |n| format!("{}@{n}{rest}", new.id(n))),
                    R::Mod(x) => format!("mod {}", old.modules[*x].path.last().map_or("crate", |s| s)),
                    R::Ext(e) => e.clone(),
                };
                format!("{t}{c}")
            })
            .collect()
    };
    let tell = |m: &Meaning| -> BTreeSet<String> {
        m.iter()
            .map(|(r, c)| {
                let t = match r {
                    R::Def(s, rest) => format!("{}@{s}{rest}", new.id(*s)),
                    R::Mod(x) => format!("mod {}", new.modules[*x].path.last().map_or("crate", |s| s)),
                    R::Ext(e) => e.clone(),
                };
                format!("{t}{c}")
            })
            .collect()
    };
    // For people: without the item numbers.
    let show = |s: &BTreeSet<String>| {
        let v: Vec<String> = s
            .iter()
            .map(|t| match t.split_once('@') {
                Some((a, b)) => format!("{a}{}", b.trim_start_matches(|c: char| c.is_ascii_digit())),
                None => t.clone(),
            })
            .collect();
        if v.is_empty() { "nothing-of-ours".to_string() } else { v.join("|").replace(' ', "_") }
    };

    for (k, a) in old.items.iter().enumerate() {
        let Some(n) = to[k] else {
            rep.need(format!("deleted {} {}", a.kind, old.id(k)));
            continue;
        };
        let b = &new.items[n];
        let (ha, hb) = (old.first_home(k), new.first_home(n));
        let id = new.id(n);
        let at = |h: Option<&crate::tree::Home>, t: &Tree| h.map(|h| t.module_name(h.module));
        let moved = a.file != b.file || a.inner != b.inner || at(ha, old) != at(hb, new);
        if moved {
            *moves.entry((format!("{} {}", a.file, a.inner.join("::")), format!("{} {}", b.file, b.inner.join("::")))).or_default() += 1;
        }
        match al.tokens(a, b) {
            Ok(u) => {
                for m in u {
                    if m == usize::MAX { prefixed += 1 } else { used_maps[m] += 1 }
                }
            }
            Err(e) => {
                rep.need(format!("edited {id}"));
                rep.info.push(format!("edited {id} (line {}, was {}:{}): {e}", b.line, old.id(k), a.line));
                edited += 1;
                continue;
            }
        }
        same += 1;
        if a.docs != b.docs {
            rep.need(format!("doc {id}"));
        }
        // Visibility: wider only.
        for (x, y) in a.vis.iter().zip(&b.vis) {
            let part = if x.0.is_empty() { String::new() } else { format!(" field {}", x.0) };
            if y.1 < x.1 {
                rep.red.push(format!("visibility narrowed: {id}{part}: {:?} to {:?}", x.1, y.1));
            } else if y.1 > x.1 {
                rep.info.push(format!("wider: {id}{part}: {:?} to {:?}", x.1, y.1));
            }
            if x.1 == Vis::In && y.1 == Vis::In {
                rep.need(format!("visibility {id}")); // `pub(in path)`: the path is not compared
            }
        }
        // Compiled at all, and under which conditions.
        let (Some(ha), Some(hb)) = (ha, hb) else {
            if ha.is_some() {
                rep.red.push(format!("no longer compiled by any program: {id}"));
            } else if hb.is_some() {
                rep.need(format!("notcompiled {id}")); // was not compiled before, is now
            }
            continue;
        };
        // The first home against the first home, and every other place that exists before and after.
        let mut homes = vec![(ha, hb)];
        for x in &a.homes {
            if let Some(y) = b.homes.iter().find(|y| new.module_name(y.module) == old.module_name(x.module))
                && !std::ptr::eq(x, ha)
            {
                homes.push((x, y));
            }
        }
        let cross = crate_of(&a.file) != crate_of(&b.file);
        let mut said = HashSet::new();
        for (x, y) in homes {
            if x.ctx != y.ctx && a.kind != "moddoc" {
                let c = |s: &BTreeSet<String>| if s.is_empty() { "-".into() } else { s.iter().cloned().collect::<Vec<_>>().join("&") };
                rep.need(format!("cfg {} => {}", c(&x.ctx), c(&y.ctx)));
                rep.info.push(format!("surroundings changed: {id}"));
            }
            let (na, nb) = (old.names(k, x), new.names(n, y));
            // Its own names come first; those of the macros it calls only line up when it still calls the same ones.
            let mut upto = na.len();
            if na.len() != nb.len() {
                rep.red.push(format!("it calls other macros than before: {id}"));
                upto = a.toks.iter().filter(|t| matches!(t, Tok::P { look: true, .. })).count();
            }
            for ((w, ma), (w2, mb)) in na.iter().zip(&nb).take(upto) {
                let (ca, cb) = (carry(ma), tell(mb));
                let bare = w.trim_start_matches("(macro) ").trim_matches('"').trim_end_matches(['!', '(', ')']);
                if ca != cb {
                    // A local name: the compiler proves it stays local when nothing else of that name is left, and a function or a
                    // module cannot take the place of a local binding. A constant can (it turns a pattern into a comparison).
                    let local = a.bound.contains(bare);
                    let takes = mb.iter().any(|(r, _)| matches!(r, R::Def(s, _) if ["const", "static", "struct", "enum"].contains(&new.items[*s].kind)));
                    let local_ok = local && ((ma.is_empty() && !takes) || mb.is_empty());
                    if !local_ok && said.insert(w.clone()) {
                        rep.need(format!("meaning {} {} => {}", w.replace(' ', "_"), show(&ca), show(&cb)));
                        rep.info.push(format!("another meaning: `{w}` in {id} (written {w2}): {} became {}", show(&ca), show(&cb)));
                        if PRELUDE.contains(&format!(" {bare} ")) {
                            rep.info.push(format!("  and `{bare}` is a name of the standard prelude"));
                        }
                    }
                } else if moved {
                    let last = bare.rsplit("::").next().unwrap_or("");
                    for (r, _) in mb {
                        if let R::Def(s, _) = r {
                            let leaf = &new.items[*s];
                            let name = if leaf.kind == "macro-call" { last } else { &leaf.bare };
                            if leaf.kind != "member" && defined.get(name).is_some_and(|c| *c > 1) && said.insert(format!("{name}@{s}")) {
                                rep.needs.entry(format!("name {name} -> {}", new.id(*s))).or_default();
                            }
                        }
                    }
                    let guessed = mb.iter().any(|(r, _)| matches!(r, R::Ext(e) if e.starts_with('?')));
                    if (guessed || mb.is_empty() && unknown(w, a)) && said.insert(w.clone()) {
                        rep.needs.entry(format!("name {last} -> unknown")).or_default();
                    }
                }
            }
        }
        if !moved {
            continue;
        }
        if a.file != b.file {
            // Beside its main home, a file may be compiled into other programs (`#[path]`). Those may not change unseen.
            let others = |t: &Tree, i: &Item, h: &crate::tree::Home| -> BTreeSet<String> {
                i.homes.iter().filter(|x| x.target != h.target).map(|x| t.targets[x.target].file.clone()).collect()
            };
            let (x, y) = (others(old, a, ha), others(new, b, hb));
            for t in x.difference(&y) {
                rep.needs.entry(format!("home {} - {t}", b.file)).or_default();
            }
            for t in y.difference(&x) {
                rep.needs.entry(format!("home {} + {t}", b.file)).or_default();
            }
        }
        // Words whose value depends on where they stand, and state. Macros it calls count with it.
        let mut bodies = vec![n];
        bodies.extend(new.called_macros(n, hb));
        for s in bodies {
            let via = if s == n { String::new() } else { format!(" via {}!", new.items[s].bare) };
            for w in place_words(new, &new.items[s], hb, n) {
                match w.strip_prefix("feature=") {
                    Some(f) => {
                        let toml = new.files.get(&format!("{}{}/Cargo.toml", crate::tree::CRATES, crate_of(&b.file)));
                        if cross {
                            rep.need(format!("feature {id} {f}"));
                            if !toml.is_some_and(|t| t.lines().any(|l| l.split('=').next().unwrap().trim() == f)) {
                                rep.red.push(format!("feature `{f}` does not exist in {}: {id}", crate_of(&b.file)));
                            }
                        }
                    }
                    None => rep.need(format!("place {id} {w}{via}")),
                }
            }
            let has_static = new.items[s].toks.iter().any(|t| matches!(t, Tok::S(x) if x == "static") || matches!(t, Tok::P { segs, bang: true, .. } if segs.last().unwrap() == "thread_local"));
            if has_static {
                rep.need(format!("static {id}{via}"));
            }
        }
        if cross {
            for f in b.homes[0].ctx.iter().filter(|c| c.contains("feature=")) {
                rep.need(format!("feature {id} {f}"));
            }
            let ed = |t: &Tree, f: &str| t.files.get(&format!("{}{}/Cargo.toml", crate::tree::CRATES, crate_of(f))).and_then(|c| c.lines().find(|l| l.starts_with("edition")).map(str::to_string));
            if ed(old, &a.file) != ed(new, &b.file) {
                rep.needs.entry(format!("edition {} => {}", crate_of(&a.file), crate_of(&b.file))).or_default();
            }
        }
    }
    // One state must not become two, wherever the include that doubles it stands.
    for (k, a) in old.items.iter().enumerate() {
        let has = a.toks.iter().any(|t| matches!(t, Tok::S(x) if x == "static") || matches!(t, Tok::P { segs, bang: true, .. } if segs.last().unwrap() == "thread_local"));
        if let Some(n) = to[k]
            && has
            && new.extra_copies(n) > old.extra_copies(k)
        {
            rep.need(format!("static-twice {}", new.id(n)));
        }
    }
    for (n, _) in new.items.iter().enumerate().filter(|(n, _)| !hit.contains(n)) {
        rep.need(format!("added {} {}", new.items[n].kind, new.id(n)));
    }
    // Glob imports in the modules that received something.
    let mut dest = BTreeSet::new();
    for (k, a) in old.items.iter().enumerate() {
        if let Some(n) = to[k]
            && (a.file != new.items[n].file || a.inner != new.items[n].inner)
            && let Some(h) = new.first_home(n)
        {
            dest.insert(h.module);
        }
    }
    for m in dest {
        for u in new.modules[m].uses.iter().filter(|u| u.glob) {
            rep.needs.entry(format!("glob {} {}", new.module_name(m), u.segs.join("::"))).or_default();
        }
    }
    // Which programs compile each file: a test that loses its program is lost although its text stands.
    let homes = |t: &Tree| {
        let mut m: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for i in &t.items {
            let e = m.entry(i.file.clone()).or_default();
            i.homes.iter().for_each(|h| { e.insert(t.targets[h.target].file.clone()); });
        }
        m
    };
    let (oh, nh) = (homes(old), homes(new));
    for (f, a) in &oh {
        if let Some(b) = nh.get(f) {
            a.difference(b).for_each(|t| rep.need(format!("home {f} - {t}")));
            b.difference(a).for_each(|t| rep.need(format!("home {f} + {t}")));
        }
    }
    // Comments are no tokens. Report what went and came in the changed files.
    let count = |t: &Tree| {
        let mut m: BTreeMap<String, i64> = BTreeMap::new();
        for f in changed.iter().filter_map(|c| t.files.get(c).filter(|_| c.ends_with(".rs"))) {
            comments(f).into_iter().for_each(|l| *m.entry(l).or_default() += 1);
        }
        m
    };
    let (ca, cb) = (count(old), count(new));
    for (l, n) in &ca {
        let d = n - cb.get(l).unwrap_or(&0);
        if d > 0 {
            rep.info.push(format!("comment line gone ({d}x): {l}"));
        }
    }
    let came: i64 = cb.iter().map(|(l, n)| (n - ca.get(l).unwrap_or(&0)).max(0)).sum();
    rep.info.push(format!("comment lines new: {came}"));
    for (m, u) in list.maps.iter().zip(&used_maps) {
        let t = format!("map {} => {}: used {u} times", m.0.join("::"), m.1.join("::"));
        if *u == 0 { rep.red.push(format!("stale list entry: {t}")) } else { rep.info.push(t) }
    }
    if let Some(p) = &list.self_prefix {
        let t = format!("self-prefix {p}: used {prefixed} times");
        if prefixed == 0 { rep.red.push(format!("stale list entry: {t}")) } else { rep.info.push(t) }
    }
    for ((a, b), n) in &moves {
        rep.info.push(format!("moved {n}: {a} -> {b}"));
    }
    let moved: usize = moves.values().sum();
    rep.info.push(format!("items: {} before, {} after; {same} with equal tokens ({moved} moved), {edited} edited (NOT proven by this tool)", old.items.len(), new.items.len()));
    rep
}

/// `env!` and its kind, untargeted log calls and features in one item. `caller`: the item whose names are in scope.
fn place_words(t: &Tree, it: &Item, h: &crate::tree::Home, caller: usize) -> Vec<String> {
    const WORDS: [&str; 13] = [
        "env", "option_env", "module_path", "file", "line", "column", "include_str", "include_bytes", "include", "godot_error", "godot_warn",
        "godot_script_error", "concat_bytes",
    ];
    let mut out = vec![];
    for (i, tok) in it.toks.iter().enumerate() {
        let Tok::P { segs, bang, .. } = tok else { continue };
        let last = segs.last().unwrap().as_str();
        let after = |n: usize| it.toks.get(i + n).map(tok_text).unwrap_or_default();
        if *bang {
            // `!`, the bracket, then the first argument.
            if WORDS.contains(&last) {
                out.push(format!("{last}!({})", after(3).trim_matches('"').replace(' ', "_")));
            }
            let from_log = |s: &str| s.starts_with("log::") || s.starts_with("tracing::");
            let named = from_log(&segs.join("::"))
                || t.resolve_macro(caller, h, segs).iter().any(|(r, _)| matches!(r, R::Ext(e) if from_log(e)));
            if named && !(after(3) == "target" && after(4) == ":") {
                out.push(format!("{}!-without-target", segs.join("::")));
            }
        } else if last == "type_name" || last == "type_name_of_val" || (last == "caller" && segs.len() > 1) {
            out.push(last.into());
        } else if last == "feature" && after(1) == "=" {
            out.push(format!("feature={}", after(2).trim_matches('"')));
        }
    }
    out
}

/// What scripts, probes and source-reading tests may name as text: names that no longer exist, and files that lost items.
pub fn gone_from_place(old: &Tree, new: &Tree) -> Vec<String> {
    let left: HashSet<&str> = new.items.iter().map(|i| i.bare.as_str()).collect();
    let here: HashSet<(&str, &str)> = new.items.iter().map(|i| (i.file.as_str(), i.name.as_str())).collect();
    let mut v = BTreeSet::new();
    for i in &old.items {
        if ["fn", "member", "const", "static"].contains(&i.kind) && !left.contains(i.bare.as_str()) {
            v.insert(i.bare.clone());
        }
        if !here.contains(&(&i.file, &i.name)) {
            // `civ/src/lib.rs`; the bare file name too when the file is gone.
            let p: Vec<&str> = i.file.split('/').collect();
            v.insert(p[p.len().saturating_sub(3)..].join("/"));
            if !new.files.contains_key(&i.file) {
                v.insert(p[p.len() - 1].into());
            }
        }
    }
    v.into_iter().collect()
}

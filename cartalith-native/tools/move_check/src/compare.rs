//! Compares two trees item by item and says what the step list must hold.

use crate::tree::{Item, Meaning, R, Tok, Tree, Vis, comments, crate_of, deps, tok_text, unknown};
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
        const WORDS: [&str; 33] = [
            "deleted", "added", "edited", "doc", "name", "glob", "place", "static", "static-twice", "cfg", "feature", "home", "file",
            "meaning", "test", "testcopies", "visibility", "notcompiled", "edition", "rewritten",
            "unprefixed", "profile", "depfeatures", "testprogram", "trait", "value", "othertype", "two-places", "notests",
            "wider", "mod", "comment-gone", "testgone",
        ];
        let mut l = List::default();
        for (n, line) in text.lines().enumerate() {
            let (line, why) = line.split_once(" #").unwrap_or((line, ""));
            let line = line.trim();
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
                    // No item's tokens show the first three, and a deleted test shows nothing: each line must say why it is meant.
                    if ["wider", "mod", "comment-gone", "testgone"].contains(&w) && why.trim().is_empty() {
                        return Err(format!("list line {}: `{w}` needs its reason after ` #`", n + 1));
                    }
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
    /// The path after the step, and which `map` line says so.
    pub fn mapped(&self, segs: &[String]) -> Option<(usize, Vec<String>)> {
        // A single word is never mapped: it may be a local of the same name as the module.
        self.maps.iter().enumerate().find(|(_, (a, _))| segs.len() > 1 && segs.starts_with(a)).map(|(k, (a, b))| (k, [&b[..], &segs[a.len()..]].concat()))
    }
}

/// FNV-1a: eight characters that stand for a text too long for a list line. The same in every build, unlike the standard hasher.
pub fn fnv(s: &str) -> String {
    format!("{:08x}", s.bytes().fold(0x811c_9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193)))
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
    pub fn need(&mut self, line: String) {
        *self.needs.entry(line).or_default() += 1;
    }
    /// Settles the needs against the list. True: green.
    pub fn close(&mut self, list: &List, mine: impl Fn(&str) -> bool) -> bool {
        let mut left: BTreeSet<&String> = list.lines.iter().filter(|l| mine(l.split(' ').next().unwrap())).collect();
        let mut missing = vec![];
        for (n, c) in &self.needs {
            // Items that share one id (twins under opposite cfgs) are counted, so that one entry cannot hide a second.
            let counted = ["deleted", "added", "edited", "rewritten", "static", "static-twice", "doc", "place", "visibility", "meaning", "unprefixed", "value", "othertype", "wider", "comment-gone"].contains(&n.split(' ').next().unwrap());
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

/// Pairs of places of the tokens two texts share, and the stretches that differ.
type Diff = (Vec<(usize, usize)>, Vec<String>);
struct Align<'a> {
    list: &'a List,
}
impl Align<'_> {
    /// Ok: the same tokens but for mapped paths (the maps used are returned). Err: the first difference.
    fn tokens(&self, a: &Item, b: &Item) -> Result<Vec<usize>, String> {
        let dot = Tok::S(".".into());
        let (mut i, mut j) = (0, 0);
        let mut used = vec![];
        while i < a.toks.len() && j < b.toks.len() {
            let (x, y) = (&a.toks[i], &b.toks[j]);
            if x != y {
                let ok = match (x, y) {
                    (Tok::P { segs: s, bang: g, look: l }, Tok::P { segs: t, bang: h, look: m }) if g == h && l == m => match self.list.mapped(s) {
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
    fn same(&self, x: &Tok, y: &Tok) -> bool {
        x == y
            || match (x, y) {
                (Tok::P { segs: s, bang: g, look: l }, Tok::P { segs: t, bang: h, look: m }) => g == h && l == m && self.list.mapped(s).is_some_and(|(_, v)| v == *t),
                _ => false,
            }
    }
    /// The tokens two texts share, as pairs of places, and every stretch that differs, for reading. `None`: too different to line up.
    fn diff(&self, a: &Item, b: &Item) -> Option<Diff> {
        // `self.s.` counts as `self.` on both sides; `unprefixed` looks after the reads that were left out.
        let view = |t: &[Tok]| -> Vec<usize> {
            let is = |k: usize, s: &str| matches!(t.get(k), Some(Tok::S(x)) if x == s);
            let skip = |k: usize| self.list.self_prefix.as_ref().is_some_and(|p| k >= 2 && is(k - 2, "self") && is(k - 1, ".") && is(k, p) && is(k + 1, "."));
            (0..t.len()).filter(|&k| !skip(k) && !(k > 0 && skip(k - 1))).collect()
        };
        let (va, vb) = (view(&a.toks), view(&b.toks));
        let eq = |i: usize, j: usize| self.same(&a.toks[va[i]], &b.toks[vb[j]]);
        let (n, m) = (va.len(), vb.len());
        // Myers: `v[k]` is how far down `a` the best path on diagonal `k` has come after `d` edits.
        const MOST: usize = 1500;
        let mid = MOST as isize + 1;
        let mut v = vec![0usize; 2 * MOST + 3];
        let mut trace: Vec<Vec<usize>> = vec![];
        let mut end = None;
        'out: for d in 0..=MOST as isize {
            trace.push(v[(mid - d - 1) as usize..=(mid + d + 1) as usize].to_vec());
            for k in (-d..=d).step_by(2) {
                let at = |k: isize| v[(mid + k) as usize];
                let mut i = if k == -d || (k != d && at(k - 1) < at(k + 1)) { at(k + 1) } else { at(k - 1) + 1 };
                let mut j = i as isize - k;
                while i < n && j >= 0 && (j as usize) < m && eq(i, j as usize) {
                    i += 1;
                    j += 1;
                }
                v[(mid + k) as usize] = i;
                if i >= n && j >= m as isize {
                    end = Some(d);
                    break 'out;
                }
            }
        }
        let mut d = end?;
        let (mut i, mut j) = (n as isize, m as isize);
        let mut pairs = vec![];
        while d >= 0 {
            let t = &trace[d as usize];
            let at = |k: isize| t[(k + d + 1) as usize] as isize;
            let k = i - j;
            let down = k == -d || (k != d && at(k - 1) < at(k + 1));
            let (pi, pk) = if d == 0 { (0, 0) } else if down { (at(k + 1), k + 1) } else { (at(k - 1), k - 1) };
            let pj = pi - pk;
            while i > pi && j > pj && i > 0 && j > 0 && eq(i as usize - 1, j as usize - 1) {
                i -= 1;
                j -= 1;
                pairs.push((va[i as usize], vb[j as usize]));
            }
            (i, j) = (pi, pj);
            d -= 1;
        }
        pairs.reverse();
        // Differences with fewer than four equal tokens between them are one, for a person.
        let mut out = vec![];
        let (mut i, mut j) = (0, 0);
        let mut open: Option<((usize, usize), (usize, usize))> = None;
        let near = |t: &[Tok], a: usize, b: usize| t[a.saturating_sub(4)..(b + 4).min(t.len())].iter().map(tok_text).collect::<Vec<_>>().join(" ");
        for &(x, y) in pairs.iter().chain([&(a.toks.len(), b.toks.len())]) {
            if x > i || y > j {
                // Only what the view did not leave out.
                let real = (i..x).any(|k| va.binary_search(&k).is_ok()) || (j..y).any(|k| vb.binary_search(&k).is_ok());
                if real {
                    open = match open {
                        Some((s, e)) if i - e.0 < 4 => Some((s, (x, y))),
                        Some((s, e)) => {
                            out.push(format!("`{}` became `{}`", near(&a.toks, s.0, e.0), near(&b.toks, s.1, e.1)));
                            Some(((i, j), (x, y)))
                        }
                        None => Some(((i, j), (x, y))),
                    };
                }
            }
            (i, j) = (x + 1, y + 1);
        }
        if let Some((s, e)) = open {
            out.push(format!("`{}` became `{}`", near(&a.toks, s.0, e.0), near(&b.toks, s.1, e.1)));
        }
        Some((pairs, out))
    }
}

/// Whether `segs` leads to a module or a crate of ours from anywhere in the tree.
fn is_module(t: &Tree, segs: &[String]) -> bool {
    (0..t.modules.len()).any(|m| t.module_at(m, segs))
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
    // `tokens` stops at the first difference, so asking it for every pair is cheap.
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

/// The workspace's own manifest.
pub const ROOT: &str = "cartalith-native/Cargo.toml";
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
    for (a, b) in &list.maps {
        for (t, s) in [(old, a), (new, b)] {
            if !is_module(t, s) {
                rep.red.push(format!("map {} => {}: `{}` is no module or crate of ours", a.join("::"), b.join("::"), s.join("::")));
            }
        }
    }
    let to = pair(old, new, &al);
    let mut from: Vec<Option<usize>> = vec![None; new.items.len()];
    to.iter().enumerate().for_each(|(k, n)| n.iter().for_each(|n| from[*n] = Some(k)));
    let hit: HashSet<usize> = to.iter().flatten().copied().collect();
    let mut used_maps = vec![0; list.maps.len()];
    let mut prefixed = 0;
    let mut edits: Vec<(usize, usize)> = vec![];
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
        // The places of the tokens both texts have; `None`: all of them, one for one.
        let mut shared: Option<HashMap<usize, usize>> = None;
        match al.tokens(a, b) {
            Ok(u) => {
                for m in u {
                    if m == usize::MAX { prefixed += 1 } else { used_maps[m] += 1 }
                }
                same += 1;
            }
            Err(e) => {
                edited += 1;
                edits.push((k, n));
                let head = format!("{id} (line {}, was {}:{})", b.line, old.id(k), a.line);
                if let Some((pairs, diffs)) = al.diff(a, b) {
                    // The number and the sum over the differences are part of the line: no other edit fits behind it.
                    rep.need(format!("edited {id} {} difference{} {}", diffs.len(), if diffs.len() == 1 { "" } else { "s" }, fnv(&diffs.join("\n"))));
                    rep.info.extend(diffs.iter().map(|d| format!("edited {head}: {d}")));
                    for &(i, j) in &pairs {
                        if let (Tok::P { segs, .. }, true) = (&a.toks[i], a.toks[i] != b.toks[j])
                            && let Some((m, _)) = list.mapped(segs)
                        {
                            used_maps[m] += 1;
                        }
                    }
                    shared = Some(pairs.into_iter().collect());
                } else {
                    rep.need(format!("rewritten {id}"));
                    rep.info.push(format!("rewritten {head}: too different to compare, read all of it; it starts to differ at {e}"));
                    shared = Some(HashMap::new());
                }
            }
        }
        if a.docs != b.docs {
            rep.need(format!("doc {id}"));
            let lines = |i: &Item| i.docs.iter().flat_map(|d| d.lines()).map(|l| l.trim().to_string()).collect::<Vec<_>>();
            let (x, y) = (lines(a), lines(b));
            x.iter().filter(|l| !y.contains(l)).for_each(|l| rep.info.push(format!("doc {id}: - {l}")));
            y.iter().filter(|l| !x.contains(l)).for_each(|l| rep.info.push(format!("doc {id}: + {l}")));
            if x.iter().all(|l| y.contains(l)) && y.iter().all(|l| x.contains(l)) {
                rep.info.push(format!("doc {id}: the same lines in another order, number or layout"));
            }
        }
        // Visibility: wider only. By name: an edit may add a field.
        for x in &a.vis {
            let Some(y) = b.vis.iter().find(|y| y.0 == x.0) else { continue };
            let part = if x.0.is_empty() { String::new() } else { format!(" field {}", x.0) };
            if y.1 < x.1 {
                rep.red.push(format!("visibility narrowed: {id}{part}: {:?} to {:?}", x.1, y.1));
            } else if y.1 > x.1 {
                rep.need(format!("wider {id}{part}: {:?} to {:?}", x.1, y.1));
                // An inherent method wins over a trait's as soon as it is seen.
                if b.kind == "member" && !b.name.starts_with('<') && new.trait_with(&b.bare) {
                    rep.need(format!("visibility {id}"));
                    rep.info.push(format!("  and a trait of ours has a `{}` as well: a call that meant the trait's may mean this one now", b.bare));
                }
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
        // A program that compiles the file before and after, under another module: `super::` leads somewhere else there.
        for x in a.homes.iter().filter(|x| x.target != ha.target && !homes.iter().any(|h| std::ptr::eq(h.0, *x))).collect::<Vec<_>>() {
            let file = &old.targets[x.target].file;
            if let Some(y) = b.homes.iter().find(|y| new.targets[y.target].file == *file && !std::ptr::eq(*y, hb) && !homes.iter().any(|h| std::ptr::eq(h.1, *y))) {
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
            type Named = (Option<usize>, String, Meaning);
            let own = |v: &[Named]| v.iter().take_while(|x| x.0.is_some()).count();
            let both: Vec<(&Named, &Named)> = match &shared {
                None if na.len() == nb.len() => na.iter().zip(&nb).collect(),
                None => {
                    rep.red.push(format!("it calls other macros than before: {id}"));
                    na[..own(&na)].iter().zip(&nb).collect()
                }
                // An edited item: the names whose tokens stand in both texts, and what strings, macros and methods name in both.
                Some(at) => {
                    let place: HashMap<usize, &Named> = nb[..own(&nb)].iter().map(|x| (x.0.unwrap(), x)).collect();
                    let word: HashMap<&str, &Named> = nb[own(&nb)..].iter().map(|x| (x.1.as_str(), x)).collect();
                    let mine = na[..own(&na)].iter().filter_map(|x| Some((x, *place.get(at.get(&x.0?)?)?)));
                    mine.chain(na[own(&na)..].iter().filter_map(|x| Some((x, *word.get(x.1.as_str())?)))).collect()
                }
            };
            for ((_, w, ma), (_, w2, mb)) in both {
                let (ca, cb) = (carry(ma), tell(mb));
                let bare = w.trim_start_matches("(macro) ").trim_matches('"').trim_end_matches(['!', '(', ')', ':']);
                if ca != cb {
                    if !stays_local(a, w, bare, (old, ma), (new, mb)) && said.insert(w.clone()) {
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
                            // It came along from the same file: that it is the same one is what `ca == cb` just said.
                            let along = from[*s].is_some_and(|o| old.items[o].file == a.file) && leaf.file == b.file && a.file != b.file;
                            if !along && leaf.kind != "member" && defined.get(name).is_some_and(|c| *c > 1) && said.insert(format!("{name}@{s}")) {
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
                // `test` is on for one crate at a time: the one whose tests run.
                let prog = |t: &Tree, h: &crate::tree::Home| (t.targets[h.target].krate.clone(), t.targets[h.target].kind);
                if w.starts_with("cfg") && prog(old, ha) == prog(new, hb) {
                    continue;
                }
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
            for c in b.homes[0].ctx.iter().filter(|c| c.contains("test") && !["cfg(test)", "test"].contains(&c.as_str())) {
                rep.need(format!("place {id} {c}"));
            }
            if new.files.get(ROOT).is_some_and(|t| t.lines().any(|l| l.starts_with("[profile.") && l.contains(".package."))) {
                rep.needs.entry(format!("profile {} => {}", crate_of(&a.file), crate_of(&b.file))).or_default();
            }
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
    // A type's name holds the place where it stands: who prints one may print another after any move.
    if !moves.is_empty() {
        for (n, b) in new.items.iter().enumerate() {
            let stays = from[n].is_some_and(|o| old.items[o].file == b.file && old.items[o].inner == b.inner);
            if stays && b.toks.iter().any(|t| matches!(t, Tok::P { segs, look: true, .. } if segs.last().unwrap().starts_with("type_name"))) {
                rep.need(format!("place {} type_name", new.id(n)));
            }
        }
    }
    crate::state::start_values(old, new, list, &to, &edits, &mut rep);
    crate::state::other_types(old, new, &to, &mut rep);
    crate::state::two_places(old, new, list, &mut rep);
    // Features unify: what one manifest switches on is on for the whole build.
    let on = |t: &Tree| {
        let mut m: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (f, text) in t.files.iter().filter(|(f, _)| f.ends_with("Cargo.toml")) {
            for (d, v, kind) in deps(text) {
                let ours = v.contains("path=") && f != ROOT;
                let e = m.entry(format!("{kind}{d}")).or_default();
                match (v.contains("default-features=false"), ours) {
                    (false, false) => drop(e.insert("default".into())),
                    (true, true) => drop(e.insert("no-default".into())),
                    _ => {}
                }
                if let Some((_, l)) = v.split_once("features=[") {
                    e.extend(l.split(']').next().unwrap().split(',').map(|x| x.trim_matches('"').to_string()).filter(|x| !x.is_empty()));
                }
            }
            // `[features] default = ["x/y"]` switches `y` of `x` on as well.
            let own = text.split("\n[").filter(|s| s.trim_start_matches('[').starts_with("features]")).flat_map(|s| s.split('"').skip(1).step_by(2));
            for (d, y) in own.filter_map(|w| w.split_once('/')) {
                m.entry(d.trim_end_matches('?').into()).or_default().insert(y.into());
            }
        }
        m.retain(|_, s| !s.is_empty());
        m
    };
    let (fa, fb) = (on(old), on(new));
    // A crate that no longer runs its tests, or never did.
    for (f, text) in new.files.iter().filter(|(f, _)| f.ends_with("/Cargo.toml") && *f != ROOT) {
        let off = |t: &str| t.lines().map(|l| l.split('#').next().unwrap().replace(' ', "")).filter(|l| ["test=false", "harness=false", "autotests=false", "doctest=false"].contains(&l.trim())).count();
        if off(text) > old.files.get(f).map_or(0, |t| off(t)) {
            rep.need(format!("notests {}", crate_of(f)));
        }
    }
    for d in fa.keys().chain(fb.keys()).collect::<BTreeSet<_>>() {
        let j = |s: Option<&BTreeSet<String>>| s.map_or("none".into(), |s| s.iter().cloned().collect::<Vec<_>>().join(","));
        if fa.get(d) != fb.get(d) {
            rep.need(format!("depfeatures {d} {} => {}", j(fa.get(d)), j(fb.get(d))));
        }
    }
    // Glob imports in the modules that received something.
    let mut dest = BTreeSet::new();
    let mut lost: BTreeSet<String> = BTreeSet::new();
    let mut places: BTreeSet<(usize, usize)> = BTreeSet::new();
    let known: HashMap<String, usize> = (0..old.modules.len()).map(|m| (old.module_name(m), m)).collect();
    for (k, a) in old.items.iter().enumerate() {
        if let Some(n) = to[k]
            && (a.file != new.items[n].file || a.inner != new.items[n].inner)
            && let Some(h) = new.first_home(n)
        {
            dest.insert(h.module);
            // An outside glob it leaves behind: what came from it may be a name of the prelude now (`Result` of `std::fmt`).
            if let Some(o) = old.first_home(k) {
                places.insert((o.module, h.module));
                let (x, y) = (old.globs_from_outside(o.module), new.globs_from_outside(h.module));
                lost.extend(x.difference(&y).map(|g| format!("glob {} - {g}", new.module_name(h.module))));
            }
        }
    }
    // And in those whose own globs changed, although nothing moved there.
    for m in 0..new.modules.len() {
        if let Some(&o) = known.get(&new.module_name(m)) {
            places.insert((o, m));
            let g = |t: &Tree, m: usize| t.modules[m].uses.iter().filter(|u| u.glob).map(|u| u.segs.join("::")).collect::<BTreeSet<_>>();
            let (x, y) = (g(old, o), g(new, m));
            lost.extend(y.difference(&x).map(|g| format!("glob {} {g}", new.module_name(m))));
            lost.extend(old.globs_from_outside(o).difference(&new.globs_from_outside(m)).map(|g| format!("glob {} - {g}", new.module_name(m))));
        }
    }
    // An import from outside that no item there names is a trait at work: `write!` means `io::Write` now and meant `fmt::Write`.
    // The names of the standard traits that have methods are taken for one although an item there names them.
    const TRAITS: [&str; 12] = ["Write", "Read", "BufRead", "Seek", "Hash", "Hasher", "BuildHasher", "FromStr", "Borrow", "BorrowMut", "Any", "Error"];
    let silent = |t: &Tree, m: usize, path: &str, alias: &str, mine: &dyn Fn(usize) -> bool| {
        let sure = TRAITS.contains(&path.rsplit("::").next().unwrap());
        !t.items.iter().enumerate().any(|(k, i)| (!sure || mine(k)) && i.homes.iter().any(|h| h.module == m) && i.toks.iter().any(|t| matches!(t, Tok::P { segs, .. } if segs[0] == alias)))
    };
    for (o, m) in places {
        let (was, now) = (old.imports_from_outside(o), new.imports_from_outside(m));
        let without = |x: &BTreeSet<(String, String)>, y: &BTreeSet<(String, String)>| x.iter().filter(|x| !y.iter().any(|y| x.0 == y.0)).cloned().collect::<Vec<_>>();
        // Only what came here from there, and calls something that a trait could give.
        let came = |n: usize| from[n].is_some_and(|k| old.first_home(k).is_some_and(|h| h.module == o)) && new.first_home(n).is_some_and(|h| h.module == m);
        let calls = |i: &Item| i.toks.windows(3).any(|w| matches!(w, [Tok::S(d), _, Tok::S(p)] if d == "." && (p == "(" || p == "::"))) || i.toks.iter().any(|t| matches!(t, Tok::P { segs, bang: true, .. } if segs.last().unwrap().starts_with("write")));
        for (path, alias) in without(&now, &was) {
            if silent(new, m, &path, &alias, &came) {
                lost.insert(format!("trait {} {path}", new.module_name(m)));
            }
        }
        if !(0..new.items.len()).any(|n| came(n) && calls(&new.items[n])) {
            continue;
        }
        for (path, alias) in without(&was, &now) {
            if silent(old, o, &path, &alias, &|k| to[k].is_some_and(came)) {
                lost.insert(format!("trait {} - {path}", new.module_name(m)));
            }
        }
    }
    for l in lost {
        rep.needs.entry(l).or_default();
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
    // A `mod` line that came, went or changed its word: `pub` opens new paths, and no item's text shows it. A crate or
    // test program's root has no `mod` line.
    let mods = |t: &Tree| (0..t.modules.len()).filter(|&m| !t.modules[m].path.is_empty()).map(|m| format!("{} {:?}", t.module_name(m), t.modules[m].vis)).collect::<BTreeSet<_>>();
    let (x, y) = (mods(old), mods(new));
    x.difference(&y).for_each(|m| rep.need(format!("mod - {m}")));
    y.difference(&x).for_each(|m| rep.need(format!("mod + {m}")));
    // Comments are no tokens. What went from the changed files wants a line each, by the sum of its text (a comment may
    // itself hold ` #`, which ends a list line). A line that stands elsewhere in the changed files cancels out.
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
            let sum = fnv(l);
            rep.info.push(format!("comment line gone ({d}x) {sum}: {l}"));
            (0..d).for_each(|_| rep.need(format!("comment-gone {sum}")));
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

/// The outside globs a name can come from; `None` when it has any other meaning.
fn outside_globs(m: &Meaning) -> Option<BTreeSet<&str>> {
    match m.iter().collect::<Vec<_>>()[..] {
        [] => Some(BTreeSet::new()),
        [(R::Ext(e), c)] if c.is_empty() => e.strip_suffix("::*").map(|e| e.split("::*or").collect()),
        _ => None,
    }
}

/// Whether a name whose surroundings changed is still the item's own local one. The compiler proves it only where nothing else could
/// have taken its place without an error: a function, a type or a module that came or went. A constant, a static, a unit struct or a
/// variant turns a pattern into a comparison when it comes and into a binding that takes everything when it goes; and a call, a name
/// of the prelude or a name from an outside glob compiles either way. Those are never taken for local.
fn stays_local(it: &Item, w: &str, bare: &str, (ta, ma): (&Tree, &Meaning), (tb, mb): (&Tree, &Meaning)) -> bool {
    let small = bare.starts_with(|c: char| c.is_lowercase() || c == '_');
    let prelude = ["drop", "size_of", "size_of_val", "align_of", "align_of_val"].contains(&bare) || PRELUDE.contains(&format!(" {bare} "));
    // Only outside globs on both sides, or nothing.
    if let (Some(x), Some(y)) = (outside_globs(ma), outside_globs(mb))
        && !prelude
    {
        // What an outside glob gave does not compile without it; it can only be another now when another glob came at the same time.
        // A capitalised name is not so safe: in a pattern it turns into a binding.
        let swapped = !x.is_subset(&y) && !y.is_subset(&x);
        let bound = it.bound.contains(bare) && !w.ends_with("()") && !w.starts_with("(macro) ");
        return if small { bound || !swapped } else { !it.bound.contains(bare) && !x.is_empty() && x.is_subset(&y) };
    }
    // `a::*` became `a::Name`, or the other way round.
    let one = |g: &Meaning, e: &Meaning| {
        outside_globs(g).is_some_and(|g| e.len() == 1 && matches!(e.first(), Some((R::Ext(e), c)) if c.is_empty() && g.iter().any(|g| *e == format!("{g}::{bare}"))))
    };
    if one(ma, mb) || one(mb, ma) {
        return true;
    }
    let glob = |m: &Meaning| m.iter().any(|(r, _)| matches!(r, R::Ext(e) if e.ends_with("::*")));
    let soft = |t: &Tree, m: &Meaning| {
        m.iter().all(|(r, _)| match r {
            R::Def(s, _) => ["fn", "extern", "type", "trait", "union", "macro_rules"].contains(&t.items[*s].kind),
            R::Mod(_) => true,
            R::Ext(e) => small && e.ends_with("::*"),
        })
    };
    // Something of ours on one side, on the other nothing. Outside globs count as nothing only while no name of ours is in play: the
    // `glob` lines tell of them.
    let nothing = |m: &Meaning, other: &Meaning| m.is_empty() || (glob(m) && (other.is_empty() || glob(other)));
    it.bound.contains(bare)
        && !w.starts_with("(macro) ")
        && !w.ends_with("()")
        && !prelude
        && soft(ta, ma)
        && soft(tb, mb)
        && (nothing(ma, mb) || nothing(mb, ma))
}

/// `env!` and its kind, untargeted log calls and features in one item. `caller`: the item whose names are in scope.
fn place_words(t: &Tree, it: &Item, h: &crate::tree::Home, caller: usize) -> Vec<String> {
    const WORDS: [&str; 13] = [
        "env", "option_env", "module_path", "file", "line", "column", "include_str", "include_bytes", "include", "godot_error", "godot_warn",
        "godot_script_error", "concat_bytes",
    ];
    let mut out = vec![];
    for (i, tok) in it.toks.iter().enumerate() {
        let Tok::P { segs, bang, look: true } = tok else { continue };
        let last = segs.last().unwrap().as_str();
        let after = |n: usize| it.toks.get(i + n).map(tok_text).unwrap_or_default();
        if last == "cfg" || last == "cfg_attr" {
            let from = i + 1 + *bang as usize;
            let mut deep = 0;
            let mut text = String::new();
            for t in it.toks.iter().skip(from).map(tok_text) {
                deep += (t == "(") as i32 - (t == ")") as i32;
                text += &t;
                if deep == 0 {
                    break;
                }
            }
            // `cfg_attr(not(test), allow(..))` is a lint, nothing else.
            let lint = last == "cfg_attr" && [",allow(", ",expect(", ",warn(", ",deny("].iter().any(|l| text.contains(l));
            if !lint && text.split(|c: char| !c.is_alphanumeric() && c != '_').any(|p| p == "test") {
                out.push(format!("{last}{text}"));
            }
        }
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
        } else if ["var", "var_os"].contains(&last) && after(1) == "(" && after(2).starts_with("\"CARGO_") {
            out.push(format!("env({})", after(2).trim_matches('"')));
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

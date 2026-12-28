//! What `compare` cannot see item by item when the fields of a struct move into another struct (T5): a field that stays behind as
//! well, a start value that changes on the way, and a helper whose `self.x` means another type's `x` now.

use crate::compare::{List, Report, fnv};
use crate::tree::{Item, R, Tok, Tree, crate_of, tok_text};
use std::collections::{BTreeMap, BTreeSet};

fn is(t: &[Tok], k: usize, s: &str) -> bool {
    matches!(t.get(k), Some(Tok::S(x)) if x == s)
}
/// Every `name: value` that stands directly in braces: a field of a struct, or of a struct expression. The name and the places of its
/// value, the values inside it included. `..base` has the name `..`. A shorthand `n,` is not seen: a value that becomes one is "gone".
fn fields(t: &[Tok]) -> Vec<(String, std::ops::Range<usize>)> {
    let mut out = vec![];
    // The open brackets: whether it is `{`, and the field that is open in it: name, start, open `<` since then.
    type Open = (bool, Option<(String, usize, i32)>);
    let mut at: Vec<Open> = vec![];
    let field = |k: usize| matches!(&t[k], Tok::P { segs, look: false, .. } if segs.len() == 1) && is(t, k + 1, ":");
    let base = |k: usize| is(t, k, "..") && k > 0 && (is(t, k - 1, "{") || is(t, k - 1, ","));
    for k in 0..t.len() {
        if let Tok::S(s) = &t[k] {
            match s.as_str() {
                "{" | "(" | "[" => {
                    at.push((s == "{", None));
                    continue;
                }
                "}" | ")" | "]" => {
                    if let Some((_, Some((n, from, _)))) = at.pop() {
                        out.push((n, from..k));
                    }
                    continue;
                }
                _ => {}
            }
        }
        let Some((true, open)) = at.last_mut() else { continue };
        if let Some((n, from, angle)) = open {
            *angle += is(t, k, "<") as i32 - is(t, k, ">") as i32;
            // The comma ends the value, unless it stands between the types of `M<u8, u8>`.
            let next = k + 1 < t.len() && (field(k + 1) || is(t, k + 1, "#") || is(t, k + 1, "}") || base(k + 1));
            if is(t, k, ",") && (next || *angle <= 0) {
                out.push((std::mem::take(n), *from..k));
                *open = None;
            }
        } else if k > 0 && ["{", ",", "]"].iter().any(|s| is(t, k - 1, s)) {
            if field(k) {
                *open = Some((tok_text(&t[k]), k + 2, 0));
            } else if base(k) && !is(t, k + 1, "}") {
                *open = Some(("..".into(), k + 1, 0));
            }
        }
    }
    out
}

/// The fields of an item with the text of their values. What a struct expression inside a value gives its own fields is left out there
/// and stands on its own: a value that goes from `W { n: 1 }` into `W { s: S { n: 1 } }` is still `n: 1`.
fn values(i: &Item, list: &List, old: bool) -> Vec<(String, String)> {
    let f = fields(&i.toks);
    f.iter()
        .map(|(n, r)| {
            let own = |k: &usize| !f.iter().any(|(_, x)| x.start > r.start && x.end <= r.end && (x.start - 2..x.end).contains(k));
            let mut v: Vec<String> = vec![];
            let mut k = r.start;
            while k < r.end {
                if is(&i.toks, k, "self") && list.self_prefix.as_ref().is_some_and(|p| is(&i.toks, k + 1, ".") && is(&i.toks, k + 2, p) && is(&i.toks, k + 3, ".")) {
                    v.push("self".into());
                    k += 3;
                    continue;
                }
                if own(&k) {
                    v.push(match &i.toks[k] {
                        Tok::P { segs, bang, .. } if old && list.mapped(segs).is_some() => format!("{}{}", list.mapped(segs).unwrap().1.join("::"), if *bang { "!" } else { "" }),
                        t => tok_text(t),
                    });
                }
                k += 1;
            }
            // One line, without ` #`, which starts a comment in a list, and short enough to read.
            let v = v.join(" ").split_whitespace().collect::<Vec<_>>().join(" ").replace(", }", "}").replace(" #", "#");
            let short: String = v.chars().take(120).collect();
            (n.clone(), if short == v { v } else { format!("{short}... {}", fnv(&v)) })
        })
        .collect()
}

/// Every start value (and every field's type) that is not what it was. `edited`: the pairs whose texts differ; `to`: all pairs.
pub fn start_values(old: &Tree, new: &Tree, list: &List, to: &[Option<usize>], edited: &[(usize, usize)], rep: &mut Report) {
    // Name, value, the item, and whether that item stands on both sides.
    type Left = Vec<(String, String, String, bool)>;
    let (mut gone, mut came): (Left, Left) = (vec![], vec![]);
    let add = |to: &mut Left, t: &Tree, k: usize, both: bool, is_old: bool| to.extend(values(&t.items[k], list, is_old).into_iter().filter(|v| !v.1.is_empty()).map(|(n, v)| (n, v, t.id(k), both)));
    // First within one item: equal ones go, then a name that is left on both sides has changed its value.
    let settle = |x: &mut Left, y: &mut Left, equal: bool, rep: &mut Report| {
        x.retain(|a| {
            let Some(p) = y.iter().position(|b| a.0 == b.0 && (!equal || a.1 == b.1)) else { return true };
            let b = y.remove(p);
            if !equal {
                let place = if a.2 == b.2 || a.3 { String::new() } else { format!(" in {}", b.2) };
                rep.need(format!("value {} {}: {} => {}{place}", a.2, a.0, a.1, b.1));
            }
            false
        });
    };
    for &(k, n) in edited {
        let (mut x, mut y): (Left, Left) = (vec![], vec![]);
        add(&mut x, old, k, true, true);
        add(&mut y, new, n, true, false);
        settle(&mut x, &mut y, true, rep);
        // Its id may be another one now; within one pair that is no news.
        let id = new.id(n);
        x.iter_mut().for_each(|a| a.2.clone_from(&id));
        settle(&mut x, &mut y, false, rep);
        gone.extend(x);
        came.extend(y);
    }
    let hit: BTreeSet<usize> = to.iter().flatten().copied().collect();
    (0..old.items.len()).filter(|k| to[*k].is_none()).for_each(|k| add(&mut gone, old, k, false, true));
    (0..new.items.len()).filter(|n| !hit.contains(n)).for_each(|n| add(&mut came, new, n, false, false));
    settle(&mut gone, &mut came, true, rep);
    gone.iter_mut().for_each(|a| a.3 = false);
    settle(&mut gone, &mut came, false, rep);
    let edited: BTreeSet<String> = edited.iter().map(|x| new.id(x.1)).collect();
    for (n, v, id, _) in gone.into_iter().filter(|x| edited.contains(&x.2)) {
        rep.need(format!("value {id} {n}: {v} => (gone)"));
    }
    for (n, v, id, _) in came.into_iter().filter(|x| x.3 && Some(&x.0) != list.self_prefix.as_ref()) {
        rep.need(format!("value {id} {n}: (new) => {v}"));
    }
}

/// The type a member belongs to: the crate and the name. An inherent `impl` cannot stand in another crate than its type.
fn owner(i: &Item) -> Option<(&str, &str)> {
    let t = i.name.strip_suffix(&i.bare)?.strip_suffix("::")?;
    (i.kind == "member").then(|| (crate_of(&i.file), t.trim_start_matches('<').rsplit("_for_").next().unwrap().trim_end_matches('>')))
}
/// The names of the fields of every struct, by crate and name.
fn structs(t: &Tree) -> BTreeMap<(&str, &str), BTreeSet<String>> {
    let mut m: BTreeMap<(&str, &str), BTreeSet<String>> = BTreeMap::new();
    for i in t.items.iter().filter(|i| i.kind == "struct") {
        m.entry((crate_of(&i.file), &i.bare)).or_default().extend(fields(&i.toks).into_iter().map(|f| f.0));
    }
    m
}
/// `self.x` (`x`), `self.x(` (`x()`) and `Self::X` in an item.
fn own_uses(i: &Item) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (k, t) in i.toks.iter().enumerate() {
        match t {
            Tok::S(s) if s == "self" && is(&i.toks, k + 1, ".") && k + 2 < i.toks.len() => {
                out.insert(format!("{}{}", tok_text(&i.toks[k + 2]), if is(&i.toks, k + 3, "(") { "()" } else { "" }));
            }
            Tok::P { segs, .. } if segs.len() > 1 && segs[0] == "Self" => drop(out.insert(segs[1].clone())),
            _ => {}
        }
    }
    out
}

/// A method that changed its type and uses a name both types have.
pub fn other_types(old: &Tree, new: &Tree, to: &[Option<usize>], rep: &mut Report) {
    let member = |t: &Tree, o: (&str, &str), x: &str| {
        // An own method wins over a trait's.
        let v: Vec<usize> = (0..t.items.len()).filter(|&k| t.items[k].bare == x && owner(&t.items[k]) == Some(o)).collect();
        v.iter().copied().find(|&k| !t.items[k].name.starts_with('<')).or(v.first().copied())
    };
    let (so, sn) = (structs(old), structs(new));
    let has = |s: &BTreeMap<(&str, &str), BTreeSet<String>>, o: (&str, &str), x: &str| s.get(&o).is_some_and(|f| f.contains(x));
    for (k, a) in old.items.iter().enumerate() {
        let Some(n) = to[k] else { continue };
        let b = &new.items[n];
        let (Some(w), Some(s)) = (owner(a), owner(b)) else { continue };
        if w.1 == s.1 {
            continue;
        }
        let id = new.id(n);
        for x in own_uses(a).intersection(&own_uses(b)) {
            let bare = x.trim_end_matches("()");
            let other = match (member(old, w, bare), member(new, s, bare)) {
                (Some(p), Some(q)) => to[p] != Some(q),
                (None, Some(_)) => true,
                // A field: it came along when only one of the two types has it, before and after.
                _ => has(&so, w, bare) && has(&sn, s, bare) && (has(&so, s, bare) || has(&sn, w, bare)),
            };
            if other {
                rep.need(format!("othertype {id} {x}"));
                rep.info.push(format!("othertype {id}: `{x}` was {}'s and is {}'s", w.1, s.1));
            }
        }
        // Who still calls it on the old type gets the trait's now, without an error.
        if !a.name.starts_with('<') && new.items.iter().any(|i| i.bare == a.bare && i.name.starts_with('<') && owner(i).is_some_and(|o| o.1 == w.1)) {
            rep.need(format!("othertype {id} leaves-{}-with-a-trait's", w.1));
        }
    }
}

/// A field that stands in a struct and also in a struct that one of its fields holds: who reads the outer one compiles, and reads
/// another value. Said when it is new, and always where the step brought reads through the field of `self-prefix`.
pub fn two_places(old: &Tree, new: &Tree, list: &List, rep: &mut Report) {
    // (outer, field that holds, inner, the name both have)
    let twice = |t: &Tree| {
        let s = structs(t);
        let (mut out, mut held): (BTreeSet<[String; 4]>, BTreeSet<String>) = (BTreeSet::new(), BTreeSet::new());
        for (k, i) in t.items.iter().enumerate().filter(|(_, i)| i.kind == "struct") {
            let Some(h) = t.first_home(k) else { continue };
            let names = t.names(k, h);
            for (f, r) in fields(&i.toks) {
                for (d, _) in names.iter().filter(|x| x.0.is_some_and(|p| r.contains(&p))).flat_map(|x| &x.2) {
                    let R::Def(d, _) = d else { continue };
                    let d = &t.items[*d];
                    // Itself through a box, or behind another type: only the field of `self-prefix` is followed there.
                    if d.kind != "struct" || (r.len() > 1 && Some(&f) != list.self_prefix.as_ref()) {
                        continue;
                    }
                    held.insert(f.clone());
                    let (Some(x), Some(y)) = (s.get(&(crate_of(&i.file), i.bare.as_str())), s.get(&(crate_of(&d.file), d.bare.as_str()))) else { continue };
                    out.extend(x.intersection(y).map(|n| [i.bare.clone(), f.clone(), d.bare.clone(), n.clone()]));
                }
            }
        }
        (out, held)
    };
    let ((was, _), (now, held)) = (twice(old), twice(new));
    // Every `self.x`: whether it goes through the field of `self-prefix`, and the name.
    let reads = |i: &Item| -> Vec<(bool, String)> {
        let s = |k: usize| i.toks.get(k).map(tok_text).unwrap_or_default();
        let through = |k: usize| list.self_prefix.as_ref().is_some_and(|p| s(k + 2) == *p && s(k + 3) == ".");
        (0..i.toks.len())
            .filter(|&k| s(k) == "self" && s(k + 1) == ".")
            .map(|k| if through(k) { (true, k + 4) } else { (false, k + 2) })
            .map(|(y, k)| (y, format!("{}{}", s(k), if s(k + 1) == "(" { "()" } else { "" })))
            .collect()
    };
    let count = |t: &Tree, w: &str| t.items.iter().filter(|i| owner(i).is_some_and(|o| o.1 == w)).flat_map(reads).filter(|r| r.0).count();
    for x in &now {
        if !was.contains(x) || (Some(&x[1]) == list.self_prefix.as_ref() && count(new, &x[0]) > count(old, &x[0])) {
            rep.need(format!("two-places {} in {} and {}", x[3], x[0], x[2]));
        }
    }
    if let Some(p) = list.self_prefix.as_ref().filter(|p| !held.contains(*p)) {
        rep.red.push(format!("self-prefix {p}: no struct has a field `{p}` that holds a struct of ours"));
    }
    // A field or method that is read through the new field somewhere is read so everywhere in that type, in all its files.
    if list.self_prefix.is_none() {
        return;
    }
    let through: BTreeSet<_> = new.items.iter().flat_map(|i| reads(i).into_iter().filter(|r| r.0).map(|r| (owner(i), r.1)).collect::<Vec<_>>()).collect();
    for (n, i) in new.items.iter().enumerate() {
        for (y, name) in reads(i) {
            if !y && through.contains(&(owner(i), name.clone())) {
                rep.need(format!("unprefixed {} {name}", new.id(n)));
            }
        }
    }
}

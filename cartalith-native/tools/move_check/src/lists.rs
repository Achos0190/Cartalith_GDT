//! The two comparisons that read a program's output instead of the source: test names, and clippy's findings.

use crate::compare::List;
use std::collections::{BTreeMap, BTreeSet};

/// Name, then program, then how many copies.
type Counts = BTreeMap<String, BTreeMap<String, usize>>;
fn all(m: Option<&BTreeMap<String, usize>>) -> usize {
    m.map_or(0, |m| m.values().sum())
}

/// Reads `cargo test -- --list`. Every program must have printed its own total, and it must equal the names read:
/// a build that broke off half way must not look like a short list. A program is known by its own name without the hash; cargo does
/// not print the crate of a test program, so two programs of one name count as one.
fn names(text: &str, what: &str) -> Result<Counts, String> {
    let mut out = Counts::new();
    let mut open: Option<(String, usize)> = None;
    let mut programs = 0;
    for l in text.lines() {
        let t = l.trim();
        if let Some(p) = t.strip_prefix("Running ").or(t.strip_prefix("Doc-tests ")) {
            if let Some((p, _)) = open {
                return Err(format!("{what}: {p} printed no total"));
            }
            // `(`: a name list kept as a record has no folder before the program (`tests/x.rs (x-1.exe)`, `rr_gates.py`).
            let file = p.rsplit(['/', '\\', '(']).next().unwrap().trim_end_matches(')').trim_end_matches(".exe");
            let name = if t.starts_with("Doc") { format!("doc:{p}") } else { file.rsplit_once('-').map_or(file, |x| x.0).to_string() };
            open = Some((name, 0));
            programs += 1;
        } else if let Some(n) = t.strip_suffix(": test") {
            let o = open.as_mut().ok_or(format!("{what}: `{n}` stands under no program"))?;
            o.1 += 1;
            // A doc test is named by file and line; both change in a move. What stays is the item.
            let n = match n.split_once(".rs - ") {
                Some((_, d)) => format!("doctest {}", d.split(" (line").next().unwrap()),
                None => n.to_string(),
            };
            *out.entry(n).or_default().entry(o.0.clone()).or_default() += 1;
        } else if t.ends_with("benchmarks") && t.contains(" test") {
            let (p, n) = open.take().ok_or(format!("{what}: a total under no program"))?;
            if t.split(' ').next() != Some(&n.to_string()) {
                return Err(format!("{what}: {p}: read {n} names, it says `{t}`"));
            }
        } else if t.starts_with("error") {
            return Err(format!("{what}: {t}"));
        }
    }
    if let Some((p, _)) = open {
        return Err(format!("{what}: {p} printed no total"));
    }
    println!("note  {what}: {} names, {} with copies, {programs} programs", out.len(), out.values().map(|m| all(Some(m))).sum::<usize>());
    if out.is_empty() { Err(format!("{what}: no test names")) } else { Ok(out) }
}

/// Applies the written renames. Returns the entries that renamed nothing as well.
fn rename(c: Counts, list: &List) -> (Counts, BTreeSet<String>) {
    let rules: Vec<(&str, &str, &str)> = list.lines.iter().filter_map(|l| l.strip_prefix("test ").and_then(|r| r.split_once(" => ")).map(|(a, b)| (l.as_str(), a, b))).collect();
    let mut unused: BTreeSet<String> = list.lines.iter().filter(|l| l.starts_with("test ")).cloned().collect();
    let mut out = Counts::new();
    for (n, k) in c {
        let to = rules.iter().find_map(|(l, a, b)| match (a.strip_suffix('*'), b.strip_suffix('*')) {
            (Some(a), Some(b)) => n.strip_prefix(a).map(|r| (l, format!("{b}{r}"))),
            _ => (n == *a).then(|| (l, b.to_string())),
        });
        let n = to.map_or(n, |(l, t)| {
            unused.remove(*l);
            t
        });
        for (p, c) in k {
            *out.entry(n.clone()).or_default().entry(p).or_default() += c;
        }
    }
    (out, unused)
}

/// `t`: names before, names after, ignored before, ignored after.
pub fn tests(t: &[String; 4], list: &List) -> bool {
    let mut read = vec![];
    for (x, w) in t.iter().zip(["parent", "step", "parent ignored", "step ignored"]) {
        match names(x, w) {
            Ok(n) => read.push(n),
            Err(e) => {
                println!("RED  {e}");
                return false;
            }
        }
    }
    let [a, b, ia, ib]: [Counts; 4] = read.try_into().unwrap();
    let mut red: Vec<String> = vec![];
    for (names, ign, w) in [(&a, &ia, "parent"), (&b, &ib, "step")] {
        red.extend(ign.iter().filter(|(n, k)| k.iter().any(|(p, c)| names.get(*n).and_then(|m| m.get(p)).unwrap_or(&0) < c)).map(|(n, _)| format!("{w}: ignored test {n} is not among its names")));
        if ign == names {
            red.push(format!("{w}: every test is ignored: is that really the ignored list?"));
        }
    }
    let ((a, unused), (ia, _)) = (rename(a, list), rename(ia, list));
    red.extend(unused.iter().map(|l| format!("stale list entry: {l}")));
    let mut copies: BTreeSet<&String> = list.lines.iter().filter(|l| ["testcopies ", "testprogram ", "testgone "].iter().any(|w| l.starts_with(w))).collect();
    let mut programs: BTreeMap<String, Vec<&String>> = BTreeMap::new();
    for (n, pa) in &a {
        let k = &all(Some(pa));
        match all(b.get(n)) {
            0 => match list.lines.get(&format!("testgone {n} {k}")) {
                Some(l) => {
                    copies.remove(l);
                    println!("note  test gone: {n} {k}{}", if ia.contains_key(n) { " (ignored)" } else { "" });
                }
                None => red.push(format!("test lost: {n}")),
            },
            m if m == *k => {}
            m => {
                let l = format!("testcopies {n} {k} => {m}");
                match list.lines.get(&l) {
                    Some(l) => drop(copies.remove(l)),
                    None => red.push(format!("not listed: {l}")),
                }
            }
        }
        let Some(pb) = b.get(n) else { continue };
        let set = |x: &BTreeMap<String, usize>, y: &BTreeMap<String, usize>| x.iter().filter(|(p, c)| y.get(*p).unwrap_or(&0) < c).map(|x| x.0.clone()).collect::<Vec<_>>().join("+");
        let (gone, came) = (set(pa, pb), set(pb, pa));
        if !gone.is_empty() && !came.is_empty() {
            programs.entry(format!("testprogram {gone} => {came}")).or_default().push(n);
        }
        // How many of its copies are ignored: in all, and in every program that has it before and after.
        let (xs, ys) = (ia.get(n), ib.get(n));
        let (x, y, m) = (all(xs), all(ys), all(Some(pb)));
        let same = if *k == m { x == y } else { (x == 0) == (y == 0) && (x == *k) == (y == m) };
        let at = |s: Option<&BTreeMap<String, usize>>, p: &String| s.and_then(|s| s.get(p)).copied().unwrap_or(0);
        let there = pa.iter().filter(|(p, c)| pb.get(*p) == Some(c)).find(|(p, _)| at(xs, p) != at(ys, p));
        if !same || there.is_some() {
            red.push(format!("ignored copies of {n}: {x} of {k} before, {y} of {m} now{}", there.map_or(String::new(), |p| format!("; in {}", p.0))));
        }
    }
    for (l, n) in &programs {
        let line = format!("{l} {}", n.len());
        n.iter().for_each(|n| println!("note  {l}: {n}"));
        match list.lines.get(&line) {
            Some(l) => drop(copies.remove(l)),
            None => red.push(format!("not listed: {line}")),
        }
    }
    red.extend(copies.iter().map(|l| format!("stale list entry: {l}")));
    b.keys().filter(|n| !a.contains_key(*n)).for_each(|n| println!("note  new test: {n}{}", if ib.contains_key(n) { " (ignored)" } else { "" }));
    red.iter().for_each(|l| println!("RED  {l}"));
    red.is_empty()
}

/// Clippy's findings, counted by lint and message. Not by place: a move changes the file and the line of every one.
fn findings(json: &str) -> Result<BTreeMap<(String, String), BTreeSet<String>>, String> {
    let mut out: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();
    let mut done = false;
    for l in json.lines().filter(|l| l.starts_with('{')) {
        let v: serde_json::Value = serde_json::from_str(l).map_err(|e| format!("bad json: {e}"))?;
        if v["reason"] == "build-finished" {
            done = v["success"] == true;
        }
        let m = &v["message"];
        if v["reason"] != "compiler-message" || m["spans"].as_array().is_none_or(|s| s.is_empty()) {
            continue;
        }
        let s = m["spans"].as_array().unwrap().iter().find(|s| s["is_primary"] == true).unwrap_or(&m["spans"][0]);
        let place = format!("{}:{}:{}", s["file_name"].as_str().unwrap_or("?").replace('\\', "/"), s["line_start"], s["column_start"]);
        let text = m["message"].as_str().unwrap_or("").replace(['\n', '\t'], " ");
        out.entry((m["code"]["code"].as_str().unwrap_or("none").into(), text)).or_default().insert(place);
    }
    if !done {
        return Err("clippy did not finish: no `build-finished` with success".into());
    }
    if out.is_empty() { Err("clippy reported nothing at all; the committed list is not empty".into()) } else { Ok(out) }
}

/// `write`: where the list goes. What it would take in anew, against the list that stands there, must be named in `new`.
pub fn lint(json: &str, against: Option<String>, write: Option<String>, new: &[String]) -> bool {
    let f = match findings(json) {
        Ok(f) => f,
        Err(e) => {
            println!("RED  {e}");
            return false;
        }
    };
    println!("note  {} findings, {} different", f.values().map(BTreeSet::len).sum::<usize>(), f.len());
    if let Some(p) = write {
        let have = match std::fs::read_to_string(&p).map_or(Ok(BTreeMap::new()), |t| list_of(&t)) {
            Ok(h) => h,
            Err(e) => {
                println!("RED  {e}");
                return false;
            }
        };
        let mut left: Vec<&String> = new.iter().collect();
        let mut ok = true;
        for (k, places) in f.iter().filter(|(k, p)| !have.is_empty() && p.len() > *have.get(k).unwrap_or(&0)) {
            let name = format!("{}: {}", k.0, k.1);
            if new.contains(&name) {
                left.retain(|l| **l != name);
            } else {
                ok = false;
                println!("RED  new, {} for {}: {name}; at {}", places.len(), have.get(k).unwrap_or(&0), places.iter().cloned().collect::<Vec<_>>().join(", "));
            }
        }
        for l in left {
            ok = false;
            println!("RED  --new names what is not new: {l}");
        }
        if !ok {
            println!("note  not written. A finding the step means to leave: --new \"<lint>: <message>\"");
            return false;
        }
        let mut t = String::from("# clippy's findings for GT-lint: count, lint, message. Written by tools/move_check `lint --write`; see REFACTOR_PLAN.md GT-lint.\n");
        f.iter().for_each(|((l, m), p)| t += &format!("{}\t{l}\t{m}\n", p.len()));
        std::fs::write(p, t).unwrap();
        return true;
    }
    let Some(old) = against else {
        println!("RED  say --against or --write");
        return false;
    };
    let have = match list_of(&old) {
        Ok(h) => h,
        Err(e) => {
            println!("RED  {e}");
            return false;
        }
    };
    let mut ok = true;
    for (k, places) in &f {
        let n = *have.get(k).unwrap_or(&0);
        if places.len() > n {
            ok = false;
            println!("RED  {} of {}: {} (the list has {n}); at {}", places.len(), k.0, k.1, places.iter().cloned().collect::<Vec<_>>().join(", "));
        }
    }
    // A finding that went must leave the list as well, or its place hides the next one of that text.
    for (k, n) in &have {
        let now = f.get(k).map_or(0, BTreeSet::len);
        if now < *n {
            ok = false;
            println!("RED  {} of {}: {}: only {now} are left. Write the list anew in this step (`lint <clippy json> --write ../clippy_list.tsv`) and commit it", n, k.0, k.1);
        }
    }
    ok
}
/// The committed list: how often each lint says each message.
fn list_of(text: &str) -> Result<BTreeMap<(String, String), usize>, String> {
    let mut have = BTreeMap::new();
    for l in text.lines().map(|l| l.trim_end_matches('\r')).filter(|l| !l.starts_with('#') && !l.is_empty()) {
        let p: Vec<&str> = l.splitn(3, '\t').collect();
        let (Some(Ok(n)), 3) = (p.first().map(|n| n.parse()), p.len()) else { return Err(format!("bad line in the list: {l}")) };
        have.insert((p[1].into(), p[2].into()), n);
    }
    Ok(have)
}

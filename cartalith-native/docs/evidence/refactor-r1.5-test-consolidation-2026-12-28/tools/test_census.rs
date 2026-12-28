//! test_census.rs -- lists every `#[test]` of the workspace and groups the ones that look alike.
//!
//! WHAT IT IS. The read-only census behind the test consolidation of 2026-12-28 (the owner asked for fewer
//! tests by consolidation). It reads the `.rs` text with its own small lexer; it compiles nothing, runs nothing
//! and writes only the TSV files named below. It has no dependency, so it builds with plain `rustc`:
//!     rustc -O -o census.exe test_census.rs
//!     census.exe <cartalith-native/crates> <off-limits file list> <out dir>
//!
//! WHAT IT MUST NEVER BE USED FOR. It proposes, it does not decide. Two tests with one shape can protect two
//! rules; a test whose statements all occur in another can still be the only one that names a rule. Every group
//! was read before anything was merged.
//!
//! OUTPUT
//! - `tests.tsv`      one row per source test: file, line, name, ignored, off-limits, tokens, asserts, flags
//! - `groups.tsv`     category (b): tests of one file with the same body once literals are blanked
//! - `groups_loose.tsv` the same with local names blanked too (needs more reading)
//! - `contained.tsv`  category (c): every statement of A occurs in B, same crate
//! - `families.tsv`   short tests of one file that call the same functions
//! - `near.tsv`       pairs of one crate that share 70 % of their statement shapes, for reading
//! - `selfcompare.tsv` category (d): comparisons of a thing with itself, or that name only constants
//! - `noassert.tsv`   category (d): a body with no assertion, panic, unwrap or expect in it
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

/// What a token is; only literals and identifiers are ever blanked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum K {
    Id,
    Lit,
    P,
}

/// One token, with the line it starts on.
#[derive(Clone, Debug)]
struct T {
    k: K,
    s: String,
    line: usize,
}

/// Lexes Rust source. Comments and white space are dropped; raw strings, byte strings, nested block comments
/// and the char-or-lifetime question are handled, because each of them otherwise swallows the rest of a file.
fn lex(src: &str) -> Vec<T> {
    let b: Vec<char> = src.chars().collect();
    let (mut i, mut line, mut out) = (0usize, 1usize, Vec::new());
    let id0 = |c: char| c.is_alphabetic() || c == '_';
    let idc = |c: char| c.is_alphanumeric() || c == '_';
    while i < b.len() {
        let c = b[i];
        let start = i;
        let l0 = line;
        if c == '\n' {
            line += 1;
            i += 1;
            continue;
        }
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c == '/' && b.get(i + 1) == Some(&'/') {
            while i < b.len() && b[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && b.get(i + 1) == Some(&'*') {
            let mut d = 0;
            while i < b.len() {
                if b[i] == '/' && b.get(i + 1) == Some(&'*') {
                    d += 1;
                    i += 2;
                } else if b[i] == '*' && b.get(i + 1) == Some(&'/') {
                    d -= 1;
                    i += 2;
                    if d == 0 {
                        break;
                    }
                } else {
                    if b[i] == '\n' {
                        line += 1;
                    }
                    i += 1;
                }
            }
            continue;
        }
        // Raw strings: r"..", r#".."#, br#".."#.
        let mut j = i;
        if b[j] == 'b' {
            j += 1;
        }
        if b.get(j) == Some(&'r') {
            let mut h = j + 1;
            while b.get(h) == Some(&'#') {
                h += 1;
            }
            let n = h - j - 1;
            if b.get(h) == Some(&'"') {
                i = h + 1;
                loop {
                    if i >= b.len() {
                        break;
                    }
                    if b[i] == '\n' {
                        line += 1;
                    }
                    if b[i] == '"' && (0..n).all(|k| b.get(i + 1 + k) == Some(&'#')) {
                        i += 1 + n;
                        break;
                    }
                    i += 1;
                }
                out.push(T { k: K::Lit, s: b[start..i].iter().collect(), line: l0 });
                continue;
            }
        }
        if c == '"' || (c == 'b' && b.get(i + 1) == Some(&'"')) {
            i += if c == 'b' { 2 } else { 1 };
            while i < b.len() && b[i] != '"' {
                if b[i] == '\\' {
                    i += 1;
                }
                if b.get(i) == Some(&'\n') {
                    line += 1;
                }
                i += 1;
            }
            i += 1;
            out.push(T { k: K::Lit, s: b[start..i.min(b.len())].iter().collect(), line: l0 });
            continue;
        }
        if c == '\'' || (c == 'b' && b.get(i + 1) == Some(&'\'')) {
            let q = if c == 'b' { i + 1 } else { i };
            let is_char = b.get(q + 1) == Some(&'\\') || b.get(q + 2) == Some(&'\'');
            if is_char {
                i = q + 1;
                if b[i] == '\\' {
                    i += 2;
                }
                while i < b.len() && b[i] != '\'' {
                    i += 1;
                }
                i += 1;
                out.push(T { k: K::Lit, s: b[start..i].iter().collect(), line: l0 });
                continue;
            }
            i = q + 1;
            while i < b.len() && idc(b[i]) {
                i += 1;
            }
            out.push(T { k: K::P, s: b[start..i].iter().collect(), line: l0 });
            continue;
        }
        if c.is_ascii_digit() {
            // `1..4` is a range, `1.0` a number, `1.max(2)` a method call.
            while i < b.len()
                && (idc(b[i])
                    || (b[i] == '.' && b.get(i + 1).is_some_and(|d| d.is_ascii_digit()) && b[start..i].iter().all(|x| *x != '.'))
                    || (b[i] == '.' && !b.get(i + 1).is_some_and(|d| *d == '.' || id0(*d)) && b[start..i].iter().all(|x| *x != '.'))
                    || ((b[i] == '-' || b[i] == '+') && matches!(b[i - 1], 'e' | 'E') && !(b[start] == '0' && b.get(start + 1) == Some(&'x'))))
            {
                i += 1;
            }
            out.push(T { k: K::Lit, s: b[start..i].iter().collect(), line: l0 });
            continue;
        }
        if id0(c) {
            while i < b.len() && idc(b[i]) {
                i += 1;
            }
            out.push(T { k: K::Id, s: b[start..i].iter().collect(), line: l0 });
            continue;
        }
        i += 1;
        out.push(T { k: K::P, s: c.to_string(), line: l0 });
    }
    out
}

/// One test as the source holds it.
struct Test {
    file: String,
    line: usize,
    name: String,
    ignored: bool,
    should_panic: bool,
    off: bool,
    body: Vec<T>,
}

/// The index just past the bracket that closes the one at `i`.
fn close(t: &[T], i: usize) -> usize {
    let mut d = 0i32;
    let mut j = i;
    while j < t.len() {
        if t[j].k == K::P {
            match t[j].s.as_str() {
                "(" | "[" | "{" => d += 1,
                ")" | "]" | "}" => {
                    d -= 1;
                    if d == 0 {
                        return j + 1;
                    }
                }
                _ => {}
            }
        }
        j += 1;
    }
    j
}

/// Every `#[test] fn` of one token stream.
fn tests_of(file: &str, off: bool, t: &[T], out: &mut Vec<Test>) {
    let at = |i: usize| t.get(i).map_or("", |x| x.s.as_str());
    let mut i = 0;
    while i < t.len() {
        if !(at(i) == "#" && at(i + 1) == "[" && at(i + 2) == "test" && at(i + 3) == "]") {
            i += 1;
            continue;
        }
        // Attributes may stand before `#[test]` too; the few tokens back to the last `}` or `;` hold them.
        let mut back = i;
        while back > 0 && at(back - 1) == "]" {
            let mut d = 0;
            let mut b = back - 1;
            loop {
                match at(b) {
                    "]" => d += 1,
                    "[" => d -= 1,
                    _ => {}
                }
                if d == 0 || b == 0 {
                    break;
                }
                b -= 1;
            }
            if b == 0 || at(b - 1) != "#" {
                break;
            }
            back = b - 1;
        }
        let mut j = i + 4;
        while at(j) == "#" && at(j + 1) == "[" {
            j = close(t, j + 1);
        }
        let attrs: Vec<&str> = (back..j).map(at).collect();
        while j < t.len() && at(j) != "fn" {
            j += 1;
        }
        let name = at(j + 1).to_string();
        let mut o = j + 2;
        while o < t.len() && at(o) != "{" {
            o += 1;
        }
        let e = close(t, o);
        out.push(Test {
            file: file.to_string(),
            line: t[i].line,
            name,
            ignored: attrs.contains(&"ignore"),
            should_panic: attrs.contains(&"should_panic"),
            off,
            body: t[o + 1..e - 1].to_vec(),
        });
        i = e;
    }
}

/// A body with literals blanked, a unary minus before a literal dropped, and runs `L,L,L` folded to one, so two
/// fixtures of different length still match. With `loose`, lower-case names that are not called are numbered in
/// order of first use, so `let a = f(1)` and `let b = f(2)` match as well.
fn shape(b: &[T], loose: bool) -> String {
    let mut s: Vec<String> = Vec::new();
    let mut names: HashMap<&str, usize> = HashMap::new();
    for (i, x) in b.iter().enumerate() {
        let w = match x.k {
            K::Lit => "\u{a7}".to_string(),
            K::Id if x.s == "true" || x.s == "false" => "\u{a7}".to_string(),
            K::Id if loose
                && b.get(i + 1).is_none_or(|n| !matches!(n.s.as_str(), "(" | "!" | ":"))
                && !matches!(x.s.as_str(), "let" | "mut" | "for" | "in" | "if" | "else" | "match" | "return" | "as" | "f32" | "f64") =>
            {
                let n = names.len();
                format!("v{}", names.entry(x.s.as_str()).or_insert(n))
            }
            _ => x.s.clone(),
        };
        if w == "\u{a7}" {
            if s.last().is_some_and(|l| l == "-") && s.len() > 1 && matches!(s[s.len() - 2].as_str(), "(" | "," | "[" | "=" | "{" | ":") {
                s.pop();
            }
            if s.len() > 2 && s[s.len() - 1] == "," && s[s.len() - 2] == "\u{a7}" {
                s.pop();
                continue;
            }
        }
        s.push(w);
    }
    s.join(" ")
}

/// Top-level statements of a body as text, split at `;` and at the end of a block.
fn stmts(b: &[T]) -> Vec<String> {
    let (mut d, mut cur, mut out) = (0i32, String::new(), Vec::new());
    for (i, x) in b.iter().enumerate() {
        match x.s.as_str() {
            "(" | "[" | "{" if x.k == K::P => d += 1,
            ")" | "]" | "}" if x.k == K::P => d -= 1,
            _ => {}
        }
        cur.push_str(&x.s);
        cur.push(' ');
        let end_block = d == 0 && x.s == "}" && x.k == K::P && b.get(i + 1).is_some_and(|n| n.k == K::Id && !matches!(n.s.as_str(), "else" | "as"));
        if d == 0 && (x.s == ";" || end_block) && x.k == K::P {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur + "; ");
    }
    out
}

/// The set of loose statement shapes of a body: each statement blanked on its own, so a renamed local still matches.
fn stmt_shapes(b: &[T]) -> HashSet<String> {
    let (mut d, mut from, mut out) = (0i32, 0usize, HashSet::new());
    for (i, x) in b.iter().enumerate() {
        match x.s.as_str() {
            "(" | "[" | "{" if x.k == K::P => d += 1,
            ")" | "]" | "}" if x.k == K::P => d -= 1,
            _ => {}
        }
        if d == 0 && x.k == K::P && x.s == ";" {
            out.insert(shape(&b[from..i], true));
            from = i + 1;
        }
    }
    if from < b.len() {
        out.insert(shape(&b[from..], true));
    }
    out
}

/// Every `.rs` file below `d`, `target` and hidden folders left out.
fn walk(d: &Path, out: &mut Vec<PathBuf>) {
    let mut es: Vec<_> = fs::read_dir(d).unwrap().map(|e| e.unwrap().path()).collect();
    es.sort();
    for p in es {
        let n = p.file_name().unwrap().to_string_lossy().to_string();
        if p.is_dir() {
            if n != "target" && !n.starts_with('.') {
                walk(&p, out);
            }
        } else if n.ends_with(".rs") {
            out.push(p);
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let root = PathBuf::from(&a[1]);
    let off: HashSet<String> = fs::read_to_string(&a[2]).unwrap().lines().map(|l| l.trim().replace("cartalith-native/crates/", "")).collect();
    let out_dir = PathBuf::from(&a[3]);
    let mut files = Vec::new();
    walk(&root, &mut files);
    let mut ts: Vec<Test> = Vec::new();
    for f in &files {
        let rel = f.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
        let is_off = off.contains(&rel);
        tests_of(&rel, is_off, &lex(&fs::read_to_string(f).unwrap()), &mut ts);
    }
    assert!(ts.len() > 1000, "the census found almost nothing, so its lexer lost its place: {}", ts.len());

    let count = |b: &[T], w: &[&str]| b.iter().filter(|x| x.k == K::Id && w.contains(&x.s.as_str())).count();
    let is_assert = |b: &[T]| b.iter().filter(|x| x.k == K::Id && x.s.contains("assert")).count();

    let mut s = String::from("file\tline\tname\tignored\toff\ttokens\tasserts\tshould_panic\n");
    for t in &ts {
        writeln!(s, "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", t.file, t.line, t.name, t.ignored as u8, t.off as u8, t.body.len(), is_assert(&t.body), t.should_panic as u8).unwrap();
    }
    fs::write(out_dir.join("tests.tsv"), s).unwrap();

    for (loose, name) in [(false, "groups.tsv"), (true, "groups_loose.tsv")] {
        let mut g: BTreeMap<(String, String), Vec<usize>> = BTreeMap::new();
        for (i, t) in ts.iter().enumerate() {
            if !t.ignored {
                g.entry((t.file.clone(), shape(&t.body, loose))).or_default().push(i);
            }
        }
        let mut s = String::from("off\tsize\ttokens\tfile\tlines\tnames\n");
        let (mut n, mut m) = (0, 0);
        for ((f, _), v) in g.iter().filter(|(_, v)| v.len() > 1) {
            n += 1;
            m += v.len() - 1;
            let j = |k: &dyn Fn(usize) -> String| v.iter().map(|&i| k(i)).collect::<Vec<_>>().join(",");
            writeln!(s, "{}\t{}\t{}\t{}\t{}\t{}", ts[v[0]].off as u8, v.len(), ts[v[0]].body.len(), f, j(&|i| ts[i].line.to_string()), j(&|i| ts[i].name.clone())).unwrap();
        }
        println!("{name}: {n} groups, {m} tests fewer if all merged");
        fs::write(out_dir.join(name), s).unwrap();
    }

    // Families the shape misses: short tests (90 tokens is a judgement: longer ones build a scene of their own) of
    // one file that call the same functions and macros, whatever else they do.
    let mut fam: BTreeMap<(String, String), Vec<usize>> = BTreeMap::new();
    for (i, t) in ts.iter().enumerate().filter(|(_, t)| !t.ignored && t.body.len() <= 90) {
        let mut c: Vec<&str> = t.body.windows(2).filter(|w| w[0].k == K::Id && w[1].s == "(" && !matches!(w[0].s.as_str(), "Some" | "Ok" | "Err" | "vec")).map(|w| w[0].s.as_str()).collect();
        c.sort();
        c.dedup();
        if !c.is_empty() {
            fam.entry((t.file.clone(), c.join(" "))).or_default().push(i);
        }
    }
    let mut s = String::from("off\tsize\tfile\tcalls\tlines\tnames\n");
    let (mut n, mut m) = (0, 0);
    for ((f, c), v) in fam.iter().filter(|(_, v)| v.len() > 1) {
        n += 1;
        m += v.len() - 1;
        let j = |k: &dyn Fn(usize) -> String| v.iter().map(|&i| k(i)).collect::<Vec<_>>().join(",");
        writeln!(s, "{}\t{}\t{f}\t{c}\t{}\t{}", ts[v[0]].off as u8, v.len(), j(&|i| ts[i].line.to_string()), j(&|i| ts[i].name.clone())).unwrap();
    }
    println!("families.tsv: {n} families of short tests, {m} tests fewer if all merged");
    fs::write(out_dir.join("families.tsv"), s).unwrap();

    // Category (c). A is inside B when every statement of A also stands in B, in any order, in the same crate.
    // The statement text is compared as written, so a different literal keeps the two apart.
    let krate = |f: &str| f.split('/').next().unwrap().to_string();
    let st: Vec<Vec<String>> = ts.iter().map(|t| stmts(&t.body)).collect();
    let sets: Vec<HashSet<&String>> = st.iter().map(|v| v.iter().collect()).collect();
    let mut s = String::from("off\tfile\tline\tname\tinside\tstatements\tof\n");
    let mut n = 0;
    for i in 0..ts.len() {
        for j in 0..ts.len() {
            if i == j || ts[i].ignored || ts[j].ignored || krate(&ts[i].file) != krate(&ts[j].file) || sets[i].is_empty() {
                continue;
            }
            if sets[i].len() > sets[j].len() || (sets[i].len() == sets[j].len() && i < j) || !sets[i].is_subset(&sets[j]) {
                continue;
            }
            n += 1;
            writeln!(s, "{}\t{}\t{}\t{}\t{}:{}\t{}\t{}", ts[i].off as u8, ts[i].file, ts[i].line, ts[i].name, ts[j].file, ts[j].name, st[i].len(), st[j].len()).unwrap();
            break;
        }
    }
    println!("contained.tsv: {n}");
    fs::write(out_dir.join("contained.tsv"), s).unwrap();

    // Near-twins, for reading only: the share of statement shapes two tests of one crate have in common.
    // 0.7 is a judgement: below it the pairs read were different tests that build the same fixture.
    let sh: Vec<HashSet<String>> = ts.iter().map(|t| stmt_shapes(&t.body)).collect();
    let mut s = String::from("off\tshare\tshapes_a\tshapes_b\tfile_a\tline_a\tname_a\tfile_b\tline_b\tname_b\n");
    let (mut n, mut pairs) = (0, vec![usize::MAX; ts.len()]);
    fn find(p: &mut [usize], mut i: usize) -> usize {
        while p[i] != usize::MAX {
            i = p[i];
        }
        i
    }
    for i in 0..ts.len() {
        for j in i + 1..ts.len() {
            if ts[i].ignored || ts[j].ignored || krate(&ts[i].file) != krate(&ts[j].file) || sh[i].len() + sh[j].len() < 3 {
                continue;
            }
            let both = sh[i].intersection(&sh[j]).count() as f64;
            let share = both / (sh[i].len() + sh[j].len()) as f64 * 2.0;
            if share < 0.7 {
                continue;
            }
            n += 1;
            let (a, b) = (find(&mut pairs, i), find(&mut pairs, j));
            if a != b {
                pairs[b] = a;
            }
            writeln!(s, "{}\t{share:.2}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", (ts[i].off || ts[j].off) as u8, sh[i].len(), sh[j].len(), ts[i].file, ts[i].line, ts[i].name, ts[j].file, ts[j].line, ts[j].name).unwrap();
        }
    }
    println!("near.tsv: {n} pairs, {} tests fewer if every cluster became one", pairs.iter().filter(|p| **p != usize::MAX).count());
    fs::write(out_dir.join("near.tsv"), s).unwrap();

    // Category (d), first half: a comparison whose two sides are the same tokens, or that names only constants.
    let mut s = String::from("off\tkind\tfile\tline\tname\tassertion\n");
    let mut n = 0;
    for t in &ts {
        let mut i = 0;
        while i + 2 < t.body.len() {
            if !(t.body[i].k == K::Id && t.body[i].s.contains("assert") && t.body[i + 1].s == "!") {
                i += 1;
                continue;
            }
            let e = close(&t.body, i + 2);
            let arg = &t.body[i + 3..e - 1];
            let (mut d, mut parts, mut cur) = (0i32, Vec::new(), Vec::new());
            for x in arg {
                match x.s.as_str() {
                    "(" | "[" | "{" if x.k == K::P => d += 1,
                    ")" | "]" | "}" if x.k == K::P => d -= 1,
                    _ => {}
                }
                if d == 0 && x.k == K::P && x.s == "," {
                    parts.push(std::mem::take(&mut cur));
                } else {
                    cur.push(x.s.clone());
                }
            }
            parts.push(cur);
            let ids: Vec<&String> = arg.iter().filter(|x| x.k == K::Id).map(|x| &x.s).collect();
            let konst = |w: &String| w.len() > 1 && w.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
            let kind = if t.body[i].s == "assert_eq" && parts.len() > 1 && parts[0] == parts[1] {
                "same_sides"
            } else if ids.iter().any(|w| konst(w)) && ids.iter().all(|w| konst(w) || matches!(w.as_str(), "super" | "crate" | "f32" | "f64" | "usize" | "abs" | "len")) && arg.iter().all(|x| x.k != K::Lit) {
                "constants_only"
            } else {
                ""
            };
            if !kind.is_empty() {
                n += 1;
                writeln!(s, "{}\t{kind}\t{}\t{}\t{}\t{}", t.off as u8, t.file, t.body[i].line, t.name, arg.iter().map(|x| x.s.as_str()).collect::<Vec<_>>().join(" ")).unwrap();
            }
            i = e;
        }
    }
    println!("selfcompare.tsv: {n} assertions");
    fs::write(out_dir.join("selfcompare.tsv"), s).unwrap();

    let mut s = String::from("off\tfile\tline\tname\ttokens\n");
    let mut n = 0;
    for t in ts.iter().filter(|t| !t.ignored && !t.should_panic) {
        if is_assert(&t.body) == 0 && count(&t.body, &["panic", "unwrap", "expect", "unwrap_err", "unreachable"]) == 0 {
            n += 1;
            writeln!(s, "{}\t{}\t{}\t{}\t{}", t.off as u8, t.file, t.line, t.name, t.body.len()).unwrap();
        }
    }
    println!("noassert.tsv: {n}");
    fs::write(out_dir.join("noassert.tsv"), s).unwrap();
    println!("tests in the source: {} ({} ignored, {} in off-limits files)", ts.len(), ts.iter().filter(|t| t.ignored).count(), ts.iter().filter(|t| t.off).count());
}

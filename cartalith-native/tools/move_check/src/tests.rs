//! The tool's own proof: one small honest move that is green, and mutants of it that are not, each for its own reason.
//! The first twelve are those of `refactor-r2-prep-2026-12-23/FABLE_REVIEW.md` section 4.3.

use crate::compare::{List, compare};
use crate::lists;
use crate::tree::{CRATES, Tree};
use std::collections::BTreeMap;

type Files = Vec<(&'static str, String)>;

fn tree(f: &Files) -> Tree {
    let mut m: BTreeMap<String, String> = f.iter().map(|(p, t)| (format!("{CRATES}{p}"), t.clone())).collect();
    for c in ["a", "b"] {
        m.entry(format!("{CRATES}{c}/Cargo.toml")).or_insert("[package]\nedition.workspace = true\n".into());
    }
    Tree::build(m)
}

/// The report's text, first line `GREEN` or `NOT GREEN`.
fn run(old: &Files, new: &Files, list: &str) -> String {
    let changed: Vec<String> = new.iter().chain(old).map(|(p, _)| format!("{CRATES}{p}")).collect();
    let list = List::read(list).unwrap();
    let mut r = compare(&tree(old), &tree(new), &list, &changed);
    let ok = r.close(&list, |_| true);
    format!("{}\n{}", if ok { "GREEN" } else { "NOT GREEN" }, r.text)
}

const LIB: &str = "use std::sync::atomic::AtomicU32;\nuse crate::near::lerp;\nmod near;\nmod far;\n";
const NEAR: &str = "pub fn lerp(a: f32, b: f32) -> f32 { a + b }\n";
const FAR: &str = "pub fn lerp(a: f32, b: f32) -> f32 { b + a }\n";
const MOVED: &str = r#"
static HITS: AtomicU32 = AtomicU32::new(0);
macro_rules! twice { ($x:expr) => { $x * 2.0 }; }
/// Mixes.
#[inline]
pub(crate) fn mix(a: f32, b: f32) -> f32 {
    let c = a - b;
    let c = twice!(c);
    lerp(c, 1.25)
}
fn version() -> &'static str { env!("CARGO_PKG_VERSION") }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore]
    fn slow() { assert_eq!(mix(1.0, 1.0), 1.25); }
}
"#;
const LIST: &str = "name lerp -> a/src/near.rs::lerp # near's, as before\nstatic a/src/new.rs::HITS\n\
    place a/src/new.rs::version env!(CARGO_PKG_VERSION)\nglob a::new::tests super\n";

fn before() -> Files {
    vec![("a/src/lib.rs", format!("{LIB}{MOVED}")), ("a/src/near.rs", NEAR.into()), ("a/src/far.rs", FAR.into())]
}
/// `MOVED` in a file of its own, with one edit.
fn after(from: &str, to: &str) -> Files {
    let new = format!("use std::sync::atomic::AtomicU32;\nuse crate::near::lerp;\n{MOVED}");
    assert_eq!(new.matches(from).count(), 1, "the mutant must hit once: {from}");
    vec![
        ("a/src/lib.rs", "mod near;\nmod far;\nmod new;\n".into()),
        ("a/src/near.rs", NEAR.into()),
        ("a/src/far.rs", FAR.into()),
        ("a/src/new.rs", new.replace(from, to)),
    ]
}
#[track_caller]
fn red(new: &Files, list: &str, why: &str) {
    let r = run(&before(), new, list);
    assert!(r.starts_with("NOT GREEN") && r.contains(why), "wanted `{why}` in:\n{r}");
}

#[test]
fn a_tree_against_itself_is_green() {
    let r = run(&before(), &before(), "");
    assert!(r.starts_with("GREEN"), "{r}");
}
#[test]
fn an_honest_move_is_green_with_its_list_and_only_with_it() {
    let r = run(&before(), &after("a - b", "a - b"), LIST);
    assert!(r.starts_with("GREEN"), "{r}");
    for l in LIST.lines() {
        let short: String = LIST.lines().filter(|x| *x != l).map(|x| format!("{x}\n")).collect();
        red(&after("a - b", "a - b"), &short, "NOT LISTED");
    }
    red(&after("a - b", "a - b"), &format!("{LIST}deleted fn a/src/lib.rs::ghost\n"), "STALE LIST ENTRY");
}

// ---- the twelve ----
#[test]
fn m01_one_digit() {
    red(&after("lerp(c, 1.25)", "lerp(c, 1.26)"), LIST, "`lerp ( c , 1.25 ) }` became");
}
#[test]
fn m02_a_dropped_line() {
    red(&after("    let c = twice!(c);\n", ""), LIST, "NOT LISTED  edited a/src/new.rs::mix");
}
#[test]
fn m03_swapped_operands() {
    red(&after("a - b", "b - a"), LIST, "NOT LISTED  edited a/src/new.rs::mix");
}
#[test]
fn m04_a_removed_inline() {
    red(&after("#[inline]\n", ""), LIST, "NOT LISTED  edited a/src/new.rs::mix");
}
#[test]
fn m05_an_added_cfg_test() {
    red(&after("/// Mixes.\n", "/// Mixes.\n#[cfg(test)]\n"), LIST, "NOT LISTED  edited a/src/new.rs::mix");
    // The same on the `mod` line, where the item's own text shows nothing.
    let mut f = after("a - b", "a - b");
    f[0].1 = f[0].1.replace("mod new;", "#[cfg(test)]\nmod new;");
    red(&f, LIST, "NOT LISTED  cfg - => #[cfg(test)]".replace("#[cfg(test)]", "cfg(test)").as_str());
}
#[test]
fn m06_a_use_that_names_the_other_function() {
    red(&after("crate::near::lerp", "crate::far::lerp"), LIST, "NOT LISTED  meaning lerp() a/src/near.rs::lerp => a/src/far.rs::lerp");
}
#[test]
fn m07_a_narrower_visibility() {
    red(&after("pub(crate) fn mix", "fn mix"), LIST, "RED  visibility narrowed: a/src/new.rs::mix");
}
#[test]
fn m08_a_static_that_exists_twice() {
    // As text in two places.
    let mut f = after("a - b", "a - b");
    f[0].1 += "static HITS: AtomicU32 = AtomicU32::new(0);\n";
    red(&f, LIST, "NOT LISTED  added static a/src/");
    // As one file compiled twice into one program: a test includes what its library also holds.
    let mut f = after("a - b", "a - b");
    f.push(("a/tests/t.rs", "#[path = \"../src/new.rs\"]\nmod new;\n".into()));
    red(&f, LIST, "NOT LISTED  static-twice a/src/new.rs::HITS");
}
#[test]
fn m09_a_macro_used_before_its_definition() {
    let def = "macro_rules! twice { ($x:expr) => { $x * 2.0 }; }\n";
    let mut f = after(def, "");
    f[3].1 += def;
    red(&f, LIST, "NOT LISTED  meaning twice! a/src/new.rs::twice#0 => nothing-of-ours");
}
#[test]
fn m10_an_unlisted_env() {
    let l = LIST.replace("place a/src/new.rs::version env!(CARGO_PKG_VERSION)\n", "");
    red(&after("a - b", "a - b"), &l, "NOT LISTED  place a/src/new.rs::version env!(CARGO_PKG_VERSION)");
}
#[test]
fn m11_an_item_deleted_unlisted() {
    red(&after("fn version() -> &'static str { env!(\"CARGO_PKG_VERSION\") }\n", ""), LIST, "NOT LISTED  deleted fn a/src/lib.rs::version");
}
const NAMES: &str = "     Running unittests src/lib.rs (target/debug/deps/a-1.exe)\ntests::slow: test\ntests::quick: test\n\n2 tests, 0 benchmarks\n   \
    Doc-tests a\ncrates/a/src/lib.rs - mix (line 3): test\n\n1 test, 0 benchmarks\n";
const IGNORED: &str = "     Running unittests src/lib.rs (target/debug/deps/a-1.exe)\ntests::slow: test\n\n1 test, 0 benchmarks\n";
fn names(b: &str, ib: &str, list: &str) -> bool {
    lists::tests(&[NAMES.into(), b.into(), IGNORED.into(), ib.into()], &List::read(list).unwrap())
}
#[test]
fn m12_a_renamed_test() {
    let new = NAMES.replace("tests::quick", "new::tests::quick").replace("lib.rs - mix (line 3)", "new.rs - mix (line 9)");
    assert!(names(NAMES, IGNORED, ""));
    assert!(!names(&new, IGNORED, ""));
    assert!(names(&new, IGNORED, "test tests::quick => new::tests::quick"));
    assert!(!names(NAMES, IGNORED, "test tests::quick => new::tests::quick"));
}

// ---- what the twelve do not reach ----
#[test]
fn the_test_lists() {
    let none = "     Running unittests src/lib.rs (x-1.exe)\n\n0 tests, 0 benchmarks\n";
    assert!(!names(NAMES, none, ""), "a lost #[ignore]");
    assert!(!names("", "", ""), "empty lists");
    assert!(!names(&NAMES.replace("1 test, 0 benchmarks\n", ""), IGNORED, ""), "a list cut off");
    assert!(!names(&NAMES.replace("tests::quick: test\n", ""), IGNORED, ""), "a total that does not match");
    let twice = format!("{NAMES}     Running tests/t.rs (t-1.exe)\ntests::quick: test\n\n1 test, 0 benchmarks\n");
    assert!(!names(&twice, IGNORED, ""));
    assert!(names(&twice, IGNORED, "testcopies tests::quick 1 => 2"));
}
#[test]
fn docs_ignore_and_what_a_program_no_longer_compiles() {
    red(&after("/// Mixes.", "/// Mixed."), LIST, "NOT LISTED  doc a/src/new.rs::mix");
    red(&after("    #[ignore]\n", ""), LIST, "NOT LISTED  edited a/src/new.rs::tests::slow");
    let mut f = after("a - b", "a - b");
    f[0].1 = f[0].1.replace("mod new;\n", "");
    red(&f, LIST, "RED  no longer compiled by any program: a/src/new.rs::mix");
}
#[test]
fn what_cannot_be_read_is_red() {
    red(&after("a - b", "a - "), LIST, "cannot parse");
    red(&after("a - b", "a - (b"), LIST, "cannot tokenise");
    let mut f = after("a - b", "a - b");
    f[0].1 += "mod missing;\n";
    red(&f, LIST, "must exist, one of them");
}
#[test]
fn paths_change_only_by_the_map() {
    let old: Files = vec![("a/src/lib.rs", "pub mod p;\npub fn f() -> u8 { crate::p::one() }\n".into()), ("a/src/p.rs", "pub fn one() -> u8 { 1 }\n".into())];
    let new: Files = vec![("a/src/lib.rs", "pub fn f() -> u8 { b::p::one() }\n".into()), ("b/src/lib.rs", "pub mod p;\n".into()), ("b/src/p.rs", "pub fn one() -> u8 { 1 }\n".into())];
    let r = run(&old, &new, "");
    assert!(r.contains("NOT LISTED  edited a/src/lib.rs::f"), "{r}");
    let r = run(&old, &new, "map crate::p => b::p");
    assert!(r.starts_with("GREEN"), "{r}");
    // The map alone is no proof: the same words may lead elsewhere.
    let mut bad = new;
    bad.push(("b/src/q.rs", "pub fn one() -> u8 { 1 }\npub fn two() {}\n".into()));
    bad[1].1 = "mod p;\n#[path = \"q.rs\"]\npub mod q;\n".into();
    bad[0].1 = bad[0].1.replace("b::p", "b::q");
    let r = run(&old, &bad, "map crate::p => b::q\nadded fn b/src/q.rs::one\nadded fn b/src/q.rs::two");
    assert!(r.contains("NOT LISTED  meaning b::q::one") || r.contains("NOT LISTED  meaning crate::p::one()"), "{r}");
}
#[test]
fn a_glob_an_unmoved_item_and_text_that_names_code() {
    // The caller stays; the import above it changes. Its own text is the same.
    let mk = |u: &str| -> Files { vec![("a/src/lib.rs", format!("use {u}::*;\nmod near;\nmod far;\npub fn g() -> f32 {{ lerp(1.0, 2.0) }}\n")), ("a/src/near.rs", NEAR.into()), ("a/src/far.rs", FAR.into())] };
    let r = run(&mk("near"), &mk("far"), "");
    assert!(r.contains("NOT LISTED  meaning lerp() a/src/near.rs::lerp => a/src/far.rs::lerp"), "{r}");
    // A constant captured by a format string, a serde default, a constant that turns a pattern into a comparison, a trait's method.
    let two = |body: &str, u: &str| -> Files {
        vec![
            ("a/src/lib.rs", "mod n;\nmod f;\nmod m;\npub trait T { fn go(&self) {} }\npub trait U { fn go(&self) {} }\n".into()),
            ("a/src/n.rs", "pub const K: u8 = 1;\npub fn d() -> u8 { 1 }\n".into()),
            ("a/src/f.rs", "pub const K: u8 = 2;\npub fn d() -> u8 { 2 }\n".into()),
            ("a/src/m.rs", format!("{u}\n{body}\n")),
        ]
    };
    for (body, a, b, why) in [
        ("pub fn s() -> String { format!(\"{K}\") }", "use crate::n::K;", "use crate::f::K;", "meaning \"K\""),
        ("pub struct S { #[serde(default = \"d\")] x: u8 }", "use crate::n::d;", "use crate::f::d;", "meaning \"d\""),
        ("pub fn p(v: u8) -> u8 { match v { K => 1 } }", "", "use crate::f::K;", "meaning K nothing-of-ours =>"),
        ("pub fn t(v: &X) { v.go() }", "use crate::T;", "use crate::U;", "meaning .go()"),
        ("pub fn c() { x!(K) }", "#[cfg(unix)] use crate::n::K;\n#[cfg(windows)] use crate::f::K;", "#[cfg(windows)] use crate::n::K;\n#[cfg(unix)] use crate::f::K;", "meaning K"),
    ] {
        let r = run(&two(body, a), &two(body, b), "");
        assert!(r.starts_with("NOT GREEN") && r.contains(why), "{why}:\n{r}");
        assert!(run(&two(body, a), &two(body, a), "").starts_with("GREEN"));
    }
}
#[test]
fn a_macro_body_resolves_where_it_is_called() {
    let mk = |u: &str| -> Files {
        vec![
            ("a/src/lib.rs", "macro_rules! m { () => { lerp(1.0, 2.0) }; }\nmod near;\nmod far;\nmod c;\n".into()),
            ("a/src/near.rs", NEAR.into()),
            ("a/src/far.rs", FAR.into()),
            ("a/src/c.rs", format!("use crate::{u}::lerp;\npub fn f() -> f32 {{ m!() }}\n")),
        ]
    };
    let r = run(&mk("near"), &mk("far"), "");
    assert!(r.contains("meaning (macro)_lerp()"), "{r}");
}
#[test]
fn a_feature_the_new_crate_lacks() {
    let f = "#[cfg(feature = \"x\")]\npub fn f() {}\n";
    let old: Files = vec![("a/src/lib.rs", f.into()), ("b/src/lib.rs", "pub fn g() {}\n".into())];
    let new: Files = vec![("a/src/lib.rs", String::new()), ("b/src/lib.rs", format!("pub fn g() {{}}\n{f}"))];
    let r = run(&old, &new, "feature b/src/lib.rs::f x");
    assert!(r.contains("RED  feature `x` does not exist in b"), "{r}");
}
#[test]
fn log_calls_and_type_names() {
    let mk = |f: &'static str, m: &str, t: &str| -> Files { vec![("a/src/lib.rs", m.into()), (f, format!("use log::info;\npub fn f() {{ info!({t}\"x\"); }}\n"))] };
    let (o, n) = ("a/src/o.rs", "a/src/n.rs");
    let r = run(&mk(o, "mod o;", ""), &mk(n, "mod n;", ""), "");
    assert!(r.contains("NOT LISTED  place a/src/n.rs::f info!-without-target"), "{r}");
    let r = run(&mk(o, "mod o;", "target: \"t\", "), &mk(n, "mod n;", "target: \"t\", "), "");
    assert!(r.starts_with("GREEN"), "{r}");
}
#[test]
fn the_self_prefix_of_t5() {
    let mk = |b: &str| -> Files { vec![("a/src/lib.rs", format!("struct W;\nimpl W {{ fn f(&self) -> u8 {{ self.{b}x + self.{b}y() }} }}\n"))] };
    assert!(run(&mk(""), &mk("s."), "self-prefix s").starts_with("GREEN"));
    assert!(run(&mk(""), &mk("s."), "").contains("NOT LISTED  edited"));
    assert!(run(&mk(""), &mk(""), "self-prefix s").contains("stale"));
}
#[test]
fn operators_are_not_split() {
    let mk = |b: &str| -> Files { vec![("a/src/lib.rs", format!("fn f(a: bool, b: bool) -> bool {{ {b} }}\n"))] };
    assert!(run(&mk("a && b"), &mk("a & &b"), "").starts_with("NOT GREEN"));
}
#[test]
fn a_string_continued_on_the_next_line() {
    let mk = |b: &str| -> Files { vec![("a/src/lib.rs", format!("const S: &str = {b};\n"))] };
    assert!(run(&mk("\"a \\\n        b\""), &mk("\"a \\\n    b\""), "").starts_with("GREEN"));
    assert!(run(&mk("\"a \\\n        b\""), &mk("\"a \\\n    c\""), "").starts_with("NOT GREEN"));
    // Without the backslash the spaces are part of the text.
    assert!(run(&mk("\"a\n        b\""), &mk("\"a\n    b\""), "").starts_with("NOT GREEN"));
    assert!(run(&mk("\"a \\\\\n        b\""), &mk("\"a \\\\\n    b\""), "").starts_with("NOT GREEN"));
    assert!(run(&mk("r\"a \\\n        b\""), &mk("r\"a \\\n    b\""), "").starts_with("NOT GREEN"));
}
#[test]
fn another_program_that_compiles_the_file() {
    let inc = ("a/tests/t.rs", "#[path = \"../src/lib.rs\"]\nmod l;\n".to_string());
    let old: Files = vec![("a/src/lib.rs", "pub fn f() {}\n".into()), inc.clone()];
    let new: Files = vec![("a/src/lib.rs", "mod n;\n".into()), ("a/src/n.rs", "pub fn f() {}\n".into()), ("a/tests/t.rs", "fn main() {}\n".into())];
    let r = run(&old, &new, "added fn a/tests/t.rs::main");
    assert!(r.contains("NOT LISTED  home cartalith-native/crates/a/src/n.rs - cartalith-native/crates/a/tests/t.rs"), "{r}");
}
/// Random one-line edits in a real move. Run by hand, once per change of this tool:
/// `P1_MOVE="<parent> <step> <list file>" cargo test random_edits -- --ignored --nocapture` in the repository that has the commits.
/// It prints every edit that stays green, for a person to judge (two whole items in another order are no change); it fails on
/// a green edit that changes the tokens inside a line's own item.
#[test]
#[ignore = "needs a repository with a real move; about ten minutes"]
fn random_edits_in_a_real_move() {
    let arg = std::env::var("P1_MOVE").expect("P1_MOVE");
    let a: Vec<&str> = arg.split(' ').collect();
    let top = String::from_utf8(crate::git(&["rev-parse", "--show-toplevel"], None)).unwrap();
    // Nothing links the app crate, and it is half of all the text; three programs of civ include its `params.rs`.
    let get = |c| crate::files_at(top.trim(), c).into_iter().filter(|(p, _)| !p.contains("/cartalith-godot/") || p.ends_with("/src/params.rs")).collect::<BTreeMap<_, _>>();
    let (old, new) = (get(a[0]), get(a[1]));
    let changed: Vec<String> = new.iter().filter(|(p, t)| p.ends_with(".rs") && old.get(*p) != Some(t)).map(|x| x.0.clone()).collect();
    let list = List::read(&crate::read(a[2])).unwrap();
    let base = Tree::build(old);
    // The control: without an edit it is green, or every red below means nothing.
    let mut r = compare(&base, &Tree::build(new.clone()), &list, &changed);
    let ok = r.close(&list, |w| !w.starts_with("test"));
    assert!(ok, "the move itself is not green here:\n{}", r.text.lines().filter(|l| !l.starts_with("note")).collect::<Vec<_>>().join("\n"));
    let mut seed = 20261228u64;
    let mut rnd = |n: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) as usize % n
    };
    let toks = |t: &str| t.parse::<proc_macro2::TokenStream>().map(|t| crate::tree::flatten(t).toks);
    let (mut done, mut unread, mut green) = (0, 0, 0);
    while done < 50 {
        let f = &changed[rnd(changed.len())];
        let mut l: Vec<String> = new[f].lines().map(str::to_string).collect();
        let k = rnd(l.len() - 1);
        let was = l[k].clone();
        let how = ["a digit", "an operator", "a line gone", "a line twice", "two lines swapped"][rnd(5)];
        match how {
            "a digit" => l[k] = was.replacen(|c: char| c.is_ascii_digit(), "7", 1),
            "an operator" => l[k] = [(" + ", " - "), (" < ", " <= "), (" * ", " / "), (" && ", " || "), ("&", "&mut ")].iter().find(|x| was.contains(x.0)).map_or(was.clone(), |x| was.replacen(x.0, x.1, 1)),
            "a line gone" => drop(l.remove(k)),
            "a line twice" => l.insert(k, was.clone()),
            _ => l.swap(k, k + 1),
        }
        let text = l.join("\n") + "\n";
        // Only edits that change code: a comment or a blank line is not this tool's to see.
        let Ok(b) = toks(&text) else { continue };
        if toks(&new[f]).unwrap() == b {
            continue;
        }
        done += 1;
        let mut m = new.clone();
        m.insert(f.clone(), text);
        let mut r = compare(&base, &Tree::build(m), &list, &changed);
        let ok = r.close(&list, |w| !w.starts_with("test"));
        unread += r.red.iter().any(|l| l.contains("cannot parse")) as usize;
        green += ok as usize;
        if ok {
            println!("GREEN {f}:{}: {how}: {was}", k + 1);
        }
    }
    println!("{done} edits, {unread} did not parse, {green} green");
    assert_eq!(green, 0, "read the green ones above");
}
#[test]
fn clippy_counts() {
    let j = |n: usize| {
        let one = |k| format!("{{\"reason\":\"compiler-message\",\"message\":{{\"message\":\"m\",\"code\":{{\"code\":\"clippy::x\"}},\"spans\":[{{\"file_name\":\"a.rs\",\"line_start\":{k},\"column_start\":1,\"is_primary\":true}}]}}}}\n");
        (0..n).map(one).collect::<String>() + "{\"reason\":\"build-finished\",\"success\":true}\n"
    };
    let list = || Some("# head\n2\tclippy::x\tm\n".to_string());
    assert!(lists::lint(&j(2), list(), None));
    assert!(!lists::lint(&j(3), list(), None));
    assert!(!lists::lint(&j(2).replace("true}\n{\"reason\":\"build", "x"), Some("1\tclippy::x\tm".into()), None));
    assert!(!lists::lint(&j(2).replace("\"success\":true", "\"success\":false"), list(), None));
    assert!(!lists::lint(&j(0), list(), None));
}

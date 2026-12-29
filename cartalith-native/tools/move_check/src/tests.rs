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
    // Once each, as `git diff` names them: a file counted twice would double its comments.
    let changed: Vec<String> = new.iter().chain(old).map(|(p, _)| format!("{CRATES}{p}")).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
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
    // The order is the result.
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
    place a/src/new.rs::version env!(CARGO_PKG_VERSION)\nglob a::new::tests super\n\
    mod + a::new Private # the new file\nmod + a::new::tests Private # the tests went with their items\nmod - a::tests Private # the same\n";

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

// ---- the edges no item's tokens show (found by T7-a's check): each is red until the list names it, with its reason ----
#[test]
fn e01_a_wider_visibility() {
    let f = after("pub(crate) fn mix", "pub fn mix");
    red(&f, LIST, "NOT LISTED  wider a/src/new.rs::mix: Crate to Pub");
    let r = run(&before(), &f, &format!("{LIST}wider a/src/new.rs::mix: Crate to Pub # meant\n"));
    assert!(r.starts_with("GREEN"), "{r}");
}
#[test]
fn e02_a_mod_line_made_pub() {
    let mut f = after("a - b", "a - b");
    f[0].1 = f[0].1.replace("mod new;", "pub mod new;");
    red(&f, LIST, "NOT LISTED  mod + a::new Pub");
    // A module that was there before and only changed its word.
    let mut f = after("a - b", "a - b");
    f[0].1 = f[0].1.replace("mod far;", "pub(crate) mod far;");
    red(&f, LIST, "NOT LISTED  mod + a::far Crate");
    red(&f, LIST, "NOT LISTED  mod - a::far Private");
}
#[test]
fn e03_a_lost_comment() {
    let f = after("    // The order is the result.\n", "");
    red(&f, LIST, "NOT LISTED  comment-gone ");
    // The line the report asks for makes it green.
    let want = run(&before(), &f, LIST).lines().find_map(|l| l.strip_prefix("NOT LISTED  ").map(str::to_string)).unwrap();
    let r = run(&before(), &f, &format!("{LIST}{want} # meant\n"));
    assert!(r.starts_with("GREEN"), "{r}");
}
#[test]
fn e04_the_three_words_want_their_reason() {
    for l in ["wider a/src/new.rs::mix: Crate to Pub", "mod + a::new Pub", "comment-gone 0123abcd", "mod + a::new Pub #", "mod + a::new Pub #  "] {
        assert!(List::read(l).is_err(), "`{l}` was taken without a reason");
        assert!(List::read(&format!("{} # why", l.trim_end_matches([' ', '#']))).is_ok(), "{l}");
    }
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
    // A deleted test: only with its line, its right number of copies and its reason; and the line is stale while the test is there.
    let less = NAMES.replace("tests::quick: test\n", "").replace("2 tests, 0", "1 test, 0");
    assert!(!names(&less, IGNORED, ""), "a lost test");
    assert!(names(&less, IGNORED, "testgone tests::quick 1 # its code went"));
    assert!(!names(&less, IGNORED, "testgone tests::quick 2 # its code went"));
    assert!(!names(NAMES, IGNORED, "testgone tests::quick 1 # it stands"));
    assert!(List::read("testgone tests::quick 1").is_err(), "no reason");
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
    let r = run(&old, &new, "map crate::p => b::p\nmod + b::p Pub # moved\nmod - a::p Pub # moved\n");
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
    let r = run(&mk(o, "mod o;", "target: \"t\", "), &mk(n, "mod n;", "target: \"t\", "), "mod + a::n Private # moved\nmod - a::o Private # moved\n");
    assert!(r.starts_with("GREEN"), "{r}");
}
#[test]
fn the_self_prefix_of_t5() {
    let mk = |b: &str| -> Files { vec![("a/src/lib.rs", format!("struct S {{ x: u8 }}\nstruct W {{ s: S }}\nimpl W {{ fn f(&self) -> u8 {{ self.{b}x + self.{b}y() }} }}\n"))] };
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
    assert!(lists::lint(&j(2), list(), None, &[]));
    assert!(!lists::lint(&j(3), list(), None, &[]));
    assert!(!lists::lint(&j(2).replace("true}\n{\"reason\":\"build", "x"), Some("1\tclippy::x\tm".into()), None, &[]));
    assert!(!lists::lint(&j(2).replace("\"success\":true", "\"success\":false"), list(), None, &[]));
    assert!(!lists::lint(&j(0), list(), None, &[]));
}

// ---- the mends after the independent check (docs/evidence/refactor-p1-verify-2026-12-28): each was green or silent before ----

const N1: &str = "pub const LIMIT: i32 = 3;\npub const KEY: &str = \"n\";\npub const W: usize = 4;\npub static ST: i32 = 1;\npub struct Unit;\npub enum Kind { Aa, Bb }\n\
    pub fn max(a: i32, b: i32) -> i32 { a }\npub trait Scale { const Z: u8; fn scale(self) -> f64; }\n";
/// `body` in `a/src/m.rs` under the imports `u`, with two modules that hold the same names, and `extra` at the crate root.
fn world(u: &str, body: &str, extra: &str) -> Files {
    vec![
        ("a/src/lib.rs", format!("mod n;\nmod f;\nmod m;\n{extra}")),
        ("a/src/n.rs", N1.into()),
        ("a/src/f.rs", N1.replace("= 3", "= 7")),
        ("a/src/m.rs", format!("{u}\n{body}\n")),
    ]
}
/// The same body under two sets of imports: red with `why`; under the first set twice: green.
#[track_caller]
fn swapped(body: &str, u0: &str, u1: &str, why: &str) {
    let (a, b) = (world(u0, body, ""), world(u1, body, ""));
    let r = run(&a, &a, "");
    assert!(r.starts_with("GREEN"), "the control of `{body}`:\n{r}");
    let r = run(&a, &b, "");
    assert!(r.starts_with("NOT GREEN") && r.contains(why), "`{body}`, wanted `{why}`:\n{r}");
}
#[test]
fn v01_a_pattern_whose_import_is_gone_binds_everything() {
    let gone = |body: &str, u: &str, name: &str| {
        swapped(body, u, "", &format!("NOT LISTED  meaning {name} "));
        swapped(body, "", u, &format!("NOT LISTED  meaning {name} nothing-of-ours => "));
    };
    gone("fn p(v: i32) -> u8 { match v { LIMIT => 1, _ => 2 } }", "use crate::n::LIMIT;", "LIMIT");
    gone("fn p(v: i32) -> bool { if let Some(LIMIT) = Some(v) { true } else { false } }", "use crate::n::*;", "LIMIT");
    gone("fn p(v: X) -> bool { let S { LIMIT, .. } = v else { return false }; true }", "use crate::n::LIMIT;", "LIMIT");
    gone("fn p(v: X) -> u8 { match v { Aa => 1, Bb => 2 } }", "use crate::n::Kind::*;", "Aa");
    gone("fn p(v: X) -> u8 { match v { Aa => 1, Bb => 2 } }", "use crate::n::Kind::{Aa, Bb};", "Bb");
    gone("fn p(v: X) -> u8 { match v { Unit => 1 } }", "use crate::n::Unit;", "Unit");
    gone("fn p(v: X) -> u8 { match v { ST => 1 } }", "use crate::n::ST;", "ST");
    gone("fn p(v: X) -> u8 { match v { Cc => 1 } }", "use crate::n::LIMIT as Cc;", "Cc");
    // From outside the workspace: by name, by a lower-case name, and through a glob.
    gone("fn p(v: f64) -> u8 { match v { E => 1, _ => 2 } }", "use std::f64::consts::E;", "E");
    gone("fn p(v: f64) -> u8 { match v { eps => 1, _ => 2 } }", "use outer::eps;", "eps");
    gone("fn p(v: X) -> u8 { match v { Less => 1, _ => 2 } }", "use std::cmp::Ordering::*;", "Less");
    // A constant that a macro of ours makes: this tool cannot place it, the import still names it.
    gone("fn p(v: X) -> u8 { match v { MADE => 1, _ => 2 } }", "use crate::n::MADE;", "MADE");
    // A plain local name beside a function of the same name stays quiet: the compiler proves that one.
    let body = "fn p(v: i32) -> i32 { let max = v; max + 1 }";
    let r = run(&world("use crate::n::max;", body, ""), &world("", body, ""), "");
    assert!(r.starts_with("GREEN"), "{r}");
}
#[test]
fn v02_a_name_both_bound_and_called() {
    let body = "fn p() -> i32 { let max = max(1, 2); max }";
    swapped(body, "use crate::n::max;", "use std::cmp::*;", "NOT LISTED  meaning max() ");
    // Passed on, not called; and a name the prelude has too.
    swapped("fn p(v: X) -> i32 { let r = v.fold(max); let max = 1; r + max }", "use crate::n::max;", "use std::cmp::*;", "NOT LISTED  meaning max ");
    swapped("fn p(v: X) { v.each(drop); let drop = 1; }", "use crate::n::max as drop;", "", "NOT LISTED  meaning drop ");
    // Neither bound nor called: only outside globs know it.
    swapped("fn p(v: X) -> f64 { v.fold(hypot) }", "use std::f64::*;", "use std::f32::*;", "NOT LISTED  meaning hypot std::f64::* => std::f32::*");
}
#[test]
fn v03_trait_functions_by_path_and_in_macro_bodies() {
    let (n, f) = ("use crate::n::Scale;", "use crate::f::Scale;");
    swapped("fn p() -> f64 { f64::scale(2.0) }", n, f, "NOT LISTED  meaning .scale() ");
    swapped("fn p() -> f64 { <f64>::scale(2.0) }", n, f, "NOT LISTED  meaning .scale() ");
    swapped("fn p(v: X) -> f64 { v.map(f64::scale) }", n, f, "NOT LISTED  meaning .scale() ");
    swapped("fn p() -> u8 { f64::Z }", n, f, "NOT LISTED  meaning .Z() ");
    swapped("macro_rules! sc { ($e:expr) => { $e.scale() }; }\nfn p() -> f64 { sc!(2.0) }", n, f, "NOT LISTED  meaning .scale() ");
    swapped("macro_rules! sc { () => { format!(\"{KEY}\") }; }\nfn p() -> String { sc!() }", "use crate::n::KEY;", "use crate::f::KEY;", "NOT LISTED  meaning (macro)_\"KEY\" ");
    // The caller's own binding does not reach into the macro.
    swapped("macro_rules! sc { ($e:expr) => { match $e { LIMIT => 1, _ => 2 } }; }\nfn p() -> u8 { let LIMIT = 1; sc!(3) }", "use crate::n::LIMIT;", "", "NOT LISTED  meaning ");
}
#[test]
fn v04_a_name_hidden_in_one_block_only() {
    let (n, f) = ("use crate::n::max;", "use crate::f::max;");
    swapped("fn p() -> i32 { let a = { fn max(x: i32, y: i32) -> i32 { x } max(1, 2) }; a + max(1, 2) }", n, f, "NOT LISTED  meaning max() ");
    swapped("fn p() -> i32 { let a = { use std::cmp::max; max(1, 2) }; a + max(1, 2) }", n, f, "NOT LISTED  meaning max() ");
    swapped("fn p() -> i32 { let a = { const LIMIT: i32 = 1; LIMIT }; a + LIMIT }", "use crate::n::LIMIT;", "use crate::f::LIMIT;", "NOT LISTED  meaning LIMIT ");
}
#[test]
fn v05_a_glob_inside_a_function() {
    let body = "fn p() -> i32 { use crate::g::*; max(two(), 1) }";
    let mk = |g: &str| {
        let mut f = world("use crate::n::max;", body, "mod g;\n");
        f.push(("a/src/g.rs", format!("pub fn two() -> i32 {{ 2 }}\n{g}")));
        f
    };
    let r = run(&mk(""), &mk("pub fn max(a: i32, b: i32) -> i32 { b }\n"), "added fn a/src/g.rs::max");
    assert!(r.contains("NOT LISTED  meaning max() "), "{r}");
}
#[test]
fn v06_an_edited_item_shows_every_difference_and_its_names_are_compared() {
    let mk = |u: &str, x: &str, y: &str| world(u, &format!("fn p() -> i32 {{ let a = {x}; let b = 5; let c = b + b; let d = c + c; let e = {y}; max(a, d) }}"), "");
    let one = mk("use crate::n::max;", "2", "3");
    let l = "edited a/src/m.rs::p 1 difference 019bd639";
    let r = run(&mk("use crate::n::max;", "1", "3"), &one, l);
    assert!(r.starts_with("GREEN") && r.contains("let a = 1 ;") && r.contains("let a = 2 ;"), "{r}");
    // A second edit does not fit behind the written line, and it is shown.
    let r = run(&mk("use crate::n::max;", "1", "3"), &mk("use crate::n::max;", "2", "4"), l);
    assert!(r.contains("NOT LISTED  edited a/src/m.rs::p 2 differences") && r.contains("let e = 4 ;"), "{r}");
    let r = run(&mk("use crate::n::max;", "1", "3"), &mk("use crate::f::max;", "2", "3"), l);
    assert!(r.contains("NOT LISTED  meaning max() "), "{r}");
    // What stands around an edited item is still looked at.
    let v = |vis: &str, n: u8| world("", &format!("/// Doc {n}.\n{vis} fn p() -> u8 {{ {n} }}"), "");
    let r = run(&v("pub", 1), &v("", 2), "edited a/src/m.rs::p 1 difference 019bd639");
    assert!(r.contains("RED  visibility narrowed") && r.contains("NOT LISTED  doc a/src/m.rs::p") && r.contains("Doc 1.") && r.contains("Doc 2."), "{r}");
}
#[test]
fn v07_cfg_test_inside_an_item_that_changes_crate() {
    for body in ["pub fn p() -> u8 { if cfg!(test) { 1 } else { 2 } }", "pub fn p() -> u8 { #[cfg(not(test))] return 1; 2 }", "#[cfg(not(test))]\npub fn p() -> u8 { 1 }"] {
        let old: Files = vec![("a/src/lib.rs", body.into()), ("b/src/lib.rs", "pub fn g() {}\n".into())];
        let new: Files = vec![("a/src/lib.rs", String::new()), ("b/src/lib.rs", format!("pub fn g() {{}}\n{body}"))];
        let r = run(&old, &new, "");
        assert!(r.contains("NOT LISTED  place b/src/lib.rs::p cfg(") && r.contains("test"), "{r}");
    }
}
#[test]
fn v08_a_constant_as_a_macro_key_and_as_a_width() {
    swapped("fn p() -> X { json!({KEY: 1}) }", "use crate::n::KEY;", "use crate::f::KEY;", "NOT LISTED  meaning KEY: ");
    swapped("fn p() -> String { format!(\"{:>W$}\", 1) }", "use crate::n::W;", "use crate::f::W;", "NOT LISTED  meaning \"W\" ");
    swapped("fn p() -> String { format!(\"{0:.W$}\", 1) }", "use crate::n::W;", "use crate::f::W;", "NOT LISTED  meaning \"W\" ");
    swapped("fn p() -> String { format!(\"{ KEY }\") }", "use crate::n::KEY;", "use crate::f::KEY;", "NOT LISTED  meaning \"KEY\" ");
}
#[test]
fn v09_an_inherent_method_that_becomes_wider_than_a_trait_of_that_name() {
    let mk = |v: &str| world("", &format!("struct Q;\nimpl Q {{ {v} fn scale(self) -> f64 {{ 1.0 }} {v} fn other(self) {{}} }}"), "");
    let r = run(&mk(""), &mk("pub"), "");
    assert!(r.contains("NOT LISTED  visibility a/src/m.rs::Q::scale") && !r.contains("NOT LISTED  visibility a/src/m.rs::Q::other"), "{r}");
}
#[test]
fn v10_a_longer_path_through_an_outside_glob() {
    swapped("fn p() -> f64 { consts::PI as f64 }", "use std::f64::*;", "use std::f32::*;", "NOT LISTED  meaning consts::PI ");
    // A glob that comes or goes in a file that receives nothing, and one that the moved item leaves behind.
    let r = run(&world("", "fn p() {}", ""), &world("use std::io::*;", "fn p() {}", ""), "");
    assert!(r.contains("NOT LISTED  glob a::m std::io"), "{r}");
    let r = run(&world("use std::io::*;", "fn p() {}", ""), &world("", "", "fn p() {}"), "");
    assert!(r.contains("NOT LISTED  glob a - std::io"), "{r}");
}
#[test]
fn v11_the_profile_a_type_name_a_renamed_dependency_and_features() {
    let (o, n): (Files, Files) = (
        vec![("a/src/lib.rs", "pub fn p() {}\n".into()), ("b/src/lib.rs", "pub fn g() {}\n".into())],
        vec![("a/src/lib.rs", String::new()), ("b/src/lib.rs", "pub fn g() {}\npub fn p() {}\n".into())],
    );
    let with = |f: &Files, root: &str, b: &str| {
        let mut t: BTreeMap<String, String> = f.iter().map(|(p, t)| (format!("{CRATES}{p}"), t.clone())).collect();
        t.insert("cartalith-native/Cargo.toml".into(), root.into());
        t.insert(format!("{CRATES}a/Cargo.toml"), "[package]\n".into());
        t.insert(format!("{CRATES}b/Cargo.toml"), format!("[package]\n{b}"));
        Tree::build(t)
    };
    let go = |r0: &str, b0: &str, b1: &str| {
        let l = List::default();
        let mut r = compare(&with(&o, r0, b0), &with(&n, r0, b1), &l, &[]);
        r.close(&l, |_| true);
        r.text
    };
    let r = go("[profile.dev.package.b]\noverflow-checks = false\n", "", "");
    assert!(r.contains("NOT LISTED  profile a => b"), "{r}");
    assert!(!go("[profile.dev]\nopt-level = 1\n", "", "").contains("NOT LISTED"));
    let d = "[dependencies]\nnear = { package = \"far\", path = \"../far\" }\n";
    assert!(go("", d, d).contains("RED  parent: cartalith-native/crates/b/Cargo.toml: a dependency under another name"));
    let r = go("", "[dependencies]\nsj = { version = \"1\", features = [\"std\"] }\n", "[dependencies]\nsj = { version = \"1\", features = [\n  \"std\",\n  \"order\",\n] }\n");
    assert!(r.contains("NOT LISTED  depfeatures sj default,std => default,order,std"), "{r}");
    // Our own crates' features as well, and a list for tests is another list.
    let r = go("", "[dependencies]\na = { path = \"../a\" }\n", "[dependencies]\na = { path = \"../a\", features = [\"trace\"] }\n");
    assert!(r.contains("NOT LISTED  depfeatures a none => trace"), "{r}");
    let r = go("", "[dev-dependencies]\nsj = \"1\"\n", "[dependencies]\nsj = \"1\"\n");
    assert!(r.contains("NOT LISTED  depfeatures dev-sj default => none") && r.contains("NOT LISTED  depfeatures sj none => default"), "{r}");
    // The type moves, the function that prints its name does not.
    let body = "fn p() -> &'static str { std::any::type_name::<Q>() }";
    let a = world("use crate::Q;", body, "pub struct Q;\n");
    let mut b = world("use crate::q::Q;", body, "mod q;\n");
    b.push(("a/src/q.rs", "pub struct Q;\n".into()));
    let r = run(&a, &b, "");
    assert!(r.contains("NOT LISTED  place a/src/m.rs::p type_name"), "{r}");
}
#[test]
fn v12_a_map_names_modules_and_a_prefix_is_whole() {
    let mk = |b: &str| world("", b, "");
    let r = run(&mk("fn p() -> f64 { f64::MAX as f64 }"), &mk("fn p() -> f64 { f32::MAX as f64 }"), "map f64 => f32");
    assert!(r.contains("RED  map f64 => f32: `f64` is no module or crate of ours"), "{r}");
    let r = run(&mk("fn p(i: u8, j: u8) -> u8 { i }"), &mk("fn p(i: u8, j: u8) -> u8 { j }"), "map i => j");
    assert!(r.contains("RED  map i => j: `i` is no module"), "{r}");
    // A module's name is no licence for a local of that name.
    let r = run(&mk("fn p(n: u8, f: u8) -> u8 { n }"), &mk("fn p(n: u8, f: u8) -> u8 { f }"), "map n => f");
    assert!(r.contains("NOT LISTED  edited"), "{r}");
    let w = |b: &str| world("", &format!("struct In {{ n: u8 }}\nstruct Q {{ n: u8, s: In }}\nimpl Q {{ fn p(&self) -> u8 {{ {b} }} }}"), "");
    let r = run(&w("self.n * 10 + self.n"), &w("self.s.n * 10 + self.n"), "self-prefix s");
    assert!(r.contains("NOT LISTED  unprefixed a/src/m.rs::Q::p n"), "{r}");
}
#[test]
fn v13_a_meaning_is_counted() {
    let two = "fn p() -> i32 { max(1, 2) }\nfn q() -> i32 { max(3, 4) }";
    let r = run(&world("use crate::n::max;", two, ""), &world("use crate::f::max;", two, ""), "meaning max() a/src/n.rs::max => a/src/f.rs::max");
    assert!(r.contains("NOT LISTED  meaning max() a/src/n.rs::max => a/src/f.rs::max x2"), "{r}");
}
#[test]
fn v14_a_name_that_moves_along_is_not_asked_for() {
    // `off` stands in both modules; one of them moves with its caller, `lerp` does not.
    let body = "use crate::near::lerp;\nfn off() -> f32 { 1.0 }\nfn p() -> f32 { lerp(off(), 2.0) }\n";
    let rest = |m: &str| vec![("a/src/lib.rs", m.to_string()), ("a/src/near.rs", format!("{NEAR}fn off() {{}}\n")), ("a/src/far.rs", FAR.into())];
    let mut a = rest("mod near;\nmod far;\nmod o;\n");
    a.push(("a/src/o.rs", body.into()));
    let mut b = rest("mod near;\nmod far;\nmod m;\n");
    b.push(("a/src/m.rs", body.into()));
    let r = run(&a, &b, "name lerp -> a/src/near.rs::lerp\nmod + a::m Private # moved\nmod - a::o Private # moved\n");
    assert!(r.starts_with("GREEN"), "{r}");
}
#[test]
fn v15_ignored_copies_and_the_program_a_test_stands_in() {
    let prog = |p: &str, n: &[&str]| format!("     Running tests/{p}.rs (target/debug/deps/{p}-0a1b.exe)\n{}\n{} tests, 0 benchmarks\n", n.iter().map(|n| format!("{n}: test\n")).collect::<String>(), n.len());
    let all = prog("x", &["t", "u"]) + &prog("y", &["t"]);
    let go = |b: &str, ia: String, ib: String, l: &str| lists::tests(&[all.clone(), b.into(), ia, ib], &List::read(l).unwrap());
    let (x, y) = (prog("x", &["t"]), prog("y", &["t"]));
    assert!(go(&all, x.clone(), x.clone(), ""));
    assert!(!go(&all, x.clone(), x.clone() + &y, ""), "both copies ignored now");
    assert!(!go(&all, x, y.clone(), ""), "the other copy ignored now");
    // Lost in one program, new in another.
    let moved = prog("x", &["t"]) + &prog("y", &["t", "u"]);
    assert!(!go(&moved, y.clone(), y.clone(), ""));
    assert!(go(&moved, y.clone(), y.clone(), "testprogram x => y 1"));
    // A record's form, without the folder, reads the same.
    let cut = |s: &str| s.replace("target/debug/deps/", "");
    assert!(lists::tests(&[cut(&all), cut(&moved), cut(&y), y], &List::read("testprogram x => y 1").unwrap()));
}
#[test]
fn v16_a_finding_that_went_leaves_no_place() {
    let j = "{\"reason\":\"compiler-message\",\"message\":{\"message\":\"m\",\"code\":{\"code\":\"clippy::x\"},\"spans\":[{\"file_name\":\"a.rs\",\"line_start\":1,\"column_start\":1,\"is_primary\":true}]}}\n{\"reason\":\"build-finished\",\"success\":true}\n";
    assert!(lists::lint(j, Some("1\tclippy::x\tm\n".into()), None, &[]));
    assert!(!lists::lint(j, Some("2\tclippy::x\tm\n".into()), None, &[]));
    assert!(!lists::lint(j, Some("1\tclippy::x\tm\n1\tclippy::y\tgone\n".into()), None, &[]));
}
/// The class the check found, looked for on purpose: a program that still compiles because a name silently became something else.
#[test]
fn c01_a_name_that_silently_became_something_else() {
    // A field in shorthand: the value is a name like any other; the field alone is not.
    swapped("fn p() -> S { S { LIMIT } }", "use crate::n::LIMIT;", "use crate::f::LIMIT;", "NOT LISTED  meaning LIMIT ");
    swapped("fn p() -> S { S { max } }", "use crate::n::max;", "use crate::f::max;", "NOT LISTED  meaning max ");
    let r = run(&world("use crate::n::max;", "fn p() -> S { S { max: 1 } }", ""), &world("", "fn p() -> S { S { max: 1 } }", ""), "");
    assert!(r.starts_with("GREEN"), "{r}");
    // The variants of an enum through a glob, in a pattern that this tool does not parse.
    swapped("fn p(v: X) -> bool { matches!(v, Aa) }", "use crate::n::Kind::*;", "", "NOT LISTED  meaning Aa ");
    swapped("fn p(v: X) -> bool { matches!(v, Less) }", "use std::cmp::Ordering::*;", "", "NOT LISTED  meaning Less ");
    // Names the prelude has as well.
    swapped("fn p(v: X) { drop(v) }", "use crate::n::max as drop;", "", "NOT LISTED  meaning drop() ");
    swapped("fn p() -> X { Vec::new() }", "use crate::n::Unit as Vec;", "", "NOT LISTED  meaning Vec::new() ");
    swapped("fn p(v: X) -> bool { match v { None => true, _ => false } }", "use crate::n::ST as None;", "", "NOT LISTED  meaning None ");
    // A type parameter and an item of that name; a primitive and an item of that name.
    swapped("fn p<Unit>(v: Unit) {}", "use crate::n::Unit;", "", "NOT LISTED  meaning Unit ");
    swapped("fn p(v: u8) {}", "use crate::n::Unit as u8;", "", "NOT LISTED  meaning u8 ");
    // Macros: ours before std's, and one from an outside glob.
    let body = "fn p() -> X { vec![1] }";
    let mac = |m: &str| vec![("a/src/lib.rs", format!("{m}mod m;\n")), ("a/src/m.rs", body.to_string())];
    let r = run(&mac("macro_rules! vec { ($x:expr) => { $x }; }\n"), &mac(""), "deleted macro_rules a/src/lib.rs::vec");
    assert!(r.contains("NOT LISTED  meaning vec! "), "{r}");
    swapped("fn p() { hello!() }", "use outer::*;", "use other::*;", "NOT LISTED  meaning hello! ");
    // Labels and lifetimes are declared inside the item that uses them: they are its tokens.
    swapped_text("fn p() { 'a: loop { 'b: loop { break 'a; } } }", "break 'a", "break 'b");
    swapped_text("fn p<'a, 'b>(x: &'a u8, y: &'b u8) -> &'a u8 { x }", "-> &'a", "-> &'b");
    // A glob inside a function whose crate is another one now.
    let glob = "fn p() -> u8 { use outer::*; one() }";
    let r = run(&world("use alpha as outer;", glob, ""), &world("use beta as outer;", glob, ""), "");
    assert!(r.contains("NOT LISTED  meaning use_outer: alpha => beta"), "{r}");
    // A module of ours that takes the name of an outside crate.
    let far = "fn p() -> u8 { outer::one() }";
    let r = run(&world("", far, ""), &world("use crate::f as outer;", far, ""), "");
    assert!(r.contains("NOT LISTED  meaning outer::one() "), "{r}");
}
#[track_caller]
fn swapped_text(body: &str, from: &str, to: &str) {
    let r = run(&world("", body, ""), &world("", &body.replace(from, to), ""), "");
    assert!(body.contains(from) && r.contains("NOT LISTED  edited a/src/m.rs::p"), "{r}");
}
#[test]
fn c02_a_trait_from_outside_that_only_the_new_place_imports() {
    let (a, b) = ("use std::fmt::Write;\nuse std::collections::HashMap;", "use std::io::Write;\nuse std::collections::BTreeMap;");
    let body = "fn p(v: X) { write!(v, \"x\"); }\nfn q(m: BTreeMap<u8, u8>, n: HashMap<u8, u8>) {}";
    let r = run(&world(a, body, ""), &world(b, body, ""), "");
    assert!(r.contains("NOT LISTED  trait a::m std::io::Write"), "{r}");
    assert!(!r.contains("NOT LISTED  trait a::m std::collections"), "used by name, so compared by name:\n{r}");
}

// ---- the mends after the second check (the same README, "Second check"), for T5 above all ----

const T5S: &str = "pub struct S { pub n: i32, pub k: Vec<u8> }\npub struct W { pub s: S, pub m: i32 }\n";
fn one(t: String) -> Files {
    vec![("a/src/lib.rs", t)]
}
#[test]
fn w01_a_field_that_stays_behind() {
    // `n` stays in W while S has it: one file writes the new one, another reads the old one.
    let both = T5S.replace("pub m: i32", "pub m: i32, pub n: i32");
    let set = |b: &str| format!("impl W {{ pub fn set(&mut self) {{ {b} = 7; }} }}\nmod other;\n");
    let mk = |s: &str, b: &str, get: &str| vec![("a/src/lib.rs", format!("{s}{}", set(b))), ("a/src/other.rs", format!("use crate::W;\nimpl W {{ pub fn get(&self) -> i32 {{ {get} }} }}\n"))];
    let r = run(&mk(&both, "self.n", "self.n"), &mk(&both, "self.s.n", "self.n"), "self-prefix s");
    assert!(r.contains("NOT LISTED  unprefixed a/src/other.rs::W::get n"), "{r}");
    // Read through another name than `self`: only the two places tell.
    let get = "let w = self; w.n";
    let r = run(&mk(&both, "self.n", get), &mk(&both, "self.s.n", get), "self-prefix s");
    assert!(r.contains("NOT LISTED  two-places n in W and S"), "{r}");
    // A field that is copied and not moved is said without the prefix too, also when `s` was there before (T5-b and later).
    let r = run(&one(T5S.into()), &one(both.clone()), "");
    assert!(r.contains("NOT LISTED  two-places n in W and S"), "{r}");
    // Moved whole: nothing to say.
    let old = "pub struct S { pub k: Vec<u8> }\npub struct W { pub s: S, pub m: i32, pub n: i32 }\n";
    let r = run(&mk(old, "self.n", "self.n"), &mk(T5S, "self.s.n", "self.s.n"), "self-prefix s");
    assert!(!r.contains("two-places") && !r.contains("unprefixed") && !r.contains("NOT LISTED  value"), "{r}");
    // The prefix must be a field that holds a struct of ours.
    let r = run(&one("impl W { fn f(&self) -> u8 { self.x } }\n".into()), &one("impl W { fn f(&self) -> u8 { self.s.x } }\n".into()), "self-prefix s");
    assert!(r.contains("RED  self-prefix s: no struct has a field `s`"), "{r}");
}
#[test]
fn w02_a_start_value_that_changes_on_the_way() {
    let old = |n: &str| one(format!("struct S {{ k: M<u8, u8> }}\nstruct W {{ s: S, n: i32, m: i32 }}\nimpl W {{ fn new() -> W {{ W {{ n: {n}, m: 2, s: S {{ k: M::<u8, u8>::new() }} }} }} }}\n"));
    let new = |n: &str, m: &str, t: &str| one(format!("struct S {{ k: M<u8, u8>, n: {t} }}\nstruct W {{ s: S, m: i32 }}\nimpl W {{ fn new() -> W {{ W {{ m: {m}, s: S {{ k: M::<u8, u8>::new(), n: {n} }} }} }} }}\n"));
    let v = "NOT LISTED  value a/src/lib.rs::";
    assert!(!run(&old("1"), &new("1", "2", "i32"), "").contains(v));
    let r = run(&old("1"), &new("0", "2", "i32"), "");
    assert!(r.contains(&format!("{v}W::new n: 1 => 0")), "{r}");
    let r = run(&old("1"), &new("1", "3", "i32"), "");
    assert!(r.contains(&format!("{v}W::new m: 2 => 3")), "{r}");
    let r = run(&old("1"), &new("1", "2", "i64"), "");
    assert!(r.contains(&format!("{v}W n: i32 => i64 in a/src/lib.rs::S")), "{r}");
    // Two fields that exchange their values, and a value with a comma in it.
    let two = |a: &str, b: &str| one(format!("impl W {{ fn new() -> W {{ W {{ p: {a}, q: {b} }} }} }}\n"));
    let r = run(&two("f(1, 2)", "1"), &two("f(1, 3)", "1"), "");
    assert!(r.contains(&format!("{v}W::new p: f ( 1 , 2 ) => f ( 1 , 3 )")), "{r}");
    let r = run(&two("5", "6"), &two("6", "5"), "");
    assert!(r.contains(&format!("{v}W::new p: 5 => 6")) && r.contains(&format!("{v}W::new q: 6 => 5")), "{r}");
    // The start values go into a function of their own; one is forgotten and left to a base.
    let r = run(
        &old("1"),
        &one("struct S { k: M<u8, u8>, n: i32 }\nstruct W { s: S, m: i32 }\nimpl W { fn new() -> W { W { m: 2, s: S::start() } } }\nimpl S { fn start() -> S { S { n: 4, k: M::<u8, u8>::new() } } }\n".into()),
        "",
    );
    assert!(r.contains(&format!("{v}W::new n: 1 => 4 in a/src/lib.rs::S::start")) && !r.contains("k: M"), "{r}");
    let r = run(&two("5", "6"), &one("impl W { fn new() -> W { W { p: 5, ..D::new() } } }\n".into()), "");
    assert!(r.contains(&format!("{v}W::new q: 6 => (gone)")) && r.contains(&format!("{v}W::new ..: (new) => D::new ( )")), "{r}");
}
#[test]
fn w03_an_edited_line_holds_for_one_text_only() {
    let e = |q: u8, r: u8| one(format!("pub fn f() -> i32 {{ let q = {q}; let r = {r}; q * 0 + r }}\n"));
    let r = run(&e(1, 2), &e(5, 2), "");
    let line = r.lines().find_map(|l| l.strip_prefix("NOT LISTED  ")).unwrap().to_string();
    assert!(run(&e(1, 2), &e(5, 2), &line).starts_with("GREEN"));
    let r = run(&e(1, 2), &e(1, 3), &line);
    assert!(r.contains("NOT LISTED  edited a/src/lib.rs::f 1 difference"), "{r}");
}
#[test]
fn w04_a_helper_that_changes_its_type() {
    let t = |wn: &str| format!("pub struct S {{ pub n: i32 }}\nimpl S {{ pub fn cap(&self) -> i32 {{ 9 }} pub const K: i32 = 9; }}\npub struct W {{ pub s: S{wn} }}\nimpl W {{ pub fn cap(&self) -> i32 {{ 1 }} pub const K: i32 = 1; }}\n");
    let go = |body: &str, wn: &str| run(&one(format!("{}impl W {{ pub fn run(&self) -> i32 {{ {body} }} }}\n", t(wn))), &one(format!("{}impl S {{ pub fn run(&self) -> i32 {{ {body} }} }}\n", t(wn))), "");
    for (body, wn, x) in [("self.cap()", "", "cap()"), ("Self::cap(self)", "", "cap"), ("Self::K", "", "K"), ("self.n", ", pub n: i32", "n")] {
        let r = go(body, wn);
        assert!(r.contains(&format!("NOT LISTED  othertype a/src/lib.rs::S::run {x}")), "{body}:\n{r}");
    }
    // Both move: the same helper as before.
    let r = run(
        &one("struct S;\nstruct W { s: S }\nimpl W { fn cap(&self) -> i32 { 1 } fn run(&self) -> i32 { self.cap() } }\n".into()),
        &one("struct S;\nstruct W { s: S }\nimpl S { fn cap(&self) -> i32 { 1 } fn run(&self) -> i32 { self.cap() } }\n".into()),
        "",
    );
    assert!(!r.contains("othertype"), "{r}");
    // It leaves a type whose trait has a method of that name: a forgotten caller lands there.
    let r = run(
        &one("struct S;\nstruct W;\nimpl std::io::Read for W { fn read(&self) -> i32 { 70 } }\nimpl W { fn read(&self) -> i32 { 1 } }\n".into()),
        &one("struct S;\nstruct W;\nimpl std::io::Read for W { fn read(&self) -> i32 { 70 } }\nimpl S { fn read(&self) -> i32 { 1 } }\n".into()),
        "",
    );
    assert!(r.contains("NOT LISTED  othertype a/src/lib.rs::S::read leaves-W-with-a-trait's"), "{r}");
}
#[test]
fn w05_an_included_file_under_another_module() {
    let inc = |x: bool| {
        let p = "#[path = \"../../src/m.rs\"] mod m;";
        format!("mod x {{ pub fn helper() -> u8 {{ 1 }} {} }}\nmod y {{ pub fn helper() -> u8 {{ 5 }} {} }}\n", if x { p } else { "" }, if x { "" } else { p })
    };
    let f = |x| vec![("a/src/lib.rs", "mod m;\nfn helper() -> u8 { 1 }\n".into()), ("a/src/m.rs", "pub fn f() -> u8 { super::helper() }\n".into()), ("a/tests/t.rs", inc(x))];
    let r = run(&f(true), &f(false), "");
    assert!(r.contains("NOT LISTED  meaning super::helper() a/tests/t.rs::x::helper => a/tests/t.rs::y::helper"), "{r}");
}
#[test]
fn w06_an_outside_trait_that_is_named_elsewhere_or_gone() {
    let body = "fn p(v: X) { write!(v, \"x\"); }";
    let near = "use std::io::Write;\npub fn other(_: &mut dyn Write) {}\n";
    let old = vec![("a/src/lib.rs", format!("mod m;\nuse std::fmt::Write;\n{body}\n")), ("a/src/m.rs", near.to_string())];
    let r = run(&old, &vec![("a/src/lib.rs", "mod m;\n".into()), ("a/src/m.rs", format!("{near}{body}\n"))], "");
    assert!(r.contains("NOT LISTED  trait a::m std::io::Write"), "{r}");
    let body = "fn p(v: X) { v.write_str(\"x\"); }";
    let r = run(&world("use std::fmt::Write;", body, ""), &world("", body, ""), "");
    assert!(r.contains("NOT LISTED  trait a::m - std::fmt::Write"), "{r}");
}
#[test]
fn w07_a_crate_that_runs_no_tests_and_other_small_things_of_a_manifest() {
    let mk = |t: &str| vec![("a/src/lib.rs", "pub fn p() -> X { std::env::var(\"CARGO_PKG_NAME\") }\n".to_string()), ("a/Cargo.toml", format!("[package]\n{t}"))];
    let tree = |f: &Files| Tree::build(f.iter().map(|(p, t)| (format!("{CRATES}{p}"), t.clone())).collect());
    let go = |t: &str| {
        let l = List::default();
        let mut r = compare(&tree(&mk("")), &tree(&mk(t)), &l, &[]);
        r.close(&l, |_| true);
        r.text
    };
    assert!(go("[lib]\ntest = false\n").contains("NOT LISTED  notests a"));
    assert!(go("[features]\ndefault = [\"serde_json/preserve_order\"]\n").contains("NOT LISTED  depfeatures serde_json none => preserve_order"));
    let r = run(&vec![("a/src/lib.rs", "pub fn p() -> X { std::env::var(\"CARGO_PKG_NAME\") }\n".into())], &vec![("b/src/lib.rs", "pub fn p() -> X { std::env::var(\"CARGO_PKG_NAME\") }\n".into())], "");
    assert!(r.contains("NOT LISTED  place b/src/lib.rs::p env(CARGO_PKG_NAME)"), "{r}");
}
#[test]
fn w08_the_lint_list_takes_nothing_new_in_unasked() {
    let j = |m: &[&str]| {
        let mut t: String = m.iter().map(|m| format!("{{\"reason\":\"compiler-message\",\"message\":{{\"level\":\"warning\",\"message\":\"{m}\",\"code\":{{\"code\":\"clippy::x\"}},\"spans\":[{{\"is_primary\":true,\"file_name\":\"f.rs\",\"line_start\":1,\"column_start\":1}}]}}}}\n")).collect();
        t += "{\"reason\":\"build-finished\",\"success\":true}\n";
        t
    };
    let p = std::env::temp_dir().join(format!("move_check_w08_{}.tsv", std::process::id()));
    let go = |t: &str, new: &[&str]| lists::lint(t, None, Some(p.to_str().unwrap().into()), &new.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    let lines = || std::fs::read_to_string(&p).unwrap().lines().filter(|l| !l.starts_with('#')).count();
    assert!(go(&j(&["m", "k"]), &[]) && lines() == 2, "the first list is written as it is");
    assert!(go(&j(&["m"]), &[]) && lines() == 1, "one fewer needs no word");
    assert!(!go(&j(&["m", "n"]), &[]) && lines() == 1, "one more is refused, and the list stands as it was");
    assert!(!go(&j(&["m"]), &["clippy::x: n"]), "a name for nothing");
    assert!(go(&j(&["m", "n"]), &["clippy::x: n"]) && lines() == 2);
    std::fs::remove_file(&p).unwrap();
}

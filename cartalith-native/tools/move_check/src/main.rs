//! Proves that a commit which moves code changed nothing else (REFACTOR_PLAN.md step P-1).
//!
//! ```text
//! cd cartalith-native/tools/move_check
//! cargo run -q -- commits <parent> <step> [--list FILE]
//! cargo run -q -- tests <parent names> <step names> <parent ignored> <step ignored> [--list FILE]
//! cargo run -q -- lint <clippy json> --against ../clippy_list.tsv      (or --write FILE)
//! cargo run -q -- sight <commit>       (how many names this tool can place, and which not)
//! cargo test                           (the tool's own mutants)
//! ```
//! Exit 0: green. 1: red. Anything else: the tool could not run, which is red too.
//!
//! **How a step uses it.** Commit the move (text verbatim: no rustfmt, no other edit), run `commits`, read every
//! `NOT LISTED` line, and write it into the step's list only when it is meant, with a reason behind ` #`. The list is
//! part of the step's evidence. An entry the step does not need is red as well. `edited` entries are **not proven**: read them.
//!
//! Example, T1 (`params.rs` to the engine):
//! ```text
//! map crate::params => cartalith_engine::params            # callers; a prefix, longest first
//! deleted moddoc cartalith-x/src/old.rs::moddoc            # an item without a twin
//! added fn cartalith-x/src/new.rs::wrapper                 # new code
//! edited cartalith-engine/tests/layering.rs::the_pins      # changed by hand: not proven here
//! doc cartalith-x/src/new.rs::f                            # its doc comment changed
//! name lerp -> cartalith-jsmath/src/lib.rs::lerp           # a moved item uses a name the workspace has twice
//! glob cartalith-civ::journey super                        # `use super::*` in a module that received code
//! place cartalith-x/src/new.rs::f env!(CARGO_PKG_VERSION)  # its value depends on where it stands
//! static cartalith-x/src/new.rs::CACHE                     # state moved; static-twice: now two copies in one program
//! cfg cfg(test) => -                                        # the conditions around the moved items; covers every item it prints
//! home <file> - <program>                                  # a program that included the file no longer does
//! feature, edition, meaning, notcompiled, visibility               # copied from the output
//! file cartalith-native/Cargo.lock                         # a changed file the tool cannot judge; a folder under docs/evidence/ may end in `*`
//! self-prefix s                                            # `self.x` became `self.s.x` (T5)
//! test old::name => new::name                              # tests mode; `*` at both ends for a whole module
//! testcopies some::name 2 => 1                             # a test that ran in two programs runs in one
//! ```
//!
//! **The names for `tests`**, on the parent and on the step, from `cartalith-native/` in Git Bash:
//! ```text
//! cargo test --workspace --no-fail-fast -- --list > names.txt 2>&1
//! cargo test --workspace --no-fail-fast -- --list --ignored > ignored.txt 2>&1
//! ```
//! **The clippy output for `lint`:** `cargo clippy --workspace --all-targets --keep-going --message-format=json -- --cap-lints warn > clippy.json`
//!
//! **Why Rust and `syn`, not a Python script:** the tokens and the item structure come from the parser the ecosystem uses, and it
//! refuses what it does not know. **What it cannot see** stands in
//! `docs/evidence/refactor-p1-2026-12-28/README.md`; the step's other gates must cover that.

mod compare;
mod lists;
#[cfg(test)]
mod tests;
mod tree;

use compare::{List, compare};
use std::collections::BTreeMap;
use std::io::Write;
use std::process::{Command, Stdio, exit};
use tree::{CRATES, Tree};

fn git(args: &[&str], input: Option<String>) -> Vec<u8> {
    let mut c = Command::new("git").args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("git must run");
    let mut si = c.stdin.take().unwrap();
    // On a thread: git answers while it still reads, and a full pipe would stop both.
    let w = std::thread::spawn(move || si.write_all(input.unwrap_or_default().as_bytes()));
    let out = c.wait_with_output().unwrap();
    let _ = w.join();
    assert!(out.status.success(), "git {args:?} failed");
    out.stdout
}

/// The Rust files and manifests of the crates at a commit.
fn files_at(top: &str, commit: &str) -> BTreeMap<String, String> {
    let ls = String::from_utf8(git(&["-C", top, "-c", "core.quotepath=off", "ls-tree", "-r", commit, "--", CRATES], None)).unwrap();
    let want: Vec<(String, String)> = ls
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .filter(|(_, p)| p.ends_with(".rs") || p.ends_with("Cargo.toml"))
        .map(|(m, p)| (m.split(' ').nth(2).unwrap().to_string(), p.to_string()))
        .collect();
    let ask: String = want.iter().map(|w| format!("{}\n", w.0)).collect();
    let raw = git(&["-C", top, "cat-file", "--batch"], Some(ask));
    let mut at = 0;
    let mut out = BTreeMap::new();
    for (_, p) in want {
        let nl = at + raw[at..].iter().position(|b| *b == b'\n').unwrap();
        let size: usize = std::str::from_utf8(&raw[at..nl]).unwrap().rsplit(' ').next().unwrap().parse().unwrap();
        let text = std::str::from_utf8(&raw[nl + 1..nl + 1 + size]).unwrap_or_else(|_| panic!("{p} is not UTF-8"));
        // rustc reads CRLF as LF too.
        out.insert(p, text.replace("\r\n", "\n"));
        at = nl + 1 + size + 1;
    }
    out
}

fn read(p: &str) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

fn commits(top: &str, a: &str, b: &str, list: &List) -> bool {
    let diff = String::from_utf8(git(&["-C", top, "-c", "core.quotepath=off", "diff", "--no-renames", "--name-only", a, b], None)).unwrap();
    let changed: Vec<String> = diff.lines().map(str::to_string).collect();
    let (old, new) = (Tree::build(files_at(top, a)), Tree::build(files_at(top, b)));
    let mut rep = compare(&old, &new, list, &changed);
    let mut md = 0;
    for f in &changed {
        if f.starts_with(CRATES) && f.ends_with(".rs") {
            continue;
        }
        if f.ends_with(".md") && !f.starts_with(CRATES) {
            md += 1;
        } else {
            rep.needs.entry(format!("file {f}")).or_default();
        }
    }
    rep.info.push(format!("{} files changed, {md} of them .md (not judged)", changed.len()));
    // Names and files that something outside the compiler reaches as text.
    let mut names: Vec<String> = compare::gone_from_place(&old, &new);
    names.retain(|n| n.len() >= 6);
    if !names.is_empty() {
        let mut c = Command::new("git");
        c.args(["-C", top, "grep", "-nF", "-f", "-", b, "--", "*.gd", "*.tscn", "*.py", "*.sh", "*.js", "*.rs", "*_func_shape_list.txt"]);
        c.args([":!cartalith-native/docs/evidence", ":!archive", ":!html", ":!reference"]);
        let mut p = c.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let mut si = p.stdin.take().unwrap();
        let t = names.join("\n") + "\n";
        let w = std::thread::spawn(move || si.write_all(t.as_bytes()));
        let out = String::from_utf8_lossy(&p.wait_with_output().unwrap().stdout).into_owned();
        let _ = w.join();
        for l in out.lines() {
            rep.info.push(format!("named as text: {}", l.chars().take(200).collect::<String>()));
        }
    }
    let ok = rep.close(list, |w| !w.starts_with("test"));
    print!("{}", rep.text);
    ok
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut opt = |name: &str| {
        args.iter().position(|a| a == name).map(|k| {
            args.remove(k);
            args.remove(k)
        })
    };
    let (list, against, write) = (opt("--list"), opt("--against"), opt("--write"));
    let list = match List::read(&list.map_or(String::new(), |p| read(&p))) {
        Ok(l) => l,
        Err(e) => {
            println!("RED  {e}");
            exit(1)
        }
    };
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let ok = match a[..] {
        ["commits", x, y] => {
            let top = String::from_utf8(git(&["rev-parse", "--show-toplevel"], None)).unwrap();
            commits(top.trim(), x, y, &list)
        }
        ["sight", x] => {
            let top = String::from_utf8(git(&["rev-parse", "--show-toplevel"], None)).unwrap();
            let (ours, outside, blind) = Tree::build(files_at(top.trim(), x)).sight();
            println!("names with a workspace meaning {ours}, outside {outside}, unknown {} in {} spellings", blind.values().sum::<usize>(), blind.len());
            blind.iter().for_each(|(n, c)| println!("{c}\t{n}"));
            true
        }
        ["tests", x, y, ix, iy] => lists::tests(&[read(x), read(y), read(ix), read(iy)], &list),
        ["lint", j] => lists::lint(&read(j), against.map(|p| read(&p)), write),
        _ => {
            println!("use: commits | tests | lint; see the head of src/main.rs");
            exit(2)
        }
    };
    println!("{}", if ok { "GREEN" } else { "NOT GREEN" });
    exit(if ok { 0 } else { 1 })
}

//! **No text a user can read contains the developer words that Ruling LC item 42 removed** (owner, 2026-12-22: "all
//! developer language becomes plain sentences"; `docs/evidence/refactor-r1.5-gui-texts-2026-12-23/README.md`).
//!
//! Reads the string literals of the Godot shell's scripts and of the Rust files whose text reaches the screen, joins the
//! ones that are added together, and fails with file, line and text on each word of [`BANNED`]. Comments, log lines
//! (`push_warning`, `print`, ...) and test code are left out. It is a word list, not a style check: a clumsy text passes.
//! A mutant is any banned word put into a tooltip, and [`tests::the_scan_sees_a_word`] is one that always runs.

use std::path::{Path, PathBuf};

/// Words of the workshop. Each stood in a text before 2026-12-23. `=` in front means "as a whole word", otherwise a part
/// of a text counts. Case counts, so a name such as "Reference" in a menu title stays possible; a word that can open a
/// sentence stands here with a capital too.
const BANNED: &[&str] = &[
    "the reference", "The reference", "this port", "This port", "=canvas", "=milestone", "Ruling ", "this build", "This build", "=codebase",
    ".rs", ".gd", "::", "heightfield", "Not built", "not built yet", "Not wired", "Partly built", "Still owed", "unbuilt",
    "=ported", "GDExtension", "cdylib", "PlanetParams", "a later milestone", "No emission", "engine-side", "O(1)",
    "SS2.", "2026-", "2025-", "Reference control", "=scrubs", "the shell", "=v3", "no key emitted",
    "the engine", "The engine", "=raster", "=cdylib", "Dijkstra", "Catmull", "polyline", "=tid", "flow-accumulation", "cascaded",
    "=marquee", "landmark vocabulary", "the worker thread", "main thread", "in this build", "Inert ", "Cartography ▸",
];

/// Words that are developer language when they are the WHOLE text: a button or a heading of one word, which [`is_text`]
/// takes for a key. Capitals only, so a key such as `"unbuilt"` stays possible.
const BANNED_ALONE: &[&str] = &["Unbuilt", "Placeholder", "TODO", "Stub", "Unimplemented", "Deprecated"];

/// Parts of a script whose texts are for us and stand on no screen: the file, where the part starts and where it ends.
/// `PHONE_ABSENT` holds the ruling behind each command that the phone leaves out.
const EXEMPT: &[(&str, &str, &str)] = &[
    ("menus.gd", "const PHONE_ABSENT", "\n}"),
];

/// A function's name in a text: a word with an underscore in it and `(` right behind it.
fn names_a_function(t: &str) -> bool {
    t.match_indices('(').any(|(i, _)| {
        let w: String = t[..i].chars().rev().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
        w.contains('_')
    })
}

/// Shell scripts that hold no text for the user, or text that is meant for us: the diagnostic report, the credits (they
/// name the project's sources), the shaders' helpers, and the loading screen's jokes, which stay as they are (owner).
const SKIPPED: &[&str] = &["diagnostic_report.gd", "credits.gd", "dcc_icons.gd", "loading_messages.gd"];

/// One literal, or several joined by `+`: the line it starts on and its text.
type Text = (usize, String);

/// The user-facing literals of GDScript `src`. A literal inside a call of a log function is left out, at any depth.
fn gd_texts(src: &str) -> Vec<Text> {
    const LOGS: &[&str] = &["push_warning", "push_error", "print", "printerr", "print_rich", "gen_log", "assert", "preload", "load"];
    let b: Vec<char> = src.chars().collect();
    let (mut out, mut line, mut i) = (Vec::<Text>::new(), 1usize, 0usize);
    let (mut calls, mut word) = (Vec::<bool>::new(), String::new());
    // True while the last thing read is a literal followed by `+`, so the next literal continues it.
    let (mut joins, mut after_text) = (false, false);
    while i < b.len() {
        let c = b[i];
        match c {
            '\n' => line += 1,
            '#' => {
                while i < b.len() && b[i] != '\n' {
                    i += 1;
                }
                continue;
            }
            '"' | '\'' => {
                let (at, logged) = (line, calls.iter().any(|&l| l));
                let mut t = String::new();
                i += 1;
                while i < b.len() && b[i] != c {
                    if b[i] == '\\' && i + 1 < b.len() {
                        i += 1;
                        t.push(if b[i] == 'n' { '\n' } else { b[i] });
                    } else {
                        t.push(b[i]);
                    }
                    line += usize::from(b[i] == '\n');
                    i += 1;
                }
                if joins && !logged && !out.is_empty() {
                    out.last_mut().expect("just checked").1.push_str(&t);
                } else if !logged {
                    out.push((at, t));
                }
                (joins, after_text) = (false, !logged);
            }
            '+' if after_text => (joins, after_text) = (true, false),
            '(' => {
                calls.push(LOGS.contains(&word.as_str()));
                (joins, after_text) = (false, false);
            }
            ')' | '%' | ',' | '[' | ']' | '{' | '}' => {
                if c == ')' {
                    calls.pop();
                }
                (joins, after_text) = (false, false);
            }
            _ => {}
        }
        if c.is_alphanumeric() || c == '_' {
            word.push(c);
        } else if !c.is_whitespace() || c == '\n' {
            word.clear();
        }
        i += 1;
    }
    out
}

/// The banned words in `text`, by [`BANNED`]'s rule.
fn banned_in(text: &str) -> Vec<&'static str> {
    BANNED
        .iter()
        .filter(|w| match w.strip_prefix('=') {
            Some(whole) => text.split(|c: char| !c.is_alphanumeric()).any(|p| p == whole),
            None => text.contains(**w),
        })
        .copied()
        .collect()
}

/// True for a literal that is a text and not a key, a path, a node name or a drawing: it has a space, and no markup.
fn is_text(t: &str) -> bool {
    t.trim().contains(' ') && !t.contains("<svg") && !t.contains("res://") && !t.contains("uniform ")
}

/// Every hit in GDScript `src`, as "line: words: start of the text".
fn hits(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (line, t) in gd_texts(src) {
        let mut found = if is_text(&t) { banned_in(&t) } else { Vec::new() };
        found.extend(BANNED_ALONE.iter().filter(|w| t.trim() == **w));
        if is_text(&t) && names_a_function(&t) {
            found.push("a function's name");
        }
        if !found.is_empty() {
            out.push(format!("{line}: {found:?}: {}", t.chars().take(110).collect::<String>()));
        }
    }
    out
}

/// The shell's own scripts: `shell/**.gd`. Probes and drives (`_*.gd`, `tools/`) are not the app.
fn shell_scripts(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).expect("the shell folder").flatten() {
        let p = e.path();
        if p.is_dir() {
            shell_scripts(&p, out);
        } else if p.extension().is_some_and(|x| x == "gd") && !SKIPPED.contains(&p.file_name().unwrap().to_str().unwrap()) {
            out.push(p);
        }
    }
}

/// Protects: the owner's Ruling LC item 42, the shell half, with the map's own script `map_overlay.gd`. What is left out:
/// [`SKIPPED`] and [`EXEMPT`].
#[test]
fn no_shell_text_holds_a_developer_word() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../godot-project/shell");
    let mut files = Vec::new();
    shell_scripts(&root, &mut files);
    assert!(files.len() > 100, "found only {} scripts: the walk is broken", files.len());
    files.push(root.join("../map_overlay.gd"));
    let mut bad = Vec::new();
    for f in &files {
        let mut src = std::fs::read_to_string(f).expect("a script");
        for (_, from, to) in EXEMPT.iter().filter(|x| f.ends_with(x.0)) {
            let a = src.find(from).unwrap_or_else(|| panic!("{}: `{from}` is gone; take it off EXEMPT", f.display()));
            let e = a + src[a..].find(to).expect("the part's end");
            src = format!("{}{}{}", &src[..a], "\n".repeat(src[a..e].matches('\n').count()), &src[e..]);
        }
        bad.extend(hits(&src).into_iter().map(|h| format!("{}:{h}", f.file_name().unwrap().to_string_lossy())));
    }
    assert!(bad.is_empty(), "{} texts hold a developer word:\n{}", bad.len(), bad.join("\n"));
}

/// Protects: the same for what Rust hands the shell: the layers' tips (they opened with a function's name), the settings'
/// labels (they ended in a milestone's code) and tips, and the sentences with which a function refuses on screen. Each is
/// a named part of its file, because the rest of a file holds log lines and test messages. A new sentence for the screen
/// belongs in this list. Read as GDScript is: Rust's `//` lines are cut first.
#[test]
fn no_rust_text_for_the_screen_holds_a_developer_word() {
    let cut = |s: &str| {
        let code = s.lines().map(|l| if l.trim_start().starts_with("//") { "" } else { l }).collect::<Vec<_>>().join("\n");
        code.replace("&'static", "&static") // a lifetime would open a text
    };
    let mut bad = Vec::new();
    for (name, src, from, to) in [
        ("sample_bridge.rs", include_str!("../src/sample_bridge.rs"), "pub const LAYER_GROUPS", "\n];"),
        ("params.rs", include_str!("../src/params.rs"), "pub const PARAMS", "\n];"),
        ("bake.rs", include_str!("../../cartalith-engine/src/bake.rs"), "pub fn check(", "\n    }"),
        ("param_catalogue.rs", include_str!("../src/param_catalogue.rs"), "\nuse ", "Catalogue { rows"),
        ("erode_bridge.rs, the age", include_str!("../src/erode_bridge.rs"), "const GEO_CLOCK_INERT_REASON", ";"),
        ("erode_bridge.rs, the lake", include_str!("../src/erode_bridge.rs"), "fn apply_force_lake", "\n    }"),
        ("city_state_bridge.rs", include_str!("../src/city_state_bridge.rs"), "fn refusal(", "\n}"),
        ("substrate.rs", include_str!("../src/substrate.rs"), "pub(crate) const NEEDS_SUBSTRATE", "\npub(crate) fn"),
        ("vault_bridge.rs", include_str!("../src/vault_bridge.rs"), "fn unresolvable_kind_report", "\n}"),
    ] {
        let a = src.find(from).unwrap_or_else(|| panic!("{name}: no `{from}`"));
        let part = cut(&src[a..a + src[a..].find(to).unwrap_or_else(|| panic!("{name}: no end"))]);
        assert!(gd_texts(&part).iter().any(|(_, t)| is_text(t)), "{name}: no text found");
        for (_, t) in gd_texts(&part) {
            let code = names_a_function(&t) || t.contains("():") || t.contains("(VA-");
            if is_text(&t) && (code || !banned_in(&t).is_empty()) {
                bad.push(format!("{name}: {t}"));
            }
        }
    }
    assert!(bad.is_empty(), "{} texts hold a developer word:\n{}", bad.len(), bad.join("\n"));
}

/// Tests of the scan itself.
mod tests {
    /// Protects: the scan against going blind. It must see a word in a tooltip, across a `+` and a line break, and must
    /// not read a comment, a log line or a word that only contains a banned one.
    #[test]
    fn the_scan_sees_a_word() {
        assert_eq!(super::hits("b.tooltip_text = \"Not built yet: a thing\"").len(), 1);
        assert_eq!(super::hits("note(sec,\n\t\"kept as in the \"\n\t+ \"reference app\")").len(), 1);
        assert_eq!(super::hits("x = \"one of the canvas's own\"").len(), 1);
        assert_eq!(super::hits("## \"the reference\"\npush_warning(\"a %s of the reference\" % [f(1)])").len(), 0);
        assert_eq!(super::hits("x = \"important supported canvassing\"").len(), 0);
        // The four that got past the first version of this list (its check of 2026-12-23): a capital, a function's name,
        // one word on a button, and the engine.
        assert_eq!(super::hits("x = \"The reference shades it\"").len(), 1);
        assert_eq!(super::hits("x = \"Runs river_catchment() over it\"").len(), 1);
        assert_eq!(super::hits("DccWidgets.action(sec, \"Unbuilt\", f)").len(), 1);
        assert_eq!(super::hits("x = \"The engine object belongs to a thread\"").len(), 1);
    }
}

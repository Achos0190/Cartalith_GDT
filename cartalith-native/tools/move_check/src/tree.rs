//! Reads one commit's Rust sources into items, modules and imports, and answers "which definition does this name mean here?".
//!
//! Tokens come from `proc_macro2`, structure from `syn`. Anything neither understands is an error, never a skip: each file's
//! tokens are also compared with the tokens `syn` gives back, so nothing can fall out of the parse unseen.

use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};
use quote::ToTokens;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;
use std::str::FromStr;
use syn::visit::{self, Visit};

/// Where the workspace's crates stand in the repository.
pub const CRATES: &str = "cartalith-native/crates/";

/// One token. A path (`a::b::c`, or a single name) is one token, so a prefix map changes one token into one token.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Tok {
    /// `bang`: a macro call. `look`: a name to resolve (false for `name:`, which is a field, a parameter or a bound).
    P { segs: Vec<String>, bang: bool, look: bool },
    S(String),
}
use Tok::{P, S};

/// A name with the visibility scope it has: how far up the module tree it is seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Vis {
    Private,
    Super,
    In,
    Crate,
    Pub,
}

#[derive(Clone, Debug)]
pub struct UseLeaf {
    pub segs: Vec<String>,
    pub alias: String,
    pub glob: bool,
    vis: Vis,
    /// The `#[cfg]`s on the `use`: two imports of one name under opposite conditions must not look like one.
    cfg: String,
}

/// One item where it is written. A file that several programs include has one `Item` and several `homes`.
#[derive(Debug, Default)]
pub struct Item {
    pub kind: &'static str,
    /// Unique-ish name in its module; for an impl member `Type::name` or `<Trait_for_Type>::name`.
    pub name: String,
    /// The last part of the name: what a moved item keeps.
    pub bare: String,
    pub file: String,
    pub inner: Vec<String>,
    pub line: usize,
    pub toks: Vec<Tok>,
    pub docs: Vec<String>,
    /// The item's own visibility, then its fields', in order.
    pub vis: Vec<(String, Vis)>,
    pub homes: Vec<Home>,
    /// Attributes of the `impl` block around it that are not docs or lints.
    impl_ctx: Vec<String>,
    /// Names captured in format strings and paths in serde attributes: they name items, but are string literals.
    pub caps: Vec<Vec<String>>,
    pub bound: HashSet<String>,
    inner_names: HashSet<String>,
    inner_uses: Vec<UseLeaf>,
    pub defs: Vec<Def>,
    /// For a trait: its functions and constants, all that `x.name()` or `X::name` can reach.
    methods: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Def {
    pub name: String,
    pub kind: &'static str,
    vis: Vis,
    variants: Vec<String>,
    exported: bool,
}

/// One place a file's item is compiled: the program, the module, the conditions, and the macros defined before it.
#[derive(Clone, Debug)]
pub struct Home {
    pub target: usize,
    pub module: usize,
    pub ctx: BTreeSet<String>,
    macros: Rc<Vec<(String, usize)>>,
}

#[derive(Debug)]
enum Node {
    Mod { name: String, ctx: Vec<String>, vis: Vis, path: Option<String>, body: Option<Vec<Node>>, macro_use: bool, line: usize },
    Leaf(usize),
    Use(Vec<UseLeaf>),
    Include(String),
}
struct ParsedFile {
    nodes: Vec<Node>,
    ctx: Vec<String>,
}

#[derive(Debug)]
pub struct Module {
    pub target: usize,
    pub path: Vec<String>,
    parent: Option<usize>,
    pub vis: Vis,
    children: HashMap<String, usize>,
    defs: HashMap<String, Vec<(usize, usize)>>,
    pub uses: Vec<UseLeaf>,
}

/// One compiled program or library.
#[derive(Debug)]
pub struct Target {
    pub krate: String,
    /// `lib`, `bin`, `test`, `example`, `bench`, `build`.
    pub kind: &'static str,
    pub file: String,
    root: usize,
}

/// What a name means.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum R {
    /// An item of this tree, and what follows it in the path (a variant, an associated function).
    Def(usize, String),
    Mod(usize),
    Ext(String),
}
pub type Meaning = BTreeSet<(R, String)>;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ns {
    Any,
    Macro,
    /// Inside a `use`, or the front part of a path: everything of that name.
    All,
}

#[derive(Default)]
pub struct Tree {
    pub items: Vec<Item>,
    pub modules: Vec<Module>,
    pub targets: Vec<Target>,
    pub errors: Vec<String>,
    /// Files no program reaches.
    pub orphans: BTreeSet<String>,
    pub files: BTreeMap<String, String>,
    parsed: HashMap<String, Rc<ParsedFile>>,
    libs: HashMap<String, usize>,
    memo: RefCell<HashMap<(usize, String, Ns, usize), Meaning>>,
    trait_memo: RefCell<HashMap<usize, BTreeSet<usize>>>,
    active: RefCell<HashSet<(usize, usize)>>,
    glob_memo: RefCell<HashMap<usize, Rc<BTreeSet<String>>>>,
    /// Per crate: the crates its manifest names, as Rust writes them.
    known: HashMap<String, BTreeSet<String>>,
}

const OPS: [&str; 25] = [
    "<<=", ">>=", "...", "..=", "::", "->", "=>", "==", "!=", "<=", ">=", "&&", "||", "+=", "-=", "*=", "/=", "%=", "^=", "&=", "|=",
    "<<", ">>", "..", "<-",
];
const KEYWORDS: [&str; 38] = [
    "as", "async", "await", "break", "const", "continue", "dyn", "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let",
    "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "static", "struct", "trait", "true", "type", "unsafe", "use", "where",
    "while", "yield", "self", "_", "abstract",
];
/// Attributes that change neither what is compiled nor what it does: lints (GT-lint has them), docs (compared apart), layout.
const QUIET_ATTRS: [&str; 9] = ["doc", "allow", "warn", "deny", "forbid", "expect", "path", "macro_use", "rustfmt"];
/// The serde keys whose string value is a path to code.
const SERDE_PATHS: [&str; 13] = [
    "default", "with", "serialize_with", "deserialize_with", "skip_serializing_if", "remote", "getter", "from", "into", "try_from", "bound",
    "crate", "borrow",
];

/// Turns a token stream into `Tok`s; docs go to their own list.
pub struct Flat {
    pub toks: Vec<Tok>,
    pub docs: Vec<String>,
}
pub fn flatten(ts: TokenStream) -> Flat {
    let mut f = Flat { toks: vec![], docs: vec![] };
    f.go(ts);
    f
}
impl Flat {
    fn go(&mut self, ts: TokenStream) {
        let v: Vec<TokenTree> = ts.into_iter().collect();
        let ident = |i: usize| match v.get(i) {
            Some(TokenTree::Ident(x)) => Some(x.to_string()),
            _ => None,
        };
        // The operator starting at `i`, joined as Rust joins it, and its length.
        let op = |i: usize| -> Option<String> {
            let mut s = String::new();
            let mut k = i;
            while let Some(TokenTree::Punct(p)) = v.get(k) {
                s.push(p.as_char());
                k += 1;
                if s.len() == 3 || p.spacing() == Spacing::Alone {
                    break;
                }
            }
            if s.is_empty() {
                return None;
            }
            Some(OPS.iter().find(|o| s.starts_with(**o)).map_or_else(|| s[..s.chars().next().unwrap().len_utf8()].to_string(), |o| o.to_string()))
        };
        let mut i = 0;
        while i < v.len() {
            match &v[i] {
                TokenTree::Group(g) => {
                    let (a, b) = match g.delimiter() {
                        Delimiter::Parenthesis => ("(", ")"),
                        Delimiter::Brace => ("{", "}"),
                        Delimiter::Bracket => ("[", "]"),
                        Delimiter::None => ("", ""),
                    };
                    if a.is_empty() {
                        self.go(g.stream());
                    } else {
                        self.toks.push(S(a.into()));
                        self.go(g.stream());
                        self.toks.push(S(b.into()));
                    }
                    i += 1;
                }
                TokenTree::Literal(l) => {
                    let mut s = l.to_string();
                    // A line that ends in `\\` inside a string: what follows it, up to the next word, is not part of the value, and
                    // indenting a block changes it.
                    if s.starts_with(['"', 'b', 'c']) && !s.starts_with("br") && !s.starts_with("cr") {
                        while let Some(k) = continued(&s) {
                            let n = s[k + 1..].len() - s[k + 1..].trim_start_matches([' ', '\t', '\n', '\r']).len();
                            s.replace_range(k..k + 1 + n, "");
                        }
                    }
                    // `t.0.1`: the tokeniser reads `0.1` as a number, syn as two fields.
                    match (self.toks.last(), s.split_once('.')) {
                        (Some(S(d)), Some((a, b))) if d == "." && !b.is_empty() => {
                            self.toks.extend([S(a.into()), S(".".into()), S(b.into())]);
                        }
                        _ => self.toks.push(S(s)),
                    }
                    i += 1;
                }
                TokenTree::Punct(p) => {
                    let c = p.as_char();
                    if c == '\'' {
                        self.toks.push(S(format!("'{}", ident(i + 1).unwrap_or_default())));
                        i += 2;
                        continue;
                    }
                    if c == '$' && ident(i + 1).is_some_and(|n| n != "crate") {
                        self.toks.push(S(format!("${}", ident(i + 1).unwrap())));
                        i += 2;
                        continue;
                    }
                    if c == '$' && ident(i + 1).is_some() {
                        i = self.path(&v, i + 1, true);
                        continue;
                    }
                    if c == '#' {
                        let k = if matches!(v.get(i + 1), Some(TokenTree::Punct(b)) if b.as_char() == '!') { i + 2 } else { i + 1 };
                        if let Some(TokenTree::Group(g)) = v.get(k)
                            && g.delimiter() == Delimiter::Bracket
                        {
                            let a: Vec<TokenTree> = g.stream().into_iter().collect();
                            if a.len() == 3
                                && a[0].to_string() == "doc"
                                && a[1].to_string() == "="
                                && let TokenTree::Literal(l) = &a[2]
                            {
                                self.docs.push(match syn::parse_str::<syn::LitStr>(&l.to_string()) {
                                    Ok(s) => s.value(),
                                    Err(_) => l.to_string(),
                                });
                                i = k + 1;
                                continue;
                            }
                        }
                    }
                    let o = op(i).unwrap();
                    i += o.chars().count();
                    self.toks.push(S(o));
                }
                TokenTree::Ident(id) => {
                    let s = id.to_string();
                    let prev = self.toks.last().and_then(|t| if let S(s) = t { Some(s.as_str()) } else { None });
                    if prev == Some(".") || prev == Some("::") {
                        self.toks.push(S(s));
                        i += 1;
                    } else if s == "use" && op(i + 1).as_deref() != Some("<") {
                        // Expanded to whole paths, so that a prefix map also reaches `use a::{b, c}`.
                        let end = (i..v.len()).find(|&k| matches!(&v[k], TokenTree::Punct(p) if p.as_char() == ';'));
                        let Some(end) = end else {
                            self.toks.push(S(s));
                            i += 1;
                            continue;
                        };
                        let part: TokenStream = v[i..=end].iter().cloned().collect();
                        self.toks.push(S(s));
                        i += 1;
                        if let Ok(u) = syn::parse2::<syn::ItemUse>(part) {
                            for l in use_leaves(&u) {
                                let last = l.segs.last().cloned().unwrap_or_default();
                                self.toks.push(P { segs: l.segs, bang: false, look: !l.glob });
                                if l.glob {
                                    self.toks.push(S("*".into()));
                                } else if l.alias != last {
                                    self.toks.push(S(format!("as {}", l.alias)));
                                }
                                self.toks.push(S(",".into()));
                            }
                            i = end;
                        }
                    } else if KEYWORDS.contains(&s.as_str()) && !(s == "self" && op(i + 1).as_deref() == Some("::")) {
                        self.toks.push(S(s));
                        i += 1;
                    } else {
                        i = self.path(&v, i, false);
                    }
                }
            }
        }
    }

    /// Reads a path that starts at `i`; returns where it ends.
    fn path(&mut self, v: &[TokenTree], mut i: usize, dollar: bool) -> usize {
        // `fn name`: the name is being defined, not used.
        let defines = matches!(self.toks.last(), Some(S(k)) if ["fn", "struct", "enum", "trait", "type", "mod"].contains(&k.as_str()));
        let punct = |i: usize, c: char| matches!(v.get(i), Some(TokenTree::Punct(p)) if p.as_char() == c);
        let mut segs = vec![if dollar { "$crate".to_string() } else { v[i].to_string() }];
        i += 1;
        while punct(i, ':') && punct(i + 1, ':') {
            match v.get(i + 2) {
                Some(TokenTree::Ident(x)) => segs.push(x.to_string()),
                _ => break,
            }
            i += 3;
        }
        let bang = punct(i, '!') && !(punct(i + 1, '=') && matches!(&v[i], TokenTree::Punct(p) if p.spacing() == Spacing::Joint));
        let colon = segs.len() == 1 && punct(i, ':') && !punct(i + 1, ':');
        self.toks.push(P { segs, bang, look: !colon && !defines });
        i
    }
}

/// Where a `\` that continues a string on the next line stands: one that is not itself escaped.
fn continued(s: &str) -> Option<usize> {
    let b = s.as_bytes();
    let mut i = 0;
    while i + 1 < b.len() {
        if b[i] == b'\\' {
            if b[i + 1] == b'\n' {
                return Some(i);
            }
            i += 1;
        }
        i += 1;
    }
    None
}

fn vis_of(v: &syn::Visibility) -> Vis {
    match v {
        syn::Visibility::Public(_) => Vis::Pub,
        syn::Visibility::Inherited => Vis::Private,
        syn::Visibility::Restricted(r) if r.path.is_ident("crate") => Vis::Crate,
        syn::Visibility::Restricted(r) if r.path.is_ident("super") => Vis::Super,
        syn::Visibility::Restricted(r) if r.path.is_ident("self") => Vis::Private,
        syn::Visibility::Restricted(_) => Vis::In,
    }
}

fn use_leaves(u: &syn::ItemUse) -> Vec<UseLeaf> {
    fn go(t: &syn::UseTree, pre: &mut Vec<String>, out: &mut Vec<(Vec<String>, String, bool)>) {
        match t {
            syn::UseTree::Path(p) => {
                pre.push(p.ident.to_string());
                go(&p.tree, pre, out);
                pre.pop();
            }
            syn::UseTree::Name(n) if n.ident == "self" => out.push((pre.clone(), pre.last().cloned().unwrap_or_default(), false)),
            syn::UseTree::Name(n) => {
                let n = n.ident.to_string();
                out.push(([pre.clone(), vec![n.clone()]].concat(), n, false));
            }
            syn::UseTree::Rename(r) if r.ident == "self" => out.push((pre.clone(), r.rename.to_string(), false)),
            syn::UseTree::Rename(r) => out.push(([pre.clone(), vec![r.ident.to_string()]].concat(), r.rename.to_string(), false)),
            syn::UseTree::Glob(_) => out.push((pre.clone(), "*".into(), true)),
            syn::UseTree::Group(g) => g.items.iter().for_each(|t| go(t, pre, out)),
        }
    }
    let mut out = vec![];
    let mut pre = if u.leading_colon.is_some() { vec![String::new()] } else { vec![] };
    go(&u.tree, &mut pre, &mut out);
    let cfg = loud_attrs(&u.attrs).join("&");
    out.into_iter().map(|(segs, alias, glob)| UseLeaf { segs, alias, glob, vis: vis_of(&u.vis), cfg: cfg.clone() }).collect()
}

/// The attributes that count as surroundings, as text without spaces.
fn loud_attrs(attrs: &[syn::Attribute]) -> Vec<String> {
    attrs
        .iter()
        .filter(|a| !QUIET_ATTRS.iter().any(|q| a.path().segments[0].ident == q))
        .map(|a| a.meta.to_token_stream().to_string().replace(' ', ""))
        .collect()
}

/// Collects, inside one item: bound names, names of nested items, nested imports, nested file modules.
#[derive(Default)]
struct Inside {
    bound: HashSet<String>,
    names: HashSet<String>,
    uses: Vec<UseLeaf>,
    file_mod: bool,
}
impl<'a> Visit<'a> for Inside {
    fn visit_pat_ident(&mut self, p: &'a syn::PatIdent) {
        self.bound.insert(p.ident.to_string());
        visit::visit_pat_ident(self, p);
    }
    fn visit_type_param(&mut self, p: &'a syn::TypeParam) {
        self.bound.insert(p.ident.to_string());
        visit::visit_type_param(self, p);
    }
    fn visit_const_param(&mut self, p: &'a syn::ConstParam) {
        self.bound.insert(p.ident.to_string());
        visit::visit_const_param(self, p);
    }
    fn visit_stmt(&mut self, s: &'a syn::Stmt) {
        if let syn::Stmt::Item(i) = s {
            match i {
                syn::Item::Use(u) => self.uses.extend(use_leaves(u)),
                syn::Item::Mod(_) => self.file_mod = true,
                _ => {
                    if let Some((n, ..)) = def_of(i) {
                        self.names.insert(n);
                    }
                }
            }
        }
        visit::visit_stmt(self, s);
    }
}

/// Name, kind, visibility and variants of an item that defines a name.
fn def_of(i: &syn::Item) -> Option<(String, &'static str, Vis, Vec<String>)> {
    use syn::Item::*;
    Some(match i {
        Const(x) => (x.ident.to_string(), "const", vis_of(&x.vis), vec![]),
        Static(x) => (x.ident.to_string(), "static", vis_of(&x.vis), vec![]),
        Fn(x) => (x.sig.ident.to_string(), "fn", vis_of(&x.vis), vec![]),
        Struct(x) => (x.ident.to_string(), "struct", vis_of(&x.vis), vec![]),
        Union(x) => (x.ident.to_string(), "union", vis_of(&x.vis), vec![]),
        Enum(x) => (x.ident.to_string(), "enum", vis_of(&x.vis), x.variants.iter().map(|v| v.ident.to_string()).collect()),
        Type(x) => (x.ident.to_string(), "type", vis_of(&x.vis), vec![]),
        Trait(x) => (x.ident.to_string(), "trait", vis_of(&x.vis), vec![]),
        Macro(x) => (x.ident.as_ref()?.to_string(), "macro_rules", Vis::Private, vec![]),
        _ => return None,
    })
}

/// Takes the visibility off an item and its fields, so that it is compared apart from the tokens.
fn strip_vis(i: &mut syn::Item) -> Vec<(String, Vis)> {
    use syn::Item::*;
    let mut out = vec![];
    let mut take = |v: &mut syn::Visibility, n: String| {
        out.push((n, vis_of(v)));
        *v = syn::Visibility::Inherited;
    };
    macro_rules! head {
        ($x:expr) => {
            take(&mut $x.vis, String::new())
        };
    }
    match i {
        Const(x) => head!(x),
        Static(x) => head!(x),
        Fn(x) => head!(x),
        Union(x) => {
            head!(x);
            x.fields.named.iter_mut().for_each(|f| take(&mut f.vis, f.ident.as_ref().unwrap().to_string()));
        }
        Enum(x) => head!(x),
        Type(x) => head!(x),
        Trait(x) => head!(x),
        Struct(x) => {
            head!(x);
            for (k, f) in x.fields.iter_mut().enumerate() {
                let n = f.ident.as_ref().map_or(k.to_string(), |i| i.to_string());
                take(&mut f.vis, n);
            }
        }
        _ => {}
    }
    out
}

fn line_of(t: &impl syn::spanned::Spanned) -> usize {
    t.span().start().line
}

impl Tree {
    /// Builds the tree from the files under `CRATES` (path to text). `Cargo.toml` texts say which crates there are.
    pub fn build(files: BTreeMap<String, String>) -> Tree {
        let mut t = Tree { files, ..Default::default() };
        let names: Vec<String> = t.files.keys().filter(|f| f.ends_with(".rs")).cloned().collect();
        for f in &names {
            let Some(rest) = f.strip_prefix(CRATES) else {
                t.errors.push(format!("{f}: outside {CRATES}"));
                continue;
            };
            let p: Vec<&str> = rest.split('/').collect();
            let kind = match &p[1..] {
                ["src", "lib.rs"] => "lib",
                ["src", "main.rs"] | ["src", "bin", _] | ["src", "bin", _, "main.rs"] => "bin",
                ["tests", _] | ["tests", _, "main.rs"] => "test",
                ["examples", _] | ["examples", _, "main.rs"] => "example",
                ["benches", _] | ["benches", _, "main.rs"] => "bench",
                ["build.rs"] => "build",
                _ => continue,
            };
            t.targets.push(Target { krate: p[0].into(), kind, file: f.clone(), root: usize::MAX });
        }
        for (f, text) in &t.files {
            // Targets are found by cargo's folder rules only; a manifest that says otherwise would be misread.
            if f.ends_with("Cargo.toml") && deps(text).iter().any(|d| d.1.contains("package=")) {
                t.errors.push(format!("{f}: a dependency under another name (`package =`); this tool takes a crate's name from its folder"));
            }
            if f.ends_with("Cargo.toml") && text.lines().any(|l| l.starts_with("[[") || l.starts_with("auto") || l.starts_with("path =")) {
                t.errors.push(format!("{f}: names its own targets; this tool only knows cargo's default places"));
            }
        }
        for k in 0..t.targets.len() {
            let file = t.targets[k].file.clone();
            let krate = t.targets[k].krate.clone();
            let names = t.files.get(&format!("{CRATES}{krate}/Cargo.toml")).map_or(BTreeSet::new(), |x| deps(x).into_iter().map(|d| d.0.replace('-', "_")).collect());
            t.known.insert(krate, names);
            let root = t.new_module(k, vec![], None, Vis::Pub);
            t.targets[k].root = root;
            if t.targets[k].kind == "lib" {
                t.libs.insert(t.targets[k].krate.replace('-', "_"), root);
            }
            let mut env = Rc::new(vec![]);
            t.walk_file(&file, root, BTreeSet::new(), &mut env, &dir_of(&file));
        }
        for f in &names {
            if !t.parsed.contains_key(f) {
                t.orphans.insert(f.clone());
                t.parse(f);
            }
        }
        t
    }

    fn new_module(&mut self, target: usize, path: Vec<String>, parent: Option<usize>, vis: Vis) -> usize {
        self.modules.push(Module { target, path, parent, vis, children: HashMap::new(), defs: HashMap::new(), uses: vec![] });
        self.modules.len() - 1
    }

    fn parse(&mut self, file: &str) -> Option<Rc<ParsedFile>> {
        if let Some(p) = self.parsed.get(file) {
            return Some(p.clone());
        }
        let r = self.parse_new(file);
        let p = match r {
            Ok(p) => Rc::new(p),
            Err(e) => {
                self.errors.push(format!("{file}: {e}"));
                Rc::new(ParsedFile { nodes: vec![], ctx: vec![] })
            }
        };
        self.parsed.insert(file.into(), p.clone());
        Some(p)
    }

    fn parse_new(&mut self, file: &str) -> Result<ParsedFile, String> {
        let text = self.files.get(file).ok_or("no such file")?;
        let ts = TokenStream::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| format!("cannot tokenise: {e}"))?;
        let raw = flatten(ts.clone());
        let ast: syn::File = syn::parse2(ts).map_err(|e| format!("cannot parse, line {}: {e}", e.span().start().line))?;
        let back = flatten(ast.to_token_stream());
        // By single characters: syn writes `>>` of `Vec<Vec<T>>` as two tokens. Items are always compared as syn wrote both.
        let split = |t: Vec<Tok>| -> Vec<Tok> {
            t.into_iter()
                .flat_map(|t| match t {
                    S(s) if OPS.contains(&s.as_str()) => s.chars().map(|c| S(c.into())).collect(),
                    t => vec![t],
                })
                .collect()
        };
        let (raw, back) = (Flat { toks: split(raw.toks), docs: raw.docs }, Flat { toks: split(back.toks), docs: back.docs });
        if raw.toks != back.toks || raw.docs != back.docs {
            let k = raw.toks.iter().zip(&back.toks).position(|(a, b)| a != b);
            let near = |t: &[Tok]| k.map_or(String::new(), |k| t[k.saturating_sub(5)..(k + 5).min(t.len())].iter().map(tok_text).collect::<Vec<_>>().join(" "));
            return Err(format!("syn does not give back the same tokens: `{}` became `{}`", near(&raw.toks), near(&back.toks)));
        }
        let inner: Vec<_> = ast.attrs.clone();
        let mut nodes = vec![];
        self.moddoc(file, &[], &inner, &mut nodes);
        self.items(file, &[], ast.items, &mut nodes)?;
        Ok(ParsedFile { nodes, ctx: loud_attrs(&inner) })
    }

    /// A module's own documentation is an item of its own: `//!` text must arrive too.
    fn moddoc(&mut self, file: &str, inner: &[String], attrs: &[syn::Attribute], out: &mut Vec<Node>) {
        let docs: Vec<String> = attrs.iter().flat_map(|a| flatten(a.to_token_stream()).docs).collect();
        if !docs.is_empty() {
            out.push(Node::Leaf(self.items.len()));
            self.items.push(Item {
                kind: "moddoc",
                name: "moddoc".into(),
                bare: "moddoc".into(),
                file: file.into(),
                inner: inner.to_vec(),
                line: attrs.first().map_or(1, line_of),
                docs,
                ..Default::default()
            });
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn leaf(&mut self, kind: &'static str, name: String, bare: String, file: &str, inner: &[String], line: usize, ts: TokenStream, inside: Inside) -> Result<usize, String> {
        if inside.file_mod {
            return Err(format!("line {line}: a `mod` inside a function body is not supported"));
        }
        let f = flatten(ts);
        let caps = captures(&f.toks);
        self.items.push(Item {
            kind,
            name: name.replace(' ', "_"),
            bare,
            file: file.into(),
            inner: inner.to_vec(),
            line,
            toks: f.toks,
            docs: f.docs,
            caps,
            bound: inside.bound,
            inner_names: inside.names,
            inner_uses: inside.uses,
            ..Default::default()
        });
        Ok(self.items.len() - 1)
    }

    fn items(&mut self, file: &str, inner: &[String], items: Vec<syn::Item>, out: &mut Vec<Node>) -> Result<(), String> {
        for mut it in items {
            let line = line_of(&it);
            match &mut it {
                syn::Item::Use(u) => out.push(Node::Use(use_leaves(u))),
                syn::Item::ExternCrate(_) | syn::Item::Verbatim(_) | syn::Item::TraitAlias(_) => {
                    return Err(format!("line {line}: this kind of item is not supported"));
                }
                syn::Item::Mod(m) => {
                    let name = m.ident.to_string();
                    if m.attrs.iter().any(|a| a.path().is_ident("cfg_attr") && a.to_token_stream().to_string().contains("path")) {
                        return Err(format!("line {line}: cfg_attr(path) is not supported"));
                    }
                    let path = m.attrs.iter().find(|a| a.path().is_ident("path")).and_then(|a| match &a.meta {
                        syn::Meta::NameValue(syn::MetaNameValue { value: syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. }), .. }) => Some(s.value()),
                        _ => None,
                    });
                    let macro_use = m.attrs.iter().any(|a| a.path().is_ident("macro_use"));
                    let deeper = [inner, std::slice::from_ref(&name)].concat();
                    let body = match m.content.take() {
                        Some((_, items)) => {
                            let mut b = vec![];
                            self.moddoc(file, &deeper, &m.attrs, &mut b);
                            self.items(file, &deeper, items, &mut b)?;
                            Some(b)
                        }
                        None => {
                            self.moddoc(file, &deeper, &m.attrs, out);
                            None
                        }
                    };
                    out.push(Node::Mod { name, ctx: loud_attrs(&m.attrs), vis: vis_of(&m.vis), path, body, macro_use, line });
                }
                syn::Item::Impl(im) => {
                    let ty = flat_text(im.self_ty.to_token_stream());
                    let ty_bare = ty.split('<').next().unwrap_or("").rsplit("::").next().unwrap_or("").to_string();
                    let whole = match &im.trait_ {
                        Some((not, p, _)) => format!("<{}{} for {ty}>", if not.is_some() { "!" } else { "" }, flat_text(p.to_token_stream())),
                        None => ty.clone(),
                    };
                    let ctx = loud_attrs(&im.attrs);
                    let members = std::mem::take(&mut im.items);
                    // The header alone: a trait impl, or anything said about the block, must arrive as well.
                    if im.trait_.is_some() || !im.attrs.is_empty() {
                        let k = self.leaf("impl", format!("impl{whole}"), ty_bare.clone(), file, inner, line, im.to_token_stream(), Inside::default())?;
                        out.push(Node::Leaf(k));
                    }
                    im.attrs.clear();
                    let header = im.to_token_stream();
                    for mut m in members {
                        let mut inside = Inside::default();
                        inside.visit_impl_item(&m);
                        inside.visit_generics(&im.generics);
                        let mut vis = vec![];
                        let mut take = |v: &mut syn::Visibility| {
                            vis.push((String::new(), vis_of(v)));
                            *v = syn::Visibility::Inherited;
                        };
                        let name = match &mut m {
                            syn::ImplItem::Const(x) => {
                                take(&mut x.vis);
                                x.ident.to_string()
                            }
                            syn::ImplItem::Fn(x) => {
                                take(&mut x.vis);
                                x.sig.ident.to_string()
                            }
                            syn::ImplItem::Type(x) => {
                                take(&mut x.vis);
                                x.ident.to_string()
                            }
                            syn::ImplItem::Macro(x) => flat_text(x.mac.path.to_token_stream()),
                            _ => return Err(format!("line {}: this impl member is not supported", line_of(&m))),
                        };
                        let mline = line_of(&m);
                        let ts: TokenStream = [header.clone(), m.to_token_stream()].into_iter().collect();
                        let k = self.leaf("member", format!("{whole}::{name}"), name, file, inner, mline, ts, inside)?;
                        self.items[k].vis = vis;
                        self.items[k].impl_ctx = ctx.clone();
                        out.push(Node::Leaf(k));
                    }
                }
                syn::Item::ForeignMod(fm) => {
                    let names: Vec<String> = fm
                        .items
                        .iter()
                        .map(|i| match i {
                            syn::ForeignItem::Fn(f) => Ok(f.sig.ident.to_string()),
                            _ => Err(format!("line {line}: only functions are supported in an extern block")),
                        })
                        .collect::<Result<_, _>>()?;
                    let k = self.leaf("extern", "extern".into(), "extern".into(), file, inner, line, it.to_token_stream(), Inside::default())?;
                    self.items[k].defs = names.into_iter().map(|name| Def { name, kind: "fn", vis: Vis::Pub, variants: vec![], exported: false }).collect();
                    out.push(Node::Leaf(k));
                }
                _ => {
                    let mut inside = Inside::default();
                    inside.visit_item(&it);
                    if let syn::Item::Macro(m) = &it
                        && m.ident.is_none()
                    {
                        let name = flat_text(m.mac.path.to_token_stream());
                        if name == "include" {
                            let f: syn::LitStr = m.mac.parse_body().map_err(|_| format!("line {line}: include! of something else than a file name"))?;
                            out.push(Node::Include(f.value()));
                            continue;
                        }
                        let k = self.leaf("macro-call", format!("{name}!"), name, file, inner, line, it.to_token_stream(), inside)?;
                        // ponytail: what the call defines is read off its own tokens; names built inside the macro stay unknown.
                        let toks = &self.items[k].toks;
                        let mut defs = vec![];
                        for w in toks.windows(2) {
                            if let (S(a), P { segs, .. }) = (&w[0], &w[1])
                                && let Some(kind) = ["struct", "enum", "fn", "const", "static", "type", "trait"].iter().find(|x| *x == a)
                                && segs.len() == 1
                            {
                                defs.push(Def { name: segs[0].clone(), kind, vis: Vis::Pub, variants: vec![], exported: false });
                            }
                        }
                        self.items[k].defs = defs;
                        out.push(Node::Leaf(k));
                        continue;
                    }
                    let (name, kind, v, variants) = def_of(&it).ok_or(format!("line {line}: unknown item"))?;
                    let exported = matches!(&it, syn::Item::Macro(m) if m.attrs.iter().any(|a| a.path().is_ident("macro_export")));
                    let methods = match &it {
                        syn::Item::Trait(t) => t
                            .items
                            .iter()
                            .filter_map(|i| match i {
                                syn::TraitItem::Fn(f) => Some(f.sig.ident.to_string()),
                                syn::TraitItem::Const(c) => Some(c.ident.to_string()),
                                _ => None,
                            })
                            .collect(),
                        _ => vec![],
                    };
                    let vis = strip_vis(&mut it);
                    let k = self.leaf(kind, name.clone(), name.clone(), file, inner, line, it.to_token_stream(), inside)?;
                    let item = &mut self.items[k];
                    (item.vis, item.methods) = (vis, methods);
                    item.defs = vec![Def { name, kind, vis: v, variants, exported }];
                    out.push(Node::Leaf(k));
                }
            }
        }
        Ok(())
    }

    /// `dir`: where the file modules of this file stand (without `inline` module names).
    fn walk_file(&mut self, file: &str, m: usize, mut ctx: BTreeSet<String>, env: &mut Rc<Vec<(String, usize)>>, dir: &str) {
        let Some(p) = self.parse(file) else { return };
        ctx.extend(p.ctx.iter().cloned());
        self.walk(&p.nodes, file, m, &ctx, env, dir, false);
    }

    #[allow(clippy::too_many_arguments)]
    fn walk(&mut self, nodes: &[Node], file: &str, m: usize, ctx: &BTreeSet<String>, env: &mut Rc<Vec<(String, usize)>>, dir: &str, inline: bool) {
        for n in nodes {
            match n {
                Node::Use(u) => self.modules[m].uses.extend(u.iter().cloned()),
                Node::Include(f) => {
                    let f = join(&dir_of(file), f);
                    if self.files.contains_key(&f) {
                        self.walk_file(&f, m, ctx.clone(), env, dir);
                    } else {
                        self.errors.push(format!("{file}: include!({f}) names no file"));
                    }
                }
                Node::Leaf(k) => {
                    let mut c = ctx.clone();
                    c.extend(self.items[*k].impl_ctx.iter().cloned());
                    let target = self.modules[m].target;
                    if self.items[*k].kind == "macro_rules" {
                        let name = self.items[*k].bare.clone();
                        Rc::make_mut(env).push((name, *k));
                    }
                    self.items[*k].homes.push(Home { target, module: m, ctx: c, macros: env.clone() });
                    for d in 0..self.items[*k].defs.len() {
                        let def = &self.items[*k].defs[d];
                        let (name, exported) = (def.name.clone(), def.exported);
                        self.modules[m].defs.entry(name.clone()).or_default().push((*k, d));
                        let root = self.targets[target].root;
                        if exported && root != m && root != usize::MAX {
                            self.modules[root].defs.entry(name).or_default().push((*k, d));
                        }
                    }
                }
                Node::Mod { name, ctx: mctx, vis, path, body, macro_use, line } => {
                    let target = self.modules[m].target;
                    let mp = [self.modules[m].path.clone(), vec![name.clone()]].concat();
                    let child = self.new_module(target, mp, Some(m), *vis);
                    if self.modules[m].children.insert(name.clone(), child).is_some() {
                        self.errors.push(format!("{file}:{line}: mod {name} stands twice; not supported"));
                    }
                    let mut c = ctx.clone();
                    c.extend(mctx.iter().cloned());
                    let mut cenv = env.clone();
                    let sub = join(dir, name);
                    match (body, path) {
                        (Some(b), None) => self.walk(b, file, child, &c, &mut cenv, &sub, true),
                        (Some(_), Some(_)) => self.errors.push(format!("{file}:{line}: #[path] on an inline module is not supported")),
                        (None, Some(p)) => {
                            // rustc: relative to the file's folder, or to the inline modules' folder inside one.
                            let f = join(&if inline { dir.to_string() } else { dir_of(file) }, p);
                            if self.files.contains_key(&f) {
                                self.walk_file(&f, child, c, &mut cenv, &dir_of(&f));
                            } else {
                                self.errors.push(format!("{file}:{line}: mod {name}: no file {f}"));
                            }
                        }
                        (None, None) => {
                            let (a, b) = (format!("{sub}.rs"), format!("{sub}/mod.rs"));
                            match (self.files.contains_key(&a), self.files.contains_key(&b)) {
                                (true, false) => self.walk_file(&a, child, c, &mut cenv, &sub),
                                (false, true) => self.walk_file(&b, child, c, &mut cenv, &sub),
                                _ => self.errors.push(format!("{file}:{line}: mod {name}: {a} or {b} must exist, one of them")),
                            }
                        }
                    }
                    if *macro_use {
                        *env = cenv;
                    }
                }
            }
        }
    }

    // ---- what a name means ----

    fn sees(&self, from: usize, vis: Vis, owner: usize) -> bool {
        let (a, b) = (&self.modules[from], &self.modules[owner]);
        let up = |n: usize| a.target == b.target && a.path.starts_with(&b.path[..b.path.len().saturating_sub(n)]);
        match vis {
            Vis::Pub => true,
            Vis::Crate | Vis::In => a.target == b.target,
            Vis::Super => up(1),
            Vis::Private => up(0),
        }
    }

    /// The definitions called `name` in module `m`, as seen from module `from`. Empty: no item of the workspace.
    fn lookup(&self, m: usize, name: &str, ns: Ns, from: usize) -> Meaning {
        let key = (m, name.to_string(), ns, from);
        if let Some(r) = self.memo.borrow().get(&key) {
            return r.clone();
        }
        let top = self.active.borrow().is_empty();
        let md = &self.modules[m];
        let mut out = Meaning::new();
        for &(site, d) in md.defs.get(name).into_iter().flatten() {
            let def = &self.items[site].defs[d];
            let ok = match ns {
                Ns::Any => def.kind != "macro_rules",
                Ns::Macro => def.exported,
                Ns::All => true,
            };
            if ok && (def.kind == "macro_rules" || self.sees(from, def.vis, m)) {
                out.insert((R::Def(site, String::new()), String::new()));
            }
        }
        if let Some(&c) = md.children.get(name)
            && ns == Ns::All
            && self.sees(from, self.modules[c].vis, m)
        {
            out.insert((R::Mod(c), String::new()));
        }
        for (k, u) in md.uses.iter().enumerate() {
            if !u.glob && u.alias == name && self.sees(from, u.vis, m) && self.active.borrow_mut().insert((m, k)) {
                for (r, c) in self.resolve(m, &u.segs, Ns::All, m) {
                    if self.fits(&r, ns) {
                        out.insert((r, [c.as_str(), u.cfg.as_str()].concat()));
                    }
                }
                self.active.borrow_mut().remove(&(m, k));
            }
        }
        if out.is_empty() {
            for (k, u) in md.uses.iter().enumerate() {
                if u.glob && self.sees(from, u.vis, m) && self.active.borrow_mut().insert((m, k)) {
                    for (base, c) in self.resolve(m, &u.segs, Ns::All, m) {
                        let found = match base {
                            R::Mod(b) => self.lookup(b, name, ns, m),
                            R::Def(s, rest) if rest.is_empty() && self.items[s].defs.iter().any(|d| d.variants.iter().any(|v| v == name)) => {
                                Meaning::from([(R::Def(s, format!("::{name}")), String::new())])
                            }
                            _ => Meaning::new(),
                        };
                        out.extend(found.into_iter().map(|(r, d)| (r, [d.as_str(), c.as_str(), u.cfg.as_str()].concat())));
                    }
                    self.active.borrow_mut().remove(&(m, k));
                }
            }
        }
        if top {
            self.memo.borrow_mut().insert(key, out.clone());
        }
        out
    }

    fn fits(&self, r: &R, ns: Ns) -> bool {
        let mac = |s: usize| self.items[s].kind == "macro_rules";
        match (r, ns) {
            (_, Ns::All) | (R::Ext(_), _) => true,
            (R::Mod(_), _) => false,
            (R::Def(s, _), Ns::Macro) => mac(*s),
            (R::Def(s, _), Ns::Any) => !mac(*s),
        }
    }

    /// Follows a path from module `m`. `Ext` for what lies outside the workspace; empty for a single unknown name.
    fn resolve(&self, m: usize, segs: &[String], ns: Ns, from: usize) -> Meaning {
        let one = |r: R| Meaning::from([(r, String::new())]);
        let text = segs.join("::");
        let last = segs.len() == 1;
        let mut k = 1;
        let mut cur = match segs[0].as_str() {
            "crate" | "$crate" => one(R::Mod(self.targets[self.modules[m].target].root)),
            "self" => one(R::Mod(m)),
            "Self" => return one(R::Ext(text)),
            "super" => match self.modules[m].parent {
                Some(p) => one(R::Mod(p)),
                None => return one(R::Ext(format!("?{text}"))),
            },
            "" => {
                k = 2;
                segs.get(1).and_then(|s| self.libs.get(s)).map_or_else(|| one(R::Ext(segs[1..].join("::"))), |&r| one(R::Mod(r)))
            }
            s => {
                let r = self.lookup(m, s, if last { ns } else { Ns::All }, from);
                if !r.is_empty() {
                    r
                } else if let Some(&l) = self.libs.get(s) {
                    one(R::Mod(l))
                } else if last && ns != Ns::All {
                    return r;
                } else {
                    return one(R::Ext(text));
                }
            }
        };
        if k == 2 && matches!(cur.first(), Some((R::Ext(_), _))) {
            return cur;
        }
        for (i, s) in segs.iter().enumerate().skip(k) {
            let is_last = i + 1 == segs.len();
            let mut next = Meaning::new();
            for (r, c) in cur {
                match r {
                    R::Mod(b) if s == "super" => {
                        next.extend(self.modules[b].parent.map(|p| (R::Mod(p), c)));
                    }
                    R::Mod(b) => {
                        let f = self.lookup(b, s, if is_last { ns } else { Ns::All }, from);
                        if f.is_empty() {
                            // Most likely made by a macro: known by its module's place, so a move shows.
                            next.insert((R::Ext(format!("?{}::{s}", self.module_name(b))), c));
                        } else {
                            next.extend(f.into_iter().map(|(r, d)| (r, format!("{d}{c}"))));
                        }
                    }
                    R::Def(d, rest) => {
                        next.insert((R::Def(d, format!("{rest}::{s}")), c));
                    }
                    R::Ext(e) => {
                        next.insert((R::Ext(format!("{e}::{s}")), c));
                    }
                }
            }
            cur = next;
        }
        cur
    }

    /// Whether `segs`, written in module `m`, is a module or a crate of ours.
    pub fn module_at(&self, m: usize, segs: &[String]) -> bool {
        self.resolve(m, segs, Ns::All, m).iter().any(|(r, _)| matches!(r, R::Mod(_)))
    }

    /// Whether a trait of ours has something of that name.
    pub fn trait_with(&self, name: &str) -> bool {
        self.items.iter().any(|i| i.methods.iter().any(|m| m == name))
    }

    pub fn module_name(&self, m: usize) -> String {
        let t = &self.targets[self.modules[m].target];
        let root = if t.kind == "lib" { t.krate.clone() } else { t.file.strip_prefix(CRATES).unwrap_or(&t.file).to_string() };
        [vec![root], self.modules[m].path.clone()].concat().join("::")
    }

    /// What `segs` means inside item `it`, compiled at `h`: every definition in reach, from inside the item and from around it. Which
    /// of them wins depends on the block a name stands in, which is not tracked: a change of any of them is reported.
    fn mean(&self, it: &Item, h: &Home, segs: &[String], bang: bool) -> Meaning {
        if bang && segs.len() == 1 {
            let r: Meaning = h.macros.iter().filter(|(n, _)| *n == segs[0]).enumerate().map(|(i, (_, s))| (R::Def(*s, format!("#{i}")), String::new())).collect();
            if !r.is_empty() {
                return r;
            }
        }
        let ns = if bang { Ns::Macro } else { Ns::Any };
        let mut out = Meaning::new();
        if it.inner_names.contains(&segs[0]) {
            out.insert((R::Ext(format!("(inside) {}", segs.join("::"))), String::new()));
        }
        for u in it.inner_uses.iter().filter(|u| !u.glob && u.alias == segs[0] && u.segs != segs) {
            out.extend(self.resolve(h.module, &[&u.segs[..], &segs[1..]].concat(), if segs.len() == 1 { Ns::All } else { ns }, h.module).into_iter().filter(|(r, _)| self.fits(r, ns)));
        }
        out.extend(self.resolve(h.module, segs, ns, h.module));
        for u in it.inner_uses.iter().filter(|u| u.glob) {
            for (r, _) in self.resolve(h.module, &u.segs, Ns::All, h.module) {
                match r {
                    R::Mod(b) => {
                        let first = self.lookup(b, &segs[0], if segs.len() == 1 { ns } else { Ns::All }, h.module);
                        if !first.is_empty() {
                            out.extend(self.resolve(b, segs, ns, h.module));
                        }
                    }
                    R::Def(s, rest) if self.items[s].defs.iter().any(|d| d.variants.contains(&segs[0])) => {
                        out.insert((R::Def(s, format!("{rest}::{}", segs.join("::"))), String::new()));
                    }
                    _ => {}
                }
            }
        }
        out
    }

    /// Every name item `k` uses at home `h`, with its meaning, in token order: its own, those in strings, those in the bodies of
    /// the workspace macros it calls (they resolve where the call stands), and the traits its method calls could come from.
    /// The number is the place of an own name among the item's tokens; the others have none.
    pub fn names(&self, k: usize, h: &Home) -> Vec<(Option<usize>, String, Meaning)> {
        let it = &self.items[k];
        let mut out = vec![];
        if it.kind == "macro_rules" {
            // Its other names resolve where it is called; `$crate` is the crate it stands in.
            let root = self.targets[h.target].root;
            for (i, t) in it.toks.iter().enumerate() {
                if let P { segs, bang, .. } = t
                    && segs[0] == "$crate"
                {
                    out.push((Some(i), segs.join("::"), self.resolve(root, segs, if *bang { Ns::Macro } else { Ns::Any }, root)));
                }
            }
            return out;
        }
        self.names_in(it, h, &it.toks, &mut out, true);
        for c in &it.caps {
            out.push((None, format!("\"{}\"", c.join("::")), self.mean(it, h, c, false)));
        }
        let mut methods = BTreeSet::new();
        reached_by_trait(&it.toks, &mut methods);
        for m in self.called_macros(k, h) {
            let body = &self.items[m];
            self.names_in(it, h, &body.toks, &mut out, false);
            for c in &body.caps {
                out.push((None, format!("(macro) \"{}\"", c.join("::")), self.mean(it, h, c, false)));
            }
            reached_by_trait(&body.toks, &mut methods);
        }
        let mut traits = self.traits_in(h.module);
        for u in &it.inner_uses {
            for (r, _) in self.resolve(h.module, &u.segs, Ns::All, h.module) {
                match r {
                    R::Def(s, _) if self.items[s].kind == "trait" => drop(traits.insert(s)),
                    R::Mod(b) if u.glob => traits.extend(self.traits_in(b)),
                    _ => {}
                }
            }
        }
        for n in methods {
            let from: Meaning = traits.iter().filter(|t| self.items[**t].methods.contains(&n)).map(|t| (R::Def(*t, String::new()), String::new())).collect();
            out.push((None, format!(".{n}()"), from));
        }
        out
    }

    /// The outside modules whose whole content reaches module `m` through globs.
    pub fn globs_from_outside(&self, m: usize) -> Rc<BTreeSet<String>> {
        if let Some(g) = self.glob_memo.borrow().get(&m) {
            return g.clone();
        }
        let mut out = BTreeSet::new();
        self.outer_globs(m, &mut BTreeSet::new(), &mut out);
        let out = Rc::new(out);
        self.glob_memo.borrow_mut().insert(m, out.clone());
        out
    }
    /// What module `m` imports by name from outside, itself or through a glob of a module of ours: path and name. Capitalised ones
    /// only: a trait can be one of them, and a trait works without being named.
    pub fn imports_from_outside(&self, m: usize) -> BTreeSet<(String, String)> {
        let (mut out, mut seen, mut todo) = (BTreeSet::new(), BTreeSet::new(), vec![m]);
        while let Some(m) = todo.pop() {
            if !seen.insert(m) {
                continue;
            }
            for u in &self.modules[m].uses {
                for (r, _) in self.resolve(m, &u.segs, Ns::All, m) {
                    match r {
                        R::Mod(b) if u.glob => todo.push(b),
                        R::Ext(e) if !u.glob && !e.starts_with('?') && e.rsplit("::").next().unwrap().starts_with(char::is_uppercase) => drop(out.insert((e, u.alias.clone()))),
                        _ => {}
                    }
                }
            }
        }
        out
    }
    fn outer_globs(&self, m: usize, seen: &mut BTreeSet<usize>, out: &mut BTreeSet<String>) {
        if !seen.insert(m) {
            return;
        }
        for u in self.modules[m].uses.iter().filter(|u| u.glob) {
            for (r, _) in self.resolve(m, &u.segs, Ns::All, m) {
                match r {
                    R::Mod(b) => self.outer_globs(b, seen, out),
                    R::Ext(e) => { out.insert(e); }
                    R::Def(..) => {}
                }
            }
        }
    }

    pub fn resolve_macro(&self, k: usize, h: &Home, segs: &[String]) -> Meaning {
        self.mean(&self.items[k], h, segs, true)
    }

    fn names_in(&self, it: &Item, h: &Home, toks: &[Tok], out: &mut Vec<(Option<usize>, String, Meaning)>, own: bool) {
        let globs = self.globs_from_outside(h.module);
        let mark = |r: &str| Meaning::from([(R::Ext(format!("{r}{}::*", globs.iter().cloned().collect::<Vec<_>>().join("::*or"))), String::new())]);
        // Crates it may name without an import, as far as the manifest tells.
        let known = &self.known[&self.targets[h.target].krate];
        // Inside `#[...]` a small word is an attribute's, not a name of ours.
        let mut attr_end = 0;
        for (i, t) in toks.iter().enumerate() {
            if *t == S("#".into()) && i >= attr_end {
                let mut deep = 0;
                for (j, x) in toks.iter().enumerate().skip(i + 1) {
                    match x {
                        S(x) if x == "[" => deep += 1,
                        S(x) if x == "]" => deep -= 1,
                        S(x) if x == "!" => continue,
                        _ => {}
                    }
                    if deep == 0 {
                        attr_end = j;
                        break;
                    }
                }
            }
            if let P { segs, bang: false, look: false } = t
                && i > 0
                && toks[i - 1] == S("use".into())
            {
                // `use x::*` inside the item: what stands behind it. A module of ours may be renamed; its names are compared.
                let mut r = self.resolve(h.module, segs, Ns::All, h.module);
                r.retain(|(r, _)| !matches!(r, R::Mod(_)));
                out.push((own.then_some(i), format!("use {}:", segs.join("::")), r));
            } else if let P { segs, bang: false, look: false } = t
                && toks.get(i + 1) == Some(&S(":".into()))
            {
                // A field, a parameter or a bound, and nothing to resolve; or a constant that is a key in a macro's own language.
                let mut r = self.mean(it, h, segs, false);
                r.retain(|(r, _)| match r {
                    R::Def(s, _) => ["const", "static", "macro-call"].contains(&self.items[*s].kind),
                    R::Mod(_) => false,
                    R::Ext(_) => true,
                });
                out.push((own.then_some(i), format!("{}{}:", if own { "" } else { "(macro) " }, segs.join("::")), r));
            }
            if let P { segs, bang, look: true } = t {
                let called = !bang && toks.get(i + 1) == Some(&S("(".into()));
                // A macro of a library names its own crate, wherever it is called.
                let mut r = if segs[0] == "$crate" { Meaning::new() } else { self.mean(it, h, segs, *bang) };
                let w = format!("{}{}{}", if own { "" } else { "(macro) " }, segs.join("::"), if *bang { "!" } else if called { "()" } else { "" });
                // What no import names can only come through a glob import of an outside crate: say which. A path too, when its first
                // part is no crate.
                let small = segs[0].starts_with(|c: char| c.is_lowercase());
                let variant = it.defs.iter().any(|d| d.variants.contains(&segs[0]));
                if globs.is_empty() || variant || segs[0] == "$crate" || PRIMITIVES.contains(&segs[0].as_str()) || is_known(&segs[0], *bang || (called && segs.len() == 1)) || (i < attr_end && small) {
                } else if r.is_empty() {
                    r = mark("");
                } else if segs.len() > 1 && r == Meaning::from([(R::Ext(segs.join("::")), String::new())]) && !["std", "core", "alloc", ""].contains(&segs[0].as_str()) && !known.contains(&segs[0]) {
                    r = mark(&format!("{} of ", segs.join("::")));
                }
                out.push((own.then_some(i), w, r));
            }
        }
    }

    /// The workspace macros item `k` calls, and those they call.
    pub fn called_macros(&self, k: usize, h: &Home) -> Vec<usize> {
        let it = &self.items[k];
        let mut out: Vec<usize> = vec![];
        let mut todo = vec![k];
        while let Some(x) = todo.pop() {
            for t in &self.items[x].toks {
                if let P { segs, bang: true, .. } = t {
                    for (r, _) in self.mean(it, h, segs, true) {
                        if let R::Def(s, _) = r
                            && !out.contains(&s)
                            && s != k
                        {
                            out.push(s);
                            todo.push(s);
                        }
                    }
                }
            }
        }
        out
    }

    fn traits_in(&self, m: usize) -> BTreeSet<usize> {
        if let Some(t) = self.trait_memo.borrow().get(&m) {
            return t.clone();
        }
        self.trait_memo.borrow_mut().insert(m, BTreeSet::new()); // stops a circle of globs
        let mut out: BTreeSet<usize> = self.modules[m].defs.values().flatten().map(|d| d.0).filter(|s| self.items[*s].kind == "trait").collect();
        for u in &self.modules[m].uses {
            for (r, _) in self.resolve(m, &u.segs, Ns::All, m) {
                match r {
                    R::Def(s, _) if self.items[s].kind == "trait" => drop(out.insert(s)),
                    R::Mod(b) if u.glob => out.extend(self.traits_in(b)),
                    _ => {}
                }
            }
        }
        self.trait_memo.borrow_mut().insert(m, out.clone());
        out
    }

    /// How well names resolve, and the called or capitalised names with no meaning: the measure of this tool's own sight.
    pub fn sight(&self) -> (usize, usize, BTreeMap<String, usize>) {
        let (mut ours, mut outside, mut blind) = (0, 0, BTreeMap::new());
        for (k, it) in self.items.iter().enumerate() {
            let Some(h) = self.first_home(k) else { continue };
            for (_, w, m) in self.names(k, h) {
                match m.first() {
                    Some((R::Ext(e), _)) if e.starts_with('?') => *blind.entry(e.clone()).or_default() += 1,
                    Some((R::Ext(_), _)) => outside += 1,
                    Some(_) => ours += 1,
                    None if unknown(&w, it) => *blind.entry(w).or_default() += 1,
                    None => {}
                }
            }
        }
        (ours, outside, blind)
    }

    pub fn id(&self, k: usize) -> String {
        let i = &self.items[k];
        let f = i.file.strip_prefix(CRATES).unwrap_or(&i.file);
        [vec![f.to_string()], i.inner.clone(), vec![i.name.clone()]].concat().join("::")
    }

    /// The home that counts first: the library, then programs, tests, examples; the file's own crate before others.
    pub fn first_home(&self, k: usize) -> Option<&Home> {
        let i = &self.items[k];
        let own = crate_of(&i.file);
        i.homes.iter().min_by_key(|h| {
            let t = &self.targets[h.target];
            (["lib", "bin", "build", "test", "example", "bench"].iter().position(|k| *k == t.kind), t.krate != own)
        })
    }

    /// How many copies of a static of item `k` meet in one program beyond the first: `#[path]` twice in one program, or a
    /// program that also links a library holding the same file. A `cdylib` cannot be linked, so it is no such library.
    pub fn extra_copies(&self, k: usize) -> usize {
        let homes = &self.items[k].homes;
        let linkable = |h: &&Home| {
            let t = &self.targets[h.target];
            t.kind == "lib" && !self.files.get(&format!("{CRATES}{}/Cargo.toml", t.krate)).is_some_and(|c| c.contains("[\"cdylib\"]"))
        };
        let targets: BTreeSet<usize> = homes.iter().map(|h| h.target).collect();
        targets
            .iter()
            .map(|t| homes.iter().filter(|h| h.target == *t).count() + homes.iter().filter(linkable).filter(|h| h.target != *t).count() - 1)
            .sum()
    }
}

const PRIMITIVES: [&str; 17] = ["bool", "char", "str", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize"];

/// Names of the language and its prelude. `call`: the ones that count only as a macro or a call too.
fn is_known(name: &str, call: bool) -> bool {
    const KNOWN: &str = " Some None Ok Err Option Result Vec String Box Clone Copy Default Iterator IntoIterator DoubleEndedIterator \
        ExactSizeIterator Extend From Into TryFrom TryInto FromIterator Drop Fn FnMut FnOnce Send Sync Sized Unpin AsRef AsMut ToOwned \
        ToString PartialEq Eq PartialOrd Ord Debug Hash Self drop size_of size_of_val align_of align_of_val vec format println print \
        eprintln eprint panic assert assert_eq \
        assert_ne debug_assert debug_assert_eq debug_assert_ne matches write writeln unreachable unimplemented todo env option_env concat \
        include include_str include_bytes module_path file line column stringify thread_local macro_rules cfg compile_error dbg ";
    const ATTRS: &str = " cfg cfg_attr derive allow expect repr any all not deprecated serde should_panic tag content rename target_feature warn deny ";
    let listed = |l: &str| l.contains(&format!(" {name} "));
    // `line` and `file` are macros of the prelude and ordinary names as well.
    let small = name.starts_with(|c: char| c.is_lowercase());
    (!small || call) && (listed(KNOWN) || listed(ATTRS))
}

/// True for a name that must mean something and that this tool cannot place: called, a macro, or capitalised, and neither
/// bound in the item nor known from the language and its prelude.
pub fn unknown(w: &str, it: &Item) -> bool {
    let own = w.trim_start_matches("(macro) ");
    let name = own.trim_end_matches(['!', '(', ')']);
    let must = own != name || name.starts_with(|c: char| c.is_uppercase());
    // A binding of the caller is not seen by the macro it calls.
    let bound = own == w && it.bound.contains(name);
    must && !name.ends_with(':') && !it.defs.iter().any(|d| d.variants.iter().any(|v| v == name)) && !name.starts_with(['.', '"', '$']) && !bound && !is_known(name, own != name)
}

/// The names that a trait in scope can give a meaning: `x.name(`, `X::name`, `<X>::name`.
fn reached_by_trait(toks: &[Tok], out: &mut BTreeSet<String>) {
    for (i, t) in toks.iter().enumerate() {
        match t {
            S(n) if i > 0 && n.starts_with(|c: char| c.is_alphabetic() || c == '_') => {
                let before = &toks[i - 1];
                let call = matches!(toks.get(i + 1), Some(S(p)) if p == "(" || p == "::");
                if *before == S("::".into()) || (*before == S(".".into()) && call) {
                    out.insert(n.clone());
                }
            }
            P { segs, bang: false, .. } if segs.len() > 1 => drop(out.insert(segs.last().unwrap().clone())),
            _ => {}
        }
    }
}

/// The dependencies a manifest names: the crate, its whole value without spaces, and the kind of list it stands in (`` for the plain
/// one, `dev-`, `target.'...'.`). `x.workspace = true` is `x` with `workspace=true`.
pub fn deps(toml: &str) -> Vec<(String, String, String)> {
    let mut out: Vec<(String, String, String)> = vec![];
    let mut kind = String::new();
    // `on`: in a list of dependencies. `one`: in the section of a single one.
    let (mut on, mut one, mut open) = (false, false, 0i32);
    for l in toml.lines() {
        let l = l.split(" #").next().unwrap().trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        if open == 0 && l.starts_with('[') {
            let h = l.trim_matches(['[', ']']);
            on = h.ends_with("dependencies");
            kind = h.split("dependencies").next().unwrap().replace(' ', "");
            one = h.contains("dependencies.");
            // `[dependencies.x]`: what follows are the keys of `x`.
            if let Some((_, n)) = h.rsplit_once("dependencies.") {
                out.push((n.into(), String::new(), kind.clone()));
            }
            continue;
        }
        let text = l.replace(' ', "");
        if on && open == 0 {
            let (n, v) = text.split_once('=').unwrap_or((&text, ""));
            let (n, v) = n.split_once('.').map_or((n, v.to_string()), |(n, k)| (n, format!("{k}={v}")));
            out.push((n.trim_matches('"').into(), v, kind.clone()));
        } else if let Some(d) = out.last_mut().filter(|_| on || one) {
            d.1 += &text;
        }
        open += l.matches(['[', '{']).count() as i32 - l.matches([']', '}']).count() as i32;
    }
    out
}

/// Names inside string literals that reach code: `{name}` in a format string, and the paths in `#[serde(...)]`.
fn captures(toks: &[Tok]) -> Vec<Vec<String>> {
    let mut out = vec![];
    for (i, t) in toks.iter().enumerate() {
        let S(s) = t else { continue };
        if !s.ends_with(['"', '#']) || !s.contains('"') {
            continue;
        }
        if i >= 2
            && toks[i - 1] == S("=".into())
            && let P { segs, .. } = &toks[i - 2]
            && SERDE_PATHS.contains(&segs[0].as_str())
        {
            out.push(s.trim_matches('"').split("::").map(str::to_string).collect());
        }
        for part in s.split('{').skip(1) {
            let part = part.trim_start();
            let word = |s: &str| s.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect::<String>();
            let name = |n: &str| n.starts_with(|c: char| c.is_alphabetic() || c == '_');
            let n = word(part);
            if name(&n) && part[n.len()..].trim_start().starts_with([':', '}']) {
                out.push(vec![n]);
            }
            // A width or a precision: `{x:>W$.P$}`.
            for s in part.split('}').next().unwrap().split('$').rev().skip(1) {
                let n: String = s.chars().rev().take_while(|c| c.is_alphanumeric() || *c == '_').collect::<Vec<_>>().into_iter().rev().collect();
                if name(&n) {
                    out.push(vec![n]);
                }
            }
        }
    }
    out
}

fn flat_text(ts: TokenStream) -> String {
    flatten(ts).toks.iter().map(tok_text).collect::<Vec<_>>().join("")
}
pub fn tok_text(t: &Tok) -> String {
    match t {
        P { segs, .. } => segs.join("::"),
        S(s) => s.clone(),
    }
}
pub fn dir_of(f: &str) -> String {
    f.rsplit_once('/').map_or(String::new(), |x| x.0.to_string())
}
pub fn crate_of(f: &str) -> &str {
    f.strip_prefix(CRATES).unwrap_or(f).split('/').next().unwrap_or("")
}
fn join(dir: &str, rel: &str) -> String {
    let mut p: Vec<&str> = dir.split('/').collect();
    for s in rel.split('/') {
        match s {
            ".." => drop(p.pop()),
            "." => {}
            s => p.push(s),
        }
    }
    p.join("/")
}

/// The `//` and `/* */` comments of a file (not docs): what stands between the tokens. They are no tokens, so only reported.
pub fn comments(text: &str) -> Vec<String> {
    fn go(ts: TokenStream, out: &mut Vec<(usize, usize)>) {
        for t in ts {
            match t {
                TokenTree::Group(g) => {
                    let (a, b) = (g.span_open().byte_range(), g.span_close().byte_range());
                    out.push((a.start, a.end));
                    go(g.stream(), out);
                    out.push((b.start, b.end));
                }
                t => {
                    let r = t.span().byte_range();
                    out.push((r.start, r.end));
                }
            }
        }
    }
    let Ok(ts) = TokenStream::from_str(text) else { return vec![] };
    let mut spans = vec![];
    go(ts, &mut spans);
    spans.push((text.len(), text.len()));
    let mut at = 0;
    let mut out = vec![];
    for (a, b) in spans {
        if a > at {
            out.extend(text[at..a].lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_string));
        }
        at = at.max(b);
    }
    out
}

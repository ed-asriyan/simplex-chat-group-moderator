//! The rules of the method's *Components and glue* that the compiler does not
//! keep, checked on the source in Rust of `src/`: the components
//! (`components/<name>`), each its ports (`ports`) and its implementation
//! (`implementation`), and the apps (`apps/<app>`), each its composition root
//! and its glue (`src/glue`):
//!
//! - a component is its ports and its implementation, each a crate, and
//!   nothing else, but for the components without ports this check names;
//! - the ports depend on nothing of the workspace, and are two flat lists of
//!   functions, `Inbound` and `Outbound`, and the value types they exchange:
//!   no function, no `impl`, no module;
//! - an implementation depends on its own ports and nothing else of the
//!   workspace, shows the outside only its ports (`pub use <name>_ports as
//!   ports`) and how to make an instance of it (`pub fn new`), and `new` only
//!   hands what it is given to the implementation, by one call;
//! - it is tested from outside: its `tests/` reach it only through what it
//!   shows (the compiler keeps that), and call every function of its
//!   `Inbound`;
//! - `moderator` and `bot_dm` are pure: they use only crates of pure
//!   computation, do no I/O and read no clock — the time is handed in;
//! - an app depends on the components only, and its glue names their ports
//!   only, never an implementation;
//! - the glue decides nothing: a method of an outbound port is one call of one
//!   provider's function, a converter only moves fields and variants to the
//!   same-named ones, and a driver is a loop over one call, each item passed
//!   on by one call.
//!
//! A provider made after the glue that reaches it is reached through
//! `Late` (`self.bot_dm.get()`); a provider's function that does not wait is
//! called without `.await`.
#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use syn::visit::Visit;
use syn::{Expr, FnArg, ImplItem, Item, Pat, ReturnType, Stmt, Visibility};

/// `src/`, where the components and the apps are.
fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The names of the directories of `dir`.
fn directories(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap())
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// The components without ports, and why. Not written in Rust, they are
/// checked by the check of their own language.
const WITHOUT_PORTS: &[(&str, &str)] = &[(
    "webeditor",
    "the web editor: static files the browser loads, which the bot reaches only by the link it sends; the end-to-end tests are its tests",
)];

/// The components with ports: every directory of `components/` but those
/// without.
fn components() -> Vec<String> {
    directories(&workspace().join("components"))
        .into_iter()
        .filter(|name| !WITHOUT_PORTS.iter().any(|(c, _)| c == name))
        .collect()
}

fn apps() -> Vec<String> {
    directories(&workspace().join("apps"))
}

/// A component's ports.
fn ports_dir(component: &str) -> PathBuf {
    workspace().join("components").join(component).join("ports")
}

/// A component's implementation.
fn implementation(component: &str) -> PathBuf {
    workspace()
        .join("components")
        .join(component)
        .join("implementation")
}

/// The source of a component's ports.
fn ports_of(component: &str) -> PathBuf {
    ports_dir(component).join("src/lib.rs")
}

/// The crates of the workspace that the crate at `dir` depends on, by their
/// paths, relative to `src/`.
fn workspace_dependencies(dir: &Path) -> Vec<String> {
    let manifest = fs::read_to_string(dir.join("Cargo.toml")).unwrap();
    let src = workspace().canonicalize().unwrap();
    manifest
        .lines()
        .filter_map(|line| {
            let path = line.split("path = \"").nth(1)?;
            let path = path.split('"').next()?;
            let full = dir.join(path).canonicalize().unwrap();
            Some(full.strip_prefix(&src).unwrap().display().to_string())
        })
        .collect()
}

#[test]
fn a_component_is_its_ports_and_its_implementation() {
    for component in components() {
        let mut entries: Vec<String> =
            fs::read_dir(workspace().join("components").join(&component))
                .unwrap()
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .collect();
        entries.sort();
        assert_eq!(
            entries,
            ["implementation", "ports"],
            "components/{component} is its `ports` and its `implementation`, and nothing else"
        );
    }
}

#[test]
fn a_component_without_ports_is_one() {
    for (component, _) in WITHOUT_PORTS {
        let dir = workspace().join("components").join(component);
        assert!(
            dir.is_dir(),
            "components/{component}: named without ports, and not there"
        );
        assert!(
            !dir.join("ports").exists() && !dir.join("Cargo.toml").exists(),
            "components/{component}: named without ports, and has them, or is a crate"
        );
    }
}

#[test]
fn the_ports_depend_on_nothing_of_the_workspace() {
    for component in components() {
        let dir = ports_dir(&component);
        assert_eq!(
            workspace_dependencies(&dir),
            Vec::<String>::new(),
            "components/{component}/ports depends on a crate of the workspace"
        );
        for entry in fs::read_dir(&dir).unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            assert!(
                ["Cargo.toml", "src"].contains(&name.as_str()),
                "components/{component}/ports/{name}: the ports are `Cargo.toml` and `src/lib.rs`"
            );
        }
        let sources: Vec<String> = fs::read_dir(dir.join("src"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        assert_eq!(
            sources,
            ["lib.rs"],
            "components/{component}/ports/src: the ports are one file"
        );
    }
}

fn parse(path: &Path) -> syn::File {
    let source = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    syn::parse_file(&source).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn is_pub(vis: &Visibility) -> bool {
    matches!(vis, Visibility::Public(_))
}

#[test]
fn an_implementation_depends_on_its_own_ports_only() {
    for component in components() {
        assert_eq!(
            workspace_dependencies(&implementation(&component)),
            [format!("components/{component}/ports")],
            "components/{component}/implementation depends on a crate of the workspace other than its ports"
        );
    }
}

#[test]
fn an_app_depends_on_the_components_only() {
    for app in apps() {
        for dependency in workspace_dependencies(&workspace().join("apps").join(&app)) {
            assert!(
                dependency.starts_with("components/"),
                "apps/{app} depends on `{dependency}`: an app makes the components"
            );
        }
    }
}

/// The paths a file names, as their first segment.
#[derive(Default)]
struct Roots(BTreeSet<String>);

impl<'ast> Visit<'ast> for Roots {
    fn visit_path(&mut self, path: &'ast syn::Path) {
        if let Some(first) = path.segments.first() {
            self.0.insert(first.ident.to_string());
        }
        syn::visit::visit_path(self, path);
    }

    fn visit_use_tree(&mut self, tree: &'ast syn::UseTree) {
        match tree {
            syn::UseTree::Path(p) => {
                self.0.insert(p.ident.to_string());
            }
            syn::UseTree::Name(n) => {
                self.0.insert(n.ident.to_string());
            }
            syn::UseTree::Rename(r) => {
                self.0.insert(r.ident.to_string());
            }
            syn::UseTree::Group(g) => g.items.iter().for_each(|t| self.visit_use_tree(t)),
            syn::UseTree::Glob(_) => {}
        }
    }
}

#[test]
fn the_glue_names_the_ports_only() {
    let components = components();
    let mut problems = Vec::new();
    for file in glue_files().into_iter().chain(glue_helpers()) {
        let source = parse(&file);
        let mut roots = Roots::default();
        roots.visit_file(&source);
        // The glue's own modules, named after the component whose outbound
        // port they are (`mod moderator;`), are not that component.
        for item in &source.items {
            if let Item::Mod(m) = item {
                roots.0.remove(&m.ident.to_string());
            }
        }
        for component in &components {
            if roots.0.contains(component) {
                problems.push(format!(
                    "{}: names `{component}`, not its ports",
                    file.strip_prefix(workspace()).unwrap().display()
                ));
            }
        }
    }
    assert!(
        problems.is_empty(),
        "the glue reaches an implementation:\n{}",
        problems.join("\n")
    );
}

/// `f(a, b)` or `T::f(a, b)`, awaited or not, maybe with `?`: one call that
/// takes the bindings it is given, as they are; or a unit value, `T`.
fn hands_off(expr: &Expr) -> bool {
    let call = match expr {
        Expr::Try(t) => &*t.expr,
        other => other,
    };
    let call = match call {
        Expr::Await(a) => &*a.base,
        other => other,
    };
    match call {
        Expr::Call(c) => {
            matches!(&*c.func, Expr::Path(_)) && c.args.iter().all(|a| ident(a).is_some())
        }
        Expr::Path(_) => true,
        _ => false,
    }
}

#[test]
fn a_component_shows_only_its_ports_and_new() {
    for component in components() {
        let lib = parse(&implementation(&component).join("src/lib.rs"));
        let mut has_new = false;
        let mut shows_ports = false;
        let ports = format!("{component}_ports as ports");
        for item in &lib.items {
            match item {
                Item::Mod(m) => assert!(!is_pub(&m.vis), "components/{component}: a public module"),
                Item::Use(u) if is_pub(&u.vis) => {
                    let shown = quote_tree(&u.tree);
                    assert_eq!(
                        shown, ports,
                        "components/{component}: it shows `{shown}`, not its ports"
                    );
                    shows_ports = true;
                }
                Item::Fn(f) if is_pub(&f.vis) => {
                    assert_eq!(
                        f.sig.ident, "new",
                        "components/{component}: a public function other than `new`"
                    );
                    let one_call = match &f.block.stmts[..] {
                        [Stmt::Expr(body, None)] => hands_off(body),
                        _ => false,
                    };
                    assert!(
                        one_call,
                        "components/{component}: `new` does more than hand what it is given to the implementation, by one call"
                    );
                    has_new = true;
                }
                Item::Struct(s) => {
                    assert!(!is_pub(&s.vis), "components/{component}: a public struct")
                }
                Item::Enum(e) => assert!(!is_pub(&e.vis), "components/{component}: a public enum"),
                Item::Trait(t) => {
                    assert!(!is_pub(&t.vis), "components/{component}: a public trait")
                }
                Item::Type(t) => assert!(!is_pub(&t.vis), "components/{component}: a public type"),
                Item::Const(c) => {
                    assert!(!is_pub(&c.vis), "components/{component}: a public const")
                }
                Item::Static(s) => {
                    assert!(!is_pub(&s.vis), "components/{component}: a public static")
                }
                _ => {}
            }
        }
        assert!(has_new, "components/{component}: no `pub fn new`");
        assert!(shows_ports, "components/{component}: no `pub use {ports}`");
    }
}

/// `a_ports as ports`, `a::b`: a `use` tree as it is written.
fn quote_tree(tree: &syn::UseTree) -> String {
    match tree {
        syn::UseTree::Path(p) => format!("{}::{}", p.ident, quote_tree(&p.tree)),
        syn::UseTree::Name(n) => n.ident.to_string(),
        syn::UseTree::Rename(r) => format!("{} as {}", r.ident, r.rename),
        syn::UseTree::Glob(_) => "*".into(),
        syn::UseTree::Group(g) => format!(
            "{{{}}}",
            g.items
                .iter()
                .map(quote_tree)
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// The traits whose `impl` the ports may hold: what reading and writing a
/// value needs.
const SERIALIZATION_TRAITS: &[&str] = &["Default", "From", "TryFrom", "Serialize", "Deserialize"];

#[test]
fn a_components_ports_are_two_flat_lists_of_functions() {
    for component in components() {
        let ports = parse(&ports_of(&component));
        let mut traits = BTreeSet::new();
        for item in &ports.items {
            match item {
                Item::Trait(t) => {
                    let name = t.ident.to_string();
                    assert!(
                        name == "Inbound" || name == "Outbound",
                        "components/{component}/ports: a trait `{name}`: a port is `Inbound` or `Outbound`"
                    );
                    for item in &t.items {
                        assert!(
                            matches!(item, syn::TraitItem::Fn(_)),
                            "components/{component}: `{name}` has something other than functions"
                        );
                    }
                    traits.insert(name);
                }
                Item::Mod(m) => panic!(
                    "components/{component}/ports: a module `{}` in the ports",
                    m.ident
                ),
                // What a value's serialized form needs: a default value, a
                // conversion it is read through. A function of the ports'
                // own, which nothing outside them can call.
                Item::Fn(f) if is_pub(&f.vis) => panic!(
                    "components/{component}/ports: a public function `{}` in the ports",
                    f.sig.ident
                ),
                Item::Impl(i) => {
                    let serialized = i.trait_.as_ref().is_some_and(|(path, _)| {
                        SERIALIZATION_TRAITS.contains(&last_segment(path).as_str())
                    });
                    assert!(
                        serialized,
                        "components/{component}/ports: an `impl` in the ports other than what a value's serialized form needs"
                    );
                }
                Item::Macro(_) => panic!("components/{component}/ports: a macro in the ports"),
                Item::Use(u) if is_pub(&u.vis) => {
                    panic!("components/{component}/ports: a re-export in the ports")
                }
                _ => {}
            }
        }
        assert!(
            traits.contains("Inbound"),
            "components/{component}: no `Inbound`"
        );
    }
}

// ---------- the pure components

/// The components that are pure computation: what the bot decides is theirs,
/// so they are tested whole with fakes and run at any time they are handed.
const PURE: &[&str] = &["bot_dm", "moderator"];

/// The crates a pure component may use. A crate joins this list on purpose,
/// never by accident — which is the point of the list.
const PURE_CRATES: &[&str] = &[
    "async-trait",
    "chrono",
    "futures",
    "icu_normalizer",
    "icu_properties",
    "lz-str",
    "regex",
    "serde",
    "serde_json",
];

/// What else a pure component must not touch: the outside world, and the
/// clock.
const IMPURE: &[(&str, &str)] = &[
    ("std::fs", "I/O"),
    ("std::io", "I/O"),
    ("std::net", "I/O"),
    ("std::process", "I/O"),
    ("std::env", "I/O"),
    ("std::thread", "I/O"),
    ("Utc::now", "a clock"),
    ("Local::now", "a clock"),
    ("SystemTime::now", "a clock"),
    ("Instant::now", "a clock"),
];

/// The names in a manifest's `[dependencies]`.
fn dependencies(manifest: &str) -> Vec<String> {
    let mut inside = false;
    let mut names = Vec::new();
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line == "[dependencies]";
        } else if inside && let Some((name, _)) = line.split_once(['=', '.']) {
            names.push(name.trim().to_string());
        }
    }
    names
}

#[test]
fn a_pure_component_does_no_io_and_reads_no_clock() {
    let mut violations = Vec::new();
    for component in PURE {
        let dir = implementation(component);
        let manifest = fs::read_to_string(dir.join("Cargo.toml")).unwrap();
        for name in dependencies(&manifest) {
            if !PURE_CRATES.contains(&name.as_str()) && name != format!("{component}_ports") {
                violations.push(format!(
                    "components/{component}/implementation: depends on `{name}`"
                ));
            }
        }
        for path in rust_files(&dir.join("src")) {
            let name = path.file_name().unwrap().to_str().unwrap();
            if name.ends_with("tests.rs") || name == "fakes.rs" {
                continue;
            }
            let source = fs::read_to_string(&path).unwrap();
            for (index, line) in source.lines().enumerate() {
                // A comment may name what the code must not use.
                let code = line.split("//").next().unwrap_or_default();
                for (call, what) in IMPURE {
                    if code.contains(call) {
                        violations.push(format!(
                            "{}:{}: {what}: `{call}`",
                            path.strip_prefix(workspace()).unwrap().display(),
                            index + 1
                        ));
                    }
                }
            }
        }
    }
    assert!(
        violations.is_empty(),
        "a pure component reaches outside:\n{}",
        violations.join("\n")
    );
}

// ---------- the tests

/// The components no test of their own can make, and why.
const TESTED_END_TO_END_ONLY: &[(&str, &str)] = &[
    (
        "ai",
        "it asks OpenAI and OpenRouter over HTTP; its queue is tested inside, against scripted APIs",
    ),
    (
        "simplex",
        "it drives the SimpleX CLI, which only the end-to-end tests run",
    ),
];

/// The names of the functions of `trait_name` in the component's ports.
fn port_functions(component: &str, trait_name: &str) -> BTreeSet<String> {
    let ports = parse(&ports_of(component));
    ports
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Trait(t) if t.ident == trait_name => Some(t),
            _ => None,
        })
        .flat_map(|t| &t.items)
        .filter_map(|item| match item {
            syn::TraitItem::Fn(f) => Some(f.sig.ident.to_string()),
            _ => None,
        })
        .collect()
}

#[derive(Default)]
struct MethodCalls(BTreeSet<String>);

impl<'ast> Visit<'ast> for MethodCalls {
    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        self.0.insert(call.method.to_string());
        syn::visit::visit_expr_method_call(self, call);
    }

    /// The arguments of a macro (`assert_eq!(a.f().await, b)`), which syn
    /// leaves as tokens.
    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        let arguments = mac
            .parse_body_with(syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated);
        for argument in arguments.iter().flatten() {
            self.visit_expr(argument);
        }
    }
}

#[test]
fn a_component_is_tested_through_its_inbound_port() {
    for component in components() {
        if TESTED_END_TO_END_ONLY.iter().any(|(c, _)| *c == component) {
            continue;
        }
        let tests = implementation(&component).join("tests");
        assert!(
            tests.is_dir(),
            "components/{component}: no `tests/`, where it is tested through its `Inbound`"
        );
        let mut calls = MethodCalls::default();
        for file in rust_files(&tests) {
            calls.visit_file(&parse(&file));
        }
        for function in port_functions(&component, "Inbound") {
            assert!(
                calls.0.contains(&function),
                "components/{component}/tests: `Inbound::{function}` is never called"
            );
        }
    }
}

// ---------- the glue

/// Every `.rs` file under `dir`, at any depth.
fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(rust_files(&path));
        } else if path.extension().is_some_and(|e| e == "rs") {
            files.push(path);
        }
    }
    files
}

/// The glue's own helpers, which are no port's: `late.rs`.
const GLUE_HELPERS: &[&str] = &["late.rs"];

/// Every app's glue: `src/glue.rs` and what is under `src/glue/`.
fn glue_sources() -> Vec<PathBuf> {
    let mut files = Vec::new();
    for app in apps() {
        let src = workspace().join("apps").join(app).join("src");
        if src.join("glue.rs").exists() {
            files.push(src.join("glue.rs"));
        }
        if src.join("glue").is_dir() {
            files.extend(rust_files(&src.join("glue")));
        }
    }
    files.sort();
    files
}

fn is_helper(file: &Path) -> bool {
    GLUE_HELPERS.contains(&file.file_name().unwrap().to_str().unwrap())
}

fn glue_files() -> Vec<PathBuf> {
    glue_sources()
        .into_iter()
        .filter(|f| !is_helper(f))
        .collect()
}

fn glue_helpers() -> Vec<PathBuf> {
    glue_sources()
        .into_iter()
        .filter(|f| is_helper(f))
        .collect()
}

/// `a`: a single-segment path, a binding.
fn ident(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Path(p) if p.qself.is_none() && p.path.segments.len() == 1 => {
            Some(p.path.segments[0].ident.to_string())
        }
        _ => None,
    }
}

/// The binding `a` or `convert(a)` passes on.
fn passed(expr: &Expr) -> Option<String> {
    if let Some(name) = ident(expr) {
        return Some(name);
    }
    match expr {
        Expr::Call(call) if matches!(&*call.func, Expr::Path(_)) && call.args.len() == 1 => {
            ident(&call.args[0])
        }
        _ => None,
    }
}

/// `a` or `convert(a)`.
fn passed_through(expr: &Expr) -> bool {
    passed(expr).is_some()
}

/// `self.<provider>.<function>(<a or convert(a)>, …)`, awaited if it waits,
/// then maybe `.map(convert)` and `.map_err(convert)`, or, of a function that
/// cannot fail, `convert(…)`: the provider it calls. A late provider is
/// `self.<provider>.get()`.
fn one_call(expr: &Expr) -> Result<String, String> {
    let mut call = expr;
    if let Expr::Call(convert) = call
        && matches!(&*convert.func, Expr::Path(_))
        && let [result] = convert.args.iter().collect::<Vec<_>>()[..]
    {
        call = result;
    }
    let mut converted = BTreeSet::new();
    while let Expr::MethodCall(map) = call {
        let method = map.method.to_string();
        if method != "map" && method != "map_err" {
            break;
        }
        if !converted.insert(method.clone()) {
            return Err(format!("`.{method}` twice"));
        }
        let [convert] = map.args.iter().collect::<Vec<_>>()[..] else {
            return Err(format!("`.{method}` takes one converter"));
        };
        if !matches!(convert, Expr::Path(_)) {
            return Err(format!("`.{method}` takes a converter by its name"));
        }
        call = &*map.receiver;
    }
    let call = match call {
        Expr::Await(awaited) => &*awaited.base,
        other => other,
    };
    let Expr::MethodCall(function) = call else {
        return Err("not a call of a provider's function".into());
    };
    for arg in &function.args {
        if !passed_through(arg) {
            return Err("an argument that is more than a parameter or a converter of one".into());
        }
    }
    let provider = match &*function.receiver {
        Expr::MethodCall(late) if late.method == "get" && late.args.is_empty() => &*late.receiver,
        other => other,
    };
    let Expr::Field(provider) = provider else {
        return Err("not called on a provider".into());
    };
    if ident(&provider.base).as_deref() != Some("self") {
        return Err("not called on a provider of `self`".into());
    }
    match &provider.member {
        syn::Member::Named(name) => Ok(name.to_string()),
        syn::Member::Unnamed(_) => Err("a provider without a name".into()),
    }
}

/// The names of a struct pattern's or literal's fields.
fn names<'a>(fields: impl Iterator<Item = &'a syn::Member>) -> BTreeSet<String> {
    fields
        .map(|member| match member {
            syn::Member::Named(name) => name.to_string(),
            syn::Member::Unnamed(index) => index.index.to_string(),
        })
        .collect()
}

fn last_segment(path: &syn::Path) -> String {
    path.segments.last().unwrap().ident.to_string()
}

/// A value made of the bindings only: `T { a, b: convert(c) }`, `T::V(a)`,
/// `T::V(convert(a))` or `T::V`, with the names of `pattern`'s.
fn same_shape(pattern: &Pat, value: &Expr) -> Result<(), String> {
    let value = match value {
        Expr::Block(block) if block.block.stmts.len() == 1 => match &block.block.stmts[0] {
            Stmt::Expr(expr, None) => expr,
            _ => return Err("a block that is more than a value".into()),
        },
        other => other,
    };
    match (pattern, value) {
        (Pat::Struct(pattern), Expr::Struct(value)) => {
            if pattern.rest.is_some() || value.rest.is_some() || value.dot2_token.is_some() {
                return Err("`..` leaves fields out".into());
            }
            if last_segment(&pattern.path) != last_segment(&value.path) {
                return Err(format!(
                    "`{}` becomes `{}`: a converter keeps the name",
                    last_segment(&pattern.path),
                    last_segment(&value.path)
                ));
            }
            let from = names(pattern.fields.iter().map(|f| &f.member));
            let to = names(value.fields.iter().map(|f| &f.member));
            if from != to {
                return Err(format!("fields {from:?} become {to:?}"));
            }
            for field in &value.fields {
                let to = names(std::iter::once(&field.member));
                let Some(from) = passed(&field.expr) else {
                    return Err("a field that is more than moved, or converted".into());
                };
                if !to.contains(&from) {
                    return Err(format!(
                        "`{from}` goes to the field `{}`",
                        to.first().unwrap()
                    ));
                }
            }
            Ok(())
        }
        (Pat::TupleStruct(pattern), Expr::Call(value)) => {
            let Expr::Path(path) = &*value.func else {
                return Err("a call that is not a variant".into());
            };
            if last_segment(&pattern.path) != last_segment(&path.path) {
                return Err(format!(
                    "`{}` becomes `{}`: a converter keeps the name",
                    last_segment(&pattern.path),
                    last_segment(&path.path)
                ));
            }
            if pattern.elems.len() != value.args.len() {
                return Err("a variant's values are more than moved".into());
            }
            for (from, to) in pattern.elems.iter().zip(&value.args) {
                let Pat::Ident(from) = from else {
                    return Err("a variant's value that is not bound".into());
                };
                if passed(to).as_deref() != Some(&from.ident.to_string()) {
                    return Err("a variant's values are more than moved, in order".into());
                }
            }
            Ok(())
        }
        (Pat::Ident(pattern), Expr::Path(value)) if pattern.ident == last_segment(&value.path) => {
            Ok(())
        }
        (Pat::Tuple(pattern), Expr::Tuple(value)) => {
            if pattern.elems.len() != value.elems.len() {
                return Err("a tuple's values are more than moved".into());
            }
            for (from, to) in pattern.elems.iter().zip(&value.elems) {
                let Pat::Ident(from) = from else {
                    return Err("a tuple's value that is not bound".into());
                };
                if passed(to).as_deref() != Some(&from.ident.to_string()) {
                    return Err("a tuple's values are more than moved, in order".into());
                }
            }
            Ok(())
        }
        (Pat::Path(pattern), Expr::Path(value)) => {
            if last_segment(&pattern.path) != last_segment(&value.path) {
                return Err(format!(
                    "`{}` becomes `{}`: a converter keeps the name",
                    last_segment(&pattern.path),
                    last_segment(&value.path)
                ));
            }
            Ok(())
        }
        _ => Err("not a field-for-field or variant-for-variant conversion".into()),
    }
}

/// A converter: `fn f(T { a, b }: T) -> U { U { a, b: g(b) } }`, the same of a
/// tuple struct (`T(a)`) or a tuple (`(a, b)`), a `match` of its parameter
/// variant for variant, `x.map(f)` of an option,
/// `xs.into_iter().map(f).collect()`, or `Box::new(f(*x))` of a box.
fn converter(f: &syn::ItemFn) -> Result<(), String> {
    let [FnArg::Typed(param)] = f.sig.inputs.iter().collect::<Vec<_>>()[..] else {
        return Err("a converter takes one value".into());
    };
    if matches!(f.sig.output, ReturnType::Default) || f.sig.asyncness.is_some() {
        return Err("a converter returns a value, and does not wait".into());
    }
    let [Stmt::Expr(body, None)] = &f.block.stmts[..] else {
        return Err("a converter is one expression".into());
    };
    match (&*param.pat, body) {
        (Pat::Struct(_), Expr::Struct(_))
        | (Pat::TupleStruct(_), Expr::Call(_))
        | (Pat::Tuple(_), Expr::Tuple(_)) => same_shape(&param.pat, body),
        (Pat::Ident(param), Expr::Match(m)) => {
            if ident(&m.expr).as_deref() != Some(&param.ident.to_string()) {
                return Err("a `match` of something other than the parameter".into());
            }
            for arm in &m.arms {
                if matches!(arm.pat, Pat::Guard(_)) {
                    return Err("a `match` arm with a condition".into());
                }
                same_shape(&arm.pat, &arm.body)?;
            }
            Ok(())
        }
        (Pat::Ident(param), Expr::MethodCall(map)) if map.method == "map" => {
            let ok = map.args.len() == 1
                && matches!(map.args[0], Expr::Path(_))
                && ident(&map.receiver).as_deref() == Some(&param.ident.to_string());
            if ok {
                Ok(())
            } else {
                Err("not `x.map(f)`".into())
            }
        }
        (Pat::Ident(param), Expr::MethodCall(collect))
            if collect.method == "collect" && collect.args.is_empty() =>
        {
            let Expr::MethodCall(map) = &*collect.receiver else {
                return Err("`collect` of something other than a `map`".into());
            };
            let Expr::MethodCall(into_iter) = &*map.receiver else {
                return Err("`map` of something other than `into_iter`".into());
            };
            let ok = map.method == "map"
                && map.args.len() == 1
                && matches!(map.args[0], Expr::Path(_))
                && into_iter.method == "into_iter"
                && into_iter.args.is_empty()
                && ident(&into_iter.receiver).as_deref() == Some(&param.ident.to_string());
            if ok {
                Ok(())
            } else {
                Err("not `xs.into_iter().map(f).collect()`".into())
            }
        }
        (Pat::Ident(param), Expr::Call(boxed)) => {
            let ok = matches!(&*boxed.func, Expr::Path(p) if p.path.segments.len() == 2
                && p.path.segments[0].ident == "Box"
                && p.path.segments[1].ident == "new")
                && matches!(&boxed.args.iter().collect::<Vec<_>>()[..], [Expr::Call(inner)]
                    if matches!(&*inner.func, Expr::Path(_))
                    && matches!(&inner.args.iter().collect::<Vec<_>>()[..], [Expr::Unary(deref)]
                        if matches!(deref.op, syn::UnOp::Deref(_))
                        && ident(&deref.expr).as_deref() == Some(&param.ident.to_string())));
            if ok {
                Ok(())
            } else {
                Err("not `Box::new(f(*x))`".into())
            }
        }
        _ => Err(
            "not a field-for-field, variant-for-variant or element-for-element conversion".into(),
        ),
    }
}

#[test]
fn converters_reject_match_guards() {
    let plain: syn::ItemFn = syn::parse_quote! {
        fn convert(value: Input) -> Output {
            match value {
                Input::Item(x) => Output::Item(x),
            }
        }
    };
    let guarded: syn::ItemFn = syn::parse_quote! {
        fn convert(value: Input) -> Output {
            match value {
                Input::Item(x) if x > 0 => Output::Item(x),
            }
        }
    };
    assert!(converter(&plain).is_ok());
    assert_eq!(
        converter(&guarded),
        Err("a `match` arm with a condition".into())
    );
}

/// The component a `<component>_ports::<Port>` path names, and the port.
fn port(path: &syn::Path) -> Option<(String, String)> {
    let segments: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
    match &segments[..] {
        [ports, port] => Some((ports.strip_suffix("_ports")?.to_string(), port.clone())),
        _ => None,
    }
}

fn bounds<'a>(bounds: impl Iterator<Item = &'a syn::TypeParamBound>) -> Vec<(String, String)> {
    bounds
        .filter_map(|bound| match bound {
            syn::TypeParamBound::Trait(t) => port(&t.path),
            _ => None,
        })
        .collect()
}

/// `if let Err(e) = <one call> { log::error!(…) }`: an item passed on, its
/// error logged.
fn passed_on(stmt: &Stmt) -> Result<(), String> {
    let Stmt::Expr(Expr::If(passing), _) = stmt else {
        return Err("a driver passes an item on by `if let Err(e) = <one call>`".into());
    };
    let Expr::Let(call) = &*passing.cond else {
        return Err("a driver passes an item on by `if let Err(e) = <one call>`".into());
    };
    if !matches!(&*call.pat, Pat::TupleStruct(p) if last_segment(&p.path) == "Err") {
        return Err("a driver passes an item on by `if let Err(e) = <one call>`".into());
    }
    one_call(&call.expr)?;
    let logged = match &passing.then_branch.stmts[..] {
        [Stmt::Macro(m)] => last_segment(&m.mac.path) == "error",
        [Stmt::Expr(Expr::Macro(m), _)] => last_segment(&m.mac.path) == "error",
        _ => false,
    };
    if !logged || passing.else_branch.is_some() {
        return Err("a driver only logs the error of an item it passes on".into());
    }
    Ok(())
}

/// A driver: `while let Some(x) = <one call> { <passed on>… }`,
/// `for x in <one call>? { <passed on>… } Ok(())`, or, at a tick of the
/// schedule, `<passed on>` alone.
fn driver(method: &syn::ImplItemFn) -> Result<(), String> {
    let (source, body) = match &method.block.stmts[..] {
        [tick @ Stmt::Expr(Expr::If(_), None)] => return passed_on(tick),
        [Stmt::Expr(Expr::While(each), None)] => {
            let Expr::Let(next) = &*each.cond else {
                return Err("a driver loops by `while let Some(x) = <one call>`".into());
            };
            if !matches!(&*next.pat, Pat::TupleStruct(p) if last_segment(&p.path) == "Some") {
                return Err("a driver loops by `while let Some(x) = <one call>`".into());
            }
            (&*next.expr, &each.body)
        }
        [
            Stmt::Expr(Expr::ForLoop(each), None),
            Stmt::Expr(done, None),
        ] => {
            let Expr::Try(source) = &*each.expr else {
                return Err("a driver loops by `for x in <one call>?`".into());
            };
            let is_ok = matches!(done, Expr::Call(ok)
                if matches!(&*ok.func, Expr::Path(p) if last_segment(&p.path) == "Ok")
                    && ok.args.len() == 1
                    && matches!(&ok.args[0], Expr::Tuple(t) if t.elems.is_empty()));
            if !is_ok {
                return Err("a driver by `for` ends with `Ok(())`".into());
            }
            (&*source.expr, &each.body)
        }
        _ => return Err("a driver is one loop over one call".into()),
    };
    one_call(source)?;
    if body.stmts.is_empty() {
        return Err("a driver passes its items on".into());
    }
    body.stmts.iter().try_for_each(passed_on)
}

#[test]
fn the_glue_decides_nothing() {
    let mut glued = 0;
    let mut problems = Vec::new();
    for file in glue_files() {
        let name = file
            .strip_prefix(workspace())
            .unwrap()
            .display()
            .to_string();
        for item in &parse(&file).items {
            match item {
                Item::Use(_) => {}
                Item::Struct(s) => {
                    for field in &s.fields {
                        let syn::Type::Path(ty) = &field.ty else {
                            problems.push(format!(
                                "{name}: `{}` holds something other than a provider",
                                s.ident
                            ));
                            continue;
                        };
                        if last_segment(&ty.path) != "Arc" {
                            problems.push(format!(
                                "{name}: `{}` holds a provider other than by `Arc`",
                                s.ident
                            ));
                        }
                    }
                }
                Item::Impl(imp) if imp.trait_.is_none() => {
                    let mut providers = Vec::new();
                    for param in imp.generics.type_params() {
                        providers.extend(bounds(param.bounds.iter()));
                    }
                    for (_, kind) in &providers {
                        if kind != "Inbound" {
                            problems.push(format!(
                                "{name}: a driver reaches a component by its `Inbound` only, not `{kind}`"
                            ));
                        }
                    }
                    for item in &imp.items {
                        let ImplItem::Fn(method) = item else {
                            problems.push(format!(
                                "{name}: a driver has something other than functions"
                            ));
                            continue;
                        };
                        glued += 1;
                        if let Err(problem) = driver(method) {
                            problems.push(format!("{name}: `{}`: {problem}", method.sig.ident));
                        }
                    }
                }
                Item::Impl(imp) => {
                    let Some((path, _)) = &imp.trait_ else {
                        unreachable!()
                    };
                    let Some((consumer, kind)) = port(path) else {
                        problems.push(format!("{name}: an `impl` of something other than a port"));
                        continue;
                    };
                    if kind != "Outbound" {
                        problems.push(format!(
                            "{name}: the glue implements an outbound port, not `{kind}`"
                        ));
                    }
                    let mut providers = BTreeSet::new();
                    for param in imp.generics.type_params() {
                        providers.extend(bounds(param.bounds.iter()));
                    }
                    if let Some(clause) = &imp.generics.where_clause {
                        for predicate in &clause.predicates {
                            if let syn::WherePredicate::Type(t) = predicate {
                                providers.extend(bounds(t.bounds.iter()));
                            }
                        }
                    }
                    for (_, kind) in &providers {
                        if kind != "Inbound" {
                            problems.push(format!(
                                "{name}: a provider is reached by its `Inbound` only, not `{kind}`"
                            ));
                        }
                    }
                    for item in &imp.items {
                        let ImplItem::Fn(method) = item else {
                            problems.push(format!(
                                "{name}: `{consumer}`'s port has something other than functions"
                            ));
                            continue;
                        };
                        glued += 1;
                        let result = match &method.block.stmts[..] {
                            [Stmt::Expr(body, None)] => one_call(body),
                            _ => Err("more than one expression".into()),
                        };
                        if let Err(problem) = result {
                            problems.push(format!("{name}: `{}`: {problem}", method.sig.ident));
                        }
                    }
                }
                Item::Fn(f) => {
                    if let Err(problem) = converter(f) {
                        problems.push(format!("{name}: `{}`: {problem}", f.sig.ident));
                    }
                }
                Item::Mod(_) => {}
                _ => problems.push(format!(
                    "{name}: something other than ports, providers and converters"
                )),
            }
        }
    }
    assert!(
        problems.is_empty(),
        "the glue decides:\n{}",
        problems.join("\n")
    );

    assert!(glued > 0, "no glue found");
}

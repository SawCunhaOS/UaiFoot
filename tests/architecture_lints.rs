//! Portoes de arquitetura que o Clippy sozinho nao cobre: grafo AD-1, APIs e
//! tipos proibidos nos crates restritos e o identificador banido (AD-11).

use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use toml::{Table, Value};

type TestResult = Result<(), Box<dyn Error>>;

/// (diretorio em `crates/`, pacote, dependencias internas permitidas).
const GRAPH: [(&str, &str, &[&str]); 8] = [
    ("rules", "uaifoot-rules", &[]),
    ("core", "uaifoot-core", &["uaifoot-rules"]),
    ("pack", "uaifoot-pack", &["uaifoot-core", "uaifoot-rules"]),
    ("save", "uaifoot-save", &["uaifoot-core"]),
    (
        "engine",
        "uaifoot-engine",
        &["uaifoot-core", "uaifoot-pack", "uaifoot-save"],
    ),
    ("cli", "uaifoot-cli", &["uaifoot-engine"]),
    ("web", "uaifoot-web", &["uaifoot-engine"]),
    ("data-builder", "data-builder", &["uaifoot-pack"]),
];

/// Crates cujos fontes e dependencias tem restricoes de determinismo.
const RESTRICTED: [&str; 4] = ["core", "pack", "save", "engine"];

const HASH_IDENTS: &[&str] = &["HashMap", "HashSet", "hashbrown", "ahash"];
const CORE_IDENTS: &[&str] = &[
    "f32",
    "f64",
    "Rc",
    "RefCell",
    "Mutex",
    "RwLock",
    "Instant",
    "SystemTime",
    "thread_rng",
    "atomic",
    "Cell",
    "OnceCell",
    "LazyCell",
    "OnceLock",
    "LazyLock",
    "thread_local",
    "seed_from_u64",
    "gen_range",
    "distr",
];
const CORE_STD_MODULES: &[&str] = &[
    "fs", "net", "time", "thread", "io", "path", "env", "process",
];

/// Requisitos que so mudam junto com o formato (AD-18).
const EXACT_PINS: [(&str, &str); 6] = [
    ("blake3", "=1.8.8"),
    ("rand_chacha", "=0.10.0"),
    ("postcard", "=1.2.0"),
    ("lz4_flex", "=0.14.0"),
    ("ron", "=0.12.3"),
    ("wasm-bindgen", "=0.2.130"),
];

/// Montado em partes para este arquivo passar na propria varredura.
const BANNED_WORD: &str = concat!("pran", "cheta");

/// Pastas, relativas a raiz, que nao fazem parte do codigo do produto.
const SKIPPED_DIRS: &[&str] = &[
    ".git",
    ".agents",
    ".claude",
    "_bmad",
    "_bmad-output",
    "Docs",
    "data/generated",
];
/// Pastas ignoradas em qualquer nivel.
const SKIPPED_ANYWHERE: &[&str] = &["target", "node_modules", ".cache", "graphify-out"];

fn root() -> PathBuf {
    // crates/<host>/ -> raiz do workspace
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    dir.ancestors().nth(2).unwrap_or(dir).to_path_buf()
}

fn manifest(path: &Path) -> Result<Table, Box<dyn Error>> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(text.parse::<Table>()?)
}

/// Nomes reais dos pacotes declarados em qualquer tabela de dependencias,
/// resolvendo `package = ".."` local ou herdado do workspace, e se vem de `path`.
fn dependencies(manifest: &Table, workspace_deps: &Table) -> BTreeSet<(String, bool)> {
    let targets = manifest
        .get("target")
        .and_then(Value::as_table)
        .into_iter()
        .flat_map(|t| t.values().filter_map(Value::as_table));
    let mut names = BTreeSet::new();
    for scope in std::iter::once(manifest).chain(targets) {
        for kind in ["dependencies", "dev-dependencies", "build-dependencies"] {
            let Some(deps) = scope.get(kind).and_then(Value::as_table) else {
                continue;
            };
            for (key, spec) in deps {
                let inherited = spec.get("workspace").and_then(Value::as_bool) == Some(true);
                let spec = if inherited {
                    workspace_deps.get(key).unwrap_or(spec)
                } else {
                    spec
                };
                let name = spec.get("package").and_then(Value::as_str).unwrap_or(key);
                names.insert((name.to_owned(), spec.get("path").is_some()));
            }
        }
    }
    names
}

/// Violacoes do manifesto de `crates/<dir>` contra o AD-1.
fn crate_violations(dir: &str, toml: &Table, workspace_deps: &Table) -> Vec<String> {
    let path = format!("crates/{dir}/Cargo.toml");
    let Some(&(_, package, allowed)) = GRAPH.iter().find(|g| g.0 == dir) else {
        return vec![format!("{path}: crate fora do AD-1")];
    };
    let in_graph = |name: &str| GRAPH.iter().any(|g| g.1 == name);
    let mut violations = Vec::new();
    let name = toml.get("package").and_then(|p| p.get("name"));
    if name.and_then(Value::as_str) != Some(package) {
        violations.push(format!("{path}: pacote deveria se chamar `{package}`"));
    }
    let lints = toml.get("lints").and_then(|l| l.get("workspace"));
    if lints.and_then(Value::as_bool) != Some(true) {
        violations.push(format!("{path}: precisa de `[lints] workspace = true`"));
    }
    let deps = dependencies(toml, workspace_deps);
    let internal: BTreeSet<&str> = deps
        .iter()
        .map(|(name, _)| name.as_str())
        .filter(|name| in_graph(name))
        .collect();
    let allowed: BTreeSet<&str> = allowed.iter().copied().collect();
    if internal != allowed {
        violations.push(format!(
            "{path}: arestas internas {internal:?}, AD-1 exige {allowed:?}"
        ));
    }
    for (dep, from_path) in &deps {
        if *from_path && !in_graph(dep) {
            violations.push(format!(
                "{path}: dependencia por `path` fora do AD-1 `{dep}`"
            ));
        }
        // `getrandom` e do host: o motor recebe a seed pronta (AD-16)
        if RESTRICTED.contains(&dir) && (HASH_IDENTS.contains(&dep.as_str()) || dep == "getrandom")
        {
            violations.push(format!("{path}: dependencia proibida `{dep}`"));
        }
    }
    violations
}

/// Identificadores, numeros e pontuacao (`::` unido), sem comentarios,
/// strings nem chars. Cada token leva sua linha.
fn tokens(source: &str) -> Vec<(usize, String)> {
    let c: Vec<char> = source.chars().collect();
    let at = |i: usize| c.get(i).copied().unwrap_or('\0');
    let word = |ch: char| ch.is_alphanumeric() || ch == '_';
    let mut out: Vec<(usize, String)> = Vec::new();
    let (mut i, mut line) = (0, 1);
    while i < c.len() {
        let start = i;
        if at(i) == '/' && at(i + 1) == '/' {
            while i < c.len() && at(i) != '\n' {
                i += 1;
            }
        } else if at(i) == '/' && at(i + 1) == '*' {
            let mut depth = 0;
            while i < c.len() {
                if at(i) == '/' && at(i + 1) == '*' {
                    depth += 1;
                    i += 2;
                } else if at(i) == '*' && at(i + 1) == '/' {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    i += 1;
                }
            }
        } else if at(i) == '"' {
            i += 1;
            while i < c.len() && at(i) != '"' {
                i += if at(i) == '\\' { 2 } else { 1 };
            }
            i += 1;
        } else if at(i) == '\'' {
            if at(i + 1) == '\\' {
                i += 3;
                while i < c.len() && at(i) != '\'' {
                    i += 1;
                }
                i += 1;
            } else if at(i + 2) == '\'' {
                i += 3;
            } else {
                i += 1; // lifetime
            }
        } else if at(i).is_ascii_digit() {
            // so um `.` isolado indica indice de tupla; `..1.5` e um float.
            let mut previous = out.iter().rev().map(|(_, t)| t.as_str());
            let after_dot = previous.next() == Some(".") && previous.next() != Some(".");
            let radix = at(i) == '0' && matches!(at(i + 1), 'x' | 'o' | 'b');
            while word(at(i)) {
                // expoente com sinal: 1e-3
                let signed_exp = !radix
                    && matches!(at(i), 'e' | 'E')
                    && matches!(at(i + 1), '+' | '-')
                    && at(i + 2).is_ascii_digit();
                i += if signed_exp { 2 } else { 1 };
            }
            // `1.5` e `1.` sao floats; `1..2`, `1.max(2)` e `x.0.1` nao.
            let next = at(i + 1);
            if !after_dot
                && !radix
                && at(i) == '.'
                && next != '.'
                && !(word(next) && !next.is_ascii_digit())
            {
                i += 1;
                while word(at(i)) || (matches!(at(i), '+' | '-') && matches!(at(i - 1), 'e' | 'E'))
                {
                    i += 1;
                }
            }
            out.push((line, c[start..i].iter().collect()));
        } else if word(at(i)) {
            while word(at(i)) {
                i += 1;
            }
            let ident: String = c[start..i].iter().collect();
            // string crua: r"..", r#".."#, br"..", cr".."
            let mut hashes = 0;
            while at(i + hashes) == '#' {
                hashes += 1;
            }
            if matches!(ident.as_str(), "r" | "br" | "cr") && at(i + hashes) == '"' {
                i += hashes + 1;
                while i < c.len() && !(at(i) == '"' && (1..=hashes).all(|k| at(i + k) == '#')) {
                    i += 1;
                }
                i += hashes + 1;
            } else {
                out.push((line, ident));
            }
        } else if at(i) == ':' && at(i + 1) == ':' {
            out.push((line, "::".to_owned()));
            i += 2;
        } else {
            if !at(i).is_whitespace() {
                out.push((line, at(i).to_string()));
            }
            i += 1;
        }
        let end = i.min(c.len());
        line += c[start..end].iter().filter(|&&ch| ch == '\n').count();
    }
    out
}

fn is_float(token: &str) -> bool {
    if !token.starts_with(|c: char| c.is_ascii_digit())
        || ["0x", "0o", "0b"].iter().any(|p| token.starts_with(p))
    {
        return false;
    }
    // `1usize` tem um `e` que nao e expoente: so conta `e` logo apos os digitos.
    let rest = token.trim_start_matches(|c: char| c.is_ascii_digit() || c == '_');
    rest.starts_with(['.', 'e', 'E']) || rest == "f32" || rest == "f64"
}

/// Violacoes de um fonte de crate restrito, como `linha: regra`.
fn source_violations(source: &str, is_core: bool) -> Vec<String> {
    let tokens = tokens(source);
    let text = |i: usize| tokens.get(i).map_or("", |(_, t)| t.as_str());
    let mut found = Vec::new();
    for (i, (line, token)) in tokens.iter().enumerate() {
        let token = token.as_str();
        let mut report = |rule: String| found.push(format!("{line}: {rule}"));
        if HASH_IDENTS.contains(&token) {
            report(format!("colecao com hash proibida `{token}`"));
        }
        if !is_core {
            continue;
        }
        if CORE_IDENTS.contains(&token) {
            report(format!("tipo ou API proibida no core `{token}`"));
        }
        if is_float(token) {
            report(format!("literal float proibido no core `{token}`"));
        }
        if token == "rand" && text(i + 1) == "::" && matches!(text(i + 2), "rng" | "random") {
            report("RNG global proibido no core".to_owned());
        }
        if token != "std" {
            continue;
        }
        // `use std as s;` / `extern crate std as s;` esconderiam os caminhos.
        if text(i + 1) == "as" {
            report("alias de `std` proibido no core".to_owned());
        }
        if text(i + 1) != "::" {
            continue;
        }
        // Primeiro segmento de cada item: `std::x` ou `std::{x, y::{..}}`.
        let mut segments = Vec::new();
        if text(i + 2) == "{" {
            let mut depth = 0;
            for j in i + 2..tokens.len() {
                if depth == 1 && matches!(text(j - 1), "{" | ",") {
                    segments.push(text(j));
                }
                match text(j) {
                    "{" => depth += 1,
                    "}" => depth -= 1,
                    _ => {}
                }
                if depth == 0 {
                    break;
                }
            }
        } else {
            segments.push(text(i + 2));
        }
        for segment in segments {
            if CORE_STD_MODULES.contains(&segment) || matches!(segment, "*" | "self") {
                report(format!("`std::{segment}` proibido no core"));
            }
        }
    }
    found
}

/// Regras aplicadas a um fonte de `crates/<dir>`: fora do core so valem as
/// colecoes (`engine::view` pode usar float).
fn crate_source_violations(dir: &str, source: &str) -> Vec<String> {
    source_violations(source, dir == "core")
}

/// Atributos serde que o `postcard` nao suporta ou que mudam o layout conforme
/// o valor (AD-9).
const SERDE_BANNED: [&str; 6] = [
    "tag",
    "untagged",
    "flatten",
    "skip_serializing_if",
    "skip_serializing",
    "skip_deserializing",
];

/// Os atributos proibidos dentro de qualquer `serde(..)`, como `linha: regra`.
fn serde_violations(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut depth = 0;
    let mut previous = String::new();
    for (line, token) in tokens(source) {
        match token.as_str() {
            "(" if depth > 0 || previous == "serde" => depth += 1,
            ")" if depth > 0 => depth -= 1,
            t if depth > 0 && SERDE_BANNED.contains(&t) => {
                found.push(format!("{line}: atributo serde proibido `{t}`"));
            }
            _ => {}
        }
        previous = token;
    }
    found
}

/// Violacoes do termo banido no nome (relativo a raiz) e no conteudo.
fn banned_violations(relative: &str, content: &[u8]) -> Vec<String> {
    let mut found = Vec::new();
    if relative.to_lowercase().contains(BANNED_WORD) {
        found.push(format!("{relative}: nome de arquivo banido (AD-11)"));
    }
    for (n, line) in String::from_utf8_lossy(content).lines().enumerate() {
        if line.to_lowercase().contains(BANNED_WORD) {
            found.push(format!("{relative}:{}: termo banido (AD-11)", n + 1));
        }
    }
    found
}

/// Todos os arquivos abaixo de `dir`, em ordem, sem as pastas ignoradas.
fn files(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    let mut entries = fs::read_dir(dir)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            let skipped = SKIPPED_ANYWHERE.iter().any(|d| entry.file_name() == *d)
                || SKIPPED_DIRS
                    .iter()
                    .any(|d| path.strip_prefix(root).is_ok_and(|p| p == Path::new(d)));
            if !skipped {
                files(root, &path, out)?;
            }
        } else {
            out.push(path);
        }
    }
    Ok(())
}

#[test]
fn dependency_graph_is_exactly_ad1() -> TestResult {
    let root = root();
    let workspace = manifest(&root.join("Cargo.toml"))?;
    let section = workspace.get("workspace").ok_or("sem [workspace]")?;
    let members: BTreeSet<&str> = section
        .get("members")
        .and_then(Value::as_array)
        .ok_or("sem workspace.members")?
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let expected: Vec<String> = GRAPH.iter().map(|g| format!("crates/{}", g.0)).collect();
    assert_eq!(
        members,
        expected.iter().map(String::as_str).collect(),
        "Cargo.toml: membros do workspace fora do AD-1"
    );
    assert!(
        !workspace.contains_key("package"),
        "Cargo.toml: a raiz nao pode ser um nono crate"
    );

    let empty = Table::new();
    let workspace_deps = section
        .get("dependencies")
        .and_then(Value::as_table)
        .unwrap_or(&empty);
    let mut violations = Vec::new();
    for (dir, ..) in GRAPH {
        let toml = manifest(&root.join(format!("crates/{dir}/Cargo.toml")))?;
        violations.extend(crate_violations(dir, &toml, workspace_deps));
    }
    assert!(violations.is_empty(), "\n{}", violations.join("\n"));
    Ok(())
}

#[test]
fn restricted_crates_use_only_deterministic_apis() -> TestResult {
    let root = root();
    let mut violations = Vec::new();
    for dir in RESTRICTED {
        let mut sources = Vec::new();
        files(&root, &root.join("crates").join(dir), &mut sources)?;
        sources.retain(|p| p.extension().is_some_and(|e| e == "rs"));
        assert!(!sources.is_empty(), "crates/{dir}: nenhum fonte varrido");
        for path in sources {
            for v in crate_source_violations(dir, &fs::read_to_string(&path)?) {
                violations.push(format!("{}:{v}", path.display()));
            }
        }
    }
    assert!(violations.is_empty(), "\n{}", violations.join("\n"));
    Ok(())
}

/// Todo tipo do `SimState` vem destes crates.
#[test]
fn sim_state_types_keep_a_fixed_serde_layout() -> TestResult {
    let root = root();
    let mut violations = Vec::new();
    for dir in ["rules", "core", "save"] {
        let mut sources = Vec::new();
        files(&root, &root.join("crates").join(dir), &mut sources)?;
        sources.retain(|p| p.extension().is_some_and(|e| e == "rs"));
        assert!(!sources.is_empty(), "crates/{dir}: nenhum fonte varrido");
        for path in sources {
            for v in serde_violations(&fs::read_to_string(&path)?) {
                violations.push(format!("{}:{v}", path.display()));
            }
        }
    }
    assert!(violations.is_empty(), "\n{}", violations.join("\n"));
    Ok(())
}

#[test]
fn serde_gate_catches_violations() {
    for bad in [
        "#[serde(tag = \"t\")] enum A {}",
        "#[serde(untagged)] enum A {}",
        "struct A { #[serde(default, flatten)] b: B }",
        "struct A { #[serde(skip_serializing_if = \"Option::is_none\")] b: B }",
        "struct A { #[serde(skip_serializing)] b: B }",
        "struct A { #[serde(default, skip_deserializing)] b: B }",
        "#[cfg_attr(test, serde(rename(serialize = \"x\"), untagged))] enum A {}",
    ] {
        assert!(!serde_violations(bad).is_empty(), "escapou: {bad}");
    }
    let good = "#[serde(rename = \"tag\")] struct A; fn f(tag: u8) { g(tag, flatten) }";
    assert_eq!(serde_violations(good), Vec::<String>::new());
}

#[test]
fn banned_word_is_absent() -> TestResult {
    let root = root();
    let mut all = Vec::new();
    files(&root, &root, &mut all)?;
    let mut violations = Vec::new();
    for path in all {
        let relative = path.strip_prefix(&root)?.to_string_lossy();
        violations.extend(banned_violations(&relative, &fs::read(&path)?));
    }
    assert!(violations.is_empty(), "\n{}", violations.join("\n"));
    Ok(())
}

#[test]
fn scanner_catches_violations() {
    for bad in [
        "use std::fs;",
        "use std::{collections::BTreeMap, thread};",
        "use std::{self as s};",
        "use std as s;",
        "use std::*;",
        "fn f() { ::std::net::TcpStream::connect(a); }",
        "struct A(f64);",
        "const X: u8 = (1.5) as u8;",
        "const X: u8 = 1. as u8;",
        "const X: u8 = 1e-3 as u8;",
        "const X: u8 = 2E5 as u8;",
        "use std::rc::Rc;",
        "fn f() { rand::rng(); }",
        "use std::collections::HashMap;",
        "fn f() { g(..1.5); }",
        "fn f() { g(a..2.5); }",
        "use std::io;",
        "use std::path::Path;",
        "fn f(p: &str) -> bool { std::path::Path::new(p).exists() }",
        "fn f() { std::env::var(k); }",
        "fn f() { std::process::id(); }",
        "use std::sync::atomic::AtomicU32;",
        "use core::sync::{Arc, atomic};",
        "use core::cell::Cell;",
        "use std::cell::OnceCell;",
        "use std::cell::LazyCell;",
        "use std::sync::OnceLock;",
        "use std::sync::LazyLock;",
        "thread_local!(static X: u8 = 0);",
        "fn f() { ChaCha8Rng::seed_from_u64(1); }",
        "fn f(r: &mut R) { r.gen_range(0..2); }",
        "use rand::distr::Uniform;",
        "use rand::{Rng, distr};",
        "// ok\n/* ok */ let s = \"x\"; use ahash::AHashMap;",
    ] {
        assert!(!source_violations(bad, true).is_empty(), "escapou: {bad}");
    }
    for good in [
        "// use std::fs; f64 1.5 HashMap",
        "/* /* HashMap */ f32 */",
        r####"const S: &str = r#"std::fs " HashMap"#; const C: char = '"';"####,
        "fn f<'a>(x: &'a str) -> char { '\\'' }",
        "fn f(x: ((u8, (u8, u8)),)) { x.0.1.0; for _ in 0..10 { 1.max(2); } }",
        "const X: usize = 1usize + 0x1E + 0b1 + 10_000i32 as usize;",
        "use std::{collections::{BTreeMap, BTreeSet}, fmt};",
    ] {
        assert_eq!(
            source_violations(good, true),
            Vec::<String>::new(),
            "falso positivo: {good}"
        );
    }
    let found = source_violations("\n\nuse std::collections::HashSet;", false);
    assert_eq!(found, ["3: colecao com hash proibida `HashSet`"]);
    assert!(source_violations("fn f() -> f64 { 1.5 }", false).is_empty());
}

#[test]
fn graph_gate_catches_violations() -> TestResult {
    let workspace: Table = r#"
        renamed = { package = "uaifoot-save", version = "1" }
        shared = { path = "crates/extra" }
    "#
    .parse()?;
    let base = r#"
        [package]
        name = "uaifoot-core"
        [lints]
        workspace = true
        [dependencies]
        uaifoot-rules = { path = "../rules" }
        serde = "1"
    "#;
    let check = |extra: &str| -> Result<Vec<String>, toml::de::Error> {
        let toml = format!("{base}\n{extra}").parse()?;
        Ok(crate_violations("core", &toml, &workspace))
    };
    assert_eq!(check("")?, Vec::<String>::new());
    for (extra, dep) in [
        (
            r#"x = { package = "uaifoot-save", version = "1" }"#,
            "uaifoot-save",
        ),
        ("renamed.workspace = true", "uaifoot-save"),
        (
            "[target.'cfg(unix)'.dependencies]\nuaifoot-save = \"1\"",
            "uaifoot-save",
        ),
        ("[dev-dependencies]\nuaifoot-save = \"1\"", "uaifoot-save"),
        ("[build-dependencies]\nuaifoot-save = \"1\"", "uaifoot-save"),
        (r#"extra = { path = "../extra" }"#, "extra"),
        (r#"getrandom = "0.4""#, "getrandom"),
        ("shared.workspace = true", "shared"),
        (
            "[target.'cfg(unix)'.dependencies]\nextra = { path = \"../extra\" }",
            "extra",
        ),
    ] {
        let found = check(extra)?;
        assert!(found.iter().any(|v| v.contains(dep)), "escapou: {extra}");
    }
    Ok(())
}

#[test]
fn banned_word_gate_catches_violations() {
    let mixed = concat!("ok\nstruct Pran", "CHETA;");
    assert_eq!(
        banned_violations("src/a.rs", mixed.as_bytes()),
        ["src/a.rs:2: termo banido (AD-11)"]
    );
    let name = concat!("docs/Pran", "cheta.md");
    assert_eq!(banned_violations(name, b"ok").len(), 1);
    assert!(banned_violations("src/a.rs", b"prancha").is_empty());
}

#[test]
fn only_core_gets_core_rules() {
    let source = "fn f() -> f64 { 1.5 }";
    assert!(!crate_source_violations("core", source).is_empty());
    for dir in ["pack", "save", "engine"] {
        assert!(crate_source_violations(dir, source).is_empty(), "{dir}");
    }
}

#[test]
fn format_dependencies_stay_exactly_pinned() -> TestResult {
    let workspace = manifest(&root().join("Cargo.toml"))?;
    for (name, requirement) in EXACT_PINS {
        let spec = workspace
            .get("workspace")
            .and_then(|w| w.get("dependencies"))
            .and_then(|d| d.get(name));
        let version = spec.and_then(|s| s.get("version").unwrap_or(s).as_str());
        assert_eq!(version, Some(requirement), "Cargo.toml: pin de `{name}`");
    }
    Ok(())
}

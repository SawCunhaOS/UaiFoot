//! Catálogo de textos (story 21.4, FR-48, NFR-7). O português do Brasil é o
//! idioma padrão e a própria chave: `tr!("Elenco")` devolve "Elenco" em pt-BR
//! e a tradução da linha `Elenco` do catálogo nos outros idiomas.
//!
//! O catálogo são os `.tsv` de `game/i18n/`, embutidos no binário (funciona no
//! wasm): uma linha por texto, `pt-BR<TAB>en<TAB>es`, `\n` e `\t` escapados.
//! Linhas vazias e as que começam com `#` são ignoradas. Os `{}` são trocados,
//! em ordem, pelos argumentos de `trf!`. Um mesmo texto em pt-BR com sentidos
//! diferentes leva um contexto depois de `§` (`"Técnico§treino"`), que o
//! pt-BR não mostra.
//!
//! O teste `chaves_do_codigo_existem_em_todos_os_idiomas` falha se uma chave
//! usada no código faltar no catálogo, se uma linha não tiver os três idiomas
//! ou se sobrar linha que o código não usa.

use std::collections::BTreeMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

/// Os arquivos do catálogo, por grupo de telas.
const FILES: &[&str] = &[
    include_str!("../i18n/configuracoes.tsv"),
    include_str!("../i18n/comum.tsv"),
    include_str!("../i18n/telas.tsv"),
    include_str!("../i18n/lineup.tsv"),
    include_str!("../i18n/browse.tsv"),
    include_str!("../i18n/gestao.tsv"),
    include_str!("../i18n/mercado.tsv"),
    include_str!("../i18n/editor.tsv"),
    include_str!("../i18n/erros.tsv"),
    include_str!("../i18n/temporada.tsv"),
    include_str!("../i18n/um.tsv"),
    include_str!("../i18n/fu3.tsv"),
    include_str!("../i18n/fu2.tsv"),
    include_str!("../i18n/achados14a.tsv"),
    include_str!("../i18n/b14.tsv"),
    include_str!("../i18n/fe.tsv"),
    include_str!("../i18n/ab.tsv"),
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    Pt,
    En,
    Es,
}

impl Lang {
    pub const ALL: [Lang; 3] = [Lang::Pt, Lang::En, Lang::Es];

    /// Código gravado em `prefs.txt`.
    pub fn code(self) -> &'static str {
        match self {
            Lang::Pt => "pt-BR",
            Lang::En => "en",
            Lang::Es => "es",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.code() == code)
    }

    /// O nome do idioma nele mesmo (não se traduz).
    pub fn name(self) -> &'static str {
        match self {
            Lang::Pt => "Português (Brasil)",
            Lang::En => "English",
            Lang::Es => "Español",
        }
    }
}

#[cfg(not(test))]
static LANG: AtomicU8 = AtomicU8::new(0);

// nos testes o idioma e de cada thread: uma jornada em ingles nao muda o
// texto que as outras (em pt-BR) conferem
#[cfg(test)]
thread_local! {
    static LANG: AtomicU8 = const { AtomicU8::new(0) };
}

#[cfg(not(test))]
fn with_lang<R>(f: impl FnOnce(&AtomicU8) -> R) -> R {
    f(&LANG)
}

#[cfg(test)]
fn with_lang<R>(f: impl FnOnce(&AtomicU8) -> R) -> R {
    LANG.with(f)
}

pub fn set_lang(l: Lang) {
    with_lang(|x| x.store(l as u8, Ordering::Relaxed));
}

pub fn lang() -> Lang {
    match with_lang(|x| x.load(Ordering::Relaxed)) {
        1 => Lang::En,
        2 => Lang::Es,
        _ => Lang::Pt,
    }
}

fn unescape(s: &str) -> String {
    s.replace("\\n", "\n").replace("\\t", "\t")
}

/// Linhas do catálogo: `(pt, [en, es])`, na ordem dos arquivos.
fn rows() -> impl Iterator<Item = (String, Vec<String>)> {
    FILES
        .iter()
        .flat_map(|f| f.lines())
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| {
            let mut it = l.split('\t').map(unescape);
            let key = it.next().unwrap_or_default();
            (key, it.collect())
        })
}

fn catalog() -> &'static BTreeMap<String, Vec<String>> {
    static C: OnceLock<BTreeMap<String, Vec<String>>> = OnceLock::new();
    C.get_or_init(|| rows().collect())
}

/// O texto `key` (em pt-BR) no idioma atual; sem tradução, o próprio pt-BR.
pub fn t(key: &'static str) -> &'static str {
    t_in(lang(), key)
}

/// [`t`] para um texto que só existe em tempo de execução, como a posição
/// (`ZAG`, `LD`...) que vem pronta do motor; fora do catálogo, ele mesmo.
pub fn td(key: &str) -> &str {
    t_in(lang(), key)
}

fn t_in(l: Lang, key: &str) -> &str {
    let i = match l {
        Lang::Pt => return key.split_once('§').map_or(key, |(pt, _)| pt),
        Lang::En => 0,
        Lang::Es => 1,
    };
    catalog()
        .get(key)
        .and_then(|v| v.get(i))
        .map_or(key, String::as_str)
}

/// `t(key)` com cada `{}` trocado, em ordem, por um argumento.
pub fn tf(key: &'static str, args: &[&dyn std::fmt::Display]) -> String {
    fill(t(key), args)
}

fn fill(text: &str, args: &[&dyn std::fmt::Display]) -> String {
    let mut out = String::new();
    let mut args = args.iter();
    let mut parts = text.split("{}");
    if let Some(first) = parts.next() {
        out.push_str(first);
    }
    for part in parts {
        if let Some(a) = args.next() {
            out.push_str(&a.to_string());
        }
        out.push_str(part);
    }
    out
}

/// A preposição que vai antes do nome de uma competição em [`comp`].
#[derive(Clone, Copy, Debug)]
pub enum Prep {
    /// Só o artigo: "terminou **o** Campeonato…".
    Art,
    /// "de" + artigo: "Artilheiro **do** Campeonato…".
    De,
    /// "em" + artigo: "7º **no** Campeonato…".
    Em,
}

/// O nome da competição com o artigo certo no idioma atual (frente PQ): "do
/// Campeonato Maranhense", "da Copa do Brasil", "nas Eliminatórias"; em inglês
/// só o nome (o texto do catálogo já traz o "of"/"in").
///
/// O pack não guarda o gênero do nome, então ele sai da primeira palavra:
/// masculino nas palavras da lista e nas que terminam em "o" ou "ão" (menos
/// "ção"), plural nas da lista; o resto é feminino, como "a Premier League" ou
/// "a Serie A" (a "liga" subentendida).
pub fn comp(prep: Prep, nome: &str) -> String {
    let w = nome
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_lowercase();
    let plural = [
        "eliminatórias",
        "ilhas",
        "olimpíadas",
        "jogos",
        "emirados",
        "estados",
        "países",
    ]
    .contains(&w.as_str());
    let masc = if plural {
        ["jogos", "emirados", "estados", "países"].contains(&w.as_str())
    } else {
        [
            "torneio",
            "troféu",
            "mundial",
            "estadual",
            "championship",
            "brasileirão",
        ]
        .contains(&w.as_str())
            || ((w.ends_with('o') || w.ends_with("ão")) && !w.ends_with("ção"))
    };
    // indice: masculino singular, feminino singular, masculino plural, feminino plural
    let i = usize::from(!masc) + 2 * usize::from(plural);
    let art = match (lang(), prep) {
        (Lang::En, _) => return nome.to_owned(),
        (Lang::Pt, Prep::Art) => ["o", "a", "os", "as"][i],
        (Lang::Pt, Prep::De) => ["do", "da", "dos", "das"][i],
        (Lang::Pt, Prep::Em) => ["no", "na", "nos", "nas"][i],
        (Lang::Es, Prep::Art) => ["el", "la", "los", "las"][i],
        (Lang::Es, Prep::De) => ["del", "de la", "de los", "de las"][i],
        (Lang::Es, Prep::Em) => ["en el", "en la", "en los", "en las"][i],
    };
    format!("{art} {nome}")
}

/// Texto do catálogo no idioma atual: `tr!("Elenco")`.
macro_rules! tr {
    ($k:literal) => {
        $crate::i18n::t($k)
    };
}

/// Texto do catálogo com argumentos: `trf!("{} jogos", n)`.
macro_rules! trf {
    ($k:literal $(, $a:expr)* $(,)?) => {
        $crate::i18n::tf($k, &[$(&$a as &dyn ::std::fmt::Display),*])
    };
}

/// Marca uma chave do catálogo num `const` (onde `tr!` não roda); traduza no
/// uso com [`t`].
macro_rules! k {
    ($k:literal) => {
        $k
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    /// O conteúdo de cada literal `"..."` logo após `marker` em `src`.
    fn keys_after(src: &str, marker: &str, out: &mut Vec<String>) {
        for (i, _) in src.match_indices(marker) {
            let rest = &src[i + marker.len()..];
            let Some(rest) = rest.trim_start().strip_prefix('"') else {
                continue;
            };
            let mut key = String::new();
            let mut chars = rest.chars();
            while let Some(c) = chars.next() {
                match c {
                    '"' => break,
                    '\\' => match chars.next() {
                        Some('n') => key.push('\n'),
                        Some('t') => key.push('\t'),
                        Some('\n') => {
                            // continuação de linha: pula o recuo
                            let tail: String = chars.clone().collect();
                            let skip = tail.len() - tail.trim_start().len();
                            for _ in 0..tail[..skip].chars().count() {
                                chars.next();
                            }
                        }
                        Some(o) => key.push(o),
                        None => {}
                    },
                    o => key.push(o),
                }
            }
            out.push(key);
        }
    }

    fn sources(dir: &std::path::Path, out: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                sources(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") && !p.ends_with("i18n.rs") {
                // no Windows o checkout vem em CRLF: a continuacao de linha
                // ("\\" + quebra) leria o `\r` como parte da chave
                out.push(std::fs::read_to_string(&p).unwrap().replace("\r\n", "\n"));
            }
        }
    }

    #[test]
    fn chaves_do_codigo_existem_em_todos_os_idiomas() {
        let mut seen = BTreeMap::new();
        for (key, tr) in rows() {
            assert_eq!(tr.len(), 2, "linha sem en e es: {key:?}");
            assert!(tr.iter().all(|t| !t.is_empty()), "tradução vazia: {key:?}");
            let holes = key.matches("{}").count();
            for t in &tr {
                assert_eq!(
                    t.matches("{}").count(),
                    holes,
                    "{{}} diferente: {key:?} -> {t:?}"
                );
            }
            assert!(
                seen.insert(key.clone(), ()).is_none(),
                "chave repetida: {key:?}"
            );
        }
        let mut src = Vec::new();
        sources(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut src,
        );
        let mut used = Vec::new();
        for s in &src {
            for m in ["tr!(", "trf!(", "k!("] {
                keys_after(s, m, &mut used);
            }
        }
        let missing: Vec<_> = used.iter().filter(|k| !seen.contains_key(*k)).collect();
        assert!(missing.is_empty(), "chaves fora do catálogo: {missing:#?}");
        let unused: Vec<_> = seen.keys().filter(|k| !used.contains(k)).collect();
        assert!(unused.is_empty(), "linhas do catálogo sem uso: {unused:#?}");
    }

    #[test]
    fn artigo_da_competicao_segue_o_genero_do_nome() {
        let casos = [
            (
                Lang::Pt,
                Prep::Em,
                "Campeonato Maranhense",
                "no Campeonato Maranhense",
            ),
            (
                Lang::Pt,
                Prep::De,
                "Campeonato Maranhense",
                "do Campeonato Maranhense",
            ),
            (Lang::Pt, Prep::De, "Copa do Brasil", "da Copa do Brasil"),
            (
                Lang::Pt,
                Prep::Art,
                "Brasileiro Série A",
                "o Brasileiro Série A",
            ),
            (
                Lang::Pt,
                Prep::Em,
                "Eliminatórias Sul-Americanas",
                "nas Eliminatórias Sul-Americanas",
            ),
            (Lang::Pt, Prep::De, "Premier League", "da Premier League"),
            (Lang::Pt, Prep::De, "Seleção X", "da Seleção X"),
            (
                Lang::Es,
                Prep::De,
                "Campeonato Maranhense",
                "del Campeonato Maranhense",
            ),
            (Lang::Es, Prep::Em, "Copa do Brasil", "en la Copa do Brasil"),
            (Lang::En, Prep::De, "Copa do Brasil", "Copa do Brasil"),
        ];
        for (l, p, nome, esperado) in casos {
            set_lang(l);
            assert_eq!(comp(p, nome), esperado, "{l:?} {p:?}");
        }
        set_lang(Lang::Pt);
        assert_eq!(
            tf(
                "{} {}§colocação na competição",
                &[&"7º", &comp(Prep::Em, "Campeonato Maranhense")]
            ),
            "7º no Campeonato Maranhense"
        );
    }

    #[test]
    fn troca_de_idioma_e_argumentos() {
        assert_eq!(fill("{} de {}", &[&3, &"x"]), "3 de x");
        assert_eq!(t_in(Lang::En, "Configurações"), "Settings");
        assert_eq!(t_in(Lang::Es, "Configurações"), "Ajustes");
        assert_eq!(t_in(Lang::Pt, "Configurações"), "Configurações");
        assert_eq!(t_in(Lang::Pt, "a§contexto"), "a");
        assert_eq!(Lang::from_code("es"), Some(Lang::Es));
    }
}

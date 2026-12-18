//! Nomes verossimeis para os jogadores gerados (os que completam as cotas do
//! elenco): prenome + sobrenome sorteados das listas de `data/nomes/`, pela
//! nacionalidade do jogador. Fonte e licenca das listas em
//! `Docs/dados-reais.md` ("Nomes dos gerados").
//!
//! Regras: o sorteio e deterministico (semente do clube e do indice), o nome
//! nao repete dentro do clube e nunca coincide com o de um jogador real do
//! pack (comparacao sem caixa).

use std::collections::BTreeSet;
use std::sync::LazyLock;

use uaifoot_pack::rules::Confederation;

/// Fracao, em por mil, dos brasileiros gerados que saem com apelido de uma
/// palavra ("Juninho"). Calibracao propria: o pedido foi "uma fracao pequena";
/// nos elencos reais do Brasil a fracao de apelidos e maior, mas o gerado
/// com nome completo le melhor nas listas.
const APELIDO_POR_MIL: u64 = 60;

/// Tentativas de sorteio antes de cair no nome com dois sobrenomes.
const TENTATIVAS: u64 = 64;

/// Listas de um pais (ou de uma regiao, no fallback).
struct Lista {
    prenomes: Vec<&'static str>,
    sobrenomes: Vec<&'static str>,
    apelidos: Vec<&'static str>,
}

impl Lista {
    /// Le o `.txt`: `[prenomes]`, `[sobrenomes]` e `[apelidos]` abrem as
    /// secoes, `#` comeca comentario. Ordena e tira repetidos, para o
    /// sorteio nao depender da ordem do arquivo.
    fn ler(texto: &'static str) -> Self {
        let mut secoes: [BTreeSet<&'static str>; 3] = Default::default();
        let mut atual = None;
        for linha in texto.lines().map(str::trim) {
            match linha {
                "" => {}
                l if l.starts_with('#') => {}
                "[prenomes]" => atual = Some(0),
                "[sobrenomes]" => atual = Some(1),
                "[apelidos]" => atual = Some(2),
                l => {
                    if let Some(i) = atual {
                        secoes[i].insert(l);
                    }
                }
            }
        }
        let [p, s, a] = secoes.map(|s| s.into_iter().collect::<Vec<_>>());
        Self {
            prenomes: p,
            sobrenomes: s,
            apelidos: a,
        }
    }
}

/// As listas versionadas, por sigla do Brasfoot (minuscula) ou regiao.
static LISTAS: LazyLock<Vec<(&'static str, Lista)>> = LazyLock::new(|| {
    [
        ("bra", include_str!("../../../data/nomes/bra.txt")),
        ("arg", include_str!("../../../data/nomes/arg.txt")),
        ("col", include_str!("../../../data/nomes/col.txt")),
        ("ing", include_str!("../../../data/nomes/ing.txt")),
        ("esp", include_str!("../../../data/nomes/esp.txt")),
        ("ale", include_str!("../../../data/nomes/ale.txt")),
        ("ita", include_str!("../../../data/nomes/ita.txt")),
        ("fra", include_str!("../../../data/nomes/fra.txt")),
        ("por", include_str!("../../../data/nomes/por.txt")),
        ("hol", include_str!("../../../data/nomes/hol.txt")),
        ("africa", include_str!("../../../data/nomes/africa.txt")),
    ]
    .into_iter()
    .map(|(k, t)| (k, Lista::ler(t)))
    .collect()
});

/// Paises sem lista propria que falam a lingua de uma das listas.
const VIZINHOS: [(&str, &str); 7] = [
    ("arg", "URU PAR CHI BOL"),
    ("col", "EQU PER VEN MEX"),
    ("ing", "ESC PGA IRN IRL EUA CAN AUS"),
    ("ale", "AUT SUI"),
    ("ita", "SAN"),
    ("fra", "BEL MON LUX"),
    ("por", "AGO MOC CAV GNB STP"),
];

/// A chave da lista para a sigla do Brasfoot (`BRA`, `ING`...): a do proprio
/// pais, a de um vizinho de lingua ou a da regiao da confederacao.
// ponytail: Asia e Oceania caem na lista inglesa; listas proprias quando
// os packs tiverem muitos gerados de la
fn chave(sigla: &str, conf: Option<Confederation>) -> &'static str {
    let s = sigla.to_ascii_lowercase();
    if let Some((k, _)) = LISTAS.iter().find(|(k, _)| *k == s) {
        return k;
    }
    let up = sigla.to_ascii_uppercase();
    if let Some((k, _)) = VIZINHOS
        .iter()
        .find(|(_, siglas)| siglas.split_whitespace().any(|x| x == up))
    {
        return k;
    }
    match conf {
        Some(Confederation::Conmebol) => "arg",
        Some(Confederation::Concacaf) => "col",
        Some(Confederation::Caf) => "africa",
        _ => "ing",
    }
}

fn lista(chave: &str) -> &'static Lista {
    let i = LISTAS.iter().position(|(k, _)| *k == chave).unwrap_or(0);
    &LISTAS[i].1
}

/// Nomes de cada lista na geracao da selecao: o `new_game` sorteia deles os
/// atletas que faltam. Bastam para variar os ~25 do elenco e deixam o pack
/// pequeno (224 selecoes no pack completo).
const NOMES_DA_GERACAO: usize = 40;

/// Prenomes e sobrenomes da nacionalidade `sigla` (como em [`gerar`]) para a
/// geracao da selecao: ate [`NOMES_DA_GERACAO`] de cada lista, espalhados
/// pela ordem alfabetica.
pub fn da_selecao(sigla: &str, conf: Option<Confederation>) -> (Vec<String>, Vec<String>) {
    let l = lista(chave(sigla, conf));
    let amostra = |itens: &[&str]| -> Vec<String> {
        let passo = itens.len().div_ceil(NOMES_DA_GERACAO).max(1);
        itens.iter().step_by(passo).map(|&n| n.to_owned()).collect()
    };
    (amostra(&l.prenomes), amostra(&l.sobrenomes))
}

/// FNV-1a de 64 bits: semente estavel do clube, igual em toda plataforma.
fn fnv(texto: &str) -> u64 {
    texto.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// SplitMix64: espalha a semente em bits independentes.
fn mistura(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn um<'a>(itens: &[&'a str], r: u64) -> &'a str {
    // listas embutidas nunca vazias (teste `listas_tem_tamanho_minimo`)
    itens[usize::try_from(r % itens.len() as u64).unwrap_or(0)]
}

/// O nome do `indice`-esimo gerado do `clube`, da nacionalidade `sigla`
/// (sigla do Brasfoot) e confederacao `conf`. Recusa o que estiver em
/// `usados` (o elenco do clube) ou `reais` (todos os jogadores reais do
/// pack), ambos em minusculas, e insere o escolhido em `usados`.
pub fn gerar(
    sigla: &str,
    conf: Option<Confederation>,
    clube: &str,
    indice: u32,
    usados: &mut BTreeSet<String>,
    reais: &BTreeSet<String>,
) -> String {
    let chave = chave(sigla, conf);
    let l = lista(chave);
    let base = mistura(fnv(clube) ^ u64::from(indice).wrapping_mul(0x1000_0000_01b3));
    let livre = |n: &str, usados: &BTreeSet<String>| {
        let k = n.to_lowercase();
        !usados.contains(&k) && !reais.contains(&k)
    };
    for t in 0.. {
        let r = mistura(base ^ t);
        let (a, b, c) = (mistura(r ^ 1), mistura(r ^ 2), mistura(r ^ 3));
        let nome = if t >= TENTATIVAS {
            // espaco de prenome + sobrenome esgotado no clube: dois sobrenomes
            format!(
                "{} {} {}",
                um(&l.prenomes, a),
                um(&l.sobrenomes, b),
                um(&l.sobrenomes, c)
            )
        } else if !l.apelidos.is_empty() && r % 1000 < APELIDO_POR_MIL {
            um(&l.apelidos, a).to_owned()
        } else {
            format!("{} {}", um(&l.prenomes, a), um(&l.sobrenomes, b))
        };
        if livre(&nome, usados) {
            usados.insert(nome.to_lowercase());
            return nome;
        }
    }
    unreachable!("o laco de tentativas so termina pelo return")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gera_clube(sigla: &str, clube: &str, n: u32, reais: &BTreeSet<String>) -> Vec<String> {
        let mut usados = BTreeSet::new();
        (0..n)
            .map(|i| gerar(sigla, None, clube, i, &mut usados, reais))
            .collect()
    }

    #[test]
    fn listas_tem_tamanho_minimo() {
        for (k, l) in LISTAS.iter() {
            assert!(l.prenomes.len() >= 50 && l.sobrenomes.len() >= 50, "{k}");
        }
    }

    #[test]
    fn nomes_sao_unicos_no_clube() {
        let nomes = gera_clube("BRA", "Clube Teste", 300, &BTreeSet::new());
        let unicos: BTreeSet<_> = nomes.iter().map(|n| n.to_lowercase()).collect();
        assert_eq!(unicos.len(), nomes.len());
    }

    #[test]
    fn mesma_semente_mesmos_nomes() {
        let r = BTreeSet::new();
        assert_eq!(
            gera_clube("ARG", "Boca", 30, &r),
            gera_clube("ARG", "Boca", 30, &r)
        );
        assert_ne!(
            gera_clube("ARG", "Boca", 30, &r),
            gera_clube("ARG", "River", 30, &r)
        );
    }

    #[test]
    fn nenhum_nome_comeca_com_base() {
        let nomes = gera_clube("BRA", "Base", 200, &BTreeSet::new());
        assert!(nomes.iter().all(|n| !n.starts_with("Base ")));
    }

    #[test]
    fn nacionalidade_escolhe_a_lista() {
        let de = |k: &str| lista(k);
        for (sigla, k) in [
            ("ALE", "ale"),
            ("HOL", "hol"),
            ("ING", "ing"),
            ("ESP", "esp"),
        ] {
            for n in gera_clube(sigla, "X", 40, &BTreeSet::new()) {
                let pre = n.split(' ').next().unwrap_or_default();
                // o prenome sai da lista do pais (prenome composto pode ter espaco)
                assert!(
                    de(k)
                        .prenomes
                        .iter()
                        .any(|p| n.starts_with(p) && p.starts_with(pre)),
                    "{sigla}: {n}"
                );
            }
        }
        assert_eq!(chave("URU", None), "arg");
        assert_eq!(chave("XYZ", Some(Confederation::Caf)), "africa");
        assert_eq!(chave("bra", None), "bra");
    }

    #[test]
    fn nunca_o_nome_de_um_jogador_real() {
        let livres = gera_clube("BRA", "Clube", 50, &BTreeSet::new());
        // todos os nomes do primeiro sorteio viram "reais": o segundo foge deles
        let reais: BTreeSet<String> = livres.iter().map(|n| n.to_lowercase()).collect();
        let outros = gera_clube("BRA", "Clube", 50, &reais);
        assert!(outros.iter().all(|n| !reais.contains(&n.to_lowercase())));
    }

    #[test]
    fn brasileiros_tem_alguns_apelidos() {
        let nomes = gera_clube("BRA", "Clube", 1000, &BTreeSet::new());
        let apelidos = nomes.iter().filter(|n| !n.contains(' ')).count();
        assert!((20..=120).contains(&apelidos), "{apelidos}");
    }
}

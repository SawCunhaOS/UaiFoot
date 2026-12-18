//! Frente RV: os clássicos curados (`data/classicos.txt`) viram `rivais` dos
//! clubes nos packs do Brasfoot e dos dados reais (FR-44).
//!
//! A base do Brasfoot e o Wikidata não trazem rivais; a tabela é versionada
//! aqui e casada pelo nome do clube, dentro do país (e da UF, no Brasil). Um
//! clube não achado vira aviso no resumo, nunca erro.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Result, bail};

use crate::convert::slugify;
use crate::reais::palavras;

/// A tabela curada, embutida no binário.
pub const TABELA: &str = include_str!("../data/classicos.txt");

/// Uma linha da tabela: um par de rivais de um país.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Classico {
    /// Linha no arquivo (1 = primeira), para o aviso.
    pub linha: usize,
    /// Sigla do país, em minúsculas como o `pais` dos clubes do pack.
    pub pais: String,
    /// UF que restringe os dois clubes (só no Brasil).
    pub uf: Option<String>,
    /// Grafias de cada lado, na ordem em que são tentadas.
    pub lados: [Vec<String>; 2],
}

/// O que o casamento precisa saber de um clube do pack.
#[derive(Clone, Copy, Debug)]
pub struct ClubeRef<'a> {
    pub id: &'a str,
    pub nome: &'a str,
    /// Sigla ou slug do país (comparado sem caixa).
    pub pais: &'a str,
    pub estado: Option<&'a str>,
    /// Nível do clube na base (maior = mais forte): desempata homônimos da
    /// mesma UF pelo mais forte, como o clube em atividade ganha do extinto
    /// no Toulouse (frente SC: o América-MG da Série B e o de Teófilo Otoni,
    /// ambos "América Futebol Clube").
    pub nivel: i32,
}

/// O resultado de [`casar`]: os rivais por clube e o relatório.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Rivalidades {
    /// `id` do clube -> `id`s dos rivais, simétrico e em ordem estável.
    pub rivais: BTreeMap<String, BTreeSet<String>>,
    /// Pares da tabela casados com dois clubes do pack.
    pub casados: usize,
    /// Pares que não casaram, com o motivo (só os de países do pack).
    pub fora: Vec<String>,
}

/// Lê a tabela no formato `PAÍS[/UF]; A[|apelido...]; B[|apelido...]`, com `#`
/// para comentário. Erro de formato é defeito da tabela, não da base: falha.
pub fn ler(texto: &str) -> Result<Vec<Classico>> {
    let mut out = Vec::new();
    for (i, bruta) in texto.lines().enumerate() {
        let linha = bruta.split('#').next().unwrap_or("").trim();
        if linha.is_empty() {
            continue;
        }
        let campos: Vec<&str> = linha.split(';').map(str::trim).collect();
        let [pais, a, b] = campos[..] else {
            bail!("classicos.txt:{}: esperado `PAÍS; A; B`", i + 1);
        };
        let (pais, uf) = match pais.split_once('/') {
            Some((p, uf)) => (p, Some(uf.trim().to_uppercase())),
            None => (pais, None),
        };
        let grafias = |lado: &str| -> Vec<String> {
            lado.split('|')
                .map(str::trim)
                .filter(|g| !g.is_empty())
                .map(str::to_owned)
                .collect()
        };
        let lados = [grafias(a), grafias(b)];
        if pais.trim().len() != 3 || lados.iter().any(Vec::is_empty) {
            bail!("classicos.txt:{}: país de 3 letras e dois clubes", i + 1);
        }
        out.push(Classico {
            linha: i + 1,
            pais: pais.trim().to_lowercase(),
            uf,
            lados,
        });
    }
    Ok(out)
}

/// As palavras de um nome; a do slug inteiro quando todas são genéricas
/// ("Sport", "América FC"), para o nome curto ainda casar.
fn chave(nome: &str) -> BTreeSet<String> {
    let p = palavras(nome);
    if p.is_empty() {
        BTreeSet::from([slugify(nome, "", 200)])
    } else {
        p
    }
}

/// Um clube candidato: `id`, palavras do nome, o slug do nome inteiro e o
/// [`ClubeRef::nivel`].
type Candidato<'a> = (&'a str, BTreeSet<String>, String, i32);

/// A chave de um candidato que casa uma grafia, menor e melhor: palavras
/// sobrando, nome diferente da grafia e nivel (maior primeiro).
type Ordem = (usize, bool, Reverse<i32>);

/// O clube de um lado: as grafias são tentadas em ordem e a primeira que acha
/// um único clube com todas as palavras dela (o de menos palavras sobrando;
/// no empate, o de nome idêntico à grafia e depois o de nível maior) decide.
/// `Err` com o motivo quando nenhuma decide.
fn achar(grafias: &[String], candidatos: &[Candidato<'_>]) -> Result<String, String> {
    let mut empate = None;
    for g in grafias {
        let alvo = chave(g);
        let slug = slugify(g, "", 200);
        // "Estudiantes RC" e "United of Manchester" têm as mesmas palavras
        // que o clube grande: o nome idêntico desempata
        let mut melhores: Vec<(Ordem, &str)> = candidatos
            .iter()
            .filter(|(_, p, _, _)| alvo.is_subset(p))
            .map(|(id, p, s, n)| ((p.len() - alvo.len(), *s != slug, Reverse(*n)), *id))
            .collect();
        melhores.sort_unstable();
        match melhores[..] {
            [] => {}
            [(_, id)] => return Ok(id.to_owned()),
            [(a, id), (b, _), ..] if a < b => return Ok(id.to_owned()),
            [(_, a), (_, b), ..] => empate = empate.or(Some(format!("{a} e {b}"))),
        }
    }
    Err(match empate {
        Some(e) => format!("{:?} ambíguo ({e})", grafias[0]),
        None => format!("{:?} não achado", grafias[0]),
    })
}

/// Casa a tabela com os clubes do pack. Pares de países sem clube no pack são
/// ignorados em silêncio (o pack de um país só não avisa os outros); os demais
/// não casados vão para `fora`.
pub fn casar(tabela: &[Classico], clubes: &[ClubeRef<'_>]) -> Rivalidades {
    let mut r = Rivalidades::default();
    for c in tabela {
        let do_pais: Vec<&ClubeRef<'_>> = clubes
            .iter()
            .filter(|k| k.pais.eq_ignore_ascii_case(&c.pais))
            .collect();
        if do_pais.is_empty() {
            continue;
        }
        let candidatos: Vec<Candidato<'_>> = do_pais
            .iter()
            .filter(|k| c.uf.is_none() || k.estado == c.uf.as_deref())
            .map(|k| (k.id, chave(k.nome), slugify(k.nome, "", 200), k.nivel))
            .collect();
        let lado = |i: usize| achar(&c.lados[i], &candidatos);
        let motivo = match (lado(0), lado(1)) {
            (Ok(a), Ok(b)) if a != b => {
                let novo = r.rivais.entry(a.clone()).or_default().insert(b.clone());
                r.rivais.entry(b).or_default().insert(a);
                r.casados += usize::from(novo);
                continue;
            }
            (Ok(_), Ok(_)) => "os dois lados são o mesmo clube".to_owned(),
            (Err(e), Ok(_)) | (Ok(_), Err(e)) => e,
            (Err(a), Err(b)) => format!("{a}; {b}"),
        };
        let uf = c.uf.as_deref().map(|u| format!("/{u}")).unwrap_or_default();
        r.fora.push(format!(
            "linha {} ({}{uf}) {} x {}: {motivo}",
            c.linha,
            c.pais.to_uppercase(),
            c.lados[0][0],
            c.lados[1][0]
        ));
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clube<'a>(id: &'a str, nome: &'a str, pais: &'a str, uf: Option<&'a str>) -> ClubeRef<'a> {
        ClubeRef {
            id,
            nome,
            pais,
            estado: uf,
            nivel: 0,
        }
    }

    fn pack() -> Vec<ClubeRef<'static>> {
        vec![
            clube("cam", "Clube Atlético Mineiro", "bra", Some("MG")),
            clube("cru", "Cruzeiro", "bra", Some("MG")),
            clube("bot", "Botafogo", "bra", Some("RJ")),
            clube("botpb", "Botafogo PB", "bra", Some("PB")),
            clube("botsp", "Botafogo Futebol Clube", "bra", Some("SP")),
            clube("fla", "Clube de Regatas do Flamengo", "bra", Some("RJ")),
            clube("spt", "Sport Recife", "bra", Some("PE")),
            clube("nau", "Náutico", "bra", Some("PE")),
            // homônimo em outro país: não pode casar com o Nacional do Uruguai
            clube("nacpar", "Nacional", "par", None),
            clube("pen", "Peñarol", "uru", None),
            clube("rma", "Real Madrid", "esp", None),
            clube("rmb", "Real Madrid II", "esp", None),
            clube("fcb", "FC Barcelona", "esp", None),
        ]
    }

    fn rivais(r: &Rivalidades, id: &str) -> Vec<String> {
        r.rivais
            .get(id)
            .map(|s| s.iter().cloned().collect())
            .unwrap_or_default()
    }

    #[test]
    fn le_a_tabela_com_uf_apelidos_e_comentarios() -> Result<()> {
        let t = ler(
            "# cabeçalho\n\nBRA/rj; Flamengo; Vasco da Gama|Vasco  # Clássico\nESP; Real Madrid; Barcelona\n",
        )?;
        assert_eq!(t.len(), 2);
        assert_eq!(t[0].linha, 3);
        assert_eq!(t[0].pais, "bra");
        assert_eq!(t[0].uf.as_deref(), Some("RJ"));
        assert_eq!(t[0].lados[1], ["Vasco da Gama", "Vasco"]);
        assert_eq!(t[1].uf, None);
        Ok(())
    }

    #[test]
    fn linha_mal_formada_e_erro() {
        assert!(ler("BRA; Flamengo").is_err());
        assert!(ler("BRASIL; Flamengo; Vasco").is_err());
        assert!(ler("BRA; ; Vasco").is_err());
    }

    #[test]
    fn tabela_versionada_le_sem_erro_e_sem_par_repetido() -> Result<()> {
        let t = ler(TABELA)?;
        assert!(t.len() > 50);
        let pares: BTreeSet<_> = t
            .iter()
            .map(|c| {
                let mut p = [c.lados[0][0].clone(), c.lados[1][0].clone()];
                p.sort();
                (c.pais.clone(), p)
            })
            .collect();
        assert_eq!(pares.len(), t.len());
        Ok(())
    }

    #[test]
    fn casa_grafias_diferentes_e_fica_simetrico() -> Result<()> {
        let t =
            ler("BRA/MG; Atlético Mineiro|Atlético-MG; Cruzeiro\nBRA/PE; Sport Recife; Náutico")?;
        let r = casar(&t, &pack());
        assert_eq!(r.casados, 2);
        assert_eq!(rivais(&r, "cam"), ["cru"]);
        assert_eq!(rivais(&r, "cru"), ["cam"]);
        assert_eq!(rivais(&r, "spt"), ["nau"]);
        assert_eq!(rivais(&r, "nau"), ["spt"]);
        assert!(r.fora.is_empty());
        Ok(())
    }

    #[test]
    fn uf_separa_homonimos_do_brasil() -> Result<()> {
        let t = ler("BRA/RJ; Flamengo; Botafogo")?;
        let r = casar(&t, &pack());
        assert_eq!(rivais(&r, "fla"), ["bot"]);
        assert!(!r.rivais.contains_key("botsp"));
        Ok(())
    }

    #[test]
    fn homonimo_de_outro_pais_nao_casa() -> Result<()> {
        let t = ler("URU; Nacional; Peñarol")?;
        let r = casar(&t, &pack());
        assert_eq!(r.casados, 0);
        assert!(!r.rivais.contains_key("nacpar"));
        assert_eq!(r.fora.len(), 1);
        assert!(
            r.fora[0].contains("\"Nacional\" não achado"),
            "{:?}",
            r.fora
        );
        Ok(())
    }

    #[test]
    fn clube_ausente_vira_aviso_e_pais_ausente_e_ignorado() -> Result<()> {
        let t = ler("BRA/MG; Cruzeiro; América Mineiro\nITA; Milan; Inter")?;
        let r = casar(&t, &pack());
        assert_eq!(r.casados, 0);
        assert!(r.rivais.is_empty());
        assert_eq!(r.fora.len(), 1);
        assert!(r.fora[0].starts_with("linha 1 (BRA/MG)"), "{:?}", r.fora);
        Ok(())
    }

    #[test]
    fn menos_palavras_sobrando_vence_o_time_b() -> Result<()> {
        let t = ler("ESP; Real Madrid; Barcelona")?;
        let r = casar(&t, &pack());
        assert_eq!(rivais(&r, "rma"), ["fcb"]);
        assert!(!r.rivais.contains_key("rmb"));
        Ok(())
    }

    #[test]
    fn empate_e_ambiguo_e_o_proximo_apelido_desempata() -> Result<()> {
        let clubes = [
            clube("a1", "América Futebol Clube", "bra", Some("MG")),
            clube("a2", "América Futebol Clube", "bra", Some("MG")),
            clube("cru", "Cruzeiro", "bra", Some("MG")),
        ];
        let r = casar(&ler("BRA/MG; América; Cruzeiro")?, &clubes);
        assert!(r.fora[0].contains("ambíguo"), "{:?}", r.fora);
        // frente SC: homônimos de nível diferente ficam com o mais forte
        let clubes = [
            ClubeRef {
                nivel: 60,
                ..clube("a1", "América Futebol Clube", "bra", Some("MG"))
            },
            ClubeRef {
                nivel: 75,
                ..clube("a2", "América Futebol Clube", "bra", Some("MG"))
            },
            clube("cru", "Cruzeiro", "bra", Some("MG")),
        ];
        let r = casar(&ler("BRA/MG; América; Cruzeiro")?, &clubes);
        assert_eq!(rivais(&r, "cru"), ["a2"]);
        // mesmas palavras, mas só um tem o nome idêntico à grafia
        let clubes = [
            clube("mu", "Manchester United", "ing", None),
            clube("fcu", "United of Manchester", "ing", None),
            clube("mc", "Manchester City", "ing", None),
        ];
        let r = casar(&ler("ING; Manchester City; Manchester United")?, &clubes);
        assert_eq!(rivais(&r, "mc"), ["mu"]);
        let clubes = [
            clube("sp", "Sporting Clube de Portugal", "por", None),
            clube("br", "Sporting Clube de Braga", "por", None),
            clube("be", "Benfica", "por", None),
        ];
        let t = ler("POR; Benfica; Sporting|Sporting Clube de Portugal")?;
        assert_eq!(rivais(&casar(&t, &clubes), "be"), ["sp"]);
        Ok(())
    }

    #[test]
    fn par_repetido_conta_uma_vez() -> Result<()> {
        let t = ler("ESP; Real Madrid; Barcelona\nESP; Barcelona; Real Madrid")?;
        let r = casar(&t, &pack());
        assert_eq!(r.casados, 1);
        assert_eq!(rivais(&r, "fcb"), ["rma"]);
        Ok(())
    }
}

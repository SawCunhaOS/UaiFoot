//! Fontes dos dados reais (Epico 9, AD-12) e o `data-builder fetch`.
//!
//! Tres fontes combinadas, nenhuma com termos que proibam o uso:
//! - **Wikidata** (CC0), pelo SPARQL de `query.wikidata.org`: clubes (nome,
//!   cidade, UF, fundacao, estadio e capacidade, cores, tecnico) e elencos
//!   (nome, nascimento, nacionalidade e posicao);
//! - **OpenFootball / football.json** (dominio publico): os clubes de cada
//!   divisao por temporada e os jogos, de onde sai a ordem de forca;
//! - **jogadores gerados** pelo `convert` onde o elenco real nao fecha as cotas.
//!
//! Atributo de jogador nunca vem de fonte: sai do nivel da liga (veja
//! `reais::nivel_do_clube` e `Docs/dados-reais.md`). Escudo real e marca
//! registrada: o pack usa o escudo gerado pelas cores (`fallback_png`).
//!
//! O `fetch` grava tudo num cache por data (`<cache>/<AAAA-MM-DD>/`) com o
//! SHA-256 de cada arquivo no `fetch.json`; o `build` le so o cache e confere
//! os hashes, entao roda offline e da o mesmo pack para o mesmo cache.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::patch::sha256_hex;
use crate::reais::{ClubeFonte, clubes_wikidata, reconciliar, tabela_openfootball};

/// User-Agent generico pedido pela politica do Wikidata: so a ferramenta, sem
/// dado pessoal.
pub const USER_AGENT: &str = "uaifoot-data-builder/1.0 (+https://github.com/SawCunha/UaiFoot)";
const SPARQL: &str = "https://query.wikidata.org/sparql";
const OPENFOOTBALL: &str = "https://raw.githubusercontent.com/openfootball/football.json/master";
/// Pausa entre consultas SPARQL: o endpoint limita o tempo de consulta por
/// minuto por cliente; 3 s deixa folga mesmo com consultas de ~10 s.
const PAUSA: Duration = Duration::from_secs(3);
/// Clubes por consulta de elenco. Eram 60; com o vinculo sem data de inicio
/// (frente SD), o lote de 60 grandes clubes ingleses passa de 60 s e o
/// endpoint corta a resposta no meio. 20 fica abaixo de 20 s no cache de
/// 17/12/2026.
const CLUBES_POR_LOTE: usize = 20;
/// So conta o vinculo ao clube iniciado ate tantos anos antes do pack: o
/// Wikidata deixa muito vinculo antigo sem data de fim.
pub const ANOS_DE_VINCULO: i32 = 5;

/// Uma divisao nacional do pack.
pub struct Divisao {
    pub nome: &'static str,
    /// Arquivos do football.json (`<temporada>/<liga>`), em ordem: o clube
    /// entra na primeira divisao, de cima para baixo, que o lista.
    pub openfootball: &'static [&'static str],
    /// Ligas do Wikidata (P118 do clube) que completam a divisao quando o
    /// football.json nao a tem.
    pub wikidata: &'static [&'static str],
    pub clubes: i32,
    pub descem: i32,
    /// `0` = turno e returno, `1` = turno unico (como no `.cfg`).
    pub formula: i32,
    /// Grupos da primeira fase (`0` = tabela unica).
    pub grupos: i32,
}

/// Um pais do pack de dados reais.
pub struct PaisReal {
    /// Sigla no estilo do Brasfoot, que o `convert` ja conhece (confederacao,
    /// calendario e cores da selecao).
    pub code: &'static str,
    pub nome: &'static str,
    /// Forca do pais `0..=10`: calibracao do UaiFoot pela ordem publica das
    /// ligas nos coeficientes das confederacoes, arredondada.
    pub forca: i32,
    /// QID do pais: todas as ligas dele no Wikidata entram na busca de clubes
    /// (os estaduais do Brasil); `None` = so as ligas das divisoes.
    pub todas_as_ligas: Option<&'static str>,
    /// Frente SD: QIDs do pais no P17 dos clubes (a Inglaterra aparece como
    /// Reino Unido) e a lingua da busca por nome dos clubes que so estao no
    /// football.json ([`consulta_clubes_por_nome`]).
    pub qids: &'static [&'static str],
    pub lingua: &'static str,
    pub divisoes: &'static [Divisao],
}

const fn div(
    nome: &'static str,
    openfootball: &'static [&'static str],
    wikidata: &'static [&'static str],
    clubes: i32,
    descem: i32,
) -> Divisao {
    Divisao {
        nome,
        openfootball,
        wikidata,
        clubes,
        descem,
        formula: 0,
        grupos: 0,
    }
}

/// Os paises do pack: o Brasil inteiro (Series A a D e estaduais) e as ligas
/// que as copas continentais pedem. As temporadas sao as mais recentes do
/// football.json em 16/12/2026.
pub const PAISES: [PaisReal; 10] = [
    PaisReal {
        code: "BRA",
        nome: "Brasil",
        forca: 9,
        todas_as_ligas: Some("Q155"),
        qids: &["Q155"],
        lingua: "pt",
        divisoes: &[
            div("Série A", &["2026/br.1"], &["Q206813"], 20, 4),
            div("Série B", &["2025/br.2", "2025/br.1"], &["Q610175"], 20, 4),
            // a Serie C do Wikidata (e o P118 desatualizado de A e B)
            div("Série C", &[], &["Q2037826", "Q206813", "Q610175"], 20, 4),
            Divisao {
                nome: "Série D",
                openfootball: &[],
                wikidata: &["Q931513"],
                clubes: 64,
                descem: 0,
                // turno e returno nos 8 grupos: 14 rodadas semanais de abril a
                // julho, como a fase de grupos da Serie D de 2025 (CBF). Em
                // turno unico eram 7 e o clube parava em maio
                formula: 0,
                grupos: 8,
            },
        ],
    },
    PaisReal {
        code: "ARG",
        nome: "Argentina",
        forca: 8,
        todas_as_ligas: None,
        qids: &["Q414"],
        lingua: "es",
        // a Liga Profesional (Q97832807) e o nome atual da Primera Division
        divisoes: &[div(
            "Primera División",
            &["2025/ar.1"],
            &["Q223170", "Q97832807"],
            30,
            0,
        )],
    },
    PaisReal {
        code: "COL",
        nome: "Colômbia",
        forca: 6,
        todas_as_ligas: None,
        qids: &["Q739"],
        lingua: "es",
        divisoes: &[div("Primera A", &["2025/co.1"], &["Q1033349"], 20, 0)],
    },
    PaisReal {
        code: "ING",
        nome: "Inglaterra",
        forca: 10,
        todas_as_ligas: None,
        qids: &["Q145", "Q21"],
        lingua: "en",
        divisoes: &[
            div("Premier League", &["2026-27/en.1"], &["Q9448"], 20, 3),
            div(
                "Championship",
                &["2026-27/en.2", "2025-26/en.1"],
                &["Q19510"],
                24,
                0,
            ),
        ],
    },
    PaisReal {
        code: "ESP",
        nome: "Espanha",
        forca: 10,
        todas_as_ligas: None,
        qids: &["Q29"],
        lingua: "es",
        divisoes: &[
            div("LaLiga", &["2026-27/es.1"], &["Q324867"], 20, 3),
            div(
                "LaLiga 2",
                &["2025-26/es.2", "2025-26/es.1"],
                &["Q35615"],
                22,
                0,
            ),
        ],
    },
    PaisReal {
        code: "ALE",
        nome: "Alemanha",
        forca: 9,
        todas_as_ligas: None,
        qids: &["Q183"],
        lingua: "de",
        divisoes: &[
            div("Bundesliga", &["2026-27/de.1"], &["Q82595"], 18, 2),
            div(
                "2. Bundesliga",
                &["2025-26/de.2", "2025-26/de.1"],
                &["Q152665"],
                18,
                0,
            ),
        ],
    },
    PaisReal {
        code: "ITA",
        nome: "Itália",
        forca: 9,
        todas_as_ligas: None,
        qids: &["Q38"],
        lingua: "it",
        divisoes: &[
            div("Serie A", &["2026-27/it.1"], &["Q15804"], 20, 3),
            div(
                "Serie B",
                &["2025-26/it.2", "2025-26/it.1"],
                &["Q194052"],
                20,
                0,
            ),
        ],
    },
    PaisReal {
        code: "FRA",
        nome: "França",
        forca: 8,
        todas_as_ligas: None,
        qids: &["Q142"],
        lingua: "fr",
        divisoes: &[
            div("Ligue 1", &["2026-27/fr.1"], &["Q13394"], 18, 2),
            div(
                "Ligue 2",
                &["2025-26/fr.2", "2025-26/fr.1"],
                &["Q217374"],
                18,
                0,
            ),
        ],
    },
    PaisReal {
        code: "POR",
        nome: "Portugal",
        forca: 7,
        todas_as_ligas: None,
        qids: &["Q45"],
        lingua: "pt",
        divisoes: &[div("Primeira Liga", &["2026-27/pt.1"], &["Q182994"], 18, 0)],
    },
    PaisReal {
        code: "HOL",
        nome: "Holanda",
        forca: 7,
        todas_as_ligas: None,
        qids: &["Q55"],
        lingua: "nl",
        divisoes: &[div("Eredivisie", &["2026-27/nl.1"], &["Q167541"], 18, 0)],
    },
];

/// Os paises de `--paises` (siglas separadas por virgula; vazio = todos).
pub fn paises(filtro: &str) -> Result<Vec<&'static PaisReal>> {
    let siglas: Vec<String> = filtro
        .split(',')
        .map(|s| s.trim().to_uppercase())
        .filter(|s| !s.is_empty())
        .collect();
    if siglas.is_empty() {
        return Ok(PAISES.iter().collect());
    }
    siglas
        .iter()
        .map(|s| {
            PAISES
                .iter()
                .find(|p| p.code == *s)
                .with_context(|| format!("pais {s} fora da lista de dados reais"))
        })
        .collect()
}

/// Clubes masculinos de futebol (P31/P279* Q476028) com liga (P118) nas
/// ligas do pais, uma linha por clube.
pub fn consulta_clubes(pais: &PaisReal) -> String {
    let ligas = match pais.todas_as_ligas {
        Some(qid) => format!("?liga wdt:P17 wd:{qid}; wdt:P31/wdt:P279* wd:Q15991303."),
        None => {
            let qids: Vec<String> = pais
                .divisoes
                .iter()
                .flat_map(|d| d.wikidata)
                .map(|q| format!("wd:{q}"))
                .collect();
            format!("VALUES ?liga {{ {} }}", qids.join(" "))
        }
    };
    colunas_de_clube(&format!(
        "{ligas}\n ?c wdt:P118 ?liga; wdt:P31/wdt:P279* wd:Q476028."
    ))
}

/// Resultados da busca por nome que entram na consulta por nome: o clube
/// certo pode vir bem abaixo (o Tigre argentino vem em 48o na busca em
/// ingles por "Tigre").
const BUSCA_POR_NOME: u32 = 50;

/// Frente SD: os clubes do pais achados pela busca do Wikidata (rotulo e
/// apelido, em ingles e na lingua do pais) por cada um dos `nomes` do
/// football.json que a [`consulta_clubes`] nao trouxe, porque o P118 do clube
/// esta velho (o Fortuna Dusseldorf na 3. Liga, o Bari na Serie C), falta
/// (Amazonas FC) ou o clube e poliesportivo (Boca Juniors, San Lorenzo). Fica
/// o clube de futebol ou o poliesportivo do pais (P17), sem o time que e
/// parte de outro clube (o "time principal" do Fortuna). As mesmas colunas da
/// [`consulta_clubes`]; quem escolhe entre os achados e o `reconciliar` do
/// `build`.
pub fn consulta_clubes_por_nome(pais: &PaisReal, nomes: &[String]) -> String {
    // aspas e barra invertida escapadas: o nome vira literal SPARQL
    let literal = |n: &str| format!("\"{}\"", n.replace('\\', "\\\\").replace('"', "\\\""));
    let busca: Vec<String> = nomes.iter().map(|n| literal(n)).collect();
    let paises: Vec<String> = pais.qids.iter().map(|q| format!("wd:{q}")).collect();
    let linguas = if pais.lingua == "en" {
        "\"en\"".to_owned()
    } else {
        format!("\"en\" \"{}\"", pais.lingua)
    };
    colunas_de_clube(&format!(
        r#"VALUES ?busca {{ {} }}
 VALUES ?lingua {{ {linguas} }}
 SERVICE wikibase:mwapi {{
   bd:serviceParam wikibase:endpoint "www.wikidata.org"; wikibase:api "EntitySearch";
     mwapi:search ?busca; mwapi:language ?lingua; mwapi:limit "{BUSCA_POR_NOME}".
   ?c wikibase:apiOutputItem mwapi:item.
 }}
 VALUES ?pais {{ {} }}
 ?c wdt:P17 ?pais.
 {{ ?c wdt:P31/wdt:P279* wd:Q476028 }} UNION {{ ?c wdt:P31 wd:Q847017 }}
 FILTER NOT EXISTS {{ ?c wdt:P361 ?pai.
   {{ ?pai wdt:P31/wdt:P279* wd:Q476028 }} UNION {{ ?pai wdt:P31 wd:Q847017 }} }}
 OPTIONAL {{ ?c wdt:P118 ?liga }}"#,
        busca.join(" "),
        paises.join(" ")
    ))
}

/// Os nomes que a busca por nome procura para `nome` do football.json: ele e,
/// se a ultima palavra tiver ate 3 letras (a UF em "Amazonas FC AM", "SdE"
/// em "Central Cordoba SdE"), ele sem ela.
pub fn variantes_de_busca(nome: &str) -> Vec<String> {
    let mut out = vec![nome.to_owned()];
    if let Some((resto, ultima)) = nome.trim().rsplit_once(' ')
        && ultima.chars().count() <= 3
        && !resto.trim().is_empty()
    {
        out.push(resto.trim().to_owned());
    }
    out
}

/// A consulta de clubes com o trecho `selecao`, que liga `?c` (e `?liga`).
fn colunas_de_clube(selecao: &str) -> String {
    format!(
        r#"SELECT ?c (SAMPLE(?pt) AS ?nome) (SAMPLE(?en) AS ?nome_en)
 (GROUP_CONCAT(DISTINCT ?alias; separator="|") AS ?apelidos)
 (GROUP_CONCAT(DISTINCT STRAFTER(STR(?liga), "entity/"); separator="|") AS ?ligas)
 (SAMPLE(?cidL) AS ?cidade) (SAMPLE(?uf) AS ?uf) (MIN(YEAR(?fund)) AS ?fundacao)
 (SAMPLE(?estL) AS ?estadio) (MAX(?cap) AS ?capacidade)
 (GROUP_CONCAT(DISTINCT ?hex; separator="|") AS ?cores) (SAMPLE(?tecL) AS ?tecnico)
WHERE {{
 {selecao}
 FILTER NOT EXISTS {{ ?c wdt:P2094 wd:Q606060 }}
 OPTIONAL {{ ?c rdfs:label ?pt FILTER(LANG(?pt) = "pt") }}
 OPTIONAL {{ ?c rdfs:label ?en FILTER(LANG(?en) = "en") }}
 OPTIONAL {{ ?c skos:altLabel ?alias FILTER(LANG(?alias) = "pt" || LANG(?alias) = "en") }}
 OPTIONAL {{ ?c wdt:P159 ?cid. ?cid rdfs:label ?cidL FILTER(LANG(?cidL) = "pt")
   OPTIONAL {{ ?cid wdt:P131* ?st. ?st wdt:P300 ?uf FILTER(STRSTARTS(?uf, "BR-")) }} }}
 OPTIONAL {{ ?c wdt:P571 ?fund }}
 OPTIONAL {{ ?c wdt:P115 ?est. ?est rdfs:label ?estL FILTER(LANG(?estL) = "pt" || LANG(?estL) = "en")
   OPTIONAL {{ ?est wdt:P1083 ?cap }} }}
 OPTIONAL {{ ?c wdt:P6364 ?cor. ?cor wdt:P465 ?hex }}
 OPTIONAL {{ ?c p:P286 ?tst. ?tst ps:P286 ?tec. FILTER NOT EXISTS {{ ?tst pq:P582 [] }}
   ?tec rdfs:label ?tecL FILTER(LANG(?tecL) = "pt" || LANG(?tecL) = "en") }}
}} GROUP BY ?c
"#
    )
}

/// Idade maxima, no ano do pack, do atleta cujo vinculo nao tem data de
/// inicio. Sem a data, o vinculo aberto e muitas vezes o da base ou de um
/// clube que o atleta ja deixou (Christian Cueva no Santos), e quanto mais
/// velho, mais provavel: calibracao do UaiFoot, conferida no cache de
/// 17/12/2026, que corta o grosso dos vinculos velhos e deixa os jovens
/// promovidos.
pub const IDADE_MAXIMA_SEM_INICIO: i32 = 32;

/// Os jogadores com vinculo aberto (P54 sem P582) a um dos `clubes`. Com data
/// de inicio (P580), ela e a partir de `desde` e nao ha vinculo a outro clube
/// iniciado depois (selecao nao conta). Frente SD: sem a data, que falta em
/// boa parte dos elencos brasileiros, o atleta nasceu ate
/// [`IDADE_MAXIMA_SEM_INICIO`] anos antes de `ano`, e nao tem vinculo a
/// outro clube aberto, encerrado a partir de `desde` ou iniciado a partir
/// de `desde`. Atletas mulheres (P21) ficam fora: o Wikidata liga as do time
/// feminino ao item do clube. Pode vir mais de uma linha por jogador
/// (posicoes, nacionalidades).
pub fn consulta_elencos(clubes: &[String], desde: i32, ano: i32) -> String {
    let valores: Vec<String> = clubes.iter().map(|q| format!("wd:{q}")).collect();
    let nasc_min = ano - IDADE_MAXIMA_SEM_INICIO;
    format!(
        r#"SELECT ?p ?c ?nome ?nome_en ?nasc ?inicio ?posicao ?iso ?nac WHERE {{
 VALUES ?c {{ {} }}
 ?p p:P54 ?st. ?st ps:P54 ?c.
 FILTER NOT EXISTS {{ ?st pq:P582 [] }}
 OPTIONAL {{ ?st pq:P580 ?inicio }}
 ?p wdt:P569 ?nasc.
 FILTER NOT EXISTS {{ ?p wdt:P21 wd:Q6581072 }}
 FILTER(IF(BOUND(?inicio), ?inicio >= "{desde}-01-01T00:00:00Z"^^xsd:dateTime,
   ?nasc >= "{nasc_min}-01-01T00:00:00Z"^^xsd:dateTime))
 FILTER NOT EXISTS {{ ?p p:P54 ?st2. ?st2 ps:P54 ?c2; pq:P580 ?i2.
   FILTER(IF(BOUND(?inicio), ?i2 > ?inicio, ?c2 != ?c && ?i2 >= "{desde}-01-01T00:00:00Z"^^xsd:dateTime))
   FILTER NOT EXISTS {{ ?c2 wdt:P31 wd:Q6979593 }} }}
 FILTER(BOUND(?inicio) || NOT EXISTS {{ ?p p:P54 ?st3. ?st3 ps:P54 ?c3.
   FILTER(?c3 != ?c) OPTIONAL {{ ?st3 pq:P582 ?f3 }}
   FILTER(!BOUND(?f3) || ?f3 >= "{desde}-01-01T00:00:00Z"^^xsd:dateTime)
   FILTER NOT EXISTS {{ ?c3 wdt:P31 wd:Q6979593 }} }})
 OPTIONAL {{ ?p rdfs:label ?nome FILTER(LANG(?nome) = "pt") }}
 OPTIONAL {{ ?p rdfs:label ?nome_en FILTER(LANG(?nome_en) = "en") }}
 OPTIONAL {{ ?p wdt:P413 ?pos. ?pos rdfs:label ?posicao FILTER(LANG(?posicao) = "en") }}
 OPTIONAL {{ ?p wdt:P1532 ?n1 }} OPTIONAL {{ ?p wdt:P27 ?n2 }}
 BIND(COALESCE(?n1, ?n2) AS ?nacI)
 OPTIONAL {{ ?nacI wdt:P298 ?iso }}
 OPTIONAL {{ ?nacI rdfs:label ?nac FILTER(LANG(?nac) = "pt") }}
}}
"#,
        valores.join(" ")
    )
}

/// As linhas de uma resposta `application/sparql-results+json`, como
/// `variavel -> valor`. As URIs de entidade viram o QID.
pub fn linhas_sparql(bytes: &[u8]) -> Result<Vec<std::collections::BTreeMap<String, String>>> {
    let v: Value = serde_json::from_slice(bytes).context("resposta SPARQL invalida")?;
    let linhas = v
        .pointer("/results/bindings")
        .and_then(Value::as_array)
        .context("resposta SPARQL sem results.bindings")?;
    Ok(linhas
        .iter()
        .filter_map(Value::as_object)
        .map(|b| {
            b.iter()
                .filter_map(|(k, cel)| {
                    let valor = cel.get("value")?.as_str()?;
                    let valor = valor
                        .strip_prefix("http://www.wikidata.org/entity/")
                        .unwrap_or(valor);
                    Some((k.clone(), valor.to_owned()))
                })
                .collect()
        })
        .collect())
}

/// Um arquivo baixado, no `fetch.json`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Baixado {
    /// Caminho relativo a pasta do cache.
    pub caminho: String,
    /// `wikidata` ou `openfootball`.
    pub fonte: String,
    /// URL (OpenFootball) ou o arquivo `.rq` com a consulta (Wikidata).
    pub origem: String,
    pub sha256: String,
    pub bytes: usize,
}

/// O `fetch.json`: o que foi baixado, quando e com que hash.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Manifesto {
    pub data: String,
    pub user_agent: String,
    pub arquivos: Vec<Baixado>,
}

impl Manifesto {
    /// Le o `fetch.json` de `dir` e confere o SHA-256 de cada arquivo.
    pub fn ler_e_conferir(dir: &Path) -> Result<Self> {
        let path = dir.join("fetch.json");
        let m: Self = serde_json::from_slice(
            &fs::read(&path).with_context(|| format!("lendo {}", path.display()))?,
        )
        .context("fetch.json invalido")?;
        for a in &m.arquivos {
            let bytes = fs::read(dir.join(&a.caminho))
                .with_context(|| format!("lendo {} do cache", a.caminho))?;
            ensure!(
                sha256_hex(&bytes) == a.sha256,
                "{} mudou depois do fetch (SHA-256 diferente): rode o fetch de novo",
                a.caminho
            );
        }
        Ok(m)
    }

    /// O arquivo do cache em `caminho`, se o manifesto o tiver.
    pub fn tem(&self, caminho: &str) -> bool {
        self.arquivos.iter().any(|a| a.caminho == caminho)
    }
}

/// Nome do arquivo do football.json no cache.
pub fn arquivo_openfootball(liga: &str) -> String {
    format!("openfootball/{}.json", liga.replace('/', "_"))
}

/// A data de hoje `AAAA-MM-DD` (UTC), so para nomear a pasta do cache.
#[expect(clippy::disallowed_methods, clippy::disallowed_types)]
pub fn hoje() -> String {
    let segs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    data_civil(i64::try_from(segs / 86_400).unwrap_or(0))
}

/// Dias desde 1970-01-01 -> `AAAA-MM-DD` (algoritmo `civil_from_days` de
/// Howard Hinnant, calendario gregoriano proleptico).
fn data_civil(dias: i64) -> String {
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Baixa `url` (ou faz o POST da consulta em `consulta`) para `destino` pelo
/// `curl` do sistema, que ja trata 429/5xx com nova tentativa e respeita o
/// `Retry-After`.
// ponytail: curl do sistema em vez de um cliente HTTP no Cargo.lock; trocar
// por um crate se o fetch um dia rodar onde nao ha curl
fn baixar(url: &str, consulta: Option<&Path>, destino: &Path) -> Result<()> {
    let mut cmd = Command::new("curl");
    cmd.args(["-sS", "-f", "-L", "--retry", "5", "--retry-delay", "15"])
        .args(["--max-time", "300", "-A", USER_AGENT, "-o"])
        .arg(destino);
    if let Some(rq) = consulta {
        cmd.args(["-H", "Accept: application/sparql-results+json"])
            .arg("--data-urlencode")
            .arg(format!("query@{}", rq.display()));
    }
    cmd.arg(url);
    let saida = cmd
        .output()
        .context("rodando o curl (precisa estar no PATH)")?;
    if !saida.status.success() {
        let _ = fs::remove_file(destino);
        bail!(
            "download de {url} falhou: {}",
            String::from_utf8_lossy(&saida.stderr).trim()
        );
    }
    Ok(())
}

/// Opcoes do `fetch`.
pub struct OpcoesFetch {
    pub cache: PathBuf,
    pub data: String,
    pub paises: Vec<&'static PaisReal>,
    /// Ano dos vinculos (`--ano`, o do pack): conta vinculo iniciado a partir
    /// de `ano - ANOS_DE_VINCULO`.
    pub ano: i32,
    /// Baixa de novo o que ja esta no cache.
    pub forcar: bool,
}

/// `data-builder fetch`: baixa o que falta para `<cache>/<data>/` e regrava o
/// `fetch.json`. O que ja esta no cache nao e baixado de novo (retoma um fetch
/// interrompido sem gastar o endpoint).
pub fn fetch(o: &OpcoesFetch, log: &mut dyn FnMut(&str)) -> Result<PathBuf> {
    let dir = o.cache.join(&o.data);
    fs::create_dir_all(dir.join("wikidata"))?;
    fs::create_dir_all(dir.join("openfootball"))?;
    // o fetch de outros paises no mesmo cache continua no manifesto
    let mut m: Manifesto = fs::read(dir.join("fetch.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    m.data.clone_from(&o.data);
    m.user_agent = USER_AGENT.to_owned();
    let registrar = |m: &mut Manifesto, caminho: String, fonte: &str, origem: String| {
        let bytes = fs::read(dir.join(&caminho))?;
        m.arquivos.push(Baixado {
            caminho,
            fonte: fonte.to_owned(),
            origem,
            sha256: sha256_hex(&bytes),
            bytes: bytes.len(),
        });
        anyhow::Ok(())
    };
    let mut primeira_consulta = true;
    let mut sparql = |nome: &str, consulta: &str, log: &mut dyn FnMut(&str)| -> Result<()> {
        let rq = dir.join(format!("wikidata/{nome}.rq"));
        let json = dir.join(format!("wikidata/{nome}.json"));
        if json.exists() && !o.forcar && fs::read(&rq).ok().as_deref() == Some(consulta.as_bytes())
        {
            log(&format!("  cache: wikidata/{nome}.json"));
            return Ok(());
        }
        if !primeira_consulta {
            thread::sleep(PAUSA);
        }
        primeira_consulta = false;
        fs::write(&rq, consulta)?;
        log(&format!("  SPARQL: {nome}"));
        baixar(SPARQL, Some(&rq), &json)?;
        // o endpoint estourado no meio da resposta devolve 200 com o JSON
        // cortado e o rastro do Java no fim: o cache nao guarda isso
        if let Err(e) = linhas_sparql(&fs::read(&json)?) {
            let _ = fs::remove_file(&json);
            bail!("wikidata/{nome}.json veio cortada ({e}): rode o fetch de novo");
        }
        Ok(())
    };
    for pais in &o.paises {
        log(&format!("{} ({})", pais.nome, pais.code));
        let deste = |c: &str| {
            c == format!("wikidata/clubes-{}.json", pais.code)
                || c == format!("wikidata/clubes-{}-nomes.json", pais.code)
                || c.starts_with(&format!("wikidata/elencos-{}-", pais.code))
                || pais
                    .divisoes
                    .iter()
                    .flat_map(|d| d.openfootball)
                    .any(|l| c == arquivo_openfootball(l))
        };
        m.arquivos.retain(|a| !deste(&a.caminho));
        let nome = format!("clubes-{}", pais.code);
        sparql(&nome, &consulta_clubes(pais), log)?;
        registrar(
            &mut m,
            format!("wikidata/{nome}.json"),
            "wikidata",
            format!("wikidata/{nome}.rq"),
        )?;
        let mut fontes = clubes_wikidata(&fs::read(dir.join(format!("wikidata/{nome}.json")))?)?;
        // o football.json antes dos elencos: os nomes que nao casam com a
        // consulta de clubes vao para a busca por nome (frente SD)
        let mut tabelas = Vec::new();
        for (d, div) in pais.divisoes.iter().enumerate() {
            for liga in div.openfootball {
                let caminho = arquivo_openfootball(liga);
                let url = format!("{OPENFOOTBALL}/{liga}.json");
                if o.forcar || !dir.join(&caminho).exists() {
                    log(&format!("  football.json: {liga}"));
                    baixar(&url, None, &dir.join(&caminho))?;
                }
                tabelas.push((d, tabela_openfootball(&fs::read(dir.join(&caminho))?)?));
                registrar(&mut m, caminho, "openfootball", url)?;
            }
        }
        let faltam = sem_clube(pais, &fontes, &tabelas);
        if !faltam.is_empty() {
            log(&format!(
                "  {} so no football.json: busca por nome",
                faltam.len()
            ));
            let busca: Vec<String> = faltam.iter().flat_map(|n| variantes_de_busca(n)).collect();
            let nome = format!("clubes-{}-nomes", pais.code);
            sparql(&nome, &consulta_clubes_por_nome(pais, &busca), log)?;
            registrar(
                &mut m,
                format!("wikidata/{nome}.json"),
                "wikidata",
                format!("wikidata/{nome}.rq"),
            )?;
            let achados = clubes_wikidata(&fs::read(dir.join(format!("wikidata/{nome}.json")))?)?;
            juntar_clubes(&mut fontes, achados);
        }
        let clubes: Vec<String> = fontes.into_iter().filter_map(|c| c.qid).collect();
        for (k, lote) in clubes.chunks(CLUBES_POR_LOTE).enumerate() {
            let nome = format!("elencos-{}-{k}", pais.code);
            sparql(
                &nome,
                &consulta_elencos(lote, o.ano - ANOS_DE_VINCULO, o.ano),
                log,
            )?;
            registrar(
                &mut m,
                format!("wikidata/{nome}.json"),
                "wikidata",
                format!("wikidata/{nome}.rq"),
            )?;
        }
    }
    fs::write(dir.join("fetch.json"), serde_json::to_vec_pretty(&m)?)?;
    Ok(dir)
}

/// Uma tabela do football.json: `(clube, pontos, jogos)`.
pub type Tabela = Vec<(String, i32, i32)>;

/// Frente SD: os nomes de `tabelas` (`(divisao, tabela do football.json)`)
/// que o `reconciliar` do `build` nao casa com nenhum clube de `clubes`, sem
/// repeticao, na ordem em que aparecem.
pub fn sem_clube(
    pais: &PaisReal,
    clubes: &[ClubeFonte],
    tabelas: &[(usize, Tabela)],
) -> Vec<String> {
    let ligas: Vec<&[&str]> = pais.divisoes.iter().map(|d| d.wikidata).collect();
    let mut out: Vec<String> = Vec::new();
    for (d, tabela) in tabelas {
        for (nome, ..) in tabela {
            if !out.contains(nome) && reconciliar(nome, clubes, *d, &ligas).is_none() {
                out.push(nome.clone());
            }
        }
    }
    out
}

/// Frente SD: acrescenta a `clubes` os `achados` da busca por nome que ainda
/// nao estao la (pelo QID).
pub fn juntar_clubes(clubes: &mut Vec<ClubeFonte>, achados: Vec<ClubeFonte>) {
    for c in achados {
        if !clubes.iter().any(|k| k.qid == c.qid) {
            clubes.push(c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_civil_conhece_bissexto_e_virada() {
        assert_eq!(data_civil(0), "1970-01-01");
        assert_eq!(data_civil(19_782), "2024-02-29");
        assert_eq!(data_civil(20_803), "2026-12-16");
    }

    #[test]
    fn busca_tira_a_sigla_do_fim_do_nome() {
        assert_eq!(
            variantes_de_busca("Amazonas FC AM"),
            ["Amazonas FC AM", "Amazonas FC"].map(str::to_owned)
        );
        assert_eq!(variantes_de_busca("Boca Juniors"), ["Boca Juniors"]);
        assert_eq!(variantes_de_busca("Bari"), ["Bari"]);
    }

    #[test]
    fn nome_com_aspas_vira_literal_escapado() {
        let pais = &PAISES[1];
        let c = consulta_clubes_por_nome(pais, &[r#"Club "X" \ Y"#.to_owned()]);
        assert!(c.contains(r#""Club \"X\" \\ Y""#), "{c}");
    }

    #[test]
    fn elencos_sem_exigir_a_data_de_inicio() {
        let c = consulta_elencos(&["Q1".to_owned()], 2022, 2027);
        assert!(c.contains("OPTIONAL { ?st pq:P580 ?inicio }"), "{c}");
        assert!(c.contains("\"1995-01-01T00:00:00Z\""), "{c}");
    }

    #[test]
    fn sparql_vira_qid_e_texto() {
        let json = br#"{"results":{"bindings":[{"c":{"type":"uri","value":"http://www.wikidata.org/entity/Q17479"},"nome":{"type":"literal","value":"Flamengo"}}]}}"#;
        let linhas = linhas_sparql(json).unwrap_or_default();
        assert_eq!(linhas[0]["c"], "Q17479");
        assert_eq!(linhas[0]["nome"], "Flamengo");
    }
}

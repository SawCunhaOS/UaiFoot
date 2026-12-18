//! `data-builder build`: junta o cache do `fetch` (Wikidata e football.json)
//! num `.uaipack` de dados reais.
//!
//! O caminho reusa a importacao do Brasfoot: as fontes viram um
//! [`BrasfootDataset`] em memoria (clubes, divisoes, estaduais e elencos) e o
//! [`convert_to_pack`] monta competicoes, copas continentais, calendario,
//! escudos pelas cores e completa os elencos com jogadores gerados.
//!
//! Atributos: nenhum vem de fonte. O clube recebe um `nivel` pela divisao em
//! que joga e pela posicao na tabela do football.json ([`nivel_do_clube`]);
//! o `convert` tira dele, da forca do pais ([`PaisReal::forca`]) e da
//! divisao a forca base de cada atleta (`compute_base_overall`), e dai os
//! atributos pela posicao real (`synthesize_attributes`) e o potencial pela
//! idade real (`compute_potential`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde::Serialize;
use serde_json::Value;
use uaifoot_pack::rules::CompetitionDef;
use uaifoot_pack::schema::Clube;
use uaifoot_pack::validate::ATRIBUICAO_PATH;
use uaifoot_pack::{Files, build};

use crate::brasfoot::{
    BAN_VERSION, BfAssetIndex, BfCountry, BfLeagueConfig, BfPlayer, BfState, BfStateDivision,
    BfTeam, BrasfootDataset,
};
use crate::convert::{ConvertOptions, convert_to_pack, slugify};
use crate::fontes::{Manifesto, PaisReal, arquivo_openfootball, linhas_sparql};

/// Idade minima de um atleta real no pack: menor de idade nao entra (a vaga
/// fica para um gerado), mesmo sem pedido na lista de exclusao.
pub const IDADE_MINIMA: i32 = 18;
/// Teto de atletas reais por clube: os de vinculo mais recente ficam.
const MAX_REAIS: usize = 32;
/// Nivel (escala `1..=25` do `.ban`) do melhor clube de cada divisao; a
/// partir da 5a (clubes so de estadual) vale o ultimo.
const TOPO_DA_DIVISAO: [i32; 5] = [25, 18, 13, 9, 6];
/// Quanto o nivel cai do primeiro ao ultimo da divisao.
const ESPALHAMENTO: i32 = 6;
/// As 27 UFs; o id do estado no dataset e o indice + 1.
const UFS: [&str; 27] = [
    "AC", "AL", "AP", "AM", "BA", "CE", "DF", "ES", "GO", "MA", "MT", "MS", "MG", "PA", "PB", "PR",
    "PE", "PI", "RJ", "RN", "RS", "RO", "RR", "SC", "SP", "SE", "TO",
];
/// Pares de cores para o clube sem cor no Wikidata (o escudo e as camisas
/// gerados saem delas).
const PALETA: [(&str, &str); 8] = [
    ("#b91c1c", "#ffffff"),
    ("#1d4ed8", "#ffffff"),
    ("#15803d", "#ffffff"),
    ("#0f172a", "#ffffff"),
    ("#eab308", "#0f172a"),
    ("#7c2d12", "#f8fafc"),
    ("#6d28d9", "#ffffff"),
    ("#b91c1c", "#0f172a"),
];
/// Palavras que so dizem o tipo de clube: ficam fora da comparacao de nomes.
///
/// Frente SB: "atletico" (o "CA" por extenso: "Club Atlético Belgrano" contra
/// "Belgrano de Córdoba") e as siglas e palavras de tipo da Itália ("US
/// Catanzaro" contra "Unione Sportiva Catanzaro" e "Catanzaro Calcio").
const GENERICAS: &str = "fc cf sc ec ac ca cr se cd ud sd rc afc club clube futebol football \
     futbol esporte esportes sport de do da dos das del la el e y and the of regatas \
     associacao sociedade atletico us ss ssc asd calcio unione sportiva";

/// Texto da atribuicao gravado no pack (`licencas.txt`).
pub const ATRIBUICAO: &str = "\
Dados reais do UaiFoot

Clubes, estadios, cores, tecnicos e elencos (nome, nascimento, nacionalidade
e posicao): Wikidata (https://www.wikidata.org), sob CC0 1.0.
Divisoes por temporada e jogos: OpenFootball / football.json
(https://github.com/openfootball/football.json), dominio publico (CC0).
Atributos, potencial e os jogadores que completam os elencos sao gerados pelo
UaiFoot a partir do nivel da liga; nenhum dado vem de fonte proprietaria.
Escudos e camisas sao gerados pelas cores do clube; nenhum logotipo real.
";

/// Um clube das fontes, antes de virar [`BfTeam`].
#[derive(Clone, Debug, Default)]
pub struct ClubeFonte {
    /// QID do Wikidata; `None` = so no football.json.
    pub qid: Option<String>,
    pub nome: String,
    /// Todas as grafias (rotulos e apelidos), para reconciliar.
    pub grafias: Vec<String>,
    pub ligas: Vec<String>,
    pub uf: Option<String>,
    pub fundacao: Option<u16>,
    pub estadio: Option<String>,
    pub capacidade: Option<i32>,
    pub cores: Vec<String>,
    pub tecnico: Option<String>,
}

/// Clubes da consulta `clubes-<pais>`.
pub fn clubes_wikidata(bytes: &[u8]) -> Result<Vec<ClubeFonte>> {
    let mut out = Vec::new();
    for l in linhas_sparql(bytes)? {
        let campo = |k: &str| l.get(k).filter(|s| !s.is_empty()).cloned();
        let lista = |k: &str| -> Vec<String> {
            campo(k)
                .map(|s| s.split('|').map(str::to_owned).collect())
                .unwrap_or_default()
        };
        let Some(qid) = campo("c") else { continue };
        let Some(nome) = campo("nome").or_else(|| campo("nome_en")) else {
            continue;
        };
        let mut grafias = vec![nome.clone()];
        // as duas primeiras grafias sao os rotulos: `reconciliar` as prefere
        grafias.push(campo("nome_en").unwrap_or_else(|| nome.clone()));
        grafias.extend(lista("apelidos"));
        // time feminino, de base ou de praia que escapou do filtro da consulta;
        // "de praia", nao "praia": o Estoril Praia e nome de cidade
        let t = nome.to_lowercase();
        if [
            "femin", "women", "sub-", "u-2", "u-1", "beach", "de praia", "futsal",
        ]
        .iter()
        .any(|w| t.contains(w))
        {
            continue;
        }
        out.push(ClubeFonte {
            qid: Some(qid),
            nome,
            grafias,
            ligas: lista("ligas"),
            uf: campo("uf").and_then(|u| u.strip_prefix("BR-").map(str::to_owned)),
            fundacao: campo("fundacao").and_then(|a| a.parse().ok()),
            estadio: campo("estadio"),
            capacidade: campo("capacidade")
                .and_then(|c| c.split('.').next().and_then(|n| n.parse().ok())),
            cores: lista("cores"),
            tecnico: campo("tecnico"),
        });
    }
    Ok(out)
}

/// As palavras que distinguem um nome de clube (sem acento, sem as genericas).
///
/// Frente SB: letras soltas seguidas viram uma sigla ("U.S." e "US" dao
/// "us"), para a sigla com pontos cair nas genericas como a sem.
pub fn palavras(nome: &str) -> BTreeSet<String> {
    let genericas: BTreeSet<&str> = GENERICAS.split_whitespace().collect();
    let slug = slugify(nome, "", 200);
    let mut juntas: Vec<String> = Vec::new();
    let mut sigla = false;
    for p in slug.split('-').filter(|p| !p.is_empty()) {
        let letra = p.len() == 1 && p.bytes().all(|b| b.is_ascii_alphabetic());
        match juntas.last_mut() {
            Some(u) if letra && sigla => u.push_str(p),
            _ => juntas.push(p.to_owned()),
        }
        sigla = letra;
    }
    juntas
        .into_iter()
        .filter(|p| !genericas.contains(p.as_str()))
        .collect()
}

/// O indice em `clubes` do clube do football.json chamado `nome`: o de grafia
/// que contem todas as palavras dele (ou e contida nelas) com mais palavras em
/// comum relativas ao tamanho; no empate, o de rotulo (pt ou en) mais
/// parecido, porque o Wikidata tem apelido errado copiado em varios clubes.
///
/// Empate entre clubes diferentes fica com o que joga uma liga da divisao
/// `atual`, depois com o da divisao mais alta de `divisoes` (as ligas de cada
/// uma); se continuar empatado, nenhum: melhor um clube so do football.json
/// do que juntar dois clubes de mesmo nome.
pub fn reconciliar(
    nome: &str,
    clubes: &[ClubeFonte],
    atual: usize,
    divisoes: &[&[&str]],
) -> Option<usize> {
    let alvo = palavras(nome);
    if alvo.is_empty() {
        return None;
    }
    let nota = |g: &String| {
        let p = palavras(g);
        let comum = alvo.intersection(&p).count() as u32;
        if p.is_empty() || comum == 0 {
            0
        } else if alvo.is_subset(&p) {
            // 2000 = grafia identica
            2000 * comum / p.len() as u32
        } else if p.is_subset(&alvo) {
            1000 * comum / alvo.len() as u32
        } else {
            0
        }
    };
    // `(melhor grafia, melhor rotulo)`: as duas primeiras grafias sao os
    // rotulos (pt e en), que desempatam
    let mut melhores: Vec<(usize, (u32, u32))> = Vec::new();
    for (i, c) in clubes.iter().enumerate() {
        let geral = c.grafias.iter().map(nota).max().unwrap_or(0);
        let rotulo = c.grafias.iter().take(2).map(nota).max().unwrap_or(0);
        if geral > 0 {
            melhores.push((i, (geral, rotulo)));
        }
    }
    let topo = melhores.iter().map(|m| m.1).max()?;
    let empate: Vec<usize> = melhores
        .iter()
        .filter(|m| m.1 == topo)
        .map(|m| m.0)
        .collect();
    // a divisao atual primeiro (`0`), depois a mais alta das outras
    let posto = |i: usize| {
        let joga = |d: usize| {
            clubes[i]
                .ligas
                .iter()
                .any(|l| divisoes.get(d).is_some_and(|ls| ls.contains(&l.as_str())))
        };
        if joga(atual) {
            0
        } else {
            (0..divisoes.len())
                .find(|&d| joga(d))
                .map_or(usize::MAX, |d| d + 1)
        }
    };
    let melhor = empate.iter().map(|&i| posto(i)).min()?;
    let mut finalistas: Vec<usize> = empate.into_iter().filter(|&i| posto(i) == melhor).collect();
    // frente DP: o Wikidata tem o clube extinto de mesmo nome e liga (o
    // Toulouse FC de 1937 ao lado do de 1970); so o que existe tem tecnico
    // no cargo
    if finalistas.len() > 1 && finalistas.iter().any(|&i| clubes[i].tecnico.is_some()) {
        finalistas.retain(|&i| clubes[i].tecnico.is_some());
    }
    (finalistas.len() == 1).then(|| finalistas[0])
}

/// Os clubes de um arquivo do football.json com `(pontos, jogos)` dos jogos
/// ja disputados, na ordem em que aparecem.
pub fn tabela_openfootball(bytes: &[u8]) -> Result<Vec<(String, i32, i32)>> {
    let v: Value = serde_json::from_slice(bytes).context("football.json invalido")?;
    let jogos = v
        .get("matches")
        .and_then(Value::as_array)
        .context("football.json sem matches")?;
    let mut tabela: Vec<(String, i32, i32)> = Vec::new();
    let mut somar = |nome: &str, pts: i32, jogou: bool| {
        let i = match tabela.iter().position(|t| t.0 == nome) {
            Some(i) => i,
            None => {
                tabela.push((nome.to_owned(), 0, 0));
                tabela.len() - 1
            }
        };
        if jogou {
            tabela[i].1 += pts;
            tabela[i].2 += 1;
        }
    };
    for j in jogos {
        let (Some(a), Some(b)) = (
            j.get("team1").and_then(Value::as_str),
            j.get("team2").and_then(Value::as_str),
        ) else {
            continue;
        };
        // `score` e `[a, b]` ou `{ "ft": [a, b], ... }`; sem placar = nao jogado
        let placar = j
            .get("score")
            .and_then(|s| s.get("ft").or(Some(s)))
            .and_then(Value::as_array)
            .and_then(|p| Some((p.first()?.as_i64()?, p.get(1)?.as_i64()?)));
        let (pa, pb) = match placar {
            Some((x, y)) if x > y => (3, 0),
            Some((x, y)) if x < y => (0, 3),
            Some(_) => (1, 1),
            None => (0, 0),
        };
        somar(a, pa, placar.is_some());
        somar(b, pb, placar.is_some());
    }
    Ok(tabela)
}

/// O nivel do clube (`1..=25`, a escala do `.ban`) na divisao `divisao`
/// (0 = elite), sendo o `posicao`-esimo (0 = melhor) de `n`: o
/// [`TOPO_DA_DIVISAO`] menos ate [`ESPALHAMENTO`] pontos, linear na posicao.
pub fn nivel_do_clube(divisao: usize, posicao: usize, n: usize) -> i32 {
    let topo = TOPO_DA_DIVISAO[divisao.min(TOPO_DA_DIVISAO.len() - 1)];
    let queda = i32::try_from(posicao * ESPALHAMENTO as usize / n.max(1)).unwrap_or(0);
    (topo - queda).clamp(1, 25)
}

/// `(posicao, lado, cr1, cr2)` do `.ban` pelo rotulo em ingles da posicao no
/// Wikidata (P413). As caracteristicas saem da propria posicao (ponta = veloz,
/// volante = marcador), nunca de nota de fonte. `None` = posicao desconhecida.
pub fn posicao_real(rotulo: &str) -> Option<(i32, i32, i32, i32)> {
    let r = rotulo.to_lowercase();
    let esquerda = i32::from(r.contains("left"));
    let tem = |ws: &[&str]| ws.iter().any(|w| r.contains(w));
    Some(if tem(&["goalkeeper", "goalie"]) {
        (0, 0, 2, -1)
    } else if tem(&["back", "wingback"]) && !tem(&["centre-back", "center-back", "centre back"]) {
        (1, esquerda, -1, -1)
    } else if tem(&[
        "defender",
        "centre-back",
        "center-back",
        "centre back",
        "sweeper",
        "libero",
    ]) {
        (2, 0, -1, -1)
    } else if tem(&["defensive midfield", "holding"]) {
        (3, 0, 7, -1)
    } else if tem(&["attacking midfield", "playmaker", "number 10"]) {
        (3, 0, 4, -1)
    } else if tem(&["midfield", "half"]) {
        (3, 0, -1, -1)
    } else if tem(&["winger", "wide"]) {
        (4, esquerda, 13, -1)
    } else if tem(&["forward", "striker", "attacker", "centre forward"]) {
        (4, 0, 9, -1)
    } else {
        return None;
    })
}

/// A lista de exclusao (`data/reais/exclusao.txt`): uma entrada por linha, um
/// QID (`Q123`) ou um nome exato; `#` comeca comentario.
#[derive(Clone, Debug, Default)]
pub struct Exclusao {
    pub qids: BTreeSet<String>,
    pub nomes: BTreeSet<String>,
}

impl Exclusao {
    pub fn ler(texto: &str) -> Self {
        let mut e = Self::default();
        for linha in texto.lines() {
            let item = linha.split('#').next().unwrap_or_default().trim();
            if item.is_empty() {
                continue;
            }
            let qid = item.len() > 1
                && item.starts_with('Q')
                && item[1..].bytes().all(|b| b.is_ascii_digit());
            if qid {
                e.qids.insert(item.to_owned());
            } else {
                e.nomes.insert(item.to_lowercase());
            }
        }
        e
    }

    /// O QID ou o nome estao na lista.
    pub fn exclui(&self, qid: Option<&str>, nome: &str) -> bool {
        qid.is_some_and(|q| self.qids.contains(q)) || self.nomes.contains(&nome.to_lowercase())
    }
}

/// Um atleta real, antes de virar [`BfPlayer`].
#[derive(Clone, Debug, Default)]
pub struct AtletaFonte {
    pub qid: String,
    pub clube: String,
    pub nome: String,
    /// `AAAA-MM-DD`.
    pub nascimento: String,
    /// `AAAA-MM-DD` do inicio do vinculo; vazio quando o Wikidata nao o tem
    /// (ordena como o mais antigo).
    pub inicio: String,
    pub posicao: Option<String>,
    pub iso: Option<String>,
    pub nacionalidade: Option<String>,
}

/// Os atletas das consultas `elencos-*`, um por QID: as linhas repetidas
/// (varias posicoes ou nacionalidades) ficam com a primeira de cada campo, e
/// o atleta em dois clubes fica no de vinculo mais recente.
pub fn atletas_wikidata(arquivos: &[Vec<u8>]) -> Result<BTreeMap<String, AtletaFonte>> {
    let mut out: BTreeMap<String, AtletaFonte> = BTreeMap::new();
    for bytes in arquivos {
        for l in linhas_sparql(bytes)? {
            let campo = |k: &str| l.get(k).filter(|s| !s.is_empty()).cloned();
            // frente SD: o vinculo sem data de inicio vale, como o mais antigo
            let inicio = campo("inicio").unwrap_or_default();
            let (Some(qid), Some(clube), Some(nasc)) = (campo("p"), campo("c"), campo("nasc"))
            else {
                continue;
            };
            let Some(nome) = campo("nome").or_else(|| campo("nome_en")) else {
                continue;
            };
            let dia = |s: &str| s.get(..10).unwrap_or_default().to_owned();
            let novo = AtletaFonte {
                qid: qid.clone(),
                clube,
                nome,
                nascimento: dia(&nasc),
                inicio: dia(&inicio),
                posicao: campo("posicao").filter(|p| posicao_real(p).is_some()),
                iso: campo("iso"),
                nacionalidade: campo("nac"),
            };
            match out.get_mut(&qid) {
                Some(a) if (a.inicio.as_str(), &a.clube) < (novo.inicio.as_str(), &novo.clube) => {
                    *a = novo;
                }
                Some(a) if a.clube == novo.clube => {
                    if a.posicao.is_none() {
                        a.posicao = novo.posicao;
                    }
                    if a.iso.is_none() {
                        a.iso = novo.iso;
                        a.nacionalidade = novo.nacionalidade.or(a.nacionalidade.take());
                    }
                }
                Some(_) => {}
                None => {
                    out.insert(qid, novo);
                }
            }
        }
    }
    Ok(out)
}

/// Idade completa em `data` (`AAAA-MM-DD`) de quem nasceu em `nascimento`.
pub fn idade(nascimento: &str, data: &str) -> i32 {
    let ano = |s: &str| s.get(..4).and_then(|a| a.parse::<i32>().ok()).unwrap_or(0);
    let mes_dia = |s: &str| s.get(5..10).unwrap_or_default().to_owned();
    ano(data) - ano(nascimento) - i32::from(mes_dia(nascimento) > mes_dia(data))
}

/// Sigla de pais do Brasfoot (a que o `convert` conhece) pelo ISO 3166-1
/// alfa-3 do Wikidata, onde as duas diferem; o resto usa o proprio ISO.
const ISO_PARA_SIGLA: [(&str, &str); 40] = [
    ("DEU", "ALE"),
    ("NLD", "HOL"),
    ("CHE", "SUI"),
    ("USA", "EUA"),
    ("GBR", "ING"),
    ("JPN", "JAP"),
    ("CHL", "CHI"),
    ("ECU", "EQU"),
    ("PRY", "PAR"),
    ("URY", "URU"),
    ("CRI", "CSR"),
    ("HND", "HON"),
    ("GTM", "GUA"),
    ("SLV", "ELS"),
    ("HTI", "HAI"),
    ("DNK", "DIN"),
    ("SWE", "SUE"),
    ("CZE", "RTC"),
    ("SVK", "ESV"),
    ("HRV", "CRO"),
    ("SRB", "SER"),
    ("BIH", "BOS"),
    ("GRC", "GRE"),
    ("UKR", "UCR"),
    ("ROU", "ROM"),
    ("BGR", "BUL"),
    ("MKD", "MCD"),
    ("KAZ", "CAZ"),
    ("DZA", "ALG"),
    ("EGY", "EGI"),
    ("NGA", "NIG"),
    ("GHA", "GAN"),
    ("CMR", "CAM"),
    ("GIN", "GUI"),
    ("ZAF", "AFS"),
    ("KOR", "CRS"),
    ("SAU", "ARS"),
    ("QAT", "CAT"),
    ("IRN", "IRA"),
    ("PRT", "POR"),
];

/// A sigla da nacionalidade: pelo ISO ou, sem ele (Inglaterra, Escocia...),
/// pelo nome em portugues.
fn sigla_da_nacionalidade(iso: Option<&str>, nome: Option<&str>) -> Option<String> {
    if let Some(iso) = iso {
        let sigla = ISO_PARA_SIGLA
            .iter()
            .find(|(i, _)| *i == iso)
            .map_or(iso, |(_, s)| s);
        return Some(sigla.to_owned());
    }
    match nome? {
        "Inglaterra" => Some("ING".to_owned()),
        "Escócia" => Some("ESC".to_owned()),
        "País de Gales" => Some("PGA".to_owned()),
        "Irlanda do Norte" => Some("IRN".to_owned()),
        _ => None,
    }
}

/// A cor `#rrggbb` do Wikidata (P465 vem sem `#`).
fn cor(hex: &str) -> Option<String> {
    let h = hex.trim().trim_start_matches('#');
    (h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| format!("#{}", h.to_ascii_lowercase()))
}

/// Uma semente estavel `11..=100` do QID: varia os atributos entre atletas da
/// mesma forca (o `jitter` do `convert`) sem cair na faixa `1..=10`, que la
/// quer dizer potencial vindo da base.
fn semente(qid: &str) -> i32 {
    let n: u64 = qid.trim_start_matches('Q').parse().unwrap_or(0);
    i32::try_from((n.wrapping_mul(2_654_435_761) >> 7) & 0xffff).unwrap_or(0) % 90 + 11
}

/// Cobertura de um pais, para o relatorio.
#[derive(Clone, Debug, Default, Serialize)]
pub struct CoberturaPais {
    pub pais: String,
    /// Divisao do pack (`1` = elite; a ultima+1 = so estadual) -> clubes.
    pub clubes_por_divisao: BTreeMap<String, usize>,
    pub clubes: usize,
    pub com_elenco_real: usize,
    pub atletas_reais: usize,
    pub atletas_gerados: usize,
    /// Nomes do football.json sem clube no Wikidata (entram sem dados extras).
    pub so_no_openfootball: Vec<String>,
    /// `nome do football.json -> QID` reconciliados.
    pub reconciliados: usize,
    pub sem_estadio: usize,
    pub sem_capacidade: usize,
    pub sem_cores: usize,
    pub sem_fundacao: usize,
    pub sem_tecnico: usize,
    pub sem_uf: usize,
    pub atletas_sem_posicao: usize,
    pub atletas_sem_nacionalidade: usize,
    /// A última temporada terminada na data do pack, cujo acesso e
    /// rebaixamento foram aplicados (`None` = nenhuma terminou).
    pub temporada_terminada: Option<String>,
    /// Cada clube que trocou de divisão pelo fim dessa temporada.
    pub movimentos: Vec<Movimento>,
}

/// Um clube que subiu ou desceu pelo fim da última temporada terminada.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Movimento {
    pub clube: String,
    pub de: String,
    pub para: String,
    /// `true` quando a divisão de baixo não tem a tabela dessa temporada no
    /// cache: sobem os primeiros pela tabela que houver (a da temporada
    /// anterior, ou a capacidade do estádio), não os campeões de fato.
    pub estimado: bool,
}

/// A data (`AAAA-MM-DD`) do último jogo de um arquivo do football.json;
/// vazia quando nenhum jogo tem data.
pub fn ultima_data(bytes: &[u8]) -> Result<String> {
    let v: Value = serde_json::from_slice(bytes).context("football.json invalido")?;
    Ok(v.get("matches")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|j| j.get("date").and_then(Value::as_str))
        .max()
        .unwrap_or_default()
        .to_owned())
}

/// A liga da temporada seguinte: `2026/br.1` -> `2027/br.1`,
/// `2025-26/en.1` -> `2026-27/en.1`. `None` se a temporada não for um ano.
pub fn temporada_seguinte(liga: &str) -> Option<String> {
    let (temporada, resto) = liga.split_once('/')?;
    let ano: i32 = temporada.get(..4)?.parse().ok()?;
    Some(if temporada.len() > 4 {
        format!("{}-{:02}/{resto}", ano + 1, (ano + 2) % 100)
    } else {
        format!("{}/{resto}", ano + 1)
    })
}

/// `(clube, divisão de, divisão para, estimado)` de uma troca de divisão.
type Troca = (usize, usize, usize, bool);

/// Acesso e rebaixamento do fim da última temporada terminada de um país.
///
/// A temporada de uma divisão é a do primeiro arquivo do football.json dela
/// (`primaria`: liga e data do último jogo); ela terminou quando o último jogo
/// é de até `data`. Vale a maior temporada terminada do país. Em cada par de
/// divisões vizinhas cuja de cima jogou essa temporada, os `descem` últimos
/// da de cima trocam de lugar com os `descem` primeiros da de baixo, pela
/// `ordem` (a tabela, melhor primeiro). Nada muda se o cache já tiver a
/// temporada seguinte da liga de cima (`no_cache`): então as divisões do
/// arquivo já são as novas.
///
/// Devolve a temporada e `(clube, divisão de, divisão para, estimado)`, com
/// os de cada par calculados antes de qualquer troca. Determinístico: só
/// depende da ordem e da data.
fn acesso_e_rebaixamento(
    pais: &PaisReal,
    primaria: &[Option<(&str, String)>],
    ordem: &[usize],
    divisao: &BTreeMap<usize, usize>,
    data: &str,
    no_cache: impl Fn(&str) -> bool,
) -> Option<(String, Vec<Troca>)> {
    let temporada = |d: usize| {
        primaria
            .get(d)?
            .as_ref()
            .and_then(|(liga, _)| liga.split_once('/'))
            .map(|(t, _)| t)
    };
    let terminou = |d: usize| {
        primaria[d]
            .as_ref()
            .is_some_and(|(_, fim)| !fim.is_empty() && fim.as_str() <= data)
    };
    let ultima = (0..primaria.len())
        .filter(|&d| terminou(d))
        .filter_map(temporada)
        .max()?;
    let membros = |d: usize| ordem.iter().copied().filter(move |i| divisao[i] == d);
    let mut movimentos = Vec::new();
    for (d, div) in pais
        .divisoes
        .iter()
        .enumerate()
        .take(pais.divisoes.len().saturating_sub(1))
    {
        let Some((liga, _)) = &primaria[d] else {
            continue;
        };
        if div.descem <= 0
            || !terminou(d)
            || temporada(d) != Some(ultima)
            || temporada_seguinte(liga).is_some_and(|l| no_cache(&l))
        {
            continue;
        }
        let de_cima: Vec<usize> = membros(d).collect();
        let de_baixo: Vec<usize> = membros(d + 1).collect();
        let n = usize::try_from(div.descem)
            .unwrap_or(0)
            .min(de_cima.len())
            .min(de_baixo.len());
        // a tabela de baixo é da mesma temporada (e terminada) ou é estimativa
        let estimado = !(terminou(d + 1) && temporada(d + 1) == Some(ultima));
        for &i in &de_cima[de_cima.len() - n..] {
            movimentos.push((i, d, d + 1, false));
        }
        for &i in &de_baixo[..n] {
            movimentos.push((i, d + 1, d, estimado));
        }
    }
    Some((ultima.to_owned(), movimentos))
}

/// O relatorio de cobertura do `build` (`cobertura.json`).
#[derive(Clone, Debug, Default, Serialize)]
pub struct Cobertura {
    pub data_do_cache: String,
    pub data_do_pack: String,
    pub pack_id: String,
    pub bytes: usize,
    pub paises: Vec<CoberturaPais>,
    /// Competicao -> clubes.
    pub competicoes: BTreeMap<String, usize>,
    pub excluidos_pela_lista: usize,
    pub menores_de_idade: usize,
    /// Frente RV: pares da tabela de classicos casados no pack.
    pub classicos: usize,
    /// Frente RV: pares nao casados, com o motivo.
    pub classicos_fora: Vec<String>,
}

/// Monta o dataset dos `paises` a partir do cache em `dir`.
pub fn montar(
    dir: &Path,
    manifesto: &Manifesto,
    paises: &[&PaisReal],
    data: &str,
    exclusao: &Exclusao,
    cobertura: &mut Cobertura,
) -> Result<BrasfootDataset> {
    let ler = |caminho: &str| -> Result<Vec<u8>> {
        ensure!(
            manifesto.tem(caminho),
            "{caminho} nao esta no cache: rode o fetch com esse pais"
        );
        fs::read(dir.join(caminho)).with_context(|| format!("lendo {caminho}"))
    };
    let mut ds = BrasfootDataset {
        countries: BTreeMap::new(),
        states: BTreeMap::new(),
        teams: Vec::new(),
        assets: BfAssetIndex::default(),
        skipped_files: Vec::new(),
        warnings: Vec::new(),
    };
    for (i, uf) in (1..).zip(UFS) {
        ds.states.insert(
            i,
            BfState {
                uf: uf.to_owned(),
                // duas divisoes de ate 12 clubes: os mais fortes da UF na 1a
                divisoes: (1..=2)
                    .map(|divisao| BfStateDivision {
                        divisao,
                        formula: 0,
                        desempate: 0,
                        n_rebaixados: 0,
                        finais_ida_volta: vec![1, 2],
                    })
                    .collect(),
            },
        );
    }
    // ids de pais: os do pack primeiro (1..), as outras nacionalidades depois
    let mut ids_por_sigla: BTreeMap<String, i32> = BTreeMap::new();
    for (id, p) in (1..).zip(paises) {
        ids_por_sigla.insert(p.code.to_owned(), id);
        ds.countries.insert(
            id,
            BfCountry {
                id,
                code: p.code.to_owned(),
                nome: p.nome.to_owned(),
                forca: Some(p.forca),
                ligas: (1..)
                    .zip(p.divisoes)
                    .map(|(n, d)| BfLeagueConfig {
                        pais: id,
                        divisao: n,
                        // o nome do campeonato, nunca o do pais (regra do
                        // usuario, 16/12/2026): fora do Brasil a divisao ja
                        // traz o nome da liga
                        nome: if p.code == "BRA" { "Brasileiro" } else { "" }.to_owned(),
                        nome_divisao: d.nome.to_owned(),
                        n_times: d.clubes,
                        n_rebaixados: d.descem,
                        formula: d.formula,
                        n_grupos: d.grupos,
                        jogos_dentro_grupo: d.grupos > 0,
                        rebaixado_pelo_grupo: true,
                        ..BfLeagueConfig::default()
                    })
                    .collect(),
            },
        );
    }

    // elencos de todos os paises juntos: o atleta que aparece em dois paises
    // fica so no vinculo mais recente
    let mut arquivos = Vec::new();
    for pais in paises {
        for k in 0.. {
            let caminho = format!("wikidata/elencos-{}-{k}.json", pais.code);
            if !manifesto.tem(&caminho) {
                break;
            }
            arquivos.push(ler(&caminho)?);
        }
    }
    let mut elencos: BTreeMap<String, Vec<AtletaFonte>> = BTreeMap::new();
    for a in atletas_wikidata(&arquivos)?.into_values() {
        if exclusao.exclui(Some(&a.qid), &a.nome) {
            cobertura.excluidos_pela_lista += 1;
        } else if idade(&a.nascimento, data) < IDADE_MINIMA {
            cobertura.menores_de_idade += 1;
        } else {
            elencos.entry(a.clube.clone()).or_default().push(a);
        }
    }

    let mut team_id = 0;
    for pais in paises {
        let pais_id = ids_por_sigla[pais.code];
        let mut cob = CoberturaPais {
            pais: pais.code.to_owned(),
            ..CoberturaPais::default()
        };
        let mut clubes = clubes_wikidata(&ler(&format!("wikidata/clubes-{}.json", pais.code))?)?;
        // frente SD: os achados pela busca por nome dos clubes so do
        // football.json (o cache antigo nao tem o arquivo)
        let nomes = format!("wikidata/clubes-{}-nomes.json", pais.code);
        if manifesto.tem(&nomes) {
            crate::fontes::juntar_clubes(&mut clubes, clubes_wikidata(&ler(&nomes)?)?);
        }
        clubes.retain(|c| !exclusao.exclui(c.qid.as_deref(), &c.nome));
        let n_wikidata = clubes.len();

        // divisao de cada clube: football.json de cima para baixo; a divisao
        // sem football.json pega os clubes das ligas dela no Wikidata
        let ligas: Vec<&[&str]> = pais.divisoes.iter().map(|d| d.wikidata).collect();
        // o mesmo nome em outro arquivo do football.json e o mesmo clube
        let mut ja_visto: BTreeMap<String, usize> = BTreeMap::new();
        let mut divisao: BTreeMap<usize, usize> = BTreeMap::new();
        let mut aproveitamento: BTreeMap<usize, i32> = BTreeMap::new();
        // `(liga, data do último jogo)` do primeiro arquivo de cada divisão: diz
        // se a temporada dela já terminou na data do pack
        let mut primaria: Vec<Option<(&str, String)>> = vec![None; pais.divisoes.len()];
        for (d, div) in pais.divisoes.iter().enumerate() {
            for liga in div.openfootball {
                let bytes = ler(&arquivo_openfootball(liga))?;
                if primaria[d].is_none() {
                    primaria[d] = Some((liga, ultima_data(&bytes)?));
                }
                let tabela = tabela_openfootball(&bytes)?;
                for (nome, pts, jogos) in tabela {
                    let i = if let Some(&i) = ja_visto.get(&nome) {
                        i
                    } else {
                        // dois nomes podem casar com o mesmo clube (grafias
                        // diferentes entre temporadas): a divisao e a do primeiro
                        let i = match reconciliar(&nome, &clubes[..n_wikidata], d, &ligas) {
                            Some(i) => {
                                cob.reconciliados += 1;
                                i
                            }
                            None => {
                                cob.so_no_openfootball.push(nome.clone());
                                clubes.push(ClubeFonte {
                                    nome: nome.clone(),
                                    grafias: vec![nome.clone()],
                                    ..ClubeFonte::default()
                                });
                                clubes.len() - 1
                            }
                        };
                        ja_visto.insert(nome.clone(), i);
                        i
                    };
                    if exclusao.exclui(clubes[i].qid.as_deref(), &clubes[i].nome) {
                        continue;
                    }
                    if let std::collections::btree_map::Entry::Vacant(v) = divisao.entry(i) {
                        v.insert(d);
                        // pontos por jogo x 1000; sem jogo, no fim da divisao
                        aproveitamento.insert(i, if jogos > 0 { pts * 1000 / jogos } else { -1 });
                    }
                }
            }
            if div.openfootball.is_empty() {
                for (i, c) in clubes[..n_wikidata].iter().enumerate() {
                    if !divisao.contains_key(&i)
                        && c.ligas.iter().any(|l| div.wikidata.contains(&l.as_str()))
                    {
                        divisao.insert(i, d);
                    }
                }
            }
        }
        // o resto (clubes so de estadual) fica abaixo da ultima divisao
        if pais.todas_as_ligas.is_some() {
            for i in 0..n_wikidata {
                divisao.entry(i).or_insert(pais.divisoes.len());
            }
        }

        // ordem dentro da divisao: quem caiu na frente e quem subiu no fim (veja
        // `faixa`), depois o aproveitamento no football.json, a capacidade do
        // estadio e o nome
        let mut faixa: BTreeMap<usize, u8> = BTreeMap::new();
        let ordenar = |divisao: &BTreeMap<usize, usize>, faixa: &BTreeMap<usize, u8>| {
            let mut ordem: Vec<usize> = divisao.keys().copied().collect();
            ordem.sort_by(|&a, &b| {
                let chave = |i: usize| {
                    (
                        divisao[&i],
                        faixa.get(&i).copied().unwrap_or(1),
                        std::cmp::Reverse(aproveitamento.get(&i).copied().unwrap_or(-1)),
                        std::cmp::Reverse(clubes[i].capacidade.unwrap_or(0)),
                    )
                };
                chave(a)
                    .cmp(&chave(b))
                    .then_with(|| clubes[a].nome.cmp(&clubes[b].nome))
            });
            ordem
        };
        let mut ordem = ordenar(&divisao, &faixa);
        let movimentos = acesso_e_rebaixamento(pais, &primaria, &ordem, &divisao, data, |liga| {
            manifesto.tem(&arquivo_openfootball(liga))
        });
        if let Some((temporada, movimentos)) = movimentos {
            cob.temporada_terminada = Some(temporada);
            for (i, de, para, estimado) in movimentos {
                divisao.insert(i, para);
                // 0 = rebaixado (abre a divisão de baixo), 2 = promovido (fecha
                // a de cima): o nível segue a força que o clube já tinha
                faixa.insert(i, if para > de { 0 } else { 2 });
                cob.movimentos.push(Movimento {
                    clube: clubes[i].nome.clone(),
                    de: pais.divisoes[de].nome.to_owned(),
                    para: pais.divisoes[para].nome.to_owned(),
                    estimado,
                });
            }
            ordem = ordenar(&divisao, &faixa);
        }
        let mut por_divisao: BTreeMap<usize, usize> = BTreeMap::new();
        for &i in &ordem {
            *por_divisao.entry(divisao[&i]).or_default() += 1;
        }

        let mut na_divisao = 0;
        let mut divisao_atual = usize::MAX;
        for &i in &ordem {
            let c = &clubes[i];
            let d = divisao[&i];
            if d != divisao_atual {
                (divisao_atual, na_divisao) = (d, 0);
            }
            let nivel = nivel_do_clube(d, na_divisao, por_divisao[&d]);
            na_divisao += 1;

            let mut reais = c
                .qid
                .as_ref()
                .and_then(|q| elencos.remove(q))
                .unwrap_or_default();
            reais.sort_by(|a, b| b.inicio.cmp(&a.inicio).then_with(|| a.qid.cmp(&b.qid)));
            reais.truncate(MAX_REAIS);
            let mut jogadores = Vec::with_capacity(reais.len());
            for a in &reais {
                let (posicao, lado, cr1, cr2) = a
                    .posicao
                    .as_deref()
                    .and_then(posicao_real)
                    .unwrap_or((3, 0, -1, -1));
                if a.posicao.is_none() {
                    cob.atletas_sem_posicao += 1;
                }
                let sigla = sigla_da_nacionalidade(a.iso.as_deref(), a.nacionalidade.as_deref());
                let nac = match sigla {
                    Some(s) => {
                        let novo = 1000 + i32::try_from(ids_por_sigla.len()).unwrap_or(0);
                        let id = *ids_por_sigla.entry(s.clone()).or_insert(novo);
                        ds.countries.entry(id).or_insert_with(|| BfCountry {
                            id,
                            code: s.clone(),
                            nome: a.nacionalidade.clone().unwrap_or(s),
                            ligas: Vec::new(),
                            forca: None,
                        });
                        id
                    }
                    None => {
                        cob.atletas_sem_nacionalidade += 1;
                        pais_id
                    }
                };
                jogadores.push(BfPlayer {
                    nome: a.nome.clone(),
                    pais: nac,
                    idade: idade(&a.nascimento, data),
                    posicao,
                    lado,
                    cr1,
                    cr2,
                    hash: semente(&a.qid),
                    id_fonte: Some(format!("wd{}", a.qid.trim_start_matches('Q'))),
                    nascimento: Some(a.nascimento.clone()),
                    ..BfPlayer::default()
                });
            }
            cob.clubes += 1;
            cob.atletas_reais += jogadores.len();
            cob.com_elenco_real += usize::from(!jogadores.is_empty());
            cob.sem_estadio += usize::from(c.estadio.is_none());
            cob.sem_capacidade += usize::from(c.capacidade.is_none());
            cob.sem_cores += usize::from(c.cores.is_empty());
            cob.sem_fundacao += usize::from(c.fundacao.is_none());
            cob.sem_tecnico += usize::from(c.tecnico.is_none());
            cob.sem_uf += usize::from(pais.code == "BRA" && c.uf.is_none());

            let mut cores: Vec<String> = c.cores.iter().filter_map(|h| cor(h)).collect();
            if cores.len() < 2 {
                // sem as duas cores no Wikidata: um par da paleta, fixo pelo nome
                let k = c.nome.bytes().fold(0usize, |h, b| {
                    h.wrapping_mul(31).wrapping_add(usize::from(b))
                });
                let (p1, p2) = PALETA[k % PALETA.len()];
                if cores.is_empty() {
                    cores.push(p1.to_owned());
                }
                cores.push(if cores[0] == p2 { p1 } else { p2 }.to_owned());
            }
            team_id += 1;
            ds.teams.push(BfTeam {
                id: team_id,
                file_ref: slugify(&c.nome, &format!("clube-{team_id}"), 40),
                nome: c.nome.clone(),
                pais: pais_id,
                estado: c
                    .uf
                    .as_deref()
                    .and_then(|uf| UFS.iter().position(|u| *u == uf))
                    .map_or(0, |k| i32::try_from(k + 1).unwrap_or(0)),
                nivel,
                reputacao: 5 - i32::try_from(d.min(5)).unwrap_or(5),
                estadio: c
                    .estadio
                    .clone()
                    .unwrap_or_else(|| format!("Estádio do {}", c.nome)),
                capacidade: c.capacidade.unwrap_or(5_000).max(1_000),
                tecnico: c
                    .tecnico
                    .clone()
                    .unwrap_or_else(|| "Técnico interino".to_owned()),
                tec_nac: pais_id,
                cor1: cores[0].clone(),
                cor2: cores[1].clone(),
                cor_base: 0,
                vid: BAN_VERSION,
                jogadores,
                juniores: Vec::new(),
                fundacao: c.fundacao,
            });
        }
        cob.clubes_por_divisao = por_divisao
            .into_iter()
            .map(|(d, n)| (format!("{}", d + 1), n))
            .collect();
        cobertura.paises.push(cob);
    }
    Ok(ds)
}

/// Opcoes do `build`.
pub struct OpcoesBuild<'a> {
    pub paises: Vec<&'static PaisReal>,
    /// Data base do pack `AAAA-MM-DD`.
    pub data: String,
    pub exclusao: &'a str,
}

/// O dia em que o jogo do pack comeca: a propria `data` (`AAAA-MM-DD`) se ela
/// e 1/1, senao o 1/1 seguinte, depois da virada do calendario (31/12).
///
/// O pack retrata os clubes na `data`, mas o jogo comeca na data do manifesto:
/// datado no meio da temporada, as competicoes que ja comecaram nunca
/// terminam e a primeira virada para (bug do `reais-bra-rv` de 17/12/2026,
/// que o `pack validate` agora recusa).
pub fn inicio_do_jogo(data: &str) -> Result<String> {
    if data.ends_with("-01-01") {
        return Ok(data.to_owned());
    }
    let ano: i32 = data
        .get(..4)
        .and_then(|a| a.parse().ok())
        .with_context(|| format!("ano invalido em {data:?}"))?;
    Ok(format!("{:04}-01-01", ano + 1))
}

/// `data-builder build`: o pack validado (bytes) e o relatorio de cobertura.
/// Clubes, divisoes e idades sao os de `o.data`; o jogo comeca em
/// [`inicio_do_jogo`].
pub fn build_pack(dir: &Path, o: &OpcoesBuild<'_>) -> Result<(Vec<u8>, Cobertura)> {
    let manifesto = Manifesto::ler_e_conferir(dir)?;
    let exclusao = Exclusao::ler(o.exclusao);
    let inicio = inicio_do_jogo(&o.data)?;
    let mut cob = Cobertura {
        data_do_cache: manifesto.data.clone(),
        data_do_pack: inicio.clone(),
        ..Cobertura::default()
    };
    let ds = montar(dir, &manifesto, &o.paises, &o.data, &exclusao, &mut cob)?;
    let opcoes = ConvertOptions {
        pack_name: "dados-reais".to_owned(),
        pack_date: inicio,
        countries: BTreeSet::new(),
        with_assets: true,
        with_mini_escudos: false,
        generate_missing_assets: true,
    };
    let (mut files, _, _, stats) = convert_to_pack(&ds, &opcoes)?;
    cob.classicos = stats.classicos;
    cob.classicos_fora = stats.classicos_fora;
    files.insert(
        ATRIBUICAO_PATH.to_owned(),
        format!("{ATRIBUICAO}\nCache das fontes: {}\n", manifesto.data).into_bytes(),
    );
    let (bytes, pack) = build(&files).context("validando o pack de dados reais")?;
    cob.pack_id = pack.manifest.pack_id.clone();
    cob.bytes = bytes.len();
    contar_elencos(&files, &ds, &mut cob)?;
    Ok((bytes, cob))
}

/// Atletas gerados por pais e clubes por competicao, lidos do pack pronto.
fn contar_elencos(files: &Files, ds: &BrasfootDataset, cob: &mut Cobertura) -> Result<()> {
    let siglas: BTreeMap<String, String> = ds
        .countries
        .values()
        .map(|c| (slugify(&c.code, "", 24), c.code.clone()))
        .collect();
    for (path, raw) in files {
        if path.starts_with("clubes/") {
            let c: Clube = serde_json::from_slice(raw)?;
            let gerados = c
                .profissionais
                .iter()
                .chain(&c.juniores)
                .filter(|j| !j.id.starts_with("wd"))
                .count();
            let sigla = siglas.get(&c.pais).cloned().unwrap_or_default();
            if let Some(p) = cob.paises.iter_mut().find(|p| p.pais == sigla) {
                p.atletas_gerados += gerados;
            }
        } else if path.starts_with("competicoes/") {
            let comp: CompetitionDef = ron::de::from_bytes(raw)?;
            cob.competicoes
                .insert(comp.nome.clone(), comp.participantes.len());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clube(qid: &str, nomes: &[&str], ligas: &[&str]) -> ClubeFonte {
        ClubeFonte {
            qid: Some(qid.to_owned()),
            nome: nomes[0].to_owned(),
            grafias: nomes.iter().map(|&n| n.to_owned()).collect(),
            ligas: ligas.iter().map(|&l| l.to_owned()).collect(),
            ..ClubeFonte::default()
        }
    }

    fn base() -> Vec<ClubeFonte> {
        vec![
            clube("Q1", &["Sport Club do Recife", "Sport Recife"], &["QA"]),
            clube("Q2", &["Clube Náutico Capibaribe", "Náutico"], &["QC"]),
            clube("Q3", &["Clube Atlético Mineiro", "Atlético-MG"], &["QA"]),
            clube("Q4", &["Atlético Clube Goianiense"], &["QB"]),
            clube("Q5", &["São Paulo Futebol Clube"], &["QA"]),
        ]
    }

    #[test]
    fn jogo_comeca_no_primeiro_de_janeiro_seguinte() -> Result<()> {
        assert_eq!(inicio_do_jogo("2026-12-17")?, "2027-01-01");
        assert_eq!(inicio_do_jogo("2027-01-01")?, "2027-01-01");
        Ok(())
    }

    #[test]
    fn reconcilia_nome_abreviado_do_openfootball() {
        let c = base();
        let divs: [&[&str]; 3] = [&["QA"], &["QB"], &["QC"]];
        assert_eq!(reconciliar("SC Recife", &c, 0, &divs), Some(0));
        assert_eq!(reconciliar("CA Mineiro", &c, 0, &divs), Some(2));
        assert_eq!(reconciliar("São Paulo FC", &c, 0, &divs), Some(4));
    }

    #[test]
    fn rotulo_vale_mais_que_apelido_copiado() {
        let mut c = base();
        // apelido errado copiado no Nautico, na mesma liga
        c[1].grafias.push("Sport Club do Recife".to_owned());
        c[1].ligas = vec!["QA".to_owned()];
        c[0].grafias.push("Recife".to_owned());
        let divs: [&[&str]; 1] = [&["QA"]];
        assert_eq!(reconciliar("SC Recife", &c, 0, &divs), Some(0));
    }

    #[test]
    fn empate_desfaz_pela_liga_ou_nao_reconcilia() {
        let mut c = base();
        c.push(clube("Q6", &["Nacional Futebol Clube"], &["QA"]));
        c.push(clube("Q7", &["Clube Nacional"], &["QB"]));
        let divs: [&[&str]; 2] = [&["QA"], &["QB"]];
        // "Nacional" casa com o de QA e o de QB
        assert_eq!(reconciliar("Nacional", &c, 1, &divs), Some(6));
        // fora das duas divisoes: fica o da divisao mais alta
        assert_eq!(reconciliar("Nacional", &c, 5, &divs), Some(5));
        assert_eq!(reconciliar("Nacional", &c, 0, &[&["QB"], &["QB"]]), Some(6));
        assert_eq!(reconciliar("Fluminense FC", &c, 0, &divs), None);
    }

    /// Frente SB: os 3 clubes do football.json que nao casavam no cache de
    /// 17/12/2026, com as grafias do Wikidata.
    #[test]
    fn casa_belgrano_central_cordoba_e_catanzaro() {
        let c = vec![
            clube(
                "Q1421829",
                &[
                    "Instituto Atlético Central Córdoba",
                    "Instituto Atlético Central Córdoba",
                    "Instituto de Córdoba",
                ],
                &["QA"],
            ),
            clube(
                "Q2634936",
                &[
                    "Club Atlético Central Córdoba (Rosário)",
                    "Central Córdoba de Rosario",
                    "Club Atletico Central Cordoba",
                ],
                &["QB"],
            ),
            clube(
                "Q5060684",
                &[
                    "Club Atlético Central Córdoba",
                    "Central Córdoba de Santiago del Estero",
                ],
                &["QA"],
            ),
            clube("Q59962", &["Club Atlético Belgrano"], &["QA"]),
            clube(
                "Q501372",
                &[
                    "Unione Sportiva Catanzaro",
                    "Unione Sportiva Catanzaro",
                    "Catanzaro Calcio",
                    "U.S. Catanzaro 1929",
                ],
                &["QA"],
            ),
        ];
        let divs: [&[&str]; 2] = [&["QA"], &["QB"]];
        assert_eq!(reconciliar("Belgrano de Córdoba", &c, 0, &divs), Some(3));
        // o de Rosario empata no nome e perde pela liga
        assert_eq!(reconciliar("Central Córdoba SdE", &c, 0, &divs), Some(2));
        assert_eq!(reconciliar("US Catanzaro", &c, 0, &divs), Some(4));
    }

    /// A sigla com pontos e a sem dao a mesma palavra.
    #[test]
    fn sigla_com_pontos_vira_uma_palavra() {
        assert_eq!(
            palavras("U.S. Catanzaro 1929"),
            palavras("US Catanzaro 1929")
        );
        assert_eq!(palavras("A.C. Monza"), palavras("Monza"));
    }

    /// Frente DP: o extinto de mesmo nome e liga perde para o que tem
    /// tecnico no cargo; sem tecnico nos dois, segue sem reconciliar.
    #[test]
    fn empate_entre_homonimos_fica_com_o_de_tecnico() {
        let mut c = vec![
            clube(
                "Q19518",
                &["Toulouse Football Club", "Toulouse FC"],
                &["QA"],
            ),
            clube(
                "Q2422417",
                &["Toulouse Football Club", "Toulouse FC"],
                &["QA"],
            ),
        ];
        let divs: [&[&str]; 1] = [&["QA"]];
        assert_eq!(reconciliar("Toulouse FC", &c, 0, &divs), None);
        c[0].tecnico = Some("Tecnico".to_owned());
        assert_eq!(reconciliar("Toulouse FC", &c, 0, &divs), Some(0));
    }

    /// Frente DP: "Praia" no nome nao e time de praia (o Estoril Praia era
    /// descartado e entrava so pelo football.json).
    #[test]
    fn estoril_praia_nao_e_time_de_praia() {
        let json = sparql(&[
            &[("c", "Q634829"), ("nome", "Grupo Desportivo Estoril Praia")],
            &[("c", "Q9"), ("nome", "Seleção de futebol de praia")],
        ]);
        let c = clubes_wikidata(&json).unwrap_or_default();
        assert_eq!(
            c.iter().map(|c| c.nome.as_str()).collect::<Vec<_>>(),
            ["Grupo Desportivo Estoril Praia"]
        );
    }

    #[test]
    fn nivel_cai_dentro_da_divisao_e_entre_divisoes() {
        assert_eq!(nivel_do_clube(0, 0, 20), 25);
        assert_eq!(nivel_do_clube(0, 19, 20), 20);
        assert_eq!(nivel_do_clube(1, 0, 20), 18);
        // o ultimo da elite ainda e mais forte que o primeiro da segunda
        assert!(nivel_do_clube(0, 19, 20) > nivel_do_clube(1, 0, 20));
        assert_eq!(nivel_do_clube(9, 0, 5), 6);
    }

    #[test]
    fn posicao_real_pelo_rotulo() {
        assert_eq!(posicao_real("goalkeeper").map(|p| p.0), Some(0));
        assert_eq!(posicao_real("left-back"), Some((1, 1, -1, -1)));
        assert_eq!(posicao_real("centre-back").map(|p| p.0), Some(2));
        assert_eq!(posicao_real("defensive midfielder").map(|p| p.2), Some(7));
        assert_eq!(posicao_real("wing half").map(|p| p.0), Some(3));
        assert_eq!(posicao_real("left winger"), Some((4, 1, 13, -1)));
        assert_eq!(posicao_real("forward").map(|p| p.2), Some(9));
        assert_eq!(posicao_real("outside hitter"), None);
    }

    #[test]
    fn exclusao_por_qid_e_por_nome() {
        let e = Exclusao::ler("# pedidos\nQ42  # remocao\nFulano de Tal\n\n");
        assert!(e.exclui(Some("Q42"), "Outro"));
        assert!(e.exclui(None, "fulano de tal"));
        assert!(!e.exclui(Some("Q43"), "Beltrano"));
    }

    #[test]
    fn idade_conta_o_aniversario() {
        assert_eq!(idade("2009-01-02", "2027-01-01"), 17);
        assert_eq!(idade("2009-01-01", "2027-01-01"), 18);
    }

    #[test]
    fn tabela_soma_pontos_so_dos_jogos_disputados() {
        let json = br#"{"matches":[
            {"team1":"A","team2":"B","score":{"ft":[2,1]}},
            {"team1":"B","team2":"C","score":[0,0]},
            {"team1":"C","team2":"A"}]}"#;
        let t = tabela_openfootball(json).unwrap_or_default();
        assert_eq!(
            t,
            vec![
                ("A".to_owned(), 3, 1),
                ("B".to_owned(), 1, 2),
                ("C".to_owned(), 1, 1)
            ]
        );
    }

    #[test]
    fn atleta_em_dois_clubes_fica_no_vinculo_mais_recente() {
        let linha = |c: &str, inicio: &str, pos: &str| {
            format!(
                r#"{{"p":{{"value":"http://www.wikidata.org/entity/Q9"}},"c":{{"value":"http://www.wikidata.org/entity/{c}"}},"nome":{{"value":"Fulano"}},"nasc":{{"value":"2000-05-01T00:00:00Z"}},"inicio":{{"value":"{inicio}T00:00:00Z"}},"posicao":{{"value":"{pos}"}}}}"#
            )
        };
        let json = format!(
            r#"{{"results":{{"bindings":[{},{},{}]}}}}"#,
            linha("Q1", "2023-01-01", "goalkeeper"),
            linha("Q2", "2025-07-01", ""),
            linha("Q2", "2025-07-01", "forward"),
        );
        let a = atletas_wikidata(&[json.into_bytes()]).unwrap_or_default();
        assert_eq!(a["Q9"].clube, "Q2");
        assert_eq!(a["Q9"].posicao.as_deref(), Some("forward"));
    }

    /// Frente SD: o vinculo sem data de inicio entra, e perde para o datado
    /// quando o atleta aparece em dois clubes.
    #[test]
    fn vinculo_sem_inicio_entra_e_perde_para_o_datado() {
        let linha = |p: &str, c: &str, inicio: Option<&str>| {
            let inicio = inicio.map_or(String::new(), |i| {
                format!(r#","inicio":{{"value":"{i}T00:00:00Z"}}"#)
            });
            format!(
                r#"{{"p":{{"value":"{p}"}},"c":{{"value":"{c}"}},"nome":{{"value":"Fulano"}},"nasc":{{"value":"2000-05-01T00:00:00Z"}}{inicio}}}"#
            )
        };
        let json = format!(
            r#"{{"results":{{"bindings":[{},{},{}]}}}}"#,
            linha("Q8", "Q1", None),
            linha("Q9", "Q1", None),
            linha("Q9", "Q2", Some("2024-01-01")),
        );
        let a = atletas_wikidata(&[json.into_bytes()]).unwrap_or_default();
        assert_eq!(a["Q8"].clube, "Q1");
        assert_eq!(a["Q8"].inicio, "");
        assert_eq!(a["Q9"].clube, "Q2");
    }

    /// Frente SD: o nome do football.json que nao casa vai para a busca, e
    /// o clube achado por ela entra uma vez so.
    #[test]
    fn so_no_football_json_vai_para_a_busca_e_o_achado_entra_uma_vez() {
        let pais = PaisReal {
            code: "ARG",
            nome: "Argentina",
            forca: 8,
            todas_as_ligas: None,
            qids: &["Q414"],
            lingua: "es",
            divisoes: &[crate::fontes::Divisao {
                nome: "Primera",
                openfootball: &["x"],
                wikidata: &["QA"],
                clubes: 2,
                descem: 0,
                formula: 0,
                grupos: 0,
            }],
        };
        let mut clubes = vec![clube("Q1", &["River Plate"], &["QA"])];
        let tabela = vec![
            ("River Plate".to_owned(), 3, 1),
            ("Boca Juniors".to_owned(), 0, 1),
        ];
        let faltam = crate::fontes::sem_clube(&pais, &clubes, &[(0, tabela.clone())]);
        assert_eq!(faltam, vec!["Boca Juniors".to_owned()]);
        let boca = || clube("Q2", &["Boca Juniors"], &[]);
        crate::fontes::juntar_clubes(&mut clubes, vec![boca(), boca()]);
        assert_eq!(clubes.len(), 2);
        assert!(crate::fontes::sem_clube(&pais, &clubes, &[(0, tabela)]).is_empty());
        let consulta = crate::fontes::consulta_clubes_por_nome(&pais, &faltam);
        assert!(
            consulta.contains(r#"VALUES ?busca { "Boca Juniors" }"#),
            "{consulta}"
        );
        assert!(consulta.contains(r#""en" "es""#));
        assert!(consulta.contains("wd:Q414"));
    }

    /// Uma resposta SPARQL com as `linhas` (`variavel -> valor`).
    fn sparql(linhas: &[&[(&str, &str)]]) -> Vec<u8> {
        let b: Vec<Value> = linhas
            .iter()
            .map(|l| {
                Value::Object(
                    l.iter()
                        .map(|(k, v)| ((*k).to_owned(), serde_json::json!({ "value": v })))
                        .collect(),
                )
            })
            .collect();
        serde_json::to_vec(&serde_json::json!({ "results": { "bindings": b } })).unwrap_or_default()
    }

    /// Grava os `arquivos` e o `fetch.json` com o SHA-256 de cada um em `dir`.
    fn escrever_cache(dir: &Path, arquivos: &[(String, Vec<u8>)]) {
        let mut m = Manifesto {
            data: "2026-12-16".to_owned(),
            ..Manifesto::default()
        };
        for (caminho, bytes) in arquivos {
            let path = dir.join(caminho);
            if let Some(pai) = path.parent() {
                assert!(fs::create_dir_all(pai).is_ok());
            }
            assert!(fs::write(&path, bytes).is_ok());
            m.arquivos.push(crate::fontes::Baixado {
                caminho: caminho.clone(),
                fonte: "teste".to_owned(),
                origem: String::new(),
                sha256: crate::patch::sha256_hex(bytes),
                bytes: bytes.len(),
            });
        }
        let fetch = serde_json::to_vec(&m).unwrap_or_default();
        assert!(fs::write(dir.join("fetch.json"), fetch).is_ok());
    }

    #[test]
    fn temporada_seguinte_de_ano_e_de_virada() {
        assert_eq!(
            temporada_seguinte("2026/br.1").as_deref(),
            Some("2027/br.1")
        );
        assert_eq!(
            temporada_seguinte("2025-26/en.1").as_deref(),
            Some("2026-27/en.1")
        );
        assert_eq!(
            temporada_seguinte("2099-00/x.1").as_deref(),
            Some("2100-01/x.1")
        );
        assert_eq!(temporada_seguinte("sem-barra"), None);
    }

    /// Duas divisões de 4 clubes, 2 trocam de lugar no fim da temporada.
    const ACESSO: PaisReal = PaisReal {
        code: "ARG",
        nome: "Argentina",
        forca: 8,
        todas_as_ligas: None,
        qids: &[],
        lingua: "en",
        divisoes: &[
            crate::fontes::Divisao {
                nome: "Primeira",
                openfootball: &["2026/t.1"],
                wikidata: &["QA"],
                clubes: 4,
                descem: 2,
                formula: 0,
                grupos: 0,
            },
            crate::fontes::Divisao {
                nome: "Segunda",
                openfootball: &["2026/t.2"],
                wikidata: &["QB"],
                clubes: 4,
                descem: 0,
                formula: 0,
                grupos: 0,
            },
        ],
    };

    /// Monta o pack de [`ACESSO`] na data `data`; `segunda_terminou = false`
    /// deixa a tabela da Segunda sem placar e com jogo em 2027.
    fn build_acesso(data: &str, segunda_terminou: bool) -> (Vec<u8>, Cobertura) {
        static SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "uaifoot-acesso-{}-{}",
            std::process::id(),
            // um diretório por chamada: os testes rodam em paralelo
            SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        let jogo = |a: &str, b: &str, data: &str| serde_json::json!({"team1": a, "team2": b, "date": data, "score": [1, 0]});
        // tabela: o primeiro nome de cada lista em primeiro, o último em último
        let tabela = |c: [&str; 4], data: &str| {
            serde_json::to_vec(&serde_json::json!({ "matches": [
                jogo(c[0], c[1], data), jogo(c[0], c[2], data), jogo(c[1], c[2], data),
                jogo(c[1], c[3], data), jogo(c[2], c[3], data)
            ]}))
            .unwrap_or_default()
        };
        let segunda = if segunda_terminou {
            tabela(["Zeta", "Eta", "Teta", "Iota"], "2026-11-20")
        } else {
            // sem placar nem fim: a Segunda só tem a ordem pelo nome
            serde_json::to_vec(&serde_json::json!({ "matches": [
                {"team1": "Eta", "team2": "Zeta", "date": "2027-03-01"},
                {"team1": "Iota", "team2": "Teta", "date": "2027-03-01"}
            ]}))
            .unwrap_or_default()
        };
        let arquivos = vec![
            ("wikidata/clubes-ARG.json".to_owned(), sparql(&[])),
            (
                arquivo_openfootball("2026/t.1"),
                tabela(["Alfa", "Beta", "Gama", "Delta"], "2026-12-01"),
            ),
            (arquivo_openfootball("2026/t.2"), segunda),
        ];
        escrever_cache(&dir, &arquivos);
        let opcoes = OpcoesBuild {
            paises: vec![&ACESSO],
            data: data.to_owned(),
            exclusao: "",
        };
        let r = build_pack(&dir, &opcoes);
        let _ = fs::remove_dir_all(&dir);
        assert!(r.is_ok(), "build falhou: {r:?}");
        r.unwrap_or_default()
    }

    /// Os nomes dos clubes de cada divisão nacional do pack, em ordem de nome.
    fn divisoes_do_pack(bytes: &[u8]) -> Vec<Vec<String>> {
        let Ok(pack) = uaifoot_pack::load_bytes(bytes) else {
            return Vec::new();
        };
        let mut divs: Vec<(i32, Vec<String>)> = pack
            .competicoes
            .values()
            .filter_map(|c| {
                let mut nomes: Vec<String> = c
                    .participantes
                    .iter()
                    .filter_map(|id| pack.clubes.iter().find(|(_, x)| &x.id == id))
                    .map(|(_, x)| x.nome.clone())
                    .collect();
                nomes.sort();
                Some((i32::from(c.divisao?), nomes))
            })
            .collect();
        divs.sort();
        divs.into_iter().map(|(_, n)| n).collect()
    }

    #[test]
    fn rebaixado_desce_e_promovido_sobe_no_fim_da_temporada() {
        let (bytes, cob) = build_acesso("2027-01-01", true);
        let s = |v: &[&str]| v.iter().map(|&n| n.to_owned()).collect::<Vec<_>>();
        assert_eq!(
            divisoes_do_pack(&bytes),
            vec![
                s(&["Alfa", "Beta", "Eta", "Zeta"]),
                s(&["Delta", "Gama", "Iota", "Teta"])
            ]
        );
        let p = &cob.paises[0];
        assert_eq!(p.temporada_terminada.as_deref(), Some("2026"));
        let m = |clube: &str, de: &str, para: &str| Movimento {
            clube: clube.to_owned(),
            de: de.to_owned(),
            para: para.to_owned(),
            estimado: false,
        };
        assert_eq!(
            p.movimentos,
            vec![
                m("Gama", "Primeira", "Segunda"),
                m("Delta", "Primeira", "Segunda"),
                m("Zeta", "Segunda", "Primeira"),
                m("Eta", "Segunda", "Primeira"),
            ]
        );
    }

    #[test]
    fn sem_a_tabela_de_baixo_o_acesso_sai_estimado() {
        let (_, cob) = build_acesso("2027-01-01", false);
        let p = &cob.paises[0];
        let subiram: Vec<(&str, bool)> = p
            .movimentos
            .iter()
            .filter(|m| m.para == "Primeira")
            .map(|m| (m.clube.as_str(), m.estimado))
            .collect();
        // sem jogos, a ordem de baixo é a do nome
        assert_eq!(subiram, [("Eta", true), ("Iota", true)]);
    }

    #[test]
    fn temporada_em_andamento_nao_mexe_nas_divisoes() {
        let (bytes, cob) = build_acesso("2026-11-25", true);
        assert!(cob.paises[0].movimentos.is_empty());
        assert_eq!(
            divisoes_do_pack(&bytes)[0],
            ["Alfa", "Beta", "Delta", "Gama"]
        );
    }

    #[test]
    fn mesmo_cache_da_o_mesmo_pack_com_o_acesso() {
        let (a, ca) = build_acesso("2027-01-01", true);
        let (b, cb) = build_acesso("2027-01-01", true);
        assert!(!a.is_empty());
        assert_eq!(a, b);
        assert_eq!(ca.paises[0].movimentos, cb.paises[0].movimentos);
    }

    const TESTE: PaisReal = PaisReal {
        code: "BRA",
        nome: "Brasil",
        forca: 9,
        todas_as_ligas: Some("Q155"),
        qids: &[],
        lingua: "en",
        divisoes: &[crate::fontes::Divisao {
            nome: "Série Teste",
            openfootball: &["t/x.1"],
            wikidata: &["QA"],
            clubes: 5,
            descem: 0,
            formula: 0,
            grupos: 0,
        }],
    };

    /// Ponta a ponta sem rede: cache de fixture -> pack validado, com
    /// reconciliacao, exclusao, menor de idade fora e elenco completado.
    #[test]
    fn build_do_cache_de_fixture_completa_elencos_e_exclui() {
        let dir = std::env::temp_dir().join(format!("uaifoot-reais-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let mut arquivos: Vec<(String, Vec<u8>)> = Vec::new();
        let nomes = [
            "Esporte Clube Alfa",
            "Sociedade Beta",
            "Clube Gama",
            "Delta Futebol Clube",
            "Épsilon",
            // frente RV: os nomes completos do Wikidata do clássico mineiro
            "Clube Atlético Mineiro",
            "Cruzeiro Esporte Clube",
            "Teta",
        ];
        let qids: Vec<String> = (1..=8).map(|n| format!("Q{n}")).collect();
        let linhas: Vec<Vec<(&str, &str)>> = qids
            .iter()
            .zip(nomes)
            .map(|(q, n)| {
                vec![
                    ("c", q.as_str()),
                    ("nome", n),
                    ("ligas", "QA"),
                    ("uf", "BR-MG"),
                    ("cores", "FF0000|000000"),
                    ("capacidade", "20000.0"),
                ]
            })
            .collect();
        let refs: Vec<&[(&str, &str)]> = linhas.iter().map(Vec::as_slice).collect();
        arquivos.push(("wikidata/clubes-BRA.json".to_owned(), sparql(&refs)));
        let atleta = |p: &'static str, nome: &'static str, nasc: &'static str| {
            vec![
                ("p", p),
                ("c", "Q1"),
                ("nome", nome),
                ("nasc", nasc),
                ("inicio", "2025-01-01T00:00:00Z"),
                ("posicao", "goalkeeper"),
                ("iso", "ARG"),
                ("nac", "Argentina"),
            ]
        };
        let elenco = [
            atleta("Q101", "Adulto Real", "1995-03-01T00:00:00Z"),
            atleta("Q102", "Menor Real", "2012-03-01T00:00:00Z"),
            atleta("Q103", "Pediu Remocao", "1990-03-01T00:00:00Z"),
        ];
        let refs: Vec<&[(&str, &str)]> = elenco.iter().map(Vec::as_slice).collect();
        arquivos.push(("wikidata/elencos-BRA-0.json".to_owned(), sparql(&refs)));
        let jogo = |a: &str, b: &str| serde_json::json!({"team1": a, "team2": b, "score": [1, 0]});
        let of = serde_json::json!({ "matches": [
            jogo("EC Alfa", "Beta"), jogo("Gama", "Delta FC"), jogo("Novo FC", "EC Alfa")
        ]});
        arquivos.push((
            arquivo_openfootball("t/x.1"),
            serde_json::to_vec(&of).unwrap_or_default(),
        ));
        escrever_cache(&dir, &arquivos);

        let opcoes = OpcoesBuild {
            paises: vec![&TESTE],
            data: "2027-01-01".to_owned(),
            exclusao: "Q103 # pedido de remocao\n",
        };
        let resultado = build_pack(&dir, &opcoes);
        let _ = fs::remove_dir_all(&dir);
        assert!(resultado.is_ok(), "build falhou: {resultado:?}");
        let Ok((bytes, cob)) = resultado else { return };
        let pack = uaifoot_pack::load_bytes(&bytes);
        assert!(pack.is_ok(), "pack invalido");
        let Ok(pack) = pack else { return };
        let p = &cob.paises[0];
        assert_eq!(p.clubes, 9);
        assert_eq!(p.so_no_openfootball, vec!["Novo FC".to_owned()]);
        assert_eq!(p.reconciliados, 4);
        assert_eq!((cob.menores_de_idade, cob.excluidos_pela_lista), (1, 1));
        assert_eq!(p.atletas_reais, 1);
        let ids: Vec<&str> = pack.jogadores.iter().map(|(_, j)| j.id.as_str()).collect();
        assert!(ids.contains(&"wd101"));
        assert!(!ids.contains(&"wd102") && !ids.contains(&"wd103"));
        for (_, c) in pack.clubes.iter() {
            assert!(c.profissionais.len() >= 23, "{} incompleto", c.id);
        }
        // regra do usuario (16/12/2026): o nacional do Brasil e o Brasileiro
        let nomes: Vec<&str> = (pack.competicoes.values())
            .filter(|c| c.divisao.is_some())
            .map(|c| c.nome.as_str())
            .collect();
        assert_eq!(nomes, ["Brasileiro Série Teste"]);
        // frente RV: o clássico curado casa pelos nomes do Wikidata, nos dois
        // sentidos, e os pares sem clube no pack vão para o relatório
        assert_eq!(cob.classicos, 1);
        assert!(
            cob.classicos_fora
                .iter()
                .any(|f| f.contains("Flamengo x Fluminense"))
        );
        let clube = |nome: &str| {
            pack.clubes
                .iter()
                .find(|(_, c)| c.nome == nome)
                .map(|(_, c)| (c.id.clone(), c.rivais.clone()))
        };
        let cam = clube("Clube Atlético Mineiro").unwrap_or_default();
        let cru = clube("Cruzeiro Esporte Clube").unwrap_or_default();
        assert!(
            !cam.0.is_empty() && !cru.0.is_empty(),
            "clubes do clássico ausentes"
        );
        assert_eq!(cam.1, std::slice::from_ref(&cru.0));
        assert_eq!(cru.1, [cam.0]);
    }
}

//! `data-builder sample`: o calendario nacional ficticio. Os regulamentos sao
//! so dados ([`CompetitionDef`]); o motor nao conhece nenhum campeonato.
//!
//! Aproximacoes ate o levantamento real: estaduais num formato unico, datas
//! ilustrativas, distribuicao da Copa do Brasil de 128 clubes (34 na 1a fase),
//! Ranking CBF provisorio (`regras/padrao.ron`) e sem premiacoes.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::to_vec_pretty;
use thiserror::Error;
use uaifoot_pack::rules::{
    Calendario, CbfRankingSetup, CompetitionDef, ContinentalCup, ContinentalSlotRule, DiaDoAno,
    DrawConstraint, EliminationDef, EntrySource, FifaWindow, GroupConstraint, GroupsDef, HomeRule,
    LeagueDef, LegMode, Pairing, PlayerRulesDef, PointsDef, PreferredWeekday, RankedLeague,
    ScheduleWindow, StageDef, Tiebreaker, Turnos, WorldCupWindow, ZoneDef, ZoneKind,
};
use uaifoot_pack::schema::{Amistoso, Confederation, Cores, GeracaoSelecao, Selecao};
use uaifoot_pack::{Files, PackError, PackManifest, SCHEMA_VERSION};

use crate::generate::{self, Mundo, PAIS, SEDE_NEUTRA, UFS};

const REGRAS_PADRAO: &[u8] = include_bytes!("../../../data/mini/regras/padrao.ron");
const REGRAS_JOGADORES: &[u8] = include_bytes!("../../../data/mini/regras/jogadores.ron");
const NOME: &str = "sample";
pub const SEED_PADRAO: u64 = 2027;
pub const ANO_PADRAO: u16 = 2027;
/// Classificados continentais do ano-base: os primeiros do ranking, na ordem
/// Libertadores (5 nos grupos, 2 na 2a fase) e Sul-Americana (6), como a
/// [`ContinentalSlotRule`] os apura na virada (regulamento de 2026,
/// `Docs/regulamento-libertadores.md`).
const CONMEBOL: usize = 13;
/// Frente LB: as 3 fases preliminares da Libertadores, ida e volta cada uma
/// (1a, 2a e 3a fase), em fevereiro e marco como no calendario da Conmebol,
/// fora das datas da Recopa (3 e 24/02).
const PRELIMINARES: [(u8, u8); 6] = [(2, 5), (2, 12), (2, 19), (2, 26), (3, 10), (3, 24)];
const GRUPOS_CONTINENTAIS: [(u8, u8); 6] = [(4, 7), (4, 28), (5, 6), (5, 20), (5, 27), (6, 3)];
/// Oitavas, quartas e semifinal da Libertadores, em ida e volta. A
/// Sul-Americana joga os grupos nas mesmas datas, os playoffs nas das oitavas
/// da Libertadores, as oitavas nas das quartas e as quartas nas da semifinal:
/// quem esta numa nunca esta na outra (o calendario sabe que os 3os dos
/// grupos nao sao os 2 primeiros, e os perdedores da 3a fase nao sao os
/// vencedores).
const MATA_MATA_CONTINENTAL: [(u8, u8); 6] = [(7, 22), (7, 29), (8, 12), (8, 19), (9, 16), (9, 23)];
/// A semifinal da Sul-Americana, ida e volta, depois da Data FIFA de outubro.
const SEMI_SUL_AMERICANA: [(u8, u8); 2] = [(10, 17), (10, 24)];
/// As finais em jogo unico e sede neutra, a da Sul-Americana antes, como em
/// 2026 (21 e 28/11), mas antes do Super Mundial de 18/11 e fora da Data FIFA
/// de novembro.
const FINAL_SUL_AMERICANA: (u8, u8) = (10, 31);
const FINAL_LIBERTADORES: (u8, u8) = (11, 14);
/// O indice da fase da final da Libertadores (3 preliminares, grupos,
/// oitavas, quartas, semifinal, final) e da Sul-Americana (grupos, playoffs,
/// oitavas, quartas, semifinal, final).
const FASE_FINAL_LIBERTADORES: u8 = 7;
const FASE_FINAL_SUL_AMERICANA: u8 = 5;
/// As pastas que o gerador possui na saida.
const PASTAS: [&str; 5] = ["clubes", "competicoes", "estadios", "regras", "selecoes"];

#[derive(Clone, Debug)]
pub struct SampleConfig {
    pub seed: u64,
    /// A primeira temporada do pack.
    pub base_year: u16,
    pub output_dir: PathBuf,
}

#[derive(Clone, Debug)]
pub struct SampleReport {
    pub pack_id: String,
    pub clubes: usize,
    pub jogadores: usize,
    pub competicoes: usize,
}

#[derive(Debug, Error)]
pub enum BuilderError {
    #[error(transparent)]
    Pack(#[from] PackError),
    #[error(transparent)]
    Core(#[from] uaifoot_pack::CoreError),
    #[error("serializando: {0}")]
    Serializacao(String),
    #[error("{caminho}: {origem}")]
    Io {
        caminho: PathBuf,
        origem: std::io::Error,
    },
    #[error("{0} nao esta vazio nem e um pack `sample`: nada foi apagado")]
    SaidaOcupada(PathBuf),
    #[error("erro interno: {0}")]
    Interno(&'static str),
}

/// Gera o pack, valida o conjunto em memoria (como `pack validate`) e so entao
/// o grava em [`SampleConfig::output_dir`].
pub fn generate_sample_pack(cfg: &SampleConfig) -> Result<SampleReport, BuilderError> {
    let files = sample_files(cfg.seed, cfg.base_year)?;
    let (_, pack) = uaifoot_pack::build(&files)?;
    gravar(&cfg.output_dir, &files)?;
    Ok(SampleReport {
        pack_id: pack.manifest.pack_id.clone(),
        clubes: pack.clubes.len(),
        jogadores: pack.jogadores.len(),
        competicoes: pack.competicoes.len(),
    })
}

/// Os arquivos do pack: o mesmo `(seed, ano)` da os mesmos bytes.
pub fn sample_files(seed: u64, ano: u16) -> Result<Files, BuilderError> {
    let jogadores: PlayerRulesDef = ron::de::from_bytes(REGRAS_JOGADORES)
        .map_err(|e| BuilderError::Serializacao(e.to_string()))?;
    let mundo = generate::gerar(seed, ano, &jogadores.caracteristicas)?;
    let ids: Vec<String> = mundo.clubes.iter().map(|c| c.id.clone()).collect();
    let competicoes = competicoes(&mundo, &ids, ano)?;

    let mut files = Files::new();
    let manifest = PackManifest {
        schema_version: SCHEMA_VERSION,
        name: NOME.to_owned(),
        date: format!("{ano:04}-01-01"),
        pack_id: String::new(),
    };
    files.insert("manifest.ron".to_owned(), manifest.to_bytes()?);
    // `eol=lf` no `.gitattributes`: o conteudo precisa ser LF tambem no Windows
    for (caminho, bytes) in [
        ("regras/padrao.ron", REGRAS_PADRAO),
        ("regras/jogadores.ron", REGRAS_JOGADORES),
    ] {
        let lf = bytes.iter().copied().filter(|&b| b != b'\r').collect();
        files.insert(caminho.to_owned(), lf);
    }
    for selecao in selecoes() {
        files.insert(format!("selecoes/{}.json", selecao.id), json(&selecao)?);
    }
    files.insert("arbitros.json".to_owned(), json(&mundo.arbitros)?);
    for estadio in &mundo.estadios {
        files.insert(format!("estadios/{}.json", estadio.id), json(estadio)?);
    }
    for clube in &mundo.clubes {
        // um jogador por linha: diffs legiveis sem inflar o repositorio
        let texto = serde_json::to_string(clube)
            .map_err(|e| BuilderError::Serializacao(e.to_string()))?
            .replace("{\"id\":\"jog-", "\n{\"id\":\"jog-");
        files.insert(format!("clubes/{}.json", clube.id), texto.into_bytes());
    }
    let calendario = calendario(&competicoes, &ids, ano);
    files.insert("calendario.ron".to_owned(), ron(&calendario)?);
    for def in &competicoes {
        files.insert(format!("competicoes/{}.ron", def.id), ron(def)?);
    }
    files.insert(format!("calendario-{ano:04}.ron"), amistosos(&ids, ano)?);
    Ok(files)
}

fn json<T: serde::Serialize>(valor: &T) -> Result<Vec<u8>, BuilderError> {
    to_vec_pretty(valor).map_err(|e| BuilderError::Serializacao(e.to_string()))
}

fn ron<T: serde::Serialize>(valor: &T) -> Result<Vec<u8>, BuilderError> {
    // o padrao do `ron` no Windows seria CRLF
    let formato = ron::ser::PrettyConfig::new().new_line("\n");
    ron::ser::to_string_pretty(valor, formato)
        .map(|mut texto| {
            texto.push('\n');
            texto.into_bytes()
        })
        .map_err(|e| BuilderError::Serializacao(e.to_string()))
}

fn amistosos(ids: &[String], ano: u16) -> Result<Vec<u8>, BuilderError> {
    #[derive(serde::Serialize)]
    struct CalendarioAno {
        amistosos: Vec<Amistoso>,
    }
    let amistosos = ids
        .as_chunks::<2>()
        .0
        .iter()
        .take(4)
        .map(|[mandante, visitante]| Amistoso {
            data: format!("{ano:04}-01-03"),
            mandante: mandante.clone(),
            visitante: visitante.clone(),
            regras: "padrao".to_owned(),
        })
        .collect();
    ron(&CalendarioAno { amistosos })
}

/// Apaga o que o gerador possui numa saida anterior e grava os arquivos.
fn gravar(dir: &Path, files: &Files) -> Result<(), BuilderError> {
    let io = |caminho: &Path| {
        let caminho = caminho.to_owned();
        move |origem| BuilderError::Io { caminho, origem }
    };
    if dir.exists() && fs::read_dir(dir).map_err(io(dir))?.next().is_some() {
        // so um pack `sample` anterior pode ser sobrescrito, de qualquer schema
        #[derive(serde::Deserialize)]
        #[serde(rename = "PackManifest")]
        struct Nome {
            name: String,
        }
        let manifesto = fs::read(dir.join("manifest.ron")).unwrap_or_default();
        if !ron::de::from_bytes::<Nome>(&manifesto).is_ok_and(|m| m.name == NOME) {
            return Err(BuilderError::SaidaOcupada(dir.to_owned()));
        }
        for entrada in fs::read_dir(dir).map_err(io(dir))? {
            let entrada = entrada.map_err(io(dir))?;
            let caminho = entrada.path();
            let nome = entrada.file_name().to_string_lossy().into_owned();
            if PASTAS.contains(&nome.as_str()) {
                fs::remove_dir_all(&caminho).map_err(io(&caminho))?;
            } else if nome.starts_with("calendario") && nome.ends_with(".ron") {
                fs::remove_file(&caminho).map_err(io(&caminho))?;
            }
        }
    }
    // o manifesto primeiro: uma gravacao interrompida ainda se reconhece como
    // `sample` e pode ser refeita
    let manifesto = files.get_key_value("manifest.ron").into_iter();
    let demais = files.iter().filter(|(c, _)| *c != "manifest.ron");
    for (relativo, bytes) in manifesto.chain(demais) {
        let caminho = dir.join(relativo);
        if let Some(pasta) = caminho.parent() {
            fs::create_dir_all(pasta).map_err(io(pasta))?;
        }
        fs::write(&caminho, bytes).map_err(io(&caminho))?;
    }
    Ok(())
}

// --- selecoes -----------------------------------------------------------

/// As confederacoes do sample: quatro selecoes (com a forca) em cada uma.
type Confederacao = (Confederation, &'static str, [(&'static str, u8); 4]);
const SELECOES: [Confederacao; 6] = [
    (
        Confederation::Conmebol,
        "conmebol",
        [
            ("brasil", 80),
            ("argental", 78),
            ("uruvia", 65),
            ("paraqui", 55),
        ],
    ),
    (
        Confederation::Uefa,
        "uefa",
        [
            ("franconia", 79),
            ("germania", 77),
            ("iberia", 74),
            ("lusitana", 68),
        ],
    ),
    (
        Confederation::Concacaf,
        "concacaf",
        [
            ("mexara", 66),
            ("estadana", 70),
            ("costarra", 50),
            ("jamaiqui", 45),
        ],
    ),
    (
        Confederation::Caf,
        "caf",
        [
            ("marroca", 62),
            ("senegala", 60),
            ("nigeral", 58),
            ("egitar", 52),
        ],
    ),
    (
        Confederation::Afc,
        "afc",
        [
            ("japonia", 64),
            ("coreal", 63),
            ("iranes", 55),
            ("arabela", 50),
        ],
    ),
    (
        Confederation::Ofc,
        "ofc",
        [
            ("zelandia", 40),
            ("fijira", 30),
            ("tahiba", 28),
            ("vanua", 25),
        ],
    ),
];

/// Clubes que o `new_game` gera em cada nacao para as continentais: os da
/// Conmebol completam a Libertadores e a Sul-Americana; os 6 da Uefa, a Liga dos
/// Campeoes e a Liga Europa; os demais, as finais continentais e a vaga da Ofc
/// no Mundial. Pais ativo com liga cede as vagas aos clubes dela.
fn clubes_gerados(id: &str) -> u16 {
    match id {
        "argental" => 8,
        "uruvia" => 7,
        "paraqui" => 6,
        "franconia" | "germania" => 2,
        "iberia" | "lusitana" | "mexara" | "estadana" | "marroca" | "senegala" | "japonia"
        | "coreal" | "zelandia" => 1,
        _ => 0,
    }
}

/// Maiuscula inicial; os `id`s das selecoes sao ASCII.
fn capitalizar(id: &str) -> String {
    let mut cs = id.chars();
    cs.next()
        .map(|c| c.to_ascii_uppercase().to_string() + cs.as_str())
        .unwrap_or_default()
}

/// So a definicao de cada selecao: os atletas do exterior nascem no
/// `new_game`, nunca aqui. Os nomes ficticios saem do `id`.
fn selecoes() -> Vec<Selecao> {
    const CORES: [&str; 8] = [
        "#c8102e", "#0033a0", "#ffffff", "#111111", "#007a33", "#f2a900", "#6f2da8", "#00a3e0",
    ];
    let mut todas = Vec::new();
    for (n, (confederacao, id, forca)) in (1usize..).zip(
        SELECOES
            .iter()
            .flat_map(|(c, _, l)| l.iter().map(move |&(id, f)| (*c, id, f))),
    ) {
        let (cores, nomes, sobrenomes) = if id == PAIS {
            (
                ("#ffdf00", "#009c3b"),
                ["Alex", "Bruno", "Caio", "Davi", "Eli", "Fabio"].map(String::from),
                ["Almada", "Brandao", "Cantu", "Duarte", "Esteves", "Farias"].map(String::from),
            )
        } else {
            let primaria = CORES[n % 8];
            let mut secundaria = CORES[(n * 3 + 1) % 8];
            if primaria == secundaria {
                secundaria = if primaria == "#ffffff" {
                    "#111111"
                } else {
                    "#ffffff"
                };
            }
            let prefixo: String = capitalizar(&id.chars().take(3).collect::<String>());
            let raiz: String = capitalizar(id).chars().take(4).collect();
            (
                (primaria, secundaria),
                ["ro", "ino", "dan", "el", "ito", "ar"].map(|x| format!("{prefixo}{x}")),
                ["ez", "ini", "eira", "oso", "ardo", "ales"].map(|x| format!("{raiz}{x}")),
            )
        };
        todas.push(Selecao {
            id: id.to_owned(),
            nome: capitalizar(id),
            cores: Cores {
                primaria: cores.0.to_owned(),
                secundaria: cores.1.to_owned(),
            },
            geracao: Some(GeracaoSelecao {
                forca,
                confederacao,
                nomes: nomes.into(),
                sobrenomes: sobrenomes.into(),
                clubes: clubes_gerados(id),
            }),
            confederacao: None,
        });
    }
    todas
}

// --- calendario ---------------------------------------------------------

const fn dia(mes: u8, dia: u8) -> DiaDoAno {
    DiaDoAno { mes, dia }
}

fn calendario(competicoes: &[CompetitionDef], ids: &[String], ano: u16) -> Calendario {
    let pontos: BTreeMap<String, Vec<u32>> = (0u32..)
        .zip(ids)
        .map(|(i, id)| {
            let base = 10 * u32::try_from(ids.len()).unwrap_or(0).saturating_sub(i);
            (id.clone(), vec![base; 5])
        })
        .collect();
    let ligas = (1u8..)
        .zip([
            ("serie-a", Some(0)),
            ("serie-b", Some(0)),
            ("serie-c", None),
            ("serie-d", None),
        ])
        .map(|(divisao, (id, fase))| {
            let liga = RankedLeague {
                comp_id: id.to_owned(),
                fase,
            };
            (divisao, liga)
        })
        .collect();
    // a primeira Copa do Mundo apos o ano-base e as seguintes
    let copas = (2030u16..2080).step_by(4).filter(|&c| c >= ano);
    Calendario {
        // a ordem das definicoes e a prioridade na alocacao das janelas
        competicoes: competicoes.iter().map(|d| d.id.clone()).collect(),
        virada: Some(dia(12, 31)),
        ranking_cbf: ids.to_vec(),
        conmebol: ids.iter().take(CONMEBOL).cloned().collect(),
        continental_reserve: PRELIMINARES
            .iter()
            .chain(&GRUPOS_CONTINENTAIS)
            .chain(&MATA_MATA_CONTINENTAL)
            .chain(&SEMI_SUL_AMERICANA)
            .chain(&[FINAL_SUL_AMERICANA, FINAL_LIBERTADORES])
            .map(|&(m, d)| dia(m, d))
            .collect(),
        // janelas de amistosos; as datas das eliminatorias ficam fora delas
        fifa_windows: [
            ((3, 18), (3, 28)),
            ((9, 1), (9, 9)),
            ((10, 6), (10, 14)),
            ((11, 3), (11, 11)),
        ]
        .map(|(i, f)| FifaWindow {
            start: dia(i.0, i.1),
            end: dia(f.0, f.1),
        })
        .to_vec(),
        world_cup_windows: copas
            .map(|year| WorldCupWindow {
                year,
                start: dia(6, 8),
                end: dia(7, 8),
            })
            .collect(),
        continental: Some(ContinentalSlotRule {
            liga: "serie-a".to_owned(),
            fase: 0,
            // regulamento de 2026: o campeao da Copa do Brasil e os 4
            // primeiros da liga nos grupos, os 2 seguintes na 2a fase e 6 na
            // Sul-Americana
            libertadores_grupos: 4,
            libertadores_previa: 2,
            sul_americana: 6,
            copas: vec![ContinentalCup {
                comp_id: "copa-do-brasil".to_owned(),
                grupos: 1,
                previa: 0,
            }],
            reputacao_libertadores: 200,
            reputacao_sul_americana: 100,
        }),
        cbf: Some(CbfRankingSetup {
            regras: "padrao".to_owned(),
            ligas,
            copa: "copa-do-brasil".to_owned(),
            pontos,
        }),
        // o `new_game` as preenche com as ligas dos paises ativos
        tabelas_continentais: BTreeMap::new(),
    }
}

// --- blocos das definicoes ----------------------------------------------

/// As posicoes `from_rank..=to_rank` da fase `stage_idx` de `comp_id`.
pub(crate) fn de(comp_id: &str, stage_idx: u8, from_rank: u16, to_rank: u16) -> EntrySource {
    EntrySource::FromOutcome {
        comp_id: comp_id.to_owned(),
        stage_idx,
        from_rank,
        to_rank,
    }
}

fn estadual_de(state: &str, slots: u16) -> EntrySource {
    EntrySource::StateQualifiers {
        state: state.to_owned(),
        slots,
    }
}

fn fatia(from_pos: u16, to_pos: u16) -> EntrySource {
    EntrySource::Participants { from_pos, to_pos }
}

fn ranking(count: u16) -> EntrySource {
    EntrySource::CbfRanking {
        from_rank: 1,
        count,
        exclude_comp: None,
    }
}

/// Fase de pontos com o desempate padrao do sample e as `zonas`.
pub(crate) fn liga(
    entrada: EntrySource,
    turnos: Turnos,
    zonas: &[(u16, u16, &str, ZoneKind)],
) -> LeagueDef {
    use Tiebreaker::{
        DrawLot, FewestRedCards, FewestYellowCards, GoalDiff, GoalsFor, HeadToHead, Points, Wins,
    };
    LeagueDef {
        entrada,
        turnos,
        datas: Vec::new(),
        pontos: PointsDef::default(),
        desempates: vec![
            Points,
            Wins,
            GoalDiff,
            GoalsFor,
            HeadToHead,
            FewestRedCards,
            FewestYellowCards,
            DrawLot,
        ],
        zonas: zonas
            .iter()
            .map(|&(from_pos, to_pos, label, kind)| ZoneDef {
                from_pos,
                to_pos,
                label: label.to_owned(),
                kind,
            })
            .collect(),
        premios: Vec::new(),
        folga_prevista: false,
        zera_pontos: true,
    }
}

/// `grupos` grupos com a `liga` de cada um.
pub(crate) fn grupos(grupos: u16, liga: LeagueDef, pareamento: Pairing) -> StageDef {
    StageDef::Groups(GroupsDef {
        liga,
        grupos,
        restricao: GroupConstraint::default(),
        pareamento,
        classificacao_geral: false,
    })
}

/// Chave com o melhor de campanha decidindo em casa.
pub(crate) fn chave(entrada: EntrySource, jogos: LegMode) -> EliminationDef {
    EliminationDef {
        entrada,
        jogos,
        mando: HomeRule::BetterSeed,
        sorteio: DrawConstraint::Seeded,
        datas: Vec::new(),
    }
}

/// Final em sede neutra.
fn final_neutra(entrada: EntrySource, data: DiaDoAno) -> StageDef {
    StageDef::Final(EliminationDef {
        entrada,
        jogos: LegMode::Single,
        mando: HomeRule::NeutralVenue {
            stadium: SEDE_NEUTRA.to_owned(),
        },
        sorteio: DrawConstraint::Open,
        datas: vec![data],
    })
}

fn janela(inicio: (u8, u8), fim: (u8, u8), preferred: PreferredWeekday) -> Option<ScheduleWindow> {
    Some(ScheduleWindow {
        start: dia(inicio.0, inicio.1),
        end: dia(fim.0, fim.1),
        preferred,
        min_gap_days: 3,
    })
}

/// Uma definicao sem fim de vigencia, sem VAR nem renovacao.
fn definicao(
    id: &str,
    nome: &str,
    ano: u16,
    participantes: &[String],
    fases: Vec<StageDef>,
) -> CompetitionDef {
    CompetitionDef {
        id: id.to_owned(),
        nome: nome.to_owned(),
        regras: "padrao".to_owned(),
        participantes: participantes.to_vec(),
        estado: None,
        serie: None,
        renovacao: None,
        valid_from: ano,
        valid_until: None,
        var_disponivel: false,
        var_padrao_ativo: false,
        impedimento_semiautomatico: false,
        var_revisa_escanteio: false,
        window: None,
        world_cup_pause: false,
        exclude_continental: false,
        virada: None,
        divisao: None,
        fases,
    }
}

fn com_var(mut def: CompetitionDef) -> CompetitionDef {
    def.var_disponivel = true;
    def.var_padrao_ativo = true;
    def
}

/// O formato de `serie` que vale de `de_ano` a `ate`.
pub(crate) fn formato(
    mut def: CompetitionDef,
    serie: &str,
    de_ano: u16,
    ate: Option<u16>,
) -> CompetitionDef {
    def.serie = (def.id != serie).then(|| serie.to_owned());
    def.valid_from = de_ano;
    def.valid_until = ate;
    def
}

fn faixa(ids: &[String], de: usize, ate: usize) -> Result<&[String], BuilderError> {
    ids.get(de..ate)
        .ok_or(BuilderError::Interno("clubes insuficientes"))
}

// --- competicoes --------------------------------------------------------

/// Todas as competicoes, na ordem de prioridade do calendario. Os
/// `participantes` dos formatos futuros so reservam o numero de vagas: a virada
/// os troca pela `renovacao`.
fn competicoes(
    mundo: &Mundo,
    ids: &[String],
    ano: u16,
) -> Result<Vec<CompetitionDef>, BuilderError> {
    let mut defs = vec![
        supercopa(ids, ano)?,
        recopa(ids, ano)?,
        libertadores(ano),
        sul_americana(ano),
    ];
    defs.extend(continentais_globais(ano));
    defs.extend([mundial(ano)]);
    for (uf, _) in UFS {
        defs.push(estadual(mundo, uf, ano));
    }
    defs.extend(copas_do_brasil(ids, ano)?);
    defs.extend(regionais(mundo, ano)?);
    defs.extend([serie_a(ids, ano)?, serie_b(ids, ano)?]);
    defs.extend(series_c(ids, ano)?);
    defs.extend(series_d(ids, ano)?);
    defs.extend(competicoes_de_selecoes(ano));
    defs.extend(super_mundial(ano));
    Ok(defs)
}

fn supercopa(ids: &[String], ano: u16) -> Result<CompetitionDef, BuilderError> {
    let mut def = definicao(
        "supercopa-rei",
        "Supercopa Rei",
        ano,
        faixa(ids, 0, 2)?,
        vec![final_neutra(EntrySource::Fixed(2), dia(1, 9))],
    );
    // o campeao da copa antes: na dobradinha a segunda vaga vai ao vice da liga
    def.renovacao = Some(EntrySource::Combined(vec![
        de("copa-do-brasil", 8, 1, 1),
        de("serie-a", 0, 1, 1),
    ]));
    Ok(def)
}

fn datas(lista: &[(u8, u8)]) -> Vec<DiaDoAno> {
    lista.iter().map(|&(m, d)| dia(m, d)).collect()
}

fn brasileiros(from_pos: u16, to_pos: u16) -> EntrySource {
    EntrySource::ContinentalQualifiers { from_pos, to_pos }
}

/// Story 20.1: `count` vagas da `confederacao`, as posicoes `de..=ate` das ligas
/// ativas dela antes dos gerados a partir de `from_rank`.
fn classificados(
    confederacao: Confederation,
    (de, ate): (u16, u16),
    from_rank: u16,
    count: u16,
) -> EntrySource {
    EntrySource::ConfederationQualifiers {
        confederacao,
        from_pos: de,
        to_pos: ate,
        from_rank,
        count,
    }
}

const LIGA_DOS_CAMPEOES: &str = "liga-dos-campeoes";
const LIGA_EUROPA: &str = "liga-europa";
/// A fase da final da Liga dos Campeoes (grupos, oitavas, quartas, semifinal,
/// final).
const FINAL_CAMPEOES: u8 = 4;
/// As finais dos campeoes das outras confederacoes, com a data.
const FINAIS_CONTINENTAIS: [(Confederation, &str, &str, (u8, u8)); 3] = [
    (
        Confederation::Concacaf,
        "liga-concacaf",
        "Liga dos Campeões da Concacaf",
        (10, 17),
    ),
    (
        Confederation::Caf,
        "liga-caf",
        "Liga dos Campeões da CAF",
        (10, 24),
    ),
    (
        Confederation::Afc,
        "liga-afc",
        "Liga dos Campeões da AFC",
        (10, 31),
    ),
];

/// Terças de fevereiro e março da fase de grupos das copas continentais de
/// [`copa_continental`], antes da Data FIFA de março.
const GRUPOS_CAMPEOES: [(u8, u8); 6] = [(2, 2), (2, 9), (2, 16), (2, 23), (3, 2), (3, 9)];
/// As datas de cada mata-mata de [`copa_continental`], da final para trás:
/// final, semifinal, quartas e oitavas (ida e volta), as oitavas logo depois da
/// Data FIFA de março.
const MATA_MATA_CAMPEOES: [&[(u8, u8)]; 4] = [
    &[(5, 29)],
    &[(4, 27), (5, 4)],
    &[(4, 13), (4, 20)],
    &[(3, 30), (4, 6)],
];

/// Story 20.1 (frente M2): a copa continental da `confederacao` com `clubes`
/// vagas (32, 16, 8, 4 ou 2): as 4 primeiras posições de cada liga de elite
/// ativa dela, pela ordem do coeficiente, e os clubes gerados nas que sobram.
/// Com 32 ou 16 (frente CT), grupos de 4 como na Libertadores e na Liga dos
/// Campeões (8 ou 4 grupos) em fevereiro e março, os 2 primeiros seguem;
/// depois oitavas (com 32), quartas e semifinal em ida e volta e a final
/// única em maio, antes do fim das ligas europeias, com o mando `final_`.
pub(crate) fn copa_continental(
    id: &str,
    nome: &str,
    confederacao: Confederation,
    clubes: u16,
    ano: u16,
    final_: HomeRule,
) -> CompetitionDef {
    copa_continental_das_posicoes(id, nome, confederacao, (1, 4), clubes, ano, final_)
}

/// [`copa_continental`] com as posicoes `de..=ate` de cada liga de elite (a
/// Sul-Americana e a Liga Europa, as seguintes as da copa principal).
pub(crate) fn copa_continental_das_posicoes(
    id: &str,
    nome: &str,
    confederacao: Confederation,
    posicoes: (u16, u16),
    clubes: u16,
    ano: u16,
    final_: HomeRule,
) -> CompetitionDef {
    let mut fases = Vec::new();
    let mut n = clubes;
    if n >= 16 {
        let seguinte = if n == 32 {
            "Oitavas de final"
        } else {
            "Quartas de final"
        };
        let mut tabela = liga(
            classificados(confederacao, posicoes, 1, n),
            Turnos::TurnoEReturno,
            &[(1, 2, seguinte, ZoneKind::Qualification)],
        );
        tabela.datas = datas(&GRUPOS_CAMPEOES);
        // grupos de 4: os 2 primeiros de cada um seguem
        fases.push(grupos(n / 4, tabela, Pairing::IntraGroup));
        n /= 2;
    }
    // da fase anterior, ou das ligas na primeira
    let entrada = |fases: &[StageDef], n: u16| match fases.len() {
        0 => classificados(confederacao, posicoes, 1, n),
        f => de(id, u8::try_from(f - 1).unwrap_or(0), 1, n),
    };
    while n > 2 {
        let rodada = (n / 4).trailing_zeros() as usize;
        let mut c = chave(entrada(&fases, n), LegMode::TwoLegs);
        c.datas = MATA_MATA_CAMPEOES
            .get(rodada + 1)
            .map_or_else(Vec::new, |d| datas(d));
        fases.push(StageDef::Playoff(c));
        n /= 2;
    }
    fases.push(StageDef::Final(EliminationDef {
        entrada: entrada(&fases, 2),
        jogos: LegMode::Single,
        mando: final_,
        sorteio: DrawConstraint::Open,
        datas: datas(MATA_MATA_CAMPEOES[0]),
    }));
    definicao(id, nome, ano, &[], fases)
}

/// Frente LB: a Libertadores (`lib` `None`) ou a Sul-Americana ligada a
/// Libertadores `lib` do gerador do Brasfoot, pelo regulamento de 2026 sem as
/// fases preliminares (a base so traz as posicoes de cada liga, nao as vagas
/// por pais): 32 clubes das posicoes `posicoes` das ligas de elite em 8
/// grupos de 4, em fevereiro e marco. Na Libertadores os 2 primeiros vao as
/// oitavas e o 3o aos playoffs da Sul-Americana; na Sul-Americana o 1o vai
/// as oitavas e o 2o aos playoffs contra os 3os da Libertadores, nas datas
/// das oitavas dela. Oitavas, quartas e semifinal em ida e volta e final
/// unica na `sede` neutra (a da Sul-Americana uma semana antes).
pub(crate) fn copa_conmebol(
    id: &str,
    nome: &str,
    posicoes: (u16, u16),
    lib: Option<&str>,
    ano: u16,
    sede: HomeRule,
) -> CompetitionDef {
    let entrada = classificados(Confederation::Conmebol, posicoes, 1, 32);
    // oitavas, quartas e semifinal da Libertadores (ida e volta)
    let lib_datas: Vec<(u8, u8)> = MATA_MATA_CAMPEOES[1..]
        .iter()
        .rev()
        .flat_map(|d| d.iter().copied())
        .collect();
    let fases = match lib {
        None => {
            let mut fases = vec![grupos_conmebol(
                entrada,
                &GRUPOS_CAMPEOES,
                &[
                    (1, 2, "Oitavas de final", ZoneKind::Qualification),
                    (3, 3, "Playoffs da Sul-Americana", ZoneKind::Qualification),
                ],
            )];
            fases.extend(mata_mata_conmebol(
                id,
                1,
                de(id, 0, 1, 16),
                &lib_datas,
                MATA_MATA_CAMPEOES[0].first().copied(),
                sede,
            ));
            fases
        }
        Some(lib) => {
            let mut fases = vec![
                // nos dias dos grupos da Libertadores: as entradas das duas
                // (posicoes diferentes das ligas) nunca se cruzam
                grupos_conmebol(
                    entrada,
                    &GRUPOS_CAMPEOES,
                    &[
                        (1, 1, "Oitavas de final", ZoneKind::Qualification),
                        (2, 2, "Playoffs", ZoneKind::Qualification),
                    ],
                ),
                playoffs_sul_americana(id, lib, 0, &lib_datas[..2]),
            ];
            // as oitavas e as quartas nas datas das quartas e da semifinal
            // da Libertadores, a semifinal em maio
            let mut datas_ = lib_datas[2..].to_vec();
            datas_.extend(SEMI_SUL_AMERICANA_CAMPEOES);
            fases.extend(mata_mata_conmebol(
                id,
                2,
                EntrySource::Combined(vec![de(id, 0, 1, 8), de(id, 1, 1, 8)]),
                &datas_,
                Some(FINAL_SUL_AMERICANA_CAMPEOES),
                sede,
            ));
            fases
        }
    };
    definicao(id, nome, ano, &[], fases)
}

/// A semifinal e a final da Sul-Americana de [`copa_conmebol`].
const SEMI_SUL_AMERICANA_CAMPEOES: [(u8, u8); 2] = [(5, 11), (5, 18)];
const FINAL_SUL_AMERICANA_CAMPEOES: (u8, u8) = (5, 22);

/// Story 20.1: as continentais das outras confederacoes, no ano civil e em
/// datas de meio de semana fora das da Libertadores. A Uefa tem a Liga dos
/// Campeoes (32 clubes: os 4 primeiros de cada liga ativa, pela ordem do
/// coeficiente; 8 grupos de 4 em fevereiro e março, oitavas, quartas e
/// semifinal em ida e volta e final em maio, antes do fim das ligas europeias) e a Liga Europa
/// (os quintos, final unica); as demais, uma final entre os campeoes. Sem
/// liga ativa, entram os clubes gerados (o `new_game` gera os que faltam).
fn continentais_globais(ano: u16) -> Vec<CompetitionDef> {
    let uefa = Confederation::Uefa;
    let mut defs = vec![
        copa_continental(
            LIGA_DOS_CAMPEOES,
            "Liga dos Campeões",
            uefa,
            32,
            ano,
            HomeRule::NeutralVenue {
                stadium: SEDE_NEUTRA.to_owned(),
            },
        ),
        definicao(
            LIGA_EUROPA,
            "Liga Europa",
            ano,
            &[],
            vec![final_neutra(classificados(uefa, (5, 5), 33, 2), dia(5, 22))],
        ),
    ];
    for (confederacao, id, nome, (m, d)) in FINAIS_CONTINENTAIS {
        defs.push(definicao(
            id,
            nome,
            ano,
            &[],
            vec![final_neutra(
                classificados(confederacao, (1, 1), 1, 2),
                dia(m, d),
            )],
        ));
    }
    defs
}

/// O campeao de cada final de [`FINAIS_CONTINENTAIS`].
fn campeoes_das_finais() -> impl Iterator<Item = EntrySource> {
    FINAIS_CONTINENTAIS
        .into_iter()
        .map(|(_, id, ..)| de(id, 0, 1, 1))
}

/// Frente LB: os desempates da fase de grupos da Conmebol (regulamento de
/// 2026, art. 2.4.2): pontos; confronto direto (pontos, saldo e gols entre os
/// empatados); saldo; gols; menos vermelhos; menos amarelos; sorteio. Sem gol
/// fora de casa e sem ranking da Conmebol.
pub(crate) fn desempates_conmebol(liga: &mut LeagueDef) {
    use Tiebreaker::{
        DrawLot, FewestRedCards, FewestYellowCards, GoalDiff, GoalsFor, HeadToHead, Points,
    };
    liga.desempates = vec![
        Points,
        HeadToHead,
        GoalDiff,
        GoalsFor,
        FewestRedCards,
        FewestYellowCards,
        DrawLot,
    ];
}

/// Frente LB: a fase de grupos das continentais da Conmebol: 32 clubes em 8
/// grupos de 4, turno e returno; os 2 primeiros vao as oitavas (ou aos
/// playoffs, na Sul-Americana) e, com `terceiro`, o 3o vai a ela.
pub(crate) fn grupos_conmebol(
    entrada: EntrySource,
    datas_: &[(u8, u8)],
    zonas: &[(u16, u16, &str, ZoneKind)],
) -> StageDef {
    let mut tabela = liga(entrada, Turnos::TurnoEReturno, zonas);
    desempates_conmebol(&mut tabela);
    tabela.datas = datas(datas_);
    grupos(8, tabela, Pairing::IntraGroup)
}

/// Frente LB: o mata-mata das continentais da Conmebol a partir das
/// `oitavas` (16 clubes, os de melhor campanha primeiro): oitavas com o
/// melhor de cada confronto vindo da metade de cima (o 1o do grupo pega um
/// 2o, ou o vencedor do playoff na Sul-Americana) e mandando a volta;
/// quartas e semifinal em ida e volta pela chave, com a volta na casa da
/// melhor campanha; final em jogo unico na `sede` neutra. Empate no agregado
/// vai direto aos penaltis: nao ha gol fora de casa ([`LegMode`]).
/// `primeira` e o indice da fase das oitavas; `datas_` traz as 6 datas de
/// ida e volta e `final_` a da final.
pub(crate) fn mata_mata_conmebol(
    id: &str,
    primeira: u8,
    oitavas: EntrySource,
    datas_: &[(u8, u8)],
    final_: Option<(u8, u8)>,
    sede: HomeRule,
) -> Vec<StageDef> {
    let mut fases = Vec::new();
    let mut entrada = oitavas;
    for (k, ida_e_volta) in datas_.chunks(2).enumerate() {
        let mut c = chave(entrada, LegMode::TwoLegs);
        if k == 0 {
            c.sorteio = DrawConstraint::TwoPots;
        }
        c.datas = datas(ida_e_volta);
        fases.push(StageDef::Playoff(c));
        let n = 8 >> k;
        let fase = primeira + u8::try_from(k).unwrap_or(0);
        entrada = de(id, fase, 1, n);
    }
    fases.push(StageDef::Final(EliminationDef {
        entrada,
        jogos: LegMode::Single,
        mando: sede,
        sorteio: DrawConstraint::Open,
        datas: final_.map(|(m, d)| vec![dia(m, d)]).unwrap_or_default(),
    }));
    fases
}

/// A sede neutra das finais do sample.
fn sede_neutra() -> HomeRule {
    HomeRule::NeutralVenue {
        stadium: SEDE_NEUTRA.to_owned(),
    }
}

/// Frente LB, regulamento de 2026 (`Docs/regulamento-libertadores.md`) sem
/// os campeoes da edicao anterior (o motor nao tem vaga por titulo de outra
/// temporada): 1a fase com 6 estrangeiros (3 confrontos), 2a fase com os 3
/// vencedores, 2 brasileiros e 11 estrangeiros (8 confrontos), 3a fase com os
/// 8 vencedores (4 confrontos; os perdedores vao aos grupos da
/// Sul-Americana), todas em ida e volta; grupos com 5 brasileiros, 23
/// estrangeiros e os 4 da 3a fase, 8 grupos de 4 (o 3o vai aos playoffs da
/// Sul-Americana); oitavas, quartas e semifinal em ida e volta e final unica
/// em sede neutra. Os estrangeiros sao das ligas ativas da Conmebol e, nas
/// vagas que sobram, os gerados (classificacao sorteada 1 a 40).
fn libertadores(ano: u16) -> CompetitionDef {
    let id = "libertadores";
    let conmebol = Confederation::Conmebol;
    // 1a e 2a fase: sorteio entre o pote de cima (que manda a volta) e o de
    // baixo; a 3a cruza os vencedores pela chave
    let fase = |entrada, datas_: &[(u8, u8)], sorteio| {
        let mut c = chave(entrada, LegMode::TwoLegs);
        c.sorteio = sorteio;
        c.datas = datas(datas_);
        StageDef::Playoff(c)
    };
    let potes = DrawConstraint::TwoPots;
    let mut fases = vec![
        fase(
            classificados(conmebol, (4, 4), 35, 6),
            &PRELIMINARES[..2],
            potes,
        ),
        fase(
            EntrySource::Combined(vec![
                brasileiros(6, 7),
                classificados(conmebol, (3, 3), 24, 11),
                de(id, 0, 1, 3),
            ]),
            &PRELIMINARES[2..4],
            potes,
        ),
        fase(de(id, 1, 1, 8), &PRELIMINARES[4..], DrawConstraint::Seeded),
        grupos_conmebol(
            EntrySource::Combined(vec![
                brasileiros(1, 5),
                classificados(conmebol, (1, 2), 1, 23),
                de(id, 2, 1, 4),
            ]),
            &GRUPOS_CONTINENTAIS,
            &[
                (1, 2, "Oitavas de final", ZoneKind::Qualification),
                (3, 3, "Playoffs da Sul-Americana", ZoneKind::Qualification),
            ],
        ),
    ];
    fases.extend(mata_mata_conmebol(
        id,
        4,
        de(id, 3, 1, 16),
        &MATA_MATA_CONTINENTAL,
        Some(FINAL_LIBERTADORES),
        sede_neutra(),
    ));
    definicao(id, "Copa Libertadores", ano, &[], fases)
}

/// Frente LB, regulamento de 2026 sem a 1a fase (os confrontos entre clubes
/// do mesmo pais fora do Brasil e da Argentina): grupos com 6 brasileiros, 22
/// estrangeiros e os 4 perdedores da 3a fase da Libertadores, 8 grupos de 4;
/// o 1o vai as oitavas e o 2o aos playoffs contra os 3os dos grupos da
/// Libertadores (o 2o manda a volta); oitavas (1o x vencedor do playoff),
/// quartas e semifinal em ida e volta e final unica em sede neutra.
fn sul_americana(ano: u16) -> CompetitionDef {
    let id = "sul-americana";
    let mut fases = vec![grupos_conmebol(
        EntrySource::Combined(vec![
            brasileiros(8, 13),
            classificados(Confederation::Conmebol, (5, 8), 41, 22),
            de("libertadores", 2, 5, 8),
        ]),
        &GRUPOS_CONTINENTAIS,
        &[
            (1, 1, "Oitavas de final", ZoneKind::Qualification),
            (2, 2, "Playoffs", ZoneKind::Qualification),
        ],
    )];
    fases.push(playoffs_sul_americana(
        id,
        "libertadores",
        3,
        &MATA_MATA_CONTINENTAL[..2],
    ));
    let mut datas_ = MATA_MATA_CONTINENTAL[2..].to_vec();
    datas_.extend(SEMI_SUL_AMERICANA);
    fases.extend(mata_mata_conmebol(
        id,
        2,
        EntrySource::Combined(vec![de(id, 0, 1, 8), de(id, 1, 1, 8)]),
        &datas_,
        Some(FINAL_SUL_AMERICANA),
        sede_neutra(),
    ));
    definicao(id, "Copa Sul-Americana", ano, &[], fases)
}

/// Frente LB: os playoffs da Sul-Americana `id` (fase 1): os 2os dos grupos
/// dela contra os 3os dos grupos da Libertadores `lib` (fase `grupos_lib`),
/// em ida e volta; o 2o da Sul-Americana (que vem antes na entrada) manda a
/// volta, e o cruzamento e fixo pela campanha (1 x ultimo).
pub(crate) fn playoffs_sul_americana(
    id: &str,
    lib: &str,
    grupos_lib: u8,
    datas_: &[(u8, u8)],
) -> StageDef {
    let mut c = chave(
        EntrySource::Combined(vec![de(id, 0, 9, 16), de(lib, grupos_lib, 17, 24)]),
        LegMode::TwoLegs,
    );
    c.datas = datas(datas_);
    StageDef::Playoff(c)
}

/// Chave em campo neutro, cruzada pela ordem de entrada.
fn neutra(entrada: EntrySource, datas_: &[(u8, u8)]) -> EliminationDef {
    EliminationDef {
        entrada,
        jogos: LegMode::Single,
        mando: HomeRule::NeutralVenue {
            stadium: SEDE_NEUTRA.to_owned(),
        },
        sorteio: DrawConstraint::Seeded,
        datas: datas(datas_),
    }
}

/// Anual, em dezembro: os campeoes da Concacaf, Caf, Afc e Ofc se enfrentam e
/// os 2 vencedores pegam o da Libertadores e o da Liga dos Campeoes, que so se
/// cruzam na final. A Ofc nao tem continental: vai o campeao da liga ativa ou o
/// melhor gerado.
fn mundial(ano: u16) -> CompetitionDef {
    let id = "mundial-de-clubes";
    let repescagem = neutra(
        EntrySource::Combined(
            campeoes_das_finais()
                .chain([classificados(Confederation::Ofc, (1, 1), 1, 1)])
                .collect(),
        ),
        &[(12, 9)],
    );
    let decisao = neutra(
        EntrySource::Combined(vec![
            de("libertadores", FASE_FINAL_LIBERTADORES, 1, 1),
            de(LIGA_DOS_CAMPEOES, FINAL_CAMPEOES, 1, 1),
            de(id, 0, 1, 2),
        ]),
        &[(12, 12), (12, 16)],
    );
    definicao(
        id,
        "Mundial de Clubes",
        ano,
        &[],
        vec![StageDef::Playoff(repescagem), StageDef::Knockout(decisao)],
    )
}

/// Quadrienal, em novembro: os dois finalistas da Libertadores e da Liga dos
/// Campeoes, o campeao da Liga Europa e os da Concacaf, Caf e Afc em mata-mata
/// de 8.
fn super_mundial(ano: u16) -> Vec<CompetitionDef> {
    let serie = "super-mundial";
    ciclo(ano, &[2029, 2033, 2037])
        .into_iter()
        .map(|(de_ano, ate, joga)| {
            let fases = if joga {
                let entrada = EntrySource::Combined(
                    [
                        de("libertadores", FASE_FINAL_LIBERTADORES, 1, 2),
                        de(LIGA_DOS_CAMPEOES, FINAL_CAMPEOES, 1, 2),
                        de(LIGA_EUROPA, 0, 1, 1),
                    ]
                    .into_iter()
                    .chain(campeoes_das_finais())
                    .collect(),
                );
                vec![StageDef::Knockout(neutra(
                    entrada,
                    &[(11, 18), (11, 21), (11, 25)],
                ))]
            } else {
                Vec::new()
            };
            let def = definicao(
                &format!("{serie}-{de_ano}"),
                "Super Mundial de Clubes",
                de_ano,
                &[],
                fases,
            );
            formato(def, serie, de_ano, ate)
        })
        .collect()
}

/// Os campeoes da Libertadores e da Sul-Americana do ano anterior, em ida e
/// volta; no ano-base, os dois primeiros do ranking.
fn recopa(ids: &[String], ano: u16) -> Result<CompetitionDef, BuilderError> {
    let mut decisao = chave(EntrySource::Fixed(2), LegMode::TwoLegs);
    decisao.datas = datas(&[(2, 3), (2, 24)]);
    let mut def = definicao(
        "recopa",
        "Recopa Sul-Americana",
        ano,
        faixa(ids, 0, 2)?,
        vec![StageDef::Final(decisao)],
    );
    def.renovacao = Some(EntrySource::Combined(vec![
        de("libertadores", FASE_FINAL_LIBERTADORES, 1, 1),
        de("sul-americana", FASE_FINAL_SUL_AMERICANA, 1, 1),
    ]));
    Ok(def)
}

/// Com 8 clubes, turno unico e mata-mata dos 4 (11 datas). Com mais, grupos de
/// 5 ou 6 cruzados (5 ou 6 datas) para caber na mesma janela: 2 grupos levam
/// 2 cada a semifinal; os 4 do paulista levam 2 cada as quartas, em jogo unico.
fn estadual(mundo: &Mundo, uf: &str, ano: u16) -> CompetitionDef {
    let participantes: Vec<String> = mundo
        .clubes
        .iter()
        .filter(|c| c.estado.as_deref() == Some(uf))
        .map(|c| c.id.clone())
        .collect();
    let vagas = u16::try_from(participantes.len()).unwrap_or(0);
    let id = format!("estadual-{}", uf.to_ascii_lowercase());
    let ida_e_volta = |entrada| StageDef::Knockout(chave(entrada, LegMode::TwoLegs));
    let em_grupos = |quantos, proxima| {
        let zona = [(1, 2, proxima, ZoneKind::Qualification)];
        let turno = liga(EntrySource::Fixed(vagas), Turnos::Unico, &zona);
        grupos(quantos, turno, Pairing::CrossGroup)
    };
    let fases = match vagas {
        ..=8 => {
            let zona = [(1, 4, "Semifinal", ZoneKind::Qualification)];
            let turno = liga(EntrySource::Fixed(vagas), Turnos::Unico, &zona);
            vec![StageDef::League(turno), ida_e_volta(de(&id, 0, 1, 4))]
        }
        9..=12 => vec![em_grupos(2, "Semifinal"), ida_e_volta(de(&id, 0, 1, 4))],
        _ => vec![
            em_grupos(4, "Quartas"),
            StageDef::Playoff(chave(de(&id, 0, 1, 8), LegMode::Single)),
            ida_e_volta(de(&id, 1, 1, 4)),
        ],
    };
    let mut def = definicao(
        &id,
        &format!("Campeonato Estadual {uf}"),
        ano,
        &participantes,
        fases,
    );
    def.estado = Some(uf.to_owned());
    // de janeiro ao fim de marco, como o Paulista de 2025 (15/01 a 27/03,
    // tabela da FPF), e antes da Serie A
    def.window = janela((1, 11), (3, 22), PreferredWeekday::Any);
    def
}

/// Os 20 da Serie A da temporada que comeca.
fn nova_serie_a() -> Vec<EntrySource> {
    vec![
        de("serie-a", 0, 1, 16),
        de("serie-b", 0, 1, 2),
        de("serie-b", 1, 1, 2),
    ]
}

/// Os 20 da Serie B: rebaixados da A, quem ficou (perdedores do playoff e o
/// meio da tabela) e os promovidos da C.
fn nova_serie_b() -> Vec<EntrySource> {
    vec![
        de("serie-a", 0, 17, 20),
        de("serie-b", 1, 3, 4),
        de("serie-b", 0, 7, 16),
        de("serie-c", 1, 1, 4),
    ]
}

/// Os 28 da Serie C de 2028 em diante.
fn nova_serie_c() -> Vec<EntrySource> {
    vec![
        de("serie-b", 0, 17, 20),
        de("serie-c", 1, 5, 8),
        de("serie-c", 0, 9, 22),
        de("serie-d", 1, 1, 4),
        de("serie-d", 2, 1, 2),
    ]
}

fn serie_a(ids: &[String], ano: u16) -> Result<CompetitionDef, BuilderError> {
    use ZoneKind::{Qualification, Relegation};
    let zonas = [
        (1, 4, "Libertadores", Qualification),
        (5, 5, "Pre-Libertadores", Qualification),
        (6, 13, "Sul-Americana", Qualification),
        (17, 20, "Rebaixamento", Relegation),
    ];
    let fase = liga(EntrySource::Fixed(20), Turnos::TurnoEReturno, &zonas);
    let mut def = com_var(definicao(
        "serie-a",
        "Brasileiro Série A",
        ano,
        faixa(ids, 0, 20)?,
        vec![StageDef::League(fase)],
    ));
    def.renovacao = Some(EntrySource::Combined(nova_serie_a()));
    // o estadual vem antes do Brasileiro (regra do usuario, 16/12/2026): a
    // Serie A abre no fim de marco, como a de 2025 (29/03, tabela da CBF)
    def.window = janela((3, 28), (12, 20), PreferredWeekday::Weekend);
    def.divisao = Some(1);
    def.world_cup_pause = true;
    Ok(def)
}

fn serie_b(ids: &[String], ano: u16) -> Result<CompetitionDef, BuilderError> {
    use ZoneKind::{Promotion, Qualification, Relegation};
    let zonas = [
        (1, 2, "Acesso", Promotion),
        (3, 6, "Playoff de acesso", Qualification),
        (17, 20, "Rebaixamento", Relegation),
    ];
    let fase = liga(EntrySource::Fixed(20), Turnos::TurnoEReturno, &zonas);
    // 3o x 6o e 4o x 5o
    let playoff = chave(de("serie-b", 0, 3, 6), LegMode::TwoLegs);
    let mut def = com_var(definicao(
        "serie-b",
        "Brasileiro Série B",
        ano,
        faixa(ids, 20, 40)?,
        vec![StageDef::League(fase), StageDef::Playoff(playoff)],
    ));
    def.renovacao = Some(EntrySource::Combined(nova_serie_b()));
    def.window = janela((3, 21), (12, 27), PreferredWeekday::Weekend);
    def.divisao = Some(2);
    Ok(def)
}

/// 2027 com 24 em turno unico; de 2028 em diante, 28 em 2 grupos de 14 e 6
/// rebaixados. Depois, quadrangulares e final.
fn series_c(ids: &[String], ano: u16) -> Result<[CompetitionDef; 2], BuilderError> {
    use ZoneKind::{Promotion, Qualification, Relegation};
    let nova = ano.saturating_add(1);
    let montar = |id: &str, primeira: StageDef, participantes: &[String]| {
        let quadrangular = liga(
            de(id, 0, 1, 8),
            Turnos::TurnoEReturno,
            &[(1, 2, "Acesso", Promotion)],
        );
        let mut def = definicao(
            id,
            "Brasileiro Série C",
            ano,
            participantes,
            vec![
                primeira,
                grupos(2, quadrangular, Pairing::IntraGroup),
                StageDef::Final(chave(de(id, 1, 1, 2), LegMode::TwoLegs)),
            ],
        );
        def.window = janela((4, 5), (12, 13), PreferredWeekday::Weekend);
        def.divisao = Some(3);
        def
    };
    let classificados = (1, 8, "Quadrangular", Qualification);
    let id = format!("serie-c-{ano}");
    let turno = liga(
        EntrySource::Fixed(24),
        Turnos::Unico,
        &[classificados, (23, 24, "Rebaixamento", Relegation)],
    );
    let antiga = montar(&id, StageDef::League(turno), faixa(ids, 40, 64)?);
    let dois_grupos = liga(
        EntrySource::Fixed(28),
        Turnos::Unico,
        &[
            (1, 4, "Quadrangular", Qualification),
            (12, 14, "Rebaixamento", Relegation),
        ],
    );
    let primeira = grupos(2, dois_grupos, Pairing::IntraGroup);
    let mut atual = montar("serie-c", primeira, faixa(ids, 40, 68)?);
    atual.renovacao = Some(EntrySource::Combined(nova_serie_c()));
    Ok([
        formato(antiga, "serie-c", ano, Some(ano)),
        formato(atual, "serie-c", nova, None),
    ])
}

/// 96 clubes em 16 grupos regionais, mata-mata de 64 e playoff dos eliminados
/// nas quartas. De 2028 em diante os `participantes` guardam antes os 68 das
/// Series A, B e C da temporada, so para a `renovacao` nao os repetir.
fn series_d(ids: &[String], ano: u16) -> Result<[CompetitionDef; 3], BuilderError> {
    use ZoneKind::Qualification;
    /// Clubes das Series A, B e C a partir de 2028.
    const ACIMA: u16 = 68;
    const VAGAS: u16 = 96;
    let montar = |id: &str, entrada: EntrySource, participantes: &[String]| {
        let zonas = [(1, 4, "Mata-mata", Qualification)];
        let fase = GroupsDef {
            liga: liga(entrada, Turnos::TurnoEReturno, &zonas),
            grupos: 16,
            restricao: GroupConstraint {
                max_per_state: Some(3),
                regional: true,
                potes: false,
            },
            pareamento: Pairing::IntraGroup,
            classificacao_geral: false,
        };
        let mut def = definicao(
            id,
            "Brasileiro Série D",
            ano,
            participantes,
            vec![
                StageDef::Groups(fase),
                StageDef::Knockout(chave(de(id, 0, 1, 64), LegMode::TwoLegs)),
                // os 4 eliminados nas quartas disputam mais 2 acessos
                StageDef::Playoff(chave(de(id, 1, 5, 8), LegMode::TwoLegs)),
            ],
        );
        def.window = janela((4, 5), (12, 13), PreferredWeekday::Weekend);
        def.divisao = Some(4);
        def
    };
    // `rebaixados`: as posicoes dos que caem da C na temporada que termina
    let renovacao = |primeiro: u16, ultimo: u16| {
        let rebaixados = ultimo - primeiro + 1;
        let playoff = 2;
        let estaduais = u16::try_from(UFS.len()).unwrap_or(0);
        let ficam = 24;
        let mut fontes = nova_serie_a();
        fontes.extend(nova_serie_b());
        fontes.extend(nova_serie_c());
        fontes.push(de("serie-c", 0, primeiro, ultimo));
        fontes.push(de("serie-d", 2, 3, 4));
        // antes dos remanescentes, que tem de onde repor quem ja entrou
        fontes.extend(UFS.iter().map(|(uf, _)| estadual_de(uf, 1)));
        fontes.push(de("serie-d", 1, 9, 32));
        fontes.push(ranking(VAGAS - rebaixados - playoff - estaduais - ficam));
        EntrySource::Combined(fontes)
    };
    let primeiro_ano = format!("serie-d-{ano}");
    let (segundo, terceiro) = (ano.saturating_add(1), ano.saturating_add(2));
    let inicial = montar(
        &primeiro_ano,
        EntrySource::Fixed(VAGAS),
        faixa(ids, 64, 160)?,
    );
    let reserva = faixa(ids, 0, usize::from(ACIMA + VAGAS))?;
    let entrada = || fatia(ACIMA + 1, ACIMA + VAGAS);
    let id_transicao = format!("serie-d-{segundo}");
    let mut transicao = montar(&id_transicao, entrada(), reserva);
    transicao.renovacao = Some(renovacao(23, 24));
    let mut atual = montar("serie-d", entrada(), reserva);
    atual.renovacao = Some(renovacao(23, 28));
    Ok([
        formato(inicial, "serie-d", ano, Some(ano)),
        formato(transicao, "serie-d", segundo, Some(segundo)),
        formato(atual, "serie-d", terceiro, None),
    ])
}

/// As 9 fases. Os `participantes` vem em blocos: os 20 da Serie A, os campeoes
/// e os demais do melhor para o pior.
fn copa_do_brasil(
    id: &str,
    ano: u16,
    participantes: &[String],
    campeoes: u16,
    primeira: u16,
) -> CompetitionDef {
    let total = u16::try_from(participantes.len()).unwrap_or(0);
    // a 2a fase junta os diretos aos vencedores da 1a
    let vencedores = primeira / 2;
    let primeiro_direto = 20 + campeoes + 1;
    let ultimo_direto = total.saturating_sub(primeira);
    let da_segunda = (ultimo_direto + 1 - primeiro_direto + vencedores) / 2;
    let fase = |entrada, jogos, datas: &[(u8, u8)]| {
        StageDef::Playoff(EliminationDef {
            entrada,
            jogos,
            mando: HomeRule::Draw,
            sorteio: DrawConstraint::Open,
            datas: datas.iter().map(|&(m, d)| dia(m, d)).collect(),
        })
    };
    use LegMode::{Single, TwoLegs};
    let fases = vec![
        fase(fatia(ultimo_direto + 1, total), Single, &[(2, 18)]),
        fase(
            EntrySource::Combined(vec![
                fatia(primeiro_direto, ultimo_direto),
                de(id, 0, 1, vencedores),
            ]),
            Single,
            &[(3, 4)],
        ),
        fase(
            EntrySource::Combined(vec![de(id, 1, 1, da_segunda), fatia(21, 20 + campeoes)]),
            Single,
            &[(3, 18)],
        ),
        fase(de(id, 2, 1, 24), Single, &[(4, 1)]),
        fase(
            EntrySource::Combined(vec![de(id, 3, 1, 12), fatia(1, 20)]),
            TwoLegs,
            &[(4, 22), (5, 13)],
        ),
        fase(de(id, 4, 1, 16), TwoLegs, &[(7, 15), (8, 5)]),
        fase(de(id, 5, 1, 8), TwoLegs, &[(8, 26), (9, 9)]),
        fase(de(id, 6, 1, 4), TwoLegs, &[(10, 14), (11, 4)]),
        final_neutra(de(id, 7, 1, 2), dia(12, 6)),
    ];
    com_var(definicao(id, "Copa do Brasil", ano, participantes, fases))
}

/// 126 clubes em 2027; 128, com o campeao da Sul-Sudeste, de 2028 em diante.
fn copas_do_brasil(ids: &[String], ano: u16) -> Result<[CompetitionDef; 2], BuilderError> {
    let nova = ano.saturating_add(1);
    let antiga = copa_do_brasil(
        &format!("copa-do-brasil-{ano}"),
        ano,
        faixa(ids, 0, 126)?,
        4,
        28,
    );
    let mut atual = copa_do_brasil("copa-do-brasil", nova, faixa(ids, 0, 128)?, 5, 34);
    let mut fontes = nova_serie_a();
    // campeoes das Series C e D e das copas regionais; nas regionais, quem ja
    // esta na lista cede a vaga ao seguinte
    fontes.extend([de("serie-c", 2, 1, 1), de("serie-d", 1, 1, 1)]);
    fontes.extend(["VERDE", "NORDESTE", "SUL-SUDESTE"].map(|c| estadual_de(c, 1)));
    fontes.extend(UFS.iter().map(|(uf, _)| estadual_de(uf, 1)));
    let usadas: u16 = fontes.iter().map(EntrySource::vagas).sum();
    fontes.push(ranking(128 - usadas));
    atual.renovacao = Some(EntrySource::Combined(fontes));
    Ok([
        formato(antiga, "copa-do-brasil", ano, Some(ano)),
        formato(atual, "copa-do-brasil", nova, None),
    ])
}

/// Uma copa regional: os melhores de cada estadual fora da Conmebol.
fn regional(
    mundo: &Mundo,
    id: &str,
    nome: &str,
    codigo: &str,
    ano: u16,
    cotas: &[(&str, u16)],
    fases: Vec<StageDef>,
) -> Result<CompetitionDef, BuilderError> {
    let mut participantes = Vec::new();
    for &(uf, vagas) in cotas {
        let da_uf = mundo
            .clubes
            .iter()
            .skip(CONMEBOL)
            .filter(|c| c.estado.as_deref() == Some(uf))
            .map(|c| c.id.clone())
            .take(usize::from(vagas));
        let antes = participantes.len();
        participantes.extend(da_uf);
        if participantes.len() - antes != usize::from(vagas) {
            return Err(BuilderError::Interno("UF sem clubes para a copa regional"));
        }
    }
    let mut def = definicao(id, nome, ano, &participantes, fases);
    // o codigo deixa a Copa do Brasil buscar o campeao pela classificacao
    def.estado = Some(codigo.to_owned());
    def.renovacao = Some(EntrySource::Combined(
        cotas.iter().map(|&(uf, n)| estadual_de(uf, n)).collect(),
    ));
    def.window = janela((3, 25), (6, 7), PreferredWeekday::Midweek);
    def.exclude_continental = true;
    Ok(def)
}

fn regionais(mundo: &Mundo, ano: u16) -> Result<[CompetitionDef; 3], BuilderError> {
    let classifica = |ultimo| [(1, ultimo, "Classificacao", ZoneKind::Qualification)];

    // 4 grupos de 5 cruzados, quartas em jogo unico, semi e final em dois
    let id = "copa-do-nordeste";
    let cruzados = liga(EntrySource::Fixed(20), Turnos::Unico, &classifica(2));
    let nordeste = regional(
        mundo,
        id,
        "Copa do Nordeste",
        "NORDESTE",
        ano,
        &[
            ("BA", 3),
            ("PE", 2),
            ("CE", 3),
            ("AL", 2),
            ("MA", 2),
            ("RN", 2),
            ("PB", 2),
            ("SE", 2),
            ("PI", 2),
        ],
        vec![
            grupos(4, cruzados, Pairing::CrossGroup),
            StageDef::Playoff(chave(de(id, 0, 1, 8), LegMode::Single)),
            StageDef::Knockout(chave(de(id, 1, 1, 4), LegMode::TwoLegs)),
        ],
    )?;

    // duas conferencias de 12 (Norte; Centro-Oeste com o ES) e a decisao
    let id = "copa-verde";
    let conferencia = |de_pos, ate| {
        let fase = liga(fatia(de_pos, ate), Turnos::Unico, &classifica(2));
        grupos(2, fase, Pairing::IntraGroup)
    };
    let semifinais = |origem| StageDef::Knockout(chave(de(id, origem, 1, 4), LegMode::Single));
    let verde = regional(
        mundo,
        id,
        "Copa Verde",
        "VERDE",
        ano,
        &[
            ("PA", 2),
            ("AM", 2),
            ("TO", 2),
            ("AC", 2),
            ("AP", 2),
            ("RO", 1),
            ("RR", 1),
            ("GO", 3),
            ("DF", 3),
            ("MT", 2),
            ("MS", 2),
            ("ES", 2),
        ],
        vec![
            conferencia(1, 12),
            conferencia(13, 24),
            semifinais(0),
            semifinais(1),
            StageDef::Final(chave(
                EntrySource::Combined(vec![de(id, 2, 1, 1), de(id, 3, 1, 1)]),
                LegMode::TwoLegs,
            )),
        ],
    )?;

    // 2 grupos de 6 cruzados, semi e final em dois
    let id = "copa-sul-sudeste";
    let cruzados = liga(EntrySource::Fixed(12), Turnos::Unico, &classifica(2));
    let sul = regional(
        mundo,
        id,
        "Copa Sul-Sudeste",
        "SUL-SUDESTE",
        ano,
        &[
            ("SP", 2),
            ("RJ", 2),
            ("MG", 2),
            ("RS", 2),
            ("PR", 2),
            ("SC", 2),
        ],
        vec![
            grupos(2, cruzados, Pairing::CrossGroup),
            StageDef::Knockout(chave(de(id, 0, 1, 4), LegMode::TwoLegs)),
        ],
    )?;
    Ok([nordeste, verde, sul])
}

#[cfg(test)]
#[path = "build/tests.rs"]
mod tests;

// --- selecoes: eliminatorias, torneios continentais e Copa do Mundo -------

/// Cada selecao joga pelo `id` da nacao. As eliminatorias rodam todo ano, antes
/// da Copa; torneios e Copa, de quatro em quatro anos, alternam definicoes da
/// mesma serie (a virada repete a ultima, entao a ultima e sempre a pausa).
fn competicoes_de_selecoes(ano: u16) -> Vec<CompetitionDef> {
    const FIFA: [(u8, u8); 6] = [(2, 12), (3, 5), (3, 26), (4, 16), (5, 7), (5, 21)];
    let nomes: [&str; 6] = ["Conmebol", "Uefa", "Concacaf", "Caf", "Afc", "Ofc"];
    let mut defs = Vec::new();
    let participantes = |lista: &[(&str, u8); 4]| -> Vec<String> {
        lista.iter().map(|&(id, _)| id.to_owned()).collect()
    };
    for ((_, c, lista), nome) in SELECOES.iter().zip(nomes) {
        let mut fase = liga(
            EntrySource::Fixed(4),
            Turnos::TurnoEReturno,
            &[(1, 2, "Copa do Mundo", ZoneKind::Qualification)],
        );
        fase.datas = FIFA.iter().map(|&(m, d)| dia(m, d)).collect();
        defs.push(definicao(
            &format!("eliminatorias-{c}"),
            &format!("Eliminatórias {nome}"),
            ano,
            &participantes(lista),
            vec![StageDef::League(fase)],
        ));
    }
    for ((_, c, lista), nome) in SELECOES.iter().zip(nomes) {
        let serie = format!("torneio-{c}");
        for (de_ano, ate, joga) in ciclo(ano, &[2028, 2032, 2036]) {
            let fases = if joga {
                let mut fase = chave(EntrySource::Fixed(4), LegMode::Single);
                fase.datas = vec![dia(6, 18), dia(6, 25)];
                vec![StageDef::Knockout(fase)]
            } else {
                Vec::new()
            };
            let def = definicao(
                &format!("{serie}-{de_ano}"),
                &format!("Torneio {nome}"),
                de_ano,
                &participantes(lista),
                fases,
            );
            defs.push(formato(def, &serie, de_ano, ate));
        }
    }
    let qualificadas = |c: &str, a, b| de(&format!("eliminatorias-{c}"), 0, a, b);
    for (de_ano, ate, joga) in ciclo(ano, &[2030, 2034, 2038]) {
        let id = format!("copa-do-mundo-{de_ano}");
        let fases = if joga {
            let vagas = EntrySource::Combined(vec![
                qualificadas("conmebol", 1, 2),
                qualificadas("uefa", 1, 2),
                qualificadas("concacaf", 1, 1),
                qualificadas("caf", 1, 1),
                qualificadas("afc", 1, 1),
                qualificadas("ofc", 1, 1),
            ]);
            let tabela = liga(
                vagas,
                Turnos::Unico,
                &[(1, 2, "Mata-mata", ZoneKind::Qualification)],
            );
            vec![
                grupos(2, tabela, Pairing::IntraGroup),
                StageDef::Knockout(chave(de(&id, 0, 1, 2), LegMode::Single)),
            ]
        } else {
            Vec::new()
        };
        let mut def = definicao(&id, "Copa do Mundo", de_ano, &[], fases);
        if joga {
            def.window = janela((6, 10), (7, 7), PreferredWeekday::Any);
        }
        defs.push(formato(def, "copa-do-mundo", de_ano, ate));
    }
    defs
}

/// As vigencias de uma serie de quatro em quatro anos desde `ano`: `(de, ate,
/// joga)`, cada ano de disputa seguido de uma pausa que vai ate o ano anterior
/// a proxima disputa; a pausa final nao tem fim.
pub(crate) fn ciclo(ano: u16, disputas: &[u16]) -> Vec<(u16, Option<u16>, bool)> {
    let mut vigencias = Vec::new();
    let mut cursor = ano;
    for &y in disputas.iter().filter(|&&y| y >= ano) {
        if y > cursor {
            vigencias.push((cursor, Some(y - 1), false));
        }
        vigencias.push((y, Some(y), true));
        cursor = y + 1;
    }
    vigencias.push((cursor, None, false));
    vigencias
}

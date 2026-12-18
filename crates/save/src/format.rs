//! O arquivo `.uaifoot`, nesta ordem:
//!
//! 1. [`MAGIC`];
//! 2. [`SaveHeader`] em `postcard`, sem compressao, para ser lido sem o corpo;
//! 3. `postcard(SimState)` seguido de `postcard(ReplayLog)`, os dois em um
//!    bloco LZ4 com o tamanho descomprimido prefixado (`u32` little-endian).
//!
//! O `content_hash` cobre so o `SimState`; o log e conferido pelo replay.
//!
//! Mudou o layout do cabecalho, do `SimState` ou do log: incremente
//! [`FORMAT_VERSION`], de a ela uma versao semantica nova em [`FORMATOS`],
//! escreva o passo de migracao (`migration.rs`) e gere o dourado do formato
//! novo (`tests/golden_save.rs`). Os dourados dos formatos ja liberados (o
//! `save-1.0.0` em diante) nunca sao regenerados.

use serde::{Deserialize, Serialize};
use uaifoot_core::SimState;

use crate::{ReplayLog, SaveError, checar_versao};

pub const MAGIC: [u8; 8] = *b"UAIFOOT\0";
/// Primeiro campo do cabecalho em todas as versoes.
pub const FORMAT_VERSION: u32 = 74;
/// O formato do `1.0.0`, a primeira versao liberada (story 15.6, Epico 9),
/// congelado: a cadeia de migracao comeca nele, o dourado
/// `tests/golden/save-1.0.0.uaifoot` nunca muda e saves anteriores seguem
/// recusados.
pub const FORMAT_1_0_0: u32 = 74;
/// `(FORMAT_VERSION, versao semantica)` de cada formato desde o `1.0.0`, em
/// ordem crescente; o ultimo e o atual. O cabecalho grava so o numero.
pub const FORMATOS: &[(u32, &str)] = &[(FORMAT_1_0_0, "1.0.0")];

/// A versao semantica do formato `versao`; `None` antes do `1.0.0`.
pub fn formato_semver(versao: u32) -> Option<&'static str> {
    FORMATOS.iter().find(|(v, _)| *v == versao).map(|(_, s)| *s)
}
/// Teto do corpo descomprimido; conferido antes de alocar.
pub const LIMITE_DESCOMPRIMIDO: u64 = 256 * 1024 * 1024;
/// Teto do arquivo com 30 temporadas jogadas (NFR-4).
pub const ORCAMENTO_SAVE_BYTES: u64 = 50 * 1024 * 1024;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct SaveHeader {
    pub format_version: u32,
    pub app_version: String,
    pub pack_id: String,
    pub seed: u64,
    pub content_hash: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveFile {
    pub header: SaveHeader,
    pub state: SimState,
    pub log: ReplayLog,
}

impl SaveFile {
    /// Monta o cabecalho da versao atual a partir do estado, com o log vazio.
    pub fn new(state: SimState, app_version: &str) -> Result<Self, SaveError> {
        let header = SaveHeader {
            format_version: FORMAT_VERSION,
            app_version: app_version.to_owned(),
            pack_id: state.opcoes_fixas.pack_id.clone(),
            seed: state.opcoes_fixas.seed,
            content_hash: compute_content_hash(&state)?,
        };
        let log = ReplayLog::default();
        Ok(Self { header, state, log })
    }
}

/// `blake3(postcard(SimState))`: independe do compressor e do arquivo.
pub fn compute_content_hash(state: &SimState) -> Result<[u8; 32], SaveError> {
    Ok(blake3::hash(&postcard::to_allocvec(state)?).into())
}

/// Grava o cabecalho como recebido; [`SaveFile::new`] o deixa coerente.
pub fn encode(save: &SaveFile) -> Result<Vec<u8>, SaveError> {
    let raw = postcard::to_allocvec(&save.state)?;
    montar(&save.header, raw, &save.log)
}

/// [`SaveFile::new`] + [`encode`] com o estado e o log emprestados: serializa
/// o estado uma vez so e tira o `content_hash` desses mesmos bytes, sem copiar
/// o estado. Os bytes sao os mesmos dos dois passos.
pub fn encode_state(
    state: &SimState,
    log: &ReplayLog,
    app_version: &str,
) -> Result<Vec<u8>, SaveError> {
    let raw = postcard::to_allocvec(state)?;
    let header = SaveHeader {
        format_version: FORMAT_VERSION,
        app_version: app_version.to_owned(),
        pack_id: state.opcoes_fixas.pack_id.clone(),
        seed: state.opcoes_fixas.seed,
        content_hash: blake3::hash(&raw).into(),
    };
    montar(&header, raw, log)
}

/// O arquivo a partir de `raw = postcard(SimState)`: o log vai atras dele.
fn montar(header: &SaveHeader, mut raw: Vec<u8>, log: &ReplayLog) -> Result<Vec<u8>, SaveError> {
    raw.extend(postcard::to_allocvec(log)?);
    check_size(raw.len() as u64)?;
    let mut bytes = MAGIC.to_vec();
    bytes.extend(postcard::to_allocvec(header)?);
    bytes.extend(lz4_flex::block::compress_prepend_size(&raw));
    Ok(bytes)
}

/// Le apenas [`MAGIC`], `format_version` e [`SaveHeader`] sem descomprimir o
/// corpo LZ4. Util para listar slots rapidamente mantendo validacao de versao.
pub fn decode_header(bytes: &[u8]) -> Result<SaveHeader, SaveError> {
    let (header, _) = decode_header_and_body(bytes)?;
    Ok(header)
}

fn decode_header_and_body(bytes: &[u8]) -> Result<(SaveHeader, &[u8]), SaveError> {
    let Some(rest) = bytes.strip_prefix(&MAGIC) else {
        return Err(if MAGIC.starts_with(bytes) {
            SaveError::Truncado
        } else {
            SaveError::MagicInvalido
        });
    };
    // a versao vem antes: outra versao pode ter outro cabecalho
    let (version, _) = postcard::take_from_bytes(rest)?;
    checar_versao(version)?;
    let (header, body): (SaveHeader, _) = postcard::take_from_bytes(rest)?;
    Ok((header, body))
}

/// Le bytes nao confiaveis: erro, nunca panico.
pub fn decode(bytes: &[u8]) -> Result<SaveFile, SaveError> {
    let (header, body) = decode_header_and_body(bytes)?;
    let raw = descomprimir(body)?;
    let (state, after_state): (SimState, _) = postcard::take_from_bytes(&raw)?;
    let state_bytes = raw.strip_suffix(after_state).ok_or(SaveError::Truncado)?;
    if <[u8; 32]>::from(blake3::hash(state_bytes)) != header.content_hash {
        return Err(SaveError::HashDivergente);
    }
    let log = ler_log(after_state)?;
    // o cabecalho fica fora do hash: precisa concordar com o estado
    if header.pack_id != state.opcoes_fixas.pack_id || header.seed != state.opcoes_fixas.seed {
        let mismatch = "cabecalho diverge do estado em pack_id ou seed".to_owned();
        return Err(SaveError::Decodificacao(mismatch));
    }
    // base se e somente se ha entradas, e do mesmo jogo
    let coherent = match &log.base {
        Some(base) => !log.entries.is_empty() && base.opcoes_fixas == state.opcoes_fixas,
        None => log.entries.is_empty(),
    };
    if !coherent {
        let mismatch = "log de replay incoerente com o estado".to_owned();
        return Err(SaveError::Decodificacao(mismatch));
    }
    Ok(SaveFile { header, state, log })
}

/// O bloco LZ4 com o tamanho prefixado, conferido antes de alocar.
pub(crate) fn descomprimir(body: &[u8]) -> Result<Vec<u8>, SaveError> {
    let (size, compressed) = body.split_first_chunk().ok_or(SaveError::Truncado)?;
    let size = u32::from_le_bytes(*size);
    check_size(size.into())?;
    let size = size as usize;
    let raw = lz4_flex::block::decompress(compressed, size)
        .map_err(|e| SaveError::Decodificacao(e.to_string()))?;
    if raw.len() != size {
        return Err(SaveError::Truncado);
    }
    Ok(raw)
}

/// `SimState` e log de um corpo ja descomprimido, sem sobras.
pub(crate) fn ler_corpo(raw: &[u8]) -> Result<(SimState, ReplayLog), SaveError> {
    let (state, after_state): (SimState, _) = postcard::take_from_bytes(raw)?;
    Ok((state, ler_log(after_state)?))
}

fn ler_log(bytes: &[u8]) -> Result<ReplayLog, SaveError> {
    let (log, rest): (ReplayLog, _) = postcard::take_from_bytes(bytes)?;
    if !rest.is_empty() {
        let extra = format!("sobram {} bytes", rest.len());
        return Err(SaveError::Decodificacao(extra));
    }
    Ok(log)
}

/// Confere o tamanho do `.uaifoot` contra o [`ORCAMENTO_SAVE_BYTES`]. E um
/// portao de teste: gravar nunca e recusado por ele.
pub fn check_size_budget(medido: u64) -> Result<(), SaveError> {
    if medido > ORCAMENTO_SAVE_BYTES {
        return Err(SaveError::SaveSizeBudgetExceeded {
            medido,
            limite: ORCAMENTO_SAVE_BYTES,
        });
    }
    Ok(())
}

fn check_size(declarado: u64) -> Result<(), SaveError> {
    if declarado > LIMITE_DESCOMPRIMIDO {
        return Err(SaveError::LimiteExcedido {
            declarado,
            limite: LIMITE_DESCOMPRIMIDO,
        });
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::BTreeMap;
    use std::error::Error;
    use std::fmt::Debug;

    use serde::de::DeserializeOwned;
    use uaifoot_core::EventPriority;
    use uaifoot_core::rules::{
        Attribute, Calendario, CbfRankingRules, CbfRankingSetup, CompetitionDef, ContinentalCup,
        ContinentalSlotRule, DiaDoAno, FaixaSegundos, Familiarity, FamiliarityLoss, LawsDef,
        PlayerRulesDef, Position, PotentialThresholds, PreferredWeekday, RankedLeague,
        RegrasCarreira, RegrasClube, RegrasJogador, ReviewablePlay, RuleSet, ScheduleWindow,
        SubstitutionRules, TabelaContinental, TiebreakRules, TimeCountRules, TraitId, VarConfig,
        WorldCupWindow,
    };
    use uaifoot_core::rules::{
        Celula, Formation, FormationId, Funcao, PesosSetores, PlayStyle, Posture, RegrasTatica,
    };
    use uaifoot_core::rules::{
        DrawConstraint, EliminationDef, EntrySource, GroupConstraint, GroupsDef, HomeRule,
        LeagueDef, LegMode, Pairing, PointsDef, PrizeRule, StageDef, Tiebreaker, Turnos, ZoneDef,
        ZoneKind,
    };
    use uaifoot_core::{
        Arena, Attributes, Atuacao, Chave, Club, ClubId, Coach, CoachId, Competition,
        CompetitionId, Confronto, Cores, Date, EventKind, FixedSaveOptions, Fixture,
        GoalkeeperAttrs, IdCounters, MatchId, MatchResult, MentalAttrs, ModoJogo, NameId,
        NameTable, Nation, NationId, OpcaoAjustavel, OpcaoFixa, PhysicalAttrs, Player, PlayerId,
        PlayerState, Referee, RefereeId, SaveOptions, Slug, Stadium, StadiumId, Stage, Sumula,
        TechnicalAttrs, TipoPartida, Uniforme, UserCommand, World,
    };
    use uaifoot_core::{
        Artilheiro, ClubStats, CompetitionSummary, FullSeasonHistory, SeasonArchive, SeasonSummary,
    };
    use uaifoot_core::{Escalacao, GridSlotAssignment, Instrucao, SetPieceTakers};
    use uaifoot_core::{FaseId, LeagueRecord, Liga, Linha, PartidaLiga};

    use super::*;
    use crate::{ReplayAction, ReplayEntry, ReplayStamp};

    type TestResult = Result<(), Box<dyn Error>>;

    fn round_trip<T>(value: T) -> TestResult
    where
        T: Serialize + DeserializeOwned + PartialEq + Debug,
    {
        let bytes = postcard::to_allocvec(&value)?;
        let (back, rest) = postcard::take_from_bytes::<T>(&bytes)?;
        assert_eq!(back, value);
        assert!(rest.is_empty(), "{value:?}");
        Ok(())
    }

    fn one<Id: uaifoot_core::EntityId, T>(
        id: Id,
        value: T,
    ) -> Result<Arena<Id, T>, uaifoot_core::CoreError> {
        let mut arena = Arena::new();
        arena.insert(id, value)?;
        Ok(arena)
    }

    /// Uma temporada completa e uma resumida.
    fn historico() -> SeasonArchive {
        let clube = ClubId(1);
        let linha = Linha {
            clube,
            posicao: 1,
            jogos: 2,
            vitorias: 1,
            empates: 1,
            derrotas: 0,
            gols_pro: 3,
            gols_contra: 1,
            pontos: 4,
            vermelhos: 1,
            amarelos: 2,
        };
        let resumo = |year| SeasonSummary {
            year,
            competitions: [(
                CompetitionId(1),
                CompetitionSummary {
                    campeao: Some(clube),
                    classificacao: vec![clube],
                    tabelas: [(0, vec![vec![linha]])].into(),
                    artilharia: vec![Artilheiro {
                        jogador: PlayerId(4),
                        clube,
                        gols: 2,
                    }],
                    clubes: [(
                        clube,
                        ClubStats {
                            jogos: 2,
                            vitorias: 1,
                            empates: 1,
                            derrotas: 0,
                            gols_pro: 3,
                            gols_contra: 1,
                            ..ClubStats::default()
                        },
                    )]
                    .into(),
                },
            )]
            .into(),
        };
        let fase = FaseId {
            competicao: CompetitionId(1),
            fase: 0,
        };
        let completa = FullSeasonHistory {
            summary: resumo(2026),
            ligas: [(
                fase,
                Liga {
                    temporada: 2026,
                    clubes: vec![clube],
                    registro: LeagueRecord::default(),
                    grupos: Vec::new(),
                    herdado: vec![linha],
                },
            )]
            .into(),
            chaves: [(
                fase,
                Chave {
                    temporada: 2026,
                    clubes: vec![clube],
                    rodadas: Vec::new(),
                },
            )]
            .into(),
        };
        SeasonArchive {
            recent_seasons: [(2026, completa)].into(),
            archived_seasons: [(2025, resumo(2025))].into(),
            anteriores: [(
                clube,
                uaifoot_core::HistoricoAnterior {
                    fundacao: Some(1908),
                    titulos: vec![uaifoot_core::TituloAnterior {
                        temporada: 1971,
                        competicao: "liga-a".to_owned(),
                    }],
                },
            )]
            .into(),
            // frente C1: a competicao que acabou antes da virada
            decidido: uaifoot_core::DecididoNaTemporada {
                encerradas: [(2027, resumo(2027))].into(),
                lideres: [(2027, fase, 0)].into(),
            },
        }
    }

    /// Um valor de cada tipo, sem colecao vazia nem `Option` ausente.
    pub(crate) fn full_state() -> Result<SimState, Box<dyn Error>> {
        let origem = Some(Slug::try_from("a-1".to_owned())?);
        let mut nomes = NameTable::default();
        let nome = nomes.intern("Ana")?;
        let pais = NationId(1);
        let data = Date::new(2027, 1, 1)?;
        let cores = Cores {
            primaria: "#000000".to_owned(),
            secundaria: "#ffffff".to_owned(),
        };
        let leis = LawsDef {
            jogadores_em_campo: 11,
            min_jogadores_em_campo: 7,
            amarelos_suspensao: 3,
            substituicoes: SubstitutionRules {
                trocas_oficiais: 5,
                paradas_oficiais: 3,
                intervalo_conta_parada: true,
                prorrogacao_trocas_extra: 1,
                prorrogacao_paradas_extra: 1,
                trocas_amistoso_selecao: 8,
                trocas_amistoso_selecao_com_acordo: 11,
            },
            contagens: TimeCountRules {
                reposicao_s: 5,
                goleiro_maos_s: 8,
                saida_troca_s: 10,
                minutos_fora_atendimento: 1,
            },
            desempate: TiebreakRules {
                prorrogacao_minutos: 15,
                penaltis_cobrancas: 5,
            },
            var: VarConfig {
                lances_revisaveis: [ReviewablePlay::Escanteio].into(),
                erro_claro_bps: 8_000,
                checagem_silenciosa_s: FaixaSegundos { min: 1, max: 3 },
                correcao_factual_s: FaixaSegundos { min: 20, max: 60 },
                semiautomatico_s: FaixaSegundos { min: 10, max: 30 },
                monitor_s: FaixaSegundos { min: 60, max: 180 },
                escanteio_s: FaixaSegundos { min: 5, max: 15 },
            },
        };
        let formacao = FormationId("4-4-2".to_owned());
        let escalacao = Escalacao {
            formation: formacao.clone(),
            posture: Posture::Ofensiva,
            styles: vec![PlayStyle::BolaLonga],
            starters: vec![GridSlotAssignment {
                jogador: PlayerId(4),
                celula: Some(Celula { col: 0, row: 0 }),
                funcao: Funcao::Armador,
                instrucoes: vec![Instrucao::Marcar(PlayerId(5))],
            }],
            captain: PlayerId(4),
            takers: SetPieceTakers {
                penaltis: vec![PlayerId(4)],
                falta: Some(PlayerId(4)),
                escanteio: None,
            },
        };
        let regras = RuleSet {
            id: "padrao".to_owned(),
            jogadores: RegrasJogador {
                idade_maxima_junior: 20,
            },
            carreira: RegrasCarreira {
                confianca_inicial: 60,
                reputacao_inicial: uaifoot_core::rules::ReputacaoInicialRules {
                    idade_minima: 18,
                    idade_maxima: 80,
                    soma_atributos: 30,
                    base: 500,
                    passado: uaifoot_core::rules::PesosPassado {
                        amador: 200,
                        profissional: 600,
                        internacional: 1200,
                    },
                    licenca: uaifoot_core::rules::PesosLicenca {
                        c: 0,
                        b: 300,
                        a: 700,
                        pro: 1200,
                    },
                    atributos: uaifoot_core::rules::PesosAtributos {
                        tatica: 60,
                        leitura_de_jogo: 50,
                        motivacao: 40,
                        gestao_de_elenco: 40,
                        desenvolvimento: 30,
                        negociacao: 30,
                    },
                },
                ranking_cbf: Some(CbfRankingRules {
                    window_weights: vec![2, 1],
                    division_points: BTreeMap::from([(1, vec![10])]),
                    cup_stage_points: BTreeMap::from([(0, 5)]),
                }),
                ofertas: Default::default(),
                confianca: Default::default(),
                ia: Default::default(),
                ranking_tecnicos: Default::default(),
                selecao: Default::default(),
                licenca: Default::default(),
                evolucao: Default::default(),
                premios: Default::default(),
                candidatura: Default::default(),
                cursos: Default::default(),
            },
            clubes: RegrasClube {
                estrangeiros_por_partida: 5,
                classico: Default::default(),
                estadio: Default::default(),
                patrocinio: Default::default(),
                peneira: Default::default(),
            },
            leis,
            tatica: RegrasTatica {
                grade: vec![vec![Position::Mc]],
                formacoes: vec![Formation {
                    id: formacao.clone(),
                    celulas: vec![Celula { col: 0, row: 0 }],
                }],
                encaixes: [(formacao.clone(), [(formacao.clone(), -300)].into())].into(),
                tatica_bps_por_ponto: 500,
                posturas: [(Posture::Ofensiva, PesosSetores::default())].into(),
                estilos: [(PlayStyle::BolaLonga, PesosSetores::default())].into(),
                funcoes: [(Funcao::Armador, PesosSetores::default())].into(),
                marcacao_bps: 1_000,
                condicao_rodizio: 70,
                ..Default::default()
            },
            notas: uaifoot_core::rules::RatingTableDef::default(),
            dificuldade: uaifoot_core::rules::Dificuldade::default(),
            mercado: Default::default(),
            financas: Default::default(),
        };
        let fase = FaseId {
            competicao: CompetitionId(1),
            fase: 0,
        };
        let competition = Competition {
            origem: origem.clone(),
            def: CompetitionDef {
                id: "copa".to_owned(),
                nome: "Copa".to_owned(),
                regras: "padrao".to_owned(),
                participantes: vec!["a-1".to_owned()],
                estado: Some("MG".to_owned()),
                serie: Some("copa".to_owned()),
                renovacao: Some(EntrySource::Fixed(2)),
                valid_from: 2000,
                valid_until: Some(2001),
                var_disponivel: true,
                var_padrao_ativo: true,
                impedimento_semiautomatico: true,
                var_revisa_escanteio: true,
                window: Some(ScheduleWindow {
                    start: DiaDoAno { mes: 1, dia: 10 },
                    end: DiaDoAno { mes: 3, dia: 31 },
                    preferred: PreferredWeekday::Midweek,
                    min_gap_days: 3,
                }),
                world_cup_pause: true,
                exclude_continental: true,
                virada: None,
                divisao: None,
                fases: vec![
                    StageDef::League(LeagueDef {
                        entrada: EntrySource::Fixed(2),
                        turnos: Turnos::TurnoEReturno,
                        datas: vec![DiaDoAno { mes: 1, dia: 2 }],
                        pontos: PointsDef::default(),
                        desempates: vec![Tiebreaker::Points, Tiebreaker::DrawLot],
                        zonas: vec![ZoneDef {
                            from_pos: 1,
                            to_pos: 1,
                            label: "Campeao".to_owned(),
                            kind: ZoneKind::Qualification,
                        }],
                        premios: vec![PrizeRule {
                            posicao: 1,
                            valor: 100,
                        }],
                        folga_prevista: true,
                        zera_pontos: false,
                    }),
                    StageDef::Groups(GroupsDef {
                        liga: LeagueDef {
                            entrada: EntrySource::Combined(vec![
                                EntrySource::FromOutcome {
                                    comp_id: "copa".to_owned(),
                                    stage_idx: 0,
                                    from_rank: 1,
                                    to_rank: 2,
                                },
                                EntrySource::StateQualifiers {
                                    state: "MG".to_owned(),
                                    slots: 1,
                                },
                                EntrySource::CbfRanking {
                                    from_rank: 1,
                                    count: 1,
                                    exclude_comp: Some("copa".to_owned()),
                                },
                            ]),
                            turnos: Turnos::Unico,
                            datas: vec![DiaDoAno { mes: 1, dia: 9 }],
                            pontos: PointsDef::default(),
                            desempates: vec![Tiebreaker::DrawLot],
                            zonas: Vec::new(),
                            premios: Vec::new(),
                            folga_prevista: false,
                            zera_pontos: true,
                        },
                        grupos: 2,
                        restricao: GroupConstraint {
                            max_per_state: Some(3),
                            regional: true,
                            potes: true,
                        },
                        pareamento: Pairing::CrossGroup,
                        classificacao_geral: true,
                    }),
                    StageDef::Final(EliminationDef {
                        entrada: EntrySource::Fixed(2),
                        jogos: LegMode::TwoLegs,
                        mando: HomeRule::NeutralVenue {
                            stadium: "arena".to_owned(),
                        },
                        sorteio: DrawConstraint::Seeded,
                        datas: vec![DiaDoAno { mes: 2, dia: 3 }],
                    }),
                ],
            },
        };
        let club = Club {
            origem: origem.clone(),
            nome,
            pais,
            estadio: StadiumId(2),
            cores: cores.clone(),
            uniformes: vec![Uniforme {
                camisa: "#000000".to_owned(),
                calcao: "#111111".to_owned(),
                meiao: "#222222".to_owned(),
            }],
            tecnico: CoachId(3),
            profissionais: vec![PlayerId(4)],
            juniores: vec![PlayerId(5)],
            escalacao: Some(escalacao.clone()),
            numeracao: [(PlayerId(4), 10)].into(),
            estado: Some("MG".to_owned()),
            regiao: Some("sudeste".to_owned()),
            fator_publico_bps: 0,
            selecao: None,
            rivais: Vec::new(),
        };
        let player = Player {
            origem: origem.clone(),
            nome,
            pais,
            nascimento: data,
            atributos: Attributes {
                tecnicos: TechnicalAttrs {
                    finalizacao: 1,
                    passe: 2,
                    drible: 3,
                    cruzamento: 4,
                    desarme: 5,
                    cabeceio: 6,
                },
                fisicos: PhysicalAttrs {
                    velocidade: 7,
                    resistencia: 8,
                    forca: 9,
                },
                mentais: MentalAttrs {
                    posicionamento: 10,
                    decisao: 11,
                    lideranca: 12,
                    temperamento: 13,
                },
                goleiro: GoalkeeperAttrs {
                    reflexo: 14,
                    posicionamento: 15,
                    saida_do_gol: 99,
                },
            },
            potencial: 80,
            caracteristicas: vec![TraitId("Veloz".to_owned())],
            posicoes: [(Position::Mc, Familiarity::Natural)].into(),
            estado: PlayerState {
                moral: 60,
                condicao: 100,
                forma: 50,
                lesao: 3,
                suspensao: 1,
                amarelos: 2,
                lesao_desde: Some(data),
                suspensao_desde: Some(data),
                craque_bicho_dobrado: true,
                atuou_no_dia: Some(data),
            },
            notas_temporada: uaifoot_core::SeasonRatingStats {
                jogos_avaliados: 10,
                soma_meias_estrelas: 160,
                historico_recente: vec![Some(16), None],
                ultimas_notas_validas: vec![16],
            },
            no_exterior: true,
            aposentado: false,
        };
        let regras_jogadores = PlayerRulesDef {
            perdas_bps: FamiliarityLoss {
                natural: 0,
                adaptado: 1_000,
                improvisado: 2_500,
            },
            faixas_potencial: PotentialThresholds {
                alto: 70,
                muito_alto: 82,
            },
            caracteristicas: vec![TraitId("Veloz".to_owned())],
            pesos: [(Position::Mc, [(Attribute::Passe, 10_000)].into())].into(),
            recuperacao: uaifoot_core::rules::RecoveryRules::default(),
            compatibilidade: [(Position::Mc, [(Position::Mc, 0)].into())].into(),
            perda_emergencia_bps: 6_000,
        };
        let world = World {
            data,
            nomes,
            regras: [("padrao".to_owned(), regras)].into(),
            regras_jogadores,
            competicoes: one(CompetitionId(1), competition)?,
            calendario: Calendario {
                competicoes: vec!["copa".to_owned()],
                virada: Some(DiaDoAno { mes: 12, dia: 31 }),
                ranking_cbf: vec!["a-1".to_owned()],
                cbf: Some(CbfRankingSetup {
                    regras: "padrao".to_owned(),
                    ligas: BTreeMap::from([(
                        1,
                        RankedLeague {
                            comp_id: "liga".to_owned(),
                            fase: Some(0),
                        },
                    )]),
                    copa: "copa".to_owned(),
                    pontos: BTreeMap::from([("a-1".to_owned(), vec![7, 3])]),
                }),
                conmebol: vec!["a-1".to_owned()],
                continental_reserve: vec![DiaDoAno { mes: 3, dia: 4 }],
                fifa_windows: vec![],
                world_cup_windows: vec![WorldCupWindow {
                    year: 2030,
                    start: DiaDoAno { mes: 6, dia: 1 },
                    end: DiaDoAno { mes: 7, dia: 15 },
                }],
                continental: Some(ContinentalSlotRule {
                    liga: "copa".to_owned(),
                    fase: 0,
                    libertadores_grupos: 1,
                    libertadores_previa: 2,
                    sul_americana: 3,
                    copas: vec![ContinentalCup {
                        comp_id: "copa".to_owned(),
                        grupos: 1,
                        previa: 1,
                    }],
                    reputacao_libertadores: 4,
                    reputacao_sul_americana: 5,
                }),
                tabelas_continentais: BTreeMap::from([(
                    "liga".to_owned(),
                    TabelaContinental {
                        confederacao: uaifoot_core::Confederation::Uefa,
                        clubes: vec!["a-1".to_owned()],
                    },
                )]),
            },
            selecoes: one(
                pais,
                Nation {
                    origem: origem.clone(),
                    nome,
                    cores,
                    forca: 80,
                    confederacao: Some(uaifoot_core::Confederation::Conmebol),
                    vaga: None,
                    resfriamento: None,
                },
            )?,
            estadios: one(
                StadiumId(2),
                Stadium {
                    origem: origem.clone(),
                    nome,
                    capacidade: 30_000,
                    altitude_m: 0,
                },
            )?,
            clubes: one(ClubId(1), club)?,
            jogadores: one(PlayerId(4), player)?,
            tecnicos: one(
                CoachId(3),
                Coach {
                    origem: origem.clone(),
                    nome,
                    pais,
                    tatica: 15,
                    controle: uaifoot_core::Controle::Ia,
                    ficha: None,
                    reputacao: 0,
                    objetivo_selecao: None,
                    fidelidade: 10_000,
                    salario_mercado: Default::default(),
                    ranking: Default::default(),
                },
            )?,
            arbitros: one(
                RefereeId(1),
                Referee {
                    origem,
                    nome,
                    pais,
                    precisao: 70,
                    rigor_cartoes: 60,
                    condicionamento: 80,
                },
            )?,
            partidas: one(
                MatchId(8),
                Fixture {
                    data,
                    mandante: ClubId(1),
                    visitante: ClubId(2),
                    tipo: TipoPartida::Classico,
                    regras: "padrao".to_owned(),
                    fase: Some(fase),
                    resultado: Some(MatchResult {
                        gols_mandante: 2,
                        gols_visitante: 1,
                        acrescimos: [3, 6],
                        penaltis: Some([5, 4]),
                        vencedor_desempate: Some(ClubId(1)),
                    }),
                    notas: vec![uaifoot_core::PlayerMatchRating {
                        player_id: PlayerId(4),
                        half_stars: Some(16),
                        items: vec![uaifoot_core::RatingBreakdownItem {
                            kind: uaifoot_core::RatingItemKind::Base,
                            count: 1,
                            points: 600,
                        }],
                        is_man_of_the_match: true,
                    }],
                    publico: 0,
                },
            )?,
            ligas: [(
                fase,
                Liga {
                    temporada: 2027,
                    clubes: vec![ClubId(1), ClubId(2)],
                    registro: LeagueRecord {
                        partidas: vec![PartidaLiga {
                            mandante: ClubId(1),
                            visitante: ClubId(2),
                            gols_mandante: 2,
                            gols_visitante: 1,
                            vermelhos: [1, 0],
                            amarelos: [2, 3],
                        }],
                        gols: [(PlayerId(4), (ClubId(1), 2))].into(),
                    },
                    grupos: vec![vec![ClubId(1)], vec![ClubId(2)]],
                    herdado: vec![Linha {
                        clube: ClubId(1),
                        posicao: 1,
                        jogos: 2,
                        vitorias: 1,
                        empates: 1,
                        derrotas: 0,
                        gols_pro: 3,
                        gols_contra: 1,
                        pontos: 4,
                        vermelhos: 0,
                        amarelos: 2,
                    }],
                },
            )]
            .into(),
            chaves: [(
                fase,
                Chave {
                    temporada: 2027,
                    clubes: vec![ClubId(1), ClubId(2)],
                    rodadas: vec![vec![Confronto {
                        clubes: [ClubId(2), ClubId(1)],
                        ida: MatchId(6),
                        volta: Some(MatchId(7)),
                        vencedor: Some(ClubId(1)),
                    }]],
                },
            )]
            .into(),
            inbox: Default::default(),
            ids: IdCounters {
                player: 6,
                ..Default::default()
            },
            pos_jogo: vec![Sumula {
                partida: MatchId(6),
                atuacoes: vec![Atuacao {
                    jogador: PlayerId(4),
                    clube: ClubId(1),
                    posicao: Position::Mc,
                    forca: 77,
                    minutos: 90,
                    gols: 1,
                    amarelos: 1,
                    vermelho: true,
                    lesao_dias: 300,
                    ..Atuacao::nova(PlayerId(4))
                }],
            }],
            comandos_do_usuario: vec![
                UserCommand::Registrar { codigo: 7 },
                UserCommand::DefinirOpcao(OpcaoAjustavel::NivelCaos(2)),
                UserCommand::DefinirEscalacao {
                    clube: ClubId(1),
                    escalacao,
                },
                UserCommand::DefinirNumero {
                    clube: ClubId(1),
                    jogador: PlayerId(4),
                    numero: 9,
                },
            ],
            opcoes: SaveOptions {
                var_por_competicao: [(CompetitionId(1), true)].into(),
                caos: 3,
                interrupcoes: [EventKind::MesIniciado].into(),
                prioridades: [(EventKind::MesIniciado, EventPriority::Silencioso)].into(),
                autosave_dias: 30,
            },
            season: 2027,
            vagas_continentais: uaifoot_core::VagasContinentais {
                libertadores_grupos: vec![ClubId(1)],
                libertadores_previa: vec![ClubId(2)],
                sul_americana: vec![ClubId(3)],
            },
            reputacao: [(ClubId(1), 5)].into(),
            historico: historico(),
            eventos: Vec::new(),
            eventos_anterior: Vec::new(),
            contratos: Default::default(),
            modo: ModoJogo::Livre,
            data_inicial: Date::new(2027, 1, 1)?,
            relatorios_temporada: Default::default(),
            delegacoes: Default::default(),
            convocacoes: Default::default(),
            dia_aberto: None,
            patrimonio: Default::default(),
            recordes: Default::default(),
            clubes_estrangeiros: Default::default(),
            premiacoes: Default::default(),
            historico_carreira: Default::default(),
            gestao: Default::default(),
            mercado: Default::default(),
            recorte: Default::default(),
            indices: Default::default(),
            agendas: Default::default(),
            dias_desde_autosave: 4,
        };
        Ok(SimState {
            world,
            opcoes_fixas: FixedSaveOptions {
                pack_id: "p@2027-01-01+00".to_owned(),
                seed: u64::MAX,
                modo: ModoJogo::Livre,
                selecao_alvo: Some(pais),
            },
        })
    }

    /// Save com log cheio: base e uma entrada de cada variante.
    fn save_file() -> Result<SaveFile, Box<dyn Error>> {
        let mut save = SaveFile::new(full_state()?, "0.0.0")?;
        let stamp = ReplayStamp {
            data: save.state.world.data,
            etapa: Stage::ComandosDoUsuario,
            minuto: 0,
        };
        let command = UserCommand::Registrar { codigo: 7 };
        save.log = ReplayLog {
            base: Some(save.state.clone()),
            entries: [ReplayAction::Send(command), ReplayAction::Advance]
                .map(|action| ReplayEntry { stamp, action })
                .into(),
        };
        Ok(save)
    }

    /// Bytes de um save com este cabecalho e este corpo.
    fn with_header(header: &SaveHeader, raw: &[u8]) -> Result<Vec<u8>, Box<dyn Error>> {
        let mut bytes = MAGIC.to_vec();
        bytes.extend(postcard::to_allocvec(header)?);
        bytes.extend(lz4_flex::block::compress_prepend_size(raw));
        Ok(bytes)
    }

    /// Onde o corpo comeca em um save bem formado.
    fn body_start(save: &SaveFile) -> Result<usize, postcard::Error> {
        Ok(MAGIC.len() + postcard::to_allocvec(&save.header)?.len())
    }

    #[test]
    fn every_sim_state_type_round_trips() -> TestResult {
        let state = full_state()?;
        let w = state.world.clone();
        round_trip(state.clone())?;
        round_trip(w.clone())?;
        round_trip(w.data)?;
        round_trip(w.nomes)?;
        round_trip(NameId(1))?;
        for r in w.regras.into_values() {
            round_trip(r.jogadores.clone())?;
            round_trip(r.carreira.clone())?;
            round_trip(r.clubes.clone())?;
            round_trip(r.leis.clone())?;
            round_trip(r)?;
        }
        for (id, c) in w.competicoes.iter() {
            round_trip(id)?;
            round_trip(c.def.clone())?;
            round_trip(c.clone())?;
        }
        round_trip(w.calendario.virada)?;
        round_trip(w.calendario)?;
        for (id, n) in w.selecoes.iter() {
            round_trip(id)?;
            round_trip(n.cores.clone())?;
            round_trip(n.clone())?;
        }
        for (id, s) in w.estadios.iter() {
            round_trip(id)?;
            round_trip(s.clone())?;
        }
        for (id, c) in w.clubes.iter() {
            round_trip(id)?;
            round_trip(c.uniformes.clone())?;
            round_trip(c.clone())?;
        }
        for (id, p) in w.jogadores.iter() {
            round_trip(id)?;
            round_trip(p.origem.clone())?;
            round_trip(p.clone())?;
        }
        round_trip(w.regras_jogadores)?;
        for (id, c) in w.tecnicos.iter() {
            round_trip(id)?;
            round_trip(c.clone())?;
        }
        for (id, r) in w.arbitros.iter() {
            round_trip(id)?;
            round_trip(r.clone())?;
        }
        round_trip(w.partidas)?;
        round_trip(w.ligas)?;
        round_trip(w.chaves)?;
        round_trip(w.historico)?;
        round_trip(w.jogadores)?;
        round_trip(w.ids)?;
        round_trip(w.comandos_do_usuario)?;
        for modo in [ModoJogo::Carreira, ModoJogo::Livre] {
            round_trip(modo)?;
        }
        round_trip(state.opcoes_fixas)?;
        round_trip(w.opcoes)?;
        for opcao in [
            OpcaoAjustavel::VarCompeticao {
                comp: CompetitionId(1),
                ativo: false,
            },
            OpcaoAjustavel::NivelCaos(u8::MAX),
            OpcaoAjustavel::Interrupcoes(vec![EventKind::DiaEncerrado]),
            OpcaoAjustavel::AutosaveDias(1),
            OpcaoAjustavel::Fixa(OpcaoFixa::Seed),
        ] {
            round_trip(UserCommand::DefinirOpcao(opcao))?;
        }
        round_trip(save_file()?.log)?;
        round_trip(save_file()?.header)
    }

    #[test]
    fn the_size_budget_is_inclusive_and_reports_the_size() {
        let teto = ORCAMENTO_SAVE_BYTES;
        assert!(check_size_budget(teto).is_ok());
        let recusa = check_size_budget(teto + 1);
        assert!(
            matches!(
                recusa,
                Err(SaveError::SaveSizeBudgetExceeded { medido, limite })
                    if medido == teto + 1 && limite == teto
            ),
            "{recusa:?}"
        );
    }

    #[test]
    fn save_file_round_trips() -> TestResult {
        let save = save_file()?;
        let bytes = encode(&save)?;
        assert!(bytes.starts_with(&MAGIC));
        assert_eq!(decode(&bytes)?, save);
        assert_eq!(save.header.seed, u64::MAX);
        assert_eq!(save.header.pack_id, save.state.opcoes_fixas.pack_id);
        assert_eq!(save.header.content_hash, compute_content_hash(&save.state)?);
        Ok(())
    }

    #[test]
    fn encode_state_writes_the_same_bytes_as_new_plus_encode() -> TestResult {
        let save = save_file()?;
        let emprestado = encode_state(&save.state, &save.log, &save.header.app_version)?;
        assert_eq!(emprestado, encode(&save)?);
        Ok(())
    }

    #[test]
    fn rejects_other_files() -> TestResult {
        for bytes in [&b"lixo"[..], b"UAIFOOT!resto"] {
            assert!(matches!(decode(bytes), Err(SaveError::MagicInvalido)));
        }
        Ok(())
    }

    #[test]
    fn rejects_another_version() -> TestResult {
        for versao in [0, FORMAT_VERSION + 1, u32::MAX] {
            let mut save = save_file()?;
            save.header.format_version = versao;
            let error = decode(&encode(&save)?);
            // mais nova que a deste jogo: o erro diz para atualizar
            let ok = if versao > FORMAT_VERSION {
                matches!(
                    error,
                    Err(SaveError::VersaoFutura { encontrada, suportada })
                        if encontrada == versao && suportada == FORMAT_VERSION
                )
            } else {
                matches!(
                    error,
                    Err(SaveError::VersaoIncompativel { encontrada, esperada })
                        if encontrada == versao && esperada == FORMAT_VERSION
                )
            };
            assert!(ok, "{error:?}");
        }
        // so a versao basta: o resto de outro formato nao e interpretado
        let bytes = [&MAGIC[..], &[8]].concat();
        assert!(matches!(
            decode(&bytes),
            Err(SaveError::VersaoIncompativel { encontrada: 8, .. })
        ));
        Ok(())
    }

    #[test]
    fn every_truncation_is_an_error() -> TestResult {
        let save = save_file()?;
        let bytes = encode(&save)?;
        let body = body_start(&save)?;
        for len in 0..bytes.len() {
            let error = decode(bytes.get(..len).ok_or("fora")?);
            assert!(
                matches!(
                    error,
                    Err(SaveError::Truncado | SaveError::Decodificacao(_))
                ),
                "{len}: {error:?}"
            );
            // sem o cabecalho inteiro e sempre truncamento
            if len < body + 4 {
                assert!(matches!(error, Err(SaveError::Truncado)), "{len}");
            }
        }
        Ok(())
    }

    #[test]
    fn rejects_a_bomb_before_allocating() -> TestResult {
        let save = save_file()?;
        let mut bytes = encode(&save)?;
        bytes.truncate(body_start(&save)?);
        bytes.extend(u32::MAX.to_le_bytes());
        assert!(matches!(
            decode(&bytes),
            Err(SaveError::LimiteExcedido {
                declarado: 0xffff_ffff,
                limite: LIMITE_DESCOMPRIMIDO,
            })
        ));
        Ok(())
    }

    #[test]
    fn rejects_a_changed_body_or_hash() -> TestResult {
        let save = save_file()?;
        let mut other = save.clone();
        other.state.world.opcoes.caos += 1;
        // cabecalho de um, corpo de outro
        assert!(matches!(
            decode(&encode(&other)?),
            Err(SaveError::HashDivergente)
        ));
        let mut wrong = save;
        wrong.header.content_hash = [0; 32];
        assert!(matches!(
            decode(&encode(&wrong)?),
            Err(SaveError::HashDivergente)
        ));
        Ok(())
    }

    #[test]
    fn rejects_a_header_that_disagrees_with_the_state() -> TestResult {
        let mut pack = save_file()?;
        pack.header.pack_id.push('x');
        let mut seed = save_file()?;
        seed.header.seed -= 1;
        for save in [pack, seed] {
            let error = decode(&encode(&save)?);
            assert!(
                matches!(error, Err(SaveError::Decodificacao(_))),
                "{error:?}"
            );
        }
        Ok(())
    }

    #[test]
    fn flipped_bytes_never_panic() -> TestResult {
        let save = save_file()?;
        let good = encode(&save)?;
        for i in body_start(&save)?..good.len() {
            let mut bytes = good.clone();
            *bytes.get_mut(i).ok_or("fora")? ^= 0xff;
            // o log fica fora do hash: so o estado tem de sair intacto
            if let Ok(loaded) = decode(&bytes) {
                assert_eq!(loaded.state, save.state, "{i}");
                assert_eq!(loaded.header, save.header, "{i}");
            }
        }
        Ok(())
    }

    #[test]
    fn rejects_an_incoherent_log() -> TestResult {
        let mut no_base = save_file()?;
        no_base.log.base = None;
        let mut no_entries = save_file()?;
        no_entries.log.entries.clear();
        let mut other_game = save_file()?;
        if let Some(base) = &mut other_game.log.base {
            base.opcoes_fixas.seed -= 1;
        }
        for save in [no_base, no_entries, other_game] {
            let error = decode(&encode(&save)?);
            assert!(
                matches!(error, Err(SaveError::Decodificacao(_))),
                "{error:?}"
            );
        }
        Ok(())
    }

    #[test]
    fn rejects_bad_body_sizes_and_contents() -> TestResult {
        // estado, log vazio e um byte a mais
        let mut raw = postcard::to_allocvec(&full_state()?)?;
        let state_len = raw.len();
        raw.extend(postcard::to_allocvec(&ReplayLog::default())?);
        let mut header = save_file()?.header;
        header.content_hash = blake3::hash(raw.get(..state_len).ok_or("curto")?).into();
        assert!(decode(&with_header(&header, &raw)?).is_ok());
        raw.push(0);
        assert!(matches!(
            decode(&with_header(&header, &raw)?),
            Err(SaveError::Decodificacao(_))
        ));
        assert!(matches!(
            decode(&with_header(&save_file()?.header, &[0xff; 64])?),
            Err(SaveError::Decodificacao(_))
        ));

        let save = save_file()?;
        let good = encode(&save)?;
        let start = body_start(&save)?;
        let (head, body) = good.split_at_checked(start).ok_or("save curto")?;
        let (size, compressed) = body.split_first_chunk().ok_or("save curto")?;
        let size = u32::from_le_bytes(*size);
        let declaring = |n: u32| [head, &n.to_le_bytes(), compressed].concat();
        assert!(matches!(
            decode(&declaring(size + 1)),
            Err(SaveError::Truncado)
        ));
        assert!(matches!(
            decode(&declaring(size - 1)),
            Err(SaveError::Decodificacao(_))
        ));
        Ok(())
    }

    #[test]
    fn decode_header_reads_without_body_and_checks_version() -> TestResult {
        let save = save_file()?;
        let bytes = encode(&save)?;
        let header_end = body_start(&save)?;
        let header_only = bytes.get(..header_end).ok_or("cabecalho curto")?;

        // Le o cabecalho mesmo sem o corpo comprimido presente
        let parsed = decode_header(header_only)?;
        assert_eq!(parsed, save.header);

        // Recusa magic invalido e format_version diferente
        assert!(matches!(
            decode_header(b"NAO_E_UAIFOOT"),
            Err(SaveError::MagicInvalido)
        ));
        let mut wrong_ver = save.header.clone();
        wrong_ver.format_version = FORMAT_VERSION + 1;
        let mut bad_bytes = MAGIC.to_vec();
        bad_bytes.extend(postcard::to_allocvec(&wrong_ver)?);
        assert!(matches!(
            decode_header(&bad_bytes),
            Err(SaveError::VersaoFutura { encontrada, suportada })
                if encontrada == FORMAT_VERSION + 1 && suportada == FORMAT_VERSION
        ));
        Ok(())
    }
}

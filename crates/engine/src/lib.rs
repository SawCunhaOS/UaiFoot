//! Passos do dia, Views e protocolo.

pub mod dto;
pub mod error;
pub mod novo_jogo;
pub mod pack_editor;
pub mod session;
pub mod storage;
pub mod views;

/// Threads da pool do motor (decisao de 16/12/2026): 75% das threads
/// disponiveis, arredondado para baixo, no minimo 1 (18 em 24, 6 em 8, 1 em
/// 2); o resto fica para a UI e o sistema. No wasm `available_parallelism`
/// falha e da 1 (AD-10). Usada pelo `game/` nativo e pelo padrao da CLI.
pub fn threads_do_motor() -> usize {
    let disponiveis = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    (disponiveis * 3 / 4).max(1)
}

pub use dto::{
    AttributeDto, AttributeGroupDto, AttributeGroupKey, FichaDto, MAX_TATICA_BYTES,
    PlayerDrawerClubDto, PlayerDrawerView, PlayerView, PotentialBandDto, SquadPlayerDto,
    SquadStatusDto, SquadView, exportar_tatica, importar_tatica,
};
pub use error::{
    EngineError, MotivoFalhaGravacao, MotivoSaveIlegivel, conferir_pack_do_save,
    motivo_falha_gravacao,
};
pub use pack_editor::{
    ClubeFonte, ClubeLinha, CompeticaoLinha, CompetitionDef, EntrySource, ImagemPack, JogadorFonte,
    JogadorLinha, LeagueDef, MAX_IMAGEM_BYTES, MAX_PACK_BYTES, PackEdit, PackEditor, PackFiles,
    PackSummary, Pagina, StageDef, Tiebreaker, Turnos, Uniforme, ZoneKind, abrir_pack, build_pack,
    unpack_pack, validate_pack,
};
pub use session::{
    AdvanceOutcome, CALIBRATION_MIN_XI_DIFF_BPS, CalibrationBands, CalibrationMetric,
    CalibrationReport, CalibrationViolation, GameSession, MatchReport, MatchStepOutcome,
    ModoAvanco, Progresso, ReferenceSessionSpec, ReferenceStep, load, new_game,
    new_game_com_dificuldade, new_game_com_ficha, new_game_do_pack, new_game_recortado, replay,
    run_reference_session, run_until, simulate_match_batch,
};
pub use uaifoot_core::career::offers::{MotivoExclusividade, RespostaExclusividade};
pub use uaifoot_core::mercado;
pub use uaifoot_core::rules::{
    Celula, Confederation, DifficultyPreset, Dificuldade, Familiarity, Formation, FormationId,
    Funcao, PlayStyle, Position, Posture, PotentialBand, ReviewablePlay, TraitId,
};
pub use uaifoot_core::{
    AtributosTecnico, BoardCommentCode, ClubGoal, Coach, CoachId, Contract, Controle, EmployerKind,
    FichaError, LIDERANCA_INICIAL, Licenca, Money, Negociacao, NivelPassado, OPCAO_ACEITAR,
    OPCAO_NEGOCIAR, OPCAO_RECUSAR, PassadoAtleta, Pretensoes, Proposta, SeasonReport, Termos,
};
pub use uaifoot_core::{
    Attributes, CalendarError, ClubId, ClubStats, CompetitionId, CoreError, Date, EventKind,
    FaseId, FixedSaveOptions, GameEvent, GameEventKind, GoalkeeperAttrs, GrupoCompeticao, Lance,
    LanceComissao, MatchId, MatchResult, MentalAttrs, ModoJogo, NationId, OpcaoAjustavel,
    OpcaoFixa, PhysicalAttrs, PlayCall, PlayerId, PlayerMatchRating, PlayerState,
    RatingBreakdownItem, RatingItemKind, Recorte, SeasonRatingStats, ShootoutKickOutcome,
    ShootoutKickRecord, Slug, Stage, TechnicalAttrs, TiebreakMode, TipoPartida, UserCommand,
    VarReviewMode, World,
};
pub use uaifoot_core::{BoardPressureState, EventPriority, OPCAO_CIENTE, Premiado, vagas_abertas};
pub use uaifoot_core::{ComandoAoVivo, DiaAberto, MatchPause, MatchStepUntil, Prelecao, Reacao};
// itens 9 a 12 da 4.3: o contrato dos cursos e do auxiliar para as telas
pub use uaifoot_core::{
    AtributoTecnico, Auxiliar, ComandoCarreira, CursoTecnico, EfeitoNoTime, PerfilAuxiliar,
    RecusaCurso, Requisito,
};
pub use uaifoot_core::{
    Command, InboxItem, InboxItemId, InboxKind, InboxOption, InboxOptionId, InboxStatus, NewEntity,
    TmpRef, apply,
};
pub use uaifoot_core::{
    Delegacao, DelegationReason, Fixture, OPCAO_CONVOCAR, VacancyReason, melhor_lista,
};
pub use uaifoot_core::{Escalacao, GridSlotAssignment, Instrucao, Rodizio, SetPieceTakers};
/// Indice do `.uaipack` (caminho -> posicao e tamanho) para ler os PNGs sob
/// demanda (fase 0d).
pub use uaifoot_pack::Pack;
pub use uaifoot_pack::archive::{Indice as PackIndex, index as index_pack};
pub use uaifoot_save::LIMITE_DESCOMPRIMIDO as MAX_SAVE_BYTES;
pub use uaifoot_save::{
    FORMAT_1_0_0, FORMAT_VERSION, FORMATOS, ReplayAction, ReplayEntry, ReplayLog, ReplayStamp,
    SaveError, SaveFile, SaveHeader, check_size_budget, decode as decode_save,
    decode_header as decode_save_header, encode as encode_save, formato_semver,
    migrar as migrar_save, versao as versao_save,
};
pub use views::{
    AgendaView, BracketView, CalendarDayEntry, CalendarEntryKind, CalendarEntryView,
    CalendarFilter, CalendarMatchDto, CalendarRequest, CalendarScope, CalendarView, CarreiraView,
    CbfRankingRowView, CbfRankingView, ClubCampaignView, CoachRankingRowView, CommitmentKind,
    CompetitionHistoryView, DismissalView, FeedRequest, FeedView, GroupTablesView,
    HistorySeasonView, InboxItemView, InboxView, LeagueTableView, LegView, MatchRatingsView,
    PhaseTablesView, PlayerRatingView, PropostaView, RankingTecnicosRequest, RankingTecnicosView,
    RatingItemView, ScorerView, SeasonEndView, SeasonHistoryView, SeasonReportView, StandingView,
    TacticsView, TieView, TitularView, UpcomingCommitment, agenda_view, bracket_view,
    calendar_view, carreira_view, cbf_ranking_view, dismissal_view, feed_view, group_tables_view,
    history_seasons, inbox_view, league_table_view, match_ratings_view, player_drawer_dto,
    player_drawer_view, player_view, previsao_reputacao, progresso_selecao_view,
    project_match_ratings, ranking_tecnicos_view, relatorio_temporada_view, season_end_view,
    season_history_view, squad_dto, squad_view, tactics_view,
};

#[cfg(test)]
pub(crate) mod tests {
    // o teste le os fontes do pack e mede o tempo, o que o motor nao faz
    #![expect(clippy::disallowed_types, clippy::disallowed_methods)]

    use std::collections::BTreeSet;
    use std::error::Error;
    use std::path::Path;
    use std::time::{Duration, Instant};
    use uaifoot_core::rules::ReviewablePlay;

    use uaifoot_core::{Cores, Setor, Uniforme};
    use uaifoot_pack::PackError;

    use super::*;

    type TestResult = Result<(), Box<dyn Error>>;

    pub(crate) fn sample_files() -> std::io::Result<PackFiles> {
        crate::storage::read_pack_dir(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/mini"),
        )
    }

    fn options() -> FixedSaveOptions {
        FixedSaveOptions {
            pack_id: String::new(),
            seed: 0,
            modo: ModoJogo::Carreira,
            selecao_alvo: None,
        }
    }

    /// Um jogo novo com o pack ficticio.
    pub(crate) fn sample_game() -> Result<GameSession, Box<dyn Error>> {
        let (pack, _) = build_pack(&sample_files()?)?;
        Ok(new_game(&pack, 42, options())?)
    }

    fn is(origem: &Option<Slug>, id: &str) -> bool {
        origem.as_ref().is_some_and(|s| s.as_str() == id)
    }

    fn colors(primaria: &str, secundaria: &str) -> Cores {
        Cores {
            primaria: primaria.to_owned(),
            secundaria: secundaria.to_owned(),
        }
    }

    fn kit(camisa: &str, calcao: &str, meiao: &str) -> Uniforme {
        Uniforme {
            camisa: camisa.to_owned(),
            calcao: calcao.to_owned(),
            meiao: meiao.to_owned(),
        }
    }

    #[test]
    fn hash_depends_only_on_pack_and_seed() -> TestResult {
        let (pack, _) = build_pack(&sample_files()?)?;
        let a = new_game(&pack, 42, options())?;
        let b = new_game(&pack, 42, options())?;
        let c = new_game(&pack, 43, options())?;
        assert_eq!(a.content_hash()?, b.content_hash()?);
        assert_eq!(a.save()?, b.save()?);
        assert_ne!(a.content_hash()?, c.content_hash()?);
        // a seed muda o mundo, nao so o campo `opcoes_fixas.seed`
        assert_ne!(a.sim_state().world, c.sim_state().world);
        Ok(())
    }

    #[test]
    fn world_embeds_the_pack() -> TestResult {
        let mut files = sample_files()?;
        // uma competicao ja encerrada tambem entra no mundo
        files.insert(
            "competicoes/copa.ron".to_owned(),
            br#"(id: "copa", nome: "Copa", regras: "padrao",
                participantes: ["jatoba-rubro"], valid_from: 2000, valid_until: Some(2001))"#
                .to_vec(),
        );
        files.insert(
            "calendario.ron".to_owned(),
            br#"(competicoes: ["copa"])"#.to_vec(),
        );
        let (pack, summary) = build_pack(&files)?;
        let session = new_game(&pack, 42, options())?;
        let state = session.sim_state();
        let world = &state.world;
        let name = |id| world.nomes.get(id);

        assert_eq!(world.data, Date::new(2026, 11, 29)?);
        assert_eq!(world.clubes.len(), summary.clubes);
        assert_eq!(world.jogadores.len(), summary.jogadores);
        assert_eq!(world.ids.player as usize, world.jogadores.len());
        assert_eq!(world.ids.club as usize, world.clubes.len());
        assert_eq!(world.ids.coach as usize, world.tecnicos.len());
        assert_eq!(world.ids.referee as usize, world.arbitros.len());
        assert_eq!(world.ids.nation as usize, world.selecoes.len());
        assert_eq!(world.ids.stadium as usize, world.estadios.len());
        // a copa e as duas competicoes do pack ficticio
        assert_eq!(world.ids.competition, 3);
        // os amistosos de `calendario-2027.ron`
        assert_eq!(world.partidas.len(), 7);
        assert_eq!(world.ids.match_, 7);

        assert!(world.selecoes.iter().all(|(_, x)| x.origem.is_some()));
        assert!(world.estadios.iter().all(|(_, x)| x.origem.is_some()));
        assert!(world.clubes.iter().all(|(_, x)| x.origem.is_some()));
        assert!(world.jogadores.iter().all(|(_, x)| x.origem.is_some()));
        assert!(world.tecnicos.iter().all(|(_, x)| x.origem.is_some()));
        assert!(world.arbitros.iter().all(|(_, x)| x.origem.is_some()));
        assert!(world.competicoes.iter().all(|(_, x)| x.origem.is_some()));

        let club = world
            .clubes
            .iter()
            .map(|(_, c)| c)
            .find(|c| is(&c.origem, "jatoba-rubro"))
            .ok_or("sem clube")?;
        assert_eq!(name(club.nome)?, "Jatobá Rubro Esporte Clube");
        let nation = world.selecoes.get(club.pais)?;
        assert!(is(&nation.origem, "valdoria"));
        assert_eq!(name(nation.nome)?, "Valdória");
        assert_eq!(nation.cores, colors("#1f6f54", "#f2c14e"));
        let stadium = world.estadios.get(club.estadio)?;
        assert!(is(&stadium.origem, "estadio-jatoba"));
        assert_eq!(name(stadium.nome)?, "Estádio do Jatobá");
        assert_eq!(stadium.capacidade, 30_000);
        let coach = world.tecnicos.get(club.tecnico)?;
        assert!(is(&coach.origem, "tec-sample-04"));
        assert_eq!(name(coach.nome)?, "Guimar Mardeto");
        assert_eq!(coach.pais, club.pais);
        assert_eq!(club.cores, colors("#b3001b", "#ffffff"));
        assert_eq!(
            club.uniformes,
            [
                kit("#b3001b", "#ffffff", "#b3001b"),
                kit("#ffffff", "#b3001b", "#ffffff"),
            ]
        );
        assert_eq!(club.profissionais.len(), 23);
        assert_eq!(club.juniores.len(), 7);
        for (ids, origem, nome, nascimento) in [
            (
                &club.profissionais,
                "jog-sample-0091",
                "Famar Gravuz",
                Date::new(2004, 10, 13)?,
            ),
            (
                &club.juniores,
                "jog-sample-0114",
                "Adevane Cordado",
                Date::new(2009, 2, 20)?,
            ),
        ] {
            let player = world.jogadores.get(*ids.first().ok_or("elenco vazio")?)?;
            assert!(is(&player.origem, origem));
            assert_eq!(name(player.nome)?, nome);
            assert_eq!(player.pais, club.pais);
            assert_eq!(player.nascimento, nascimento);
            assert_eq!(player.setor(), Some(Setor::Goleiro));
        }

        let morals: BTreeSet<u8> = world
            .jogadores
            .iter()
            .map(|(_, p)| p.estado.moral)
            .collect();
        assert!(morals.iter().all(|m| (50..=70).contains(m)), "{morals:?}");
        assert!(morals.len() > 1, "{morals:?}");

        let referee = world
            .arbitros
            .iter()
            .map(|(_, r)| r)
            .find(|r| is(&r.origem, "arb-sample-01"))
            .ok_or("sem arbitro")?;
        assert_eq!(name(referee.nome)?, "Zerson Cordonte");
        assert_eq!(
            (
                referee.precisao,
                referee.rigor_cartoes,
                referee.condicionamento
            ),
            (82, 55, 74)
        );

        let rules = world.regras.get("padrao").ok_or("sem regras")?;
        assert_eq!(rules.id, "padrao");
        assert_eq!(rules.jogadores.idade_maxima_junior, 20);
        assert_eq!(rules.carreira.confianca_inicial, 60);
        assert_eq!(rules.clubes.estrangeiros_por_partida, 5);

        let leis = world.leis(CompetitionId(0))?;
        let trocas = &leis.substituicoes;
        assert_eq!((trocas.trocas_oficiais, trocas.paradas_oficiais), (5, 3));
        assert!(!trocas.intervalo_conta_parada);
        assert_eq!(
            (
                trocas.prorrogacao_trocas_extra,
                trocas.prorrogacao_paradas_extra
            ),
            (1, 1)
        );
        assert_eq!(
            (
                trocas.trocas_amistoso_selecao,
                trocas.trocas_amistoso_selecao_com_acordo
            ),
            (8, 11)
        );
        assert_eq!(
            (leis.jogadores_em_campo, leis.min_jogadores_em_campo),
            (11, 7)
        );
        assert_eq!(leis.amarelos_suspensao, 3);
        let contagens = &leis.contagens;
        assert_eq!(
            (
                contagens.reposicao_s,
                contagens.goleiro_maos_s,
                contagens.saida_troca_s,
                contagens.minutos_fora_atendimento
            ),
            (5, 8, 10, 1)
        );
        assert_eq!(
            leis.var.lances_revisaveis,
            BTreeSet::from([
                ReviewablePlay::Gol,
                ReviewablePlay::Penalti,
                ReviewablePlay::VermelhoDireto,
                ReviewablePlay::SegundoAmareloErrado,
                ReviewablePlay::IdentidadeErrada,
                ReviewablePlay::Escanteio,
            ])
        );

        let cup = world.competicoes.get(CompetitionId(0))?;
        assert!(is(&cup.origem, "copa"));
        assert_eq!(cup.def.id, "copa");
        assert_eq!(cup.def.nome, "Copa");
        assert_eq!(cup.def.regras, "padrao");
        assert_eq!(cup.def.participantes, ["jatoba-rubro"]);
        assert_eq!(cup.def.valid_from, 2000);
        assert_eq!(cup.def.valid_until, Some(2001));
        assert_eq!(world.calendario.competicoes, ["copa"]);
        Ok(())
    }

    #[test]
    fn options_survive_creation_and_round_trip() -> TestResult {
        let (pack, summary) = build_pack(&sample_files()?)?;
        let chosen = FixedSaveOptions {
            pack_id: "outro".to_owned(),
            seed: 999,
            modo: ModoJogo::Livre,
            selecao_alvo: Some(NationId(0)),
        };
        let session = new_game(&pack, 42, chosen)?;
        assert_eq!(
            session.sim_state().opcoes_fixas,
            FixedSaveOptions {
                pack_id: summary.pack_id,
                seed: 42,
                modo: ModoJogo::Livre,
                selecao_alvo: Some(NationId(0)),
            }
        );
        let options = &session.sim_state().world.opcoes;
        assert!(options.var_por_competicao.is_empty());
        assert_eq!(options.caos, 50);
        assert_eq!(options.autosave_dias, 7);

        let mut state = session.sim_state().clone();
        state
            .world
            .opcoes
            .var_por_competicao
            .insert(CompetitionId(0), true);
        state.world.opcoes.caos = 9;
        state.world.opcoes.autosave_dias = 30;
        let changed = GameSession::from_sim_state(state);
        let loaded = load(&changed.save()?)?;
        assert_eq!(loaded.sim_state(), changed.sim_state());
        assert_eq!(loaded.content_hash()?, changed.content_hash()?);
        assert_ne!(loaded.content_hash()?, session.content_hash()?);
        Ok(())
    }

    #[test]
    fn unknown_target_nation_is_rejected() -> TestResult {
        let (pack, _) = build_pack(&sample_files()?)?;
        let options = FixedSaveOptions {
            selecao_alvo: Some(NationId(999)),
            ..options()
        };
        let error = new_game(&pack, 1, options).err().ok_or("aceitou")?;
        assert!(
            matches!(
                error,
                EngineError::Pack(PackError::Core(CoreError::NotFound {
                    kind: "NationId",
                    id: 999,
                }))
            ),
            "{error:?}"
        );
        Ok(())
    }

    /// Orcamento de tempo: depende da maquina e do perfil (falha em debug
    /// numa maquina carregada). Roda sob demanda com `--ignored`.
    #[test]
    #[ignore = "mede tempo de parede; rode com --ignored no perfil release"]
    fn new_game_is_fast_enough() -> TestResult {
        let (pack, _) = build_pack(&sample_files()?)?;
        let start = Instant::now();
        new_game(&pack, 42, options())?.save()?;
        assert!(start.elapsed() <= Duration::from_secs(3));
        Ok(())
    }
}

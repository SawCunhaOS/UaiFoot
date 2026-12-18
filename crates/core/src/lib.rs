//! Nucleo funcional puro e deterministico: sem I/O, relogio, thread ou float.
#![deny(clippy::float_arithmetic, clippy::float_cmp)]

pub mod apply;
pub mod arena;
pub mod career;
pub mod command;
pub mod competitions;
pub mod cycle;
pub mod entities;
pub mod error;
pub mod events;
pub mod gestao;
pub mod ids;
pub mod inbox;
pub mod indices;
pub mod living_world;
pub mod match_sim;
pub mod mercado;
pub mod names;
pub mod national;
pub mod parallel;
pub mod records;
pub mod rng;
pub mod tactics;
pub mod types;
pub mod world;

pub use apply::{AllocatedId, Applied, apply, apply_stage_batch, check_options};
pub use arena::Arena;
pub use career::{
    AlvoMeta, EstadoMeta, Meta, MetaCompeticao, MetasTemporada, SituacaoCompeticao, SituacaoMeta,
    situacao_metas, situacao_na_competicao,
};
pub use career::{
    AmostraConfianca, AtributoTecnico, Auxiliar, CarreiraUsuario, ComandoCarreira,
    CursoEmAndamento, CursoTecnico, CursosTecnico, EfeitoNoTime, PedidoCarreira, PerfilAuxiliar,
    RecusaCurso, Requisito, confianca_ha_uma_semana,
};
pub use career::{
    BoardCommentCode, Career, ClubGoal, CoachRanking, CoachRankingEntry, Contraoferta, Desempenho,
    Negociacao, OPCAO_ACEITAR, OPCAO_CIENTE, OPCAO_NEGOCIAR, OPCAO_RECUSAR, Proposta, ResignResult,
    SeasonReport, avaliar, comandos_carreira, comandos_confianca, comandos_do_contrato,
    confianca_inicial, contraproposta, data_fim, divisao_do_clube, faixa, multa_de_demissao,
    opcoes_da_proposta, ranking_tecnicos, recompute_monthly_coach_ranking, remuneracao_anual,
    renovacao_aberta, reputacao_inicial, request_contract_renewal, request_resignation,
    resignation, salario_de, termos_de, validar_ficha, validar_vinculo,
};
pub use career::{
    Campanha, FORMACAO_SELECAO, Premiacoes, Premiado, Premio, TemporadaCarreira, TipoPremio,
    TituloJogador, VagaAberta, campanha, campanhas, candidatura, premios_anuais, tecnico_do_mes,
    vagas_abertas,
};
pub use career::{
    CursoLicenca, Lancamento, OrigemLancamento, Patrimonio, TaxaPendente, comandos_patrimonio,
    curso_disponivel, despesas_na_fila, exigir_saldo, licenca_basta, licenca_efetiva,
    parcela_mensal,
};
pub use command::{
    AjusteJogador, Command, CommandKindTag, NewEntity, OrderKey, Ref, Stage, System, UserCommand,
};
pub use competitions::{
    AberturaDeLigas, Agenda, AgendasEmCache, Artilheiro, CalendarError, Candidato, Chave,
    ClubStats, CompetitionSummary, Confronto, DecididoNaTemporada, Desempate,
    EncerramentoDeCompeticoes, FaseAgendada, FaseId, Fixture, FullSeasonHistory, HistoricoAnterior,
    LeagueRecord, Liga, Linha, PartidaLiga, ROLLOVER_ORDER, RegistroDeLigas, Rodada, RolloverStep,
    SeasonArchive, SeasonSummary, TEMPORADAS_COMPLETAS, TipoPartida, TituloAnterior,
    VagasContinentais, Virada, agenda_da_temporada, agenda_do_mundo, agendar, agregado, artilharia,
    atualizar_agendas, classificacao_estrangeira, classificar, classificar_fase,
    comandos_da_rodada, comandos_de_calendario, desempate_da_partida, formar_grupos, gerar_rodadas,
    gerar_rodadas_de_grupos, lider_garantido, ligas_continentais, melhor_tecnico, partidas_do_dia,
    plan_compaction, pontos_ponderados, resolve_tie, run_virada, select_def, sortear_chave,
    tabelas_iniciais,
};
pub use cycle::{MatchDay, PostMatch, close_day, default_systems, run_day, run_stages};
pub use entities::{
    AtributosTecnico, Attributes, BoardPressureState, Club, Coach, Confederation, Contract,
    Controle, Cores, DesempenhoTemporada, EmployerKind, Ficha, GoalkeeperAttrs, LIDERANCA_INICIAL,
    Licenca, MAX_HISTORICO_NOTAS, MAX_JANELA_FORMA, MentalAttrs, Nation, NationDef,
    NationalCooldown, NationalVacancy, NivelPassado, PassadoAtleta, PhysicalAttrs, Player,
    PlayerState, Pretensoes, RankingTecnico, Referee, SeasonRatingStats, Setor, Stadium,
    TechnicalAttrs, Termos, TituloTecnico, Uniforme, VacancyReason, VarEfetivo, escalar_arbitro,
    forca_efetiva_posicao, var_efetivo,
};
pub use error::{CoreError, FichaError, RolloverError};
pub use events::{EventKind, EventPriority, GameEvent, GameEventKind, Lance, LanceComissao};
pub use gestao::{
    Atividade, AvisoTreino, ComandoGestao, Gestao, GrupoTreino, Intensidade, PedidoClube,
    PlanoTreino, PontosTreino, Previsao, Treinos, amistosos_na_fila, bonus_de_treino,
    clube_do_usuario, plano_do_auxiliar, plano_do_clube, prever, prioridade_do_clube,
    promocoes_pendentes, sequencia_ativa, sujeitos_do_evento,
};
pub use ids::{
    ClubId, CoachId, CompetitionId, ContractId, EntityId, InboxItemId, MatchId, NationId, PlayerId,
    RefereeId, StadiumId, TmpRef,
};
pub use inbox::{
    Decisao, Delegacao, Delegacoes, DelegationReason, InboxItem, InboxKind, InboxOption,
    InboxOptionId, InboxStatus, Motivo, Resposta, delegacoes_do_dia, partida_ao_vivo,
    partidas_do_usuario, politica_do_auxiliar, politica_padrao, politica_padrao_convocacao,
    politica_padrao_item,
};
pub use living_world::{
    DailyRecovery, Entrada, Lesao, PostMatchRecovery, queda_condicao, sortear_lesao,
};
pub use match_sim::{
    AdjudicationResult, Arbitro, Atuacao, ComandoAoVivo, DISTANCIA_CAMISAS, DiaAberto, EmCampo,
    JogoAoVivo, LimiteTrocas, Lineup, MatchInput, MatchPause, MatchPhase, MatchResult, MatchState,
    MatchStepUntil, OpcaoExpulsao, PlayCall, PlayTruth, PlayerMatchRating, Prelecao,
    RatingBreakdownItem, RatingItemKind, Reacao, Reorganizacao, Reserva, SACRIFICIO_PERDA_BPS,
    Shootout, ShootoutKickOutcome, ShootoutKickRecord, Sumula, Team, TeamOutcome, TiebreakMode,
    Usuario, VarAtivo, VarReviewMode, adjudicate_play, apto, assign_man_of_the_match, bola_parada,
    camisa_distinta, camisas_do_clube, compute_match_ratings, compute_match_ratings_for_result,
    compute_match_ratings_from_state, compute_player_rating, cor_da_camisa, pode_substituir,
    reorganizar_na_expulsao, simular, step_minute, team_outcome,
};
pub use mercado::{Assunto, ComandoMercado, ContratoJogador, EventoMercado, Mercado, MercadoDia};
pub use names::{NameId, NameTable};
pub use national::{
    CallupAssignment, DIVISAO_LIGA_PROPRIA, OPCAO_CONVOCAR, PosicaoRanking, comandos_convocar,
    comandos_de_convocacao, criar_ligas_estrangeiras, generate_foreign_based_players,
    generate_foreign_clubs, limite_de_trocas, melhor_lista, ranking_selecoes,
    register_national_teams, run_national_appointments, schedule_fifa_window_fixtures,
    validate_callup_list,
};
pub use parallel::par_map_sorted;
pub use records::{ClubRecords, CompetitionRecords, Placar, RecordsBook, Retrospecto};
pub use rng::{ChaCha8Rng, Rng, Sampling, SeedTree, SystemTag};
pub use tactics::posicoes::{
    Classe, Gravidade, MotivoProblema, MotivoSugestao, Problema, Sugestao, Troca, Urgencia, classe,
    eh_goleiro, melhor_para, perda_bps, sugestoes, sugestoes_ao_vivo, troca_com_remanejamento,
    validar_escalacao, validar_troca,
};
pub use tactics::{
    AjusteTatico, Contra, Escalacao, ForcaTime, GridSlotAssignment, Impedimento, Instrucao,
    LugarPortavel, Rodizio, SetPieceTakers, TaticaEmJogo, TaticaPortavel, VERSAO_TATICA,
    aplicar_rodizio, aplicar_tatica_portavel, autoescalar, definir_tatica, elegivel,
    escalacao_automatica, escalacao_prevista, escalar, escalar_automatico,
    escalar_automatico_contra, escalar_contra, escolher_formacao_ia, forca_do_time, impedimento,
    mover_na_grade, numeracao_prevista, ordem_penaltis, postura_pre_jogo, sugestao_rodizio,
};
pub use types::{
    Date, FixedSaveOptions, GrupoCompeticao, ModoJogo, Money, OpcaoAjustavel, OpcaoFixa, Recorte,
    SaveOptions, Slug, Weekday,
};
/// As regras embutidas no [`World`], para quem so depende do core.
pub use uaifoot_rules as rules;
pub use world::{Campo, Competition, Dono, IdCounters, SimState, World};

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde::de::IntoDeserializer;
    use serde::de::value::Error as DeError;

    use super::*;

    type TestResult = Result<(), CoreError>;

    // Vetor dourado: calculado por uma implementacao independente (SplitMix64 +
    // ChaCha8 + rejeicao) e congelado. Se falhar, saves e replays quebraram:
    // corrija o codigo, nao os numeros.

    fn golden(minuto: Option<u16>) -> Result<ChaCha8Rng, CoreError> {
        let data = Date::new(2027, 1, 15)?;
        Ok(SeedTree::stream(
            42,
            SystemTag::Partida,
            7,
            data,
            1234,
            minuto,
        ))
    }

    fn words(mut rng: ChaCha8Rng, n: usize) -> Vec<u32> {
        (0..n).map(|_| rng.next_u32()).collect()
    }

    #[test]
    fn golden_words() -> TestResult {
        // 20 palavras atravessam o primeiro bloco do ChaCha
        assert_eq!(
            words(golden(None)?, 20),
            [
                0x81b7_7ede,
                0x2dda_c21b,
                0x29bf_984c,
                0x9d34_fd73,
                0x1a93_8df0,
                0xdd59_68ab,
                0x7096_7e00,
                0x1af9_e64c,
                0x02aa_dc17,
                0xef35_645f,
                0x85a9_846c,
                0x3c16_4f3e,
                0x283f_8699,
                0x2d91_57b2,
                0xef3c_bbc5,
                0xb6ba_1970,
                0xb7f2_52e5,
                0xe36d_cd73,
                0x610f_3728,
                0xff6b_2594,
            ]
        );
        assert_eq!(
            words(golden(Some(0))?, 4),
            [0x07a6_91a4, 0xc521_7c65, 0x3278_2b06, 0x2de1_10cc]
        );
        assert_eq!(
            words(golden(Some(45))?, 4),
            [0xfa00_fff7, 0x96f6_241a, 0x3ce4_802a, 0x8864_d7c7]
        );
        let mut rng = golden(None)?;
        assert_eq!(
            [rng.next_u64(), rng.next_u64()],
            [0x2dda_c21b_81b7_7ede, 0x9d34_fd73_29bf_984c]
        );
        Ok(())
    }

    #[test]
    fn golden_words_before_1970() -> TestResult {
        // dia -1: trava a codificacao do dia negativo no caminho da seed
        let data = Date::new(1969, 12, 31)?;
        let rng = SeedTree::stream(42, SystemTag::Partida, 7, data, 1234, None);
        assert_eq!(
            words(rng, 4),
            [0x1bab_5c9e, 0x6747_9287, 0xa435_cdd1, 0xc44c_1ad1]
        );
        Ok(())
    }

    #[test]
    fn golden_sampling() -> TestResult {
        let mut rng = golden(None)?;
        let below: Result<Vec<_>, _> = (0..12).map(|_| rng.below(6)).collect();
        assert_eq!(below?, [0, 1, 4, 1, 2, 3, 4, 2, 1, 1, 2, 4]);
        let range: Result<Vec<_>, _> = (0..8).map(|_| rng.range_inclusive(-10, 10)).collect();
        assert_eq!(range?, [5, 4, -8, 0, 3, -2, -1, 6]);
        let chance: Result<Vec<_>, _> = (0..8).map(|_| rng.chance_bps(5_000)).collect();
        assert_eq!(
            chance?,
            [true, false, false, true, false, true, false, true]
        );
        // n logo acima de 2^31 rejeita quase metade das palavras
        let big: Result<Vec<_>, _> = (0..8).map(|_| rng.below(0x8000_0001)).collect();
        assert_eq!(
            big?,
            [
                1_472_159_359,
                360_144_602,
                1_079_701_854,
                595_452_352,
                1_907_067_902,
                626_188_472,
                1_855_418_203,
                967_468_617,
            ]
        );
        assert_eq!(rng.range_inclusive(i32::MIN, i32::MAX)?, -159_032_844);
        assert_eq!(rng.range_inclusive(i32::MIN, i32::MAX)?, 708_891_787);
        Ok(())
    }

    #[test]
    fn every_stream_argument_matters() -> TestResult {
        let d = Date::new(2027, 1, 15)?;
        let next = d.add_days(1)?;
        let tag = SystemTag::Partida;
        let base = words(SeedTree::stream(42, tag, 7, d, 1234, None), 8);
        assert_eq!(base, words(golden(None)?, 8));
        for other in [
            SeedTree::stream(43, tag, 7, d, 1234, None),
            SeedTree::stream(42, SystemTag::Mercado, 7, d, 1234, None),
            SeedTree::stream(42, tag, 8, d, 1234, None),
            SeedTree::stream(42, tag, 7, next, 1234, None),
            SeedTree::stream(42, tag, 7, d, 1235, None),
            SeedTree::stream(42, tag, 7, d, 1234, Some(0)),
        ] {
            assert_ne!(base, words(other, 8));
        }
        Ok(())
    }

    #[test]
    fn system_tag_discriminants_are_frozen() {
        use SystemTag::*;
        let tags = [
            GeracaoInicial,
            CicloDiario,
            Partida,
            Mercado,
            Clube,
            Carreira,
        ];
        assert_eq!(tags.map(|t| t as u16), [1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn system_tag_encoding_is_frozen() -> Result<(), postcard::Error> {
        use SystemTag::*;
        for (tag, byte) in [
            (GeracaoInicial, 0),
            (CicloDiario, 1),
            (Partida, 2),
            (Mercado, 3),
            (Clube, 4),
            (Carreira, 5),
        ] {
            assert_eq!(postcard::to_allocvec(&tag)?, [byte], "{tag:?}");
            assert_eq!(postcard::from_bytes::<SystemTag>(&[byte])?, tag);
        }
        Ok(())
    }

    #[test]
    fn degenerate_draws_consume_one_word_each() -> TestResult {
        let mut rng = golden(None)?;
        rng.below(1)?;
        rng.chance_bps(0)?;
        rng.chance_bps(10_000)?;
        rng.range_inclusive(-3, -3)?;
        assert_eq!(rng.next_u32(), 0x1a93_8df0); // quinta palavra dourada
        Ok(())
    }

    #[test]
    fn degenerate_sampling() -> TestResult {
        let mut rng = golden(None)?;
        for _ in 0..1_000 {
            assert_eq!(rng.below(1)?, 0);
            assert!(!rng.chance_bps(0)?);
            assert!(rng.chance_bps(10_000)?);
            assert_eq!(rng.range_inclusive(-3, -3)?, -3);
        }
        assert_eq!(rng.below(0), Err(CoreError::InvalidRange));
        assert_eq!(rng.chance_bps(10_001), Err(CoreError::InvalidRange));
        assert_eq!(rng.range_inclusive(1, 0), Err(CoreError::InvalidRange));
        Ok(())
    }

    #[test]
    fn money_limits() {
        let max = Money(i64::MAX);
        let min = Money(i64::MIN);
        let one = Money(1);
        assert_eq!(Money(i64::MAX - 1).checked_add(one), Some(max));
        assert_eq!(max.checked_add(one), None);
        assert_eq!(min.checked_sub(one), None);
        assert_eq!(max.checked_mul(2), None);
        assert_eq!(max.saturating_add(one), max);
        assert_eq!(min.saturating_sub(one), min);
        assert_eq!(max.saturating_mul(-2), min);
        assert_eq!(Money(250).checked_sub(Money(300)), Some(Money(-50)));
        assert_eq!(Money(250).checked_mul(3), Some(Money(750)));
    }

    #[test]
    fn date_calendar() -> TestResult {
        for (ymd, days, weekday) in [
            ((1, 1, 1), -719_162, Weekday::Segunda),
            ((1969, 12, 31), -1, Weekday::Quarta),
            ((1970, 1, 1), 0, Weekday::Quinta),
            ((2000, 2, 29), 11_016, Weekday::Terca),
            ((2024, 2, 28), 19_781, Weekday::Quarta),
            ((2027, 1, 15), 20_833, Weekday::Sexta),
            ((2027, 1, 16), 20_834, Weekday::Sabado),
            ((2027, 1, 17), 20_835, Weekday::Domingo),
            ((9999, 12, 31), 2_932_896, Weekday::Sexta),
        ] {
            let date = Date::new(ymd.0, ymd.1, ymd.2)?;
            assert_eq!((date.days(), date.weekday()), (days, weekday), "{ymd:?}");
            assert_eq!((date.year(), date.month(), date.day()), ymd);
        }
        let eve = Date::new(2024, 2, 28)?;
        assert_eq!(eve.add_days(1)?, Date::new(2024, 2, 29)?);
        assert_eq!(eve.add_days(2)?, Date::new(2024, 3, 1)?);
        assert_eq!(eve.add_days(2)?.add_days(-2)?, eve);
        assert_eq!(Date::new(2025, 3, 1)?.days_since(eve), 367);
        assert_eq!(eve.days_since(Date::new(2024, 3, 1)?), -2);
        Ok(())
    }

    #[test]
    fn date_walks_the_whole_range() -> TestResult {
        let mut date = Date::new(1, 1, 1)?;
        let end = Date::new(9999, 12, 31)?;
        while date < end {
            let next = date.add_days(1)?;
            let (y, m, d) = (date.year(), date.month(), date.day());
            let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
            let last = match m {
                2 => 28 + u8::from(leap),
                4 | 6 | 9 | 11 => 30,
                _ => 31,
            };
            let expected = match (m, d == last) {
                (_, false) => (y, m, d + 1),
                (12, true) => (y + 1, 1, 1),
                (_, true) => (y, m + 1, 1),
            };
            assert_eq!((next.year(), next.month(), next.day()), expected);
            date = next;
        }
        Ok(())
    }

    #[test]
    fn date_rejects_invalid_input() -> TestResult {
        for (y, m, d) in [
            (2023, 2, 29),
            (1900, 2, 29),
            (2024, 4, 31),
            (2024, 0, 1),
            (2024, 13, 1),
            (2024, 1, 0),
            (2024, 1, 255),
        ] {
            assert!(
                matches!(Date::new(y, m, d), Err(CoreError::InvalidDate { .. })),
                "{y}-{m}-{d}"
            );
        }
        let out = Err(CoreError::DateOutOfRange);
        assert_eq!(Date::new(0, 12, 31), out);
        assert_eq!(Date::new(10_000, 1, 1), out);
        assert_eq!(Date::new(1, 1, 1)?.add_days(-1), out);
        assert_eq!(Date::new(9999, 12, 31)?.add_days(1), out);
        assert_eq!(Date::new(2024, 1, 1)?.add_days(i32::MAX), out);
        assert_eq!(Date::new(1, 1, 1)?.add_days(i32::MIN), out);
        Ok(())
    }

    #[test]
    fn deserialization_validates() {
        let date =
            |days: i32| Date::deserialize(IntoDeserializer::<DeError>::into_deserializer(days));
        assert_eq!(date(0).ok(), Date::new(1970, 1, 1).ok());
        assert!(matches!(date(i32::MAX), Err(e) if e.to_string().contains("data fora da faixa")));
        let slug = |s: &str| Slug::deserialize(IntoDeserializer::<DeError>::into_deserializer(s));
        assert_eq!(
            slug("jog-fonte-007").as_ref().map(Slug::as_str).ok(),
            Some("jog-fonte-007")
        );
        for bad in ["", "Galo", "a b", "../a", "a/b", "jo\u{e3}o"] {
            assert!(
                matches!(slug(bad), Err(e) if e.to_string().contains("slug invalido")),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn arena_is_ordered_and_never_overwrites() -> TestResult {
        let mut arena: Arena<PlayerId, &str> = Arena::new();
        assert!(arena.is_empty());
        arena.insert(PlayerId(9), "c")?;
        arena.insert(PlayerId(1), "a")?;
        arena.insert(PlayerId(4), "b")?;
        assert_eq!(
            arena.insert(PlayerId(1), "x"),
            Err(CoreError::DuplicateId {
                kind: "PlayerId",
                id: 1
            })
        );
        *arena.get_mut(PlayerId(4))? = "B";
        assert_eq!(
            arena.iter().collect::<Vec<_>>(),
            [
                (PlayerId(1), &"a"),
                (PlayerId(4), &"B"),
                (PlayerId(9), &"c")
            ]
        );
        assert_eq!(arena.len(), 3);
        let missing = CoreError::NotFound {
            kind: "PlayerId",
            id: 2,
        };
        assert_eq!(arena.get(PlayerId(2)), Err(missing.clone()));
        assert_eq!(arena.get_mut(PlayerId(2)), Err(missing));
        Ok(())
    }

    #[test]
    fn names_are_interned_and_index_is_rebuilt() -> Result<(), Box<dyn std::error::Error>> {
        let mut table = NameTable::default();
        let a = table.intern("Ana")?;
        let b = table.intern("Bia")?;
        assert_eq!((a, b, table.intern("Ana")?), (NameId(0), NameId(1), a));
        assert_eq!((table.len(), table.get(b)?), (2, "Bia"));
        assert!(matches!(
            table.get(NameId(2)),
            Err(crate::CoreError::NotFound {
                kind: "NameId",
                id: 2
            })
        ));

        let list: Vec<String> = table.clone().into();
        let mut loaded =
            NameTable::deserialize(IntoDeserializer::<DeError>::into_deserializer(list))?;
        assert_eq!(loaded, table);
        assert_eq!(loaded.intern("Bia")?, b);
        assert_eq!(loaded.intern("Caio")?, NameId(2));
        Ok(())
    }

    #[test]
    fn loaded_duplicate_name_keeps_the_first_id() -> Result<(), Box<dyn std::error::Error>> {
        let bytes = postcard::to_allocvec(&["Ana", "Bia", "Ana"].map(String::from).to_vec())?;
        let mut table: NameTable = postcard::from_bytes(&bytes)?;
        assert_eq!(table.intern("Ana")?, NameId(0));
        assert_eq!((table.len(), table.get(NameId(2))?), (3, "Ana"));
        Ok(())
    }

    #[test]
    fn arena_rejects_duplicate_id_on_load() {
        // mapa de 2 entradas: (id, valor)
        let load = |bytes: &[u8]| postcard::from_bytes::<Arena<PlayerId, u8>>(bytes);
        assert!(load(&[2, 1, 10, 2, 20]).is_ok());
        assert!(matches!(
            load(&[2, 1, 10, 1, 20]),
            Err(postcard::Error::SerdeDeCustom)
        ));
    }

    #[test]
    fn postcard_round_trip() -> Result<(), Box<dyn std::error::Error>> {
        let mut table = NameTable::default();
        table.intern("Ana")?;
        table.intern("Bia")?;
        let bytes = postcard::to_allocvec(&table)?;
        let list = vec!["Ana".to_owned(), "Bia".to_owned()];
        assert_eq!(bytes, postcard::to_allocvec(&list)?);
        assert_eq!(postcard::from_bytes::<NameTable>(&bytes)?, table);

        let date = Date::new(1969, 12, 31)?;
        let bytes = postcard::to_allocvec(&date)?;
        assert_eq!(bytes, postcard::to_allocvec(&-1i32)?);
        assert_eq!(postcard::from_bytes::<Date>(&bytes)?, date);

        let slug = Slug::try_from("jog-fonte-007".to_owned())?;
        let bytes = postcard::to_allocvec(&slug)?;
        assert_eq!(bytes, postcard::to_allocvec("jog-fonte-007")?);
        assert_eq!(postcard::from_bytes::<Slug>(&bytes)?, slug);

        let mut arena: Arena<PlayerId, Money> = Arena::new();
        arena.insert(PlayerId(9), Money(-5))?;
        arena.insert(PlayerId(1), Money(7))?;
        let bytes = postcard::to_allocvec(&arena)?;
        assert_eq!(
            postcard::from_bytes::<Arena<PlayerId, Money>>(&bytes)?,
            arena
        );
        Ok(())
    }
}

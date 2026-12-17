//! Projecoes somente leitura do [`World`](uaifoot_core::World).

pub mod calendar;
pub mod career;
pub mod clubs;
pub mod coaches;
pub mod comparar;
pub mod competitions;
pub mod confirmacoes;
pub mod cursos;
pub mod feed;
pub mod gestao;
pub mod home;
pub mod inbox;
pub mod match_live;
pub mod mercado;
pub mod national;
pub mod partida_extras;
pub mod player;
pub mod records;
pub mod squad;
pub mod tactics;
pub mod temporada;

pub use calendar::{
    AgendaView, CalendarDayEntry, CalendarEntryKind, CalendarEntryView, CalendarFilter,
    CalendarMatchDto, CalendarRequest, CalendarScope, CalendarView, CommitmentKind,
    UpcomingCommitment, agenda_view, calendar_view,
};
pub use career::{
    CarreiraView, ClubOfferDto, DismissalView, FixedSaveOptionsView, FreeModeClubDto, OffersView,
    PlayerSectorDto, PropostaView, SaveOptionsView, SeasonAwardPlayerDto, SeasonBoardEvaluationDto,
    SeasonCompetitionSummaryDto, SeasonEndView, SeasonReportView, SettingsView,
    VarCompetitionOptionView, carreira_view, dismissal_view, offers_view, relatorio_temporada_view,
    season_end_view, settings_view,
};
pub use career::{
    DecadaView, EscopoPremios, FiltroPremios, HistoricoCarreiraView, PremioView,
    TemporadaCarreiraView, competicoes_premiadas_view, historico_carreira_view, pais_da_competicao,
    premios_view, titulos_do_jogador_view,
};
pub use clubs::{
    ClubMatchView, ClubRowView, ClubSheetView, ScreenActionHit, SearchHit, club_sheet_view,
    clubs_view, search_screens_actions, search_view,
};
pub use coaches::{
    CoachRankingRowView, CoachSheetView, RankingTecnicosRequest, RankingTecnicosView,
    coach_sheet_view, previsao_reputacao, ranking_tecnicos_view,
};
pub use competitions::{
    BracketView, CbfRankingRowView, CbfRankingView, ClubCampaignView, CompetitionHistoryView,
    CompetitionSheetView, GroupTablesView, HistorySeasonView, LeagueTableView, LegView,
    LiveTableView, NextPhaseView, PhaseSheetView, PhaseTablesView, ScorerView, SeasonHistoryView,
    StandingView, TieView, bracket_view, cbf_ranking_view, competition_sheet_view,
    group_tables_view, history_seasons, league_table_view, live_table_view, season_history_view,
};
pub use competitions::{RoundStarView, RoundTeamView, round_team_view};
pub use competitions::{WorldCompetitionView, world_competitions_view};
pub use cursos::{AuxiliarOpcaoView, CursoView, CursosView, cursos_view};
pub use feed::{FeedRequest, FeedView, feed_view};
pub use gestao::{
    AmistosoView, AmistososView, CotaView, FinancasView, MetaView, MeuClubeView, ObraView,
    SetorView, TreinoView, amistosos_view, financas_view, metas_de_patrocinio, metas_view,
    meu_clube_view, treino_view,
};
pub use gestao::{JogoTorneioView, TorneioView, proposta_torneio, torneio_view};
pub use home::feed_page;
pub use inbox::{InboxItemView, InboxView, inbox_view};
pub use match_live::{
    MatchRatingsView, PlayerRatingView, RatingItemView, match_ratings_view, project_match_ratings,
};
pub use mercado::{
    BuscaFiltro, ContratoLinha, MercadoLinha, PropostaLinha, busca_view, contratos_view,
    observados_view, paises_view, propostas_view, resposta_na_fila,
};
pub use national::{RankingSelecaoView, progresso_selecao_view, ranking_selecoes_view};
pub use player::{player_drawer_dto, player_drawer_view, player_view};
pub use records::{
    ClubRecordsView, ClubSeasonView, ClubTrophyRoomView, CoachClubTitlesView, CoachTrophyRoomView,
    CompetitionEndView, CompetitionRecordsView, TrophyKind, TrophyShelfView, TrophyTimelineView,
    club_records_view, club_seasons_view, club_trophy_room_view, coach_trophy_room_view,
    competition_ends_view, competition_records_view,
};
pub use squad::{squad_dto, squad_view};
pub use tactics::{TacticsView, TitularView, tactics_view};

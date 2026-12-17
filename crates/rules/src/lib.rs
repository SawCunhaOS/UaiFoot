//! Tipos serde das regras configuraveis. Sem logica de simulacao.
//!
//! Referencias sao `id`s textuais de pack; quem valida e `uaifoot-pack`.

use serde::{Deserialize, Serialize};

pub mod career_rules;
pub mod club_rules;
pub mod competition;
pub mod difficulty;
pub mod finance_rules;
pub mod laws;
pub mod market_rules;
pub mod player_rules;

pub use career_rules::{
    AvaliacaoRules, BoardProfile, CandidaturaRules, CbfRankingRules, CoachRankingWeights,
    ConfiancaRules, CursosRules, EvolucaoRules, FaixaDivisao, IaRules, LicencaRules, OfertasRules,
    PesosAtributos, PesosLicenca, PesosPassado, PremiosRules, RegrasCarreira,
    ReputacaoInicialRules, SelecaoRules, ValorPorLicenca,
};
pub use club_rules::{
    ClassicoRules, ObraDef, RegrasClube, RegrasEstadio, RegrasPatrocinio, RegrasPeneira, TipoObra,
};
pub use competition::{
    Calendario, CbfRankingSetup, CompetitionDef, Confederation, ContinentalCup,
    ContinentalSlotRule, DiaDoAno, DrawConstraint, EliminationDef, EntrySource, FifaWindow,
    GroupConstraint, GroupsDef, HomeRule, LeagueDef, LegMode, MAX_CLUBES_CHAVE, MAX_CLUBES_LIGA,
    Pairing, PointsDef, PreferredWeekday, PrizeRule, RankedLeague, ScheduleWindow, StageDef,
    TabelaContinental, Tiebreaker, Turnos, WorldCupWindow, ZoneDef, ZoneKind,
};
pub use difficulty::{DifficultyPreset, Dificuldade, NEUTRO_BPS, escala_bps};
pub use finance_rules::RegrasFinancas;
pub use laws::{
    FaixaSegundos, LawsDef, ReviewablePlay, SubstitutionRules, TiebreakRules, TimeCountRules,
    VarConfig,
};
pub use market_rules::{MesDia, RegrasMercado};
pub use player_rules::{
    Attribute, Celula, Familiarity, FamiliarityLoss, Formation, FormationId, Funcao, PesosSetores,
    PlayStyle, PlayerRulesDef, Position, Posture, PotentialBand, PotentialThresholds,
    RatingTableDef, RecoveryRules, RegrasJogador, RegrasLesao, RegrasTatica, TraitId,
};

/// Conjunto de regras de um pack (`regras/<id>.ron`).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleSet {
    pub id: String,
    pub jogadores: RegrasJogador,
    pub carreira: RegrasCarreira,
    pub clubes: RegrasClube,
    /// Leis do Jogo e protocolo do VAR das competicoes que apontam o conjunto.
    pub leis: LawsDef,
    /// Grade, formacoes e pesos da tatica.
    pub tatica: RegrasTatica,
    /// Tabela inteira de notas pos-jogo em meias estrelas e efeitos na moral.
    pub notas: RatingTableDef,
    /// Multiplicadores do preset de dificuldade; o pack nao precisa dizer.
    #[serde(default)]
    pub dificuldade: Dificuldade,
    /// Épico 11: o mercado de jogadores; o pack não precisa dizer.
    #[serde(default)]
    pub mercado: RegrasMercado,
    /// Épico 10: cotas, salários e crise; o pack antigo usa o padrão.
    #[serde(default)]
    pub financas: RegrasFinancas,
}

//! Contrato de trabalho do tecnico: base comum a clubes e selecoes.

use serde::{Deserialize, Serialize};

use crate::{ClubId, CoachId, ContractId, Date, Money, NationId};

/// Quem contrata. Um tecnico tem no maximo um contrato de cada tipo.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum EmployerKind {
    Clube(ClubId),
    Selecao(NationId),
}

/// As clausulas negociaveis de uma proposta ou de um contrato. Valores em
/// centavos; multas e bonus ja calculados.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Termos {
    /// Anual, `duracao_anos` (`1..=4`).
    pub salario: Money,
    pub duracao_anos: u8,
    /// Paga pelo clube se romper.
    pub multa_clube: Money,
    /// Paga pelo tecnico se romper.
    pub multa_tecnico: Money,
    pub bonus_meta: Money,
    pub orcamento: Money,
    /// `0..=100`.
    pub autonomia: u8,
    /// Veda a selecao.
    pub exclusividade: bool,
}

/// A pressao da diretoria sobre o tecnico; a meta e em pontos nos proximos
/// `games_remaining` jogos.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum BoardPressureState {
    Normal,
    Alert { min_points: u8, games_remaining: u8 },
    Ultimatum { min_points: u8, games_remaining: u8 },
}

/// So `apply` cria; o `id` nasce la.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Contract {
    pub id: ContractId,
    pub coach_id: CoachId,
    pub employer: EmployerKind,
    pub start_date: Date,
    pub end_date: Date,
    pub salary: Money,
    pub club_buyout: Money,
    pub coach_buyout: Money,
    pub goal_bonus: Money,
    pub transfer_budget: Money,
    pub autonomy: u8,
    pub exclusive_to_club: bool,
    /// Confianca da diretoria, `0..=100`; so deltas a mudam.
    pub board_confidence: u8,
    /// Confianca da torcida, `0..=100`; so deltas a mudam.
    pub fan_confidence: u8,
    pub pressure: BoardPressureState,
    /// Multa que o clube deve ao tecnico demitido (registro; sem caixa no 0.1).
    pub severance_due: Money,
}

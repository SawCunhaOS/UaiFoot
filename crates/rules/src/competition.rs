//! Definicoes declarativas de competicoes e calendario.

use serde::{Deserialize, Serialize};

/// Uma competicao (`competicoes/<id>.ron`).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompetitionDef {
    pub id: String,
    pub nome: String,
    /// `id` do [`RuleSet`](crate::RuleSet).
    pub regras: String,
    /// `id`s dos clubes participantes.
    pub participantes: Vec<String>,
    /// Primeira temporada em que a definicao vale.
    pub valid_from: u16,
    /// Ultima temporada; `None` = sem fim.
    pub valid_until: Option<u16>,
    /// A competicao tem estrutura de VAR; sem isto a opcao do save nao o liga.
    #[serde(default)]
    pub var_disponivel: bool,
    /// Estado do VAR quando o save nao diz nada.
    #[serde(default)]
    pub var_padrao_ativo: bool,
    /// So se aplica com o VAR efetivo ligado.
    #[serde(default)]
    pub impedimento_semiautomatico: bool,
    /// So se aplica com o VAR efetivo ligado.
    #[serde(default)]
    pub var_revisa_escanteio: bool,
    /// Fases na ordem de disputa; sem fases a competicao nao gera jogos.
    #[serde(default)]
    pub fases: Vec<StageDef>,
}

impl CompetitionDef {
    /// A definicao vale na temporada `ano`?
    pub fn vigente(&self, ano: u16) -> bool {
        self.valid_from <= ano && self.valid_until.is_none_or(|ate| ano <= ate)
    }
}

/// Competicoes disputadas (`calendario.ron`).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Calendario {
    /// `id`s de [`CompetitionDef`].
    pub competicoes: Vec<String>,
    /// Dia em que a temporada vira; `None` = sem virada.
    #[serde(default)]
    pub virada: Option<DiaDoAno>,
}

/// Um dia que existe todo ano (29/02 e recusado por `pack validate`).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiaDoAno {
    pub mes: u8,
    pub dia: u8,
}

/// Maximo de clubes de uma liga: os jogos de turno e returno precisam caber nos
/// 16 bits da chave do `TmpRef`.
pub const MAX_CLUBES_LIGA: u16 = 256;

/// Criterio de desempate da tabela, na ordem em que o pack os lista.
// O serde grava a posicao da declaracao: variante nova vai no fim.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Tiebreaker {
    Points,
    Wins,
    GoalDiff,
    GoalsFor,
    HeadToHead,
    FewestRedCards,
    FewestYellowCards,
    DrawLot,
}

/// Natureza de uma zona da tabela.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ZoneKind {
    Promotion,
    Qualification,
    Neutral,
    Relegation,
}

/// Faixa de posicoes (1-based, inclusiva) com rotulo textual vindo do pack.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ZoneDef {
    pub from_pos: u16,
    pub to_pos: u16,
    pub label: String,
    pub kind: ZoneKind,
}

/// De onde vem os participantes de uma fase.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum EntrySource {
    /// Numero fixo de clubes: os `participantes` da competicao.
    Fixed(u16),
}

/// Premio por posicao final, em centavos.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrizeRule {
    pub posicao: u16,
    pub valor: u64,
}

/// Turno unico ou turno e returno.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Turnos {
    Unico,
    TurnoEReturno,
}

/// Pontos por resultado (zeraveis por fase).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PointsDef {
    pub vitoria: u8,
    pub empate: u8,
    pub derrota: u8,
}

impl Default for PointsDef {
    fn default() -> Self {
        Self {
            vitoria: 3,
            empate: 1,
            derrota: 0,
        }
    }
}

/// Fase de pontos corridos.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeagueDef {
    pub entrada: EntrySource,
    pub turnos: Turnos,
    /// Uma data por rodada, em ordem, dentro do ano da temporada.
    pub datas: Vec<DiaDoAno>,
    #[serde(default)]
    pub pontos: PointsDef,
    pub desempates: Vec<Tiebreaker>,
    #[serde(default)]
    pub zonas: Vec<ZoneDef>,
    #[serde(default)]
    pub premios: Vec<PrizeRule>,
    /// Numero impar de clubes e aceito: cada rodada um clube folga.
    #[serde(default)]
    pub folga_prevista: bool,
}

/// Fase de uma competicao.
// O serde grava a posicao da declaracao: variante nova vai no fim.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum StageDef {
    League(LeagueDef),
}

impl LeagueDef {
    /// Numero de clubes da fase.
    pub fn clubes(&self) -> u16 {
        match self.entrada {
            EntrySource::Fixed(n) => n,
        }
    }

    /// Numero de rodadas: `n - 1` por turno com `n` par, `n` com folga.
    pub fn rodadas(&self) -> usize {
        let n = usize::from(self.clubes());
        let turno = if n.is_multiple_of(2) {
            n.saturating_sub(1)
        } else {
            n
        };
        match self.turnos {
            Turnos::Unico => turno,
            Turnos::TurnoEReturno => turno.saturating_mul(2),
        }
    }

    /// Recusa definicoes que o motor nao sabe executar; o motivo e fixo para
    /// o `PackError::InvalidCompetition`. A existencia de cada data no
    /// calendario e conferida pelo pack.
    pub fn validate(&self) -> Result<(), &'static str> {
        let n = self.clubes();
        if !(2..=MAX_CLUBES_LIGA).contains(&n) {
            return Err("a liga precisa de 2 a 256 clubes");
        }
        if !n.is_multiple_of(2) && !self.folga_prevista {
            return Err("numero impar de clubes sem folga prevista");
        }
        if self.datas.len() != self.rodadas() {
            return Err("a liga precisa de exatamente uma data por rodada");
        }
        if !self
            .datas
            .is_sorted_by(|a, b| (a.mes, a.dia) < (b.mes, b.dia))
        {
            return Err("datas das rodadas fora de ordem ou repetidas");
        }
        if self.pontos.vitoria < self.pontos.empate {
            return Err("a vitoria nao pode valer menos que o empate");
        }
        if self.desempates.is_empty() {
            return Err("lista de desempates vazia");
        }
        for (i, t) in self.desempates.iter().enumerate() {
            if self.desempates.iter().take(i).any(|o| o == t) {
                return Err("desempate repetido");
            }
        }
        if !self.desempates.contains(&Tiebreaker::Points) {
            return Err("os desempates precisam incluir Points");
        }
        if self.desempates.last() != Some(&Tiebreaker::DrawLot) {
            return Err("o ultimo desempate deve ser o sorteio");
        }
        for (i, z) in self.zonas.iter().enumerate() {
            if z.from_pos == 0 || z.from_pos > z.to_pos || z.to_pos > n {
                return Err("zona fora da tabela");
            }
            let sobrepoe = |o: &ZoneDef| o.from_pos <= z.to_pos && z.from_pos <= o.to_pos;
            if self.zonas.iter().take(i).any(sobrepoe) {
                return Err("zonas sobrepostas");
            }
        }
        if self.premios.iter().any(|p| p.posicao == 0 || p.posicao > n) {
            return Err("premio para posicao fora da tabela");
        }
        Ok(())
    }
}

impl StageDef {
    pub fn validate(&self) -> Result<(), &'static str> {
        match self {
            Self::League(l) => l.validate(),
        }
    }
}

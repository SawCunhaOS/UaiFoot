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

/// Maximo de clubes de uma chave eliminatoria.
pub const MAX_CLUBES_CHAVE: u16 = 256;

/// Jogos de um confronto eliminatorio. Empate (no jogo ou no agregado) vai
/// direto aos penaltis: nao ha gol qualificado fora de casa.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum LegMode {
    Single,
    TwoLegs,
}

impl LegMode {
    pub fn jogos(self) -> usize {
        match self {
            Self::Single => 1,
            Self::TwoLegs => 2,
        }
    }
}

/// Quem manda os jogos do confronto.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum HomeRule {
    /// Sorteio.
    Draw,
    /// O melhor colocado manda o jogo unico ou o de volta.
    BetterSeed,
    /// Campo neutro no estadio de `id` dado; o mandante nominal e sorteado.
    NeutralVenue { stadium: String },
}

/// Restricao do sorteio da primeira rodada. A campanha e a ordem dos
/// `participantes` da competicao, do melhor para o pior; as rodadas seguintes
/// seguem a chave (vencedor do confronto 1 x do 2, e assim por diante).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum DrawConstraint {
    /// Pote unico.
    Open,
    /// A metade de melhor campanha so enfrenta a outra metade.
    TwoPots,
    /// Cruzamento fixo por campanha (1 x ultimo), sem sorteio: o 1o e o 2o so
    /// se encontram na decisao.
    Seeded,
}

/// Fase eliminatoria.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EliminationDef {
    pub entrada: EntrySource,
    pub jogos: LegMode,
    pub mando: HomeRule,
    pub sorteio: DrawConstraint,
    /// Uma data por jogo de cada rodada, em ordem, dentro do ano da temporada.
    pub datas: Vec<DiaDoAno>,
}

impl EliminationDef {
    /// Numero de clubes da fase.
    pub fn clubes(&self) -> u16 {
        match self.entrada {
            EntrySource::Fixed(n) => n,
        }
    }

    /// As regras comuns as tres fases eliminatorias, para `rodadas` rodadas.
    fn validate(&self, rodadas: usize) -> Result<(), &'static str> {
        let n = self.clubes();
        if !(2..=MAX_CLUBES_CHAVE).contains(&n) || !n.is_power_of_two() {
            return Err("a chave precisa de 2, 4, 8 ... 256 clubes");
        }
        if self.datas.len() != rodadas * self.jogos.jogos() {
            return Err("a chave precisa de exatamente uma data por jogo de cada rodada");
        }
        if !self
            .datas
            .is_sorted_by(|a, b| (a.mes, a.dia) < (b.mes, b.dia))
        {
            return Err("datas dos jogos fora de ordem ou repetidas");
        }
        if matches!(&self.mando, HomeRule::NeutralVenue { stadium } if stadium.is_empty()) {
            return Err("sede neutra sem estadio");
        }
        Ok(())
    }
}

/// Fase de uma competicao.
// O serde grava a posicao da declaracao: variante nova vai no fim.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum StageDef {
    League(LeagueDef),
    /// Rodadas eliminatorias ate sobrar o campeao.
    Knockout(EliminationDef),
    /// Uma unica rodada de confrontos: metade dos clubes vence (ex.: acesso).
    Playoff(EliminationDef),
    /// Um unico confronto entre dois clubes.
    Final(EliminationDef),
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
    /// Numero de clubes da fase.
    pub fn clubes(&self) -> u16 {
        match self {
            Self::League(l) => l.clubes(),
            Self::Knockout(e) | Self::Playoff(e) | Self::Final(e) => e.clubes(),
        }
    }

    /// Os dias do ano dos jogos da fase.
    pub fn datas(&self) -> &[DiaDoAno] {
        match self {
            Self::League(l) => &l.datas,
            Self::Knockout(e) | Self::Playoff(e) | Self::Final(e) => &e.datas,
        }
    }

    /// A definicao e o numero de rodadas de uma fase eliminatoria.
    pub fn eliminatoria(&self) -> Option<(&EliminationDef, usize)> {
        match self {
            Self::League(_) => None,
            // log2 do numero de clubes
            Self::Knockout(e) => Some((e, e.clubes().checked_ilog2().unwrap_or(0) as usize)),
            Self::Playoff(e) | Self::Final(e) => Some((e, 1)),
        }
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        match self {
            Self::League(l) => l.validate(),
            Self::Final(e) if e.clubes() != 2 => Err("a final precisa de exatamente 2 clubes"),
            Self::Knockout(e) | Self::Playoff(e) | Self::Final(e) => {
                e.validate(self.eliminatoria().map_or(0, |(_, rodadas)| rodadas))
            }
        }
    }
}

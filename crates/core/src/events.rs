//! Eventos estruturados do dia: so tipos, IDs e numeros; o texto e da UI (AD-6).

use serde::{Deserialize, Serialize};

use crate::{ClubId, Date, MatchId, PlayerId};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum EventPriority {
    Interrompe,
    Feed,
    Silencioso,
}

/// Um lance de partida: quem, em que jogo e quando.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Lance {
    pub partida: MatchId,
    /// O clube do `jogador`.
    pub clube: ClubId,
    pub jogador: PlayerId,
    /// Minuto do relogio, `1..=90`.
    pub minuto: u8,
    /// Minuto de acrescimo alem de 45 ou 90; `0` no tempo normal.
    pub acrescimo: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum GameEventKind {
    ComandoRecebido {
        codigo: u32,
    },
    DiaEncerrado,
    MesIniciado,
    ViradaDeTemporada,
    GolMarcado(Lance),
    AssistenciaFeita(Lance),
    ChuteDado(Lance),
    DesarmeFeito(Lance),
    EscanteioConquistado(Lance),
    FaltaCometida(Lance),
    DefesaDificilFeita(Lance),
    /// O gol vale para o adversario do clube do lance.
    GolContraMarcado(Lance),
    /// Marcado a favor do clube do lance; o jogador e o batedor.
    PenaltiMarcado(Lance),
    ImpedimentoMarcado(Lance),
    /// A partida do dia nao pode comecar (falta XI apto).
    PartidaNaoRealizada {
        partida: MatchId,
    },
}

/// O tipo de um [`GameEventKind`], sem os dados: o que o usuario escolhe nas
/// interrupcoes. Variante nova vai no fim (o save grava a posicao).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum EventKind {
    ComandoRecebido,
    DiaEncerrado,
    MesIniciado,
    ViradaDeTemporada,
    GolMarcado,
    AssistenciaFeita,
    ChuteDado,
    DesarmeFeito,
    EscanteioConquistado,
    FaltaCometida,
    DefesaDificilFeita,
    GolContraMarcado,
    PenaltiMarcado,
    ImpedimentoMarcado,
    PartidaNaoRealizada,
}

impl GameEventKind {
    /// O lance, se o evento e de partida.
    pub const fn lance(self) -> Option<Lance> {
        match self {
            Self::GolMarcado(l)
            | Self::AssistenciaFeita(l)
            | Self::ChuteDado(l)
            | Self::DesarmeFeito(l)
            | Self::EscanteioConquistado(l)
            | Self::FaltaCometida(l)
            | Self::DefesaDificilFeita(l)
            | Self::GolContraMarcado(l)
            | Self::PenaltiMarcado(l)
            | Self::ImpedimentoMarcado(l) => Some(l),
            Self::ComandoRecebido { .. }
            | Self::DiaEncerrado
            | Self::MesIniciado
            | Self::ViradaDeTemporada
            | Self::PartidaNaoRealizada { .. } => None,
        }
    }

    /// O [`GameEvent::minute`] deste evento.
    pub fn minuto(self) -> Option<u16> {
        self.lance().map(|l| u16::from(l.minuto))
    }

    /// O tipo deste evento; o `match` exaustivo impede evento sem [`EventKind`].
    pub const fn kind(self) -> EventKind {
        match self {
            Self::ComandoRecebido { .. } => EventKind::ComandoRecebido,
            Self::DiaEncerrado => EventKind::DiaEncerrado,
            Self::MesIniciado => EventKind::MesIniciado,
            Self::ViradaDeTemporada => EventKind::ViradaDeTemporada,
            Self::GolMarcado(_) => EventKind::GolMarcado,
            Self::AssistenciaFeita(_) => EventKind::AssistenciaFeita,
            Self::ChuteDado(_) => EventKind::ChuteDado,
            Self::DesarmeFeito(_) => EventKind::DesarmeFeito,
            Self::EscanteioConquistado(_) => EventKind::EscanteioConquistado,
            Self::FaltaCometida(_) => EventKind::FaltaCometida,
            Self::DefesaDificilFeita(_) => EventKind::DefesaDificilFeita,
            Self::GolContraMarcado(_) => EventKind::GolContraMarcado,
            Self::PenaltiMarcado(_) => EventKind::PenaltiMarcado,
            Self::ImpedimentoMarcado(_) => EventKind::ImpedimentoMarcado,
            Self::PartidaNaoRealizada { .. } => EventKind::PartidaNaoRealizada,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GameEvent {
    pub date: Date,
    /// Minuto do relogio (o acrescimo fica no [`Lance`]); `None` fora de
    /// partidas.
    pub minute: Option<u16>,
    /// Posicao no dia, dada depois da barreira, na ordem de aplicacao.
    pub seq: u32,
    pub priority: EventPriority,
    pub kind: GameEventKind,
}

//! Eventos estruturados do dia: so tipos, IDs e numeros; o texto e da UI (AD-6).

use serde::{Deserialize, Serialize};
use uaifoot_rules::ReviewablePlay;

use crate::{
    ClubId, CoachId, CompetitionId, Date, InboxItemId, InboxOptionId, MatchId, Money, PlayCall,
    PlayerId, Premio, Reacao, ShootoutKickRecord, VarReviewMode,
};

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
    /// Minuto do relogio, `1..=90`; com a prorrogacao, alem disso.
    pub minuto: u8,
    /// Minuto de acrescimo alem do fim do tempo; `0` no tempo normal.
    pub acrescimo: u8,
}

/// Um cartao ao tecnico.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LanceComissao {
    pub partida: MatchId,
    pub clube: ClubId,
    pub tecnico: CoachId,
    pub minuto: u8,
    pub acrescimo: u8,
    /// `false`: amarelo.
    pub vermelho: bool,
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
    CartaoAmarelo(Lance),
    CartaoVermelho(Lance),
    /// Falta do jogador em que o jogo seguiu.
    VantagemConcedida(Lance),
    /// Atendido; o atleta de linha espera fora.
    AtendimentoMedico(Lance),
    /// Lesao incapacitante.
    JogadorLesionado(Lance),
    SeguiuNoSacrificio(Lance),
    SubstituicaoFeita {
        /// De quem saiu.
        lance: Lance,
        entrou: PlayerId,
    },
    /// O jogador estourou o prazo de uma reposicao ou da saida na troca.
    ContagemEstourada(Lance),
    /// O lateral passou ao clube do lance.
    LateralRevertido(Lance),
    CartaoComissao(LanceComissao),
    AuxiliarNoComando {
        partida: MatchId,
        clube: ClubId,
    },
    /// Um time ficou abaixo do minimo em campo.
    VitoriaPorWo {
        partida: MatchId,
        vencedor: ClubId,
    },
    /// O VAR mudou o apito de campo.
    DecisaoRevisada {
        /// De quem se julgava; num cartao, quem o merecia.
        lance: Lance,
        tipo: ReviewablePlay,
        /// Nunca [`VarReviewMode::SilentConfirm`].
        modo: VarReviewMode,
        segundos: u16,
        campo: PlayCall,
        decisao: PlayCall,
    },
    /// O confronto empatou e vai para a prorrogacao.
    ExtraTimeStarted {
        partida: MatchId,
    },
    PenaltyShootoutKick {
        partida: MatchId,
        cobranca: ShootoutKickRecord,
        /// Da disputa, ja com esta cobranca: mandante e visitante.
        placar: [u8; 2],
    },
    PenaltyShootoutEnded {
        partida: MatchId,
        vencedor: ClubId,
        placar: [u8; 2],
    },
    /// Craque do jogo eleito no pos-jogo.
    CraqueDoJogoEleito {
        partida: MatchId,
        jogador: PlayerId,
        /// Nota em meias estrelas (`1..=20` = `0,5..=10,0`).
        half_stars: u8,
    },
    /// Atleta com nota >= 8,0 indicado para a selecao da rodada.
    SelecaoDaRodadaEleito {
        partida: MatchId,
        jogador: PlayerId,
        /// Nota em meias estrelas (`1..=20` = `0,5..=10,0`).
        half_stars: u8,
    },
    /// O usuario respondeu o item da caixa de entrada.
    InboxRespondido {
        item: InboxItemId,
        opcao: InboxOptionId,
    },
    /// O prazo venceu e a `politica_padrao` respondeu o item.
    InboxExpirado {
        item: InboxItemId,
        opcao: InboxOptionId,
    },
    /// Reuniao de alerta: a diretoria cobra `meta_pontos` em `jogos` jogos.
    ReuniaoDeAlerta {
        clube: ClubId,
        meta_pontos: u8,
        jogos: u8,
    },
    /// Ultimato: os proximos `jogos` decidem o cargo.
    UltimatoDado {
        clube: ClubId,
        jogos: u8,
    },
    /// O feed noticia sondagens a outros tecnicos.
    SondagensNoUltimato {
        clube: ClubId,
    },
    ProtestoDaTorcida {
        clube: ClubId,
    },
    TecnicoDemitido {
        clube: ClubId,
        tecnico: CoachId,
        multa: Money,
    },
    /// Danca das cadeiras: o clube contratou o tecnico.
    TecnicoContratado {
        clube: ClubId,
        tecnico: CoachId,
    },
    /// Uma selecao vaga convida o tecnico do usuario.
    ConviteDeSelecao {
        selecao: ClubId,
    },
    /// O prazo de convocacao da selecao do usuario abriu.
    JanelaDeConvocacao {
        selecao: ClubId,
    },
    /// Como o atleta reagiu a prelecao do intervalo.
    PrelecaoOuvida {
        lance: Lance,
        reacao: Reacao,
    },
    /// Jogo encerrado entre rivais declarados no pack (FR-44).
    ClassicoDisputado {
        partida: MatchId,
        mandante: ClubId,
        visitante: ClubId,
    },
    /// Maior goleada da historia do clube (`competicao` `None`) ou da
    /// competicao superada (FR-46).
    RecordeDeGoleada {
        clube: ClubId,
        competicao: Option<CompetitionId>,
    },
    /// Novo artilheiro historico do clube.
    RecordeDeArtilheiro {
        clube: ClubId,
        jogador: PlayerId,
        gols: u32,
    },
    /// A sequencia invicta em curso passou a maior do clube.
    RecordeDeInvencibilidade {
        clube: ClubId,
        jogos: u16,
    },
    /// Story 14.3: premio mensal ou anual.
    PremioConcedido(Premio),
    /// Story 14.3: o atleta ganhou o titulo permanente de Craque.
    CraqueConquistado {
        jogador: PlayerId,
    },
    /// Story 10.4: lesão no treino, valendo a partir de amanhã.
    LesaoEmTreino {
        clube: ClubId,
        jogador: PlayerId,
        dias: u16,
    },
    /// Story 10.7: o mês fechado do clube do usuário.
    RelatorioFinanceiro {
        clube: ClubId,
        saldo: Money,
        caixa: Money,
    },
    /// Story 10.8: o clube do usuário fechou o mês no vermelho.
    SalariosAtrasados {
        clube: ClubId,
    },
    /// Story 10.8: o vermelho prolongado forçou a venda de um atleta.
    VendaForcada {
        clube: ClubId,
        jogador: PlayerId,
        comprador: ClubId,
        valor: Money,
    },
    /// Épico 11: o mercado da bola.
    Mercado(crate::mercado::EventoMercado),
    /// Story 12.3: o estádio foi alugado para um show em data livre.
    EstadioAlugado {
        clube: ClubId,
        valor: Money,
    },
    /// Story 12.4: uma marca propõe patrocinar a cota.
    PropostaPatrocinio {
        clube: ClubId,
        cota: crate::gestao::patrocinio::Cota,
        mensal: Money,
    },
    /// Story 12.4: a meta da cota foi batida e o bônus entrou.
    MetaDePatrocinio {
        clube: ClubId,
        cota: crate::gestao::patrocinio::Cota,
        bonus: Money,
    },
    /// Story 12.4: o rebaixamento encerrou o contrato da cota.
    PatrocinioEncerrado {
        clube: ClubId,
        cota: crate::gestao::patrocinio::Cota,
    },
    /// FR-60: `sede` convida o clube do usuário para o seu torneio de
    /// pré-temporada (o convite fica em `gestao.convite`).
    ConviteTorneio {
        clube: ClubId,
        sede: ClubId,
    },
    /// Frente C1: a competicao acabou hoje. `artilheiro` e o primeiro da
    /// artilharia (com `gols`); `melhor_tecnico` segue
    /// [`melhor_tecnico`](crate::melhor_tecnico).
    CompeticaoEncerrada {
        competicao: CompetitionId,
        temporada: u16,
        campeao: ClubId,
        vice: Option<ClubId>,
        artilheiro: Option<PlayerId>,
        gols: u32,
        melhor_tecnico: Option<CoachId>,
    },
    /// Frente C1: o lider do `grupo` da fase ja nao pode ser alcancado antes
    /// do fim; `titulo` quando a fase decide a competicao (campeao antecipado).
    LiderGarantido {
        fase: crate::FaseId,
        grupo: u16,
        clube: ClubId,
        titulo: bool,
    },
    /// Achados de 17/12/2026 (4.3, itens 2 e 3): o clube passou da fase de
    /// pontos para o mata-mata `fase`; a diretoria agradece e o `premio`
    /// entrou no caixa. Só o clube do usuário recebe a notificação.
    ClassificadoMataMata {
        clube: ClubId,
        fase: crate::FaseId,
        premio: Money,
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
    CartaoAmarelo,
    CartaoVermelho,
    VantagemConcedida,
    AtendimentoMedico,
    JogadorLesionado,
    SeguiuNoSacrificio,
    SubstituicaoFeita,
    ContagemEstourada,
    LateralRevertido,
    CartaoComissao,
    AuxiliarNoComando,
    VitoriaPorWo,
    DecisaoRevisada,
    ExtraTimeStarted,
    PenaltyShootoutKick,
    PenaltyShootoutEnded,
    CraqueDoJogoEleito,
    SelecaoDaRodadaEleito,
    InboxRespondido,
    InboxExpirado,
    ReuniaoDeAlerta,
    UltimatoDado,
    SondagensNoUltimato,
    ProtestoDaTorcida,
    TecnicoDemitido,
    TecnicoContratado,
    ConviteDeSelecao,
    JanelaDeConvocacao,
    PrelecaoOuvida,
    ClassicoDisputado,
    RecordeDeGoleada,
    RecordeDeArtilheiro,
    RecordeDeInvencibilidade,
    PremioConcedido,
    CraqueConquistado,
    LesaoEmTreino,
    RelatorioFinanceiro,
    SalariosAtrasados,
    VendaForcada,
    Mercado,
    EstadioAlugado,
    PropostaPatrocinio,
    MetaDePatrocinio,
    PatrocinioEncerrado,
    ConviteTorneio,
    CompeticaoEncerrada,
    LiderGarantido,
    ClassificadoMataMata,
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
            | Self::ImpedimentoMarcado(l)
            | Self::CartaoAmarelo(l)
            | Self::CartaoVermelho(l)
            | Self::VantagemConcedida(l)
            | Self::AtendimentoMedico(l)
            | Self::JogadorLesionado(l)
            | Self::SeguiuNoSacrificio(l)
            | Self::SubstituicaoFeita { lance: l, .. }
            | Self::DecisaoRevisada { lance: l, .. }
            | Self::ContagemEstourada(l)
            | Self::LateralRevertido(l)
            | Self::PrelecaoOuvida { lance: l, .. } => Some(l),
            Self::ComandoRecebido { .. }
            | Self::DiaEncerrado
            | Self::MesIniciado
            | Self::ViradaDeTemporada
            | Self::PartidaNaoRealizada { .. }
            | Self::CartaoComissao(_)
            | Self::AuxiliarNoComando { .. }
            | Self::VitoriaPorWo { .. }
            | Self::ExtraTimeStarted { .. }
            | Self::PenaltyShootoutKick { .. }
            | Self::PenaltyShootoutEnded { .. }
            | Self::CraqueDoJogoEleito { .. }
            | Self::SelecaoDaRodadaEleito { .. }
            | Self::InboxRespondido { .. }
            | Self::InboxExpirado { .. }
            | Self::ReuniaoDeAlerta { .. }
            | Self::UltimatoDado { .. }
            | Self::SondagensNoUltimato { .. }
            | Self::ProtestoDaTorcida { .. }
            | Self::TecnicoDemitido { .. }
            | Self::TecnicoContratado { .. }
            | Self::ConviteDeSelecao { .. }
            | Self::JanelaDeConvocacao { .. }
            | Self::ClassicoDisputado { .. }
            | Self::RecordeDeGoleada { .. }
            | Self::RecordeDeArtilheiro { .. }
            | Self::RecordeDeInvencibilidade { .. } => None,
            Self::PremioConcedido(_) | Self::CraqueConquistado { .. } => None,
            Self::LesaoEmTreino { .. }
            | Self::RelatorioFinanceiro { .. }
            | Self::SalariosAtrasados { .. }
            | Self::VendaForcada { .. }
            | Self::Mercado(_)
            | Self::EstadioAlugado { .. }
            | Self::PropostaPatrocinio { .. }
            | Self::MetaDePatrocinio { .. }
            | Self::PatrocinioEncerrado { .. }
            | Self::ConviteTorneio { .. }
            | Self::CompeticaoEncerrada { .. }
            | Self::LiderGarantido { .. }
            | Self::ClassificadoMataMata { .. } => None,
        }
    }

    /// A partida do evento, se for de partida.
    pub const fn partida(self) -> Option<MatchId> {
        match self {
            Self::PartidaNaoRealizada { partida }
            | Self::AuxiliarNoComando { partida, .. }
            | Self::VitoriaPorWo { partida, .. }
            | Self::ExtraTimeStarted { partida }
            | Self::PenaltyShootoutKick { partida, .. }
            | Self::PenaltyShootoutEnded { partida, .. }
            | Self::CraqueDoJogoEleito { partida, .. }
            | Self::SelecaoDaRodadaEleito { partida, .. }
            | Self::ClassicoDisputado { partida, .. } => Some(partida),
            Self::CartaoComissao(c) => Some(c.partida),
            _ => match self.lance() {
                Some(l) => Some(l.partida),
                None => None,
            },
        }
    }

    /// O [`GameEvent::minute`] deste evento.
    pub fn minuto(self) -> Option<u16> {
        match self {
            Self::CartaoComissao(c) => Some(c.minuto),
            _ => self.lance().map(|l| l.minuto),
        }
        .map(u16::from)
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
            Self::CartaoAmarelo(_) => EventKind::CartaoAmarelo,
            Self::CartaoVermelho(_) => EventKind::CartaoVermelho,
            Self::VantagemConcedida(_) => EventKind::VantagemConcedida,
            Self::AtendimentoMedico(_) => EventKind::AtendimentoMedico,
            Self::JogadorLesionado(_) => EventKind::JogadorLesionado,
            Self::SeguiuNoSacrificio(_) => EventKind::SeguiuNoSacrificio,
            Self::SubstituicaoFeita { .. } => EventKind::SubstituicaoFeita,
            Self::ContagemEstourada(_) => EventKind::ContagemEstourada,
            Self::LateralRevertido(_) => EventKind::LateralRevertido,
            Self::CartaoComissao(_) => EventKind::CartaoComissao,
            Self::AuxiliarNoComando { .. } => EventKind::AuxiliarNoComando,
            Self::VitoriaPorWo { .. } => EventKind::VitoriaPorWo,
            Self::DecisaoRevisada { .. } => EventKind::DecisaoRevisada,
            Self::ExtraTimeStarted { .. } => EventKind::ExtraTimeStarted,
            Self::PenaltyShootoutKick { .. } => EventKind::PenaltyShootoutKick,
            Self::PenaltyShootoutEnded { .. } => EventKind::PenaltyShootoutEnded,
            Self::CraqueDoJogoEleito { .. } => EventKind::CraqueDoJogoEleito,
            Self::SelecaoDaRodadaEleito { .. } => EventKind::SelecaoDaRodadaEleito,
            Self::InboxRespondido { .. } => EventKind::InboxRespondido,
            Self::InboxExpirado { .. } => EventKind::InboxExpirado,
            Self::ReuniaoDeAlerta { .. } => EventKind::ReuniaoDeAlerta,
            Self::UltimatoDado { .. } => EventKind::UltimatoDado,
            Self::SondagensNoUltimato { .. } => EventKind::SondagensNoUltimato,
            Self::ProtestoDaTorcida { .. } => EventKind::ProtestoDaTorcida,
            Self::TecnicoDemitido { .. } => EventKind::TecnicoDemitido,
            Self::TecnicoContratado { .. } => EventKind::TecnicoContratado,
            Self::ConviteDeSelecao { .. } => EventKind::ConviteDeSelecao,
            Self::JanelaDeConvocacao { .. } => EventKind::JanelaDeConvocacao,
            Self::PrelecaoOuvida { .. } => EventKind::PrelecaoOuvida,
            Self::ClassicoDisputado { .. } => EventKind::ClassicoDisputado,
            Self::RecordeDeGoleada { .. } => EventKind::RecordeDeGoleada,
            Self::RecordeDeArtilheiro { .. } => EventKind::RecordeDeArtilheiro,
            Self::RecordeDeInvencibilidade { .. } => EventKind::RecordeDeInvencibilidade,
            Self::PremioConcedido(_) => EventKind::PremioConcedido,
            Self::CraqueConquistado { .. } => EventKind::CraqueConquistado,
            Self::LesaoEmTreino { .. } => EventKind::LesaoEmTreino,
            Self::RelatorioFinanceiro { .. } => EventKind::RelatorioFinanceiro,
            Self::SalariosAtrasados { .. } => EventKind::SalariosAtrasados,
            Self::VendaForcada { .. } => EventKind::VendaForcada,
            Self::Mercado(_) => EventKind::Mercado,
            Self::EstadioAlugado { .. } => EventKind::EstadioAlugado,
            Self::PropostaPatrocinio { .. } => EventKind::PropostaPatrocinio,
            Self::MetaDePatrocinio { .. } => EventKind::MetaDePatrocinio,
            Self::PatrocinioEncerrado { .. } => EventKind::PatrocinioEncerrado,
            Self::ConviteTorneio { .. } => EventKind::ConviteTorneio,
            Self::CompeticaoEncerrada { .. } => EventKind::CompeticaoEncerrada,
            Self::LiderGarantido { .. } => EventKind::LiderGarantido,
            Self::ClassificadoMataMata { .. } => EventKind::ClassificadoMataMata,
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

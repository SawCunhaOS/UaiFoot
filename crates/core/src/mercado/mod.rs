//! Épico 11: o mercado de jogadores (FR-27 a FR-30).
//!
//! Tudo fica em [`Mercado`], um único campo do [`World`], como a gestão do
//! épico 10. Os clubes da IA e as respostas às propostas do usuário rodam na
//! etapa `Market` ([`sistema::MercadoDia`]); os pedidos do usuário entram pela
//! etapa `ComandosDoUsuario`.

pub mod ia;
pub mod leilao;
pub mod ofertas;
pub mod pedidos;
pub mod satisfacao;
pub mod sistema;

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use uaifoot_rules::RegrasMercado;

pub use ia::Rumor;
pub use leilao::Leilao;
pub use ofertas::{Etapa, Oferta, TermosJogador, TipoOferta};
pub use pedidos::PedidoMercado;
pub use satisfacao::{Promessa, TipoPedido, TipoPromessa};
pub use sistema::MercadoDia;

use crate::gestao::financas::{self, Categoria};
use crate::{
    ClubId, CoreError, Date, InboxItem, InboxItemId, InboxKind, InboxOption, InboxOptionId,
    InboxStatus, Money, Player, PlayerId, World,
};

/// O contrato de um atleta com o clube (FR-27). Salário e bônus mensais em
/// centavos.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ContratoJogador {
    pub clube: ClubId,
    pub inicio: Date,
    /// O último dia é a véspera: no `fim` o atleta já está livre.
    pub fim: Date,
    /// Mensal.
    pub salario: Money,
    /// Multa rescisória: paga, o clube não pode recusar.
    pub multa: Money,
    pub bonus_jogo: Money,
    pub bonus_gol: Money,
    pub bonus_titulo: Money,
    /// Cláusula de aumento a cada aniversário do contrato, em pontos-base.
    pub aumento_bps: u16,
    /// Emprestado: o dono e o contrato com ele, retomado no `fim`.
    pub emprestimo: Option<EmprestimoJogador>,
    /// Percentual de revenda devido ao clube anterior, em pontos-base.
    pub revenda: Option<(ClubId, u16)>,
}

/// O vínculo com o dono de quem está emprestado.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EmprestimoJogador {
    pub dono: ClubId,
    /// O fim e o salário do contrato com o dono.
    pub fim_dono: Date,
    pub salario_dono: Money,
    /// Preço da opção de compra, se houver.
    pub opcao: Option<Money>,
}

/// Uma parcela mensal de transferência ainda por pagar.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Parcela {
    pub pagador: ClubId,
    pub recebedor: ClubId,
    pub valor: Money,
    pub restantes: u8,
}

/// Uma transferência pronta para sair (do usuário ou da IA).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Transferencia {
    pub jogador: PlayerId,
    /// `None`: livre. Igual a `para`: renovação.
    pub de: Option<ClubId>,
    pub para: ClubId,
    pub tipo: TipoOferta,
    pub valor: Money,
    pub parcelas: u8,
    pub bonus: Money,
    pub revenda_bps: u16,
    pub termos: TermosJogador,
}

/// A fase da negociação que o item da Caixa decide.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Fase {
    ContrapropostaClube,
    Recebida,
    Pessoal,
    ContrapropostaJogador,
}

/// Avisos só de leitura do mercado.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Aviso {
    /// O clube recusou a proposta.
    RecusaClube,
    /// O atleta recusou o contrato.
    RecusaJogador,
    /// O clube da IA desistiu (contraproposta alta demais).
    Desistencia,
    /// O negócio saiu: o atleta mudou de clube (ou renovou).
    Concluida,
    /// O negócio caiu antes de sair (o atleta foi para outro lugar).
    Cancelada,
    /// Story 19.1: o lance do usuário venceu o leilão.
    LeilaoVencido,
}

impl ContratoJogador {
    /// Dias até o fim (`0` = vence hoje ou já venceu).
    pub fn dias_restantes(&self, hoje: Date) -> i32 {
        self.fim.days_since(hoje).max(0)
    }
}

/// O que o item do mercado na Caixa de entrada trata.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Assunto {
    /// Contrato do elenco a `meses` do fim (story 11.1).
    Alerta { jogador: PlayerId, meses: u8 },
    /// Uma decisão da negociação `oferta` na `fase`.
    Oferta { oferta: u32, fase: Fase },
    /// Um aviso sobre o atleta e o outro clube do negócio.
    Aviso {
        jogador: PlayerId,
        clube: ClubId,
        aviso: Aviso,
    },
    /// Story 11.9: o atleta do elenco pede algo ao técnico.
    Pedido {
        jogador: PlayerId,
        pedido: TipoPedido,
    },
    /// Story 19.2: a peneira da base (os candidatos em `Mercado::peneira`).
    Peneira,
}

impl Assunto {
    /// As opções do item e a da política padrão.
    pub const fn opcoes(self) -> (u8, u8) {
        match self {
            Self::Alerta { .. } | Self::Aviso { .. } => (1, 0),
            Self::Oferta {
                fase: Fase::Recebida,
                ..
            } => (3, 1),
            Self::Oferta { .. } => (2, 1),
            Self::Pedido { .. } => satisfacao::OPCOES_PEDIDO,
            // aprovar pela política padrão ou dispensar todos
            Self::Peneira => (2, 0),
        }
    }
}

/// Eventos do mercado, dentro de `GameEventKind::Mercado`. Variante nova vai
/// no fim (o save grava a posição).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum EventoMercado {
    ContratoVencendo {
        clube: ClubId,
        jogador: PlayerId,
        meses: u8,
    },
    /// O contrato acabou e o atleta saiu livre.
    Liberado { clube: ClubId, jogador: PlayerId },
    Renovado {
        clube: ClubId,
        jogador: PlayerId,
        anos: u8,
    },
    /// O atleta mudou de clube (`de` `None`: estava livre).
    Transferencia {
        clube: ClubId,
        jogador: PlayerId,
        de: Option<ClubId>,
        valor: Money,
        emprestimo: bool,
    },
    /// O clube recusou uma proposta alta pelo atleta.
    PropostaRecusada {
        clube: ClubId,
        jogador: PlayerId,
        valor: Money,
    },
    /// A maior transferência da história.
    RecordeTransferencia {
        clube: ClubId,
        jogador: PlayerId,
        valor: Money,
    },
    /// Story 11.8: o clube estaria de olho no atleta.
    Rumor { clube: ClubId, jogador: PlayerId },
    /// O rumor não se confirmou.
    RumorDesmentido { clube: ClubId, jogador: PlayerId },
    /// Story 11.9: o atleta fez um pedido ao técnico.
    Pedido { clube: ClubId, jogador: PlayerId },
    /// Story 11.10: o técnico não cumpriu a promessa.
    PromessaQuebrada { clube: ClubId, jogador: PlayerId },
    /// FR-63: o atleta virou estrela.
    Estrela { clube: ClubId, jogador: PlayerId },
    /// Story 19.1: o clube pôs o atleta em leilão.
    Leilao { clube: ClubId, jogador: PlayerId },
}

impl EventoMercado {
    /// O clube e o atleta do evento.
    pub const fn sujeitos(self) -> (ClubId, PlayerId) {
        match self {
            Self::ContratoVencendo { clube, jogador, .. }
            | Self::Liberado { clube, jogador }
            | Self::Renovado { clube, jogador, .. }
            | Self::Transferencia { clube, jogador, .. }
            | Self::PropostaRecusada { clube, jogador, .. }
            | Self::RecordeTransferencia { clube, jogador, .. }
            | Self::Rumor { clube, jogador }
            | Self::RumorDesmentido { clube, jogador }
            | Self::Pedido { clube, jogador }
            | Self::PromessaQuebrada { clube, jogador }
            | Self::Estrela { clube, jogador }
            | Self::Leilao { clube, jogador } => (clube, jogador),
        }
    }
}

/// Estado do mercado no mundo.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Mercado {
    /// O contrato de cada atleta de clube. Dono: etapa `Market`.
    #[serde(default)]
    pub contratos: BTreeMap<PlayerId, ContratoJogador>,
    /// Os atletas sem clube, à espera de proposta. Dono: etapa `Market`.
    #[serde(default)]
    pub livres: BTreeSet<PlayerId>,
    /// O assunto de cada item do mercado na Caixa ainda não tratado. Dono:
    /// etapa `Market`.
    #[serde(default)]
    pub itens: BTreeMap<InboxItemId, Assunto>,
    /// Story 11.9: satisfação `0..=100` do elenco do usuário. Dono: etapa
    /// `Market`.
    #[serde(default)]
    pub satisfacao: BTreeMap<PlayerId, u8>,
    /// FR-63: os atletas com status de estrela, revistos na virada. Dono:
    /// etapa `Market`.
    #[serde(default)]
    pub estrelas: BTreeSet<PlayerId>,
    /// Stories 11.3 a 11.5: as negociações em que o usuário compra ou vende,
    /// por número. Dono: etapa `Market` (a criação pelo usuário, na
    /// `ComandosDoUsuario`).
    #[serde(default)]
    pub ofertas: BTreeMap<u32, Oferta>,
    #[serde(default)]
    pub prox_oferta: u32,
    /// Story 11.6: atletas do usuário à venda ou para empréstimo. Dono: etapa
    /// `ComandosDoUsuario`.
    #[serde(default)]
    pub listados: BTreeMap<PlayerId, Listagem>,
    /// Parcelas de transferências a pagar no dia 1. Dono: etapa `Market`.
    #[serde(default)]
    pub parcelas: Vec<Parcela>,
    /// Story 11.8: as negociações da IA que vazaram, até confirmar ou cair.
    /// Dono: etapa `Market`.
    #[serde(default)]
    pub rumores: Vec<Rumor>,
    /// Story 11.10: as promessas do técnico ao elenco. Dono: etapa `Market`.
    #[serde(default)]
    pub promessas: Vec<Promessa>,
    /// O dia do último pedido de cada atleta (um a cada 30 dias). Dono: etapa
    /// `Market`.
    #[serde(default)]
    pub ultimo_pedido: BTreeMap<PlayerId, Date>,
    /// Item 7 de 17/12/2026: o dia do último pedido de aumento de cada atleta
    /// (um por semestre, salvo contrato perto do fim). Dono: etapa `Market`.
    #[serde(default)]
    pub ultimo_aumento: BTreeMap<PlayerId, Date>,
    /// Item 14: desde quando cada atleta acompanhado está com a satisfação
    /// abaixo de `satisfacao_saida` (ou desde o último pedido de rescisão);
    /// sai do mapa quando ela volta.
    #[serde(default)]
    pub insatisfeito_desde: BTreeMap<PlayerId, Date>,
    /// FR-56: renovação automática do elenco do usuário até este salário
    /// mensal (`None`: desligada). Dono: etapa `ComandosDoUsuario`.
    #[serde(default)]
    pub renovacao_automatica: Option<Money>,
    /// FR-61: o dia da última multa de cada atleta (uma a cada 30 dias). Dono:
    /// etapa `ComandosDoUsuario`.
    #[serde(default)]
    pub ultima_multa: BTreeMap<PlayerId, Date>,
    /// V13 (tela 70): o dia em que o atleta recusou a renovação do usuário;
    /// a renovação só volta a ser negociada [`DIAS_APOS_RECUSA`] dias depois.
    /// Sai do mapa na recusa seguinte de qualquer atleta, já vencida. Dono:
    /// etapa `Market`.
    #[serde(default)]
    pub renovacao_recusada: BTreeMap<PlayerId, Date>,
    /// Story 19.1: os leilões abertos. Dono: etapa `Market` (o lance do
    /// usuário, na `ComandosDoUsuario`).
    #[serde(default)]
    pub leiloes: Vec<Leilao>,
    #[serde(default)]
    pub prox_leilao: u32,
    /// Story 19.2: a peneira aberta da base do usuário. Dono: etapa `Market`
    /// (a escolha do usuário, na `ComandosDoUsuario`).
    #[serde(default)]
    pub peneira: Option<Box<crate::living_world::peneira::Peneira>>,
}

/// Como o usuário ofereceu o atleta ao mercado.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Listagem {
    AVenda,
    Emprestimo,
}

/// V13 (tela 70): dias que a renovação recusada pelo atleta fica sem
/// negociação.
pub const DIAS_APOS_RECUSA: i32 = 30;

/// V13: a partir de que dia a renovação recusada de `jogador` volta a ser
/// negociada; `None` se não há recusa em vigor hoje.
pub fn renovacao_liberada_em(world: &World, jogador: PlayerId) -> Option<Date> {
    let recusa = *world.mercado.renovacao_recusada.get(&jogador)?;
    (world.data.days_since(recusa) < DIAS_APOS_RECUSA)
        .then(|| recusa.add_days(DIAS_APOS_RECUSA).ok())
        .flatten()
}

/// Story 11.9: a satisfação do atleta, se ele é acompanhado.
pub fn satisfacao(world: &World, jogador: PlayerId) -> Option<u8> {
    world.mercado.satisfacao.get(&jogador).copied()
}

/// FR-63: o atleta tem status de estrela?
pub fn estrela(world: &World, jogador: PlayerId) -> bool {
    world.mercado.estrelas.contains(&jogador)
}

/// Escritas do mercado (AD-2), aplicadas só por [`aplicar`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ComandoMercado {
    /// Grava os contratos (novos ou renovados).
    Contratos(Vec<(PlayerId, ContratoJogador)>),
    /// O contrato acabou: o atleta sai do clube e fica livre.
    Liberar { jogador: PlayerId },
    /// Abre o item na Caixa de entrada e guarda o assunto.
    AbrirItem {
        assunto: Assunto,
        opcoes: u8,
        padrao: u8,
        urgente: bool,
    },
    /// O item foi tratado: sai do mapa (`arquivar`: ainda pendente, passa a
    /// expirado na opção padrão).
    FecharItem { item: InboxItemId, arquivar: bool },
    /// Nova negociação, com o item da Caixa da `fase`, se houver.
    NovaOferta {
        oferta: Box<Oferta>,
        item: Option<Fase>,
    },
    /// A negociação avança; com `fase`, abre o item que a decide.
    Avancar {
        oferta: u32,
        etapa: Etapa,
        valor: Option<Money>,
        item: Option<Fase>,
    },
    /// A negociação acabou (fechada, recusada ou desistida).
    EncerrarOferta { oferta: u32 },
    /// O atleta muda de clube ou renova: contrato, caixa e recorde.
    Transferir(Box<Transferencia>),
    /// Paga as parcelas do mês.
    PagarParcelas,
    /// Bônus por jogo do dia, por clube.
    Bonus { clube: ClubId, valor: Money },
    Listar {
        jogador: PlayerId,
        listagem: Option<Listagem>,
    },
    /// Story 11.8: guarda o rumor até o dia dele.
    NovoRumor(Rumor),
    /// Tira os rumores vencidos (confirmados ou desmentidos).
    PodarRumores,
    /// Story 11.9: grava a satisfação nova dos atletas.
    Satisfacao(Vec<(PlayerId, u8)>),
    /// Story 11.10: guarda a promessa.
    Prometer(Promessa),
    /// Tira as promessas vencidas (pelo índice).
    CumprirPromessas(Vec<usize>),
    /// FR-63: a lista nova de estrelas.
    Estrelas(BTreeSet<PlayerId>),
    /// FR-56: liga (com o teto) ou desliga a renovação automática.
    RenovacaoAutomatica(Option<Money>),
    /// FR-61: a multa entra no caixa do clube do atleta.
    Multar { jogador: PlayerId, valor: Money },
    /// Story 19.1: abre o leilão (o número vem de `prox_leilao`).
    AbrirLeilao(Leilao),
    /// O lance passa a liderar o leilão.
    Lance {
        leilao: u32,
        clube: ClubId,
        valor: Money,
    },
    /// O leilão acabou (com ou sem venda).
    FecharLeilao { leilao: u32 },
    /// Story 19.2: abre a peneira da base.
    AbrirPeneira(Box<crate::living_world::peneira::Peneira>),
    /// A peneira acabou (os aprovados saem em `CriarRegen`).
    FecharPeneira,
    /// V13: o atleta recusou hoje a renovação; as recusas já vencidas saem.
    RenovacaoRecusada { jogador: PlayerId },
}

impl ComandoMercado {
    /// O ID da entidade alvo, para a chave de ordenação.
    pub fn entidade(&self) -> u32 {
        match self {
            Self::Contratos(v) => v.first().map_or(0, |(id, _)| id.0),
            Self::Liberar { jogador } => jogador.0,
            Self::AbrirItem { assunto, .. } => match assunto {
                Assunto::Alerta { jogador, .. }
                | Assunto::Aviso { jogador, .. }
                | Assunto::Pedido { jogador, .. } => jogador.0,
                Assunto::Oferta { oferta, .. } => *oferta,
                Assunto::Peneira => 0,
            },
            Self::FecharItem { item, .. } => item.0,
            Self::NovaOferta { oferta, .. } => oferta.jogador.0,
            Self::Avancar { oferta, .. } | Self::EncerrarOferta { oferta } => *oferta,
            Self::Transferir(t) => t.jogador.0,
            Self::PagarParcelas => 0,
            Self::Bonus { clube, .. } => clube.0,
            Self::Listar { jogador, .. } => jogador.0,
            Self::NovoRumor(r) => r.jogador.0,
            Self::PodarRumores
            | Self::CumprirPromessas(_)
            | Self::Estrelas(_)
            | Self::RenovacaoAutomatica(_) => 0,
            Self::Multar { jogador, .. } | Self::RenovacaoRecusada { jogador } => jogador.0,
            Self::Satisfacao(v) => v.first().map_or(0, |(id, _)| id.0),
            Self::Prometer(p) => p.jogador.0,
            Self::AbrirLeilao(l) => l.jogador.0,
            Self::Lance { leilao, .. } | Self::FecharLeilao { leilao } => *leilao,
            Self::AbrirPeneira(p) => p.clube.0,
            Self::FecharPeneira => 0,
        }
    }
}

/// As regras do mercado: as do [`RuleSet`](crate::rules::RuleSet) de menor `id`.
pub fn regras(world: &World) -> std::borrow::Cow<'_, RegrasMercado> {
    // Emprestado do mundo (chamado em laços por clube e por atleta); o padrão
    // só é montado quando o mundo não traz regras.
    world
        .regras
        .values()
        .next()
        .map_or_else(Default::default, |r| std::borrow::Cow::Borrowed(&r.mercado))
}

/// O clube do atleta: o do contrato ou, sem ele, o elenco que o lista.
pub fn clube_de(world: &World, jogador: PlayerId) -> Option<ClubId> {
    if let Some(c) = world.mercado.contratos.get(&jogador) {
        return Some(c.clube);
    }
    world
        .clubes
        .iter()
        .find(|(_, c)| {
            c.selecao.is_none()
                && (c.profissionais.contains(&jogador) || c.juniores.contains(&jogador))
        })
        .map(|(id, _)| id)
}

/// O salário de referência de quem tem a força do atleta.
pub fn salario_de_mercado(world: &World, p: &Player) -> Money {
    Money(financas::regras(world).salario(financas::forca(world, p)))
}

/// O contrato que o atleta ganha ao chegar ao mundo sem um: o salário de
/// referência (um júnior ganha a fração das finanças), de 1 a 4 temporadas
/// pelo ID, encerrando no fim do ano.
// ponytail: duração pelo ID; vira dado do pack quando o pack real trouxer
// contratos
pub fn contrato_inicial(
    world: &World,
    clube: ClubId,
    id: PlayerId,
    junior: bool,
) -> Option<ContratoJogador> {
    let p = world.jogadores.get(id).ok()?;
    let rf = financas::regras(world);
    let mut salario = salario_de_mercado(world, p);
    if junior {
        salario = Money(salario.0 * i64::from(rf.salario_junior_bps) / 10_000);
    }
    let idade = p.idade_em(world.data);
    let anos = if idade >= 32 {
        1
    } else {
        1 + (id.0 % 4) as i32
    };
    // ao menos uma temporada inteira pela frente
    let fim = Date::new(world.data.year() + 1 + anos, 1, 1).ok()?;
    Some(novo_contrato(world, clube, salario, fim))
}

/// Um contrato padrão de hoje até `fim` com `salario` mensal.
pub fn novo_contrato(world: &World, clube: ClubId, salario: Money, fim: Date) -> ContratoJogador {
    ContratoJogador {
        clube,
        inicio: world.data,
        fim,
        salario,
        multa: Money(salario.0.saturating_mul(60)),
        bonus_jogo: Money(salario.0 / 40),
        bonus_gol: Money(salario.0 / 20),
        bonus_titulo: salario,
        aumento_bps: 0,
        emprestimo: None,
        revenda: None,
    }
}

/// Os contratos de todo atleta de clube na criação do mundo.
pub fn contratos_iniciais(world: &World) -> BTreeMap<PlayerId, ContratoJogador> {
    // por clube e em paralelo, na ordem de `ClubId`; o `collect` insere na
    // mesma ordem da antiga laçada em série (um atleta em dois elencos fica
    // com o contrato do último clube, como antes)
    let clubes: Vec<(ClubId, &crate::Club)> = world
        .clubes
        .iter()
        .filter(|(_, c)| c.selecao.is_none())
        .collect();
    let por_clube = crate::par_map_sorted(&clubes, |&(clube, c)| {
        let elenco = c
            .profissionais
            .iter()
            .map(|&j| (j, false))
            .chain(c.juniores.iter().map(|&j| (j, true)));
        elenco
            .filter_map(|(j, junior)| Some((j, contrato_inicial(world, clube, j, junior)?)))
            .collect::<Vec<_>>()
    });
    por_clube.into_iter().flatten().collect()
}

/// A folha mensal dos atletas do clube: o salário de cada contrato.
pub fn folha_atletas(world: &World, clube: ClubId) -> Option<Money> {
    let c = world.clubes.get(clube).ok()?;
    let mut total = Money::ZERO;
    for id in c.profissionais.iter().chain(&c.juniores) {
        total = total.saturating_add(world.mercado.contratos.get(id)?.salario);
    }
    Some(total)
}

/// O texto-chave de cada opção de um item do mercado (`accept`, `decline`...).
pub fn rotulo_opcao(world: &World, item: InboxItemId, opcao: InboxOptionId) -> &'static str {
    match (world.mercado.itens.get(&item), opcao.0) {
        (
            Some(Assunto::Oferta {
                fase: Fase::Pessoal,
                ..
            }),
            0,
        ) => "offerDemand",
        (
            Some(Assunto::Oferta {
                fase: Fase::Pessoal,
                ..
            }),
            _,
        ) => "withdraw",
        (Some(Assunto::Oferta { .. }), 0) => "accept",
        (Some(Assunto::Oferta { .. }), 1) => "decline",
        (Some(Assunto::Oferta { .. }), _) => "counter",
        (Some(Assunto::Pedido { .. }), 0) => "grant",
        (Some(Assunto::Pedido { .. }), 1) => "promise",
        (Some(Assunto::Pedido { .. }), _) => "decline",
        (Some(Assunto::Peneira), 0) => "tryoutDefault",
        (Some(Assunto::Peneira), _) => "tryoutNone",
        (Some(Assunto::Alerta { .. } | Assunto::Aviso { .. }) | None, _) => "acknowledge",
    }
}

fn item(assunto_opcoes: u8, padrao: u8, urgente: bool, prazo: Date) -> InboxItem {
    InboxItem {
        id: InboxItemId(0),
        tipo: InboxKind::Mercado,
        criado_em: prazo,
        prazo,
        urgente,
        estado: InboxStatus::Pendente,
        opcoes: (0..assunto_opcoes)
            .map(|i| InboxOption {
                id: InboxOptionId(i),
                padrao: i == padrao,
            })
            .collect(),
        proposta: None,
    }
}

/// A única escrita nos campos de [`Mercado`].
pub(crate) fn aplicar(world: &mut World, comando: ComandoMercado) -> Result<(), CoreError> {
    match comando {
        ComandoMercado::Contratos(v) => {
            for (id, k) in v {
                world.jogadores.get(id)?;
                world.mercado.livres.remove(&id);
                world.mercado.contratos.insert(id, k);
            }
        }
        ComandoMercado::Liberar { jogador } => {
            if let Some(k) = world.mercado.contratos.remove(&jogador) {
                sair_do_clube(world, k.clube, jogador)?;
            }
            world.mercado.livres.insert(jogador);
        }
        ComandoMercado::AbrirItem {
            assunto,
            opcoes,
            padrao,
            urgente,
        } => abrir_item(world, assunto, opcoes, padrao, urgente)?,
        ComandoMercado::FecharItem { item, arquivar } => {
            world.mercado.itens.remove(&item);
            let padrao = world
                .inbox
                .get(item)
                .map(|i| crate::politica_padrao_item(world, i));
            if arquivar
                && let (Ok(padrao), Ok(i)) = (padrao, world.inbox.get_mut(item))
                && i.estado == InboxStatus::Pendente
            {
                i.estado = InboxStatus::Expirado(padrao);
            }
        }
        ComandoMercado::NovaOferta { oferta, item } => {
            let id = world.mercado.prox_oferta;
            world.mercado.prox_oferta = id.checked_add(1).ok_or(CoreError::InvalidRange)?;
            world.mercado.ofertas.insert(id, *oferta);
            if let Some(fase) = item {
                abrir_oferta(world, id, fase)?;
            }
        }
        ComandoMercado::Avancar {
            oferta,
            etapa,
            valor,
            item,
        } => {
            let o = world
                .mercado
                .ofertas
                .get_mut(&oferta)
                .ok_or(CoreError::AcaoInvalida {
                    motivo: "negociação encerrada",
                })?;
            o.etapa = etapa;
            if let Some(v) = valor {
                o.valor = v;
            }
            if let Some(fase) = item {
                abrir_oferta(world, oferta, fase)?;
            }
        }
        ComandoMercado::EncerrarOferta { oferta } => {
            world.mercado.ofertas.remove(&oferta);
        }
        ComandoMercado::Transferir(t) => transferir(world, *t)?,
        ComandoMercado::PagarParcelas => {
            let parcelas = std::mem::take(&mut world.mercado.parcelas);
            for mut p in parcelas {
                lancar(world, p.pagador, Categoria::Compras, Money(-p.valor.0))?;
                lancar(world, p.recebedor, Categoria::Vendas, p.valor)?;
                p.restantes = p.restantes.saturating_sub(1);
                if p.restantes > 0 {
                    world.mercado.parcelas.push(p);
                }
            }
        }
        ComandoMercado::Bonus { clube, valor } => {
            lancar(world, clube, Categoria::Folha, Money(-valor.0))?;
        }
        ComandoMercado::NovoRumor(r) => world.mercado.rumores.push(r),
        ComandoMercado::Satisfacao(v) => {
            let limiar = regras(world).satisfacao_saida;
            let hoje = world.data;
            for &(id, s) in &v {
                if s < limiar {
                    world.mercado.insatisfeito_desde.entry(id).or_insert(hoje);
                } else {
                    world.mercado.insatisfeito_desde.remove(&id);
                }
            }
            world.mercado.satisfacao.extend(v);
        }
        ComandoMercado::Prometer(p) => world.mercado.promessas.push(p),
        ComandoMercado::CumprirPromessas(v) => {
            let mut i = 0;
            world.mercado.promessas.retain(|_| {
                i += 1;
                !v.contains(&(i - 1))
            });
        }
        ComandoMercado::Estrelas(v) => world.mercado.estrelas = v,
        ComandoMercado::RenovacaoAutomatica(teto) => world.mercado.renovacao_automatica = teto,
        ComandoMercado::RenovacaoRecusada { jogador } => {
            let hoje = world.data;
            let recusas = &mut world.mercado.renovacao_recusada;
            recusas.retain(|_, &mut d| hoje.days_since(d) < DIAS_APOS_RECUSA);
            recusas.insert(jogador, hoje);
        }
        ComandoMercado::Multar { jogador, valor } => {
            let clube = world
                .mercado
                .contratos
                .get(&jogador)
                .ok_or(CoreError::AcaoInvalida {
                    motivo: "atleta sem contrato",
                })?
                .clube;
            lancar(world, clube, Categoria::Multas, valor)?;
            world.mercado.ultima_multa.insert(jogador, world.data);
        }
        ComandoMercado::PodarRumores => {
            let hoje = world.data;
            world.mercado.rumores.retain(|r| r.ate > hoje);
        }
        ComandoMercado::AbrirLeilao(mut l) => {
            l.id = world.mercado.prox_leilao;
            world.mercado.prox_leilao = l.id.checked_add(1).ok_or(CoreError::InvalidRange)?;
            world.mercado.leiloes.push(l);
        }
        ComandoMercado::Lance {
            leilao,
            clube,
            valor,
        } => {
            let l = world
                .mercado
                .leiloes
                .iter_mut()
                .find(|l| l.id == leilao)
                .ok_or(CoreError::AcaoInvalida {
                    motivo: "leilão encerrado",
                })?;
            // dois lances no mesmo dia: fica o maior (o primeiro, no empate)
            if l.lider.is_none_or(|(_, v)| valor > v) {
                l.lider = Some((clube, valor));
            }
        }
        ComandoMercado::FecharLeilao { leilao } => {
            world.mercado.leiloes.retain(|l| l.id != leilao);
        }
        ComandoMercado::AbrirPeneira(p) => world.mercado.peneira = Some(p),
        ComandoMercado::FecharPeneira => world.mercado.peneira = None,
        ComandoMercado::Listar { jogador, listagem } => match listagem {
            Some(l) => {
                world.mercado.listados.insert(jogador, l);
            }
            None => {
                world.mercado.listados.remove(&jogador);
            }
        },
    }
    Ok(())
}

fn abrir_item(
    world: &mut World,
    assunto: Assunto,
    opcoes: u8,
    padrao: u8,
    urgente: bool,
) -> Result<(), CoreError> {
    let prazo = world
        .data
        .add_days(i32::from(regras(world).prazo_caixa_dias))?;
    let id = InboxItemId(world.ids.inbox_item);
    crate::apply(
        world,
        crate::Command::Create {
            tmp: crate::TmpRef(0),
            entity: crate::NewEntity::Inbox(item(opcoes, padrao, urgente, prazo)),
        },
    )?;
    world.mercado.itens.insert(id, assunto);
    if let Assunto::Pedido { jogador, pedido } = assunto {
        world.mercado.ultimo_pedido.insert(jogador, world.data);
        if pedido == TipoPedido::Aumento {
            world.mercado.ultimo_aumento.insert(jogador, world.data);
        }
        // item 14: depois de pedir rescisão, outra só com mais
        // `rescisao_meses_insatisfeito` meses de insatisfação (no meio ele pede
        // para sair)
        if pedido == TipoPedido::Rescisao {
            world.mercado.insatisfeito_desde.insert(jogador, world.data);
        }
    }
    Ok(())
}

fn abrir_oferta(world: &mut World, oferta: u32, fase: Fase) -> Result<(), CoreError> {
    let assunto = Assunto::Oferta { oferta, fase };
    let (n, padrao) = assunto.opcoes();
    abrir_item(world, assunto, n, padrao, false)
}

/// Lança no caixa do clube, se ele tem finanças.
pub(crate) fn lancar(
    world: &mut World,
    clube: ClubId,
    categoria: Categoria,
    valor: Money,
) -> Result<(), CoreError> {
    if valor == Money::ZERO {
        return Ok(());
    }
    match world.gestao.financas.get_mut(&clube) {
        Some(f) => f.lancar(categoria, valor),
        None => Ok(()),
    }
}

/// Stories 11.3 a 11.5: o atleta muda (ou renova): elenco, contrato novo,
/// dinheiro (entrada, parcelas, bônus, revenda e luvas) e o recorde.
fn transferir(world: &mut World, t: Transferencia) -> Result<(), CoreError> {
    let antigo = world.mercado.contratos.get(&t.jogador).copied();
    let renovacao = t.de == Some(t.para);
    if !renovacao {
        if let Some(de) = t.de {
            sair_do_clube(world, de, t.jogador)?;
        }
        let c = world.clubes.get_mut(t.para)?;
        if !c.profissionais.contains(&t.jogador) {
            c.profissionais.push(t.jogador);
        }
    }
    let mut k = ofertas::contrato_dos_termos(world, t.para, t.termos);
    match (t.tipo, t.de, antigo) {
        (TipoOferta::Emprestimo { opcao }, Some(dono), Some(a)) => {
            // o empréstimo vai até o próximo 1º de janeiro
            k.fim = Date::new(world.data.year() + 1, 1, 1)?;
            k.salario = a.salario;
            k.emprestimo = Some(EmprestimoJogador {
                dono,
                fim_dono: a.fim,
                salario_dono: a.salario,
                opcao,
            });
        }
        _ if t.revenda_bps > 0 => k.revenda = t.de.map(|d| (d, t.revenda_bps)),
        _ => {}
    }
    world.mercado.contratos.insert(t.jogador, k);
    world.mercado.livres.remove(&t.jogador);
    world.mercado.listados.remove(&t.jogador);
    if let TipoOferta::Troca { jogador } = t.tipo
        && let Some(de) = t.de
    {
        sair_do_clube(world, t.para, jogador)?;
        world.clubes.get_mut(de)?.profissionais.push(jogador);
        if let Some(k) = world.mercado.contratos.get_mut(&jogador) {
            k.clube = de;
        }
    }
    lancar(world, t.para, Categoria::Luvas, Money(-t.termos.luvas.0))?;
    let Some(de) = t.de.filter(|_| !renovacao) else {
        return Ok(());
    };
    let n = i64::from(t.parcelas.max(1));
    let parcela = t.valor.0 / n;
    let entrada = Money(t.valor.0 - parcela * (n - 1) + t.bonus.0);
    lancar(world, t.para, Categoria::Compras, Money(-entrada.0))?;
    lancar(world, de, Categoria::Vendas, entrada)?;
    if n > 1 && parcela > 0 {
        world.mercado.parcelas.push(Parcela {
            pagador: t.para,
            recebedor: de,
            valor: Money(parcela),
            restantes: (n - 1) as u8,
        });
    }
    // o percentual de revenda do contrato antigo sai da venda
    if let Some((credor, bps)) = antigo.and_then(|a| a.revenda)
        && credor != t.para
    {
        let parte = Money(t.valor.0.saturating_mul(i64::from(bps)) / 10_000);
        lancar(world, de, Categoria::Vendas, Money(-parte.0))?;
        lancar(world, credor, Categoria::Vendas, parte)?;
    }
    let recorde = world.recordes.maior_transferencia;
    if t.valor.0 > 0 && recorde.is_none_or(|r| t.valor > r.valor) {
        world.recordes.maior_transferencia = Some(crate::records::RecordeTransferencia {
            jogador: t.jogador,
            de,
            para: t.para,
            valor: t.valor,
            data: world.data,
        });
    }
    Ok(())
}

/// Tira o atleta do elenco: numeração e escalação gravada caem.
pub(crate) fn sair_do_clube(
    world: &mut World,
    clube: ClubId,
    jogador: PlayerId,
) -> Result<(), CoreError> {
    let c = world.clubes.get_mut(clube)?;
    let antes = c.profissionais.len() + c.juniores.len();
    c.profissionais.retain(|&p| p != jogador);
    c.juniores.retain(|&p| p != jogador);
    if c.profissionais.len() + c.juniores.len() != antes {
        c.numeracao.remove(&jogador);
        // a escalação gravada não pode citar quem saiu: volta a automática
        // (a que não o cita fica, com postura e estilo)
        if c.escalacao.as_ref().is_some_and(|e| e.usa(jogador)) {
            c.escalacao = None;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;

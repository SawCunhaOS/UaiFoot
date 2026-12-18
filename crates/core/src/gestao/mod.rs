//! Épico 10 (trilha B): o que o clube administra fora da partida.
//!
//! Tudo fica em [`Gestao`], um único campo do [`World`](crate::World), para que
//! a fusão com outras trilhas mexa no mínimo de tipos existentes.

pub mod amistosos;
pub mod entrosamento;
pub mod estadio;
pub mod financas;
pub mod patrocinio;
pub mod torneio;
pub mod treino;

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

pub use treino::{
    Atividade, AvisoTreino, GrupoTreino, Intensidade, PlanoTreino, PontosTreino, Previsao, Treinos,
    bonus_de_treino, plano_do_auxiliar, plano_do_clube, prever,
};

use crate::{ClubId, Command, CoreError, PlayerId, World};

/// Estado de gestão do mundo.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Gestao {
    /// Story 10.3: jogos seguidos de cada atleta até o último em que atuou,
    /// cada um a no máximo `janela_dias` do anterior. Dono: etapa `PostMatch`.
    #[serde(default)]
    pub sequencia: BTreeMap<PlayerId, u8>,
    /// Story 10.4: o plano de treino definido pelo clube; ausente = padrão.
    /// Dono: etapa `ComandosDoUsuario`.
    #[serde(default)]
    pub treinos: BTreeMap<ClubId, PlanoTreino>,
    /// FR-56: os clubes cujo treino o auxiliar planeja ([`plano_do_auxiliar`]).
    /// Dono: etapa `ComandosDoUsuario`.
    #[serde(default)]
    pub treino_delegado: BTreeSet<ClubId>,
    /// Story 10.4: pontos de treino da temporada de cada atleta. Dono: etapa
    /// `PostMatch` (o treino do dia).
    #[serde(default)]
    pub treino_pontos: BTreeMap<PlayerId, PontosTreino>,
    /// Story 10.7: caixa e contas de cada clube (não seleção). Dono: etapa
    /// `Club` (o sistema de finanças).
    #[serde(default)]
    pub financas: BTreeMap<ClubId, financas::FinancasClube>,
    /// FR-52: pedidos de empréstimo do usuário (`None` = quitar), cumpridos no
    /// mesmo dia. Dono: etapa `ComandosDoUsuario`.
    #[serde(default)]
    pub pedidos_emprestimo: Vec<(crate::Date, ClubId, Option<crate::Money>)>,
    /// Story 8-4: os atletas que o usuário observa, em ordem de ID. Dono: etapa
    /// `ComandosDoUsuario` (o engine aplica o pedido na hora).
    #[serde(default)]
    pub observados: BTreeSet<PlayerId>,
    /// Story 12.1: preços e escolhas do usuário para o estádio. Dono: etapa
    /// `ComandosDoUsuario`.
    #[serde(default)]
    pub config_estadio: BTreeMap<ClubId, estadio::ConfigEstadio>,
    /// Épico 12: setores, obras e gramado de cada clube. Dono: etapa `Club`.
    #[serde(default)]
    pub estadios: BTreeMap<ClubId, estadio::EstadioClube>,
    /// Épico 12: pedidos do usuário que mexem no caixa, cumpridos pela etapa
    /// `Club` no mesmo dia. Dono: etapa `ComandosDoUsuario`.
    #[serde(default)]
    pub pedidos: Vec<(crate::Date, PedidoClube)>,
    /// Story 12.4: contratos e propostas de patrocínio. Dono: etapa `Club`.
    #[serde(default)]
    pub patrocinios: BTreeMap<ClubId, patrocinio::Patrocinios>,
    /// FR-60: os torneios amistosos do usuário. Dono: etapas
    /// `ComandosDoUsuario` (criação) e `Club` (final e campeão).
    #[serde(default)]
    pub torneios: Vec<torneio::TorneioAmistoso>,
    /// FR-60: o convite em aberto para o torneio de pré-temporada de um
    /// clube da IA. Dono: etapas `Club` (convite e prazo) e
    /// `ComandosDoUsuario` (resposta).
    #[serde(default)]
    pub convite: Option<torneio::ConviteTorneio>,
    /// Item 14 da 4.3: o entrosamento de cada clube que ja jogou. Dono: etapa
    /// `PostMatch`.
    #[serde(default)]
    pub entrosamento: BTreeMap<ClubId, entrosamento::Entrosamento>,
}

/// Pedido do usuário à gestão do clube, dentro de `UserCommand::Clube`.
///
/// O `postcard` grava o índice da variante no log de replay: só acrescente no fim.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum PedidoClube {
    /// Story 10.4: grava o plano de treino; `None` volta ao padrão.
    DefinirTreino {
        clube: ClubId,
        plano: Option<PlanoTreino>,
    },
    /// Story 10.5: sobe o júnior ao profissional antes dos jogos do dia.
    PromoverJunior { clube: ClubId, jogador: PlayerId },
    /// Story 10.6: marca um amistoso; `em_casa` diz o mando do `clube`.
    MarcarAmistoso {
        clube: ClubId,
        adversario: ClubId,
        data: crate::Date,
        em_casa: bool,
    },
    /// Story 10.6: cancela um amistoso do clube ainda não jogado.
    CancelarAmistoso {
        clube: ClubId,
        partida: crate::MatchId,
    },
    /// FR-52: pede um empréstimo bancário até o teto do clube.
    PedirEmprestimo { clube: ClubId, valor: crate::Money },
    /// FR-52: quita de uma vez o saldo do empréstimo.
    QuitarEmprestimo { clube: ClubId },
    /// Story 8-4: põe o atleta na lista de observados, ou o tira dela.
    AlternarObservado { jogador: PlayerId },
    /// Story 12.1: grava preços por setor e por competição.
    DefinirEstadio {
        clube: ClubId,
        config: estadio::ConfigEstadio,
    },
    /// Story 12.2: inicia uma obra; o custo sai do caixa no mesmo dia.
    IniciarObra {
        clube: ClubId,
        tipo: estadio::TipoObra,
    },
    /// Story 12.4: aceita, recusa ou negocia uma oferta aberta da cota. A
    /// decisao de 16/12/2026 (item 8) deixa o usuario escolher qualquer
    /// oferta: `marca` (`Termos::marca`) a identifica dentro da cota.
    ResponderPatrocinio {
        clube: ClubId,
        cota: patrocinio::Cota,
        marca: u16,
        resposta: patrocinio::RespostaPatrocinio,
    },
    /// Story 12.4: rompe o contrato da cota, pagando a multa.
    RescindirPatrocinio {
        clube: ClubId,
        cota: patrocinio::Cota,
    },
    /// FR-60: cria um torneio amistoso com convidados e fórmula.
    CriarTorneio {
        clube: ClubId,
        nome: String,
        convidados: Vec<ClubId>,
        mata_mata: bool,
        inicio: crate::Date,
    },
    /// FR-56: entrega (ou retoma) o planejamento do treino ao auxiliar.
    DelegarTreino { clube: ClubId, delegar: bool },
    /// FR-60: aceita ou recusa o convite para o torneio de pré-temporada.
    ResponderConvite { clube: ClubId, aceitar: bool },
}

/// Escritas da gestão (AD-2), aplicadas só por [`aplicar`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ComandoGestao {
    DefinirTreino {
        clube: ClubId,
        plano: Option<PlanoTreino>,
    },
    DelegarTreino {
        clube: ClubId,
        delegar: bool,
    },
    /// Soma os pontos de treino do dia na temporada corrente.
    Treinar {
        jogador: PlayerId,
        pontos: [u16; 3],
    },
    /// Story 10.6: a partida do amistoso nasce com o próximo `MatchId`.
    CriarAmistoso(Box<crate::Fixture>),
    CancelarAmistoso {
        partida: crate::MatchId,
    },
    /// Story 10.7: um delta no caixa, com categoria.
    Lancar {
        clube: ClubId,
        categoria: financas::Categoria,
        valor: crate::Money,
    },
    /// Story 10.7: fecha o mês no histórico do clube.
    FecharMes {
        clube: ClubId,
        ano: i32,
        mes: u8,
    },
    /// FR-52: registra o pedido do dia (`None` = quitar), cumprido pelas
    /// finanças na etapa `Club`.
    SolicitarEmprestimo {
        clube: ClubId,
        valor: Option<crate::Money>,
    },
    /// FR-52: o dinheiro entra e nasce a dívida, com os juros.
    ContratarEmprestimo {
        clube: ClubId,
        valor: crate::Money,
    },
    /// FR-52: uma parcela ou a quitação sai do caixa e abate a dívida.
    Amortizar {
        clube: ClubId,
        valor: crate::Money,
    },
    /// Story 10.8: a venda forçada de quem está no vermelho.
    VendaForcada {
        vendedor: ClubId,
        comprador: ClubId,
        jogador: PlayerId,
        valor: crate::Money,
    },
    /// Story 8-4: entra ou sai da lista de observados.
    AlternarObservado {
        jogador: PlayerId,
    },
    /// Story 12.1: as escolhas do usuário para o estádio.
    DefinirEstadio {
        clube: ClubId,
        config: estadio::ConfigEstadio,
    },
    /// Épico 12: registra o pedido do dia, cumprido na etapa `Club`.
    Agendar(PedidoClube),
    /// Story 12.2: o custo sai do caixa e a obra começa.
    IniciarObra {
        clube: ClubId,
        tipo: estadio::TipoObra,
    },
    /// Story 12.2: a obra termina e o efeito entra.
    ConcluirObra {
        clube: ClubId,
        tipo: estadio::TipoObra,
    },
    /// Story 12.3: a nova qualidade do gramado.
    Gramado {
        clube: ClubId,
        valor: u8,
    },
    /// Story 12.4: propostas, contratos e pagamentos de patrocínio.
    Patrocinio {
        clube: ClubId,
        acao: patrocinio::AcaoPatrocinio,
    },
    /// FR-60: o torneio nasce com as partidas da primeira fase.
    CriarTorneio(Box<(torneio::TorneioAmistoso, Vec<crate::Fixture>)>),
    /// FR-60: uma partida nova do torneio (a final do mata-mata).
    TorneioPartida {
        torneio: usize,
        partida: Box<crate::Fixture>,
    },
    /// FR-60: o torneio termina com o campeão.
    TorneioCampeao {
        torneio: usize,
        campeao: ClubId,
    },
    /// FR-60: o convite em aberto para o clube do usuário (`None` = sai).
    Convite {
        clube: ClubId,
        convite: Option<Box<torneio::ConviteTorneio>>,
    },
    /// Story 10.8: o orçamento da temporada, fixado na virada.
    DefinirOrcamento {
        clube: ClubId,
        orcamento: financas::Orcamento,
    },
    /// O público da partida jogada hoje, gravado junto da bilheteria.
    RegistrarPublico {
        partida: crate::MatchId,
        publico: u32,
    },
    /// Item 14 da 4.3: o entrosamento do clube depois do jogo.
    Entrosar {
        clube: ClubId,
        entrosamento: entrosamento::Entrosamento,
    },
}

impl ComandoGestao {
    /// O ID da entidade alvo, para a chave de ordenação.
    pub fn entidade(&self) -> u32 {
        match self {
            Self::DefinirTreino { clube, .. } | Self::DelegarTreino { clube, .. } => clube.0,
            Self::Treinar { jogador, .. } => jogador.0,
            Self::CriarAmistoso(f) => f.mandante.0,
            Self::CancelarAmistoso { partida } | Self::RegistrarPublico { partida, .. } => {
                partida.0
            }
            Self::Lancar { clube, .. }
            | Self::FecharMes { clube, .. }
            | Self::SolicitarEmprestimo { clube, .. }
            | Self::ContratarEmprestimo { clube, .. }
            | Self::Amortizar { clube, .. }
            | Self::DefinirEstadio { clube, .. }
            | Self::IniciarObra { clube, .. }
            | Self::ConcluirObra { clube, .. }
            | Self::Gramado { clube, .. }
            | Self::Patrocinio { clube, .. }
            | Self::DefinirOrcamento { clube, .. }
            | Self::Convite { clube, .. }
            | Self::Entrosar { clube, .. } => clube.0,
            Self::Agendar(p) => p.clube().0,
            Self::VendaForcada { vendedor, .. } => vendedor.0,
            Self::AlternarObservado { jogador } => jogador.0,
            Self::CriarTorneio(t) => t.0.sede.0,
            Self::TorneioPartida { torneio, .. } | Self::TorneioCampeao { torneio, .. } => {
                u32::try_from(*torneio).unwrap_or(u32::MAX)
            }
        }
    }
}

/// Confere o pedido ao entrar na fila: um inválido travaria o dia.
pub fn validar(world: &World, pedido: &PedidoClube) -> Result<(), CoreError> {
    validar_com(world, pedido, true)
}

fn validar_com(world: &World, pedido: &PedidoClube, na_entrada: bool) -> Result<(), CoreError> {
    match pedido {
        PedidoClube::DelegarTreino { clube, .. } => world.clubes.get(*clube).map(drop),
        PedidoClube::DefinirTreino { clube, plano } => {
            let c = world.clubes.get(*clube)?;
            let fora = plano
                .iter()
                .flat_map(|p| p.individuais.keys())
                .any(|j| !c.profissionais.contains(j) && !c.juniores.contains(j));
            if fora {
                return Err(CoreError::AcaoInvalida {
                    motivo: "treino individual de atleta de outro clube",
                });
            }
            Ok(())
        }
        PedidoClube::PromoverJunior { clube, jogador } => {
            if !world.clubes.get(*clube)?.juniores.contains(jogador) {
                return Err(CoreError::AcaoInvalida {
                    motivo: "o atleta não é júnior do clube",
                });
            }
            Ok(())
        }
        PedidoClube::MarcarAmistoso {
            clube,
            adversario,
            data,
            ..
        } => amistosos::validar_marcacao(world, *clube, *adversario, *data, na_entrada),
        PedidoClube::CancelarAmistoso { clube, partida } => {
            amistosos::validar_cancelamento(world, *clube, *partida)
        }
        PedidoClube::PedirEmprestimo { clube, valor } => {
            financas::validar_emprestimo(world, *clube, Some(*valor))
        }
        PedidoClube::QuitarEmprestimo { clube } => {
            financas::validar_emprestimo(world, *clube, None)
        }
        PedidoClube::AlternarObservado { jogador } => world.jogadores.get(*jogador).map(|_| ()),
        PedidoClube::DefinirEstadio { clube, config } => {
            estadio::validar_config(world, *clube, config)
        }
        PedidoClube::IniciarObra { clube, tipo } => {
            if na_entrada
                && world
                    .comandos_do_usuario
                    .contains(&crate::UserCommand::Clube(pedido.clone()))
            {
                return Err(CoreError::AcaoInvalida {
                    motivo: "obra já pedida na fila",
                });
            }
            estadio::validar_obra(world, *clube, *tipo)
        }
        PedidoClube::ResponderPatrocinio { .. } | PedidoClube::RescindirPatrocinio { .. } => {
            // um pedido por cota na fila, salvo recusas de marcas diferentes:
            // aceitar, negociar ou rescindir decidem a cota inteira
            let repetido = world.comandos_do_usuario.iter().any(|c| {
                matches!(c, crate::UserCommand::Clube(p)
                    if patrocinio_da_cota(p) == patrocinio_da_cota(pedido)
                        && !recusas_distintas(p, pedido))
            });
            if na_entrada && repetido {
                return Err(CoreError::AcaoInvalida {
                    motivo: "cota já com pedido na fila",
                });
            }
            patrocinio::validar(world, pedido)
        }
        PedidoClube::CriarTorneio {
            clube,
            nome,
            convidados,
            mata_mata,
            inicio,
        } => {
            let na_fila = world.comandos_do_usuario.iter().any(|c| {
                matches!(
                    c,
                    crate::UserCommand::Clube(PedidoClube::CriarTorneio { .. })
                )
            });
            if na_entrada && na_fila {
                return Err(CoreError::AcaoInvalida {
                    motivo: "torneio já pedido na fila",
                });
            }
            torneio::validar(world, *clube, nome, convidados, *mata_mata, *inicio)
        }
        PedidoClube::ResponderConvite { clube, aceitar } => {
            torneio::validar_resposta(world, *clube, *aceitar)
        }
    }
}

/// Dois pedidos que recusam marcas diferentes da mesma cota convivem na fila.
fn recusas_distintas(a: &PedidoClube, b: &PedidoClube) -> bool {
    use patrocinio::RespostaPatrocinio::Recusar;
    matches!(
        (a, b),
        (
            PedidoClube::ResponderPatrocinio { marca: x, resposta: Recusar, .. },
            PedidoClube::ResponderPatrocinio { marca: y, resposta: Recusar, .. },
        ) if x != y
    )
}

/// O clube e a cota de um pedido de patrocínio.
fn patrocinio_da_cota(p: &PedidoClube) -> Option<(ClubId, patrocinio::Cota)> {
    match p {
        PedidoClube::ResponderPatrocinio { clube, cota, .. }
        | PedidoClube::RescindirPatrocinio { clube, cota } => Some((*clube, *cota)),
        _ => None,
    }
}

impl PedidoClube {
    /// O clube do pedido.
    pub fn clube(&self) -> ClubId {
        match self {
            Self::DefinirTreino { clube, .. }
            | Self::DelegarTreino { clube, .. }
            | Self::PromoverJunior { clube, .. }
            | Self::MarcarAmistoso { clube, .. }
            | Self::CancelarAmistoso { clube, .. }
            | Self::PedirEmprestimo { clube, .. }
            | Self::QuitarEmprestimo { clube }
            | Self::DefinirEstadio { clube, .. }
            | Self::IniciarObra { clube, .. }
            | Self::ResponderPatrocinio { clube, .. }
            | Self::RescindirPatrocinio { clube, .. }
            | Self::CriarTorneio { clube, .. }
            | Self::ResponderConvite { clube, .. } => *clube,
            // a lista de observados é do usuário, não de um clube; o pedido é
            // aplicado na hora e nunca passa pela fila de `Agendar`
            Self::AlternarObservado { .. } => ClubId(0),
        }
    }
}

/// Story 10.6: os amistosos na fila do usuário, `(clube, adversário, data)`.
pub fn amistosos_na_fila(world: &World) -> impl Iterator<Item = (ClubId, ClubId, crate::Date)> {
    world.comandos_do_usuario.iter().filter_map(|c| match c {
        crate::UserCommand::Clube(PedidoClube::MarcarAmistoso {
            clube,
            adversario,
            data,
            ..
        }) => Some((*clube, *adversario, *data)),
        _ => None,
    })
}

/// Os comandos que cumprem o pedido na etapa `ComandosDoUsuario`.
pub fn comandos_do_pedido(world: &World, pedido: &PedidoClube) -> Vec<Command> {
    if validar_com(world, pedido, false).is_err() {
        return Vec::new();
    }
    match pedido {
        PedidoClube::DefinirTreino { clube, plano } => {
            vec![Command::Gestao(ComandoGestao::DefinirTreino {
                clube: *clube,
                plano: plano.clone(),
            })]
        }
        PedidoClube::DelegarTreino { clube, delegar } => {
            vec![Command::Gestao(ComandoGestao::DelegarTreino {
                clube: *clube,
                delegar: *delegar,
            })]
        }
        PedidoClube::PromoverJunior { clube, jogador } => vec![Command::PromoverJunior {
            clube: *clube,
            jogador: *jogador,
        }],
        PedidoClube::MarcarAmistoso {
            clube,
            adversario,
            data,
            em_casa,
        } => {
            let (m, v) = if *em_casa {
                (*clube, *adversario)
            } else {
                (*adversario, *clube)
            };
            let f = amistosos::partida(world, m, v, *data);
            vec![Command::Gestao(ComandoGestao::CriarAmistoso(Box::new(f)))]
        }
        PedidoClube::CancelarAmistoso { partida, .. } => {
            vec![Command::Gestao(ComandoGestao::CancelarAmistoso {
                partida: *partida,
            })]
        }
        PedidoClube::PedirEmprestimo { clube, valor } => {
            vec![Command::Gestao(ComandoGestao::SolicitarEmprestimo {
                clube: *clube,
                valor: Some(*valor),
            })]
        }
        PedidoClube::QuitarEmprestimo { clube } => {
            vec![Command::Gestao(ComandoGestao::SolicitarEmprestimo {
                clube: *clube,
                valor: None,
            })]
        }
        PedidoClube::AlternarObservado { jogador } => {
            vec![Command::Gestao(ComandoGestao::AlternarObservado {
                jogador: *jogador,
            })]
        }
        PedidoClube::DefinirEstadio { clube, config } => {
            vec![Command::Gestao(ComandoGestao::DefinirEstadio {
                clube: *clube,
                config: config.clone(),
            })]
        }
        PedidoClube::CriarTorneio {
            clube,
            nome,
            convidados,
            mata_mata,
            inicio,
        } => torneio::criar(world, *clube, nome, convidados, *mata_mata, *inicio)
            .map(|t| vec![Command::Gestao(ComandoGestao::CriarTorneio(Box::new(t)))])
            .unwrap_or_default(),
        PedidoClube::ResponderConvite { clube, aceitar } => {
            torneio::responder(world, *clube, *aceitar)
        }
        PedidoClube::IniciarObra { .. }
        | PedidoClube::ResponderPatrocinio { .. }
        | PedidoClube::RescindirPatrocinio { .. } => {
            vec![Command::Gestao(ComandoGestao::Agendar(pedido.clone()))]
        }
    }
}

/// Os pedidos agendados para hoje (cumpridos na etapa `Club`).
pub fn pedidos_de_hoje(world: &World) -> impl Iterator<Item = &PedidoClube> {
    world
        .gestao
        .pedidos
        .iter()
        .filter(|(d, _)| *d == world.data)
        .map(|(_, p)| p)
}

/// Story 10.5: juniores com promoção na fila do usuário (efeito no próximo avanço,
/// antes de qualquer jogo).
pub fn promocoes_pendentes(world: &World) -> Vec<PlayerId> {
    world
        .comandos_do_usuario
        .iter()
        .filter_map(|c| match c {
            crate::UserCommand::Clube(PedidoClube::PromoverJunior { jogador, .. }) => {
                Some(*jogador)
            }
            _ => None,
        })
        .collect()
}

/// Cria a partida e devolve o `MatchId` que ela recebeu.
fn criar_partida(world: &mut World, f: crate::Fixture) -> Result<crate::MatchId, CoreError> {
    let id = crate::MatchId(world.ids.match_);
    crate::apply(
        world,
        Command::Create {
            tmp: crate::TmpRef(0),
            entity: crate::NewEntity::Fixture(f),
        },
    )?;
    Ok(id)
}

/// A única escrita nos campos de [`Gestao`].
pub(crate) fn aplicar(world: &mut World, comando: ComandoGestao) -> Result<(), CoreError> {
    match comando {
        ComandoGestao::Entrosar {
            clube,
            entrosamento,
        } => {
            world.gestao.entrosamento.insert(clube, entrosamento);
        }
        ComandoGestao::DelegarTreino { clube, delegar } => {
            world.clubes.get(clube)?;
            if delegar {
                world.gestao.treino_delegado.insert(clube);
            } else {
                world.gestao.treino_delegado.remove(&clube);
            }
        }
        ComandoGestao::DefinirTreino { clube, plano } => {
            world.clubes.get(clube)?;
            // o plano do técnico tira o treino das mãos do auxiliar
            world.gestao.treino_delegado.remove(&clube);
            match plano {
                Some(p) => world.gestao.treinos.insert(clube, p),
                None => world.gestao.treinos.remove(&clube),
            };
        }
        ComandoGestao::CriarAmistoso(f) => {
            // a data já foi conferida na entrada; ocupada agora, o pedido some
            if amistosos::ocupado(world, f.mandante, f.data)
                || amistosos::ocupado(world, f.visitante, f.data)
            {
                return Ok(());
            }
            crate::apply(
                world,
                Command::Create {
                    tmp: crate::TmpRef(0),
                    entity: crate::NewEntity::Fixture(*f),
                },
            )?;
        }
        ComandoGestao::CriarTorneio(t) => {
            let (mut t, jogos) = *t;
            for f in jogos {
                t.partidas.push(criar_partida(world, f)?);
            }
            world.gestao.torneios.push(t);
        }
        ComandoGestao::TorneioPartida { torneio, partida } => {
            let id = criar_partida(world, *partida)?;
            world
                .gestao
                .torneios
                .get_mut(torneio)
                .ok_or(CoreError::InvalidRange)?
                .partidas
                .push(id);
        }
        ComandoGestao::TorneioCampeao { torneio, campeao } => {
            world
                .gestao
                .torneios
                .get_mut(torneio)
                .ok_or(CoreError::InvalidRange)?
                .campeao = Some(campeao);
        }
        ComandoGestao::CancelarAmistoso { partida } => {
            let f = world.partidas.get(partida)?;
            if f.tipo != crate::TipoPartida::Amistoso || f.resultado.is_some() {
                return Err(CoreError::AcaoInvalida {
                    motivo: "não é amistoso a cancelar",
                });
            }
            world.partidas.remove(partida);
            world.delegacoes.escolhas.retain(|m| *m != partida);
        }
        ComandoGestao::Lancar {
            clube,
            categoria,
            valor,
        } => {
            world
                .gestao
                .financas
                .get_mut(&clube)
                .ok_or(CoreError::AcaoInvalida {
                    motivo: "clube sem finanças",
                })?
                .lancar(categoria, valor)?;
        }
        ComandoGestao::RegistrarPublico { partida, publico } => {
            world.partidas.get_mut(partida)?.publico = publico;
        }
        ComandoGestao::SolicitarEmprestimo { clube, valor } => {
            let hoje = world.data;
            let fila = &mut world.gestao.pedidos_emprestimo;
            fila.retain(|(d, _, _)| *d == hoje);
            fila.push((hoje, clube, valor));
        }
        ComandoGestao::ContratarEmprestimo { clube, valor } => {
            let r = financas::regras(world).into_owned();
            financas::de(world, clube)?.contratar(&r, valor)?;
        }
        ComandoGestao::Amortizar { clube, valor } => {
            financas::de(world, clube)?.amortizar(valor)?;
        }
        ComandoGestao::VendaForcada {
            vendedor,
            comprador,
            jogador,
            valor,
        } => financas::vender(world, vendedor, comprador, jogador, valor)?,
        ComandoGestao::AlternarObservado { jogador } => {
            world.jogadores.get(jogador)?;
            let lista = &mut world.gestao.observados;
            if !lista.remove(&jogador) {
                lista.insert(jogador);
            }
        }
        ComandoGestao::DefinirEstadio { clube, config } => {
            world.clubes.get(clube)?;
            world.gestao.config_estadio.insert(clube, config);
        }
        ComandoGestao::Agendar(pedido) => {
            let hoje = world.data;
            let fila = &mut world.gestao.pedidos;
            fila.retain(|(d, _)| *d == hoje);
            fila.push((hoje, pedido));
        }
        ComandoGestao::IniciarObra { clube, tipo } => estadio::iniciar_obra(world, clube, tipo)?,
        ComandoGestao::ConcluirObra { clube, tipo } => estadio::concluir_obra(world, clube, tipo),
        ComandoGestao::Patrocinio { clube, acao } => patrocinio::aplicar(world, clube, acao)?,
        ComandoGestao::Gramado { clube, valor } => {
            let mut e = estadio::estadio(world, clube);
            e.gramado = valor.min(100);
            world.gestao.estadios.insert(clube, e);
        }
        ComandoGestao::Convite { clube, convite } => {
            world.clubes.get(clube)?;
            world.gestao.convite = convite.map(|c| *c);
        }
        ComandoGestao::DefinirOrcamento { clube, orcamento } => {
            // FR-27: a virada repõe a verba garantida no contrato do técnico
            let garantida = financas::verba_minima(world, clube);
            let f = financas::de(world, clube)?;
            f.orcamento = Some(orcamento);
            f.verba_garantida = garantida;
        }
        ComandoGestao::FecharMes { clube, ano, mes } => {
            if let Some(f) = world.gestao.financas.get_mut(&clube) {
                f.fechar_mes(ano, mes);
            }
        }
        ComandoGestao::Treinar { jogador, pontos } => {
            somar_pontos_treino(world, jogador, pontos);
        }
    }
    Ok(())
}

/// O clube e o atleta de um evento da gestão; `None` nos demais eventos.
pub fn sujeitos_do_evento(kind: crate::GameEventKind) -> Option<(ClubId, Option<PlayerId>)> {
    use crate::GameEventKind as K;
    match kind {
        K::LesaoEmTreino { clube, jogador, .. } => Some((clube, Some(jogador))),
        K::RelatorioFinanceiro { clube, .. } | K::SalariosAtrasados { clube } => {
            Some((clube, None))
        }
        K::VendaForcada { clube, jogador, .. } => Some((clube, Some(jogador))),
        K::Mercado(m) => {
            let (clube, jogador) = m.sujeitos();
            Some((clube, Some(jogador)))
        }
        K::EstadioAlugado { clube, .. }
        | K::PropostaPatrocinio { clube, .. }
        | K::MetaDePatrocinio { clube, .. }
        | K::PatrocinioEncerrado { clube, .. }
        | K::ConviteTorneio { clube, .. } => Some((clube, None)),
        _ => None,
    }
}

/// O clube do técnico do usuário: o do contrato de clube ativo.
/// Lido do índice do dia quando há um ([`crate::indices`]).
pub fn clube_do_usuario(world: &World) -> Option<ClubId> {
    crate::indices::clube_do_usuario(world)
}

/// Feed para o clube do usuário; silêncio para o resto do mundo.
pub fn prioridade_do_clube(world: &World, clube: ClubId) -> crate::EventPriority {
    if clube_do_usuario(world) == Some(clube) {
        crate::EventPriority::Feed
    } else {
        crate::EventPriority::Silencioso
    }
}

/// Story 10.3: jogos seguidos que o atleta já traz para uma partida em `world.data`;
/// zero se descansou mais que a janela das regras.
pub fn sequencia_ativa(world: &World, jogador: PlayerId) -> u8 {
    let janela = i32::from(world.regras_jogadores.recuperacao.lesao.janela_dias);
    let Ok(p) = world.jogadores.get(jogador) else {
        return 0;
    };
    match p.estado.atuou_no_dia {
        Some(d) if (0..=janela).contains(&world.data.days_since(d)) => {
            world.gestao.sequencia.get(&jogador).copied().unwrap_or(1)
        }
        _ => 0,
    }
}

/// Soma `pontos` aos pontos de treino da temporada do atleta, zerando os de
/// uma temporada anterior.
pub(crate) fn somar_pontos_treino(world: &mut World, jogador: PlayerId, pontos: [u16; 3]) {
    let temporada = world.season;
    let t = world.gestao.treino_pontos.entry(jogador).or_default();
    if t.temporada != temporada {
        *t = PontosTreino {
            temporada,
            pontos: [0; 3],
        };
    }
    for (acc, p) in t.pontos.iter_mut().zip(pontos) {
        *acc = acc.saturating_add(p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::match_sim::tests::world;
    use crate::{Command, CoreError, Ref, apply};

    #[test]
    fn games_close_together_build_a_streak_and_rest_resets_it() -> Result<(), CoreError> {
        let mut w = world()?;
        let id = PlayerId(0);
        let jogou = |w: &mut World, dias: i32| -> Result<(), CoreError> {
            let data = w.data.add_days(dias)?;
            apply(
                w,
                Command::RegistrarAtuacaoDia {
                    jogador: Ref::Id(id),
                    data,
                },
            )?;
            Ok(())
        };
        assert_eq!(sequencia_ativa(&w, id), 0);
        jogou(&mut w, -6)?;
        jogou(&mut w, -3)?;
        jogou(&mut w, -1)?;
        assert_eq!(w.gestao.sequencia.get(&id), Some(&3));
        assert_eq!(sequencia_ativa(&w, id), 3);
        // cinco dias de descanso: chega zerado, e o próximo jogo recomeça a conta
        w.data = w.data.add_days(4)?;
        assert_eq!(sequencia_ativa(&w, id), 0);
        jogou(&mut w, 0)?;
        assert_eq!(w.gestao.sequencia.get(&id), Some(&1));
        Ok(())
    }
}

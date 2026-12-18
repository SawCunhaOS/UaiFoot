//! Os pedidos do usuário ao mercado, dentro de `UserCommand::Mercado`:
//! conferidos ao entrar na fila e cumpridos na etapa `ComandosDoUsuario`.

use serde::{Deserialize, Serialize};

use super::ofertas::{
    Etapa, Oferta, TermosJogador, TipoOferta, clube_usuario, negociando, validar_contratacao,
    valor_de_mercado,
};
use super::{ComandoMercado, Fase, Listagem, Transferencia, regras};
use crate::{ClubId, Command, CoreError, Date, Money, PlayerId, World};

/// Pedido do usuário ao mercado.
///
/// O `postcard` grava o índice da variante no log de replay: só acrescente no fim.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum PedidoMercado {
    /// Põe ou tira o atleta da lista de observados (a mesma de
    /// `PedidoClube::AlternarObservado`, em `Gestao::observados`).
    Observar { jogador: PlayerId, sim: bool },
    /// Proposta ao clube do atleta (ou, livre ou no pré-contrato, direto a
    /// ele).
    Propor {
        jogador: PlayerId,
        tipo: TipoOferta,
        valor: Money,
        parcelas: u8,
        revenda_bps: u16,
        bonus: Money,
    },
    /// Oferece o contrato ao atleta numa negociação com o clube acertado.
    OferecerContrato { oferta: u32, termos: TermosJogador },
    /// Oferece a renovação a um atleta do elenco.
    Renovar {
        jogador: PlayerId,
        termos: TermosJogador,
    },
    /// Põe à venda, para empréstimo ou (`None`) tira do mercado.
    Listar {
        jogador: PlayerId,
        listagem: Option<Listagem>,
    },
    /// Vende já ao clube da IA que mais paga, por 80% do valor.
    VenderAgora { jogador: PlayerId },
    /// Desiste de uma negociação aberta.
    Desistir { oferta: u32 },
    /// Exerce a opção de compra do atleta emprestado ao usuário.
    ExercerOpcao { jogador: PlayerId },
    /// FR-56: renova sozinho quem chega aos últimos meses pedindo até `teto`
    /// por mês (`None`: desliga).
    RenovacaoAutomatica { teto: Option<Money> },
    /// FR-61: multa por indisciplina (suspenso ou com pedido recente), até o
    /// teto do salário mensal.
    Multar { jogador: PlayerId, valor: Money },
    /// FR-62: encerra a carreira do veterano (a partir de
    /// [`IDADE_APOSENTAR`]) e indica um jovem do elenco como sucessor.
    Aposentar {
        jogador: PlayerId,
        sucessor: Option<PlayerId>,
    },
    /// Story 19.1: lance no leilão, de ao menos o próximo lance aceito.
    Lance { leilao: u32, valor: Money },
    /// Story 19.2: os candidatos da peneira aprovados (índices; vazio
    /// dispensa todos). Fecha a peneira e responde o item da Caixa.
    Peneira { escolhidos: Vec<u8> },
    /// G11 (tela 41): a [`PedidoMercado::Propor`] com o contrato que o
    /// usuário oferece ao atleta. Com o clube de acordo (ou com o atleta
    /// livre), os `termos` vão direto ao atleta, sem o passo "acerte com o
    /// atleta" na Caixa. Variante no fim: o save antigo segue lido.
    ProporComTermos {
        jogador: PlayerId,
        tipo: TipoOferta,
        valor: Money,
        parcelas: u8,
        revenda_bps: u16,
        bonus: Money,
        termos: TermosJogador,
    },
}

impl PedidoMercado {
    /// A [`PedidoMercado::Propor`] por trás de uma `ProporComTermos` (e os
    /// termos); `None` nas outras variantes.
    fn sem_termos(&self) -> Option<(PedidoMercado, TermosJogador)> {
        let PedidoMercado::ProporComTermos {
            jogador,
            tipo,
            valor,
            parcelas,
            revenda_bps,
            bonus,
            termos,
        } = *self
        else {
            return None;
        };
        let propor = PedidoMercado::Propor {
            jogador,
            tipo,
            valor,
            parcelas,
            revenda_bps,
            bonus,
        };
        Some((propor, termos))
    }
}

/// FR-62: idade mínima para o usuário aposentar um atleta.
pub const IDADE_APOSENTAR: u8 = 33;
/// FR-62: idade máxima do sucessor.
pub const IDADE_SUCESSOR: u8 = 21;
/// FR-62: moral que o sucessor ganha.
const MORAL_SUCESSOR: i64 = 20;
/// `TmpRef` do técnico que nasce do aposentado (somado ao `PlayerId`).
const TMP_EX_JOGADOR: u32 = 6_000_000;

/// FR-61: a multa máxima do atleta e se ele pode ser multado hoje
/// (suspenso, ou pediu algo nos últimos 30 dias; uma multa a cada 30 dias).
pub fn multa_possivel(world: &World, jogador: PlayerId) -> Option<Money> {
    let k = world.mercado.contratos.get(&jogador)?;
    let p = world.jogadores.get(jogador).ok()?;
    let recente = |d: Option<&Date>| d.is_some_and(|&d| world.data.days_since(d) < 30);
    let indisciplina = p.estado.suspensao > 0 || recente(world.mercado.ultimo_pedido.get(&jogador));
    if !indisciplina || recente(world.mercado.ultima_multa.get(&jogador)) {
        return None;
    }
    let teto = k
        .salario
        .0
        .saturating_mul(i64::from(regras(world).multa_teto_bps))
        / 10_000;
    (teto > 0).then_some(Money(teto))
}

fn invalido<T>(motivo: &'static str) -> Result<T, CoreError> {
    Err(CoreError::AcaoInvalida { motivo })
}

/// O atleta é do elenco do usuário?
fn do_usuario(world: &World, jogador: PlayerId) -> Result<ClubId, CoreError> {
    let clube = clube_usuario(world)?;
    if world.mercado.contratos.get(&jogador).map(|k| k.clube) != Some(clube) {
        return invalido("o atleta não é do seu elenco");
    }
    Ok(clube)
}

/// O comprador para a venda imediata: o clube da IA mais rico com vaga que
/// paga sem estourar o orçamento.
pub fn comprador_imediato(world: &World, jogador: PlayerId) -> Option<(ClubId, Money)> {
    let r = regras(world);
    let usuario = crate::gestao::clube_do_usuario(world);
    let valor = Money(valor_de_mercado(world, jogador).0.saturating_mul(8) / 10);
    world
        .gestao
        .financas
        .keys()
        .copied()
        .filter(|&c| Some(c) != usuario && !world.clubes_estrangeiros.contains(&c))
        .filter(|&c| {
            world
                .clubes
                .get(c)
                .is_ok_and(|k| k.profissionais.len() < usize::from(r.elenco_maximo))
        })
        .filter(|&c| super::ofertas::orcamento(world, c) >= valor)
        .max_by_key(|&c| (super::ofertas::orcamento(world, c), std::cmp::Reverse(c)))
        .map(|c| (c, valor))
}

fn termos_validos(t: &TermosJogador) -> Result<(), CoreError> {
    if t.salario.0 <= 0 || t.luvas.0 < 0 || !(1..=5).contains(&t.anos) {
        return invalido("termos fora da faixa");
    }
    Ok(())
}

/// Confere o pedido ao entrar na fila: um inválido travaria o dia.
pub fn validar(world: &World, pedido: &PedidoMercado) -> Result<(), CoreError> {
    let r = regras(world);
    if let Some((propor, termos)) = pedido.sem_termos() {
        termos_validos(&termos)?;
        validar(world, &propor)?;
        // as luvas saem do orçamento quando o atleta aceita, como na
        // `OferecerContrato`
        if termos.luvas > super::ofertas::orcamento(world, clube_usuario(world)?) {
            return invalido("luvas acima do orçamento");
        }
        return Ok(());
    }
    match pedido {
        PedidoMercado::Observar { jogador, .. } => {
            world.jogadores.get(*jogador)?;
            Ok(())
        }
        PedidoMercado::Propor {
            jogador,
            tipo,
            valor,
            parcelas,
            revenda_bps,
            bonus,
        } => {
            let clube = clube_usuario(world)?;
            if valor.0 < 0 || bonus.0 < 0 || !(1..=12).contains(parcelas) || *revenda_bps > 5_000 {
                return invalido("valores fora da faixa");
            }
            if negociando(&world.mercado, *jogador) {
                return invalido("já há negociação por este atleta");
            }
            let contrato = world.mercado.contratos.get(jogador);
            let pre = *tipo == TipoOferta::PreContrato;
            if pre {
                let limite = i32::from(r.pre_contrato_meses) * 365 / 12;
                if contrato.is_none_or(|k| k.dias_restantes(world.data) > limite) {
                    return invalido("pré-contrato só nos últimos 6 meses de contrato");
                }
            }
            if contrato.is_some_and(|k| k.emprestimo.is_some()) {
                return invalido("atleta emprestado: negocie com o dono ao fim");
            }
            if let TipoOferta::Troca { jogador: meu } = tipo {
                do_usuario(world, *meu)?;
            }
            if matches!(
                tipo,
                TipoOferta::Emprestimo { .. } | TipoOferta::Troca { .. }
            ) && contrato.is_none()
            {
                return invalido("atleta livre: proponha contrato direto");
            }
            validar_contratacao(world, clube, *jogador, pre)?;
            // a entrada e o bônus saem do orçamento hoje
            let entrada = valor.0 / i64::from(*parcelas) + bonus.0;
            if entrada > super::ofertas::orcamento(world, clube).0 {
                return invalido("acima do orçamento de reforços");
            }
            Ok(())
        }
        PedidoMercado::OferecerContrato { oferta, termos } => {
            termos_validos(termos)?;
            let o = world
                .mercado
                .ofertas
                .get(oferta)
                .ok_or(CoreError::AcaoInvalida {
                    motivo: "negociação encerrada",
                })?;
            if !matches!(
                o.etapa,
                Etapa::Pessoal | Etapa::ContrapropostaJogador { .. }
            ) {
                return invalido("a negociação não está com o atleta");
            }
            if termos.luvas.0 > super::ofertas::orcamento(world, o.comprador).0 {
                return invalido("luvas acima do orçamento");
            }
            Ok(())
        }
        PedidoMercado::Renovar { jogador, termos } => {
            termos_validos(termos)?;
            do_usuario(world, *jogador)?;
            if negociando(&world.mercado, *jogador) {
                return invalido("já há negociação por este atleta");
            }
            if super::renovacao_liberada_em(world, *jogador).is_some() {
                return invalido("o atleta recusou a renovação há menos de 30 dias");
            }
            Ok(())
        }
        PedidoMercado::Listar { jogador, .. } => do_usuario(world, *jogador).map(|_| ()),
        PedidoMercado::VenderAgora { jogador } => {
            let clube = do_usuario(world, *jogador)?;
            if !super::ofertas::janela_do_clube(world, clube, world.data) {
                return invalido("janela fechada");
            }
            if world.clubes.get(clube)?.profissionais.len() <= usize::from(r.elenco_minimo) {
                return invalido("elenco no mínimo");
            }
            comprador_imediato(world, *jogador)
                .map(|_| ())
                .ok_or(CoreError::AcaoInvalida {
                    motivo: "nenhum clube pode pagar agora",
                })
        }
        PedidoMercado::Desistir { oferta } => {
            if !world.mercado.ofertas.contains_key(oferta) {
                return invalido("negociação encerrada");
            }
            Ok(())
        }
        PedidoMercado::RenovacaoAutomatica { teto } => {
            clube_usuario(world)?;
            if teto.is_some_and(|t| t.0 <= 0) {
                return invalido("teto fora da faixa");
            }
            Ok(())
        }
        PedidoMercado::Multar { jogador, valor } => {
            do_usuario(world, *jogador)?;
            let teto = multa_possivel(world, *jogador).ok_or(CoreError::AcaoInvalida {
                motivo: "sem indisciplina para multar (ou já multado no mês)",
            })?;
            if valor.0 <= 0 || *valor > teto {
                return invalido("multa acima do teto do salário");
            }
            Ok(())
        }
        PedidoMercado::Aposentar { jogador, sucessor } => {
            let clube = do_usuario(world, *jogador)?;
            if world.jogadores.get(*jogador)?.idade_em(world.data) < IDADE_APOSENTAR {
                return invalido("o atleta ainda não tem idade para se aposentar");
            }
            if let Some(s) = sucessor {
                let c = world.clubes.get(clube)?;
                let no_elenco = c.profissionais.contains(s) || c.juniores.contains(s);
                if s == jogador || !no_elenco {
                    return invalido("o sucessor precisa ser do seu elenco");
                }
                if world.jogadores.get(*s)?.idade_em(world.data) > IDADE_SUCESSOR {
                    return invalido("o sucessor precisa ser jovem");
                }
            }
            Ok(())
        }
        PedidoMercado::Lance { leilao, valor } => {
            super::leilao::validar_lance(world, *leilao, clube_usuario(world)?, *valor)
        }
        PedidoMercado::Peneira { escolhidos } => {
            crate::living_world::peneira::validar(world, escolhidos)
        }
        // tratada antes do `match`, pela `Propor` que ela leva
        PedidoMercado::ProporComTermos { .. } => Ok(()),
        PedidoMercado::ExercerOpcao { jogador } => {
            let clube = do_usuario(world, *jogador)?;
            let opcao = world
                .mercado
                .contratos
                .get(jogador)
                .and_then(|k| k.emprestimo)
                .and_then(|e| e.opcao)
                .ok_or(CoreError::AcaoInvalida {
                    motivo: "sem opção de compra",
                })?;
            if opcao > super::ofertas::orcamento(world, clube) {
                return invalido("acima do orçamento de reforços");
            }
            Ok(())
        }
    }
}

fn dias(world: &World, n: u8) -> Date {
    world.data.add_days(i32::from(n)).unwrap_or(world.data)
}

/// Os comandos que cumprem o pedido; o que a regra recusar agora some.
pub fn comandos_do_pedido(world: &World, pedido: &PedidoMercado) -> Vec<Command> {
    if validar(world, pedido).is_err() {
        return Vec::new();
    }
    let r = regras(world);
    let c = |m| Command::Mercado(m);
    if let Some((propor, termos)) = pedido.sem_termos() {
        // a mesma oferta da `Propor`, com os termos já na etapa: direto ao
        // atleta (livre ou pré-contrato) ou ao clube, que os repassa
        let mut out = comandos_do_pedido(world, &propor);
        for cmd in &mut out {
            if let Command::Mercado(ComandoMercado::NovaOferta { oferta, item }) = cmd {
                oferta.etapa = match oferta.etapa {
                    Etapa::Clube { ate } => Etapa::ClubeComTermos { ate, termos },
                    _ => Etapa::Jogador {
                        ate: dias(world, r.dias_resposta_jogador),
                        termos,
                    },
                };
                *item = None;
            }
        }
        return out;
    }
    if let PedidoMercado::Peneira { escolhidos } = pedido {
        let mut out = crate::living_world::peneira::comandos(world, escolhidos);
        let item = world.mercado.itens.iter().find_map(|(&id, a)| {
            let pendente = world
                .inbox
                .get(id)
                .is_ok_and(|i| i.estado == crate::InboxStatus::Pendente);
            (*a == super::Assunto::Peneira && pendente).then_some(id)
        });
        if let Some(id) = item {
            out.push(Command::ResponderInbox {
                id,
                opcao: crate::InboxOptionId(0),
                negociacao: None,
            });
        }
        return out;
    }
    match *pedido {
        // a lista é uma só, a da gestão (story 8-4): só alterna se mudar
        PedidoMercado::Observar { jogador, sim } => {
            if world.gestao.observados.contains(&jogador) == sim {
                return Vec::new();
            }
            vec![Command::Gestao(
                crate::gestao::ComandoGestao::AlternarObservado { jogador },
            )]
        }
        PedidoMercado::Propor {
            jogador,
            tipo,
            valor,
            parcelas,
            revenda_bps,
            bonus,
        } => {
            let Ok(comprador) = clube_usuario(world) else {
                return Vec::new();
            };
            let vendedor = world.mercado.contratos.get(&jogador).map(|k| k.clube);
            // livre e pré-contrato: direto ao atleta
            let direto = vendedor.is_none() || tipo == TipoOferta::PreContrato;
            let (etapa, item) = if direto {
                (Etapa::Pessoal, Some(Fase::Pessoal))
            } else {
                (
                    Etapa::Clube {
                        ate: dias(world, r.dias_resposta_clube),
                    },
                    None,
                )
            };
            vec![c(ComandoMercado::NovaOferta {
                oferta: Box::new(Oferta {
                    jogador,
                    vendedor,
                    comprador,
                    tipo,
                    valor: if direto { Money::ZERO } else { valor },
                    parcelas,
                    revenda_bps,
                    bonus: if direto { Money::ZERO } else { bonus },
                    etapa,
                }),
                item,
            })]
        }
        PedidoMercado::OferecerContrato { oferta, termos } => {
            let Some(o) = world.mercado.ofertas.get(&oferta) else {
                return Vec::new();
            };
            let ate =
                if super::ofertas::empresario(o.jogador) == super::ofertas::Empresario::Apressado {
                    dias(world, 1)
                } else {
                    dias(world, r.dias_resposta_jogador)
                };
            vec![c(ComandoMercado::Avancar {
                oferta,
                etapa: Etapa::Jogador { ate, termos },
                valor: None,
                item: None,
            })]
        }
        PedidoMercado::Renovar { jogador, termos } => {
            let Ok(clube) = clube_usuario(world) else {
                return Vec::new();
            };
            vec![c(ComandoMercado::NovaOferta {
                oferta: Box::new(Oferta {
                    jogador,
                    vendedor: Some(clube),
                    comprador: clube,
                    tipo: TipoOferta::Compra,
                    valor: Money::ZERO,
                    parcelas: 1,
                    revenda_bps: 0,
                    bonus: Money::ZERO,
                    etapa: Etapa::Jogador {
                        ate: dias(world, r.dias_resposta_jogador),
                        termos,
                    },
                }),
                item: None,
            })]
        }
        PedidoMercado::Listar { jogador, listagem } => {
            vec![c(ComandoMercado::Listar { jogador, listagem })]
        }
        PedidoMercado::VenderAgora { jogador } => {
            let (Ok(de), Some((para, valor))) =
                (clube_usuario(world), comprador_imediato(world, jogador))
            else {
                return Vec::new();
            };
            let termos = super::ofertas::exigencia(world, jogador, para);
            let mut out = vec![c(ComandoMercado::Transferir(Box::new(Transferencia {
                jogador,
                de: Some(de),
                para,
                tipo: TipoOferta::Compra,
                valor,
                parcelas: 1,
                bonus: Money::ZERO,
                revenda_bps: 0,
                termos,
            })))];
            super::sistema::evento_transferencia(
                world,
                &mut out,
                jogador,
                Some(de),
                para,
                valor,
                TipoOferta::Compra,
            );
            out
        }
        PedidoMercado::Desistir { oferta } => vec![c(ComandoMercado::EncerrarOferta { oferta })],
        // tratadas antes do `match`
        PedidoMercado::ProporComTermos { .. } => Vec::new(),
        PedidoMercado::RenovacaoAutomatica { teto } => {
            vec![c(ComandoMercado::RenovacaoAutomatica(teto))]
        }
        PedidoMercado::Multar { jogador, valor } => {
            let mut out = vec![c(ComandoMercado::Multar { jogador, valor })];
            // a multa pesa no atleta, nos amigos e, se ele lidera, no grupo
            let Ok(clube) = clube_usuario(world) else {
                return out;
            };
            use super::satisfacao::{amigos, atual, lideres};
            let mut v = vec![(jogador, atual(world, jogador).saturating_sub(15))];
            let lider = lideres(world, clube).contains(&jogador);
            let grupo: Vec<PlayerId> = if lider {
                world
                    .clubes
                    .get(clube)
                    .map(|c| c.profissionais.clone())
                    .unwrap_or_default()
            } else {
                amigos(world, clube, jogador)
            };
            v.extend(
                grupo
                    .into_iter()
                    .filter(|&id| id != jogador)
                    .map(|id| (id, atual(world, id).saturating_sub(3))),
            );
            out.push(c(ComandoMercado::Satisfacao(v)));
            out
        }
        PedidoMercado::Aposentar { jogador, sucessor } => aposentar(world, jogador, sucessor),
        PedidoMercado::Peneira { .. } => Vec::new(),
        PedidoMercado::Lance { leilao, valor } => {
            let Ok(clube) = clube_usuario(world) else {
                return Vec::new();
            };
            vec![c(ComandoMercado::Lance {
                leilao,
                clube,
                valor,
            })]
        }
        PedidoMercado::ExercerOpcao { jogador } => {
            let Some((k, e)) = world
                .mercado
                .contratos
                .get(&jogador)
                .and_then(|k| Some((*k, k.emprestimo?)))
            else {
                return Vec::new();
            };
            let termos = TermosJogador {
                salario: k.salario,
                anos: 3,
                luvas: Money::ZERO,
            };
            let valor = e.opcao.unwrap_or(Money::ZERO);
            let mut out = vec![c(ComandoMercado::Transferir(Box::new(Transferencia {
                jogador,
                de: Some(e.dono),
                para: k.clube,
                tipo: TipoOferta::Compra,
                valor,
                parcelas: 1,
                bonus: Money::ZERO,
                revenda_bps: 0,
                termos,
            })))];
            super::sistema::evento_transferencia(
                world,
                &mut out,
                jogador,
                Some(e.dono),
                k.clube,
                valor,
                TipoOferta::Compra,
            );
            out
        }
    }
}

/// FR-62: o atleta para, o sucessor ganha moral e o bônus de evolução da
/// temporada (pontos de treino de todos os grupos), e o aposentado vira
/// técnico livre da IA.
fn aposentar(world: &World, jogador: PlayerId, sucessor: Option<PlayerId>) -> Vec<Command> {
    let mut out = vec![Command::AposentarJogador { jogador }];
    if let Some(s) = sucessor {
        out.push(Command::DeltaMoral {
            jogador: crate::Ref::Id(s),
            delta: MORAL_SUCESSOR,
        });
        let pontos = crate::gestao::treino::PONTOS_POR_EVOLUCAO;
        out.push(Command::Gestao(crate::gestao::ComandoGestao::Treinar {
            jogador: s,
            pontos: [pontos; 3],
        }));
    }
    let (Ok(p), Ok(r)) = (world.jogadores.get(jogador), world.regras_carreira()) else {
        return out;
    };
    let m = &p.atributos.mentais;
    // a leitura de jogo do atleta vira a Tática do técnico (1..=20)
    let tatica = ((u16::from(m.decisao) + u16::from(m.posicionamento)) / 10).clamp(1, 20) as u8;
    out.push(Command::Create {
        tmp: crate::TmpRef(TMP_EX_JOGADOR + jogador.0 % 1_000_000),
        entity: crate::NewEntity::Coach(crate::Coach {
            origem: None,
            nome: p.nome,
            pais: p.pais,
            tatica,
            controle: crate::Controle::Ia,
            ficha: None,
            reputacao: r.ia.reputacao_gerada_max,
            objetivo_selecao: None,
            fidelidade: 10_000,
            salario_mercado: Money::ZERO,
            ranking: Default::default(),
        }),
    });
    out
}

/// Os pedidos do mercado na fila do usuário (a tela mostra o efeito antes do
/// dia virar).
pub fn na_fila(world: &World) -> impl Iterator<Item = &PedidoMercado> {
    world.comandos_do_usuario.iter().filter_map(|c| match c {
        crate::UserCommand::Mercado(p) => Some(p),
        _ => None,
    })
}

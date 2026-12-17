//! A etapa `Market` do dia: contratos, respostas e a IA do mercado.

use super::ofertas::{
    Etapa, Oferta, TipoOferta, data_da_mudanca, exigencia, orcamento, pedido_do_clube,
    resposta_do_jogador, valor_de_mercado,
};
use super::{
    Assunto, Aviso, ComandoMercado, EventoMercado, Fase, Transferencia, contrato_inicial, regras,
};
use crate::gestao::{clube_do_usuario, financas};
use crate::{
    ClubId, Command, Date, EventPriority, GameEventKind, Money, PlayerId, Stage, System, SystemTag,
    World, par_map_sorted,
};

/// O mercado do dia. A seed vem de fora do [`World`].
pub struct MercadoDia {
    pub seed: u64,
}

impl System for MercadoDia {
    fn stage(&self) -> Stage {
        Stage::Market
    }

    fn tag(&self) -> SystemTag {
        SystemTag::Mercado
    }

    fn run(&self, world: &World) -> Vec<Command> {
        // Os passos só leem o mundo e só dão `push` na própria saída; os
        // sorteios usam `SeedTree::stream`, sem estado. Rodam em paralelo e as
        // saídas são concatenadas na ordem da lista: o resultado é o mesmo da
        // execução em série (mesmos comandos, mesma ordem, mesmo `local_idx`).
        par_map_sorted(&PASSOS, |passo| {
            let mut out = Vec::new();
            passo(world, self.seed, &mut out);
            out
        })
        .concat()
    }
}

/// Um passo do mercado do dia: lê o mundo e acrescenta comandos.
type Passo = fn(&World, u64, &mut Vec<Command>);

/// Os passos do dia, na ordem em que as saídas entram no lote.
const PASSOS: [Passo; 13] = [
    |w, _, o| sem_contrato(w, o),
    |w, _, o| vencimentos(w, o),
    |w, _, o| alertas(w, o),
    |w, _, o| itens_resolvidos(w, o),
    |w, _, o| ofertas(w, o),
    super::leilao::dia,
    crate::living_world::peneira::dia,
    super::ia::dia,
    |w, _, o| super::satisfacao::estrelas(w, o),
    |w, _, o| super::satisfacao::semana(w, o),
    |w, _, o| super::satisfacao::promessas(w, o),
    |w, _, o| renovacao_automatica(w, o),
    |w, _, o| dinheiro(w, o),
];

pub(crate) fn cmd(c: ComandoMercado) -> Command {
    Command::Mercado(c)
}

pub(crate) fn evento(out: &mut Vec<Command>, priority: EventPriority, e: EventoMercado) {
    out.push(Command::Emit {
        priority,
        kind: GameEventKind::Mercado(e),
    });
}

/// Quem chegou ao clube sem contrato (regen, júnior gerado) ganha o padrão.
fn sem_contrato(world: &World, out: &mut Vec<Command>) {
    let mut novos = Vec::new();
    for (clube, c) in world.clubes.iter() {
        if c.selecao.is_some() {
            continue;
        }
        let elenco = c
            .profissionais
            .iter()
            .map(|&j| (j, false))
            .chain(c.juniores.iter().map(|&j| (j, true)));
        for (j, junior) in elenco {
            if world
                .mercado
                .contratos
                .get(&j)
                .is_none_or(|k| k.clube != clube)
                && let Some(k) = contrato_inicial(world, clube, j, junior)
            {
                novos.push((j, k));
            }
        }
    }
    if !novos.is_empty() {
        out.push(cmd(ComandoMercado::Contratos(novos)));
    }
}

/// A força média do elenco profissional (`0..=100`).
pub(crate) fn forca_media(world: &World, clube: ClubId) -> u8 {
    let Ok(c) = world.clubes.get(clube) else {
        return 0;
    };
    let forcas: Vec<u32> = c
        .profissionais
        .iter()
        .filter_map(|&id| world.jogadores.get(id).ok())
        .map(|p| u32::from(financas::forca(world, p)))
        .collect();
    let n = u32::try_from(forcas.len()).unwrap_or(u32::MAX).max(1);
    (forcas.iter().sum::<u32>() / n) as u8
}

/// Contratos que acabam hoje: a IA renova quem ainda rende ou segura o
/// elenco mínimo; o resto (e todo o elenco do usuário) sai livre.
fn vencimentos(world: &World, out: &mut Vec<Command>) {
    let r = regras(world);
    let usuario = clube_do_usuario(world);
    let hoje = world.data;
    let mut renovados = Vec::new();
    let mut saidas: std::collections::BTreeMap<ClubId, usize> = Default::default();
    for (&jogador, k) in &world.mercado.contratos {
        if k.fim > hoje {
            continue;
        }
        let Ok(p) = world.jogadores.get(jogador) else {
            continue;
        };
        let Ok(c) = world.clubes.get(k.clube) else {
            continue;
        };
        // o empréstimo acabou: volta ao dono, se o contrato com ele segue
        if let Some(e) = k.emprestimo {
            let anos = e.fim_dono.year() - hoje.year() - i32::from(hoje.month() >= 7);
            if e.fim_dono > hoje && anos >= 1 && world.clubes.get(e.dono).is_ok() {
                let termos = super::TermosJogador {
                    salario: e.salario_dono,
                    anos: anos.clamp(1, 10) as u8,
                    luvas: Money::ZERO,
                };
                out.push(cmd(ComandoMercado::Transferir(Box::new(Transferencia {
                    jogador,
                    de: Some(k.clube),
                    para: e.dono,
                    tipo: TipoOferta::Compra,
                    valor: Money::ZERO,
                    parcelas: 1,
                    bonus: Money::ZERO,
                    revenda_bps: 0,
                    termos,
                }))));
                evento(
                    out,
                    EventPriority::Feed,
                    EventoMercado::Transferencia {
                        clube: e.dono,
                        jogador,
                        de: Some(k.clube),
                        valor: Money::ZERO,
                        emprestimo: true,
                    },
                );
                continue;
            }
        }
        let forca = financas::forca(world, p);
        let idade = p.idade_em(hoje);
        let ia = Some(k.clube) != usuario;
        let saem = saidas.get(&k.clube).copied().unwrap_or(0);
        let elenco = c.profissionais.len().saturating_sub(saem);
        let rende =
            forca.saturating_add(8) >= forca_media(world, k.clube) && idade < r.idade_veterano;
        // quem rende fica, se a folha cabe na receita; senão só para ter time
        let cabe = || {
            financas::folha(world, &financas::regras(world), k.clube)
                <= financas::teto_folha(world, k.clube)
        };
        if ia && ((rende && cabe()) || elenco <= usize::from(r.elenco_minimo)) && !p.aposentado {
            let anos = if idade >= 31 {
                1
            } else {
                1 + (jogador.0 % 3) as i32
            };
            let Ok(fim) = Date::new(hoje.year() + anos, 1, 1) else {
                continue;
            };
            // item 29 (16/12/2026): a IA renova pelo salário de mercado (a
            // força de hoje). Manter o antigo quando era maior travava a folha
            // no pico do atleta que envelhece e cai de divisão: a folha só
            // subia e a receita não acompanhava
            let salario = super::salario_de_mercado(world, p);
            renovados.push((jogador, super::novo_contrato(world, k.clube, salario, fim)));
            let prioridade = if forca >= r.estrela_forca {
                EventPriority::Feed
            } else {
                EventPriority::Silencioso
            };
            evento(
                out,
                prioridade,
                EventoMercado::Renovado {
                    clube: k.clube,
                    jogador,
                    anos: anos as u8,
                },
            );
            continue;
        }
        *saidas.entry(k.clube).or_default() += 1;
        out.push(cmd(ComandoMercado::Liberar { jogador }));
        evento(
            out,
            EventPriority::Feed,
            EventoMercado::Liberado {
                clube: k.clube,
                jogador,
            },
        );
    }
    if !renovados.is_empty() {
        out.push(cmd(ComandoMercado::Contratos(renovados)));
    }
}

/// FR-56: com a renovação automática ligada, quem do elenco do usuário chega
/// ao último alerta (6 meses) pedindo até o teto renova pelo que pede.
fn renovacao_automatica(world: &World, out: &mut Vec<Command>) {
    let (Some(clube), Some(teto)) = (clube_do_usuario(world), world.mercado.renovacao_automatica)
    else {
        return;
    };
    let r = regras(world);
    let limite = i32::from(r.alertas_meses[1]) * 365 / 12;
    for (&jogador, k) in &world.mercado.contratos {
        if k.clube != clube
            || k.emprestimo.is_some()
            || k.dias_restantes(world.data) > limite
            || super::ofertas::negociando(&world.mercado, jogador)
        {
            continue;
        }
        let termos = exigencia(world, jogador, clube);
        if termos.salario > teto || termos.luvas > super::ofertas::orcamento(world, clube) {
            continue;
        }
        out.push(cmd(ComandoMercado::Transferir(Box::new(Transferencia {
            jogador,
            de: Some(clube),
            para: clube,
            tipo: TipoOferta::Compra,
            valor: Money::ZERO,
            parcelas: 1,
            bonus: Money::ZERO,
            revenda_bps: 0,
            termos,
        }))));
        evento(
            out,
            EventPriority::Feed,
            EventoMercado::Renovado {
                clube,
                jogador,
                anos: termos.anos,
            },
        );
    }
}

/// Story 11.1: contratos do elenco do usuário a 12 e 6 meses do fim.
fn alertas(world: &World, out: &mut Vec<Command>) {
    let Some(clube) = clube_do_usuario(world) else {
        return;
    };
    let r = regras(world);
    for (&jogador, k) in &world.mercado.contratos {
        if k.clube != clube {
            continue;
        }
        let dias = k.fim.days_since(world.data);
        for meses in r.alertas_meses {
            if dias == i32::from(meses) * 365 / 12 {
                evento(
                    out,
                    EventPriority::Feed,
                    EventoMercado::ContratoVencendo {
                        clube,
                        jogador,
                        meses,
                    },
                );
                out.push(cmd(ComandoMercado::AbrirItem {
                    assunto: Assunto::Alerta { jogador, meses },
                    opcoes: 1,
                    padrao: 0,
                    urgente: false,
                }));
            }
        }
    }
}

/// O evento de uma transferência e, se for a maior da história, o do recorde.
pub(crate) fn evento_transferencia(
    world: &World,
    out: &mut Vec<Command>,
    jogador: PlayerId,
    de: Option<ClubId>,
    para: ClubId,
    valor: Money,
    tipo: TipoOferta,
) {
    if de == Some(para) {
        return;
    }
    evento(
        out,
        EventPriority::Feed,
        EventoMercado::Transferencia {
            clube: para,
            jogador,
            de,
            valor,
            emprestimo: matches!(tipo, TipoOferta::Emprestimo { .. }),
        },
    );
    let recorde = world.recordes.maior_transferencia;
    if de.is_some() && valor.0 > 0 && recorde.is_none_or(|r| valor > r.valor) {
        evento(
            out,
            EventPriority::Feed,
            EventoMercado::RecordeTransferencia {
                clube: para,
                jogador,
                valor,
            },
        );
    }
}

fn aviso(out: &mut Vec<Command>, jogador: PlayerId, clube: ClubId, aviso: Aviso) {
    out.push(cmd(ComandoMercado::AbrirItem {
        assunto: Assunto::Aviso {
            jogador,
            clube,
            aviso,
        },
        opcoes: 1,
        padrao: 0,
        urgente: false,
    }));
}

fn avancar(
    out: &mut Vec<Command>,
    oferta: u32,
    etapa: Etapa,
    valor: Option<Money>,
    item: Option<Fase>,
) {
    out.push(cmd(ComandoMercado::Avancar {
        oferta,
        etapa,
        valor,
        item,
    }));
}

fn encerrar(out: &mut Vec<Command>, oferta: u32) {
    out.push(cmd(ComandoMercado::EncerrarOferta { oferta }));
}

/// O outro clube do negócio, do ponto de vista do usuário.
fn outro(o: &Oferta, usuario: Option<ClubId>) -> ClubId {
    if Some(o.comprador) == usuario {
        o.vendedor.unwrap_or(o.comprador)
    } else {
        o.comprador
    }
}

/// O que o clube da IA acha da proposta do usuário: aceita (`None`),
/// contrapropõe o pedido ou recusa (`Some(None)`).
fn resposta_do_clube(world: &World, o: &Oferta) -> Option<Option<Money>> {
    let r = regras(world);
    let vendedor = o.vendedor?;
    let pedido = pedido_do_clube(world, o.jogador);
    let troca = match o.tipo {
        TipoOferta::Troca { jogador } => valor_de_mercado(world, jogador),
        _ => Money::ZERO,
    };
    let total = o.valor.0 + o.bonus.0 + troca.0;
    let multa = world
        .mercado
        .contratos
        .get(&o.jogador)
        .map_or(i64::MAX, |k| k.multa.0);
    let curto = world
        .clubes
        .get(vendedor)
        .is_ok_and(|c| c.profissionais.len() <= usize::from(r.elenco_minimo));
    if total >= multa {
        return None;
    }
    if curto {
        return Some(None);
    }
    if let TipoOferta::Emprestimo { .. } = o.tipo {
        // empresta quem não é titular do elenco
        let p = world.jogadores.get(o.jogador).ok()?;
        let reserva = crate::gestao::financas::forca(world, p) < forca_media(world, vendedor)
            || world.mercado.listados.contains_key(&o.jogador);
        return if reserva { None } else { Some(None) };
    }
    if total >= pedido.0 {
        None
    } else if total.saturating_mul(100) >= pedido.0.saturating_mul(70) {
        Some(Some(Money(pedido.0 - troca.0 - o.bonus.0).max(o.valor)))
    } else {
        Some(None)
    }
}

/// Stories 11.3 e 11.4: as etapas que vencem hoje.
fn ofertas(world: &World, out: &mut Vec<Command>) {
    let r = regras(world);
    let hoje = world.data;
    let usuario = clube_do_usuario(world);
    for (&id, o) in &world.mercado.ofertas {
        let renovacao = o.vendedor == Some(o.comprador);
        let atual = world.mercado.contratos.get(&o.jogador).map(|k| k.clube);
        // o atleta mudou de clube no meio da conversa
        if atual != o.vendedor && !matches!(o.etapa, Etapa::Fechada { .. }) {
            encerrar(out, id);
            aviso(out, o.jogador, outro(o, usuario), Aviso::Cancelada);
            continue;
        }
        match o.etapa {
            Etapa::Clube { ate } | Etapa::ClubeComTermos { ate, .. } if ate <= hoje => {
                match resposta_do_clube(world, o) {
                    None => match o.etapa {
                        // G11: o contrato já foi proposto junto, vai ao atleta
                        Etapa::ClubeComTermos { termos, .. } => {
                            let ate = hoje
                                .add_days(i32::from(r.dias_resposta_jogador))
                                .unwrap_or(hoje);
                            avancar(out, id, Etapa::Jogador { ate, termos }, None, None);
                        }
                        _ => avancar(out, id, Etapa::Pessoal, None, Some(Fase::Pessoal)),
                    },
                    Some(Some(valor)) => {
                        // G11: os termos do atleta ficam na contraproposta
                        let etapa = match o.etapa {
                            Etapa::ClubeComTermos { termos, .. } => {
                                Etapa::ContrapropostaClubeComTermos { valor, termos }
                            }
                            _ => Etapa::ContrapropostaClube { valor },
                        };
                        avancar(out, id, etapa, None, Some(Fase::ContrapropostaClube));
                    }
                    Some(None) => {
                        encerrar(out, id);
                        aviso(out, o.jogador, outro(o, usuario), Aviso::RecusaClube);
                        if let Some(v) = o.vendedor {
                            evento(
                                out,
                                EventPriority::Feed,
                                EventoMercado::PropostaRecusada {
                                    clube: v,
                                    jogador: o.jogador,
                                    valor: o.valor,
                                },
                            );
                        }
                    }
                }
            }
            Etapa::ContrapropostaUsuario { valor, ate } if ate <= hoje => {
                let teto = valor_de_mercado(world, o.jogador).0.saturating_mul(13) / 10;
                if valor.0 <= teto && valor <= orcamento(world, o.comprador) {
                    let termos = exigencia(world, o.jogador, o.comprador);
                    let em = data_da_mudanca(world, o);
                    avancar(out, id, Etapa::Fechada { em, termos }, Some(valor), None);
                } else {
                    encerrar(out, id);
                    aviso(out, o.jogador, o.comprador, Aviso::Desistencia);
                }
            }
            Etapa::Jogador { ate, termos } if ate <= hoje => {
                let pedido = exigencia(world, o.jogador, o.comprador);
                match resposta_do_jogador(pedido, termos, o.jogador) {
                    Some(true) => {
                        let em = if renovacao {
                            hoje
                        } else {
                            data_da_mudanca(world, o)
                        };
                        avancar(out, id, Etapa::Fechada { em, termos }, None, None);
                    }
                    Some(false) => avancar(
                        out,
                        id,
                        Etapa::ContrapropostaJogador { termos: pedido },
                        None,
                        Some(Fase::ContrapropostaJogador),
                    ),
                    None => {
                        encerrar(out, id);
                        aviso(out, o.jogador, outro(o, usuario), Aviso::RecusaJogador);
                        if renovacao {
                            out.push(cmd(ComandoMercado::RenovacaoRecusada {
                                jogador: o.jogador,
                            }));
                        }
                    }
                }
            }
            Etapa::Fechada { em, termos } if em <= hoje => {
                encerrar(out, id);
                let ok = renovacao
                    || o.vendedor.is_none_or(|_| atual == o.vendedor)
                        && world
                            .clubes
                            .get(o.comprador)
                            .is_ok_and(|c| c.profissionais.len() < usize::from(r.teto_inscritos));
                if !ok {
                    aviso(out, o.jogador, outro(o, usuario), Aviso::Cancelada);
                    continue;
                }
                out.push(cmd(ComandoMercado::Transferir(Box::new(Transferencia {
                    jogador: o.jogador,
                    de: o.vendedor,
                    para: o.comprador,
                    tipo: o.tipo,
                    valor: o.valor,
                    parcelas: o.parcelas,
                    bonus: o.bonus,
                    revenda_bps: o.revenda_bps,
                    termos,
                }))));
                aviso(out, o.jogador, outro(o, usuario), Aviso::Concluida);
                if renovacao {
                    evento(
                        out,
                        EventPriority::Feed,
                        EventoMercado::Renovado {
                            clube: o.comprador,
                            jogador: o.jogador,
                            anos: termos.anos,
                        },
                    );
                } else {
                    evento_transferencia(
                        world,
                        out,
                        o.jogador,
                        o.vendedor,
                        o.comprador,
                        o.valor,
                        o.tipo,
                    );
                }
            }
            _ => {}
        }
    }
}

/// Os itens do mercado já respondidos ou vencidos: cada assunto age e o item
/// sai do mapa. O item de uma etapa que já passou é arquivado.
fn itens_resolvidos(world: &World, out: &mut Vec<Command>) {
    let hoje = world.data;
    let r = regras(world);
    for (&item, &assunto) in &world.mercado.itens {
        let Ok(i) = world.inbox.get(item) else {
            out.push(cmd(ComandoMercado::FecharItem {
                item,
                arquivar: false,
            }));
            continue;
        };
        let pendente = i.estado == crate::InboxStatus::Pendente;
        let opcao = match i.estado {
            crate::InboxStatus::Pendente => None,
            crate::InboxStatus::Respondido(o) | crate::InboxStatus::Expirado(o) => Some(o.0),
        };
        if let (Assunto::Pedido { jogador, pedido }, Some(o)) = (assunto, opcao) {
            out.push(cmd(ComandoMercado::FecharItem {
                item,
                arquivar: false,
            }));
            super::satisfacao::responder(world, jogador, pedido, o, out);
            continue;
        }
        if let (Assunto::Peneira, Some(o)) = (assunto, opcao) {
            out.push(cmd(ComandoMercado::FecharItem {
                item,
                arquivar: false,
            }));
            // decidida antes pela escolha do usuário: só fecha o item
            if let Some(p) = &world.mercado.peneira {
                use crate::living_world::peneira as pn;
                let escolha = if o == 0 {
                    pn::escolha_padrao(world, p)
                } else {
                    Vec::new()
                };
                out.extend(pn::comandos(world, &escolha));
            }
            continue;
        }
        let Assunto::Oferta { oferta, fase } = assunto else {
            if !pendente {
                out.push(cmd(ComandoMercado::FecharItem {
                    item,
                    arquivar: false,
                }));
            }
            continue;
        };
        let o = world.mercado.ofertas.get(&oferta);
        let vigente = o.is_some_and(|o| {
            matches!(
                (fase, o.etapa),
                (
                    Fase::ContrapropostaClube,
                    Etapa::ContrapropostaClube { .. } | Etapa::ContrapropostaClubeComTermos { .. }
                ) | (Fase::Recebida, Etapa::Recebida)
                    | (Fase::Pessoal, Etapa::Pessoal)
                    | (
                        Fase::ContrapropostaJogador,
                        Etapa::ContrapropostaJogador { .. }
                    )
            )
        });
        let (Some(o), true, Some(opcao)) = (o, vigente, opcao) else {
            if !vigente {
                out.push(cmd(ComandoMercado::FecharItem {
                    item,
                    arquivar: pendente,
                }));
            }
            continue;
        };
        out.push(cmd(ComandoMercado::FecharItem {
            item,
            arquivar: false,
        }));
        let ate = |n: u8| hoje.add_days(i32::from(n)).unwrap_or(hoje);
        match (fase, o.etapa, opcao) {
            (
                Fase::ContrapropostaClube,
                Etapa::ContrapropostaClubeComTermos { valor, termos },
                0,
            ) => {
                let etapa = Etapa::Jogador {
                    ate: ate(r.dias_resposta_jogador),
                    termos,
                };
                avancar(out, oferta, etapa, Some(valor), None);
            }
            (Fase::ContrapropostaClube, Etapa::ContrapropostaClube { valor }, 0) => {
                avancar(
                    out,
                    oferta,
                    Etapa::Pessoal,
                    Some(valor),
                    Some(Fase::Pessoal),
                );
            }
            (Fase::Recebida, _, 0) => {
                let termos = exigencia(world, o.jogador, o.comprador);
                let em = data_da_mudanca(world, o);
                avancar(out, oferta, Etapa::Fechada { em, termos }, None, None);
            }
            (Fase::Recebida, _, 2) => {
                let valor = Money(o.valor.0.saturating_mul(125) / 100);
                let etapa = Etapa::ContrapropostaUsuario {
                    valor,
                    ate: ate(r.dias_resposta_clube),
                };
                avancar(out, oferta, etapa, None, None);
            }
            (Fase::Pessoal, _, 0) => {
                let termos = exigencia(world, o.jogador, o.comprador);
                let etapa = Etapa::Jogador {
                    ate: ate(r.dias_resposta_jogador),
                    termos,
                };
                avancar(out, oferta, etapa, None, None);
            }
            (Fase::ContrapropostaJogador, Etapa::ContrapropostaJogador { termos }, 0) => {
                let em = if o.vendedor == Some(o.comprador) {
                    hoje
                } else {
                    data_da_mudanca(world, o)
                };
                avancar(out, oferta, Etapa::Fechada { em, termos }, None, None);
            }
            _ => encerrar(out, oferta),
        }
    }
}

/// O dinheiro do mercado no dia: parcelas no dia 1, bônus por jogo e a volta
/// dos emprestados no fim do empréstimo.
fn dinheiro(world: &World, out: &mut Vec<Command>) {
    if world.data.day() == 1 && !world.mercado.parcelas.is_empty() {
        out.push(cmd(ComandoMercado::PagarParcelas));
    }
    let mut bonus: std::collections::BTreeMap<ClubId, i64> = Default::default();
    for (_, f) in world.partidas.iter() {
        if f.data != world.data || f.resultado.is_none() {
            continue;
        }
        for n in &f.notas {
            if let Some(k) = world.mercado.contratos.get(&n.player_id) {
                *bonus.entry(k.clube).or_default() += k.bonus_jogo.0;
            }
        }
    }
    for (clube, v) in bonus {
        if v > 0 {
            out.push(cmd(ComandoMercado::Bonus {
                clube,
                valor: Money(v),
            }));
        }
    }
}

// o teste compara 1 e 8 threads: só existe com a feature `parallel`
#[cfg(all(test, feature = "parallel"))]
mod tests {
    use super::*;
    use crate::apply;

    /// O `run` antes da Fase 4 (passos em série), guardado como referência.
    fn run_em_serie(world: &World, seed: u64) -> Vec<Command> {
        let mut out = Vec::new();
        sem_contrato(world, &mut out);
        vencimentos(world, &mut out);
        alertas(world, &mut out);
        itens_resolvidos(world, &mut out);
        ofertas(world, &mut out);
        super::super::leilao::dia(world, seed, &mut out);
        crate::living_world::peneira::dia(world, seed, &mut out);
        super::super::ia::dia(world, seed, &mut out);
        super::super::satisfacao::estrelas(world, &mut out);
        super::super::satisfacao::semana(world, &mut out);
        super::super::satisfacao::promessas(world, &mut out);
        renovacao_automatica(world, &mut out);
        dinheiro(world, &mut out);
        out
    }

    /// Fase 4, item 3: os passos em paralelo dão os mesmos comandos, na mesma
    /// ordem, que a execução em série, dia a dia, com 1 ou 8 threads.
    /// Entre um dia e outro só o mercado altera o mundo.
    #[test]
    fn parallel_steps_match_the_serial_run() -> Result<(), Box<dyn std::error::Error>> {
        let mut w = crate::match_sim::tests::world()?;
        w.gestao.financas = crate::gestao::financas::caixas_iniciais(&w);
        w.ids.player = w
            .jogadores
            .iter()
            .map(|(id, _)| id.0 + 1)
            .max()
            .unwrap_or(0);
        let um = rayon::ThreadPoolBuilder::new().num_threads(1).build()?;
        let oito = rayon::ThreadPoolBuilder::new().num_threads(8).build()?;
        let mut comandos = 0;
        for _ in 0..40 {
            let sistema = MercadoDia { seed: 7 };
            let antigo = run_em_serie(&w, 7);
            assert_eq!(um.install(|| sistema.run(&w)), antigo);
            assert_eq!(oito.install(|| sistema.run(&w)), antigo);
            comandos += antigo.len();
            // só o mercado avança o mundo: basta para mudar contratos e caixas
            for c in antigo {
                apply(&mut w, c)?;
            }
            w.data = w.data.add_days(1)?;
        }
        // o mercado fez algo de fato no período
        assert!(comandos > 0);
        Ok(())
    }
}

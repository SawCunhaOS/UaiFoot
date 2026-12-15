//! A etapa `Market` do dia: contratos, respostas e a IA do mercado.

use super::{Assunto, ComandoMercado, EventoMercado, contrato_inicial, regras};
use crate::gestao::{clube_do_usuario, financas};
use crate::{ClubId, Command, Date, EventPriority, GameEventKind, Stage, System, SystemTag, World};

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
        let mut out = Vec::new();
        sem_contrato(world, &mut out);
        vencimentos(world, &mut out);
        alertas(world, &mut out);
        itens_resolvidos(world, &mut out);
        out
    }
}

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
        let forca = financas::forca(world, p);
        let idade = p.idade_em(hoje);
        let ia = Some(k.clube) != usuario;
        let saem = saidas.get(&k.clube).copied().unwrap_or(0);
        let elenco = c.profissionais.len().saturating_sub(saem);
        let rende =
            forca.saturating_add(8) >= forca_media(world, k.clube) && idade < r.idade_veterano;
        if ia && (rende || elenco <= usize::from(r.elenco_minimo)) && !p.aposentado {
            let anos = if idade >= 31 {
                1
            } else {
                1 + (jogador.0 % 3) as i32
            };
            let Ok(fim) = Date::new(hoje.year() + anos, 1, 1) else {
                continue;
            };
            let salario = super::salario_de_mercado(world, p).max(k.salario);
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

/// Os itens do mercado já respondidos ou vencidos: cada assunto age e o item
/// sai do mapa.
fn itens_resolvidos(world: &World, out: &mut Vec<Command>) {
    for (&item, assunto) in &world.mercado.itens {
        let Ok(i) = world.inbox.get(item) else {
            out.push(cmd(ComandoMercado::FecharItem { item }));
            continue;
        };
        let opcao = match i.estado {
            crate::InboxStatus::Pendente => continue,
            crate::InboxStatus::Respondido(o) | crate::InboxStatus::Expirado(o) => o,
        };
        match assunto {
            Assunto::Alerta { .. } => {}
        }
        let _ = opcao;
        out.push(cmd(ComandoMercado::FecharItem { item }));
    }
}

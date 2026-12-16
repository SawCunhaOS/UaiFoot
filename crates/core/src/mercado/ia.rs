//! Stories 11.7 e 11.8: a IA do mercado e os rumores.
//!
//! Cada clube da IA decide em paralelo, lendo o mesmo `&World`; as intenções
//! são resolvidas em sequência pelo ID do comprador (o primeiro leva o alvo).

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::ofertas::{
    Etapa, JanelasDoDia, Oferta, TipoOferta, exigencia, orcamento, pedido_do_clube, transfer_ban,
};
use super::sistema::{cmd, evento, forca_media};
use super::{ComandoMercado, EventoMercado, regras};
use crate::gestao::{clube_do_usuario, financas};
use crate::{
    ClubId, Command, Date, EventPriority, Money, PlayerId, Sampling, SeedTree, Setor, SystemTag,
    World, par_map_sorted,
};

const PROPOSITO_IA: u32 = 1;
const PROPOSITO_RUMOR: u32 = 2;
/// O livre que a IA aceita fica até tantos pontos abaixo da força média do
/// elenco (calibrado no `financas_vinte_temporadas`).
const LIVRE_ABAIXO: u8 = 5;

/// Uma negociação da IA que vazou antes (story 11.8).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Rumor {
    pub jogador: PlayerId,
    pub interessado: ClubId,
    pub valor: Money,
    /// O dia em que se confirma ou cai.
    pub ate: Date,
    pub verdadeiro: bool,
    /// Empréstimo, não compra.
    pub emprestimo: bool,
}

/// O que um clube da IA quer hoje.
#[derive(Clone, Copy, Debug)]
struct Intencao {
    comprador: ClubId,
    jogador: PlayerId,
    vendedor: Option<ClubId>,
    valor: Money,
    /// Sem verba para comprar um jovem: leva por empréstimo, pela taxa.
    emprestimo: bool,
}

/// Um atleta no mercado, lido uma vez por dia.
struct Alvo {
    id: PlayerId,
    setor: Setor,
    forca: u8,
    idade: u8,
    clube: Option<ClubId>,
    valor: Money,
}

/// Os atletas que a IA pode buscar: os de clube nacional e os livres.
fn alvos(world: &World, janela: bool) -> Vec<Alvo> {
    let estrangeiros = &world.clubes_estrangeiros;
    let com_clube = world
        .mercado
        .contratos
        .iter()
        .filter(|_| janela)
        .filter(|(_, k)| !estrangeiros.contains(&k.clube) && k.emprestimo.is_none())
        .map(|(&id, k)| (id, Some(k.clube)));
    let livres = world.mercado.livres.iter().map(|&id| (id, None));
    let todos: Vec<(PlayerId, Option<ClubId>)> = com_clube.chain(livres).collect();
    // o valor de cada atleta em paralelo (AD-10), na ordem de entrada
    par_map_sorted(&todos, |&(id, clube)| {
        let p = world.jogadores.get(id).ok()?;
        if p.aposentado || super::ofertas::junior(world, id) {
            return None;
        }
        Some(Alvo {
            id,
            setor: p.setor()?,
            forca: financas::forca(world, p),
            idade: p.idade_em(world.data),
            clube,
            valor: clube.map_or(Money::ZERO, |_| pedido_do_clube(world, id)),
        })
    })
    .into_iter()
    .flatten()
    .collect()
}

/// Quantos de cada setor o elenco quer: 3 goleiros, 8 defensores, 8 meias e 6
/// atacantes.
const IDEAL: [(Setor, usize); 4] = [
    (Setor::Goleiro, 3),
    (Setor::Defesa, 8),
    (Setor::Meio, 8),
    (Setor::Ataque, 6),
];

/// O setor mais carente do clube, se algum está abaixo do ideal.
fn carencia(world: &World, clube: ClubId) -> Option<Setor> {
    let c = world.clubes.get(clube).ok()?;
    IDEAL
        .iter()
        .map(|&(s, ideal)| {
            let n = c
                .profissionais
                .iter()
                .filter(|&&id| world.jogadores.get(id).is_ok_and(|p| p.setor() == Some(s)))
                .count();
            (ideal.saturating_sub(n), s)
        })
        .filter(|&(falta, _)| falta > 0)
        .max_by_key(|&(falta, s)| (falta, std::cmp::Reverse(s as u8)))
        .map(|(_, s)| s)
}

fn clubes_da_ia(world: &World) -> Vec<ClubId> {
    let usuario = clube_do_usuario(world);
    world
        .gestao
        .financas
        .keys()
        .copied()
        .filter(|&c| Some(c) != usuario && !world.clubes_estrangeiros.contains(&c))
        .collect()
}

/// A intenção do clube hoje: o melhor alvo do setor carente na faixa de força
/// do elenco que cabe no orçamento e na folha (o livre não custa
/// transferência e tem a faixa logo abaixo da compra).
fn intencao(world: &World, seed: u64, clube: ClubId, alvos: &[Alvo]) -> Option<Intencao> {
    let r = regras(world);
    let c = world.clubes.get(clube).ok()?;
    let curto = c.profissionais.len() < usize::from(r.elenco_minimo);
    let mut rng = SeedTree::stream(
        seed,
        SystemTag::Mercado,
        PROPOSITO_IA,
        world.data,
        clube.0,
        None,
    );
    let quer = rng.chance_bps(r.chance_ia_bps).ok()?;
    if !(quer || curto) || c.profissionais.len() >= usize::from(r.elenco_maximo) {
        return None;
    }
    let setor = carencia(world, clube).or_else(|| {
        let i = rng.below(4).ok()?;
        IDEAL.get(i as usize).map(|&(s, _)| s)
    })?;
    let media = forca_media(world, clube);
    let verba = if transfer_ban(world, clube) {
        Money::ZERO
    } else {
        orcamento(world, clube)
    };
    // de vez em quando a IA sonda um atleta do usuário no lugar de outro alvo
    let usuario = clube_do_usuario(world);
    let abaixo = c.profissionais.len() < usize::from(r.elenco_ideal);
    let sonda = usuario.is_some() && rng.chance_bps(r.chance_sondagem_usuario_bps).ok()?;
    let idade_livre = r.idade_veterano.saturating_add(2);
    let mut candidatos: Vec<&Alvo> = alvos
        .iter()
        .filter(|a| a.setor == setor && a.clube != Some(clube))
        // o livre veterano assina por um ano e só pelo salário: vale até
        // dois anos depois da idade de veterano
        .filter(|a| a.idade <= if a.clube.is_none() { idade_livre } else { 31 })
        .filter(|a| (a.clube == usuario && a.clube.is_some()) == sonda)
        // elenco abaixo do ideal: o jovem que não cabe na verba vem emprestado
        // (taxa de 10%)
        .filter(|a| a.valor <= verba || (abaixo && !sonda && a.clube.is_some() && a.idade <= 23))
        .filter(|a| {
            // o livre não custa transferência: entra se não pesa no elenco
            // (até `LIVRE_ABAIXO` sob a média) e fica logo abaixo da faixa da
            // compra (até 2 sob a média). Antes o livre tinha a faixa da
            // compra: o banco de livres (quase todo veterano dispensado)
            // ficava fora dela e a IA quase não o contratava. Sem teto, o
            // craque livre subia o nível das divisões de baixo
            // (`financas_vinte_temporadas`).
            let (piso, teto) = if a.clube.is_none() {
                (media.saturating_sub(LIVRE_ABAIXO), media.saturating_sub(2))
            } else {
                (
                    media.saturating_sub(2),
                    media.saturating_add(r.ia_faixa_acima),
                )
            };
            a.forca >= piso && a.forca <= teto
        })
        .collect();
    // a folha com o novo salário cabe na receita mensal (o elenco curto
    // contrata mesmo assim, para ter time)
    let rf = crate::gestao::financas::regras(world);
    let folha = crate::gestao::financas::folha(world, &rf, clube).0;
    let teto = crate::gestao::financas::teto_folha(world, clube).0;
    // ordenar antes e filtrar so ate o 5o da o mesmo que filtrar todos (o
    // filtro e por atleta e a chave e unica): a `exigencia` de cada candidato
    // era ~7% da temporada
    candidatos.sort_by_key(|a| (std::cmp::Reverse(a.forca), a.valor, a.id));
    let candidatos: Vec<&Alvo> = candidatos
        .into_iter()
        .filter(|a| curto || folha + exigencia(world, a.id, clube).salario.0 <= teto)
        .take(5)
        .collect();
    let n = u32::try_from(candidatos.len()).ok()?;
    let a = candidatos.get(rng.below(n).ok()? as usize)?;
    let emprestimo = a.valor > verba;
    Some(Intencao {
        comprador: clube,
        jogador: a.id,
        vendedor: a.clube,
        valor: if emprestimo {
            Money((a.valor.0 / 10).min(verba.0))
        } else {
            a.valor
        },
        emprestimo,
    })
}

/// Story 11.7: o mercado da IA no dia. Com a janela fechada só os livres; os
/// rumores vencidos se confirmam ou caem.
pub(crate) fn dia(world: &World, seed: u64, out: &mut Vec<Command>) {
    let r = regras(world);
    // Story 18.3: cada comprador na janela do próprio país
    let janelas = JanelasDoDia::new(world);
    let aberta = |c: ClubId| janelas.aberta(c, world.data);
    let usuario = clube_do_usuario(world);
    let mut ocupados: BTreeSet<PlayerId> = world
        .mercado
        .ofertas
        .values()
        .map(|o| o.jogador)
        .chain(world.mercado.rumores.iter().map(|r| r.jogador))
        .chain(world.mercado.leiloes.iter().map(|l| l.jogador))
        .collect();
    let mut vendas: BTreeSet<ClubId> = BTreeSet::new();
    // um negócio por comprador no dia: o orçamento lido vale para um só
    let mut compradores: BTreeSet<ClubId> = BTreeSet::new();
    rumores_vencidos(
        world,
        usuario,
        &mut ocupados,
        &mut vendas,
        &mut compradores,
        out,
    );
    let clubes = clubes_da_ia(world);
    // ninguém quer reforço hoje: nem monta a lista de alvos
    let algum = clubes.iter().any(|&c| {
        let mut rng = SeedTree::stream(
            seed,
            SystemTag::Mercado,
            PROPOSITO_IA,
            world.data,
            c.0,
            None,
        );
        rng.chance_bps(r.chance_ia_bps).unwrap_or(false)
            || world
                .clubes
                .get(c)
                .is_ok_and(|k| k.profissionais.len() < usize::from(r.elenco_minimo))
    });
    if algum {
        let alvos = alvos(world, clubes.iter().any(|&c| aberta(c)));
        let intencoes = par_map_sorted(&clubes, |&c| intencao(world, seed, c, &alvos));
        for i in intencoes.into_iter().flatten() {
            if compradores.contains(&i.comprador) || (i.vendedor.is_some() && !aberta(i.comprador))
            {
                continue;
            }
            if !ocupados.insert(i.jogador) || i.vendedor.is_some_and(|v| !vendas.insert(v)) {
                continue;
            }
            if i.vendedor.is_some_and(|v| {
                world
                    .clubes
                    .get(v)
                    .is_ok_and(|k| k.profissionais.len() <= usize::from(r.elenco_minimo))
            }) {
                continue;
            }
            let mut rng = SeedTree::stream(
                seed,
                SystemTag::Mercado,
                PROPOSITO_RUMOR,
                world.data,
                i.jogador.0,
                None,
            );
            let vaza = rng.chance_bps(r.chance_rumor_bps).unwrap_or(false) || i.vendedor == usuario;
            if vaza && i.vendedor.is_some() {
                let falso = i.vendedor != usuario
                    && rng.chance_bps(r.chance_rumor_falso_bps).unwrap_or(false);
                let dias = 3 + rng.below(5).unwrap_or(0) as i32;
                let Ok(ate) = world.data.add_days(dias) else {
                    continue;
                };
                out.push(cmd(ComandoMercado::NovoRumor(Rumor {
                    jogador: i.jogador,
                    interessado: i.comprador,
                    valor: i.valor,
                    ate,
                    verdadeiro: !falso,
                    emprestimo: i.emprestimo,
                })));
                evento(
                    out,
                    EventPriority::Feed,
                    EventoMercado::Rumor {
                        clube: i.comprador,
                        jogador: i.jogador,
                    },
                );
                continue;
            }
            fechar(world, i, out);
        }
    }
    let abertos: Vec<ClubId> = clubes.iter().copied().filter(|&c| aberta(c)).collect();
    excesso(world, &abertos, &ocupados, out);
}

/// O negócio da IA sai: o atleta aceita o que pede.
fn fechar(world: &World, i: Intencao, out: &mut Vec<Command>) {
    let termos = exigencia(world, i.jogador, i.comprador);
    let tipo = if i.emprestimo {
        TipoOferta::Emprestimo { opcao: None }
    } else {
        TipoOferta::Compra
    };
    out.push(cmd(ComandoMercado::Transferir(Box::new(
        super::Transferencia {
            jogador: i.jogador,
            de: i.vendedor,
            para: i.comprador,
            tipo,
            valor: i.valor,
            parcelas: 1,
            bonus: Money::ZERO,
            revenda_bps: 0,
            termos,
        },
    ))));
    super::sistema::evento_transferencia(
        world,
        out,
        i.jogador,
        i.vendedor,
        i.comprador,
        i.valor,
        tipo,
    );
}

/// Os rumores que vencem hoje: o falso cai; o verdadeiro vira negócio (ou,
/// com atleta do usuário, proposta na Caixa).
fn rumores_vencidos(
    world: &World,
    usuario: Option<ClubId>,
    ocupados: &mut BTreeSet<PlayerId>,
    vendas: &mut BTreeSet<ClubId>,
    compradores: &mut BTreeSet<ClubId>,
    out: &mut Vec<Command>,
) {
    let mut algum = false;
    for rm in world.mercado.rumores.iter().filter(|r| r.ate <= world.data) {
        algum = true;
        let vendedor = world.mercado.contratos.get(&rm.jogador).map(|k| k.clube);
        let valido = rm.verdadeiro
            && vendedor.is_some()
            && super::ofertas::validar_contratacao(world, rm.interessado, rm.jogador, false)
                .is_ok()
            && orcamento(world, rm.interessado) >= rm.valor
            && !compradores.contains(&rm.interessado);
        if !valido {
            evento(
                out,
                EventPriority::Feed,
                EventoMercado::RumorDesmentido {
                    clube: rm.interessado,
                    jogador: rm.jogador,
                },
            );
            continue;
        }
        if vendedor == usuario {
            let Some(vendedor) = vendedor else { continue };
            if super::ofertas::negociando(&world.mercado, rm.jogador) {
                continue;
            }
            out.push(cmd(ComandoMercado::NovaOferta {
                oferta: Box::new(Oferta {
                    jogador: rm.jogador,
                    vendedor: Some(vendedor),
                    comprador: rm.interessado,
                    tipo: TipoOferta::Compra,
                    valor: rm.valor,
                    parcelas: 1,
                    revenda_bps: 0,
                    bonus: Money::ZERO,
                    etapa: Etapa::Recebida,
                }),
                item: Some(super::Fase::Recebida),
            }));
            continue;
        }
        if vendedor.is_some_and(|v| !vendas.insert(v)) {
            continue;
        }
        ocupados.insert(rm.jogador);
        compradores.insert(rm.interessado);
        fechar(
            world,
            Intencao {
                comprador: rm.interessado,
                jogador: rm.jogador,
                vendedor,
                valor: rm.valor,
                emprestimo: rm.emprestimo,
            },
            out,
        );
    }
    if algum {
        out.push(cmd(ComandoMercado::PodarRumores));
    }
}

/// Elenco acima do máximo: com a janela aberta, a IA dispensa o mais fraco
/// dos veteranos (ou o mais fraco de todos).
fn excesso(
    world: &World,
    clubes: &[ClubId],
    ocupados: &BTreeSet<PlayerId>,
    out: &mut Vec<Command>,
) {
    let r = regras(world);
    for &clube in clubes {
        let Ok(c) = world.clubes.get(clube) else {
            continue;
        };
        if c.profissionais.len() <= usize::from(r.elenco_maximo) {
            continue;
        }
        let pior = c
            .profissionais
            .iter()
            .filter(|id| !ocupados.contains(id))
            .filter_map(|&id| {
                let p = world.jogadores.get(id).ok()?;
                let veterano = p.idade_em(world.data) >= r.idade_veterano;
                Some((!veterano, financas::forca(world, p), id))
            })
            .min();
        if let Some((_, _, jogador)) = pior {
            out.push(cmd(ComandoMercado::Liberar { jogador }));
            evento(
                out,
                EventPriority::Feed,
                EventoMercado::Liberado { clube, jogador },
            );
        }
    }
}

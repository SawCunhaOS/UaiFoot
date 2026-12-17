//! Stories 11.7 e 11.8: a IA do mercado e os rumores.
//!
//! Cada clube da IA decide em paralelo, lendo o mesmo `&World`; as intenções
//! são resolvidas em sequência pelo ID do comprador (o primeiro leva o alvo).

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use uaifoot_rules::{PlayerRulesDef, Position};

use super::ofertas::{
    Etapa, JanelasDoDia, Oferta, TipoOferta, exigencia, orcamento, pedido_do_clube, transfer_ban,
};
use super::sistema::{cmd, evento, forca_media};
use super::{ComandoMercado, EventoMercado, regras};
use crate::gestao::{clube_do_usuario, financas};
use crate::tactics::posicoes::{self, Classe};
use crate::{
    ClubId, Command, Date, EventPriority, Money, Player, PlayerId, Sampling, SeedTree, SystemTag,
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
#[derive(Clone)]
struct Alvo {
    id: PlayerId,
    /// Os grupos (bit `i` = `GRUPOS[i]`) em que o atleta é natural.
    grupos: u8,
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
            grupos: grupos_naturais(p, &world.regras_jogadores)?,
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

/// Um grupo de posição (`Docs/regras-posicoes-taticas.md`, 3.4): as posições
/// que ele junta e a cobertura mínima e a ideal do elenco, em meios jogadores
/// (`Natural` vale 2, `Boa` vale 1).
struct Grupo {
    posicoes: &'static [Position],
    minimo: u16,
    ideal: u16,
}

/// Os grupos na ordem de desempate da carência (goleiro primeiro). O `ALA`
/// cobre os dois lados.
const GRUPOS: [Grupo; 8] = [
    Grupo {
        posicoes: &[Position::Gol],
        minimo: 4,
        ideal: 6,
    },
    Grupo {
        posicoes: &[Position::Zag],
        minimo: 6,
        ideal: 8,
    },
    Grupo {
        posicoes: &[Position::Ld, Position::Ala],
        minimo: 2,
        ideal: 4,
    },
    Grupo {
        posicoes: &[Position::Le, Position::Ala],
        minimo: 2,
        ideal: 4,
    },
    Grupo {
        posicoes: &[Position::Vol],
        minimo: 3,
        ideal: 4,
    },
    Grupo {
        posicoes: &[Position::Mc, Position::Mei],
        minimo: 5,
        ideal: 8,
    },
    Grupo {
        posicoes: &[Position::Pd, Position::Pe],
        minimo: 3,
        ideal: 6,
    },
    Grupo {
        posicoes: &[Position::Ca, Position::Sa],
        minimo: 3,
        ideal: 6,
    },
];

/// Quantos meios jogadores `p` vale no grupo `g`: a melhor [`Classe`] dele
/// nas posições do grupo (cada atleta conta uma vez por grupo).
fn meios(p: &Player, g: &Grupo, rules: &PlayerRulesDef) -> u16 {
    g.posicoes
        .iter()
        .map(|&pos| match posicoes::classe(p, pos, rules) {
            Classe::Natural => 2,
            Classe::Boa => 1,
            _ => 0,
        })
        .max()
        .unwrap_or(0)
}

/// Os grupos em que `p` é natural, como máscara de bits; `None` sem nenhum.
fn grupos_naturais(p: &Player, rules: &PlayerRulesDef) -> Option<u8> {
    let mascara = GRUPOS
        .iter()
        .enumerate()
        .filter(|(_, g)| meios(p, g, rules) == 2)
        .fold(0u8, |m, (i, _)| m | 1 << i);
    (mascara != 0).then_some(mascara)
}

/// A cobertura de um elenco por grupo e, em cada grupo, a força do pior
/// atleta natural dele.
struct Cobertura {
    meios: [u16; GRUPOS.len()],
    pior: [Option<u8>; GRUPOS.len()],
}

impl Cobertura {
    fn do_clube(world: &World, clube: ClubId) -> Option<Self> {
        let c = world.clubes.get(clube).ok()?;
        let rules = &world.regras_jogadores;
        let mut cob = Cobertura {
            meios: [0; GRUPOS.len()],
            pior: [None; GRUPOS.len()],
        };
        for p in c
            .profissionais
            .iter()
            .filter_map(|&id| world.jogadores.get(id).ok())
        {
            let forca = financas::forca(world, p);
            for (i, g) in GRUPOS.iter().enumerate() {
                let m = meios(p, g, rules);
                cob.meios[i] += m;
                if m == 2 {
                    cob.pior[i] = Some(cob.pior[i].map_or(forca, |f| f.min(forca)));
                }
            }
        }
        Some(cob)
    }

    /// Os grupos abaixo do ideal, do mais carente ao menos: maior falta para
    /// o mínimo, depois para o ideal, empate pela ordem de [`GRUPOS`]. O
    /// primeiro é a carência da 3.4; os outros, a vez seguinte quando o
    /// mercado não tem alvo para ele.
    fn carencias(&self) -> Vec<usize> {
        let mut v: Vec<(u16, u16, usize)> = GRUPOS
            .iter()
            .zip(self.meios)
            .enumerate()
            .map(|(i, (g, m))| (g.minimo.saturating_sub(m), g.ideal.saturating_sub(m), i))
            .filter(|&(_, ideal, _)| ideal > 0)
            .collect();
        v.sort_by_key(|&(min, ideal, i)| (std::cmp::Reverse(min), std::cmp::Reverse(ideal), i));
        v.into_iter().map(|(_, _, i)| i).collect()
    }

    /// A saída de `p` deixa algum grupo que ele cobre abaixo do mínimo.
    fn protege(&self, p: &Player, rules: &PlayerRulesDef) -> bool {
        GRUPOS.iter().zip(self.meios).any(|(g, total)| {
            let m = meios(p, g, rules);
            m > 0 && total - m < g.minimo
        })
    }
}

/// Quantos grupos de posição do clube estão abaixo do mínimo (3.4); 0 para
/// clube que não existe.
pub fn grupos_abaixo_do_minimo(world: &World, clube: ClubId) -> usize {
    Cobertura::do_clube(world, clube).map_or(0, |c| {
        GRUPOS
            .iter()
            .zip(c.meios)
            .filter(|(g, m)| *m < g.minimo)
            .count()
    })
}

/// A saída de `jogador` deixaria um grupo do `clube` abaixo do mínimo: a IA
/// não o vende, não o empresta e não o dispensa (3.4).
pub(crate) fn saida_protegida(world: &World, clube: ClubId, jogador: PlayerId) -> bool {
    let Ok(p) = world.jogadores.get(jogador) else {
        return false;
    };
    Cobertura::do_clube(world, clube).is_some_and(|c| c.protege(p, &world.regras_jogadores))
}

/// Os clubes da IA no mercado de hoje. Item L: o não visto só procura
/// reforço (ver [`chance_ia`]) e dispensa o excesso do elenco no seu dia da
/// semana.
fn clubes_da_ia(world: &World) -> Vec<ClubId> {
    let usuario = clube_do_usuario(world);
    world
        .gestao
        .financas
        .keys()
        .copied()
        .filter(|&c| Some(c) != usuario && !world.clubes_estrangeiros.contains(&c))
        .filter(|&c| crate::indices::roda_hoje(world, c))
        .collect()
}

/// A chance de o clube querer reforço hoje. Item L: o não visto, que só
/// procura uma vez por semana, usa a chance de querer em ao menos um de 7
/// dias, `1 - (1 - p)^7` (400 bps por dia viram 2.486 por semana). Com um
/// negócio por comprador no dia, ele fecha no máximo um por semana; o visto
/// podia fechar mais de um, mas com `p` pequeno a diferença é pequena
/// (0,249 contra 0,28 negócios por semana com 400 bps).
fn chance_ia(world: &World, r: &super::RegrasMercado, clube: ClubId) -> u16 {
    let p = r.chance_ia_bps.min(10_000);
    if crate::indices::visto(world, clube) {
        return p;
    }
    let q = u128::from(10_000 - p).pow(7);
    (10_000 - q / 10_000u128.pow(6)) as u16
}

/// Os alvos do dia, ordenados uma vez para todos os clubes (item H do
/// `Docs/plano-perf-pack-full.md`): antes cada clube filtrava e ordenava a
/// lista inteira (291 mil atletas no pack full, 4,3 s num dia).
struct Alvos {
    /// Na ordem de preferência da IA: mais forte, depois mais barato, depois
    /// o menor ID (ordenação estável: a chave repetida fica na ordem de
    /// entrada).
    lista: Vec<Alvo>,
    /// Por grupo e por tipo (`0` = livre, `1` = com clube), os índices em
    /// `lista` dos naturais do grupo, em ordem crescente: a força desce, e a
    /// faixa aceitável sai por busca binária.
    indice: [[Vec<usize>; 2]; GRUPOS.len()],
}

impl Alvos {
    fn new(mut lista: Vec<Alvo>) -> Self {
        lista.sort_by_key(|a| (std::cmp::Reverse(a.forca), a.valor, a.id));
        let mut indice: [[Vec<usize>; 2]; GRUPOS.len()] = Default::default();
        for (k, a) in lista.iter().enumerate() {
            for (i, tipos) in indice.iter_mut().enumerate() {
                if a.grupos & 1 << i != 0 {
                    tipos[usize::from(a.clube.is_some())].push(k);
                }
            }
        }
        Alvos { lista, indice }
    }

    /// Os índices do grupo `i` e do tipo `t` com força em `piso..=teto`.
    fn faixa(&self, i: usize, t: usize, piso: u8, teto: u8) -> &[usize] {
        let ids = &self.indice[i][t];
        let ini = ids.partition_point(|&k| self.lista[k].forca > teto);
        let fim = ids.partition_point(|&k| self.lista[k].forca >= piso);
        ids.get(ini..fim).unwrap_or(&[])
    }
}

/// As fatias (cada uma crescente) fundidas em ordem crescente, sem repetir o
/// índice que está em mais de uma (o atleta natural de dois grupos).
fn fundir(mut fatias: Vec<&[usize]>) -> impl Iterator<Item = usize> + '_ {
    std::iter::from_fn(move || {
        let menor = fatias.iter().filter_map(|f| f.first()).min().copied()?;
        for f in &mut fatias {
            if let Some((&k, resto)) = f.split_first()
                && k == menor
            {
                *f = resto;
            }
        }
        Some(menor)
    })
}

/// A intenção do clube hoje: o melhor alvo do setor carente na faixa de força
/// do elenco que cabe no orçamento e na folha (o livre não custa
/// transferência e tem a faixa logo abaixo da compra).
fn intencao(world: &World, seed: u64, clube: ClubId, alvos: &Alvos) -> Option<Intencao> {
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
    let quer = rng.chance_bps(chance_ia(world, &r, clube)).ok()?;
    if !(quer || curto) || c.profissionais.len() >= usize::from(r.elenco_maximo) {
        return None;
    }
    // 3.4: o alvo é natural do grupo carente; sem carência, de qualquer
    // grupo, desde que mais forte que o pior natural do grupo no elenco
    let cob = Cobertura::do_clube(world, clube)?;
    let carencias = cob.carencias();
    // os grupos carentes em ordem e, por último (ou sem carência nenhuma), o
    // reforço de qualquer grupo que supere o pior natural dele
    let grupos: Vec<Option<usize>> = carencias.into_iter().map(Some).chain([None]).collect();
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
    let aceita = |a: &Alvo| {
        a.clube != Some(clube)
            // o livre veterano assina por um ano e só pelo salário: vale até
            // dois anos depois da idade de veterano
            && a.idade <= if a.clube.is_none() { idade_livre } else { 31 }
            && (a.clube == usuario && a.clube.is_some()) == sonda
            // elenco abaixo do ideal: o jovem que não cabe na verba vem
            // emprestado (taxa de 10%)
            && (a.valor <= verba || (abaixo && !sonda && a.clube.is_some() && a.idade <= 23))
    };
    // o livre não custa transferência: entra se não pesa no elenco (até
    // `LIVRE_ABAIXO` sob a média) e fica logo abaixo da faixa da compra (até
    // 2 sob a média). Antes o livre tinha a faixa da compra: o banco de livres
    // (quase todo veterano dispensado) ficava fora dela e a IA quase não o
    // contratava. Sem teto, o craque livre subia o nível das divisões de
    // baixo (`financas_vinte_temporadas`).
    let faixas = [
        (media.saturating_sub(LIVRE_ABAIXO), media.saturating_sub(2)),
        (
            media.saturating_sub(2),
            media.saturating_add(r.ia_faixa_acima),
        ),
    ];
    // as fatias do grupo `i` dentro da faixa, com força mínima `minimo`
    let do_grupo = |i: usize, minimo: u8| {
        faixas
            .iter()
            .enumerate()
            .map(move |(t, &(piso, teto))| alvos.faixa(i, t, piso.max(minimo), teto))
    };
    // a folha com o novo salário cabe na receita mensal (o elenco curto
    // contrata mesmo assim, para ter time)
    let rf = crate::gestao::financas::regras(world);
    let folha = crate::gestao::financas::folha(world, &rf, clube).0;
    let teto = crate::gestao::financas::teto_folha(world, clube).0;
    // o grupo mais carente primeiro; sem alvo nele, o seguinte. Os índices
    // seguem a ordem da lista, então a `exigencia` (cara) só roda até o 5º
    // candidato que passa
    let candidatos: Vec<&Alvo> = grupos.iter().find_map(|&g| {
        let fatias: Vec<&[usize]> = match g {
            Some(i) => do_grupo(i, 0).collect(),
            // qualquer grupo, acima do pior natural dele no elenco
            None => (0..GRUPOS.len())
                .filter_map(|i| {
                    match cob.pior[i] {
                        None => Some(0),
                        Some(f) => f.checked_add(1),
                    }
                    .map(|m| (i, m))
                })
                .flat_map(|(i, m)| do_grupo(i, m))
                .collect(),
        };
        let v: Vec<&Alvo> = fundir(fatias)
            .map(|k| &alvos.lista[k])
            .filter(|a| aceita(a))
            .filter(|a| curto || folha + exigencia(world, a.id, clube).salario.0 <= teto)
            // 3.4: o vendedor (ou quem empresta) não fica com um grupo abaixo
            // do mínimo
            .filter(|a| a.clube.is_none_or(|v| !saida_protegida(world, v, a.id)))
            .take(5)
            .collect();
        (!v.is_empty()).then_some(v)
    })?;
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
        rng.chance_bps(chance_ia(world, &r, c)).unwrap_or(false)
            || world
                .clubes
                .get(c)
                .is_ok_and(|k| k.profissionais.len() < usize::from(r.elenco_minimo))
    });
    if algum {
        let alvos = Alvos::new(alvos(world, clubes.iter().any(|&c| aberta(c))));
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
            && vendedor.is_some_and(|v| !saida_protegida(world, v, rm.jogador))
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
/// dos veteranos (ou o mais fraco de todos), pulando quem deixaria um grupo
/// de posição abaixo do mínimo (3.4).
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
        let Some(cob) = Cobertura::do_clube(world, clube) else {
            continue;
        };
        let pior = c
            .profissionais
            .iter()
            .filter(|id| !ocupados.contains(id))
            .filter_map(|&id| {
                let p = world.jogadores.get(id).ok()?;
                if cob.protege(p, &world.regras_jogadores) {
                    return None;
                }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CoreError;
    use crate::match_sim::tests::world;
    use uaifoot_rules::Familiarity;

    /// O clube 0 com um natural por posição da lista, nos IDs 0, 1, ... (o
    /// fixture tem 11 meias por clube; do 12º em diante, IDs novos a partir
    /// de 1_011).
    fn elenco(w: &mut World, posicoes: &[Position]) -> Result<Vec<PlayerId>, CoreError> {
        // a perda do motor (`jogadores.ron`): sem ela, todos cobrem tudo
        w.regras_jogadores.perdas_bps = uaifoot_rules::FamiliarityLoss {
            natural: 0,
            adaptado: 1_000,
            improvisado: 2_500,
        };
        let modelo = w.jogadores.get(PlayerId(0))?.clone();
        let ids: Vec<PlayerId> = (0..posicoes.len())
            .map(|n| PlayerId(if n < 11 { n as u32 } else { 1_000 + n as u32 }))
            .collect();
        for (&id, &pos) in ids.iter().zip(posicoes) {
            let mut p = modelo.clone();
            p.posicoes = [(pos, Familiarity::Natural)].into();
            if w.jogadores.get(id).is_ok() {
                *w.jogadores.get_mut(id)? = p;
            } else {
                w.jogadores.insert(id, p)?;
            }
        }
        w.clubes.get_mut(ClubId(0))?.profissionais = ids.clone();
        Ok(ids)
    }

    /// Um alvo do clube 1, de graça, natural do grupo `i`.
    fn alvo(id: u32, i: usize) -> Alvo {
        Alvo {
            id: PlayerId(id),
            grupos: 1 << i,
            forca: 60,
            idade: 25,
            clube: Some(ClubId(1)),
            valor: Money::ZERO,
        }
    }

    /// Todos os grupos no mínimo, menos o lateral esquerdo, e um meia que
    /// sobra no fim (16 atletas: o elenco fica curto e a IA vai ao mercado).
    const SEM_LE: [Position; 16] = [
        Position::Gol,
        Position::Gol,
        Position::Zag,
        Position::Zag,
        Position::Zag,
        Position::Ld,
        Position::Vol,
        Position::Vol,
        Position::Mc,
        Position::Mc,
        Position::Mei,
        Position::Pd,
        Position::Pe,
        Position::Ca,
        Position::Ca,
        Position::Mc,
    ];

    #[test]
    fn ai_with_no_left_back_buys_left_back() -> Result<(), CoreError> {
        let mut w = world()?;
        elenco(&mut w, &SEM_LE)?;
        let carencias = Cobertura::do_clube(&w, ClubId(0)).map(|c| c.carencias());
        assert_eq!(carencias.and_then(|c| c.first().copied()), Some(3));
        // um alvo por grupo: o lateral esquerdo (grupo 3) vem primeiro
        let alvos: Vec<Alvo> = (0..GRUPOS.len())
            .map(|i| alvo(9_000 + i as u32, i))
            .collect();
        let todos = Alvos::new(alvos.clone());
        for seed in 0..20 {
            let i = intencao(&w, seed, ClubId(0), &todos).ok_or(CoreError::InvalidRange)?;
            assert_eq!(i.jogador, PlayerId(9_003), "seed {seed}");
        }
        // sem lateral esquerdo no mercado, vai ao grupo seguinte (o meio,
        // com 8 de 8 meios, não está entre eles)
        let sem_le: Vec<Alvo> = alvos
            .into_iter()
            .filter(|a| a.id != PlayerId(9_003))
            .collect();
        let i = intencao(&w, 0, ClubId(0), &Alvos::new(sem_le)).ok_or(CoreError::InvalidRange)?;
        assert_ne!(i.jogador, PlayerId(9_005));
        Ok(())
    }

    #[test]
    fn ai_never_sells_its_last_keeper() -> Result<(), CoreError> {
        let mut w = world()?;
        let ids = elenco(&mut w, &SEM_LE)?;
        // com 2 goleiros (o mínimo) nenhum sai; um meia sobra
        assert!(saida_protegida(&w, ClubId(0), ids[0]));
        assert!(!saida_protegida(&w, ClubId(0), ids[15]));
        // o clube 1 só tem meias; o único à venda é o goleiro do clube 0
        let mut so_goleiro = alvo(ids[0].0, 0);
        so_goleiro.clube = Some(ClubId(0));
        // a carência do clube 1 (zaga, antes do gol) não importa aqui
        so_goleiro.grupos = u8::MAX;
        let so_goleiro = Alvos::new(vec![so_goleiro]);
        for seed in 0..20 {
            assert!(intencao(&w, seed, ClubId(1), &so_goleiro).is_none());
        }
        // com um terceiro goleiro o clube 0 já vende
        w.jogadores.get_mut(ids[15])?.posicoes = [(Position::Gol, Familiarity::Natural)].into();
        assert!(intencao(&w, 0, ClubId(1), &so_goleiro).is_some());
        Ok(())
    }

    #[test]
    fn excess_release_skips_minimum_groups() -> Result<(), CoreError> {
        let mut w = world()?;
        let ids = elenco(&mut w, &SEM_LE)?;
        for r in w.regras.values_mut() {
            r.mercado.elenco_maximo = 11;
        }
        // o goleiro e o zagueiro são os mais fracos, mas sem eles o grupo cai
        // abaixo do mínimo: sai o meia que sobra
        w.jogadores.get_mut(ids[0])?.atributos.tecnicos.passe = 10;
        w.jogadores.get_mut(ids[2])?.atributos.tecnicos.passe = 20;
        w.jogadores.get_mut(ids[15])?.atributos.tecnicos.passe = 30;
        let mut out = Vec::new();
        excesso(&w, &[ClubId(0)], &BTreeSet::new(), &mut out);
        let liberado = out.iter().find_map(|c| match c {
            Command::Mercado(ComandoMercado::Liberar { jogador }) => Some(*jogador),
            _ => None,
        });
        assert_eq!(liberado, Some(ids[15]));
        Ok(())
    }

    /// A seleção de alvos antes do item H (filtrar e ordenar a lista inteira
    /// por clube), guardada como referência do teste abaixo.
    fn intencao_antiga(
        world: &World,
        seed: u64,
        clube: ClubId,
        alvos: &[Alvo],
    ) -> Option<Intencao> {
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
        let quer = rng.chance_bps(chance_ia(world, &r, clube)).ok()?;
        if !(quer || curto) || c.profissionais.len() >= usize::from(r.elenco_maximo) {
            return None;
        }
        // 3.4: o alvo é natural do grupo carente; sem carência, de qualquer
        // grupo, desde que mais forte que o pior natural do grupo no elenco
        let cob = Cobertura::do_clube(world, clube)?;
        let carencias = cob.carencias();
        let serve = |a: &Alvo, grupo: Option<usize>| match grupo {
            Some(i) => a.grupos & 1 << i != 0,
            None => (0..GRUPOS.len())
                .any(|i| a.grupos & 1 << i != 0 && cob.pior[i].is_none_or(|f| a.forca > f)),
        };
        // os grupos carentes em ordem e, por último (ou sem carência nenhuma), o
        // reforço de qualquer grupo que supere o pior natural dele
        let grupos: Vec<Option<usize>> = carencias.into_iter().map(Some).chain([None]).collect();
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
            .filter(|a| grupos.iter().any(|&g| serve(a, g)) && a.clube != Some(clube))
            // o livre veterano assina por um ano e só pelo salário: vale até
            // dois anos depois da idade de veterano
            .filter(|a| a.idade <= if a.clube.is_none() { idade_livre } else { 31 })
            .filter(|a| (a.clube == usuario && a.clube.is_some()) == sonda)
            // elenco abaixo do ideal: o jovem que não cabe na verba vem emprestado
            // (taxa de 10%)
            .filter(|a| {
                a.valor <= verba || (abaixo && !sonda && a.clube.is_some() && a.idade <= 23)
            })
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
        // o grupo mais carente primeiro; sem alvo nele, o seguinte
        let candidatos: Vec<&Alvo> = grupos.iter().find_map(|&g| {
            let v: Vec<&Alvo> = candidatos
                .iter()
                .copied()
                .filter(|a| serve(a, g))
                .filter(|a| curto || folha + exigencia(world, a.id, clube).salario.0 <= teto)
                // 3.4: o vendedor (ou quem empresta) não fica com um grupo abaixo
                // do mínimo
                .filter(|a| a.clube.is_none_or(|v| !saida_protegida(world, v, a.id)))
                .take(5)
                .collect();
            (!v.is_empty()).then_some(v)
        })?;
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

    /// O item H não muda a escolha: a seleção nova (lista ordenada uma vez,
    /// índice por grupo, busca binária) dá a mesma intenção que a antiga,
    /// com muitos alvos, forças empatadas, IDs repetidos e os dois caminhos
    /// da folha (elenco curto e normal).
    #[test]
    fn indexed_selection_matches_full_scan() -> Result<(), CoreError> {
        let mut estado = 0x9E37_79B9_7F4A_7C15u64;
        let mut sorteio = |n: u64| {
            estado ^= estado << 13;
            estado ^= estado >> 7;
            estado ^= estado << 17;
            estado % n
        };
        let mut comparados = 0;
        // listas curtas também: com poucos alvos a borda da faixa e o pior
        // natural do elenco decidem quem entra entre os 5
        for rodada in 0..60 {
            let tamanho = [8, 30, 3_000][rodada % 3];
            let variante = rodada / 3 % 4;
            let mut w = world()?;
            if variante % 2 == 1 {
                elenco(&mut w, &SEM_LE)?;
            }
            if variante >= 2 {
                // sem elenco curto: a folha e a `exigencia` entram no filtro
                for r in w.regras.values_mut() {
                    r.mercado.elenco_minimo = 0;
                    r.mercado.chance_ia_bps = 10_000;
                }
            }
            let media = forca_media(&w, ClubId(0)).max(forca_media(&w, ClubId(1)));
            let lista: Vec<Alvo> = (0..tamanho)
                .map(|_| {
                    // um terço dos IDs é de atleta do mundo (0..22), com
                    // repetição de propósito
                    let id = if sorteio(3) == 0 {
                        sorteio(22)
                    } else {
                        9_000 + sorteio(2_500)
                    };
                    // o meio (grupo 5) sobra nos dois elencos do fixture: o
                    // alvo só dele passa pelo filtro do pior natural
                    let grupos = match sorteio(4) {
                        0 => sorteio(255) as u8 + 1,
                        1 => 1 << 5,
                        _ => 1 << sorteio(8),
                    };
                    let id = PlayerId(id as u32);
                    // o atleta do mundo vem do clube em que está (a
                    // `saida_protegida` supõe isso); os outros, de qualquer um
                    let dono = [ClubId(0), ClubId(1)]
                        .into_iter()
                        .find(|&c| w.clubes.get(c).is_ok_and(|k| k.profissionais.contains(&id)));
                    let clube = match sorteio(4) {
                        0 => None,
                        _ if w.jogadores.get(id).is_ok() => dono,
                        1 => Some(ClubId(0)),
                        2 => Some(ClubId(1)),
                        _ => Some(ClubId(7)),
                    };
                    Alvo {
                        id,
                        grupos,
                        // metade colada na média: empates de força e alvos
                        // na borda das faixas e do pior natural
                        forca: if sorteio(2) == 0 {
                            (u64::from(media) + sorteio(17)).saturating_sub(8) as u8
                        } else {
                            (u64::from(media) + sorteio(5)).saturating_sub(2) as u8
                        },
                        idade: 18 + sorteio(18) as u8,
                        clube,
                        // poucos valores (metade de graça, o fixture não tem
                        // verba): muitos empates de força e valor
                        valor: Money(sorteio(4).saturating_sub(2) as i64 * 500_000),
                    }
                })
                .collect();
            let novos = Alvos::new(lista.clone());
            for clube in [ClubId(0), ClubId(1)] {
                for seed in 0..10 {
                    let antiga = intencao_antiga(&w, seed, clube, &lista);
                    let nova = intencao(&w, seed, clube, &novos);
                    let chave = |i: Option<Intencao>| {
                        i.map(|i| (i.comprador, i.jogador, i.vendedor, i.valor, i.emprestimo))
                    };
                    assert_eq!(
                        chave(nova),
                        chave(antiga),
                        "rodada {rodada} {clube:?} seed {seed}"
                    );
                    comparados += usize::from(antiga.is_some());
                }
            }
        }
        // a comparação não passou só com `None` dos dois lados
        assert!(comparados > 100, "{comparados}");
        Ok(())
    }
}

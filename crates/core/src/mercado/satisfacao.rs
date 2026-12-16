//! Stories 11.9 e 11.10 e FR-61/FR-63: satisfação, pedidos, promessas,
//! líderes, número de camisa, multa e estrelas. Só o elenco do usuário é
//! acompanhado: a IA não lê a satisfação.

use serde::{Deserialize, Serialize};

use super::sistema::{cmd, evento};
use super::{Assunto, ComandoMercado, EventoMercado, regras};
use crate::gestao::{clube_do_usuario, financas};
use crate::{ClubId, Command, Date, EventPriority, PlayerId, Setor, World};

/// O que o atleta pede na Caixa.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum TipoPedido {
    Aumento,
    Renovacao,
    Saida,
    Rescisao,
}

/// Uma promessa do técnico, cobrada em `ate`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Promessa {
    pub jogador: PlayerId,
    pub tipo: TipoPromessa,
    pub desde: Date,
    pub ate: Date,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum TipoPromessa {
    /// Atuar em `jogos` partidas do clube até o prazo.
    Jogar { jogos: u8 },
    /// Melhorar o contrato (aumento ou renovação) até o prazo.
    Contrato,
}

/// A satisfação de quem ainda não é acompanhado.
pub fn atual(world: &World, jogador: PlayerId) -> u8 {
    world
        .mercado
        .satisfacao
        .get(&jogador)
        .copied()
        .unwrap_or(regras(world).satisfacao_inicial)
}

/// Os líderes do elenco: os dois de maior Liderança.
pub fn lideres(world: &World, clube: ClubId) -> Vec<PlayerId> {
    let Ok(c) = world.clubes.get(clube) else {
        return Vec::new();
    };
    let mut v: Vec<(u8, PlayerId)> = c
        .profissionais
        .iter()
        .filter_map(|&id| {
            Some((
                world.jogadores.get(id).ok()?.atributos.mentais.lideranca,
                id,
            ))
        })
        .collect();
    v.sort_by_key(|&(l, id)| (std::cmp::Reverse(l), id));
    v.into_iter().take(2).map(|(_, id)| id).collect()
}

/// Os amigos do atleta: colegas do mesmo setor com até três anos de
/// diferença.
// ponytail: amizade derivada de setor e idade; vira relação guardada se a
// tela de elenco quiser mostrar panelinhas
pub fn amigos(world: &World, clube: ClubId, jogador: PlayerId) -> Vec<PlayerId> {
    let (Ok(c), Ok(p)) = (world.clubes.get(clube), world.jogadores.get(jogador)) else {
        return Vec::new();
    };
    let idade = p.idade_em(world.data);
    c.profissionais
        .iter()
        .copied()
        .filter(|&id| id != jogador)
        .filter(|&id| {
            world.jogadores.get(id).is_ok_and(|q| {
                q.setor() == p.setor() && q.idade_em(world.data).abs_diff(idade) <= 3
            })
        })
        .collect()
}

/// O número que a estrela quer pelo setor.
pub fn numero_desejado(world: &World, jogador: PlayerId) -> Option<u8> {
    let p = world.jogadores.get(jogador).ok()?;
    Some(match p.setor()? {
        Setor::Goleiro => 1,
        Setor::Defesa => 4,
        Setor::Meio => 10,
        Setor::Ataque => 9,
    })
}

/// O elenco por força, o mais forte primeiro.
fn por_forca(world: &World, clube: ClubId) -> Vec<PlayerId> {
    let Ok(c) = world.clubes.get(clube) else {
        return Vec::new();
    };
    let mut v: Vec<(u8, PlayerId)> = c
        .profissionais
        .iter()
        .filter_map(|&id| Some((financas::forca(world, world.jogadores.get(id).ok()?), id)))
        .collect();
    v.sort_by_key(|&(f, id)| (std::cmp::Reverse(f), id));
    v.into_iter().map(|(_, id)| id).collect()
}

/// Jogos do clube encerrados desde `desde` e, por atleta, em quantos atuou:
/// [`minutos`] do elenco inteiro numa passada so.
fn minutos_do_elenco(
    world: &World,
    clube: ClubId,
    desde: Date,
) -> (u32, std::collections::BTreeMap<PlayerId, u32>) {
    let mut jogos = 0;
    let mut jogou: std::collections::BTreeMap<PlayerId, u32> = Default::default();
    for (_, f) in world.partidas.iter() {
        if f.resultado.is_none() || f.data < desde || (f.mandante != clube && f.visitante != clube)
        {
            continue;
        }
        jogos += 1;
        // uma vez por jogo, como o `any` de `minutos`
        let atuaram: std::collections::BTreeSet<PlayerId> =
            f.notas.iter().map(|n| n.player_id).collect();
        for id in atuaram {
            *jogou.entry(id).or_default() += 1;
        }
    }
    (jogos, jogou)
}

/// Jogos do clube encerrados desde `desde` e em quantos o atleta atuou.
fn minutos(world: &World, clube: ClubId, jogador: PlayerId, desde: Date) -> (u32, u32) {
    let mut jogos = 0;
    let mut jogou = 0;
    for (_, f) in world.partidas.iter() {
        if f.resultado.is_none() || f.data < desde || (f.mandante != clube && f.visitante != clube)
        {
            continue;
        }
        jogos += 1;
        jogou += u32::from(f.notas.iter().any(|n| n.player_id == jogador));
    }
    (jogos, jogou)
}

/// Saldo de vitórias e derrotas do clube desde `desde`.
fn resultados(world: &World, clube: ClubId, desde: Date) -> i32 {
    world
        .partidas
        .iter()
        .filter(|(_, f)| f.data >= desde && (f.mandante == clube || f.visitante == clube))
        .filter_map(|(_, f)| {
            let r = f.resultado?;
            let (pro, contra) = if f.mandante == clube {
                (r.gols_mandante, r.gols_visitante)
            } else {
                (r.gols_visitante, r.gols_mandante)
            };
            Some(match pro.cmp(&contra) {
                std::cmp::Ordering::Greater => 1,
                std::cmp::Ordering::Less => -1,
                std::cmp::Ordering::Equal => 0,
            })
        })
        .sum()
}

/// O atributo Gestão de elenco do técnico do clube (`10` sem ficha).
fn gestao_de_elenco(world: &World, clube: ClubId) -> i32 {
    world
        .clubes
        .get(clube)
        .ok()
        .and_then(|c| world.tecnicos.get(c.tecnico).ok())
        .and_then(|t| t.ficha.as_ref())
        .map_or(10, |f| i32::from(f.atributos.gestao_de_elenco))
}

/// Story 11.9: a semana do elenco do usuário, toda segunda-feira: minutos ×
/// status esperado, posição improvisada, resultados, salário × colegas,
/// líderes e o número da estrela; a Gestão de elenco reduz as quedas. Sai a
/// satisfação nova e os pedidos que ela dispara.
pub(crate) fn semana(world: &World, out: &mut Vec<Command>) {
    let Some(clube) = clube_do_usuario(world) else {
        return;
    };
    if world.data.weekday() != crate::Weekday::Segunda {
        return;
    }
    let Ok(c) = world.clubes.get(clube) else {
        return;
    };
    let Ok(mes) = world.data.add_days(-28) else {
        return;
    };
    let Ok(semana) = world.data.add_days(-7) else {
        return;
    };
    let ranking = por_forca(world, clube);
    let lideres = lideres(world, clube);
    let lider_infeliz = lideres.iter().any(|&l| atual(world, l) < 40);
    let lideres_felizes = !lideres.is_empty() && lideres.iter().all(|&l| atual(world, l) >= 70);
    let resultado = resultados(world, clube, semana).clamp(-2, 2);
    let gestao = gestao_de_elenco(world, clube);
    let salario = |id: &PlayerId| world.mercado.contratos.get(id).map_or(0, |k| k.salario.0);
    let improvisados: Vec<PlayerId> = c
        .escalacao
        .iter()
        .flat_map(|e| e.starters.iter())
        .filter(|s| {
            let pos = world
                .regras
                .values()
                .next()
                .and_then(|rs| crate::tactics::posicao_na_grade(&rs.tatica, s.celula));
            world.jogadores.get(s.jogador).is_ok_and(|p| {
                pos.is_some_and(|pos| p.familiaridade(pos) != uaifoot_rules::Familiarity::Natural)
            })
        })
        .map(|s| s.jogador)
        .collect();
    let mut novos = Vec::new();
    let (jogos, atuacoes) = minutos_do_elenco(world, clube, mes);
    for (i, &id) in ranking.iter().enumerate() {
        let estrela = super::estrela(world, id);
        let jogou = atuacoes.get(&id).copied().unwrap_or(0);
        let esperado = if estrela || i < 11 {
            6_000
        } else if i < 18 {
            3_000
        } else {
            0
        };
        let mut delta = 0;
        if jogos > 0 {
            if jogou * 10_000 >= esperado * jogos {
                delta += 2;
            } else {
                delta -= if estrela { 6 } else { 3 };
            }
        }
        if improvisados.contains(&id) {
            delta -= 1;
        }
        delta += resultado;
        // ganha menos que 70% da média de quem rende o mesmo ou mais
        let acima = &ranking[..=i];
        let media = acima.iter().map(salario).sum::<i64>() / acima.len().max(1) as i64;
        if salario(&id).saturating_mul(10) < media.saturating_mul(7) {
            delta -= 2;
        }
        if lider_infeliz && !lideres.contains(&id) {
            delta -= 1;
        }
        if estrela && numero_desejado(world, id).is_some_and(|n| c.numeracao.get(&id) != Some(&n)) {
            delta -= 2;
        }
        if delta < 0 {
            if lideres_felizes {
                delta += 1;
            }
            // 5% de alívio por ponto de Gestão de elenco acima de 10
            delta = delta * (100 - (gestao - 10) * 5).clamp(0, 200) / 100;
        }
        let s = (i32::from(atual(world, id)) + delta).clamp(0, 100) as u8;
        novos.push((id, s));
        if let Some(pedido) = gatilho(world, clube, id, s, jogos, jogou, i) {
            out.push(cmd(ComandoMercado::AbrirItem {
                assunto: Assunto::Pedido {
                    jogador: id,
                    pedido,
                },
                opcoes: OPCOES_PEDIDO.0,
                padrao: OPCOES_PEDIDO.1,
                urgente: false,
            }));
            evento(
                out,
                EventPriority::Feed,
                EventoMercado::Pedido { clube, jogador: id },
            );
        }
    }
    out.push(cmd(ComandoMercado::Satisfacao(novos)));
}

/// Story 11.10: o elenco do usuário contra o técnico: a satisfação média dos
/// 11 mais fortes abaixo do limiar de motim. Derruba a moral do grupo toda
/// segunda (etapa `Club`) e a confiança da diretoria no domingo.
pub fn motim(world: &World) -> Option<ClubId> {
    let clube = clube_do_usuario(world)?;
    let titulares: Vec<u32> = por_forca(world, clube)
        .iter()
        .take(11)
        .map(|&id| u32::from(atual(world, id)))
        .collect();
    let media = titulares.iter().sum::<u32>() / titulares.len().max(1) as u32;
    (!titulares.is_empty() && media < u32::from(regras(world).satisfacao_motim)).then_some(clube)
}

/// As opções do pedido na Caixa: 0 atende, 1 promete, 2 recusa (padrão).
pub const OPCOES_PEDIDO: (u8, u8) = (3, 2);

/// Story 11.10: a resposta do técnico ao pedido do atleta. Atender aumenta o
/// salário (aumento e renovação), põe à venda (saída) ou rescinde; prometer
/// cria a promessa cobrada no prazo; recusar derruba a satisfação.
pub(crate) fn responder(
    world: &World,
    jogador: PlayerId,
    pedido: TipoPedido,
    opcao: u8,
    out: &mut Vec<Command>,
) {
    let Some(clube) = clube_do_usuario(world) else {
        return;
    };
    let Some(k) = world.mercado.contratos.get(&jogador).copied() else {
        return;
    };
    if k.clube != clube {
        return;
    }
    let s = i32::from(atual(world, jogador));
    let nova = |d: i32| (s + d).clamp(0, 100) as u8;
    match (opcao, pedido) {
        (0, TipoPedido::Aumento | TipoPedido::Renovacao) => {
            let termos = super::ofertas::exigencia(world, jogador, clube);
            let termos = super::TermosJogador {
                salario: termos.salario.max(super::Money(k.salario.0 * 11 / 10)),
                ..termos
            };
            out.push(cmd(ComandoMercado::Transferir(Box::new(
                super::Transferencia {
                    jogador,
                    de: Some(clube),
                    para: clube,
                    tipo: super::TipoOferta::Compra,
                    valor: super::Money::ZERO,
                    parcelas: 1,
                    bonus: super::Money::ZERO,
                    revenda_bps: 0,
                    termos,
                },
            ))));
            evento(
                out,
                EventPriority::Feed,
                EventoMercado::Renovado {
                    clube,
                    jogador,
                    anos: termos.anos,
                },
            );
            out.push(cmd(ComandoMercado::Satisfacao(vec![(jogador, nova(15))])));
        }
        (0, TipoPedido::Saida) => {
            out.push(cmd(ComandoMercado::Listar {
                jogador,
                listagem: Some(super::Listagem::AVenda),
            }));
            out.push(cmd(ComandoMercado::Satisfacao(vec![(jogador, nova(10))])));
        }
        (0, TipoPedido::Rescisao) => {
            out.push(cmd(ComandoMercado::Liberar { jogador }));
            evento(
                out,
                EventPriority::Feed,
                EventoMercado::Liberado { clube, jogador },
            );
        }
        (1, _) => {
            let (tipo, dias) = match pedido {
                TipoPedido::Aumento | TipoPedido::Renovacao => (TipoPromessa::Contrato, 60),
                TipoPedido::Saida | TipoPedido::Rescisao => (TipoPromessa::Jogar { jogos: 3 }, 30),
            };
            let Ok(ate) = world.data.add_days(dias) else {
                return;
            };
            out.push(cmd(ComandoMercado::Prometer(Promessa {
                jogador,
                tipo,
                desde: world.data,
                ate,
            })));
            out.push(cmd(ComandoMercado::Satisfacao(vec![(jogador, nova(5))])));
        }
        _ => out.push(cmd(ComandoMercado::Satisfacao(vec![(jogador, nova(-10))]))),
    }
}

/// O pedido que a semana dispara, um por atleta a cada 30 dias.
fn gatilho(
    world: &World,
    clube: ClubId,
    id: PlayerId,
    s: u8,
    jogos: u32,
    jogou: u32,
    rank: usize,
) -> Option<TipoPedido> {
    let r = regras(world);
    let pendente = world
        .mercado
        .itens
        .values()
        .any(|a| matches!(a, Assunto::Pedido { jogador, .. } if *jogador == id));
    let recente = world
        .mercado
        .ultimo_pedido
        .get(&id)
        .is_some_and(|&d| world.data.days_since(d) < 30);
    if pendente || recente {
        return None;
    }
    let k = world.mercado.contratos.get(&id)?;
    let p = world.jogadores.get(id).ok()?;
    let media_salarial = {
        let c = world.clubes.get(clube).ok()?;
        let v: Vec<i64> = c
            .profissionais
            .iter()
            .filter_map(|j| world.mercado.contratos.get(j).map(|k| k.salario.0))
            .collect();
        v.iter().sum::<i64>() / v.len().max(1) as i64
    };
    let joga_bem = p
        .notas_temporada
        .forma_meias_estrelas(5)
        .is_some_and(|n| n >= 14);
    let banco = rank < 11 && jogos >= 4 && jogou == 0;
    if s < r.satisfacao_saida / 2 {
        Some(TipoPedido::Rescisao)
    } else if s < r.satisfacao_saida || banco {
        Some(TipoPedido::Saida)
    } else if joga_bem && k.salario.0 < media_salarial {
        Some(TipoPedido::Aumento)
    } else if s < r.satisfacao_pedido
        && k.dias_restantes(world.data) <= i32::from(r.alertas_meses[0]) * 365 / 12
    {
        Some(TipoPedido::Renovacao)
    } else if s < r.satisfacao_pedido {
        Some(TipoPedido::Aumento)
    } else {
        None
    }
}

/// Story 11.10: as promessas vencidas hoje: cumprida soma, descumprida derruba
/// o atleta e os amigos; um líder insatisfeito espalha a queda ao grupo.
pub(crate) fn promessas(world: &World, out: &mut Vec<Command>) {
    let Some(clube) = clube_do_usuario(world) else {
        return;
    };
    let mut deltas: std::collections::BTreeMap<PlayerId, i32> = Default::default();
    let mut vencidas = Vec::new();
    for (i, pr) in world.mercado.promessas.iter().enumerate() {
        if pr.ate > world.data {
            continue;
        }
        vencidas.push(i);
        let cumprida = match pr.tipo {
            TipoPromessa::Jogar { jogos } => {
                minutos(world, clube, pr.jogador, pr.desde).1 >= u32::from(jogos)
            }
            TipoPromessa::Contrato => world
                .mercado
                .contratos
                .get(&pr.jogador)
                .is_some_and(|k| k.inicio >= pr.desde),
        };
        if cumprida {
            *deltas.entry(pr.jogador).or_default() += 10;
            continue;
        }
        *deltas.entry(pr.jogador).or_default() -= 20;
        for a in amigos(world, clube, pr.jogador) {
            *deltas.entry(a).or_default() -= 5;
        }
        if lideres(world, clube)
            .iter()
            .any(|&l| l == pr.jogador || atual(world, l) < 40)
            && let Ok(c) = world.clubes.get(clube)
        {
            for &id in &c.profissionais {
                *deltas.entry(id).or_default() -= 3;
            }
        }
        evento(
            out,
            EventPriority::Feed,
            EventoMercado::PromessaQuebrada {
                clube,
                jogador: pr.jogador,
            },
        );
    }
    if vencidas.is_empty() {
        return;
    }
    out.push(cmd(ComandoMercado::CumprirPromessas(vencidas)));
    let v = deltas
        .into_iter()
        .map(|(id, d)| (id, (i32::from(atual(world, id)) + d).clamp(0, 100) as u8))
        .collect();
    out.push(cmd(ComandoMercado::Satisfacao(v)));
}

/// FR-63: as estrelas do mundo, revistas no dia 1º de janeiro (e no primeiro
/// dia do jogo): força no limite e reputação (clube da elite
/// ou força bem acima do limite).
pub(crate) fn estrelas(world: &World, out: &mut Vec<Command>) {
    let virada = world.data.month() == 1 && world.data.day() == 1;
    if !virada && world.data != world.data_inicial {
        return;
    }
    let r = regras(world);
    let mut novas = std::collections::BTreeSet::new();
    for (&id, k) in &world.mercado.contratos {
        let Ok(p) = world.jogadores.get(id) else {
            continue;
        };
        let f = financas::forca(world, p);
        let elite = financas::divisao(world, k.clube) <= 2;
        if f >= r.estrela_forca && (elite || f >= r.estrela_forca.saturating_add(6)) {
            novas.insert(id);
        }
    }
    if novas == world.mercado.estrelas {
        return;
    }
    // no primeiro dia a lista nasce calada: o feed não abre com dezenas de
    // "virou estrela"
    let inicio = world.data == world.data_inicial;
    for &id in novas
        .difference(&world.mercado.estrelas)
        .filter(|_| !inicio)
    {
        if let Some(k) = world.mercado.contratos.get(&id) {
            evento(
                out,
                EventPriority::Feed,
                EventoMercado::Estrela {
                    clube: k.clube,
                    jogador: id,
                },
            );
        }
    }
    out.push(cmd(ComandoMercado::Estrelas(novas)));
}

//! Motor puro de mata-mata: sorteio da chave, mandos, agregado sem gol fora e
//! vencedor. Tudo dirigido por [`EliminationDef`]; nada nominal de campeonato.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use uaifoot_rules::{DrawConstraint, EliminationDef, HomeRule, LegMode};

use super::groups::{Origens, por_origem, resolver_entrada_com};
use super::league::tmp_ref;
use crate::competitions::datas_da_fase;
use crate::{
    Agenda, ChaCha8Rng, ClubId, Command, CoreError, Date, FaseId, Fixture, MatchId, MatchResult,
    NewEntity, Ref, Rng, Sampling, SeedTree, SystemTag, TiebreakMode, TipoPartida, World,
};

// `proposito`s de `SystemTag::Sorteio` com `id` = competicao (1 e 2 sao da liga)
/// Potes e pares da primeira rodada.
const PROP_CHAVE: u32 = 3;
/// Mandos de cada rodada.
const PROP_MANDOS_CHAVE: u32 = 4;

/// Tela 82: as datas de cada rodada da chave `fase` na `temporada`, da
/// primeira a final, cada uma com uma data por jogo (ida e, se houver,
/// volta). Valem tambem para as rodadas ainda fechadas: sao as do pack ou,
/// sem elas, as da agenda que a abertura da rodada usa
/// ([`comandos_da_rodada`]).
pub fn datas_das_rodadas(
    world: &World,
    fase: FaseId,
    temporada: u16,
) -> Result<Vec<Vec<Date>>, CoreError> {
    let (def, rodadas) = world.chave_def(fase)?;
    let agenda = if world.fase_def(fase)?.datas().is_empty() {
        // a mesma agenda da `AberturaDeLigas`: as competicoes na temporada
        super::agenda_da_temporada(world, temporada)?
    } else {
        std::borrow::Cow::Owned(Agenda::new())
    };
    let datas = datas_da_fase(world, fase, temporada, &agenda)?;
    Ok(datas
        .chunks(def.jogos.jogos().max(1))
        .take(rodadas)
        .map(<[Date]>::to_vec)
        .collect())
}

/// Uma fase eliminatoria aberta no mundo.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Chave {
    pub temporada: u16,
    /// Em ordem de campanha, o melhor primeiro.
    pub clubes: Vec<ClubId>,
    /// Os confrontos de cada rodada aberta, em ordem de chave.
    pub rodadas: Vec<Vec<Confronto>>,
}

/// Um confronto de jogo unico ou de ida e volta.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Confronto {
    /// Mandante e visitante da ida; a volta inverte.
    pub clubes: [ClubId; 2],
    pub ida: MatchId,
    pub volta: Option<MatchId>,
    pub vencedor: Option<ClubId>,
}

impl Confronto {
    /// A partida que encerra o confronto.
    pub fn decisivo(&self) -> MatchId {
        self.volta.unwrap_or(self.ida)
    }
}

/// Como o `MatchDay` joga uma partida.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Desempate {
    pub tiebreak: TiebreakMode,
    pub prior_aggregate: Option<(u8, u8)>,
    pub campo_neutro: bool,
}

fn invalida<T>(motivo: &'static str) -> Result<T, CoreError> {
    Err(CoreError::InvalidBracket { motivo })
}

/// Exatamente os clubes que a fase pede, em numero par e sem repetir (a potencia
/// de 2 das chaves de varias rodadas e do `pack validate`).
fn check_clubes(def: &EliminationDef, clubes: &[ClubId]) -> Result<(), CoreError> {
    let n = clubes.len();
    // o cruzamento fixo dobra a chave: so fecha numa potencia de 2
    let torto = def.sorteio == DrawConstraint::Seeded && !n.is_power_of_two();
    if n != usize::from(def.clubes()) || n < 2 || !n.is_multiple_of(2) || torto {
        return invalida("a chave precisa de um numero par de clubes, como a fase pede");
    }
    if clubes.iter().collect::<BTreeSet<_>>().len() != n {
        return invalida("clube repetido");
    }
    Ok(())
}

/// Recusa, antes do sorteio, uma chave que o mundo nao sabe disputar: clubes
/// que nao fecham a chave ou nao existem, ou sede neutra sem estadio.
pub(crate) fn check_chave(
    world: &World,
    def: &EliminationDef,
    clubes: &[ClubId],
) -> Result<(), CoreError> {
    check_clubes(def, clubes)?;
    for &clube in clubes {
        world.clubes.get(clube)?;
    }
    if let HomeRule::NeutralVenue { stadium } = &def.mando
        && !world
            .estadios
            .iter()
            .any(|(_, e)| e.origem.as_ref().is_some_and(|o| o.as_str() == stadium))
    {
        return invalida("sede neutra sem estadio no mundo");
    }
    Ok(())
}

fn stream(seed: u64, proposito: u32, data: Date, fase: FaseId) -> ChaCha8Rng {
    SeedTree::stream(
        seed,
        SystemTag::Sorteio,
        proposito,
        data,
        fase.competicao.0,
        Some(fase.fase),
    )
}

/// Fisher-Yates.
pub(super) fn embaralhar(v: &mut [ClubId], rng: &mut impl Rng) -> Result<(), CoreError> {
    for i in (1..v.len()).rev() {
        let n = u32::try_from(i + 1).map_err(|_| CoreError::InvalidRange)?;
        v.swap(i, rng.below(n)? as usize);
    }
    Ok(())
}

/// O par com o clube de melhor campanha primeiro.
fn por_campanha(clubes: &[ClubId], [a, b]: [ClubId; 2]) -> [ClubId; 2] {
    let posicao = |c| clubes.iter().position(|&x| x == c);
    if posicao(b) < posicao(a) {
        [b, a]
    } else {
        [a, b]
    }
}

/// Os confrontos da primeira rodada, em ordem de chave, cada um com o clube de
/// melhor campanha primeiro. `clubes` vem em ordem de campanha; `data` e a do
/// primeiro jogo e ancora o sorteio.
pub fn sortear_chave(
    def: &EliminationDef,
    clubes: &[ClubId],
    seed: u64,
    fase: FaseId,
    data: Date,
) -> Result<Vec<[ClubId; 2]>, CoreError> {
    check_clubes(def, clubes)?;
    let n = clubes.len();
    let mut rng = stream(seed, PROP_CHAVE, data, fase);
    let mut ordem = clubes.to_vec();
    match def.sorteio {
        DrawConstraint::Open => embaralhar(&mut ordem, &mut rng)?,
        DrawConstraint::TwoPots => {
            let (cabecas, outros) = ordem.split_at_mut(n / 2);
            embaralhar(cabecas, &mut rng)?;
            embaralhar(outros, &mut rng)?;
            ordem = cabecas
                .iter()
                .zip(outros.iter())
                .flat_map(|(&a, &b)| [a, b])
                .collect();
        }
        DrawConstraint::Seeded => {
            // dobra a chave: cada posicao `s` ganha o adversario `tamanho - 1 - s`
            let mut posicoes = vec![0];
            while posicoes.len() < n {
                let tamanho = posicoes.len() * 2;
                posicoes = posicoes
                    .iter()
                    .flat_map(|&s| [s, tamanho - 1 - s])
                    .collect();
            }
            ordem = posicoes
                .iter()
                .filter_map(|&s| clubes.get(s).copied())
                .collect();
        }
    }
    Ok(ordem
        .as_chunks()
        .0
        .iter()
        .map(|&par| por_campanha(clubes, par))
        .collect())
}

/// `[mandante, visitante]` da ida a partir de `[melhor, pior]`.
fn mando_da_ida(
    def: &EliminationDef,
    [melhor, pior]: [ClubId; 2],
    rng: &mut impl Rng,
) -> Result<[ClubId; 2], CoreError> {
    let melhor_abre = match (&def.mando, def.jogos) {
        (HomeRule::BetterSeed, LegMode::Single) => true,
        (HomeRule::BetterSeed, LegMode::TwoLegs) => false,
        (HomeRule::Draw | HomeRule::NeutralVenue { .. }, _) => rng.below(2)? == 0,
    };
    Ok(if melhor_abre {
        [melhor, pior]
    } else {
        [pior, melhor]
    })
}

/// Os comandos da proxima rodada de `fase` em `temporada`: os `Create` das
/// partidas, em ordem `(confronto, jogo)`, e o [`Command::AbrirRodada`] que as
/// liga a chave. Vazio se nao ha rodada a abrir: a anterior nao terminou, a
/// fase acabou ou a data do primeiro jogo ja passou.
pub fn comandos_da_rodada(
    world: &World,
    seed: u64,
    fase: FaseId,
    temporada: u16,
    agenda: &Agenda,
) -> Result<Vec<Command>, CoreError> {
    rodada_com(world, &por_origem(world), seed, fase, temporada, agenda)
}

/// [`comandos_da_rodada`] com as [`Origens`] já montadas pela abertura do dia.
pub(crate) fn rodada_com(
    world: &World,
    ids: &Origens<'_>,
    seed: u64,
    fase: FaseId,
    temporada: u16,
    agenda: &Agenda,
) -> Result<Vec<Command>, CoreError> {
    let (def, rodadas) = world.chave_def(fase)?;
    let competicao = &world.competicoes.get(fase.competicao)?.def;
    let atual = world.chaves.get(&fase).filter(|c| c.temporada >= temporada);
    let rodada = atual.map_or(0, |c| c.rodadas.len());
    let pendente = atual
        .and_then(|c| c.rodadas.last())
        .is_some_and(|r| r.iter().any(|c| c.vencedor.is_none()));
    if pendente || rodada >= rodadas {
        return Ok(Vec::new());
    }
    let jogos = def.jogos.jogos();
    let datas: Vec<_> = datas_da_fase(world, fase, temporada, agenda)?
        .into_iter()
        .skip(rodada * jogos)
        .take(jogos)
        .collect();
    let Some(&primeira) = datas.first().filter(|_| datas.len() == jogos) else {
        return invalida("rodada sem data");
    };
    if world.data > primeira {
        return Ok(Vec::new());
    }
    let (clubes, pares) = match atual {
        None => {
            // a origem ainda nao terminou: a fase espera
            let Some(clubes) =
                resolver_entrada_com(world, ids, seed, competicao, &def.entrada, temporada)?
            else {
                return Ok(Vec::new());
            };
            check_chave(world, def, &clubes)?;
            let pares = sortear_chave(def, &clubes, seed, fase, primeira)?;
            (clubes, pares)
        }
        // sem novo sorteio entre rodadas; quem precisar usa uma fase por rodada,
        // ligadas por `EntrySource::FromOutcome`
        Some(c) => {
            let ultima = c.rodadas.last().map_or(&[][..], Vec::as_slice);
            let vencedores: Vec<ClubId> = ultima.iter().filter_map(|c| c.vencedor).collect();
            let pares = vencedores
                .as_chunks()
                .0
                .iter()
                .map(|&par| por_campanha(&c.clubes, par))
                .collect();
            (c.clubes.clone(), pares)
        }
    };
    let mut rng = stream(seed, PROP_MANDOS_CHAVE, primeira, fase);
    // a chave do `TmpRef` continua a numeracao das rodadas anteriores
    let n = clubes.len();
    let mut chave = (n - (n >> rodada)) * jogos;
    let mut commands = Vec::new();
    let mut confrontos = Vec::with_capacity(pares.len());
    for par in pares {
        let [casa, fora] = mando_da_ida(def, par, &mut rng)?;
        let mut refs = Vec::with_capacity(jogos);
        for (&data, (mandante, visitante)) in datas.iter().zip([(casa, fora), (fora, casa)]) {
            let tmp = tmp_ref(fase, chave)?;
            chave += 1;
            refs.push(Ref::Tmp(tmp));
            commands.push(Command::Create {
                tmp,
                entity: NewEntity::Fixture(Fixture {
                    data,
                    mandante,
                    visitante,
                    tipo: TipoPartida::Copa,
                    regras: competicao.regras.clone(),
                    fase: Some(fase),
                    resultado: None,
                    notas: Vec::new(),
                    publico: 0,
                }),
            });
        }
        confrontos.push(refs);
    }
    commands.push(Command::AbrirRodada {
        fase,
        temporada,
        clubes,
        confrontos,
    });
    Ok(commands)
}

/// Gols de cada clube na soma dos jogos, na ordem dos clubes da ida. Gol fora
/// de casa vale o mesmo que em casa.
pub fn agregado(ida: &MatchResult, volta: Option<&MatchResult>) -> [u16; 2] {
    let (a, b) = volta.map_or((0, 0), |v| (v.gols_visitante, v.gols_mandante));
    [
        u16::from(ida.gols_mandante) + u16::from(a),
        u16::from(ida.gols_visitante) + u16::from(b),
    ]
}

/// Quem avanca: o vencedor que o jogo decisivo aponta (penaltis ou W.O., que
/// prevalece sobre o placar) ou, sem ele, o maior agregado. `clubes` sao o
/// mandante e o visitante da ida.
pub fn resolve_tie(
    clubes: [ClubId; 2],
    ida: &MatchResult,
    volta: Option<&MatchResult>,
) -> Result<ClubId, CoreError> {
    let apontado = volta.unwrap_or(ida).vencedor_desempate;
    if let Some(vencedor) = apontado.filter(|v| clubes.contains(v)) {
        return Ok(vencedor);
    }
    let [a, b] = agregado(ida, volta);
    match a.cmp(&b) {
        std::cmp::Ordering::Greater => Ok(clubes[0]),
        std::cmp::Ordering::Less => Ok(clubes[1]),
        std::cmp::Ordering::Equal => invalida("empate sem vencedor nos penaltis"),
    }
}

fn resultado(world: &World, partida: MatchId) -> Result<&MatchResult, CoreError> {
    world
        .partidas
        .get(partida)?
        .resultado
        .as_ref()
        .ok_or(CoreError::MatchNotFinished)
}

/// O vencedor do confronto ainda aberto, na rodada corrente da `fase`, que
/// `partida` decide.
pub(crate) fn apurar_confronto(
    world: &World,
    fase: FaseId,
    partida: MatchId,
) -> Result<ClubId, CoreError> {
    let confronto = world
        .chaves
        .get(&fase)
        .and_then(|c| c.rodadas.last())
        .and_then(|r| r.iter().find(|c| c.decisivo() == partida))
        .filter(|c| c.vencedor.is_none())
        .ok_or(CoreError::InvalidBracket {
            motivo: "a partida nao decide um confronto aberto",
        })?;
    let volta = confronto.volta.map(|id| resultado(world, id)).transpose()?;
    resolve_tie(confronto.clubes, resultado(world, confronto.ida)?, volta)
}

/// Desempate, agregado anterior e campo neutro de uma partida do calendario. A
/// ida de um confronto de dois jogos aceita o empate; a volta exige o resultado
/// da ida.
pub fn desempate_da_partida(
    world: &World,
    partida: MatchId,
    fixture: &Fixture,
) -> Result<Desempate, CoreError> {
    let Some(fase) = fixture.fase else {
        return Ok(Desempate::default());
    };
    let Some((def, _)) = world.fase_def(fase)?.eliminatoria() else {
        return Ok(Desempate::default());
    };
    let confronto = world
        .chaves
        .get(&fase)
        .and_then(|c| {
            c.rodadas
                .iter()
                .flatten()
                .find(|c| c.ida == partida || c.volta == Some(partida))
        })
        .ok_or(CoreError::InvalidBracket {
            motivo: "partida fora da chave",
        })?;
    let mut desempate = Desempate {
        campo_neutro: matches!(def.mando, HomeRule::NeutralVenue { .. }),
        ..Desempate::default()
    };
    if partida == confronto.decisivo() {
        desempate.tiebreak = TiebreakMode::PenaltiesOnly;
        if confronto.volta.is_some() {
            let ida = resultado(world, confronto.ida)?;
            // na volta o visitante da ida e o mandante
            desempate.prior_aggregate = Some((ida.gols_visitante, ida.gols_mandante));
        }
    }
    Ok(desempate)
}

#[cfg(test)]
mod tests;

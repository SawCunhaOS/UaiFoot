//! Competicoes de selecoes sobre o motor generico: cada selecao entra no
//! mundo como um [`Club`] com `selecao: Some(nacao)` (as `CompetitionDef`s a
//! citam pelo `id` da nacao no pack), e as datas FIFA sem jogo de competicao
//! viram amistosos.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use uaifoot_rules::{Familiarity, FifaWindow};

use super::generation::{COTA, SETORES};
use crate::{
    Club, ClubId, Coach, CoachId, Command, Controle, CoreError, Date, Fixture, NationDef,
    NewEntity, PlayerId, Sampling, SeedTree, SystemTag, TipoPartida, TmpRef, Uniforme, World,
    agenda_do_mundo, forca_efetiva_posicao,
};

/// `proposito` do stream que nomeia o tecnico de cada selecao.
const PROPOSITO_TECNICO: u32 = 3;
/// `proposito` do sorteio do acordo de trocas de cada amistoso.
const PROPOSITO_ACORDO: u32 = 20;
/// Chance de os dois lados acordarem o limite ampliado de trocas.
const ACORDO_BPS: u16 = 5_000;
/// Os `TmpRef` dos amistosos tem o bit alto ligado; os das fases de
/// competicao ficam abaixo de `1 << 32`.
const TMP_AMISTOSO: u32 = 1 << 31;

/// Cria, para cada nacao de `nations`, a selecao: um tecnico da IA e um elenco
/// com os melhores atletas da nacao (clubes e exterior) pela cota de cada
/// setor. Roda no `new_game`, depois da geracao dos atletas do exterior; o
/// estadio e o do primeiro registro (as selecoes nao tem casa).
// ponytail: o atleta de clube convocado continua no elenco do clube; a
// convocacao e o desfalque entram na Story 5.5
pub fn register_national_teams(
    world: &mut World,
    nations: &[NationDef],
    seed: u64,
) -> Result<(), CoreError> {
    let mut ordenadas: Vec<&NationDef> = nations.iter().collect();
    ordenadas.sort_by_key(|n| n.nacao);
    if ordenadas.is_empty() {
        return Ok(());
    }
    let (estadio, _) = world
        .estadios
        .iter()
        .next()
        .ok_or(CoreError::InvalidRange)?;
    // os jogadores nao mudam no laco: um ranking so para todas as selecoes
    let ranking = ranking(world, |_| true);
    for def in ordenadas {
        let nacao = world.selecoes.get(def.nacao)?.clone();
        let mut rng = SeedTree::stream(
            seed,
            SystemTag::GeracaoInicial,
            PROPOSITO_TECNICO,
            world.data,
            def.nacao.0,
            None,
        );
        let nome = |lista: &[String], rng: &mut _| -> Result<String, CoreError> {
            let i = Sampling::below(
                rng,
                u32::try_from(lista.len()).map_err(|_| CoreError::InvalidRange)?,
            )?;
            lista
                .get(i as usize)
                .cloned()
                .ok_or(CoreError::InvalidRange)
        };
        let nome_tecnico = format!(
            "{} {}",
            nome(&def.nomes, &mut rng)?,
            nome(&def.sobrenomes, &mut rng)?
        );
        let tecnico = CoachId(world.ids.coach);
        let coach = Coach {
            origem: None,
            nome: world.nomes.intern(&nome_tecnico)?,
            pais: def.nacao,
            tatica: 10,
            controle: Controle::Ia,
            ficha: None,
            reputacao: 0,
            objetivo_selecao: None,
            fidelidade: 10_000,
            salario_mercado: Default::default(),
            ranking: Default::default(),
        };
        world.tecnicos.insert(tecnico, coach)?;
        world.ids.coach = world
            .ids
            .coach
            .checked_add(1)
            .ok_or(CoreError::InvalidRange)?;

        let profissionais = elenco(&ranking, def.nacao);
        let club = Club {
            origem: nacao.origem.clone(),
            nome: nacao.nome,
            pais: def.nacao,
            estadio,
            uniformes: vec![Uniforme {
                camisa: nacao.cores.primaria.clone(),
                calcao: nacao.cores.secundaria.clone(),
                meiao: nacao.cores.primaria.clone(),
            }],
            cores: nacao.cores,
            tecnico,
            profissionais,
            juniores: Vec::new(),
            escalacao: None,
            numeracao: Default::default(),
            estado: None,
            regiao: None,
            fator_publico_bps: 0,
            selecao: Some(def.nacao),
            rivais: Vec::new(),
        };
        let id = ClubId(world.ids.club);
        world.clubes.insert(id, club)?;
        world.ids.club = world
            .ids
            .club
            .checked_add(1)
            .ok_or(CoreError::InvalidRange)?;
    }
    Ok(())
}

/// Os atletas em atividade com posicao natural, por `(nacao, setor)`, do mais
/// forte ao mais fraco; empate, o menor ID.
type Ranking = BTreeMap<(crate::NationId, crate::Setor), Vec<PlayerId>>;

/// Os melhores da nacao em cada setor, ate a cota; empate, o menor ID.
fn elenco(ranking: &Ranking, nacao: crate::NationId) -> Vec<PlayerId> {
    let mut escolhidos = Vec::new();
    for (n, &(setor, _)) in SETORES.iter().enumerate() {
        let ids = ranking.get(&(nacao, setor)).map_or(&[][..], Vec::as_slice);
        escolhidos.extend(ids.iter().take(COTA[n] as usize));
    }
    escolhidos.sort();
    escolhidos
}

/// O [`Ranking`] dos atletas que passam em `filtro`, numa so varredura dos
/// jogadores: com 291 mil atletas no pack full, varrer o mundo por selecao e
/// setor era o grosso do `register_national_teams`.
fn ranking(world: &World, filtro: impl Fn(&crate::Player) -> bool) -> Ranking {
    let mut grupos: BTreeMap<_, Vec<(Reverse<u16>, PlayerId)>> = BTreeMap::new();
    for (id, p) in world.jogadores.iter() {
        if p.aposentado || !filtro(p) {
            continue;
        }
        let Some(setor) = p.setor() else {
            continue;
        };
        let Some((&posicao, _)) = p.posicoes.iter().find(|&(_, &f)| f == Familiarity::Natural)
        else {
            continue;
        };
        let forca = forca_efetiva_posicao(p, posicao, &world.regras_jogadores);
        grupos
            .entry((p.pais, setor))
            .or_default()
            .push((Reverse(forca), id));
    }
    grupos
        .into_iter()
        .map(|(chave, mut v)| {
            v.sort();
            (chave, v.into_iter().map(|(_, id)| id).collect())
        })
        .collect()
}

/// Quem entra no elenco da selecao `nacao` no lugar de um atleta do `setor`
/// que se aposentou: o melhor do setor que ainda nao esta em `elenco`. Sem
/// isso as selecoes da IA, que nao convocam, minguam a cada virada ate nao
/// terem o minimo das Leis, e as partidas delas ficam sem resultado.
pub(crate) fn substituto(
    world: &World,
    nacao: crate::NationId,
    setor: crate::Setor,
    elenco: &[PlayerId],
) -> Option<PlayerId> {
    ranking(world, |p| p.pais == nacao && p.setor() == Some(setor))
        .remove(&(nacao, setor))?
        .into_iter()
        .find(|id| !elenco.contains(id))
}

/// Os `Create` dos amistosos da `window` na temporada do mundo: as selecoes
/// livres, em ordem de `ClubId`, formam pares vizinhos e cada par joga no
/// primeiro dia da janela em que os dois nao tem jogo (de competicao ou
/// amistoso). Um par sem dia livre fica sem jogo. O limite de trocas de cada
/// amistoso (padrao ou ampliado) e sorteado com `seed` e gravado no tipo.
pub fn schedule_fifa_window_fixtures(world: &World, window: FifaWindow, seed: u64) -> Vec<Command> {
    let Ok(temporada) = u16::try_from(world.data.year()) else {
        return Vec::new();
    };
    let dia = |d: uaifoot_rules::DiaDoAno| Date::new(i32::from(temporada), d.mes, d.dia).ok();
    let (Some(inicio), Some(fim)) = (dia(window.start), dia(window.end)) else {
        return Vec::new();
    };
    let Ok(agenda) = agenda_do_mundo(world, temporada) else {
        return Vec::new();
    };
    let Some(regras) = world.regras.keys().next().cloned() else {
        return Vec::new();
    };
    let selecoes: Vec<(ClubId, &Club)> = world
        .clubes
        .iter()
        .filter(|(_, c)| c.selecao.is_some())
        .collect();
    // dias ocupados por selecao: fixtures ja criados e datas da agenda
    let ocupado = |data: Date, id: ClubId, club: &Club| -> bool {
        let origem = club.origem.as_ref().map(|o| o.as_str());
        world
            .partidas
            .iter()
            .any(|(_, f)| f.data == data && (f.mandante == id || f.visitante == id))
            || agenda.iter().any(|(_, fase)| {
                fase.datas.contains(&data) && origem.is_some_and(|o| fase.clubes.contains(o))
            })
    };
    let mut livres = selecoes.iter().filter(|(id, club)| {
        // so as que tem algum dia livre na janela
        dias(inicio, fim).any(|d| !ocupado(d, *id, club))
    });
    let mut commands = Vec::new();
    while let (Some(&(a, club_a)), Some(&(b, club_b))) = (livres.next(), livres.next()) {
        let Some(data) =
            dias(inicio, fim).find(|&d| !ocupado(d, a, club_a) && !ocupado(d, b, club_b))
        else {
            continue;
        };
        let Ok(chave) = u32::try_from(commands.len()) else {
            break;
        };
        let acordo = SeedTree::stream(seed, SystemTag::Sorteio, PROPOSITO_ACORDO, data, a.0, None)
            .chance_bps(ACORDO_BPS)
            .unwrap_or(false);
        commands.push(Command::Create {
            tmp: TmpRef(TMP_AMISTOSO | chave),
            entity: NewEntity::Fixture(Fixture {
                data,
                mandante: a,
                visitante: b,
                tipo: if acordo {
                    TipoPartida::AmistosoSelecaoComAcordo
                } else {
                    TipoPartida::AmistosoSelecao
                },
                regras: regras.clone(),
                fase: None,
                resultado: None,
                notas: Vec::new(),
                publico: 0,
            }),
        });
    }
    commands
}

fn dias(inicio: Date, fim: Date) -> impl Iterator<Item = Date> {
    std::iter::successors(Some(inicio), move |d| {
        d.add_days(1).ok().filter(|&n| n <= fim)
    })
}

/// O limite de trocas de um jogo: o de amistoso de selecao (padrao ou, com
/// acordo, ampliado) so vale nesses amistosos; o resto segue o oficial.
pub fn limite_de_trocas(tipo: TipoPartida) -> crate::LimiteTrocas {
    match tipo {
        TipoPartida::AmistosoSelecao => crate::LimiteTrocas::AmistosoSelecao,
        TipoPartida::AmistosoSelecaoComAcordo => crate::LimiteTrocas::AmistosoSelecaoComAcordo,
        _ => crate::LimiteTrocas::Oficial,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::match_sim::tests::world;
    use crate::{NationId, Setor};
    use uaifoot_rules::Position;

    /// A varredura de antes do indice, so para comparar.
    fn candidatos_antigos(world: &World, nacao: NationId, setor: Setor) -> Vec<PlayerId> {
        let mut v: Vec<(Reverse<u16>, PlayerId)> = world
            .jogadores
            .iter()
            .filter(|(_, p)| p.pais == nacao && !p.aposentado && p.setor() == Some(setor))
            .filter_map(|(id, p)| {
                let (&posicao, _) = p
                    .posicoes
                    .iter()
                    .find(|&(_, &f)| f == Familiarity::Natural)?;
                Some((
                    Reverse(forca_efetiva_posicao(p, posicao, &world.regras_jogadores)),
                    id,
                ))
            })
            .collect();
        v.sort();
        v.into_iter().map(|(_, id)| id).collect()
    }

    /// Tres nacoes, os quatro setores, aposentados, atletas sem posicao
    /// natural e forcas repetidas (desempate pelo ID).
    fn mundo_misturado() -> Result<World, CoreError> {
        let mut w = world()?;
        let ids: Vec<PlayerId> = w.jogadores.iter().map(|(id, _)| id).collect();
        for (i, id) in ids.into_iter().enumerate() {
            let p = w.jogadores.get_mut(id)?;
            p.pais = NationId(u32::try_from(i % 3).map_err(|_| CoreError::InvalidRange)?);
            p.aposentado = i % 7 == 0;
            p.atributos.tecnicos.passe =
                u8::try_from(40 + i % 5).map_err(|_| CoreError::InvalidRange)?;
            let posicao = [Position::Gol, Position::Zag, Position::Mc, Position::Ca][i % 4];
            let f = if i % 11 == 0 {
                Familiarity::Adaptado
            } else {
                Familiarity::Natural
            };
            p.posicoes = [(posicao, f)].into();
        }
        Ok(w)
    }

    #[test]
    fn o_indice_ordena_como_a_varredura_antiga() -> Result<(), CoreError> {
        let w = mundo_misturado()?;
        let indice = ranking(&w, |_| true);
        for n in 0..3 {
            for &(setor, _) in &SETORES {
                let antigo = candidatos_antigos(&w, NationId(n), setor);
                let novo = indice
                    .get(&(NationId(n), setor))
                    .cloned()
                    .unwrap_or_default();
                assert_eq!(novo, antigo, "nacao {n} setor {setor:?}");
                // o substituto pula quem ja esta no elenco
                let elenco: Vec<PlayerId> = antigo.iter().take(2).copied().collect();
                assert_eq!(
                    substituto(&w, NationId(n), setor, &elenco),
                    antigo.get(2).copied()
                );
            }
        }
        Ok(())
    }
}

//! A tela Elenco: profissionais e juniores com forca, estado e situacao.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use uaifoot_core::rules::{Familiarity, PotentialBand};
use uaifoot_core::{
    ClubId, Player, PlayerId, Setor, SimState, World, apto, escalacao_prevista,
    forca_efetiva_posicao, numeracao_prevista,
};

use crate::dto::{PotentialBandDto, SquadPlayerDto, SquadStatusDto, SquadView};
use crate::views::career::sector_dto;
use crate::views::home::contrato_de_clube;
use crate::{EngineError, Position};

/// O elenco do clube do usuario; vazio sem sessao ou sem clube.
pub fn squad_dto(state: Option<&SimState>) -> Result<SquadView, EngineError> {
    match state.and_then(|s| Some((&s.world, contrato_de_clube(&s.world)?.0))) {
        Some((world, clube)) => squad_view(world, clube),
        None => Ok(SquadView::default()),
    }
}

/// Projeta o elenco do clube na data atual do mundo.
pub fn squad_view(world: &World, clube: ClubId) -> Result<SquadView, EngineError> {
    let club = world.clubes.get(clube)?;
    let numeracao = numeros_exibidos(world, clube)?;
    let regras = world
        .regras
        .get("padrao")
        .or_else(|| world.regras.values().next());
    let min_jogos = regras.map_or(10, |r| r.notas.min_jogos_media_temporada);
    let rodizio = regras.map_or(0, |r| r.tatica.condicao_rodizio);
    let amarelos = regras.map_or(0, |r| r.leis.amarelos_suspensao);
    // o capitao da escalacao definida, inclusive a que ainda esta na fila
    let capitao = escalacao_prevista(world, clube)?.map(|e| e.captain);
    let project = |ids: &[PlayerId], junior: bool| -> Result<Vec<SquadPlayerDto>, EngineError> {
        let mut list = Vec::with_capacity(ids.len());
        for &id in ids {
            let player = world.jogadores.get(id)?;
            let posicao = posicao_principal(world, player);
            let forca = forca_efetiva_posicao(player, posicao, &world.regras_jogadores);
            let estado = &player.estado;
            let tired = estado.condicao < rodizio;
            let contrato = world.mercado.contratos.get(&id);
            list.push(SquadPlayerDto {
                id: id.0,
                shirt_number: numeracao.get(&id).copied(),
                pos: format!("{posicao:?}").to_uppercase(),
                // o setor da mesma posicao, mesmo sem nenhuma natural
                sector: sector_dto(Setor::natural(&BTreeMap::from([(
                    posicao,
                    Familiarity::Natural,
                )]))),
                name: world.nomes.get(player.nome)?.to_owned(),
                is_captain: capitao == Some(id),
                traits: player.caracteristicas.iter().map(|t| t.0.clone()).collect(),
                age: player.idade_em(world.data),
                // de pontos-base para `0..=100`, ao inteiro mais proximo
                overall: ((forca + 50) / 100) as u8,
                avg_rating_tenths: player
                    .notas_temporada
                    .media_centesimos(min_jogos)
                    .map(|c| (c + 5) / 10),
                condition: estado.condicao,
                tired,
                morale: estado.moral,
                status_tag: status_tag(world, player, rodizio, amarelos),
                potential_band: junior.then(|| potential_band(world, player)),
                salary: contrato.map(|k| crate::dto::MoneyCents(k.salario.0)),
                contract_end: contrato.map(|k| crate::dto::format_date(k.fim)),
                satisfaction: uaifoot_core::mercado::satisfacao(world, id),
                star: uaifoot_core::mercado::estrela(world, id),
            });
        }
        list.sort_by_key(|p| (p.sector as u8, Reverse(p.overall), p.id));
        Ok(list)
    };
    Ok(SquadView {
        club_id: Some(clube.0),
        club_name: Some(world.nomes.get(club.nome)?.to_owned()),
        professionals: project(&club.profissionais, false)?,
        youth: project(&club.juniores, true)?,
        entrosamento: Some(uaifoot_core::gestao::entrosamento::valor(world, clube)),
    })
}

/// A situacao do atleta na data do mundo; a mais grave vence.
pub(crate) fn status_tag(
    world: &World,
    player: &Player,
    rodizio: u8,
    amarelos: u8,
) -> SquadStatusDto {
    let estado = &player.estado;
    if estado.lesao > 0 {
        SquadStatusDto::Lesionado { dias: estado.lesao }
    } else if estado.suspensao > 0 {
        SquadStatusDto::Suspenso {
            jogos: estado.suspensao,
        }
    } else if estado.condicao < rodizio && apto(player, world.data) {
        SquadStatusDto::Duvida
    } else if pendurado(estado.amarelos, amarelos) {
        SquadStatusDto::Pendurado
    } else {
        SquadStatusDto::Apto
    }
}

/// Pendurado: tem amarelo e mais um o leva ao `limite` das regras
/// (`leis.amarelos_suspensao`).
pub(crate) const fn pendurado(amarelos: u8, limite: u8) -> bool {
    amarelos > 0 && amarelos.saturating_add(1) >= limite
}

/// A faixa qualitativa; o potencial numerico nao sai do motor.
pub(crate) fn potential_band(world: &World, player: &Player) -> PotentialBandDto {
    match world.regras_jogadores.faixa_potencial(player.potencial) {
        PotentialBand::Medio => PotentialBandDto::Medio,
        PotentialBand::Alto => PotentialBandDto::Alto,
        PotentialBand::MuitoAlto => PotentialBandDto::MuitoAlto,
    }
}

/// A primeira posicao natural; sem nenhuma, a de maior forca.
/// A numeracao para mostrar: a gravada (com a fila) e, para quem nao tem
/// camisa, a menor livre, profissionais por posicao principal e depois os
/// juniores. So apresentacao: nada disso vai para o estado.
pub(crate) fn numeros_exibidos(
    world: &World,
    clube: ClubId,
) -> Result<BTreeMap<PlayerId, u8>, EngineError> {
    let club = world.clubes.get(clube)?;
    let mut numeros = numeracao_prevista(world, clube)?;
    let mut sem: Vec<(bool, Position, PlayerId)> = Vec::new();
    for (junior, ids) in [(false, &club.profissionais), (true, &club.juniores)] {
        for &id in ids {
            if !numeros.contains_key(&id) {
                let pos = posicao_principal(world, world.jogadores.get(id)?);
                sem.push((junior, pos, id));
            }
        }
    }
    sem.sort();
    let mut livres = (1..=99u8)
        .filter(|n| !numeros.values().any(|v| v == n))
        .collect::<Vec<_>>();
    livres.reverse();
    for (_, _, id) in sem {
        let Some(n) = livres.pop() else { break };
        numeros.insert(id, n);
    }
    Ok(numeros)
}

pub(crate) fn posicao_principal(world: &World, player: &Player) -> Position {
    player
        .posicoes
        .iter()
        .find(|&(_, &f)| f == Familiarity::Natural)
        .map(|(&p, _)| p)
        .or_else(|| {
            Position::ALL
                .into_iter()
                .max_by_key(|&p| forca_efetiva_posicao(player, p, &world.regras_jogadores))
        })
        .unwrap_or(Position::Mc)
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use uaifoot_core::{Command, Ref, UserCommand, apply};

    use super::*;
    use crate::dto::{
        ModoJogoDto, NewGameRequest, UserCommandDto, ViewKey, apply_user_command_dto,
        serialize_view,
    };
    use crate::novo_jogo::new_game_from_request;
    use crate::tests::sample_game;
    use crate::views::career::PlayerSectorDto;
    use crate::{player_view, tactics_view};

    #[test]
    fn squad_projects_ratings_status_and_youth_potential() -> Result<(), Box<dyn Error>> {
        let mut world = sample_game()?.sim_state().world.clone();
        let clube = ClubId(0);
        let ids = world.clubes.get(clube)?.profissionais.clone();
        let [p0, p1, p2, p3, ..] = ids[..] else {
            return Err("elenco curto".into());
        };
        // 10 notas: 5 de 14 e 5 de 17 meias estrelas, media 7,75
        for i in 0..10 {
            apply(
                &mut world,
                Command::RegistrarNotaJogador {
                    jogador: Ref::Id(p0),
                    half_stars: Some(if i < 5 { 14 } else { 17 }),
                    craque: false,
                },
            )?;
        }
        assert_eq!(player_view(&world, p0)?.media_temporada, Some(7.75));
        let amanha = world.data.add_days(1)?;
        apply(
            &mut world,
            Command::Lesionar {
                jogador: Ref::Id(p0),
                dias: 4,
                desde: amanha,
            },
        )?;
        apply(
            &mut world,
            Command::Suspender {
                jogador: Ref::Id(p1),
                jogos: 2,
                desde: amanha,
            },
        )?;
        world.jogadores.get_mut(p2)?.estado.condicao = 40;
        world.jogadores.get_mut(p3)?.estado.condicao = 90;
        world.jogadores.get_mut(p3)?.estado.amarelos = 2;

        let view = squad_view(&world, clube)?;
        let linha = |id: PlayerId| {
            view.professionals
                .iter()
                .find(|p| p.id == id.0)
                .ok_or("jogador ausente")
        };
        assert_eq!(linha(p0)?.avg_rating_tenths, Some(78));
        assert_eq!(linha(p0)?.status_tag, SquadStatusDto::Lesionado { dias: 4 });
        assert_eq!(linha(p1)?.status_tag, SquadStatusDto::Suspenso { jogos: 2 });
        assert_eq!(linha(p1)?.avg_rating_tenths, None);
        assert_eq!(linha(p2)?.status_tag, SquadStatusDto::Duvida);
        assert!(linha(p2)?.tired);
        assert_eq!(linha(p3)?.status_tag, SquadStatusDto::Pendurado);
        assert!(
            view.professionals
                .iter()
                .all(|p| p.potential_band.is_none())
        );
        assert!(!view.youth.is_empty());
        assert!(view.youth.iter().all(|p| p.potential_band.is_some()));
        assert!(view.professionals.iter().any(|p| p.pos == "GOL"));
        Ok(())
    }

    /// Item 14 da 4.3: o elenco traz o entrosamento do clube, neutro sem
    /// registro.
    #[test]
    fn squad_traz_o_entrosamento_do_clube() -> Result<(), Box<dyn Error>> {
        let mut world = sample_game()?.sim_state().world.clone();
        let clube = ClubId(0);
        assert_eq!(squad_view(&world, clube)?.entrosamento, Some(50));
        world.gestao.entrosamento.insert(
            clube,
            uaifoot_core::gestao::entrosamento::Entrosamento {
                valor: 80,
                onze: Vec::new(),
                ausencias: Vec::new(),
            },
        );
        assert_eq!(squad_view(&world, clube)?.entrosamento, Some(80));
        assert_eq!(squad_dto(None)?.entrosamento, None);
        Ok(())
    }

    #[test]
    fn player_view_form_ignores_unrated_games_and_injury_starts_on_its_date()
    -> Result<(), Box<dyn Error>> {
        let mut world = sample_game()?.sim_state().world.clone();
        let ids = world.clubes.get(ClubId(0))?.profissionais.clone();
        let [p0, p1, ..] = ids[..] else {
            return Err("elenco curto".into());
        };
        // "s/n" no meio nao conta: media 16 meias estrelas = 8.0
        for half_stars in [Some(14), None, Some(18)] {
            apply(
                &mut world,
                Command::RegistrarNotaJogador {
                    jogador: Ref::Id(p0),
                    half_stars,
                    craque: false,
                },
            )?;
        }
        let hoje = world.data;
        for (id, desde) in [(p0, hoje.add_days(1)?), (p1, hoje)] {
            apply(
                &mut world,
                Command::Lesionar {
                    jogador: Ref::Id(id),
                    dias: 4,
                    desde,
                },
            )?;
        }
        let pv = player_view(&world, p0)?;
        assert_eq!(pv.forma_estrelas, Some(8.0));
        // lesao que comeca em D+1 ainda deixa jogar em D
        assert!(pv.disponivel);
        assert!(!player_view(&world, p1)?.disponivel);
        Ok(())
    }

    #[test]
    fn squad_marks_the_captain_of_the_saved_or_newer_queued_lineup() -> Result<(), Box<dyn Error>> {
        let mut world = sample_game()?.sim_state().world.clone();
        let clube = ClubId(0);
        let capitaes = |world: &World| -> Result<Vec<u32>, EngineError> {
            let view = squad_view(world, clube)?;
            Ok(view
                .professionals
                .iter()
                .chain(&view.youth)
                .filter(|p| p.is_captain)
                .map(|p| p.id)
                .collect())
        };
        assert!(capitaes(&world)?.is_empty());
        let mut escalacao = tactics_view(&world, clube, "padrao", None)?
            .automatica
            .ok_or("sem XI")?;
        let [a, b] = [1, 2].map(|i| escalacao.starters[i].jogador);
        escalacao.captain = a;
        world.clubes.get_mut(clube)?.escalacao = Some(escalacao.clone());
        assert_eq!(capitaes(&world)?, [a.0]);
        escalacao.captain = b;
        world
            .comandos_do_usuario
            .push(UserCommand::DefinirEscalacao { clube, escalacao });
        assert_eq!(capitaes(&world)?, [b.0]);
        Ok(())
    }

    #[test]
    fn squad_status_priority_and_minimum_rated_games() -> Result<(), Box<dyn Error>> {
        let mut world = sample_game()?.sim_state().world.clone();
        let clube = ClubId(0);
        assert_eq!(world.conjunto("padrao")?.leis.amarelos_suspensao, 3);
        let ids = world.clubes.get(clube)?.profissionais.clone();
        let [p0, p1, p2, ..] = ids[..] else {
            return Err("elenco curto".into());
        };
        let estado = &mut world.jogadores.get_mut(p0)?.estado;
        (estado.lesao, estado.suspensao) = (3, 1);
        let estado = &mut world.jogadores.get_mut(p1)?.estado;
        (estado.condicao, estado.amarelos) = (40, 2);
        let estado = &mut world.jogadores.get_mut(p2)?.estado;
        (estado.condicao, estado.amarelos) = (90, 1);
        for _ in 0..9 {
            apply(
                &mut world,
                Command::RegistrarNotaJogador {
                    jogador: Ref::Id(p2),
                    half_stars: Some(14),
                    craque: false,
                },
            )?;
        }
        let view = squad_view(&world, clube)?;
        let linha = |id: PlayerId| {
            view.professionals
                .iter()
                .find(|p| p.id == id.0)
                .ok_or("jogador ausente")
        };
        assert_eq!(linha(p0)?.status_tag, SquadStatusDto::Lesionado { dias: 3 });
        assert_eq!(linha(p1)?.status_tag, SquadStatusDto::Duvida);
        assert_eq!(linha(p2)?.status_tag, SquadStatusDto::Apto);
        assert_eq!(linha(p2)?.avg_rating_tenths, None);
        Ok(())
    }

    #[test]
    fn squad_derives_position_sector_and_strength_and_orders_rows() -> Result<(), Box<dyn Error>> {
        let mut world = sample_game()?.sim_state().world.clone();
        let clube = ClubId(0);
        let ids = world.clubes.get(clube)?.profissionais.clone();
        let [p0, p1, p2, ..] = ids[..] else {
            return Err("elenco curto".into());
        };
        let mut preparar = |id, posicao, familiaridade, valor: u8| -> Result<(), EngineError> {
            let p = world.jogadores.get_mut(id)?;
            p.posicoes = BTreeMap::from([(posicao, familiaridade)]);
            let a = &mut p.atributos;
            for atributo in [
                &mut a.tecnicos.finalizacao,
                &mut a.tecnicos.passe,
                &mut a.tecnicos.drible,
                &mut a.tecnicos.cruzamento,
                &mut a.tecnicos.desarme,
                &mut a.tecnicos.cabeceio,
                &mut a.fisicos.velocidade,
                &mut a.fisicos.resistencia,
                &mut a.fisicos.forca,
                &mut a.mentais.posicionamento,
                &mut a.mentais.decisao,
                &mut a.mentais.lideranca,
                &mut a.mentais.temperamento,
                &mut a.goleiro.reflexo,
                &mut a.goleiro.posicionamento,
                &mut a.goleiro.saida_do_gol,
            ] {
                *atributo = valor;
            }
            Ok(())
        };
        // sem posicao natural: vale a mais forte (a adaptada, -10%)
        preparar(p0, Position::Zag, Familiarity::Adaptado, 70)?;
        preparar(p1, Position::Gol, Familiarity::Natural, 99)?;
        preparar(p2, Position::Gol, Familiarity::Natural, 99)?;

        let view = squad_view(&world, clube)?;
        let linha = view
            .professionals
            .iter()
            .find(|p| p.id == p0.0)
            .ok_or("jogador ausente")?;
        assert_eq!(
            (linha.pos.as_str(), linha.sector, linha.overall),
            ("ZAG", PlayerSectorDto::Defesa, 63)
        );
        // empate de setor e forca: o menor id primeiro
        let primeiros: Vec<u32> = view.professionals.iter().take(2).map(|p| p.id).collect();
        assert_eq!(primeiros, [p1.0.min(p2.0), p1.0.max(p2.0)]);
        let chaves: Vec<_> = view
            .professionals
            .iter()
            .map(|p| (p.sector as u8, Reverse(p.overall), p.id))
            .collect();
        assert!(chaves.is_sorted(), "{chaves:?}");
        Ok(())
    }

    #[test]
    fn todo_jogador_tem_numero_unico_e_o_gravado_vale() -> Result<(), Box<dyn Error>> {
        let mut world = sample_game()?.sim_state().world.clone();
        let clube = ClubId(0);
        let primeiro = world.clubes.get(clube)?.profissionais[0];
        world.clubes.get_mut(clube)?.numeracao.insert(primeiro, 1);
        let view = squad_view(&world, clube)?;
        let mut nums: Vec<u8> = view
            .professionals
            .iter()
            .chain(&view.youth)
            .map(|p| p.shirt_number.ok_or("sem numero"))
            .collect::<Result<_, _>>()?;
        let total = nums.len();
        nums.sort_unstable();
        nums.dedup();
        assert_eq!(nums.len(), total, "numero repetido");
        let gravado = view.professionals.iter().find(|p| p.id == primeiro.0);
        assert_eq!(gravado.and_then(|p| p.shirt_number), Some(1));
        Ok(())
    }

    #[test]
    fn squad_command_swaps_the_queued_numbers_of_the_user_club() -> Result<(), Box<dyn Error>> {
        let mut session = sample_game()?;
        // sem clube: view vazia e comando recusado
        assert_eq!(squad_dto(Some(session.sim_state()))?, SquadView::default());
        let numerar = |s: &mut crate::GameSession, player_id, numero| {
            apply_user_command_dto(s, UserCommandDto::DefinirNumero { player_id, numero })
        };
        assert!(matches!(
            numerar(&mut session, 0, 10),
            Err(crate::EngineError::Core(
                uaifoot_core::CoreError::AcaoInvalida {
                    motivo: "sem clube"
                }
            ))
        ));

        let (pack, _) = crate::build_pack(&crate::tests::sample_files()?)?;
        let mut session = new_game_from_request(
            &pack,
            &NewGameRequest {
                pack_id: "mini".to_owned(),
                seed: 7,
                modo: ModoJogoDto::Livre,
                coach: None,
                options: None,
            },
        )?;
        let clube = ClubId(0);
        apply_user_command_dto(&mut session, UserCommandDto::EscolherClube { club_id: 0 })?;
        session.advance()?;

        let view = squad_dto(Some(session.sim_state()))?;
        let a = view.professionals.first().ok_or("sem elenco")?.id;
        let b = view.youth.first().ok_or("sem juniores")?.id;
        numerar(&mut session, a, 10)?;
        numerar(&mut session, b, 7)?;
        numerar(&mut session, b, 10)?;
        let camisas = |s: &crate::GameSession| -> Result<_, EngineError> {
            let v = squad_dto(Some(s.sim_state()))?;
            let de = |id| {
                v.professionals
                    .iter()
                    .chain(&v.youth)
                    .find(|p| p.id == id)
                    .and_then(|p| p.shirt_number)
            };
            Ok((de(a), de(b)))
        };
        assert_eq!(camisas(&session)?, (Some(7), Some(10)));
        let antes = session.sim_state().clone();
        let rival = antes.world.clubes.get(ClubId(clube.0 + 1))?.profissionais[0].0;
        for (id, numero) in [(a, 0), (a, 100), (rival, 5)] {
            let r = numerar(&mut session, id, numero);
            // fora de 1..=99 e numero invalido; o atleta de outro clube, inelegivel
            assert!(
                matches!(
                    r,
                    Err(crate::EngineError::Core(
                        uaifoot_core::CoreError::InvalidShirtNumber { numero: n }
                    )) if n == numero
                ) || matches!(
                    r,
                    Err(crate::EngineError::Core(
                        uaifoot_core::CoreError::PlayerIneligible { jogador }
                    )) if jogador == rival
                ),
                "{id} {numero}"
            );
        }
        assert_eq!(session.sim_state(), &antes);
        session.advance()?;
        assert_eq!(camisas(&session)?, (Some(7), Some(10)));
        let json = serialize_view(Some(&session), ViewKey::Squad)?;
        assert!(json.contains("\"shirtNumber\":10"), "{json}");
        Ok(())
    }
}

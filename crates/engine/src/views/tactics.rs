//! A tatica de um clube: grade, XI, rodizio e numeracao.

use std::collections::BTreeMap;

use uaifoot_core::rules::Formation;
use uaifoot_core::tactics::posicao_na_grade;
use uaifoot_core::{
    SimState, World, autoescalar, elegivel, escalacao_prevista, numeracao_prevista,
    sugestao_rodizio,
};

use crate::dto::{
    BlockReasonDto, FamiliarityDto, GridCellDto, TacticsBoardView, TacticsPlayerDto, TacticsSlotDto,
};
use crate::views::home::contrato_de_clube;
use crate::views::squad::posicao_principal;
use crate::{
    ClubId, EngineError, Escalacao, Familiarity, FormationId, GridSlotAssignment, PlayerId,
    Position, Rodizio,
};

/// O estado tatico de um clube sob um conjunto de regras.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TacticsView {
    pub clube: ClubId,
    /// `grade[row][col]`: a posicao real de cada celula.
    pub grade: Vec<Vec<Position>>,
    pub formacoes: Vec<Formation>,
    /// A tatica definida pelo usuario, como estara depois da fila.
    pub definida: Option<Escalacao>,
    /// A escalacao automatica na formacao pedida; `None` sem ninguem apto.
    pub automatica: Option<Escalacao>,
    /// O XI da `definida` ou, sem ela, da `automatica`.
    pub titulares: Vec<TitularView>,
    /// Quem poupar entre os `titulares`.
    pub rodizio: Vec<Rodizio>,
    pub numeracao: BTreeMap<PlayerId, u8>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TitularView {
    pub lugar: GridSlotAssignment,
    pub nome: String,
    /// `None`: a celula nao existe na grade destas regras.
    pub posicao: Option<Position>,
    pub familiaridade: Option<Familiarity>,
    pub condicao: u8,
    /// `false`: lesionado, suspenso, convocado ou fora do clube.
    pub elegivel: bool,
    pub numero: Option<u8>,
}

/// A tatica de `clube` nas regras `regras`; `formacao` escolhe a da escalacao
/// automatica (sem ela, a da definida).
pub fn tactics_view(
    world: &World,
    clube: ClubId,
    regras: &str,
    formacao: Option<&FormationId>,
) -> Result<TacticsView, EngineError> {
    let club = world.clubes.get(clube)?;
    let conjunto = world.conjunto(regras)?;
    let tatica = &conjunto.tatica;
    let definida = escalacao_prevista(world, clube)?.cloned();
    let formacao = formacao.or(definida.as_ref().map(|e| &e.formation));
    let automatica = autoescalar(world, clube, conjunto, formacao)?.map(|(e, _)| e);
    let mut titulares = Vec::new();
    let mut rodizio = Vec::new();
    if let Some(e) = definida.as_ref().or(automatica.as_ref()) {
        for lugar in &e.starters {
            let id = lugar.jogador;
            let player = world.jogadores.get(id)?;
            let posicao = posicao_na_grade(tatica, lugar.celula);
            titulares.push(TitularView {
                lugar: lugar.clone(),
                nome: world.nomes.get(player.nome)?.to_owned(),
                posicao,
                familiaridade: posicao.map(|p| player.familiaridade(p)),
                condicao: player.estado.condicao,
                elegivel: elegivel(world, clube, id)?,
                numero: club.numeracao.get(&id).copied(),
            });
        }
        rodizio = sugestao_rodizio(world, clube, e, tatica)?;
    }
    Ok(TacticsView {
        clube,
        grade: tatica.grade.clone(),
        formacoes: tatica.formacoes.clone(),
        definida,
        automatica,
        titulares,
        rodizio,
        numeracao: club.numeracao.clone(),
    })
}

/// O campo tatico do clube do usuario; vazio sem sessao ou sem clube.
pub fn tactics_board_dto(state: Option<&SimState>) -> Result<TacticsBoardView, EngineError> {
    match state.and_then(|s| Some((&s.world, contrato_de_clube(&s.world)?.0))) {
        Some((world, clube)) => tactics_board(world, clube),
        None => Ok(TacticsBoardView::default()),
    }
}

/// O conjunto de regras que a tela de tatica projeta e valida.
pub(crate) fn regras_da_tela(world: &World) -> &str {
    if world.regras.contains_key("padrao") {
        "padrao"
    } else {
        world.regras.keys().next().map_or("padrao", String::as_str)
    }
}

fn tactics_board(world: &World, clube: ClubId) -> Result<TacticsBoardView, EngineError> {
    let view = tactics_view(world, clube, regras_da_tela(world), None)?;
    let club = world.clubes.get(clube)?;
    let numeracao = numeracao_prevista(world, clube)?;
    let codigo = |p: Position| format!("{p:?}").to_uppercase();
    let linha = |id: PlayerId, slot| -> Result<TacticsPlayerDto, EngineError> {
        let player = world.jogadores.get(id)?;
        let estado = &player.estado;
        let vale = |desde: Option<_>| desde.is_none_or(|d| d <= world.data);
        let block = if elegivel(world, clube, id)? {
            None
        } else if !club.profissionais.contains(&id) && !club.juniores.contains(&id) {
            Some(BlockReasonDto::ForaDoClube)
        } else if estado.lesao > 0 && vale(estado.lesao_desde) {
            Some(BlockReasonDto::Lesionado { dias: estado.lesao })
        } else if estado.suspensao > 0 && vale(estado.suspensao_desde) {
            Some(BlockReasonDto::Suspenso {
                jogos: estado.suspensao,
            })
        } else {
            Some(BlockReasonDto::Convocado)
        };
        Ok(TacticsPlayerDto {
            id: id.0,
            name: world.nomes.get(player.nome)?.to_owned(),
            shirt_number: numeracao.get(&id).copied(),
            pos: codigo(posicao_principal(world, player)),
            condition: estado.condicao,
            block,
            slot,
        })
    };
    let mut players = Vec::new();
    for titular in &view.titulares {
        // celula fora da grade destas regras: o atleta aparece no banco
        let slot = titular
            .posicao
            .zip(titular.familiaridade)
            .map(|(posicao, familiaridade)| {
                let bps = world
                    .regras_jogadores
                    .perda_familiaridade_bps(familiaridade);
                TacticsSlotDto {
                    cell: titular.lugar.celula.map(|c| GridCellDto {
                        col: c.col,
                        row: c.row,
                    }),
                    pos: codigo(posicao),
                    familiarity: match familiaridade {
                        Familiarity::Natural => FamiliarityDto::Natural,
                        Familiarity::Adaptado => FamiliarityDto::Adaptado,
                        Familiarity::Improvisado => FamiliarityDto::Improvisado,
                    },
                    // de pontos-base para %, ao inteiro mais proximo
                    loss_percent: ((u32::from(bps) + 50) / 100) as u8,
                }
            });
        players.push(linha(titular.lugar.jogador, slot)?);
    }
    for &id in club.profissionais.iter().chain(&club.juniores) {
        if view.titulares.iter().all(|t| t.lugar.jogador != id) {
            players.push(linha(id, None)?);
        }
    }
    Ok(TacticsBoardView {
        club_id: Some(clube.0),
        grid: view
            .grade
            .iter()
            .map(|row| row.iter().map(|&p| codigo(p)).collect())
            .collect(),
        players,
    })
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::UserCommand;
    use crate::dto::{
        ModoJogoDto, NewGameRequest, UserCommandDto, ViewKey, apply_user_command_dto,
        mover_titular, serialize_view,
    };
    use crate::novo_jogo::new_game_from_request;
    use uaifoot_core::CallupAssignment;

    #[test]
    fn tactical_grid_session_queues_moves_and_saves_them() -> Result<(), Box<dyn Error>> {
        let vazia = serialize_view(None, ViewKey::Tactics)?;
        assert_eq!(vazia, r#"{"clubId":null,"grid":[],"players":[]}"#);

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
        let mover = |s: &mut crate::GameSession, player_id, cell| {
            apply_user_command_dto(s, UserCommandDto::DefinirEscalacao { player_id, cell })
        };
        assert!(mover(&mut session, 0, None).is_err());
        apply_user_command_dto(&mut session, UserCommandDto::EscolherClube { club_id: 0 })?;
        session.advance()?;

        let clube = ClubId(0);
        let board = |s: &crate::GameSession| tactics_board(&s.sim_state().world, clube);
        let celula = |v: &TacticsBoardView, id| {
            let p = v.players.iter().find(|p| p.id == id);
            p.and_then(|p| p.slot.as_ref()).and_then(|s| s.cell)
        };
        let antes = board(&session)?;
        let linha: Vec<u32> = antes
            .players
            .iter()
            .filter(|p| p.block.is_none() && p.slot.as_ref().is_some_and(|s| s.cell.is_some()))
            .map(|p| p.id)
            .collect();
        let [a, b, c, d, ..] = linha[..] else {
            return Err("XI curto".into());
        };
        mover(&mut session, a, celula(&antes, b))?;
        mover(&mut session, c, celula(&antes, d))?;
        let fila = board(&session)?;
        for (id, de) in [(a, b), (b, a), (c, d), (d, c)] {
            assert_eq!(celula(&fila, id), celula(&antes, de));
        }
        let json: serde_json::Value =
            serde_json::from_str(&serialize_view(Some(&session), ViewKey::Tactics)?)?;
        assert_eq!(json["clubId"], 0);
        assert_eq!(
            json["grid"].as_array().map(Vec::len),
            Some(antes.grid.len())
        );
        assert_eq!(
            json["players"].as_array().map(Vec::len),
            Some(antes.players.len())
        );

        let world = &session.sim_state().world;
        let prevista = escalacao_prevista(world, clube)?.cloned();
        assert!(world.clubes.get(clube)?.escalacao.is_none() && prevista.is_some());
        session.advance()?;
        let world = &session.sim_state().world;
        assert_eq!(world.clubes.get(clube)?.escalacao, prevista);

        // uma celula cuja posicao o atleta nao conhece
        let mut destino = None;
        for (row, cols) in (0u8..).zip(&world.conjunto("padrao")?.tatica.grade) {
            for (col, posicao) in (0u8..).zip(cols) {
                let player = world.jogadores.get(PlayerId(a))?;
                if !player.posicoes.contains_key(posicao) {
                    destino = Some(GridCellDto { col, row });
                }
            }
        }
        mover(&mut session, a, destino)?;
        let view = board(&session)?;
        let slot = view.players.iter().find(|p| p.id == a);
        let slot = slot.and_then(|p| p.slot.as_ref()).ok_or("fora do XI")?;
        assert_eq!(
            (slot.familiarity, slot.loss_percent),
            (FamiliarityDto::Improvisado, 25)
        );

        let mut world = session.sim_state().world.clone();
        let estado = &mut world.jogadores.get_mut(PlayerId(a))?.estado;
        (estado.lesao, estado.lesao_desde) = (5, None);
        let nacao = world.jogadores.get(PlayerId(b))?.pais;
        world.convocacoes.push(CallupAssignment {
            nation: nacao,
            players: vec![PlayerId(b)],
            from: world.data,
            until: world.data,
            confirmada_em: world.data,
        });
        let club = world.clubes.get_mut(clube)?;
        assert!(club.selecao.is_none());
        club.profissionais.retain(|&id| id != PlayerId(c));
        let view = tactics_board(&world, clube)?;
        let bloqueio = |id| view.players.iter().find(|p| p.id == id)?.block;
        assert_eq!(bloqueio(a), Some(BlockReasonDto::Lesionado { dias: 5 }));
        assert_eq!(bloqueio(b), Some(BlockReasonDto::Convocado));
        assert_eq!(bloqueio(c), Some(BlockReasonDto::ForaDoClube));
        let titulares = tactics_view(&world, clube, "padrao", None)?.titulares;
        let convocado = titulares.iter().find(|t| t.lugar.jogador == PlayerId(b));
        assert_eq!(convocado.map(|t| t.elegivel), Some(false));
        Ok(())
    }

    #[test]
    fn tactical_grid_command_swaps_and_labels_familiarity() -> Result<(), Box<dyn Error>> {
        let mut world = crate::tests::sample_game()?.sim_state().world.clone();
        let clube = ClubId(0);
        let antes = tactics_board(&world, clube)?;
        let titulares: Vec<_> = antes.players.iter().filter(|p| p.slot.is_some()).collect();
        assert_eq!(titulares.len(), 11);
        let [a, b] = [1, 2].map(|i| titulares[i]);
        let celula = |p: &TacticsPlayerDto| p.slot.as_ref().and_then(|s| s.cell);

        let (id, destino) = (PlayerId(a.id), celula(b));
        let escalacao = mover_titular(&world, clube, id, destino)?;
        world
            .comandos_do_usuario
            .push(UserCommand::DefinirEscalacao { clube, escalacao });
        let depois = tactics_board(&world, clube)?;
        let de = |id| depois.players.iter().find(|p| p.id == id).and_then(celula);
        assert_eq!((de(a.id), de(b.id)), (celula(b), celula(a)));
        for slot in depois.players.iter().filter_map(|p| p.slot.as_ref()) {
            let esperado = match slot.familiarity {
                FamiliarityDto::Natural => 0,
                FamiliarityDto::Adaptado => 10,
                FamiliarityDto::Improvisado => 25,
            };
            assert_eq!(slot.loss_percent, esperado);
        }

        world.jogadores.get_mut(id)?.estado.suspensao = 2;
        let view = tactics_board(&world, clube)?;
        let bloqueio = view.players.iter().find(|p| p.id == a.id);
        assert_eq!(
            bloqueio.and_then(|p| p.block),
            Some(BlockReasonDto::Suspenso { jogos: 2 })
        );
        assert!(mover_titular(&world, clube, id, destino).is_err());
        Ok(())
    }

    #[test]
    fn view_follows_the_commands() -> Result<(), Box<dyn Error>> {
        let mut session = crate::tests::sample_game()?;
        let view = |world: &World| tactics_view(world, ClubId(0), "padrao", None);
        let antes = view(&session.sim_state().world)?;
        assert_eq!((antes.grade.len(), antes.titulares.len()), (6, 11));
        assert!(antes.definida.is_none() && antes.numeracao.is_empty());
        let mut escalacao = antes.automatica.ok_or("sem XI")?;
        escalacao.formation = FormationId("4-4-2".to_owned());
        let jogador = escalacao.starters.first().ok_or("sem XI")?.jogador;
        session.send(UserCommand::DefinirEscalacao {
            clube: ClubId(0),
            escalacao: escalacao.clone(),
        })?;
        session.send(UserCommand::DefinirNumero {
            clube: ClubId(0),
            jogador,
            numero: 1,
        })?;
        session.advance()?;
        let depois = view(&session.sim_state().world)?;
        assert_eq!(depois.definida.as_ref(), Some(&escalacao));
        assert_eq!(depois.titulares.first().and_then(|t| t.numero), Some(1));
        // sem pedido, a automatica segue a definida; com pedido, o pedido
        let formacao = |v: &TacticsView| v.automatica.as_ref().map(|e| e.formation.clone());
        assert_eq!(formacao(&depois), Some(escalacao.formation.clone()));
        let pedida = FormationId("3-5-2".to_owned());
        let world = &session.sim_state().world;
        let outra = tactics_view(world, ClubId(0), "padrao", Some(&pedida))?;
        assert_eq!(formacao(&outra), Some(pedida));

        let mut world = world.clone();
        let lesionado = escalacao.starters.get(1).ok_or("sem XI")?.jogador;
        let cansado = escalacao.starters.get(2).ok_or("sem XI")?.jogador;
        let estado = &mut world.jogadores.get_mut(lesionado)?.estado;
        (estado.lesao, estado.lesao_desde) = (5, None);
        world.jogadores.get_mut(cansado)?.estado.condicao = 40;
        let view = tactics_view(&world, ClubId(0), "padrao", None)?;
        let elegivel = |id| {
            let titular = view.titulares.iter().find(|t| t.lugar.jogador == id);
            titular.map(|t| t.elegivel)
        };
        assert_eq!(elegivel(lesionado), Some(false));
        assert_eq!(elegivel(cansado), Some(true));
        assert!(view.rodizio.iter().any(|r| r.sai == cansado));
        Ok(())
    }
}

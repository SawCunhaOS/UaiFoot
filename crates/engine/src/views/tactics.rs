//! A tatica de um clube: grade, XI, rodizio e numeracao.

use std::collections::BTreeMap;

use uaifoot_core::rules::Formation;
use uaifoot_core::tactics::posicao_na_grade;
use uaifoot_core::{World, apto, autoescalar, sugestao_rodizio};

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
    /// A tatica definida pelo usuario, como esta gravada.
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
    /// `false`: lesionado, suspenso ou fora do clube.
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
    let definida = club.escalacao.clone();
    let formacao = formacao.or(definida.as_ref().map(|e| &e.formation));
    let automatica = autoescalar(world, clube, conjunto, formacao)?.map(|(e, _)| e);
    let mut titulares = Vec::new();
    let mut rodizio = Vec::new();
    if let Some(e) = definida.as_ref().or(automatica.as_ref()) {
        for lugar in &e.starters {
            let id = lugar.jogador;
            let player = world.jogadores.get(id)?;
            let posicao = posicao_na_grade(tatica, lugar.celula);
            let do_clube = club.profissionais.contains(&id) || club.juniores.contains(&id);
            titulares.push(TitularView {
                lugar: lugar.clone(),
                nome: world.nomes.get(player.nome)?.to_owned(),
                posicao,
                familiaridade: posicao.map(|p| player.familiaridade(p)),
                condicao: player.estado.condicao,
                elegivel: do_clube && apto(player, world.data),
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

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::UserCommand;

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
        session.send(UserCommand::DefinirNumeracao {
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

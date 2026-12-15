//! Épico 10 de ponta a ponta: pedidos do usuário e Views da gestão.

use std::error::Error;

use uaifoot_core::{Atividade, Intensidade, PedidoClube, PlanoTreino};

use super::*;
use crate::session::{ficha_de_referencia, new_game_com_ficha};
use crate::tests::sample_files;
use crate::{FixedSaveOptions, GameSession, ModoJogo, UserCommand};

pub(super) type TestResult = Result<(), Box<dyn Error>>;

/// O pack mínimo no modo livre, com o usuário no clube 0.
pub(super) fn jogo() -> Result<GameSession, Box<dyn Error>> {
    let (pack, _) = crate::build_pack(&sample_files()?)?;
    let opcoes = FixedSaveOptions {
        pack_id: String::new(),
        seed: 3,
        modo: ModoJogo::Livre,
        selecao_alvo: None,
    };
    let mut s = new_game_com_ficha(&pack, 3, opcoes, "padrao", ficha_de_referencia())?;
    s.send(UserCommand::EscolherClube { clube: ClubId(0) })?;
    s.advance()?;
    Ok(s)
}

#[test]
fn the_user_sets_a_training_plan_and_sees_the_forecast() -> TestResult {
    let mut s = jogo()?;
    let v = treino_view(&s.sim_state().world).ok_or("sem clube")?;
    assert!(v.padrao);
    assert_eq!(v.semana.len(), 7);
    let plano = PlanoTreino {
        intensidade: Intensidade::Forte,
        semana: [Atividade::Fisico; 7],
        individuais: Default::default(),
    };
    s.send(UserCommand::Clube(PedidoClube::DefinirTreino {
        clube: v.clube,
        plano: Some(plano.clone()),
    }))?;
    s.advance()?;
    let v = treino_view(&s.sim_state().world).ok_or("sem clube")?;
    assert!(!v.padrao);
    assert_eq!(v.plano, plano);
    assert!(
        v.previsao
            .avisos
            .contains(&uaifoot_core::AvisoTreino::SemTatico)
    );
    // pedido de outro clube com atleta alheio é recusado na entrada
    let alheio = s.sim_state().world.clubes.get(ClubId(1))?.profissionais[0];
    let mut ruim = plano;
    ruim.individuais
        .insert(alheio, uaifoot_core::GrupoTreino::Fisico);
    assert!(
        s.send(UserCommand::Clube(PedidoClube::DefinirTreino {
            clube: v.clube,
            plano: Some(ruim),
        }))
        .is_err()
    );
    Ok(())
}

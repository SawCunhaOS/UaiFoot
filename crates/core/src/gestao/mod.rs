//! Épico 10 (trilha B): o que o clube administra fora da partida.
//!
//! Tudo fica em [`Gestao`], um único campo do [`World`](crate::World), para que
//! a fusão com outras trilhas mexa no mínimo de tipos existentes.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{PlayerId, World};

/// Estado de gestão do mundo.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Gestao {
    /// Story 10.3: jogos seguidos de cada atleta até o último em que atuou,
    /// cada um a no máximo `janela_dias` do anterior. Dono: etapa `PostMatch`.
    #[serde(default)]
    pub sequencia: BTreeMap<PlayerId, u8>,
}

/// Story 10.3: jogos seguidos que o atleta já traz para uma partida em `world.data`;
/// zero se descansou mais que a janela das regras.
pub fn sequencia_ativa(world: &World, jogador: PlayerId) -> u8 {
    let janela = i32::from(world.regras_jogadores.recuperacao.lesao.janela_dias);
    let Ok(p) = world.jogadores.get(jogador) else {
        return 0;
    };
    match p.estado.atuou_no_dia {
        Some(d) if (0..=janela).contains(&world.data.days_since(d)) => {
            world.gestao.sequencia.get(&jogador).copied().unwrap_or(1)
        }
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::match_sim::tests::world;
    use crate::{Command, CoreError, Ref, apply};

    #[test]
    fn games_close_together_build_a_streak_and_rest_resets_it() -> Result<(), CoreError> {
        let mut w = world()?;
        let id = PlayerId(0);
        let jogou = |w: &mut World, dias: i32| -> Result<(), CoreError> {
            let data = w.data.add_days(dias)?;
            apply(
                w,
                Command::RegistrarAtuacaoDia {
                    jogador: Ref::Id(id),
                    data,
                },
            )?;
            Ok(())
        };
        assert_eq!(sequencia_ativa(&w, id), 0);
        jogou(&mut w, -6)?;
        jogou(&mut w, -3)?;
        jogou(&mut w, -1)?;
        assert_eq!(w.gestao.sequencia.get(&id), Some(&3));
        assert_eq!(sequencia_ativa(&w, id), 3);
        // cinco dias de descanso: chega zerado, e o próximo jogo recomeça a conta
        w.data = w.data.add_days(4)?;
        assert_eq!(sequencia_ativa(&w, id), 0);
        jogou(&mut w, 0)?;
        assert_eq!(w.gestao.sequencia.get(&id), Some(&1));
        Ok(())
    }
}

//! Ficha do jogador.

use uaifoot_core::{PlayerId, World};

use crate::{EngineError, PlayerView};

/// A ficha de `id`; juniores levam a faixa qualitativa de potencial.
pub fn player_view(world: &World, id: PlayerId) -> Result<PlayerView, EngineError> {
    let player = world.jogadores.get(id)?;
    // ponytail: varre os elencos a cada ficha; indexar jogador -> clube se uma
    // View de lista pesar
    let junior = world.clubes.iter().any(|(_, c)| c.juniores.contains(&id));
    Ok(PlayerView {
        id,
        nome: world.nomes.get(player.nome)?.to_owned(),
        pais: player.pais,
        nascimento: player.nascimento,
        atributos: player.atributos,
        caracteristicas: player.caracteristicas.clone(),
        posicoes: player.posicoes.clone(),
        estado: player.estado,
        faixa_potencial: junior.then(|| world.regras_jogadores.faixa_potencial(player.potencial)),
    })
}

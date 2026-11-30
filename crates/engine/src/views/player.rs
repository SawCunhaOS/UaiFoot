//! Ficha do jogador.

use uaifoot_core::{PlayerId, World, apto};

use crate::{EngineError, PlayerView};

/// A ficha de `id`; juniores levam a faixa qualitativa de potencial e a media
/// da temporada exige o minimo configurado (padrao: 10 jogos avaliados).
pub fn player_view(world: &World, id: PlayerId) -> Result<PlayerView, EngineError> {
    let player = world.jogadores.get(id)?;
    // ponytail: varre os elencos a cada ficha; indexar jogador -> clube se uma
    // View de lista pesar
    let junior = world.clubes.iter().any(|(_, c)| c.juniores.contains(&id));
    let min_jogos = world
        .regras
        .get("padrao")
        .or_else(|| world.regras.values().next())
        .map_or(10, |r| r.notas.min_jogos_media_temporada);
    let media_temporada = player
        .notas_temporada
        .media_centesimos(min_jogos)
        .map(|c| f32::from(c) / 100.0);
    let historico_notas = player
        .notas_temporada
        .historico_recente
        .iter()
        .map(|h| h.map(|v| f32::from(v) * 0.5))
        .collect();
    let janela = world.regras_jogadores.recuperacao.janela_forma;
    let forma_estrelas = player
        .notas_temporada
        .forma_meias_estrelas(janela)
        .map(|v| f32::from(v) * 0.5);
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
        jogos_avaliados: player.notas_temporada.jogos_avaliados,
        media_temporada,
        historico_notas,
        forma_estrelas,
        disponivel: apto(player, world.data),
    })
}

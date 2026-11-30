//! Visao de elenco com condicao fisica, moral, forma recente e indisponibilidade.

use uaifoot_core::{ClubId, PlayerId, World, apto};

use crate::EngineError;

/// Resumo de estado de um atleta no elenco do clube.
#[derive(Clone, Debug, PartialEq)]
pub struct SquadPlayerView {
    pub id: PlayerId,
    pub nome: String,
    pub camisa: Option<u8>,
    pub junior: bool,
    pub condicao: u8,
    pub moral: u8,
    pub forma: u8,
    /// Forma recente em estrelas (`0.5..=10.0`) sobre as ultimas notas validas, ignorando `"s/n"`.
    pub forma_estrelas: Option<f32>,
    /// Disponivel para jogar na data atual do mundo.
    pub disponivel: bool,
    /// Dias restantes de lesao (`0` = apto).
    pub dias_lesao: u16,
    /// Jogos restantes de suspensao (`0` = liberado).
    pub jogos_suspensao: u8,
}

/// Elenco profissional e de juniores de um clube.
#[derive(Clone, Debug, PartialEq)]
pub struct SquadView {
    pub clube: ClubId,
    pub nome_clube: String,
    pub profissionais: Vec<SquadPlayerView>,
    pub juniores: Vec<SquadPlayerView>,
}

/// Projeta o elenco do clube na data atual do mundo.
pub fn squad_view(world: &World, clube: ClubId) -> Result<SquadView, EngineError> {
    let club = world.clubes.get(clube)?;
    let janela = world.regras_jogadores.recuperacao.janela_forma;
    let project = |ids: &[PlayerId], junior: bool| -> Result<Vec<SquadPlayerView>, EngineError> {
        let mut list = Vec::with_capacity(ids.len());
        for &id in ids {
            let player = world.jogadores.get(id)?;
            let forma_estrelas = player
                .notas_temporada
                .forma_meias_estrelas(janela)
                .map(|v| f32::from(v) * 0.5);
            list.push(SquadPlayerView {
                id,
                nome: world.nomes.get(player.nome)?.to_owned(),
                camisa: club.numeracao.get(&id).copied(),
                junior,
                condicao: player.estado.condicao,
                moral: player.estado.moral,
                forma: player.estado.forma,
                forma_estrelas,
                disponivel: apto(player, world.data),
                dias_lesao: player.estado.lesao,
                jogos_suspensao: player.estado.suspensao,
            });
        }
        Ok(list)
    };
    Ok(SquadView {
        clube,
        nome_clube: world.nomes.get(club.nome)?.to_owned(),
        profissionais: project(&club.profissionais, false)?,
        juniores: project(&club.juniores, true)?,
    })
}

#[cfg(test)]
mod tests {
    use uaifoot_core::{Command, Ref, apply};

    use super::*;
    use crate::player_view;
    use crate::tests::sample_game;

    #[test]
    fn squad_and_player_views_project_form_and_availability()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut world = sample_game()?.sim_state().world.clone();
        let clube = ClubId(0);
        let p0 = world.clubes.get(clube)?.profissionais[0];
        let hoje = world.data;
        let amanha = hoje.add_days(1)?;

        // Registra notas misturando "s/n" e validas (14 e 18 => media 16 = 8.0 estrelas).
        apply(
            &mut world,
            Command::RegistrarNotaJogador {
                jogador: Ref::Id(p0),
                half_stars: Some(14),
                craque: false,
            },
        )?;
        apply(
            &mut world,
            Command::RegistrarNotaJogador {
                jogador: Ref::Id(p0),
                half_stars: None,
                craque: false,
            },
        )?;
        apply(
            &mut world,
            Command::RegistrarNotaJogador {
                jogador: Ref::Id(p0),
                half_stars: Some(18),
                craque: false,
            },
        )?;
        apply(
            &mut world,
            Command::Lesionar {
                jogador: Ref::Id(p0),
                dias: 4,
                desde: amanha,
            },
        )?;

        let pv = player_view(&world, p0)?;
        assert_eq!(pv.forma_estrelas, Some(8.0));
        // Lesao comeca em D+1, entao em D ainda esta disponivel.
        assert!(pv.disponivel);

        let sv = squad_view(&world, clube)?;
        let sp = sv
            .profissionais
            .iter()
            .find(|p| p.id == p0)
            .ok_or("jogador ausente")?;
        assert_eq!(sp.forma_estrelas, Some(8.0));
        assert!(sp.disponivel);
        assert_eq!(sp.dias_lesao, 4);
        assert_eq!(sp.jogos_suspensao, 0);

        // Jogador com lesao ativa hoje (desde <= D) fica indisponivel em ambas as views.
        let p1 = world.clubes.get(clube)?.profissionais[1];
        apply(
            &mut world,
            Command::Lesionar {
                jogador: Ref::Id(p1),
                dias: 2,
                desde: hoje,
            },
        )?;
        let pv1 = player_view(&world, p1)?;
        assert!(!pv1.disponivel);
        let sv2 = squad_view(&world, clube)?;
        let sp1 = sv2
            .profissionais
            .iter()
            .find(|p| p.id == p1)
            .ok_or("jogador ausente")?;
        assert!(!sp1.disponivel);
        assert_eq!(sp1.dias_lesao, 2);
        Ok(())
    }
}

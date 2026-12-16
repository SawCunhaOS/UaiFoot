//! Ficha do jogador.

use uaifoot_core::{PlayerId, SimState, World, apto, divisao_do_clube, forca_efetiva_posicao};

use crate::dto::{
    AttributeDto, AttributeGroupDto, AttributeGroupKey, EscudoCores, PadraoVisual,
    PlayerDrawerClubDto, PlayerDrawerView,
};
use crate::views::squad::{posicao_principal, potential_band, status_tag};
use crate::{EngineError, PlayerView};

/// A ficha em gaveta; sem sessao ou com id desconhecido, [`EngineError::NotFound`].
pub fn player_drawer_dto(
    state: Option<&SimState>,
    id: PlayerId,
) -> Result<PlayerDrawerView, EngineError> {
    match state {
        Some(s) => player_drawer_view(&s.world, id),
        None => Err(EngineError::NotFound(id.0.to_string())),
    }
}

/// Projeta a ficha de qualquer atleta do mundo, com ou sem clube.
pub fn player_drawer_view(world: &World, id: PlayerId) -> Result<PlayerDrawerView, EngineError> {
    let player = world
        .jogadores
        .get(id)
        .map_err(|_| EngineError::NotFound(id.0.to_string()))?;
    let regras = world
        .regras
        .get("padrao")
        .or_else(|| world.regras.values().next());
    let min_jogos = regras.map_or(10, |r| r.notas.min_jogos_media_temporada);
    let rodizio = regras.map_or(0, |r| r.tatica.condicao_rodizio);
    let amarelos = regras.map_or(0, |r| r.leis.amarelos_suspensao);
    // o clube em que atua; a selecao nao conta
    // ponytail: varre os elencos a cada ficha, como `player_view`
    let clube = world.clubes.iter().find(|(_, c)| {
        c.selecao.is_none() && (c.profissionais.contains(&id) || c.juniores.contains(&id))
    });
    let junior = clube.is_some_and(|(_, c)| c.juniores.contains(&id));
    let shirt_number = match clube {
        Some((clube, _)) => crate::views::squad::numeros_exibidos(world, clube)?
            .get(&id)
            .copied(),
        None => None,
    };
    let club = match clube {
        Some((clube, c)) => Some(PlayerDrawerClubDto {
            id: clube.0,
            name: world.nomes.get(c.nome)?.to_owned(),
            division: divisao_do_clube(world, c, &world.regras_carreira()?.ofertas),
            kit: EscudoCores {
                primaria: c
                    .uniformes
                    .first()
                    .map_or(&c.cores.primaria, |u| &u.camisa)
                    .clone(),
                secundaria: c.cores.secundaria.clone(),
            },
            pattern: PadraoVisual::Lisa,
        }),
        None => None,
    };
    let pais = world.selecoes.get(player.pais)?;
    let nation_name = world.nomes.get(pais.nome)?.to_owned();
    let posicao = posicao_principal(world, player);
    let forca = forca_efetiva_posicao(player, posicao, &world.regras_jogadores);
    let estado = &player.estado;
    let a = &player.atributos;
    let grupo = |group, attributes: &[(&str, u8)]| AttributeGroupDto {
        group,
        attributes: attributes
            .iter()
            .map(|&(key, value)| AttributeDto {
                key: key.to_owned(),
                value,
            })
            .collect(),
    };
    Ok(PlayerDrawerView {
        id: id.0,
        name: world.nomes.get(player.nome)?.to_owned(),
        club,
        shirt_number,
        nation_code: pais
            .origem
            .as_ref()
            .map_or_else(|| nation_name.clone(), |s| s.as_str().to_owned()),
        nation_name,
        pos: format!("{posicao:?}").to_uppercase(),
        age: player.idade_em(world.data),
        traits: player.caracteristicas.iter().map(|t| t.0.clone()).collect(),
        overall: ((forca + 50) / 100) as u8,
        avg_rating_tenths: player
            .notas_temporada
            .media_centesimos(min_jogos)
            .map(|c| (c + 5) / 10),
        matches_played: player.notas_temporada.jogos_avaliados,
        attribute_groups: vec![
            grupo(
                AttributeGroupKey::Tecnicos,
                &[
                    ("finalizacao", a.tecnicos.finalizacao),
                    ("passe", a.tecnicos.passe),
                    ("drible", a.tecnicos.drible),
                    ("cruzamento", a.tecnicos.cruzamento),
                    ("desarme", a.tecnicos.desarme),
                    ("cabeceio", a.tecnicos.cabeceio),
                ],
            ),
            grupo(
                AttributeGroupKey::Fisicos,
                &[
                    ("velocidade", a.fisicos.velocidade),
                    ("resistencia", a.fisicos.resistencia),
                    ("forca", a.fisicos.forca),
                ],
            ),
            grupo(
                AttributeGroupKey::Mentais,
                &[
                    ("posicionamento", a.mentais.posicionamento),
                    ("decisao", a.mentais.decisao),
                    ("lideranca", a.mentais.lideranca),
                    ("temperamento", a.mentais.temperamento),
                ],
            ),
            grupo(
                AttributeGroupKey::Goleiro,
                &[
                    ("reflexo", a.goleiro.reflexo),
                    ("posicionamento", a.goleiro.posicionamento),
                    ("saidaDoGol", a.goleiro.saida_do_gol),
                ],
            ),
        ],
        condition: estado.condicao,
        tired: estado.condicao < rodizio,
        morale: estado.moral,
        form: estado.forma,
        status_tag: status_tag(world, player, rodizio, amarelos),
        potential_band: junior.then(|| potential_band(world, player)),
    })
}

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

#[cfg(test)]
mod tests {
    use std::error::Error;

    use uaifoot_core::{ClubId, Command, Ref, apply};

    use super::*;
    use crate::dto::{SquadStatusDto, serialize_player};
    use crate::squad_view;
    use crate::tests::sample_game;

    #[test]
    fn player_drawer_projects_groups_club_and_no_contract_fields() -> Result<(), Box<dyn Error>> {
        let session = sample_game()?;
        let world = &session.sim_state().world;
        let clube = world.clubes.get(ClubId(0))?;
        let (pro, junior) = (clube.profissionais[0], clube.juniores[0]);

        let view = player_drawer_view(world, pro)?;
        let sizes: Vec<_> = view
            .attribute_groups
            .iter()
            .map(|g| (g.group, g.attributes.len()))
            .collect();
        use AttributeGroupKey::{Fisicos, Goleiro, Mentais, Tecnicos};
        assert_eq!(
            sizes,
            [(Tecnicos, 6), (Fisicos, 3), (Mentais, 4), (Goleiro, 3)]
        );
        assert!(
            view.attribute_groups
                .iter()
                .flat_map(|g| &g.attributes)
                .all(|a| (1..=99).contains(&a.value))
        );
        assert_eq!((view.matches_played, view.avg_rating_tenths), (0, None));
        let club = view.club.as_ref().ok_or("sem clube")?;
        assert_eq!(club.id, 0);
        assert!(club.division >= 1);
        assert!(!view.nation_code.is_empty());
        assert!(view.potential_band.is_none());
        assert!(player_drawer_view(world, junior)?.potential_band.is_some());

        let json = serialize_player(Some(&session), pro.0)?;
        assert!(json.contains("\"attributeGroups\""), "{json}");
        let lower = json.to_lowercase();
        for proibido in [
            "salario",
            "salary",
            "contrat",
            "satisfa",
            "valor",
            "potencial\":",
        ] {
            assert!(!lower.contains(proibido), "{proibido}: {json}");
        }
        Ok(())
    }

    #[test]
    fn player_drawer_projects_known_state_like_the_squad_row() -> Result<(), Box<dyn Error>> {
        let mut world = sample_game()?.sim_state().world.clone();
        let clube = ClubId(0);
        let id = world.clubes.get(clube)?.profissionais[0];
        let numeracao = &mut world.clubes.get_mut(clube)?.numeracao;
        numeracao.retain(|_, n| *n != 17);
        numeracao.insert(id, 17);
        let player = world.jogadores.get_mut(id)?;
        let a = &mut player.atributos;
        for (valor, atributo) in (11..).zip([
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
        ]) {
            *atributo = valor;
        }
        let estado = &mut player.estado;
        (estado.condicao, estado.moral, estado.forma, estado.lesao) = (33, 61, 45, 3);
        let minimo = world.conjunto("padrao")?.notas.min_jogos_media_temporada;
        for _ in 0..minimo {
            apply(
                &mut world,
                Command::RegistrarNotaJogador {
                    jogador: Ref::Id(id),
                    half_stars: Some(14),
                    craque: false,
                },
            )?;
        }

        let view = player_drawer_view(&world, id)?;
        let pares: Vec<_> = view
            .attribute_groups
            .iter()
            .flat_map(|g| &g.attributes)
            .map(|a| (a.key.as_str(), a.value))
            .collect();
        assert_eq!(
            pares,
            [
                ("finalizacao", 11),
                ("passe", 12),
                ("drible", 13),
                ("cruzamento", 14),
                ("desarme", 15),
                ("cabeceio", 16),
                ("velocidade", 17),
                ("resistencia", 18),
                ("forca", 19),
                ("posicionamento", 20),
                ("decisao", 21),
                ("lideranca", 22),
                ("temperamento", 23),
                ("reflexo", 24),
                ("posicionamento", 25),
                ("saidaDoGol", 26),
            ]
        );
        let squad = squad_view(&world, clube)?;
        let linha = squad
            .professionals
            .iter()
            .find(|p| p.id == id.0)
            .ok_or("jogador ausente")?;
        assert_eq!(view.shirt_number, Some(17));
        assert_eq!(linha.shirt_number, Some(17));
        assert_eq!((&view.pos, view.overall), (&linha.pos, linha.overall));
        assert_eq!(
            (view.condition, view.tired, view.morale, view.form),
            (33, true, 61, 45)
        );
        assert_eq!(view.status_tag, SquadStatusDto::Lesionado { dias: 3 });
        assert_eq!(
            (view.matches_played, view.avg_rating_tenths),
            (minimo, Some(70))
        );
        Ok(())
    }

    #[test]
    fn player_drawer_without_club_has_no_club_shirt_or_band() -> Result<(), Box<dyn Error>> {
        let mut world = sample_game()?.sim_state().world.clone();
        let clube = world.clubes.get_mut(ClubId(0))?;
        let id = clube.juniores.remove(0);
        let view = player_drawer_view(&world, id)?;
        assert_eq!(view.club, None);
        assert_eq!(view.shirt_number, None);
        assert_eq!(view.potential_band, None);
        Ok(())
    }

    #[test]
    fn player_drawer_rejects_unknown_id_and_missing_session() -> Result<(), Box<dyn Error>> {
        let session = sample_game()?;
        for state in [Some(session.sim_state()), None] {
            assert!(matches!(
                player_drawer_dto(state, PlayerId(u32::MAX)),
                Err(EngineError::NotFound(_))
            ));
        }
        assert!(
            matches!(serialize_player(Some(&session), u32::MAX), Err(e) if e.to_string().contains("jogador nao encontrado"))
        );
        Ok(())
    }
}

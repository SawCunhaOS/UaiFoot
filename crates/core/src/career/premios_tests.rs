use super::*;
use crate::career::experiencia::tests::{IA, USUARIO, mundo};
use crate::{Applied, Artilheiro, ClubStats, CompetitionSummary, CoreError, GameEventKind, apply};

type TestResult = Result<(), CoreError>;

#[test]
fn tecnico_do_mes_sai_no_dia_1_com_mais_pontos() -> TestResult {
    let mut w = mundo()?;
    // no meio do mes, nada
    assert!(tecnico_do_mes(&w).is_empty());
    w.data = Date::new(2027, 2, 1)?;
    let c = tecnico_do_mes(&w);
    assert_eq!(
        c,
        vec![Command::RegistrarPremio(Premio {
            temporada: 2027,
            mes: 1,
            tipo: TipoPremio::TecnicoDoMes,
            vencedor: Premiado::Tecnico(USUARIO),
            vinculo: Some(Premiado::Clube(ClubId(0))),
            metrica: 3,
        })]
    );
    for x in c {
        assert!(matches!(
            apply(&mut w, x)?,
            Applied::Event {
                kind: GameEventKind::PremioConcedido(_),
                ..
            }
        ));
    }
    assert_eq!(w.premiacoes.de(Premiado::Tecnico(USUARIO)).count(), 1);
    // em marco, fevereiro nao teve jogo
    w.data = Date::new(2027, 3, 1)?;
    assert!(tecnico_do_mes(&w).is_empty());
    Ok(())
}

#[test]
fn premios_anuais_tecnicos_clubes_jogadores_artilharia_e_craque() -> TestResult {
    let mut w = mundo()?;
    // o atleta 1 do clube 0 teve media 9,0 em 10 jogos
    let n = &mut w.jogadores.get_mut(PlayerId(1))?.notas_temporada;
    for _ in 0..10 {
        n.registrar(Some(18));
    }
    let n = &mut w.jogadores.get_mut(PlayerId(12))?.notas_temporada;
    for _ in 0..10 {
        n.registrar(Some(12));
    }
    let comp = CompetitionId(0);
    let resumo = SeasonSummary {
        year: w.season,
        competitions: [(
            comp,
            CompetitionSummary {
                campeao: Some(ClubId(0)),
                clubes: [(
                    ClubId(0),
                    ClubStats {
                        jogos: 1,
                        vitorias: 1,
                        ..Default::default()
                    },
                )]
                .into(),
                artilharia: vec![Artilheiro {
                    jogador: PlayerId(3),
                    clube: ClubId(0),
                    gols: 5,
                }],
                ..Default::default()
            },
        )]
        .into(),
    };
    let titulos = [(USUARIO, 1)].into();
    for c in premios_anuais(&w, &resumo, &titulos) {
        apply(&mut w, c)?;
    }
    let ano: Vec<(TipoPremio, Premiado, i64)> = w
        .premiacoes
        .do_ano(w.season)
        .map(|p| (p.tipo, p.vencedor, p.metrica))
        .collect();
    assert_eq!(
        ano,
        vec![
            (TipoPremio::TecnicoDoAno, Premiado::Tecnico(USUARIO), 33),
            (TipoPremio::TecnicoRevelacao, Premiado::Tecnico(IA), 1),
            (TipoPremio::MelhorClube, Premiado::Clube(ClubId(0)), 33),
            (TipoPremio::BolaDeOuro, Premiado::Jogador(PlayerId(1)), 900),
            (
                TipoPremio::MelhorDaPosicao(Position::Mc),
                Premiado::Jogador(PlayerId(1)),
                900
            ),
            (TipoPremio::Artilheiro(comp), Premiado::Clube(ClubId(0)), 5),
        ]
    );
    let bola = w.premiacoes.de(Premiado::Jogador(PlayerId(1))).next();
    assert_eq!(
        bola.and_then(|p| p.vinculo),
        Some(Premiado::Clube(ClubId(0)))
    );
    // Craque: so quem ganhou premio (a forca de todos fica abaixo de 85)
    assert_eq!(w.premiacoes.craques, vec![PlayerId(1)]);
    // e uma vez so
    assert!(
        premios_anuais(&w, &resumo, &titulos)
            .iter()
            .all(|c| !matches!(c, Command::ConcederCraque { .. }))
    );
    Ok(())
}

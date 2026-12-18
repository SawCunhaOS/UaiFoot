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
            // item 17: a selecao geral (todos aqui sao MC: so a vaga 6)
            (
                TipoPremio::SelecaoDoAno {
                    competicao: None,
                    vaga: 6
                },
                Premiado::Jogador(PlayerId(1)),
                900
            ),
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

/// Uma liga `comp` no mundo, vigente desde 2000, e `jogos` partidas dela entre
/// os clubes 0 e 1, cada uma com as `notas` (jogador, meias, melhor em campo).
fn liga_com_jogos(
    w: &mut World,
    comp: CompetitionId,
    notas: &[(u32, u8, bool)],
    jogos: u32,
) -> TestResult {
    let def = uaifoot_rules::CompetitionDef {
        id: "liga".to_owned(),
        nome: "Liga".to_owned(),
        regras: "padrao".to_owned(),
        participantes: Vec::new(),
        estado: None,
        serie: None,
        renovacao: None,
        valid_from: 2000,
        valid_until: None,
        var_disponivel: false,
        var_padrao_ativo: false,
        impedimento_semiautomatico: false,
        var_revisa_escanteio: false,
        window: None,
        world_cup_pause: false,
        exclude_continental: false,
        virada: None,
        divisao: Some(1),
        fases: Vec::new(),
    };
    w.competicoes
        .insert(comp, crate::Competition { origem: None, def })?;
    let modelo = w.partidas.get(crate::MatchId(0))?.clone();
    for n in 0..jogos {
        let mut f = modelo.clone();
        f.mandante = ClubId(0);
        f.visitante = ClubId(1);
        f.fase = Some(crate::FaseId {
            competicao: comp,
            fase: 0,
        });
        f.resultado = Some(crate::MatchResult {
            gols_mandante: 1,
            gols_visitante: 0,
            acrescimos: [0, 0],
            penaltis: None,
            vencedor_desempate: None,
        });
        f.notas = notas
            .iter()
            .map(|&(j, meias, craque)| crate::PlayerMatchRating {
                player_id: PlayerId(j),
                half_stars: Some(meias),
                items: Vec::new(),
                is_man_of_the_match: craque,
            })
            .collect();
        w.partidas.insert(crate::MatchId(100 + n), f)?;
    }
    Ok(())
}

/// Itens 16 e 17: o craque soma notas e melhores em campo; quem jogou menos
/// que o minimo nao concorre; a selecao do campeonato vai sem aviso no feed.
#[test]
fn craque_e_selecao_do_campeonato_pelas_notas_e_melhores_em_campo() -> TestResult {
    let mut w = mundo()?;
    let comp = CompetitionId(7);
    // 1: notas 7,0 e sempre o melhor em campo; 2: notas 8,0 sem craque
    liga_com_jogos(&mut w, comp, &[(1, 14, true), (2, 16, false)], 3)?;
    let campanhas = por_competicao(&w, w.season);
    let c1 = campanhas[&comp][&PlayerId(1)];
    assert_eq!((c1.jogos, c1.soma_meias, c1.craques), (3, 42, 3));
    let resumo = SeasonSummary {
        year: w.season,
        competitions: Default::default(),
    };
    let comandos = premios_anuais(&w, &resumo, &BTreeMap::new());
    let sem_aviso: Vec<Premio> = comandos
        .iter()
        .filter_map(|c| match c {
            Command::Carreira(super::super::painel::ComandoCarreira::RegistrarPremios(p)) => {
                Some(p.clone())
            }
            _ => None,
        })
        .flatten()
        .collect();
    let craque = sem_aviso
        .iter()
        .find(|p| p.tipo == TipoPremio::CraqueDoCampeonato(comp))
        .ok_or(CoreError::InvalidRange)?;
    // 42 + 3 x 10 = 72 contra 48 do atleta 2
    assert_eq!(
        (craque.vencedor, craque.metrica),
        (Premiado::Jogador(PlayerId(1)), 72)
    );
    // a selecao do campeonato: a vaga de MC vai a melhor media (atleta 2)
    let mc = sem_aviso
        .iter()
        .find(|p| {
            p.tipo
                == TipoPremio::SelecaoDoAno {
                    competicao: Some(comp),
                    vaga: 6,
                }
        })
        .ok_or(CoreError::InvalidRange)?;
    assert_eq!(mc.vencedor, Premiado::Jogador(PlayerId(2)));
    // abaixo do minimo de jogos, ninguem
    let mut curto = mundo()?;
    liga_com_jogos(
        &mut curto,
        comp,
        &[(1, 14, true)],
        MIN_JOGOS_COMPETICAO as u32 - 1,
    )?;
    assert!(
        premios_anuais(&curto, &resumo, &BTreeMap::new())
            .iter()
            .all(|c| !matches!(
                c,
                Command::Carreira(super::super::painel::ComandoCarreira::RegistrarPremios(p))
                    if p.iter().any(|x| x.tipo.competicao() == Some(comp))
            ))
    );
    Ok(())
}

#[test]
fn selecao_ocupa_as_vagas_da_formacao_sem_repetir_jogador() {
    let c = [
        (PlayerId(5), Position::Zag, 900),
        (PlayerId(6), Position::Zag, 800),
        (PlayerId(7), Position::Zag, 700),
        (PlayerId(8), Position::Gol, 600),
    ];
    let s = montar_selecao(&c);
    assert_eq!(
        s,
        vec![
            (0, PlayerId(8), 600),
            (2, PlayerId(5), 900),
            (3, PlayerId(6), 800)
        ]
    );
}

/// Item 15: o titulo vai ao historico de cada profissional do campeao, uma
/// vez so.
#[test]
fn titulo_entra_no_historico_de_cada_jogador_do_elenco() -> TestResult {
    let mut w = mundo()?;
    let comp = CompetitionId(3);
    let elenco = w.clubes.get(ClubId(0))?.profissionais.clone();
    for _ in 0..2 {
        let c =
            comandos_titulo_jogadores(&w, 2027, comp, ClubId(0)).ok_or(CoreError::InvalidRange)?;
        apply(&mut w, c)?;
    }
    let esperado = [TituloJogador {
        temporada: 2027,
        competicao: comp,
        clube: ClubId(0),
    }];
    for j in &elenco {
        assert_eq!(w.premiacoes.titulos_do_jogador(*j), esperado);
    }
    let fora = w.clubes.get(ClubId(1))?.profissionais[0];
    assert!(w.premiacoes.titulos_do_jogador(fora).is_empty());
    Ok(())
}

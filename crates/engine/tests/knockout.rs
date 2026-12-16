//! Mata-mata ponta a ponta: pack -> `World` -> ciclo -> View, e as recusas.

// o teste le os fontes do pack
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::path::Path;

use uaifoot_core::{
    AllocatedId, Applied, Command, CoreError, Fixture, NewEntity, Ref, TipoPartida, TmpRef, World,
    apply, comandos_da_rodada, desempate_da_partida, resolve_tie,
};
use uaifoot_engine::{
    ClubId, CompetitionId, FaseId, FixedSaveOptions, GameSession, MatchId, ModoJogo, PackFiles,
    bracket_view, build_pack, league_table_view, load, new_game,
};

type TestResult = Result<(), Box<dyn Error>>;

const CLUBES: [&str; 8] = [
    "atletico-brumavento",
    "cacimba-dourada",
    "ferrolandia",
    "jatoba-rubro",
    "lagoa-cinzenta",
    "monte-farol",
    "porto-zimbro",
    "vila-quartzo",
];

fn read_dir(dir: &Path, prefix: &str, files: &mut PackFiles) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_dir() {
            read_dir(&entry.path(), &format!("{name}/"), files)?;
        } else {
            files.insert(name, fs::read(entry.path())?);
        }
    }
    Ok(())
}

/// O pack ficticio com uma copa de `n` clubes cuja unica fase e `fase`; o pack
/// comeca em 29/11/2026.
fn pack(n: usize, fase: &str) -> Result<PackFiles, Box<dyn Error>> {
    let mut files = PackFiles::new();
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/mini");
    read_dir(&sample, "", &mut files)?;
    let participantes = CLUBES.iter().take(n).map(|c| format!("{c:?}"));
    let copa = format!(
        r#"(id: "copa", nome: "Copa", regras: "padrao", participantes: [{}],
        valid_from: 2026, valid_until: None, fases: [{fase}])"#,
        participantes.collect::<Vec<_>>().join(", ")
    );
    files.insert("competicoes/copa.ron".to_owned(), copa.into_bytes());
    files.insert(
        "calendario.ron".to_owned(),
        b"(competicoes: [\"copa\"])".to_vec(),
    );
    Ok(files)
}

fn game(n: usize, fase: &str) -> Result<GameSession, Box<dyn Error>> {
    game_seeded(n, fase, 42)
}

fn game_seeded(n: usize, fase: &str, seed: u64) -> Result<GameSession, Box<dyn Error>> {
    let (bytes, _) = build_pack(&pack(n, fase)?)?;
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: 0,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    Ok(new_game(&bytes, seed, options)?)
}

const COPA: &str = "Knockout((entrada: Fixed(8), jogos: TwoLegs, mando: BetterSeed,
    sorteio: Seeded, datas: [(mes: 11, dia: 29), (mes: 12, dia: 1), (mes: 12, dia: 3),
    (mes: 12, dia: 5), (mes: 12, dia: 7), (mes: 12, dia: 9)]))";

/// A competicao `copa` e a primeira em ordem de `id`.
const FASE: FaseId = FaseId {
    competicao: CompetitionId(0),
    fase: 0,
};

fn advance(session: &mut GameSession, days: u16) -> TestResult {
    for _ in 0..days {
        session.advance()?;
    }
    Ok(())
}

#[test]
fn knockout_plays_every_round_up_to_the_champion() -> TestResult {
    let mut session = game(8, COPA)?;
    advance(&mut session, 1)?;
    let world = &session.sim_state().world;
    let chave = &world.chaves[&FASE];
    assert_eq!((chave.temporada, chave.rodadas.len()), (2026, 1));
    // os `MatchId` seguem a ordem (confronto, jogo)
    let ids: Vec<u32> = chave.rodadas[0]
        .iter()
        .flat_map(|c| std::iter::once(c.ida).chain(c.volta))
        .map(|id| id.0)
        .collect();
    assert_eq!(ids.len(), 8);
    assert!(ids.windows(2).all(|w| w[1] == w[0] + 1), "{ids:?}");
    // cruzamento fixo: 1 x 8 primeiro, com o melhor colocado decidindo em casa
    let primeiro = chave.rodadas[0][0];
    assert_eq!(primeiro.clubes, [chave.clubes[7], chave.clubes[0]]);
    for partida in [Some(primeiro.ida), primeiro.volta].into_iter().flatten() {
        let fixture = world.partidas.get(partida)?;
        assert!(!desempate_da_partida(world, partida, fixture)?.campo_neutro);
    }

    // salvar e carregar no meio de um confronto nao muda nada
    let mut resumed = load(&session.save()?)?;
    advance(&mut session, 10)?;
    advance(&mut resumed, 10)?;
    assert_eq!(session.content_hash()?, resumed.content_hash()?);

    let world = &session.sim_state().world;
    let chave = &world.chaves[&FASE];
    let tamanhos: Vec<_> = chave.rodadas.iter().map(Vec::len).collect();
    assert_eq!(tamanhos, [4, 2, 1]);
    for (r, rodada) in chave.rodadas.iter().enumerate() {
        for (i, c) in rodada.iter().enumerate() {
            let ida = world.partidas.get(c.ida)?;
            let volta = world.partidas.get(c.volta.ok_or("sem volta")?)?;
            assert_eq!(ida.tipo, TipoPartida::Copa);
            assert_eq!(
                (volta.mandante, volta.visitante),
                (ida.visitante, ida.mandante)
            );
            let primeiro = ida.resultado.ok_or("ida sem resultado")?;
            let segundo = volta.resultado.ok_or("volta sem resultado")?;
            // a ida aceita o empate
            assert_eq!(primeiro.penaltis, None);
            let vencedor = resolve_tie(c.clubes, &primeiro, Some(&segundo))?;
            assert_eq!(c.vencedor, Some(vencedor));
            // so quem venceu o par de confrontos anterior segue
            if r > 0 {
                let anteriores: BTreeSet<ClubId> = chave.rodadas[r - 1][2 * i..2 * i + 2]
                    .iter()
                    .filter_map(|c| c.vencedor)
                    .collect();
                assert_eq!(anteriores, c.clubes.into_iter().collect());
            }
        }
    }

    let view = bracket_view(session.sim_state(), FASE)?;
    assert_eq!(view.rodadas.len(), 3);
    assert_eq!(view.rodadas_total, 3);
    // tela 82: as datas de cada rodada sao as dos jogos que ela abriu
    let datas: Vec<Vec<_>> = view
        .rodadas
        .iter()
        .map(|r| {
            vec![
                r[0].ida.data,
                r[0].volta.as_ref().map_or(r[0].ida.data, |v| v.data),
            ]
        })
        .collect();
    assert_eq!(view.datas, datas);
    assert_eq!(view.sede, None);
    let decisao = &view.rodadas[2][0];
    assert!(decisao.agregado.is_some() && decisao.vencedor.is_some());
    assert!(decisao.nomes.iter().all(|n| !n.starts_with('#')));
    assert!(matches!(
        league_table_view(session.sim_state(), FASE),
        Err(uaifoot_engine::EngineError::Core(
            uaifoot_core::CoreError::NotFound { kind: "Liga", .. }
        ))
    ));

    // o ano seguinte abre uma chave nova
    advance(&mut session, 365)?;
    assert_eq!(session.sim_state().world.chaves[&FASE].temporada, 2027);
    Ok(())
}

#[test]
fn a_neutral_final_names_the_venue_and_never_ends_tied() -> TestResult {
    let fase = r#"Final((entrada: Fixed(2), jogos: Single,
        mando: NeutralVenue(stadium: "estadio-farol"), sorteio: Open,
        datas: [(mes: 11, dia: 29)]))"#;
    let mut session = game(2, fase)?;
    advance(&mut session, 1)?;
    let view = bracket_view(session.sim_state(), FASE)?;
    assert!(view.sede.is_some());
    let jogo = &view.rodadas[0][0];
    let [a, b] = jogo.ida.placar.ok_or("sem placar")?;
    assert_eq!(a == b, jogo.penaltis.is_some());
    assert!(jogo.vencedor.is_some() && jogo.volta.is_none());
    let world = &session.sim_state().world;
    let partida = jogo.ida.partida;
    assert!(desempate_da_partida(world, partida, world.partidas.get(partida)?)?.campo_neutro);

    // sede que sumiu do mundo: recusa antes do sorteio, sem panico
    let mut state = game(2, fase)?.sim_state().clone();
    let ids: Vec<_> = state.world.estadios.iter().map(|(id, _)| id).collect();
    for id in ids {
        state.world.estadios.get_mut(id)?.origem = None;
    }
    assert!(matches!(
        comandos_da_rodada(&state.world, 42, FASE, 2026, &Default::default()),
        Err(CoreError::InvalidBracket { .. })
    ));
    Ok(())
}

#[test]
fn pack_validation_refuses_a_bad_bracket() -> TestResult {
    let datas = "datas: [(mes: 11, dia: 29), (mes: 12, dia: 1)]";
    let impar = format!(
        "Knockout((entrada: Fixed(6), jogos: Single, mando: Draw, sorteio: Open, {datas}))"
    );
    let sem_sede = r#"Final((entrada: Fixed(2), jogos: Single,
        mando: NeutralVenue(stadium: "nao-existe"), sorteio: Open,
        datas: [(mes: 11, dia: 29)]))"#;
    for (n, fase) in [(6, impar.as_str()), (2, sem_sede), (4, COPA)] {
        let erro = build_pack(&pack(n, fase)?)
            .err()
            .ok_or("pack aceito")?
            .to_string();
        assert!(erro.contains("competitions.invalid_bracket"), "{erro}");
    }
    Ok(())
}

#[test]
fn apply_refuses_incoherent_bracket_commands() -> TestResult {
    // uma segunda fase, para haver partida de outra fase; em outras datas, que
    // um clube nao joga duas vezes no dia
    let mut depois = COPA.to_owned();
    for (de, para) in [(9, 21), (7, 19), (5, 17), (3, 15), (1, 13)] {
        depois = depois.replace(&format!("dia: {de})"), &format!("dia: {para})"));
    }
    depois = depois.replace("(mes: 11, dia: 29)", "(mes: 12, dia: 11)");
    let mut session = game(8, &format!("{COPA}, {depois}"))?;
    advance(&mut session, 3)?;
    // a primeira rodada terminou e a segunda ainda nao abriu
    let before = session.sim_state().world.clone();
    let chave = before.chaves[&FASE].clone();
    let decidido = chave.rodadas[0][0];
    let vencedor = decidido.vencedor.ok_or("sem vencedor")?;
    let perdedor = decidido
        .clubes
        .into_iter()
        .find(|&c| c != vencedor)
        .ok_or("sem perdedor")?;
    let avancar = |vencedor| Command::AvancarVencedor {
        fase: FASE,
        partida: decidido.volta.unwrap_or(decidido.ida),
        vencedor,
    };
    // reabrir o confronto para tentar avancar o perdedor
    let mut aberto = before.clone();
    aberto.chaves.get_mut(&FASE).ok_or("sem chave")?.rodadas[0][0].vencedor = None;
    let mut world = aberto.clone();
    assert!(matches!(
        apply(&mut world, avancar(perdedor)),
        Err(uaifoot_core::CoreError::InvalidBracket {
            motivo: "o vencedor difere do apurado nas partidas"
        })
    ));
    assert_eq!(world, aberto);
    apply(&mut world, avancar(vencedor))?;
    assert_eq!(world, before);
    // duas vezes
    assert!(matches!(
        apply(&mut world, avancar(vencedor)),
        Err(uaifoot_core::CoreError::InvalidBracket {
            motivo: "a partida nao decide um confronto aberto"
        })
    ));

    let rodada = |temporada, clubes, confrontos| Command::AbrirRodada {
        fase: FASE,
        temporada,
        clubes,
        confrontos,
    };
    // proxima rodada sem todos os vencedores, ou com partidas ja disputadas
    let velhas: Vec<Vec<_>> = chave.rodadas[0]
        .iter()
        .take(2)
        .map(|c| std::iter::once(c.ida).chain(c.volta).map(Ref::Id).collect())
        .collect();
    for mut world in [aberto, before.clone()] {
        let antes = world.clone();
        let comando = rodada(chave.temporada, chave.clubes.clone(), velhas.clone());
        assert!(matches!(
            apply(&mut world, comando),
            Err(CoreError::InvalidBracket { .. })
        ));
        assert_eq!(world, antes);
    }

    // daqui em diante, partidas novas e sem resultado: so um defeito por caso
    let w: Vec<ClubId> = chave.rodadas[0].iter().filter_map(|c| c.vencedor).collect();
    let &[a, b, c, d] = w.as_slice() else {
        return Err("a primeira rodada tem 4 vencedores".into());
    };
    let outra = FaseId { fase: 1, ..FASE };
    let ida_e_volta = |x, y| vec![(x, y), (y, x)];
    let certa = vec![ida_e_volta(a, b), ida_e_volta(c, d)];
    let (temporada, clubes) = (chave.temporada, chave.clubes.clone());
    let mut trocados = clubes.clone();
    trocados.swap(0, 1);
    // a primeira rodada de uma temporada nova, com um clube em dois confrontos
    let repetido = [(0, 1), (0, 2), (3, 4), (5, 6)]
        .map(|(x, y)| ida_e_volta(clubes[x], clubes[y]))
        .to_vec();
    let casos = [
        (
            "chave cruzada",
            FASE,
            temporada,
            clubes.clone(),
            vec![ida_e_volta(a, c), ida_e_volta(b, d)],
        ),
        (
            "clube repetido",
            FASE,
            temporada + 1,
            clubes.clone(),
            repetido,
        ),
        (
            "volta sem inverter",
            FASE,
            temporada,
            clubes.clone(),
            vec![vec![(a, b), (a, b)], ida_e_volta(c, d)],
        ),
        (
            "confrontos a menos",
            FASE,
            temporada,
            clubes.clone(),
            vec![ida_e_volta(a, b)],
        ),
        (
            "jogos a menos",
            FASE,
            temporada,
            clubes.clone(),
            vec![vec![(a, b)], ida_e_volta(c, d)],
        ),
        (
            "outra fase",
            outra,
            temporada,
            clubes.clone(),
            certa.clone(),
        ),
        (
            "temporada antiga",
            FASE,
            temporada - 1,
            clubes.clone(),
            certa.clone(),
        ),
        ("outros clubes", FASE, temporada, trocados, certa.clone()),
    ];
    for (caso, fase_das_partidas, temporada, clubes, confrontos) in casos {
        let mut world = before.clone();
        let refs = criar(&mut world, fase_das_partidas, &confrontos)?;
        let antes = world.clone();
        let erro = apply(&mut world, rodada(temporada, clubes, refs));
        assert!(
            matches!(erro, Err(CoreError::InvalidBracket { .. })),
            "{caso}: {erro:?}"
        );
        assert_eq!(world, antes, "{caso}");
    }
    // o controle: sem defeito a rodada entra
    let mut world = before.clone();
    let refs = criar(&mut world, FASE, &certa)?;
    apply(&mut world, rodada(temporada, clubes, refs))?;
    assert_eq!(world.chaves[&FASE].rodadas.len(), 2);
    Ok(())
}

/// Cria as partidas de cada confronto, `(mandante, visitante)` por jogo.
fn criar(
    world: &mut World,
    fase: FaseId,
    confrontos: &[Vec<(ClubId, ClubId)>],
) -> Result<Vec<Vec<Ref<MatchId>>>, Box<dyn Error>> {
    let modelo: Fixture = world
        .partidas
        .iter()
        .find(|(_, f)| f.fase.is_some())
        .map(|(_, f)| f.clone())
        .ok_or("sem partida de copa")?;
    let mut criar = |(mandante, visitante)| -> Result<Ref<MatchId>, Box<dyn Error>> {
        let fixture = Fixture {
            mandante,
            visitante,
            fase: Some(fase),
            resultado: None,
            notas: Vec::new(),
            ..modelo.clone()
        };
        let comando = Command::Create {
            tmp: TmpRef(0),
            entity: NewEntity::Fixture(fixture),
        };
        match apply(world, comando)? {
            Applied::Created(AllocatedId::Match(id)) => Ok(Ref::Id(id)),
            outro => Err(format!("{outro:?}").into()),
        }
    };
    confrontos
        .iter()
        .map(|jogos| jogos.iter().map(|&j| criar(j)).collect())
        .collect()
}

#[test]
fn a_two_leg_shootout_shows_in_the_tie_order() -> TestResult {
    let mut vistos = 0;
    for seed in 0..40 {
        let mut session = game_seeded(8, COPA, seed)?;
        advance(&mut session, 11)?;
        let view = bracket_view(session.sim_state(), FASE)?;
        for tie in view.rodadas.iter().flatten() {
            let Some(penaltis) = tie.penaltis else {
                continue;
            };
            let volta = tie.volta.as_ref().ok_or("sem volta")?;
            let [i1, i2] = tie.ida.placar.ok_or("sem ida")?;
            let [v1, v2] = volta.placar.ok_or("sem volta")?;
            // o agregado esta empatado e na ordem de `clubes`
            let soma = [u16::from(i1) + u16::from(v2), u16::from(i2) + u16::from(v1)];
            assert_eq!(tie.agregado, Some(soma), "seed {seed}");
            assert_eq!(soma[0], soma[1], "seed {seed}");
            // o placar da disputa tambem: o maior lado e o vencedor
            let maior = usize::from(penaltis[1] > penaltis[0]);
            assert_ne!(penaltis[0], penaltis[1]);
            assert_eq!(tie.vencedor, Some(tie.clubes[maior]), "seed {seed}");
            // a volta grava `[mandante, visitante]`, o inverso da ida
            let world = &session.sim_state().world;
            let resultado = world.partidas.get(volta.partida)?.resultado;
            let [casa, fora] = resultado.and_then(|r| r.penaltis).ok_or("sem disputa")?;
            assert_eq!(penaltis, [fora, casa]);
            vistos += 1;
        }
        if vistos > 0 {
            return Ok(());
        }
    }
    Err("nenhum confronto de ida e volta foi aos penaltis".into())
}

#[test]
fn the_better_seed_hosts_the_return_in_every_round() -> TestResult {
    for seed in 0..40 {
        let mut session = game_seeded(8, COPA, seed)?;
        advance(&mut session, 11)?;
        let chave = &session.sim_state().world.chaves[&FASE];
        assert_eq!(chave.rodadas.len(), 3);
        let campanha = |clube| chave.clubes.iter().position(|&c| c == clube);
        for tie in chave.rodadas.iter().flatten() {
            assert!(
                campanha(tie.clubes[1]) < campanha(tie.clubes[0]),
                "seed {seed}"
            );
        }
        // basta uma rodada em que a ordem da chave inverte a da campanha
        let invertida = chave.rodadas.iter().take(2).any(|r| {
            r.chunks(2).any(|par| match par {
                [x, y] => x.vencedor.and_then(campanha) > y.vencedor.and_then(campanha),
                _ => false,
            })
        });
        if invertida {
            return Ok(());
        }
    }
    Err("a ordem da chave sempre seguiu a campanha".into())
}

#[test]
fn a_cup_whose_first_date_passed_opens_only_next_year() -> TestResult {
    let atrasada = COPA.replacen("(mes: 11, dia: 29)", "(mes: 11, dia: 28)", 1);
    let mut session = game(8, &atrasada)?;
    let da_copa = |world: &World| {
        world
            .partidas
            .iter()
            .filter(|(_, f)| f.fase.is_some())
            .count()
    };
    // 29/11 a 31/12/2026
    advance(&mut session, 33)?;
    let world = &session.sim_state().world;
    assert!(world.chaves.is_empty());
    assert_eq!(da_copa(world), 0);

    advance(&mut session, 1)?;
    let world = &session.sim_state().world;
    assert_eq!(world.chaves[&FASE].temporada, 2027);
    assert_eq!(da_copa(world), 8);
    Ok(())
}

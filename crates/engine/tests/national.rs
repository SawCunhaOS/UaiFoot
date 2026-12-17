//! O calendario nacional ficticio (`data/sample`) jogado de ponta a ponta: o
//! `pack validate` nao prova que as vagas se resolvem na virada.

// o teste le os fontes do pack
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::path::Path;

use uaifoot_core::match_sim::laws::max_trocas;
use uaifoot_core::{SimState, TipoPartida, World, classificar_fase, limite_de_trocas};
use uaifoot_engine::{
    ClubId, CompetitionId, FaseId, FixedSaveOptions, ModoJogo, PackFiles, StandingView, build_pack,
    group_tables_view, history_seasons, league_table_view, new_game, season_history_view,
};

type TestResult = Result<(), Box<dyn Error>>;

/// A seed do save, que tambem desempata as tabelas.
const SEED: u64 = 42;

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

/// Os clubes de cada fase, por `(serie, fase)`.
type Clubes = BTreeMap<(String, u16), Vec<ClubId>>;

/// Toda fase de toda competicao vigente na `temporada` foi disputada ate o fim;
/// devolve os clubes de cada uma.
fn disputadas(world: &World, temporada: u16) -> Result<Clubes, Box<dyn Error>> {
    let mut clubes = BTreeMap::new();
    for (id, competicao) in world.competicoes.iter() {
        let def = &competicao.def;
        if !def.vigente(temporada) {
            continue;
        }
        for (indice, stage) in (0u16..).zip(&def.fases) {
            let fase = FaseId {
                competicao: CompetitionId(id.0),
                fase: indice,
            };
            let nome = format!("{temporada} {} fase {indice}", def.id);
            let da_fase = if let Some((_, rodadas)) = stage.eliminatoria() {
                let chave = world.chaves.get(&fase).ok_or_else(|| nome.clone())?;
                assert_eq!(chave.temporada, temporada, "{nome}");
                assert_eq!(chave.rodadas.len(), rodadas, "{nome}");
                let decididos = chave.rodadas.iter().flatten();
                assert!(
                    decididos.into_iter().all(|c| c.vencedor.is_some()),
                    "{nome}"
                );
                chave.clubes.clone()
            } else {
                let liga = world.ligas.get(&fase).ok_or_else(|| nome.clone())?;
                assert_eq!(liga.temporada, temporada, "{nome}");
                let jogos = match stage {
                    uaifoot_core::rules::StageDef::League(l) => l.jogos(),
                    uaifoot_core::rules::StageDef::Groups(g) => g.jogos(),
                    _ => 0,
                };
                assert_eq!(liga.registro.partidas.len(), jogos, "{nome}");
                liga.clubes.clone()
            };
            let distintos: BTreeSet<_> = da_fase.iter().collect();
            assert_eq!(distintos.len(), usize::from(stage.clubes()), "{nome}");
            clubes.insert((def.serie_id().to_owned(), indice), da_fase);
        }
    }
    Ok(clubes)
}

/// Os clubes das posicoes `de..=ate` de cada grupo (ou da liga) da fase.
fn posicoes(
    world: &World,
    id: (&str, u16),
    temporada: u16,
    (de, ate): (usize, usize),
) -> Result<BTreeSet<ClubId>, Box<dyn Error>> {
    let fase = fase_de(world, id, temporada)?;
    let liga = world.ligas.get(&fase).ok_or("sem liga")?;
    let tabelas = classificar_fase(world.liga_def(fase)?, liga, SEED, fase)?;
    Ok(tabelas
        .iter()
        .flat_map(|t| t.iter().take(ate).skip(de - 1).map(|l| l.clube))
        .collect())
}

/// A fase da competicao da `serie` vigente na `temporada`.
fn fase_de(world: &World, (serie, fase): (&str, u16), temporada: u16) -> Result<FaseId, String> {
    world
        .competicoes
        .iter()
        .find(|(_, c)| c.def.serie_id() == serie && c.def.vigente(temporada))
        .map(|(id, _)| FaseId {
            competicao: id,
            fase,
        })
        .ok_or_else(|| format!("{temporada} sem {serie}"))
}

/// `(quem jogou a rodada, os vencedores)` de uma rodada eliminatoria.
fn rodada(
    world: &World,
    id: (&str, u16),
    temporada: u16,
    indice: usize,
) -> Result<(BTreeSet<ClubId>, BTreeSet<ClubId>), Box<dyn Error>> {
    let chave = world
        .chaves
        .get(&fase_de(world, id, temporada)?)
        .ok_or("sem chave")?;
    let confrontos = chave.rodadas.get(indice).ok_or("sem rodada")?;
    Ok((
        confrontos.iter().flat_map(|c| c.clubes).collect(),
        confrontos.iter().filter_map(|c| c.vencedor).collect(),
    ))
}

/// O que a `temporada` encerrada obriga na seguinte.
struct Destino {
    /// As Series A, B e C inteiras.
    divisoes: [(&'static str, BTreeSet<ClubId>); 3],
    /// Quem tem de estar na Serie D.
    na_serie_d: BTreeSet<ClubId>,
    supercopa: BTreeSet<ClubId>,
    /// Os campeoes da Libertadores e da Sul-Americana.
    recopa: BTreeSet<ClubId>,
}

fn destino(world: &World, t: u16) -> Result<Destino, Box<dyn Error>> {
    let faixa = |id, de, ate| posicoes(world, id, t, (de, ate));
    let (no_playoff, sobem_b) = rodada(world, ("serie-b", 1), t, 0)?;
    let (semifinalistas, _) = rodada(world, ("serie-d", 1), t, 4)?;
    let (terceira_fase, _) = rodada(world, ("serie-d", 1), t, 1)?;
    let (quartas, _) = rodada(world, ("serie-d", 1), t, 3)?;
    let (quartas_eliminados, sobem_d) = rodada(world, ("serie-d", 2), t, 0)?;
    // 2027: liga de 24 com 2 rebaixados; depois, 2 grupos de 14 com 3 cada
    let (fim_do_meio, ultima) = if t == 2027 { (22, 24) } else { (11, 14) };
    let inicio_do_meio = if t == 2027 { 9 } else { 5 };

    let mut a = faixa(("serie-a", 0), 1, 16)?;
    a.extend(faixa(("serie-b", 0), 1, 2)?);
    a.extend(&sobem_b);
    let mut b = faixa(("serie-a", 0), 17, 20)?;
    b.extend(no_playoff.difference(&sobem_b));
    b.extend(faixa(("serie-b", 0), 7, 16)?);
    b.extend(faixa(("serie-c", 1), 1, 2)?);
    let mut c = faixa(("serie-b", 0), 17, 20)?;
    c.extend(faixa(("serie-c", 1), 3, 4)?);
    c.extend(faixa(("serie-c", 0), inicio_do_meio, fim_do_meio)?);
    c.extend(&semifinalistas);
    c.extend(&sobem_d);

    let mut na_serie_d = faixa(("serie-c", 0), fim_do_meio + 1, ultima)?;
    na_serie_d.extend(quartas_eliminados.difference(&sobem_d));
    na_serie_d.extend(terceira_fase.difference(&quartas));

    let (_, campeao_da_copa) = rodada(world, ("copa-do-brasil", 8), t, 0)?;
    let mut supercopa = campeao_da_copa;
    // na dobradinha, o vice da Serie A
    let lideres = faixa(("serie-a", 0), 1, 1)?;
    supercopa.extend(if lideres.is_subset(&supercopa) {
        faixa(("serie-a", 0), 2, 2)?
    } else {
        lideres
    });
    // frente LB: a final e a ultima fase, em jogo unico
    let (_, mut recopa) = rodada(world, ("libertadores", 7), t, 0)?;
    recopa.extend(rodada(world, ("sul-americana", 5), t, 0)?.1);
    Ok(Destino {
        divisoes: [("serie-a", a), ("serie-b", b), ("serie-c", c)],
        na_serie_d,
        supercopa,
        recopa,
    })
}

/// Nenhum clube joga duas vezes no mesmo dia.
fn sem_choques(world: &World, temporada: u16) {
    let mut vistos = BTreeSet::new();
    let da_temporada = world
        .partidas
        .iter()
        .filter(|(_, f)| f.data.year() == i32::from(temporada));
    for (_, f) in da_temporada {
        for clube in [f.mandante, f.visitante] {
            assert!(vistos.insert((f.data, clube)), "{:?} {clube:?}", f.data);
        }
    }
    assert!(!vistos.is_empty(), "{temporada} sem jogos");
}

/// Story 13.4: Libertadores e Sul-Americana so jogam nas datas reservadas, e
/// os brasileiros classificados ficam fora das copas regionais.
fn continentais_nas_datas_reservadas(
    world: &World,
    temporada: u16,
    clubes: &Clubes,
) -> Result<(), Box<dyn Error>> {
    let reservadas: BTreeSet<_> = world
        .calendario
        .continental_reserve
        .iter()
        .map(|d| uaifoot_core::Date::new(i32::from(temporada), d.mes, d.dia))
        .collect::<Result<_, _>>()?;
    for (_, f) in world.partidas.iter() {
        let Some(fase) = f.fase else { continue };
        let def = &world.competicoes.get(fase.competicao)?.def;
        // o Mundial e o Super Mundial tem datas proprias, fora da reserva
        let reservada = ["libertadores", "sul-americana"].contains(&def.id.as_str());
        if f.data.year() == i32::from(temporada) && reservada {
            assert!(reservadas.contains(&f.data), "{} {:?}", def.id, f.data);
        }
    }
    // os brasileiros da Libertadores e da Sul-Americana do ano
    let classificados: BTreeSet<ClubId> = [
        ("libertadores", 1),
        ("libertadores", 3),
        ("sul-americana", 0),
    ]
    .iter()
    .flat_map(|&(s, i)| clubes[&(s.to_owned(), i)].iter().copied())
    .filter(|c| !world.clubes_estrangeiros.contains(c))
    .collect();
    for regional in ["copa-do-nordeste", "copa-verde", "copa-sul-sudeste"] {
        let jogaram = &clubes[&(regional.to_owned(), 0)];
        assert!(
            jogaram.iter().all(|c| !classificados.contains(c)),
            "{temporada} {regional}"
        );
    }
    Ok(())
}

/// As competicoes de selecoes da temporada: eliminatorias das 6 confederacoes e,
/// em 2028, os torneios continentais.
fn nacionais(temporada: u16) -> usize {
    if temporada == 2028 { 12 } else { 6 }
}

/// As continentais de clubes da temporada (Epico 13 e Story 20.1).
fn continentais(temporada: u16) -> usize {
    // Libertadores, Sul-Americana, Recopa, Mundial, Liga dos Campeoes, Liga
    // Europa, as 3 finais das outras confederacoes e, em 2029, o Super Mundial
    if temporada == 2029 { 10 } else { 9 }
}

/// As tabelas de cada fase de pontos, uma por grupo.
type Tabelas = BTreeMap<FaseId, Vec<Vec<StandingView>>>;

/// As tabelas das fases de pontos da `temporada`, pelas Views correntes.
fn tabelas(state: &SimState, temporada: u16) -> Result<Tabelas, Box<dyn Error>> {
    let mut tabelas = Tabelas::new();
    for (&fase, liga) in &state.world.ligas {
        if liga.temporada != temporada {
            continue;
        }
        let grupos = match state.world.fase_def(fase)? {
            uaifoot_core::rules::StageDef::Groups(_) => group_tables_view(state, fase)?.grupos,
            _ => vec![league_table_view(state, fase)?.tabela],
        };
        tabelas.insert(fase, grupos);
    }
    Ok(tabelas)
}

/// Tela 78: no dia do Novo jogo as competicoes ainda nao abriram, e a meta
/// da diretoria de cada clube sai da lista de participantes do pack.
#[test]
fn clubs_to_pick_carry_the_board_goal_of_each_competition() -> TestResult {
    use uaifoot_core::career::metas::AlvoMeta;
    let mut files = PackFiles::new();
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample");
    read_dir(&sample, "", &mut files)?;
    let (pack, _) = build_pack(&files)?;
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: 0,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    let session = new_game(&pack, SEED, options)?;
    let lista = uaifoot_engine::novo_jogo::clubes_para_escolha(&session.sim_state().world)?;
    // os clubes estrangeiros jogam ligas fora do calendario simulado
    let serie_a = lista.iter().filter(|c| c.divisao == 1);
    assert!(serie_a.clone().count() >= 20);
    assert!(
        serie_a.clone().all(|c| !c.metas.is_empty()),
        "clube sem meta"
    );
    assert!(
        serie_a
            .flat_map(|c| &c.metas)
            .any(|m| m.alvo == AlvoMeta::Posicao(8))
    );
    assert!(
        lista
            .iter()
            .flat_map(|c| &c.metas)
            .all(|m| !m.nome.is_empty())
    );
    Ok(())
}

/// As ligas proprias dos estrangeiros sem liga no pack de amostra (frente SC:
/// sem a do Brasil, cujos clubes sao de liga).
const LIGAS_PROPRIAS: usize = 10;

/// Tres temporadas cobrem a transicao da Serie C e da Copa do Brasil (2028) e o
/// formato definitivo da Serie D (2029).
#[test]
fn the_national_sample_pack_plays_three_seasons() -> TestResult {
    let mut files = PackFiles::new();
    // crates/engine/ -> raiz do workspace
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample");
    read_dir(&sample, "", &mut files)?;
    let (pack, _) = build_pack(&files)?;
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: 0,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    let mut session = new_game(&pack, SEED, options)?;
    let mut anterior: Option<Destino> = None;
    // as tabelas como estavam ao fim de cada temporada
    let mut capturadas = BTreeMap::new();
    for temporada in 2027..=2029 {
        for _ in 0..366 {
            if session.sim_state().world.season != temporada {
                break;
            }
            session.advance()?;
        }
        let world = &session.sim_state().world;
        assert_eq!(world.season, temporada + 1, "sem virada");
        capturadas.insert(temporada, tabelas(session.sim_state(), temporada)?);
        let clubes = disputadas(world, temporada)?;
        let de = |serie: &str, fase| {
            clubes
                .get(&(serie.to_owned(), fase))
                .ok_or_else(|| format!("{temporada} sem {serie}"))
        };
        // 27 estaduais, 3 regionais, Supercopa, Copa do Brasil e 4 series, mais
        // as eliminatorias de 6 confederacoes e, em 2028, os 6 torneios; e as
        // ligas proprias dos estrangeiros sem liga (frente SB)
        let series: BTreeSet<&str> = clubes.keys().map(|(s, _)| s.as_str()).collect();
        let proprias = series.iter().filter(|s| s.starts_with("liga-ext-")).count();
        assert_eq!(proprias, LIGAS_PROPRIAS, "{series:?}");
        assert_eq!(
            series.len(),
            36 + nacionais(temporada) + continentais(temporada) + LIGAS_PROPRIAS
        );
        // frente LB (regulamento de 2026): 1a fase com 6 estrangeiros, 2a
        // com 2 brasileiros, 11 estrangeiros e os 3 vencedores, 3a com 8; nos
        // 8 grupos de 4, 5 brasileiros diretos, 23 estrangeiros e os 4 da 3a
        let estrangeiros = |clubes: &[ClubId]| {
            clubes
                .iter()
                .filter(|c| world.clubes_estrangeiros.contains(c))
                .count()
        };
        let lib = |f| de("libertadores", f).map(|c| c.len());
        assert_eq!(
            (lib(0)?, lib(1)?, lib(2)?, lib(3)?, lib(4)?),
            (6, 16, 8, 32, 16)
        );
        assert_eq!(estrangeiros(de("libertadores", 0)?), 6);
        assert_eq!(estrangeiros(de("libertadores", 1)?), 14);
        let grupos = de("libertadores", 3)?;
        assert!((23..=27).contains(&estrangeiros(grupos)), "{temporada}");
        // Sul-Americana: 6 brasileiros, 22 estrangeiros e os 4 perdedores da
        // 3a fase da Libertadores, sem ninguem dos grupos dela; os 8 3os
        // desses grupos vao aos playoffs contra os 2os
        let sula = de("sul-americana", 0)?;
        assert_eq!(sula.len(), 32);
        assert!((22..=26).contains(&estrangeiros(sula)), "{temporada}");
        assert!(sula.iter().all(|c| !grupos.contains(c)), "{temporada}");
        let terceira = de("libertadores", 2)?;
        assert_eq!(sula.iter().filter(|c| terceira.contains(c)).count(), 4);
        let playoffs = de("sul-americana", 1)?;
        assert_eq!(playoffs.len(), 16);
        assert_eq!(playoffs.iter().filter(|c| grupos.contains(c)).count(), 8);
        assert_eq!(de("sul-americana", 2)?.len(), 16);
        assert_eq!(de("recopa", 0)?.len(), 2);
        // Mundial: 4 na repescagem e o campeao da Libertadores na chave final
        let (_, campeao) = rodada(world, ("libertadores", 7), temporada, 0)?;
        assert_eq!(estrangeiros(de("mundial-de-clubes", 0)?), 4);
        let chave = de("mundial-de-clubes", 1)?;
        assert!(campeao.iter().all(|c| chave.contains(c)), "{temporada}");
        // Story 20.1: sem liga ativa da Uefa, a Liga dos Campeoes e dos gerados
        // (32 em 8 grupos de 4: o `new_game` gera os que o pack nao traz),
        // oitavas de 16, e o campeao dela vai ao Mundial
        let ldc = de("liga-dos-campeoes", 0)?;
        assert_eq!((ldc.len(), estrangeiros(ldc)), (32, 32), "{temporada}");
        assert_eq!(de("liga-dos-campeoes", 1)?.len(), 16);
        let (_, europeu) = rodada(world, ("liga-dos-campeoes", 4), temporada, 0)?;
        assert!(europeu.iter().all(|c| chave.contains(c)), "{temporada}");
        for final_ in ["liga-europa", "liga-concacaf", "liga-caf", "liga-afc"] {
            assert_eq!(de(final_, 0)?.len(), 2, "{temporada} {final_}");
        }
        if temporada == 2029 {
            assert_eq!(de("super-mundial", 0)?.len(), 8);
        }
        // o titulo continental entra no ranking do tecnico do campeao
        for &c in &campeao {
            let tecnico = world.tecnicos.get(world.clubes.get(c)?.tecnico)?;
            let titulos = tecnico
                .ranking
                .historico
                .iter()
                .find(|d| d.temporada == temporada)
                .map_or(0, |d| d.titulos);
            assert!(titulos >= 1, "{temporada}");
        }
        let nova = temporada > 2027;
        assert_eq!(de("copa-do-brasil", 4)?.len(), 32);
        assert_eq!(de("copa-do-brasil", 0)?.len(), if nova { 34 } else { 28 });
        let mut divisoes = BTreeSet::new();
        let c = if nova { 28 } else { 24 };
        for (serie, vagas) in [
            ("serie-a", 20),
            ("serie-b", 20),
            ("serie-c", c),
            ("serie-d", 96),
        ] {
            let da_serie = de(serie, 0)?;
            assert_eq!(da_serie.len(), vagas, "{temporada} {serie}");
            for &clube in da_serie {
                assert!(divisoes.insert(clube), "{temporada} {serie} {clube:?}");
            }
        }
        sem_choques(world, temporada);
        continentais_nas_datas_reservadas(world, temporada, &clubes)?;
        if let Some(esperado) = anterior.take() {
            let jogaram = |serie| -> Result<BTreeSet<ClubId>, String> {
                Ok(de(serie, 0)?.iter().copied().collect())
            };
            for (serie, clubes) in esperado.divisoes {
                assert_eq!(jogaram(serie)?, clubes, "{temporada} {serie}");
            }
            assert!(
                esperado.na_serie_d.is_subset(&jogaram("serie-d")?),
                "{temporada} serie-d"
            );
            assert_eq!(jogaram("supercopa-rei")?, esperado.supercopa, "{temporada}");
            assert_eq!(jogaram("recopa")?, esperado.recopa, "{temporada}");
        }
        anterior = Some(destino(world, temporada)?);
        let na_copa = de("copa-do-brasil", 4)?;
        assert!(de("serie-a", 0)?.iter().all(|c| na_copa.contains(c)));
    }
    // a terceira virada resume 2027; a View le a resumida como as completas
    let state = session.sim_state();
    let temporadas: Vec<_> = history_seasons(state)
        .into_iter()
        .map(|t| (t.temporada, t.completa))
        .collect();
    assert_eq!(temporadas, [(2027, false), (2028, true), (2029, true)]);
    let mut partidas = state.world.partidas.iter();
    assert!(partidas.all(|(_, f)| f.data.year() > 2027));
    for (temporada, completa) in temporadas {
        let view = season_history_view(state, temporada)?;
        assert_eq!(view.temporada.completa, completa);
        assert_eq!(
            view.competicoes.len(),
            36 + nacionais(temporada) + continentais(temporada) + LIGAS_PROPRIAS,
            "{temporada}"
        );
        // uma decisao de jogo unico pode acabar 0 x 0: a artilharia e do ano
        assert!(view.competicoes.iter().any(|c| !c.artilharia.is_empty()));
        let fases: Tabelas = view
            .competicoes
            .iter()
            .flat_map(|c| c.fases.iter().map(|f| (f.fase, f.grupos.clone())))
            .collect();
        assert!(!fases.is_empty(), "{temporada}");
        assert_eq!(Some(&fases), capturadas.get(&temporada), "{temporada}");
        for c in view.competicoes {
            let nome = format!("{temporada} {}", c.nome);
            assert!(c.campeao.is_some(), "{nome}");
            assert!(!c.classificacao.is_empty(), "{nome}");
            assert!(!c.clubes.is_empty(), "{nome}");
        }
    }
    assert!(matches!(
        season_history_view(state, 2030),
        Err(uaifoot_engine::EngineError::Core(
            uaifoot_core::CoreError::NotFound {
                kind: "Temporada",
                id: 2030
            }
        ))
    ));
    Ok(())
}

/// Um ciclo de Copa (2027..=2030): as 24 selecoes entram como clubes de
/// selecao, a Serie A para na Copa de 2030 enquanto a Serie B segue, a Copa e
/// as eliminatorias fecham no mesmo motor e as janelas FIFA geram amistosos
/// com o limite de trocas de selecao.
#[test]
fn the_sample_pack_plays_a_world_cup_cycle() -> TestResult {
    let mut files = PackFiles::new();
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample");
    read_dir(&sample, "", &mut files)?;
    let (pack, _) = build_pack(&files)?;
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: 0,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    let mut session = new_game(&pack, SEED, options)?;
    let selecoes = |w: &World| w.clubes.iter().filter(|(_, c)| c.selecao.is_some()).count();
    let world = &session.sim_state().world;
    assert_eq!(selecoes(world), 24);
    assert!(
        world
            .clubes
            .iter()
            .filter(|(_, c)| c.selecao.is_some())
            .all(|(_, c)| c.profissionais.len() >= 22)
    );

    let leis = world.leis_do_conjunto("padrao")?.clone();
    assert_eq!(
        (leis.friendly_subs(false), leis.friendly_subs(true)),
        (8, 11)
    );
    for (tipo, esperado) in [
        (TipoPartida::AmistosoSelecao, 8),
        (TipoPartida::AmistosoSelecaoComAcordo, 11),
        (TipoPartida::Liga, leis.substituicoes.trocas_oficiais),
    ] {
        assert_eq!(max_trocas(&leis, limite_de_trocas(tipo)), esperado);
    }

    for temporada in 2027..=2030 {
        for _ in 0..366 {
            if session.sim_state().world.season != temporada {
                break;
            }
            session.advance()?;
        }
        let world = &session.sim_state().world;
        assert_eq!(world.season, temporada + 1, "sem virada");
        let clubes = disputadas(world, temporada)?;
        let copa = clubes.keys().any(|(s, _)| s == "copa-do-mundo");
        assert_eq!(copa, temporada == 2030, "{temporada}");
        // 6 eliminatorias de 4 selecoes
        for c in ["conmebol", "uefa", "concacaf", "caf", "afc", "ofc"] {
            assert_eq!(clubes[&(format!("eliminatorias-{c}"), 0)].len(), 4);
        }
        if copa {
            assert_eq!(clubes[&("copa-do-mundo".to_owned(), 0)].len(), 8);
        }
        // as selecoes so jogam entre si
        let jogos_de_selecao = |f: &uaifoot_core::Fixture| {
            let selecao = |c| world.clubes.get(c).is_ok_and(|c| c.selecao.is_some());
            (selecao(f.mandante), selecao(f.visitante))
        };
        let ano = i32::from(temporada);
        let mut amistosos = 0;
        for (_, f) in world.partidas.iter().filter(|(_, f)| f.data.year() == ano) {
            let (m, v) = jogos_de_selecao(f);
            assert_eq!(m, v, "{:?}", f.data);
            assert!(f.resultado.is_some() || f.data.year() > ano);
            if f.fase.is_none() && m {
                amistosos += 1;
                assert!(matches!(
                    f.tipo,
                    TipoPartida::AmistosoSelecao | TipoPartida::AmistosoSelecaoComAcordo
                ));
            }
        }
        assert!(amistosos > 0, "{temporada} sem amistosos de selecao");
        // a Serie A para na Copa; a Serie B segue
        let na_copa = |f: &uaifoot_core::Fixture| {
            let d = f.data;
            temporada == 2030 && (d.month(), d.day()) >= (6, 8) && (d.month(), d.day()) <= (7, 8)
        };
        let de_serie = |serie: &str| {
            world
                .partidas
                .iter()
                .filter(|(_, f)| f.data.year() == ano && na_copa(f))
                .filter(|(_, f)| {
                    f.fase.is_some_and(|fase| {
                        world
                            .competicoes
                            .get(fase.competicao)
                            .is_ok_and(|c| c.def.serie_id() == serie)
                    })
                })
                .count()
        };
        if temporada == 2030 {
            assert_eq!(de_serie("serie-a"), 0);
            assert!(de_serie("serie-b") > 0);
        }
        // FR-59: todas no ranking, em ordem, com os jogos da temporada contados
        let ranking = uaifoot_core::ranking_selecoes(world);
        assert_eq!(ranking.len(), 24);
        assert!(ranking.windows(2).all(|w| w[0].pontos >= w[1].pontos));
        assert!(ranking.iter().all(|r| r.pontos <= 1_000));
        assert!(ranking.iter().any(|r| r.jogos > 0));
    }
    Ok(())
}

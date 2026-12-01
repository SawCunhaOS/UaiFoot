//! O calendario nacional ficticio (`data/sample`) jogado de ponta a ponta: o
//! `pack validate` nao prova que as vagas se resolvem na virada.

// o teste le os fontes do pack
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::path::Path;

use uaifoot_core::{SimState, World, classificar_fase};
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
    Ok(Destino {
        divisoes: [("serie-a", a), ("serie-b", b), ("serie-c", c)],
        na_serie_d,
        supercopa,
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
        // 27 estaduais, 3 regionais, Supercopa, Copa do Brasil e 4 series
        let series: BTreeSet<&str> = clubes.keys().map(|(s, _)| s.as_str()).collect();
        assert_eq!(series.len(), 36);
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
        assert_eq!(view.competicoes.len(), 36, "{temporada}");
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
    assert!(season_history_view(state, 2030).is_err());
    Ok(())
}

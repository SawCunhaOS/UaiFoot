//! Acesso e rebaixamento entre divisoes estaduais na virada (decisao do
//! usuario, 17/12/2026: sobem os 4 primeiros da de baixo e caem os 4 ultimos
//! da de cima). O conversor do Brasfoot monta as `renovacao`
//! (`crates/data-builder/tests/brasfoot_fixtures.rs`,
//! `estadual_troca_quatro_entre_divisoes`); aqui a virada as aplica.

// o teste le os fontes do pack e imprime o relatorio
#![allow(
    clippy::disallowed_types,
    clippy::disallowed_methods,
    clippy::print_stdout
)]

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::Path;

use uaifoot_engine::{ClubId, FixedSaveOptions, ModoJogo, PackFiles, build_pack, new_game};

type TestResult = Result<(), Box<dyn Error>>;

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

/// Joga um jogo novo do pack ate a primeira virada e confere, em cada par de
/// divisoes vizinhas de um estadual com acesso (`renovacao`), que o campeao da
/// de baixo esta na de cima no ano seguinte e que o ultimo da de cima esta na
/// de baixo. Devolve os pares conferidos e, de cada um, quantos subiram.
fn confere_acesso_estadual(bytes: &[u8]) -> Result<Vec<(String, usize)>, Box<dyn Error>> {
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: 42,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    let mut session = new_game(bytes, 42, options)?;
    let temporada = session.sim_state().world.season;
    let antes: BTreeMap<String, Vec<String>> = session
        .sim_state()
        .world
        .competicoes
        .iter()
        .map(|(_, c)| (c.def.id.clone(), c.def.participantes.clone()))
        .collect();
    for _ in 0..400 {
        if session.sim_state().world.season != temporada {
            break;
        }
        session.advance()?;
    }
    let world = &session.sim_state().world;
    assert_eq!(world.season, temporada + 1, "sem virada");
    let resumo = &world
        .historico
        .recent_seasons
        .get(&temporada)
        .ok_or("temporada nao arquivada")?
        .summary;
    let comps: BTreeMap<&str, _> = world
        .competicoes
        .iter()
        .filter(|(_, c)| c.def.id.starts_with("estadual-") && c.def.renovacao.is_some())
        .map(|(id, c)| (c.def.id.as_str(), (id, &c.def)))
        .collect();
    let slug = |c: ClubId| -> Result<String, Box<dyn Error>> {
        Ok(world
            .clubes
            .get(c)?
            .origem
            .as_ref()
            .ok_or("clube sem origem")?
            .as_str()
            .to_owned())
    };
    let mut pares = Vec::new();
    for (&id, &(cima, def_cima)) in &comps {
        // `estadual-rj` -> `estadual-rj-2`, `estadual-rj-2` -> `estadual-rj-3`
        let abaixo = match id.rsplit_once('-') {
            Some((uf, d)) if d.parse::<u32>().is_ok() => format!("{uf}-{}", d.parse::<u32>()? + 1),
            _ => format!("{id}-2"),
        };
        let Some(&(baixo, def_baixo)) = comps.get(abaixo.as_str()) else {
            continue;
        };
        let ordem = |c| -> Result<Vec<ClubId>, Box<dyn Error>> {
            Ok(resumo
                .competitions
                .get(&c)
                .map(|s| s.classificacao.clone())
                .filter(|o| !o.is_empty())
                .ok_or_else(|| format!("{id}: sem classificacao final"))?)
        };
        let campeao = slug(*ordem(baixo)?.first().ok_or("vazia")?)?;
        let ultimo = slug(*ordem(cima)?.last().ok_or("vazia")?)?;
        assert!(
            def_cima.participantes.contains(&campeao),
            "{campeao}, campeao de {abaixo}, nao subiu para {id}"
        );
        assert!(
            def_baixo.participantes.contains(&ultimo),
            "{ultimo}, ultimo de {id}, nao caiu para {abaixo}"
        );
        let de_baixo = &antes[abaixo.as_str()];
        let subiram = def_cima
            .participantes
            .iter()
            .filter(|c| de_baixo.contains(c))
            .count();
        pares.push((id.to_owned(), subiram));
    }
    Ok(pares)
}

/// Um estado de 2 divisoes de 4 clubes do `data/mini`, com a `renovacao` que
/// o conversor monta (aqui trocando 2: com 4 clubes a troca de 4 seria total).
#[test]
fn campeao_da_segunda_sobe_e_ultimo_da_primeira_cai() -> TestResult {
    let mut files = PackFiles::new();
    read_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/mini"),
        "",
        &mut files,
    )?;
    let clubes = [
        "atletico-brumavento",
        "cacimba-dourada",
        "ferrolandia",
        "jatoba-rubro",
        "lagoa-cinzenta",
        "monte-farol",
        "porto-zimbro",
        "vila-quartzo",
    ];
    let de = |comp: &str, a: u16, b: u16| {
        format!("FromOutcome(comp_id: {comp:?}, stage_idx: 0, from_rank: {a}, to_rank: {b})")
    };
    let divisoes = [
        (
            "estadual-zz",
            &clubes[..4],
            [de("estadual-zz", 1, 2), de("estadual-zz-2", 1, 2)],
        ),
        (
            "estadual-zz-2",
            &clubes[4..],
            [de("estadual-zz", 3, 4), de("estadual-zz-2", 3, 4)],
        ),
    ];
    for (id, participantes, renovacao) in &divisoes {
        let texto = format!(
            r#"(id: "{id}", nome: "{id}", regras: "padrao", participantes: {participantes:?},
            valid_from: 2026, valid_until: None,
            renovacao: Some(Combined([{}])),
            window: Some((start: (mes: 11, dia: 29), end: (mes: 12, dia: 28))),
            fases: [League((entrada: Fixed(4), turnos: Unico, desempates: [Points, DrawLot]))])"#,
            renovacao.join(", ")
        );
        files.insert(format!("competicoes/{id}.ron"), texto.into_bytes());
    }
    files.insert(
        "calendario.ron".to_owned(),
        br#"(competicoes: ["estadual-zz", "estadual-zz-2"], virada: Some((mes: 12, dia: 31)))"#
            .to_vec(),
    );
    let (pack, _) = build_pack(&files)?;
    assert_eq!(
        confere_acesso_estadual(&pack)?,
        [("estadual-zz".to_owned(), 2)]
    );
    Ok(())
}

/// O mesmo na primeira virada de um pack do Brasfoot (`UAIFOOT_PACK_BRA`, ex.:
/// o `brasfoot-bra.uaipack` gerado de novo no scratchpad), onde as divisoes
/// estaduais trocam 4. Lento: `UAIFOOT_PACK_BRA=... cargo test --release -p
/// uaifoot-engine --test acesso_estadual -- --ignored --nocapture`.
#[test]
#[ignore = "le um pack de fora do repositorio; rodado a mao"]
fn estaduais_do_pack_real_sobem_e_caem_na_virada() -> TestResult {
    let caminho = std::env::var_os("UAIFOOT_PACK_BRA").ok_or("defina UAIFOOT_PACK_BRA")?;
    let pares = confere_acesso_estadual(&fs::read(caminho)?)?;
    assert!(!pares.is_empty(), "nenhum estadual com acesso");
    for (id, subiram) in &pares {
        println!("{id}: {subiram} subiram");
    }
    Ok(())
}

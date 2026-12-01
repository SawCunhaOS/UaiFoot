//! [`cbf_ranking_view`] sobre jogos novos de `data/sample`.

// o teste le os fontes do pack, o que o motor nao faz
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::error::Error;
use std::fs;
use std::path::Path;

use uaifoot_engine::{
    CbfRankingRowView, ClubId, FixedSaveOptions, GameSession, ModoJogo, PackFiles, build_pack,
    cbf_ranking_view, new_game,
};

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

fn sample() -> Result<PackFiles, Box<dyn Error>> {
    let mut files = PackFiles::new();
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample");
    read_dir(&sample, "", &mut files)?;
    Ok(files)
}

fn game(files: &PackFiles) -> Result<GameSession, Box<dyn Error>> {
    let (pack, _) = build_pack(files)?;
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: 0,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    Ok(new_game(&pack, 42, options)?)
}

/// A temporada e as linhas da View, com os clubes fora da ordem dos `ClubId`s.
fn confere(session: &GameSession, pontos: [u64; 2]) -> TestResult {
    let clube = |origem: &str| -> Result<ClubId, &'static str> {
        let mut clubes = session.sim_state().world.clubes.iter();
        clubes
            .find(|(_, c)| c.origem.as_ref().is_some_and(|o| o.as_str() == origem))
            .map(|(id, _)| id)
            .ok_or("sem clube")
    };
    let linha = |posicao, origem, nome: &str, pontos| -> Result<_, &'static str> {
        Ok(CbfRankingRowView {
            posicao,
            clube: clube(origem)?,
            nome: nome.to_owned(),
            pontos,
        })
    };
    let [monte, ferro] = pontos;
    let view = cbf_ranking_view(session.sim_state())?;
    assert_eq!(view.temporada, 2026);
    assert_eq!(
        view.linhas,
        [
            linha(1, "monte-farol", "União Monte Farol", monte)?,
            linha(2, "ferrolandia", "Sociedade Esportiva Ferrolândia", ferro)?,
        ]
    );
    Ok(())
}

#[test]
fn um_pack_sem_ranking_da_uma_view_vazia() -> TestResult {
    let view = cbf_ranking_view(game(&sample()?)?.sim_state())?;
    assert_eq!((view.temporada, view.linhas), (2026, Vec::new()));
    Ok(())
}

#[test]
fn sem_cbf_a_view_segue_a_ordem_do_pack_sem_pontos() -> TestResult {
    let mut files = sample()?;
    files.insert(
        "calendario.ron".to_owned(),
        br#"(competicoes: [], ranking_cbf: ["monte-farol", "ferrolandia"])"#.to_vec(),
    );
    confere(&game(&files)?, [0, 0])
}

#[test]
fn com_cbf_a_view_soma_a_janela_com_os_pesos() -> TestResult {
    let mut files = sample()?;
    for (comp, clubes, dias) in [
        ("liga-valdoria", 8, 1..=7),
        ("torneio-regional", 4, 11..=13),
    ] {
        let datas: String = dias.map(|d| format!("(mes: 5, dia: {d}),")).collect();
        let fases = format!(
            "fases: [League((entrada: Fixed({clubes}), turnos: Unico, \
             datas: [{datas}], desempates: [Points, DrawLot]))], valid_from"
        );
        let path = format!("competicoes/{comp}.ron");
        let text = String::from_utf8(files.get(&path).ok_or("sem comp")?.clone())?;
        files.insert(path, text.replacen("valid_from", &fases, 1).into_bytes());
    }
    files.insert(
        "calendario.ron".to_owned(),
        br#"(competicoes: ["liga-valdoria", "torneio-regional"],
            ranking_cbf: ["monte-farol", "ferrolandia"],
            cbf: Some((regras: "padrao", copa: "torneio-regional",
                ligas: {1: (comp_id: "liga-valdoria")},
                pontos: {"monte-farol": [10, 5], "ferrolandia": [3]})))"#
            .to_vec(),
    );
    // 10 * 5 + 5 * 4 e 3 * 5
    confere(&game(&files)?, [70, 15])
}

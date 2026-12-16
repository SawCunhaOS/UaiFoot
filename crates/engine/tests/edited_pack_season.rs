//! Story 15.4: um pack editado no editor vira um save jogavel. Edita o pack
//! pequeno (clube novo na liga, nomes, atributos), exporta, cria o jogo com o
//! `.uaipack` exportado e simula uma temporada inteira sem erro.

use std::error::Error;
use std::path::Path;

use uaifoot_engine::storage::read_pack_dir;
use uaifoot_engine::{
    CompetitionId, FaseId, FixedSaveOptions, ModoJogo, PackEdit, PackEditor, build_pack, load,
    new_game, validate_pack,
};

type TestResult = Result<(), Box<dyn Error>>;

/// O pack pequeno com a liga de 8 clubes agendada: a base que o usuario abre.
fn base() -> Result<Vec<u8>, Box<dyn Error>> {
    let mut files = read_pack_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/mini"))?;
    let liga = "competicoes/liga-valdoria.ron";
    let texto = String::from_utf8(files.get(liga).ok_or("sem liga")?.clone())?;
    let fases = r#"valid_from: 2026,
    valid_until: None,
    window: Some((start: (mes: 12, dia: 1), end: (mes: 12, dia: 31), preferred: Weekend, min_gap_days: 1)),
    fases: [League((
        entrada: Fixed(8), turnos: Unico,
        desempates: [Points, Wins, GoalDiff, GoalsFor, HeadToHead,
            FewestRedCards, FewestYellowCards, DrawLot],
        zonas: [(from_pos: 1, to_pos: 1, label: "Campeao", kind: Promotion)],
    ))],"#;
    let original = "valid_from: 2027,\n    valid_until: None,";
    assert!(texto.contains(original));
    files.insert(liga.into(), texto.replace(original, fases).into_bytes());
    files.insert(
        "calendario.ron".into(),
        br#"(competicoes: ["liga-valdoria"], virada: Some((mes: 12, dia: 31)))"#.to_vec(),
    );
    Ok(build_pack(&files)?.0)
}

#[test]
fn pack_editado_gera_save_que_joga_uma_temporada() -> TestResult {
    let base = base()?;
    let mut ed = PackEditor::open(&base)?;

    // clube novo no lugar de um da liga, renomeado e com um jogador a mais
    let novo = ed.edit(PackEdit::NovoClube {
        nome: "Clube dos Editores".into(),
    })?;
    let jogador = ed.edit(PackEdit::NovoJogador {
        clube: novo.clone(),
        nome: "Craque Editado".into(),
        posicao: uaifoot_engine::Position::Ca,
    })?;
    let mut liga = ed.competicao("liga-valdoria").cloned().ok_or("liga")?;
    liga.participantes.retain(|c| c != "vila-quartzo");
    liga.participantes.push(novo.clone());
    ed.edit(PackEdit::Competicao(liga))?;
    let mut clube = ed.clube("monte-farol").cloned().ok_or("clube")?;
    clube.nome = "Farol Editado".into();
    ed.edit(PackEdit::Clube(clube))?;
    assert_eq!(ed.problema(), None);

    let (bytes, pack_id) = ed.exportar()?;
    assert_ne!(pack_id, ed.origem);
    // o arquivo exportado passa no `pack validate` e sai igual da mesma edicao
    assert_eq!(validate_pack(&bytes)?.pack_id, pack_id);
    assert_eq!(ed.exportar()?.0, bytes);

    let options = FixedSaveOptions {
        pack_id: pack_id.clone(),
        seed: 7,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    let mut session = new_game(&bytes, 7, options)?;
    let world = &session.sim_state().world;
    let nome = |id| world.nomes.get(id).unwrap_or_default();
    assert!(
        world
            .clubes
            .iter()
            .any(|(_, c)| nome(c.nome) == "Clube dos Editores")
    );
    assert!(
        world
            .clubes
            .iter()
            .any(|(_, c)| nome(c.nome) == "Farol Editado")
    );
    assert!(
        world
            .jogadores
            .iter()
            .any(|(_, j)| nome(j.nome) == "Craque Editado")
    );
    let _ = jogador;

    // uma temporada inteira, com save e load no meio
    for _ in 0..200 {
        session.advance()?;
    }
    let mut session = load(&session.save()?)?;
    for _ in 0..200 {
        session.advance()?;
    }
    let world = &session.sim_state().world;
    let fase = FaseId {
        competicao: CompetitionId(0),
        fase: 0,
    };
    let jogadas = world
        .partidas
        .iter()
        .filter(|(_, f)| f.fase == Some(fase) && f.resultado.is_some())
        .count();
    assert!(jogadas >= 28, "{jogadas} partidas da liga jogadas");
    assert_eq!(session.sim_state().opcoes_fixas.pack_id, pack_id);
    Ok(())
}

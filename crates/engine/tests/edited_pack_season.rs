//! Story 15.4: um pack editado no editor vira um save jogavel. Edita o pack
//! pequeno (clube novo na liga, nomes, atributos), exporta, cria o jogo com o
//! `.uaipack` exportado e simula uma temporada inteira sem erro.

use std::error::Error;
use std::path::Path;

use uaifoot_engine::dto::{ModoJogoDto, NewGameRequest};
use uaifoot_engine::novo_jogo::new_game_from_request;
use uaifoot_engine::storage::read_pack_dir;
use uaifoot_engine::{
    AdvanceOutcome, CompetitionId, FaseId, FixedSaveOptions, ModoJogo, PackEdit, PackEditor,
    UserCommand, build_pack, load, new_game, validate_pack,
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

/// O pack base editado no editor do engine e exportado: `(bytes, pack_id)`.
fn editado() -> Result<(Vec<u8>, String), Box<dyn Error>> {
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
    let _ = jogador;
    Ok((bytes, pack_id))
}

#[test]
fn pack_editado_gera_save_que_joga_uma_temporada() -> TestResult {
    let (bytes, pack_id) = editado()?;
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

/// Story 15.6: o caminho do assistente de novo jogo sobre o pack editado. A
/// carreira comeca no clube criado no editor e joga dias, com os jogos do
/// usuario, save e load no meio.
#[test]
fn pack_editado_inicia_carreira_no_clube_novo_e_joga_dias() -> TestResult {
    let (bytes, pack_id) = editado()?;
    let pedido = NewGameRequest {
        pack_id: pack_id.clone(),
        seed: 11,
        modo: ModoJogoDto::Livre,
        coach: None,
        options: None,
    };
    let mut session = new_game_from_request(&bytes, &pedido)?;
    let world = &session.sim_state().world;
    let clube = world
        .clubes
        .iter()
        .find(|(_, c)| world.nomes.get(c.nome).unwrap_or_default() == "Clube dos Editores")
        .map(|(id, _)| id)
        .ok_or("clube novo ausente")?;
    session.send(UserCommand::EscolherClube { clube })?;
    let mut jogos = 0;
    let mut dia = 0;
    while dia < 120 {
        if dia == 60 {
            session = load(&session.save()?)?;
        }
        match session.advance()? {
            AdvanceOutcome::PreMatch(_) => {
                jogos += 1;
                session.pular_partida()?.fechado()?;
            }
            // a Caixa bloqueia: responde com a primeira opcao e tenta o dia de novo
            AdvanceOutcome::Bloqueado(ids) => {
                for id in ids {
                    let item = session.sim_state().world.inbox.get(id)?;
                    let opcao = item.opcoes.first().ok_or("item sem opcao")?.id;
                    session.send(UserCommand::Responder {
                        id,
                        opcao,
                        negociacao: None,
                    })?;
                }
                continue;
            }
            outro => drop(outro.fechado()?),
        }
        dia += 1;
    }
    assert!(jogos > 0, "nenhum jogo do clube novo em 120 dias");
    let s = session.sim_state();
    assert_eq!(s.opcoes_fixas.pack_id, pack_id);
    let do_clube = s
        .world
        .partidas
        .iter()
        .filter(|(_, f)| f.resultado.is_some() && (f.mandante == clube || f.visitante == clube))
        .count();
    assert_eq!(do_clube, jogos);
    Ok(())
}

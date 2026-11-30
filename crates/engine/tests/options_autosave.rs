//! Opcoes do save (fixas x ajustaveis) e o gatilho de autosave. A rotacao de
//! arquivos e da CLI e e testada em `tests/golden_save.rs`.

// o teste le os fontes do pack
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::error::Error;
use std::fs;
use std::path::Path;

use uaifoot_core::{Command, CompetitionId, CoreError, apply};
use uaifoot_engine::{
    AdvanceOutcome, EngineError, EventKind, FixedSaveOptions, GameSession, ModoJogo,
    OpcaoAjustavel, OpcaoFixa, PackFiles, UserCommand, build_pack, load, new_game,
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

/// Jogo do pack ficticio com uma competicao (`CompetitionId(0)`).
fn game() -> Result<GameSession, Box<dyn Error>> {
    let mut files = PackFiles::new();
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample");
    read_dir(&sample, "", &mut files)?;
    files.insert(
        "competicoes/copa.ron".to_owned(),
        br#"(id: "copa", nome: "Copa", regras: "padrao",
            participantes: ["jatoba-rubro"], valid_from: 2000, valid_until: None,
            var_disponivel: true)"#
            .to_vec(),
    );
    files.insert(
        "calendario.ron".to_owned(),
        br#"(competicoes: ["copa"])"#.to_vec(),
    );
    let (pack, _) = build_pack(&files)?;
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: 0,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    Ok(new_game(&pack, 42, options)?)
}

fn set(session: &mut GameSession, option: OpcaoAjustavel) -> Result<(), EngineError> {
    session.send(UserCommand::DefinirOpcao(option))
}

fn due(session: &mut GameSession) -> Result<bool, EngineError> {
    let AdvanceOutcome::DiaFechado {
        autosave_devido, ..
    } = session.advance()?;
    Ok(autosave_devido)
}

#[test]
fn adjustable_options_change_only_in_the_user_command_stage() -> TestResult {
    let mut session = game()?;
    let mut untouched = game()?;
    let fixed = session.sim_state().opcoes_fixas.clone();
    let before = session.sim_state().world.opcoes.clone();
    let var = |ativo| OpcaoAjustavel::VarCompeticao {
        comp: CompetitionId(0),
        ativo,
    };
    set(&mut session, var(false))?;
    set(&mut session, var(true))?;
    set(&mut session, OpcaoAjustavel::NivelCaos(100))?;
    set(
        &mut session,
        OpcaoAjustavel::Interrupcoes(vec![
            EventKind::ViradaDeTemporada,
            EventKind::MesIniciado,
            EventKind::ViradaDeTemporada,
        ]),
    )?;
    set(&mut session, OpcaoAjustavel::AutosaveDias(30))?;
    // `send` so enfileira
    assert_eq!(session.sim_state().world.opcoes, before);
    // a fila vai no save e o jogo retomado aplica o mesmo
    let mut resumed = load(&session.save()?)?;

    session.advance()?;
    resumed.advance()?;
    untouched.advance()?;
    let options = &session.sim_state().world.opcoes;
    // na ordem de envio: o ultimo VAR vence
    assert_eq!(
        options.var_por_competicao.get(&CompetitionId(0)),
        Some(&true)
    );
    assert_eq!(options.caos, 100);
    assert_eq!(
        options.interrupcoes.iter().copied().collect::<Vec<_>>(),
        [EventKind::MesIniciado, EventKind::ViradaDeTemporada]
    );
    assert_eq!(options.autosave_dias, 30);
    assert_eq!(session.sim_state().opcoes_fixas, fixed);
    assert_ne!(session.content_hash()?, untouched.content_hash()?);
    assert_eq!(session.content_hash()?, resumed.content_hash()?);
    Ok(())
}

#[test]
fn fixed_and_invalid_options_are_refused_without_changes() -> TestResult {
    let mut session = game()?;
    let before = session.sim_state().clone();
    for fixed in [
        OpcaoFixa::PackId,
        OpcaoFixa::Seed,
        OpcaoFixa::Modo,
        OpcaoFixa::SelecaoAlvo,
    ] {
        let result = set(&mut session, OpcaoAjustavel::Fixa(fixed));
        assert!(
            matches!(result, Err(EngineError::Core(CoreError::ImmutableOption))),
            "{fixed:?}: {result:?}"
        );
    }
    for invalid in [
        OpcaoAjustavel::AutosaveDias(0),
        OpcaoAjustavel::VarCompeticao {
            comp: CompetitionId(99),
            ativo: true,
        },
    ] {
        let result = set(&mut session, invalid.clone());
        assert!(
            matches!(
                result,
                Err(EngineError::Core(CoreError::InvalidOptionValue))
            ),
            "{invalid:?}: {result:?}"
        );
    }
    assert_eq!(session.sim_state(), &before);
    // nada ficou na fila para travar o dia
    session.advance()?;
    Ok(())
}

#[test]
fn autosave_is_due_from_n_days_until_it_is_written() -> TestResult {
    let mut session = game()?;
    set(&mut session, OpcaoAjustavel::AutosaveDias(3))?;
    // a opcao vale ja no dia em que e aplicada
    assert!(!due(&mut session)?);
    assert!(!due(&mut session)?);
    assert!(due(&mut session)?);
    // salvar manualmente nao zera; continua devido
    session.save()?;
    assert!(due(&mut session)?);
    assert_eq!(session.sim_state().world.dias_desde_autosave, 4);

    // uma gravacao que falha nao zera
    let before = session.sim_state().clone();
    let failed = session.autosave(|_| Err::<(), Box<dyn Error>>("disco cheio".into()));
    assert!(failed.is_err());
    assert_eq!(session.sim_state(), &before);

    let mut written = Vec::new();
    session.autosave(|bytes| {
        written = bytes.to_vec();
        Ok::<(), Box<dyn Error>>(())
    })?;
    assert_eq!(session.sim_state().world.dias_desde_autosave, 0);
    assert_eq!(load(&written)?.sim_state(), session.sim_state());
    assert!(!due(&mut session)?);

    // baixar N abaixo do contador dispara no mesmo ciclo
    set(&mut session, OpcaoAjustavel::AutosaveDias(1))?;
    assert!(due(&mut session)?);
    Ok(())
}

fn invalid_options() -> [OpcaoAjustavel; 3] {
    [
        OpcaoAjustavel::AutosaveDias(0),
        OpcaoAjustavel::NivelCaos(101),
        OpcaoAjustavel::VarCompeticao {
            comp: CompetitionId(99),
            ativo: true,
        },
    ]
}

#[test]
fn applying_an_invalid_option_directly_is_refused() -> TestResult {
    let mut world = game()?.sim_state().world.clone();
    let before = world.clone();
    for invalid in invalid_options() {
        assert_eq!(
            apply(&mut world, Command::DefinirOpcao(invalid)),
            Err(CoreError::InvalidOptionValue)
        );
        assert_eq!(world, before);
    }
    Ok(())
}

#[test]
fn load_refuses_invalid_options() -> TestResult {
    let state = game()?.sim_state().clone();
    let refused = |state, expected: CoreError| -> TestResult {
        let bytes = GameSession::from_sim_state(state).save()?;
        let result = load(&bytes);
        assert!(
            matches!(&result, Err(EngineError::Core(e)) if *e == expected),
            "{expected:?}: {result:?}"
        );
        Ok(())
    };

    let mut zero = state.clone();
    zero.world.opcoes.autosave_dias = 0;
    refused(zero, CoreError::InvalidOptionValue)?;

    let mut chaos = state.clone();
    chaos.world.opcoes.caos = 101;
    refused(chaos, CoreError::InvalidOptionValue)?;

    let fixed = OpcaoAjustavel::Fixa(OpcaoFixa::Seed);
    for (option, expected) in invalid_options()
        .map(|o| (o, CoreError::InvalidOptionValue))
        .into_iter()
        .chain([(fixed, CoreError::ImmutableOption)])
    {
        let mut queued = state.clone();
        queued
            .world
            .comandos_do_usuario
            .push(UserCommand::DefinirOpcao(option));
        refused(queued, expected)?;
    }
    Ok(())
}

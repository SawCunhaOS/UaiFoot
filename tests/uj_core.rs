//! Jornada UJ do core: ficha do tecnico (Story 4.1) sobre `data/mini`.

// o teste le os fontes do pack em disco, o que o motor nao faz
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::error::Error;
use std::fs;
use std::path::Path;

use uaifoot_engine::{
    AtributosTecnico, Controle, CoreError, FichaDto, FichaError, FixedSaveOptions, FormationId,
    GameSession, Licenca, Money, NationId, NivelPassado, PackFiles, PassadoAtleta, PlayStyle,
    Position, Pretensoes, build_pack, new_game, new_game_com_ficha, previsao_reputacao,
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

fn pack() -> Result<Vec<u8>, Box<dyn Error>> {
    let mut files = PackFiles::new();
    read_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/mini"),
        "",
        &mut files,
    )?;
    Ok(build_pack(&files)?.0)
}

fn opcoes() -> FixedSaveOptions {
    FixedSaveOptions {
        pack_id: String::new(),
        seed: 0,
        modo: uaifoot_engine::ModoJogo::Carreira,
        selecao_alvo: None,
    }
}

fn ficha() -> FichaDto {
    FichaDto {
        nome: "Tite Junior".to_owned(),
        idade: 45,
        nacionalidade: NationId(0),
        estado_natal: "RS".to_owned(),
        passado: Some(PassadoAtleta {
            posicao: Position::Zag,
            nivel: NivelPassado::Profissional,
        }),
        licenca: Licenca::B,
        estilo: PlayStyle::ToqueCurto,
        formacao_preferida: FormationId("4-3-3".to_owned()),
        pretensoes: Pretensoes {
            salario: Money(5_000_000),
            divisao_minima: 2,
        },
        apresentacao: "Gosto de posse de bola.".to_owned(),
        selecao_alvo: Some(NationId(0)),
        atributos: AtributosTecnico {
            tatica: 8,
            leitura_de_jogo: 6,
            motivacao: 5,
            gestao_de_elenco: 4,
            desenvolvimento: 4,
            negociacao: 3,
        },
    }
}

fn criar(f: FichaDto) -> Result<GameSession, Box<dyn Error>> {
    Ok(new_game_com_ficha(&pack()?, 42, opcoes(), "padrao", f)?)
}

#[test]
fn previsao_igual_ao_new_game_e_hash_estavel() -> TestResult {
    let sessao = criar(ficha())?;
    let world = &sessao.sim_state().world;
    let regras = &world.conjunto("padrao")?.carreira.reputacao_inicial;
    let prevista = previsao_reputacao(&ficha(), regras)?;
    let (_, coach) = world
        .tecnicos
        .iter()
        .find(|(_, c)| c.controle == Controle::Usuario)
        .ok_or("sem tecnico do usuario")?;
    assert_eq!(coach.reputacao, prevista);
    assert_eq!(coach.objetivo_selecao, Some(NationId(0)));
    assert_eq!(coach.ficha.as_ref(), Some(&ficha()));
    assert_eq!(world.ids.coach as usize, world.tecnicos.len());
    // mesmos insumos, mesmo hash
    assert_eq!(sessao.content_hash()?, criar(ficha())?.content_hash()?);
    Ok(())
}

#[test]
fn nacionalidade_inexistente_e_recusada() -> TestResult {
    let mut f = ficha();
    f.nacionalidade = NationId(99);
    let erro = new_game_com_ficha(&pack()?, 42, opcoes(), "padrao", f).err();
    assert!(matches!(
        erro,
        Some(uaifoot_engine::EngineError::Core(CoreError::Ficha(
            FichaError::SelecaoInexistente { selecao: 99 }
        )))
    ));
    Ok(())
}

#[test]
fn save_e_load_preservam_o_tecnico() -> TestResult {
    let sessao = criar(ficha())?;
    let carregada = uaifoot_engine::load(&sessao.save()?)?;
    let pega = |s: &GameSession| {
        s.sim_state()
            .world
            .tecnicos
            .iter()
            .find(|(_, c)| c.controle == Controle::Usuario)
            .map(|(id, c)| (id, c.clone()))
    };
    assert!(pega(&sessao).is_some());
    assert_eq!(pega(&sessao), pega(&carregada));
    Ok(())
}

#[test]
fn ficha_invalida_nao_cria_jogo() -> TestResult {
    let mut f = ficha();
    f.atributos.tatica = 9;
    let erro = criar(f).err().ok_or("deveria recusar")?;
    assert!(erro.to_string().contains("pontos_invalidos"), "{erro}");
    let mut f = ficha();
    f.selecao_alvo = Some(NationId(99));
    let erro = new_game_com_ficha(&pack()?, 42, opcoes(), "padrao", f).err();
    assert!(matches!(
        erro,
        Some(uaifoot_engine::EngineError::Core(CoreError::Ficha(
            FichaError::SelecaoInexistente { selecao: 99 }
        )))
    ));
    // sem ficha o jogo continua igual: nenhum tecnico de usuario
    let sem = new_game(&pack()?, 42, opcoes())?;
    assert!(
        sem.sim_state()
            .world
            .tecnicos
            .iter()
            .all(|(_, c)| c.controle == Controle::Ia)
    );
    Ok(())
}

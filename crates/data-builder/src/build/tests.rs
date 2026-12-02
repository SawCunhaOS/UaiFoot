use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::Path;

use uaifoot_pack::PackError;

use super::*;

type TestResult = Result<(), Box<dyn Error>>;

fn gerado() -> Result<Files, BuilderError> {
    sample_files(SEED_PADRAO, ANO_PADRAO)
}

fn ler(dir: &Path, prefixo: &str, files: &mut Files) -> std::io::Result<()> {
    for entrada in fs::read_dir(dir)? {
        let entrada = entrada?;
        let nome = format!("{prefixo}{}", entrada.file_name().to_string_lossy());
        if entrada.file_type()?.is_dir() {
            ler(&entrada.path(), &format!("{nome}/"), files)?;
        } else {
            files.insert(nome, fs::read(entrada.path())?);
        }
    }
    Ok(())
}

/// Cobre a reprodutibilidade entre execucoes e, rodando no Linux e no Windows,
/// entre plataformas; e acusa um `data/sample` editado a mao ou desatualizado.
#[test]
fn the_versioned_sample_is_exactly_what_the_generator_writes() -> TestResult {
    let mut versionado = BTreeMap::new();
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample");
    ler(&raiz, "", &mut versionado)?;
    let novo = gerado()?;
    let caminhos = |f: &Files| f.keys().cloned().collect::<Vec<_>>();
    assert_eq!(caminhos(&versionado), caminhos(&novo));
    for (caminho, bytes) in &novo {
        assert!(
            versionado.get(caminho) == Some(bytes),
            "{caminho}: rode `cargo run -p data-builder -- sample`"
        );
    }
    Ok(())
}

#[test]
fn the_pack_has_no_foreign_based_players() -> TestResult {
    let (_, pack) = uaifoot_pack::build(&gerado()?)?;
    let brasil = pack
        .selecoes
        .iter()
        .find(|(_, s)| s.id == "brasil")
        .map(|(id, _)| id)
        .ok_or("sem selecao")?;
    assert_eq!(pack.selecoes.len(), 24);
    assert!(pack.jogadores.iter().all(|(_, j)| j.pais == brasil));
    Ok(())
}

#[test]
fn the_seed_fixes_the_bytes_and_the_pack_id() -> TestResult {
    let (bytes, pack) = uaifoot_pack::build(&gerado()?)?;
    let (outra_vez, _) = uaifoot_pack::build(&gerado()?)?;
    assert_eq!(bytes, outra_vez);
    let (_, outra_seed) = uaifoot_pack::build(&sample_files(1, ANO_PADRAO)?)?;
    assert_ne!(pack.manifest.pack_id, outra_seed.manifest.pack_id);
    assert_eq!(pack.clubes.len(), 216);
    assert_eq!(pack.jogadores.len(), 216 * 30);
    Ok(())
}

#[test]
fn a_short_squad_or_a_cycle_is_refused() -> TestResult {
    let mut curto = gerado()?;
    let caminho = curto
        .keys()
        .find(|c| c.starts_with("clubes/"))
        .cloned()
        .ok_or("sem clube")?;
    let mut clube: serde_json::Value =
        serde_json::from_slice(curto.get(&caminho).ok_or("sem clube")?)?;
    clube["juniores"]
        .as_array_mut()
        .ok_or("sem juniores")?
        .pop();
    curto.insert(caminho, serde_json::to_vec(&clube)?);
    assert!(matches!(
        uaifoot_pack::build(&curto),
        Err(PackError::InvalidSquadComposition { .. })
    ));

    // o mata-mata do estadual passa a depender de si mesmo
    let mut ciclo = gerado()?;
    let caminho = "competicoes/estadual-sp.ron";
    let texto = String::from_utf8(ciclo.get(caminho).ok_or("sem estadual")?.clone())?;
    let de = "stage_idx: 0,";
    assert!(texto.contains(de));
    ciclo.insert(
        caminho.to_owned(),
        texto.replace(de, "stage_idx: 1,").into_bytes(),
    );
    assert!(matches!(
        uaifoot_pack::build(&ciclo),
        Err(PackError::CycleDetected { .. })
    ));
    Ok(())
}

#[test]
fn only_an_empty_directory_or_a_previous_sample_is_overwritten() -> TestResult {
    let dir = std::env::temp_dir().join(format!("uaifoot-sample-{}", std::process::id()));
    let cfg = SampleConfig {
        seed: SEED_PADRAO,
        base_year: ANO_PADRAO,
        output_dir: dir.clone(),
    };
    fs::create_dir_all(dir.join("clubes"))?;
    fs::write(dir.join("clubes/alheio.json"), "{}")?;
    assert!(matches!(
        generate_sample_pack(&cfg),
        Err(BuilderError::SaidaOcupada(_))
    ));
    assert!(dir.join("clubes/alheio.json").exists());

    // o pack escrito a mao e um de outro nome ficam intactos
    let mini = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/mini/manifest.ron");
    let outro = br#"(schema_version: 13, name: "brasfoot", date: "2027-01-01")"#;
    for manifesto in [fs::read(mini)?, outro.to_vec()] {
        fs::write(dir.join("manifest.ron"), &manifesto)?;
        assert!(matches!(
            generate_sample_pack(&cfg),
            Err(BuilderError::SaidaOcupada(_))
        ));
        assert_eq!(fs::read(dir.join("manifest.ron"))?, manifesto);
        assert_eq!(fs::read(dir.join("clubes/alheio.json"))?, b"{}");
    }

    fs::remove_dir_all(&dir)?;
    let primeiro = generate_sample_pack(&cfg)?;
    fs::write(dir.join("clubes/sobra.json"), "{}")?;
    assert_eq!(generate_sample_pack(&cfg)?.pack_id, primeiro.pack_id);
    assert!(!dir.join("clubes/sobra.json").exists());
    fs::remove_dir_all(&dir)?;
    Ok(())
}

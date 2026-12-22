use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::Path;

use uaifoot_pack::PackError;

use super::*;
use crate::clubes_ficticios::{CLASSICOS, CLUBES};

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
    assert_eq!(pack.clubes.len(), CLUBES.len());
    assert_eq!(pack.jogadores.len(), CLUBES.len() * 30);
    Ok(())
}

/// Os clubes espelham os reais em UF e divisao, sem o nome de nenhum, e os
/// estaduais fecham em chaves pares.
#[test]
fn os_clubes_espelham_os_reais() {
    let da_uf =
        |uf: &str, faixa: &[(&str, &str, &str, &str)]| faixa.iter().filter(|c| c.0 == uf).count();
    // Serie A de 2027: 7 paulistas, 3 cariocas e 2 de MG, RS, PR e BA
    let serie_a = &CLUBES[..20];
    let por_uf = ["SP", "RJ", "MG", "RS", "PR", "BA", "CE", "GO"].map(|uf| da_uf(uf, serie_a));
    assert_eq!(por_uf, [7, 3, 2, 2, 2, 2, 1, 1]);
    for (uf, _) in UFS {
        let n = da_uf(uf, &CLUBES);
        assert!(n >= 8 && n % 2 == 0, "{uf}: {n} clubes");
    }
    let nomes: std::collections::BTreeSet<&str> = CLUBES.iter().map(|c| c.1).collect();
    assert_eq!(nomes.len(), CLUBES.len(), "nome repetido");
    let uf_de = |nome: &str| CLUBES.iter().find(|c| c.1 == nome).map(|c| c.0);
    for (a, b) in CLASSICOS {
        assert!(uf_de(a).is_some() && uf_de(a) == uf_de(b), "{a} x {b}");
    }
    for real in ["Flamengo", "Palmeiras", "Corinthians", "Cruzeiro", "Grêmio"] {
        assert!(!nomes.contains(real), "{real}: nome oficial");
    }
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

/// Frente CT: com 32 vagas, a copa continental tem o formato real: 8 grupos de
/// 4 (os 2 primeiros seguem), oitavas, quartas e semifinal em ida e volta e a
/// final; com 16, 4 grupos de 4 e quartas, como antes.
#[test]
fn copa_continental_de_32_tem_8_grupos_de_4_e_oitavas() {
    let de_32 = copa_continental(
        "x",
        "X",
        Confederation::Uefa,
        32,
        ANO_PADRAO,
        HomeRule::Draw,
    );
    let fases: Vec<(u16, Option<u16>)> = de_32
        .fases
        .iter()
        .map(|f| match f {
            StageDef::Groups(g) => (f.clubes(), Some(g.grupos)),
            _ => (f.clubes(), None),
        })
        .collect();
    assert_eq!(
        fases,
        [(32, Some(8)), (16, None), (8, None), (4, None), (2, None)]
    );
    let de_16 = copa_continental(
        "x",
        "X",
        Confederation::Uefa,
        16,
        ANO_PADRAO,
        HomeRule::Draw,
    );
    assert!(matches!(&de_16.fases[0], StageDef::Groups(g) if g.grupos == 4));
    assert_eq!(de_16.fases[1].clubes(), 8);
}

/// `(clubes, jogos, mando)` de uma fase eliminatoria; `None` em pontos.
fn chave_de(f: &StageDef) -> Option<(u16, LegMode, &HomeRule)> {
    match f {
        StageDef::Knockout(e) | StageDef::Playoff(e) | StageDef::Final(e) => {
            Some((e.clubes(), e.jogos, &e.mando))
        }
        _ => None,
    }
}

/// `(grupos, clubes)` da fase de grupos.
fn grupos_de(f: &StageDef) -> Option<(u16, u16)> {
    match f {
        StageDef::Groups(g) => Some((g.grupos, g.liga.clubes())),
        _ => None,
    }
}

/// Frente LB: as oitavas, quartas e semifinal em ida e volta a partir de
/// `oitavas` e a final unica em sede neutra, a ultima fase.
fn confere_mata_mata(def: &CompetitionDef, oitavas: usize) {
    let tamanhos: Vec<u16> = def.fases[oitavas..]
        .iter()
        .filter_map(|f| chave_de(f).map(|c| c.0))
        .collect();
    assert_eq!(tamanhos, [16, 8, 4, 2], "{}", def.id);
    for f in &def.fases[oitavas..def.fases.len() - 1] {
        assert!(
            matches!(
                chave_de(f),
                Some((_, LegMode::TwoLegs, HomeRule::BetterSeed))
            ),
            "{}",
            def.id
        );
    }
    assert!(
        matches!(
            def.fases.last(),
            Some(StageDef::Final(e)) if e.jogos == LegMode::Single
                && matches!(e.mando, HomeRule::NeutralVenue { .. })
        ),
        "{}: final unica em sede neutra",
        def.id
    );
}

/// Frente LB: a Libertadores do sample segue o regulamento de 2026: 3 fases
/// preliminares em ida e volta (6, 16 e 8 clubes), 8 grupos de 4 com os 4
/// da 3a fase, e o mata-mata.
#[test]
fn libertadores_do_sample_segue_o_regulamento() {
    let def = libertadores(ANO_PADRAO);
    let previas: Vec<(u16, LegMode)> = def.fases[..3]
        .iter()
        .filter_map(|f| chave_de(f).map(|c| (c.0, c.1)))
        .collect();
    assert_eq!(
        previas,
        [
            (6, LegMode::TwoLegs),
            (16, LegMode::TwoLegs),
            (8, LegMode::TwoLegs)
        ]
    );
    assert_eq!(grupos_de(&def.fases[3]), Some((8, 32)));
    assert!(
        def.fases[3]
            .entrada()
            .fontes()
            .contains(&de("libertadores", 2, 1, 4)),
        "os 4 vencedores da 3a fase vao aos grupos"
    );
    confere_mata_mata(&def, 4);
    assert_eq!(usize::from(FASE_FINAL_LIBERTADORES), def.fases.len() - 1);
}

/// Frente LB: a Sul-Americana do sample recebe os perdedores da 3a fase nos
/// grupos e os 3os dos grupos da Libertadores nos playoffs contra os 2os dela.
#[test]
fn sul_americana_do_sample_recebe_os_da_libertadores() {
    let def = sul_americana(ANO_PADRAO);
    assert_eq!(grupos_de(&def.fases[0]), Some((8, 32)));
    assert!(
        def.fases[0]
            .entrada()
            .fontes()
            .contains(&de("libertadores", 2, 5, 8))
    );
    assert_eq!(
        def.fases[1].entrada().fontes(),
        [de("sul-americana", 0, 9, 16), de("libertadores", 3, 17, 24)]
    );
    confere_mata_mata(&def, 2);
    assert_eq!(usize::from(FASE_FINAL_SUL_AMERICANA), def.fases.len() - 1);
}

/// Frente LB: a Libertadores e a Sul-Americana do Brasfoot: 8 grupos de 4, o
/// 3o da Libertadores nos playoffs da Sul-Americana e o mata-mata.
#[test]
fn copas_conmebol_do_brasfoot_seguem_o_regulamento() {
    let sede = HomeRule::NeutralVenue {
        stadium: "x".to_owned(),
    };
    let lib = copa_conmebol("lib", "L", (1, 4), None, ANO_PADRAO, sede.clone());
    let sul = copa_conmebol("sul", "S", (5, 8), Some("lib"), ANO_PADRAO, sede);
    assert_eq!(grupos_de(&lib.fases[0]), Some((8, 32)));
    assert_eq!(grupos_de(&sul.fases[0]), Some((8, 32)));
    confere_mata_mata(&lib, 1);
    confere_mata_mata(&sul, 2);
    assert_eq!(
        sul.fases[1].entrada().fontes(),
        [de("sul", 0, 9, 16), de("lib", 0, 17, 24)]
    );
}

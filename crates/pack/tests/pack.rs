//! Carga deterministica de `data/mini` e todas as rejeicoes do validador.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::path::Path;

use serde_json::{Value, json};
use uaifoot_core::{
    CalendarError, ClubId, CoachId, CoreError, FixedSaveOptions, ModoJogo, PlayerId,
};
use uaifoot_pack::{
    Files, MAX_UNPACKED_BYTES, PackError, archive, build, instantiate_sim_state, load, load_bytes,
    manifest::PackManifest, schema::parse_date,
};

type TestResult = Result<(), Box<dyn Error>>;

/// Quadro de arbitragem.
const REFEREES: &str = "arbitros.json";
const CLUB: &str = "clubes/atletico-brumavento.json";

fn sample() -> Result<Files, Box<dyn Error>> {
    pack_dir("mini")
}

/// Os arquivos de `data/<nome>`.
fn pack_dir(nome: &str) -> Result<Files, Box<dyn Error>> {
    fn walk(dir: &Path, prefix: &str, files: &mut Files) -> TestResult {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let file_name = entry.file_name().to_string_lossy().into_owned();
            if file_name.starts_with('.') {
                continue; // como a CLI
            }
            let name = format!("{prefix}{file_name}");
            if entry.file_type()?.is_dir() {
                walk(&entry.path(), &format!("{name}/"), files)?;
            } else {
                files.insert(name, fs::read(entry.path())?);
            }
        }
        Ok(())
    }
    let mut files = Files::new();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../data")
        .join(nome);
    walk(&dir, "", &mut files)?;
    Ok(files)
}

/// Epico 13: as fontes continentais precisam de classificados na lista
/// `conmebol` e de uma selecao da confederacao que gere clubes.
#[test]
fn continental_sources_need_qualifiers_and_a_nation_that_generates_clubs() -> TestResult {
    let files = pack_dir("sample")?;
    build(&files)?;
    let lib = "competicoes/libertadores.ron";
    let mut alterado = files.clone();
    let texto = String::from_utf8(files.get(lib).ok_or("sem libertadores")?.clone())?;
    alterado.insert(
        lib.to_owned(),
        texto.replacen("to_pos: 7,", "to_pos: 70,", 1).into_bytes(),
    );
    let error = rejected(&alterado)?;
    assert!(error.to_string().contains("conmebol"), "{error}");

    // as selecoes que geram clubes sem nenhum clube proprio: o mundo gera os
    // que as vagas pedem a partir delas, entao o pack continua valido
    let mut alterado = files.clone();
    for nacao in ["argental", "uruvia"] {
        let caminho = format!("selecoes/{nacao}.json");
        let mut json: Value = serde_json::from_slice(files.get(&caminho).ok_or("sem selecao")?)?;
        json["geracao"]["clubes"] = json!(0);
        alterado.insert(caminho, serde_json::to_vec(&json)?);
    }
    build(&alterado)?;
    Ok(())
}

/// Erro do build de `data/mini` depois de editar um arquivo JSON.
fn edited(path: &str, edit: impl FnOnce(&mut Value)) -> Result<PackError, Box<dyn Error>> {
    let mut files = sample()?;
    let mut value = serde_json::from_slice(files.get(path).ok_or("sem arquivo")?)?;
    edit(&mut value);
    files.insert(path.to_owned(), serde_json::to_vec(&value)?);
    rejected(&files)
}

/// Como [`edited`], quando o pack continua valido.
fn build_edited(path: &str, edit: impl FnOnce(&mut Value)) -> Result<(), Box<dyn Error>> {
    let mut files = sample()?;
    let mut value = serde_json::from_slice(files.get(path).ok_or("sem arquivo")?)?;
    edit(&mut value);
    files.insert(path.to_owned(), serde_json::to_vec(&value)?);
    build(&files)?;
    Ok(())
}

fn rejected(files: &Files) -> Result<PackError, Box<dyn Error>> {
    Ok(build(files).err().ok_or("o pack deveria ser recusado")?)
}

fn array<'a>(value: &'a mut Value, key: &str) -> Result<&'a mut Vec<Value>, &'static str> {
    value
        .get_mut(key)
        .and_then(Value::as_array_mut)
        .ok_or("sem lista")
}

#[test]
fn sample_builds_and_reloads_identically() -> TestResult {
    let files = sample()?;
    let (bytes, pack) = build(&files)?;
    let (again, _) = build(&sample()?)?;
    assert_eq!(bytes, again);
    assert_eq!(load_bytes(&bytes)?, pack);
    assert_eq!(load(&archive::read(&bytes, MAX_UNPACKED_BYTES)?)?, pack);

    let id = &pack.manifest.pack_id;
    assert!(id.starts_with("mini@2026-11-29+"), "{id}");
    assert_eq!(id.rsplit('+').next().map(str::len), Some(64));

    assert_eq!(pack.selecoes.len(), 1);
    assert!(pack.clubes.len() >= 8);
    assert_eq!(pack.tecnicos.len(), pack.clubes.len());
    assert_eq!(pack.jogadores.len(), pack.clubes.len() * 30);
    assert!(!pack.arbitros.is_empty() && !pack.regras.is_empty());
    assert!(pack.calendario.competicoes.is_empty());
    Ok(())
}

#[test]
fn pack_id_is_frozen() -> TestResult {
    let manifest = PackManifest {
        schema_version: 1,
        name: "ouro".to_owned(),
        date: "2026-11-29".to_owned(),
        pack_id: "ignorado".to_owned(),
    };
    let files: Files = [
        ("calendario.ron".to_owned(), b"(competicoes: [])".to_vec()),
        ("manifest.ron".to_owned(), b"ignorado".to_vec()),
        ("selecoes/a.json".to_owned(), b"{}".to_vec()),
    ]
    .into();
    // mudar este valor e mudar o formato (AD-18)
    assert_eq!(
        manifest.compute_pack_id(&files)?,
        "ouro@2026-11-29+e4ccf8cfc34ba3461028c5b92771af6c871ee6621ec8e7d4a621306ca18faaf0"
    );
    Ok(())
}

#[test]
fn indexed_references_match_the_source() -> TestResult {
    let mut files = sample()?;
    files.insert(
        "selecoes/aurelia.json".to_owned(),
        serde_json::to_vec(&json!({
            "id": "aurelia",
            "nome": "Aurelia",
            "cores": {"primaria": "#000000", "secundaria": "#ffffff"},
        }))?,
    );
    let mut club: Value = serde_json::from_slice(files.get(CLUB).ok_or("sem clube")?)?;
    club["pais"] = json!("aurelia");
    // o primeiro clube fica com o ultimo CoachId
    club["tecnico"]["id"] = json!("zz-tecnico");
    files.insert(CLUB.to_owned(), serde_json::to_vec(&club)?);
    let mut referees: Value = serde_json::from_slice(files.get(REFEREES).ok_or("sem arbitros")?)?;
    referees[1]["pais"] = json!("aurelia");
    files.insert(REFEREES.to_owned(), serde_json::to_vec(&referees)?);

    let (_, pack) = build(&files)?;
    let (id, loaded) = pack.clubes.iter().next().ok_or("sem clubes")?;
    assert_eq!((id, loaded.id.as_str()), (ClubId(0), "atletico-brumavento"));
    assert_eq!(pack.selecoes.get(loaded.pais)?.id, "aurelia");
    assert_eq!(loaded.tecnico, CoachId(7));
    assert_eq!(pack.tecnicos.get(loaded.tecnico)?.id, "zz-tecnico");
    for (key, squad) in [
        ("profissionais", &loaded.profissionais),
        ("juniores", &loaded.juniores),
    ] {
        let source: Vec<&str> = array(&mut club, key)?
            .iter()
            .filter_map(|j| j["id"].as_str())
            .collect();
        let resolved = squad
            .iter()
            .map(|&id| pack.jogadores.get(id).map(|j| j.id.as_str()))
            .collect::<Result<Vec<_>, _>>()?;
        assert_eq!(resolved, source, "{key}");
    }
    let first = *loaded.profissionais.first().ok_or("sem elenco")?;
    let born = club["profissionais"][0]["nascimento"].as_str();
    assert_eq!(
        Some(pack.jogadores.get(first)?.nascimento),
        born.and_then(parse_date)
    );
    for (id, nation) in [("arb-sample-01", "valdoria"), ("arb-sample-02", "aurelia")] {
        let (_, referee) = pack
            .arbitros
            .iter()
            .find(|(_, a)| a.id == id)
            .ok_or("sem arbitro")?;
        assert_eq!(pack.selecoes.get(referee.pais)?.id, nation, "{id}");
    }
    Ok(())
}

#[test]
fn numeric_ids_follow_the_textual_ids() -> TestResult {
    let (_, pack) = build(&sample()?)?;
    fn in_order<'a>(slugs: impl Iterator<Item = &'a String>) -> bool {
        slugs.collect::<Vec<_>>().windows(2).all(|w| w[0] < w[1])
    }
    assert!(in_order(pack.clubes.iter().map(|(_, c)| &c.id)));
    assert!(in_order(pack.jogadores.iter().map(|(_, j)| &j.id)));
    assert!(in_order(pack.tecnicos.iter().map(|(_, t)| &t.id)));
    assert!(in_order(pack.arbitros.iter().map(|(_, a)| &a.id)));
    assert_eq!(pack.clubes.iter().next().map(|(id, _)| id), Some(ClubId(0)));
    assert_eq!(
        pack.jogadores.iter().next().map(|(id, _)| id),
        Some(PlayerId(0))
    );

    // a ordem e a do id do jogador, nao a do clube ou a do arquivo
    let mut files = sample()?;
    let mut club: Value = serde_json::from_slice(files.get(CLUB).ok_or("sem clube")?)?;
    let last = array(&mut club, "juniores")?.last_mut().ok_or("vazio")?;
    last["id"] = json!("aaa");
    files.insert(CLUB.to_owned(), serde_json::to_vec(&club)?);
    let (_, pack) = build(&files)?;
    assert_eq!(pack.jogadores.get(PlayerId(0))?.id, "aaa");
    Ok(())
}

#[test]
fn rejects_insufficient_squads() -> TestResult {
    let short = edited(CLUB, |c| {
        // tira um atacante sobrando: 22 profissionais
        if let Ok(squad) = array(c, "profissionais") {
            squad.truncate(22);
        }
    })?;
    assert_eq!(
        short,
        PackError::InvalidSquadComposition {
            clube: "atletico-brumavento".to_owned(),
            motivo: "profissionais: 22 de 23, ATA: 4 de 5".to_owned(),
        }
    );
    let keepers = edited(CLUB, |c| {
        c["profissionais"][0]["posicoes"] = json!({"ZAG": "Natural"});
    })?;
    assert!(keepers.to_string().contains("GOL: 2 de 3"), "{keepers}");
    // posicoes 3..11 sao DEF e 11..18 MEI
    for (at, expected) in [(3, "DEF: 7 de 8"), (11, "MEI: 6 de 7")] {
        let error = edited(CLUB, |c| {
            c["profissionais"][at]["posicoes"] = json!({"CA": "Natural"});
        })?;
        assert!(error.to_string().contains(expected), "{error}");
    }
    let juniors = edited(CLUB, |c| {
        if let Ok(squad) = array(c, "juniores") {
            squad.pop();
        }
    })?;
    assert!(
        juniors.to_string().contains("juniores: 6 de 7"),
        "{juniors}"
    );
    Ok(())
}

#[test]
fn rejects_unknown_references() -> TestResult {
    for pointer in [
        "/pais",
        "/estadio",
        "/tecnico/pais",
        "/profissionais/3/pais",
        "/juniores/0/pais",
    ] {
        let error = edited(CLUB, |c| {
            if let Some(field) = c.pointer_mut(pointer) {
                *field = json!("atlantida");
            }
        })?;
        assert!(
            matches!(&error, PackError::UnknownReference { id, caminho, .. }
                if id == "atlantida" && caminho == CLUB),
            "{pointer}: {error}"
        );
    }
    let mut files = sample()?;
    files.insert(
        "calendario.ron".to_owned(),
        b"(competicoes: [\"copa-fantasma\"])".to_vec(),
    );
    let error = rejected(&files)?;
    assert!(
        matches!(&error, PackError::UnknownReference { id, .. } if id == "copa-fantasma"),
        "{error}"
    );
    Ok(())
}

#[test]
fn competitions_are_checked() -> TestResult {
    let competition = |regras: &str, participantes: &str, until: &str, calendar: &str| {
        let mut files = sample()?;
        files.insert(
            "competicoes/copa.ron".to_owned(),
            format!(
                "(id: \"copa\", nome: \"Copa\", regras: \"{regras}\", participantes: \
                 [{participantes}], valid_from: 2027, valid_until: {until})"
            )
            .into_bytes(),
        );
        files.insert(
            "calendario.ron".to_owned(),
            format!("(competicoes: [{calendar}])").into_bytes(),
        );
        Ok::<_, Box<dyn Error>>(files)
    };
    let club = "\"atletico-brumavento\"";
    let cup = "\"copa\"";
    build(&competition("padrao", club, "None", cup)?)?;
    build(&competition("padrao", club, "Some(2027)", cup)?)?;

    let error = rejected(&competition("padrao", "\"fantasma\"", "None", cup)?)?;
    assert!(
        matches!(error, PackError::UnknownReference { tipo: "clube", .. }),
        "{error}"
    );
    let error = rejected(&competition("fantasma", club, "None", cup)?)?;
    assert!(
        matches!(error, PackError::UnknownReference { tipo: "regras", .. }),
        "{error}"
    );
    let twice = format!("{club}, {club}");
    let error = rejected(&competition("padrao", &twice, "None", cup)?)?;
    assert!(
        matches!(
            error,
            PackError::DuplicateId {
                tipo: "participante",
                ..
            }
        ),
        "{error}"
    );
    let twice = format!("{cup}, {cup}");
    let error = rejected(&competition("padrao", club, "None", &twice)?)?;
    assert!(
        matches!(
            error,
            PackError::DuplicateId {
                tipo: "competicao",
                ..
            }
        ),
        "{error}"
    );
    let error = rejected(&competition("padrao", club, "Some(2026)", cup)?)?;
    assert!(error.to_string().contains("valid_until"), "{error}");
    Ok(())
}

#[test]
fn rejects_out_of_range_rules_and_bad_values_elsewhere() -> TestResult {
    let rules = "regras/padrao.ron";
    let with_confidence = |value: &str| {
        let mut files = sample()?;
        let text = String::from_utf8(files.get(rules).ok_or("sem regras")?.clone())?;
        let text = text.replace(
            "confianca_inicial: 60",
            &format!("confianca_inicial: {value}"),
        );
        files.insert(rules.to_owned(), text.into_bytes());
        Ok::<_, Box<dyn Error>>(files)
    };
    build(&with_confidence("100")?)?;
    let error = rejected(&with_confidence("101")?)?;
    assert!(error.to_string().contains("confianca_inicial"), "{error}");

    let error = edited(REFEREES, |a| a[0]["pais"] = json!("atlantida"))?;
    assert!(
        matches!(&error, PackError::UnknownReference { caminho, tipo: "selecao", .. }
            if caminho == REFEREES),
        "{error}"
    );

    for geracao in [
        json!({"forca": 0, "confederacao": "Uefa", "nomes": ["A"], "sobrenomes": ["B"]}),
        json!({"forca": 101, "confederacao": "Uefa", "nomes": ["A"], "sobrenomes": ["B"]}),
        json!({"forca": 50, "confederacao": "Uefa", "nomes": [], "sobrenomes": ["B"]}),
        json!({"forca": 50, "confederacao": "Uefa", "nomes": ["A"], "sobrenomes": [" "]}),
    ] {
        let error = edited("selecoes/valdoria.json", |v| v["geracao"] = geracao.clone())?;
        assert!(
            matches!(&error, PackError::InvalidNationDef { selecao, .. } if selecao == "valdoria"),
            "{error}"
        );
    }

    for (path, pointer, value) in [
        ("selecoes/valdoria.json", "/cores/secundaria", "#12345"),
        (CLUB, "/uniformes/1/meiao", "#gggggg"),
        (CLUB, "/profissionais/0/id", "Jogador 1"),
        (CLUB, "/tecnico/id", "tec_1"),
    ] {
        let error = edited(path, |v| {
            if let Some(field) = v.pointer_mut(pointer) {
                *field = json!(value);
            }
        })?;
        assert!(
            matches!(&error, PackError::InvalidRecord { caminho, .. } if caminho == path),
            "{pointer}: {error}"
        );
    }
    Ok(())
}

#[test]
fn rejects_duplicate_ids_and_bad_records() -> TestResult {
    let error = edited(CLUB, |c| {
        c["juniores"][0]["id"] = c["profissionais"][0]["id"].clone();
    })?;
    assert!(
        matches!(
            error,
            PackError::DuplicateId {
                tipo: "jogador",
                ..
            }
        ),
        "{error}"
    );
    // o mesmo tecnico em dois clubes
    let files = sample()?;
    let other: Value = serde_json::from_slice(
        files
            .iter()
            .find(|(path, _)| path.starts_with("clubes/") && *path != CLUB)
            .ok_or("um clube so")?
            .1,
    )?;
    let error = edited(CLUB, |c| {
        c["tecnico"]["id"] = other["tecnico"]["id"].clone()
    })?;
    assert!(
        matches!(
            error,
            PackError::DuplicateId {
                tipo: "tecnico",
                ..
            }
        ),
        "{error}"
    );

    for (pointer, value) in [
        ("/id", json!("outro-nome")),
        ("/id", json!("Maiusculo")),
        ("/cores/primaria", json!("azul")),
        ("/profissionais/0/nascimento", json!("2001-02-30")),
        ("/profissionais/0/posicoes", json!({"LIB": "Natural"})),
        ("/tecnico", json!(null)),
    ] {
        let error = edited(CLUB, |c| {
            if let Some(field) = c.pointer_mut(pointer) {
                *field = value;
            }
        })?;
        assert!(error.to_string().contains(CLUB), "{pointer}: {error}");
    }
    let error = edited(CLUB, |c| c["campo_novo"] = json!(1))?;
    assert!(matches!(error, PackError::Parse { .. }), "{error}");
    Ok(())
}

#[test]
fn rejects_bad_files_and_manifest() -> TestResult {
    for (path, content) in [
        ("clube/x.json", "{}"),
        ("clubes/x.ron", "()"),
        ("leiame.txt", ""),
        ("../fora.json", "{}"),
        ("clubes/quebrado.json", "{"),
    ] {
        let mut files = sample()?;
        files.insert(path.to_owned(), content.as_bytes().to_vec());
        let error = rejected(&files)?;
        assert!(error.to_string().contains(path), "{path}: {error}");
    }
    for missing in ["manifest.ron", "calendario.ron", "regras/padrao.ron"] {
        let mut files = sample()?;
        files.remove(missing);
        let error = rejected(&files)?;
        assert!(matches!(error, PackError::MissingFile { .. }), "{error}");
    }
    let mut files = sample()?;
    // um schema futuro pode ter campos que esta versao nao conhece
    files.insert(
        "manifest.ron".to_owned(),
        b"(schema_version: 99, novidade: true)".to_vec(),
    );
    assert_eq!(
        rejected(&files)?,
        PackError::UnknownSchemaVersion {
            encontrada: 99,
            suportada: 13
        }
    );
    // campo desconhecido: a sonda de versao o percorre recursivamente
    let deep = format!(
        "(schema_version: 13, x: {}{})",
        "[".repeat(100_000),
        "]".repeat(100_000)
    );
    files.insert("manifest.ron".to_owned(), deep.into_bytes());
    let error = rejected(&files)?;
    assert!(
        matches!(&error, PackError::Parse { caminho, motivo }
            if caminho == "manifest.ron" && motivo.contains("recursion")),
        "{error}"
    );
    // o nome da struct escrito por extenso tambem vale
    let mut named = sample()?;
    named.insert(
        "manifest.ron".to_owned(),
        b"PackManifest(schema_version: 13, name: \"sample\", date: \"2026-11-29\")".to_vec(),
    );
    build(&named)?;
    for bad in [
        "(schema_version: 13, name: \"a+b\", date: \"2026-11-29\")",
        "(schema_version: 13, name: \"a\", date: \"ontem\")",
    ] {
        files.insert("manifest.ron".to_owned(), bad.as_bytes().to_vec());
        let error = rejected(&files)?;
        assert!(matches!(error, PackError::InvalidRecord { .. }), "{error}");
    }
    Ok(())
}

#[test]
fn pack_id_covers_content_and_manifest() -> TestResult {
    let (bytes, pack) = build(&sample()?)?;
    let files = archive::read(&bytes, MAX_UNPACKED_BYTES)?;
    let mut tampered = files.clone();
    tampered.get_mut(CLUB).ok_or("sem clube")?.push(b'\n');
    let error = load(&tampered).err().ok_or("aceitou conteudo alterado")?;
    assert!(matches!(error, PackError::PackIdMismatch { .. }), "{error}");

    let renamed = PackManifest {
        name: "outro".to_owned(),
        ..pack.manifest
    };
    let mut tampered = files;
    tampered.insert("manifest.ron".to_owned(), renamed.to_bytes()?);
    let error = load(&tampered).err().ok_or("aceitou manifesto alterado")?;
    assert!(matches!(error, PackError::PackIdMismatch { .. }), "{error}");
    Ok(())
}

#[test]
fn archive_is_sorted_ustar_with_fixed_metadata() -> TestResult {
    let files: Files = [("b".to_owned(), vec![7; 513]), ("a".to_owned(), vec![])].into();
    let bytes = archive::write(&files)?;
    // cabecalho a, cabecalho b, 2 blocos de b, 2 blocos de fim
    assert_eq!(bytes.len(), 6 * 512);
    assert_eq!(&bytes[..2], b"a\0");
    assert_eq!(&bytes[512..514], b"b\0");
    assert_eq!(&bytes[100..124], b"0000644\x000000000\x000000000\0");
    assert_eq!(&bytes[136..148], b"00000000000\0");
    assert_eq!(archive::read(&bytes, MAX_UNPACKED_BYTES)?, files);

    // a mesma entrada duas vezes, e fora de ordem
    let swapped = [&bytes[512..2048], &bytes[..512], &bytes[2048..]].concat();
    let repeated = [&bytes[..512], &bytes[..]].concat();
    for bad in [swapped, repeated] {
        let error = archive::read(&bad, MAX_UNPACKED_BYTES);
        assert!(matches!(error, Err(PackError::Archive { .. })), "{error:?}");
    }
    Ok(())
}

/// Recalcula o checksum do primeiro cabecalho.
fn reseal(tar: &mut [u8]) {
    tar[148..156].fill(b' ');
    let sum: u32 = tar[..512].iter().map(|&b| u32::from(b)).sum();
    tar[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
}

#[test]
fn archive_rejects_well_checksummed_bad_entries() -> TestResult {
    let good = archive::write(&[("abcd".to_owned(), vec![1; 10])].into())?;
    let patched = |at: usize, value: &[u8]| {
        let mut tar = good.clone();
        tar[at..at + value.len()].copy_from_slice(value);
        reseal(&mut tar);
        archive::read(&tar, MAX_UNPACKED_BYTES)
    };
    // o proprio remendo nao invalida o checksum
    assert!(patched(0, b"abce").is_ok());
    for (at, value) in [
        (156, &b"5"[..]),  // diretorio
        (156, &b"2"[..]),  // link simbolico
        (345, &b"p"[..]),  // prefix
        (0, &b"\xff"[..]), // nome nao UTF-8
    ] {
        let result = patched(at, value);
        assert!(
            matches!(result, Err(PackError::Archive { .. })),
            "{at}: {result:?}"
        );
    }
    for name in [&b"../x"[..], b"a\x1b[m", b"a\nbc"] {
        let result = patched(0, name);
        assert!(
            matches!(result, Err(PackError::InvalidPath { .. })),
            "{name:?}: {result:?}"
        );
    }
    let mut trailing = good.clone();
    *trailing.last_mut().ok_or("vazio")? = 1;
    let mut appended = good.clone();
    appended.extend_from_slice(&good);
    for tar in [trailing, appended] {
        let result = archive::read(&tar, MAX_UNPACKED_BYTES);
        assert!(
            matches!(result, Err(PackError::Archive { .. })),
            "{result:?}"
        );
    }
    Ok(())
}

#[test]
fn paths_with_control_characters_are_rejected() {
    for path in ["clubes/\u{1b}[31m.json", "a\tb", "a\u{7f}", "a\u{9b}"] {
        let result = archive::check_path(path);
        assert!(
            matches!(result, Err(PackError::InvalidPath { .. })),
            "{path:?}"
        );
        let message = result.err().map(|e| e.to_string()).unwrap_or_default();
        assert!(!message.contains(char::is_control), "{message:?}");
    }
}

#[test]
fn archive_rejects_corruption_and_excess_size() -> TestResult {
    let (bytes, _) = build(&sample()?)?;
    let limit = bytes.len() as u64;
    archive::read(&bytes, limit)?;
    assert_eq!(
        archive::read(&bytes, limit - 1),
        Err(PackError::TooLarge { limite: limit - 1 })
    );
    // cabecalho que declara 8 GiB, com checksum correto
    let mut bomb = archive::write(&[("a".to_owned(), vec![])].into())?;
    bomb[124..136].copy_from_slice(b"77777777777\0");
    reseal(&mut bomb);
    assert_eq!(
        archive::read(&bomb, MAX_UNPACKED_BYTES),
        Err(PackError::TooLarge {
            limite: MAX_UNPACKED_BYTES
        })
    );
    // todo truncamento e todo byte trocado no primeiro cabecalho: erro, nunca panico
    let small = archive::write(&[("a".to_owned(), vec![1; 10])].into())?;
    for end in 0..small.len() {
        assert!(
            matches!(
                archive::read(&small[..end], limit),
                Err(uaifoot_pack::PackError::Archive { .. })
            ),
            "{end}"
        );
    }
    // o byte 155 e o terminador do checksum, que o formato nao cobre
    for at in (0..512).filter(|&at| at != 155) {
        let mut bad = small.clone();
        bad[at] ^= 0xff;
        assert!(
            matches!(
                archive::read(&bad, limit),
                Err(uaifoot_pack::PackError::Archive { .. })
            ),
            "{at}"
        );
    }
    assert!(matches!(
        load_bytes(b"nao e um tar"),
        Err(uaifoot_pack::PackError::Archive {
            motivo: "arquivo truncado",
            ..
        })
    ));
    Ok(())
}

#[test]
fn virada_must_be_a_day_that_exists_every_year() -> TestResult {
    let with = |mes: u8, dia: u8| -> Result<_, Box<dyn Error>> {
        let mut files = sample()?;
        let calendar = format!("(competicoes: [], virada: Some((mes: {mes}, dia: {dia})))");
        files.insert("calendario.ron".to_owned(), calendar.into_bytes());
        Ok(files)
    };
    build(&with(12, 28)?)?;
    let error = rejected(&with(11, 30)?)?;
    assert!(
        error.to_string().contains("precisa ser em dezembro"),
        "{error}"
    );
    for (mes, dia) in [(2, 29), (13, 1), (12, 32)] {
        let error = rejected(&with(mes, dia)?)?;
        assert!(
            matches!(&error, PackError::InvalidRecord { caminho, motivo, .. }
                if caminho == "calendario.ron" && motivo == "virada invalida"),
            "{mes}/{dia}: {error}"
        );
    }
    Ok(())
}

#[test]
fn rejects_invalid_players_naming_player_and_field() -> TestResult {
    let id = serde_json::from_slice::<Value>(sample()?.get(CLUB).ok_or("sem clube")?)?["juniores"]
        [0]["id"]
        .clone();
    for (field, value, expected) in [
        (
            "/atributos/tecnicos/passe",
            json!(0),
            "atributos.tecnicos.passe",
        ),
        (
            "/atributos/goleiro/posicionamento",
            json!(100),
            "atributos.goleiro.posicionamento",
        ),
        ("/potencial", json!(0), "potencial"),
        ("/potencial", json!(100), "potencial"),
        ("/estado", json!({"moral": 100}), "estado.moral"),
        ("/estado", json!({"forma": 0}), "estado.forma"),
        ("/estado", json!({"condicao": 101}), "estado.condicao"),
        (
            "/caracteristicas",
            json!(["Veloz", "Lider", "Muralha"]),
            "caracteristicas",
        ),
        ("/caracteristicas", json!(["Goleador"]), "caracteristicas"),
        (
            "/caracteristicas",
            json!(["Veloz", "Veloz"]),
            "caracteristicas",
        ),
        ("/posicoes", json!({"CA": "Adaptado"}), "posicoes"),
        ("/posicoes", json!({}), "posicoes"),
    ] {
        let error = edited(CLUB, |c| {
            if let Some(slot) = c["juniores"][0].pointer_mut(field) {
                *slot = value.clone();
            }
        })?;
        assert!(
            matches!(&error, PackError::InvalidPlayer { caminho, jogador, campo, .. }
                if caminho == CLUB && id == jogador.as_str() && campo == expected),
            "{field} {value}: {error}"
        );
    }

    // os limites validos passam, e o estado e opcional
    let mut files = sample()?;
    let mut club: Value = serde_json::from_slice(files.get(CLUB).ok_or("sem clube")?)?;
    let player = &mut club["juniores"][0];
    player["atributos"]["tecnicos"]["passe"] = json!(1);
    player["potencial"] = json!(99);
    player["caracteristicas"] = json!(["Veloz", "Lider"]);
    player.as_object_mut().ok_or("sem objeto")?.remove("estado");
    files.insert(CLUB.to_owned(), serde_json::to_vec(&club)?);
    build(&files)?;
    Ok(())
}

#[test]
fn rejects_bad_player_rules() -> TestResult {
    let path = "regras/jogadores.ron";
    for (from, to, expected) in [
        ("\"PegadorDePenalti\",", "", "caracteristicas"),
        ("\"PegadorDePenalti\"", "\"Veloz\"", "caracteristicas"),
        ("\"PegadorDePenalti\"", "\"\"", "caracteristicas"),
        ("natural: 0", "natural: 10001", "perdas_bps"),
        ("adaptado: 1000", "adaptado: 10001", "perdas_bps"),
        ("improvisado: 2500", "improvisado: 10001", "perdas_bps"),
        ("muito_alto: 82", "muito_alto: 70", "faixas_potencial"),
        ("(alto: 70", "(alto: 0", "faixas_potencial"),
        ("muito_alto: 82", "muito_alto: 100", "faixas_potencial"),
        ("Reflexo: 3500", "Reflexo: 3499", "pesos de GOL"),
        ("        CA: {", "        // CA: {", "pesos de CA"),
    ] {
        let mut files = sample()?;
        let text = String::from_utf8(files.get(path).ok_or("sem regras")?.clone())?;
        assert!(text.contains(from), "{from}");
        files.insert(path.to_owned(), text.replacen(from, to, 1).into_bytes());
        let error = rejected(&files)?;
        assert!(
            matches!(&error, PackError::InvalidRecord { caminho, motivo, .. }
                if caminho == path && motivo.contains(expected)),
            "{to}: {error}"
        );
    }
    let mut files = sample()?;
    files.remove(path);
    assert_eq!(
        rejected(&files)?,
        PackError::MissingFile {
            caminho: "regras/jogadores.ron"
        }
    );
    Ok(())
}

/// Pedido de 16/12/2026: a matriz de posicoes e dado do pack; o validador
/// confere diagonal 0, goleiro so com goleiro e os lados espelhados.
#[test]
fn compatibility_matrix_is_well_formed() -> TestResult {
    let path = "regras/jogadores.ron";
    let pack = build(&sample()?)?;
    let matriz = &pack.1.regras_jogadores.compatibilidade;
    assert_eq!(matriz.len(), 12);
    for (from, to, expected) in [
        ("ZAG: {ZAG: 0,", "ZAG: {ZAG: 100,", "diagonal"),
        (
            "GOL: {GOL: 0}",
            "GOL: {GOL: 0, ZAG: 5000}",
            "GOL so com GOL",
        ),
        (
            "ZAG: {ZAG: 0,",
            "ZAG: {GOL: 5000, ZAG: 0,",
            "GOL so com GOL",
        ),
        ("LD: {ZAG: 1500,", "LD: {ZAG: 1400,", "espelhar"),
        ("PD: 1500, PE: 2500", "PD: 1600, PE: 2500", "espelhar"),
        ("CA: {ZAG: 3000, ", "CA: {", "sem CA em ZAG"),
        (
            "perda_emergencia_bps: 6000",
            "perda_emergencia_bps: 3000",
            "abaixo",
        ),
    ] {
        let mut files = sample()?;
        let text = String::from_utf8(files.get(path).ok_or("sem regras")?.clone())?;
        assert!(text.contains(from), "{from}");
        files.insert(path.to_owned(), text.replacen(from, to, 1).into_bytes());
        let error = rejected(&files)?;
        assert!(
            matches!(&error, PackError::InvalidRecord { caminho, motivo, .. }
                if caminho == path && motivo.contains(expected)),
            "{to}: {error}"
        );
    }
    Ok(())
}

#[test]
fn rejects_invalid_recovery_rules_with_invalid_player_rules() -> TestResult {
    let path = "regras/jogadores.ron";
    for (from, to, campo_esperado) in [
        // faixa etaria lacunar (pula 24)
        (
            "(0, 23), (24, 28)",
            "(0, 23), (25, 28)",
            "recuperacao.faixas_idade",
        ),
        // faixa de resistencia com sobreposicao
        (
            "(1, 49), (50, 69)",
            "(1, 50), (50, 69)",
            "recuperacao.faixas_resistencia",
        ),
        // ganho diario zero
        (
            "(16, 14, 11, 8)",
            "(16, 14, 11, 0)",
            "recuperacao.ganho_condicao",
        ),
        // janela de forma fora de 1..=20
        (
            "janela_forma: 5",
            "janela_forma: 0",
            "recuperacao.janela_forma",
        ),
        (
            "janela_forma: 5",
            "janela_forma: 21",
            "recuperacao.janela_forma",
        ),
        // deltas de moral com sinal invertido
        (
            "delta_moral_vitoria: 2",
            "delta_moral_vitoria: 0",
            "recuperacao.delta_moral_vitoria",
        ),
        (
            "delta_moral_derrota: -2",
            "delta_moral_derrota: 0",
            "recuperacao.delta_moral_derrota",
        ),
        (
            "delta_moral_titular: 1",
            "delta_moral_titular: 0",
            "recuperacao.delta_moral_titular",
        ),
        (
            "delta_moral_banco: -1",
            "delta_moral_banco: 0",
            "recuperacao.delta_moral_banco",
        ),
    ] {
        let mut files = sample()?;
        let text = String::from_utf8(files.get(path).ok_or("sem regras")?.clone())?;
        assert!(text.contains(from), "{from}");
        files.insert(path.to_owned(), text.replacen(from, to, 1).into_bytes());
        let error = rejected(&files)?;
        assert!(
            matches!(&error, PackError::InvalidPlayerRules { caminho, campo, .. }
                if caminho == path && campo == campo_esperado),
            "{to}: {error}"
        );
    }
    Ok(())
}

#[test]
fn referees_are_checked() -> TestResult {
    for campo in ["precisao", "rigor_cartoes", "condicionamento"] {
        for valor in [0, 100] {
            let error = edited(REFEREES, |a| a[0][campo] = json!(valor))?;
            assert!(
                matches!(&error, PackError::InvalidReferee { caminho, arbitro, campo: c, .. }
                    if caminho == REFEREES && arbitro == "arb-sample-01" && *c == campo),
                "{campo}={valor}: {error}"
            );
            assert!(error.to_string().contains("1..=99"), "{error}");
        }
        build_edited(REFEREES, |a| a[0][campo] = json!(1))?;
        build_edited(REFEREES, |a| a[0][campo] = json!(99))?;
    }
    let error = edited(REFEREES, |a| a[0]["id"] = json!("Arb 01"))?;
    assert!(
        matches!(&error, PackError::InvalidRecord { caminho, registro, .. }
            if caminho == REFEREES && registro == "Arb 01"),
        "{error}"
    );
    let error = edited(REFEREES, |a| a[1]["id"] = json!("arb-sample-01"))?;
    assert!(
        matches!(
            error,
            PackError::DuplicateId {
                tipo: "arbitro",
                ..
            }
        ),
        "{error}"
    );
    // o quadro e opcional
    let mut files = sample()?;
    files.remove(REFEREES);
    assert!(build(&files)?.1.arbitros.is_empty());
    Ok(())
}

#[test]
fn rejects_incoherent_tactics() -> TestResult {
    let padrao = "regras/padrao.ron";
    let original = String::from_utf8(sample()?.get(padrao).ok_or("sem regras")?.clone())?;
    let recusa = |text: String, esperado: &str| -> TestResult {
        let mut files = sample()?;
        files.insert(padrao.to_owned(), text.into_bytes());
        let error = rejected(&files)?;
        assert!(
            matches!(&error, PackError::InvalidLaws { campo, .. } if campo == esperado),
            "{esperado}: {error}"
        );
        Ok(())
    };
    // so a primeira ocorrencia de cada trecho
    for (old, new, esperado) in [
        (
            "[LE, ZAG, ZAG, ZAG, LD],",
            "[GOL, ZAG, ZAG, ZAG, LD],",
            "tatica.grade",
        ),
        (
            "[LE, ZAG, ZAG, ZAG, LD],",
            "[LE, ZAG, ZAG, ZAG],",
            "tatica.grade",
        ),
        // fora da grade, celula a menos, a mais e repetida
        ("(col: 2, row: 5),", "(col: 2, row: 6),", "tatica.formacoes"),
        ("(col: 2, row: 5),", "", "tatica.formacoes"),
        (
            "(col: 2, row: 5),",
            "(col: 2, row: 5), (col: 3, row: 5),",
            "tatica.formacoes",
        ),
        ("(col: 2, row: 5),", "(col: 4, row: 5),", "tatica.formacoes"),
        ("id: \"4-4-2\"", "id: \"4-3-3\"", "tatica.formacoes"),
        ("\"4-4-2\": 300", "\"9-9-9\": 300", "tatica.encaixes"),
        ("\"4-4-2\": 300", "\"4-4-2\": 2001", "tatica.encaixes"),
        ("\"4-4-2\": 300", "\"4-4-2\": -2001", "tatica.encaixes"),
        ("ataque: 8200", "ataque: 4999", "tatica"),
        ("defesa: 11500", "defesa: 15001", "tatica"),
        (
            "tatica_bps_por_ponto: 500",
            "tatica_bps_por_ponto: 1001",
            "tatica.tatica_bps_por_ponto",
        ),
        (
            "marcacao_bps: 1000",
            "marcacao_bps: 5001",
            "tatica.marcacao_bps",
        ),
        (
            "concentracao_bps: 800",
            "concentracao_bps: 5001",
            "tatica.concentracao_bps",
        ),
        (
            "capitao_bps: 300",
            "capitao_bps: 2001",
            "tatica.capitao_bps",
        ),
        (
            "condicao_rodizio: 70",
            "condicao_rodizio: 101",
            "tatica.condicao_rodizio",
        ),
    ] {
        assert!(original.contains(old), "{old}");
        recusa(original.replacen(old, new, 1), esperado)?;
    }
    let (antes, resto) = original.split_once("formacoes: [").ok_or("sem formacoes")?;
    let (_, depois) = resto.split_once("encaixes:").ok_or("sem encaixes")?;
    recusa(
        format!("{antes}formacoes: [],\n        encaixes:{depois}"),
        "tatica.formacoes",
    )?;
    for tatica in [0, 21] {
        let error = edited(CLUB, |c| c["tecnico"]["tatica"] = json!(tatica))?;
        assert!(
            error.to_string().contains("tatica deve ser 1..=20"),
            "{error}"
        );
    }
    Ok(())
}

#[test]
fn the_coach_tactic_reaches_the_world() -> TestResult {
    let mut files = sample()?;
    let mut club: Value = serde_json::from_slice(files.get(CLUB).ok_or("sem clube")?)?;
    club["tecnico"]["tatica"] = json!(17);
    files.insert(CLUB.to_owned(), serde_json::to_vec(&club)?);
    let (bytes, _) = build(&files)?;
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: 0,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    let world = instantiate_sim_state(&bytes, 0, options)?.world;
    // o primeiro clube em ordem de id textual
    let clube = world.clubes.get(ClubId(0))?;
    assert_eq!(world.tecnicos.get(clube.tecnico)?.tatica, 17);
    // sem o campo no pack, o padrao
    let outro = world.clubes.get(ClubId(1))?;
    assert_eq!(world.tecnicos.get(outro.tecnico)?.tatica, 10);
    Ok(())
}

/// K7: fundacao e titulos anteriores do pack chegam ao historico do mundo;
/// o clube sem eles (e o pack antigo) segue carregando.
#[test]
fn club_history_before_the_save_reaches_the_world() -> TestResult {
    let options = || FixedSaveOptions {
        pack_id: String::new(),
        seed: 0,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    // o pack sem os campos novos
    let (bytes, _) = build(&sample()?)?;
    let world = instantiate_sim_state(&bytes, 0, options())?.world;
    assert!(world.historico.anteriores.is_empty());

    let mut files = sample()?;
    let mut club: Value = serde_json::from_slice(files.get(CLUB).ok_or("sem clube")?)?;
    club["fundacao"] = json!(1908);
    club["titulos"] = json!([
        {"competicao": "liga-valdoria", "temporadas": [1999, 1971]},
        {"competicao": "Taça Antiga", "temporadas": [1950]},
    ]);
    files.insert(CLUB.to_owned(), serde_json::to_vec(&club)?);
    let (bytes, _) = build(&files)?;
    let world = instantiate_sim_state(&bytes, 0, options())?.world;
    let h = world
        .historico
        .anteriores
        .get(&ClubId(0))
        .ok_or("sem historico")?;
    assert_eq!(h.fundacao, Some(1908));
    let anos: Vec<u16> = h.titulos.iter().map(|t| t.temporada).collect();
    assert_eq!(anos, [1950, 1971, 1999]);
    assert_eq!(world.historico.anteriores.len(), 1);
    Ok(())
}

/// `data/mini` mais `regras/curto.ron`, copia de `padrao` que nenhuma
/// competicao aponta.
fn sample_with_second_rules() -> Result<Files, Box<dyn Error>> {
    let mut files = sample()?;
    let padrao = files.get("regras/padrao.ron").ok_or("sem regras")?;
    let text = String::from_utf8(padrao.clone())?;
    let text = text.replace("id: \"padrao\"", "id: \"curto\"");
    files.insert("regras/curto.ron".to_owned(), text.into_bytes());
    Ok(files)
}

#[test]
fn a_friendly_keeps_its_rule_set_in_the_fixture() -> TestResult {
    let mut files = sample_with_second_rules()?;
    let path = "calendario-2027.ron";
    let calendar = String::from_utf8(files.get(path).ok_or("sem calendario")?.clone())?;
    let calendar = calendar.replacen("regras: \"padrao\"", "regras: \"curto\"", 1);
    files.insert(path.to_owned(), calendar.into_bytes());
    let (bytes, _) = build(&files)?;
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: 0,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    let world = instantiate_sim_state(&bytes, 0, options)?.world;
    let regras: Vec<&str> = world
        .partidas
        .iter()
        .map(|(_, f)| f.regras.as_str())
        .collect();
    assert_eq!(regras.first(), Some(&"curto"));
    assert!(regras.iter().skip(1).all(|&r| r == "padrao"), "{regras:?}");
    Ok(())
}

#[test]
fn reputation_rules_out_of_range_are_rejected() -> TestResult {
    for (old, new) in [
        ("idade_minima: 18", "idade_minima: 81"),
        ("soma_atributos: 30", "soma_atributos: 5"),
        ("soma_atributos: 30", "soma_atributos: 121"),
    ] {
        let mut files = sample()?;
        let path = "regras/padrao.ron";
        let text = String::from_utf8(files.get(path).ok_or("sem regras")?.clone())?;
        assert!(text.contains(old), "{old}");
        files.insert(path.to_owned(), text.replace(old, new).into_bytes());
        let error = rejected(&files)?;
        assert!(error.to_string().contains(path), "{new}: {error}");
    }
    Ok(())
}

#[test]
fn laws_out_of_range_are_rejected() -> TestResult {
    // um segundo conjunto: o erro aponta o arquivo que esta fora da faixa
    let laws = "regras/curto.ron";
    let with = |old: &str, new: &str| {
        let mut files = sample_with_second_rules()?;
        let text = String::from_utf8(files.get(laws).ok_or("sem leis")?.clone())?;
        assert!(text.contains(old), "{old}");
        files.insert(laws.to_owned(), text.replace(old, new).into_bytes());
        Ok::<_, Box<dyn Error>>(files)
    };
    for (campo, old, new) in [
        (
            "jogadores_em_campo",
            " jogadores_em_campo: 11",
            " jogadores_em_campo: 12",
        ),
        (
            "min_jogadores_em_campo",
            "min_jogadores_em_campo: 7",
            "min_jogadores_em_campo: 6",
        ),
        (
            "min_jogadores_em_campo",
            "min_jogadores_em_campo: 7",
            "min_jogadores_em_campo: 12",
        ),
        (
            "amarelos_suspensao",
            "amarelos_suspensao: 3",
            "amarelos_suspensao: 0",
        ),
        (
            "substituicoes.trocas_oficiais",
            "trocas_oficiais: 5",
            "trocas_oficiais: 0",
        ),
        (
            "substituicoes.paradas_oficiais",
            "paradas_oficiais: 3",
            "paradas_oficiais: 6",
        ),
        (
            "substituicoes.prorrogacao_paradas_extra",
            "prorrogacao_paradas_extra: 1",
            "prorrogacao_paradas_extra: 2",
        ),
        (
            "substituicoes.trocas_amistoso_selecao_com_acordo",
            "com_acordo: 11",
            "com_acordo: 7",
        ),
        (
            "substituicoes.prorrogacao_trocas_extra",
            "prorrogacao_trocas_extra: 1",
            "prorrogacao_trocas_extra: 6",
        ),
        (
            "substituicoes.trocas_amistoso_selecao",
            " trocas_amistoso_selecao: 8",
            " trocas_amistoso_selecao: 0",
        ),
        ("contagens.reposicao_s", "reposicao_s: 5", "reposicao_s: 0"),
        (
            "desempate.prorrogacao_minutos",
            "prorrogacao_minutos: 15",
            "prorrogacao_minutos: 31",
        ),
        (
            "desempate.penaltis_cobrancas",
            "penaltis_cobrancas: 5",
            "penaltis_cobrancas: 0",
        ),
        (
            "var.erro_claro_bps",
            "erro_claro_bps: 8000",
            "erro_claro_bps: 10001",
        ),
        (
            "var.checagem_silenciosa_s",
            "checagem_silenciosa_s: (min: 0, max: 3)",
            "checagem_silenciosa_s: (min: 4, max: 3)",
        ),
        (
            "var.correcao_factual_s",
            "correcao_factual_s: (min: 20, max: 60)",
            "correcao_factual_s: (min: 20, max: 601)",
        ),
        (
            "var.semiautomatico_s",
            "semiautomatico_s: (min: 10, max: 30)",
            "semiautomatico_s: (min: 31, max: 30)",
        ),
        (
            "var.monitor_s",
            "monitor_s: (min: 60, max: 180)",
            "monitor_s: (min: 181, max: 180)",
        ),
        (
            "var.escanteio_s",
            "escanteio_s: (min: 5, max: 15)",
            "escanteio_s: (min: 5, max: 601)",
        ),
        (
            "contagens.goleiro_maos_s",
            "goleiro_maos_s: 8",
            "goleiro_maos_s: 61",
        ),
        (
            "contagens.saida_troca_s",
            "saida_troca_s: 10",
            "saida_troca_s: 0",
        ),
        (
            "contagens.minutos_fora_atendimento",
            "minutos_fora_atendimento: 1",
            "minutos_fora_atendimento: 11",
        ),
    ] {
        let error = rejected(&with(old, new)?)?;
        assert!(
            matches!(&error, PackError::InvalidLaws { caminho, campo: c, .. }
                if caminho == laws && c == campo),
            "{new}: {error}"
        );
        assert!(error.to_string().contains("fora da faixa"), "{error}");
    }
    let error = rejected(&with(
        "Gol, Penalti, VermelhoDireto, SegundoAmareloErrado, IdentidadeErrada, Escanteio,",
        "",
    )?)?;
    assert!(
        matches!(&error, PackError::InvalidLaws { caminho, campo, .. }
            if caminho == laws && campo == "var.lances_revisaveis"),
        "{error}"
    );
    // todos os conjuntos sao conferidos, nao so o primeiro (`curto`)
    let padrao = "regras/padrao.ron";
    let mut files = sample_with_second_rules()?;
    let text = String::from_utf8(files.get(padrao).ok_or("sem leis")?.clone())?;
    assert!(text.contains("min_jogadores_em_campo: 7"));
    let text = text.replace("min_jogadores_em_campo: 7", "min_jogadores_em_campo: 6");
    files.insert(padrao.to_owned(), text.into_bytes());
    let error = rejected(&files)?;
    assert!(
        matches!(&error, PackError::InvalidLaws { caminho, campo, .. }
            if caminho == padrao && campo == "min_jogadores_em_campo"),
        "{error}"
    );
    // um conjunto sem o campo `leis`
    let mut files = sample_with_second_rules()?;
    files.insert(
        laws.to_owned(),
        br#"(id: "curto", jogadores: (idade_maxima_junior: 20),
            carreira: (confianca_inicial: 60, reputacao_inicial: (idade_minima: 18, idade_maxima: 80, soma_atributos: 30, base: 500, passado: (amador: 200, profissional: 600, internacional: 1200), licenca: (c: 0, b: 300, a: 700, pro: 1200), atributos: (tatica: 60, leitura_de_jogo: 50, motivacao: 40, gestao_de_elenco: 40, desenvolvimento: 30, negociacao: 30))), clubes: (estrangeiros_por_partida: 5))"#
            .to_vec(),
    );
    let error = rejected(&files)?;
    assert!(
        matches!(&error, PackError::Parse { caminho, motivo }
            if caminho == laws && motivo.contains("leis")),
        "{error}"
    );
    Ok(())
}

#[test]
fn competition_var_flags_must_be_coherent() -> TestResult {
    let path = "competicoes/torneio-regional.ron";
    let with = |flags: &str| {
        let mut files = sample()?;
        let text = String::from_utf8(files.get(path).ok_or("sem torneio")?.clone())?;
        let text = text.replace("var_disponivel: false", flags);
        files.insert(path.to_owned(), text.into_bytes());
        Ok::<_, Box<dyn Error>>(files)
    };
    for campo in [
        "var_padrao_ativo",
        "impedimento_semiautomatico",
        "var_revisa_escanteio",
    ] {
        let error = rejected(&with(&format!("var_disponivel: false, {campo}: true"))?)?;
        assert!(
            matches!(&error, PackError::InvalidLaws { caminho, campo: c, .. }
                if caminho == path && c == campo),
            "{error}"
        );
        build(&with(&format!("var_disponivel: true, {campo}: true"))?)?;
    }
    // escanteio fora do protocolo so incomoda a competicao do conjunto que o
    // revisa, mesmo que outro conjunto o liste
    let mut files = sample_with_second_rules()?;
    let laws = "regras/padrao.ron";
    let text = String::from_utf8(files.get(laws).ok_or("sem leis")?.clone())?;
    assert!(text.contains("IdentidadeErrada, Escanteio,"));
    let text = text.replace("IdentidadeErrada, Escanteio,", "IdentidadeErrada,");
    files.insert(laws.to_owned(), text.into_bytes());
    let league = "competicoes/liga-valdoria.ron";
    let error = rejected(&files)?;
    assert!(
        matches!(&error, PackError::InvalidLaws { caminho, campo, .. }
            if caminho == league && campo == "var_revisa_escanteio"),
        "{error}"
    );
    let text = String::from_utf8(files.get(league).ok_or("sem liga")?.clone())?;
    let text = text.replace("var_revisa_escanteio: true", "var_revisa_escanteio: false");
    files.insert(league.to_owned(), text.into_bytes());
    build(&files)?;
    Ok(())
}

#[test]
fn friendlies_are_loaded_in_date_order_and_checked() -> TestResult {
    let with = |entries: &str| -> Result<_, Box<dyn Error>> {
        let mut files = sample()?;
        let text = format!("(amistosos: [{entries}])");
        files.insert("calendario-2027.ron".to_owned(), text.into_bytes());
        Ok(files)
    };
    let game = |data: &str, home: &str, away: &str| {
        format!(
            "(data: \"{data}\", mandante: \"{home}\", visitante: \"{away}\", \
             regras: \"padrao\"),"
        )
    };
    let (a, b, c) = ("atletico-brumavento", "porto-zimbro", "vila-quartzo");
    let two = game("2027-02-01", a, b) + &game("2027-01-01", c, a);
    build(&with(&two)?)?;

    for (entries, expected) in [
        (game("2028-01-01", a, b), "no ano do arquivo"),
        (game("2027-02-30", a, b), "no ano do arquivo"),
        (game("2027-01-01", a, a), "contra si mesmo"),
        (
            game("2027-01-01", a, b) + &game("2027-01-01", c, b),
            "dois jogos",
        ),
        (game("2027-01-01", a, "fantasma"), "fantasma"),
    ] {
        let error = rejected(&with(&entries)?)?.to_string();
        assert!(error.contains(expected), "{expected}: {error}");
    }
    // as Leis do amistoso: obrigatorias e de um conjunto existente
    let ok = game("2027-01-01", a, b);
    let unknown = ok.replace("\"padrao\"", "\"fantasma\"");
    let error = rejected(&with(&unknown)?)?;
    assert!(
        matches!(&error, PackError::UnknownReference { tipo: "regras", id, .. } if id == "fantasma"),
        "{error}"
    );
    let missing = ok.replace(", regras: \"padrao\"", "");
    let error = rejected(&with(&missing)?)?;
    assert!(matches!(error, PackError::Parse { .. }), "{error}");

    let mut files = sample()?;
    files.insert("calendario-27.ron".to_owned(), b"(amistosos: [])".to_vec());
    rejected(&files)?;
    Ok(())
}

#[test]
fn rejects_incoherent_ratings() -> TestResult {
    let base = String::from_utf8(sample()?["regras/padrao.ron"].clone())?;
    for (de, para, campo) in [
        ("passo_forca: 5,", "passo_forca: 0,", "notas.passo_forca"),
        (
            "forca_referencia: 72,",
            "forca_referencia: 0,",
            "notas.forca_referencia",
        ),
        (
            "limiar_condicao_baixa: 40,",
            "limiar_condicao_baixa: 101,",
            "notas.limiar_condicao_baixa",
        ),
        ("gol: 150,", "gol: 0,", "notas.gol"),
        ("nota_minima: 50,", "nota_minima: 25,", "notas"),
        ("nota_maxima: 1000,", "nota_maxima: 1050,", "notas"),
        (
            "moral_nota_baixa_limiar_meias: 8,",
            "moral_nota_baixa_limiar_meias: 16,",
            "notas",
        ),
        (
            "min_jogos_media_temporada: 10,",
            "min_jogos_media_temporada: 0,",
            "notas.min_jogos_media_temporada",
        ),
    ] {
        let mut files = sample()?;
        files.insert(
            "regras/padrao.ron".to_owned(),
            base.replace(de, para).into_bytes(),
        );
        let error = rejected(&files)?;
        assert!(
            matches!(&error, PackError::InvalidLaws { campo: c, .. } if c == campo),
            "{campo}: {error}"
        );
    }
    Ok(())
}

#[test]
fn invalid_league_stages_are_refused_before_any_world_exists() -> TestResult {
    let path = "competicoes/torneio-regional.ron";
    let with = |entrada: u16, datas: &str, desempates: &str| -> Result<Files, Box<dyn Error>> {
        let mut files = sample()?;
        let text = String::from_utf8(files.get(path).ok_or("sem torneio")?.clone())?;
        let fases = format!(
            "var_disponivel: false, fases: [League((entrada: Fixed({entrada}), turnos: Unico, \
             datas: [{datas}], desempates: [{desempates}]))],"
        );
        let text = text.replace("var_disponivel: false,", &fases);
        files.insert(path.to_owned(), text.into_bytes());
        Ok(files)
    };
    // o torneio ficticio tem 4 participantes: 3 rodadas
    let datas = "(mes: 1, dia: 10), (mes: 1, dia: 17), (mes: 1, dia: 24)";
    let ok = "Points, DrawLot";
    build(&with(4, datas, ok)?)?;
    for (files, expected) in [
        (with(4, datas, "")?, "desempates vazia"),
        (with(4, datas, "Points")?, "sorteio"),
        (with(3, datas, ok)?, "sem folga"),
        (
            with(
                6,
                &format!("{datas}, (mes: 2, dia: 1), (mes: 2, dia: 8)"),
                ok,
            )?,
            "participantes",
        ),
        (with(4, "(mes: 1, dia: 10)", ok)?, "uma data por rodada"),
        (
            with(
                4,
                "(mes: 2, dia: 1), (mes: 2, dia: 29), (mes: 3, dia: 1)",
                ok,
            )?,
            "data de rodada invalida",
        ),
    ] {
        let error = rejected(&files)?;
        assert!(
            matches!(&error, PackError::InvalidCompetition { caminho, motivo }
                if caminho == path && motivo.contains(expected)),
            "{expected}: {error}"
        );
        assert!(error.to_string().contains("competitions.invalid_def"));
    }
    Ok(())
}

#[test]
fn league_limits_of_phases_and_clubs_are_enforced() -> TestResult {
    let path = "competicoes/torneio-regional.ron";
    let with = |entrada: u16, fases: usize| -> Result<Files, Box<dyn Error>> {
        let mut files = sample()?;
        let text = String::from_utf8(files.get(path).ok_or("sem torneio")?.clone())?;
        let fase = format!(
            "League((entrada: Fixed({entrada}), turnos: Unico, \
             datas: [(mes: 1, dia: 10), (mes: 1, dia: 17), (mes: 1, dia: 24)], \
             desempates: [Points, DrawLot])),"
        );
        let text = text.replace(
            "var_disponivel: false,",
            &format!("var_disponivel: false, fases: [{}],", fase.repeat(fases)),
        );
        files.insert(path.to_owned(), text.into_bytes());
        Ok(files)
    };
    build(&with(4, 16)?)?;
    for (files, expected) in [
        (with(4, 17)?, "no maximo 16 fases"),
        (with(257, 1)?, "2 a 256 clubes"),
    ] {
        let error = rejected(&files)?;
        assert!(
            matches!(&error, PackError::InvalidCompetition { caminho, motivo }
                if caminho == path && motivo.contains(expected)),
            "{expected}: {error}"
        );
    }
    Ok(())
}

#[test]
fn optional_png_assets_are_validated_and_exposed() -> TestResult {
    let png = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR".to_vec();
    let mut files = sample()?;
    files.insert(
        "assets/escudos/atletico-brumavento.png".to_owned(),
        png.clone(),
    );
    files.insert(
        "assets/escudos-mini/atletico-brumavento.png".to_owned(),
        png.clone(),
    );
    files.insert(
        "assets/camisas/atletico-brumavento-1.png".to_owned(),
        png.clone(),
    );
    files.insert("assets/escudos/valdoria.png".to_owned(), png.clone());

    let (bytes, pack) = build(&files)?;
    let reloaded = load_bytes(&bytes)?;
    assert_eq!(pack, reloaded);
    assert_eq!(reloaded.escudo("atletico-brumavento"), Some(png.as_slice()));
    assert_eq!(
        reloaded.escudo_mini("atletico-brumavento"),
        Some(png.as_slice())
    );
    assert_eq!(
        reloaded.camisa("atletico-brumavento", 1),
        Some(png.as_slice())
    );
    assert_eq!(reloaded.camisa("atletico-brumavento", 2), None);
    assert_eq!(reloaded.escudo("valdoria"), Some(png.as_slice()));

    // PNG invalido e rejeitado
    let mut bad_png = sample()?;
    bad_png.insert(
        "assets/escudos/atletico-brumavento.png".to_owned(),
        b"not a png".to_vec(),
    );
    assert!(matches!(
        rejected(&bad_png)?,
        PackError::InvalidRecord { .. }
    ));

    // Referencia a clube/selecao inexistente e rejeitada
    let mut unknown_ref = sample()?;
    unknown_ref.insert(
        "assets/escudos/clube-inexistente.png".to_owned(),
        png.clone(),
    );
    assert!(matches!(
        rejected(&unknown_ref)?,
        PackError::UnknownReference { .. }
    ));

    // Camisa com numero fora de 1..=3 e rejeitada
    let mut bad_kit = sample()?;
    bad_kit.insert(
        "assets/camisas/atletico-brumavento-4.png".to_owned(),
        png.clone(),
    );
    assert!(matches!(rejected(&bad_kit)?, PackError::InvalidPath { .. }));

    // Frente BF: a taca e da competicao; sem ela, `None` (o jogo usa o padrao)
    let comp = files
        .keys()
        .find_map(|k| k.strip_prefix("competicoes/")?.strip_suffix(".ron"))
        .ok_or("pack sem competicao")?
        .to_owned();
    let mut com_taca = sample()?;
    com_taca.insert(format!("assets/trofeus/{comp}.png"), png.clone());
    let (_, pack) = build(&com_taca)?;
    assert_eq!(pack.trofeu(&comp), Some(png.as_slice()));
    assert_eq!(reloaded.trofeu(&comp), None);
    let mut taca_orfa = sample()?;
    taca_orfa.insert("assets/trofeus/atletico-brumavento.png".to_owned(), png);
    assert!(matches!(
        rejected(&taca_orfa)?,
        PackError::UnknownReference { .. }
    ));
    Ok(())
}

#[test]
fn validate_refuses_dependency_cycles_and_orphan_slots() -> TestResult {
    let datas = "(mes: 5, dia: 1), (mes: 5, dia: 2), (mes: 5, dia: 3)";
    let depois = "(mes: 6, dia: 1)";
    let primeira = format!(
        "League((entrada: Fixed(4), turnos: Unico, datas: [{datas}], \
         desempates: [Points, DrawLot])),"
    );
    // o torneio de 4 clubes seguido de uma final alimentada por `entrada`
    let with =
        |entrada: &str, datas_final: &str, calendario: &str| -> Result<Files, Box<dyn Error>> {
            let path = "competicoes/torneio-regional.ron";
            let mut files = sample()?;
            let text = String::from_utf8(files.get(path).ok_or("sem torneio")?.clone())?;
            let fases = format!(
                "var_disponivel: false, fases: [{primeira} Final((entrada: {entrada}, \
             jogos: Single, mando: BetterSeed, sorteio: Seeded, datas: [{datas_final}]))],"
            );
            files.insert(
                path.to_owned(),
                text.replace("var_disponivel: false,", &fases).into_bytes(),
            );
            files.insert(
                "calendario.ron".to_owned(),
                format!(
                    r#"(competicoes: [{calendario}], ranking_cbf: ["ferrolandia", "monte-farol"])"#
                )
                .into_bytes(),
            );
            Ok(files)
        };
    let origem = |comp: &str, fase: u8, de: u16, ate: u16| {
        format!(
            r#"FromOutcome(comp_id: "{comp}", stage_idx: {fase}, from_rank: {de}, to_rank: {ate})"#
        )
    };
    let torneio = r#""torneio-regional""#;
    let boa = origem("torneio-regional", 0, 1, 2);
    build(&with(&boa, depois, torneio)?)?;
    build(&with(
        "CbfRanking(from_rank: 1, count: 2, exclude_comp: None)",
        depois,
        torneio,
    )?)?;

    // a final alimentada por ela mesma
    let error = rejected(&with(
        &origem("torneio-regional", 1, 1, 2),
        depois,
        torneio,
    )?)?;
    assert!(
        matches!(&error, PackError::CycleDetected { competicao, fase: 1, vaga, ciclo, .. }
            if competicao == "torneio-regional" && vaga.contains("stage_idx: 1")
                && ciclo == "torneio-regional:1 -> torneio-regional:1"),
        "{error}"
    );
    assert!(error.to_string().contains("competitions.cycle_detected"));
    // excluir a propria competicao do ranking tambem e ciclo
    let error = rejected(&with(
        r#"CbfRanking(from_rank: 1, count: 2, exclude_comp: Some("torneio-regional"))"#,
        depois,
        torneio,
    )?)?;
    assert!(matches!(error, PackError::CycleDetected { .. }), "{error}");

    for (entrada, datas_final, esperado) in [
        (origem("fantasma", 0, 1, 2), depois, "inexistente"),
        (
            origem("torneio-regional", 7, 1, 2),
            depois,
            "fase de origem",
        ),
        (origem("torneio-regional", 0, 4, 5), depois, "posicoes fora"),
        (origem("torneio-regional", 0, 0, 1), depois, "posicoes fora"),
        (
            format!("Combined([{boa}, {boa}])"),
            depois,
            "posicoes repetidas",
        ),
        (
            format!("Combined([Combined([{boa}])])"),
            depois,
            "nao se aninha",
        ),
        ("Combined([])".to_owned(), depois, "sem fontes"),
        (
            r#"StateQualifiers(state: "ZZ", slots: 2)"#.to_owned(),
            depois,
            "nenhum campeonato estadual",
        ),
        (
            "CbfRanking(from_rank: 2, count: 2, exclude_comp: None)".to_owned(),
            depois,
            "ranking_cbf",
        ),
        (
            r#"CbfRanking(from_rank: 1, count: 2, exclude_comp: Some("fantasma"))"#.to_owned(),
            depois,
            "inexistente",
        ),
        // a final no dia da ultima rodada da origem nunca abriria
        (boa.clone(), "(mes: 5, dia: 3)", "termina depois"),
    ] {
        let error = rejected(&with(&entrada, datas_final, torneio)?)?;
        assert!(
            matches!(&error, PackError::UnresolvedSlot { competicao, fase: 1, motivo, .. }
                if competicao == "torneio-regional" && motivo.contains(esperado)),
            "{esperado}: {error}"
        );
        assert!(error.to_string().contains("competitions.unresolved_slot"));
    }

    // a soma das vagas e exata
    let error = rejected(&with(
        &origem("torneio-regional", 0, 1, 3),
        depois,
        torneio,
    )?)?;
    assert!(matches!(error, PackError::InvalidBracket { .. }), "{error}");
    // origem fora do calendario de quem e disputada
    let mut files = with(&origem("liga-valdoria", 0, 1, 2), depois, torneio)?;
    let path = "competicoes/liga-valdoria.ron";
    let text = String::from_utf8(files.get(path).ok_or("sem liga")?.clone())?;
    let fase = format!(
        "var_revisa_escanteio: true, fases: [{}],",
        primeira.replace("Fixed(4)", "Fixed(8)").replace(
            datas,
            &(1..=7)
                .map(|d| format!("(mes: 4, dia: {d})"))
                .collect::<Vec<_>>()
                .join(", ")
        )
    );
    files.insert(
        path.to_owned(),
        text.replace("var_revisa_escanteio: true,", &fase)
            .into_bytes(),
    );
    let error = rejected(&files)?;
    assert!(error.to_string().contains("fora do calendario"), "{error}");
    // ciclo entre duas competicoes
    files.insert(
        "calendario.ron".to_owned(),
        br#"(competicoes: ["liga-valdoria", "torneio-regional"])"#.to_vec(),
    );
    let text = String::from_utf8(files.get(path).ok_or("sem liga")?.clone())?;
    files.insert(
        path.to_owned(),
        text.replace("Fixed(8)", &origem("torneio-regional", 1, 1, 2))
            .into_bytes(),
    );
    let torneio_path = "competicoes/torneio-regional.ron";
    let text = String::from_utf8(files.get(torneio_path).ok_or("sem torneio")?.clone())?;
    files.insert(
        torneio_path.to_owned(),
        text.replace("Fixed(4)", &origem("liga-valdoria", 0, 1, 2))
            .into_bytes(),
    );
    let error = rejected(&files)?;
    assert!(
        matches!(&error, PackError::CycleDetected { ciclo, .. }
            if ciclo.contains("liga-valdoria:0") && ciclo.contains("torneio-regional:")),
        "{error}"
    );
    Ok(())
}

#[test]
fn validate_checks_group_stages() -> TestResult {
    let path = "competicoes/torneio-regional.ron";
    let with =
        |grupos: u16, extra: &str, liga: &str, estados: &[&str]| -> Result<Files, Box<dyn Error>> {
            let mut files = sample()?;
            let text = String::from_utf8(files.get(path).ok_or("sem torneio")?.clone())?;
            let fases = format!(
                "var_disponivel: false, fases: [Groups((grupos: {grupos}, {extra} \
             liga: (entrada: Fixed(4), turnos: Unico, datas: [(mes: 1, dia: 10)], \
             desempates: [Points, DrawLot], {liga})))],"
            );
            files.insert(
                path.to_owned(),
                text.replace("var_disponivel: false,", &fases).into_bytes(),
            );
            for (clube, uf) in [
                "atletico-brumavento",
                "cacimba-dourada",
                "ferrolandia",
                "jatoba-rubro",
            ]
            .iter()
            .zip(estados)
            {
                let path = format!("clubes/{clube}.json");
                let json = String::from_utf8(files.get(&path).ok_or("sem clube")?.clone())?;
                let json = json.replacen('{', &format!(r#"{{"estado":"{uf}","#), 1);
                files.insert(path, json.into_bytes());
            }
            Ok(files)
        };
    let teto = "restricao: (max_per_state: Some(1), regional: true),";
    let metade = ["MG", "MG", "SP", "SP"];
    build(&with(2, teto, "", &metade)?)?;
    for (files, esperado) in [
        (with(3, "", "", &[])?, "grupos iguais"),
        (with(2, teto, "", &[])?, "sem estado"),
        (
            with(2, teto, "", &["MG", "MG", "MG", "SP"])?,
            "demais de uma UF",
        ),
        (
            with(1, "pareamento: CrossGroup,", "", &[])?,
            "numero par de grupos",
        ),
        (
            with(
                2,
                "",
                "zonas: [(from_pos: 1, to_pos: 3, label: \"Z\", kind: Neutral)],",
                &[],
            )?,
            "zona fora",
        ),
    ] {
        let error = rejected(&files)?;
        assert!(
            matches!(&error, PackError::InvalidCompetition { caminho, motivo }
                if caminho == path && motivo.contains(esperado)),
            "{esperado}: {error}"
        );
    }
    let error = rejected(&with(2, "", "zera_pontos: false,", &[])?)?;
    assert!(
        matches!(&error, PackError::UnresolvedSlot { motivo, .. }
            if motivo.contains("so se herdam")),
        "{error}"
    );
    Ok(())
}

#[test]
fn validate_refuses_each_bad_origin() -> TestResult {
    // tres competicoes de 4 clubes: `fases` de cada uma e o resto da definicao
    let with = |defs: [(&str, String); 3], ranking: &str| -> Result<Files, Box<dyn Error>> {
        let mut files = sample()?;
        for (id, (extra, fases)) in ["x", "y", "z"].iter().zip(defs) {
            let texto = format!(
                r#"(id: "{id}", nome: "{id}", regras: "padrao", participantes: [
                "atletico-brumavento", "cacimba-dourada", "ferrolandia", "jatoba-rubro"],
                {extra} fases: [{fases}])"#
            );
            let texto = if texto.contains("valid_from") {
                texto
            } else {
                texto.replace("fases:", "valid_from: 2027, valid_until: None, fases:")
            };
            files.insert(format!("competicoes/{id}.ron"), texto.into_bytes());
        }
        files.insert(
            "calendario.ron".to_owned(),
            format!(r#"(competicoes: ["x", "y", "z"], ranking_cbf: [{ranking}])"#).into_bytes(),
        );
        Ok(files)
    };
    let liga = |entrada: &str, mes: u8, extra: &str| {
        format!(
            "League((entrada: {entrada}, turnos: Unico, datas: [(mes: {mes}, dia: 1), \
             (mes: {mes}, dia: 2), (mes: {mes}, dia: 3)], desempates: [Points, DrawLot], {extra})),"
        )
    };
    let fixa = |mes| ("", liga("Fixed(4)", mes, ""));
    let de = |comp: &str| {
        format!(r#"FromOutcome(comp_id: "{comp}", stage_idx: 0, from_rank: 1, to_rank: 4)"#)
    };
    let ranking = r#""ferrolandia", "monte-farol", "porto-zimbro", "vila-quartzo""#;
    let excluindo =
        |comp: &str| format!(r#"CbfRanking(from_rank: 1, count: 4, exclude_comp: Some("{comp}"))"#);
    let estadual = |slots: u16| format!(r#"StateQualifiers(state: "MG", slots: {slots})"#);
    let mg = |mes| (r#"estado: Some("MG"),"#, liga("Fixed(4)", mes, ""));
    // o controle
    build(&with(
        [("", liga(&de("y"), 6, "")), fixa(2), fixa(3)],
        ranking,
    )?)?;

    let knockout = "Knockout((entrada: Fixed(4), jogos: Single, mando: Draw, sorteio: Open, \
                    datas: [(mes: 1, dia: 1), (mes: 1, dia: 2)])),";
    let herda = "zera_pontos: false,";
    for (defs, esperado) in [
        (
            [
                ("", liga(&de("y"), 6, "")),
                (
                    "valid_from: 2027, valid_until: Some(2027),",
                    liga("Fixed(4)", 2, ""),
                ),
                fixa(3),
            ],
            "nao vale em todas",
        ),
        (
            [("", liga("Fixed(0)", 6, "")), fixa(2), fixa(3)],
            "no maximo uma fonte Fixed",
        ),
        (
            [
                ("", liga("Combined([Fixed(4), Fixed(4)])", 6, "")),
                fixa(2),
                fixa(3),
            ],
            "no maximo uma fonte Fixed",
        ),
        (
            [("", liga(&estadual(4), 6, "")), mg(2), mg(3)],
            "mais de um campeonato estadual",
        ),
        (
            [("", liga(&estadual(5), 6, "")), mg(2), fixa(3)],
            "nao tem clubes para as vagas",
        ),
        (
            [("", liga(&de("y"), 6, herda)), fixa(2), fixa(3)],
            "so se herdam",
        ),
        (
            [
                ("", format!("{knockout}{}", liga(&de("x"), 6, herda))),
                fixa(2),
                fixa(3),
            ],
            "so se herdam",
        ),
        // `y` excluida recebe clubes de `z`, que termina depois de `x` abrir
        (
            [
                ("", liga(&excluindo("y"), 6, "")),
                ("", liga(&de("z"), 9, "")),
                fixa(7),
            ],
            "termina depois",
        ),
        (
            [
                ("", liga(&excluindo("y"), 6, "")),
                ("", liga(&excluindo("z"), 5, "")),
                fixa(2),
            ],
            "exclusao encadeada",
        ),
    ] {
        let error = rejected(&with(defs, ranking)?)?;
        assert!(
            matches!(&error, PackError::UnresolvedSlot { competicao, motivo, .. }
                if competicao == "x" && motivo.contains(esperado)),
            "{esperado}: {error}"
        );
    }

    let error = rejected(&with([fixa(1), fixa(2), fixa(3)], r#""fantasma""#)?)?;
    assert!(
        matches!(&error, PackError::UnknownReference { id, .. } if id == "fantasma"),
        "{error}"
    );
    let repetido = r#""ferrolandia", "ferrolandia""#;
    let error = rejected(&with([fixa(1), fixa(2), fixa(3)], repetido)?)?;
    assert!(
        matches!(&error, PackError::DuplicateId { id, .. } if id == "ferrolandia"),
        "{error}"
    );
    Ok(())
}

#[test]
fn validate_rejects_a_calendar_without_enough_dates() -> TestResult {
    let path = "competicoes/torneio-regional.ron";
    // uma liga de 4 clubes (3 rodadas) sem datas, na janela que termina em `fim`
    let with = |extra: &str, fim: u8, calendario: &str| -> Result<Files, Box<dyn Error>> {
        let mut files = sample()?;
        let text = String::from_utf8(files.get(path).ok_or("sem torneio")?.clone())?;
        let campos = format!(
            "var_disponivel: false, {extra} window: Some((start: (mes: 3, dia: 1),
             end: (mes: 3, dia: {fim}))), fases: [League((entrada: Fixed(4), turnos: Unico,
             desempates: [Points, DrawLot]))],"
        );
        files.insert(
            path.to_owned(),
            text.replace("var_disponivel: false,", &campos).into_bytes(),
        );
        files.insert(
            "calendario.ron".to_owned(),
            format!(r#"(competicoes: ["torneio-regional"], {calendario})"#).into_bytes(),
        );
        Ok(files)
    };
    build(&with("", 7, "")?)?;

    // 1 e 4/3 cabem; a terceira rodada nao
    let error = rejected(&with("", 6, "")?)?;
    assert!(
        matches!(
            &error,
            PackError::Core(CoreError::Calendar(CalendarError::NoAvailableSlot {
                competition, stage: 0, round: 3, ..
            })) if competition == "torneio-regional"
        ),
        "{error}"
    );
    assert!(error.to_string().contains("calendar.no_available_slot"));

    // falta data em toda temporada (2027 em diante): o erro e o da primeira,
    // com 1 ou N threads no `check_capacity`
    let files = with("", 6, "")?;
    let em = |threads| -> Result<String, Box<dyn Error>> {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()?;
        let erro = pool.install(|| rejected(&files).map_err(|e| e.to_string()))?;
        Ok(erro.to_string())
    };
    let serial = em(1)?;
    assert!(serial.contains("temporada 2027"), "{serial}");
    assert_eq!(serial, em(8)?);

    // a parada de Copa so pesa em quem tem a flag
    let copa = "world_cup_windows: [(year: 2030, start: (mes: 3, dia: 1),
        end: (mes: 3, dia: 31))]";
    build(&with("", 7, copa)?)?;
    let error = rejected(&with("world_cup_pause: true,", 7, copa)?)?;
    assert!(error.to_string().contains("temporada 2030"), "{error}");

    let conmebol = r#"conmebol: ["ferrolandia"]"#;
    let error = rejected(&with("exclude_continental: true,", 7, conmebol)?)?;
    assert!(
        matches!(&error, PackError::InvalidCompetition { motivo, .. } if motivo.contains("conmebol")),
        "{error}"
    );
    let error = rejected(&with("", 7, r#"conmebol: ["nenhum"]"#)?)?;
    assert!(
        matches!(error, PackError::UnknownReference { .. }),
        "{error}"
    );

    // sem datas e sem janela
    let mut files = with("", 7, "")?;
    let text = String::from_utf8(files.get(path).ok_or("sem torneio")?.clone())?;
    let inicio = text.find("window:").ok_or("sem window")?;
    let fim = text.find("fases:").ok_or("sem fases")?;
    let sem = format!("{}{}", &text[..inicio], &text[fim..]);
    files.insert(path.to_owned(), sem.into_bytes());
    let error = rejected(&files)?;
    assert!(error.to_string().contains("sem window"), "{error}");
    Ok(())
}

#[test]
fn validate_rejects_a_stage_date_on_a_friendly_day() -> TestResult {
    let path = "competicoes/torneio-regional.ron";
    // 16/01/2027 e dia de amistoso dos quatro clubes
    let with = |dia: u8| -> Result<Files, Box<dyn Error>> {
        let mut files = sample()?;
        let text = String::from_utf8(files.get(path).ok_or("sem torneio")?.clone())?;
        let campos = format!(
            "var_disponivel: false, fases: [Knockout((entrada: Fixed(4), jogos: Single,
             mando: Draw, sorteio: Open, datas: [(mes: 1, dia: {dia}), (mes: 2, dia: 1)]))],"
        );
        files.insert(
            path.to_owned(),
            text.replace("var_disponivel: false,", &campos).into_bytes(),
        );
        files.insert(
            "calendario.ron".to_owned(),
            br#"(competicoes: ["torneio-regional"])"#.to_vec(),
        );
        Ok(files)
    };
    build(&with(17)?)?;
    let error = rejected(&with(16)?)?;
    assert!(
        matches!(
            &error,
            PackError::Core(CoreError::Calendar(CalendarError::NoAvailableSlot {
                season: 2027, competition, stage: 0, round: 1,
            })) if competition == "torneio-regional"
        ),
        "{error}"
    );
    Ok(())
}

#[test]
fn validate_rejects_bad_calendar_fields() -> TestResult {
    let path = "competicoes/torneio-regional.ron";
    let with = |window: &str, calendario: &str| -> Result<Files, Box<dyn Error>> {
        let mut files = sample()?;
        let text = String::from_utf8(files.get(path).ok_or("sem torneio")?.clone())?;
        let campos = format!("var_disponivel: false, window: Some(({window})),");
        files.insert(
            path.to_owned(),
            text.replace("var_disponivel: false,", &campos).into_bytes(),
        );
        files.insert(
            "calendario.ron".to_owned(),
            format!("(competicoes: [], {calendario})").into_bytes(),
        );
        Ok(files)
    };
    let boa = "start: (mes: 3, dia: 1), end: (mes: 3, dia: 31)";
    build(&with(boa, "")?)?;
    for ruim in [
        "start: (mes: 2, dia: 30), end: (mes: 3, dia: 31)",
        "start: (mes: 3, dia: 1), end: (mes: 4, dia: 31)",
        "start: (mes: 3, dia: 31), end: (mes: 3, dia: 1)",
        "start: (mes: 3, dia: 1), end: (mes: 3, dia: 31), min_gap_days: 0",
    ] {
        let error = rejected(&with(ruim, "")?)?;
        assert!(
            matches!(&error, PackError::InvalidCompetition { motivo, .. }
                if motivo.contains("window")),
            "{ruim}: {error}"
        );
    }
    let copa = |inicio: &str, fim: &str| {
        format!("world_cup_windows: [(year: 2030, start: {inicio}, end: {fim})]")
    };
    let (junho, julho) = ("(mes: 6, dia: 8)", "(mes: 7, dia: 21)");
    for (campo, calendario) in [
        (
            "continental_reserve",
            "continental_reserve: [(mes: 2, dia: 30)]".to_owned(),
        ),
        ("world_cup_windows", copa("(mes: 6, dia: 31)", julho)),
        ("world_cup_windows", copa(junho, "(mes: 13, dia: 1)")),
        ("world_cup_windows", copa(julho, junho)),
    ] {
        let error = rejected(&with(boa, &calendario)?)?;
        assert!(
            matches!(&error, PackError::InvalidRecord { motivo, .. } if motivo.contains(campo)),
            "{calendario}: {error}"
        );
    }
    let error = rejected(&with(boa, r#"conmebol: ["ferrolandia", "ferrolandia"]"#)?)?;
    assert!(
        matches!(&error, PackError::DuplicateId { id, .. } if id == "ferrolandia"),
        "{error}"
    );
    Ok(())
}

#[test]
fn validate_refuses_bad_rollover_data() -> TestResult {
    // `x` e `y` com os campos extras; `continental` completa o calendario
    let with = |x: &str, y: &str, continental: &str| -> Result<Files, Box<dyn Error>> {
        let mut files = sample()?;
        for (id, extra) in [("x", x), ("y", y)] {
            let texto = format!(
                r#"(id: "{id}", nome: "{id}", regras: "padrao", participantes: [
                "atletico-brumavento", "cacimba-dourada"], {extra}
                fases: [League((entrada: Fixed(2), turnos: Unico,
                    datas: [(mes: 3, dia: {})], desempates: [Points, DrawLot]))])"#,
                if id == "x" { 1 } else { 2 }
            );
            files.insert(format!("competicoes/{id}.ron"), texto.into_bytes());
        }
        files.insert(
            "calendario.ron".to_owned(),
            format!(r#"(competicoes: ["x", "y"], {continental})"#).into_bytes(),
        );
        Ok(files)
    };
    let livre = "valid_from: 2027, valid_until: None,";
    let renova = |fonte: &str| format!("{livre} renovacao: Some({fonte}),");
    let de = |ate: u16| {
        format!(r#"FromOutcome(comp_id: "y", stage_idx: 0, from_rank: 1, to_rank: {ate})"#)
    };
    let continental = r#"continental: Some((liga: "x", libertadores_grupos: 1))"#;
    build(&with(&renova(&de(2)), livre, continental)?)?;
    let ranking =
        |exclui: &str| format!(r#"CbfRanking(from_rank: 1, count: 2, exclude_comp: {exclui})"#);
    let coberto = r#"ranking_cbf: ["ferrolandia", "monte-farol"]"#;
    build(&with(&renova(&ranking(r#"Some("y")"#)), livre, coberto)?)?;
    let mg = format!(r#"{livre} estado: Some("MG"),"#);
    let estadual = |slots: u16| format!(r#"StateQualifiers(state: "MG", slots: {slots})"#);
    build(&with(&renova(&estadual(2)), &mg, "")?)?;
    // a liga de 2 com um rebaixado so tem um clube para as vagas
    let rebaixa = |vagas: u16| -> Result<Files, Box<dyn Error>> {
        let regra = format!(r#"continental: Some((liga: "x", libertadores_grupos: {vagas}))"#);
        let mut files = with(livre, livre, &regra)?;
        let caminho = "competicoes/x.ron";
        let texto = String::from_utf8(files.get(caminho).ok_or("sem x")?.clone())?.replace(
            "desempates:",
            r#"zonas: [(from_pos: 2, to_pos: 2, label: "Z", kind: Relegation)], desempates:"#,
        );
        files.insert(caminho.to_owned(), texto.into_bytes());
        Ok(files)
    };
    build(&rebaixa(1)?)?;
    let error = rejected(&rebaixa(2)?)?;
    assert!(
        error.to_string().contains("clubes para as vagas"),
        "{error}"
    );
    // `y` (de 02/03) agendada: a virada cobre as datas e o fim da janela
    let virada = "virada: Some((mes: 12, dia: 15))";
    build(&with(livre, livre, virada)?)?;
    let janela = |dia: u8| {
        format!("{livre} window: Some((start: (mes: 1, dia: 1), end: (mes: 12, dia: {dia}))),")
    };
    build(&with(&janela(15), livre, virada)?)?;
    let error = rejected(&with(&janela(16), livre, virada)?)?;
    assert!(error.to_string().contains("depois da virada"), "{error}");
    let mut tarde = with(livre, livre, virada)?;
    let caminho = "competicoes/y.ron";
    let texto = String::from_utf8(tarde.get(caminho).ok_or("sem y")?.clone())?
        .replace("(mes: 3, dia: 2)", "(mes: 12, dia: 16)");
    tarde.insert(caminho.to_owned(), texto.into_bytes());
    let error = rejected(&tarde)?;
    assert!(error.to_string().contains("depois da virada"), "{error}");

    let ate_2027 = r#"serie: Some("s"), valid_from: 2027, valid_until: Some(2027),"#;
    let de_2027 = r#"serie: Some("s"), valid_from: 2027, valid_until: None,"#;
    for (x, y, extra, esperado) in [
        (ate_2027.to_owned(), de_2027, "", "vigencias sobrepostas"),
        (renova(&de(3)), livre, "", "posicoes de origem"),
        (renova(&de(1)), livre, "", "diferem da entrada Fixed"),
        (renova("Fixed(2)"), livre, "", "nao aceita Fixed"),
        (
            format!("{livre} exclude_continental: true,"),
            livre,
            continental,
            "exige renovacao",
        ),
        (
            livre.to_owned(),
            livre,
            r#"continental: Some((liga: "x", libertadores_grupos: 3))"#,
            "clubes para as vagas",
        ),
        (
            livre.to_owned(),
            livre,
            r#"continental: Some((liga: "x", libertadores_grupos: 1,
                copas: [(comp_id: "z", grupos: 1)]))"#,
            "copa inexistente",
        ),
        (
            format!(r#"{livre} serie: Some("y"),"#),
            r#"serie: Some("t"), valid_from: 2027, valid_until: None,"#,
            "",
            "de outra serie",
        ),
        (renova("Combined([])"), livre, "", "entrada sem fontes"),
        (renova(&estadual(2)), livre, "", "campeonato estadual"),
        (renova(&estadual(0)), &mg, "", "campeonato estadual"),
        (renova(&ranking("None")), livre, "", "nao cobre as vagas"),
        (
            renova(&ranking(r#"Some("z")"#)),
            livre,
            coberto,
            "origem inexistente",
        ),
        (
            renova(&format!("Combined([Combined([{}])])", de(2))),
            livre,
            "",
            "Combined nao se aninha",
        ),
        (
            renova(r#"FromOutcome(comp_id: "y", stage_idx: 0, from_rank: 0, to_rank: 1)"#),
            livre,
            "",
            "posicoes de origem",
        ),
        (
            renova(r#"FromOutcome(comp_id: "y", stage_idx: 0, from_rank: 2, to_rank: 1)"#),
            livre,
            "",
            "posicoes de origem",
        ),
        (
            livre.to_owned(),
            livre,
            r#"continental: Some((liga: "x", libertadores_grupos: 1,
                copas: [(comp_id: "y", grupos: 0)]))"#,
            "sem vagas",
        ),
    ] {
        let error = rejected(&with(&x, y, extra)?)?;
        assert!(error.to_string().contains(esperado), "{esperado}: {error}");
    }
    // `x` recebendo os participantes por fatia
    let fatiada = |extra: &str, calendario: &str| -> Result<PackError, Box<dyn Error>> {
        let mut files = with(extra, livre, calendario)?;
        let caminho = "competicoes/x.ron";
        let texto = String::from_utf8(files.get(caminho).ok_or("sem x")?.clone())?.replace(
            "entrada: Fixed(2)",
            "entrada: Participants(from_pos: 1, to_pos: 2)",
        );
        files.insert(caminho.to_owned(), texto.into_bytes());
        rejected(&files)
    };
    // a renovacao traz menos clubes do que a fatia pede
    let error = fatiada(&renova(&de(1)), "")?;
    assert!(
        error
            .to_string()
            .contains("diferem da entrada Fixed ou Participants"),
        "{error}"
    );
    let error = fatiada(&format!("{livre} exclude_continental: true,"), continental)?;
    assert!(error.to_string().contains("exige renovacao"), "{error}");

    let mut files = with(&renova(&ranking(r#"Some("y")"#)), livre, coberto)?;
    let caminho = "competicoes/y.ron";
    let texto = String::from_utf8(files.get(caminho).ok_or("sem y")?.clone())?.replace(
        "entrada: Fixed(2)",
        &format!("entrada: {}", ranking(r#"Some("x")"#)),
    );
    files.insert(caminho.to_owned(), texto.into_bytes());
    let error = rejected(&files)?;
    assert!(
        matches!(&error, PackError::UnresolvedSlot { vaga, motivo, .. }
            if vaga.starts_with("renovacao") && motivo.contains("encadeada")),
        "{error}"
    );
    Ok(())
}

#[test]
fn ranking_rules_are_validated() -> TestResult {
    let rules = "regras/padrao.ron";
    let setup = r#"cbf: Some((regras: "padrao", copa: "torneio-regional",
        ligas: {1: (comp_id: "liga-valdoria")}, pontos: {"ferrolandia": [10, 5]}))"#;
    // o calendario com o `cbf` e o primeiro `de` trocado por `para` nas regras
    let with = |cbf: &str, de: &str, para: &str| -> Result<Files, Box<dyn Error>> {
        let mut files = sample()?;
        for (comp, extra, clubes, dias) in [
            ("liga-valdoria", "", 8, 1..=7),
            (
                "torneio-regional",
                r#"serie: Some("regional"),"#,
                4,
                11..=13,
            ),
        ] {
            let datas: String = dias.map(|d| format!("(mes: 5, dia: {d}),")).collect();
            let fases = format!(
                "{extra} fases: [League((entrada: Fixed({clubes}), turnos: Unico, \
                 datas: [{datas}], desempates: [Points, DrawLot]))],"
            );
            let path = format!("competicoes/{comp}.ron");
            let text = String::from_utf8(files.get(&path).ok_or("sem comp")?.clone())?;
            let text = text.replacen("valid_from", &format!("{fases} valid_from"), 1);
            files.insert(path, text.into_bytes());
        }
        let text = String::from_utf8(files.get(rules).ok_or("sem regras")?.clone())?;
        assert!(text.contains(de), "{de}");
        files.insert(rules.to_owned(), text.replacen(de, para, 1).into_bytes());
        files.insert(
            "calendario.ron".to_owned(),
            format!(
                r#"(competicoes: ["liga-valdoria", "torneio-regional"],
                    virada: Some((mes: 12, dia: 31)),
                    ranking_cbf: ["ferrolandia"], {cbf})"#
            )
            .into_bytes(),
        );
        Ok(files)
    };
    let pesos = "window_weights: [5, 4, 3, 2, 1]";
    build(&with(setup, pesos, pesos)?)?;

    let recusa = |files: Files, esperado: &str| -> TestResult {
        let error = rejected(&files)?;
        assert!(
            matches!(&error, PackError::InvalidRankingRules { motivo, .. }
                if motivo.contains(esperado)),
            "{esperado}: {error}"
        );
        assert!(error.to_string().contains("pack.invalid_ranking_rules"));
        Ok(())
    };
    for (de, para, esperado) in [
        (pesos, "window_weights: []", "pesos"),
        (pesos, "window_weights: [5, 0]", "pesos"),
        (pesos, "window_weights: [5]", "fora da janela"),
        ("1: [800,", "1: [], 9: [800,", "por divisao"),
        ("1: [800,", "9: [800,", "divisao sem tabela"),
    ] {
        recusa(with(setup, de, para)?, esperado)?;
    }
    let mut files = with(setup, pesos, pesos)?;
    let text = String::from_utf8(files[rules].clone())?;
    let (antes, resto) = text.split_once("cup_stage_points: {").ok_or("sem copa")?;
    let (_, depois) = resto.split_once('}').ok_or("sem fim")?;
    let text = format!("{antes}cup_stage_points: {{}}{depois}");
    files.insert(rules.to_owned(), text.into_bytes());
    recusa(files, "da copa")?;
    for (de, para, esperado) in [
        (r#"regras: "padrao""#, r#"regras: "fantasma""#, "formula"),
        ("liga-valdoria", "fantasma", "liga inexistente"),
        ("liga-valdoria", "torneio-regional", "duas vezes"),
        (
            r#"copa: "torneio-regional""#,
            r#"copa: "fantasma""#,
            "copa inexistente",
        ),
        (
            r#"liga-valdoria")"#,
            r#"liga-valdoria", fase: Some(1))"#,
            "fase",
        ),
        (r#"{"ferrolandia": [10, 5]}"#, "{}", "ano-base"),
        ("[10, 5]", "[]", "fora da janela"),
        // o `id` da definicao e o da serie sao a mesma competicao
        (
            r#"comp_id: "liga-valdoria""#,
            r#"comp_id: "regional""#,
            "duas vezes",
        ),
        (
            r#"{1: (comp_id: "liga-valdoria")}"#,
            r#"{1: (comp_id: "liga-valdoria"), 2: (comp_id: "liga-valdoria")}"#,
            "duas vezes",
        ),
        (r#"{1: (comp_id: "liga-valdoria")}"#, "{}", "nenhuma liga"),
    ] {
        assert!(setup.contains(de), "{de}");
        recusa(with(&setup.replace(de, para), pesos, pesos)?, esperado)?;
    }
    for (comp, esperado) in [
        ("liga-valdoria", "liga inexistente ou fora"),
        ("torneio-regional", "copa inexistente ou fora"),
    ] {
        let mut files = with(setup, pesos, pesos)?;
        let calendario = String::from_utf8(files["calendario.ron"].clone())?;
        let agenda = r#"["liga-valdoria", "torneio-regional"]"#;
        let outra = agenda.replace(&format!("\"{comp}\""), "");
        let outra = outra.replace("[, ", "[").replace(", ]", "]");
        let calendario = calendario.replace(agenda, &outra);
        files.insert("calendario.ron".to_owned(), calendario.into_bytes());
        recusa(files, esperado)?;

        let mut files = with(setup, pesos, pesos)?;
        let path = format!("competicoes/{comp}.ron");
        let original = sample()?.remove(&path).ok_or("sem comp")?;
        files.insert(path, original);
        recusa(files, "sem fases")?;
    }
    Ok(())
}

#[test]
fn ranking_entries_across_seasons_need_the_ranking_rules() -> TestResult {
    let path = "competicoes/torneio-regional.ron";
    let mut files = sample()?;
    let text = String::from_utf8(files.get(path).ok_or("sem torneio")?.clone())?;
    let renovacao = "var_disponivel: false, \
        renovacao: Some(CbfRanking(from_rank: 1, count: 4, exclude_comp: None)),";
    files.insert(
        path.to_owned(),
        text.replace("var_disponivel: false,", renovacao)
            .into_bytes(),
    );
    files.insert(
        "calendario.ron".to_owned(),
        br#"(competicoes: ["torneio-regional"], virada: Some((mes: 12, dia: 31)),
            ranking_cbf: ["ferrolandia", "monte-farol", "porto-zimbro", "vila-quartzo"])"#
            .to_vec(),
    );
    let error = rejected(&files)?;
    assert!(
        matches!(&error, PackError::InvalidRankingRules { motivo, .. }
            if motivo.contains("sem `cbf`")),
        "{error}"
    );
    // a mesma dependencia numa fase agendada, sem renovacao
    let datas = "(mes: 5, dia: 1), (mes: 5, dia: 2), (mes: 5, dia: 3)";
    let fases = format!(
        "var_disponivel: false, fases: [League((entrada: \
         CbfRanking(from_rank: 1, count: 4, exclude_comp: None), turnos: Unico, \
         datas: [{datas}], desempates: [Points, DrawLot]))],"
    );
    files.insert(
        path.to_owned(),
        text.replace("var_disponivel: false,", &fases).into_bytes(),
    );
    let error = rejected(&files)?;
    assert!(
        matches!(&error, PackError::InvalidRankingRules { motivo, .. }
            if motivo.contains("sem `cbf`")),
        "{error}"
    );
    Ok(())
}

#[test]
fn participant_slices_stay_inside_the_participants() -> TestResult {
    let path = "competicoes/torneio-regional.ron";
    let build_with = |campos: &str| -> Result<Result<(), PackError>, Box<dyn Error>> {
        let mut files = sample()?;
        let text = String::from_utf8(files.get(path).ok_or("sem torneio")?.clone())?;
        let campos = format!("var_disponivel: false, {campos},");
        let text = text.replace("var_disponivel: false,", &campos);
        files.insert(path.to_owned(), text.into_bytes());
        Ok(build(&files).map(drop))
    };
    let liga = |entrada: &str| {
        let datas = "(mes: 5, dia: 1)";
        format!(
            "fases: [League((entrada: {entrada}, turnos: Unico, datas: [{datas}], \
             desempates: [Points, DrawLot]))]"
        )
    };
    // o torneio tem 4 participantes
    build_with(&liga("Participants(from_pos: 3, to_pos: 4)"))??;
    for (entrada, esperado) in [
        (
            "Participants(from_pos: 4, to_pos: 5)",
            "fora dos participantes",
        ),
        (
            "Participants(from_pos: 0, to_pos: 1)",
            "fora dos participantes",
        ),
        (
            "Combined([Participants(from_pos: 1, to_pos: 1), \
             Participants(from_pos: 1, to_pos: 1)])",
            "posicoes repetidas",
        ),
        (
            "Combined([Fixed(4), Participants(from_pos: 1, to_pos: 1)])",
            "Fixed e Participants repetem clubes",
        ),
    ] {
        let error = build_with(&liga(entrada))?.err().ok_or(entrada)?;
        assert!(error.to_string().contains(esperado), "{entrada}: {error}");
    }
    let renovacao = "renovacao: Some(Participants(from_pos: 1, to_pos: 2))";
    let error = build_with(renovacao)?.err().ok_or("renovacao")?;
    assert!(
        error.to_string().contains("nao aceita Participants"),
        "{error}"
    );
    Ok(())
}

#[test]
fn the_state_cap_counts_sliced_participants() -> TestResult {
    let path = "competicoes/torneio-regional.ron";
    let build_with = |teto: u8| -> Result<Result<(), PackError>, Box<dyn Error>> {
        let mut files = sample()?;
        for clube in [
            "atletico-brumavento",
            "cacimba-dourada",
            "ferrolandia",
            "jatoba-rubro",
        ] {
            let caminho = format!("clubes/{clube}.json");
            let mut valor: Value = serde_json::from_slice(files.get(&caminho).ok_or("sem clube")?)?;
            valor["estado"] = json!("MG");
            files.insert(caminho, serde_json::to_vec(&valor)?);
        }
        let campos = format!(
            "var_disponivel: false, fases: [Groups((grupos: 2, \
             restricao: (max_per_state: Some({teto})), liga: (\
             entrada: Participants(from_pos: 1, to_pos: 4), turnos: Unico, \
             datas: [(mes: 5, dia: 1)], desempates: [Points, DrawLot])))],"
        );
        let text = String::from_utf8(files.get(path).ok_or("sem torneio")?.clone())?;
        let text = text.replace("var_disponivel: false,", &campos);
        files.insert(path.to_owned(), text.into_bytes());
        Ok(build(&files).map(drop))
    };
    build_with(2)??;
    let error = build_with(1)?.err().ok_or("aceitou acima do teto")?;
    assert!(
        error.to_string().contains("participantes demais de uma UF"),
        "{error}"
    );
    Ok(())
}

/// Épico 10: as regras de finanças vêm do pack; o pack sem a seção (os
/// antigos) usa o padrão, que é o que o pack de exemplo escreve.
#[test]
fn finance_rules_come_from_the_pack_with_defaults() -> TestResult {
    let regras = |files: &Files| -> Result<_, Box<dyn Error>> {
        let (_, pack) = build(files)?;
        let (_, r) = pack.regras.iter().next().ok_or("sem regras")?;
        Ok(r.financas.clone())
    };
    let mut files = sample()?;
    let padrao = uaifoot_rules::RegrasFinancas::default();
    assert_eq!(regras(&files)?, padrao);
    let path = "regras/padrao.ron";
    let texto = String::from_utf8(files[path].clone())?;
    let inicio = texto.find("financas: (").ok_or("sem financas")?;
    let sem = format!("{})\n", &texto[..inicio]);
    files.insert(path.to_owned(), sem.into_bytes());
    assert_eq!(regras(&files)?, padrao);
    // campo a campo: o que o pack não diz fica no padrão
    let parcial = format!("{}financas: (parcelas: 6),\n)\n", &texto[..inicio]);
    files.insert(path.to_owned(), parcial.into_bytes());
    assert_eq!(regras(&files)?.parcelas, 6);
    Ok(())
}

/// Parte 2 da frente E9b: a leitura por streaming (`load_reader`) aceita o
/// pack bom, igual ao lido inteiro menos os PNGs, e recusa cada pack
/// corrompido com o mesmo erro do `load_bytes`.
#[test]
fn streaming_recusa_o_mesmo_pack_corrompido_que_a_leitura_inteira() -> TestResult {
    const ESCUDO: &str = "assets/escudos/atletico-brumavento.png";
    let mut files = sample()?;
    files.insert(
        ESCUDO.to_owned(),
        b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR".to_vec(),
    );
    let (bytes, pack) = build(&files)?;
    let mut sem_pngs = pack.clone();
    sem_pngs.assets.clear();
    assert_eq!(uaifoot_pack::load_reader(&bytes[..])?, sem_pngs);

    // o arquivo trocado com o `pack_id` certo (o build o recusaria)
    let trocado = |path: &str, conteudo: &[u8]| -> Result<Vec<u8>, Box<dyn Error>> {
        let mut f = files.clone();
        f.insert(path.to_owned(), conteudo.to_vec());
        let mut manifest = PackManifest::read(&f)?;
        manifest.pack_id = manifest.compute_pack_id(&f)?;
        f.insert("manifest.ron".to_owned(), manifest.to_bytes()?);
        Ok(archive::write(&f)?)
    };

    let byte_trocado = |pos: usize| {
        let mut b = bytes.clone();
        b[pos] ^= 1;
        b
    };
    let conteudo_do_escudo = archive::index(bytes.len() as u64, |pos, bloco| {
        let n = bloco.len();
        bloco.copy_from_slice(&bytes[pos as usize..pos as usize + n]);
        true
    })?[ESCUDO]
        .0 as usize;
    let mut lixo_no_fim = bytes.clone();
    lixo_no_fim.push(1);
    let casos = [
        ("cortado no meio", bytes[..bytes.len() / 2].to_vec()),
        ("cortado no fim", bytes[..bytes.len() - 600].to_vec()),
        ("cabecalho alterado", byte_trocado(0)),
        // o hash cobre o PNG inteiro, nao so a assinatura que fica na memoria
        ("PNG alterado", byte_trocado(conteudo_do_escudo + 10)),
        ("asset que nao e PNG", trocado(ESCUDO, b"nao e um png")?),
        ("clube ilegivel", trocado(CLUB, b"{")?),
        ("manifesto ilegivel", {
            let mut f = files.clone();
            f.insert("manifest.ron".to_owned(), b"(".to_vec());
            archive::write(&f)?
        }),
        ("lixo depois do fim", lixo_no_fim),
        ("vazio", Vec::new()),
    ];
    for (caso, b) in casos {
        let inteiro = load_bytes(&b).map(|_| ());
        let streaming = uaifoot_pack::load_reader(&b[..]).map(|_| ());
        assert!(inteiro.is_err(), "{caso}: a leitura inteira aceitou");
        assert_eq!(format!("{streaming:?}"), format!("{inteiro:?}"), "{caso}");
    }
    Ok(())
}

/// Perf item I: `archive::entries` empresta dos bytes as mesmas entradas que
/// o `archive::read` copia, e o mundo criado dos bytes (agora pelo
/// `load_reader`, sem copiar os PNGs) e o mesmo do pack lido inteiro.
#[test]
fn entradas_emprestadas_e_mundo_sem_pngs_iguais_aos_copiados() -> TestResult {
    let mut files = sample()?;
    files.insert(
        "assets/escudos/atletico-brumavento.png".to_owned(),
        b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR".to_vec(),
    );
    let (bytes, pack) = build(&files)?;
    let emprestadas: Files = archive::entries(&bytes, MAX_UNPACKED_BYTES)?
        .into_iter()
        .map(|(p, c)| (p.to_owned(), c.to_vec()))
        .collect();
    assert_eq!(emprestadas, archive::read(&bytes, MAX_UNPACKED_BYTES)?);

    let opcoes = FixedSaveOptions {
        pack_id: String::new(),
        seed: 9,
        modo: uaifoot_core::ModoJogo::Carreira,
        selecao_alvo: None,
    };
    let do_pack =
        uaifoot_pack::instantiate_pack(pack, 9, opcoes.clone(), &uaifoot_core::Recorte::default())?;
    assert_eq!(instantiate_sim_state(&bytes, 9, opcoes)?, do_pack);
    Ok(())
}

/// Frente SD: `data/sample` com um clube real so das continentais da
/// Argental, copia do `primaveril-sp` com ids proprios.
fn sample_com_clube_continental() -> Result<Files, Box<dyn Error>> {
    let mut files = pack_dir("sample")?;
    let mut club: Value =
        serde_json::from_slice(files.get("clubes/primaveril-sp.json").ok_or("sem clube")?)?;
    club["id"] = json!("real-argental");
    club["pais"] = json!("argental");
    club["estado"] = Value::Null;
    club["rivais"] = json!([]);
    club["so_continental"] = json!(true);
    club["tecnico"]["id"] = json!("tec-real-argental");
    for lista in ["profissionais", "juniores"] {
        for j in array(&mut club, lista)? {
            let id = format!("real-{}", j["id"].as_str().ok_or("sem id")?);
            j["id"] = json!(id);
        }
    }
    files.insert(
        "clubes/real-argental.json".to_owned(),
        serde_json::to_vec(&club)?,
    );
    Ok(files)
}

/// Frente SD: o clube `so_continental` entra nos estrangeiros do mundo e
/// toma a vaga de um gerado da confederacao, sem mudar o total.
#[test]
fn clube_so_continental_toma_a_vaga_de_um_gerado() -> TestResult {
    let options = || FixedSaveOptions {
        pack_id: String::new(),
        seed: 0,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    let conmebol = |w: &uaifoot_core::World| {
        w.clubes_estrangeiros
            .iter()
            .filter(|&&c| {
                w.clubes.get(c).is_ok_and(|k| {
                    w.selecoes.get(k.pais).is_ok_and(|s| {
                        s.confederacao == Some(uaifoot_rules::Confederation::Conmebol)
                    })
                })
            })
            .count()
    };
    let (bytes, _) = build(&pack_dir("sample")?)?;
    let antes = instantiate_sim_state(&bytes, 0, options())?.world;
    let (bytes, _) = build(&sample_com_clube_continental()?)?;
    let depois = instantiate_sim_state(&bytes, 0, options())?.world;
    let real = depois
        .clubes
        .iter()
        .find(|(_, c)| {
            c.origem
                .as_ref()
                .is_some_and(|o| o.as_str() == "real-argental")
        })
        .map(|(id, _)| id)
        .ok_or("sem o clube real")?;
    assert!(depois.clubes_estrangeiros.contains(&real));
    assert_eq!(conmebol(&depois), conmebol(&antes));

    // so o Brasil ativo: o clube real fica, como os gerados
    let brasil = depois
        .selecoes
        .iter()
        .find(|(_, s)| s.origem.as_ref().is_some_and(|o| o.as_str() == "brasil"))
        .map(|(id, _)| id)
        .ok_or("sem o brasil")?;
    let recorte = uaifoot_core::Recorte {
        paises_ativos: vec![brasil],
        ..Default::default()
    };
    let so_brasil = uaifoot_pack::instantiate_recortado(&bytes, 0, options(), &recorte)?.world;
    assert!(so_brasil.clubes.iter().any(|(_, c)| {
        c.origem
            .as_ref()
            .is_some_and(|o| o.as_str() == "real-argental")
    }));
    Ok(())
}

/// Frente SD: o clube `so_continental` nao pode ser participante.
#[test]
fn clube_so_continental_nao_e_participante() -> TestResult {
    let mut files = pack_dir("sample")?;
    let path = "clubes/primaveril-sp.json";
    let mut club: Value = serde_json::from_slice(files.get(path).ok_or("sem clube")?)?;
    club["so_continental"] = json!(true);
    files.insert(path.to_owned(), serde_json::to_vec(&club)?);
    let error = rejected(&files)?;
    assert!(error.to_string().contains("so continental"), "{error}");
    Ok(())
}

/// Frente SD: sem selecao da Conmebol gerando clubes (o `brasfoot-bra`), o
/// clube real so das continentais basta para as vagas sorteadas; sem ele, o
/// pack e recusado. O mundo completa a demanda com gerados.
#[test]
fn clube_so_continental_basta_para_a_confederacao() -> TestResult {
    let sem_geracao = |mut files: Files| -> Result<Files, Box<dyn Error>> {
        for nacao in ["argental", "brasil", "paraqui", "uruvia"] {
            let caminho = format!("selecoes/{nacao}.json");
            let mut json: Value =
                serde_json::from_slice(files.get(&caminho).ok_or("sem selecao")?)?;
            json["geracao"]["clubes"] = json!(0);
            files.insert(caminho, serde_json::to_vec(&json)?);
        }
        Ok(files)
    };
    let error = rejected(&sem_geracao(pack_dir("sample")?)?)?;
    assert!(error.to_string().contains("nao gera clubes"), "{error}");
    let (bytes, _) = build(&sem_geracao(sample_com_clube_continental()?)?)?;
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: 0,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    let world = instantiate_sim_state(&bytes, 0, options)?.world;
    assert!(world.clubes_estrangeiros.len() > 1);
    Ok(())
}

/// Frente SB (decisao do usuario, 17/12/2026): todo clube estrangeiro sem
/// liga joga uma liga criada no `new_game`, a do pais (com 4 ou mais) ou a
/// da confederacao, na divisao 5 e no calendario.
#[test]
fn clubes_estrangeiros_ganham_liga_propria() -> TestResult {
    let (bytes, _) = build(&pack_dir("sample")?)?;
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: 0,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    let world = instantiate_sim_state(&bytes, 0, options)?.world;
    let ligas: Vec<&uaifoot_rules::CompetitionDef> = world
        .competicoes
        .iter()
        .map(|(_, c)| &c.def)
        .filter(|d| d.id.starts_with("liga-ext-"))
        .collect();
    assert!(!ligas.is_empty());
    for d in &ligas {
        assert_eq!(d.divisao, Some(uaifoot_core::DIVISAO_LIGA_PROPRIA));
        assert!(world.calendario.competicoes.contains(&d.id), "{}", d.id);
        assert!(d.participantes.len() >= 2, "{}", d.id);
        assert!(d.fases.iter().all(|f| f.validate().is_ok()), "{}", d.id);
    }
    // cada estrangeiro numa liga so; nenhum outro clube nelas
    let mut vezes: BTreeMap<&str, usize> = BTreeMap::new();
    for p in ligas.iter().flat_map(|d| &d.participantes) {
        *vezes.entry(p.as_str()).or_default() += 1;
    }
    let estrangeiros: BTreeSet<&str> = world
        .clubes_estrangeiros
        .iter()
        .filter_map(|&c| Some(world.clubes.get(c).ok()?.origem.as_ref()?.as_str()))
        .collect();
    assert!(vezes.values().all(|&n| n == 1), "{vezes:?}");
    assert!(vezes.keys().all(|o| estrangeiros.contains(o)));
    // so fica sem liga o clube sozinho na confederacao (o da Oceania aqui)
    let conf = |o: &str| {
        let (_, c) = world
            .clubes
            .iter()
            .find(|(_, c)| c.origem.as_ref().is_some_and(|x| x.as_str() == o))?;
        world.selecoes.get(c.pais).ok()?.confederacao
    };
    let sem_liga: Vec<&str> = estrangeiros
        .iter()
        .copied()
        .filter(|o| !vezes.contains_key(o))
        .collect();
    assert!(sem_liga.len() <= 1, "{sem_liga:?}");
    for o in sem_liga {
        let c = conf(o);
        let da_conf = estrangeiros.iter().filter(|&&x| conf(x) == c).count();
        assert_eq!(da_conf, 1, "{o} sem liga com outros da confederacao");
    }
    Ok(())
}

/// Bug do `reais-bra-rv` (17/12/2026): o pack datado de 17/12 comecava o jogo
/// com a Copa do Brasil (marco a novembro) no passado; ela nunca terminava e a
/// primeira virada parava em "a origem nao terminou na temporada".
#[test]
fn pack_que_comeca_depois_do_inicio_de_uma_competicao_e_recusado() -> TestResult {
    let mut files = pack_dir("sample")?;
    files.insert(
        "manifest.ron".to_owned(),
        b"(schema_version: 13, name: \"sample\", date: \"2027-12-17\")".to_vec(),
    );
    let err = rejected(&files)?;
    assert!(
        matches!(&err, PackError::InvalidRecord { caminho, motivo, .. }
            if caminho == "manifest.ron" && motivo.contains("nao terminaria na temporada")),
        "{err}"
    );
    Ok(())
}

/// Frente SC: os clubes gerados para as vagas sorteadas das continentais sao
/// so de paises sem clube de liga no pack; o `data/sample` ganhava a
/// `liga-ext-conmebol-brasil`, de clubes "estrangeiros" do Brasil.
#[test]
fn clubes_gerados_nao_sao_de_pais_com_clube_de_liga() -> TestResult {
    let (bytes, _) = build(&pack_dir("sample")?)?;
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: 0,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    let world = instantiate_sim_state(&bytes, 0, options)?.world;
    let de_liga: BTreeSet<_> = world
        .clubes
        .iter()
        .filter(|(id, c)| !world.clubes_estrangeiros.contains(id) && c.selecao.is_none())
        .map(|(_, c)| c.pais)
        .collect();
    let invasores: Vec<String> = world
        .clubes_estrangeiros
        .iter()
        .filter_map(|&c| world.clubes.get(c).ok())
        .filter(|c| de_liga.contains(&c.pais))
        .filter_map(|c| Some(c.origem.as_ref()?.as_str().to_owned()))
        .collect();
    assert!(invasores.is_empty(), "{invasores:?}");
    assert!(
        world
            .competicoes
            .iter()
            .all(|(_, c)| c.def.id != "liga-ext-conmebol-brasil")
    );
    Ok(())
}

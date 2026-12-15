//! Épico 18: ligas estrangeiras jogáveis. O pack de amostra ganha uma liga
//! ibérica de 10 clubes (cópias de clubes brasileiros com outro país), e o
//! Novo jogo escolhe os países ativos e os grupos de competições ligados.

use std::error::Error;
use std::path::Path;

use uaifoot_engine::novo_jogo::{pack_countries, pack_groups};

use uaifoot_engine::{
    AtributosTecnico, DifficultyPreset, FichaDto, FixedSaveOptions, FormationId, GameSession,
    GrupoCompeticao, Licenca, ModoJogo, Money, NationId, PlayStyle, Pretensoes, Recorte,
    build_pack, new_game_recortado,
};

type TestResult = Result<(), Box<dyn Error>>;

const CLUBES_IBERIA: usize = 10;

/// O pack de amostra com a "Liga Ibérica".
fn pack_multi() -> Result<Vec<u8>, Box<dyn Error>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample");
    let mut files = uaifoot_engine::storage::read_pack_dir(&dir)?;
    let modelos: Vec<String> = files
        .keys()
        .filter(|k| k.starts_with("clubes/"))
        .take(CLUBES_IBERIA)
        .cloned()
        .collect();
    let mut ids = Vec::new();
    for (i, k) in modelos.iter().enumerate() {
        let mut v: serde_json::Value = serde_json::from_slice(&files[k])?;
        let id = format!("ib-{i:02}");
        v["id"] = id.clone().into();
        v["nome"] = format!("Ibérico {i}").into();
        v["pais"] = "iberia".into();
        v["estado"] = serde_json::Value::Null;
        v["regiao"] = serde_json::Value::Null;
        v["rivais"] = serde_json::json!([]);
        v["tecnico"]["id"] = format!("tec-{id}").into();
        v["tecnico"]["pais"] = "iberia".into();
        for elenco in ["profissionais", "juniores"] {
            for j in v[elenco].as_array_mut().into_iter().flatten() {
                let novo = format!("{id}-{}", j["id"].as_str().unwrap_or_default());
                j["id"] = novo.into();
                j["pais"] = "iberia".into();
            }
        }
        files.insert(format!("clubes/{id}.json"), serde_json::to_vec(&v)?);
        ids.push(format!("{id:?}"));
    }
    let liga = format!(
        r#"(
    id: "liga-iberica",
    nome: "Liga Ibérica",
    regras: "padrao",
    participantes: [{}],
    valid_from: 2027,
    valid_until: None,
    window: Some((start: (mes: 2, dia: 1), end: (mes: 11, dia: 30), preferred: Weekend, min_gap_days: 3)),
    fases: [League((
        entrada: Fixed(10),
        turnos: TurnoEReturno,
        desempates: [Points, Wins, GoalDiff, DrawLot],
    ))],
)"#,
        ids.join(", ")
    );
    files.insert("competicoes/liga-iberica.ron".to_owned(), liga.into_bytes());
    let cal = String::from_utf8(files["calendario.ron"].clone())?;
    let cal = cal.replacen(
        "competicoes: [",
        "competicoes: [\n        \"liga-iberica\",",
        1,
    );
    files.insert("calendario.ron".to_owned(), cal.into_bytes());
    Ok(build_pack(&files)?.0)
}

fn ficha(nacionalidade: NationId) -> FichaDto {
    FichaDto {
        nome: "Tite Junior".to_owned(),
        idade: 45,
        nacionalidade,
        estado_natal: "MG".to_owned(),
        passado: None,
        licenca: Licenca::Pro,
        estilo: PlayStyle::ToqueCurto,
        formacao_preferida: FormationId("4-3-3".to_owned()),
        pretensoes: Pretensoes {
            salario: Money(0),
            divisao_minima: 5,
        },
        apresentacao: String::new(),
        selecao_alvo: None,
        atributos: AtributosTecnico {
            tatica: 5,
            leitura_de_jogo: 5,
            motivacao: 5,
            gestao_de_elenco: 5,
            desenvolvimento: 5,
            negociacao: 5,
        },
    }
}

fn jogo(pack: &[u8], recorte: &Recorte) -> Result<GameSession, Box<dyn Error>> {
    let fixas = FixedSaveOptions {
        pack_id: String::new(),
        seed: 7,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    Ok(new_game_recortado(
        pack,
        7,
        fixas,
        "padrao",
        ficha(NationId(0)),
        DifficultyPreset::Classico,
        recorte,
    )?)
}

fn pais(pack: &[u8], nome: &str) -> Result<NationId, Box<dyn Error>> {
    Ok(pack_countries(pack)?
        .into_iter()
        .find(|p| p.nome == nome)
        .ok_or("pais fora do pack")?
        .id)
}

/// Clubes de liga do mundo (sem os gerados para as continentais nem as
/// seleções).
fn clubes_de_liga(s: &GameSession) -> usize {
    let w = &s.sim_state().world;
    w.clubes
        .iter()
        .filter(|(id, c)| c.selecao.is_none() && !w.clubes_estrangeiros.contains(id))
        .count()
}

/// Story 18.1: os países com clubes, do maior ao menor, e os grupos do pack.
#[test]
fn pack_lista_paises_e_grupos() -> TestResult {
    let pack = pack_multi()?;
    let paises = pack_countries(&pack)?;
    assert_eq!(paises.len(), 2);
    assert_eq!(paises[0].nome, "Brasil");
    assert_eq!(paises[1].clubes, CLUBES_IBERIA);
    assert_eq!(paises[1].competicoes, 1);
    let grupos: Vec<GrupoCompeticao> = pack_groups(&pack)?.into_iter().map(|g| g.0).collect();
    assert_eq!(grupos, GrupoCompeticao::ALL.to_vec());
    Ok(())
}

/// Story 18.1: só a Ibéria ativa; o Brasil sai do mundo (clubes, jogadores e
/// competições) e a liga ibérica joga.
#[test]
fn so_o_pais_ativo_e_simulado() -> TestResult {
    let pack = pack_multi()?;
    let todos = jogo(&pack, &Recorte::default())?;
    assert_eq!(clubes_de_liga(&todos), 216 + CLUBES_IBERIA);
    let recorte = Recorte {
        paises_ativos: vec![pais(&pack, "Iberia")?],
        grupos_desligados: Vec::new(),
    };
    let mut s = jogo(&pack, &recorte)?;
    assert_eq!(clubes_de_liga(&s), CLUBES_IBERIA);
    let w = &s.sim_state().world;
    assert_eq!(w.recorte, recorte);
    assert!(
        w.calendario
            .competicoes
            .contains(&"liga-iberica".to_owned())
    );
    for fora in ["serie-a", "copa-do-brasil", "libertadores", "estadual-sp"] {
        assert!(
            !w.calendario.competicoes.contains(&fora.to_owned()),
            "{fora}"
        );
    }
    assert!(w.jogadores.len() < todos.sim_state().world.jogadores.len() / 5);
    for _ in 0..60 {
        s.advance()?;
    }
    let w = &s.sim_state().world;
    let jogou = w.partidas.iter().any(|(_, f)| {
        f.resultado.is_some()
            && f.fase
                .and_then(|fase| w.competicoes.get(fase.competicao).ok())
                .is_some_and(|c| c.def.id == "liga-iberica")
    });
    assert!(jogou);
    Ok(())
}

/// País fora do pack ou sem clubes é recusado.
#[test]
fn pais_sem_clubes_e_recusado() -> TestResult {
    let pack = pack_multi()?;
    let recorte = Recorte {
        paises_ativos: vec![pais(&pack, "Iberia")?, NationId(999)],
        grupos_desligados: Vec::new(),
    };
    assert!(jogo(&pack, &recorte).is_err());
    Ok(())
}

/// FR-51: estaduais, continentais e seleções desligados não entram no
/// calendário; as vagas dos estaduais na Copa do Brasil e na Série D saem do
/// ranking, e a temporada vira sem erro.
#[test]
fn grupos_desligados_somem_e_a_temporada_vira() -> TestResult {
    let pack = pack_multi()?;
    let recorte = Recorte {
        paises_ativos: vec![pais(&pack, "Brasil")?],
        grupos_desligados: vec![
            GrupoCompeticao::Estaduais,
            GrupoCompeticao::Continentais,
            GrupoCompeticao::Selecoes,
        ],
    };
    let mut s = jogo(&pack, &recorte)?;
    let w = &s.sim_state().world;
    assert_eq!(clubes_de_liga(&s), 216);
    for fora in [
        "liga-iberica",
        "estadual-sp",
        "libertadores",
        "recopa",
        "mundial-de-clubes",
        "eliminatorias-uefa",
    ] {
        assert!(
            !w.calendario.competicoes.contains(&fora.to_owned()),
            "{fora}"
        );
    }
    for fica in ["serie-a", "serie-d", "copa-do-brasil", "copa-do-nordeste"] {
        assert!(
            w.calendario.competicoes.contains(&fica.to_owned()),
            "{fica}"
        );
    }
    let inicio = w.season;
    while s.sim_state().world.season == inicio {
        s.advance()?;
    }
    // a temporada nova abriu a Série D com as vagas redistribuídas
    for _ in 0..120 {
        s.advance()?;
    }
    let w = &s.sim_state().world;
    let serie_d = w
        .competicoes
        .iter()
        .find(|(_, c)| c.def.serie_id() == "serie-d" && c.def.vigente(w.season))
        .map(|(id, _)| id)
        .ok_or("sem serie-d")?;
    assert!(
        w.ligas
            .iter()
            .any(|(f, l)| f.competicao == serie_d && l.temporada == w.season)
    );
    Ok(())
}

//! Épico 18: ligas estrangeiras jogáveis. O pack de amostra ganha a liga
//! ibérica, duas divisões de 10 clubes (cópias de clubes brasileiros com outro
//! país) no calendário europeu (agosto a maio, virada em 30 de junho), e o
//! Novo jogo escolhe os países ativos e os grupos de competições ligados.

use std::error::Error;
use std::path::Path;

use uaifoot_engine::novo_jogo::{pack_countries, pack_groups};

use uaifoot_engine::{
    AtributosTecnico, CompetitionId, Date, DifficultyPreset, FichaDto, FixedSaveOptions,
    FormationId, GameSession, GrupoCompeticao, Licenca, ModoJogo, Money, NationId, PlayStyle,
    Pretensoes, Recorte, build_pack, new_game_recortado,
};

type TestResult = Result<(), Box<dyn Error>>;

const CLUBES_IBERIA: usize = 20;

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
    let divisao = |id: &str, nome: &str, clubes: &[String], renovacao: &str| {
        format!(
            r#"(
    id: "{id}",
    nome: "{nome}",
    regras: "padrao",
    participantes: [{}],
    renovacao: Some(Combined([{renovacao}])),
    valid_from: 2027,
    valid_until: None,
    virada: Some((mes: 6, dia: 30)),
    window: Some((start: (mes: 8, dia: 10), end: (mes: 5, dia: 25), preferred: Weekend, min_gap_days: 3)),
    fases: [League((
        entrada: Fixed(10),
        turnos: TurnoEReturno,
        desempates: [Points, Wins, GoalDiff, DrawLot],
        zonas: [(from_pos: 9, to_pos: 10, label: "Rebaixamento", kind: Relegation)],
    ))],
)"#,
            clubes.join(", ")
        )
    };
    let origem = |comp: &str, de: u16, ate: u16| {
        format!("FromOutcome(comp_id: \"{comp}\", stage_idx: 0, from_rank: {de}, to_rank: {ate})")
    };
    let (d1, d2) = ids.split_at(10);
    let r1 = format!(
        "{}, {}",
        origem("liga-iberica", 1, 8),
        origem("liga-iberica-2", 1, 2)
    );
    let r2 = format!(
        "{}, {}",
        origem("liga-iberica", 9, 10),
        origem("liga-iberica-2", 3, 10)
    );
    files.insert(
        "competicoes/liga-iberica.ron".to_owned(),
        divisao("liga-iberica", "Liga Ibérica", d1, &r1).into_bytes(),
    );
    files.insert(
        "competicoes/liga-iberica-2.ron".to_owned(),
        divisao("liga-iberica-2", "Liga Ibérica 2", d2, &r2).into_bytes(),
    );
    let cal = String::from_utf8(files["calendario.ron"].clone())?;
    let cal = cal.replacen(
        "competicoes: [",
        "competicoes: [\n        \"liga-iberica\",\n        \"liga-iberica-2\",",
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
    assert_eq!(paises[1].competicoes, 2);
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
    let brasil = pais(&pack, "Brasil")?;
    assert!(
        w.clubes
            .iter()
            .all(|(_, c)| c.pais != brasil || c.selecao.is_some())
    );
    // a liga iberica joga de agosto a maio
    ate(&mut s, 2027, 9, 15)?;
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

fn ate(s: &mut GameSession, ano: i32, mes: u8, dia: u8) -> TestResult {
    let alvo = Date::new(ano, mes, dia)?;
    while s.sim_state().world.data < alvo {
        let antes = s.sim_state().world.data;
        s.advance()?;
        if s.sim_state().world.data == antes {
            return Err(format!("o dia {antes:?} nao fechou").into());
        }
    }
    Ok(())
}

fn competicao(s: &GameSession, id: &str) -> Result<(CompetitionId, Vec<String>), Box<dyn Error>> {
    let w = &s.sim_state().world;
    let (cid, c) = w
        .competicoes
        .iter()
        .find(|(_, c)| c.def.id == id)
        .ok_or("sem competicao")?;
    Ok((cid, c.def.participantes.clone()))
}

/// A temporada aberta da fase 0 de `id`, se a liga ja abriu.
fn temporada_aberta(s: &GameSession, id: &str) -> Result<Option<u16>, Box<dyn Error>> {
    let (cid, _) = competicao(s, id)?;
    Ok(s.sim_state()
        .world
        .ligas
        .iter()
        .find(|(f, _)| f.competicao == cid)
        .map(|(_, l)| l.temporada))
}

/// Story 18.2: o Brasil vira em dezembro e a Ibéria em junho, no mesmo save.
/// Cada uma aplica acesso e rebaixamento e abre a temporada na própria data, e
/// o arquivo do ano junta as duas. `temporadas` anos a partir de 2027.
fn viradas_por_competicao(temporadas: i32) -> TestResult {
    let pack = pack_multi()?;
    // so o Brasil e a Ibéria nacionais, para o teste andar rapido
    let recorte = Recorte {
        paises_ativos: Vec::new(),
        grupos_desligados: vec![
            GrupoCompeticao::Estaduais,
            GrupoCompeticao::Continentais,
            GrupoCompeticao::Selecoes,
        ],
    };
    let mut s = jogo(&pack, &recorte)?;
    let (_, primeira) = competicao(&s, "liga-iberica")?;
    // a temporada 2026/27 comecou antes do jogo: sem virada de clubes, e a
    // 2027/28 abre no dia seguinte a virada, com o primeiro jogo em agosto
    ate(&mut s, 2027, 6, 30)?;
    assert_eq!(temporada_aberta(&s, "liga-iberica")?, None);
    ate(&mut s, 2027, 7, 2)?;
    assert_eq!(competicao(&s, "liga-iberica")?.1, primeira);
    assert_eq!(temporada_aberta(&s, "liga-iberica")?, Some(2028));
    let mut anterior = primeira;
    for ano in 2028..2027 + temporadas {
        // a virada do Brasil nao mexe na liga iberica no meio da temporada
        ate(&mut s, ano, 1, 2)?;
        assert_eq!(s.sim_state().world.season, u16::try_from(ano)?);
        assert_eq!(
            temporada_aberta(&s, "liga-iberica")?,
            Some(u16::try_from(ano)?)
        );
        assert_eq!(competicao(&s, "liga-iberica")?.1, anterior);
        // 30 de junho: dois descem, dois sobem
        ate(&mut s, ano, 7, 2)?;
        let (_, nova) = competicao(&s, "liga-iberica")?;
        let (_, d2) = competicao(&s, "liga-iberica-2")?;
        assert_eq!(nova.len(), 10);
        assert_eq!(nova.iter().filter(|c| !anterior.contains(c)).count(), 2);
        assert_eq!(d2.iter().filter(|c| anterior.contains(c)).count(), 2);
        let w = &s.sim_state().world;
        let arquivo = w
            .historico
            .recent_seasons
            .get(&u16::try_from(ano)?)
            .ok_or("sem arquivo")?;
        let (ib, _) = competicao(&s, "liga-iberica")?;
        assert!(arquivo.summary.competitions.contains_key(&ib));
        anterior = nova;
        ate(&mut s, ano, 9, 1)?;
        assert_eq!(
            temporada_aberta(&s, "liga-iberica")?,
            Some(u16::try_from(ano + 1)?)
        );
    }
    // a virada de dezembro junta o Brasil ao arquivo do ano
    let ultimo = 2026 + temporadas;
    ate(&mut s, ultimo + 1, 1, 2)?;
    let w = &s.sim_state().world;
    let arquivo = w
        .historico
        .recent_seasons
        .get(&u16::try_from(ultimo)?)
        .ok_or("sem arquivo")?;
    let (a, _) = competicao(&s, "serie-a")?;
    let (ib, _) = competicao(&s, "liga-iberica")?;
    assert!(arquivo.summary.competitions.contains_key(&a));
    assert!(arquivo.summary.competitions.contains_key(&ib));
    Ok(())
}

#[test]
fn brasil_e_iberia_viram_cada_um_na_sua_data() -> TestResult {
    viradas_por_competicao(2)
}

/// O critério da story: 5 temporadas.
#[test]
#[ignore = "5 temporadas: rodado à mão"]
fn cinco_temporadas_com_viradas_diferentes() -> TestResult {
    viradas_por_competicao(5)
}

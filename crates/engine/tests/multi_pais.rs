//! Épico 18: ligas estrangeiras jogáveis. O pack de amostra ganha a liga
//! ibérica, duas divisões de 10 clubes (cópias de clubes brasileiros com outro
//! país) no calendário europeu (agosto a maio, virada em 30 de junho), e o
//! Novo jogo escolhe os países ativos e os grupos de competições ligados.
//! Story 18.4: o teste ignorado `oito_paises_um_dia_em_ate_150_ms` mede o
//! avanço de uma temporada com 8 países ativos.

use std::error::Error;
use std::path::Path;

use uaifoot_core::gestao::financas::divisao;
use uaifoot_core::mercado::ofertas::janela_do_clube;
use uaifoot_engine::novo_jogo::{pack_countries, pack_groups};

use uaifoot_engine::{
    AtributosTecnico, ClubId, CompetitionId, Date, DifficultyPreset, FichaDto, FixedSaveOptions,
    FormationId, GameSession, GrupoCompeticao, Licenca, ModoJogo, Money, NationId, NivelPassado,
    PassadoAtleta, PlayStyle, Position, Pretensoes, Recorte, build_pack, new_game_recortado,
};

type TestResult = Result<(), Box<dyn Error>>;

/// Os clubes do pack `data/sample`, que faz o Brasil destes testes.
const CLUBES_BRASIL: usize = 242;
const CLUBES_IBERIA: usize = 20;

/// Um país a mais no pack: duas divisões com clubes copiados da amostra.
struct Liga {
    pais: &'static str,
    prefixo: &'static str,
    id: &'static str,
    nome: &'static str,
}

const IBERIA: Liga = Liga {
    pais: "iberia",
    prefixo: "ib",
    id: "liga-iberica",
    nome: "Liga Ibérica",
};

/// O pack de amostra com a "Liga Ibérica".
fn pack_multi() -> Result<Vec<u8>, Box<dyn Error>> {
    pack_com(&[IBERIA], CLUBES_IBERIA / 2)
}

/// O pack de amostra com as `ligas`, cada uma em duas divisões de
/// `por_divisao` clubes no calendário europeu.
fn pack_com(ligas: &[Liga], por_divisao: usize) -> Result<Vec<u8>, Box<dyn Error>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample");
    let mut files = uaifoot_engine::storage::read_pack_dir(&dir)?;
    let modelos: Vec<String> = files
        .keys()
        .filter(|k| k.starts_with("clubes/"))
        .take(2 * por_divisao)
        .cloned()
        .collect();
    let mut agendadas = String::new();
    for liga in ligas {
        let mut ids = Vec::new();
        for (i, k) in modelos.iter().enumerate() {
            let mut v: serde_json::Value = serde_json::from_slice(&files[k])?;
            let id = format!("{}-{i:02}", liga.prefixo);
            v["id"] = id.clone().into();
            v["nome"] = format!("{} {i}", liga.nome).into();
            v["pais"] = liga.pais.into();
            v["estado"] = serde_json::Value::Null;
            v["regiao"] = serde_json::Value::Null;
            v["rivais"] = serde_json::json!([]);
            v["tecnico"]["id"] = format!("tec-{id}").into();
            v["tecnico"]["pais"] = liga.pais.into();
            for elenco in ["profissionais", "juniores"] {
                for j in v[elenco].as_array_mut().into_iter().flatten() {
                    let novo = format!("{id}-{}", j["id"].as_str().unwrap_or_default());
                    j["id"] = novo.into();
                    j["pais"] = liga.pais.into();
                }
            }
            files.insert(format!("clubes/{id}.json"), serde_json::to_vec(&v)?);
            ids.push(format!("{id:?}"));
        }
        let n = por_divisao;
        let divisao = |id: &str, nome: &str, d: u8, clubes: &[String], renovacao: &str| {
            format!(
                r#"(
    id: "{id}",
    nome: "{nome}",
    regras: "iberia",
    divisao: Some({d}),
    participantes: [{}],
    renovacao: Some(Combined([{renovacao}])),
    valid_from: 2027,
    valid_until: None,
    virada: Some((mes: 6, dia: 30)),
    window: Some((start: (mes: 8, dia: 10), end: (mes: 5, dia: 25), preferred: Weekend, min_gap_days: 3)),
    fases: [League((
        entrada: Fixed({n}),
        turnos: TurnoEReturno,
        desempates: [Points, Wins, GoalDiff, DrawLot],
        zonas: [(from_pos: {}, to_pos: {n}, label: "Rebaixamento", kind: Relegation)],
    ))],
)"#,
                clubes.join(", "),
                n - 1
            )
        };
        let origem = |comp: &str, de: usize, ate: usize| {
            format!(
                "FromOutcome(comp_id: \"{comp}\", stage_idx: 0, from_rank: {de}, to_rank: {ate})"
            )
        };
        let segunda = format!("{}-2", liga.id);
        let (d1, d2) = ids.split_at(n);
        let r1 = format!("{}, {}", origem(liga.id, 1, n - 2), origem(&segunda, 1, 2));
        let r2 = format!("{}, {}", origem(liga.id, n - 1, n), origem(&segunda, 3, n));
        files.insert(
            format!("competicoes/{}.ron", liga.id),
            divisao(liga.id, liga.nome, 1, d1, &r1).into_bytes(),
        );
        files.insert(
            format!("competicoes/{segunda}.ron"),
            divisao(&segunda, &format!("{} 2", liga.nome), 2, d2, &r2).into_bytes(),
        );
        agendadas.push_str(&format!("\n        {:?},\n        {segunda:?},", liga.id));
    }
    // Story 18.3: o mercado europeu abre no meio do ano e em janeiro
    let regras = String::from_utf8(files["regras/padrao.ron"].clone())?.replacen(
        "id: \"padrao\",",
        "id: \"iberia\",\n    mercado: (janelas: (((6, 10), (9, 1)), ((1, 2), (1, 31)))),",
        1,
    );
    files.insert("regras/iberia.ron".to_owned(), regras.into_bytes());
    let cal = String::from_utf8(files["calendario.ron"].clone())?;
    let cal = cal.replacen("competicoes: [", &format!("competicoes: [{agendadas}"), 1);
    files.insert("calendario.ron".to_owned(), cal.into_bytes());
    Ok(build_pack(&files)?.0)
}

fn ficha(nacionalidade: NationId) -> FichaDto {
    FichaDto {
        nome: "Tite Junior".to_owned(),
        idade: 45,
        nacionalidade,
        estado_natal: "MG".to_owned(),
        // com passado, as propostas chegam a elite (as das duas ligas)
        passado: Some(PassadoAtleta {
            posicao: Position::Vol,
            nivel: NivelPassado::Internacional,
        }),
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
            lideranca: 5,
        },
    }
}

fn jogo(pack: &[u8], recorte: &Recorte) -> Result<GameSession, Box<dyn Error>> {
    jogo_com(pack, recorte, NationId(0))
}

fn jogo_com(
    pack: &[u8],
    recorte: &Recorte,
    nacionalidade: NationId,
) -> Result<GameSession, Box<dyn Error>> {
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
        ficha(nacionalidade),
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
    // a lista agrupada do Novo jogo: o Brasil fica na Conmebol
    assert_eq!(
        paises[0].confederacao,
        Some(uaifoot_engine::Confederation::Conmebol)
    );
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
    assert_eq!(clubes_de_liga(&todos), CLUBES_BRASIL + CLUBES_IBERIA);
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
    assert!(
        matches!(jogo(&pack, &recorte), Err(e) if e.to_string().contains("pais ativo fora do pack"))
    );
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
    assert_eq!(clubes_de_liga(&s), CLUBES_BRASIL);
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

/// Os clubes (por `id` textual) da fase de grupos (a primeira) de `id` na
/// `temporada`.
fn nos_grupos(s: &GameSession, id: &str, temporada: u16) -> Result<Vec<String>, Box<dyn Error>> {
    let (competicao, _) = competicao(s, id)?;
    let w = &s.sim_state().world;
    let liga = w
        .ligas
        .get(&uaifoot_engine::FaseId {
            competicao,
            fase: 0,
        })
        .filter(|l| l.temporada == temporada)
        .ok_or_else(|| format!("{id} sem grupos em {temporada}"))?;
    Ok(liga
        .clubes
        .iter()
        .filter_map(|&c| Some(w.clubes.get(c).ok()?.origem.as_ref()?.as_str().to_owned()))
        .collect())
}

/// Os clubes (por `id` textual) da chave da fase `fase` de `id` na `temporada`.
fn na_chave(
    s: &GameSession,
    id: &str,
    fase: u16,
    temporada: u16,
) -> Result<Vec<String>, Box<dyn Error>> {
    let (competicao, _) = competicao(s, id)?;
    let w = &s.sim_state().world;
    let chave = w
        .chaves
        .get(&uaifoot_engine::FaseId { competicao, fase })
        .filter(|c| c.temporada == temporada)
        .ok_or_else(|| format!("{id} sem chave em {temporada}"))?;
    Ok(chave
        .clubes
        .iter()
        .filter_map(|&c| Some(w.clubes.get(c).ok()?.origem.as_ref()?.as_str().to_owned()))
        .collect())
}

/// Story 20.1: com a Ibéria ativa, a Liga dos Campeões e a Liga Europa recebem
/// os classificados da liga ibérica (no primeiro ano, os participantes na
/// ordem do pack; depois, a tabela final que vira em 30 de junho) e completam
/// as vagas com os clubes gerados. As datas não se chocam com as da liga.
#[test]
fn continentais_europeias_recebem_a_liga_iberica() -> TestResult {
    let pack = pack_multi()?;
    let recorte = Recorte {
        paises_ativos: vec![pais(&pack, "Iberia")?],
        grupos_desligados: Vec::new(),
    };
    let mut s = jogo(&pack, &recorte)?;
    let (_, participantes) = competicao(&s, "liga-iberica")?;
    let tabela = |s: &GameSession| -> Result<Vec<String>, Box<dyn Error>> {
        let t = s
            .sim_state()
            .world
            .calendario
            .tabelas_continentais
            .get("liga-iberica")
            .ok_or("sem tabela")?;
        assert_eq!(t.confederacao, uaifoot_core::Confederation::Uefa);
        Ok(t.clubes.clone())
    };
    assert_eq!(tabela(&s)?, participantes);
    // a segunda divisao nao da vaga
    let w = &s.sim_state().world;
    assert_eq!(w.calendario.tabelas_continentais.len(), 1);
    ate(&mut s, 2027, 5, 30)?;
    let ldc = nos_grupos(&s, "liga-dos-campeoes", 2027)?;
    assert_eq!(ldc.len(), 32);
    assert!(participantes[..4].iter().all(|c| ldc.contains(c)));
    assert_eq!(ldc.iter().filter(|c| c.starts_with("ext-")).count(), 28);
    let europa = na_chave(&s, "liga-europa", 0, 2027)?;
    assert!(europa.contains(&participantes[4]));
    // a temporada 2027/28 da liga vira em 30/06/2028 e passa a dar as vagas
    ate(&mut s, 2028, 7, 2)?;
    let final_2028 = tabela(&s)?;
    let w = &s.sim_state().world;
    let (ib, _) = competicao(&s, "liga-iberica")?;
    let arquivo = &w
        .historico
        .recent_seasons
        .get(&2028)
        .ok_or("sem arquivo")?
        .summary
        .competitions[&ib];
    let esperado: Vec<String> = arquivo
        .classificacao
        .iter()
        .filter_map(|&c| Some(w.clubes.get(c).ok()?.origem.as_ref()?.as_str().to_owned()))
        .collect();
    assert_eq!(final_2028, esperado);
    ate(&mut s, 2029, 5, 30)?;
    let ldc = nos_grupos(&s, "liga-dos-campeoes", 2029)?;
    assert!(final_2028[..4].iter().all(|c| ldc.contains(c)));
    assert!(na_chave(&s, "liga-europa", 0, 2029)?.contains(&final_2028[4]));
    // nenhum clube com dois jogos no mesmo dia
    let w = &s.sim_state().world;
    let mut vistos = std::collections::BTreeSet::new();
    for (_, f) in w.partidas.iter() {
        for c in [f.mandante, f.visitante] {
            assert!(vistos.insert((f.data, c)), "{:?} {c:?}", f.data);
        }
    }
    Ok(())
}

fn clube(s: &GameSession, origem: &str) -> Result<ClubId, Box<dyn Error>> {
    s.sim_state()
        .world
        .clubes
        .iter()
        .find(|(_, c)| c.origem.as_ref().is_some_and(|o| o.as_str() == origem))
        .map(|(id, _)| id)
        .ok_or_else(|| format!("sem {origem}").into())
}

/// Story 18.3: a divisão vem da liga do país e cada clube compra na janela
/// do próprio país.
#[test]
fn divisao_e_janela_de_cada_pais() -> TestResult {
    let pack = pack_multi()?;
    let s = jogo(&pack, &Recorte::default())?;
    let w = &s.sim_state().world;
    let (ib1, ib2, br) = (
        clube(&s, "ib-00")?,
        clube(&s, "ib-10")?,
        clube(&s, "riverzinho-rr")?,
    );
    assert_eq!(divisao(w, ib1), 1);
    assert_eq!(divisao(w, ib2), 2);
    let fevereiro = Date::new(2027, 2, 15)?;
    let junho = Date::new(2027, 6, 20)?;
    assert!(janela_do_clube(w, br, fevereiro) && !janela_do_clube(w, br, junho));
    assert!(!janela_do_clube(w, ib1, fevereiro) && janela_do_clube(w, ib1, junho));
    Ok(())
}

/// Story 18.4 (AD-19): 8 países ativos (o Brasil e 7 ligas europeias de 2
/// divisões de 20) avançam uma temporada em até 150 ms por dia, e o save de
/// 30 temporadas fica em até 65 MB (o da quinta mais 25 vezes o crescimento
/// dela, com o histórico já compactando). Rode com
/// `cargo test --release -p uaifoot-engine --test multi_pais -- --ignored oito`.
#[test]
#[ignore = "desempenho: so em release"]
#[expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::print_stderr
)]
fn oito_paises_um_dia_em_ate_150_ms() -> TestResult {
    let liga = |pais, prefixo, id, nome| Liga {
        pais,
        prefixo,
        id,
        nome,
    };
    let ligas = [
        IBERIA,
        liga("franconia", "fr", "liga-franconia", "Liga Franconia"),
        liga("germania", "ge", "liga-germania", "Liga Germania"),
        liga("lusitana", "lu", "liga-lusitana", "Liga Lusitana"),
        liga("argental", "ar", "liga-argental", "Liga Argental"),
        liga("uruvia", "ur", "liga-uruvia", "Liga Uruvia"),
        liga("mexara", "me", "liga-mexara", "Liga Mexara"),
    ];
    let pack = pack_com(&ligas, 20)?;
    assert_eq!(pack_countries(&pack)?.len(), 8);
    let mut s = jogo(&pack, &Recorte::default())?;
    let inicio = s.sim_state().world.data;
    let relogio = std::time::Instant::now();
    ate(&mut s, 2028, 1, 1)?;
    let dias = u64::try_from(s.sim_state().world.data.days_since(inicio))?;
    let ms_por_dia = relogio.elapsed().as_millis() / u128::from(dias.max(1));
    // o histórico guarda duas temporadas completas: o crescimento estável
    // vem depois da quarta
    let mut saves = vec![s.save()?.len()];
    for ano in 2029..=2032 {
        ate(&mut s, ano, 1, 1)?;
        saves.push(s.save()?.len());
    }
    let ultimo = saves.last().copied().unwrap_or(0);
    let passo = ultimo.saturating_sub(saves.iter().rev().nth(1).copied().unwrap_or(0));
    let trinta = ultimo + 25 * passo;
    eprintln!(
        "8 países, {} clubes de liga: {dias} dias, {ms_por_dia} ms/dia; saves por \
         temporada {:?} KB, {} MB projetados em 30",
        clubes_de_liga(&s),
        saves.iter().map(|b| b / 1024).collect::<Vec<_>>(),
        trinta / (1024 * 1024)
    );
    assert!(ms_por_dia <= 150, "{ms_por_dia} ms/dia");
    assert!(
        trinta <= 65 * 1024 * 1024,
        "{} MB em 30 temporadas",
        trinta / (1024 * 1024)
    );
    Ok(())
}

/// Item 23 de 16/12/2026: a lista "Outras competições" traz as de todos os
/// países ativos, com o país, e as continentais à parte.
#[test]
fn todas_as_competicoes_do_mundo_aparecem_com_o_pais() -> TestResult {
    let pack = pack_multi()?;
    let s = jogo(&pack, &Recorte::default())?;
    let lista = uaifoot_engine::views::world_competitions_view(s.sim_state());
    let iberica = lista
        .iter()
        .find(|c| c.nome == "Liga Ibérica")
        .ok_or("liga ibérica fora da lista")?;
    assert_eq!(iberica.pais.as_deref(), Some("Iberia"));
    assert!(!iberica.continental);
    let serie_a = lista
        .iter()
        .find(|c| c.pais.as_deref() == Some("Brasil"))
        .ok_or("nenhuma do Brasil")?;
    assert!(!serie_a.continental);
    assert!(lista.iter().any(|c| c.continental), "{lista:?}");
    Ok(())
}

/// O pack completo importado do Brasfoot (`UAIFOOT_PACK_REAL`) com só o Brasil
/// ativo. Frente LB: a Libertadores não encolhe mais para os 4 brasileiros;
/// os outros países da Conmebol geram os clubes que faltam e ela segue com 8
/// grupos de 4, oitavas, quartas, semifinal e final, jogada até o fim.
#[test]
#[ignore = "pack real fora do repo"]
fn libertadores_so_com_o_brasil_tem_8_grupos() -> TestResult {
    let pack =
        std::fs::read(std::env::var_os("UAIFOOT_PACK_REAL").ok_or("defina UAIFOOT_PACK_REAL")?)?;
    let recorte = Recorte {
        // o padrao do Novo jogo: o pais com mais clubes
        paises_ativos: vec![pack_countries(&pack)?.first().ok_or("sem paises")?.id],
        grupos_desligados: Vec::new(),
    };
    let mut s = jogo(&pack, &recorte)?;
    let (lib, _) = competicao(&s, "libertadores")?;
    let fases = s.sim_state().world.competicoes.get(lib)?.def.fases.len();
    assert_eq!(fases, 5);
    ate(&mut s, 2026, 6, 15)?;
    confere_conmebol(&s)?;
    let jogos: Vec<_> = s
        .sim_state()
        .world
        .partidas
        .iter()
        .filter(|(_, f)| f.fase.is_some_and(|f| f.competicao == lib))
        .map(|(_, f)| f.resultado.is_some())
        .collect();
    // 8 grupos de 4 em turno e returno (96), oitavas, quartas e semifinal
    // em ida e volta (28) e a final
    assert_eq!(jogos.len(), 96 + 28 + 1, "{jogos:?}");
    assert!(jogos.iter().all(|&jogado| jogado));
    Ok(())
}

/// O pack completo do Brasfoot (`UAIFOOT_PACK_REAL`) com só o Brasil ativo: a
/// Copa do Brasil, que a base não descreve, é jogada inteira na temporada (64
/// clubes, 63 jogos) sem clube com dois jogos no mesmo dia.
#[test]
#[ignore = "pack real fora do repo"]
fn copa_nacional_do_brasfoot_e_jogada() -> TestResult {
    let pack =
        std::fs::read(std::env::var_os("UAIFOOT_PACK_REAL").ok_or("defina UAIFOOT_PACK_REAL")?)?;
    let recorte = Recorte {
        paises_ativos: vec![pack_countries(&pack)?.first().ok_or("sem paises")?.id],
        grupos_desligados: Vec::new(),
    };
    let mut s = jogo(&pack, &recorte)?;
    let (copa, _) = competicao(&s, "bra-copa")?;
    ate(&mut s, 2026, 12, 20)?;
    let w = &s.sim_state().world;
    let jogos: Vec<_> = w
        .partidas
        .iter()
        .filter(|(_, f)| f.fase.is_some_and(|f| f.competicao == copa))
        .map(|(_, f)| f.resultado.is_some())
        .collect();
    assert_eq!(jogos.len(), 63);
    assert!(jogos.iter().all(|&jogado| jogado));
    let mut vistos = std::collections::BTreeSet::new();
    for (_, f) in w.partidas.iter() {
        for c in [f.mandante, f.visitante] {
            assert!(vistos.insert((f.data, c)), "{:?} {c:?}", f.data);
        }
    }
    // a virada renova a copa pelas tabelas finais das divisoes
    ate(&mut s, 2027, 2, 1)?;
    let (_, participantes) = competicao(&s, "bra-copa")?;
    assert_eq!(participantes.len(), 64);
    // a supercopa de 2026 (os 2 primeiros do pack) e a de 2027 (campeoes)
    assert_eq!(jogados(&s, "bra-supercopa")?, (2, 2));
    Ok(())
}

/// Jogos da competicao `id` e quantos deles ja tem resultado.
fn jogados(s: &GameSession, id: &str) -> Result<(usize, usize), Box<dyn Error>> {
    let (cid, _) = competicao(s, id)?;
    let jogos: Vec<bool> = s
        .sim_state()
        .world
        .partidas
        .iter()
        .filter(|(_, f)| f.fase.is_some_and(|f| f.competicao == cid))
        .map(|(_, f)| f.resultado.is_some())
        .collect();
    Ok((jogos.len(), jogos.iter().filter(|&&j| j).count()))
}

/// O pack completo do Brasfoot com a Inglaterra ativa: a copa e a supercopa
/// seguem a temporada europeia (virada em 30/06). A copa de 2025/26 ja estava
/// em andamento no comeco do jogo; a de 2026/27 e jogada inteira, e a
/// supercopa de agosto de 2026 tambem.
#[test]
#[ignore = "pack real fora do repo"]
fn copa_europeia_do_brasfoot_e_jogada() -> TestResult {
    let pack =
        std::fs::read(std::env::var_os("UAIFOOT_PACK_REAL").ok_or("defina UAIFOOT_PACK_REAL")?)?;
    let recorte = Recorte {
        paises_ativos: vec![pais(&pack, "Inglaterra")?],
        grupos_desligados: Vec::new(),
    };
    let mut s = jogo(&pack, &recorte)?;
    ate(&mut s, 2027, 6, 1)?;
    let (_, participantes) = competicao(&s, "ing-copa")?;
    let (jogos, feitos) = jogados(&s, "ing-copa")?;
    assert!(feitos >= participantes.len() - 1);
    assert_eq!(jogos, feitos);
    let (jogos, feitos) = jogados(&s, "ing-supercopa")?;
    assert!(feitos >= 1 && jogos == feitos);
    Ok(())
}

/// O pack completo do Brasfoot com Brasil, Argentina, Inglaterra e Espanha
/// ativos: as continentais principais e as seguintes (Sul-Americana, Liga
/// Europa e Conferência) encolhem para as vagas das 4 ligas, e as decisões
/// entre campeões (Recopa, Supercopa Europeia e Mundial) são jogadas em 2026.
#[test]
#[ignore = "pack real fora do repo"]
fn continentais_do_brasfoot_sao_jogadas() -> TestResult {
    let pack =
        std::fs::read(std::env::var_os("UAIFOOT_PACK_REAL").ok_or("defina UAIFOOT_PACK_REAL")?)?;
    let mut paises_ativos = Vec::new();
    for nome in ["Brasil", "Argentina", "Inglaterra", "Espanha"] {
        paises_ativos.push(pais(&pack, nome)?);
    }
    paises_ativos.sort();
    let recorte = Recorte {
        paises_ativos,
        grupos_desligados: Vec::new(),
    };
    let mut s = jogo(&pack, &recorte)?;
    ate(&mut s, 2026, 12, 31)?;
    for id in [
        "libertadores",
        "sul-americana",
        "liga-dos-campeoes",
        "liga-europa",
        "liga-conferencia",
        "recopa-sul-americana",
        "supercopa-europeia",
        "mundial-de-clubes",
    ] {
        let (jogos, feitos) = jogados(&s, id)?;
        assert!(
            jogos > 0 && jogos == feitos,
            "{id}: {jogos} jogos, {feitos} feitos"
        );
    }
    let mut vistos = std::collections::BTreeSet::new();
    for (_, f) in s.sim_state().world.partidas.iter() {
        for c in [f.mandante, f.visitante] {
            assert!(vistos.insert((f.data, c)), "{:?} {c:?}", f.data);
        }
    }
    Ok(())
}

/// Nenhum clube (nem seleção) com dois jogos no mesmo dia.
fn um_jogo_por_dia(s: &GameSession) -> TestResult {
    let mut vistos = std::collections::BTreeSet::new();
    for (_, f) in s.sim_state().world.partidas.iter() {
        for c in [f.mandante, f.visitante] {
            if !vistos.insert((f.data, c)) {
                return Err(format!("{c:?} com dois jogos em {:?}", f.data).into());
            }
        }
    }
    Ok(())
}

/// O pack completo do Brasfoot (`UAIFOOT_PACK_REAL`) com só o Brasil ativo: a
/// Copa do Nordeste, a Copa Verde e o Rio-São Paulo, montados dos estaduais,
/// são jogados até o fim em 2026, e a virada os renova pelos estaduais.
#[test]
#[ignore = "pack real fora do repo"]
fn regionais_do_brasfoot_sao_jogadas() -> TestResult {
    let pack =
        std::fs::read(std::env::var_os("UAIFOOT_PACK_REAL").ok_or("defina UAIFOOT_PACK_REAL")?)?;
    let recorte = Recorte {
        paises_ativos: vec![pais(&pack, "Brasil")?],
        grupos_desligados: Vec::new(),
    };
    let mut s = jogo(&pack, &recorte)?;
    ate(&mut s, 2026, 12, 20)?;
    for id in ["copa-do-nordeste", "copa-verde", "rio-sao-paulo"] {
        let (jogos, feitos) = jogados(&s, id)?;
        assert!(
            jogos > 0 && jogos == feitos,
            "{id}: {jogos} jogos, {feitos} feitos"
        );
    }
    um_jogo_por_dia(&s)?;
    ate(&mut s, 2027, 1, 5)?;
    let (_, participantes) = competicao(&s, "copa-do-nordeste")?;
    assert_eq!(participantes.len(), 20);
    Ok(())
}

/// As competicoes de selecoes de 2026 no pack completo do Brasfoot: as
/// eliminatorias de cada confederacao, a Copa do Mundo e as Ligas das Nacoes.
const SELECOES_2026: [&str; 9] = [
    "eliminatorias-uefa-2026",
    "eliminatorias-caf-2026",
    "eliminatorias-conmebol-2026",
    "eliminatorias-afc-2026",
    "eliminatorias-concacaf-2026",
    "eliminatorias-ofc-2026",
    "copa-do-mundo-2026",
    "liga-das-nacoes-2026",
    "liga-das-nacoes-concacaf-2026",
];

/// Joga 2026 com os `paises` ativos e confere que as [`SELECOES_2026`] vão
/// até o fim (a Copa com os 63 jogos de 32 seleções), sem clube nem seleção
/// com dois jogos no mesmo dia. Devolve a sessao em 31/12/2026.
fn selecoes_jogadas_em_2026(paises: &[&str]) -> Result<GameSession, Box<dyn Error>> {
    let pack =
        std::fs::read(std::env::var_os("UAIFOOT_PACK_REAL").ok_or("defina UAIFOOT_PACK_REAL")?)?;
    let mut paises_ativos = Vec::new();
    for nome in paises {
        paises_ativos.push(pais(&pack, nome)?);
    }
    paises_ativos.sort();
    let recorte = Recorte {
        paises_ativos,
        grupos_desligados: Vec::new(),
    };
    let mut s = jogo(&pack, &recorte)?;
    ate(&mut s, 2026, 12, 31)?;
    for id in SELECOES_2026 {
        let (jogos, feitos) = jogados(&s, id)?;
        assert!(
            jogos > 0 && jogos == feitos,
            "{id}: {jogos} jogos, {feitos} feitos"
        );
    }
    assert_eq!(jogados(&s, "copa-do-mundo-2026")?, (63, 63));
    um_jogo_por_dia(&s)?;
    Ok(s)
}

/// Só o Brasil ativo: as seleções dos outros 223 países jogam com o elenco
/// gerado no `new_game` (a geração do pack). A virada passa as séries para
/// as edições de 2027: a Copa da África e a da Ásia, em janeiro e
/// fevereiro, são jogadas até o fim.
#[test]
#[ignore = "pack real fora do repo"]
fn selecoes_do_brasfoot_so_com_o_brasil() -> TestResult {
    let mut s = selecoes_jogadas_em_2026(&["Brasil"])?;
    ate(&mut s, 2027, 2, 20)?;
    for id in ["copa-da-africa-2027", "copa-da-asia-2027"] {
        assert_eq!(jogados(&s, id)?, (31, 31), "{id}");
    }
    um_jogo_por_dia(&s)
}

/// Brasil, Argentina, Inglaterra e Espanha ativos.
#[test]
#[ignore = "pack real fora do repo"]
fn selecoes_do_brasfoot_com_quatro_paises() -> TestResult {
    selecoes_jogadas_em_2026(&["Brasil", "Argentina", "Inglaterra", "Espanha"]).map(drop)
}

/// Perf item I: o Novo jogo valida o pack uma vez. O `Pack` aberto lista os
/// países e é repassado ao motor (`new_game_do_pack`): só uma validação
/// existe no caminho, porque o `Pack` só sai dela. O jogo criado assim é o
/// mesmo (hash de conteúdo do save) do caminho antigo, que validava os bytes
/// de novo em `pack_countries` e em `new_game_recortado`.
#[test]
fn pack_validado_uma_vez_cria_o_mesmo_jogo() -> TestResult {
    let bytes = pack_multi()?;
    let primeiro = |p: Vec<uaifoot_engine::novo_jogo::PaisDoPack>| -> Result<Recorte, String> {
        Ok(Recorte {
            paises_ativos: vec![p.first().ok_or("sem paises")?.id],
            grupos_desligados: Vec::new(),
        })
    };
    let antigo = jogo(&bytes, &primeiro(pack_countries(&bytes)?)?)?;

    let pack = uaifoot_engine::abrir_pack(&bytes[..])?;
    let recorte = primeiro(uaifoot_engine::novo_jogo::pack_do_assistente_de(&pack)?.countries)?;
    let fixas = FixedSaveOptions {
        pack_id: String::new(),
        seed: 7,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    let novo = uaifoot_engine::new_game_do_pack(
        pack,
        7,
        fixas,
        "padrao",
        ficha(NationId(0)),
        DifficultyPreset::Classico,
        &recorte,
    )?;
    assert_eq!(novo.content_hash()?, antigo.content_hash()?);
    Ok(())
}

/// Item G (Docs/plano-perf-pack-full.md): ao longo de um ano e meio, com a
/// virada da Ibéria em junho e a do Brasil em dezembro, a agenda que a abertura
/// do dia lê (do cache do mundo) é sempre a remontada do zero.
#[test]
fn agenda_em_cache_e_a_remontada_em_todo_dia() -> TestResult {
    let pack = pack_multi()?;
    let recorte = Recorte {
        paises_ativos: Vec::new(),
        grupos_desligados: vec![
            GrupoCompeticao::Estaduais,
            GrupoCompeticao::Continentais,
            GrupoCompeticao::Selecoes,
        ],
    };
    let mut s = jogo(&pack, &recorte)?;
    let fim = Date::new(2028, 1, 3)?;
    let mut com_cache = 0;
    while s.sim_state().world.data < fim {
        s.advance()?;
        let w = &s.sim_state().world;
        let temporadas: Vec<u16> = w.agendas.temporadas().collect();
        com_cache += usize::from(!temporadas.is_empty());
        for t in temporadas {
            let hoje = |d: &uaifoot_core::rules::CompetitionDef| {
                uaifoot_core::competitions::temporada_em(d, w.data) == t
            };
            let remontada = uaifoot_core::competitions::agenda_filtrada(w, t, hoje);
            let lida = uaifoot_core::agenda_da_temporada(w, t);
            assert_eq!(lida.map(|a| a.into_owned()), remontada, "{:?} {t}", w.data);
        }
    }
    assert!(
        com_cache > 300,
        "cache vazio em quase todo dia: {com_cache}"
    );
    Ok(())
}

/// Frente LB: a Libertadores e a Sul-Americana jogadas ate o fim seguem o
/// regulamento: 8 grupos de 4 sem dois do mesmo pais quando o pais tem ate
/// um clube por grupo, os 3os da Libertadores nos playoffs da Sul-Americana
/// contra os 2os dela, oitavas, quartas e semifinal em ida e volta e a final
/// em jogo unico. Com `--nocapture`, imprime os grupos e o mata-mata.
// o relatorio dos grupos e do mata-mata vai ao stderr, como no teste de
// desempenho acima
#[expect(clippy::print_stderr)]
fn confere_conmebol(s: &GameSession) -> TestResult {
    let w = &s.sim_state().world;
    let nome = |c: uaifoot_engine::ClubId| -> String {
        w.clubes
            .get(c)
            .ok()
            .and_then(|k| w.nomes.get(k.nome).ok())
            .unwrap_or("?")
            .to_owned()
    };
    let mut grupos_da_lib = Vec::new();
    for id in ["libertadores", "sul-americana"] {
        let (jogos, feitos) = jogados(s, id)?;
        assert!(
            jogos > 0 && jogos == feitos,
            "{id}: {jogos} jogos, {feitos} feitos"
        );
        let (competicao, _) = competicao(s, id)?;
        let def = &w.competicoes.get(competicao)?.def;
        let fase = |fase| uaifoot_engine::FaseId { competicao, fase };
        let liga = w.ligas.get(&fase(0)).ok_or("sem grupos")?;
        assert_eq!(liga.grupos.len(), 8, "{id}");
        assert!(liga.grupos.iter().all(|g| g.len() == 4), "{id}");
        let mut por_pais = std::collections::BTreeMap::new();
        for &c in &liga.clubes {
            *por_pais.entry(w.clubes.get(c)?.pais).or_insert(0usize) += 1;
        }
        eprintln!("== {id}");
        for (k, grupo) in liga.grupos.iter().enumerate() {
            let mut no_grupo = std::collections::BTreeMap::new();
            for &c in grupo {
                let pais = w.clubes.get(c)?.pais;
                *no_grupo.entry(pais).or_insert(0usize) += 1;
            }
            for (pais, n) in no_grupo {
                let teto = por_pais.get(&pais).copied().unwrap_or(0).div_ceil(8);
                assert!(n <= teto, "{id}: {n} do mesmo pais num grupo");
            }
            let nomes: Vec<String> = grupo.iter().map(|&c| nome(c)).collect();
            eprintln!("grupo {}: {}", char::from(b'A' + k as u8), nomes.join(", "));
        }
        // o mata-mata: cada fase depois dos grupos, com os confrontos
        for k in 1..def.fases.len() {
            let f = u16::try_from(k)?;
            let chave = w.chaves.get(&fase(f)).ok_or("sem chave")?;
            let jogos_por_confronto = def.fases[k]
                .eliminatoria()
                .map_or(0, |(e, _)| e.jogos.jogos());
            let final_ = k == def.fases.len() - 1;
            assert_eq!(
                jogos_por_confronto,
                if final_ { 1 } else { 2 },
                "{id} fase {k}"
            );
            let rodada = chave.rodadas.first().ok_or("sem rodada")?;
            let confrontos: Vec<String> = rodada
                .iter()
                .map(|c| {
                    let [a, b] = c.clubes;
                    let v = c.vencedor.map(nome).unwrap_or_default();
                    format!("{} x {} ({v})", nome(a), nome(b))
                })
                .collect();
            eprintln!(
                "fase {k} ({} clubes): {}",
                chave.clubes.len(),
                confrontos.join("; ")
            );
        }
        if id == "libertadores" {
            grupos_da_lib = liga.grupos.clone();
        } else {
            // os 8 3os dos grupos da Libertadores estao nos playoffs
            let playoffs = &w.chaves.get(&fase(1)).ok_or("sem playoffs")?.clubes;
            let terceiros = playoffs
                .iter()
                .filter(|c| grupos_da_lib.iter().any(|g| g.contains(c)))
                .count();
            assert_eq!((playoffs.len(), terceiros), (16, 8));
        }
    }
    Ok(())
}

/// Frente SD: o `brasfoot-bra` (`UAIFOOT_PACK_BRA`, `data-builder brasfoot
/// --countries BRA`) poe clubes reais da base nas vagas estrangeiras da
/// Libertadores e da Sul-Americana; as duas seguem o regulamento
/// ([`confere_conmebol`]) e sao jogadas ate o fim em 2026.
#[test]
#[ignore = "pack real fora do repo"]
fn continentais_do_brasfoot_bra_tem_clubes_reais() -> TestResult {
    let pack =
        std::fs::read(std::env::var_os("UAIFOOT_PACK_BRA").ok_or("defina UAIFOOT_PACK_BRA")?)?;
    let mut s = jogo(&pack, &Recorte::default())?;
    ate(&mut s, 2026, 12, 31)?;
    confere_conmebol(&s)?;
    let w = &s.sim_state().world;
    for id in ["libertadores", "sul-americana"] {
        let (competicao, _) = competicao(&s, id)?;
        let fase = uaifoot_engine::FaseId {
            competicao,
            fase: 0,
        };
        let liga = w.ligas.get(&fase).ok_or("sem grupos")?;
        // os estrangeiros sao os clubes reais da base, nenhum gerado
        let estrangeiros: Vec<&str> = liga
            .clubes
            .iter()
            .filter(|c| w.clubes_estrangeiros.contains(c))
            .filter_map(|&c| Some(w.clubes.get(c).ok()?.origem.as_ref()?.as_str()))
            .collect();
        assert!(!estrangeiros.is_empty(), "{id}");
        assert!(
            estrangeiros.iter().all(|o| !o.starts_with("ext-")),
            "{id}: {estrangeiros:?}"
        );
    }
    um_jogo_por_dia(&s)
}

/// Frente LB: o pack dos dados reais (`UAIFOOT_PACK_REAIS`, `data-builder
/// build --paises BRA`) so tem o Brasil; a Libertadores era um mata-mata de
/// 4 e agora tem 8 grupos de 4 com os gerados dos outros paises da Conmebol.
#[test]
#[ignore = "pack real fora do repo"]
fn continentais_dos_dados_reais_tem_8_grupos() -> TestResult {
    let pack =
        std::fs::read(std::env::var_os("UAIFOOT_PACK_REAIS").ok_or("defina UAIFOOT_PACK_REAIS")?)?;
    let mut s = jogo(&pack, &Recorte::default())?;
    let ano = i32::from(s.sim_state().world.season);
    ate(&mut s, ano, 12, 20)?;
    confere_conmebol(&s)?;
    um_jogo_por_dia(&s)
}

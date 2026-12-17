//! Calendario sem buracos (frente CA, 16/12/2026): o usuario via o clube
//! passar meses sem jogo no Brasileiro. Joga uma temporada inteira e mede o
//! maior intervalo entre jogos de cada clube, por competicao e por divisao.

// o teste le os fontes do pack e imprime o relatorio
#![allow(
    clippy::disallowed_types,
    clippy::disallowed_methods,
    clippy::print_stdout
)]

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::path::Path;

use uaifoot_engine::{
    ClubId, Date, FixedSaveOptions, GameSession, ModoJogo, PackFiles, build_pack, new_game,
};

type TestResult = Result<(), Box<dyn Error>>;

fn read_dir(dir: &Path, prefix: &str, files: &mut PackFiles) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let name = format!("{prefix}{name}");
        if entry.file_type()?.is_dir() {
            read_dir(&entry.path(), &format!("{name}/"), files)?;
        } else {
            files.insert(name, fs::read(entry.path())?);
        }
    }
    Ok(())
}

/// O pack de uma pasta de fontes ou de um `.uaipack` pronto.
fn pack(caminho: &Path) -> Result<Vec<u8>, Box<dyn Error>> {
    if !caminho.is_dir() {
        return Ok(fs::read(caminho)?);
    }
    let mut files = PackFiles::new();
    read_dir(caminho, "", &mut files)?;
    Ok(build_pack(&files)?.0)
}

fn sessao(caminho: &Path) -> Result<GameSession, Box<dyn Error>> {
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: 42,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    Ok(new_game(&pack(caminho)?, 42, options)?)
}

/// Um jogo oficial jogado: a data, a competicao (`id` do pack) e os dois clubes.
type Jogo = (Date, String, [ClubId; 2]);

/// Joga do inicio ate o fim da temporada `alvo` (a primeira cheia: a do
/// pack, se ele abre em janeiro) e devolve os jogos de competicao dela.
fn temporada(caminho: &Path) -> Result<(u16, Vec<Jogo>, GameSession), Box<dyn Error>> {
    let mut session = sessao(caminho)?;
    let inicio = session.sim_state().world.data;
    // um pack que abre no fim do ano mede a temporada seguinte, a primeira
    // inteira
    let alvo = session.sim_state().world.season + u16::from(inicio.month() > 2);
    let mut jogos = BTreeMap::new();
    loop {
        let world = &session.sim_state().world;
        if world.season > alvo {
            break;
        }
        let hoje = world.data;
        session.advance()?.fechado()?;
        let world = &session.sim_state().world;
        for (id, f) in world.partidas.iter() {
            if f.data == hoje && f.resultado.is_some() && f.data.year() == i32::from(alvo) {
                let Some(fase) = f.fase else { continue };
                let comp = world.competicoes.get(fase.competicao)?.def.id.clone();
                jogos.insert(id, (f.data, comp, [f.mandante, f.visitante]));
            }
        }
    }
    Ok((alvo, jogos.into_values().collect(), session))
}

/// O maior intervalo em dias entre datas seguidas e onde ele cai.
fn maior_buraco(datas: &BTreeSet<Date>) -> Option<(i32, Date, Date)> {
    datas
        .iter()
        .zip(datas.iter().skip(1))
        .map(|(&a, &b)| (b.days_since(a), a, b))
        .max_by_key(|x| x.0)
}

fn fmt(d: Date) -> String {
    let (_, m, dia) = d.ymd();
    format!("{dia:02}/{m:02}")
}

/// O grupo de competicao para o relatorio: as series pelo prefixo, os
/// estaduais juntos.
fn grupo(comp: &str) -> String {
    for serie in ["serie-a", "serie-b", "serie-c", "serie-d"] {
        if comp.starts_with(serie) {
            return serie.to_owned();
        }
    }
    if comp.starts_with("estadual") {
        return "estaduais".to_owned();
    }
    comp.to_owned()
}

/// Por grupo: o maior buraco de um clube entre dois jogos do proprio grupo, e
/// o maior buraco de um clube (contando todas as competicoes) entre o
/// primeiro e o ultimo jogo do grupo.
#[derive(Debug, Default)]
struct Medida {
    jogos: usize,
    primeira: Option<Date>,
    ultima: Option<Date>,
    por_mes: [usize; 12],
    no_grupo: Option<(i32, Date, Date, ClubId)>,
    no_total: Option<(i32, Date, Date, ClubId)>,
    /// O maior `(dias de 1/1 ao primeiro jogo, dias do ultimo jogo a 31/12)`.
    pontas: (i32, i32),
}

fn medir(jogos: &[Jogo]) -> BTreeMap<String, Medida> {
    let mut todas: BTreeMap<ClubId, BTreeSet<Date>> = BTreeMap::new();
    let mut por_grupo: BTreeMap<String, BTreeMap<ClubId, BTreeSet<Date>>> = BTreeMap::new();
    let mut medidas: BTreeMap<String, Medida> = BTreeMap::new();
    for (data, comp, clubes) in jogos {
        let g = grupo(comp);
        let m = medidas.entry(g.clone()).or_default();
        m.jogos += 1;
        m.primeira = Some(m.primeira.map_or(*data, |p| p.min(*data)));
        m.ultima = Some(m.ultima.map_or(*data, |u| u.max(*data)));
        m.por_mes[usize::from(data.month() - 1)] += 1;
        for &c in clubes {
            todas.entry(c).or_default().insert(*data);
            por_grupo
                .entry(g.clone())
                .or_default()
                .entry(c)
                .or_default()
                .insert(*data);
        }
    }
    for (g, clubes) in &por_grupo {
        let m = medidas.entry(g.clone()).or_default();
        for (&c, datas) in clubes {
            if let Some((n, a, b)) = maior_buraco(datas)
                && m.no_grupo.is_none_or(|x| n > x.0)
            {
                m.no_grupo = Some((n, a, b, c));
            }
            let total = &todas[&c];
            if let Some((n, a, b)) = maior_buraco(total)
                && m.no_total.is_none_or(|x| n > x.0)
            {
                m.no_total = Some((n, a, b, c));
            }
            // as pontas do ano: de 1/1 ao primeiro jogo e do ultimo a 31/12
            if let (Some(&p), Some(&u)) = (total.first(), total.last()) {
                let ano = |d: Date, m, dia| Date::new(d.year(), m, dia).map_or(0, |x| x.days());
                m.pontas.0 = m.pontas.0.max(p.days() - ano(p, 1, 1));
                m.pontas.1 = m.pontas.1.max(ano(u, 12, 31) - u.days());
            }
        }
    }
    medidas
}

fn relatorio(nome: &str, ano: u16, medidas: &BTreeMap<String, Medida>) {
    println!("== {nome}: temporada {ano}");
    for (g, m) in medidas {
        let b = |x: Option<(i32, Date, Date, ClubId)>| {
            x.map_or("-".to_owned(), |(n, a, b, c)| {
                format!("{n}d ({}-{}, clube {})", fmt(a), fmt(b), c.0)
            })
        };
        println!(
            "{g:24} {:4} jogos {}..{} grupo {} total {} pontas {:?} meses {:?}",
            m.jogos,
            m.primeira.map(fmt).unwrap_or_default(),
            m.ultima.map(fmt).unwrap_or_default(),
            b(m.no_grupo),
            b(m.no_total),
            m.pontas,
            m.por_mes
        );
    }
}

/// Mede os packs de `UAIFOOT_PACKS` (caminhos separados por `:`) e imprime o
/// relatorio. Lento: `cargo test --release -p uaifoot-engine --test
/// agenda_buracos -- --ignored --nocapture`.
#[test]
#[ignore = "mede packs de fora do repositorio; rodado a mao"]
fn relatorio_dos_packs() -> TestResult {
    let packs = std::env::var("UAIFOOT_PACKS").unwrap_or_default();
    for caminho in packs.split(':').filter(|p| !p.is_empty()) {
        let (ano, jogos, _) = temporada(Path::new(caminho))?;
        relatorio(caminho, ano, &medir(&jogos));
    }
    Ok(())
}

/// Limite do intervalo entre jogos de um clube das divisoes nacionais, em
/// dias: 3 semanas. Na tabela da Serie A de 2025 da CBF as rodadas sao
/// semanais (fim de semana e, nas datas apertadas, meio de semana) e as
/// pausas fora do Mundial de Clubes ficam nas Datas FIFA, de ate 2 semanas.
const LIMITE_DIAS: i32 = 21;

/// Os packs de teste versionados, sem rede.
const PACKS: [&str; 2] = ["data/sample", "data/mini"];

fn raiz(pack: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(pack)
}

/// A agenda da primeira temporada inteira do pack, com as definicoes.
fn agenda(pack: &str) -> Result<(uaifoot_core::Agenda, GameSession), Box<dyn Error>> {
    let s = sessao(&raiz(pack))?;
    let w = &s.sim_state().world;
    let ano = w.season + u16::from(w.data.month() > 2);
    Ok((uaifoot_core::agenda_do_mundo(w, ano)?, s))
}

/// `(id, e estadual?, e divisao nacional?)` das competicoes do pack.
fn tipos(s: &GameSession) -> Vec<(String, bool, bool)> {
    let w = &s.sim_state().world;
    w.competicoes
        .iter()
        .map(|(_, c)| {
            let d = &c.def;
            let uf = d.estado.as_ref().is_some_and(|e| e.len() == 2);
            (d.id.clone(), uf, d.estado.is_none() && d.divisao.is_some())
        })
        .collect()
}

/// As datas de cada fase de `id`, em ordem.
fn datas_de(agenda: &uaifoot_core::Agenda, id: &str) -> Vec<Date> {
    let mut d: Vec<Date> = agenda
        .iter()
        .filter(|((c, _), _)| c == id)
        .flat_map(|(_, f)| f.datas.iter().copied())
        .collect();
    d.sort();
    d
}

/// Frente CA: nenhum clube de divisao nacional passa mais de 3 semanas sem
/// jogo entre a primeira e a ultima data da divisao, contando todas as fases
/// que ele pode disputar (no mata-mata, enquanto vivo).
#[test]
fn clube_de_divisao_nacional_nao_fica_tres_semanas_parado() -> TestResult {
    for pack in PACKS {
        let (agenda, s) = agenda(pack)?;
        for (id, _, nacional) in tipos(&s) {
            let datas = datas_de(&agenda, &id);
            let (Some(&de), Some(&ate), true) = (datas.first(), datas.last(), nacional) else {
                continue;
            };
            let clubes = agenda
                .get(&(id.clone(), 0))
                .map(|f| f.clubes.clone())
                .unwrap_or_default();
            for clube in &clubes {
                let suas: BTreeSet<Date> = agenda
                    .values()
                    .filter(|f| f.clubes.contains(clube))
                    .flat_map(|f| f.datas.iter().copied())
                    .filter(|d| (de..=ate).contains(d))
                    .collect();
                let maior = maior_buraco(&suas).map_or(0, |b| b.0);
                assert!(maior <= LIMITE_DIAS, "{pack} {id} {clube}: {maior} dias");
            }
        }
    }
    Ok(())
}

/// Regra do usuario (16/12/2026): em cada pack, a ultima data de cada
/// estadual vem antes da primeira de cada serie nacional.
#[test]
fn estadual_termina_antes_do_brasileiro_nos_packs() -> TestResult {
    for pack in PACKS {
        let (agenda, s) = agenda(pack)?;
        let tipos = tipos(&s);
        let fim_estaduais = tipos
            .iter()
            .filter(|t| t.1)
            .filter_map(|t| datas_de(&agenda, &t.0).last().copied())
            .max();
        for (id, ..) in tipos.iter().filter(|t| t.2) {
            let inicio = datas_de(&agenda, id).first().copied();
            assert!(
                fim_estaduais.is_none() || inicio.is_none() || fim_estaduais < inicio,
                "{pack} {id}: {fim_estaduais:?} >= {inicio:?}"
            );
        }
    }
    Ok(())
}

/// A Serie A do pack de amostra ocupa a janela real: abre entre meados de
/// marco e abril e vai ate dezembro (Serie A de 2025: 29/03 a 07/12, CBF), e
/// as divisoes saem com o nome do Brasileiro.
#[test]
fn brasileiro_ocupa_a_janela_real_com_o_nome_certo() -> TestResult {
    let (agenda, s) = agenda("data/sample")?;
    let d = datas_de(&agenda, "serie-a");
    let (Some(&inicio), Some(&fim)) = (d.first(), d.last()) else {
        return Err("serie-a sem datas".into());
    };
    assert!((3..=4).contains(&inicio.month()), "{inicio:?}");
    assert!(fim.month() == 12, "{fim:?}");
    let w = &s.sim_state().world;
    for (_, c) in w
        .competicoes
        .iter()
        // frente SB: as ligas dos clubes estrangeiros sem liga tem divisao
        // (a 5) e nao sao do Brasileiro
        .filter(|(_, c)| c.def.divisao.is_some() && !c.def.id.starts_with("liga-ext-"))
    {
        assert!(
            c.def.nome.starts_with("Brasileiro Série "),
            "{}",
            c.def.nome
        );
    }
    Ok(())
}

/// Frente FC com a base real: joga 2 temporadas do pack do Brasfoot
/// (`UAIFOOT_PACK_FC`, padrao `~/Downloads/Brasfoot/uaipacks/brasfoot-fc.uaipack`,
/// gerado fora do repositorio por `data-builder brasfoot`) e confere que cada
/// clube do Paulista faz 12 jogos na fase de grupos (contra os 3 outros
/// grupos) e que o playoff do Championship decide o acesso: o campeao sobe na
/// virada inglesa e o vice fica. Lento: `cargo test --release -p
/// uaifoot-engine --test agenda_buracos -- --ignored formatos_fc --nocapture`.
#[test]
#[ignore = "joga a base real do Brasfoot, de fora do repositorio; rodado a mao"]
fn formatos_fc_na_base_real() -> TestResult {
    use uaifoot_core::{CompetitionId, FaseId};
    let caminho = std::env::var("UAIFOOT_PACK_FC").unwrap_or_else(|_| {
        let home = std::env::var("HOME").unwrap_or_default();
        format!("{home}/Downloads/Brasfoot/uaipacks/brasfoot-fc.uaipack")
    });
    let mut session = sessao(Path::new(&caminho))?;
    let id_de = |s: &GameSession, id: &str| -> Result<CompetitionId, Box<dyn Error>> {
        Ok(s.sim_state()
            .world
            .competicoes
            .iter()
            .find(|(_, c)| c.def.id == id)
            .map(|(cid, _)| cid)
            .ok_or_else(|| format!("sem {id}"))?)
    };
    let (sp, ing1, ing2) = (
        id_de(&session, "estadual-sp")?,
        id_de(&session, "ing-div-1")?,
        id_de(&session, "ing-div-2")?,
    );
    let final_ing = FaseId {
        competicao: ing2,
        fase: u16::try_from(
            session
                .sim_state()
                .world
                .competicoes
                .get(ing2)?
                .def
                .fases
                .len()
                - 1,
        )?,
    };
    let fim = session.sim_state().world.season + 2;
    // jogos do Paulista na fase de grupos, por temporada e clube
    let mut paulista: BTreeMap<(u16, ClubId), usize> = BTreeMap::new();
    let fase_sp = Some(FaseId {
        competicao: sp,
        fase: 0,
    });
    // a final do playoff do Championship ja decidida, com a elite de entao:
    // `(temporada, campeao, vice, elite)`, ate a virada inglesa a renovar
    let mut pendente: Option<(u16, ClubId, ClubId, Vec<String>)> = None;
    let mut conferidos = 0;
    while session.sim_state().world.season < fim {
        let hoje = session.sim_state().world.data;
        session.advance()?.fechado()?;
        let w = &session.sim_state().world;
        for (_, f) in w.partidas.iter() {
            if f.data == hoje && f.resultado.is_some() && f.fase == fase_sp {
                for c in [f.mandante, f.visitante] {
                    *paulista.entry((w.season, c)).or_default() += 1;
                }
            }
        }
        let parts = |id| w.competicoes.get(id).map(|c| c.def.participantes.clone());
        let origem = |c: ClubId| -> Result<String, Box<dyn Error>> {
            let o = w.clubes.get(c)?.origem.as_ref().ok_or("clube sem origem")?;
            Ok(o.as_str().to_owned())
        };
        if let Some((temporada, campeao, vice, elite)) = &pendente {
            let (nova, segunda) = (parts(ing1)?, parts(ing2)?);
            if nova != *elite {
                let (campeao, vice) = (origem(*campeao)?, origem(*vice)?);
                println!("Championship {temporada}: playoff {campeao} sobe, {vice} fica");
                assert!(nova.contains(&campeao), "{campeao} venceu e nao subiu");
                assert!(segunda.contains(&vice), "{vice} perdeu e nao ficou");
                conferidos += 1;
                pendente = None;
            }
        }
        if let Some(chave) = w.chaves.get(&final_ing)
            && let Some(c) = chave.rodadas.last().and_then(|r| r.first())
            && let Some(v) = c.vencedor
            && pendente.is_none()
            && conferidos == 0
        {
            let vice = c.clubes.into_iter().find(|&x| x != v).ok_or("sem vice")?;
            pendente = Some((chave.temporada, v, vice, parts(ing1)?));
        }
    }
    assert!(!paulista.is_empty(), "o Paulista nao jogou");
    for ((temporada, clube), jogos) in &paulista {
        assert_eq!(*jogos, 12, "Paulista {temporada}: clube {}", clube.0);
    }
    println!(
        "Paulista: {} (temporada, clube) com 12 jogos",
        paulista.len()
    );
    assert_eq!(
        conferidos, 1,
        "o playoff do Championship nao decidiu um acesso"
    );
    Ok(())
}

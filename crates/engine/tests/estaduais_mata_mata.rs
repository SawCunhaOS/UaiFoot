//! Estaduais com mata-mata (frente C1, item 15 de 16/12/2026): o usuario nao
//! via as fases de mata-mata dos estaduais. Joga a primeira temporada inteira
//! e confere, em cada estadual com fase eliminatoria, que a chave abriu com
//! todas as rodadas, que cada confronto tem vencedor e que o encerramento
//! sai no dia da final, com o vencedor dela, ja na sala de trofeus.

// o teste le os fontes do pack e imprime o relatorio
#![allow(
    clippy::disallowed_types,
    clippy::disallowed_methods,
    clippy::print_stdout
)]

use std::error::Error;
use std::fs;
use std::path::Path;

use uaifoot_engine::views::club_trophy_room_view;
use uaifoot_engine::{
    FaseId, FixedSaveOptions, GameEventKind, GameSession, ModoJogo, PackFiles, StageDef,
    build_pack, new_game,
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

fn sessao(caminho: &Path) -> Result<GameSession, Box<dyn Error>> {
    let bytes = if caminho.is_dir() {
        let mut files = PackFiles::new();
        read_dir(caminho, "", &mut files)?;
        build_pack(&files)?.0
    } else {
        fs::read(caminho)?
    };
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: 42,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    Ok(new_game(&bytes, 42, options)?)
}

/// Um estadual com mata-mata, no dia em que acabou.
#[derive(Debug)]
struct Estadual {
    id: String,
    /// `(fase, rodadas abertas, rodadas da definicao, confrontos sem vencedor)`.
    chaves: Vec<(u16, usize, usize, usize)>,
    /// O campeao do evento de encerramento e o vencedor da final.
    campeao: Option<u32>,
    vencedor_da_final: Option<u32>,
    /// O evento saiu no dia do ultimo jogo da competicao.
    no_dia_do_ultimo_jogo: bool,
    /// O titulo ja esta na sala de trofeus do campeao, antes da virada.
    na_sala_de_trofeus: bool,
}

/// Joga a primeira temporada cheia ate o ultimo estadual com mata-mata acabar
/// (frente C1: o encerramento sai na hora) e confere cada um no dia dele.
fn estaduais(caminho: &Path) -> Result<Vec<Estadual>, Box<dyn Error>> {
    let mut session = sessao(caminho)?;
    let inicio = session.sim_state().world.data;
    let alvo = session.sim_state().world.season + u16::from(inicio.month() > 2);
    let mut feitos: Vec<Estadual> = Vec::new();
    loop {
        let world = &session.sim_state().world;
        if world.season > alvo {
            break;
        }
        let hoje = world.data;
        let (eventos, _) = session.advance()?.fechado()?;
        let world = &session.sim_state().world;
        let encerradas = eventos.iter().filter_map(|e| match e.kind {
            GameEventKind::CompeticaoEncerrada {
                competicao,
                temporada,
                campeao,
                ..
            } if temporada == alvo => Some((competicao, campeao)),
            _ => None,
        });
        for (cid, campeao) in encerradas {
            let d = &world.competicoes.get(cid)?.def;
            let tem_chave = d.fases.iter().any(|f| {
                matches!(
                    f,
                    StageDef::Knockout(_) | StageDef::Playoff(_) | StageDef::Final(_)
                )
            });
            if !d.estado.as_ref().is_some_and(|e| e.len() == 2) || !tem_chave {
                continue;
            }
            let mut chaves = Vec::new();
            let mut vencedor_da_final = None;
            for (i, f) in (0u16..).zip(&d.fases) {
                if !matches!(
                    f,
                    StageDef::Knockout(_) | StageDef::Playoff(_) | StageDef::Final(_)
                ) {
                    continue;
                }
                let fase = FaseId {
                    competicao: cid,
                    fase: i,
                };
                let def = world.chave_def(fase).map(|(_, n)| n).unwrap_or(0);
                let (abertas, pendentes) = world
                    .chaves
                    .get(&fase)
                    .filter(|k| k.temporada == alvo)
                    .map_or((0, 0), |k| {
                        if let Some([c]) = k.rodadas.last().map(Vec::as_slice) {
                            vencedor_da_final = c.vencedor.map(|v| v.0);
                        }
                        let pend = k.rodadas.iter().flatten().filter(|c| c.vencedor.is_none());
                        (k.rodadas.len(), pend.count())
                    });
                chaves.push((i, abertas, def, pendentes));
            }
            let ultimo_jogo = world
                .partidas
                .iter()
                .filter(|(_, f)| f.fase.is_some_and(|x| x.competicao == cid))
                .map(|(_, f)| f.data)
                .max();
            let sala = club_trophy_room_view(world, campeao);
            feitos.push(Estadual {
                id: d.id.clone(),
                chaves,
                campeao: Some(campeao.0),
                vencedor_da_final,
                no_dia_do_ultimo_jogo: ultimo_jogo == Some(hoje),
                na_sala_de_trofeus: sala
                    .timeline
                    .iter()
                    .any(|t| t.year == alvo && t.competition == d.nome && !t.before_save),
            });
        }
        // todos os estaduais de mata-mata do calendario ja acabaram
        let faltam = world.competicoes.iter().any(|(cid, c)| {
            c.def.estado.as_ref().is_some_and(|e| e.len() == 2)
                && world.calendario.competicoes.contains(&c.def.id)
                && c.def.fases.len() > 1
                && !world.historico.decidido.encerrada(alvo, cid)
        });
        if world.data.year() == i32::from(alvo) && !faltam {
            break;
        }
    }
    Ok(feitos)
}

fn conferir(pack: &str, lista: &[Estadual]) {
    assert!(!lista.is_empty(), "{pack}: nenhum estadual com mata-mata");
    for e in lista {
        println!("{pack} {}: {:?}", e.id, e);
        for &(fase, abertas, def, pendentes) in &e.chaves {
            assert_eq!(abertas, def, "{pack} {} fase {fase}: rodadas", e.id);
            assert_eq!(pendentes, 0, "{pack} {} fase {fase}: sem vencedor", e.id);
        }
        assert_eq!(e.campeao, e.vencedor_da_final, "{pack} {}", e.id);
        assert!(e.no_dia_do_ultimo_jogo, "{pack} {}: fora do dia", e.id);
        assert!(e.na_sala_de_trofeus, "{pack} {}: fora da sala", e.id);
    }
}

/// O pack de amostra: todo estadual (liga e semifinal) joga o mata-mata.
#[test]
fn estaduais_do_pack_de_amostra_jogam_o_mata_mata() -> TestResult {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample");
    conferir("sample", &estaduais(&raiz)?);
    Ok(())
}

/// Os packs de `UAIFOOT_PACKS` (caminhos separados por `:`), como o
/// `brasfoot-bra.uaipack`. Lento: `cargo test --release -p uaifoot-engine
/// --test estaduais_mata_mata -- --ignored --nocapture`.
#[test]
#[ignore = "mede packs de fora do repositorio; rodado a mao"]
fn estaduais_dos_packs_jogam_o_mata_mata() -> TestResult {
    let packs = std::env::var("UAIFOOT_PACKS").unwrap_or_default();
    for caminho in packs.split(':').filter(|p| !p.is_empty()) {
        conferir(caminho, &estaduais(Path::new(caminho))?);
    }
    Ok(())
}

/// Frente C1 (itens 26 e 31) na primeira temporada do pack de amostra: o
/// lider garantido antes da ultima rodada e mesmo o campeao, e cada titulo
/// fica uma vez so no historico do tecnico, inclusive depois da virada.
#[test]
fn lider_garantido_e_titulos_do_tecnico_na_temporada_de_amostra() -> TestResult {
    use std::collections::BTreeMap;
    use uaifoot_engine::{ClubId, CompetitionId, Date};
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample");
    let mut session = sessao(&raiz)?;
    let inicio = session.sim_state().world.data;
    let alvo = session.sim_state().world.season + u16::from(inicio.month() > 2);
    // (competicao) -> (clube garantido, dia do aviso)
    let mut garantidos: BTreeMap<CompetitionId, (ClubId, Date)> = BTreeMap::new();
    while session.sim_state().world.season <= alvo {
        let hoje = session.sim_state().world.data;
        let (eventos, _) = session.advance()?.fechado()?;
        for e in eventos {
            if let GameEventKind::LiderGarantido {
                fase,
                clube,
                titulo: true,
                ..
            } = e.kind
                && hoje.year() == i32::from(alvo)
            {
                garantidos.insert(fase.competicao, (clube, hoje));
            }
        }
    }
    let world = &session.sim_state().world;
    let resumo = &world
        .historico
        .recent_seasons
        .get(&alvo)
        .ok_or("temporada nao arquivada")?
        .summary;
    assert!(!garantidos.is_empty(), "nenhum campeao antecipado");
    for (comp, (clube, dia)) in &garantidos {
        let c = resumo.competitions.get(comp).ok_or("sem resumo")?;
        assert_eq!(c.campeao, Some(*clube), "{comp:?}");
        let ultimo = world
            .partidas
            .iter()
            .filter(|(_, f)| f.fase.is_some_and(|x| x.competicao == *comp))
            .filter(|(_, f)| f.data.year() == i32::from(alvo))
            .map(|(_, f)| f.data)
            .max()
            .ok_or("sem jogos")?;
        assert!(
            *dia < ultimo,
            "{comp:?}: aviso no {dia:?}, fim no {ultimo:?}"
        );
    }
    // cada titulo do ano no historico de um tecnico, uma vez so
    let mut titulos = 0;
    for (_, t) in world.tecnicos.iter() {
        for d in t.ranking.historico.iter().filter(|d| d.temporada == alvo) {
            let mut vistos = d.conquistas.clone();
            vistos.dedup_by_key(|x| x.competicao);
            assert_eq!(vistos.len(), d.conquistas.len(), "titulo repetido");
            titulos += d.conquistas.len();
        }
    }
    let campeoes = resumo
        .competitions
        .values()
        .filter(|c| c.campeao.is_some())
        .count();
    assert_eq!(titulos, campeoes, "titulos do ano nos tecnicos");
    Ok(())
}

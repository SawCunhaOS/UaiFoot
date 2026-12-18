//! `uaifoot new` cria o save; `uaifoot sim` avanca o calendario a partir dele
//! (ou joga temporadas inteiras de um jogo novo do pack, medindo o save);
//! `uaifoot match` joga uma partida avulsa. A seed aleatoria, o disco e as
//! threads sao do host.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, ErrorKind, Write};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};

use uaifoot_engine::{
    AdvanceOutcome, ClubId, CoreError, Date, EngineError, FixedSaveOptions, GameEventKind,
    GameSession, MAX_PACK_BYTES, MAX_SAVE_BYTES, MatchReport, ModoAvanco, ModoJogo, PlayerId, Slug,
    TiebreakMode, World, check_size_budget, load, migrar_save, new_game, run_until, versao_save,
};

use crate::cmd_validate::{CmdResult, canonical_location, context, pack_bytes, read_capped};
use crate::{gravar_atomico, sincronizar_diretorio};

pub struct NewArgs<'a> {
    pack: &'a Path,
    seed: Option<&'a OsString>,
    out: &'a Path,
}

/// Pares `--flag valor` em qualquer ordem; `None` = uso incorreto.
pub fn parse_new(args: &[OsString]) -> Option<NewArgs<'_>> {
    let (mut pack, mut seed, mut out) = (None, None, None);
    let (pairs, rest) = args.as_chunks::<2>();
    for [flag, value] in pairs {
        let slot = match flag.to_str()? {
            "--pack" => &mut pack,
            "--seed" => &mut seed,
            "--out" => &mut out,
            _ => return None,
        };
        if slot.replace(value).is_some() {
            return None;
        }
    }
    if !rest.is_empty() {
        return None;
    }
    Some(NewArgs {
        pack: Path::new(pack?),
        seed,
        out: Path::new(out?),
    })
}

pub fn new(args: NewArgs) -> CmdResult {
    let seed = match args.seed {
        Some(text) => text
            .to_str()
            .and_then(|t| t.parse().ok())
            .ok_or_else(|| format!("--seed {text:?}: esperado um inteiro u64"))?,
        None => getrandom::u64().map_err(|e| format!("getrandom: {e}"))?,
    };
    let bytes = read_capped(args.pack, MAX_PACK_BYTES)?;
    let location = |path| canonical_location(path).map_err(|e| context(path, e));
    if location(args.out)? == location(args.pack)? {
        return Err(format!(
            "{}: a saida nao pode ser o proprio pack",
            args.out.display()
        )
        .into());
    }
    let session = game(&bytes, seed, args.pack)?;
    let save = session.save()?;
    let hash = hex(&session.content_hash()?);
    if let Some(parent) = args.out.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|e| context(parent, e))?;
    }
    gravar_atomico(args.out, &save, None).map_err(|e| context(args.out, e))?;
    println!(
        "{}: ok, seed {seed}, content_hash {hash}",
        args.out.display()
    );
    Ok(())
}

pub(crate) fn game(bytes: &[u8], seed: u64, pack: &Path) -> Result<GameSession, String> {
    // `new_game` preenche `pack_id` e `seed`
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    new_game(bytes, seed, options).map_err(|e| format!("{}: {e}", pack.display()))
}

/// Pack de `uaifoot match` sem `--pack`.
const PACK_PADRAO: &str = "data/sample";
/// Conjunto de regras de `uaifoot match` sem `--regras`.
const REGRAS_PADRAO: &str = "padrao";

pub struct MatchArgs<'a> {
    pack: &'a Path,
    home: &'a OsString,
    away: &'a OsString,
    seed: &'a OsString,
    regras: Option<&'a OsString>,
    tiebreak: TiebreakMode,
}

/// `None` = uso incorreto: faltam `--home`, `--away` ou `--seed`, ou o
/// `--tiebreak` nao e `none`, `extra-penalties` nem `penalties`.
pub fn parse_match(args: &[OsString]) -> Option<MatchArgs<'_>> {
    let (mut pack, mut home, mut away, mut seed) = (None, None, None, None);
    let (mut regras, mut tiebreak) = (None, None);
    let (pairs, rest) = args.as_chunks::<2>();
    for [flag, value] in pairs {
        let slot = match flag.to_str()? {
            "--pack" => &mut pack,
            "--home" => &mut home,
            "--away" => &mut away,
            "--seed" => &mut seed,
            "--regras" => &mut regras,
            "--tiebreak" => &mut tiebreak,
            _ => return None,
        };
        if slot.replace(value).is_some() {
            return None;
        }
    }
    if !rest.is_empty() {
        return None;
    }
    let tiebreak = match tiebreak {
        None => TiebreakMode::None,
        Some(modo) => match modo.to_str()? {
            "none" => TiebreakMode::None,
            "extra-penalties" => TiebreakMode::ExtraTimeThenPenalties,
            "penalties" => TiebreakMode::PenaltiesOnly,
            _ => return None,
        },
    };
    Some(MatchArgs {
        pack: pack.map_or(Path::new(PACK_PADRAO), Path::new),
        home: home?,
        away: away?,
        seed: seed?,
        regras,
        tiebreak,
    })
}

/// Joga uma partida entre dois clubes do pack, na data do pack, e imprime o
/// placar e os lances. Nada e gravado.
pub fn play(args: MatchArgs) -> CmdResult {
    let seed = parsed::<u64>(args.seed)
        .ok_or_else(|| format!("--seed {:?}: esperado um inteiro u64", args.seed))?;
    let session = game(&pack_bytes(args.pack)?, seed, args.pack)?;
    // um nome nao UTF-8 nao e `id` de clube nenhum
    let (home, away) = (args.home.to_string_lossy(), args.away.to_string_lossy());
    // idem para o conjunto de regras
    let regras = args
        .regras
        .map_or(REGRAS_PADRAO.into(), |r| r.to_string_lossy());
    let report = session.simulate_match(&home, &away, &regras, args.tiebreak)?;
    let mut out = io::stdout().lock();
    match print_match(&mut out, &session, &report, &home, &away) {
        // quem lia fechou o pipe (`| head`): nada mais a fazer
        Err(e)
            if e.downcast_ref::<io::Error>()
                .is_some_and(|e| e.kind() == ErrorKind::BrokenPipe) =>
        {
            Ok(())
        }
        result => result,
    }
}

/// So `id`s e numeros: o texto narrativo e da UI.
fn print_match(
    out: &mut impl Write,
    session: &GameSession,
    report: &MatchReport,
    home: &str,
    away: &str,
) -> CmdResult {
    let world = &session.sim_state().world;
    let [first, second] = report.resultado.acrescimos;
    writeln!(
        out,
        "{home} {} x {} {away} (partida {}, {}, acrescimos {first} e {second})",
        report.resultado.gols_mandante,
        report.resultado.gols_visitante,
        report.partida.0,
        format_date(session.sim_state().world.data),
    )?;
    let id = |origem: &Option<Slug>, raw: u32| {
        origem
            .as_ref()
            .map_or_else(|| raw.to_string(), |s| s.as_str().to_owned())
    };
    let club = |clube: ClubId| -> Result<String, CoreError> {
        Ok(id(&world.clubes.get(clube)?.origem, clube.0))
    };
    if let Some([casa, fora]) = report.resultado.penaltis {
        writeln!(out, "penaltis: {casa} x {fora}")?;
    }
    if let Some(vencedor) = report.resultado.vencedor_desempate {
        writeln!(out, "vencedor no desempate: {}", club(vencedor)?)?;
    }
    let player = |jogador: PlayerId| -> Result<String, CoreError> {
        Ok(id(&world.jogadores.get(jogador)?.origem, jogador.0))
    };
    let clock = |minuto: u8, acrescimo: u8| match acrescimo {
        0 => format!("{minuto}'"),
        extra => format!("{minuto}+{extra}'"),
    };
    for event in &report.eventos {
        // sempre quatro colunas: minuto, evento, clube e quem
        let (minute, clube, quem) = match event.kind {
            GameEventKind::ExtraTimeStarted { .. } => ("-".to_owned(), None, "-".to_owned()),
            GameEventKind::PenaltyShootoutKick {
                cobranca: c,
                placar: [casa, fora],
                ..
            } => (
                "-".to_owned(),
                Some(c.club),
                format!(
                    "{}>{}:{}:{:?}:{casa}x{fora}",
                    player(c.taker)?,
                    player(c.keeper)?,
                    c.order,
                    c.outcome
                ),
            ),
            GameEventKind::PenaltyShootoutEnded {
                vencedor,
                placar: [casa, fora],
                ..
            } => ("-".to_owned(), Some(vencedor), format!("{casa}x{fora}")),
            GameEventKind::CartaoComissao(c) => {
                let tecnico = id(&world.tecnicos.get(c.tecnico)?.origem, c.tecnico.0);
                let cor = if c.vermelho { "vermelho" } else { "amarelo" };
                (
                    clock(c.minuto, c.acrescimo),
                    Some(c.clube),
                    format!("{tecnico}:{cor}"),
                )
            }
            GameEventKind::AuxiliarNoComando { clube, .. } => {
                ("-".to_owned(), Some(clube), "-".to_owned())
            }
            GameEventKind::VitoriaPorWo { vencedor, .. } => {
                ("-".to_owned(), Some(vencedor), "-".to_owned())
            }
            kind => {
                let Some(lance) = kind.lance() else {
                    continue;
                };
                let mut quem = player(lance.jogador)?;
                if let GameEventKind::SubstituicaoFeita { entrou, .. } = kind {
                    quem = format!("{quem}>{}", player(entrou)?);
                }
                if let GameEventKind::DecisaoRevisada {
                    tipo,
                    modo,
                    segundos,
                    campo,
                    decisao,
                    ..
                } = kind
                {
                    quem = format!("{quem}:{tipo:?}:{modo:?}:{segundos}s:{campo:?}>{decisao:?}");
                }
                (
                    clock(lance.minuto, lance.acrescimo),
                    Some(lance.clube),
                    quem,
                )
            }
        };
        writeln!(
            out,
            "{minute:>6} {:<20} {} {quem}",
            format!("{:?}", event.kind.kind()),
            clube.map_or_else(|| Ok("-".to_owned()), club)?,
        )?;
    }
    out.flush()?;
    Ok(())
}

/// Teto de `--threads`: acima disso o pool so gasta memoria.
const MAX_THREADS: usize = 1024;

pub struct SimArgs<'a> {
    modo: SimModo<'a>,
    threads: Option<&'a OsString>,
}

enum SimModo<'a> {
    /// Avanca um save existente.
    Save {
        save: &'a Path,
        days: Option<&'a OsString>,
        until: Option<&'a OsString>,
    },
    /// Joga temporadas inteiras de um jogo novo e mede o save.
    Seasons {
        pack: &'a Path,
        seasons: &'a OsString,
        out: Option<&'a Path>,
        seed: Option<&'a OsString>,
    },
}

/// `None` = uso incorreto. Com `--save`, exatamente um entre `--days` e
/// `--until`; sem ele, `--pack` e `--seasons` (e `--save-out`, `--seed`).
pub fn parse_sim(args: &[OsString]) -> Option<SimArgs<'_>> {
    let (mut save, mut days, mut until, mut threads) = (None, None, None, None);
    let (mut pack, mut seasons, mut out, mut seed) = (None, None, None, None);
    let (pairs, rest) = args.as_chunks::<2>();
    for [flag, value] in pairs {
        let slot = match flag.to_str()? {
            "--pack" => &mut pack,
            "--seasons" => &mut seasons,
            "--save-out" => &mut out,
            "--seed" => &mut seed,
            "--save" => &mut save,
            "--days" => &mut days,
            "--until" => &mut until,
            "--threads" => &mut threads,
            _ => return None,
        };
        if slot.replace(value).is_some() {
            return None;
        }
    }
    if !rest.is_empty() {
        return None;
    }
    let modo = match save {
        Some(save) if [pack, seasons, out, seed].iter().all(Option::is_none) => {
            if days.is_some() == until.is_some() {
                return None;
            }
            SimModo::Save {
                save: Path::new(save),
                days,
                until,
            }
        }
        None if days.is_none() && until.is_none() => SimModo::Seasons {
            pack: Path::new(pack?),
            seasons: seasons?,
            out: out.map(Path::new),
            seed,
        },
        _ => return None,
    };
    Some(SimArgs { modo, threads })
}

pub fn sim(args: SimArgs) -> CmdResult {
    let threads = match args.threads {
        Some(text) => parsed::<usize>(text)
            .filter(|k| (1..=MAX_THREADS).contains(k))
            .ok_or_else(|| format!("--threads {text:?}: esperado de 1 a {MAX_THREADS}"))?,
        None => uaifoot_engine::threads_do_motor(),
    };
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()?;
    match args.modo {
        SimModo::Save { save, days, until } => sim_save(&pool, save, days, until),
        SimModo::Seasons {
            pack,
            seasons,
            out,
            seed,
        } => sim_seasons(&pool, pack, seasons, out, seed),
    }
}

/// Seed de `sim --seasons` sem `--seed`: fixa, para a medida se repetir.
const SEED_PADRAO: u64 = 42;
/// Teto de `--seasons`.
const MAX_SEASONS: u16 = 100;

/// Joga `seasons` temporadas ate a virada da ultima, grava o save e falha, com
/// o arquivo ja gravado, se ele passa do orcamento de tamanho.
fn sim_seasons(
    pool: &rayon::ThreadPool,
    pack: &Path,
    seasons: &OsString,
    out: Option<&Path>,
    seed: Option<&OsString>,
) -> CmdResult {
    let seasons = parsed::<u16>(seasons)
        .filter(|n| (1..=MAX_SEASONS).contains(n))
        .ok_or_else(|| format!("--seasons {seasons:?}: esperado de 1 a {MAX_SEASONS}"))?;
    let seed = match seed {
        Some(text) => parsed::<u64>(text)
            .ok_or_else(|| format!("--seed {text:?}: esperado um inteiro u64"))?,
        None => SEED_PADRAO,
    };
    let location = |path| canonical_location(path).map_err(|e| context(path, e));
    if let Some(out) = out
        && location(out)?.starts_with(location(pack)?)
    {
        return Err(format!(
            "{}: a saida nao pode ser o pack nem ficar dentro dele",
            out.display()
        )
        .into());
    }
    let mut session = game(&pack_bytes(pack)?, seed, pack)?;
    let alvo = session
        .sim_state()
        .world
        .season
        .checked_add(seasons)
        .ok_or("temporada fora da faixa")?;
    // um calendario sem data de virada nao pode girar sem fim
    let limite = session
        .sim_state()
        .world
        .data
        .add_days((i32::from(seasons) + 1) * 366)?;
    let mut autosave_pendente = false;
    let ano = session.sim_state().world.season;
    println!("{}", nivel_das_ligas(ano, &session.sim_state().world));
    pool.install(|| {
        while session.sim_state().world.season < alvo {
            if session.sim_state().world.data >= limite {
                return Err("o calendario do pack nao vira a temporada".into());
            }
            // como num jogo real, para o save medido levar o log e a base dele;
            // os bytes do autosave nao vao ao disco. Antes do dia seguinte: o
            // ultimo dia nunca deixa o log vazio
            if autosave_pendente {
                session.autosave(|_| Ok::<(), EngineError>(()))?;
            }
            let antes = session.sim_state().world.season;
            let (_, autosave_devido) = session.advance()?.fechado()?;
            autosave_pendente = autosave_devido;
            let world = &session.sim_state().world;
            if world.season != antes {
                check_season_closed(world)?;
                println!("temporada {antes}: encerrada, todas as partidas jogadas");
                println!("{}", nivel_das_ligas(world.season, world));
            }
        }
        Ok::<(), Box<dyn std::error::Error + Send + Sync>>(())
    })
    .map_err(|e| e.to_string())?;
    let save = session.save()?;
    let nome = match out {
        Some(out) => {
            if let Some(parent) = out.parent().filter(|p| !p.as_os_str().is_empty()) {
                fs::create_dir_all(parent).map_err(|e| context(parent, e))?;
            }
            gravar_atomico(out, &save, None).map_err(|e| context(out, e))?;
            out.display().to_string()
        }
        None => "sim".to_owned(),
    };
    println!(
        "{nome}: {seasons} temporadas, {} bytes, content_hash {}",
        save.len(),
        hex(&session.content_hash()?)
    );
    check_size_budget(save.len() as u64)?;
    Ok(())
}

/// Story 10.10: o nivel medio de cada divisao (`1..=5`) no inicio da
/// temporada, a forca media dos profissionais dos clubes com financas (os de
/// liga), numa linha `nivel <ano>: div 1 X, div 2 Y, ...`.
fn nivel_das_ligas(ano: u16, world: &World) -> String {
    use uaifoot_engine::views::gestao::financas::{divisao, forca};
    let mut soma = [(0u64, 0u64); 5];
    for &clube in world.gestao.financas.keys() {
        let Ok(c) = world.clubes.get(clube) else {
            continue;
        };
        let d = usize::from(divisao(world, clube).clamp(1, 5) - 1);
        for p in c
            .profissionais
            .iter()
            .filter_map(|&j| world.jogadores.get(j).ok())
        {
            soma[d].0 += u64::from(forca(world, p));
            soma[d].1 += 1;
        }
    }
    let divs: Vec<String> = soma
        .iter()
        .enumerate()
        .filter(|(_, (_, n))| *n > 0)
        .map(|(d, (s, n))| format!("div {} {}", d + 1, s / n))
        .collect();
    format!("nivel {ano}: {}", divs.join(", "))
}

/// Apos uma virada nenhuma partida de temporada anterior fica sem resultado
/// (a `Virada` ja recusa, o runner confere por conta propria).
fn check_season_closed(world: &World) -> Result<(), String> {
    let season = i32::from(world.season);
    match world
        .partidas
        .iter()
        .find(|(_, f)| f.fase.is_some() && f.resultado.is_none() && f.data.year() < season)
    {
        None => Ok(()),
        Some((id, f)) => Err(format!(
            "SimError: partida orfa {id:?} de {} sem resultado na virada de {}",
            format_date(f.data),
            season - 1
        )),
    }
}

/// Simula, grava os autosaves pedidos pelo motor, regrava o save de forma
/// atomica (se algum dia rodou) e imprime o hash final.
fn sim_save(
    pool: &rayon::ThreadPool,
    save: &Path,
    days: Option<&OsString>,
    until: Option<&OsString>,
) -> CmdResult {
    let bytes = read_capped(save, MAX_SAVE_BYTES)?;
    let erro = |e: &dyn std::fmt::Display| format!("{}: {e}", save.display());
    // save de formato anterior (desde o 1.0.0): o original fica em
    // `<save>.v<N>.bak`, como no jogo, e o migrado e gravado no fim da simulacao
    let bytes = match migrar_save(&bytes).map_err(|e| erro(&e))? {
        None => bytes,
        Some(migrado) => {
            let versao = versao_save(&bytes).map_err(|e| erro(&e))?;
            let mut bak = save.as_os_str().to_owned();
            bak.push(format!(".v{versao}.bak"));
            let bak = PathBuf::from(bak);
            gravar_atomico(&bak, &bytes, None).map_err(|e| context(&bak, e))?;
            migrado
        }
    };
    let mut session = load(&bytes).map_err(|e| erro(&e))?;
    let today = session.sim_state().world.data;
    let target = match (days, until) {
        (Some(text), _) => parsed::<i32>(text)
            .filter(|n| *n >= 0)
            .and_then(|n| today.add_days(n).ok())
            .ok_or_else(|| format!("--days {text:?}: numero de dias invalido"))?,
        (None, Some(text)) => text
            .to_str()
            .and_then(parse_date)
            .filter(|date| *date >= today)
            .ok_or_else(|| {
                format!(
                    "--until {text:?}: esperada uma data aaaa-mm-dd a partir de {}",
                    format_date(today)
                )
            })?,
        // `parse_sim` garante um dos dois
        (None, None) => today,
    };
    let pede_autosave = |resultado: &AdvanceOutcome| {
        matches!(
            resultado,
            AdvanceOutcome::DiaFechado {
                autosave_devido: true,
                ..
            } | AdvanceOutcome::Para {
                autosave_devido: true,
                ..
            } | AdvanceOutcome::Bloqueado(_)
        )
    };
    let mut days = 0;
    loop {
        let mut due = false;
        let mut retomar = false;
        // para no dia em que o motor pede autosave, grava e retoma; um `Para`
        // (evento `Interrompe`) e so uma pausa: o comando nao interativo segue
        days += pool.install(|| {
            run_until(&mut session, ModoAvanco::AteData(target), |p| {
                due = pede_autosave(&p.resultado);
                retomar = due || matches!(p.resultado, AdvanceOutcome::Para { .. });
                if retomar {
                    ControlFlow::Break(())
                } else {
                    ControlFlow::Continue(())
                }
            })
        })?;
        // dia de jogo do usuario: o comando nao interativo joga ate o fim
        if session.dia_aberto().is_some() {
            due = pede_autosave(&pool.install(|| session.pular_partida())?);
            days += 1;
            retomar = true;
        }
        if !retomar {
            break;
        }
        if due {
            session.autosave(|bytes| write_autosave(save, bytes))?;
        }
    }
    if days > 0 {
        gravar_atomico(save, &session.save()?, None).map_err(|e| context(save, e))?;
    }
    println!(
        "{}: ok, {days} dias, data {}, content_hash {}",
        save.display(),
        format_date(session.sim_state().world.data),
        hex(&session.content_hash()?)
    );
    Ok(())
}

/// `jogo.uaifoot` -> `jogo.autosave-<slot>.uaifoot`, na mesma pasta.
fn autosave_path(save: &Path, slot: u8) -> PathBuf {
    let mut name = save.file_stem().unwrap_or_default().to_os_string();
    name.push(format!(".autosave-{slot}"));
    if let Some(extension) = save.extension() {
        name.push(".");
        name.push(extension);
    }
    save.with_file_name(name)
}

/// Rotacao de 2: o autosave 1 vira o 2 (o 2 antigo some) e o novo e o 1, com
/// as permissoes do save. Recusa, sem tocar em nada, um save ou slot somente
/// leitura e um slot que nao seja arquivo comum (links inclusive). Os bytes vao
/// antes para um arquivo de preparo: se a escrita falhar, os dois ficam.
fn write_autosave(save: &Path, bytes: &[u8]) -> CmdResult {
    let (newest, previous) = (autosave_path(save, 1), autosave_path(save, 2));
    let refused = |path: &Path, why: &str| format!("{}: {why}", path.display());
    let permissions = fs::metadata(save)
        .map_err(|e| context(save, e))?
        .permissions();
    if permissions.readonly() {
        return Err(refused(save, "o destino e somente leitura").into());
    }
    for slot in [&newest, &previous] {
        match fs::symlink_metadata(slot) {
            Ok(m) if !m.is_file() => {
                return Err(refused(slot, "o destino nao e um arquivo comum").into());
            }
            Ok(m) if m.permissions().readonly() => {
                return Err(refused(slot, "o destino e somente leitura").into());
            }
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(context(slot, e).into()),
            _ => {}
        }
    }
    let mut name = OsString::from(".");
    name.push(newest.file_name().unwrap_or_default());
    name.push(".novo");
    let staging = newest.with_file_name(name);
    gravar_atomico(&staging, bytes, Some(permissions)).map_err(|e| context(&newest, e))?;
    let rotated = (|| {
        if newest.try_exists()? {
            fs::rename(&newest, &previous)?;
        }
        fs::rename(&staging, &newest)
    })();
    if let Err(e) = rotated {
        // o erro que interessa e o da rotacao
        let _ = fs::remove_file(&staging);
        return Err(context(&newest, e).into());
    }
    let dir = newest.parent().filter(|p| !p.as_os_str().is_empty());
    sincronizar_diretorio(dir.unwrap_or(Path::new(".")), &newest);
    Ok(())
}

pub(crate) fn parsed<T: std::str::FromStr>(text: &OsStr) -> Option<T> {
    text.to_str()?.parse().ok()
}

/// So o formato exato `aaaa-mm-dd`.
fn parse_date(text: &str) -> Option<Date> {
    let shaped = text.len() == 10
        && text.bytes().enumerate().all(|(i, b)| match i {
            4 | 7 => b == b'-',
            _ => b.is_ascii_digit(),
        });
    if !shaped {
        return None;
    }
    let mut parts = text.splitn(3, '-');
    let year = parts.next()?.parse().ok()?;
    let month = parts.next()?.parse().ok()?;
    let day = parts.next()?.parse().ok()?;
    Date::new(year, month, day).ok()
}

fn format_date(date: Date) -> String {
    format!("{:04}-{:02}-{:02}", date.year(), date.month(), date.day())
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unplayed_match_of_a_closed_season_is_an_orphan() -> CmdResult {
        let pack = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample");
        let mut session = game(&pack_bytes(&pack)?, 42, &pack)?;
        // as ligas abrem e marcam os jogos nas primeiras semanas
        for _ in 0..40 {
            session.advance()?;
        }
        let mut world = session.sim_state().world.clone();
        // ainda ha jogos por jogar, mas nenhum de uma temporada anterior
        check_season_closed(&world)?;
        world.season = 2100;
        let erro = check_season_closed(&world).err().unwrap_or_default();
        assert!(erro.starts_with("SimError: partida orfa"), "{erro}");
        Ok(())
    }
}

//! `uaifoot new` cria o save; `uaifoot sim` avanca o calendario a partir dele.
//! A seed aleatoria, o disco e as threads sao do host.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::ops::ControlFlow;
use std::path::Path;

use uaifoot_engine::{
    Date, FixedSaveOptions, MAX_PACK_BYTES, MAX_SAVE_BYTES, ModoAvanco, ModoJogo, load, new_game,
    run_until,
};

use crate::cmd_validate::{CmdResult, canonical_location, context, read_capped};
use crate::gravar_atomico;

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
    // `new_game` preenche `pack_id` e `seed`
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    let session =
        new_game(&bytes, seed, options).map_err(|e| format!("{}: {e}", args.pack.display()))?;
    let save = session.save()?;
    let hash = hex(&session.content_hash()?);
    if let Some(parent) = args.out.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|e| context(parent, e))?;
    }
    gravar_atomico(args.out, &save).map_err(|e| context(args.out, e))?;
    println!(
        "{}: ok, seed {seed}, content_hash {hash}",
        args.out.display()
    );
    Ok(())
}

/// Teto de `--threads`: acima disso o pool so gasta memoria.
const MAX_THREADS: usize = 1024;

pub struct SimArgs<'a> {
    save: &'a Path,
    days: Option<&'a OsString>,
    until: Option<&'a OsString>,
    threads: Option<&'a OsString>,
}

/// `None` = uso incorreto: falta `--save`, ou nao ha exatamente um entre
/// `--days` e `--until`.
pub fn parse_sim(args: &[OsString]) -> Option<SimArgs<'_>> {
    let (mut save, mut days, mut until, mut threads) = (None, None, None, None);
    let (pairs, rest) = args.as_chunks::<2>();
    for [flag, value] in pairs {
        let slot = match flag.to_str()? {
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
    if !rest.is_empty() || days.is_some() == until.is_some() {
        return None;
    }
    Some(SimArgs {
        save: Path::new(save?),
        days,
        until,
        threads,
    })
}

/// Simula, regrava o save de forma atomica (se algum dia rodou) e imprime o
/// hash final.
pub fn sim(args: SimArgs) -> CmdResult {
    let threads = match args.threads {
        Some(text) => parsed::<usize>(text)
            .filter(|k| (1..=MAX_THREADS).contains(k))
            .ok_or_else(|| format!("--threads {text:?}: esperado de 1 a {MAX_THREADS}"))?,
        None => 0, // o rayon escolhe
    };
    let bytes = read_capped(args.save, MAX_SAVE_BYTES)?;
    let mut session = load(&bytes).map_err(|e| format!("{}: {e}", args.save.display()))?;
    let today = session.sim_state().world.data;
    let target = match (args.days, args.until) {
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
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()?;
    let days = pool.install(|| {
        run_until(&mut session, ModoAvanco::AteData(target), |_| {
            ControlFlow::Continue(())
        })
    })?;
    if days > 0 {
        gravar_atomico(args.save, &session.save()?).map_err(|e| context(args.save, e))?;
    }
    println!(
        "{}: ok, {days} dias, data {}, content_hash {}",
        args.save.display(),
        format_date(session.sim_state().world.data),
        hex(&session.content_hash()?)
    );
    Ok(())
}

fn parsed<T: std::str::FromStr>(text: &OsStr) -> Option<T> {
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

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

//! `uaifoot bench`: mede novo jogo, carregar, dia cheio, temporada e pico de
//! RAM contra os tetos fixos do NFR-1.

// host: o relogio de parede so mede; a simulacao nao o le
#![expect(clippy::disallowed_types, clippy::disallowed_methods)]

use std::ffi::OsString;
use std::path::Path;
use std::time::{Duration, Instant};

use uaifoot_engine::{AdvanceOutcome, World};

use crate::cmd_sim::{game, parsed};
use crate::cmd_validate::{CmdResult, pack_bytes};

/// Tetos do NFR-1.
pub struct BenchBudgets {
    pub full_day_ms: u64,
    pub season_ms: u64,
    pub new_game_ms: u64,
    pub load_ms: u64,
    pub max_rss_mib: u64,
}

const DESKTOP: BenchBudgets = BenchBudgets {
    full_day_ms: 100,
    season_ms: 30_000,
    new_game_ms: 3_000,
    load_ms: 2_000,
    // teto do PC subido de 1 GiB para 8 GiB em 17/12/2026 (decisão do usuário)
    max_rss_mib: 8192,
};
const WASM: BenchBudgets = BenchBudgets {
    full_day_ms: 500,
    season_ms: 120_000,
    new_game_ms: 3_000,
    load_ms: 2_000,
    // teto da web subido de 512 MiB para 2 GiB em 17/12/2026 (pack full do Brasfoot)
    max_rss_mib: 2048,
};

/// Um dia so conta como "cheio" com partidas perto das ~200 do calendario
/// nacional: medir so dias triviais nao prova nada.
const FULL_DAY_MATCHES: usize = 100;
const SEED: u64 = 42;

pub struct BenchArgs<'a> {
    pack: &'a Path,
    threads: Option<&'a OsString>,
    wasm: bool,
    check: bool,
}

/// `None` = uso incorreto.
pub fn parse(args: &[OsString]) -> Option<BenchArgs<'_>> {
    let (mut pack, mut threads, mut wasm, mut check) = (None, None, false, false);
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        match flag.to_str()? {
            "--pack" if pack.is_none() => pack = Some(it.next()?),
            "--threads" if threads.is_none() => threads = Some(it.next()?),
            "--wasm" => wasm = true,
            "--check-budgets" => check = true,
            _ => return None,
        }
    }
    // o WASM roda numa thread so: medir com mais seria afrouxar o teto
    if wasm && threads.is_some_and(|t| t != "1") {
        return None;
    }
    Some(BenchArgs {
        pack: Path::new(pack?),
        threads,
        wasm,
        check,
    })
}

fn ms(d: Duration) -> u64 {
    u64::try_from(d.as_millis()).unwrap_or(u64::MAX)
}

fn matches_on(world: &World) -> usize {
    world
        .partidas
        .iter()
        .filter(|(_, f)| f.data == world.data && f.resultado.is_none())
        .count()
}

/// Pico de RSS em MiB; so o Linux o informa.
fn peak_rss_mib() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let kib: u64 = status
        .lines()
        .find_map(|l| l.strip_prefix("VmHWM:"))?
        .trim()
        .trim_end_matches("kB")
        .trim()
        .parse()
        .ok()?;
    Some(kib.div_ceil(1024))
}

/// p95 (posto mais próximo) e máximo; `(0, 0)` sem dias.
fn p95_e_maximo(dias: &mut [u64]) -> (u64, u64) {
    dias.sort_unstable();
    let Some(&max) = dias.last() else {
        return (0, 0);
    };
    // posto mais próximo: ceil(0,95 · n), em inteiros
    let posto = (dias.len() * 95).div_ceil(100);
    (dias[posto - 1], max)
}

/// O que `bench` mediu.
struct Measured {
    new_game_ms: u64,
    load_ms: u64,
    full_day_ms: u64,
    full_day_matches: usize,
    season_ms: u64,
    /// p95 e maximo do tempo de um dia na temporada medida (NFR-1 da UI:
    /// acima de ~33 ms, dois quadros, o avanço precisa ficar fora da tela).
    day_p95_ms: u64,
    day_max_ms: u64,
    /// `None` fora do Linux.
    rss_mib: Option<u64>,
}

/// Cada teto violado, em texto; vazio = dentro do orcamento. Um teto que nao
/// pode ser medido (RSS) conta como violado: o portao nao passa calado.
fn violations(m: &Measured, b: &BenchBudgets) -> Vec<String> {
    let mut broken = Vec::new();
    let mut limit = |name: &str, got: u64, max: u64| {
        if got > max {
            broken.push(format!("{name} {got} > {max}"));
        }
    };
    limit("new_game_ms", m.new_game_ms, b.new_game_ms);
    limit("load_ms", m.load_ms, b.load_ms);
    limit("full_day_ms", m.full_day_ms, b.full_day_ms);
    limit("season_ms", m.season_ms, b.season_ms);
    match m.rss_mib {
        Some(rss) => limit("max_rss_mib", rss, b.max_rss_mib),
        None => broken.push("max_rss_mib: RSS nao medido nesta plataforma".to_owned()),
    }
    if m.full_day_matches < FULL_DAY_MATCHES {
        broken.push(format!(
            "nenhum dia com {FULL_DAY_MATCHES}+ partidas medido ({})",
            m.full_day_matches
        ));
    }
    broken
}

pub fn bench(args: BenchArgs) -> CmdResult {
    let threads = match args.threads {
        Some(t) => parsed::<usize>(t)
            .filter(|k| *k >= 1)
            .ok_or_else(|| format!("--threads {t:?}: esperado um inteiro >= 1"))?,
        None if args.wasm => 1,
        None => uaifoot_engine::threads_do_motor(),
    };
    let budgets = if args.wasm { &WASM } else { &DESKTOP };
    let bytes = pack_bytes(args.pack)?;
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()?;

    // tudo dentro do pool pedido: `--threads` vale para novo jogo e carga tambem
    let m = pool.install(|| -> Result<Measured, String> {
        let t = Instant::now();
        let mut session = game(&bytes, SEED, args.pack)?;
        let new_game_ms = ms(t.elapsed());

        let saved = session.save().map_err(|e| e.to_string())?;
        let t = Instant::now();
        uaifoot_engine::load(&saved).map_err(|e| e.to_string())?;
        let load_ms = ms(t.elapsed());

        // a primeira virada fecha o ano de abertura (curto); mede-se a seguinte
        let (mut full_day_ms, mut full_day_matches, mut season_ms) = (0, 0, 0);
        let mut viradas = 0;
        let mut started = Instant::now();
        let mut dias_ms = Vec::with_capacity(400);
        let mut limit = 800;
        while viradas < 2 {
            limit -= 1;
            if limit == 0 {
                return Err("o calendario do pack nao vira a temporada".to_owned());
            }
            let antes = session.sim_state().world.season;
            let jogos = matches_on(&session.sim_state().world);
            let t = Instant::now();
            session
                .advance()
                .and_then(AdvanceOutcome::fechado)
                .map_err(|e| e.to_string())?;
            let dia = ms(t.elapsed());
            if viradas == 1 {
                dias_ms.push(dia);
                if jogos >= FULL_DAY_MATCHES && dia >= full_day_ms {
                    (full_day_ms, full_day_matches) = (dia, jogos);
                }
            }
            if session.sim_state().world.season != antes {
                viradas += 1;
                if viradas == 1 {
                    started = Instant::now();
                } else {
                    season_ms = ms(started.elapsed());
                }
            }
        }
        let (day_p95_ms, day_max_ms) = p95_e_maximo(&mut dias_ms);
        Ok(Measured {
            new_game_ms,
            load_ms,
            full_day_ms,
            full_day_matches,
            season_ms,
            day_p95_ms,
            day_max_ms,
            rss_mib: peak_rss_mib(),
        })
    })?;

    println!(
        "bench ({}, {threads} threads): new_game {} ms, load {} ms, \
         dia cheio {} ms ({} jogos), dia p95 {} ms (max {} ms), temporada {} ms, rss {}",
        if args.wasm {
            "tetos wasm"
        } else {
            "tetos desktop"
        },
        m.new_game_ms,
        m.load_ms,
        m.full_day_ms,
        m.full_day_matches,
        m.day_p95_ms,
        m.day_max_ms,
        m.season_ms,
        m.rss_mib.map_or("n/d".to_owned(), |r| format!("{r} MiB"))
    );
    if !args.check {
        return Ok(());
    }
    let broken = violations(&m, budgets);
    if broken.is_empty() {
        Ok(())
    } else {
        Err(format!("BenchRegression: {}", broken.join("; ")).into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok() -> Measured {
        Measured {
            new_game_ms: 10,
            load_ms: 10,
            full_day_ms: 50,
            full_day_matches: 108,
            season_ms: 5_000,
            day_p95_ms: 20,
            day_max_ms: 50,
            rss_mib: Some(100),
        }
    }

    #[test]
    fn within_the_ceilings_passes_and_over_fails() {
        assert!(violations(&ok(), &DESKTOP).is_empty());
        let m = Measured {
            full_day_ms: 101,
            ..ok()
        };
        assert_eq!(violations(&m, &DESKTOP), ["full_day_ms 101 > 100"]);
        let m = Measured {
            rss_mib: Some(8193),
            ..ok()
        };
        assert_eq!(violations(&m, &DESKTOP), ["max_rss_mib 8193 > 8192"]);
    }

    #[test]
    fn wasm_ceilings_differ_from_desktop() {
        let m = Measured {
            full_day_ms: 300,
            season_ms: 100_000,
            rss_mib: Some(2049),
            ..ok()
        };
        assert_eq!(violations(&m, &DESKTOP).len(), 2); // dia cheio e temporada
        assert_eq!(violations(&m, &WASM), ["max_rss_mib 2049 > 2048"]);
    }

    #[test]
    fn unmeasured_rss_and_trivial_days_fail() {
        let m = Measured {
            rss_mib: None,
            full_day_matches: 3,
            ..ok()
        };
        assert_eq!(violations(&m, &DESKTOP).len(), 2);
    }

    #[test]
    fn p95_usa_o_posto_mais_proximo() {
        let mut dias: Vec<u64> = (1..=100).rev().collect();
        assert_eq!(p95_e_maximo(&mut dias), (95, 100));
        assert_eq!(p95_e_maximo(&mut [7]), (7, 7));
        assert_eq!(p95_e_maximo(&mut []), (0, 0));
    }
}

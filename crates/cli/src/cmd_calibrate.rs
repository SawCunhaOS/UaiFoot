//! `uaifoot calibrate`: bateria estatistica deterministica de calibragem do
//! motor de partida sobre `data/mini` (ou outro pack).

use std::ffi::{OsStr, OsString};
use std::io::{self, Write};
use std::path::Path;

use anyhow::{Context, bail};
use uaifoot_engine::{
    CalibrationBands, CalibrationMetric, CalibrationReport, FixedSaveOptions, ModoJogo, new_game,
};

use crate::cmd_validate::pack_bytes;

const PACK_PADRAO: &str = "data/mini";
const REGRAS_PADRAO: &str = "padrao";
const SEED_PADRAO: u64 = 42;
const MAX_THREADS: usize = 1024;

pub const CALIBRATE_HELP: &str = "uso:
  uaifoot calibrate --n <N> [--seed <S>] [--pack <arquivo.uaipack|diretorio>]
      [--regras <id>] [--threads <k>]

Simula N partidas em campo neutro (pares favorito x azarao com diferenca de XI
titular >= 10 pontos inteiros) e N partidas equilibradas com mando de campo.

Padroes:
  --pack    data/mini
  --seed    42
  --regras  padrao

Bandas e tolerancias ativas (alvos aproximados `~` parametrizados):
  vitoria do favorito (neutro):  55.00%..=60.00%  (5500..=6000 bps)
  empate (alvo ~20%, +/-3%):     17.00%..=23.00%  (1700..=2300 bps)
  vitoria do azarao (neutro):    20.00%..=25.00%  (2000..=2500 bps)
  gols por jogo (neutro):         2.80..=3.30     (280..=330 centi)
  vitoria do mandante (~45%, +/-3%): 42.00%..=48.00% (4200..=4800 bps)";

pub struct CalibrateArgs<'a> {
    pub n: &'a OsString,
    pub seed: Option<&'a OsString>,
    pub pack: &'a Path,
    pub regras: Option<&'a OsString>,
    pub threads: Option<&'a OsString>,
}

pub enum ParseOutcome<'a> {
    Help,
    Args(CalibrateArgs<'a>),
    Invalid,
}

pub fn parse_calibrate(args: &[OsString]) -> ParseOutcome<'_> {
    let (mut n, mut seed, mut pack, mut regras, mut threads) = (None, None, None, None, None);
    let mut i = 0;
    while i < args.len() {
        let Some(flag_str) = args[i].to_str() else {
            return ParseOutcome::Invalid;
        };
        if flag_str == "--help" || flag_str == "-h" {
            return ParseOutcome::Help;
        }
        let slot = match flag_str {
            "--n" => &mut n,
            "--seed" => &mut seed,
            "--pack" => &mut pack,
            "--regras" => &mut regras,
            "--threads" => &mut threads,
            _ => return ParseOutcome::Invalid,
        };
        let Some(value) = args.get(i + 1) else {
            return ParseOutcome::Invalid;
        };
        if slot.replace(value).is_some() {
            return ParseOutcome::Invalid;
        }
        i += 2;
    }
    let Some(n) = n else {
        return ParseOutcome::Invalid;
    };
    ParseOutcome::Args(CalibrateArgs {
        n,
        seed,
        pack: pack.map_or(Path::new(PACK_PADRAO), Path::new),
        regras,
        threads,
    })
}

pub fn calibrate(args: CalibrateArgs) -> anyhow::Result<()> {
    let n = parsed::<u32>(args.n)
        .ok_or_else(|| anyhow::anyhow!("--n {:?}: esperado um inteiro u32 > 0", args.n))?;
    if n == 0 {
        bail!("--n 0: a amostra deve ser maior que 0");
    }
    let seed = match args.seed {
        Some(text) => parsed::<u64>(text)
            .ok_or_else(|| anyhow::anyhow!("--seed {text:?}: esperado um inteiro u64"))?,
        None => SEED_PADRAO,
    };
    let threads = match args.threads {
        Some(text) => parsed::<usize>(text)
            .filter(|k| (1..=MAX_THREADS).contains(k))
            .ok_or_else(|| {
                anyhow::anyhow!("--threads {text:?}: esperado um inteiro de 1 a {MAX_THREADS}")
            })?,
        None => uaifoot_engine::threads_do_motor(),
    };
    let regras = args
        .regras
        .map_or(REGRAS_PADRAO.into(), |r| r.to_string_lossy());

    let bytes =
        pack_bytes(args.pack).map_err(|e| anyhow::anyhow!("{}: {e}", args.pack.display()))?;
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    let session = new_game(&bytes, seed, options)
        .with_context(|| format!("{}: falha ao instanciar mundo", args.pack.display()))?;

    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .context("falha ao criar pool de threads")?;

    let report = pool.install(|| session.calibrate(n, &regras))?;
    let bands = CalibrationBands::default();
    let violations = report.violations(&bands);

    let mut out = io::stdout().lock();
    print_report(&mut out, args.pack, seed, &regras, &report, &bands)?;

    if !violations.is_empty() {
        let details: Vec<String> = violations
            .iter()
            .map(|v| match v.metric {
                CalibrationMetric::FavWinBp => format!(
                    "vitoria_favorito={} (esperado {}..={})",
                    fmt_pct(v.actual),
                    fmt_pct(v.expected.0),
                    fmt_pct(v.expected.1)
                ),
                CalibrationMetric::DrawBp => format!(
                    "empate={} (esperado {}..={})",
                    fmt_pct(v.actual),
                    fmt_pct(v.expected.0),
                    fmt_pct(v.expected.1)
                ),
                CalibrationMetric::UnderdogWinBp => format!(
                    "vitoria_azarao={} (esperado {}..={})",
                    fmt_pct(v.actual),
                    fmt_pct(v.expected.0),
                    fmt_pct(v.expected.1)
                ),
                CalibrationMetric::GoalsPerMatchCenti => format!(
                    "gols_por_jogo={} (esperado {}..={})",
                    fmt_goals(v.actual),
                    fmt_goals(v.expected.0),
                    fmt_goals(v.expected.1)
                ),
                CalibrationMetric::HomeWinBp => format!(
                    "vitoria_mandante={} (esperado {}..={})",
                    fmt_pct(v.actual),
                    fmt_pct(v.expected.0),
                    fmt_pct(v.expected.1)
                ),
            })
            .collect();
        bail!(
            "calibragem reprovada ({} metrica(s) fora da faixa): {}",
            details.len(),
            details.join("; ")
        );
    }

    Ok(())
}

fn print_report(
    out: &mut impl Write,
    pack: &Path,
    seed: u64,
    regras: &str,
    r: &CalibrationReport,
    b: &CalibrationBands,
) -> io::Result<()> {
    let tag = |ok: bool| if ok { "OK" } else { "FORA" };
    let in_band = |val: u16, (min, max): (u16, u16)| val >= min && val <= max;

    writeln!(
        out,
        "calibragem: pack={}, seed={seed}, regras={regras}, n={} (pares neutro={}, pares mando={})",
        pack.display(),
        r.total_matches,
        r.favorite_pairs,
        r.home_pairs,
    )?;
    writeln!(
        out,
        "  vitoria favorito (neutro): {:>6} ({:>5}/{})  faixa {}..={}  [{}]",
        fmt_pct(r.fav_win_bp),
        r.fav_wins,
        r.total_matches,
        fmt_pct(b.fav_win_bp.0),
        fmt_pct(b.fav_win_bp.1),
        tag(in_band(r.fav_win_bp, b.fav_win_bp)),
    )?;
    writeln!(
        out,
        "  empate           (neutro): {:>6} ({:>5}/{})  faixa {}..={} (alvo ~20%, +/-3%)  [{}]",
        fmt_pct(r.draw_bp),
        r.draws,
        r.total_matches,
        fmt_pct(b.draw_bp.0),
        fmt_pct(b.draw_bp.1),
        tag(in_band(r.draw_bp, b.draw_bp)),
    )?;
    writeln!(
        out,
        "  vitoria azarao   (neutro): {:>6} ({:>5}/{})  faixa {}..={}  [{}]",
        fmt_pct(r.underdog_win_bp),
        r.underdog_wins,
        r.total_matches,
        fmt_pct(b.underdog_win_bp.0),
        fmt_pct(b.underdog_win_bp.1),
        tag(in_band(r.underdog_win_bp, b.underdog_win_bp)),
    )?;
    writeln!(
        out,
        "  gols por jogo    (neutro): {:>6} ({:>5} gols)  faixa {}..={}  [{}]",
        fmt_goals(r.goals_per_match_centi),
        r.total_goals,
        fmt_goals(b.goals_per_match_centi.0),
        fmt_goals(b.goals_per_match_centi.1),
        tag(in_band(r.goals_per_match_centi, b.goals_per_match_centi)),
    )?;
    writeln!(
        out,
        "  vitoria mandante (mando):  {:>6} ({:>5}/{})  faixa {}..={} (alvo ~45%, +/-3%)  [{}]",
        fmt_pct(r.home_win_bp),
        r.home_wins,
        r.total_matches,
        fmt_pct(b.home_win_bp.0),
        fmt_pct(b.home_win_bp.1),
        tag(in_band(r.home_win_bp, b.home_win_bp)),
    )?;
    writeln!(
        out,
        "  detalhe mando: mandante={}, empate={}, visitante={}, gols/jogo={}",
        r.home_wins,
        r.home_draws,
        r.away_wins,
        fmt_goals(r.home_goals_per_match_centi),
    )?;
    out.flush()
}

fn fmt_pct(bp: u16) -> String {
    format!("{:.2}%", f64::from(bp) / 100.0)
}

fn fmt_goals(centi: u16) -> String {
    format!("{:.2}", f64::from(centi) / 100.0)
}

fn parsed<T: std::str::FromStr>(text: &OsStr) -> Option<T> {
    text.to_str()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn os(args: &[&str]) -> Vec<OsString> {
        args.iter().map(OsString::from).collect()
    }

    #[test]
    fn parse_calibrate_only_accepts_help_in_flag_position() {
        assert!(matches!(
            parse_calibrate(&os(&["--help"])),
            ParseOutcome::Help
        ));
        assert!(matches!(parse_calibrate(&os(&["-h"])), ParseOutcome::Help));
        assert!(matches!(
            parse_calibrate(&os(&["--n", "10", "--help"])),
            ParseOutcome::Help
        ));
        assert!(matches!(
            parse_calibrate(&os(&["--pack", "-h"])),
            ParseOutcome::Invalid
        ));
        assert!(matches!(
            parse_calibrate(&os(&["--unknown", "--help"])),
            ParseOutcome::Invalid
        ));
    }
}

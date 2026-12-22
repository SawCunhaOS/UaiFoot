//! Ferramenta que gera packs `.uaipack` (incluindo importacao da base do Brasfoot)
//! e o pack ficticio versionado (`sample`).

mod brasfoot;
mod build;
mod classicos;
mod clubes_ficticios;
mod competitions;
mod convert;
mod csv;
mod fallback_png;
mod fontes;
mod formulas;
mod generate;
mod java_ser;
mod nomes;
mod paises;
mod patch;
mod reais;
mod selecoes;

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result, bail};

use crate::brasfoot::BrasfootDataset;
use crate::build::{ANO_PADRAO, SEED_PADRAO, SampleConfig, generate_sample_pack};
use crate::convert::{ConvertOptions, convert_to_pack, write_files_dir};

#[expect(clippy::print_stderr)]
fn main() -> ExitCode {
    if let Err(err) = run() {
        eprintln!("erro: {err:#}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn run() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        print_usage();
        return Ok(());
    };

    match cmd {
        "inspect" => run_inspect(&args[1..]),
        "brasfoot" => run_brasfoot(&args[1..]),
        "sample" => run_sample(&args[1..]),
        "patch" => run_patch(&args[1..]),
        "hash" => run_hash(&args[1..]),
        "fetch" => run_fetch(&args[1..]),
        "build" => run_build(&args[1..]),
        "export-csv" => run_export_csv(&args[1..]),
        "import-csv" => run_import_csv(&args[1..]),
        "-h" | "--help" | "help" => {
            print_usage();
            Ok(())
        }
        other => bail!("subcomando desconhecido: {other} (veja `data-builder help`)"),
    }
}

#[expect(clippy::print_stdout)]
fn print_usage() {
    println!(
        "Uso:\n  \
         data-builder sample [--seed <N>] [--out <DIR>]   (padrao: 2027, data/sample)\n  \
         data-builder inspect --input <DIR_BRASFOOT>\n  \
         data-builder brasfoot --input <DIR_BRASFOOT> --output <SAIDA.uaipack> [opcoes]\n  \
         data-builder patch --base <BASE.uaipack> --patch <DIR> [--patch <DIR>...] \
         --output <SAIDA.uaipack> [--report <report.json>]\n  \
         data-builder hash <ARQUIVO.uaipack>   (pack_id e SHA-256 para o patch.ron)\n  \
         data-builder export-csv <ARQUIVO.uaipack> <DIR>   (clubes, jogadores e transferencias)\n  \
         data-builder import-csv <DIR> <SAIDA.uaipack> [--completar-cotas]\n  \
           (--completar-cotas: elenco abaixo das cotas ganha atletas gerados)\n  \
         data-builder fetch --cache <DIR> [--data AAAA-MM-DD] [--paises BRA,ARG] \
         [--ano 2027] [--forcar]\n  \
           (baixa Wikidata e football.json para <DIR>/<data>/, com SHA-256 no fetch.json)\n  \
         data-builder build --cache <DIR>/<data> --output <SAIDA.uaipack> [--paises ...] \
         [--date 2027-01-01] [--exclusao <ARQ>] [--relatorio <cobertura.json>]\n  \
           (offline, so do cache; ver Docs/dados-reais.md)\n\n\
         Opcoes de `brasfoot`:\n  \
           --countries <SIGLAS>   Ex.: BRA ou BRA,ARG,POR (padrao: todos os paises)\n  \
           --name <SLUG>          Nome do pack no manifest (padrao: brasfoot)\n  \
           --date <AAAA-MM-DD>    Data base do pack (padrao: 2026-01-01)\n  \
           --no-assets            Nao inclui PNGs de escudos/camisas no .uaipack\n  \
           --no-mini-escudos      Omite assets/escudos-mini/*.png\n  \
           --no-fallback-assets   Nao gera PNG padrao quando faltar escudo/camisa\n  \
           --dump-dir <DIR>       Tambem grava os arquivos desempacotados em <DIR>"
    );
}

#[expect(clippy::print_stdout)]
fn run_sample(args: &[String]) -> Result<()> {
    let mut cfg = SampleConfig {
        seed: SEED_PADRAO,
        base_year: ANO_PADRAO,
        output_dir: PathBuf::from("data/sample"),
    };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--seed" => {
                i += 1;
                let raw = args.get(i).context("falta valor de --seed")?;
                cfg.seed = raw
                    .parse()
                    .with_context(|| format!("--seed {raw:?}: esperado um inteiro u64"))?;
            }
            "--out" | "-o" => {
                i += 1;
                cfg.output_dir = PathBuf::from(args.get(i).context("falta valor de --out")?);
            }
            other => bail!("argumento desconhecido: {other}"),
        }
        i += 1;
    }
    let report = generate_sample_pack(&cfg)?;
    println!("Pack ficticio gerado em {}", cfg.output_dir.display());
    println!("  pack_id:      {}", report.pack_id);
    println!("  Clubes:       {}", report.clubes);
    println!("  Jogadores:    {}", report.jogadores);
    println!("  Competicoes:  {}", report.competicoes);
    Ok(())
}

#[expect(clippy::print_stdout)]
fn run_inspect(args: &[String]) -> Result<()> {
    let mut input: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--input" | "-i" => {
                i += 1;
                input = Some(PathBuf::from(
                    args.get(i).context("falta valor de --input")?,
                ));
            }
            other => bail!("argumento desconhecido: {other}"),
        }
        i += 1;
    }
    let input = input.context("informe --input <DIR_BRASFOOT>")?;
    let dataset = BrasfootDataset::load(&input)?;
    let total_players: usize = dataset.teams.iter().map(|t| t.jogadores.len()).sum();
    let total_juniores: usize = dataset.teams.iter().map(|t| t.juniores.len()).sum();
    println!("Base Brasfoot: {}", input.display());
    println!("  Paises (.cfg):      {}", dataset.countries.len());
    println!("  Estados (.ces):     {}", dataset.states.len());
    println!("  Clubes (.ban):      {}", dataset.teams.len());
    print_problems(&dataset);
    println!("  Profissionais:      {total_players}");
    println!("  Juniores:           {total_juniores}");
    println!(
        "  PNG escudos:        {}",
        dataset.assets.team_escudos.len()
    );
    println!(
        "  PNG escudosMini:    {}",
        dataset.assets.team_escudos_mini.len()
    );
    println!(
        "  PNG camisas 1/2/3:  {}/{}/{}",
        dataset.assets.team_camisas1.len(),
        dataset.assets.team_camisas2.len(),
        dataset.assets.team_camisas3.len()
    );
    Ok(())
}

#[expect(clippy::print_stdout)]
fn run_brasfoot(args: &[String]) -> Result<()> {
    let mut input: Option<PathBuf> = None;
    let mut output: Option<PathBuf> = None;
    let mut dump_dir: Option<PathBuf> = None;
    let mut countries = BTreeSet::new();
    let mut pack_name = "brasfoot".to_owned();
    let mut pack_date = "2026-01-01".to_owned();
    let mut with_assets = true;
    let mut with_mini_escudos = true;
    let mut generate_missing_assets = true;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--input" | "-i" => {
                i += 1;
                input = Some(PathBuf::from(
                    args.get(i).context("falta valor de --input")?,
                ));
            }
            "--output" | "-o" => {
                i += 1;
                output = Some(PathBuf::from(
                    args.get(i).context("falta valor de --output")?,
                ));
            }
            "--countries" | "-c" => {
                i += 1;
                let raw = args.get(i).context("falta valor de --countries")?;
                for code in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                    countries.insert(code.to_uppercase());
                }
            }
            "--name" => {
                i += 1;
                pack_name = args.get(i).context("falta valor de --name")?.clone();
            }
            "--date" => {
                i += 1;
                pack_date = args.get(i).context("falta valor de --date")?.clone();
            }
            "--no-assets" => with_assets = false,
            "--no-mini-escudos" => with_mini_escudos = false,
            "--no-fallback-assets" => generate_missing_assets = false,
            "--dump-dir" => {
                i += 1;
                dump_dir = Some(PathBuf::from(
                    args.get(i).context("falta valor de --dump-dir")?,
                ));
            }
            other => bail!("argumento desconhecido: {other}"),
        }
        i += 1;
    }

    let input = input.context("informe --input <DIR_BRASFOOT>")?;
    let output = output.context("informe --output <SAIDA.uaipack>")?;

    let dataset = BrasfootDataset::load(&input)?;
    // marca de andamento para o jogo (tela do editor): a leitura acabou e a
    // conversao comecou; o stdout em pipe sai a cada linha
    println!("Base lida: {} clubes", dataset.teams.len());
    let options = ConvertOptions {
        pack_name,
        pack_date,
        countries,
        with_assets,
        with_mini_escudos,
        generate_missing_assets,
    };
    let (files, pack_bytes, _pack, stats) = convert_to_pack(&dataset, &options)?;

    if let Some(parent) = output.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .with_context(|| format!("criando diretorio {}", parent.display()))?;
    }
    fs::write(&output, &pack_bytes).with_context(|| format!("gravando {}", output.display()))?;

    if let Some(dir) = dump_dir {
        write_files_dir(&dir, &files)?;
    }

    println!("Pack gerado com sucesso: {}", output.display());
    println!("  pack_id:            {}", stats.pack_id);
    println!("  Tamanho (.uaipack): {} bytes", stats.pack_bytes);
    println!("  Paises/selecoes:    {}", stats.countries);
    println!("  Clubes:             {}", stats.clubs);
    println!("  Estadios:           {}", stats.stadiums);
    println!("  Competicoes:        {}", stats.competitions);
    println!(
        "  Jogadores (P/J):    {}/{} (sintetizados p/ cota: {})",
        stats.players_prof, stats.players_jun, stats.players_generated
    );
    println!(
        "  Assets PNG:         {} escudos, {} mini, {} camisas (padrao gerados: {})",
        stats.assets_escudos,
        stats.assets_escudos_mini,
        stats.assets_camisas,
        stats.assets_generated
    );
    println!(
        "  Trofeus:            {} do Brasfoot, {} com o padrao do jogo ({} bytes)",
        stats.trofeus_brasfoot, stats.trofeus_padrao, stats.trofeus_bytes
    );
    print_classicos(stats.classicos, &stats.classicos_fora);
    print_problems(&dataset);
    let total: BTreeSet<&String> = stats.simplified.values().flatten().collect();
    println!("  Competicoes em formato simplificado: {}", total.len());
    for (why, ids) in &stats.simplified {
        let mostra: Vec<&str> = ids.iter().take(5).map(String::as_str).collect();
        let resto = ids.len().saturating_sub(mostra.len());
        let mais = if resto > 0 {
            format!(" e mais {resto}")
        } else {
            String::new()
        };
        println!("    {why} ({}): {}{mais}", ids.len(), mostra.join(", "));
    }
    Ok(())
}

#[expect(clippy::print_stdout)]
fn run_export_csv(args: &[String]) -> Result<()> {
    let [pack, dir] = args else {
        bail!("uso: data-builder export-csv <ARQUIVO.uaipack> <DIR>");
    };
    csv::export(pack.as_ref(), dir.as_ref())?;
    println!("Planilhas em {dir} (clubes.csv, jogadores.csv, transferencias.csv e pack/)");
    Ok(())
}

#[expect(clippy::print_stdout)]
fn run_import_csv(args: &[String]) -> Result<()> {
    let (completar, args) = match args {
        [dir, out, flag] if flag == "--completar-cotas" => (true, [dir, out]),
        [dir, out] => (false, [dir, out]),
        _ => bail!("uso: data-builder import-csv <DIR> <SAIDA.uaipack> [--completar-cotas]"),
    };
    let [dir, out] = args;
    if !out.ends_with(".uaipack") {
        bail!("a saida precisa ser um .uaipack");
    }
    let (pack, gerados) = csv::import(dir.as_ref(), out.as_ref(), completar)?;
    println!("Pack gerado: {out}");
    println!("  pack_id: {}", pack.manifest.pack_id);
    if completar {
        println!("  gerados para as cotas: {gerados}");
    }
    Ok(())
}

#[expect(clippy::print_stdout)]
fn run_hash(args: &[String]) -> Result<()> {
    let [file] = args else {
        bail!("uso: data-builder hash <ARQUIVO.uaipack>");
    };
    let bytes = fs::read(file).with_context(|| format!("lendo {file}"))?;
    let pack = uaifoot_pack::load_bytes(&bytes).context("pack invalido")?;
    println!("pack_id: {}", pack.manifest.pack_id);
    println!("sha256: {}", patch::sha256_hex(&bytes));
    Ok(())
}

/// `patch`: aplica os patches em cadeia e grava o pack e o `report.json`.
/// So le a base e grava um `.uaipack` novo: nunca toca em saves (FR-21).
#[expect(clippy::print_stdout)]
fn run_patch(args: &[String]) -> Result<()> {
    let (mut base, mut output, mut report) = (None, None, None);
    let mut patches = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let valor = || {
            args.get(i + 1)
                .map(PathBuf::from)
                .with_context(|| format!("falta valor de {}", args[i]))
        };
        match args[i].as_str() {
            "--base" => base = Some(valor()?),
            "--patch" => patches.push(valor()?),
            "--output" | "-o" => output = Some(valor()?),
            "--report" => report = Some(valor()?),
            other => bail!("argumento desconhecido: {other}"),
        }
        i += 2;
    }
    let base = base.context("informe --base <BASE.uaipack>")?;
    let output = output.context("informe --output <SAIDA.uaipack>")?;
    if patches.is_empty() {
        bail!("informe ao menos um --patch <DIR>");
    }
    if output.extension().is_none_or(|e| e != "uaipack") {
        bail!("a saida precisa ser um .uaipack (o patch nunca grava saves)");
    }
    if fs::canonicalize(&base).ok() == fs::canonicalize(&output).ok() {
        bail!("a saida nao pode sobrescrever o pack base");
    }
    let bytes = fs::read(&base).with_context(|| format!("lendo {}", base.display()))?;
    let (novo, reports) = patch::apply_chain(&bytes, &patches)?;
    if let Some(parent) = output.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    fs::write(&output, &novo).with_context(|| format!("gravando {}", output.display()))?;
    let report = report.unwrap_or_else(|| output.with_file_name("report.json"));
    fs::write(&report, serde_json::to_vec_pretty(&reports)?)
        .with_context(|| format!("gravando {}", report.display()))?;
    for r in &reports {
        println!(
            "Patch {}: {} -> {}",
            r.patch, r.base.pack_id, r.resultado.pack_id
        );
        println!("  SHA-256 do resultado: {}", r.resultado.sha256);
        for (k, n) in &r.contagens {
            println!("  {k}: {n}");
        }
        println!(
            "  Excluidos: {}  Padroes: {}",
            r.excluidos.len(),
            r.padroes.len()
        );
    }
    println!(
        "Pack gravado em {} (relatorio: {})",
        output.display(),
        report.display()
    );
    Ok(())
}

/// Data base padrao do pack de dados reais: a temporada seguinte ao cache de
/// 16/12/2026.
const DATA_REAIS: &str = "2027-01-01";
/// A lista de exclusao versionada; `--exclusao` soma outra a ela.
const EXCLUSAO: &str = include_str!("../../../data/reais/exclusao.txt");

/// `fetch`: baixa as fontes dos dados reais para o cache por data.
#[expect(clippy::print_stdout)]
fn run_fetch(args: &[String]) -> Result<()> {
    let (mut cache, mut data, mut paises, mut ano, mut forcar) =
        (None, fontes::hoje(), String::new(), 2027, false);
    let mut i = 0;
    while i < args.len() {
        let valor = || {
            args.get(i + 1)
                .cloned()
                .with_context(|| format!("falta valor de {}", args[i]))
        };
        match args[i].as_str() {
            "--cache" => cache = Some(PathBuf::from(valor()?)),
            "--data" => data = valor()?,
            "--paises" => paises = valor()?,
            "--ano" => ano = valor()?.parse().context("--ano: esperado um ano")?,
            "--forcar" => {
                forcar = true;
                i += 1;
                continue;
            }
            other => bail!("argumento desconhecido: {other}"),
        }
        i += 2;
    }
    let opcoes = fontes::OpcoesFetch {
        cache: cache.context("informe --cache <DIR>")?,
        data,
        paises: fontes::paises(&paises)?,
        ano,
        forcar,
    };
    let dir = fontes::fetch(&opcoes, &mut |linha| println!("{linha}"))?;
    println!(
        "Cache pronto em {} (fetch.json com os SHA-256)",
        dir.display()
    );
    Ok(())
}

/// `build`: o `.uaipack` de dados reais a partir do cache, mais o relatorio
/// de cobertura.
#[expect(clippy::print_stdout)]
fn run_build(args: &[String]) -> Result<()> {
    let (mut cache, mut output, mut relatorio) = (None, None, None);
    let (mut paises, mut data, mut exclusao) =
        (String::new(), DATA_REAIS.to_owned(), EXCLUSAO.to_owned());
    let mut i = 0;
    while i < args.len() {
        let valor = || {
            args.get(i + 1)
                .cloned()
                .with_context(|| format!("falta valor de {}", args[i]))
        };
        match args[i].as_str() {
            "--cache" => cache = Some(PathBuf::from(valor()?)),
            "--output" | "-o" => output = Some(PathBuf::from(valor()?)),
            "--relatorio" => relatorio = Some(PathBuf::from(valor()?)),
            "--paises" => paises = valor()?,
            "--date" => data = valor()?,
            "--exclusao" => {
                let arq = valor()?;
                exclusao.push('\n');
                exclusao
                    .push_str(&fs::read_to_string(&arq).with_context(|| format!("lendo {arq}"))?);
            }
            other => bail!("argumento desconhecido: {other}"),
        }
        i += 2;
    }
    let cache = cache.context("informe --cache <DIR>/<data>")?;
    let output = output.context("informe --output <SAIDA.uaipack>")?;
    let opcoes = reais::OpcoesBuild {
        paises: fontes::paises(&paises)?,
        data,
        exclusao: &exclusao,
    };
    let (bytes, cob) = reais::build_pack(&cache, &opcoes)?;
    if let Some(parent) = output.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    fs::write(&output, &bytes).with_context(|| format!("gravando {}", output.display()))?;
    let relatorio = relatorio.unwrap_or_else(|| output.with_extension("cobertura.json"));
    fs::write(&relatorio, serde_json::to_vec_pretty(&cob)?)
        .with_context(|| format!("gravando {}", relatorio.display()))?;
    println!(
        "Pack de dados reais: {} ({} bytes)",
        output.display(),
        cob.bytes
    );
    println!("  pack_id: {}", cob.pack_id);
    for p in &cob.paises {
        println!(
            "  {}: {} clubes {:?}, {} com elenco real, {} atletas reais, {} gerados, {} so no football.json",
            p.pais,
            p.clubes,
            p.clubes_por_divisao,
            p.com_elenco_real,
            p.atletas_reais,
            p.atletas_gerados,
            p.so_no_openfootball.len()
        );
        if let Some(t) = &p.temporada_terminada {
            println!(
                "    temporada {t} terminada: {} trocas de divisão",
                p.movimentos.len()
            );
        }
        for m in &p.movimentos {
            let estimado = if m.estimado { " (estimado)" } else { "" };
            println!("      {}: {} -> {}{estimado}", m.clube, m.de, m.para);
        }
    }
    println!(
        "  Excluidos pela lista: {}  Menores de idade fora: {}",
        cob.excluidos_pela_lista, cob.menores_de_idade
    );
    print_classicos(cob.classicos, &cob.classicos_fora);
    println!("  Relatorio: {}", relatorio.display());
    Ok(())
}

/// Frente RV: os classicos casados e o aviso de cada par que ficou de fora.
#[expect(clippy::print_stdout)]
fn print_classicos(casados: usize, fora: &[String]) {
    println!(
        "  Classicos:          {casados} casados, {} de fora",
        fora.len()
    );
    for f in fora {
        println!("    {f}");
    }
}

/// Arquivos ignorados e avisos, no `inspect` e no resumo da importacao.
#[expect(clippy::print_stdout)]
fn print_problems(dataset: &BrasfootDataset) {
    println!("  Arquivos ignorados: {}", dataset.skipped_files.len());
    for (file, why) in &dataset.skipped_files {
        println!("    {file}: {why}");
    }
    println!("  Avisos:             {}", dataset.warnings.len());
    for (file, why) in &dataset.warnings {
        println!("    {file}: {why}");
    }
}

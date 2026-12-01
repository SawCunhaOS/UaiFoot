//! Modelo tipado e carregador da base de arquivos do Brasfoot
//! (`teams/*.ban`, `conf_ligas_nacionais/*.cfg`, `conf_estadual/*.ces` e PNGs).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::java_ser::{JObject, JValue, parse_stream};

#[derive(Clone, Debug)]
pub struct BfPlayer {
    pub nome: String,
    pub pais: i32,
    pub idade: i32,
    /// `0`=GOL, `1`=LAT, `2`=ZAG, `3`=MEI, `4`=ATA.
    pub posicao: i32,
    /// `0`=Direito, `1`=Esquerdo.
    pub lado: i32,
    /// `1`=Titular/destaque, `0`=Reserva.
    pub status: i32,
    pub estrela: bool,
    pub top_mundial: bool,
    /// Caracteristicas `0..=13` (`best.aq.qM`).
    pub cr1: i32,
    pub cr2: i32,
    pub hash: i32,
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct BfTeam {
    pub id: i32,
    pub file_ref: String,
    pub nome: String,
    pub pais: i32,
    pub estado: i32,
    pub nivel: i32,
    /// `0`=Municipal .. `5`=Mundial.
    pub reputacao: i32,
    pub estadio: String,
    pub capacidade: i32,
    pub tecnico: String,
    pub tec_nac: i32,
    pub cor1: String,
    pub cor2: String,
    pub cor_base: i32,
    pub jogadores: Vec<BfPlayer>,
    pub juniores: Vec<BfPlayer>,
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct BfLeagueConfig {
    pub pais: i32,
    pub divisao: i32,
    pub nome: String,
    pub nome_divisao: String,
    pub n_times: i32,
    pub n_rebaixados: i32,
    pub dois_turnos: bool,
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct BfCountry {
    pub id: i32,
    pub code: String,
    pub nome: String,
    pub ligas: Vec<BfLeagueConfig>,
}

#[derive(Clone, Debug, Default)]
pub struct BfAssetIndex {
    /// Nome em minusculas (sem `.png`) -> caminho real do arquivo.
    pub team_escudos: BTreeMap<String, PathBuf>,
    pub team_escudos_mini: BTreeMap<String, PathBuf>,
    pub team_camisas1: BTreeMap<String, PathBuf>,
    pub team_camisas2: BTreeMap<String, PathBuf>,
    pub team_camisas3: BTreeMap<String, PathBuf>,
    pub selecao_escudos: BTreeMap<String, PathBuf>,
    pub selecao_camisas1: BTreeMap<String, PathBuf>,
    pub selecao_camisas2: BTreeMap<String, PathBuf>,
}

#[derive(Clone, Debug)]
pub struct BrasfootDataset {
    pub countries: BTreeMap<i32, BfCountry>,
    pub states: BTreeMap<i32, String>,
    pub teams: Vec<BfTeam>,
    pub assets: BfAssetIndex,
    pub skipped_ban_files: Vec<(String, String)>,
}

impl BrasfootDataset {
    /// Carrega toda a estrutura de um diretorio do Brasfoot (ex.: `AP/`).
    pub fn load(root: &Path) -> Result<Self> {
        let countries = load_countries(&root.join("conf_ligas_nacionais"))?;
        let states = load_states(&root.join("conf_estadual"))?;
        let (teams, skipped_ban_files) = load_teams(&root.join("teams"))?;
        let assets = index_assets(root)?;

        Ok(Self {
            countries,
            states,
            teams,
            assets,
            skipped_ban_files,
        })
    }
}

fn load_countries(dir: &Path) -> Result<BTreeMap<i32, BfCountry>> {
    let mut countries = BTreeMap::new();
    if !dir.is_dir() {
        return Ok(countries);
    }
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .with_context(|| format!("lendo {}", dir.display()))?
        .filter_map(|e| e.ok().map(|d| d.path()))
        .filter(|p| p.extension().is_some_and(|ext| ext == "cfg"))
        .collect();
    entries.sort();

    for path in entries {
        let code = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_uppercase();
        let bytes = fs::read(&path).with_context(|| format!("lendo {}", path.display()))?;
        let Ok(root) = parse_stream(&bytes) else {
            continue;
        };
        let Some(obj) = root.as_object() else {
            continue;
        };
        let mut ligas = Vec::new();
        for item in obj.list_field("a") {
            let Some(cfg) = item.as_object() else {
                continue;
            };
            ligas.push(BfLeagueConfig {
                pais: cfg.i32_field("pais"),
                divisao: cfg.i32_field("divisao"),
                nome: cfg.str_field("nome").unwrap_or(&code).trim().to_owned(),
                nome_divisao: cfg.str_field("nomeDivisao").unwrap_or("").trim().to_owned(),
                n_times: cfg.i32_field("nTimes"),
                n_rebaixados: cfg.i32_field("nRebaixados"),
                dois_turnos: cfg.bool_field("doisTurnos"),
            });
        }
        ligas.sort_by_key(|l| l.divisao);
        if let Some(first) = ligas.first() {
            let id = first.pais;
            let nome = if first.nome.is_empty() {
                code.clone()
            } else {
                first.nome.clone()
            };
            countries.insert(
                id,
                BfCountry {
                    id,
                    code,
                    nome,
                    ligas,
                },
            );
        }
    }
    Ok(countries)
}

fn load_states(dir: &Path) -> Result<BTreeMap<i32, String>> {
    let mut states = BTreeMap::new();
    if !dir.is_dir() {
        return Ok(states);
    }
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .with_context(|| format!("lendo {}", dir.display()))?
        .filter_map(|e| e.ok().map(|d| d.path()))
        .filter(|p| p.extension().is_some_and(|ext| ext == "ces"))
        .collect();
    entries.sort();

    for path in entries {
        let uf = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_uppercase();
        let bytes = fs::read(&path).with_context(|| format!("lendo {}", path.display()))?;
        let Ok(root) = parse_stream(&bytes) else {
            continue;
        };
        if let Some(obj) = root.as_object()
            && let Some(first) = obj.list_field("a").first().and_then(JValue::as_object)
        {
            states.insert(first.i32_field("id"), uf);
        }
    }
    Ok(states)
}

type LoadedTeams = (Vec<BfTeam>, Vec<(String, String)>);

fn load_teams(dir: &Path) -> Result<LoadedTeams> {
    let mut teams = Vec::new();
    let mut skipped = Vec::new();
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .with_context(|| format!("lendo {}", dir.display()))?
        .filter_map(|e| e.ok().map(|d| d.path()))
        .filter(|p| p.extension().is_some_and(|ext| ext == "ban"))
        .collect();
    entries.sort();

    for path in entries {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_owned();
        let bytes = fs::read(&path).with_context(|| format!("lendo {}", path.display()))?;
        match parse_team(&bytes, &stem) {
            Ok(team) => teams.push(team),
            Err(err) => skipped.push((stem, err.to_string())),
        }
    }
    Ok((teams, skipped))
}

fn parse_team(bytes: &[u8], fallback_ref: &str) -> Result<BfTeam> {
    let root = parse_stream(bytes)?;
    let obj = root.as_object().context("raiz de .ban nao e objeto")?;
    let file_ref = obj
        .str_field("d")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback_ref)
        .to_owned();
    let nome = obj
        .str_field("e")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&file_ref)
        .to_owned();
    let estadio = obj
        .str_field("f")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map_or_else(|| format!("Estadio {nome}"), str::to_owned);
    let tecnico = obj
        .str_field("h")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Tecnico")
        .to_owned();
    let cor1 = normalize_hex(obj.str_field("cor1"), "#1b2a49");
    let cor2 = normalize_hex(obj.str_field("cor2"), "#ffffff");

    let jogadores = parse_players(obj.list_field("l"));
    let juniores = parse_players(obj.list_field("m"));

    Ok(BfTeam {
        id: obj.i32_field("id"),
        file_ref,
        nome,
        pais: obj.i32_field("a"),
        estado: obj.i32_field("b"),
        nivel: obj.i32_field("c"),
        reputacao: obj.i32_field("n"),
        estadio,
        capacidade: obj.i32_field("g").max(1_000),
        tecnico,
        tec_nac: obj.i32_field("i"),
        cor1,
        cor2,
        cor_base: obj.i32_field("o"),
        jogadores,
        juniores,
    })
}

fn parse_players(items: &[JValue]) -> Vec<BfPlayer> {
    items
        .iter()
        .filter_map(JValue::as_object)
        .map(parse_player)
        .collect()
}

fn parse_player(obj: &JObject) -> BfPlayer {
    BfPlayer {
        nome: obj
            .str_field("a")
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("Jogador")
            .to_owned(),
        pais: obj.i32_field("c"),
        idade: obj.i32_field("d").clamp(15, 45),
        posicao: obj.i32_field("e"),
        lado: obj.i32_field("i"),
        status: obj.i32_field("f"),
        estrela: obj.bool_field("b"),
        top_mundial: obj.bool_field("j"),
        cr1: obj.i32_field("g"),
        cr2: obj.i32_field("h"),
        hash: obj.i32_field("hash").clamp(0, 100),
    }
}

fn normalize_hex(raw: Option<&str>, fallback: &str) -> String {
    if let Some(s) = raw {
        let trimmed = s.trim();
        if let Some(hex) = trimmed.strip_prefix('#')
            && hex.len() == 6
            && hex.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return format!("#{}", hex.to_ascii_lowercase());
        }
    }
    fallback.to_owned()
}

fn index_assets(root: &Path) -> Result<BfAssetIndex> {
    let teams = root.join("teams");
    let selecoes = root.join("selecoes");
    Ok(BfAssetIndex {
        team_escudos: index_png_dir(&teams.join("escudos"))?,
        team_escudos_mini: index_png_dir(&teams.join("escudosMini"))?,
        team_camisas1: index_png_dir(&teams.join("camisas"))?,
        team_camisas2: index_png_dir(&teams.join("camisas2"))?,
        team_camisas3: index_png_dir(&teams.join("camisas3"))?,
        selecao_escudos: index_png_dir(&selecoes.join("escudos"))?,
        selecao_camisas1: index_png_dir(&selecoes.join("camisas"))?,
        selecao_camisas2: index_png_dir(&selecoes.join("camisas2"))?,
    })
}

fn index_png_dir(dir: &Path) -> Result<BTreeMap<String, PathBuf>> {
    let mut map = BTreeMap::new();
    if !dir.is_dir() {
        return Ok(map);
    }
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .with_context(|| format!("lendo {}", dir.display()))?
        .filter_map(|e| e.ok().map(|d| d.path()))
        .collect();
    entries.sort();
    for path in entries {
        if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("png"))
            && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
        {
            map.entry(stem.to_lowercase()).or_insert(path);
        }
    }
    Ok(map)
}

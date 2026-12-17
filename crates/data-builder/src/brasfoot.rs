//! Modelo tipado e carregador da base de arquivos do Brasfoot
//! (`teams/*.ban`, `conf_ligas_nacionais/*.cfg`, `conf_estadual/*.ces` e PNGs).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::java_ser::{JObject, JValue, parse_stream};

#[derive(Clone, Debug, Default)]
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
    /// Faixa de potencial `1..=10`; `0` = desconhecido (arquivos de ferramentas).
    pub hash: i32,
    /// Id estavel do jogador na base; `0` = sem id.
    pub tid: i32,
    /// Id ja pronto no pack (dados reais: `wd<QID>`); tem precedencia sobre `tid`.
    pub id_fonte: Option<String>,
    /// Data de nascimento real `AAAA-MM-DD`; sem ela, sai sintetizada da idade.
    pub nascimento: Option<String>,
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
    /// Versao do formato do `.ban`; so [`BAN_VERSION`] e conhecida.
    pub vid: i32,
    pub jogadores: Vec<BfPlayer>,
    pub juniores: Vec<BfPlayer>,
    /// Ano de fundacao (o `.ban` nao traz; os dados reais sim).
    pub fundacao: Option<u16>,
}

/// Uma divisao do `.cfg` (`est.ConfigLigaType`). Ficam de fora `valido` e
/// `versaoArquivo` (metadados do editor), `doisTurnos` (o Brasfoot o ignora
/// nas ligas nacionais: os turnos saem do tamanho e da `formula`) e a ida e
/// volta do playoff de rebaixamento, que o UaiFoot nao joga
/// (`Docs/brasfoot-formulas.md`).
#[derive(Clone, Debug, Default)]
pub struct BfLeagueConfig {
    pub pais: i32,
    pub divisao: i32,
    pub nome: String,
    pub nome_divisao: String,
    pub n_times: i32,
    pub n_rebaixados: i32,
    pub rebaixados_direto: i32,
    /// Numero de turnos das ligas de 10, 12 e 14 clubes (`numeroTurnos` em
    /// `best.Z`); veja `formulas::turnos_nacionais`.
    pub formula: i32,
    pub desempate: i32,
    pub n_grupos: i32,
    pub jogos_dentro_grupo: bool,
    pub melhores_terceiros: bool,
    pub classifica_pelo_geral: bool,
    pub rebaixado_pelo_grupo: bool,
    pub times_mata_mata: i32,
    /// Ida e volta por rodada do mata-mata.
    pub ida_volta_mata_mata: Vec<bool>,
    /// Vagas de acesso decididas no playoff (`f.B.BQ`): 1 = os 4 seguintes
    /// ao acesso direto jogam semifinal e final; 2 = so a semifinal, e os 2
    /// vencedores sobem. O Brasfoot zera valores fora de 0 a 2.
    pub vagas_sobem_mata_mata: i32,
    /// Ida e volta por rodada do playoff de acesso, da 1a a final.
    pub ida_volta_mata_mata_sobe: Vec<bool>,
    pub playoff_rebaixamento: i32,
}

/// Uma divisao do estadual (`est.ConfigEstadualType`, no `.ces`).
#[derive(Clone, Debug, Default)]
pub struct BfStateDivision {
    pub divisao: i32,
    pub formula: i32,
    pub desempate: i32,
    pub n_rebaixados: i32,
    /// Por rodada das finais: `2` = ida e volta.
    pub finais_ida_volta: Vec<i32>,
}

/// Um estado do `conf_estadual/<UF>.ces`.
#[derive(Clone, Debug)]
pub struct BfState {
    pub uf: String,
    pub divisoes: Vec<BfStateDivision>,
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct BfCountry {
    pub id: i32,
    pub code: String,
    pub nome: String,
    pub ligas: Vec<BfLeagueConfig>,
    /// Forca do pais `0..=10` fixada pela fonte; `None` = estimada pela
    /// piramide (`convert::country_strength`).
    pub forca: Option<i32>,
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
    /// Frente BF: tacas de `trofeus/` (`tr_nacional_bra_d2`, `tr_estadual_mg`,
    /// `tr_libertadores`...), pelo nome em minusculas.
    pub trofeus: BTreeMap<String, PathBuf>,
}

#[derive(Clone, Debug)]
pub struct BrasfootDataset {
    pub countries: BTreeMap<i32, BfCountry>,
    /// Id do estado no `.ban` -> estadual.
    pub states: BTreeMap<i32, BfState>,
    pub teams: Vec<BfTeam>,
    pub assets: BfAssetIndex,
    /// Arquivos (`.ban`, `.cfg`, `.ces`) que nao deu para ler: `(arquivo, motivo)`.
    pub skipped_files: Vec<(String, String)>,
    /// Clubes lidos com ressalva: `(arquivo, aviso)`.
    pub warnings: Vec<(String, String)>,
}

/// A unica versao de `.ban` conhecida.
pub const BAN_VERSION: i32 = 185;

/// Avisos de um clube lido: versao desconhecida e elenco invalido (o Brasfoot
/// exige 1 goleiro e 11 de linha).
pub fn team_warnings(t: &BfTeam) -> Vec<String> {
    let mut out = Vec::new();
    if t.vid != BAN_VERSION {
        out.push(format!("versao {} (conhecida: {BAN_VERSION})", t.vid));
    }
    let gk = t.jogadores.iter().filter(|p| p.posicao == 0).count();
    let field = t.jogadores.len() - gk;
    if gk < 1 || field < 11 {
        out.push(format!(
            "elenco invalido: {gk} goleiro(s) e {field} de linha (completado com gerados)"
        ));
    }
    out
}

impl BrasfootDataset {
    /// Carrega toda a estrutura de um diretorio do Brasfoot (ex.: `AP/`).
    pub fn load(root: &Path) -> Result<Self> {
        let mut skipped_files = Vec::new();
        let countries = load_countries(&root.join("conf_ligas_nacionais"), &mut skipped_files)?;
        let states = load_states(&root.join("conf_estadual"), &mut skipped_files)?;
        let teams = load_teams(&root.join("teams"), &mut skipped_files)?;
        let assets = index_assets(root)?;
        let warnings = teams
            .iter()
            .flat_map(|t| {
                team_warnings(t)
                    .into_iter()
                    .map(|w| (format!("{}.ban", t.file_ref), w))
            })
            .collect();

        Ok(Self {
            countries,
            states,
            teams,
            assets,
            skipped_files,
            warnings,
        })
    }
}

/// Nome do arquivo para o relatorio.
fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn load_countries(
    dir: &Path,
    skipped: &mut Vec<(String, String)>,
) -> Result<BTreeMap<i32, BfCountry>> {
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
        let root = match parse_stream(&bytes) {
            Ok(r) => r,
            Err(e) => {
                skipped.push((file_name(&path), e.to_string()));
                continue;
            }
        };
        let Some(obj) = root.as_object() else {
            skipped.push((file_name(&path), "raiz nao e objeto".into()));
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
                rebaixados_direto: cfg.i32_field("rebaixadosDireto"),
                formula: cfg.i32_field("formula"),
                desempate: cfg.i32_field("desempate"),
                n_grupos: cfg.i32_field("nGrupos"),
                jogos_dentro_grupo: cfg.bool_field("jogosDentroGrupo"),
                melhores_terceiros: cfg.bool_field("melhoresTerceiros"),
                classifica_pelo_geral: cfg.bool_field("classificaPeloGeral"),
                rebaixado_pelo_grupo: cfg.bool_field("rebaixadoPeloGrupo"),
                times_mata_mata: cfg.i32_field("numeroTimesMataMata"),
                ida_volta_mata_mata: array(cfg, "duasVoltasMataMata", JValue::as_bool),
                vagas_sobem_mata_mata: cfg.i32_field("vagasSobemPeloMataMata"),
                ida_volta_mata_mata_sobe: array(cfg, "duasVoltasMataMataSobe", JValue::as_bool),
                playoff_rebaixamento: cfg.i32_field("playoffRebaixamento"),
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
                    forca: None,
                },
            );
        }
    }
    Ok(countries)
}

/// Os itens de um campo array (`[Z`, `[I`); vazio se faltar.
fn array<T>(obj: &JObject, key: &str, item: impl Fn(&JValue) -> Option<T>) -> Vec<T> {
    match obj.fields.get(key) {
        Some(JValue::Array(items)) => items.iter().filter_map(item).collect(),
        _ => Vec::new(),
    }
}

fn load_states(dir: &Path, skipped: &mut Vec<(String, String)>) -> Result<BTreeMap<i32, BfState>> {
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
        let root = match parse_stream(&bytes) {
            Ok(r) => r,
            Err(e) => {
                skipped.push((file_name(&path), e.to_string()));
                continue;
            }
        };
        let divs: Vec<&JObject> = root
            .as_object()
            .map(|o| {
                o.list_field("a")
                    .iter()
                    .filter_map(JValue::as_object)
                    .collect()
            })
            .unwrap_or_default();
        if let Some(first) = divs.first() {
            let mut divisoes: Vec<BfStateDivision> = divs
                .iter()
                .map(|d| BfStateDivision {
                    divisao: d.i32_field("divisao"),
                    formula: d.i32_field("formula"),
                    desempate: d.i32_field("desempate"),
                    n_rebaixados: d.i32_field("nRebaixados"),
                    finais_ida_volta: array(d, "finaisIdaVolta", JValue::as_i32),
                })
                .collect();
            divisoes.sort_by_key(|d| d.divisao);
            states.insert(first.i32_field("id"), BfState { uf, divisoes });
        } else {
            skipped.push((file_name(&path), "sem configuracao de estadual".into()));
        }
    }
    Ok(states)
}

fn load_teams(dir: &Path, skipped: &mut Vec<(String, String)>) -> Result<Vec<BfTeam>> {
    let mut teams = Vec::new();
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
            Ok(team) if e_sem_contrato(&team.nome) => skipped.push((
                format!("{stem}.ban"),
                "clube \"Sem Contrato\" do Brasfoot (banco de livres), fora do pack".into(),
            )),
            Ok(team) => teams.push(team),
            Err(err) => skipped.push((format!("{stem}.ban"), err.to_string())),
        }
    }
    Ok(teams)
}

/// Os clubes "Sem Contrato N" da base nao sao clubes: o Brasfoot guarda neles
/// o banco de atletas livres. O pais deles cai no primeiro da lista (AFG), e
/// eles entravam na 1a divisao do Afeganistao, assumiveis. O UaiFoot gera o
/// proprio banco de livres, entao o importador os deixa de fora.
pub(crate) fn e_sem_contrato(nome: &str) -> bool {
    nome.trim()
        .to_lowercase()
        .strip_prefix("sem contrato")
        .is_some_and(|resto| resto.trim().chars().all(|c| c.is_ascii_digit()))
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
        vid: obj.i32_field("vid"),
        jogadores,
        juniores,
        fundacao: None,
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
        tid: obj.i32_field("tid"),
        ..BfPlayer::default()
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
        trofeus: index_png_dir(&root.join("trofeus"))?,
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

#[cfg(test)]
mod testes_sem_contrato {
    use super::e_sem_contrato;

    #[test]
    fn sem_contrato_numerado_e_banco_de_livres() {
        for nome in ["Sem Contrato", " Sem Contrato 16", "SEM CONTRATO 19"] {
            assert!(e_sem_contrato(nome), "{nome}");
        }
    }

    #[test]
    fn clube_de_verdade_nao_e_sem_contrato() {
        for nome in ["Sem Contrato FC", "Kirivong Sok Sem Chey", "Santos"] {
            assert!(!e_sem_contrato(nome), "{nome}");
        }
    }
}

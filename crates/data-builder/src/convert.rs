//! Conversao deterministica de `BrasfootDataset` para `uaifoot_pack::Files`
//! e `.uaipack` validado.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use uaifoot_pack::rules::{
    Calendario, Confederation, DiaDoAno, DrawConstraint, EliminationDef, EntrySource, HomeRule,
    LegMode, OfertasRules, StageDef, ZoneKind,
};
use uaifoot_pack::schema::{
    Attributes, Clube, Cores, Estadio, Estado, Familiarity, GeracaoSelecao, GoalkeeperAttrs,
    Jogador, MentalAttrs, Pessoa, PhysicalAttrs, Position, Selecao, Setor, TechnicalAttrs, TraitId,
    Uniforme,
};
use uaifoot_pack::{Files, Pack, PackManifest, SCHEMA_VERSION, build};

use crate::brasfoot::{
    BfAssetIndex, BfLeagueConfig, BfPlayer, BfStateDivision, BfTeam, BrasfootDataset,
};
use crate::build::{copa_conmebol, copa_continental_das_posicoes};
use crate::classicos::{self, ClubeRef};
use crate::competitions::{
    REGIONAIS, Simplified, VIRADA_EUROPEIA, copa_nacional, definicao, janela_estadual,
    janela_europeia, janela_nacional, regional, supercopa,
};
use crate::competitions::{push_zona, zona};
use crate::fallback_png::{generate_jersey_png, generate_shield_png};
use crate::formulas::{
    MIN_ESTADUAL, PAULISTA_GRUPOS, Peca, clubes_do_estadual, estadual, formula_real, intercalar,
    national, nome_estadual, renovacoes,
};
use crate::nomes;
use crate::paises::nome_do_pais;
use crate::selecoes::{self, Nacao};

const DEFAULT_RULES_PADRAO: &[u8] = include_bytes!("../../../data/mini/regras/padrao.ron");
const DEFAULT_RULES_JOGADORES: &[u8] = include_bytes!("../../../data/mini/regras/jogadores.ron");
const PNG_MAGIC: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
/// Teto de clubes de uma divisao importada: turno unico cabe no calendario.
const MAX_CLUBES_DIVISAO: usize = 80;

#[derive(Clone, Debug)]
pub struct ConvertOptions {
    pub pack_name: String,
    pub pack_date: String,
    /// Siglas de paises (ex.: `["BRA"]`). Vazio = todos os paises.
    pub countries: BTreeSet<String>,
    pub with_assets: bool,
    pub with_mini_escudos: bool,
    /// Quando true, gera PNGs padrao de escudo e camisas 1/2 nas cores do clube
    /// sempre que a base do Brasfoot nao tiver a imagem correspondente.
    pub generate_missing_assets: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ConvertStats {
    pub countries: usize,
    pub clubs: usize,
    pub stadiums: usize,
    pub players_prof: usize,
    pub players_jun: usize,
    pub players_generated: usize,
    pub competitions: usize,
    pub assets_escudos: usize,
    pub assets_escudos_mini: usize,
    pub assets_camisas: usize,
    pub assets_generated: usize,
    /// Frente BF: competicoes com a taca do Brasfoot (`assets/trofeus/`), as
    /// que ficam com o trofeu padrao do jogo e os bytes das tacas no pack.
    pub trofeus_brasfoot: usize,
    pub trofeus_padrao: usize,
    pub trofeus_bytes: usize,
    pub pack_bytes: usize,
    pub pack_id: String,
    /// Regulamentos do Brasfoot sem equivalente: motivo -> competicoes.
    pub simplified: Simplified,
    /// Frente RV: pares da tabela de classicos casados no pack.
    pub classicos: usize,
    /// Frente RV: pares nao casados, com o motivo (aviso, nunca erro).
    pub classicos_fora: Vec<String>,
}

/// Insumos da forca dos jogadores de um clube (I5).
#[derive(Clone, Copy, Debug)]
struct ClubStrength {
    /// Nivel do clube no `.ban` (~1..=25).
    nivel: i32,
    /// Divisao em que o clube entrou (1 = elite).
    divisao: i32,
    /// Forca do pais, `0..=10` ([`country_strength`]).
    pais: i32,
}

/// Clubes que sobem e que caem entre duas divisoes vizinhas de um estadual
/// (decisao do usuario, 17/12/2026): os 4 primeiros da de baixo e os 4
/// ultimos da de cima. As Series nacionais seguem o `.cfg`.
pub const TROCA_ESTADUAL: u16 = 4;

/// A troca entre duas divisoes vizinhas quando uma delas e pequena demais
/// para [`TROCA_ESTADUAL`] (decisao do usuario, 17/12/2026).
pub const TROCA_ESTADUAL_REDUZIDA: u16 = 2;

/// Divisao estadual com menos clubes troca [`TROCA_ESTADUAL_REDUZIDA`].
pub const MIN_CLUBES_TROCA_ESTADUAL: u16 = 8;

/// A troca entre cada par de divisoes vizinhas de um estadual, de cima para
/// baixo, pelos `clubes` de cada divisao. Vale [`TROCA_ESTADUAL`], ou
/// [`TROCA_ESTADUAL_REDUZIDA`] se uma das duas e pequena: tem menos de
/// [`MIN_CLUBES_TROCA_ESTADUAL`] clubes ou, com a troca de 4 para cada
/// vizinha, trocaria todos (a divisao do meio de 8 clubes: AP, ES, MA e RN no
/// Brasfoot). Decisao do usuario, 17/12/2026.
pub fn trocas_estaduais(clubes: &[u16]) -> Vec<u16> {
    let pequena = |j: usize| {
        let vizinhas = u16::from(j > 0) + u16::from(j + 1 < clubes.len());
        clubes[j] < MIN_CLUBES_TROCA_ESTADUAL || vizinhas * TROCA_ESTADUAL >= clubes[j]
    };
    (1..clubes.len())
        .map(|i| {
            if pequena(i - 1) || pequena(i) {
                TROCA_ESTADUAL_REDUZIDA
            } else {
                TROCA_ESTADUAL
            }
        })
        .collect()
}

pub fn convert_to_pack(
    dataset: &BrasfootDataset,
    options: &ConvertOptions,
) -> Result<(Files, Vec<u8>, Pack, ConvertStats)> {
    let base_year = parse_year(&options.pack_date)?;
    let selected_country_ids = resolve_country_filter(dataset, &options.countries)?;

    let mut selected_teams: Vec<&BfTeam> = dataset
        .teams
        .iter()
        .filter(|t| selected_country_ids.is_empty() || selected_country_ids.contains(&t.pais))
        .collect();
    if selected_teams.is_empty() {
        bail!("nenhum clube encontrado para o filtro selecionado");
    }
    // Ordem deterministica: mais fortes primeiro, depois por file_ref.
    selected_teams.sort_by(|a, b| {
        b.nivel
            .cmp(&a.nivel)
            .then_with(|| b.reputacao.cmp(&a.reputacao))
            .then_with(|| a.file_ref.cmp(&b.file_ref))
    });

    // Divisoes: os clubes de cada pais, do mais forte ao mais fraco, enchem as
    // ligas do `.cfg` na ordem; os que sobram ficam uma divisao abaixo.
    let mut by_country: BTreeMap<i32, Vec<usize>> = BTreeMap::new();
    for (i, t) in selected_teams.iter().enumerate() {
        by_country.entry(t.pais).or_default().push(i);
    }
    let mut divisao = vec![1i32; selected_teams.len()];
    let mut plano: Vec<(i32, &BfLeagueConfig, Vec<usize>)> = Vec::new();
    for (&pais, idxs) in &by_country {
        let ligas = dataset
            .countries
            .get(&pais)
            .map_or(&[][..], |c| c.ligas.as_slice());
        let (mut cursor, mut ultima) = (0usize, 0i32);
        for liga in ligas {
            if liga.n_times < 2 {
                continue;
            }
            let available = idxs.len() - cursor;
            if available < 2 {
                break;
            }
            let take = usize::try_from(liga.n_times)
                .unwrap_or(0)
                .min(MAX_CLUBES_DIVISAO)
                .min(available);
            let ids = idxs[cursor..cursor + take].to_vec();
            ultima = liga.divisao.max(1);
            for &i in &ids {
                divisao[i] = ultima;
            }
            cursor += take;
            plano.push((pais, liga, ids));
        }
        for &i in &idxs[cursor..] {
            divisao[i] = ultima + 1;
        }
    }
    let mut forca_pais: BTreeMap<i32, i32> = by_country
        .keys()
        .map(|&p| (p, country_strength(dataset, p)))
        .collect();
    let bra_id = dataset
        .countries
        .values()
        .find(|c| c.code == "BRA")
        .map(|c| c.id);

    let forca_selecao = forca_das_selecoes(dataset);
    let mut estrangeiros = estrangeiros_do_recorte(dataset, &selected_country_ids, &forca_selecao);
    // frente SD: as vagas das continentais vao aos clubes reais da base, os
    // mais fortes de cada pais, no fim da lista (fora das divisoes); a
    // selecao so gera os que a base nao tem
    let de_liga = selected_teams.len();
    for (&pais, n) in &mut estrangeiros.clubes {
        let reais = clubes_continentais(dataset, pais, usize::from(*n));
        *n -= u16::try_from(reais.len()).unwrap_or(*n);
        selected_teams.extend(reais);
    }
    divisao.resize(selected_teams.len(), 1);
    for t in &selected_teams[de_liga..] {
        forca_pais
            .entry(t.pais)
            .or_insert_with(|| country_strength(dataset, t.pais));
    }

    // Coleta todos os IDs de paises referenciados (clubes, tecnicos, jogadores
    // e os paises que geram clubes para as continentais).
    let mut needed_country_ids: BTreeSet<i32> = estrangeiros.clubes.keys().copied().collect();
    for team in &selected_teams {
        needed_country_ids.insert(team.pais);
        needed_country_ids.insert(team.tec_nac);
        for p in team.jogadores.iter().chain(&team.juniores) {
            needed_country_ids.insert(p.pais);
        }
    }

    let mut files = Files::new();
    let mut stats = ConvertStats::default();

    // 1. Manifesto e regras padrao
    let manifest = PackManifest {
        schema_version: SCHEMA_VERSION,
        name: slugify(&options.pack_name, "brasfoot", 48),
        date: options.pack_date.clone(),
        pack_id: String::new(),
    };
    files.insert("manifest.ron".to_owned(), manifest.to_bytes()?);
    files.insert(
        "regras/padrao.ron".to_owned(),
        DEFAULT_RULES_PADRAO.to_vec(),
    );
    files.insert(
        "regras/jogadores.ron".to_owned(),
        DEFAULT_RULES_JOGADORES.to_vec(),
    );
    files.insert("arbitros.json".to_owned(), b"[]".to_vec());

    // 2. Selecoes (paises), com a geracao: o `new_game` completa o elenco
    // da selecao cujos atletas nao estao no mundo (pais fora do recorte)
    let mut country_slugs: BTreeMap<i32, String> = BTreeMap::new();
    let mut used_country_slugs = BTreeSet::new();
    let mut nacoes = Vec::new();
    for &pais_id in &needed_country_ids {
        let (code, nome) = match dataset.countries.get(&pais_id) {
            // o `nome` do `.cfg` e o da liga ("Brasileirão"), nao o do pais
            Some(c) => (
                c.code.clone(),
                nome_do_pais(&c.code).map_or_else(|| c.nome.clone(), str::to_owned),
            ),
            None => (format!("p{pais_id}"), format!("Pais {pais_id}")),
        };
        let base_slug = slugify(&code, &format!("p{pais_id}"), 24);
        let slug = unique_slug(&base_slug, &mut used_country_slugs);
        let confederacao = confederacao_brasfoot(&code);
        let geracao = confederacao.map(|c| {
            let (nomes, sobrenomes) = nomes::da_selecao(&code, Some(c));
            let forca = forca_selecao
                .get(&pais_id)
                .copied()
                .unwrap_or(FORCA_SEM_ATLETAS);
            nacoes.push(Nacao {
                id: slug.clone(),
                confederacao: c,
                forca,
            });
            GeracaoSelecao {
                forca,
                confederacao: c,
                nomes,
                sobrenomes,
                // os clubes das continentais saem das ligas; so no pack com
                // recorte de paises os de fora geram as vagas que faltam
                clubes: estrangeiros.clubes.get(&pais_id).copied().unwrap_or(0),
            }
        });
        let selecao = Selecao {
            id: slug.clone(),
            nome,
            cores: country_colors(&code),
            geracao,
            confederacao,
        };
        files.insert(
            format!("selecoes/{slug}.json"),
            serde_json::to_vec(&selecao)?,
        );
        if options.with_assets {
            add_selecao_assets(&mut files, &mut stats, &dataset.assets, &code, &slug)?;
        }
        country_slugs.insert(pais_id, slug);
        stats.countries += 1;
    }

    // 3. Clubes, estadios, jogadores e assets
    let mut used_club_slugs = BTreeSet::new();
    let mut used_stadium_slugs = BTreeSet::new();
    let mut stadiums_by_key: BTreeMap<(String, String), Estadio> = BTreeMap::new();
    let mut club_ids: Vec<String> = Vec::with_capacity(selected_teams.len());
    // `(id, nome, pais, UF, nivel)` de cada clube, para casar os classicos curados
    let mut fichas: Vec<(String, String, String, Option<String>, i32)> = Vec::new();
    let mut player_seq: u32 = 0;
    // `tid` da base vira id estavel (`bf<tid>`); repetido ou zero usa a sequencia
    let mut used_tids: BTreeSet<i32> = BTreeSet::new();
    // os nomes reais da base (todos os clubes, nao so os escolhidos): nenhum
    // gerado pode sair com o nome de um deles
    let nomes_reais: BTreeSet<String> = dataset
        .teams
        .iter()
        .flat_map(|t| t.jogadores.iter().chain(&t.juniores))
        .map(|p| p.nome.to_lowercase())
        .collect();

    for (idx, team) in selected_teams.iter().enumerate() {
        let forca = ClubStrength {
            nivel: team.nivel,
            divisao: divisao[idx],
            pais: forca_pais.get(&team.pais).copied().unwrap_or(0),
        };
        let pais_slug = country_slugs
            .get(&team.pais)
            .cloned()
            .unwrap_or_else(|| format!("p{}", team.pais));
        let tec_pais_slug = country_slugs
            .get(&team.tec_nac)
            .cloned()
            .unwrap_or_else(|| pais_slug.clone());

        let base_club = slugify(&team.file_ref, &slugify(&team.nome, "clube", 40), 48);
        let club_id = unique_slug(&base_club, &mut used_club_slugs);

        // Estadio deduplicado por (pais, nome normalizado)
        let est_base = slugify(&team.estadio, &format!("estadio-{club_id}"), 48);
        let est_key = (pais_slug.clone(), est_base.clone());
        let estadio_id = if let Some(existing) = stadiums_by_key.get_mut(&est_key) {
            let cap = u32::try_from(team.capacidade).unwrap_or(10_000);
            if cap > existing.capacidade {
                existing.capacidade = cap;
            }
            existing.id.clone()
        } else {
            let eid = unique_slug(&est_base, &mut used_stadium_slugs);
            let estadio = Estadio {
                id: eid.clone(),
                nome: team.estadio.clone(),
                capacidade: u32::try_from(team.capacidade).unwrap_or(10_000),
                altitude_m: 0,
            };
            stadiums_by_key.insert(est_key, estadio);
            eid
        };

        let mut profissionais = Vec::with_capacity(team.jogadores.len().max(23));
        for p in &team.jogadores {
            player_seq += 1;
            let p_pais = country_slugs
                .get(&p.pais)
                .cloned()
                .unwrap_or_else(|| pais_slug.clone());
            profissionais.push(convert_player(
                p,
                forca,
                &p.id_fonte
                    .clone()
                    .unwrap_or_else(|| player_id(p.tid, player_seq, &mut used_tids)),
                p_pais,
                base_year,
                false,
            ));
        }

        let mut juniores = Vec::with_capacity(team.juniores.len().max(7));
        for p in &team.juniores {
            player_seq += 1;
            let p_pais = country_slugs
                .get(&p.pais)
                .cloned()
                .unwrap_or_else(|| pais_slug.clone());
            juniores.push(convert_player(
                p,
                forca,
                &p.id_fonte
                    .clone()
                    .unwrap_or_else(|| player_id(p.tid, player_seq, &mut used_tids)),
                p_pais,
                base_year,
                true,
            ));
        }

        let sigla_clube = dataset
            .countries
            .get(&team.pais)
            .map(|c| c.code.clone())
            .unwrap_or_default();
        // Garante cotas minimas do validador do UaiFoot (>= 23 prof com 3/8/7/5 e >= 7 jun)
        let generated = ensure_squad_quotas(
            &mut profissionais,
            &mut juniores,
            (&club_id, &sigla_clube, &nomes_reais),
            &mut player_seq,
            |p, seq, junior| {
                let id = format!("j{seq}");
                convert_player(p, forca, &id, pais_slug.clone(), base_year, junior)
            },
        );
        stats.players_generated += generated;
        stats.players_prof += profissionais.len();
        stats.players_jun += juniores.len();

        let has_third_kit = dataset
            .assets
            .team_camisas3
            .contains_key(&team.file_ref.to_lowercase());
        let uniformes = build_uniforms(&team.cor1, &team.cor2, team.cor_base, has_third_kit);

        let tecnico = Pessoa {
            id: format!("t-{club_id}"),
            nome: team.tecnico.clone(),
            pais: tec_pais_slug,
            tatica: ((team.nivel.clamp(1, 25) * 18) / 25).clamp(4, 20) as u8,
        };

        let clube = Clube {
            id: club_id.clone(),
            nome: team.nome.clone(),
            pais: pais_slug,
            estadio: estadio_id,
            cores: Cores {
                primaria: team.cor1.clone(),
                secundaria: team.cor2.clone(),
            },
            uniformes,
            tecnico,
            profissionais,
            juniores,
            // so os clubes do Brasil tem UF (o `conf_estadual/` e brasileiro)
            estado: (Some(team.pais) == bra_id)
                .then(|| dataset.states.get(&team.estado).map(|s| s.uf.clone()))
                .flatten(),
            regiao: None,
            rivais: Vec::new(),
            // o `.ban` do Brasfoot nao traz fundacao nem titulos; os dados
            // reais trazem a fundacao
            fundacao: team.fundacao,
            titulos: Vec::new(),
            so_continental: idx >= de_liga,
        };
        fichas.push((
            clube.id.clone(),
            clube.nome.clone(),
            clube.pais.clone(),
            clube.estado.clone(),
            team.nivel,
        ));
        files.insert(
            format!("clubes/{club_id}.json"),
            serde_json::to_vec(&clube)?,
        );

        if options.with_assets {
            add_club_assets(
                &mut files,
                &mut stats,
                &dataset.assets,
                team,
                &club_id,
                options.with_mini_escudos,
                options.generate_missing_assets,
            )?;
        }

        club_ids.push(club_id);
        stats.clubs += 1;
    }

    // 3b. Frente RV: os classicos curados viram `rivais`. O `build` dos dados
    // reais tambem passa por aqui, entao os dois packs saem com a mesma regra.
    let refs: Vec<ClubeRef<'_>> = fichas
        .iter()
        .map(|(id, nome, pais, uf, nivel)| ClubeRef {
            id,
            nome,
            pais,
            estado: uf.as_deref(),
            nivel: *nivel,
        })
        .collect();
    let rv = classicos::casar(&classicos::ler(classicos::TABELA)?, &refs);
    for (id, rivais) in &rv.rivais {
        let path = format!("clubes/{id}.json");
        let raw = files.get(&path).with_context(|| format!("{path} sumiu"))?;
        let mut clube: Clube = serde_json::from_slice(raw)?;
        clube.rivais = rivais.iter().cloned().collect();
        files.insert(path, serde_json::to_vec(&clube)?);
    }
    stats.classicos = rv.casados;
    stats.classicos_fora = rv.fora;

    // Grava estadios deduplicados
    for estadio in stadiums_by_key.values() {
        files.insert(
            format!("estadios/{}.json", estadio.id),
            serde_json::to_vec(estadio)?,
        );
        stats.stadiums += 1;
    }

    // 4. Competicoes nacionais a partir dos `.cfg` (I1)
    let mut comp_ids = Vec::new();
    let mut used_comp_slugs = BTreeSet::new();
    let mut simplified = Simplified::new();
    // vagas das ligas de elite de cada confederacao nas copas continentais
    let mut ligas_de_elite: BTreeMap<Confederation, Vec<usize>> = BTreeMap::new();
    let mut inicio = 0;
    while inicio < plano.len() {
        let pais_id = plano[inicio].0;
        let fim = plano[inicio..]
            .iter()
            .position(|p| p.0 != pais_id)
            .map_or(plano.len(), |k| inicio + k);
        let grupo = &plano[inicio..fim];
        inicio = fim;
        let pais_slug = country_slugs
            .get(&pais_id)
            .cloned()
            .unwrap_or_else(|| format!("p{pais_id}"));
        let cruza = dataset
            .countries
            .get(&pais_id)
            .is_some_and(|c| temporada_cruza_o_ano(&c.code));
        // a ordem final de cada divisao (que decide acesso e rebaixamento)
        // sai de uma traducao de rascunho com as vagas da piramide: o
        // playoff de acesso so existe com vagas para subir
        let descem: Vec<u16> = grupo
            .iter()
            .map(|(_, liga, _)| {
                let d = if liga.rebaixados_direto > 0 {
                    liga.rebaixados_direto
                } else {
                    liga.n_rebaixados
                };
                u16::try_from(d).unwrap_or(0)
            })
            .collect();
        let divs: Vec<_> = grupo
            .iter()
            .enumerate()
            .map(|(k, (_, liga, idxs))| {
                let base_id = format!("{pais_slug}-div-{}", liga.divisao.max(1));
                let id = unique_slug(&base_id, &mut used_comp_slugs);
                let n = u16::try_from(idxs.len()).unwrap_or(0);
                let sobem = if k > 0 { descem[k - 1] } else { 0 };
                let desce = if k + 1 < grupo.len() { descem[k] } else { 0 };
                let ordem = national(&id, n, liga, sobem, desce, &mut Simplified::new()).ordem;
                (id, n, descem[k], ordem)
            })
            .collect();
        let renovacao = if divs.len() > 1 {
            let r = renovacoes(&divs);
            if r.is_none() {
                for (id, ..) in &divs {
                    simplified
                        .entry(
                            "acesso e rebaixamento nao fecham as contas: sem troca de divisao"
                                .to_owned(),
                        )
                        .or_default()
                        .push(id.clone());
                }
            }
            r
        } else {
            None
        };
        for (k, ((_, liga, idxs), (comp_id, n, ..))) in grupo.iter().zip(&divs).enumerate() {
            let (sobem, descem) = match &renovacao {
                Some(_) => (
                    if k > 0 { divs[k - 1].2 } else { 0 },
                    if k + 1 < divs.len() { divs[k].2 } else { 0 },
                ),
                None => (0, 0),
            };
            let fases = national(comp_id, *n, liga, sobem, descem, &mut simplified).fases;
            let pais = dataset.countries.get(&pais_id);
            let (nome, aviso) = nome_nacional(
                pais.map_or("", |c| c.code.as_str()),
                pais.map_or("", |c| c.nome.as_str()),
                &liga.nome,
                &nome_da_divisao(&liga.nome_divisao, liga.divisao),
                liga.divisao,
            );
            if let Some(aviso) = aviso {
                note_simplified(&mut simplified, comp_id, aviso);
            }
            let participantes = idxs.iter().map(|&i| club_ids[i].clone()).collect();
            let mut comp = definicao(comp_id, nome, base_year, participantes, fases);
            comp.var_disponivel = liga.divisao == 1;
            comp.var_padrao_ativo = liga.divisao == 1;
            // Story 20.1: as ligas europeias (e as que seguem o calendario
            // europeu) jogam de agosto a maio
            if cruza {
                comp.virada = Some(VIRADA_EUROPEIA);
                comp.window = Some(janela_europeia(&comp.fases));
            } else {
                comp.window = Some(janela_nacional(&comp.fases));
            }
            comp.renovacao = renovacao.as_ref().map(|r| r[k].clone());
            comp.divisao = u8::try_from(liga.divisao.max(1)).ok();
            let confederacao = dataset
                .countries
                .get(&pais_id)
                .and_then(|c| confederacao_brasfoot(&c.code));
            if let (Some(conf), Some(1)) = (confederacao, comp.divisao) {
                ligas_de_elite.entry(conf).or_default().push(idxs.len());
            }
            insert_competition(&mut files, &comp)?;
            if options.with_assets {
                let code = pais.map(|c| c.code.to_lowercase()).unwrap_or_default();
                let d = liga.divisao.max(1);
                let mut chaves = vec![format!("tr_nacional_{code}_d{d}")];
                if d == 1 {
                    chaves.push(format!("tr_nacional_{code}"));
                }
                add_trofeu(&mut files, &mut stats, &dataset.assets, comp_id, &chaves)?;
            }
            comp_ids.push(comp_id.clone());
            stats.competitions += 1;
        }
        // a copa nacional, que a base nao descreve: os clubes das divisoes,
        // na ordem delas, depois das ligas na prioridade do calendario
        let pais = dataset.countries.get(&pais_id);
        let code = pais.map_or("", |c| c.code.as_str());
        let participantes: Vec<String> = grupo
            .iter()
            .flat_map(|(_, _, idxs)| idxs.iter().map(|&i| club_ids[i].clone()))
            .collect();
        let pecas: Vec<(&str, u16, &[Peca])> = divs
            .iter()
            .map(|(id, n, _, ordem)| (id.as_str(), *n, ordem.as_slice()))
            .collect();
        let nome = match code {
            "BRA" => "Copa do Brasil".to_owned(),
            _ => format!("Copa {}", nome_do_pais(code).unwrap_or(&pais_slug)),
        };
        let id = unique_slug(&format!("{pais_slug}-copa"), &mut used_comp_slugs);
        if let Some(copa) = copa_nacional(&id, nome, base_year, &participantes, &pecas, cruza) {
            insert_competition(&mut files, &copa)?;
            if options.with_assets {
                let chaves = [format!("tr_copa_{}", code.to_lowercase())];
                add_trofeu(&mut files, &mut stats, &dataset.assets, &id, &chaves)?;
            }
            // a supercopa: o campeao da copa contra o da liga de elite
            let nome = match code {
                "BRA" => "Supercopa do Brasil".to_owned(),
                _ => format!("Supercopa {}", nome_do_pais(code).unwrap_or(&pais_slug)),
            };
            let sid = unique_slug(&format!("{pais_slug}-supercopa"), &mut used_comp_slugs);
            let elite = pecas.first().map(|&(div, _, ordem)| (div, ordem));
            let sc = elite.and_then(|elite| {
                supercopa(&sid, nome, base_year, &participantes, &id, elite, cruza)
            });
            comp_ids.push(id);
            stats.competitions += 1;
            if let Some(sc) = sc {
                insert_competition(&mut files, &sc)?;
                if options.with_assets {
                    let code = code.to_lowercase();
                    let chaves = [
                        format!("tr_supercopa_{code}"),
                        "tr_supercopa_generico".into(),
                    ];
                    add_trofeu(&mut files, &mut stats, &dataset.assets, &sid, &chaves)?;
                }
                comp_ids.push(sid);
                stats.competitions += 1;
            }
        }
    }

    // 4a. Story 20.1 (frente M2): uma copa continental por confederacao com
    // ligas de elite no pack, do tamanho que as vagas delas enchem (32, 16,
    // 8, 4 ou 2; frente CT: com 32, 8 grupos de 4 como no formato real). A base nao gera clubes (a `geracao` das selecoes tem `clubes` 0), entao
    // todos vem das ligas. Antes das ligas no calendario, como no pack de
    // exemplo.
    let mut continentais = Vec::new();
    // `id` base -> (`id` no pack, fase da final)
    let mut finais: BTreeMap<&str, (String, u8)> = BTreeMap::new();
    // frente LB: a sede neutra das finais de cada confederacao, o maior
    // estadio dos clubes dela no pack (empate: o menor `id`)
    let conf_do_slug: BTreeMap<&str, Confederation> = country_slugs
        .iter()
        .filter_map(|(id, slug)| {
            let conf = confederacao_brasfoot(&dataset.countries.get(id)?.code)?;
            Some((slug.as_str(), conf))
        })
        .collect();
    let mut sedes: BTreeMap<Confederation, &Estadio> = BTreeMap::new();
    for ((pais, _), e) in &stadiums_by_key {
        let Some(&conf) = conf_do_slug.get(pais.as_str()) else {
            continue;
        };
        let sede = sedes.entry(conf).or_insert(e);
        if (e.capacidade, std::cmp::Reverse(&e.id)) > (sede.capacidade, std::cmp::Reverse(&sede.id))
        {
            *sede = e;
        }
    }
    for (conf, base_id, nome, taca, (de, ate)) in COPAS_CONTINENTAIS {
        // as posicoes `de..=ate` de cada liga de elite da confederacao
        let vagas: usize = ligas_de_elite.get(&conf).map_or(0, |ligas| {
            ligas.iter().map(|&n| vagas_da_liga(n, (de, ate))).sum()
        });
        // com recorte, o tamanho do pack completo e os gerados a partir de
        // `from_rank`
        let (n, from_rank) = match estrangeiros.copas.get(base_id) {
            Some(&copa) if vagas > 0 => copa,
            _ => match tamanho_da_copa(vagas) {
                Some(n) => (n, 1),
                None => continue,
            },
        };
        let id = unique_slug(base_id, &mut used_comp_slugs);
        let sede = sedes
            .get(&conf)
            .map_or(HomeRule::BetterSeed, |e| HomeRule::NeutralVenue {
                stadium: e.id.clone(),
            });
        // frente LB: a Libertadores e a Sul-Americana pelo regulamento da
        // Conmebol, a Sul-Americana com os 3os dos grupos da Libertadores
        let lib = finais.get("libertadores").map(|(lib, _)| lib.as_str());
        let mut comp = match base_id {
            "libertadores" if n == 32 => copa_conmebol(&id, nome, (de, ate), None, base_year, sede),
            "sul-americana" if n == 32 && lib.is_some() => {
                copa_conmebol(&id, nome, (de, ate), lib, base_year, sede)
            }
            _ => copa_continental_das_posicoes(&id, nome, conf, (de, ate), n, base_year, sede),
        };
        if let Some(EntrySource::ConfederationQualifiers { from_rank: r, .. }) =
            comp.fases.first_mut().map(StageDef::entrada_mut)
        {
            *r = from_rank;
        }
        let final_ = u8::try_from(comp.fases.len() - 1).unwrap_or(0);
        insert_competition(&mut files, &comp)?;
        if options.with_assets {
            add_trofeu(
                &mut files,
                &mut stats,
                &dataset.assets,
                &id,
                &[taca.to_owned()],
            )?;
        }
        finais.insert(base_id, (id.clone(), final_));
        continentais.push(id);
        stats.competitions += 1;
    }
    // as decisoes entre campeoes continentais, depois das finais de maio
    for (base_id, nome, taca, a, b, datas) in DECISOES_CONTINENTAIS {
        let (Some(a), Some(b)) = (finais.get(a), finais.get(b)) else {
            continue;
        };
        let id = unique_slug(base_id, &mut used_comp_slugs);
        let campeao = |(comp, fase): &(String, u8)| EntrySource::FromOutcome {
            comp_id: comp.clone(),
            stage_idx: *fase,
            from_rank: 1,
            to_rank: 1,
        };
        let decisao = EliminationDef {
            entrada: EntrySource::Combined(vec![campeao(a), campeao(b)]),
            jogos: if datas.len() == 2 {
                LegMode::TwoLegs
            } else {
                LegMode::Single
            },
            mando: HomeRule::Draw,
            sorteio: DrawConstraint::Open,
            datas: datas
                .iter()
                .map(|&(mes, dia)| DiaDoAno { mes, dia })
                .collect(),
        };
        let comp = definicao(
            &id,
            nome.to_owned(),
            base_year,
            Vec::new(),
            vec![StageDef::Final(decisao)],
        );
        insert_competition(&mut files, &comp)?;
        if options.with_assets {
            let chaves = [taca.to_owned()];
            add_trofeu(&mut files, &mut stats, &dataset.assets, &id, &chaves)?;
        }
        continentais.push(id);
        stats.competitions += 1;
    }
    comp_ids.splice(0..0, continentais);

    // 4b. Estaduais a partir dos `.ces` (I2, frente BF): os clubes do
    // estado, do mais forte ao mais fraco, enchem as divisoes na ordem, cada
    // uma com os clubes da sua formula; o Brasfoot so monta a divisao com ao
    // menos 6 clubes sobrando. Acesso e rebaixamento entre as divisoes.
    // Decisao do usuario (17/12/2026): nenhum clube do estado fica sem jogo.
    // A sobra menor que `MIN_ESTADUAL` entra na ultima divisao montada (a de
    // grupos refaz os grupos), e a sobra depois das divisoes do
    // `.ces` ganha divisoes extras com a formula da ultima (na base da
    // comunidade eram 52 clubes do Brasil sem competicao, 39 deles de SP).
    // UF -> clubes da primeira divisao do estadual, para as regionais
    let mut estaduais_d1: BTreeMap<String, Vec<String>> = BTreeMap::new();
    if let Some(bra) = bra_id {
        for (&sid, st) in &dataset.states {
            let mut idxs: Vec<usize> = (0..selected_teams.len())
                .filter(|&i| selected_teams[i].pais == bra && selected_teams[i].estado == sid)
                .collect();
            // Brasfoot (`best.w.z`): com os 16 clubes dos grupos padrao no
            // estado, a 1a divisao do Paulista e deles (frente S7)
            let padrao: Option<Vec<usize>> = st
                .uf
                .eq_ignore_ascii_case("SP")
                .then(|| {
                    PAULISTA_GRUPOS
                        .iter()
                        .map(|r| {
                            idxs.iter()
                                .copied()
                                .find(|&i| selected_teams[i].file_ref == *r)
                        })
                        .collect()
                })
                .flatten();
            if let Some(p) = &padrao {
                // os 16 primeiro, cada parte na ordem de forca
                idxs.sort_by_key(|i| !p.contains(i));
            }
            let mut d1_por_forca: Option<Vec<String>> = None;
            let uf = st.uf.to_lowercase();
            let mut cursor = 0;
            let mut divs = Vec::new();
            let mut do_ces = st.divisoes.iter();
            let mut ultimo_d = 0;
            loop {
                // o estado com menos de `MIN_ESTADUAL` clubes nao monta
                // estadual (regra do Brasfoot); depois da 1a divisao a sobra
                // menor ja entrou na divisao anterior
                let sobram = idxs.len() - cursor;
                if sobram < MIN_ESTADUAL {
                    break;
                }
                let (d, div) = match (do_ces.next(), st.divisoes.last()) {
                    (Some(div), _) => (div.divisao.max(1), div.clone()),
                    (None, Some(ultima)) => {
                        let d = ultimo_d + 1;
                        simplified
                            .entry("clubes alem das divisoes do .ces: divisao extra".to_owned())
                            .or_default()
                            .push(format!("estadual-{uf}-{d}"));
                        (
                            d,
                            BfStateDivision {
                                divisao: d,
                                ..ultima.clone()
                            },
                        )
                    }
                    (None, None) => break,
                };
                ultimo_d = d;
                let div = &formula_real(&st.uf, &div);
                let cabe = clubes_do_estadual(div.formula);
                // Decisao do usuario (17/12/2026): a sobra que nao forma outra
                // divisao entra nesta, mesmo de grupos (o `estadual` refaz os
                // grupos); era um campeonato avulso fora do acesso (os 2 do
                // `estadual-rj-5`)
                let take = if sobram.saturating_sub(cabe) < MIN_ESTADUAL {
                    sobram
                } else {
                    cabe
                };
                let base_id = if d == 1 {
                    format!("estadual-{uf}")
                } else {
                    format!("estadual-{uf}-{d}")
                };
                let comp_id = unique_slug(&base_id, &mut used_comp_slugs);
                let participantes: Vec<String> = idxs[cursor..cursor + take]
                    .iter()
                    .map(|&i| club_ids[i].clone())
                    .collect();
                cursor += take;
                let n = u16::try_from(take).unwrap_or(0);
                let divisao = estadual(&comp_id, n, div.formula, div, &mut simplified);
                // os grupos padrao: os participantes na ordem que os `potes`
                // do estadual transformam nos grupos A a D do Brasfoot
                let participantes = match &padrao {
                    Some(p) if d == 1 && div.formula == 7 && take == p.len() => {
                        d1_por_forca = Some(participantes);
                        let blocos: Vec<String> = p.iter().map(|&i| club_ids[i].clone()).collect();
                        intercalar(&blocos, 4)
                    }
                    _ => participantes,
                };
                divs.push((comp_id, d, participantes, divisao));
            }
            // Decisao do usuario (17/12/2026): entre divisoes do estadual
            // sobem os primeiros da de baixo e caem os ultimos da de cima pela
            // ordem final (o mata-mata decide o topo), na quantidade de
            // `trocas_estaduais`, no lugar dos rebaixados do `.ces`
            let tamanhos: Vec<u16> = divs
                .iter()
                .map(|(_, _, p, _)| u16::try_from(p.len()).unwrap_or(0))
                .collect();
            let trocas = trocas_estaduais(&tamanhos);
            let pecas: Vec<(String, u16, u16, Vec<Peca>)> = divs
                .iter()
                .zip(&tamanhos)
                .enumerate()
                .map(|(k, ((id, _, _, dv), &n))| {
                    let troca = trocas.get(k).copied().unwrap_or(0);
                    (id.clone(), n, troca, dv.ordem.clone())
                })
                .collect();
            for (k, &troca) in trocas.iter().enumerate() {
                if troca == TROCA_ESTADUAL_REDUZIDA {
                    simplified
                        .entry(format!(
                            "estadual com divisao pequena (menos de {MIN_CLUBES_TROCA_ESTADUAL} \
                             clubes ou que trocaria todos): troca {TROCA_ESTADUAL_REDUZIDA}"
                        ))
                        .or_default()
                        .push(format!(
                            "{} ({}) x {} ({})",
                            pecas[k].0,
                            tamanhos[k],
                            pecas[k + 1].0,
                            tamanhos[k + 1]
                        ));
                }
            }
            let renovacao = if pecas.len() > 1 {
                let r = renovacoes(&pecas);
                if r.is_none() {
                    for (id, ..) in &pecas {
                        simplified
                            .entry(
                                "acesso e rebaixamento do estadual nao fecham as contas".to_owned(),
                            )
                            .or_default()
                            .push(id.clone());
                    }
                }
                r
            } else {
                None
            };
            // a faixa de rebaixamento da tabela acompanha a troca, so na
            // divisao com outra abaixo
            for ((id, _, _, dv), (_, n, troca, _)) in divs.iter_mut().zip(&pecas) {
                if let Some(StageDef::League(l)) = dv.fases.first_mut() {
                    l.zonas.retain(|z| z.kind != ZoneKind::Relegation);
                    let faixa = zona(
                        (n + 1).saturating_sub(*troca).max(1),
                        *n,
                        "Rebaixamento",
                        ZoneKind::Relegation,
                    );
                    if renovacao.is_some() && *troca > 0 && !push_zona(&mut l.zonas, faixa, *n) {
                        simplified
                            .entry(
                                "faixa de rebaixamento do estadual nao cabe na tabela".to_owned(),
                            )
                            .or_default()
                            .push(id.clone());
                    }
                }
            }
            for (k, (comp_id, d, participantes, divisao)) in divs.into_iter().enumerate() {
                let nome = nome_estadual(&st.uf, d);
                let mut comp = definicao(&comp_id, nome, base_year, participantes, divisao.fases);
                if d == 1 {
                    comp.estado = Some(st.uf.clone());
                    // as regionais pegam os mais fortes: a ordem de forca
                    estaduais_d1.insert(
                        st.uf.clone(),
                        d1_por_forca
                            .take()
                            .unwrap_or_else(|| comp.participantes.clone()),
                    );
                } else {
                    // Sem `estado` (as buscas de "o estadual da UF" pegam a
                    // 1a divisao), a divisao inferior caia no `divisao_padrao`
                    // (4) e seus clubes contavam como Serie D na TV, nas
                    // ofertas e nas metas, acima da elite estadual (5)
                    comp.divisao = Some(OfertasRules::default().divisao_estadual);
                }
                comp.renovacao = renovacao.as_ref().and_then(|r| r.get(k)).cloned();
                comp.window = Some(janela_estadual(&comp.fases));
                insert_competition(&mut files, &comp)?;
                if options.with_assets {
                    let uf = st.uf.to_lowercase();
                    let mut chaves = vec![format!("tr_estadual_{uf}_d{d}")];
                    if d == 1 {
                        chaves.push(format!("tr_estadual_{uf}"));
                    }
                    add_trofeu(&mut files, &mut stats, &dataset.assets, &comp.id, &chaves)?;
                }
                comp_ids.push(comp_id);
                stats.competitions += 1;
            }
        }
    }
    // 4c. As regionais do Brasil, com os clubes dos estaduais do pack
    for r in REGIONAIS {
        let Some(comp) = regional(r, base_year, &estaduais_d1) else {
            continue;
        };
        insert_competition(&mut files, &comp)?;
        if options.with_assets {
            let chaves = [r.3.to_owned()];
            add_trofeu(&mut files, &mut stats, &dataset.assets, &comp.id, &chaves)?;
        }
        comp_ids.push(comp.id);
        stats.competitions += 1;
    }
    // 4d. As competicoes de selecoes (Copa do Mundo, torneios continentais,
    // Liga das Nacoes e Finalissima)
    for (comp, taca) in selecoes::competicoes(&nacoes, base_year) {
        insert_competition(&mut files, &comp)?;
        if options.with_assets && !comp.fases.is_empty() {
            let chaves: Vec<String> = taca.iter().map(|&t| t.to_owned()).collect();
            add_trofeu(&mut files, &mut stats, &dataset.assets, &comp.id, &chaves)?;
        }
        comp_ids.push(comp.id);
        stats.competitions += 1;
    }
    stats.simplified = simplified;

    // 5. Calendario
    let calendario = Calendario {
        competicoes: comp_ids,
        virada: Some(DiaDoAno { mes: 12, dia: 31 }),
        ranking_cbf: Vec::new(),
        fifa_windows: selecoes::janelas_fifa(),
        world_cup_windows: selecoes::janelas_da_copa(base_year),
        ..Calendario::default()
    };
    let cal_ron = ron::ser::to_string_pretty(&calendario, ron::ser::PrettyConfig::default())
        .context("serializando calendario em RON")?;
    files.insert("calendario.ron".to_owned(), cal_ron.into_bytes());

    // 6. Valida e empacota em `.uaipack`
    let (pack_bytes, pack) = build(&files).context("validando e empacotando .uaipack")?;
    stats.pack_bytes = pack_bytes.len();
    stats.pack_id = pack.manifest.pack_id.clone();

    Ok((files, pack_bytes, pack, stats))
}

fn insert_competition(files: &mut Files, comp: &uaifoot_pack::rules::CompetitionDef) -> Result<()> {
    let ron_str = ron::ser::to_string_pretty(comp, ron::ser::PrettyConfig::default())
        .context("serializando competicao em RON")?;
    files.insert(format!("competicoes/{}.ron", comp.id), ron_str.into_bytes());
    Ok(())
}

/// Story 20.1 (frente M2): as copas continentais de cada confederacao no pack
/// importado, `(confederacao, id, nome, taca do Brasfoot em trofeus/,
/// posicoes de cada liga de elite)`. A Conmebol e a Uefa tem tambem as
/// seguintes as da copa principal (Sul-Americana, Liga Europa e Conferencia).
/// `(confederacao, id, nome, taca, posicoes)` de [`COPAS_CONTINENTAIS`].
type CopaContinental = (
    Confederation,
    &'static str,
    &'static str,
    &'static str,
    (u16, u16),
);

const COPAS_CONTINENTAIS: [CopaContinental; 9] = [
    (
        Confederation::Uefa,
        "liga-dos-campeoes",
        "Liga dos Campeões",
        "tr_ligacampeoes",
        (1, 4),
    ),
    (
        Confederation::Uefa,
        "liga-europa",
        "Liga Europa",
        "tr_ligaeuropa",
        (5, 6),
    ),
    (
        Confederation::Uefa,
        "liga-conferencia",
        "Liga Conferência",
        "tr_conference",
        (7, 8),
    ),
    (
        Confederation::Conmebol,
        "libertadores",
        "Copa Libertadores",
        "tr_libertadores",
        (1, 4),
    ),
    (
        Confederation::Conmebol,
        "sul-americana",
        "Copa Sul-Americana",
        "tr_sulamericana",
        (5, 8),
    ),
    (
        Confederation::Concacaf,
        "liga-concacaf",
        "Liga dos Campeões da Concacaf",
        "tr_ligaconcacaf",
        (1, 4),
    ),
    (
        Confederation::Caf,
        "liga-caf",
        "Liga dos Campeões da CAF",
        "tr_ligacaf",
        (1, 4),
    ),
    (
        Confederation::Afc,
        "liga-afc",
        "Liga dos Campeões da AFC",
        "tr_ligaafc",
        (1, 4),
    ),
    (
        Confederation::Ofc,
        "liga-ofc",
        "Liga dos Campeões da OFC",
        "tr_ligaofc",
        (1, 4),
    ),
];

/// As decisoes entre campeoes de [`COPAS_CONTINENTAIS`]: `(id, nome, taca,
/// copa A, copa B, datas)`; duas datas = ida e volta. Saem do pack (ou do
/// recorte) junto com uma das copas.
/// `(id, nome, taca, copa A, copa B, datas)` de [`DECISOES_CONTINENTAIS`].
type Decisao = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static [(u8, u8)],
);

const DECISOES_CONTINENTAIS: [Decisao; 3] = [
    (
        "recopa-sul-americana",
        "Recopa Sul-Americana",
        "tr_recopasulamaericana",
        "libertadores",
        "sul-americana",
        &[(7, 15), (7, 22)],
    ),
    (
        "supercopa-europeia",
        "Supercopa Europeia",
        "tr_recopaeuropa",
        "liga-dos-campeoes",
        "liga-europa",
        &[(8, 12)],
    ),
    (
        "mundial-de-clubes",
        "Mundial de Clubes",
        "tr_mundial",
        "libertadores",
        "liga-dos-campeoes",
        &[(12, 16)],
    ),
];

/// Story 20.1: a confederacao de cada sigla de pais do Brasfoot, que a base
/// nao traz.
const CONFEDERACOES: [(Confederation, &str); 6] = [
    (
        Confederation::Uefa,
        "ALB ALE AND ARM AUT AZE BEL BIE BOS BUL CAZ CPR CRO DIN ESC ELQ ESV ESP EST IFA FIN \
         FRA GEO GRE HOL HUN ING IRL IRN ISL ISR ITA MON KOS LET LIE LIT LUX MCD MTA MOL MNC \
         NOR PGA POL POR RTC ROM RUS SAN SER SUE SUI TUR UCR GIB",
    ),
    (
        Confederation::Conmebol,
        "ARG BOL BRA CHI COL EQU PAR PER URU VEN",
    ),
    (
        Confederation::Concacaf,
        "AIA ATG CUR ARU BAH BAR BLZ BER CAN CSR CUB DOM ELS EUA GRA GUA GUN HAI HON ICA IVB \
         JAM MEX NIC PAN PRI RDO STL SCN SVG SUR TRT IVA MST ITC GDA MTI GFR BON SMF SMH",
    ),
    (
        Confederation::Caf,
        "AFS AGO ALG BEN BOT BKF BUR CAV CAM CHA CNG COM DJI EGI ERI ETI GAB GAM GAN GUI GNB \
         GNE QUE LES LIB LRI MAD MWI MLI MAR MAU MOC NAM NIR NIG RCA RDG RUA STP SEN SLE SEY \
         SOM ESS SUD TAN TGO TUN UGA ZAM ZIM ICM IMR SUS",
    ),
    (
        Confederation::Afc,
        "AFG ARS BHR BAN BRU BUT CMJ CAT CHN TML CRN CRS EMI FIL HKG IEM IND IDO IRA IRQ JAP \
         JOR KUW LAO LBN MAC MAL MLD MIA MGL NEP OMA PAL PAQ QUI SIN SIR SRI TAD TAI TAW TCM \
         UZB VIE AUS GMA",
    ),
    (
        Confederation::Ofc,
        "FIJ ICO ISA NOZ PNG SAM TTI TON VAN MIC IMA NAU PLU KIR TUV SME NCA",
    ),
];

fn note_simplified(out: &mut Simplified, comp: &str, why: String) {
    out.entry(why).or_default().push(comp.to_owned());
}

/// O nome de uma liga nacional no pack (regra do usuario, 16/12/2026): no
/// Brasil, "Brasileiro Série X"; nos outros paises, o nome do campeonato e
/// nunca so o do pais. `liga` vazio = a base so traz o nome da divisao. Com o
/// nome, o aviso para o relatorio de importacao quando o da base veio errado
/// (e foi corrigido) ou quando so ha o do pais.
fn nome_nacional(
    code: &str,
    pais: &str,
    liga: &str,
    divisao: &str,
    numero: i32,
) -> (String, Option<String>) {
    let liga = liga.trim();
    let original = if liga.is_empty() {
        divisao.to_owned()
    } else {
        format!("{liga} - {divisao}")
    };
    if code == "BRA" {
        let serie = divisao
            .find("Série ")
            .map(|i| divisao[i..].to_owned())
            .or_else(|| {
                let letra = ["A", "B", "C", "D"].get(usize::try_from(numero - 1).ok()?)?;
                Some(format!("Série {letra}"))
            })
            .unwrap_or_else(|| divisao.to_owned());
        let nome = format!("Brasileiro {serie}");
        let certo = liga.starts_with("Brasileiro") || liga.starts_with("Campeonato Brasileiro");
        let aviso = (!certo)
            .then(|| format!("nome do campeonato nacional corrigido: {original:?} -> {nome:?}"));
        return (nome, aviso);
    }
    let so_o_pais = liga.is_empty() || liga.eq_ignore_ascii_case(pais.trim());
    // "1ª Divisão", "Divisao 2": o numero da divisao, nao o nome da liga
    let generica = divisao.to_lowercase().contains("divis");
    match (so_o_pais, generica) {
        (false, _) => (original, None),
        (true, false) => {
            let aviso = (!liga.is_empty()).then(|| {
                format!("nome do campeonato nacional corrigido: {original:?} -> {divisao:?}")
            });
            (divisao.to_owned(), aviso)
        }
        // sem o nome do campeonato na base: fica o do pais, com o aviso
        (true, true) => {
            let nome = format!("{pais} - {divisao}");
            let aviso = format!("campeonato nacional sem nome na base: {nome:?}");
            (nome, Some(aviso))
        }
    }
}

/// O nome da divisao no pack: o `nomeDivisao` do `.cfg` ou, quando ele falta
/// ou e so o numero ("1º Divisão", "2° DIvisão", "4ª divisão"), "Nª Divisão",
/// com o ordinal feminino e o acento que a base nem sempre traz.
fn nome_da_divisao(nome_divisao: &str, divisao: i32) -> String {
    let texto = nome_divisao.trim();
    let digitos = texto.chars().take_while(char::is_ascii_digit).count();
    let resto = texto[digitos..]
        .trim_start_matches(['º', 'ª', '°', '.', ' '])
        .to_lowercase();
    let generico = matches!(resto.as_str(), "divisão" | "divisao");
    if !texto.is_empty() && !(digitos > 0 && generico) {
        return texto.to_owned();
    }
    let n = texto[..digitos].parse().unwrap_or(divisao.max(1));
    format!("{n}ª Divisão")
}

/// Paises da Uefa cuja liga joga no ano civil (primavera a outono, por causa
/// do inverno): Bielorrussia, Cazaquistao, Estonia, Finlandia, Ilhas Faroe,
/// Irlanda, Islandia, Letonia, Lituania, Noruega, Suecia e Georgia.
const UEFA_NO_ANO_CIVIL: &str = "BIE CAZ EST FIN IFA IRL ISL LET LIT NOR SUE GEO";

/// Paises fora da Uefa cuja liga joga de agosto a maio, como a europeia:
/// Golfo e Oriente Medio (Arabia Saudita, Catar, Emirados, Kuwait, Bahrein,
/// Oma, Ira, Iraque, Libano, Siria), India, Australia, Tailandia e Malasia;
/// norte e sul da Africa e parte da Africa Ocidental e Oriental (Egito,
/// Marrocos, Tunisia, Argelia, Libia, Africa do Sul, Gana, Nigeria, Quenia,
/// Tanzania, Uganda, Zambia, Costa do Marfim, Senegal); e Mexico e America
/// Central (Costa Rica, Honduras, Guatemala, El Salvador, Nicaragua, Jamaica).
// ponytail: lista fixa pelo calendario das ligas em 2026; um campo por pais no
// pack se um patch precisar corrigir um deles
const FORA_DA_UEFA_COMO_A_EUROPA: &str = "ARS CAT EMI KUW BHR OMA IRA IRQ LBN SIR IND AUS TAI MAL \
     EGI MAR TUN ALG LIB AFS GAN NIG QUE TAN UGA ZAM COM SEN \
     MEX CSR HON GUA ELS NIC JAM";

/// A liga do pais de sigla `code` joga de agosto a maio, com a
/// [`VIRADA_EUROPEIA`]: a Uefa menos [`UEFA_NO_ANO_CIVIL`], mais
/// [`FORA_DA_UEFA_COMO_A_EUROPA`].
fn temporada_cruza_o_ano(code: &str) -> bool {
    let em = |lista: &str| lista.split_whitespace().any(|s| s == code);
    if confederacao_brasfoot(code) == Some(Confederation::Uefa) {
        !em(UEFA_NO_ANO_CIVIL)
    } else {
        em(FORA_DA_UEFA_COMO_A_EUROPA)
    }
}

/// A confederacao da sigla `code` (`.cfg` do Brasfoot); `None` se desconhecida.
fn confederacao_brasfoot(code: &str) -> Option<Confederation> {
    CONFEDERACOES
        .iter()
        .find(|(_, siglas)| siglas.split_whitespace().any(|s| s == code))
        .map(|&(c, _)| c)
}

/// Forca da geracao da selecao sem atletas na base (`1..=100`): a de um
/// elenco de nivel 35, o piso de [`forca_das_selecoes`].
const FORCA_SEM_ATLETAS: u8 = 29;
/// Tamanho do elenco que da a forca da selecao.
const ELENCO_DA_SELECAO: usize = 23;

/// A forca da geracao de cada selecao (`pais` -> `1..=100`): a media da forca
/// base dos [`ELENCO_DA_SELECAO`] melhores atletas do pais em toda a base
/// (como se cada um jogasse na elite do seu pais; a vaga sem atleta vale 35),
/// convertida pela formula do `new_game` (nivel = 15 + 70% da forca). Assim o
/// elenco gerado da selecao fora do recorte fica perto do real.
fn forca_das_selecoes(dataset: &BrasfootDataset) -> BTreeMap<i32, u8> {
    const VAGA_VAZIA: i32 = 35;
    let mut pais_do_clube: BTreeMap<i32, i32> = BTreeMap::new();
    let mut por_pais: BTreeMap<i32, Vec<i32>> = BTreeMap::new();
    for team in &dataset.teams {
        let pais = *pais_do_clube
            .entry(team.pais)
            .or_insert_with(|| country_strength(dataset, team.pais));
        let forca = ClubStrength {
            nivel: team.nivel,
            divisao: 1,
            pais,
        };
        for p in &team.jogadores {
            por_pais
                .entry(p.pais)
                .or_default()
                .push(compute_base_overall(forca, p, false));
        }
    }
    por_pais
        .into_iter()
        .map(|(pais, mut ovrs)| {
            ovrs.sort_unstable_by(|a, b| b.cmp(a));
            ovrs.resize(ELENCO_DA_SELECAO.max(ovrs.len()), VAGA_VAZIA);
            let soma: i32 = ovrs[..ELENCO_DA_SELECAO].iter().sum();
            let media = soma / ELENCO_DA_SELECAO as i32;
            let forca = ((media - 15) * 100 / 70).clamp(1, 100);
            (pais, u8::try_from(forca).unwrap_or(1))
        })
        .collect()
}

/// As vagas que uma liga de elite de `clubes` clubes da as posicoes
/// `de..=ate` de uma copa continental.
fn vagas_da_liga(clubes: usize, (de, ate): (u16, u16)) -> usize {
    clubes
        .saturating_sub(usize::from(de) - 1)
        .min(usize::from(ate - de + 1))
}

/// O tamanho de uma copa continental com `vagas` clubes das ligas (32, 16,
/// 8, 4 ou 2); `None` se nem a final enche.
fn tamanho_da_copa(vagas: usize) -> Option<u16> {
    [32u16, 16, 8, 4, 2]
        .into_iter()
        .find(|&n| usize::from(n) <= vagas)
}

/// Frente DP: as copas continentais de um pack com recorte de paises
/// ([`estrangeiros_do_recorte`]).
#[derive(Debug, Default)]
struct Estrangeiros {
    /// `id` base da copa -> `(clubes, from_rank)`: o tamanho que ela teria
    /// com todos os paises e de onde comecam os gerados que ela pede.
    copas: BTreeMap<&'static str, (u16, u16)>,
    /// `pais` do Brasfoot -> clubes que ele cede as continentais (reais da
    /// base e, depois, os que a selecao gera em `geracao.clubes`).
    clubes: BTreeMap<i32, u16>,
}

/// Frente DP: no pack com recorte de paises (`--countries BRA`), as copas
/// continentais tinham so os clubes das ligas escolhidas: a Libertadores do
/// `brasfoot-bra` era um mata-mata de 4 brasileiros. Cada copa de uma
/// confederacao com pais escolhido fica do tamanho que teria com todos os
/// paises da base, e as vagas que as ligas escolhidas nao enchem vao aos
/// outros paises da confederacao com liga de elite na base, em rodizio do
/// mais forte para o mais fraco. Frente SD: cada pais preenche a sua parte
/// com os clubes reais mais fortes da base (`so_continental` no pack) e a
/// selecao gera so os que faltarem.
///
/// Cada copa tira os gerados de uma faixa propria (`from_rank`), depois da
/// anterior da mesma confederacao. O core gera `from_rank - 1 + clubes` por
/// confederacao (o pior caso, sem nenhuma liga cedendo vaga), entao e esse o
/// total distribuido aqui: com menos, o core completaria com clubes do
/// proprio pais escolhido.
///
/// Frente LB: sem recorte, todo pais com liga conta como escolhido; as
/// copas da Conmebol tem sempre 32 clubes (8 grupos de 4, o regulamento) e
/// pedem os que as ligas da base nao enchem (o pack dos dados reais so tem o
/// Brasil: a Libertadores era um mata-mata de 4). Sem pais de fora com liga
/// de elite, os clubes vao aos paises da confederacao na base sem liga, que a
/// selecao gera; sem nenhum, a copa fica do tamanho que as ligas enchem.
fn estrangeiros_do_recorte(
    dataset: &BrasfootDataset,
    escolhidos: &BTreeSet<i32>,
    forca: &BTreeMap<i32, u8>,
) -> Estrangeiros {
    let mut out = Estrangeiros::default();
    let escolhido = |p: &i32| escolhidos.is_empty() || escolhidos.contains(p);
    // (pais, confederacao, clubes da liga de elite) de cada pais da base
    let elites: Vec<(i32, Confederation, usize)> = dataset
        .countries
        .values()
        .filter_map(|c| {
            let conf = confederacao_brasfoot(&c.code)?;
            let na_base = dataset.teams.iter().filter(|t| t.pais == c.id).count();
            let elite: usize = c
                .ligas
                .iter()
                .filter(|l| l.divisao.max(1) == 1 && l.n_times >= 2)
                .map(|l| {
                    usize::try_from(l.n_times)
                        .unwrap_or(0)
                        .min(MAX_CLUBES_DIVISAO)
                })
                .sum();
            let elite = elite.min(na_base);
            (elite >= 2).then_some((c.id, conf, elite))
        })
        .collect();
    // gerados que cada confederacao pede
    let mut demanda: BTreeMap<Confederation, u16> = BTreeMap::new();
    for (conf, base_id, _, _, posicoes) in COPAS_CONTINENTAIS {
        let vagas = |so_escolhidos: bool| -> usize {
            elites
                .iter()
                .filter(|(p, c, _)| *c == conf && (!so_escolhidos || escolhido(p)))
                .map(|&(_, _, n)| vagas_da_liga(n, posicoes))
                .sum()
        };
        let escolhidas = vagas(true);
        let todas = vagas(false);
        let n = if conf == Confederation::Conmebol && todas > 0 {
            32
        } else if let Some(n) = tamanho_da_copa(todas) {
            n
        } else {
            continue;
        };
        if escolhidas == 0 || escolhidas >= usize::from(n) {
            continue;
        }
        let ja = demanda.entry(conf).or_default();
        let falta = n - u16::try_from(escolhidas).unwrap_or(n);
        out.copas.insert(base_id, (n, *ja + 1));
        *ja += falta;
    }
    for (conf, base_id, ..) in COPAS_CONTINENTAIS {
        if let Some(&(n, from_rank)) = out.copas.get(base_id) {
            let d = demanda.entry(conf).or_default();
            *d = (*d).max(from_rank - 1 + n);
        }
    }
    for (conf, total) in demanda {
        let mut paises: Vec<i32> = elites
            .iter()
            .filter(|(p, c, _)| *c == conf && !escolhido(p))
            .map(|&(p, ..)| p)
            .collect();
        if paises.is_empty() {
            paises = dataset
                .countries
                .values()
                .filter(|c| confederacao_brasfoot(&c.code) == Some(conf))
                .filter(|c| !elites.iter().any(|&(p, ..)| p == c.id))
                .map(|c| c.id)
                .collect();
        }
        if paises.is_empty() {
            // ninguem gera: as copas da confederacao ficam como as ligas
            // enchem
            for (c, base_id, ..) in COPAS_CONTINENTAIS {
                if c == conf {
                    out.copas.remove(base_id);
                }
            }
            continue;
        }
        paises.sort_by_key(|p| (std::cmp::Reverse(forca.get(p).copied().unwrap_or(0)), *p));
        for k in 0..usize::from(total) {
            let Some(&p) = paises.get(k % paises.len().max(1)) else {
                break;
            };
            *out.clubes.entry(p).or_default() += 1;
        }
    }
    out
}

/// Frente SD: os `n` clubes mais fortes do `pais` na base (nivel,
/// reputacao e `file_ref`, a ordem das divisoes), para as vagas
/// continentais do pack com recorte.
fn clubes_continentais(dataset: &BrasfootDataset, pais: i32, n: usize) -> Vec<&BfTeam> {
    let mut times: Vec<&BfTeam> = dataset.teams.iter().filter(|t| t.pais == pais).collect();
    times.sort_by(|a, b| {
        b.nivel
            .cmp(&a.nivel)
            .then_with(|| b.reputacao.cmp(&a.reputacao))
            .then_with(|| a.file_ref.cmp(&b.file_ref))
    });
    times.truncate(n);
    times
}

/// Forca do pais, `0..=10`, propria do UaiFoot: o tamanho da piramide na base
/// (log2 dos clubes mais as divisoes configuradas). Muitos clubes em varias
/// divisoes indicam um futebol mais forte.
fn country_strength(dataset: &BrasfootDataset, pais: i32) -> i32 {
    if let Some(f) = dataset.countries.get(&pais).and_then(|c| c.forca) {
        return f.clamp(0, 10);
    }
    let clubes = dataset.teams.iter().filter(|t| t.pais == pais).count();
    let log = i32::try_from(clubes.checked_ilog2().unwrap_or(0)).unwrap_or(0);
    let divisoes = dataset
        .countries
        .get(&pais)
        .map_or(0, |c| i32::try_from(c.ligas.len()).unwrap_or(0));
    (log + divisoes).min(10)
}

fn resolve_country_filter(
    dataset: &BrasfootDataset,
    codes: &BTreeSet<String>,
) -> Result<BTreeSet<i32>> {
    if codes.is_empty() {
        return Ok(BTreeSet::new());
    }
    let mut ids = BTreeSet::new();
    for code in codes {
        let upper = code.to_uppercase();
        if let Some((&id, _)) = dataset.countries.iter().find(|(_, c)| c.code == upper) {
            ids.insert(id);
        } else {
            bail!("pais nao encontrado nos .cfg do Brasfoot: {upper}");
        }
    }
    Ok(ids)
}

fn parse_year(date: &str) -> Result<u16> {
    let year_str = date.get(0..4).context("data deve ser AAAA-MM-DD")?;
    year_str
        .parse::<u16>()
        .with_context(|| format!("ano invalido em {date:?}"))
}

fn convert_player(
    p: &BfPlayer,
    forca: ClubStrength,
    id: &str,
    pais: String,
    base_year: u16,
    is_junior: bool,
) -> Jogador {
    jogador_de(
        p,
        compute_base_overall(forca, p, is_junior),
        id,
        pais,
        base_year,
    )
}

/// O [`Jogador`] de `p` com a forca base `base_ovr` ja calculada.
fn jogador_de(p: &BfPlayer, base_ovr: i32, id: &str, pais: String, base_year: u16) -> Jogador {
    let posicoes = map_positions(p.posicao, p.lado, p.cr1, p.cr2);
    let caracteristicas = map_traits(p.posicao, p.cr1, p.cr2);
    let atributos = synthesize_attributes(base_ovr, p.posicao, p.cr1, p.cr2, p.hash);
    let potencial = compute_potential(base_ovr, p.idade, p.estrela, p.top_mundial, p.hash);
    let nascimento = p
        .nascimento
        .clone()
        .unwrap_or_else(|| synthesize_birthdate(base_year, p.idade, p.hash, id));

    Jogador {
        id: id.to_owned(),
        nome: p.nome.clone(),
        pais,
        nascimento,
        atributos,
        potencial,
        caracteristicas,
        posicoes,
        estado: Estado {
            moral: None,
            condicao: 95,
            forma: 55,
            lesao: 0,
            suspensao: 0,
        },
    }
}

/// Id do jogador no pack: `bf<tid>` quando a base traz um `tid` unico
/// (reconcilia o mesmo atleta entre patches), senao `j<seq>`.
fn player_id(tid: i32, seq: u32, used: &mut BTreeSet<i32>) -> String {
    if tid > 0 && used.insert(tid) {
        format!("bf{tid}")
    } else {
        format!("j{seq}")
    }
}

/// Forca base propria do UaiFoot (I5): o nivel do clube da ~0..36 pontos, a
/// forca do pais ate 20 e cada divisao abaixo da elite tira 3 (ate 12).
fn compute_base_overall(forca: ClubStrength, p: &BfPlayer, is_junior: bool) -> i32 {
    let mut ovr = 30 + (forca.nivel.clamp(1, 25) * 36) / 25 + forca.pais.clamp(0, 10) * 2
        - (forca.divisao - 1).clamp(0, 4) * 3;
    if p.status > 0 {
        ovr += 4;
    }
    if p.estrela {
        ovr += 6;
    }
    if p.top_mundial {
        ovr += 8;
    }
    if is_junior {
        ovr -= 10;
    }
    ovr.clamp(25, 94)
}

fn compute_potential(base_ovr: i32, idade: i32, estrela: bool, top_mundial: bool, hash: i32) -> u8 {
    let age_bonus = if idade <= 19 {
        14
    } else if idade <= 22 {
        9
    } else if idade <= 25 {
        4
    } else {
        0
    };
    let star_bonus = if top_mundial {
        6
    } else if estrela {
        4
    } else {
        0
    };
    let estimate = base_ovr + age_bonus + star_bonus;
    // `hash` 1..=10 e a faixa de potencial da base; 0 (ou fora) = desconhecido
    let potential = match hash {
        1..=10 => estimate.max(35 + hash * 6),
        _ => estimate,
    };
    potential.max(base_ovr).clamp(30, 99) as u8
}

fn synthesize_birthdate(base_year: u16, idade: i32, hash: i32, id: &str) -> String {
    let age = u16::try_from(idade.clamp(15, 45)).unwrap_or(20);
    let year = base_year.saturating_sub(age).max(1960);
    let seed: u32 = id
        .bytes()
        .fold(u32::try_from(hash.max(0)).unwrap_or(0), |acc, b| {
            acc.wrapping_mul(31).wrapping_add(u32::from(b))
        });
    let month = (seed % 12) + 1;
    let day = ((seed / 12) % 28) + 1;
    format!("{year:04}-{month:02}-{day:02}")
}

fn map_positions(posicao: i32, lado: i32, cr1: i32, cr2: i32) -> BTreeMap<Position, Familiarity> {
    let has = |tr: i32| cr1 == tr || cr2 == tr;
    let mut map = BTreeMap::new();
    match posicao {
        0 => {
            map.insert(Position::Gol, Familiarity::Natural);
        }
        1 => {
            if lado == 1 {
                map.insert(Position::Le, Familiarity::Natural);
            } else {
                map.insert(Position::Ld, Familiarity::Natural);
            }
            map.insert(Position::Ala, Familiarity::Adaptado);
        }
        2 => {
            map.insert(Position::Zag, Familiarity::Natural);
            if has(7) || has(10) {
                map.insert(Position::Vol, Familiarity::Adaptado);
            }
        }
        3 => {
            if has(4) || (has(9) && !has(7) && !has(10)) {
                map.insert(Position::Mei, Familiarity::Natural);
                map.insert(Position::Mc, Familiarity::Adaptado);
            } else if has(7) || has(10) {
                map.insert(Position::Vol, Familiarity::Natural);
                map.insert(Position::Mc, Familiarity::Adaptado);
            } else {
                map.insert(Position::Mc, Familiarity::Natural);
                map.insert(Position::Mei, Familiarity::Adaptado);
            }
        }
        _ => {
            if (has(13) || has(8)) && !has(5) {
                if lado == 1 {
                    map.insert(Position::Pe, Familiarity::Natural);
                } else {
                    map.insert(Position::Pd, Familiarity::Natural);
                }
                map.insert(Position::Sa, Familiarity::Adaptado);
            } else if has(5) || has(9) {
                map.insert(Position::Ca, Familiarity::Natural);
                map.insert(Position::Sa, Familiarity::Adaptado);
            } else {
                map.insert(Position::Sa, Familiarity::Natural);
                map.insert(Position::Ca, Familiarity::Adaptado);
            }
        }
    }
    map
}

fn map_traits(posicao: i32, cr1: i32, cr2: i32) -> Vec<TraitId> {
    let mut out = Vec::new();
    for cr in [cr1, cr2] {
        let mapped = match (posicao, cr) {
            (0, 0 | 2 | 3) => Some("Muralha"),
            (0, 1) => Some("PegadorDePenalti"),
            (_, 4) => Some("Armador"),
            (_, 5) => Some("Cabeceador"),
            (_, 7 | 10) => Some("Marcador"),
            (_, 8) => Some("Driblador"),
            (_, 9) => Some("Finalizador"),
            (_, 11) => Some("Armador"),
            (_, 13) => Some("Veloz"),
            _ => None,
        };
        if let Some(name) = mapped {
            let tid = TraitId(name.to_owned());
            if !out.contains(&tid) && out.len() < 2 {
                out.push(tid);
            }
        }
    }
    out
}

fn synthesize_attributes(ovr: i32, posicao: i32, cr1: i32, cr2: i32, hash: i32) -> Attributes {
    let c = |val: i32| val.clamp(1, 99) as u8;
    let boost = |tr: i32| if cr1 == tr || cr2 == tr { 9 } else { 0 };
    let jitter = |k: i32| ((hash.wrapping_mul(k + 3) + k) % 7) - 3;

    if posicao == 0 {
        let low = (ovr / 3).clamp(8, 35);
        return Attributes {
            tecnicos: TechnicalAttrs {
                finalizacao: c(low - 4 + jitter(1)),
                passe: c(ovr - 18 + jitter(2)),
                drible: c(low - 3 + jitter(3)),
                cruzamento: c(low - 5 + jitter(4)),
                desarme: c(low + jitter(5)),
                cabeceio: c(low + jitter(6)),
            },
            fisicos: PhysicalAttrs {
                velocidade: c(ovr - 15 + jitter(7)),
                resistencia: c(ovr - 12 + jitter(8)),
                forca: c(ovr - 8 + jitter(9)),
            },
            mentais: MentalAttrs {
                posicionamento: c(ovr - 4 + boost(0) + jitter(10)),
                decisao: c(ovr - 6 + jitter(11)),
                lideranca: c(ovr - 8 + jitter(12)),
                temperamento: c(ovr - 6 + jitter(13)),
            },
            goleiro: GoalkeeperAttrs {
                reflexo: c(ovr + 3 + boost(2) + jitter(14)),
                posicionamento: c(ovr + 2 + boost(0) + jitter(15)),
                saida_do_gol: c(ovr + 1 + boost(3) + jitter(16)),
            },
        };
    }

    let (fin, pas, dri, cru, des, cab, vel, res, frc, pos, dec) = match posicao {
        // Lateral
        1 => (
            ovr - 12,
            ovr - 2,
            ovr - 4,
            ovr + 4,
            ovr + 1,
            ovr - 8,
            ovr + 4,
            ovr + 3,
            ovr - 4,
            ovr - 2,
            ovr - 3,
        ),
        // Zagueiro
        2 => (
            ovr - 18,
            ovr - 6,
            ovr - 12,
            ovr - 14,
            ovr + 6,
            ovr + 5,
            ovr - 4,
            ovr - 2,
            ovr + 6,
            ovr + 4,
            ovr - 2,
        ),
        // Meio-campo
        3 => (
            ovr - 4,
            ovr + 5,
            ovr + 2,
            ovr - 2,
            ovr - 2,
            ovr - 6,
            ovr - 2,
            ovr + 3,
            ovr - 3,
            ovr + 2,
            ovr + 4,
        ),
        // Atacante
        _ => (
            ovr + 6,
            ovr - 2,
            ovr + 3,
            ovr - 4,
            ovr - 16,
            ovr + 2,
            ovr + 3,
            ovr - 2,
            ovr,
            ovr + 3,
            ovr + 2,
        ),
    };

    Attributes {
        tecnicos: TechnicalAttrs {
            finalizacao: c(fin + boost(9) + jitter(1)),
            passe: c(pas + boost(11) + boost(4) / 2 + jitter(2)),
            drible: c(dri + boost(8) + jitter(3)),
            cruzamento: c(cru + boost(6) + jitter(4)),
            desarme: c(des + boost(7) + boost(10) / 2 + jitter(5)),
            cabeceio: c(cab + boost(5) + jitter(6)),
        },
        fisicos: PhysicalAttrs {
            velocidade: c(vel + boost(13) + jitter(7)),
            resistencia: c(res + boost(12) + jitter(8)),
            forca: c(frc + boost(10) / 2 + jitter(9)),
        },
        mentais: MentalAttrs {
            posicionamento: c(pos + boost(4) / 2 + jitter(10)),
            decisao: c(dec + boost(4) / 2 + jitter(11)),
            lideranca: c(ovr - 6 + jitter(12)),
            temperamento: c(ovr - 5 + jitter(13)),
        },
        goleiro: GoalkeeperAttrs {
            reflexo: c(8 + jitter(14)),
            posicionamento: c(8 + jitter(15)),
            saida_do_gol: c(8 + jitter(16)),
        },
    }
}

/// Completa as cotas do validador (>= 23 profissionais com 3/8/7/5 por setor
/// e >= 7 juniores) com atletas gerados por `gerar(modelo, seq, junior)`;
/// devolve quantos entraram. O nome de cada gerado vem de [`nomes::gerar`]:
/// nacionalidade `sigla`, semente `clube` e o indice do gerado no clube, sem
/// repetir o elenco nem nenhum nome de `reais` (minusculas).
fn ensure_squad_quotas(
    profissionais: &mut Vec<Jogador>,
    juniores: &mut Vec<Jogador>,
    (clube, sigla, reais): (&str, &str, &BTreeSet<String>),
    player_seq: &mut u32,
    mut gerar: impl FnMut(&BfPlayer, u32, bool) -> Jogador,
) -> usize {
    let conf = confederacao_brasfoot(&sigla.to_ascii_uppercase());
    let mut usados: BTreeSet<String> = profissionais
        .iter()
        .chain(juniores.iter())
        .map(|j| j.nome.to_lowercase())
        .collect();
    let mut indice = 0u32;
    let mut nome = || {
        indice += 1;
        nomes::gerar(sigla, conf, clube, indice, &mut usados, reais)
    };
    let mut added = 0usize;
    let quotas = [
        (Setor::Goleiro, 0, 3usize),
        (Setor::Defesa, 2, 8usize),
        (Setor::Meio, 3, 7usize),
        (Setor::Ataque, 4, 5usize),
    ];

    for (setor, bf_pos, min_count) in quotas {
        let count = profissionais
            .iter()
            .filter(|j| Setor::natural(&j.posicoes) == Some(setor))
            .count();
        for k in count..min_count {
            *player_seq += 1;
            let synth = BfPlayer {
                nome: nome(),
                pais: 0,
                idade: 21 + i32::try_from(k % 6).unwrap_or(0),
                posicao: bf_pos,
                lado: i32::try_from(k % 2).unwrap_or(0),
                status: 0,
                estrela: false,
                top_mundial: false,
                cr1: if bf_pos == 0 { 2 } else { 11 },
                cr2: if bf_pos == 0 { 0 } else { 12 },
                hash: i32::try_from((*player_seq % 10) + 1).unwrap_or(5),
                tid: 0,
                ..BfPlayer::default()
            };
            profissionais.push(gerar(&synth, *player_seq, false));
            added += 1;
        }
    }

    while profissionais.len() < 23 {
        *player_seq += 1;
        let synth = BfPlayer {
            nome: nome(),
            pais: 0,
            idade: 22,
            posicao: 3,
            lado: 0,
            status: 0,
            estrela: false,
            top_mundial: false,
            cr1: 11,
            cr2: 12,
            hash: i32::try_from((*player_seq % 10) + 1).unwrap_or(5),
            tid: 0,
            ..BfPlayer::default()
        };
        profissionais.push(gerar(&synth, *player_seq, false));
        added += 1;
    }

    let jun_positions = [0, 1, 2, 2, 3, 3, 4];
    while juniores.len() < 7 {
        let pos = jun_positions[juniores.len() % jun_positions.len()];
        *player_seq += 1;
        let synth = BfPlayer {
            nome: nome(),
            pais: 0,
            idade: 17 + i32::try_from(juniores.len() % 3).unwrap_or(0),
            posicao: pos,
            lado: i32::try_from(juniores.len() % 2).unwrap_or(0),
            status: 0,
            estrela: false,
            top_mundial: false,
            cr1: if pos == 0 { 2 } else { 13 },
            cr2: if pos == 0 { 0 } else { 11 },
            hash: i32::try_from((*player_seq % 10) + 1).unwrap_or(5),
            tid: 0,
            ..BfPlayer::default()
        };
        juniores.push(gerar(&synth, *player_seq, true));
        added += 1;
    }

    added
}

/// `import-csv --completar-cotas`: completa as cotas de `clube` com atletas
/// gerados como os da importacao do Brasfoot, na forca estimada do elenco
/// ([`forca_do_elenco`]). Os ids sao `<clube>-cota<n>`; devolve quantos
/// entraram.
pub fn completar_cotas(clube: &mut Clube, base_year: u16) -> usize {
    let ovr = forca_do_elenco(&clube.profissionais);
    let (id, pais) = (clube.id.clone(), clube.pais.clone());
    // o csv nao conhece os outros clubes: o elenco do proprio clube basta
    let reais = BTreeSet::new();
    let sigla = pais.to_ascii_uppercase();
    let mut seq = 0;
    ensure_squad_quotas(
        &mut clube.profissionais,
        &mut clube.juniores,
        (&clube.id, &sigla, &reais),
        &mut seq,
        |p, n, junior| {
            // o junior sai 10 pontos abaixo, como em `compute_base_overall`
            let base = if junior { ovr - 10 } else { ovr };
            jogador_de(
                p,
                base.clamp(25, 94),
                &format!("{id}-cota{n}"),
                pais.clone(),
                base_year,
            )
        },
    )
}

/// A forca base que gerou cada atleta (a media dos atributos de linha, ou dos
/// de goleiro, o que for maior); a mediana do elenco, ou 50 sem ninguem.
// ponytail: estimativa pelo inverso aproximado de `synthesize_attributes`;
// trocar pela forca do core se o data-builder um dia puder usa-la
fn forca_do_elenco(elenco: &[Jogador]) -> i32 {
    let mut forcas: Vec<i32> = elenco
        .iter()
        .map(|j| {
            let a = &j.atributos;
            let (t, f, m, g) = (&a.tecnicos, &a.fisicos, &a.mentais, &a.goleiro);
            let linha = [
                t.finalizacao,
                t.passe,
                t.drible,
                t.cruzamento,
                t.desarme,
                t.cabeceio,
                f.velocidade,
                f.resistencia,
                f.forca,
                m.posicionamento,
                m.decisao,
                m.lideranca,
                m.temperamento,
            ];
            let gol = [g.reflexo, g.posicionamento, g.saida_do_gol];
            let media = |v: &[u8]| v.iter().map(|&x| i32::from(x)).sum::<i32>() / v.len() as i32;
            media(&linha).max(media(&gol) - 2)
        })
        .collect();
    forcas.sort_unstable();
    forcas.get(forcas.len() / 2).copied().unwrap_or(50)
}

fn build_uniforms(cor1: &str, cor2: &str, cor_base: i32, has_third: bool) -> Vec<Uniforme> {
    let mut kits = vec![
        Uniforme {
            camisa: cor1.to_owned(),
            calcao: cor2.to_owned(),
            meiao: cor1.to_owned(),
        },
        Uniforme {
            camisa: cor2.to_owned(),
            calcao: cor1.to_owned(),
            meiao: cor2.to_owned(),
        },
    ];
    if has_third {
        let third_color = match cor_base {
            0 => "#1f2937",
            1 => "#f8fafc",
            2 => "#b91c1c",
            3 => "#15803d",
            4 => "#1d4ed8",
            5 => "#eab308",
            _ => "#334155",
        };
        kits.push(Uniforme {
            camisa: third_color.to_owned(),
            calcao: cor1.to_owned(),
            meiao: third_color.to_owned(),
        });
    }
    kits
}

fn country_colors(code: &str) -> Cores {
    let (p, s) = match code {
        "BRA" => ("#ffdf00", "#009c3b"),
        "ARG" => ("#74acdf", "#ffffff"),
        "POR" => ("#ff0000", "#006600"),
        "ESP" => ("#aa151b", "#f1bf00"),
        "FRA" => ("#002395", "#ffffff"),
        "ALE" => ("#ffffff", "#000000"),
        "ITA" => ("#0066cc", "#ffffff"),
        "ING" => ("#ffffff", "#cf081f"),
        "URU" => ("#5eb3e4", "#000000"),
        "COL" => ("#fcd116", "#003893"),
        _ => ("#1b2a49", "#d9e2ec"),
    };
    Cores {
        primaria: p.to_owned(),
        secundaria: s.to_owned(),
    }
}

fn add_club_assets(
    files: &mut Files,
    stats: &mut ConvertStats,
    assets: &BfAssetIndex,
    team: &BfTeam,
    club_id: &str,
    with_mini: bool,
    generate_missing: bool,
) -> Result<()> {
    let key = team.file_ref.to_lowercase();
    if let Some(bytes) = read_valid_png(assets.team_escudos.get(&key))? {
        files.insert(format!("assets/escudos/{club_id}.png"), bytes);
        stats.assets_escudos += 1;
    } else if generate_missing {
        let bytes = generate_shield_png(&team.cor1, &team.cor2);
        files.insert(format!("assets/escudos/{club_id}.png"), bytes);
        stats.assets_escudos += 1;
        stats.assets_generated += 1;
    }
    if with_mini && let Some(bytes) = read_valid_png(assets.team_escudos_mini.get(&key))? {
        files.insert(format!("assets/escudos-mini/{club_id}.png"), bytes);
        stats.assets_escudos_mini += 1;
    }
    for (num, map) in [
        (1u8, &assets.team_camisas1),
        (2u8, &assets.team_camisas2),
        (3u8, &assets.team_camisas3),
    ] {
        if let Some(bytes) = read_valid_png(map.get(&key))? {
            files.insert(format!("assets/camisas/{club_id}-{num}.png"), bytes);
            stats.assets_camisas += 1;
        } else if generate_missing && num <= 2 {
            let (p, s) = if num == 1 {
                (team.cor1.as_str(), team.cor2.as_str())
            } else {
                (team.cor2.as_str(), team.cor1.as_str())
            };
            let bytes = generate_jersey_png(p, s, num);
            files.insert(format!("assets/camisas/{club_id}-{num}.png"), bytes);
            stats.assets_camisas += 1;
            stats.assets_generated += 1;
        }
    }
    Ok(())
}

/// Frente BF: a taca do Brasfoot da competicao `comp_id`, pela primeira das
/// `chaves` (nomes de `trofeus/` em minusculas) que existir, em
/// `assets/trofeus/<comp_id>.png`. Sem ela, a competicao fica com o trofeu
/// padrao do jogo (as tacas genericas do Brasfoot nao entram).
fn add_trofeu(
    files: &mut Files,
    stats: &mut ConvertStats,
    assets: &BfAssetIndex,
    comp_id: &str,
    chaves: &[String],
) -> Result<()> {
    for chave in chaves {
        if let Some(bytes) = read_valid_png(assets.trofeus.get(chave))? {
            stats.trofeus_brasfoot += 1;
            stats.trofeus_bytes += bytes.len();
            files.insert(format!("assets/trofeus/{comp_id}.png"), bytes);
            return Ok(());
        }
    }
    stats.trofeus_padrao += 1;
    Ok(())
}

fn add_selecao_assets(
    files: &mut Files,
    stats: &mut ConvertStats,
    assets: &BfAssetIndex,
    code: &str,
    slug: &str,
) -> Result<()> {
    let key = code.to_lowercase();
    if let Some(bytes) = read_valid_png(assets.selecao_escudos.get(&key))? {
        files.insert(format!("assets/escudos/{slug}.png"), bytes);
        stats.assets_escudos += 1;
    }
    for (num, map) in [
        (1u8, &assets.selecao_camisas1),
        (2u8, &assets.selecao_camisas2),
    ] {
        if let Some(bytes) = read_valid_png(map.get(&key))? {
            files.insert(format!("assets/camisas/{slug}-{num}.png"), bytes);
            stats.assets_camisas += 1;
        }
    }
    Ok(())
}

fn read_valid_png(path: Option<&std::path::PathBuf>) -> Result<Option<Vec<u8>>> {
    let Some(path) = path else {
        return Ok(None);
    };
    let bytes = fs::read(path).with_context(|| format!("lendo asset {}", path.display()))?;
    if bytes.len() >= PNG_MAGIC.len() && &bytes[..PNG_MAGIC.len()] == PNG_MAGIC {
        Ok(Some(bytes))
    } else {
        Ok(None)
    }
}

/// Grava os arquivos desempacotados em um diretorio (opcional, para inspecao).
pub fn write_files_dir(dir: &Path, files: &Files) -> Result<()> {
    for (rel, bytes) in files {
        let full = dir.join(rel);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("criando diretorio {}", parent.display()))?;
        }
        fs::write(&full, bytes).with_context(|| format!("gravando {}", full.display()))?;
    }
    Ok(())
}

fn unique_slug(base: &str, used: &mut BTreeSet<String>) -> String {
    if used.insert(base.to_owned()) {
        return base.to_owned();
    }
    for n in 2u32.. {
        let candidate = format!("{base}-{n}");
        if used.insert(candidate.clone()) {
            return candidate;
        }
    }
    base.to_owned()
}

pub fn slugify(raw: &str, fallback: &str, max_len: usize) -> String {
    let mut out = String::with_capacity(raw.len().min(max_len));
    let mut prev_dash = true;
    for ch in raw.chars() {
        let mapped = match ch {
            'a'..='z' | '0'..='9' => Some(ch),
            'A'..='Z' => Some(ch.to_ascii_lowercase()),
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' | 'Á' | 'À' | 'Â' | 'Ã' | 'Ä' | 'Å' => {
                Some('a')
            }
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => Some('e'),
            'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => Some('i'),
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'ø' | 'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' | 'Ø' | 'º' => {
                Some('o')
            }
            'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => Some('u'),
            'ç' | 'Ç' | 'ć' | 'č' => Some('c'),
            'ñ' | 'Ñ' | 'ń' => Some('n'),
            'ý' | 'ÿ' | 'Ý' => Some('y'),
            'ş' | 'š' | 'Ş' | 'Š' => Some('s'),
            'ž' | 'ź' | 'ż' => Some('z'),
            'ğ' | 'Ğ' => Some('g'),
            'ł' | 'Ł' => Some('l'),
            '_' | '-' | ' ' | '.' | '/' => None,
            _ => None,
        };
        if let Some(c) = mapped {
            if out.len() >= max_len {
                break;
            }
            out.push(c);
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() && out.len() + 1 < max_len {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        fallback.to_owned()
    } else {
        out
    }
}

#[cfg(test)]
mod importer_tests {
    use super::*;

    /// Frente N: o elenco vazio completado sai com nomes verossimeis, unicos,
    /// iguais a cada rodada e fora da lista de reais.
    #[test]
    fn cotas_geram_nomes_reais_e_unicos() {
        let completa = |reais: &BTreeSet<String>| {
            let (mut prof, mut jun, mut seq) = (Vec::new(), Vec::new(), 0);
            ensure_squad_quotas(
                &mut prof,
                &mut jun,
                ("clube-x", "BRA", reais),
                &mut seq,
                |p, n, _| jogador_de(p, 50, &format!("j{n}"), "bra".to_owned(), 2027),
            );
            prof.into_iter()
                .chain(jun)
                .map(|j| j.nome)
                .collect::<Vec<_>>()
        };
        let nomes = completa(&BTreeSet::new());
        assert_eq!(nomes.len(), 30);
        assert!(
            nomes
                .iter()
                .all(|n| !n.starts_with("Base ") && !n.contains("clube-x"))
        );
        let unicos: BTreeSet<_> = nomes.iter().collect();
        assert_eq!(unicos.len(), nomes.len());
        assert_eq!(completa(&BTreeSet::new()), nomes);
        let reais: BTreeSet<String> = nomes.iter().map(|n| n.to_lowercase()).collect();
        assert!(
            completa(&reais)
                .iter()
                .all(|n| !reais.contains(&n.to_lowercase()))
        );
    }

    /// I6: `hash` 1..=10 e faixa de potencial; 0 e desconhecido (so a estimativa).
    #[test]
    fn hash_is_a_potential_band() {
        let unknown = compute_potential(50, 30, false, false, 0);
        assert_eq!(unknown, 50);
        assert_eq!(compute_potential(50, 30, false, false, 10), 95);
        assert_eq!(compute_potential(50, 30, false, false, 1), 50);
        assert!(compute_potential(50, 30, false, false, 7) > unknown);
    }

    /// I7: `tid` unico vira id estavel; repetido ou zero cai na sequencia.
    #[test]
    fn tid_gives_stable_ids() {
        let mut used = BTreeSet::new();
        assert_eq!(player_id(42, 1, &mut used), "bf42");
        assert_eq!(player_id(42, 2, &mut used), "j2");
        assert_eq!(player_id(0, 3, &mut used), "j3");
    }

    /// Story 20.1: cada sigla tem uma confederacao so.
    #[test]
    fn confederacao_das_siglas() {
        let mut vistas = BTreeSet::new();
        for (_, siglas) in CONFEDERACOES {
            for s in siglas.split_whitespace() {
                assert!(vistas.insert(s), "{s} repetida");
            }
        }
        assert_eq!(vistas.len(), 224);
        assert_eq!(confederacao_brasfoot("ESP"), Some(Confederation::Uefa));
        assert_eq!(confederacao_brasfoot("BRA"), Some(Confederation::Conmebol));
        assert_eq!(confederacao_brasfoot("NIR"), Some(Confederation::Caf));
        assert_eq!(confederacao_brasfoot("XYZ"), None);
        // calendario europeu fora da Uefa, e ano civil dentro dela
        assert!(temporada_cruza_o_ano("ING"));
        assert!(temporada_cruza_o_ano("ARS"));
        assert!(temporada_cruza_o_ano("MEX"));
        assert!(!temporada_cruza_o_ano("NOR"));
        assert!(!temporada_cruza_o_ano("BRA"));
        assert!(!temporada_cruza_o_ano("JAP"));
    }

    /// Nome generico vira "Nª Divisão"; nome proprio fica.
    #[test]
    fn nome_do_brasileiro_sai_certo_e_avisa_o_errado() {
        let (nome, aviso) = nome_nacional("BRA", "Brasil", "Brasil", "Série A", 1);
        assert_eq!(nome, "Brasileiro Série A");
        assert!(aviso.is_some_and(|a| a.contains("\"Brasil - Série A\"")));
        let (nome, aviso) = nome_nacional("BRA", "Brasil", "Liga Brasil", "2ª Divisão", 2);
        assert_eq!(
            (nome.as_str(), aviso.is_some()),
            ("Brasileiro Série B", true)
        );
        let (nome, aviso) = nome_nacional("BRA", "Brasil", "Brasileirão", "Série C", 3);
        assert_eq!(
            (nome.as_str(), aviso.is_some()),
            ("Brasileiro Série C", true)
        );
        let (nome, aviso) = nome_nacional("BRA", "Brasil", "Brasileiro", "Série D", 4);
        assert_eq!((nome.as_str(), aviso), ("Brasileiro Série D", None));
    }

    #[test]
    fn liga_estrangeira_usa_o_nome_do_campeonato_e_nao_o_do_pais() {
        let (nome, aviso) = nome_nacional("ALE", "Alemanha", "Alemanha", "Bundesliga", 1);
        assert_eq!((nome.as_str(), aviso.is_some()), ("Bundesliga", true));
        let (nome, aviso) = nome_nacional("ALE", "Alemanha", "", "Bundesliga", 1);
        assert_eq!((nome.as_str(), aviso), ("Bundesliga", None));
        let (nome, aviso) = nome_nacional("ING", "Inglaterra", "Premier", "1ª Divisão", 1);
        assert_eq!((nome.as_str(), aviso), ("Premier - 1ª Divisão", None));
        // sem o nome do campeonato na base: fica o do pais, mas o relatorio avisa
        let (_, aviso) = nome_nacional("SMR", "San Marino", "San Marino", "1ª Divisão", 1);
        assert!(aviso.is_some());
    }

    #[test]
    fn nomes_das_divisoes() {
        assert_eq!(nome_da_divisao("1º Divisão", 1), "1ª Divisão");
        assert_eq!(nome_da_divisao("2° DIvisão", 2), "2ª Divisão");
        assert_eq!(nome_da_divisao("4ª divisão", 4), "4ª Divisão");
        assert_eq!(nome_da_divisao("3 Divisao", 3), "3ª Divisão");
        assert_eq!(nome_da_divisao("", 2), "2ª Divisão");
        assert_eq!(nome_da_divisao("Premier League", 1), "Premier League");
        assert_eq!(nome_da_divisao("3 Liga", 3), "3 Liga");
        assert_eq!(nome_da_divisao("2. League", 2), "2. League");
    }
}

#[cfg(test)]
mod tests_trocas {
    use super::*;

    #[test]
    fn troca_quatro_entre_divisoes_de_oito_ou_mais() {
        assert_eq!(trocas_estaduais(&[12, 12, 16, 22]), [4, 4, 4]);
        assert_eq!(trocas_estaduais(&[8, 9]), [4]);
        assert_eq!(trocas_estaduais(&[12]), Vec::<u16>::new());
    }

    #[test]
    fn troca_dois_com_divisao_de_menos_de_oito() {
        // AC 6/6; SC 12/10/6: so o par da pequena troca 2
        assert_eq!(trocas_estaduais(&[6, 6]), [2]);
        assert_eq!(trocas_estaduais(&[12, 10, 6]), [4, 2]);
    }

    #[test]
    fn troca_dois_com_divisao_do_meio_que_trocaria_todos() {
        // AP 8/8/10/9, ES 10/8/7, RN 8/8/8 no Brasfoot
        assert_eq!(trocas_estaduais(&[8, 8, 10, 9]), [2, 2, 4]);
        assert_eq!(trocas_estaduais(&[10, 8, 7]), [2, 2]);
        assert_eq!(trocas_estaduais(&[8, 8, 8]), [2, 2]);
    }
}

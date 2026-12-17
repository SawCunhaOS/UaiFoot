//! Leitura dos registros e validacao estrutural e referencial.

use std::collections::{BTreeMap, BTreeSet};

use serde::de::DeserializeOwned;
use uaifoot_core::Slug;
use uaifoot_rules::{
    Attribute, Calendario, CompetitionDef, EntrySource, HomeRule, LawsDef, PlayerRulesDef,
    Position, RatingTableDef, RecoveryRules, RegrasTatica, ReviewablePlay, RuleSet, StageDef,
};

use crate::manifest::MANIFEST_PATH;
use crate::schema::{
    self, Amistoso, Arbitro, CalendarioAno, Clube, Cores, Estadio, Jogador, Selecao, Setor,
};
use crate::{Files, PackError};

mod calendar;
pub(crate) use calendar::check_inicio;
mod entries;
mod ranking;

/// Duracao maxima de uma checagem do VAR, em segundos.
const MAX_CHECAGEM_S: u16 = 600;
const CALENDAR_PATH: &str = "calendario.ron";
/// Em `regras/`, mas nao e um [`RuleSet`].
const PLAYER_RULES_PATH: &str = "regras/jogadores.ron";
/// Opcional: sem ele o quadro fica vazio.
const REFEREES_PATH: &str = "arbitros.json";
/// Opcional: a atribuicao das fontes e licencas dos dados (pack de dados
/// reais, AD-12), em texto UTF-8. O motor nao le; so viaja com o pack.
pub const ATRIBUICAO_PATH: &str = "licencas.txt";
/// A regra do W.O. nao deixa uma partida seguir com menos.
const MIN_EM_CAMPO: u8 = 7;
/// Celulas de uma formacao: o time menos o goleiro.
const JOGADORES_DE_LINHA: usize = 10;
const MAX_ENCAIXE_BPS: u16 = 2_000;
const TOTAL_CARACTERISTICAS: usize = 10;
const MAX_CARACTERISTICAS: usize = 2;
const PESO_TOTAL_BPS: u32 = 10_000;
const MIN_PROFISSIONAIS: usize = 23;
const MIN_JUNIORES: usize = 7;
const COTAS: [(Setor, &str, usize); 4] = [
    (Setor::Goleiro, "GOL", 3),
    (Setor::Defesa, "DEF", 8),
    (Setor::Meio, "MEI", 7),
    (Setor::Ataque, "ATA", 5),
];

/// Registros do pack indexados pelo `id` textual.
#[derive(Debug, Default)]
pub struct Records {
    pub regras: BTreeMap<String, RuleSet>,
    pub regras_jogadores: PlayerRulesDef,
    pub competicoes: BTreeMap<String, CompetitionDef>,
    pub calendario: Calendario,
    pub selecoes: BTreeMap<String, Selecao>,
    pub estadios: BTreeMap<String, Estadio>,
    pub arbitros: BTreeMap<String, Arbitro>,
    pub clubes: BTreeMap<String, Clube>,
    /// Por ano (o do nome `calendario-<ano>.ron`).
    pub amistosos: BTreeMap<u16, Vec<Amistoso>>,
    /// Assets opcionais em PNG (`assets/escudos/<id>.png`, `assets/escudos-mini/<id>.png`,
    /// `assets/camisas/<id>-<1|2|3>.png` e a taca `assets/trofeus/<competicao>.png`).
    pub assets: BTreeMap<String, Vec<u8>>,
}

/// Le todos os arquivos (menos o manifesto) e valida o conjunto.
pub fn validate(files: &Files) -> Result<Records, PackError> {
    validate_entries(files.iter().map(|(p, c)| (p.as_str(), c.as_slice())))
}

/// [`validate`] de entradas emprestadas (as de [`crate::archive::entries`]).
pub(crate) fn validate_entries<'a>(
    files: impl IntoIterator<Item = (&'a str, &'a [u8])>,
) -> Result<Records, PackError> {
    let mut p = Parser::default();
    for (path, bytes) in files {
        p.entry(path, bytes)?;
    }
    check(p.finish()?)
}

/// Valida o conjunto ja lido por um [`Parser`].
pub(crate) fn check(records: Records) -> Result<Records, PackError> {
    check_player_rules(&records.regras_jogadores)?;
    for (id, regras) in &records.regras {
        let path = format!("regras/{id}.ron");
        check_laws(&path, &regras.leis)?;
        check_tactics(&path, &regras.tatica)?;
        check_ratings(&path, &regras.notas)?;
    }
    check_references(&records)?;
    check_competition_var(&records)?;
    // antes das fases: um erro de vaga aponta a fonte, nao so a contagem
    entries::check_entries(&records)?;
    check_stages(&records)?;
    // depois das vagas e fases: as origens dos pontos ja sao validas
    ranking::check_ranking(&records)?;
    check_friendlies(&records)?;
    // depois das fases e dos amistosos: o alocador conta com ambos validos
    calendar::check_calendar(&records)?;
    check_referees(&records)?;
    for (id, clube) in &records.clubes {
        let path = format!("clubes/{id}.json");
        for jogador in squad(clube) {
            check_player(&path, jogador, &records.regras_jogadores)?;
        }
        check_squad(clube)?;
    }
    Ok(records)
}

/// Le os arquivos do pack um por vez, em ordem de caminho, sem precisar de
/// todos juntos na memoria (o `load_reader` le o `.uaipack` por streaming).
#[derive(Default)]
pub(crate) struct Parser {
    r: Records,
    calendario: Option<Calendario>,
    regras_jogadores: Option<PlayerRulesDef>,
}

impl Parser {
    /// Le um arquivo (o manifesto e ignorado: quem le e o `PackManifest`).
    pub(crate) fn entry(&mut self, path: &str, bytes: &[u8]) -> Result<(), PackError> {
        let path = &path.to_owned();
        let r = &mut self.r;
        if path == MANIFEST_PATH {
            return Ok(());
        }
        if path == CALENDAR_PATH {
            self.calendario = Some(from_ron(path, bytes)?);
            return Ok(());
        }
        if path == PLAYER_RULES_PATH {
            self.regras_jogadores = Some(from_ron(path, bytes)?);
            return Ok(());
        }
        if path == REFEREES_PATH {
            for arbitro in from_json::<Vec<Arbitro>>(path, bytes)? {
                check_id(path, &arbitro.id)?;
                let id = arbitro.id.clone();
                if r.arbitros.insert(id.clone(), arbitro).is_some() {
                    return Err(PackError::DuplicateId {
                        caminho: path.clone(),
                        tipo: "arbitro",
                        id,
                    });
                }
            }
            return Ok(());
        }
        let unknown = || PackError::InvalidPath {
            caminho: path.clone(),
            motivo: "arquivo fora do formato do pack",
        };
        if path == ATRIBUICAO_PATH {
            std::str::from_utf8(bytes).map_err(|_| PackError::InvalidPath {
                caminho: path.clone(),
                motivo: "a atribuicao precisa ser texto UTF-8",
            })?;
            return Ok(());
        }
        if let Some(ano) = calendar_year(path) {
            let calendario: CalendarioAno = from_ron(path, bytes)?;
            r.amistosos.insert(ano, calendario.amistosos);
            return Ok(());
        }
        if let Some(subpath) = path.strip_prefix("assets/") {
            parse_asset(&mut r.assets, path, subpath, bytes)?;
            return Ok(());
        }
        let (dir, file) = path.split_once('/').ok_or_else(unknown)?;
        let (stem, ext) = file.rsplit_once('.').ok_or_else(unknown)?;
        match (dir, ext) {
            ("regras", "ron") => add(&mut r.regras, path, stem, from_ron(path, bytes)?, |x| &x.id),
            ("competicoes", "ron") => add(
                &mut r.competicoes,
                path,
                stem,
                from_ron(path, bytes)?,
                |x| &x.id,
            ),
            ("selecoes", "json") => {
                add(&mut r.selecoes, path, stem, from_json(path, bytes)?, |x| {
                    &x.id
                })
            }
            ("estadios", "json") => {
                add(&mut r.estadios, path, stem, from_json(path, bytes)?, |x| {
                    &x.id
                })
            }
            ("clubes", "json") => add(&mut r.clubes, path, stem, from_json(path, bytes)?, |x| {
                &x.id
            }),
            _ => Err(unknown()),
        }
    }

    /// Os registros lidos, se nao faltar arquivo obrigatorio.
    pub(crate) fn finish(self) -> Result<Records, PackError> {
        let mut r = self.r;
        r.calendario = self.calendario.ok_or(PackError::MissingFile {
            caminho: CALENDAR_PATH,
        })?;
        r.regras_jogadores = self.regras_jogadores.ok_or(PackError::MissingFile {
            caminho: PLAYER_RULES_PATH,
        })?;
        if r.regras.is_empty() {
            return Err(PackError::MissingFile {
                caminho: "regras/<id>.ron",
            });
        }
        Ok(r)
    }
}

/// Assinatura de arquivo PNG.
pub(crate) const PNG_MAGIC: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

/// Valida o caminho e o cabecalho PNG de um asset opcional em `assets/`.
fn parse_asset(
    assets: &mut BTreeMap<String, Vec<u8>>,
    path: &str,
    subpath: &str,
    bytes: &[u8],
) -> Result<(), PackError> {
    let unknown = || PackError::InvalidPath {
        caminho: path.to_owned(),
        motivo: "asset fora do formato do pack",
    };
    let (kind, file) = subpath.split_once('/').ok_or_else(unknown)?;
    let stem = file.strip_suffix(".png").ok_or_else(unknown)?;
    let entity_id = asset_entity_id(kind, stem).ok_or_else(unknown)?;
    check_id(path, entity_id)?;
    if bytes.len() < PNG_MAGIC.len() || &bytes[..PNG_MAGIC.len()] != PNG_MAGIC {
        return Err(invalid(
            path,
            entity_id,
            "asset deve ser um arquivo PNG valido",
        ));
    }
    assets.insert(path.to_owned(), bytes.to_vec());
    Ok(())
}

/// Extrai o `id` da entidade (clube ou selecao; competicao em `trofeus/`) a
/// partir de `(pasta, stem)` em `assets/`.
fn asset_entity_id<'a>(kind: &str, stem: &'a str) -> Option<&'a str> {
    match kind {
        "escudos" | "escudos-mini" | "trofeus" => Some(stem),
        "camisas" => {
            let (id, kit) = stem.rsplit_once('-')?;
            matches!(kit, "1" | "2" | "3").then_some(id)
        }
        _ => None,
    }
}

/// O ano de um caminho `calendario-<AAAA>.ron`.
fn calendar_year(path: &str) -> Option<u16> {
    let year = path.strip_prefix("calendario-")?.strip_suffix(".ron")?;
    let shaped = year.len() == 4 && year.bytes().all(|b| b.is_ascii_digit());
    year.parse().ok().filter(|_| shaped)
}

/// Data no ano do arquivo, regras e clubes existentes, clubes diferentes, e no
/// maximo um jogo por clube por dia.
fn check_friendlies(r: &Records) -> Result<(), PackError> {
    let mut ocupados = BTreeSet::new();
    for (&ano, amistosos) in &r.amistosos {
        let path = format!("calendario-{ano:04}.ron");
        for a in amistosos {
            let registro = format!("{} {} x {}", a.data, a.mandante, a.visitante);
            let no_ano = schema::parse_date(&a.data).is_some_and(|d| d.year() == i32::from(ano));
            if !no_ano {
                let motivo = "data deve ser AAAA-MM-DD no ano do arquivo";
                return Err(invalid(&path, &registro, motivo));
            }
            check_ref(&r.regras, "regras", &path, &registro, &a.regras)?;
            if a.mandante == a.visitante {
                return Err(invalid(&path, &registro, "o clube joga contra si mesmo"));
            }
            for clube in [&a.mandante, &a.visitante] {
                check_ref(&r.clubes, "clube", &path, &registro, clube)?;
                if !ocupados.insert((&a.data, clube)) {
                    return Err(invalid(&path, &registro, "clube com dois jogos no dia"));
                }
            }
        }
    }
    Ok(())
}

fn from_ron<T: DeserializeOwned>(path: &str, bytes: &[u8]) -> Result<T, PackError> {
    ron::de::from_bytes(bytes).map_err(|e| PackError::Parse {
        caminho: path.to_owned(),
        motivo: e.to_string(),
    })
}

fn from_json<T: DeserializeOwned>(path: &str, bytes: &[u8]) -> Result<T, PackError> {
    serde_json::from_slice(bytes).map_err(|e| PackError::Parse {
        caminho: path.to_owned(),
        motivo: e.to_string(),
    })
}

/// Insere um registro de arquivo individual: o nome do arquivo e o `id`.
fn add<T>(
    map: &mut BTreeMap<String, T>,
    path: &str,
    stem: &str,
    record: T,
    id: fn(&T) -> &String,
) -> Result<(), PackError> {
    let found = id(&record);
    check_id(path, found)?;
    if found != stem {
        return Err(invalid(
            path,
            found,
            "o nome do arquivo deve ser igual ao id",
        ));
    }
    // caminhos sao unicos no mapa, entao `stem` nao se repete no mesmo tipo
    map.insert(stem.to_owned(), record);
    Ok(())
}

fn invalid(path: &str, registro: &str, motivo: &str) -> PackError {
    PackError::InvalidRecord {
        caminho: path.to_owned(),
        registro: registro.to_owned(),
        motivo: motivo.to_owned(),
    }
}

fn check_id(path: &str, id: &str) -> Result<(), PackError> {
    Slug::try_from(id.to_owned())
        .map(drop)
        .map_err(|_| invalid(path, id, "id aceita so a-z, 0-9 e `-`"))
}

fn check_ref<T>(
    map: &BTreeMap<String, T>,
    tipo: &'static str,
    path: &str,
    registro: &str,
    id: &str,
) -> Result<(), PackError> {
    if map.contains_key(id) {
        return Ok(());
    }
    Err(PackError::UnknownReference {
        caminho: path.to_owned(),
        registro: registro.to_owned(),
        tipo,
        id: id.to_owned(),
    })
}

fn check_colors<'a>(
    path: &str,
    registro: &str,
    colors: impl IntoIterator<Item = &'a String>,
) -> Result<(), PackError> {
    let valid = |c: &str| {
        c.strip_prefix('#')
            .is_some_and(|hex| hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
    };
    match colors.into_iter().find(|c| !valid(c)) {
        None => Ok(()),
        Some(color) => Err(invalid(
            path,
            registro,
            &format!("cor {color:?} deve ser #rrggbb"),
        )),
    }
}

fn pair(cores: &Cores) -> [&String; 2] {
    [&cores.primaria, &cores.secundaria]
}

fn check_player_rules(regras: &PlayerRulesDef) -> Result<(), PackError> {
    let error = |motivo: String| invalid(PLAYER_RULES_PATH, "jogadores", &motivo);
    let perdas = regras.perdas_bps;
    if [perdas.natural, perdas.adaptado, perdas.improvisado]
        .iter()
        .any(|&p| u32::from(p) > PESO_TOTAL_BPS)
    {
        return Err(error("perdas_bps deve ser 0..=10000".to_owned()));
    }
    let faixas = regras.faixas_potencial;
    if !(1 <= faixas.alto && faixas.alto < faixas.muito_alto && faixas.muito_alto <= 99) {
        return Err(error(
            "faixas_potencial deve ter 1 <= alto < muito_alto <= 99".to_owned(),
        ));
    }
    let catalogo = &regras.caracteristicas;
    let distintas: BTreeSet<_> = catalogo.iter().filter(|t| !t.0.is_empty()).collect();
    if catalogo.len() != TOTAL_CARACTERISTICAS || distintas.len() != TOTAL_CARACTERISTICAS {
        return Err(error(format!(
            "caracteristicas deve ter {TOTAL_CARACTERISTICAS} nomes distintos"
        )));
    }
    for posicao in Position::ALL {
        let soma: Option<u32> = regras
            .pesos
            .get(&posicao)
            .map(|pesos| pesos.values().map(|&p| u32::from(p)).sum());
        if soma != Some(PESO_TOTAL_BPS) {
            return Err(error(format!(
                "pesos de {} devem existir e somar {PESO_TOTAL_BPS}",
                // como no arquivo: `GOL`, `CA`
                format!("{posicao:?}").to_uppercase()
            )));
        }
    }
    check_recovery_rules(&regras.recuperacao)?;
    check_compatibilidade(regras).map_err(error)
}

/// A matriz de compatibilidade (vazia = desligada): goleiro so com goleiro,
/// cada linha de campo com todas as posicoes de linha, diagonal 0, perdas
/// abaixo da de emergencia e os lados espelhados (LD/LE, PD/PE).
fn check_compatibilidade(regras: &PlayerRulesDef) -> Result<(), String> {
    let matriz = &regras.compatibilidade;
    if u32::from(regras.perda_emergencia_bps) > PESO_TOTAL_BPS {
        return Err("perda_emergencia_bps deve ser 0..=10000".to_owned());
    }
    if matriz.is_empty() {
        return Ok(());
    }
    let nome = |p: Position| format!("{p:?}").to_uppercase();
    let espelho = |p| match p {
        Position::Ld => Position::Le,
        Position::Le => Position::Ld,
        Position::Pd => Position::Pe,
        Position::Pe => Position::Pd,
        outra => outra,
    };
    let perda = |de: Position, em: Position| matriz.get(&de).and_then(|l| l.get(&em)).copied();
    for de in Position::ALL {
        if !matriz.contains_key(&de) {
            return Err(format!("compatibilidade sem a linha {}", nome(de)));
        }
        for em in Position::ALL {
            let goleiro = (de == Position::Gol) != (em == Position::Gol);
            match perda(de, em) {
                Some(_) if goleiro => {
                    return Err(format!(
                        "compatibilidade: GOL so com GOL ({} em {})",
                        nome(de),
                        nome(em)
                    ));
                }
                None if !goleiro => {
                    return Err(format!("compatibilidade sem {} em {}", nome(de), nome(em)));
                }
                Some(v) if de == em && v != 0 => {
                    return Err(format!(
                        "compatibilidade: diagonal de {} deve ser 0",
                        nome(de)
                    ));
                }
                Some(v) if v >= regras.perda_emergencia_bps => {
                    return Err(format!(
                        "compatibilidade de {} em {} deve ficar abaixo de perda_emergencia_bps",
                        nome(de),
                        nome(em)
                    ));
                }
                _ => {}
            }
            if perda(de, em) != perda(espelho(de), espelho(em)) {
                return Err(format!(
                    "compatibilidade: {} em {} deve espelhar {} em {}",
                    nome(de),
                    nome(em),
                    nome(espelho(de)),
                    nome(espelho(em))
                ));
            }
        }
    }
    Ok(())
}

fn check_recovery_rules(rec: &RecoveryRules) -> Result<(), PackError> {
    let erro = |campo: &str, motivo: &str| {
        Err(PackError::InvalidPlayerRules {
            caminho: PLAYER_RULES_PATH.to_owned(),
            campo: campo.to_owned(),
            motivo: motivo.to_owned(),
        })
    };
    check_contiguous_bands(
        "recuperacao.faixas_resistencia",
        &rec.faixas_resistencia,
        1,
        99,
    )?;
    check_contiguous_bands("recuperacao.faixas_idade", &rec.faixas_idade, 0, 99)?;
    for linha in &rec.ganho_condicao {
        for &ganho in linha {
            if !(1..=100).contains(&ganho) {
                return erro(
                    "recuperacao.ganho_condicao",
                    "ganho diario deve ser 1..=100",
                );
            }
        }
    }
    if !(1..=20).contains(&rec.janela_forma) {
        return erro("recuperacao.janela_forma", "deve ser 1..=20");
    }
    if rec.delta_moral_vitoria <= 0 {
        return erro("recuperacao.delta_moral_vitoria", "deve ser positivo");
    }
    if rec.delta_moral_derrota >= 0 {
        return erro("recuperacao.delta_moral_derrota", "deve ser negativo");
    }
    if rec.delta_moral_titular <= 0 {
        return erro("recuperacao.delta_moral_titular", "deve ser positivo");
    }
    if rec.delta_moral_banco >= 0 {
        return erro("recuperacao.delta_moral_banco", "deve ser negativo");
    }
    Ok(())
}

fn check_contiguous_bands(
    campo: &str,
    faixas: &[(u8, u8); 4],
    inicio: u8,
    fim: u8,
) -> Result<(), PackError> {
    let erro = |motivo: &str| {
        Err(PackError::InvalidPlayerRules {
            caminho: PLAYER_RULES_PATH.to_owned(),
            campo: campo.to_owned(),
            motivo: motivo.to_owned(),
        })
    };
    if faixas[0].0 > inicio || faixas[3].1 < fim {
        return erro("faixas devem cobrir todo o dominio sem lacunas");
    }
    for (i, &(min, max)) in faixas.iter().enumerate() {
        if min > max {
            return erro("faixa com min > max");
        }
        if i > 0 {
            let prev_max = faixas[i - 1].1;
            if prev_max.checked_add(1) != Some(min) {
                return erro("faixas com lacuna ou sobreposicao");
            }
        }
    }
    Ok(())
}

fn check_laws(path: &str, leis: &LawsDef) -> Result<(), PackError> {
    let trocas = &leis.substituicoes;
    let contagens = &leis.contagens;
    // (campo, valor, minimo, maximo); um limite que depende de outro campo vem
    // depois dele, para que o erro aponte a causa
    let faixas = [
        (
            "jogadores_em_campo",
            leis.jogadores_em_campo,
            MIN_EM_CAMPO,
            11,
        ),
        (
            "min_jogadores_em_campo",
            leis.min_jogadores_em_campo,
            MIN_EM_CAMPO,
            leis.jogadores_em_campo,
        ),
        ("amarelos_suspensao", leis.amarelos_suspensao, 1, 10),
        (
            "substituicoes.trocas_oficiais",
            trocas.trocas_oficiais,
            1,
            15,
        ),
        (
            "substituicoes.paradas_oficiais",
            trocas.paradas_oficiais,
            1,
            trocas.trocas_oficiais,
        ),
        (
            "substituicoes.prorrogacao_trocas_extra",
            trocas.prorrogacao_trocas_extra,
            0,
            5,
        ),
        (
            "substituicoes.prorrogacao_paradas_extra",
            trocas.prorrogacao_paradas_extra,
            0,
            trocas.prorrogacao_trocas_extra,
        ),
        (
            "substituicoes.trocas_amistoso_selecao",
            trocas.trocas_amistoso_selecao,
            1,
            15,
        ),
        (
            "substituicoes.trocas_amistoso_selecao_com_acordo",
            trocas.trocas_amistoso_selecao_com_acordo,
            trocas.trocas_amistoso_selecao,
            15,
        ),
        ("contagens.reposicao_s", contagens.reposicao_s, 1, 60),
        ("contagens.goleiro_maos_s", contagens.goleiro_maos_s, 1, 60),
        ("contagens.saida_troca_s", contagens.saida_troca_s, 1, 60),
        (
            "contagens.minutos_fora_atendimento",
            contagens.minutos_fora_atendimento,
            1,
            10,
        ),
        (
            "desempate.prorrogacao_minutos",
            leis.desempate.prorrogacao_minutos,
            1,
            30,
        ),
        (
            "desempate.penaltis_cobrancas",
            leis.desempate.penaltis_cobrancas,
            1,
            11,
        ),
    ];
    for (campo, valor, minimo, maximo) in faixas {
        if !(minimo..=maximo).contains(&valor) {
            return Err(invalid_law(
                path,
                campo,
                format!("{valor} fora da faixa {minimo}..={maximo}"),
            ));
        }
    }
    if leis.var.lances_revisaveis.is_empty() {
        return Err(invalid_law(
            path,
            "var.lances_revisaveis",
            "precisa de ao menos um lance".to_owned(),
        ));
    }
    let var = &leis.var;
    if var.erro_claro_bps > 10_000 {
        let motivo = format!("{} fora da faixa 0..=10000", var.erro_claro_bps);
        return Err(invalid_law(path, "var.erro_claro_bps", motivo));
    }
    for (campo, faixa) in [
        ("var.checagem_silenciosa_s", var.checagem_silenciosa_s),
        ("var.correcao_factual_s", var.correcao_factual_s),
        ("var.semiautomatico_s", var.semiautomatico_s),
        ("var.monitor_s", var.monitor_s),
        ("var.escanteio_s", var.escanteio_s),
    ] {
        if faixa.min > faixa.max || faixa.max > MAX_CHECAGEM_S {
            let motivo = format!(
                "{}..={} fora da faixa: min <= max <= {MAX_CHECAGEM_S}",
                faixa.min, faixa.max
            );
            return Err(invalid_law(path, campo, motivo));
        }
    }
    Ok(())
}

/// Grade retangular sem goleiro, formacoes que cabem nela e pesos em faixas
/// que a tatica pondera sem decidir.
fn check_tactics(path: &str, t: &RegrasTatica) -> Result<(), PackError> {
    let erro = |campo: &str, motivo: &str| Err(invalid_law(path, campo, motivo.to_owned()));
    let largura = t.grade.first().map_or(0, Vec::len);
    if largura == 0
        || largura > usize::from(u8::MAX)
        || t.grade.len() > usize::from(u8::MAX)
        || t.grade.iter().any(|linha| linha.len() != largura)
        || t.grade.iter().flatten().any(|&p| p == Position::Gol)
    {
        return erro("tatica.grade", "deve ser retangular, nao vazia e sem GOL");
    }
    let mut ids = BTreeSet::new();
    for formacao in &t.formacoes {
        let celulas: BTreeSet<_> = formacao.celulas.iter().collect();
        let dentro = celulas
            .iter()
            .all(|c| usize::from(c.row) < t.grade.len() && usize::from(c.col) < largura);
        if formacao.id.0.is_empty() || !ids.insert(&formacao.id) {
            return erro("tatica.formacoes", "ids vazios ou repetidos");
        }
        if formacao.celulas.len() != JOGADORES_DE_LINHA
            || celulas.len() != JOGADORES_DE_LINHA
            || !dentro
        {
            return erro(
                "tatica.formacoes",
                "cada formacao tem 10 celulas distintas dentro da grade",
            );
        }
    }
    if ids.is_empty() {
        return erro("tatica.formacoes", "precisa de ao menos uma formacao");
    }
    for (formacao, contra) in &t.encaixes {
        let conhecidas = std::iter::once(formacao)
            .chain(contra.keys())
            .all(|f| ids.contains(f));
        let na_faixa = contra.values().all(|v| v.unsigned_abs() <= MAX_ENCAIXE_BPS);
        if !conhecidas || !na_faixa {
            return erro(
                "tatica.encaixes",
                "so formacoes declaradas, com valores de -2000..=2000",
            );
        }
    }
    let pesos = t
        .posturas
        .values()
        .chain(t.estilos.values())
        .chain(t.funcoes.values())
        .chain([&t.subir_ao_ataque, &t.ficar_na_defesa, &t.marcador]);
    if pesos
        .flat_map(|p| [p.meio, p.ataque, p.defesa])
        .any(|v| !(5_000..=15_000).contains(&v))
    {
        return erro("tatica", "multiplicadores de setor devem ser 5000..=15000");
    }
    for (campo, valor, maximo) in [
        ("tatica.tatica_bps_por_ponto", t.tatica_bps_por_ponto, 1_000),
        ("tatica.marcacao_bps", t.marcacao_bps, 5_000),
        ("tatica.concentracao_bps", t.concentracao_bps, 5_000),
        ("tatica.capitao_bps", t.capitao_bps, 2_000),
        ("tatica.condicao_rodizio", t.condicao_rodizio.into(), 100),
    ] {
        if valor > maximo {
            return erro(campo, &format!("{valor} acima de {maximo}"));
        }
    }
    Ok(())
}

/// Tabela de notas pos-jogo: limites validos em centesimos e meias estrelas.
fn check_ratings(path: &str, r: &RatingTableDef) -> Result<(), PackError> {
    let erro = |campo: &str, motivo: &str| Err(invalid_law(path, campo, motivo.to_owned()));
    if r.passo_forca == 0 {
        return erro("notas.passo_forca", "deve ser ao menos 1");
    }
    if !(1..=99).contains(&r.forca_referencia) {
        return erro("notas.forca_referencia", "deve ser 1..=99");
    }
    if r.limiar_condicao_baixa > 100 {
        return erro("notas.limiar_condicao_baixa", "deve ser 0..=100");
    }
    if r.nota_minima < 50
        || r.nota_maxima > 1_000
        || r.nota_minima > r.nota_maxima
        || r.nota_minima % 50 != 0
        || r.nota_maxima % 50 != 0
    {
        return erro(
            "notas",
            "nota_minima e nota_maxima devem ser multiplos de 50 em 50..=1000",
        );
    }
    if !(1..=20).contains(&r.moral_nota_alta_limiar_meias)
        || !(1..=20).contains(&r.moral_nota_baixa_limiar_meias)
        || r.moral_nota_baixa_limiar_meias >= r.moral_nota_alta_limiar_meias
    {
        return erro(
            "notas",
            "limiares de moral devem ser 1..=20 com baixa < alta",
        );
    }
    // o historico tira os gols do mata-mata do extrato, que omite peso zero
    if r.gol == 0 {
        return erro("notas.gol", "nao pode ser 0");
    }
    if r.min_jogos_media_temporada == 0 {
        return erro("notas.min_jogos_media_temporada", "deve ser ao menos 1");
    }
    Ok(())
}

/// As opcoes de VAR de cada competicao sao coerentes entre si e com as Leis.
fn check_competition_var(r: &Records) -> Result<(), PackError> {
    for (id, c) in &r.competicoes {
        let path = format!("competicoes/{id}.ron");
        for (campo, ligado) in [
            ("var_padrao_ativo", c.var_padrao_ativo),
            ("impedimento_semiautomatico", c.impedimento_semiautomatico),
            ("var_revisa_escanteio", c.var_revisa_escanteio),
        ] {
            if ligado && !c.var_disponivel {
                let motivo = "so pode ser true com var_disponivel: true".to_owned();
                return Err(invalid_law(&path, campo, motivo));
            }
        }
        // a referencia ja passou por `check_references`
        let com_escanteio = r.regras.get(&c.regras).is_some_and(|conjunto| {
            let lances = &conjunto.leis.var.lances_revisaveis;
            lances.contains(&ReviewablePlay::Escanteio)
        });
        if c.var_revisa_escanteio && !com_escanteio {
            let motivo = format!(
                "exige Escanteio em leis.var.lances_revisaveis de regras/{}.ron",
                c.regras
            );
            return Err(invalid_law(&path, "var_revisa_escanteio", motivo));
        }
    }
    Ok(())
}

/// No maximo as fases que cabem nos 4 bits do `TmpRef`.
const MAX_FASES: usize = 16;

fn check_stages(r: &Records) -> Result<(), PackError> {
    for (id, c) in &r.competicoes {
        let path = format!("competicoes/{id}.ron");
        if c.fases.len() > MAX_FASES {
            return Err(PackError::InvalidCompetition {
                caminho: path,
                motivo: "no maximo 16 fases",
            });
        }
        for fase in &c.fases {
            validate_stage(&path, fase, c.participantes.len())?;
            let sede = fase.eliminatoria().and_then(|(e, _)| match &e.mando {
                HomeRule::NeutralVenue { stadium } => Some(stadium),
                _ => None,
            });
            if sede.is_some_and(|id| !r.estadios.contains_key(id)) {
                return Err(PackError::InvalidBracket {
                    caminho: path,
                    motivo: "sede neutra aponta um estadio inexistente",
                });
            }
        }
    }
    Ok(())
}

/// Recusa uma fase que o motor de competicoes nao sabe executar, antes de
/// qualquer mutacao do `World`.
pub fn validate_stage(
    caminho: &str,
    fase: &StageDef,
    participantes: usize,
) -> Result<(), PackError> {
    let recusa = |motivo| {
        let caminho = caminho.to_owned();
        match fase {
            StageDef::League(_) | StageDef::Groups(_) => {
                PackError::InvalidCompetition { caminho, motivo }
            }
            _ => PackError::InvalidBracket { caminho, motivo },
        }
    };
    fase.validate().map_err(recusa)?;
    let fixa_errada = fase
        .entrada()
        .fontes()
        .iter()
        .any(|f| matches!(f, EntrySource::Fixed(n) if usize::from(*n) != participantes));
    if fixa_errada {
        return Err(recusa("entrada Fixed difere do numero de participantes"));
    }
    let fora = fase.entrada().fontes().iter().any(|f| {
        matches!(f, EntrySource::Participants { from_pos, to_pos }
            if *from_pos == 0 || from_pos > to_pos || usize::from(*to_pos) > participantes)
    });
    if fora {
        return Err(recusa("entrada Participants fora dos participantes"));
    }
    // ano comum: o dia precisa existir em todo ano
    if fase
        .datas()
        .iter()
        .any(|d| uaifoot_core::Date::new(2001, d.mes, d.dia).is_err())
    {
        return Err(recusa("data de rodada invalida"));
    }
    Ok(())
}

fn invalid_law(path: &str, campo: &str, motivo: String) -> PackError {
    PackError::InvalidLaws {
        caminho: path.to_owned(),
        campo: campo.to_owned(),
        motivo,
    }
}

fn check_referees(r: &Records) -> Result<(), PackError> {
    for (id, a) in &r.arbitros {
        for (campo, valor) in [
            ("precisao", a.precisao),
            ("rigor_cartoes", a.rigor_cartoes),
            ("condicionamento", a.condicionamento),
        ] {
            if !(1..=99).contains(&valor) {
                return Err(PackError::InvalidReferee {
                    caminho: REFEREES_PATH.to_owned(),
                    arbitro: id.clone(),
                    campo,
                    motivo: "deve ser 1..=99",
                });
            }
        }
    }
    Ok(())
}

/// Caminho do atributo no JSON do jogador.
fn attribute_path(atributo: Attribute) -> &'static str {
    match atributo {
        Attribute::Finalizacao => "atributos.tecnicos.finalizacao",
        Attribute::Passe => "atributos.tecnicos.passe",
        Attribute::Drible => "atributos.tecnicos.drible",
        Attribute::Cruzamento => "atributos.tecnicos.cruzamento",
        Attribute::Desarme => "atributos.tecnicos.desarme",
        Attribute::Cabeceio => "atributos.tecnicos.cabeceio",
        Attribute::Velocidade => "atributos.fisicos.velocidade",
        Attribute::Resistencia => "atributos.fisicos.resistencia",
        Attribute::Forca => "atributos.fisicos.forca",
        Attribute::Posicionamento => "atributos.mentais.posicionamento",
        Attribute::Decisao => "atributos.mentais.decisao",
        Attribute::Lideranca => "atributos.mentais.lideranca",
        Attribute::Temperamento => "atributos.mentais.temperamento",
        Attribute::Reflexo => "atributos.goleiro.reflexo",
        Attribute::PosicionamentoGoleiro => "atributos.goleiro.posicionamento",
        Attribute::SaidaDoGol => "atributos.goleiro.saida_do_gol",
    }
}

fn check_player(path: &str, jogador: &Jogador, regras: &PlayerRulesDef) -> Result<(), PackError> {
    let error = |campo: String, motivo: &str| {
        Err(PackError::InvalidPlayer {
            caminho: path.to_owned(),
            jogador: jogador.id.clone(),
            campo,
            motivo: motivo.to_owned(),
        })
    };
    let estado = jogador.estado;
    let atributos =
        Attribute::ALL.map(|a| (attribute_path(a).to_owned(), jogador.atributos.get(a)));
    let outros = [
        ("potencial", Some(jogador.potencial)),
        ("estado.moral", estado.moral),
        ("estado.forma", Some(estado.forma)),
    ]
    .into_iter()
    .filter_map(|(campo, valor)| Some((campo.to_owned(), valor?)));
    for (campo, valor) in atributos.into_iter().chain(outros) {
        if !(1..=99).contains(&valor) {
            return error(campo, "deve ser 1..=99");
        }
    }
    if estado.condicao > 100 {
        return error("estado.condicao".to_owned(), "deve ser 0..=100");
    }
    let campo = || "caracteristicas".to_owned();
    if jogador.caracteristicas.len() > MAX_CARACTERISTICAS {
        return error(campo(), "no maximo 2");
    }
    let mut vistas = BTreeSet::new();
    for caracteristica in &jogador.caracteristicas {
        if !regras.caracteristicas.contains(caracteristica) {
            let motivo = format!("{:?} fora do catalogo das regras", caracteristica.0);
            return error(campo(), &motivo);
        }
        if !vistas.insert(caracteristica) {
            return error(campo(), "caracteristica repetida");
        }
    }
    if Setor::natural(&jogador.posicoes).is_none() {
        return error("posicoes".to_owned(), "falta uma posicao Natural");
    }
    Ok(())
}

fn check_references(r: &Records) -> Result<(), PackError> {
    for (id, regras) in &r.regras {
        if regras.carreira.confianca_inicial > 100 {
            let path = format!("regras/{id}.ron");
            return Err(invalid(&path, id, "confianca_inicial deve ser 0..=100"));
        }
        let rep = &regras.carreira.reputacao_inicial;
        if rep.idade_minima > rep.idade_maxima || !(6..=120).contains(&rep.soma_atributos) {
            let path = format!("regras/{id}.ron");
            return Err(invalid(
                &path,
                id,
                "reputacao_inicial: idade_minima <= idade_maxima e soma_atributos em 6..=120",
            ));
        }
    }
    for (id, selecao) in &r.selecoes {
        let path = format!("selecoes/{id}.json");
        check_colors(&path, id, pair(&selecao.cores))?;
        if let Some(g) = &selecao.geracao {
            let motivo = if !(1..=100).contains(&g.forca) {
                Some("forca fora de 1..=100")
            } else if [&g.nomes, &g.sobrenomes]
                .iter()
                .any(|l| l.is_empty() || l.iter().any(|n| n.trim().is_empty()))
            {
                Some("listas de nomes vazias ou com nome em branco")
            } else {
                None
            };
            if let Some(motivo) = motivo {
                return Err(PackError::InvalidNationDef {
                    caminho: path,
                    selecao: id.clone(),
                    motivo,
                });
            }
        }
    }
    for (id, arbitro) in &r.arbitros {
        check_ref(&r.selecoes, "selecao", REFEREES_PATH, id, &arbitro.pais)?;
    }

    // jogadores e tecnicos vivem dentro dos clubes: unicidade no pack inteiro
    let mut jogadores = BTreeSet::new();
    let mut tecnicos = BTreeSet::new();
    for (id, clube) in &r.clubes {
        let path = format!("clubes/{id}.json");
        check_ref(&r.selecoes, "selecao", &path, id, &clube.pais)?;
        check_ref(&r.estadios, "estadio", &path, id, &clube.estadio)?;
        for rival in &clube.rivais {
            check_ref(&r.clubes, "clube", &path, id, rival)?;
            if rival == id {
                return Err(invalid(&path, id, "o clube nao pode ser rival de si mesmo"));
            }
        }
        let kits = clube
            .uniformes
            .iter()
            .flat_map(|u| [&u.camisa, &u.calcao, &u.meiao]);
        check_colors(&path, id, pair(&clube.cores).into_iter().chain(kits))?;
        // frente SD: o clube so das continentais precisa de uma
        // confederacao, que diz em quais ele joga
        if clube.so_continental
            && r.selecoes.get(&clube.pais).is_some_and(|s| {
                s.geracao
                    .as_ref()
                    .map(|g| g.confederacao)
                    .or(s.confederacao)
                    .is_none()
            })
        {
            return Err(invalid(
                &path,
                id,
                "clube so continental sem confederacao no pais",
            ));
        }

        let tecnico = &clube.tecnico;
        if !(1..=20).contains(&tecnico.tatica) {
            return Err(invalid(&path, &tecnico.id, "tatica deve ser 1..=20"));
        }
        check_person(
            r,
            &mut tecnicos,
            "tecnico",
            &path,
            &tecnico.id,
            &tecnico.pais,
        )?;
        for jogador in squad(clube) {
            check_person(
                r,
                &mut jogadores,
                "jogador",
                &path,
                &jogador.id,
                &jogador.pais,
            )?;
            if schema::parse_date(&jogador.nascimento).is_none() {
                return Err(invalid(
                    &path,
                    &jogador.id,
                    "nascimento deve ser uma data AAAA-MM-DD",
                ));
            }
        }
    }

    for (id, competicao) in &r.competicoes {
        let path = format!("competicoes/{id}.ron");
        check_ref(&r.regras, "regras", &path, id, &competicao.regras)?;
        if competicao
            .valid_until
            .is_some_and(|until| until < competicao.valid_from)
        {
            return Err(invalid(&path, id, "valid_until anterior a valid_from"));
        }
        let mut seen = BTreeSet::new();
        for clube in &competicao.participantes {
            // uma selecao com `geracao` joga pelo `id` da nacao
            let selecao = r.selecoes.get(clube).is_some_and(|s| s.geracao.is_some());
            if r.clubes.contains_key(clube) && selecao {
                return Err(invalid(&path, id, "id de clube igual ao de uma selecao"));
            }
            if !selecao {
                check_ref(&r.clubes, "clube", &path, id, clube)?;
                so_de_liga(r, &path, clube)?;
            }
            unique(&mut seen, "participante", &path, clube)?;
        }
    }
    // ano comum: o dia precisa existir em todo ano
    if let Some(v) = r.calendario.virada
        && uaifoot_core::Date::new(2001, v.mes, v.dia).is_err()
    {
        return Err(invalid(CALENDAR_PATH, "calendario", "virada invalida"));
    }
    let mut seen = BTreeSet::new();
    for id in &r.calendario.ranking_cbf {
        check_ref(&r.clubes, "clube", CALENDAR_PATH, "ranking_cbf", id)?;
        so_de_liga(r, CALENDAR_PATH, id)?;
        unique(&mut seen, "clube no ranking", CALENDAR_PATH, id)?;
    }
    seen.clear();
    for id in &r.calendario.conmebol {
        check_ref(&r.clubes, "clube", CALENDAR_PATH, "conmebol", id)?;
        so_de_liga(r, CALENDAR_PATH, id)?;
        unique(&mut seen, "clube na conmebol", CALENDAR_PATH, id)?;
    }
    seen.clear();
    for id in &r.calendario.competicoes {
        check_ref(
            &r.competicoes,
            "competicao",
            CALENDAR_PATH,
            "calendario",
            id,
        )?;
        unique(&mut seen, "competicao", CALENDAR_PATH, id)?;
    }
    for path in r.assets.keys() {
        if let Some(subpath) = path.strip_prefix("assets/")
            && let Some((kind, file)) = subpath.split_once('/')
            && let Some(stem) = file.strip_suffix(".png")
            && let Some(entity_id) = asset_entity_id(kind, stem)
        {
            // a taca e da competicao; escudos e camisas, de clube ou selecao
            let (existe, tipo) = if kind == "trofeus" {
                (r.competicoes.contains_key(entity_id), "competicao")
            } else {
                (
                    r.clubes.contains_key(entity_id) || r.selecoes.contains_key(entity_id),
                    "clube ou selecao",
                )
            };
            if !existe {
                return Err(PackError::UnknownReference {
                    caminho: path.clone(),
                    registro: entity_id.to_owned(),
                    tipo,
                    id: entity_id.to_owned(),
                });
            }
        }
    }
    Ok(())
}

/// Frente SD: o clube `so_continental` entra nas continentais pela
/// classificacao dos estrangeiros, nunca como participante nem no ranking.
fn so_de_liga(r: &Records, path: &str, clube: &str) -> Result<(), PackError> {
    if r.clubes.get(clube).is_some_and(|c| c.so_continental) {
        return Err(invalid(
            path,
            clube,
            "clube so continental listado como participante",
        ));
    }
    Ok(())
}

fn squad(clube: &Clube) -> impl Iterator<Item = &Jogador> {
    clube.profissionais.iter().chain(&clube.juniores)
}

fn check_person(
    r: &Records,
    seen: &mut BTreeSet<String>,
    tipo: &'static str,
    path: &str,
    id: &str,
    pais: &str,
) -> Result<(), PackError> {
    check_id(path, id)?;
    unique(seen, tipo, path, id)?;
    check_ref(&r.selecoes, "selecao", path, id, pais)
}

fn unique(
    seen: &mut BTreeSet<String>,
    tipo: &'static str,
    path: &str,
    id: &str,
) -> Result<(), PackError> {
    if seen.insert(id.to_owned()) {
        return Ok(());
    }
    Err(PackError::DuplicateId {
        caminho: path.to_owned(),
        tipo,
        id: id.to_owned(),
    })
}

fn check_squad(clube: &Clube) -> Result<(), PackError> {
    let mut missing = Vec::new();
    let mut require = |rotulo: &str, tem: usize, minimo: usize| {
        if tem < minimo {
            missing.push(format!("{rotulo}: {tem} de {minimo}"));
        }
    };
    require(
        "profissionais",
        clube.profissionais.len(),
        MIN_PROFISSIONAIS,
    );
    for (setor, rotulo, minimo) in COTAS {
        let tem = clube
            .profissionais
            .iter()
            .filter(|j| Setor::natural(&j.posicoes) == Some(setor));
        require(rotulo, tem.count(), minimo);
    }
    require("juniores", clube.juniores.len(), MIN_JUNIORES);
    if missing.is_empty() {
        Ok(())
    } else {
        Err(PackError::InvalidSquadComposition {
            clube: clube.id.clone(),
            motivo: missing.join(", "),
        })
    }
}

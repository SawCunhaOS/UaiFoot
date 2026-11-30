//! Leitura dos registros e validacao estrutural e referencial.

use std::collections::{BTreeMap, BTreeSet};

use serde::de::DeserializeOwned;
use uaifoot_core::Slug;
use uaifoot_rules::{Attribute, Calendario, CompetitionDef, PlayerRulesDef, Position, RuleSet};

use crate::manifest::MANIFEST_PATH;
use crate::schema::{self, Clube, Cores, Estadio, Jogador, Pessoa, Selecao, Setor};
use crate::{Files, PackError};

const CALENDAR_PATH: &str = "calendario.ron";
/// Em `regras/`, mas nao e um [`RuleSet`].
const PLAYER_RULES_PATH: &str = "regras/jogadores.ron";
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
    pub arbitros: BTreeMap<String, Pessoa>,
    pub clubes: BTreeMap<String, Clube>,
}

/// Le todos os arquivos (menos o manifesto) e valida o conjunto.
pub fn validate(files: &Files) -> Result<Records, PackError> {
    let records = parse(files)?;
    check_player_rules(&records.regras_jogadores)?;
    check_references(&records)?;
    for (id, clube) in &records.clubes {
        let path = format!("clubes/{id}.json");
        for jogador in squad(clube) {
            check_player(&path, jogador, &records.regras_jogadores)?;
        }
        check_squad(clube)?;
    }
    Ok(records)
}

fn parse(files: &Files) -> Result<Records, PackError> {
    let mut r = Records::default();
    let mut calendario = None;
    let mut regras_jogadores = None;
    for (path, bytes) in files {
        if path == MANIFEST_PATH {
            continue;
        }
        if path == CALENDAR_PATH {
            calendario = Some(from_ron(path, bytes)?);
            continue;
        }
        if path == PLAYER_RULES_PATH {
            regras_jogadores = Some(from_ron(path, bytes)?);
            continue;
        }
        let unknown = || PackError::InvalidPath {
            caminho: path.clone(),
            motivo: "arquivo fora do formato do pack",
        };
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
            ("arbitros", "json") => {
                add(&mut r.arbitros, path, stem, from_json(path, bytes)?, |x| {
                    &x.id
                })
            }
            ("clubes", "json") => add(&mut r.clubes, path, stem, from_json(path, bytes)?, |x| {
                &x.id
            }),
            _ => Err(unknown()),
        }?;
    }
    r.calendario = calendario.ok_or(PackError::MissingFile {
        caminho: CALENDAR_PATH,
    })?;
    r.regras_jogadores = regras_jogadores.ok_or(PackError::MissingFile {
        caminho: PLAYER_RULES_PATH,
    })?;
    if r.regras.is_empty() {
        return Err(PackError::MissingFile {
            caminho: "regras/<id>.ron",
        });
    }
    Ok(r)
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
    }
    for (id, selecao) in &r.selecoes {
        let path = format!("selecoes/{id}.json");
        check_colors(&path, id, pair(&selecao.cores))?;
    }
    for (id, arbitro) in &r.arbitros {
        let path = format!("arbitros/{id}.json");
        check_ref(&r.selecoes, "selecao", &path, id, &arbitro.pais)?;
    }

    // jogadores e tecnicos vivem dentro dos clubes: unicidade no pack inteiro
    let mut jogadores = BTreeSet::new();
    let mut tecnicos = BTreeSet::new();
    for (id, clube) in &r.clubes {
        let path = format!("clubes/{id}.json");
        check_ref(&r.selecoes, "selecao", &path, id, &clube.pais)?;
        check_ref(&r.estadios, "estadio", &path, id, &clube.estadio)?;
        let kits = clube
            .uniformes
            .iter()
            .flat_map(|u| [&u.camisa, &u.calcao, &u.meiao]);
        check_colors(&path, id, pair(&clube.cores).into_iter().chain(kits))?;

        let tecnico = &clube.tecnico;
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
            check_ref(&r.clubes, "clube", &path, id, clube)?;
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

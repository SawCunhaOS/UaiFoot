//! Ponta a ponta do importador do Brasfoot com fixtures sinteticas: gera uma
//! base falsa em Java serialization (`.ban`, `.cfg`, `.ces`, com casos de borda
//! e arquivos corrompidos), importa pelo binario, valida o pack, aplica um patch
//! de exemplo e valida de novo.
//!
//! Rodar: `cargo test -p data-builder --test brasfoot_fixtures`.
//! As fixtures ficam em `target/tmp/brasfoot-fixtures/<teste>/base` para rodar
//! `data-builder inspect --input ...` nelas a mao. So o teste da base real do
//! usuario fica `#[ignore]`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;
use uaifoot_pack::{Files, MAX_UNPACKED_BYTES, archive, build, load_bytes};

// ---------------------------------------------------------------------------
// Escritor minimo de Java Object Serialization v5 (o inverso de `java_ser.rs`)
// ---------------------------------------------------------------------------

enum J {
    I(i32),
    Z(bool),
    S(String),
    Bools(Vec<bool>),
    Ints(Vec<i32>),
    List(Vec<Obj>),
}

struct Obj {
    class: &'static str,
    fields: Vec<(&'static str, J)>,
}

fn s(v: &str) -> J {
    J::S(v.to_owned())
}

struct Writer {
    out: Vec<u8>,
    next_handle: i32,
    classes: BTreeMap<String, i32>,
}

impl Writer {
    fn new() -> Self {
        Self {
            out: vec![0xAC, 0xED, 0x00, 0x05],
            next_handle: 0,
            classes: BTreeMap::new(),
        }
    }

    fn handle(&mut self) -> i32 {
        let h = 0x007E_0000 + self.next_handle;
        self.next_handle += 1;
        h
    }

    fn utf(&mut self, text: &str) {
        let len = u16::try_from(text.len()).unwrap_or(u16::MAX);
        self.out.extend_from_slice(&len.to_be_bytes());
        self.out.extend_from_slice(text.as_bytes());
    }

    fn string(&mut self, text: &str) {
        self.out.push(0x74);
        self.utf(text);
        self.handle();
    }

    /// Descritor novo na primeira vez, `TC_REFERENCE` nas seguintes (como o Java).
    fn class_desc(&mut self, name: &str, flags: u8, fields: &[(char, &str, Option<&str>)]) {
        if let Some(&h) = self.classes.get(name) {
            self.out.push(0x71);
            self.out.extend_from_slice(&h.to_be_bytes());
            return;
        }
        self.out.push(0x72);
        self.utf(name);
        self.out.extend_from_slice(&[0; 8]); // serialVersionUID
        let h = self.handle();
        self.classes.insert(name.to_owned(), h);
        self.out.push(flags);
        let count = u16::try_from(fields.len()).unwrap_or(u16::MAX);
        self.out.extend_from_slice(&count.to_be_bytes());
        for &(code, fname, class_name) in fields {
            self.out.push(code as u8);
            self.utf(fname);
            if let Some(cn) = class_name {
                self.string(cn);
            }
        }
        self.out.push(0x78); // fim das anotacoes
        self.out.push(0x70); // sem superclasse serializavel
    }

    fn object(&mut self, obj: &Obj) {
        // o Java ordena: primitivos antes, depois por nome
        let mut fields: Vec<&(&str, J)> = obj.fields.iter().collect();
        fields.sort_by_key(|(name, v)| (!matches!(v, J::I(_) | J::Z(_)), *name));
        let descs: Vec<(char, &str, Option<&str>)> = fields
            .iter()
            .map(|(name, v)| match v {
                J::I(_) => ('I', *name, None),
                J::Z(_) => ('Z', *name, None),
                J::S(_) => ('L', *name, Some("Ljava/lang/String;")),
                J::List(_) => ('L', *name, Some("Ljava/util/ArrayList;")),
                J::Bools(_) => ('[', *name, Some("[Z")),
                J::Ints(_) => ('[', *name, Some("[I")),
            })
            .collect();
        self.out.push(0x73);
        self.class_desc(obj.class, 0x02, &descs);
        self.handle();
        for (_, v) in fields {
            self.value(v);
        }
    }

    fn value(&mut self, v: &J) {
        match v {
            J::I(n) => self.out.extend_from_slice(&n.to_be_bytes()),
            J::Z(b) => self.out.push(u8::from(*b)),
            J::S(text) => self.string(text),
            J::Bools(items) => {
                self.array_header("[Z", items.len());
                self.out.extend(items.iter().map(|&b| u8::from(b)));
            }
            J::Ints(items) => {
                self.array_header("[I", items.len());
                for n in items {
                    self.out.extend_from_slice(&n.to_be_bytes());
                }
            }
            J::List(items) => {
                // ArrayList: campo `size` e writeObject (capacidade em bloco + itens)
                self.out.push(0x73);
                self.class_desc("java.util.ArrayList", 0x03, &[('I', "size", None)]);
                self.handle();
                let len = i32::try_from(items.len()).unwrap_or(i32::MAX);
                self.out.extend_from_slice(&len.to_be_bytes());
                self.out.extend_from_slice(&[0x77, 4]);
                self.out.extend_from_slice(&len.to_be_bytes());
                for item in items {
                    self.object(item);
                }
                self.out.push(0x78);
            }
        }
    }

    fn array_header(&mut self, class: &str, len: usize) {
        self.out.push(0x75);
        self.class_desc(class, 0x02, &[]);
        self.handle();
        let len = i32::try_from(len).unwrap_or(i32::MAX);
        self.out.extend_from_slice(&len.to_be_bytes());
    }
}

fn serialize(root: &Obj) -> Vec<u8> {
    let mut w = Writer::new();
    w.object(root);
    w.out
}

// ---------------------------------------------------------------------------
// Modelo da base sintetica
// ---------------------------------------------------------------------------

const BRA: i32 = 29;
const SMR: i32 = 170;
const MG: i32 = 11;
const SP: i32 = 25;

#[derive(Clone)]
struct P {
    nome: String,
    pais: i32,
    idade: i32,
    posicao: i32,
    status: i32,
    estrela: bool,
    hash: i32,
    tid: i32,
}

struct T {
    file: &'static str,
    nome: &'static str,
    pais: i32,
    estado: i32,
    nivel: i32,
    vid: i32,
    jogadores: Vec<P>,
    juniores: Vec<P>,
}

fn player(p: &P) -> Obj {
    Obj {
        class: "e.g",
        fields: vec![
            ("a", s(&p.nome)),
            ("aid", J::I(0)),
            ("b", J::Z(p.estrela)),
            ("c", J::I(p.pais)),
            ("d", J::I(p.idade)),
            ("e", J::I(p.posicao)),
            ("f", J::I(p.status)),
            ("g", J::I(if p.posicao == 0 { 2 } else { 11 })),
            ("h", J::I(if p.posicao == 0 { 0 } else { 12 })),
            ("hash", J::I(p.hash)),
            ("i", J::I(0)),
            ("j", J::Z(false)),
            ("sid", J::I(0)),
            ("tid", J::I(p.tid)),
        ],
    }
}

fn team(t: &T) -> Obj {
    let valid = t.jogadores.iter().filter(|p| p.posicao == 0).count() >= 1
        && t.jogadores.iter().filter(|p| p.posicao != 0).count() >= 11;
    Obj {
        class: "e.t",
        fields: vec![
            ("a", J::I(t.pais)),
            ("aid", J::I(0)),
            ("b", J::I(t.estado)),
            ("c", J::I(t.nivel)),
            ("g", J::I(20_000)),
            ("i", J::I(t.pais)),
            ("id", J::I(0)),
            ("n", J::I(2)),
            ("o", J::I(1)),
            ("sid", J::I(0)),
            ("tid", J::I(0)),
            ("valid", J::Z(valid)),
            ("vid", J::I(t.vid)),
            ("cor1", s("#003366")),
            ("cor2", s("#FFFFFF")),
            ("d", s(t.file)),
            ("e", s(t.nome)),
            ("f", s(&format!("Estadio {}", t.nome))),
            ("h", s("Tecnico Ficticio")),
            ("l", J::List(t.jogadores.iter().map(player).collect())),
            ("m", J::List(t.juniores.iter().map(player).collect())),
        ],
    }
}

/// Elenco minimo valido no Brasfoot: 1 goleiro e 11 de linha (2/4/3/2... por posicao).
/// `tid` = `base + i`; `base` 0 deixa todos sem id.
fn squad(pais: i32, base: i32) -> Vec<P> {
    let positions = [0, 1, 1, 2, 2, 2, 3, 3, 3, 3, 4, 4];
    positions
        .iter()
        .zip(1..)
        .map(|(&posicao, i)| P {
            nome: format!("Jogador {base} {i}"),
            pais,
            idade: 30,
            posicao,
            status: 1,
            estrela: false,
            hash: 5,
            tid: if base == 0 { 0 } else { base + i },
        })
        .collect()
}

fn juniors(pais: i32) -> Vec<P> {
    squad(pais, 0)
        .into_iter()
        .take(3)
        .map(|p| P { idade: 17, ..p })
        .collect()
}

fn league(pais: i32, divisao: i32, nome: &str, n_times: i32, formula: i32, n_grupos: i32) -> Obj {
    Obj {
        class: "est.ConfigLigaType",
        fields: vec![
            ("classificaPeloGeral", J::Z(false)),
            ("desempate", J::I(0)),
            ("divisao", J::I(divisao)),
            ("doisTurnos", J::Z(true)),
            ("formula", J::I(formula)),
            ("nGrupos", J::I(n_grupos)),
            ("nRebaixados", J::I(1)),
            ("nTimes", J::I(n_times)),
            ("pais", J::I(pais)),
            ("valido", J::Z(true)),
            ("versaoArquivo", J::I(1)),
            ("nome", s(nome)),
            ("nomeDivisao", s(&format!("Divisao {divisao}"))),
            ("duasVoltasMataMata", J::Bools(vec![true, false])),
        ],
    }
}

fn cfg(ligas: Vec<Obj>) -> Vec<u8> {
    serialize(&Obj {
        class: "est.ArrayLigaType",
        fields: vec![("a", J::List(ligas))],
    })
}

fn ces(id: i32) -> Vec<u8> {
    ces_formula(id, 1)
}

/// Um `.ces` de uma divisao so, com a `formula` dada.
fn ces_formula(id: i32, formula: i32) -> Vec<u8> {
    serialize(&Obj {
        class: "est.ArrayLigaEType",
        fields: vec![(
            "a",
            J::List(vec![Obj {
                class: "est.ConfigEstadualType",
                fields: vec![
                    ("desempate", J::I(0)),
                    ("divisao", J::I(1)),
                    ("formula", J::I(formula)),
                    ("id", J::I(id)),
                    ("nRebaixados", J::I(2)),
                    ("finaisIdaVolta", J::Ints(vec![1, 1])),
                ],
            }]),
        )],
    })
}

/// Escreve a base sintetica em `<dir>/base` e devolve esse caminho.
///
/// - BRA (2 divisoes de 4) e SMR (1 divisao de 2), com campos extras do `.cfg` (I1);
/// - estaduais MG e SP (`.ces` com array de inteiros);
/// - 8 clubes validos no BRA, 2 no SMR com o mesmo nivel do mais forte do BRA (I5);
/// - bordas: `vid` 184, elenco sem goleiro, `tid` repetido/zero e `hash` 0;
/// - corrompidos: assinatura errada, `.ban` truncado, raiz que nao e objeto,
///   `.cfg` lixo e `.ces` truncado.
fn write_base(dir: &Path) -> Result<PathBuf> {
    let base = dir.join("base");
    if base.exists() {
        fs::remove_dir_all(&base)?;
    }
    for sub in ["teams", "conf_ligas_nacionais", "conf_estadual"] {
        fs::create_dir_all(base.join(sub))?;
    }
    let ligas = base.join("conf_ligas_nacionais");
    fs::write(
        ligas.join("BRA.cfg"),
        cfg(vec![
            league(BRA, 1, "Brasil", 4, 0, 0),
            league(BRA, 2, "Brasil", 4, 0, 0),
        ]),
    )?;
    // formula de grupos + mata-mata: o importador ainda nao sabe representar (I1)
    fs::write(
        ligas.join("SMR.cfg"),
        cfg(vec![league(SMR, 1, "San Marino", 2, 3, 2)]),
    )?;
    fs::write(ligas.join("XXX.cfg"), b"isto nao e java")?;
    let estadual = base.join("conf_estadual");
    fs::write(estadual.join("MG.ces"), ces(MG))?;
    fs::write(estadual.join("SP.ces"), ces(SP))?;
    let sp = ces(SP);
    fs::write(estadual.join("ZZ.ces"), &sp[..sp.len() / 2])?;
    // frente BF: a taca do Mineiro; a do Brasileiro fica com o padrao
    fs::create_dir_all(base.join("trofeus"))?;
    fs::write(
        base.join("trofeus").join("tr_estadual_MG.png"),
        b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR",
    )?;

    const NOMES: [&str; 8] = [
        // frente RV: os nomes do clássico mineiro (os dois de MG) casam com a
        // tabela de clássicos curados
        "Atlético Mineiro",
        "Santos Ficticio",
        "Cruzeiro",
        "Gremio Ficticio",
        "Bahia Ficticio",
        "Ceara Ficticio",
        "Goias Ficticio",
        "Parana Ficticio",
    ];
    const FILES: [&str; 8] = [
        "bra1", "bra2", "bra3", "bra4", "bra5", "bra6", "bra7", "bra8",
    ];
    let mut teams = Vec::new();
    for (k, (file, nome)) in (1..).zip(FILES.iter().zip(NOMES)) {
        let mut jogadores = squad(BRA, k * 100);
        if k == 1 {
            // I6: mesmo jogador com `hash` 10 e com `hash` 0 (desconhecido)
            jogadores[10].hash = 10;
            jogadores[11].hash = 0;
            jogadores[1].estrela = true;
        }
        teams.push(T {
            file,
            nome,
            pais: BRA,
            estado: if k % 2 == 0 { SP } else { MG },
            nivel: 21 - k,
            vid: 185,
            jogadores,
            juniores: juniors(BRA),
        });
    }
    for (k, file) in [(1, "smr1"), (2, "smr2")] {
        let mut jogadores = squad(SMR, 9000 + k * 100);
        jogadores[1].estrela = k == 1;
        teams.push(T {
            file,
            nome: if k == 1 {
                "Tre Fiori Ficticio"
            } else {
                "Murata Ficticio"
            },
            pais: SMR,
            estado: 0,
            nivel: 20,
            vid: 185,
            jogadores,
            juniores: juniors(SMR),
        });
    }
    teams.push(T {
        file: "versao_velha",
        nome: "Versao Velha FC",
        pais: BRA,
        estado: MG,
        nivel: 5,
        vid: 184,
        jogadores: squad(BRA, 2000),
        juniores: juniors(BRA),
    });
    teams.push(T {
        file: "sem_goleiro",
        nome: "Sem Goleiro FC",
        pais: BRA,
        estado: SP,
        nivel: 4,
        vid: 185,
        jogadores: squad(BRA, 3000)
            .into_iter()
            .filter(|p| p.posicao != 0)
            .take(9)
            .collect(),
        juniores: Vec::new(),
    });
    // `tid` repetidos do bra1 e `tid` 0: caem na sequencia `j<n>`
    let mut repetidos = squad(BRA, 100);
    repetidos[0].tid = 0;
    for p in &mut repetidos {
        p.hash = 0;
    }
    teams.push(T {
        file: "tid_repetido",
        nome: "Tid Repetido FC",
        pais: BRA,
        estado: MG,
        nivel: 3,
        vid: 185,
        jogadores: repetidos,
        juniores: juniors(BRA),
    });

    let dir_teams = base.join("teams");
    for t in &teams {
        fs::write(
            dir_teams.join(format!("{}.ban", t.file)),
            serialize(&team(t)),
        )?;
    }
    let valid = serialize(&team(&teams[0]));
    fs::write(dir_teams.join("truncado.ban"), &valid[..valid.len() / 2])?;
    fs::write(dir_teams.join("assinatura.ban"), b"\xE8\xCC\x00\x05lixo")?;
    let mut raiz_string = Writer::new();
    raiz_string.string("nao sou um time");
    fs::write(dir_teams.join("raiz_string.ban"), raiz_string.out)?;
    Ok(base)
}

// ---------------------------------------------------------------------------
// Utilitarios
// ---------------------------------------------------------------------------

fn workdir(name: &str) -> Result<PathBuf> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("brasfoot-fixtures")
        .join(name);
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn data_builder(args: &[&str]) -> Result<String> {
    let out = Command::new(env!("CARGO_BIN_EXE_data-builder"))
        .args(args)
        .output()?;
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    if !out.status.success() {
        bail!(
            "data-builder {args:?} falhou:\n{stdout}\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    Ok(stdout)
}

fn path_str(p: &Path) -> Result<&str> {
    p.to_str().context("caminho nao e UTF-8")
}

/// Gera a base, importa (com `--dump-dir`) e devolve `(saida do import, .uaipack, dump)`.
fn import(name: &str) -> Result<(String, Vec<u8>, PathBuf)> {
    let dir = workdir(name)?;
    let base = write_base(&dir)?;
    let pack = dir.join("base.uaipack");
    let dump = dir.join("dump");
    if dump.exists() {
        fs::remove_dir_all(&dump)?;
    }
    let out = data_builder(&[
        "brasfoot",
        "--input",
        path_str(&base)?,
        "--output",
        path_str(&pack)?,
        "--dump-dir",
        path_str(&dump)?,
    ])?;
    Ok((out, fs::read(&pack)?, dump))
}

fn club_json(files: &Files, id: &str) -> Result<Value> {
    let raw = files
        .get(&format!("clubes/{id}.json"))
        .with_context(|| format!("clube {id} ausente"))?;
    Ok(serde_json::from_slice(raw)?)
}

fn players(club: &Value) -> Vec<&Value> {
    club["profissionais"]
        .as_array()
        .map(|v| v.iter().collect())
        .unwrap_or_default()
}

fn find_player<'a>(club: &'a Value, id: &str) -> Option<&'a Value> {
    players(club).into_iter().find(|p| p["id"] == id)
}

fn attr_sum(v: &Value) -> i64 {
    match v {
        Value::Number(n) => n.as_i64().unwrap_or(0),
        Value::Object(m) => m.values().map(attr_sum).sum(),
        Value::Array(a) => a.iter().map(attr_sum).sum(),
        _ => 0,
    }
}

// ---------------------------------------------------------------------------
// Ponta a ponta: gerar -> importar -> validar -> patch -> validar
// ---------------------------------------------------------------------------

#[test]
fn inspect_reporta_corrompidos_e_avisos() -> Result<()> {
    let dir = workdir("inspect")?;
    let base = write_base(&dir)?;
    let out = data_builder(&["inspect", "--input", path_str(&base)?])?;
    ensure!(out.contains("Paises (.cfg):      2"), "{out}");
    ensure!(out.contains("Estados (.ces):     2"), "{out}");
    ensure!(out.contains("Clubes (.ban):      13"), "{out}");
    // I3: `.ban`, `.cfg` e `.ces` com erro aparecem no relatorio
    ensure!(out.contains("Arquivos ignorados: 5"), "{out}");
    for file in [
        "assinatura.ban",
        "truncado.ban",
        "raiz_string.ban",
        "XXX.cfg",
        "ZZ.ces",
    ] {
        ensure!(
            out.contains(&format!("{file}:")),
            "{file} fora do relatorio:\n{out}"
        );
    }
    // I4: `vid` != 185 e elenco invalido geram aviso
    ensure!(out.contains("versao_velha.ban: versao 184"), "{out}");
    ensure!(
        out.contains("sem_goleiro.ban: elenco invalido: 0 goleiro(s) e 9 de linha"),
        "{out}"
    );
    ensure!(!out.contains("bra1.ban: elenco invalido"), "{out}");
    Ok(())
}

#[test]
fn importa_valida_e_aplica_patch() -> Result<()> {
    let (out, base_bytes, _) = import("e2e")?;
    // I3/I4 tambem no resumo da importacao
    ensure!(out.contains("Arquivos ignorados: 5"), "{out}");
    ensure!(out.contains("Avisos:             2"), "{out}");

    // Validar: o pack carrega e passa no validador
    let pack = load_bytes(&base_bytes)?;
    ensure!(pack.competicoes.len() == 7, "{:?}", pack.competicoes.keys());
    // a copa nacional que a base nao descreve: mata-mata com a maior potencia
    // de 2 de clubes das divisoes, renovada pelas tabelas delas; o SMR (2
    // clubes) fica sem
    let copa = &pack.competicoes["bra-copa"];
    ensure!(copa.nome == "Copa do Brasil");
    let n = copa.fases[0].clubes();
    ensure!(n >= 8 && n.is_power_of_two() && copa.participantes.len() == usize::from(n));
    ensure!(copa.renovacao.as_ref().is_some_and(|r| r.vagas() == n));
    ensure!(!pack.competicoes.contains_key("smr-copa"));
    // a supercopa: o campeao da copa contra o da liga de elite
    let sc = &pack.competicoes["bra-supercopa"];
    ensure!(sc.nome == "Supercopa do Brasil" && sc.fases[0].clubes() == 2);
    ensure!(sc.renovacao.as_ref().is_some_and(|r| r.vagas() == 2));
    // frente M2: a copa da Conmebol com as 4 vagas da liga de elite do BRA
    // (semifinal e final), antes das ligas no calendario; o SMR (2 clubes,
    // fora das siglas da Uefa) nao tem copa
    let copa = &pack.competicoes["libertadores"];
    ensure!(copa.fases.len() == 2 && copa.fases[0].clubes() == 4);
    ensure!(pack.calendario.competicoes.first().map(String::as_str) == Some("libertadores"));
    // frente BF: o Brasfoot so monta o estadual com ao menos 6 clubes no
    // estado: MG tem 6 e o nome real; SP tem 5 e fica sem
    ensure!(pack.competicoes["estadual-mg"].nome == "Campeonato Mineiro");
    ensure!(!pack.competicoes.contains_key("estadual-sp"));
    // a taca do Brasfoot ligada a competicao; sem ela, o trofeu padrao
    ensure!(pack.trofeu("estadual-mg").is_some());
    ensure!(pack.trofeu("bra-div-1").is_none());
    ensure!(out.contains("Trofeus:            1 do Brasfoot"), "{out}");
    ensure!(pack.competicoes.contains_key("bra-div-1"));
    ensure!(pack.competicoes.contains_key("bra-div-2"));
    ensure!(pack.competicoes.contains_key("smr-div-1"));
    // a licenca minima por divisao vale no pack importado: Serie A pede A e
    // Serie B pede B, e cada liga diz a sua divisao
    let licenca = &pack.regras["padrao"].carreira.licenca.minima_por_divisao;
    ensure!(
        licenca.get(&1) == Some(&2) && licenca.get(&2) == Some(&1),
        "{licenca:?}"
    );
    ensure!(pack.competicoes["bra-div-2"].divisao == Some(2));
    // regra do usuario (16/12/2026): o nacional do Brasil sai "Brasileiro",
    // nunca o nome do pais que a base traz, e o relatorio avisa a correcao
    ensure!(pack.competicoes["bra-div-1"].nome == "Brasileiro Série A");
    ensure!(pack.competicoes["bra-div-2"].nome == "Brasileiro Série B");
    // a selecao tem o nome do pais, nao o da liga que o `.cfg` traz
    let nomes: Vec<&str> = pack.selecoes.iter().map(|(_, s)| s.nome.as_str()).collect();
    ensure!(nomes.contains(&"Brasil"), "{nomes:?}");
    ensure!(
        out.contains("nome do campeonato nacional corrigido"),
        "{out}"
    );
    // I10: sem PNG na base, escudo e camisa padrao sao gerados
    ensure!(pack.escudo("bra1").is_some() && pack.camisa("bra1", 1).is_some());

    let files = archive::read(&base_bytes, MAX_UNPACKED_BYTES)?;
    let clubes = files.keys().filter(|k| k.starts_with("clubes/")).count();
    ensure!(clubes == 13, "clubes: {clubes}");

    // frente RV: o clássico curado vira `rivais` dos dois lados, e o par da
    // tabela sem clube no pack sai como aviso no resumo
    let bra1 = club_json(&files, "bra1")?;
    ensure!(
        bra1["rivais"] == serde_json::json!(["bra3"]),
        "{}",
        bra1["rivais"]
    );
    ensure!(club_json(&files, "bra3")?["rivais"] == serde_json::json!(["bra1"]));
    ensure!(out.contains("Classicos:          1 casados"), "{out}");
    ensure!(
        out.contains("Flamengo x Fluminense: \"Flamengo\" não achado"),
        "{out}"
    );

    // I7: `tid` vira id estavel; repetido ou 0 cai na sequencia
    ensure!(find_player(&bra1, "bf101").is_some(), "bf101 ausente");
    let repetido = club_json(&files, "tid-repetido")?;
    ensure!(
        players(&repetido)
            .iter()
            .filter(|p| p["id"].as_str().is_some_and(|id| id.starts_with('j')))
            .count()
            >= 12,
        "tid repetido/0 deveria virar j<seq>"
    );

    // I6: `hash` 10 eleva o potencial; `hash` 0 fica so na estimativa
    let alto = find_player(&bra1, "bf111").context("bf111")?["potencial"]
        .as_i64()
        .unwrap_or(0);
    let zero = find_player(&bra1, "bf112").context("bf112")?["potencial"]
        .as_i64()
        .unwrap_or(0);
    ensure!(
        alto >= 95 && zero < alto,
        "potencial hash10={alto} hash0={zero}"
    );

    // I4: elenco sem goleiro e completado e o pack segue valido
    let sem_gol = club_json(&files, "sem-goleiro")?;
    ensure!(players(&sem_gol).len() >= 23);

    // Deterministico: importar de novo da os mesmos bytes
    let (_, again, _) = import("e2e-bis")?;
    ensure!(again == base_bytes, "importacao nao deterministica");

    // Patch de exemplo (referencia da 17.2): troca dos goleiros bf101 <-> bf201
    let patched = apply_swap_patch(&base_bytes, ("bra1", "bf101"), ("bra2", "bf201"))?;
    let novo = load_bytes(&patched)?;
    ensure!(
        novo.manifest.pack_id != pack.manifest.pack_id,
        "pack_id igual"
    );
    let pfiles = archive::read(&patched, MAX_UNPACKED_BYTES)?;
    ensure!(find_player(&club_json(&pfiles, "bra2")?, "bf101").is_some());
    ensure!(find_player(&club_json(&pfiles, "bra1")?, "bf201").is_some());
    ensure!(find_player(&club_json(&pfiles, "bra1")?, "bf101").is_none());
    // base intacta e patch deterministico
    ensure!(load_bytes(&base_bytes)?.manifest.pack_id == pack.manifest.pack_id);
    ensure!(apply_swap_patch(&base_bytes, ("bra1", "bf101"), ("bra2", "bf201"))? == patched);
    Ok(())
}

/// Patch minimo feito a mao: desempacota, troca dois jogadores de clube e
/// reempacota pelo `build` (que valida e recalcula o `pack_id`).
fn apply_swap_patch(base: &[u8], a: (&str, &str), b: (&str, &str)) -> Result<Vec<u8>> {
    let mut files = archive::read(base, MAX_UNPACKED_BYTES)?;
    let mut club_a = club_json(&files, a.0)?;
    let mut club_b = club_json(&files, b.0)?;
    let pa = take_player(&mut club_a, a.1)?;
    let pb = take_player(&mut club_b, b.1)?;
    push_player(&mut club_a, pb)?;
    push_player(&mut club_b, pa)?;
    files.insert(format!("clubes/{}.json", a.0), serde_json::to_vec(&club_a)?);
    files.insert(format!("clubes/{}.json", b.0), serde_json::to_vec(&club_b)?);
    let (bytes, _) = build(&files)?;
    Ok(bytes)
}

fn take_player(club: &mut Value, id: &str) -> Result<Value> {
    let list = club["profissionais"]
        .as_array_mut()
        .context("sem profissionais")?;
    let at = list
        .iter()
        .position(|p| p["id"] == id)
        .with_context(|| format!("{id} nao esta no clube"))?;
    Ok(list.remove(at))
}

fn push_player(club: &mut Value, p: Value) -> Result<()> {
    club["profissionais"]
        .as_array_mut()
        .context("sem profissionais")?
        .push(p);
    Ok(())
}

// ---------------------------------------------------------------------------
// Itens do Docs/comparacao-referencias.md §4 e da story 17.2
// ---------------------------------------------------------------------------

#[test]
fn i1_cfg_completo_vira_fases_ou_aviso() -> Result<()> {
    let (out, bytes, _) = import("i1")?;
    let pack = load_bytes(&bytes)?;
    let smr = pack.competicoes.get("smr-div-1").context("smr-div-1")?;
    ensure!(
        !smr.fases.is_empty() || out.contains("formato simplificado"),
        "formula de grupos do SMR.cfg foi descartada em silencio"
    );
    Ok(())
}

#[test]
fn i2_ces_gera_estaduais() -> Result<()> {
    let (_, bytes, _) = import("i2")?;
    let pack = load_bytes(&bytes)?;
    ensure!(
        pack.competicoes.values().any(|c| c.estado.is_some()),
        "nenhuma competicao estadual a partir de MG.ces/SP.ces"
    );
    Ok(())
}

/// Nenhum clube do estado fica sem jogo (17/12/2026). O `RJ.ces` tem uma
/// divisao de 8 (formula 1) e o estado tem 17 clubes: a 1a leva 8, a sobra
/// ganha uma divisao extra, que absorve o clube que nao fecharia outra. A
/// divisao inferior vale a divisao estadual (5), nao o padrao (4).
#[test]
fn estadual_sem_clube_de_fora() -> Result<()> {
    const RJ: i32 = 19;
    let dir = workdir("estadual-sobra")?;
    let base = write_base(&dir)?;
    fs::write(base.join("conf_estadual").join("RJ.ces"), ces(RJ))?;
    mais_clubes(&base, "rj", RJ, 17)?;
    let (_, pack) = importa(&dir, &base)?;
    let d1 = pack.competicoes.get("estadual-rj").context("estadual-rj")?;
    let d2 = pack
        .competicoes
        .get("estadual-rj-2")
        .context("estadual-rj-2")?;
    ensure!(!pack.competicoes.contains_key("estadual-rj-3"));
    ensure!(d1.participantes.len() == 8, "{:?}", d1.participantes);
    ensure!(d2.participantes.len() == 9, "{:?}", d2.participantes);
    ensure!(d1.estado.as_deref() == Some("RJ") && d1.divisao.is_none());
    ensure!(d2.estado.is_none() && d2.divisao == Some(5));
    ensure!(d1.renovacao.is_some() && d2.renovacao.is_some());
    Ok(())
}

/// Decisao do usuario (17/12/2026): a sobra que nao forma outra divisao entra
/// na ultima, mesmo de grupos. Com a formula 7 (16 clubes em 4 grupos) e 18
/// clubes, a 1a divisao fica com os 18, em 3 grupos de 6; era um campeonato
/// avulso de 2, fora do acesso.
#[test]
fn sobra_entra_na_ultima_divisao_mesmo_de_grupos() -> Result<()> {
    use uaifoot_pack::rules::StageDef;
    const RJ: i32 = 19;
    let dir = workdir("estadual-avulsa")?;
    let base = write_base(&dir)?;
    fs::write(
        base.join("conf_estadual").join("RJ.ces"),
        ces_formula(RJ, 7),
    )?;
    mais_clubes(&base, "rj", RJ, 18)?;
    let (_, pack) = importa(&dir, &base)?;
    let d1 = pack.competicoes.get("estadual-rj").context("estadual-rj")?;
    ensure!(!pack.competicoes.contains_key("estadual-rj-2"));
    ensure!(d1.participantes.len() == 18, "{:?}", d1.participantes);
    let Some(StageDef::Groups(g)) = d1.fases.first() else {
        bail!("sem grupos: {:?}", d1.fases.first());
    };
    ensure!(g.grupos == 3, "{} grupos", g.grupos);
    Ok(())
}

/// Frente DP: os "Sem Contrato N" da base (o banco de livres do Brasfoot)
/// nao viram clube do pack nem entram em liga; aparecem nos ignorados.
#[test]
fn sem_contrato_fica_fora_do_pack() -> Result<()> {
    let dir = workdir("sem-contrato")?;
    let base = write_base(&dir)?;
    let ban = base.join("teams").join("semcontrato1.ban");
    let obj = team(&T {
        file: "semcontrato_16",
        nome: "Sem Contrato 16",
        pais: BRA,
        estado: 0,
        nivel: 30,
        vid: 185,
        jogadores: squad(BRA, 9000),
        juniores: juniors(BRA),
    });
    fs::write(&ban, serialize(&obj))?;
    let (out, pack) = importa(&dir, &base)?;
    ensure!(
        out.contains("semcontrato1.ban: clube \"Sem Contrato\""),
        "{out}"
    );
    ensure!(
        pack.clubes
            .iter()
            .all(|(_, c)| !c.nome.contains("Sem Contrato")),
        "Sem Contrato virou clube"
    );
    Ok(())
}

/// Frente DP: com `--countries BRA`, as vagas da Libertadores que o Brasil
/// nao enche vao aos clubes reais da Argentina, fora do recorte, e aos
/// gerados. Frente LB: a da Conmebol tem sempre 32 clubes nos grupos.
#[test]
fn recorte_completa_a_continental_com_reais_e_gerados() -> Result<()> {
    const ARG: i32 = 3;
    let dir = workdir("recorte-continental")?;
    let base = write_base(&dir)?;
    fs::write(
        base.join("conf_ligas_nacionais").join("ARG.cfg"),
        cfg(vec![league(ARG, 1, "Argentina", 4, 0, 0)]),
    )?;
    for (k, file) in (1..).zip(["arg1", "arg2", "arg3", "arg4"]) {
        let t = T {
            file,
            nome: file,
            pais: ARG,
            estado: 0,
            nivel: 15,
            vid: 185,
            jogadores: squad(ARG, 7000 + k * 100),
            juniores: juniors(ARG),
        };
        fs::write(
            base.join("teams").join(format!("{file}.ban")),
            serialize(&team(&t)),
        )?;
    }
    let saida = dir.join("bra.uaipack");
    data_builder(&[
        "brasfoot",
        "--input",
        path_str(&base)?,
        "--countries",
        "BRA",
        "--output",
        path_str(&saida)?,
    ])?;
    let pack = load_bytes(&fs::read(&saida)?)?;
    let lib = pack
        .competicoes
        .get("libertadores")
        .context("libertadores")?;
    ensure!(
        lib.fases.first().map(|f| f.entrada().vagas()) == Some(32),
        "{:?}",
        lib.fases.first()
    );
    let (arg_id, arg) = pack
        .selecoes
        .iter()
        .find(|(_, s)| s.id == "arg")
        .context("selecao arg")?;
    // frente SD: os 4 clubes reais da Argentina na base tomam 4 vagas, so
    // das continentais; a selecao gera as outras do pior caso (as 32, sem
    // nenhuma liga cedendo vaga)
    let gera = arg.geracao.as_ref().map_or(0, |g| g.clubes);
    ensure!(gera == 32 - 4, "arg gera {gera} clubes");
    let reais: Vec<_> = pack
        .clubes
        .iter()
        .filter(|(_, c)| c.pais == arg_id)
        .collect();
    ensure!(reais.len() == 4, "{} clubes reais da arg", reais.len());
    ensure!(reais.iter().all(|(_, c)| c.so_continental));
    ensure!(
        pack.clubes
            .iter()
            .filter(|(_, c)| c.so_continental)
            .all(|(_, c)| c.pais == arg_id)
    );
    Ok(())
}

/// Frente DP: dois clubes de mesmo nome (arquivos diferentes) ficam cada um
/// com o seu escudo, pelo id do clube no pack.
#[test]
fn homonimos_tem_cada_um_o_seu_escudo() -> Result<()> {
    let dir = workdir("homonimos")?;
    let base = write_base(&dir)?;
    let escudos = base.join("teams").join("escudos");
    fs::create_dir_all(&escudos)?;
    for (k, file) in (1..).zip(["homo_a", "homo_b"]) {
        let t = T {
            file,
            nome: "Homonimo FC",
            pais: BRA,
            estado: MG,
            nivel: 2,
            vid: 185,
            jogadores: squad(BRA, 5000 + k * 100),
            juniores: juniors(BRA),
        };
        fs::write(
            base.join("teams").join(format!("{file}.ban")),
            serialize(&team(&t)),
        )?;
        let mut png = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR".to_vec();
        png.push(u8::try_from(k)?);
        fs::write(escudos.join(format!("{file}.png")), png)?;
    }
    let (_, pack) = importa(&dir, &base)?;
    let (a, b) = (pack.escudo("homo-a"), pack.escudo("homo-b"));
    ensure!(a.and_then(<[u8]>::last) == Some(&1), "{a:?}");
    ensure!(b.and_then(<[u8]>::last) == Some(&2), "{b:?}");
    Ok(())
}

/// Importa `base` para `<dir>/base.uaipack` e devolve o pack lido.
fn importa(dir: &Path, base: &Path) -> Result<(String, uaifoot_pack::Pack)> {
    let pack = dir.join("base.uaipack");
    let out = data_builder(&[
        "brasfoot",
        "--input",
        path_str(base)?,
        "--output",
        path_str(&pack)?,
    ])?;
    Ok((out, load_bytes(&fs::read(&pack)?)?))
}

/// Acrescenta `n` clubes do Brasil no `estado` a base, de nivel 10 para baixo.
fn mais_clubes(base: &Path, prefixo: &str, estado: i32, n: i32) -> Result<()> {
    for k in 1..=n {
        let file = format!("{prefixo}{k}");
        let nome = format!("Clube {prefixo} {k}");
        let t = T {
            file: "",
            nome: "",
            pais: BRA,
            estado,
            nivel: 10 - k,
            vid: 185,
            jogadores: squad(BRA, estado * 1000 + k * 20),
            juniores: juniors(BRA),
        };
        let mut obj = team(&t);
        for (campo, v) in &mut obj.fields {
            match *campo {
                "d" => *v = s(&file),
                "e" => *v = s(&nome),
                _ => {}
            }
        }
        fs::write(
            base.join("teams").join(format!("{file}.ban")),
            serialize(&obj),
        )?;
    }
    Ok(())
}

/// Parte A: as regionais do Brasil saem dos estaduais do pack. Com SP e RJ
/// com estadual, o Rio-São Paulo tem 4 de cada (os mais fortes no primeiro
/// ano, os primeiros do estadual depois) e a taça do Brasfoot; a Copa do
/// Nordeste e a Copa Verde, sem estadual dos estados delas, ficam de fora.
#[test]
fn regionais_saem_dos_estaduais() -> Result<()> {
    const RJ: i32 = 19;
    let dir = workdir("regionais")?;
    let base = write_base(&dir)?;
    fs::write(base.join("conf_estadual").join("RJ.ces"), ces(RJ))?;
    fs::write(
        base.join("trofeus").join("tr_riosaopaulo.png"),
        b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR",
    )?;
    mais_clubes(&base, "rj", RJ, 6)?;
    mais_clubes(&base, "sp", SP, 2)?;
    let (_, pack) = importa(&dir, &base)?;
    let rio_sp = pack
        .competicoes
        .get("rio-sao-paulo")
        .context("rio-sao-paulo")?;
    ensure!(
        rio_sp.participantes.len() == 8,
        "{:?}",
        rio_sp.participantes
    );
    ensure!(rio_sp.exclude_continental && rio_sp.window.is_some());
    let renova = rio_sp.renovacao.as_ref().context("sem renovacao")?;
    ensure!(renova.vagas() == 8, "{renova:?}");
    for uf in ["SP", "RJ"] {
        let estadual = pack
            .competicoes
            .values()
            .find(|c| c.estado.as_deref() == Some(uf))
            .with_context(|| format!("estadual de {uf}"))?;
        let do_estado = rio_sp
            .participantes
            .iter()
            .filter(|p| estadual.participantes.contains(p))
            .count();
        ensure!(do_estado == 4, "{uf}: {do_estado}");
    }
    ensure!(pack.trofeu("rio-sao-paulo").is_some());
    ensure!(!pack.competicoes.contains_key("copa-do-nordeste"));
    ensure!(!pack.competicoes.contains_key("copa-verde"));
    // depois dos estaduais no calendario
    let pos = |id: &str| pack.calendario.competicoes.iter().position(|c| c == id);
    ensure!(pos("estadual-rj") < pos("rio-sao-paulo"));
    Ok(())
}

/// Frente FC: o Paulista e o Mineiro reais jogam contra os outros grupos (12
/// e 8 jogos por clube) e a 2a divisao com `vagasSobemPeloMataMata` decide a
/// ultima vaga de acesso num playoff, que a `renovacao` da elite recebe.
#[test]
fn paulista_mineiro_e_playoff_de_acesso() -> Result<()> {
    use uaifoot_pack::rules::{EntrySource, Pairing, StageDef};
    let dir = workdir("formatos-fc")?;
    let base = write_base(&dir)?;
    // 16 clubes em SP e 12 em MG, os da formula: desde que a sobra entra na
    // ultima divisao, os a mais refariam os grupos
    mais_clubes(&base, "sp", SP, 11)?;
    mais_clubes(&base, "mg", MG, 6)?;
    let mut elite = league(BRA, 1, "Brasil", 4, 0, 0);
    let mut segunda = league(BRA, 2, "Brasil", 8, 0, 0);
    for (campo, v) in elite.fields.iter_mut().chain(segunda.fields.iter_mut()) {
        if *campo == "nRebaixados" {
            *v = J::I(2);
        }
    }
    // as duas com os mesmos campos: o escritor reaproveita o descritor da
    // classe
    for (obj, vagas) in [(&mut elite, 0), (&mut segunda, 1)] {
        obj.fields.extend([
            ("vagasSobemPeloMataMata", J::I(vagas)),
            ("duasVoltasMataMataSobe", J::Bools(vec![true, false, false])),
        ]);
    }
    fs::write(
        base.join("conf_ligas_nacionais").join("BRA.cfg"),
        cfg(vec![elite, segunda]),
    )?;
    let (out, pack) = importa(&dir, &base)?;
    ensure!(!out.contains("acesso pelo mata-mata"), "{out}");

    for (uf, grupos, jogos) in [("SP", 4, 12), ("MG", 3, 8)] {
        let estadual = pack
            .competicoes
            .values()
            .find(|c| c.estado.as_deref() == Some(uf) && c.participantes.len() >= 12)
            .with_context(|| format!("estadual de {uf}"))?;
        let Some(StageDef::Groups(g)) = estadual.fases.first() else {
            bail!("{uf} sem fase de grupos: {:?}", estadual.fases.first());
        };
        ensure!(g.pareamento == Pairing::OtherGroups && g.grupos == grupos);
        // por clube: os jogos da fase em dobro (mandante e visitante) / clubes
        let por_clube = 2 * g.jogos() / usize::from(g.liga.clubes());
        ensure!(por_clube == jogos, "{uf}: {por_clube} jogos por clube");
    }

    let de = |fase, a, b| EntrySource::FromOutcome {
        comp_id: "bra-div-2".to_owned(),
        stage_idx: fase,
        from_rank: a,
        to_rank: b,
    };
    let segunda = pack.competicoes.get("bra-div-2").context("bra-div-2")?;
    // 8 clubes jogam 4 turnos no Brasfoot: 2 fases de liga, a tabela e a 2a
    let [.., tabela, semi, final_] = segunda.fases.as_slice() else {
        bail!("{:?}", segunda.fases);
    };
    ensure!(matches!(tabela, StageDef::League(_)), "{tabela:?}");
    ensure!(
        matches!(semi, StageDef::Playoff(e) if e.clubes() == 4 && e.entrada == de(1, 2, 5)),
        "{semi:?}"
    );
    ensure!(matches!(final_, StageDef::Final(_)), "{final_:?}");
    let elite = pack.competicoes.get("bra-div-1").context("bra-div-1")?;
    let renova = elite.renovacao.as_ref().context("sem renovacao")?;
    // sobem o 1o da tabela e o campeao do playoff (a final, fase 3)
    ensure!(
        renova.fontes().ends_with(&[de(1, 1, 1), de(3, 1, 1)]),
        "{renova:?}"
    );
    Ok(())
}

/// Parte B: as selecoes ganham a geracao (o `new_game` completa o elenco da
/// que fica sem atletas no recorte) e o pack traz as competicoes delas. Com
/// 16 paises da Uefa e os 10 da Conmebol: Copa de 8 (13 vagas encolhem) com
/// as eliminatorias no mesmo ano, Eurocopa de 16, Copa America de 8 (sem a
/// Concacaf), Finalissima e Liga das Nacoes, com as tacas e as janelas FIFA.
#[test]
fn competicoes_de_selecoes_no_pack() -> Result<()> {
    const UEFA: &str = "ALB ALE AND ARM AUT AZE BEL BIE BOS BUL CAZ CPR CRO DIN ESC ELQ";
    const CONMEBOL: &str = "ARG BOL CHI COL EQU PAR PER URU VEN";
    let dir = workdir("selecoes")?;
    let base = write_base(&dir)?;
    // um `.cfg` por pais (so para a sigla) e um atleta de cada no elenco de
    // um clube do Brasil
    let mut jogadores = squad(BRA, 7000);
    let modelo = jogadores[1].clone();
    for (k, code) in (400..).zip(UEFA.split_whitespace().chain(CONMEBOL.split_whitespace())) {
        fs::write(
            base.join("conf_ligas_nacionais")
                .join(format!("{code}.cfg")),
            cfg(vec![league(k, 1, code, 2, 0, 0)]),
        )?;
        jogadores.push(P {
            nome: format!("Estrangeiro {code}"),
            pais: k,
            tid: 7100 + k,
            ..modelo.clone()
        });
    }
    let t = T {
        file: "estrangeiros",
        nome: "Estrangeiros FC",
        pais: BRA,
        estado: MG,
        nivel: 2,
        vid: 185,
        jogadores,
        juniores: juniors(BRA),
    };
    fs::write(
        base.join("teams").join("estrangeiros.ban"),
        serialize(&team(&t)),
    )?;
    fs::write(
        base.join("trofeus").join("tr_copamundo.png"),
        b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR",
    )?;
    let (_, pack) = importa(&dir, &base)?;
    // toda selecao de confederacao conhecida gera atletas; so as 9 da
    // Conmebol fora do Brasil geram clubes, para a Libertadores de 32
    // (frente LB)
    let geracoes: Vec<_> = pack
        .selecoes
        .iter()
        .filter_map(|(_, s)| s.geracao.as_ref())
        .collect();
    ensure!(geracoes.len() == 26, "{}", geracoes.len());
    ensure!(geracoes.iter().all(|g| !g.nomes.is_empty()));
    let geram: Vec<_> = geracoes.iter().filter(|g| g.clubes > 0).collect();
    ensure!(geram.len() == 9, "{}", geram.len());
    ensure!(
        geram
            .iter()
            .all(|g| g.confederacao == uaifoot_pack::schema::Confederation::Conmebol)
    );
    let def = |id: &str| pack.competicoes.get(id).with_context(|| id.to_owned());
    ensure!(def("copa-do-mundo-2026")?.fases[0].clubes() == 8);
    ensure!(def("eliminatorias-uefa-2026")?.participantes.len() == 16);
    ensure!(def("eliminatorias-conmebol-2026")?.participantes.len() == 10);
    ensure!(def("eurocopa-2028")?.participantes.len() == 16);
    ensure!(def("copa-america-2028")?.participantes.len() == 8);
    ensure!(def("liga-das-nacoes-2026")?.participantes.len() == 16);
    ensure!(def("finalissima-2029")?.renovacao.is_some());
    // as pausas entre as edicoes nao tem fases
    ensure!(def("eurocopa-2026")?.fases.is_empty());
    ensure!(pack.trofeu("copa-do-mundo-2026").is_some());
    ensure!(!pack.calendario.fifa_windows.is_empty());
    ensure!(
        pack.calendario
            .world_cup_windows
            .iter()
            .any(|j| j.year == 2026)
    );
    // frente LB: o Brasil so enche 1 vaga, e os outros paises da Conmebol
    // (sem clubes na base) geram o resto dos 8 grupos de 4
    let lib = def("libertadores")?;
    ensure!(lib.fases.first().map(|f| f.clubes()) == Some(32));
    Ok(())
}

#[test]
fn i5_forca_do_pais_pesa() -> Result<()> {
    let (_, bytes, _) = import("i5")?;
    let files = archive::read(&bytes, MAX_UNPACKED_BYTES)?;
    // bra1 e smr1 tem o mesmo nivel (20) e o mesmo jogador estrela na posicao 1
    let bra =
        attr_sum(&find_player(&club_json(&files, "bra1")?, "bf102").context("bf102")?["atributos"]);
    let smr = attr_sum(
        &find_player(&club_json(&files, "smr1")?, "bf9102").context("bf9102")?["atributos"],
    );
    ensure!(
        bra > smr,
        "mesmo nivel em pais fraco deveria sair mais fraco: bra={bra} smr={smr}"
    );
    Ok(())
}

/// `(pack_id, sha256)` pelo `data-builder hash`.
fn hash(pack: &Path) -> Result<(String, String)> {
    let out = data_builder(&["hash", path_str(pack)?])?;
    let campo = |nome: &str| {
        out.lines()
            .find_map(|l| l.strip_prefix(nome))
            .map(|v| v.trim().to_owned())
            .with_context(|| format!("{nome} ausente:\n{out}"))
    };
    Ok((campo("pack_id:")?, campo("sha256:")?))
}

/// Pasta de patch: `patch.ron` sobre `base` e os `arquivos/`.
fn write_patch(dir: &Path, base: &Path, extra: &str, arquivos: &[(&str, Vec<u8>)]) -> Result<()> {
    if dir.exists() {
        fs::remove_dir_all(dir)?;
    }
    fs::create_dir_all(dir)?;
    let (pack_id, sha) = hash(base)?;
    fs::write(
        dir.join("patch.ron"),
        format!("(base_pack_id: {pack_id:?}, base_sha256: {sha:?}, {extra})"),
    )?;
    for (rel, bytes) in arquivos {
        let full = dir.join("arquivos").join(rel);
        fs::create_dir_all(full.parent().context("sem pasta")?)?;
        fs::write(full, bytes)?;
    }
    Ok(())
}

#[test]
fn patch_pelo_data_builder() -> Result<()> {
    let (_, base_bytes, _) = import("patch-cli")?;
    let dir = workdir("patch-cli")?;
    let base = dir.join("base.uaipack");
    let files = archive::read(&base_bytes, MAX_UNPACKED_BYTES)?;

    // fonte parcial do bra1: muda o nome e traz o goleiro bf201 do bra2
    let bf201 = find_player(&club_json(&files, "bra2")?, "bf201")
        .context("bf201")?
        .clone();
    let parcial = serde_json::json!({"nome": "Atletico Patch", "profissionais": [bf201]});
    let p1 = dir.join("p1");
    write_patch(
        &p1,
        &base,
        r#"transferencias: [(jogador: "bf101", para: "bra2"), (jogador: "nao-existe", para: "bra1")]"#,
        &[("clubes/bra1.json", serde_json::to_vec(&parcial)?)],
    )?;
    let out1 = dir.join("p1.uaipack");
    data_builder(&[
        "patch",
        "--base",
        path_str(&base)?,
        "--patch",
        path_str(&p1)?,
        "--output",
        path_str(&out1)?,
    ])?;
    let novo = fs::read(&out1)?;
    let pnovo = load_bytes(&novo)?;
    ensure!(pnovo.manifest.pack_id != load_bytes(&base_bytes)?.manifest.pack_id);
    ensure!(fs::read(&base)? == base_bytes, "a base mudou");
    let pf = archive::read(&novo, MAX_UNPACKED_BYTES)?;
    let bra1 = club_json(&pf, "bra1")?;
    let bra2 = club_json(&pf, "bra2")?;
    ensure!(bra1["nome"] == "Atletico Patch");
    ensure!(find_player(&bra1, "bf201").is_some() && find_player(&bra1, "bf101").is_none());
    ensure!(find_player(&bra2, "bf101").is_some() && find_player(&bra2, "bf201").is_none());
    // fonte parcial: o resto do elenco do bra1 fica
    ensure!(find_player(&bra1, "bf102").is_some());

    // report.json: hashes, contagens, excluidos, padroes e origem
    let report: Value = serde_json::from_slice(&fs::read(dir.join("report.json"))?)?;
    let r = &report[0];
    ensure!(r["resultado"]["pack_id"] == pnovo.manifest.pack_id.as_str());
    ensure!(
        r["resultado"]["sha256"]
            .as_str()
            .is_some_and(|s| s.len() == 64)
    );
    ensure!(r["contagens"]["transferencias"] == 1, "{r}");
    ensure!(
        r["excluidos"].as_array().is_some_and(|e| e.len() == 1),
        "{r}"
    );
    ensure!(r["padroes"].to_string().contains("fonte parcial"), "{r}");
    ensure!(r["origem"].as_array().is_some_and(|o| o.len() >= 3), "{r}");

    // base diferente da declarada e recusada
    let recusa = data_builder(&[
        "patch",
        "--base",
        path_str(&out1)?,
        "--patch",
        path_str(&p1)?,
        "--output",
        path_str(&dir.join("x.uaipack"))?,
    ]);
    ensure!(
        recusa
            .as_ref()
            .is_err_and(|e| e.to_string().contains("base recusada")),
        "{recusa:?}"
    );

    // deterministico e em cadeia: p1 + p2 de uma vez = um a um
    let p2 = dir.join("p2");
    write_patch(&p2, &out1, r#"nome: Some("brasfoot-v2")"#, &[])?;
    let out2 = dir.join("p2.uaipack");
    data_builder(&[
        "patch",
        "--base",
        path_str(&out1)?,
        "--patch",
        path_str(&p2)?,
        "--output",
        path_str(&out2)?,
    ])?;
    let chain = dir.join("cadeia.uaipack");
    data_builder(&[
        "patch",
        "--base",
        path_str(&base)?,
        "--patch",
        path_str(&p1)?,
        "--patch",
        path_str(&p2)?,
        "--output",
        path_str(&chain)?,
    ])?;
    ensure!(
        fs::read(&chain)? == fs::read(&out2)?,
        "cadeia difere de um a um"
    );
    ensure!(load_bytes(&fs::read(&chain)?)?.manifest.name == "brasfoot-v2");
    // o patch nunca grava saves
    ensure!(
        data_builder(&[
            "patch",
            "--base",
            path_str(&base)?,
            "--patch",
            path_str(&p1)?,
            "--output",
            path_str(&dir.join("jogo.uaifoot"))?,
        ])
        .is_err()
    );
    Ok(())
}

/// Saida que deixa o clube abaixo das cotas (achado da base real, frente S7):
/// sem `completar_cotas` o patch e recusado com a dica; com ele, o elenco ganha
/// atletas gerados e o `report.json` conta quantos. O junior tambem e transferido.
#[test]
fn patch_completa_cotas_e_transfere_junior() -> Result<()> {
    let (_, base_bytes, _) = import("patch-cotas")?;
    let dir = workdir("patch-cotas")?;
    let base = dir.join("base.uaipack");
    let files = archive::read(&base_bytes, MAX_UNPACKED_BYTES)?;
    let junior = club_json(&files, "bra1")?["juniores"][0]["id"]
        .as_str()
        .context("bra1 sem juniores")?
        .to_owned();
    let transf = format!(
        r#"transferencias: [(jogador: "bf101", para: "bra2"), (jogador: "{junior}", para: "bra2")]"#
    );
    let rodar = |p: &Path, out: &Path| -> Result<String> {
        data_builder(&[
            "patch",
            "--base",
            path_str(&base)?,
            "--patch",
            path_str(p)?,
            "--output",
            path_str(out)?,
        ])
    };

    let sem = dir.join("sem");
    write_patch(&sem, &base, &transf, &[])?;
    let recusa = rodar(&sem, &dir.join("sem.uaipack"));
    ensure!(
        recusa
            .as_ref()
            .is_err_and(|e| e.to_string().contains("completar_cotas")),
        "{recusa:?}"
    );

    let com = dir.join("com");
    write_patch(
        &com,
        &base,
        &format!("{transf}, completar_cotas: true"),
        &[],
    )?;
    let out = dir.join("com.uaipack");
    rodar(&com, &out)?;
    let pf = archive::read(&fs::read(&out)?, MAX_UNPACKED_BYTES)?;
    let bra2 = club_json(&pf, "bra2")?;
    ensure!(find_player(&bra2, "bf101").is_some());
    ensure!(find_player(&bra2, &junior).is_some(), "junior nao chegou");
    let report: Value = serde_json::from_slice(&fs::read(dir.join("report.json"))?)?;
    let r = &report[0];
    ensure!(r["contagens"]["transferencias"] == 2, "{r}");
    ensure!(
        r["contagens"]["jogadores_gerados"]
            .as_u64()
            .is_some_and(|n| n > 0),
        "{r}"
    );
    ensure!(r["padroes"].to_string().contains("clubes/bra1.json"), "{r}");

    // fonte completa: quem nao veio sai do pack, e o relatorio diz quem
    let mut bra2 = club_json(&files, "bra2")?;
    let lista = bra2["profissionais"]
        .as_array_mut()
        .context("bra2 sem elenco")?;
    let saiu = lista.pop().context("bra2 vazio")?["id"].clone();
    let fonte = serde_json::json!({"profissionais": lista});
    let completa = dir.join("completa");
    write_patch(
        &completa,
        &base,
        r#"elencos_completos: ["bra2"], completar_cotas: true"#,
        &[("clubes/bra2.json", serde_json::to_vec(&fonte)?)],
    )?;
    rodar(&completa, &dir.join("completa.uaipack"))?;
    let report: Value = serde_json::from_slice(&fs::read(dir.join("report.json"))?)?;
    let r = &report[0];
    ensure!(r["contagens"]["jogadores_removidos"] == 1, "{r}");
    ensure!(
        r["padroes"]
            .to_string()
            .contains(saiu.as_str().context("id")?),
        "{r}"
    );
    Ok(())
}

#[test]
fn csv_ida_e_volta() -> Result<()> {
    let (_, base_bytes, _) = import("csv")?;
    let dir = workdir("csv")?;
    let pack = dir.join("base.uaipack");
    let csv = dir.join("csv");
    if csv.exists() {
        fs::remove_dir_all(&csv)?;
    }
    data_builder(&["export-csv", path_str(&pack)?, path_str(&csv)?])?;
    // sem edicao: o mesmo conteudo de volta
    let igual = dir.join("igual.uaipack");
    data_builder(&["import-csv", path_str(&csv)?, path_str(&igual)?])?;
    ensure!(
        load_bytes(&fs::read(&igual)?)?.manifest.pack_id
            == load_bytes(&base_bytes)?.manifest.pack_id,
        "ida e volta sem edicao mudou o pack"
    );
    // edicao na planilha: renomeia um jogador e transfere outro
    let jogadores = fs::read_to_string(csv.join("jogadores.csv"))?;
    fs::write(
        csv.join("jogadores.csv"),
        jogadores.replace("Jogador 100 2,", "Renomeado na Planilha,"),
    )?;
    fs::write(
        csv.join("transferencias.csv"),
        "jogador,para\nbf101,bra2\nbf201,bra1\n",
    )?;
    let editado = dir.join("csv.uaipack");
    data_builder(&["import-csv", path_str(&csv)?, path_str(&editado)?])?;
    let files = archive::read(&fs::read(&editado)?, MAX_UNPACKED_BYTES)?;
    let bra1 = club_json(&files, "bra1")?;
    ensure!(find_player(&bra1, "bf102").context("bf102")?["nome"] == "Renomeado na Planilha");
    ensure!(find_player(&bra1, "bf101").is_none());
    ensure!(find_player(&club_json(&files, "bra2")?, "bf101").is_some());

    // elenco abaixo das cotas: recusado, ou completado com --completar-cotas
    let jogadores = fs::read_to_string(csv.join("jogadores.csv"))?;
    let mut cortados = 0;
    let menos: String = jogadores
        .lines()
        .filter(|l| {
            let corta = l.starts_with("bra1,profissional,") && cortados < 5;
            cortados += usize::from(corta);
            !corta
        })
        .map(|l| format!("{l}\n"))
        .collect();
    ensure!(cortados == 5, "bra1 sem 5 profissionais na planilha");
    fs::write(csv.join("jogadores.csv"), menos)?;
    fs::write(csv.join("transferencias.csv"), "jogador,para\n")?;
    let curto = dir.join("curto.uaipack");
    ensure!(
        data_builder(&["import-csv", path_str(&csv)?, path_str(&curto)?]).is_err(),
        "elenco abaixo das cotas passou sem --completar-cotas"
    );
    let saida = data_builder(&[
        "import-csv",
        path_str(&csv)?,
        path_str(&curto)?,
        "--completar-cotas",
    ])?;
    ensure!(saida.contains("gerados para as cotas: 5"), "{saida}");
    let files = archive::read(&fs::read(&curto)?, MAX_UNPACKED_BYTES)?;
    let bra1 = club_json(&files, "bra1")?;
    ensure!(find_player(&bra1, "bra1-cota1").is_some(), "gerado ausente");
    Ok(())
}

/// Base real do usuario: `UAIFOOT_BRASFOOT_DIR=~/Downloads/Brasfoot/AP cargo
/// test -p data-builder --test brasfoot_fixtures -- --ignored base_real`.
/// `UAIFOOT_BRASFOOT_PAISES=""` importa todos os países. `UAIFOOT_PACK_OUT`
/// grava o pack fora do `target/` (ex.:
/// `~/Downloads/Brasfoot/uaipacks/brasfoot-bra.uaipack`). Frente RV: com o
/// Brasil, os classicos casados e os de fora saem no resumo; quase todos os
/// do Brasil tem de casar.
#[test]
#[ignore = "precisa de uma instalacao do Brasfoot em UAIFOOT_BRASFOOT_DIR"]
#[expect(clippy::print_stderr)]
fn base_real_do_usuario() -> Result<()> {
    let input = std::env::var("UAIFOOT_BRASFOOT_DIR").context("defina UAIFOOT_BRASFOOT_DIR")?;
    let paises = std::env::var("UAIFOOT_BRASFOOT_PAISES").unwrap_or_else(|_| "BRA".to_owned());
    let out = match std::env::var("UAIFOOT_PACK_OUT") {
        Ok(p) => PathBuf::from(p),
        Err(_) => workdir("real")?.join("real.uaipack"),
    };
    data_builder(&["inspect", "--input", &input])?;
    let resumo = data_builder(&[
        "brasfoot",
        "--input",
        &input,
        "--output",
        path_str(&out)?,
        "--countries",
        &paises,
        "--no-assets",
    ])?;
    load_bytes(&fs::read(&out)?)?;
    let classicos: Vec<&str> = resumo
        .lines()
        .skip_while(|l| !l.contains("Classicos:"))
        .take_while(|l| !l.contains("Arquivos ignorados"))
        .collect();
    eprintln!("{}", classicos.join("\n"));
    let fora_do_brasil = classicos.iter().filter(|l| l.contains("(BRA/")).count();
    ensure!(fora_do_brasil <= 4, "{}", classicos.join("\n"));
    Ok(())
}

/// Decisao do usuario (17/12/2026): entre divisoes do estadual sobem os 4
/// primeiros da de baixo e caem os 4 ultimos da de cima, no lugar dos 2 do
/// `.ces`. RJ com 17 clubes: 8 na 1a (formula 1) e 9 na 2a.
#[test]
fn estadual_troca_quatro_entre_divisoes() -> Result<()> {
    use uaifoot_pack::rules::{EntrySource, StageDef, ZoneKind};
    const RJ: i32 = 19;
    let dir = workdir("estadual-troca-4")?;
    let base = write_base(&dir)?;
    fs::write(base.join("conf_estadual").join("RJ.ces"), ces(RJ))?;
    mais_clubes(&base, "rj", RJ, 17)?;
    let (_, pack) = importa(&dir, &base)?;
    // vagas de `renovacao` que vem de `origem`
    let de = |r: &EntrySource, origem: &str| -> u16 {
        r.fontes()
            .iter()
            .filter(|f| matches!(f, EntrySource::FromOutcome { comp_id, .. } if comp_id == origem))
            .map(EntrySource::vagas)
            .sum()
    };
    let d1 = &pack.competicoes["estadual-rj"];
    let d2 = &pack.competicoes["estadual-rj-2"];
    let r1 = d1.renovacao.as_ref().context("d1 sem renovacao")?;
    let r2 = d2.renovacao.as_ref().context("d2 sem renovacao")?;
    // quem fica, quem sobe e quem cai: as contas fecham nas duas divisoes
    ensure!(
        (de(r1, "estadual-rj"), de(r1, "estadual-rj-2")) == (4, 4),
        "{r1:?}"
    );
    ensure!(
        (de(r2, "estadual-rj"), de(r2, "estadual-rj-2")) == (4, 5),
        "{r2:?}"
    );
    ensure!(r1.vagas() == 8 && r2.vagas() == 9);
    // as finais decidem quem sobe: o campeao (1o da ultima fase) vem primeiro
    let finais = u8::try_from(d2.fases.len() - 1)?;
    ensure!(
        finais > 0,
        "a 2a divisao deveria ter finais: {:?}",
        d2.fases
    );
    ensure!(
        r1.fontes().iter().any(|f| matches!(f,
            EntrySource::FromOutcome { comp_id, stage_idx, from_rank: 1, .. }
                if comp_id == "estadual-rj-2" && *stage_idx == finais)),
        "{r1:?}"
    );
    // a faixa de rebaixamento da 1a acompanha a troca; a 2a nao tem
    let faixa = |d: &uaifoot_pack::rules::CompetitionDef| match d.fases.first() {
        Some(StageDef::League(l)) => l
            .zonas
            .iter()
            .find(|z| z.kind == ZoneKind::Relegation)
            .map(|z| (z.from_pos, z.to_pos)),
        _ => None,
    };
    ensure!(faixa(d1) == Some((5, 8)), "{:?}", faixa(d1));
    ensure!(faixa(d2).is_none(), "{:?}", faixa(d2));
    // a virada que aplica a `renovacao` e conferida em
    // `crates/engine/tests/acesso_estadual.rs`
    Ok(())
}

//! Exports the data the C# engine needs (`friendly.json`) and the golden
//! matches, played by the Rust engine, that the C# port is checked against.
//! Deterministic: every random choice comes from the engine's own `SeedTree`.
//!
//! Usage: `cargo run --release` from this folder.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use uaifoot_core::rules::{
    Attribute, Familiarity, FormationId, Funcao, PlayStyle, Position, Posture, RuleSet,
};
use uaifoot_core::{
    Atuacao, ChaCha8Rng, ClubId, ComandoAoVivo, DiaAberto, Escalacao, GameEventKind, Instrucao,
    JogoAoVivo, LimiteTrocas, MatchId, MatchInput, MatchPause, MatchPhase, MatchResult, MatchState,
    PlayCall, Player, PlayerId, Prelecao, Rng, Sampling, SeedTree, SystemTag, TiebreakMode,
    TipoPartida, Usuario, World, autoescalar, compute_match_ratings_for_result, escalar,
    escalar_arbitro, forca_efetiva_posicao, simular,
};
use uaifoot_engine::{FixedSaveOptions, GameSession, ModoJogo, PackFiles, build_pack, new_game};

type Res<T> = Result<T, Box<dyn Error>>;

const SEED: u64 = 42;
const RULESET: &str = "padrao";

fn main() -> Res<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let session = session(&root.join("../../../data/sample"))?;
    let world = session.sim_state().world.clone();
    let assets = root.join("../../Assets/UaiFoot");
    let data = friendly(&world)?;
    write(&assets.join("Resources/Data/friendly.json"), &data)?;
    let golden = assets.join("Tests/EditMode/Golden");
    write(&golden.join("rng.json"), &rng_vectors()?)?;
    write(&golden.join("matches.json"), &matches(&session, &world)?)?;
    write(&golden.join("user.json"), &user_matches(&world)?)?;
    Ok(())
}

fn write(path: &PathBuf, value: &Value) -> Res<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let text = match value {
        // one golden per line: readable diffs without the size of a pretty print
        Value::Array(items) => {
            let lines: Vec<String> = items.iter().map(Value::to_string).collect();
            format!("[\n{}\n]\n", lines.join(",\n"))
        }
        other => format!("{other}\n"),
    };
    fs::write(path, &text)?;
    println!("{}: {} bytes", path.display(), text.len());
    Ok(())
}

fn session(pack: &Path) -> Res<GameSession> {
    let mut files = PackFiles::new();
    read_dir(pack, "", &mut files)?;
    let (bytes, _) = build_pack(&files)?;
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: SEED,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    Ok(new_game(&bytes, SEED, options)?)
}

fn read_dir(dir: &Path, prefix: &str, files: &mut PackFiles) -> Res<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let relative = format!("{prefix}{name}");
        if entry.file_type()?.is_dir() {
            read_dir(&entry.path(), &format!("{relative}/"), files)?;
        } else {
            files.insert(relative, fs::read(entry.path())?);
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// friendly.json
// ---------------------------------------------------------------------------

fn name(world: &World, id: uaifoot_core::NameId) -> Res<String> {
    Ok(world.nomes.get(id)?.to_owned())
}

/// As `uaifoot_engine::views::squad::posicao_principal` (not public there).
fn main_position(world: &World, p: &Player) -> Position {
    p.posicoes
        .iter()
        .find(|&(_, &f)| f == Familiarity::Natural)
        .map(|(&pos, _)| pos)
        .or_else(|| {
            Position::ALL
                .into_iter()
                .max_by_key(|&pos| forca_efetiva_posicao(p, pos, &world.regras_jogadores))
        })
        .unwrap_or(Position::Mc)
}

/// As `uaifoot_engine::views::squad::numeros_exibidos` (not public there).
fn shirt_numbers(world: &World, club: ClubId) -> Res<BTreeMap<PlayerId, u8>> {
    let c = world.clubes.get(club)?;
    let mut numbers = c.numeracao.clone();
    let mut without: Vec<(bool, Position, PlayerId)> = Vec::new();
    for (junior, ids) in [(false, &c.profissionais), (true, &c.juniores)] {
        for &id in ids {
            if !numbers.contains_key(&id) {
                without.push((junior, main_position(world, world.jogadores.get(id)?), id));
            }
        }
    }
    without.sort();
    let mut free: Vec<u8> = (1..=99u8)
        .filter(|n| !numbers.values().any(|v| v == n))
        .collect();
    free.reverse();
    for (_, _, id) in without {
        let Some(n) = free.pop() else { break };
        numbers.insert(id, n);
    }
    Ok(numbers)
}

fn pos(p: Position) -> usize {
    p as usize
}

fn lineup(l: &uaifoot_core::Lineup) -> Value {
    let e = l.tatica.as_ref();
    let starters: Vec<Value> = l
        .titulares
        .iter()
        .map(|&(position, id)| {
            let slot = e.and_then(|e| e.starters.iter().find(|s| s.jogador == id));
            let cell = slot.and_then(|s| s.celula);
            let instructions: Vec<i64> = slot.map_or_else(Vec::new, |s| {
                s.instrucoes
                    .iter()
                    .map(|&i| match i {
                        Instrucao::SubirAoAtaque => -1,
                        Instrucao::FicarNaDefesa => -2,
                        Instrucao::Marcar(target) => i64::from(target.0),
                    })
                    .collect()
            });
            json!([
                id.0,
                pos(position),
                cell.map_or(-1, |c| i64::from(c.col)),
                cell.map_or(-1, |c| i64::from(c.row)),
                slot.map_or(0, |s| s.funcao as usize),
                instructions
            ])
        })
        .collect();
    let mut out = json!({
        "c": l.clube.0,
        "s": starters,
        "b": l.reservas.iter().map(|r| r.0).collect::<Vec<_>>(),
    });
    if let Some(e) = e {
        out["f"] = json!(e.formation.0);
        out["p"] = json!(e.posture as usize);
        out["st"] = json!(e.styles.iter().map(|&s| s as usize).collect::<Vec<_>>());
        out["cap"] = json!(e.captain.0);
        out["pen"] = json!(e.takers.penaltis.iter().map(|p| p.0).collect::<Vec<_>>());
        out["fk"] = json!(e.takers.falta.map_or(-1, |p| i64::from(p.0)));
        out["ck"] = json!(e.takers.escanteio.map_or(-1, |p| i64::from(p.0)));
    }
    out
}

fn player(world: &World, id: PlayerId, shirt: u8) -> Res<Value> {
    let p = world.jogadores.get(id)?;
    let mut traits = 0;
    for t in &p.caracteristicas {
        match t.0.as_str() {
            "CobradorDeFalta" => traits |= 1,
            "PegadorDePenalti" => traits |= 2,
            _ => {}
        }
    }
    Ok(json!([
        id.0,
        name(world, p.nome)?,
        shirt,
        p.estado.moral,
        p.estado.condicao,
        uaifoot_core::sequencia_ativa(world, id),
        Attribute::ALL
            .iter()
            .map(|&a| p.atributos.get(a))
            .collect::<Vec<_>>(),
        p.posicoes
            .iter()
            .flat_map(|(&position, &f)| [pos(position), f as usize])
            .collect::<Vec<_>>(),
        traits
    ]))
}

/// The national teams are not part of a club friendly.
fn clubs(world: &World) -> Vec<ClubId> {
    world
        .clubes
        .iter()
        .filter(|(_, c)| c.selecao.is_none())
        .map(|(id, _)| id)
        .collect()
}

fn friendly(world: &World) -> Res<Value> {
    let rules = world.conjunto(RULESET)?;
    let mut club_values = Vec::new();
    let mut players = Vec::new();
    let mut coaches = BTreeSet::new();
    for id in clubs(world) {
        let c = world.clubes.get(id)?;
        let line = escalar(world, id, rules)?;
        let numbers = shirt_numbers(world, id)?;
        let mut squad = c.profissionais.clone();
        for &(_, p) in &line.titulares {
            if !squad.contains(&p) {
                squad.push(p);
            }
        }
        for &p in &line.reservas {
            if !squad.contains(&p) {
                squad.push(p);
            }
        }
        squad.sort();
        for p in squad {
            players.push(player(world, p, numbers.get(&p).copied().unwrap_or(0))?);
        }
        coaches.insert(c.tecnico);
        club_values.push(json!({
            "id": id.0,
            "slug": c.origem.as_ref().map_or("", |s| s.as_str()),
            "name": name(world, c.nome)?,
            "state": c.estado.clone().unwrap_or_default(),
            "coach": c.tecnico.0,
            "stadium": name(world, world.estadios.get(c.estadio)?.nome)?,
            "colors": [c.cores.primaria, c.cores.secundaria],
            "kits": c.uniformes.iter().take(3)
                .map(|u| json!([u.camisa, u.calcao, u.meiao]))
                .collect::<Vec<_>>(),
            "cohesion": uaifoot_core::gestao::entrosamento::valor(world, id),
            "lineup": lineup(&line),
        }));
    }
    let coach_values = coaches
        .into_iter()
        .map(|id| {
            let c = world.tecnicos.get(id)?;
            Ok(json!([id.0, name(world, c.nome)?, c.tatica]))
        })
        .collect::<Res<Vec<_>>>()?;
    let referees: Vec<Value> = world
        .arbitros
        .iter()
        .map(|(id, r)| json!([id.0, r.precisao, r.rigor_cartoes, r.condicionamento]))
        .collect();
    let difficulty = world.dificuldade();
    Ok(json!({
        "version": 1,
        "date": world.data.days(),
        "nextMatchId": world.ids.match_,
        "chaos": world.opcoes.caos,
        "fatigueBps": difficulty.fadiga_bps,
        "injuryBps": difficulty.lesao_bps,
        "laws": serde_json::to_value(&rules.leis)?,
        "tactics": serde_json::to_value(&rules.tatica)?,
        "ratings": serde_json::to_value(&rules.notas)?,
        "playerRules": serde_json::to_value(&world.regras_jogadores)?,
        "referees": referees,
        "coaches": coach_values,
        "clubs": club_values,
        "players": players,
    }))
}

// ---------------------------------------------------------------------------
// RNG vectors
// ---------------------------------------------------------------------------

fn rng_vectors() -> Res<Value> {
    let paths: [(u64, u16, u32, i32, u32, Option<u16>); 6] = [
        (0, 3, 3, 0, 0, None),
        (42, 3, 5, 20_819, 7, Some(0)),
        (42, 3, 5, 20_819, 7, Some(345)),
        (u64::MAX, 3, 15, -1, u32::MAX, Some(u16::MAX)),
        (0x9E37_79B9_7F4A_7C15, 2, 1, 1, 1, None),
        (12_345_678_901_234_567_890, 12, 16, 20_900, 400, Some(12)),
    ];
    let tags = [
        (2, SystemTag::CicloDiario),
        (3, SystemTag::Partida),
        (12, SystemTag::Peneira),
    ];
    let mut out = Vec::new();
    for (seed, tag, purpose, days, id, minute) in paths {
        let system = tags
            .iter()
            .find(|t| t.0 == tag)
            .ok_or("unknown tag")?
            .1;
        let date = date(days)?;
        let stream = || SeedTree::stream(seed, system, purpose, date, id, minute);
        let mut r: ChaCha8Rng = stream();
        let words: Vec<u32> = (0..200).map(|_| r.next_u32()).collect();
        // an odd offset makes a u64 straddle the 64-word buffer
        let mut r = stream();
        r.next_u32();
        let longs: Vec<String> = (0..70).map(|_| r.next_u64().to_string()).collect();
        let mut r = stream();
        let mut below = Vec::new();
        for n in [1, 2, 3, 6, 7, 10_000, 3_000_000_000, u32::MAX] {
            for _ in 0..8 {
                below.push(json!([n, r.below(n)?]));
            }
        }
        let mut ranges = Vec::new();
        for (min, max) in [(-500, 500), (0, 0), (3, 14), (i32::MIN, i32::MAX)] {
            for _ in 0..6 {
                ranges.push(json!([min, max, r.range_inclusive(min, max)?]));
            }
        }
        let chances: Vec<Value> = [0u16, 1, 800, 5_000, 9_999, 10_000]
            .iter()
            .map(|&bps| Ok(json!([bps, r.chance_bps(bps)?])))
            .collect::<Res<Vec<_>>>()?;
        out.push(json!({
            "seed": seed.to_string(),
            "tag": tag,
            "purpose": purpose,
            "days": days,
            "id": id,
            "minute": minute.map_or(-1, i64::from),
            "words": words,
            "longs": longs,
            "below": below,
            "ranges": ranges,
            "chances": chances,
        }));
    }
    Ok(Value::Array(out))
}

/// `Date` has no constructor from days; serde is transparent over the `i32`.
fn date(days: i32) -> Res<uaifoot_core::Date> {
    Ok(serde_json::from_value(json!(days))?)
}

// ---------------------------------------------------------------------------
// Golden matches
// ---------------------------------------------------------------------------

/// Deterministic choices of the exporter itself.
struct Dice(ChaCha8Rng);

impl Dice {
    fn new(world: &World, stream: u32) -> Self {
        Self(SeedTree::stream(
            SEED,
            SystemTag::Sorteio,
            900,
            world.data,
            stream,
            None,
        ))
    }

    fn below(&mut self, n: usize) -> usize {
        self.0.below(n.max(1) as u32).unwrap_or(0) as usize
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }

    fn seed(&mut self) -> u64 {
        match self.below(6) {
            0 => u64::MAX - self.below(1_000) as u64,
            1 => self.below(100) as u64,
            _ => self.0.next_u64(),
        }
    }
}

/// What a golden changes in the world before playing.
#[derive(Default, Clone)]
struct Overrides {
    /// `(player, morale, condition, injured, on a streak)`.
    players: Vec<(PlayerId, u8, u8, u16, bool)>,
    referee: Option<(u8, u8, u8)>,
    min_on_pitch: Option<u8>,
    /// `(semi-automatic offside, reviews corners)`; `Some` turns VAR on.
    var: Option<(bool, bool)>,
}

struct Case {
    kind: &'static str,
    input: MatchInput,
    seed: u64,
    changes: Overrides,
}

/// The world and the input as the golden plays them.
fn apply(world: &World, case: &Case) -> Res<(World, MatchInput)> {
    let mut w = world.clone();
    let mut input = case.input.clone();
    for &(id, morale, condition, injured, streak) in &case.changes.players {
        let date = w.data;
        let p = w.jogadores.get_mut(id)?;
        p.estado.moral = morale;
        p.estado.condicao = condition;
        p.estado.lesao = injured;
        p.estado.lesao_desde = None;
        p.estado.atuou_no_dia = streak.then_some(date);
    }
    if let (Some((precision, strictness, fitness)), Some(id)) =
        (case.changes.referee, input.arbitro)
    {
        let r = w.arbitros.get_mut(id)?;
        r.precisao = precision;
        r.rigor_cartoes = strictness;
        r.condicionamento = fitness;
    }
    if let Some(min) = case.changes.min_on_pitch {
        let mut rules: RuleSet = w.conjunto(RULESET)?.clone();
        rules.leis.min_jogadores_em_campo = min;
        w.regras.insert(RULESET.to_owned(), rules);
    }
    if let Some((semi, corners)) = case.changes.var {
        let id = w
            .competicoes
            .iter()
            .map(|(id, _)| id)
            .next()
            .ok_or("no competition")?;
        let def = &mut w.competicoes.get_mut(id)?.def;
        def.var_disponivel = true;
        def.var_padrao_ativo = true;
        def.impedimento_semiautomatico = semi;
        def.var_revisa_escanteio = corners;
        input.competicao = Some(id);
    }
    Ok((w, input))
}

fn input_value(case: &Case) -> Value {
    let i = &case.input;
    let mut v = json!({
        "match": i.partida.0,
        "kind": i.tipo as usize,
        "home": lineup(&i.mandante),
        "away": lineup(&i.visitante),
        "chaos": i.caos,
        "limit": i.limite_trocas as usize,
        "referee": i.arbitro.map_or(-1, |r| i64::from(r.0)),
        "tiebreak": i.tiebreak as usize,
        "neutral": i.campo_neutro,
    });
    if let Some((h, a)) = i.prior_aggregate {
        v["aggregate"] = json!([h, a]);
    }
    let c = &case.changes;
    if !c.players.is_empty() {
        v["players"] = json!(
            c.players
                .iter()
                .map(|&(id, m, cond, lesao, streak)| json!([
                    id.0,
                    m,
                    cond,
                    lesao,
                    u8::from(streak)
                ]))
                .collect::<Vec<_>>()
        );
    }
    if let Some((p, s, f)) = c.referee {
        v["refereeStats"] = json!([p, s, f]);
    }
    if let Some(min) = c.min_on_pitch {
        v["minOnPitch"] = json!(min);
    }
    if let Some((semi, corners)) = c.var {
        v["var"] = json!([semi, corners]);
    }
    v
}

fn call(c: PlayCall) -> (i64, i64) {
    match c {
        PlayCall::Gol => (0, -1),
        PlayCall::Impedimento => (1, -1),
        PlayCall::SemImpedimento => (2, -1),
        PlayCall::BolaFora => (3, -1),
        PlayCall::FaltaNoAtaque => (4, -1),
        PlayCall::Penalti => (5, -1),
        PlayCall::SemPenalti => (6, -1),
        PlayCall::Escanteio => (7, -1),
        PlayCall::TiroDeMeta => (8, -1),
        PlayCall::SemCartao => (9, -1),
        PlayCall::Amarelo(p) => (10, i64::from(p.0)),
        PlayCall::Vermelho(p) => (11, i64::from(p.0)),
    }
}

/// `[kind, minute, stoppage, club, player, other, detail, ...]`; `kind` is the
/// ordinal of the C# `MatchEventKind`, minute `-1` when Rust stores none.
fn event(e: GameEventKind) -> Res<Value> {
    use GameEventKind as E;
    let lance = |k: u8, l: uaifoot_core::Lance, other: i64, detail: i64| {
        json!([k, l.minuto, l.acrescimo, l.clube.0, l.jogador.0, other, detail])
    };
    Ok(match e {
        E::GolMarcado(l) => lance(0, l, -1, 0),
        E::AssistenciaFeita(l) => lance(1, l, -1, 0),
        E::ChuteDado(l) => lance(2, l, -1, 0),
        E::DesarmeFeito(l) => lance(3, l, -1, 0),
        E::EscanteioConquistado(l) => lance(4, l, -1, 0),
        E::FaltaCometida(l) => lance(5, l, -1, 0),
        E::DefesaDificilFeita(l) => lance(6, l, -1, 0),
        E::GolContraMarcado(l) => lance(7, l, -1, 0),
        E::PenaltiMarcado(l) => lance(8, l, -1, 0),
        E::ImpedimentoMarcado(l) => lance(9, l, -1, 0),
        E::CartaoAmarelo(l) => lance(10, l, -1, 0),
        E::CartaoVermelho(l) => lance(11, l, -1, 0),
        E::VantagemConcedida(l) => lance(12, l, -1, 0),
        E::AtendimentoMedico(l) => lance(13, l, -1, 0),
        E::JogadorLesionado(l) => lance(14, l, -1, 0),
        E::SeguiuNoSacrificio(l) => lance(15, l, -1, 0),
        E::SubstituicaoFeita { lance: l, entrou } => lance(16, l, i64::from(entrou.0), 0),
        E::ContagemEstourada(l) => lance(17, l, -1, 0),
        E::LateralRevertido(l) => lance(18, l, -1, 0),
        E::CartaoComissao(c) => json!([
            19,
            c.minuto,
            c.acrescimo,
            c.clube.0,
            -1,
            -1,
            u8::from(c.vermelho)
        ]),
        E::AuxiliarNoComando { clube, .. } => json!([20, -1, -1, clube.0, -1, -1, 0]),
        E::VitoriaPorWo { vencedor, .. } => json!([21, -1, -1, vencedor.0, -1, -1, 0]),
        E::DecisaoRevisada {
            lance: l,
            tipo,
            modo,
            segundos,
            campo,
            decisao,
        } => {
            let (field, field_player) = call(campo);
            let (decided, decided_player) = call(decisao);
            json!([
                22,
                l.minuto,
                l.acrescimo,
                l.clube.0,
                l.jogador.0,
                decided_player,
                decided,
                tipo as usize,
                modo as usize,
                segundos,
                field,
                field_player
            ])
        }
        E::ExtraTimeStarted { .. } => json!([23, -1, -1, -1, -1, -1, 0]),
        E::PenaltyShootoutKick {
            cobranca, placar, ..
        } => json!([
            24,
            -1,
            -1,
            cobranca.club.0,
            cobranca.taker.0,
            cobranca.keeper.0,
            cobranca.outcome as usize,
            cobranca.order,
            placar[0],
            placar[1]
        ]),
        E::PenaltyShootoutEnded {
            vencedor, placar, ..
        } => json!([25, -1, -1, vencedor.0, -1, -1, 0, placar[0], placar[1]]),
        E::PrelecaoOuvida { lance: l, reacao } => lance(26, l, -1, reacao as i64),
        other => return Err(format!("event outside a match: {other:?}").into()),
    })
}

fn result_value(r: MatchResult) -> Value {
    let [h, a] = r.penaltis.map_or([-1, -1], |p| p.map(i16::from));
    json!([
        r.gols_mandante,
        r.gols_visitante,
        r.acrescimos[0],
        r.acrescimos[1],
        h,
        a,
        r.vencedor_desempate.map_or(-1, |c| i64::from(c.0))
    ])
}

fn performance(a: &Atuacao) -> Value {
    json!([
        a.jogador.0,
        a.clube.0,
        u8::from(a.titular),
        pos(a.posicao),
        a.forca,
        a.minutos,
        a.gols,
        a.assistencias,
        a.penaltis_sofridos,
        a.finalizacoes_no_alvo,
        a.desarmes,
        a.cortes,
        a.passes_chave,
        a.cruzamentos,
        a.faltas_sofridas,
        a.defesas_goleiro,
        a.gols_sofridos,
        a.penaltis_perdidos,
        a.faltas_cometidas,
        a.amarelos,
        u8::from(a.vermelho),
        a.gols_contra,
        a.lesao_dias
    ])
}

fn outcome_value(
    world: &World,
    input: &MatchInput,
    result: MatchResult,
    events: &[GameEventKind],
    performances: &[Atuacao],
) -> Res<Value> {
    let table = &world.conjunto(&input.regras)?.notas;
    let ratings = compute_match_ratings_for_result(
        world,
        input.mandante.clube,
        input.visitante.clube,
        result,
        performances,
        table,
    )?;
    Ok(json!({
        "result": result_value(result),
        "events": events.iter().map(|&e| event(e)).collect::<Res<Vec<_>>>()?,
        "perf": performances.iter().map(performance).collect::<Vec<_>>(),
        "ratings": ratings.iter()
            .map(|r| json!([r.player_id.0, r.half_stars.unwrap_or(0), u8::from(r.is_man_of_the_match)]))
            .collect::<Vec<_>>(),
    }))
}

/// Clubs ordered by the strength of their default eleven: sampling across the
/// order takes clubs of every division.
fn by_strength(world: &World) -> Res<Vec<ClubId>> {
    let rules = world.conjunto(RULESET)?;
    let mut out = Vec::new();
    for id in clubs(world) {
        let line = escalar(world, id, rules)?;
        let mut sum = 0u32;
        for &(position, p) in &line.titulares {
            sum += u32::from(forca_efetiva_posicao(
                world.jogadores.get(p)?,
                position,
                &world.regras_jogadores,
            ));
        }
        out.push((sum / line.titulares.len().max(1) as u32, id));
    }
    out.sort();
    Ok(out.into_iter().map(|(_, id)| id).collect())
}

/// Home and away spread over the strength order; every third pair is close.
fn pair(dice: &mut Dice, order: &[ClubId], i: usize) -> (ClubId, ClubId) {
    let home = (i * 37 + dice.below(9)) % order.len();
    let away = if i % 3 == 0 {
        (home + 1 + dice.below(12)) % order.len()
    } else {
        (home + 1 + dice.below(order.len() - 1)) % order.len()
    };
    (order[home], order[away])
}

/// As `GameSession::simulate_match` builds a friendly, with any seed.
fn friendly_input(world: &World, home: ClubId, away: ClubId, seed: u64) -> Res<MatchInput> {
    let rules = world.conjunto(RULESET)?;
    let id = MatchId(world.ids.match_);
    Ok(MatchInput {
        partida: id,
        data: world.data,
        tipo: TipoPartida::Amistoso,
        mandante: escalar(world, home, rules)?,
        visitante: escalar(world, away, rules)?,
        caos: world.opcoes.caos,
        regras: RULESET.to_owned(),
        limite_trocas: LimiteTrocas::Oficial,
        arbitro: escalar_arbitro(world, seed, None, world.data, id).ok(),
        competicao: None,
        tiebreak: TiebreakMode::None,
        prior_aggregate: None,
        campo_neutro: false,
    })
}

/// A random tactic for `club`, written on its record so the engine itself
/// builds the lineup.
fn tactic(world: &World, dice: &mut Dice, club: ClubId, targets: &[PlayerId]) -> Res<uaifoot_core::Lineup> {
    let rules = world.conjunto(RULESET)?;
    let formations: Vec<FormationId> = rules.tatica.formacoes.iter().map(|f| f.id.clone()).collect();
    let formation = formations[dice.below(formations.len())].clone();
    let (mut e, _): (Escalacao, _) =
        autoescalar(world, club, rules, Some(&formation))?.ok_or("no lineup")?;
    const POSTURES: [Posture; 5] = [
        Posture::Retranca,
        Posture::Defensiva,
        Posture::Equilibrada,
        Posture::Ofensiva,
        Posture::TudoAoAtaque,
    ];
    e.posture = dice.pick(&POSTURES);
    for group in [
        &[PlayStyle::MarcacaoAlta, PlayStyle::MarcacaoMedia, PlayStyle::MarcacaoBaixa][..],
        &[PlayStyle::ToqueCurto, PlayStyle::BolaLonga],
        &[PlayStyle::ContraAtaque],
        &[PlayStyle::AtacarPeloMeio, PlayStyle::AtacarPelasLaterais],
    ] {
        if dice.below(2) == 0 {
            e.styles.push(dice.pick(group));
        }
    }
    let ids: Vec<PlayerId> = e.starters.iter().map(|s| s.jogador).collect();
    for slot in &mut e.starters {
        if slot.celula.is_none() {
            continue;
        }
        slot.funcao = dice.pick(&[
            Funcao::Padrao,
            Funcao::Marcador,
            Funcao::Armador,
            Funcao::Finalizador,
        ]);
        match dice.below(6) {
            0 => slot.instrucoes.push(Instrucao::SubirAoAtaque),
            1 => slot.instrucoes.push(Instrucao::FicarNaDefesa),
            _ => {}
        }
        if !targets.is_empty() && dice.below(4) == 0 {
            slot.instrucoes.push(Instrucao::Marcar(dice.pick(targets)));
        }
    }
    e.captain = dice.pick(&ids);
    for _ in 0..dice.below(4) {
        let id = dice.pick(&ids);
        if !e.takers.penaltis.contains(&id) {
            e.takers.penaltis.push(id);
        }
    }
    e.takers.falta = (dice.below(2) == 0).then(|| dice.pick(&ids));
    e.takers.escanteio = (dice.below(2) == 0).then(|| dice.pick(&ids));
    let mut w = world.clone();
    w.clubes.get_mut(club)?.escalacao = Some(e);
    Ok(escalar(&w, club, rules)?)
}

fn starters(l: &uaifoot_core::Lineup) -> Vec<PlayerId> {
    l.titulares.iter().map(|t| t.1).collect()
}

fn with_tactics(world: &World, dice: &mut Dice, input: &mut MatchInput) -> Res<()> {
    let (home, away) = (input.mandante.clube, input.visitante.clube);
    let away_ids = starters(&input.visitante);
    input.mandante = tactic(world, dice, home, &away_ids)?;
    let home_ids = starters(&input.mandante);
    input.visitante = tactic(world, dice, away, &home_ids)?;
    Ok(())
}

/// Tired, unhappy and overworked squads: injuries and substitutions.
fn worn_out(world: &World, dice: &mut Dice, input: &MatchInput) -> Res<Vec<(PlayerId, u8, u8, u16, bool)>> {
    let mut out = Vec::new();
    let fixed = dice.below(3) == 0;
    for l in [&input.mandante, &input.visitante] {
        for &id in l.titulares.iter().map(|t| &t.1).chain(&l.reservas) {
            let p = world.jogadores.get(id)?;
            let condition = if fixed { dice.below(30) } else { dice.below(101) } as u8;
            let morale = (1 + dice.below(99)) as u8;
            out.push((id, morale, condition, p.estado.lesao, dice.below(2) == 0));
        }
    }
    Ok(out)
}

/// Six or so starters and everyone else in the squad injured.
fn short_handed(
    world: &World,
    input: &mut MatchInput,
    side: usize,
    keep: usize,
) -> Res<Vec<(PlayerId, u8, u8, u16, bool)>> {
    let l = if side == 0 {
        &mut input.mandante
    } else {
        &mut input.visitante
    };
    l.titulares.truncate(keep);
    // short of starters only when nobody else is fit: no bench either
    l.reservas.clear();
    let kept: BTreeSet<PlayerId> = starters(l).into_iter().collect();
    if let Some(e) = l.tatica.as_mut() {
        e.starters.retain(|s| kept.contains(&s.jogador));
    }
    let mut out = Vec::new();
    for &id in &world.clubes.get(l.clube)?.profissionais {
        if !kept.contains(&id) {
            let p = world.jogadores.get(id)?;
            out.push((id, p.estado.moral, p.estado.condicao, 30, false));
        }
    }
    Ok(out)
}

/// Bench without a goalkeeper and without much else.
fn thin_bench(world: &World, dice: &mut Dice, l: &mut uaifoot_core::Lineup) -> Res<()> {
    let keep = dice.below(5);
    let mut bench = Vec::new();
    for &id in &l.reservas {
        let goalkeeper = main_position(world, world.jogadores.get(id)?) == Position::Gol;
        if !goalkeeper && bench.len() < keep {
            bench.push(id);
        }
    }
    l.reservas = bench;
    Ok(())
}

fn matches(session: &GameSession, world: &World) -> Res<Value> {
    let order = by_strength(world)?;
    let mut dice = Dice::new(world, 1);
    let mut cases = Vec::new();
    const PLAN: [(&str, usize); 11] = [
        ("facade", 50),
        ("no-referee", 20),
        ("extra-time", 40),
        ("penalties", 20),
        ("chaos", 20),
        ("tactics", 50),
        ("var", 45),
        ("worn-out", 45),
        ("walkover-start", 9),
        ("walkover-midgame", 16),
        ("neutral-cup", 10),
    ];
    let mut i = 0;
    for (kind, count) in PLAN {
        for n in 0..count {
            i += 1;
            let (home, away) = pair(&mut dice, &order, i);
            let seed = dice.seed();
            let mut input = friendly_input(world, home, away, seed)?;
            let mut changes = Overrides::default();
            match kind {
                "facade" => {
                    if n % 4 == 0 {
                        input.tiebreak = TiebreakMode::ExtraTimeThenPenalties;
                    }
                }
                "no-referee" => input.arbitro = None,
                "extra-time" => {
                    input.tiebreak = TiebreakMode::ExtraTimeThenPenalties;
                    // a level tie more often: the aggregate cancels a goal
                    if n % 3 == 1 {
                        input.prior_aggregate = Some((0, 1));
                    } else if n % 3 == 2 {
                        input.prior_aggregate = Some((1, 0));
                    }
                    if n % 2 == 0 {
                        with_tactics(world, &mut dice, &mut input)?;
                        changes.players = worn_out(world, &mut dice, &input)?;
                    }
                }
                "penalties" => {
                    input.tiebreak = TiebreakMode::PenaltiesOnly;
                    if n % 2 == 0 {
                        with_tactics(world, &mut dice, &mut input)?;
                    }
                    if n % 5 == 0 {
                        input.prior_aggregate = Some((2, 2));
                    }
                }
                "chaos" => input.caos = [0, 25, 50, 51, 75, 100, 200][n % 7],
                "tactics" => {
                    with_tactics(world, &mut dice, &mut input)?;
                    if n % 2 == 0 {
                        changes.referee = Some((30, dice.below(101) as u8, 40));
                    }
                }
                "var" => {
                    changes.var = Some((n % 2 == 0, n % 4 < 2));
                    changes.referee = Some((dice.below(60) as u8 + 1, dice.below(101) as u8, dice.below(99) as u8 + 1));
                    if n % 3 == 0 {
                        changes.players = worn_out(world, &mut dice, &input)?;
                    }
                    if n % 5 == 0 {
                        input.tiebreak = TiebreakMode::ExtraTimeThenPenalties;
                    }
                }
                "worn-out" => {
                    with_tactics(world, &mut dice, &mut input)?;
                    changes.players = worn_out(world, &mut dice, &input)?;
                    changes.referee = Some((40, 100, 1));
                    if n % 2 == 0 {
                        thin_bench(world, &mut dice, &mut input.mandante)?;
                        thin_bench(world, &mut dice, &mut input.visitante)?;
                    }
                    input.limite_trocas = [
                        LimiteTrocas::Oficial,
                        LimiteTrocas::AmistosoSelecao,
                        LimiteTrocas::AmistosoSelecaoComAcordo,
                    ][n % 3];
                }
                "walkover-start" => {
                    let side = n % 2;
                    changes.players = short_handed(world, &mut input, side, 3 + n % 4)?;
                    if n % 3 == 0 {
                        input.tiebreak = TiebreakMode::PenaltiesOnly;
                    }
                }
                "walkover-midgame" => {
                    changes.min_on_pitch = Some(11);
                    changes.referee = Some((20, 100, 1));
                    changes.players = worn_out(world, &mut dice, &input)?;
                    thin_bench(world, &mut dice, &mut input.mandante)?;
                    thin_bench(world, &mut dice, &mut input.visitante)?;
                    if n % 2 == 0 {
                        input.tiebreak = TiebreakMode::ExtraTimeThenPenalties;
                    }
                }
                _ => {
                    input.campo_neutro = true;
                    input.tipo = [TipoPartida::Copa, TipoPartida::Classico, TipoPartida::Liga][n % 3];
                }
            }
            cases.push(Case {
                kind,
                input,
                seed,
                changes,
            });
        }
    }
    let mut out = Vec::new();
    for (id, case) in cases.iter().enumerate() {
        let (w, input) = apply(world, case)?;
        let (result, events, performances) =
            simular(&w, &input, case.seed).map_err(|e| format!("golden {id} {}: {e}", case.kind))?;
        let mut v = outcome_value(&w, &input, result, &events, &performances)?;
        v["id"] = json!(id);
        v["kind"] = json!(case.kind);
        v["seed"] = json!(case.seed.to_string());
        v["input"] = input_value(case);
        out.push(v);
    }
    // the real session code, with its own seed: what the C# facade must equal
    let slugs: Vec<(ClubId, String)> = clubs(world)
        .into_iter()
        .filter_map(|id| {
            let c = world.clubes.get(id).ok()?;
            Some((id, c.origem.as_ref()?.as_str().to_owned()))
        })
        .collect();
    for n in 0..12 {
        let (home, away) = pair(&mut dice, &order, i + n);
        let slug = |c: ClubId| {
            slugs
                .iter()
                .find(|s| s.0 == c)
                .map(|s| s.1.as_str())
                .ok_or("no slug")
        };
        let tiebreak = if n % 2 == 0 {
            TiebreakMode::ExtraTimeThenPenalties
        } else {
            TiebreakMode::None
        };
        let report = session.simulate_match(slug(home)?, slug(away)?, RULESET, tiebreak)?;
        let events: Vec<GameEventKind> = report.eventos.iter().map(|e| e.kind).collect();
        out.push(json!({
            "id": out.len(),
            "kind": "session",
            "seed": SEED.to_string(),
            "home": home.0,
            "away": away.0,
            "knockout": n % 2 == 0,
            "result": result_value(report.resultado),
            "events": events.iter().map(|&e| event(e)).collect::<Res<Vec<_>>>()?,
            "ratings": report.notas.iter()
                .map(|r| json!([r.player_id.0, r.half_stars.unwrap_or(0), u8::from(r.is_man_of_the_match)]))
                .collect::<Vec<_>>(),
        }));
    }
    Ok(Value::Array(out))
}

// ---------------------------------------------------------------------------
// User side: the live mode
// ---------------------------------------------------------------------------

const TALKS: [Prelecao; 3] = [
    Prelecao::Elogiar,
    Prelecao::CobrarIntensidade,
    Prelecao::PedirCalma,
];

/// A command for the user's side at this step: sometimes a legal one,
/// sometimes one the engine must refuse.
fn command(dice: &mut Dice, state: &MatchState, side: usize) -> Option<ComandoAoVivo> {
    let time = &state.times[side];
    let half_time = state.fase == MatchPhase::Intervalo;
    let busy = dice.below(if half_time { 2 } else { 9 });
    if busy != 0 {
        return None;
    }
    Some(match dice.below(if half_time { 6 } else { 4 }) {
        0 | 1 => {
            let out = time.jogadores.get(dice.below(time.jogadores.len()))?.id;
            let out = if dice.below(12) == 0 {
                time.banco.first()?.id
            } else {
                out
            };
            let enter = time.banco.get(dice.below(time.banco.len()))?.id;
            ComandoAoVivo::Substituir {
                sai: out,
                entra: enter,
            }
        }
        2 => {
            const POSTURES: [Posture; 5] = [
                Posture::Retranca,
                Posture::Defensiva,
                Posture::Equilibrada,
                Posture::Ofensiva,
                Posture::TudoAoAtaque,
            ];
            ComandoAoVivo::Postura(dice.pick(&POSTURES))
        }
        3 if !half_time && dice.below(3) == 0 => ComandoAoVivo::Prelecao(dice.pick(&TALKS)),
        3 => return None,
        _ => ComandoAoVivo::Prelecao(dice.pick(&TALKS)),
    })
}

fn command_value(step: u16, c: &ComandoAoVivo, ok: bool) -> Res<Value> {
    Ok(match *c {
        ComandoAoVivo::Substituir { sai, entra } => json!([step, 0, sai.0, entra.0, ok]),
        ComandoAoVivo::Postura(p) => json!([step, 1, p as usize, -1, ok]),
        ComandoAoVivo::Prelecao(p) => json!([step, 2, p as usize, -1, ok]),
        _ => return Err("command without a facade".into()),
    })
}

fn user_matches(world: &World) -> Res<Value> {
    let order = by_strength(world)?;
    let mut dice = Dice::new(world, 2);
    let mut out = Vec::new();
    for n in 0..80 {
        let (home, away) = pair(&mut dice, &order, n * 7 + 3);
        let seed = dice.seed();
        let side = n % 2;
        let mut input = friendly_input(world, home, away, seed)?;
        // the live mode reads the ruleset from a fixture; one whose home is
        // another club leaves the match itself a plain friendly
        input.partida = world
            .partidas
            .iter()
            .find(|(_, f)| f.mandante != home && f.regras == RULESET)
            .map(|(id, _)| id)
            .ok_or("no fixture")?;
        input.arbitro = escalar_arbitro(world, seed, None, world.data, input.partida).ok();
        let mut changes = Overrides::default();
        if n % 3 == 0 {
            with_tactics(world, &mut dice, &mut input)?;
        }
        if n % 4 == 1 {
            changes.players = worn_out(world, &mut dice, &input)?;
            changes.referee = Some((40, 100, 1));
        }
        if n % 5 == 0 {
            input.tiebreak = TiebreakMode::ExtraTimeThenPenalties;
            input.prior_aggregate = (n % 10 == 0).then_some((0, 1));
        }
        let case = Case {
            kind: "user",
            input,
            seed,
            changes,
        };
        let (w, input) = apply(world, &case)?;
        let mut state = MatchState::new(&w, &input, seed)?;
        state.usuario = Some(Usuario {
            lado: side,
            ..Usuario::default()
        });
        let mut day = DiaAberto {
            partida: input.partida,
            inscritos: [input.mandante.clone(), input.visitante.clone()],
            jogos: vec![JogoAoVivo {
                partida: input.partida,
                estado: Some(state),
                eventos: Vec::new(),
            }],
            eventos_do_dia: Vec::new(),
            passos: 0,
            camisas: [1, 1],
        };
        let mut commands = Vec::new();
        while !day.encerrado() {
            if day.passos > 0 {
                let state = day.do_usuario().ok_or("user match lost")?;
                let c = command(&mut dice, state, side);
                if let Some(c) = c {
                    match day.intervir(&w, seed, &c) {
                        Ok(next) => {
                            day = next;
                            commands.push(command_value(day.passos, &c, true)?);
                        }
                        Err(_) => commands.push(command_value(day.passos, &c, false)?),
                    }
                }
            }
            let (next, _, pause) = day.passo(&w, seed);
            day = next;
            // an injury or a penalty of the user stops before the minute: the
            // next step plays it with the default answer
            if matches!(
                pause,
                Some(MatchPause::Lesao { .. } | MatchPause::Penalti { .. })
            ) {
                day = day.passo(&w, seed).0;
            }
        }
        let game = &day.jogos[0];
        let state = game.estado.as_ref().ok_or("user match lost")?;
        let performances: Vec<Atuacao> = state.atuacoes.values().copied().collect();
        let mut v = outcome_value(&w, &input, state.resultado(), &game.eventos, &performances)?;
        v["id"] = json!(n);
        v["kind"] = json!("user");
        v["seed"] = json!(seed.to_string());
        v["side"] = json!(side);
        v["input"] = input_value(&case);
        v["commands"] = Value::Array(commands);
        out.push(v);
    }
    Ok(Value::Array(out))
}

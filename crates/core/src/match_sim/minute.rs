//! Um minuto de jogo: posse pelo meio-campo, chance por ataque x defesa e
//! conclusao por finalizacao x goleiro.

use uaifoot_rules::Position;

use super::state::{peso_ataque, peso_defesa, peso_meio};
use super::{CONCLUSAO, EmCampo, LANCE, MatchPhase, MatchState, POSSE, Team, stream};
use crate::{ChaCha8Rng, CoreError, GameEventKind, Lance, PlayerId, Sampling};

const MINUTOS_POR_TEMPO: u8 = 45;

// Pesos do motor, em pontos-base; a calibragem fina e da Story 2.10.
/// Chance de gol no minuto com ataque e defesa iguais.
const CHANCE_BASE: u32 = 2_600;
/// Sem chance de gol, o minuto pode ter um destes lances.
const DESARME: u32 = 1_500;
const FALTA: u32 = 2_500;
const IMPEDIMENTO: u32 = 400;
/// Falta que e dentro da area.
const FALTA_NA_AREA: u16 = 150;
/// Conversao de penalti com batedor e goleiro iguais.
const PENALTI_BASE: u32 = 7_600;
/// Penalti perdido que foi defesa do goleiro (o resto vai para fora).
const PENALTI_DEFENDIDO: u16 = 7_000;
/// Chance de gol que um defensor manda contra.
const GOL_CONTRA: u16 = 150;
const COM_ASSISTENCIA: u16 = 7_000;
/// Chute que desvia num defensor: metade vira escanteio, o resto fica melhor.
const DESVIO: u16 = 800;
const BONUS_DESVIO: u32 = 13_000;
const NO_ALVO: u16 = 5_500;
const TRAVE: u16 = 600;
/// Gol de chute no alvo com finalizador e goleiro iguais.
const CONVERSAO_BASE: u32 = 2_300;
const DEFESA_DIFICIL: u16 = 4_000;
const ESCANTEIO_DA_DEFESA: u16 = 4_000;
const ESCANTEIO_DA_TRAVE: u16 = 5_000;
const ESCANTEIO_PARA_FORA: u16 = 1_500;

/// Joga o proximo minuto e devolve os lances dele. Depois do apito final nao
/// faz nada.
pub fn step_minute(state: &mut MatchState, seed: u64) -> Result<Vec<GameEventKind>, CoreError> {
    let tempo = match state.fase {
        MatchPhase::PrimeiroTempo => 0u8,
        MatchPhase::SegundoTempo => 1,
        MatchPhase::Encerrada => return Ok(Vec::new()),
    };
    state.minuto_do_tempo += 1;
    let jogado = state.minuto_do_tempo;
    // o tique nao depende dos acrescimos do tempo anterior
    let tique = Some(u16::from(tempo) * 100 + u16::from(jogado));

    let meios = (state.times[0].meio, state.times[1].meio);
    let casa_com_a_bola =
        stream(state, seed, POSSE, tique).chance_bps(disputa(meios.0, meios.1))?;
    let atacante = usize::from(!casa_com_a_bola);
    let mut lances = Lances {
        partida: state.partida,
        minuto: jogado.min(MINUTOS_POR_TEMPO) + tempo * MINUTOS_POR_TEMPO,
        acrescimo: jogado.saturating_sub(MINUTOS_POR_TEMPO),
        eventos: Vec::new(),
    };
    let mut rng = stream(state, seed, LANCE, tique);
    let mut conclusao = stream(state, seed, CONCLUSAO, tique);
    let (ataque, defesa) = (&state.times[atacante], &state.times[1 - atacante]);

    let chance = ponderar(CHANCE_BASE, ataque.ataque, defesa.defesa);
    let gol = if rng.chance_bps(chance)? {
        finalizar(&mut lances, ataque, defesa, &mut rng, &mut conclusao)?
    } else {
        sem_chance(&mut lances, ataque, defesa, &mut rng, &mut conclusao)?
    };
    let eventos = lances.eventos;

    if gol {
        let gols = &mut state.times[atacante].gols;
        *gols = gols.saturating_add(1);
    }
    if jogado >= MINUTOS_POR_TEMPO + state.acrescimos[usize::from(tempo)] {
        state.minuto_do_tempo = 0;
        state.fase = if tempo == 0 {
            MatchPhase::SegundoTempo
        } else {
            MatchPhase::Encerrada
        };
    }
    Ok(eventos)
}

/// Os lances do minuto corrente.
struct Lances {
    partida: crate::MatchId,
    minuto: u8,
    acrescimo: u8,
    eventos: Vec<GameEventKind>,
}

impl Lances {
    fn push(&mut self, tipo: fn(Lance) -> GameEventKind, time: &Team, jogador: PlayerId) {
        self.eventos.push(tipo(Lance {
            partida: self.partida,
            clube: time.clube,
            jogador,
            minuto: self.minuto,
            acrescimo: self.acrescimo,
        }));
    }
}

/// Falta (que pode ser penalti), desarme, impedimento ou nada. `true` = gol do
/// atacante.
fn sem_chance(
    lances: &mut Lances,
    ataque: &Team,
    defesa: &Team,
    rng: &mut ChaCha8Rng,
    conclusao: &mut ChaCha8Rng,
) -> Result<bool, CoreError> {
    let sorteio = rng.below(10_000)?;
    if sorteio < DESARME {
        let ladrao = sortear(rng, defesa, peso_defesa, None)?;
        lances.push(GameEventKind::DesarmeFeito, defesa, ladrao);
    } else if sorteio < DESARME + FALTA {
        let faltoso = sortear(rng, defesa, peso_defesa, None)?;
        lances.push(GameEventKind::FaltaCometida, defesa, faltoso);
        if rng.chance_bps(FALTA_NA_AREA)? {
            let batedor = melhor(ataque, |j| j.finalizacao)?;
            lances.push(GameEventKind::PenaltiMarcado, ataque, batedor.id);
            lances.push(GameEventKind::ChuteDado, ataque, batedor.id);
            let chance = ponderar(PENALTI_BASE, batedor.finalizacao, defesa.goleiro);
            if conclusao.chance_bps(chance.min(9_500))? {
                lances.push(GameEventKind::GolMarcado, ataque, batedor.id);
                return Ok(true);
            }
            if conclusao.chance_bps(PENALTI_DEFENDIDO)? {
                lances.push(GameEventKind::DefesaDificilFeita, defesa, goleiro(defesa)?);
            }
        }
    } else if sorteio < DESARME + FALTA + IMPEDIMENTO {
        let adiantado = sortear(rng, ataque, peso_ataque, None)?;
        lances.push(GameEventKind::ImpedimentoMarcado, ataque, adiantado);
    }
    Ok(false)
}

/// Uma chance de gol. `true` = gol do atacante.
fn finalizar(
    lances: &mut Lances,
    ataque: &Team,
    defesa: &Team,
    rng: &mut ChaCha8Rng,
    conclusao: &mut ChaCha8Rng,
) -> Result<bool, CoreError> {
    if conclusao.chance_bps(GOL_CONTRA)? {
        let azarado = sortear(rng, defesa, peso_defesa, None)?;
        lances.push(GameEventKind::GolContraMarcado, defesa, azarado);
        return Ok(true);
    }
    let autor = sortear(rng, ataque, peso_ataque, None)?;
    let finalizacao = ataque
        .jogadores
        .iter()
        .find(|j| j.id == autor)
        .map_or(0, |j| j.finalizacao);
    let garcom = if rng.chance_bps(COM_ASSISTENCIA)? {
        Some(sortear(rng, ataque, peso_meio, Some(autor))?)
    } else {
        None
    };
    lances.push(GameEventKind::ChuteDado, ataque, autor);
    let escanteio = |lances: &mut Lances, rng: &mut ChaCha8Rng, bps| -> Result<(), CoreError> {
        if rng.chance_bps(bps)? {
            let cobrador = melhor(ataque, |j| j.cruzamento)?.id;
            lances.push(GameEventKind::EscanteioConquistado, ataque, cobrador);
        }
        Ok(())
    };

    let mut conversao = ponderar(CONVERSAO_BASE, finalizacao, defesa.goleiro);
    if conclusao.chance_bps(DESVIO)? {
        if conclusao.chance_bps(5_000)? {
            escanteio(lances, conclusao, 10_000)?;
            return Ok(false);
        }
        conversao = (u32::from(conversao) * BONUS_DESVIO / 10_000).min(10_000) as u16;
    }
    if !conclusao.chance_bps(NO_ALVO)? {
        escanteio(lances, conclusao, ESCANTEIO_PARA_FORA)?;
    } else if conclusao.chance_bps(TRAVE)? {
        escanteio(lances, conclusao, ESCANTEIO_DA_TRAVE)?;
    } else if conclusao.chance_bps(conversao)? {
        lances.push(GameEventKind::GolMarcado, ataque, autor);
        if let Some(garcom) = garcom {
            lances.push(GameEventKind::AssistenciaFeita, ataque, garcom);
        }
        return Ok(true);
    } else {
        if conclusao.chance_bps(DEFESA_DIFICIL)? {
            lances.push(GameEventKind::DefesaDificilFeita, defesa, goleiro(defesa)?);
        }
        escanteio(lances, conclusao, ESCANTEIO_DA_DEFESA)?;
    }
    Ok(false)
}

/// Parte de `a` numa disputa com `b`, em pontos-base. Os quadrados fazem a
/// diferenca de forca pesar mais que a proporcao simples, sem nunca chegar a 0
/// ou 10_000 entre notas positivas proximas.
pub(super) fn disputa(a: u32, b: u32) -> u16 {
    let (a, b) = (u64::from(a).pow(2), u64::from(b).pow(2));
    (a * 10_000).checked_div(a + b).unwrap_or(5_000) as u16
}

/// `base` quando `a == b`; ate o dobro quando `a` domina.
fn ponderar(base: u32, a: u32, b: u32) -> u16 {
    (base * u32::from(disputa(a, b)) / 5_000).min(10_000) as u16
}

/// Sorteia um jogador com peso `papel na jogada x forca`.
fn sortear(
    rng: &mut ChaCha8Rng,
    time: &Team,
    peso: fn(Position) -> u32,
    fora: Option<PlayerId>,
) -> Result<PlayerId, CoreError> {
    let pesos = || {
        time.jogadores
            .iter()
            .filter(move |j| Some(j.id) != fora)
            // todo jogador de linha tem alguma chance; o goleiro, nenhuma
            .map(move |j| {
                let papel = peso(j.posicao);
                (j.id, papel * (j.forca / 100).max(1))
            })
    };
    let total = pesos().map(|(_, w)| w).sum();
    let mut resto = rng.below(total)?;
    for (id, w) in pesos() {
        if resto < w {
            return Ok(id);
        }
        resto -= w;
    }
    Err(CoreError::InvalidRange)
}

/// O jogador de linha com a maior nota; empate, o primeiro da escalacao.
fn melhor(time: &Team, nota: fn(&EmCampo) -> u32) -> Result<&EmCampo, CoreError> {
    time.jogadores
        .iter()
        .rev()
        .filter(|j| j.posicao != Position::Gol)
        .max_by_key(|j| nota(j))
        .ok_or(CoreError::InvalidRange)
}

fn goleiro(time: &Team) -> Result<PlayerId, CoreError> {
    time.jogadores
        .iter()
        .find(|j| j.posicao == Position::Gol)
        .map(|j| j.id)
        .ok_or(CoreError::InvalidRange)
}

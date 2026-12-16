//! Um minuto de jogo: posse pelo meio-campo, chance por ataque x defesa e
//! conclusao por finalizacao x goleiro. Os setores ja trazem a tatica (ver
//! [`Team::recalcular`]); aqui entram a marcacao individual e os cobradores.

use std::borrow::Cow;

use uaifoot_rules::{Position, ReviewablePlay, VarConfig};

use super::pode_substituir;
use super::state::{aplicar, peso_ataque, peso_defesa, peso_meio};
use super::var::{Apito, Vies};
use super::{
    CONCLUSAO, DISCIPLINA, EmCampo, LANCE, LESAO, MatchPhase, MatchState, POSSE, PlayCall,
    PlayTruth, Team, stream, tique_atual,
};
use crate::inbox::ULTIMA_JANELA;
use crate::{ChaCha8Rng, CoreError, Entrada, GameEventKind, Lance, PlayerId, Sampling, World};

/// Primeira janela de trocas por cansaco no segundo tempo.
const PRIMEIRA_JANELA: u8 = 15;

// Pesos do motor, em pontos-base; a calibragem fina e da Story 2.10.
/// Chance de gol no minuto com ataque e defesa iguais.
const CHANCE_BASE: u32 = 2_600;
/// Sem chance de gol, o minuto pode ter um destes lances.
const DESARME: u32 = 1_500;
const FALTA: u32 = 2_500;
const IMPEDIMENTO: u32 = 400;
/// Falta fora da area que vira cobranca direta ao gol.
const COBRANCA_DIRETA: u16 = 800;
/// Conversao da cobranca direta com batedor e goleiro iguais.
const FALTA_BASE: u32 = 600;
/// Falta que e dentro da area.
const FALTA_NA_AREA: u16 = 150;
/// Desarme na area, que o arbitro pode confundir com penalti.
const DESARME_NA_AREA: u16 = 150;
/// Bola na rede com irregularidade na origem.
const GOL_IRREGULAR: u16 = 600;
/// Conversao de penalti com batedor e goleiro iguais.
pub(super) const PENALTI_BASE: u32 = 7_600;
/// Penalti perdido que foi defesa do goleiro (o resto vai para fora).
pub(super) const PENALTI_DEFENDIDO: u16 = 7_000;
/// Chance de gol que um defensor manda contra.
const GOL_CONTRA: u16 = 150;
const COM_ASSISTENCIA: u16 = 7_000;
/// Chute que desvia num defensor: metade vira escanteio, o resto fica melhor.
const DESVIO: u16 = 800;
const BONUS_DESVIO: u32 = 13_000;
const NO_ALVO: u16 = 5_500;
const TRAVE: u16 = 600;
/// Gol de chute no alvo com finalizador e goleiro iguais.
const CONVERSAO_BASE: u32 = 2_450;
const DEFESA_DIFICIL: u16 = 4_000;
const ESCANTEIO_DA_DEFESA: u16 = 4_000;
const ESCANTEIO_DA_TRAVE: u16 = 5_000;
const ESCANTEIO_PARA_FORA: u16 = 1_500;

/// Joga o proximo passo (um minuto, um intervalo ou uma cobranca da disputa de
/// penaltis) e devolve os lances dele.
/// Depois do apito final nao faz nada.
pub fn step_minute(
    world: &World,
    state: &mut MatchState,
    seed: u64,
) -> Result<Vec<GameEventKind>, CoreError> {
    let mut eventos = Vec::new();
    // um time que ja entra abaixo do minimo nem comeca
    if state.fase == MatchPhase::Encerrada || state.verificar_wo(&mut eventos) {
        return Ok(eventos);
    }
    let tempo = match state.fase {
        MatchPhase::PrimeiroTempo => 0u8,
        MatchPhase::Intervalo => {
            pausa(world, state, seed, &mut eventos)?;
            state.fase = MatchPhase::SegundoTempo;
            return Ok(eventos);
        }
        MatchPhase::SegundoTempo | MatchPhase::Encerrada => 1,
        MatchPhase::ExtraFirstHalf => {
            // a pausa antes da prorrogacao vem junto do primeiro minuto
            if state.minuto_do_tempo == 0 {
                pausa(world, state, seed, &mut eventos)?;
            }
            2
        }
        MatchPhase::ExtraHalfTime => {
            pausa(world, state, seed, &mut eventos)?;
            state.fase = MatchPhase::ExtraSecondHalf;
            return Ok(eventos);
        }
        MatchPhase::ExtraSecondHalf => 3,
        MatchPhase::PenaltyShootout => {
            state.cobrar_penalti_da_disputa(world, seed, &mut eventos)?;
            return Ok(eventos);
        }
    };
    state.minuto_do_tempo += 1;
    let jogado = state.minuto_do_tempo;
    reentrar(state, false);
    for time in &mut state.times {
        time.parada_aberta = false;
    }
    for id in state.times.iter().flat_map(|t| &t.jogadores).map(|j| j.id) {
        if let Some(atuacao) = state.atuacoes.get_mut(&id) {
            atuacao.minutos = atuacao.minutos.saturating_add(1);
        }
    }

    let mut apito = Apito::new(state, seed);
    jogar_lance(world, state, seed, &mut apito, &mut eventos)?;
    state.somar_checagem(usize::from(tempo), apito.segundos);
    // cada etapa so roda se o W.O. nao encerrou a partida
    if state.fase != MatchPhase::Encerrada {
        state.disciplina_da_comissao(seed, &mut eventos)?;
        state.lesao_sem_contato(world, seed, &mut eventos)?;
    }
    if state.fase != MatchPhase::Encerrada {
        state.contagem_do_minuto(seed, &mut eventos)?;
        let janela = match tempo {
            1 => jogado == PRIMEIRA_JANELA || jogado == ULTIMA_JANELA,
            // no meio do segundo tempo extra
            3 => jogado == state.duracao_do_tempo().div_ceil(2),
            _ => false,
        };
        if janela {
            state.trocas_por_cansaco(world, seed, &mut eventos)?;
        }
        state.reagir_ao_placar(world, seed, &mut eventos)?;
    }
    if state.fase != MatchPhase::Encerrada
        && jogado
            >= state
                .duracao_do_tempo()
                .saturating_add(state.acrescimos[usize::from(tempo)])
    {
        state.minuto_do_tempo = 0;
        for time in &mut state.times {
            time.parada_aberta = false;
        }
        match tempo {
            0 => state.fase = MatchPhase::Intervalo,
            2 => state.fase = MatchPhase::ExtraHalfTime,
            _ => state.decidir_confronto(&mut eventos),
        }
    }
    Ok(eventos)
}

impl MatchState {
    /// Uma lesao no minuto que vai rodar ainda poderia ser trocada? A parada
    /// aberta ja tera fechado e, no comeco da prorrogacao, a pausa livre ja
    /// tera passado, com as trocas dela. So ensaia: o estado nao muda.
    pub fn cabe_troca_na_lesao(
        &self,
        world: &World,
        seed: u64,
        lado: usize,
    ) -> Result<bool, CoreError> {
        let mut ensaio = self.clone();
        if ensaio.fase == MatchPhase::ExtraFirstHalf && ensaio.minuto_do_tempo == 0 {
            pausa(world, &mut ensaio, seed, &mut Vec::new())?;
            ensaio.minuto_do_tempo = 1;
        }
        Ok(ensaio.times.get(lado).is_some_and(|time| {
            let mut time = time.clone();
            time.parada_aberta = false;
            !time.banco.is_empty() && pode_substituir(&ensaio, &time)
        }))
    }
}

/// Um intervalo: todos voltam a campo e abre-se uma janela de trocas.
fn pausa(
    world: &World,
    state: &mut MatchState,
    seed: u64,
    eventos: &mut Vec<GameEventKind>,
) -> Result<(), CoreError> {
    reentrar(state, true);
    state.trocas_por_cansaco(world, seed, eventos)?;
    for time in &mut state.times {
        time.parada_aberta = false;
    }
    Ok(())
}

/// Devolve ao campo quem ja cumpriu a espera (`todos`: no intervalo).
pub(super) fn reentrar(state: &mut MatchState, todos: bool) {
    let em_campo_max = state.leis.jogadores_em_campo;
    for time in &mut state.times {
        let mut esperando = Vec::new();
        for (jogador, faltam) in std::mem::take(&mut time.fora) {
            if todos || faltam == 0 {
                time.jogadores.push(jogador);
            } else {
                esperando.push((jogador, faltam - 1));
            }
        }
        time.fora = esperando;
        time.recalcular(em_campo_max);
    }
}

/// A jogada do minuto e o que a falta dela provoca.
fn jogar_lance(
    world: &World,
    state: &mut MatchState,
    seed: u64,
    apito: &mut Apito,
    eventos: &mut Vec<GameEventKind>,
) -> Result<(), CoreError> {
    let tique = Some(tique_atual(state));
    let em_campo_max = state.leis.jogadores_em_campo;
    let [casa, fora] = &state.times;
    let times = [
        marcado(casa, fora, em_campo_max),
        marcado(fora, casa, em_campo_max),
    ];
    let meios = (times[0].meio, times[1].meio);
    let casa_com_a_bola =
        stream(state, seed, POSSE, tique).chance_bps(disputa(meios.0, meios.1))?;
    let atacante = usize::from(!casa_com_a_bola);
    let defensor = 1 - atacante;
    let (minuto, acrescimo) = state.relogio();
    let mut lances = Lances {
        partida: state.partida,
        minuto,
        acrescimo,
        eventos: Vec::new(),
        apito,
        var: &state.leis.var,
        falta_extra: u32::from(state.ambiente.falta_extra_bps),
    };
    let mut rng = stream(state, seed, LANCE, tique);
    let mut conclusao = stream(state, seed, CONCLUSAO, tique);
    let mut disciplina = stream(state, seed, DISCIPLINA, tique);
    let (ataque, defesa) = (&*times[atacante], &*times[defensor]);

    let chance = ponderar_linear(CHANCE_BASE, ataque.ataque, defesa.defesa);
    let (gol, falta, vantagem) = if rng.chance_bps(chance)? {
        let vantagem = if MatchState::sortear_vantagem(&mut disciplina)? {
            let faltoso = sortear(&mut disciplina, defesa, peso_defesa, None)?;
            lances.push(GameEventKind::VantagemConcedida, defesa, faltoso);
            Some(faltoso)
        } else {
            None
        };
        let gol = finalizar(&mut lances, ataque, defesa, &mut rng, &mut conclusao)?;
        (gol, None, vantagem)
    } else {
        let (gol, faltoso) = sem_chance(&mut lances, ataque, defesa, &mut rng, &mut conclusao)?;
        let falta = match faltoso {
            Some(f) => Some((f, sortear(&mut disciplina, ataque, peso_ataque, None)?)),
            None => None,
        };
        (gol, falta, None)
    };
    let lances_gerados = lances.eventos;
    // solta o emprestimo do estado antes de escrever nele
    drop(times);
    state.posse[atacante] = state.posse[atacante].saturating_add(1);
    registrar_estatisticas(state, &lances_gerados, defensor, gol, falta);
    eventos.extend(lances_gerados);
    if gol {
        let gols = &mut state.times[atacante].gols;
        *gols = gols.saturating_add(1);
    }
    if let Some(faltoso) = vantagem {
        let faltoso = (defensor, faltoso);
        state.encerrar_vantagem(world, seed, &mut disciplina, apito, faltoso, gol, eventos)?;
    }
    if let Some((faltoso, vitima)) = falta {
        let faltoso = (defensor, faltoso);
        let cartao = state.punir_falta(world, seed, &mut disciplina, apito, faltoso, eventos)?;
        if state.fase != MatchPhase::Encerrada {
            let entrada = if cartao {
                Entrada::FaltaDura
            } else {
                Entrada::Falta
            };
            let mut rng = stream(state, seed, LESAO, tique);
            state.talvez_lesionar(world, seed, &mut rng, atacante, vitima, entrada, eventos)?;
        }
    }
    Ok(())
}

/// Atualiza os contadores individuais de [`Atuacao`] a partir dos lances da jogada.
fn registrar_estatisticas(
    state: &mut MatchState,
    lances: &[GameEventKind],
    defensor: usize,
    gol: bool,
    falta: Option<(PlayerId, PlayerId)>,
) {
    let mut houve_penalti = None;
    let mut houve_gol_marcado = false;
    let mut chute_autor = None;
    let mut houve_defesa = false;

    for &ev in lances {
        match ev {
            GameEventKind::GolMarcado(l) => {
                houve_gol_marcado = true;
                if let Some(a) = state.atuacoes.get_mut(&l.jogador) {
                    a.gols = a.gols.saturating_add(1);
                }
            }
            GameEventKind::AssistenciaFeita(l) => {
                if let Some(a) = state.atuacoes.get_mut(&l.jogador) {
                    a.assistencias = a.assistencias.saturating_add(1);
                }
            }
            GameEventKind::GolContraMarcado(l) => {
                if let Some(a) = state.atuacoes.get_mut(&l.jogador) {
                    a.gols_contra = a.gols_contra.saturating_add(1);
                }
            }
            GameEventKind::DefesaDificilFeita(l) => {
                houve_defesa = true;
                if let Some(a) = state.atuacoes.get_mut(&l.jogador) {
                    a.defesas_goleiro = a.defesas_goleiro.saturating_add(1);
                }
            }
            GameEventKind::DesarmeFeito(l) => {
                if let Some(a) = state.atuacoes.get_mut(&l.jogador) {
                    a.desarmes = a.desarmes.saturating_add(1);
                }
            }
            GameEventKind::FaltaCometida(l) => {
                if let Some(a) = state.atuacoes.get_mut(&l.jogador) {
                    a.faltas_cometidas = a.faltas_cometidas.saturating_add(1);
                }
            }
            GameEventKind::PenaltiMarcado(l) => {
                houve_penalti = Some(l.jogador);
            }
            GameEventKind::ChuteDado(l) => {
                chute_autor = Some(l.jogador);
            }
            _ => {}
        }
    }

    if let Some(batedor) = houve_penalti
        && !houve_gol_marcado
        && let Some(a) = state.atuacoes.get_mut(&batedor)
    {
        a.penaltis_perdidos = a.penaltis_perdidos.saturating_add(1);
    }
    if houve_defesa
        && houve_penalti.is_none()
        && let Some(autor) = chute_autor
        && let Some(a) = state.atuacoes.get_mut(&autor)
    {
        a.finalizacoes_no_alvo = a.finalizacoes_no_alvo.saturating_add(1);
    }
    if let Some((_, vitima)) = falta
        && let Some(a) = state.atuacoes.get_mut(&vitima)
    {
        if houve_penalti.is_some() {
            a.penaltis_sofridos = a.penaltis_sofridos.saturating_add(1);
        } else {
            a.faltas_sofridas = a.faltas_sofridas.saturating_add(1);
        }
    }
    if gol {
        for id in state.times[defensor].jogadores.iter().map(|j| j.id) {
            if let Some(a) = state.atuacoes.get_mut(&id) {
                a.gols_sofridos = a.gols_sofridos.saturating_add(1);
            }
        }
    }
}

/// `time` como joga com os marcados por `marcador`: quem tem um marcador em
/// campo perde forca. O goleiro nao se marca.
pub(super) fn marcado<'a>(time: &'a Team, marcador: &Team, em_campo_max: u8) -> Cow<'a, Team> {
    let alvos = marcador
        .tatica
        .marcados(marcador.jogadores.iter().map(|j| j.id));
    let marcavel = |j: &EmCampo| j.posicao != Position::Gol && alvos.contains(&j.id);
    if !time.jogadores.iter().any(marcavel) {
        return Cow::Borrowed(time);
    }
    let fator = 10_000u32.saturating_sub(marcador.tatica.marcacao_bps.into());
    let mut time = time.clone();
    for j in time.jogadores.iter_mut().filter(|j| marcavel(j)) {
        for nota in [&mut j.forca, &mut j.finalizacao, &mut j.cruzamento] {
            *nota = aplicar(*nota, fator);
        }
    }
    time.recalcular(em_campo_max);
    Cow::Owned(time)
}

/// O primeiro cobrador de penalti designado que esta em campo; sem nenhum, o
/// melhor finalizador.
pub(super) fn batedor(time: &Team) -> Result<&EmCampo, CoreError> {
    let designado = time
        .tatica
        .penaltis
        .iter()
        .find_map(|&id| time.jogadores.iter().find(|j| j.id == id));
    match designado {
        Some(j) => Ok(j),
        None => melhor(time, |j| j.finalizacao),
    }
}

/// O cobrador de falta designado, se em campo; senao o melhor finalizador.
fn cobrador_falta(time: &Team) -> Result<&EmCampo, CoreError> {
    let designado = time
        .jogadores
        .iter()
        .find(|j| Some(j.id) == time.tatica.falta);
    match designado {
        Some(j) => Ok(j),
        None => melhor(time, |j| j.finalizacao),
    }
}

/// O cobrador de escanteio designado, se em campo; senao o melhor cruzamento.
fn cobrador_escanteio(time: &Team) -> Result<&EmCampo, CoreError> {
    let designado = time
        .jogadores
        .iter()
        .find(|j| Some(j.id) == time.tatica.escanteio);
    match designado {
        Some(j) => Ok(j),
        None => melhor(time, |j| j.cruzamento),
    }
}

/// Os lances da jogada corrente.
struct Lances<'a> {
    partida: crate::MatchId,
    minuto: u8,
    acrescimo: u8,
    eventos: Vec<GameEventKind>,
    apito: &'a mut Apito,
    var: &'a VarConfig,
    /// Story 12.3: faltas a mais no lance (chuva forte).
    falta_extra: u32,
}

impl Lances<'_> {
    fn lance(&self, time: &Team, jogador: PlayerId) -> Lance {
        Lance {
            partida: self.partida,
            clube: time.clube,
            jogador,
            minuto: self.minuto,
            acrescimo: self.acrescimo,
        }
    }

    fn push(&mut self, tipo: fn(Lance) -> GameEventKind, time: &Team, jogador: PlayerId) {
        let lance = self.lance(time, jogador);
        self.eventos.push(tipo(lance));
    }

    /// Apito de campo e VAR sobre um lance de `jogador`.
    fn julgar(
        &mut self,
        tipo: ReviewablePlay,
        (truth, erro): (PlayTruth, PlayCall),
        vies: Vies,
        time: &Team,
        jogador: PlayerId,
    ) -> Result<PlayCall, CoreError> {
        let lance = self.lance(time, jogador);
        let campo = self.apito.apitar(truth, erro, vies)?;
        let lances = (truth, campo);
        self.apito
            .revisar(self.var, tipo, lances, lance, &mut self.eventos)
    }

    /// A bola entrou: `true` se o gol vale. `atacante` e quem se julga na
    /// origem (no gol contra, um atacante qualquer).
    fn validar_gol(
        &mut self,
        ataque: &Team,
        atacante: Option<PlayerId>,
    ) -> Result<bool, CoreError> {
        if !self.apito.ativo() {
            return Ok(true);
        }
        let atacante = match atacante {
            Some(id) => id,
            None => sortear(&mut self.apito.campo, ataque, peso_ataque, None)?,
        };
        let motivo = match self.apito.campo.below(5)? {
            0 => PlayCall::BolaFora,
            1 => PlayCall::FaltaNoAtaque,
            _ => PlayCall::Impedimento,
        };
        let irregular = self.apito.campo.chance_bps(GOL_IRREGULAR)?;
        let lances = if irregular {
            (motivo, PlayCall::Gol)
        } else {
            (PlayCall::Gol, motivo)
        };
        let vies = match (motivo, irregular) {
            (PlayCall::FaltaNoAtaque, true) => Vies::Aliviar,
            (PlayCall::FaltaNoAtaque, false) => Vies::Punir,
            _ => Vies::Nenhum,
        };
        let decisao = self.julgar(ReviewablePlay::Gol, lances, vies, ataque, atacante)?;
        if decisao == PlayCall::Impedimento {
            self.push(GameEventKind::ImpedimentoMarcado, ataque, atacante);
        }
        Ok(decisao == PlayCall::Gol)
    }
}

/// Cobra o penalti do `batedor`. `true` = gol.
fn cobrar_penalti(
    lances: &mut Lances,
    ataque: &Team,
    defesa: &Team,
    batedor: &EmCampo,
    conclusao: &mut ChaCha8Rng,
) -> Result<bool, CoreError> {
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
    Ok(false)
}

/// Cobranca direta de falta. `true` = gol.
fn cobrar_falta(
    lances: &mut Lances,
    ataque: &Team,
    defesa: &Team,
    conclusao: &mut ChaCha8Rng,
) -> Result<bool, CoreError> {
    let batedor = cobrador_falta(ataque)?;
    lances.push(GameEventKind::ChuteDado, ataque, batedor.id);
    let chance = ponderar_linear(FALTA_BASE, batedor.finalizacao, defesa.goleiro);
    if !conclusao.chance_bps(chance)? {
        return Ok(false);
    }
    // bola parada direta nao tem impedimento: como o penalti, nao passa por
    // `validar_gol`
    lances.push(GameEventKind::GolMarcado, ataque, batedor.id);
    Ok(true)
}

/// Falta (que pode ser penalti), desarme, impedimento ou nada. Devolve se saiu
/// gol do atacante e quem fez falta.
fn sem_chance(
    lances: &mut Lances,
    ataque: &Team,
    defesa: &Team,
    rng: &mut ChaCha8Rng,
    conclusao: &mut ChaCha8Rng,
) -> Result<(bool, Option<PlayerId>), CoreError> {
    let sorteio = rng.below(10_000)?;
    if sorteio < DESARME {
        let ladrao = sortear(rng, defesa, peso_defesa, None)?;
        if lances.apito.ativo() && lances.apito.campo.chance_bps(DESARME_NA_AREA)? {
            let batedor = batedor(ataque)?;
            let marcacao = (PlayCall::SemPenalti, PlayCall::Penalti);
            let decisao = lances.julgar(
                ReviewablePlay::Penalti,
                marcacao,
                Vies::Punir,
                ataque,
                batedor.id,
            )?;
            if decisao == PlayCall::Penalti {
                lances.push(GameEventKind::FaltaCometida, defesa, ladrao);
                // a falta nao existiu: sem cartao nem lesao
                let gol = cobrar_penalti(lances, ataque, defesa, batedor, conclusao)?;
                return Ok((gol, None));
            }
        }
        lances.push(GameEventKind::DesarmeFeito, defesa, ladrao);
    } else if sorteio < DESARME + FALTA + lances.falta_extra {
        let faltoso = sortear(rng, defesa, peso_defesa, None)?;
        if rng.chance_bps(FALTA_NA_AREA)? {
            let batedor = batedor(ataque)?;
            let marcacao = (PlayCall::Penalti, PlayCall::SemPenalti);
            let decisao = lances.julgar(
                ReviewablePlay::Penalti,
                marcacao,
                Vies::Aliviar,
                ataque,
                batedor.id,
            )?;
            // penalti ignorado: para o jogo, nao houve falta
            if decisao != PlayCall::Penalti {
                return Ok((false, None));
            }
            lances.push(GameEventKind::FaltaCometida, defesa, faltoso);
            let gol = cobrar_penalti(lances, ataque, defesa, batedor, conclusao)?;
            return Ok((gol, Some(faltoso)));
        }
        lances.push(GameEventKind::FaltaCometida, defesa, faltoso);
        let gol = conclusao.chance_bps(COBRANCA_DIRETA)?
            && cobrar_falta(lances, ataque, defesa, conclusao)?;
        return Ok((gol, Some(faltoso)));
    } else if sorteio < DESARME + FALTA + lances.falta_extra + IMPEDIMENTO {
        let adiantado = sortear(rng, ataque, peso_ataque, None)?;
        let marcacao = (PlayCall::Impedimento, PlayCall::SemImpedimento);
        // sem gol o VAR nao revisa impedimento: vale o apito de campo
        let (truth, erro) = marcacao;
        if lances.apito.apitar(truth, erro, Vies::Nenhum)? == PlayCall::Impedimento {
            lances.push(GameEventKind::ImpedimentoMarcado, ataque, adiantado);
        }
    }
    Ok((false, None))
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
        let valeu = lances.validar_gol(ataque, None)?;
        if valeu {
            lances.push(GameEventKind::GolContraMarcado, defesa, azarado);
        }
        return Ok(valeu);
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
        let marcacao = if rng.chance_bps(bps)? {
            (PlayCall::Escanteio, PlayCall::TiroDeMeta)
        } else {
            (PlayCall::TiroDeMeta, PlayCall::Escanteio)
        };
        let cobrador = cobrador_escanteio(ataque)?.id;
        let tipo = ReviewablePlay::Escanteio;
        let decisao = lances.julgar(tipo, marcacao, Vies::Nenhum, ataque, cobrador)?;
        if decisao == PlayCall::Escanteio {
            lances.push(GameEventKind::EscanteioConquistado, ataque, cobrador);
        }
        Ok(())
    };

    let mut conversao = ponderar_linear(CONVERSAO_BASE, finalizacao, defesa.goleiro);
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
        let valeu = lances.validar_gol(ataque, Some(autor))?;
        if valeu {
            lances.push(GameEventKind::GolMarcado, ataque, autor);
            if let Some(garcom) = garcom {
                lances.push(GameEventKind::AssistenciaFeita, ataque, garcom);
            }
        }
        return Ok(valeu);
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
pub(super) fn ponderar(base: u32, a: u32, b: u32) -> u16 {
    (base * u32::from(disputa(a, b)) / 5_000).min(10_000) as u16
}

/// `base` quando `a == b`; proporcao linear para criacao e conclusao em bola
/// rolando, evitando que tres disputas quadraticas em serie eliminem zebras.
fn ponderar_linear(base: u32, a: u32, b: u32) -> u16 {
    let (a, b) = (u64::from(a), u64::from(b));
    let parte = (a * 10_000).checked_div(a + b).unwrap_or(5_000);
    ((u64::from(base) * parte) / 5_000).min(10_000) as u16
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

pub(super) fn goleiro(time: &Team) -> Result<PlayerId, CoreError> {
    time.jogadores
        .iter()
        .find(|j| j.posicao == Position::Gol)
        .map(|j| j.id)
        .ok_or(CoreError::InvalidRange)
}

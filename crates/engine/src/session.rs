//! Sessao de jogo: a fachada sincrona sobre o [`SimState`].

use std::ops::ControlFlow;

use uaifoot_core::{
    ClubId, Command, Date, EventPriority, FixedSaveOptions, GameEvent, LimiteTrocas, MatchDay,
    MatchId, MatchInput, MatchResult, ModoJogo, OpcaoAjustavel, PlayerMatchRating, SimState, Stage,
    TiebreakMode, TipoPartida, UserCommand, apply, check_options,
    compute_match_ratings_for_result, default_systems, escalar, escalar_arbitro, run_day, simular,
};
use uaifoot_save::{ReplayAction, ReplayEntry, ReplayLog, ReplayStamp, SaveFile};

use crate::EngineError;

/// Como um [`GameSession::advance`] terminou. Bloqueios, pre-jogo e
/// interruptores entram como novas variantes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AdvanceOutcome {
    DiaFechado {
        eventos: Vec<GameEvent>,
        /// O host deve chamar [`GameSession::autosave`].
        autosave_devido: bool,
    },
}

/// Uma partida avulsa simulada por [`GameSession::simulate_match`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MatchReport {
    pub partida: MatchId,
    pub mandante: ClubId,
    pub visitante: ClubId,
    pub resultado: MatchResult,
    pub eventos: Vec<GameEvent>,
    pub notas: Vec<PlayerMatchRating>,
}

/// Ate onde [`run_until`] avanca.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ModoAvanco {
    /// Para quando a data do mundo chega ao alvo (o dia alvo nao e simulado).
    AteData(Date),
}

/// Entregue ao host depois de cada dia fechado.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Progresso {
    /// Data do mundo depois do dia.
    pub data: Date,
    pub dias_concluidos: u32,
    pub resultado: AdvanceOutcome,
}

#[derive(Debug)]
pub struct GameSession {
    state: SimState,
    /// Entradas desde o ultimo autosave; fora do `SimState`.
    log: ReplayLog,
}

impl GameSession {
    /// Sessao com o log vazio.
    pub fn from_sim_state(state: SimState) -> Self {
        let log = ReplayLog::default();
        Self { state, log }
    }

    pub fn sim_state(&self) -> &SimState {
        &self.state
    }

    /// As entradas mutantes aceitas desde o ultimo autosave.
    pub fn replay_entries(&self) -> &[ReplayEntry] {
        &self.log.entries
    }

    /// Enfileira um comando do usuario, consumido no proximo [`Self::advance`].
    pub fn send(&mut self, comando: UserCommand) -> Result<(), EngineError> {
        let stamp = self.stamp();
        let base = self.new_base();
        apply(&mut self.state.world, Command::Enqueue(comando.clone()))?;
        self.record(base, stamp, ReplayAction::Send(comando));
        Ok(())
    }

    /// Carimbo de uma entrada recebida agora.
    fn stamp(&self) -> ReplayStamp {
        // entre dois `advance` a entrada vale a partir da primeira etapa; o
        // minuto so muda com a partida ao vivo (Story 7.5)
        ReplayStamp {
            data: self.state.world.data,
            etapa: Stage::ComandosDoUsuario,
            minuto: 0,
        }
    }

    /// Copia do estado, se a proxima entrada abrir o log.
    fn new_base(&self) -> Option<SimState> {
        self.log.entries.is_empty().then(|| self.state.clone())
    }

    /// So entradas aceitas entram no log.
    fn record(&mut self, base: Option<SimState>, stamp: ReplayStamp, action: ReplayAction) {
        if base.is_some() {
            self.log.base = base;
        }
        self.log.entries.push(ReplayEntry { stamp, action });
    }

    /// Simula um amistoso entre dois clubes (pelo `id` do pack), na data atual,
    /// com a seed do save, a escalacao de cada clube (a definida ou a
    /// automatica) e as Leis do conjunto
    /// `regras`. `tiebreak` decide o que fazer com o empate. Nao muda o estado.
    pub fn simulate_match(
        &self,
        mandante: &str,
        visitante: &str,
        regras: &str,
        tiebreak: TiebreakMode,
    ) -> Result<MatchReport, EngineError> {
        let world = &self.state.world;
        let clube = |slug: &str| {
            world
                .clubes
                .iter()
                .find(|(_, c)| c.origem.as_ref().is_some_and(|s| s.as_str() == slug))
                .map(|(id, _)| id)
                .ok_or_else(|| EngineError::ClubNotFound(slug.to_owned()))
        };
        let (casa, fora) = (clube(mandante)?, clube(visitante)?);
        let conjunto = world.conjunto(regras)?;
        let input = MatchInput {
            // o proximo ID livre: nao repete o stream de uma partida marcada
            partida: MatchId(world.ids.match_),
            data: world.data,
            tipo: TipoPartida::Amistoso,
            mandante: escalar(world, casa, conjunto)?,
            visitante: escalar(world, fora, conjunto)?,
            caos: world.opcoes.caos,
            regras: regras.to_owned(),
            limite_trocas: LimiteTrocas::Oficial,
            arbitro: escalar_arbitro(
                world,
                self.state.opcoes_fixas.seed,
                None,
                world.data,
                MatchId(world.ids.match_),
            )
            .ok(),
            // partida avulsa: sem competicao, sem VAR
            competicao: None,
            tiebreak,
            prior_aggregate: None,
        };
        let (resultado, kinds, atuacoes) = simular(world, &input, self.state.opcoes_fixas.seed)?;
        let notas = compute_match_ratings_for_result(
            world,
            casa,
            fora,
            resultado,
            &atuacoes,
            &conjunto.notas,
        )?;
        let eventos = (0..)
            .zip(kinds)
            .map(|(seq, kind)| GameEvent {
                date: input.data,
                minute: kind.minuto(),
                seq,
                priority: EventPriority::Silencioso,
                kind,
            })
            .collect();
        Ok(MatchReport {
            partida: input.partida,
            mandante: casa,
            visitante: fora,
            resultado,
            eventos,
            notas,
        })
    }

    /// Simula um dia. Em caso de erro o estado nao muda.
    pub fn advance(&mut self) -> Result<AdvanceOutcome, EngineError> {
        // ponytail: copia o mundo inteiro por dia para o dia ser atomico; trocar
        // por desfazer ou arenas copy-on-write se o benchmark do NFR-1 pedir
        let mut world = self.state.world.clone();
        let partidas = MatchDay {
            seed: self.state.opcoes_fixas.seed,
        };
        let eventos = run_day(&mut world, &default_systems(&partidas))?;
        let autosave_devido = world.dias_desde_autosave >= u32::from(world.opcoes.autosave_dias);
        let stamp = self.stamp();
        let base = self.new_base();
        self.state.world = world;
        self.record(base, stamp, ReplayAction::Advance);
        Ok(AdvanceOutcome::DiaFechado {
            eventos,
            autosave_devido,
        })
    }

    /// Zera o contador do autosave e o log de replay e entrega os bytes a
    /// `gravar`. Se a gravacao falhar, nada muda e o autosave continua devido.
    pub fn autosave<E: From<EngineError>>(
        &mut self,
        gravar: impl FnOnce(&[u8]) -> Result<(), E>,
    ) -> Result<(), E> {
        let anterior = self.state.world.dias_desde_autosave;
        apply(&mut self.state.world, Command::ZerarDiasDesdeAutosave).map_err(EngineError::from)?;
        let log = std::mem::take(&mut self.log);
        let gravado = self.save().map_err(E::from).and_then(|b| gravar(&b));
        if gravado.is_err() {
            self.state.world.dias_desde_autosave = anterior;
            self.log = log;
        }
        gravado
    }

    /// `blake3(postcard(SimState))`.
    pub fn content_hash(&self) -> Result<[u8; 32], EngineError> {
        Ok(uaifoot_save::compute_content_hash(&self.state)?)
    }

    /// Bytes do `.uaifoot`, com o log de replay; nao muda o estado.
    pub fn save(&self) -> Result<Vec<u8>, EngineError> {
        // ponytail: copia estado e log para montar o `SaveFile`; emprestar se o
        // tempo de save pesar
        let mut save = SaveFile::new(self.state.clone(), env!("CARGO_PKG_VERSION"))?;
        save.log = self.log.clone();
        Ok(uaifoot_save::encode(&save)?)
    }
}

/// Cria um jogo. `seed` e o `pack_id` do pack substituem os de `opcoes_fixas`.
/// Os bytes do pack nao sao mais usados depois do retorno.
pub fn new_game(
    pack_bytes: &[u8],
    seed: u64,
    opcoes_fixas: FixedSaveOptions,
) -> Result<GameSession, EngineError> {
    let state = uaifoot_pack::instantiate_sim_state(pack_bytes, seed, opcoes_fixas)?;
    Ok(GameSession::from_sim_state(state))
}

/// O unico laco multi-dia. Chama `progresso` depois de cada dia; um
/// `ControlFlow::Break` cancela ali, com o dia ja fechado. Devolve quantos dias
/// foram simulados (zero se o alvo nao esta no futuro).
pub fn run_until(
    session: &mut GameSession,
    modo: ModoAvanco,
    mut progresso: impl FnMut(Progresso) -> ControlFlow<()>,
) -> Result<u32, EngineError> {
    let ModoAvanco::AteData(alvo) = modo;
    let mut dias_concluidos = 0;
    while session.state.world.data < alvo {
        let resultado = session.advance()?;
        dias_concluidos += 1;
        let passo = Progresso {
            data: session.state.world.data,
            dias_concluidos,
            resultado,
        };
        if progresso(passo).is_break() {
            break;
        }
    }
    Ok(dias_concluidos)
}

/// Retoma um jogo dos bytes de um save, sem o pack. O log continua de onde
/// parou. Opcao invalida, gravada ou na fila, e recusada.
pub fn load(save_bytes: &[u8]) -> Result<GameSession, EngineError> {
    let save = uaifoot_save::decode(save_bytes)?;
    check_options(&save.state.world)?;
    Ok(GameSession {
        state: save.state,
        log: save.log,
    })
}

/// Reproduz um save: parte da base do log (ou do proprio estado, se o log esta
/// vazio) e reaplica as entradas em ordem. Falha se uma entrada nao couber ou se
/// o `content_hash` final nao for o do cabecalho.
pub fn replay(save: SaveFile) -> Result<GameSession, EngineError> {
    let ReplayLog { base, entries } = save.log;
    let base = base.unwrap_or(save.state);
    check_options(&base.world)?;
    let mut session = GameSession::from_sim_state(base);
    for (indice, entry) in entries.into_iter().enumerate() {
        if entry.stamp != session.stamp() {
            return Err(EngineError::ReplayForaDeOrdem { indice });
        }
        let applied = match entry.action {
            ReplayAction::Send(comando) => session.send(comando),
            ReplayAction::Advance => session.advance().map(drop),
        };
        applied.map_err(|e| EngineError::ReplayEntrada {
            indice,
            causa: Box::new(e),
        })?;
    }
    if session.content_hash()? != save.header.content_hash {
        return Err(EngineError::ReplayDivergente);
    }
    Ok(session)
}

/// Um passo da sessao de referencia. As partidas do calendario ja sao jogadas
/// pelos dias avancados; epicos futuros acrescentam variantes (`match_step`,
/// competicoes) e passos em [`ReferenceSessionSpec::epic1_default`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReferenceStep {
    AdvanceDays(u16),
    SendCommand(UserCommand),
    /// Salva, troca a sessao pela carregada dos bytes e avanca `extra_days`.
    SaveLoadContinue {
        extra_days: u16,
    },
    /// Reproduz o log do save atual; falha se o hash divergir.
    VerifyReplayMatchesCurrent,
}

/// A sessao que todas as plataformas executam e cujo hash final o CI compara.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReferenceSessionSpec {
    pub seed: u64,
    pub steps: Vec<ReferenceStep>,
}

impl ReferenceSessionSpec {
    /// Avanco de dias, mudanca de opcao ajustavel, salvar-carregar-continuar
    /// com um comando ainda na fila e replay do log, sobre o pack de
    /// `data/sample`. O autosave nao e exercitado.
    pub fn epic1_default() -> Self {
        use ReferenceStep::{
            AdvanceDays, SaveLoadContinue, SendCommand, VerifyReplayMatchesCurrent,
        };
        Self {
            seed: 42,
            steps: vec![
                AdvanceDays(30),
                SendCommand(UserCommand::DefinirOpcao(OpcaoAjustavel::NivelCaos(7))),
                AdvanceDays(5),
                SendCommand(UserCommand::Registrar { codigo: 1 }),
                SaveLoadContinue { extra_days: 30 },
                VerifyReplayMatchesCurrent,
            ],
        }
    }
}

/// Executa `spec` num jogo novo e devolve o `content_hash` final.
pub fn run_reference_session(
    pack_bytes: &[u8],
    spec: &ReferenceSessionSpec,
) -> Result<[u8; 32], EngineError> {
    let opcoes_fixas = FixedSaveOptions {
        pack_id: String::new(),
        seed: spec.seed,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    let mut session = new_game(pack_bytes, spec.seed, opcoes_fixas)?;
    for step in &spec.steps {
        match step {
            ReferenceStep::AdvanceDays(days) => advance_days(&mut session, *days)?,
            ReferenceStep::SendCommand(comando) => session.send(comando.clone())?,
            ReferenceStep::SaveLoadContinue { extra_days } => {
                session = load(&session.save()?)?;
                advance_days(&mut session, *extra_days)?;
            }
            ReferenceStep::VerifyReplayMatchesCurrent => {
                // o cabecalho leva o hash atual, e `replay` o confere
                replay(uaifoot_save::decode(&session.save()?)?)?;
            }
        }
    }
    session.content_hash()
}

fn advance_days(session: &mut GameSession, days: u16) -> Result<(), EngineError> {
    let alvo = session.state.world.data.add_days(i32::from(days))?;
    run_until(session, ModoAvanco::AteData(alvo), |_| {
        ControlFlow::Continue(())
    })?;
    Ok(())
}

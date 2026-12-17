//! Sessao de jogo: a fachada sincrona sobre o [`SimState`].

use std::ops::ControlFlow;

use uaifoot_core::rules::{DifficultyPreset, FormationId, PlayStyle, Posture};
use uaifoot_core::{
    AberturaDeLigas, Career, ClubId, ComandoAoVivo, Command, Date, DiaAberto, EventPriority,
    FixedSaveOptions, GameEvent, GameEventKind, InboxItemId, LimiteTrocas, Lineup, MatchDay,
    MatchId, MatchInput, MatchPause, MatchResult, MatchStepUntil, ModoJogo, OpcaoAjustavel,
    PlayerMatchRating, PostMatch, SimState, Stage, TiebreakMode, TipoPartida, UserCommand, Virada,
    World, apply, check_options, close_day, compute_match_ratings_for_result, default_systems,
    escalar, escalar_arbitro, forca_efetiva_posicao, par_map_sorted, partida_ao_vivo, run_stages,
    simular,
};
use uaifoot_core::{AtributosTecnico, Licenca, Money, NationId, Prelecao, Pretensoes};
use uaifoot_core::{ComandoGestao, PedidoClube};
use uaifoot_save::{ReplayAction, ReplayEntry, ReplayLog, ReplayStamp, SaveFile};

use crate::views::match_live::{escalacao_bloqueada, motivo_do_bloqueio, trava_de_posicao};
use crate::views::tactics_view;
use crate::{EngineError, FichaDto};

/// Como um [`GameSession::advance`] terminou.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AdvanceOutcome {
    DiaFechado {
        eventos: Vec<GameEvent>,
        /// O host deve chamar [`GameSession::autosave`].
        autosave_devido: bool,
    },
    /// Ha item urgente pendente na caixa de entrada: nada foi simulado.
    Bloqueado(Vec<InboxItemId>),
    /// O dia fechou inteiro, mas um evento `Interrompe` pede que o avanco pare:
    /// `interruptor` e o primeiro deles, na ordem do dia.
    Para {
        interruptor: GameEvent,
        eventos: Vec<GameEvent>,
        autosave_devido: bool,
    },
    /// Dia de jogo do usuario: as partidas da data estao abertas, paradas antes
    /// do `MatchDay`, e seguem por [`GameSession::match_step`].
    PreMatch(MatchId),
}

/// Como um [`GameSession::match_step`] terminou.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MatchStepOutcome {
    /// O dia continua aberto; `eventos` sao os lances novos de todos os jogos.
    Pausa {
        motivo: MatchPause,
        eventos: Vec<GameEventKind>,
    },
    /// Todas as partidas acabaram e o dia fechou: [`AdvanceOutcome::DiaFechado`]
    /// ou [`AdvanceOutcome::Para`].
    Fechado(AdvanceOutcome),
}

impl AdvanceOutcome {
    /// Os eventos e o `autosave_devido` de um dia fechado;
    /// [`EngineError::Bloqueado`] se o avanco foi barrado.
    pub fn fechado(self) -> Result<(Vec<GameEvent>, bool), EngineError> {
        match self {
            Self::DiaFechado {
                eventos,
                autosave_devido,
            } => Ok((eventos, autosave_devido)),
            Self::Para {
                eventos,
                autosave_devido,
                ..
            } => Ok((eventos, autosave_devido)),
            Self::Bloqueado(ids) => Err(EngineError::Bloqueado(ids)),
            Self::PreMatch(_) => Err(EngineError::MatchInProgress),
        }
    }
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

/// Como [`GameSession::no_lugar`] desfaz um passo que falhou, se o log ja
/// tem base.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Desfazer {
    /// Copia o mundo antes (acoes raras do usuario).
    Copia,
    /// Sem copia; em erro, replay do log (o dia comum).
    Replay,
}

#[derive(Debug)]
pub struct GameSession {
    state: SimState,
    /// Entradas desde o ultimo autosave; fora do `SimState`. O `base` dele
    /// fica sempre `None` aqui: a base viva e [`Self::base`].
    log: ReplayLog,
    /// O `.uaifoot` (com o log vazio) do estado em que o log abriu, ou do
    /// estado atual enquanto o log esta vazio: o desfazer por replay e o save
    /// com log partem dele. Comprimido, e o proprio save do autosave ou do
    /// arquivo aberto (custo zero); antes ficava um `SimState` inteiro vivo,
    /// que dobrava a memoria e custava uma copia no primeiro dia apos cada
    /// save. `None` ate a primeira entrada de uma sessao nunca gravada.
    base: Option<Vec<u8>>,
    /// O ultimo dia jogado ao vivo, ja encerrado, para o pos-jogo; fora do
    /// `SimState` e descartado no proximo avanco.
    ultimo_dia: Option<Box<DiaAberto>>,
    /// A confianca `[torcida, diretoria]` do usuario antes de fechar o
    /// `ultimo_dia`: o pos-jogo mostra a diferenca. Fora do `SimState`.
    confianca_antes: Option<[u8; 2]>,
}

impl GameSession {
    /// Sessao com o log vazio.
    pub fn from_sim_state(state: SimState) -> Self {
        let log = ReplayLog::default();
        Self {
            state,
            log,
            base: None,
            ultimo_dia: None,
            confianca_antes: None,
        }
    }

    pub fn sim_state(&self) -> &SimState {
        &self.state
    }

    /// As entradas mutantes aceitas desde o ultimo autosave.
    pub fn replay_entries(&self) -> &[ReplayEntry] {
        &self.log.entries
    }

    /// Log de replay completo da sessao, com a base decodificada se ha
    /// entradas (o save com log e o [`replay`] partem dele).
    pub fn replay_log(&self) -> Result<ReplayLog, EngineError> {
        if self.log.entries.is_empty() {
            return Ok(ReplayLog::default());
        }
        Ok(ReplayLog {
            base: Some(self.estado_da_base()?),
            entries: self.log.entries.clone(),
        })
    }

    /// O estado em que o log abriu, decodificado de [`Self::base`].
    fn estado_da_base(&self) -> Result<SimState, EngineError> {
        let bytes = self.base.as_deref().ok_or(EngineError::ReplayDivergente)?;
        Ok(uaifoot_save::decode(bytes)?.state)
    }

    /// Antes de uma entrada: com o log vazio e sem save do estado atual,
    /// codifica-o como base (so em sessao nunca gravada; o host grava ao
    /// criar e ao abrir, e ai a base ja e o save).
    fn abrir_log(&mut self) -> Result<(), EngineError> {
        if self.log.entries.is_empty() && self.base.is_none() {
            self.base = Some(uaifoot_save::encode_state(
                &self.state,
                &ReplayLog::default(),
                env!("CARGO_PKG_VERSION"),
            )?);
        }
        Ok(())
    }

    /// As partidas abertas do dia, se ha um [`AdvanceOutcome::PreMatch`] em curso.
    pub fn dia_aberto(&self) -> Option<&DiaAberto> {
        self.state.world.dia_aberto.as_deref()
    }

    /// O ultimo dia ao vivo desta sessao, depois de fechado e antes do proximo
    /// avanco.
    pub fn dia_encerrado(&self) -> Option<&DiaAberto> {
        self.ultimo_dia.as_deref()
    }

    /// A confianca `[torcida, diretoria]` do contrato de clube do usuario antes
    /// do fechamento do [`Self::dia_encerrado`]; `None` sem contrato de clube.
    pub fn confianca_antes_do_jogo(&self) -> Option<[u8; 2]> {
        self.confianca_antes
    }

    /// O dia aberto enquanto a bola nao rolou: o pre-jogo.
    pub fn pre_jogo(&self) -> Option<&DiaAberto> {
        self.dia_aberto().filter(|d| {
            d.passos == 0
                && d.do_usuario()
                    .and_then(|s| s.usuario.as_ref())
                    .is_none_or(|u| u.pendente.is_none() && u.decisoes.is_empty())
        })
    }

    /// O apito inicial: joga o primeiro passo do dia aberto no pre-jogo. Recusa
    /// com [`EngineError::InvalidLineup`] se a escalacao definida pelo usuario
    /// tem titular que nao pode jogar.
    pub fn iniciar_partida(&mut self) -> Result<MatchStepOutcome, EngineError> {
        if self.pre_jogo().is_none() {
            return Err(match self.dia_aberto() {
                Some(_) => EngineError::MatchInProgress,
                None => EngineError::NoOpenMatch,
            });
        }
        self.exigir_escalacao()?;
        self.match_step(MatchStepUntil::Minutes(1))
    }

    /// No pre-jogo, recusa a escalacao definida que impede o apito: titular
    /// impedido ou trava de posicao.
    pub(crate) fn exigir_escalacao(&self) -> Result<(), EngineError> {
        if let Some(dia) = self.pre_jogo()
            && let Some((_, impedidos)) = escalacao_bloqueada(&self.state.world, dia)?
            && let Some(&(_, motivo)) = impedidos.first()
        {
            return Err(EngineError::InvalidLineup(motivo_do_bloqueio(motivo)));
        }
        // goleiro na linha ou linha no gol com alternativa (regra de posicao)
        if let Some(dia) = self.pre_jogo()
            && let Some(motivo) = trava_de_posicao(&self.state.world, dia)?
        {
            return Err(EngineError::InvalidLineup(motivo));
        }
        Ok(())
    }

    /// Enfileira um comando do usuario, consumido no proximo [`Self::advance`].
    /// Um [`UserCommand::AoVivo`] vale na hora, no minuto atual da partida
    /// aberta; com ela aberta, so ele e aceito (o pos-jogo pode invalidar o que
    /// entrasse na fila), alem de [`UserCommand::DefinirEscalacao`] no
    /// pre-jogo, que vale na hora e reinscreve as partidas do dia.
    pub fn send(&mut self, comando: UserCommand) -> Result<(), EngineError> {
        let stamp = self.stamp();
        if let UserCommand::DefinirEscalacao { clube, escalacao } = &comando
            && let Some(dia) = self.pre_jogo()
        {
            let escrita = Command::DefinirEscalacao {
                clube: *clube,
                escalacao: escalacao.clone(),
            };
            let (partida, eventos) = (dia.partida, dia.eventos_do_dia.clone());
            // reabrir o dia nao desfaz a camisa ja escolhida
            let camisa = dia.camisa_do_usuario();
            let seed = self.state.opcoes_fixas.seed;
            self.abrir_log()?;
            // acao rara do usuario: com copia, para um erro nunca custar o
            // replay do log inteiro (que pode ser de meses, ~150 ms por dia)
            self.no_lugar(Desfazer::Copia, |world| {
                apply(world, escrita)?;
                let dia = DiaAberto::abrir(world, seed, partida, eventos)?
                    .ok_or(EngineError::InvalidLineup(
                        "a partida nao comeca com esta escalacao",
                    ))?
                    .com_camisa(world, camisa)?;
                Ok(apply(world, Command::GravarDiaAberto(Some(Box::new(dia))))?)
            })?;
            self.commit(stamp, ReplayAction::Send(comando));
            return Ok(());
        }
        self.abrir_log()?;
        let escrita = match &comando {
            UserCommand::AoVivo(_) if self.dia_aberto().is_none() => {
                return Err(EngineError::NoOpenMatch);
            }
            UserCommand::AoVivo(c) => self.intervencao(c.clone()),
            _ if self.dia_aberto().is_some() => return Err(EngineError::MatchInProgress),
            // story 8-4: observar nao espera o dia; vale na hora
            UserCommand::Clube(PedidoClube::AlternarObservado { jogador }) => {
                Command::Gestao(ComandoGestao::AlternarObservado { jogador: *jogador })
            }
            _ => Command::Enqueue(comando.clone()),
        };
        apply(&mut self.state.world, escrita)?;
        self.record(stamp, ReplayAction::Send(comando));
        Ok(())
    }

    /// Carimbo de uma entrada recebida agora.
    fn stamp(&self) -> ReplayStamp {
        // entre dois `advance` a entrada vale a partir da primeira etapa; com a
        // partida aberta, no passo atual do `MatchDay`
        let (etapa, minuto) = match self.dia_aberto() {
            Some(dia) => (Stage::MatchDay, dia.passos),
            None => (Stage::ComandosDoUsuario, 0),
        };
        ReplayStamp {
            data: self.state.world.data,
            etapa,
            minuto,
        }
    }

    fn intervencao(&self, comando: ComandoAoVivo) -> Command {
        Command::Intervir {
            seed: self.state.opcoes_fixas.seed,
            comando,
        }
    }

    /// Roda `passo` direto no mundo da sessao. Garantia: **em erro o estado e
    /// o de antes da entrada.** A volta vem de uma copia do mundo
    /// ([`Desfazer::Copia`]) ou do replay do log a partir de [`Self::base`]
    /// ([`Desfazer::Replay`]: so o `advance` e o fim do dia ao vivo, onde a
    /// copia diaria do mundo era ~30% do dia). O replay refaz entradas ja
    /// aceitas sobre a mesma base e e deterministico; se mesmo assim falhar
    /// (bug de determinismo), a sessao volta a base, que e o estado do ultimo
    /// save, com o log vazio, e o erro e [`EngineError::DesfazerPeloSave`]:
    /// nunca fica um estado pela metade. Chamado depois de [`Self::abrir_log`].
    fn no_lugar<T>(
        &mut self,
        desfazer: Desfazer,
        passo: impl FnOnce(&mut World) -> Result<T, EngineError>,
    ) -> Result<T, EngineError> {
        let reserva = (desfazer == Desfazer::Copia).then(|| self.state.world.clone());
        let feito = passo(&mut self.state.world);
        if feito.is_err() {
            match reserva {
                Some(world) => self.state.world = world,
                None => self.reaplicar_log()?,
            }
        }
        feito
    }

    /// Refaz o estado pelo replay do log desde [`Self::base`]. Se o replay
    /// falhar, volta a base com o log vazio.
    fn reaplicar_log(&mut self) -> Result<(), EngineError> {
        let base = self.estado_da_base()?;
        let entries = self.log.entries.clone();
        match reaplicar(base, self.base.clone(), entries) {
            Ok(refeita) => {
                self.state = refeita.state;
                Ok(())
            }
            Err(causa) => {
                self.state = self.estado_da_base()?;
                self.log.entries.clear();
                self.ultimo_dia = None;
                Err(EngineError::DesfazerPeloSave(Box::new(causa)))
            }
        }
    }

    /// So entradas aceitas entram no log.
    fn record(&mut self, stamp: ReplayStamp, action: ReplayAction) {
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
            campo_neutro: false,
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

    /// Simula um dia. No dia de jogo do usuario para antes do `MatchDay` com
    /// [`AdvanceOutcome::PreMatch`]; enquanto ele estiver aberto, devolve o mesmo
    /// sem mudar nada. Em caso de erro o estado nao muda.
    pub fn advance(&mut self) -> Result<AdvanceOutcome, EngineError> {
        if let Some(dia) = self.dia_aberto() {
            return Ok(AdvanceOutcome::PreMatch(dia.partida));
        }
        // antes de qualquer etapa: pendencia urgente nao deixa simular nada
        let bloqueio = self.state.world.inbox_bloqueante();
        if !bloqueio.is_empty() {
            return Ok(AdvanceOutcome::Bloqueado(bloqueio));
        }
        let stamp = self.stamp();
        self.abrir_log()?;
        let seed = self.state.opcoes_fixas.seed;
        // o dia e atomico por `no_lugar`: em erro o estado volta ao de antes
        let dia = self.no_lugar(Desfazer::Replay, |world| {
            let mut eventos = Vec::new();
            let (antes, depois) = Stage::ALL.split_at(1);
            rodar(seed, world, antes, &mut eventos)?;
            if let Some(partida) = partida_ao_vivo(world, world.data)
                && let Some(dia) = DiaAberto::abrir(world, seed, partida, eventos.clone())?
            {
                apply(world, Command::GravarDiaAberto(Some(Box::new(dia))))?;
                return Ok(Err(partida));
            }
            rodar(seed, world, depois, &mut eventos)?;
            close_day(world, &eventos)?;
            Ok(Ok(eventos))
        })?;
        match dia {
            Err(partida) => {
                self.commit(stamp, ReplayAction::Advance);
                Ok(AdvanceOutcome::PreMatch(partida))
            }
            Ok(eventos) => Ok(self.fechar(eventos, stamp, ReplayAction::Advance)),
        }
    }

    /// Avanca juntas as partidas do dia aberto ate `until`, parando antes no
    /// intervalo e numa lesao do usuario. Acabadas todas, roda o resto do dia.
    /// Em caso de erro o estado nao muda.
    pub fn match_step(&mut self, until: MatchStepUntil) -> Result<MatchStepOutcome, EngineError> {
        let mut dia = self.dia_aberto().ok_or(EngineError::NoOpenMatch)?.clone();
        // nada a jogar: nao entra no log
        if until == MatchStepUntil::Minutes(0) {
            return Ok(MatchStepOutcome::Pausa {
                motivo: MatchPause::Passos,
                eventos: Vec::new(),
            });
        }
        let seed = self.state.opcoes_fixas.seed;
        let stamp = self.stamp();
        let mut eventos = Vec::new();
        let mut restam = match until {
            MatchStepUntil::Minutes(n) => Some(n),
            MatchStepUntil::End => None,
        };
        let mut motivo = MatchPause::Passos;
        while !dia.encerrado() && restam != Some(0) {
            let (novo, lances, pausa) = dia.passo(&self.state.world, seed);
            dia = novo;
            eventos.extend(lances);
            restam = restam.map(|n| n - 1);
            if let Some(pausa) = pausa {
                motivo = pausa;
                break;
            }
        }
        let acabou = dia.encerrado();
        let do_dia = dia.eventos_do_dia.clone();
        let final_do_dia = acabou.then(|| Box::new(dia.clone()));
        let gravar = Command::GravarDiaAberto(Some(Box::new(dia)));
        let action = ReplayAction::MatchStep(until);
        self.abrir_log()?;
        if !acabou {
            apply(&mut self.state.world, gravar)?;
            self.record(stamp, action);
            return Ok(MatchStepOutcome::Pausa { motivo, eventos });
        }
        let confianca = crate::views::partida_extras::confianca_do_usuario(&self.state.world);
        let do_dia = self.no_lugar(Desfazer::Replay, |world| {
            apply(world, gravar)?;
            let mut do_dia = do_dia;
            rodar(seed, world, &Stage::ALL[1..], &mut do_dia)?;
            close_day(world, &do_dia)?;
            Ok(do_dia)
        })?;
        let fim = self.fechar(do_dia, stamp, action);
        self.ultimo_dia = final_do_dia;
        self.confianca_antes = confianca;
        Ok(MatchStepOutcome::Fechado(fim))
    }

    /// Leva o dia aberto ate o fim sem intervir (a politica padrao responde as
    /// pausas) e o fecha.
    pub fn pular_partida(&mut self) -> Result<AdvanceOutcome, EngineError> {
        loop {
            if let MatchStepOutcome::Fechado(fim) = self.match_step(MatchStepUntil::End)? {
                return Ok(fim);
            }
        }
    }

    /// Anota a entrada que mudou o estado no lugar.
    fn commit(&mut self, stamp: ReplayStamp, action: ReplayAction) {
        if matches!(action, ReplayAction::Advance) {
            self.ultimo_dia = None;
        }
        self.record(stamp, action);
    }

    /// Anota o dia ja simulado e fechado no lugar e classifica o resultado.
    fn fechar(
        &mut self,
        eventos: Vec<GameEvent>,
        stamp: ReplayStamp,
        action: ReplayAction,
    ) -> AdvanceOutcome {
        let world = &self.state.world;
        let autosave_devido = world.dias_desde_autosave >= u32::from(world.opcoes.autosave_dias);
        self.commit(stamp, action);
        // o dia ja esta fechado por inteiro: so agora o interruptor para o avanco
        let interruptor = eventos
            .iter()
            .find(|e| e.priority == EventPriority::Interrompe)
            .copied();
        match interruptor {
            Some(interruptor) => AdvanceOutcome::Para {
                interruptor,
                eventos,
                autosave_devido,
            },
            None => AdvanceOutcome::DiaFechado {
                eventos,
                autosave_devido,
            },
        }
    }

    /// Zera o contador do autosave e o log de replay e entrega os bytes a
    /// `gravar`. Se a gravacao falhar, nada muda e o autosave continua devido.
    pub fn autosave<E: From<EngineError>>(
        &mut self,
        gravar: impl FnOnce(&[u8]) -> Result<(), E>,
    ) -> Result<(), E> {
        self.sem_partida_aberta()?;
        let anterior = self.state.world.dias_desde_autosave;
        apply(&mut self.state.world, Command::ZerarDiasDesdeAutosave).map_err(EngineError::from)?;
        let log = std::mem::take(&mut self.log);
        let gravado = self
            .save()
            .map_err(E::from)
            .and_then(|b| gravar(&b).map(|()| b));
        match gravado {
            // o que foi gravado e a base do proximo log
            Ok(bytes) => {
                self.base = Some(bytes);
                Ok(())
            }
            Err(e) => {
                self.state.world.dias_desde_autosave = anterior;
                self.log = log;
                Err(e)
            }
        }
    }

    /// Como [`Self::autosave`], mas entrega estado e log ao host em vez de
    /// codificar: a compressao e a gravacao rodam fora da thread do motor.
    // ponytail: se a gravacao falhar o contador e o log ja foram zerados (o proximo
    // autosave sai no proximo intervalo); desfazer exige reconciliar o log novo
    pub fn autosave_snapshot(&mut self) -> Result<(SimState, ReplayLog), EngineError> {
        self.sem_partida_aberta()?;
        let log = self.replay_log()?;
        apply(&mut self.state.world, Command::ZerarDiasDesdeAutosave)?;
        self.log = ReplayLog::default();
        // o estado novo nao foi codificado aqui: a proxima entrada codifica
        self.base = None;
        Ok((self.state.clone(), log))
    }

    /// `blake3(postcard(SimState))`.
    pub fn content_hash(&self) -> Result<[u8; 32], EngineError> {
        Ok(uaifoot_save::compute_content_hash(&self.state)?)
    }

    fn sem_partida_aberta(&self) -> Result<(), EngineError> {
        match self.dia_aberto() {
            Some(_) => Err(EngineError::MatchInProgress),
            None => Ok(()),
        }
    }

    /// Bytes do `.uaifoot`, com o log de replay; nao muda o estado. Recusado com
    /// partida aberta.
    pub fn save(&self) -> Result<Vec<u8>, EngineError> {
        self.sem_partida_aberta()?;
        Ok(uaifoot_save::encode_state(
            &self.state,
            &self.replay_log()?,
            env!("CARGO_PKG_VERSION"),
        )?)
    }
}

/// Diferenca minima de forca media do XI titular entre favorito e azarao, em
/// pontos-base (`1_000` bps = `10` pontos inteiros).
pub const CALIBRATION_MIN_XI_DIFF_BPS: u32 = 1_000;

/// Diferenca maxima de forca media do XI titular para considerar um confronto
/// equilibrado na bateria com mando (`300` bps = `3` pontos inteiros).
const CALIBRATION_BALANCED_MAX_DIFF_BPS: u32 = 300;

/// Faixas de calibragem do motor em pontos-base inteiros (`10_000` = `100%`)
/// e centesimos de gol (`300` = `3,00` gols/jogo).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CalibrationBands {
    pub fav_win_bp: (u16, u16),
    pub draw_bp: (u16, u16),
    pub underdog_win_bp: (u16, u16),
    pub goals_per_match_centi: (u16, u16),
    pub home_win_bp: (u16, u16),
}

impl Default for CalibrationBands {
    fn default() -> Self {
        Self {
            fav_win_bp: (5_500, 6_000),
            draw_bp: (1_700, 2_300),
            underdog_win_bp: (2_000, 2_500),
            goals_per_match_centi: (280, 330),
            home_win_bp: (4_200, 4_800),
        }
    }
}

/// Metrica avaliada na calibragem estatistica.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CalibrationMetric {
    FavWinBp,
    DrawBp,
    UnderdogWinBp,
    GoalsPerMatchCenti,
    HomeWinBp,
}

/// Uma metrica fora da banda configurada.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CalibrationViolation {
    pub metric: CalibrationMetric,
    pub actual: u16,
    pub expected: (u16, u16),
}

/// Resultado agregado de uma bateria de calibragem, em inteiros (pontos-base e
/// centesimos de gol).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CalibrationReport {
    pub total_matches: u32,
    pub favorite_pairs: usize,
    pub home_pairs: usize,
    pub fav_wins: u32,
    pub draws: u32,
    pub underdog_wins: u32,
    pub total_goals: u64,
    pub home_wins: u32,
    pub home_draws: u32,
    pub away_wins: u32,
    pub home_total_goals: u64,
    pub fav_win_bp: u16,
    pub draw_bp: u16,
    pub underdog_win_bp: u16,
    pub goals_per_match_centi: u16,
    pub home_win_bp: u16,
    pub home_goals_per_match_centi: u16,
}

impl CalibrationReport {
    /// Lista todas as metricas fora das bandas configuradas.
    pub fn violations(&self, bands: &CalibrationBands) -> Vec<CalibrationViolation> {
        let checks = [
            (
                CalibrationMetric::FavWinBp,
                self.fav_win_bp,
                bands.fav_win_bp,
            ),
            (CalibrationMetric::DrawBp, self.draw_bp, bands.draw_bp),
            (
                CalibrationMetric::UnderdogWinBp,
                self.underdog_win_bp,
                bands.underdog_win_bp,
            ),
            (
                CalibrationMetric::GoalsPerMatchCenti,
                self.goals_per_match_centi,
                bands.goals_per_match_centi,
            ),
            (
                CalibrationMetric::HomeWinBp,
                self.home_win_bp,
                bands.home_win_bp,
            ),
        ];
        checks
            .into_iter()
            .filter(|&(_, actual, (min, max))| actual < min || actual > max)
            .map(|(metric, actual, expected)| CalibrationViolation {
                metric,
                actual,
                expected,
            })
            .collect()
    }
}

/// Executa um lote sincrono e deterministico de partidas usando
/// `par_map_sorted`. Cada partida usa sua propria stream `SeedTree` indexada
/// por `MatchInput::partida`.
pub fn simulate_match_batch(
    world: &World,
    inputs: &[MatchInput],
    seed: u64,
) -> Result<Vec<MatchResult>, EngineError> {
    let results = par_map_sorted(inputs, |input| simular(world, input, seed).map(|r| r.0));
    results
        .into_iter()
        .map(|r| r.map_err(EngineError::from))
        .collect()
}

fn xi_strength_bps(world: &World, lineup: &Lineup) -> Result<u32, EngineError> {
    let mut soma = 0u32;
    for &(posicao, id) in &lineup.titulares {
        let p = world.jogadores.get(id)?;
        soma += u32::from(forca_efetiva_posicao(p, posicao, &world.regras_jogadores));
    }
    Ok(soma / lineup.titulares.len().max(1) as u32)
}

fn rate_bp(count: u32, total: u32) -> u16 {
    let total = u64::from(total.max(1));
    let rounded = (u64::from(count) * 10_000 + total / 2) / total;
    rounded.min(10_000) as u16
}

fn goals_centi(goals: u64, total: u32) -> u16 {
    let total = u64::from(total.max(1));
    let rounded = (goals.saturating_mul(100) + total / 2) / total;
    rounded.min(u64::from(u16::MAX)) as u16
}

impl GameSession {
    /// Roda uma bateria estatistica deterministica com `n` jogos em campo
    /// neutro (`favorito x azarao` com diferenca de XI titular `>= 10` pontos
    /// inteiros) e `n` jogos equilibrados com mando de campo.
    pub fn calibrate(&self, n: u32, regras: &str) -> Result<CalibrationReport, EngineError> {
        if n == 0 {
            return Err(EngineError::CalibrationInvalid(
                "amostra (--n) deve ser maior que 0".to_owned(),
            ));
        }
        if n > u32::MAX / 2 {
            return Err(EngineError::CalibrationInvalid(format!(
                "amostra (--n) deve ser no maximo {}",
                u32::MAX / 2
            )));
        }
        let world = &self.state.world;
        let seed = self.state.opcoes_fixas.seed;
        let conjunto = world.conjunto(regras)?;

        let mut clubs: Vec<(ClubId, Lineup, u32)> = Vec::new();
        for (club_id, _) in world.clubes.iter() {
            let lineup = escalar(world, club_id, conjunto)?;
            let strength = xi_strength_bps(world, &lineup)?;
            clubs.push((club_id, lineup, strength));
        }

        let mut favorite_pairs: Vec<(usize, usize)> = Vec::new();
        for fav in 0..clubs.len() {
            for aza in 0..clubs.len() {
                if fav != aza && clubs[fav].2 >= clubs[aza].2 + CALIBRATION_MIN_XI_DIFF_BPS {
                    favorite_pairs.push((fav, aza));
                }
            }
        }
        if favorite_pairs.is_empty() {
            return Err(EngineError::CalibrationInvalid(
                "o pack nao possui pares favorito x azarao com diferenca de XI >= 10 pontos"
                    .to_owned(),
            ));
        }

        let mut home_pairs: Vec<(usize, usize)> = Vec::new();
        for home in 0..clubs.len() {
            for away in 0..clubs.len() {
                if home != away
                    && clubs[home].2.abs_diff(clubs[away].2) <= CALIBRATION_BALANCED_MAX_DIFF_BPS
                {
                    home_pairs.push((home, away));
                }
            }
        }
        if home_pairs.is_empty() {
            for home in 0..clubs.len() {
                for away in 0..clubs.len() {
                    if home != away {
                        home_pairs.push((home, away));
                    }
                }
            }
        }
        if home_pairs.is_empty() {
            return Err(EngineError::CalibrationInvalid(
                "o pack precisa de ao menos 2 clubes para a bateria com mando".to_owned(),
            ));
        }

        let build_inputs = |pairs: &[(usize, usize)], id_offset: u32, campo_neutro: bool| {
            (0..n)
                .map(|i| {
                    let (a, b) = pairs[i as usize % pairs.len()];
                    let partida = MatchId(id_offset.saturating_add(i));
                    MatchInput {
                        partida,
                        data: world.data,
                        tipo: TipoPartida::Liga,
                        mandante: clubs[a].1.clone(),
                        visitante: clubs[b].1.clone(),
                        caos: world.opcoes.caos,
                        regras: regras.to_owned(),
                        limite_trocas: LimiteTrocas::Oficial,
                        arbitro: escalar_arbitro(world, seed, None, world.data, partida).ok(),
                        competicao: None,
                        tiebreak: TiebreakMode::None,
                        prior_aggregate: None,
                        campo_neutro,
                    }
                })
                .collect::<Vec<_>>()
        };

        let neutral_inputs = build_inputs(&favorite_pairs, 0, true);
        let neutral_results = simulate_match_batch(world, &neutral_inputs, seed)?;

        let home_inputs = build_inputs(&home_pairs, n, false);
        let home_results = simulate_match_batch(world, &home_inputs, seed)?;

        let (mut fav_wins, mut draws, mut underdog_wins, mut total_goals) =
            (0u32, 0u32, 0u32, 0u64);
        for r in neutral_results {
            match r.gols_mandante.cmp(&r.gols_visitante) {
                std::cmp::Ordering::Greater => fav_wins += 1,
                std::cmp::Ordering::Equal => draws += 1,
                std::cmp::Ordering::Less => underdog_wins += 1,
            }
            total_goals += u64::from(r.gols_mandante) + u64::from(r.gols_visitante);
        }

        let (mut home_wins, mut home_draws, mut away_wins, mut home_total_goals) =
            (0u32, 0u32, 0u32, 0u64);
        for r in home_results {
            match r.gols_mandante.cmp(&r.gols_visitante) {
                std::cmp::Ordering::Greater => home_wins += 1,
                std::cmp::Ordering::Equal => home_draws += 1,
                std::cmp::Ordering::Less => away_wins += 1,
            }
            home_total_goals += u64::from(r.gols_mandante) + u64::from(r.gols_visitante);
        }

        Ok(CalibrationReport {
            total_matches: n,
            favorite_pairs: favorite_pairs.len(),
            home_pairs: home_pairs.len(),
            fav_wins,
            draws,
            underdog_wins,
            total_goals,
            home_wins,
            home_draws,
            away_wins,
            home_total_goals,
            fav_win_bp: rate_bp(fav_wins, n),
            draw_bp: rate_bp(draws, n),
            underdog_win_bp: rate_bp(underdog_wins, n),
            goals_per_match_centi: goals_centi(total_goals, n),
            home_win_bp: rate_bp(home_wins, n),
            home_goals_per_match_centi: goals_centi(home_total_goals, n),
        })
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

/// Como [`new_game`], mais o tecnico do usuario criado da `ficha` com as
/// regras do conjunto `regras`. Ficha invalida (`CoreError::Ficha`) recusa tudo:
/// nenhum jogo e devolvido.
pub fn new_game_com_ficha(
    pack_bytes: &[u8],
    seed: u64,
    opcoes_fixas: FixedSaveOptions,
    regras: &str,
    ficha: FichaDto,
) -> Result<GameSession, EngineError> {
    new_game_com_dificuldade(
        pack_bytes,
        seed,
        opcoes_fixas,
        regras,
        ficha,
        DifficultyPreset::Classico,
    )
}

/// Como [`new_game_com_ficha`], com o preset de dificuldade aplicado a todos os
/// [`RuleSet`](uaifoot_core::rules::RuleSet) embutidos antes do dia 0 (FR-43).
/// [`DifficultyPreset::Classico`] nao muda nada.
pub fn new_game_com_dificuldade(
    pack_bytes: &[u8],
    seed: u64,
    opcoes_fixas: FixedSaveOptions,
    regras: &str,
    ficha: FichaDto,
    dificuldade: DifficultyPreset,
) -> Result<GameSession, EngineError> {
    new_game_recortado(
        pack_bytes,
        seed,
        opcoes_fixas,
        regras,
        ficha,
        dificuldade,
        &uaifoot_core::Recorte::default(),
    )
}

/// Como [`new_game_com_dificuldade`], so com os paises ativos e os grupos de
/// competicoes ligados do `recorte` (Story 18.1, FR-51).
pub fn new_game_recortado(
    pack_bytes: &[u8],
    seed: u64,
    opcoes_fixas: FixedSaveOptions,
    regras: &str,
    ficha: FichaDto,
    dificuldade: DifficultyPreset,
    recorte: &uaifoot_core::Recorte,
) -> Result<GameSession, EngineError> {
    let pack = uaifoot_pack::load_reader(pack_bytes)?;
    new_game_do_pack(
        pack,
        seed,
        opcoes_fixas,
        regras,
        ficha,
        dificuldade,
        recorte,
    )
}

/// Como [`new_game_recortado`], com o pack ja lido por [`crate::abrir_pack`]:
/// o host nao precisa ter o `.uaipack` inteiro na memoria.
pub fn new_game_do_pack(
    pack: uaifoot_pack::Pack,
    seed: u64,
    opcoes_fixas: FixedSaveOptions,
    regras: &str,
    ficha: FichaDto,
    dificuldade: DifficultyPreset,
    recorte: &uaifoot_core::Recorte,
) -> Result<GameSession, EngineError> {
    let mut state = uaifoot_pack::instantiate_pack(pack, seed, opcoes_fixas, recorte)?;
    let d = dificuldade.dificuldade();
    for conjunto in state.world.regras.values_mut() {
        conjunto.aplicar_dificuldade(d);
    }
    apply(
        &mut state.world,
        Command::CriarTecnico {
            regras: regras.to_owned(),
            ficha: Box::new(ficha),
        },
    )?;
    Ok(GameSession::from_sim_state(state))
}

/// O unico laco multi-dia; para num [`AdvanceOutcome::Bloqueado`], num
/// [`AdvanceOutcome::PreMatch`] ou, com o dia
/// fechado, num [`AdvanceOutcome::Para`] (depois de avisar `progresso`). Chama `progresso` depois de cada dia; um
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
        // nem barrado nem em pre-jogo o dia fecha
        let aberto = matches!(
            resultado,
            AdvanceOutcome::Bloqueado(_) | AdvanceOutcome::PreMatch(_)
        );
        dias_concluidos += u32::from(!aberto);
        let passo = Progresso {
            data: session.state.world.data,
            dias_concluidos,
            resultado,
        };
        let para = matches!(passo.resultado, AdvanceOutcome::Para { .. });
        if progresso(passo).is_break() || aberto || para {
            break;
        }
    }
    Ok(dias_concluidos)
}

/// Roda as `etapas` do dia no `world` com a seed do save.
fn rodar(
    seed: u64,
    world: &mut World,
    etapas: &[Stage],
    eventos: &mut Vec<GameEvent>,
) -> Result<(), EngineError> {
    let partidas = MatchDay { seed };
    let abertura = AberturaDeLigas { seed };
    let virada = Virada { seed };
    let carreira = Career { seed };
    let treinos = uaifoot_core::Treinos { seed };
    let mercado = uaifoot_core::MercadoDia { seed };
    let pos_jogo = PostMatch { seed };
    let financas = uaifoot_core::gestao::financas::Financas { seed };
    let encerramento = uaifoot_core::EncerramentoDeCompeticoes { seed };
    let systems = default_systems(
        &partidas,
        &abertura,
        &virada,
        &carreira,
        &treinos,
        &mercado,
        &pos_jogo,
        &financas,
        &encerramento,
    );
    Ok(run_stages(world, &systems, etapas, eventos)?)
}

/// Retoma um jogo dos bytes de um save, sem o pack. O log continua de onde
/// parou. Opcao invalida, gravada ou na fila, e recusada.
pub fn load(save_bytes: &[u8]) -> Result<GameSession, EngineError> {
    let save = uaifoot_save::decode(save_bytes)?;
    check_options(&save.state.world)?;
    // a base viva e o save comprimido: o proprio arquivo se o log esta vazio
    let base = match save.log.base {
        None => save_bytes.to_vec(),
        Some(base) => {
            uaifoot_save::encode_state(&base, &ReplayLog::default(), env!("CARGO_PKG_VERSION"))?
        }
    };
    let log = ReplayLog {
        base: None,
        entries: save.log.entries,
    };
    Ok(GameSession {
        state: save.state,
        log,
        base: Some(base),
        ultimo_dia: None,
        confianca_antes: None,
    })
}

/// Reproduz um save: parte da base do log (ou do proprio estado, se o log esta
/// vazio) e reaplica as entradas em ordem. Falha se uma entrada nao couber ou se
/// o `content_hash` final nao for o do cabecalho.
pub fn replay(save: SaveFile) -> Result<GameSession, EngineError> {
    let ReplayLog { base, entries } = save.log;
    let base = base.unwrap_or(save.state);
    check_options(&base.world)?;
    let session = reaplicar(base, None, entries)?;
    if session.content_hash()? != save.header.content_hash {
        return Err(EngineError::ReplayDivergente);
    }
    Ok(session)
}

/// Reaplica `entries` em ordem sobre `base`: o miolo de [`replay`] e o
/// desfazer de [`GameSession::no_lugar`].
/// `bytes`, se vierem, sao o save de `base` (poupa codifica-la de novo).
fn reaplicar(
    base: SimState,
    bytes: Option<Vec<u8>>,
    entries: Vec<ReplayEntry>,
) -> Result<GameSession, EngineError> {
    let mut session = GameSession::from_sim_state(base);
    session.base = bytes;
    for (indice, entry) in entries.into_iter().enumerate() {
        if entry.stamp != session.stamp() {
            return Err(EngineError::ReplayForaDeOrdem { indice });
        }
        let applied = match entry.action {
            ReplayAction::Send(comando) => session.send(comando),
            ReplayAction::Advance => session.advance().map(drop),
            ReplayAction::MatchStep(until) => session.match_step(until).map(drop),
        };
        applied.map_err(|e| EngineError::ReplayEntrada {
            indice,
            causa: Box::new(e),
        })?;
    }
    Ok(session)
}

/// Um passo da sessao de referencia. As partidas do calendario ja sao jogadas
/// pelos dias avancados; as do usuario, ate o fim sem intervir.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReferenceStep {
    AdvanceDays(u16),
    SendCommand(UserCommand),
    /// Aplica uma intervencao tatica no clube usando a escalacao automatica
    /// atual com a postura escolhida, via `UserCommand::DefinirEscalacao`.
    ApplyTactic {
        clube: ClubId,
        posture: Posture,
    },
    /// Salva, troca a sessao pela carregada dos bytes e avanca `extra_days`.
    SaveLoadContinue {
        extra_days: u16,
    },
    /// Reproduz o log do save atual; falha se o hash divergir.
    VerifyReplayMatchesCurrent,
    /// Avanca ate o pre-jogo do usuario e joga ao vivo, mudando a postura,
    /// trocando um atleta e falando no intervalo.
    LiveMatch,
}

/// A sessao que todas as plataformas executam e cujo hash final o CI compara.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReferenceSessionSpec {
    pub seed: u64,
    /// `Some`: jogo no modo livre, com tecnico do usuario e este clube.
    pub clube: Option<ClubId>,
    pub steps: Vec<ReferenceStep>,
}

impl ReferenceSessionSpec {
    /// Avanco de dias, mudanca de opcao ajustavel, salvar-carregar-continuar
    /// com um comando ainda na fila e replay do log, sobre o pack de
    /// `data/mini`. O autosave nao e exercitado.
    pub fn epic1_default() -> Self {
        use ReferenceStep::{
            AdvanceDays, SaveLoadContinue, SendCommand, VerifyReplayMatchesCurrent,
        };
        Self {
            seed: 42,
            clube: None,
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

    /// Sessao de referencia do Epico 2: avanco de dias, intervencao tatica,
    /// rodada de partidas completas com `PostMatch` e recuperacao diaria,
    /// salvar-carregar-continuar e replay do log, sobre `data/mini`.
    pub fn epic2_default() -> Self {
        use ReferenceStep::{
            AdvanceDays, ApplyTactic, SaveLoadContinue, SendCommand, VerifyReplayMatchesCurrent,
        };
        Self {
            seed: 42,
            clube: None,
            steps: vec![
                AdvanceDays(40),
                // os clubes 0 e 1 da IA vendem um titular na janela de janeiro
                // (o 1 desde a carencia por grupo de posicao), e a escalacao
                // gravada volta a automatica: a tatica nao pesaria
                ApplyTactic {
                    clube: ClubId(2),
                    posture: Posture::Ofensiva,
                },
                SendCommand(UserCommand::DefinirOpcao(OpcaoAjustavel::NivelCaos(50))),
                AdvanceDays(10),
                SendCommand(UserCommand::Registrar { codigo: 1 }),
                SaveLoadContinue { extra_days: 15 },
                VerifyReplayMatchesCurrent,
            ],
        }
    }

    /// A de [`Self::epic2_default`] com o usuario no comando de um clube e uma
    /// partida ao vivo com intervencoes; e o hash que o CI compara entre
    /// plataformas.
    pub fn epic7_live() -> Self {
        let mut spec = Self::epic2_default();
        spec.clube = Some(ClubId(0));
        spec.steps.insert(0, ReferenceStep::LiveMatch);
        spec
    }
}

/// O tecnico das sessoes de referencia com usuario.
pub(crate) fn ficha_de_referencia() -> FichaDto {
    FichaDto {
        nome: "Tecnico de Referencia".to_owned(),
        idade: 45,
        nacionalidade: NationId(0),
        estado_natal: "MG".to_owned(),
        passado: None,
        licenca: Licenca::B,
        estilo: PlayStyle::ToqueCurto,
        formacao_preferida: FormationId("4-3-3".to_owned()),
        pretensoes: Pretensoes {
            salario: Money(5_000_000),
            divisao_minima: 2,
        },
        apresentacao: String::new(),
        selecao_alvo: None,
        atributos: AtributosTecnico {
            tatica: 8,
            leitura_de_jogo: 6,
            motivacao: 5,
            gestao_de_elenco: 4,
            desenvolvimento: 4,
            negociacao: 3,
            lideranca: uaifoot_core::LIDERANCA_INICIAL,
        },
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
        modo: match spec.clube {
            Some(_) => ModoJogo::Livre,
            None => ModoJogo::Carreira,
        },
        selecao_alvo: None,
    };
    let mut session = match spec.clube {
        None => new_game(pack_bytes, spec.seed, opcoes_fixas)?,
        Some(clube) => {
            let ficha = ficha_de_referencia();
            let mut session =
                new_game_com_ficha(pack_bytes, spec.seed, opcoes_fixas, "padrao", ficha)?;
            session.send(UserCommand::EscolherClube { clube })?;
            session
        }
    };
    for step in &spec.steps {
        match step {
            ReferenceStep::AdvanceDays(days) => advance_days(&mut session, *days)?,
            ReferenceStep::SendCommand(comando) => session.send(comando.clone())?,
            ReferenceStep::ApplyTactic { clube, posture } => {
                let mut escalacao = tactics_view(&session.state.world, *clube, "padrao", None)?
                    .automatica
                    .ok_or_else(|| {
                        EngineError::CalibrationInvalid(format!(
                            "clube {} sem escalacao automatica",
                            clube.0
                        ))
                    })?;
                escalacao.posture = *posture;
                session.send(UserCommand::DefinirEscalacao {
                    clube: *clube,
                    escalacao,
                })?;
            }
            ReferenceStep::SaveLoadContinue { extra_days } => {
                session = load(&session.save()?)?;
                advance_days(&mut session, *extra_days)?;
            }
            ReferenceStep::VerifyReplayMatchesCurrent => {
                // o cabecalho leva o hash atual, e `replay` o confere
                replay(uaifoot_save::decode(&session.save()?)?)?;
            }
            ReferenceStep::LiveMatch => play_live(&mut session)?,
        }
    }
    session.content_hash()
}

fn advance_days(session: &mut GameSession, days: u16) -> Result<(), EngineError> {
    let alvo = session.state.world.data.add_days(i32::from(days))?;
    loop {
        run_until(session, ModoAvanco::AteData(alvo), |_| {
            ControlFlow::Continue(())
        })?;
        if session.dia_aberto().is_none() {
            return Ok(());
        }
        session.pular_partida()?;
    }
}

/// O passo [`ReferenceStep::LiveMatch`].
fn play_live(session: &mut GameSession) -> Result<(), EngineError> {
    // um ano sem jogo do usuario e sessao de referencia errada
    for _ in 0..366 {
        match session.advance()? {
            AdvanceOutcome::PreMatch(_) => break,
            AdvanceOutcome::Bloqueado(ids) => return Err(EngineError::Bloqueado(ids)),
            _ => {}
        }
    }
    session.match_step(MatchStepUntil::Minutes(10))?;
    session.send(UserCommand::AoVivo(ComandoAoVivo::Postura(
        Posture::Ofensiva,
    )))?;
    let dia = session.dia_aberto().ok_or(EngineError::NoOpenMatch)?;
    let time = dia
        .do_usuario()
        .and_then(|s| s.usuario.as_ref().map(|u| &s.times[u.lado]))
        .ok_or(EngineError::NoOpenMatch)?;
    if let (Some(sai), Some(entra)) = (time.jogadores.last(), time.banco.last()) {
        let (sai, entra) = (sai.id, entra.id);
        session.send(UserCommand::AoVivo(ComandoAoVivo::Substituir {
            sai,
            entra,
        }))?;
    }
    // ate o intervalo; uma lesao no caminho fica com a politica padrao
    loop {
        match session.match_step(MatchStepUntil::End)? {
            MatchStepOutcome::Pausa {
                motivo: MatchPause::Intervalo,
                ..
            } => break,
            MatchStepOutcome::Pausa { .. } => {}
            MatchStepOutcome::Fechado(_) => return Ok(()),
        }
    }
    session.send(UserCommand::AoVivo(ComandoAoVivo::Prelecao(
        Prelecao::CobrarIntensidade,
    )))?;
    session.pular_partida().map(drop)
}

#[cfg(test)]
#[path = "session_live_tests.rs"]
mod live_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn nominal_report(bands: &CalibrationBands) -> CalibrationReport {
        CalibrationReport {
            total_matches: 10_000,
            favorite_pairs: 3,
            home_pairs: 16,
            fav_wins: 5_700,
            draws: 2_000,
            underdog_wins: 2_300,
            total_goals: 30_500,
            home_wins: 4_500,
            home_draws: 2_300,
            away_wins: 3_200,
            home_total_goals: 30_000,
            fav_win_bp: bands.fav_win_bp.0,
            draw_bp: bands.draw_bp.0,
            underdog_win_bp: bands.underdog_win_bp.0,
            goals_per_match_centi: bands.goals_per_match_centi.0,
            home_win_bp: bands.home_win_bp.0,
            home_goals_per_match_centi: 300,
        }
    }

    #[test]
    fn calibration_violations_respects_inclusive_bounds_and_isolates_each_metric() {
        let bands = CalibrationBands::default();
        assert_eq!(bands.fav_win_bp, (5_500, 6_000));
        assert_eq!(bands.draw_bp, (1_700, 2_300));
        assert_eq!(bands.underdog_win_bp, (2_000, 2_500));
        assert_eq!(bands.goals_per_match_centi, (280, 330));
        assert_eq!(bands.home_win_bp, (4_200, 4_800));

        // limites minimos inclusivos: zero violacoes
        let at_min = nominal_report(&bands);
        assert!(at_min.violations(&bands).is_empty());

        // limites maximos inclusivos: zero violacoes
        let at_max = CalibrationReport {
            fav_win_bp: bands.fav_win_bp.1,
            draw_bp: bands.draw_bp.1,
            underdog_win_bp: bands.underdog_win_bp.1,
            goals_per_match_centi: bands.goals_per_match_centi.1,
            home_win_bp: bands.home_win_bp.1,
            ..at_min.clone()
        };
        assert!(at_max.violations(&bands).is_empty());

        type MetricCase = (
            CalibrationMetric,
            (u16, u16),
            fn(&mut CalibrationReport, u16),
        );
        let cases: [MetricCase; 5] = [
            (CalibrationMetric::FavWinBp, bands.fav_win_bp, |r, v| {
                r.fav_win_bp = v
            }),
            (CalibrationMetric::DrawBp, bands.draw_bp, |r, v| {
                r.draw_bp = v
            }),
            (
                CalibrationMetric::UnderdogWinBp,
                bands.underdog_win_bp,
                |r, v| r.underdog_win_bp = v,
            ),
            (
                CalibrationMetric::GoalsPerMatchCenti,
                bands.goals_per_match_centi,
                |r, v| r.goals_per_match_centi = v,
            ),
            (CalibrationMetric::HomeWinBp, bands.home_win_bp, |r, v| {
                r.home_win_bp = v
            }),
        ];

        for (metric, expected, set) in cases {
            let mut low = at_min.clone();
            set(&mut low, expected.0 - 1);
            assert_eq!(
                low.violations(&bands),
                vec![CalibrationViolation {
                    metric,
                    actual: expected.0 - 1,
                    expected,
                }]
            );

            let mut high = at_min.clone();
            set(&mut high, expected.1 + 1);
            assert_eq!(
                high.violations(&bands),
                vec![CalibrationViolation {
                    metric,
                    actual: expected.1 + 1,
                    expected,
                }]
            );
        }
    }
}

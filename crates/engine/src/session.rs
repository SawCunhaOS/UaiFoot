//! Sessao de jogo: a fachada sincrona sobre o [`SimState`].

use std::ops::ControlFlow;

use uaifoot_core::{
    Command, Date, FixedSaveOptions, GameEvent, SimState, UserCommand, apply, check_options,
    default_systems, run_day,
};
use uaifoot_save::SaveFile;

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
}

impl GameSession {
    pub fn from_sim_state(state: SimState) -> Self {
        Self { state }
    }

    pub fn sim_state(&self) -> &SimState {
        &self.state
    }

    /// Enfileira um comando do usuario, consumido no proximo [`Self::advance`].
    pub fn send(&mut self, comando: UserCommand) -> Result<(), EngineError> {
        apply(&mut self.state.world, Command::Enqueue(comando))?;
        Ok(())
    }

    /// Simula um dia. Em caso de erro o estado nao muda.
    pub fn advance(&mut self) -> Result<AdvanceOutcome, EngineError> {
        // ponytail: copia o mundo inteiro por dia para o dia ser atomico; trocar
        // por desfazer ou arenas copy-on-write se o benchmark do NFR-1 pedir
        let mut world = self.state.world.clone();
        let eventos = run_day(&mut world, &default_systems())?;
        let autosave_devido = world.dias_desde_autosave >= u32::from(world.opcoes.autosave_dias);
        self.state.world = world;
        Ok(AdvanceOutcome::DiaFechado {
            eventos,
            autosave_devido,
        })
    }

    /// Zera o contador do autosave e entrega os bytes a `gravar`. Se a
    /// gravacao falhar, o estado nao muda e o autosave continua devido.
    pub fn autosave<E: From<EngineError>>(
        &mut self,
        gravar: impl FnOnce(&[u8]) -> Result<(), E>,
    ) -> Result<(), E> {
        let anterior = self.state.world.dias_desde_autosave;
        apply(&mut self.state.world, Command::ZerarDiasDesdeAutosave).map_err(EngineError::from)?;
        let gravado = self.save().map_err(E::from).and_then(|b| gravar(&b));
        if gravado.is_err() {
            self.state.world.dias_desde_autosave = anterior;
        }
        gravado
    }

    /// `blake3(postcard(SimState))`.
    pub fn content_hash(&self) -> Result<[u8; 32], EngineError> {
        Ok(uaifoot_save::compute_content_hash(&self.state)?)
    }

    /// Bytes do `.uaifoot`; nao muda o estado.
    pub fn save(&self) -> Result<Vec<u8>, EngineError> {
        // ponytail: copia o estado para montar o `SaveFile`; emprestar se o
        // tempo de save pesar
        let save = SaveFile::new(self.state.clone(), env!("CARGO_PKG_VERSION"))?;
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

/// Retoma um jogo dos bytes de um save, sem o pack. Opcao invalida, gravada ou
/// na fila, e recusada.
pub fn load(save_bytes: &[u8]) -> Result<GameSession, EngineError> {
    let save = uaifoot_save::decode(save_bytes)?;
    check_options(&save.state.world)?;
    Ok(GameSession::from_sim_state(save.state))
}

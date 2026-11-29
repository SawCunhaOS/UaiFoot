//! Sessao de jogo: a fachada sincrona sobre o [`SimState`].

use uaifoot_core::{FixedSaveOptions, SimState};

use crate::EngineError;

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

    /// `blake3(postcard(SimState))`.
    pub fn content_hash(&self) -> Result<[u8; 32], EngineError> {
        Ok(uaifoot_save::compute_content_hash(&self.state)?)
    }

    /// Bytes do save; nao muda o estado.
    pub fn save(&self) -> Result<Vec<u8>, EngineError> {
        Ok(uaifoot_save::encode(&self.state)?)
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

/// Retoma um jogo dos bytes de um save, sem o pack.
pub fn load(save_bytes: &[u8]) -> Result<GameSession, EngineError> {
    Ok(GameSession::from_sim_state(uaifoot_save::decode(
        save_bytes,
    )?))
}

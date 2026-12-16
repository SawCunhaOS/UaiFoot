//! Erro unico do crate.

use thiserror::Error;
use uaifoot_core::{CoreError, InboxItemId};
use uaifoot_pack::PackError;
use uaifoot_save::SaveError;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("jogador nao encontrado: {0}")]
    NotFound(String),
    #[error("clube nao encontrado: {0:?}")]
    ClubNotFound(String),
    #[error(transparent)]
    Pack(#[from] PackError),
    #[error(transparent)]
    Save(#[from] SaveError),
    #[error(transparent)]
    Core(#[from] CoreError),
    #[error("replay: a entrada {indice} tem carimbo diferente do estado reproduzido")]
    ReplayForaDeOrdem { indice: usize },
    #[error("replay: a entrada {indice} foi recusada: {causa}")]
    ReplayEntrada {
        indice: usize,
        causa: Box<EngineError>,
    },
    #[error("replay: o content_hash reproduzido diverge do gravado no save")]
    ReplayDivergente,
    /// O desfazer de um passo que falhou nao fechou pelo replay: a sessao
    /// voltou ao estado do ultimo save, com o log vazio.
    #[error("o desfazer falhou e a sessao voltou ao ultimo save: {0}")]
    DesfazerPeloSave(Box<EngineError>),
    #[error("avanco bloqueado por itens urgentes da caixa de entrada: {0:?}")]
    Bloqueado(Vec<InboxItemId>),
    #[error("estado invalido para a consulta: {0}")]
    InvalidState(String),
    #[error("ha uma partida aberta")]
    MatchInProgress,
    #[error("nao ha partida aberta")]
    NoOpenMatch,
    #[error("escalacao invalida para o apito: {0}")]
    InvalidLineup(&'static str),
    #[error("tatica invalida: {0}")]
    TaticaInvalida(String),
    #[error("calibragem invalida: {0}")]
    CalibrationInvalid(String),
}

/// Por que um save nao abriu, para o modal da tela 85: cada motivo pede uma
/// acao diferente (abrir a copia `.bak`, atualizar o jogo, apontar o pack).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MotivoSaveIlegivel {
    /// O conteudo nao confere (hash, decodificacao, arquivo cortado): a copia
    /// `.bak` pode salvar o jogo.
    Danificado,
    /// Gravado por uma versao mais nova do jogo: atualize o UaiFoot.
    FormatoMaisNovo { formato: u32, suportado: u32 },
    /// Formato antigo que a migracao nao leu.
    FormatoAntigo { formato: u32 },
    /// O save pede outro pack que nao o informado.
    PackDiferente { do_save: String, informado: String },
    /// Nem e um save do UaiFoot (ou passa do tamanho aceito).
    NaoESave,
    /// O conteudo abriu, mas o motor recusou o estado (opcao invalida, replay
    /// que diverge).
    Recusado,
}

impl EngineError {
    /// O motivo da tela 85 para um erro de [`crate::load`] ou do replay;
    /// `None` quando o erro nao e de abrir save.
    pub fn motivo_save(&self) -> Option<MotivoSaveIlegivel> {
        Some(match self {
            Self::Save(e) => match e {
                SaveError::HashDivergente | SaveError::Decodificacao(_) | SaveError::Truncado => {
                    MotivoSaveIlegivel::Danificado
                }
                SaveError::VersaoFutura {
                    encontrada,
                    suportada,
                } => MotivoSaveIlegivel::FormatoMaisNovo {
                    formato: *encontrada,
                    suportado: *suportada,
                },
                SaveError::VersaoIncompativel { encontrada, .. }
                | SaveError::MigracaoFalhou { de: encontrada, .. } => {
                    MotivoSaveIlegivel::FormatoAntigo {
                        formato: *encontrada,
                    }
                }
                SaveError::MagicInvalido
                | SaveError::LimiteExcedido { .. }
                | SaveError::SaveSizeBudgetExceeded { .. } => MotivoSaveIlegivel::NaoESave,
            },
            Self::ReplayDivergente
            | Self::ReplayForaDeOrdem { .. }
            | Self::ReplayEntrada { .. }
            | Self::Core(_) => MotivoSaveIlegivel::Recusado,
            _ => return None,
        })
    }
}

/// [`MotivoSaveIlegivel::PackDiferente`] quando o save aberto pede outro pack.
pub fn conferir_pack_do_save(
    session: &crate::GameSession,
    pack_id: &str,
) -> Result<(), MotivoSaveIlegivel> {
    let do_save = &session.sim_state().opcoes_fixas.pack_id;
    if do_save == pack_id {
        Ok(())
    } else {
        Err(MotivoSaveIlegivel::PackDiferente {
            do_save: do_save.clone(),
            informado: pack_id.to_owned(),
        })
    }
}

/// Por que o autosave nao gravou (tela 84).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MotivoFalhaGravacao {
    /// Disco ou cota do navegador cheios.
    SemEspaco,
    SemPermissao,
    Outro,
}

/// Classifica o erro de [`crate::storage::Storage::write`].
pub fn motivo_falha_gravacao(e: &std::io::Error) -> MotivoFalhaGravacao {
    use std::io::ErrorKind as K;
    match e.kind() {
        K::StorageFull | K::QuotaExceeded => MotivoFalhaGravacao::SemEspaco,
        K::PermissionDenied | K::ReadOnlyFilesystem => MotivoFalhaGravacao::SemPermissao,
        _ => MotivoFalhaGravacao::Outro,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_errors_map_to_the_load_dialog_reasons() {
        let m = |e: SaveError| EngineError::Save(e).motivo_save();
        assert_eq!(
            m(SaveError::HashDivergente),
            Some(MotivoSaveIlegivel::Danificado)
        );
        assert_eq!(m(SaveError::Truncado), Some(MotivoSaveIlegivel::Danificado));
        assert_eq!(
            m(SaveError::VersaoFutura {
                encontrada: 99,
                suportada: 57
            }),
            Some(MotivoSaveIlegivel::FormatoMaisNovo {
                formato: 99,
                suportado: 57
            })
        );
        assert_eq!(
            m(SaveError::MagicInvalido),
            Some(MotivoSaveIlegivel::NaoESave)
        );
        assert_eq!(EngineError::NoOpenMatch.motivo_save(), None);
    }

    #[test]
    fn a_full_disk_is_told_apart_from_other_write_errors() {
        let e = |k| std::io::Error::from(k);
        assert_eq!(
            motivo_falha_gravacao(&e(std::io::ErrorKind::StorageFull)),
            MotivoFalhaGravacao::SemEspaco
        );
        assert_eq!(
            motivo_falha_gravacao(&e(std::io::ErrorKind::PermissionDenied)),
            MotivoFalhaGravacao::SemPermissao
        );
        assert_eq!(
            motivo_falha_gravacao(&e(std::io::ErrorKind::Other)),
            MotivoFalhaGravacao::Outro
        );
    }
}

//! Erro unico do crate: sempre aponta o arquivo ou registro com problema.

use thiserror::Error;
use uaifoot_core::CoreError;

#[derive(Clone, Debug, Eq, PartialEq, Error)]
pub enum PackError {
    #[error("pack excede o limite descomprimido de {limite} bytes")]
    TooLarge { limite: u64 },
    #[error("tar invalido no byte {posicao}: {motivo}")]
    Archive {
        posicao: usize,
        motivo: &'static str,
    },
    #[error("caminho invalido {caminho:?}: {motivo}")]
    InvalidPath {
        caminho: String,
        motivo: &'static str,
    },
    #[error("arquivo obrigatorio ausente: {caminho}")]
    MissingFile { caminho: &'static str },
    #[error("manifest.ron: schema_version {encontrada} desconhecida (suportada: {suportada})")]
    UnknownSchemaVersion { encontrada: u32, suportada: u32 },
    #[error("manifest.ron: pack_id {declarado:?} nao confere com o conteudo ({calculado:?})")]
    PackIdMismatch {
        declarado: String,
        calculado: String,
    },
    #[error("{caminho}: conteudo invalido: {motivo}")]
    Parse { caminho: String, motivo: String },
    #[error("{caminho}: registro {registro:?} invalido: {motivo}")]
    InvalidRecord {
        caminho: String,
        registro: String,
        motivo: String,
    },
    #[error("{caminho}: jogador {jogador:?} invalido no campo {campo}: {motivo}")]
    InvalidPlayer {
        caminho: String,
        jogador: String,
        campo: String,
        motivo: String,
    },
    #[error("{caminho}: campo {campo} invalido: {motivo}")]
    InvalidLaws {
        caminho: String,
        campo: String,
        motivo: String,
    },
    #[error("{caminho}: regra de jogadores invalida no campo {campo}: {motivo}")]
    InvalidPlayerRules {
        caminho: String,
        campo: String,
        motivo: String,
    },
    #[error("{caminho}: arbitro {arbitro:?} invalido no campo {campo}: {motivo}")]
    InvalidReferee {
        caminho: String,
        arbitro: String,
        campo: &'static str,
        motivo: &'static str,
    },
    #[error("{caminho}: selecao {selecao:?} invalida: {motivo}")]
    InvalidNationDef {
        caminho: String,
        selecao: String,
        motivo: &'static str,
    },
    #[error("{caminho}: id de {tipo} duplicado: {id:?}")]
    DuplicateId {
        caminho: String,
        tipo: &'static str,
        id: String,
    },
    #[error("{caminho}: registro {registro:?} referencia {tipo} inexistente: {id:?}")]
    UnknownReference {
        caminho: String,
        registro: String,
        tipo: &'static str,
        id: String,
    },
    #[error("clubes/{clube}.json: elenco invalido no clube {clube:?}: {motivo}")]
    InvalidSquadComposition { clube: String, motivo: String },
    #[error("{caminho}: competitions.invalid_def: {motivo}")]
    InvalidCompetition {
        caminho: String,
        motivo: &'static str,
    },
    #[error("{caminho}: competitions.invalid_bracket: {motivo}")]
    InvalidBracket {
        caminho: String,
        motivo: &'static str,
    },
    #[error(
        "{caminho}: competitions.cycle_detected: competicao {competicao:?}, fase {fase}, vaga {vaga}: ciclo {ciclo}"
    )]
    CycleDetected {
        caminho: String,
        competicao: String,
        /// Indice da fase, como em `stage_idx`.
        fase: usize,
        vaga: String,
        ciclo: String,
    },
    #[error(
        "{caminho}: competitions.unresolved_slot: competicao {competicao:?}, fase {fase}, vaga {vaga}: {motivo}"
    )]
    UnresolvedSlot {
        caminho: String,
        competicao: String,
        /// Indice da fase, como em `stage_idx`.
        fase: usize,
        vaga: String,
        motivo: &'static str,
    },
    #[error("{caminho}: pack.invalid_ranking_rules: {motivo}")]
    InvalidRankingRules {
        caminho: String,
        motivo: &'static str,
    },
    #[error(transparent)]
    Core(#[from] CoreError),
}

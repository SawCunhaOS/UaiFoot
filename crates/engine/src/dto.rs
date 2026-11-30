//! Tipos que o motor entrega aos hosts: copias, sem informacao oculta.

use std::collections::BTreeMap;

use uaifoot_core::rules::{Familiarity, Position, PotentialBand, TraitId};
use uaifoot_core::{Attributes, Date, NationId, PlayerId, PlayerState};

/// A ficha de um jogador. O potencial numerico nunca sai do motor.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlayerView {
    pub id: PlayerId,
    pub nome: String,
    pub pais: NationId,
    pub nascimento: Date,
    pub atributos: Attributes,
    pub caracteristicas: Vec<TraitId>,
    pub posicoes: BTreeMap<Position, Familiarity>,
    pub estado: PlayerState,
    /// So para quem esta nos juniores de um clube.
    pub faixa_potencial: Option<PotentialBand>,
}

//! Tipos que o motor entrega aos hosts: copias, sem informacao oculta.

use std::collections::BTreeMap;

use uaifoot_core::rules::{Familiarity, Position, PotentialBand, TraitId};
use uaifoot_core::{Attributes, Date, NationId, PlayerId, PlayerState};

/// Ficha do tecnico enviada pela UI no `new_game` e na previsao de reputacao.
pub use uaifoot_core::Ficha as FichaDto;

/// A ficha de um jogador. O potencial numerico nunca sai do motor.
#[derive(Clone, Debug, PartialEq)]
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
    /// Jogos avaliados na temporada (exclui `"s/n"`).
    pub jogos_avaliados: u16,
    /// Media na temporada em estrelas (`0.5..=10.0`); `None` se `< 10` jogos avaliados.
    pub media_temporada: Option<f32>,
    /// Historico recente de notas em estrelas (`None` = `"s/n"`).
    pub historico_notas: Vec<Option<f32>>,
    /// Forma recente em estrelas (`0.5..=10.0`) sobre as ultimas notas validas, ignorando `"s/n"`.
    pub forma_estrelas: Option<f32>,
    /// Disponivel para jogar na data atual do mundo (sem lesao/suspensao vigente).
    pub disponivel: bool,
}

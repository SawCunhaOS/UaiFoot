//! O feed: eventos da temporada atual e da anterior, filtrados e paginados.

use uaifoot_core::{ClubId, CompetitionId, EventKind, EventPriority, GameEvent, MatchId, World};

/// `ViewRequest::Feed`: todo filtro e opcional; `limit` zero devolve a pagina
/// vazia.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FeedRequest {
    pub filtro_clube: Option<ClubId>,
    pub filtro_competicao: Option<CompetitionId>,
    pub filtro_tipo: Option<EventKind>,
    pub offset: usize,
    pub limit: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeedView {
    /// A pagina, do evento mais recente para o mais antigo.
    pub eventos: Vec<GameEvent>,
    /// Quantos eventos passam nos filtros, antes da paginacao.
    pub total: usize,
}

/// Projecao pura do `World`. O ticker nunca mostra `Silencioso`; os filtros
/// valem juntos (E), e a ordem e `(date, seq)` decrescente.
// ponytail: varre as duas temporadas a cada pedido; indexar por clube/tipo se o
// feed pesar
pub fn feed_view(world: &World, req: &FeedRequest) -> FeedView {
    let passa = |e: &&GameEvent| {
        e.priority != EventPriority::Silencioso
            && req.filtro_tipo.is_none_or(|t| e.kind.kind() == t)
            && req.filtro_clube.is_none_or(|c| do_clube(world, e, c))
            && req
                .filtro_competicao
                .is_none_or(|c| competicao(world, e.kind.partida()) == Some(c))
    };
    let todos: Vec<GameEvent> = world
        .eventos_anterior
        .iter()
        .chain(&world.eventos)
        .filter(passa)
        .rev()
        .copied()
        .collect();
    FeedView {
        total: todos.len(),
        eventos: todos.into_iter().skip(req.offset).take(req.limit).collect(),
    }
}

fn competicao(world: &World, partida: Option<MatchId>) -> Option<CompetitionId> {
    let fixture = world.partidas.get(partida?).ok()?;
    fixture.fase.map(|f| f.competicao)
}

/// O clube do lance ou, nos demais eventos de partida, um dos dois do jogo.
fn do_clube(world: &World, e: &GameEvent, clube: ClubId) -> bool {
    if let Some((c, _)) = uaifoot_core::sujeitos_do_evento(e.kind) {
        return c == clube;
    }
    if e.kind.lance().is_some_and(|l| l.clube == clube) {
        return true;
    }
    e.kind
        .partida()
        .and_then(|p| world.partidas.get(p).ok())
        .is_some_and(|f| f.mandante == clube || f.visitante == clube)
}

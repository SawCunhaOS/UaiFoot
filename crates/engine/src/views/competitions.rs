//! Tabela de pontos corridos com zonas textuais e artilharia, sem logica na UI.

use uaifoot_core::rules::ZoneKind;
use uaifoot_core::{ClubId, FaseId, NameId, PlayerId, SimState, artilharia, classificar};

use crate::EngineError;

/// Uma linha da tabela.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StandingView {
    pub posicao: u16,
    pub clube: ClubId,
    pub nome: String,
    pub pontos: u32,
    pub jogos: u16,
    pub vitorias: u16,
    pub empates: u16,
    pub derrotas: u16,
    pub gols_pro: u32,
    pub gols_contra: u32,
    pub saldo: i64,
    /// Rotulo textual da zona do pack, se a posicao cai em alguma.
    pub zona: Option<String>,
    pub zona_tipo: Option<ZoneKind>,
}

/// Um goleador.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScorerView {
    pub jogador: PlayerId,
    pub nome: String,
    pub clube: ClubId,
    pub nome_clube: String,
    pub gols: u32,
}

/// Tabela e artilharia de uma fase de liga.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LeagueTableView {
    pub fase: FaseId,
    pub temporada: u16,
    pub tabela: Vec<StandingView>,
    pub artilharia: Vec<ScorerView>,
}

/// Projeta a tabela (desempates do pack) e a artilharia de uma fase aberta. Um
/// nome que nao resolve vira `#<id>`, sem derrubar a View.
pub fn league_table_view(state: &SimState, fase: FaseId) -> Result<LeagueTableView, EngineError> {
    let world = &state.world;
    let def = world.liga_def(fase)?;
    let liga = world
        .ligas
        .get(&fase)
        .ok_or(uaifoot_core::CoreError::NotFound {
            kind: "Liga",
            id: fase.competicao.0,
        })?;
    let nome = |id: Option<NameId>, bruto: u32| {
        id.and_then(|id| world.nomes.get(id).ok())
            .map_or_else(|| format!("#{bruto}"), str::to_owned)
    };
    let nome_clube = |c: ClubId| nome(world.clubes.get(c).ok().map(|x| x.nome), c.0);
    let linhas = classificar(
        def,
        &liga.clubes,
        &liga.registro,
        state.opcoes_fixas.seed,
        fase,
        liga.temporada,
    )?;
    let tabela = linhas
        .iter()
        .map(|l| {
            let zona = def
                .zonas
                .iter()
                .find(|z| (z.from_pos..=z.to_pos).contains(&l.posicao));
            StandingView {
                posicao: l.posicao,
                clube: l.clube,
                nome: nome_clube(l.clube),
                pontos: l.pontos,
                jogos: l.jogos,
                vitorias: l.vitorias,
                empates: l.empates,
                derrotas: l.derrotas,
                gols_pro: l.gols_pro,
                gols_contra: l.gols_contra,
                saldo: l.saldo(),
                zona: zona.map(|z| z.label.clone()),
                zona_tipo: zona.map(|z| z.kind),
            }
        })
        .collect();
    let goleadores = artilharia(&liga.registro)
        .into_iter()
        .map(|a| ScorerView {
            jogador: a.jogador,
            nome: nome(
                world.jogadores.get(a.jogador).ok().map(|x| x.nome),
                a.jogador.0,
            ),
            clube: a.clube,
            nome_clube: nome_clube(a.clube),
            gols: a.gols,
        })
        .collect();
    Ok(LeagueTableView {
        fase,
        temporada: liga.temporada,
        tabela,
        artilharia: goleadores,
    })
}

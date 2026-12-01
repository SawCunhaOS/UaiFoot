//! Tabelas de pontos corridos (liga ou grupos) com zonas textuais e artilharia,
//! arvore de chaves do mata-mata e o Ranking CBF, sem logica na UI. Cada View de
//! fase traz a `entrada`: de onde vem os clubes que a encadeiam.

use std::collections::BTreeMap;

use uaifoot_core::rules::{EntrySource, HomeRule, LeagueDef, StageDef, ZoneKind};
use uaifoot_core::{
    ClubId, Confronto, CoreError, Date, FaseId, Liga, Linha, MatchId, NameId, PlayerId, SimState,
    World, agregado, artilharia, classificar_fase, pontos_ponderados,
};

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
    pub entrada: EntrySource,
    pub tabela: Vec<StandingView>,
    pub artilharia: Vec<ScorerView>,
}

/// Tabelas por grupo e artilharia de uma fase de grupos.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GroupTablesView {
    pub fase: FaseId,
    pub temporada: u16,
    pub entrada: EntrySource,
    /// Uma tabela por grupo, na ordem dos grupos.
    pub grupos: Vec<Vec<StandingView>>,
    pub artilharia: Vec<ScorerView>,
}

/// Um jogo de um confronto.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LegView {
    pub partida: MatchId,
    pub data: Date,
    pub mandante: ClubId,
    pub visitante: ClubId,
    /// `[mandante, visitante]`; `None` = ainda nao disputado.
    pub placar: Option<[u8; 2]>,
}

/// Um confronto. Os pares seguem a ordem de `clubes`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TieView {
    /// Mandante e visitante da ida.
    pub clubes: [ClubId; 2],
    pub nomes: [String; 2],
    pub ida: LegView,
    pub volta: Option<LegView>,
    /// Soma dos jogos ja disputados.
    pub agregado: Option<[u16; 2]>,
    /// Placar da disputa de penaltis, se houve.
    pub penaltis: Option<[u8; 2]>,
    pub vencedor: Option<ClubId>,
}

/// Arvore de chaves de uma fase eliminatoria.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BracketView {
    pub fase: FaseId,
    pub temporada: u16,
    pub entrada: EntrySource,
    /// Nome do estadio quando a fase e em campo neutro.
    pub sede: Option<String>,
    /// As rodadas ja abertas, cada uma em ordem de chave: o vencedor dos
    /// confrontos `2i` e `2i + 1` se enfrentam no confronto `i` da seguinte.
    pub rodadas: Vec<Vec<TieView>>,
}

/// Um clube no Ranking CBF.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CbfRankingRowView {
    pub posicao: u32,
    pub clube: ClubId,
    pub nome: String,
    /// Soma ponderada da janela; 0 se o calendario nao calcula o ranking.
    pub pontos: u64,
}

/// O Ranking CBF nacional em vigor.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CbfRankingView {
    /// A temporada cujas vagas o ranking preenche.
    pub temporada: u16,
    /// Do melhor para o pior.
    pub linhas: Vec<CbfRankingRowView>,
}

/// Projeta o ranking gravado no mundo; vazio num pack sem ranking.
pub fn cbf_ranking_view(state: &SimState) -> Result<CbfRankingView, EngineError> {
    let world = &state.world;
    let ids: BTreeMap<&str, ClubId> = world
        .clubes
        .iter()
        .filter_map(|(id, c)| Some((c.origem.as_ref()?.as_str(), id)))
        .collect();
    let setup = world.calendario.cbf.as_ref();
    let pesos = match setup {
        Some(s) => world.conjunto(&s.regras)?.carreira.ranking_cbf.as_ref(),
        None => None,
    };
    let linhas = (1..)
        .zip(&world.calendario.ranking_cbf)
        .filter_map(|(posicao, origem)| {
            let &clube = ids.get(origem.as_str())?;
            let janela = setup.and_then(|s| s.pontos.get(origem));
            Some(CbfRankingRowView {
                posicao,
                clube,
                nome: nome_clube(world, clube),
                pontos: pesos
                    .zip(janela)
                    .map_or(0, |(f, j)| pontos_ponderados(&f.window_weights, j)),
            })
        })
        .collect();
    Ok(CbfRankingView {
        temporada: world.season,
        linhas,
    })
}

/// Um nome que nao resolve vira `#<id>`, sem derrubar a View.
fn nome(world: &World, id: Option<NameId>, bruto: u32) -> String {
    id.and_then(|id| world.nomes.get(id).ok())
        .map_or_else(|| format!("#{bruto}"), str::to_owned)
}

pub(super) fn nome_clube(world: &World, c: ClubId) -> String {
    nome(world, world.clubes.get(c).ok().map(|x| x.nome), c.0)
}

fn confronto(world: &World, c: &Confronto) -> Result<TieView, EngineError> {
    let leg = |partida| -> Result<_, EngineError> {
        let f = world.partidas.get(partida)?;
        let view = LegView {
            partida,
            data: f.data,
            mandante: f.mandante,
            visitante: f.visitante,
            placar: f.resultado.map(|r| [r.gols_mandante, r.gols_visitante]),
        };
        Ok((view, f.resultado))
    };
    let (ida, primeiro) = leg(c.ida)?;
    let (volta, segundo) = match c.volta {
        Some(id) => {
            let (view, resultado) = leg(id)?;
            (Some(view), resultado)
        }
        None => (None, None),
    };
    // na volta o mandante e o segundo clube: o placar dos penaltis inverte
    let penaltis = if volta.is_some() {
        segundo.and_then(|r| r.penaltis).map(|[a, b]| [b, a])
    } else {
        primeiro.and_then(|r| r.penaltis)
    };
    Ok(TieView {
        clubes: c.clubes,
        nomes: c.clubes.map(|id| nome_clube(world, id)),
        ida,
        volta,
        agregado: primeiro.map(|r| agregado(&r, segundo.as_ref())),
        penaltis,
        vencedor: c.vencedor,
    })
}

/// Projeta a chave de uma fase eliminatoria aberta.
pub fn bracket_view(state: &SimState, fase: FaseId) -> Result<BracketView, EngineError> {
    let world = &state.world;
    let (def, _) = world.chave_def(fase)?;
    let chave = world
        .chaves
        .get(&fase)
        .ok_or(uaifoot_core::CoreError::NotFound {
            kind: "Chave",
            id: fase.competicao.0,
        })?;
    let sede = match &def.mando {
        HomeRule::NeutralVenue { stadium } => world
            .estadios
            .iter()
            .find(|(_, e)| e.origem.as_ref().is_some_and(|o| o.as_str() == stadium))
            .map(|(id, e)| nome(world, Some(e.nome), id.0)),
        _ => None,
    };
    let rodadas = chave
        .rodadas
        .iter()
        .map(|r| r.iter().map(|c| confronto(world, c)).collect())
        .collect::<Result<_, _>>()?;
    Ok(BracketView {
        fase,
        temporada: chave.temporada,
        entrada: def.entrada.clone(),
        sede,
        rodadas,
    })
}

/// Projeta a tabela (desempates do pack) e a artilharia de uma fase de liga
/// aberta. Um nome que nao resolve vira `#<id>`, sem derrubar a View.
pub fn league_table_view(state: &SimState, fase: FaseId) -> Result<LeagueTableView, EngineError> {
    let (def, liga) = fase_de_pontos(state, fase, false)?;
    let tabela = tabelas(state, def, liga, fase)?
        .into_iter()
        .flatten()
        .collect();
    Ok(LeagueTableView {
        fase,
        temporada: liga.temporada,
        entrada: def.entrada.clone(),
        tabela,
        artilharia: goleadores(&state.world, liga),
    })
}

/// [`league_table_view`] de uma fase de grupos: uma tabela por grupo, com as
/// zonas do pack valendo dentro de cada um.
pub fn group_tables_view(state: &SimState, fase: FaseId) -> Result<GroupTablesView, EngineError> {
    let (def, liga) = fase_de_pontos(state, fase, true)?;
    Ok(GroupTablesView {
        fase,
        temporada: liga.temporada,
        entrada: def.entrada.clone(),
        grupos: tabelas(state, def, liga, fase)?,
        artilharia: goleadores(&state.world, liga),
    })
}

/// A definicao e a fase aberta, do tipo pedido: grupos ou liga.
fn fase_de_pontos(
    state: &SimState,
    fase: FaseId,
    grupos: bool,
) -> Result<(&LeagueDef, &Liga), EngineError> {
    let world = &state.world;
    let nao_ha = |kind| CoreError::NotFound {
        kind,
        id: fase.competicao.0,
    };
    let kind = if grupos { "Grupos" } else { "Liga" };
    if matches!(world.fase_def(fase)?, StageDef::Groups(_)) != grupos {
        return Err(nao_ha(kind).into());
    }
    let def = world.liga_def(fase)?;
    let liga = world.ligas.get(&fase).ok_or_else(|| nao_ha(kind))?;
    Ok((def, liga))
}

fn tabelas(
    state: &SimState,
    def: &LeagueDef,
    liga: &Liga,
    fase: FaseId,
) -> Result<Vec<Vec<StandingView>>, EngineError> {
    let linha = |l: &Linha| {
        let zona = def
            .zonas
            .iter()
            .find(|z| (z.from_pos..=z.to_pos).contains(&l.posicao));
        StandingView {
            posicao: l.posicao,
            clube: l.clube,
            nome: nome_clube(&state.world, l.clube),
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
    };
    Ok(classificar_fase(def, liga, state.opcoes_fixas.seed, fase)?
        .iter()
        .map(|tabela| tabela.iter().map(linha).collect())
        .collect())
}

fn goleadores(world: &World, liga: &Liga) -> Vec<ScorerView> {
    artilharia(&liga.registro)
        .into_iter()
        .map(|a| ScorerView {
            jogador: a.jogador,
            nome: nome(
                world,
                world.jogadores.get(a.jogador).ok().map(|x| x.nome),
                a.jogador.0,
            ),
            clube: a.clube,
            nome_clube: nome_clube(world, a.clube),
            gols: a.gols,
        })
        .collect()
}

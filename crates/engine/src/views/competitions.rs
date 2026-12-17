//! Tabelas de pontos corridos (liga ou grupos) com zonas textuais e artilharia,
//! arvore de chaves do mata-mata, o Ranking CBF e o historico de temporadas, sem
//! logica na UI. Cada View de fase traz a `entrada`: de onde vem os clubes que a
//! encadeiam.

use std::collections::BTreeMap;

use uaifoot_core::rules::{EntrySource, HomeRule, LeagueDef, StageDef, ZoneKind};
use uaifoot_core::{
    Artilheiro, ClubId, ClubStats, CompetitionId, CompetitionSummary, Confronto, CoreError, Date,
    FaseId, Liga, Linha, MatchId, NameId, PlayerId, RatingItemKind, SeasonSummary, Setor, SimState,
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
    /// FR-54: ranking de assistencias; `gols` conta as assistencias.
    pub assistencias: Vec<ScorerView>,
}

/// Tabelas por grupo e artilharia de uma fase de grupos.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GroupTablesView {
    pub fase: FaseId,
    pub temporada: u16,
    pub entrada: EntrySource,
    /// Uma tabela por grupo, na ordem dos grupos.
    pub grupos: Vec<Vec<StandingView>>,
    /// Tela 81, "rodada N de M": o maximo de jogos de um clube e as rodadas
    /// da fase pela definicao do pack.
    pub rodadas_jogadas: u16,
    pub rodadas_total: u16,
    pub artilharia: Vec<ScorerView>,
    /// FR-54: ranking de assistencias; `gols` conta as assistencias.
    pub assistencias: Vec<ScorerView>,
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
    /// Tela 82: quantas rodadas a chave tera ate a final (as ainda fechadas
    /// aparecem como "A definir").
    pub rodadas_total: u16,
    /// Tela 82: as datas de cada rodada ate a final, abertas ou fechadas,
    /// uma por jogo (ida e volta), como o "ida 08/04 · volta 15/04"; vazia
    /// se o calendario nao as acha.
    pub datas: Vec<Vec<Date>>,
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

pub(crate) fn nome_clube(world: &World, c: ClubId) -> String {
    nome(world, world.clubes.get(c).ok().map(|x| x.nome), c.0)
}

/// O nome de quem ganhou um premio (Story 14.3).
pub(super) fn nome_premiado(world: &World, p: uaifoot_core::Premiado) -> String {
    use uaifoot_core::Premiado as P;
    match p {
        P::Tecnico(k) => nome(world, world.tecnicos.get(k).ok().map(|x| x.nome), k.0),
        P::Clube(k) => nome_clube(world, k),
        P::Pais(n) => nome(world, world.selecoes.get(n).ok().map(|x| x.nome), n.0),
        P::Jogador(j) => nome(world, world.jogadores.get(j).ok().map(|x| x.nome), j.0),
    }
}

/// A chave `camelCase` do tipo de premio; a UI da o texto.
pub(super) fn chave_premio(t: uaifoot_core::TipoPremio) -> &'static str {
    use uaifoot_core::TipoPremio as T;
    match t {
        T::TecnicoDoMes => "tecnicoDoMes",
        T::TecnicoDoAno => "tecnicoDoAno",
        T::TecnicoRevelacao => "tecnicoRevelacao",
        T::MelhorClube => "melhorClube",
        T::MelhorPais => "melhorPais",
        T::MelhorDaPosicao(_) => "melhorDaPosicao",
        T::BolaDeOuro => "bolaDeOuro",
        T::Artilheiro(_) => "artilheiro",
        T::CraqueDoCampeonato(_) => "craqueDoCampeonato",
        T::SelecaoDoAno { .. } => "selecaoDoAno",
    }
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

/// Rodadas de uma chave com `clubes` (com folgas, a potencia de 2 acima).
pub(crate) fn rodadas_da_chave(clubes: usize) -> u16 {
    // ate 2^16 clubes: trailing_zeros cabe em u16
    clubes.max(1).next_power_of_two().trailing_zeros() as u16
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
        rodadas_total: rodadas_da_chave(chave.clubes.len()),
        datas: uaifoot_core::competitions::datas_das_rodadas(world, fase, chave.temporada)
            .unwrap_or_default(),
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
        assistencias: garcons(&state.world, fase, liga.temporada),
    })
}

/// [`league_table_view`] de uma fase de grupos: uma tabela por grupo, com as
/// zonas do pack valendo dentro de cada um.
pub fn group_tables_view(state: &SimState, fase: FaseId) -> Result<GroupTablesView, EngineError> {
    let (def, liga) = fase_de_pontos(state, fase, true)?;
    let grupos = tabelas(state, def, liga, fase)?;
    let rodadas_jogadas = grupos.iter().flatten().map(|l| l.jogos).max().unwrap_or(0);
    let rodadas_total = match state.world.fase_def(fase)? {
        StageDef::Groups(g) => u16::try_from(g.rodadas()).unwrap_or(u16::MAX),
        _ => 0,
    };
    Ok(GroupTablesView {
        fase,
        temporada: liga.temporada,
        entrada: def.entrada.clone(),
        grupos,
        rodadas_jogadas,
        rodadas_total,
        artilharia: goleadores(&state.world, liga),
        assistencias: garcons(&state.world, fase, liga.temporada),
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
    let tabelas = classificar_fase(def, liga, state.opcoes_fixas.seed, fase)?;
    Ok(projetar(&state.world, def, &tabelas))
}

fn projetar(world: &World, def: &LeagueDef, tabelas: &[Vec<Linha>]) -> Vec<Vec<StandingView>> {
    let linha = |l: &Linha| {
        let zona = def
            .zonas
            .iter()
            .find(|z| (z.from_pos..=z.to_pos).contains(&l.posicao));
        StandingView {
            posicao: l.posicao,
            clube: l.clube,
            nome: nome_clube(world, l.clube),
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
    tabelas
        .iter()
        .map(|tabela| tabela.iter().map(linha).collect())
        .collect()
}

fn goleadores(world: &World, liga: &Liga) -> Vec<ScorerView> {
    nomear(world, &artilharia(&liga.registro))
}

/// FR-54: as assistencias da fase, contadas no extrato das notas dos jogos.
fn garcons(world: &World, fase: FaseId, temporada: u16) -> Vec<ScorerView> {
    let mut total: BTreeMap<PlayerId, (ClubId, u32)> = BTreeMap::new();
    let no_elenco = |c: ClubId, j: PlayerId| {
        world
            .clubes
            .get(c)
            .is_ok_and(|x| x.profissionais.contains(&j) || x.juniores.contains(&j))
    };
    for (_, f) in world.partidas.iter() {
        if f.fase != Some(fase) || f.data.year() != i32::from(temporada) {
            continue;
        }
        for nota in &f.notas {
            let n: u32 = nota
                .items
                .iter()
                .filter(|i| i.kind == RatingItemKind::Assistencia)
                .map(|i| u32::from(i.count))
                .sum();
            if n == 0 {
                continue;
            }
            let j = nota.player_id;
            // o lado do jogo cujo elenco o lista; transferido depois, o mandante
            let clube = if no_elenco(f.visitante, j) {
                f.visitante
            } else {
                f.mandante
            };
            let t = &mut total.entry(j).or_insert((clube, 0)).1;
            *t = t.saturating_add(n);
        }
    }
    let mut v: Vec<Artilheiro> = total
        .into_iter()
        .map(|(jogador, (clube, gols))| Artilheiro {
            jogador,
            clube,
            gols,
        })
        .collect();
    v.sort_by(|a, b| b.gols.cmp(&a.gols).then(a.jogador.cmp(&b.jogador)));
    nomear(world, &v)
}

fn nomear(world: &World, goleadores: &[Artilheiro]) -> Vec<ScorerView> {
    goleadores
        .iter()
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

/// Uma temporada encerrada do historico.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HistorySeasonView {
    pub temporada: u16,
    /// Ainda nao compactada: os registros brutos seguem no save. A
    /// [`SeasonHistoryView`] mostra o resumo nos dois casos.
    pub completa: bool,
}

/// As tabelas finais de uma fase de pontos.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PhaseTablesView {
    pub fase: FaseId,
    /// Uma tabela por grupo (uma so numa liga).
    pub grupos: Vec<Vec<StandingView>>,
}

/// A campanha de um clube numa competicao encerrada.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClubCampaignView {
    pub clube: ClubId,
    pub nome: String,
    pub campanha: ClubStats,
}

/// Uma competicao de uma temporada encerrada.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompetitionHistoryView {
    pub competicao: CompetitionId,
    pub nome: String,
    pub campeao: Option<(ClubId, String)>,
    /// A classificacao final, do melhor para o pior.
    pub classificacao: Vec<(ClubId, String)>,
    pub fases: Vec<PhaseTablesView>,
    pub artilharia: Vec<ScorerView>,
    /// Em ordem de [`ClubId`].
    pub clubes: Vec<ClubCampaignView>,
}

/// O que o historico guarda de uma temporada, completa ou resumida.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SeasonHistoryView {
    pub temporada: HistorySeasonView,
    pub competicoes: Vec<CompetitionHistoryView>,
}

/// As temporadas encerradas, da mais antiga para a mais recente.
pub fn history_seasons(state: &SimState) -> Vec<HistorySeasonView> {
    let historico = &state.world.historico;
    // as resumidas sao sempre anteriores as completas
    let resumidas = historico.archived_seasons.keys().map(|&t| (t, false));
    let completas = historico.recent_seasons.keys().map(|&t| (t, true));
    resumidas
        .chain(completas)
        .map(|(temporada, completa)| HistorySeasonView {
            temporada,
            completa,
        })
        .collect()
}

/// Projeta uma temporada encerrada; a mesma View para a completa e a resumida.
pub fn season_history_view(
    state: &SimState,
    temporada: u16,
) -> Result<SeasonHistoryView, EngineError> {
    let world = &state.world;
    let historico = &world.historico;
    let (resumo, completa): (&SeasonSummary, bool) = match historico.recent_seasons.get(&temporada)
    {
        Some(h) => (&h.summary, true),
        None => {
            let resumo = historico.archived_seasons.get(&temporada);
            let nao_ha = CoreError::NotFound {
                kind: "Temporada",
                id: u32::from(temporada),
            };
            (resumo.ok_or(nao_ha)?, false)
        }
    };
    let competicoes = resumo
        .competitions
        .iter()
        .map(|(&id, c)| competicao_encerrada(world, id, c))
        .collect::<Result<_, _>>()?;
    Ok(SeasonHistoryView {
        temporada: HistorySeasonView {
            temporada,
            completa,
        },
        competicoes,
    })
}

fn competicao_encerrada(
    world: &World,
    id: CompetitionId,
    c: &CompetitionSummary,
) -> Result<CompetitionHistoryView, EngineError> {
    let com_nome = |clube| (clube, nome_clube(world, clube));
    let fases = c
        .tabelas
        .iter()
        .map(|(&fase, tabelas)| {
            let fase = FaseId {
                competicao: id,
                fase,
            };
            Ok(PhaseTablesView {
                fase,
                grupos: projetar(world, world.liga_def(fase)?, tabelas),
            })
        })
        .collect::<Result<_, EngineError>>()?;
    Ok(CompetitionHistoryView {
        competicao: id,
        nome: world.competicoes.get(id)?.def.nome.clone(),
        campeao: c.campeao.map(com_nome),
        classificacao: c.classificacao.iter().copied().map(com_nome).collect(),
        fases,
        artilharia: nomear(world, &c.artilharia),
        clubes: c
            .clubes
            .iter()
            .map(|(&clube, &campanha)| ClubCampaignView {
                clube,
                nome: nome_clube(world, clube),
                campanha,
            })
            .collect(),
    })
}

/// FR-42: a tabela do jogo do usuario durante a rodada ao vivo, antes dela e
/// com os placares do momento valendo como finais.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LiveTableView {
    pub antes: Vec<StandingView>,
    pub agora: Vec<StandingView>,
}

/// A tabela (ou o grupo) da fase de pontos do jogo ao vivo do usuario; `None`
/// fora de partida ou em mata-mata.
pub fn live_table_view(session: &crate::GameSession) -> Result<Option<LiveTableView>, EngineError> {
    use crate::dto::MatchPhaseDto;
    let Some(live) = crate::views::match_live::match_live_dto(Some(session))? else {
        return Ok(None);
    };
    let state = session.sim_state();
    let world = &state.world;
    let Some(fase) = world.partidas.get(MatchId(live.match_id))?.fase else {
        return Ok(None);
    };
    let Some(liga) = world.ligas.get(&fase) else {
        return Ok(None);
    };
    let grupos = !liga.grupos.is_empty();
    let meu = if live.user_match.home.is_user {
        live.user_match.home.club.id
    } else {
        live.user_match.away.club.id
    };
    // so a tabela: sem artilharia nem assistencias, que varrem os jogos
    let (def, _) = fase_de_pontos(state, fase, grupos)?;
    let seed = state.opcoes_fixas.seed;
    let tabela = |liga: &Liga| -> Result<Vec<StandingView>, EngineError> {
        let tabelas = projetar(world, def, &classificar_fase(def, liga, seed, fase)?);
        if !grupos {
            return Ok(tabelas.into_iter().flatten().collect());
        }
        Ok(tabelas
            .into_iter()
            .find(|g| g.iter().any(|r| r.clube.0 == meu))
            .unwrap_or_default())
    };
    let antes = tabela(liga)?;
    // os placares do momento entram numa copia so do registro da liga, nao
    // do estado inteiro (era a maior parte do custo por minuto ao vivo)
    let mut agora = liga.clone();
    let registro = &mut agora.registro;
    for m in std::iter::once(&live.user_match).chain(&live.parallel_matches) {
        if m.phase == MatchPhaseDto::NotPlayed {
            continue;
        }
        let f = world.partidas.get(MatchId(m.match_id))?;
        if f.fase != Some(fase) || f.resultado.is_some() {
            continue;
        }
        let vermelhos = |s: &crate::dto::LiveSideDto| u16::try_from(s.sent_off.len()).unwrap_or(0);
        registro.partidas.push(uaifoot_core::PartidaLiga {
            mandante: f.mandante,
            visitante: f.visitante,
            gols_mandante: m.home.goals,
            gols_visitante: m.away.goals,
            vermelhos: [vermelhos(&m.home), vermelhos(&m.away)],
            amarelos: [0; 2],
        });
    }
    let agora = tabela(&agora)?;
    Ok(Some(LiveTableView { antes, agora }))
}

/// Uma fase aberta na ficha da competicao.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PhaseSheetView {
    Liga(LeagueTableView),
    Grupos(GroupTablesView),
    Chave(BracketView),
}

/// A ficha de uma competicao (story 8-3): as fases abertas no mundo, em
/// ordem, com tabela, grupos ou chave.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompetitionSheetView {
    pub competicao: CompetitionId,
    pub nome: String,
    /// So as fases da edicao mostrada: a da temporada em curso ou, antes de
    /// ela abrir, a ultima (frente C1, item 15: a chave do ano passado
    /// aparecia junto da liga deste ano).
    pub fases: Vec<PhaseSheetView>,
    /// C1: a temporada da edicao mostrada; `None` sem fase aberta.
    pub temporada: Option<u16>,
    /// C1: a posicao de cada fase de `fases` na definicao, `1`-based
    /// ("Fase 2 · mata-mata").
    pub numeros: Vec<u16>,
    /// C1: as fases da definicao que a edicao em curso ainda vai abrir.
    pub proximas: Vec<NextPhaseView>,
    /// C1: o campeao, quando a edicao mostrada acabou.
    pub campeao: Option<(ClubId, String)>,
    /// Recordes historicos (FR-46): goleada, maior campeao e artilheiro.
    pub recordes: crate::views::CompetitionRecordsView,
}

/// C1: uma fase da edicao em curso que ainda nao abriu.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NextPhaseView {
    /// A posicao na definicao, `1`-based.
    pub numero: u16,
    pub mata_mata: bool,
    /// No mata-mata, as datas de cada rodada (como [`BracketView::datas`]);
    /// vazia na fase de pontos ou se o calendario nao as acha.
    pub datas: Vec<Vec<Date>>,
}

/// Projeta a ficha de `competicao`; sem fase aberta, `fases` vem vazia.
pub fn competition_sheet_view(
    state: &SimState,
    competicao: CompetitionId,
) -> Result<CompetitionSheetView, EngineError> {
    let world = &state.world;
    let def = &world.competicoes.get(competicao)?.def;
    let hoje = uaifoot_core::competitions::temporada_em(def, world.data);
    let ligas = world
        .ligas
        .iter()
        .filter(|(f, _)| f.competicao == competicao)
        .map(|(&f, l)| (f, l.temporada));
    let chaves = world
        .chaves
        .iter()
        .filter(|(f, _)| f.competicao == competicao)
        .map(|(&f, c)| (f, c.temporada));
    let abertas: Vec<(FaseId, u16)> = ligas.chain(chaves).collect();
    // a edicao em curso; antes de ela abrir, a ultima
    let temporada = abertas
        .iter()
        .map(|&(_, t)| t)
        .find(|&t| t == hoje)
        .or_else(|| abertas.iter().map(|&(_, t)| t).max());
    let mut fases: Vec<(u16, PhaseSheetView)> = Vec::new();
    for &(fase, _) in abertas.iter().filter(|x| Some(x.1) == temporada) {
        let v = if world.chaves.contains_key(&fase) {
            PhaseSheetView::Chave(bracket_view(state, fase)?)
        } else {
            match league_table_view(state, fase) {
                Ok(t) => PhaseSheetView::Liga(t),
                Err(_) => PhaseSheetView::Grupos(group_tables_view(state, fase)?),
            }
        };
        fases.push((fase.fase, v));
    }
    fases.sort_by_key(|f| f.0);
    let proximas = if temporada == Some(hoje) {
        (0u16..)
            .zip(&def.fases)
            .filter(|(i, _)| !fases.iter().any(|f| f.0 == *i))
            .map(|(i, stage)| {
                let mata_mata = !matches!(stage, StageDef::League(_) | StageDef::Groups(_));
                let fase = FaseId {
                    competicao,
                    fase: i,
                };
                NextPhaseView {
                    numero: i + 1,
                    mata_mata,
                    datas: if mata_mata {
                        uaifoot_core::competitions::datas_das_rodadas(world, fase, hoje)
                            .unwrap_or_default()
                    } else {
                        Vec::new()
                    },
                }
            })
            .collect()
    } else {
        Vec::new()
    };
    let campeao = temporada
        .and_then(|t| crate::views::records::resumo_de(world, t, competicao))
        .and_then(|r| r.campeao)
        .map(|k| (k, nome_clube(world, k)));
    Ok(CompetitionSheetView {
        competicao,
        nome: def.nome.clone(),
        numeros: fases.iter().map(|f| f.0 + 1).collect(),
        fases: fases.into_iter().map(|f| f.1).collect(),
        temporada,
        proximas,
        campeao,
        recordes: crate::views::competition_records_view(world, competicao),
    })
}

/// Um atleta da selecao da rodada.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoundStarView {
    pub jogador: PlayerId,
    pub nome: String,
    pub clube: ClubId,
    pub nome_clube: String,
    pub setor: Option<Setor>,
    /// `1..=20`.
    pub meias_estrelas: u8,
}

/// A selecao da rodada de uma competicao (story 8-3).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoundTeamView {
    /// O dia dos jogos.
    pub data: Date,
    /// Goleiro, defensores, meias e atacantes, nessa ordem.
    pub time: Vec<RoundStarView>,
}

/// Quantos de cada setor entram no 4-3-3 da selecao da rodada.
const TIME_DA_RODADA: [(Setor, usize); 4] = [
    (Setor::Goleiro, 1),
    (Setor::Defesa, 4),
    (Setor::Meio, 3),
    (Setor::Ataque, 3),
];

/// A selecao da rodada: as melhores notas do ultimo dia com jogos encerrados
/// de `competicao`, num 4-3-3 (empate: quem tem o menor id). `None` antes do
/// primeiro jogo encerrado.
pub fn round_team_view(
    world: &World,
    competicao: CompetitionId,
) -> Result<Option<RoundTeamView>, EngineError> {
    world.competicoes.get(competicao)?;
    let jogos: Vec<_> = world
        .partidas
        .iter()
        .filter(|(_, p)| {
            p.resultado.is_some() && p.fase.is_some_and(|f| f.competicao == competicao)
        })
        .collect();
    let Some(data) = jogos.iter().map(|(_, p)| p.data).max() else {
        return Ok(None);
    };
    let mut notas: Vec<RoundStarView> = Vec::new();
    for (_, p) in jogos.iter().filter(|(_, p)| p.data == data) {
        for n in &p.notas {
            let Some(meias_estrelas) = n.half_stars else {
                continue;
            };
            let Ok(jogador) = world.jogadores.get(n.player_id) else {
                continue;
            };
            let clube = [p.mandante, p.visitante]
                .into_iter()
                .find(|&c| {
                    world
                        .clubes
                        .get(c)
                        .is_ok_and(|k| k.profissionais.contains(&n.player_id))
                })
                .unwrap_or(p.mandante);
            notas.push(RoundStarView {
                jogador: n.player_id,
                nome: world.nomes.get(jogador.nome).unwrap_or_default().to_owned(),
                clube,
                nome_clube: nome_clube(world, clube),
                setor: jogador.setor(),
                meias_estrelas,
            });
        }
    }
    notas.sort_by_key(|n| (std::cmp::Reverse(n.meias_estrelas), n.jogador));
    let mut time = Vec::new();
    for (setor, vagas) in TIME_DA_RODADA {
        time.extend(
            notas
                .iter()
                .filter(|n| n.setor == Some(setor))
                .take(vagas)
                .cloned(),
        );
    }
    Ok(Some(RoundTeamView { data, time }))
}

/// Story 20.1: as continentais do calendario vigentes na propria temporada, na
/// ordem do calendario, para a tela de Competicoes levar a ficha de cada uma.
pub fn continental_competitions_view(state: &SimState) -> Vec<(CompetitionId, String)> {
    let world = &state.world;
    world
        .calendario
        .competicoes
        .iter()
        .filter_map(|id| {
            world.competicoes.iter().find(|(_, c)| {
                &c.def.id == id
                    && c.def.continental()
                    && c.def
                        .vigente(uaifoot_core::competitions::temporada_em(&c.def, world.data))
            })
        })
        .map(|(id, c)| (id, c.def.nome.clone()))
        .collect()
}

/// Item 23 de 16/12/2026: uma competicao do mundo para a lista "Outras
/// competicoes", com o pais e o continente para agrupar e filtrar.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorldCompetitionView {
    pub id: CompetitionId,
    pub nome: String,
    /// A confederacao do pais (ou dos clubes, na continental).
    pub continente: Option<uaifoot_core::rules::Confederation>,
    /// O pais dos clubes; `None` na continental e nas de selecoes.
    pub pais: Option<String>,
    pub continental: bool,
    /// Disputada por selecoes.
    pub selecoes: bool,
}

/// Item 23: todas as competicoes do calendario vigentes na propria temporada,
/// de todos os paises do mundo, na ordem do calendario. O pais e o continente
/// saem dos clubes inscritos (os do pack e os das fases abertas).
pub fn world_competitions_view(state: &SimState) -> Vec<WorldCompetitionView> {
    let world = &state.world;
    let por_slug: BTreeMap<&str, ClubId> = world
        .clubes
        .iter()
        .filter_map(|(id, c)| Some((c.origem.as_ref()?.as_str(), id)))
        .collect();
    let mut vistos = std::collections::BTreeSet::new();
    world
        .calendario
        .competicoes
        .iter()
        .filter(|id| vistos.insert(id.as_str()))
        .filter_map(|id| {
            world.competicoes.iter().find(|(_, c)| {
                &c.def.id == id
                    && c.def
                        .vigente(uaifoot_core::competitions::temporada_em(&c.def, world.data))
            })
        })
        .map(|(id, c)| {
            let abertos = world
                .ligas
                .iter()
                .filter(|(f, _)| f.competicao == id)
                .flat_map(|(_, l)| l.clubes.iter().copied())
                .chain(
                    world
                        .chaves
                        .iter()
                        .filter(|(f, _)| f.competicao == id)
                        .flat_map(|(_, k)| k.clubes.iter().copied()),
                );
            let clube = c
                .def
                .participantes
                .iter()
                .filter_map(|p| por_slug.get(p.as_str()).copied())
                .chain(abertos)
                .find_map(|k| world.clubes.get(k).ok());
            let selecoes = clube.is_some_and(|k| k.selecao.is_some());
            let continental = c.def.continental();
            let nacao = clube.and_then(|k| world.selecoes.get(k.pais).ok());
            let pais = nacao
                .filter(|_| !continental && !selecoes)
                .and_then(|n| world.nomes.get(n.nome).ok())
                .map(str::to_owned);
            WorldCompetitionView {
                id,
                nome: c.def.nome.clone(),
                continente: nacao.and_then(|n| n.confederacao),
                pais,
                continental,
                selecoes,
            }
        })
        .collect()
}

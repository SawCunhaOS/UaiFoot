//! A tela Inicial: proximo jogo, confianca, mini-tabela e feed do mundo.
//!
//! So dados puros: frases do feed e rotulos vem da UI. Nada de financas ou
//! mercado no marco `0.1`.

use serde::{Deserialize, Serialize};
use specta::Type;
use uaifoot_core::rules::{StageDef, ZoneKind};
use uaifoot_core::{
    BoardPressureState, ClubId, Contract, Date, EmployerKind, FaseId, Fixture, GameEvent,
    GameEventKind, MatchId, SimState, World,
};

use crate::dto::{Escudo, EscudoCores, PadraoVisual, event_kind_to_key, format_date};
use crate::views::competitions::{chave_premio, nome_clube, nome_premiado};
use crate::views::league_table_view;

/// Quantos eventos o card do mundo mostra.
const FEED_LIMIT: usize = 12;
/// Linhas da mini-tabela, em torno do clube.
const MINI_ROWS: usize = 5;

/// O clube do usuario ou o adversario, com escudo.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct HomeClubDto {
    pub id: u32,
    pub name: String,
    pub escudo: Escudo,
}

/// O proximo jogo do clube do usuario.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct NextMatchSummary {
    pub match_id: u32,
    /// `AAAA-MM-DD`. O motor ainda nao modela horario de bola rolando.
    pub date: String,
    /// O usuario joga em casa.
    pub home: bool,
    pub opponent: HomeClubDto,
    pub stadium: Option<String>,
    pub competition: Option<String>,
    /// Ordem do jogo do clube na fase (rodada nas ligas).
    pub round: Option<u16>,
}

/// A meta curta da diretoria, quando ha alerta ou ultimato.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum PressureKindDto {
    Alert,
    Ultimatum,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShortGoalDto {
    pub kind: PressureKindDto,
    pub min_points: u8,
    pub games_remaining: u8,
}

/// Confianca da diretoria e da torcida, `0..=100`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ConfidenceSummary {
    pub board: u8,
    pub fans: u8,
    pub goal: Option<ShortGoalDto>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ZoneToneDto {
    Promotion,
    Qualification,
    Neutral,
    Relegation,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MiniStandingRowDto {
    pub position: u16,
    pub club_id: u32,
    pub name: String,
    pub points: u32,
    pub played: u16,
    pub zone: Option<String>,
    pub zone_tone: Option<ZoneToneDto>,
}

/// Recorte da tabela da competicao principal em torno do clube.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MiniStandingsView {
    pub competition_id: u32,
    pub competition_name: String,
    pub my_club_id: u32,
    pub my_position: u16,
    pub total: u16,
    pub rows: Vec<MiniStandingRowDto>,
}

/// Um evento do mundo; o texto e montado na UI a partir de `kind`, `seed` e
/// `subjects`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FeedItemDto {
    /// `AAAA-MM-DD-seq`, unico.
    pub id: String,
    pub date: String,
    /// Chave `camelCase` do `EventKind`.
    pub kind: String,
    /// Semente estavel da variacao de texto.
    pub seed: u32,
    /// Clubes envolvidos (do lance, ou os dois da partida).
    pub subjects: Vec<String>,
    pub match_id: Option<u32>,
}

/// View da tela Inicial.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct HomeView {
    /// `None` sem sessao.
    pub current_date: Option<String>,
    /// `None` sem clube (sem sessao ou tecnico desempregado).
    pub club: Option<HomeClubDto>,
    pub next_match: Option<NextMatchSummary>,
    pub confidence: Option<ConfidenceSummary>,
    pub main_standings: Option<MiniStandingsView>,
    pub feed: Vec<FeedItemDto>,
}

fn escudo(state: &SimState, club: ClubId) -> Escudo {
    let world = &state.world;
    match world.clubes.get(club) {
        Ok(c) => match &c.origem {
            Some(slug) => Escudo::Pack {
                pack_id: state.opcoes_fixas.pack_id.clone(),
                slug: slug.as_str().to_owned(),
            },
            None => Escudo::Gerado {
                cores: EscudoCores {
                    primaria: c.cores.primaria.clone(),
                    secundaria: c.cores.secundaria.clone(),
                },
                padrao: PadraoVisual::Lisa,
            },
        },
        Err(_) => Escudo::Gerado {
            cores: EscudoCores {
                primaria: String::new(),
                secundaria: String::new(),
            },
            padrao: PadraoVisual::Lisa,
        },
    }
}

pub(crate) fn club_dto(state: &SimState, id: ClubId) -> HomeClubDto {
    HomeClubDto {
        id: id.0,
        name: nome_clube(&state.world, id),
        escudo: escudo(state, id),
    }
}

/// O contrato de clube vigente do tecnico do usuario.
pub(crate) fn contrato_de_clube(world: &World) -> Option<(ClubId, Contract)> {
    let coach = world.tecnico_do_usuario()?;
    world.contratos.iter().find_map(|(_, c)| match c.employer {
        EmployerKind::Clube(club) if c.coach_id == coach && c.ativo(world.data) => Some((club, *c)),
        _ => None,
    })
}

/// O nome do estadio do clube.
pub(crate) fn estadio(world: &World, club: ClubId) -> Option<String> {
    world
        .clubes
        .get(club)
        .ok()
        .and_then(|c| world.estadios.get(c.estadio).ok())
        .and_then(|e| world.nomes.get(e.nome).ok())
        .map(str::to_owned)
}

/// A proxima partida sem resultado do clube.
pub(crate) fn proxima_partida(world: &World, club: ClubId) -> Option<(MatchId, &Fixture)> {
    world
        .partidas
        .iter()
        .filter(|(_, f)| {
            f.resultado.is_none()
                && f.data >= world.data
                && (f.mandante == club || f.visitante == club)
        })
        .min_by_key(|(id, f)| (f.data, id.0))
}

fn next_match(state: &SimState, club: ClubId) -> Option<NextMatchSummary> {
    let world = &state.world;
    let (id, f) = proxima_partida(world, club)?;
    let home = f.mandante == club;
    let opponent = if home { f.visitante } else { f.mandante };
    let stadium = estadio(world, f.mandante);
    let round = f
        .fase
        .and_then(|fase| rodada(world, club, fase, f.data, id));
    Some(NextMatchSummary {
        match_id: id.0,
        date: format_date(f.data),
        home,
        opponent: club_dto(state, opponent),
        stadium,
        competition: f
            .fase
            .and_then(|fase| world.competicoes.get(fase.competicao).ok())
            .map(|c| c.def.nome.clone()),
        round,
    })
}

/// A posicao do jogo entre os do clube na fase, por `(data, id)`.
fn rodada(world: &World, club: ClubId, fase: FaseId, data: Date, id: MatchId) -> Option<u16> {
    let n = world
        .partidas
        .iter()
        .filter(|(i, f)| {
            f.fase == Some(fase)
                && (f.mandante == club || f.visitante == club)
                && (f.data, i.0) <= (data, id.0)
        })
        .count();
    u16::try_from(n).ok()
}

pub(crate) fn confidence(c: &Contract) -> ConfidenceSummary {
    let goal = match c.pressure {
        BoardPressureState::Normal => None,
        BoardPressureState::Alert {
            min_points,
            games_remaining,
        } => Some((PressureKindDto::Alert, min_points, games_remaining)),
        BoardPressureState::Ultimatum {
            min_points,
            games_remaining,
        } => Some((PressureKindDto::Ultimatum, min_points, games_remaining)),
    };
    ConfidenceSummary {
        board: c.board_confidence,
        fans: c.fan_confidence,
        goal: goal.map(|(kind, min_points, games_remaining)| ShortGoalDto {
            kind,
            min_points,
            games_remaining,
        }),
    }
}

/// Primeira linha da janela de `MINI_ROWS` centrada em `idx`, sem sair da tabela.
fn mini_start(idx: usize, len: usize) -> usize {
    idx.saturating_sub(MINI_ROWS / 2)
        .min(len.saturating_sub(MINI_ROWS))
}

fn zone_tone(z: ZoneKind) -> ZoneToneDto {
    match z {
        ZoneKind::Promotion => ZoneToneDto::Promotion,
        ZoneKind::Qualification => ZoneToneDto::Qualification,
        ZoneKind::Neutral => ZoneToneDto::Neutral,
        ZoneKind::Relegation => ZoneToneDto::Relegation,
    }
}

// ponytail: "principal" = a liga aberta de menor id de competicao em que o
// clube joga; ranquear por divisao se um pack tiver estadual e nacional juntos
fn main_standings(state: &SimState, club: ClubId) -> Option<MiniStandingsView> {
    let world = &state.world;
    state.world.ligas.iter().find_map(|(&fase, liga)| {
        if !liga.clubes.contains(&club)
            || matches!(world.fase_def(fase), Ok(StageDef::Groups(_)) | Err(_))
        {
            return None;
        }
        let table = league_table_view(state, fase).ok()?.tabela;
        let idx = table.iter().position(|r| r.clube == club)?;
        let start = mini_start(idx, table.len());
        let rows = table
            .iter()
            .skip(start)
            .take(MINI_ROWS)
            .map(|r| MiniStandingRowDto {
                position: r.posicao,
                club_id: r.clube.0,
                name: r.nome.clone(),
                points: r.pontos,
                played: r.jogos,
                zone: r.zona.clone(),
                zone_tone: r.zona_tipo.map(zone_tone),
            })
            .collect();
        Some(MiniStandingsView {
            competition_id: fase.competicao.0,
            competition_name: world
                .competicoes
                .get(fase.competicao)
                .ok()?
                .def
                .nome
                .clone(),
            my_club_id: club.0,
            my_position: table[idx].posicao,
            total: u16::try_from(table.len()).unwrap_or(u16::MAX),
            rows,
        })
    })
}

/// `GolMarcado` -> `golMarcado`: a UI so conhece chaves `camelCase`.
fn lower_first(s: &str) -> String {
    let mut it = s.chars();
    it.next()
        .map_or_else(String::new, |c| c.to_lowercase().chain(it).collect())
}

fn feed_item(world: &World, e: &GameEvent) -> FeedItemDto {
    let partida = e.kind.partida();
    let gestao = uaifoot_core::sujeitos_do_evento(e.kind).map(|(c, j)| {
        let mut v = vec![nome_clube(world, c)];
        v.extend(j.map(|j| super::match_live::nome_jogador(world, j)));
        v
    });
    let subjects = match (
        e.kind.lance(),
        partida.and_then(|p| world.partidas.get(p).ok()),
    ) {
        (Some(l), _) => vec![nome_clube(world, l.clube)],
        (None, Some(f)) => vec![
            nome_clube(world, f.mandante),
            nome_clube(world, f.visitante),
        ],
        // premios: o vencedor e o tipo
        (None, None) => match e.kind {
            GameEventKind::PremioConcedido(p) => {
                vec![
                    nome_premiado(world, p.vencedor),
                    chave_premio(p.tipo).to_owned(),
                ]
            }
            GameEventKind::CraqueConquistado { jogador } => {
                vec![nome_premiado(
                    world,
                    uaifoot_core::Premiado::Jogador(jogador),
                )]
            }
            GameEventKind::RecordeDeArtilheiro { clube, jogador, .. } => vec![
                nome_clube(world, clube),
                super::match_live::nome_jogador(world, jogador),
            ],
            GameEventKind::TecnicoDemitido { clube, tecnico, .. }
            | GameEventKind::TecnicoContratado { clube, tecnico } => {
                let nome = world
                    .tecnicos
                    .get(tecnico)
                    .ok()
                    .and_then(|c| world.nomes.get(c.nome).ok())
                    .unwrap_or_default()
                    .to_owned();
                vec![nome_clube(world, clube), nome]
            }
            GameEventKind::RecordeDeGoleada { clube, .. }
            | GameEventKind::RecordeDeInvencibilidade { clube, .. }
            | GameEventKind::ReuniaoDeAlerta { clube, .. }
            | GameEventKind::UltimatoDado { clube, .. }
            | GameEventKind::SondagensNoUltimato { clube }
            | GameEventKind::ProtestoDaTorcida { clube }
            | GameEventKind::ConviteDeSelecao { selecao: clube }
            | GameEventKind::JanelaDeConvocacao { selecao: clube } => {
                vec![nome_clube(world, clube)]
            }
            _ => Vec::new(),
        },
    };
    let mut subjects = match e.kind {
        GameEventKind::Mercado(m) => super::mercado::sujeitos_evento(world, m),
        _ => gestao.unwrap_or(subjects),
    };
    // a lesao e a expulsao levam o nome do jogador
    if let GameEventKind::JogadorLesionado(l) | GameEventKind::CartaoVermelho(l) = e.kind {
        subjects.push(super::match_live::nome_jogador(world, l.jogador));
    }
    FeedItemDto {
        id: format!("{}-{}", format_date(e.date), e.seq),
        date: format_date(e.date),
        kind: lower_first(&event_kind_to_key(e.kind.kind())),
        seed: e.seq ^ u32::try_from(e.date.days().rem_euclid(1 << 30)).unwrap_or(0),
        subjects,
        match_id: partida.map(|p| p.0),
    }
}

/// Story 8.9: a pagina `req` do feed ja como itens de tela e o total que passa
/// nos filtros. Sem filtro de tipo, so o que vale noticia (como no Inicio);
/// com ele, todos os eventos daquele tipo.
pub fn feed_page(world: &World, req: &super::FeedRequest) -> (Vec<FeedItemDto>, usize) {
    let todos = super::feed_view(
        world,
        &super::FeedRequest {
            offset: 0,
            limit: usize::MAX,
            ..*req
        },
    );
    let meu = contrato_de_clube(world).map(|(c, _)| c);
    let lista: Vec<&GameEvent> = todos
        .eventos
        .iter()
        .filter(|e| req.filtro_tipo.is_some() || noticia(meu, e))
        .collect();
    let total = lista.len();
    let itens = lista
        .into_iter()
        .skip(req.offset)
        .take(req.limit)
        .map(|e| feed_item(world, e))
        .collect();
    (itens, total)
}

/// O que vale noticia: nada silencioso, nenhum lance de partida alheia nem o
/// miudo de cada jogo (craque, selecao da rodada, penaltis). Do clube do
/// usuario entram a lesao e a expulsao. Tipos novos entram por padrao.
fn noticia(meu: Option<ClubId>, e: &GameEvent) -> bool {
    use GameEventKind as K;
    if e.priority == uaifoot_core::EventPriority::Silencioso {
        return false;
    }
    match e.kind {
        K::JogadorLesionado(l) | K::CartaoVermelho(l) => Some(l.clube) == meu,
        K::ClassicoDisputado { .. } | K::VitoriaPorWo { .. } | K::PartidaNaoRealizada { .. } => {
            true
        }
        K::ComandoRecebido { .. }
        | K::DiaEncerrado
        | K::InboxRespondido { .. }
        | K::InboxExpirado { .. }
        | K::PrelecaoOuvida { .. } => false,
        k => k.lance().is_none() && k.partida().is_none(),
    }
}

/// Projecao pura do estado; sem RNG nem mutacao.
pub fn home_view(state: Option<&SimState>) -> HomeView {
    let Some(state) = state else {
        return HomeView {
            current_date: None,
            club: None,
            next_match: None,
            confidence: None,
            main_standings: None,
            feed: Vec::new(),
        };
    };
    let world = &state.world;
    let contrato = contrato_de_clube(world);
    let meu = contrato.map(|(c, _)| c);
    let feed = world
        .eventos_anterior
        .iter()
        .chain(&world.eventos)
        .rev()
        .filter(|e| noticia(meu, e))
        .take(FEED_LIMIT)
        .map(|e| feed_item(world, e))
        .collect();
    HomeView {
        current_date: Some(format_date(world.data)),
        club: contrato.map(|(c, _)| club_dto(state, c)),
        next_match: contrato.and_then(|(c, _)| next_match(state, c)),
        confidence: contrato.map(|(_, c)| confidence(&c)),
        main_standings: contrato.and_then(|(c, _)| main_standings(state, c)),
        feed,
    }
}

/// Um resultado do dia no resumo do avanco.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DigestResultDto {
    pub match_id: u32,
    pub home: String,
    pub away: String,
    pub score: [u8; 2],
    pub competition: Option<String>,
    /// Jogo do clube do usuario.
    pub mine: bool,
}

/// O que aconteceu num dia, para o modal "Avançando…" (FR-19).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DayDigestView {
    pub date: String,
    /// Resultados das competicoes do clube do usuario; o dele primeiro.
    pub results: Vec<DigestResultDto>,
    /// Eventos nao silenciosos do dia (a prioridade ja e a das Configuracoes).
    /// Lances so entram se forem lesao ou expulsao do clube do usuario.
    pub events: Vec<FeedItemDto>,
}

/// Projecao pura do dia `data` (ja fechado).
// ponytail: varre as partidas da temporada a cada dia; indexar por data se pesar
pub fn day_digest_view(state: &SimState, data: Date) -> DayDigestView {
    let world = &state.world;
    let meu = contrato_de_clube(world).map(|(c, _)| c);
    let comps: std::collections::BTreeSet<_> = world
        .partidas
        .iter()
        .filter(|(_, f)| meu.is_some_and(|c| f.mandante == c || f.visitante == c))
        .filter_map(|(_, f)| f.fase.map(|fase| fase.competicao))
        .collect();
    let mut results: Vec<DigestResultDto> = world
        .partidas
        .iter()
        .filter(|(_, f)| f.data == data)
        .filter_map(|(id, f)| {
            let r = f.resultado.as_ref()?;
            let mine = meu.is_some_and(|c| f.mandante == c || f.visitante == c);
            let comp = f.fase.map(|fase| fase.competicao);
            if !mine && !comp.is_some_and(|c| comps.contains(&c)) {
                return None;
            }
            Some(DigestResultDto {
                match_id: id.0,
                home: nome_clube(world, f.mandante),
                away: nome_clube(world, f.visitante),
                score: [r.gols_mandante, r.gols_visitante],
                competition: comp
                    .and_then(|c| world.competicoes.get(c).ok())
                    .map(|c| c.def.nome.clone()),
                mine,
            })
        })
        .collect();
    results.sort_by_key(|r| (!r.mine, r.match_id));
    let mut events: Vec<FeedItemDto> = world
        .eventos
        .iter()
        .rev()
        .take_while(|e| e.date >= data)
        .filter(|e| e.date == data && noticia(meu, e))
        .map(|e| feed_item(world, e))
        .collect();
    events.reverse();
    DayDigestView {
        date: format_date(data),
        results,
        events,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resumo_do_dia_traz_os_resultados_do_dia_e_nada_de_outro()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut session = crate::tests::sample_game()?;
        let antes = session.sim_state().world.data;
        // avanca ate o primeiro dia com jogo
        for _ in 0..60 {
            let dia = session.sim_state().world.data;
            crate::dto::advance_step(&mut session)?;
            let v = day_digest_view(session.sim_state(), dia);
            assert_eq!(v.date, format_date(dia));
            assert!(v.events.iter().all(|e| e.date == v.date));
            if !v.results.is_empty() {
                return Ok(());
            }
        }
        // sem clube do usuario o resumo pode ficar sem resultados
        assert!(
            day_digest_view(session.sim_state(), antes)
                .results
                .is_empty()
        );
        Ok(())
    }

    #[test]
    fn janela_da_mini_tabela_respeita_bordas_e_tabelas_curtas() {
        assert_eq!(mini_start(0, 8), 0);
        assert_eq!(mini_start(7, 8), 3);
        assert_eq!(mini_start(4, 8), 2);
        assert_eq!(mini_start(1, 3), 0);
        assert_eq!(mini_start(2, 3), 0);
    }

    #[test]
    fn zonas_mapeiam_para_o_tom_da_ui() {
        assert_eq!(zone_tone(ZoneKind::Promotion), ZoneToneDto::Promotion);
        assert_eq!(
            zone_tone(ZoneKind::Qualification),
            ZoneToneDto::Qualification
        );
        assert_eq!(zone_tone(ZoneKind::Neutral), ZoneToneDto::Neutral);
        assert_eq!(zone_tone(ZoneKind::Relegation), ZoneToneDto::Relegation);
    }

    #[test]
    fn confianca_cobre_normal_alerta_e_ultimato() -> Result<(), Box<dyn std::error::Error>> {
        use uaifoot_core::{CoachId, ContractId, EmployerKind, Money};
        let state = crate::tests::sample_game()?.sim_state().clone();
        let hoje = state.world.data;
        let (_, f) = state.world.partidas.iter().next().ok_or("sem partida")?;
        let mk = |pressure| -> Result<Contract, Box<dyn std::error::Error>> {
            Ok(Contract {
                id: ContractId(0),
                coach_id: CoachId(0),
                employer: EmployerKind::Clube(f.mandante),
                start_date: hoje,
                end_date: hoje.add_days(730)?,
                salary: Money(0),
                club_buyout: Money(0),
                coach_buyout: Money(0),
                goal_bonus: Money(0),
                transfer_budget: Money(0),
                autonomy: 50,
                exclusive_to_club: false,
                board_confidence: 20,
                fan_confidence: 10,
                pressure,
                severance_due: Money(0),
                exit_clause: false,
                buyout_charged: Money(0),
            })
        };
        assert!(confidence(&mk(BoardPressureState::Normal)?).goal.is_none());
        let u = confidence(&mk(BoardPressureState::Ultimatum {
            min_points: 1,
            games_remaining: 1,
        })?);
        assert_eq!((u.board, u.fans), (20, 10));
        let g = u.goal.ok_or("sem meta")?;
        assert_eq!(
            (g.kind, g.min_points, g.games_remaining),
            (PressureKindDto::Ultimatum, 1, 1)
        );
        Ok(())
    }

    #[test]
    fn sem_sessao_view_vazia_e_serializa() -> Result<(), Box<dyn std::error::Error>> {
        let v = home_view(None);
        assert!(v.club.is_none() && v.feed.is_empty());
        let json: serde_json::Value = serde_json::to_value(&v)?;
        assert!(json["nextMatch"].is_null());
        assert!(json.get("balanceCents").is_none());
        Ok(())
    }

    #[test]
    fn tecnico_com_contrato_ve_clube_confianca_jogo_e_tabela()
    -> Result<(), Box<dyn std::error::Error>> {
        use uaifoot_core::{ContractId, Controle, EmployerKind, Money};
        let mut state = crate::tests::sample_game()?.sim_state().clone();
        let w = &mut state.world;
        // sem contrato de clube: desempregado, mas com a data e o feed
        let (coach, _) = w.tecnicos.iter().next().ok_or("sem tecnico")?;
        w.tecnicos.get_mut(coach)?.controle = Controle::Usuario;
        let v = home_view(Some(&state));
        assert!(v.club.is_none() && v.confidence.is_none() && v.current_date.is_some());

        let w = &mut state.world;
        let (_, fixture) = w.partidas.iter().next().ok_or("sem partida")?;
        let club = fixture.mandante;
        let hoje = w.data;
        w.contratos.insert(
            ContractId(0),
            Contract {
                id: ContractId(0),
                coach_id: coach,
                employer: EmployerKind::Clube(club),
                start_date: hoje,
                end_date: hoje.add_days(730)?,
                salary: Money(0),
                club_buyout: Money(0),
                coach_buyout: Money(0),
                goal_bonus: Money(0),
                transfer_budget: Money(0),
                autonomy: 50,
                exclusive_to_club: false,
                board_confidence: 61,
                fan_confidence: 47,
                pressure: BoardPressureState::Alert {
                    min_points: 4,
                    games_remaining: 3,
                },
                severance_due: Money(0),
                exit_clause: false,
                buyout_charged: Money(0),
            },
        )?;
        let v = home_view(Some(&state));
        let me = v.club.as_ref().ok_or("clube ausente")?;
        assert_eq!(me.id, club.0);
        let conf = v.confidence.ok_or("confianca ausente")?;
        assert_eq!((conf.board, conf.fans), (61, 47));
        assert_eq!(conf.goal.map(|g| g.kind), Some(PressureKindDto::Alert));
        let next = v.next_match.as_ref().ok_or("proximo jogo ausente")?;
        assert_ne!(next.opponent.id, me.id);
        let json = serde_json::to_string(&v)?;
        assert_eq!(serde_json::from_str::<HomeView>(&json)?, v);
        Ok(())
    }
}

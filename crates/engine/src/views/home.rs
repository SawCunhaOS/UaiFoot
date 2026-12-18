//! A tela Inicial: proximo jogo, confianca, mini-tabela e feed do mundo.
//!
//! So dados puros: frases do feed e rotulos vem da UI. Nada de financas ou
//! mercado no marco `0.1`.

use serde::{Deserialize, Serialize};
use uaifoot_core::career::metas::competicoes_do_clube;
use uaifoot_core::rules::{StageDef, ZoneKind};
use uaifoot_core::{
    AlvoMeta, BoardPressureState, ClubId, CompetitionId, Contract, Date, EmployerKind, EstadoMeta,
    FaseId, Fixture, GameEvent, GameEventKind, InboxItemId, MatchId, Meta, SimState, World,
    situacao_metas, situacao_na_competicao,
};

use crate::dto::{Escudo, EscudoCores, MoneyCents, PadraoVisual, event_kind_to_key, format_date};
use crate::views::competitions::{chave_premio, nome_clube, nome_premiado};
use crate::views::league_table_view;

/// Quantos eventos o card do mundo mostra.
const FEED_LIMIT: usize = 12;
/// Linhas da mini-tabela, em torno do clube.
const MINI_ROWS: usize = 5;

/// O clube do usuario ou o adversario, com escudo.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HomeClubDto {
    pub id: u32,
    pub name: String,
    pub escudo: Escudo,
}

/// O proximo jogo do clube do usuario.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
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
    /// Item 19 de 16/12/2026: o jogo e classico (rivais ou tipo `Classico`).
    #[serde(default)]
    pub derby: bool,
}

/// A meta curta da diretoria, quando ha alerta ou ultimato.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PressureKindDto {
    Alert,
    Ultimatum,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortGoalDto {
    pub kind: PressureKindDto,
    pub min_points: u8,
    pub games_remaining: u8,
}

/// Confianca da diretoria e da torcida, `0..=100`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfidenceSummary {
    pub board: u8,
    pub fans: u8,
    pub goal: Option<ShortGoalDto>,
    /// K4/V8: a da diretoria 7 dias atras (a seta e o "+2 na semana" saem da
    /// diferenca); `None` sem historico.
    pub board_week_ago: Option<u8>,
    /// K4/V8: a da torcida 7 dias atras.
    pub fans_week_ago: Option<u8>,
}

/// K5/V8: o estado de uma meta.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GoalStateDto {
    OnTrack,
    AtRisk,
    Achieved,
    Failed,
}

/// K5/V8: o que a meta mede.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GoalKindDto {
    /// Terminar ate a colocacao `target`; `current` e a colocacao hoje.
    Position,
    /// Passar de `target` fases ou confrontos; `current` e quantos ja passou.
    Advances,
}

/// K5/V8: a meta da temporada numa competicao.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompetitionGoalDto {
    pub competition_id: u32,
    pub competition: String,
    pub kind: GoalKindDto,
    pub target: u16,
    pub current: Option<u16>,
    /// A da divisao, que a avaliacao do fim da temporada usa.
    pub main: bool,
    pub state: GoalStateDto,
}

/// K5/V8: a meta da folha mensal contra o teto do orcamento.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WageGoalDto {
    pub current: MoneyCents,
    pub cap: MoneyCents,
    pub state: GoalStateDto,
}

/// V3: uma competicao em que o clube esta na temporada.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HomeCompetitionDto {
    pub competition_id: u32,
    pub name: String,
    /// Indice da fase mais adiantada em que o clube entrou (`0` = primeira).
    pub phase: u16,
    pub phase_count: u16,
    /// A fase e de mata-mata (sem tabela).
    pub knockout: bool,
    /// Colocacao na liga ou no grupo; `None` no mata-mata.
    pub position: Option<u16>,
    /// Clubes na liga ou no grupo.
    pub total: u16,
    pub eliminated: bool,
    pub next_match: Option<NextMatchSummary>,
}

/// V3: a melhor proposta recebida por um atleta do clube, para o "Aceitar a
/// melhor" das Decisoes pendentes.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BestOfferDto {
    pub item_id: u32,
    /// A opcao que aceita (`InboxActionDto::action_id`).
    pub accept_action_id: u8,
    pub player_id: u32,
    pub player: String,
    pub buyer: HomeClubDto,
    pub value: MoneyCents,
    /// Propostas recebidas pendentes, esta inclusa.
    pub offers_count: u32,
}

/// V3: a melhor proposta de patrocinio pendente (o maior fixo do contrato
/// inteiro), para o "Aceitar a melhor" das Decisoes pendentes. Cada cota tem
/// varias ofertas abertas; esta e sempre a melhor da sua cota. O
/// `PedidoClube::ResponderPatrocinio` leva a cota e a marca (`brand_id`).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BestSponsorshipDto {
    /// Indice em `Cota::ALL` (master, material, secundaria, naming rights):
    /// o `PedidoClube::ResponderPatrocinio` leva a cota.
    pub cota_index: u8,
    pub brand: String,
    /// `Termos::marca`: identifica a oferta no `ResponderPatrocinio`.
    pub brand_id: u16,
    pub monthly: MoneyCents,
    pub months: u8,
    /// `AAAA-MM-DD`.
    pub deadline: String,
    /// Ofertas de patrocinio pendentes de todas as cotas, esta inclusa.
    pub offers_count: u32,
}

/// V3: o que o aviso do time diz do atleta.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TeamAlertKindDto {
    /// Um amarelo da suspensao.
    HangingYellow,
    /// `amount` = jogos a cumprir.
    Suspended,
    /// `amount` = dias para sarar.
    Injured,
    /// Condicao abaixo da de rodizio; `amount` = condicao.
    Tired,
}

/// V3: um aviso do time (pendurado, suspenso, lesionado, cansado).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamAlertDto {
    pub player_id: u32,
    pub player: String,
    pub kind: TeamAlertKindDto,
    pub amount: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ZoneToneDto {
    Promotion,
    Qualification,
    Neutral,
    Relegation,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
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
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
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
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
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
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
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
    /// V3: as competicoes em disputa, a principal primeiro.
    pub competitions: Vec<HomeCompetitionDto>,
    /// V3: a melhor proposta pendente por um atleta do clube.
    pub best_offer: Option<BestOfferDto>,
    /// V3: a melhor proposta de patrocinio pendente.
    pub best_sponsorship: Option<BestSponsorshipDto>,
    /// V3: avisos do time, por gravidade (suspenso, lesionado, pendurado,
    /// cansado) e nome.
    pub team_alerts: Vec<TeamAlertDto>,
    /// K5/V8: metas da temporada por competicao, a principal primeiro.
    pub goals: Vec<CompetitionGoalDto>,
    /// K5/V8: a meta da folha.
    pub wage_goal: Option<WageGoalDto>,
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
    let (id, _) = proxima_partida(&state.world, club)?;
    match_summary(state, club, id)
}

/// O resumo da partida `id` do ponto de vista do `club`.
fn match_summary(state: &SimState, club: ClubId, id: MatchId) -> Option<NextMatchSummary> {
    let world = &state.world;
    let f = world.partidas.get(id).ok()?;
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
        derby: world.classico(f),
    })
}

/// A posicao do jogo entre os do clube na fase, por `(data, id)`, so na
/// temporada do jogo: as partidas das 2 temporadas anteriores seguem no mundo
/// ate a compactacao e a mesma fase volta a cada ano (frente C1, item 21: a
/// rodada nao voltava a 1 depois da virada).
pub(crate) fn rodada(
    world: &World,
    club: ClubId,
    fase: FaseId,
    data: Date,
    id: MatchId,
) -> Option<u16> {
    let def = &world.competicoes.get(fase.competicao).ok()?.def;
    let temporada = uaifoot_core::competitions::temporada_em(def, data);
    let n = world
        .partidas
        .iter()
        .filter(|(i, f)| {
            f.fase == Some(fase)
                && uaifoot_core::competitions::temporada_em(def, f.data) == temporada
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
        board_week_ago: None,
        fans_week_ago: None,
    }
}

/// [`confidence`] com a de 7 dias atras (K4/V8).
fn confidence_com_semana(world: &World, c: &Contract) -> ConfidenceSummary {
    let semana = uaifoot_core::confianca_ha_uma_semana(world, c.id);
    ConfidenceSummary {
        board_week_ago: semana.map(|s| s.0),
        fans_week_ago: semana.map(|s| s.1),
        ..confidence(c)
    }
}

fn goal_state(e: EstadoMeta) -> GoalStateDto {
    match e {
        EstadoMeta::NoCaminho => GoalStateDto::OnTrack,
        EstadoMeta::EmRisco => GoalStateDto::AtRisk,
        EstadoMeta::Cumprida => GoalStateDto::Achieved,
        EstadoMeta::Falhou => GoalStateDto::Failed,
    }
}

/// K5/V8: as metas de competicao e a da folha.
fn goals(state: &SimState) -> (Vec<CompetitionGoalDto>, Option<WageGoalDto>) {
    let world = &state.world;
    let mut out = Vec::new();
    let mut folha = None;
    for s in situacao_metas(world, state.opcoes_fixas.seed) {
        match s.meta {
            Meta::Competicao {
                meta,
                atual,
                principal,
            } => {
                let (kind, target) = match meta.alvo {
                    AlvoMeta::Posicao(p) => (GoalKindDto::Position, u16::from(p)),
                    AlvoMeta::Avancos(a) => (GoalKindDto::Advances, u16::from(a)),
                };
                out.push(CompetitionGoalDto {
                    competition_id: meta.competicao.0,
                    competition: nome_competicao(world, meta.competicao),
                    kind,
                    target,
                    current: atual,
                    main: principal,
                    state: goal_state(s.estado),
                });
            }
            Meta::Folha { atual, teto } => {
                folha = Some(WageGoalDto {
                    current: MoneyCents(atual.0),
                    cap: MoneyCents(teto.0),
                    state: goal_state(s.estado),
                });
            }
        }
    }
    (out, folha)
}

fn nome_competicao(world: &World, c: CompetitionId) -> String {
    world
        .competicoes
        .get(c)
        .map(|k| k.def.nome.clone())
        .unwrap_or_default()
}

/// V3: as competicoes do clube na temporada com a fase, a posicao e o
/// proximo jogo de cada uma; a principal (a da mini-tabela) primeiro, depois
/// pela data do proximo jogo.
fn competitions(state: &SimState, club: ClubId) -> Vec<HomeCompetitionDto> {
    let world = &state.world;
    let principal = main_standings_fase(state, club).map(|f| f.competicao);
    let mut out: Vec<(bool, Option<Date>, HomeCompetitionDto)> = competicoes_do_clube(world, club)
        .into_iter()
        .map(|c| {
            let s = situacao_na_competicao(world, state.opcoes_fixas.seed, club, c);
            let proxima = world
                .partidas
                .iter()
                .filter(|(_, f)| {
                    f.resultado.is_none()
                        && f.data >= world.data
                        && f.fase.is_some_and(|x| x.competicao == c)
                        && (f.mandante == club || f.visitante == club)
                })
                .min_by_key(|(id, f)| (f.data, id.0));
            let phase_count = world
                .competicoes
                .get(c)
                .map_or(0, |k| u16::try_from(k.def.fases.len()).unwrap_or(u16::MAX));
            let dto = HomeCompetitionDto {
                competition_id: c.0,
                name: nome_competicao(world, c),
                phase: s.fase.map_or(0, |f| f.fase),
                phase_count,
                knockout: s.fase.is_some_and(|f| world.chaves.contains_key(&f)),
                position: s.posicao,
                total: s.total,
                eliminated: s.eliminado,
                next_match: proxima.and_then(|(id, _)| match_summary(state, club, id)),
            };
            (Some(c) != principal, proxima.map(|(_, f)| f.data), dto)
        })
        .collect();
    // sem proximo jogo vai para o fim
    out.sort_by_key(|(nao_principal, data, d)| {
        (*nao_principal, data.is_none(), *data, d.competition_id)
    });
    out.into_iter().map(|(_, _, d)| d).collect()
}

/// V3: a proposta recebida pendente de maior valor por um atleta do clube.
fn best_offer(state: &SimState) -> Option<BestOfferDto> {
    use uaifoot_core::mercado::{Assunto, Fase};
    let world = &state.world;
    let recebidas: Vec<(InboxItemId, &uaifoot_core::mercado::Oferta)> = world
        .mercado
        .itens
        .iter()
        .filter(|(id, _)| {
            world
                .inbox
                .get(**id)
                .is_ok_and(|i| i.estado == uaifoot_core::InboxStatus::Pendente)
        })
        .filter_map(|(&id, a)| match a {
            Assunto::Oferta {
                oferta,
                fase: Fase::Recebida,
            } => Some((id, world.mercado.ofertas.get(oferta)?)),
            _ => None,
        })
        .collect();
    let &(item, o) = recebidas
        .iter()
        .max_by_key(|(id, o)| (o.valor, std::cmp::Reverse(id.0)))?;
    Some(BestOfferDto {
        item_id: item.0,
        accept_action_id: uaifoot_core::OPCAO_ACEITAR.0,
        player_id: o.jogador.0,
        player: super::match_live::nome_jogador(world, o.jogador),
        buyer: club_dto(state, o.comprador),
        value: MoneyCents(o.valor.0),
        offers_count: u32::try_from(recebidas.len()).unwrap_or(u32::MAX),
    })
}

/// V3: a proposta de patrocinio de maior fixo total (mensal vezes meses):
/// a melhor entre as melhores de cada cota (empate: a primeira cota).
fn best_sponsorship(world: &World, club: ClubId) -> Option<BestSponsorshipDto> {
    use uaifoot_core::gestao::patrocinio;
    let p = patrocinio::do_clube(world, club);
    let o = patrocinio::Cota::ALL
        .into_iter()
        .filter_map(|c| p.oferta(c))
        .max_by_key(|o| {
            (
                patrocinio::valor_total(&o.termos),
                std::cmp::Reverse(o.termos.cota),
            )
        })?;
    Some(BestSponsorshipDto {
        cota_index: u8::try_from(o.termos.cota.indice()).unwrap_or(0),
        brand: patrocinio::nome_marca(o.termos.cota, o.termos.marca),
        brand_id: o.termos.marca,
        monthly: MoneyCents(o.termos.mensal.0),
        months: o.termos.meses,
        deadline: format_date(o.prazo),
        offers_count: u32::try_from(p.ofertas.len()).unwrap_or(u32::MAX),
    })
}

/// V3: os avisos do elenco profissional: suspensos, lesionados, pendurados e
/// cansados (abaixo da condicao de rodizio).
fn team_alerts(world: &World, club: ClubId) -> Vec<TeamAlertDto> {
    let Ok(c) = world.clubes.get(club) else {
        return Vec::new();
    };
    let regras = world
        .regras
        .get("padrao")
        .or_else(|| world.regras.values().next());
    let limite = regras.map_or(0, |r| r.leis.amarelos_suspensao);
    let rodizio = regras.map_or(0, |r| r.tatica.condicao_rodizio);
    let mut out: Vec<TeamAlertDto> = c
        .profissionais
        .iter()
        .filter_map(|&id| {
            let p = world.jogadores.get(id).ok()?;
            let e = &p.estado;
            let (kind, amount) = if e.suspensao > 0 {
                (TeamAlertKindDto::Suspended, u16::from(e.suspensao))
            } else if e.lesao > 0 {
                (TeamAlertKindDto::Injured, e.lesao)
            } else if limite > 0 && e.amarelos + 1 == limite {
                (TeamAlertKindDto::HangingYellow, u16::from(e.amarelos))
            } else if e.condicao < rodizio {
                (TeamAlertKindDto::Tired, u16::from(e.condicao))
            } else {
                return None;
            };
            Some(TeamAlertDto {
                player_id: id.0,
                player: super::match_live::nome_jogador(world, id),
                kind,
                amount,
            })
        })
        .collect();
    let ordem = |k: TeamAlertKindDto| match k {
        TeamAlertKindDto::Suspended => 0,
        TeamAlertKindDto::Injured => 1,
        TeamAlertKindDto::HangingYellow => 2,
        TeamAlertKindDto::Tired => 3,
    };
    out.sort_by(|a, b| (ordem(a.kind), &a.player).cmp(&(ordem(b.kind), &b.player)));
    out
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

/// A fase da mini-tabela: a primeira liga aberta (sem grupos) do clube.
// ponytail: "principal" = a liga aberta de menor id de competicao em que o
// clube joga; ranquear por divisao se um pack tiver estadual e nacional juntos
fn main_standings_fase(state: &SimState, club: ClubId) -> Option<FaseId> {
    let world = &state.world;
    world
        .ligas
        .iter()
        .find(|(fase, liga)| {
            liga.clubes.contains(&club)
                && !matches!(world.fase_def(**fase), Ok(StageDef::Groups(_)) | Err(_))
        })
        .map(|(f, _)| *f)
}

fn main_standings(state: &SimState, club: ClubId) -> Option<MiniStandingsView> {
    let world = &state.world;
    let fase = main_standings_fase(state, club)?;
    {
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
    }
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
            // frente C1: o clube e a competicao
            GameEventKind::CompeticaoEncerrada {
                campeao: clube,
                competicao,
                ..
            }
            | GameEventKind::LiderGarantido {
                clube,
                fase: uaifoot_core::FaseId { competicao, .. },
                ..
            }
            | GameEventKind::ClassificadoMataMata {
                clube,
                fase: uaifoot_core::FaseId { competicao, .. },
                ..
            } => vec![
                nome_clube(world, clube),
                world
                    .competicoes
                    .get(competicao)
                    .map(|c| c.def.nome.clone())
                    .unwrap_or_default(),
            ],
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
    // a lesao, a expulsao e o gol levam o nome do jogador
    if let GameEventKind::JogadorLesionado(l)
    | GameEventKind::CartaoVermelho(l)
    | GameEventKind::GolMarcado(l) = e.kind
    {
        subjects.push(super::match_live::nome_jogador(world, l.jogador));
    }
    // frente UP: o dinheiro vai no texto (em reais, sem formato: a tela formata)
    // e o convite leva a sede
    match e.kind {
        GameEventKind::ClassificadoMataMata { premio, .. } => {
            subjects.push(premio.0.to_string());
        }
        GameEventKind::MetaDePatrocinio { bonus, .. } => subjects.push(bonus.0.to_string()),
        GameEventKind::ConviteTorneio { sede, .. } => subjects.push(nome_clube(world, sede)),
        _ => {}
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
            competitions: Vec::new(),
            best_offer: None,
            best_sponsorship: None,
            team_alerts: Vec::new(),
            goals: Vec::new(),
            wage_goal: None,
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
    let (metas, folha) = goals(state);
    HomeView {
        current_date: Some(format_date(world.data)),
        club: contrato.map(|(c, _)| club_dto(state, c)),
        next_match: contrato.and_then(|(c, _)| next_match(state, c)),
        confidence: contrato.map(|(_, c)| confidence_com_semana(world, &c)),
        main_standings: contrato.and_then(|(c, _)| main_standings(state, c)),
        feed,
        competitions: meu.map(|c| competitions(state, c)).unwrap_or_default(),
        best_offer: meu.and(best_offer(state)),
        best_sponsorship: meu.and_then(|c| best_sponsorship(world, c)),
        team_alerts: meu.map(|c| team_alerts(world, c)).unwrap_or_default(),
        goals: metas,
        wage_goal: folha,
    }
}

/// Um resultado do dia no resumo do avanco.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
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
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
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

    /// Frente UP: o bonus do mata-mata vai no texto do feed, em centavos.
    #[test]
    fn feed_do_mata_mata_traz_o_bonus() -> Result<(), Box<dyn std::error::Error>> {
        let w = crate::tests::sample_game()?.sim_state().world.clone();
        let (comp, _) = w.competicoes.iter().next().ok_or("sem competicao")?;
        let e = GameEvent {
            date: w.data,
            minute: None,
            seq: 0,
            priority: uaifoot_core::EventPriority::Feed,
            kind: GameEventKind::ClassificadoMataMata {
                clube: ClubId(0),
                fase: FaseId {
                    competicao: comp,
                    fase: 0,
                },
                premio: uaifoot_core::Money(150_000_000),
            },
        };
        let item = feed_item(&w, &e);
        assert_eq!(item.subjects.get(2).map(String::as_str), Some("150000000"));
        Ok(())
    }

    /// Frente C1, item 21: as partidas da mesma fase na temporada anterior
    /// (o mundo as guarda ate a compactacao) nao contam na rodada.
    #[test]
    fn rodada_recomeca_na_temporada_nova() -> Result<(), Box<dyn std::error::Error>> {
        let mut w = crate::tests::sample_game()?.sim_state().world.clone();
        let (comp, _) = w.competicoes.iter().next().ok_or("sem competicao")?;
        let fase = FaseId {
            competicao: comp,
            fase: 0,
        };
        let jogo = |data: Date| uaifoot_core::Fixture {
            data,
            mandante: ClubId(0),
            visitante: ClubId(1),
            tipo: uaifoot_core::TipoPartida::Liga,
            regras: String::new(),
            fase: Some(fase),
            resultado: None,
            notas: Vec::new(),
            publico: 0,
        };
        let base = w.partidas.iter().map(|(k, _)| k.0 + 1).max().unwrap_or(0);
        let hoje = w.data;
        // a 2a rodada desta temporada e, com id maior, um jogo um ano antes
        w.partidas.insert(MatchId(base), jogo(hoje))?;
        w.partidas
            .insert(MatchId(base + 1), jogo(hoje.add_days(7)?))?;
        w.partidas
            .insert(MatchId(base + 2), jogo(hoje.add_days(-365)?))?;
        let id = MatchId(base + 1);
        assert_eq!(rodada(&w, ClubId(0), fase, hoje.add_days(7)?, id), Some(2));
        Ok(())
    }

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
    fn inicio_traz_competicoes_metas_avisos_e_confianca_da_semana()
    -> Result<(), Box<dyn std::error::Error>> {
        use uaifoot_core::{Chave, Command, PlayerId, apply};
        let mut session = crate::views::gestao::tests::jogo()?;
        session.advance()?;
        let mut state = session.sim_state().clone();
        let w = &mut state.world;
        // o pack minimo nao agenda a liga: uma chave dela com o clube 0
        let (comp, _) = w.competicoes.iter().next().ok_or("sem competicao")?;
        let fase = FaseId {
            competicao: comp,
            fase: 0,
        };
        let clubes: Vec<ClubId> = w.clubes.iter().map(|(k, _)| k).take(4).collect();
        // o clube 0 favorito da chave: sem previsao de passar fase nao ha meta
        let rivais: Vec<ClubId> = clubes.iter().copied().filter(|&k| k != ClubId(0)).collect();
        for k in rivais {
            w.clubes.get_mut(k)?.profissionais.clear();
        }
        w.chaves.insert(
            fase,
            Chave {
                temporada: w.season,
                clubes,
                rodadas: Vec::new(),
            },
        );
        for c in uaifoot_core::career::metas::comandos_metas(w) {
            apply(w, c)?;
        }
        let elenco = w.clubes.get(ClubId(0))?.profissionais.clone();
        let suspenso: PlayerId = *elenco.first().ok_or("sem elenco")?;
        w.jogadores.get_mut(suspenso)?.estado.suspensao = 2;
        apply(w, Command::AdvanceDate)?;
        let v = home_view(Some(&state));
        let c = v.competitions.first().ok_or("sem competicao em disputa")?;
        assert_eq!(
            (c.competition_id, c.knockout, c.eliminated),
            (comp.0, true, false)
        );
        let g = v.goals.first().ok_or("sem meta")?;
        assert_eq!((g.competition_id, g.kind), (comp.0, GoalKindDto::Advances));
        assert!(v.wage_goal.is_some());
        assert!(
            v.team_alerts
                .first()
                .is_some_and(|a| a.player_id == suspenso.0
                    && a.kind == TeamAlertKindDto::Suspended
                    && a.amount == 2)
        );
        // a amostra de ontem e a mais antiga do contrato: vale como a da semana
        let conf = v.confidence.ok_or("sem confianca")?;
        assert!(conf.board_week_ago.is_some() && conf.fans_week_ago.is_some());
        Ok(())
    }

    #[test]
    fn melhor_patrocinio_e_o_de_maior_fixo_total() -> Result<(), Box<dyn std::error::Error>> {
        use uaifoot_core::Money;
        use uaifoot_core::gestao::patrocinio::{Cota, Oferta, Termos};
        let mut w = crate::views::gestao::tests::jogo()?
            .sim_state()
            .world
            .clone();
        let oferta = |cota, mensal, meses| Oferta {
            termos: Termos {
                cota,
                marca: 1,
                mensal: Money(mensal),
                meses,
                meta_posicao: 4,
                bonus: Money(0),
                multa: Money(0),
                divisao: 1,
                metas: Default::default(),
            },
            prazo: w.data,
        };
        // 30 x 24 = 720 vence 40 x 12 = 480
        // varias ofertas por cota: todas contam, so a melhor de cada concorre
        let ofertas = vec![
            oferta(Cota::Master, 40, 12),
            oferta(Cota::Material, 30, 24),
            oferta(Cota::Material, 20, 24),
        ];
        w.gestao.patrocinios.entry(ClubId(0)).or_default().ofertas = ofertas;
        let b = best_sponsorship(&w, ClubId(0)).ok_or("sem proposta")?;
        assert_eq!((b.cota_index, b.months, b.offers_count), (1, 24, 3));
        assert_eq!(b.monthly.0, 30);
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

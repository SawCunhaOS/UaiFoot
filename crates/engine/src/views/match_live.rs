//! O dia de jogo: o pre-jogo, a rodada ao vivo e a projecao pos-jogo de notas em meias estrelas e
//! extrato detalhado de itens. A conversao para exibicao (`f32`) acontece
//! somente aqui na camada de View (AD-3).

use std::collections::{BTreeMap, BTreeSet};

use uaifoot_core::rules::{Celula, Position, RuleSet};
use uaifoot_core::tactics::posicao_na_grade;
use uaifoot_core::{
    ClubId, CoreError, DiaAberto, Escalacao, GameEventKind, Gravidade, Impedimento, JogoAoVivo,
    Lance, MatchId, MatchPhase, MotivoProblema, PlayCall, PlayerId, PlayerMatchRating,
    RatingBreakdownItem, RatingItemKind, Reorganizacao, SACRIFICIO_PERDA_BPS, ShootoutKickOutcome,
    SimState, Team, Urgencia, World, autoescalar, bola_parada, camisas_do_clube, cor_da_camisa,
    forca_efetiva_posicao, impedimento, melhor_para, perda_bps, pode_substituir,
    reorganizar_na_expulsao, sugestoes_ao_vivo, validar_escalacao, validar_troca,
};

use crate::dto::{
    ClubFormSummaryDto, FormOutcomeDto, FormResultDto, GridCellDto, HalfTimeDto, KnockoutLegDto,
    LineupIssueDto, LiveAlertDto, LiveAlertKindDto, LiveIncidentDto, LiveInjuryDto,
    LiveKnockoutDto, LiveLeftDto, LiveMatchSummaryDto, LivePenaltyDto, LivePenaltyTakerDto,
    LivePlayerDto, LiveQueuedSubDto, LiveSentOffDto, LiveShootoutDto, LiveShootoutKickDto,
    LiveSideDto, LiveSubstitutionsDto, LiveSwapBlockDto, LiveTeamDto, MatchEventDto, MatchKitDto,
    MatchLiveDto, MatchPhaseDto, MatchStatsDto, MatchTeamStatsDto, PreMatchClubDto, PreMatchDto,
    PreMatchPlayerDto, ReorganizeKindDto, ReorganizeOptionDto, TacticsPlayerDto, TacticsSlotDto,
    TalkReactionDto, VarCallDto, VarReviewDto, format_date,
};
use crate::views::competitions::nome_clube;
use crate::views::home::{club_dto, contrato_de_clube};
use crate::views::squad::posicao_principal;
use crate::views::tactics::{
    bloqueio, bloqueio_dto, codigo, familiaridade_dto, percentual, problema_dto, sugestao_dto,
};
use crate::{EngineError, GameSession};

/// Jogos na sequencia recente.
const SEQUENCIA: usize = 5;

/// O lado do usuario no dia aberto: `0` mandante, `1` visitante.
fn lado_do_usuario(dia: &DiaAberto) -> Option<usize> {
    Some(dia.do_usuario()?.usuario.as_ref()?.lado)
}

/// Os titulares impedidos da escalacao definida, na ordem dela.
pub(crate) type Impedidos = Vec<(PlayerId, Impedimento)>;

/// A escalacao definida que impede o apito, com quem esta impedido e por que
/// ([`impedimento`], a mesma regra do comando que grava a escalacao): a do
/// clube do usuario com titular que nao pode jogar, havendo gente apta para
/// corrigi-la. Sem como corrigir (ou numa selecao, que a tela de tatica nao
/// edita), vale a troca automatica (AD-16) e o jogo segue. A estrutura (11
/// titulares, um goleiro, a grade) ja foi conferida ao gravar.
pub(crate) fn escalacao_bloqueada<'a>(
    world: &'a World,
    dia: &DiaAberto,
) -> Result<Option<(&'a Escalacao, Impedidos)>, EngineError> {
    let Some(clube) = lado_do_usuario(dia).and_then(|l| Some(dia.inscritos.get(l)?.clube)) else {
        return Ok(None);
    };
    if contrato_de_clube(world).map(|(c, _)| c) != Some(clube) {
        return Ok(None);
    }
    let Some(definida) = &world.clubes.get(clube)?.escalacao else {
        return Ok(None);
    };
    let mut impedidos = Vec::new();
    for slot in &definida.starters {
        if let Some(motivo) = impedimento(world, clube, slot.jogador)? {
            impedidos.push((slot.jogador, motivo));
        }
    }
    if impedidos.is_empty() {
        return Ok(None);
    }
    let regras = world.conjunto(&world.partidas.get(dia.partida)?.regras)?;
    let corrigivel = autoescalar(world, clube, regras, Some(&definida.formation))?
        .is_some_and(|(e, _)| e.starters.len() == usize::from(regras.leis.jogadores_em_campo));
    Ok(corrigivel.then_some((definida, impedidos)))
}

/// O clube do usuario no dia aberto e a escalacao definida dele; `None` numa
/// selecao ou sem escalacao definida (a automatica ja segue as regras).
fn escalacao_definida<'a>(
    world: &'a World,
    dia: &DiaAberto,
) -> Result<Option<(ClubId, &'a Escalacao)>, EngineError> {
    let Some(clube) = lado_do_usuario(dia).and_then(|l| Some(dia.inscritos.get(l)?.clube)) else {
        return Ok(None);
    };
    if contrato_de_clube(world).map(|(c, _)| c) != Some(clube) {
        return Ok(None);
    }
    Ok(world
        .clubes
        .get(clube)?
        .escalacao
        .as_ref()
        .map(|e| (clube, e)))
}

/// A trava de posicao da escalacao definida do usuario que impede o apito
/// (goleiro na linha ou linha no gol tendo alternativa); o mesmo texto do
/// comando recusado.
pub(crate) fn trava_de_posicao(
    world: &World,
    dia: &DiaAberto,
) -> Result<Option<&'static str>, EngineError> {
    let Some((clube, e)) = escalacao_definida(world, dia)? else {
        return Ok(None);
    };
    let regras = world.conjunto(&world.partidas.get(dia.partida)?.regras)?;
    Ok(validar_escalacao(world, clube, regras, e)?
        .into_iter()
        .find(|p| {
            p.gravidade == Gravidade::Trava
                && matches!(
                    p.motivo,
                    MotivoProblema::GoleiroNaLinha | MotivoProblema::LinhaNoGol
                )
        })
        .map(|p| p.motivo_da_trava()))
}

/// A camisa do lado `l` (`0` mandante) no dia; clube sumido, so o numero.
pub(crate) fn camisa(world: &World, dia: &DiaAberto, l: usize) -> MatchKitDto {
    let number = dia.camisas[l];
    let clube = dia
        .inscritos
        .get(l)
        .and_then(|i| world.clubes.get(i.clube).ok());
    let uniforme = clube.and_then(|c| c.uniformes.get(usize::from(number).checked_sub(1)?));
    MatchKitDto {
        number,
        available: clube.map_or(1, camisas_do_clube),
        shirt: clube.map_or_else(String::new, |c| cor_da_camisa(c, number).to_owned()),
        shorts: uniforme.map_or_else(String::new, |u| u.calcao.clone()),
        socks: uniforme.map_or_else(String::new, |u| u.meiao.clone()),
    }
}

/// O motivo de [`EngineError::InvalidLineup`] quando o apito e barrado por um
/// titular impedido.
pub fn motivo_do_bloqueio(motivo: Impedimento) -> &'static str {
    match motivo {
        Impedimento::ForaDoClube => "titular fora do clube",
        Impedimento::Lesionado => "titular lesionado",
        Impedimento::Suspenso => "titular suspenso",
        Impedimento::Convocado => "titular convocado",
    }
}

/// O confronto da partida aberta do usuario; `None` sem sessao ou sem dia de
/// jogo em curso. So le o estado.
pub fn pre_match_dto(session: Option<&GameSession>) -> Result<Option<PreMatchDto>, EngineError> {
    let Some(session) = session else {
        return Ok(None);
    };
    let Some(dia) = session.dia_aberto() else {
        return Ok(None);
    };
    let Some(lado) = lado_do_usuario(dia) else {
        return Ok(None);
    };
    let state = session.sim_state();
    let world = &state.world;
    let fixture = world.partidas.get(dia.partida)?;
    let regras = world.conjunto(&fixture.regras)?;
    let bloqueada = escalacao_bloqueada(world, dia)?;
    let mut lineup_issues = Vec::new();
    for &(id, motivo) in bloqueada.iter().flat_map(|(_, i)| i) {
        lineup_issues.push(LineupIssueDto {
            player_id: id.0,
            reason: bloqueio_dto(world, id, motivo)?,
            message: motivo_do_bloqueio(motivo).to_owned(),
        });
    }
    // as travas e avisos de posicao da escalacao definida do usuario
    let lineup_problems = match escalacao_definida(world, dia)? {
        Some((clube, e)) => validar_escalacao(world, clube, regras, e)?
            .iter()
            .filter(|p| !matches!(p.motivo, MotivoProblema::Impedido(_)))
            .map(problema_dto)
            .collect(),
        None => Vec::new(),
    };
    let travada = lineup_problems
        .iter()
        .any(|p| p.severity == crate::dto::SeverityDto::Block);
    let [casa, fora] = &dia.inscritos;
    let clube = |l: usize| -> Result<PreMatchClubDto, EngineError> {
        let inscritos = if l == 0 { casa } else { fora };
        let usuario = l == lado;
        // barrado o apito, a tela mostra a definida, com quem esta impedido
        let escalacao = bloqueada
            .as_ref()
            .filter(|_| usuario)
            .map(|(e, _)| *e)
            .or(inscritos.tatica.as_ref());
        let kit = camisa(world, dia, l);
        projetar_clube(state, inscritos.clube, usuario, regras, escalacao, kit)
    };
    let competicao = fixture
        .fase
        .and_then(|fase| world.competicoes.get(fase.competicao).ok())
        .map(|c| c.def.nome.clone());
    let can_adjust =
        contrato_de_clube(world).map(|(c, _)| c) == dia.inscritos.get(lado).map(|l| l.clube);
    Ok(Some(PreMatchDto {
        match_id: dia.partida.0,
        date: format_date(fixture.data),
        competition_name: competicao.unwrap_or_default(),
        grid: regras
            .tatica
            .grade
            .iter()
            .map(|row| row.iter().map(|&p| codigo(p)).collect())
            .collect(),
        home: clube(0)?,
        away: clube(1)?,
        started: session.pre_jogo().is_none(),
        can_adjust,
        can_start: session.pre_jogo().is_some() && lineup_issues.is_empty() && !travada,
        lineup_block_reason: bloqueada.as_ref().map(|_| "ineligibleStarter".to_owned()),
        lineup_issues,
        lineup_problems,
        derby: world.classico(fixture),
        attendance: world.publico(state.opcoes_fixas.seed, fixture),
        head_to_head: confrontos(world, fixture.mandante, fixture.visitante),
    }))
}

fn projetar_clube(
    state: &SimState,
    id: ClubId,
    usuario: bool,
    regras: &RuleSet,
    escalacao: Option<&Escalacao>,
    kit: MatchKitDto,
) -> Result<PreMatchClubDto, EngineError> {
    let world = &state.world;
    let numeracao = crate::views::squad::numeros_exibidos(world, id)?;
    let mut slots: Vec<_> = escalacao.map_or_else(Vec::new, |e| e.starters.iter().collect());
    slots.sort_by_key(|s| s.celula.map(|c| (c.row, c.col)));
    let mut lineup = Vec::with_capacity(slots.len());
    let mut soma = 0u32;
    for slot in slots {
        let player = world.jogadores.get(slot.jogador)?;
        let na_grade: Option<Position> = posicao_na_grade(&regras.tatica, slot.celula);
        let posicao = na_grade.unwrap_or_else(|| posicao_principal(world, player));
        let forca = forca_efetiva_posicao(player, posicao, &world.regras_jogadores);
        soma += u32::from(forca);
        let familiaridade = player.familiaridade(posicao);
        let perda = perda_bps(player, posicao, &world.regras_jogadores);
        lineup.push(PreMatchPlayerDto {
            overall: percentual(forca),
            player: TacticsPlayerDto {
                id: slot.jogador.0,
                name: world.nomes.get(player.nome)?.to_owned(),
                shirt_number: numeracao.get(&slot.jogador).copied(),
                pos: codigo(posicao_principal(world, player)),
                condition: player.estado.condicao,
                // do adversario so sai o provavel XI, nunca o departamento medico
                block: if usuario {
                    bloqueio(world, id, slot.jogador)?
                } else {
                    None
                },
                slot: na_grade.map(|p| TacticsSlotDto {
                    cell: slot.celula.map(|c| GridCellDto {
                        col: c.col,
                        row: c.row,
                    }),
                    pos: codigo(p),
                    familiarity: familiaridade_dto(familiaridade),
                    loss_percent: percentual(perda),
                }),
                strength: percentual(forca),
                yellow_cards: player.estado.amarelos,
                hanging: crate::views::squad::pendurado(
                    player.estado.amarelos,
                    regras.leis.amarelos_suspensao,
                ),
            },
        });
    }
    let n = u32::try_from(lineup.len().max(1)).unwrap_or(1);
    Ok(PreMatchClubDto {
        club: club_dto(state, id),
        is_user: usuario,
        kit,
        formation_id: escalacao.map_or_else(String::new, |e| e.formation.0.clone()),
        average_strength: percentual(u16::try_from(soma / n).unwrap_or(u16::MAX)),
        form: sequencia(world, id),
        lineup,
        entrosamento: uaifoot_core::gestao::entrosamento::valor(world, id),
    })
}

/// Os ultimos [`SEQUENCIA`] jogos do clube na temporada, do mais recente.
fn sequencia(world: &World, clube: ClubId) -> ClubFormSummaryDto {
    let ano = world.data.year();
    let results = jogos_do_clube(world, clube, |f| f.data.year() == ano)
        .into_iter()
        .take(SEQUENCIA)
        .collect();
    ClubFormSummaryDto { results }
}

/// FR-54: os confrontos com `rival` ainda guardados no mundo (as temporadas
/// completas do historico), do ponto de vista de `clube`, do mais recente.
fn confrontos(world: &World, clube: ClubId, rival: ClubId) -> Vec<FormResultDto> {
    jogos_do_clube(world, clube, |f| {
        f.mandante == rival || f.visitante == rival
    })
}

/// Os jogos encerrados de `clube` que passam em `filtro`, do mais recente.
fn jogos_do_clube(
    world: &World,
    clube: ClubId,
    filtro: impl Fn(&uaifoot_core::Fixture) -> bool,
) -> Vec<FormResultDto> {
    let mut jogos: Vec<_> = world
        .partidas
        .iter()
        .filter(|(_, f)| {
            f.data <= world.data && (f.mandante == clube || f.visitante == clube) && filtro(f)
        })
        .filter_map(|(id, f)| Some((id, f, f.resultado?)))
        .collect();
    jogos.sort_by_key(|(id, f, _)| std::cmp::Reverse((f.data, id.0)));
    jogos
        .into_iter()
        .map(|(id, f, r)| {
            let home = f.mandante == clube;
            let (goals_for, goals_against, adversario) = if home {
                (r.gols_mandante, r.gols_visitante, f.visitante)
            } else {
                (r.gols_visitante, r.gols_mandante, f.mandante)
            };
            FormResultDto {
                match_id: id.0,
                date: format_date(f.data),
                opponent: nome_clube(world, adversario),
                home,
                goals_for,
                goals_against,
                outcome: match goals_for.cmp(&goals_against) {
                    std::cmp::Ordering::Greater => FormOutcomeDto::Win,
                    std::cmp::Ordering::Equal => FormOutcomeDto::Draw,
                    std::cmp::Ordering::Less => FormOutcomeDto::Loss,
                },
            }
        })
        .collect()
}

/// A rodada do dia aberto, ou do ultimo encerrado ao vivo; `None` sem nenhum
/// dos dois. So le o estado.
pub fn match_live_dto(session: Option<&GameSession>) -> Result<Option<MatchLiveDto>, EngineError> {
    let Some(session) = session else {
        return Ok(None);
    };
    let (dia, finished) = match (session.dia_aberto(), session.dia_encerrado()) {
        (Some(dia), _) => (dia, false),
        (None, Some(dia)) => (dia, true),
        (None, None) => return Ok(None),
    };
    let state = session.sim_state();
    let world = &state.world;
    let fixture = world.partidas.get(dia.partida)?;
    // o lado do usuario vem do dia: numa selecao nao ha contrato de clube
    let lado = lado_do_usuario(dia);
    let mut user_match = None;
    let mut parallel_matches = Vec::new();
    let mut events = Vec::new();
    let mut stats = None;
    for jogo in &dia.jogos {
        let meu = jogo.partida == dia.partida;
        let resumo = resumo(state, jogo, lado.filter(|_| meu))?;
        if meu {
            let [casa, fora] = [fixture.mandante, fixture.visitante];
            stats = Some(MatchStatsDto {
                home: estatisticas(jogo, 0, casa),
                away: estatisticas(jogo, 1, fora),
            });
            events = (0..)
                .zip(&jogo.eventos)
                .map(|(seq, &ev)| evento(world, seq, ev))
                .collect();
            com_garcom(&mut events);
            user_match = Some(resumo);
        } else {
            parallel_matches.push(resumo);
        }
    }
    let (Some(user_match), Some(stats)) = (user_match, stats) else {
        return Ok(None);
    };
    let competition_name = fixture
        .fase
        .and_then(|fase| world.competicoes.get(fase.competicao).ok())
        .map(|c| c.def.nome.clone());
    let started = finished || session.pre_jogo().is_none();
    let user_team = if started && !finished {
        time_do_usuario(state, dia)?
    } else {
        None
    };
    Ok(Some(MatchLiveDto {
        match_id: dia.partida.0,
        date: format_date(fixture.data),
        competition_name: competition_name.unwrap_or_default(),
        started,
        finished,
        user_match,
        events,
        stats,
        parallel_matches,
        user_team,
        home_kit: camisa(world, dia, 0),
        away_kit: camisa(world, dia, 1),
        alerts: if started && !finished {
            avisos(state, dia)
        } else {
            Vec::new()
        },
        knockout: mata_mata(world, dia),
        shootout: dia
            .do_usuario()
            .and_then(|estado| disputa(world, estado, lado)),
    }))
}

/// 4.3, item 4: a rodada da chave, ida ou volta e o agregado da partida do
/// usuario; `None` fora de uma fase eliminatoria aberta.
pub(crate) fn mata_mata(world: &World, dia: &DiaAberto) -> Option<LiveKnockoutDto> {
    let partida = dia.partida;
    let fase = world.partidas.get(partida).ok()?.fase?;
    let chave = world.chaves.get(&fase)?;
    let (rodada, confronto) = chave.rodadas.iter().enumerate().find_map(|(i, r)| {
        let c = r
            .iter()
            .find(|c| c.ida == partida || c.volta == Some(partida))?;
        Some((i, *c))
    })?;
    let leg = match confronto.volta {
        None => KnockoutLegDto::Single,
        Some(_) if confronto.ida == partida => KnockoutLegDto::First,
        Some(_) => KnockoutLegDto::Second,
    };
    let placar = dia.do_usuario().map(|s| (s.times[0].gols, s.times[1].gols));
    // na volta o mandante e o visitante da ida: o placar da ida se inverte
    let ida = (leg == KnockoutLegDto::Second)
        .then(|| world.partidas.get(confronto.ida).ok()?.resultado)
        .flatten()
        .map(|r| (r.gols_visitante, r.gols_mandante));
    let aggregate = ida.map(|(casa, fora)| {
        let (agora_casa, agora_fora) = placar.unwrap_or_default();
        (
            casa.saturating_add(agora_casa),
            fora.saturating_add(agora_fora),
        )
    });
    Some(LiveKnockoutDto {
        round: u16::try_from(rodada + 1).unwrap_or(u16::MAX),
        rounds_total: crate::views::competitions::rodadas_da_chave(chave.clubes.len()),
        leg,
        first_leg: ida,
        aggregate,
        decisive: confronto.decisivo() == partida,
    })
}

/// 4.3, itens 5 e 6: a disputa de penaltis da partida do usuario, desde a
/// entrada nela (antes da 1a cobranca, com a ordem que vai valer).
fn disputa(
    world: &World,
    estado: &uaifoot_core::MatchState,
    lado: Option<usize>,
) -> Option<LiveShootoutDto> {
    let na_disputa = estado.fase == MatchPhase::PenaltyShootout;
    if !na_disputa && estado.penaltis.is_none() {
        return None;
    }
    let clube_da_casa = estado.times[0].clube;
    let kicks: Vec<LiveShootoutKickDto> = estado
        .penaltis
        .iter()
        .flat_map(|d| &d.cobrancas)
        .scan((0u8, 0u8), |placar, c| {
            let home = c.club == clube_da_casa;
            if c.outcome == ShootoutKickOutcome::Scored {
                if home {
                    placar.0 += 1;
                } else {
                    placar.1 += 1;
                }
            }
            Some(LiveShootoutKickDto {
                order: c.order,
                home,
                taker_id: c.taker.0,
                taker_name: nome_jogador(world, c.taker),
                keeper_id: c.keeper.0,
                keeper_name: nome_jogador(world, c.keeper),
                outcome: c.outcome.into(),
                score: *placar,
            })
        })
        .collect();
    let score = estado
        .penaltis
        .as_ref()
        .map_or((0, 0), |d| (d.placar[0], d.placar[1]));
    // antes da 1a cobranca a fila ainda nao foi montada: a de agora e a que vale
    let fila = |l: usize| match &estado.penaltis {
        Some(d) => d.filas[l].clone(),
        None => estado.proximos_cobradores(world, l),
    };
    let user_order = lado.map_or_else(Vec::new, |l| {
        (1u8..)
            .zip(fila(l))
            .map(|(i, id)| LivePenaltyTakerDto {
                player_id: id.0,
                name: nome_jogador(world, id),
                pos: posicao_de(world, id),
                order: Some(i),
            })
            .collect()
    });
    let user_kicked = lado.is_some_and(|l| {
        let clube = estado.times[l].clube;
        kicks.iter().any(|k| k.home == (clube == clube_da_casa))
    });
    let next_home = estado
        .penaltis
        .as_ref()
        .filter(|_| na_disputa)
        .map(|d| (d.primeiro + d.cobrancas.len()) % 2 == 0);
    let winner_home = estado
        .vencedor_desempate
        .filter(|_| !na_disputa)
        .map(|v| v == clube_da_casa);
    Some(LiveShootoutDto {
        score,
        series: estado.leis.desempate.penaltis_cobrancas,
        kicks,
        next_home,
        user_order,
        can_reorder: na_disputa && lado.is_some() && !user_kicked,
        winner_home,
    })
}

/// A celula de cada atleta do usuario na partida: a da escalacao, herdada por
/// quem entra no lugar. Quem sobra (goleiro improvisado) vai para uma vaga da
/// sua posicao.
fn celulas(
    regras: &RuleSet,
    escalacao: Option<&Escalacao>,
    jogo: &JogoAoVivo,
    time: &Team,
) -> BTreeMap<PlayerId, Option<Celula>> {
    let mut mapa: BTreeMap<PlayerId, Option<Celula>> = escalacao
        .iter()
        .flat_map(|e| e.starters.iter().map(|s| (s.jogador, s.celula)))
        .collect();
    for &evento in &jogo.eventos {
        if let GameEventKind::SubstituicaoFeita { lance, entrou } = evento
            && lance.clube == time.clube
            && let Some(celula) = mapa.remove(&lance.jogador)
        {
            mapa.insert(entrou, celula);
        }
    }
    let presentes = || time.jogadores.iter().chain(time.fora.iter().map(|f| &f.0));
    let mut usadas = BTreeSet::new();
    let mut saida = BTreeMap::new();
    for j in presentes() {
        let celula = match mapa.get(&j.id) {
            _ if j.posicao == Position::Gol => Some(None),
            Some(&Some(c)) if posicao_na_grade(&regras.tatica, Some(c)) == Some(j.posicao) => {
                Some(Some(c))
            }
            _ => None,
        };
        if let Some(celula) = celula
            && usadas.insert(celula)
        {
            saida.insert(j.id, celula);
        }
    }
    let mut grade: Vec<(Celula, Position)> = (0u8..)
        .zip(&regras.tatica.grade)
        .flat_map(|(row, cols)| {
            (0u8..)
                .zip(cols)
                .map(move |(col, &p)| (Celula { col, row }, p))
        })
        .collect();
    // as celulas da formacao primeiro: quem a IA moveu na expulsao (posicao
    // nova, escalacao velha) cai na vaga do expulso, nao fora da formacao
    // (frente 14A: senao o campo mostrava duas vagas vazias)
    if let Some(f) =
        escalacao.and_then(|e| regras.tatica.formacoes.iter().find(|f| f.id == e.formation))
    {
        grade.sort_by_key(|(c, _)| !f.celulas.contains(c));
    }
    for j in presentes() {
        if saida.contains_key(&j.id) {
            continue;
        }
        let livre = |c: &Celula| !usadas.contains(&Some(*c));
        let vaga = grade
            .iter()
            .find(|(c, p)| *p == j.posicao && livre(c))
            .or_else(|| grade.iter().find(|(c, _)| livre(c)));
        if let Some(&(c, _)) = vaga {
            usadas.insert(Some(c));
            saida.insert(j.id, Some(c));
        }
    }
    saida
}

/// As celulas da formacao de `escalacao` que ninguem em campo ocupa
/// (`mapa`, de [`celulas`]).
fn celulas_vazias(
    regras: &uaifoot_core::rules::RegrasTatica,
    escalacao: Option<&Escalacao>,
    mapa: &BTreeMap<PlayerId, Option<Celula>>,
) -> Vec<GridCellDto> {
    let Some(formacao) =
        escalacao.and_then(|e| regras.formacoes.iter().find(|f| f.id == e.formation))
    else {
        return Vec::new();
    };
    let usadas: BTreeSet<Celula> = mapa.values().flatten().copied().collect();
    formacao
        .celulas
        .iter()
        .filter(|c| !usadas.contains(c))
        .map(|c| GridCellDto {
            col: c.col,
            row: c.row,
        })
        .collect()
}

/// O time do usuario para o campo, o banco e o vestiario; `None` com a
/// partida dele encerrada.
fn time_do_usuario(state: &SimState, dia: &DiaAberto) -> Result<Option<LiveTeamDto>, EngineError> {
    let world = &state.world;
    let Some(jogo) = dia.jogos.iter().find(|j| j.partida == dia.partida) else {
        return Ok(None);
    };
    let Some(estado) = dia.do_usuario() else {
        return Ok(None);
    };
    let Some(usuario) = estado.usuario.as_ref() else {
        return Ok(None);
    };
    if estado.fase == MatchPhase::Encerrada {
        return Ok(None);
    }
    let lado = usuario.lado;
    let (Some(time), Some(inscritos)) = (estado.times.get(lado), dia.inscritos.get(lado)) else {
        return Ok(None);
    };
    let regras = world.conjunto(&world.partidas.get(dia.partida)?.regras)?;
    let escalacao = inscritos.tatica.as_ref();
    let numeracao = crate::views::squad::numeros_exibidos(world, time.clube)?;
    let mapa = celulas(regras, escalacao, jogo, time);
    let base =
        |id: PlayerId, slot: Option<TacticsSlotDto>| -> Result<TacticsPlayerDto, EngineError> {
            let player = world.jogadores.get(id)?;
            Ok(TacticsPlayerDto {
                id: id.0,
                name: world.nomes.get(player.nome)?.to_owned(),
                shirt_number: numeracao.get(&id).copied(),
                pos: codigo(posicao_principal(world, player)),
                condition: estado.condicao_em_jogo(world, id),
                block: None,
                slot,
                // a forca em jogo vem do motor; o laco abaixo a copia de
                // `LivePlayerDto::strength`
                strength: 0,
                // o acumulado antes do jogo; o cartao da partida vem a parte
                yellow_cards: player.estado.amarelos,
                hanging: crate::views::squad::pendurado(
                    player.estado.amarelos,
                    regras.leis.amarelos_suspensao,
                ),
            })
        };
    let encaixe = |id: PlayerId, posicao: Position, cell| -> Result<TacticsSlotDto, EngineError> {
        let player = world.jogadores.get(id)?;
        Ok(TacticsSlotDto {
            cell,
            pos: codigo(posicao),
            familiarity: familiaridade_dto(player.familiaridade(posicao)),
            loss_percent: percentual(perda_bps(player, posicao, &world.regras_jogadores)),
        })
    };
    // o reserva que o auxiliar poria em cada vaga (lesao ou expulsao: obrigatoria)
    let reservas: Vec<_> = time
        .banco
        .iter()
        .filter_map(|r| Some((r.id, world.jogadores.get(r.id).ok()?)))
        .collect();
    let melhor = |posicao| {
        melhor_para(world, &reservas, posicao, Urgencia::Obrigatoria, |id, _| {
            estado.condicao_em_jogo(world, id)
        })
        .map(|id| id.0)
    };
    let ficha = |id: PlayerId| estado.atuacoes.get(&id).copied();
    let mut players = Vec::new();
    let presentes = time.jogadores.iter().map(|j| (j, false));
    for (j, in_treatment) in presentes.chain(time.fora.iter().map(|f| (&f.0, true))) {
        let cell = mapa.get(&j.id).copied().flatten().map(|c| GridCellDto {
            col: c.col,
            row: c.row,
        });
        players.push(LivePlayerDto {
            player: base(j.id, Some(encaixe(j.id, j.posicao, cell)?))?,
            strength: u8::try_from(((j.forca + 50) / 100).min(100)).unwrap_or(100),
            goals: ficha(j.id).map_or(0, |a| a.gols),
            yellow_cards: ficha(j.id).map_or(0, |a| a.amarelos),
            in_treatment,
            playing_hurt: j.no_sacrificio,
            fits: Vec::new(),
            best_reserve: melhor(j.posicao),
            left: None,
        });
    }
    // quem ja saiu (expulso, lesionado, substituido) continua na lista do
    // time: o expulso nao pode sumir da tela
    let presentes: BTreeSet<PlayerId> = time
        .jogadores
        .iter()
        .map(|j| j.id)
        .chain(time.fora.iter().map(|f| f.0.id))
        .collect();
    for a in estado.atuacoes.values() {
        if a.clube != time.clube || presentes.contains(&a.jogador) {
            continue;
        }
        let left = if a.vermelho {
            LiveLeftDto::SentOff
        } else if a.lesao_dias > 0 {
            LiveLeftDto::Injured
        } else {
            LiveLeftDto::SubbedOff
        };
        players.push(LivePlayerDto {
            player: base(a.jogador, None)?,
            strength: a.forca,
            goals: a.gols,
            yellow_cards: a.amarelos,
            in_treatment: false,
            playing_hurt: false,
            fits: Vec::new(),
            best_reserve: None,
            left: Some(left),
        });
    }
    let em_campo: BTreeSet<Position> = time.jogadores.iter().map(|j| j.posicao).collect();
    let mut banco = Vec::with_capacity(time.banco.len());
    for reserva in &time.banco {
        let player = world.jogadores.get(reserva.id)?;
        let natural = posicao_principal(world, player);
        let mut fits = Vec::with_capacity(em_campo.len());
        for &posicao in &em_campo {
            fits.push(encaixe(reserva.id, posicao, None)?);
        }
        banco.push((
            natural,
            LivePlayerDto {
                player: base(reserva.id, None)?,
                strength: percentual(forca_efetiva_posicao(
                    player,
                    natural,
                    &world.regras_jogadores,
                )),
                goals: 0,
                yellow_cards: 0,
                in_treatment: false,
                playing_hurt: false,
                fits,
                best_reserve: None,
                left: None,
            },
        ));
    }
    banco.sort_by_key(|(posicao, p)| (*posicao, std::cmp::Reverse(p.strength), p.player.id));
    players.extend(banco.into_iter().map(|(_, p)| p));
    // a camisa mostra a mesma forca da lista
    for p in &mut players {
        p.player.strength = p.strength;
    }

    let leis = &estado.leis;
    let injury = match usuario.pendente {
        Some((id, days)) => Some(LiveInjuryDto {
            player_id: id.0,
            player_name: nome_jogador(world, id),
            days,
            can_substitute: estado.cabe_troca_na_lesao(world, state.opcoes_fixas.seed, lado)?,
            sacrifice_loss_percent: percentual(SACRIFICIO_PERDA_BPS),
        }),
        None => None,
    };
    let half_time = (estado.fase == MatchPhase::Intervalo).then(|| HalfTimeDto {
        talk: usuario.prelecao.map(Into::into),
        reactions: jogo
            .eventos
            .iter()
            .filter_map(|&ev| match ev {
                GameEventKind::PrelecaoOuvida { lance, reacao } => Some(TalkReactionDto {
                    player_id: lance.jogador.0,
                    player_name: nome_jogador(world, lance.jogador),
                    reaction: reacao.into(),
                    effect_percent: i8::try_from((i64::from(reacao.efeito_bps()) - 10_000) / 100)
                        .unwrap_or(0),
                }),
                _ => None,
            })
            .collect(),
    });
    Ok(Some(LiveTeamDto {
        grid: regras
            .tatica
            .grade
            .iter()
            .map(|row| row.iter().map(|&p| codigo(p)).collect())
            .collect(),
        formations: regras
            .tatica
            .formacoes
            .iter()
            .map(|f| f.id.0.clone())
            .collect(),
        formation_id: escalacao.map_or_else(String::new, |e| e.formation.0.clone()),
        posture: escalacao
            .map_or(uaifoot_core::rules::Posture::Equilibrada, |e| e.posture)
            .into(),
        players,
        substitutions: LiveSubstitutionsDto {
            used: time.trocas_feitas,
            max: estado.max_trocas(),
            windows_used: time.paradas_usadas,
            windows_max: estado.max_paradas(),
            free_window: estado.parada_livre() || time.parada_aberta,
            can_substitute: pode_substituir(estado, time),
            extra_time_subs: leis.substituicoes.prorrogacao_trocas_extra,
            extra_time_windows: leis.substituicoes.prorrogacao_paradas_extra,
            half_time_counts_window: leis.substituicoes.intervalo_conta_parada,
            min_players: leis.min_jogadores_em_campo,
        },
        can_intervene: dia.passos > 0
            && usuario.pendente.is_none()
            && usuario.penalti.is_none()
            && usuario.decisoes.is_empty()
            && estado.fase != MatchPhase::PenaltyShootout,
        injury,
        half_time,
        shootout_takers: estado
            .proximos_cobradores(world, lado)
            .into_iter()
            .map(|p| p.0)
            .collect(),
        suggestions: sugestoes_ao_vivo(world, estado, lado)
            .iter()
            .map(sugestao_dto)
            .collect(),
        blocked_swaps: trocas_travadas(world, estado, lado),
        queue: usuario
            .fila
            .iter()
            .map(|&(sai, entra)| LiveQueuedSubDto {
                out_id: sai.0,
                out_name: nome_jogador(world, sai),
                in_id: entra.0,
                in_name: nome_jogador(world, entra),
                in_pos: posicao_de(world, entra),
            })
            .collect(),
        dead_ball: bola_parada(estado),
        penalty: usuario
            .penalti
            .map(|batedor| penalti(world, estado, lado, batedor)),
        sent_off: expulsao(world, state.opcoes_fixas.seed, jogo, estado, lado),
        styles: escalacao.map_or_else(Vec::new, |e| e.styles.iter().map(|&s| s.into()).collect()),
        can_queue: dia.passos > 0
            && usuario.pendente.is_none()
            && !matches!(
                estado.fase,
                MatchPhase::PenaltyShootout | MatchPhase::Encerrada
            ),
        entrosamento: uaifoot_core::gestao::entrosamento::valor(world, time.clube),
        empty_cells: celulas_vazias(&regras.tatica, escalacao, &mapa),
    }))
}

/// A posicao natural de `id`, em codigo (`MC`, `ZAG`, ...).
fn posicao_de(world: &World, id: PlayerId) -> String {
    world
        .jogadores
        .get(id)
        .map(|p| codigo(posicao_principal(world, p)))
        .unwrap_or_default()
}

/// K2: o penalti a favor do `lado`: `batedor` (o da ordem) e, depois, os
/// outros da ordem em campo e os melhores finalizadores, tres ao todo.
fn penalti(
    world: &World,
    estado: &uaifoot_core::MatchState,
    lado: usize,
    batedor: PlayerId,
) -> LivePenaltyDto {
    let time = &estado.times[lado];
    let ordem = &time.tatica.penaltis;
    let mut outros: Vec<_> = time
        .jogadores
        .iter()
        .filter(|j| j.id != batedor && j.posicao != Position::Gol)
        .collect();
    outros.sort_by_key(|j| {
        (
            ordem
                .iter()
                .position(|&id| id == j.id)
                .unwrap_or(usize::MAX),
            std::cmp::Reverse(j.finalizacao),
            j.id,
        )
    });
    let takers = std::iter::once(batedor)
        .chain(outros.into_iter().map(|j| j.id))
        .take(3)
        .map(|id| LivePenaltyTakerDto {
            player_id: id.0,
            name: nome_jogador(world, id),
            pos: posicao_de(world, id),
            order: ordem
                .iter()
                .position(|&o| o == id)
                .and_then(|i| u8::try_from(i + 1).ok()),
        })
        .collect();
    let goleiro = estado
        .times
        .get(1 - lado)
        .and_then(|t| t.jogadores.iter().find(|j| j.posicao == Position::Gol));
    LivePenaltyDto {
        minute: estado.relogio().0,
        taker_id: batedor.0,
        takers,
        keeper_name: goleiro.map_or_else(String::new, |g| nome_jogador(world, g.id)),
    }
}

/// K2: a ultima expulsao do `lado` e as opcoes de reorganizacao de agora.
fn expulsao(
    world: &World,
    seed: u64,
    jogo: &JogoAoVivo,
    estado: &uaifoot_core::MatchState,
    lado: usize,
) -> Option<LiveSentOffDto> {
    let clube = estado.times.get(lado)?.clube;
    let (seq, lance) = (0u32..)
        .zip(&jogo.eventos)
        .filter_map(|(seq, ev)| match ev {
            GameEventKind::CartaoVermelho(l) if l.clube == clube => Some((seq, *l)),
            _ => None,
        })
        .last()?;
    let pos = estado
        .atuacoes
        .get(&lance.jogador)
        .map_or_else(String::new, |a| codigo(a.posicao));
    let nome = |id: PlayerId| Some(nome_jogador(world, id));
    let options = reorganizar_na_expulsao(world, seed, estado, lado, lance.jogador)
        .into_iter()
        .map(|o| {
            let (kind, troca) = match o.reorganizacao {
                Reorganizacao::Manter => (ReorganizeKindDto::Keep, None),
                Reorganizacao::Recompor { sai, entra } => {
                    (ReorganizeKindDto::Recompose, Some((sai, entra)))
                }
                Reorganizacao::Atacar => (ReorganizeKindDto::Attack, None),
            };
            let em_campo = |id: PlayerId| {
                estado.times[lado]
                    .jogadores
                    .iter()
                    .find(|j| j.id == id)
                    .map(|j| codigo(j.posicao))
            };
            ReorganizeOptionDto {
                kind,
                out_id: troca.map(|t| t.0.0),
                out_name: troca.and_then(|t| nome(t.0)),
                out_pos: troca.and_then(|t| em_campo(t.0)),
                in_id: troca.map(|t| t.1.0),
                in_name: troca.and_then(|t| nome(t.1)),
                in_pos: troca.map(|t| posicao_de(world, t.1)),
                suggested: o.sugerida,
            }
        })
        .collect();
    Some(LiveSentOffDto {
        seq,
        player_id: lance.jogador.0,
        player_name: nome_jogador(world, lance.jogador),
        pos,
        minute: lance.minuto,
        options,
    })
}

/// V2 (A3): os avisos do ao vivo que nao pausam, classificados: titular
/// cansado (abaixo da condicao de rodizio das regras da partida), titular
/// com amarelo no jogo, lesao leve (atendido em campo) e gol em outro jogo da
/// mesma competicao (num amistoso, de qualquer jogo do dia). Do mais antigo ao mais novo; a UI mostra cada chave uma
/// vez.
pub(crate) fn avisos(state: &SimState, dia: &DiaAberto) -> Vec<LiveAlertDto> {
    let world = &state.world;
    let (Some(estado), Some(lado)) = (dia.do_usuario(), lado_do_usuario(dia)) else {
        return Vec::new();
    };
    let Some(jogo) = dia.jogos.iter().find(|j| j.partida == dia.partida) else {
        return Vec::new();
    };
    let Ok(fixture) = world.partidas.get(dia.partida) else {
        return Vec::new();
    };
    if estado.fase == MatchPhase::Encerrada {
        return Vec::new();
    }
    let time = &estado.times[lado];
    let em_campo = |id: PlayerId| time.jogadores.iter().any(|j| j.id == id);
    let pode = pode_substituir(estado, time);
    let vazio = |kind, key: String, minute| LiveAlertDto {
        kind,
        key,
        minute,
        player_id: None,
        player_name: None,
        pos: None,
        condition: None,
        yellows: None,
        suspended_next: false,
        home_name: None,
        away_name: None,
        home_goals: None,
        away_goals: None,
        can_swap: false,
    };
    let do_usuario = |kind, key, minute, id: PlayerId| LiveAlertDto {
        player_id: Some(id.0),
        player_name: Some(nome_jogador(world, id)),
        pos: time
            .jogadores
            .iter()
            .chain(time.fora.iter().map(|f| &f.0))
            .find(|j| j.id == id)
            .map(|j| codigo(j.posicao)),
        can_swap: pode && em_campo(id),
        ..vazio(kind, key, minute)
    };
    let mut out = Vec::new();
    for (seq, ev) in (0u32..).zip(&jogo.eventos) {
        match *ev {
            GameEventKind::CartaoAmarelo(l) if l.clube == time.clube && em_campo(l.jogador) => {
                let antes = world
                    .jogadores
                    .get(l.jogador)
                    .map_or(0, |p| p.estado.amarelos);
                let no_jogo = estado.atuacoes.get(&l.jogador).map_or(0, |a| a.amarelos);
                let yellows = antes.saturating_add(no_jogo);
                out.push(LiveAlertDto {
                    yellows: Some(yellows),
                    suspended_next: yellows >= estado.leis.amarelos_suspensao,
                    ..do_usuario(
                        LiveAlertKindDto::Booked,
                        format!("amarelo:{}", l.jogador.0),
                        l.minuto,
                        l.jogador,
                    )
                });
            }
            GameEventKind::AtendimentoMedico(l) if l.clube == time.clube => {
                out.push(do_usuario(
                    LiveAlertKindDto::Knock,
                    format!("leve:{seq}"),
                    l.minuto,
                    l.jogador,
                ));
            }
            _ => {}
        }
    }
    // o cansaco e de agora: entra com o minuto de agora
    let agora = estado.relogio().0;
    let limite = world
        .conjunto(&fixture.regras)
        .map_or(0, |r| r.tatica.condicao_rodizio);
    for j in &time.jogadores {
        let cond = estado.condicao_em_jogo(world, j.id);
        if cond < limite {
            out.push(LiveAlertDto {
                condition: Some(cond),
                ..do_usuario(
                    LiveAlertKindDto::Physical,
                    format!("fisico:{}", j.id.0),
                    agora,
                    j.id,
                )
            });
        }
    }
    let competicao = fixture.fase.map(|f| f.competicao);
    for outro in &dia.jogos {
        let mesma = world
            .partidas
            .get(outro.partida)
            .ok()
            .filter(|f| competicao.is_none() || f.fase.map(|x| x.competicao) == competicao);
        let Some(f) = mesma.filter(|_| outro.partida != dia.partida) else {
            continue;
        };
        let mut placar = [0u8; 2];
        for (i, ev) in outro.eventos.iter().enumerate() {
            let (l, contra) = match *ev {
                GameEventKind::GolMarcado(l) => (l, false),
                GameEventKind::GolContraMarcado(l) => (l, true),
                _ => continue,
            };
            // o gol contra vale para o adversario do clube do lance
            let casa = (l.clube == f.mandante) != contra;
            placar[usize::from(!casa)] = placar[usize::from(!casa)].saturating_add(1);
            out.push(LiveAlertDto {
                player_id: Some(l.jogador.0),
                player_name: Some(nome_jogador(world, l.jogador)),
                home_name: Some(nome_clube(world, f.mandante)),
                away_name: Some(nome_clube(world, f.visitante)),
                home_goals: Some(placar[0]),
                away_goals: Some(placar[1]),
                ..vazio(
                    LiveAlertKindDto::OtherGoal,
                    format!("gol:{}:{i}", outro.partida.0),
                    l.minuto,
                )
            });
        }
    }
    out.sort_by_key(|a| a.minute);
    out
}

/// As trocas (quem sai, quem entra) que o motor recusaria agora por uma regra
/// de posicao: a mesma [`validar_troca`] do comando.
fn trocas_travadas(
    world: &World,
    estado: &uaifoot_core::MatchState,
    lado: usize,
) -> Vec<LiveSwapBlockDto> {
    let Some(time) = estado.times.get(lado) else {
        return Vec::new();
    };
    let mut travadas = Vec::new();
    for j in &time.jogadores {
        for r in &time.banco {
            let trava = validar_troca(world, estado, lado, j.id, r.id)
                .into_iter()
                .find(|p| p.gravidade == Gravidade::Trava && p.motivo != MotivoProblema::SemTroca);
            if let Some(trava) = trava {
                travadas.push(LiveSwapBlockDto {
                    out: j.id.0,
                    inn: r.id.0,
                    problem: problema_dto(&trava),
                });
            }
        }
    }
    travadas
}

/// O placar de `jogo`; `usuario` e o lado dele, se joga nesta partida.
fn resumo(
    state: &SimState,
    jogo: &JogoAoVivo,
    usuario: Option<usize>,
) -> Result<LiveMatchSummaryDto, EngineError> {
    let world = &state.world;
    let fixture = world.partidas.get(jogo.partida)?;
    let estado = jogo.estado.as_ref();
    let lado = |l: usize, clube: ClubId| {
        let incidente = |lance: Lance, own_goal| LiveIncidentDto {
            player_id: lance.jogador.0,
            player_name: nome_jogador(world, lance.jogador),
            minute: lance.minuto,
            stoppage: lance.acrescimo,
            own_goal,
        };
        LiveSideDto {
            club: club_dto(state, clube),
            is_user: usuario == Some(l),
            goals: estado.map_or(0, |s| s.times[l].gols),
            scorers: jogo
                .eventos
                .iter()
                .filter_map(|&ev| match ev {
                    GameEventKind::GolMarcado(g) if g.clube == clube => Some(incidente(g, false)),
                    // o gol contra vale para o adversario do clube do lance
                    GameEventKind::GolContraMarcado(g) if g.clube != clube => {
                        Some(incidente(g, true))
                    }
                    _ => None,
                })
                .collect(),
            sent_off: jogo
                .eventos
                .iter()
                .filter_map(|&ev| match ev {
                    GameEventKind::CartaoVermelho(c) if c.clube == clube => {
                        Some(incidente(c, false))
                    }
                    _ => None,
                })
                .collect(),
        }
    };
    let (minute, stoppage) = estado.map_or((0, 0), |s| s.relogio());
    Ok(LiveMatchSummaryDto {
        match_id: jogo.partida.0,
        minute,
        stoppage,
        phase: estado.map_or(MatchPhaseDto::NotPlayed, |s| match s.fase {
            MatchPhase::PrimeiroTempo => MatchPhaseDto::FirstHalf,
            MatchPhase::Intervalo => MatchPhaseDto::HalfTime,
            MatchPhase::SegundoTempo => MatchPhaseDto::SecondHalf,
            MatchPhase::ExtraFirstHalf => MatchPhaseDto::ExtraFirstHalf,
            MatchPhase::ExtraHalfTime => MatchPhaseDto::ExtraHalfTime,
            MatchPhase::ExtraSecondHalf => MatchPhaseDto::ExtraSecondHalf,
            MatchPhase::PenaltyShootout => MatchPhaseDto::Penalties,
            MatchPhase::Encerrada => MatchPhaseDto::Finished,
        }),
        shootout: estado
            .and_then(|s| s.penaltis.as_ref())
            .map(|p| (p.placar[0], p.placar[1])),
        home: lado(0, fixture.mandante),
        away: lado(1, fixture.visitante),
        derby: world.classico(fixture),
    })
}

/// As estatisticas do lado `l`, contadas dos lances.
fn estatisticas(jogo: &JogoAoVivo, l: usize, clube: ClubId) -> MatchTeamStatsDto {
    let posse = jogo.estado.as_ref().map_or([0; 2], |s| s.posse);
    let total = u32::from(posse[0]) + u32::from(posse[1]);
    // o visitante e o complemento, para somar 100 apesar do arredondamento
    let casa = (u32::from(posse[0]) * 100 + total / 2)
        .checked_div(total)
        .unwrap_or(50);
    let casa = u8::try_from(casa).unwrap_or(100);
    let mut s = MatchTeamStatsDto {
        possession: if l == 0 { casa } else { 100 - casa },
        ..MatchTeamStatsDto::default()
    };
    for &ev in &jogo.eventos {
        let Some(lance) = ev.lance() else { continue };
        let meu = lance.clube == clube;
        let n = match ev {
            GameEventKind::ChuteDado(_) if meu => &mut s.shots,
            // no alvo: o gol ou a defesa do goleiro adversario
            // ponytail: o motor so registra a defesa dificil; contar toda
            // finalizacao no alvo pede um lance proprio no core
            GameEventKind::GolMarcado(_) if meu => &mut s.on_target,
            GameEventKind::DefesaDificilFeita(_) if !meu => &mut s.on_target,
            GameEventKind::EscanteioConquistado(_) if meu => &mut s.corners,
            GameEventKind::FaltaCometida(_) | GameEventKind::VantagemConcedida(_) if meu => {
                &mut s.fouls
            }
            GameEventKind::CartaoAmarelo(_) if meu => &mut s.yellow_cards,
            GameEventKind::CartaoVermelho(_) if meu => &mut s.red_cards,
            _ => continue,
        };
        *n = n.saturating_add(1);
    }
    s
}

pub(super) fn nome_jogador(world: &World, id: PlayerId) -> String {
    world
        .jogadores
        .get(id)
        .ok()
        .and_then(|p| world.nomes.get(p.nome).ok())
        .unwrap_or_default()
        .to_owned()
}

/// `VermelhoDireto` -> `vermelhoDireto`, de uma variante sem dados.
fn chave(variante: impl std::fmt::Debug) -> String {
    let mut s = format!("{variante:?}");
    if let Some(inicial) = s.get_mut(..1) {
        inicial.make_ascii_lowercase();
    }
    s
}

fn marcacao(world: &World, call: PlayCall) -> VarCallDto {
    let (code, atleta) = match call {
        PlayCall::Amarelo(id) => ("amarelo".to_owned(), Some(id)),
        PlayCall::Vermelho(id) => ("vermelho".to_owned(), Some(id)),
        outra => (chave(outra), None),
    };
    VarCallDto {
        code,
        player_name: atleta.map(|id| nome_jogador(world, id)),
    }
}

/// O motor registra a assistencia logo depois do gol: o garcom vai junto no
/// gol, como `other`. So leitura; o lance proprio continua na lista.
fn com_garcom(events: &mut [MatchEventDto]) {
    for i in 1..events.len() {
        let (antes, depois) = events.split_at_mut(i);
        let (gol, assist) = (&mut antes[i - 1], &depois[0]);
        if gol.kind == "golMarcado" && assist.kind == "assistenciaFeita" {
            gol.other_id = assist.player_id;
            gol.other_name.clone_from(&assist.player_name);
        }
    }
}

fn evento(world: &World, seq: u32, ev: GameEventKind) -> MatchEventDto {
    let clube = |c: ClubId| Some(nome_clube(world, c));
    let mut dto = MatchEventDto {
        seq,
        kind: chave(ev.kind()),
        ..MatchEventDto::default()
    };
    if let Some(l) = ev.lance() {
        dto.minute = Some(l.minuto);
        dto.stoppage = l.acrescimo;
        dto.club_name = clube(l.clube);
        dto.player_id = Some(l.jogador.0);
        dto.player_name = Some(nome_jogador(world, l.jogador));
    }
    match ev {
        GameEventKind::SubstituicaoFeita { entrou, .. } => {
            dto.other_id = Some(entrou.0);
            dto.other_name = Some(nome_jogador(world, entrou));
        }
        GameEventKind::DecisaoRevisada {
            tipo,
            modo,
            segundos,
            campo,
            decisao,
            ..
        } => {
            dto.var_review = Some(VarReviewDto {
                play: chave(tipo),
                mode: chave(modo),
                seconds: segundos,
                field_call: marcacao(world, campo),
                decision: marcacao(world, decisao),
            });
        }
        GameEventKind::PrelecaoOuvida { reacao, .. } => dto.reaction = Some(chave(reacao)),
        GameEventKind::CartaoComissao(c) => {
            dto.minute = Some(c.minuto);
            dto.stoppage = c.acrescimo;
            dto.club_name = clube(c.clube);
            dto.player_name = world
                .tecnicos
                .get(c.tecnico)
                .ok()
                .and_then(|t| world.nomes.get(t.nome).ok())
                .map(str::to_owned);
            dto.sent_off = c.vermelho;
        }
        GameEventKind::AuxiliarNoComando { clube: c, .. }
        | GameEventKind::VitoriaPorWo { vencedor: c, .. } => dto.club_name = clube(c),
        GameEventKind::PenaltyShootoutKick {
            cobranca, placar, ..
        } => {
            dto.club_name = clube(cobranca.club);
            dto.player_id = Some(cobranca.taker.0);
            dto.player_name = Some(nome_jogador(world, cobranca.taker));
            dto.other_id = Some(cobranca.keeper.0);
            dto.other_name = Some(nome_jogador(world, cobranca.keeper));
            dto.scored = Some(cobranca.outcome == ShootoutKickOutcome::Scored);
            dto.shootout_outcome = Some(cobranca.outcome.into());
            dto.shootout = Some((placar[0], placar[1]));
        }
        GameEventKind::PenaltyShootoutEnded {
            vencedor, placar, ..
        } => {
            dto.club_name = clube(vencedor);
            dto.shootout = Some((placar[0], placar[1]));
        }
        _ => {}
    }
    dto
}

/// Linha do extrato de nota de um atleta, com pontos inteiros e de exibicao.
#[derive(Clone, Debug, PartialEq)]
pub struct RatingItemView {
    pub kind: RatingItemKind,
    pub count: u8,
    /// Pontos em centesimos inteiros, exatamente como calculados no core.
    pub points_centesimos: i16,
    /// Pontos convertidos para exibicao (ex.: `+1.5`, `-0.5`, `+0.1`).
    pub points: f32,
}

/// Nota pos-jogo de um atleta com seu extrato item a item.
#[derive(Clone, Debug, PartialEq)]
pub struct PlayerRatingView {
    pub player_id: PlayerId,
    pub nome: String,
    /// `None` => `"s/n"`; `Some(1..=20)` => meias estrelas.
    pub half_stars: Option<u8>,
    /// `None` => `"s/n"`; `Some(0.5..=10.0)` em passos de `0.5`.
    pub stars: Option<f32>,
    pub items: Vec<RatingItemView>,
    pub is_man_of_the_match: bool,
}

/// Extrato completo das notas de uma partida encerrada.
#[derive(Clone, Debug, PartialEq)]
pub struct MatchRatingsView {
    pub partida: MatchId,
    pub mandante: ClubId,
    pub visitante: ClubId,
    pub craque: Option<PlayerId>,
    pub notas: Vec<PlayerRatingView>,
}

/// Projeta as notas gravadas em uma partida encerrada do [`World`].
/// Recusa com [`CoreError::MatchNotFinished`] se a partida ainda nao terminou.
pub fn match_ratings_view(
    world: &World,
    partida: MatchId,
) -> Result<MatchRatingsView, EngineError> {
    let fixture = world.partidas.get(partida)?;
    if fixture.resultado.is_none() {
        return Err(CoreError::MatchNotFinished.into());
    }
    project_match_ratings(
        world,
        partida,
        fixture.mandante,
        fixture.visitante,
        &fixture.notas,
    )
}

/// Projeta uma lista de [`PlayerMatchRating`] (por exemplo de uma partida avulsa)
/// para exibicao na UI ou CLI.
pub fn project_match_ratings(
    world: &World,
    partida: MatchId,
    mandante: ClubId,
    visitante: ClubId,
    ratings: &[PlayerMatchRating],
) -> Result<MatchRatingsView, EngineError> {
    let mut craque = None;
    let mut notas = Vec::with_capacity(ratings.len());
    for rating in ratings {
        if rating.is_man_of_the_match {
            craque = Some(rating.player_id);
        }
        let player = world.jogadores.get(rating.player_id)?;
        let nome = world.nomes.get(player.nome)?.to_owned();
        notas.push(PlayerRatingView {
            player_id: rating.player_id,
            nome,
            half_stars: rating.half_stars,
            stars: rating.half_stars.map(|h| f32::from(h) * 0.5),
            items: rating.items.iter().copied().map(item_view).collect(),
            is_man_of_the_match: rating.is_man_of_the_match,
        });
    }
    Ok(MatchRatingsView {
        partida,
        mandante,
        visitante,
        craque,
        notas,
    })
}

fn item_view(item: RatingBreakdownItem) -> RatingItemView {
    RatingItemView {
        kind: item.kind,
        count: item.count,
        points_centesimos: item.points,
        points: f32::from(item.points) / 100.0,
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use uaifoot_core::rules::ReviewablePlay;
    use uaifoot_core::{
        CoachId, CoreError, LanceComissao, MatchId, PlayerId, ShootoutKickRecord, TiebreakMode,
        VarReviewMode,
    };

    use super::*;
    use crate::tests::sample_game;
    use crate::{EngineError, player_view};

    type TestResult = Result<(), Box<dyn Error>>;

    #[test]
    fn goal_carries_the_assist_that_follows_it() {
        let ev = |kind: &str, id: u32| MatchEventDto {
            kind: kind.to_owned(),
            player_id: Some(id),
            player_name: Some(format!("j{id}")),
            ..MatchEventDto::default()
        };
        let mut events = vec![
            ev("golMarcado", 9),
            ev("assistenciaFeita", 10),
            ev("golMarcado", 7),
            ev("chuteDado", 8),
        ];
        com_garcom(&mut events);
        assert_eq!(events[0].other_id, Some(10));
        assert_eq!(events[0].other_name.as_deref(), Some("j10"));
        assert_eq!(events[2].other_id, None);
        assert_eq!(events.len(), 4);
    }

    #[test]
    fn match_live_event_dto_pins_the_representative_variants() -> TestResult {
        let session = sample_game()?;
        let world = &session.sim_state().world;
        let (clube, sai, entra) = (ClubId(0), PlayerId(0), PlayerId(1));
        let lance = Lance {
            partida: MatchId(0),
            clube,
            jogador: sai,
            minuto: 45,
            acrescimo: 2,
        };
        let base = |kind: &str| MatchEventDto {
            seq: 7,
            kind: kind.to_owned(),
            ..MatchEventDto::default()
        };
        let com_lance = |kind: &str| MatchEventDto {
            minute: Some(45),
            stoppage: 2,
            club_name: Some(nome_clube(world, clube)),
            player_id: Some(0),
            player_name: Some(nome_jogador(world, sai)),
            ..base(kind)
        };

        assert_eq!(
            evento(
                world,
                7,
                GameEventKind::SubstituicaoFeita {
                    lance,
                    entrou: entra
                }
            ),
            MatchEventDto {
                other_id: Some(1),
                other_name: Some(nome_jogador(world, entra)),
                ..com_lance("substituicaoFeita")
            }
        );
        let revisao = GameEventKind::DecisaoRevisada {
            lance,
            tipo: ReviewablePlay::VermelhoDireto,
            modo: VarReviewMode::OnFieldMonitor,
            segundos: 74,
            campo: PlayCall::SemCartao,
            decisao: PlayCall::Vermelho(entra),
        };
        assert_eq!(
            evento(world, 7, revisao),
            MatchEventDto {
                var_review: Some(VarReviewDto {
                    play: "vermelhoDireto".to_owned(),
                    mode: "onFieldMonitor".to_owned(),
                    seconds: 74,
                    field_call: VarCallDto {
                        code: "semCartao".to_owned(),
                        player_name: None,
                    },
                    decision: VarCallDto {
                        code: "vermelho".to_owned(),
                        player_name: Some(nome_jogador(world, entra)),
                    },
                }),
                ..com_lance("decisaoRevisada")
            }
        );
        let tecnico = world.tecnicos.get(CoachId(0))?;
        let comissao = GameEventKind::CartaoComissao(LanceComissao {
            partida: MatchId(0),
            clube,
            tecnico: CoachId(0),
            minuto: 45,
            acrescimo: 2,
            vermelho: true,
        });
        assert_eq!(
            evento(world, 7, comissao),
            MatchEventDto {
                player_id: None,
                player_name: Some(world.nomes.get(tecnico.nome)?.to_owned()),
                sent_off: true,
                ..com_lance("cartaoComissao")
            }
        );
        let cobranca = GameEventKind::PenaltyShootoutKick {
            partida: MatchId(0),
            cobranca: ShootoutKickRecord {
                order: 1,
                club: clube,
                taker: sai,
                keeper: entra,
                outcome: ShootoutKickOutcome::Saved,
            },
            placar: [3, 2],
        };
        assert_eq!(
            evento(world, 7, cobranca),
            MatchEventDto {
                minute: None,
                stoppage: 0,
                scored: Some(false),
                shootout: Some((3, 2)),
                // o goleiro vai no outro atleta do lance, para a narracao
                other_id: Some(entra.0),
                other_name: Some(nome_jogador(world, entra)),
                shootout_outcome: Some(crate::dto::ShootoutOutcomeDto::Saved),
                ..com_lance("penaltyShootoutKick")
            }
        );
        Ok(())
    }

    #[test]
    fn match_ratings_view_refuses_unfinished_and_projects_finished_match() -> TestResult {
        let session = sample_game()?;
        let world = &session.sim_state().world;

        // Partida marcada ainda nao foi jogada
        assert!(matches!(
            match_ratings_view(world, MatchId(0)),
            Err(EngineError::Core(CoreError::MatchNotFinished))
        ));

        // Avanca ate uma partida encerrada no calendario e projeta via `match_ratings_view`
        let mut live = sample_game()?;
        let target_date = live.sim_state().world.partidas.get(MatchId(0))?.data;
        while live.sim_state().world.data <= target_date {
            live.advance()?;
        }
        let finished_view = match_ratings_view(&live.sim_state().world, MatchId(0))?;
        assert_eq!(finished_view.partida, MatchId(0));
        assert!(finished_view.craque.is_some());
        assert!(!finished_view.notas.is_empty());

        // Partida avulsa entrega notas e extrato projetaveis
        let report = session.simulate_match(
            "jatoba-rubro",
            "atletico-brumavento",
            "padrao",
            TiebreakMode::None,
        )?;
        assert!(!report.notas.is_empty());
        let view = project_match_ratings(
            world,
            report.partida,
            report.mandante,
            report.visitante,
            &report.notas,
        )?;
        assert!(view.craque.is_some());
        assert_eq!(view.notas.len(), report.notas.len());
        for entry in &view.notas {
            if let Some(hs) = entry.half_stars {
                assert!((1..=20).contains(&hs));
                assert_eq!(entry.stars, Some(f32::from(hs) * 0.5));
                assert!(!entry.items.is_empty());
            } else {
                assert_eq!(entry.stars, None);
                assert!(entry.items.is_empty());
            }
        }
        Ok(())
    }

    #[test]
    fn player_view_hides_season_average_under_ten_games_and_shows_at_ten() -> TestResult {
        let session = sample_game()?;
        let mut world = session.sim_state().world.clone();
        let id = PlayerId(0);

        for _ in 0..8 {
            world
                .jogadores
                .get_mut(id)?
                .notas_temporada
                .registrar(Some(16));
        }
        world
            .jogadores
            .get_mut(id)?
            .notas_temporada
            .registrar(Some(15)); // 7.5
        world.jogadores.get_mut(id)?.notas_temporada.registrar(None); // "s/n"
        let before = player_view(&world, id)?;
        assert_eq!(before.jogos_avaliados, 9);
        assert_eq!(before.media_temporada, None);
        assert_eq!(before.historico_notas.last(), Some(&None));
        assert_eq!(
            before.historico_notas[before.historico_notas.len() - 2],
            Some(7.5)
        );

        world
            .jogadores
            .get_mut(id)?
            .notas_temporada
            .registrar(Some(14));
        let at_ten = player_view(&world, id)?;
        assert_eq!(at_ten.jogos_avaliados, 10);
        // (8*16 + 15 + 14) * 50 / 10 = 157 * 50 / 10 = 785 -> 7.85
        assert_eq!(at_ten.media_temporada, Some(7.85));
        assert_eq!(at_ten.historico_notas.last(), Some(&Some(7.0)));
        Ok(())
    }
}

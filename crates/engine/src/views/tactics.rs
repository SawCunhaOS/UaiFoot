//! A tatica de um clube: grade, XI, rodizio e numeracao.

use std::collections::BTreeMap;

use uaifoot_core::rules::{Formation, RuleSet};
use uaifoot_core::tactics::{Instrucao, posicao_na_grade};
use uaifoot_core::{
    Classe, Gravidade, Impedimento, MotivoProblema, MotivoSugestao, Problema, SimState, Sugestao,
    World, aplicar_rodizio, autoescalar, elegivel, escalacao_automatica, escalacao_prevista,
    forca_do_time, forca_efetiva_posicao, impedimento, ordem_penaltis, perda_bps, sugestao_rodizio,
    sugestoes, validar_escalacao,
};

use crate::dto::{
    BlockReasonDto, FamiliarityDto, GridCellDto, LineupSwapDto, LiveCommandDto,
    LiveTacticPreviewDto, MarkTargetDto, PositionClassDto, ProblemDto, ProblemReasonDto,
    SeverityDto, StanceDto, StrengthChangeDto, SuggestionDto, SuggestionReasonDto,
    TacticsBoardView, TacticsPanelDto, TacticsPlayerDto, TacticsSlotDto, TacticsStarterDto,
    TeamStrengthDto, comando_no_dia,
};
use crate::views::home::{contrato_de_clube, proxima_partida};
use crate::views::squad::posicao_principal;
use crate::{
    ClubId, EngineError, Escalacao, Familiarity, FormationId, GameSession, GridSlotAssignment,
    PlayerId, Position, Rodizio,
};

/// O estado tatico de um clube sob um conjunto de regras.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TacticsView {
    pub clube: ClubId,
    /// `grade[row][col]`: a posicao real de cada celula.
    pub grade: Vec<Vec<Position>>,
    pub formacoes: Vec<Formation>,
    /// A tatica definida pelo usuario, como estara depois da fila.
    pub definida: Option<Escalacao>,
    /// A escalacao automatica na formacao pedida; `None` sem ninguem apto.
    pub automatica: Option<Escalacao>,
    /// O XI da `definida` ou, sem ela, da `automatica`.
    pub titulares: Vec<TitularView>,
    /// Quem poupar entre os `titulares`.
    pub rodizio: Vec<Rodizio>,
    pub numeracao: BTreeMap<PlayerId, u8>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TitularView {
    pub lugar: GridSlotAssignment,
    pub nome: String,
    /// `None`: a celula nao existe na grade destas regras.
    pub posicao: Option<Position>,
    pub familiaridade: Option<Familiarity>,
    pub condicao: u8,
    /// `false`: lesionado, suspenso, convocado ou fora do clube.
    pub elegivel: bool,
    pub numero: Option<u8>,
}

/// A tatica de `clube` nas regras `regras`; `formacao` escolhe a da escalacao
/// automatica (sem ela, a da definida).
pub fn tactics_view(
    world: &World,
    clube: ClubId,
    regras: &str,
    formacao: Option<&FormationId>,
) -> Result<TacticsView, EngineError> {
    let club = world.clubes.get(clube)?;
    let conjunto = world.conjunto(regras)?;
    let tatica = &conjunto.tatica;
    let definida = escalacao_prevista(world, clube)?.cloned();
    let formacao = formacao.or(definida.as_ref().map(|e| &e.formation));
    let automatica = autoescalar(world, clube, conjunto, formacao)?.map(|(e, _)| e);
    let mut titulares = Vec::new();
    let mut rodizio = Vec::new();
    if let Some(e) = definida.as_ref().or(automatica.as_ref()) {
        for lugar in &e.starters {
            let id = lugar.jogador;
            let player = world.jogadores.get(id)?;
            let posicao = posicao_na_grade(tatica, lugar.celula);
            titulares.push(TitularView {
                lugar: lugar.clone(),
                nome: world.nomes.get(player.nome)?.to_owned(),
                posicao,
                familiaridade: posicao.map(|p| player.familiaridade(p)),
                condicao: player.estado.condicao,
                elegivel: elegivel(world, clube, id)?,
                numero: club.numeracao.get(&id).copied(),
            });
        }
        rodizio = sugestao_rodizio(world, clube, e, tatica)?;
    }
    Ok(TacticsView {
        clube,
        grade: tatica.grade.clone(),
        formacoes: tatica.formacoes.clone(),
        definida,
        automatica,
        titulares,
        rodizio,
        numeracao: club.numeracao.clone(),
    })
}

/// O campo tatico do clube do usuario; vazio sem sessao ou sem clube.
pub fn tactics_board_dto(state: Option<&SimState>) -> Result<TacticsBoardView, EngineError> {
    match state.and_then(|s| Some((&s.world, contrato_de_clube(&s.world)?.0))) {
        Some((world, clube)) => tactics_board(world, clube),
        None => Ok(TacticsBoardView::default()),
    }
}

/// O conjunto de regras que a tela de tatica projeta e valida.
pub(crate) fn regras_da_tela(world: &World) -> &str {
    if world.regras.contains_key("padrao") {
        "padrao"
    } else {
        world.regras.keys().next().map_or("padrao", String::as_str)
    }
}

fn tactics_board(world: &World, clube: ClubId) -> Result<TacticsBoardView, EngineError> {
    let view = tactics_view(world, clube, regras_da_tela(world), None)?;
    let club = world.clubes.get(clube)?;
    // a mesma numeracao do Elenco e do ao vivo: a gravada e, para quem ainda
    // nao tem camisa (o pack nao traz numeracao; so `DefinirNumero` grava),
    // a atribuicao deterministica, para o numero existir desde o dia 1
    let numeracao = crate::views::squad::numeros_exibidos(world, clube)?;
    let limite = world
        .conjunto(regras_da_tela(world))?
        .leis
        .amarelos_suspensao;
    let linha = |id: PlayerId,
                 slot: Option<TacticsSlotDto>,
                 vaga: Option<Position>|
     -> Result<TacticsPlayerDto, EngineError> {
        let player = world.jogadores.get(id)?;
        let estado = &player.estado;
        let block = bloqueio(world, clube, id)?;
        // a forca na vaga, com a perda de encaixe; no banco, na natural
        let vaga = vaga.unwrap_or_else(|| posicao_principal(world, player));
        let strength = percentual(forca_efetiva_posicao(player, vaga, &world.regras_jogadores));
        Ok(TacticsPlayerDto {
            id: id.0,
            name: world.nomes.get(player.nome)?.to_owned(),
            shirt_number: numeracao.get(&id).copied(),
            pos: codigo(posicao_principal(world, player)),
            condition: estado.condicao,
            block,
            slot,
            yellow_cards: estado.amarelos,
            hanging: crate::views::squad::pendurado(estado.amarelos, limite),
            strength,
        })
    };
    let mut players = Vec::new();
    for titular in &view.titulares {
        // celula fora da grade destas regras: o atleta aparece no banco
        let slot = titular
            .posicao
            .zip(titular.familiaridade)
            .map(|(posicao, familiaridade)| {
                let bps = world
                    .jogadores
                    .get(titular.lugar.jogador)
                    .map_or(0, |p| perda_bps(p, posicao, &world.regras_jogadores));
                TacticsSlotDto {
                    cell: titular.lugar.celula.map(|c| GridCellDto {
                        col: c.col,
                        row: c.row,
                    }),
                    pos: codigo(posicao),
                    familiarity: familiaridade_dto(familiaridade),
                    // de pontos-base para %, ao inteiro mais proximo
                    loss_percent: percentual(bps),
                }
            });
        let vaga = slot.as_ref().and(titular.posicao);
        players.push(linha(titular.lugar.jogador, slot, vaga)?);
    }
    for &id in club.profissionais.iter().chain(&club.juniores) {
        if view.titulares.iter().all(|t| t.lugar.jogador != id) {
            players.push(linha(id, None, None)?);
        }
    }
    let regras = world.conjunto(regras_da_tela(world))?;
    let em_vigor = view.definida.as_ref().or(view.automatica.as_ref());
    let panel = em_vigor
        .map(|e| painel(world, clube, regras, e))
        .transpose()?;
    let (mut suggestions, mut problems) = (Vec::new(), Vec::new());
    if let Some(e) = em_vigor {
        suggestions = sugestoes(world, clube, regras, e)?
            .iter()
            .map(sugestao_dto)
            .collect();
        problems = validar_escalacao(world, clube, regras, e)?
            .iter()
            .map(problema_dto)
            .collect();
    }
    Ok(TacticsBoardView {
        club_id: Some(clube.0),
        grid: view
            .grade
            .iter()
            .map(|row| row.iter().map(|&p| codigo(p)).collect())
            .collect(),
        players,
        panel,
        suggestions,
        problems,
    })
}

/// A [`Classe`] do motor para a UI.
pub(crate) fn classe_dto(c: Classe) -> PositionClassDto {
    match c {
        Classe::Natural => PositionClassDto::Natural,
        Classe::Boa => PositionClassDto::Good,
        Classe::Aceitavel => PositionClassDto::Acceptable,
        Classe::Ruim => PositionClassDto::Poor,
        Classe::Emergencia => PositionClassDto::Emergency,
    }
}

/// Uma [`Sugestao`] do auxiliar para a UI.
pub(crate) fn sugestao_dto(s: &Sugestao) -> SuggestionDto {
    SuggestionDto {
        out: s.troca.sai.0,
        inn: s.troca.entra.0,
        moved: s.troca.remaneja.map(|id| id.0),
        reason: match s.motivo {
            MotivoSugestao::Indisponivel => SuggestionReasonDto::Unavailable,
            MotivoSugestao::Cansado(condition) => SuggestionReasonDto::Tired { condition },
            MotivoSugestao::ForaDePosicao(bps) => SuggestionReasonDto::OutOfPosition {
                loss_percent: percentual(bps),
            },
            MotivoSugestao::Pendurado => SuggestionReasonDto::Booked,
        },
        class: classe_dto(s.troca.classe),
    }
}

/// Um [`Problema`] do motor para a UI.
pub(crate) fn problema_dto(p: &Problema) -> ProblemDto {
    ProblemDto {
        severity: match p.gravidade {
            Gravidade::Trava => SeverityDto::Block,
            Gravidade::Aviso => SeverityDto::Warning,
        },
        player_id: p.jogador.map(|id| id.0),
        pos: p.posicao.map(codigo),
        reason: match p.motivo {
            MotivoProblema::Impedido(_) => ProblemReasonDto::Unavailable,
            MotivoProblema::GoleiroNaLinha => ProblemReasonDto::KeeperOnTheLine,
            MotivoProblema::LinhaNoGol => ProblemReasonDto::OutfieldInGoal,
            MotivoProblema::ForaDePosicao(c) => ProblemReasonDto::OutOfPosition {
                class: classe_dto(c),
            },
            MotivoProblema::FormacaoSemEncaixe => ProblemReasonDto::FormationMisfit,
            MotivoProblema::SemTroca => ProblemReasonDto::NoSubstitution,
        },
        loss_percent: percentual(p.perda_bps),
    }
}

/// Por que `id` nao pode jogar por `clube` hoje; `None`: pode.
pub(crate) fn bloqueio(
    world: &World,
    clube: ClubId,
    id: PlayerId,
) -> Result<Option<BlockReasonDto>, EngineError> {
    let Some(motivo) = impedimento(world, clube, id)? else {
        return Ok(None);
    };
    Ok(Some(bloqueio_dto(world, id, motivo)?))
}

/// O [`Impedimento`] do motor com os dias ou jogos que faltam.
pub(crate) fn bloqueio_dto(
    world: &World,
    id: PlayerId,
    motivo: Impedimento,
) -> Result<BlockReasonDto, EngineError> {
    let estado = &world.jogadores.get(id)?.estado;
    Ok(match motivo {
        Impedimento::ForaDoClube => BlockReasonDto::ForaDoClube,
        Impedimento::Lesionado => BlockReasonDto::Lesionado { dias: estado.lesao },
        Impedimento::Suspenso => BlockReasonDto::Suspenso {
            jogos: estado.suspensao,
        },
        Impedimento::Convocado => BlockReasonDto::Convocado,
    })
}

pub(crate) fn familiaridade_dto(f: Familiarity) -> FamiliarityDto {
    match f {
        Familiarity::Natural => FamiliarityDto::Natural,
        Familiarity::Adaptado => FamiliarityDto::Adaptado,
        Familiarity::Improvisado => FamiliarityDto::Improvisado,
    }
}

/// Pontos-base arredondados para `0..=100`.
pub(crate) fn percentual(bps: u16) -> u8 {
    ((u32::from(bps) + 50) / 100).min(100) as u8
}

pub(crate) fn codigo(p: Position) -> String {
    format!("{p:?}").to_uppercase()
}

/// Quem sai de `antes` e quem entra em `depois`, aos pares: quem toma a celula
/// de quem saiu e, sem isso, qualquer outro que entrou.
fn trocas(antes: &Escalacao, depois: &Escalacao) -> Vec<(PlayerId, Option<PlayerId>)> {
    let fora = |de: &Escalacao, em: &Escalacao| -> Vec<GridSlotAssignment> {
        let slots = de.starters.iter();
        slots
            .filter(|s| em.starters.iter().all(|o| o.jogador != s.jogador))
            .cloned()
            .collect()
    };
    let saem = fora(antes, depois);
    let mut entram = fora(depois, antes);
    let mut pares: Vec<_> = saem
        .iter()
        .map(|sai| {
            let i = entram.iter().position(|e| e.celula == sai.celula);
            (sai.jogador, i.map(|i| entram.remove(i).jogador))
        })
        .collect();
    let mut sobras = entram.into_iter().map(|e| e.jogador);
    for (_, entra) in pares.iter_mut().filter(|(_, entra)| entra.is_none()) {
        *entra = sobras.next();
    }
    pares
}

fn painel(
    world: &World,
    clube: ClubId,
    regras: &RuleSet,
    e: &Escalacao,
) -> Result<TacticsPanelDto, EngineError> {
    let limite = regras.tatica.condicao_rodizio;
    let linha = |(sai, entra): (PlayerId, Option<PlayerId>)| -> Result<_, EngineError> {
        let fica = world.jogadores.get(entra.unwrap_or(sai))?;
        Ok(LineupSwapDto {
            out_id: sai.0,
            in_id: entra.map(|id| id.0),
            tired: fica.estado.condicao < limite,
        })
    };
    let automatica = escalacao_automatica(world, clube, regras, e)?;
    let auto_preview = trocas(e, &automatica)
        .into_iter()
        .map(linha)
        .collect::<Result<_, _>>()?;
    let (rodada, plano) = aplicar_rodizio(world, clube, regras, e.clone())?;
    // as trocas liquidas, inclusive de quem ja nao podia jogar, e os cansados
    // que o plano mantem por falta de alguem melhor
    let mut rodizio = trocas(e, &rodada);
    let fica = |id| rodada.starters.iter().any(|s| s.jogador == id);
    rodizio.extend(
        plano
            .iter()
            .filter(|r| r.entra.is_none() && fica(r.sai))
            .map(|r| (r.sai, None)),
    );
    let rotation_preview = rodizio.into_iter().map(linha).collect::<Result<_, _>>()?;
    let forca = forca_do_time(world, clube, regras, e.clone())?;
    let mut starters = Vec::with_capacity(e.starters.len());
    let mut marcados = Vec::new();
    for slot in &e.starters {
        let mut stance = None;
        let mut mark_id = None;
        for &instrucao in &slot.instrucoes {
            match instrucao {
                Instrucao::SubirAoAtaque => stance = Some(StanceDto::SubirAoAtaque),
                Instrucao::FicarNaDefesa => stance = Some(StanceDto::FicarNaDefesa),
                Instrucao::Marcar(alvo) => {
                    mark_id = Some(alvo.0);
                    marcados.push(alvo);
                }
            }
        }
        starters.push(TacticsStarterDto {
            player_id: slot.jogador.0,
            role: slot.funcao.into(),
            stance,
            mark_id,
        });
    }
    // o elenco do proximo adversario e quem ja esta marcado
    let mut alvos = match proxima_partida(world, clube) {
        Some((_, f)) => {
            let adversario = if f.mandante == clube {
                f.visitante
            } else {
                f.mandante
            };
            world.clubes.get(adversario)?.profissionais.clone()
        }
        None => Vec::new(),
    };
    for id in marcados {
        if !alvos.contains(&id) {
            alvos.push(id);
        }
    }
    let mut mark_targets = Vec::with_capacity(alvos.len());
    for id in alvos {
        let p = world.jogadores.get(id)?;
        mark_targets.push(MarkTargetDto {
            id: id.0,
            name: world.nomes.get(p.nome)?.to_owned(),
            pos: codigo(posicao_principal(world, p)),
        });
    }
    Ok(TacticsPanelDto {
        formation_id: e.formation.0.clone(),
        formations: regras
            .tatica
            .formacoes
            .iter()
            .map(|f| f.id.0.clone())
            .collect(),
        posture: e.posture.into(),
        styles: e.styles.iter().map(|&s| s.into()).collect(),
        strength: TeamStrengthDto {
            overall: forca.geral,
            defense: forca.defesa,
            midfield: forca.meio,
            attack: forca.ataque,
        },
        captain_id: e.captain.0,
        free_kick_taker_id: e.takers.falta.map(|id| id.0),
        corner_taker_id: e.takers.escanteio.map(|id| id.0),
        penalty_order: ordem_penaltis(world, e)?.iter().map(|id| id.0).collect(),
        starters,
        mark_targets,
        auto_preview,
        rotation_preview,
        rotation_threshold: limite,
    })
}

/// V7 (B8): a previa "O que muda" de `mudancas` ao vivo (formacao, postura,
/// estilos), ensaiadas na ordem numa copia do dia aberto: a forca de ataque,
/// meio e defesa do time do usuario antes e depois, pelas mesmas contas do
/// jogo (com o encaixe contra o adversario). `None` sem partida aberta; o
/// erro e o mesmo que o comando daria.
// ponytail: sem desgaste; o motor nao liga a tatica ao cansaco
pub fn live_tactic_preview(
    session: &GameSession,
    mudancas: &[LiveCommandDto],
) -> Result<Option<LiveTacticPreviewDto>, EngineError> {
    let Some(dia) = session.dia_aberto() else {
        return Ok(None);
    };
    let state = session.sim_state();
    let seed = state.opcoes_fixas.seed;
    let mut ensaio = dia.clone();
    for mudanca in mudancas {
        let comando = comando_no_dia(Some(&ensaio), mudanca.clone())?;
        ensaio = ensaio.intervir(&state.world, seed, &comando)?;
    }
    let setores = |d: &uaifoot_core::DiaAberto| {
        let estado = d.do_usuario()?;
        let time = estado.times.get(estado.usuario.as_ref()?.lado)?;
        let nota = |bps: u32| {
            u8::try_from(bps.saturating_add(50) / 100)
                .unwrap_or(100)
                .min(100)
        };
        Some([nota(time.ataque), nota(time.meio), nota(time.defesa)])
    };
    let (Some(antes), Some(depois)) = (setores(dia), setores(&ensaio)) else {
        return Ok(None);
    };
    let par = |i: usize| StrengthChangeDto {
        before: antes[i],
        after: depois[i],
    };
    Ok(Some(LiveTacticPreviewDto {
        attack: par(0),
        midfield: par(1),
        defense: par(2),
    }))
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::UserCommand;
    use crate::dto::{
        ModoJogoDto, NewGameRequest, UserCommandDto, ViewKey, apply_user_command_dto,
        mover_titular, serialize_view,
    };
    use crate::novo_jogo::new_game_from_request;
    use uaifoot_core::CallupAssignment;

    #[test]
    fn tactical_grid_session_queues_moves_and_saves_them() -> Result<(), Box<dyn Error>> {
        let vazia = serialize_view(None, ViewKey::Tactics)?;
        assert_eq!(
            vazia,
            r#"{"clubId":null,"grid":[],"players":[],"panel":null,"suggestions":[],"problems":[]}"#
        );

        let (pack, _) = crate::build_pack(&crate::tests::sample_files()?)?;
        let mut session = new_game_from_request(
            &pack,
            &NewGameRequest {
                pack_id: "mini".to_owned(),
                seed: 7,
                modo: ModoJogoDto::Livre,
                coach: None,
                options: None,
            },
        )?;
        let mover = |s: &mut crate::GameSession, player_id, cell| {
            apply_user_command_dto(s, UserCommandDto::DefinirEscalacao { player_id, cell })
        };
        assert!(matches!(
            mover(&mut session, 0, None),
            Err(crate::EngineError::Core(
                uaifoot_core::CoreError::AcaoInvalida {
                    motivo: "sem clube"
                }
            ))
        ));
        apply_user_command_dto(&mut session, UserCommandDto::EscolherClube { club_id: 0 })?;
        session.advance()?;

        let clube = ClubId(0);
        let board = |s: &crate::GameSession| tactics_board(&s.sim_state().world, clube);
        let celula = |v: &TacticsBoardView, id| {
            let p = v.players.iter().find(|p| p.id == id);
            p.and_then(|p| p.slot.as_ref()).and_then(|s| s.cell)
        };
        let antes = board(&session)?;
        let linha: Vec<u32> = antes
            .players
            .iter()
            .filter(|p| p.block.is_none() && p.slot.as_ref().is_some_and(|s| s.cell.is_some()))
            .map(|p| p.id)
            .collect();
        let [a, b, c, d, ..] = linha[..] else {
            return Err("XI curto".into());
        };
        mover(&mut session, a, celula(&antes, b))?;
        mover(&mut session, c, celula(&antes, d))?;
        let fila = board(&session)?;
        for (id, de) in [(a, b), (b, a), (c, d), (d, c)] {
            assert_eq!(celula(&fila, id), celula(&antes, de));
        }
        let json: serde_json::Value =
            serde_json::from_str(&serialize_view(Some(&session), ViewKey::Tactics)?)?;
        assert_eq!(json["clubId"], 0);
        assert_eq!(
            json["grid"].as_array().map(Vec::len),
            Some(antes.grid.len())
        );
        assert_eq!(
            json["players"].as_array().map(Vec::len),
            Some(antes.players.len())
        );

        let world = &session.sim_state().world;
        let prevista = escalacao_prevista(world, clube)?.cloned();
        assert!(world.clubes.get(clube)?.escalacao.is_none() && prevista.is_some());
        session.advance()?;
        let world = &session.sim_state().world;
        assert_eq!(world.clubes.get(clube)?.escalacao, prevista);

        // uma celula cuja posicao o atleta nao conhece
        let mut destino = None;
        for (row, cols) in (0u8..).zip(&world.conjunto("padrao")?.tatica.grade) {
            for (col, posicao) in (0u8..).zip(cols) {
                let player = world.jogadores.get(PlayerId(a))?;
                if !player.posicoes.contains_key(posicao) {
                    destino = Some(GridCellDto { col, row });
                }
            }
        }
        mover(&mut session, a, destino)?;
        let view = board(&session)?;
        let slot = view.players.iter().find(|p| p.id == a);
        let slot = slot.and_then(|p| p.slot.as_ref()).ok_or("fora do XI")?;
        // a perda e a da matriz de posicoes, nao mais o teto fixo de 25%
        let world = &session.sim_state().world;
        let celula = destino.ok_or("sem destino")?;
        let posicao = world.conjunto("padrao")?.tatica.grade[usize::from(celula.row)]
            [usize::from(celula.col)];
        let perda = perda_bps(
            world.jogadores.get(PlayerId(a))?,
            posicao,
            &world.regras_jogadores,
        );
        assert_eq!(
            (slot.familiarity, slot.loss_percent),
            (FamiliarityDto::Improvisado, percentual(perda))
        );

        let mut world = session.sim_state().world.clone();
        let estado = &mut world.jogadores.get_mut(PlayerId(a))?.estado;
        (estado.lesao, estado.lesao_desde) = (5, None);
        let nacao = world.jogadores.get(PlayerId(b))?.pais;
        world.convocacoes.push(CallupAssignment {
            nation: nacao,
            players: vec![PlayerId(b)],
            from: world.data,
            until: world.data,
            confirmada_em: world.data,
        });
        let club = world.clubes.get_mut(clube)?;
        assert!(club.selecao.is_none());
        club.profissionais.retain(|&id| id != PlayerId(c));
        let view = tactics_board(&world, clube)?;
        let bloqueio = |id| view.players.iter().find(|p| p.id == id)?.block;
        assert_eq!(bloqueio(a), Some(BlockReasonDto::Lesionado { dias: 5 }));
        assert_eq!(bloqueio(b), Some(BlockReasonDto::Convocado));
        assert_eq!(bloqueio(c), Some(BlockReasonDto::ForaDoClube));
        let titulares = tactics_view(&world, clube, "padrao", None)?.titulares;
        let convocado = titulares.iter().find(|t| t.lugar.jogador == PlayerId(b));
        assert_eq!(convocado.map(|t| t.elegivel), Some(false));
        Ok(())
    }

    #[test]
    fn tactics_view_never_suggests_keeper_for_defender() -> Result<(), Box<dyn Error>> {
        let mut world = crate::tests::sample_game()?.sim_state().world.clone();
        let clube = ClubId(0);
        let antes = tactics_board(&world, clube)?;
        let defensor = antes
            .players
            .iter()
            .find(|p| {
                p.slot
                    .as_ref()
                    .is_some_and(|s| ["ZAG", "LD", "LE"].contains(&s.pos.as_str()))
            })
            .ok_or("sem defensor")?
            .id;
        // um goleiro reserva com os atributos do defensor tenta o auxiliar
        let goleiro = antes
            .players
            .iter()
            .find(|p| p.slot.is_none() && p.pos == "GOL")
            .ok_or("sem goleiro reserva")?
            .id;
        let atributos = world.jogadores.get(PlayerId(defensor))?.atributos;
        world.jogadores.get_mut(PlayerId(goleiro))?.atributos = atributos;
        // a escalacao gravada (a automatica ja deixaria o lesionado de fora)
        let regras = world.conjunto(regras_da_tela(&world))?;
        let (escalacao, _) = autoescalar(&world, clube, regras, None)?.ok_or("sem XI")?;
        world.clubes.get_mut(clube)?.escalacao = Some(escalacao);
        world.jogadores.get_mut(PlayerId(defensor))?.estado.lesao = 10;

        let view = tactics_board(&world, clube)?;
        let pelo_defensor: Vec<_> = view
            .suggestions
            .iter()
            .filter(|s| s.out == defensor)
            .collect();
        assert!(!pelo_defensor.is_empty(), "o lesionado sem sugestao");
        for s in &view.suggestions {
            assert_ne!(s.inn, goleiro, "{s:?}");
            assert_ne!(s.moved, Some(goleiro), "{s:?}");
        }
        Ok(())
    }

    #[test]
    fn tactical_grid_command_swaps_and_labels_familiarity() -> Result<(), Box<dyn Error>> {
        let mut world = crate::tests::sample_game()?.sim_state().world.clone();
        let clube = ClubId(0);
        let antes = tactics_board(&world, clube)?;
        let titulares: Vec<_> = antes.players.iter().filter(|p| p.slot.is_some()).collect();
        assert_eq!(titulares.len(), 11);
        let [a, b] = [1, 2].map(|i| titulares[i]);
        let celula = |p: &TacticsPlayerDto| p.slot.as_ref().and_then(|s| s.cell);

        let (id, destino) = (PlayerId(a.id), celula(b));
        let escalacao = mover_titular(&world, clube, id, destino)?;
        world
            .comandos_do_usuario
            .push(UserCommand::DefinirEscalacao { clube, escalacao });
        let depois = tactics_board(&world, clube)?;
        let de = |id| depois.players.iter().find(|p| p.id == id).and_then(celula);
        assert_eq!((de(a.id), de(b.id)), (celula(b), celula(a)));
        for slot in depois.players.iter().filter_map(|p| p.slot.as_ref()) {
            let esperado = match slot.familiarity {
                FamiliarityDto::Natural => 0,
                FamiliarityDto::Adaptado => 10,
                FamiliarityDto::Improvisado => 25,
            };
            assert_eq!(slot.loss_percent, esperado);
        }

        world.jogadores.get_mut(id)?.estado.suspensao = 2;
        let view = tactics_board(&world, clube)?;
        let bloqueio = view.players.iter().find(|p| p.id == a.id);
        assert_eq!(
            bloqueio.and_then(|p| p.block),
            Some(BlockReasonDto::Suspenso { jogos: 2 })
        );
        assert!(matches!(
            mover_titular(&world, clube, id, destino),
            Err(crate::EngineError::Core(
                uaifoot_core::CoreError::PlayerIneligible { .. }
            ))
        ));
        Ok(())
    }

    #[test]
    fn tactics_panels_commands_update_strength_takers_and_rotation() -> Result<(), Box<dyn Error>> {
        use crate::dto::{PostureDto, StanceDto, TacticChangeDto};

        let (pack, _) = crate::build_pack(&crate::tests::sample_files()?)?;
        let mut session = new_game_from_request(
            &pack,
            &NewGameRequest {
                pack_id: "mini".to_owned(),
                seed: 7,
                modo: ModoJogoDto::Livre,
                coach: None,
                options: None,
            },
        )?;
        apply_user_command_dto(&mut session, UserCommandDto::EscolherClube { club_id: 0 })?;
        session.advance()?;
        let clube = ClubId(0);
        let painel = |s: &crate::GameSession| -> Result<TacticsPanelDto, Box<dyn Error>> {
            let board = tactics_board(&s.sim_state().world, clube)?;
            Ok(board.panel.ok_or("sem painel")?)
        };
        let mudar = |s: &mut crate::GameSession, change| {
            apply_user_command_dto(s, UserCommandDto::DefinirTatica { change })
        };
        let antes = painel(&session)?;
        assert!(antes.strength.overall > 0);
        assert_eq!(
            (antes.penalty_order.len(), antes.rotation_threshold),
            (11, 70)
        );

        mudar(
            &mut session,
            TacticChangeDto::Postura {
                posture: PostureDto::TudoAoAtaque,
            },
        )?;
        let mut ordem = antes.penalty_order.clone();
        ordem.swap(0, 1);
        mudar(
            &mut session,
            TacticChangeDto::Penaltis {
                player_ids: ordem.clone(),
            },
        )?;
        let formacao = antes.formations.last().ok_or("sem formacao")?.clone();
        mudar(
            &mut session,
            TacticChangeDto::Formacao {
                formation_id: formacao.clone(),
            },
        )?;
        let depois = painel(&session)?;
        assert_eq!(depois.formation_id, formacao);
        assert_eq!(depois.penalty_order, ordem);
        assert!(depois.strength.defense < antes.strength.defense);
        session.advance()?;
        assert_eq!(painel(&session)?.penalty_order, ordem);

        // instrucao e marcacao voltam na leitura; os alvos sao o proximo adversario
        let world = &session.sim_state().world;
        let (_, f) = proxima_partida(world, clube).ok_or("sem proximo jogo")?;
        let adversario = if f.mandante == clube {
            f.visitante
        } else {
            f.mandante
        };
        let elenco: Vec<u32> = world
            .clubes
            .get(adversario)?
            .profissionais
            .iter()
            .map(|id| id.0)
            .collect();
        let atual = painel(&session)?;
        let alvos: Vec<u32> = atual.mark_targets.iter().map(|m| m.id).collect();
        assert_eq!(alvos, elenco);
        let (titular, alvo) = (atual.starters[5].player_id, elenco[1]);
        mudar(
            &mut session,
            TacticChangeDto::Instrucoes {
                player_id: titular,
                stance: Some(StanceDto::FicarNaDefesa),
                mark_id: Some(alvo),
            },
        )?;
        let lido = painel(&session)?;
        let slot = lido.starters.iter().find(|s| s.player_id == titular);
        let slot = slot.ok_or("fora do XI")?;
        assert_eq!(
            (slot.stance, slot.mark_id),
            (Some(StanceDto::FicarNaDefesa), Some(alvo))
        );
        session.advance()?;
        Ok(())
    }

    /// Story 21.3: exportar e importar a tatica; o arquivo invalido e
    /// recusado sem mudar nada, o valido vira um comando do replay.
    #[test]
    fn tactic_file_exports_and_imports_through_the_replay() -> Result<(), Box<dyn Error>> {
        use crate::dto::{PostureDto, TacticChangeDto};

        let (pack, _) = crate::build_pack(&crate::tests::sample_files()?)?;
        let mut session = new_game_from_request(
            &pack,
            &NewGameRequest {
                pack_id: "mini".to_owned(),
                seed: 7,
                modo: ModoJogoDto::Livre,
                coach: None,
                options: None,
            },
        )?;
        apply_user_command_dto(&mut session, UserCommandDto::EscolherClube { club_id: 0 })?;
        session.advance()?;
        let change = TacticChangeDto::Postura {
            posture: PostureDto::Retranca,
        };
        apply_user_command_dto(&mut session, UserCommandDto::DefinirTatica { change })?;
        let arquivo = crate::exportar_tatica(&session)?;
        let postura = |s: &crate::GameSession| -> Result<_, Box<dyn Error>> {
            let board = tactics_board(&s.sim_state().world, ClubId(0))?;
            Ok(board.panel.ok_or("sem painel")?.posture)
        };

        apply_user_command_dto(&mut session, UserCommandDto::AplicarEscalacaoAutomatica)?;
        let change = TacticChangeDto::Postura {
            posture: PostureDto::Ofensiva,
        };
        apply_user_command_dto(&mut session, UserCommandDto::DefinirTatica { change })?;
        for (ruim, motivo) in [
            (&b"{}"[..], "missing field `versao`"),
            (b"lixo", "expected value"),
            (
                &vec![b' '; crate::MAX_TATICA_BYTES + 1],
                "arquivo grande demais",
            ),
        ] {
            assert!(
                matches!(
                    crate::importar_tatica(&mut session, ruim),
                    Err(crate::EngineError::TaticaInvalida(m)) if m.contains(motivo)
                ),
                "{motivo}"
            );
        }
        assert_eq!(postura(&session)?, PostureDto::Ofensiva);
        let fila = session.sim_state().world.comandos_do_usuario.len();
        crate::importar_tatica(&mut session, &arquivo)?;
        assert_eq!(
            session.sim_state().world.comandos_do_usuario.len(),
            fila + 1
        );
        assert_eq!(postura(&session)?, PostureDto::Retranca);
        assert_eq!(crate::exportar_tatica(&session)?, arquivo);
        session.advance()?;
        Ok(())
    }

    #[test]
    fn tactics_panels_previews_match_what_the_commands_save() -> Result<(), Box<dyn Error>> {
        let clube = ClubId(0);
        let (pack, _) = crate::build_pack(&crate::tests::sample_files()?)?;
        let mut livre = new_game_from_request(
            &pack,
            &NewGameRequest {
                pack_id: "mini".to_owned(),
                seed: 7,
                modo: ModoJogoDto::Livre,
                coach: None,
                options: None,
            },
        )?;
        apply_user_command_dto(&mut livre, UserCommandDto::EscolherClube { club_id: 0 })?;
        livre.advance()?;
        let mut base = livre.sim_state().clone();
        // o XI gravado, para o cansaco nao mudar quem e titular
        let view = tactics_view(&base.world, clube, "padrao", None)?;
        base.world.clubes.get_mut(clube)?.escalacao = view.automatica;
        let xi = view.titulares;
        let ids: Vec<PlayerId> = xi.iter().map(|t| t.lugar.jogador).collect();
        let cansado = xi[5].lugar.jogador;
        // `condicao` do titular cansado e dos reservas; os demais titulares inteiros
        let sessao = |condicao: u8, reservas: u8| -> Result<_, Box<dyn Error>> {
            let mut state = base.clone();
            for id in state.world.clubes.get(clube)?.profissionais.clone() {
                state.world.jogadores.get_mut(id)?.estado.condicao = if id == cansado {
                    condicao
                } else if ids.contains(&id) {
                    100
                } else {
                    reservas
                };
            }
            Ok(crate::GameSession::from_sim_state(state))
        };
        for comando in [
            UserCommandDto::AplicarRodizio,
            UserCommandDto::AplicarEscalacaoAutomatica,
        ] {
            let rodizio = comando == UserCommandDto::AplicarRodizio;
            let mut session = sessao(1, 100)?;
            let painel = tactics_board(&session.sim_state().world, clube)?.panel;
            let painel = painel.ok_or("sem painel")?;
            let previa = if rodizio {
                painel.rotation_preview
            } else {
                painel.auto_preview
            };
            let troca = previa.iter().find(|t| t.out_id == cansado.0);
            let troca = troca.ok_or("o cansado nao esta na previa")?;
            assert!(troca.in_id.is_some() && !troca.tired);
            let mut esperado: Vec<u32> = ids.iter().map(|id| id.0).collect();
            for troca in &previa {
                let entra = troca.in_id.ok_or("saida sem entrada")?;
                esperado.retain(|&id| id != troca.out_id);
                esperado.push(entra);
            }
            esperado.sort_unstable();
            apply_user_command_dto(&mut session, comando)?;
            session.advance()?;
            let salva = session.sim_state().world.clubes.get(clube)?;
            let salva = salva.escalacao.as_ref().ok_or("nada gravado")?;
            let mut salvos: Vec<u32> = salva.starters.iter().map(|s| s.jogador.0).collect();
            salvos.sort_unstable();
            assert_eq!(salvos, esperado);
        }
        // sem ninguem melhor, o cansado fica e a previa avisa
        let session = sessao(30, 10)?;
        let painel = tactics_board(&session.sim_state().world, clube)?.panel;
        let previa = painel.ok_or("sem painel")?.rotation_preview;
        assert_eq!(
            previa,
            [LineupSwapDto {
                out_id: cansado.0,
                in_id: None,
                tired: true,
            }]
        );
        Ok(())
    }

    #[test]
    fn tactics_panels_swaps_pair_by_cell() -> Result<(), Box<dyn Error>> {
        let world = crate::tests::sample_game()?.sim_state().world.clone();
        let antes = tactics_view(&world, ClubId(0), "padrao", None)?
            .automatica
            .ok_or("sem XI")?;
        let mut depois = antes.clone();
        let (a, b) = (0, 10);
        depois.starters[a].jogador = PlayerId(900);
        depois.starters[b].jogador = PlayerId(901);
        // a ordem da lista nao decide o par
        depois.starters.reverse();
        assert_eq!(
            trocas(&antes, &depois),
            [
                (antes.starters[a].jogador, Some(PlayerId(900))),
                (antes.starters[b].jogador, Some(PlayerId(901))),
            ]
        );
        Ok(())
    }

    #[test]
    fn tactics_board_has_shirt_numbers_from_day_one() -> Result<(), Box<dyn Error>> {
        let session = crate::tests::sample_game()?;
        let world = &session.sim_state().world;
        let clube = ClubId(0);
        // o pack nao traz numeracao e ninguem a gravou ainda
        assert!(world.clubes.get(clube)?.numeracao.is_empty());
        let board = tactics_board(world, clube)?;
        let numeros: Vec<u8> = board
            .players
            .iter()
            .filter_map(|p| p.shirt_number)
            .collect();
        assert_eq!(numeros.len(), board.players.len(), "todo atleta com camisa");
        let unicos: std::collections::BTreeSet<_> = numeros.iter().collect();
        assert_eq!(unicos.len(), numeros.len(), "camisas sem repeticao");
        // o mesmo numero do Elenco
        let elenco = crate::views::squad::numeros_exibidos(world, clube)?;
        for p in &board.players {
            assert_eq!(p.shirt_number, elenco.get(&PlayerId(p.id)).copied());
        }
        Ok(())
    }

    #[test]
    fn tactics_board_marks_hanging_by_the_rules_limit() -> Result<(), Box<dyn Error>> {
        let session = crate::tests::sample_game()?;
        let mut world = session.sim_state().world.clone();
        let clube = ClubId(0);
        let limite = world
            .conjunto(regras_da_tela(&world))?
            .leis
            .amarelos_suspensao;
        let elenco = world.clubes.get(clube)?.profissionais.clone();
        let [pendurado, um, ..] = elenco[..] else {
            return Err("elenco curto".into());
        };
        world.jogadores.get_mut(pendurado)?.estado.amarelos = limite - 1;
        world.jogadores.get_mut(um)?.estado.amarelos = 1;
        let board = tactics_board(&world, clube)?;
        let linha = |id: PlayerId| board.players.iter().find(|p| p.id == id.0);
        let p = linha(pendurado).ok_or("sem atleta")?;
        assert_eq!((p.yellow_cards, p.hanging), (limite - 1, true));
        // com limite 3, um amarelo so ainda nao pendura
        assert_eq!(linha(um).map(|p| p.hanging), Some(limite <= 2));
        let resto = board
            .players
            .iter()
            .filter(|p| ![pendurado.0, um.0].contains(&p.id));
        assert!(resto.clone().all(|p| !p.hanging && p.yellow_cards == 0));
        Ok(())
    }

    #[test]
    fn tactics_board_strength_is_the_one_in_the_slot() -> Result<(), Box<dyn Error>> {
        let session = crate::tests::sample_game()?;
        let world = &session.sim_state().world;
        let board = tactics_board(world, ClubId(0))?;
        let regras = &world.regras_jogadores;
        for p in &board.players {
            let player = world.jogadores.get(PlayerId(p.id))?;
            // titular: na vaga, ja com a perda; banco: na posicao natural
            let vaga = match &p.slot {
                Some(s) => Position::ALL
                    .into_iter()
                    .find(|x| codigo(*x) == s.pos)
                    .ok_or("vaga sem posicao")?,
                None => posicao_principal(world, player),
            };
            let esperado = percentual(forca_efetiva_posicao(player, vaga, regras));
            assert_eq!(p.strength, esperado, "{}", p.name);
            assert!(p.strength > 0, "{}", p.name);
        }
        Ok(())
    }

    #[test]
    fn view_follows_the_commands() -> Result<(), Box<dyn Error>> {
        let mut session = crate::tests::sample_game()?;
        let view = |world: &World| tactics_view(world, ClubId(0), "padrao", None);
        let antes = view(&session.sim_state().world)?;
        assert_eq!((antes.grade.len(), antes.titulares.len()), (6, 11));
        assert!(antes.definida.is_none() && antes.numeracao.is_empty());
        let mut escalacao = antes.automatica.ok_or("sem XI")?;
        escalacao.formation = FormationId("4-4-2".to_owned());
        let jogador = escalacao.starters.first().ok_or("sem XI")?.jogador;
        session.send(UserCommand::DefinirEscalacao {
            clube: ClubId(0),
            escalacao: escalacao.clone(),
        })?;
        session.send(UserCommand::DefinirNumero {
            clube: ClubId(0),
            jogador,
            numero: 1,
        })?;
        session.advance()?;
        let depois = view(&session.sim_state().world)?;
        assert_eq!(depois.definida.as_ref(), Some(&escalacao));
        assert_eq!(depois.titulares.first().and_then(|t| t.numero), Some(1));
        // sem pedido, a automatica segue a definida; com pedido, o pedido
        let formacao = |v: &TacticsView| v.automatica.as_ref().map(|e| e.formation.clone());
        assert_eq!(formacao(&depois), Some(escalacao.formation.clone()));
        let pedida = FormationId("3-5-2".to_owned());
        let world = &session.sim_state().world;
        let outra = tactics_view(world, ClubId(0), "padrao", Some(&pedida))?;
        assert_eq!(formacao(&outra), Some(pedida));

        let mut world = world.clone();
        let lesionado = escalacao.starters.get(1).ok_or("sem XI")?.jogador;
        let cansado = escalacao.starters.get(2).ok_or("sem XI")?.jogador;
        let estado = &mut world.jogadores.get_mut(lesionado)?.estado;
        (estado.lesao, estado.lesao_desde) = (5, None);
        world.jogadores.get_mut(cansado)?.estado.condicao = 40;
        let view = tactics_view(&world, ClubId(0), "padrao", None)?;
        let elegivel = |id| {
            let titular = view.titulares.iter().find(|t| t.lugar.jogador == id);
            titular.map(|t| t.elegivel)
        };
        assert_eq!(elegivel(lesionado), Some(false));
        assert_eq!(elegivel(cansado), Some(true));
        assert!(view.rodizio.iter().any(|r| r.sai == cansado));
        Ok(())
    }
}

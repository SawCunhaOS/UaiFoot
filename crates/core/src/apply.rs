//! O unico ponto que muta o [`World`] e aloca IDs.

use std::collections::{BTreeMap, BTreeSet};

use crate::competitions::{
    TEMPORADAS_COMPLETAS, apurar_confronto, cabem, check_chave, check_clubes, conferir_grupos,
    herdar_campanha,
};
use crate::tactics::{
    check_camisa, check_escalacao, check_estrutura, check_numeracao, permutar_numero,
};
use crate::{
    BoardCommentCode, BoardPressureState, Contract, ContractId, Controle, EmployerKind, Ficha,
    FichaError, ModoJogo, Money, Negociacao, OPCAO_ACEITAR, OPCAO_NEGOCIAR, OPCAO_RECUSAR,
    OrigemLancamento, Termos, data_fim, divisao_do_clube, faixa, multa_de_demissao,
    partidas_do_usuario, renovacao_aberta, reputacao_inicial, request_resignation, resignation,
    salario_de, termos_de, validar_ficha, validar_vinculo,
};
use crate::{
    Chave, Club, ClubId, Coach, CoachId, Command, CompetitionId, Confronto, CoreError, EntityId,
    EventPriority, FaseId, FullSeasonHistory, GameEventKind, InboxItemId, InboxKind, InboxOptionId,
    InboxStatus, Liga, MatchId, NewEntity, OpcaoAjustavel, OrderKey, PlayerId, Ref, StadiumId,
    Sumula, SystemTag, TmpRef, UserCommand, VagasContinentais, World,
};
use crate::{NationId, NationalCooldown, NationalVacancy};

const FORA_DE_PARTIDA: CoreError = CoreError::AcaoInvalida {
    motivo: "nao ha partida aberta",
};
const MORAL_MIN: i64 = 0;
const MORAL_MAX: i64 = 100;
const CONDICAO_MIN: i64 = 0;
const CONDICAO_MAX: i64 = 100;

/// ID alocado por um [`Command::Create`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AllocatedId {
    Player(PlayerId),
    Stadium(StadiumId),
    Match(MatchId),
    Coach(CoachId),
    Inbox(InboxItemId),
}

/// O que um comando produziu alem da escrita.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Applied {
    Nothing,
    Created(AllocatedId),
    Event {
        priority: EventPriority,
        kind: GameEventKind,
    },
}

/// Aplica um comando. Um [`Ref::Tmp`] so e resolvido por [`apply_stage_batch`];
/// aqui e erro. Em caso de erro o mundo nao muda.
pub fn apply(world: &mut World, command: Command) -> Result<Applied, CoreError> {
    match command {
        Command::DeltaMoral { .. }
        | Command::DeltaCondicao { .. }
        | Command::AjustarJogadores(..)
        | Command::DeltaCapacidade { .. }
        | Command::Suspender { .. }
        | Command::DefinirAmarelos { .. }
        | Command::Lesionar { .. }
        | Command::DecrementarLesao { .. }
        | Command::DecrementarSuspensao { .. }
        | Command::AtualizarForma { .. }
        | Command::RegistrarAtuacaoDia { .. }
        | Command::EvoluirJogador { .. }
        | Command::AposentarJogador { .. }
        | Command::CriarRegen { .. }
        | Command::PromoverJunior { .. }
        | Command::ConcederCraque { .. }
        | Command::DefinirEscalacao { .. }
        | Command::DefinirNumero { .. }
        | Command::RegistrarNotaJogador { .. }
        | Command::DeltaPublico { .. } => return aplicar_elenco(world, command),
        Command::DefinirOpcao(..)
        | Command::Enqueue(..)
        | Command::Dequeue { .. }
        | Command::Emit { .. }
        | Command::GravarEventos(..)
        | Command::AdvanceDate
        | Command::ZerarDiasDesdeAutosave
        | Command::EncerrarPosJogo
        | Command::GravarDiaAberto(..)
        | Command::DefinirRecordes(..)
        | Command::Intervir { .. }
        | Command::RegistrarPremio(..) => return aplicar_dia(world, command),
        Command::RegistrarResultado { .. }
        | Command::RegistrarNotasPartida { .. }
        | Command::AbrirFase { .. }
        | Command::RegistrarJogoLiga { .. }
        | Command::AbrirRodada { .. }
        | Command::AvancarVencedor { .. }
        | Command::SetSeasonParticipants { .. }
        | Command::SetContinentalSlots(..)
        | Command::SetCbfRanking(..)
        | Command::SetTabelasContinentais(..)
        | Command::ActivateCompetitionDef { .. }
        | Command::AdvanceSeason { .. }
        | Command::ArquivarTemporada(..)
        | Command::EncerrarCompeticao { .. }
        | Command::MarcarLiderGarantido { .. }
        | Command::CompactarTemporada { .. }
        | Command::DefinirDelegacoes(..) => return aplicar_competicao(world, command),
        Command::LancarPatrimonio { .. }
        | Command::SuspenderLicenca(..)
        | Command::IniciarCurso
        | Command::ConcluirCurso
        | Command::EvoluirTecnico { .. }
        | Command::RegistrarTemporadaCarreira(..)
        | Command::ResponderInbox { .. }
        | Command::ExpirarInbox { .. }
        | Command::EscolherClube { .. }
        | Command::AceitarProposta { .. }
        | Command::EncerrarProposta { .. }
        | Command::EfetivarContrato { .. }
        | Command::DeltaBoardConfidence { .. }
        | Command::DeltaFanConfidence { .. }
        | Command::SetBoardPressure { .. }
        | Command::TriggerBoardUltimatum { .. }
        | Command::SackCoach { .. }
        | Command::RescindirContrato { .. }
        | Command::ContratarTecnicoIa { .. }
        | Command::DefinirConfiancaDiretoria { .. }
        | Command::CreditarTitulo { .. }
        | Command::RegistrarRelatorioTemporada { .. }
        | Command::RegistrarRankingTecnico { .. }
        | Command::DeltaReputacaoTecnico { .. }
        | Command::DeltaSalarioMercado { .. }
        | Command::AbrirVagaSelecao { .. }
        | Command::ContratarTecnicoSelecao { .. }
        | Command::RegistrarResfriamento { .. }
        | Command::RegistrarConvocacao(..) => return aplicar_carreira(world, command),
        Command::Create { entity, .. } => return create(world, entity).map(Applied::Created),
        Command::CriarTecnico { regras, ficha } => {
            return criar_tecnico(world, &regras, *ficha).map(Applied::Created);
        }
        Command::Mercado(m) => crate::mercado::aplicar(world, m)?,
        Command::Gestao(g) => crate::gestao::aplicar(world, g)?,
        Command::Carreira(c) => crate::career::painel::aplicar(world, c)?,
    }
    Ok(Applied::Nothing)
}

/// Jogadores e clubes: estado fisico e disciplinar, evolucao, aposentadoria,
/// regens, juniores, notas, escalacao, camisas, estadio e publico.
/// So recebe os comandos do grupo ([`apply`] filtra).
/// Os clubes (em ordem de `ClubId`) cujo elenco ou base cita `jogador`. O
/// clube vem do contrato e as selecoes, que nao assinam contrato, de uma
/// olhada no campo `selecao`: varrer os elencos de todos os clubes custava
/// caro no pack full (milhares de clubes por aposentadoria). Sem contrato, ou
/// com contrato de um clube que nao o tem no elenco (regen recem-criado, venda
/// antes do `sem_contrato` do mercado), cai na varredura antiga.
// ponytail: supoe que o atleta com contrato valido nao esta em outro elenco
// de clube; vale enquanto so `transferir`/`vender`/`CriarRegen` mexem nos elencos
fn clubes_do_jogador(world: &World, jogador: PlayerId) -> Vec<ClubId> {
    let no_elenco = |c: &Club| c.profissionais.contains(&jogador) || c.juniores.contains(&jogador);
    let contratado = world
        .mercado
        .contratos
        .get(&jogador)
        .map(|k| k.clube)
        .filter(|&id| world.clubes.get(id).is_ok_and(no_elenco));
    let Some(contratado) = contratado else {
        return world
            .clubes
            .iter()
            .filter(|(_, c)| no_elenco(c))
            .map(|(id, _)| id)
            .collect();
    };
    let mut clubes: Vec<ClubId> = world
        .clubes
        .iter()
        .filter(|(id, c)| *id != contratado && c.selecao.is_some() && no_elenco(c))
        .map(|(id, _)| id)
        .collect();
    clubes.push(contratado);
    clubes.sort_unstable();
    clubes
}

/// Um [`AjusteJogador`]: cada campo faz o mesmo que o comando avulso dele.
fn ajustar_jogador(
    world: &mut World,
    id: PlayerId,
    a: crate::AjusteJogador,
) -> Result<(), CoreError> {
    let estado = &mut world.jogadores.get_mut(id)?.estado;
    if a.moral != 0 {
        let moral = i64::from(estado.moral).saturating_add(a.moral);
        // o clamp garante que cabe em u8
        estado.moral = moral.clamp(MORAL_MIN, MORAL_MAX) as u8;
    }
    if a.condicao != 0 {
        let condicao = i64::from(estado.condicao).saturating_add(a.condicao);
        estado.condicao = condicao.clamp(CONDICAO_MIN, CONDICAO_MAX) as u8;
    }
    if a.lesao > 0 {
        estado.lesao = estado.lesao.saturating_sub(a.lesao);
        if estado.lesao == 0 {
            estado.lesao_desde = None;
        }
    }
    if a.suspensao > 0 {
        estado.suspensao = estado.suspensao.saturating_sub(a.suspensao);
        if estado.suspensao == 0 {
            estado.suspensao_desde = None;
        }
    }
    if let Some(forma) = a.forma {
        estado.forma = forma.min(100);
    }
    // sem pontos nao cria a entrada (o `Treinar` avulso nem era emitido)
    if a.pontos != [0; 3] {
        crate::gestao::somar_pontos_treino(world, id, a.pontos);
    }
    Ok(())
}

fn aplicar_elenco(world: &mut World, command: Command) -> Result<Applied, CoreError> {
    match command {
        Command::DeltaMoral { jogador, delta } => {
            let player = world.jogadores.get_mut(existing(jogador)?)?;
            let moral = i64::from(player.estado.moral).saturating_add(delta);
            // o clamp garante que cabe em u8
            player.estado.moral = moral.clamp(MORAL_MIN, MORAL_MAX) as u8;
        }
        Command::DeltaCondicao { jogador, delta } => {
            let player = world.jogadores.get_mut(existing(jogador)?)?;
            let condicao = i64::from(player.estado.condicao).saturating_add(delta);
            // o clamp garante que cabe em u8
            player.estado.condicao = condicao.clamp(CONDICAO_MIN, CONDICAO_MAX) as u8;
        }
        Command::AjustarJogadores(lote) => {
            // confere todos antes de mexer: um erro deixa o mundo como estava
            for &(id, _) in &lote {
                world.jogadores.get(id)?;
            }
            for (id, a) in lote {
                ajustar_jogador(world, id, a)?;
            }
        }
        Command::DeltaCapacidade { estadio, delta } => {
            let stadium = world.estadios.get_mut(existing(estadio)?)?;
            let capacidade = i64::from(stadium.capacidade).saturating_add(delta);
            // o clamp garante que cabe em u32
            stadium.capacidade = capacidade.clamp(0, i64::from(u32::MAX)) as u32;
        }
        Command::Suspender {
            jogador,
            jogos,
            desde,
        } => {
            let estado = &mut world.jogadores.get_mut(existing(jogador)?)?.estado;
            estado.suspensao = estado.suspensao.saturating_add(jogos);
            estado.suspensao_desde = Some(desde);
        }
        Command::DefinirAmarelos { jogador, amarelos } => {
            world.jogadores.get_mut(existing(jogador)?)?.estado.amarelos = amarelos;
        }
        Command::Lesionar {
            jogador,
            dias,
            desde,
        } => {
            let estado = &mut world.jogadores.get_mut(existing(jogador)?)?.estado;
            estado.lesao = estado.lesao.max(dias);
            estado.lesao_desde = Some(desde);
        }
        Command::DecrementarLesao { jogador, dias } => {
            let estado = &mut world.jogadores.get_mut(existing(jogador)?)?.estado;
            estado.lesao = estado.lesao.saturating_sub(dias);
            if estado.lesao == 0 {
                estado.lesao_desde = None;
            }
        }
        Command::DecrementarSuspensao { jogador, jogos } => {
            let estado = &mut world.jogadores.get_mut(existing(jogador)?)?.estado;
            estado.suspensao = estado.suspensao.saturating_sub(jogos);
            if estado.suspensao == 0 {
                estado.suspensao_desde = None;
            }
        }
        Command::AtualizarForma { jogador, forma } => {
            world.jogadores.get_mut(existing(jogador)?)?.estado.forma = forma.min(100);
        }
        Command::RegistrarAtuacaoDia { jogador, data } => {
            let id = existing(jogador)?;
            let janela = i32::from(world.regras_jogadores.recuperacao.lesao.janela_dias);
            let player = world.jogadores.get_mut(id)?;
            // story 10.3: a sequência cresce com jogos a no máximo `janela` dias
            let seguido = player
                .estado
                .atuou_no_dia
                .is_some_and(|d| (1..=janela).contains(&data.days_since(d)));
            player.estado.atuou_no_dia = Some(data);
            let jogos = world.gestao.sequencia.entry(id).or_insert(0);
            *jogos = if seguido { jogos.saturating_add(1) } else { 1 };
        }
        Command::EvoluirJogador { jogador, atributos } => {
            world.jogadores.get_mut(jogador)?.atributos = *atributos;
        }
        Command::AposentarJogador { jogador } => {
            let setor = world.jogadores.get(jogador)?.setor();
            world.jogadores.get_mut(jogador)?.aposentado = true;
            let clubes = clubes_do_jogador(world, jogador);
            // aposentado nao segue na folha nem na lista de livres
            world.mercado.contratos.remove(&jogador);
            world.mercado.livres.remove(&jogador);
            for id in clubes {
                // a selecao repoe a vaga com o melhor do setor
                let c = world.clubes.get(id)?;
                let repor = c.selecao.zip(setor).and_then(|(nacao, setor)| {
                    crate::national::competitions::substituto(world, nacao, setor, &c.profissionais)
                });
                let clube = world.clubes.get_mut(id)?;
                if let Some(novo) = repor {
                    clube.profissionais.push(novo);
                    clube.profissionais.sort_unstable();
                }
                clube.profissionais.retain(|&p| p != jogador);
                clube.juniores.retain(|&p| p != jogador);
                clube.numeracao.remove(&jogador);
                // ponytail: a tatica inteira volta ao automatico; trocar so o titular
                // quando o usuario reclamar de refazer a escalacao
                if clube.escalacao.as_ref().is_some_and(|e| e.usa(jogador)) {
                    clube.escalacao = None;
                }
            }
        }
        Command::CriarRegen {
            clube,
            profissional,
            nome,
            jogador,
        } => {
            let mut player = *jogador;
            player.nome = world.nomes.intern(&nome)?;
            let id = PlayerId(world.ids.player);
            let next = following(id)?;
            // sem clube e fora do exterior: repoe um agente livre, e livre
            if clube.is_none() && !player.no_exterior {
                world.mercado.livres.insert(id);
            }
            world.jogadores.insert(id, player)?;
            world.ids.player = next;
            if let Some(c) = clube {
                let clube = world.clubes.get_mut(c)?;
                if profissional {
                    clube.profissionais.push(id);
                } else {
                    clube.juniores.push(id);
                }
            }
        }
        Command::PromoverJunior { clube, jogador } => {
            let clube = world.clubes.get_mut(clube)?;
            if let Some(i) = clube.juniores.iter().position(|&p| p == jogador) {
                clube.juniores.remove(i);
                clube.profissionais.push(jogador);
            }
        }
        Command::ConcederCraque { jogador } => {
            world.jogadores.get(jogador)?;
            let craques = &mut world.premiacoes.craques;
            if let Err(i) = craques.binary_search(&jogador) {
                craques.insert(i, jogador);
                return Ok(Applied::Event {
                    priority: EventPriority::Feed,
                    kind: GameEventKind::CraqueConquistado { jogador },
                });
            }
        }
        Command::DefinirEscalacao { clube, escalacao } => {
            check_escalacao(world, clube, &escalacao)?;
            world.clubes.get_mut(clube)?.escalacao = Some(escalacao);
        }
        Command::DefinirNumero {
            clube,
            jogador,
            numero,
        } => {
            check_camisa(world, clube, jogador, numero)?;
            let numeracao = &mut world.clubes.get_mut(clube)?.numeracao;
            permutar_numero(numeracao, jogador, numero);
        }
        Command::RegistrarNotaJogador {
            jogador,
            half_stars,
            craque,
        } => {
            let player = world.jogadores.get_mut(existing(jogador)?)?;
            player.notas_temporada.registrar(half_stars);
            player.estado.craque_bicho_dobrado = craque;
        }
        Command::DeltaPublico { clube, delta } => {
            let club = world.clubes.get_mut(clube)?;
            let fator = i64::from(club.fator_publico_bps).saturating_add(delta);
            // o clamp garante que cabe em i32
            club.fator_publico_bps = fator.clamp(-10_000, 0) as i32;
        }
        _ => {
            return Err(CoreError::AcaoInvalida {
                motivo: "comando fora do grupo de aplicar_elenco",
            });
        }
    }
    Ok(Applied::Nothing)
}

/// O dia e a fila: opcoes, comandos do usuario, eventos, data, autosave,
/// dia aberto, intervencao ao vivo, recordes e premios.
/// So recebe os comandos do grupo ([`apply`] filtra).
fn aplicar_dia(world: &mut World, command: Command) -> Result<Applied, CoreError> {
    match command {
        Command::DefinirOpcao(opcao) => {
            check_option(world, &opcao)?;
            let opcoes = &mut world.opcoes;
            match opcao {
                OpcaoAjustavel::VarCompeticao { comp, ativo } => {
                    opcoes.var_por_competicao.insert(comp, ativo);
                }
                OpcaoAjustavel::NivelCaos(caos) => opcoes.caos = caos,
                OpcaoAjustavel::Interrupcoes(tipos) => {
                    opcoes.interrupcoes = tipos.into_iter().collect();
                }
                OpcaoAjustavel::Prioridade { tipo, prioridade } => {
                    opcoes.prioridades.insert(tipo, prioridade);
                }
                OpcaoAjustavel::AutosaveDias(dias) => opcoes.autosave_dias = dias,
                OpcaoAjustavel::Fixa(_) => return Err(CoreError::ImmutableOption),
            }
        }
        Command::Enqueue(comando) => {
            // recusar na entrada: um comando invalido na fila travaria o dia
            check_user_command(world, &comando, &world.comandos_do_usuario)?;
            world.comandos_do_usuario.push(comando);
        }
        Command::Dequeue { quantidade } => {
            let n = quantidade.min(world.comandos_do_usuario.len());
            world.comandos_do_usuario.drain(..n);
        }
        Command::Emit { priority, kind } => return Ok(Applied::Event { priority, kind }),
        Command::GravarEventos(eventos) => {
            for e in eventos {
                if e.kind == GameEventKind::ViradaDeTemporada {
                    world.eventos_anterior = std::mem::take(&mut world.eventos);
                }
                // Silencioso e ruido (todo lance de partida): nao entra no save
                if e.priority != EventPriority::Silencioso {
                    world.eventos.push(e);
                }
            }
        }
        Command::AdvanceDate => {
            world.data = world.data.add_days(1)?;
            world.dias_desde_autosave = world.dias_desde_autosave.saturating_add(1);
        }
        Command::ZerarDiasDesdeAutosave => world.dias_desde_autosave = 0,
        Command::EncerrarPosJogo => world.pos_jogo.clear(),
        Command::GravarDiaAberto(dia) => world.dia_aberto = dia,
        Command::DefinirRecordes(livro) => world.recordes = *livro,
        Command::Intervir { seed, comando } => {
            let dia = world.dia_aberto.as_ref().ok_or(FORA_DE_PARTIDA)?;
            let novo = dia.intervir(world, seed, &comando)?;
            world.dia_aberto = Some(Box::new(novo));
        }
        Command::RegistrarPremio(p) => {
            world.premiacoes.historico.push(p);
            return Ok(Applied::Event {
                priority: EventPriority::Feed,
                kind: GameEventKind::PremioConcedido(p),
            });
        }
        _ => {
            return Err(CoreError::AcaoInvalida {
                motivo: "comando fora do grupo de aplicar_dia",
            });
        }
    }
    Ok(Applied::Nothing)
}

/// Competicoes e temporada: resultados, fases, rodadas, vagas, ranking,
/// virada e arquivo, delegacoes.
/// So recebe os comandos do grupo ([`apply`] filtra).
fn aplicar_competicao(world: &mut World, command: Command) -> Result<Applied, CoreError> {
    match command {
        Command::RegistrarResultado {
            partida,
            resultado,
            atuacoes,
        } => {
            let fixture = world.partidas.get_mut(partida)?;
            if fixture.resultado.is_some() {
                return Err(CoreError::PartidaJaRealizada { partida: partida.0 });
            }
            fixture.resultado = Some(resultado);
            world.pos_jogo.push(Sumula { partida, atuacoes });
        }
        Command::RegistrarNotasPartida { partida, notas } => {
            let fixture = world.partidas.get_mut(partida)?;
            if fixture.resultado.is_none() {
                return Err(CoreError::MatchNotFinished);
            }
            fixture.notas = notas;
        }
        Command::AbrirFase {
            fase,
            temporada,
            clubes,
            grupos,
        } => {
            let stage = world.fase_def(fase)?;
            stage
                .validate()
                .map_err(|motivo| CoreError::InvalidCompetition { motivo })?;
            check_clubes(world.liga_def(fase)?, &clubes)?;
            for &clube in &clubes {
                world.clubes.get(clube)?;
            }
            conferir_grupos(world, stage, &clubes, &grupos)?;
            if world
                .ligas
                .get(&fase)
                .is_some_and(|l| l.temporada >= temporada)
            {
                return Err(CoreError::InvalidCompetition {
                    motivo: "fase ja aberta nesta temporada",
                });
            }
            let herdado = herdar_campanha(world, fase, temporada, &clubes)?;
            let liga = Liga {
                temporada,
                clubes,
                registro: Default::default(),
                grupos,
                herdado,
            };
            world.ligas.insert(fase, liga);
        }
        Command::RegistrarJogoLiga {
            fase,
            partida,
            jogo,
        } => {
            let fixture = world.partidas.get(partida)?;
            if fixture.resultado.is_none() {
                return Err(CoreError::MatchNotFinished);
            }
            let confere = matches!(
                jogo.partidas.as_slice(),
                [p] if (p.mandante, p.visitante) == (fixture.mandante, fixture.visitante)
            );
            if fixture.fase != Some(fase) || !confere {
                return Err(CoreError::InvalidCompetition {
                    motivo: "registro nao corresponde a partida da fase",
                });
            }
            let liga = world.ligas.get_mut(&fase).ok_or(CoreError::NotFound {
                kind: "Liga",
                id: fase.competicao.0,
            })?;
            liga.registro.somar(jogo)?;
        }
        Command::AbrirRodada {
            fase,
            temporada,
            clubes,
            confrontos,
        } => abrir_rodada(world, fase, temporada, clubes, &confrontos)?,
        Command::AvancarVencedor {
            fase,
            partida,
            vencedor,
        } => avancar_vencedor(world, fase, partida, vencedor)?,
        Command::SetSeasonParticipants {
            competicao,
            participantes,
        } => definir_participantes(world, competicao, &participantes)?,
        Command::SetContinentalSlots(vagas) => definir_vagas(world, vagas)?,
        Command::SetCbfRanking(ranking) => definir_ranking(world, ranking)?,
        Command::SetTabelasContinentais(tabelas) => {
            world.calendario.tabelas_continentais.extend(tabelas);
        }
        Command::ActivateCompetitionDef {
            competicao,
            temporada,
        } => {
            let def = &mut world.competicoes.get_mut(competicao)?.def;
            if temporada < def.valid_from {
                return Err(CoreError::InvalidCompetition {
                    motivo: "a definicao ainda nao vale na temporada",
                });
            }
            if let Some(ate) = &mut def.valid_until {
                *ate = temporada.max(*ate);
            }
        }
        Command::AdvanceSeason { temporada } => {
            if world.season.checked_add(1) != Some(temporada) {
                return Err(CoreError::InvalidCompetition {
                    motivo: "a temporada so avanca de uma em uma",
                });
            }
            world.season = temporada;
            // a evolucao da virada (calculada antes, no mesmo lote) ja leu a
            // temporada que acabou
            for (_, p) in world.jogadores.iter_mut() {
                p.notas_temporada.nova_temporada();
            }
        }
        Command::ArquivarTemporada(arquivo) => {
            let temporada = arquivo.summary.year;
            let competicoes = arquivo.summary.competitions.keys().copied().collect();
            arquivar(world, *arquivo)?;
            // o arquivo passa a responder pelas competicoes ja encerradas
            world.historico.decidido.arquivar(temporada, &competicoes);
        }
        Command::EncerrarCompeticao {
            temporada,
            competicao,
            resumo,
        } => {
            world
                .historico
                .decidido
                .encerradas
                .entry(temporada)
                .or_insert_with(|| crate::SeasonSummary {
                    year: temporada,
                    competitions: BTreeMap::new(),
                })
                .competitions
                .insert(competicao, *resumo);
        }
        Command::MarcarLiderGarantido {
            temporada,
            fase,
            grupo,
        } => {
            world
                .historico
                .decidido
                .lideres
                .insert((temporada, fase, grupo));
        }
        Command::CompactarTemporada { temporada } => compactar(world, temporada)?,
        Command::DefinirDelegacoes(delegacoes) => {
            for &m in &delegacoes.escolhas {
                world.partidas.get(m)?;
            }
            world.delegacoes = delegacoes;
        }
        _ => {
            return Err(CoreError::AcaoInvalida {
                motivo: "comando fora do grupo de aplicar_competicao",
            });
        }
    }
    Ok(Applied::Nothing)
}

/// Carreira dos tecnicos: patrimonio e cursos, Caixa e propostas, contratos e
/// confianca, ranking, selecoes e convocacao.
/// So recebe os comandos do grupo ([`apply`] filtra).
fn aplicar_carreira(world: &mut World, command: Command) -> Result<Applied, CoreError> {
    match command {
        Command::LancarPatrimonio { origem, valor } => lancar(world, origem, valor)?,
        Command::SuspenderLicenca(t) => world.patrimonio.taxa_pendente = Some(t),
        Command::IniciarCurso => iniciar_curso(world)?,
        Command::ConcluirCurso => concluir_curso(world)?,
        Command::EvoluirTecnico { coach, pontos } => evoluir_tecnico(world, coach, pontos)?,
        Command::RegistrarTemporadaCarreira(t) => world.historico_carreira.push(*t),
        Command::ResponderInbox {
            id,
            opcao,
            negociacao,
        } => {
            resolver_inbox(world, id, opcao, InboxStatus::Respondido(opcao))?;
            if let Some(proposta) = world.inbox.get_mut(id)?.proposta.as_mut() {
                proposta.pedido = negociacao;
            }
            return Ok(Applied::Event {
                priority: EventPriority::Feed,
                kind: GameEventKind::InboxRespondido { item: id, opcao },
            });
        }
        Command::ExpirarInbox { id, opcao } => {
            resolver_inbox(world, id, opcao, InboxStatus::Expirado(opcao))?;
            return Ok(Applied::Event {
                priority: EventPriority::Feed,
                kind: GameEventKind::InboxExpirado { item: id, opcao },
            });
        }
        Command::EscolherClube { clube } => escolher_clube(world, clube)?,
        Command::AceitarProposta { item } => aceitar_proposta(world, item)?,
        Command::EncerrarProposta { item } => {
            let i = world.inbox.get_mut(item)?;
            i.proposta
                .as_mut()
                .ok_or(CoreError::PropostaInvalida {
                    motivo: "item sem proposta",
                })?
                .processada = true;
            // a vaga foi preenchida antes da resposta: a proposta sai da mesa
            // (pendente, ficava na tela sem poder ser aceita)
            if i.estado == InboxStatus::Pendente {
                i.estado = InboxStatus::Expirado(OPCAO_RECUSAR);
            }
        }
        Command::EfetivarContrato { contrato } => efetivar_contrato(world, contrato)?,
        Command::DeltaBoardConfidence { contrato, delta } => {
            let c = world.contratos.get_mut(contrato)?;
            c.board_confidence = saturar_confianca(c.board_confidence, delta);
        }
        Command::DeltaFanConfidence { contrato, delta } => {
            let c = world.contratos.get_mut(contrato)?;
            c.fan_confidence = saturar_confianca(c.fan_confidence, delta);
        }
        Command::SetBoardPressure { contrato, estado } => {
            world.contratos.get_mut(contrato)?.pressure = estado;
        }
        Command::TriggerBoardUltimatum { contrato } => {
            let r = &world.regras_carreira()?.confianca;
            let estado = BoardPressureState::Ultimatum {
                min_points: r.ultimato_pontos,
                games_remaining: r.ultimato_jogos,
            };
            world.contratos.get_mut(contrato)?.pressure = estado;
        }
        Command::SackCoach { contrato } => demitir(world, contrato)?,
        Command::RescindirContrato { contrato } => rescindir(world, contrato)?,
        Command::ContratarTecnicoIa {
            tecnico,
            clube,
            termos,
        } => {
            // o `CoachId` de um gerado so nasce aqui: o evento tambem
            if let Some(kind) = contratar_ia(world, existing(tecnico)?, clube, termos)? {
                return Ok(Applied::Event {
                    priority: EventPriority::Feed,
                    kind,
                });
            }
        }
        Command::DefinirConfiancaDiretoria { contrato, valor } => {
            world.contratos.get_mut(contrato)?.board_confidence = valor.min(100);
        }
        Command::CreditarTitulo { coach, temporada } => {
            let linha = world
                .tecnicos
                .get_mut(coach)?
                .ranking
                .temporada_mut(temporada);
            linha.titulos = linha.titulos.saturating_add(1);
        }
        Command::RegistrarRelatorioTemporada { coach, relatorio } => {
            // tecnico fora do mundo (pack minimo): so o relatorio fica
            if let Ok(c) = world.tecnicos.get_mut(coach) {
                let linha = c.ranking.temporada_mut(relatorio.season_year);
                if relatorio.comments.contains(&BoardCommentCode::Campeao) {
                    linha.titulos = linha.titulos.saturating_add(1);
                }
                if relatorio
                    .comments
                    .contains(&BoardCommentCode::SuperouExpectativa)
                {
                    linha.superacoes = linha.superacoes.saturating_add(1);
                }
            }
            world.relatorios_temporada.insert(coach, relatorio);
        }
        Command::RegistrarRankingTecnico {
            coach,
            temporada,
            vitorias_ponderadas,
            pontos,
            posicao,
        } => {
            let r = &mut world.tecnicos.get_mut(coach)?.ranking;
            if let Some(v) = vitorias_ponderadas {
                let linha = r.temporada_mut(temporada);
                linha.vitorias_ponderadas = linha.vitorias_ponderadas.max(v);
            }
            r.pontos = pontos;
            r.posicao_anterior = r.posicao;
            r.posicao = posicao;
        }
        Command::DeltaReputacaoTecnico { coach, delta } => {
            let c = world.tecnicos.get_mut(coach)?;
            let rep = i64::from(c.reputacao).saturating_add(i64::from(delta));
            // o clamp garante que cabe em u16
            c.reputacao = rep.clamp(0, 10_000) as u16;
        }
        Command::DeltaSalarioMercado { coach, delta } => {
            let c = world.tecnicos.get_mut(coach)?;
            c.salario_mercado = Money(c.salario_mercado.0.saturating_add(delta).max(0));
        }
        Command::AbrirVagaSelecao { nacao, motivo } => abrir_vaga(world, nacao, motivo)?,
        Command::ContratarTecnicoSelecao {
            tecnico,
            nacao,
            termos,
        } => {
            let kind = contratar_selecao(world, existing(tecnico)?, nacao, termos)?;
            return Ok(Applied::Event {
                priority: EventPriority::Feed,
                kind,
            });
        }
        Command::RegistrarResfriamento {
            nacao,
            ate,
            penalty_bps,
        } => {
            world.selecoes.get_mut(nacao)?.resfriamento = Some(NationalCooldown {
                nation: nacao,
                until: ate,
                penalty_bps,
            });
        }
        Command::RegistrarConvocacao(convocacao) => registrar_convocacao(world, convocacao)?,
        _ => {
            return Err(CoreError::AcaoInvalida {
                motivo: "comando fora do grupo de aplicar_carreira",
            });
        }
    }
    Ok(Applied::Nothing)
}

/// Grava a convocacao: a lista vira o elenco da selecao (sem escalacao
/// definida) e desfalca os clubes de `from` a `until`. As vencidas e a anterior
/// da mesma selecao saem.
fn registrar_convocacao(
    world: &mut World,
    mut convocacao: crate::CallupAssignment,
) -> Result<(), CoreError> {
    crate::validate_callup_list(world, convocacao.nation, &convocacao.players)?;
    if convocacao.from > convocacao.until {
        return Err(CoreError::InvalidCallup {
            motivo: "janela invertida",
        });
    }
    let selecao = clube_da_selecao(world, convocacao.nation)?;
    convocacao.players.sort_unstable();
    let clube = world.clubes.get_mut(selecao)?;
    clube.profissionais = convocacao.players.clone();
    clube.escalacao = None;
    let hoje = world.data;
    world
        .convocacoes
        .retain(|c| c.until >= hoje && c.nation != convocacao.nation);
    world.convocacoes.push(convocacao);
    Ok(())
}

/// A opcao pode ser gravada neste mundo?
fn check_option(world: &World, opcao: &OpcaoAjustavel) -> Result<(), CoreError> {
    match opcao {
        OpcaoAjustavel::Fixa(_) => Err(CoreError::ImmutableOption),
        OpcaoAjustavel::AutosaveDias(0) | OpcaoAjustavel::NivelCaos(101..) => {
            Err(CoreError::InvalidOptionValue)
        }
        OpcaoAjustavel::VarCompeticao { comp, ativo } => match world.competicoes.get(*comp) {
            Err(_) => Err(CoreError::InvalidOptionValue),
            Ok(c) if *ativo && !c.def.var_disponivel => {
                Err(CoreError::VarUnavailableForCompetition { competicao: comp.0 })
            }
            Ok(_) => Ok(()),
        },
        _ => Ok(()),
    }
}

/// O comando pode entrar na fila depois dos `anteriores`?
fn check_user_command(
    world: &World,
    comando: &UserCommand,
    anteriores: &[UserCommand],
) -> Result<(), CoreError> {
    match comando {
        UserCommand::Registrar { .. } => Ok(()),
        UserCommand::Clube(pedido) => crate::gestao::validar(world, pedido),
        UserCommand::Mercado(pedido) => {
            // uma só ação por atleta ou negociação na fila do dia
            if anteriores.iter().any(|c| c == comando) {
                return Err(CoreError::AcaoInvalida {
                    motivo: "pedido repetido na fila",
                });
            }
            crate::mercado::pedidos::validar(world, pedido)
        }
        UserCommand::AoVivo(_) => Err(FORA_DE_PARTIDA),
        UserCommand::Carreira(pedido) => {
            // as distribuicoes ja na fila gastam o mesmo saldo de pontos
            let na_fila: Vec<[u8; 7]> = anteriores
                .iter()
                .filter_map(|c| match c {
                    UserCommand::Carreira(p) => Some(p.pontos),
                    _ => None,
                })
                .collect();
            crate::career::painel::validar(world, &pedido.pontos, &na_fila)
        }
        UserCommand::DefinirOpcao(opcao) => check_option(world, opcao),
        UserCommand::Responder {
            id,
            opcao,
            negociacao,
        } => {
            // duas respostas ao mesmo item: a segunda falharia no dia
            let repetida = anteriores
                .iter()
                .any(|c| matches!(c, UserCommand::Responder { id: r, .. } if r == id));
            if repetida {
                return Err(CoreError::InboxRespostaInvalida { item: id.0 });
            }
            check_resposta(world, *id, *opcao)?;
            // a convocacao do usuario ja fecha o item
            let convocado = anteriores
                .iter()
                .any(|c| matches!(c, UserCommand::Convocar(_)));
            if convocado && world.inbox.get(*id)?.tipo == InboxKind::Convocacao {
                return Err(CoreError::InboxRespostaInvalida { item: id.0 });
            }
            check_negociacao(world, *id, *opcao, negociacao.as_ref())
        }
        UserCommand::PedirDemissao { confirmado } => {
            if anteriores
                .iter()
                .any(|c| matches!(c, UserCommand::PedirDemissao { .. }))
            {
                return Err(CoreError::AcaoInvalida {
                    motivo: "demissao ja pedida na fila",
                });
            }
            let coach = world.tecnico_do_usuario().ok_or(CoreError::AcaoInvalida {
                motivo: "sem tecnico do usuario",
            })?;
            request_resignation(world, coach, *confirmado)?;
            if *confirmado {
                // a multa e o curso ja na fila saem do mesmo saldo
                let multa = crate::despesas_na_fila(world, std::slice::from_ref(comando));
                crate::exigir_saldo(
                    world,
                    multa.saturating_add(crate::despesas_na_fila(world, anteriores)),
                )?;
            }
            Ok(())
        }
        UserCommand::Candidatar(cargo) => {
            if anteriores.contains(&UserCommand::Candidatar(*cargo)) {
                return Err(CoreError::AcaoInvalida {
                    motivo: "candidatura ja na fila",
                });
            }
            crate::career::candidatura::candidatura(world, *cargo).map(|_| ())
        }
        UserCommand::InscreverCurso => {
            if anteriores.iter().any(|c| {
                matches!(
                    c,
                    UserCommand::InscreverCurso | UserCommand::Curso(crate::CursoTecnico::Licenca)
                )
            }) {
                return Err(crate::RecusaCurso::EmAndamento.into());
            }
            crate::curso_disponivel(world, crate::despesas_na_fila(world, anteriores)).map(|_| ())
        }
        UserCommand::Curso(curso) => {
            let licenca = *curso == crate::CursoTecnico::Licenca;
            let repetido = anteriores
                .iter()
                .any(|c| c == comando || (licenca && matches!(c, UserCommand::InscreverCurso)));
            if repetido {
                return Err(crate::RecusaCurso::EmAndamento.into());
            }
            let outras = crate::despesas_na_fila(world, anteriores);
            crate::career::cursos::checar_curso(world, *curso, outras).map(|_| ())
        }
        UserCommand::EscolherAuxiliar(perfil) => {
            if anteriores
                .iter()
                .any(|c| matches!(c, UserCommand::EscolherAuxiliar(_)))
            {
                return Err(CoreError::AcaoInvalida {
                    motivo: "auxiliar ja escolhido na fila",
                });
            }
            let outras = crate::despesas_na_fila(world, anteriores);
            crate::career::cursos::checar_auxiliar(world, *perfil, outras).map(|_| ())
        }
        UserCommand::PedirFimExclusividade => {
            if anteriores.contains(comando) {
                return Err(CoreError::AcaoInvalida {
                    motivo: "liberacao ja pedida na fila",
                });
            }
            let coach = world.tecnico_do_usuario().ok_or(CoreError::AcaoInvalida {
                motivo: "sem tecnico do usuario",
            })?;
            crate::career::offers::checar_pedido_exclusividade(world, coach)
        }
        UserCommand::PedirRenovacaoOuAumento { salario } => {
            let coach = world.tecnico_do_usuario().ok_or(CoreError::AcaoInvalida {
                motivo: "sem tecnico do usuario",
            })?;
            let repetido = anteriores
                .iter()
                .any(|c| matches!(c, UserCommand::PedirRenovacaoOuAumento { .. }));
            if salario.0 <= 0 || repetido || renovacao_aberta(world, coach) {
                return Err(CoreError::AcaoInvalida {
                    motivo: "salario invalido ou renovacao ja em curso",
                });
            }
            resignation(world, coach, false).map(|_| ())
        }
        UserCommand::EscolherPartida(partida) => {
            let (clube, selecao) = partidas_do_usuario(world, world.data);
            let (amanha_clube, amanha_selecao) = world
                .data
                .add_days(1)
                .map_or((None, None), |d| partidas_do_usuario(world, d));
            let valida = [clube, selecao, amanha_clube, amanha_selecao].contains(&Some(*partida));
            if valida {
                Ok(())
            } else {
                Err(CoreError::InvalidMatchChoice { partida: partida.0 })
            }
        }
        UserCommand::Convocar(lista) => {
            let (_, item, ..) = crate::national::callup::check_convocar(world, lista)?;
            let repetida = anteriores.iter().any(|c| match c {
                UserCommand::Convocar(_) => true,
                UserCommand::Responder { id, .. } => *id == item,
                _ => false,
            });
            if repetida {
                return Err(CoreError::InboxRespostaInvalida { item: item.0 });
            }
            Ok(())
        }
        UserCommand::EscolherClube { clube } => {
            if anteriores
                .iter()
                .any(|c| matches!(c, UserCommand::EscolherClube { .. }))
            {
                return Err(CoreError::EscolhaClubeInvalida {
                    motivo: "clube ja escolhido na fila",
                });
            }
            check_escolha(world, *clube)
        }
        UserCommand::DefinirEscalacao { clube, escalacao } => {
            check_escalacao(world, *clube, escalacao)
        }
        UserCommand::DefinirNumero {
            clube,
            jogador,
            numero,
        } => check_camisa(world, *clube, *jogador, *numero),
    }
}

/// Confere um mundo vindo de fora: a frequencia do autosave, o nivel de caos,
/// cada VAR gravado, a estrutura de cada escalacao e numeracao gravadas e cada
/// comando ainda na fila.
pub fn check_options(world: &World) -> Result<(), CoreError> {
    // um save nunca leva partida aberta
    if world.dia_aberto.is_some() {
        return Err(CoreError::AcaoInvalida {
            motivo: "mundo com partida aberta",
        });
    }
    check_option(
        world,
        &OpcaoAjustavel::AutosaveDias(world.opcoes.autosave_dias),
    )?;
    check_option(world, &OpcaoAjustavel::NivelCaos(world.opcoes.caos))?;
    for (&comp, &ativo) in &world.opcoes.var_por_competicao {
        check_option(world, &OpcaoAjustavel::VarCompeticao { comp, ativo })?;
    }
    for (clube, club) in world.clubes.iter() {
        if let Some(escalacao) = &club.escalacao {
            check_estrutura(world, clube, escalacao)?;
        }
        for (&jogador, &numero) in &club.numeracao {
            check_numeracao(world, clube, &club.numeracao, jogador, numero)?;
        }
    }
    let fila = &world.comandos_do_usuario;
    for (i, comando) in fila.iter().enumerate() {
        check_user_command(world, comando, fila.get(..i).unwrap_or_default())?;
    }
    Ok(())
}

/// Aplica os comandos de uma etapa, ja ordenados por [`OrderKey`]. Cada
/// [`TmpRef`] vale so neste lote e no [`SystemTag`] que o criou. Devolve os
/// eventos na ordem de aplicacao. [`Command::AdvanceDate`] e recusado (so o
/// fechamento do dia avanca a data), assim como
/// [`Command::ZerarDiasDesdeAutosave`] (so o autosave zera o contador).
///
/// Um erro no meio deixa os comandos anteriores aplicados: quem precisa de
/// atomicidade aplica numa copia (como o `advance` do engine).
pub fn apply_stage_batch(
    world: &mut World,
    batch: Vec<(OrderKey, Command)>,
) -> Result<Vec<(EventPriority, GameEventKind)>, CoreError> {
    let mut created: BTreeMap<(SystemTag, TmpRef), AllocatedId> = BTreeMap::new();
    let mut events = Vec::new();
    for (key, command) in batch {
        let tmp = match command {
            Command::AdvanceDate => return Err(CoreError::AvancoDeDataEmEtapa),
            Command::ZerarDiasDesdeAutosave => {
                return Err(CoreError::ZeragemDeAutosaveEmEtapa);
            }
            Command::Create { tmp, .. } => Some((key.emitter, tmp)),
            _ => None,
        };
        // antes de aplicar: um TmpRef repetido nao pode gastar um ID
        if let Some((_, tmp)) = tmp.filter(|slot| created.contains_key(slot)) {
            return Err(CoreError::TmpRefDuplicado { tmp: tmp.0 });
        }
        let command = resolve(command, key.emitter, &created)?;
        match apply(world, command)? {
            Applied::Nothing => {}
            Applied::Created(id) => {
                if let Some(slot) = tmp {
                    created.insert(slot, id);
                }
            }
            Applied::Event { priority, kind } => {
                events.push((world.opcoes.prioridade(kind.kind(), priority), kind));
            }
        }
    }
    Ok(events)
}

/// Troca cada [`Ref::Tmp`] pelo ID criado no lote.
fn resolve(
    command: Command,
    emitter: SystemTag,
    created: &BTreeMap<(SystemTag, TmpRef), AllocatedId>,
) -> Result<Command, CoreError> {
    let find = |tmp: TmpRef| created.get(&(emitter, tmp)).copied();
    let unresolved = |tmp: TmpRef| CoreError::TmpRefNaoResolvido { tmp: tmp.0 };
    Ok(match command {
        Command::DeltaMoral {
            jogador: Ref::Tmp(tmp),
            delta,
        } => match find(tmp) {
            Some(AllocatedId::Player(id)) => Command::DeltaMoral {
                jogador: Ref::Id(id),
                delta,
            },
            _ => return Err(unresolved(tmp)),
        },
        Command::DeltaCondicao {
            jogador: Ref::Tmp(tmp),
            delta,
        } => match find(tmp) {
            Some(AllocatedId::Player(id)) => Command::DeltaCondicao {
                jogador: Ref::Id(id),
                delta,
            },
            _ => return Err(unresolved(tmp)),
        },
        Command::DecrementarLesao {
            jogador: Ref::Tmp(tmp),
            dias,
        } => match find(tmp) {
            Some(AllocatedId::Player(id)) => Command::DecrementarLesao {
                jogador: Ref::Id(id),
                dias,
            },
            _ => return Err(unresolved(tmp)),
        },
        Command::DecrementarSuspensao {
            jogador: Ref::Tmp(tmp),
            jogos,
        } => match find(tmp) {
            Some(AllocatedId::Player(id)) => Command::DecrementarSuspensao {
                jogador: Ref::Id(id),
                jogos,
            },
            _ => return Err(unresolved(tmp)),
        },
        Command::AtualizarForma {
            jogador: Ref::Tmp(tmp),
            forma,
        } => match find(tmp) {
            Some(AllocatedId::Player(id)) => Command::AtualizarForma {
                jogador: Ref::Id(id),
                forma,
            },
            _ => return Err(unresolved(tmp)),
        },
        Command::RegistrarAtuacaoDia {
            jogador: Ref::Tmp(tmp),
            data,
        } => match find(tmp) {
            Some(AllocatedId::Player(id)) => Command::RegistrarAtuacaoDia {
                jogador: Ref::Id(id),
                data,
            },
            _ => return Err(unresolved(tmp)),
        },
        Command::DeltaCapacidade {
            estadio: Ref::Tmp(tmp),
            delta,
        } => match find(tmp) {
            Some(AllocatedId::Stadium(id)) => Command::DeltaCapacidade {
                estadio: Ref::Id(id),
                delta,
            },
            _ => return Err(unresolved(tmp)),
        },
        Command::RegistrarNotaJogador {
            jogador: Ref::Tmp(tmp),
            half_stars,
            craque,
        } => match find(tmp) {
            Some(AllocatedId::Player(id)) => Command::RegistrarNotaJogador {
                jogador: Ref::Id(id),
                half_stars,
                craque,
            },
            _ => return Err(unresolved(tmp)),
        },
        Command::ContratarTecnicoIa {
            tecnico: Ref::Tmp(tmp),
            clube,
            termos,
        } => match find(tmp) {
            Some(AllocatedId::Coach(id)) => Command::ContratarTecnicoIa {
                tecnico: Ref::Id(id),
                clube,
                termos,
            },
            _ => return Err(unresolved(tmp)),
        },
        Command::ContratarTecnicoSelecao {
            tecnico: Ref::Tmp(tmp),
            nacao,
            termos,
        } => match find(tmp) {
            Some(AllocatedId::Coach(id)) => Command::ContratarTecnicoSelecao {
                tecnico: Ref::Id(id),
                nacao,
                termos,
            },
            _ => return Err(unresolved(tmp)),
        },
        Command::AbrirRodada {
            fase,
            temporada,
            clubes,
            confrontos,
        } => {
            let partida = |jogo| match jogo {
                Ref::Id(id) => Ok(Ref::Id(id)),
                Ref::Tmp(tmp) => match find(tmp) {
                    Some(AllocatedId::Match(id)) => Ok(Ref::Id(id)),
                    _ => Err(unresolved(tmp)),
                },
            };
            Command::AbrirRodada {
                fase,
                temporada,
                clubes,
                confrontos: confrontos
                    .into_iter()
                    .map(|jogos| jogos.into_iter().map(partida).collect())
                    .collect::<Result<_, _>>()?,
            }
        }
        other => other,
    })
}

/// Confere a rodada inteira antes de gravar: ela continua a chave (so
/// vencedores, na ordem da chave) e aponta partidas desta fase ainda sem
/// resultado.
fn abrir_rodada(
    world: &mut World,
    fase: FaseId,
    temporada: u16,
    clubes: Vec<ClubId>,
    confrontos: &[Vec<Ref<MatchId>>],
) -> Result<(), CoreError> {
    let recusa = |motivo| CoreError::InvalidBracket { motivo };
    let (def, rodadas) = world.chave_def(fase)?;
    check_chave(world, def, &clubes)?;
    let anterior = match world.chaves.get(&fase) {
        Some(c) if c.temporada > temporada => return Err(recusa("temporada ja encerrada")),
        atual => atual.filter(|c| c.temporada == temporada),
    };
    // os grupos de onde saem os confrontos: na primeira rodada, todos os clubes
    // num so; depois, os vencedores de cada par de confrontos, em ordem de chave
    let grupos: Vec<Vec<ClubId>> = match anterior {
        None => vec![clubes.clone()],
        Some(c) => {
            if c.clubes != clubes || c.rodadas.len() >= rodadas {
                return Err(recusa("a chave nao tem outra rodada com estes clubes"));
            }
            let ultima = c.rodadas.last().ok_or(recusa("chave sem rodada"))?;
            let grupos: Vec<Vec<ClubId>> = ultima
                .chunks(2)
                .map(|par| par.iter().filter_map(|x| x.vencedor).collect())
                .collect();
            if grupos.iter().any(|g| g.len() != 2) {
                return Err(recusa("a rodada anterior nao tem todos os vencedores"));
            }
            grupos
        }
    };
    let disputam: usize = grupos.iter().map(Vec::len).sum();
    if confrontos.len() != disputam / 2 {
        return Err(recusa("numero de confrontos errado"));
    }
    let mut vistos = BTreeSet::new();
    let mut rodada = Vec::with_capacity(confrontos.len());
    for (i, jogos) in confrontos.iter().enumerate() {
        if jogos.len() != def.jogos.jogos() {
            return Err(recusa("numero de jogos do confronto difere da fase"));
        }
        let jogo = |reference| {
            let id = existing(reference)?;
            let f = world.partidas.get(id)?;
            if f.fase != Some(fase) || f.resultado.is_some() {
                return Err(recusa("partida de outra fase ou ja disputada"));
            }
            Ok((id, [f.mandante, f.visitante]))
        };
        let &[primeiro, ..] = jogos.as_slice() else {
            return Err(recusa("confronto sem partida"));
        };
        let (ida, [a, b]) = jogo(primeiro)?;
        let volta = match jogos.get(1) {
            Some(&segundo) => {
                let (id, mando) = jogo(segundo)?;
                if mando != [b, a] {
                    return Err(recusa("a volta nao inverte o mando da ida"));
                }
                Some(id)
            }
            None => None,
        };
        let grupo = grupos.get(if anterior.is_some() { i } else { 0 });
        for clube in [a, b] {
            if !grupo.is_some_and(|g| g.contains(&clube)) || !vistos.insert(clube) {
                return Err(recusa("clube fora do confronto da chave"));
            }
        }
        rodada.push(Confronto {
            clubes: [a, b],
            ida,
            volta,
            vencedor: None,
        });
    }
    let continua = anterior.is_some();
    match world.chaves.get_mut(&fase) {
        Some(chave) if continua => chave.rodadas.push(rodada),
        _ => {
            let chave = Chave {
                temporada,
                clubes,
                rodadas: vec![rodada],
            };
            world.chaves.insert(fase, chave);
        }
    }
    Ok(())
}

/// So o vencedor que as proprias partidas apontam e aceito.
fn avancar_vencedor(
    world: &mut World,
    fase: FaseId,
    partida: MatchId,
    vencedor: ClubId,
) -> Result<(), CoreError> {
    if apurar_confronto(world, fase, partida)? != vencedor {
        return Err(CoreError::InvalidBracket {
            motivo: "o vencedor difere do apurado nas partidas",
        });
    }
    world
        .chaves
        .get_mut(&fase)
        .and_then(|c| c.rodadas.last_mut())
        .and_then(|r| r.iter_mut().find(|c| c.decisivo() == partida))
        .ok_or(CoreError::NotFound {
            kind: "Confronto",
            id: partida.0,
        })?
        .vencedor = Some(vencedor);
    Ok(())
}

/// Os `id`s de pack dos `clubes`, distintos.
fn origens(world: &World, clubes: &[ClubId]) -> Result<Vec<String>, CoreError> {
    let mut vistos = BTreeSet::new();
    clubes
        .iter()
        .map(|&id| {
            world
                .clubes
                .get(id)?
                .origem
                .as_ref()
                .filter(|_| vistos.insert(id))
                .map(|o| o.as_str().to_owned())
                .ok_or(CoreError::InvalidCompetition {
                    motivo: "clube repetido ou sem id de pack",
                })
        })
        .collect()
}

fn definir_participantes(
    world: &mut World,
    competicao: CompetitionId,
    participantes: &[ClubId],
) -> Result<(), CoreError> {
    let participantes = origens(world, participantes)?;
    let def = &mut world.competicoes.get_mut(competicao)?.def;
    if !cabem(def, participantes.len()) {
        return Err(CoreError::InvalidCompetition {
            motivo: "numero de participantes difere da entrada Fixed",
        });
    }
    def.participantes = participantes;
    Ok(())
}

fn definir_ranking(world: &mut World, ranking: Vec<(ClubId, Vec<u32>)>) -> Result<(), CoreError> {
    let clubes: Vec<ClubId> = ranking.iter().map(|&(c, _)| c).collect();
    let ordem = origens(world, &clubes)?;
    let setup = world
        .calendario
        .cbf
        .as_mut()
        .ok_or(CoreError::InvalidCompetition {
            motivo: "o calendario nao calcula o ranking",
        })?;
    setup.pontos = ordem
        .iter()
        .cloned()
        .zip(ranking.into_iter().map(|(_, pontos)| pontos))
        .collect();
    world.calendario.ranking_cbf = ordem;
    Ok(())
}

fn definir_vagas(world: &mut World, vagas: VagasContinentais) -> Result<(), CoreError> {
    let todos: Vec<ClubId> = vagas.todos().collect();
    let conmebol = origens(world, &todos)?;
    let (libertadores, sul_americana) = world.calendario.continental.as_ref().map_or((0, 0), |r| {
        (r.reputacao_libertadores, r.reputacao_sul_americana)
    });
    let na_libertadores = vagas.libertadores_grupos.len() + vagas.libertadores_previa.len();
    for (i, &clube) in todos.iter().enumerate() {
        let ganho = if i < na_libertadores {
            libertadores
        } else {
            sul_americana
        };
        let total = world.reputacao.entry(clube).or_default();
        *total = total.saturating_add(u32::from(ganho));
    }
    world.calendario.conmebol = conmebol;
    world.vagas_continentais = vagas;
    Ok(())
}

/// So entra uma temporada ja encerrada e ainda fora do arquivo.
fn arquivar(world: &mut World, arquivo: FullSeasonHistory) -> Result<(), CoreError> {
    let temporada = arquivo.summary.year;
    let propria = !arquivo.summary.competitions.is_empty()
        && arquivo.summary.competitions.keys().all(|&c| {
            world
                .competicoes
                .get(c)
                .is_ok_and(|c| c.def.virada.is_some())
        });
    let historico = &mut world.historico;
    let recusa = Err(CoreError::InvalidCompetition {
        motivo: "temporada em curso ou ja arquivada",
    });
    // Story 18.2: a virada propria arquiva antes, no ano da temporada que
    // termina; a do calendario junta as demais competicoes no mesmo ano
    if temporada > world.season
        || (temporada == world.season && !propria)
        || historico.archived_seasons.contains_key(&temporada)
    {
        return recusa;
    }
    let Some(existente) = historico.recent_seasons.get_mut(&temporada) else {
        historico.recent_seasons.insert(temporada, arquivo);
        return Ok(());
    };
    let repetida = arquivo
        .summary
        .competitions
        .keys()
        .any(|c| existente.summary.competitions.contains_key(c));
    if repetida {
        return recusa;
    }
    existente
        .summary
        .competitions
        .extend(arquivo.summary.competitions);
    existente.ligas.extend(arquivo.ligas);
    existente.chaves.extend(arquivo.chaves);
    Ok(())
}

/// Troca a temporada completa pelo resumo e poda o que e dela ou anterior:
/// partidas, e as ligas e chaves de formatos que nao reabriram (as chaves
/// apontariam para partidas podadas).
fn compactar(world: &mut World, temporada: u16) -> Result<(), CoreError> {
    // `season` ja e a nova: ficam completas as `TEMPORADAS_COMPLETAS` anteriores
    if temporada.saturating_add(TEMPORADAS_COMPLETAS) >= world.season {
        return Err(CoreError::InvalidCompetition {
            motivo: "temporada ainda dentro da retencao",
        });
    }
    let completa =
        world
            .historico
            .recent_seasons
            .remove(&temporada)
            .ok_or(CoreError::NotFound {
                kind: "Temporada",
                id: u32::from(temporada),
            })?;
    world
        .historico
        .archived_seasons
        .insert(temporada, completa.summary);
    // Story 18.2: o jogo de liga europeia de agosto ja e da temporada seguinte
    let defs: BTreeMap<CompetitionId, uaifoot_rules::CompetitionDef> = world
        .competicoes
        .iter()
        .filter(|(_, c)| c.def.virada.is_some())
        .map(|(id, c)| (id, c.def.clone()))
        .collect();
    world.partidas.retain(
        |f| match f.fase.and_then(|fase| defs.get(&fase.competicao)) {
            Some(def) => crate::competitions::temporada_em(def, f.data) > temporada,
            None => f.data.year() > i32::from(temporada),
        },
    );
    world.ligas.retain(|_, l| l.temporada > temporada);
    world.chaves.retain(|_, c| c.temporada > temporada);
    Ok(())
}

/// O item existe, esta pendente e tem a `opcao`.
fn check_resposta(world: &World, id: InboxItemId, opcao: InboxOptionId) -> Result<(), CoreError> {
    let invalida = CoreError::InboxRespostaInvalida { item: id.0 };
    let item = world.inbox.get(id).map_err(|_| invalida.clone())?;
    if item.estado != InboxStatus::Pendente || !item.tem_opcao(opcao) {
        return Err(invalida);
    }
    // item 6: o convite chega mesmo com contrato exclusivo, mas so se aceita
    // depois que a diretoria liberar (mensagem clara em vez de falhar no dia)
    if item.tipo == InboxKind::ConviteSelecao
        && opcao == OPCAO_ACEITAR
        && let (Some(coach), Some(p)) = (world.tecnico_do_usuario(), item.proposta)
    {
        let nacao = world.clubes.get(p.clube)?.selecao.ok_or(invalida.clone())?;
        validar_vinculo(
            world,
            coach,
            crate::EmployerKind::Selecao(nacao),
            false,
            None,
        )?;
    }
    Ok(())
}

/// O pedido de ajuste so existe em `Negociar` de uma proposta, e cabe nas
/// faixas do pack.
fn check_negociacao(
    world: &World,
    id: InboxItemId,
    opcao: InboxOptionId,
    pedido: Option<&Negociacao>,
) -> Result<(), CoreError> {
    let proposta = world.inbox.get(id)?.proposta;
    let invalida = |motivo| CoreError::NegociacaoInvalida { motivo };
    match (proposta.is_some() && opcao == OPCAO_NEGOCIAR, pedido) {
        (false, None) => Ok(()),
        (false, Some(_)) => Err(invalida("so Negociar leva pedido")),
        (true, None) => Err(invalida("Negociar exige o pedido")),
        (true, Some(n)) => {
            let r = &world.regras_carreira()?.ofertas;
            if n.salario <= Money::ZERO || n.orcamento < Money::ZERO {
                Err(invalida("valores fora da faixa"))
            } else if !(r.duracao_min..=r.duracao_max).contains(&n.duracao_anos) {
                Err(invalida("duracao fora da faixa"))
            } else {
                Ok(())
            }
        }
    }
}

/// So no modo livre, no dia 0, para o tecnico do usuario ainda sem contrato.
fn check_escolha(world: &World, clube: ClubId) -> Result<(), CoreError> {
    let recusa = |motivo| CoreError::EscolhaClubeInvalida { motivo };
    if world.modo != ModoJogo::Livre {
        return Err(recusa("so no modo livre"));
    }
    if world.data != world.data_inicial {
        return Err(recusa("so no dia 0"));
    }
    let coach = world
        .tecnico_do_usuario()
        .ok_or(recusa("sem tecnico do usuario"))?;
    if world.contratos.iter().any(|(_, c)| c.coach_id == coach) {
        return Err(recusa("tecnico ja tem contrato"));
    }
    world.clubes.get(clube)?;
    Ok(())
}

/// Grava o contrato de clube de `coach` e devolve o seu ID.
fn firmar(
    world: &mut World,
    coach: CoachId,
    employer: EmployerKind,
    termos: Termos,
    inicio: crate::Date,
) -> Result<ContractId, CoreError> {
    let fim = data_fim(inicio, &termos)?;
    let id = ContractId(world.ids.contract);
    let next = following(id)?;
    let confianca = world.regras_carreira()?.confianca_inicial.min(100);
    let contrato = Contract {
        id,
        coach_id: coach,
        employer,
        start_date: inicio,
        end_date: fim,
        salary: termos.salario,
        club_buyout: termos.multa_clube,
        coach_buyout: termos.multa_tecnico,
        goal_bonus: termos.bonus_meta,
        transfer_budget: termos.orcamento,
        autonomy: termos.autonomia,
        exclusive_to_club: termos.exclusividade,
        board_confidence: confianca,
        fan_confidence: confianca,
        pressure: BoardPressureState::Normal,
        severance_due: Money(0),
        exit_clause: termos.clausula_saida,
        buyout_charged: Money(0),
    };
    world.contratos.insert(id, contrato)?;
    world.ids.contract = next;
    // FR-27: o técnico do usuário chega com a verba do contrato garantida já
    // nesta temporada, não só a partir da próxima virada
    if let EmployerKind::Clube(clube) = employer
        && world.tecnico_do_usuario() == Some(coach)
        && let Some(f) = world.gestao.financas.get_mut(&clube)
    {
        f.verba_garantida = termos.orcamento;
    }
    Ok(id)
}

/// Modo livre, dia 0: contrato padrao do pack e posse imediata.
fn escolher_clube(world: &mut World, clube: ClubId) -> Result<(), CoreError> {
    check_escolha(world, clube)?;
    let coach = world
        .tecnico_do_usuario()
        .ok_or(CoreError::EscolhaClubeInvalida {
            motivo: "sem tecnico do usuario",
        })?;
    let r = &world.regras_carreira()?.ofertas;
    let divisao = divisao_do_clube(world, world.clubes.get(clube)?, r);
    let f = faixa(r, divisao).ok_or(CoreError::PropostaInvalida {
        motivo: "pack sem faixas de divisao",
    })?;
    let reputacao = world.tecnicos.get(coach)?.reputacao;
    let termos = termos_de(
        r,
        divisao,
        salario_de(r, f, reputacao),
        r.duracao_padrao,
        Money(f.orcamento_transferencias),
    );
    let inicio = world.data;
    firmar(world, coach, EmployerKind::Clube(clube), termos, inicio)?;
    world.clubes.get_mut(clube)?.tecnico = coach;
    Ok(())
}

/// Firma o contrato da proposta aceita, com posse em D+1, e expira as demais.
fn aceitar_proposta(world: &mut World, item: InboxItemId) -> Result<(), CoreError> {
    let invalida = |motivo| CoreError::PropostaInvalida { motivo };
    let it = world.inbox.get(item)?;
    let proposta = it.proposta.ok_or(invalida("item sem proposta"))?;
    if it.estado != InboxStatus::Respondido(OPCAO_ACEITAR) || proposta.processada {
        return Err(CoreError::InboxRespostaInvalida { item: item.0 });
    }
    let coach = world
        .tecnico_do_usuario()
        .ok_or(invalida("sem tecnico do usuario"))?;
    if let Some(nacao) = world.clubes.get(proposta.clube)?.selecao {
        return aceitar_convite(world, item, coach, nacao, proposta.termos);
    }
    let atual = world.contratos.iter().find_map(|(id, c)| {
        (c.coach_id == coach
            && c.end_date > world.data
            && matches!(c.employer, EmployerKind::Clube(_)))
        .then_some((id, *c))
    });
    // empregado: so troca (com multa) ou renovacao no mesmo clube
    let renovacao = atual.is_some_and(|(_, c)| c.employer == EmployerKind::Clube(proposta.clube));
    let troca = atual.is_some() && !renovacao && proposta.multa_troca.is_some();
    if atual.is_some() && !renovacao && !troca {
        return Err(invalida("tecnico ja tem contrato"));
    }
    world.clubes.get(proposta.clube)?;
    validar_vinculo(
        world,
        coach,
        EmployerKind::Clube(proposta.clube),
        proposta.termos.exclusividade,
        atual.map(|(id, _)| id),
    )?;
    let inicio = world.data.add_days(1)?;
    let novo = firmar(
        world,
        coach,
        EmployerKind::Clube(proposta.clube),
        proposta.termos,
        inicio,
    )?;
    if let Some((antigo, velho)) = atual {
        // o vinculo antigo acaba onde o novo comeca: nunca dois clubes ativos
        let r = &world.regras_carreira()?.ofertas;
        let reducao = i64::from(r.fidelidade_reducao_bps);
        let c = world.contratos.get_mut(antigo)?;
        c.end_date = inicio;
        if renovacao {
            let n = world.contratos.get_mut(novo)?;
            n.board_confidence = velho.board_confidence;
            n.fan_confidence = velho.fan_confidence;
        } else {
            c.buyout_charged = proposta.multa_troca.unwrap_or(Money(0));
            let coach = world.tecnicos.get_mut(coach)?;
            // `clamp` garante que cabe em u16
            coach.fidelidade = (i64::from(coach.fidelidade) - reducao).clamp(0, 10_000) as u16;
        }
    }
    let demais: Vec<InboxItemId> = world
        .inbox
        .iter()
        .filter(|(id, i)| {
            *id != item
                && i.tipo == InboxKind::Proposta
                && i.proposta.is_some_and(|p| !p.processada)
                && matches!(i.estado, InboxStatus::Pendente | InboxStatus::Respondido(_))
        })
        .map(|(id, _)| id)
        .collect();
    for id in demais {
        let outra = world.inbox.get_mut(id)?;
        outra.estado = InboxStatus::Expirado(OPCAO_RECUSAR);
        if let Some(p) = outra.proposta.as_mut() {
            p.processada = true;
        }
    }
    if let Some(p) = world.inbox.get_mut(item)?.proposta.as_mut() {
        p.processada = true;
    }
    Ok(())
}

fn saturar_confianca(atual: u8, delta: i64) -> u8 {
    // o clamp garante que cabe em u8
    i64::from(atual).saturating_add(delta).clamp(0, 100) as u8
}

/// Demissao: o contrato acaba hoje e o clube passa a dever a multa.
fn demitir(world: &mut World, contrato: ContractId) -> Result<(), CoreError> {
    let hoje = world.data;
    let c = world.contratos.get_mut(contrato)?;
    if c.end_date <= hoje {
        return Err(CoreError::PropostaInvalida {
            motivo: "contrato ja encerrado",
        });
    }
    c.end_date = hoje;
    c.severance_due = c.club_buyout;
    c.pressure = BoardPressureState::Normal;
    Ok(())
}

/// Pedido de demissao confirmado: o contrato acaba hoje, a multa do tecnico
/// fica registrada (zero com clausula de saida) e a reputacao dele cai
/// `OfertasRules::reputacao_demissao_bps`.
fn rescindir(world: &mut World, contrato: ContractId) -> Result<(), CoreError> {
    let hoje = world.data;
    let c = *world.contratos.get(contrato)?;
    if !c.ativo(hoje) || !matches!(c.employer, EmployerKind::Clube(_)) {
        return Err(CoreError::AcaoInvalida {
            motivo: "sem contrato de clube vigente",
        });
    }
    let r = &world.regras_carreira()?.ofertas;
    let multa = multa_de_demissao(&c, hoje, r);
    let queda = r.reputacao_demissao_bps;
    // tela 71: quem sai no meio do contrato perde reputacao
    let tecnico = world.tecnicos.get_mut(c.coach_id)?;
    tecnico.reputacao = tecnico.reputacao.saturating_sub(queda);
    // a multa sai do patrimonio do tecnico do usuario; a da IA so se registra
    if Some(c.coach_id) == world.tecnico_do_usuario()
        && multa.0 > 0
        && let EmployerKind::Clube(clube) = c.employer
    {
        lancar(
            world,
            OrigemLancamento::MultaRescisoria(clube),
            Money(-multa.0),
        )?;
    }
    let c = world.contratos.get_mut(contrato)?;
    c.end_date = hoje;
    c.buyout_charged = multa;
    c.pressure = BoardPressureState::Normal;
    Ok(())
}

/// Debita o curso da proxima licenca e marca a conclusao.
fn iniciar_curso(world: &mut World) -> Result<(), CoreError> {
    let (destino, custo) = crate::curso_disponivel(world, Money::ZERO)?;
    let meses = world
        .regras_carreira()?
        .licenca
        .curso_meses
        .do_nivel(destino.nivel());
    let dias = i32::try_from(meses.saturating_mul(30)).map_err(|_| CoreError::InvalidRange)?;
    let conclusao = world.data.add_days(dias)?;
    if custo.0 > 0 {
        lancar(
            world,
            OrigemLancamento::CursoLicenca(destino),
            Money(-custo.0),
        )?;
    }
    world.patrimonio.curso = Some(crate::CursoLicenca { destino, conclusao });
    Ok(())
}

/// Fim do curso: licenca acima, atributos `+pontos` (teto 20) e a reputacao
/// que a nova licenca vale a mais.
/// Cada ponto vai ao atributo mais baixo abaixo do teto (empate: o primeiro
/// da ficha). Sem ficha (IA do pack), so a Tatica sobe.
fn evoluir_tecnico(world: &mut World, coach: CoachId, pontos: u16) -> Result<(), CoreError> {
    let teto = world.regras_carreira()?.evolucao.teto;
    let tecnico = world.tecnicos.get_mut(coach)?;
    let Some(ficha) = tecnico.ficha.as_mut() else {
        let ganho = u8::try_from(pontos).unwrap_or(u8::MAX);
        tecnico.tatica = tecnico
            .tatica
            .saturating_add(ganho)
            .min(teto)
            .max(tecnico.tatica);
        return Ok(());
    };
    let a = &mut ficha.atributos;
    let mut attrs = a.todos_mut();
    for _ in 0..pontos {
        let Some(menor) = attrs
            .iter_mut()
            .filter(|v| ***v < teto)
            .min_by_key(|v| ***v)
        else {
            break;
        };
        **menor += 1;
    }
    tecnico.tatica = a.tatica;
    Ok(())
}

fn concluir_curso(world: &mut World) -> Result<(), CoreError> {
    let curso = world.patrimonio.curso.ok_or(CoreError::AcaoInvalida {
        motivo: "sem curso em andamento",
    })?;
    let coach = world.tecnico_do_usuario().ok_or(CoreError::AcaoInvalida {
        motivo: "sem tecnico do usuario",
    })?;
    let regras = world.regras_carreira()?;
    let pontos = regras.licenca.curso_pontos_atributo;
    let pesos = &regras.reputacao_inicial.licenca;
    let peso = |l: crate::Licenca| match l {
        crate::Licenca::C => pesos.c,
        crate::Licenca::B => pesos.b,
        crate::Licenca::A => pesos.a,
        crate::Licenca::Pro => pesos.pro,
    };
    let atual = world
        .tecnicos
        .get(coach)?
        .ficha
        .as_ref()
        .ok_or(CoreError::AcaoInvalida {
            motivo: "tecnico sem ficha",
        })?
        .licenca;
    let ganho = peso(curso.destino).saturating_sub(peso(atual));
    let tecnico = world.tecnicos.get_mut(coach)?;
    let ficha = tecnico.ficha.as_mut().ok_or(CoreError::AcaoInvalida {
        motivo: "tecnico sem ficha",
    })?;
    ficha.licenca = curso.destino;
    let a = &mut ficha.atributos;
    for v in a.todos_mut() {
        *v = v.saturating_add(pontos).min(20);
    }
    tecnico.tatica = a.tatica;
    tecnico.reputacao = tecnico
        .reputacao
        .saturating_add(ganho)
        .min(crate::career::profile::REPUTACAO_MAX);
    world.patrimonio.curso = None;
    Ok(())
}

/// Soma `valor` ao patrimonio e guarda a linha do extrato; o saldo nunca fica
/// negativo.
/// Lanca no patrimonio do tecnico do usuario; o debito que o saldo nao cobre
/// e `SaldoInsuficiente`.
pub(crate) fn lancar(
    world: &mut World,
    origem: OrigemLancamento,
    valor: Money,
) -> Result<(), CoreError> {
    if valor.0 < 0 {
        crate::exigir_saldo(world, Money(valor.0.saturating_neg()))?;
    }
    let p = &mut world.patrimonio;
    // pagar a taxa em atraso levanta a suspensao
    if let (OrigemLancamento::TaxaLicenca { temporada, .. }, Some(t)) = (origem, p.taxa_pendente)
        && t.temporada == temporada
    {
        p.taxa_pendente = None;
    }
    p.saldo = p.saldo.saturating_add(valor);
    p.extrato.push(crate::Lancamento {
        data: world.data,
        temporada: world.season,
        origem,
        valor,
    });
    Ok(())
}

/// Contratacao da IA: contrato com posse hoje; o tecnico assume o clube. Devolve
/// o evento da troca de comando.
fn contratar_ia(
    world: &mut World,
    coach: CoachId,
    clube: ClubId,
    termos: Termos,
) -> Result<Option<GameEventKind>, CoreError> {
    let invalida = |motivo| CoreError::PropostaInvalida { motivo };
    if world.tecnicos.get(coach)?.controle != Controle::Ia {
        return Err(invalida("tecnico nao e da IA"));
    }
    world.clubes.get(clube)?;
    let hoje = world.data;
    let ocupado = world.contratos.iter().any(|(_, c)| {
        c.end_date > hoje && (c.coach_id == coach || c.employer == EmployerKind::Clube(clube))
    });
    if ocupado {
        return Err(invalida("tecnico ou clube ja tem contrato"));
    }
    firmar(world, coach, EmployerKind::Clube(clube), termos, hoje)?;
    let club = world.clubes.get_mut(clube)?;
    let trocou = club.tecnico != coach;
    club.tecnico = coach;
    // so a troca de comando e noticia; o contrato do tecnico do pack nao
    Ok(trocou.then_some(GameEventKind::TecnicoContratado {
        clube,
        tecnico: coach,
    }))
}

/// A posse chegou: o clube do contrato passa a ter o tecnico.
fn efetivar_contrato(world: &mut World, contrato: ContractId) -> Result<(), CoreError> {
    let c = *world.contratos.get(contrato)?;
    let clube = match c.employer {
        EmployerKind::Clube(clube) => clube,
        EmployerKind::Selecao(nacao) => clube_da_selecao(world, nacao)?,
    };
    if c.start_date > world.data {
        return Err(CoreError::PropostaInvalida {
            motivo: "a posse ainda nao chegou",
        });
    }
    world.clubes.get_mut(clube)?.tecnico = c.coach_id;
    Ok(())
}

/// O clube que representa a selecao da `nacao`.
fn clube_da_selecao(world: &World, nacao: NationId) -> Result<ClubId, CoreError> {
    world
        .clubes
        .iter()
        .find_map(|(id, c)| (c.selecao == Some(nacao)).then_some(id))
        .ok_or(CoreError::NotFound {
            kind: "Selecao",
            id: nacao.0,
        })
}

fn abrir_vaga(
    world: &mut World,
    nacao: NationId,
    motivo: crate::VacancyReason,
) -> Result<(), CoreError> {
    clube_da_selecao(world, nacao)?;
    let hoje = world.data;
    let n = world.selecoes.get_mut(nacao)?;
    if n.vaga.is_some() {
        return Err(CoreError::AcaoInvalida {
            motivo: "o cargo ja esta vago",
        });
    }
    n.vaga = Some(NationalVacancy {
        desde: hoje,
        motivo,
    });
    Ok(())
}

/// A IA firma o contrato de selecao (posse hoje) e a vaga fecha. Devolve o
/// evento da troca de comando.
fn contratar_selecao(
    world: &mut World,
    coach: CoachId,
    nacao: NationId,
    termos: Termos,
) -> Result<GameEventKind, CoreError> {
    let invalida = |motivo| CoreError::PropostaInvalida { motivo };
    if world.tecnicos.get(coach)?.controle != Controle::Ia {
        return Err(invalida("tecnico nao e da IA"));
    }
    let clube = clube_da_selecao(world, nacao)?;
    let hoje = world.data;
    if world.selecoes.get(nacao)?.vaga.is_none() {
        return Err(invalida("o cargo nao esta vago"));
    }
    let employer = EmployerKind::Selecao(nacao);
    validar_vinculo(world, coach, employer, false, None)?;
    firmar(world, coach, employer, termos, hoje)?;
    world.selecoes.get_mut(nacao)?.vaga = None;
    world.clubes.get_mut(clube)?.tecnico = coach;
    Ok(GameEventKind::TecnicoContratado {
        clube,
        tecnico: coach,
    })
}

/// O usuario aceitou o convite: contrato de selecao com posse em D+1; a vaga
/// fecha ja, e o item vira tratado.
fn aceitar_convite(
    world: &mut World,
    item: InboxItemId,
    coach: CoachId,
    nacao: NationId,
    termos: Termos,
) -> Result<(), CoreError> {
    if world.selecoes.get(nacao)?.vaga.is_none() {
        return Err(CoreError::PropostaInvalida {
            motivo: "o cargo nao esta vago",
        });
    }
    let employer = EmployerKind::Selecao(nacao);
    validar_vinculo(world, coach, employer, false, None)?;
    let inicio = world.data.add_days(1)?;
    firmar(world, coach, employer, termos, inicio)?;
    world.selecoes.get_mut(nacao)?.vaga = None;
    if let Some(p) = world.inbox.get_mut(item)?.proposta.as_mut() {
        p.processada = true;
    }
    Ok(())
}

/// Valida e grava o novo estado do item; em erro nada muda.
fn resolver_inbox(
    world: &mut World,
    id: InboxItemId,
    opcao: InboxOptionId,
    estado: InboxStatus,
) -> Result<(), CoreError> {
    check_resposta(world, id, opcao)?;
    world.inbox.get_mut(id)?.estado = estado;
    Ok(())
}

fn existing<Id>(reference: Ref<Id>) -> Result<Id, CoreError> {
    match reference {
        Ref::Id(id) => Ok(id),
        Ref::Tmp(tmp) => Err(CoreError::TmpRefNaoResolvido { tmp: tmp.0 }),
    }
}

fn create(world: &mut World, entity: NewEntity) -> Result<AllocatedId, CoreError> {
    match entity {
        NewEntity::Player(mut player) => {
            player.estado.moral = i64::from(player.estado.moral).clamp(MORAL_MIN, MORAL_MAX) as u8;
            let id = PlayerId(world.ids.player);
            let next = following(id)?;
            world.jogadores.insert(id, player)?;
            world.ids.player = next;
            Ok(AllocatedId::Player(id))
        }
        NewEntity::Stadium(stadium) => {
            let id = StadiumId(world.ids.stadium);
            let next = following(id)?;
            world.estadios.insert(id, stadium)?;
            world.ids.stadium = next;
            Ok(AllocatedId::Stadium(id))
        }
        NewEntity::Inbox(mut item) => {
            if let Some(proposta) = &item.proposta {
                world.clubes.get(proposta.clube)?;
                if !matches!(item.tipo, InboxKind::Proposta | InboxKind::ConviteSelecao) {
                    return Err(CoreError::InboxItemInvalido {
                        motivo: "proposta em item que nao e Proposta",
                    });
                }
            }
            let motivo = if item.opcoes.is_empty() {
                Some("sem opcoes")
            } else if item
                .opcoes
                .iter()
                .enumerate()
                .any(|(i, o)| item.opcoes[..i].iter().any(|p| p.id == o.id))
            {
                Some("opcoes repetidas")
            } else if item.prazo < world.data {
                Some("prazo no passado")
            } else {
                None
            };
            if let Some(motivo) = motivo {
                return Err(CoreError::InboxItemInvalido { motivo });
            }
            let id = InboxItemId(world.ids.inbox_item);
            let next = following(id)?;
            item.id = id;
            item.criado_em = world.data;
            item.estado = InboxStatus::Pendente;
            world.inbox.insert(id, item)?;
            world.ids.inbox_item = next;
            Ok(AllocatedId::Inbox(id))
        }
        NewEntity::Coach(coach) => {
            world.nomes.get(coach.nome)?;
            let id = CoachId(world.ids.coach);
            let next = following(id)?;
            world.tecnicos.insert(id, coach)?;
            world.ids.coach = next;
            Ok(AllocatedId::Coach(id))
        }
        NewEntity::Fixture(fixture) => {
            if fixture.mandante == fixture.visitante {
                return Err(CoreError::InvalidCompetition {
                    motivo: crate::error::CONTRA_SI_MESMO,
                });
            }
            world.clubes.get(fixture.mandante)?;
            world.clubes.get(fixture.visitante)?;
            if let Some(fase) = fixture.fase {
                world.fase_def(fase)?;
            }
            let id = MatchId(world.ids.match_);
            let next = following(id)?;
            world.partidas.insert(id, fixture)?;
            world.ids.match_ = next;
            Ok(AllocatedId::Match(id))
        }
    }
}

/// Proximo contador depois de `id`; estourar e erro, nunca reuso.
fn following<Id: EntityId>(id: Id) -> Result<u32, CoreError> {
    id.raw()
        .checked_add(1)
        .ok_or(CoreError::IdsEsgotados { kind: Id::KIND })
}

/// Valida a ficha contra o `RuleSet` e o mundo e cria o tecnico do usuario; o
/// `CoachId` nasce aqui. Em erro o mundo nao muda.
fn criar_tecnico(world: &mut World, regras: &str, ficha: Ficha) -> Result<AllocatedId, CoreError> {
    let rep = &world.conjunto(regras)?.carreira.reputacao_inicial;
    validar_ficha(&ficha, rep)?;
    let reputacao = reputacao_inicial(&ficha, rep);
    for selecao in [Some(ficha.nacionalidade), ficha.selecao_alvo]
        .into_iter()
        .flatten()
    {
        if world.selecoes.get(selecao).is_err() {
            return Err(FichaError::SelecaoInexistente { selecao: selecao.0 }.into());
        }
    }
    let id = CoachId(world.ids.coach);
    let next = following(id)?;
    let coach = Coach {
        origem: None,
        nome: world.nomes.intern(ficha.nome.trim())?,
        pais: ficha.nacionalidade,
        tatica: ficha.atributos.tatica,
        controle: Controle::Usuario,
        reputacao,
        objetivo_selecao: ficha.selecao_alvo,
        fidelidade: 10_000,
        salario_mercado: Default::default(),
        ranking: Default::default(),
        ficha: Some(ficha),
    };
    world.tecnicos.insert(id, coach)?;
    world.ids.coach = next;
    Ok(AllocatedId::Coach(id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::match_sim::tests::world;

    /// A varredura de antes, so para comparar.
    fn clubes_antigos(world: &World, jogador: PlayerId) -> Vec<ClubId> {
        world
            .clubes
            .iter()
            .filter(|(_, c)| c.profissionais.contains(&jogador) || c.juniores.contains(&jogador))
            .map(|(id, _)| id)
            .collect()
    }

    #[test]
    fn o_clube_pelo_contrato_bate_com_a_varredura_dos_elencos() -> Result<(), CoreError> {
        let mut w = world()?;
        let fim = w.data.add_days(365)?;
        // clubes 0 a 3 com contrato; 4 a 7 sem (regen recem-criado)
        for c in 0..4 {
            for &j in &w.clubes.get(ClubId(c))?.profissionais.clone() {
                let k = crate::mercado::novo_contrato(&w, ClubId(c), Money(100), fim);
                w.mercado.contratos.insert(j, k);
            }
        }
        // venda sem contrato novo: o contrato ainda cita o clube 0
        let vendido = w.clubes.get(ClubId(0))?.profissionais[0];
        w.clubes
            .get_mut(ClubId(0))?
            .profissionais
            .retain(|&p| p != vendido);
        w.clubes.get_mut(ClubId(5))?.juniores.push(vendido);
        // uma selecao com atletas de clubes com e sem contrato
        let mut selecao = w.clubes.get(ClubId(0))?.clone();
        selecao.selecao = Some(NationId(0));
        selecao.profissionais = vec![
            w.clubes.get(ClubId(1))?.profissionais[0],
            w.clubes.get(ClubId(6))?.profissionais[0],
            vendido,
        ];
        w.clubes.insert(ClubId(8), selecao)?;
        let ids: Vec<PlayerId> = w.jogadores.iter().map(|(id, _)| id).collect();
        for j in ids {
            assert_eq!(clubes_do_jogador(&w, j), clubes_antigos(&w, j), "{j:?}");
        }
        Ok(())
    }
}

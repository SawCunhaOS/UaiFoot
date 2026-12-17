//! O ciclo fixo do dia: etapas-barreira sobre [`World`].

use crate::{
    AberturaDeLigas, Atuacao, Career, CoachRanking, Command, Contra, CoreError, DailyRecovery,
    EventPriority, Fixture, GameEvent, GameEventKind, InboxStatus, MatchId, MatchInput,
    MatchResult, OrderKey, PostMatchRecovery, Ref, RegistroDeLigas, Stage, System, SystemTag,
    UserCommand, Virada, World, apply, apply_stage_batch, comandos_convocar,
    comandos_de_convocacao, compute_match_ratings, delegacoes_do_dia, desempate_da_partida,
    escalar_arbitro, escalar_contra, limite_de_trocas, par_map_sorted, partidas_do_dia,
    politica_padrao_item, request_contract_renewal, request_resignation, simular,
};

impl Stage {
    /// Ordem de execucao. Sistema novo entra numa etapa desta lista.
    pub const ALL: [Self; 10] = [
        Self::ComandosDoUsuario,
        Self::MatchDay,
        Self::PostMatch,
        Self::Market,
        Self::Club,
        Self::Career,
        Self::Aggregate,
        Self::DayReport,
        Self::MonthStart,
        Self::Virada,
    ];

    /// A etapa roda no dia atual do mundo? `MonthStart` so no dia 1 e `Virada`
    /// so na data de virada do calendario do pack.
    pub fn applies(self, world: &World) -> bool {
        match self {
            Self::MonthStart => world.data.day() == 1,
            Self::Virada => {
                world
                    .calendario
                    .virada
                    .is_some_and(|v| (v.mes, v.dia) == (world.data.month(), world.data.day()))
                    || crate::competitions::virada_propria_hoje(world).is_some()
            }
            _ => true,
        }
    }
}

/// Simula o dia `world.data` com `systems` e avanca a data. Devolve os eventos
/// do dia em ordem de aplicacao.
///
/// Em caso de erro o mundo fica pela metade; o `advance` do engine descarta.
pub fn run_day(world: &mut World, systems: &[&dyn System]) -> Result<Vec<GameEvent>, CoreError> {
    let mut events = Vec::new();
    run_stages(world, systems, &Stage::ALL, &mut events)?;
    close_day(world, &events)?;
    Ok(events)
}

/// Roda as `stages` do dia, juntando os eventos aos de `events` (a numeracao
/// continua dali). O dia pode parar entre duas etapas e retomar depois.
pub fn run_stages(
    world: &mut World,
    systems: &[&dyn System],
    stages: &[Stage],
    events: &mut Vec<GameEvent>,
) -> Result<(), CoreError> {
    let date = world.data;
    for &stage in stages {
        if !stage.applies(world) {
            continue;
        }
        // a agenda escreve no mundo (item G), então vem antes dos índices,
        // que só valem com o mundo imutável
        if stage == Stage::ComandosDoUsuario {
            crate::atualizar_agendas(world);
        }
        // os índices valem só durante a leitura, com o mundo imutável; são
        // apagados antes de qualquer `apply` (ver `crate::indices`)
        crate::indices::montar(world);
        let batch = collect(world, stage, systems);
        crate::indices::apagar(world);
        let batch = batch?;
        let emitted = apply_stage_batch(world, batch)?;
        let seq = u32::try_from(events.len()).unwrap_or(u32::MAX)..=u32::MAX;
        events.extend(
            emitted
                .into_iter()
                .zip(seq)
                .map(|((priority, kind), seq)| GameEvent {
                    date,
                    minute: kind.minuto(),
                    seq,
                    priority,
                    kind,
                }),
        );
    }
    Ok(())
}

/// Grava os eventos do dia e avanca a data.
pub fn close_day(world: &mut World, events: &[GameEvent]) -> Result<(), CoreError> {
    apply(world, Command::GravarEventos(events.to_vec()))?;
    apply(world, Command::AdvanceDate)?;
    Ok(())
}

/// A leitura da barreira: todos os sistemas da etapa veem o mesmo `&World` e os
/// comandos saem ordenados por [`OrderKey`].
fn collect(
    world: &World,
    stage: Stage,
    systems: &[&dyn System],
) -> Result<Vec<(OrderKey, Command)>, CoreError> {
    let of_stage: Vec<&dyn System> = systems
        .iter()
        .copied()
        .filter(|s| s.stage() == stage)
        .collect();
    let batch: Vec<(OrderKey, Command)> = par_map_sorted(&of_stage, |system| {
        let emitter = system.tag();
        // o indice e local ao sistema: nenhum contador compartilhado
        let commands = system.try_run(world)?;
        Ok((0..=u32::MAX)
            .zip(commands)
            .map(|(local_idx, command)| {
                let key = OrderKey {
                    stage,
                    kind: command.kind(),
                    entity_raw_id: command.entity_raw_id(),
                    emitter,
                    local_idx,
                };
                (key, command)
            })
            .collect::<Vec<_>>())
    })
    .into_iter()
    .collect::<Result<Vec<_>, CoreError>>()?
    .into_iter()
    .flatten()
    .collect();
    // ordena so as chaves com o indice: mover o `Command` inteiro a cada troca
    // era ~10% da temporada (memmove). As chaves sao unicas na etapa, entao a
    // ordenacao instavel da a mesma ordem da estavel
    let mut ordem: Vec<(OrderKey, usize)> = batch.iter().map(|(k, _)| *k).zip(0..).collect();
    ordem.sort_unstable();
    debug_assert!(
        ordem.windows(2).all(|w| w[0].0 < w[1].0),
        "OrderKey duplicada na etapa {stage:?}"
    );
    let mut comandos: Vec<Option<Command>> = batch.into_iter().map(|(_, c)| Some(c)).collect();
    Ok(ordem
        .into_iter()
        .filter_map(|(k, i)| Some((k, comandos.get_mut(i)?.take()?)))
        .collect())
}

/// Consome a fila do usuario.
pub(crate) struct UserCommands;

impl System for UserCommands {
    fn stage(&self) -> Stage {
        Stage::ComandosDoUsuario
    }

    fn tag(&self) -> SystemTag {
        SystemTag::CicloDiario
    }

    fn run(&self, world: &World) -> Vec<Command> {
        // o prazo de convocacao abre (ou vence) antes da fila do dia
        let mut abertura = comandos_de_convocacao(world);
        let queue = &world.comandos_do_usuario;
        if queue.is_empty() {
            return abertura;
        }
        let coach = world.tecnico_do_usuario();
        let received = queue.iter().flat_map(|command| match command {
            UserCommand::Registrar { codigo } => vec![Command::Emit {
                priority: EventPriority::Silencioso,
                kind: GameEventKind::ComandoRecebido { codigo: *codigo },
            }],
            UserCommand::DefinirOpcao(opcao) => vec![Command::DefinirOpcao(opcao.clone())],
            UserCommand::DefinirEscalacao { clube, escalacao } => {
                vec![Command::DefinirEscalacao {
                    clube: *clube,
                    escalacao: escalacao.clone(),
                }]
            }
            UserCommand::DefinirNumero {
                clube,
                jogador,
                numero,
            } => vec![Command::DefinirNumero {
                clube: *clube,
                jogador: *jogador,
                numero: *numero,
            }],
            UserCommand::Responder {
                id,
                opcao,
                negociacao,
            } => vec![Command::ResponderInbox {
                id: *id,
                opcao: *opcao,
                negociacao: *negociacao,
            }],
            UserCommand::EscolherClube { clube } => vec![Command::EscolherClube { clube: *clube }],
            // o pedido ja foi conferido ao entrar na fila; o que a regra
            // recusar agora some sem efeito
            UserCommand::PedirRenovacaoOuAumento { salario } => coach
                .map(|c| request_contract_renewal(world, c, *salario))
                .unwrap_or_default(),
            UserCommand::EscolherPartida(partida) => escolher_partida(world, *partida),
            UserCommand::PedirDemissao { confirmado } => coach
                .and_then(|c| request_resignation(world, c, *confirmado).ok())
                .unwrap_or_default(),
            // nunca entra na fila
            UserCommand::AoVivo(_) => Vec::new(),
            // conferido ao entrar na fila; sem saldo agora, some sem efeito
            UserCommand::InscreverCurso => crate::curso_disponivel(world, crate::Money::ZERO)
                .map(|_| vec![Command::IniciarCurso])
                .unwrap_or_default(),
            // conferidos ao entrar na fila; o que deixou de caber some
            UserCommand::Curso(curso) => crate::career::cursos::comandos_do_curso(world, *curso),
            UserCommand::EscolherAuxiliar(perfil) => {
                crate::career::cursos::comandos_do_auxiliar(world, *perfil)
            }
            // conferida ao entrar na fila; vaga que fechou some sem efeito
            UserCommand::Candidatar(cargo) => {
                crate::career::candidatura::candidatura(world, *cargo).unwrap_or_default()
            }
            // conferida ao entrar na fila; o que a regra recusar agora some
            UserCommand::Convocar(lista) => comandos_convocar(world, lista).unwrap_or_default(),
            UserCommand::Clube(pedido) => crate::gestao::comandos_do_pedido(world, pedido),
            UserCommand::Mercado(pedido) => {
                crate::mercado::pedidos::comandos_do_pedido(world, pedido)
            }
            UserCommand::Carreira(pedido) => {
                crate::career::painel::comandos_do_pedido(world, pedido)
            }
            // conferido ao entrar na fila; o que mudou desde entao some
            UserCommand::PedirFimExclusividade => coach
                .filter(|&c| crate::career::offers::checar_pedido_exclusividade(world, c).is_ok())
                .and_then(|c| crate::career::offers::responder_pedido_exclusividade(world, c).ok())
                .unwrap_or_default(),
        });
        let dequeue = Command::Dequeue {
            quantidade: queue.len(),
        };
        abertura.extend(received.chain([dequeue]));
        abertura
    }
}

/// Registra a escolha e refaz as delegacoes do dia da partida: a escolhida do
/// clube dispensa a delegacao. Partida sem jogo marcado some sem efeito.
fn escolher_partida(world: &World, partida: MatchId) -> Vec<Command> {
    let Ok(f) = world.partidas.get(partida) else {
        return Vec::new();
    };
    let mut d = world.delegacoes.clone();
    // uma escolha por dia: a nova substitui a anterior do mesmo dia
    d.escolhas
        .retain(|m| world.partidas.get(*m).is_ok_and(|x| x.data != f.data));
    d.escolhas.push(partida);
    d.escolhas.sort_unstable();
    d.ativas.retain(|(dia, _)| *dia != f.data);
    d.ativas.extend(
        delegacoes_do_dia(world, f.data, &d.escolhas)
            .into_iter()
            .map(|x| (f.data, x)),
    );
    vec![Command::DefinirDelegacoes(d)]
}

/// Fecha o dia da caixa de entrada: todo item pendente com `prazo <= hoje` e
/// respondido pela `politica_padrao`.
pub struct ExpiracaoInbox;

impl System for ExpiracaoInbox {
    fn stage(&self) -> Stage {
        Stage::DayReport
    }

    fn tag(&self) -> SystemTag {
        SystemTag::Inbox
    }

    fn run(&self, world: &World) -> Vec<Command> {
        world
            .inbox
            .iter()
            .filter(|(_, i)| i.estado == InboxStatus::Pendente && i.prazo <= world.data)
            .map(|(id, item)| Command::ExpirarInbox {
                id,
                opcao: politica_padrao_item(world, item),
            })
            .collect()
    }
}

/// Anuncia que uma etapa de calendario rodou.
struct Milestone(Stage, EventPriority, GameEventKind);

impl System for Milestone {
    fn stage(&self) -> Stage {
        self.0
    }

    fn tag(&self) -> SystemTag {
        SystemTag::CicloDiario
    }

    fn run(&self, _: &World) -> Vec<Command> {
        vec![Command::Emit {
            priority: self.1,
            kind: self.2,
        }]
    }
}

/// Joga as partidas do dia, em paralelo. A seed vem de fora do [`World`].
pub struct MatchDay {
    pub seed: u64,
}

impl System for MatchDay {
    fn stage(&self) -> Stage {
        Stage::MatchDay
    }

    fn tag(&self) -> SystemTag {
        SystemTag::Partida
    }

    fn run(&self, world: &World) -> Vec<Command> {
        // jogadas ao vivo: so falta registrar
        if let Some(dia) = &world.dia_aberto {
            return dia.comandos();
        }
        par_map_sorted(&partidas_do_dia(world), |(id, fixture)| {
            jogar(world, self.seed, *id, fixture)
        })
        .into_iter()
        .flatten()
        .collect()
    }
}

/// O que a partida marcada leva a campo hoje.
pub(crate) fn entrada_da_partida(
    world: &World,
    seed: u64,
    partida: MatchId,
    fixture: &Fixture,
) -> Result<MatchInput, CoreError> {
    let competicao = fixture.fase.map(|f| f.competicao);
    let regras = world.conjunto(&fixture.regras)?;
    let desempate = desempate_da_partida(world, partida, fixture)?;
    // a IA monta o time contra o adversario; campo neutro nao tem mando. O
    // clube do usuario sem escalacao gravada joga a automatica que a Tatica
    // mostra, nunca o plano da IA.
    let usuario = crate::gestao::clube_do_usuario(world);
    let contra = |clube, adversario, mando: i8| {
        (usuario != Some(clube)).then_some(Contra {
            adversario,
            mando: if desempate.campo_neutro { 0 } else { mando },
        })
    };
    Ok(MatchInput {
        partida,
        data: fixture.data,
        tipo: fixture.tipo,
        mandante: escalar_contra(
            world,
            fixture.mandante,
            regras,
            contra(fixture.mandante, fixture.visitante, 1),
        )?,
        visitante: escalar_contra(
            world,
            fixture.visitante,
            regras,
            contra(fixture.visitante, fixture.mandante, -1),
        )?,
        caos: world.opcoes.caos,
        regras: fixture.regras.clone(),
        limite_trocas: limite_de_trocas(fixture.tipo),
        // pack sem quadro: o apito e a verdade
        arbitro: escalar_arbitro(world, seed, competicao, fixture.data, partida).ok(),
        competicao,
        tiebreak: desempate.tiebreak,
        prior_aggregate: desempate.prior_aggregate,
        campo_neutro: desempate.campo_neutro,
    })
}

/// O resultado e os lances de uma partida do calendario.
// ponytail: sem os dois times no minimo das Leis a partida fica sem resultado e
// vira um evento, para o dia nao travar o save
fn jogar(world: &World, seed: u64, partida: MatchId, fixture: &Fixture) -> Vec<Command> {
    let simulada = entrada_da_partida(world, seed, partida, fixture)
        .and_then(|input| simular(world, &input, seed));
    match simulada {
        Ok((resultado, eventos, atuacoes)) => {
            comandos_da_partida(partida, Some((resultado, &eventos, atuacoes)))
        }
        Err(_) => comandos_da_partida(partida, None),
    }
}

/// Os comandos que registram uma partida jogada; `None`: nao realizada.
pub(crate) fn comandos_da_partida(
    partida: MatchId,
    jogada: Option<(MatchResult, &[GameEventKind], Vec<Atuacao>)>,
) -> Vec<Command> {
    let emitir = |kind| Command::Emit {
        priority: EventPriority::Silencioso,
        kind,
    };
    let Some((resultado, eventos, atuacoes)) = jogada else {
        return vec![emitir(GameEventKind::PartidaNaoRealizada { partida })];
    };
    let registro = Command::RegistrarResultado {
        partida,
        resultado,
        atuacoes,
    };
    std::iter::once(registro)
        .chain(eventos.iter().copied().map(emitir))
        .collect()
}

/// Suspensoes, lesoes (ambas a partir de D+1), desgaste, notas e moral das
/// partidas do dia.
pub struct PostMatch {
    /// A seed do save: o clima do jogo (story 12.3) sai dela.
    pub seed: u64,
}

impl System for PostMatch {
    fn stage(&self) -> Stage {
        Stage::PostMatch
    }

    fn tag(&self) -> SystemTag {
        SystemTag::Partida
    }

    fn run(&self, world: &World) -> Vec<Command> {
        if world.pos_jogo.is_empty() {
            return Vec::new();
        }
        let mut commands = vec![Command::EncerrarPosJogo];
        for sumula in &world.pos_jogo {
            let Ok(fixture) = world.partidas.get(sumula.partida) else {
                continue;
            };
            let Ok(conjunto) = world.conjunto(&fixture.regras) else {
                continue;
            };
            let leis = &conjunto.leis;
            let tabela = &conjunto.notas;
            if world.rivais(fixture.mandante, fixture.visitante) {
                commands.push(Command::Emit {
                    priority: EventPriority::Feed,
                    kind: GameEventKind::ClassicoDisputado {
                        partida: sumula.partida,
                        mandante: fixture.mandante,
                        visitante: fixture.visitante,
                    },
                });
            }
            // story 12.3: calor e altitude cansam mais
            let extra = [fixture.mandante, fixture.visitante]
                .map(|c| crate::gestao::estadio::desgaste_extra_pct(world, self.seed, fixture, c));
            for atuacao in &sumula.atuacoes {
                let extra = extra[usize::from(atuacao.clube != fixture.mandante)];
                pos_jogo(
                    world,
                    atuacao,
                    leis.amarelos_suspensao,
                    extra,
                    &mut commands,
                );
            }
            if let Ok(notas) = compute_match_ratings(world, fixture, &sumula.atuacoes, tabela) {
                for rating in &notas {
                    commands.push(Command::RegistrarNotaJogador {
                        jogador: Ref::Id(rating.player_id),
                        half_stars: rating.half_stars,
                        craque: rating.is_man_of_the_match,
                    });
                    if let Some(hs) = rating.half_stars {
                        let mut delta: i64 = 0;
                        if hs >= tabela.moral_nota_alta_limiar_meias {
                            delta += i64::from(tabela.moral_nota_alta_delta);
                            commands.push(Command::Emit {
                                priority: EventPriority::Feed,
                                kind: GameEventKind::SelecaoDaRodadaEleito {
                                    partida: sumula.partida,
                                    jogador: rating.player_id,
                                    half_stars: hs,
                                },
                            });
                        }
                        if hs <= tabela.moral_nota_baixa_limiar_meias {
                            delta += i64::from(tabela.moral_nota_baixa_delta);
                        }
                        if rating.is_man_of_the_match {
                            delta += i64::from(tabela.moral_craque_delta);
                            commands.push(Command::Emit {
                                priority: EventPriority::Feed,
                                kind: GameEventKind::CraqueDoJogoEleito {
                                    partida: sumula.partida,
                                    jogador: rating.player_id,
                                    half_stars: hs,
                                },
                            });
                        }
                        if delta != 0 {
                            commands.push(Command::DeltaMoral {
                                jogador: Ref::Id(rating.player_id),
                                delta,
                            });
                        }
                    }
                }
                commands.push(Command::RegistrarNotasPartida {
                    partida: sumula.partida,
                    notas,
                });
            }
        }
        commands.extend(crate::records::comandos(world));
        commands
    }
}

fn pos_jogo(world: &World, a: &Atuacao, limite: u8, extra_pct: u16, commands: &mut Vec<Command>) {
    let Ok(player) = world.jogadores.get(a.jogador) else {
        return;
    };
    // depois do ultimo dia do calendario nao ha D+1
    let Ok(desde) = world.data.add_days(1) else {
        return;
    };
    let jogador = Ref::Id(a.jogador);
    let acumulados = player.estado.amarelos;
    // os dois amarelos da expulsao nao entram no acumulado
    let novos = if a.vermelho && a.amarelos >= 2 {
        0
    } else {
        a.amarelos
    };
    let total = acumulados.saturating_add(novos);
    // um limite menor que o acumulado so vale com cartao novo
    let completou = novos > 0 && total >= limite;
    let restam = if completou { total - limite } else { total };
    if restam != acumulados {
        commands.push(Command::DefinirAmarelos {
            jogador,
            amarelos: restam,
        });
    }
    let jogos = u8::from(a.vermelho) + u8::from(completou);
    if jogos > 0 {
        commands.push(Command::Suspender {
            jogador,
            jogos,
            desde,
        });
    }
    if a.lesao_dias > 0 {
        commands.push(Command::Lesionar {
            jogador,
            dias: a.lesao_dias,
            desde,
        });
    }
    // sem queda nao ha comando
    let queda = world.queda_condicao(a.minutos, player.atributos.fisicos.resistencia);
    let queda = (u32::from(queda) * (100 + u32::from(extra_pct)) / 100).min(255) as u8;
    if queda > 0 {
        commands.push(Command::DeltaCondicao {
            jogador,
            delta: -i64::from(queda),
        });
    }
}

/// Os sistemas do jogo. Quem sorteia vem de fora, já com a seed do save.
// um parâmetro por sistema com seed: agrupar só esconderia a lista
#[expect(clippy::too_many_arguments)]
pub fn default_systems<'a>(
    partidas: &'a MatchDay,
    abertura: &'a AberturaDeLigas,
    virada: &'a Virada,
    carreira: &'a Career,
    treinos: &'a crate::Treinos,
    mercado: &'a crate::MercadoDia,
    pos_jogo: &'a PostMatch,
    financas: &'a crate::gestao::financas::Financas,
    encerramento: &'a crate::EncerramentoDeCompeticoes,
) -> [&'a dyn System; 17] {
    [
        &UserCommands,
        abertura,
        partidas,
        pos_jogo,
        &RegistroDeLigas,
        &PostMatchRecovery,
        treinos,
        &DailyRecovery,
        mercado,
        financas,
        carreira,
        &ExpiracaoInbox,
        &Milestone(
            Stage::DayReport,
            EventPriority::Silencioso,
            GameEventKind::DiaEncerrado,
        ),
        &Milestone(
            Stage::MonthStart,
            EventPriority::Feed,
            GameEventKind::MesIniciado,
        ),
        &CoachRanking,
        encerramento,
        virada,
    ]
}

#[cfg(test)]
#[path = "cycle_post_match_tests.rs"]
mod post_match;

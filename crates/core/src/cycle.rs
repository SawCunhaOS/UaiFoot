//! O ciclo fixo do dia: etapas-barreira sobre [`World`].

use crate::{
    Command, CoreError, EventPriority, Fixture, GameEvent, GameEventKind, MatchId, MatchInput,
    OrderKey, Stage, System, SystemTag, UserCommand, World, apply, apply_stage_batch,
    escalar_automatico, par_map_sorted, partidas_do_dia, simular,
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
            Self::Virada => world
                .calendario
                .virada
                .is_some_and(|v| (v.mes, v.dia) == (world.data.month(), world.data.day())),
            _ => true,
        }
    }
}

/// Simula o dia `world.data` com `systems` e avanca a data. Devolve os eventos
/// do dia em ordem de aplicacao.
///
/// Em caso de erro o mundo fica pela metade; o `advance` do engine descarta.
pub fn run_day(world: &mut World, systems: &[&dyn System]) -> Result<Vec<GameEvent>, CoreError> {
    let date = world.data;
    let mut events = Vec::new();
    let mut seq = 0..=u32::MAX;
    for stage in Stage::ALL {
        if !stage.applies(world) {
            continue;
        }
        let batch = collect(world, stage, systems);
        let emitted = apply_stage_batch(world, batch)?;
        events.extend(
            emitted
                .into_iter()
                .zip(seq.by_ref())
                .map(|((priority, kind), seq)| GameEvent {
                    date,
                    minute: kind.minuto(),
                    seq,
                    priority,
                    kind,
                }),
        );
    }
    apply(world, Command::AdvanceDate)?;
    Ok(events)
}

/// A leitura da barreira: todos os sistemas da etapa veem o mesmo `&World` e os
/// comandos saem ordenados por [`OrderKey`].
fn collect(world: &World, stage: Stage, systems: &[&dyn System]) -> Vec<(OrderKey, Command)> {
    let of_stage: Vec<&dyn System> = systems
        .iter()
        .copied()
        .filter(|s| s.stage() == stage)
        .collect();
    let mut batch: Vec<(OrderKey, Command)> = par_map_sorted(&of_stage, |system| {
        let emitter = system.tag();
        // o indice e local ao sistema: nenhum contador compartilhado
        (0..=u32::MAX)
            .zip(system.run(world))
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
            .collect::<Vec<_>>()
    })
    .into_iter()
    .flatten()
    .collect();
    batch.sort_by_key(|(key, _)| *key);
    debug_assert!(
        batch.windows(2).all(|w| w[0].0 < w[1].0),
        "OrderKey duplicada na etapa {stage:?}"
    );
    batch
}

/// Consome a fila do usuario.
struct UserCommands;

impl System for UserCommands {
    fn stage(&self) -> Stage {
        Stage::ComandosDoUsuario
    }

    fn tag(&self) -> SystemTag {
        SystemTag::CicloDiario
    }

    fn run(&self, world: &World) -> Vec<Command> {
        let queue = &world.comandos_do_usuario;
        if queue.is_empty() {
            return Vec::new();
        }
        let received = queue.iter().map(|command| match command {
            UserCommand::Registrar { codigo } => Command::Emit {
                priority: EventPriority::Silencioso,
                kind: GameEventKind::ComandoRecebido { codigo: *codigo },
            },
            UserCommand::DefinirOpcao(opcao) => Command::DefinirOpcao(opcao.clone()),
        });
        let dequeue = Command::Dequeue {
            quantidade: queue.len(),
        };
        received.chain([dequeue]).collect()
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
        par_map_sorted(&partidas_do_dia(world), |&(id, fixture)| {
            jogar(world, self.seed, id, fixture)
        })
        .into_iter()
        .flatten()
        .collect()
    }
}

/// O resultado e os lances de uma partida do calendario.
// ponytail: sem XI apto a partida fica sem resultado e vira um evento, para o
// dia nao travar o save; o W.O. e da Story 2.4
fn jogar(world: &World, seed: u64, partida: MatchId, fixture: Fixture) -> Vec<Command> {
    let emitir = |kind| Command::Emit {
        priority: EventPriority::Silencioso,
        kind,
    };
    let simulada = escalar_automatico(world, fixture.mandante).and_then(|mandante| {
        let input = MatchInput {
            partida,
            data: fixture.data,
            tipo: fixture.tipo,
            mandante,
            visitante: escalar_automatico(world, fixture.visitante)?,
            caos: world.opcoes.caos,
        };
        simular(world, &input, seed)
    });
    match simulada {
        Ok((resultado, eventos)) => {
            let registro = Command::RegistrarResultado { partida, resultado };
            std::iter::once(registro)
                .chain(eventos.into_iter().map(emitir))
                .collect()
        }
        Err(_) => vec![emitir(GameEventKind::PartidaNaoRealizada { partida })],
    }
}

/// Os sistemas do jogo.
pub fn default_systems(partidas: &MatchDay) -> [&dyn System; 5] {
    [
        &UserCommands,
        partidas,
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
        &Milestone(
            Stage::Virada,
            EventPriority::Feed,
            GameEventKind::ViradaDeTemporada,
        ),
    ]
}

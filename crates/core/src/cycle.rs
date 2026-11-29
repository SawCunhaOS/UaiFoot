//! O ciclo fixo do dia: etapas-barreira sobre [`World`].

use crate::{
    Command, CoreError, EventPriority, GameEvent, GameEventKind, OrderKey, Stage, System,
    SystemTag, UserCommand, World, apply, apply_stage_batch, par_map_sorted,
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
                    minute: None,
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

/// Os sistemas do jogo.
pub fn default_systems() -> [&'static dyn System; 4] {
    [
        &UserCommands,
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

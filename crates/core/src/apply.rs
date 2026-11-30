//! O unico ponto que muta o [`World`] e aloca IDs.

use std::collections::BTreeMap;

use crate::{
    Command, CoreError, EntityId, EventPriority, GameEventKind, NewEntity, OpcaoAjustavel,
    OrderKey, PlayerId, Ref, StadiumId, Sumula, SystemTag, TmpRef, UserCommand, World,
};

const MORAL_MIN: i64 = 1;
const MORAL_MAX: i64 = 99;

/// ID alocado por um [`Command::Create`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AllocatedId {
    Player(PlayerId),
    Stadium(StadiumId),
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
        Command::Create { entity, .. } => return create(world, entity).map(Applied::Created),
        Command::DeltaMoral { jogador, delta } => {
            let player = world.jogadores.get_mut(existing(jogador)?)?;
            let moral = i64::from(player.estado.moral).saturating_add(delta);
            // o clamp garante que cabe em u8
            player.estado.moral = moral.clamp(MORAL_MIN, MORAL_MAX) as u8;
        }
        Command::DeltaCapacidade { estadio, delta } => {
            let stadium = world.estadios.get_mut(existing(estadio)?)?;
            let capacidade = i64::from(stadium.capacidade).saturating_add(delta);
            // o clamp garante que cabe em u32
            stadium.capacidade = capacidade.clamp(0, i64::from(u32::MAX)) as u32;
        }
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
                OpcaoAjustavel::AutosaveDias(dias) => opcoes.autosave_dias = dias,
                OpcaoAjustavel::Fixa(_) => return Err(CoreError::ImmutableOption),
            }
        }
        Command::Enqueue(comando) => {
            // recusar na entrada: um comando invalido na fila travaria o dia
            if let UserCommand::DefinirOpcao(opcao) = &comando {
                check_option(world, opcao)?;
            }
            world.comandos_do_usuario.push(comando);
        }
        Command::Dequeue { quantidade } => {
            let n = quantidade.min(world.comandos_do_usuario.len());
            world.comandos_do_usuario.drain(..n);
        }
        Command::Emit { priority, kind } => return Ok(Applied::Event { priority, kind }),
        Command::AdvanceDate => {
            world.data = world.data.add_days(1)?;
            world.dias_desde_autosave = world.dias_desde_autosave.saturating_add(1);
        }
        Command::ZerarDiasDesdeAutosave => world.dias_desde_autosave = 0,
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
        Command::Desgastar { jogador, queda } => {
            let estado = &mut world.jogadores.get_mut(existing(jogador)?)?.estado;
            estado.condicao = estado.condicao.saturating_sub(queda).clamp(1, 99);
        }
        Command::EncerrarPosJogo => world.pos_jogo.clear(),
    }
    Ok(Applied::Nothing)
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

/// Confere as opcoes de um mundo vindo de fora: a frequencia do autosave, o
/// nivel de caos, cada VAR gravado e cada `DefinirOpcao` ainda na fila.
pub fn check_options(world: &World) -> Result<(), CoreError> {
    check_option(
        world,
        &OpcaoAjustavel::AutosaveDias(world.opcoes.autosave_dias),
    )?;
    check_option(world, &OpcaoAjustavel::NivelCaos(world.opcoes.caos))?;
    for (&comp, &ativo) in &world.opcoes.var_por_competicao {
        check_option(world, &OpcaoAjustavel::VarCompeticao { comp, ativo })?;
    }
    for comando in &world.comandos_do_usuario {
        if let UserCommand::DefinirOpcao(opcao) = comando {
            check_option(world, opcao)?;
        }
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
            Applied::Event { priority, kind } => events.push((priority, kind)),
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
        other => other,
    })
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
    }
}

/// Proximo contador depois de `id`; estourar e erro, nunca reuso.
fn following<Id: EntityId>(id: Id) -> Result<u32, CoreError> {
    id.raw()
        .checked_add(1)
        .ok_or(CoreError::IdsEsgotados { kind: Id::KIND })
}

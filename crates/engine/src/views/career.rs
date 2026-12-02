//! Propostas ativas e contrato do tecnico do usuario.

use uaifoot_core::{
    BoardCommentCode, ClubGoal, ClubId, CoachId, Contract, Date, EventKind, InboxItemId,
    InboxStatus, ModoJogo, Money, OpcaoAjustavel, ResignResult, SimState, Termos, UserCommand,
    World, renovacao_aberta, resignation,
};

use crate::EngineError;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PropostaView {
    pub item: InboxItemId,
    pub clube: ClubId,
    pub divisao: u8,
    pub meta_posicao: u8,
    pub termos: Termos,
    /// `0` na oferta original; cada contraproposta soma um.
    pub rodada: u8,
    pub prazo: Date,
    /// A diretoria ainda aceita um pedido de ajuste.
    pub negociavel: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CarreiraView {
    /// Propostas pendentes, em ordem de ID.
    pub propostas: Vec<PropostaView>,
    /// O contrato do tecnico do usuario, firmado ou aguardando a posse.
    pub contrato: Option<Contract>,
    /// O que o tecnico pagaria ao pedir demissao hoje (zero com clausula de
    /// saida); `None` sem contrato de clube vigente.
    pub multa_saida: Option<Money>,
    /// O contrato de clube vigente veda acumular selecao.
    pub exclusividade_ativa: bool,
    pub pode_pedir_demissao: bool,
    pub pode_pedir_renovacao: bool,
}

/// Projecao pura do `World`; sem RNG nem mutacao.
pub fn carreira_view(world: &World) -> CarreiraView {
    let coach = world.tecnico_do_usuario();
    let propostas = world
        .inbox
        .iter()
        .filter(|(_, i)| i.estado == InboxStatus::Pendente)
        .filter_map(|(id, i)| {
            let p = i.proposta?;
            Some(PropostaView {
                item: id,
                clube: p.clube,
                divisao: p.divisao,
                meta_posicao: p.meta_posicao,
                termos: p.termos,
                rodada: p.rodada,
                prazo: i.prazo,
                negociavel: i
                    .opcoes
                    .iter()
                    .any(|o| o.id == uaifoot_core::OPCAO_NEGOCIAR),
            })
        })
        .collect();
    let contrato = world
        .contratos
        .iter()
        .filter(|(_, c)| Some(c.coach_id) == coach && c.end_date > world.data)
        .map(|(_, c)| *c)
        // o vigente; sem ele, o que comeca mais cedo
        .min_by_key(|c| (!c.ativo(world.data), c.start_date));
    let multa_saida = coach.and_then(|c| match resignation(world, c, false) {
        Ok(ResignResult::NeedsConfirmation { penalty, .. }) => Some(penalty),
        _ => None,
    });
    let vigente = contrato.filter(|c| {
        c.ativo(world.data) && matches!(c.employer, uaifoot_core::EmployerKind::Clube(_))
    });
    CarreiraView {
        propostas,
        contrato,
        multa_saida,
        exclusividade_ativa: vigente.is_some_and(|c| c.exclusive_to_club),
        pode_pedir_demissao: multa_saida.is_some(),
        pode_pedir_renovacao: multa_saida.is_some()
            && coach.is_some_and(|c| !renovacao_aberta(world, c)),
    }
}

/// `ViewRequest::RelatorioTemporada`: o ultimo relatorio de fim de temporada,
/// pronto para a UI (a nota sai em inteiro e decimo, sem ponto flutuante).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SeasonReportView {
    pub season_year: u16,
    pub club_id: ClubId,
    pub grade_tenths: u8,
    /// `grade_tenths / 10`.
    pub grade_whole: u8,
    /// `grade_tenths % 10`.
    pub grade_decimal: u8,
    pub goal_achieved: bool,
    pub comments: Vec<BoardCommentCode>,
    pub next_season_goal: ClubGoal,
    pub renewal_willingness: bool,
}

/// `None` antes da primeira `Virada` do tecnico; `coach` inexistente e erro.
pub fn relatorio_temporada_view(
    world: &World,
    coach: CoachId,
) -> Result<Option<SeasonReportView>, EngineError> {
    world.tecnicos.get(coach)?;
    Ok(world
        .relatorios_temporada
        .get(&coach)
        .map(|r| SeasonReportView {
            season_year: r.season_year,
            club_id: r.club_id,
            grade_tenths: r.grade_tenths,
            grade_whole: r.grade_tenths / 10,
            grade_decimal: r.grade_tenths % 10,
            goal_achieved: r.goal_achieved,
            comments: r.comments.clone(),
            next_season_goal: r.next_season_goal,
            renewal_willingness: r.renewal_willingness,
        }))
}

/// Opcao de VAR por competicao na projecao de configuracoes do save.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VarCompetitionOptionView {
    pub competition_id: u32,
    pub name: String,
    pub enabled: bool,
    pub var_available: bool,
}

/// Opcoes fixas do save atual (somente leitura apos `new_game`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FixedSaveOptionsView {
    pub pack_id: String,
    pub seed: u64,
    pub modo: ModoJogo,
    pub selecao_alvo: Option<String>,
}

/// Opcoes ajustaveis do save atual (alteradas apenas por `UserCommand::DefinirOpcao`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SaveOptionsView {
    pub var_por_competicao: Vec<VarCompetitionOptionView>,
    pub caos: u8,
    pub interrupcoes: Vec<EventKind>,
    pub autosave_dias: u16,
}

/// Projecao pura das opcoes fixas e ajustaveis do save atual.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SettingsView {
    pub has_session: bool,
    pub fixed: Option<FixedSaveOptionsView>,
    pub adjustable: Option<SaveOptionsView>,
}

/// Projecao pura de `SettingsView` a partir do `SimState` (sem mutacao nem RNG).
/// Considera comandos `UserCommand::DefinirOpcao` ainda na fila para refletir
/// imediatamente a escolha do jogador antes do proximo avanco de dia.
pub fn settings_view(state: Option<&SimState>) -> SettingsView {
    let Some(sim) = state else {
        return SettingsView {
            has_session: false,
            fixed: None,
            adjustable: None,
        };
    };

    let world = &sim.world;
    let selecao_alvo = sim.opcoes_fixas.selecao_alvo.map(|nation_id| {
        world
            .selecoes
            .get(nation_id)
            .ok()
            .and_then(|nation| world.nomes.get(nation.nome).ok())
            .map_or_else(|| format!("#{}", nation_id.0), str::to_owned)
    });

    let fixed = FixedSaveOptionsView {
        pack_id: sim.opcoes_fixas.pack_id.clone(),
        seed: sim.opcoes_fixas.seed,
        modo: sim.opcoes_fixas.modo,
        selecao_alvo,
    };

    let mut effective = world.opcoes.clone();
    for cmd in &world.comandos_do_usuario {
        if let UserCommand::DefinirOpcao(opcao) = cmd {
            match opcao {
                OpcaoAjustavel::VarCompeticao { comp, ativo } => {
                    effective.var_por_competicao.insert(*comp, *ativo);
                }
                OpcaoAjustavel::NivelCaos(caos) => {
                    effective.caos = *caos;
                }
                OpcaoAjustavel::Interrupcoes(lista) => {
                    effective.interrupcoes = lista.iter().copied().collect();
                }
                OpcaoAjustavel::Prioridade { tipo, prioridade } => {
                    effective.prioridades.insert(*tipo, *prioridade);
                }
                OpcaoAjustavel::AutosaveDias(dias) => {
                    effective.autosave_dias = *dias;
                }
                OpcaoAjustavel::Fixa(_) => {}
            }
        }
    }

    let var_por_competicao = world
        .competicoes
        .iter()
        .map(|(comp_id, comp)| {
            let var_available = comp.def.var_disponivel;
            let enabled = var_available
                && effective
                    .var_por_competicao
                    .get(&comp_id)
                    .copied()
                    .unwrap_or(true);
            VarCompetitionOptionView {
                competition_id: comp_id.0,
                name: comp.def.nome.clone(),
                enabled,
                var_available,
            }
        })
        .collect();

    let adjustable = SaveOptionsView {
        var_por_competicao,
        caos: effective.caos,
        interrupcoes: effective.interrupcoes.into_iter().collect(),
        autosave_dias: effective.autosave_dias,
    };

    SettingsView {
        has_session: true,
        fixed: Some(fixed),
        adjustable: Some(adjustable),
    }
}

#[cfg(test)]
mod tests {
    use uaifoot_core::{
        BoardPressureState, Coach, Command, ContractId, Controle, InboxItem, InboxKind,
        InboxOption, InboxOptionId, NewEntity, Proposta, TmpRef, apply,
    };

    use super::*;
    use crate::tests::sample_game;

    fn contrato(id: u32, coach: CoachId, clube: u32, inicio: Date, fim: Date) -> Contract {
        Contract {
            id: ContractId(id),
            coach_id: coach,
            employer: uaifoot_core::EmployerKind::Clube(ClubId(clube)),
            start_date: inicio,
            end_date: fim,
            salary: Money(4_000),
            club_buyout: Money(2_000),
            coach_buyout: Money(1_000),
            goal_bonus: Money(0),
            transfer_budget: Money(0),
            autonomy: 50,
            exclusive_to_club: false,
            board_confidence: 60,
            fan_confidence: 60,
            pressure: BoardPressureState::Normal,
            severance_due: Money(0),
            exit_clause: false,
            buyout_charged: Money(0),
        }
    }

    #[test]
    fn view_usa_o_contrato_vigente_depois_da_troca() -> Result<(), Box<dyn std::error::Error>> {
        let mut w = sample_game()?.sim_state().world.clone();
        let mut coach: Coach = w
            .tecnicos
            .iter()
            .next()
            .map(|(_, c)| c.clone())
            .ok_or("sem tecnico")?;
        coach.controle = Controle::Usuario;
        let id = CoachId(w.ids.coach);
        w.tecnicos.insert(id, coach)?;
        w.ids.coach += 1;
        let hoje = w.data;
        // o velho acabou e era exclusivo; o novo vale hoje
        let mut velho = contrato(0, id, 0, hoje.add_days(-400)?, hoje);
        velho.exclusive_to_club = true;
        w.contratos.insert(ContractId(0), velho)?;
        w.contratos
            .insert(ContractId(1), contrato(1, id, 1, hoje, hoje.add_days(730)?))?;
        w.ids.contract = 2;

        let v = carreira_view(&w);
        assert_eq!(v.contrato.map(|c| c.id), Some(ContractId(1)));
        assert_eq!(v.multa_saida, Some(Money(1_000)));
        assert!(!v.exclusividade_ativa);
        assert!(v.pode_pedir_demissao && v.pode_pedir_renovacao);

        // proposta de renovacao aberta: o botao de renovar fecha
        let proposta = Proposta {
            clube: ClubId(1),
            divisao: 4,
            meta_posicao: 4,
            termos: uaifoot_core::termos_de(
                &uaifoot_core::rules::OfertasRules::default(),
                4,
                Money(4_000),
                2,
                Money(0),
            ),
            rodada: 0,
            pedido: None,
            processada: false,
            multa_troca: None,
        };
        let item = InboxItem {
            id: InboxItemId(0),
            tipo: InboxKind::Proposta,
            criado_em: hoje,
            prazo: hoje.add_days(7)?,
            urgente: false,
            estado: InboxStatus::Pendente,
            opcoes: vec![InboxOption {
                id: InboxOptionId(2),
                padrao: true,
            }],
            proposta: Some(proposta),
        };
        apply(
            &mut w,
            Command::Create {
                tmp: TmpRef(0),
                entity: NewEntity::Inbox(item),
            },
        )?;
        let v = carreira_view(&w);
        assert!(v.pode_pedir_demissao && !v.pode_pedir_renovacao);
        Ok(())
    }
}

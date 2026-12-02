//! Propostas ativas e contrato do tecnico do usuario.

use serde::{Deserialize, Serialize};
use specta::Type;
use uaifoot_core::{
    BoardCommentCode, ClubGoal, ClubId, CoachId, Contract, CoreError, Date, EmployerKind,
    EventKind, InboxItemId, InboxStatus, ModoJogo, Money, OpcaoAjustavel, ResignResult, SimState,
    Termos, UserCommand, World, divisao_do_clube, renovacao_aberta, resignation,
};

use crate::EngineError;
use crate::dto::{ModoJogoDto, MoneyCents, format_date};
use crate::views::home::{HomeClubDto, club_dto};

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

/// Uma proposta de clube pronta para a comparacao lado a lado.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ClubOfferDto {
    pub item_id: u32,
    pub club: HomeClubDto,
    /// `1` = elite.
    pub division: u8,
    /// Colocacao final que a diretoria espera.
    pub goal_position: u8,
    /// Salario anual.
    pub salary: MoneyCents,
    pub duration_years: u8,
    pub club_buyout: MoneyCents,
    pub coach_buyout: MoneyCents,
    pub goal_bonus: MoneyCents,
    pub transfer_budget: MoneyCents,
    /// O contrato veda a selecao.
    pub exclusive: bool,
    /// `0` na oferta original; cada contraproposta soma um.
    pub round: u8,
    /// `AAAA-MM-DD`.
    pub deadline: String,
    pub negotiable: bool,
}

/// Um clube do catalogo do modo livre.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FreeModeClubDto {
    pub club: HomeClubDto,
    pub division: u8,
    /// UF do clube, quando o pack informa.
    pub state: Option<String>,
}

/// View da tela Propostas: comparacao (carreira) ou catalogo (modo livre).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OffersView {
    /// `None` sem sessao.
    pub mode: Option<ModoJogoDto>,
    pub current_date: Option<String>,
    /// O tecnico ja tem contrato de clube (vigente ou aguardando a posse).
    pub has_club: bool,
    /// Propostas pendentes, sem as que ja tem resposta na fila.
    pub offers: Vec<ClubOfferDto>,
    /// Carreira sem clube e sem proposta: espera a proxima leva.
    pub awaiting_next_batch: bool,
    /// Carreira: ha resposta aceita ou negociada na fila, so falta o dia rodar.
    pub pending_response: bool,
    /// Modo livre no dia 0 e sem contrato; vazio fora disso.
    pub free_clubs: Vec<FreeModeClubDto>,
    /// Divisoes presentes em `free_clubs`, crescentes.
    pub divisions: Vec<u8>,
    /// UFs presentes em `free_clubs`, em ordem alfabetica.
    pub states: Vec<String>,
}

/// Projecao pura da tela Propostas; sem RNG nem mutacao.
pub fn offers_view(state: Option<&SimState>) -> Result<OffersView, CoreError> {
    let Some(sim) = state else {
        return Ok(OffersView {
            mode: None,
            current_date: None,
            has_club: false,
            offers: Vec::new(),
            awaiting_next_batch: false,
            pending_response: false,
            free_clubs: Vec::new(),
            divisions: Vec::new(),
            states: Vec::new(),
        });
    };
    let world = &sim.world;
    let coach = world.tecnico_do_usuario();
    let has_club = world.contratos.iter().any(|(_, c)| {
        Some(c.coach_id) == coach
            && c.end_date > world.data
            && matches!(c.employer, EmployerKind::Clube(_))
    });
    // respostas ainda na fila: a proposta ja saiu da mesa, so falta o dia rodar
    let respondidas: Vec<InboxItemId> = world
        .comandos_do_usuario
        .iter()
        .filter_map(|c| match c {
            UserCommand::Responder { id, .. } => Some(*id),
            _ => None,
        })
        .collect();
    let pending_response = world.comandos_do_usuario.iter().any(|c| {
        matches!(c, UserCommand::Responder { opcao, .. } if *opcao != uaifoot_core::OPCAO_RECUSAR)
    });
    let cents = |m: Money| MoneyCents(m.0);
    let offers: Vec<ClubOfferDto> = carreira_view(world)
        .propostas
        .into_iter()
        .filter(|p| !respondidas.contains(&p.item))
        .map(|p| ClubOfferDto {
            item_id: p.item.0,
            club: club_dto(sim, p.clube),
            division: p.divisao,
            goal_position: p.meta_posicao,
            salary: cents(p.termos.salario),
            duration_years: p.termos.duracao_anos,
            club_buyout: cents(p.termos.multa_clube),
            coach_buyout: cents(p.termos.multa_tecnico),
            goal_bonus: cents(p.termos.bonus_meta),
            transfer_budget: cents(p.termos.orcamento),
            exclusive: p.termos.exclusividade,
            round: p.rodada,
            deadline: format_date(p.prazo),
            negotiable: p.negociavel,
        })
        .collect();
    let livre = world.modo == ModoJogo::Livre;
    let sem_contrato = coach.is_some_and(|c| world.contratos.iter().all(|(_, k)| k.coach_id != c));
    let escolha_aberta = livre
        && sem_contrato
        && world.data == world.data_inicial
        && !world
            .comandos_do_usuario
            .iter()
            .any(|c| matches!(c, UserCommand::EscolherClube { .. }));
    let mut free_clubs = Vec::new();
    if escolha_aberta {
        let regras = world.regras_carreira()?;
        for (id, c) in world.clubes.iter().filter(|(_, c)| c.selecao.is_none()) {
            free_clubs.push(FreeModeClubDto {
                club: club_dto(sim, id),
                division: divisao_do_clube(world, c, &regras.ofertas),
                state: c.estado.clone(),
            });
        }
    }
    let mut divisions: Vec<u8> = free_clubs.iter().map(|f| f.division).collect();
    divisions.sort_unstable();
    divisions.dedup();
    let mut states: Vec<String> = free_clubs.iter().filter_map(|f| f.state.clone()).collect();
    states.sort();
    states.dedup();
    Ok(OffersView {
        mode: Some(if livre {
            ModoJogoDto::Livre
        } else {
            ModoJogoDto::Carreira
        }),
        current_date: Some(format_date(world.data)),
        has_club,
        awaiting_next_batch: !livre
            && coach.is_some()
            && !has_club
            && offers.is_empty()
            && !pending_response,
        pending_response,
        offers,
        free_clubs,
        divisions,
        states,
    })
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

    fn jogo(
        modo: crate::dto::ModoJogoDto,
    ) -> Result<crate::GameSession, Box<dyn std::error::Error>> {
        use crate::dto::{ModoJogoDto, NewGameRequest};
        use crate::novo_jogo::{AtributosTecnicoDto, CoachDraftDto, new_game_from_request};
        let (pack, _) = crate::build_pack(&crate::tests::sample_files()?)?;
        let coach = (modo == ModoJogoDto::Carreira).then(|| CoachDraftDto {
            nome: "Tite Junior".to_owned(),
            atributos: AtributosTecnicoDto {
                tatica: 5,
                leitura_de_jogo: 5,
                motivacao: 5,
                gestao_de_elenco: 5,
                desenvolvimento: 5,
                negociacao: 5,
            },
        });
        Ok(new_game_from_request(
            &pack,
            &NewGameRequest {
                pack_id: "mini".to_owned(),
                seed: 7,
                modo,
                coach,
                options: None,
            },
        )?)
    }

    #[test]
    fn carreira_espera_a_leva_mostra_as_ofertas_e_esconde_as_recusadas()
    -> Result<(), Box<dyn std::error::Error>> {
        use crate::dto::{ModoJogoDto, UserCommandDto, apply_user_command_dto};
        let mut s = jogo(ModoJogoDto::Carreira)?;
        let v = offers_view(Some(s.sim_state()))?;
        assert!(v.awaiting_next_batch && v.offers.is_empty() && v.free_clubs.is_empty());
        s.advance()?;
        let v = offers_view(Some(s.sim_state()))?;
        assert!((3..=5).contains(&v.offers.len()), "{}", v.offers.len());
        assert!(!v.awaiting_next_batch && !v.has_club);
        assert!(v.offers.iter().all(|o| o.negotiable && o.salary.0 > 0));
        for o in &v.offers {
            apply_user_command_dto(
                &mut s,
                UserCommandDto::RecusarProposta { item_id: o.item_id },
            )?;
        }
        let v = offers_view(Some(s.sim_state()))?;
        assert!(v.offers.is_empty() && v.awaiting_next_batch);
        Ok(())
    }

    #[test]
    fn aceitar_leva_a_um_clube_apos_avancar() -> Result<(), Box<dyn std::error::Error>> {
        use crate::dto::{ModoJogoDto, UserCommandDto, apply_user_command_dto};
        let mut s = jogo(ModoJogoDto::Carreira)?;
        s.advance()?;
        let item_id = offers_view(Some(s.sim_state()))?
            .offers
            .first()
            .ok_or("sem oferta")?
            .item_id;
        apply_user_command_dto(&mut s, UserCommandDto::AceitarProposta { item_id })?;
        s.advance()?;
        assert!(offers_view(Some(s.sim_state()))?.has_club);
        Ok(())
    }

    #[test]
    fn livre_lista_clubes_no_dia_zero_e_escolher_firma_contrato()
    -> Result<(), Box<dyn std::error::Error>> {
        use crate::dto::{ModoJogoDto, UserCommandDto, apply_user_command_dto};
        let mut s = jogo(ModoJogoDto::Livre)?;
        let v = offers_view(Some(s.sim_state()))?;
        assert_eq!(v.mode, Some(ModoJogoDto::Livre));
        assert!(!v.free_clubs.is_empty() && !v.awaiting_next_batch && !v.divisions.is_empty());
        let club_id = v.free_clubs[0].club.id;
        apply_user_command_dto(&mut s, UserCommandDto::EscolherClube { club_id })?;
        assert!(offers_view(Some(s.sim_state()))?.free_clubs.is_empty());
        s.advance()?;
        assert!(offers_view(Some(s.sim_state()))?.has_club);
        assert_eq!(
            crate::views::home::home_view(Some(s.sim_state()))
                .club
                .map(|c| c.id),
            Some(club_id)
        );
        Ok(())
    }

    #[test]
    fn negociar_enfileira_o_pedido_esconde_a_oferta_e_responde_no_dia()
    -> Result<(), Box<dyn std::error::Error>> {
        use crate::dto::{ModoJogoDto, UserCommandDto, apply_user_command_dto};
        use uaifoot_core::{Money, Negociacao, OPCAO_NEGOCIAR};
        let mut s = jogo(ModoJogoDto::Carreira)?;
        s.advance()?;
        let o = offers_view(Some(s.sim_state()))?
            .offers
            .into_iter()
            .next()
            .ok_or("sem oferta")?;
        let (salario, orcamento) = (o.salary.0 + o.salary.0 / 20, o.transfer_budget.0);
        apply_user_command_dto(
            &mut s,
            UserCommandDto::NegociarProposta {
                item_id: o.item_id,
                salario: MoneyCents(salario),
                duracao_anos: o.duration_years,
                orcamento: MoneyCents(orcamento),
            },
        )?;
        let fila = &s.sim_state().world.comandos_do_usuario;
        assert!(fila.iter().any(|c| matches!(c,
        UserCommand::Responder { id, opcao, negociacao: Some(n) }
            if id.0 == o.item_id && *opcao == OPCAO_NEGOCIAR
                && *n == Negociacao {
                    salario: Money(salario),
                    duracao_anos: o.duration_years,
                    orcamento: Money(orcamento),
                })));
        let v = offers_view(Some(s.sim_state()))?;
        assert!(v.pending_response && !v.awaiting_next_batch);
        assert!(v.offers.iter().all(|x| x.item_id != o.item_id));
        s.advance()?;
        let v = offers_view(Some(s.sim_state()))?;
        assert!(v.offers.iter().all(|x| x.item_id != o.item_id));
        assert!(v.offers.iter().any(|x| x.round >= 1), "sem contraproposta");
        Ok(())
    }

    #[test]
    fn negociar_recusa_valores_invalidos() -> Result<(), Box<dyn std::error::Error>> {
        use crate::dto::{ModoJogoDto, UserCommandDto, apply_user_command_dto};
        let mut s = jogo(ModoJogoDto::Carreira)?;
        s.advance()?;
        let item_id = offers_view(Some(s.sim_state()))?.offers[0].item_id;
        for (salario, duracao_anos, orcamento) in
            [(0, 2, 10), (-1, 2, 10), (10, 0, 10), (10, 2, -1)]
        {
            let r = apply_user_command_dto(
                &mut s,
                UserCommandDto::NegociarProposta {
                    item_id,
                    salario: MoneyCents(salario),
                    duracao_anos,
                    orcamento: MoneyCents(orcamento),
                },
            );
            assert!(r.is_err());
        }
        assert!(s.sim_state().world.comandos_do_usuario.is_empty());
        Ok(())
    }

    #[test]
    fn comandos_de_proposta_com_alvo_errado_sao_recusados() -> Result<(), Box<dyn std::error::Error>>
    {
        use crate::dto::{ModoJogoDto, UserCommandDto, apply_user_command_dto};
        let mut s = jogo(ModoJogoDto::Carreira)?;
        s.advance()?;
        let v = offers_view(Some(s.sim_state()))?;
        // um id que nao e proposta de clube (nao existe) e escolher clube em carreira
        assert!(
            apply_user_command_dto(&mut s, UserCommandDto::AceitarProposta { item_id: 9_999 })
                .is_err()
        );
        assert!(
            apply_user_command_dto(&mut s, UserCommandDto::RecusarProposta { item_id: 9_999 })
                .is_err()
        );
        let club_id = v.offers[0].club.id;
        assert!(apply_user_command_dto(&mut s, UserCommandDto::EscolherClube { club_id }).is_err());
        assert!(s.sim_state().world.comandos_do_usuario.is_empty());
        Ok(())
    }

    #[test]
    fn regras_ausentes_propagam_erro_na_escolha_do_modo_livre()
    -> Result<(), Box<dyn std::error::Error>> {
        let s = jogo(crate::dto::ModoJogoDto::Livre)?;
        let mut st = s.sim_state().clone();
        st.world.regras.clear();
        assert!(offers_view(Some(&st)).is_err());
        Ok(())
    }
}

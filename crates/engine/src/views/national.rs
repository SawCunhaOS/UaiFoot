//! `ViewRequest::ProgressoSelecao`: leitura pura do caminho ate a selecao-alvo.

use uaifoot_core::{EmployerKind, World};

use crate::EngineError;
use crate::dto::{
    DateDto, NationRefDto, OcupacaoCargoDto, ProgressoSelecaoDto, SelecaoObservadoraDto,
};

/// Reputacao do tecnico do usuario x exigida pela selecao-alvo, o cargo e as
/// selecoes que o observam. Sem tecnico humano ou sem alvo: `InvalidState`.
pub fn progresso_selecao_view(world: &World) -> Result<ProgressoSelecaoDto, EngineError> {
    let invalido = |m: &str| EngineError::InvalidState(m.to_owned());
    let usuario = world
        .tecnico_do_usuario()
        .ok_or_else(|| invalido("sem tecnico do usuario"))?;
    let coach = world.tecnicos.get(usuario)?;
    let alvo = coach
        .objetivo_selecao
        .ok_or_else(|| invalido("tecnico sem selecao-alvo"))?;
    let regras = &world.regras_carreira()?.selecao;
    let pontos = |pais_da_selecao| {
        coach
            .reputacao
            .saturating_add(regras.nation_affinity_bonus(coach.pais == pais_da_selecao))
    };

    let nacao = world.selecoes.get(alvo)?;
    let exigida = regras.required_reputation(nacao.forca);
    let atual = pontos(alvo);

    let ocupante = if nacao.vaga.is_some() {
        None
    } else {
        world
            .clubes
            .iter()
            .find(|(_, c)| c.selecao == Some(alvo))
            .map(|(_, c)| c.tecnico)
    };
    let ocupado_ate = ocupante.and_then(|t| {
        world
            .contratos
            .iter()
            .filter(|(_, c)| {
                c.coach_id == t && c.employer == EmployerKind::Selecao(alvo) && c.ativo(world.data)
            })
            .map(|(_, c)| c.end_date)
            .max()
            .map(DateDto::from)
    });

    let mut observadoras: Vec<_> = world
        .selecoes
        .iter()
        .filter_map(|(id, n)| {
            let exigida = regras.required_reputation(n.forca);
            (pontos(id) >= exigida).then_some(SelecaoObservadoraDto {
                nacao: NationRefDto { id: id.0 },
                reputacao_exigida: exigida,
            })
        })
        .collect();
    observadoras.sort_by_key(|o| (o.reputacao_exigida, o.nacao.id));

    Ok(ProgressoSelecaoDto {
        alvo: NationRefDto { id: alvo.0 },
        reputacao_atual: atual,
        reputacao_exigida: exigida,
        faltante: exigida.saturating_sub(atual),
        cargo_ocupado: ocupante.is_some(),
        ocupante: ocupante.map(|t| OcupacaoCargoDto {
            tecnico: t.0,
            usuario: t == usuario,
        }),
        ocupado_ate,
        observadoras,
    })
}

#[cfg(test)]
mod tests {
    use uaifoot_core::{
        BoardPressureState, ClubId, Coach, CoachId, Contract, ContractId, Controle, Money, NameId,
        NationId, NationalVacancy, VacancyReason,
    };

    use super::*;
    use crate::tests::sample_game;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    /// Selecoes de forca 80 (exige 5_800; a do usuario) e 10 (exige 1_600) e o
    /// tecnico do usuario, brasileiro, mirando a primeira. O clube 0 comanda a
    /// selecao 0 com contrato ate daqui a um ano.
    fn mundo(reputacao: u16) -> Result<World, Box<dyn std::error::Error>> {
        let mut w = sample_game()?.sim_state().world.clone();
        let base = w.selecoes.get(NationId(0))?.clone();
        w.selecoes.get_mut(NationId(0))?.forca = 80;
        let mut pequena = base;
        pequena.forca = 10;
        w.selecoes.insert(NationId(1), pequena)?;
        let id = CoachId(w.ids.coach);
        w.tecnicos.insert(
            id,
            Coach {
                origem: None,
                nome: NameId(0),
                pais: NationId(7),
                tatica: 5,
                controle: Controle::Usuario,
                ficha: None,
                reputacao,
                objetivo_selecao: Some(NationId(0)),
                fidelidade: 10_000,
                salario_mercado: Default::default(),
                ranking: Default::default(),
            },
        )?;
        w.ids.coach += 1;
        let clube = w.clubes.get_mut(ClubId(0))?;
        clube.selecao = Some(NationId(0));
        let ocupante = clube.tecnico;
        w.contratos.insert(
            ContractId(0),
            Contract {
                id: ContractId(0),
                coach_id: ocupante,
                employer: uaifoot_core::EmployerKind::Selecao(NationId(0)),
                start_date: w.data,
                end_date: w.data.add_days(365)?,
                salary: Money(1),
                club_buyout: Money(0),
                coach_buyout: Money(0),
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
            },
        )?;
        w.ids.contract = 1;
        Ok(w)
    }

    #[test]
    fn sem_tecnico_do_usuario_e_erro_tipado() -> TestResult {
        let w = sample_game()?.sim_state().world.clone();
        assert!(matches!(
            progresso_selecao_view(&w),
            Err(EngineError::InvalidState(_))
        ));
        Ok(())
    }

    #[test]
    fn reputacao_baixa_nao_tem_observadoras_e_falta_para_o_piso() -> TestResult {
        let v = progresso_selecao_view(&mundo(500)?)?;
        assert_eq!(v.alvo, NationRefDto { id: 0 });
        assert_eq!((v.reputacao_atual, v.reputacao_exigida), (500, 5_800));
        assert_eq!(v.faltante, 5_300);
        assert!(v.observadoras.is_empty());
        // ocupado por um tecnico da IA ate o fim do contrato
        assert!(v.cargo_ocupado);
        assert!(matches!(v.ocupante, Some(o) if !o.usuario));
        assert!(v.ocupado_ate.is_some());
        Ok(())
    }

    #[test]
    fn observadoras_ordenadas_e_cargo_vago() -> TestResult {
        let mut w = mundo(2_000)?;
        let v = progresso_selecao_view(&w)?;
        // so a de forca 10 (1_600) observa; a 0 exige 5_800
        assert_eq!(
            v.observadoras,
            vec![SelecaoObservadoraDto {
                nacao: NationRefDto { id: 1 },
                reputacao_exigida: 1_600
            }]
        );
        assert_eq!(v, progresso_selecao_view(&w)?, "leitura pura");
        w.selecoes.get_mut(NationId(0))?.vaga = Some(NationalVacancy {
            desde: w.data,
            motivo: VacancyReason::FimDeCiclo,
        });
        let vago = progresso_selecao_view(&w)?;
        assert!(!vago.cargo_ocupado && vago.ocupante.is_none() && vago.ocupado_ate.is_none());
        assert_eq!(vago.observadoras, v.observadoras);
        // com 5_800 as duas observam, em ordem de exigencia
        let v = progresso_selecao_view(&mundo(5_800)?)?;
        let ids: Vec<_> = v.observadoras.iter().map(|o| o.nacao.id).collect();
        assert_eq!(ids, [1, 0]);
        assert_eq!(v.faltante, 0);
        Ok(())
    }

    #[test]
    fn bonus_de_nacionalidade_e_usuario_no_cargo() -> TestResult {
        let mut w = mundo(500)?;
        let usuario = w.tecnico_do_usuario().ok_or("sem usuario")?;
        let bonus = w.regras_carreira()?.selecao.nation_affinity_bonus(true);
        assert!(bonus > 0);
        // tecnico da mesma nacao do alvo: o bonus entra em atual e faltante
        w.tecnicos.get_mut(usuario)?.pais = NationId(0);
        let v = progresso_selecao_view(&w)?;
        assert_eq!(v.reputacao_atual, 500 + bonus);
        assert_eq!(v.faltante, 5_800 - 500 - bonus);
        // o usuario assume o cargo: contrato e clube da selecao passam a ele
        let fim = w.data.add_days(365)?;
        w.clubes.get_mut(ClubId(0))?.tecnico = usuario;
        w.contratos.get_mut(ContractId(0))?.coach_id = usuario;
        let v = progresso_selecao_view(&w)?;
        assert!(matches!(v.ocupante, Some(o) if o.usuario));
        assert_eq!(v.ocupado_ate, Some(DateDto::from(fim)));
        Ok(())
    }
}

/// FR-59: uma selecao no ranking mundial.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RankingSelecaoView {
    pub posicao: u32,
    /// O clube da selecao (abre a ficha).
    pub clube: uaifoot_core::ClubId,
    pub nome: String,
    /// `0..=1000`.
    pub pontos: u32,
    /// Jogos que entraram na conta.
    pub jogos: u32,
}

/// FR-59: o ranking mundial de selecoes, do melhor ao pior.
pub fn ranking_selecoes_view(world: &World) -> Vec<RankingSelecaoView> {
    (1..)
        .zip(uaifoot_core::ranking_selecoes(world))
        .map(|(posicao, r)| RankingSelecaoView {
            posicao,
            clube: r.selecao,
            nome: super::competitions::nome_clube(world, r.selecao),
            pontos: r.pontos,
            jogos: r.jogos,
        })
        .collect()
}

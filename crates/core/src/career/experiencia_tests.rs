use uaifoot_rules::{FormationId, PlayStyle};

use super::*;
use crate::entities::{AtributosTecnico, Coach, Ficha, Licenca, Pretensoes};
use crate::match_sim::tests::world;
use crate::{
    BoardPressureState, Contract, ContractId, Controle, CoreError, MatchId, MatchResult, Money,
    NameId, NationId, apply,
};

type TestResult = Result<(), CoreError>;

pub(crate) const USUARIO: CoachId = CoachId(100);
pub(crate) const IA: CoachId = CoachId(0);

pub(crate) fn tecnico(ficha: bool) -> Coach {
    Coach {
        origem: None,
        nome: NameId(0),
        pais: NationId(0),
        tatica: 5,
        controle: if ficha {
            Controle::Usuario
        } else {
            Controle::Ia
        },
        ficha: ficha.then(|| Ficha {
            nome: "Tite".to_owned(),
            idade: 45,
            nacionalidade: NationId(0),
            estado_natal: "RS".to_owned(),
            passado: None,
            licenca: Licenca::B,
            estilo: PlayStyle::ToqueCurto,
            formacao_preferida: FormationId("4-3-3".to_owned()),
            pretensoes: Pretensoes {
                salario: Money(36_000_000),
                divisao_minima: 5,
            },
            apresentacao: String::new(),
            selecao_alvo: None,
            atributos: AtributosTecnico {
                tatica: 5,
                leitura_de_jogo: 4,
                motivacao: 5,
                gestao_de_elenco: 5,
                desenvolvimento: 20,
                negociacao: 5,
                lideranca: 5,
            },
        }),
        reputacao: 3_000,
        objetivo_selecao: None,
        fidelidade: 10_000,
        salario_mercado: Money(0),
        ranking: Default::default(),
    }
}

pub(crate) fn contrato(w: &mut World, coach: CoachId, employer: EmployerKind) -> TestResult {
    let id = ContractId(w.ids.contract);
    let start_date = w.data.add_days(-10)?;
    let end_date = w.data.add_days(365)?;
    w.contratos.insert(
        id,
        Contract {
            id,
            coach_id: coach,
            employer,
            start_date,
            end_date,
            salary: Money(1_200),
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
    w.ids.contract += 1;
    Ok(())
}

/// Usuario no clube 0 e a IA no 2; o clube 0 venceu, o 2 empatou.
pub(crate) fn mundo() -> Result<World, CoreError> {
    let mut w = world()?;
    w.tecnicos.insert(IA, tecnico(false))?;
    w.tecnicos.insert(USUARIO, tecnico(true))?;
    w.ids.coach = 101;
    w.clubes.get_mut(ClubId(0))?.tecnico = USUARIO;
    contrato(&mut w, USUARIO, EmployerKind::Clube(ClubId(0)))?;
    contrato(&mut w, IA, EmployerKind::Clube(ClubId(2)))?;
    for (m, gm, gv) in [(0, 2, 0), (1, 1, 1)] {
        w.partidas.get_mut(MatchId(m))?.resultado = Some(MatchResult {
            gols_mandante: gm,
            gols_visitante: gv,
            acrescimos: [0, 0],
            penaltis: None,
            vencedor_desempate: None,
        });
    }
    for r in w.regras.values_mut() {
        r.carreira.evolucao.jogos_por_ponto = 1;
    }
    Ok(w)
}

#[test]
fn campanha_conta_jogos_resultados_e_aproveitamento() -> TestResult {
    let w = mundo()?;
    let c = campanha(&w, USUARIO, w.season);
    assert_eq!((c.jogos, c.vitorias, c.empates, c.derrotas), (1, 1, 0, 0));
    assert_eq!(c.aproveitamento_bps(), 10_000);
    let ia = campanha(&w, IA, w.season);
    assert_eq!(ia.aproveitamento_bps(), 3_333);
    // outra temporada: nada
    assert_eq!(campanha(&w, USUARIO, w.season + 1).jogos, 0);
    Ok(())
}

#[test]
fn atributos_sobem_por_jogos_e_titulos_com_teto() -> TestResult {
    let mut w = mundo()?;
    let titulos = titulos_por_tecnico(&w, [ClubId(0)]);
    assert_eq!(titulos.get(&USUARIO), Some(&1));
    let comandos = comandos_evolucao(&w, &titulos);
    assert_eq!(
        comandos,
        vec![
            Command::EvoluirTecnico {
                coach: IA,
                pontos: 1
            },
            // K3: os do usuario vao para o saldo livre
            Command::Carreira(crate::ComandoCarreira::GanharPontos { pontos: 2 }),
        ]
    );
    for c in comandos {
        apply(&mut w, c)?;
    }
    assert_eq!(w.patrimonio.carreira.pontos_livres, 2);
    // a IA sem ficha sobe a Tatica
    assert_eq!(w.tecnicos.get(IA)?.tatica, 6);

    // aplicado direto, o ponto vai para o mais baixo (leitura 4 -> 5), depois
    // para o primeiro dos empatados
    apply(
        &mut w,
        Command::EvoluirTecnico {
            coach: USUARIO,
            pontos: 2,
        },
    )?;
    let t = w.tecnicos.get(USUARIO)?;
    let a = t.ficha.as_ref().ok_or(CoreError::InvalidRange)?.atributos;
    assert_eq!((a.leitura_de_jogo, a.tatica, a.desenvolvimento), (5, 6, 20));
    assert_eq!(t.tatica, 6);

    // no teto, nada passa de 20
    apply(
        &mut w,
        Command::EvoluirTecnico {
            coach: USUARIO,
            pontos: 500,
        },
    )?;
    let a = w
        .tecnicos
        .get(USUARIO)?
        .ficha
        .as_ref()
        .ok_or(CoreError::InvalidRange)?
        .atributos;
    assert!(a.lista().iter().all(|(_, v)| *v == 20));
    Ok(())
}

#[test]
fn titulo_do_tecnico_da_ia_guarda_clube_e_competicao() -> TestResult {
    use crate::competitions::{CompetitionSummary, SeasonSummary};
    use crate::{CompetitionId, TituloTecnico};
    let mut w = mundo()?;
    let comp = CompetitionId(3);
    let resumo = SeasonSummary {
        year: w.season,
        competitions: [(
            comp,
            CompetitionSummary {
                campeao: Some(ClubId(2)),
                ..Default::default()
            },
        )]
        .into(),
    };
    for c in comandos_conquistas(&w, &resumo) {
        apply(&mut w, c.clone())?;
        // repetir o comando nao duplica o titulo
        apply(&mut w, c)?;
    }
    let linha = w
        .tecnicos
        .get(IA)?
        .ranking
        .historico
        .iter()
        .find(|d| d.temporada == w.season)
        .cloned()
        .ok_or(CoreError::InvalidRange)?;
    assert_eq!(
        linha.conquistas,
        vec![TituloTecnico {
            competicao: comp,
            clube: ClubId(2)
        }]
    );
    Ok(())
}

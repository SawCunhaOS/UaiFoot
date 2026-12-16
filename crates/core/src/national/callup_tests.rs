use super::*;
use crate::cycle::{ExpiracaoInbox, UserCommands};
use crate::entities::Cores;
use crate::match_sim::tests::world;
use crate::{
    BoardPressureState, Coach, CoachId, Contract, ContractId, Controle, Money, NameId, Nation,
    OrderKey, System, UserCommand, apply, apply_stage_batch, escalar_automatico,
};
use uaifoot_rules::{DiaDoAno, Familiarity, FifaWindow, Position};

type TestResult = Result<(), CoreError>;

const NACAO: NationId = NationId(1);
const SELECAO: ClubId = ClubId(8);
const USUARIO: CoachId = CoachId(9);
const DO_CLUBE: ContractId = ContractId(10);

fn dia(mes: u8, d: u8) -> Result<Date, CoreError> {
    Date::new(2027, mes, d)
}

fn contrato(id: u32, employer: EmployerKind, w: &World) -> Result<Contract, CoreError> {
    Ok(Contract {
        id: ContractId(id),
        coach_id: USUARIO,
        employer,
        start_date: w.data.add_days(-400)?,
        end_date: w.data.add_days(300)?,
        salary: Money(1_000_000),
        club_buyout: Money(500_000),
        coach_buyout: Money(250_000),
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
    })
}

/// Hoje e 18/01, o prazo vence em 23/01 e a janela vai de 25/01 a 03/02. A
/// nacao tem os atletas 0..43 (clubes 0 a 3), goleiros 0, 1, 11, 12 e 22; o
/// usuario dirige o clube 0 e a selecao.
fn mundo() -> Result<World, CoreError> {
    let mut w = world()?;
    w.data = dia(1, 18)?;
    w.partidas = crate::Arena::new();
    w.calendario.fifa_windows = vec![FifaWindow {
        start: DiaDoAno { mes: 1, dia: 25 },
        end: DiaDoAno { mes: 2, dia: 3 },
    }];
    w.selecoes.insert(
        NACAO,
        Nation {
            origem: None,
            nome: NameId(0),
            cores: Cores {
                primaria: "#000000".to_owned(),
                secundaria: "#ffffff".to_owned(),
            },
            forca: 80,
            confederacao: None,
            vaga: None,
            resfriamento: None,
        },
    )?;
    for i in 0..44 {
        let p = w.jogadores.get_mut(PlayerId(i))?;
        p.pais = NACAO;
        // a forca decresce com o ID: a politica padrao tem o que escolher
        p.atributos.tecnicos.passe = 99 - u8::try_from(i).map_err(|_| CoreError::InvalidRange)?;
        if [0, 1, 11, 12, 22].contains(&i) {
            p.posicoes = [(Position::Gol, Familiarity::Natural)].into();
        }
    }
    let base = w.clubes.get(ClubId(0))?.clone();
    w.clubes.insert(
        SELECAO,
        crate::Club {
            selecao: Some(NACAO),
            ..base
        },
    )?;
    w.tecnicos.insert(
        USUARIO,
        Coach {
            origem: None,
            nome: NameId(0),
            pais: NACAO,
            tatica: 5,
            controle: Controle::Usuario,
            ficha: None,
            reputacao: 9_000,
            objetivo_selecao: None,
            fidelidade: 10_000,
            salario_mercado: Default::default(),
            ranking: Default::default(),
        },
    )?;
    let sel = contrato(9, EmployerKind::Selecao(NACAO), &w)?;
    let clube = contrato(10, EmployerKind::Clube(ClubId(0)), &w)?;
    w.contratos.insert(ContractId(9), sel)?;
    w.contratos.insert(DO_CLUBE, clube)?;
    Ok(w)
}

fn rodar(w: &mut World, s: &dyn System) -> Result<Vec<(EventPriority, GameEventKind)>, CoreError> {
    let mut batch: Vec<(OrderKey, Command)> = (0..)
        .zip(s.run(w))
        .map(|(local_idx, c)| {
            let key = OrderKey {
                stage: s.stage(),
                kind: c.kind(),
                entity_raw_id: c.entity_raw_id(),
                emitter: s.tag(),
                local_idx,
            };
            (key, c)
        })
        .collect();
    batch.sort_by_key(|(k, _)| *k);
    apply_stage_batch(w, batch)
}

fn item(w: &World) -> Option<(InboxItemId, InboxItem)> {
    w.inbox
        .iter()
        .find(|(_, i)| i.tipo == InboxKind::Convocacao)
        .map(|(id, i)| (id, i.clone()))
}

fn ids(de: u32, ate: u32) -> Vec<PlayerId> {
    (de..ate).map(PlayerId).collect()
}

/// 18 atletas: de 11 a 28, sem ninguem do clube 0 e com os goleiros 11, 12 e 22.
fn lista_de_fora() -> Vec<PlayerId> {
    ids(11, 29)
}

/// 18 atletas: 0 a 17, dez do clube 0 (0..=10 menos o 10).
fn lista_do_clube() -> Vec<PlayerId> {
    ids(0, 18)
}

fn invalido(w: &World, lista: &[PlayerId]) -> bool {
    matches!(
        validate_callup_list(w, NACAO, lista),
        Err(CoreError::InvalidCallup { .. })
    )
}

#[test]
fn o_prazo_abre_antes_da_janela_com_item_interruptor() -> TestResult {
    let mut w = mundo()?;
    w.data = dia(1, 17)?;
    assert!(comandos_de_convocacao(&w).is_empty());
    w.data = dia(1, 18)?;
    let eventos = rodar(&mut w, &UserCommands)?;
    let (_, i) = item(&w).ok_or(CoreError::InvalidRange)?;
    assert!(i.urgente);
    assert_eq!(i.estado, InboxStatus::Pendente);
    assert_eq!(i.prazo, dia(1, 23)?);
    assert!(eventos.contains(&(
        EventPriority::Interrompe,
        GameEventKind::JanelaDeConvocacao { selecao: SELECAO }
    )));
    // o item pendente barra o avanco e o dia seguinte nao abre outro
    assert_eq!(w.inbox_bloqueante().len(), 1);
    w.data = dia(1, 19)?;
    assert!(comandos_de_convocacao(&w).is_empty());
    Ok(())
}

#[test]
fn lista_invalida_e_recusada_sem_mudar_o_estado_nem_fechar_o_prazo() -> TestResult {
    let mut w = mundo()?;
    rodar(&mut w, &UserCommands)?;
    let antes = w.clone();
    let mut duplicada = lista_de_fora();
    duplicada[1] = duplicada[0];
    let mut estrangeiro = lista_de_fora();
    // o 50 nao e da nacao (pais 0)
    estrangeiro[17] = PlayerId(50);
    // sem goleiro: so linha (13..=21 e 23..=31 sao 18 de linha)
    let sem_goleiro: Vec<PlayerId> = (13..40)
        .filter(|n| ![22].contains(n))
        .take(18)
        .map(PlayerId)
        .collect();
    w.jogadores.get_mut(PlayerId(20))?.estado.lesao = 30;
    for ruim in [
        ids(11, 28),
        ids(11, 40),
        duplicada,
        estrangeiro,
        sem_goleiro,
        lista_de_fora(),
        vec![PlayerId(999); 18],
    ] {
        assert!(invalido(&w, &ruim), "{ruim:?}");
        assert!(matches!(
            apply(&mut w, Command::Enqueue(UserCommand::Convocar(ruim))),
            Err(CoreError::InvalidCallup { .. })
        ));
    }
    w.jogadores.get_mut(PlayerId(20))?.estado.lesao = 0;
    assert!(w.comandos_do_usuario.is_empty());
    assert_eq!(w.convocacoes, antes.convocacoes);
    assert_eq!(item(&w).map(|(_, i)| i.estado), Some(InboxStatus::Pendente));
    // uma lesao curta nao impede
    w.jogadores.get_mut(PlayerId(20))?.estado.lesao = 7;
    assert!(validate_callup_list(&w, NACAO, &lista_de_fora()).is_ok());
    Ok(())
}

#[test]
fn convocacao_valida_desfalca_os_clubes_de_d_mais_1_ate_o_fim_da_janela() -> TestResult {
    let mut w = mundo()?;
    rodar(&mut w, &UserCommands)?;
    // D = 24/01: os clubes so perdem os atletas em 25/01
    w.data = dia(1, 24)?;
    let lista = lista_do_clube();
    apply(
        &mut w,
        Command::Enqueue(UserCommand::Convocar(lista.clone())),
    )?;
    assert_eq!(w.inbox_bloqueante().len(), 0);
    rodar(&mut w, &UserCommands)?;
    let (_, i) = item(&w).ok_or(CoreError::InvalidRange)?;
    assert_eq!(i.estado, InboxStatus::Respondido(OPCAO_CONVOCAR));
    let [c] = w.convocacoes.as_slice() else {
        return Err(CoreError::InvalidRange);
    };
    assert_eq!(
        (c.from, c.until, c.confirmada_em),
        (dia(1, 25)?, dia(2, 3)?, dia(1, 24)?)
    );
    assert_eq!(c.players, lista);
    assert_eq!(w.clubes.get(SELECAO)?.profissionais, lista);
    let regras = w.conjunto("padrao")?.clone();
    let tem_convocado = |w: &World, clube: ClubId| -> Result<bool, CoreError> {
        let l = escalar_automatico(w, clube, &regras)?;
        Ok(l.titulares
            .iter()
            .map(|t| t.1)
            .chain(l.reservas.iter().copied())
            .any(|p| lista.contains(&p)))
    };
    for (data, desfalcado) in [
        (dia(1, 24)?, false),
        (dia(1, 25)?, true),
        (dia(2, 3)?, true),
        (dia(2, 4)?, false),
    ] {
        w.data = data;
        assert_eq!(w.convocado(PlayerId(0), data), desfalcado, "{data:?}");
        // o clube 0 nao escala convocado; a selecao escala os seus
        assert_eq!(tem_convocado(&w, ClubId(0))?, !desfalcado);
        assert!(tem_convocado(&w, SELECAO)?);
    }
    Ok(())
}

#[test]
fn o_desfalque_nao_vale_antes_da_janela_mesmo_com_confirmacao_antecipada() -> TestResult {
    let mut w = mundo()?;
    rodar(&mut w, &UserCommands)?;
    w.data = dia(1, 19)?;
    apply(
        &mut w,
        Command::Enqueue(UserCommand::Convocar(lista_de_fora())),
    )?;
    rodar(&mut w, &UserCommands)?;
    let [c] = w.convocacoes.as_slice() else {
        return Err(CoreError::InvalidRange);
    };
    assert_eq!(c.from, dia(1, 25)?);
    assert!(!w.convocado(PlayerId(11), dia(1, 20)?));
    assert!(w.convocado(PlayerId(11), dia(1, 25)?));
    Ok(())
}

#[test]
fn sem_resposta_no_prazo_a_politica_padrao_convoca_em_d_mais_1() -> TestResult {
    let mut w = mundo()?;
    rodar(&mut w, &UserCommands)?;
    // no dia do prazo o item ainda espera e o `DayReport` o expira
    w.data = dia(1, 23)?;
    assert!(comandos_de_convocacao(&w).is_empty());
    rodar(&mut w, &ExpiracaoInbox)?;
    let (_, i) = item(&w).ok_or(CoreError::InvalidRange)?;
    assert!(matches!(i.estado, InboxStatus::Expirado(_)));
    assert!(w.convocacoes.is_empty());
    w.data = dia(1, 24)?;
    rodar(&mut w, &UserCommands)?;
    let [c] = w.convocacoes.as_slice() else {
        return Err(CoreError::InvalidRange);
    };
    assert_eq!((c.from, c.until), (dia(1, 25)?, dia(2, 3)?));
    assert!(validate_callup_list(&w, NACAO, &c.players).is_ok());
    // o melhor: os 23 mais fortes (do 0 ao 22), com os goleiros minimos
    let esperado = ids(0, 23);
    assert_eq!(c.players, esperado);
    // nada de nova convocacao nos dias seguintes
    w.data = dia(1, 25)?;
    assert!(comandos_de_convocacao(&w).is_empty());
    Ok(())
}

#[test]
fn convocar_do_proprio_clube_pesa_na_diretoria_e_na_torcida() -> TestResult {
    let mut w = mundo()?;
    rodar(&mut w, &UserCommands)?;
    w.data = dia(1, 24)?;
    // 0..=10 sao do clube 0: onze convocados dele (0..18 tem 11 do clube)
    apply(
        &mut w,
        Command::Enqueue(UserCommand::Convocar(lista_do_clube())),
    )?;
    rodar(&mut w, &UserCommands)?;
    let comandos = crate::career::confidence::comandos_convocacao_proprio_clube(&w);
    assert_eq!(
        comandos,
        vec![
            Command::DeltaBoardConfidence {
                contrato: DO_CLUBE,
                delta: -33
            },
            Command::DeltaFanConfidence {
                contrato: DO_CLUBE,
                delta: -22
            },
        ]
    );
    for c in comandos {
        apply(&mut w, c)?;
    }
    let c = w.contratos.get(DO_CLUBE)?;
    assert_eq!((c.board_confidence, c.fan_confidence), (27, 38));
    // so no dia da confirmacao
    w.data = dia(1, 25)?;
    assert!(crate::career::confidence::comandos_convocacao_proprio_clube(&w).is_empty());
    Ok(())
}

#[test]
fn convocar_so_de_outros_clubes_nao_mexe_na_confianca() -> TestResult {
    let mut w = mundo()?;
    rodar(&mut w, &UserCommands)?;
    w.data = dia(1, 24)?;
    apply(
        &mut w,
        Command::Enqueue(UserCommand::Convocar(lista_de_fora())),
    )?;
    rodar(&mut w, &UserCommands)?;
    assert!(crate::career::confidence::comandos_convocacao_proprio_clube(&w).is_empty());
    Ok(())
}

#[test]
fn a_convocacao_exige_a_selecao_e_o_prazo_aberto() -> TestResult {
    let mut w = mundo()?;
    // sem item aberto
    assert!(matches!(
        apply(
            &mut w,
            Command::Enqueue(UserCommand::Convocar(lista_de_fora()))
        ),
        Err(CoreError::InvalidCallup { .. })
    ));
    rodar(&mut w, &UserCommands)?;
    apply(
        &mut w,
        Command::Enqueue(UserCommand::Convocar(lista_de_fora())),
    )?;
    // uma so por prazo
    assert!(matches!(
        apply(
            &mut w,
            Command::Enqueue(UserCommand::Convocar(lista_de_fora()))
        ),
        Err(crate::CoreError::InboxRespostaInvalida { .. })
    ));
    // sem a selecao, nada a convocar
    w.contratos.get_mut(ContractId(9))?.end_date = w.data;
    assert!(comandos_de_convocacao(&w).is_empty());
    Ok(())
}

/// A virada de 2039 do pack de exemplo travava: as selecoes da IA nao
/// convocam, e cada aposentadoria encolhia o elenco ate ele nao fechar o
/// minimo das Leis; as partidas ficavam sem resultado.
#[test]
fn a_selecao_repoe_quem_se_aposenta() -> TestResult {
    let mut w = mundo()?;
    w.clubes.get_mut(SELECAO)?.profissionais = ids(0, 18);
    // o goleiro 0 sai; 22 e o melhor goleiro de fora
    apply(
        &mut w,
        Command::AposentarJogador {
            jogador: PlayerId(0),
        },
    )?;
    let elenco = &w.clubes.get(SELECAO)?.profissionais;
    assert_eq!(elenco.len(), 18);
    assert!(!elenco.contains(&PlayerId(0)));
    assert!(elenco.contains(&PlayerId(22)));
    // o clube perde o atleta sem reposicao
    assert!(
        !w.clubes
            .get(ClubId(0))?
            .profissionais
            .contains(&PlayerId(0))
    );
    Ok(())
}

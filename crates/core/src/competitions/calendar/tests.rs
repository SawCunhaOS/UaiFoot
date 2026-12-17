use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;

use uaifoot_rules::{
    Calendario, CompetitionDef, DiaDoAno, DrawConstraint, EliminationDef, EntrySource, HomeRule,
    LeagueDef, LegMode, PointsDef, PreferredWeekday, ScheduleWindow, StageDef, Tiebreaker, Turnos,
    WorldCupWindow,
};

use super::{Agenda, CalendarError, agendar};
use crate::{Date, Weekday};

type TestResult = Result<(), Box<dyn Error>>;

fn dia(mes: u8, dia: u8) -> DiaDoAno {
    DiaDoAno { mes, dia }
}

fn janela(start: DiaDoAno, end: DiaDoAno, preferred: PreferredWeekday) -> ScheduleWindow {
    ScheduleWindow {
        start,
        end,
        preferred,
        min_gap_days: 3,
    }
}

fn clubes(de: u16, ate: u16) -> Vec<String> {
    (de..ate).map(|n| format!("c{n:03}")).collect()
}

fn liga(entrada: EntrySource, turnos: Turnos, datas: Vec<DiaDoAno>) -> StageDef {
    StageDef::League(LeagueDef {
        entrada,
        turnos,
        datas,
        pontos: PointsDef::default(),
        desempates: vec![Tiebreaker::Points, Tiebreaker::DrawLot],
        zonas: Vec::new(),
        premios: Vec::new(),
        folga_prevista: false,
        zera_pontos: true,
    })
}

fn competicao(
    id: &str,
    participantes: Vec<String>,
    turnos: Turnos,
    window: ScheduleWindow,
) -> CompetitionDef {
    let n = u16::try_from(participantes.len()).unwrap_or(0);
    CompetitionDef {
        id: id.to_owned(),
        nome: id.to_owned(),
        regras: "padrao".to_owned(),
        participantes,
        estado: None,
        serie: None,
        renovacao: None,
        valid_from: 2027,
        valid_until: None,
        var_disponivel: false,
        var_padrao_ativo: false,
        impedimento_semiautomatico: false,
        var_revisa_escanteio: false,
        window: Some(window),
        world_cup_pause: false,
        exclude_continental: false,
        virada: None,
        divisao: None,
        fases: vec![liga(EntrySource::Fixed(n), turnos, Vec::new())],
    }
}

/// O calendario nacional em miniatura: dois estaduais (11 e 12 datas), Series
/// A-D, uma regional e uma copa de meio de semana ate dezembro, na ordem de
/// prioridade.
fn temporada() -> (Calendario, Vec<CompetitionDef>) {
    use PreferredWeekday::{Midweek, Weekend};
    use Turnos::{TurnoEReturno, Unico};
    let estadual = || janela(dia(1, 10), dia(3, 31), Weekend);
    let ate_dezembro = |inicio| janela(inicio, dia(12, 20), Weekend);
    let mut mineiro = competicao("mineiro", clubes(0, 12), Unico, estadual());
    mineiro.estado = Some("MG".to_owned());
    // 11 datas de liga mais a final: as 12 do Paulista
    let mut paulista = competicao("paulista", clubes(12, 24), Unico, estadual());
    paulista.estado = Some("SP".to_owned());
    paulista.fases.push(StageDef::Final(EliminationDef {
        entrada: EntrySource::FromOutcome {
            comp_id: "paulista".to_owned(),
            stage_idx: 0,
            from_rank: 1,
            to_rank: 2,
        },
        jogos: LegMode::Single,
        mando: HomeRule::Draw,
        sorteio: DrawConstraint::Open,
        datas: Vec::new(),
    }));
    let mut a = competicao(
        "serie-a",
        clubes(0, 20),
        TurnoEReturno,
        ate_dezembro(dia(1, 28)),
    );
    a.world_cup_pause = true;
    let b = competicao(
        "serie-b",
        clubes(20, 40),
        TurnoEReturno,
        ate_dezembro(dia(3, 21)),
    );
    let c = competicao("serie-c", clubes(40, 60), Unico, ate_dezembro(dia(4, 5)));
    let d = competicao(
        "serie-d",
        clubes(60, 66),
        TurnoEReturno,
        ate_dezembro(dia(4, 5)),
    );
    let mut regional = competicao(
        "nordeste",
        clubes(20, 28),
        TurnoEReturno,
        janela(dia(3, 25), dia(6, 7), Midweek),
    );
    regional.exclude_continental = true;
    let mut copa = competicao(
        "copa",
        Vec::new(),
        Unico,
        janela(dia(2, 1), dia(12, 20), Midweek),
    );
    copa.fases = vec![liga(
        EntrySource::CbfRanking {
            from_rank: 1,
            count: 8,
            exclude_comp: None,
        },
        Unico,
        Vec::new(),
    )];
    let defs = vec![mineiro, paulista, a, b, c, d, regional, copa];
    let calendario = Calendario {
        competicoes: defs.iter().map(|d| d.id.clone()).collect(),
        ranking_cbf: clubes(0, 8),
        conmebol: clubes(0, 4),
        continental_reserve: vec![dia(4, 7), dia(4, 21), dia(5, 5), dia(5, 19)],
        world_cup_windows: vec![WorldCupWindow {
            year: 2030,
            start: dia(6, 8),
            end: dia(7, 21),
        }],
        ..Calendario::default()
    };
    (calendario, defs)
}

fn montar(
    calendario: &Calendario,
    defs: &[CompetitionDef],
    ano: u16,
) -> Result<Agenda, CalendarError> {
    agendar(calendario, defs, [], ano)
}

/// Cada rodada tem uma data, em ordem, e nenhum `(clube, data)` se repete.
fn conferir(defs: &[CompetitionDef], agenda: &Agenda) -> TestResult {
    let mut vistos = BTreeSet::new();
    for def in defs {
        for (i, stage) in def.fases.iter().enumerate() {
            let fase = agenda.get(&(def.id.clone(), i)).ok_or("fase sem agenda")?;
            assert_eq!(fase.datas.len(), stage.total_datas(), "{}", def.id);
            assert!(fase.datas.is_sorted_by(|a, b| a < b), "{}", def.id);
            for &data in &fase.datas {
                for clube in &fase.clubes {
                    assert!(vistos.insert((clube.clone(), data)), "{clube} {data:?}");
                }
            }
        }
    }
    Ok(())
}

fn datas<'a>(agenda: &'a Agenda, id: &str) -> Result<&'a [Date], Box<dyn Error>> {
    Ok(&agenda.get(&(id.to_owned(), 0)).ok_or("sem fase")?.datas)
}

#[test]
fn standard_season_has_no_club_twice_a_day() -> TestResult {
    let (calendario, defs) = temporada();
    let agenda = montar(&calendario, &defs, 2027)?;
    conferir(&defs, &agenda)?;
    assert_eq!(datas(&agenda, "mineiro")?.len(), 11);
    let paulista_final = agenda.get(&("paulista".to_owned(), 1)).ok_or("sem final")?;
    assert_eq!(
        datas(&agenda, "paulista")?.len() + paulista_final.datas.len(),
        12
    );
    assert!(paulista_final.datas.first() > datas(&agenda, "paulista")?.last());
    for (id, inicio, fim) in [
        ("mineiro", (1, 10), (3, 31)),
        ("serie-a", (1, 28), (12, 20)),
        ("serie-b", (3, 21), (12, 20)),
        ("serie-c", (4, 5), (12, 20)),
        ("nordeste", (3, 25), (6, 7)),
    ] {
        let d = datas(&agenda, id)?;
        assert!(
            d.first() >= Some(&Date::new(2027, inicio.0, inicio.1)?),
            "{id}"
        );
        assert!(d.last() <= Some(&Date::new(2027, fim.0, fim.1)?), "{id}");
    }
    assert!(datas(&agenda, "copa")?.iter().all(|d| matches!(
        d.weekday(),
        Weekday::Terca | Weekday::Quarta | Weekday::Quinta
    )));
    // com folga, o estadual fica no fim de semana
    for id in ["mineiro", "paulista"] {
        assert!(
            datas(&agenda, id)?
                .iter()
                .all(|d| matches!(d.weekday(), Weekday::Sabado | Weekday::Domingo)),
            "{id}"
        );
    }
    // determinismo
    assert_eq!(agenda, montar(&calendario, &defs, 2027)?);
    Ok(())
}

#[test]
fn world_cup_pauses_only_flagged_and_conmebol_dates_stay_empty() -> TestResult {
    let (calendario, defs) = temporada();
    let agenda = montar(&calendario, &defs, 2030)?;
    conferir(&defs, &agenda)?;
    let copa = Date::new(2030, 6, 8)?..=Date::new(2030, 7, 21)?;
    assert!(!datas(&agenda, "serie-a")?.iter().any(|d| copa.contains(d)));
    assert!(datas(&agenda, "serie-b")?.iter().any(|d| copa.contains(d)));
    let regional = agenda.get(&("nordeste".to_owned(), 0)).ok_or("sem fase")?;
    let mut ocupadas = BTreeMap::new();
    for fase in agenda.values() {
        for &data in &fase.datas {
            ocupadas
                .entry(data)
                .or_insert_with(BTreeSet::new)
                .extend(&fase.clubes);
        }
    }
    for conmebol in &calendario.conmebol {
        assert!(!regional.clubes.contains(conmebol));
        for d in &calendario.continental_reserve {
            let data = Date::new(2030, d.mes, d.dia)?;
            assert!(!ocupadas.get(&data).is_some_and(|c| c.contains(conmebol)));
        }
    }
    // quem saiu da regional nao a trava nas datas continentais
    let mut so_conmebol = calendario.clone();
    so_conmebol.conmebol = clubes(20, 22);
    let agenda = montar(&so_conmebol, &defs, 2030)?;
    let regional = agenda.get(&("nordeste".to_owned(), 0)).ok_or("sem fase")?;
    assert!(!regional.clubes.contains("c020"));
    Ok(())
}

#[test]
fn short_window_names_competition_and_round() {
    let mut def = competicao(
        "curta",
        clubes(0, 4),
        Turnos::Unico,
        // dois fins de semana nao bastam, nem usando qualquer dia
        janela(dia(1, 2), dia(1, 6), PreferredWeekday::Weekend),
    );
    let calendario = Calendario {
        competicoes: vec!["curta".to_owned()],
        ..Calendario::default()
    };
    let erro = CalendarError::NoAvailableSlot {
        season: 2027,
        competition: "curta".to_owned(),
        stage: 0,
        round: 3,
    };
    assert_eq!(
        montar(&calendario, std::slice::from_ref(&def), 2027),
        Err(erro)
    );
    // os dias preferidos cedem quando so eles nao bastam
    def.window = Some(janela(dia(1, 2), dia(1, 8), PreferredWeekday::Weekend));
    assert!(montar(&calendario, &[def], 2027).is_ok());
}

#[test]
fn fixed_dates_conflict_and_chained_stages_wait_for_their_origin() -> TestResult {
    let semana = janela(dia(1, 1), dia(2, 28), PreferredWeekday::Any);
    let mut a = competicao("a", clubes(0, 2), Turnos::Unico, semana);
    a.fases = vec![liga(EntrySource::Fixed(2), Turnos::Unico, vec![dia(1, 5)])];
    let mut b = competicao("b", Vec::new(), Turnos::Unico, semana);
    b.fases = vec![liga(
        EntrySource::FromOutcome {
            comp_id: "a".to_owned(),
            stage_idx: 0,
            from_rank: 1,
            to_rank: 2,
        },
        Turnos::Unico,
        Vec::new(),
    )];
    let calendario = Calendario {
        // a origem vem antes mesmo com prioridade menor
        competicoes: vec!["b".to_owned(), "a".to_owned()],
        ..Calendario::default()
    };
    let agenda = montar(&calendario, &[a.clone(), b.clone()], 2027)?;
    assert_eq!(datas(&agenda, "b")?, [Date::new(2027, 1, 6)?]);

    // amistoso no mesmo dia do jogo marcado
    let amistoso = (Date::new(2027, 1, 5)?, ["c000", "c009"]);
    assert!(
        matches!(agendar(&calendario, [&a, &b], [amistoso], 2027), Err(CalendarError::NoAvailableSlot { competition, round: 1, .. }) if competition == "a")
    );

    // duas datas fixas no mesmo dia para os mesmos clubes
    let mut c = a.clone();
    c.id = "c".to_owned();
    let calendario = Calendario {
        competicoes: vec!["a".to_owned(), "c".to_owned()],
        ..Calendario::default()
    };
    assert_eq!(
        montar(&calendario, &[a, c], 2027),
        Err(CalendarError::NoAvailableSlot {
            season: 2027,
            competition: "c".to_owned(),
            stage: 0,
            round: 1,
        })
    );
    Ok(())
}

#[test]
fn fixed_stage_before_its_windowed_origin_ends_is_named() {
    let janela = janela(dia(1, 10), dia(2, 28), PreferredWeekday::Any);
    let a = competicao("a", clubes(0, 2), Turnos::Unico, janela);
    let calendario = Calendario {
        competicoes: vec!["a".to_owned(), "b".to_owned()],
        ..Calendario::default()
    };
    // antes da origem e no primeiro dia da janela dela, que entao escorrega
    for fixa in [dia(1, 5), dia(1, 10)] {
        let mut b = competicao("b", Vec::new(), Turnos::Unico, janela);
        b.fases = vec![liga(
            EntrySource::FromOutcome {
                comp_id: "a".to_owned(),
                stage_idx: 0,
                from_rank: 1,
                to_rank: 2,
            },
            Turnos::Unico,
            vec![fixa],
        )];
        assert_eq!(
            montar(&calendario, &[a.clone(), b], 2027),
            Err(CalendarError::NoAvailableSlot {
                season: 2027,
                competition: "b".to_owned(),
                stage: 0,
                round: 1,
            })
        );
    }
}

#[test]
fn cup_waits_for_the_state_and_avoids_only_possible_clubs() -> TestResult {
    let desde = |preferred| janela(dia(1, 1), dia(3, 31), preferred);
    let mut estadual = competicao(
        "estadual",
        clubes(0, 4),
        Turnos::Unico,
        desde(PreferredWeekday::Weekend),
    );
    estadual.estado = Some("MG".to_owned());
    let fixa = |id: &str, participantes, data| {
        let mut def = competicao(
            id,
            participantes,
            Turnos::Unico,
            desde(PreferredWeekday::Any),
        );
        def.fases = vec![liga(EntrySource::Fixed(2), Turnos::Unico, vec![data])];
        def
    };
    // um clube do estadual no dia seguinte ao fim dele; a excluida, no outro
    let outra = fixa(
        "outra",
        vec!["c000".to_owned(), "c020".to_owned()],
        dia(1, 17),
    );
    let serie = fixa("serie", clubes(10, 12), dia(1, 18));
    let mut copa = competicao(
        "copa",
        Vec::new(),
        Turnos::Unico,
        desde(PreferredWeekday::Any),
    );
    copa.fases = vec![liga(
        EntrySource::Combined(vec![
            EntrySource::StateQualifiers {
                state: "MG".to_owned(),
                slots: 2,
            },
            EntrySource::CbfRanking {
                from_rank: 1,
                count: 2,
                exclude_comp: Some("serie".to_owned()),
            },
        ]),
        Turnos::Unico,
        Vec::new(),
    )];
    let defs = [estadual, outra, serie, copa];
    let calendario = Calendario {
        competicoes: defs.iter().map(|d| d.id.clone()).collect(),
        ranking_cbf: [clubes(10, 12), clubes(4, 6)].concat(),
        ..Calendario::default()
    };
    let agenda = montar(&calendario, &defs, 2027)?;
    conferir(&defs, &agenda)?;
    assert_eq!(
        datas(&agenda, "estadual")?.last(),
        Some(&Date::new(2027, 1, 16)?)
    );
    assert_eq!(
        datas(&agenda, "copa")?.first(),
        Some(&Date::new(2027, 1, 18)?)
    );
    Ok(())
}

#[test]
fn clubs_received_by_participant_slices_reserve_their_dates() -> TestResult {
    // duas ligas de 4 na mesma janela, cada uma recebendo uma fatia
    let montar_fatias = |primeiro_de_b: u16| -> Result<[Vec<Date>; 2], Box<dyn Error>> {
        let fatia = |id: &str, de: u16| {
            let janela = janela(dia(3, 1), dia(3, 31), PreferredWeekday::Any);
            let mut def = competicao(id, clubes(de, de + 5), Turnos::Unico, janela);
            let entrada = EntrySource::Participants {
                from_pos: 2,
                to_pos: 5,
            };
            def.fases = vec![liga(entrada, Turnos::Unico, Vec::new())];
            def
        };
        let defs = [fatia("a", 0), fatia("b", primeiro_de_b)];
        let calendario = Calendario {
            competicoes: defs.iter().map(|d| d.id.clone()).collect(),
            ..Calendario::default()
        };
        let agenda = montar(&calendario, &defs, 2027)?;
        Ok([datas(&agenda, "a")?.to_vec(), datas(&agenda, "b")?.to_vec()])
    };
    // fatias c001..c004 e c004..c007: um clube em comum
    let [a, b] = montar_fatias(3)?;
    assert!(a.iter().all(|d| !b.contains(d)), "{a:?} {b:?}");
    // c000 e c004 dos participantes ficam fora das fatias: nada em comum
    let [a, b] = montar_fatias(4)?;
    assert_eq!(a, b);
    Ok(())
}

/// Epico 13: a continental (fonte `ContinentalQualifiers` ou `ForeignDraw`)
/// joga nas datas reservadas, que seguem fechadas para as demais; duas fatias
/// disjuntas da `conmebol` dividem o dia.
#[test]
fn continental_cups_fill_the_reserved_dates() -> TestResult {
    let (calendario, mut defs) = temporada();
    let reservadas: Vec<DiaDoAno> = calendario.continental_reserve.clone();
    let continental = |id: &str, de, ate| {
        let mut def = competicao(
            id,
            Vec::new(),
            Turnos::Unico,
            janela(dia(1, 1), dia(12, 20), PreferredWeekday::Any),
        );
        def.window = None;
        def.fases = vec![liga(
            EntrySource::Combined(vec![
                EntrySource::ContinentalQualifiers {
                    from_pos: de,
                    to_pos: ate,
                },
                EntrySource::ForeignDraw {
                    confederacao: uaifoot_rules::Confederation::Conmebol,
                    from_rank: de,
                    count: 2,
                },
            ]),
            Turnos::Unico,
            reservadas[..3].to_vec(),
        )];
        def
    };
    defs.insert(0, continental("libertadores", 1, 2));
    defs.insert(1, continental("sul-americana", 3, 4));
    let mut calendario = calendario;
    calendario.competicoes = defs.iter().map(|d| d.id.clone()).collect();
    let agenda = montar(&calendario, &defs, 2027)?;
    conferir(&defs, &agenda)?;
    let lib = agenda
        .get(&("libertadores".to_owned(), 0))
        .ok_or("sem fase")?;
    assert_eq!(lib.datas, datas(&agenda, "sul-americana")?);
    assert_eq!(lib.clubes, ["c000", "c001"].map(String::from).into());
    // sem a fonte continental, as mesmas datas fixas esbarram na reserva
    let mut domestica = defs[0].clone();
    domestica.fases = vec![liga(
        EntrySource::Fixed(4),
        Turnos::Unico,
        reservadas[..3].to_vec(),
    )];
    domestica.participantes = clubes(0, 4);
    defs[0] = domestica;
    assert!(
        matches!(montar(&calendario, &defs, 2027), Err(CalendarError::NoAvailableSlot { competition, .. }) if competition == "libertadores")
    );
    Ok(())
}

/// O maior intervalo, em dias, entre datas seguidas.
fn maior_intervalo(datas: &[Date]) -> i32 {
    datas
        .windows(2)
        .map(|par| par[1].days_since(par[0]))
        .max()
        .unwrap_or(0)
}

/// Regressao da frente CA (16/12/2026, "ta ficando meses sem jogos"): a
/// divisao do pack importado do Brasfoot, 38 rodadas a cada 3 dias numa janela
/// de abril a dezembro, acabava em 21/07 e o clube ficava cinco meses parado.
#[test]
fn liga_nacional_se_espalha_pela_janela_inteira() -> TestResult {
    let mut janela = janela(dia(4, 1), dia(12, 20), PreferredWeekday::Any);
    janela.min_gap_days = 3;
    let serie = competicao("bra-div-1", clubes(0, 20), Turnos::TurnoEReturno, janela);
    let calendario = Calendario {
        competicoes: vec![serie.id.clone()],
        ..Calendario::default()
    };
    let agenda = montar(&calendario, &[serie], 2027)?;
    let d = datas(&agenda, "bra-div-1")?;
    assert_eq!(d.len(), 38);
    assert!(d.last() >= Some(&Date::new(2027, 12, 1)?), "{:?}", d.last());
    // o ritmo do Brasileiro: uma rodada por semana, nunca 3 semanas paradas
    assert!(maior_intervalo(d) <= 7, "{}", maior_intervalo(d));
    Ok(())
}

/// Uma fase curta numa janela longa joga no ritmo semanal, sem esticar as
/// poucas rodadas por meses.
#[test]
fn fase_curta_joga_semanal_desde_o_inicio() -> TestResult {
    let liga = competicao(
        "curta",
        clubes(0, 4),
        Turnos::Unico,
        janela(dia(4, 1), dia(12, 20), PreferredWeekday::Any),
    );
    let calendario = Calendario {
        competicoes: vec![liga.id.clone()],
        ..Calendario::default()
    };
    let agenda = montar(&calendario, &[liga], 2027)?;
    let d = datas(&agenda, "curta")?;
    assert_eq!(d.first(), Some(&Date::new(2027, 4, 1)?));
    assert!(maior_intervalo(d) <= 7);
    Ok(())
}

/// Regra do usuario (16/12/2026): o estadual vem sempre antes do Brasileiro,
/// mesmo quando as janelas do pack se sobrepoem.
#[test]
fn estadual_termina_antes_da_primeira_rodada_do_brasileiro() -> TestResult {
    let mut mineiro = competicao(
        "mineiro",
        clubes(0, 12),
        Turnos::Unico,
        janela(dia(1, 10), dia(4, 30), PreferredWeekday::Any),
    );
    mineiro.estado = Some("MG".to_owned());
    let mut serie = competicao(
        "serie-a",
        clubes(6, 26),
        Turnos::TurnoEReturno,
        janela(dia(1, 28), dia(12, 20), PreferredWeekday::Weekend),
    );
    serie.divisao = Some(1);
    // o Brasileiro primeiro na prioridade: a regra nao depende da ordem
    let calendario = Calendario {
        competicoes: vec![serie.id.clone(), mineiro.id.clone()],
        ..Calendario::default()
    };
    let agenda = montar(&calendario, &[serie, mineiro], 2027)?;
    assert!(datas(&agenda, "mineiro")?.last() < datas(&agenda, "serie-a")?.first());
    Ok(())
}

/// Frente FC: o Paulista real (4 grupos de 4, cada um contra os 12 dos outros
/// grupos) e o mata-mata depois entram no alocador sem buraco.
#[test]
fn paulista_contra_os_outros_grupos_cabe_sem_buraco() -> TestResult {
    use uaifoot_rules::{GroupConstraint, GroupsDef, Pairing};
    let mut paulista = competicao(
        "paulista",
        clubes(0, 16),
        Turnos::Unico,
        janela(dia(1, 15), dia(3, 29), PreferredWeekday::Any),
    );
    paulista.estado = Some("SP".to_owned());
    let StageDef::League(liga) = paulista.fases.remove(0) else {
        return Err("a fase base e uma liga".into());
    };
    paulista.fases = vec![
        StageDef::Groups(GroupsDef {
            liga,
            grupos: 4,
            restricao: GroupConstraint::default(),
            pareamento: Pairing::OtherGroups,
            classificacao_geral: false,
        }),
        StageDef::Knockout(EliminationDef {
            entrada: EntrySource::FromOutcome {
                comp_id: "paulista".to_owned(),
                stage_idx: 0,
                from_rank: 1,
                to_rank: 8,
            },
            jogos: LegMode::Single,
            mando: HomeRule::BetterSeed,
            sorteio: DrawConstraint::Seeded,
            datas: Vec::new(),
        }),
    ];
    let calendario = Calendario {
        competicoes: vec![paulista.id.clone()],
        ..Calendario::default()
    };
    let defs = [paulista];
    let agenda = montar(&calendario, &defs, 2027)?;
    conferir(&defs, &agenda)?;
    let grupos = datas(&agenda, "paulista")?;
    assert_eq!(grupos.len(), 12);
    let mata = &agenda
        .get(&("paulista".to_owned(), 1))
        .ok_or("sem mata-mata")?
        .datas;
    let todas: Vec<Date> = grupos.iter().chain(mata).copied().collect();
    assert!(todas.is_sorted_by(|a, b| a < b));
    assert!(maior_intervalo(&todas) <= 7, "{}", maior_intervalo(&todas));
    Ok(())
}

/// A varredura quadratica de antes do item G (Docs/plano-perf-pack-full.md): a
/// referencia que o Kahn de [`super::ordenar`] tem que repetir.
#[allow(clippy::type_complexity)]
fn ordenar_antiga<'a>(
    calendario: &'a Calendario,
    vigentes: &BTreeMap<&'a str, &'a CompetitionDef>,
) -> Result<Vec<(super::No<'a>, &'a CompetitionDef, &'a StageDef)>, super::No<'a>> {
    let mut pendentes: Vec<_> = calendario
        .competicoes
        .iter()
        .filter_map(|id| vigentes.get(id.as_str()).copied())
        .flat_map(|d| {
            let fases = d.fases.iter().enumerate();
            fases.map(move |(i, s)| ((d.id.as_str(), i), d, s))
        })
        .collect();
    let mut faltam: BTreeSet<super::No> = pendentes.iter().map(|p| p.0).collect();
    let estaduais = super::Estaduais::de(vigentes);
    let mut ordem = Vec::with_capacity(pendentes.len());
    while let Some(&(primeiro, ..)) = pendentes.first() {
        let pronta = pendentes
            .iter()
            .position(|p| {
                !super::antes_de(vigentes, &estaduais, p.1, p.2).any(|o| faltam.contains(&o))
            })
            .ok_or(primeiro)?;
        let fase = pendentes.remove(pronta);
        faltam.remove(&fase.0);
        ordem.push(fase);
    }
    Ok(ordem)
}

/// So os nos de uma ordenacao.
#[allow(clippy::type_complexity)]
fn nos<'a>(
    r: Result<Vec<(super::No<'a>, &CompetitionDef, &StageDef)>, super::No<'a>>,
) -> Result<Vec<super::No<'a>>, super::No<'a>> {
    r.map(|v| v.into_iter().map(|(no, ..)| no).collect())
}

/// As duas ordenacoes sobre o mesmo calendario: mesmos nos, mesma ordem, mesmo
/// erro.
fn comparar_ordenacoes(calendario: &Calendario, defs: &[CompetitionDef]) {
    let vigentes: BTreeMap<&str, &CompetitionDef> =
        defs.iter().map(|d| (d.id.as_str(), d)).collect();
    assert_eq!(
        nos(super::ordenar(calendario, &vigentes)),
        nos(ordenar_antiga(calendario, &vigentes))
    );
}

fn final_de(comp_id: &str, stage_idx: u8) -> StageDef {
    StageDef::Final(EliminationDef {
        entrada: EntrySource::FromOutcome {
            comp_id: comp_id.to_owned(),
            stage_idx,
            from_rank: 1,
            to_rank: 2,
        },
        jogos: LegMode::Single,
        mando: HomeRule::Draw,
        sorteio: DrawConstraint::Open,
        datas: Vec::new(),
    })
}

#[test]
fn ordenar_topologico_repete_a_ordem_antiga_com_empates_e_dependencias() {
    // a temporada em miniatura (estaduais antes da Serie A, final depois da
    // liga), mais uma copa que depende da Serie B e vem antes dela na
    // prioridade, e um `id` repetido no calendario
    let (mut calendario, mut defs) = temporada();
    for d in &mut defs {
        if d.id == "serie-a" {
            d.divisao = Some(1);
        }
    }
    let mut copa = competicao(
        "copa-b",
        clubes(20, 22),
        Turnos::Unico,
        janela(dia(2, 1), dia(12, 20), PreferredWeekday::Any),
    );
    copa.fases.push(final_de("serie-b", 0));
    calendario.competicoes.insert(0, copa.id.clone());
    calendario.competicoes.push("mineiro".to_owned());
    defs.push(copa);
    comparar_ordenacoes(&calendario, &defs);
}

#[test]
fn ordenar_topologico_acusa_a_mesma_fase_presa_num_ciclo() {
    let w = janela(dia(2, 1), dia(12, 20), PreferredWeekday::Any);
    let mut a = competicao("a", clubes(0, 4), Turnos::Unico, w);
    let mut b = competicao("b", clubes(4, 8), Turnos::Unico, w);
    let livre = competicao("livre", clubes(8, 12), Turnos::Unico, w);
    a.fases.push(final_de("b", 1));
    b.fases.push(final_de("a", 1));
    let calendario = Calendario {
        competicoes: vec!["livre".to_owned(), "a".to_owned(), "b".to_owned()],
        ..Calendario::default()
    };
    let defs = [livre, a, b];
    comparar_ordenacoes(&calendario, &defs);
    let vigentes: BTreeMap<&str, &CompetitionDef> =
        defs.iter().map(|d| (d.id.as_str(), d)).collect();
    assert_eq!(
        super::ordenar(&calendario, &vigentes).map(|v| v.len()),
        Err(("a", 1))
    );
}

/// Frente LB: duas fases que recebem faixas sem posicao em comum da mesma
/// classificacao (as oitavas da Libertadores com os 2 primeiros dos grupos e
/// os playoffs da Sul-Americana com os 3os) dividem a data; com faixas que se
/// tocam, a segunda fica sem lugar.
#[test]
fn faixas_disjuntas_da_mesma_origem_dividem_a_data() -> TestResult {
    let semana = janela(dia(1, 1), dia(2, 28), PreferredWeekday::Any);
    let mut grupos = competicao("lib", clubes(0, 4), Turnos::Unico, semana);
    grupos.fases = vec![liga(EntrySource::Fixed(4), Turnos::Unico, vec![dia(1, 5)])];
    let da_lib = |id: &str, de: u16, ate: u16| {
        let mut c = competicao(id, Vec::new(), Turnos::Unico, semana);
        c.fases = vec![liga(
            EntrySource::FromOutcome {
                comp_id: "lib".to_owned(),
                stage_idx: 0,
                from_rank: de,
                to_rank: ate,
            },
            Turnos::Unico,
            vec![dia(1, 10)],
        )];
        c
    };
    let calendario = Calendario {
        competicoes: vec!["lib".to_owned(), "oitavas".to_owned(), "sula".to_owned()],
        ..Calendario::default()
    };
    let defs = [
        grupos.clone(),
        da_lib("oitavas", 1, 2),
        da_lib("sula", 3, 4),
    ];
    let agenda = montar(&calendario, &defs, 2027)?;
    assert_eq!(datas(&agenda, "oitavas")?, datas(&agenda, "sula")?);
    let defs = [grupos, da_lib("oitavas", 1, 2), da_lib("sula", 2, 3)];
    assert!(
        matches!(montar(&calendario, &defs, 2027), Err(CalendarError::NoAvailableSlot { competition, .. }) if competition == "sula")
    );
    Ok(())
}

/// Frente SE (choque de 18/11/2029 na junção com a LB): o estrangeiro
/// sorteado na continental pode chegar ao que se classifica por ela (o Super
/// Mundial pela final da Libertadores); a liga própria dele não usa essas
/// datas.
#[test]
fn liga_propria_evita_as_datas_do_que_vem_da_continental() -> TestResult {
    let (calendario, _) = temporada();
    let mut lib = competicao(
        "libertadores",
        Vec::new(),
        Turnos::Unico,
        janela(dia(1, 1), dia(12, 20), PreferredWeekday::Any),
    );
    lib.window = None;
    lib.fases = vec![liga(
        EntrySource::ForeignDraw {
            confederacao: uaifoot_rules::Confederation::Conmebol,
            from_rank: 1,
            count: 2,
        },
        Turnos::Unico,
        vec![dia(11, 1)],
    )];
    let mut mundial = competicao(
        "super-mundial",
        Vec::new(),
        Turnos::Unico,
        janela(dia(1, 1), dia(12, 20), PreferredWeekday::Any),
    );
    mundial.window = None;
    let mut final_ = final_de("libertadores", 0);
    if let StageDef::Final(e) = &mut final_ {
        e.datas = vec![dia(11, 18)];
    }
    mundial.fases = vec![final_];
    // uma rodada com a janela abrindo no dia do Mundial: sem a regra, o 18
    let liga_ext = competicao(
        "liga-ext-conmebol-x",
        clubes(100, 102),
        Turnos::Unico,
        janela(dia(11, 18), dia(11, 19), PreferredWeekday::Any),
    );
    let defs = vec![lib, mundial, liga_ext];
    let mut calendario = calendario;
    calendario.competicoes = defs.iter().map(|d| d.id.clone()).collect();
    let agenda = montar(&calendario, &defs, 2027)?;
    assert_eq!(
        datas(&agenda, "liga-ext-conmebol-x")?,
        [Date::new(2027, 11, 19)?]
    );
    Ok(())
}

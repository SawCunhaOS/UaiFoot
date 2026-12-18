use uaifoot_rules::{
    Calendario, ContinentalCup, ContinentalSlotRule, DrawConstraint, EliminationDef, GroupsDef,
    HomeRule, LeagueDef, LegMode, Pairing, PointsDef, StageDef, Tiebreaker, Turnos, ZoneDef,
};

use super::*;
use crate::match_sim::tests::world;
use crate::{
    BoardCommentCode, BoardPressureState, Chave, CoachId, Competition, Confronto, ContractId, Date,
    EmployerKind, Fixture, Liga, MatchId, PartidaLiga, Slug, TipoPartida, apply, run_day,
};

pub(in crate::competitions) type R = Result<(), Box<dyn std::error::Error>>;

const CLUBES: u32 = 140;

pub(in crate::competitions) fn origem(
    comp: &str,
    stage_idx: u8,
    from_rank: u16,
    to_rank: u16,
) -> EntrySource {
    EntrySource::FromOutcome {
        comp_id: comp.to_owned(),
        stage_idx,
        from_rank,
        to_rank,
    }
}

pub(in crate::competitions) fn liga(n: u16) -> LeagueDef {
    LeagueDef {
        entrada: EntrySource::Fixed(n),
        turnos: Turnos::Unico,
        datas: Vec::new(),
        pontos: PointsDef::default(),
        desempates: vec![Tiebreaker::Points, Tiebreaker::DrawLot],
        zonas: Vec::new(),
        premios: Vec::new(),
        folga_prevista: false,
        zera_pontos: true,
    }
}

pub(in crate::competitions) fn chave(entrada: EntrySource) -> EliminationDef {
    EliminationDef {
        entrada,
        jogos: LegMode::Single,
        mando: HomeRule::Draw,
        sorteio: DrawConstraint::Open,
        datas: Vec::new(),
    }
}

/// Uma definicao valida a partir de 2027 com os clubes `primeiro..`.
pub(in crate::competitions) fn def(
    id: &str,
    primeiro: u32,
    n: u32,
    fases: Vec<StageDef>,
) -> CompetitionDef {
    CompetitionDef {
        id: id.to_owned(),
        nome: id.to_owned(),
        regras: "padrao".to_owned(),
        participantes: (primeiro..primeiro + n).map(|c| format!("c{c}")).collect(),
        estado: None,
        serie: None,
        renovacao: None,
        valid_from: 2027,
        valid_until: None,
        var_disponivel: false,
        var_padrao_ativo: false,
        impedimento_semiautomatico: false,
        var_revisa_escanteio: false,
        window: None,
        world_cup_pause: false,
        exclude_continental: false,
        virada: None,
        divisao: None,
        fases,
    }
}

/// [`world`] com [`CLUBES`] clubes `c0..` e as `defs` no calendario.
pub(in crate::competitions) fn mundo(
    defs: Vec<CompetitionDef>,
) -> Result<World, Box<dyn std::error::Error>> {
    let mut w = world()?;
    w.partidas = Default::default();
    let modelo = w.clubes.get(ClubId(0))?.clone();
    for n in 0..CLUBES {
        let mut clube = modelo.clone();
        clube.origem = Some(Slug::try_from(format!("c{n}"))?);
        match w.clubes.get_mut(ClubId(n)) {
            Ok(c) => *c = clube,
            Err(_) => w.clubes.insert(ClubId(n), clube)?,
        }
    }
    w.calendario = Calendario {
        competicoes: defs.iter().map(|d| d.id.clone()).collect(),
        ranking_cbf: (0..CLUBES).map(|c| format!("c{c}")).collect(),
        ..Calendario::default()
    };
    for (n, def) in (0..).zip(defs) {
        w.competicoes
            .insert(CompetitionId(n), Competition { origem: None, def })?;
    }
    w.season = 2027;
    Ok(w)
}

pub(in crate::competitions) fn id(
    w: &World,
    competicao: &str,
) -> Result<CompetitionId, &'static str> {
    w.competicoes
        .iter()
        .find(|(_, c)| c.def.id == competicao)
        .map(|(id, _)| id)
        .ok_or("sem competicao")
}

pub(in crate::competitions) fn participantes(
    w: &World,
    competicao: &str,
) -> Result<Vec<u32>, Box<dyn std::error::Error>> {
    let def = &w.competicoes.get(id(w, competicao)?)?.def;
    def.participantes
        .iter()
        .map(|c| Ok(c.trim_start_matches('c').parse()?))
        .collect()
}

/// Encerra a fase de pontos com a classificacao `ordem` (em grupos, `ordem`
/// intercalada entre eles).
pub(in crate::competitions) fn encerrar_liga(w: &mut World, competicao: &str, ordem: &[u32]) -> R {
    let fase = FaseId {
        competicao: id(w, competicao)?,
        fase: 0,
    };
    let n_grupos = match w.fase_def(fase)? {
        StageDef::Groups(g) => usize::from(g.grupos),
        _ => 1,
    };
    let grupos: Vec<Vec<ClubId>> = (0..n_grupos)
        .map(|g| {
            let meus = ordem.iter().skip(g).step_by(n_grupos);
            meus.map(|&c| ClubId(c)).collect()
        })
        .collect();
    let mut partidas = Vec::new();
    for grupo in &grupos {
        for (i, &mandante) in grupo.iter().enumerate() {
            for &visitante in &grupo[i + 1..] {
                partidas.push(PartidaLiga {
                    mandante,
                    visitante,
                    gols_mandante: 1,
                    gols_visitante: 0,
                    vermelhos: [0; 2],
                    amarelos: [0; 2],
                });
            }
        }
    }
    let liga = Liga {
        temporada: w.season,
        clubes: ordem.iter().map(|&c| ClubId(c)).collect(),
        registro: crate::LeagueRecord {
            partidas,
            gols: Default::default(),
        },
        grupos: if n_grupos > 1 { grupos } else { Vec::new() },
        herdado: Vec::new(),
    };
    w.ligas.insert(fase, liga);
    Ok(())
}

/// Uma rodada decidida em que `confrontos[i].0` vence `confrontos[i].1`.
pub(in crate::competitions) fn encerrar_chave(
    w: &mut World,
    competicao: &str,
    fase: u16,
    confrontos: &[(u32, u32)],
) -> R {
    let fase = FaseId {
        competicao: id(w, competicao)?,
        fase,
    };
    let chave = Chave {
        temporada: w.season,
        clubes: confrontos
            .iter()
            .flat_map(|&(a, b)| [ClubId(a), ClubId(b)])
            .collect(),
        rodadas: vec![
            confrontos
                .iter()
                .map(|&(a, b)| Confronto {
                    clubes: [ClubId(a), ClubId(b)],
                    ida: MatchId(0),
                    volta: None,
                    vencedor: Some(ClubId(a)),
                })
                .collect(),
        ],
    };
    w.chaves.insert(fase, chave);
    Ok(())
}

pub(in crate::competitions) fn virar(w: &mut World) -> R {
    for comando in run_virada(w, 7)? {
        apply(w, comando)?;
    }
    Ok(())
}

/// O calendario nacional reduzido a classificacoes: A, B com playoff, C que
/// muda de formato em 2028, D, Sul-Sudeste e a Copa do Brasil que cresce.
fn nacional() -> Result<World, Box<dyn std::error::Error>> {
    let combinada = |f: Vec<EntrySource>| Some(EntrySource::Combined(f));
    let mut a = def("serie-a", 0, 20, vec![StageDef::League(liga(20))]);
    a.renovacao = combinada(vec![
        origem("serie-a", 0, 1, 16),
        origem("serie-b", 0, 1, 2),
        origem("serie-b", 1, 1, 2),
    ]);
    let playoff = StageDef::Playoff(chave(origem("serie-b", 0, 3, 6)));
    let mut b = def("serie-b", 20, 20, vec![StageDef::League(liga(20)), playoff]);
    b.renovacao = combinada(vec![
        origem("serie-a", 0, 17, 20),
        origem("serie-b", 1, 3, 4),
        origem("serie-b", 0, 7, 16),
        origem("serie-c", 0, 1, 4),
    ]);
    let mut c27 = def("serie-c-2027", 40, 24, vec![StageDef::League(liga(24))]);
    c27.serie = Some("serie-c".to_owned());
    c27.valid_until = Some(2027);
    let grupos = GroupsDef {
        liga: liga(28),
        grupos: 2,
        restricao: Default::default(),
        pareamento: Pairing::IntraGroup,
        classificacao_geral: false,
    };
    let mut c28 = def("serie-c-2028", 40, 28, vec![StageDef::Groups(grupos)]);
    c28.serie = Some("serie-c".to_owned());
    c28.valid_from = 2028;
    c28.renovacao = combinada(vec![
        origem("serie-b", 0, 17, 20),
        origem("serie-c", 0, 5, 22),
        origem("serie-d", 0, 1, 6),
    ]);
    let d = def("serie-d", 70, 14, vec![StageDef::League(liga(14))]);
    let sul = def("sul-sudeste", 130, 4, vec![StageDef::League(liga(4))]);
    let copa = |id: &str, n: u16| {
        let fase = StageDef::Knockout(chave(EntrySource::Fixed(n)));
        let mut d = def(id, 0, u32::from(n), vec![fase]);
        d.serie = Some("copa-do-brasil".to_owned());
        d
    };
    let mut copa27 = copa("copa-2027", 126);
    copa27.valid_until = Some(2027);
    let mut copa28 = copa("copa-2028", 128);
    copa28.valid_from = 2028;
    copa28.renovacao = combinada(vec![
        origem("sul-sudeste", 0, 1, 1),
        EntrySource::CbfRanking {
            from_rank: 1,
            count: 127,
            exclude_comp: None,
        },
    ]);
    mundo(vec![a, b, c27, c28, d, sul, copa27, copa28])
}

/// Encerra a temporada com cada competicao na ordem dos participantes.
fn encerrar_nacional(w: &mut World, c: &str) -> R {
    for competicao in ["serie-a", "serie-b", c, "serie-d"] {
        let ordem = participantes(w, competicao)?;
        encerrar_liga(w, competicao, &ordem)?;
    }
    // o campeao da Sul-Sudeste esta fora dos 127 primeiros do ranking
    encerrar_liga(w, "sul-sudeste", &[133, 130, 131, 132])?;
    let b = participantes(w, "serie-b")?;
    encerrar_chave(w, "serie-b", 1, &[(b[2], b[5]), (b[3], b[4])])
}

#[test]
fn a_ordem_das_sub_etapas_e_fixa() {
    use RolloverStep::*;
    assert_eq!(
        ROLLOVER_ORDER,
        [
            AcessoRebaixamento,
            RankingCbf,
            RelatoriosMetas,
            AposentadoriaRegens,
            NovasCompetitionDef,
            CompactacaoHistorico
        ]
    );
}

#[test]
fn transicoes_de_2027_a_2029() -> R {
    let mut w = nacional()?;
    encerrar_nacional(&mut w, "serie-c-2027")?;
    let a27 = participantes(&w, "serie-a")?;
    let b27 = participantes(&w, "serie-b")?;
    let comandos = run_virada(&w, 7)?;
    // na ordem das sub-etapas, que e a da chave de ordenacao
    assert!(comandos.is_sorted_by_key(Command::kind));
    virar(&mut w)?;
    assert_eq!(w.season, 2028);

    // 4 sobem e 4 caem entre A e B
    let a28 = participantes(&w, "serie-a")?;
    let b28 = participantes(&w, "serie-b")?;
    assert_eq!(a28[..16], a27[..16]);
    assert_eq!(a28[16..], b27[..4]);
    assert_eq!(b28[..4], a27[16..]);
    assert_eq!(b28.len(), 20);

    let c28 = participantes(&w, "serie-c-2028")?;
    assert_eq!(c28.len(), 28);
    let copa = participantes(&w, "copa-2028")?;
    assert_eq!(copa.len(), 128);
    assert_eq!(copa[0], 133);
    assert_eq!(copa.iter().collect::<BTreeSet<_>>().len(), 128);
    let vigente = |w: &World, c: &str, ano| -> Result<bool, Box<dyn std::error::Error>> {
        Ok(w.competicoes.get(id(w, c)?)?.def.vigente(ano))
    };
    assert!(!vigente(&w, "serie-c-2027", 2028)? && !vigente(&w, "copa-2027", 2028)?);

    // 2028 -> 2029: o mesmo formato, com 6 rebaixados da C
    let mut d = w
        .competicoes
        .get(id(&w, "serie-d")?)?
        .def
        .participantes
        .clone();
    d.rotate_left(6);
    let serie_d = id(&w, "serie-d")?;
    w.competicoes.get_mut(serie_d)?.def.participantes = d;
    encerrar_nacional(&mut w, "serie-c-2028")?;
    virar(&mut w)?;
    assert_eq!(w.season, 2029);
    let c29 = participantes(&w, "serie-c-2028")?;
    assert_eq!(c29.len(), 28);
    assert!(c28[22..].iter().all(|c| !c29.contains(c)));
    Ok(())
}

/// Frente FC: o playoff de acesso do Brasfoot (`vagasSobemPeloMataMata`),
/// como o importador o monta: o 1o sobe direto; do 2o ao 5o jogam semifinal
/// e final, e so o campeao do playoff sobe. A virada aplica os dois acessos
/// juntos, pela `renovacao`.
#[test]
fn vencedor_do_playoff_de_acesso_sobe_e_o_perdedor_fica() -> R {
    let combinada = |f: Vec<EntrySource>| Some(EntrySource::Combined(f));
    let mut elite = def("elite", 0, 4, vec![StageDef::League(liga(4))]);
    elite.renovacao = combinada(vec![
        origem("elite", 0, 1, 2),
        origem("acesso", 0, 1, 1),
        origem("acesso", 2, 1, 1),
    ]);
    let semifinal = StageDef::Playoff(chave(origem("acesso", 0, 2, 5)));
    let final_ = StageDef::Final(chave(origem("acesso", 1, 1, 2)));
    let mut acesso = def(
        "acesso",
        10,
        8,
        vec![StageDef::League(liga(8)), semifinal, final_],
    );
    acesso.renovacao = combinada(vec![
        origem("elite", 0, 3, 4),
        origem("acesso", 2, 2, 2),
        origem("acesso", 1, 3, 4),
        origem("acesso", 0, 6, 8),
    ]);
    let mut w = mundo(vec![elite, acesso])?;
    encerrar_liga(&mut w, "elite", &[0, 1, 2, 3])?;
    encerrar_liga(&mut w, "acesso", &[10, 11, 12, 13, 14, 15, 16, 17])?;
    // semifinal: o 5o elimina o 2o e o 3o elimina o 4o; na final, o 5o vence
    encerrar_chave(&mut w, "acesso", 1, &[(14, 11), (12, 13)])?;
    encerrar_chave(&mut w, "acesso", 2, &[(14, 12)])?;
    virar(&mut w)?;
    let mut elite = participantes(&w, "elite")?;
    elite.sort_unstable();
    assert_eq!(
        elite,
        [0, 1, 10, 14],
        "o lider e o campeao do playoff sobem"
    );
    let acesso = participantes(&w, "acesso")?;
    assert_eq!(acesso.len(), 8);
    for fica in [11, 12, 13, 15] {
        assert!(acesso.contains(&fica), "{fica} perdeu o playoff e fica");
    }
    assert!(acesso.contains(&2) && acesso.contains(&3));
    Ok(())
}

#[test]
fn depois_do_ultimo_formato_ele_se_repete() -> R {
    let mut antigo = def("x-2027", 0, 2, vec![StageDef::League(liga(2))]);
    antigo.serie = Some("x".to_owned());
    antigo.valid_until = Some(2028);
    let mut ultimo = antigo.clone();
    ultimo.id = "x-2029".to_owned();
    ultimo.valid_from = 2029;
    ultimo.valid_until = Some(2029);
    let defs = [antigo, ultimo];
    let escolhida = |ano| select_def(&defs, ano).map(|d| d.id.as_str());
    assert_eq!(escolhida(2026), None);
    assert_eq!(escolhida(2028), Some("x-2027"));
    assert_eq!(escolhida(2035), Some("x-2029"));

    let mut w = mundo(defs.to_vec())?;
    w.season = 2034;
    virar(&mut w)?;
    assert!(w.competicoes.get(CompetitionId(1))?.def.vigente(2035));
    assert!(!w.competicoes.get(CompetitionId(0))?.def.vigente(2035));
    Ok(())
}

/// Serie A de 20 (os 4 ultimos caem), copa decidida numa final, Supercopa e uma
/// regional que exclui continentais. O clube `cN` termina em `N + 1`.
fn continental(campeao: u32, vice: u32) -> Result<World, Box<dyn std::error::Error>> {
    let mut serie = liga(20);
    serie.zonas = vec![ZoneDef {
        from_pos: 17,
        to_pos: 20,
        label: "Z4".to_owned(),
        kind: ZoneKind::Relegation,
    }];
    let a = def("serie-a", 0, 20, vec![StageDef::League(serie)]);
    let final_ = |n| vec![StageDef::Final(chave(EntrySource::Fixed(n)))];
    let copa = def("copa", 0, 2, final_(2));
    let mut super_ = def("supercopa", 0, 2, final_(2));
    super_.renovacao = Some(EntrySource::Combined(vec![
        origem("copa", 0, 1, 1),
        origem("serie-a", 0, 1, 1),
    ]));
    let mut regional = def("regional", 100, 2, final_(2));
    regional.exclude_continental = true;
    regional.renovacao = Some(EntrySource::CbfRanking {
        from_rank: 1,
        count: 2,
        exclude_comp: None,
    });
    let mut w = mundo(vec![a, copa, super_, regional])?;
    w.calendario.continental = Some(ContinentalSlotRule {
        liga: "serie-a".to_owned(),
        fase: 0,
        libertadores_grupos: 4,
        libertadores_previa: 1,
        sul_americana: 6,
        copas: vec![ContinentalCup {
            comp_id: "copa".to_owned(),
            grupos: 1,
            previa: 1,
        }],
        reputacao_libertadores: 20,
        reputacao_sul_americana: 5,
    });
    let ordem: Vec<u32> = (0..20).collect();
    encerrar_liga(&mut w, "serie-a", &ordem)?;
    encerrar_chave(&mut w, "copa", 0, &[(campeao, vice)])?;
    Ok(w)
}

fn clubes(posicoes: &[u32]) -> Vec<ClubId> {
    posicoes.iter().map(|p| ClubId(p - 1)).collect()
}

#[test]
fn finalistas_no_g5_repassam_as_vagas() -> R {
    // campeao em 2o e vice em 5o
    let mut w = continental(1, 4)?;
    virar(&mut w)?;
    let v = &w.vagas_continentais;
    assert_eq!(v.libertadores_grupos, clubes(&[2, 1, 3, 4, 6]));
    assert_eq!(v.libertadores_previa, clubes(&[5, 7]));
    assert_eq!(v.sul_americana, clubes(&[8, 9, 10, 11, 12, 13]));
    // so calendario e reputacao
    assert_eq!(w.calendario.conmebol.len(), 13);
    assert_eq!(w.reputacao.get(&ClubId(6)), Some(&20));
    assert_eq!(w.reputacao.get(&ClubId(12)), Some(&5));
    assert_eq!(w.reputacao.get(&ClubId(13)), None);
    // a regional pula os continentais novos
    assert_eq!(participantes(&w, "regional")?, [13, 14]);
    Ok(())
}

#[test]
fn classificado_rebaixado_perde_a_vaga() -> R {
    // campeao em 18o e vice em 9o
    let mut w = continental(17, 8)?;
    virar(&mut w)?;
    let v = &w.vagas_continentais;
    assert_eq!(v.libertadores_grupos, clubes(&[1, 2, 3, 4, 5]));
    assert_eq!(v.libertadores_previa, clubes(&[9, 6]));
    assert_eq!(v.sul_americana, clubes(&[7, 8, 10, 11, 12, 13]));
    Ok(())
}

#[test]
fn supercopa_confronta_os_campeoes_ou_o_vice_na_dobradinha() -> R {
    let mut w = continental(4, 8)?;
    virar(&mut w)?;
    assert_eq!(participantes(&w, "supercopa")?, [4, 0]);
    let mut w = continental(0, 8)?;
    virar(&mut w)?;
    assert_eq!(participantes(&w, "supercopa")?, [0, 1]);
    Ok(())
}

#[test]
fn competicao_pendente_recusa_a_virada_e_o_dia() -> R {
    let mut w = continental(1, 4)?;
    // a final sem vencedor
    for chave in w.chaves.values_mut() {
        chave.rodadas[0][0].vencedor = None;
    }
    let antes = w.clone();
    let recusa = RolloverError::CompetitionNotFinished {
        competicao: "copa".to_owned(),
    };
    assert_eq!(run_virada(&w, 7), Err(recusa.clone()));
    let virada = Virada { seed: 7 };
    let hoje = Date::new(2027, 12, 31)?;
    w.data = hoje;
    w.calendario.virada = Some(uaifoot_rules::DiaDoAno { mes: 12, dia: 31 });
    assert_eq!(
        run_day(&mut w, &[&virada]),
        Err(CoreError::Rollover(recusa))
    );
    assert_eq!((w.season, w.data), (antes.season, hoje));
    Ok(())
}

#[test]
fn vaga_sem_origem_recusa_a_virada() -> R {
    let mut w = continental(1, 4)?;
    let supercopa = id(&w, "supercopa")?;
    w.competicoes.get_mut(supercopa)?.def.renovacao = Some(EntrySource::Combined(vec![
        origem("copa", 3, 1, 1),
        origem("serie-a", 0, 1, 1),
    ]));
    assert!(matches!(
        run_virada(&w, 7),
        Err(RolloverError::UnresolvedEntry { competicao, .. }) if competicao == "supercopa"
    ));
    Ok(())
}

/// O contrato ativo do `coach` com o clube `0`, de confianca `20`.
fn contratar(w: &mut World) -> Result<ContractId, Box<dyn std::error::Error>> {
    contratar_em(w, 0, |_| {})
}

fn contratar_em(
    w: &mut World,
    clube: u32,
    ajustar: impl FnOnce(&mut crate::Contract),
) -> Result<ContractId, Box<dyn std::error::Error>> {
    use crate::{BoardPressureState, CoachId, Contract, Money};
    let id = ContractId(0);
    let mut contrato = Contract {
        id,
        coach_id: CoachId(0),
        employer: EmployerKind::Clube(ClubId(clube)),
        start_date: w.data,
        end_date: w.data.add_days(730)?,
        salary: Money(1),
        club_buyout: Money(1),
        coach_buyout: Money(1),
        goal_bonus: Money(0),
        transfer_budget: Money(0),
        autonomy: 50,
        exclusive_to_club: false,
        board_confidence: 20,
        fan_confidence: 20,
        pressure: BoardPressureState::Alert {
            min_points: 4,
            games_remaining: 3,
        },
        severance_due: Money(0),
        exit_clause: false,
        buyout_charged: Money(0),
    };
    ajustar(&mut contrato);
    w.contratos.insert(id, contrato)?;
    Ok(id)
}

#[test]
fn a_virada_avalia_o_tecnico_empregado_e_reinicia_a_confianca() -> R {
    let mut w = continental(0, 8)?;
    let contrato = contratar(&mut w)?;
    let temporada = w.season;
    virar(&mut w)?;
    let r = w
        .relatorios_temporada
        .get(&CoachId(0))
        .ok_or("sem relatorio")?;
    assert_eq!((r.season_year, r.club_id), (temporada, ClubId(0)));
    assert!(r.grade_tenths >= 90 && r.goal_achieved && r.renewal_willingness);
    assert!(r.comments.contains(&BoardCommentCode::Campeao));
    let c = w.contratos.get(contrato)?;
    assert!(c.board_confidence > 20);
    assert_eq!(c.pressure, BoardPressureState::Normal);
    // a avaliacao e deterministica
    let mut outro = continental(0, 8)?;
    contratar(&mut outro)?;
    virar(&mut outro)?;
    assert_eq!(outro.relatorios_temporada, w.relatorios_temporada);
    Ok(())
}

#[test]
fn tecnico_desempregado_nao_gera_relatorio() -> R {
    let mut w = continental(0, 8)?;
    virar(&mut w)?;
    assert!(w.relatorios_temporada.is_empty());
    Ok(())
}

#[test]
fn o_relatorio_sai_depois_do_ranking_e_antes_da_aposentadoria() -> R {
    let mut w = continental(0, 8)?;
    contratar(&mut w)?;
    let cmds = run_virada(&w, 7)?;
    let pos = |f: fn(&Command) -> bool| cmds.iter().position(f);
    let ranking = pos(|c| matches!(c, Command::SetContinentalSlots(_)));
    let relatorio = pos(|c| matches!(c, Command::RegistrarRelatorioTemporada { .. }));
    let arquivo = pos(|c| matches!(c, Command::ArquivarTemporada(_)));
    assert!(ranking.is_some() && relatorio.is_some() && arquivo.is_some());
    assert!(
        ranking < relatorio && relatorio < arquivo,
        "{ranking:?} {relatorio:?} {arquivo:?}"
    );
    Ok(())
}

fn emitidos(cmds: &[Command]) -> usize {
    cmds.iter()
        .filter(|c| {
            matches!(
                c,
                Command::RegistrarRelatorioTemporada { .. }
                    | Command::DefinirConfiancaDiretoria { .. }
            )
        })
        .count()
}

#[test]
fn contrato_vencido_futuro_ou_de_selecao_nao_e_avaliado() -> R {
    let ajustes: [fn(&mut crate::Contract, Date); 3] = [
        |c, hoje| c.end_date = hoje,
        |c, hoje| c.start_date = hoje.add_days(1).unwrap_or(hoje),
        |c, _| c.employer = EmployerKind::Selecao(crate::NationId(0)),
    ];
    for ajuste in ajustes {
        let mut w = continental(0, 8)?;
        let hoje = w.data;
        contratar_em(&mut w, 0, |c| ajuste(c, hoje))?;
        assert_eq!(emitidos(&run_virada(&w, 7)?), 0);
        virar(&mut w)?;
        assert!(w.relatorios_temporada.is_empty());
        assert_eq!(w.contratos.get(ContractId(0))?.board_confidence, 20);
    }
    Ok(())
}

#[test]
fn meio_de_tabela_nao_cumpre_a_meta_e_afrouxa_a_proxima() -> R {
    let mut w = continental(0, 8)?;
    // o clube 12 termina em 13o; a meta da elite e o 8o
    contratar_em(&mut w, 12, |_| {})?;
    virar(&mut w)?;
    let r = &w.relatorios_temporada[&CoachId(0)];
    assert!(!r.goal_achieved && !r.renewal_willingness);
    assert!(r.comments.contains(&BoardCommentCode::MetaNaoCumprida));
    assert!(!r.comments.contains(&BoardCommentCode::Campeao));
    assert!(r.grade_tenths < 60, "{}", r.grade_tenths);
    assert!(r.next_season_goal.posicao >= 8);
    Ok(())
}

#[test]
fn a_meta_do_relatorio_anterior_vale_na_virada_seguinte() -> R {
    use crate::{ClubGoal, SeasonReport};
    let anterior = |club_id| SeasonReport {
        season_year: 2026,
        club_id,
        grade_tenths: 50,
        goal_achieved: true,
        comments: Vec::new(),
        next_season_goal: ClubGoal { posicao: 3 },
        renewal_willingness: true,
    };
    // o clube 4 termina em 5o: cumpre a meta da faixa (8o), nao a herdada (3o)
    let mut w = continental(0, 8)?;
    contratar_em(&mut w, 4, |_| {})?;
    w.relatorios_temporada
        .insert(CoachId(0), anterior(ClubId(4)));
    virar(&mut w)?;
    assert!(!w.relatorios_temporada[&CoachId(0)].goal_achieved);
    // relatorio de outro clube nao vale
    let mut w = continental(0, 8)?;
    contratar_em(&mut w, 4, |_| {})?;
    w.relatorios_temporada
        .insert(CoachId(0), anterior(ClubId(9)));
    virar(&mut w)?;
    assert!(w.relatorios_temporada[&CoachId(0)].goal_achieved);
    Ok(())
}

#[test]
fn divisao_sem_classificacao_final_nao_gera_relatorio() -> R {
    let mut w = continental(0, 8)?;
    contratar(&mut w)?;
    w.ligas.clear();
    let ctx = Contexto::new(&w, 7, None)?;
    assert!(relatorios_metas(&ctx)?.is_empty());
    Ok(())
}

fn pendente(competicao: &str) -> Result<Vec<Command>, RolloverError> {
    Err(RolloverError::CompetitionNotFinished {
        competicao: competicao.to_owned(),
    })
}

#[test]
fn jogo_de_liga_pendente_recusa_mesmo_sem_quem_dependa_dela() -> R {
    let mut w = continental(1, 4)?;
    let regional = id(&w, "regional")?;
    w.competicoes.get_mut(regional)?.def.fases = vec![StageDef::League(liga(2))];
    let jogo = Fixture {
        data: Date::new(2027, 12, 1)?,
        mandante: ClubId(100),
        visitante: ClubId(101),
        tipo: TipoPartida::Liga,
        regras: "padrao".to_owned(),
        fase: Some(FaseId {
            competicao: regional,
            fase: 0,
        }),
        resultado: None,
        notas: Vec::new(),
        publico: 0,
    };
    w.partidas.insert(MatchId(0), jogo)?;
    assert_eq!(run_virada(&w, 7), pendente("regional"));
    Ok(())
}

#[test]
fn chave_com_rodada_por_sortear_recusa() -> R {
    let fases = vec![StageDef::Knockout(chave(EntrySource::Fixed(4)))];
    let mut w = mundo(vec![def("taca", 0, 4, fases)])?;
    encerrar_chave(&mut w, "taca", 0, &[(0, 3), (1, 2)])?;
    assert_eq!(run_virada(&w, 7), pendente("taca"));
    Ok(())
}

#[test]
fn a_reputacao_acumula_entre_concessoes() -> R {
    let mut w = continental(1, 4)?;
    virar(&mut w)?;
    // o campeao da copa volta, agora so na Sul-Americana
    let vagas = VagasContinentais {
        sul_americana: vec![ClubId(1)],
        ..Default::default()
    };
    apply(&mut w, Command::SetContinentalSlots(vagas))?;
    assert_eq!(w.reputacao.get(&ClubId(1)), Some(&25));
    Ok(())
}

#[test]
fn a_exclusao_do_ranking_aceita_o_id_da_serie() -> R {
    let fases = || vec![StageDef::League(liga(2))];
    let mut estadual = def("estadual-2027", 0, 2, fases());
    estadual.serie = Some("estadual".to_owned());
    let mut alvo = def("alvo", 10, 2, fases());
    alvo.renovacao = Some(EntrySource::CbfRanking {
        from_rank: 1,
        count: 2,
        exclude_comp: Some("estadual".to_owned()),
    });
    let mut w = mundo(vec![estadual, alvo])?;
    virar(&mut w)?;
    assert_eq!(participantes(&w, "alvo")?, [2, 3]);
    Ok(())
}

#[test]
fn apply_recusa_comandos_invalidos_da_virada() -> R {
    let mut w = mundo(vec![def("x", 0, 2, vec![StageDef::League(liga(2))])])?;
    w.clubes.get_mut(ClubId(5))?.origem = None;
    let competicao = CompetitionId(0);
    let participantes = |ids: &[u32]| Command::SetSeasonParticipants {
        competicao,
        participantes: ids.iter().map(|&c| ClubId(c)).collect(),
    };
    let antes = w.clone();
    for comando in [
        participantes(&[0, 0]),
        participantes(&[0, 5]),
        participantes(&[0, 1, 2]),
        Command::ActivateCompetitionDef {
            competicao,
            temporada: 2026,
        },
        Command::AdvanceSeason { temporada: 2029 },
    ] {
        assert!(
            matches!(
                apply(&mut w, comando.clone()),
                Err(CoreError::InvalidCompetition { .. })
            ),
            "{comando:?}"
        );
        assert_eq!(w, antes, "{comando:?}");
    }
    Ok(())
}

#[test]
fn a_renewal_shorter_than_a_participant_slice_is_refused() -> R {
    let mut fase = liga(4);
    fase.entrada = EntrySource::Participants {
        from_pos: 1,
        to_pos: 4,
    };
    let mut w = mundo(vec![def("copa", 0, 4, vec![StageDef::League(fase)])])?;
    let competicao = id(&w, "copa")?;
    let definir = |n: u32| Command::SetSeasonParticipants {
        competicao,
        participantes: (10..10 + n).map(ClubId).collect(),
    };
    assert!(matches!(
        apply(&mut w, definir(3)),
        Err(CoreError::InvalidCompetition { .. })
    ));
    assert_eq!(participantes(&w, "copa")?, [0, 1, 2, 3]);
    apply(&mut w, definir(4))?;
    assert_eq!(participantes(&w, "copa")?, [10, 11, 12, 13]);
    Ok(())
}

/// Stories 13.5 e 14.3: no dia seguinte à virada, o campeão de cada torneio
/// internacional (a Recopa conta, a copa nacional não) e o clube do artilheiro
/// recebem o prêmio no caixa.
#[test]
fn titulos_internacionais_e_artilharia_pagam_premio() -> R {
    use crate::gestao::financas::{Categoria, FinancasClube, regras};
    let continental = EntrySource::ContinentalQualifiers {
        from_pos: 1,
        to_pos: 2,
    };
    let lib = def("lib", 0, 2, vec![StageDef::Final(chave(continental))]);
    let mut recopa = def(
        "recopa",
        2,
        2,
        vec![StageDef::Final(chave(EntrySource::Fixed(2)))],
    );
    recopa.renovacao = Some(origem("lib", 0, 1, 2));
    let copa = def(
        "copa",
        4,
        2,
        vec![StageDef::Final(chave(EntrySource::Fixed(2)))],
    );
    let mut w = mundo(vec![lib.clone(), recopa.clone(), copa.clone()])?;
    assert!(internacional(&w, &lib) && internacional(&w, &recopa));
    assert!(!internacional(&w, &copa));
    w.calendario.virada = Some(uaifoot_rules::DiaDoAno { mes: 12, dia: 31 });
    encerrar_chave(&mut w, "lib", 0, &[(0, 1)])?;
    encerrar_chave(&mut w, "recopa", 0, &[(3, 2)])?;
    encerrar_chave(&mut w, "copa", 0, &[(4, 5)])?;
    // o titulo continental vai ao ranking do tecnico do campeao
    let tecnico = w.clubes.get(ClubId(0))?.tecnico;
    w.tecnicos.insert(
        tecnico,
        crate::Coach {
            origem: None,
            nome: crate::NameId(0),
            pais: crate::NationId(0),
            tatica: 10,
            controle: crate::Controle::Ia,
            ficha: None,
            reputacao: 0,
            objetivo_selecao: None,
            fidelidade: 10_000,
            salario_mercado: Default::default(),
            ranking: Default::default(),
        },
    )?;
    // o ranking do tecnico conta a Libertadores e a Recopa, nao a copa
    let titulos = titulos_continentais(&Contexto::new(&w, 7, None)?)?;
    let creditos = titulos
        .iter()
        .filter(|c| matches!(c, Command::CreditarTitulo { .. }))
        .count();
    assert_eq!(creditos, 2);
    virar(&mut w)?;
    for c in [0, 3, 4, 6] {
        w.gestao
            .financas
            .insert(ClubId(c), FinancasClube::novo(crate::Money::ZERO));
    }
    w.premiacoes.historico.push(crate::Premio {
        temporada: 2027,
        mes: 0,
        tipo: crate::TipoPremio::Artilheiro(id(&w, "copa")?),
        vencedor: crate::Premiado::Clube(ClubId(6)),
        vinculo: None,
        metrica: 9,
    });
    w.data = Date::new(2028, 1, 1)?;
    for comando in (crate::gestao::financas::Financas { seed: 0 }).run(&w) {
        apply(&mut w, comando)?;
    }
    let r = regras(&w);
    let premio = |c| {
        w.gestao.financas[&ClubId(c)]
            .mes
            .get(&Categoria::Premiacao)
            .map_or(0, |m| m.0)
    };
    // "lib" não está na tabela: vale o prêmio internacional; a Recopa tem o seu
    assert_eq!(premio(0), r.premio_titulo_internacional);
    assert_eq!(premio(3), r.premio_titulo["recopa"]);
    assert_ne!(r.premio_titulo["recopa"], r.premio_titulo_internacional);
    assert_eq!(premio(4), 0);
    assert_eq!(premio(6), r.premio_artilharia);
    // story 10.8: a diretoria fixou o orçamento; compra gasta e venda repõe
    // (o caixa era zero antes do prêmio: verba zero)
    let f = w.gestao.financas.get_mut(&ClubId(0)).ok_or("sem caixa")?;
    assert_eq!(f.orcamento.map(|o| o.verba.0), Some(0));
    f.lancar(Categoria::Vendas, crate::Money(7))?;
    assert_eq!(f.orcamento.map(|o| o.verba.0), Some(7));
    f.lancar(Categoria::Compras, crate::Money(-10))?;
    assert_eq!(f.orcamento.map(|o| o.verba.0), Some(0));
    // fora do dia seguinte à virada, nada
    w.data = Date::new(2028, 1, 2)?;
    assert!(
        crate::gestao::financas::Financas { seed: 0 }
            .run(&w)
            .iter()
            .all(|c| !matches!(c, Command::Gestao(_)))
    );
    Ok(())
}

/// `relatorios_metas` antes do perf item 7 (Fase 4): `forca_do_clube` de cada
/// clube da tabela para cada contrato, em serie. So para comparar.
fn relatorios_metas_antigo(ctx: &Contexto) -> Result<Vec<Command>, RolloverError> {
    let world = ctx.world;
    let falha = |e: CoreError| sem_origem("relatorios", e);
    let r = &world.regras_carreira().map_err(falha)?.clone();
    let mut commands = Vec::new();
    for (id, c) in world.contratos.iter() {
        let EmployerKind::Clube(clube) = c.employer else {
            continue;
        };
        if c.start_date > world.data || c.end_date <= world.data {
            continue;
        }
        let Some(origem) = world.clubes.get(clube).ok().and_then(|k| k.origem.as_ref()) else {
            continue;
        };
        // a melhor divisao decide; sem classificacao dela ainda, sem relatorio
        let melhor = agendadas(world)
            .filter(|(_, d)| {
                d.vigente(ctx.atual) && d.participantes.iter().any(|p| p == origem.as_str())
            })
            .filter_map(|(comp, def)| {
                let divisao = crate::career::offers::divisao_da_competicao(def, &r.ofertas)
                    .or_else(|| def.estado.as_ref().map(|_| r.ofertas.divisao_estadual))?;
                Some((divisao, comp))
            })
            .min_by_key(|&(d, comp)| (d, comp));
        let Some((divisao, comp)) = melhor else {
            continue;
        };
        let Some(ordem) =
            classificacao_da_competicao(world, ctx.seed, comp, ctx.atual).map_err(falha)?
        else {
            continue;
        };
        let Some(posicao) = ordem.iter().position(|&k| k == clube) else {
            continue;
        };
        let forca = |k| forca_do_clube(world, k);
        let propria = forca(clube);
        let esperada = 1 + ordem.iter().filter(|&&k| forca(k) > propria).count();
        // K5: a meta gravada no inicio da temporada (a que o Inicio mostrou)
        // vale; senao, a que o relatorio anterior deste clube deixou ou a da faixa
        let gravada = (Some(c.coach_id) == world.tecnico_do_usuario())
            .then(|| crate::career::metas::meta_gravada(world, ctx.atual, clube, comp))
            .flatten();
        let meta = match (gravada, world.relatorios_temporada.get(&c.coach_id)) {
            (Some(m), _) => m,
            (None, Some(anterior)) if anterior.club_id == clube => {
                anterior.next_season_goal.posicao
            }
            _ => faixa(&r.ofertas, divisao).map_or(1, |f| f.meta_posicao),
        };
        let desempenho = Desempenho {
            posicao: u16::try_from(posicao + 1).unwrap_or(u16::MAX),
            clubes: u16::try_from(ordem.len()).unwrap_or(u16::MAX),
            esperada: u16::try_from(esperada).unwrap_or(u16::MAX),
            meta,
        };
        let mut relatorio = avaliar(&r.confianca.avaliacao, ctx.atual, clube, &desempenho);
        // story 10.9: finanças e base pesam na nota
        let (ajuste, comentarios) = crate::gestao::financas::ajuste_da_nota(world, clube);
        let nota = (i32::from(relatorio.grade_tenths) + ajuste).clamp(0, 100);
        relatorio.grade_tenths = u8::try_from(nota).unwrap_or(0);
        relatorio.renewal_willingness =
            relatorio.grade_tenths >= r.confianca.avaliacao.nota_renovacao;
        relatorio.comments.extend(comentarios);
        commands.extend(comandos_do_contrato(&r.confianca, id, c, relatorio));
    }
    Ok(commands)
}

/// Perf item 7: a forca dos clubes calculada uma vez e em paralelo da os
/// mesmos relatorios da versao antiga, com varios contratos em clubes de
/// colocacoes diferentes (e dois no mesmo clube).
#[test]
fn relatorios_iguais_aos_antigos() -> R {
    let mut w = continental(0, 8)?;
    contratar_em(&mut w, 0, |_| {})?;
    let base = *w.contratos.get(ContractId(0))?;
    for (i, clube) in [4u32, 12, 7, 0, 15].into_iter().enumerate() {
        let id = ContractId(u32::try_from(i).unwrap_or(0) + 1);
        let mut c = base;
        c.id = id;
        c.coach_id = CoachId(id.0);
        c.employer = EmployerKind::Clube(ClubId(clube));
        w.contratos.insert(id, c)?;
    }
    let ctx = Contexto::new(&w, 7, None)?;
    let novo = relatorios_metas(&ctx)?;
    assert_eq!(emitidos(&novo), 12);
    assert_eq!(novo, relatorios_metas_antigo(&ctx)?);
    #[cfg(feature = "parallel")]
    for n in [1, 8] {
        assert_eq!(
            crate::parallel::com_threads(n, || relatorios_metas(&ctx))??,
            novo,
            "{n} threads"
        );
    }
    Ok(())
}

use std::collections::BTreeSet;

use uaifoot_rules::{
    Attribute, Celula, FaixaSegundos, Familiarity, Formation, FormationId, LawsDef, PlayerRulesDef,
    Position, RegrasCarreira, RegrasClube, RegrasJogador, RegrasTatica, RuleSet, SubstitutionRules,
    TiebreakRules, TimeCountRules, VarConfig,
};

use super::minute::disputa;
use super::*;
use crate::Instrucao;
use crate::Sampling;
use crate::escalar_automatico;
use crate::{
    Attributes, Club, ClubId, CoachId, Cores, Date, Fixture, GoalkeeperAttrs, IdCounters, MatchId,
    MentalAttrs, NameTable, NationId, PhysicalAttrs, Player, PlayerId, PlayerState, StadiumId,
    TechnicalAttrs, TipoPartida,
};

type TestResult = Result<(), CoreError>;

fn faixa(min: u16, max: u16) -> FaixaSegundos {
    FaixaSegundos { min, max }
}

/// A grade do pack ficticio e o 4-3-3, com todos os pesos neutros.
fn tatica() -> RegrasTatica {
    use Position::{Ala, Ca, Ld, Le, Mc, Mei, Pd, Pe, Vol, Zag};
    let celulas = [
        (1, 1),
        (3, 1),
        (4, 1),
        (0, 1),
        (2, 2),
        (1, 3),
        (2, 4),
        (4, 5),
        (0, 5),
        (2, 5),
    ];
    RegrasTatica {
        grade: vec![
            vec![Le, Zag, Zag, Zag, Ld],
            vec![Le, Zag, Zag, Zag, Ld],
            vec![Ala, Vol, Vol, Vol, Ala],
            vec![Ala, Mc, Mc, Mc, Ala],
            vec![Pe, Mei, Mei, Mei, Pd],
            vec![Pe, Ca, Ca, Ca, Pd],
        ],
        formacoes: vec![Formation {
            id: FormationId("4-3-3".to_owned()),
            celulas: celulas.map(|(col, row)| Celula { col, row }).to_vec(),
        }],
        condicao_rodizio: 70,
        ..Default::default()
    }
}

/// As Leis do pack ficticio.
fn regras() -> RuleSet {
    RuleSet {
        id: "padrao".to_owned(),
        tatica: tatica(),
        jogadores: RegrasJogador {
            idade_maxima_junior: 20,
        },
        carreira: RegrasCarreira {
            confianca_inicial: 60,
            reputacao_inicial: uaifoot_rules::ReputacaoInicialRules {
                idade_minima: 18,
                idade_maxima: 80,
                soma_atributos: 30,
                base: 500,
                passado: uaifoot_rules::PesosPassado {
                    amador: 200,
                    profissional: 600,
                    internacional: 1200,
                },
                licenca: uaifoot_rules::PesosLicenca {
                    c: 0,
                    b: 300,
                    a: 700,
                    pro: 1200,
                },
                atributos: uaifoot_rules::PesosAtributos {
                    tatica: 60,
                    leitura_de_jogo: 50,
                    motivacao: 40,
                    gestao_de_elenco: 40,
                    desenvolvimento: 30,
                    negociacao: 30,
                },
            },
            ranking_cbf: None,
            ofertas: Default::default(),
            confianca: Default::default(),
            ia: Default::default(),
            ranking_tecnicos: Default::default(),
            selecao: Default::default(),
            licenca: Default::default(),
            evolucao: Default::default(),
            premios: Default::default(),
            candidatura: Default::default(),
            cursos: Default::default(),
        },
        clubes: RegrasClube {
            estrangeiros_por_partida: 5,
            classico: Default::default(),
            estadio: Default::default(),
            patrocinio: Default::default(),
            peneira: Default::default(),
        },
        leis: LawsDef {
            jogadores_em_campo: 11,
            min_jogadores_em_campo: 7,
            amarelos_suspensao: 3,
            substituicoes: SubstitutionRules {
                trocas_oficiais: 5,
                paradas_oficiais: 3,
                intervalo_conta_parada: false,
                prorrogacao_trocas_extra: 1,
                prorrogacao_paradas_extra: 1,
                trocas_amistoso_selecao: 8,
                trocas_amistoso_selecao_com_acordo: 11,
            },
            contagens: TimeCountRules {
                reposicao_s: 5,
                goleiro_maos_s: 8,
                saida_troca_s: 10,
                minutos_fora_atendimento: 1,
            },
            desempate: TiebreakRules {
                prorrogacao_minutos: 15,
                penaltis_cobrancas: 5,
            },
            var: VarConfig {
                lances_revisaveis: Default::default(),
                erro_claro_bps: 10_000,
                checagem_silenciosa_s: faixa(1, 3),
                correcao_factual_s: faixa(20, 60),
                semiautomatico_s: faixa(10, 15),
                monitor_s: faixa(61, 180),
                escanteio_s: faixa(5, 9),
            },
        },
        notas: uaifoot_rules::RatingTableDef::default(),
        dificuldade: uaifoot_rules::Dificuldade::default(),
        mercado: Default::default(),
        financas: Default::default(),
    }
}

/// Dois clubes de 11 jogadores identicos e quatro partidas hoje.
pub(crate) fn world() -> Result<World, CoreError> {
    let data = Date::new(2027, 1, 16)?;
    let mut nomes = NameTable::default();
    let nome = nomes.intern("x")?;
    let atributos = Attributes {
        tecnicos: TechnicalAttrs {
            finalizacao: 60,
            passe: 60,
            drible: 60,
            cruzamento: 60,
            desarme: 60,
            cabeceio: 60,
        },
        fisicos: PhysicalAttrs {
            velocidade: 60,
            resistencia: 60,
            forca: 60,
        },
        mentais: MentalAttrs {
            posicionamento: 60,
            decisao: 60,
            lideranca: 60,
            temperamento: 60,
        },
        goleiro: GoalkeeperAttrs {
            reflexo: 60,
            posicionamento: 60,
            saida_do_gol: 60,
        },
    };
    let pesos = Position::ALL
        .into_iter()
        .map(|p| (p, [(Attribute::Passe, 10_000)].into()))
        .collect();
    let mut world = World {
        data,
        nomes,
        regras: [("padrao".to_owned(), regras())].into(),
        regras_jogadores: PlayerRulesDef {
            pesos,
            ..Default::default()
        },
        competicoes: Default::default(),
        calendario: Default::default(),
        selecoes: Default::default(),
        estadios: Default::default(),
        clubes: Default::default(),
        jogadores: Default::default(),
        tecnicos: Default::default(),
        arbitros: Default::default(),
        partidas: Default::default(),
        ligas: Default::default(),
        chaves: Default::default(),
        ids: IdCounters::default(),
        inbox: Default::default(),
        pos_jogo: Vec::new(),
        comandos_do_usuario: Vec::new(),
        opcoes: Default::default(),
        dias_desde_autosave: 0,
        season: 2027,
        vagas_continentais: Default::default(),
        reputacao: Default::default(),
        historico: Default::default(),
        eventos: Default::default(),
        eventos_anterior: Default::default(),
        contratos: Default::default(),
        modo: crate::ModoJogo::Carreira,
        data_inicial: data,
        relatorios_temporada: Default::default(),
        delegacoes: Default::default(),
        convocacoes: Default::default(),
        dia_aberto: None,
        patrimonio: Default::default(),
        recordes: Default::default(),
        clubes_estrangeiros: Default::default(),
        premiacoes: Default::default(),
        historico_carreira: Default::default(),
        gestao: Default::default(),
        mercado: Default::default(),
        recorte: Default::default(),
        indices: Default::default(),
        agendas: Default::default(),
    };
    for club in 0..8 {
        let elenco: Vec<PlayerId> = (0..11).map(|n| PlayerId(club * 11 + n)).collect();
        for &id in &elenco {
            let player = Player {
                origem: None,
                nome,
                pais: NationId(0),
                nascimento: data,
                atributos,
                potencial: 60,
                caracteristicas: Vec::new(),
                posicoes: [(Position::Mc, Familiarity::Natural)].into(),
                estado: PlayerState {
                    moral: 50,
                    condicao: 100,
                    forma: 50,
                    lesao: 0,
                    suspensao: 0,
                    amarelos: 0,
                    lesao_desde: None,
                    suspensao_desde: None,
                    craque_bicho_dobrado: false,
                    atuou_no_dia: None,
                },
                notas_temporada: crate::SeasonRatingStats::default(),
                no_exterior: false,
                aposentado: false,
            };
            world.jogadores.insert(id, player)?;
        }
        let clube = Club {
            origem: None,
            nome,
            pais: NationId(0),
            estadio: StadiumId(0),
            cores: Cores {
                primaria: String::new(),
                secundaria: String::new(),
            },
            uniformes: Vec::new(),
            tecnico: CoachId(0),
            profissionais: elenco,
            juniores: Vec::new(),
            escalacao: None,
            numeracao: Default::default(),
            estado: None,
            regiao: None,
            fator_publico_bps: 0,
            selecao: None,
            rivais: Vec::new(),
        };
        world.clubes.insert(ClubId(club), clube)?;
    }
    for n in 0..4 {
        let fixture = Fixture {
            data,
            mandante: ClubId(2 * n),
            visitante: ClubId(2 * n + 1),
            tipo: TipoPartida::Amistoso,
            regras: "padrao".to_owned(),
            fase: None,
            resultado: None,
            notas: Vec::new(),
            publico: 0,
        };
        world.partidas.insert(MatchId(n), fixture)?;
    }
    Ok(world)
}

pub(crate) fn input(world: &World) -> Result<MatchInput, CoreError> {
    let leis = world.conjunto("padrao")?;
    Ok(MatchInput {
        partida: MatchId(0),
        data: world.data,
        tipo: TipoPartida::Amistoso,
        mandante: escalar_automatico(world, ClubId(0), leis)?,
        visitante: escalar_automatico(world, ClubId(1), leis)?,
        caos: 50,
        regras: "padrao".to_owned(),
        limite_trocas: LimiteTrocas::Oficial,
        arbitro: None,
        competicao: None,
        tiebreak: TiebreakMode::None,
        prior_aggregate: None,
        campo_neutro: false,
    })
}

#[test]
fn step_minute_walks_both_halves_with_stoppage_time() -> TestResult {
    let world = world()?;
    let input = input(&world)?;
    for seed in 0..50 {
        let mut state = MatchState::new(&world, &input, seed)?;
        let [first, second, ..] = state.acrescimos;
        assert!((1..=6).contains(&first) && (1..=6).contains(&second));
        let mut minutes = 0;
        while state.fase != MatchPhase::Encerrada {
            step_minute(&world, &mut state, seed)?;
            minutes += 1;
        }
        // os minutos e o passo do intervalo
        assert_eq!(minutes, 91 + u16::from(first) + u16::from(second));
        assert!(step_minute(&world, &mut state, seed)?.is_empty());
    }
    Ok(())
}

#[test]
fn second_half_does_not_depend_on_first_half_stoppage() -> TestResult {
    let world = world()?;
    let input = input(&world)?;
    let second_half = |stoppage| -> Result<Vec<GameEventKind>, CoreError> {
        let mut state = MatchState::new(&world, &input, 7)?;
        let inicio = state.clone();
        state.acrescimos[0] = stoppage;
        while state.fase == MatchPhase::PrimeiroTempo {
            step_minute(&world, &mut state, 7)?;
        }
        // sem os cartoes, lesoes e minutos do primeiro tempo: so os streams
        state.times = inicio.times;
        state.atuacoes = inicio.atuacoes;
        let mut events = Vec::new();
        while state.fase != MatchPhase::Encerrada {
            events.extend(step_minute(&world, &mut state, 7)?);
        }
        Ok(events)
    };
    assert_eq!(second_half(1)?, second_half(6)?);
    Ok(())
}

#[test]
fn invalid_lineups_fail_before_kickoff() -> TestResult {
    let mut world = world()?;
    let good = input(&world)?;
    let refused = |world: &World, input: &MatchInput| {
        matches!(
            MatchState::new(world, input, 1),
            Err(CoreError::InvalidLineup { .. })
        )
    };
    let mut short = good.clone();
    short.mandante.titulares.pop();
    let mut repeated = good.clone();
    repeated.mandante.titulares[1].1 = repeated.mandante.titulares[0].1;
    let mut foreign = good.clone();
    foreign.mandante.titulares[1] = good.visitante.titulares[1];
    let mut keepers = good.clone();
    keepers.mandante.titulares[1].0 = Position::Gol;
    for bad in [short, repeated, foreign, keepers] {
        assert!(refused(&world, &bad), "{bad:?}");
    }
    let mut banco = good.clone();
    banco.mandante.reservas = vec![good.mandante.titulares[1].1];
    assert!(refused(&world, &banco));
    let mut regras = good.clone();
    regras.regras = "nao-existe".to_owned();
    assert_eq!(
        MatchState::new(&world, &regras, 1),
        Err(CoreError::UnknownRuleSet("nao-existe".to_owned()))
    );
    world.jogadores.get_mut(PlayerId(0))?.estado.suspensao = 1;
    assert!(refused(&world, &good));
    // sem outro apto, o time entra incompleto
    let mut dez = good.clone();
    dez.mandante = escalar_automatico(&world, ClubId(0), world.conjunto("padrao")?)?;
    assert_eq!(dez.mandante.titulares.len(), 10);
    MatchState::new(&world, &dez, 1)?;
    // uma suspensao que so vale amanha nao barra hoje
    world.jogadores.get_mut(PlayerId(0))?.estado.suspensao_desde = Some(world.data.add_days(1)?);
    MatchState::new(&world, &good, 1)?;
    Ok(())
}

#[test]
fn chaos_scales_the_day_factor_and_the_underdog_bonus() {
    assert_eq!([0, 50, 100].map(amplitude_dia_bps), [500, 1_000, 1_800]);
    assert_eq!(
        [0, 50, 100].map(|c| bonus_jogo_da_vida_bps(c, TipoPartida::Amistoso)),
        [200, 400, 600]
    );
    for big in [TipoPartida::Copa, TipoPartida::Classico] {
        assert_eq!(bonus_jogo_da_vida_bps(50, big), 600);
    }
}

/// Inscreve `quantos` reservas identicos (o primeiro, goleiro) no clube.
pub(crate) fn com_banco(world: &mut World, clube: ClubId, quantos: u32) -> TestResult {
    let modelo = world.jogadores.get(PlayerId(0))?.clone();
    for n in 0..quantos {
        let id = PlayerId(1_000 + clube.0 * 100 + n);
        let mut player = modelo.clone();
        if n == 0 {
            player.posicoes = [(Position::Gol, Familiarity::Natural)].into();
        }
        world.jogadores.insert(id, player)?;
        world.clubes.get_mut(clube)?.profissionais.push(id);
    }
    Ok(())
}

/// Os titulares naturais do 4-3-3 do fixture, na ordem dos IDs de cada clube.
pub(crate) const XI: [Position; 11] = [
    Position::Gol,
    Position::Zag,
    Position::Zag,
    Position::Ld,
    Position::Le,
    Position::Vol,
    Position::Mc,
    Position::Mei,
    Position::Pd,
    Position::Pe,
    Position::Ca,
];

/// O mundo de teste com a matriz de posicoes do pack mini (perdas e
/// emergencia; os pesos continuam so Passe) e os 11 de cada clube naturais
/// do 4-3-3 na ordem de [`XI`].
pub(crate) fn mundo_posicional() -> Result<World, CoreError> {
    let mut world = world()?;
    let mini: PlayerRulesDef =
        ron::from_str(include_str!("../../../../data/mini/regras/jogadores.ron"))
            .map_err(|_| CoreError::InvalidRange)?;
    let regras = &mut world.regras_jogadores;
    regras.perdas_bps = mini.perdas_bps;
    regras.compatibilidade = mini.compatibilidade;
    regras.perda_emergencia_bps = mini.perda_emergencia_bps;
    for clube in 0..8u32 {
        for (n, &pos) in XI.iter().enumerate() {
            world
                .jogadores
                .get_mut(PlayerId(clube * 11 + n as u32))?
                .posicoes = [(pos, Familiarity::Natural)].into();
        }
    }
    Ok(world)
}

/// Um profissional novo no `clube`, natural de `pos`, com `passe` (a forca
/// do fixture, que so pesa Passe).
pub(crate) fn novo_jogador(
    world: &mut World,
    clube: ClubId,
    id: u32,
    pos: Position,
    passe: u8,
) -> TestResult {
    let mut player = world.jogadores.get(PlayerId(0))?.clone();
    player.posicoes = [(pos, Familiarity::Natural)].into();
    player.atributos.tecnicos.passe = passe;
    world.jogadores.insert(PlayerId(id), player)?;
    world
        .clubes
        .get_mut(clube)?
        .profissionais
        .push(PlayerId(id));
    Ok(())
}

/// `valor` depois de cada fator em pontos-base.
fn com_fatores(valor: u32, fatores: &[u32]) -> u32 {
    fatores.iter().fold(valor, |v, &f| v * f / 10_000)
}

/// Os sorteios do apito inicial, por lado: dia do goleiro e fator de cada um.
fn sorteios(state: &MatchState, seed: u64) -> Result<[(bool, Vec<u32>); 2], CoreError> {
    let mut rng = stream(state, seed, PRE_JOGO, None);
    let mut lado = || -> Result<(bool, Vec<u32>), CoreError> {
        let goleiro = rng.chance_bps(800)?;
        let dias = (0..11)
            // caos 0: 5% para cada lado
            .map(|_| Ok((10_000 + rng.range_inclusive(-500, 500)?).unsigned_abs()))
            .collect::<Result<_, CoreError>>()?;
        Ok((goleiro, dias))
    };
    Ok([lado()?, lado()?])
}

/// Confere a forca dos 22 contra os fatores esperados de cada um. `base` e a
/// forca sem fatores de cada lado e `bonus` o do jogo da vida.
fn assert_forcas(
    world: &World,
    state: &MatchState,
    seed: u64,
    base: [u32; 2],
    bonus: [u32; 2],
) -> TestResult {
    let sorteios = sorteios(state, seed)?;
    for (lado, (time, (dia_do_goleiro, dias))) in state.times.iter().zip(sorteios).enumerate() {
        let mando = [10_500, 10_000][lado];
        for (jogador, dia) in time.jogadores.iter().zip(dias) {
            let estado = world.jogadores.get(jogador.id)?.estado;
            let goleiro = if dia_do_goleiro && jogador.posicao == Position::Gol {
                12_000
            } else {
                10_000
            };
            let fatores = [
                9_000 + u32::from(estado.moral) * 20,
                7_000 + u32::from(estado.condicao) * 30,
                mando,
                dia,
                bonus[lado],
                goleiro,
            ];
            assert_eq!(jogador.forca, com_fatores(base[lado], &fatores), "{lado}");
        }
    }
    Ok(())
}

#[test]
fn pre_match_factors_apply_where_they_should() -> TestResult {
    let world = world()?;
    let mut input = input(&world)?;
    input.caos = 0;
    // uma seed em que so o goleiro mandante esta no seu dia, e uma sem nenhum
    let probe = MatchState::new(&world, &input, 0)?;
    let seed_com = |dias: [bool; 2]| -> Result<u64, CoreError> {
        for seed in 0..10_000 {
            if sorteios(&probe, seed)?.map(|s| s.0) == dias {
                return Ok(seed);
            }
        }
        Err(CoreError::InvalidRange)
    };
    let seed = seed_com([false, false])?;
    let igual = [6_000; 2];
    let sem_bonus = [10_000; 2];

    // mando: so o lado 0 leva o fator
    let state = MatchState::new(&world, &input, seed)?;
    assert_forcas(&world, &state, seed, igual, sem_bonus)?;

    // campo neutro: lado 0 nao leva o fator casa (mando = 10_000 nos dois lados)
    let mut neutral = input.clone();
    neutral.campo_neutro = true;
    let state_neutral = MatchState::new(&world, &neutral, seed)?;
    let dias_neutral = sorteios(&state_neutral, seed)?;
    for (lado, (time, (_, dias))) in state_neutral.times.iter().zip(dias_neutral).enumerate() {
        for (jogador, dia) in time.jogadores.iter().zip(dias) {
            let estado = world.jogadores.get(jogador.id)?.estado;
            let fatores = [
                9_000 + u32::from(estado.moral) * 20,
                7_000 + u32::from(estado.condicao) * 30,
                10_000,
                dia,
                10_000,
                10_000,
            ];
            assert_eq!(jogador.forca, com_fatores(igual[lado], &fatores), "{lado}");
        }
    }
    assert!(state_neutral.times[0].meio < state.times[0].meio);
    assert_eq!(state_neutral.times[1].meio, state.times[1].meio);

    // dia do goleiro: so o goleiro do lado sorteado
    let com_dia = seed_com([true, false])?;
    let state_dia = MatchState::new(&world, &input, com_dia)?;
    assert_forcas(&world, &state_dia, com_dia, igual, sem_bonus)?;

    // moral e condicao: um de cada vez, so o jogador mexido muda
    let alvo = input.mandante.titulares[3].1;
    let forca = |world: &World| -> Result<Vec<u32>, CoreError> {
        let state = MatchState::new(world, &input, seed)?;
        assert_forcas(world, &state, seed, igual, sem_bonus)?;
        Ok(state.times[0].jogadores.iter().map(|j| j.forca).collect())
    };
    type Mexer = fn(&mut PlayerState, u8);
    let mudancas: [(Mexer, u8, u8); 2] = [
        (|e, v| e.moral = v, 1, 99),
        (|e, v| e.condicao = v, 20, 100),
    ];
    for (mexer, baixo, alto) in mudancas {
        let com = |valor| -> Result<Vec<u32>, CoreError> {
            let mut world = world.clone();
            mexer(&mut world.jogadores.get_mut(alvo)?.estado, valor);
            forca(&world)
        };
        let (low, high) = (com(baixo)?, com(alto)?);
        for (i, (l, h)) in low.iter().zip(&high).enumerate() {
            assert_eq!(l < h, i == 3, "{i}: {l} {h}");
            assert_eq!(l == h, i != 3, "{i}: {l} {h}");
        }
    }

    // jogo da vida: o visitante passa a ser o pequeno
    let mut menor = world.clone();
    for &(_, id) in &input.visitante.titulares {
        menor.jogadores.get_mut(id)?.atributos.tecnicos.passe = 50;
    }
    for (tipo, bonus) in [(TipoPartida::Amistoso, 10_200), (TipoPartida::Copa, 10_300)] {
        input.tipo = tipo;
        let state = MatchState::new(&menor, &input, seed)?;
        assert_forcas(&menor, &state, seed, [6_000, 5_000], [10_000, bonus])?;
    }
    // o mesmo com os lados trocados: o bonus segue o menor, nao o visitante
    std::mem::swap(&mut input.mandante, &mut input.visitante);
    let state = MatchState::new(&menor, &input, seed)?;
    assert_forcas(&menor, &state, seed, [5_000, 6_000], [10_300, 10_000])?;
    Ok(())
}

#[test]
fn finishing_and_crossing_pay_for_unfamiliar_positions() -> TestResult {
    let mut world = world()?;
    let input = input(&world)?;
    let natural = MatchState::new(&world, &input, 3)?;
    world.regras_jogadores.perdas_bps.improvisado = 2_500;
    let state = MatchState::new(&world, &input, 3)?;
    // todos sao MC: so quem joga de MC nao perde
    for (j, antes) in state.times[0]
        .jogadores
        .iter()
        .zip(&natural.times[0].jogadores)
    {
        let perde = j.posicao != Position::Mc;
        assert_eq!(j.finalizacao < antes.finalizacao, perde, "{:?}", j.posicao);
        assert_eq!(j.cruzamento < antes.cruzamento, perde, "{:?}", j.posicao);
    }
    Ok(())
}

#[test]
fn automatic_lineup_picks_the_best_fit_players() -> TestResult {
    let mut world = world()?;
    world.regras_jogadores.perdas_bps.improvisado = 2_500;
    let modelo = world.jogadores.get(PlayerId(0))?.clone();
    // banco do clube 0: 100 a craque lesionado, 101 e 102 empatados
    for (id, passe) in [(100, 99), (101, 80), (102, 80)] {
        let mut player = modelo.clone();
        player.atributos.tecnicos.passe = passe;
        player.estado.lesao = u16::from(id == 100);
        world.jogadores.insert(PlayerId(id), player)?;
        // o maior ID vem antes no elenco: a ordem da lista nao desempata
        world
            .clubes
            .get_mut(ClubId(0))?
            .profissionais
            .insert(0, PlayerId(id));
    }
    // os 11 originais, cada um com uma forca: 60 (ID 0) a 70 (ID 10)
    for n in 0..11 {
        world
            .jogadores
            .get_mut(PlayerId(n))?
            .atributos
            .tecnicos
            .passe = 60 + n as u8;
    }
    // o unico goleiro de oficio vence, no gol, jogadores mais fortes
    world.jogadores.get_mut(PlayerId(5))?.posicoes = [(Position::Gol, Familiarity::Natural)].into();

    let lineup = escalar_automatico(&world, ClubId(0), world.conjunto("padrao")?)?;
    let ids: Vec<u32> = lineup.titulares.iter().map(|t| t.1.0).collect();
    // GOL e o 5; depois, da vaga mais escassa a mais farta, o mais forte que
    // sobra (a lista segue a ordem da formacao)
    assert_eq!(ids, [5, 101, 102, 10, 9, 8, 2, 7, 6, 4, 3]);
    assert_eq!(lineup.titulares[0].0, Position::Gol);
    // o banco leva quem sobrou apto: o lesionado fica fora
    let banco: Vec<u32> = lineup.reservas.iter().map(|id| id.0).collect();
    assert_eq!(banco, [1, 0]);
    Ok(())
}

#[test]
fn every_event_kind_appears_on_the_right_side() -> TestResult {
    let mut world = world()?;
    for clube in [ClubId(0), ClubId(1)] {
        com_banco(&mut world, clube, 6)?;
    }
    let input = input(&world)?;
    let mut seen = BTreeSet::new();
    for seed in 0..600 {
        let mut state = MatchState::new(&world, &input, seed)?;
        let mut goals = [0u8; 2];
        while state.fase != MatchPhase::Encerrada {
            let tempo = u16::from(state.fase == MatchPhase::SegundoTempo);
            let tique = tempo * 100 + u16::from(state.minuto_do_tempo) + 1;
            // quem cumpriu a espera volta antes da posse
            let mut antes = state.clone();
            for time in &mut antes.times {
                for &(jogador, faltam) in &time.fora {
                    if faltam == 0 {
                        time.jogadores.push(jogador);
                    }
                }
                time.recalcular(11);
            }
            let bps = disputa(antes.times[0].meio, antes.times[1].meio);
            let casa = stream(&state, seed, POSSE, Some(tique)).chance_bps(bps)?;
            let ataque = usize::from(!casa);
            let clubes = [state.times[0].clube, state.times[1].clube];
            let goleiros = [0, 1].map(|l: usize| {
                let jogadores = &state.times[l].jogadores;
                jogadores
                    .iter()
                    .find(|j| j.posicao == Position::Gol)
                    .map(|j| j.id)
            });

            let events = step_minute(&world, &mut state, seed)?;
            for (i, &event) in events.iter().enumerate() {
                seen.insert(event.kind());
                let Some(lance) = event.lance() else {
                    continue;
                };
                let elenco = &world.clubes.get(lance.clube)?.profissionais;
                assert!(elenco.contains(&lance.jogador), "{event:?}");
                // o lado so e fixo nos lances da jogada
                let contagem = i.checked_sub(2).and_then(|i| events.get(i));
                let revertido = matches!(contagem, Some(GameEventKind::ContagemEstourada(_)))
                    || matches!(
                        i.checked_sub(1).and_then(|i| events.get(i)),
                        Some(GameEventKind::ContagemEstourada(_))
                    );
                let da_jogada = matches!(
                    event,
                    GameEventKind::GolMarcado(_)
                        | GameEventKind::AssistenciaFeita(_)
                        | GameEventKind::ChuteDado(_)
                        | GameEventKind::DesarmeFeito(_)
                        | GameEventKind::EscanteioConquistado(_)
                        | GameEventKind::FaltaCometida(_)
                        | GameEventKind::DefesaDificilFeita(_)
                        | GameEventKind::GolContraMarcado(_)
                        | GameEventKind::PenaltiMarcado(_)
                        | GameEventKind::ImpedimentoMarcado(_)
                        | GameEventKind::VantagemConcedida(_)
                );
                if !da_jogada
                    || (revertido && matches!(event, GameEventKind::EscanteioConquistado(_)))
                {
                    continue;
                }
                let defende = matches!(
                    event,
                    GameEventKind::FaltaCometida(_)
                        | GameEventKind::DesarmeFeito(_)
                        | GameEventKind::DefesaDificilFeita(_)
                        | GameEventKind::GolContraMarcado(_)
                        | GameEventKind::VantagemConcedida(_)
                );
                let lado = if defende { 1 - ataque } else { ataque };
                assert_eq!(lance.clube, clubes[lado], "{event:?}");
                match event {
                    GameEventKind::GolMarcado(_) => goals[ataque] += 1,
                    GameEventKind::GolContraMarcado(_) => goals[ataque] += 1,
                    GameEventKind::DefesaDificilFeita(_) => {
                        assert_eq!(Some(lance.jogador), goleiros[lado]);
                    }
                    GameEventKind::AssistenciaFeita(_) => {
                        let Some(&GameEventKind::GolMarcado(gol)) =
                            i.checked_sub(1).and_then(|i| events.get(i))
                        else {
                            return Err(CoreError::InvalidRange);
                        };
                        assert_eq!(gol.clube, lance.clube);
                        assert_ne!(gol.jogador, lance.jogador);
                    }
                    _ => {}
                }
            }
        }
        let result = state.resultado();
        assert_eq!(
            goals,
            [result.gols_mandante, result.gols_visitante],
            "{seed}"
        );
    }
    // os 10 da jogada e os 11 das Leis (W.O. e testado a parte)
    assert_eq!(seen.len(), 21, "{seen:?}");
    Ok(())
}

#[test]
fn match_id_and_date_key_the_streams() -> TestResult {
    let world = world()?;
    let base = input(&world)?;
    let play = |input: &MatchInput| -> Result<Vec<_>, CoreError> {
        // sem o `partida` do lance, que mudaria de qualquer jeito
        Ok(simular(&world, input, 11)?
            .1
            .into_iter()
            .filter_map(|e| {
                let l = e.lance()?;
                Some((e.kind(), l.clube, l.jogador, l.minuto, l.acrescimo))
            })
            .collect())
    };
    let first = play(&base)?;
    let mut other_id = base.clone();
    other_id.partida = MatchId(1);
    assert_ne!(first, play(&other_id)?);
    let mut other_date = base.clone();
    other_date.data = base.data.add_days(1)?;
    assert_ne!(first, play(&other_date)?);
    Ok(())
}

/// O mundo e os eventos de um dia de `start` rodado com `threads` threads.
#[cfg(feature = "parallel")]
fn dia_com_threads(
    start: &World,
    threads: usize,
) -> Result<(Vec<u8>, Vec<crate::GameEvent>), Box<dyn std::error::Error>> {
    use crate::{MatchDay, default_systems, run_day};

    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()?;
    let mut world = start.clone();
    let events = pool.install(|| {
        let matches = MatchDay { seed: 42 };
        run_day(
            &mut world,
            &default_systems(
                &matches,
                &crate::AberturaDeLigas { seed: 42 },
                &crate::Virada { seed: 42 },
                &crate::Career { seed: 42 },
                &crate::Treinos { seed: 42 },
                &crate::MercadoDia { seed: 42 },
                &crate::PostMatch { seed: 42 },
                &crate::gestao::financas::Financas { seed: 42 },
                &crate::EncerramentoDeCompeticoes { seed: 42 },
            ),
        )
    })?;
    // o content_hash e o blake3 destes bytes
    Ok((postcard::to_allocvec(&world)?, events))
}

/// Perf item K: no dia 1 do mês, o fechamento das finanças, as ofertas de
/// patrocínio e o ranking de técnicos (por clube e por técnico, em paralelo)
/// dão o mesmo mundo com uma ou várias threads.
#[cfg(feature = "parallel")]
#[test]
fn month_start_is_identical_with_one_or_many_threads() -> TestResult {
    let mut start = world()?;
    start.data = Date::new(2027, 2, 1)?;
    start.partidas.get_mut(MatchId(0))?.data = start.data;
    start.gestao.financas = crate::gestao::financas::caixas_iniciais(&start);
    // a peneira do dia 1 cria juniores: o contador tem de passar dos atletas
    start.ids.player = start
        .jogadores
        .iter()
        .map(|(id, _)| id.0 + 1)
        .max()
        .unwrap_or(0);
    let one = dia_com_threads(&start, 1).map_err(|_| CoreError::InvalidRange)?;
    let many = dia_com_threads(&start, 8).map_err(|_| CoreError::InvalidRange)?;
    assert_eq!(one, many);
    // o dia teve fechamento, patrocínio e ranking de fato
    assert!(start.gestao.financas.len() >= 2);
    Ok(())
}

#[cfg(feature = "parallel")]
#[test]
fn match_day_is_identical_with_one_or_many_threads() -> TestResult {
    let start = world()?;
    let one = dia_com_threads(&start, 1).map_err(|_| CoreError::InvalidRange)?;
    let many = dia_com_threads(&start, 8).map_err(|_| CoreError::InvalidRange)?;
    assert_eq!(one, many);
    assert!(one.1.len() > 4);
    Ok(())
}

#[test]
fn each_half_has_its_own_minute_ticks() -> TestResult {
    let world = world()?;
    let mut state = MatchState::new(&world, &input(&world)?, 1)?;
    state.minuto_do_tempo = 1;
    let tiques = [
        MatchPhase::PrimeiroTempo,
        MatchPhase::SegundoTempo,
        MatchPhase::ExtraFirstHalf,
        MatchPhase::ExtraSecondHalf,
    ]
    .map(|fase| {
        state.fase = fase;
        tique_atual(&state)
    });
    assert_eq!(tiques, [1, 101, 201, 301]);
    Ok(())
}

#[test]
fn the_goalkeeper_is_never_marked() -> TestResult {
    let mut world = world()?;
    let regras = world.regras.get_mut("padrao");
    regras.ok_or(CoreError::InvalidRange)?.tatica.marcacao_bps = 5_000;
    let mut input = input(&world)?;
    let goleiro = input.visitante.titulares[0].1;
    let linha = input.visitante.titulares[9].1;
    let tatica = input.mandante.tatica.as_mut();
    let tatica = tatica.ok_or(CoreError::InvalidRange)?;
    tatica.starters[1].instrucoes = vec![Instrucao::Marcar(goleiro)];
    tatica.starters[2].instrucoes = vec![Instrucao::Marcar(linha)];
    let state = MatchState::new(&world, &input, 1)?;
    let [casa, fora] = &state.times;
    let marcado = super::minute::marcado(fora, casa, 11);
    assert_eq!(marcado.goleiro, fora.goleiro);
    for (antes, depois) in fora.jogadores.iter().zip(&marcado.jogadores) {
        assert_eq!(depois.forca < antes.forca, antes.id == linha);
    }
    Ok(())
}

proptest::proptest! {
    /// `aplicar_dificuldade` (achado 4 da revisão de testes): o padrão não muda
    /// nada, e qualquer preset grava os multiplicadores sem pânico e sem zerar
    /// a espera da IA de quem tinha espera.
    #[test]
    fn aplicar_dificuldade_padrao_e_neutro_e_nada_estoura(
        derrota in proptest::prelude::any::<i32>(),
        vitoria in proptest::prelude::any::<i32>(),
        espera in proptest::prelude::any::<u8>(),
        bps in proptest::prelude::any::<[u16; 4]>(),
    ) {
        let mut r = regras();
        r.carreira.confianca.derrota_diretoria = derrota;
        r.carreira.confianca.vitoria_diretoria = vitoria;
        r.carreira.ia.espera_proposta_dias = espera;
        let mut neutro = r.clone();
        neutro.aplicar_dificuldade(uaifoot_rules::Dificuldade::default());
        proptest::prop_assert_eq!(&neutro, &r);
        let d = uaifoot_rules::Dificuldade {
            fadiga_bps: bps[0],
            lesao_bps: bps[1],
            ia_mercado_bps: bps[2],
            diretoria_bps: bps[3],
        };
        r.aplicar_dificuldade(d);
        proptest::prop_assert_eq!(r.dificuldade, d);
        proptest::prop_assert!(r.carreira.ia.espera_proposta_dias >= espera.min(1));
    }
}

/// A camisa do adversario: a primeira que nao se confunde com a do usuario;
/// todas parecidas, a mais distante; sem uniformes, a 1 com a cor primaria.
#[test]
fn camisa_distinta_escolhe_a_primeira_que_nao_se_confunde() -> Result<(), CoreError> {
    let world = world()?;
    let mut clube = world.clubes.get(ClubId(0))?.clone();
    let kit = |camisa: &str| crate::entities::Uniforme {
        camisa: camisa.to_owned(),
        calcao: "#000000".to_owned(),
        meiao: "#000000".to_owned(),
    };
    clube.cores.primaria = "#00ff00".to_owned();
    assert_eq!(camisas_do_clube(&clube), 1);
    assert_eq!(cor_da_camisa(&clube, 1), "#00ff00");
    assert_eq!(camisa_distinta(&clube, "#00ff00"), 1);
    clube.uniformes = vec![kit("#ffffff"), kit("#000000"), kit("#ff0000")];
    assert_eq!(camisas_do_clube(&clube), 3);
    // branco contra preto: a 1 serve
    assert_eq!(camisa_distinta(&clube, "#000000"), 1);
    // branco contra branco: a 2
    assert_eq!(camisa_distinta(&clube, "#ffffff"), 2);
    // branco e preto contra quase preto: a 1 de novo
    assert_eq!(camisa_distinta(&clube, "#101010"), 1);
    // tons da mesma cor se confundem: vermelho escuro foge do vermelho
    clube.uniformes = vec![kit("#cc0000"), kit("#ff0000")];
    assert_eq!(camisa_distinta(&clube, "#ff0000"), 1, "a mais distante");
    Ok(())
}

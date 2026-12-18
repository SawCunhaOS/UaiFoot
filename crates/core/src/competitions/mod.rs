//! Competicoes: calendario de partidas, motores de pontos corridos, grupos e
//! mata-mata e os sistemas do ciclo diario que os ligam ao [`World`].

pub mod calendar;
pub mod cbf_ranking;
pub mod continental;
pub mod encerramento;
pub mod groups;
pub mod history;
pub mod knockout;
pub mod league;
pub mod season_rollover;

use std::collections::{BTreeMap, BTreeSet};

use uaifoot_rules::{Calendario, CompetitionDef, DiaDoAno, StageDef};

pub use calendar::{
    Agenda, AgendasEmCache, CalendarError, FaseAgendada, Fixture, TipoPartida, agenda_da_temporada,
    agenda_do_mundo, agenda_filtrada, agendar, atualizar_agendas, partidas_do_dia,
};
pub(crate) use calendar::{barrados, datas_da_fase, fatia, temporadas_com_agenda};
pub use cbf_ranking::pontos_ponderados;
pub use continental::{
    JANELA_COEFICIENTE, classificacao_estrangeira, coeficiente_das_ligas, coeficiente_de_clubes,
    ligas_continentais, tabelas_iniciais,
};
pub use encerramento::{
    DecididoNaTemporada, EncerramentoDeCompeticoes, lider_garantido, melhor_tecnico,
};
pub use groups::{Candidato, formar_grupos, gerar_rodadas_de_grupos};
pub(crate) use groups::{conferir_grupos, herdar_campanha};
pub use history::{
    ClubStats, CompetitionSummary, FullSeasonHistory, HistoricoAnterior, SeasonArchive,
    SeasonSummary, TEMPORADAS_COMPLETAS, TituloAnterior, plan_compaction,
};
pub use knockout::{
    Chave, Confronto, Desempate, agregado, comandos_da_rodada, datas_das_rodadas,
    desempate_da_partida, resolve_tie, sortear_chave,
};
pub(crate) use knockout::{apurar_confronto, check_chave};
pub(crate) use league::check_clubes;
pub use league::{
    Artilheiro, FaseId, LeagueRecord, Liga, Linha, PartidaLiga, Rodada, artilharia, classificar,
    classificar_fase, comandos_de_calendario, gerar_rodadas,
};

pub(crate) use season_rollover::cabem;
pub use season_rollover::{
    ROLLOVER_ORDER, RolloverStep, VagasContinentais, Virada, run_virada, run_virada_propria,
    select_def,
};

use crate::{
    Command, CoreError, Date, Stage, Sumula, System, SystemTag, World,
    schedule_fifa_window_fixtures,
};

/// Story 18.2: a temporada de `def` em `data`: o ano civil ou, depois da
/// virada propria, o seguinte.
pub fn temporada_em(def: &CompetitionDef, data: Date) -> u16 {
    let dia = DiaDoAno {
        mes: data.month(),
        dia: data.day(),
    };
    u16::try_from(data.year())
        .unwrap_or(0)
        .saturating_add(u16::from(def.ano_anterior(dia)))
}

/// Story 18.2: o dia `d` da `temporada` de `def`.
pub fn data_na_temporada(
    def: &CompetitionDef,
    temporada: u16,
    d: DiaDoAno,
) -> Result<Date, CoreError> {
    Date::new(
        i32::from(temporada) - i32::from(def.ano_anterior(d)),
        d.mes,
        d.dia,
    )
}

/// Story 18.2: a virada de `def`, quando difere da do calendario.
pub fn virada_propria(def: &CompetitionDef, calendario: &Calendario) -> Option<DiaDoAno> {
    def.virada.filter(|&v| Some(v) != calendario.virada)
}

/// Story 18.2: a virada propria de alguma competicao do calendario cai hoje?
pub fn virada_propria_hoje(world: &World) -> Option<DiaDoAno> {
    let hoje = DiaDoAno {
        mes: world.data.month(),
        dia: world.data.day(),
    };
    world
        .competicoes
        .iter()
        .filter(|(_, c)| world.calendario.competicoes.contains(&c.def.id))
        .find_map(|(_, c)| virada_propria(&c.def, &world.calendario).filter(|&v| v == hoje))
}

/// Na primeira etapa do dia, abre cada fase vigente do calendario cuja origem
/// ja terminou: a liga ou os grupos ainda nao abertos no ano e a proxima
/// rodada de cada chave eliminatoria cuja anterior ja tem os vencedores. Roda
/// antes do `MatchDay` para que um jogo no proprio dia seja disputado.
pub struct AberturaDeLigas {
    pub seed: u64,
}

impl System for AberturaDeLigas {
    fn stage(&self) -> Stage {
        Stage::ComandosDoUsuario
    }

    fn tag(&self) -> SystemTag {
        SystemTag::Sorteio
    }

    fn run(&self, world: &World) -> Vec<Command> {
        // Story 18.2: cada competicao na propria temporada (a europeia ja esta na
        // seguinte depois da virada de junho)
        let hoje = |def: &CompetitionDef| temporada_em(def, world.data);
        let no_calendario: BTreeSet<&str> = world
            .calendario
            .competicoes
            .iter()
            .map(String::as_str)
            .collect();
        let vale = |def: &CompetitionDef| {
            def.vigente(hoje(def)) && no_calendario.contains(def.id.as_str())
        };
        // item G: do cache que `atualizar_agendas` encheu antes da etapa
        let agendas: BTreeMap<u16, std::borrow::Cow<'_, Agenda>> = temporadas_com_agenda(world)
            .into_iter()
            // o pack validate ja garantiu as datas: um mundo incoerente so
            // deixa as fases sem datas por abrir
            .map(|t| (t, agenda_da_temporada(world, t).unwrap_or_default()))
            .collect();
        let vazia = Agenda::new();
        let mut commands = Vec::new();
        // as selecoes sem jogo ganham amistosos quando o prazo de convocacao
        // da janela FIFA abre: o choque com o clube aparece na vespera (e na
        // convocacao), e nao so no dia do jogo, ja aberto
        let antecedencia = world
            .regras_carreira()
            .map_or(0, |r| i32::from(r.selecao.convocacao_antecedencia_dias));
        let alvo = world.data.add_days(antecedencia).unwrap_or(world.data);
        for &janela in &world.calendario.fifa_windows {
            // ponytail: a temporada dos amistosos e a do mundo hoje; janela
            // que abre nos primeiros dias de janeiro cairia no ano errado
            let abre = Date::new(alvo.year(), janela.start.mes, janela.start.dia);
            if abre.is_ok_and(|d| d == alvo) {
                commands.extend(schedule_fifa_window_fixtures(world, janela, self.seed));
            }
        }
        // Fase 4, item 5: as origens saem uma vez por dia (antes, a cada
        // entrada resolvida), e as competições rodam em paralelo. Cada uma só
        // lê o mundo e sorteia por streams sem estado; o `concat` mantém a
        // ordem de id, então o lote é o mesmo da execução em série.
        let ids = groups::por_origem(world);
        let vigentes: Vec<_> = world
            .competicoes
            .iter()
            .filter(|(_, c)| vale(&c.def))
            .collect();
        let por_competicao = crate::par_map_sorted(&vigentes, |&(id, competicao)| {
            let def = &competicao.def;
            let temporada = hoje(def);
            let agenda = agendas.get(&temporada).map_or(&vazia, |a| &**a);
            let mut commands = Vec::new();
            for (indice, stage) in (0..).zip(&def.fases) {
                let fase = FaseId {
                    competicao: id,
                    fase: indice,
                };
                if let Some((elim, _)) = stage.eliminatoria() {
                    // mesma tolerancia da liga: a fase incoerente fica sem abrir
                    if let Ok(rodada) =
                        knockout::rodada_com(world, &ids, self.seed, fase, temporada, agenda)
                    {
                        // 4.3, itens 2 e 3: a primeira rodada do mata-mata que
                        // vem da fase de pontos paga a classificacao
                        let primeira = world
                            .chaves
                            .get(&fase)
                            .is_none_or(|c| c.temporada < temporada);
                        if primeira
                            && classifica_para_mata_mata(def, stage, &elim.entrada)
                            && let Some(Command::AbrirRodada { clubes, .. }) = rodada.last()
                        {
                            commands.extend(crate::gestao::financas::premios_mata_mata(
                                world, fase, clubes,
                            ));
                        }
                        commands.extend(rodada);
                    }
                    continue;
                }
                if world
                    .ligas
                    .get(&fase)
                    .is_some_and(|l| l.temporada >= temporada)
                {
                    continue;
                }
                // ponytail: o pack ja foi validado; um mundo incoerente so deixa a
                // fase sem abrir. Vira evento quando houver relatorio de erros.
                if let Ok(abertura) = abrir(world, &ids, self.seed, fase, temporada, agenda) {
                    commands.extend(abertura);
                }
            }
            commands
        });
        commands.extend(por_competicao.into_iter().flatten());
        commands
    }
}

/// 4.3, itens 2 e 3: a fase eliminatoria `stage` de `def` e o mata-mata para
/// o qual se classifica da fase de pontos (liga ou grupos) da propria
/// competicao: a chave ou a final cuja `entrada` vem so do resultado de uma
/// fase de pontos de `def` e comeca no 1o colocado. O playoff fica de fora
/// (acesso ou descenso nao e classificacao), como a entrada fixa (a copa que
/// ja comeca no mata-mata) e a que vem de outra competicao.
pub(crate) fn classifica_para_mata_mata(
    def: &CompetitionDef,
    stage: &StageDef,
    entrada: &uaifoot_rules::EntrySource,
) -> bool {
    use uaifoot_rules::EntrySource;
    if !matches!(stage, StageDef::Knockout(_) | StageDef::Final(_)) {
        return false;
    }
    let partes = match entrada {
        EntrySource::Combined(v) => v.as_slice(),
        e => std::slice::from_ref(e),
    };
    let mut menor = u16::MAX;
    for p in partes {
        let EntrySource::FromOutcome {
            comp_id,
            stage_idx,
            from_rank,
            ..
        } = p
        else {
            return false;
        };
        let de_pontos = matches!(
            def.fases.get(usize::from(*stage_idx)),
            Some(StageDef::League(_) | StageDef::Groups(_))
        );
        if *comp_id != def.id || !de_pontos {
            return false;
        }
        menor = menor.min(*from_rank);
    }
    menor == 1
}

/// Os comandos que abrem `fase` em `temporada`; vazio se a origem ainda nao
/// terminou ou se a primeira rodada ja passou (a fase fica para o ano
/// seguinte).
fn abrir(
    world: &World,
    ids: &groups::Origens<'_>,
    seed: u64,
    fase: FaseId,
    temporada: u16,
    agenda: &Agenda,
) -> Result<Vec<Command>, CoreError> {
    let def = world.liga_def(fase)?;
    let competicao = &world.competicoes.get(fase.competicao)?.def;
    let datas = datas_da_fase(world, fase, temporada, agenda)?;
    if datas.first().is_none_or(|&primeira| world.data > primeira) {
        return Ok(Vec::new());
    }
    let Some(clubes) =
        groups::resolver_entrada_com(world, ids, seed, competicao, &def.entrada, temporada)?
    else {
        return Ok(Vec::new());
    };
    let (grupos, rodadas) = match world.fase_def(fase)? {
        StageDef::Groups(g) => {
            // `datas` nao e vazia: a primeira foi conferida acima
            let grupos = match datas.first() {
                Some(&data) => groups::sortear_grupos(
                    world,
                    competicao,
                    g,
                    &clubes,
                    (data, temporada),
                    seed,
                    fase,
                )?,
                None => return Ok(Vec::new()),
            };
            let rodadas = gerar_rodadas_de_grupos(g, &grupos, &datas, seed, fase)?;
            (grupos, rodadas)
        }
        _ => (Vec::new(), gerar_rodadas(def, &clubes, &datas, seed, fase)?),
    };
    let mut commands = comandos_de_calendario(&rodadas, &competicao.regras, fase)?;
    commands.push(Command::AbrirFase {
        fase,
        temporada,
        clubes,
        grupos,
    });
    Ok(commands)
}

/// No `PostMatch`, leva cada jogo de liga encerrado no dia para a classificacao
/// e a artilharia, e avanca o vencedor de cada confronto eliminatorio decidido.
pub struct RegistroDeLigas;

impl System for RegistroDeLigas {
    fn stage(&self) -> Stage {
        Stage::PostMatch
    }

    fn tag(&self) -> SystemTag {
        SystemTag::Sorteio
    }

    fn run(&self, world: &World) -> Vec<Command> {
        world
            .pos_jogo
            .iter()
            .filter_map(|sumula| registro(world, sumula))
            .collect()
    }
}

fn registro(world: &World, sumula: &Sumula) -> Option<Command> {
    let fixture = world.partidas.get(sumula.partida).ok()?;
    let fase = fixture.fase?;
    let resultado = fixture.resultado.as_ref()?;
    if world.chave_def(fase).is_ok() {
        // a ida nao decide: `apurar_confronto` so aceita o jogo decisivo
        let vencedor = apurar_confronto(world, fase, sumula.partida).ok()?;
        return Some(Command::AvancarVencedor {
            fase,
            partida: sumula.partida,
            vencedor,
        });
    }
    let mut jogo = LeagueRecord::default();
    // em erro o registro vai vazio e o `apply` o recusa: nada some em silencio
    let _ = world.liga_def(fase).and_then(|def| {
        let liga = world.ligas.get(&fase).ok_or(CoreError::NotFound {
            kind: "Liga",
            id: fase.competicao.0,
        })?;
        jogo.registrar(
            def,
            &liga.clubes,
            (fixture.mandante, fixture.visitante),
            resultado,
            &sumula.atuacoes,
        )
    });
    Some(Command::RegistrarJogoLiga {
        fase,
        partida: sumula.partida,
        jogo,
    })
}

/// 4.3, itens 2 e 3: o bônus da classificação ao mata-mata.
#[cfg(test)]
mod mata_mata_tests {
    use uaifoot_rules::{DiaDoAno, EntrySource, LeagueDef, StageDef};

    use super::season_rollover::tests::{R, chave, def, encerrar_liga, liga, mundo, origem};
    use super::*;
    use crate::ClubId;
    use crate::gestao::ComandoGestao;
    use crate::gestao::financas::{Categoria, FinancasClube, RegrasFinancas, divisao, regras};

    /// Só a chave ou a final que vem do topo da fase de pontos da própria
    /// competição é classificação.
    #[test]
    fn only_a_knockout_fed_by_the_points_phase_qualifies() {
        let fases = |fonte| vec![StageDef::League(liga(8)), StageDef::Knockout(chave(fonte))];
        let d = def("est", 0, 8, fases(origem("est", 0, 1, 4)));
        let ok = |d: &CompetitionDef| match &d.fases[1] {
            StageDef::Knockout(e) => classifica_para_mata_mata(d, &d.fases[1], &e.entrada),
            _ => false,
        };
        assert!(ok(&d));
        // de outra competição, fixa ou do fim da tabela: não
        assert!(!ok(&def("est", 0, 8, fases(origem("outra", 0, 1, 4)))));
        assert!(!ok(&def("est", 0, 8, fases(EntrySource::Fixed(4)))));
        assert!(!ok(&def("est", 0, 8, fases(origem("est", 0, 5, 8)))));
        // dois grupos de pontos combinados (1ºs e 2ºs): sim
        let combinada = EntrySource::Combined(vec![origem("est", 0, 1, 1), origem("est", 0, 2, 2)]);
        assert!(ok(&def("est", 0, 8, fases(combinada))));
        // o playoff (acesso ou descenso) não
        let playoff = StageDef::Playoff(chave(origem("est", 0, 1, 4)));
        let e = chave(origem("est", 0, 1, 4));
        assert!(!classifica_para_mata_mata(&d, &playoff, &e.entrada));
    }

    /// A abertura da chave que sai da liga paga o bônus aos classificados
    /// com caixa, pela divisão de cada um; quem ficou fora não recebe.
    #[test]
    fn the_knockout_opening_pays_the_qualified_clubs() -> R {
        let dia = |m, d| DiaDoAno { mes: m, dia: d };
        let pontos = LeagueDef {
            datas: (1..=7).map(|d| dia(2, d)).collect(),
            ..liga(8)
        };
        let mut mata = chave(origem("est", 0, 1, 4));
        mata.datas = vec![dia(6, 1), dia(6, 8)];
        let mut w = mundo(vec![def(
            "est",
            0,
            8,
            vec![StageDef::League(pontos), StageDef::Knockout(mata)],
        )])?;
        for c in 0..8 {
            w.gestao
                .financas
                .insert(ClubId(c), FinancasClube::novo(crate::Money::ZERO));
        }
        w.data = Date::new(2027, 1, 1)?;
        encerrar_liga(&mut w, "est", &[3, 1, 4, 0, 5, 2, 6, 7])?;
        w.data = Date::new(2027, 5, 1)?;
        let r: RegrasFinancas = regras(&w).into_owned();
        let pagos: Vec<(ClubId, i64)> = AberturaDeLigas { seed: 7 }
            .run(&w)
            .into_iter()
            .filter_map(|c| match c {
                Command::Gestao(ComandoGestao::Lancar {
                    clube,
                    categoria: Categoria::Premiacao,
                    valor,
                }) => Some((clube, valor.0)),
                _ => None,
            })
            .collect();
        let mut clubes: Vec<ClubId> = pagos.iter().map(|p| p.0).collect();
        clubes.sort();
        assert_eq!(clubes, [0, 1, 3, 4].map(ClubId));
        for (c, v) in pagos {
            assert_eq!(
                v,
                RegrasFinancas::por_divisao(&r.premio_mata_mata, divisao(&w, c))
            );
        }
        Ok(())
    }
}

// o teste compara 1 e 8 threads: só existe com a feature `parallel`
#[cfg(all(test, feature = "parallel"))]
mod tests {
    use uaifoot_rules::{DiaDoAno, EntrySource, LeagueDef, StageDef};

    use super::season_rollover::tests::{R, chave, def, encerrar_liga, liga, mundo, origem};
    use super::*;

    /// A abertura antes da Fase 4 (competições em série, origens remontadas a
    /// cada entrada), sem as janelas FIFA, que o mundo do teste não tem.
    fn abertura_em_serie(world: &World, seed: u64) -> Vec<Command> {
        let mut commands = Vec::new();
        for (id, competicao) in world.competicoes.iter() {
            let def = &competicao.def;
            let temporada = temporada_em(def, world.data);
            if !def.vigente(temporada) || !world.calendario.competicoes.contains(&def.id) {
                continue;
            }
            let agenda = agenda_da_temporada(world, temporada).unwrap_or_default();
            for (indice, stage) in (0..).zip(&def.fases) {
                let fase = FaseId {
                    competicao: id,
                    fase: indice,
                };
                if stage.eliminatoria().is_some() {
                    if let Ok(r) = comandos_da_rodada(world, seed, fase, temporada, &agenda) {
                        commands.extend(r);
                    }
                    continue;
                }
                if world
                    .ligas
                    .get(&fase)
                    .is_some_and(|l| l.temporada >= temporada)
                {
                    continue;
                }
                let ids = groups::por_origem(world);
                if let Ok(a) = abrir(world, &ids, seed, fase, temporada, &agenda) {
                    commands.extend(a);
                }
            }
        }
        commands
    }

    /// Fase 4, item 5: com as competições em paralelo e as origens montadas
    /// uma vez, a abertura do dia é a mesma da execução em série, com 1 ou 8
    /// threads, antes e depois de a origem da copa terminar.
    #[test]
    fn parallel_opening_matches_the_serial_run() -> R {
        let dia = |m, d| DiaDoAno { mes: m, dia: d };
        let pontos = LeagueDef {
            datas: (1..=7).map(|d| dia(2, d)).collect(),
            ..liga(8)
        };
        let mut copa = chave(origem("pontos", 0, 1, 4));
        copa.datas = vec![dia(6, 1), dia(6, 8)];
        let mut fixa = chave(EntrySource::Fixed(4));
        fixa.datas = vec![dia(3, 1), dia(3, 8)];
        let mut w = mundo(vec![
            def("pontos", 0, 8, vec![StageDef::League(pontos)]),
            def("copa", 0, 0, vec![StageDef::Knockout(copa)]),
            def("fixa", 10, 4, vec![StageDef::Knockout(fixa)]),
        ])?;
        w.data = Date::new(2027, 1, 1)?;
        let um = rayon::ThreadPoolBuilder::new().num_threads(1).build()?;
        let oito = rayon::ThreadPoolBuilder::new().num_threads(8).build()?;
        let confere = |w: &World| -> Result<usize, Box<dyn std::error::Error>> {
            let antigo = abertura_em_serie(w, 7);
            let sistema = AberturaDeLigas { seed: 7 };
            assert_eq!(um.install(|| sistema.run(w)), antigo);
            assert_eq!(oito.install(|| sistema.run(w)), antigo);
            Ok(antigo.len())
        };
        // a liga e a copa fixa abrem; a copa espera a liga
        assert!(confere(&w)? > 0);
        encerrar_liga(&mut w, "pontos", &[3, 1, 4, 0, 5, 2, 6, 7])?;
        w.data = Date::new(2027, 5, 1)?;
        // a liga acabou: a copa abre
        assert!(confere(&w)? > 0);
        Ok(())
    }
}

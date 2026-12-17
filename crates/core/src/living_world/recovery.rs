//! Recuperacao fisica diaria, contagem de lesoes/suspensoes, forma recente
//! e efeitos psicologicos pos-jogo, tudo em inteiros deterministas.

use std::collections::{BTreeMap, BTreeSet};

use uaifoot_rules::RecoveryRules;

use crate::{
    AjusteJogador, ClubId, Command, Player, PlayerId, Ref, Stage, System, SystemTag, TeamOutcome,
    World, apto, par_map_sorted, team_outcome,
};

/// Efeitos pos-jogo de participacao e resultado coletivo na moral e marcacao
/// de atuacao no dia (evita recuperacao fisica no mesmo dia da partida).
pub struct PostMatchRecovery;

impl System for PostMatchRecovery {
    fn stage(&self) -> Stage {
        Stage::PostMatch
    }

    fn tag(&self) -> SystemTag {
        SystemTag::Clube
    }

    fn run(&self, world: &World) -> Vec<Command> {
        let mut commands = Vec::new();
        // story 11.10: o elenco contra o técnico derruba a moral toda segunda
        if world.data.weekday() == crate::Weekday::Segunda
            && let Some(clube) = crate::mercado::satisfacao::motim(world)
            && let Ok(c) = world.clubes.get(clube)
            && !c.profissionais.is_empty()
        {
            commands.push(Command::AjustarJogadores(
                c.profissionais.iter().map(|&id| (id, moral(-3))).collect(),
            ));
        }
        if world.pos_jogo.is_empty() {
            return commands;
        }
        let rules = &world.regras_jogadores.recuperacao;
        for sumula in &world.pos_jogo {
            let Ok(fixture) = world.partidas.get(sumula.partida) else {
                continue;
            };
            let Some(resultado) = fixture.resultado else {
                continue;
            };
            // o classico pesa mais na moral do resultado
            let moral_pct = if world.classico(fixture) {
                i64::from(world.regras_classico(fixture).moral_pct)
            } else {
                100
            };
            // itens 11, 12 e 14 da 4.3: o tecnico, o auxiliar e o entrosamento
            // de cada lado somam a moral de todo o elenco do jogo
            let efeito = |clube: ClubId, o: TeamOutcome| {
                let e = crate::career::cursos::efeito_no_time(world, clube);
                let entrosamento = crate::gestao::entrosamento::valor(world, clube);
                crate::gestao::entrosamento::moral(entrosamento)
                    + match o {
                        TeamOutcome::Vitoria => e.moral_vitoria,
                        TeamOutcome::Derrota => e.moral_derrota,
                        TeamOutcome::Empate => 0,
                    }
            };
            let resultado_moral =
                |clube, o| outcome_moral_delta(o, rules) * moral_pct / 100 + efeito(clube, o);
            for clube in [fixture.mandante, fixture.visitante] {
                let titulares: Vec<PlayerId> = sumula
                    .atuacoes
                    .iter()
                    .filter(|a| a.clube == clube && a.titular)
                    .map(|a| a.jogador)
                    .collect();
                if titulares.is_empty() {
                    continue;
                }
                let pct = crate::career::cursos::efeito_no_time(world, clube).entrosamento_pct;
                let ausentes = ausentes(world, &fixture.regras, clube, sumula);
                let mut entrosamento = crate::gestao::entrosamento::depois_do_jogo(
                    world.gestao.entrosamento.get(&clube),
                    &titulares,
                    &ausentes,
                    pct,
                );
                // so a satisfacao do elenco do usuario le as ausencias
                if crate::gestao::clube_do_usuario(world) == Some(clube) {
                    crate::gestao::entrosamento::registrar_ausencias(
                        &mut entrosamento,
                        world.data,
                        &ausentes,
                    );
                }
                commands.push(Command::Gestao(crate::gestao::ComandoGestao::Entrosar {
                    clube,
                    entrosamento,
                }));
            }
            let mut atuaram = BTreeSet::new();
            // perf item M: a moral dos dois elencos da partida vai num lote
            // so, na ordem em que os deltas avulsos eram emitidos
            let mut lote = Vec::new();
            for atuacao in &sumula.atuacoes {
                atuaram.insert(atuacao.jogador);
                commands.push(Command::RegistrarAtuacaoDia {
                    jogador: Ref::Id(atuacao.jogador),
                    data: world.data,
                });
                let outcome = team_outcome(
                    atuacao.clube,
                    fixture.mandante,
                    fixture.visitante,
                    resultado,
                );
                let mut delta = resultado_moral(atuacao.clube, outcome);
                if atuacao.titular {
                    delta += i64::from(rules.delta_moral_titular);
                }
                if delta != 0 {
                    lote.push((atuacao.jogador, moral(delta)));
                }
            }
            for clube_id in [fixture.mandante, fixture.visitante] {
                let Ok(clube) = world.clubes.get(clube_id) else {
                    continue;
                };
                let outcome =
                    team_outcome(clube_id, fixture.mandante, fixture.visitante, resultado);
                let delta = resultado_moral(clube_id, outcome) + i64::from(rules.delta_moral_banco);
                if delta == 0 {
                    continue;
                }
                for &player_id in &clube.profissionais {
                    if atuaram.contains(&player_id) {
                        continue;
                    }
                    if let Ok(player) = world.jogadores.get(player_id)
                        && apto(player, world.data)
                    {
                        lote.push((player_id, moral(delta)));
                    }
                }
            }
            if !lote.is_empty() {
                commands.push(Command::AjustarJogadores(lote));
            }
        }
        commands
    }
}

/// Fechamento diario da barreira `Club`: recupera condicao em dias sem jogo,
/// desconta lesoes ativas (`desde <= D`) e suspensoes em jogos do clube, e
/// atualiza `forma` pelas ultimas notas validas (ignorando `"s/n"`).
pub struct DailyRecovery;

impl System for DailyRecovery {
    fn stage(&self) -> Stage {
        Stage::Club
    }

    fn tag(&self) -> SystemTag {
        SystemTag::Clube
    }

    fn run(&self, world: &World) -> Vec<Command> {
        let rules = &world.regras_jogadores.recuperacao;
        let mut jogos_por_clube: BTreeMap<ClubId, u8> = BTreeMap::new();
        for (_, fixture) in world.partidas.iter() {
            if fixture.data == world.data && fixture.resultado.is_some() {
                for clube in [fixture.mandante, fixture.visitante] {
                    let count = jogos_por_clube.entry(clube).or_insert(0);
                    *count = count.saturating_add(1);
                }
            }
        }
        let mut jogos_do_clube_por_jogador: BTreeMap<PlayerId, u8> = BTreeMap::new();
        for (club_id, club) in world.clubes.iter() {
            if let Some(&jogos) = jogos_por_clube.get(&club_id) {
                for &player_id in club.profissionais.iter().chain(&club.juniores) {
                    let count = jogos_do_clube_por_jogador.entry(player_id).or_insert(0);
                    *count = count.saturating_add(jogos);
                }
            }
        }

        // perf item M: um `AjustarJogadores` por faixa de IDs, as faixas em
        // paralelo (AD-10) e concatenadas em ordem; os campos de cada atleta
        // sao independentes e nenhum outro sistema da etapa mexe neles, entao
        // a faixa (e nao o clube) nao muda o resultado e cobre os sem clube
        let jogadores: Vec<_> = world.jogadores.iter().collect();
        let faixas: Vec<_> = jogadores.chunks(FAIXA_RECUPERACAO).collect();
        par_map_sorted(&faixas, |faixa| {
            let lote: Vec<_> = faixa
                .iter()
                .map(|&(id, p)| {
                    (
                        id,
                        recuperar(world, rules, &jogos_do_clube_por_jogador, id, p),
                    )
                })
                .filter(|(_, a)| !a.vazio())
                .collect();
            (!lote.is_empty()).then_some(Command::AjustarJogadores(lote))
        })
        .into_iter()
        .flatten()
        .collect()
    }
}

/// Atletas por lote da recuperacao diaria: grande o bastante para poucos
/// comandos, pequeno o bastante para dividir o trabalho entre as threads.
const FAIXA_RECUPERACAO: usize = 1024;

/// A recuperacao do dia de um atleta: condicao em dia sem jogo, desconto de
/// lesao e suspensao ativas e a forma pelas ultimas notas.
fn recuperar(
    world: &World,
    rules: &RecoveryRules,
    jogos_do_clube_por_jogador: &BTreeMap<PlayerId, u8>,
    player_id: PlayerId,
    player: &Player,
) -> AjusteJogador {
    let mut a = AjusteJogador::default();
    let jogou_hoje = player.estado.atuou_no_dia == Some(world.data);
    if !jogou_hoje && player.estado.condicao < 100 {
        let idade = player.idade_em(world.data);
        a.condicao =
            i64::from(rules.ganho_condicao_para(player.atributos.fisicos.resistencia, idade));
    }
    if player.estado.lesao > 0 && player.estado.lesao_desde.is_none_or(|d| d <= world.data) {
        a.lesao = 1;
    }
    if player.estado.suspensao > 0
        && player
            .estado
            .suspensao_desde
            .is_none_or(|d| d <= world.data)
        && let Some(&jogos) = jogos_do_clube_por_jogador.get(&player_id)
    {
        a.suspensao = jogos;
    }
    if let Some(meias) = player
        .notas_temporada
        .forma_meias_estrelas(rules.janela_forma)
    {
        let nova_forma = meias.saturating_mul(5);
        if nova_forma != player.estado.forma {
            a.forma = Some(nova_forma);
        }
    }
    a
}

/// Item 7 de 17/12/2026: os atletas do `clube` que nao atuaram na partida
/// da `sumula` porque nao podiam (lesao, suspensao, convocacao) ou estavam
/// cansados (condicao abaixo da `condicao_rodizio` das Leis da partida, a
/// mesma da escalacao automatica), em ordem de ID. Roda na `PostMatch`,
/// antes da recuperacao do dia: a lesao e a suspensao cumpridas hoje e a
/// condicao ainda sao as de antes do jogo.
fn ausentes(world: &World, regras: &str, clube: ClubId, sumula: &crate::Sumula) -> Vec<PlayerId> {
    let Ok(c) = world.clubes.get(clube) else {
        return Vec::new();
    };
    let limite = world
        .conjunto(regras)
        .map_or(0, |r| r.tatica.condicao_rodizio);
    let mut v: Vec<PlayerId> = c
        .profissionais
        .iter()
        .chain(&c.juniores)
        .copied()
        .filter(|&id| sumula.atuacoes.iter().all(|a| a.jogador != id))
        .filter(|&id| {
            world.jogadores.get(id).is_ok_and(|p| {
                !apto(p, world.data)
                    || p.estado.condicao < limite
                    || (c.selecao.is_none() && world.convocado(id, world.data))
            })
        })
        .collect();
    v.sort_unstable();
    v
}

/// Um ajuste so de moral.
fn moral(delta: i64) -> AjusteJogador {
    AjusteJogador {
        moral: delta,
        ..AjusteJogador::default()
    }
}

fn outcome_moral_delta(outcome: TeamOutcome, rules: &RecoveryRules) -> i64 {
    match outcome {
        TeamOutcome::Vitoria => i64::from(rules.delta_moral_vitoria),
        TeamOutcome::Derrota => i64::from(rules.delta_moral_derrota),
        TeamOutcome::Empate => 0,
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::match_sim::tests::world;
    use crate::{
        Atuacao, CoreError, Date, MAX_JANELA_FORMA, MatchId, MatchResult, MatchState, PostMatch,
        Sumula, apply, run_day,
    };

    type TestResult = Result<(), CoreError>;

    fn set_age(world: &mut World, id: PlayerId, idade: u8) -> TestResult {
        let data = world.data;
        let nasc = Date::new(data.year() - i32::from(idade), data.month(), data.day())?;
        world.jogadores.get_mut(id)?.nascimento = nasc;
        Ok(())
    }

    #[test]
    fn rest_day_recovers_condition_and_match_day_skips_recovery() -> TestResult {
        let mut w = world()?;
        let id = PlayerId(0);
        set_age(&mut w, id, 23)?;
        {
            let p = w.jogadores.get_mut(id)?;
            p.atributos.fisicos.resistencia = 82;
            p.estado.condicao = 68;
        }
        let jogou = PlayerId(1);
        set_age(&mut w, jogou, 23)?;
        {
            let p = w.jogadores.get_mut(jogou)?;
            p.atributos.fisicos.resistencia = 82;
            p.estado.condicao = 68;
            p.estado.atuou_no_dia = Some(w.data);
        }

        let ganho_esperado = w.regras_jogadores.recuperacao.ganho_condicao_para(82, 23);
        assert!(ganho_esperado > 0);

        run_day(&mut w, &[&DailyRecovery])?;
        assert_eq!(
            w.jogadores.get(id)?.estado.condicao,
            (68 + ganho_esperado).min(100)
        );
        // Quem atuou em D nao recupera condicao no proprio dia D.
        assert_eq!(w.jogadores.get(jogou)?.estado.condicao, 68);

        // Em D+1 sem jogar, ambos recuperam e saturam em 100.
        run_day(&mut w, &[&DailyRecovery])?;
        assert_eq!(w.jogadores.get(id)?.estado.condicao, 100);
        assert_eq!(
            w.jogadores.get(jogou)?.estado.condicao,
            (68 + ganho_esperado).min(100)
        );
        Ok(())
    }

    #[test]
    fn young_player_recovers_more_than_veteran() -> TestResult {
        let mut w = world()?;
        let jovem = PlayerId(0);
        let veterano = PlayerId(1);
        set_age(&mut w, jovem, 21)?;
        set_age(&mut w, veterano, 35)?;
        for id in [jovem, veterano] {
            let p = w.jogadores.get_mut(id)?;
            p.atributos.fisicos.resistencia = 75;
            p.estado.condicao = 60;
        }

        run_day(&mut w, &[&DailyRecovery])?;
        let cond_jovem = w.jogadores.get(jovem)?.estado.condicao;
        let cond_veterano = w.jogadores.get(veterano)?.estado.condicao;
        assert!(
            cond_jovem > cond_veterano,
            "jovem ({cond_jovem}) deveria recuperar mais que veterano ({cond_veterano})"
        );
        Ok(())
    }

    #[test]
    fn injury_and_suspension_countdown_respect_d_plus_1() -> TestResult {
        let mut w = world()?;
        let hoje = w.data;
        let amanha = hoje.add_days(1)?;
        let depois = hoje.add_days(2)?;

        // Lesao ativa (desde <= D) com 1 dia -> zera ao fim de D, liberando em D+1.
        let lesao_ativa = PlayerId(0);
        {
            let p = w.jogadores.get_mut(lesao_ativa)?;
            p.estado.lesao = 1;
            p.estado.lesao_desde = Some(hoje);
        }
        // Lesao nova (desde = D+1) com 1 dia -> nao desconta em D; bloqueia em D+1; libera em D+2.
        let lesao_nova = PlayerId(1);
        {
            let p = w.jogadores.get_mut(lesao_nova)?;
            p.estado.lesao = 1;
            p.estado.lesao_desde = Some(amanha);
        }
        // Suspensao ativa de jogador cujo clube jogou em D -> desconta 1.
        let susp_clube_jogou = PlayerId(2);
        {
            let p = w.jogadores.get_mut(susp_clube_jogou)?;
            p.estado.suspensao = 1;
            p.estado.suspensao_desde = Some(hoje);
        }
        // Suspensao ativa de jogador cujo clube NAO jogou em D -> mantem 1.
        let susp_clube_folgou = PlayerId(22); // clube 2
        {
            let p = w.jogadores.get_mut(susp_clube_folgou)?;
            p.estado.suspensao = 1;
            p.estado.suspensao_desde = Some(hoje);
        }
        // Marca partida 0 (clube 0 x clube 1) como realizada em D.
        w.partidas.get_mut(MatchId(0))?.resultado = Some(MatchResult {
            gols_mandante: 1,
            gols_visitante: 0,
            acrescimos: [2, 3],
            penaltis: None,
            vencedor_desempate: None,
        });

        run_day(&mut w, &[&DailyRecovery])?;
        assert_eq!(w.jogadores.get(lesao_ativa)?.estado.lesao, 0);
        assert_eq!(w.jogadores.get(lesao_ativa)?.estado.lesao_desde, None);
        assert!(apto(w.jogadores.get(lesao_ativa)?, amanha));

        assert_eq!(w.jogadores.get(lesao_nova)?.estado.lesao, 1);
        assert_eq!(
            w.jogadores.get(lesao_nova)?.estado.lesao_desde,
            Some(amanha)
        );
        assert!(!apto(w.jogadores.get(lesao_nova)?, amanha));

        assert_eq!(w.jogadores.get(susp_clube_jogou)?.estado.suspensao, 0);
        assert_eq!(
            w.jogadores.get(susp_clube_jogou)?.estado.suspensao_desde,
            None
        );
        assert!(apto(w.jogadores.get(susp_clube_jogou)?, amanha));

        assert_eq!(w.jogadores.get(susp_clube_folgou)?.estado.suspensao, 1);

        // Em D+1 a lesao_nova desconta e libera para D+2.
        run_day(&mut w, &[&DailyRecovery])?;
        assert_eq!(w.jogadores.get(lesao_nova)?.estado.lesao, 0);
        assert_eq!(w.jogadores.get(lesao_nova)?.estado.lesao_desde, None);
        assert!(apto(w.jogadores.get(lesao_nova)?, depois));
        Ok(())
    }

    #[test]
    fn post_match_injury_starts_on_d_plus_1_and_is_not_decremented_same_day() -> TestResult {
        let mut w = world()?;
        let amanha = w.data.add_days(1)?;
        let id = PlayerId(0);
        w.partidas.get_mut(MatchId(0))?.resultado = Some(MatchResult {
            gols_mandante: 1,
            gols_visitante: 0,
            acrescimos: [2, 3],
            penaltis: None,
            vencedor_desempate: None,
        });
        w.pos_jogo = vec![Sumula {
            partida: MatchId(0),
            atuacoes: vec![Atuacao {
                clube: ClubId(0),
                titular: true,
                minutos: 60,
                lesao_dias: 3,
                ..Atuacao::nova(id)
            }],
        }];
        run_day(
            &mut w,
            &[&PostMatch { seed: 0 }, &PostMatchRecovery, &DailyRecovery],
        )?;
        let p = w.jogadores.get(id)?;
        // Nao descontou em D pois lesao_desde == D+1.
        assert_eq!(p.estado.lesao, 3);
        assert_eq!(p.estado.lesao_desde, Some(amanha));
        assert!(!apto(p, amanha));
        // Nao recuperou condicao em D pois atuou na partida.
        assert!(p.estado.condicao < 100);
        Ok(())
    }

    /// Story 20.4: entre rivais o resultado pesa `moral_pct` na moral, e o
    /// classico gera evento no feed.
    #[test]
    fn classico_pesa_na_moral_e_vai_ao_feed() -> TestResult {
        let base = |rivais: bool| -> Result<World, CoreError> {
            let mut w = world()?;
            if rivais {
                w.clubes.get_mut(ClubId(0))?.rivais = vec![ClubId(1)];
            }
            w.partidas.get_mut(MatchId(0))?.resultado = Some(MatchResult {
                gols_mandante: 1,
                gols_visitante: 0,
                acrescimos: [0, 0],
                penaltis: None,
                vencedor_desempate: None,
            });
            w.jogadores.get_mut(PlayerId(0))?.estado.moral = 50;
            w.pos_jogo = vec![Sumula {
                partida: MatchId(0),
                atuacoes: vec![Atuacao {
                    clube: ClubId(0),
                    titular: false,
                    minutos: 90,
                    ..Atuacao::nova(PlayerId(0))
                }],
            }];
            Ok(w)
        };
        let (mut comum, mut classico) = (base(false)?, base(true)?);
        assert!(classico.classico(classico.partidas.get(MatchId(0))?));
        assert!(classico.rivais(ClubId(1), ClubId(0)));
        run_day(&mut comum, &[&PostMatchRecovery])?;
        run_day(&mut classico, &[&PostMatchRecovery])?;
        let ganho = |w: &World| -> Result<i64, CoreError> {
            Ok(i64::from(w.jogadores.get(PlayerId(0))?.estado.moral) - 50)
        };
        let pct = i64::from(uaifoot_rules::ClassicoRules::default().moral_pct);
        assert!(ganho(&comum)? > 0);
        assert_eq!(ganho(&classico)?, ganho(&comum)? * pct / 100);

        let mut w = base(true)?;
        run_day(&mut w, &[&crate::PostMatch { seed: 0 }])?;
        assert!(w.eventos.iter().any(|e| matches!(
            e.kind,
            crate::GameEventKind::ClassicoDisputado {
                mandante: ClubId(0),
                ..
            }
        )));
        Ok(())
    }

    #[test]
    fn moral_saturates_at_extremes_on_win_and_loss() -> TestResult {
        let mut w = world()?;
        // Clube 0 vence Clube 1 por 2x0.
        w.partidas.get_mut(MatchId(0))?.resultado = Some(MatchResult {
            gols_mandante: 2,
            gols_visitante: 0,
            acrescimos: [2, 3],
            penaltis: None,
            vencedor_desempate: None,
        });
        let titular_vencedor = PlayerId(0); // clube 0
        let reserva_perdedor = PlayerId(12); // clube 1, nao entrou na sumula
        let reserva_perdedor_zero = PlayerId(13); // clube 1, moral = 1
        w.jogadores.get_mut(titular_vencedor)?.estado.moral = 98;
        w.jogadores.get_mut(reserva_perdedor)?.estado.moral = 3;
        w.jogadores.get_mut(reserva_perdedor_zero)?.estado.moral = 1;

        w.pos_jogo = vec![Sumula {
            partida: MatchId(0),
            atuacoes: vec![
                Atuacao {
                    clube: ClubId(0),
                    titular: true,
                    minutos: 90,
                    ..Atuacao::nova(titular_vencedor)
                },
                Atuacao {
                    clube: ClubId(1),
                    titular: true,
                    minutos: 90,
                    ..Atuacao::nova(PlayerId(11))
                },
            ],
        }];

        let mut outro = w.clone();
        run_day(&mut w, &[&PostMatchRecovery])?;
        run_day(&mut outro, &[&PostMatchRecovery])?;
        assert_eq!(w, outro);

        assert_eq!(w.jogadores.get(titular_vencedor)?.estado.moral, 100);
        assert_eq!(w.jogadores.get(reserva_perdedor)?.estado.moral, 0);
        assert_eq!(w.jogadores.get(reserva_perdedor_zero)?.estado.moral, 0);
        Ok(())
    }

    /// Item 14 da 4.3: cada jogo grava o entrosamento dos dois times; a
    /// mesma escalacao sobe, e o time bem entrosado ganha moral a mais.
    #[test]
    fn jogo_com_a_mesma_escalacao_sobe_o_entrosamento_e_a_moral() -> TestResult {
        use crate::gestao::entrosamento::{Entrosamento, NEUTRO, valor};
        let base = || -> Result<World, CoreError> {
            let mut w = world()?;
            w.partidas.get_mut(MatchId(0))?.resultado = Some(MatchResult {
                gols_mandante: 1,
                gols_visitante: 1,
                acrescimos: [0, 0],
                penaltis: None,
                vencedor_desempate: None,
            });
            w.jogadores.get_mut(PlayerId(0))?.estado.moral = 50;
            w.pos_jogo = vec![Sumula {
                partida: MatchId(0),
                atuacoes: vec![Atuacao {
                    clube: ClubId(0),
                    titular: true,
                    minutos: 90,
                    ..Atuacao::nova(PlayerId(0))
                }],
            }];
            Ok(w)
        };
        let mut w = base()?;
        run_day(&mut w, &[&PostMatchRecovery])?;
        assert_eq!(valor(&w, ClubId(0)), NEUTRO);
        assert_eq!(w.gestao.entrosamento[&ClubId(0)].onze, [PlayerId(0)]);
        // segundo jogo, mesmo titular: sobe
        let mut w2 = base()?;
        w2.gestao.entrosamento = w.gestao.entrosamento.clone();
        run_day(&mut w2, &[&PostMatchRecovery])?;
        assert!(valor(&w2, ClubId(0)) > NEUTRO);
        // empate com o time entrosado: +1 de moral (o titular ja ganha 1)
        let mut alto = base()?;
        alto.gestao.entrosamento.insert(
            ClubId(0),
            Entrosamento {
                valor: 80,
                onze: vec![PlayerId(0)],
                ausencias: Vec::new(),
            },
        );
        run_day(&mut alto, &[&PostMatchRecovery])?;
        let moral = |w: &World| w.jogadores.get(PlayerId(0)).map(|p| p.estado.moral);
        assert_eq!(moral(&alto)?, moral(&w)? + 1);
        Ok(())
    }

    /// Item 7 de 17/12/2026: o titular que ficou de fora lesionado nao conta
    /// troca pelo substituto; o barrado apto, sim.
    #[test]
    fn substituto_do_lesionado_nao_derruba_o_entrosamento() -> TestResult {
        use crate::gestao::entrosamento::{Entrosamento, valor};
        let jogo = |lesionado: bool| -> Result<World, CoreError> {
            let mut w = world()?;
            w.partidas.get_mut(MatchId(0))?.resultado = Some(MatchResult {
                gols_mandante: 0,
                gols_visitante: 0,
                acrescimos: [0, 0],
                penaltis: None,
                vencedor_desempate: None,
            });
            if lesionado {
                w.jogadores.get_mut(PlayerId(1))?.estado.lesao = 5;
            }
            w.gestao.entrosamento.insert(
                ClubId(0),
                Entrosamento {
                    valor: 60,
                    onze: vec![PlayerId(0), PlayerId(1)],
                    ausencias: Vec::new(),
                },
            );
            let titular = |j| Atuacao {
                clube: ClubId(0),
                titular: true,
                minutos: 90,
                ..Atuacao::nova(j)
            };
            w.pos_jogo = vec![Sumula {
                partida: MatchId(0),
                atuacoes: vec![titular(PlayerId(0)), titular(PlayerId(2))],
            }];
            run_day(&mut w, &[&PostMatchRecovery])?;
            Ok(w)
        };
        let w = jogo(true)?;
        assert_eq!(valor(&w, ClubId(0)), 63);
        assert!(
            w.gestao.entrosamento[&ClubId(0)]
                .onze
                .contains(&PlayerId(1))
        );
        assert_eq!(valor(&jogo(false)?, ClubId(0)), 62);
        Ok(())
    }

    #[test]
    fn recent_form_uses_only_valid_ratings_ignoring_sn() -> TestResult {
        let mut w = world()?;
        let id = PlayerId(0);
        // Mistura notas validas (14 = 7.0, 18 = 9.0, 16 = 8.0) com "s/n" (None).
        for nota in [Some(14), None, Some(18), None, None, Some(16), None] {
            apply(
                &mut w,
                Command::RegistrarNotaJogador {
                    jogador: Ref::Id(id),
                    half_stars: nota,
                    craque: false,
                },
            )?;
        }
        run_day(&mut w, &[&DailyRecovery])?;
        // Media de [14, 18, 16] = 16 meias estrelas (8.0) -> forma = 80.
        assert_eq!(w.jogadores.get(id)?.estado.forma, 80);
        assert_eq!(
            w.jogadores
                .get(id)?
                .notas_temporada
                .forma_meias_estrelas(w.regras_jogadores.recuperacao.janela_forma),
            Some(16)
        );
        Ok(())
    }

    #[test]
    fn post_match_moral_deltas_cover_roles_unavailable_draw_and_match_state_titular() -> TestResult
    {
        // (1) Vitoria/derrota: titular, reserva utilizado (inclusive minutos == 0), banco apto e !apto.
        let mut w = world()?;
        w.partidas.get_mut(MatchId(0))?.resultado = Some(MatchResult {
            gols_mandante: 2,
            gols_visitante: 1,
            acrescimos: [2, 3],
            penaltis: None,
            vencedor_desempate: None,
        });
        let titular_win = PlayerId(0);
        let sub_win_zero_min = PlayerId(1);
        let banco_win = PlayerId(2);
        let lesionado_win = PlayerId(3);
        let titular_loss = PlayerId(11);
        let sub_loss = PlayerId(12);
        let banco_loss = PlayerId(13);
        for id in [
            titular_win,
            sub_win_zero_min,
            banco_win,
            lesionado_win,
            titular_loss,
            sub_loss,
            banco_loss,
        ] {
            w.jogadores.get_mut(id)?.estado.moral = 50;
        }
        w.jogadores.get_mut(lesionado_win)?.estado.lesao = 2;
        w.pos_jogo = vec![Sumula {
            partida: MatchId(0),
            atuacoes: vec![
                Atuacao {
                    clube: ClubId(0),
                    titular: true,
                    minutos: 90,
                    ..Atuacao::nova(titular_win)
                },
                Atuacao {
                    clube: ClubId(0),
                    titular: false,
                    minutos: 0,
                    ..Atuacao::nova(sub_win_zero_min)
                },
                Atuacao {
                    clube: ClubId(1),
                    titular: true,
                    minutos: 90,
                    ..Atuacao::nova(titular_loss)
                },
                Atuacao {
                    clube: ClubId(1),
                    titular: false,
                    minutos: 20,
                    ..Atuacao::nova(sub_loss)
                },
            ],
        }];
        let hoje = w.data;
        run_day(&mut w, &[&PostMatchRecovery])?;
        // Vitoria (+2): titular +1 => 53; sub (0 min) +0 => 52 e atuou_no_dia marcado; banco -1 => 51; !apto => 50.
        assert_eq!(w.jogadores.get(titular_win)?.estado.moral, 53);
        assert_eq!(w.jogadores.get(sub_win_zero_min)?.estado.moral, 52);
        assert_eq!(
            w.jogadores.get(sub_win_zero_min)?.estado.atuou_no_dia,
            Some(hoje)
        );
        assert_eq!(w.jogadores.get(banco_win)?.estado.moral, 51);
        assert_eq!(w.jogadores.get(lesionado_win)?.estado.moral, 50);
        // Derrota (-2): titular +1 => 49; sub +0 => 48; banco -1 => 47.
        assert_eq!(w.jogadores.get(titular_loss)?.estado.moral, 49);
        assert_eq!(w.jogadores.get(sub_loss)?.estado.moral, 48);
        assert_eq!(w.jogadores.get(banco_loss)?.estado.moral, 47);

        // (2) Empate (0): titular +1 => 51; sub +0 => 50; banco -1 => 49.
        let mut draw = world()?;
        draw.partidas.get_mut(MatchId(0))?.resultado = Some(MatchResult {
            gols_mandante: 1,
            gols_visitante: 1,
            acrescimos: [2, 3],
            penaltis: None,
            vencedor_desempate: None,
        });
        for id in [PlayerId(0), PlayerId(1), PlayerId(2)] {
            draw.jogadores.get_mut(id)?.estado.moral = 50;
        }
        draw.pos_jogo = vec![Sumula {
            partida: MatchId(0),
            atuacoes: vec![
                Atuacao {
                    clube: ClubId(0),
                    titular: true,
                    minutos: 90,
                    ..Atuacao::nova(PlayerId(0))
                },
                Atuacao {
                    clube: ClubId(0),
                    titular: false,
                    minutos: 15,
                    ..Atuacao::nova(PlayerId(1))
                },
            ],
        }];
        run_day(&mut draw, &[&PostMatchRecovery])?;
        assert_eq!(draw.jogadores.get(PlayerId(0))?.estado.moral, 51);
        assert_eq!(draw.jogadores.get(PlayerId(1))?.estado.moral, 50);
        assert_eq!(draw.jogadores.get(PlayerId(2))?.estado.moral, 49);

        // (3) MatchState marca titular = true para titulares e false para reserva que entra.
        let mut sim_w = world()?;
        let sub_id = PlayerId(88);
        let mut extra = sim_w.jogadores.get(PlayerId(0))?.clone();
        extra.estado.condicao = 100;
        sim_w.jogadores.insert(sub_id, extra)?;
        sim_w.clubes.get_mut(ClubId(0))?.profissionais.push(sub_id);
        let input = crate::match_sim::tests::input(&sim_w)?;
        let starter_id = input.mandante.titulares[0].1;
        let tired_starter = input.mandante.titulares[1].1;
        // Deixa um titular de linha cansado para garantir substituicao no segundo tempo.
        sim_w.jogadores.get_mut(tired_starter)?.estado.condicao = 20;
        let bench_id = *input
            .mandante
            .reservas
            .first()
            .ok_or(CoreError::InvalidRange)?;
        let mut state = MatchState::new(&sim_w, &input, 7)?;
        assert!(state.atuacoes.get(&starter_id).is_some_and(|a| a.titular));
        assert!(!state.atuacoes.contains_key(&bench_id));
        while state.fase != crate::MatchPhase::Encerrada {
            crate::step_minute(&sim_w, &mut state, 7)?;
        }
        let sub_atuacao = state
            .atuacoes
            .get(&bench_id)
            .ok_or(CoreError::InvalidRange)?;
        assert!(!sub_atuacao.titular);
        Ok(())
    }

    #[test]
    fn form_window_caps_at_max_and_averages_newest_janela() -> TestResult {
        let mut w = world()?;
        let id = PlayerId(0);
        // 25 notas validas: 20 notas baixas (6) seguidas de 5 notas altas (18).
        for nota in std::iter::repeat_n(6u8, 20).chain(std::iter::repeat_n(18u8, 5)) {
            apply(
                &mut w,
                Command::RegistrarNotaJogador {
                    jogador: Ref::Id(id),
                    half_stars: Some(nota),
                    craque: false,
                },
            )?;
        }
        let stats = &w.jogadores.get(id)?.notas_temporada;
        assert_eq!(stats.ultimas_notas_validas.len(), MAX_JANELA_FORMA);
        // Janela padrao = 5 => pega apenas as 5 mais recentes (todas 18).
        assert_eq!(stats.forma_meias_estrelas(5), Some(18));
        // Janela = 10 => 5x6 + 5x18 = 120 / 10 = 12.
        assert_eq!(stats.forma_meias_estrelas(10), Some(12));
        run_day(&mut w, &[&DailyRecovery])?;
        assert_eq!(w.jogadores.get(id)?.estado.forma, 90);
        Ok(())
    }

    #[test]
    fn age_before_birthday_uses_lower_age_band_and_multi_match_day_decrements_all() -> TestResult {
        let mut w = world()?;
        // Data do mundo: 2027-01-15. Nascimento em 2003-01-16 => ainda tem 23 anos (faixa 0..=23).
        // Nascimento em 2003-01-15 => ja fez 24 anos (faixa 24..=28).
        let antes_niver = PlayerId(0);
        let no_niver = PlayerId(1);
        let hoje = w.data;
        let amanha_mes_dia = hoje.add_days(1)?;
        w.jogadores.get_mut(antes_niver)?.nascimento = Date::new(
            hoje.year() - 24,
            amanha_mes_dia.month(),
            amanha_mes_dia.day(),
        )?;
        w.jogadores.get_mut(no_niver)?.nascimento =
            Date::new(hoje.year() - 24, hoje.month(), hoje.day())?;
        assert_eq!(w.jogadores.get(antes_niver)?.idade_em(hoje), 23);
        assert_eq!(w.jogadores.get(no_niver)?.idade_em(hoje), 24);
        for id in [antes_niver, no_niver] {
            let p = w.jogadores.get_mut(id)?;
            p.atributos.fisicos.resistencia = 75;
            p.estado.condicao = 60;
        }
        // Suspensao de 2 jogos com o clube 0 concluindo 2 partidas no mesmo dia D.
        let susp = PlayerId(2);
        {
            let p = w.jogadores.get_mut(susp)?;
            p.estado.suspensao = 2;
            p.estado.suspensao_desde = Some(hoje);
        }
        let placar = Some(MatchResult {
            gols_mandante: 1,
            gols_visitante: 0,
            acrescimos: [2, 3],
            penaltis: None,
            vencedor_desempate: None,
        });
        w.partidas.get_mut(MatchId(0))?.resultado = placar;
        w.partidas.get_mut(MatchId(1))?.mandante = ClubId(0);
        w.partidas.get_mut(MatchId(1))?.visitante = ClubId(3);
        w.partidas.get_mut(MatchId(1))?.resultado = placar;

        run_day(&mut w, &[&DailyRecovery])?;
        assert!(
            w.jogadores.get(antes_niver)?.estado.condicao
                > w.jogadores.get(no_niver)?.estado.condicao
        );
        assert_eq!(w.jogadores.get(susp)?.estado.suspensao, 0);
        assert_eq!(w.jogadores.get(susp)?.estado.suspensao_desde, None);
        Ok(())
    }

    proptest! {
        #[test]
        fn condition_and_moral_deltas_always_saturate_in_0_100(
            inicial_cond in 0u8..=100,
            inicial_moral in 0u8..=100,
            deltas in proptest::collection::vec(-500i64..=500, 1..12),
        ) {
            let mut w = world().map_err(|e| TestCaseError::fail(e.to_string()))?;
            let id = PlayerId(0);
            {
                let p = w.jogadores.get_mut(id).map_err(|e| TestCaseError::fail(e.to_string()))?;
                p.estado.condicao = inicial_cond;
                p.estado.moral = inicial_moral;
            }
            let mut esp_cond = i128::from(inicial_cond);
            let mut esp_moral = i128::from(inicial_moral);
            for d in deltas {
                apply(&mut w, Command::DeltaCondicao { jogador: Ref::Id(id), delta: d })
                    .map_err(|e| TestCaseError::fail(e.to_string()))?;
                apply(&mut w, Command::DeltaMoral { jogador: Ref::Id(id), delta: d })
                    .map_err(|e| TestCaseError::fail(e.to_string()))?;
                esp_cond = (esp_cond + i128::from(d)).clamp(0, 100);
                esp_moral = (esp_moral + i128::from(d)).clamp(0, 100);
                let p = w.jogadores.get(id).map_err(|e| TestCaseError::fail(e.to_string()))?;
                prop_assert_eq!(i128::from(p.estado.condicao), esp_cond);
                prop_assert_eq!(i128::from(p.estado.moral), esp_moral);
            }
        }

        #[test]
        fn recovery_table_is_monotonic_in_stamina_and_youth(
            r1 in 1u8..=99,
            r2 in 1u8..=99,
            i1 in 15u8..=45,
            i2 in 15u8..=45,
        ) {
            let rules = RecoveryRules::default();
            let (r_lo, r_hi) = if r1 <= r2 { (r1, r2) } else { (r2, r1) };
            let (i_young, i_old) = if i1 <= i2 { (i1, i2) } else { (i2, i1) };
            prop_assert!(rules.ganho_condicao_para(r_hi, i_young) >= rules.ganho_condicao_para(r_lo, i_young));
            prop_assert!(rules.ganho_condicao_para(r_lo, i_young) >= rules.ganho_condicao_para(r_lo, i_old));
        }

        #[test]
        fn form_ignores_any_number_of_sn_entries(
            validas in proptest::collection::vec(1u8..=20, 1..=20),
            sn_count in 0usize..=10,
            janela in 1u8..=20,
        ) {
            let mut sem_sn = crate::SeasonRatingStats::default();
            let mut com_sn = crate::SeasonRatingStats::default();
            for (idx, &nota) in validas.iter().enumerate() {
                sem_sn.registrar(Some(nota));
                com_sn.registrar(Some(nota));
                if idx < sn_count {
                    com_sn.registrar(None);
                }
            }
            prop_assert_eq!(
                sem_sn.forma_meias_estrelas(janela),
                com_sn.forma_meias_estrelas(janela)
            );
        }
    }

    /// O caminho antigo do perf item M: cada lote desdobrado nos comandos
    /// avulsos, um por atleta e por campo, na ordem das entradas.
    fn por_jogador(c: Command) -> Vec<Command> {
        let Command::AjustarJogadores(lote) = c else {
            return vec![c];
        };
        let mut v = Vec::new();
        for (id, a) in lote {
            let jogador = Ref::Id(id);
            if a.moral != 0 {
                v.push(Command::DeltaMoral {
                    jogador,
                    delta: a.moral,
                });
            }
            if a.condicao != 0 {
                v.push(Command::DeltaCondicao {
                    jogador,
                    delta: a.condicao,
                });
            }
            if a.pontos != [0; 3] {
                v.push(Command::Gestao(crate::gestao::ComandoGestao::Treinar {
                    jogador: id,
                    pontos: a.pontos,
                }));
            }
            if a.lesao > 0 {
                v.push(Command::DecrementarLesao {
                    jogador,
                    dias: a.lesao,
                });
            }
            if a.suspensao > 0 {
                v.push(Command::DecrementarSuspensao {
                    jogador,
                    jogos: a.suspensao,
                });
            }
            if let Some(forma) = a.forma {
                v.push(Command::AtualizarForma { jogador, forma });
            }
        }
        v
    }

    /// Um sistema com a saida desdobrada por [`por_jogador`].
    struct PorJogador<'a>(&'a dyn System);

    impl System for PorJogador<'_> {
        fn stage(&self) -> Stage {
            self.0.stage()
        }

        fn tag(&self) -> SystemTag {
            self.0.tag()
        }

        fn run(&self, world: &World) -> Vec<Command> {
            self.0
                .run(world)
                .into_iter()
                .flat_map(por_jogador)
                .collect()
        }

        fn try_run(&self, world: &World) -> Result<Vec<Command>, CoreError> {
            Ok(self
                .0
                .try_run(world)?
                .into_iter()
                .flat_map(por_jogador)
                .collect())
        }
    }

    /// Perf item M: treino e recuperacao em lote dao, dia a dia, o mesmo
    /// mundo e os mesmos eventos que os comandos avulsos por atleta.
    #[test]
    fn batched_adjustments_match_the_per_player_path() -> Result<(), Box<dyn std::error::Error>> {
        // os sistemas que mexem em atletas: o mundo de teste nao tem o
        // resto (carreira, competicoes) montado
        let seed = 42;
        let partidas = crate::MatchDay { seed };
        let pos_jogo = PostMatch { seed };
        let treinos = crate::Treinos { seed };
        let financas = crate::gestao::financas::Financas { seed };
        let lote: [&dyn System; 6] = [
            &partidas,
            &pos_jogo,
            &PostMatchRecovery,
            &treinos,
            &DailyRecovery,
            &financas,
        ];
        let avulsos: Vec<PorJogador<'_>> = lote.iter().map(|&s| PorJogador(s)).collect();
        let avulsos: Vec<&dyn System> = avulsos.iter().map(|s| s as &dyn System).collect();

        let mut novo = world()?;
        // condicao e moral no meio da faixa, para a saturacao nao esconder
        // diferencas, e uma lesao e uma suspensao para descontar
        for (n, (_, p)) in (0u8..).zip(novo.jogadores.iter_mut()) {
            p.estado.condicao = 60 + n % 41;
            p.estado.moral = 40 + n % 61;
        }
        novo.jogadores.get_mut(PlayerId(3))?.estado.lesao = 4;
        novo.jogadores.get_mut(PlayerId(5))?.estado.suspensao = 2;
        // metade das partidas fica para daqui a tres dias: jogo, treino e
        // folga se alternam
        let depois = novo.data.add_days(3)?;
        for n in 2..4 {
            novo.partidas.get_mut(MatchId(n))?.data = depois;
        }
        let mut antigo = novo.clone();
        let mut lotes = 0;
        for _ in 0..21 {
            lotes += lote
                .iter()
                .flat_map(|s| s.run(&novo))
                .filter(|c| matches!(c, Command::AjustarJogadores(_)))
                .count();
            let e_novo = run_day(&mut novo, &lote)?;
            let e_antigo = run_day(&mut antigo, &avulsos)?;
            assert_eq!(e_novo, e_antigo);
            assert_eq!(
                postcard::to_allocvec(&novo)?,
                postcard::to_allocvec(&antigo)?
            );
        }
        // os lotes de fato rodaram, com jogo, treino e recuperacao
        assert!(lotes > 21);
        assert!(!novo.gestao.treino_pontos.is_empty());
        Ok(())
    }
}

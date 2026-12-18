use super::*;
use crate::match_sim::tests::world;
use crate::{Command, System, apply};

#[test]
fn players_without_contract_get_one_and_expired_ones_leave_or_renew() -> Result<(), CoreError> {
    let mut w = world()?;
    let sistema = MercadoDia { seed: 1 };
    for c in sistema.run(&w) {
        apply(&mut w, c)?;
    }
    let (id, k) = w
        .mercado
        .contratos
        .iter()
        .next()
        .map(|(i, k)| (*i, *k))
        .ok_or(CoreError::InvalidRange)?;
    assert!(k.salario.0 > 0 && k.fim > w.data);
    assert_eq!(clube_de(&w, id), Some(k.clube));
    // o contrato vence hoje: a IA renova ou libera, nunca deixa vencido
    w.mercado
        .contratos
        .get_mut(&id)
        .ok_or(CoreError::InvalidRange)?
        .fim = w.data;
    for c in sistema.run(&w) {
        apply(&mut w, c)?;
    }
    match w.mercado.contratos.get(&id) {
        Some(k) => assert!(k.fim > w.data),
        None => assert!(w.mercado.livres.contains(&id) && clube_de(&w, id).is_none()),
    }
    Ok(())
}

#[test]
fn payroll_uses_contract_salaries() -> Result<(), CoreError> {
    let mut w = world()?;
    w.mercado.contratos = contratos_iniciais(&w);
    let (&id, k) = w
        .mercado
        .contratos
        .iter()
        .next()
        .ok_or(CoreError::InvalidRange)?;
    let clube = k.clube;
    let antes = financas::folha(&w, &financas::regras(&w), clube);
    w.mercado
        .contratos
        .get_mut(&id)
        .ok_or(CoreError::InvalidRange)?
        .salario
        .0 += 1_000;
    let depois = financas::folha(&w, &financas::regras(&w), clube);
    assert_eq!(depois.0 - antes.0, 1_000);
    let _ = Command::AdvanceDate;
    Ok(())
}

#[test]
fn closed_window_only_allows_free_agents_and_pre_contracts() -> Result<(), CoreError> {
    let mut w = world()?;
    w.mercado.contratos = contratos_iniciais(&w);
    let (&alvo, k) = w
        .mercado
        .contratos
        .iter()
        .next()
        .ok_or(CoreError::InvalidRange)?;
    let outro = w
        .clubes
        .iter()
        .map(|(id, _)| id)
        .find(|&c| c != k.clube)
        .ok_or(CoreError::InvalidRange)?;
    w.data = Date::new(2027, 5, 10)?;
    assert!(!ofertas::janela_aberta(&w, w.data));
    assert!(matches!(
        ofertas::validar_contratacao(&w, outro, alvo, false),
        Err(crate::CoreError::AcaoInvalida {
            motivo: "janela fechada: só atletas sem contrato"
        })
    ));
    assert!(ofertas::validar_contratacao(&w, outro, alvo, true).is_ok());
    w.data = Date::new(2027, 7, 1)?;
    assert!(ofertas::janela_aberta(&w, w.data));
    assert!(ofertas::validar_contratacao(&w, outro, alvo, false).is_ok());
    assert_eq!(
        ofertas::proxima_janela(&w, Date::new(2027, 9, 1)?),
        Date::new(2028, 1, 5)?
    );
    Ok(())
}

/// `leilao::proximo_lance` (achado 5 da revisão de testes): sem lance, é o
/// mínimo; com lance, é o líder mais o passo (ao menos 100), igual à conta
/// exata sempre que ela cabe em `i64` e saturada quando não cabe.
#[test]
fn proximo_lance_e_a_conta_exata_ou_satura() -> Result<(), CoreError> {
    use proptest::prelude::*;
    use proptest::strategy::ValueTree;
    use proptest::test_runner::TestRunner;

    use super::leilao::Leilao;
    use crate::ClubId;

    // um mundo só para todos os casos (montar um por caso é caro): só o
    // `leilao_incremento_bps` muda; por isso o laço à mão, sem `proptest!`
    let mut w = world()?;
    let valor = prop_oneof![0i64..1_000_000_000_000, any::<i64>(), Just(i64::MAX)];
    let caso = (valor.clone(), proptest::option::of(valor), any::<u16>());
    let mut runner = TestRunner::deterministic();
    for _ in 0..1_024 {
        let (minimo, lider, bps) = caso
            .new_tree(&mut runner)
            .map_err(|_| CoreError::InvalidRange)?
            .current();
        for r in w.regras.values_mut() {
            r.mercado.leilao_incremento_bps = bps;
        }
        let l = Leilao {
            id: 1,
            jogador: PlayerId(1),
            vendedor: ClubId(1),
            lance_minimo: Money(minimo),
            lider: lider.map(|v| (ClubId(2), Money(v))),
            prazo: w.data,
        };
        let lance = l.proximo_lance(&w).0;
        let produto = i128::from(minimo) * i128::from(bps);
        let exato = lider.map_or(i128::from(minimo), |v| {
            i128::from(v) + (produto / 10_000).max(100)
        });
        let caso = format!("minimo {minimo}, lider {lider:?}, bps {bps}");
        if i64::try_from(produto).is_ok()
            && let Ok(e) = i64::try_from(exato)
        {
            assert_eq!(lance, e, "{caso}");
        }
        if let Some(v) = lider {
            assert!(lance > v || lance == i64::MAX, "{caso}");
        } else {
            assert_eq!(lance, minimo, "{caso}");
        }
    }
    Ok(())
}

/// Item 7 de 17/12/2026: o elenco do usuário (clube 0) numa segunda-feira,
/// com contratos assentados (400 dias) longe do fim, satisfação `s` e
/// `jogos` partidas do clube nos últimos dias, todas com os 11 em campo.
mod semana_do_usuario {
    use super::*;
    use crate::gestao::entrosamento::Entrosamento;
    use crate::{ClubId, Fixture, MatchId, MatchResult, PlayerMatchRating, TipoPartida};

    const CLUBE: ClubId = ClubId(0);

    fn cenario(s: u8, jogos: u32) -> Result<World, CoreError> {
        let (mut w, _) = crate::career::confidence::tests::mundo()?;
        while w.data.weekday() != crate::Weekday::Segunda {
            w.data = w.data.add_days(1)?;
        }
        w.mercado.contratos = contratos_iniciais(&w);
        let elenco = w.clubes.get(CLUBE)?.profissionais.clone();
        for &j in &elenco {
            let k = w
                .mercado
                .contratos
                .get_mut(&j)
                .ok_or(CoreError::InvalidRange)?;
            k.inicio = w.data.add_days(-400)?;
            k.fim = w.data.add_days(1_000)?;
            // todos iguais: ninguém ganha menos que a média dos colegas
            k.salario = Money(100_000);
            w.mercado.satisfacao.insert(j, s);
        }
        for n in 0..jogos {
            let fixture = Fixture {
                // um jogo a cada 3 dias, o mais recente ontem
                data: w.data.add_days(-1 - 3 * i32::try_from(n).unwrap_or(0))?,
                mandante: CLUBE,
                visitante: ClubId(1),
                tipo: TipoPartida::Amistoso,
                regras: "padrao".to_owned(),
                fase: None,
                resultado: Some(MatchResult {
                    gols_mandante: 1,
                    gols_visitante: 1,
                    acrescimos: [0, 0],
                    penaltis: None,
                    vencedor_desempate: None,
                }),
                notas: elenco
                    .iter()
                    .map(|&player_id| PlayerMatchRating {
                        player_id,
                        half_stars: Some(12),
                        items: Vec::new(),
                        is_man_of_the_match: false,
                    })
                    .collect(),
                publico: 0,
            };
            w.partidas.insert(MatchId(n), fixture)?;
        }
        Ok(w)
    }

    fn semana(w: &World) -> Vec<Command> {
        let mut out = Vec::new();
        satisfacao::semana(w, &mut out);
        out
    }

    fn aumentos(out: &[Command]) -> usize {
        out.iter()
            .filter(|c| {
                matches!(
                    c,
                    Command::Mercado(ComandoMercado::AbrirItem {
                        assunto: Assunto::Pedido {
                            pedido: TipoPedido::Aumento,
                            ..
                        },
                        ..
                    })
                )
            })
            .count()
    }

    fn satisfacao_nova(out: &[Command], jogador: PlayerId) -> Option<u8> {
        out.iter().rev().find_map(|c| match c {
            Command::Mercado(ComandoMercado::Satisfacao(v)) => {
                v.iter().find(|(id, _)| *id == jogador).map(|&(_, s)| s)
            }
            _ => None,
        })
    }

    #[test]
    fn nenhum_pedido_de_aumento_antes_de_10_jogos() -> Result<(), CoreError> {
        // satisfação abaixo de `satisfacao_pedido` (35) e acima da saída (20)
        assert_eq!(aumentos(&semana(&cenario(28, 9)?)), 0);
        assert!(aumentos(&semana(&cenario(28, 10)?)) > 0);
        // os 10 contam desde o contrato: o recém-renovado espera de novo
        let mut w = cenario(28, 12)?;
        for k in w.mercado.contratos.values_mut() {
            k.inicio = w.data.add_days(-10)?;
        }
        assert_eq!(aumentos(&semana(&w)), 0);
        Ok(())
    }

    #[test]
    fn um_pedido_de_aumento_por_semestre_salvo_contrato_perto_do_fim() -> Result<(), CoreError> {
        let mut w = cenario(50, 12)?;
        let craque = w.clubes.get(CLUBE)?.profissionais[0];
        // joga bem e ganha abaixo da média do elenco
        for _ in 0..5 {
            apply(
                &mut w,
                Command::RegistrarNotaJogador {
                    jogador: crate::Ref::Id(craque),
                    half_stars: Some(16),
                    craque: false,
                },
            )?;
        }
        if let Some(k) = w.mercado.contratos.get_mut(&craque) {
            k.salario = Money(50_000);
        }
        assert_eq!(aumentos(&semana(&w)), 1);
        // satisfeito (acima de 60), mesmo jogando bem, não pede
        w.mercado.satisfacao.insert(craque, 70);
        assert_eq!(aumentos(&semana(&w)), 0);
        w.mercado.satisfacao.insert(craque, 50);
        // pediu há 100 dias, antes dos 12 jogos: só no semestre seguinte
        w.mercado
            .ultimo_aumento
            .insert(craque, w.data.add_days(-100)?);
        assert_eq!(aumentos(&semana(&w)), 0);
        // com o contrato dentro do primeiro alerta (12 meses), pode
        if let Some(k) = w.mercado.contratos.get_mut(&craque) {
            k.fim = w.data.add_days(200)?;
        }
        assert_eq!(aumentos(&semana(&w)), 1);
        Ok(())
    }

    #[test]
    fn titular_fora_por_lesao_nao_perde_satisfacao_pelos_jogos() -> Result<(), CoreError> {
        let mut w = cenario(70, 4)?;
        let elenco = w.clubes.get(CLUBE)?.profissionais.clone();
        let (lesionado, barrado) = (elenco[0], elenco[1]);
        // nenhum dos dois atuou nos 4 jogos; só o lesionado estava fora
        // sem poder jogar
        let mut ausencias = Vec::new();
        for (_, f) in w.partidas.iter_mut() {
            f.notas
                .retain(|n| n.player_id != lesionado && n.player_id != barrado);
            ausencias.push((f.data, lesionado));
        }
        ausencias.sort_unstable();
        w.gestao.entrosamento.insert(
            CLUBE,
            Entrosamento {
                valor: 50,
                onze: Vec::new(),
                ausencias,
            },
        );
        let out = semana(&w);
        let s = |j| satisfacao_nova(&out, j).ok_or(CoreError::InvalidRange);
        // sem o −2 de quem joga menos que o esperado
        assert!(s(lesionado)? >= 70, "lesionado caiu: {}", s(lesionado)?);
        assert!(s(barrado)? < 70);
        Ok(())
    }

    #[test]
    fn queda_semanal_da_satisfacao_e_limitada() -> Result<(), CoreError> {
        let mut w = cenario(50, 4)?;
        let estrela = w.clubes.get(CLUBE)?.profissionais[0];
        // estrela sem jogar (−4), mal paga (−2), sem o número (−2) e com o
        // técnico de Gestão de elenco baixa: bem mais que 3 somados
        w.mercado.estrelas.insert(estrela);
        for (_, f) in w.partidas.iter_mut() {
            f.notas.retain(|n| n.player_id != estrela);
        }
        if let Some(k) = w.mercado.contratos.get_mut(&estrela) {
            k.salario = Money(1_000);
        }
        let out = semana(&w);
        assert_eq!(
            satisfacao_nova(&out, estrela),
            Some(50 - satisfacao::QUEDA_MAXIMA_SEMANA as u8)
        );
        Ok(())
    }
}

//! Épico 11 de ponta a ponta: negociação do usuário e o mercado da IA.

use uaifoot_core::mercado::{Assunto, Fase, PedidoMercado, TipoOferta, ofertas};
use uaifoot_core::{ClubId, EventKind, InboxOptionId, Money, PlayerId, UserCommand};

use crate::views::gestao::tests::{TestResult, jogo};
use crate::{AdvanceOutcome, GameSession};

/// O jogo do usuário com a janela sempre aberta e caixa de sobra.
pub(super) fn mercado_aberto() -> Result<GameSession, Box<dyn std::error::Error>> {
    let mut st = jogo()?.sim_state().clone();
    for r in st.world.regras.values_mut() {
        r.mercado.janelas = [((1, 1), (12, 31)); 2];
    }
    if let Some(f) = st.world.gestao.financas.get_mut(&ClubId(0)) {
        f.caixa = Money(1_000_000_000_000);
    }
    Ok(GameSession::from_sim_state(st))
}

/// Avança um dia, pulando a partida do usuário.
pub(super) fn dia(s: &mut GameSession) -> TestResult {
    if let AdvanceOutcome::PreMatch(_) = s.advance()? {
        s.pular_partida()?;
    }
    Ok(())
}

fn item_da_fase(s: &GameSession, fase: Fase) -> Option<uaifoot_core::InboxItemId> {
    s.sim_state()
        .world
        .mercado
        .itens
        .iter()
        .find(|(_, a)| matches!(a, Assunto::Oferta { fase: f, .. } if *f == fase))
        .map(|(id, _)| *id)
}

#[test]
fn a_full_negotiation_club_then_player_moves_the_player_and_the_money() -> TestResult {
    let mut s = mercado_aberto()?;
    let w = &s.sim_state().world;
    let alvo: PlayerId = w.clubes.get(ClubId(1))?.profissionais[0];
    let valor = ofertas::pedido_do_clube(w, alvo);
    let caixa = w.gestao.financas[&ClubId(0)].caixa;
    s.send(UserCommand::Mercado(PedidoMercado::Propor {
        jogador: alvo,
        tipo: TipoOferta::Compra,
        valor,
        parcelas: 2,
        revenda_bps: 0,
        bonus: Money::ZERO,
    }))?;
    // o clube responde em dois dias: acordo, falta o atleta
    let mut pessoal = None;
    for _ in 0..4 {
        dia(&mut s)?;
        pessoal = item_da_fase(&s, Fase::Pessoal);
        if pessoal.is_some() {
            break;
        }
    }
    let pessoal = pessoal.ok_or("o clube não aceitou")?;
    s.send(UserCommand::Responder {
        id: pessoal,
        opcao: InboxOptionId(0),
        negociacao: None,
    })?;
    for _ in 0..6 {
        dia(&mut s)?;
    }
    let w = &s.sim_state().world;
    assert!(w.clubes.get(ClubId(0))?.profissionais.contains(&alvo));
    assert_eq!(w.mercado.contratos[&alvo].clube, ClubId(0));
    assert!(w.mercado.ofertas.is_empty());
    assert_eq!(w.mercado.parcelas.len(), 1);
    assert!(w.gestao.financas[&ClubId(0)].caixa < caixa);
    let transferiu = w
        .eventos
        .iter()
        .any(|e| e.kind.kind() == EventKind::Mercado);
    assert!(transferiu);
    assert!(w.recordes.maior_transferencia.is_some());
    Ok(())
}

/// G11: a proposta com o contrato do atleta junto pula o passo "acerte com
/// o atleta": o clube de acordo repassa os termos e ele chega sem a Caixa.
#[test]
fn a_proposal_with_terms_goes_to_the_player_without_the_inbox_step() -> TestResult {
    let mut s = mercado_aberto()?;
    let w = &s.sim_state().world;
    let alvo: PlayerId = w.clubes.get(ClubId(1))?.profissionais[0];
    let valor = ofertas::pedido_do_clube(w, alvo);
    let termos = ofertas::exigencia(w, alvo, ClubId(0));
    s.send(UserCommand::Mercado(PedidoMercado::ProporComTermos {
        jogador: alvo,
        tipo: TipoOferta::Compra,
        valor,
        parcelas: 1,
        revenda_bps: 0,
        bonus: Money::ZERO,
        termos,
    }))?;
    for _ in 0..10 {
        dia(&mut s)?;
        assert!(
            item_da_fase(&s, Fase::Pessoal).is_none(),
            "pediu o contrato na Caixa"
        );
    }
    let w = &s.sim_state().world;
    assert_eq!(w.mercado.contratos[&alvo].clube, ClubId(0));
    assert_eq!(w.mercado.contratos[&alvo].salario, termos.salario);
    Ok(())
}

/// G11 (14B): numa contraproposta do clube a uma proposta com termos, os
/// termos do atleta não se perdem: aceitando o valor pedido, eles vão
/// direto ao atleta, sem o passo "acerte com o atleta" na Caixa.
#[test]
fn the_terms_survive_the_club_counteroffer() -> TestResult {
    let mut s = mercado_aberto()?;
    let w = &s.sim_state().world;
    let alvo: PlayerId = w.clubes.get(ClubId(1))?.profissionais[0];
    let pedido = ofertas::pedido_do_clube(w, alvo);
    let mut termos = ofertas::exigencia(w, alvo, ClubId(0));
    // um salário acima do pedido: o atleta aceita, e dá para conferir que é este
    termos.salario = Money(termos.salario.0 + 1_000);
    // 80% do pedido: o vendedor contrapropõe (de 70% para cima)
    s.send(UserCommand::Mercado(PedidoMercado::ProporComTermos {
        jogador: alvo,
        tipo: TipoOferta::Compra,
        valor: Money(pedido.0 * 8 / 10),
        parcelas: 1,
        revenda_bps: 0,
        bonus: Money::ZERO,
        termos,
    }))?;
    let mut contra = None;
    for _ in 0..4 {
        dia(&mut s)?;
        contra = item_da_fase(&s, Fase::ContrapropostaClube);
        if contra.is_some() {
            break;
        }
    }
    let contra = contra.ok_or("o clube não contrapropôs")?;
    s.send(UserCommand::Responder {
        id: contra,
        opcao: InboxOptionId(0),
        negociacao: None,
    })?;
    for _ in 0..10 {
        dia(&mut s)?;
        assert!(
            item_da_fase(&s, Fase::Pessoal).is_none(),
            "os termos se perderam: pediu o contrato na Caixa"
        );
    }
    let w = &s.sim_state().world;
    assert_eq!(w.mercado.contratos[&alvo].clube, ClubId(0));
    assert_eq!(w.mercado.contratos[&alvo].salario, termos.salario);
    Ok(())
}

/// Bug da Contratações (16/12): a resposta a uma fase vai para a fila do dia;
/// a aba Propostas mostra o pendente na hora, e não os botões de novo.
#[test]
fn the_proposals_view_shows_the_queued_answer_until_the_day_turns() -> TestResult {
    use crate::views::propostas_view;
    let mut s = mercado_aberto()?;
    let w = &s.sim_state().world;
    let alvo: PlayerId = w.clubes.get(ClubId(1))?.profissionais[0];
    let valor = ofertas::pedido_do_clube(w, alvo);
    s.send(UserCommand::Mercado(PedidoMercado::Propor {
        jogador: alvo,
        tipo: TipoOferta::Compra,
        valor,
        parcelas: 1,
        revenda_bps: 0,
        bonus: Money::ZERO,
    }))?;
    let mut pessoal = None;
    for _ in 0..4 {
        dia(&mut s)?;
        pessoal = item_da_fase(&s, Fase::Pessoal);
        if pessoal.is_some() {
            break;
        }
    }
    let pessoal = pessoal.ok_or("o clube não aceitou")?;
    let linha = |s: &GameSession| {
        propostas_view(&s.sim_state().world)
            .into_iter()
            .find(|x| x.jogador == alvo)
    };
    assert_eq!(linha(&s).ok_or("sem a linha")?.resposta_na_fila, None);
    s.send(UserCommand::Responder {
        id: pessoal,
        opcao: InboxOptionId(0),
        negociacao: None,
    })?;
    let l = linha(&s).ok_or("sem a linha")?;
    assert_eq!(
        (l.item.map(|i| i.0), l.resposta_na_fila),
        (Some(pessoal), Some(InboxOptionId(0)))
    );
    Ok(())
}

#[test]
fn a_low_bid_is_refused_and_the_window_and_budget_are_checked() -> TestResult {
    let mut s = mercado_aberto()?;
    let alvo = s.sim_state().world.clubes.get(ClubId(1))?.profissionais[0];
    s.send(UserCommand::Mercado(PedidoMercado::Propor {
        jogador: alvo,
        tipo: TipoOferta::Compra,
        valor: Money(1),
        parcelas: 1,
        revenda_bps: 0,
        bonus: Money::ZERO,
    }))?;
    for _ in 0..3 {
        dia(&mut s)?;
    }
    let w = &s.sim_state().world;
    assert!(w.mercado.ofertas.is_empty());
    assert!(
        w.mercado
            .itens
            .values()
            .any(|a| matches!(a, Assunto::Aviso { .. }))
    );
    // orçamento estourado é recusado na entrada (com a janela aberta: fechada,
    // a recusa viria da janela e não provaria o orçamento)
    let mut j = mercado_aberto()?;
    let r = j.send(UserCommand::Mercado(PedidoMercado::Propor {
        jogador: alvo,
        tipo: TipoOferta::Compra,
        valor: Money(i64::MAX / 4),
        parcelas: 1,
        revenda_bps: 0,
        bonus: Money::ZERO,
    }));
    assert!(matches!(
        r,
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "acima do orçamento de reforços"
            }
        ))
    ));
    Ok(())
}

#[test]
fn pre_contract_only_in_the_last_months_and_the_player_arrives_at_the_end() -> TestResult {
    let s = mercado_aberto()?;
    let mut st = s.sim_state().clone();
    let alvo = st.world.clubes.get(ClubId(1))?.profissionais[1];
    let pedido = |j| {
        UserCommand::Mercado(PedidoMercado::Propor {
            jogador: j,
            tipo: TipoOferta::PreContrato,
            valor: Money::ZERO,
            parcelas: 1,
            revenda_bps: 0,
            bonus: Money::ZERO,
        })
    };
    assert!(matches!(
        GameSession::from_sim_state(st.clone()).send(pedido(alvo)),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "pré-contrato só nos últimos 6 meses de contrato"
            }
        ))
    ));
    let fim = st.world.data.add_days(60)?;
    st.world
        .mercado
        .contratos
        .get_mut(&alvo)
        .ok_or("sem contrato")?
        .fim = fim;
    let mut s = GameSession::from_sim_state(st);
    s.send(pedido(alvo))?;
    dia(&mut s)?;
    let item = item_da_fase(&s, Fase::Pessoal).ok_or("sem item do atleta")?;
    s.send(UserCommand::Responder {
        id: item,
        opcao: InboxOptionId(0),
        negociacao: None,
    })?;
    for _ in 0..4 {
        dia(&mut s)?;
    }
    let o = s
        .sim_state()
        .world
        .mercado
        .ofertas
        .values()
        .next()
        .copied()
        .ok_or("negociação sumiu")?;
    assert_eq!(
        o.etapa,
        uaifoot_core::mercado::Etapa::Fechada {
            em: fim,
            termos: match o.etapa {
                uaifoot_core::mercado::Etapa::Fechada { termos, .. } => termos,
                _ => return Err("não fechou".into()),
            }
        }
    );
    Ok(())
}

#[test]
fn a_junior_from_another_club_costs_the_training_compensation() -> TestResult {
    let mut s = mercado_aberto()?;
    let w = &s.sim_state().world;
    let junior = *w
        .clubes
        .iter()
        .filter(|(id, _)| *id != ClubId(0))
        .find_map(|(_, c)| c.juniores.first())
        .ok_or("sem júnior")?;
    let dono = w.mercado.contratos[&junior].clube;
    let valor = ofertas::compensacao_formacao(w, junior);
    assert_eq!(ofertas::pedido_do_clube(w, junior), valor);
    s.send(UserCommand::Mercado(PedidoMercado::Propor {
        jogador: junior,
        tipo: TipoOferta::Compra,
        valor,
        parcelas: 1,
        revenda_bps: 0,
        bonus: Money::ZERO,
    }))?;
    for _ in 0..3 {
        dia(&mut s)?;
    }
    let item = item_da_fase(&s, Fase::Pessoal).ok_or("o clube não aceitou")?;
    s.send(UserCommand::Responder {
        id: item,
        opcao: InboxOptionId(0),
        negociacao: None,
    })?;
    for _ in 0..5 {
        dia(&mut s)?;
    }
    let w = &s.sim_state().world;
    assert_eq!(w.mercado.contratos[&junior].clube, ClubId(0));
    let f = &w.gestao.financas[&dono];
    let vendas = |l: &std::collections::BTreeMap<_, Money>| {
        l.get(&uaifoot_core::gestao::financas::Categoria::Vendas)
            .map_or(0, |v| v.0)
    };
    let total = vendas(&f.mes) + f.historico.iter().map(|r| vendas(&r.linhas)).sum::<i64>();
    assert_eq!(total, valor.0);

    Ok(())
}

#[test]
fn contratacoes_views_filter_the_search_and_list_the_open_negotiations() -> TestResult {
    use crate::views::{BuscaFiltro, busca_view, observados_view, propostas_view};
    let mut s = mercado_aberto()?;
    let w = &s.sim_state().world;
    let (todos, total) = busca_view(w, &BuscaFiltro::default(), 10);
    assert!(total > 10 && todos.len() == 10);
    // nenhum do próprio elenco e da maior força para a menor
    assert!(
        todos
            .iter()
            .all(|l| l.clube.as_ref().map(|c| c.0) != Some(ClubId(0)))
    );
    assert!(todos.windows(2).all(|p| p[0].forca >= p[1].forca));
    let filtro = BuscaFiltro {
        setor: Some(0),
        idade_max: Some(25),
        ..BuscaFiltro::default()
    };
    let (gols, _) = busca_view(w, &filtro, 50);
    assert!(gols.iter().all(|l| l.pos == "GOL" && l.idade <= 25));
    let alvo = todos[0].jogador;
    s.send(UserCommand::Clube(
        uaifoot_core::PedidoClube::AlternarObservado { jogador: alvo },
    ))?;
    assert_eq!(observados_view(&s.sim_state().world)[0].jogador, alvo);
    let valor = ofertas::pedido_do_clube(&s.sim_state().world, alvo);
    s.send(UserCommand::Mercado(PedidoMercado::Propor {
        jogador: alvo,
        tipo: TipoOferta::Compra,
        valor,
        parcelas: 1,
        revenda_bps: 0,
        bonus: Money::ZERO,
    }))?;
    dia(&mut s)?;
    let p = propostas_view(&s.sim_state().world);
    assert!(p.iter().any(|x| x.jogador == alvo && !x.recebida));
    Ok(())
}

#[test]
fn the_market_observe_request_uses_the_single_gestao_list() -> TestResult {
    let mut s = mercado_aberto()?;
    let alvo: PlayerId = s.sim_state().world.clubes.get(ClubId(1))?.profissionais[0];
    for _ in 0..2 {
        s.send(UserCommand::Mercado(PedidoMercado::Observar {
            jogador: alvo,
            sim: true,
        }))?;
        dia(&mut s)?;
        // pedir de novo não desmarca: o pedido diz o estado, não alterna
        assert!(s.sim_state().world.gestao.observados.contains(&alvo));
    }
    s.send(UserCommand::Mercado(PedidoMercado::Observar {
        jogador: alvo,
        sim: false,
    }))?;
    dia(&mut s)?;
    assert!(!s.sim_state().world.gestao.observados.contains(&alvo));
    Ok(())
}

#[test]
fn the_ai_market_moves_players_between_ai_clubs_and_leaks_rumors() -> TestResult {
    use uaifoot_core::GameEventKind;
    use uaifoot_core::mercado::EventoMercado as E;
    // a folha do pack mini passa muito a cota de TV: sem soltar o teto de
    // folha a IA não contrataria ninguém
    let mut st = mercado_aberto()?.sim_state().clone();
    for r in st.world.regras.values_mut() {
        r.financas.folha_teto_receita_bps = u16::MAX;
    }
    let mut s = GameSession::from_sim_state(st);
    for _ in 0..20 {
        dia(&mut s)?;
        let w = &s.sim_state().world;
        // nenhum atleta em dois elencos
        let mut vistos = std::collections::BTreeSet::new();
        for (_, c) in w.clubes.iter().filter(|(_, c)| c.selecao.is_none()) {
            for j in c.profissionais.iter().chain(&c.juniores) {
                assert!(vistos.insert(*j), "atleta em dois elencos");
            }
        }
    }
    // os eventos da temporada se acumulam: conta no fim
    let (mut transferencias, mut rumores) = (0, 0);
    for e in &s.sim_state().world.eventos {
        match e.kind {
            GameEventKind::Mercado(E::Transferencia { clube, .. }) if clube != ClubId(0) => {
                transferencias += 1;
            }
            GameEventKind::Mercado(E::Rumor { .. }) => rumores += 1,
            _ => {}
        }
    }
    assert!(transferencias > 0, "a IA não negociou");
    assert!(rumores > 0, "nenhum rumor ({transferencias} transf.)");
    Ok(())
}

#[test]
fn an_unhappy_player_asks_and_the_answer_moves_his_satisfaction() -> TestResult {
    use uaifoot_core::mercado::Assunto;
    let s = mercado_aberto()?;
    let mut st = s.sim_state().clone();
    let elenco = st.world.clubes.get(ClubId(0))?.profissionais.clone();
    // abaixo da saída (20): no começo do jogo ninguém tem os 10 jogos que o
    // pedido de aumento exige (item 7 de 17/12/2026)
    for &j in &elenco {
        st.world.mercado.satisfacao.insert(j, 15);
    }
    let mut s = GameSession::from_sim_state(st);
    let mut item = None;
    for _ in 0..8 {
        dia(&mut s)?;
        item = s
            .sim_state()
            .world
            .mercado
            .itens
            .iter()
            .find_map(|(id, a)| match a {
                Assunto::Pedido { jogador, .. } => Some((*id, *jogador)),
                _ => None,
            });
        if item.is_some() {
            break;
        }
    }
    let (id, jogador) = item.ok_or("nenhum pedido em uma semana")?;
    s.send(UserCommand::Responder {
        id,
        opcao: InboxOptionId(1),
        negociacao: None,
    })?;
    dia(&mut s)?;
    let w = &s.sim_state().world;
    assert!(w.mercado.promessas.iter().any(|p| p.jogador == jogador));
    assert!(!w.mercado.itens.contains_key(&id));
    assert!(w.mercado.ultimo_pedido.contains_key(&jogador));
    Ok(())
}

#[test]
fn auto_renewal_under_the_ceiling_and_a_fine_for_a_suspended_player() -> TestResult {
    use uaifoot_core::gestao::financas::Categoria;
    use uaifoot_core::mercado::pedidos::multa_possivel;
    let s = mercado_aberto()?;
    let mut st = s.sim_state().clone();
    let elenco = st.world.clubes.get(ClubId(0))?.profissionais.clone();
    let (renova, multado) = (elenco[0], elenco[1]);
    let fim = st.world.data.add_days(100)?;
    st.world
        .mercado
        .contratos
        .get_mut(&renova)
        .ok_or("sem contrato")?
        .fim = fim;
    st.world.jogadores.get_mut(multado)?.estado.suspensao = 1;
    let mut s = GameSession::from_sim_state(st);
    let w = &s.sim_state().world;
    let teto = multa_possivel(w, multado).ok_or("não pode multar")?;
    // acima do teto a fila recusa
    assert!(matches!(
        s.send(UserCommand::Mercado(PedidoMercado::Multar {
            jogador: multado,
            valor: Money(teto.0 + 1),
        })),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "multa acima do teto do salário"
            }
        ))
    ));
    s.send(UserCommand::Mercado(PedidoMercado::Multar {
        jogador: multado,
        valor: teto,
    }))?;
    s.send(UserCommand::Mercado(PedidoMercado::RenovacaoAutomatica {
        teto: Some(Money(1_000_000_000)),
    }))?;
    dia(&mut s)?;
    dia(&mut s)?;
    let w = &s.sim_state().world;
    assert!(w.mercado.contratos[&renova].fim > fim, "não renovou");
    let f = &w.gestao.financas[&ClubId(0)];
    let multas = f
        .mes
        .get(&Categoria::Multas)
        .copied()
        .unwrap_or(Money::ZERO)
        .0
        + f.historico
            .iter()
            .map(|r| r.linhas.get(&Categoria::Multas).map_or(0, |v| v.0))
            .sum::<i64>();
    assert_eq!(multas, teto.0);
    assert!(uaifoot_core::mercado::satisfacao::atual(w, multado) < 60);
    assert!(multa_possivel(w, multado).is_none(), "uma multa por mês");
    Ok(())
}

#[test]
fn fr62_retiring_a_veteran_boosts_the_successor_and_makes_a_coach() -> TestResult {
    use uaifoot_core::mercado::pedidos::{IDADE_APOSENTAR, IDADE_SUCESSOR};
    let s = mercado_aberto()?;
    let mut st = s.sim_state().clone();
    let elenco = st.world.clubes.get(ClubId(0))?.profissionais.clone();
    let (velho, jovem, maduro) = (elenco[0], elenco[1], elenco[2]);
    let hoje = st.world.data;
    let nascido = |anos: u8| uaifoot_core::Date::new(hoje.year() - i32::from(anos) - 1, 1, 1);
    st.world.jogadores.get_mut(velho)?.nascimento = nascido(IDADE_APOSENTAR)?;
    st.world.jogadores.get_mut(jovem)?.nascimento = nascido(IDADE_SUCESSOR - 3)?;
    st.world.jogadores.get_mut(jovem)?.estado.moral = 50;
    st.world.jogadores.get_mut(maduro)?.nascimento = nascido(IDADE_SUCESSOR + 1)?;
    let tecnicos = st.world.tecnicos.len();
    let mut s = GameSession::from_sim_state(st);
    // o jovem nao se aposenta, e quem passou da idade de sucessor nao sucede
    let pedido =
        |jogador, sucessor| UserCommand::Mercado(PedidoMercado::Aposentar { jogador, sucessor });
    assert!(matches!(
        s.send(pedido(jovem, None)),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "o atleta ainda não tem idade para se aposentar"
            }
        ))
    ));
    assert!(matches!(
        s.send(pedido(velho, Some(maduro))),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "o sucessor precisa ser jovem"
            }
        ))
    ));
    s.send(pedido(velho, Some(jovem)))?;
    dia(&mut s)?;
    let w = &s.sim_state().world;
    assert!(w.jogadores.get(velho)?.aposentado);
    assert!(!w.clubes.get(ClubId(0))?.profissionais.contains(&velho));
    assert!(!w.mercado.contratos.contains_key(&velho), "segue na folha");
    assert!(w.jogadores.get(jovem)?.estado.moral > 50);
    assert!(w.gestao.treino_pontos.contains_key(&jovem));
    let nome = w.jogadores.get(velho)?.nome;
    assert_eq!(w.tecnicos.len(), tecnicos + 1);
    assert!(w.tecnicos.iter().any(|(_, t)| t.nome == nome));
    Ok(())
}

/// Story 19.1: o lance do usuário lidera e, no prazo, leva o atleta com o
/// aviso na Caixa; a IA cobre lances e abre leilões na janela.
#[test]
fn story_19_1_the_highest_bid_at_the_deadline_wins_the_auction() -> TestResult {
    use uaifoot_core::mercado::{Aviso, Leilao};
    let s = mercado_aberto()?;
    let mut st = s.sim_state().clone();
    for r in st.world.regras.values_mut() {
        r.mercado.chance_lance_ia_bps = 0;
        r.mercado.chance_leilao_bps = 0;
    }
    let alvo = st.world.clubes.get(ClubId(1))?.profissionais[0];
    let prazo = st.world.data.add_days(2)?;
    st.world.mercado.leiloes.push(Leilao {
        id: 0,
        jogador: alvo,
        vendedor: ClubId(1),
        lance_minimo: Money(1_000_000),
        lider: None,
        prazo,
    });
    st.world.mercado.prox_leilao = 1;
    let mut s = GameSession::from_sim_state(st);
    let lance = |valor| UserCommand::Mercado(PedidoMercado::Lance { leilao: 0, valor });
    // abaixo do mínimo e proposta direta pelo atleta em leilão: recusados
    assert!(matches!(
        s.send(lance(Money(999_999))),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "lance abaixo do mínimo"
            }
        ))
    ));
    let propor = PedidoMercado::Propor {
        jogador: alvo,
        tipo: TipoOferta::Compra,
        valor: Money(1),
        parcelas: 1,
        revenda_bps: 0,
        bonus: Money::ZERO,
    };
    assert!(matches!(
        s.send(UserCommand::Mercado(propor)),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "já há negociação por este atleta"
            }
        ))
    ));
    s.send(lance(Money(1_000_000)))?;
    dia(&mut s)?;
    let w = &s.sim_state().world;
    assert_eq!(
        w.mercado.leiloes[0].lider,
        Some((ClubId(0), Money(1_000_000)))
    );
    // quem lidera não cobre o próprio lance
    assert!(matches!(
        s.send(lance(Money(5_000_000))),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "seu lance já lidera"
            }
        ))
    ));
    for _ in 0..3 {
        dia(&mut s)?;
    }
    let w = &s.sim_state().world;
    assert!(w.mercado.leiloes.is_empty());
    assert_eq!(w.mercado.contratos[&alvo].clube, ClubId(0));
    assert!(w.mercado.itens.values().any(|a| matches!(
        a,
        Assunto::Aviso {
            aviso: Aviso::LeilaoVencido,
            ..
        }
    )));

    // com a IA ligada, leilões abrem e recebem lances
    let s = mercado_aberto()?;
    let mut st = s.sim_state().clone();
    for r in st.world.regras.values_mut() {
        r.mercado.chance_leilao_bps = 10_000;
        r.mercado.chance_lance_ia_bps = 10_000;
        r.mercado.elenco_ideal = 0;
        r.financas.folha_teto_receita_bps = u16::MAX;
    }
    for f in st.world.gestao.financas.values_mut() {
        f.caixa = Money(1_000_000_000_000);
    }
    let mut s = GameSession::from_sim_state(st);
    let mut lances = 0;
    for _ in 0..8 {
        dia(&mut s)?;
        lances += s
            .sim_state()
            .world
            .mercado
            .leiloes
            .iter()
            .filter(|l| l.lider.is_some())
            .count();
    }
    let w = &s.sim_state().world;
    assert!(w.mercado.prox_leilao > 0, "nenhum leilão abriu");
    assert!(lances > 0, "a IA não deu lance");
    Ok(())
}

/// Story 19.2: a peneira abre no dia das regras com 3 a 5 jovens de 16 a 20
/// anos; o usuário aprova um e ele entra nos juniores; sem resposta, a
/// política padrão aprova os de maior potencial até o teto da academia.
#[test]
fn story_19_2_the_yearly_tryout_brings_youngsters_to_the_academy() -> TestResult {
    use uaifoot_core::living_world::peneira;
    let abrir = |estrangeiros: u16| -> Result<GameSession, Box<dyn std::error::Error>> {
        let mut st = jogo()?.sim_state().clone();
        let hoje = st.world.data;
        for r in st.world.regras.values_mut() {
            r.clubes.peneira.dia = (hoje.month(), hoje.day());
            r.clubes.peneira.estrangeiro_bps = estrangeiros;
        }
        // o pack mínimo tem um país só: um segundo país ativo (épico 18)
        let pais = st.world.clubes.get(ClubId(0))?.pais;
        st.world.recorte.paises_ativos = vec![pais, uaifoot_core::NationId(77)];
        let mut s = GameSession::from_sim_state(st);
        dia(&mut s)?;
        Ok(s)
    };
    let mut s = abrir(10_000)?;
    let w = &s.sim_state().world;
    let p = w.mercado.peneira.as_ref().ok_or("a peneira não abriu")?;
    assert!((3..=5).contains(&p.candidatos.len()));
    let pais = w.clubes.get(ClubId(0))?.pais;
    for c in &p.candidatos {
        assert!((16..=20).contains(&c.jogador.idade_em(w.data)));
        assert_eq!(
            c.jogador.pais,
            uaifoot_core::NationId(77),
            "estrangeiros com 100%"
        );
    }
    assert!(w.mercado.itens.values().any(|a| *a == Assunto::Peneira));
    let juniores = w.clubes.get(ClubId(0))?.juniores.len();
    // índice repetido ou fora da lista é recusado
    let pedido = |v: Vec<u8>| UserCommand::Mercado(PedidoMercado::Peneira { escolhidos: v });
    assert!(matches!(
        s.send(pedido(vec![0, 0])),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "candidato inválido"
            }
        ))
    ));
    assert!(matches!(
        s.send(pedido(vec![9])),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "candidato inválido"
            }
        ))
    ));
    s.send(pedido(vec![1]))?;
    dia(&mut s)?;
    let w = &s.sim_state().world;
    assert!(w.mercado.peneira.is_none());
    assert_eq!(w.clubes.get(ClubId(0))?.juniores.len(), juniores + 1);
    assert!(!w.mercado.itens.values().any(|a| *a == Assunto::Peneira));

    // sem resposta: a política padrão no vencimento do item
    let mut s = abrir(0)?;
    let w = &s.sim_state().world;
    let p = w.mercado.peneira.as_ref().ok_or("a peneira não abriu")?;
    let esperados = peneira::escolha_padrao(w, p).len();
    assert!(p.candidatos.iter().all(|c| c.jogador.pais == pais));
    let juniores = w.clubes.get(ClubId(0))?.juniores.len();
    for _ in 0..8 {
        dia(&mut s)?;
    }
    let w = &s.sim_state().world;
    assert!(w.mercado.peneira.is_none());
    assert!(esperados > 0);
    assert!(w.clubes.get(ClubId(0))?.juniores.len() >= juniores + esperados);
    assert!(w.clubes.get(ClubId(0))?.juniores.len() <= peneira::teto(w, ClubId(0)).max(juniores));
    Ok(())
}

/// Frente M2: os clubes da IA peneiram no mesmo dia e aprovam pela política
/// padrão só para repor o elenco mínimo, com folga na folha; a reputação do
/// clube (a das vagas continentais) sobe a chance de estrangeiro, até 4
/// degraus.
#[test]
fn ai_clubs_hold_tryouts_and_reputation_brings_foreigners() -> TestResult {
    use uaifoot_core::living_world::peneira;
    let mut st = jogo()?.sim_state().clone();
    let hoje = st.world.data;
    for r in st.world.regras.values_mut() {
        r.clubes.peneira.dia = (hoje.month(), hoje.day());
    }
    let ia = ClubId(1);
    let base = peneira::chance_estrangeiro_bps(&st.world, ia);
    st.world.reputacao.insert(ia, 250);
    let r = peneira::regras(&st.world);
    assert_eq!(
        peneira::chance_estrangeiro_bps(&st.world, ia),
        base + 2 * r.estrangeiro_reputacao_bps
    );
    st.world.reputacao.insert(ia, 10_000);
    assert_eq!(
        peneira::chance_estrangeiro_bps(&st.world, ia),
        base + 4 * r.estrangeiro_reputacao_bps
    );
    // a IA peneira para repor e com folga na folha: o clube 1 fica com o
    // elenco curto, e a liga (a elite, de 2027) já vale para a cota de TV
    st.world.season = 2027;
    st.world.clubes.get_mut(ia)?.profissionais.truncate(12);
    let antes: Vec<usize> = st
        .world
        .clubes
        .iter()
        .map(|(_, c)| c.juniores.len())
        .collect();
    let mut s = GameSession::from_sim_state(st);
    dia(&mut s)?;
    let w = &s.sim_state().world;
    let mut algum = false;
    for ((id, c), n) in w.clubes.iter().zip(antes) {
        if id == ClubId(0) {
            continue;
        }
        algum |= c.juniores.len() > n;
        assert!(c.juniores.len() <= peneira::teto(w, id).max(n));
        // só repõe: não passa do mínimo do elenco
        if c.juniores.len() > n {
            assert!(c.profissionais.len() + c.juniores.len() <= 22, "{id:?}");
        }
    }
    assert!(algum, "nenhum clube da IA peneirou");
    Ok(())
}

/// V6: a estimativa segue as faixas da resposta do clube: recusa abaixo de
/// 70% do pedido, contraproposta ate ele, aceite no pedido e na multa.
#[test]
fn the_acceptance_estimate_follows_the_club_answer_bands() -> TestResult {
    use super::{RespostaEstimada, chance_de_aceite};
    let mut st = jogo()?.sim_state().clone();
    let alvo = st.world.clubes.get(ClubId(1))?.profissionais[0];
    // elenco folgado: o corte do elenco curto nao interfere
    for r in st.world.regras.values_mut() {
        r.mercado.elenco_minimo = 1;
    }
    let w = &st.world;
    let pedido = ofertas::pedido_do_clube(w, alvo).0;
    let estimar =
        |valor: i64| chance_de_aceite(w, alvo, TipoOferta::Compra, Money(valor), Money::ZERO);
    let baixa = estimar(pedido * 60 / 100).ok_or("sem estimativa")?;
    assert_eq!(
        (baixa.resposta, baixa.chance_pct),
        (RespostaEstimada::Recusa, 0)
    );
    let meio = estimar(pedido * 85 / 100).ok_or("sem estimativa")?;
    assert_eq!(meio.resposta, RespostaEstimada::Contraproposta);
    assert!((30..90).contains(&meio.chance_pct));
    let cheia = estimar(pedido).ok_or("sem estimativa")?;
    assert_eq!(
        (cheia.resposta, cheia.chance_pct),
        (RespostaEstimada::Aceita, 100)
    );
    // emprestimo nao se estima pelo valor
    assert!(
        chance_de_aceite(
            w,
            alvo,
            TipoOferta::Emprestimo { opcao: None },
            Money(1),
            Money::ZERO
        )
        .is_none()
    );
    Ok(())
}

/// Item 14 (16/12/2026): quantos pedidos de rescisão o elenco do usuário faz
/// por temporada quando o técnico deixa a Caixa vencer (a opção padrão do
/// pedido é recusar) e não mexe no time. Só medida: `cargo test --release -p
/// uaifoot-engine --lib rescisao_por_temporada -- --ignored --nocapture`;
/// `UAIFOOT_TEMPORADAS` muda o número de temporadas (padrão 2). Pack de
/// amostra, seed 3: eram 45 e 82 em 2027 e 2028; com a carência, os meses de
/// insatisfação e a queda semanal menor, 3 e 16 (os outros viram pedidos de
/// saída). Item 7 de 17/12/2026 (frente SE): também a satisfação média do
/// elenco e o entrosamento médio, nas segundas.
#[test]
#[ignore = "medida lenta: rodada à mão"]
#[expect(clippy::print_stdout, reason = "a medida é impressa")]
fn rescisao_por_temporada() -> TestResult {
    use std::collections::BTreeSet;
    use uaifoot_core::mercado::TipoPedido;
    let temporadas: u16 = std::env::var("UAIFOOT_TEMPORADAS")
        .ok()
        .and_then(|t| t.parse().ok())
        .unwrap_or(2);
    // o pack de amostra (o mínimo quase não tem jogos), usuário no clube 0
    let pack = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample");
    let (pack, _) = crate::build_pack(&crate::storage::read_pack_dir(&pack)?)?;
    let opcoes = crate::FixedSaveOptions {
        pack_id: String::new(),
        seed: 3,
        modo: crate::ModoJogo::Livre,
        selecao_alvo: None,
    };
    let ficha = crate::session::ficha_de_referencia();
    let mut s = crate::session::new_game_com_ficha(&pack, 3, opcoes, "padrao", ficha)?;
    s.send(UserCommand::EscolherClube { clube: ClubId(0) })?;
    let mut vistos = BTreeSet::new();
    let mut por_tipo = std::collections::BTreeMap::<(u16, String), u32>::new();
    // por ano: segundas, soma das satisfações médias, soma do entrosamento e
    // a menor satisfação vista
    let mut medias = std::collections::BTreeMap::<u16, (u32, u32, u32, u32)>::new();
    let (desde, mut dias) = (s.sim_state().world.data, 0u32);
    while dias < 365 * u32::from(temporadas) {
        dias += 1;
        match s.advance()? {
            AdvanceOutcome::PreMatch(_) => {
                s.pular_partida()?;
            }
            AdvanceOutcome::Bloqueado(itens) => {
                // o técnico ausente: a opção padrão de cada item urgente
                for id in itens {
                    let w = &s.sim_state().world;
                    let padrao = w.inbox.get(id).map_or(InboxOptionId(0), |i| {
                        uaifoot_core::inbox::politica_padrao_item(w, i)
                    });
                    s.send(UserCommand::Responder {
                        id,
                        opcao: padrao,
                        negociacao: None,
                    })?;
                }
            }
            _ => {}
        }
        let w = &s.sim_state().world;
        // item 7 de 17/12/2026: a satisfação média do elenco e o
        // entrosamento, medidos toda segunda depois da semana
        if w.data.weekday() == uaifoot_core::Weekday::Segunda
            && let Ok(c) = w.clubes.get(ClubId(0))
        {
            let ano = w.data.year() as u16;
            let elenco: Vec<u32> = c
                .profissionais
                .iter()
                .map(|&j| u32::from(uaifoot_core::mercado::satisfacao::atual(w, j)))
                .collect();
            let m = medias.entry(ano).or_insert((0, 0, 0, u32::MAX));
            m.0 += 1;
            m.1 += elenco.iter().sum::<u32>() / elenco.len().max(1) as u32;
            m.2 += u32::from(uaifoot_core::gestao::entrosamento::valor(w, ClubId(0)));
            m.3 = m.3.min(elenco.iter().copied().min().unwrap_or(0));
        }
        for (id, a) in &w.mercado.itens {
            if let Assunto::Pedido { pedido, .. } = a
                && vistos.insert(*id)
            {
                let t = match pedido {
                    TipoPedido::Rescisao => "rescisão",
                    TipoPedido::Saida => "saída",
                    TipoPedido::Aumento => "aumento",
                    TipoPedido::Renovacao => "renovação",
                };
                *por_tipo
                    .entry((w.data.year() as u16, t.to_owned()))
                    .or_default() += 1;
            }
        }
    }
    let fim = s.sim_state().world.data;
    println!("{dias} dias de {desde:?} a {fim:?}; pedidos do usuário por ano: {por_tipo:?}");
    for (ano, (n, sat, ent, min)) in medias {
        let n = n.max(1);
        println!(
            "{ano}: satisfação média do elenco {}, entrosamento médio {}, menor satisfação {min}",
            sat / n,
            ent / n
        );
    }
    Ok(())
}

/// Item 14: insatisfeito há pouco ou recém-contratado, o atleta pede para
/// sair, não a rescisão; meses depois, com o contrato assentado, pede.
#[test]
fn rescission_only_after_months_unhappy_and_never_early_in_the_contract() -> TestResult {
    use uaifoot_core::mercado::TipoPedido;
    let pedidos = |s: &GameSession| -> Vec<TipoPedido> {
        s.sim_state()
            .world
            .mercado
            .itens
            .values()
            .filter_map(|a| match a {
                Assunto::Pedido { pedido, .. } => Some(*pedido),
                _ => None,
            })
            .collect()
    };
    let base = mercado_aberto()?;
    let elenco = base
        .sim_state()
        .world
        .clubes
        .get(ClubId(0))?
        .profissionais
        .clone();
    let com = |antigo: bool| -> Result<GameSession, Box<dyn std::error::Error>> {
        let mut st = base.sim_state().clone();
        let hoje = st.world.data;
        let ha = |dias: i32| hoje.add_days(-dias);
        for &j in &elenco {
            st.world.mercado.satisfacao.insert(j, 5);
            if antigo {
                st.world.mercado.insatisfeito_desde.insert(j, ha(200)?);
                if let Some(k) = st.world.mercado.contratos.get_mut(&j) {
                    k.inicio = ha(400)?;
                }
            } else if let Some(k) = st.world.mercado.contratos.get_mut(&j) {
                k.inicio = hoje;
            }
        }
        Ok(GameSession::from_sim_state(st))
    };
    let (mut novo, mut antigo) = (com(false)?, com(true)?);
    // os itens vencem em dias: junta o que apareceu em cada dia da semana
    let (mut de_novo, mut de_antigo) = (Vec::new(), Vec::new());
    for _ in 0..8 {
        dia(&mut novo)?;
        dia(&mut antigo)?;
        de_novo.extend(pedidos(&novo));
        de_antigo.extend(pedidos(&antigo));
    }
    assert!(!de_novo.is_empty(), "nenhum pedido em uma semana");
    assert!(!de_novo.contains(&TipoPedido::Rescisao));
    assert!(de_antigo.contains(&TipoPedido::Rescisao));
    Ok(())
}

/// V13 (tela 70): a renovação recusada pelo atleta só volta a ser negociada
/// em 30 dias; a tela de renovação mostra o bloqueio.
#[test]
fn renovacao_recusada_so_volta_em_30_dias() -> TestResult {
    let mut s = mercado_aberto()?;
    let w = &s.sim_state().world;
    let alvo: PlayerId = w.clubes.get(ClubId(0))?.profissionais[0];
    let pedido = ofertas::exigencia(w, alvo, ClubId(0));
    // abaixo de 75% do pedido o atleta recusa sem contraproposta
    let termos = ofertas::TermosJogador {
        salario: Money(pedido.salario.0 / 2),
        ..pedido
    };
    let renovar = || {
        UserCommand::Mercado(PedidoMercado::Renovar {
            jogador: alvo,
            termos,
        })
    };
    s.send(renovar())?;
    let mut recusou = None;
    for _ in 0..10 {
        dia(&mut s)?;
        recusou = uaifoot_core::mercado::renovacao_liberada_em(&s.sim_state().world, alvo);
        if recusou.is_some() {
            break;
        }
    }
    let liberada = recusou.ok_or("o atleta nao recusou")?;
    let motivo = |s: &mut GameSession| match s.send(renovar()) {
        Err(crate::EngineError::Core(uaifoot_core::CoreError::AcaoInvalida { motivo })) => {
            Some(motivo)
        }
        _ => None,
    };
    assert_eq!(
        motivo(&mut s),
        Some("o atleta recusou a renovação há menos de 30 dias")
    );
    let tela = crate::views::confirmacoes::renovacao_view(&s.sim_state().world, alvo, None)?
        .ok_or("sem tela")?;
    assert_eq!(
        tela.bloqueio,
        Some("o atleta recusou a renovação há menos de 30 dias")
    );
    assert_eq!(tela.liberada_em, Some(liberada));
    while s.sim_state().world.data < liberada {
        dia(&mut s)?;
    }
    assert_eq!(
        uaifoot_core::mercado::renovacao_liberada_em(&s.sim_state().world, alvo),
        None
    );
    s.send(renovar())?;
    Ok(())
}

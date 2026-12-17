//! Jornadas da frente FU3 (desvios da UA e o resto da frente única de UI),
//! pelos botões da tela como as do PRD.

use super::{Ui, ate_o_ao_vivo, live_now, render};
use crate::ao_vivo::Edit;
use crate::career::Shown;
use crate::{Action, Screen};
use bevy::prelude::*;

/// Tela 55b: no compacto as velocidades e o "Pular" saem do placar e voltam
/// pelo "⋯"; as teclas seguem valendo sem o menu aberto.
#[test]
fn compacto_velocidade_e_pular_pelo_menu_mais() {
    let mut ui = ate_o_ao_vivo(7, "FU3a");
    ui.g.compact = true;
    ui.g.dirty = true;
    assert_eq!(botoes_de_ritmo(&ui), 0, "velocidade a vista no compacto");
    click!(ui, Action::Ao(Edit::Mais));
    assert!(ui.g.live.ext.mais);
    assert_eq!(botoes_de_ritmo(&ui), 4, "o menu ⋯ sem 1×, 2×, 4× e Pular");
    click!(ui, Action::Speed(4));
    assert_eq!(ui.g.live.speed, 4);
    click!(ui, Action::SkipMatch);
    assert_ne!(
        ui.g.screen,
        Screen::Live,
        "o Pular do menu nao fechou o jogo"
    );
}

/// Quantos botoes de velocidade e "Pular" a tela mostra (os nos so de
/// tecla, sem filhos, nao contam).
fn botoes_de_ritmo(ui: &Ui) -> usize {
    let mut world = render(&ui.g);
    let mut q = world.query_filtered::<&Action, With<Children>>();
    q.iter(&world)
        .filter(|a| matches!(a, Action::Speed(_) | Action::SkipMatch))
        .count()
}

/// Tela 64b: no celular a barra de postura fica numa faixa que rola para o
/// lado (nao corta) e volta onde estava depois de remontar.
#[test]
fn celular_postura_numa_faixa_que_rola() {
    let mut ui = ate_o_ao_vivo(7, "FU3b");
    ui.until(30, "time do usuario no ao vivo", |g| {
        g.career
            .as_ref()
            .and_then(|c| c.live().shown().flatten())
            .is_some_and(|m| m.user_team.is_some())
    });
    ui.g.live.paused = true;
    ui.g.compact = true;
    ui.g.phone = true;
    ui.g.live.ext.postura_x = 40.0;
    let mut world = render(&ui.g);
    let mut q = world.query_filtered::<(&ScrollPosition, &Node), With<crate::screens::ScrollX>>();
    let (pos, node) = q
        .single(&world)
        .unwrap_or_else(|e| panic!("sem a faixa da postura ({e}): {:?}", super::texts(&ui.g)));
    assert_eq!(pos.x, 40.0);
    assert_eq!(node.overflow.x, OverflowAxis::Scroll);
    // as cinco posturas seguem clicaveis dentro dela
    assert!(ui.has(|a| matches!(a, Action::Posture(_))));
}

/// Story 8.1 (tela 06b): no Elenco o jogador esconde uma coluna, ordena e
/// filtra; ao voltar a tela tudo esta como deixou e, numa sessao nova (o
/// `tabelas.txt` relido), tambem.
#[test]
fn colunas_ordem_e_filtro_voltam_na_proxima_sessao() {
    use crate::fu3::Acao;
    let mut ui = Ui::com_mercado(27, "Colunas");
    click!(ui, Action::Go(Screen::Squad));
    assert!(ui.shows("MORAL"));
    click!(ui, Action::Fu3(Acao::Colunas));
    click!(ui, Action::Fu3(Acao::Coluna(5)));
    click!(ui, Action::Fu3(Acao::Colunas));
    assert!(!ui.shows("MORAL"), "a coluna escondida segue no titulo");
    click!(ui, Action::Sort(3));
    ui.g.filter = "a".into();
    click!(ui, Action::Go(Screen::Hub));
    assert_eq!(ui.g.sort, None);
    click!(ui, Action::Go(Screen::Squad));
    assert_eq!(ui.g.sort, Some((3, false)));
    assert_eq!(ui.g.filter, "a");
    assert!(!ui.shows("MORAL"));
    // filtros da busca de Contratacoes tambem ficam
    let mut busca = ui.g.mkt.clone();
    busca.idade_max = Some(23);
    ui.g.handle(Action::MktFiltro(busca.clone()));
    // a proxima sessao le o arquivo que esta gravou
    let arquivo = ui.g.tabelas.texto();
    let mut nova = Ui::com_mercado(27, "Colunas2");
    nova.g.tabelas = crate::career::Tabelas::parse(&arquivo);
    nova.g.mkt = nova.g.tabelas.mercado.clone();
    click!(nova, Action::Go(Screen::Squad));
    assert_eq!(nova.g.sort, Some((3, false)));
    assert_eq!(nova.g.filter, "a");
    assert!(!nova.shows("MORAL"));
    assert_eq!(nova.g.mkt, busca);
    // "Restaurar padrão" volta tudo
    click!(nova, Action::Fu3(Acao::Colunas));
    click!(nova, Action::Fu3(Acao::Restaurar));
    click!(nova, Action::Fu3(Acao::Colunas));
    assert!(nova.shows("MORAL"));
    assert_eq!(nova.g.sort, None);
}

/// Stories 8.2 e 8.3 (telas 16, 16b, 17 e 17b): a aba Estaduais lista os
/// estados do pack com as divisões; a divisão abre a ficha com o cartão
/// "Sobre" (formato, desempate e zonas lidos da definição).
#[test]
fn estaduais_e_regulamento_da_competicao() {
    let mut ui = Ui::new();
    ui.new_career(7, "Estaduais");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    click!(ui, Action::Go(Screen::Table));
    click!(ui, Action::CompTab(t) if *t == usize::MAX - 1);
    for t in ["UF", "Campeão", "Vice", "SP", "RR"] {
        assert!(ui.shows(t), "sem {t} na aba Estaduais");
    }
    // a divisao de SP abre a ficha com o regulamento
    let sp = {
        let w = &ui.career().session.sim_state().world;
        w.competicoes
            .iter()
            .find(|(_, c)| c.def.estado.as_deref() == Some("SP"))
            .map(|(id, _)| id.0)
            .expect("sem estadual de SP no pack")
    };
    click!(ui, Action::OpenCompetition(x) if *x == sp);
    assert_eq!(ui.g.screen, Screen::Competition);
    assert!(ui.shows("Sobre"));
    let r = crate::fu3::regulamento(&ui.career().session.sim_state().world, sp).expect("regra");
    assert_eq!(r.uf.as_deref(), Some("SP"));
    for l in &r.linhas {
        assert!(
            ui.shows(&l.valor),
            "linha do regulamento fora da tela: {l:?}"
        );
    }
    assert!(
        r.linhas.iter().any(|l| l.rotulo == "Desempate"
            || l.rotulo == "Formato"
            || l.rotulo.starts_with("Fase")),
        "{r:?}"
    );
    // o filtro acha a UF
    click!(ui, Action::Go(Screen::Table));
    click!(ui, Action::CompTab(t) if *t == usize::MAX - 1);
    ui.g.filter = "SP".into();
    ui.g.dirty = true;
    assert!(ui.shows("SP"));
    assert!(!ui.shows("RR"), "o filtro deixou outra UF");
}

/// Story 10.6 (tela 10b): o amistoso com data, mando e adversário escolhidos
/// entra na fila como pedido e vira partida ao avançar o dia.
#[test]
fn amistoso_com_data_mando_e_adversario() {
    use crate::fu3::Acao;
    use uaifoot_core::PedidoClube;
    let mut ui = Ui::new();
    ui.new_career(7, "Amistoso");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    click!(ui, Action::Go(Screen::Training));
    let v = uaifoot_engine::views::amistosos_view(ui.career().session.sim_state()).expect("view");
    let data = v.datas_livres[5];
    let rival = v.adversarios[2].clone();
    click!(ui, Action::Fu3(Acao::AmPagina(1)));
    click!(ui, Action::Fu3(Acao::AmData(d)) if *d == data);
    click!(ui, Action::Fu3(Acao::AmFora(true)));
    click!(ui, Action::Fu3(Acao::AmRival(r)) if *r == rival.0.0);
    assert!(ui.shows("Marcar amistoso"));
    click!(ui, Action::Clube(PedidoClube::MarcarAmistoso { data: d, em_casa: false, adversario, .. })
        if *d == data && *adversario == rival.0);
    let v = uaifoot_engine::views::amistosos_view(ui.career().session.sim_state()).expect("view");
    assert!(
        v.na_fila
            .iter()
            .any(|(d, casa, n)| *d == data && !casa && *n == rival.1),
        "o pedido não entrou na fila: {:?}",
        v.na_fila
    );
}

/// Competições sem participação (tela 16c): na aba "Outras competições" os
/// países aparecem com o número de competições; só as do país aberto entram
/// na tela, e cada uma abre a ficha.
#[test]
fn competicao_sem_participacao_pelo_pais() {
    use crate::fu3::Acao;
    let mut ui = Ui::new();
    ui.new_career(7, "Outras");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    click!(ui, Action::Go(Screen::Table));
    click!(ui, Action::CompTab(t) if *t == usize::MAX);
    let mundo = ui.career().world_competitions();
    let (pais, comp) = mundo
        .iter()
        .filter(|x| !x.continental)
        .find_map(|x| Some((x.pais.clone()?, x.id.0)))
        .expect("sem competição de país");
    let abre = |ui: &Ui| ui.has(|a| matches!(a, Action::OpenCompetition(x) if *x == comp));
    assert!(
        !abre(&ui),
        "a competição do país aparece antes de abrir o país"
    );
    click!(ui, Action::Fu3(Acao::Pais(p)) if *p == pais);
    assert!(abre(&ui), "a competição não entrou com o país aberto");
    click!(ui, Action::OpenCompetition(x) if *x == comp);
    assert_eq!(ui.g.screen, Screen::Competition);
    assert_eq!(ui.g.competition, Some(comp));
}

/// Táticas na web: o arquivo escolhido no seletor do navegador (aqui, os
/// bytes de uma exportação) passa pela separação dos arquivos e aplica a
/// tática; o save ou pack no mesmo lote segue para a importação de saves.
#[test]
fn tatica_do_seletor_de_arquivos_e_aplicada() {
    use uaifoot_engine::dto::TacticChangeDto;
    let mut ui = Ui::new();
    ui.new_career(7, "TaticaWeb");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    let antes = ui
        .career()
        .tactics()
        .expect("tática")
        .panel
        .expect("painel")
        .formation_id;
    let bytes = uaifoot_engine::exportar_tatica(&ui.career().session).expect("exportar");
    // muda a formacao; a importacao tem de devolver a de antes
    click!(ui, Action::Go(Screen::Tactics));
    let outra = ui
        .actions()
        .into_iter()
        .find_map(|a| match a {
            Action::Tactic(TacticChangeDto::Formacao { formation_id }) if formation_id != antes => {
                Some(formation_id)
            }
            _ => None,
        })
        .expect("outra formação");
    ui.g.handle(Action::Tactic(TacticChangeDto::Formacao {
        formation_id: outra,
    }));
    let nome = format!("meu-time{}", crate::career::TACTIC_EXT);
    let lote = vec![(nome.clone(), bytes), ("x.uaifoot".to_owned(), vec![1, 2])];
    let (taticas, resto) = crate::career::separar_taticas(lote);
    assert_eq!(resto.len(), 1);
    ui.g.importar_taticas(taticas);
    let (msg, _) = ui.g.toast.clone().expect("sem aviso");
    assert!(msg.contains(&nome), "{msg}");
    let depois = ui
        .career()
        .tactics()
        .expect("tática")
        .panel
        .expect("painel")
        .formation_id;
    assert_eq!(depois, antes);
}

/// FU3: as tarefas de todo dia numa carreira só, pelos botões: responder a
/// Caixa, contratar, renovar, escalar, avançar até o jogo, trocar no ao vivo
/// e ver a tabela.
#[test]
fn tarefas_do_dia_a_dia_pelos_botoes() {
    use uaifoot_core::mercado::PedidoMercado as Pm;
    let mut ui = Ui::com_mercado(31, "DiaADia");
    // Caixa: a proposta recebida respondida pelo padrão
    let (item, vendido) = ui.proposta_recebida();
    click!(ui, Action::Go(Screen::Inbox));
    click!(ui, Action::InboxPick(Some(crate::screens::InboxSel::Item(x))) if *x == item);
    click!(ui, Action::Respond(i, 0) if *i == item);
    assert!(
        ui.career().blocking().is_empty(),
        "a Caixa ainda pede resposta"
    );
    // contratar: Propor na Contratações, pelo modal
    click!(ui, Action::Go(Screen::Contratacoes));
    click!(ui, Action::Um(crate::um::Acao::PropostaAbrir(_)));
    click!(ui, Action::Um(crate::um::Acao::PropostaEnviar));
    // renovar no Elenco (outro atleta: o da proposta está em negociação)
    click!(ui, Action::Go(Screen::Squad));
    // a renovação passa pela confirmação da tela 70 (frente FU2)
    click!(ui, Action::Confirmar(Some(crate::screens::Confirmar::Renovar { jogador, .. })) if *jogador != vendido);
    click!(ui, Action::Mercado(Pm::Renovar { .. }));
    // escalar pelo auxiliar na Tática
    click!(ui, Action::Go(Screen::Tactics));
    click!(ui, Action::AutoLineup);
    // avançar até o jogo e trocar com a bola rolando
    click!(ui, Action::Go(Screen::Hub));
    assert!(ui.ate_o_jogo(), "a temporada fechou antes do jogo");
    click!(ui, Action::StartMatch);
    ui.until(60, "bola rolando", |g| {
        g.career
            .as_ref()
            .and_then(|c| c.live().shown().flatten())
            .and_then(|m| m.user_team)
            .is_some_and(|t| t.can_queue)
    });
    click!(ui, Action::OpenSubs);
    click!(ui, Action::PickOut(_));
    click!(ui, Action::Ao(crate::ao_vivo::Edit::Enqueue(..)));
    assert_eq!(live_now(&ui).user_team.map_or(0, |t| t.queue.len()), 1);
    // pula para o fim, sai do pós-jogo e abre a tabela pelo menu
    click!(ui, Action::SkipMatch);
    ui.until(200, "pós-jogo", |g| g.screen == Screen::PostMatch);
    click!(ui, Action::AfterMatch);
    click!(ui, Action::Go(Screen::Table));
    let me = ui.career().my_club().expect("sem clube");
    assert!(
        ui.career()
            .my_tables()
            .iter()
            .any(|(_, t, ..)| t.iter().any(|r| r.clube == me && r.jogos >= 1)),
        "a tabela sem o jogo do usuário"
    );
}

/// FR-50 (o que faltava): a aba Propostas, o ao vivo, o pós-jogo e o fim de
/// temporada cabem em 1440x900, 1366x768, 1000x620, 360x640 e 2560x1080 (nada sai da
/// janela fora de uma área que rola).
#[test]
fn fr50_propostas_ao_vivo_pos_jogo_e_fim_de_temporada_cabem() {
    let mut ui = Ui::com_mercado(32, "FR50");
    ui.proposta_recebida();
    let tamanhos = [
        (1440, 900),
        (1366, 768),
        (1000, 620),
        (360, 640),
        (2560, 1080),
    ];
    let mut fora = Vec::new();
    let mut varre = |ui: &mut Ui| {
        for (w, h) in tamanhos {
            fora.extend(super::fora_da_janela(&mut ui.g, w, h).into_iter().take(3));
        }
    };
    click!(ui, Action::Go(Screen::Contratacoes));
    click!(ui, Action::MktTab(2));
    varre(&mut ui);
    click!(ui, Action::Go(Screen::Hub));
    assert!(ui.ate_o_jogo(), "a temporada fechou antes do jogo");
    click!(ui, Action::StartMatch);
    ui.until(60, "bola rolando", |g| {
        g.career
            .as_ref()
            .and_then(|c| c.live().shown().flatten())
            .and_then(|m| m.user_team)
            .is_some()
    });
    click!(ui, Action::TogglePause);
    // o confete do gol nasce a -10% do campo, que corta (`Overflow::clip`):
    // fora da janela so para a varredura, que nao olha o corte
    ui.g.live.goal_flash = 0.0;
    varre(&mut ui);
    click!(ui, Action::SkipMatch);
    ui.until(200, "pós-jogo", |g| g.screen == Screen::PostMatch);
    varre(&mut ui);
    // 14B: o fim de temporada (tela 29) tambem cabe
    click!(ui, Action::AfterMatch);
    ate_a_virada(&mut ui);
    assert_eq!(ui.g.screen, Screen::SeasonEnd);
    varre(&mut ui);
    assert!(fora.is_empty(), "fora da janela:\n{}", fora.join("\n"));
}

/// Avanca direto na carreira (sem a tela, como o passo `Z` do roteiro) ate
/// a virada e abre o fim de temporada: jogos simulados, pendencias na opcao
/// padrao.
fn ate_a_virada(ui: &mut Ui) {
    use crate::career::Stop;
    let c = ui.g.career.as_mut().expect("carreira aberta");
    let mut virou = false;
    for _ in 0..800 {
        match c.advance_day() {
            Ok(Stop::PreMatch) => {
                c.finish_match().expect("simula o jogo");
            }
            Ok(Stop::Blocked) => {
                for i in c.blocking() {
                    if let Some(a) = i.actions.iter().find(|a| a.is_default) {
                        c.respond(i.item_id, a.action_id).expect("responde");
                    }
                }
            }
            Ok(Stop::SeasonEnd) => {
                virou = true;
                break;
            }
            Err(e) => panic!("avanco: {e}"),
            Ok(_) => {}
        }
    }
    assert!(virou, "a temporada nao virou em 800 dias");
    ui.g.advancing = None;
    // a tela que o avanco abriria na virada (o `Stop::SeasonEnd`)
    ui.g.handle(Action::Go(Screen::SeasonEnd));
}

/// FR-50 no celular (tela 216b): a tabela ordena pela faixa "Ordenar", que
/// rola de lado; tocar de novo inverte o sentido.
#[test]
fn celular_ordena_a_tabela_pela_faixa() {
    let mut ui = Ui::new();
    ui.new_career(7, "OrdenarCel");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    ui.g.phone = true;
    click!(ui, Action::Go(Screen::Table));
    let mut w = render(&ui.g);
    let faixa = w
        .query_filtered::<(), With<crate::screens::ScrollX>>()
        .iter(&w)
        .count();
    assert!(faixa >= 1, "sem a faixa Ordenar no celular");
    assert!(!ui.shows("Clique no título de uma coluna para ordenar."));
    click!(ui, Action::Sort(3));
    let antes = ui.g.sort;
    click!(ui, Action::Sort(3));
    assert_ne!(ui.g.sort, antes, "tocar de novo não inverteu");
    assert_eq!(ui.g.sort.map(|s| s.0), Some(3));
}

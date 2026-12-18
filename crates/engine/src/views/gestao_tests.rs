//! Épico 10 de ponta a ponta: pedidos do usuário e Views da gestão.

use std::error::Error;

use uaifoot_core::{Atividade, Intensidade, PedidoClube, PlanoTreino};

use super::*;
use crate::session::{ficha_de_referencia, new_game_com_ficha};
use crate::tests::sample_files;
use crate::{FixedSaveOptions, GameSession, ModoJogo, UserCommand};

pub(crate) type TestResult = Result<(), Box<dyn Error>>;

/// O pack mínimo no modo livre, com o usuário no clube 0.
pub(crate) fn jogo() -> Result<GameSession, Box<dyn Error>> {
    let (pack, _) = crate::build_pack(&sample_files()?)?;
    let opcoes = FixedSaveOptions {
        pack_id: String::new(),
        seed: 3,
        modo: ModoJogo::Livre,
        selecao_alvo: None,
    };
    let mut s = new_game_com_ficha(&pack, 3, opcoes, "padrao", ficha_de_referencia())?;
    s.send(UserCommand::EscolherClube { clube: ClubId(0) })?;
    s.advance()?;
    Ok(s)
}

#[test]
fn the_user_sets_a_training_plan_and_sees_the_forecast() -> TestResult {
    let mut s = jogo()?;
    let v = treino_view(&s.sim_state().world).ok_or("sem clube")?;
    assert!(v.padrao);
    assert_eq!(v.semana.len(), 7);
    let plano = PlanoTreino {
        intensidade: Intensidade::Forte,
        semana: [Atividade::Fisico; 7],
        individuais: Default::default(),
    };
    s.send(UserCommand::Clube(PedidoClube::DefinirTreino {
        clube: v.clube,
        plano: Some(plano.clone()),
    }))?;
    s.advance()?;
    let v = treino_view(&s.sim_state().world).ok_or("sem clube")?;
    assert!(!v.padrao);
    assert_eq!(v.plano, plano);
    assert!(
        v.previsao
            .avisos
            .contains(&uaifoot_core::AvisoTreino::SemTatico)
    );
    // pedido de outro clube com atleta alheio é recusado na entrada
    let alheio = s.sim_state().world.clubes.get(ClubId(1))?.profissionais[0];
    let mut ruim = plano;
    ruim.individuais
        .insert(alheio, uaifoot_core::GrupoTreino::Fisico);
    assert!(matches!(
        s.send(UserCommand::Clube(PedidoClube::DefinirTreino {
            clube: v.clube,
            plano: Some(ruim),
        })),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "treino individual de atleta de outro clube"
            }
        ))
    ));
    Ok(())
}

#[test]
fn a_junior_is_promoted_before_the_next_day() -> TestResult {
    let mut s = jogo()?;
    let clube = ClubId(0);
    let junior = *s
        .sim_state()
        .world
        .clubes
        .get(clube)?
        .juniores
        .first()
        .ok_or("sem júnior")?;
    let pedido = |jogador| UserCommand::Clube(PedidoClube::PromoverJunior { clube, jogador });
    s.send(pedido(junior))?;
    assert_eq!(
        uaifoot_core::promocoes_pendentes(&s.sim_state().world),
        [junior]
    );
    s.advance()?;
    let c = s.sim_state().world.clubes.get(clube)?;
    assert!(c.profissionais.contains(&junior) && !c.juniores.contains(&junior));
    // já é profissional: o pedido repetido é recusado na entrada
    assert!(matches!(
        s.send(pedido(junior)),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "o atleta não é júnior do clube"
            }
        ))
    ));
    Ok(())
}

#[test]
fn a_friendly_is_scheduled_played_off_the_table_and_cancellable() -> TestResult {
    let mut s = jogo()?;
    let v = amistosos_view(s.sim_state()).ok_or("sem clube")?;
    let data = *v.datas_livres.get(5).ok_or("sem data")?;
    let adversario = v
        .adversarios
        .iter()
        .map(|a| a.0)
        .find(|&a| !uaifoot_core::gestao::amistosos::ocupado(&s.sim_state().world, a, data))
        .ok_or("sem adversário")?;
    let marcar = |data| {
        UserCommand::Clube(PedidoClube::MarcarAmistoso {
            clube: v.clube,
            adversario,
            data,
            em_casa: true,
        })
    };
    // passado e repetido são recusados na entrada
    assert!(matches!(
        s.send(marcar(s.sim_state().world.data)),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "data passada"
            }
        ))
    ));
    s.send(marcar(data))?;
    assert!(matches!(
        s.send(marcar(data)),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "data ocupada por outro jogo"
            }
        ))
    ));
    s.advance()?;
    let v = amistosos_view(s.sim_state()).ok_or("sem clube")?;
    let m = v
        .marcados
        .iter()
        .find(|m| m.data == data)
        .ok_or("amistoso não marcado")?;
    assert!(m.em_casa);
    s.send(UserCommand::Clube(PedidoClube::CancelarAmistoso {
        clube: v.clube,
        partida: m.partida,
    }))?;
    s.advance()?;
    let w = &s.sim_state().world;
    assert!(matches!(
        w.partidas.get(m.partida),
        Err(uaifoot_core::CoreError::NotFound {
            kind: "MatchId",
            ..
        })
    ));
    let v = amistosos_view(s.sim_state()).ok_or("sem clube")?;
    assert!(v.marcados.iter().all(|x| x.data != data));
    assert!(v.datas_livres.contains(&data));
    Ok(())
}

#[test]
fn the_cash_is_the_opening_balance_plus_every_entry_and_months_close() -> TestResult {
    let mut s = jogo()?;
    let antes = financas_view(&s.sim_state().world).ok_or("sem finanças")?;
    assert!(antes.caixa.0 > 0 && antes.folha_mensal.0 > 0);
    // dois dias 1 pela frente
    for _ in 0..70 {
        s.advance()?;
    }
    let w = &s.sim_state().world;
    for f in w.gestao.financas.values() {
        assert_eq!(f.caixa, f.caixa_inicial.saturating_add(f.total_lancado));
    }
    let v = financas_view(w).ok_or("sem finanças")?;
    let ultimo = v.historico.first().ok_or("nenhum mês fechado")?;
    assert!(
        ultimo
            .linhas
            .contains_key(&uaifoot_core::gestao::financas::Categoria::Folha)
    );
    // o mês anterior ao início, vazio, não entra no histórico
    assert!(v.historico.iter().all(|r| !r.linhas.is_empty()));
    Ok(())
}

#[test]
fn a_bank_loan_enters_the_cash_and_is_paid_off() -> TestResult {
    use uaifoot_core::Money;
    let mut s = jogo()?;
    let v = financas_view(&s.sim_state().world).ok_or("sem finanças")?;
    let acima = Money(v.teto_emprestimo.0 + 1);
    let pedir = |valor| {
        UserCommand::Clube(PedidoClube::PedirEmprestimo {
            clube: v.clube,
            valor,
        })
    };
    assert!(matches!(
        s.send(pedir(acima)),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "valor acima do teto do banco"
            }
        ))
    ));
    assert!(matches!(
        s.send(UserCommand::Clube(PedidoClube::QuitarEmprestimo {
            clube: v.clube
        })),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "sem empréstimo a quitar"
            }
        ))
    ));
    let valor = Money(v.teto_emprestimo.0 / 2);
    s.send(pedir(valor))?;
    s.advance()?;
    let d = financas_view(&s.sim_state().world).ok_or("sem finanças")?;
    let e = d.emprestimo.ok_or("sem empréstimo")?;
    assert!(e.saldo > valor);
    assert!(d.caixa.0 >= v.caixa.0 + valor.0 - v.folha_mensal.0 * 2);
    s.send(UserCommand::Clube(PedidoClube::QuitarEmprestimo {
        clube: v.clube,
    }))?;
    s.advance()?;
    let w = &s.sim_state().world;
    let q = financas_view(w).ok_or("sem finanças")?;
    assert!(q.emprestimo.is_none());
    for f in w.gestao.financas.values() {
        assert_eq!(f.caixa, f.caixa_inicial.saturating_add(f.total_lancado));
    }
    Ok(())
}

#[test]
fn the_board_reads_the_cash_on_the_first_of_the_month() -> TestResult {
    use uaifoot_core::Money;
    use uaifoot_core::gestao::financas::{ajuste_da_nota, delta_confianca, regras};
    let s = jogo()?;
    let mut w = s.sim_state().world.clone();
    let clube = uaifoot_core::clube_do_usuario(&w).ok_or("sem clube")?;
    let r = regras(&w).into_owned();
    let f = w.gestao.financas.get_mut(&clube).ok_or("sem finanças")?;
    f.caixa = Money(-1);
    assert_eq!(delta_confianca(&w, clube), r.confianca_vermelho);
    let (ajuste, _) = ajuste_da_nota(&w, clube);
    assert!(ajuste <= r.nota_vermelho + r.nota_base);
    let f = w.gestao.financas.get_mut(&clube).ok_or("sem finanças")?;
    f.meses_vermelho = r.meses_venda_forcada;
    assert_eq!(delta_confianca(&w, clube), r.confianca_crise);
    Ok(())
}

/// Story 8-4: observar vale na hora, alterna, recusa atleta inexistente e
/// sobrevive ao save e ao replay.
#[test]
fn watching_a_player_toggles_at_once_and_survives_the_save() -> TestResult {
    let mut s = jogo()?;
    let alvo = s.sim_state().world.clubes.get(ClubId(1))?.profissionais[0];
    let alternar = |jogador| UserCommand::Clube(PedidoClube::AlternarObservado { jogador });
    s.send(alternar(alvo))?;
    assert!(s.sim_state().world.gestao.observados.contains(&alvo));
    let outro = s.sim_state().world.clubes.get(ClubId(2))?.profissionais[0];
    s.send(alternar(outro))?;
    s.send(alternar(alvo))?;
    let lista: Vec<_> = s
        .sim_state()
        .world
        .gestao
        .observados
        .iter()
        .copied()
        .collect();
    assert_eq!(lista, [outro]);
    assert!(matches!(
        s.send(alternar(uaifoot_core::PlayerId(u32::MAX))),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::NotFound {
                kind: "PlayerId",
                ..
            }
        ))
    ));
    let de_volta = crate::load(&s.save()?)?;
    assert_eq!(de_volta.sim_state(), s.sim_state());
    Ok(())
}

/// Avança até chegar proposta de patrocínio (no dia 1), em até dois meses.
fn ate_proposta(s: &mut GameSession) -> Result<CotaView, Box<dyn Error>> {
    for _ in 0..62 {
        let v = meu_clube_view(&s.sim_state().world, s.sim_state().opcoes_fixas.seed)
            .ok_or("sem clube")?;
        if let Some(k) = v.cotas.into_iter().find(|k| k.prazo.is_some()) {
            return Ok(k);
        }
        s.advance()?;
    }
    Err("sem proposta".into())
}

/// Decisao de 16/12/2026 (item 8): a fila aceita recusas de marcas
/// diferentes da mesma cota, mas aceitar nao convive com outro pedido da
/// cota, e marca sem oferta aberta e recusada.
#[test]
fn sponsor_queue_takes_any_offer_by_brand() -> TestResult {
    use uaifoot_core::gestao::patrocinio::{self, RespostaPatrocinio as R};
    let mut s = jogo()?;
    let cota = ate_proposta(&mut s)?.cota;
    let w = &s.sim_state().world;
    let clube = uaifoot_core::gestao::clube_do_usuario(w).ok_or("sem clube")?;
    let marcas: Vec<u16> = patrocinio::do_clube(w, clube)
        .ofertas_da_cota(cota)
        .map(|o| o.termos.marca)
        .collect();
    let [a, b, ..] = marcas[..] else {
        return Err("menos de duas ofertas".into());
    };
    let pedido = |marca, resposta| {
        UserCommand::Clube(PedidoClube::ResponderPatrocinio {
            clube,
            cota,
            marca,
            resposta,
        })
    };
    assert!(s.send(pedido(u16::MAX, R::Recusar)).is_err());
    s.send(pedido(a, R::Recusar))?;
    s.send(pedido(b, R::Recusar))?;
    assert!(s.send(pedido(a, R::Recusar)).is_err());
    let terceira = marcas.get(2).copied().unwrap_or(a);
    assert!(s.send(pedido(terceira, R::Aceitar)).is_err());
    s.advance()?;
    let abertas = patrocinio::do_clube(&s.sim_state().world, clube)
        .ofertas_da_cota(cota)
        .count();
    assert_eq!(abertas, marcas.len() - 2);
    Ok(())
}

#[test]
fn my_club_prices_works_and_sponsors_end_to_end() -> TestResult {
    use uaifoot_core::gestao::patrocinio::RespostaPatrocinio;
    let mut s = jogo()?;
    let v =
        meu_clube_view(&s.sim_state().world, s.sim_state().opcoes_fixas.seed).ok_or("sem clube")?;
    assert_eq!(v.setores.len(), 4);
    let publico = v.publico.total();
    assert!(publico > 0 && v.publico.renda.0 > 0);
    // preço em dobro: a tela já mostra a projeção com o pedido na fila
    let mut config = v.config.clone();
    config.precos = Some(std::array::from_fn(|i| v.setores[i].referencia * 2));
    s.send(UserCommand::Clube(PedidoClube::DefinirEstadio {
        clube: v.clube,
        config,
    }))?;
    let caro =
        meu_clube_view(&s.sim_state().world, s.sim_state().opcoes_fixas.seed).ok_or("sem clube")?;
    assert!(caro.publico.total() < publico);
    // o clube pequeno não paga obra: sem caixa, o pedido é recusado na entrada
    let obra = |tipo| {
        UserCommand::Clube(PedidoClube::IniciarObra {
            clube: v.clube,
            tipo,
        })
    };
    let tipo = uaifoot_core::gestao::estadio::TipoObra::Gramado;
    assert!(caro.obras.iter().all(|o| o.bloqueio.is_some()));
    assert!(matches!(
        s.send(obra(tipo)),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "caixa insuficiente para a obra"
            }
        ))
    ));
    // com o empréstimo, a reforma do gramado cabe
    let teto = financas_view(&s.sim_state().world)
        .ok_or("sem finanças")?
        .teto_emprestimo;
    s.send(UserCommand::Clube(PedidoClube::PedirEmprestimo {
        clube: v.clube,
        valor: teto,
    }))?;
    s.advance()?;
    let caixa = s.sim_state().world.gestao.financas[&v.clube].caixa;
    s.send(obra(tipo))?;
    s.advance()?;
    let v =
        meu_clube_view(&s.sim_state().world, s.sim_state().opcoes_fixas.seed).ok_or("sem clube")?;
    let obra = v.obras.iter().find(|o| o.tipo == tipo).ok_or("sem obra")?;
    assert!(obra.fim.is_some());
    assert!(s.sim_state().world.gestao.financas[&v.clube].caixa < caixa);
    // no dia 1 chegam as propostas; aceitar vira contrato
    let oferta = ate_proposta(&mut s)?;
    // tela 73 e Caixa: várias ofertas por cota; a resposta vale para a melhor
    let w = &s.sim_state().world;
    let melhor = uaifoot_core::gestao::patrocinio::do_clube(w, v.clube)
        .oferta(oferta.cota)
        .map(|o| o.termos.marca)
        .ok_or("sem oferta")?;
    let recusa = crate::views::confirmacoes::recusa_patrocinio_view(w, oferta.cota, melhor)
        .ok_or("sem oferta")?;
    assert!(!recusa.ficam.is_empty());
    let caixa = crate::views::inbox::inbox_view(w).patrocinios;
    let da_cota: Vec<_> = caixa
        .iter()
        .filter(|o| o.termos.cota == oferta.cota)
        .collect();
    assert_eq!(da_cota.len(), recusa.ficam.len() + 1);
    assert!(da_cota[0].melhor_da_cota && da_cota[0].marca == recusa.proposta.marca);
    s.send(UserCommand::Clube(PedidoClube::ResponderPatrocinio {
        clube: v.clube,
        cota: oferta.cota,
        marca: melhor,
        resposta: RespostaPatrocinio::Aceitar,
    }))?;
    s.advance()?;
    let v =
        meu_clube_view(&s.sim_state().world, s.sim_state().opcoes_fixas.seed).ok_or("sem clube")?;
    assert!(
        v.cotas
            .iter()
            .any(|k| k.cota == oferta.cota && k.contrato.is_some())
    );
    assert!(!metas_de_patrocinio(&s.sim_state().world).is_empty());
    Ok(())
}

#[test]
fn fr60_a_friendly_knockout_tournament_runs_to_a_champion() -> TestResult {
    let mut s = jogo()?;
    let w = s.sim_state();
    // pontos corridos com 3 e mata-mata com 4; mata-mata com 3 nao existe
    assert!(proposta_torneio(w, 3, false).is_some());
    assert!(proposta_torneio(w, 3, true).is_none());
    let pedido = proposta_torneio(w, 4, true).ok_or("sem data para o torneio")?;
    let PedidoClube::CriarTorneio { inicio, .. } = pedido else {
        return Err("pedido errado".into());
    };
    s.send(UserCommand::Clube(pedido.clone()))?;
    // um so torneio por vez
    assert!(matches!(
        s.send(UserCommand::Clube(pedido)),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "torneio já pedido na fila"
            }
        ))
    ));
    for _ in 0..40 {
        if let crate::AdvanceOutcome::PreMatch(_) = s.advance()? {
            s.pular_partida()?;
        }
        if torneio_view(&s.sim_state().world).is_some_and(|t| t.campeao.is_some()) {
            break;
        }
    }
    let w = &s.sim_state().world;
    let t = torneio_view(w).ok_or("sem torneio")?;
    assert!(t.mata_mata);
    assert_eq!(t.jogos.len(), 3, "semifinais e final");
    assert_eq!(t.jogos[0].data, inicio);
    assert!(t.jogos.iter().all(|j| j.placar.is_some()));
    assert!(t.campeao.is_some());
    // amistoso: nada em tabela de competicao
    let ids = &w.gestao.torneios[0].partidas;
    assert!(
        ids.iter()
            .all(|&id| w.partidas.get(id).is_ok_and(|f| f.fase.is_none()))
    );
    Ok(())
}

#[test]
fn fr60_an_ai_club_invites_the_user_to_its_preseason_tournament() -> TestResult {
    use uaifoot_core::gestao::torneio::{ConviteTorneio, convite};
    use uaifoot_core::{ComandoGestao, Command};
    let s = jogo()?;
    let mut state = s.sim_state().clone();
    let w = &state.world;
    let clube = clube_do_usuario(w).ok_or("sem clube")?;
    // metade das seeds convida; a mesma seed, o mesmo convite
    let convites: Vec<ConviteTorneio> = (0..20).filter_map(|seed| convite(w, seed)).collect();
    assert!((4..=16).contains(&convites.len()), "{}", convites.len());
    let c = convites[0].clone();
    assert_eq!(c.convidado, clube);
    assert_eq!(c.convidados.len(), 3);
    assert!(c.convidados.contains(&clube) && c.sede != clube);
    assert!(c.inicio > w.data && c.prazo < c.inicio);
    uaifoot_core::apply(
        &mut state.world,
        Command::Gestao(ComandoGestao::Convite {
            clube,
            convite: Some(Box::new(c.clone())),
        }),
    )?;
    let mut s = GameSession::from_sim_state(state);
    s.send(UserCommand::Clube(PedidoClube::ResponderConvite {
        clube,
        aceitar: true,
    }))?;
    s.advance()?;
    let w = &s.sim_state().world;
    assert!(w.gestao.convite.is_none());
    let t = w.gestao.torneios.last().ok_or("sem torneio")?;
    assert_eq!((t.sede, t.inicio, t.mata_mata), (c.sede, c.inicio, true));
    assert!(t.clubes.contains(&clube) && t.partidas.len() == 2);
    // sem convite, a resposta é recusada na entrada
    assert!(
        s.send(UserCommand::Clube(PedidoClube::ResponderConvite {
            clube,
            aceitar: false,
        }))
        .is_err()
    );
    Ok(())
}

/// Item 28 de 16/12/2026: o amistoso marcado aparece na fila e, depois do
/// dia, no Calendario e no Inicio.
#[test]
fn the_friendly_shows_up_in_the_calendar_and_the_hub() -> TestResult {
    let mut s = jogo()?;
    let v = amistosos_view(s.sim_state()).ok_or("sem clube")?;
    // o primeiro dia livre: o Inicio mostra o jogo mais proximo
    let data = *v.datas_livres.first().ok_or("sem data")?;
    let (adversario, nome, _) = v
        .adversarios
        .iter()
        .find(|a| !uaifoot_core::gestao::amistosos::ocupado(&s.sim_state().world, a.0, data))
        .cloned()
        .ok_or("sem adversário")?;
    s.send(UserCommand::Clube(PedidoClube::MarcarAmistoso {
        clube: v.clube,
        adversario,
        data,
        em_casa: true,
    }))?;
    let v = amistosos_view(s.sim_state()).ok_or("sem clube")?;
    assert_eq!(v.na_fila, vec![(data, true, nome.clone())]);
    s.advance()?;
    let req = crate::CalendarRequest {
        year: Some(data.year()),
        month: Some(data.month()),
        ..Default::default()
    };
    let cal = crate::calendar_view(Some(s.sim_state()), req)?;
    let dia = format!("{:04}-{:02}-{:02}", data.year(), data.month(), data.day());
    let jogo = cal
        .days
        .iter()
        .filter(|d| d.date == dia)
        .flat_map(|d| &d.events)
        .find_map(|e| e.matchup.as_ref().filter(|_| e.competition.is_none()))
        .ok_or("amistoso fora do calendário")?;
    assert_eq!(jogo.away.name, nome);
    let home = crate::views::home::home_view(Some(s.sim_state()));
    let proximo = home.next_match.ok_or("sem próximo jogo")?;
    assert_eq!(proximo.opponent.name, nome);
    assert!(proximo.home);
    Ok(())
}

/// Item 28: duas marcações seguidas oferecem adversários diferentes.
#[test]
fn consecutive_friendlies_offer_a_different_opponent() -> TestResult {
    let mut s = jogo()?;
    let v = amistosos_view(s.sim_state()).ok_or("sem clube")?;
    let primeiro = v.adversarios.first().ok_or("sem adversário")?.0;
    let data = *v.datas_livres.get(5).ok_or("sem data")?;
    s.send(UserCommand::Clube(PedidoClube::MarcarAmistoso {
        clube: v.clube,
        adversario: primeiro,
        data,
        em_casa: true,
    }))?;
    let v = amistosos_view(s.sim_state()).ok_or("sem clube")?;
    let segundo = v.adversarios.first().ok_or("sem adversário")?.0;
    assert_ne!(primeiro, segundo);
    assert!(v.adversarios.iter().all(|a| a.0 != primeiro));
    Ok(())
}

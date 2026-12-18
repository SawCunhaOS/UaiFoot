//! As regras de posicao (3.5 de `Docs/regras-posicoes-taticas.md`) e as
//! travas e avisos da escalacao do usuario.

use uaifoot_rules::{Celula, Familiarity, Formation, FormationId, Posture};

use super::*;
use crate::match_sim::tests::{mundo_posicional, novo_jogador};
use crate::{
    Coach, Command, Controle, NameId, NationId, apply, autoescalar, escalar, escalar_automatico,
    escolher_formacao_ia, postura_pre_jogo,
};

type TestResult = Result<(), CoreError>;

const CASA: ClubId = ClubId(0);

fn jogador(world: &World, id: u32) -> Result<&Player, CoreError> {
    world.jogadores.get(PlayerId(id))
}

fn auto(world: &World) -> Result<Escalacao, CoreError> {
    let regras = world.conjunto("padrao")?;
    let (e, _) = autoescalar(world, CASA, regras, None)?.ok_or(CoreError::InvalidRange)?;
    Ok(e)
}

/// Os titulares que nao sao goleiro e estao numa celula de linha.
fn goleiros_na_linha(world: &World, e: &Escalacao) -> Result<usize, CoreError> {
    let mut n = 0;
    for s in &e.starters {
        if s.celula.is_some() && eh_goleiro(world.jogadores.get(s.jogador)?) {
            n += 1;
        }
    }
    Ok(n)
}

#[test]
fn defender_in_goal_is_emergency_and_keeper_only_keeper() -> TestResult {
    let world = mundo_posicional()?;
    let rules = &world.regras_jogadores;
    let (goleiro, zagueiro) = (jogador(&world, 0)?, jogador(&world, 1)?);
    assert_eq!(classe(zagueiro, Position::Gol, rules), Classe::Emergencia);
    assert_eq!(perda_bps(zagueiro, Position::Gol, rules), 6_000);
    assert_eq!(classe(goleiro, Position::Gol, rules), Classe::Natural);
    for pos in Position::ALL.into_iter().filter(|&p| p != Position::Gol) {
        assert_eq!(classe(goleiro, pos, rules), Classe::Emergencia, "{pos:?}");
    }
    Ok(())
}

#[test]
fn adapted_beats_matrix_when_lower() -> TestResult {
    let mut world = mundo_posicional()?;
    // centroavante adaptado a meia: a matriz daria 25%, o adaptado 10%
    world.jogadores.get_mut(PlayerId(10))?.posicoes = [
        (Position::Ca, Familiarity::Natural),
        (Position::Mei, Familiarity::Adaptado),
    ]
    .into();
    // lateral adaptado a ala: a matriz (5%) e menor que o adaptado
    world.jogadores.get_mut(PlayerId(3))?.posicoes = [
        (Position::Ld, Familiarity::Natural),
        (Position::Ala, Familiarity::Adaptado),
    ]
    .into();
    let rules = &world.regras_jogadores;
    assert_eq!(perda_bps(jogador(&world, 10)?, Position::Mei, rules), 1_000);
    assert_eq!(perda_bps(jogador(&world, 3)?, Position::Ala, rules), 500);
    Ok(())
}

#[test]
fn matrix_replaces_flat_improvised_loss() -> TestResult {
    let world = mundo_posicional()?;
    let rules = &world.regras_jogadores;
    let (centroavante, meia) = (jogador(&world, 10)?, jogador(&world, 7)?);
    // antes, qualquer posicao nao listada perdia os mesmos 25%
    assert_eq!(perda_bps(centroavante, Position::Zag, rules), 3_000);
    assert_eq!(perda_bps(meia, Position::Mc, rules), 1_000);
    assert_eq!(classe(centroavante, Position::Zag, rules), Classe::Ruim);
    assert_eq!(classe(meia, Position::Mc, rules), Classe::Boa);
    // a forca leva a mesma perda: 70% da base no centroavante zagueiro
    let base = forca_efetiva_posicao(centroavante, Position::Ca, rules);
    let na_zaga = forca_efetiva_posicao(centroavante, Position::Zag, rules);
    assert_eq!(
        u32::from(na_zaga),
        (u32::from(base) * 7_000 + 5_000) / 10_000
    );
    Ok(())
}

#[test]
fn optional_never_picks_keeper_for_outfield() -> TestResult {
    let mut world = mundo_posicional()?;
    novo_jogador(&mut world, CASA, 900, Position::Gol, 99)?;
    novo_jogador(&mut world, CASA, 901, Position::Ca, 50)?;
    let goleiro = [(PlayerId(900), jogador(&world, 900)?)];
    let cond = |_: PlayerId, p: &Player| p.estado.condicao;
    assert_eq!(
        melhor_para(&world, &goleiro, Position::Zag, Urgencia::Opcional, cond),
        None
    );
    let ambos = [goleiro[0], (PlayerId(901), jogador(&world, 901)?)];
    // centroavante na zaga e `Ruim`: nao serve numa troca opcional
    assert_eq!(
        melhor_para(&world, &ambos, Position::Zag, Urgencia::Opcional, cond),
        None
    );
    Ok(())
}

#[test]
fn class_beats_strength() -> TestResult {
    let mut world = mundo_posicional()?;
    novo_jogador(&mut world, CASA, 900, Position::Vol, 40)?;
    novo_jogador(&mut world, CASA, 901, Position::Ca, 99)?;
    let candidatos = [
        (PlayerId(900), jogador(&world, 900)?),
        (PlayerId(901), jogador(&world, 901)?),
    ];
    let escolhido = melhor_para(
        &world,
        &candidatos,
        Position::Zag,
        Urgencia::Obrigatoria,
        |_, p| p.estado.condicao,
    );
    assert_eq!(escolhido, Some(PlayerId(900)));
    Ok(())
}

#[test]
fn obligatory_falls_back_to_bad_but_not_keeper() -> TestResult {
    let mut world = mundo_posicional()?;
    novo_jogador(&mut world, CASA, 900, Position::Gol, 99)?;
    novo_jogador(&mut world, CASA, 901, Position::Ca, 50)?;
    let cond = |_: PlayerId, p: &Player| p.estado.condicao;
    let ambos = [
        (PlayerId(900), jogador(&world, 900)?),
        (PlayerId(901), jogador(&world, 901)?),
    ];
    let urg = Urgencia::Obrigatoria;
    assert_eq!(
        melhor_para(&world, &ambos, Position::Zag, urg, cond),
        Some(PlayerId(901))
    );
    assert_eq!(
        melhor_para(&world, &ambos[..1], Position::Zag, urg, cond),
        None
    );
    Ok(())
}

#[test]
fn empty_goal_takes_best_outfield_in_goal() -> TestResult {
    let mut world = mundo_posicional()?;
    novo_jogador(&mut world, CASA, 900, Position::Zag, 50)?;
    novo_jogador(&mut world, CASA, 901, Position::Mc, 70)?;
    novo_jogador(&mut world, CASA, 902, Position::Gol, 30)?;
    let cond = |_: PlayerId, p: &Player| p.estado.condicao;
    let mut linha = vec![
        (PlayerId(900), jogador(&world, 900)?),
        (PlayerId(901), jogador(&world, 901)?),
    ];
    let urg = Urgencia::GolVazio;
    assert_eq!(
        melhor_para(&world, &linha, Position::Gol, urg, cond),
        Some(PlayerId(901))
    );
    // havendo goleiro, ele vai, mesmo mais fraco
    linha.push((PlayerId(902), jogador(&world, 902)?));
    assert_eq!(
        melhor_para(&world, &linha, Position::Gol, urg, cond),
        Some(PlayerId(902))
    );
    Ok(())
}

#[test]
fn left_back_injury_moves_wing_back_down_and_brings_winger() -> TestResult {
    let mut world = mundo_posicional()?;
    novo_jogador(&mut world, CASA, 900, Position::Ala, 60)?;
    novo_jogador(&mut world, CASA, 901, Position::Pe, 60)?;
    let em_campo = [
        (PlayerId(900), jogador(&world, 900)?, Position::Ala),
        (PlayerId(1), jogador(&world, 1)?, Position::Zag),
    ];
    let reservas = [(PlayerId(901), jogador(&world, 901)?)];
    let troca = troca_com_remanejamento(
        &world,
        PlayerId(4),
        Position::Le,
        &em_campo,
        &reservas,
        Urgencia::Obrigatoria,
        |_, p| p.estado.condicao,
    );
    assert_eq!(
        troca,
        Some(Troca {
            sai: PlayerId(4),
            entra: PlayerId(901),
            remaneja: Some(PlayerId(900)),
            classe: Classe::Boa,
        })
    );
    Ok(())
}

#[test]
fn auto_lineup_never_puts_keeper_on_the_line() -> TestResult {
    let mut world = mundo_posicional()?;
    // dois goleiros fortes no banco e o centroavante lesionado
    novo_jogador(&mut world, CASA, 900, Position::Gol, 99)?;
    novo_jogador(&mut world, CASA, 901, Position::Gol, 99)?;
    novo_jogador(&mut world, CASA, 902, Position::Mei, 30)?;
    world.jogadores.get_mut(PlayerId(10))?.estado.lesao = 5;
    let e = auto(&world)?;
    assert_eq!(goleiros_na_linha(&world, &e)?, 0);
    assert_eq!(e.starters.iter().filter(|s| s.celula.is_none()).count(), 1);
    Ok(())
}

/// Uma formacao com a ala esquerda antes da lateral esquerda.
fn com_ala_antes_da_lateral(world: &mut World) -> Result<FormationId, CoreError> {
    let id = FormationId("ala-primeiro".to_owned());
    let celulas = [
        (0, 2),
        (0, 1),
        (1, 1),
        (2, 1),
        (3, 1),
        (2, 2),
        (1, 3),
        (3, 3),
        (2, 4),
        (2, 5),
    ];
    let regras = world
        .regras
        .get_mut("padrao")
        .ok_or(CoreError::InvalidRange)?;
    regras.tatica.formacoes.push(Formation {
        id: id.clone(),
        celulas: celulas.map(|(col, row)| Celula { col, row }).to_vec(),
    });
    Ok(id)
}

#[test]
fn scarce_left_back_is_kept_for_left_back() -> TestResult {
    let mut world = mundo_posicional()?;
    let formacao = com_ala_antes_da_lateral(&mut world)?;
    // o 4 e o unico lateral esquerdo e o mais forte; o 8 (ponta) serve de ala
    let posicoes = [
        (3, Position::Zag),
        (4, Position::Le),
        (6, Position::Mc),
        (7, Position::Mc),
        (8, Position::Pd),
        (9, Position::Mei),
    ];
    for (id, pos) in posicoes {
        world.jogadores.get_mut(PlayerId(id))?.posicoes = [(pos, Familiarity::Natural)].into();
    }
    world
        .jogadores
        .get_mut(PlayerId(4))?
        .atributos
        .tecnicos
        .passe = 99;
    let regras = world.conjunto("padrao")?;
    let (e, _) =
        autoescalar(&world, CASA, regras, Some(&formacao))?.ok_or(CoreError::InvalidRange)?;
    let lugar = |id| {
        e.starters
            .iter()
            .find(|s| s.jogador == PlayerId(id))
            .and_then(|s| s.celula)
    };
    assert_eq!(lugar(4), Some(Celula { col: 0, row: 1 }));
    assert_eq!(lugar(8), Some(Celula { col: 0, row: 2 }));
    Ok(())
}

#[test]
fn bench_has_keeper_and_one_per_sector() -> TestResult {
    let mut world = mundo_posicional()?;
    novo_jogador(&mut world, CASA, 900, Position::Gol, 30)?;
    novo_jogador(&mut world, CASA, 901, Position::Zag, 30)?;
    novo_jogador(&mut world, CASA, 902, Position::Mc, 30)?;
    for n in 0..12 {
        novo_jogador(&mut world, CASA, 910 + n, Position::Ca, 90)?;
    }
    let lineup = escalar_automatico(&world, CASA, world.conjunto("padrao")?)?;
    for id in [900, 901, 902] {
        assert!(lineup.reservas.contains(&PlayerId(id)), "{id}");
    }
    Ok(())
}

#[test]
fn empty_goal_fallback_is_best_in_goal() -> TestResult {
    let mut world = mundo_posicional()?;
    let e = auto(&world)?;
    world.clubes.get_mut(CASA)?.escalacao = Some(e);
    // o unico goleiro se machuca e ninguem sobra no banco: o mais forte no gol
    world.jogadores.get_mut(PlayerId(0))?.estado.lesao = 5;
    world
        .jogadores
        .get_mut(PlayerId(6))?
        .atributos
        .tecnicos
        .passe = 99;
    let lineup = escalar(&world, CASA, world.conjunto("padrao")?)?;
    assert!(lineup.titulares.contains(&(Position::Gol, PlayerId(6))));
    Ok(())
}

/// Um 3-5-2 na grade do fixture, antes do 4-3-3 nas regras.
fn com_tres_zagueiros(world: &mut World) -> Result<FormationId, CoreError> {
    let id = FormationId("3-5-2".to_owned());
    let celulas = [
        (1, 1),
        (2, 1),
        (3, 1),
        (0, 2),
        (4, 2),
        (2, 2),
        (1, 3),
        (3, 3),
        (2, 4),
        (2, 5),
    ];
    let regras = world
        .regras
        .get_mut("padrao")
        .ok_or(CoreError::InvalidRange)?;
    regras.tatica.formacoes.insert(
        0,
        Formation {
            id: id.clone(),
            celulas: celulas.map(|(col, row)| Celula { col, row }).to_vec(),
        },
    );
    Ok(id)
}

#[test]
fn ai_without_wing_backs_avoids_three_at_the_back() -> TestResult {
    let mut world = mundo_posicional()?;
    com_tres_zagueiros(&mut world)?;
    // o elenco do 4-3-3, sem alas nem terceiro zagueiro
    let regras = world.conjunto("padrao")?;
    let adversaria = FormationId("4-3-3".to_owned());
    let e =
        escolher_formacao_ia(&world, CASA, regras, &adversaria)?.ok_or(CoreError::InvalidRange)?;
    assert_eq!(e.formation, adversaria);
    Ok(())
}

#[test]
fn ai_uses_preferred_formation_when_squad_fits() -> TestResult {
    let mut world = mundo_posicional()?;
    let tres = com_tres_zagueiros(&mut world)?;
    // um terceiro zagueiro e um volante a mais: o 3-5-2 fecha sem vaga ruim
    novo_jogador(&mut world, CASA, 900, Position::Zag, 99)?;
    novo_jogador(&mut world, CASA, 901, Position::Vol, 99)?;
    let tecnico = world.clubes.get(CASA)?.tecnico;
    // sem ficha, o 4-3-3 rende mais
    let regras = world.conjunto("padrao")?;
    let quatro = FormationId("4-3-3".to_owned());
    let e = escolher_formacao_ia(&world, CASA, regras, &quatro)?.ok_or(CoreError::InvalidRange)?;
    assert_eq!(e.formation, quatro);
    let ficha = crate::entities::coach::Ficha {
        nome: "Fulano".to_owned(),
        idade: 40,
        nacionalidade: NationId(0),
        estado_natal: "MG".to_owned(),
        passado: None,
        licenca: crate::entities::coach::Licenca::B,
        estilo: uaifoot_rules::PlayStyle::ToqueCurto,
        formacao_preferida: tres.clone(),
        pretensoes: crate::entities::coach::Pretensoes {
            salario: crate::Money(1_000_000),
            divisao_minima: 2,
        },
        apresentacao: String::new(),
        selecao_alvo: None,
        atributos: crate::entities::coach::AtributosTecnico {
            tatica: 5,
            leitura_de_jogo: 5,
            motivacao: 5,
            gestao_de_elenco: 5,
            desenvolvimento: 5,
            negociacao: 5,
            lideranca: 5,
        },
    };
    world.tecnicos.insert(
        tecnico,
        Coach {
            origem: None,
            nome: NameId(0),
            pais: NationId(0),
            tatica: 10,
            controle: Controle::Ia,
            ficha: Some(ficha),
            reputacao: 0,
            objetivo_selecao: None,
            fidelidade: 10_000,
            salario_mercado: Default::default(),
            ranking: Default::default(),
        },
    )?;
    let regras = world.conjunto("padrao")?;
    // o 3-5-2 sai pior que o 4-3-3, mas o elenco o preenche sem vaga ruim
    let e = escolher_formacao_ia(&world, CASA, regras, &quatro)?.ok_or(CoreError::InvalidRange)?;
    assert_eq!(e.formation, tres);
    Ok(())
}

#[test]
fn ai_away_underdog_defends() {
    // 6 pontos mais fraco, fora: -9; em casa: -3
    assert_eq!(postura_pre_jogo(-6 - 3, -1), Posture::Defensiva);
    assert_eq!(postura_pre_jogo(-6 + 3, 1), Posture::Equilibrada);
    assert_eq!(postura_pre_jogo(-20, -1), Posture::Retranca);
    assert_eq!(postura_pre_jogo(12, 1), Posture::Ofensiva);
}

/// `e` com `a` e `b` trocando de lugar; `b` reserva entra no lugar de `a`
/// (e na bracadeira).
fn trocar(mut e: Escalacao, a: PlayerId, b: PlayerId) -> Escalacao {
    let lugar = |e: &Escalacao, id| e.starters.iter().position(|s| s.jogador == id);
    match (lugar(&e, a), lugar(&e, b)) {
        (Some(i), Some(j)) => {
            let celula = e.starters[i].celula;
            e.starters[i].celula = e.starters[j].celula;
            e.starters[j].celula = celula;
        }
        (Some(i), None) => {
            e.starters[i].jogador = b;
            if e.captain == a {
                e.captain = b;
            }
        }
        _ => {}
    }
    e
}

fn definir(world: &mut World, e: Escalacao) -> Result<(), CoreError> {
    apply(
        world,
        Command::DefinirEscalacao {
            clube: CASA,
            escalacao: e,
        },
    )
    .map(|_| ())
}

#[test]
fn user_cannot_confirm_lineup_without_keeper_when_one_is_available() -> TestResult {
    let mut world = mundo_posicional()?;
    novo_jogador(&mut world, CASA, 900, Position::Mc, 60)?;
    let e = auto(&world)?;
    // um meia reserva no gol, com o goleiro titular disponivel no banco
    let ruim = trocar(e, PlayerId(0), PlayerId(900));
    let erro = definir(&mut world, ruim.clone());
    assert_eq!(
        erro,
        Err(CoreError::InvalidLineup {
            clube: 0,
            motivo: "jogador de linha no gol com goleiro disponivel",
        })
    );
    let problemas = validar_escalacao(&world, CASA, world.conjunto("padrao")?, &ruim)?;
    assert_eq!(problemas[0].gravidade, Gravidade::Trava);
    assert_eq!(problemas[0].motivo, MotivoProblema::LinhaNoGol);
    Ok(())
}

#[test]
fn user_cannot_put_keeper_on_the_line() -> TestResult {
    let mut world = mundo_posicional()?;
    novo_jogador(&mut world, CASA, 900, Position::Gol, 60)?;
    let e = auto(&world)?;
    // o goleiro reserva no lugar de um zagueiro
    let ruim = trocar(e, PlayerId(1), PlayerId(900));
    assert_eq!(
        definir(&mut world, ruim),
        Err(CoreError::InvalidLineup {
            clube: 0,
            motivo: "goleiro numa posicao de linha",
        })
    );
    Ok(())
}

#[test]
fn outfield_in_goal_is_warning_only_when_no_keeper_left() -> TestResult {
    let mut world = mundo_posicional()?;
    novo_jogador(&mut world, CASA, 900, Position::Mc, 60)?;
    let e = trocar(auto(&world)?, PlayerId(0), PlayerId(900));
    world.jogadores.get_mut(PlayerId(0))?.estado.lesao = 5;
    let problemas = validar_escalacao(&world, CASA, world.conjunto("padrao")?, &e)?;
    let gol = problemas
        .iter()
        .find(|p| p.motivo == MotivoProblema::LinhaNoGol)
        .ok_or(CoreError::InvalidRange)?;
    assert_eq!((gol.gravidade, gol.perda_bps), (Gravidade::Aviso, 6_000));
    assert!(problemas.iter().all(|p| p.gravidade == Gravidade::Aviso));
    definir(&mut world, e)
}

#[test]
fn improvised_position_warns_with_loss() -> TestResult {
    let mut world = mundo_posicional()?;
    let e = auto(&world)?;
    // o centroavante na zaga e o zagueiro no ataque
    let e = trocar(e, PlayerId(1), PlayerId(10));
    let problemas = validar_escalacao(&world, CASA, world.conjunto("padrao")?, &e)?;
    let zaga = problemas
        .iter()
        .find(|p| p.jogador == Some(PlayerId(10)))
        .ok_or(CoreError::InvalidRange)?;
    assert_eq!(
        (zaga.gravidade, zaga.motivo, zaga.perda_bps, zaga.posicao),
        (
            Gravidade::Aviso,
            MotivoProblema::ForaDePosicao(Classe::Ruim),
            3_000,
            Some(Position::Zag)
        )
    );
    // so aviso: a escalacao grava
    definir(&mut world, e)
}

#[test]
fn suggestions_never_put_keeper_for_defender() -> TestResult {
    let mut world = mundo_posicional()?;
    // o banco so tem goleiro: o zagueiro cansado fica sem sugestao
    novo_jogador(&mut world, CASA, 900, Position::Gol, 99)?;
    let e = auto(&world)?;
    world.jogadores.get_mut(PlayerId(1))?.estado.condicao = 40;
    let regras = world.conjunto("padrao")?;
    assert!(sugestoes(&world, CASA, regras, &e)?.is_empty());
    // com um volante no banco, e ele quem entra
    novo_jogador(&mut world, CASA, 901, Position::Vol, 60)?;
    let regras = world.conjunto("padrao")?;
    let sugs = sugestoes(&world, CASA, regras, &e)?;
    assert_eq!(sugs.len(), 1);
    assert_eq!(
        (sugs[0].troca.sai, sugs[0].troca.entra),
        (PlayerId(1), PlayerId(901))
    );
    assert_eq!(sugs[0].motivo, MotivoSugestao::Cansado(40));
    Ok(())
}

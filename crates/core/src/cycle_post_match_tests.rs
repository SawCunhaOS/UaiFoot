//! A etapa `PostMatch`: disciplina, lesoes e desgaste.

use super::*;
use crate::match_sim::tests::world;
use crate::{PlayerId, Sumula, apto, queda_condicao};

/// `(amarelos antes, amarelos no jogo, vermelho)` -> `(amarelos, suspensao)`.
type Caso = ((u8, u8, bool), (u8, u8));

const DISCIPLINA: [Caso; 7] = [
    ((0, 1, false), (1, 0)),
    // o terceiro amarelo suspende e zera o acumulado
    ((2, 1, false), (0, 1)),
    // vermelho direto
    ((1, 0, true), (1, 1)),
    // os dois amarelos da expulsao nao acumulam
    ((2, 2, true), (2, 1)),
    // um amarelo e depois vermelho direto: o amarelo conta
    ((0, 1, true), (1, 1)),
    ((2, 1, true), (0, 2)),
    ((2, 0, false), (2, 0)),
];

#[test]
fn bans_injuries_and_wear_start_the_next_day() -> Result<(), CoreError> {
    let mut world = world()?;
    let hoje = world.data;
    let amanha = hoje.add_days(1)?;
    let mut atuacoes = Vec::new();
    for (n, ((antes, amarelos, vermelho), _)) in (0..).zip(DISCIPLINA) {
        world.jogadores.get_mut(PlayerId(n))?.estado.amarelos = antes;
        atuacoes.push(Atuacao {
            amarelos,
            vermelho,
            ..Atuacao::nova(PlayerId(n))
        });
    }
    // 10: lesionado com 90 minutos; 11: quase sem condicao; 12: nao jogou
    world.jogadores.get_mut(PlayerId(11))?.estado.condicao = 5;
    for (id, minutos, lesao_dias) in [(10, 90, 12), (11, 90, 0), (12, 0, 0), (13, 45, 0)] {
        atuacoes.push(Atuacao {
            minutos,
            lesao_dias,
            ..Atuacao::nova(PlayerId(id))
        });
    }
    world.pos_jogo = vec![Sumula {
        partida: MatchId(0),
        atuacoes,
    }];
    let mut other = world.clone();
    run_day(&mut world, &[&PostMatch { seed: 0 }])?;
    run_day(&mut other, &[&PostMatch { seed: 0 }])?;
    assert_eq!(world, other);
    assert!(world.pos_jogo.is_empty());

    for (n, (_, (amarelos, suspensao))) in (0..).zip(DISCIPLINA) {
        let p = world.jogadores.get(PlayerId(n))?;
        let e = p.estado;
        assert_eq!((e.amarelos, e.suspensao), (amarelos, suspensao), "{n}");
        assert_eq!(e.suspensao_desde, (suspensao > 0).then_some(amanha), "{n}");
        // nao conflita com a partida de D; barra a partir de D+1
        assert!(apto(p, hoje));
        assert_eq!(apto(p, amanha), suspensao == 0, "{n}");
    }
    let lesionado = world.jogadores.get(PlayerId(10))?;
    assert_eq!(lesionado.estado.lesao, 12);
    assert_eq!(lesionado.estado.lesao_desde, Some(amanha));
    assert!(apto(lesionado, hoje) && !apto(lesionado, amanha));
    // resistencia 60: 28 pontos em 90 minutos
    let condicao =
        |id| -> Result<u8, CoreError> { Ok(world.jogadores.get(PlayerId(id))?.estado.condicao) };
    assert_eq!(
        [condicao(10)?, condicao(11)?, condicao(12)?, condicao(13)?],
        [72, 0, 100, 86]
    );
    Ok(())
}

#[test]
fn wear_follows_minutes_and_stamina() {
    assert_eq!(queda_condicao(0, 50), 0);
    assert_eq!([1, 99].map(|r| queda_condicao(90, r)), [40, 20]);
    assert!(queda_condicao(45, 60) < queda_condicao(90, 60));
    assert_eq!(queda_condicao(u8::MAX, 1), 113);
}

#[test]
fn yellows_follow_the_limit_of_the_fixture_rules() -> Result<(), CoreError> {
    let mut world = world()?;
    let mut curto = world.regras["padrao"].clone();
    curto.leis.amarelos_suspensao = 2;
    world.regras.insert("curto".to_owned(), curto);
    world.partidas.get_mut(MatchId(1))?.regras = "curto".to_owned();
    // (jogador, partida, acumulados, no jogo) -> (acumulados, suspensao)
    let casos = [
        (0, 0, 1, 1, (2, 0)),
        (1, 1, 1, 1, (0, 1)),
        // acima do limite menor, mas sem cartao novo: nada muda
        (2, 1, 2, 0, (2, 0)),
    ];
    for (id, partida, antes, amarelos, _) in casos {
        world.jogadores.get_mut(PlayerId(id))?.estado.amarelos = antes;
        world.pos_jogo.push(Sumula {
            partida: MatchId(partida),
            atuacoes: vec![Atuacao {
                amarelos,
                ..Atuacao::nova(PlayerId(id))
            }],
        });
    }
    run_day(&mut world, &[&PostMatch { seed: 0 }])?;
    for (id, .., esperado) in casos {
        let e = world.jogadores.get(PlayerId(id))?.estado;
        assert_eq!((e.amarelos, e.suspensao), esperado, "{id}");
    }
    Ok(())
}

#[test]
fn no_wear_leaves_the_condition_alone() -> Result<(), CoreError> {
    let mut world = world()?;
    let id = PlayerId(0);
    world.jogadores.get_mut(id)?.atributos.fisicos.resistencia = 99;
    assert_eq!(queda_condicao(1, 99), 0);
    world.pos_jogo = vec![Sumula {
        partida: MatchId(0),
        atuacoes: vec![Atuacao {
            minutos: 1,
            ..Atuacao::nova(id)
        }],
    }];
    run_day(&mut world, &[&PostMatch { seed: 0 }])?;
    assert_eq!(world.jogadores.get(id)?.estado.condicao, 100);
    Ok(())
}

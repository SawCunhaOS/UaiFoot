//! FR-26: nenhuma quebradeira generalizada da IA em 20 temporadas. O pack
//! fictício nacional jogado do zero; ao fim, poucos clubes da IA no vermelho.

// o teste grava o save em disco, o que o motor não faz, e imprime a medida
#![allow(
    clippy::disallowed_types,
    clippy::disallowed_methods,
    clippy::print_stdout
)]

use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::Command;

use uaifoot_engine::load;

/// Teto de clubes em crise ao fim, em pontos-base (5%).
const TETO_CRISE_BPS: usize = 500;

/// Story 12.6: faixas documentadas da fatia da bilheteria e do patrocínio na
/// receita do último ano (sem empréstimo), por divisão `1..=5`, em
/// pontos-base `(mínimo, máximo)`. Medidas no pack de amostra em 10
/// temporadas (ver `relatorio_meu_clube`): bilheteria 18/21/19/11/6% e
/// patrocínio 23/20/19/19/20%. Nas divisões de baixo o estádio é pequeno e
/// vazio, a bilheteria pesa pouco; o patrocínio escala com a TV da divisão.
/// Com o mercado da IA girando de novo (frente I), as 20 temporadas dão na
/// divisão 3 de 8 a 11%: as vendas entram na receita e os 28 clubes que caem
/// nela mudam a cada rodada; o piso dela desceu ao da divisão 4.
const FAIXA_BILHETERIA_BPS: [(i64, i64); 5] = [
    (1_000, 3_000),
    (1_000, 3_000),
    (500, 3_000),
    (500, 2_000),
    (200, 1_500),
];
const FAIXA_PATROCINIO_BPS: [(i64, i64); 5] = [(1_200, 3_500); 5];

/// Story 10.10: o nível médio de cada divisão (força média dos profissionais)
/// fica a até 5 pontos do da primeira temporada em todas as 20. Era 4;
/// ampliada para 5 por decisão do usuário em 16/12/2026, depois da frente R2:
/// os desvios que sobravam eram todos de +5, nas seeds 1 e 7, e seis
/// calibrações alternativas ficaram piores.
const FAIXA_NIVEL: i64 = 5;

/// Lento (minutos em `--release`): `cargo test --release -p uaifoot-cli --test
/// financas_vinte_temporadas -- --ignored`. `UAIFOOT_TEMPORADAS` encurta.
///
/// As 20 temporadas correm até o fim desde que as seleções repõem quem se
/// aposenta (antes as da IA minguavam e a virada de 2038/2039 parava com
/// `rollover.competition_not_finished`). Em 15/12/2026, com o mercado da IA
/// (épico 11), 51 de 250 clubes quebravam: a IA comprava e renovava olhando
/// só o caixa, a folha passava a receita e os juros compostos sem teto
/// afundavam a divisão 4. Com o teto de folha da IA, o teto dos juros, o
/// empréstimo que cabe na receita e a venda forçada até 13 atletas: 9 de 250.
/// A story 11.11 confere o mercado no mesmo mundo (`mercado_plausivel`).
/// Depois o mercado parou (0 compras nas 2 últimas temporadas): o liberado
/// nunca se aposentava, os elencos encolhiam até o mínimo de venda e os
/// livres eram veteranos. Com o livre envelhecendo e a promoção da base
/// limitada ao elenco máximo: 294 compras, 282 livres contratados e 8 de 250
/// no vermelho (5 em crise). Com a frente M2 (peneira da IA, livres, fase de
/// grupos com clubes gerados): 262 clubes, 14 no vermelho e 9 em crise.
/// Com a carência por grupo de posição (frente P3, regras de posição 3.4):
/// 196 compras, 337 livres e 425 liberados nas 2 últimas temporadas (antes
/// 183, 256 e 325); clubes com algum grupo abaixo do mínimo em 2047 caem de
/// 152 para 109 de 262; o desvio máximo do nível vai de 4 para 5.
/// Frente C2 (16/12/2026): 10 de 262 no vermelho (8 em crise), 8 deles
/// clubes estrangeiros gerados na divisão padrão (4) com elenco de
/// continental. Com a divisão financeira do estrangeiro pelo elenco, a
/// renovação da IA a preço de mercado e as cotas de colocação, copa e
/// continental: 1 de 262 no vermelho e nenhum em crise; a folha sobre a
/// receita do último ano por divisão foi de 57/75/106/76/84% para
/// 58/55/68/77/48%. As metas de patrocínio em vigor cobrem 12 pares de
/// competição e tipo (posição, título, fase, acesso, não cair, vitórias).
/// Fica ignorado mesmo passando (16/12/2026, seed 42): leva ~2,5 min em
/// `--release` e o CI roda em debug.
/// Frente SB (17/12/2026): a divisão 5 saía de 9% de patrocínio, metade dela
/// clubes estrangeiros gerados vivendo de cota continental. Com a liga
/// própria deles, a cota continental por divisão e o estádio gerado menor:
/// patrocínio 19/21/18/19/15% e bilheteria 15/17/16/10/9%, 6 de 308 no
/// vermelho e nenhum em crise.
#[test]
#[ignore = "20 temporadas: rodado à mão ou pelo job semanal"]
fn ai_clubs_do_not_go_broke_across_twenty_seasons() -> Result<(), Box<dyn Error>> {
    let temporadas = std::env::var("UAIFOOT_TEMPORADAS").unwrap_or_else(|_| "20".to_owned());
    let pack = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample");
    let save = Path::new(env!("CARGO_TARGET_TMPDIR")).join("financas.uaifoot");
    let out = Command::new(env!("CARGO_BIN_EXE_uaifoot"))
        .args(["sim", "--seasons", &temporadas, "--pack"])
        .arg(&pack)
        .arg("--save-out")
        .arg(&save)
        .output()?;
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let niveis = niveis_por_temporada(&String::from_utf8_lossy(&out.stdout));
    let session = load(&fs::read(&save)?)?;
    let world = &session.sim_state().world;
    let fin = &world.gestao.financas;
    assert!(!fin.is_empty());
    // frente SB: as ligas dos clubes estrangeiros sem liga foram jogadas por
    // inteiro na última temporada encerrada (turno e returno)
    let (_, ultima) = world
        .historico
        .recent_seasons
        .last_key_value()
        .ok_or("sem temporada encerrada")?;
    let mut ligas_ext = 0;
    for (&id, c) in &ultima.summary.competitions {
        let def = &world.competicoes.get(id)?.def;
        if !def.id.starts_with("liga-ext-") {
            continue;
        }
        ligas_ext += 1;
        let n = def.participantes.len();
        assert_eq!(c.clubes.len(), n, "{}", def.id);
        let jogos = 2 * (n - 1) as u16;
        assert!(
            c.clubes.values().all(|s| s.jogos == jogos),
            "{}: {:?}",
            def.id,
            c.clubes.values().map(|s| s.jogos).collect::<Vec<_>>()
        );
    }
    assert!(ligas_ext > 0, "nenhuma liga dos estrangeiros encerrada");
    // caixa por divisão: (clubes, no vermelho, soma em reais)
    let mut por_div = [(0usize, 0usize, 0i64); 5];
    for (&clube, f) in fin {
        assert_eq!(f.caixa, f.caixa_inicial.saturating_add(f.total_lancado));
        let d = usize::from(uaifoot_engine::views::gestao::financas::divisao(world, clube) - 1);
        por_div[d].0 += 1;
        por_div[d].1 += usize::from(f.caixa.0 < 0);
        por_div[d].2 += f.caixa.0 / 100;
    }
    for (d, (n, neg, soma)) in por_div.iter().enumerate() {
        if *n > 0 {
            println!(
                "divisão {}: {n} clubes, {neg} no vermelho, caixa médio R$ {}",
                d + 1,
                soma / *n as i64
            );
        }
    }
    // o último ano por categoria, média por clube de cada divisão
    let mut linhas: std::collections::BTreeMap<(usize, String), (i64, i64)> = Default::default();
    for (&clube, f) in fin {
        let d = usize::from(uaifoot_engine::views::gestao::financas::divisao(
            world, clube,
        ));
        for r in f.historico.iter().rev().take(12) {
            for (c, v) in &r.linhas {
                let e = linhas.entry((d, format!("{c:?}"))).or_default();
                e.0 += v.0 / 100;
            }
        }
        for ((dd, _), e) in linhas.iter_mut() {
            if *dd == d {
                e.1 += 1;
            }
        }
    }
    // a receita de patrocínio de todos os clubes em todo o histórico guardado:
    // a referência para mudanças na regra do patrocínio (frente S)
    let patrocinio: i64 = fin
        .values()
        .flat_map(|f| &f.historico)
        .flat_map(|r| &r.linhas)
        .filter(|(c, _)| **c == uaifoot_engine::views::gestao::financas::Categoria::Patrocinio)
        .map(|(_, v)| v.0 / 100)
        .sum();
    println!("patrocínio no histórico, todos os clubes: R$ {patrocinio}");
    for ((d, c), (soma, _)) in &linhas {
        let n = por_div[d - 1].0.max(1) as i64;
        println!("  div {d} {c}: R$ {} por clube no ano", soma / n);
    }
    let forcas: Vec<i64> = world
        .jogadores
        .iter()
        .map(|(_, p)| i64::from(uaifoot_engine::views::gestao::financas::forca(world, p)))
        .collect();
    println!(
        "força média dos jogadores: {}",
        forcas.iter().sum::<i64>() / forcas.len().max(1) as i64
    );
    relatorio_meu_clube(world);
    // itens 8 e 16: as metas dos patrocínios em vigor, por competição e tipo
    let mut metas: std::collections::BTreeMap<String, usize> = Default::default();
    for p in world.gestao.patrocinios.values() {
        for c in &p.contratos {
            for (i, m) in c.termos.metas.iter().enumerate() {
                if let Some(m) = m {
                    let k = ["estadual", "liga", "copa", "continental"][i];
                    *metas.entry(format!("{k} {:?}", m.tipo)).or_default() += 1;
                }
            }
        }
    }
    println!("metas de patrocínio em vigor: {metas:?}");
    assert!(metas.len() >= 4, "metas pouco variadas: {metas:?}");
    let negativos: usize = por_div.iter().map(|x| x.1).sum();
    // em crise: três meses seguidos fechados no vermelho e ainda devendo
    let em_crise = |f: &uaifoot_engine::views::gestao::financas::FinancasClube| {
        f.meses_vermelho >= 3 && f.caixa.0 < 0
    };
    let crise = fin.values().filter(|f| em_crise(f)).count();
    let tamanhos: Vec<usize> = world
        .clubes
        .iter()
        .filter(|(id, _)| fin.contains_key(id))
        .map(|(_, c)| c.profissionais.len())
        .collect();
    println!(
        "{negativos} de {} clubes no vermelho, {crise} em crise; elenco {}..{}",
        fin.len(),
        tamanhos.iter().min().unwrap_or(&0),
        tamanhos.iter().max().unwrap_or(&0)
    );
    let fx = uaifoot_engine::views::gestao::financas::regras(world);
    for (&id, f) in fin.iter().filter(|(_, f)| em_crise(f)) {
        let c = world.clubes.get(id)?;
        let ult = f.historico.last();
        // de onde veio a dívida: o total de cada categoria na história guardada
        let mut total: std::collections::BTreeMap<String, i64> = Default::default();
        for r in &f.historico {
            for (k, v) in &r.linhas {
                *total.entry(format!("{k:?}")).or_default() += v.0 / 100;
            }
        }
        println!("    histórico {} meses: {total:?}", f.historico.len());
        println!(
            "  crise {id:?} div {} caixa {} folha {} pros {} jun {} emp {:?} últ {:?}",
            uaifoot_engine::views::gestao::financas::divisao(world, id),
            f.caixa.0 / 100,
            uaifoot_engine::views::gestao::financas::folha(world, &fx, id).0 / 100,
            c.profissionais.len(),
            c.juniores.len(),
            f.emprestimo.map(|e| e.saldo.0 / 100),
            ult.map(|r| r
                .linhas
                .iter()
                .map(|(k, v)| (format!("{k:?}"), v.0 / 100))
                .collect::<Vec<_>>())
        );
    }
    assert!(
        crise * 10_000 <= fin.len() * TETO_CRISE_BPS,
        "quebradeira: {crise} de {} clubes em crise",
        fin.len()
    );
    mercado_plausivel(world)?;
    // por último: a deriva do nível não esconde as outras medidas
    nivel_estavel(&niveis);
    Ok(())
}

/// As linhas `nivel <ano>: div 1 X, div 2 Y, ...` da CLI, em ordem.
fn niveis_por_temporada(stdout: &str) -> Vec<(u16, Vec<(u8, i64)>)> {
    stdout
        .lines()
        .filter_map(|l| {
            let (ano, divs) = l.strip_prefix("nivel ")?.split_once(": ")?;
            let divs = divs
                .split(", ")
                .filter_map(|d| {
                    let (div, nivel) = d.strip_prefix("div ")?.split_once(' ')?;
                    Some((div.parse().ok()?, nivel.parse().ok()?))
                })
                .collect();
            Some((ano.parse().ok()?, divs))
        })
        .collect()
}

/// Story 10.10: imprime e confere a faixa do nível de cada divisão contra a
/// primeira temporada. Em 16/12/2026 (pack de amostra, seed 42) as divisões 1
/// a 3 caíam de 69/66/64 em 2027 para 60/55/53 em 2047 e a 5 subia de 45 a
/// 51: o regen começava em 55% do potencial e se aposentava antes de chegar
/// nele, o livre aposentado gerava um jovem livre que a divisão 5 contratava,
/// o treino subia todo o elenco ao potencial e a IA buscava reforço até 8
/// pontos acima da média. Calibrado (regen a 72% e potencial ±10, sem regen
/// do livre, treino até os 23, reforço até 2 acima): 69/65/61/56/48 em 2047,
/// desvio máximo de 4 pontos. Com as seeds 1 e 7 a divisão 5 chega a +5
/// entre 2032 e 2040, quando os clubes da Série D e do estadual se misturam.
/// Na base com a frente G as três seeds deixavam a divisão 5 a +5 (50) por
/// 6 a 8 temporadas. Com o ganho por jogar do atleta formado (decisão de
/// 16/12/2026; a idade forma só até os 23, como o treino) e a frente M2, a
/// divisão 5 ficava em 50-51 de 2036 a 2047 nas três seeds: o regen começava
/// a 72% do potencial e o de potencial baixo chegava ao teto aos 23. Com o
/// regen 22 pontos abaixo do potencial: seed 42 passa (72/66/62/55/47 em
/// 2047); a seed 1 deixa a divisão 1 a +5 (74) em 2036 e a seed 7 a deixa a
/// +5 em 2036-2037 e a divisão 5 a +5 (50) em 2041. Com a faixa em 5
/// (decisão de 16/12/2026) as três seeds passam.
fn nivel_estavel(niveis: &[(u16, Vec<(u8, i64)>)]) {
    assert!(!niveis.is_empty(), "a CLI não imprimiu o nível das ligas");
    let base = &niveis[0].1;
    let mut fora = Vec::new();
    for (ano, divs) in niveis {
        println!("nível {ano}: {divs:?}");
        for &(div, nivel) in divs {
            if let Some(&(_, b)) = base.iter().find(|(d, _)| *d == div)
                && (nivel - b).abs() > FAIXA_NIVEL
            {
                fora.push(format!("{ano} div {div}: {nivel} (início {b})"));
            }
        }
    }
    assert!(fora.is_empty(), "nível fora da faixa: {fora:?}");
}

/// Story 11.11: o mercado depois de 20 temporadas segue vivo e são: há
/// negócios todo ano sem frenesi, elencos dentro dos limites, poucos sem
/// clube, ninguém em dois elencos e o recorde de transferência existe.
fn mercado_plausivel(world: &uaifoot_engine::World) -> Result<(), Box<dyn Error>> {
    use uaifoot_engine::GameEventKind;
    use uaifoot_engine::mercado::EventoMercado as E;
    let r = uaifoot_engine::mercado::regras(world);
    let clubes = world.gestao.financas.len();
    let (mut compras, mut emprestimos, mut assinados) = (0usize, 0usize, 0usize);
    let (mut rumores, mut liberados) = (0usize, 0usize);
    for e in world.eventos.iter().chain(&world.eventos_anterior) {
        match e.kind {
            GameEventKind::Mercado(E::Transferencia { emprestimo, de, .. }) => {
                if emprestimo {
                    emprestimos += 1;
                } else if de.is_some() {
                    compras += 1;
                } else {
                    assinados += 1;
                }
            }
            GameEventKind::Mercado(E::Rumor { .. }) => rumores += 1,
            GameEventKind::Mercado(E::Liberado { .. }) => liberados += 1,
            _ => {}
        }
    }
    let contratados = world.mercado.contratos.len();
    let livres = world.mercado.livres.len();
    println!(
        "mercado (2 temporadas): {compras} compras, {emprestimos} empréstimos, {assinados} livres \
         contratados, {rumores} rumores, {liberados} liberados; {livres} livres para \
         {contratados} contratados; recorde {:?}",
        world.recordes.maior_transferencia.map(|t| t.valor.0 / 100)
    );
    // 3.4: clubes (a `sim` não tem usuário) que terminam com algum grupo de posição abaixo do
    // mínimo (só impresso: o elenco gerado pelo pack já nasce assim)
    let carentes = world
        .gestao
        .financas
        .keys()
        .filter(|&&c| uaifoot_engine::mercado::ia::grupos_abaixo_do_minimo(world, c) > 0)
        .count();
    println!("grupos de posição: {carentes} de {clubes} clubes com algum abaixo do mínimo");
    let negocios = compras + emprestimos + assinados;
    // ponytail: piso baixo (um negócio a cada 25 clubes)
    assert!(compras > 0 && negocios >= clubes / 25, "mercado parado");
    // M2: o livre de até 5 pontos sob a média e o veterano até 35 anos: a IA
    // contrata do banco de livres (antes eram 0 a 3 em 2 temporadas, com 25
    // no banco; em 16/12/2026, 282 com 158 no banco)
    assert!(
        assinados >= clubes / 25,
        "a IA não contrata livres: {assinados}"
    );
    assert!(negocios <= clubes * 20, "mercado em frenesi");
    assert!(rumores > 0, "nenhum rumor");
    // o banco de livres (gerados e liberados) não engole os contratados
    assert!(livres <= contratados * 3, "livres demais: {livres}");
    assert!(world.recordes.maior_transferencia.is_some());
    let mut vistos = std::collections::BTreeSet::new();
    for (id, c) in world.clubes.iter() {
        if c.selecao.is_some() {
            continue;
        }
        for j in c.profissionais.iter().chain(&c.juniores) {
            assert!(vistos.insert(*j), "atleta em dois elencos");
        }
        if world.gestao.financas.contains_key(&id) {
            let n = c.profissionais.len();
            assert!(
                (11..=usize::from(r.elenco_maximo) + 1).contains(&n),
                "elenco fora dos limites: {id:?} com {n}"
            );
        }
    }
    Ok(())
}

/// Story 12.6: quanto a bilheteria e o patrocínio pesam na receita de cada
/// divisão (dentro das faixas documentadas) e como o público responde ao
/// preço e à fase do time.
fn relatorio_meu_clube(world: &uaifoot_engine::World) {
    use uaifoot_engine::views::gestao::{estadio, financas};
    let fin = &world.gestao.financas;
    // (bilheteria, patrocínio, receita) no último ano, por divisão
    let mut fatia = [(0i64, 0i64, 0i64); 5];
    for (&clube, f) in fin {
        let d = usize::from(financas::divisao(world, clube) - 1);
        for r in f.historico.iter().rev().take(12) {
            for (c, v) in &r.linhas {
                match c {
                    financas::Categoria::Bilheteria => fatia[d].0 += v.0,
                    financas::Categoria::Patrocinio => fatia[d].1 += v.0,
                    _ => {}
                }
                if c.receita() && *c != financas::Categoria::Emprestimo {
                    fatia[d].2 += v.0;
                }
            }
        }
    }
    // item 29: a folha (salários e bicho) do último ano sobre a receita
    let mut folha = [0i64; 5];
    for (&clube, f) in fin {
        let d = usize::from(financas::divisao(world, clube) - 1);
        for r in f.historico.iter().rev().take(12) {
            for (c, v) in &r.linhas {
                if matches!(c, financas::Categoria::Folha | financas::Categoria::Bicho) {
                    folha[d] -= v.0;
                }
            }
        }
    }
    for (d, (bil, pat, rec)) in fatia.iter().enumerate() {
        if *rec <= 0 {
            continue;
        }
        println!("div {}: folha/receita {}%", d + 1, folha[d] * 100 / rec);
        let (b, p) = (bil * 10_000 / rec, pat * 10_000 / rec);
        println!(
            "div {}: bilheteria {}%, patrocínio {}% da receita",
            d + 1,
            b / 100,
            p / 100
        );
        let (bmin, bmax) = FAIXA_BILHETERIA_BPS[d];
        let (pmin, pmax) = FAIXA_PATROCINIO_BPS[d];
        assert!(
            (bmin..=bmax).contains(&b),
            "bilheteria da div {}: {b} bps",
            d + 1
        );
        assert!(
            (pmin..=pmax).contains(&p),
            "patrocínio da div {}: {p} bps",
            d + 1
        );
    }
    // o último jogo de liga em casa de cada clube, como jogo de referência
    let r = estadio::regras(world);
    let mut jogos: std::collections::BTreeMap<_, _> = Default::default();
    for (_, f) in world.partidas.iter() {
        if f.tipo == uaifoot_engine::TipoPartida::Liga && fin.contains_key(&f.mandante) {
            jogos.insert(f.mandante, f.clone());
        }
    }
    // preço: o público médio por divisão com o ingresso a 50%, 100% e 200%
    // da referência; fase: lotação dos três times em melhor e pior fase. Só
    // relatada: entre clubes pesam também torcida e estádio; o efeito isolado
    // da fase é o teste `good_form_and_rivalry_fill_the_stadium` do core.
    let mut preco = [[(0u64, 0u64); 3]; 5];
    let mut fase: [Vec<(i64, u32)>; 5] = Default::default();
    for (&clube, f) in &jogos {
        let d = usize::from(financas::divisao(world, clube) - 1);
        let referencia = estadio::referencia(world, clube);
        for (i, pct) in [50, 100, 200].into_iter().enumerate() {
            let mut w = world.clone();
            let config = estadio::ConfigEstadio {
                precos: Some(referencia.map(|p| p * pct / 100)),
                ..estadio::config(world, clube)
            };
            w.gestao.config_estadio.insert(clube, config);
            let p = estadio::publico(&w, 0, f);
            preco[d][i].0 += u64::from(p.total());
            preco[d][i].1 += 1;
            if pct == 100 {
                fase[d].push((estadio::fase_bps(world, &r, clube, f), p.lotacao_bps()));
            }
        }
    }
    for d in 0..5 {
        let [a, b, c] = preco[d].map(|(s, n)| s / n.max(1));
        if b == 0 {
            continue;
        }
        println!(
            "div {}: público com ingresso 50%/100%/200%: {a}/{b}/{c}",
            d + 1
        );
        assert!(
            a >= b && b >= c,
            "preço mais alto não pode atrair mais gente"
        );
        let f = &mut fase[d];
        f.sort_unstable();
        let media = |x: &[(i64, u32)]| {
            x.iter().map(|y| u64::from(y.1)).sum::<u64>() / x.len().max(1) as u64
        };
        let n = f.len().min(3);
        let (pior, melhor) = (media(&f[..n]), media(&f[f.len() - n..]));
        println!(
            "div {}: lotação na pior fase {}%, na melhor {}%",
            d + 1,
            pior / 100,
            melhor / 100
        );
    }
}

use super::*;
use crate::gestao::estadio::tests::mundo;

fn aplicar_tudo(w: &mut World, out: Vec<Command>) -> Result<(), CoreError> {
    for c in out {
        crate::apply(w, c)?;
    }
    Ok(())
}

fn dia(w: &World) -> Vec<Command> {
    let mut out = Vec::new();
    diario(w, 0, &mut out);
    out
}

#[test]
fn ai_clubs_sign_every_quota_and_get_paid_monthly() -> Result<(), CoreError> {
    let mut w = mundo()?;
    w.gestao
        .financas
        .insert(ClubId(0), financas::FinancasClube::novo(Money::ZERO));
    w.data = Date::new(2027, 2, 1)?;
    let out = dia(&w);
    aplicar_tudo(&mut w, out)?;
    let p = do_clube(&w, ClubId(0));
    assert_eq!(p.contratos.len(), 4);
    assert!(p.ofertas.is_empty());
    let fixo: i64 = p.contratos.iter().map(|c| c.termos.mensal.0).sum();
    assert!(fixo > 0);
    // no dia 1 seguinte o fixo entra no caixa
    w.data = Date::new(2027, 3, 1)?;
    let out = dia(&w);
    aplicar_tudo(&mut w, out)?;
    let f = &w.gestao.financas[&ClubId(0)];
    assert_eq!(
        f.mes.get(&financas::Categoria::Patrocinio),
        Some(&Money(fixo))
    );
    let c = do_clube(&w, ClubId(0));
    assert!(c.contratos.iter().all(|c| c.pago == c.termos.mensal));
    Ok(())
}

#[test]
fn offers_scale_with_the_quota_and_rescission_costs_the_fine() -> Result<(), CoreError> {
    let mut w = mundo()?;
    w.gestao.financas.insert(
        ClubId(0),
        financas::FinancasClube::novo(Money(1_000_000_000)),
    );
    let master = termos(&w, 0, ClubId(0), Cota::Master);
    let secundaria = termos(&w, 0, ClubId(0), Cota::Secundaria);
    assert!(master.mensal > secundaria.mensal);
    assert_eq!(master.bonus.0, master.mensal.0 * 6);
    aplicar(&mut w, ClubId(0), AcaoPatrocinio::Assinar(master))?;
    let caixa = w.gestao.financas[&ClubId(0)].caixa;
    aplicar(
        &mut w,
        ClubId(0),
        AcaoPatrocinio::Encerrar {
            cota: Cota::Master,
            multa: master.multa,
        },
    )?;
    assert_eq!(
        w.gestao.financas[&ClubId(0)].caixa.0,
        caixa.0 - master.multa.0
    );
    assert!(do_clube(&w, ClubId(0)).contratos.is_empty());
    Ok(())
}

#[test]
fn negotiation_accepts_within_the_margin_and_drops_greedy_asks() -> Result<(), CoreError> {
    let mut w = mundo()?;
    w.gestao
        .financas
        .insert(ClubId(0), financas::FinancasClube::novo(Money::ZERO));
    let t = termos(&w, 0, ClubId(0), Cota::Material);
    let prazo = w.data.add_days(15)?;
    aplicar(
        &mut w,
        ClubId(0),
        AcaoPatrocinio::Ofertar(Oferta { termos: t, prazo }),
    )?;
    let r = regras(&w);
    let pedir = |mensal: i64| RespostaPatrocinio::Negociar {
        mensal: Money(mensal),
        meses: 12,
    };
    let mut out = Vec::new();
    responder(
        &w,
        0,
        &r,
        ClubId(0),
        Cota::Material,
        t.marca,
        pedir(t.mensal.0),
        &mut out,
    );
    assert!(matches!(
        out[..],
        [Command::Gestao(ComandoGestao::Patrocinio {
            acao: AcaoPatrocinio::Assinar(n),
            ..
        })] if n.meses == 12 && n.mensal == t.mensal
    ));
    let mut out = Vec::new();
    responder(
        &w,
        0,
        &r,
        ClubId(0),
        Cota::Material,
        t.marca,
        pedir(t.mensal.0 * 2),
        &mut out,
    );
    assert!(matches!(
        out[..],
        [Command::Gestao(ComandoGestao::Patrocinio {
            acao: AcaoPatrocinio::RetirarOferta {
                cota: Cota::Material,
                ..
            },
            ..
        })]
    ));
    Ok(())
}

#[test]
fn relegation_ends_the_contract_without_a_fine() -> Result<(), CoreError> {
    let mut w = mundo()?;
    w.gestao
        .financas
        .insert(ClubId(0), financas::FinancasClube::novo(Money::ZERO));
    let mut t = termos(&w, 0, ClubId(0), Cota::Master);
    t.divisao = 0;
    aplicar(&mut w, ClubId(0), AcaoPatrocinio::Assinar(t))?;
    w.data = Date::new(2027, 2, 1)?;
    let out = dia(&w);
    assert!(out.iter().any(|c| matches!(
        c,
        Command::Gestao(ComandoGestao::Patrocinio {
            acao: AcaoPatrocinio::Encerrar {
                cota: Cota::Master,
                multa: Money::ZERO
            },
            ..
        })
    )));
    Ok(())
}

/// Abre a leva de ofertas da `cota` no clube 0 com prazo em `dias`.
fn abrir_leva(w: &mut World, cota: Cota, dias: i32) -> Result<Vec<Termos>, CoreError> {
    let leva = ofertas(w, 0, ClubId(0), cota);
    let prazo = w.data.add_days(dias)?;
    for &termos in &leva {
        aplicar(
            w,
            ClubId(0),
            AcaoPatrocinio::Ofertar(Oferta { termos, prazo }),
        )?;
    }
    Ok(leva)
}

#[test]
fn a_vacant_quota_gets_several_offers_led_by_the_quota_value() -> Result<(), CoreError> {
    let mut w = mundo()?;
    w.gestao
        .financas
        .insert(ClubId(0), financas::FinancasClube::novo(Money::ZERO));
    let r = regras(&w).into_owned();
    let leva = abrir_leva(&mut w, Cota::Master, 15)?;
    assert!((usize::from(r.ofertas.0)..=usize::from(r.ofertas.1)).contains(&leva.len()));
    // a líder tem o valor da cota; as outras ficam até `variacao_bps` abaixo
    let lider = termos(&w, 0, ClubId(0), Cota::Master);
    assert_eq!(leva[0], lider);
    let piso = lider.mensal.0 * (10_000 - i64::from(r.variacao_bps)) / 10_000;
    assert!(
        leva[1..]
            .iter()
            .all(|t| (piso..=lider.mensal.0).contains(&t.mensal.0))
    );
    let nomes: std::collections::BTreeSet<_> =
        leva.iter().map(|t| nome_marca(t.cota, t.marca)).collect();
    assert_eq!(nomes.len(), leva.len());
    let p = do_clube(&w, ClubId(0));
    assert_eq!(p.ofertas_da_cota(Cota::Master).count(), leva.len());
    assert_eq!(p.oferta(Cota::Master).map(|o| o.termos), Some(lider));
    Ok(())
}

#[test]
fn the_board_signs_the_best_offer_when_the_deadline_passes() -> Result<(), CoreError> {
    let mut w = mundo()?;
    w.gestao
        .financas
        .insert(ClubId(0), financas::FinancasClube::novo(Money::ZERO));
    let leva = abrir_leva(&mut w, Cota::Secundaria, 0)?;
    // no dia do prazo ainda dá para responder
    assert!(dia(&w).iter().all(|c| !matches!(
        c,
        Command::Gestao(ComandoGestao::Patrocinio {
            acao: AcaoPatrocinio::Assinar(_),
            ..
        })
    )));
    w.data = w.data.add_days(1)?;
    // as ofertas são do clube do usuário, que é visto: roda todo dia
    crate::indices::ver_todos(&mut w);
    let out = dia(&w);
    aplicar_tudo(&mut w, out)?;
    let p = do_clube(&w, ClubId(0));
    let c = p
        .contrato(Cota::Secundaria)
        .ok_or(CoreError::InvalidRange)?;
    assert_eq!(c.termos, leva[0]);
    assert_eq!(p.ofertas_da_cota(Cota::Secundaria).count(), 0);
    Ok(())
}

#[test]
fn refusing_one_offer_keeps_the_others_open() -> Result<(), CoreError> {
    let mut w = mundo()?;
    w.gestao
        .financas
        .insert(ClubId(0), financas::FinancasClube::novo(Money::ZERO));
    let leva = abrir_leva(&mut w, Cota::Master, 15)?;
    let r = regras(&w);
    let mut out = Vec::new();
    responder(
        &w,
        0,
        &r,
        ClubId(0),
        Cota::Master,
        leva[0].marca,
        RespostaPatrocinio::Recusar,
        &mut out,
    );
    aplicar_tudo(&mut w, out)?;
    let p = do_clube(&w, ClubId(0));
    assert_eq!(p.ofertas_da_cota(Cota::Master).count(), leva.len() - 1);
    assert!(p.contrato(Cota::Master).is_none());
    // a resposta seguinte vale para a melhor das que ficaram
    let resto: Vec<Oferta> = leva[1..]
        .iter()
        .map(|&termos| Oferta {
            termos,
            prazo: w.data,
        })
        .collect();
    let segunda = melhor(resto.iter()).map(|o| o.termos.marca);
    assert_eq!(p.oferta(Cota::Master).map(|o| o.termos.marca), segunda);
    // a marca recusada não volta à cota na temporada
    let recusada = nome_marca(Cota::Master, leva[0].marca);
    assert!(
        ofertas(&w, 0, ClubId(0), Cota::Master)
            .iter()
            .all(|t| nome_marca(t.cota, t.marca) != recusada)
    );
    Ok(())
}

/// Responde à oferta `i` da leva da cota Master do clube 0 e aplica o dia.
fn responder_a(
    w: &mut World,
    leva: &[Termos],
    i: usize,
    resposta: RespostaPatrocinio,
) -> Result<(), CoreError> {
    let r = regras(w);
    let mut out = Vec::new();
    let marca = leva.get(i).ok_or(CoreError::InvalidRange)?.marca;
    responder(w, 0, &r, ClubId(0), Cota::Master, marca, resposta, &mut out);
    aplicar_tudo(w, out)
}

/// Uma leva de 3 ofertas na cota Master do clube 0.
fn leva_de_3(w: &mut World) -> Result<Vec<Termos>, CoreError> {
    w.gestao
        .financas
        .insert(ClubId(0), financas::FinancasClube::novo(Money::ZERO));
    let mut r = regras(w).into_owned();
    r.ofertas = (3, 3);
    for regras in w.regras.values_mut() {
        regras.clubes.patrocinio = r.clone();
    }
    abrir_leva(w, Cota::Master, 15)
}

#[test]
fn accepting_the_second_offer_signs_it_and_closes_the_others() -> Result<(), CoreError> {
    let mut w = mundo()?;
    let leva = leva_de_3(&mut w)?;
    assert_eq!(leva.len(), 3);
    responder_a(&mut w, &leva, 1, RespostaPatrocinio::Aceitar)?;
    let p = do_clube(&w, ClubId(0));
    assert_eq!(p.contrato(Cota::Master).map(|c| c.termos), Some(leva[1]));
    assert_eq!(p.ofertas_da_cota(Cota::Master).count(), 0);
    Ok(())
}

#[test]
fn refusing_the_second_offer_keeps_the_first_and_third() -> Result<(), CoreError> {
    let mut w = mundo()?;
    let leva = leva_de_3(&mut w)?;
    responder_a(&mut w, &leva, 1, RespostaPatrocinio::Recusar)?;
    let p = do_clube(&w, ClubId(0));
    let abertas: Vec<u16> = p
        .ofertas_da_cota(Cota::Master)
        .map(|o| o.termos.marca)
        .collect();
    assert_eq!(abertas, vec![leva[0].marca, leva[2].marca]);
    assert!(p.contrato(Cota::Master).is_none());
    Ok(())
}

/// Item 8: o tipo da meta varia com o nível do clube e a competição.
#[test]
fn goals_vary_with_the_club_level_and_the_competition() {
    let tipos = |t, r, n| -> Vec<TipoMeta> {
        metas_possiveis(t, r, n, None)
            .into_iter()
            .map(|(k, _)| k)
            .collect()
    };
    // o favorito da Série B pode ter de subir; o fraco da A, de não cair
    assert!(tipos(Torneio::Liga(2), 3, 20).contains(&TipoMeta::Acesso));
    assert!(tipos(Torneio::Liga(1), 18, 20).contains(&TipoMeta::NaoCair));
    assert!(!tipos(Torneio::Liga(1), 3, 20).contains(&TipoMeta::Acesso));
    assert!(tipos(Torneio::Liga(1), 1, 20).contains(&TipoMeta::Titulo));
    // na copa, a fase que cobre a posição esperada: o 5º de 64 vai às quartas
    assert_eq!(
        metas_possiveis(Torneio::Copa, 5, 64, Some(30)),
        vec![(TipoMeta::Fase, 8)]
    );
    // posição: um quarto acima da esperada (o 8º da liga, entre os 6)
    assert!(metas_possiveis(Torneio::Liga(1), 8, 20, None).contains(&(TipoMeta::Posicao, 6)));
    // média de público: só na liga e só com o alvo da temporada anterior
    assert!(
        metas_possiveis(Torneio::Liga(1), 8, 20, Some(30)).contains(&(TipoMeta::MediaPublico, 30))
    );
    assert!(!tipos(Torneio::Liga(1), 8, 20).contains(&TipoMeta::MediaPublico));
}

/// Item 16: o bônus da cota se divide entre as metas pelo peso da competição.
#[test]
fn the_bonus_is_split_among_the_competitions_by_weight() {
    let r = RegrasPatrocinio::default();
    let meta = |tipo| {
        Some(Meta {
            tipo,
            alvo: 4,
            bonus: Money::ZERO,
        })
    };
    let metas = [meta(TipoMeta::Titulo), meta(TipoMeta::Posicao), None, None];
    let t = com_valores(&r, Cota::Master, 0, Money(600), 12, 1, metas);
    assert_eq!(t.bonus, Money(600 * i64::from(r.bonus_meses)));
    // estadual 2 e liga 4: um terço e dois terços
    let bonus: Vec<i64> = t.metas.iter().flatten().map(|m| m.bonus.0).collect();
    assert_eq!(bonus, vec![t.bonus.0 / 3, t.bonus.0 * 2 / 3]);
}

/// A versão de antes do mapa de origem compartilhado: monta o mapa a cada
/// chamada. Guardada só para provar que o resultado não mudou.
fn competicoes_do_clube_antiga(
    world: &World,
    clube: ClubId,
) -> [Option<(crate::CompetitionId, Torneio, Vec<ClubId>)>; 4] {
    let mut out: [Option<(crate::CompetitionId, Torneio, Vec<ClubId>)>; 4] = Default::default();
    let Some(origem) = world.clubes.get(clube).ok().and_then(|c| c.origem.clone()) else {
        return out;
    };
    let ids: std::collections::BTreeMap<&str, ClubId> = world
        .clubes
        .iter()
        .filter_map(|(id, c)| Some((c.origem.as_ref()?.as_str(), id)))
        .collect();
    for (id, c) in world.competicoes.iter() {
        let d = &c.def;
        let vale = d.valid_from <= world.season && d.valid_until.is_none_or(|u| world.season <= u);
        if !vale || !d.participantes.iter().any(|p| p == origem.as_str()) {
            continue;
        }
        let t = financas::torneio(world, d);
        let slot = &mut out[t.indice()];
        let melhor = match (slot.as_ref().map(|x| x.1), t) {
            (None, _) => true,
            (Some(Torneio::Liga(a)), Torneio::Liga(b)) => b < a,
            _ => false,
        };
        if melhor {
            let clubes = d
                .participantes
                .iter()
                .filter_map(|p| ids.get(p.as_str()).copied())
                .collect();
            *slot = Some((id, t, clubes));
        }
    }
    out
}

/// O mapa de origem montado uma vez dá as mesmas competições, na mesma
/// ordem, que a versão que o montava por clube.
#[test]
fn shared_origin_map_matches_the_per_club_lookup() -> Result<(), Box<dyn std::error::Error>> {
    use crate::{Competition, Slug};
    let mut w = mundo()?;
    let modelo = w.clubes.get(ClubId(0))?.clone();
    for (n, o) in ["a", "b", "c", "d", "e", ""].into_iter().enumerate() {
        let mut c = modelo.clone();
        // o último fica sem origem: não disputa nada
        c.origem = (!o.is_empty())
            .then(|| Slug::try_from(o.to_owned()))
            .transpose()?;
        let id = ClubId(u32::try_from(n)?);
        match w.clubes.get_mut(id) {
            Ok(x) => *x = c,
            Err(_) => w.clubes.insert(id, c)?,
        }
    }
    let def = |id: &str, serie: Option<&str>, estado: Option<&str>, de, ate, clubes: &[&str]| {
        uaifoot_rules::CompetitionDef {
            id: id.to_owned(),
            nome: id.to_owned(),
            regras: "padrao".to_owned(),
            participantes: clubes.iter().map(|c| (*c).to_owned()).collect(),
            estado: estado.map(str::to_owned),
            serie: serie.map(str::to_owned),
            renovacao: None,
            valid_from: de,
            valid_until: ate,
            var_disponivel: false,
            var_padrao_ativo: false,
            impedimento_semiautomatico: false,
            var_revisa_escanteio: false,
            window: None,
            world_cup_pause: false,
            exclude_continental: false,
            virada: None,
            divisao: None,
            fases: Vec::new(),
        }
    };
    let defs = [
        def(
            "serie-b",
            Some("serie-b"),
            None,
            2027,
            None,
            &["a", "c", "x"],
        ),
        def(
            "serie-a",
            Some("serie-a"),
            None,
            2027,
            None,
            &["a", "b", "d"],
        ),
        def("estadual", None, Some("RS"), 2027, None, &["b", "a", "e"]),
        def("velha", Some("serie-a"), None, 2020, Some(2026), &["c"]),
        def("copa", None, None, 2027, None, &["e", "d", "a"]),
        def("copa-2", None, None, 2027, None, &["a", "c"]),
    ];
    for (n, d) in (0..).zip(defs) {
        w.competicoes.insert(
            crate::CompetitionId(n),
            Competition {
                origem: None,
                def: d,
            },
        )?;
    }
    w.season = 2027;
    let ids = mapa_de_origem(&w);
    let mut algum = false;
    for (clube, _) in w.clubes.iter() {
        let antiga = competicoes_do_clube_antiga(&w, clube);
        algum |= antiga.iter().any(Option::is_some);
        assert_eq!(competicoes_do_clube_em(&w, &ids, clube), antiga);
        assert_eq!(competicoes_do_clube(&w, clube), antiga);
    }
    assert!(algum, "o mundo de teste tem que pôr clubes em competições");
    Ok(())
}

/// A meta de média de público: o alvo sai 5% acima da média em casa da
/// temporada anterior (em milhares) e é cumprida pela média gravada na
/// temporada da meta.
#[test]
fn attendance_goal_uses_the_recorded_home_average() -> Result<(), Box<dyn std::error::Error>> {
    use crate::competitions::history::{
        ClubStats, CompetitionSummary, FullSeasonHistory, SeasonSummary,
    };
    use crate::{Competition, CompetitionId};
    let mut w = mundo()?;
    let def = uaifoot_rules::CompetitionDef {
        id: "serie-a".to_owned(),
        nome: "Série A".to_owned(),
        regras: "padrao".to_owned(),
        participantes: Vec::new(),
        estado: None,
        serie: Some("serie-a".to_owned()),
        renovacao: None,
        valid_from: 2020,
        valid_until: None,
        var_disponivel: false,
        var_padrao_ativo: false,
        impedimento_semiautomatico: false,
        var_revisa_escanteio: false,
        window: None,
        world_cup_pause: false,
        exclude_continental: false,
        virada: None,
        divisao: Some(1),
        fases: Vec::new(),
    };
    let indice = financas::torneio(&w, &def).indice();
    let liga = CompetitionId(0);
    w.competicoes
        .insert(liga, Competition { origem: None, def })?;
    let temporada = |publico_casa, jogos_com_publico| FullSeasonHistory {
        summary: SeasonSummary {
            year: 2026,
            competitions: [(
                liga,
                CompetitionSummary {
                    classificacao: vec![ClubId(0)],
                    clubes: [(
                        ClubId(0),
                        ClubStats {
                            publico_casa,
                            jogos_com_publico,
                            ..ClubStats::default()
                        },
                    )]
                    .into(),
                    ..CompetitionSummary::default()
                },
            )]
            .into(),
        },
        ligas: Default::default(),
        chaves: Default::default(),
    };
    w.historico
        .recent_seasons
        .insert(2026, temporada(30_000, 2));
    // 15 mil de média: o alvo é 15.750, em milhares 15
    assert_eq!(alvo_de_publico(&w, ClubId(0), liga), Some(15));
    let meta = |alvo| Meta {
        tipo: TipoMeta::MediaPublico,
        alvo,
        bonus: Money(1),
    };
    assert!(meta_cumprida(&w, ClubId(0), 2026, indice, &meta(15)));
    assert!(!meta_cumprida(&w, ClubId(0), 2026, indice, &meta(16)));
    // média abaixo de 2 mil: sem meta de público
    w.historico.recent_seasons.insert(2026, temporada(3_000, 2));
    assert_eq!(alvo_de_publico(&w, ClubId(0), liga), None);
    Ok(())
}

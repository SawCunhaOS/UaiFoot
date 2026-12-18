//! Os termos e as consequencias que os modais de confirmacao mostram antes de
//! uma acao que nao se desfaz (telas 70 a 73): renovar um atleta, pedir
//! demissao, pegar emprestimo no banco e recusar um patrocinio. Cada view so
//! le o estado e usa as mesmas regras do comando que a tela dispara.

use uaifoot_core::gestao::financas::{self, Emprestimo};
use uaifoot_core::gestao::patrocinio::{self, Cota};
use uaifoot_core::mercado::ofertas::{
    TermosJogador, contrato_dos_termos, exigencia, resposta_do_jogador,
};
use uaifoot_core::mercado::pedidos::{PedidoMercado, validar};
use uaifoot_core::mercado::{clube_de, folha_atletas};
use uaifoot_core::{ClubId, Date, Money, PlayerId, World, exigir_saldo, multa_de_demissao};

use crate::EngineError;
use crate::views::home::contrato_de_clube;

/// Como o atleta responde aos termos oferecidos, pela regra do mercado
/// (`resposta_do_jogador`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RespostaPrevista {
    /// Aceita: chegou ao minimo que ele pede.
    Aceita,
    /// Volta com uma contraproposta pela Caixa.
    Contraproposta,
    /// Recusa: longe demais do pedido.
    Recusa,
}

/// Tela 70: renovar o contrato de um atleta do elenco.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RenovacaoView {
    pub jogador: PlayerId,
    pub clube: ClubId,
    /// Salario mensal e fim do contrato atual.
    pub salario_atual: Money,
    pub fim_atual: Date,
    /// O que ele pede (salario, anos e luvas).
    pub pedido: TermosJogador,
    /// Os termos avaliados: os oferecidos ou, sem eles, o pedido.
    pub oferta: TermosJogador,
    /// Fim do contrato novo com a `oferta`.
    pub fim_novo: Date,
    pub resposta: RespostaPrevista,
    /// Folha mensal dos atletas hoje e com a `oferta`.
    pub folha_atual: Money,
    pub folha_nova: Money,
    /// O teto da folha que a diretoria cobra.
    pub teto_folha: Money,
    /// `folha_nova <= teto_folha`.
    pub cabe: bool,
    /// Por que o pedido seria recusado hoje (ja ha negociacao...); `None`
    /// libera o botao.
    pub bloqueio: Option<&'static str>,
    /// V13: o atleta recusou a renovacao ha menos de 30 dias; ela volta a
    /// ser negociada neste dia.
    pub liberada_em: Option<uaifoot_core::Date>,
}

/// A renovacao de `jogador` com `oferta` (ou o proprio pedido dele);
/// `None` se ele nao tem contrato.
pub fn renovacao_view(
    world: &World,
    jogador: PlayerId,
    oferta: Option<TermosJogador>,
) -> Result<Option<RenovacaoView>, EngineError> {
    let (Some(clube), Some(atual)) = (
        clube_de(world, jogador),
        world.mercado.contratos.get(&jogador),
    ) else {
        return Ok(None);
    };
    let pedido = exigencia(world, jogador, clube);
    let oferta = oferta.unwrap_or(pedido);
    let resposta = match resposta_do_jogador(pedido, oferta, jogador) {
        Some(true) => RespostaPrevista::Aceita,
        Some(false) => RespostaPrevista::Contraproposta,
        None => RespostaPrevista::Recusa,
    };
    let folha_atual = folha_atletas(world, clube).unwrap_or(Money::ZERO);
    let folha_nova = folha_atual
        .saturating_sub(atual.salario)
        .saturating_add(oferta.salario);
    let teto_folha = financas::teto_folha(world, clube);
    let bloqueio = validar(
        world,
        &PedidoMercado::Renovar {
            jogador,
            termos: oferta,
        },
    )
    .err()
    .map(|e| match e {
        uaifoot_core::CoreError::AcaoInvalida { motivo } => motivo,
        _ => "renovação indisponível",
    });
    Ok(Some(RenovacaoView {
        jogador,
        clube,
        salario_atual: atual.salario,
        fim_atual: atual.fim,
        pedido,
        oferta,
        fim_novo: contrato_dos_termos(world, clube, oferta).fim,
        resposta,
        folha_atual,
        folha_nova,
        teto_folha,
        cabe: folha_nova <= teto_folha,
        bloqueio,
        liberada_em: uaifoot_core::mercado::renovacao_liberada_em(world, jogador),
    }))
}

/// Tela 71: pedir demissao do clube.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DemissaoPedidaView {
    pub clube: ClubId,
    /// A multa que sai do patrimonio do tecnico; zero com clausula de saida.
    pub multa: Money,
    pub clausula_de_saida: bool,
    /// O saldo do patrimonio hoje e se ele cobre a multa (sem cobrir, o
    /// pedido e recusado).
    pub saldo: Money,
    pub pode_pagar: bool,
    /// O salario mensal que deixa de entrar.
    pub salario: Money,
    /// Reputacao do tecnico hoje e logo depois da saida, em pontos-base (o
    /// "1,7 → 1,5"): a queda e `OfertasRules::reputacao_demissao_bps`.
    pub reputacao: u16,
    pub reputacao_depois: u16,
}

/// O pedido de demissao de hoje; `None` sem contrato de clube.
pub fn demissao_pedida_view(world: &World) -> Result<Option<DemissaoPedidaView>, EngineError> {
    let Some((clube, c)) = contrato_de_clube(world) else {
        return Ok(None);
    };
    let r = &world.regras_carreira()?.ofertas;
    let multa = multa_de_demissao(&c, world.data, r);
    let reputacao = world.tecnicos.get(c.coach_id)?.reputacao;
    Ok(Some(DemissaoPedidaView {
        clube,
        multa,
        clausula_de_saida: c.exit_clause,
        saldo: world.patrimonio.saldo,
        pode_pagar: exigir_saldo(world, multa).is_ok(),
        salario: c.salary,
        reputacao,
        reputacao_depois: reputacao.saturating_sub(r.reputacao_demissao_bps),
    }))
}

/// Tela 72: pegar emprestimo no banco.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EmprestimoView {
    pub clube: ClubId,
    pub valor: Money,
    /// O teto do banco hoje.
    pub teto: Money,
    /// Juros do contrato inteiro em pontos-base (`2_400` = 24%).
    pub juros_bps: u16,
    pub parcelas: u8,
    /// A divida que nasce (valor mais juros) e a parcela mensal.
    pub divida: Emprestimo,
    /// So os juros: `divida.saldo - valor`.
    pub custo_juros: Money,
    /// A primeira parcela sai no proximo dia 1.
    pub primeira_parcela: Date,
    /// Caixa hoje e logo depois do emprestimo.
    pub caixa_atual: Money,
    pub caixa_depois: Money,
    /// O resultado do mes corrente ate hoje e ele menos uma parcela (o que o
    /// mes passa a pesar).
    pub resultado_mes: Money,
    pub resultado_com_parcela: Money,
    /// Por que o banco recusa hoje; `None` libera o botao.
    pub bloqueio: Option<&'static str>,
}

/// O primeiro dia do mes seguinte a `data`.
fn proximo_dia_1(data: Date) -> Date {
    let (ano, mes, _) = data.ymd();
    let (ano, mes) = if mes == 12 {
        (ano + 1, 1)
    } else {
        (ano, mes + 1)
    };
    Date::new(ano, mes, 1).unwrap_or(data)
}

/// O emprestimo de `valor` ao clube do usuario; `None` sem clube com
/// financas.
pub fn emprestimo_view(world: &World, valor: Money) -> Result<Option<EmprestimoView>, EngineError> {
    let Some(clube) = uaifoot_core::gestao::clube_do_usuario(world) else {
        return Ok(None);
    };
    let Some(f) = world.gestao.financas.get(&clube) else {
        return Ok(None);
    };
    let r = financas::regras(world);
    // a mesma conta de `FinancasClube::contratar`
    let saldo = valor
        .0
        .saturating_mul(10_000 + i64::from(r.juros_emprestimo_bps))
        / 10_000;
    let n = i64::from(r.parcelas.max(1));
    let divida = Emprestimo {
        saldo: Money(saldo),
        parcela: Money((saldo + n - 1) / n),
    };
    let resultado_mes = f
        .mes
        .values()
        .fold(Money::ZERO, |a, &v| a.saturating_add(v));
    let bloqueio = financas::validar_emprestimo(world, clube, Some(valor))
        .err()
        .map(|e| match e {
            uaifoot_core::CoreError::AcaoInvalida { motivo } => motivo,
            _ => "empréstimo indisponível",
        });
    Ok(Some(EmprestimoView {
        clube,
        valor,
        teto: financas::teto_emprestimo(world, clube),
        juros_bps: r.juros_emprestimo_bps,
        parcelas: r.parcelas,
        divida,
        custo_juros: Money(saldo - valor.0),
        primeira_parcela: proximo_dia_1(world.data),
        caixa_atual: f.caixa,
        caixa_depois: f.caixa.saturating_add(valor),
        resultado_mes,
        resultado_com_parcela: resultado_mes.saturating_sub(divida.parcela),
        bloqueio,
    }))
}

/// Uma proposta de patrocinio aberta.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PropostaCotaView {
    pub cota: Cota,
    pub marca: String,
    pub mensal: Money,
    pub meses: u8,
}

/// Tela 73: recusar uma oferta aberta de uma cota (qualquer uma, pela
/// marca: decisao de 16/12/2026, item 8).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecusaPatrocinioView {
    /// A oferta recusada: a da marca escolhida no
    /// `PedidoClube::ResponderPatrocinio`.
    pub proposta: PropostaCotaView,
    /// O fixo do contrato inteiro (`mensal * meses`), sem o bonus da meta.
    pub deixa_de_ganhar: Money,
    /// O bonus da meta que tambem fica para tras, e a colocacao que o paga.
    pub bonus: Money,
    pub meta_posicao: u8,
    /// O prazo da resposta: depois dele a diretoria aceita a melhor oferta
    /// que sobrou na cota.
    pub prazo: Date,
    /// As ofertas da mesma cota que ficam abertas, da melhor para a pior; a
    /// primeira e a que a diretoria aceita no prazo ("Ofertas que ficam: 3,
    /// melhor: R$ 20 mil/mes").
    pub ficam: Vec<PropostaCotaView>,
    /// Sem nenhuma que fique: quando chega a proxima leva para a cota (o dia
    /// 1 seguinte), sem a marca recusada.
    pub proxima_proposta: Option<Date>,
}

/// A recusa da oferta aberta da `marca` (`Termos::marca`) na `cota`; `None`
/// sem essa oferta.
pub fn recusa_patrocinio_view(
    world: &World,
    cota: Cota,
    marca: u16,
) -> Option<RecusaPatrocinioView> {
    let clube = uaifoot_core::gestao::clube_do_usuario(world)?;
    let p = patrocinio::do_clube(world, clube);
    let proposta = |o: &patrocinio::Oferta| PropostaCotaView {
        cota: o.termos.cota,
        marca: patrocinio::nome_marca(o.termos.cota, o.termos.marca),
        mensal: o.termos.mensal,
        meses: o.termos.meses,
    };
    let o = p.oferta_da_marca(cota, marca)?;
    let mut ficam: Vec<&patrocinio::Oferta> = p
        .ofertas_da_cota(cota)
        .filter(|x| x.termos.marca != o.termos.marca)
        .collect();
    // a ordem de `patrocinio::melhor`: maior fixo total, depois a que chegou antes
    ficam.sort_by_key(|x| std::cmp::Reverse(patrocinio::valor_total(&x.termos)));
    Some(RecusaPatrocinioView {
        proposta: proposta(o),
        deixa_de_ganhar: o.termos.mensal.saturating_mul(i64::from(o.termos.meses)),
        bonus: o.termos.bonus,
        meta_posicao: o.termos.meta_posicao,
        prazo: o.prazo,
        proxima_proposta: ficam
            .is_empty()
            .then(|| proximo_dia_1(o.prazo.max(world.data))),
        ficam: ficam.into_iter().map(proposta).collect(),
    })
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::views::partida_extras::tests::sessao_em_pre_jogo;

    type TestResult = Result<(), Box<dyn Error>>;

    #[test]
    fn renewal_at_the_asked_terms_is_accepted_and_moves_the_payroll() -> TestResult {
        let s = sessao_em_pre_jogo(42)?;
        let world = &s.sim_state().world;
        let jogador = *world
            .clubes
            .get(ClubId(0))?
            .profissionais
            .first()
            .ok_or("vazio")?;
        let v = renovacao_view(world, jogador, None)?.ok_or("sem contrato")?;
        assert_eq!(v.oferta, v.pedido);
        assert_eq!(v.resposta, RespostaPrevista::Aceita);
        assert_eq!(
            v.folha_nova.0 - v.folha_atual.0,
            v.pedido.salario.0 - v.salario_atual.0
        );
        assert_eq!(v.cabe, v.folha_nova <= v.teto_folha);
        let baixa = TermosJogador {
            salario: Money(v.pedido.salario.0 / 2),
            ..v.pedido
        };
        let recusa = renovacao_view(world, jogador, Some(baixa))?.ok_or("sem contrato")?;
        assert_eq!(recusa.resposta, RespostaPrevista::Recusa);
        Ok(())
    }

    #[test]
    fn loan_terms_follow_the_bank_rule() -> TestResult {
        let s = sessao_em_pre_jogo(42)?;
        let world = &s.sim_state().world;
        let v = emprestimo_view(world, Money(1_000_000))?.ok_or("sem financas")?;
        assert_eq!(v.divida.saldo.0, v.valor.0 + v.custo_juros.0);
        assert!(v.divida.parcela.0 * i64::from(v.parcelas) >= v.divida.saldo.0);
        assert_eq!(v.primeira_parcela.day(), 1);
        assert!(v.primeira_parcela > world.data);
        assert_eq!(v.caixa_depois.0, v.caixa_atual.0 + v.valor.0);
        let acima = emprestimo_view(world, Money(v.teto.0 + 1))?.ok_or("sem clube")?;
        assert!(acima.bloqueio.is_some());
        Ok(())
    }

    #[test]
    fn next_first_of_month_wraps_the_year() -> TestResult {
        assert_eq!(
            proximo_dia_1(Date::new(2027, 12, 15)?),
            Date::new(2028, 1, 1)?
        );
        assert_eq!(
            proximo_dia_1(Date::new(2027, 1, 1)?),
            Date::new(2027, 2, 1)?
        );
        Ok(())
    }

    #[test]
    fn resignation_and_sponsor_views_read_without_panicking() -> TestResult {
        let s = sessao_em_pre_jogo(42)?;
        let world = &s.sim_state().world;
        let d = demissao_pedida_view(world)?.ok_or("sem contrato")?;
        assert_eq!(d.pode_pagar, d.saldo >= d.multa);
        assert_eq!(d.reputacao_depois, d.reputacao.saturating_sub(200));
        let clube = uaifoot_core::gestao::clube_do_usuario(world).ok_or("sem clube")?;
        let p = patrocinio::do_clube(world, clube);
        for cota in Cota::ALL {
            let Some(melhor) = p.oferta(cota) else {
                continue;
            };
            if let Some(r) = recusa_patrocinio_view(world, cota, melhor.termos.marca) {
                assert_eq!(r.proposta.cota, cota);
                assert!(r.ficam.iter().all(|o| o.cota == cota));
                assert!(r.ficam.iter().all(|o| o.mensal <= r.proposta.mensal));
                assert_eq!(r.proxima_proposta.is_some(), r.ficam.is_empty());
            }
        }
        Ok(())
    }
}

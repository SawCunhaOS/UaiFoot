//! Épico 11: as projeções do mercado (Central de contratos, Contratações e o
//! texto dos eventos do mercado da bola).

use uaifoot_core::gestao::{clube_do_usuario, financas};
use uaifoot_core::mercado::{self, Etapa, EventoMercado, Fase, Listagem, TipoOferta, ofertas};
use uaifoot_core::{
    ClubId, ContratoJogador, Date, InboxItemId, InboxOptionId, Money, NationId, PlayerId,
    UserCommand, World,
};

use super::competitions::nome_clube;
use super::match_live::nome_jogador;

/// Uma linha da Central de contratos.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContratoLinha {
    pub jogador: PlayerId,
    pub nome: String,
    pub idade: u8,
    pub forca: u8,
    pub contrato: ContratoJogador,
    /// Meses (de 30 dias) até o fim.
    pub meses_restantes: u16,
    /// Abaixo do primeiro alerta (12 meses).
    pub alerta: bool,
}

/// Story 11.1: a Central de contratos do clube do usuário, do fim mais
/// próximo para o mais distante.
pub fn contratos_view(world: &World) -> Option<Vec<ContratoLinha>> {
    let clube = clube_do_usuario(world)?;
    let r = mercado::regras(world);
    let alerta = i32::from(r.alertas_meses[0]) * 365 / 12;
    let mut linhas: Vec<ContratoLinha> = world
        .mercado
        .contratos
        .iter()
        .filter(|(_, k)| k.clube == clube)
        .filter_map(|(&id, k)| {
            let p = world.jogadores.get(id).ok()?;
            let dias = k.dias_restantes(world.data);
            Some(ContratoLinha {
                jogador: id,
                nome: nome_jogador(world, id),
                idade: p.idade_em(world.data),
                forca: financas::forca(world, p),
                contrato: *k,
                meses_restantes: u16::try_from(dias / 30).unwrap_or(u16::MAX),
                alerta: dias <= alerta,
            })
        })
        .collect();
    linhas.sort_by_key(|l| (l.contrato.fim, l.jogador));
    Some(linhas)
}

/// Story 11.6: os filtros da busca de Contratações (`None`: qualquer).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BuscaFiltro {
    /// `0` goleiro, `1` defesa, `2` meio, `3` ataque.
    pub setor: Option<u8>,
    pub idade_max: Option<u8>,
    pub forca_min: u8,
    pub valor_max: Option<Money>,
    pub pais: Option<NationId>,
    /// Só os sem clube.
    pub so_livres: bool,
}

/// Um atleta na busca ou nos observados.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MercadoLinha {
    pub jogador: PlayerId,
    pub nome: String,
    pub pos: String,
    pub idade: u8,
    pub forca: u8,
    /// `None`: livre.
    pub clube: Option<(ClubId, String)>,
    pub pais: String,
    /// O que o clube pede (livre: zero).
    pub pedido: Money,
    pub salario: Money,
    pub fim: Option<Date>,
    pub listagem: Option<Listagem>,
    pub negociando: bool,
    /// Nos últimos meses de contrato: cabe o pré-contrato.
    pub pre_contrato: bool,
}

fn setor_num(s: Option<uaifoot_core::Setor>) -> u8 {
    use uaifoot_core::Setor as S;
    match s {
        Some(S::Goleiro) => 0,
        Some(S::Defesa) => 1,
        Some(S::Meio) => 2,
        Some(S::Ataque) | None => 3,
    }
}

fn linha(world: &World, id: PlayerId) -> Option<MercadoLinha> {
    let p = world.jogadores.get(id).ok()?;
    let k = world.mercado.contratos.get(&id);
    let r = mercado::regras(world);
    let pre = i32::from(r.pre_contrato_meses) * 365 / 12;
    Some(MercadoLinha {
        jogador: id,
        nome: nome_jogador(world, id),
        pos: format!("{:?}", super::squad::posicao_principal(world, p)).to_uppercase(),
        idade: p.idade_em(world.data),
        forca: financas::forca(world, p),
        clube: k.map(|k| (k.clube, nome_clube(world, k.clube))),
        pais: world
            .selecoes
            .get(p.pais)
            .ok()
            .and_then(|n| world.nomes.get(n.nome).ok())
            .unwrap_or_default()
            .to_owned(),
        pedido: if k.is_some() {
            ofertas::pedido_do_clube(world, id)
        } else {
            Money::ZERO
        },
        salario: k.map_or_else(|| mercado::salario_de_mercado(world, p), |k| k.salario),
        fim: k.map(|k| k.fim),
        listagem: world.mercado.listados.get(&id).copied(),
        negociando: ofertas::negociando(&world.mercado, id),
        pre_contrato: k
            .is_some_and(|k| k.emprestimo.is_none() && k.dias_restantes(world.data) <= pre),
    })
}

/// Story 11.6: a busca de Contratações, da maior força para a menor: os
/// atletas dos outros clubes e os livres que passam no `filtro`, até `limite`,
/// e quantos passaram ao todo.
pub fn busca_view(
    world: &World,
    filtro: &BuscaFiltro,
    limite: usize,
) -> (Vec<MercadoLinha>, usize) {
    let meu = clube_do_usuario(world);
    let mut ids: Vec<(u8, PlayerId)> = world
        .mercado
        .contratos
        .iter()
        .filter(|(_, k)| Some(k.clube) != meu && !filtro.so_livres)
        .map(|(&id, _)| id)
        .chain(world.mercado.livres.iter().copied())
        .filter_map(|id| {
            let p = world.jogadores.get(id).ok()?;
            let ok = !p.aposentado
                && filtro.setor.is_none_or(|s| setor_num(p.setor()) == s)
                && filtro.idade_max.is_none_or(|i| p.idade_em(world.data) <= i)
                && filtro.pais.is_none_or(|n| p.pais == n);
            let forca = financas::forca(world, p);
            (ok && forca >= filtro.forca_min).then_some((forca, id))
        })
        .collect();
    // o valor sai só para quem passou nos outros filtros (é a conta mais cara)
    if let Some(max) = filtro.valor_max {
        ids.retain(|&(_, id)| {
            world.mercado.livres.contains(&id) || ofertas::pedido_do_clube(world, id) <= max
        });
    }
    ids.sort_by_key(|&(f, id)| (std::cmp::Reverse(f), id));
    let total = ids.len();
    let linhas = ids
        .into_iter()
        .take(limite)
        .filter_map(|(_, id)| linha(world, id))
        .collect();
    (linhas, total)
}

/// Os países com atletas no mercado, do que tem mais para o que tem menos.
pub fn paises_view(world: &World) -> Vec<(NationId, String)> {
    let mut n: std::collections::BTreeMap<NationId, usize> = Default::default();
    for id in world.mercado.contratos.keys().chain(&world.mercado.livres) {
        if let Ok(p) = world.jogadores.get(*id) {
            *n.entry(p.pais).or_default() += 1;
        }
    }
    let mut v: Vec<_> = n.into_iter().collect();
    v.sort_by_key(|&(id, c)| (std::cmp::Reverse(c), id));
    v.into_iter()
        .filter_map(|(id, _)| {
            let s = world.selecoes.get(id).ok()?;
            Some((id, world.nomes.get(s.nome).ok()?.to_owned()))
        })
        .collect()
}

/// Story 11.6: os observados do usuário (a lista da gestão, story 8-4).
pub fn observados_view(world: &World) -> Vec<MercadoLinha> {
    world
        .gestao
        .observados
        .iter()
        .filter_map(|&id| linha(world, id))
        .collect()
}

/// Uma negociação na aba Propostas.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PropostaLinha {
    pub oferta: u32,
    pub jogador: PlayerId,
    pub nome: String,
    /// O outro clube (`None`: o atleta livre ou a renovação).
    pub outro: Option<String>,
    /// O usuário vende (proposta recebida).
    pub recebida: bool,
    pub renovacao: bool,
    pub tipo: TipoOferta,
    pub valor: Money,
    pub etapa: Etapa,
    /// O item da Caixa que decide esta fase, se houver.
    pub item: Option<(InboxItemId, Fase)>,
    /// A resposta ao `item` já na fila do usuário: vale quando o dia virar,
    /// e a tela mostra o pendente no lugar dos botões.
    pub resposta_na_fila: Option<InboxOptionId>,
}

/// A resposta ao item `item` da Caixa na fila do usuário; o último
/// `Responder` enfileirado é o que vale (como na Caixa de entrada).
pub fn resposta_na_fila(world: &World, item: InboxItemId) -> Option<InboxOptionId> {
    world
        .comandos_do_usuario
        .iter()
        .rev()
        .find_map(|c| match c {
            UserCommand::Responder { id, opcao, .. } if *id == item => Some(*opcao),
            _ => None,
        })
}

/// Story 11.6: as negociações abertas do usuário, enviadas e recebidas.
pub fn propostas_view(world: &World) -> Vec<PropostaLinha> {
    let Some(meu) = clube_do_usuario(world) else {
        return Vec::new();
    };
    world
        .mercado
        .ofertas
        .iter()
        .map(|(&id, o)| {
            let recebida = o.vendedor == Some(meu) && o.comprador != meu;
            let outro = if recebida {
                Some(o.comprador)
            } else {
                o.vendedor.filter(|&v| v != meu)
            };
            let item = world.mercado.itens.iter().find_map(|(&i, a)| match a {
                mercado::Assunto::Oferta { oferta, fase } if *oferta == id => Some((i, *fase)),
                _ => None,
            });
            PropostaLinha {
                oferta: id,
                jogador: o.jogador,
                nome: nome_jogador(world, o.jogador),
                outro: outro.map(|c| nome_clube(world, c)),
                recebida,
                renovacao: o.vendedor == Some(o.comprador),
                tipo: o.tipo,
                valor: o.valor,
                etapa: o.etapa,
                item,
                resposta_na_fila: item.and_then(|(i, _)| resposta_na_fila(world, i)),
            }
        })
        .collect()
}

/// O valor em centavos, como texto: quem mostra formata (`ui::money_feed`
/// no `game/`), para haver um formatador de dinheiro so.
fn centavos(v: uaifoot_core::Money) -> String {
    v.0.to_string()
}

/// Os sujeitos de um evento do mercado para o feed: a chave do subtipo,
/// clube, atleta e os extras do subtipo.
pub fn sujeitos_evento(world: &World, e: EventoMercado) -> Vec<String> {
    let (clube, jogador) = e.sujeitos();
    let mut v = vec![
        String::new(),
        nome_clube(world, clube),
        nome_jogador(world, jogador),
    ];
    let (chave, extras): (&str, Vec<String>) = match e {
        EventoMercado::ContratoVencendo { meses, .. } => {
            ("contratoVencendo", vec![meses.to_string()])
        }
        EventoMercado::Liberado { .. } => ("liberado", vec![]),
        EventoMercado::Renovado { anos, .. } => ("renovado", vec![anos.to_string()]),
        EventoMercado::Transferencia {
            de,
            valor,
            emprestimo,
            ..
        } => (
            if emprestimo {
                "emprestimo"
            } else {
                "transferencia"
            },
            vec![
                de.map_or_else(|| "livre".to_owned(), |c| nome_clube(world, c)),
                centavos(valor),
            ],
        ),
        EventoMercado::PropostaRecusada { valor, .. } => {
            ("propostaRecusada", vec![centavos(valor)])
        }
        EventoMercado::RecordeTransferencia { valor, .. } => ("recorde", vec![centavos(valor)]),
        EventoMercado::Rumor { .. } => ("rumor", vec![]),
        EventoMercado::RumorDesmentido { .. } => ("rumorDesmentido", vec![]),
        EventoMercado::Pedido { .. } => ("pedido", vec![]),
        EventoMercado::PromessaQuebrada { .. } => ("promessaQuebrada", vec![]),
        EventoMercado::Estrela { .. } => ("estrela", vec![]),
        EventoMercado::Leilao { .. } => ("leilao", vec![]),
    };
    chave.clone_into(&mut v[0]);
    v.extend(extras);
    v
}

/// V6: o que o clube vendedor deve responder a uma proposta.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RespostaEstimada {
    Aceita,
    Contraproposta,
    Recusa,
}

/// V6 (tela 41): a estimativa da resposta do clube a uma proposta de compra
/// ou troca, antes de mandar.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ChanceDeAceite {
    /// `0..=100`.
    pub chance_pct: u8,
    pub resposta: RespostaEstimada,
}

/// Abaixo desta fracao do pedido (%) o clube recusa; daqui ate o pedido, ele
/// contrapropoe. E o corte de `mercado::sistema` (resposta do clube).
const CORTE_CONTRAPROPOSTA_PCT: i64 = 70;
/// A chance no corte da contraproposta; sobe em linha ate quase certa no
/// pedido (a resposta final ainda passa pelo atleta).
const CHANCE_NO_CORTE: i64 = 30;
const CHANCE_PERTO_DO_PEDIDO: i64 = 90;

/// V6: estima a resposta do clube vendedor a `valor` mais `bonus` pelo
/// `jogador`, pelas mesmas contas da etapa `Market` (so leitura): a multa
/// sempre leva, o elenco curto recusa, o pedido do clube aceita e, de 70% do
/// pedido para cima, vem contraproposta, com a chance subindo em linha.
/// `None` sem vendedor (livre, pre-contrato) ou no emprestimo, que depende da
/// forca do atleta no elenco e nao do valor.
pub fn chance_de_aceite(
    world: &World,
    jogador: PlayerId,
    tipo: TipoOferta,
    valor: Money,
    bonus: Money,
) -> Option<ChanceDeAceite> {
    let contrato = world.mercado.contratos.get(&jogador)?;
    let troca = match tipo {
        TipoOferta::Compra => Money::ZERO,
        TipoOferta::Troca { jogador } => ofertas::valor_de_mercado(world, jogador),
        TipoOferta::Emprestimo { .. } | TipoOferta::PreContrato => return None,
    };
    let total = valor.0.saturating_add(bonus.0).saturating_add(troca.0);
    let certa = |resposta, chance_pct| {
        Some(ChanceDeAceite {
            chance_pct,
            resposta,
        })
    };
    if total >= contrato.multa.0 {
        return certa(RespostaEstimada::Aceita, 100);
    }
    let curto = world
        .clubes
        .get(contrato.clube)
        .is_ok_and(|c| c.profissionais.len() <= usize::from(mercado::regras(world).elenco_minimo));
    if curto {
        return certa(RespostaEstimada::Recusa, 0);
    }
    let pedido = ofertas::pedido_do_clube(world, jogador).0.max(1);
    if total >= pedido {
        return certa(RespostaEstimada::Aceita, 100);
    }
    let pct = total.saturating_mul(100) / pedido;
    if pct < CORTE_CONTRAPROPOSTA_PCT {
        return certa(RespostaEstimada::Recusa, 0);
    }
    let faixa = 100 - CORTE_CONTRAPROPOSTA_PCT;
    let chance = CHANCE_NO_CORTE
        + (pct - CORTE_CONTRAPROPOSTA_PCT) * (CHANCE_PERTO_DO_PEDIDO - CHANCE_NO_CORTE) / faixa;
    certa(
        RespostaEstimada::Contraproposta,
        u8::try_from(chance.clamp(0, 100)).unwrap_or(0),
    )
}

#[cfg(test)]
#[path = "mercado_tests.rs"]
mod mercado_tests;

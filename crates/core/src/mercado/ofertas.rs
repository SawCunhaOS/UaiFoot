//! Stories 11.2 a 11.5: janelas e limites, propostas ao clube, negociação com
//! o atleta e o empresário, livres, pré-contrato e juniores.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{ContratoJogador, Mercado, novo_contrato, regras, salario_de_mercado};
use crate::gestao::{clube_do_usuario, financas};
use crate::{ClubId, CoreError, Date, Money, PlayerId, World};
use uaifoot_rules::RegrasMercado;

/// O que o comprador oferece ao clube.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum TipoOferta {
    Compra,
    /// Até o fim da temporada; `opcao` é o preço de compra ao fim.
    Emprestimo {
        opcao: Option<Money>,
    },
    /// O `jogador` do comprador vai para o vendedor, mais o `valor`.
    Troca {
        jogador: PlayerId,
    },
    /// Nos últimos meses de contrato: acerto só com o atleta, que chega no fim
    /// do contrato atual.
    PreContrato,
}

/// O que o atleta pede ou recebe: salário mensal, duração e luvas.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TermosJogador {
    pub salario: Money,
    pub anos: u8,
    pub luvas: Money,
}

/// Em que pé está a negociação.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Etapa {
    /// O clube vendedor responde em `ate`.
    Clube { ate: Date },
    /// O vendedor pediu `valor`; a decisão está na Caixa.
    ContrapropostaClube { valor: Money },
    /// Proposta da IA por um atleta do usuário, na Caixa.
    Recebida,
    /// O usuário pediu `valor` à IA, que responde em `ate`.
    ContrapropostaUsuario { valor: Money, ate: Date },
    /// Clube de acordo: falta o contrato do atleta.
    Pessoal,
    /// O atleta responde aos `termos` em `ate`.
    Jogador { ate: Date, termos: TermosJogador },
    /// O atleta pediu `termos`; a decisão está na Caixa.
    ContrapropostaJogador { termos: TermosJogador },
    /// Tudo acertado: o atleta muda em `em`.
    Fechada { em: Date, termos: TermosJogador },
    /// G11: o clube vendedor responde em `ate`; de acordo, os `termos` do
    /// usuário vão direto ao atleta ([`Etapa::Jogador`]). Variante no fim:
    /// o save antigo segue lido.
    ClubeComTermos { ate: Date, termos: TermosJogador },
    /// G11: a contraproposta do vendedor a uma proposta com termos: o
    /// usuário aceitando `valor`, os `termos` seguem ao atleta
    /// ([`Etapa::Jogador`]) sem o passo "acerte com o atleta". Variante no
    /// fim: o save antigo segue lido.
    ContrapropostaClubeComTermos { valor: Money, termos: TermosJogador },
}

/// Uma negociação em que o usuário compra ou vende.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Oferta {
    pub jogador: PlayerId,
    /// `None`: atleta livre.
    pub vendedor: Option<ClubId>,
    pub comprador: ClubId,
    pub tipo: TipoOferta,
    /// Valor total ao vendedor (no empréstimo, a taxa).
    pub valor: Money,
    /// Parcelas mensais do valor, `1..=12`.
    pub parcelas: u8,
    /// Percentual da próxima venda devido ao vendedor, em pontos-base.
    pub revenda_bps: u16,
    /// Bônus ao vendedor, pago com a primeira parcela.
    pub bonus: Money,
    pub etapa: Etapa,
}

/// A personalidade do empresário (story 11.4).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Empresario {
    /// Pede mais salário e luvas.
    Ganancioso,
    /// Segura o atleta no clube: pede mais para sair, menos para renovar.
    Leal,
    /// Responde em um dia e aceita um pouco menos; a Caixa dá menos prazo.
    Apressado,
}

/// O empresário do atleta, fixo pelo ID.
pub fn empresario(jogador: PlayerId) -> Empresario {
    match jogador.0.wrapping_mul(2_654_435_761) % 3 {
        0 => Empresario::Ganancioso,
        1 => Empresario::Leal,
        _ => Empresario::Apressado,
    }
}

fn mes_dia(d: Date) -> (u8, u8) {
    (d.month(), d.day())
}

/// Story 11.2: a janela de transferências está aberta em `data`?
pub fn janela_aberta(world: &World, data: Date) -> bool {
    aberta(&regras(world), data)
}

fn aberta(r: &RegrasMercado, data: Date) -> bool {
    let hoje = mes_dia(data);
    r.janelas
        .iter()
        .any(|&(ini, fim)| ini <= hoje && hoje <= fim)
}

/// Story 18.3 (AD-20): a competição conta para as regras de mercado dos
/// clubes que ela lista: nacional e no calendário da temporada.
fn liga_nacional(world: &World, d: &uaifoot_rules::CompetitionDef) -> bool {
    !d.continental() && world.calendario.competicoes.contains(&d.id)
}

/// Story 18.3 (AD-20): as regras de mercado da liga do clube (a primeira
/// competição nacional do calendário que o tem); sem liga, as do mundo.
/// Para muitos clubes no mesmo dia, use [`JanelasDoDia`].
pub fn regras_do_clube(world: &World, clube: ClubId) -> std::borrow::Cow<'_, RegrasMercado> {
    let Some(origem) = world.clubes.get(clube).ok().and_then(|c| c.origem.as_ref()) else {
        return regras(world);
    };
    world
        .competicoes
        .iter()
        .map(|(_, c)| &c.def)
        .find(|d| liga_nacional(world, d) && d.participantes.iter().any(|p| p == origem.as_str()))
        .and_then(|d| world.regras.get(&d.regras))
        .map_or_else(|| regras(world), |r| std::borrow::Cow::Borrowed(&r.mercado))
}

/// [`regras_do_clube`] de todos os clubes, montado uma vez por dia pelos
/// sistemas que perguntam pela janela de muitos clubes: a busca varre todas
/// as competições comparando textos (31% do dia com o pack completo).
pub(crate) struct JanelasDoDia<'w> {
    world: &'w World,
    /// Origem -> regras da primeira competição (ordem de `CompetitionId`) que
    /// a lista; `None` se o id de regras dela não existe (valem as do mundo,
    /// como em [`regras_do_clube`]).
    por_origem: BTreeMap<&'w str, Option<&'w RegrasMercado>>,
    padrao: std::borrow::Cow<'w, RegrasMercado>,
}

impl<'w> JanelasDoDia<'w> {
    pub(crate) fn new(world: &'w World) -> Self {
        let mut por_origem = BTreeMap::new();
        for (_, c) in world.competicoes.iter() {
            if !liga_nacional(world, &c.def) {
                continue;
            }
            let r = world.regras.get(&c.def.regras).map(|r| &r.mercado);
            for p in &c.def.participantes {
                por_origem.entry(p.as_str()).or_insert(r);
            }
        }
        Self {
            world,
            por_origem,
            padrao: regras(world),
        }
    }

    /// O mesmo que [`regras_do_clube`].
    fn regras(&self, clube: ClubId) -> &RegrasMercado {
        self.world
            .clubes
            .get(clube)
            .ok()
            .and_then(|c| c.origem.as_ref())
            .and_then(|o| self.por_origem.get(o.as_str()).copied().flatten())
            .unwrap_or(&self.padrao)
    }

    /// O mesmo que [`janela_do_clube`].
    pub(crate) fn aberta(&self, clube: ClubId, data: Date) -> bool {
        aberta(self.regras(clube), data)
    }
}

/// Story 18.3: a janela do país do clube está aberta em `data`?
pub fn janela_do_clube(world: &World, clube: ClubId, data: Date) -> bool {
    aberta(&regras_do_clube(world, clube), data)
}

/// A próxima data com a janela aberta (hoje, se aberta).
pub fn proxima_janela(world: &World, data: Date) -> Date {
    proxima(&regras(world), data)
}

/// Story 18.3: [`proxima_janela`] na janela do país do clube.
pub fn proxima_janela_do_clube(world: &World, clube: ClubId, data: Date) -> Date {
    proxima(&regras_do_clube(world, clube), data)
}

fn proxima(r: &RegrasMercado, data: Date) -> Date {
    let mut candidatas: Vec<Date> = [data.year(), data.year() + 1]
        .into_iter()
        .flat_map(|ano| {
            r.janelas
                .iter()
                .filter_map(move |&((m, d), _)| Date::new(ano, m, d).ok())
        })
        .filter(|&d| d >= data)
        .collect();
    if aberta(r, data) {
        return data;
    }
    candidatas.sort_unstable();
    candidatas.first().copied().unwrap_or(data)
}

/// O valor de mercado: meses do salário de referência pela idade, mais caro
/// para a estrela e mais barato no fim do contrato.
// ponytail: idade e força só; o potencial e a média de notas entram quando o
// valor pesar nas decisões
pub fn valor_de_mercado(world: &World, jogador: PlayerId) -> Money {
    let Ok(p) = world.jogadores.get(jogador) else {
        return Money::ZERO;
    };
    let r = regras(world);
    let base = salario_de_mercado(world, p)
        .0
        .saturating_mul(i64::from(r.meses_valor));
    let idade_bps: i64 = match p.idade_em(world.data) {
        0..=21 => 14_000,
        22..=27 => 12_000,
        28..=30 => 10_000,
        31..=32 => 6_000,
        _ => 3_000,
    };
    let mut v = base.saturating_mul(idade_bps) / 10_000;
    if super::estrela(world, jogador) {
        v = v.saturating_mul(13) / 10;
    }
    let curto = world.mercado.contratos.get(&jogador).is_some_and(|k| {
        k.dias_restantes(world.data) <= i32::from(r.pre_contrato_meses) * 365 / 12
    });
    if curto {
        v /= 2;
    }
    Money(v)
}

/// Story 11.5: a compensação de formação de um júnior: um valor por ano de
/// base até os 21.
pub fn compensacao_formacao(world: &World, jogador: PlayerId) -> Money {
    let r = regras(world);
    let anos = world.jogadores.get(jogador).map_or(0, |p| {
        22_i64
            .saturating_sub(i64::from(p.idade_em(world.data)))
            .clamp(1, 6)
    });
    Money(r.compensacao_formacao_ano.saturating_mul(anos))
}

/// O júnior de algum clube?
pub fn junior(world: &World, jogador: PlayerId) -> bool {
    world
        .mercado
        .contratos
        .get(&jogador)
        .and_then(|k| world.clubes.get(k.clube).ok())
        .is_some_and(|c| c.juniores.contains(&jogador))
}

/// Quanto o vendedor pede: o valor de mercado, menos se está à venda e mais
/// para o titular; o júnior sai pela compensação de formação; a multa é teto.
pub fn pedido_do_clube(world: &World, jogador: PlayerId) -> Money {
    if junior(world, jogador) {
        return compensacao_formacao(world, jogador);
    }
    let v = valor_de_mercado(world, jogador).0;
    let v = match world.mercado.listados.get(&jogador) {
        Some(_) => v.saturating_mul(9) / 10,
        None => v.saturating_mul(12) / 10,
    };
    let multa = world
        .mercado
        .contratos
        .get(&jogador)
        .map_or(i64::MAX, |k| k.multa.0);
    Money(v.min(multa))
}

/// A verba de reforços (story 10.8): [`financas::verba`].
pub fn orcamento(world: &World, clube: ClubId) -> Money {
    financas::verba(world, clube)
}

/// Story 10.8: em crise a diretoria veta contratações (transfer ban).
pub fn transfer_ban(world: &World, clube: ClubId) -> bool {
    world
        .gestao
        .financas
        .get(&clube)
        .is_some_and(|f| f.meses_vermelho >= financas::regras(world).meses_venda_forcada)
}

/// O atributo Negociação do técnico do clube (`1..=20`; `10` sem ficha).
fn negociacao(world: &World, clube: ClubId) -> i64 {
    world
        .clubes
        .get(clube)
        .ok()
        .and_then(|c| world.tecnicos.get(c.tecnico).ok())
        .and_then(|t| t.ficha.as_ref())
        .map_or(10, |f| i64::from(f.atributos.negociacao))
}

/// Story 11.4: o que o atleta pede para assinar com `clube`. O empresário e a
/// estrela pesam; o atributo Negociação do técnico baixa a conta (1,5% por
/// ponto acima de 10).
pub fn exigencia(world: &World, jogador: PlayerId, clube: ClubId) -> TermosJogador {
    let r = regras(world);
    let Ok(p) = world.jogadores.get(jogador) else {
        return TermosJogador {
            salario: Money::ZERO,
            anos: 1,
            luvas: Money::ZERO,
        };
    };
    let atual = world.mercado.contratos.get(&jogador);
    let muda = atual.is_none_or(|k| k.clube != clube);
    let mut s = salario_de_mercado(world, p).0;
    match atual {
        // ninguém sai por menos do que ganha
        Some(k) if muda => s = s.max(k.salario.0.saturating_mul(11) / 10),
        // item 29: na renovação, a meio caminho entre o salário de hoje e o de
        // mercado quando ele caiu; manter o antigo inteiro (e o empresário
        // ganancioso somar 25% por cima) fazia a folha só crescer
        Some(k) if k.salario.0 > s => s += (k.salario.0 - s) / 2,
        _ => {}
    }
    if super::estrela(world, jogador) {
        s = s.saturating_mul(i64::from(r.estrela_salario_bps)) / 10_000;
    }
    let (fator, meses_luvas) = match empresario(jogador) {
        Empresario::Ganancioso => (125, 4),
        Empresario::Leal if muda => (110, 1),
        Empresario::Leal => (95, 1),
        Empresario::Apressado => (95, 2),
    };
    s = s.saturating_mul(fator) / 100;
    s = s.saturating_mul(1_000 - (negociacao(world, clube) - 10) * 15) / 1_000;
    let anos = match p.idade_em(world.data) {
        0..=24 => 4,
        25..=29 => 3,
        30..=32 => 2,
        _ => 1,
    };
    TermosJogador {
        salario: Money(s.max(0)),
        anos,
        luvas: Money(s.max(0).saturating_mul(meses_luvas)),
    }
}

/// Story 11.4: a resposta do atleta aos `termos`: aceita a partir de 95% do
/// pedido (o apressado, 90%), contrapropõe a partir de 75% e recusa abaixo.
pub fn resposta_do_jogador(
    pedido: TermosJogador,
    termos: TermosJogador,
    jogador: PlayerId,
) -> Option<bool> {
    let minimo = if empresario(jogador) == Empresario::Apressado {
        90
    } else {
        95
    };
    let s = termos.salario.0.saturating_mul(100);
    let luvas_ok = termos.luvas.0.saturating_mul(2) >= pedido.luvas.0;
    if s >= pedido.salario.0.saturating_mul(minimo) && luvas_ok {
        Some(true)
    } else if s >= pedido.salario.0.saturating_mul(75) {
        Some(false)
    } else {
        None
    }
}

/// Jogos do atleta nesta temporada pela competição em que o `clube` também
/// joga, se chegam ao limite da troca de clube (story 11.2).
fn barrado_na_competicao(world: &World, jogador: PlayerId, clube: ClubId) -> bool {
    let r = regras(world);
    let mut jogos: std::collections::BTreeMap<crate::CompetitionId, u8> = Default::default();
    let mut joga: std::collections::BTreeSet<crate::CompetitionId> = Default::default();
    let temporada = world.data.year();
    let da_temporada = || {
        world
            .partidas
            .iter()
            .filter_map(|(_, f)| Some((f.fase?.competicao, f)))
            .filter(|(_, f)| f.data.year() == temporada)
    };
    for (c, f) in da_temporada() {
        if f.mandante == clube || f.visitante == clube {
            joga.insert(c);
        }
    }
    // as notas (o caro) so nas competicoes do clube, e para no limite
    for (c, f) in da_temporada().filter(|(c, _)| joga.contains(c)) {
        if f.notas.iter().any(|n| n.player_id == jogador) {
            let n = jogos.entry(c).or_default();
            *n += 1;
            if *n >= r.jogos_troca_competicao {
                return true;
            }
        }
    }
    false
}

/// Story 11.2: o `comprador` pode contratar o atleta hoje? Janela (fora dela
/// só o livre e o pré-contrato), transfer ban, teto de inscritos e o limite de
/// jogos na mesma competição.
pub fn validar_contratacao(
    world: &World,
    comprador: ClubId,
    jogador: PlayerId,
    pre_contrato: bool,
) -> Result<(), CoreError> {
    let invalido = |motivo| Err(CoreError::AcaoInvalida { motivo });
    let r = regras(world);
    let p = world.jogadores.get(jogador)?;
    if p.aposentado {
        return invalido("o atleta se aposentou");
    }
    let vendedor = world.mercado.contratos.get(&jogador).map(|k| k.clube);
    if vendedor == Some(comprador) {
        return invalido("o atleta já é do clube");
    }
    if transfer_ban(world, comprador) {
        return invalido("a diretoria vetou contratações (caixa em crise)");
    }
    if vendedor.is_some() && !pre_contrato && !janela_do_clube(world, comprador, world.data) {
        return invalido("janela fechada: só atletas sem contrato");
    }
    let c = world.clubes.get(comprador)?;
    if c.profissionais.len() >= usize::from(r.teto_inscritos) {
        return invalido("elenco no teto de inscritos");
    }
    if vendedor.is_some() && !pre_contrato && barrado_na_competicao(world, jogador, comprador) {
        return invalido("o atleta já jogou o limite da competição por outro clube");
    }
    Ok(())
}

/// A data em que o atleta muda: o fim do contrato no pré-contrato, hoje para
/// o livre ou com a janela aberta, senão a abertura da próxima.
pub fn data_da_mudanca(world: &World, o: &Oferta) -> Date {
    match (o.tipo, o.vendedor) {
        (TipoOferta::PreContrato, _) => world
            .mercado
            .contratos
            .get(&o.jogador)
            .map_or(world.data, |k| k.fim),
        (_, None) => world.data,
        _ => proxima_janela_do_clube(world, o.comprador, world.data),
    }
}

/// O contrato novo dos `termos`, encerrando em 1º de janeiro.
pub fn contrato_dos_termos(world: &World, clube: ClubId, termos: TermosJogador) -> ContratoJogador {
    // assinado no segundo semestre, o ano corrente não conta
    let anos = i32::from(termos.anos.max(1)) + i32::from(world.data.month() >= 7);
    let fim = Date::new(world.data.year() + anos, 1, 1).unwrap_or(world.data);
    novo_contrato(world, clube, termos.salario, fim)
}

/// Há negociação aberta (ou leilão, story 19.1) por este atleta?
pub fn negociando(m: &Mercado, jogador: PlayerId) -> bool {
    m.ofertas.values().any(|o| o.jogador == jogador)
        || m.leiloes.iter().any(|l| l.jogador == jogador)
}

/// O clube do usuário, para os pedidos.
pub fn clube_usuario(world: &World) -> Result<ClubId, CoreError> {
    clube_do_usuario(world).ok_or(CoreError::AcaoInvalida {
        motivo: "sem clube",
    })
}

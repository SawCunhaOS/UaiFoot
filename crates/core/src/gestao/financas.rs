//! Story 10.7: caixa, receitas, despesas e relatório mensal (FR-26).
//!
//! Todo dinheiro entra ou sai por [`ComandoGestao::Lancar`](super::ComandoGestao),
//! um delta com categoria: o caixa é sempre o inicial mais a soma dos lançamentos.
//!
//! ponytail: valores por divisão fixos em [`RegrasFinancas`]; dados públicos de
//! balanços e cotas de TV entram pelo `RuleSet` do pack real.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use uaifoot_rules::Familiarity;

use super::{ComandoGestao, prioridade_do_clube};
use crate::{
    ClubId, Command, CoreError, EmployerKind, GameEventKind, Money, Player, Stage, System,
    SystemTag, TipoPartida, World, divisao_do_clube, forca_efetiva_posicao,
};

/// De onde vem ou para onde vai cada lançamento.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum Categoria {
    Bilheteria,
    Tv,
    Premiacao,
    Vendas,
    /// Dinheiro de empréstimo bancário (FR-52).
    Emprestimo,
    Folha,
    /// O bicho por vitória; o craque do jogo recebe em dobro.
    Bicho,
    Manutencao,
    Juros,
    /// Parcelas e quitação de empréstimos.
    Amortizacao,
    /// Jogador comprado na venda forçada de outro clube.
    Compras,
}

impl Categoria {
    pub fn receita(self) -> bool {
        matches!(
            self,
            Self::Bilheteria | Self::Tv | Self::Premiacao | Self::Vendas | Self::Emprestimo
        )
    }
}

/// O fechamento de um mês.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct RelatorioMensal {
    pub ano: i32,
    pub mes: u8,
    pub linhas: BTreeMap<Categoria, Money>,
    pub caixa_final: Money,
}

impl RelatorioMensal {
    pub fn saldo(&self) -> Money {
        self.linhas
            .values()
            .fold(Money::ZERO, |a, &v| a.saturating_add(v))
    }

    pub fn receitas(&self) -> Money {
        self.linhas
            .iter()
            .filter(|(c, _)| c.receita())
            .fold(Money::ZERO, |a, (_, &v)| a.saturating_add(v))
    }
}

/// Meses guardados no histórico de cada clube.
pub const MESES_HISTORICO: usize = 24;

/// As contas de um clube.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct FinancasClube {
    pub caixa: Money,
    pub caixa_inicial: Money,
    /// Soma de todos os lançamentos desde a criação: `caixa = caixa_inicial + total`.
    pub total_lancado: Money,
    /// Os lançamentos do mês corrente, por categoria.
    pub mes: BTreeMap<Categoria, Money>,
    /// Os últimos [`MESES_HISTORICO`] meses fechados, o mais antigo primeiro.
    pub historico: Vec<RelatorioMensal>,
    /// FR-52: a dívida bancária, se houver.
    #[serde(default)]
    pub emprestimo: Option<Emprestimo>,
    /// Story 10.8: meses seguidos fechados no vermelho.
    #[serde(default)]
    pub meses_vermelho: u8,
}

/// FR-52: o saldo devedor (já com os juros) e a parcela mensal.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Emprestimo {
    pub saldo: Money,
    pub parcela: Money,
}

impl FinancasClube {
    pub fn novo(caixa: Money) -> Self {
        Self {
            caixa,
            caixa_inicial: caixa,
            ..Self::default()
        }
    }

    /// Soma `valor` ao caixa e à categoria; estouro é erro e nada muda.
    pub fn lancar(&mut self, categoria: Categoria, valor: Money) -> Result<(), CoreError> {
        let caixa = self
            .caixa
            .checked_add(valor)
            .ok_or(CoreError::InvalidRange)?;
        let total = self
            .total_lancado
            .checked_add(valor)
            .ok_or(CoreError::InvalidRange)?;
        let linha = self.mes.get(&categoria).copied().unwrap_or_default();
        let linha = linha.checked_add(valor).ok_or(CoreError::InvalidRange)?;
        self.caixa = caixa;
        self.total_lancado = total;
        self.mes.insert(categoria, linha);
        Ok(())
    }

    /// Fecha o mês `ano`/`mes` no histórico e zera o corrente; um mês sem
    /// lançamento (o anterior ao início do jogo) não entra.
    pub fn fechar_mes(&mut self, ano: i32, mes: u8) {
        if self.mes.is_empty() {
            return;
        }
        self.meses_vermelho = if self.caixa.0 < 0 {
            self.meses_vermelho.saturating_add(1)
        } else {
            0
        };
        self.historico.push(RelatorioMensal {
            ano,
            mes,
            linhas: std::mem::take(&mut self.mes),
            caixa_final: self.caixa,
        });
        let excesso = self.historico.len().saturating_sub(MESES_HISTORICO);
        self.historico.drain(..excesso);
    }

    /// FR-52: o dinheiro entra e a dívida nasce com os juros, em parcelas.
    pub fn contratar(&mut self, r: &RegrasFinancas, valor: Money) -> Result<(), CoreError> {
        if self.emprestimo.is_some() || valor.0 <= 0 {
            return Err(CoreError::AcaoInvalida {
                motivo: "empréstimo inválido",
            });
        }
        let saldo = valor
            .0
            .saturating_mul(10_000 + i64::from(r.juros_emprestimo_bps))
            / 10_000;
        let n = i64::from(r.parcelas.max(1));
        self.lancar(Categoria::Emprestimo, valor)?;
        self.emprestimo = Some(Emprestimo {
            saldo: Money(saldo),
            parcela: Money((saldo + n - 1) / n),
        });
        Ok(())
    }

    /// FR-52: paga até o saldo; zerado, a dívida acaba.
    pub fn amortizar(&mut self, valor: Money) -> Result<(), CoreError> {
        let e = self.emprestimo.ok_or(CoreError::AcaoInvalida {
            motivo: "sem empréstimo",
        })?;
        let v = valor.0.clamp(0, e.saldo.0);
        self.lancar(Categoria::Amortizacao, Money(-v))?;
        let saldo = Money(e.saldo.0 - v);
        self.emprestimo = (saldo.0 > 0).then_some(Emprestimo { saldo, ..e });
        Ok(())
    }

    /// Receitas dos últimos 12 meses fechados.
    pub fn receita_anual(&self) -> Money {
        self.historico
            .iter()
            .rev()
            .take(12)
            .fold(Money::ZERO, |a, r| a.saturating_add(r.receitas()))
    }
}

/// Valores por divisão (`1` = Série A ... `5` = só estadual), em centavos.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegrasFinancas {
    /// Cota mensal de TV.
    pub tv_mensal: [i64; 5],
    /// Preço médio do ingresso.
    pub ingresso: [i64; 5],
    /// Ocupação base do estádio, em pontos-base.
    pub ocupacao_bps: [u16; 5],
    /// Premiação por vitória em jogo oficial.
    pub premio_vitoria: [i64; 5],
    /// Bicho por atleta que atuou numa vitória (o craque recebe em dobro).
    pub bicho: [i64; 5],
    /// Manutenção mensal por lugar do estádio.
    pub manutencao_por_lugar: i64,
    /// Juros mensais sobre o caixa negativo, em pontos-base.
    pub juros_negativo_bps: u16,
    /// Salário mensal por faixa de força (`0..=100`, de 5 em 5 a partir de 40).
    pub salario_por_forca: [i64; 12],
    /// Fração do salário de profissional paga a um júnior, em pontos-base.
    pub salario_junior_bps: u16,
    /// Meses de TV no caixa inicial.
    pub meses_caixa_inicial: u8,
    /// FR-52: juros totais do empréstimo, em pontos-base do valor.
    pub juros_emprestimo_bps: u16,
    /// FR-52: parcelas mensais do empréstimo.
    pub parcelas: u8,
    /// FR-52: teto do empréstimo sobre a maior entre a receita anual e 12
    /// meses de TV, em pontos-base.
    pub teto_emprestimo_bps: u16,
    /// Story 10.8: meses seguidos no vermelho até a venda forçada.
    pub meses_venda_forcada: u8,
    /// Story 10.8: moral de cada atleta no mês de salário atrasado.
    pub moral_atraso: i64,
    /// Story 10.8: a venda forçada não deixa o elenco menor que isto.
    pub elenco_minimo: u8,
    /// Story 10.8: quem tem tantos profissionais não compra na venda forçada.
    pub elenco_maximo: u8,
    /// Story 10.8: atletas vendidos por mês de crise, no máximo.
    pub vendas_por_mes: u8,
    /// Story 10.9: confiança da diretoria no dia 1 com o caixa no vermelho,
    /// em crise (venda forçada) e com o mês fechado no azul.
    pub confianca_vermelho: i32,
    pub confianca_crise: i32,
    pub confianca_superavit: i32,
    /// Story 10.9: décimos na nota da temporada por superávit no ano, por
    /// fechar no vermelho e por revelar `jovens_base` atletas sub-21.
    pub nota_superavit: i32,
    pub nota_vermelho: i32,
    pub nota_base: i32,
    pub jovens_base: u8,
    /// Story 10.8: o valor de venda, em meses do salário do atleta.
    pub meses_salario_venda: u8,
    /// Story 13.5: prêmio ao campeão de um torneio internacional de clubes
    /// (Libertadores, Sul-Americana, Recopa, Mundial).
    // ponytail: um valor para todos os torneios; vira tabela por competição
    // quando o pack real trouxer as cotas de cada um
    pub premio_titulo_internacional: i64,
    /// Story 14.3: prêmio ao clube do artilheiro de cada competição.
    pub premio_artilharia: i64,
}

impl Default for RegrasFinancas {
    fn default() -> Self {
        const MIL: i64 = 100_000;
        Self {
            tv_mensal: [4_500 * MIL, 1_400 * MIL, 500 * MIL, 230 * MIL, 100 * MIL],
            ingresso: [6_000, 4_000, 2_500, 1_800, 1_500],
            ocupacao_bps: [6_000, 4_500, 3_500, 2_500, 2_000],
            premio_vitoria: [600 * MIL, 200 * MIL, 60 * MIL, 20 * MIL, 10 * MIL],
            bicho: [20 * MIL, 8 * MIL, 3 * MIL, MIL, MIL / 2],
            manutencao_por_lugar: 150,
            juros_negativo_bps: 150,
            salario_por_forca: [
                MIL * 3 / 2,
                MIL * 5 / 2,
                4 * MIL,
                7 * MIL,
                12 * MIL,
                25 * MIL,
                60 * MIL,
                130 * MIL,
                250 * MIL,
                450 * MIL,
                700 * MIL,
                1_000 * MIL,
            ],
            salario_junior_bps: 2_000,
            meses_caixa_inicial: 4,
            juros_emprestimo_bps: 2_400,
            parcelas: 12,
            teto_emprestimo_bps: 5_000,
            meses_venda_forcada: 3,
            moral_atraso: -5,
            elenco_minimo: 16,
            elenco_maximo: 32,
            vendas_por_mes: 3,
            confianca_vermelho: -3,
            confianca_crise: -6,
            confianca_superavit: 1,
            nota_superavit: 5,
            nota_vermelho: -10,
            nota_base: 3,
            jovens_base: 3,
            meses_salario_venda: 24,
            premio_titulo_internacional: 25_000 * MIL,
            premio_artilharia: 300 * MIL,
        }
    }
}

impl RegrasFinancas {
    fn por_divisao<T: Copy>(tabela: &[T; 5], divisao: u8) -> T {
        tabela[usize::from(divisao.clamp(1, 5) - 1)]
    }

    /// Salário mensal de quem tem `forca` (`0..=100`), interpolado na tabela.
    pub fn salario(&self, forca: u8) -> Money {
        let t = &self.salario_por_forca;
        let x = i64::from(forca.saturating_sub(40));
        let i = usize::try_from(x / 5).unwrap_or(0);
        let Some(&a) = t.get(i) else {
            return Money(t[t.len() - 1]);
        };
        let b = t.get(i + 1).copied().unwrap_or(a);
        Money(a + (b - a) * (x % 5) / 5)
    }
}

/// As regras de finanças do mundo.
///
/// ponytail: tabela fixa; vira campo do `RuleSet` (crate rules) quando o pack
/// real trouxer balanços e cotas de TV.
pub fn regras(_world: &World) -> RegrasFinancas {
    RegrasFinancas::default()
}

/// A divisão do clube nas regras de carreira (`1..=5`).
pub fn divisao(world: &World, clube: ClubId) -> u8 {
    let (Ok(c), Ok(r)) = (world.clubes.get(clube), world.regras_carreira()) else {
        return 5;
    };
    divisao_do_clube(world, c, &r.ofertas)
}

/// A força do atleta em `0..=100`: a da melhor posição natural.
pub fn forca(world: &World, p: &Player) -> u8 {
    let bps = p
        .posicoes
        .iter()
        .filter(|(_, f)| **f == Familiarity::Natural)
        .map(|(&pos, _)| forca_efetiva_posicao(p, pos, &world.regras_jogadores))
        .max()
        .unwrap_or(0);
    ((bps + 50) / 100) as u8
}

/// A folha mensal do clube: atletas e o técnico (só o salário do clube; o
/// patrimônio pessoal do técnico é da FR-57).
pub fn folha(world: &World, regras: &RegrasFinancas, clube: ClubId) -> Money {
    let Ok(c) = world.clubes.get(clube) else {
        return Money::ZERO;
    };
    let atleta = |id, junior: bool| {
        world.jogadores.get(id).map_or(Money::ZERO, |p| {
            let s = regras.salario(forca(world, p));
            if junior {
                Money(s.0 * i64::from(regras.salario_junior_bps) / 10_000)
            } else {
                s
            }
        })
    };
    let jogadores = c
        .profissionais
        .iter()
        .map(|&id| atleta(id, false))
        .chain(c.juniores.iter().map(|&id| atleta(id, true)));
    let tecnico = world
        .contratos
        .iter()
        .filter(|(_, k)| k.employer == EmployerKind::Clube(clube) && k.ativo(world.data))
        // o salário do contrato é anual
        .map(|(_, k)| Money(k.salary.0 / 12));
    jogadores
        .chain(tecnico)
        .fold(Money::ZERO, Money::saturating_add)
}

/// O caixa inicial de cada clube (não seleção): meses de TV da divisão.
pub fn caixas_iniciais(world: &World) -> BTreeMap<ClubId, FinancasClube> {
    let r = regras(world);
    world
        .clubes
        .iter()
        .filter(|(_, c)| c.selecao.is_none())
        .map(|(id, _)| {
            let tv = RegrasFinancas::por_divisao(&r.tv_mensal, divisao(world, id));
            let caixa = Money(tv.saturating_mul(i64::from(r.meses_caixa_inicial)));
            (id, FinancasClube::novo(caixa))
        })
        .collect()
}

/// O público e a renda de um jogo em casa do `clube`.
pub fn bilheteria(world: &World, regras: &RegrasFinancas, clube: ClubId) -> (u32, Money) {
    let Ok(c) = world.clubes.get(clube) else {
        return (0, Money::ZERO);
    };
    let d = divisao(world, clube);
    let capacidade = world.estadios.get(c.estadio).map_or(0, |e| e.capacidade);
    let ocupacao = (i64::from(RegrasFinancas::por_divisao(&regras.ocupacao_bps, d))
        * (10_000 + i64::from(c.fator_publico_bps))
        / 10_000)
        .clamp(500, 10_000);
    let publico = (i64::from(capacidade) * ocupacao / 10_000) as u32;
    let preco = RegrasFinancas::por_divisao(&regras.ingresso, d);
    (publico, Money(i64::from(publico).saturating_mul(preco)))
}

/// A receita anual de referência: a dos 12 meses fechados ou, se maior, 12
/// meses da TV da divisão (o clube sem histórico).
pub fn receita_base(world: &World, clube: ClubId) -> Money {
    let r = regras(world);
    let Some(f) = world.gestao.financas.get(&clube) else {
        return Money::ZERO;
    };
    let tv = RegrasFinancas::por_divisao(&r.tv_mensal, divisao(world, clube));
    Money(f.receita_anual().0.max(tv.saturating_mul(12)))
}

/// Story 10.9: o que o caixa faz com a confiança da diretoria no dia 1.
pub fn delta_confianca(world: &World, clube: ClubId) -> i32 {
    let r = regras(world);
    let Some(f) = world.gestao.financas.get(&clube) else {
        return 0;
    };
    if f.caixa.0 < 0 {
        return if f.meses_vermelho >= r.meses_venda_forcada {
            r.confianca_crise
        } else {
            r.confianca_vermelho
        };
    }
    let fechado = f
        .historico
        .last()
        .map_or(Money::ZERO, RelatorioMensal::saldo);
    if fechado.0 > 0 {
        r.confianca_superavit
    } else {
        0
    }
}

/// Story 10.9: finanças e base na nota da temporada; devolve o ajuste em
/// décimos e os comentários.
pub fn ajuste_da_nota(world: &World, clube: ClubId) -> (i32, Vec<crate::BoardCommentCode>) {
    use crate::BoardCommentCode as B;
    let r = regras(world);
    let mut ajuste = 0;
    let mut comentarios = Vec::new();
    if let Some(f) = world.gestao.financas.get(&clube) {
        let ano = f
            .historico
            .iter()
            .rev()
            .take(12)
            .fold(Money::ZERO, |a, m| a.saturating_add(m.saldo()));
        if f.caixa.0 < 0 {
            ajuste += r.nota_vermelho;
            comentarios.push(B::FinancasEmCrise);
        } else if ano.0 > 0 {
            ajuste += r.nota_superavit;
            comentarios.push(B::FinancasSaudaveis);
        }
    }
    let jovens = world.clubes.get(clube).map_or(0, |c| {
        c.profissionais
            .iter()
            .filter_map(|&id| world.jogadores.get(id).ok())
            .filter(|p| p.idade_em(world.data) <= 21)
            .count()
    });
    if jovens >= usize::from(r.jovens_base) {
        ajuste += r.nota_base;
        comentarios.push(B::BaseRevelada);
    }
    (ajuste, comentarios)
}

/// FR-52: o teto de empréstimo do clube.
pub fn teto_emprestimo(world: &World, clube: ClubId) -> Money {
    let bps = i64::from(regras(world).teto_emprestimo_bps);
    Money(receita_base(world, clube).0.saturating_mul(bps) / 10_000)
}

/// FR-52: confere o pedido do usuário (`None` = quitar).
pub fn validar_emprestimo(
    world: &World,
    clube: ClubId,
    valor: Option<Money>,
) -> Result<(), CoreError> {
    let invalido = |motivo| Err(CoreError::AcaoInvalida { motivo });
    if super::clube_do_usuario(world) != Some(clube) {
        return invalido("empréstimo só para o clube do técnico");
    }
    let Some(f) = world.gestao.financas.get(&clube) else {
        return invalido("clube sem finanças");
    };
    match (valor, f.emprestimo) {
        (Some(_), Some(_)) => invalido("já há um empréstimo em aberto"),
        (Some(v), None) if v.0 <= 0 || v > teto_emprestimo(world, clube) => {
            invalido("valor acima do teto do banco")
        }
        (None, None) => invalido("sem empréstimo a quitar"),
        (None, Some(e)) if f.caixa < e.saldo => invalido("caixa insuficiente para quitar"),
        _ => Ok(()),
    }
}

pub(crate) fn de(world: &mut World, clube: ClubId) -> Result<&mut FinancasClube, CoreError> {
    world
        .gestao
        .financas
        .get_mut(&clube)
        .ok_or(CoreError::AcaoInvalida {
            motivo: "clube sem finanças",
        })
}

/// Story 10.8: o atleta muda de clube e o dinheiro, de caixa.
pub(crate) fn vender(
    world: &mut World,
    vendedor: ClubId,
    comprador: ClubId,
    jogador: crate::PlayerId,
    valor: Money,
) -> Result<(), CoreError> {
    let v = world.clubes.get_mut(vendedor)?;
    let Some(i) = v.profissionais.iter().position(|&p| p == jogador) else {
        return Ok(());
    };
    v.profissionais.remove(i);
    v.numeracao.remove(&jogador);
    // a escalação gravada não pode citar quem saiu: volta a automática
    v.escalacao = None;
    world.clubes.get_mut(comprador)?.profissionais.push(jogador);
    de(world, vendedor)?.lancar(Categoria::Vendas, valor)?;
    de(world, comprador)?.lancar(Categoria::Compras, Money(-valor.0))?;
    Ok(())
}

fn lancar(clube: ClubId, categoria: Categoria, valor: Money) -> Option<Command> {
    (valor != Money::ZERO).then_some(Command::Gestao(ComandoGestao::Lancar {
        clube,
        categoria,
        valor,
    }))
}

/// O dinheiro do clube, na etapa Club: no dia 1 fecha o mês anterior e lança
/// TV, folha, manutenção e juros; todo dia, bilheteria do mandante e, de quem
/// venceu, premiação (só jogo oficial) e bicho (o do craque do jogo em dobro).
pub struct Financas;

impl System for Financas {
    fn stage(&self) -> Stage {
        Stage::Club
    }

    fn tag(&self) -> SystemTag {
        SystemTag::Financas
    }

    fn run(&self, world: &World) -> Vec<Command> {
        let r = regras(world);
        let mut out = Vec::new();
        if world.data.day() == 1 {
            mes(world, &r, &mut out);
        }
        jogos(world, &r, &mut out);
        premios_da_virada(world, &r, &mut out);
        pedidos(world, &mut out);
        out
    }
}

/// No dia seguinte à virada: o prêmio de cada título internacional (13.5) e o
/// do artilheiro de cada competição (14.3) da temporada que acabou.
fn premios_da_virada(world: &World, r: &RegrasFinancas, out: &mut Vec<Command>) {
    let ontem = world.data.add_days(-1);
    let virou = matches!((world.calendario.virada, ontem), (Some(v), Ok(d))
        if (v.mes, v.dia) == (d.month(), d.day()));
    let ano = world.season.saturating_sub(1);
    let Some(h) = world.historico.recent_seasons.get(&ano).filter(|_| virou) else {
        return;
    };
    let com_caixa = |k: &ClubId| world.gestao.financas.contains_key(k);
    for (&comp, c) in &h.summary.competitions {
        let Some(campeao) = c.campeao.filter(com_caixa) else {
            continue;
        };
        if world
            .competicoes
            .get(comp)
            .is_ok_and(|d| crate::competitions::season_rollover::internacional(world, &d.def))
        {
            let v = Money(r.premio_titulo_internacional);
            out.extend(lancar(campeao, Categoria::Premiacao, v));
        }
    }
    for p in world.premiacoes.do_ano(ano) {
        if let (crate::TipoPremio::Artilheiro(_), crate::Premiado::Clube(k)) = (p.tipo, p.vencedor)
            && com_caixa(&k)
        {
            out.extend(lancar(k, Categoria::Premiacao, Money(r.premio_artilharia)));
        }
    }
}

fn mes(world: &World, r: &RegrasFinancas, out: &mut Vec<Command>) {
    let Ok(anterior) = world.data.add_days(-1) else {
        return;
    };
    let usuario = super::clube_do_usuario(world);
    for (&clube, fin) in &world.gestao.financas {
        let Ok(c) = world.clubes.get(clube) else {
            continue;
        };
        // o fechamento vem antes dos lançamentos do mês novo (mesma entidade,
        // emitido antes)
        out.push(Command::Gestao(ComandoGestao::FecharMes {
            clube,
            ano: anterior.year(),
            mes: anterior.month(),
        }));
        if usuario == Some(clube) {
            let saldo = fin
                .mes
                .values()
                .fold(Money::ZERO, |a, &v| a.saturating_add(v));
            out.push(Command::Emit {
                priority: prioridade_do_clube(world, clube),
                kind: GameEventKind::RelatorioFinanceiro {
                    clube,
                    saldo,
                    caixa: fin.caixa,
                },
            });
        }
        let d = divisao(world, clube);
        let capacidade = world.estadios.get(c.estadio).map_or(0, |e| e.capacidade);
        let juros = if fin.caixa.0 < 0 {
            fin.caixa.0.saturating_mul(i64::from(r.juros_negativo_bps)) / 10_000
        } else {
            0
        };
        let lancamentos = [
            (
                Categoria::Tv,
                Money(RegrasFinancas::por_divisao(&r.tv_mensal, d)),
            ),
            (Categoria::Folha, Money(-folha(world, r, clube).0)),
            (
                Categoria::Manutencao,
                Money(-i64::from(capacidade).saturating_mul(r.manutencao_por_lugar)),
            ),
            (Categoria::Juros, Money(juros)),
        ];
        out.extend(
            lancamentos
                .into_iter()
                .filter_map(|(cat, v)| lancar(clube, cat, v)),
        );
        if let Some(e) = fin.emprestimo {
            out.push(Command::Gestao(ComandoGestao::Amortizar {
                clube,
                valor: e.parcela.min(e.saldo),
            }));
        }
        crise(world, r, clube, fin, usuario == Some(clube), out);
    }
}

/// FR-52: os pedidos de empréstimo do usuário feitos hoje.
fn pedidos(world: &World, out: &mut Vec<Command>) {
    for &(d, clube, valor) in &world.gestao.pedidos_emprestimo {
        if d != world.data || validar_emprestimo(world, clube, valor).is_err() {
            continue;
        }
        let saldo = world.gestao.financas.get(&clube).and_then(|f| f.emprestimo);
        out.push(Command::Gestao(match (valor, saldo) {
            (Some(valor), _) => ComandoGestao::ContratarEmprestimo { clube, valor },
            (None, Some(e)) => ComandoGestao::Amortizar {
                clube,
                valor: e.saldo,
            },
            (None, None) => continue,
        }));
    }
}

/// Story 10.8: salário atrasado, empréstimo da IA e venda forçada.
fn crise(
    world: &World,
    r: &RegrasFinancas,
    clube: ClubId,
    fin: &FinancasClube,
    usuario: bool,
    out: &mut Vec<Command>,
) {
    if fin.caixa.0 >= 0 {
        return;
    }
    let Ok(c) = world.clubes.get(clube) else {
        return;
    };
    let prioridade = prioridade_do_clube(world, clube);
    if usuario {
        out.push(Command::Emit {
            priority: prioridade,
            kind: GameEventKind::SalariosAtrasados { clube },
        });
        out.extend(c.profissionais.iter().map(|&id| Command::DeltaMoral {
            jogador: crate::Ref::Id(id),
            delta: r.moral_atraso,
        }));
    } else if fin.emprestimo.is_none() {
        // a IA segue a regra do usuário (o teto do banco) e pede só o rombo
        let valor = teto_emprestimo(world, clube).min(Money(fin.caixa.0.saturating_neg()));
        if valor.0 > 0 {
            out.push(Command::Gestao(ComandoGestao::ContratarEmprestimo {
                clube,
                valor,
            }));
        }
    }
    // o mês que fecha agora conta
    if fin.meses_vermelho.saturating_add(1) < r.meses_venda_forcada
        || c.profissionais.len() <= usize::from(r.elenco_minimo)
    {
        return;
    }
    let mut elenco: Vec<(Money, crate::PlayerId)> = c
        .profissionais
        .iter()
        .filter_map(|&id| world.jogadores.get(id).ok().map(|p| (id, p)))
        .map(|(id, p)| {
            let mensal = r.salario(forca(world, p)).0;
            (
                Money(mensal.saturating_mul(i64::from(r.meses_salario_venda))),
                id,
            )
        })
        .collect();
    // os mais caros primeiro; empate pelo menor ID
    elenco.sort_by_key(|&(v, id)| (std::cmp::Reverse(v), id));
    let vagas = c.profissionais.len() - usize::from(r.elenco_minimo);
    let usuario_id = super::clube_do_usuario(world);
    // o comprador: o clube da IA mais rico, com vaga, que pode pagar o dobro;
    // um por venda, para não lotar o mesmo elenco no mês
    let mut usados: Vec<ClubId> = Vec::new();
    for (valor, jogador) in elenco
        .into_iter()
        .take(vagas.min(usize::from(r.vendas_por_mes)))
    {
        let comprador = world
            .gestao
            .financas
            .iter()
            .filter(|&(&id, f)| {
                id != clube
                    && Some(id) != usuario_id
                    && !usados.contains(&id)
                    && f.caixa.0 >= valor.0.saturating_mul(2)
                    && world
                        .clubes
                        .get(id)
                        .is_ok_and(|c| c.profissionais.len() < usize::from(r.elenco_maximo))
            })
            .max_by_key(|&(&id, f)| (f.caixa, std::cmp::Reverse(id)))
            .map(|(&id, _)| id);
        let Some(comprador) = comprador else {
            continue;
        };
        usados.push(comprador);
        out.push(Command::Gestao(ComandoGestao::VendaForcada {
            vendedor: clube,
            comprador,
            jogador,
            valor,
        }));
        out.push(Command::Emit {
            priority: prioridade,
            kind: GameEventKind::VendaForcada {
                clube,
                jogador,
                comprador,
                valor,
            },
        });
    }
}

fn jogos(world: &World, r: &RegrasFinancas, out: &mut Vec<Command>) {
    for (_, f) in world.partidas.iter() {
        let Some(res) = f.resultado.filter(|_| f.data == world.data) else {
            continue;
        };
        if world.gestao.financas.contains_key(&f.mandante) {
            let renda = bilheteria(world, r, f.mandante).1;
            out.extend(lancar(f.mandante, Categoria::Bilheteria, renda));
        }
        let vencedor = match res.gols_mandante.cmp(&res.gols_visitante) {
            std::cmp::Ordering::Greater => f.mandante,
            std::cmp::Ordering::Less => f.visitante,
            std::cmp::Ordering::Equal => continue,
        };
        let (true, Ok(c)) = (
            world.gestao.financas.contains_key(&vencedor),
            world.clubes.get(vencedor),
        ) else {
            continue;
        };
        let d = divisao(world, vencedor);
        if f.tipo != TipoPartida::Amistoso {
            let premio = RegrasFinancas::por_divisao(&r.premio_vitoria, d);
            out.extend(lancar(vencedor, Categoria::Premiacao, Money(premio)));
        }
        let bicho = RegrasFinancas::por_divisao(&r.bicho, d);
        let cotas: i64 = f
            .notas
            .iter()
            .filter(|n| c.profissionais.contains(&n.player_id) || c.juniores.contains(&n.player_id))
            .map(|n| 1 + i64::from(n.is_man_of_the_match))
            .sum();
        out.extend(lancar(
            vencedor,
            Categoria::Bicho,
            Money(-bicho.saturating_mul(cotas)),
        ));
    }
}

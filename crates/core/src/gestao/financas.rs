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
        self.historico.push(RelatorioMensal {
            ano,
            mes,
            linhas: std::mem::take(&mut self.mes),
            caixa_final: self.caixa,
        });
        let excesso = self.historico.len().saturating_sub(MESES_HISTORICO);
        self.historico.drain(..excesso);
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
        out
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

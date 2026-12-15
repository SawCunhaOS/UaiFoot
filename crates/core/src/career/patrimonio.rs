//! Patrimonio pessoal do tecnico do usuario (FR-57): salario e bonus entram,
//! despesas do proprio tecnico saem. Em centavos, nunca negativo, e separado
//! do caixa do clube. Puro; so `apply` grava.

use serde::{Deserialize, Serialize};

use crate::{ClubId, CoachId, Command, CoreError, EmployerKind, Money, NationId, World};

/// De onde vem (ou para onde vai) um lancamento.
///
/// O `postcard` grava o indice da variante: so acrescente no fim.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum OrigemLancamento {
    /// A parcela mensal do salario de clube.
    SalarioClube(ClubId),
    /// A parcela mensal do salario de selecao.
    SalarioSelecao(NationId),
    /// Bonus da meta cumprida na temporada `temporada`.
    BonusMeta { clube: ClubId, temporada: u16 },
    /// Multa rescisoria paga ao pedir demissao.
    MultaRescisoria(ClubId),
}

/// Uma linha do extrato. `valor` positivo e credito.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Lancamento {
    pub data: crate::Date,
    /// A temporada em curso no lancamento: a chave do extrato por temporada.
    pub temporada: u16,
    pub origem: OrigemLancamento,
    pub valor: Money,
}

/// Saldo e extrato do tecnico do usuario. So `apply` os muda.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Patrimonio {
    pub saldo: Money,
    /// Em ordem de lancamento.
    pub extrato: Vec<Lancamento>,
}

impl Patrimonio {
    /// Os lancamentos da `temporada`, em ordem.
    pub fn extrato_da_temporada(&self, temporada: u16) -> impl Iterator<Item = &Lancamento> {
        self.extrato
            .iter()
            .filter(move |l| l.temporada == temporada)
    }
}

/// Recusa a despesa que o saldo nao cobre, com o valor que falta.
pub fn exigir_saldo(world: &World, despesa: Money) -> Result<(), CoreError> {
    let falta = despesa.0.saturating_sub(world.patrimonio.saldo.0);
    if falta > 0 {
        Err(CoreError::SaldoInsuficiente {
            falta: Money(falta),
        })
    } else {
        Ok(())
    }
}

/// A parcela do `mes` (`1..=12`) de um salario anual: as doze somam o ano
/// exato, sem centavo perdido.
pub fn parcela_mensal(anual: Money, mes: u8) -> Money {
    let m = i64::from(mes.clamp(1, 12));
    let ate = |k: i64| anual.0.saturating_mul(k) / 12;
    Money(ate(m) - ate(m - 1))
}

/// O que entra no patrimonio hoje: no dia 1, a parcela de cada contrato
/// vigente; e o bonus do ultimo relatorio com meta cumprida, uma vez.
pub fn comandos_patrimonio(world: &World) -> Vec<Command> {
    let Some(coach) = world.tecnico_do_usuario() else {
        return Vec::new();
    };
    let mut comandos = Vec::new();
    if world.data.day() == 1 {
        for (_, c) in world.contratos.iter() {
            if c.coach_id != coach || !c.ativo(world.data) {
                continue;
            }
            let origem = match c.employer {
                EmployerKind::Clube(clube) => OrigemLancamento::SalarioClube(clube),
                EmployerKind::Selecao(nacao) => OrigemLancamento::SalarioSelecao(nacao),
            };
            let valor = parcela_mensal(c.salary, world.data.month());
            if valor.0 > 0 {
                comandos.push(Command::LancarPatrimonio { origem, valor });
            }
        }
    }
    comandos.extend(bonus_meta(world, coach));
    comandos
}

fn bonus_meta(world: &World, coach: CoachId) -> Option<Command> {
    let r = world.relatorios_temporada.get(&coach)?;
    let origem = OrigemLancamento::BonusMeta {
        clube: r.club_id,
        temporada: r.season_year,
    };
    if !r.goal_achieved || world.patrimonio.extrato.iter().any(|l| l.origem == origem) {
        return None;
    }
    // o contrato mais recente com o clube avaliado, mesmo que ja encerrado
    let valor = world
        .contratos
        .iter()
        .filter(|(_, c)| c.coach_id == coach && c.employer == EmployerKind::Clube(r.club_id))
        .max_by_key(|(id, c)| (c.start_date, *id))
        .map(|(_, c)| c.goal_bonus)?;
    (valor.0 > 0).then_some(Command::LancarPatrimonio { origem, valor })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doze_parcelas_somam_o_ano() {
        let anual = Money(1_000_001);
        let soma: i64 = (1..=12).map(|m| parcela_mensal(anual, m).0).sum();
        assert_eq!(soma, anual.0);
        assert_eq!(parcela_mensal(Money(1_200), 5), Money(100));
    }
}

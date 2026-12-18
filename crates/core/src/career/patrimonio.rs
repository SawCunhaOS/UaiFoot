//! Patrimonio pessoal do tecnico do usuario (FR-57): salario e bonus entram,
//! despesas do proprio tecnico saem. Em centavos, nunca negativo, e separado
//! do caixa do clube. Puro; so `apply` grava.

use serde::{Deserialize, Serialize};

use crate::{
    ClubId, CoachId, Command, CoreError, Date, EmployerKind, InboxItem, InboxItemId, InboxKind,
    InboxOption, InboxStatus, Licenca, Money, NationId, NewEntity, TmpRef, UserCommand, World,
};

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
    /// Curso que leva a licenca indicada (Story 14.2).
    CursoLicenca(Licenca),
    /// Taxa anual da licenca devida na `temporada`.
    TaxaLicenca { licenca: Licenca, temporada: u16 },
    /// Itens 10 e 12 da 4.3: um curso que nao e de licenca.
    Curso(super::cursos::CursoTecnico),
    /// Item 12 da 4.3: a contratacao do auxiliar.
    Auxiliar(super::cursos::PerfilAuxiliar),
}

/// Curso de licenca em andamento.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CursoLicenca {
    pub destino: Licenca,
    pub conclusao: Date,
}

/// Taxa anual que o saldo nao cobriu: a licenca fica suspensa ate o
/// pagamento.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TaxaPendente {
    pub licenca: Licenca,
    pub temporada: u16,
    pub valor: Money,
}

/// Uma linha do extrato. `valor` positivo e credito.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Lancamento {
    pub data: Date,
    /// A temporada em curso no lancamento: a chave do extrato por temporada.
    pub temporada: u16,
    pub origem: OrigemLancamento,
    pub valor: Money,
}

/// Saldo e extrato do tecnico do usuario, e o resto do que e so dele. So
/// `apply` os muda.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Patrimonio {
    pub saldo: Money,
    /// Em ordem de lancamento.
    pub extrato: Vec<Lancamento>,
    pub curso: Option<CursoLicenca>,
    /// Taxa em atraso; enquanto houver, a licenca vale um nivel abaixo.
    pub taxa_pendente: Option<TaxaPendente>,
    /// Auditoria 16/12 (K3 a K5): pontos livres, confianca recente e metas.
    #[serde(default)]
    pub carreira: super::painel::CarreiraUsuario,
    /// Itens 10 e 12 da 4.3: os cursos fora o de licenca.
    #[serde(default)]
    pub cursos: super::cursos::CursosTecnico,
    /// Item 12 da 4.3: o auxiliar escolhido; `None` = o do clube, sem efeito.
    #[serde(default)]
    pub auxiliar: Option<super::cursos::Auxiliar>,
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

/// O que o patrimonio movimenta hoje: no dia 1, a parcela de cada contrato
/// vigente e a taxa anual da licenca; o bonus do ultimo relatorio com meta
/// cumprida, uma vez; a taxa em atraso assim que o saldo a cobre; e o fim do
/// curso.
pub fn comandos_patrimonio(world: &World) -> Result<Vec<Command>, CoreError> {
    let Some(coach) = world.tecnico_do_usuario() else {
        return Ok(Vec::new());
    };
    let mut comandos = Vec::new();
    let mut empregado = false;
    for (_, c) in world.contratos.iter() {
        if c.coach_id != coach || !c.ativo(world.data) {
            continue;
        }
        empregado = true;
        let origem = match c.employer {
            EmployerKind::Clube(clube) => OrigemLancamento::SalarioClube(clube),
            EmployerKind::Selecao(nacao) => OrigemLancamento::SalarioSelecao(nacao),
        };
        let valor = parcela_mensal(c.salary, world.data.month());
        if world.data.day() == 1 && valor.0 > 0 {
            comandos.push(Command::LancarPatrimonio { origem, valor });
        }
    }
    comandos.extend(bonus_meta(world, coach));
    // o saldo depois dos creditos de hoje paga as taxas
    let saldo = comandos
        .iter()
        .fold(world.patrimonio.saldo, |s, c| match c {
            Command::LancarPatrimonio { valor, .. } => s.saturating_add(*valor),
            _ => s,
        });
    let p = &world.patrimonio;
    let r = &world.regras_carreira()?.licenca;
    let taxa_paga = |temporada: u16| {
        p.extrato.iter().any(|l| {
            matches!(l.origem, OrigemLancamento::TaxaLicenca { temporada: t, .. } if t == temporada)
        })
    };
    if let Some(t) = p.taxa_pendente {
        if saldo >= t.valor {
            comandos.push(Command::LancarPatrimonio {
                origem: OrigemLancamento::TaxaLicenca {
                    licenca: t.licenca,
                    temporada: t.temporada,
                },
                valor: Money(-t.valor.0),
            });
        }
    } else if let Some(licenca) = ficha_licenca(world, coach)
        && empregado
        && world.data.day() == 1
        && !taxa_paga(world.season)
    {
        let valor = Money(r.taxa_anual.do_nivel(licenca.nivel()));
        let origem = OrigemLancamento::TaxaLicenca {
            licenca,
            temporada: world.season,
        };
        if saldo >= valor {
            comandos.push(Command::LancarPatrimonio {
                origem,
                valor: Money(-valor.0),
            });
        } else {
            comandos.push(Command::SuspenderLicenca(TaxaPendente {
                licenca,
                temporada: world.season,
                valor,
            }));
            comandos.push(Command::Create {
                tmp: TmpRef(0),
                entity: NewEntity::Inbox(InboxItem {
                    id: InboxItemId(0),
                    tipo: InboxKind::TaxaLicenca,
                    criado_em: world.data,
                    prazo: world.data.add_days(i32::from(r.aviso_prazo_dias))?,
                    urgente: false,
                    estado: InboxStatus::Pendente,
                    opcoes: vec![InboxOption {
                        id: super::confidence::OPCAO_CIENTE,
                        padrao: true,
                    }],
                    proposta: None,
                }),
            });
        }
    }
    if p.curso.is_some_and(|c| c.conclusao <= world.data) {
        comandos.push(Command::ConcluirCurso);
    }
    comandos.extend(super::cursos::comandos_conclusao(world));
    Ok(comandos)
}

/// Dia de aula do curso em andamento: a cada `curso_ausencia_dias`, contados
/// para tras a partir da conclusao (`0` = o curso nao exige ausencia).
pub fn dia_de_curso(world: &World, dia: Date) -> bool {
    let (Some(c), Ok(r)) = (world.patrimonio.curso, world.regras_carreira()) else {
        return false;
    };
    let a_cada = i64::from(r.licenca.curso_ausencia_dias);
    let faltam = i64::from(c.conclusao.days()) - i64::from(dia.days());
    a_cada > 0 && faltam > 0 && faltam % a_cada == 0
}

fn ficha_licenca(world: &World, coach: CoachId) -> Option<Licenca> {
    world
        .tecnicos
        .get(coach)
        .ok()?
        .ficha
        .as_ref()
        .map(|f| f.licenca)
}

/// A licenca que as propostas consideram: a da ficha, um nivel abaixo
/// enquanto a taxa estiver em atraso. So o tecnico do usuario tem ficha.
pub fn licenca_efetiva(world: &World, coach: CoachId) -> Option<Licenca> {
    let l = ficha_licenca(world, coach)?;
    let suspensa =
        Some(coach) == world.tecnico_do_usuario() && world.patrimonio.taxa_pendente.is_some();
    Some(if suspensa { l.anterior() } else { l })
}

/// A licenca alcanca a minima que a divisao exige?
pub fn licenca_basta(world: &World, coach: CoachId, divisao: u8) -> bool {
    let Ok(r) = world.regras_carreira() else {
        return true;
    };
    r.licenca
        .minima_por_divisao
        .get(&divisao)
        .is_none_or(|&min| licenca_efetiva(world, coach).is_some_and(|l| l.nivel() >= min))
}

/// O proximo curso do tecnico do usuario e o seu custo; recusa
/// ([`RecusaCurso`](super::cursos::RecusaCurso), item 9 da 4.3) sem ficha, ja
/// em Pro, com curso em andamento e sem saldo para o custo mais as `outras`
/// despesas ja na fila.
pub fn curso_disponivel(world: &World, outras: Money) -> Result<(Licenca, Money), CoreError> {
    use super::cursos::RecusaCurso;
    let coach = world.tecnico_do_usuario().ok_or(RecusaCurso::SemTecnico)?;
    if world.patrimonio.curso.is_some() {
        return Err(RecusaCurso::EmAndamento.into());
    }
    let destino = ficha_licenca(world, coach)
        .ok_or(RecusaCurso::SemTecnico)?
        .proxima()
        .ok_or(RecusaCurso::JaFeito)?;
    let custo = Money(
        world
            .regras_carreira()?
            .licenca
            .curso_custo
            .do_nivel(destino.nivel()),
    );
    let falta = custo
        .saturating_add(outras)
        .0
        .saturating_sub(world.patrimonio.saldo.0);
    if falta > 0 {
        return Err(RecusaCurso::SemDinheiro {
            falta: Money(falta),
        }
        .into());
    }
    Ok((destino, custo))
}

/// O que as despesas do usuario ja na fila vao tirar do patrimonio.
pub fn despesas_na_fila(world: &World, fila: &[UserCommand]) -> Money {
    let coach = world.tecnico_do_usuario();
    fila.iter().fold(Money::ZERO, |acc, c| {
        let valor = match c {
            UserCommand::PedirDemissao { confirmado: true } => coach
                .and_then(|k| super::offers::contrato_clube(world, k))
                .and_then(|(_, c, _)| {
                    let r = &world.regras_carreira().ok()?.ofertas;
                    Some(super::offers::multa_de_demissao(&c, world.data, r))
                })
                .unwrap_or(Money::ZERO),
            UserCommand::Curso(_) | UserCommand::EscolherAuxiliar(_) => {
                super::cursos::despesa_do_pedido(world, c).unwrap_or(Money::ZERO)
            }
            UserCommand::InscreverCurso => {
                // o custo cheio, mesmo que o saldo nao cubra
                coach
                    .and_then(|k| ficha_licenca(world, k))
                    .and_then(Licenca::proxima)
                    .and_then(|d| {
                        let r = world.regras_carreira().ok()?;
                        Some(Money(r.licenca.curso_custo.do_nivel(d.nivel())))
                    })
                    .unwrap_or(Money::ZERO)
            }
            _ => Money::ZERO,
        };
        acc.saturating_add(valor)
    })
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
    fn dia_de_curso_delega_o_jogo_do_clube_ao_auxiliar() -> Result<(), CoreError> {
        use crate::{DelegationReason, MatchId, delegacoes_do_dia, partida_ao_vivo};
        let mut w = crate::career::experiencia::tests::mundo()?;
        w.partidas.get_mut(MatchId(0))?.resultado = None;
        let hoje = w.data;
        assert_eq!(partida_ao_vivo(&w, hoje), Some(MatchId(0)));
        w.patrimonio.curso = Some(CursoLicenca {
            destino: Licenca::A,
            conclusao: hoje.add_days(30)?,
        });
        assert!(dia_de_curso(&w, hoje) && !dia_de_curso(&w, hoje.add_days(1)?));
        let d = delegacoes_do_dia(&w, hoje, &[]);
        assert_eq!(d.len(), 1);
        assert_eq!(
            (d[0].clube, d[0].motivo),
            (ClubId(0), DelegationReason::CursoDeLicenca)
        );
        assert_eq!(partida_ao_vivo(&w, hoje), None);
        Ok(())
    }

    #[test]
    fn doze_parcelas_somam_o_ano() {
        let anual = Money(1_000_001);
        let soma: i64 = (1..=12).map(|m| parcela_mensal(anual, m).0).sum();
        assert_eq!(soma, anual.0);
        assert_eq!(parcela_mensal(Money(1_200), 5), Money(100));
    }
}

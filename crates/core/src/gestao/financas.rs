//! Story 10.7: caixa, receitas, despesas e relatório mensal (FR-26).
//!
//! Todo dinheiro entra ou sai por [`ComandoGestao::Lancar`](super::ComandoGestao),
//! um delta com categoria: o caixa é sempre o inicial mais a soma dos lançamentos.
//!
//! Os valores por divisão vêm de [`RegrasFinancas`], no `RuleSet` do pack.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use uaifoot_rules::Familiarity;
pub use uaifoot_rules::RegrasFinancas;

use super::{ComandoGestao, prioridade_do_clube};
use crate::{
    ClubId, Command, CoreError, EmployerKind, GameEventKind, Money, Player, Stage, System,
    SystemTag, TipoPartida, World, divisao_do_clube, forca_efetiva_posicao, par_map_sorted,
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
    /// Épico 11: luvas pagas na assinatura.
    Luvas,
    /// FR-61: multas cobradas de atletas.
    Multas,
    /// Story 12.2: obras de estádio, CT e base.
    Obras,
    /// Story 12.3: aluguel do estádio para shows.
    Aluguel,
    /// Story 12.4: fixo e bônus das cotas, menos a multa de rescisão.
    Patrocinio,
}

impl Categoria {
    pub fn receita(self) -> bool {
        matches!(
            self,
            Self::Bilheteria
                | Self::Tv
                | Self::Premiacao
                | Self::Vendas
                | Self::Emprestimo
                | Self::Multas
                | Self::Aluguel
                | Self::Patrocinio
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
    /// Story 10.8: o orçamento que a diretoria fixou na última virada;
    /// `None` antes da primeira (vale a regra do caixa, [`verba`]).
    #[serde(default)]
    pub orcamento: Option<Orcamento>,
    /// FR-27: o que resta da verba garantida no contrato do técnico do
    /// usuário (`transfer_budget`), reposta na assinatura e em cada virada;
    /// compras e luvas a gastam. Vale só com o contrato em vigor
    /// ([`verba_minima`]).
    #[serde(default)]
    pub verba_garantida: Money,
}

/// Story 10.8: verba de reforços e teto da folha da temporada.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Orcamento {
    /// O que resta da verba: compras e luvas a gastam, vendas a repõem.
    pub verba: Money,
    /// O teto da folha mensal até a próxima virada.
    pub teto_folha: Money,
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
        if let Some(o) = &mut self.orcamento
            && matches!(
                categoria,
                Categoria::Compras | Categoria::Luvas | Categoria::Vendas
            )
        {
            o.verba = Money(o.verba.0.saturating_add(valor.0).max(0));
        }
        // FR-27: a garantia só é gasta; a venda repõe o orçamento, não ela
        if matches!(categoria, Categoria::Compras | Categoria::Luvas) && valor.0 < 0 {
            self.verba_garantida = Money(self.verba_garantida.0.saturating_add(valor.0).max(0));
        }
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

/// As regras de finanças do mundo: as do [`RuleSet`](uaifoot_rules::RuleSet)
/// de menor `id` (o pack sem a seção usa [`RegrasFinancas::default`]).
pub fn regras(world: &World) -> std::borrow::Cow<'_, RegrasFinancas> {
    // Emprestado do mundo (chamado em laços por clube e por atleta); o padrão
    // só é montado quando o mundo não traz regras.
    world
        .regras
        .values()
        .next()
        .map_or_else(Default::default, |r| {
            std::borrow::Cow::Borrowed(&r.financas)
        })
}

/// A divisão do clube nas regras de carreira (`1..=5`); a do clube
/// estrangeiro gerado sai do elenco ([`divisao_estrangeira`]).
pub fn divisao(world: &World, clube: ClubId) -> u8 {
    let (Ok(c), Ok(r)) = (world.clubes.get(clube), world.regras_carreira()) else {
        return 5;
    };
    if world.clubes_estrangeiros.contains(&clube) {
        return divisao_estrangeira(world, &regras(world), c);
    }
    divisao_do_clube(world, c, &r.ofertas)
}

/// Item 24 (16/12/2026): o clube estrangeiro gerado (story 13.1) não disputa
/// liga e caía na divisão padrão (4): TV da Série D com elenco de
/// continental. Em 20 temporadas eram 8 dos 10 clubes no vermelho, com folha
/// de R$ 0,4 a 1,5 mi por mês contra R$ 0,4 mi de receita. Vale a pior
/// divisão cuja TV, em dobro, cobre a folha de referência do elenco (o
/// salário da tabela pela força de cada profissional): a TV é cerca de
/// metade da receita recorrente da divisão no relatório de 20 temporadas.
fn divisao_estrangeira(world: &World, r: &RegrasFinancas, c: &crate::Club) -> u8 {
    let folha: i64 = c
        .profissionais
        .iter()
        .filter_map(|&id| world.jogadores.get(id).ok())
        .map(|p| r.salario(forca(world, p)))
        .sum();
    (1..=5u8)
        .rev()
        .find(|&d| RegrasFinancas::por_divisao(&r.tv_mensal, d).saturating_mul(2) >= folha)
        .unwrap_or(1)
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
        // Épico 11: o salário do contrato; sem ele, o de referência
        if let Some(k) = world.mercado.contratos.get(&id) {
            return k.salario;
        }
        world.jogadores.get(id).map_or(Money::ZERO, |p| {
            let s = Money(regras.salario(forca(world, p)));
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
    // por clube e em paralelo, na ordem de `ClubId`: a divisão de cada um
    // custa uma consulta às competições (~0,2 s em série no pack full)
    let clubes: Vec<ClubId> = world
        .clubes
        .iter()
        .filter(|(_, c)| c.selecao.is_none())
        .map(|(id, _)| id)
        .collect();
    let caixas = par_map_sorted(&clubes, |&id| {
        let tv = RegrasFinancas::por_divisao(&r.tv_mensal, divisao(world, id));
        let caixa = Money(tv.saturating_mul(i64::from(r.meses_caixa_inicial)));
        (id, FinancasClube::novo(caixa))
    });
    caixas.into_iter().collect()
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

/// A folha que a IA aceita: a fixada na virada ou, antes dela, a fração
/// `folha_teto_receita_bps` da receita mensal. Comprar ou renovar acima dela
/// quebrava os clubes pequenos.
pub fn teto_folha(world: &World, clube: ClubId) -> Money {
    match world.gestao.financas.get(&clube).and_then(|f| f.orcamento) {
        Some(o) => o.teto_folha,
        None => teto_folha_pela_receita(world, clube),
    }
}

fn teto_folha_pela_receita(world: &World, clube: ClubId) -> Money {
    let bps = i64::from(regras(world).folha_teto_receita_bps);
    Money(receita_base(world, clube).0 / 12 * bps / 10_000)
}

/// Story 10.8: a verba de reforços de hoje: o caixa acima de três folhas,
/// limitado ao que resta do orçamento da virada. FR-27: nunca abaixo do que
/// resta da verba garantida no contrato do técnico do usuário
/// ([`FinancasClube::verba_garantida`]), mesmo com o caixa curto.
pub fn verba(world: &World, clube: ClubId) -> Money {
    let Some(f) = world.gestao.financas.get(&clube) else {
        return Money::ZERO;
    };
    let folha = folha(world, &regras(world), clube);
    let pelo_caixa = Money((f.caixa.0 - 3 * folha.0).max(0));
    let base = f.orcamento.map_or(pelo_caixa, |o| o.verba.min(pelo_caixa));
    // a garantia some com o contrato (demissão, fim do vínculo)
    if f.verba_garantida.0 == 0 {
        return base;
    }
    base.max(f.verba_garantida.min(verba_minima(world, clube)))
}

/// FR-27: a verba de transferências que o contrato em vigor do técnico do
/// usuário com `clube` garante na temporada; zero para os outros clubes.
/// Os contratos da IA saem da tabela da divisão, sem negociação, e não
/// valem como piso: o orçamento deles segue só o caixa (calibrado no
/// `financas_vinte_temporadas`).
pub fn verba_minima(world: &World, clube: ClubId) -> Money {
    let Some(coach) = world.tecnico_do_usuario() else {
        return Money::ZERO;
    };
    world
        .contratos
        .iter()
        .filter(|(_, k)| {
            k.coach_id == coach && k.employer == EmployerKind::Clube(clube) && k.ativo(world.data)
        })
        .map(|(_, k)| k.transfer_budget)
        .max()
        .unwrap_or(Money::ZERO)
}

/// Story 10.8: o que a diretoria fixa na virada, pelo caixa e pela receita:
/// a verba é o caixa acima de três folhas, e o teto da folha, a fração
/// `folha_teto_receita_bps` da receita mensal. A verba garantida no
/// contrato do técnico (FR-27) é reposta à parte, no mesmo comando.
pub fn orcamento_da_virada(world: &World, clube: ClubId) -> Option<Orcamento> {
    let f = world.gestao.financas.get(&clube)?;
    let folha = folha(world, &regras(world), clube);
    Some(Orcamento {
        verba: Money((f.caixa.0 - 3 * folha.0).max(0)),
        teto_folha: teto_folha_pela_receita(world, clube),
    })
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

/// Achados de 17/12/2026 (4.3, itens 2 e 3): o bônus
/// `premio_mata_mata` (pela divisão de cada um) aos `clubes` que entram no
/// mata-mata `fase` vindos da fase de pontos, e a notificação da diretoria
/// agradecendo ao clube do usuário. Os clubes sem caixa (seleções) ficam de
/// fora.
pub(crate) fn premios_mata_mata(
    world: &World,
    fase: crate::FaseId,
    clubes: &[ClubId],
) -> Vec<Command> {
    let r = regras(world);
    let usuario = super::clube_do_usuario(world);
    let mut out = Vec::new();
    for &clube in clubes {
        if !world.gestao.financas.contains_key(&clube) {
            continue;
        }
        let premio = Money(RegrasFinancas::por_divisao(
            &r.premio_mata_mata,
            divisao(world, clube),
        ));
        out.extend(lancar(clube, Categoria::Premiacao, premio));
        if usuario == Some(clube) {
            out.push(Command::Emit {
                priority: crate::EventPriority::Feed,
                kind: GameEventKind::ClassificadoMataMata {
                    clube,
                    fase,
                    premio,
                },
            });
        }
    }
    out
}

/// O dinheiro do clube, na etapa Club: no dia 1 fecha o mês anterior e lança
/// TV, folha, manutenção e juros; todo dia, bilheteria do mandante e, de quem
/// venceu, premiação (só jogo oficial) e bicho (o do craque do jogo em dobro).
/// A `seed` é a do save: clima, shows e patrocínio sorteiam com ela.
pub struct Financas {
    pub seed: u64,
}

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
        jogos(world, self.seed, &r, &mut out);
        if dia_seguinte_a_virada(world) {
            premios_da_virada(world, &r, &mut out);
            orcamentos(world, &mut out);
            convite(world, self.seed, &mut out);
        }
        pedidos(world, &mut out);
        super::estadio::diario(world, self.seed, &mut out);
        super::patrocinio::diario(world, self.seed, &mut out);
        super::torneio::diario(world, &mut out);
        out
    }
}

/// No dia seguinte à virada: o prêmio de cada título com valor nas regras
/// ([`premio_do_titulo`]; 13.5) e o do artilheiro de cada competição (14.3)
/// da temporada que acabou.
fn premios_da_virada(world: &World, r: &RegrasFinancas, out: &mut Vec<Command>) {
    let ano = world.season.saturating_sub(1);
    let Some(h) = world.historico.recent_seasons.get(&ano) else {
        return;
    };
    let com_caixa = |k: &ClubId| world.gestao.financas.contains_key(k);
    for (&comp, c) in &h.summary.competitions {
        let (Some(campeao), Ok(d)) = (c.campeao.filter(com_caixa), world.competicoes.get(comp))
        else {
            continue;
        };
        if let Some(v) = premio_do_titulo(world, r, &d.def) {
            out.extend(lancar(campeao, Categoria::Premiacao, Money(v)));
        }
    }
    // item 24: a premiação por colocação das ligas
    for (&comp, c) in &h.summary.competitions {
        let Ok(d) = world.competicoes.get(comp) else {
            continue;
        };
        let Some(div) = torneio(world, &d.def).divisao_da_liga() else {
            continue;
        };
        let media = RegrasFinancas::por_divisao(&r.premio_posicao_liga, div);
        for (clube, v) in premio_por_posicao(media, &c.classificacao) {
            if com_caixa(&clube) {
                out.extend(lancar(clube, Categoria::Premiacao, Money(v)));
            }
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

/// Item 24: o prêmio de cada clube da `classificacao` (o melhor primeiro)
/// pela média `media`: `2 * media * (n - p) / (n - 1)` ao `p`º de `n`.
pub fn premio_por_posicao(media: i64, classificacao: &[ClubId]) -> Vec<(ClubId, i64)> {
    let n = classificacao.len() as i64;
    if n < 2 {
        return Vec::new();
    }
    classificacao
        .iter()
        .enumerate()
        .map(|(i, &k)| (k, media.saturating_mul(2 * (n - 1 - i as i64)) / (n - 1)))
        .filter(|&(_, v)| v > 0)
        .collect()
}

/// O tipo de uma competição de clubes, para a premiação (item 24) e as metas
/// de patrocínio (item 16).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum Torneio {
    /// Campeonato estadual (a definição tem `estado`).
    Estadual,
    /// Liga nacional com divisão (`1` = elite).
    Liga(u8),
    /// Copa nacional ou regional: sem divisão nem estado.
    Copa,
    /// Torneio internacional de clubes.
    Continental,
}

impl Torneio {
    /// As quatro famílias, na ordem das metas de patrocínio.
    pub fn indice(self) -> usize {
        match self {
            Self::Estadual => 0,
            Self::Liga(_) => 1,
            Self::Copa => 2,
            Self::Continental => 3,
        }
    }

    /// A divisão de quem paga por colocação: a liga e o estadual.
    fn divisao_da_liga(self) -> Option<u8> {
        match self {
            Self::Liga(d) => Some(d),
            Self::Estadual => Some(5),
            Self::Copa | Self::Continental => None,
        }
    }
}

/// O [`Torneio`] da definição.
pub fn torneio(world: &World, def: &uaifoot_rules::CompetitionDef) -> Torneio {
    if crate::competitions::season_rollover::internacional(world, def) {
        return Torneio::Continental;
    }
    if def.estado.is_some() {
        return Torneio::Estadual;
    }
    world
        .regras_carreira()
        .ok()
        .and_then(|r| crate::career::offers::divisao_da_competicao(def, &r.ofertas))
        .map_or(Torneio::Copa, Torneio::Liga)
}

/// Hoje é o dia seguinte à virada do calendário?
pub(crate) fn dia_seguinte_a_virada(world: &World) -> bool {
    let ontem = world.data.add_days(-1);
    matches!((world.calendario.virada, ontem), (Some(v), Ok(d))
        if (v.mes, v.dia) == (d.month(), d.day()))
}

/// FR-60: o convite para o torneio de pré-temporada, quando sai, e o aviso
/// no feed.
fn convite(world: &World, seed: u64, out: &mut Vec<Command>) {
    let Some(c) = super::torneio::convite(world, seed) else {
        return;
    };
    out.push(Command::Emit {
        priority: crate::EventPriority::Feed,
        kind: GameEventKind::ConviteTorneio {
            clube: c.convidado,
            sede: c.sede,
        },
    });
    out.push(Command::Gestao(ComandoGestao::Convite {
        clube: c.convidado,
        convite: Some(Box::new(c)),
    }));
}

/// Story 10.8: a diretoria de cada clube fixa o orçamento da temporada.
/// Perf item K: cada clube só lê o mundo; em paralelo, na ordem de id.
fn orcamentos(world: &World, out: &mut Vec<Command>) {
    let clubes: Vec<ClubId> = world.gestao.financas.keys().copied().collect();
    let orcamentos = par_map_sorted(&clubes, |&clube| {
        orcamento_da_virada(world, clube)
            .map(|orcamento| Command::Gestao(ComandoGestao::DefinirOrcamento { clube, orcamento }))
    });
    out.extend(orcamentos.into_iter().flatten());
}

/// O prêmio ao campeão de `def`: o da tabela `premio_titulo` pelo `id`
/// lógico ou pelo próprio `id`; fora dela, o de título internacional.
pub fn premio_do_titulo(
    world: &World,
    r: &RegrasFinancas,
    def: &uaifoot_rules::CompetitionDef,
) -> Option<i64> {
    r.premio_titulo
        .get(def.serie_id())
        .or_else(|| r.premio_titulo.get(&def.id))
        .copied()
        .or_else(|| {
            crate::competitions::season_rollover::internacional(world, def)
                .then_some(r.premio_titulo_internacional)
        })
}

fn mes(world: &World, r: &RegrasFinancas, out: &mut Vec<Command>) {
    let Ok(anterior) = world.data.add_days(-1) else {
        return;
    };
    let usuario = super::clube_do_usuario(world);
    // o que cada comprador já gastou nas vendas forçadas do mês: um clube rico
    // não pode ser escolhido por todos os clubes em crise de uma vez
    // perf item K: os lançamentos de cada clube só leem o mundo e saem em
    // paralelo; a crise fica serial, porque o gasto de cada comprador no mês
    // passa de um clube ao seguinte
    let clubes: Vec<(ClubId, &FinancasClube)> = world
        .gestao
        .financas
        .iter()
        .filter(|(k, _)| world.clubes.get(**k).is_ok())
        .map(|(&k, f)| (k, f))
        .collect();
    let lancamentos_por_clube = par_map_sorted(&clubes, |&(clube, fin)| {
        let mut out = Vec::new();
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
        let capacidade = super::estadio::estadio(world, clube).capacidade();
        // story 12.3: a manutenção escolhida pesa no custo
        let nivel = super::estadio::config(world, clube).manutencao.indice();
        let pct = i64::from(super::estadio::regras(world).manutencao_pct[nivel]);
        // a dívida rende juros só até o teto em meses de TV da divisão
        let teto = RegrasFinancas::por_divisao(&r.tv_mensal, d)
            .saturating_mul(i64::from(r.juros_teto_meses_tv));
        let juros = if fin.caixa.0 < 0 {
            fin.caixa
                .0
                .max(teto.saturating_neg())
                .saturating_mul(i64::from(r.juros_negativo_bps))
                / 10_000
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
                Money(-i64::from(capacidade).saturating_mul(r.manutencao_por_lugar) * pct / 100),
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
        out
    });
    let mut gasto: std::collections::BTreeMap<ClubId, i64> = Default::default();
    for (&(clube, fin), lancamentos) in clubes.iter().zip(lancamentos_por_clube) {
        out.extend(lancamentos);
        crise(
            world,
            r,
            clube,
            fin,
            usuario == Some(clube),
            &mut gasto,
            out,
        );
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
    gasto: &mut std::collections::BTreeMap<ClubId, i64>,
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
        // a parcela (com os juros, em `parcelas` meses) cabe na fração da TV
        let tv = RegrasFinancas::por_divisao(&r.tv_mensal, divisao(world, clube));
        let parcela = tv.saturating_mul(i64::from(r.emprestimo_ia_parcela_tv_bps)) / 10_000;
        let pela_parcela = parcela
            .saturating_mul(i64::from(r.parcelas))
            .saturating_mul(10_000)
            / (10_000 + i64::from(r.juros_emprestimo_bps));
        let valor = teto_emprestimo(world, clube)
            .min(Money(fin.caixa.0.saturating_neg()))
            .min(Money(pela_parcela));
        if valor.0 > 0 {
            out.push(Command::Gestao(ComandoGestao::ContratarEmprestimo {
                clube,
                valor,
            }));
        }
    }
    // o mês que fecha agora conta
    if fin.meses_vermelho.saturating_add(1) < r.meses_venda_forcada
        || c.profissionais.len() <= usize::from(r.elenco_minimo_crise)
    {
        return;
    }
    let mut elenco: Vec<(Money, crate::PlayerId)> = c
        .profissionais
        .iter()
        .filter_map(|&id| world.jogadores.get(id).ok().map(|p| (id, p)))
        .map(|(id, p)| {
            let mensal = r.salario(forca(world, p));
            (
                Money(mensal.saturating_mul(i64::from(r.meses_salario_venda))),
                id,
            )
        })
        .collect();
    // os mais caros primeiro; empate pelo menor ID
    elenco.sort_by_key(|&(v, id)| (std::cmp::Reverse(v), id));
    let vagas = c.profissionais.len() - usize::from(r.elenco_minimo_crise);
    let usuario_id = super::clube_do_usuario(world);
    // o comprador: o clube da IA mais rico, com vaga, que pode pagar o dobro
    // do que ainda não gastou no mês; um por venda, para não lotar o mesmo
    // elenco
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
                    && f.caixa.0 - gasto.get(&id).copied().unwrap_or(0) >= valor.0.saturating_mul(2)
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
        *gasto.entry(comprador).or_default() += valor.0;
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

fn jogos(world: &World, seed: u64, r: &RegrasFinancas, out: &mut Vec<Command>) {
    let estadio = &super::estadio::regras(world);
    let fases = super::estadio::fases_antes(world, estadio, world.data);
    for (id, f) in world.partidas.iter() {
        let Some(res) = f.resultado.filter(|_| f.data == world.data) else {
            continue;
        };
        if world.gestao.financas.contains_key(&f.mandante) {
            let fase = fases.get(&f.mandante).copied();
            let fase = fase.unwrap_or(super::estadio::FASE_NEUTRA_BPS);
            let publico = super::estadio::publico_com_fase(world, seed, f, fase);
            out.extend(lancar(f.mandante, Categoria::Bilheteria, publico.renda));
            if publico.total() > 0 {
                out.push(Command::Gestao(ComandoGestao::RegistrarPublico {
                    partida: id,
                    publico: publico.total(),
                }));
            }
        }
        // item 24: a cota de cada clube pelo jogo de copa ou internacional
        let tipo = f
            .fase
            .and_then(|fase| world.competicoes.get(fase.competicao).ok())
            .map(|c| torneio(world, &c.def));
        for k in [f.mandante, f.visitante] {
            if !world.gestao.financas.contains_key(&k) {
                continue;
            }
            let cota = match tipo {
                Some(Torneio::Copa) => {
                    RegrasFinancas::por_divisao(&r.cota_jogo_copa, divisao(world, k))
                }
                Some(Torneio::Continental) => {
                    RegrasFinancas::por_divisao(&r.cota_jogo_continental, divisao(world, k))
                }
                _ => continue,
            };
            out.extend(lancar(k, Categoria::Premiacao, Money(cota)));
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Item 24: o campeão leva o dobro da média e o último nada.
    #[test]
    fn the_position_prize_goes_from_twice_the_mean_to_zero() {
        let tabela: Vec<ClubId> = (0..5).map(ClubId).collect();
        let premios = premio_por_posicao(100, &tabela);
        assert_eq!(
            premios,
            vec![
                (ClubId(0), 200),
                (ClubId(1), 150),
                (ClubId(2), 100),
                (ClubId(3), 50)
            ]
        );
        assert!(premio_por_posicao(100, &tabela[..1]).is_empty());
    }

    /// O dia do jogo grava na partida o mesmo público que pagou a
    /// bilheteria do mandante.
    #[test]
    fn match_day_records_the_attendance_of_the_ticket_office() -> Result<(), CoreError> {
        use crate::{MatchId, MatchResult, System};
        let mut w = super::super::estadio::tests::mundo()?;
        w.gestao
            .financas
            .insert(ClubId(0), FinancasClube::novo(Money::ZERO));
        w.partidas.get_mut(MatchId(0))?.resultado = Some(MatchResult {
            gols_mandante: 1,
            gols_visitante: 0,
            acrescimos: [0; 2],
            penaltis: None,
            vencedor_desempate: None,
        });
        let esperado = {
            let f = w.partidas.get(MatchId(0))?;
            let fase =
                super::super::estadio::fases_antes(&w, &super::super::estadio::regras(&w), w.data)
                    .get(&ClubId(0))
                    .copied()
                    .unwrap_or(super::super::estadio::FASE_NEUTRA_BPS);
            super::super::estadio::publico_com_fase(&w, 0, f, fase).total()
        };
        assert!(esperado > 0);
        for c in (Financas { seed: 0 }).run(&w) {
            crate::apply(&mut w, c)?;
        }
        assert_eq!(w.partidas.get(MatchId(0))?.publico, esperado);
        Ok(())
    }

    /// 4.3, itens 2 e 3: o bônus vai a todo classificado com caixa, e só o
    /// clube do usuário recebe a notificação da diretoria.
    #[test]
    fn knockout_bonus_thanks_only_the_user_club() -> Result<(), CoreError> {
        let (mut w, _) = crate::career::confidence::tests::mundo()?;
        for c in [ClubId(0), ClubId(1)] {
            w.gestao
                .financas
                .insert(c, FinancasClube::novo(Money::ZERO));
        }
        let fase = crate::FaseId {
            competicao: crate::CompetitionId(0),
            fase: 1,
        };
        // o clube 2 não tem caixa: fica de fora
        let out = premios_mata_mata(&w, fase, &[ClubId(0), ClubId(1), ClubId(2)]);
        let lancados: Vec<ClubId> = out
            .iter()
            .filter_map(|c| match c {
                Command::Gestao(ComandoGestao::Lancar { clube, .. }) => Some(*clube),
                _ => None,
            })
            .collect();
        assert_eq!(lancados, [ClubId(0), ClubId(1)]);
        let avisos: Vec<ClubId> = out
            .iter()
            .filter_map(|c| match c {
                Command::Emit {
                    kind: GameEventKind::ClassificadoMataMata { clube, premio, .. },
                    ..
                } => {
                    assert!(premio.0 > 0);
                    Some(*clube)
                }
                _ => None,
            })
            .collect();
        assert_eq!(avisos, [ClubId(0)]);
        Ok(())
    }

    /// FR-27: a virada repõe a verba garantida no contrato do técnico do
    /// usuário, que vale mesmo com o caixa zerado e se gasta nas compras; o
    /// clube da IA segue só o caixa, e a garantia some com o contrato.
    #[test]
    fn the_coach_contract_budget_is_the_floor_of_the_user_club() -> Result<(), CoreError> {
        let (mut w, contrato) = crate::career::confidence::tests::mundo()?;
        for c in [ClubId(0), ClubId(1)] {
            w.gestao
                .financas
                .insert(c, FinancasClube::novo(Money::ZERO));
        }
        w.contratos.get_mut(contrato)?.transfer_budget = Money(5_000_000);
        assert_eq!(verba_minima(&w, ClubId(0)), Money(5_000_000));
        assert_eq!(verba_minima(&w, ClubId(1)), Money::ZERO);
        // a virada fixa o orçamento pelo caixa (zero) e repõe a garantia
        for c in [ClubId(0), ClubId(1)] {
            let orcamento = orcamento_da_virada(&w, c).ok_or(CoreError::InvalidRange)?;
            assert_eq!(orcamento.verba, Money::ZERO);
            crate::apply(
                &mut w,
                Command::Gestao(ComandoGestao::DefinirOrcamento {
                    clube: c,
                    orcamento,
                }),
            )?;
        }
        assert_eq!(verba(&w, ClubId(0)), Money(5_000_000));
        assert_eq!(verba(&w, ClubId(1)), Money::ZERO);
        // a compra gasta a garantia; a venda não a repõe
        let f = w
            .gestao
            .financas
            .get_mut(&ClubId(0))
            .ok_or(CoreError::InvalidRange)?;
        f.lancar(Categoria::Compras, Money(-3_000_000))?;
        f.lancar(Categoria::Vendas, Money(1_000_000))?;
        assert_eq!(f.verba_garantida, Money(2_000_000));
        // o orçamento da virada (zero mais a venda) fica abaixo do caixa
        assert_eq!(verba(&w, ClubId(0)), Money(2_000_000));
        // sem o contrato em vigor, a garantia não vale
        w.contratos.get_mut(contrato)?.end_date = w.data;
        assert_eq!(verba(&w, ClubId(0)), Money::ZERO);
        Ok(())
    }
}

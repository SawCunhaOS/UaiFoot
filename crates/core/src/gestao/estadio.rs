//! Épico 12: o estádio do clube. Setores, preços e público (12.1), obras
//! (12.2) e gramado, clima, altitude, exigências e aluguel (12.3).
//!
//! O estado de cada clube fica em [`EstadioClube`] (etapa `Club`) e as
//! escolhas do usuário em [`ConfigEstadio`] (etapa `ComandosDoUsuario`). Clube
//! sem registro usa o derivado da capacidade do pack.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
pub use uaifoot_rules::TipoObra;
use uaifoot_rules::{RegrasEstadio, RegrasFinancas};

use super::financas;
use crate::rng::{Sampling, SeedTree};
use crate::{
    ClubId, Command, CompetitionId, CoreError, Date, Fixture, GameEventKind, MatchResult, Money,
    SystemTag, TipoPartida, World,
};

/// Sorteios do estádio sob `SystemTag::Financas`, com id = `ClubId`.
const PROPOSITO_CLIMA: u32 = 1;
const PROPOSITO_SHOW: u32 = 2;

/// Story 12.3: o cuidado com o gramado.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum Manutencao {
    Baixa,
    #[default]
    Normal,
    Alta,
}

impl Manutencao {
    pub fn indice(self) -> usize {
        self as usize
    }
}

/// Story 12.3: o tempo no dia do jogo.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum Clima {
    #[default]
    Normal,
    Chuva,
    ChuvaForte,
    CalorIntenso,
}

/// Story 12.3: as condições de uma partida e o que elas somam no lance.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Ambiente {
    pub clima: Clima,
    pub gramado: u8,
    pub altitude_m: u16,
    /// Sem as exigências da competição: estádio emprestado, sem fator casa.
    pub emprestado: bool,
    /// Chance de falta a mais em cada lance (chuva forte).
    pub falta_extra_bps: u16,
    /// Risco de lesão a mais (gramado ruim), sobre o da sequência.
    pub lesao_extra_bps: u32,
}

impl Ambiente {
    /// Sem efeito: partida sem `Fixture` no mundo.
    pub const NEUTRO: Self = Self {
        clima: Clima::Normal,
        gramado: 100,
        altitude_m: 0,
        emprestado: false,
        falta_extra_bps: 0,
        lesao_extra_bps: 0,
    };
}

/// Os setores do estádio, na ordem das tabelas de [`RegrasEstadio`].
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum SetorEstadio {
    Arquibancada,
    Cadeiras,
    Camarotes,
    Visitante,
}

impl SetorEstadio {
    pub const ALL: [Self; 4] = [
        Self::Arquibancada,
        Self::Cadeiras,
        Self::Camarotes,
        Self::Visitante,
    ];
}

/// O estádio de um clube: lugares por setor (a capacidade é a soma).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct EstadioClube {
    pub lugares: [u32; 4],
    /// Story 12.2: obras em andamento.
    #[serde(default)]
    pub obras: Vec<Obra>,
    /// Níveis de CT e de base (`0..=nivel_max`).
    #[serde(default)]
    pub ct: u8,
    #[serde(default)]
    pub base: u8,
    /// Arquibancada coberta: a chuva não espanta o público (story 12.3).
    #[serde(default)]
    pub cobertura: bool,
    /// Story 12.3: qualidade do gramado (`0..=100`) e iluminação.
    #[serde(default)]
    pub gramado: u8,
    #[serde(default)]
    pub iluminacao: bool,
}

/// Uma obra em andamento, pronta em `fim`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Obra {
    pub tipo: TipoObra,
    pub inicio: Date,
    pub fim: Date,
}

impl EstadioClube {
    pub fn capacidade(&self) -> u32 {
        self.lugares.iter().sum()
    }

    /// Os lugares abertos: obra em andamento fecha parte do seu setor.
    pub fn disponiveis(&self, r: &RegrasEstadio) -> [u32; 4] {
        let mut l = self.lugares;
        for o in &self.obras {
            if let Some(s) = setor_da_obra(o.tipo) {
                let bps = u64::from(r.obras[o.tipo.indice()].interdita_bps);
                l[s] -= (u64::from(l[s]) * bps / 10_000) as u32;
            }
        }
        l
    }

    pub fn em_obra(&self, tipo: TipoObra) -> bool {
        self.obras.iter().any(|o| o.tipo == tipo)
    }
}

/// O setor que a obra amplia ou fecha.
pub fn setor_da_obra(tipo: TipoObra) -> Option<usize> {
    match tipo {
        TipoObra::AmpliacaoArquibancada | TipoObra::Cobertura => Some(0),
        TipoObra::AmpliacaoCadeiras => Some(1),
        TipoObra::Camarotes => Some(2),
        _ => None,
    }
}

/// O custo da obra para o estádio `e`: CT e base custam mais a cada nível.
pub fn custo_obra(r: &RegrasEstadio, e: &EstadioClube, tipo: TipoObra) -> Money {
    let d = &r.obras[tipo.indice()];
    let nivel = match tipo {
        TipoObra::Ct => e.ct,
        TipoObra::Base => e.base,
        _ => 0,
    };
    Money(
        d.custo
            .saturating_mul(i64::from(nivel) + 1)
            .saturating_add(d.custo_por_lugar.saturating_mul(i64::from(d.lugares))),
    )
}

/// Story 12.2: a obra pode começar hoje? Clube do técnico, sem a mesma obra
/// em andamento, sem passar do nível máximo e com caixa para pagar.
pub fn validar_obra(world: &World, clube: ClubId, tipo: TipoObra) -> Result<(), CoreError> {
    if super::clube_do_usuario(world) != Some(clube) {
        return Err(CoreError::AcaoInvalida {
            motivo: "obra só no clube do técnico",
        });
    }
    pode_obra(world, clube, tipo)
}

/// A obra cabe hoje no estádio e no caixa do clube?
pub fn pode_obra(world: &World, clube: ClubId, tipo: TipoObra) -> Result<(), CoreError> {
    let invalido = |motivo| Err(CoreError::AcaoInvalida { motivo });
    let (r, e) = (regras(world), estadio(world, clube));
    let feita = match tipo {
        TipoObra::Ct => e.ct >= r.nivel_max,
        TipoObra::Base => e.base >= r.nivel_max,
        TipoObra::Cobertura => e.cobertura,
        TipoObra::Iluminacao => e.iluminacao,
        _ => false,
    };
    if e.em_obra(tipo) || feita {
        return invalido("obra em andamento ou já no máximo");
    }
    let caixa = world
        .gestao
        .financas
        .get(&clube)
        .map_or(Money::ZERO, |f| f.caixa);
    if caixa < custo_obra(&r, &e, tipo) {
        return invalido("caixa insuficiente para a obra");
    }
    Ok(())
}

/// Story 12.2: o custo sai do caixa e a obra entra na lista.
pub(crate) fn iniciar_obra(
    world: &mut World,
    clube: ClubId,
    tipo: TipoObra,
) -> Result<(), CoreError> {
    if pode_obra(world, clube, tipo).is_err() {
        // mudou desde o pedido (o caixa caiu): o pedido some
        return Ok(());
    }
    let r = regras(world).into_owned();
    let mut e = estadio(world, clube);
    let custo = custo_obra(&r, &e, tipo);
    super::financas::de(world, clube)?
        .lancar(super::financas::Categoria::Obras, Money(-custo.0))?;
    let fim = world
        .data
        .add_days(i32::from(r.obras[tipo.indice()].dias))?;
    e.obras.push(Obra {
        tipo,
        inicio: world.data,
        fim,
    });
    world.gestao.estadios.insert(clube, e);
    Ok(())
}

/// Story 12.2: o efeito da obra entra e ela sai da lista.
pub(crate) fn concluir_obra(world: &mut World, clube: ClubId, tipo: TipoObra) {
    let r = regras(world);
    let mut e = estadio(world, clube);
    let Some(i) = e.obras.iter().position(|o| o.tipo == tipo) else {
        return;
    };
    e.obras.remove(i);
    let d = &r.obras[tipo.indice()];
    match tipo {
        TipoObra::Ct => e.ct = (e.ct + 1).min(r.nivel_max),
        TipoObra::Base => e.base = (e.base + 1).min(r.nivel_max),
        TipoObra::Cobertura => e.cobertura = true,
        TipoObra::Iluminacao => e.iluminacao = true,
        TipoObra::Gramado => e.gramado = 100,
        _ => {}
    }
    if let Some(s) = setor_da_obra(tipo) {
        e.lugares[s] = e.lugares[s].saturating_add(d.lugares);
    }
    world.gestao.estadios.insert(clube, e);
}

/// As obras que terminam hoje.
pub fn obras_prontas(world: &World) -> Vec<(ClubId, TipoObra)> {
    world
        .gestao
        .estadios
        .iter()
        .flat_map(|(&c, e)| {
            e.obras
                .iter()
                .filter(|o| o.fim <= world.data)
                .map(move |o| (c, o.tipo))
        })
        .collect()
}

/// As escolhas do usuário para o estádio; ausente = padrão.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ConfigEstadio {
    /// Preço por setor em centavos; `None` = o de referência da divisão.
    pub precos: Option<[i64; 4]>,
    /// Preços próprios de uma competição.
    pub por_competicao: BTreeMap<CompetitionId, [i64; 4]>,
    /// Story 12.3: manutenção do gramado e aluguel para shows liberado.
    pub manutencao: Manutencao,
    pub aluguel: bool,
}

/// O público de um jogo em casa.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Publico {
    /// Presentes por setor, sócios inclusos.
    pub setores: [u32; 4],
    pub socios: u32,
    pub capacidade: u32,
    pub renda: Money,
}

impl Publico {
    pub fn total(&self) -> u32 {
        self.setores.iter().sum()
    }

    /// Lotação em pontos-base da capacidade.
    pub fn lotacao_bps(&self) -> u32 {
        if self.capacidade == 0 {
            return 0;
        }
        (u64::from(self.total()) * 10_000 / u64::from(self.capacidade)) as u32
    }
}

/// As regras do estádio do mundo (as do `RuleSet` de menor `id`).
pub fn regras(world: &World) -> std::borrow::Cow<'_, RegrasEstadio> {
    // Emprestado do mundo (chamado em laços por clube e por atleta); o padrão
    // só é montado quando o mundo não traz regras.
    world
        .regras
        .values()
        .next()
        .map_or_else(Default::default, |r| {
            std::borrow::Cow::Borrowed(&r.clubes.estadio)
        })
}

/// O estádio do clube: o registrado ou o derivado da capacidade do pack.
pub fn estadio(world: &World, clube: ClubId) -> EstadioClube {
    if let Some(e) = world.gestao.estadios.get(&clube) {
        return e.clone();
    }
    let capacidade = world
        .clubes
        .get(clube)
        .ok()
        .and_then(|c| world.estadios.get(c.estadio).ok())
        .map_or(0, |e| e.capacidade);
    let r = regras(world);
    let mut lugares = r
        .setores_bps
        .map(|bps| (u64::from(capacidade) * u64::from(bps) / 10_000) as u32);
    // o arredondamento fica na arquibancada
    lugares[0] += capacidade.saturating_sub(lugares.iter().sum());
    EstadioClube {
        lugares,
        gramado: r.gramado_teto,
        iluminacao: capacidade >= r.iluminacao_capacidade,
        ..EstadioClube::default()
    }
}

/// Story 12.3: o tempo do jogo de `f`, sorteado pela `seed` do save, pelo
/// mês, pela data e pelo mandante: o mesmo jogo tem sempre o mesmo tempo, e
/// saves diferentes do mesmo pack não repetem o tempo.
pub fn clima(world: &World, seed: u64, f: &Fixture) -> Clima {
    let r = regras(world);
    let m = usize::from(f.data.month().clamp(1, 12) - 1);
    let mut rng = SeedTree::stream(
        seed,
        SystemTag::Financas,
        PROPOSITO_CLIMA,
        f.data,
        f.mandante.0,
        None,
    );
    let Ok(x) = rng.below(10_000) else {
        return Clima::Normal;
    };
    let forte = u32::from(r.chuva_forte_bps[m]);
    let chuva = forte + u32::from(r.chuva_bps[m]);
    let calor = chuva + u32::from(r.calor_bps[m]);
    match x {
        x if x < forte => Clima::ChuvaForte,
        x if x < chuva => Clima::Chuva,
        x if x < calor => Clima::CalorIntenso,
        _ => Clima::Normal,
    }
}

/// Story 12.3: o estádio cumpre a capacidade e a iluminação exigidas na
/// divisão do clube?
pub fn cumpre_exigencias(world: &World, clube: ClubId) -> bool {
    let (r, e) = (regras(world), estadio(world, clube));
    let d = financas::divisao(world, clube);
    let lugares: u32 = e.disponiveis(&r).iter().sum();
    lugares >= RegrasFinancas::por_divisao(&r.exigencia_capacidade, d)
        && (e.iluminacao || !RegrasFinancas::por_divisao(&r.exigencia_iluminacao, d))
}

/// Jogo oficial em estádio que não cumpre as exigências: emprestado.
pub fn emprestado(world: &World, f: &Fixture) -> bool {
    f.fase.is_some() && !cumpre_exigencias(world, f.mandante)
}

/// Story 12.3: as condições do jogo de `f`; neutras sem estádio.
pub fn ambiente(world: &World, seed: u64, f: &Fixture) -> Ambiente {
    if estadio(world, f.mandante).capacidade() == 0 {
        return Ambiente::NEUTRO;
    }
    let r = regras(world);
    let emprestado = emprestado(world, f);
    let clima = clima(world, seed, f);
    let (gramado, altitude_m) = if emprestado {
        (r.gramado_teto, 0)
    } else {
        let altitude = world
            .clubes
            .get(f.mandante)
            .ok()
            .and_then(|c| world.estadios.get(c.estadio).ok())
            .map_or(0, |e| e.altitude_m);
        (estadio(world, f.mandante).gramado, altitude)
    };
    let abaixo = u32::from(r.gramado_limiar.saturating_sub(gramado));
    Ambiente {
        clima,
        gramado,
        altitude_m,
        emprestado,
        falta_extra_bps: if clima == Clima::ChuvaForte {
            r.chuva_forte_falta_bps
        } else {
            0
        },
        lesao_extra_bps: abaixo * u32::from(r.gramado_lesao_bps),
    }
}

/// Story 12.3: o rendimento de cada lado (pontos-base) e a variância a mais
/// do dia com o ambiente `a`.
pub fn efeito_em_campo(world: &World, a: &Ambiente) -> ([u32; 2], u16) {
    if *a == Ambiente::NEUTRO {
        return ([10_000; 2], 0);
    }
    let r = regras(world);
    let abaixo = u32::from(r.gramado_limiar.saturating_sub(a.gramado));
    let mut todos = 10_000u32.saturating_sub(abaixo * u32::from(r.gramado_tecnica_bps));
    todos = todos.saturating_sub(match a.clima {
        Clima::Chuva => u32::from(r.chuva_precisao_bps),
        Clima::ChuvaForte => u32::from(r.chuva_forte_precisao_bps),
        _ => 0,
    });
    let mut visitante = todos;
    if a.clima == Clima::CalorIntenso {
        visitante = visitante.saturating_sub(u32::from(r.calor_visitante_bps));
    }
    if a.altitude_m >= r.altitude_limiar_m {
        // o mandante está aclimatado
        visitante = visitante.saturating_sub(u32::from(r.altitude_visitante_bps));
    }
    let variancia = abaixo * u32::from(r.gramado_variancia_bps);
    (
        [todos, visitante],
        variancia.min(u32::from(u16::MAX)) as u16,
    )
}

/// Story 12.3: o desgaste a mais (em % da queda de condição) de quem jogou
/// por `clube` em `f`: calor para os dois, altitude para o visitante.
pub fn desgaste_extra_pct(world: &World, seed: u64, f: &Fixture, clube: ClubId) -> u16 {
    let (r, a) = (regras(world), ambiente(world, seed, f));
    let mut pct = 0;
    if a.clima == Clima::CalorIntenso {
        pct += r.calor_desgaste_pct;
    }
    if a.altitude_m >= r.altitude_limiar_m && clube != f.mandante {
        pct += r.altitude_desgaste_pct;
    }
    pct
}

/// As escolhas gravadas para o estádio do clube.
pub fn config(world: &World, clube: ClubId) -> ConfigEstadio {
    world
        .gestao
        .config_estadio
        .get(&clube)
        .cloned()
        .unwrap_or_default()
}

/// Para as telas: as escolhas já com o pedido na fila (vale no próximo avanço).
pub fn config_pendente(world: &World, clube: ClubId) -> ConfigEstadio {
    world
        .comandos_do_usuario
        .iter()
        .rev()
        .find_map(|c| match c {
            crate::UserCommand::Clube(super::PedidoClube::DefinirEstadio { clube: k, config })
                if *k == clube =>
            {
                Some(config.clone())
            }
            _ => None,
        })
        .or_else(|| world.gestao.config_estadio.get(&clube).cloned())
        .unwrap_or_default()
}

/// O preço de referência de cada setor na divisão.
pub fn referencia(world: &World, clube: ClubId) -> [i64; 4] {
    let (r, rf) = (regras(world), financas::regras(world));
    let ingresso = RegrasFinancas::por_divisao(&rf.ingresso, financas::divisao(world, clube));
    r.preco_setor_pct.map(|pct| ingresso * i64::from(pct) / 100)
}

/// Os preços que valem num jogo da `competicao` (`None` = amistoso).
pub fn precos(world: &World, clube: ClubId, competicao: Option<CompetitionId>) -> [i64; 4] {
    precos_de(world, &config(world, clube), clube, competicao)
}

/// Os preços de `c` num jogo da `competicao`.
pub fn precos_de(
    world: &World,
    c: &ConfigEstadio,
    clube: ClubId,
    competicao: Option<CompetitionId>,
) -> [i64; 4] {
    competicao
        .and_then(|k| c.por_competicao.get(&k).copied())
        .or(c.precos)
        .unwrap_or_else(|| referencia(world, clube))
}

/// Confere preços pedidos: nenhum negativo nem acima do teto da regra.
pub fn validar_config(world: &World, clube: ClubId, c: &ConfigEstadio) -> Result<(), CoreError> {
    if super::clube_do_usuario(world) != Some(clube) {
        return Err(CoreError::AcaoInvalida {
            motivo: "estádio só do clube do técnico",
        });
    }
    let teto = referencia(world, clube).map(|p| p * i64::from(regras(world).preco_max_pct) / 100);
    let fora = c
        .precos
        .iter()
        .chain(c.por_competicao.values())
        .any(|p| p.iter().zip(teto).any(|(&v, t)| v < 0 || v > t));
    if fora {
        return Err(CoreError::AcaoInvalida {
            motivo: "preço fora da faixa",
        });
    }
    Ok(())
}

/// Demanda em pontos-base por um preço `p` perto da referência `r`.
fn fator_preco(r: &RegrasEstadio, preco: i64, referencia: i64) -> i64 {
    if referencia <= 0 {
        return 10_000;
    }
    (10_000 + i64::from(r.elasticidade_bps) * (referencia - preco) / referencia).clamp(500, 20_000)
}

/// Fase do time antes de `f`: pontos dos últimos jogos com resultado, contra a
/// média de 1,4 por jogo, em pontos-base de demanda.
pub fn fase_bps(world: &World, r: &RegrasEstadio, clube: ClubId, f: &Fixture) -> i64 {
    let jogos: Vec<_> = world
        .partidas
        .iter()
        .filter(|(_, p)| {
            p.data < f.data
                && p.tipo != TipoPartida::Amistoso
                && (p.mandante == clube || p.visitante == clube)
        })
        .filter_map(|(_, p)| p.resultado.map(|res| (p.data, p.mandante == clube, res)))
        .collect();
    fase_dos_jogos(r, jogos)
}

/// [`fase_bps`] de todos os clubes antes de `data`, numa passada so pelas
/// partidas (o [`fase_bps`] por jogo do dia varria tudo a cada jogo). Clube
/// sem jogo fica de fora: a fase dele e a neutra, [`FASE_NEUTRA_BPS`].
pub(crate) fn fases_antes(world: &World, r: &RegrasEstadio, data: Date) -> BTreeMap<ClubId, i64> {
    jogos_antes(world, data)
        .into_iter()
        .map(|(c, v)| (c, fase_dos_jogos(r, v)))
        .collect()
}

/// Os jogos `(data, em casa, resultado)` oficiais e com resultado de cada
/// clube antes de `data`, numa passada pelas partidas, em ordem de `MatchId`
/// (o desempate da ordenacao de [`fase_dos_jogos`]), como os de [`fase_bps`].
fn jogos_antes(world: &World, data: Date) -> BTreeMap<ClubId, Vec<(Date, bool, MatchResult)>> {
    let mut jogos: BTreeMap<ClubId, Vec<(Date, bool, MatchResult)>> = BTreeMap::new();
    for (_, p) in world.partidas.iter() {
        let Some(res) = p.resultado else { continue };
        if p.data >= data || p.tipo == TipoPartida::Amistoso {
            continue;
        }
        jogos
            .entry(p.mandante)
            .or_default()
            .push((p.data, true, res));
        if p.visitante != p.mandante {
            jogos
                .entry(p.visitante)
                .or_default()
                .push((p.data, false, res));
        }
    }
    jogos
}

/// A fase de quem nao jogou: sem desvio da media.
pub(crate) const FASE_NEUTRA_BPS: i64 = 10_000;

/// A fase pelos jogos `(data, em casa, resultado)` do clube, em ordem de
/// `MatchId`: os `jogos_fase` mais recentes.
fn fase_dos_jogos(r: &RegrasEstadio, mut jogos: Vec<(Date, bool, MatchResult)>) -> i64 {
    jogos.sort_by_key(|j| std::cmp::Reverse(j.0));
    jogos.truncate(usize::from(r.jogos_fase));
    let pontos: i64 = jogos
        .iter()
        .map(|&(_, casa, res)| {
            let (pro, contra) = if casa {
                (res.gols_mandante, res.gols_visitante)
            } else {
                (res.gols_visitante, res.gols_mandante)
            };
            match pro.cmp(&contra) {
                std::cmp::Ordering::Greater => 3,
                std::cmp::Ordering::Equal => 1,
                std::cmp::Ordering::Less => 0,
            }
        })
        .sum();
    // em décimos de ponto: média de 1,4 por jogo
    let desvio = pontos * 10 - 14 * jogos.len() as i64;
    (FASE_NEUTRA_BPS + desvio * i64::from(r.fase_por_ponto_bps) / 10).clamp(5_000, 15_000)
}

/// O público e a renda de `f` no estádio do mandante: a ocupação da divisão,
/// a fase, o clássico e o protesto da torcida, com a demanda de cada setor
/// pelo preço; sócios vêm sempre e pagam com desconto.
pub fn publico(world: &World, seed: u64, f: &Fixture) -> Publico {
    let fase = fase_bps(world, &regras(world), f.mandante, f);
    publico_com_fase(world, seed, f, fase)
}

/// [`publico`] com a [`fase_bps`] do mandante ja calculada.
pub(crate) fn publico_com_fase(world: &World, seed: u64, f: &Fixture, fase: i64) -> Publico {
    let Ok(clube) = world.clubes.get(f.mandante) else {
        return Publico::default();
    };
    let (r, rf) = (regras(world), financas::regras(world));
    let d = financas::divisao(world, f.mandante);
    let e = estadio(world, f.mandante);
    let lugares = e.disponiveis(&r);
    let amb = ambiente(world, seed, f);
    let precos = precos(world, f.mandante, f.fase.map(|x| x.competicao));
    let referencia = referencia(world, f.mandante);
    let classico = world.classico(f);
    let mut base = i64::from(RegrasFinancas::por_divisao(&rf.ocupacao_bps, d))
        + i64::from(clube.fator_publico_bps);
    if classico {
        base += i64::from(world.regras_classico(f).publico_extra_bps);
    }
    base = base * fase / 10_000;
    if f.tipo == TipoPartida::Amistoso {
        base = base * i64::from(r.amistoso_bps) / 10_000;
    }
    // story 12.3: gramado ruim e chuva sem cobertura espantam o público
    let mut perda =
        i64::from(r.gramado_limiar.saturating_sub(amb.gramado)) * i64::from(r.gramado_publico_bps);
    if !e.cobertura {
        perda += i64::from(r.chuva_publico_bps)
            * match amb.clima {
                Clima::Chuva => 1,
                Clima::ChuvaForte => 2,
                _ => 0,
            };
    }
    base = base * (10_000 - perda).max(0) / 10_000;
    let socios_total = u64::from(lugares[0] + lugares[1])
        * u64::from(RegrasFinancas::por_divisao(&r.socios_bps, d))
        / 10_000;
    let mut out = Publico {
        capacidade: lugares.iter().sum(),
        ..Publico::default()
    };
    let mut renda = 0i64;
    for s in 0..4 {
        let cap = i64::from(lugares[s]);
        let socios = match s {
            0 | 1 if lugares[0] + lugares[1] > 0 => {
                (socios_total * u64::from(lugares[s]) / u64::from(lugares[0] + lugares[1])) as i64
            }
            _ => 0,
        };
        let base_setor = if s == 3 {
            i64::from(r.visitante_bps) * if classico { 2 } else { 1 }
        } else {
            base
        };
        let demanda =
            (base_setor * fator_preco(&r, precos[s], referencia[s]) / 10_000).clamp(0, 10_000);
        let pagantes = (cap - socios) * demanda / 10_000;
        out.setores[s] = (socios + pagantes) as u32;
        out.socios += socios as u32;
        renda = renda
            .saturating_add(pagantes.saturating_mul(precos[s]))
            .saturating_add(
                socios.saturating_mul(precos[s]) * (10_000 - i64::from(r.desconto_socio_bps))
                    / 10_000,
            );
    }
    if amb.emprestado {
        renda = renda * (10_000 - i64::from(r.perda_emprestado_bps)) / 10_000;
    }
    out.renda = Money(renda);
    out
}

/// O fator casa do mandante de `f` em pontos-base: cresce com a lotação e
/// com o tamanho do público. `None` sem estádio.
pub fn fator_casa_bps(world: &World, seed: u64, f: &Fixture) -> Option<u32> {
    let r = regras(world);
    let p = publico(world, seed, f);
    if p.capacidade == 0 {
        return None;
    }
    if emprestado(world, f) {
        return Some(10_000);
    }
    let tamanho = u64::from(p.total().min(r.casa_publico_ref)) * u64::from(r.casa_publico_bps)
        / u64::from(r.casa_publico_ref.max(1));
    Some(
        10_000
            + u32::from(r.casa_base_bps)
            + p.lotacao_bps() * u32::from(r.casa_lotacao_bps) / 10_000
            + tamanho as u32,
    )
}

/// Story 12.1: o preço do ingresso na torcida, no dia 1: o preço médio
/// ponderado pelos lugares contra o de referência.
pub fn delta_torcida(world: &World, clube: ClubId) -> i32 {
    let r = regras(world);
    let lugares = estadio(world, clube).lugares;
    let precos = precos(world, clube, None);
    let referencia = referencia(world, clube);
    let pesar = |v: [i64; 4]| -> i64 {
        v.iter()
            .zip(lugares)
            .map(|(&p, l)| p.saturating_mul(i64::from(l)))
            .sum()
    };
    let (pago, base) = (pesar(precos), pesar(referencia));
    if base <= 0 {
        return 0;
    }
    let pct = pago * 100 / base;
    if pct > i64::from(r.caro_pct) {
        r.torcida_caro
    } else if pct < i64::from(r.barato_pct) {
        r.torcida_barato
    } else {
        0
    }
}

/// O dia do estádio, na etapa `Club`: obras pedidas hoje e obras prontas.
pub(crate) fn diario(world: &World, seed: u64, out: &mut Vec<Command>) {
    use super::{ComandoGestao as G, PedidoClube as P};
    for p in super::pedidos_de_hoje(world) {
        if let P::IniciarObra { clube, tipo } = *p {
            out.push(Command::Gestao(G::IniciarObra { clube, tipo }));
        }
    }
    for (clube, tipo) in obras_prontas(world) {
        out.push(Command::Gestao(G::ConcluirObra { clube, tipo }));
    }
    if world.data.day() == 1 {
        obras_da_ia(world, seed, out);
    }
    gramado_e_shows(world, seed, out);
}

/// No dia 1, a obra que cada clube da IA começa (uma por vez): o que falta
/// para as exigências da divisão e arquibancada com o estádio cheio. Só sem
/// dívida no banco e com o caixa depois da obra pagando
/// `ia_obra_reserva_meses` folhas.
// CT e base ficam com o usuário: com a IA subindo os dois, em 20 temporadas a
// força média dos atletas foi de 55 a 59 e a folha das divisões 1 a 3
// dobrou (`tests/financas_vinte_temporadas.rs`)
fn obras_da_ia(world: &World, seed: u64, out: &mut Vec<Command>) {
    let (r, rf) = (regras(world), financas::regras(world));
    let usuario = super::clube_do_usuario(world);
    // o último jogo oficial em casa de cada clube, numa passada
    let mut ultimo: BTreeMap<ClubId, &Fixture> = BTreeMap::new();
    for (_, f) in world.partidas.iter() {
        if f.fase.is_some() && f.resultado.is_some() && f.data < world.data {
            let atual = ultimo.entry(f.mandante).or_insert(f);
            if f.data > atual.data {
                *atual = f;
            }
        }
    }
    // os jogos de cada clube numa passada: o `publico` por clube varria todas
    // as partidas para achar a fase
    let jogos = jogos_antes(world, world.data);
    // por clube e sem estado entre clubes (o clima e um stream por jogo)
    let clubes: Vec<_> = world.gestao.financas.iter().collect();
    let obras = crate::par_map_sorted(&clubes, |&(&clube, fin)| {
        let e = estadio(world, clube);
        if Some(clube) == usuario
            || fin.emprestimo.is_some()
            || !e.obras.is_empty()
            || e.capacidade() == 0
        {
            return None;
        }
        let d = financas::divisao(world, clube);
        let mut candidatas = Vec::new();
        if !cumpre_exigencias(world, clube) {
            if RegrasFinancas::por_divisao(&r.exigencia_iluminacao, d) && !e.iluminacao {
                candidatas.push(TipoObra::Iluminacao);
            }
            candidatas.push(TipoObra::AmpliacaoArquibancada);
        } else if ultimo.get(&clube).is_some_and(|f| {
            // a [`fase_bps`] do mandante antes de `f`
            let antes = jogos.get(&f.mandante).map_or_else(Vec::new, |v| {
                v.iter().filter(|j| j.0 < f.data).copied().collect()
            });
            publico_com_fase(world, seed, f, fase_dos_jogos(&r, antes)).lotacao_bps()
                >= u32::from(r.ia_obra_lotacao_bps)
        }) {
            candidatas.push(TipoObra::AmpliacaoArquibancada);
        }
        let folha = financas::folha(world, &rf, clube);
        let reserva = folha.0.saturating_mul(i64::from(r.ia_obra_reserva_meses));
        candidatas
            .into_iter()
            .find(|&tipo| {
                pode_obra(world, clube, tipo).is_ok()
                    && fin.caixa.0 - custo_obra(&r, &e, tipo).0 >= reserva
            })
            .map(|tipo| Command::Gestao(super::ComandoGestao::IniciarObra { clube, tipo }))
    });
    out.extend(obras.into_iter().flatten());
}

/// Story 12.3: o gramado do dia (desgaste dos jogos em casa, recuperação pela
/// manutenção) e os shows em datas livres.
fn gramado_e_shows(world: &World, seed: u64, out: &mut Vec<Command>) {
    let r = regras(world);
    let hoje = world.data;
    let folga = i32::from(r.show_folga_dias);
    let seq = i32::from(r.sequencia_dias);
    // uma passada: o jogo em casa de hoje, os mandos recentes e quem joga perto
    let mut em_casa: BTreeMap<ClubId, Fixture> = BTreeMap::new();
    let mut recente: BTreeSet<ClubId> = BTreeSet::new();
    let mut ocupados: BTreeSet<ClubId> = BTreeSet::new();
    for (_, f) in world.partidas.iter() {
        let dias = f.data.days_since(hoje);
        if dias.abs() <= folga {
            ocupados.extend([f.mandante, f.visitante]);
        }
        if dias == 0 && f.resultado.is_some() {
            em_casa.insert(f.mandante, f.clone());
        } else if (-seq..0).contains(&dias) {
            recente.insert(f.mandante);
        }
    }
    // por clube: o show sorteia num stream de (clube, dia), sem estado entre
    // clubes; a saida segue a ordem de `ClubId`
    let clubes: Vec<ClubId> = world.gestao.financas.keys().copied().collect();
    let por_clube = crate::par_map_sorted(&clubes, |&clube| {
        let mut out = Vec::new();
        let e = estadio(world, clube);
        let cfg = config(world, clube);
        let mut g = i32::from(e.gramado);
        if let Some(f) = em_casa.get(&clube) {
            if !emprestado(world, f) {
                g -= i32::from(r.gramado_jogo);
                g -= i32::from(match clima(world, seed, f) {
                    Clima::Chuva => r.gramado_chuva,
                    Clima::ChuvaForte => r.gramado_chuva_forte,
                    _ => 0,
                });
                if recente.contains(&clube) {
                    g -= i32::from(r.gramado_sequencia);
                }
            }
        } else if hoje.days().rem_euclid(i32::from(
            r.recuperacao_dias[cfg.manutencao.indice()].max(1),
        )) == 0
        {
            g = (g + 1).min(i32::from(r.gramado_teto).max(i32::from(e.gramado)));
        }
        if !ocupados.contains(&clube) {
            let chance = if cfg.aluguel {
                r.show_liberado_bps
            } else {
                r.show_diretoria_bps
            };
            let mut rng = SeedTree::stream(
                seed,
                SystemTag::Financas,
                PROPOSITO_SHOW,
                hoje,
                clube.0,
                None,
            );
            if rng.chance_bps(chance).unwrap_or(false) {
                let valor = Money(i64::from(e.capacidade()).saturating_mul(r.show_por_lugar));
                g -= i32::from(r.gramado_show);
                out.push(Command::Gestao(super::ComandoGestao::Lancar {
                    clube,
                    categoria: financas::Categoria::Aluguel,
                    valor,
                }));
                out.push(Command::Emit {
                    priority: super::prioridade_do_clube(world, clube),
                    kind: GameEventKind::EstadioAlugado { clube, valor },
                });
            }
        }
        let g = g.clamp(0, 100) as u8;
        if g != e.gramado {
            out.push(Command::Gestao(super::ComandoGestao::Gramado {
                clube,
                valor: g,
            }));
        }
        out
    });
    out.extend(por_clube.into_iter().flatten());
}

#[cfg(test)]
#[path = "estadio_tests.rs"]
pub(crate) mod tests;
